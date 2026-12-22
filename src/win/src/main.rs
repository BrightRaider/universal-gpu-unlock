mod after_start;
mod gpu_speed;
mod install;
mod internal_boot;
mod logs;
mod model;
mod nvml;
mod qr;
mod spirv;
mod topology;
mod tweak;
mod verify;
mod win32;

use crate::model::{VERSION_STRING, VERSION_TAG};
use crate::nvml::NvmlSession;
use serde::Serialize;
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Clone, Default, Serialize)]
struct InternalEspInfo {
    has_gpu_unlock_partition: bool,
    checked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    esp_free_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    esp_free_mib: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    required_mib: Option<u64>,
    esp_too_small: bool,
}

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
    #[serde(flatten)]
    firmware_boot: install::FirmwareBootDiagnostic,
    stickless_status: install::SticklessUpgradeStatus,
    #[serde(default)]
    internal_esp: InternalEspInfo,
    #[serde(default)]
    dxe_safety: logs::DxeSafetyFlags,
    mobile_platform: bool,
    idle_guard_active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    root_port_d3cold_protected: Option<bool>,
    /// Adds ac_online, battery_percent and battery_saver to the JSON.
    #[serde(flatten)]
    power_source: win32::SystemPowerSourceInfo,
    idle_guard_battery_warning: bool,
    display_adapters: Vec<win32::DisplayAdapterInfo>,
    #[serde(default)]
    device_power: Vec<win32::GpuDevicePowerSummary>,
    nvml: nvml::TelemetryReport,
    s3_status: logs::S3ArmedReport,
    latest_boot_log: Option<logs::RunLogCandidate>,
    boot_result: logs::BootResult,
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
    let version_only = raw_args.iter().all(|a| a == "-V" || a == "--version" || a == "--json")
        && raw_args.iter().any(|a| a == "-V" || a == "--version");
    if version_only {
        if json_flag {
            println!(
                "{{\"version\":\"{VERSION_STRING}\",\"tag\":\"{VERSION_TAG}\"}}"
            );
        } else {
            println!("gpu-unlock {VERSION_TAG} ({VERSION_STRING})");
        }
        return ExitCode::SUCCESS;
    }

    let positional_owned = extract_positional_args(&raw_args);
    let positional: Vec<&str> = positional_owned.iter().map(String::as_str).collect();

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
        "install" => cmd_install(&raw_args, &positional[1..], dry_run, json_flag),
        "uninstall" => cmd_uninstall(&raw_args, dry_run, include_esp, json_flag),
        "tweak" => cmd_tweak(&raw_args, &positional[1..], dry_run, json_flag),
        "verify" => cmd_verify(&raw_args, json_flag),
        "speed" => cmd_speed(json_flag),
        "status" => cmd_status(json_flag),
        "after-start" => cmd_after_start(&raw_args, dry_run, json_flag),
        "qr" => cmd_qr(positional.get(1).copied().unwrap_or(""), json_flag),
        other => emit_err(&format!("Unknown subcommand '{other}'. Run --help."), json_flag, 2),
    }
}

fn min_esp_mib_for_adapters(adapters: &[win32::DisplayAdapterInfo]) -> u64 {
    let mut has_turing = false;
    let mut has_modern_or_unknown = false;
    for a in adapters {
        match a.arch_family.as_deref() {
            Some("Turing") => has_turing = true,
            _ => has_modern_or_unknown = true,
        }
    }
    match (has_turing, has_modern_or_unknown) {
        (true, false) => 32,
        (true, true) => 115,
        _ => 85,
    }
}

fn inspect_internal_esp_space(
    adapters: &[win32::DisplayAdapterInfo],
    installed_on_disk: bool,
) -> InternalEspInfo {
    let required_mib = min_esp_mib_for_adapters(adapters);
    let min_esp_bytes = required_mib * 1024 * 1024;
    let has_gpu_unlock_partition = win32::enumerate_log_roots().into_iter().any(|v| {
        let lbl = v.volume_label.trim().to_ascii_uppercase();
        (lbl == "GPU_UNLOCK" || lbl == "UNLOCK_ESP")
            && v.filesystem.eq_ignore_ascii_case("FAT32")
            && win32::query_volume_bus_type(&v.root_path) != Some(7)
    });
    if has_gpu_unlock_partition {
        return InternalEspInfo {
            has_gpu_unlock_partition: true,
            checked: true,
            esp_free_bytes: None,
            esp_free_mib: None,
            required_mib: Some(required_mib),
            esp_too_small: false,
        };
    }
    if installed_on_disk {
        return InternalEspInfo {
            has_gpu_unlock_partition: false,
            checked: true,
            esp_free_bytes: None,
            esp_free_mib: None,
            required_mib: Some(required_mib),
            esp_too_small: false,
        };
    }
    if !win32::is_elevated() {
        return InternalEspInfo {
            required_mib: Some(required_mib),
            ..InternalEspInfo::default()
        };
    }
    let Ok(guard) = win32::mount_windows_esp() else {
        return InternalEspInfo {
            required_mib: Some(required_mib),
            ..InternalEspInfo::default()
        };
    };
    let free = win32::query_free_bytes(&guard.root_path());
    drop(guard);
    InternalEspInfo {
        has_gpu_unlock_partition: false,
        checked: free.is_some(),
        esp_free_bytes: free,
        esp_free_mib: free.map(|b| b / (1024 * 1024)),
        required_mib: Some(required_mib),
        esp_too_small: free.is_some_and(|b| b < min_esp_bytes),
    }
}

fn collect_preflight_report() -> PreflightReport {
    let firmware = win32::get_firmware_mode();
    let secure_boot = win32::get_secure_boot_enabled();
    let bitlocker_c = win32::get_bitlocker_status("C:\\");
    let acpi_s3 = win32::get_s3_capabilities();
    let last_wake_time = win32::get_last_wake_time();
    let dxe_boot_phase = win32::read_dxe_boot_phase();
    let display_adapters = win32::enumerate_nvidia_display_adapters();
    let device_power = win32::enumerate_nvidia_power_states(&display_adapters);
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
    let dxe_safety = logs::inspect_dxe_safety_flags();
    let firmware_boot =
        install::read_firmware_boot_diagnostic(dxe_boot_phase.present, &log_scan.logs);
    let stickless_status =
        install::inspect_stickless_upgrade_status(None, &firmware_boot.driver_order);
    let internal_esp =
        inspect_internal_esp_space(&display_adapters, stickless_status.installed_on_disk);
    let guard = tweak::inspect_idle_guard_platform();

    let mut report = PreflightReport {
        version: VERSION_STRING.to_string(),
        version_tag: VERSION_TAG.to_string(),
        elevated: win32::is_elevated(),
        firmware,
        secure_boot_enabled: secure_boot,
        bitlocker_c,
        acpi_s3,
        last_wake_time,
        dxe_boot_phase,
        firmware_boot,
        stickless_status,
        internal_esp,
        dxe_safety,
        mobile_platform: guard.mobile_platform,
        idle_guard_active: guard.active,
        root_port_d3cold_protected: guard.root_port_d3cold_protected,
        power_source: guard.power_source,
        idle_guard_battery_warning: guard.drains_battery,
        display_adapters,
        device_power,
        nvml,
        s3_status: log_scan.s3_status,
        latest_boot_log: log_scan.latest,
        boot_result: log_scan.boot_result,
        warnings: Vec::new(),
        blockers: Vec::new(),
    };
    (report.blockers, report.warnings) = preflight_findings(&report);
    report
}

/// (blockers, warnings) for a collected report.
fn preflight_findings(r: &PreflightReport) -> (Vec<String>, Vec<String>) {
    let mut blockers = Vec::new();
    let mut warnings = Vec::new();
    if let Some(ref hint) = r.firmware_boot.diagnostic_hint {
        warnings.push(hint.clone());
    }
    if let Some(ref rec) = r.stickless_status.recommendation {
        warnings.push(rec.clone());
    }
    if r.internal_esp.esp_too_small && !r.stickless_status.installed_on_disk {
        let mib = r.internal_esp.esp_free_mib.unwrap_or(0);
        let req = r.internal_esp.required_mib.unwrap_or(85);
        warnings.push(format!(
            "Internal EFI partition only has {mib} MiB free (< {req} MiB) and no GPU_UNLOCK partition exists. Run Setup.bat [3] before using stickless [I] auto-unlock."
        ));
    }
    if r.dxe_safety.disable_flag_present {
        warnings.push(
            "DXE DISABLE.FLG is active on a boot volume; auto-unlock is skipped. Run Setup.bat and press Enter to switch it on again."
                .to_string(),
        );
    }
    if r.dxe_safety.max_pending_count > 0 {
        warnings.push(format!(
            "DXE_PEND.CNT is {} (auto-disables at 3 incomplete boots). Run 'gpu-unlock tweak auto-unlock resume' to reset it once Windows boots normally.",
            r.dxe_safety.max_pending_count
        ));
    }
    warnings.extend(verify::build_mobile_and_rebar_warnings(
        r.mobile_platform,
        r.idle_guard_active,
        r.root_port_d3cold_protected,
        &r.acpi_s3,
        &r.nvml,
    ));
    if r.idle_guard_battery_warning {
        warnings.push(verify::idle_guard_battery_warning(&r.power_source.battery_text()));
    }
    if !r.firmware.is_uefi {
        blockers.push(format!(
            "System booted in {} mode; UEFI boot is required for BOOTX64.EFI.",
            r.firmware.mode
        ));
    }
    if r.bitlocker_c.active == Some(true) {
        warnings.push(
            "BitLocker is active on C:. Suspend/check BitLocker before changing boot order or shrinking partitions."
                .to_string(),
        );
    }
    if r.secure_boot_enabled == Some(true) {
        if r.firmware_boot.secure_boot_blocks {
            warnings.push(
                "Secure Boot is enabled and AdaUnlock_SecureBoot.cer is NOT enrolled in UEFI db. Enroll it in BIOS Key Management (db -> Append) or disable Secure Boot."
                    .to_string(),
            );
        } else {
            warnings.push(
                "Secure Boot is enabled. Enroll AdaUnlock_SecureBoot.cer (db) if BOOTX64.EFI is blocked."
                    .to_string(),
            );
        }
    }
    if r.acpi_s3.s0ix_active {
        warnings.push(
            "Modern Standby (S0ix) detected: [P] S3 persistence requires classic ACPI S3 in BIOS."
                .to_string(),
        );
    }
    if r.display_adapters.is_empty() && r.nvml.gpus.is_empty() {
        warnings.push("No NVIDIA GPU adapter detected via registry or NVML.".to_string());
    }
    for gpu in &r.nvml.gpus {
        if gpu.rebar_active == Some(false) && gpu.arch_family.as_deref() != Some("Turing") {
            let bar_txt = gpu
                .bar1_total_mib
                .map(|b| format!("{b} MiB"))
                .unwrap_or_else(|| "N/A".to_string());
            warnings.push(format!(
                "Resizable BAR is OFF on {} (BAR1={bar_txt}).",
                gpu.name
            ));
        }
    }
    if verify::turing_missing_gsp(&r.display_adapters, &r.nvml) {
        warnings.push(
            "Turing GPU detected without EnableGpuFirmware=1: legacy CPU-RM causes Windows Error Code 43 after v2.1.5+ unlock. Run 'gpu-unlock tweak gsp enable' as Admin (or Setup.bat: M, then 4) before rebooting."
                .to_string(),
        );
    }
    (blockers, warnings)
}

fn print_preflight_human(report: &PreflightReport) {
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
    println!("Result        : {}", report.boot_result.text);
    println!(
        "S3 Persistence: {} - {}",
        report.s3_status.label, report.s3_status.detail
    );
    if let Some(ref wake) = report.last_wake_time {
        println!("Last Wake     : {wake}");
    }
    if report.dxe_boot_phase.present {
        println!(
            "DXE BootPhase : phase={} efi_status=0x{:x}",
            report.dxe_boot_phase.phase.unwrap_or(0),
            report.dxe_boot_phase.efi_status.unwrap_or(0)
        );
    } else {
        println!("DXE BootPhase : {}", report.dxe_boot_phase.status);
    }
    println!(
        "BootCurrent   : {}",
        install::format_boot_current_summary(&report.firmware_boot.boot_current)
    );
    println!(
        "DriverOrder   : {}",
        install::format_driver_order_summary(&report.firmware_boot.driver_order)
    );
    println!(
        "Stickless [I] : {}{}",
        report.stickless_status.status,
        report
            .stickless_status
            .active_binary
            .as_deref()
            .map(|b| format!(" ({b})"))
            .unwrap_or_default()
    );
    if report.mobile_platform {
        let source = match report.power_source.ac_online {
            Some(true) => "AC",
            Some(false) => "Battery",
            None => "Unknown",
        };
        let mut notes: Vec<String> = Vec::new();
        if let (Some(_), Some(p)) = (report.power_source.ac_online, report.power_source.battery_percent) {
            notes.push(format!("{p}%"));
        }
        if report.idle_guard_battery_warning {
            notes.push("extra idle drain!".to_string());
        }
        let power_txt = if notes.is_empty() {
            source.to_string()
        } else {
            format!("{source} ({})", notes.join(", "))
        };
        println!(
            "Mobile Guard  : IdleGuard={} | RootPort D3cold={} | Power={}",
            if report.idle_guard_active { "ON" } else { "OFF" },
            match report.root_port_d3cold_protected {
                Some(true) => "PROTECTED",
                Some(false) => "EXPOSED",
                None => "N/A",
            },
            power_txt
        );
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
    for dp in &report.device_power {
        println!(
            "  Power[{}] : {} | {}",
            dp.gpu_driver_subkey,
            dp.gpu_display_name(),
            dp.gpu_power_text()
        );
        if dp.root_port_instance_id.is_some() || dp.root_port_power.is_some() {
            println!(
                "  RootPort    : {} | {}",
                dp.root_port_display_name(),
                dp.root_port_power_text()
            );
        }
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

fn cmd_preflight(json_mode: bool) -> ExitCode {
    let report = collect_preflight_report();
    if json_mode {
        print_json(&report);
    } else {
        print_preflight_human(&report);
    }

    if report.blockers.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct StatusGpuEntry {
    index: u32,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pci_device_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pci_bus_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    arch_family: Option<String>,
    supported_for_unlock: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    fb_total_mib: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rebar_active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bar1_total_mib: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    power_state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    root_port_s3: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wake_from_d3: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    turing_gsp_enabled: Option<bool>,
    idle_guard_active: bool,
}

#[derive(Serialize)]
struct StatusChecklist {
    version: String,
    version_tag: String,
    boot_result: logs::BootResult,
    s3_status: logs::S3ArmedReport,
    stickless_status: install::SticklessUpgradeStatus,
    driver_order_in_nvram: bool,
    internal_esp: InternalEspInfo,
    dxe_safety: logs::DxeSafetyFlags,
    idle_guard_active: bool,
    turing_gsp_enabled: Option<bool>,
    wake_reapply_configured: bool,
    latest_log: Option<String>,
    gpus: Vec<StatusGpuEntry>,
}

fn build_status_gpus(
    nvml_gpus: &[nvml::GpuTelemetry],
    display_adapters: &[win32::DisplayAdapterInfo],
    device_power: &[win32::GpuDevicePowerSummary],
    idle_guard_active: bool,
) -> Vec<StatusGpuEntry> {
    let mut used_adapters = vec![false; display_adapters.len()];
    let mut used_power = vec![false; device_power.len()];
    let mut out = Vec::new();

    if !nvml_gpus.is_empty() {
        for g in nvml_gpus {
            let adapter_idx = display_adapters.iter().enumerate().position(|(i, a)| {
                !used_adapters[i] && a.pci_device_id == Some(g.pci_device_id)
            });
            let adapter = adapter_idx.map(|i| {
                used_adapters[i] = true;
                &display_adapters[i]
            });
            let power_idx = device_power.iter().enumerate().position(|(i, p)| {
                !used_power[i] && p.pci_device_id == Some(g.pci_device_id)
            });
            let power = power_idx.map(|i| {
                used_power[i] = true;
                &device_power[i]
            });
            let arch = g
                .arch_family
                .clone()
                .or_else(|| adapter.and_then(|a| a.arch_family.clone()));
            let turing_gsp_enabled = if arch.as_deref() == Some("Turing") {
                adapter.map(|a| a.enable_gpu_firmware == Some(1))
            } else {
                None
            };
            out.push(StatusGpuEntry {
                index: g.index,
                name: g.name.clone(),
                pci_device_id: Some(format!("0x{:04x}", g.pci_device_id)),
                pci_bus_id: Some(g.pci_bus_id.clone()),
                arch_family: arch,
                supported_for_unlock: g.supported_for_unlock,
                fb_total_mib: g.fb_total_mib,
                rebar_active: g.rebar_active,
                bar1_total_mib: g.bar1_total_mib,
                power_state: power
                    .and_then(|p| p.gpu_power.as_ref().map(|d| d.current_state.clone())),
                root_port_s3: power.and_then(|p| {
                    p.root_port_power
                        .as_ref()
                        .map(|d| format!("S3->{}", d.mapping.s3))
                }),
                wake_from_d3: power.and_then(|p| p.gpu_power.as_ref().map(|d| d.wake_from_d3)),
                turing_gsp_enabled,
                idle_guard_active,
            });
        }
        return out;
    }

    for (idx, a) in display_adapters.iter().enumerate() {
        let power_idx = device_power.iter().enumerate().position(|(i, p)| {
            !used_power[i]
                && (p.gpu_driver_subkey == a.subkey
                    || (a.pci_device_id.is_some() && p.pci_device_id == a.pci_device_id))
        });
        let power = power_idx.map(|i| {
            used_power[i] = true;
            &device_power[i]
        });
        let turing_gsp_enabled = if a.arch_family.as_deref() == Some("Turing") {
            Some(a.enable_gpu_firmware == Some(1))
        } else {
            None
        };
        let supported = matches!(
            a.arch_family.as_deref(),
            Some("Ada") | Some("Ampere") | Some("Turing")
        );
        out.push(StatusGpuEntry {
            index: idx as u32,
            name: a
                .known_label
                .clone()
                .unwrap_or_else(|| a.driver_desc.clone()),
            pci_device_id: a.pci_device_id.map(|id| format!("0x{id:04x}")),
            pci_bus_id: None,
            arch_family: a.arch_family.clone(),
            supported_for_unlock: supported,
            fb_total_mib: None,
            rebar_active: None,
            bar1_total_mib: None,
            power_state: power
                .and_then(|p| p.gpu_power.as_ref().map(|d| d.current_state.clone())),
            root_port_s3: power.and_then(|p| {
                p.root_port_power
                    .as_ref()
                    .map(|d| format!("S3->{}", d.mapping.s3))
            }),
            wake_from_d3: power.and_then(|p| p.gpu_power.as_ref().map(|d| d.wake_from_d3)),
            turing_gsp_enabled,
            idle_guard_active,
        });
    }
    out
}

fn format_status_gpu_line(g: &StatusGpuEntry) -> String {
    let mut meta = Vec::new();
    if let Some(arch) = &g.arch_family {
        meta.push(arch.clone());
    }
    if let Some(id) = &g.pci_device_id {
        meta.push(id.clone());
    }
    if let Some(fb) = g.fb_total_mib {
        meta.push(format!("{fb} MiB"));
    }
    let head = if meta.is_empty() {
        g.name.clone()
    } else {
        format!("{} ({})", g.name, meta.join(", "))
    };
    let rebar = match (g.rebar_active, g.bar1_total_mib) {
        (Some(true), Some(bar)) => format!("ON ({bar} MiB)"),
        (Some(true), None) => "ON".to_string(),
        (Some(false), Some(bar)) => format!("OFF ({bar} MiB)"),
        (Some(false), None) => "OFF".to_string(),
        (None, Some(bar)) => format!("unknown ({bar} MiB)"),
        (None, None) => "unknown".to_string(),
    };
    let mut pwr = Vec::new();
    if let Some(ps) = &g.power_state {
        pwr.push(ps.clone());
    }
    if let Some(wk) = g.wake_from_d3 {
        pwr.push(format!("WakeD3: {}", if wk { "YES" } else { "NO" }));
    }
    if let Some(rs3) = &g.root_port_s3 {
        pwr.push(format!("Root {rs3}"));
    }
    let pwr_txt = if pwr.is_empty() {
        "n/a".to_string()
    } else {
        pwr.join(", ")
    };
    let mut line = format!(
        "  GPU {:<8}: {} | ReBAR: {} | Power: {} | Idle Guard: {}",
        g.index,
        head,
        rebar,
        pwr_txt,
        if g.idle_guard_active { "ON" } else { "OFF" }
    );
    if let Some(gsp) = g.turing_gsp_enabled {
        line.push_str(&format!(" | GSP: {}", if gsp { "ON" } else { "OFF" }));
    }
    line
}

fn cmd_status(json_mode: bool) -> ExitCode {
    let r = collect_preflight_report();
    let cfg = crate::model::load_user_config();
    let has_turing = r
        .display_adapters
        .iter()
        .any(|a| a.arch_family.as_deref() == Some("Turing"));
    let turing_gsp_enabled = if has_turing {
        Some(r.display_adapters.iter().any(|a| {
            a.arch_family.as_deref() == Some("Turing") && a.enable_gpu_firmware == Some(1)
        }))
    } else {
        None
    };
    let wake_reapply = cfg.power_limit.reapply_on_wake || cfg.clock_lock.reapply_on_wake;
    let gpus = build_status_gpus(
        &r.nvml.gpus,
        &r.display_adapters,
        &r.device_power,
        r.idle_guard_active,
    );
    let status = StatusChecklist {
        version: r.version,
        version_tag: r.version_tag,
        boot_result: r.boot_result,
        s3_status: r.s3_status,
        driver_order_in_nvram: r.firmware_boot.driver_order.adaunlock_in_driver_order,
        stickless_status: r.stickless_status,
        internal_esp: r.internal_esp,
        dxe_safety: r.dxe_safety,
        idle_guard_active: r.idle_guard_active,
        turing_gsp_enabled,
        wake_reapply_configured: wake_reapply,
        latest_log: r.latest_boot_log.as_ref().map(|l| l.name.clone()),
        gpus,
    };
    if json_mode {
        print_json(&status);
        return ExitCode::SUCCESS;
    }
    println!("=== Universal GPU Unlock Status {} ===", status.version_tag);
    println!("Result        : {}", status.boot_result.text);
    println!(
        "S3 Persistence: {} ({})",
        status.s3_status.label, status.s3_status.detail
    );
    println!(
        "Auto-Unlock   : {} (DriverOrder: {})",
        status.stickless_status.status,
        if status.driver_order_in_nvram { "ACTIVE" } else { "OFF / unknown" }
    );
    let esp_txt = if status.internal_esp.has_gpu_unlock_partition {
        "GPU_UNLOCK partition present (OK)".to_string()
    } else if status.stickless_status.installed_on_disk && status.internal_esp.esp_free_mib.is_none() {
        "Already installed (OK)".to_string()
    } else if let Some(mib) = status.internal_esp.esp_free_mib {
        let req = status.internal_esp.required_mib.unwrap_or(85);
        if status.internal_esp.esp_too_small {
            format!("{mib} MiB free (< {req} MiB - run Setup.bat [3])")
        } else {
            format!("{mib} MiB free (OK)")
        }
    } else {
        "Not checked (run as Admin to inspect hidden EFI partition)".to_string()
    };
    println!("ESP / Space   : {esp_txt}");
    println!(
        "DISABLE.FLG   : {}",
        if status.dxe_safety.disable_flag_present { "ON (bypassing DXE unlock)" } else { "OFF" }
    );
    println!("DXE_PEND.CNT  : {}", status.dxe_safety.max_pending_count);
    println!(
        "Idle Guard    : {}",
        if status.idle_guard_active { "ON" } else { "OFF" }
    );
    if let Some(gsp) = status.turing_gsp_enabled {
        println!("Turing GSP    : {}", if gsp { "ON (EnableGpuFirmware=1)" } else { "OFF (required for RTX 20)" });
    }
    println!(
        "Wake Re-Apply : {}",
        if status.wake_reapply_configured { "CONFIGURED" } else { "OFF" }
    );
    println!(
        "Latest Log    : {}",
        status.latest_log.as_deref().unwrap_or("(none found)")
    );
    println!("GPUs          : {} detected", status.gpus.len());
    for g in &status.gpus {
        println!("{}", format_status_gpu_line(g));
    }
    println!("--");
    println!("Universal GPU Unlock by BrightRaider - github.com/BrightRaider");
    ExitCode::SUCCESS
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
            let bar1_str = g
                .bar1_total_mib
                .map(|v| format!("{v} MiB"))
                .unwrap_or_else(|| "N/A".into());
            println!(
                "[{}] {} | UUID={} | Temp={}C | Util={}% | Power={:.1}/{:.0}W | SM={} MHz (max {}) | ReBAR={} ({})",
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
                bar1_str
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
                    let fmt_opt = |v: Option<f64>| {
                        v.map(|x| format!("{x:.0}"))
                            .unwrap_or_else(|| "?".into())
                    };
                    let fmt_u32 = |v: Option<u32>| {
                        v.map(|x| x.to_string())
                            .unwrap_or_else(|| "?".into())
                    };
                    println!(
                        "{} | Power: {}..{} W (default {} W, current {} W) | SM Clocks: {}..{} MHz (Eff={}, Sweetspot={})",
                        gpu.name,
                        fmt_opt(gpu.power_min_w),
                        fmt_opt(gpu.power_max_w),
                        fmt_opt(gpu.power_default_w),
                        fmt_opt(gpu.power_limit_w),
                        fmt_u32(gpu.min_sm_clock_mhz),
                        fmt_u32(gpu.max_sm_clock_mhz),
                        fmt_u32(gpu.efficiency_mhz),
                        fmt_u32(gpu.sweetspot_mhz)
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
            let target = match resolve_clock_cap_cli_target(raw_args) {
                Ok(t) => t,
                Err(e) => return emit_err(&e, json_mode, 2),
            };
            let min_mhz = match flag_value(raw_args, "--min") {
                Some(s) => match s.parse::<u32>() {
                    Ok(v) => Some(v),
                    Err(_) => return emit_err(&format!("Invalid --min value '{s}'."), json_mode, 2),
                },
                None => None,
            };
            match sess.set_locked_clocks(selector.as_deref(), min_mhz, target, dry_run, elevate) {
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
                .unwrap_or_else(|| logs::default_export_dir_for(dry_run));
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

fn cmd_install(
    raw_args: &[String],
    sub: &[&str],
    dry_run: bool,
    json_mode: bool,
) -> ExitCode {
    let target = sub.first().copied().unwrap_or("usb");
    let assume_yes = raw_args.iter().any(|a| a == "--yes" || a == "-y");
    match target {
        "usb" => {
            let drive = flag_value(raw_args, "--drive").or_else(|| sub.get(1).map(|s| s.to_string()));
            let repo = flag_value(raw_args, "--repo").map(PathBuf::from);
            let hide_s3 = raw_args.iter().any(|a| a == "--hide-s3");
            let format_fat32 = raw_args.iter().any(|a| a == "--format");
            match install::install_usb(
                drive.as_deref(),
                repo.as_deref(),
                hide_s3,
                format_fat32,
                assume_yes,
                dry_run,
            ) {
                Ok(rep) => {
                    if json_mode {
                        print_json(&rep);
                    } else {
                        println!("{}", rep.message);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => emit_err(&e, json_mode, 1),
            }
        }
        "partition" => {
            let target_drive = flag_value(raw_args, "--target-drive");
            let hidden = !raw_args.iter().any(|a| a == "--visible");
            match install::install_partition(
                target_drive.as_deref(),
                hidden,
                assume_yes,
                dry_run,
            ) {
                Ok(rep) => {
                    if json_mode {
                        print_json(&rep);
                    } else {
                        println!("{}", rep.message);
                        if dry_run && !rep.candidates.is_empty() && rep.already_exists.is_none() {
                            for c in &rep.candidates {
                                println!(
                                    "  Candidate {}:\\ [{}] - {:.1} GB free / {:.1} GB (Disk {}: {})",
                                    c.drive_letter, c.label, c.free_gb, c.total_gb, c.disk_number, c.disk_name
                                );
                            }
                        }
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => emit_err(&e, json_mode, 1),
            }
        }
        "internal" => {
            let repo = flag_value(raw_args, "--repo").map(PathBuf::from);
            match internal_boot::install_internal(repo.as_deref(), assume_yes, dry_run) {
                Ok(rep) => {
                    if json_mode {
                        print_json(&rep);
                    } else {
                        println!("{}", rep.message);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => emit_err(&e, json_mode, 1),
            }
        }
        other => emit_err(&format!("Unknown install target '{other}' (expected usb|partition|internal)."), json_mode, 2),
    }
}

fn cmd_uninstall(
    raw_args: &[String],
    dry_run: bool,
    include_esp: bool,
    json_mode: bool,
) -> ExitCode {
    let clean_windows = raw_args.iter().any(|a| a == "--clean-windows");
    match install::uninstall(include_esp, clean_windows, dry_run) {
        Ok(rep) => {
            if json_mode {
                print_json(&rep);
            } else {
                println!("{}", rep.message);
                println!("  NVRAM status: {}", rep.nvram_status);
                for slot in &rep.nvram_slots_removed {
                    println!("  - NVRAM slot: {slot}");
                }
                for f in &rep.files_removed {
                    println!("  - File: {f}");
                }
                for d in &rep.dirs_removed {
                    println!("  - Dir : {d}");
                }
                for w in &rep.warnings {
                    println!("  [WARN] {w}");
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => emit_err(&e, json_mode, 1),
    }
}

fn cmd_tweak(
    raw_args: &[String],
    sub: &[&str],
    dry_run: bool,
    json_mode: bool,
) -> ExitCode {
    let Some(&area) = sub.first() else {
        return emit_err(
            "Missing tweak area (gsp|idle-guard|sleep-button|hibernate|wake-task|result-window|auto-unlock).",
            json_mode,
            2,
        );
    };
    let action = sub.get(1).copied().unwrap_or_else(|| {
        if raw_args.iter().any(|a| a == "--enable" || a == "--on") {
            "enable"
        } else if raw_args.iter().any(|a| a == "--disable" || a == "--off" || a == "--revert") {
            "disable"
        } else if raw_args.iter().any(|a| a == "--hide") {
            "hide"
        } else if raw_args.iter().any(|a| a == "--show") {
            "show"
        } else {
            "status"
        }
    });

    let res = match area {
        "gsp" => tweak::tweak_gsp(action, dry_run),
        "idle-guard" => tweak::tweak_idle_guard(action, dry_run),
        "sleep-button" => {
            let restart = raw_args.iter().any(|a| a == "--restart-explorer");
            tweak::tweak_sleep_button(action, restart, dry_run)
        }
        "hibernate" => {
            let shortcut = raw_args.iter().any(|a| a == "--shortcut");
            tweak::tweak_hibernate(action, shortcut, dry_run)
        }
        "wake-task" => {
            let gpu = flag_value(raw_args, "--gpu");
            let watts = match flag_value(raw_args, "--watts") {
                Some(s) => match s.parse::<u32>() {
                    Ok(w) => Some(w),
                    Err(_) => return emit_err(&format!("Invalid --watts '{s}'."), json_mode, 2),
                },
                None => None,
            };
            let min_mhz = match flag_value(raw_args, "--min") {
                Some(s) => match s.parse::<u32>() {
                    Ok(m) => Some(m),
                    Err(_) => return emit_err(&format!("Invalid --min '{s}'."), json_mode, 2),
                },
                None => None,
            };
            let max_mhz = match flag_value(raw_args, "--max") {
                Some(s) => match s.parse::<u32>() {
                    Ok(m) => Some(m),
                    Err(_) => return emit_err(&format!("Invalid --max '{s}'."), json_mode, 2),
                },
                None => None,
            };
            tweak::tweak_wake_task(
                action,
                gpu.as_deref(),
                watts,
                min_mhz,
                max_mhz,
                dry_run,
            )
        }
        "result-window" => {
            // A stick unlocks one start only, so nothing is wrong when the next one is without it.
            let auto_unlock = !raw_args.iter().any(|a| a == "--stick");
            let message = match action {
                "enable" | "on" => after_start::enable(auto_unlock, dry_run),
                "disable" | "off" => after_start::disable(dry_run).map(|found| {
                    if found { "The result window is removed." } else { "There is no result window." }.to_string()
                }),
                "status" => Ok(format!("Result window: {}", if after_start::is_enabled() { "ON" } else { "OFF" })),
                other => Err(format!("Unknown result-window action '{other}' (expected status|enable|disable).")),
            };
            message.map(|message| tweak::TweakReport {
                ok: true,
                dry_run,
                target: "result-window".into(),
                action: action.into(),
                active: Some(after_start::is_enabled()),
                changed: action != "status" && !dry_run,
                affected: Vec::new(),
                message,
            })
        }
        "auto-unlock" => {
            let changed = match action {
                "status" => Ok(false),
                "pause" => logs::auto_unlock().pause(dry_run),
                "resume" => logs::auto_unlock().resume(dry_run),
                other => Err(format!("Unknown auto-unlock action '{other}' (expected status|pause|resume).")),
            };
            changed.map(|changed| {
                let now = logs::auto_unlock();
                let state = match (now.folders.is_empty(), now.paused) {
                    (true, _) => "NOT INSTALLED",
                    (_, true) => "PAUSED",
                    _ => "ON",
                };
                tweak::TweakReport {
                    ok: true,
                    dry_run,
                    target: "auto-unlock".into(),
                    action: action.into(),
                    active: (!now.folders.is_empty()).then_some(!now.paused),
                    changed: changed && !dry_run,
                    affected: now.folders.iter().map(|f| f.to_string_lossy().into_owned()).collect(),
                    message: format!("{}Automatic unlock: {state}", if dry_run { "Dry-run, nothing changed. " } else { "" }),
                }
            })
        }
        other => Err(format!("Unknown tweak target '{other}'.")),
    };

    match res {
        Ok(rep) => {
            if json_mode {
                print_json(&rep);
            } else {
                println!("{}", rep.message);
            }
            ExitCode::SUCCESS
        }
        Err(e) => emit_err(&e, json_mode, 1),
    }
}

fn cmd_speed(json_mode: bool) -> ExitCode {
    let report = gpu_speed::measure_all();
    if json_mode {
        print_json(&report);
    } else {
        for g in &report.gpus {
            verify::print_speed_line(g);
        }
        if let Some(e) = &report.error {
            println!("Speed test: {e}");
        }
    }
    ExitCode::from(match (report.ok, report.unlocked()) {
        (true, Some(true)) => 0,
        (true, Some(false)) => 1,
        _ => 2,
    })
}

/// Started by Windows after the logon, see after_start.rs.
fn cmd_after_start(raw_args: &[String], dry_run: bool, json_mode: bool) -> ExitCode {
    let has = |flag: &str| raw_args.iter().any(|a| a == flag);
    match after_start::after_start(has("--wait"), has("--preview"), dry_run) {
        Ok(rep) => {
            if json_mode {
                print_json(&rep);
            } else if !rep.text.is_empty() {
                println!("{}", rep.text);
            }
            ExitCode::SUCCESS
        }
        Err(e) => emit_err(&e, json_mode, 1),
    }
}

fn cmd_qr(text: &str, json_mode: bool) -> ExitCode {
    match qr::encode(text).filter(|_| !text.is_empty()) {
        Some(grid) => {
            print!("{}", qr::to_text(&grid));
            ExitCode::SUCCESS
        }
        None => emit_err("qr needs a text of 1 to 106 characters.", json_mode, 2),
    }
}

fn cmd_verify(raw_args: &[String], json_mode: bool) -> ExitCode {
    let want_bench = raw_args.iter().any(|a| a == "--bench");
    let want_no_bench = raw_args.iter().any(|a| a == "--no-bench");
    if want_bench && want_no_bench {
        return emit_err("Pass either --bench or --no-bench, not both.", json_mode, 2);
    }
    let mode = if raw_args.iter().any(|a| a == "--builtin") {
        verify::VerifyMode::Builtin
    } else if want_bench {
        verify::VerifyMode::BenchRequired
    } else if want_no_bench {
        verify::VerifyMode::NoBench
    } else {
        verify::VerifyMode::Auto
    };
    let selector = flag_value(raw_args, "--gpu");
    let repo_opt = flag_value(raw_args, "--repo").map(PathBuf::from);
    let outcome = verify::run_verify(selector.as_deref(), mode, repo_opt.as_deref());
    if json_mode {
        print_json(&outcome.report);
    } else {
        verify::print_verify_human(&outcome.report);
    }
    ExitCode::from(outcome.exit_code)
}

fn extract_positional_args(args: &[String]) -> Vec<String> {
    const VALUE_FLAGS: &[&str] = &[
        "--gpu",
        "--watts",
        "--min",
        "--max",
        "--lang",
        "--dest",
        "--drive",
        "--repo",
        "--target-drive",
    ];
    let mut out = Vec::new();
    let mut skip_next = false;
    for arg in args {
        if skip_next {
            skip_next = false;
            continue;
        }
        if VALUE_FLAGS.contains(&arg.as_str()) {
            skip_next = true;
            continue;
        }
        if arg.starts_with('-') {
            continue;
        }
        out.push(arg.clone());
    }
    out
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
        Ok(s) => println!("{}", ascii_json(&s)),
        Err(e) => println!("{{\"error\":\"{e}\"}}"),
    }
}

/// Escapes everything outside ASCII as `\uXXXX`. PowerShell and other callers read the output
/// in the code page of Windows, which would break German or Chinese texts.
fn ascii_json(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            for unit in c.encode_utf16(&mut [0; 2]) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out
}

fn resolve_clock_cap_cli_target(raw_args: &[String]) -> Result<model::ClockCapTarget, String> {
    let preset_sweet = raw_args.iter().any(|a| a == "--sweetspot");
    let preset_eff = raw_args.iter().any(|a| a == "--efficiency");
    let max_flag = flag_value(raw_args, "--max");

    let count = usize::from(preset_sweet) + usize::from(preset_eff) + usize::from(max_flag.is_some());
    if count > 1 {
        return Err("Specify only one of --max <MHz>, --sweetspot, or --efficiency.".into());
    }
    if preset_sweet {
        return Ok(model::ClockCapTarget::Sweetspot);
    }
    if preset_eff {
        return Ok(model::ClockCapTarget::Efficiency);
    }
    if let Some(max_str) = max_flag {
        let mhz = max_str
            .parse::<u32>()
            .map_err(|_| format!("Invalid --max value '{max_str}'."))?;
        return Ok(model::ClockCapTarget::Max(mhz));
    }
    Err("Missing clock cap target: pass --sweetspot, --efficiency, or --max <MHz>.".into())
}

fn emit_err(msg: &str, json_mode: bool, code: u8) -> ExitCode {
    if json_mode {
        let escaped = serde_json::to_string(msg).unwrap_or_else(|_| "\"error\"".to_string());
        println!("{{\"error\":{}}}", ascii_json(&escaped));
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
  status [--json]                          Read-only checklist of unlock state, DriverOrder, ESP space, flags & tweaks
  telemetry [--gpu <idx|UUID>] [--json]    Fast NVML telemetry, BAR1/ReBAR, power & clock state
  power info [--gpu <sel>] [--json]        Inspect power limits, supported clocks & preset caps
  power set-limit --watts <W> [OPTIONS]    Set power limit (--gpu, --dry-run, --elevate, --json)
  power set-clocks <--max <MHz>|--sweetspot|--efficiency> [OPTIONS]
                                           Lock SM clocks (--min <MHz>, --gpu, --dry-run, --elevate, --json)
  power reset-clocks [OPTIONS]             Reset SM clock lock (-rgc) (--gpu, --dry-run, --elevate, --json)
  logs scan [--json]                       Scan mounted drives & hidden FAT32 volumes for RUN*.TXT
  logs sync-lang --lang <en|zh|de>         Sync EFI\\BOOT\\lang.cfg (--dry-run, --json)
  logs export [--dest DIR] [--max N]       Export RUN*.TXT logs (--include-esp, --dry-run, --json)
  topology <folder> [--json]               Parse GPU-TOPOLOGY-DIAGNOSTIC.TXT capture
  install usb [--drive X:] [OPTIONS]       Transactional USB deployment (--hide-s3, --format --yes, --dry-run, --json)
  install partition [OPTIONS]              512 MB hidden GPU_UNLOCK FAT32 partition (--target-drive C, --visible, --yes, --dry-run, --json)
  install internal [OPTIONS]               Setup without a USB stick: boot menu on GPU_UNLOCK, starts once at the next restart and installs (--yes, --dry-run, --json)
  uninstall [OPTIONS]                      Transactional removal of NVRAM Driver#### & internal GPU_UNLOCK/ESP artifacts (--include-esp, --clean-windows, --dry-run, --json)
  tweak <area> <action> [OPTIONS]          Windows tweaks: gsp|idle-guard|sleep-button|hibernate|wake-task|result-window|auto-unlock (--dry-run, --json)
  after-start [--preview]                  Result window after a start, shown by itself after a setup (--preview shows it now, --dry-run, --json)
  qr <text>                                Print a QR code (up to 106 characters)
  speed [--json]                           Tensor Core speed test without Python (exit 0 unlocked, 1 stock, 2 unclear)
  verify [OPTIONS]                         Native hardware/boot/NVML check + speed test: PyTorch if installed, otherwise built in (--gpu, --bench, --builtin, --no-bench, --repo, --json)
"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positional_parser_ignores_value_flag_arguments() {
        let args: Vec<String> = vec![
            "install".into(),
            "--drive".into(),
            "E:".into(),
            "usb".into(),
            "--dry-run".into(),
            "--json".into(),
        ];
        assert_eq!(extract_positional_args(&args), vec!["install", "usb"]);
    }

    #[test]
    fn json_output_is_ascii_and_keeps_the_text() {
        let text = "prüfe \"U 盘\" 😀";
        let json = ascii_json(&serde_json::to_string(text).unwrap());
        assert!(json.is_ascii());
        assert_eq!(serde_json::from_str::<String>(&json).unwrap(), text);
    }

    #[test]
    fn clock_cap_cli_target_parses_presets_and_rejects_conflicts() {
        assert_eq!(
            resolve_clock_cap_cli_target(&["power".into(), "set-clocks".into(), "--sweetspot".into()]),
            Ok(model::ClockCapTarget::Sweetspot)
        );
        assert_eq!(
            resolve_clock_cap_cli_target(&["power".into(), "set-clocks".into(), "--efficiency".into()]),
            Ok(model::ClockCapTarget::Efficiency)
        );
        assert_eq!(
            resolve_clock_cap_cli_target(&["power".into(), "set-clocks".into(), "--max".into(), "2100".into()]),
            Ok(model::ClockCapTarget::Max(2100))
        );
        assert!(resolve_clock_cap_cli_target(&["--sweetspot".into(), "--max".into(), "2100".into()]).is_err());
        assert!(resolve_clock_cap_cli_target(&["power".into(), "set-clocks".into()]).is_err());
    }

    #[test]
    fn status_gpu_breakdown_handles_multi_gpu_and_adapter_fallback() {
        let make_power = |subkey: &str, id: u16, dstate: &str, s3: &str, wake: bool| {
            win32::GpuDevicePowerSummary {
                gpu_driver_subkey: subkey.into(),
                gpu_label: format!("GPU-{id:04x}"),
                pci_device_id: Some(id),
                gpu_instance_id: format!("PCI\\{subkey}"),
                gpu_power: Some(win32::DevicePowerData {
                    current_state: dstate.into(),
                    capabilities_raw: 0,
                    supported_d_states: vec!["D0".into(), "D3".into()],
                    wake_from_d3: wake,
                    wake_states: vec![],
                    deepest_system_wake: "S3".into(),
                    mapping: win32::DevicePowerMapping {
                        s0: "D0".into(),
                        s1: "Unspecified".into(),
                        s3: "D3".into(),
                        s4: "D3".into(),
                        s5: "D3".into(),
                    },
                    summary: String::new(),
                }),
                root_port_instance_id: Some("PCI\\RP0".into()),
                root_port_desc: Some("Root Port".into()),
                root_port_power: Some(win32::DevicePowerData {
                    current_state: "D0".into(),
                    capabilities_raw: 0,
                    supported_d_states: vec!["D0".into(), "D3".into()],
                    wake_from_d3: true,
                    wake_states: vec![],
                    deepest_system_wake: "S3".into(),
                    mapping: win32::DevicePowerMapping {
                        s0: "D0".into(),
                        s1: "Unspecified".into(),
                        s3: s3.into(),
                        s4: "D3".into(),
                        s5: "D3".into(),
                    },
                    summary: String::new(),
                }),
            }
        };
        let make_adapter = |subkey: &str, id: u16, arch: &str, gsp: Option<u32>| {
            win32::DisplayAdapterInfo {
                subkey: subkey.into(),
                driver_desc: format!("Desc {id:04x}"),
                matching_device_id: None,
                pci_device_id: Some(id),
                arch_family: Some(arch.into()),
                known_label: Some(format!("Label {id:04x}")),
                enable_gpu_firmware: gsp,
                rm_disable_rtd3: None,
            }
        };
        let make_nvml = |index: u32, id: u16, arch: &str, name: &str| nvml::GpuTelemetry {
            index,
            uuid: format!("GPU-{index}"),
            name: name.into(),
            pci_bus_id: format!("0000:0{}:00.0", index + 1),
            pci_vendor_id: 0x10de,
            pci_device_id: id,
            arch_family: Some(arch.into()),
            known_label: None,
            supported_for_unlock: true,
            is_gtx16_no_tensor: false,
            driver_version: None,
            vbios_version: None,
            fb_total_mib: Some(24564),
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
            supported_graphics_clocks_mhz: vec![],
            clock_adjustable: false,
            efficiency_mhz: None,
            sweetspot_mhz: None,
            is_ada: arch == "Ada",
            sw_power_cap: None,
            lock_enabled: false,
            locked_min_mhz: None,
            locked_max_mhz: None,
        };

        let nvml_gpus = vec![
            make_nvml(0, 0x2684, "Ada", "RTX 4090"),
            make_nvml(1, 0x2684, "Ada", "RTX 4090"),
            make_nvml(2, 0x1e07, "Turing", "RTX 2080 Ti"),
        ];
        let adapters = vec![
            make_adapter("0000", 0x2684, "Ada", None),
            make_adapter("0001", 0x2684, "Ada", None),
            make_adapter("0002", 0x1e07, "Turing", Some(1)),
        ];
        let powers = vec![
            make_power("0000", 0x2684, "D0", "D3", true),
            make_power("0001", 0x2684, "D3", "D2", false),
            make_power("0002", 0x1e07, "D0", "D3", true),
        ];

        let entries = build_status_gpus(&nvml_gpus, &adapters, &powers, false);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].power_state.as_deref(), Some("D0"));
        assert_eq!(entries[1].power_state.as_deref(), Some("D3"));
        assert_eq!(entries[1].root_port_s3.as_deref(), Some("S3->D2"));
        assert_eq!(entries[2].turing_gsp_enabled, Some(true));
        let line = format_status_gpu_line(&entries[2]);
        assert!(line.contains("GPU 2") && line.contains("GSP: ON") && line.contains("Root S3->D3"));

        let fallback = build_status_gpus(&[], &adapters[2..], &powers[2..], true);
        assert_eq!(fallback.len(), 1);
        assert_eq!(fallback[0].name, "Label 1e07");
        assert!(fallback[0].idle_guard_active);
        assert_eq!(fallback[0].turing_gsp_enabled, Some(true));
    }

    #[test]
    fn min_esp_mib_matches_gpu_architectures() {
        let mk = |arch: Option<&str>| win32::DisplayAdapterInfo {
            subkey: "0000".into(),
            driver_desc: "GPU".into(),
            matching_device_id: None,
            pci_device_id: Some(0x2684),
            arch_family: arch.map(str::to_string),
            known_label: None,
            enable_gpu_firmware: None,
            rm_disable_rtd3: None,
        };
        assert_eq!(min_esp_mib_for_adapters(&[mk(Some("Turing"))]), 32);
        assert_eq!(min_esp_mib_for_adapters(&[mk(Some("Ada"))]), 85);
        assert_eq!(min_esp_mib_for_adapters(&[mk(Some("Ampere"))]), 85);
        assert_eq!(min_esp_mib_for_adapters(&[mk(Some("Ada")), mk(Some("Ampere"))]), 85);
        assert_eq!(min_esp_mib_for_adapters(&[mk(Some("Turing")), mk(Some("Ada"))]), 115);
        assert_eq!(min_esp_mib_for_adapters(&[mk(None)]), 85);
        assert_eq!(min_esp_mib_for_adapters(&[]), 85);
    }
}
