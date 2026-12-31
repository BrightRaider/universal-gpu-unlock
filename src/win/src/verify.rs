use crate::gpu_speed::{self, GpuSpeed, SpeedReport};
use crate::install::{
    discover_repo_root, format_boot_current_summary, format_driver_order_summary,
    read_firmware_boot_diagnostic, FirmwareBootDiagnostic,
};
use crate::logs::{self, BootResult, LogScanReport, RunLogCandidate, S3ArmedReport};
use crate::model::{is_gtx16_no_tensor, VERSION_STRING, VERSION_TAG};
use crate::nvml::{NvmlSession, TelemetryReport};
use crate::tweak;
use crate::win32::{
    self, DisplayAdapterInfo, DxeBootPhaseReport, FirmwareModeInfo, GpuDevicePowerSummary,
    S3Capabilities,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyMode {
    Auto,
    BenchRequired,
    /// Only the built-in speed test, without looking for Python.
    Builtin,
    NoBench,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BenchProfile {
    #[serde(default)]
    pub min_unlocked: Option<f64>,
    #[serde(default)]
    pub threshold: Option<f64>,
    #[serde(default)]
    pub full_threshold: Option<f64>,
    #[serde(default)]
    pub stock_typical: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BenchGpuResult {
    pub dev_idx: u32,
    #[serde(default)]
    pub uuid: Option<String>,
    pub name: String,
    pub arch: String,
    pub major: u32,
    pub minor: u32,
    pub sm_count: u32,
    pub tflops: f64,
    pub fp16_tflops: f64,
    pub fp16_ms: f64,
    #[serde(default)]
    pub fmla32_tflops: Option<f64>,
    #[serde(default)]
    pub fmla32_ms: Option<f64>,
    #[serde(default)]
    pub fmla_ratio: Option<f64>,
    #[serde(default)]
    pub supports_fmla_verdict: bool,
    #[serde(default)]
    pub bf16_tflops: f64,
    #[serde(default)]
    pub bf16_ms: f64,
    #[serde(default)]
    pub tf32_tflops: f64,
    #[serde(default)]
    pub tf32_ms: f64,
    pub fp32_tflops: f64,
    pub fp32_ms: f64,
    pub tensor_cuda_ratio: f64,
    pub is_unlocked: bool,
    pub status_code: String,
    #[serde(default)]
    pub inconclusive: bool,
    #[serde(default)]
    pub under_load: bool,
    #[serde(default)]
    pub gpu_util: Option<f64>,
    #[serde(default)]
    pub mem_util: Option<f64>,
    #[serde(default)]
    pub boot_verified: Option<bool>,
    #[serde(default)]
    pub boot_log_name: Option<String>,
    #[serde(default)]
    pub gsp_enabled: Option<bool>,
    #[serde(default)]
    pub relock_detected: bool,
    #[serde(default)]
    pub plm_hex: Option<String>,
    #[serde(default)]
    pub plm_summary: Option<String>,
    #[serde(default)]
    pub rebar_active: Option<bool>,
    #[serde(default)]
    pub bar1: Option<u64>,
    #[serde(default)]
    pub fb: Option<u64>,
    #[serde(default)]
    pub gen_max: Option<u32>,
    #[serde(default)]
    pub width_max: Option<u32>,
    #[serde(default)]
    pub is_throttled: bool,
    #[serde(default)]
    pub profile: Option<BenchProfile>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PythonBenchReport {
    pub ok: bool,
    pub torch_available: bool,
    pub cuda_available: bool,
    pub bench_status: String,
    #[serde(default)]
    pub device_count: usize,
    #[serde(default)]
    pub all_unlocked: Option<bool>,
    #[serde(default)]
    pub summary_badge: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub gpus: Vec<BenchGpuResult>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VerifyReport {
    pub ok: bool,
    pub mode: String,
    pub version: String,
    pub version_tag: String,
    pub firmware: FirmwareModeInfo,
    pub secure_boot_enabled: Option<bool>,
    pub acpi_s3: S3Capabilities,
    pub last_wake_time: Option<String>,
    pub dxe_boot_phase: DxeBootPhaseReport,
    #[serde(flatten)]
    pub firmware_boot: FirmwareBootDiagnostic,
    pub s3_status: S3ArmedReport,
    pub latest_boot_log: Option<RunLogCandidate>,
    pub boot_result: BootResult,
    pub display_adapters: Vec<DisplayAdapterInfo>,
    #[serde(default)]
    pub device_power: Vec<GpuDevicePowerSummary>,
    pub nvml: TelemetryReport,
    pub turing_gsp_enabled: Option<bool>,
    pub idle_guard_active: bool,
    pub idle_guard_partial: bool,
    pub ac_aspm: Option<u32>,
    pub root_port_count: usize,
    pub adapter_guard: Vec<tweak::AdapterGuard>,
    pub mobile_platform: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_port_d3cold_protected: Option<bool>,
    pub python_exe: Option<String>,
    pub quick_check_script: Option<String>,
    pub bench_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bench_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bench: Option<PythonBenchReport>,
    /// Built-in speed test, if PyTorch gave no result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<SpeedReport>,
    pub unlocked: Option<bool>,
    pub summary_badge: String,
    pub recommendations: Vec<String>,
}

pub struct VerifyOutcome {
    pub report: VerifyReport,
    pub exit_code: u8,
}

struct BenchExecution {
    mode_label: String,
    bench_status: String,
    bench_error: Option<String>,
    python_exe: Option<String>,
    script_path: Option<String>,
    bench: Option<PythonBenchReport>,
}

pub fn run_verify(
    selector: Option<&str>,
    mode: VerifyMode,
    repo_opt: Option<&Path>,
) -> VerifyOutcome {
    let firmware = win32::get_firmware_mode();
    let secure_boot_enabled = win32::get_secure_boot_enabled();
    let acpi_s3 = win32::get_s3_capabilities();
    let last_wake_time = win32::get_last_wake_time();
    let dxe_boot_phase = win32::read_dxe_boot_phase();
    let display_adapters = win32::enumerate_nvidia_display_adapters();
    let device_power = win32::enumerate_nvidia_power_states(&display_adapters);
    let log_scan = logs::scan_run_logs(&acpi_s3);
    let firmware_boot = read_firmware_boot_diagnostic(dxe_boot_phase.present, &log_scan.logs);
    let nvml = match NvmlSession::open() {
        Ok(sess) => sess.query_all(selector),
        Err(err) => TelemetryReport {
            nvml_available: false,
            nvml_path: None,
            driver_version: None,
            gpus: Vec::new(),
            error: Some(err),
        },
    };

    let turing_adapters: Vec<&win32::DisplayAdapterInfo> = display_adapters
        .iter()
        .filter(|a| a.arch_family.as_deref() == Some("Turing") && !is_gtx16_no_tensor(&a.driver_desc))
        .collect();
    let turing_gsp_enabled = if turing_adapters.is_empty() {
        None
    } else {
        Some(turing_adapters.iter().all(|a| a.enable_gpu_firmware == Some(1)))
    };
    let guard_summary = tweak::inspect_idle_guard_platform();
    let idle_guard_active = guard_summary.active;
    let mobile_platform = guard_summary.mobile_platform;
    let root_port_d3cold_protected = guard_summary.root_port_d3cold_protected;

    let selector_missed = selector.is_some() && nvml.gpus.is_empty() && (nvml.nvml_available || mode==VerifyMode::Builtin);

    let exec = match mode {
        VerifyMode::NoBench | VerifyMode::Builtin => BenchExecution {
            mode_label: "native_only".to_string(),
            bench_status: "skipped".to_string(),
            bench_error: None,
            python_exe: None,
            script_path: None,
            bench: None,
        },
        VerifyMode::Auto | VerifyMode::BenchRequired => run_python_benchmark(selector, repo_opt),
    };

    let unlocked = exec
        .bench
        .as_ref()
        .and_then(|b| if b.ok { b.all_unlocked } else { None });

    let (mut ok, mut exit_code) = evaluate_verify_exit(mode, selector_missed, &exec, unlocked);
    let bench_ok = exec.bench.as_ref().is_some_and(|b| b.ok);
    let speed = (matches!(mode, VerifyMode::Auto | VerifyMode::Builtin) && !selector_missed && !bench_ok).then(|| {
        let mut speed = gpu_speed::run_isolated();
        if selector.is_some() {
            speed.gpus.retain(|g| nvml.gpus.iter().any(|n| pci_bus_number(&n.pci_bus_id) == Some(g.pci_bus) && u32::from(n.pci_device_id)==g.pci_device_id));
            if speed.gpus.len()!=1 {
                speed.gpus.clear();
                speed.ok=false;
                speed.error=Some("The selected GPU could not be matched uniquely.".into());
            }
        }
        speed
    });
    let speed_unlocked = speed.as_ref().and_then(SpeedReport::unlocked);
    if let Some(is_unlocked) = speed_unlocked {
        ok = is_unlocked || mode != VerifyMode::BenchRequired;
        exit_code = u8::from(!is_unlocked);
    } else if selector.is_some() && speed.is_some() {
        ok=false;
        exit_code=2;
    } else if mode == VerifyMode::Builtin && !selector_missed {
        exit_code = match log_scan.boot_result.code {
            "UNLOCKED" => 0,
            "UNKNOWN" | "FAST_BOOT" | "UNLOCKED_BEFORE_SLEEP" => 2,
            _ => 1,
        };
    }
    let unlocked = unlocked.or(speed_unlocked);

    let summary_badge = build_verify_summary_badge(
        &firmware,
        &nvml,
        &log_scan,
        exec.bench.as_ref(),
        speed.as_ref(),
    );
    // With the built-in speed test nobody has to install Python.
    let bench_hint = if speed.as_ref().is_some_and(|s| s.ok) { "ok" } else { exec.bench_status.as_str() };
    let mut recommendations = build_recommendations(
        &firmware,
        &acpi_s3,
        &display_adapters,
        &nvml,
        &log_scan,
        &firmware_boot,
        turing_gsp_enabled,
        bench_hint,
    );
    recommendations.extend(build_mobile_and_rebar_warnings(
        mobile_platform,
        idle_guard_active,
        root_port_d3cold_protected,
        &acpi_s3,
        &nvml,
    ));

    let report = VerifyReport {
        ok,
        mode: exec.mode_label,
        version: VERSION_STRING.to_string(),
        version_tag: VERSION_TAG.to_string(),
        firmware,
        secure_boot_enabled,
        acpi_s3,
        last_wake_time,
        dxe_boot_phase,
        firmware_boot,
        s3_status: log_scan.s3_status,
        latest_boot_log: log_scan.latest,
        boot_result: log_scan.boot_result,
        display_adapters,
        device_power,
        nvml,
        turing_gsp_enabled,
        idle_guard_active,
        idle_guard_partial: guard_summary.partial,
        ac_aspm: guard_summary.ac_aspm,
        root_port_count: guard_summary.root_port_count,
        adapter_guard: guard_summary.adapters,
        mobile_platform,
        root_port_d3cold_protected,
        python_exe: exec.python_exe,
        quick_check_script: exec.script_path,
        bench_status: exec.bench_status,
        bench_error: exec.bench_error,
        bench: exec.bench,
        speed,
        unlocked,
        summary_badge,
        recommendations,
    };

    VerifyOutcome { report, exit_code }
}

fn evaluate_verify_exit(
    mode: VerifyMode,
    selector_missed: bool,
    exec: &BenchExecution,
    unlocked: Option<bool>,
) -> (bool, u8) {
    if selector_missed {
        return (false, 1);
    }
    match mode {
        VerifyMode::NoBench | VerifyMode::Builtin => (true, 0),
        VerifyMode::BenchRequired => match exec.bench_status.as_str() {
            "ok" => {
                let is_unlocked = unlocked == Some(true);
                (is_unlocked, if is_unlocked { 0 } else { 1 })
            }
            "cuda_unavailable" => (false, 2),
            "python_missing" | "torch_missing" => (false, 3),
            _ => (false, 1),
        },
        VerifyMode::Auto => match exec.bench_status.as_str() {
            "ok" => {
                let is_unlocked = unlocked == Some(true);
                (true, if is_unlocked { 0 } else { 1 })
            }
            "cuda_unavailable" => (false, 2),
            "python_missing" | "torch_missing" | "script_missing" => (true, 0),
            _ => (false, 1),
        },
    }
}

fn run_python_benchmark(selector: Option<&str>, repo_opt: Option<&Path>) -> BenchExecution {
    let Some(script) = discover_quick_check_script(repo_opt) else {
        return BenchExecution {
            mode_label: "native_fallback".to_string(),
            bench_status: "script_missing".to_string(),
            bench_error: Some("tools\\quick_check.py was not found.".to_string()),
            python_exe: None,
            script_path: None,
            bench: None,
        };
    };
    let script_str = script.to_string_lossy().into_owned();

    let candidates = discover_python_candidates();
    if candidates.is_empty() {
        return BenchExecution {
            mode_label: "native_fallback".to_string(),
            bench_status: "python_missing".to_string(),
            bench_error: Some(
                "No Python interpreter was found for Tensor/FMLA32 compute benchmarking.".to_string(),
            ),
            python_exe: None,
            script_path: Some(script_str),
            bench: None,
        };
    }

    let mut fallback_torch_missing: Option<(String, PythonBenchReport)> = None;
    let mut last_err: Option<String> = None;
    let mut any_real_python = false;

    for py in candidates {
        let py_str = py.to_string_lossy().into_owned();
        let mut cmd = Command::new(&py);
        cmd.arg(&script).arg("--bench-only").arg("--json");
        if let Some(sel) = selector {
            cmd.arg("--gpu").arg(sel);
        }
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = match win32::run_command_with_timeout(&mut cmd, 180_000) {
            Ok(o) => o,
            Err(e) => {
                let timed_out = e.contains("timed out");
                if timed_out {
                    any_real_python = true;
                }
                last_err = Some(format!("Failed invoking {}: {e}", py.display()));
                if timed_out {
                    break;
                }
                continue;
            }
        };

        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if let Ok(parsed) = serde_json::from_str::<PythonBenchReport>(&stdout) {
            any_real_python = true;
            if parsed.bench_status == "torch_missing" {
                if fallback_torch_missing.is_none() {
                    fallback_torch_missing = Some((py_str, parsed));
                }
                continue;
            }
            let status = parsed.bench_status.clone();
            let err = parsed.error.clone();
            return BenchExecution {
                mode_label: if parsed.ok {
                    "bench".to_string()
                } else {
                    "native_fallback".to_string()
                },
                bench_status: status,
                bench_error: err,
                python_exe: Some(py_str),
                script_path: Some(script_str),
                bench: Some(parsed),
            };
        }

        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if is_windows_store_stub(&py, out.status.code(), &stderr) {
            continue;
        }
        any_real_python = true;
        let snippet = if !stderr.is_empty() { stderr } else { stdout };
        last_err = Some(if snippet.is_empty() {
            format!(
                "{} exited with code {:?} without JSON output.",
                py.display(),
                out.status.code()
            )
        } else {
            snippet
        });
    }

    if let Some((py_str, parsed)) = fallback_torch_missing {
        return BenchExecution {
            mode_label: "native_fallback".to_string(),
            bench_status: "torch_missing".to_string(),
            bench_error: parsed.error.clone(),
            python_exe: Some(py_str),
            script_path: Some(script_str),
            bench: Some(parsed),
        };
    }

    BenchExecution {
        mode_label: "native_fallback".to_string(),
        bench_status: if any_real_python {
            "error".to_string()
        } else {
            "python_missing".to_string()
        },
        bench_error: Some(last_err.unwrap_or_else(|| {
            "No usable Python interpreter with CUDA PyTorch was found.".to_string()
        })),
        python_exe: None,
        script_path: Some(script_str),
        bench: None,
    }
}

fn is_windows_store_stub(path: &Path, code: Option<i32>, stderr: &str) -> bool {
    let low_path = path.to_string_lossy().to_ascii_lowercase();
    let low_err = stderr.to_ascii_lowercase();
    low_path.contains("\\windowsapps\\")
        && (code == Some(9009) || low_err.contains("microsoft store")
            || low_err.contains("app execution alias"))
}

#[test]
fn store_alias_does_not_depend_on_the_windows_language() {
    let path = Path::new(r"C:\Users\Example\AppData\Local\Microsoft\WindowsApps\python.exe");
    assert!(is_windows_store_stub(path, Some(9009), "Python wurde nicht gefunden"));
    assert!(is_windows_store_stub(path, Some(9009), "找不到 Python"));
    assert!(!is_windows_store_stub(path, Some(1), ""));
    assert!(!is_windows_store_stub(Path::new(r"C:\Python\python.exe"), Some(9009), ""));
}

pub fn discover_quick_check_script(explicit_repo: Option<&Path>) -> Option<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(p) = explicit_repo {
        roots.push(p.to_path_buf());
    }
    if let Ok(repo) = discover_repo_root(explicit_repo) {
        roots.push(repo);
    }
    if let Ok(cwd) = env::current_dir() {
        roots.push(cwd);
    }
    if let Ok(exe) = env::current_exe() {
        let mut cur = exe.parent().map(Path::to_path_buf);
        while let Some(dir) = cur {
            roots.push(dir.clone());
            cur = dir.parent().map(Path::to_path_buf);
        }
    }

    let mut seen = HashSet::new();
    for root in roots {
        for rel in [
            root.join("tools").join("quick_check.py"),
            root.join("quick_check.py"),
        ] {
            let key = rel.to_string_lossy().to_ascii_lowercase();
            if seen.insert(key) && rel.is_file() {
                return Some(rel);
            }
        }
    }
    None
}

pub fn discover_python_candidates() -> Vec<PathBuf> {
    let userprofile = env::var("USERPROFILE").ok().or_else(|| {
        let hd = env::var("HOMEDRIVE").ok()?;
        let hp = env::var("HOMEPATH").ok()?;
        Some(format!("{hd}{hp}"))
    });
    let conda_prefix = env::var("CONDA_PREFIX").ok();
    let virtual_env = env::var("VIRTUAL_ENV").ok();
    let path_var = env::var("PATH").ok();
    let windir = env::var("SystemRoot").ok().or_else(|| env::var("WINDIR").ok());

    discover_python_candidates_with(
        userprofile.as_deref(),
        conda_prefix.as_deref(),
        virtual_env.as_deref(),
        path_var.as_deref(),
        windir.as_deref(),
    )
    .into_iter()
    .filter(|p| is_real_executable(p))
    .collect()
}

pub fn discover_python_candidates_with(
    userprofile: Option<&str>,
    conda_prefix: Option<&str>,
    virtual_env: Option<&str>,
    path_var: Option<&str>,
    windir: Option<&str>,
) -> Vec<PathBuf> {
    let mut raw: Vec<PathBuf> = Vec::new();
    if let Some(up) = userprofile {
        if !up.trim().is_empty() {
            raw.push(
                Path::new(up)
                    .join(".unsloth")
                    .join("studio")
                    .join("unsloth_studio")
                    .join("Scripts")
                    .join("python.exe"),
            );
        }
    }
    if let Some(conda) = conda_prefix {
        if !conda.trim().is_empty() {
            raw.push(Path::new(conda).join("python.exe"));
        }
    }
    if let Some(venv) = virtual_env {
        if !venv.trim().is_empty() {
            raw.push(Path::new(venv).join("Scripts").join("python.exe"));
        }
    }
    if let Some(paths) = path_var {
        for dir in env::split_paths(paths) {
            if !dir.as_os_str().is_empty() {
                raw.push(dir.join("python.exe"));
            }
        }
        for dir in env::split_paths(paths) {
            if !dir.as_os_str().is_empty() {
                raw.push(dir.join("py.exe"));
            }
        }
    }
    if let Some(wd) = windir {
        if !wd.trim().is_empty() {
            raw.push(Path::new(wd).join("py.exe"));
        }
    }

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for p in raw {
        let key = p.to_string_lossy().to_ascii_lowercase();
        if seen.insert(key) {
            out.push(p);
        }
    }
    out
}

#[cfg(windows)]
fn executable_attributes(length:u64, flags:u32) -> bool {
    const FILE_ATTRIBUTE_REPARSE_POINT:u32 = 0x0400;
    length>0 || flags & FILE_ATTRIBUTE_REPARSE_POINT != 0
}


/// True for non-empty regular files and NTFS reparse points (Microsoft Store
/// Python App Execution Aliases report `len() == 0` with `FILE_ATTRIBUTE_REPARSE_POINT`, refs #116).
pub fn is_real_executable(path: &Path) -> bool {
    let Ok(m) = path.metadata() else {
        return false;
    };
    if !m.is_file() {
        return false;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        executable_attributes(m.len(),m.file_attributes())
    }
    #[cfg(not(windows))]
    {
        m.len() > 0
    }
}

#[cfg(test)]
mod executable_tests {
    use super::is_real_executable;

    #[test]
    #[cfg(windows)]
    fn store_alias_does_not_depend_on_the_machine() {
        assert!(super::executable_attributes(0,0x420));
        assert!(!super::executable_attributes(0,0x20));
        assert!(super::executable_attributes(300,0x20));
    }

    #[test]
    fn rejects_empty_regular_file_and_allows_non_empty_and_app_alias() {
        let dir = std::env::temp_dir().join(format!("gu-exe-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let empty = dir.join("empty.exe");
        let real = dir.join("real.exe");
        std::fs::write(&empty, []).unwrap();
        std::fs::write(&real, [0x4d, 0x5a]).unwrap();
        assert!(!is_real_executable(&dir));
        assert!(!is_real_executable(&empty));
        assert!(is_real_executable(&real));
        let _ = std::fs::remove_dir_all(&dir);
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let alias = std::path::PathBuf::from(local).join(r"Microsoft\WindowsApps\python.exe");
            if alias.exists() {
                assert!(is_real_executable(&alias));
            }
        }
    }
}

pub fn build_verify_summary_badge(
    firmware: &FirmwareModeInfo,
    nvml: &TelemetryReport,
    log_scan: &LogScanReport,
    bench: Option<&PythonBenchReport>,
    speed: Option<&SpeedReport>,
) -> String {
    if let Some(b) = bench {
        if b.ok {
            if let Some(ref badge) = b.summary_badge {
                return badge.clone();
            }
        }
    }

    let s3_code = &log_scan.s3_status.code;
    if nvml.gpus.is_empty() {
        return format!(
            "[NATIVE_ONLY] No NVIDIA GPU detected via NVML | S3: {s3_code} | BIOS: {}",
            firmware.mode
        );
    }

    if nvml.gpus.len() == 1 {
        let g = &nvml.gpus[0];
        let rebar_str = match (g.rebar_active, g.bar1_total_mib) {
            (Some(true), Some(bar)) => format!("{bar}MB (Active)"),
            (Some(false), _) => "Disabled".to_string(),
            _ => "N/A".to_string(),
        };
        let pcie_str = match (g.pcie_max_gen.or(g.pcie_gen), g.pcie_max_width.or(g.pcie_width)) {
            (Some(gen), Some(w)) => format!("Gen{gen} x{w}"),
            _ => "N/A".to_string(),
        };
        let speed_gpu = speed.and_then(|s|s.gpus.iter().find(|m|
            m.pci_device_id == u32::from(g.pci_device_id) && pci_bus_number(&g.pci_bus_id)==Some(m.pci_bus)));
        let speed_str = speed_gpu
            .and_then(|s| match (s.matmul_tflops, s.percent_of_peak) {
                (Some(tflops), _) => Some(format!(" {tflops:.1} TFLOPS (built-in test) |")),
                (None, percent) => percent.map(|p| format!(" {:.0}% of peak AI speed (built-in test) |", p.min(100.0))),
            })
            .unwrap_or_default();
        let boot_tag = match &log_scan.latest {
            _ if speed_gpu.is_some_and(|s| s.verdict != "UNSURE") => speed_gpu.map_or("", |s| s.verdict.as_str()),
            Some(log) if log.from_current_boot && log.partial.is_some() => "LOG_PARTIAL",
            Some(log) if log.from_current_boot && log.unlock_ok => "LOG_UNLOCK_OK",
            Some(log) if log.from_current_boot && log.safeguard_skipped => "LOG_SKIPPED_ONCE",
            Some(log) if log.from_current_boot && log.stock_mode => "LOG_STOCK",
            _ => "NATIVE_ONLY",
        };
        return format!(
            "[{boot_tag}] {}:{speed_str} ReBAR: {rebar_str} | PCIe: {pcie_str} | S3: {s3_code} | BIOS: {}",
            g.name, firmware.mode
        );
    }

    let snippets: Vec<String> = nvml
        .gpus
        .iter()
        .map(|g| format!("GPU {}: {}", g.index, g.name))
        .collect();
    format!(
        "[NATIVE_ONLY x{}] {} | S3: {s3_code} | BIOS: {}",
        nvml.gpus.len(),
        snippets.join(" | "),
        firmware.mode
    )
}

pub fn turing_missing_gsp(
    display_adapters: &[DisplayAdapterInfo],
    nvml: &TelemetryReport,
) -> bool {
    let any_turing_adapter = display_adapters.iter().any(|a| {
        a.arch_family.as_deref() == Some("Turing")
            && !is_gtx16_no_tensor(&a.driver_desc)
            && a.enable_gpu_firmware != Some(1)
    });
    if any_turing_adapter {
        return true;
    }
    let any_turing_nvml = nvml
        .gpus
        .iter()
        .any(|g| g.arch_family.as_deref() == Some("Turing") && !g.is_gtx16_no_tensor);
    let any_gsp_enabled = display_adapters
        .iter()
        .any(|a| a.enable_gpu_firmware == Some(1));
    any_turing_nvml && !any_gsp_enabled
}

fn build_recommendations(
    firmware: &FirmwareModeInfo,
    acpi_s3: &S3Capabilities,
    display_adapters: &[DisplayAdapterInfo],
    nvml: &TelemetryReport,
    log_scan: &LogScanReport,
    firmware_boot: &FirmwareBootDiagnostic,
    _turing_gsp_enabled: Option<bool>,
    bench_status: &str,
) -> Vec<String> {
    let mut rec = Vec::new();
    if let Some(ref hint) = firmware_boot.diagnostic_hint {
        rec.push(hint.clone());
    }
    if !firmware.is_uefi {
        rec.push(format!(
            "BIOS boots in {} mode; disable CSM (enable pure UEFI) for BOOTX64.EFI.",
            firmware.mode
        ));
    }
    if acpi_s3.s0ix_active {
        rec.push(
            "Modern Standby (S0ix) detected in ACPI FADT; if your BIOS offers Sleep State / Suspend Mode, select classic sleep mode (ACPI S3 / Suspend to RAM) — many laptops omit this option.".to_string(),
        );
    }
    for g in &nvml.gpus {
        if !g.is_gtx16_no_tensor && g.rebar_active == Some(false) {
            let bar_txt = g
                .bar1_total_mib
                .map(|b| format!("{b} MiB"))
                .unwrap_or_else(|| "N/A".to_string());
            rec.push(format!(
                "Resizable BAR is disabled on {} (BAR1={bar_txt}); enable Above 4G Decoding + ReBAR in BIOS.",
                g.name
            ));
        }
        let max_gen = g.pcie_max_gen.or(g.pcie_gen);
        let max_width = g.pcie_max_width.or(g.pcie_width);
        if max_width.is_some_and(|w| w < 8) || max_gen.is_some_and(|gen| gen < 3) {
            let gen_txt = max_gen.map(|v| v.to_string()).unwrap_or_else(|| "?".to_string());
            let width_txt = max_width.map(|v| v.to_string()).unwrap_or_else(|| "?".to_string());
            rec.push(format!(
                "PCIe max link on {} is Gen{gen_txt} x{width_txt}; check riser cable or primary CPU PCIe slot.",
                g.name
            ));
        }
    }
    if turing_missing_gsp(display_adapters, nvml) {
        rec.push(
            "Turing GPU detected without EnableGpuFirmware=1 (legacy CPU-RM causes Windows Error Code 43 after v2.1.5+ unlock); run 'gpu-unlock tweak gsp enable' as Admin (or use the switch in Universal-GPU-Unlock.exe) before rebooting."
                .to_string(),
        );
    }
    if let Some(ref log) = log_scan.latest {
        if log.dxe_auto_disabled {
            rec.push(format!(
                "Boot log {} reported [AUTO-DISABLE] after 3 incomplete DXE boots; save the log in Universal-GPU-Unlock.exe, then click the green button there to re-enable, or boot from the USB stick and press [I].",
                log.name
            ));
        } else if log.disable_flag_present || log.dxe_bypassed {
            rec.push(format!(
                "Auto-unlock bypass active (DISABLE.FLG / ESC detected around {}); open Universal-GPU-Unlock.exe and click the green button to switch it on again, or just restart after ESC.",
                log.name
            ));
        }
        if log.dxe_pending_count > 0 {
            rec.push(format!(
                "DXE_PEND.CNT is currently {} on {}; run 'gpu-unlock tweak auto-unlock resume' to reset it after confirming Windows boots normally.",
                log.dxe_pending_count, log.folder
            ));
        }
        if log.relock_detected {
            rec.push(format!(
                "Boot log {} reported PLM lock ({}); inspect Idle Relock Guard ('gpu-unlock tweak idle-guard enable').",
                log.name,
                log.plm_summary.as_deref().unwrap_or("locked")
            ));
        }
    }
    match bench_status {
        "python_missing" | "torch_missing" => {
            rec.push(
                "Install 64-bit Python (3.10-3.13) + CUDA PyTorch ('pip install torch --index-url https://download.pytorch.org/whl/cu128'; legacy 'cu121' lacks Python 3.13/3.14 and 32-bit wheels) to run live FP16 Tensor & FMLA32 benchmarks.".to_string(),
            );
        }
        "cuda_unavailable" => {
            rec.push(
                "CUDA is unavailable in Python/PyTorch; verify Code 43 / CSM state or reinstall 64-bit CUDA PyTorch ('pip install --force-reinstall torch --index-url https://download.pytorch.org/whl/cu128').".to_string(),
            );
        }
        _ => {}
    }
    rec
}

pub fn idle_guard_battery_warning(battery_text: &str) -> String {
    format!(
        "Idle Guard is ACTIVE on battery ({battery_text}): dGPU stays out of 0 W D3cold and reduces unplugged runtime. Disable Idle Guard in the Dashboard (or run 'gpu-unlock tweak idle-guard disable') for mobile battery life; S4 Hibernate uses 0 W."
    )
}

pub fn build_mobile_and_rebar_warnings(
    mobile_platform: bool,
    idle_guard_active: bool,
    root_port_d3cold_protected: Option<bool>,
    acpi_s3: &S3Capabilities,
    nvml: &TelemetryReport,
) -> Vec<String> {
    let mut notes = Vec::new();
    if mobile_platform {
        if !idle_guard_active || root_port_d3cold_protected == Some(false) {
            notes.push(
                "Laptop / mobile GPU detected without full Hybrid/Root-Port D3cold protection: if the unlock does not work, switch the graphics mode in the BIOS (Hybrid / Discrete). In Hybrid mode, enable Idle Guard ('gpu-unlock tweak idle-guard enable' / Dashboard)."
                    .to_string(),
            );
        }
        if acpi_s3.s0ix_active {
            let s3_note = if acpi_s3.s3_supported == Some(false) {
                "Mobile Modern Standby (S0ix) active and classic sleep mode (ACPI S3 / Suspend to RAM) is unavailable."
            } else {
                "Mobile Modern Standby (S0ix) active (classic sleep mode ACPI S3 / Suspend to RAM may be unavailable)."
            };
            notes.push(format!(
                "{s3_note} Keep Idle Guard enabled (Universal-GPU-Unlock.exe) and restart after sleep if speed drops — many laptops omit an S3 toggle in BIOS."
            ));
        }
    }
    for g in &nvml.gpus {
        if matches!(g.pci_device_id, 0x2520 | 0x2560)
            && g.bar1_total_mib.is_some_and(|bar| bar >= 32768)
        {
            notes.push(format!(
                "GA106M (0x{:04x}) reports {} MiB BAR1: on custom desktop PCBs, 32 GiB ReBAR can hang before OS kernel; drop ReBAR to 16 GiB or 2 GiB if boot stalls.",
                g.pci_device_id,
                g.bar1_total_mib.unwrap_or(0)
            ));
        }
    }
    notes
}

pub fn print_verify_human(rep: &VerifyReport) {
    println!("========================================================================");
    println!(
        "  UNIVERSAL GPU UNLOCK VERIFICATION {} ({})",
        rep.version_tag, rep.mode
    );
    println!("========================================================================");
    println!("  * Firmware Mode      : {}", rep.firmware.mode);
    println!(
        "  * Secure Boot        : {}",
        match rep.secure_boot_enabled {
            Some(true) => "ENABLED",
            Some(false) => "DISABLED",
            None => "Unknown",
        }
    );
    println!(
        "  * S3 Persistence     : {} ({})",
        rep.s3_status.label, rep.s3_status.detail
    );
    if let Some(ref wake) = rep.last_wake_time {
        println!("  * Last Wake (S3/S4)  : {wake}");
    }
    if rep.dxe_boot_phase.present {
        println!(
            "  * DXE BootPhase      : phase={} efi_status=0x{:x}",
            rep.dxe_boot_phase.phase.unwrap_or(0),
            rep.dxe_boot_phase.efi_status.unwrap_or(0)
        );
    }
    println!(
        "  * BootCurrent        : {}",
        format_boot_current_summary(&rep.firmware_boot.boot_current)
    );
    println!(
        "  * DriverOrder        : {}",
        format_driver_order_summary(&rep.firmware_boot.driver_order)
    );
    if let Some(ref log) = rep.latest_boot_log {
        println!(
            "  * Latest Boot Log    : {} (current_boot={}, unlock_ok={}, plm={})",
            log.name,
            log.from_current_boot,
            log.unlock_ok,
            log.plm_hex.as_deref().unwrap_or("N/A")
        );
    }
    println!(
        "  * Driver / Registry  : Driver={} | TuringGSP={} | IdleGuard={}",
        rep.nvml.driver_version.as_deref().unwrap_or("N/A"),
        match rep.turing_gsp_enabled {
            Some(true) => "ON",
            Some(false) => "OFF",
            None => "N/A",
        },
        if rep.idle_guard_active { "ON" } else if rep.idle_guard_partial { "PARTIAL" } else { "OFF" }
    );
    for g in &rep.nvml.gpus {
        let bar_txt = g
            .bar1_total_mib
            .map(|v| format!("{v} MiB"))
            .unwrap_or_else(|| "N/A".into());
        let pl_lim = g
            .power_limit_w
            .or(g.power_default_w)
            .map(|v| format!("{v:.0}"))
            .unwrap_or_else(|| "n/a".into());
        println!(
            "  * GPU [{}] {} | PL={:.0}/{pl_lim} W | SM={} MHz | ReBAR={} ({bar_txt}) | PCIe=Gen{} x{}",
            g.index,
            g.name,
            g.power_draw_w.unwrap_or(0.0),
            g.sm_clock_mhz
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into()),
            g.rebar_active
                .map(|b| if b { "ON" } else { "OFF" })
                .unwrap_or("?"),
            g.pcie_max_gen
                .or(g.pcie_gen)
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into()),
            g.pcie_max_width
                .or(g.pcie_width)
                .map(|v| v.to_string())
                .unwrap_or_else(|| "?".into()),
        );
    }
    for dp in &rep.device_power {
        println!(
            "  * GPU Power [{}]   : {} | {}",
            dp.gpu_driver_subkey,
            dp.gpu_display_name(),
            dp.gpu_power_text()
        );
        if dp.root_port_instance_id.is_some() || dp.root_port_power.is_some() {
            println!(
                "  * Root Port Power    : {} | {}",
                dp.root_port_display_name(),
                dp.root_port_power_text()
            );
        }
    }

    if let Some(speed) = rep.speed.as_ref().filter(|s| s.ok) {
        println!("------------------------------------------------------------------------");
        speed.gpus.iter().for_each(print_speed_line);
    } else if let Some(ref b) = rep.bench {
        println!("------------------------------------------------------------------------");
        if b.ok {
            for bg in &b.gpus {
                let fmla_txt = bg
                    .fmla_ratio
                    .map(|r| format!(" | FMLA32/16={r:.2}x"))
                    .unwrap_or_default();
                println!(
                    "  * Compute [{}] {} ({}) : {:.2} TFLOPS FP16 ({:.2} ms) | {:.2} TFLOPS FP32{} -> {}",
                    bg.dev_idx,
                    bg.name,
                    bg.arch,
                    bg.fp16_tflops,
                    bg.fp16_ms,
                    bg.fp32_tflops,
                    fmla_txt,
                    bg.status_code
                );
            }
        } else if let Some(ref err) = b.error {
            println!("  [INFO] Tensor Benchmark ({}): {err}", b.bench_status);
        }
    } else if let Some(ref err) = rep.bench_error {
        println!("------------------------------------------------------------------------");
        println!("  [INFO] Tensor Benchmark ({}): {err}", rep.bench_status);
    }
    if let Some(err) = rep.speed.as_ref().and_then(|s| s.error.as_ref()) {
        println!("  [INFO] Speed test: {err}");
    }

    if !rep.recommendations.is_empty() {
        println!("------------------------------------------------------------------------");
        println!("  RECOMMENDATIONS:");
        for r in &rep.recommendations {
            println!("  - {r}");
        }
    }
    println!("------------------------------------------------------------------------");
    println!("  Summary: {}", rep.summary_badge);
    let (text, number) = result_sentence(rep.unlocked, &rep.boot_result, win32::get_os_ui_language());
    if number.is_empty() {
        println!("  RESULT: {text}");
    } else {
        println!("  RESULT: {text} ({number})");
        println!("  {number}: https://brightraider.github.io/universal-gpu-unlock/#{number}");
    }
    println!("========================================================================");
}

/// A finished speed test is the better answer than the boot log, but the log knows the reason.
/// The same rules are in `build_result_sentence()` in tools/quick_check.py.
pub fn result_sentence(speed: Option<bool>, boot: &BootResult, lang: &str) -> (&'static str, &'static str) {
    let key = match (speed, boot.code) {
        (Some(true), _) => "speed_test",
        (Some(false), "FAST_BOOT") => "stock_fast_boot",
        (Some(false), "UNLOCKED" | "UNKNOWN") => "stock_speed",
        _ => return (boot.text, boot.number),
    };
    (logs::result_text(key, lang), logs::error_number(key))
}

pub fn print_speed_line(g: &GpuSpeed) {
    println!("  {}", speed_text(g, win32::get_os_ui_language()));
}

/// TFLOPS come from the large test, which fits the PyTorch results. The peak test (`tensor_tflops`)
/// reads higher (about 310 instead of 230 on my RTX 4090), so only its percent are shown.
pub fn speed_text(g: &GpuSpeed, lang: &str) -> String {
    let speed = g.matmul_tflops.map(|t| format!("{t:.0} TFLOPS"));
    let percent = g.percent_of_peak.map(|p| {
        let p = p.min(100.0);
        match lang {
            "de" => format!("KI-Kerne bei {p:.0} % (ab Werk etwa 50 %)"),
            "zh" => format!("AI 核心达到 {p:.0}%（出厂状态约为 50%）"),
            _ => format!("AI cores at {p:.0} % (about 50 % from the factory)"),
        }
    });
    let parts: Vec<String> = speed.into_iter().chain(percent).collect();
    let text = match (parts.is_empty(), lang) {
        (true, "de") => "Das Tempo ließ sich nicht messen.".into(),
        (true, "zh") => "无法测量速度。".into(),
        (true, _) => "the speed could not be measured.".into(),
        (_, "zh") => parts.join("，"),
        _ => parts.join(", "),
    };
    let hint = match (g.busy, lang) {
        (false, _) => "",
        (true, "de") => ". Der Wert ist zu niedrig, weil wahrscheinlich ein anderes Programm die Karte nutzt. Schließe es und miss noch einmal.",
        (true, "zh") => "。数值偏低，可能有其他程序正在使用显卡。请关闭它后重新测速。",
        (true, _) => ". The value is too low because another program probably uses the card. Close it and measure again.",
    };
    format!("{}{}{text}{hint}", g.name, if lang == "zh" { "：" } else { ": " })
}

/// "00000000:2D:00.0" -> 0x2d
fn pci_bus_number(id: &str) -> Option<u32> {
    u32::from_str_radix(id.split(':').nth(1)?, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_sentence_combines_speed_test_and_boot_log() {
        let boot = |code: &'static str| BootResult { code, text: "from the log", number: "E05" };
        let say = |speed, code| result_sentence(speed, &boot(code), "en").0;
        let number = |speed, code| result_sentence(speed, &boot(code), "en").1;
        assert_eq!(number(Some(true), "UNLOCKED"), "");
        assert_eq!(number(Some(false), "UNKNOWN"), "E11");
        assert_eq!(number(None, "SKIPPED_ONCE"), "E05");
        assert!(say(Some(true), "UNKNOWN").starts_with("UNLOCKED."));
        assert!(say(Some(false), "UNLOCKED").starts_with("NOT UNLOCKED. The speed test"));
        assert!(say(Some(false), "FAST_BOOT").contains("Fast Boot"));
        assert_eq!(say(Some(false), "AUTO_DISABLED"), "from the log");
        assert_eq!(say(None, "UNLOCKED"), "from the log");
    }

    #[test]
    fn speed_text_and_bus_number_are_readable() {
        let mut g = GpuSpeed {
            name: "RTX 4090".into(), pci_bus: 0x2d, pci_device_id: 0x2684, sm_count: 128, sm_clock_mhz: Some(2445), matmul_tflops: Some(231.9), busy: false, tensor_tflops: 316.2,
            tensor_fp16_sum_tflops: None, shader_fp32_tflops: 63.0, percent_of_peak: Some(100.4), verdict: "UNLOCKED".into(),
        };
        assert_eq!(speed_text(&g, "en"), "RTX 4090: 232 TFLOPS, AI cores at 100 % (about 50 % from the factory)");
        assert_eq!(speed_text(&g, "de"), "RTX 4090: 232 TFLOPS, KI-Kerne bei 100 % (ab Werk etwa 50 %)");
        assert_eq!(speed_text(&g, "zh"), "RTX 4090：232 TFLOPS，AI 核心达到 100%（出厂状态约为 50%）");
        g.busy = true;
        assert!(speed_text(&g, "de").contains("miss noch einmal") && speed_text(&g, "zh").contains("重新测速"));
        g.busy = false;
        // Without the large test there are no TFLOPS: the peak value must never be shown as such.
        g.matmul_tflops = None;
        assert_eq!(speed_text(&g, "de"), "RTX 4090: KI-Kerne bei 100 % (ab Werk etwa 50 %)");
        g.percent_of_peak = None;
        assert_eq!(speed_text(&g, "de"), "RTX 4090: Das Tempo ließ sich nicht messen.");
        assert_eq!(pci_bus_number("00000000:2D:00.0"), Some(0x2d));
        assert_eq!(pci_bus_number("?"), None);
    }

    #[test]
    fn python_candidate_order_matches_batch_launcher_priority() {
        let cands = discover_python_candidates_with(
            Some(r"C:\Users\TestUser"),
            Some(r"C:\CondaEnv"),
            Some(r"C:\Venv"),
            Some(r"C:\SysPy;C:\Tools"),
            Some(r"C:\Windows"),
        );
        let strings: Vec<String> = cands
            .iter()
            .map(|p| p.to_string_lossy().replace('/', "\\"))
            .collect();
        assert_eq!(
            strings[0],
            r"C:\Users\TestUser\.unsloth\studio\unsloth_studio\Scripts\python.exe"
        );
        assert_eq!(strings[1], r"C:\CondaEnv\python.exe");
        assert_eq!(strings[2], r"C:\Venv\Scripts\python.exe");
        assert!(strings.iter().position(|s| s == r"C:\SysPy\python.exe")
            < strings.iter().position(|s| s == r"C:\Windows\py.exe"));
    }

    #[test]
    fn evaluate_exit_codes_distinguish_bench_required_and_auto() {
        let missing_exec = BenchExecution {
            mode_label: "native_fallback".into(),
            bench_status: "torch_missing".into(),
            bench_error: Some("no torch".into()),
            python_exe: Some("python.exe".into()),
            script_path: None,
            bench: None,
        };
        assert_eq!(
            evaluate_verify_exit(VerifyMode::Auto, false, &missing_exec, None),
            (true, 0)
        );
        assert_eq!(
            evaluate_verify_exit(VerifyMode::BenchRequired, false, &missing_exec, None),
            (false, 3)
        );

        let unlocked_exec = BenchExecution {
            mode_label: "bench".into(),
            bench_status: "ok".into(),
            bench_error: None,
            python_exe: Some("python.exe".into()),
            script_path: None,
            bench: None,
        };
        assert_eq!(
            evaluate_verify_exit(VerifyMode::Auto, false, &unlocked_exec, Some(true)),
            (true, 0)
        );
        assert_eq!(
            evaluate_verify_exit(VerifyMode::Auto, false, &unlocked_exec, Some(false)),
            (true, 1)
        );
        assert_eq!(
            evaluate_verify_exit(VerifyMode::NoBench, true, &missing_exec, None),
            (false, 1)
        );
    }

    #[test]
    fn parses_python_bench_json_contract() {
        let sample = r#"{
          "ok": true,
          "torch_available": true,
          "cuda_available": true,
          "bench_status": "ok",
          "device_count": 1,
          "all_unlocked": true,
          "summary_badge": "[UNLOCKED] NVIDIA GeForce RTX 4090: 295.0 TFLOPS | ReBAR: 24576MB (Active) | PCIe: Gen4 x16 | BIOS: UEFI (Pure)",
          "gpus": [{
            "dev_idx": 0,
            "uuid": "GPU-11111111-2222-3333-4444-555555555555",
            "name": "NVIDIA GeForce RTX 4090",
            "arch": "sm_89",
            "major": 8,
            "minor": 9,
            "sm_count": 128,
            "tflops": 295.0,
            "fp16_tflops": 295.0,
            "fp16_ms": 0.46,
            "fmla32_tflops": 148.0,
            "fmla32_ms": 0.92,
            "fmla_ratio": 0.50,
            "supports_fmla_verdict": false,
            "bf16_tflops": 290.0,
            "bf16_ms": 0.47,
            "tf32_tflops": 150.0,
            "tf32_ms": 0.91,
            "fp32_tflops": 82.0,
            "fp32_ms": 1.67,
            "tensor_cuda_ratio": 3.6,
            "is_unlocked": true,
            "status_code": "UNLOCKED",
            "inconclusive": false,
            "under_load": false,
            "gpu_util": 1.0,
            "mem_util": 2.0,
            "rebar_active": true,
            "bar1": 24576,
            "fb": 24576,
            "gen_max": 4,
            "width_max": 16,
            "is_throttled": false
          }]
        }"#;
        let parsed: PythonBenchReport = serde_json::from_str(sample).expect("valid bench JSON");
        assert!(parsed.ok);
        assert_eq!(parsed.all_unlocked, Some(true));
        assert_eq!(parsed.gpus[0].status_code, "UNLOCKED");
    }

    #[test]
    fn detects_missing_turing_gsp_even_when_nvml_fails_on_code43() {
        let empty_nvml = TelemetryReport {
            nvml_available: false,
            nvml_path: None,
            driver_version: None,
            gpus: Vec::new(),
            error: Some("nvml unavailable".into()),
        };
        let turing_no_gsp = DisplayAdapterInfo {
            subkey: "0000".into(),
            driver_desc: "NVIDIA GeForce RTX 2080 Ti".into(),
            matching_device_id: Some("pci\\ven_10de&dev_1e04".into()),
            pci_device_id: Some(0x1e04),
            arch_family: Some("Turing".into()),
            known_label: Some("RTX 2080 Ti (TU102)".into()),
            enable_gpu_firmware: None,
            rm_disable_rtd3: None,
        };
        assert!(turing_missing_gsp(&[turing_no_gsp.clone()], &empty_nvml));

        let turing_with_gsp = DisplayAdapterInfo {
            enable_gpu_firmware: Some(1),
            ..turing_no_gsp
        };
        assert!(!turing_missing_gsp(&[turing_with_gsp], &empty_nvml));

        let gtx1660 = DisplayAdapterInfo {
            subkey: "0001".into(),
            driver_desc: "NVIDIA GeForce GTX 1660 SUPER".into(),
            matching_device_id: Some("pci\\ven_10de&dev_21c4".into()),
            pci_device_id: Some(0x21c4),
            arch_family: Some("Turing".into()),
            known_label: None,
            enable_gpu_firmware: None,
            rm_disable_rtd3: None,
        };
        assert!(!turing_missing_gsp(&[gtx1660], &empty_nvml));
    }

    #[test]
    fn recommendations_include_boot_current_driver_order_hint() {
        let empty_nvml = TelemetryReport {
            nvml_available: false,
            nvml_path: None,
            driver_version: None,
            gpus: Vec::new(),
            error: Some("nvml unavailable".into()),
        };
        let fw = FirmwareModeInfo {
            mode: "UEFI (Pure)".into(),
            is_uefi: true,
            source: "GetFirmwareType".into(),
        };
        let s3 = S3Capabilities {
            s3_supported: Some(true),
            s4_supported: Some(true),
            s0ix_active: false,
            fadt: None,
        };
        let log_scan = LogScanReport {
            total_found: 0,
            latest: None,
            logs: Vec::new(),
            s3_status: S3ArmedReport {
                code: "NOT_ARMED".into(),
                label: "Not Armed".into(),
                detail: "no log".into(),
                s3_supported: Some(true),
                s0ix_active: false,
                firmware_ctrl: None,
                shadow_facs: None,
                log_name: None,
                ui: None,
            },
            boot_result: logs::classify_boot_result(None, "NOT_ARMED", None, false),
            fast_startup_resume: false,
        };
        let diag = crate::install::evaluate_firmware_boot_diagnostic(
            win32::UefiBootCurrentInfo {
                status: "ok".into(),
                boot_current_id: Some(0),
                entry_name: Some("Boot0000".into()),
                description: Some("Windows Boot Manager".into()),
                file_path: None,
                error: None,
            },
            crate::install::DriverOrderStatus {
                status: "present_in_order".into(),
                adaunlock_in_driver_order: true,
                adaunlock_slots_in_order: vec!["Driver0001".into()],
                driver_order_entries: vec!["Driver0001".into()],
                error: None,
            },
            false,
            &[],
        );
        let rec = build_recommendations(&fw, &s3, &[], &empty_nvml, &log_scan, &diag, None, "skipped");
        assert!(rec
            .iter()
            .any(|r| r.contains("Boot0000") && r.contains("Windows Boot Manager") && r.contains("DriverOrder")));

        let rec_torch = build_recommendations(&fw, &s3, &[], &empty_nvml, &log_scan, &diag, None, "torch_missing");
        assert!(rec_torch
            .iter()
            .any(|r| r.contains("64-bit Python") && r.contains("https://download.pytorch.org/whl/cu128") && r.contains("3.13/3.14")));

        let rec_cuda = build_recommendations(&fw, &s3, &[], &empty_nvml, &log_scan, &diag, None, "cuda_unavailable");
        assert!(rec_cuda
            .iter()
            .any(|r| r.contains("https://download.pytorch.org/whl/cu128")));
    }

    #[test]
    fn mobile_and_ga106m_rebar_warnings_flag_unprotected_laptops() {
        let s3_s0ix = S3Capabilities {
            s3_supported: Some(false),
            s4_supported: Some(true),
            s0ix_active: true,
            fadt: None,
        };
        let nvml_ga106m = TelemetryReport {
            nvml_available: true,
            nvml_path: None,
            driver_version: Some("566.36".into()),
            gpus: vec![crate::nvml::GpuTelemetry {
                index: 0,
                uuid: "GPU-ga106m".into(),
                name: "NVIDIA GeForce RTX 3060 Mobile / Custom".into(),
                pci_bus_id: "0000:01:00.0".into(),
                pci_vendor_id: 0x10de,
                pci_device_id: 0x2520,
                pci_subsystem: None,
                arch_family: Some("Ampere".into()),
                known_label: None,
                supported_for_unlock: true,
                is_gtx16_no_tensor: false,
                driver_version: Some("566.36".into()),
                vbios_version: None,
                fb_total_mib: Some(12288),
                fb_used_mib: None,
                bar1_total_mib: Some(32768),
                rebar_active: Some(true),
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
                is_ada: false,
                sw_power_cap: Some(false),
                lock_enabled: false,
                locked_min_mhz: None,
                locked_max_mhz: None,
            }],
            error: None,
        };

        let notes =
            build_mobile_and_rebar_warnings(true, false, Some(false), &s3_s0ix, &nvml_ga106m);
        assert!(notes.iter().any(|n| n.contains("graphics mode in the BIOS (Hybrid / Discrete)")));
        assert!(notes.iter().any(|n| n.contains("classic sleep mode (ACPI S3") && n.contains("Idle Guard")));
        assert!(notes.iter().any(|n| n.contains("GA106M (0x2520)") && n.contains("32 GiB ReBAR")));

        let protected =
            build_mobile_and_rebar_warnings(true, true, Some(true), &s3_s0ix, &nvml_ga106m);
        assert!(!protected.iter().any(|n| n.contains("without full Hybrid/Root-Port")));

        let batt_warn = idle_guard_battery_warning("62%");
        assert!(batt_warn.contains("ACTIVE on battery (62%)"));
        assert!(batt_warn.contains("S4 Hibernate uses 0 W"));
    }
}
