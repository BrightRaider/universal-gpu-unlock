//! The state of this PC in one report, for the command line and for the window.
use crate::model::{VERSION_STRING, VERSION_TAG};
use crate::nvml::NvmlSession;
use crate::{install, logs, nvml, tweak, verify, win32};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize)]
pub struct InternalEspInfo {
    pub has_gpu_unlock_partition: bool,
    pub checked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub esp_free_bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub esp_free_mib: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_mib: Option<u64>,
    pub esp_too_small: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreflightReport {
    pub version: String,
    pub version_tag: String,
    pub elevated: bool,
    pub firmware: win32::FirmwareModeInfo,
    pub secure_boot_enabled: Option<bool>,
    pub bitlocker_c: win32::BitLockerStatus,
    pub acpi_s3: win32::S3Capabilities,
    pub last_wake_time: Option<String>,
    pub dxe_boot_phase: win32::DxeBootPhaseReport,
    #[serde(flatten)]
    pub firmware_boot: install::FirmwareBootDiagnostic,
    pub stickless_status: install::SticklessUpgradeStatus,
    #[serde(default)]
    pub internal_esp: InternalEspInfo,
    #[serde(default)]
    pub dxe_safety: logs::DxeSafetyFlags,
    pub mobile_platform: bool,
    pub idle_guard_active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_port_d3cold_protected: Option<bool>,
    /// Adds ac_online, battery_percent and battery_saver to the JSON.
    #[serde(flatten)]
    pub power_source: win32::SystemPowerSourceInfo,
    pub idle_guard_battery_warning: bool,
    pub display_adapters: Vec<win32::DisplayAdapterInfo>,
    #[serde(default)]
    pub device_power: Vec<win32::GpuDevicePowerSummary>,
    pub nvml: nvml::TelemetryReport,
    pub s3_status: logs::S3ArmedReport,
    pub latest_boot_log: Option<logs::RunLogCandidate>,
    pub boot_result: logs::BootResult,
    pub warnings: Vec<String>,
    pub blockers: Vec<String>,
}

pub fn min_esp_mib_for_adapters(adapters: &[win32::DisplayAdapterInfo]) -> u64 {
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

pub fn inspect_internal_esp_space(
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

/// Everything about this PC that the setup needs. `repo` is the folder with the files of this version.
pub fn collect_preflight_report(repo: Option<&Path>) -> PreflightReport {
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
        install::inspect_stickless_upgrade_status(repo, &firmware_boot.driver_order);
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
            "Internal EFI partition only has {mib} MiB free (< {req} MiB) and no GPU_UNLOCK partition exists. Click \"Unlock my card\" in Universal-GPU-Unlock.exe, it makes room for the automatic unlock."
        ));
    }
    if r.dxe_safety.disable_flag_present {
        warnings.push(
            "DXE DISABLE.FLG is active on a boot volume; auto-unlock is skipped. Open Universal-GPU-Unlock.exe and click \"Switch on\"."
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

#[cfg(test)]
mod tests {
    use super::*;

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
