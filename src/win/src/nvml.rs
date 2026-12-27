use crate::model::{
    config_gpu_matches_selector, get_config_dir, is_gtx16_no_tensor, load_user_config,
    load_user_config_for_write, lookup_gpu_device, resolve_clock_cap_presets, save_user_config_to,
    snap_clock_mhz, ClockCapTarget, ClockPresets,
};
use crate::win32;
use libloading::Library;
use serde::Serialize;
use std::collections::BTreeSet;
use std::env;
use std::ffi::{c_char, c_int, c_uint, c_ulong, c_ulonglong, c_void};
use std::path::PathBuf;

const NVML_SUCCESS: c_int = 0;
const NVML_ERROR_NO_PERMISSION: c_int = 7;
const NVML_CLOCK_GRAPHICS: c_uint = 0;
const NVML_CLOCK_SM: c_uint = 1;
const NVML_CLOCK_MEM: c_uint = 2;
const NVML_TEMPERATURE_GPU: c_uint = 0;
const NVML_CLOCKS_EVENT_REASON_SW_POWER_CAP: u64 = 0x0000_0000_0000_0004;

type NvmlDevice = *mut c_void;

#[repr(C)]
#[derive(Default)]
struct NvmlMemory {
    total: c_ulonglong,
    free: c_ulonglong,
    used: c_ulonglong,
}

#[repr(C)]
#[derive(Default)]
struct NvmlBar1Memory {
    bar1_total: c_ulonglong,
    bar1_free: c_ulonglong,
    bar1_used: c_ulonglong,
}

#[repr(C)]
#[derive(Default)]
struct NvmlUtilization {
    gpu: c_uint,
    memory: c_uint,
}

#[repr(C)]
struct NvmlPciInfo {
    bus_id_legacy: [c_char; 16],
    domain: c_uint,
    bus: c_uint,
    device: c_uint,
    pci_device_id: c_uint,
    pci_sub_system_id: c_uint,
    bus_id: [c_char; 32],
}

impl Default for NvmlPciInfo {
    fn default() -> Self {
        Self {
            bus_id_legacy: [0; 16],
            domain: 0,
            bus: 0,
            device: 0,
            pci_device_id: 0,
            pci_sub_system_id: 0,
            bus_id: [0; 32],
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct GpuTelemetry {
    pub index: u32,
    pub uuid: String,
    pub name: String,
    pub pci_bus_id: String,
    pub pci_vendor_id: u16,
    pub pci_device_id: u16,
    /// Maker and model of the card, for example 09E21028. It is no serial number.
    pub pci_subsystem: Option<String>,
    pub arch_family: Option<String>,
    pub known_label: Option<String>,
    pub supported_for_unlock: bool,
    pub is_gtx16_no_tensor: bool,
    pub driver_version: Option<String>,
    pub vbios_version: Option<String>,
    pub fb_total_mib: Option<u64>,
    pub fb_used_mib: Option<u64>,
    pub bar1_total_mib: Option<u64>,
    pub rebar_active: Option<bool>,
    pub utilization_gpu_pct: Option<u32>,
    pub utilization_mem_pct: Option<u32>,
    pub temp_c: Option<u32>,
    pub pcie_gen: Option<u32>,
    pub pcie_width: Option<u32>,
    pub pcie_max_gen: Option<u32>,
    pub pcie_max_width: Option<u32>,
    pub power_draw_w: Option<f64>,
    pub power_limit_w: Option<f64>,
    pub power_default_w: Option<f64>,
    pub power_min_w: Option<f64>,
    pub power_max_w: Option<f64>,
    pub eco_w: Option<u32>,
    pub stock_w: Option<u32>,
    pub power_adjustable: bool,
    pub sm_clock_mhz: Option<u32>,
    pub graphics_clock_mhz: Option<u32>,
    pub mem_clock_mhz: Option<u32>,
    pub max_sm_clock_mhz: Option<u32>,
    pub min_sm_clock_mhz: Option<u32>,
    pub supported_graphics_clocks_mhz: Vec<u32>,
    pub clock_adjustable: bool,
    pub efficiency_mhz: Option<u32>,
    pub sweetspot_mhz: Option<u32>,
    pub is_ada: bool,
    pub sw_power_cap: Option<bool>,
    pub lock_enabled: bool,
    pub locked_min_mhz: Option<u32>,
    pub locked_max_mhz: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TelemetryReport {
    pub nvml_available: bool,
    pub nvml_path: Option<String>,
    pub driver_version: Option<String>,
    pub gpus: Vec<GpuTelemetry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub struct NvmlSession {
    lib: Library,
    loaded_path: String,
    initialized: bool,
}

impl NvmlSession {
    pub fn open() -> Result<Self, String> {
        let candidates = nvml_candidate_paths();
        let mut last_err = String::from("nvml.dll not found");
        for path in candidates {
            if !path.is_file() && path.to_string_lossy() != "nvml.dll" {
                continue;
            }
            unsafe {
                match Library::new(&path) {
                    Ok(lib) => {
                        let init_res = Self::call_init(&lib);
                        match init_res {
                            Ok(()) => {
                                return Ok(Self {
                                    lib,
                                    loaded_path: path.to_string_lossy().into_owned(),
                                    initialized: true,
                                });
                            }
                            Err(e) => last_err = e,
                        }
                    }
                    Err(e) => {
                        last_err = format!("failed to load {}: {e}", path.display());
                    }
                }
            }
        }
        Err(last_err)
    }

    unsafe fn call_init(lib: &Library) -> Result<(), String> {
        let func: libloading::Symbol<unsafe extern "C" fn() -> c_int> = lib
            .get(b"nvmlInit_v2\0")
            .or_else(|_| lib.get(b"nvmlInit\0"))
            .map_err(|e| format!("missing nvmlInit symbol: {e}"))?;
        let rc = func();
        if rc == NVML_SUCCESS {
            Ok(())
        } else {
            Err(format!("nvmlInit_v2 failed with code {rc}"))
        }
    }

    pub fn driver_version(&self) -> Option<String> {
        unsafe {
            let func: libloading::Symbol<unsafe extern "C" fn(*mut c_char, c_uint) -> c_int> =
                self.lib.get(b"nvmlSystemGetDriverVersion\0").ok()?;
            let mut buf = [0u8; 96];
            if func(buf.as_mut_ptr() as *mut c_char, buf.len() as c_uint) == NVML_SUCCESS {
                c_buf_to_string(&buf)
            } else {
                None
            }
        }
    }

    pub fn device_count(&self) -> Result<u32, String> {
        unsafe {
            let func: libloading::Symbol<unsafe extern "C" fn(*mut c_uint) -> c_int> = self
                .lib
                .get(b"nvmlDeviceGetCount_v2\0")
                .or_else(|_| self.lib.get(b"nvmlDeviceGetCount\0"))
                .map_err(|e| format!("missing nvmlDeviceGetCount: {e}"))?;
            let mut count: c_uint = 0;
            let rc = func(&mut count);
            if rc != NVML_SUCCESS {
                return Err(format!("nvmlDeviceGetCount failed with code {rc}"));
            }
            Ok(count)
        }
    }

    pub fn query_all(&self, selector: Option<&str>) -> TelemetryReport {
        let driver = self.driver_version();
        let count = match self.device_count() {
            Ok(c) => c,
            Err(e) => {
                return TelemetryReport {
                    nvml_available: false,
                    nvml_path: Some(self.loaded_path.clone()),
                    driver_version: driver,
                    gpus: Vec::new(),
                    error: Some(e),
                };
            }
        };

        let mut gpus = Vec::new();
        for idx in 0..count {
            if let Ok(t) = self.query_gpu_by_index(idx, driver.clone()) {
                gpus.push(t);
            }
        }

        if let Some(sel) = selector {
            gpus.retain(|g| matches_gpu_selector(g, sel));
        }

        TelemetryReport {
            nvml_available: true,
            nvml_path: Some(self.loaded_path.clone()),
            driver_version: driver,
            gpus,
            error: None,
        }
    }

    /// Current SM clock of the card on this PCI bus, for the speed test.
    pub fn live_sm_clock(&self, pci_bus: u32) -> Option<u32> {
        (0..self.device_count().ok()?)
            .filter_map(|i| self.device_handle_by_index(i).ok())
            .find(|dev| self.get_pci_info(*dev).is_some_and(|pci| pci.bus == pci_bus))
            .and_then(|dev| self.get_clock(dev, NVML_CLOCK_SM))
    }

    fn device_handle_by_index(&self, idx: u32) -> Result<NvmlDevice, String> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(c_uint, *mut NvmlDevice) -> c_int,
            > = self
                .lib
                .get(b"nvmlDeviceGetHandleByIndex_v2\0")
                .or_else(|_| self.lib.get(b"nvmlDeviceGetHandleByIndex\0"))
                .map_err(|e| format!("missing nvmlDeviceGetHandleByIndex: {e}"))?;
            let mut dev: NvmlDevice = std::ptr::null_mut();
            let rc = func(idx, &mut dev);
            if rc != NVML_SUCCESS || dev.is_null() {
                return Err(format!("GPU index {idx} unavailable (nvml rc={rc})"));
            }
            Ok(dev)
        }
    }

    fn query_gpu_by_index(
        &self,
        idx: u32,
        driver_version: Option<String>,
    ) -> Result<GpuTelemetry, String> {
        let dev = self.device_handle_by_index(idx)?;
        let name = self
            .get_string(dev, b"nvmlDeviceGetName\0", 96)
            .unwrap_or_else(|| format!("NVIDIA GPU #{idx}"));
        let uuid = self
            .get_string(dev, b"nvmlDeviceGetUUID\0", 96)
            .unwrap_or_else(|| idx.to_string());
        let vbios_version = self.get_string(dev, b"nvmlDeviceGetVbiosVersion\0", 64);

        let pci = self.get_pci_info(dev).unwrap_or_default();
        let pci_vendor_id = (pci.pci_device_id & 0xFFFF) as u16;
        let pci_device_id = ((pci.pci_device_id >> 16) & 0xFFFF) as u16;
        let pci_bus_id = c_signed_buf_to_string(&pci.bus_id).unwrap_or_default();

        let known = lookup_gpu_device(pci_device_id);
        let is_gtx16 = is_gtx16_no_tensor(&name);

        let mem = self.get_memory_info(dev);
        let bar1 = self.get_bar1_info(dev);
        let fb_total_mib = mem.as_ref().map(|m| m.total / (1024 * 1024));
        let fb_used_mib = mem.as_ref().map(|m| m.used / (1024 * 1024));
        let bar1_total_mib = bar1.as_ref().map(|b| b.bar1_total / (1024 * 1024));
        let rebar_active = match (bar1_total_mib, fb_total_mib) {
            (Some(b1), Some(fb)) => Some(b1 > 1024 || b1 >= fb),
            (Some(b1), None) => Some(b1 > 1024),
            _ => None,
        };

        let util = self.get_utilization(dev);
        let temp_c = self.get_temperature(dev);
        let pcie_gen = self.get_u32_query(dev, b"nvmlDeviceGetCurrPcieLinkGeneration\0");
        let pcie_width = self.get_u32_query(dev, b"nvmlDeviceGetCurrPcieLinkWidth\0");
        let pcie_max_gen = self.get_u32_query(dev, b"nvmlDeviceGetMaxPcieLinkGeneration\0");
        let pcie_max_width = self.get_u32_query(dev, b"nvmlDeviceGetMaxPcieLinkWidth\0");

        let power_draw_w = self
            .get_u32_query(dev, b"nvmlDeviceGetPowerUsage\0")
            .map(|mw| mw as f64 / 1000.0);
        let power_limit_w = self
            .get_u32_query(dev, b"nvmlDeviceGetPowerManagementLimit\0")
            .or_else(|| self.get_u32_query(dev, b"nvmlDeviceGetEnforcedPowerLimit\0"))
            .map(|mw| mw as f64 / 1000.0);
        let power_default_w = self
            .get_u32_query(dev, b"nvmlDeviceGetPowerManagementDefaultLimit\0")
            .map(|mw| mw as f64 / 1000.0);
        let (power_min_w, power_max_w) = self
            .get_power_constraints(dev)
            .map(|(min_mw, max_mw)| (Some(min_mw as f64 / 1000.0), Some(max_mw as f64 / 1000.0)))
            .unwrap_or((None, None));

        let def_or_cur = power_default_w.or(power_limit_w);
        let (power_adjustable, stock_w, eco_w) = match (power_min_w, power_max_w) {
            (Some(min_w), Some(max_w)) if max_w > min_w => {
                let base = def_or_cur.unwrap_or((min_w + max_w) / 2.0);
                let lo = min_w.round() as i64;
                let hi = max_w.round() as i64;
                let stock = (base.round() as i64).clamp(lo, hi) as u32;
                let eco = ((base * 0.78).round() as i64).clamp(lo, hi) as u32;
                (true, Some(stock), Some(eco))
            }
            _ => (false, def_or_cur.map(|v| v.round() as u32), None),
        };

        let sm_clock_mhz = self.get_clock(dev, NVML_CLOCK_SM);
        let graphics_clock_mhz = self.get_clock(dev, NVML_CLOCK_GRAPHICS);
        let mem_clock_mhz = self.get_clock(dev, NVML_CLOCK_MEM);
        let max_clock_direct = self.get_max_clock(dev, NVML_CLOCK_GRAPHICS);
        let supported_clocks = self.get_supported_graphics_clocks(dev);

        let min_sm_clock_mhz = supported_clocks
            .first()
            .copied()
            .or_else(|| max_clock_direct.filter(|&m| m > 400).map(|_| 210));
        let max_sm_clock_mhz = supported_clocks.last().copied().or(max_clock_direct);

        let (clock_adjustable, presets): (bool, Option<ClockPresets>) =
            match (min_sm_clock_mhz, max_sm_clock_mhz) {
                (Some(min_c), Some(max_c)) if max_c > min_c => (
                    true,
                    Some(resolve_clock_cap_presets(&name, min_c, max_c, &supported_clocks)),
                ),
                _ => (false, None),
            };

        let sw_power_cap = self
            .get_clock_event_reasons(dev)
            .map(|mask| (mask & NVML_CLOCKS_EVENT_REASON_SW_POWER_CAP) != 0);

        let cfg = load_user_config();
        let lock_match = cfg.clock_lock.enabled
            && config_gpu_matches_selector(&cfg.clock_lock.gpu_index, idx, Some(&uuid));

        Ok(GpuTelemetry {
            index: idx,
            uuid,
            name,
            pci_bus_id,
            pci_vendor_id,
            pci_device_id,
            pci_subsystem: (pci.pci_sub_system_id != 0).then(|| format!("{:08X}", pci.pci_sub_system_id)),
            arch_family: known.map(|k| k.arch.as_str().to_string()),
            known_label: known.map(|k| k.label.to_string()),
            supported_for_unlock: known.is_some() && !is_gtx16,
            is_gtx16_no_tensor: is_gtx16,
            driver_version,
            vbios_version,
            fb_total_mib,
            fb_used_mib,
            bar1_total_mib,
            rebar_active,
            utilization_gpu_pct: util.as_ref().map(|u| u.gpu),
            utilization_mem_pct: util.as_ref().map(|u| u.memory),
            temp_c,
            pcie_gen,
            pcie_width,
            pcie_max_gen,
            pcie_max_width,
            power_draw_w,
            power_limit_w,
            power_default_w,
            power_min_w,
            power_max_w,
            eco_w,
            stock_w,
            power_adjustable,
            sm_clock_mhz,
            graphics_clock_mhz,
            mem_clock_mhz,
            max_sm_clock_mhz,
            min_sm_clock_mhz,
            supported_graphics_clocks_mhz: supported_clocks,
            clock_adjustable,
            efficiency_mhz: presets.as_ref().map(|p| p.efficiency_mhz),
            sweetspot_mhz: presets.as_ref().map(|p| p.sweetspot_mhz),
            is_ada: presets.as_ref().is_some_and(|p| p.is_ada),
            sw_power_cap,
            lock_enabled: lock_match,
            locked_min_mhz: if lock_match { cfg.clock_lock.min_mhz } else { None },
            locked_max_mhz: if lock_match { cfg.clock_lock.max_mhz } else { None },
        })
    }

    pub fn resolve_target(&self, selector: Option<&str>) -> Result<GpuTelemetry, String> {
        let rep = self.query_all(selector);
        if let Some(err) = rep.error {
            return Err(err);
        }
        rep.gpus
            .into_iter()
            .next()
            .ok_or_else(|| match selector {
                Some(s) => format!("No matching NVIDIA GPU found for selector '{s}'."),
                None => "No NVIDIA GPU detected via NVML.".to_string(),
            })
    }

    pub fn set_power_limit(
        &self,
        selector: Option<&str>,
        watts: u32,
        dry_run: bool,
        allow_uac: bool,
    ) -> Result<PowerActionResult, String> {
        let gpu = self.resolve_target(selector)?;
        if !gpu.power_adjustable {
            return Err(format!("Power limit adjustment unavailable for {}", gpu.name));
        }
        let min_w = gpu.power_min_w.unwrap_or(0.0).ceil() as u32;
        let max_w = gpu.power_max_w.unwrap_or(0.0).floor() as u32;
        if min_w > max_w || max_w == 0 {
            return Err(format!("Invalid power limit range ({min_w}..{max_w} W) for {}", gpu.name));
        }
        let target = watts.clamp(min_w, max_w);
        if dry_run {
            return Ok(PowerActionResult {
                dry_run: true,
                applied: false,
                method: "dry-run".to_string(),
                gpu_index: gpu.index,
                gpu_uuid: gpu.uuid,
                gpu_name: gpu.name,
                action: "set-limit".to_string(),
                watts: Some(target),
                min_mhz: None,
                max_mhz: None,
                message: format!("Dry-run: would set power limit to {target} W (bounds {min_w}..{max_w} W)."),
            });
        }

        let dev = self.device_handle_by_index(gpu.index)?;
        let rc = unsafe {
            let func: libloading::Symbol<unsafe extern "C" fn(NvmlDevice, c_uint) -> c_int> =
                self.lib
                    .get(b"nvmlDeviceSetPowerManagementLimit\0")
                    .map_err(|e| format!("missing nvmlDeviceSetPowerManagementLimit: {e}"))?;
            func(dev, target * 1000)
        };
        if rc == NVML_SUCCESS {
            return Ok(PowerActionResult {
                dry_run: false,
                applied: true,
                method: "nvml".to_string(),
                gpu_index: gpu.index,
                gpu_uuid: gpu.uuid,
                gpu_name: gpu.name,
                action: "set-limit".to_string(),
                watts: Some(target),
                min_mhz: None,
                max_mhz: None,
                message: format!("Power limit set to {target} W via NVML."),
            });
        }
        if rc == NVML_ERROR_NO_PERMISSION && allow_uac && !win32::is_elevated() {
            win32::run_elevated_nvidia_smi(&["-i", &gpu.uuid, "-pl", &target.to_string()])?;
            return Ok(PowerActionResult {
                dry_run: false,
                applied: true,
                method: "uac-nvidia-smi".to_string(),
                gpu_index: gpu.index,
                gpu_uuid: gpu.uuid,
                gpu_name: gpu.name,
                action: "set-limit".to_string(),
                watts: Some(target),
                min_mhz: None,
                max_mhz: None,
                message: format!("Power limit set to {target} W via elevated nvidia-smi."),
            });
        }
        Err(nvml_error_message("nvmlDeviceSetPowerManagementLimit", rc))
    }

    pub fn set_locked_clocks(
        &self,
        selector: Option<&str>,
        min_mhz: Option<u32>,
        target: ClockCapTarget,
        dry_run: bool,
        allow_uac: bool,
    ) -> Result<PowerActionResult, String> {
        let gpu = self.resolve_target(selector)?;
        if !gpu.clock_adjustable {
            return Err(format!("SM clock locking is not supported for {}", gpu.name));
        }
        let target_max = match target {
            ClockCapTarget::Max(mhz) => mhz,
            ClockCapTarget::Efficiency => gpu
                .efficiency_mhz
                .ok_or_else(|| format!("Efficiency clock preset unavailable for {}", gpu.name))?,
            ClockCapTarget::Sweetspot => gpu
                .sweetspot_mhz
                .ok_or_else(|| format!("Sweetspot clock preset unavailable for {}", gpu.name))?,
        };
        let lo = gpu.min_sm_clock_mhz.unwrap_or(210);
        let hi = gpu.max_sm_clock_mhz.unwrap_or(target_max);
        let snapped_max = snap_clock_mhz(target_max, &gpu.supported_graphics_clocks_mhz, lo, hi);
        let snapped_min = min_mhz
            .map(|m| snap_clock_mhz(m, &gpu.supported_graphics_clocks_mhz, lo, hi))
            .unwrap_or(lo)
            .min(snapped_max);

        if dry_run {
            let preset_note = match target {
                ClockCapTarget::Max(_) => String::new(),
                ClockCapTarget::Efficiency => " (Max Eff preset)".to_string(),
                ClockCapTarget::Sweetspot => " (Sweetspot preset)".to_string(),
            };
            return Ok(PowerActionResult {
                dry_run: true,
                applied: false,
                method: "dry-run".to_string(),
                gpu_index: gpu.index,
                gpu_uuid: gpu.uuid,
                gpu_name: gpu.name,
                action: "set-clocks".to_string(),
                watts: None,
                min_mhz: Some(snapped_min),
                max_mhz: Some(snapped_max),
                message: format!(
                    "Dry-run: would lock SM clocks to {snapped_min}..{snapped_max} MHz{preset_note}."
                ),
            });
        }

        let dev = self.device_handle_by_index(gpu.index)?;
        let rc = unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, c_uint, c_uint) -> c_int,
            > = self
                .lib
                .get(b"nvmlDeviceSetGpuLockedClocks\0")
                .map_err(|e| format!("missing nvmlDeviceSetGpuLockedClocks: {e}"))?;
            func(dev, snapped_min, snapped_max)
        };
        if rc == NVML_SUCCESS {
            sync_clock_lock_config(&gpu.uuid, true, Some(snapped_min), Some(snapped_max));
            return Ok(PowerActionResult {
                dry_run: false,
                applied: true,
                method: "nvml".to_string(),
                gpu_index: gpu.index,
                gpu_uuid: gpu.uuid,
                gpu_name: gpu.name,
                action: "set-clocks".to_string(),
                watts: None,
                min_mhz: Some(snapped_min),
                max_mhz: Some(snapped_max),
                message: format!("SM clock cap set to {snapped_min}..{snapped_max} MHz via NVML."),
            });
        }
        if rc == NVML_ERROR_NO_PERMISSION && allow_uac && !win32::is_elevated() {
            let range = format!("{snapped_min},{snapped_max}");
            win32::run_elevated_nvidia_smi(&["-i", &gpu.uuid, "-lgc", &range])?;
            sync_clock_lock_config(&gpu.uuid, true, Some(snapped_min), Some(snapped_max));
            return Ok(PowerActionResult {
                dry_run: false,
                applied: true,
                method: "uac-nvidia-smi".to_string(),
                gpu_index: gpu.index,
                gpu_uuid: gpu.uuid,
                gpu_name: gpu.name,
                action: "set-clocks".to_string(),
                watts: None,
                min_mhz: Some(snapped_min),
                max_mhz: Some(snapped_max),
                message: format!(
                    "SM clock cap set to {snapped_min}..{snapped_max} MHz via elevated nvidia-smi."
                ),
            });
        }
        Err(nvml_error_message("nvmlDeviceSetGpuLockedClocks", rc))
    }

    pub fn reset_locked_clocks(
        &self,
        selector: Option<&str>,
        dry_run: bool,
        allow_uac: bool,
    ) -> Result<PowerActionResult, String> {
        let gpu = self.resolve_target(selector)?;
        if dry_run {
            return Ok(PowerActionResult {
                dry_run: true,
                applied: false,
                method: "dry-run".to_string(),
                gpu_index: gpu.index,
                gpu_uuid: gpu.uuid,
                gpu_name: gpu.name,
                action: "reset-clocks".to_string(),
                watts: None,
                min_mhz: None,
                max_mhz: None,
                message: "Dry-run: would reset SM clock lock (-rgc).".to_string(),
            });
        }

        let dev = self.device_handle_by_index(gpu.index)?;
        let rc = unsafe {
            let func: libloading::Symbol<unsafe extern "C" fn(NvmlDevice) -> c_int> = self
                .lib
                .get(b"nvmlDeviceResetGpuLockedClocks\0")
                .map_err(|e| format!("missing nvmlDeviceResetGpuLockedClocks: {e}"))?;
            func(dev)
        };
        if rc == NVML_SUCCESS {
            sync_clock_lock_config(&gpu.uuid, false, None, None);
            return Ok(PowerActionResult {
                dry_run: false,
                applied: true,
                method: "nvml".to_string(),
                gpu_index: gpu.index,
                gpu_uuid: gpu.uuid,
                gpu_name: gpu.name,
                action: "reset-clocks".to_string(),
                watts: None,
                min_mhz: None,
                max_mhz: None,
                message: "SM clock cap reset (Free) via NVML.".to_string(),
            });
        }
        if rc == NVML_ERROR_NO_PERMISSION && allow_uac && !win32::is_elevated() {
            win32::run_elevated_nvidia_smi(&["-i", &gpu.uuid, "-rgc"])?;
            sync_clock_lock_config(&gpu.uuid, false, None, None);
            return Ok(PowerActionResult {
                dry_run: false,
                applied: true,
                method: "uac-nvidia-smi".to_string(),
                gpu_index: gpu.index,
                gpu_uuid: gpu.uuid,
                gpu_name: gpu.name,
                action: "reset-clocks".to_string(),
                watts: None,
                min_mhz: None,
                max_mhz: None,
                message: "SM clock cap reset (Free) via elevated nvidia-smi.".to_string(),
            });
        }
        Err(nvml_error_message("nvmlDeviceResetGpuLockedClocks", rc))
    }

    fn get_string(&self, dev: NvmlDevice, sym: &[u8], cap: usize) -> Option<String> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, *mut c_char, c_uint) -> c_int,
            > = self.lib.get(sym).ok()?;
            let mut buf = vec![0u8; cap];
            if func(dev, buf.as_mut_ptr() as *mut c_char, cap as c_uint) == NVML_SUCCESS {
                c_buf_to_string(&buf)
            } else {
                None
            }
        }
    }

    fn get_pci_info(&self, dev: NvmlDevice) -> Option<NvmlPciInfo> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, *mut NvmlPciInfo) -> c_int,
            > = self
                .lib
                .get(b"nvmlDeviceGetPciInfo_v3\0")
                .or_else(|_| self.lib.get(b"nvmlDeviceGetPciInfo_v2\0"))
                .ok()?;
            let mut info = NvmlPciInfo::default();
            if func(dev, &mut info) == NVML_SUCCESS {
                Some(info)
            } else {
                None
            }
        }
    }

    fn get_memory_info(&self, dev: NvmlDevice) -> Option<NvmlMemory> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, *mut NvmlMemory) -> c_int,
            > = self.lib.get(b"nvmlDeviceGetMemoryInfo\0").ok()?;
            let mut mem = NvmlMemory::default();
            if func(dev, &mut mem) == NVML_SUCCESS {
                Some(mem)
            } else {
                None
            }
        }
    }

    fn get_bar1_info(&self, dev: NvmlDevice) -> Option<NvmlBar1Memory> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, *mut NvmlBar1Memory) -> c_int,
            > = self.lib.get(b"nvmlDeviceGetBAR1MemoryInfo\0").ok()?;
            let mut info = NvmlBar1Memory::default();
            if func(dev, &mut info) == NVML_SUCCESS {
                Some(info)
            } else {
                None
            }
        }
    }

    fn get_utilization(&self, dev: NvmlDevice) -> Option<NvmlUtilization> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, *mut NvmlUtilization) -> c_int,
            > = self.lib.get(b"nvmlDeviceGetUtilizationRates\0").ok()?;
            let mut util = NvmlUtilization::default();
            if func(dev, &mut util) == NVML_SUCCESS {
                Some(util)
            } else {
                None
            }
        }
    }

    fn get_temperature(&self, dev: NvmlDevice) -> Option<u32> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, c_uint, *mut c_uint) -> c_int,
            > = self.lib.get(b"nvmlDeviceGetTemperature\0").ok()?;
            let mut temp = 0u32;
            if func(dev, NVML_TEMPERATURE_GPU, &mut temp) == NVML_SUCCESS {
                Some(temp)
            } else {
                None
            }
        }
    }

    fn get_u32_query(&self, dev: NvmlDevice, sym: &[u8]) -> Option<u32> {
        unsafe {
            let func: libloading::Symbol<unsafe extern "C" fn(NvmlDevice, *mut c_uint) -> c_int> =
                self.lib.get(sym).ok()?;
            let mut val = 0u32;
            if func(dev, &mut val) == NVML_SUCCESS {
                Some(val)
            } else {
                None
            }
        }
    }

    fn get_power_constraints(&self, dev: NvmlDevice) -> Option<(u32, u32)> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, *mut c_uint, *mut c_uint) -> c_int,
            > = self
                .lib
                .get(b"nvmlDeviceGetPowerManagementLimitConstraints\0")
                .ok()?;
            let mut min_mw = 0u32;
            let mut max_mw = 0u32;
            if func(dev, &mut min_mw, &mut max_mw) == NVML_SUCCESS {
                Some((min_mw, max_mw))
            } else {
                None
            }
        }
    }

    fn get_clock(&self, dev: NvmlDevice, clock_type: c_uint) -> Option<u32> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, c_uint, *mut c_uint) -> c_int,
            > = self.lib.get(b"nvmlDeviceGetClockInfo\0").ok()?;
            let mut val = 0u32;
            if func(dev, clock_type, &mut val) == NVML_SUCCESS {
                Some(val)
            } else {
                None
            }
        }
    }

    fn get_max_clock(&self, dev: NvmlDevice, clock_type: c_uint) -> Option<u32> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, c_uint, *mut c_uint) -> c_int,
            > = self.lib.get(b"nvmlDeviceGetMaxClockInfo\0").ok()?;
            let mut val = 0u32;
            if func(dev, clock_type, &mut val) == NVML_SUCCESS {
                Some(val)
            } else {
                None
            }
        }
    }

    fn get_clock_event_reasons(&self, dev: NvmlDevice) -> Option<u64> {
        unsafe {
            let func: libloading::Symbol<
                unsafe extern "C" fn(NvmlDevice, *mut c_ulonglong) -> c_int,
            > = self
                .lib
                .get(b"nvmlDeviceGetCurrentClocksEventReasons\0")
                .or_else(|_| self.lib.get(b"nvmlDeviceGetCurrentClocksThrottleReasons\0"))
                .ok()?;
            let mut reasons = 0u64;
            if func(dev, &mut reasons) == NVML_SUCCESS {
                Some(reasons)
            } else {
                None
            }
        }
    }

    fn get_supported_graphics_clocks(&self, dev: NvmlDevice) -> Vec<u32> {
        unsafe {
            let Ok(mem_fn): Result<
                libloading::Symbol<
                    unsafe extern "C" fn(NvmlDevice, *mut c_uint, *mut c_uint) -> c_int,
                >,
                _,
            > = self.lib.get(b"nvmlDeviceGetSupportedMemoryClocks\0")
            else {
                return Vec::new();
            };
            let Ok(gfx_fn): Result<
                libloading::Symbol<
                    unsafe extern "C" fn(
                        NvmlDevice,
                        c_uint,
                        *mut c_uint,
                        *mut c_uint,
                    ) -> c_int,
                >,
                _,
            > = self.lib.get(b"nvmlDeviceGetSupportedGraphicsClocks\0")
            else {
                return Vec::new();
            };

            let mut mem_count: c_uint = 64;
            let mut mem_clocks = vec![0u32; mem_count as usize];
            let mut rc = mem_fn(dev, &mut mem_count, mem_clocks.as_mut_ptr());
            if rc == 3 && mem_count > 64 {
                mem_clocks.resize(mem_count as usize, 0);
                rc = mem_fn(dev, &mut mem_count, mem_clocks.as_mut_ptr());
            }
            if rc != NVML_SUCCESS || mem_count == 0 {
                return Vec::new();
            }
            mem_clocks.truncate(mem_count as usize);

            let mut all = BTreeSet::new();
            let mut gfx_buf = vec![0u32; 512];
            for mem_mhz in mem_clocks {
                let mut gfx_count = gfx_buf.len() as c_uint;
                let mut grc = gfx_fn(dev, mem_mhz, &mut gfx_count, gfx_buf.as_mut_ptr());
                if grc == 3 && gfx_count as usize > gfx_buf.len() {
                    gfx_buf.resize(gfx_count as usize, 0);
                    grc = gfx_fn(dev, mem_mhz, &mut gfx_count, gfx_buf.as_mut_ptr());
                }
                if grc == NVML_SUCCESS {
                    let valid_count = (gfx_count as usize).min(gfx_buf.len());
                    for &clk in &gfx_buf[..valid_count] {
                        if clk > 0 {
                            all.insert(clk);
                        }
                    }
                }
            }
            all.into_iter().collect()
        }
    }
}

impl Drop for NvmlSession {
    fn drop(&mut self) {
        if self.initialized {
            unsafe {
                if let Ok(func) = self
                    .lib
                    .get::<unsafe extern "C" fn() -> c_int>(b"nvmlShutdown\0")
                {
                    let _ = func();
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PowerActionResult {
    pub dry_run: bool,
    pub applied: bool,
    pub method: String,
    pub gpu_index: u32,
    pub gpu_uuid: String,
    pub gpu_name: String,
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watts: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mhz: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mhz: Option<u32>,
    pub message: String,
}

fn sync_clock_lock_config(
    gpu_uuid: &str,
    enabled: bool,
    min_mhz: Option<u32>,
    max_mhz: Option<u32>,
) {
    let dir = get_config_dir();
    let mut cfg = load_user_config_for_write(&dir);
    cfg.clock_lock.gpu_index = Some(serde_json::Value::String(gpu_uuid.to_string()));
    cfg.clock_lock.enabled = enabled;
    if enabled {
        cfg.clock_lock.min_mhz = min_mhz;
        cfg.clock_lock.max_mhz = max_mhz;
    } else {
        cfg.clock_lock.min_mhz = None;
        cfg.clock_lock.max_mhz = None;
    }
    let _ = save_user_config_to(&dir, &cfg);
}

fn nvml_candidate_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(sys_root) = env::var("SystemRoot") {
        if !sys_root.trim().is_empty() {
            out.push(PathBuf::from(&sys_root).join("System32").join("nvml.dll"));
        }
    } else {
        out.push(PathBuf::from(r"C:\Windows\System32\nvml.dll"));
    }
    if let Ok(pf) = env::var("ProgramFiles") {
        if !pf.trim().is_empty() {
            out.push(
                PathBuf::from(pf)
                    .join("NVIDIA Corporation")
                    .join("NVSMI")
                    .join("nvml.dll"),
            );
        }
    }
    out
}

fn matches_gpu_selector(gpu: &GpuTelemetry, selector: &str) -> bool {
    let s = selector.trim();
    if let Ok(idx) = s.parse::<u32>() {
        return gpu.index == idx;
    }
    let bare_uuid = gpu.uuid.strip_prefix("GPU-").unwrap_or(&gpu.uuid);
    gpu.uuid.eq_ignore_ascii_case(s)
        || bare_uuid.eq_ignore_ascii_case(s)
        || format!("GPU-{bare_uuid}").eq_ignore_ascii_case(s)
        || gpu.pci_bus_id.eq_ignore_ascii_case(s)
}

fn nvml_error_message(op: &str, rc: c_int) -> String {
    match rc {
        4 => format!("{op}: not supported on this GPU/driver (NVML rc=4)"),
        7 => format!(
            "{op}: permission denied — run as Administrator or pass --elevate (NVML rc=7)"
        ),
        _ => format!("{op} failed (NVML rc={rc})"),
    }
}

fn c_buf_to_string(buf: &[u8]) -> Option<String> {
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let s = String::from_utf8_lossy(&buf[..end]).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn c_signed_buf_to_string(buf: &[c_char]) -> Option<String> {
    let bytes: &[u8] =
        unsafe { std::slice::from_raw_parts(buf.as_ptr() as *const u8, buf.len()) };
    c_buf_to_string(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_signed_buf_handles_unterminated_and_empty_buffers() {
        assert_eq!(c_signed_buf_to_string(&[]), None);
        assert_eq!(c_signed_buf_to_string(&[0, 65]), None);
        let unterminated: Vec<c_char> = b"GPU-1234".iter().map(|&b| b as c_char).collect();
        assert_eq!(c_signed_buf_to_string(&unterminated).as_deref(), Some("GPU-1234"));
    }

    #[test]
    fn nvml_candidates_never_include_bare_dll_name() {
        for cand in nvml_candidate_paths() {
            assert!(cand.is_absolute(), "expected absolute path, got {cand:?}");
        }
    }

    #[test]
    fn gpu_selector_matches_index_bare_uuid_prefixed_uuid_and_bdf() {
        let gpu = GpuTelemetry {
            index: 1,
            uuid: "GPU-aaaa-bbbb".into(),
            name: "Test GPU".into(),
            pci_bus_id: "0000:01:00.0".into(),
            pci_vendor_id: 0x10de,
            pci_device_id: 0x2684,
            pci_subsystem: None,
            arch_family: None,
            known_label: None,
            supported_for_unlock: true,
            is_gtx16_no_tensor: false,
            driver_version: None,
            vbios_version: None,
            fb_total_mib: None,
            fb_used_mib: None,
            bar1_total_mib: None,
            rebar_active: None,
            utilization_gpu_pct: None,
            utilization_mem_pct: None,
            temp_c: None,
            pcie_gen: None,
            pcie_width: None,
            pcie_max_gen: None,
            pcie_max_width: None,
            power_draw_w: None,
            power_limit_w: None,
            power_default_w: None,
            power_min_w: None,
            power_max_w: None,
            eco_w: None,
            stock_w: None,
            power_adjustable: false,
            sm_clock_mhz: None,
            graphics_clock_mhz: None,
            mem_clock_mhz: None,
            max_sm_clock_mhz: None,
            min_sm_clock_mhz: None,
            supported_graphics_clocks_mhz: Vec::new(),
            clock_adjustable: false,
            efficiency_mhz: None,
            sweetspot_mhz: None,
            is_ada: true,
            sw_power_cap: Some(false),
            lock_enabled: false,
            locked_min_mhz: None,
            locked_max_mhz: None,
        };
        assert!(matches_gpu_selector(&gpu, "1"));
        assert!(matches_gpu_selector(&gpu, "GPU-aaaa-bbbb"));
        assert!(matches_gpu_selector(&gpu, "aaaa-bbbb"));
        assert!(matches_gpu_selector(&gpu, "0000:01:00.0"));
        assert!(!matches_gpu_selector(&gpu, "0"));
    }
}

#[allow(dead_code)]
fn _assert_c_ulong_size() {
    let _ = std::mem::size_of::<c_ulong>();
}
