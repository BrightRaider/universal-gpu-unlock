//! Speed test without Python: measures the Tensor Cores through the Vulkan driver.
//!
//! The Tensor Cores of RTX 20, 30 and 40 can do 1024 FP16 operations per SM and clock. NVIDIA limits
//! GeForce cards to half of that if the sums are kept as FP32 (Ada whitepaper, appendix A: 113.8 and
//! 56.9 TFLOPS for the RTX 2080 Ti, 160 and 80 for the RTX 3090 Ti, 330.3 and 165.2 for the RTX 4090).
//! The unlock removes that limit, so the share of the peak tells whether a card is unlocked, without
//! a table of expected values per card.
//!
//! That test keeps small matrices next to the cores and reads higher than PyTorch. For a value that
//! fits the published results, a second test does the same job as `tools/gu_benchmark.py`: it
//! multiplies two whole 4096 x 4096 matrices from graphics memory (`matmul_tflops`).
use crate::model::GpuArch;
use crate::nvml::NvmlSession;
use crate::spirv::{self, Matrix, Tile};
use libloading::Library;
use serde::{Deserialize, Serialize};
use std::ffi::{c_char, c_void, CStr};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

const TENSOR_OPS_PER_SM_CLOCK: f64 = 1024.0;
const GROUPS: u32 = 1024;
const RUNS: usize = 7;
const RUN_SECONDS: f64 = 0.06;
/// The fastest size depends on the card (cache, shared memory), so each one is tried briefly.
const TILES: [Tile; 4] = [
    Tile { m: 256, n: 128, k: 64 },
    Tile { m: 256, n: 128, k: 32 },
    Tile { m: 128, n: 128, k: 64 },
    // The best one on a locked RTX 4090.
    Tile { m: 128, n: 64, k: 32 },
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GpuSpeed {
    pub name: String,
    pub pci_bus: u32,
    pub pci_device_id: u32,
    pub sm_count: u32,
    pub sm_clock_mhz: Option<u32>,
    /// FP16 multiplication of whole 4096 x 4096 matrices, comparable with the PyTorch results.
    /// None if the driver does not offer what it needs.
    #[serde(default)]
    pub matmul_tflops: Option<f64>,
    /// The large test is far below the peak test, so another program probably uses the card.
    #[serde(default)]
    pub busy: bool,
    /// Small FP16 matrices with FP32 sums, close to the peak: the value that the unlock changes.
    pub tensor_tflops: f64,
    pub tensor_fp16_sum_tflops: Option<f64>,
    pub shader_fp32_tflops: f64,
    /// Share of the highest possible Tensor speed at this clock: about 100 unlocked, about 50 stock.
    pub percent_of_peak: Option<f64>,
    /// UNLOCKED, STOCK or UNSURE.
    pub verdict: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SpeedReport {
    pub ok: bool,
    pub gpus: Vec<GpuSpeed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl SpeedReport {
    /// Some(true) if every measured card is unlocked, Some(false) if one is not, None if unclear.
    pub fn unlocked(&self) -> Option<bool> {
        if self.gpus.iter().any(|g| g.verdict == "STOCK") {
            Some(false)
        } else if !self.gpus.is_empty() && self.gpus.iter().all(|g| g.verdict == "UNLOCKED") {
            Some(true)
        } else {
            None
        }
    }
}

/// `tensor` and `shader` are shares of the peak (1.0 = 100 %).
///
/// The limit never allows more than half, so a high value proves the unlock. A low value can also
/// come from another program, so it only counts if the plain shader test ran at full speed.
pub fn classify(tensor: f64, shader: f64) -> &'static str {
    if tensor >= 0.75 {
        "UNLOCKED"
    } else if tensor <= 0.60 && shader >= 0.60 {
        "STOCK"
    } else {
        "UNSURE"
    }
}

/// A program that fills the graphics memory slows down the large test much more than the peak test.
/// Measured on my RTX 4090: 73 % of the peak test on an idle card, 31 % next to a running chat model.
fn is_busy(matmul: Option<f64>, tensor: f64) -> bool {
    matmul.is_some_and(|m| m < tensor * 0.5)
}

/// Measure every NVIDIA RTX card. Vulkan can load overlays of other programs into this process, so
/// callers start `gpu-unlock speed` as a separate process, see `run_isolated`.
pub fn measure_all() -> SpeedReport {
    let first = sample();
    if !first.ok { return first; }
    let second = sample();
    if !second.ok { return second; }
    median_report([first, second, sample()])
}

/// Keep all metrics from the same run. Never compare different devices by list position.
fn median_report(runs: [SpeedReport;3]) -> SpeedReport {
    if let Some(bad) = runs.iter().find(|r|!r.ok) { return bad.clone(); }
    let mut result = runs[0].clone();
    let fail = || SpeedReport {error: Some("GPU list changed during the test.".into()), ..Default::default()};
    if runs.iter().any(|r|r.gpus.len()!=result.gpus.len()) { return fail(); }
    for gpu in &mut result.gpus {
        let mut group = Vec::new();
        for r in &runs {
            let mut matching = r.gpus.iter().filter(|g| (g.pci_device_id,g.pci_bus)==(gpu.pci_device_id,gpu.pci_bus));
            let (Some(g),None) = (matching.next(),matching.next()) else { return fail() };
            group.push(g);
        }
        let matrix = group.iter().all(|g|g.matmul_tflops.is_some());
        let metric = |g: &GpuSpeed| if matrix {g.matmul_tflops.unwrap()} else {g.percent_of_peak.unwrap_or_default()};
        group.sort_by(|a,b|metric(a).total_cmp(&metric(b)));
        *gpu = group[1].clone();
        if !matrix { gpu.matmul_tflops=None; }
        gpu.busy = group.iter().any(|g|g.busy);
        if gpu.busy || group.iter().any(|g|g.verdict != gpu.verdict)
            || metric(group[2]) > 1.15 * metric(group[0]) {
            gpu.verdict="UNSURE".into();
        }
    }
    result
}

fn sample() -> SpeedReport {
    let nvml = NvmlSession::open().ok();
    match unsafe { measure(nvml.as_ref()) } {
        Ok(gpus) if gpus.is_empty() => SpeedReport {
            error: Some("No NVIDIA card with Tensor Cores was found through Vulkan.".into()),
            ..Default::default()
        },
        Ok(gpus) => SpeedReport { ok: true, gpus, error: None },
        Err(e) => SpeedReport { error: Some(e), ..Default::default() },
    }
}

/// Run the test in its own process, so that a crash in a driver or an overlay cannot stop the check.
pub fn run_isolated() -> SpeedReport {
    let fail = |e: String| SpeedReport { error: Some(e), ..Default::default() };
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => return fail(e.to_string()),
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.args(["speed", "--json"]);
    // Three runs on every card. One run on a slow or busy PC can take most of a minute.
    match crate::win32::run_command_with_timeout(&mut cmd, 180_000) {
        Ok(out) => serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|_| fail(format!("The speed test stopped (exit code {:?}).", out.status.code()))),
        Err(e) => fail(e),
    }
}

// Vulkan structures and constants as in vulkan_core.h. Handles are 64 bit on x64.
type Handle = u64;
type Ptr = *const c_void;
type GetProc = unsafe extern "system" fn(Handle, *const c_char) -> Ptr;

const NVIDIA: u32 = 0x10de;
const VK_API_1_3: u32 = (1 << 22) | (3 << 12);
const STAGE_COMPUTE: u32 = 0x20;
const STORAGE_BUFFER: u32 = 7;
const SCOPE_WORKGROUP: u32 = 2;
const SCOPE_SUBGROUP: u32 = 3;
const FLOAT16: u32 = 0;
const FLOAT32: u32 = 1;

#[repr(C)]
struct AppInfo { s: u32, next: Ptr, name: Ptr, version: u32, engine: Ptr, engine_version: u32, api: u32 }
#[repr(C)]
struct InstanceInfo { s: u32, next: Ptr, flags: u32, app: *const AppInfo, layer_count: u32, layers: Ptr, ext_count: u32, exts: Ptr }
#[repr(C)]
struct QueueInfo { s: u32, next: Ptr, flags: u32, family: u32, count: u32, priorities: *const f32 }
#[repr(C)]
struct DeviceInfo { s: u32, next: Ptr, flags: u32, queue_count: u32, queues: *const QueueInfo, layer_count: u32, layers: Ptr, ext_count: u32, exts: *const *const c_char, features: Ptr }
#[repr(C)]
struct Features { s: u32, next: Ptr, on: [u32; 4] }
#[repr(C)]
struct MatrixFeatures { s: u32, next: Ptr, on: [u32; 8] }
#[repr(C)]
#[derive(Clone, Copy)]
struct FlexibleInfo { s: u32, next: Ptr, m: u32, n: u32, k: u32, a: u32, b: u32, c: u32, r: u32, saturating: u32, scope: u32, threads: u32 }
#[repr(C)]
struct Barrier { s: u32, next: Ptr, from: u32, to: u32 }
#[repr(C)]
struct PciBusInfo { s: u32, next: Ptr, domain: u32, bus: u32, device: u32, function: u32 }
#[repr(C)]
struct SmInfo { s: u32, next: Ptr, sm_count: u32, warps_per_sm: u32 }
#[repr(C)]
struct ExtensionInfo { name: [c_char; 256], version: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
struct MatrixInfo { s: u32, next: Ptr, m: u32, n: u32, k: u32, a: u32, b: u32, c: u32, r: u32, saturating: u32, scope: u32 }
#[repr(C)]
struct BufferInfo { s: u32, next: Ptr, flags: u32, size: u64, usage: u32, sharing: u32, family_count: u32, families: Ptr }
#[repr(C)]
struct MemoryNeeds { size: u64, align: u64, types: u32 }
#[repr(C)]
struct MemoryInfo { s: u32, next: Ptr, size: u64, type_index: u32 }
#[repr(C)]
struct ShaderInfo { s: u32, next: Ptr, flags: u32, size: usize, code: *const u32 }
#[repr(C)]
struct Binding { index: u32, kind: u32, count: u32, stages: u32, samplers: Ptr }
#[repr(C)]
struct SetLayoutInfo { s: u32, next: Ptr, flags: u32, count: u32, bindings: *const Binding }
#[repr(C)]
struct PushRange { stages: u32, offset: u32, size: u32 }
#[repr(C)]
struct PipelineLayoutInfo { s: u32, next: Ptr, flags: u32, set_count: u32, sets: *const Handle, push_count: u32, pushes: *const PushRange }
#[repr(C)]
struct StageInfo { s: u32, next: Ptr, flags: u32, stage: u32, module: Handle, name: *const c_char, special: Ptr }
#[repr(C)]
struct PipelineInfo { s: u32, next: Ptr, flags: u32, stage: StageInfo, layout: Handle, base: Handle, base_index: i32 }
#[repr(C)]
struct PoolSize { kind: u32, count: u32 }
#[repr(C)]
struct DescriptorPoolInfo { s: u32, next: Ptr, flags: u32, max_sets: u32, count: u32, sizes: *const PoolSize }
#[repr(C)]
struct DescriptorSetInfo { s: u32, next: Ptr, pool: Handle, count: u32, layouts: *const Handle }
#[repr(C)]
struct DescriptorBuffer { buffer: Handle, offset: u64, range: u64 }
#[repr(C)]
struct DescriptorWrite { s: u32, next: Ptr, set: Handle, binding: u32, element: u32, count: u32, kind: u32, image: Ptr, buffer: *const DescriptorBuffer, texel: Ptr }
#[repr(C)]
struct CommandPoolInfo { s: u32, next: Ptr, flags: u32, family: u32 }
#[repr(C)]
struct CommandBufferInfo { s: u32, next: Ptr, pool: Handle, level: u32, count: u32 }
#[repr(C)]
struct BeginInfo { s: u32, next: Ptr, flags: u32, inherit: Ptr }
#[repr(C)]
struct SubmitInfo { s: u32, next: Ptr, wait_count: u32, waits: Ptr, wait_stages: Ptr, count: u32, buffers: *const Handle, signal_count: u32, signals: Ptr }
#[repr(C)]
struct FenceInfo { s: u32, next: Ptr, flags: u32 }

struct Vulkan { get: GetProc, instance: Handle, _lib: Library }

/// Call a Vulkan function by name: `call!(vk, "vkName", (types) -> i32, args)`.
macro_rules! call {
    ($vk:expr, $name:literal, ($($t:ty),*) $(-> $r:ty)?, $($a:expr),*) => {{
        let f = ($vk.get)($vk.instance, concat!($name, "\0").as_ptr() as *const c_char);
        if f.is_null() {
            return Err(concat!($name, " is missing in the driver.").to_string());
        }
        let f: unsafe extern "system" fn($($t),*) $(-> $r)? = std::mem::transmute(f);
        f($($a),*)
    }};
}

/// Create an object: every vkCreate call has the same form.
macro_rules! create {
    ($vk:expr, $name:literal, $owner:expr, $info:expr) => {{
        let mut out: Handle = 0;
        check($name, call!($vk, $name, (Handle, Ptr, Ptr, *mut Handle) -> i32, $owner, &$info as *const _ as Ptr, null(), &mut out))?;
        out
    }};
}

fn check(name: &str, result: i32) -> Result<(), String> {
    // 0 = success, 5 = list was longer than asked for.
    if result == 0 || result == 5 { Ok(()) } else { Err(format!("{name} failed with code {result}.")) }
}

unsafe fn measure(nvml: Option<&NvmlSession>) -> Result<Vec<GpuSpeed>, String> {
    // Overlays and recorders are not needed here and could disturb the test.
    std::env::set_var("VK_LOADER_LAYERS_DISABLE", "~implicit~");
    let system = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    let lib = Library::new(format!("{system}\\System32\\vulkan-1.dll"))
        .map_err(|_| "vulkan-1.dll is missing. It comes with the NVIDIA driver.".to_string())?;
    let get: GetProc = *lib.get::<GetProc>(b"vkGetInstanceProcAddr\0").map_err(|e| e.to_string())?;
    let mut vk = Vulkan { get, instance: 0, _lib: lib };
    let app = AppInfo { s: 0, next: null(), name: null(), version: 0, engine: null(), engine_version: 0, api: VK_API_1_3 };
    let info = InstanceInfo { s: 1, next: null(), flags: 0, app: &app, layer_count: 0, layers: null(), ext_count: 0, exts: null() };
    let mut instance: Handle = 0;
    check("vkCreateInstance", call!(vk, "vkCreateInstance", (Ptr, Ptr, *mut Handle) -> i32, &info as *const _ as Ptr, null(), &mut instance))?;
    vk.instance = instance;

    let mut count = 16u32;
    let mut devices = [0 as Handle; 16];
    check("vkEnumeratePhysicalDevices", call!(vk, "vkEnumeratePhysicalDevices", (Handle, *mut u32, *mut Handle) -> i32, instance, &mut count, devices.as_mut_ptr()))?;

    let mut out = Vec::new();
    let mut last_error = None;
    for &device in &devices[..count as usize] {
        match measure_device(&vk, device, nvml) {
            Ok(Some(gpu)) => out.push(gpu),
            Ok(None) => {}
            Err(e) => last_error = Some(e),
        }
    }
    match last_error {
        Some(e) if out.is_empty() => Err(e),
        _ => Ok(out),
    }
}

unsafe fn measure_device(vk: &Vulkan, physical: Handle, nvml: Option<&NvmlSession>) -> Result<Option<GpuSpeed>, String> {
    let mut sm = SmInfo { s: 1000154001, next: null(), sm_count: 0, warps_per_sm: 0 };
    let mut pci = PciBusInfo { s: 1000212000, next: &mut sm as *mut _ as Ptr, domain: 0, bus: 0, device: 0, function: 0 };
    // VkPhysicalDeviceProperties2: 16 bytes of header, then the properties (larger than needed).
    let mut raw = [0u64; 256];
    raw[0] = 1000059001;
    raw[1] = &mut pci as *mut _ as u64;
    call!(vk, "vkGetPhysicalDeviceProperties2", (Handle, *mut u64), physical, raw.as_mut_ptr());
    let props = raw.as_ptr().add(2) as *const u32; // apiVersion, driverVersion, vendorID, deviceID, type, name
    let (api, vendor, pci_device_id) = (*props, *props.add(2), *props.add(3));
    let name = CStr::from_ptr(props.add(5) as *const c_char).to_string_lossy().into_owned();
    if vendor != NVIDIA {
        return Ok(None);
    }

    let mut ext_count = 0u32;
    check("vkEnumerateDeviceExtensionProperties", call!(vk, "vkEnumerateDeviceExtensionProperties", (Handle, Ptr, *mut u32, *mut ExtensionInfo) -> i32, physical, null(), &mut ext_count, null_mut()))?;
    let mut exts: Vec<ExtensionInfo> = (0..ext_count).map(|_| ExtensionInfo { name: [0; 256], version: 0 }).collect();
    check("vkEnumerateDeviceExtensionProperties", call!(vk, "vkEnumerateDeviceExtensionProperties", (Handle, Ptr, *mut u32, *mut ExtensionInfo) -> i32, physical, null(), &mut ext_count, exts.as_mut_ptr()))?;
    let has = |wanted: &CStr| exts.iter().any(|e| CStr::from_ptr(e.name.as_ptr()) == wanted);
    if crate::model::is_gtx16_no_tensor(&name) {
        return Ok(None);
    }
    if api < VK_API_1_3 || !has(c"VK_KHR_cooperative_matrix") {
        return Err(format!("The NVIDIA driver is too old for the speed test of the {name}. Please update it."));
    }
    let sm_count = if has(c"VK_NV_shader_sm_builtins") { sm.sm_count } else { 0 };

    let query = "vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR";
    let mut shape_count = 0u32;
    check(query, call!(vk, "vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR", (Handle, *mut u32, *mut MatrixInfo) -> i32, physical, &mut shape_count, null_mut()))?;
    let empty = MatrixInfo { s: 1000506001, next: null(), m: 0, n: 0, k: 0, a: 0, b: 0, c: 0, r: 0, saturating: 0, scope: 0 };
    let mut shapes = vec![empty; shape_count as usize];
    check(query, call!(vk, "vkGetPhysicalDeviceCooperativeMatrixPropertiesKHR", (Handle, *mut u32, *mut MatrixInfo) -> i32, physical, &mut shape_count, shapes.as_mut_ptr()))?;
    let Some(tensor) = pick_matrix(&shapes, true) else {
        return Ok(None);
    };

    let tiles = if has(c"VK_NV_cooperative_matrix2") { usable_tiles(vk, physical)? } else { Vec::new() };
    let bench = Bench::new(vk, physical, !tiles.is_empty())?;
    let clock = || nvml.and_then(|n| n.live_sm_clock(pci.bus));
    // The same card gets warm and clocks up during the first test, so the important one runs last.
    let (shader, shader_clock) = bench.run(vk, None, &clock)?;
    let fp16_sum = match pick_matrix(&shapes, false) {
        Some(m) => Some(bench.run(vk, Some(m), &clock)?.0),
        None => None,
    };
    let (tflops, sm_clock_mhz) = bench.run(vk, Some(tensor), &clock)?;
    // Only an extra value: without it (memory full, old driver) the verdict still stands.
    let matmul = bench.matmul(vk, &tiles).unwrap_or(None);
    bench.close(vk)?;

    let peak = |clock: Option<u32>, ops: f64| {
        clock.filter(|c| *c > 0 && sm_count > 0).map(|c| f64::from(sm_count) * f64::from(c) * 1e6 * ops / 1e12)
    };
    let turing = crate::model::lookup_gpu_device(pci_device_id as u16).is_some_and(|d| d.arch == GpuArch::Turing);
    let shader_ops = if turing { 128.0 } else { 256.0 };
    let share = peak(sm_clock_mhz, TENSOR_OPS_PER_SM_CLOCK).map(|p| tflops / p);
    let shader_share = peak(shader_clock, shader_ops).map(|p| shader / p);
    let verdict = match (share, shader_share) {
        (Some(t), Some(s)) => classify(t, s),
        _ => "UNSURE",
    };
    let round = |v: f64| (v * 10.0).round() / 10.0;
    Ok(Some(GpuSpeed {
        name,
        pci_bus: pci.bus,
        pci_device_id,
        sm_count,
        sm_clock_mhz,
        matmul_tflops: matmul.map(round),
        busy: is_busy(matmul, tflops),
        tensor_tflops: round(tflops),
        tensor_fp16_sum_tflops: fp16_sum.map(round),
        shader_fp32_tflops: round(shader),
        percent_of_peak: share.map(|s| round(s * 100.0)),
        verdict: verdict.into(),
    }))
}

/// The matrix size that the Tensor Cores handle in one piece. With 16x16x16 the driver may split the
/// work and drop the half whose result is never read, which would show twice the real speed.
fn pick_matrix(shapes: &[MatrixInfo], fp32_sum: bool) -> Option<Matrix> {
    let sum = if fp32_sum { FLOAT32 } else { FLOAT16 };
    [(16, 8, 16), (16, 8, 8)].into_iter().find_map(|(m, n, k)| {
        shapes
            .iter()
            .any(|s| {
                (s.m, s.n, s.k) == (m, n, k)
                    && (s.a, s.b, s.c, s.r) == (FLOAT16, FLOAT16, sum, sum)
                    && s.scope == SCOPE_SUBGROUP
            })
            .then_some(Matrix { m, n, k, fp32_sum })
    })
}

/// Sizes of the large test that the card supports. Empty if the driver cannot split matrices itself.
unsafe fn usable_tiles(vk: &Vulkan, physical: Handle) -> Result<Vec<Tile>, String> {
    let mut on = MatrixFeatures { s: 1000593000, next: null(), on: [0; 8] };
    // VkPhysicalDeviceFeatures2: 16 bytes of header, then the features (larger than needed).
    let mut raw = [0u64; 64];
    raw[0] = 1000059000;
    raw[1] = &mut on as *mut _ as u64;
    call!(vk, "vkGetPhysicalDeviceFeatures2", (Handle, *mut u64), physical, raw.as_mut_ptr());
    // Workgroup scope, flexible dimensions and tensor addressing.
    if [0, 1, 5].iter().any(|i| on.on[*i] == 0) {
        return Ok(Vec::new());
    }
    let query = "vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV";
    let mut count = 0u32;
    check(query, call!(vk, "vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV", (Handle, *mut u32, *mut FlexibleInfo) -> i32, physical, &mut count, null_mut()))?;
    let empty = FlexibleInfo { s: 1000593001, next: null(), m: 0, n: 0, k: 0, a: 0, b: 0, c: 0, r: 0, saturating: 0, scope: 0, threads: 0 };
    let mut shapes = vec![empty; count as usize];
    check(query, call!(vk, "vkGetPhysicalDeviceCooperativeMatrixFlexibleDimensionsPropertiesNV", (Handle, *mut u32, *mut FlexibleInfo) -> i32, physical, &mut count, shapes.as_mut_ptr()))?;
    Ok(TILES.into_iter().filter(|tile| shapes.iter().any(|s| fits(s, *tile))).collect())
}

fn fits(s: &FlexibleInfo, tile: Tile) -> bool {
    (s.a, s.b, s.c, s.r) == (FLOAT16, FLOAT16, FLOAT32, FLOAT32)
        && (s.scope, s.threads) == (SCOPE_WORKGROUP, spirv::LOCAL_SIZE)
        && [(tile.m, s.m), (tile.n, s.n), (tile.k, s.k)].iter().all(|(size, step)| *step > 0 && size % step == 0)
}

/// Everything that stays the same between the tests of one card.
struct Bench { device: Handle, queue: Handle, layout: Handle, set_layout: Handle, pool: Handle, set: Handle, commands: Handle, fence: Handle, memory_types: [u32; 160] }

impl Bench {
    unsafe fn new(vk: &Vulkan, physical: Handle, large_test: bool) -> Result<Self, String> {
        // VkQueueFamilyProperties has six u32, the first one holds the flags (2 = compute).
        let mut family_count = 32u32;
        let mut families = [[0u32; 6]; 32];
        call!(vk, "vkGetPhysicalDeviceQueueFamilyProperties", (Handle, *mut u32, *mut [u32; 6]), physical, &mut family_count, families.as_mut_ptr());
        let family = families[..family_count as usize].iter().position(|f| f[0] & 2 != 0).ok_or("The card has no compute queue.")? as u32;

        let memory_model = Features { s: 1000211000, next: null(), on: [1, 0, 0, 0] };
        let float16 = Features { s: 1000082000, next: &memory_model as *const _ as Ptr, on: [1, 0, 0, 0] };
        let split = MatrixFeatures { s: 1000593000, next: &float16 as *const _ as Ptr, on: [1, 1, 0, 0, 0, 1, 0, 0] };
        let next = if large_test { &split as *const _ as Ptr } else { &float16 as *const _ as Ptr };
        let matrices = Features { s: 1000506000, next, on: [1, 0, 0, 0] };
        let priority = 1f32;
        let queue_info = QueueInfo { s: 2, next: null(), flags: 0, family, count: 1, priorities: &priority };
        let exts = [c"VK_KHR_cooperative_matrix".as_ptr(), c"VK_NV_cooperative_matrix2".as_ptr()];
        let info = DeviceInfo { s: 3, next: &matrices as *const _ as Ptr, flags: 0, queue_count: 1, queues: &queue_info, layer_count: 0, layers: null(), ext_count: 1 + u32::from(large_test), exts: exts.as_ptr(), features: null() };
        let device = create!(vk, "vkCreateDevice", physical, info);
        let mut queue: Handle = 0;
        call!(vk, "vkGetDeviceQueue", (Handle, u32, u32, *mut Handle), device, family, 0, &mut queue);

        // VkPhysicalDeviceMemoryProperties: count, then pairs of flags and heap.
        let mut memory_types = [0u32; 160];
        call!(vk, "vkGetPhysicalDeviceMemoryProperties", (Handle, *mut u32), physical, memory_types.as_mut_ptr());

        let binding = Binding { index: 0, kind: STORAGE_BUFFER, count: 1, stages: STAGE_COMPUTE, samplers: null() };
        let set_layout = create!(vk, "vkCreateDescriptorSetLayout", device, SetLayoutInfo { s: 32, next: null(), flags: 0, count: 1, bindings: &binding });
        let push = PushRange { stages: STAGE_COMPUTE, offset: 0, size: 4 };
        let layout = create!(vk, "vkCreatePipelineLayout", device, PipelineLayoutInfo { s: 30, next: null(), flags: 0, set_count: 1, sets: &set_layout, push_count: 1, pushes: &push });
        let pool_size = PoolSize { kind: STORAGE_BUFFER, count: 2 };
        let pool = create!(vk, "vkCreateDescriptorPool", device, DescriptorPoolInfo { s: 33, next: null(), flags: 0, max_sets: 2, count: 1, sizes: &pool_size });
        let command_pool = create!(vk, "vkCreateCommandPool", device, CommandPoolInfo { s: 39, next: null(), flags: 2, family });
        let mut commands: Handle = 0;
        let info = CommandBufferInfo { s: 40, next: null(), pool: command_pool, level: 0, count: 1 };
        check("vkAllocateCommandBuffers", call!(vk, "vkAllocateCommandBuffers", (Handle, Ptr, *mut Handle) -> i32, device, &info as *const _ as Ptr, &mut commands))?;
        let fence = create!(vk, "vkCreateFence", device, FenceInfo { s: 8, next: null(), flags: 0 });
        let mut bench = Self { device, queue, layout, set_layout, pool, set: 0, commands, fence, memory_types };

        let (buffer, inputs) = bench.shared_buffer(vk, 4 * u64::from(spirv::INPUT_WORDS + GROUPS * spirv::LOCAL_SIZE))?;
        // Small FP16 numbers of both signs: 0x2c00 is 0.0625.
        for i in 0..spirv::INPUT_WORDS as usize * 2 {
            let sign = if i % 3 == 0 { 0x8000 } else { 0 };
            *inputs.add(i) = sign | (0x2c00 + (i * 7919 % 1024) as u16);
        }
        bench.set = bench.bind(vk, buffer)?;
        Ok(bench)
    }

    /// Buffer in memory with the wanted properties (1 = graphics memory, 6 = visible and coherent).
    unsafe fn buffer(&self, vk: &Vulkan, size: u64, wanted: u32) -> Result<(Handle, Handle), String> {
        // Usage: storage buffer, source and target of copies.
        let buffer = create!(vk, "vkCreateBuffer", self.device, BufferInfo { s: 12, next: null(), flags: 0, size, usage: 0x23, sharing: 0, family_count: 0, families: null() });
        let mut needs = MemoryNeeds { size: 0, align: 0, types: 0 };
        call!(vk, "vkGetBufferMemoryRequirements", (Handle, Handle, *mut MemoryNeeds), self.device, buffer, &mut needs);
        let type_index = (0..self.memory_types[0])
            .find(|i| needs.types & (1 << i) != 0 && self.memory_types[1 + 2 * *i as usize] & wanted == wanted)
            .ok_or("The card offers no suitable memory.")?;
        let mut memory: Handle = 0;
        let info = MemoryInfo { s: 5, next: null(), size: needs.size, type_index };
        check("vkAllocateMemory", call!(vk, "vkAllocateMemory", (Handle, Ptr, Ptr, *mut Handle) -> i32, self.device, &info as *const _ as Ptr, null(), &mut memory))?;
        check("vkBindBufferMemory", call!(vk, "vkBindBufferMemory", (Handle, Handle, Handle, u64) -> i32, self.device, buffer, memory, 0))?;
        Ok((buffer, memory))
    }

    /// Buffer that this program can write to, as FP16 bits.
    unsafe fn shared_buffer(&self, vk: &Vulkan, size: u64) -> Result<(Handle, *mut u16), String> {
        let (buffer, memory) = self.buffer(vk, size, 6)?;
        let mut mapped: *mut c_void = null_mut();
        check("vkMapMemory", call!(vk, "vkMapMemory", (Handle, Handle, u64, u64, u32, *mut *mut c_void) -> i32, self.device, memory, 0, size, 0, &mut mapped))?;
        Ok((buffer, mapped as *mut u16))
    }

    unsafe fn bind(&self, vk: &Vulkan, buffer: Handle) -> Result<Handle, String> {
        let mut set: Handle = 0;
        let info = DescriptorSetInfo { s: 34, next: null(), pool: self.pool, count: 1, layouts: &self.set_layout };
        check("vkAllocateDescriptorSets", call!(vk, "vkAllocateDescriptorSets", (Handle, Ptr, *mut Handle) -> i32, self.device, &info as *const _ as Ptr, &mut set))?;
        let target = DescriptorBuffer { buffer, offset: 0, range: u64::MAX };
        let write = DescriptorWrite { s: 35, next: null(), set, binding: 0, element: 0, count: 1, kind: STORAGE_BUFFER, image: null(), buffer: &target, texel: null() };
        call!(vk, "vkUpdateDescriptorSets", (Handle, u32, *const DescriptorWrite, u32, Ptr), self.device, 1, &write, 0, null());
        Ok(set)
    }

    unsafe fn pipeline(&self, vk: &Vulkan, code: &[u32]) -> Result<Handle, String> {
        let module = create!(vk, "vkCreateShaderModule", self.device, ShaderInfo { s: 16, next: null(), flags: 0, size: code.len() * 4, code: code.as_ptr() });
        let stage = StageInfo { s: 18, next: null(), flags: 0, stage: STAGE_COMPUTE, module, name: c"main".as_ptr(), special: null() };
        let info = PipelineInfo { s: 29, next: null(), flags: 0, stage, layout: self.layout, base: 0, base_index: -1 };
        let mut pipeline: Handle = 0;
        check("vkCreateComputePipelines", call!(vk, "vkCreateComputePipelines", (Handle, Handle, u32, *const PipelineInfo, Ptr, *mut Handle) -> i32, self.device, 0, 1, &info, null(), &mut pipeline))?;
        Ok(pipeline)
    }

    /// Median TFLOPS of the large test with the size that suits this card best.
    unsafe fn matmul(&self, vk: &Vulkan, tiles: &[Tile]) -> Result<Option<f64>, String> {
        if tiles.is_empty() {
            return Ok(None);
        }
        let count = (spirv::SIZE * spirv::SIZE) as usize;
        let bytes = 2 * count as u64;
        let (source, inputs) = self.shared_buffer(vk, 2 * bytes)?;
        // Random numbers of both signs between 0.0625 and 2 (xorshift).
        let mut r = 0x9e37_79b9_7f4a_7c15u64;
        for i in 0..2 * count {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            *inputs.add(i) = (r as u16 & 0x83ff) | ((11 + (r >> 32) as u16 % 5) << 10);
        }
        let (matrices, _) = self.buffer(vk, 3 * bytes, 1)?;
        self.submit(vk, None, &|commands| {
            call!(vk, "vkCmdCopyBuffer", (Handle, Handle, Handle, u32, *const u64), commands, source, matrices, 1, [0, 0, 2 * bytes].as_ptr());
            barrier(vk, commands, 0x1000, 0x1000)
        })?;
        let set = self.bind(vk, matrices)?;
        let ops = 2.0 * f64::from(spirv::SIZE).powi(3);
        // Speed of `times` multiplications, one after the other like in PyTorch.
        let speed = |pipeline: Handle, tile: Tile, times: u32| -> Result<f64, String> {
            let (seconds, _) = self.submit(vk, None, &|commands| {
                self.use_pipeline(vk, commands, pipeline, set)?;
                for _ in 0..times {
                    call!(vk, "vkCmdDispatch", (Handle, u32, u32, u32), commands, spirv::SIZE / tile.n, spirv::SIZE / tile.m, 1);
                    barrier(vk, commands, 0x800, 0x40)?;
                }
                Ok(())
            })?;
            Ok(ops * f64::from(times) / seconds / 1e12)
        };
        let times = |tflops: f64, seconds: f64| (seconds * tflops * 1e12 / ops).clamp(1.0, 1000.0) as u32;
        let mut best = (0.0, 0, tiles[0]);
        for &tile in tiles {
            let pipeline = self.pipeline(vk, &spirv::build_matmul(tile))?;
            let first = speed(pipeline, tile, 1)?;
            let tflops = speed(pipeline, tile, times(first, RUN_SECONDS / 3.0))?;
            if tflops > best.0 {
                best = (tflops, pipeline, tile);
            }
        }
        let (tflops, pipeline, tile) = best;
        let mut speeds = Vec::new();
        for _ in 0..RUNS {
            speeds.push(speed(pipeline, tile, times(tflops, RUN_SECONDS))?);
        }
        speeds.sort_by(f64::total_cmp);
        Ok(Some(speeds[RUNS / 2]))
    }

    /// Median TFLOPS of one test and the median SM clock while it ran.
    unsafe fn run(&self, vk: &Vulkan, matrix: Option<Matrix>, clock: &dyn Fn() -> Option<u32>) -> Result<(f64, Option<u32>), String> {
        let pipeline = self.pipeline(vk, &spirv::build(matrix))?;

        // Find a length of about RUN_SECONDS: long enough to measure, short enough for the desktop.
        let mut loops = 16u32;
        loop {
            let (seconds, _) = self.dispatch(vk, pipeline, loops, None)?;
            if seconds > RUN_SECONDS / 3.0 || loops >= 1 << 24 {
                loops = (f64::from(loops) * RUN_SECONDS / seconds).clamp(1.0, 1e8) as u32;
                break;
            }
            loops *= 3;
        }
        let threads = f64::from(GROUPS * spirv::LOCAL_SIZE);
        let ops_per_loop = match matrix {
            // One matrix belongs to 32 threads.
            Some(m) => threads / 32.0 * 2.0 * f64::from(m.m * m.n * m.k) * spirv::MULS_PER_LOOP as f64,
            None => threads * 2.0 * spirv::FMAS_PER_LOOP as f64,
        };
        let (mut speeds, mut clocks) = (Vec::new(), Vec::new());
        for _ in 0..RUNS {
            let (seconds, mhz) = self.dispatch(vk, pipeline, loops, Some(clock))?;
            speeds.push(ops_per_loop * f64::from(loops) / seconds / 1e12);
            clocks.extend(mhz);
        }
        speeds.sort_by(f64::total_cmp);
        clocks.sort_unstable();
        Ok((speeds[RUNS / 2], clocks.get(clocks.len() / 2).copied()))
    }

    /// Run the shader once. The clock is read in the middle, while the card is busy.
    unsafe fn dispatch(&self, vk: &Vulkan, pipeline: Handle, loops: u32, clock: Option<&dyn Fn() -> Option<u32>>) -> Result<(f64, Option<u32>), String> {
        self.submit(vk, clock, &|commands| {
            self.use_pipeline(vk, commands, pipeline, self.set)?;
            call!(vk, "vkCmdPushConstants", (Handle, Handle, u32, u32, u32, *const u32), commands, self.layout, STAGE_COMPUTE, 0, 4, &loops);
            call!(vk, "vkCmdDispatch", (Handle, u32, u32, u32), commands, GROUPS, 1, 1);
            Ok(())
        })
    }

    unsafe fn use_pipeline(&self, vk: &Vulkan, commands: Handle, pipeline: Handle, set: Handle) -> Result<(), String> {
        call!(vk, "vkCmdBindPipeline", (Handle, u32, Handle), commands, 1, pipeline);
        call!(vk, "vkCmdBindDescriptorSets", (Handle, u32, Handle, u32, u32, *const Handle, u32, Ptr), commands, 1, self.layout, 0, 1, &set, 0, null());
        Ok(())
    }

    /// Record commands, run them and wait. Returns the seconds and the clock while they ran.
    unsafe fn submit(&self, vk: &Vulkan, clock: Option<&dyn Fn() -> Option<u32>>, record: &dyn Fn(Handle) -> Result<(), String>) -> Result<(f64, Option<u32>), String> {
        let begin = BeginInfo { s: 42, next: null(), flags: 1, inherit: null() };
        check("vkBeginCommandBuffer", call!(vk, "vkBeginCommandBuffer", (Handle, *const BeginInfo) -> i32, self.commands, &begin))?;
        record(self.commands)?;
        check("vkEndCommandBuffer", call!(vk, "vkEndCommandBuffer", (Handle) -> i32, self.commands))?;
        let submit = SubmitInfo { s: 4, next: null(), wait_count: 0, waits: null(), wait_stages: null(), count: 1, buffers: &self.commands, signal_count: 0, signals: null() };
        let start = Instant::now();
        check("vkQueueSubmit", call!(vk, "vkQueueSubmit", (Handle, u32, *const SubmitInfo, Handle) -> i32, self.queue, 1, &submit, self.fence))?;
        let mhz = clock.and_then(|read| {
            std::thread::sleep(Duration::from_secs_f64(RUN_SECONDS / 3.0));
            read()
        });
        let wait = call!(vk, "vkWaitForFences", (Handle, u32, *const Handle, u32, u64) -> i32, self.device, 1, &self.fence, 1, 10_000_000_000);
        let seconds = start.elapsed().as_secs_f64();
        if wait != 0 {
            return Err("The card did not finish the speed test in time.".into());
        }
        check("vkResetFences", call!(vk, "vkResetFences", (Handle, u32, *const Handle) -> i32, self.device, 1, &self.fence))?;
        Ok((seconds, mhz))
    }

    /// The driver frees everything that belongs to the device when the process ends.
    unsafe fn close(self, vk: &Vulkan) -> Result<(), String> {
        check("vkDeviceWaitIdle", call!(vk, "vkDeviceWaitIdle", (Handle) -> i32, self.device))
    }
}

/// Let the shader wait until everything before it (stage, kind of write) has been written.
unsafe fn barrier(vk: &Vulkan, commands: Handle, stage: u32, write: u32) -> Result<(), String> {
    let info = Barrier { s: 46, next: null(), from: write, to: 0x60 };
    call!(vk, "vkCmdPipelineBarrier", (Handle, u32, u32, u32, u32, *const Barrier, u32, Ptr, u32, Ptr), commands, stage, 0x800, 0, 1, &info, 0, null(), 0, null());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdict_needs_a_clear_value_and_an_idle_card() {
        // Measured on an unlocked RTX 4090: 99 % and 79 %.
        assert_eq!(classify(0.99, 0.79), "UNLOCKED");
        assert_eq!(classify(0.50, 0.79), "STOCK");
        // Both tests slow: another program uses the card.
        assert_eq!(classify(0.50, 0.40), "UNSURE");
        assert_eq!(classify(0.68, 0.79), "UNSURE");
    }

    #[test]
    fn a_busy_card_is_noticed() {
        assert!(is_busy(Some(94.0), 304.0));
        assert!(!is_busy(Some(232.0), 316.0));
        // Locked card: both tests are slower.
        assert!(!is_busy(Some(132.0), 158.0));
        assert!(!is_busy(None, 316.0));
    }

    #[test]
    fn the_peak_matches_the_nvidia_whitepaper() {
        for (sm, mhz, tflops) in [(68.0, 1635.0, 113.8), (84.0, 1860.0, 160.0), (128.0, 2520.0, 330.3)] {
            let peak: f64 = sm * mhz * 1e6 * TENSOR_OPS_PER_SM_CLOCK / 1e12;
            assert!((peak - tflops).abs() < 0.3, "{peak} {tflops}");
        }
    }

    #[test]
    fn the_matrix_that_fits_one_tensor_core_is_preferred() {
        let shape = |m, n, k, sum| MatrixInfo { s: 0, next: null(), m, n, k, a: FLOAT16, b: FLOAT16, c: sum, r: sum, saturating: 0, scope: SCOPE_SUBGROUP };
        let all = [shape(16, 16, 16, FLOAT32), shape(16, 8, 8, FLOAT32), shape(16, 8, 16, FLOAT32), shape(16, 8, 8, FLOAT16)];
        assert_eq!(pick_matrix(&all, true), Some(Matrix { m: 16, n: 8, k: 16, fp32_sum: true }));
        assert_eq!(pick_matrix(&all, false), Some(Matrix { m: 16, n: 8, k: 8, fp32_sum: false }));
        assert_eq!(pick_matrix(&all[..1], true), None);
    }

    #[test]
    fn the_large_test_needs_a_matching_matrix_size() {
        // What the driver reports for an RTX 4090.
        let shape = FlexibleInfo { s: 0, next: null(), m: 32, n: 32, k: 16, a: FLOAT16, b: FLOAT16, c: FLOAT32, r: FLOAT32, saturating: 0, scope: SCOPE_WORKGROUP, threads: 256 };
        assert!(TILES.iter().all(|t| fits(&shape, *t) && spirv::SIZE % t.m == 0 && spirv::SIZE % t.n == 0 && spirv::SIZE % t.k == 0));
        assert!(!fits(&FlexibleInfo { threads: 128, ..shape }, TILES[0]));
        assert!(!fits(&FlexibleInfo { r: FLOAT16, ..shape }, TILES[0]));
        assert!(!fits(&FlexibleInfo { k: 48, ..shape }, TILES[0]));
    }

    #[test]
    fn one_locked_card_decides_the_overall_result() {
        let gpu = |verdict: &str| GpuSpeed {
            name: "RTX".into(), pci_bus: 1, pci_device_id: 0x2684, sm_count: 128, sm_clock_mhz: Some(2445), matmul_tflops: Some(232.0), busy: false, tensor_tflops: 316.0,
            tensor_fp16_sum_tflops: None, shader_fp32_tflops: 63.0, percent_of_peak: Some(99.0), verdict: verdict.into(),
        };
        let report = |v: &[&str]| SpeedReport { ok: true, gpus: v.iter().map(|x| gpu(x)).collect(), error: None };
        let mut runs = std::array::from_fn(|_| report(&["UNLOCKED"]));
        runs[0].gpus[0].matmul_tflops=Some(245.0);
        runs[2].gpus[0].matmul_tflops=Some(237.0);
        assert_eq!(median_report(runs.clone()).gpus[0].matmul_tflops,Some(237.0));
        runs[0].gpus[0].busy=true;
        assert_eq!(median_report(runs.clone()).unlocked(),None);
        runs[1].gpus[0].pci_bus=12;
        assert!(!median_report(runs).ok);
        assert_eq!(report(&["UNLOCKED", "UNLOCKED"]).unlocked(), Some(true));
        assert_eq!(report(&["UNLOCKED", "STOCK"]).unlocked(), Some(false));
        assert_eq!(report(&["UNLOCKED", "UNSURE"]).unlocked(), None);
        assert_eq!(SpeedReport::default().unlocked(), None);
    }

    #[test]
    fn shaders_are_complete_spirv_modules() {
        let small = [None, Some(Matrix { m: 16, n: 8, k: 16, fp32_sum: true }), Some(Matrix { m: 16, n: 8, k: 8, fp32_sum: false })];
        for words in small.into_iter().map(spirv::build).chain(TILES.into_iter().map(spirv::build_matmul)) {
            assert_eq!(words[0], 0x0723_0203);
            // Walking over all instructions must end exactly at the end, on OpFunctionEnd.
            let (mut at, mut last) = (5, 0);
            while at < words.len() {
                last = words[at] & 0xffff;
                at += (words[at] >> 16) as usize;
            }
            assert_eq!((at, last), (words.len(), 56));
        }
    }
}
