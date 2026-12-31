//! The state of this PC in one report, for the command line and for the window.
use crate::model::{VERSION_STRING, VERSION_TAG};
use crate::nvml::NvmlSession;
use crate::{disks, install, internal_boot, logs, nvml, tweak, verify, win32};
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
    /// Only RTX 20 cards need so little that the boot partition of Windows is enough.
    pub boot_partition_fits: bool,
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
    pub root_port_count: usize,
    pub ac_aspm: Option<u32>,
    pub idle_guard_partial: bool,
    pub adapter_guard: Vec<tweak::AdapterGuard>,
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
    #[serde(skip)]
    pub run_logs: Vec<logs::RunLogCandidate>,
    pub fast_startup_resume: bool,
    pub latest_boot_log: Option<logs::RunLogCandidate>,
    pub boot_result: logs::BootResult,
    pub warnings: Vec<String>,
    pub blockers: Vec<String>,
}

pub fn min_esp_mib_for_adapters(adapters: &[win32::DisplayAdapterInfo]) -> u64 {
    if turing_only(adapters) {
        return 32;
    }
    let mut has_turing = false;
    let mut has_modern_or_unknown = false;
    for a in adapters {
        match a.arch_family.as_deref() {
            Some("Turing") => has_turing = true,
            _ => has_modern_or_unknown = true,
        }
    }
    if has_turing && has_modern_or_unknown { 115 } else { 85 }
}

/// These cards need about 30 MB, the others about 85 MB.
pub fn turing_only(adapters: &[win32::DisplayAdapterInfo]) -> bool {
    let mut supported = adapters.iter().filter_map(|a| a.arch_family.as_deref()).peekable();
    supported.peek().is_some() && supported.all(|family| family == "Turing")
}

pub fn inspect_internal_esp_space(
    adapters: &[win32::DisplayAdapterInfo],
    installed_on_disk: bool,
    installed_on_boot_partition: bool,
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
            boot_partition_fits: false,
        };
    }
    if installed_on_disk {
        return InternalEspInfo {
            checked: true,
            required_mib: Some(required_mib),
            boot_partition_fits: turing_only(adapters) && installed_on_boot_partition,
            ..InternalEspInfo::default()
        };
    }
    let Some((_, free)) = disks::windows_boot_partition() else {
        return InternalEspInfo { required_mib: Some(required_mib), ..InternalEspInfo::default() };
    };
    InternalEspInfo {
        has_gpu_unlock_partition: false,
        checked: true,
        esp_free_bytes: Some(free),
        esp_free_mib: Some(free / (1024 * 1024)),
        required_mib: Some(required_mib),
        esp_too_small: free < min_esp_bytes,
        boot_partition_fits: turing_only(adapters) && free >= min_esp_bytes,
    }
}

/// Everything about this PC that the setup needs. `repo` is the folder with the files of this version.
pub fn collect_preflight_report(repo: Option<&Path>) -> PreflightReport {
    let firmware = win32::get_firmware_mode();
    let secure_boot = win32::get_secure_boot_enabled();
    let bitlocker_c = match win32::system_drive_letter() {
        Some(letter) => win32::get_bitlocker_status(&format!("{letter}:\\")),
        None => win32::BitLockerStatus { volume: String::new(), code: None, state:"Unknown".into(), active:None },
    };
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
    let mut stickless_status =
        install::inspect_stickless_upgrade_status(repo, &firmware_boot.driver_order);
    if let Some((waiting, _)) = internal_boot::waiting_driver().and_then(|d| install::sha256_file(&d).ok()) {
        if stickless_status.target_sha256.as_ref() == Some(&waiting) {
            stickless_status.recommendation = Some("The setup is ready. Restart the PC once, and the next start installs it.".into());
        }
    }
    let on_boot_partition = stickless_status.installed_volume.is_some()
        && stickless_status.installed_volume == disks::windows_boot_partition().map(|(root, _)| root);
    let internal_esp =
        inspect_internal_esp_space(&display_adapters, stickless_status.installed_on_disk, on_boot_partition);
    let guard = tweak::guard_for(&display_adapters);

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
        root_port_count: guard.root_port_count,
        ac_aspm: guard.ac_aspm,
        idle_guard_partial: guard.partial,
        adapter_guard: guard.adapters,
        idle_guard_active: guard.active,
        root_port_d3cold_protected: guard.root_port_d3cold_protected,
        power_source: guard.power_source,
        idle_guard_battery_warning: guard.drains_battery,
        display_adapters,
        device_power,
        nvml,
        s3_status: log_scan.s3_status,
        run_logs: log_scan.logs,
        fast_startup_resume: log_scan.fast_startup_resume,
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
        warnings.push(format!("BitLocker is active on {}. Check the recovery key before setup.",r.bitlocker_c.volume));
    } else if r.bitlocker_c.active.is_none() {
        warnings.push("Windows drive encryption status unknown. Check the recovery key before restarting.".into());
    }
    if r.secure_boot_enabled == Some(true) {
        if r.firmware_boot.secure_boot_blocks {
            warnings.push(
                "Secure Boot is enabled and AdaUnlock_SecureBoot.cer is NOT enrolled in UEFI db. Enroll it in BIOS Key Management (db -> Append) or disable Secure Boot."
                    .to_string(),
            );
        } else if r.firmware_boot.secure_boot_cert_in_db != Some(true) {
            warnings.push(
                "Secure Boot is enabled. Enroll AdaUnlock_SecureBoot.cer (db) if BOOTX64.EFI is blocked."
                    .to_string(),
            );
        }
    }
    if r.acpi_s3.s0ix_active {
        warnings.push(
            "Modern Standby (S0ix) detected: keeping the unlock across sleep ([P]) requires classic sleep mode (ACPI S3 / Suspend to RAM) in BIOS (many laptops omit this option)."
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
            "Turing GPU detected without EnableGpuFirmware=1: legacy CPU-RM causes Windows Error Code 43 after v2.1.5+ unlock. Run 'gpu-unlock tweak gsp enable' as Admin (or the switch in Universal-GPU-Unlock.exe) before rebooting."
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
        // A second card that cannot be unlocked anyway does not need any space.
        assert!(turing_only(&[mk(Some("Turing"))]) && turing_only(&[mk(Some("Turing")), mk(None)]));
        assert!(!turing_only(&[mk(Some("Turing")), mk(Some("Ada"))]) && !turing_only(&[mk(None)]) && !turing_only(&[]));
    }

    #[test]
    fn secure_boot_warning_is_hidden_when_cert_is_in_db() {
        let mut r = collect_preflight_report(None);
        r.secure_boot_enabled = Some(true);
        r.firmware_boot.secure_boot_blocks = false;
        r.firmware_boot.secure_boot_cert_in_db = Some(true);
        let (_, w_enrolled) = preflight_findings(&r);
        assert!(!w_enrolled.iter().any(|w| w.contains("Enroll AdaUnlock_SecureBoot.cer")), "{w_enrolled:?}");

        r.firmware_boot.secure_boot_cert_in_db = None;
        let (_, w_unknown) = preflight_findings(&r);
        assert!(w_unknown.iter().any(|w| w.contains("Enroll AdaUnlock_SecureBoot.cer")), "{w_unknown:?}");

        r.firmware_boot.secure_boot_blocks = true;
        r.firmware_boot.secure_boot_cert_in_db = Some(false);
        let (_, w_blocked) = preflight_findings(&r);
        assert!(w_blocked.iter().any(|w| w.contains("NOT enrolled")), "{w_blocked:?}");
    }
}
