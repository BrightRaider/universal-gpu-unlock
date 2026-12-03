use crate::model::{
    get_config_dir, load_user_config_from, normalize_gpu_uuid, save_user_config_to,
};
use crate::nvml::NvmlSession;
use crate::win32::{self, NVIDIA_DISPLAY_CLASS_KEY, SLEEP_FLYOUT_KEY};
use serde::Serialize;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const WAKE_TASK_NAME: &str = "UniversalGpuUnlock_ReapplyPL";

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

pub fn tweak_idle_guard(action: &str, dry_run: bool) -> Result<TweakReport, String> {
    let adapters = win32::enumerate_nvidia_display_adapters();
    let guard_active = adapters.iter().any(|a| a.rm_disable_rtd3 == Some(1));
    match action {
        "status" => Ok(TweakReport {
            ok: true,
            dry_run,
            target: "idle-guard".into(),
            action: "status".into(),
            active: Some(guard_active),
            changed: false,
            affected: adapters
                .iter()
                .map(|a| format!("{} ({})", a.subkey, a.driver_desc))
                .collect(),
            message: if guard_active {
                "Idle Relock Guard (RMDisableRtd3=1) is ACTIVE.".into()
            } else {
                "Idle Relock Guard is DEFAULT (disabled).".into()
            },
        }),
        "enable" | "on" => {
            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "idle-guard".into(),
                    action: "enable".into(),
                    active: Some(true),
                    changed: !guard_active,
                    affected: adapters
                        .iter()
                        .map(|a| format!("HKLM\\{NVIDIA_DISPLAY_CLASS_KEY}\\{}", a.subkey))
                        .collect(),
                    message: "Dry-run: would set AC PCIe ASPM off (linkstatepr=0) and RMDisableRtd3=1 on NVIDIA adapters.".into(),
                });
            }
            if !win32::is_elevated() {
                return Err("Administrator privileges required for Idle Relock Guard.".into());
            }
            let mut undo: Vec<(String, Option<u32>)> = Vec::new();
            let mut affected = Vec::new();
            for a in &adapters {
                let key_path = format!("{NVIDIA_DISPLAY_CLASS_KEY}\\{}", a.subkey);
                if let Err(e) = win32::reg_write_hklm_dword(&key_path, "RMDisableRtd3", 1) {
                    rollback_dword_changes(&undo, "RMDisableRtd3");
                    return Err(e);
                }
                undo.push((key_path.clone(), a.rm_disable_rtd3));
                affected.push(format!("{key_path} ({})", a.driver_desc));
            }
            if let Err(e) = set_pcie_aspm_ac(0) {
                rollback_dword_changes(&undo, "RMDisableRtd3");
                return Err(e);
            }
            affected.push("powercfg AC sub_pcipexpress linkstatepr=0".into());
            Ok(TweakReport {
                ok: true,
                dry_run: false,
                target: "idle-guard".into(),
                action: "enable".into(),
                active: Some(true),
                changed: true,
                affected,
                message: "Idle Relock Guard enabled (PCIe ASPM OFF + RMDisableRtd3=1).".into(),
            })
        }
        "disable" | "off" => {
            if dry_run {
                return Ok(TweakReport {
                    ok: true,
                    dry_run: true,
                    target: "idle-guard".into(),
                    action: "disable".into(),
                    active: Some(false),
                    changed: guard_active,
                    affected: adapters
                        .iter()
                        .map(|a| format!("HKLM\\{NVIDIA_DISPLAY_CLASS_KEY}\\{}", a.subkey))
                        .collect(),
                    message: "Dry-run: would restore AC PCIe ASPM (linkstatepr=1) and remove RMDisableRtd3.".into(),
                });
            }
            if !win32::is_elevated() {
                return Err("Administrator privileges required to revert Idle Relock Guard.".into());
            }
            let mut undo: Vec<(String, Option<u32>)> = Vec::new();
            let mut affected = Vec::new();
            for a in &adapters {
                let key_path = format!("{NVIDIA_DISPLAY_CLASS_KEY}\\{}", a.subkey);
                if let Err(e) = win32::reg_delete_hklm_value(&key_path, "RMDisableRtd3") {
                    rollback_dword_changes(&undo, "RMDisableRtd3");
                    return Err(e);
                }
                undo.push((key_path.clone(), a.rm_disable_rtd3));
                affected.push(format!("{key_path} ({})", a.driver_desc));
            }
            if let Err(e) = set_pcie_aspm_ac(1) {
                rollback_dword_changes(&undo, "RMDisableRtd3");
                return Err(e);
            }
            affected.push("powercfg AC sub_pcipexpress linkstatepr=1".into());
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

fn set_pcie_aspm_ac(value: u32) -> Result<(), String> {
    let powercfg = win32::trusted_windows_exe("powercfg.exe")
        .ok_or_else(|| "System32\\powercfg.exe not found.".to_string())?;
    let val_str = value.to_string();
    run_checked(
        &powercfg,
        &["/setacvalueindex", "scheme_current", "sub_pcipexpress", "linkstatepr", &val_str],
    )?;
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
