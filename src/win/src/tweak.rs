use crate::model::{
    get_config_dir, load_user_config_from, normalize_gpu_uuid, save_user_config_to,
    IdleGuardBackupConfig, RegDwordBackupEntry,
};
use crate::nvml::NvmlSession;
use crate::win32::{self, DisplayAdapterInfo, ParentRootPortTarget, NVIDIA_DISPLAY_CLASS_KEY, SLEEP_FLYOUT_KEY};
use serde::Serialize;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const WAKE_TASK_NAME: &str = "UniversalGpuUnlock_ReapplyPL";
const D3COLD_SUPPORTED_VALUE: &str = "D3ColdSupported";
const D3COLD_ENABLED_VALUE: &str = "D3ColdEnabled";
const PNP_CAPABILITIES_VALUE: &str = "PnPCapabilities";
const PNP_DISABLE_D3COLD_POWER_DOWN: u32 = 24; // 0x18: keep parent PCIe Root Port out of D3cold (_PR3/_OFF)
const SUB_PCIEXPRESS_GUID: &str = "501a4d13-42af-4429-9fd1-a8218c268e20"; // SUB_PCIEXPRESS
const PCI_ASPM_GUID: &str = "ee12f906-d277-404b-b6da-e5fa1a576df5"; // ASPM (Link State Power Management)

#[derive(Debug, Clone, Serialize)]
pub struct TweakReport {
    pub ok: bool,
    pub dry_run: bool,
    pub target: String,
    pub action: String,
    pub active: Option<bool>,
    pub changed: bool,
    pub affected: Vec<String>,
    pub message: String,
}

pub fn tweak_gsp(action: &str, dry_run: bool) -> Result<TweakReport, String> {
    let adapters = win32::enumerate_nvidia_display_adapters();
    if adapters.is_empty() {
        return Err("No NVIDIA display adapters found in registry.".to_string());
    }
    let currently_enabled = adapters.iter().any(|a| a.enable_gpu_firmware == Some(1));
    match action {
        "status" => Ok(TweakReport {
            ok: true,
            dry_run,
            target: "gsp".into(),
            action: "status".into(),
            active: Some(currently_enabled),
            changed: false,
            affected: adapters
                .iter()
                .map(|a| format!("{} ({})", a.subkey, a.driver_desc))
                .collect(),
            message: if currently_enabled {
                "Turing GSP Mode (EnableGpuFirmware=1) is ENABLED.".into()
            } else {
                "Turing GSP Mode is DISABLED / Default (Legacy CPU-RM).".into()
            },
        }),
        "enable" | "on" => {
            let affected: Vec<String> = adapters
                .iter()
                .map(|a| format!("HKLM\\{NVIDIA_DISPLAY_CLASS_KEY}\\{} ({})", a.subkey, a.driver_desc))
                .collect();
            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "gsp".into(),
                    action: "enable".into(),
                    active: Some(true),
                    changed: !currently_enabled,
                    affected,
                    message: "Dry-run: would set EnableGpuFirmware=1 on NVIDIA display adapter(s)."
                        .into(),
                });
            }
            if !win32::is_elevated() {
                return Err("Administrator privileges required to modify EnableGpuFirmware.".into());
            }
            let mut undo: Vec<(String, Option<u32>)> = Vec::new();
            for a in &adapters {
                let key_path = format!("{NVIDIA_DISPLAY_CLASS_KEY}\\{}", a.subkey);
                if let Err(e) = win32::reg_write_hklm_dword(&key_path, "EnableGpuFirmware", 1) {
                    rollback_dword_changes(&undo, "EnableGpuFirmware");
                    return Err(e);
                }
                undo.push((key_path, a.enable_gpu_firmware));
            }
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "gsp".into(),
                action: "enable".into(),
                active: Some(true),
                changed: true,
                affected,
                message: "Enabled EnableGpuFirmware=1 across NVIDIA display adapter(s).".into(),
            })
        }
        "disable" | "off" => {
            let affected: Vec<String> = adapters
                .iter()
                .map(|a| format!("HKLM\\{NVIDIA_DISPLAY_CLASS_KEY}\\{} ({})", a.subkey, a.driver_desc))
                .collect();
            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "gsp".into(),
                    action: "disable".into(),
                    active: Some(false),
                    changed: currently_enabled,
                    affected,
                    message: "Dry-run: would remove EnableGpuFirmware from NVIDIA display adapter(s)."
                        .into(),
                });
            }
            if !win32::is_elevated() {
                return Err("Administrator privileges required to modify EnableGpuFirmware.".into());
            }
            let mut undo: Vec<(String, Option<u32>)> = Vec::new();
            for a in &adapters {
                let key_path = format!("{NVIDIA_DISPLAY_CLASS_KEY}\\{}", a.subkey);
                if let Err(e) = win32::reg_delete_hklm_value(&key_path, "EnableGpuFirmware") {
                    rollback_dword_changes(&undo, "EnableGpuFirmware");
                    return Err(e);
                }
                undo.push((key_path, a.enable_gpu_firmware));
            }
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "gsp".into(),
                action: "disable".into(),
                active: Some(false),
                changed: true,
                affected,
                message: "Removed EnableGpuFirmware; factory CPU-RM behavior restored.".into(),
            })
        }
        other => Err(format!(
            "Unknown gsp action '{other}' (expected status|enable|disable)."
        )),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct IdleGuardPlatformSummary {
    pub active: bool,
    pub mobile_platform: bool,
    pub root_port_d3cold_protected: Option<bool>,
    pub root_port_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ac_online: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_percent: Option<u8>,
    pub battery_drain_warning: bool,
}

/// Laptop/hybrid detection: a portable chassis (lid or real battery) or a mobile GPU.
/// A desktop with a USB UPS reports a battery too, so the battery alone is not enough;
/// see `win32::system_is_portable`.
fn detect_mobile_platform(adapters: &[DisplayAdapterInfo]) -> bool {
    win32::system_is_portable()
        || adapters
            .iter()
            .filter_map(|a| a.pci_device_id)
            .any(win32::is_mobile_gpu_device_id)
}

/// Live registry state of the guard: (RMDisableRtd3=1 on any adapter, number of protected root ports).
/// The status is derived only from this, never from the saved backup in the user config: a driver
/// reinstall removes RMDisableRtd3, and the guard must then show as off.
fn live_idle_guard_state(
    ops: &dyn IdleGuardOps,
    adapters: &[DisplayAdapterInfo],
    root_ports: &[ParentRootPortTarget],
) -> (bool, usize) {
    let rtd3_active = adapters
        .iter()
        .any(|a| ops.read_dword(&format!("{NVIDIA_DISPLAY_CLASS_KEY}\\{}", a.subkey), "RMDisableRtd3") == Some(1));
    let protected_ports = root_ports
        .iter()
        .filter(|rp| root_port_d3cold_protected(ops, rp))
        .count();
    (rtd3_active, protected_ports)
}

pub fn inspect_idle_guard_platform() -> IdleGuardPlatformSummary {
    let adapters = win32::enumerate_nvidia_display_adapters();
    let root_ports = win32::enumerate_nvidia_parent_root_ports(&adapters);
    let mobile_platform = detect_mobile_platform(&adapters);
    let (rtd3_active, protected_ports) = live_idle_guard_state(&LiveIdleGuardOps, &adapters, &root_ports);
    let active = rtd3_active;
    let root_port_d3cold_protected = if !mobile_platform || root_ports.is_empty() {
        None
    } else {
        Some(protected_ports == root_ports.len())
    };
    let pwr = win32::system_power_source();
    let battery_drain_warning = active && mobile_platform && pwr.ac_online == Some(false);
    IdleGuardPlatformSummary {
        active,
        mobile_platform,
        root_port_d3cold_protected,
        root_port_count: root_ports.len(),
        ac_online: pwr.ac_online,
        battery_percent: pwr.battery_percent,
        battery_drain_warning,
    }
}

pub fn tweak_idle_guard(action: &str, dry_run: bool) -> Result<TweakReport, String> {
    let adapters = win32::enumerate_nvidia_display_adapters();
    let root_ports = win32::enumerate_nvidia_parent_root_ports(&adapters);
    let is_mobile_platform = detect_mobile_platform(&adapters);
    let config_dir = get_config_dir();
    let mut ops = LiveIdleGuardOps;
    tweak_idle_guard_with_power(
        action,
        dry_run,
        &adapters,
        &root_ports,
        is_mobile_platform,
        win32::is_elevated(),
        &config_dir,
        win32::system_power_source(),
        &mut ops,
    )
}

trait IdleGuardOps {
    fn key_exists(&self, key_path: &str) -> bool;
    fn read_dword(&self, key_path: &str, value_name: &str) -> Option<u32>;
    fn write_dword(&mut self, key_path: &str, value_name: &str, value: u32) -> Result<(), String>;
    fn delete_value(&mut self, key_path: &str, value_name: &str) -> Result<bool, String>;
    fn set_pcie_aspm_ac(&mut self, value: u32) -> Result<(), String>;
}

struct LiveIdleGuardOps;

impl IdleGuardOps for LiveIdleGuardOps {
    fn key_exists(&self, key_path: &str) -> bool {
        win32::reg_hklm_key_exists(key_path)
    }

    fn read_dword(&self, key_path: &str, value_name: &str) -> Option<u32> {
        win32::reg_read_hklm_dword(key_path, value_name)
    }

    fn write_dword(&mut self, key_path: &str, value_name: &str, value: u32) -> Result<(), String> {
        win32::reg_write_hklm_dword(key_path, value_name, value)
    }

    fn delete_value(&mut self, key_path: &str, value_name: &str) -> Result<bool, String> {
        win32::reg_delete_hklm_value(key_path, value_name)
    }

    fn set_pcie_aspm_ac(&mut self, value: u32) -> Result<(), String> {
        set_pcie_aspm_ac(value)
    }
}

fn root_port_d3cold_protected(ops: &dyn IdleGuardOps, rp: &ParentRootPortTarget) -> bool {
    let d3_sup = ops.read_dword(&rp.root_port_enum_params_key, D3COLD_SUPPORTED_VALUE);
    let d3_en = ops.read_dword(&rp.root_port_enum_params_key, D3COLD_ENABLED_VALUE);
    let pnp = rp
        .root_port_class_key
        .as_deref()
        .and_then(|k| ops.read_dword(k, PNP_CAPABILITIES_VALUE));
    d3_sup == Some(0) && d3_en == Some(0) && (rp.root_port_class_key.is_none() || pnp == Some(PNP_DISABLE_D3COLD_POWER_DOWN))
}

#[allow(clippy::too_many_arguments)]
fn tweak_idle_guard_with(
    action: &str,
    dry_run: bool,
    adapters: &[DisplayAdapterInfo],
    root_ports: &[ParentRootPortTarget],
    is_mobile_platform: bool,
    elevated: bool,
    config_dir: &Path,
    ops: &mut dyn IdleGuardOps,
) -> Result<TweakReport, String> {
    tweak_idle_guard_with_power(
        action,
        dry_run,
        adapters,
        root_ports,
        is_mobile_platform,
        elevated,
        config_dir,
        win32::SystemPowerSourceInfo::default(),
        ops,
    )
}

#[allow(clippy::too_many_arguments)]
fn tweak_idle_guard_with_power(
    action: &str,
    dry_run: bool,
    adapters: &[DisplayAdapterInfo],
    root_ports: &[ParentRootPortTarget],
    is_mobile_platform: bool,
    elevated: bool,
    config_dir: &Path,
    power_source: win32::SystemPowerSourceInfo,
    ops: &mut dyn IdleGuardOps,
) -> Result<TweakReport, String> {
    let (rtd3_active, protected_ports) = live_idle_guard_state(&*ops, adapters, root_ports);
    let cfg = load_user_config_from(config_dir);
    // Live registry state only (RMDisableRtd3=1 on an adapter); cfg.idle_guard_backup is used
    // solely to restore values on disable, and mobile root-port protection is tracked separately.
    let guard_active = rtd3_active;

    match action {
        "status" => {
            let mut affected: Vec<String> = adapters
                .iter()
                .map(|a| format!("{} ({})", a.subkey, a.driver_desc))
                .collect();
            for rp in root_ports {
                let state = if root_port_d3cold_protected(ops, rp) {
                    "D3cold guard active"
                } else {
                    "default"
                };
                affected.push(format!(
                    "RootPort {} ({}) [{state}]",
                    rp.root_port_instance_id, rp.root_port_desc
                ));
            }
            // On a mobile platform with root ports the message always names the
            // "RootPort D3cold guard", active or not: gu_system_info.py's fallback
            // (used when preflight is unavailable) detects laptops by this text.
            let message = if !guard_active && is_mobile_platform && !root_ports.is_empty() {
                format!(
                    "Idle Relock Guard is DEFAULT (disabled; mobile platform, RootPort D3cold guard: {protected_ports}/{} port(s)).",
                    root_ports.len()
                )
            } else if !guard_active {
                "Idle Relock Guard is DEFAULT (disabled).".to_string()
            } else if is_mobile_platform && !root_ports.is_empty() {
                if power_source.ac_online == Some(false) {
                    let pct_txt = power_source
                        .battery_percent
                        .map(|p| format!("{p}%"))
                        .unwrap_or_else(|| "DC".to_string());
                    format!(
                        "Idle Relock Guard is ACTIVE on battery ({pct_txt}) (RMDisableRtd3=1, RootPort D3cold guard: {protected_ports}/{} port(s)): keeps dGPU out of 0 W D3cold and drains extra battery; disable when unplugged or use S4 Hibernate (0 W).",
                        root_ports.len()
                    )
                } else {
                    format!(
                        "Idle Relock Guard is ACTIVE (RMDisableRtd3=1, RootPort D3cold guard: {protected_ports}/{} port(s); applies on AC & battery — turn off unplugged to save battery, S4 Hibernate = 0 W).",
                        root_ports.len()
                    )
                }
            } else {
                "Idle Relock Guard (RMDisableRtd3=1) is ACTIVE.".to_string()
            };
            Ok(TweakReport {
                ok: true,
                dry_run,
                target: "idle-guard".into(),
                action: "status".into(),
                active: Some(guard_active),
                changed: false,
                affected,
                message,
            })
        }
        "enable" | "on" => {
            let mut desired: Vec<(String, &'static str, u32, String)> = Vec::new();
            for a in adapters {
                let key_path = format!("{NVIDIA_DISPLAY_CLASS_KEY}\\{}", a.subkey);
                desired.push((
                    key_path.clone(),
                    "RMDisableRtd3",
                    1,
                    format!(r"HKLM\{key_path}\RMDisableRtd3=1 ({})", a.driver_desc),
                ));
            }
            if is_mobile_platform {
                for rp in root_ports {
                    desired.push((
                        rp.root_port_enum_params_key.clone(),
                        D3COLD_SUPPORTED_VALUE,
                        0,
                        format!(
                            r"HKLM\{}\{D3COLD_SUPPORTED_VALUE}=0 ({})",
                            rp.root_port_enum_params_key, rp.root_port_desc
                        ),
                    ));
                    desired.push((
                        rp.root_port_enum_params_key.clone(),
                        D3COLD_ENABLED_VALUE,
                        0,
                        format!(
                            r"HKLM\{}\{D3COLD_ENABLED_VALUE}=0 ({})",
                            rp.root_port_enum_params_key, rp.root_port_desc
                        ),
                    ));
                    if let Some(ref class_key) = rp.root_port_class_key {
                        desired.push((
                            class_key.clone(),
                            PNP_CAPABILITIES_VALUE,
                            PNP_DISABLE_D3COLD_POWER_DOWN,
                            format!(
                                r"HKLM\{class_key}\{PNP_CAPABILITIES_VALUE}={PNP_DISABLE_D3COLD_POWER_DOWN} ({})",
                                rp.root_port_desc
                            ),
                        ));
                    }
                }
            }

            let mut affected: Vec<String> = desired.iter().map(|(_, _, _, desc)| desc.clone()).collect();
            affected.push("powercfg AC SUB_PCIEXPRESS ASPM=0".into());
            if !is_mobile_platform && !root_ports.is_empty() {
                affected.push("Desktop platform: parent PCIe Root Port D3cold guard skipped".into());
            }
            let would_change = desired
                .iter()
                .any(|(k, v, target, _)| ops.read_dword(k, v) != Some(*target))
                || !guard_active;

            if dry_run {
                let msg = if is_mobile_platform && !root_ports.is_empty() {
                    "Dry-run: would set AC PCIe ASPM off (SUB_PCIEXPRESS/ASPM=0), RMDisableRtd3=1, and parent PCIe Root Port D3cold guard (D3ColdSupported/Enabled=0, PnPCapabilities=24)."
                } else {
                    "Dry-run: would set AC PCIe ASPM off (SUB_PCIEXPRESS/ASPM=0) and RMDisableRtd3=1 on NVIDIA adapters."
                };
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "idle-guard".into(),
                    action: "enable".into(),
                    active: Some(true),
                    changed: would_change,
                    affected,
                    message: msg.into(),
                });
            }
            if !elevated {
                return Err("Administrator privileges required for Idle Relock Guard.".into());
            }

            // 1. Record the current values and save the backup BEFORE touching the registry.
            //    If the config cannot be written, nothing is changed; the original values
            //    can therefore never be lost. Entries that are already backed up keep their
            //    older (original) value when enable runs twice.
            let mut backup = if cfg.idle_guard_backup.active {
                cfg.idle_guard_backup.clone()
            } else {
                IdleGuardBackupConfig {
                    active: true,
                    entries: Vec::new(),
                }
            };
            let mut planned: Vec<(String, String, u32, Option<u32>)> = Vec::new();
            for (key_path, value_name, target_val, _) in &desired {
                let prev = ops.read_dword(key_path, value_name);
                planned.push((key_path.clone(), (*value_name).to_string(), *target_val, prev));
                let already_backed = backup.entries.iter().any(|b| {
                    b.key_path.eq_ignore_ascii_case(key_path)
                        && b.value_name.eq_ignore_ascii_case(value_name)
                });
                if !already_backed {
                    backup.entries.push(RegDwordBackupEntry {
                        key_path: key_path.clone(),
                        value_name: (*value_name).to_string(),
                        previous: prev,
                    });
                }
            }
            let original_cfg = cfg.clone();
            let mut next_cfg = cfg;
            next_cfg.idle_guard_backup = backup;
            save_user_config_to(config_dir, &next_cfg).map_err(|e| {
                format!("Idle Relock Guard not changed: the backup of the current values could not be saved ({e}).")
            })?;

            // 2. Apply. Any failure rolls back the registry and restores the previous config.
            let mut undo: Vec<(String, String, Option<u32>)> = Vec::new();
            for (key_path, value_name, target_val, prev) in &planned {
                if let Err(e) = ops.write_dword(key_path, value_name, *target_val) {
                    rollback_multi_dword_changes(ops, &undo);
                    let _ = save_user_config_to(config_dir, &original_cfg);
                    return Err(e);
                }
                undo.push((key_path.clone(), value_name.clone(), *prev));
            }
            if let Err(e) = ops.set_pcie_aspm_ac(0) {
                rollback_multi_dword_changes(ops, &undo);
                let _ = save_user_config_to(config_dir, &original_cfg);
                return Err(e);
            }

            let msg = if is_mobile_platform && !root_ports.is_empty() {
                "Idle Relock Guard enabled (PCIe ASPM AC OFF + RMDisableRtd3=1 + parent PCIe Root Port D3cold guard; note: keeps dGPU out of 0 W D3cold on battery too — disable unplugged to save battery, S4 Hibernate = 0 W)."
            } else {
                "Idle Relock Guard enabled (PCIe ASPM OFF + RMDisableRtd3=1)."
            };
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "idle-guard".into(),
                action: "enable".into(),
                active: Some(true),
                changed: true,
                affected,
                message: msg.into(),
            })
        }
        "disable" | "off" => {
            let mut revert_ops: Vec<(String, String, Option<u32>)> = Vec::new();
            for entry in cfg.idle_guard_backup.entries.iter().rev() {
                revert_ops.push((
                    entry.key_path.clone(),
                    entry.value_name.clone(),
                    entry.previous,
                ));
            }
            let push_fallback = |ops_vec: &mut Vec<(String, String, Option<u32>)>, key: String, val: &str| {
                let exists = ops_vec.iter().any(|(k, v, _)| {
                    k.eq_ignore_ascii_case(&key) && v.eq_ignore_ascii_case(val)
                });
                if !exists {
                    ops_vec.push((key, val.to_string(), None));
                }
            };
            // Fallback without a backup entry: only RMDisableRtd3, which this tool has always
            // set. Root-port values (D3ColdSupported/D3ColdEnabled/PnPCapabilities) are reverted
            // only from backup entries: without one they may be OEM or user settings.
            for a in adapters {
                push_fallback(
                    &mut revert_ops,
                    format!("{NVIDIA_DISPLAY_CLASS_KEY}\\{}", a.subkey),
                    "RMDisableRtd3",
                );
            }

            // A backed-up or fallback value whose key no longer exists (device re-enumerated, dock
            // or eGPU removed, driver reinstalled under a new subkey) is skipped: restoring it would
            // recreate a stale key, or fail under Enum\ and block the whole revert.
            let mut skipped: Vec<String> = Vec::new();
            revert_ops.retain(|(k, v, _prev)| {
                if !ops.key_exists(k) {
                    skipped.push(format!(r"HKLM\{k}\{v} -> skipped (key no longer present)"));
                    false
                } else {
                    true
                }
            });

            let mut affected: Vec<String> = revert_ops
                .iter()
                .map(|(k, v, prev)| match prev {
                    Some(p) => format!(r"HKLM\{k}\{v} -> restore {p}"),
                    None => format!(r"HKLM\{k}\{v} -> delete"),
                })
                .collect();
            affected.extend(skipped);
            affected.push("powercfg AC SUB_PCIEXPRESS ASPM=1".into());
            let would_change = guard_active || !revert_ops.is_empty();

            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "idle-guard".into(),
                    action: "disable".into(),
                    active: Some(false),
                    changed: would_change,
                    affected,
                    message: "Dry-run: would restore AC PCIe ASPM (SUB_PCIEXPRESS/ASPM=1), remove RMDisableRtd3, and restore backed-up Root-Port D3cold settings.".into(),
                });
            }
            if !elevated {
                return Err("Administrator privileges required to revert Idle Relock Guard.".into());
            }

            let mut undo: Vec<(String, String, Option<u32>)> = Vec::new();
            for (key_path, value_name, prev_target) in &revert_ops {
                let cur = ops.read_dword(key_path, value_name);
                let step_res = match prev_target {
                    Some(v) => ops.write_dword(key_path, value_name, *v),
                    None => ops.delete_value(key_path, value_name).map(|_| ()),
                };
                if let Err(e) = step_res {
                    rollback_multi_dword_changes(ops, &undo);
                    return Err(e);
                }
                undo.push((key_path.clone(), value_name.clone(), cur));
            }
            if let Err(e) = ops.set_pcie_aspm_ac(1) {
                rollback_multi_dword_changes(ops, &undo);
                return Err(e);
            }

            // The registry is already reverted here. A failed save only leaves a stale backup,
            // which no longer affects the status (that comes from the registry) and is reused
            // as the original values on the next enable.
            let mut next_cfg = cfg;
            next_cfg.idle_guard_backup = IdleGuardBackupConfig::default();
            save_user_config_to(config_dir, &next_cfg).map_err(|e| {
                format!("Idle Relock Guard was reverted, but the saved backup could not be cleared ({e}).")
            })?;

            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "idle-guard".into(),
                action: "disable".into(),
                active: Some(false),
                changed: true,
                affected,
                message: "Idle Relock Guard reverted to Windows power defaults.".into(),
            })
        }
        other => Err(format!(
            "Unknown idle-guard action '{other}' (expected status|enable|disable)."
        )),
    }
}

pub fn tweak_sleep_button(
    action: &str,
    restart_explorer: bool,
    dry_run: bool,
) -> Result<TweakReport, String> {
    let cur = win32::reg_read_hklm_dword(SLEEP_FLYOUT_KEY, "ShowSleepOption");
    let hidden = cur == Some(0);
    match action {
        "status" => Ok(TweakReport {
            ok: true,
            dry_run,
            target: "sleep-button".into(),
            action: "status".into(),
            active: Some(hidden),
            changed: false,
            affected: vec![format!("HKLM\\{SLEEP_FLYOUT_KEY}\\ShowSleepOption")],
            message: if hidden {
                "Start Menu Sleep button is HIDDEN (ShowSleepOption=0).".into()
            } else {
                "Start Menu Sleep button is VISIBLE (Windows default).".into()
            },
        }),
        "hide" | "disable" | "off" => {
            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "sleep-button".into(),
                    action: "hide".into(),
                    active: Some(true),
                    changed: !hidden,
                    affected: vec![format!("HKLM\\{SLEEP_FLYOUT_KEY}\\ShowSleepOption=0")],
                    message: "Dry-run: would hide Sleep button (ShowSleepOption=0).".into(),
                });
            }
            if !win32::is_elevated() {
                return Err("Administrator privileges required to modify ShowSleepOption.".into());
            }
            win32::reg_write_hklm_dword(SLEEP_FLYOUT_KEY, "ShowSleepOption", 0)?;
            if restart_explorer {
                let _ = Command::new("taskkill").args(["/f", "/im", "explorer.exe"]).output();
                let _ = Command::new("explorer.exe").spawn();
            }
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "sleep-button".into(),
                action: "hide".into(),
                active: Some(true),
                changed: true,
                affected: vec![format!("HKLM\\{SLEEP_FLYOUT_KEY}\\ShowSleepOption=0")],
                message: "Start Menu Sleep button HIDDEN (ShowSleepOption=0).".into(),
            })
        }
        "show" | "enable" | "on" => {
            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "sleep-button".into(),
                    action: "show".into(),
                    active: Some(false),
                    changed: hidden,
                    affected: vec![format!("HKLM\\{SLEEP_FLYOUT_KEY}\\ShowSleepOption")],
                    message: "Dry-run: would restore Start Menu Sleep button.".into(),
                });
            }
            if !win32::is_elevated() {
                return Err("Administrator privileges required to modify ShowSleepOption.".into());
            }
            win32::reg_delete_hklm_value(SLEEP_FLYOUT_KEY, "ShowSleepOption")?;
            if restart_explorer {
                let _ = Command::new("taskkill").args(["/f", "/im", "explorer.exe"]).output();
                let _ = Command::new("explorer.exe").spawn();
            }
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "sleep-button".into(),
                action: "show".into(),
                active: Some(false),
                changed: true,
                affected: vec![format!("HKLM\\{SLEEP_FLYOUT_KEY}\\ShowSleepOption")],
                message: "Start Menu Sleep button RESTORED.".into(),
            })
        }
        other => Err(format!(
            "Unknown sleep-button action '{other}' (expected status|hide|show)."
        )),
    }
}

pub fn tweak_hibernate(
    action: &str,
    create_shortcut: bool,
    dry_run: bool,
) -> Result<TweakReport, String> {
    let caps = win32::get_s3_capabilities();
    let s4 = caps.s4_supported.unwrap_or(false);
    let desktop = win32::get_desktop_dir();
    let shortcut_path = desktop.as_ref().map(|d| d.join("Fast-Unlock-Sleep.lnk"));
    let shortcut_exists = shortcut_path.as_ref().is_some_and(|p| p.is_file());

    match action {
        "status" => Ok(TweakReport {
            ok: true,
            dry_run,
            target: "hibernate".into(),
            action: "status".into(),
            active: Some(s4),
            changed: false,
            affected: shortcut_path
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect(),
            message: format!(
                "System S4 Hibernate={}, Desktop shortcut={}",
                if s4 { "SUPPORTED/ENABLED" } else { "OFF/UNSUPPORTED" },
                if shortcut_exists { "present" } else { "absent" }
            ),
        }),
        "enable" | "on" => {
            let mut affected = vec!["powercfg /hibernate on + /h /type full".to_string()];
            if create_shortcut {
                if let Some(ref p) = shortcut_path {
                    affected.push(p.to_string_lossy().into_owned());
                }
            }
            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "hibernate".into(),
                    action: "enable".into(),
                    active: Some(true),
                    changed: true,
                    affected,
                    message: format!(
                        "Dry-run: would enable full Windows hibernation{}.",
                        if create_shortcut { " and create Fast-Unlock-Sleep.lnk" } else { "" }
                    ),
                });
            }
            if !win32::is_elevated() {
                return Err("Administrator privileges required for powercfg /hibernate.".into());
            }
            let powercfg = win32::trusted_windows_exe("powercfg.exe")
                .ok_or_else(|| "System32\\powercfg.exe not found.".to_string())?;
            run_checked(&powercfg, &["/hibernate", "on"])?;
            run_checked(&powercfg, &["/h", "/type", "full"])?;

            if create_shortcut {
                if let Some(ref lnk) = shortcut_path {
                    let esc_lnk = lnk.to_string_lossy().replace('\'', "''");
                    let ps = format!(
                        "$ErrorActionPreference='Stop'; \
                         $wsh=New-Object -ComObject WScript.Shell; \
                         $sc=$wsh.CreateShortcut('{esc_lnk}'); \
                         $sc.TargetPath=\"$env:SystemRoot\\System32\\shutdown.exe\"; \
                         $sc.Arguments='/h'; \
                         $sc.IconLocation=\"$env:SystemRoot\\System32\\shell32.dll, 27\"; \
                         $sc.Description='Hibernate PC while preserving GPU rate-limiter unlock'; \
                         $sc.Save()"
                    );
                    win32::run_powershell_encoded(&ps)?;
                }
            }
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "hibernate".into(),
                action: "enable".into(),
                active: Some(true),
                changed: true,
                affected,
                message: "Enabled full Windows hibernation.".into(),
            })
        }
        other => Err(format!(
            "Unknown hibernate action '{other}' (expected status|enable)."
        )),
    }
}

pub fn tweak_wake_task(
    action: &str,
    gpu_selector: Option<&str>,
    watts: Option<u32>,
    min_mhz: Option<u32>,
    max_mhz: Option<u32>,
    dry_run: bool,
) -> Result<TweakReport, String> {
    let schtasks = win32::trusted_windows_exe("schtasks.exe")
        .ok_or_else(|| "System32\\schtasks.exe not found.".to_string())?;
    let active_now = Command::new(&schtasks)
        .args(["/Query", "/TN", WAKE_TASK_NAME])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    match action {
        "status" => Ok(TweakReport {
            ok: true,
            dry_run,
            target: "wake-task".into(),
            action: "status".into(),
            active: Some(active_now),
            changed: false,
            affected: vec![WAKE_TASK_NAME.to_string()],
            message: if active_now {
                format!("Scheduled Task '{WAKE_TASK_NAME}' is REGISTERED.")
            } else {
                format!("Scheduled Task '{WAKE_TASK_NAME}' is NOT registered.")
            },
        }),
        "disable" | "off" => {
            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "wake-task".into(),
                    action: "disable".into(),
                    active: Some(false),
                    changed: active_now,
                    affected: vec![WAKE_TASK_NAME.to_string()],
                    message: format!("Dry-run: would delete Scheduled Task '{WAKE_TASK_NAME}'."),
                });
            }
            if active_now {
                if !win32::is_elevated() {
                    return Err("Administrator privileges required to delete wake task.".into());
                }
                run_checked(&schtasks, &["/Delete", "/TN", WAKE_TASK_NAME, "/F"])?;
            }
            let cfg_dir = get_config_dir();
            let mut cfg = load_user_config_from(&cfg_dir);
            cfg.power_limit.reapply_on_wake = false;
            cfg.clock_lock.reapply_on_wake = false;
            let _ = save_user_config_to(&cfg_dir, &cfg);
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "wake-task".into(),
                action: "disable".into(),
                active: Some(false),
                changed: active_now,
                affected: vec![WAKE_TASK_NAME.to_string()],
                message: format!("Wake re-apply task '{WAKE_TASK_NAME}' disabled."),
            })
        }
        "enable" | "on" => {
            let uuid = resolve_wake_uuid(gpu_selector)?;
            let mut commands: Vec<Vec<String>> = Vec::new();
            if let Some(w) = watts {
                commands.push(vec!["-i".into(), uuid.clone(), "-pl".into(), w.to_string()]);
            }
            if let Some(max_c) = max_mhz {
                let min_c = min_mhz.unwrap_or(210);
                commands.push(vec![
                    "-i".into(),
                    uuid.clone(),
                    "-lgc".into(),
                    format!("{min_c},{max_c}"),
                ]);
            }
            if commands.is_empty() {
                return Err("Pass --watts <W> and/or --max <MHz> to enable wake-task.".into());
            }
            for cmd in &commands {
                let refs: Vec<&str> = cmd.iter().map(String::as_str).collect();
                if !win32::valid_nvidia_smi_tuning_args(&refs) {
                    return Err("Validated nvidia-smi wake arguments failed check.".into());
                }
            }
            let nvidia_smi = win32::trusted_windows_exe("nvidia-smi.exe")
                .ok_or_else(|| "System32\\nvidia-smi.exe not found.".to_string())?;
            let xml = build_wake_task_xml(&nvidia_smi.to_string_lossy(), &commands);

            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "wake-task".into(),
                    action: "enable".into(),
                    active: Some(true),
                    changed: true,
                    affected: commands
                        .iter()
                        .map(|c| format!("{} {}", nvidia_smi.display(), c.join(" ")))
                        .collect(),
                    message: format!("Dry-run: would register '{WAKE_TASK_NAME}' on Power-Troubleshooter Event 1."),
                });
            }
            if !win32::is_elevated() {
                return Err("Administrator privileges required to register wake task.".into());
            }
            let xml_path = env::temp_dir().join(format!("gu-wake-{}.xml", std::process::id()));
            fs::write(&xml_path, xml.as_bytes())
                .map_err(|e| format!("Failed writing task XML: {e}"))?;
            let create_res = run_checked(
                &schtasks,
                &[
                    "/Create",
                    "/TN",
                    WAKE_TASK_NAME,
                    "/XML",
                    &xml_path.to_string_lossy(),
                    "/F",
                ],
            );
            let _ = fs::remove_file(&xml_path);
            create_res?;

            let cfg_dir = get_config_dir();
            let mut cfg = load_user_config_from(&cfg_dir);
            if let Some(w) = watts {
                cfg.power_limit.gpu_index = Some(serde_json::Value::String(uuid.clone()));
                cfg.power_limit.reapply_on_wake = true;
                cfg.power_limit.target_watts = Some(w as f64);
            }
            if let Some(max_c) = max_mhz {
                let min_c = min_mhz.unwrap_or(210);
                cfg.clock_lock.gpu_index = Some(serde_json::Value::String(uuid.clone()));
                cfg.clock_lock.enabled = true;
                cfg.clock_lock.reapply_on_wake = true;
                cfg.clock_lock.min_mhz = Some(min_c);
                cfg.clock_lock.max_mhz = Some(max_c);
            }
            let _ = save_user_config_to(&cfg_dir, &cfg);

            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "wake-task".into(),
                action: "enable".into(),
                active: Some(true),
                changed: true,
                affected: commands
                    .iter()
                    .map(|c| format!("{} {}", nvidia_smi.display(), c.join(" ")))
                    .collect(),
                message: format!("Registered Scheduled Task '{WAKE_TASK_NAME}' for {uuid}."),
            })
        }
        other => Err(format!(
            "Unknown wake-task action '{other}' (expected status|enable|disable)."
        )),
    }
}

fn resolve_wake_uuid(selector: Option<&str>) -> Result<String, String> {
    if let Some(s) = selector {
        if let Some(norm) = normalize_gpu_uuid(s) {
            return Ok(norm);
        }
    }
    let sess = NvmlSession::open()?;
    let target = sess.resolve_target(selector)?;
    normalize_gpu_uuid(&target.uuid)
        .ok_or_else(|| format!("Wake task requires a valid GPU UUID (got '{}').", target.uuid))
}

pub fn build_wake_task_xml(nvidia_smi_path: &str, commands: &[Vec<String>]) -> String {
    let exe_esc = escape_xml(nvidia_smi_path);
    let mut actions = String::new();
    for args in commands {
        let arg_esc = escape_xml(&args.join(" "));
        actions.push_str(&format!(
            "<Exec><Command>{exe_esc}</Command><Arguments>{arg_esc}</Arguments></Exec>"
        ));
    }
    format!(
        "<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\n\
         <Triggers><EventTrigger><Enabled>true</Enabled>\n\
         <Subscription>&lt;QueryList&gt;&lt;Query Id=\"0\" Path=\"System\"&gt;&lt;Select Path=\"System\"&gt;*[System[Provider[@Name='Microsoft-Windows-Power-Troubleshooter'] and (EventID=1)]]&lt;/Select&gt;&lt;/Query&gt;&lt;/QueryList&gt;</Subscription>\n\
         </EventTrigger></Triggers>\n\
         <Principals><Principal id=\"Author\"><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>\n\
         <Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries></Settings>\n\
         <Actions Context=\"Author\">{actions}</Actions></Task>"
    )
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn build_pcie_aspm_ac_args(value: u32) -> [&'static str; 5] {
    let idx = match value {
        0 => "0",
        1 => "1",
        _ => "2",
    };
    ["/setacvalueindex", "scheme_current", SUB_PCIEXPRESS_GUID, PCI_ASPM_GUID, idx]
}

fn set_pcie_aspm_ac(value: u32) -> Result<(), String> {
    let powercfg = win32::trusted_windows_exe("powercfg.exe")
        .ok_or_else(|| "System32\\powercfg.exe not found.".to_string())?;
    let args = build_pcie_aspm_ac_args(value);
    run_checked(&powercfg, &args)?;
    run_checked(&powercfg, &["/setactive", "scheme_current"])?;
    Ok(())
}

fn run_checked(exe: &PathBuf, args: &[&str]) -> Result<(), String> {
    let out = Command::new(exe)
        .args(args)
        .output()
        .map_err(|e| format!("Failed invoking {}: {e}", exe.display()))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if !stderr.is_empty() { stderr } else { stdout };
        return Err(if msg.is_empty() {
            format!("{} exited with code {:?}", exe.display(), out.status.code())
        } else {
            msg
        });
    }
    Ok(())
}

fn rollback_dword_changes(undo: &[(String, Option<u32>)], value_name: &str) {
    for (key_path, prev) in undo.iter().rev() {
        match prev {
            Some(v) => {
                let _ = win32::reg_write_hklm_dword(key_path, value_name, *v);
            }
            None => {
                let _ = win32::reg_delete_hklm_value(key_path, value_name);
            }
        }
    }
}

fn rollback_multi_dword_changes(ops: &mut dyn IdleGuardOps, undo: &[(String, String, Option<u32>)]) {
    for (key_path, value_name, prev) in undo.iter().rev() {
        match prev {
            Some(v) => {
                let _ = ops.write_dword(key_path, value_name, *v);
            }
            None => {
                let _ = ops.delete_value(key_path, value_name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct MockIdleGuardOps {
        regs: BTreeMap<(String, String), u32>,
        aspm_calls: Vec<u32>,
        fail_write_value: Option<&'static str>,
        fail_aspm: bool,
        missing_keys: Vec<String>,
    }

    impl MockIdleGuardOps {
        fn new() -> Self {
            Self {
                regs: BTreeMap::new(),
                aspm_calls: Vec::new(),
                fail_write_value: None,
                fail_aspm: false,
                missing_keys: Vec::new(),
            }
        }

        fn key(k: &str, v: &str) -> (String, String) {
            (k.to_ascii_lowercase(), v.to_ascii_lowercase())
        }
    }

    impl IdleGuardOps for MockIdleGuardOps {
        fn key_exists(&self, key_path: &str) -> bool {
            !self.missing_keys.iter().any(|k| k.eq_ignore_ascii_case(key_path))
        }

        fn read_dword(&self, key_path: &str, value_name: &str) -> Option<u32> {
            self.regs.get(&Self::key(key_path, value_name)).copied()
        }

        fn write_dword(&mut self, key_path: &str, value_name: &str, value: u32) -> Result<(), String> {
            if self.fail_write_value == Some(value_name) {
                return Err(format!("Simulated write failure on {value_name}"));
            }
            self.regs.insert(Self::key(key_path, value_name), value);
            Ok(())
        }

        fn delete_value(&mut self, key_path: &str, value_name: &str) -> Result<bool, String> {
            Ok(self.regs.remove(&Self::key(key_path, value_name)).is_some())
        }

        fn set_pcie_aspm_ac(&mut self, value: u32) -> Result<(), String> {
            if self.fail_aspm {
                return Err("Simulated powercfg failure".to_string());
            }
            self.aspm_calls.push(value);
            Ok(())
        }
    }

    fn temp_cfg_dir(tag: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("gu-tweak-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn builds_safe_nvidia_smi_only_wake_task_xml() {
        let xml = build_wake_task_xml(
            r"C:\Windows\System32\nvidia-smi.exe",
            &[vec![
                "-i".into(),
                "GPU-12345678-2222-3333-4444-123456789abc".into(),
                "-pl".into(),
                "400".into(),
            ]],
        );
        assert!(xml.contains(r"<Command>C:\Windows\System32\nvidia-smi.exe</Command>"));
        assert!(xml.contains("<Arguments>-i GPU-12345678-2222-3333-4444-123456789abc -pl 400</Arguments>"));
        assert!(!xml.contains("quick_check.py"));
        assert!(!xml.contains("powershell"));
    }

    #[test]
    fn mobile_idle_guard_applies_and_rolls_back_parent_root_port_cleanly() {
        let cfg_dir = temp_cfg_dir("mobile-ok");
        let adapters = vec![DisplayAdapterInfo {
            subkey: "0001".into(),
            driver_desc: "NVIDIA GeForce RTX 3050 Ti Laptop GPU".into(),
            matching_device_id: Some(r"pci\ven_10de&dev_25e0".into()),
            pci_device_id: Some(0x25e0),
            arch_family: Some("Ampere".into()),
            known_label: Some("RTX 3050 Ti Laptop".into()),
            enable_gpu_firmware: None,
            rm_disable_rtd3: None,
        }];
        let rp_enum = r"SYSTEM\CurrentControlSet\Enum\PCI\VEN_1022&DEV_1633\3&2222&0&09\Device Parameters";
        let rp_cls = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e97d-e325-11ce-bfc1-08002be10318}\0005";
        let unrelated_cls = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e97d-e325-11ce-bfc1-08002be10318}\0009";
        let root_ports = vec![ParentRootPortTarget {
            gpu_instance_id: r"PCI\VEN_10DE&DEV_25E0\4&1111&0&0008".into(),
            gpu_driver_subkey: "0001".into(),
            root_port_instance_id: r"PCI\VEN_1022&DEV_1633\3&2222&0&09".into(),
            root_port_desc: "PCI Express Root Port".into(),
            root_port_enum_params_key: rp_enum.into(),
            root_port_class_key: Some(rp_cls.into()),
        }];

        let mut ops = MockIdleGuardOps::new();
        ops.regs.insert(MockIdleGuardOps::key(rp_enum, D3COLD_SUPPORTED_VALUE), 1);
        ops.regs.insert(MockIdleGuardOps::key(rp_cls, PNP_CAPABILITIES_VALUE), 16);
        ops.regs.insert(MockIdleGuardOps::key(unrelated_cls, PNP_CAPABILITIES_VALUE), 0);

        let gpu_cls = format!(r"{NVIDIA_DISPLAY_CLASS_KEY}\0001");

        // Dry-run must perform zero writes
        let dry = tweak_idle_guard_with("enable", true, &adapters, &root_ports, true, false, &cfg_dir, &mut ops).unwrap();
        assert!(dry.dry_run && dry.changed);
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), None);
        assert_eq!(ops.read_dword(rp_enum, D3COLD_SUPPORTED_VALUE), Some(1));
        assert!(ops.aspm_calls.is_empty());

        // Enable writes RMDisableRtd3=1 + Root Port D3cold=0 + PnPCapabilities=24 + ASPM=0
        let en = tweak_idle_guard_with("enable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert!(en.active == Some(true) && en.changed);
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), Some(1));
        assert_eq!(ops.read_dword(rp_enum, D3COLD_SUPPORTED_VALUE), Some(0));
        assert_eq!(ops.read_dword(rp_enum, D3COLD_ENABLED_VALUE), Some(0));
        assert_eq!(ops.read_dword(rp_cls, PNP_CAPABILITIES_VALUE), Some(24));
        assert_eq!(ops.read_dword(unrelated_cls, PNP_CAPABILITIES_VALUE), Some(0));
        assert_eq!(ops.aspm_calls, vec![0]);

        // Running enable twice must NOT clobber the saved OEM backup (1 and 16)
        let _ = tweak_idle_guard_with("enable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();

        // Status detects active guard
        let st = tweak_idle_guard_with("status", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert_eq!(st.active, Some(true));
        assert!(st.message.contains("RootPort D3cold guard: 1/1"));

        // Disable rolls back OEM values cleanly
        let dis = tweak_idle_guard_with("disable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert_eq!(dis.active, Some(false));
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), None);
        assert_eq!(ops.read_dword(rp_enum, D3COLD_SUPPORTED_VALUE), Some(1));
        assert_eq!(ops.read_dword(rp_enum, D3COLD_ENABLED_VALUE), None);
        assert_eq!(ops.read_dword(rp_cls, PNP_CAPABILITIES_VALUE), Some(16));
        assert_eq!(ops.read_dword(unrelated_cls, PNP_CAPABILITIES_VALUE), Some(0));
        assert_eq!(ops.aspm_calls, vec![0, 0, 1]);

        let _ = fs::remove_dir_all(&cfg_dir);
    }

    #[test]
    fn mobile_idle_guard_rolls_back_atomically_on_partial_write_or_aspm_failure() {
        let cfg_dir = temp_cfg_dir("mobile-fail");
        let adapters = vec![DisplayAdapterInfo {
            subkey: "0000".into(),
            driver_desc: "NVIDIA GeForce RTX 4050 Laptop GPU".into(),
            matching_device_id: Some(r"pci\ven_10de&dev_28a1".into()),
            pci_device_id: Some(0x28a1),
            arch_family: Some("Ada".into()),
            known_label: Some("RTX 4050 Laptop / Max-Q".into()),
            enable_gpu_firmware: None,
            rm_disable_rtd3: None,
        }];
        let rp_enum = r"SYSTEM\CurrentControlSet\Enum\PCI\VEN_8086&DEV_A70D\3&1&0\Device Parameters";
        let rp_cls = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e97d-e325-11ce-bfc1-08002be10318}\0001";
        let root_ports = vec![ParentRootPortTarget {
            gpu_instance_id: r"PCI\VEN_10DE&DEV_28A1\4&1&0&0008".into(),
            gpu_driver_subkey: "0000".into(),
            root_port_instance_id: r"PCI\VEN_8086&DEV_A70D\3&1&0".into(),
            root_port_desc: "PCI Express Root Port".into(),
            root_port_enum_params_key: rp_enum.into(),
            root_port_class_key: Some(rp_cls.into()),
        }];

        let mut ops = MockIdleGuardOps::new();
        ops.regs.insert(MockIdleGuardOps::key(rp_enum, D3COLD_SUPPORTED_VALUE), 1);
        ops.fail_write_value = Some(PNP_CAPABILITIES_VALUE);

        let err = tweak_idle_guard_with("enable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap_err();
        assert!(err.contains("PnPCapabilities"));
        let gpu_cls = format!(r"{NVIDIA_DISPLAY_CLASS_KEY}\0000");
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), None);
        assert_eq!(ops.read_dword(rp_enum, D3COLD_SUPPORTED_VALUE), Some(1));
        assert_eq!(ops.read_dword(rp_enum, D3COLD_ENABLED_VALUE), None);
        assert_eq!(ops.read_dword(rp_cls, PNP_CAPABILITIES_VALUE), None);

        // Also test powercfg failure rolling back all registry changes
        ops.fail_write_value = None;
        ops.fail_aspm = true;
        let err2 = tweak_idle_guard_with("enable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap_err();
        assert!(err2.contains("powercfg"));
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), None);
        assert_eq!(ops.read_dword(rp_enum, D3COLD_SUPPORTED_VALUE), Some(1));
        assert_eq!(ops.read_dword(rp_cls, PNP_CAPABILITIES_VALUE), None);

        // Desktop platform must leave its Root Port untouched
        ops.fail_aspm = false;
        let desk = tweak_idle_guard_with("enable", false, &adapters, &root_ports, false, true, &cfg_dir, &mut ops).unwrap();
        assert_eq!(desk.active, Some(true));
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), Some(1));
        assert_eq!(ops.read_dword(rp_enum, D3COLD_SUPPORTED_VALUE), Some(1));
        assert_eq!(ops.read_dword(rp_cls, PNP_CAPABILITIES_VALUE), None);

        let _ = fs::remove_dir_all(&cfg_dir);
    }

    fn laptop_fixture() -> (Vec<DisplayAdapterInfo>, Vec<ParentRootPortTarget>, &'static str, &'static str) {
        let adapters = vec![DisplayAdapterInfo {
            subkey: "0002".into(),
            driver_desc: "NVIDIA GeForce RTX 4060 Laptop GPU".into(),
            matching_device_id: Some(r"pci\ven_10de&dev_28a0".into()),
            pci_device_id: Some(0x28a0),
            arch_family: Some("Ada".into()),
            known_label: Some("RTX 4060 Laptop".into()),
            enable_gpu_firmware: None,
            rm_disable_rtd3: None,
        }];
        let rp_enum = r"SYSTEM\CurrentControlSet\Enum\PCI\VEN_8086&DEV_7ECC\3&9&0\Device Parameters";
        let rp_cls = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e97d-e325-11ce-bfc1-08002be10318}\0007";
        let root_ports = vec![ParentRootPortTarget {
            gpu_instance_id: r"PCI\VEN_10DE&DEV_28A0\4&9&0&0008".into(),
            gpu_driver_subkey: "0002".into(),
            root_port_instance_id: r"PCI\VEN_8086&DEV_7ECC\3&9&0".into(),
            root_port_desc: "PCI Express Root Port".into(),
            root_port_enum_params_key: rp_enum.into(),
            root_port_class_key: Some(rp_cls.into()),
        }];
        (adapters, root_ports, rp_enum, rp_cls)
    }

    #[test]
    fn idle_guard_status_comes_from_registry_not_from_stale_backup() {
        let cfg_dir = temp_cfg_dir("stale-backup");
        let (adapters, root_ports, _, _) = laptop_fixture();
        let gpu_cls = format!(r"{NVIDIA_DISPLAY_CLASS_KEY}\0002");
        let mut ops = MockIdleGuardOps::new();

        tweak_idle_guard_with("enable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        // A clean driver reinstall wipes RMDisableRtd3 and the root-port values, the backup stays.
        ops.regs.clear();
        let st = tweak_idle_guard_with("status", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert_eq!(st.active, Some(false), "a saved backup alone must not report the guard as active");
        // The mobile marker stays in the message while the guard is off (Python fallback relies on it).
        assert!(st.message.contains("RootPort D3cold guard"));
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), None);

        let _ = fs::remove_dir_all(&cfg_dir);
    }

    #[test]
    fn idle_guard_disable_never_deletes_root_port_values_without_backup() {
        let cfg_dir = temp_cfg_dir("no-backup");
        let (adapters, root_ports, rp_enum, rp_cls) = laptop_fixture();
        let gpu_cls = format!(r"{NVIDIA_DISPLAY_CLASS_KEY}\0002");
        let mut ops = MockIdleGuardOps::new();
        // OEM firmware/driver already set these; this tool never wrote them (no backup in config).
        ops.regs.insert(MockIdleGuardOps::key(rp_enum, D3COLD_SUPPORTED_VALUE), 0);
        ops.regs.insert(MockIdleGuardOps::key(rp_enum, D3COLD_ENABLED_VALUE), 0);
        ops.regs.insert(MockIdleGuardOps::key(rp_cls, PNP_CAPABILITIES_VALUE), 24);
        ops.regs.insert(MockIdleGuardOps::key(&gpu_cls, "RMDisableRtd3"), 1);

        tweak_idle_guard_with("disable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), None);
        assert_eq!(ops.read_dword(rp_enum, D3COLD_SUPPORTED_VALUE), Some(0));
        assert_eq!(ops.read_dword(rp_enum, D3COLD_ENABLED_VALUE), Some(0));
        assert_eq!(ops.read_dword(rp_cls, PNP_CAPABILITIES_VALUE), Some(24));

        let _ = fs::remove_dir_all(&cfg_dir);
    }

    #[test]
    fn idle_guard_disable_skips_backed_up_keys_that_no_longer_exist() {
        let cfg_dir = temp_cfg_dir("vanished-key");
        let (adapters, root_ports, rp_enum, rp_cls) = laptop_fixture();
        let mut ops = MockIdleGuardOps::new();
        ops.regs.insert(MockIdleGuardOps::key(rp_enum, D3COLD_SUPPORTED_VALUE), 1);
        ops.regs.insert(MockIdleGuardOps::key(rp_cls, PNP_CAPABILITIES_VALUE), 16);
        tweak_idle_guard_with("enable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();

        // The root port was re-enumerated: its old Enum key is gone (with both Some and None backups).
        ops.missing_keys.push(rp_enum.to_string());
        ops.fail_write_value = Some(D3COLD_SUPPORTED_VALUE);
        let dry = tweak_idle_guard_with("disable", true, &adapters, &root_ports, true, false, &cfg_dir, &mut ops).unwrap();
        assert!(dry.affected.iter().any(|a| a.contains("D3ColdEnabled -> skipped (key no longer present)")));
        let dis = tweak_idle_guard_with("disable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert!(dis.affected.iter().any(|a| a.contains("skipped (key no longer present)")));
        assert_eq!(ops.read_dword(rp_cls, PNP_CAPABILITIES_VALUE), Some(16));
        let cfg = load_user_config_from(&cfg_dir);
        assert!(cfg.idle_guard_backup.is_empty(), "backup must be cleared after a successful revert");

        let _ = fs::remove_dir_all(&cfg_dir);
    }

    #[test]
    fn idle_guard_reports_inactive_when_driver_reinstall_removes_rtd3_on_laptop() {
        let cfg_dir = temp_cfg_dir("laptop-reinstall");
        let (adapters, root_ports, rp_enum, rp_cls) = laptop_fixture();
        let gpu_cls = format!(r"{NVIDIA_DISPLAY_CLASS_KEY}\0002");
        let mut ops = MockIdleGuardOps::new();

        // OEM or prior enable protected the Root Port, while a clean NVIDIA driver install removed RMDisableRtd3.
        ops.regs.insert(MockIdleGuardOps::key(rp_enum, D3COLD_SUPPORTED_VALUE), 0);
        ops.regs.insert(MockIdleGuardOps::key(rp_enum, D3COLD_ENABLED_VALUE), 0);
        ops.regs.insert(MockIdleGuardOps::key(rp_cls, PNP_CAPABILITIES_VALUE), 24);
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), None);

        let st = tweak_idle_guard_with("status", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert_eq!(st.active, Some(false), "missing RMDisableRtd3 must keep guard OFF even when root port D3cold=0");
        assert!(!st.message.contains("RMDisableRtd3=1"));
        assert!(st.message.contains("RootPort D3cold guard: 1/1"));
        assert_eq!(
            build_pcie_aspm_ac_args(0),
            [
                "/setacvalueindex",
                "scheme_current",
                "501a4d13-42af-4429-9fd1-a8218c268e20",
                "ee12f906-d277-404b-b6da-e5fa1a576df5",
                "0"
            ]
        );
        assert_eq!(build_pcie_aspm_ac_args(1)[4], "1");

        let _ = fs::remove_dir_all(&cfg_dir);
    }

    #[test]
    fn idle_guard_enable_changes_nothing_when_backup_cannot_be_saved() {
        let base = temp_cfg_dir("unsaveable");
        // A file where the config directory should be: create_dir_all fails.
        let cfg_dir = base.join("config-is-a-file");
        fs::write(&cfg_dir, b"x").unwrap();
        let (adapters, root_ports, rp_enum, _) = laptop_fixture();
        let gpu_cls = format!(r"{NVIDIA_DISPLAY_CLASS_KEY}\0002");
        let mut ops = MockIdleGuardOps::new();
        ops.regs.insert(MockIdleGuardOps::key(rp_enum, D3COLD_SUPPORTED_VALUE), 1);

        let err = tweak_idle_guard_with("enable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap_err();
        assert!(err.contains("not changed"));
        assert_eq!(ops.read_dword(&gpu_cls, "RMDisableRtd3"), None);
        assert_eq!(ops.read_dword(rp_enum, D3COLD_SUPPORTED_VALUE), Some(1));
        assert!(ops.aspm_calls.is_empty());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn mobile_idle_guard_status_warns_when_active_on_battery() {
        let cfg_dir = temp_cfg_dir("mobile-battery");
        let (adapters, root_ports, rp_enum, _) = laptop_fixture();
        let mut ops = MockIdleGuardOps::new();
        ops.regs.insert(MockIdleGuardOps::key(rp_enum, D3COLD_SUPPORTED_VALUE), 1);

        let en = tweak_idle_guard_with_power(
            "enable",
            false,
            &adapters,
            &root_ports,
            true,
            true,
            &cfg_dir,
            win32::SystemPowerSourceInfo {
                ac_online: Some(true),
                battery_percent: Some(100),
                battery_saver: Some(false),
            },
            &mut ops,
        )
        .unwrap();
        assert!(en.message.contains("keeps dGPU out of 0 W D3cold on battery too"));

        let on_batt = tweak_idle_guard_with_power(
            "status",
            false,
            &adapters,
            &root_ports,
            true,
            true,
            &cfg_dir,
            win32::SystemPowerSourceInfo {
                ac_online: Some(false),
                battery_percent: Some(58),
                battery_saver: Some(false),
            },
            &mut ops,
        )
        .unwrap();
        assert!(on_batt.message.contains("ACTIVE on battery (58%)"));
        assert!(on_batt.message.contains("RootPort D3cold guard: 1/1"));

        let on_ac = tweak_idle_guard_with_power(
            "status",
            false,
            &adapters,
            &root_ports,
            true,
            true,
            &cfg_dir,
            win32::SystemPowerSourceInfo {
                ac_online: Some(true),
                battery_percent: Some(100),
                battery_saver: Some(false),
            },
            &mut ops,
        )
        .unwrap();
        assert!(!on_ac.message.contains("ACTIVE on battery"));
        assert!(on_ac.message.contains("applies on AC & battery"));

        let _ = fs::remove_dir_all(&cfg_dir);
    }
}
