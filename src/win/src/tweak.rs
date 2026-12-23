use crate::model::{
    get_config_dir, load_user_config_for_write, load_user_config_from, normalize_gpu_uuid, save_user_config_to,
    IdleGuardBackupConfig, RegDwordBackupEntry,
};
use crate::nvml::NvmlSession;
use crate::win32::{self, DisplayAdapterInfo, ParentRootPortTarget, NVIDIA_DISPLAY_CLASS_KEY, SLEEP_FLYOUT_KEY};
use serde::Serialize;
use std::env;
use std::fs;
use std::os::windows::process::CommandExt;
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
    pub power_source: win32::SystemPowerSourceInfo,
    /// The guard keeps a laptop's dGPU powered while it runs on battery.
    pub drains_battery: bool,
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

fn guard_drains_battery(active: bool, mobile: bool, power: &win32::SystemPowerSourceInfo) -> bool {
    active && mobile && power.ac_online == Some(false)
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
    let power_source = win32::system_power_source();
    IdleGuardPlatformSummary {
        active,
        mobile_platform,
        root_port_d3cold_protected,
        root_port_count: root_ports.len(),
        power_source,
        drains_battery: guard_drains_battery(active, mobile_platform, &power_source),
    }
}

pub fn tweak_idle_guard(action: &str, dry_run: bool) -> Result<TweakReport, String> {
    let adapters = win32::enumerate_nvidia_display_adapters();
    let root_ports = win32::enumerate_nvidia_parent_root_ports(&adapters);
    let config_dir = get_config_dir();
    let ctx = IdleGuardContext {
        dry_run,
        adapters: &adapters,
        root_ports: &root_ports,
        is_mobile_platform: detect_mobile_platform(&adapters),
        elevated: win32::is_elevated(),
        config_dir: &config_dir,
        power_source: win32::system_power_source(),
    };
    run_idle_guard_action(action, &ctx, &mut LiveIdleGuardOps)
}

trait IdleGuardOps {
    fn key_exists(&self, key_path: &str) -> bool;
    fn read_dword(&self, key_path: &str, value_name: &str) -> Option<u32>;
    fn write_dword(&mut self, key_path: &str, value_name: &str, value: u32) -> Result<(), String>;
    fn delete_value(&mut self, key_path: &str, value_name: &str) -> Result<bool, String>;
    fn query_pcie_aspm_ac(&self) -> Option<u32>;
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

    fn query_pcie_aspm_ac(&self) -> Option<u32> {
        query_pcie_aspm_ac()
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
    d3_sup == Some(0)
        && d3_en == Some(0)
        && (rp.root_port_class_key.is_none()
            || pnp
                .map(|v| (v & PNP_DISABLE_D3COLD_POWER_DOWN) == PNP_DISABLE_D3COLD_POWER_DOWN)
                .unwrap_or(false))
}

/// Everything an idle-guard action needs to know about this PC.
#[derive(Clone, Copy)]
struct IdleGuardContext<'a> {
    dry_run: bool,
    adapters: &'a [DisplayAdapterInfo],
    root_ports: &'a [ParentRootPortTarget],
    is_mobile_platform: bool,
    elevated: bool,
    config_dir: &'a Path,
    power_source: win32::SystemPowerSourceInfo,
}

impl IdleGuardContext<'_> {
    /// True when the guard also covers the parent root ports (laptops only).
    fn guards_root_ports(&self) -> bool {
        self.is_mobile_platform && !self.root_ports.is_empty()
    }

    fn report(&self, action: &str, active: bool, changed: bool, affected: Vec<String>, message: &str) -> TweakReport {
        TweakReport {
            ok: true,
            dry_run: self.dry_run,
            target: "idle-guard".into(),
            action: action.into(),
            active: Some(active),
            changed,
            affected,
            message: message.into(),
        }
    }
}

/// One registry value the guard sets.
struct GuardValue {
    key_path: String,
    value_name: &'static str,
    target: u32,
    description: String,
}

/// Registry value and what it held before (None: it did not exist).
type SavedValue = (String, String, Option<u32>);

fn display_class_key(adapter: &DisplayAdapterInfo) -> String {
    format!("{NVIDIA_DISPLAY_CLASS_KEY}\\{}", adapter.subkey)
}

fn run_idle_guard_action(
    action: &str,
    ctx: &IdleGuardContext,
    ops: &mut dyn IdleGuardOps,
) -> Result<TweakReport, String> {
    match action {
        "status" => Ok(idle_guard_status(ctx, ops)),
        "enable" | "on" => idle_guard_enable(ctx, ops),
        "disable" | "off" => idle_guard_disable(ctx, ops),
        other => Err(format!(
            "Unknown idle-guard action '{other}' (expected status|enable|disable)."
        )),
    }
}

/// The state comes from the live registry only (RMDisableRtd3=1 on an adapter). The saved
/// backup is used solely to restore values on disable, and root-port protection is
/// reported separately.
fn idle_guard_status(ctx: &IdleGuardContext, ops: &dyn IdleGuardOps) -> TweakReport {
    let (active, protected_ports) = live_idle_guard_state(ops, ctx.adapters, ctx.root_ports);
    let mut affected: Vec<String> = ctx
        .adapters
        .iter()
        .map(|a| format!("{} ({})", a.subkey, a.driver_desc))
        .collect();
    for rp in ctx.root_ports {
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

    let ports = format!("RootPort D3cold guard: {protected_ports}/{} port(s)", ctx.root_ports.len());
    let message = match (active, ctx.guards_root_ports()) {
        (false, true) => format!("Idle Relock Guard is DEFAULT (disabled; mobile platform, {ports})."),
        (false, false) => "Idle Relock Guard is DEFAULT (disabled).".to_string(),
        (true, true) if ctx.power_source.ac_online == Some(false) => format!(
            "Idle Relock Guard is ACTIVE on battery ({}) (RMDisableRtd3=1, {ports}): keeps dGPU out of 0 W D3cold and drains extra battery; disable when unplugged or use S4 Hibernate (0 W).",
            ctx.power_source.battery_text()
        ),
        (true, true) => format!(
            "Idle Relock Guard is ACTIVE (RMDisableRtd3=1, {ports}; applies on AC & battery — turn off unplugged to save battery, S4 Hibernate = 0 W)."
        ),
        (true, false) => "Idle Relock Guard (RMDisableRtd3=1) is ACTIVE.".to_string(),
    };
    ctx.report("status", active, false, affected, &message)
}

/// RMDisableRtd3 on every NVIDIA adapter, plus the D3cold values of the parent root ports on laptops.
fn idle_guard_values(ctx: &IdleGuardContext, ops: &dyn IdleGuardOps) -> Vec<GuardValue> {
    let mut values = Vec::new();
    for a in ctx.adapters {
        let key_path = display_class_key(a);
        values.push(GuardValue {
            description: format!(r"HKLM\{key_path}\RMDisableRtd3=1 ({})", a.driver_desc),
            key_path,
            value_name: "RMDisableRtd3",
            target: 1,
        });
    }
    if !ctx.is_mobile_platform {
        return values;
    }
    for rp in ctx.root_ports {
        let mut add = |key: &str, value_name: &'static str, target: u32| {
            values.push(GuardValue {
                key_path: key.to_string(),
                value_name,
                target,
                description: format!(r"HKLM\{key}\{value_name}={target} ({})", rp.root_port_desc),
            });
        };
        add(&rp.root_port_enum_params_key, D3COLD_SUPPORTED_VALUE, 0);
        add(&rp.root_port_enum_params_key, D3COLD_ENABLED_VALUE, 0);
        if let Some(ref class_key) = rp.root_port_class_key {
            let cur_pnp = ops.read_dword(class_key, PNP_CAPABILITIES_VALUE).unwrap_or(0);
            add(class_key, PNP_CAPABILITIES_VALUE, cur_pnp | PNP_DISABLE_D3COLD_POWER_DOWN);
        }
    }
    values
}

fn idle_guard_enable(ctx: &IdleGuardContext, ops: &mut dyn IdleGuardOps) -> Result<TweakReport, String> {
    let values = idle_guard_values(ctx, &*ops);
    let mut affected: Vec<String> = values.iter().map(|v| v.description.clone()).collect();
    affected.push("powercfg AC SUB_PCIEXPRESS ASPM=0".into());
    if !ctx.is_mobile_platform && !ctx.root_ports.is_empty() {
        affected.push("Desktop platform: parent PCIe Root Port D3cold guard skipped".into());
    }

    if ctx.dry_run {
        let (active, _) = live_idle_guard_state(&*ops, ctx.adapters, ctx.root_ports);
        let would_change = !active
            || values
                .iter()
                .any(|v| ops.read_dword(&v.key_path, v.value_name) != Some(v.target));
        let msg = if ctx.guards_root_ports() {
            "Dry-run: would set AC PCIe ASPM off (SUB_PCIEXPRESS/ASPM=0), RMDisableRtd3=1, and parent PCIe Root Port D3cold guard (D3ColdSupported/Enabled=0, PnPCapabilities=cur|0x18)."
        } else {
            "Dry-run: would set AC PCIe ASPM off (SUB_PCIEXPRESS/ASPM=0) and RMDisableRtd3=1 on NVIDIA adapters."
        };
        return Ok(ctx.report("enable", true, would_change, affected, msg));
    }
    if !ctx.elevated {
        return Err("Administrator privileges required for Idle Relock Guard.".into());
    }

    // 1. Record the current values and save the backup BEFORE touching the registry.
    //    If the config cannot be written, nothing is changed; the original values
    //    can therefore never be lost.
    let original_cfg = load_user_config_for_write(ctx.config_dir);
    let saved: Vec<SavedValue> = values
        .iter()
        .map(|v| {
            let previous = ops.read_dword(&v.key_path, v.value_name);
            (v.key_path.clone(), v.value_name.to_string(), previous)
        })
        .collect();
    let mut guarded_cfg = original_cfg.clone();
    guarded_cfg.idle_guard_backup = merge_idle_guard_backup(
        &original_cfg.idle_guard_backup,
        &saved,
        ops.query_pcie_aspm_ac(),
    );
    save_user_config_to(ctx.config_dir, &guarded_cfg).map_err(|e| {
        format!("Idle Relock Guard not changed: the backup of the current values could not be saved ({e}).")
    })?;

    // 2. Apply. Any failure rolls back the registry and restores the previous config.
    if let Err(e) = write_guard_values(&values, &saved, ops) {
        let _ = save_user_config_to(ctx.config_dir, &original_cfg);
        return Err(e);
    }

    let msg = if ctx.guards_root_ports() {
        "Idle Relock Guard enabled (PCIe ASPM AC OFF + RMDisableRtd3=1 + parent PCIe Root Port D3cold guard; note: keeps dGPU out of 0 W D3cold on battery too — disable unplugged to save battery, S4 Hibernate = 0 W)."
    } else {
        "Idle Relock Guard enabled (PCIe ASPM OFF + RMDisableRtd3=1)."
    };
    Ok(ctx.report("enable", true, true, affected, msg))
}

/// Adds the current values to the backup. Values that are already backed up keep their older
/// (original) entry, so running enable twice does not overwrite them.
fn merge_idle_guard_backup(
    existing: &IdleGuardBackupConfig,
    saved: &[SavedValue],
    current_ac_aspm: Option<u32>,
) -> IdleGuardBackupConfig {
    let mut entries = if existing.active { existing.entries.clone() } else { Vec::new() };
    for (key_path, value_name, previous) in saved {
        let known = entries.iter().any(|b| {
            b.key_path.eq_ignore_ascii_case(key_path) && b.value_name.eq_ignore_ascii_case(value_name)
        });
        if !known {
            entries.push(RegDwordBackupEntry {
                key_path: key_path.clone(),
                value_name: value_name.clone(),
                previous: *previous,
            });
        }
    }
    // Keep the prior ac_aspm as-is while already active so re-running enable never records the live 0.
    let ac_aspm = if existing.active {
        existing.ac_aspm
    } else {
        current_ac_aspm
    };
    IdleGuardBackupConfig { active: true, entries, ac_aspm }
}

/// Writes all guard values and switches AC ASPM off; on any failure the registry is rolled back.
/// `saved` holds the previous value of each entry in `values`, in the same order.
fn write_guard_values(
    values: &[GuardValue],
    saved: &[SavedValue],
    ops: &mut dyn IdleGuardOps,
) -> Result<(), String> {
    for (done, v) in values.iter().enumerate() {
        if let Err(e) = ops.write_dword(&v.key_path, v.value_name, v.target) {
            rollback_multi_dword_changes(ops, &saved[..done]);
            return Err(e);
        }
    }
    if let Err(e) = ops.set_pcie_aspm_ac(0) {
        rollback_multi_dword_changes(ops, saved);
        return Err(e);
    }
    Ok(())
}

/// What disable restores (Some) or deletes (None), and the values it has to skip.
fn idle_guard_revert_plan(
    ctx: &IdleGuardContext,
    backup: &IdleGuardBackupConfig,
    ops: &dyn IdleGuardOps,
) -> (Vec<SavedValue>, Vec<String>) {
    let mut plan: Vec<SavedValue> = backup
        .entries
        .iter()
        .rev()
        .map(|e| (e.key_path.clone(), e.value_name.clone(), e.previous))
        .collect();

    // Fallback without a backup entry: only RMDisableRtd3, which this tool has always
    // set. Root-port values (D3ColdSupported/D3ColdEnabled/PnPCapabilities) are reverted
    // only from backup entries: without one they may be OEM or user settings.
    for a in ctx.adapters {
        let key = display_class_key(a);
        let known = plan
            .iter()
            .any(|(k, v, _)| k.eq_ignore_ascii_case(&key) && v.eq_ignore_ascii_case("RMDisableRtd3"));
        if !known {
            plan.push((key, "RMDisableRtd3".to_string(), None));
        }
    }

    // A value whose key no longer exists (device re-enumerated, dock or eGPU removed, driver
    // reinstalled under a new subkey) is skipped: restoring it would recreate a stale key, or
    // fail under Enum\ and block the whole revert.
    let (plan, gone): (Vec<SavedValue>, Vec<SavedValue>) =
        plan.into_iter().partition(|(k, _, _)| ops.key_exists(k));
    let skipped = gone
        .iter()
        .map(|(k, v, _)| format!(r"HKLM\{k}\{v} -> skipped (key no longer present)"))
        .collect();
    (plan, skipped)
}

fn idle_guard_disable(ctx: &IdleGuardContext, ops: &mut dyn IdleGuardOps) -> Result<TweakReport, String> {
    let mut cfg = load_user_config_for_write(ctx.config_dir);
    let (plan, skipped) = idle_guard_revert_plan(ctx, &cfg.idle_guard_backup, &*ops);
    let mut affected: Vec<String> = plan
        .iter()
        .map(|(k, v, prev)| match prev {
            Some(p) => format!(r"HKLM\{k}\{v} -> restore {p}"),
            None => format!(r"HKLM\{k}\{v} -> delete"),
        })
        .collect();
    affected.extend(skipped);
    let restore_aspm = cfg.idle_guard_backup.ac_aspm.unwrap_or(1);
    affected.push(format!("powercfg AC SUB_PCIEXPRESS ASPM={restore_aspm}"));

    if ctx.dry_run {
        let (active, _) = live_idle_guard_state(&*ops, ctx.adapters, ctx.root_ports);
        return Ok(ctx.report(
            "disable",
            false,
            active || !plan.is_empty(),
            affected,
            &format!("Dry-run: would restore AC PCIe ASPM (SUB_PCIEXPRESS/ASPM={restore_aspm}), remove RMDisableRtd3, and restore backed-up Root-Port D3cold settings."),
        ));
    }
    if !ctx.elevated {
        return Err("Administrator privileges required to revert Idle Relock Guard.".into());
    }

    let mut undo: Vec<SavedValue> = Vec::new();
    for (key_path, value_name, previous) in &plan {
        let current = ops.read_dword(key_path, value_name);
        let step = match previous {
            Some(v) => ops.write_dword(key_path, value_name, *v),
            None => ops.delete_value(key_path, value_name).map(|_| ()),
        };
        if let Err(e) = step {
            rollback_multi_dword_changes(ops, &undo);
            return Err(e);
        }
        undo.push((key_path.clone(), value_name.clone(), current));
    }
    if let Err(e) = ops.set_pcie_aspm_ac(restore_aspm) {
        rollback_multi_dword_changes(ops, &undo);
        return Err(e);
    }

    // The registry is already reverted here. A failed save only leaves a stale backup,
    // which no longer affects the status (that comes from the registry) and is reused
    // as the original values on the next enable.
    cfg.idle_guard_backup = IdleGuardBackupConfig::default();
    save_user_config_to(ctx.config_dir, &cfg).map_err(|e| {
        format!("Idle Relock Guard was reverted, but the saved backup could not be cleared ({e}).")
    })?;
    Ok(ctx.report(
        "disable",
        false,
        true,
        affected,
        "Idle Relock Guard reverted to Windows power defaults.",
    ))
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
            let note = if restart_explorer {
                " (skipped elevated Explorer restart — restart Explorer or sign out/in to refresh the Start Menu)"
            } else {
                ""
            };
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "sleep-button".into(),
                action: "hide".into(),
                active: Some(true),
                changed: true,
                affected: vec![format!("HKLM\\{SLEEP_FLYOUT_KEY}\\ShowSleepOption=0")],
                message: format!("Start Menu Sleep button HIDDEN (ShowSleepOption=0){note}."),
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
            let note = if restart_explorer {
                " (skipped elevated Explorer restart — restart Explorer or sign out/in to refresh the Start Menu)"
            } else {
                ""
            };
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "sleep-button".into(),
                action: "show".into(),
                active: Some(false),
                changed: true,
                affected: vec![format!("HKLM\\{SLEEP_FLYOUT_KEY}\\ShowSleepOption")],
                message: format!("Start Menu Sleep button RESTORED{note}."),
            })
        }
        other => Err(format!(
            "Unknown sleep-button action '{other}' (expected status|hide|show)."
        )),
    }
}

const HIBERNATE_ENTRY: &str = "ShowHibernateOption";

/// What to write for the entry in the Start menu: a number, or nothing for the default of Windows.
/// The first change remembers the value from before, and `restore` gives it back.
/// `None` means that this tool has never changed it, so there is nothing to restore.
fn hibernate_entry(action: &str, now: Option<u32>, backup: &mut Option<RegDwordBackupEntry>) -> Option<Option<u32>> {
    if action == "restore" {
        return backup.take().map(|b| b.previous);
    }
    backup.get_or_insert_with(|| RegDwordBackupEntry {
        key_path: SLEEP_FLYOUT_KEY.into(),
        value_name: HIBERNATE_ENTRY.into(),
        previous: now,
    });
    Some(Some(u32::from(action == "enable")))
}

/// Shows or hides Hibernate in the power menu of the Start menu. Hibernation itself is only ever
/// switched on, because Windows may use it for other things.
pub fn tweak_hibernate(action: &str, dry_run: bool) -> Result<TweakReport, String> {
    let supported = win32::get_s3_capabilities().s4_supported.unwrap_or(false);
    let now = win32::reg_read_hklm_dword(SLEEP_FLYOUT_KEY, HIBERNATE_ENTRY);
    let shown = supported && now == Some(1);
    let entry = format!("HKLM\\{SLEEP_FLYOUT_KEY}\\{HIBERNATE_ENTRY}");
    // Older versions put a button on the desktop instead.
    let old_button = win32::get_desktop_dir().map(|d| d.join("Fast-Unlock-Sleep.lnk")).filter(|p| p.is_file());
    let report = |action: &str, active: bool, changed: bool, affected: Vec<String>, message: String| TweakReport {
        ok: true,
        dry_run,
        target: "hibernate".into(),
        action: action.into(),
        active: Some(active),
        changed,
        affected,
        message,
    };

    let action = match action {
        "status" => {
            let message = format!(
                "Hibernate is {} in the Start menu (S4 {}).",
                if shown { "SHOWN" } else { "NOT SHOWN" },
                if supported { "on" } else { "off or not supported" }
            );
            return Ok(report("status", shown, false, vec![entry], message));
        }
        "enable" | "on" | "show" => "enable",
        "disable" | "off" | "hide" => "disable",
        "restore" => "restore",
        other => return Err(format!("Unknown hibernate action '{other}' (expected status|enable|disable|restore).")),
    };

    let config_dir = get_config_dir();
    let load = if dry_run { load_user_config_from } else { load_user_config_for_write };
    let mut config = load(&config_dir);
    let target = hibernate_entry(action, now, &mut config.hibernate_backup);

    let mut affected = Vec::new();
    if action == "enable" {
        affected.push("powercfg /hibernate on + /h /type full".to_string());
    }
    if let Some(value) = target {
        affected.push(format!("{entry}={}", value.map_or("(Windows default)".into(), |v| v.to_string())));
    }
    affected.extend(old_button.iter().map(|p| p.to_string_lossy().into_owned()));
    let done = match (action, target) {
        ("enable", _) => "Hibernate is in the Start menu",
        ("disable", _) => "Hibernate is hidden in the Start menu",
        (_, Some(_)) => "Hibernate in the Start menu is as before",
        _ => "Hibernate in the Start menu was never changed",
    };
    let active = if action == "enable" { true } else { supported && target.unwrap_or(now) == Some(1) };
    let changed = target.is_some_and(|value| value != now) || (action == "enable" && !supported) || old_button.is_some();
    if dry_run {
        return Ok(report(action, active, changed, affected, format!("Dry-run, nothing was changed. The result would be: {done}.")));
    }

    if target.is_some() && !win32::is_elevated() {
        return Err("Administrator privileges required to change Hibernate in the Start menu.".into());
    }
    if action == "enable" {
        let powercfg = win32::trusted_windows_exe("powercfg.exe")
            .ok_or_else(|| "System32\\powercfg.exe not found.".to_string())?;
        run_checked(&powercfg, &["/hibernate", "on"])?;
        run_checked(&powercfg, &["/h", "/type", "full"])?;
    }
    if let Some(value) = target {
        let save = || save_user_config_to(&config_dir, &config).map(|_| ());
        // The value from before is saved first and only forgotten once it is back.
        if action != "restore" {
            save()?;
        }
        match value {
            Some(v) => win32::reg_write_hklm_dword(SLEEP_FLYOUT_KEY, HIBERNATE_ENTRY, v)?,
            None => win32::reg_delete_hklm_value(SLEEP_FLYOUT_KEY, HIBERNATE_ENTRY).map(|_| ())?,
        }
        if action == "restore" {
            save()?;
        }
    }
    if let Some(p) = &old_button {
        fs::remove_file(p).map_err(|e| format!("Cannot delete {}: {e}", p.display()))?;
    }
    Ok(report(action, active, changed, affected, format!("{done}. Windows shows it after you sign out and in again.")))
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
        .creation_flags(win32::CREATE_NO_WINDOW)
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
            let mut cfg = load_user_config_for_write(&cfg_dir);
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
            static WAKE_XML_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let seq = WAKE_XML_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let xml_path = env::temp_dir().join(format!(
                "gu-wake-{}-{}-{seq}.xml",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            {
                use std::io::Write;
                let mut f = fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&xml_path)
                    .map_err(|e| format!("Failed creating temp task XML: {e}"))?;
                let mut utf16_bytes = Vec::with_capacity(2 + xml.len() * 2);
                utf16_bytes.extend_from_slice(&[0xFF, 0xFE]);
                for unit in xml.encode_utf16() {
                    utf16_bytes.extend_from_slice(&unit.to_le_bytes());
                }
                if let Err(e) = f.write_all(&utf16_bytes) {
                    drop(f);
                    let _ = fs::remove_file(&xml_path);
                    return Err(format!("Failed writing task XML: {e}"));
                }
            }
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
            let mut cfg = load_user_config_for_write(&cfg_dir);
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
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\n\
         <Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\n\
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

#[cfg(test)]
fn parse_powercfg_ac_index(output: &str) -> Option<u32> {
    for line in output.lines() {
        let low = line.trim().to_ascii_lowercase();
        if let Some(pos) = low.rfind("0x") {
            let hex = low[pos + 2..]
                .chars()
                .take_while(|c| c.is_ascii_hexdigit())
                .collect::<String>();
            if !hex.is_empty() && (low.contains("ac") || low.contains("wechselstrom") || low.contains("交流")) {
                if let Ok(v) = u32::from_str_radix(&hex, 16) {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn query_pcie_aspm_ac() -> Option<u32> {
    // Query active scheme's AC PCIe ASPM index via powrprof.dll (locale-independent, works on CP936/non-EN).
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }
    type PowerGetActiveSchemeFn =
        unsafe extern "system" fn(*const std::ffi::c_void, *mut *mut Guid) -> u32;
    type PowerReadAcValueIndexFn = unsafe extern "system" fn(
        *const std::ffi::c_void,
        *const Guid,
        *const Guid,
        *const Guid,
        *mut u32,
    ) -> u32;
    extern "system" {
        fn LocalFree(hmem: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    }
    const SUB_PCIEXPRESS: Guid = Guid {
        data1: 0x501a_4d13,
        data2: 0x42af,
        data3: 0x4429,
        data4: [0x9f, 0xd1, 0xa8, 0x21, 0x8c, 0x26, 0x8e, 0x20],
    };
    const PCI_ASPM: Guid = Guid {
        data1: 0xee12_f906,
        data2: 0xd277,
        data3: 0x404b,
        data4: [0xb6, 0xda, 0xe5, 0xfa, 0x1a, 0x57, 0x6d, 0xf5],
    };

    let dll = win32::trusted_windows_exe("powrprof.dll")?;
    let lib = unsafe { libloading::Library::new(&dll).ok()? };
    unsafe {
        let get_scheme: libloading::Symbol<PowerGetActiveSchemeFn> =
            lib.get(b"PowerGetActiveScheme\0").ok()?;
        let read_ac: libloading::Symbol<PowerReadAcValueIndexFn> =
            lib.get(b"PowerReadACValueIndex\0").ok()?;
        let mut scheme_ptr: *mut Guid = std::ptr::null_mut();
        if get_scheme(std::ptr::null(), &mut scheme_ptr) != 0 || scheme_ptr.is_null() {
            return None;
        }
        let mut val: u32 = 0;
        let rc = read_ac(
            std::ptr::null(),
            scheme_ptr,
            &SUB_PCIEXPRESS,
            &PCI_ASPM,
            &mut val,
        );
        let _ = LocalFree(scheme_ptr.cast());
        if rc == 0 {
            Some(val)
        } else {
            None
        }
    }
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
        .creation_flags(win32::CREATE_NO_WINDOW)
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

        fn query_pcie_aspm_ac(&self) -> Option<u32> {
            Some(2)
        }

        fn set_pcie_aspm_ac(&mut self, value: u32) -> Result<(), String> {
            if self.fail_aspm {
                return Err("Simulated powercfg failure".to_string());
            }
            self.aspm_calls.push(value);
            Ok(())
        }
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
        let ctx = IdleGuardContext {
            dry_run,
            adapters,
            root_ports,
            is_mobile_platform,
            elevated,
            config_dir,
            power_source,
        };
        run_idle_guard_action(action, &ctx, ops)
    }

    /// Same, with an unknown power source.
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
        let power = win32::SystemPowerSourceInfo::default();
        tweak_idle_guard_with_power(
            action, dry_run, adapters, root_ports, is_mobile_platform, elevated, config_dir, power, ops,
        )
    }

    fn temp_cfg_dir(tag: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("gu-tweak-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn hibernate_entry_goes_back_to_what_it_was_before_the_first_change() {
        for before in [None, Some(0), Some(1)] {
            let mut backup = None;
            assert_eq!(hibernate_entry("restore", before, &mut backup), None, "never changed, so it stays");
            assert_eq!(hibernate_entry("enable", before, &mut backup), Some(Some(1)));
            assert_eq!(hibernate_entry("disable", Some(1), &mut backup), Some(Some(0)));
            assert_eq!(hibernate_entry("restore", Some(0), &mut backup), Some(before));
            assert!(backup.is_none());
        }
    }

    #[test]
    fn hibernate_dry_run_names_every_change_and_makes_none() {
        let now = || win32::reg_read_hklm_dword(SLEEP_FLYOUT_KEY, HIBERNATE_ENTRY);
        let before = now();
        let on = tweak_hibernate("enable", true).unwrap();
        assert!(on.dry_run && on.active == Some(true));
        assert!(on.affected.iter().any(|a| a.ends_with("ShowHibernateOption=1")), "{:?}", on.affected);
        let off = tweak_hibernate("disable", true).unwrap();
        assert_eq!(off.active, Some(false));
        assert!(off.affected.iter().any(|a| a.ends_with("ShowHibernateOption=0")), "{:?}", off.affected);
        assert!(tweak_hibernate("restore", true).is_ok());
        assert!(tweak_hibernate("sometimes", true).is_err());
        assert_eq!(now(), before);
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
        assert_eq!(ops.aspm_calls, vec![0, 0, 2]);

        let _ = fs::remove_dir_all(&cfg_dir);
    }

    #[test]
    fn parse_powercfg_ac_index_handles_en_de_zh() {
        assert_eq!(
            parse_powercfg_ac_index("    Current AC Power Setting Index: 0x00000001\n    Current DC Power Setting Index: 0x00000002"),
            Some(1)
        );
        assert_eq!(
            parse_powercfg_ac_index("    Aktueller Wechselstromindex für Energieeinstellung: 0x00000002"),
            Some(2)
        );
        assert_eq!(
            parse_powercfg_ac_index("    当前交流电源设置索引: 0x00000000"),
            Some(0)
        );
        assert_eq!(parse_powercfg_ac_index("no index here"), None);
    }

    #[test]
    fn pnp_capabilities_preserves_oem_bits_and_xml_has_utf8_header() {
        let mut ops = MockIdleGuardOps::new();
        let rp_cls = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e97d-e325-11ce-bfc1-08002be10318}\0001".to_string();
        ops.regs.insert(MockIdleGuardOps::key(&rp_cls, PNP_CAPABILITIES_VALUE), 0x21);
        let adapters = vec![DisplayAdapterInfo {
            subkey: "0000".into(),
            driver_desc: "Test Mobile GPU".into(),
            matching_device_id: Some(r"pci\ven_10de&dev_28a1".into()),
            pci_device_id: Some(0x28a1),
            arch_family: Some("Ada".into()),
            known_label: None,
            enable_gpu_firmware: None,
            rm_disable_rtd3: None,
        }];
        let root_ports = vec![ParentRootPortTarget {
            gpu_driver_subkey: "0000".into(),
            gpu_instance_id: r"PCI\VEN_10DE&DEV_28A1".into(),
            root_port_instance_id: r"PCI\VEN_8086&DEV_7E4D".into(),
            root_port_desc: "Root Port".into(),
            root_port_enum_params_key: r"SYSTEM\CurrentControlSet\Enum\PCI\RP\Device Parameters".into(),
            root_port_class_key: Some(rp_cls.clone()),
        }];
        let cfg_dir = temp_cfg_dir("oem-bits");
        let _ = tweak_idle_guard_with("enable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert_eq!(ops.read_dword(&rp_cls, PNP_CAPABILITIES_VALUE), Some(0x21 | 0x18));
        let st = tweak_idle_guard_with("status", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert!(st.message.contains("RootPort D3cold guard: 1/1"));
        let _ = tweak_idle_guard_with("disable", false, &adapters, &root_ports, true, true, &cfg_dir, &mut ops).unwrap();
        assert_eq!(ops.read_dword(&rp_cls, PNP_CAPABILITIES_VALUE), Some(0x21));
        let xml = build_wake_task_xml(r"C:\Windows\System32\nvidia-smi.exe", &[vec!["-pl".into(), "350".into()]]);
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-16\"?>"));

        // Re-enabling while already active must never poison ac_aspm=None with live 0.
        let existing = IdleGuardBackupConfig { active: true, entries: Vec::new(), ac_aspm: None };
        let merged = merge_idle_guard_backup(&existing, &[], Some(0));
        assert_eq!(merged.ac_aspm, None);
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
        // The root-port state is named even while the guard is off.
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
        let cfg = crate::model::load_user_config_from(&cfg_dir);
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

        let power = |ac_online| win32::SystemPowerSourceInfo { ac_online, ..Default::default() };
        assert!(guard_drains_battery(true, true, &power(Some(false))));
        assert!(!guard_drains_battery(true, true, &power(Some(true))));
        assert!(!guard_drains_battery(true, true, &power(None)));
        assert!(!guard_drains_battery(false, true, &power(Some(false))));
        assert!(!guard_drains_battery(true, false, &power(Some(false))));
        assert!(on_ac.message.contains("applies on AC & battery"));

        let _ = fs::remove_dir_all(&cfg_dir);
    }
}
