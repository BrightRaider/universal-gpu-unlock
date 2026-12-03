mod logs;
mod model;
mod nvml;
mod topology;
mod win32;

use crate::model::{VERSION_STRING, VERSION_TAG};
use crate::nvml::NvmlSession;
use serde::Serialize;
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Clone, Serialize)]
struct PreflightReport {
    version: String,
    version_tag: String,
    elevated: bool,
    firmware: win32::FirmwareModeInfo,
    secure_boot_enabled: Option<bool>,
    bitlocker_c: win32::BitLockerStatus,
    acpi_s3: win32::S3Capabilities,
    last_wake_time: Option<String>,
    dxe_boot_phase: win32::DxeBootPhaseReport,
    display_adapters: Vec<win32::DisplayAdapterInfo>,
    nvml: nvml::TelemetryReport,
    s3_status: logs::S3ArmedReport,
    latest_boot_log: Option<logs::RunLogCandidate>,
    warnings: Vec<String>,
    blockers: Vec<String>,
}

fn main() -> ExitCode {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    let json_flag = raw_args.iter().any(|a| a == "--json");
    let dry_run = raw_args.iter().any(|a| a == "--dry-run");
    let elevate = raw_args.iter().any(|a| a == "--elevate");
    let include_esp = raw_args.iter().any(|a| a == "--include-esp");

    if raw_args.is_empty() || raw_args.iter().any(|a| a == "-h" || a == "--help") {
        print_help();
        return ExitCode::SUCCESS;
    }
    if raw_args.len() == 1 && (raw_args[0] == "-V" || raw_args[0] == "--version") {
        if json_flag {
            println!(
                "{{\"version\":\"{VERSION_STRING}\",\"tag\":\"{VERSION_TAG}\"}}"
            );
        } else {
            println!("gpu-unlock {VERSION_TAG} ({VERSION_STRING})");
        }
        return ExitCode::SUCCESS;
    }

    let positional: Vec<&str> = raw_args
        .iter()
        .filter(|a| !a.starts_with('-'))
        .map(String::as_str)
        .collect();

    if positional.is_empty() {
        print_help();
        return ExitCode::from(2);
    }

    match positional[0] {
        "preflight" => cmd_preflight(json_flag),
        "telemetry" => cmd_telemetry(&raw_args, json_flag),
        "power" => cmd_power(&raw_args, &positional[1..], dry_run, elevate, json_flag),
        "logs" => cmd_logs(&raw_args, &positional[1..], dry_run, include_esp, json_flag),
        "topology" => cmd_topology(&positional[1..], json_flag),
        other => emit_err(&format!("Unknown subcommand '{other}'. Run --help."), json_flag, 2),
    }
}

fn cmd_preflight(json_mode: bool) -> ExitCode {
    let firmware = win32::get_firmware_mode();
    let secure_boot = win32::get_secure_boot_enabled();
    let bitlocker_c = win32::get_bitlocker_status("C:\\");
    let acpi_s3 = win32::get_s3_capabilities();
    let last_wake_time = win32::get_last_wake_time();
    let dxe_boot_phase = win32::read_dxe_boot_phase();
    let display_adapters = win32::enumerate_nvidia_display_adapters();
    let nvml = match NvmlSession::open() {
        Ok(sess) => sess.query_all(None),
        Err(err) => nvml::TelemetryReport {
            nvml_available: false,
            nvml_path: None,
            driver_version: None,
            gpus: Vec::new(),
            error: Some(err),
        },
    };
    let log_scan = logs::scan_run_logs(&acpi_s3);

    let mut blockers = Vec::new();
    let mut warnings = Vec::new();
    if !firmware.is_uefi {
        blockers.push(format!(
            "System booted in {} mode; UEFI boot is required for BOOTX64.EFI.",
            firmware.mode
        ));
    }
    if bitlocker_c.active == Some(true) {
        warnings.push(
            "BitLocker is active on C:. Suspend/check BitLocker before changing boot order or shrinking partitions."
                .to_string(),
        );
    }
    if secure_boot == Some(true) {
        warnings.push(
            "Secure Boot is enabled. Enroll AdaUnlock_SecureBoot.cer (db) if BOOTX64.EFI is blocked."
                .to_string(),
        );
    }
    if acpi_s3.s0ix_active {
        warnings.push(
            "Modern Standby (S0ix) detected: [P] S3 persistence requires classic ACPI S3 in BIOS."
                .to_string(),
        );
    }
    if display_adapters.is_empty() && nvml.gpus.is_empty() {
        warnings.push("No NVIDIA GPU adapter detected via registry or NVML.".to_string());
    }
    for gpu in &nvml.gpus {
        if gpu.rebar_active == Some(false) && gpu.arch_family.as_deref() != Some("Turing") {
            warnings.push(format!(
                "Resizable BAR is OFF on {} (BAR1={:?} MiB).",
                gpu.name, gpu.bar1_total_mib
            ));
        }
    }

    let report = PreflightReport {
        version: VERSION_STRING.to_string(),
        version_tag: VERSION_TAG.to_string(),
        elevated: win32::is_elevated(),
        firmware,
        secure_boot_enabled: secure_boot,
        bitlocker_c,
        acpi_s3,
        last_wake_time,
        dxe_boot_phase,
        display_adapters,
        nvml,
        s3_status: log_scan.s3_status,
        latest_boot_log: log_scan.latest,
        warnings,
        blockers,
    };

    if json_mode {
        print_json(&report);
    } else {
        println!(
            "=== Universal GPU Unlock Pre-Flight {} ===",
            report.version_tag
        );
        println!(
            "Firmware      : {} (source: {}, elevated: {})",
            report.firmware.mode, report.firmware.source, report.elevated
        );
        println!(
            "Secure Boot   : {}",
            match report.secure_boot_enabled {
                Some(true) => "ENABLED",
                Some(false) => "DISABLED",
                None => "Unknown",
            }
        );
        println!(
            "BitLocker C:  : {}",
            report.bitlocker_c.state
        );
        println!(
            "S3 Persistence: {} - {}",
            report.s3_status.label, report.s3_status.detail
        );
        if let Some(ref wake) = report.last_wake_time {
            println!("Last Wake     : {wake}");
        }
        if report.dxe_boot_phase.present {
            println!(
                "DXE BootPhase : phase={} status=0x{:x} gpu_data=0x{:x}",
                report.dxe_boot_phase.phase.unwrap_or(0),
                report.dxe_boot_phase.status_code.unwrap_or(0),
                report.dxe_boot_phase.gpu_data.unwrap_or(0)
            );
        } else {
            println!("DXE BootPhase : {}", report.dxe_boot_phase.status);
        }
        println!(
            "Driver        : {}",
            report.nvml.driver_version.as_deref().unwrap_or("N/A")
        );
        for gpu in &report.nvml.gpus {
            println!(
                "  GPU [{}]     : {} (0x{:04x}, {}, ReBAR={}, BAR1={} MiB)",
                gpu.index,
                gpu.name,
                gpu.pci_device_id,
                gpu.arch_family.as_deref().unwrap_or("Other"),
                gpu.rebar_active
                    .map(|v| if v { "ON" } else { "OFF" })
                    .unwrap_or("N/A"),
                gpu.bar1_total_mib
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "N/A".to_string())
            );
        }
        if !report.blockers.is_empty() {
            println!("[BLOCKERS]");
            for b in &report.blockers {
                println!("  - {b}");
            }
        }
        if !report.warnings.is_empty() {
            println!("[WARNINGS]");
            for w in &report.warnings {
                println!("  - {w}");
            }
        }
    }

    if report.blockers.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn cmd_telemetry(raw_args: &[String], json_mode: bool) -> ExitCode {
    let selector = flag_value(raw_args, "--gpu");
    let report = match NvmlSession::open() {
        Ok(sess) => sess.query_all(selector.as_deref()),
        Err(err) => nvml::TelemetryReport {
            nvml_available: false,
            nvml_path: None,
            driver_version: None,
            gpus: Vec::new(),
            error: Some(err),
        },
    };

    if json_mode {
        print_json(&report);
    } else if !report.nvml_available {
        println!(
            "[ERROR] NVML unavailable: {}",
            report.error.as_deref().unwrap_or("unknown")
        );
    } else {
        println!(
            "Driver: {} (NVML: {})",
            report.driver_version.as_deref().unwrap_or("N/A"),
            report.nvml_path.as_deref().unwrap_or("nvml.dll")
        );
        for g in &report.gpus {
            println!(
                "[{}] {} | UUID={} | Temp={}C | Util={}% | Power={:.1}/{:.0}W | SM={} MHz (max {}) | ReBAR={} ({:?} MiB)",
                g.index,
                g.name,
                g.uuid,
                g.temp_c.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
                g.utilization_gpu_pct.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
                g.power_draw_w.unwrap_or(0.0),
                g.power_limit_w.unwrap_or(0.0),
                g.sm_clock_mhz.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
                g.max_sm_clock_mhz.map(|v| v.to_string()).unwrap_or_else(|| "?".into()),
                g.rebar_active.map(|b| if b { "ON" } else { "OFF" }).unwrap_or("?"),
                g.bar1_total_mib
            );
        }
    }

    if report.nvml_available {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn cmd_power(
    raw_args: &[String],
    sub: &[&str],
    dry_run: bool,
    elevate: bool,
    json_mode: bool,
) -> ExitCode {
    let action = sub.first().copied().unwrap_or("info");
    let selector = flag_value(raw_args, "--gpu");
    let sess = match NvmlSession::open() {
        Ok(s) => s,
        Err(e) => return emit_err(&e, json_mode, 1),
    };

    match action {
        "info" => match sess.resolve_target(selector.as_deref()) {
            Ok(gpu) => {
                if json_mode {
                    print_json(&gpu);
                } else {
                    println!(
                        "{} | Power: {:?}..{:?} W (default {:?}, current {:?}) | SM Clocks: {:?}..{:?} MHz (Eff={:?}, Sweetspot={:?})",
                        gpu.name,
                        gpu.power_min_w,
                        gpu.power_max_w,
                        gpu.power_default_w,
                        gpu.power_limit_w,
                        gpu.min_sm_clock_mhz,
                        gpu.max_sm_clock_mhz,
                        gpu.efficiency_mhz,
                        gpu.sweetspot_mhz
                    );
                }
                ExitCode::SUCCESS
            }
            Err(e) => emit_err(&e, json_mode, 1),
        },
        "set-limit" => {
            let Some(w_str) = flag_value(raw_args, "--watts") else {
                return emit_err("Missing --watts <W> argument.", json_mode, 2);
            };
            let Ok(watts) = w_str.parse::<u32>() else {
                return emit_err(&format!("Invalid --watts value '{w_str}'."), json_mode, 2);
            };
            match sess.set_power_limit(selector.as_deref(), watts, dry_run, elevate) {
                Ok(res) => {
                    if json_mode {
                        print_json(&res);
                    } else {
                        println!("{}", res.message);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => emit_err(&e, json_mode, 1),
            }
        }
        "set-clocks" => {
            let Some(max_str) = flag_value(raw_args, "--max") else {
                return emit_err("Missing --max <MHz> argument.", json_mode, 2);
            };
            let Ok(max_mhz) = max_str.parse::<u32>() else {
                return emit_err(&format!("Invalid --max value '{max_str}'."), json_mode, 2);
            };
            let min_mhz = match flag_value(raw_args, "--min") {
                Some(s) => match s.parse::<u32>() {
                    Ok(v) => Some(v),
                    Err(_) => return emit_err(&format!("Invalid --min value '{s}'."), json_mode, 2),
                },
                None => None,
            };
            match sess.set_locked_clocks(selector.as_deref(), min_mhz, max_mhz, dry_run, elevate) {
                Ok(res) => {
                    if json_mode {
                        print_json(&res);
                    } else {
                        println!("{}", res.message);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => emit_err(&e, json_mode, 1),
            }
        }
        "reset-clocks" => {
            match sess.reset_locked_clocks(selector.as_deref(), dry_run, elevate) {
                Ok(res) => {
                    if json_mode {
                        print_json(&res);
                    } else {
                        println!("{}", res.message);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => emit_err(&e, json_mode, 1),
            }
        }
        other => emit_err(&format!("Unknown power action '{other}'."), json_mode, 2),
    }
}

fn cmd_logs(
    raw_args: &[String],
    sub: &[&str],
    dry_run: bool,
    include_esp: bool,
    json_mode: bool,
) -> ExitCode {
    let action = sub.first().copied().unwrap_or("scan");
    match action {
        "scan" => {
            let s3_caps = win32::get_s3_capabilities();
            let rep = logs::scan_run_logs(&s3_caps);
            if json_mode {
                print_json(&rep);
            } else {
                println!(
                    "Found {} RUN*.TXT log(s). S3 Status: {} ({})",
                    rep.total_found, rep.s3_status.label, rep.s3_status.detail
                );
                for item in rep.logs.iter().take(10) {
                    println!(
                        "  {} | hidden={} ({}) | current_boot={} | plm={}",
                        item.path,
                        item.is_hidden,
                        item.filesystem,
                        item.from_current_boot,
                        item.plm_hex.as_deref().unwrap_or("N/A")
                    );
                }
            }
            ExitCode::SUCCESS
        }
        "sync-lang" => {
            let lang = flag_value(raw_args, "--lang").unwrap_or_else(|| "en".to_string());
            let rep = logs::sync_boot_lang_cfg(&lang, dry_run);
            if json_mode {
                print_json(&rep);
            } else {
                println!(
                    "Synced lang.cfg='{}' (dry_run={}): {} target(s).",
                    rep.lang,
                    rep.dry_run,
                    rep.updated_paths.len()
                );
                for p in &rep.updated_paths {
                    println!("  - {p}");
                }
                for e in &rep.errors {
                    eprintln!("  [ERR] {e}");
                }
            }
            if rep.errors.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        "export" => {
            let dest = flag_value(raw_args, "--dest")
                .map(PathBuf::from)
                .unwrap_or_else(logs::default_export_dir);
            let max_files = flag_value(raw_args, "--max")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(10);
            let rep = logs::export_boot_logs(&dest, max_files, include_esp, dry_run);
            if json_mode {
                print_json(&rep);
            } else {
                println!("{}", rep.message);
            }
            if rep.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        other => emit_err(&format!("Unknown logs action '{other}'."), json_mode, 2),
    }
}

fn cmd_topology(sub: &[&str], json_mode: bool) -> ExitCode {
    let Some(folder) = sub.first() else {
        return emit_err("Missing <folder> argument for topology.", json_mode, 2);
    };
    match topology::analyze_topology_folder(&PathBuf::from(folder)) {
        Ok(rep) => {
            if json_mode {
                print_json(&rep);
            } else {
                println!("{} {}", rep.badge, rep.summary);
            }
            ExitCode::SUCCESS
        }
        Err(e) => emit_err(&e, json_mode, 1),
    }
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let prefix = format!("{flag}=");
    for (idx, arg) in args.iter().enumerate() {
        if let Some(val) = arg.strip_prefix(&prefix) {
            return Some(val.to_string());
        }
        if arg == flag {
            return args.get(idx + 1).cloned();
        }
    }
    None
}

fn print_json<T: Serialize>(value: &T) {
    match serde_json::to_string_pretty(value) {
        Ok(s) => println!("{s}"),
        Err(e) => println!("{{\"error\":\"{e}\"}}"),
    }
}

fn emit_err(msg: &str, json_mode: bool, code: u8) -> ExitCode {
    if json_mode {
        let escaped = serde_json::to_string(msg).unwrap_or_else(|_| "\"error\"".to_string());
        println!("{{\"error\":{escaped}}}");
    } else {
        eprintln!("[ERROR] {msg}");
    }
    ExitCode::from(code)
}

fn print_help() {
    println!(
        "\
gpu-unlock {VERSION_TAG} - Native Windows Companion CLI Core

USAGE:
  gpu-unlock <SUBCOMMAND> [OPTIONS]

SUBCOMMANDS:
  preflight [--json]                       Native UEFI/CSM, Secure Boot, BitLocker, S3/FADT, PCI & NVML check
  telemetry [--gpu <idx|UUID>] [--json]    Fast NVML telemetry, BAR1/ReBAR, power & clock state
  power info [--gpu <sel>] [--json]        Inspect power limits, supported clocks & preset caps
  power set-limit --watts <W> [OPTIONS]    Set power limit (--gpu, --dry-run, --elevate, --json)
  power set-clocks --max <MHz> [OPTIONS]   Lock SM clocks (--min <MHz>, --gpu, --dry-run, --elevate, --json)
  power reset-clocks [OPTIONS]             Reset SM clock lock (-rgc) (--gpu, --dry-run, --elevate, --json)
  logs scan [--json]                       Scan mounted drives & hidden FAT32 volumes for RUN*.TXT
  logs sync-lang --lang <en|zh|de>         Sync EFI\\BOOT\\lang.cfg (--dry-run, --json)
  logs export [--dest DIR] [--max N]       Export RUN*.TXT logs (--include-esp, --dry-run, --json)
  topology <folder> [--json]               Parse GPU-TOPOLOGY-DIAGNOSTIC.TXT capture
"
    );
}
