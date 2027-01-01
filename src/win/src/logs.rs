use crate::model::{
    decode_plm_mask, get_config_dir, load_user_config_for_write, load_user_config_from,
    save_user_config_to,
};
use crate::internal_boot;
use crate::win32::{self, S3Capabilities};
use serde::Serialize;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const LOG_SUBDIRS: [&str; 4] = [
    "GPU-UNLOCK",
    "AD102-UNLOCK",
    "GA102-UNLOCK",
    "RTX3090-UNLOCK",
];

#[derive(Debug, Clone, Default, Serialize)]
pub struct RunLogCandidate {
    // Share the exact text that was parsed. It never belongs in status JSON.
    #[serde(skip)]
    pub snapshot: Option<std::sync::Arc<str>>,
    #[serde(default)]
    pub unreadable: bool,
    pub path: String,
    pub name: String,
    pub folder: String,
    pub volume_label: String,
    pub filesystem: String,
    pub is_hidden: bool,
    pub mtime_unix: f64,
    pub from_current_boot: bool,
    pub attempt_flag_present: bool,
    pub s3_tier1: bool,
    pub s3_tier2: bool,
    pub uncertain_csm: bool,
    /// The unlock menu froze before it could be seen, and this was its last step (#117).
    pub frozen_after: Option<&'static str>,
    pub partial: Option<(u32,u32)>,
    pub unlock_ok: bool,
    pub stock_mode: bool,
    /// The boot-loop safeguard skipped the unlock because the start before was interrupted.
    pub safeguard_skipped: bool,
    #[serde(default)]
    pub disable_flag_present: bool,
    #[serde(default)]
    pub dxe_pending_count: u8,
    #[serde(default)]
    pub dxe_bypassed: bool,
    #[serde(default)]
    pub dxe_auto_disabled: bool,
    /// Written by the automatic unlock, not by the boot menu.
    #[serde(default)]
    pub dxe_run: bool,
    /// Standalone `[I]` install or `[R]` removal menu log (not an unlock attempt).
    #[serde(default)]
    pub menu_action_only: bool,
    /// Stopped before any change because UEFI exposed zero active display/GOP handles (#63).
    #[serde(default)]
    pub gops_not_found: bool,
    /// The start stopped because a file for the card is damaged on the drive (#147).
    pub files_damaged: bool,
    /// Fast Boot / Ultra Fast Boot DXE timing race (`Alive() graph=0`, #78).
    #[serde(default)]
    pub fast_boot_race: bool,
    /// Boot ran on a headless dGPU while the active console stayed on a secondary/iGPU GOP (Hybrid/Optimus, #111).
    #[serde(default)]
    pub hybrid_igpu: bool,
    pub shadow_facs: Option<u64>,
    pub real_facs: Option<u64>,
    pub plm_hex: Option<String>,
    pub plm_summary: Option<String>,
    pub relock_detected: bool,
    /// Of the unlock that has written it, for example v2.6.0.
    pub version: Option<String>,
    /// The setup without a stick has stopped because CSM is on in the BIOS.
    pub csm_stopped: bool,
    /// Device numbers of the cards in this log, for example 0x2684.
    pub cards: Vec<u16>,
    /// On a drive in this PC, so not on a stick that may have been used in another one.
    pub internal: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct S3UiLine {
    pub label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct S3UiTexts {
    pub en: S3UiLine,
    pub de: S3UiLine,
    pub zh: S3UiLine,
}

#[derive(Debug, Clone, Serialize)]
pub struct S3ArmedReport {
    pub code: String,
    pub label: String,
    pub detail: String,
    pub s3_supported: Option<bool>,
    pub s0ix_active: bool,
    pub firmware_ctrl: Option<u32>,
    pub shadow_facs: Option<u64>,
    pub log_name: Option<String>,
    /// Pre-translated UI strings (EN/DE/ZH) so the Dashboard shares one source of truth with Rust.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui: Option<S3UiTexts>,
}

fn s3_ui_texts(code: &str, log_name: Option<&str>) -> S3UiTexts {
    let mk = |l: &str, d: &str| S3UiLine { label: l.to_string(), detail: d.to_string() };
    match code {
        "SAFEGUARD" => S3UiTexts {
            en: mk("NOT UNLOCKED at this start", "The last start was interrupted. Restart the PC"),
            de: mk("Bei diesem Start NICHT ENTSPERRT", "Der letzte Start wurde unterbrochen. Starte den PC neu"),
            zh: mk("本次启动未解锁", "上次启动被中断，请重启电脑"),
        },
        "ARMED" => match log_name {
            Some(name) => S3UiTexts {
                en: mk("Stays unlocked: Yes", &format!("Confirmed by the log {name}")),
                de: mk("Bleibt entsperrt: Ja", &format!("Bestätigt durch das Log {name}")),
                zh: mk("保持解锁: 是", &format!("已由日志 {name} 确认")),
            },
            None => S3UiTexts {
                en: mk("Stays unlocked: Yes", "Confirmed by Windows"),
                de: mk("Bleibt entsperrt: Ja", "Bestätigt durch Windows"),
                zh: mk("保持解锁: 是", "已由 Windows 确认"),
            },
        },
        "S0IX_WARN" => S3UiTexts {
            en: mk("Stays unlocked: Not always", "Modern Standby (S0ix) instead of classic sleep (S3). Restart if slow after sleep"),
            de: mk("Bleibt entsperrt: Nicht immer", "Modern Standby (S0ix) statt klassischem Standby (S3). Danach evtl. neu starten"),
            zh: mk("保持解锁: 不一定", "现代待机 (S0ix)，非传统睡眠 (S3)。睡眠后变慢请重启"),
        },
        "S3_BLOCKED" => S3UiTexts {
            en: mk(
                "Stays unlocked: Blocked",
                "Windows blocked classic sleep (S3) for now; restart the PC. If a restart does not help, S3 is turned off in the BIOS.",
            ),
            de: mk(
                "Bleibt entsperrt: Blockiert",
                "Windows blockiert den klassischen Standby (S3); PC neu starten. Hilft ein Neustart nicht, ist der Energiesparmodus (S3) im BIOS ausgeschaltet.",
            ),
            zh: mk(
                "保持解锁: 暂时受阻",
                "Windows 暂时阻止了传统睡眠 (S3)，请重启电脑。如果重启无效，说明 BIOS 中已关闭传统睡眠模式（S3）。",
            ),
        },
        "NOT_ARMED" => S3UiTexts {
            en: mk("Stays unlocked: No", "Press P or I in the boot menu to change this"),
            de: mk("Bleibt entsperrt: Nein", "Ändern: im Boot-Menü P oder I drücken"),
            zh: mk("保持解锁: 否", "在启动菜单中按 P 或 I 可更改"),
        },
        _ => match log_name {
            Some(_) => S3UiTexts {
                en: mk("Stays unlocked: Unknown", "Not active on this start"),
                de: mk("Bleibt entsperrt: Unbekannt", "Bei diesem Start nicht aktiv"),
                zh: mk("保持解锁: 未知", "本次启动未启用"),
            },
            None => S3UiTexts {
                en: mk("Stays unlocked: Unknown", "No log from this start was found"),
                de: mk("Bleibt entsperrt: Unbekannt", "Kein Log von diesem Start gefunden"),
                zh: mk("保持解锁: 未知", "未找到本次启动的日志"),
            },
        },
    }
}

impl S3ArmedReport {
    fn with_ui(mut self) -> Self {
        self.ui = Some(s3_ui_texts(&self.code, self.log_name.as_deref()));
        self
    }
}

/// Maximum pre-boot slack between closing `RUN*.TXT` in UEFI and Windows logging
/// Kernel-Boot event 27 (covers BitLocker/slow handoff and 2-second FAT32 granularity
/// without treating a prior boot's log from 8 minutes earlier as current).
const LOG_BOOT_SLACK_SECS: f64 = 120.0;

#[derive(Debug, Clone, Serialize)]
pub struct LogScanReport {
    pub total_found: usize,
    pub latest: Option<RunLogCandidate>,
    pub logs: Vec<RunLogCandidate>,
    pub s3_status: S3ArmedReport,
    pub boot_result: BootResult,
    /// True when the latest Kernel-Boot event 27 was Fast Startup (`BootType = 1`).
    #[serde(default)]
    pub fast_startup_resume: bool,
}

/// The answer to "is my card unlocked?" from the newest boot log, in one plain sentence.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BootResult {
    pub code: &'static str,
    pub text: &'static str,
    /// Number with an explanation on the project page, empty if nothing is wrong.
    pub number: &'static str,
}

impl BootResult {
    fn new(code: &'static str, key: &str) -> Self {
        BootResult { code, text: result_text(key, win32::get_os_ui_language()), number: error_number(key) }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct LangSyncReport {
    pub lang: String,
    pub dry_run: bool,
    pub updated_paths: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogExportReport {
    pub ok: bool,
    pub dry_run: bool,
    pub destination: String,
    pub source_tag: Option<String>,
    pub attempt_flag_present: bool,
    pub exported_files: Vec<String>,
    pub message: String,
}

pub fn log_matches_current_boot(
    mtime_unix: f64,
    boot_ts: Option<f64>,
    kernel_boot: Option<win32::KernelBootEvent>,
) -> bool {
    win32::last_start(boot_ts, kernel_boot)
        .map(|a| mtime_unix >= a - LOG_BOOT_SLACK_SECS)
        .unwrap_or(true)
}

pub fn scan_run_logs(s3_caps: &S3Capabilities) -> LogScanReport {
    let boot_ts = win32::windows_boot_timestamp_unix();
    let kernel_boot = win32::latest_kernel_boot_event();
    let logs = collect_run_log_candidates_for_boot(boot_ts, kernel_boot);
    let latest = logs.first().cloned();
    let active_log = logs.iter().find(|l| !l.menu_action_only);
    let s3_status = evaluate_s3_status(s3_caps, active_log);
    let mut boot_result = classify_boot_result(
        active_log,
        &s3_status.code,
        win32::get_last_wake_unix(),
        win32::bios_fast_boot_suspected(boot_ts),
    );
    let missed = internal_boot::menu_missed_unless_dxe_unlocked(
        internal_boot::menu_missed(win32::last_start(boot_ts, kernel_boot)),
        &logs,
    );
    if menu_is_missing(&boot_result, missed) {
        boot_result = BootResult::new("MENU_NOT_STARTED", "menu_not_started");
    }
    LogScanReport {
        total_found: logs.len(),
        latest,
        logs,
        s3_status,
        boot_result,
        fast_startup_resume: kernel_boot.is_some_and(|ev| ev.boot_type == 1),
    }
}

/// A setup is waiting, and nothing has unlocked the card. For an update the older driver skips this start
/// on purpose, so "the last start was interrupted" would be wrong then.
fn menu_is_missing(result: &BootResult, missed: u32) -> bool {
    missed > 0 && matches!(result.code, "UNKNOWN" | "FAST_BOOT" | "SKIPPED_ONCE")
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DxeSafetyFlags {
    pub disable_flag_present: bool,
    pub max_pending_count: u8,
    pub flagged_roots: Vec<String>,
}

fn read_dxe_pending_count(folder: &Path) -> u8 {
    let Ok(bytes) = fs::read(folder.join("DXE_PEND.CNT")) else {
        return 0;
    };
    match bytes.first().copied() {
        Some(b @ b'1'..=b'9') => b - b'0',
        _ => 0,
    }
}

pub fn inspect_dxe_safety_flags() -> DxeSafetyFlags {
    let mut out = DxeSafetyFlags::default();
    for vol in win32::enumerate_log_roots() {
        for sub in LOG_SUBDIRS {
            let folder = Path::new(&vol.root_path).join(sub);
            if !folder.is_dir() {
                continue;
            }
            let dis = folder.join("DISABLE.FLG").exists();
            let pending = read_dxe_pending_count(&folder);
            if dis || pending > 0 {
                out.disable_flag_present |= dis;
                out.max_pending_count = out.max_pending_count.max(pending);
                out.flagged_roots.push(folder.to_string_lossy().into_owned());
            }
        }
    }
    out
}

/// In ATTEMPT.FLG. Every driver since v2.0.0 skips one start if that file is there, and deletes it.
/// The boot menu knows this text (src/boot_io.c), so that it does not take it for an interrupted start.
const PAUSE_ONCE: &str = "GPU_UNLOCK_PAUSE_ONCE";

/// The automatic unlock can be paused with DISABLE.FLG. The driver only reads that file on the drive it starts from.
pub struct AutoUnlock {
    /// Where a pause counts: next to the driver on an internal drive, otherwise on the stick. Empty if there is no driver.
    pub folders: Vec<PathBuf>,
    pub paused: bool,
    /// Every unlock folder, so that no forgotten pause stays on a stick.
    all: Vec<PathBuf>,
}

pub fn auto_unlock() -> AutoUnlock {
    let mut found = Vec::new();
    for vol in win32::enumerate_log_roots() {
        let root = Path::new(&vol.root_path);
        if let Some(folder) = LOG_SUBDIRS[..2].iter().map(|sub| root.join(sub)).find(|f| f.is_dir()) {
            found.push((folder, vol.bus_type == Some(win32::BUS_TYPE_USB)));
        }
    }
    auto_unlock_in(found)
}

/// `found`: the unlock folders and whether each is on a USB drive.
fn auto_unlock_in(found: Vec<(PathBuf, bool)>) -> AutoUnlock {
    let has_driver = |folder: &Path| {
        let drivers = folder.parent().map(|root| root.join("EFI").join("Drivers"));
        drivers.and_then(|d| fs::read_dir(d).ok()).is_some_and(|files| {
            files.flatten().any(|f| {
                let name = f.file_name().to_string_lossy().to_ascii_lowercase();
                name.starts_with("adaunlockdx") && name.ends_with(".efi")
            })
        })
    };
    let with_driver: Vec<_> = found.iter().filter(|(folder, _)| has_driver(folder)).collect();
    let internal = with_driver.iter().any(|(_, usb)| !usb);
    let folders: Vec<PathBuf> = with_driver.iter().filter(|(_, usb)| !(internal && *usb)).map(|(f, _)| f.clone()).collect();
    AutoUnlock {
        paused: folders.iter().any(|f| f.join("DISABLE.FLG").exists()),
        folders,
        all: found.into_iter().map(|(folder, _)| folder).collect(),
    }
}

impl AutoUnlock {
    pub fn pause(&self, dry_run: bool) -> Result<bool, String> {
        if self.folders.is_empty() {
            return Err("The automatic unlock is not installed on this PC.".into());
        }
        if !dry_run {
            for flag in self.folders.iter().map(|f| f.join("DISABLE.FLG")) {
                fs::write(&flag, "GPU_UNLOCK_DISABLED\r\n").map_err(|e| format!("Cannot write {}: {e}", flag.display()))?;
            }
        }
        Ok(!self.paused)
    }

    /// Only for the next start. Then the driver does not touch the screen before a setup that needs it (#117).
    pub fn pause_once(&self) -> Result<(), String> {
        use std::io::Write;
        if self.folders.is_empty() {
            return Err("The automatic unlock is not installed on this PC.".into());
        }
        // A driver that is paused anyway would leave the file there for a later start.
        for flag in self.folders.iter().filter(|f| !f.join("DISABLE.FLG").exists()).map(|f| f.join("ATTEMPT.FLG")) {
            let write = || -> std::io::Result<()> {
                let mut file = fs::File::create(&flag)?;
                write!(file, "{PAUSE_ONCE}\r\n")?;
                file.sync_all()
            };
            write().map_err(|e| format!("Cannot write {}: {e}", flag.display()))?;
        }
        Ok(())
    }

    /// The setup is not wanted any more. The file of an interrupted start stays.
    pub fn end_pause_once(&self) {
        for flag in self.all.iter().map(|f| f.join("ATTEMPT.FLG")) {
            if fs::read_to_string(&flag).is_ok_and(|text| text.starts_with(PAUSE_ONCE)) {
                let _ = fs::remove_file(&flag);
            }
        }
    }

    /// Also resets the counter for interrupted starts. Returns false if there was nothing to do.
    pub fn resume(&self, dry_run: bool) -> Result<bool, String> {
        let files = self.all.iter().flat_map(|f| [f.join("DISABLE.FLG"), f.join("DXE_PEND.CNT")]).filter(|f| f.exists());
        let mut found = false;
        for file in files {
            found = true;
            if !dry_run {
                fs::remove_file(&file).map_err(|e| format!("Cannot delete {}: {e}", file.display()))?;
            }
        }
        Ok(found)
    }
}

pub fn classify_boot_result(
    log: Option<&RunLogCandidate>,
    s3_code: &str,
    last_wake_unix: Option<f64>,
    fast_boot_suspected: bool,
) -> BootResult {
    let (code, key) = match log.filter(|l| l.from_current_boot && !l.menu_action_only) {
        // A log proves that the driver or the stick ran, so Fast Boot only matters without one.
        None if fast_boot_suspected => ("FAST_BOOT", "fast_boot"),
        None => ("UNKNOWN", "no_log"),
        Some(l) if l.unreadable => ("UNKNOWN", "unreadable"),
        Some(l) if l.dxe_auto_disabled => ("AUTO_DISABLED", "auto_disabled"),
        Some(l) if !l.unlock_ok && (l.dxe_bypassed || l.disable_flag_present) => {
            ("DXE_BYPASSED", "dxe_bypassed")
        }
        Some(l) if l.safeguard_skipped => ("SKIPPED_ONCE", "skipped"),
        Some(l) if l.partial.is_some() => ("PARTIAL", "partial"),
        Some(l) if l.unlock_ok => {
            // Firmware and Windows clocks can differ a little, and waking takes time after the log.
            let slept = last_wake_unix.is_some_and(|wake| wake > l.mtime_unix + 180.0);
            if slept && s3_code != "ARMED" {
                ("UNLOCKED_BEFORE_SLEEP", "slept")
            } else {
                ("UNLOCKED", "unlocked")
            }
        }
        Some(l) if l.uncertain_csm => ("CSM_STOPPED", "probe_unclear"),
        Some(l) if l.csm_stopped => ("CSM_STOPPED", "csm"),
        Some(l) if l.fast_boot_race => ("FAST_BOOT_RACE", "fast_boot_race"),
        Some(l) if l.stock_mode => ("NOT_UNLOCKED", "stock"),
        Some(_) => ("FAILED", "unfinished"),
    };
    BootResult::new(code, key)
}

/// The project page explains every number: brightraider.github.io/universal-gpu-unlock#E05.
/// E01 to E07 and E16 are shown by the boot menu (src/uefi_lang.h), E14, E15 and E18 to E22 by the
/// setup and the update.
/// A number never gets a new meaning, because people search for it.
pub fn error_number(key: &str) -> &'static str {
    match key {
        "skipped" => "E05",
        "auto_disabled" => "E08",
        "dxe_bypassed" => "E09",
        "fast_boot" | "stock_fast_boot" | "fast_boot_race" => "E10",
        "csm" | "probe_unclear" => "E01",
        "unfinished" => "E02",
        "stock" | "stock_speed" => "E11",
        "no_log" | "unreadable" => "E12",
        "slept" => "E13",
        "menu_not_started" => "E17",
        _ => "",
    }
}

/// The sentence after `RESULT:`. It starts with the same English words in every language,
/// so that a result pasted into an issue can be understood by everyone.
pub fn result_text(key: &str, lang: &str) -> &'static str {
    match (key, lang) {
        ("partial", "de") => "PARTIAL. Nur ein Teil der GPUs war erfolgreich. Prüfe jede Karte einzeln.",
        ("partial", "zh") => "PARTIAL. 仅部分显卡成功。请逐个检查。",
        ("partial", _) => "PARTIAL. Only some GPUs succeeded. Check each card separately.",
        ("unreadable", "de") => "Das Startprotokoll ist vorhanden, konnte aber nicht gelesen werden.",
        ("unreadable", "zh") => "已找到启动日志，但无法读取。",
        ("unreadable", _) => "The boot log was found but could not be read.",
        ("no_log", "de") => "NOT SURE. Es gibt kein Log von diesem Start. Nutzt du den USB-Stick, lass ihn stecken und prüfe noch einmal.",
        ("no_log", "zh") => "NOT SURE. 没有这次启动的日志。如果你使用 U 盘，请保持插入并重新检查。",
        ("no_log", _) => "NOT SURE. There is no log from this start. If you use the USB stick, leave it plugged in and check again.",
        ("fast_boot_race", "de") => "NOT UNLOCKED. Die GPU war beim Start noch nicht fertig (Fast Boot / Ultra Fast Boot, z. B. bei ASRock B760M). Schalte Fast Boot und Ultra Fast Boot im BIOS aus und starte neu.",
        ("fast_boot_race", "zh") => "NOT UNLOCKED. 启动时显卡尚未初始化完成（Fast Boot / Ultra Fast Boot，例如 ASRock B760M）。请在 BIOS 中关闭 Fast Boot 和 Ultra Fast Boot，然后重启。",
        ("fast_boot_race", _) => "NOT UNLOCKED. The GPU was not ready yet at startup (Fast Boot / Ultra Fast Boot race, e.g. on ASRock B760M). Turn Fast Boot and Ultra Fast Boot off in the BIOS and restart.",
        ("fast_boot", "de") => "NOT SURE. Es gibt kein Log von diesem Start. Nutzt du den automatischen Unlock, hat ihn vermutlich Fast Boot im BIOS übersprungen: Schalte Fast Boot im BIOS aus und starte den PC neu.",
        ("fast_boot", "zh") => "NOT SURE. 没有这次启动的日志。如果你使用自动解锁，可能是 BIOS 中的 Fast Boot 跳过了它：请在 BIOS 中关闭 Fast Boot，然后重启电脑。",
        ("fast_boot", _) => "NOT SURE. There is no log from this start. If you use auto-unlock, Fast Boot in the BIOS probably skipped it: turn Fast Boot off in the BIOS and restart the PC.",
        ("skipped", "de") => "NOT UNLOCKED. Der letzte Start wurde unterbrochen, deshalb wurde die Entsperrung zur Sicherheit einmal übersprungen. Starte den PC neu.",
        ("skipped", "zh") => "NOT UNLOCKED. 上次启动被中断，为了安全，这次跳过了解锁。请重启电脑。",
        ("skipped", _) => "NOT UNLOCKED. The last start was interrupted, so the unlock was skipped once to be safe. Restart the PC.",
        ("auto_disabled", "de") => "NOT UNLOCKED. Der automatische Start wurde nach 3 abgebrochenen Starts zur Sicherheit deaktiviert. Öffne Universal-GPU-Unlock.exe, speichere dort zuerst das Log und klicke dann auf den grünen Knopf, um ihn wieder einzuschalten.",
        ("auto_disabled", "zh") => "NOT UNLOCKED. 连续 3 次未完成启动后，自动解锁已自动停用。请打开 Universal-GPU-Unlock.exe，先保存日志，再点击绿色按钮重新启用。",
        ("auto_disabled", _) => "NOT UNLOCKED. Auto-unlock disabled itself after 3 incomplete starts to keep your PC safe. Open Universal-GPU-Unlock.exe, save the log there first, then click the green button to turn it back on.",
        ("dxe_bypassed", "de") => "NOT UNLOCKED. Die automatische Entsperrung macht Pause. Öffne Universal-GPU-Unlock.exe und klicke auf den grünen Knopf, um sie wieder einzuschalten. Hast du beim Start Esc gedrückt, starte den PC einfach neu.",
        ("dxe_bypassed", "zh") => "NOT UNLOCKED. 自动解锁已暂停。请打开 Universal-GPU-Unlock.exe 并点击绿色按钮重新开启。如果启动时按了 Esc，重启电脑即可。",
        ("dxe_bypassed", _) => "NOT UNLOCKED. The automatic unlock is paused. Open Universal-GPU-Unlock.exe and click the green button to switch it on again. If you pressed Esc at the start, just restart the PC.",
        ("slept", "de") => "NOT SURE. Deine Karte wurde bei diesem Start entsperrt, aber der PC war seitdem im Standby. Starte den PC zur Sicherheit neu.",
        ("slept", "zh") => "NOT SURE. 这次启动时显卡已解锁，但之后电脑进入过睡眠。为保险起见，请重启电脑。",
        ("slept", _) => "NOT SURE. Your card was unlocked at this start, but the PC was in sleep mode since then. Restart the PC to be safe.",
        ("unlocked", "de") => "UNLOCKED. Deine Karte wurde bei diesem Start entsperrt.",
        ("unlocked", "zh") => "UNLOCKED. 这次启动时显卡已解锁。",
        ("unlocked", _) => "UNLOCKED. Your card was unlocked at this start.",
        ("stock", "de") => "NOT UNLOCKED. Dieser Start war ohne Entsperrung. Öffne Universal-GPU-Unlock.exe und klicke auf den grünen Knopf, oder starte vom USB-Stick und drücke U.",
        ("stock", "zh") => "NOT UNLOCKED. 这次启动没有解锁。请打开 Universal-GPU-Unlock.exe 并点击绿色按钮，或从 U 盘启动并按 U。",
        ("stock", _) => "NOT UNLOCKED. This start was without the unlock. Open Universal-GPU-Unlock.exe and click the green button, or start from the USB stick and press U.",
        ("stock_speed", "de") => "NOT UNLOCKED. Der Geschwindigkeitstest zeigt das normale Werkstempo. Öffne Universal-GPU-Unlock.exe und klicke auf den grünen Knopf, oder starte vom USB-Stick und drücke U.",
        ("stock_speed", "zh") => "NOT UNLOCKED. 速度测试显示为原厂速度。请打开 Universal-GPU-Unlock.exe 并点击绿色按钮，或从 U 盘启动并按 U。",
        ("stock_speed", _) => "NOT UNLOCKED. The speed test shows normal factory speed. Open Universal-GPU-Unlock.exe and click the green button, or start from the USB stick and press U.",
        ("stock_fast_boot", "de") => "NOT UNLOCKED. Der Geschwindigkeitstest zeigt das normale Werkstempo. Nutzt du den automatischen Unlock, hat ihn vermutlich Fast Boot im BIOS übersprungen: Schalte Fast Boot im BIOS aus und starte den PC neu.",
        ("stock_fast_boot", "zh") => "NOT UNLOCKED. 速度测试显示为原厂速度。如果你使用自动解锁，可能是 BIOS 中的 Fast Boot 跳过了它：请在 BIOS 中关闭 Fast Boot，然后重启电脑。",
        ("stock_fast_boot", _) => "NOT UNLOCKED. The speed test shows normal factory speed. If you use auto-unlock, Fast Boot in the BIOS probably skipped it: turn Fast Boot off in the BIOS and restart the PC.",
        ("menu_not_started", "de") => "NOT UNLOCKED. Das Unlock-Menü hat sich beim Neustart nicht geöffnet. Starte neu, drücke dabei mehrmals F8, F11 oder F12 und wähle „GPU Unlock Setup“.",
        ("menu_not_started", "zh") => "NOT UNLOCKED. 重启时没有打开解锁菜单。请重新启动，反复按 F8、F11 或 F12，然后选择“GPU Unlock Setup”。",
        ("menu_not_started", _) => "NOT UNLOCKED. The unlock menu did not open at the restart. Restart, tap F8, F11 or F12 and choose \"GPU Unlock Setup\".",
        ("probe_unclear", "de") => "NOT UNLOCKED. Das automatische Setup stoppte beim Grafiktest. Das Log bestätigt keinen aktiven CSM-Modus.",
        ("probe_unclear", "zh") => "NOT UNLOCKED. 自动安装在显卡检查时停止，日志无法确认已启用 CSM。",
        ("probe_unclear", _) => "NOT UNLOCKED. Automatic setup stopped at the video check. The log does not confirm legacy CSM.",
        ("csm", "de") => "NOT UNLOCKED. Im BIOS ist CSM an, deshalb wurde nichts entsperrt. Öffne Universal-GPU-Unlock.exe, dort steht, was du umstellen musst.",
        ("csm", "zh") => "NOT UNLOCKED. BIOS 中的 CSM 已开启，因此没有解锁。请打开 Universal-GPU-Unlock.exe，它会告诉你需要更改什么。",
        ("csm", _) => "NOT UNLOCKED. CSM is on in the BIOS, so nothing was unlocked. Open Universal-GPU-Unlock.exe, it shows what to change.",
        ("speed_test", "de") => "UNLOCKED. Der Geschwindigkeitstest bestätigt es.",
        ("speed_test", "zh") => "UNLOCKED. 速度测试已确认。",
        ("speed_test", _) => "UNLOCKED. The speed test confirms it.",
        (_, "de") => "NOT UNLOCKED. Die Entsperrung wurde bei diesem Start nicht fertig. Wenn ein Neustart nicht hilft, halte beim Klick auf Herunterfahren die Umschalttaste (Shift) gedrückt und schalte den PC frisch ein. Hilft auch das nicht, öffne Universal-GPU-Unlock.exe und speichere dort das Log für eine Hilfeanfrage.",
        (_, "zh") => "NOT UNLOCKED. 这次启动时解锁没有完成。如果重启无效，请按住 Shift 键点击“关机”，再重新开机。如果仍然不行，请打开 Universal-GPU-Unlock.exe 保存日志，以便求助。",
        _ => "NOT UNLOCKED. The unlock did not finish at this start. If a restart does not help, hold Shift while clicking Shut down and power the PC back on. If that still fails, open Universal-GPU-Unlock.exe and save the log there for a help request.",
    }
}

pub fn collect_run_log_candidates(boot_ts: Option<f64>) -> Vec<RunLogCandidate> {
    collect_run_log_candidates_for_boot(boot_ts, win32::latest_kernel_boot_event())
}

pub fn collect_run_log_candidates_for_boot(
    boot_ts: Option<f64>,
    kernel_boot: Option<win32::KernelBootEvent>,
) -> Vec<RunLogCandidate> {
    let mut candidates = Vec::new();
    for vol in win32::enumerate_log_roots() {
        let place = RunLogCandidate {
            volume_label: vol.volume_label.clone(),
            filesystem: vol.filesystem.clone(),
            is_hidden: vol.is_hidden,
            internal: vol.drive_type == win32::DRIVE_FIXED_TYPE && vol.bus_type.is_some_and(|bus| bus != win32::BUS_TYPE_USB),
            ..RunLogCandidate::default()
        };
        candidates.extend(logs_on(Path::new(&vol.root_path), &place, boot_ts, kernel_boot));
    }
    newest_first(&mut candidates);
    candidates
}

fn newest_first(logs: &mut [RunLogCandidate]) {
    logs.sort_by(|a, b| {
        b.mtime_unix
            .partial_cmp(&a.mtime_unix)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.name.cmp(&a.name))
    });
}

/// Every log on one drive. `place` has what is the same for all of them.
fn logs_on(
    root: &Path,
    place: &RunLogCandidate,
    boot_ts: Option<f64>,
    kernel_boot: Option<win32::KernelBootEvent>,
) -> Vec<RunLogCandidate> {
    let mut found = Vec::new();
    for sub in LOG_SUBDIRS {
        let folder = root.join(sub);
        let Ok(read_dir) = fs::read_dir(&folder) else {
            continue;
        };
        let attempt_flag_present = folder.join("ATTEMPT.FLG").exists();
        let disable_flag_present = folder.join("DISABLE.FLG").exists();
        let dxe_pending_count = read_dxe_pending_count(&folder);
        for entry in read_dir.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let upper = name.to_ascii_uppercase();
            if !upper.starts_with("RUN") || !upper.ends_with(".TXT") {
                continue;
            }
            let full_path = entry.path();
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if !meta.is_file() {
                continue;
            }
            let mtime_unix = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            let snapshot: Option<std::sync::Arc<str>> = fs::read(&full_path).ok()
                .map(|bytes| std::sync::Arc::from(String::from_utf8_lossy(&bytes).as_ref()));
            let parsed = snapshot.as_deref().map(parse_run_log_text).unwrap_or_default();
            found.push(RunLogCandidate {
                unreadable: snapshot.is_none(),
                snapshot,
                path: full_path.to_string_lossy().into_owned(),
                name,
                folder: folder.to_string_lossy().into_owned(),
                mtime_unix,
                from_current_boot: log_matches_current_boot(mtime_unix, boot_ts, kernel_boot),
                attempt_flag_present,
                s3_tier1: parsed.s3_tier1,
                s3_tier2: parsed.s3_tier2,
                uncertain_csm: parsed.uncertain_csm,
                frozen_after: parsed.frozen_after,
                partial: parsed.partial,
                unlock_ok: parsed.unlock_ok,
                stock_mode: parsed.stock_mode,
                safeguard_skipped: parsed.safeguard_skipped,
                disable_flag_present,
                dxe_pending_count,
                dxe_bypassed: parsed.dxe_bypassed,
                dxe_auto_disabled: parsed.dxe_auto_disabled,
                dxe_run: parsed.dxe_run,
                menu_action_only: parsed.menu_action_only,
                gops_not_found: parsed.gops_not_found,
                files_damaged: parsed.files_damaged,
                fast_boot_race: parsed.fast_boot_race,
                hybrid_igpu: parsed.hybrid_igpu,
                shadow_facs: parsed.shadow_facs,
                real_facs: parsed.real_facs,
                plm_hex: parsed.plm_hex,
                plm_summary: parsed.plm_summary,
                relock_detected: parsed.relock_detected,
                version: parsed.version,
                csm_stopped: parsed.csm_stopped,
                cards: parsed.cards,
                ..place.clone()
            });
        }
    }
    found
}

#[derive(Default)]
struct ParsedLogFields {
    s3_tier1: bool,
    s3_tier2: bool,
    uncertain_csm: bool,
    frozen_after: Option<&'static str>,
    partial: Option<(u32,u32)>,
    unlock_ok: bool,
    stock_mode: bool,
    safeguard_skipped: bool,
    dxe_bypassed: bool,
    dxe_auto_disabled: bool,
    dxe_run: bool,
    menu_action_only: bool,
    gops_not_found: bool,
    files_damaged: bool,
    fast_boot_race: bool,
    hybrid_igpu: bool,
    shadow_facs: Option<u64>,
    real_facs: Option<u64>,
    plm_hex: Option<String>,
    plm_summary: Option<String>,
    relock_detected: bool,
    version: Option<String>,
    csm_stopped: bool,
    cards: Vec<u16>,
}

/// The version in the first line, for example `=== Universal Multi-Gen GPU Unlock v3.0.0 (BOOTX64.EFI) ===`.
fn log_version(txt: &str) -> Option<String> {
    let rest = txt.split_once("GPU Unlock ")?.1;
    rest.split_whitespace().next().filter(|v| v.starts_with('v')).map(String::from)
}

fn log_cards(txt: &str) -> Vec<u16> {
    let numbers = txt.split("DevID").skip(1).filter_map(|rest| {
        let hex = rest.trim_start_matches([' ', '=', ':']).strip_prefix("0x")?;
        u16::from_str_radix(hex.get(..4)?, 16).ok()
    });
    numbers.collect::<std::collections::BTreeSet<_>>().into_iter().collect()
}

const VIDEO_CHECK_STOP: &str = "Setup from Windows: stopped, GPU video check inconclusive";
const CSM_STOP: &str = "Setup from Windows: stopped, legacy CSM video is active";

/// #121 is a Windows diagnostic. Keep the firmware stop and E01 classification.
/// Only the last probe preceding the stop is relevant. Driver version and size vary.
fn ambiguous_video_stop(txt: &str) -> bool {
    if txt.contains(VIDEO_CHECK_STOP) { return true; }
    let Some((before, _)) = txt.rsplit_once(CSM_STOP) else { return false };
    let Some(probe) = before.lines().rev().find(|line| line.contains("LEGACY CSM VIDEO ACTIVE")) else {
        return false;
    };
    let Some((_, fields)) = probe.split_once("LEGACY CSM VIDEO ACTIVE") else { return false };
    let fields = fields.trim().trim_start_matches('(').trim_end_matches(')');
    [("legacy_bios", "0"), ("attrs", "0"), ("nv_agent", "1")].iter().all(|&(key, expected)| {
        let mut values = fields.split_whitespace().filter_map(|s| s.split_once('='))
            .filter_map(|(name, value)| (name == key).then_some(value));
        values.next() == Some(expected) && values.next().is_none()
    })
}

/// What the unlock menu writes on the way to its first picture. "Boot console:" comes after all of them.
const MENU_STEPS: [(&str, &str); 4] = [
    ("Boot graphics: first GOP frame returned", "first picture drawn"),
    ("Boot graphics: starting first GOP frame", "drawing the first picture"),
    ("Boot graphics: GOP selected", "screen found"),
    ("Boot graphics: starting GOP console attachment", "looking for the screen"),
];

const TEXT_UPDATE: &str = "UEFI text update";
const TEXT_COUNTDOWN: &str = "UEFI text countdown";

/// The menu had already deleted the file of the setup, so nothing in Windows waits for it any more.
pub fn interrupted_setup(step: Option<&str>) -> bool {
    step.is_some_and(|step| matches!(step, TEXT_UPDATE | TEXT_COUNTDOWN) || MENU_STEPS.iter().any(|(_, s)| *s == step))
}

fn frozen_after(txt: &str) -> Option<&'static str> {
    let (_, tail) = txt.rsplit_once("Pre-menu ReBAR probe")?;
    // The update request is already consumed. A #121 allowance can precede
    // the countdown, so only consider progress after the last text marker.
    if let Some((_, rest)) = tail.rsplit_once("Boot update: starting ") {
        if rest.contains("Boot console:") || rest.contains("TRANSACTION") || rest.contains("Operator ")
            || rest.contains("Setup from Windows: stopped") || rest.contains("Stock Windows") {
            return None;
        }
        if rest.starts_with("text countdown") { return Some(TEXT_COUNTDOWN); }
        if rest.starts_with("UEFI text console") { return Some(TEXT_UPDATE); }
    }
    let went_on = ["Boot console:", "TRANSACTION", "Stock Windows", "Operator ", "Setup from Windows:"];
    if went_on.iter().any(|text| tail.contains(text)) {
        return None;
    }
    Some(MENU_STEPS.iter().find(|(text, _)| tail.contains(text)).map_or("ReBAR probe", |(_, step)| *step))
}

/// The log of a menu that froze, newest log first. If the setup is still missing, that can be an earlier start:
/// the driver from before has unlocked the card since then and written a newer log (#117). A log of
/// another version than `firmware` says nothing about this setup.
pub fn frozen_menu<'a>(logs: &'a [RunLogCandidate], missed: u32, firmware: &str) -> Option<&'a RunLogCandidate> {
    let index = logs.iter().position(|l| !l.dxe_run && (l.from_current_boot || l.internal))?;
    let menu = &logs[index];
    // #117: no missed-start counter survives deletion of AUTOINST.FLG.
    // Never resurrect this warning after the target driver has started.
    let interrupted = interrupted_setup(menu.frozen_after)
        && !logs[..index].iter().any(|l| l.dxe_run && l.version.as_deref() == Some(firmware));
    let counts = menu.from_current_boot || ((missed > 0 || interrupted) && menu.version.as_deref() == Some(firmware));
    (counts && menu.frozen_after.is_some()).then_some(menu)
}

fn parse_run_log_text(txt: &str) -> ParsedLogFields {
    let s3_tier1 = txt.contains("Registered via UEFI Boot Script Protocol");
    let s3_tier2 = txt.contains("Universal ACPI FACS Trampoline armed successfully")
        || txt.contains("GuAcpiRefreshShadowChain")
        || txt.contains("ShadowFACS=");
    let counts = txt.lines().rev().find_map(|line| {
        let (_, tail) = line.split_once("TRANSACTION OK: ")?;
        let mut parts = tail.split_whitespace();
        let done = parts.next()?.parse::<u32>().ok()?;
        if parts.next()? != "of" { return None; }
        Some((done, parts.next()?.parse::<u32>().ok()?))
    });
    let partial = counts.filter(|(done,total)| done != total || *total == 0);
    let unlock_ok = partial.is_none() && (txt.contains("100% UNLOCKED")
        || txt.contains("Fully Unlocked") || txt.contains("TRANSACTION OK"));
    let low = txt.to_ascii_lowercase();
    let stock_mode = txt.contains("Stock Windows") || low.contains("skipping unlock");
    let safeguard_skipped = txt.contains("[SAFEGUARD ACTIVE]");
    let dxe_auto_disabled = txt.contains("[AUTO-DISABLE]");
    let dxe_bypassed =
        dxe_auto_disabled || txt.contains("[DISABLED]") || txt.contains("[ESC BYPASS]");
    let menu_action_only = txt.contains("Operator I: Requesting DXE Driver NVRAM installation")
        || txt.contains("Operator R: Requesting DXE Driver NVRAM removal");
    let gops_not_found = txt.contains("Preflight failed at Gops(): 0x800000000000000e");
    let dxe_run = txt.contains("DXE-DRIVER:");
    let alive_graph_zero = txt.contains("Preflight failed at Alive(): 0x8000000000000003")
        && txt.contains("graph=0");
    // SS0=0x0 is normal on cold Ada boots (even successful ones), so never treat it alone as Fast Boot.
    let fast_boot_race = dxe_run && !unlock_ok && alive_graph_zero;
    // Match only the secondary/iGPU GOP line so dual-GPU desktops ("display GPU already released") stay unmarked.
    let hybrid_igpu = txt.contains("Gops: target GPU is headless/compute-only (active console on secondary/iGPU GOP)");

    let shadow_facs = find_hex_field(txt, "ShadowFACS=");
    let real_facs = find_hex_field(txt, "RealFACS=");
    let last_plm = find_last_plm(txt);
    let (plm_hex, plm_summary, relock_detected) = if let Some(val) = last_plm {
        let summary = decode_plm_mask(val);
        let relock = matches!(val, 0xFFFF_FFEF | 0xFFFF_FF8F | 0xFFFF_FFCF);
        (Some(format!("0x{val:08x}")), Some(summary), relock)
    } else {
        (None, None, false)
    };

    ParsedLogFields {
        s3_tier1,
        s3_tier2,
        uncertain_csm: ambiguous_video_stop(txt),
        frozen_after: frozen_after(txt),
        partial,
        unlock_ok,
        stock_mode,
        safeguard_skipped,
        dxe_bypassed,
        dxe_auto_disabled,
        dxe_run,
        menu_action_only,
        gops_not_found,
        files_damaged: files_damaged(txt),
        fast_boot_race,
        hybrid_igpu,
        shadow_facs,
        real_facs,
        plm_hex,
        plm_summary,
        relock_detected,
        version: log_version(txt),
        csm_stopped: txt.contains(CSM_STOP) || txt.contains(VIDEO_CHECK_STOP)
            // Without the legacy BIOS module there is no CSM that could be switched off, so that is another problem.
            || (txt.contains("LEGACY CSM VIDEO ACTIVE (legacy_bios=1") && txt.contains("STOP: stage=stage-windows-image")),
        cards: log_cards(txt),
    }
}

/// EFI_CRC_ERROR while the files were loaded. Up to v3.1.0 the log did not say which file it was.
fn files_damaged(txt: &str) -> bool {
    let last = txt.lines().rfind(|l| l.contains("STOP: stage=") || l.contains("STOP at stage="));
    last.is_some_and(|l| ["=assets ", "=dxe-assets ", "=secondary-assets "].iter().any(|s| l.contains(s)) && l.contains("status=0x800000000000001b"))
}

fn find_hex_field(txt: &str, key: &str) -> Option<u64> {
    let pos = txt.find(key)?;
    let rest = &txt[pos + key.len()..];
    let hex_str = rest
        .strip_prefix("0x")
        .or_else(|| rest.strip_prefix("0X"))?;
    let len = hex_str.bytes().take_while(|b| b.is_ascii_hexdigit()).count();
    if len == 0 {
        return None;
    }
    u64::from_str_radix(&hex_str[..len], 16).ok()
}

fn find_last_plm(txt: &str) -> Option<u32> {
    let mut last = None;
    for key in ["PLM=0x", "PLM=0X", "plm=0x", "plm=0X"] {
        let mut search = txt;
        let mut offset = 0usize;
        while let Some(pos) = search.find(key) {
            let abs = offset + pos;
            let boundary_ok = abs == 0 || !txt.as_bytes()[abs - 1].is_ascii_alphanumeric();
            let after = &search[pos + key.len()..];
            let len = after.bytes().take_while(|b| b.is_ascii_hexdigit()).count();
            if boundary_ok && len > 0 {
                if let Ok(val) = u32::from_str_radix(&after[..len], 16) {
                    last = Some((abs, val));
                }
            }
            let step = pos + key.len();
            offset += step;
            search = &search[step..];
        }
    }
    let _ = &last;
    // Re-scan cleanly in forward order so last chronological occurrence wins across mixed cases
    let bytes = txt.as_bytes();
    let mut best: Option<u32> = None;
    let mut i = 0usize;
    while i + 6 <= bytes.len() {
        let boundary_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        if boundary_ok
            && (bytes[i] == b'P' || bytes[i] == b'p')
            && (bytes[i + 1] == b'L' || bytes[i + 1] == b'l')
            && (bytes[i + 2] == b'M' || bytes[i + 2] == b'm')
            && bytes[i + 3] == b'='
            && bytes[i + 4] == b'0'
            && (bytes[i + 5] == b'x' || bytes[i + 5] == b'X')
        {
            let rest = &txt[i + 6..];
            let len = rest.bytes().take_while(|b| b.is_ascii_hexdigit()).count();
            let end_ok = len > 0
                && rest
                    .as_bytes()
                    .get(len)
                    .is_none_or(|b| !b.is_ascii_alphanumeric());
            if end_ok {
                if let Ok(val) = u32::from_str_radix(&rest[..len], 16) {
                    best = Some(val);
                }
            }
        }
        i += 1;
    }
    best
}

pub fn evaluate_s3_status(
    caps: &S3Capabilities,
    log: Option<&RunLogCandidate>,
) -> S3ArmedReport {
    let fw_ctrl = caps.fadt.as_ref().map(|f| f.firmware_ctrl);
    let cfg_dir = get_config_dir();
    let mut cfg = load_user_config_from(&cfg_dir);
    let mut known_real_facs = cfg.acpi.real_facs;
    if let Some(rf) = log.and_then(|l| l.real_facs) {
        if known_real_facs != Some(rf) {
            cfg = load_user_config_for_write(&cfg_dir);
            cfg.acpi.real_facs = Some(rf);
            let _ = save_user_config_to(&cfg_dir, &cfg);
            known_real_facs = Some(rf);
        }
    }

    classify_s3_status_pure(caps, log, known_real_facs, fw_ctrl)
}

pub fn classify_s3_status_pure(
    caps: &S3Capabilities,
    log: Option<&RunLogCandidate>,
    known_real_facs: Option<u64>,
    fw_ctrl: Option<u32>,
) -> S3ArmedReport {
    classify_s3_status_inner(caps, log, known_real_facs, fw_ctrl).with_ui()
}

fn classify_s3_status_inner(
    caps: &S3Capabilities,
    log: Option<&RunLogCandidate>,
    known_real_facs: Option<u64>,
    fw_ctrl: Option<u32>,
) -> S3ArmedReport {
    if let Some(l) = log.filter(|l| l.from_current_boot && l.safeguard_skipped) {
        return S3ArmedReport {
            code: "SAFEGUARD".to_string(),
            label: "UNLOCK SKIPPED ONCE".to_string(),
            detail: format!(
                "The last start was interrupted ({}). Restart the PC to unlock your card again.",
                l.name
            ),
            s3_supported: caps.s3_supported,
            s0ix_active: caps.s0ix_active,
            firmware_ctrl: fw_ctrl,
            shadow_facs: None,
            log_name: Some(l.name.clone()),
            ui: None,
        };
    }
    if caps.s0ix_active {
        return S3ArmedReport {
            code: "S0IX_WARN".to_string(),
            label: "S3 WARN (Modern Standby S0ix)".to_string(),
            detail: "Firmware/Windows uses Modern Standby (S0ix) instead of classic sleep mode (ACPI S3 / Suspend to RAM). If your BIOS offers Sleep State / Suspend Mode, select S3 (many laptops omit this option); otherwise restart after sleep if speed drops."
                .to_string(),
            s3_supported: caps.s3_supported,
            s0ix_active: true,
            firmware_ctrl: fw_ctrl,
            shadow_facs: log.and_then(|l| l.shadow_facs),
            log_name: log.map(|l| l.name.clone()),
            ui: None,
        };
    }
    if caps.s3_supported == Some(false) {
        return S3ArmedReport {
            code: "S3_BLOCKED".to_string(),
            label: "S3 BLOCKED BY WINDOWS".to_string(),
            detail: "Firmware does not advertise Modern Standby (S0ix), but Windows currently reports classic sleep mode (S3) unavailable (often a temporary display/driver block cleared by a normal restart). If a restart does not help, classic sleep mode (S3) is turned off in the BIOS."
                .to_string(),
            s3_supported: caps.s3_supported,
            s0ix_active: false,
            firmware_ctrl: fw_ctrl,
            shadow_facs: log.and_then(|l| l.shadow_facs),
            log_name: log.map(|l| l.name.clone()),
            ui: None,
        };
    }

    if let Some(l) = log.filter(|l| l.from_current_boot) {
        if l.s3_tier2 {
            if let (Some(fc), Some(sf)) = (fw_ctrl, l.shadow_facs) {
                if fc as u64 == sf {
                    return S3ArmedReport {
                        code: "ARMED".to_string(),
                        label: "S3 ARMED (ShadowFACS Active)".to_string(),
                        detail: format!(
                            "Tier 2 ShadowFACS 0x{fc:08X} active in kernel FADT ({}).",
                            l.name
                        ),
                        s3_supported: caps.s3_supported,
                        s0ix_active: false,
                        firmware_ctrl: fw_ctrl,
                        shadow_facs: l.shadow_facs,
                        log_name: Some(l.name.clone()),
                        ui: None,
                    };
                }
            }
            if let (Some(fc), Some(rf)) = (fw_ctrl, known_real_facs) {
                if fc as u64 == rf {
                    return S3ArmedReport {
                        code: "NOT_ARMED".to_string(),
                        label: "S3 NOT ARMED (RealFACS)".to_string(),
                        detail: format!(
                            "Kernel FADT points to RealFACS 0x{fc:08X}. Boot [P] or [I] via UEFI."
                        ),
                        s3_supported: caps.s3_supported,
                        s0ix_active: false,
                        firmware_ctrl: fw_ctrl,
                        shadow_facs: l.shadow_facs,
                        log_name: Some(l.name.clone()),
                        ui: None,
                    };
                }
            }
            if let Some(false) = caps.fadt.as_ref().and_then(|f| f.shadow_fadt_in_xsdt) {
                return S3ArmedReport {
                    code: "NOT_ARMED".to_string(),
                    label: "S3 NOT ARMED (RealFADT)".to_string(),
                    detail: match fw_ctrl {
                        Some(fc) => format!(
                            "Kernel XSDT does not point to ShadowFADT (FADT FirmwareCtrl=0x{fc:08X}). Boot [P] or [I] via UEFI."
                        ),
                        None => "Kernel XSDT does not point to ShadowFADT. Boot [P] or [I] via UEFI."
                            .to_string(),
                    },
                    s3_supported: caps.s3_supported,
                    s0ix_active: false,
                    firmware_ctrl: fw_ctrl,
                    shadow_facs: l.shadow_facs,
                    log_name: Some(l.name.clone()),
                    ui: None,
                };
            }
            return S3ArmedReport {
                code: "ARMED".to_string(),
                label: "S3 ARMED (Plan C Logged)".to_string(),
                detail: match fw_ctrl {
                    Some(fc) => format!(
                        "S3 Trampoline armed in {} (FADT FirmwareCtrl=0x{fc:08X}).",
                        l.name
                    ),
                    None => format!("S3 Trampoline armed in {}.", l.name),
                },
                s3_supported: caps.s3_supported,
                s0ix_active: false,
                firmware_ctrl: fw_ctrl,
                shadow_facs: l.shadow_facs,
                log_name: Some(l.name.clone()),
                ui: None,
            };
        }
        if l.s3_tier1 {
            return S3ArmedReport {
                code: "ARMED".to_string(),
                label: "S3 ARMED (Boot-Script Tier 1)".to_string(),
                detail: format!("UEFI Boot-Script Dispatch armed in {}.", l.name),
                s3_supported: caps.s3_supported,
                s0ix_active: false,
                firmware_ctrl: fw_ctrl,
                shadow_facs: None,
                log_name: Some(l.name.clone()),
                ui: None,
            };
        }
        if l.unlock_ok || l.stock_mode {
            return S3ArmedReport {
                code: "NOT_ARMED".to_string(),
                label: "COLD-BOOT ONLY ([U] / Stock)".to_string(),
                detail: format!("Current session ({}) booted without S3 persistence.", l.name),
                s3_supported: caps.s3_supported,
                s0ix_active: false,
                firmware_ctrl: fw_ctrl,
                shadow_facs: None,
                log_name: Some(l.name.clone()),
                ui: None,
            };
        }
    }

    if let (Some(fc), Some(rf)) = (fw_ctrl, known_real_facs) {
        if fc as u64 != rf {
            let xsdt_confirmed = caps.fadt.as_ref().and_then(|f| f.shadow_fadt_in_xsdt);
            let page_pattern_ok = fc >= 0x0010_0400 && (fc & 0xfff) == 0x0400;
            let stale_log_matches = match log {
                Some(l) if !l.from_current_boot => l.shadow_facs == Some(fc as u64),
                _ => true,
            };
            let confirmed_shadow = match xsdt_confirmed {
                Some(true) => true,
                Some(false) => false,
                None => page_pattern_ok && stale_log_matches,
            };
            if confirmed_shadow {
                return S3ArmedReport {
                    code: "ARMED".to_string(),
                    label: "S3 ARMED (ShadowFACS in FADT)".to_string(),
                    detail: format!(
                        "Kernel FADT FirmwareCtrl=0x{fc:08X} differs from RealFACS 0x{rf:08X}."
                    ),
                    s3_supported: caps.s3_supported,
                    s0ix_active: false,
                    firmware_ctrl: fw_ctrl,
                    shadow_facs: Some(fc as u64),
                    log_name: None,
                    ui: None,
                };
            }
        }
    }

    let of_this_start = log.filter(|l| l.from_current_boot);
    S3ArmedReport {
        code: "UNVERIFIED".to_string(),
        label: if of_this_start.is_some() { "S3 NOT ACTIVE (Unlock Did Not Finish)" } else { "S3 READY (Log Not Mounted)" }.to_string(),
        detail: {
            let fadt = fw_ctrl.map(|fc| format!(" (FADT FirmwareCtrl=0x{fc:08X})")).unwrap_or_default();
            let why = match log {
                Some(l) if l.from_current_boot => format!("the unlock did not finish at this start ({}).", l.name),
                Some(l) => format!("latest log ({}) is from an earlier boot.", l.name),
                None => "current-boot RUN*.TXT not mounted.".to_string(),
            };
            format!("ACPI S3 supported{fadt}; {why}")
        },
        s3_supported: caps.s3_supported,
        s0ix_active: false,
        firmware_ctrl: fw_ctrl,
        shadow_facs: None,
        log_name: of_this_start.map(|l| l.name.clone()),
        ui: None,
    }
}

pub fn normalize_lang_code(lang: &str) -> &'static str {
    let low = lang.trim().to_ascii_lowercase();
    if low.starts_with("zh") || low.contains("chinese") {
        "zh"
    } else if low.starts_with("de") || low.contains("german") || low.contains("deutsch") {
        "de"
    } else {
        "en"
    }
}

pub fn sync_boot_lang_cfg(lang: &str, dry_run: bool) -> LangSyncReport {
    let code = normalize_lang_code(lang);
    let mut updated = Vec::new();
    let mut errors = Vec::new();
    let mut seen = HashSet::new();

    for vol in win32::enumerate_log_roots() {
        let norm = vol
            .root_path
            .trim_end_matches('\\')
            .to_ascii_lowercase();
        if !seen.insert(norm) {
            continue;
        }
        let boot_dir = Path::new(&vol.root_path).join("EFI").join("BOOT");
        if !crate::install::owns_boot_folder(Path::new(&vol.root_path)) {
            continue;
        }
        let cfg_path = boot_dir.join("lang.cfg");
        if dry_run {
            updated.push(cfg_path.to_string_lossy().into_owned());
            continue;
        }
        match crate::install::sync_owned_lang(Path::new(&vol.root_path), code) {
            Ok(()) => updated.push(cfg_path.to_string_lossy().into_owned()),
            Err(e) => errors.push(format!("{}: {e}", cfg_path.display())),
        }
    }

    LangSyncReport {
        lang: code.to_string(),
        dry_run,
        updated_paths: updated,
        errors,
    }
}

pub fn build_boot_log_info_text(
    source_tag: &str,
    latest_name: &str,
    attempt_found: bool,
    exported_count: usize,
    power_states: &[win32::GpuDevicePowerSummary],
) -> String {
    let mut info = format!(
        "Source: {source_tag}\nLatestFile: {latest_name}\nAttemptFlagPresent: {attempt_found}\nExportedCount: {exported_count}\n"
    );
    for dp in power_states {
        info.push_str(&format!(
            "GpuPower[{}]: {} | {}\n",
            dp.gpu_driver_subkey,
            dp.gpu_display_name(),
            dp.gpu_power_text()
        ));
        if dp.root_port_instance_id.is_some() || dp.root_port_power.is_some() {
            info.push_str(&format!(
                "RootPortPower[{}]: {} | {}\n",
                dp.gpu_driver_subkey,
                dp.root_port_display_name(),
                dp.root_port_power_text()
            ));
        }
    }
    info
}

/// Appends privacy-safe boot diagnostics to `BOOT_LOG_INFO.txt` inside Support_Bundle_*.zip (#78, #51).
pub fn append_boot_diagnostics(
    info: &mut String,
    boot_result: &BootResult,
    secure_boot: Option<bool>,
    last_start_unix: Option<f64>,
    boot_entry: &str,
) {
    let sb = match secure_boot {
        Some(true) => "on",
        Some(false) => "off",
        None => "unknown",
    };
    let last_start = last_start_unix
        .map(|t| format!("{t:.0}"))
        .unwrap_or_else(|| "none".to_string());
    let num = if boot_result.number.is_empty() { "none" } else { boot_result.number };
    info.push_str(&format!(
        "BootResult: {} ({num})\nSecureBoot: {sb}\nLastStartUnix: {last_start}\nBootEntry: {boot_entry}\n",
        boot_result.code
    ));
}

pub fn default_export_dir_for(dry_run: bool) -> PathBuf {
    if let Ok(cwd) = env::current_dir() {
        let candidate = cwd.join("Boot-Logs");
        if dry_run || fs::create_dir_all(&candidate).is_ok() {
            return candidate;
        }
    }
    get_config_dir().join("Boot-Logs")
}

pub fn export_boot_logs(
    dest_dir: &Path,
    max_files: usize,
    include_esp: bool,
    dry_run: bool,
) -> LogExportReport {
    let boot_ts = win32::windows_boot_timestamp_unix();
    let candidates = collect_run_log_candidates(boot_ts);
    if !candidates.is_empty() {
        return copy_candidates(dest_dir, &candidates, max_files, dry_run, None);
    }

    if !include_esp {
        return LogExportReport {
            ok: false,
            dry_run,
            destination: dest_dir.to_string_lossy().into_owned(),
            source_tag: None,
            attempt_flag_present: false,
            exported_files: Vec::new(),
            message: "No RUN*.TXT logs found on mounted drives or hidden FAT32 volumes (pass --include-esp as Administrator to scan the Windows ESP)."
                .to_string(),
        };
    }

    if !win32::is_elevated() {
        return LogExportReport {
            ok: false,
            dry_run,
            destination: dest_dir.to_string_lossy().into_owned(),
            source_tag: None,
            attempt_flag_present: false,
            exported_files: Vec::new(),
            message: "Mounting the protected Windows ESP requires Administrator privileges."
                .to_string(),
        };
    }

    if dry_run {
        let letter = win32::find_unused_drive_letter().unwrap_or_else(|| "Z:".to_string());
        return LogExportReport {
            ok: true,
            dry_run: true,
            destination: dest_dir.to_string_lossy().into_owned(),
            source_tag: Some(format!("ESP ({letter})")),
            attempt_flag_present: false,
            exported_files: Vec::new(),
            message: format!(
                "Dry-run: would temporarily mount Windows ESP on {letter} via mountvol, scan RUN*.TXT, and unmount."
            ),
        };
    }

    let esp_guard = match win32::mount_windows_esp() {
        Ok(g) => g,
        Err(msg) => {
            return LogExportReport {
                ok: false,
                dry_run: false,
                destination: dest_dir.to_string_lossy().into_owned(),
                source_tag: None,
                attempt_flag_present: false,
                exported_files: Vec::new(),
                message: msg,
            };
        }
    };

    let place = RunLogCandidate {
        volume_label: "EFI System Partition".to_string(),
        filesystem: "FAT32".to_string(),
        is_hidden: true,
        internal: true,
        ..RunLogCandidate::default()
    };
    let mut esp_logs = logs_on(Path::new(&esp_guard.root_path()), &place, boot_ts, win32::latest_kernel_boot_event());
    newest_first(&mut esp_logs);

    if esp_logs.is_empty() {
        return LogExportReport {
            ok: false,
            dry_run: false,
            destination: dest_dir.to_string_lossy().into_owned(),
            source_tag: Some("EFI System Partition".to_string()),
            attempt_flag_present: false,
            exported_files: Vec::new(),
            message: "No RUN*.TXT logs were found on USB, hidden GPU_UNLOCK, or Windows ESP."
                .to_string(),
        };
    }

    copy_candidates(
        dest_dir,
        &esp_logs,
        max_files,
        false,
        Some("EFI System Partition"),
    )
}

fn copy_candidates(
    dest_dir: &Path,
    candidates: &[RunLogCandidate],
    max_files: usize,
    dry_run: bool,
    override_tag: Option<&str>,
) -> LogExportReport {
    let limit = max_files.max(1);
    let mut exported = Vec::new();
    let mut attempt_found = false;

    if !dry_run {
        if let Err(e) = fs::create_dir_all(dest_dir) {
            return LogExportReport {
                ok: false,
                dry_run,
                destination: dest_dir.to_string_lossy().into_owned(),
                source_tag: None,
                attempt_flag_present: false,
                exported_files: Vec::new(),
                message: format!("Failed to create destination {}: {e}", dest_dir.display()),
            };
        }
    }

    for item in candidates.iter().take(limit) {
        let target_name = Path::new(&item.name);
        let stem = target_name.file_stem().and_then(|s| s.to_str()).unwrap_or("RUN");
        let target = (0..).map(|i| dest_dir.join(if i == 0 { format!("{stem}.TXT") } else { format!("{stem}_{i}.TXT") }))
            .find(|p| !p.exists() && !exported.iter().any(|e: &String| p.to_string_lossy().eq_ignore_ascii_case(e)))
            .expect("unbounded file numbers");
        if item.attempt_flag_present {
            attempt_found = true;
        }
        if dry_run {
            exported.push(target.to_string_lossy().into_owned());
            continue;
        }
        let copy = || -> std::io::Result<()> {
            let mut src = fs::File::open(&item.path)?;
            let mut file = fs::File::create_new(&target)?;
            if let Err(e) = std::io::copy(&mut src, &mut file).and_then(|_| file.sync_all()) {
                drop(file);
                let _ = fs::remove_file(&target);
                return Err(e);
            }
            Ok(())
        };
        if let Err(e) = copy() {
            return LogExportReport {
                ok: false,
                dry_run,
                destination: dest_dir.to_string_lossy().into_owned(),
                source_tag: None,
                attempt_flag_present: attempt_found,
                exported_files: exported,
                message: format!("Failed to copy {} -> {}: {e}", item.path, target.display()),
            };
        }
        exported.push(target.to_string_lossy().into_owned());
    }

    let first = &candidates[0];
    let source_tag = override_tag.map(str::to_string).unwrap_or_else(|| {
        if first.is_hidden {
            let lbl = if first.volume_label.is_empty() {
                "FAT32"
            } else {
                &first.volume_label
            };
            format!("hidden partition ({lbl})")
        } else {
            first.folder.clone()
        }
    });

    if !dry_run && !exported.is_empty() {
        let latest_name = Path::new(&exported[0])
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let power_states =
            win32::enumerate_nvidia_power_states(&win32::enumerate_nvidia_display_adapters());
        let mut info = build_boot_log_info_text(
            &source_tag,
            latest_name,
            attempt_found,
            exported.len(),
            &power_states,
        );
        let s3_caps = win32::get_s3_capabilities();
        let boot_ts = win32::windows_boot_timestamp_unix();
        let kernel_boot = win32::latest_kernel_boot_event();
        let active_log = candidates.iter().find(|l| !l.menu_action_only);
        let s3_status = evaluate_s3_status(&s3_caps, active_log);
        let mut boot_result = classify_boot_result(
            active_log,
            &s3_status.code,
            win32::get_last_wake_unix(),
            win32::bios_fast_boot_suspected(boot_ts),
        );
        let last_start = win32::last_start(boot_ts, kernel_boot);
        let missed = internal_boot::menu_missed_unless_dxe_unlocked(
            internal_boot::menu_missed(last_start),
            &candidates,
        );
        if menu_is_missing(&boot_result, missed) {
            boot_result = BootResult::new("MENU_NOT_STARTED", "menu_not_started");
        }
        append_boot_diagnostics(
            &mut info,
            &boot_result,
            win32::get_secure_boot_enabled(),
            last_start,
            &internal_boot::entry_state(),
        );
        if let Some((log, step)) = frozen_menu(&candidates, missed, crate::model::FIRMWARE_TAG).and_then(|l| Some((l, l.frozen_after?))) {
            info.push_str(&format!("\nThe unlock menu froze before it was visible (#117). Log: {}. Last step: {step}. Cause unconfirmed.\n", log.name));
        }
        if let [new,old,..] = candidates.iter().take(limit).collect::<Vec<_>>().as_slice() {
            let describe = |l: &RunLogCandidate| format!("{} | {} | {} | {}",
                l.name, l.version.as_deref().unwrap_or("?"), if l.internal { "internal" } else { "USB" },
                if let Some((n,m)) = l.partial { format!("partial {n}/{m}") }
                else if l.unlock_ok { "success".into() } else if l.stock_mode { "stock".into() } else { "no success recorded".into() });
            info.push_str(&format!("\nPrevious log: {}\nLatest log: {}\n",describe(old),describe(new)));
        }
        let path = dest_dir.join("BOOT_LOG_INFO.txt");
        if let Err(e) = fs::write(&path, info) {
            return LogExportReport { ok:false, dry_run, destination:dest_dir.to_string_lossy().into_owned(), source_tag:None,
                attempt_flag_present:attempt_found, exported_files:exported, message:format!("{}: {e}",path.display()) };
        }
    }

    let mut msg = if dry_run {
        format!(
            "Dry-run: would export {} log(s) from {source_tag} to {}.",
            exported.len(),
            dest_dir.display()
        )
    } else {
        format!(
            "Exported {} log(s) from {source_tag} to Boot-Logs ({}).",
            exported.len(),
            exported
                .first()
                .and_then(|p| Path::new(p).file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("")
        )
    };
    if attempt_found {
        msg.push_str(" [ATTEMPT.FLG present]");
    }

    LogExportReport {
        ok: true,
        dry_run,
        destination: dest_dir.to_string_lossy().into_owned(),
        source_tag: Some(source_tag),
        attempt_flag_present: attempt_found,
        exported_files: exported,
        message: msg,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A log is one of this start only by its time, wherever it was found.
    #[test]
    fn an_old_log_never_counts_for_this_start() {
        let root = std::env::temp_dir().join(format!("gu_logs_on_{}", std::process::id()));
        let folder = root.join(LOG_SUBDIRS[0]);
        fs::create_dir_all(&folder).unwrap();
        let start = 1_790_000_000.0;
        for (name, before) in [("RUN0001.TXT", 86_400.0), ("RUN0002.TXT", 30.0)] {
            fs::write(folder.join(name), "=== Universal Multi-Gen GPU Unlock v3.0.3 (AdaUnlockDxe) ===\nRESULT: 100% UNLOCKED\n").unwrap();
            let file = fs::File::options().write(true).open(folder.join(name)).unwrap();
            file.set_modified(UNIX_EPOCH + std::time::Duration::from_secs_f64(start - before)).unwrap();
        }
        let place = RunLogCandidate { volume_label: "EFI System Partition".into(), internal: true, ..RunLogCandidate::default() };
        let mut found = logs_on(&root, &place, Some(start), None);
        newest_first(&mut found);
        let of: Vec<_> = found.iter().map(|l| (l.name.as_str(), l.from_current_boot, l.unlock_ok, l.internal)).collect();
        assert_eq!(of, [("RUN0002.TXT", true, true, true), ("RUN0001.TXT", false, true, true)]);
        assert_eq!(found[0].volume_label, "EFI System Partition");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_pause_counts_on_the_drive_of_the_driver_and_ends_everywhere() {
        let base = std::env::temp_dir().join(format!("gu_pause_{}", std::process::id()));
        let folder = |drive: &str| base.join(drive).join("GPU-UNLOCK");
        for drive in ["pc", "stick", "data"] {
            fs::create_dir_all(folder(drive)).unwrap();
        }
        let look = || auto_unlock_in(vec![(folder("stick"), true), (folder("pc"), false), (folder("data"), false)]);
        assert!(look().folders.is_empty() && look().pause(false).is_err(), "no driver, nothing to pause");
        // A stick with the driver counts, but only until the driver is on the PC as well.
        for (drive, name) in [("stick", "AdaUnlockDxe.efi"), ("pc", "AdaUnlockDxe5.efi")] {
            let drivers = base.join(drive).join("EFI").join("Drivers");
            fs::create_dir_all(&drivers).unwrap();
            fs::write(drivers.join(name), "x").unwrap();
            assert_eq!(look().folders, [folder(drive)]);
        }
        let flag = |drive: &str| folder(drive).join("DISABLE.FLG");
        assert_eq!(look().pause(true), Ok(true));
        assert!(!look().paused, "a dry run changes nothing");
        assert_eq!(look().pause(false), Ok(true));
        assert!(look().paused && flag("pc").exists() && !flag("stick").exists() && !flag("data").exists());
        fs::write(flag("stick"), "x").unwrap();
        fs::write(folder("pc").join("DXE_PEND.CNT"), "2").unwrap();
        fs::write(folder("pc").join("RUN0001.TXT"), "x").unwrap();
        assert_eq!(look().resume(true), Ok(true));
        assert!(look().paused);
        assert_eq!(look().resume(false), Ok(true));
        assert_eq!(look().resume(false), Ok(false));
        assert!(!look().paused && !flag("stick").exists() && !folder("pc").join("DXE_PEND.CNT").exists());
        assert!(folder("pc").join("RUN0001.TXT").exists());
        // For an update the driver of the PC rests for one start, and the menu knows why.
        let once = |drive: &str| folder(drive).join("ATTEMPT.FLG");
        look().pause_once().unwrap();
        assert!(once("pc").exists() && !once("stick").exists() && !once("data").exists() && !look().paused);
        assert!(include_str!("../../boot_io.c").contains(&format!("\"{PAUSE_ONCE}\"")));
        look().end_pause_once();
        assert!(!once("pc").exists());
        // The file of a start that was really interrupted stays.
        fs::write(once("pc"), "GPU_UNLOCK_ATTEMPT_ACTIVE\r\n").unwrap();
        look().end_pause_once();
        assert!(once("pc").exists());
        fs::remove_file(once("pc")).unwrap();
        // It is paused anyway. The file would stay there and take away a later start.
        look().pause(false).unwrap();
        look().pause_once().unwrap();
        assert!(!once("pc").exists());
        assert!(auto_unlock_in(Vec::new()).pause_once().is_err());
        let _ = fs::remove_dir_all(&base);
    }

    fn boot_log(text: &str, from_current_boot: bool) -> RunLogCandidate {
        let p = parse_run_log_text(text);
        RunLogCandidate {
            path: String::new(),
            name: "RUN0025.TXT".into(),
            folder: String::new(),
            volume_label: String::new(),
            filesystem: "FAT32".into(),
            is_hidden: true,
            mtime_unix: 1_000_000.0,
            from_current_boot,
            attempt_flag_present: false,
            s3_tier1: p.s3_tier1,
            s3_tier2: p.s3_tier2,
            uncertain_csm: p.uncertain_csm,
            frozen_after: p.frozen_after,
            partial: p.partial,
            unlock_ok: p.unlock_ok,
            stock_mode: p.stock_mode,
            safeguard_skipped: p.safeguard_skipped,
            disable_flag_present: false,
            dxe_pending_count: 0,
            dxe_bypassed: p.dxe_bypassed,
            dxe_auto_disabled: p.dxe_auto_disabled,
            dxe_run: p.dxe_run,
            menu_action_only: p.menu_action_only,
            gops_not_found: p.gops_not_found,
            files_damaged: p.files_damaged,
            fast_boot_race: p.fast_boot_race,
            hybrid_igpu: p.hybrid_igpu,
            shadow_facs: p.shadow_facs,
            real_facs: p.real_facs,
            plm_hex: p.plm_hex,
            plm_summary: p.plm_summary,
            relock_detected: p.relock_detected,
            version: p.version,
            csm_stopped: p.csm_stopped,
            cards: p.cards,
            snapshot: Some(text.into()), unreadable: false,
            internal: true,
        }
    }

    #[test]
    fn read_failure_does_not_imply_an_unfinished_unlock() {
        let l = RunLogCandidate { from_current_boot:true, unreadable:true, ..Default::default() };
        let r = classify_boot_result(Some(&l), "NOT_ARMED", None, false);
        assert_eq!((r.code,r.number), ("UNKNOWN","E12"));
        let ok = boot_log("private log payload", true);
        assert!(!serde_json::to_string(&ok).unwrap().contains("private log payload"));
    }

    #[test]
    fn csm_diagnostic_matches_probe_fields_independently_of_driver_version() {
        let log = |s: &str| format!("Pre-menu CSM probe: LEGACY CSM VIDEO ACTIVE ({s})\n{CSM_STOP}");
        for fields in [
            "legacy_bios=0 attrs=0 nv_agent=1 ver=0x20 size=8128",
            "legacy_bios=0 attrs=0 nv_agent=1 ver=0x24 size=12288",
            "nv_agent=1  attrs=0\tlegacy_bios=0",
        ] {
            let item = boot_log(&log(fields), true);
            assert!(item.uncertain_csm && item.csm_stopped);
            let result = classify_boot_result(Some(&item), "NOT_ARMED", None, false);
            assert_eq!((result.code,result.number), ("CSM_STOPPED","E01"));
            assert!(!result.text.contains("#121"));
        }
        for fields in [
            "legacy_bios=1 attrs=0 nv_agent=1", "legacy_bios=0 attrs=0x718 nv_agent=1",
            "legacy_bios=0 attrs=0 nv_agent=0", "legacy_bios=0 attrs=0 nv_agent=10",
            "legacy_bios=0 nv_agent=1", "legacy_bios=0 attrs=0 attrs=1 nv_agent=1",
        ] {
            let item = boot_log(&log(fields), true);
            assert!(!item.uncertain_csm && item.csm_stopped, "{fields}");
        }
        let good = "LEGACY CSM VIDEO ACTIVE (legacy_bios=0 attrs=0 nv_agent=1 ver=0x24)";
        assert!(!ambiguous_video_stop(good));
        assert!(!ambiguous_video_stop(&format!("{CSM_STOP}\n{good}")));
        assert!(!ambiguous_video_stop(&format!("{good}\n{}",log("legacy_bios=1 attrs=0 nv_agent=1"))));
    }

    #[test]
    fn a_frozen_menu_names_its_last_step() {
        let probe = "Pre-menu ReBAR probe: OK\n";
        assert_eq!(frozen_after(probe), Some("ReBAR probe"));
        let mut text = probe.to_string();
        for (marker, step) in MENU_STEPS.iter().rev() {
            text.push_str(marker);
            text.push('\n');
            assert_eq!(frozen_after(&text), Some(*step));
        }
        for more in ["Boot console: GOP", "TRANSACTION OK", "Operator I: Requesting", CSM_STOP] {
            assert_eq!(frozen_after(&format!("{text}{more}")), None, "{more}");
        }
        assert_eq!(frozen_after("No markers"), None);
    }

    #[test]
    fn text_update_can_be_interrupted_after_consuming_the_flag() {
        let start = "=== Universal Multi-Gen GPU Unlock v3.1.0 (BOOTX64.EFI) ===\nPre-menu ReBAR probe: OK\nBoot update: starting UEFI text console (#117)\n";
        assert_eq!(frozen_after(start), Some(TEXT_UPDATE));
        let waiting = format!("{start}Setup from Windows: AUTOINST.FLG allowed\nBoot update: starting text countdown (#117)\n");
        assert_eq!(frozen_after(&waiting), Some(TEXT_COUNTDOWN));
        assert_eq!(frozen_after(&format!("{waiting}Boot console: UEFI text update returned status=0")), None);
        assert_eq!(frozen_after(&format!("{start}{CSM_STOP}")), None);
        let menu = RunLogCandidate { internal: true, ..boot_log(&waiting, false) };
        let mut logs = [RunLogCandidate { dxe_run: true, version: Some("v3.0.4".into()), ..Default::default() }, menu];
        assert!(frozen_menu(&logs, 0, "v3.1.0").is_some());
        assert!(frozen_menu(&logs, 0, "v3.1.1").is_none());
        logs[0].version = Some("v3.1.0".into());
        assert!(frozen_menu(&logs, 0, "v3.1.0").is_none());
        // The same with the block in the middle: the file is gone before the menu looks for the screen.
        let block = "=== Universal Multi-Gen GPU Unlock v3.1.0 (BOOTX64.EFI) ===\nPre-menu ReBAR probe: OK\nBoot graphics: starting GOP console attachment\n";
        logs[1] = RunLogCandidate { internal: true, ..boot_log(block, false) };
        logs[0].version = Some("v3.0.4".into());
        assert_eq!(frozen_menu(&logs, 0, "v3.1.0").and_then(|l| l.frozen_after), Some("looking for the screen"));
        logs[0].version = Some("v3.1.0".into());
        assert!(frozen_menu(&logs, 0, "v3.1.0").is_none());
        logs[1] = RunLogCandidate { internal: true, ..boot_log(&format!("{block}Boot console: GOP 2560x1440"), false) };
        logs[0].version = Some("v3.0.4".into());
        assert!(frozen_menu(&logs, 0, "v3.1.0").is_none());
    }

    /// The older driver skips the start of an update. If the menu did not open then, that is the news.
    #[test]
    fn a_planned_pause_is_no_interrupted_start() {
        let result = |code: &'static str| BootResult::new(code, "skipped");
        assert!(menu_is_missing(&result("SKIPPED_ONCE"), 1) && menu_is_missing(&result("UNKNOWN"), 1));
        assert!(!menu_is_missing(&result("SKIPPED_ONCE"), 0) && !menu_is_missing(&result("UNLOCKED"), 1));
    }

    /// Issue #117: RUN0015 froze, then the driver of 3.0.3 unlocked the card at the next start and wrote RUN0016.
    #[test]
    fn a_frozen_menu_is_found_behind_the_log_of_the_older_driver() {
        let head = |v: &str, file: &str| format!("=== Universal Multi-Gen GPU Unlock {v} ({file}) ===\n");
        let newer = boot_log(&(head("v3.0.3", "AdaUnlockDxe.efi") + "DXE-DRIVER: start\nTRANSACTION OK: 20 of 20"), true);
        let frozen = |now| boot_log(&(head("v3.0.4", "BOOTX64.EFI") + "Pre-menu ReBAR probe: ON"), now);
        let logs = [newer.clone(), RunLogCandidate { name: "RUN0015.TXT".into(), internal: true, ..frozen(false) }];
        assert_eq!(frozen_menu(&logs, 1, "v3.0.4").map(|l| l.name.as_str()), Some("RUN0015.TXT"));
        assert!(frozen_menu(&logs, 0, "v3.0.4").is_none(), "the setup has worked since then");
        assert!(frozen_menu(&logs, 1, "v3.0.5").is_none(), "an earlier version");
        // Right after it, before any other log.
        assert!(frozen_menu(&[frozen(true)], 0, "v3.0.5").is_some());
        assert!(frozen_menu(&[newer], 1, "v3.0.4").is_none());
    }

    #[test]
    fn partial_transaction_is_never_global_success() {
        let l = boot_log("100% UNLOCKED\nDXE-DRIVER: TRANSACTION OK: 1 of 2 GPU(s) unlocked",true);
        assert_eq!(l.partial,Some((1,2)));
        assert!(!l.unlock_ok);
        assert_eq!(classify_boot_result(Some(&l),"NOT_ARMED",None,false).code,"PARTIAL");
        assert!(boot_log("TRANSACTION OK: 2 of 2 GPU(s) unlocked",true).unlock_ok);
    }

    #[test]
    fn equally_sized_logs_never_replace_existing_files() {
        let mut log = boot_log("TRANSACTION OK",true);
        let folder = std::env::temp_dir().join(format!("gu-collision-{}",std::process::id()));
        fs::create_dir(&folder).unwrap();
        log.name = "RUN0001.TXT".into();
        log.path = folder.join("source").to_string_lossy().into_owned();
        fs::write(&log.path,"new").unwrap();
        fs::write(folder.join(&log.name),"old").unwrap();
        let result=copy_candidates(&folder,&[log.clone(), log],2,false,None);
        assert!(result.ok);
        assert_eq!(fs::read_to_string(folder.join("RUN0001.TXT")).unwrap(),"old");
        assert_ne!(result.exported_files[0],result.exported_files[1]);
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn result_text_starts_with_the_same_words_in_every_language() {
        for key in [
            "no_log",
            "fast_boot",
            "fast_boot_race",
            "skipped",
            "auto_disabled",
            "dxe_bypassed",
            "slept",
            "unlocked",
            "stock",
            "stock_speed",
            "stock_fast_boot",
            "speed_test",
            "unfinished",
            "csm",
        ] {
            let en = result_text(key, "en");
            let start = &en[..=en.find('.').unwrap()];
            assert!(matches!(start, "UNLOCKED." | "NOT UNLOCKED." | "NOT SURE."));
            for lang in ["de", "zh"] {
                let text = result_text(key, lang);
                assert!(text.starts_with(start) && text != en, "{key}/{lang}");
            }
        }
    }

    #[test]
    fn boot_result_answers_whether_the_card_is_unlocked() {
        let code = |log: Option<&RunLogCandidate>, s3: &str, wake: Option<f64>| {
            let r = classify_boot_result(log, s3, wake, false);
            assert!(!r.text.is_empty());
            r.code
        };
        let ok = boot_log("DXE-DRIVER: TRANSACTION OK: 1 of 1 GPU(s) unlocked", true);
        assert_eq!(code(Some(&ok), "NOT_ARMED", None), "UNLOCKED");
        // Slept before this start, or shortly after the log was written.
        assert_eq!(code(Some(&ok), "NOT_ARMED", Some(900_000.0)), "UNLOCKED");
        // Slept after the unlock: only the armed S3 hook keeps the card unlocked.
        assert_eq!(code(Some(&ok), "NOT_ARMED", Some(1_001_000.0)), "UNLOCKED_BEFORE_SLEEP");
        assert_eq!(code(Some(&ok), "ARMED", Some(1_001_000.0)), "UNLOCKED");

        // Real logs of an interrupted start, from the DXE driver and from the USB stick.
        for text in [
            "DXE-DRIVER: [SAFEGUARD ACTIVE] ATTEMPT.FLG detected! Skipping unlock to prevent boot loop.",
            "[SAFEGUARD ACTIVE] Previous unlock attempt detected (ATTEMPT.FLG present)!\n\
             [SAFEGUARD ACTIVE] Bypassing hardware unlock to prevent boot loop. Chainloading stock Windows.",
        ] {
            let skipped = boot_log(text, true);
            assert_eq!(code(Some(&skipped), "SAFEGUARD", None), "SKIPPED_ONCE");
            let caps = S3Capabilities {
                s3_supported: Some(false),
                s4_supported: Some(true),
                s0ix_active: true,
                fadt: None,
            };
            let s3 = classify_s3_status_pure(&caps, Some(&skipped), None, None);
            assert_eq!(s3.code, "SAFEGUARD");
            assert!(s3.detail.contains("Restart"));
        }
        // A normal start also writes "Safeguard: Staged ATTEMPT.FLG" and must not count as skipped.
        assert!(!boot_log("Safeguard: Staged ATTEMPT.FLG before hardware mutation", true).safeguard_skipped);

        let stock = boot_log("Booting Stock Windows", true);
        assert_eq!(code(Some(&stock), "NOT_ARMED", None), "NOT_UNLOCKED");
        let aborted = boot_log("FWSEC: reading PROM at 0x300000", true);
        assert_eq!(code(Some(&aborted), "NOT_ARMED", None), "FAILED");
        let old = boot_log("TRANSACTION OK", false);
        assert_eq!(code(Some(&old), "ARMED", None), "UNKNOWN");
        assert_eq!(code(None, "UNVERIFIED", None), "UNKNOWN");

        // Fast Boot explains a missing log, but never overrules a log from this start.
        let fast = |log: Option<&RunLogCandidate>| classify_boot_result(log, "NOT_ARMED", None, true).code;
        assert_eq!(fast(None), "FAST_BOOT");
        assert_eq!(fast(Some(&old)), "FAST_BOOT");
        assert_eq!(fast(Some(&ok)), "UNLOCKED");
    }

    #[test]
    fn parses_run_log_markers_and_last_plm() {
        let log_txt = "\
RealFACS=0x12345000\n\
ShadowFACS=0x12349000\n\
GuAcpiRefreshShadowChain: Universal ACPI FACS Trampoline armed successfully\n\
PLM=0xffffff8f before\n\
TRANSACTION OK PLM=0xffffffff\n";
        let parsed = parse_run_log_text(log_txt);
        assert!(parsed.s3_tier2);
        assert!(!parsed.s3_tier1);
        assert!(parsed.unlock_ok);
        assert_eq!(parsed.real_facs, Some(0x1234_5000));
        assert_eq!(parsed.shadow_facs, Some(0x1234_9000));
        assert_eq!(parsed.plm_hex.as_deref(), Some("0xffffffff"));
        assert!(!parsed.relock_detected);
    }

    #[test]
    fn classifies_s3_armed_vs_not_armed_and_s0ix() {
        let caps_s3 = S3Capabilities {
            s3_supported: Some(true),
            s4_supported: Some(true),
            s0ix_active: false,
            fadt: None,
        };
        let log = RunLogCandidate {
            path: "U:\\GPU-UNLOCK\\RUN0001.TXT".into(),
            name: "RUN0001.TXT".into(),
            folder: "U:\\GPU-UNLOCK".into(),
            volume_label: "GPU_UNLOCK".into(),
            filesystem: "FAT32".into(),
            is_hidden: true,
            mtime_unix: 100.0,
            from_current_boot: true,
            attempt_flag_present: false,
            s3_tier1: false,
            s3_tier2: true,
            uncertain_csm: false,
            frozen_after: None,
            partial: None,
            unlock_ok: true,
            stock_mode: false,
            safeguard_skipped: false,
            disable_flag_present: false,
            dxe_pending_count: 0,
            dxe_bypassed: false,
            dxe_auto_disabled: false,
            dxe_run: false,
            shadow_facs: Some(0xDC63_7400),
            real_facs: Some(0xDC60_0000),
            plm_hex: Some("0xffffffff".into()),
            plm_summary: Some("OPEN (L0-3 write)".into()),
            ..RunLogCandidate::default()
        };

        let armed = classify_s3_status_pure(&caps_s3, Some(&log), Some(0xDC60_0000), Some(0xDC63_7400));
        assert_eq!(armed.code, "ARMED");

        let real = classify_s3_status_pure(&caps_s3, Some(&log), Some(0xDC60_0000), Some(0xDC60_0000));
        assert_eq!(real.code, "NOT_ARMED");

        let caps_no_shadow_fadt = S3Capabilities {
            s3_supported: Some(true),
            s4_supported: Some(true),
            s0ix_active: false,
            fadt: Some(win32::AcpiFadtInfo {
                firmware_ctrl: 0xDC61_0000,
                checksum: 0,
                flags: 0,
                s0ix_fadt: false,
                length: 276,
                shadow_fadt_in_xsdt: Some(false),
            }),
        };
        let no_shadow = classify_s3_status_pure(&caps_no_shadow_fadt, Some(&log), Some(0xDC60_0000), Some(0xDC61_0000));
        assert_eq!(no_shadow.code, "NOT_ARMED");

        let caps_s0ix = S3Capabilities {
            s3_supported: Some(false),
            s4_supported: Some(true),
            s0ix_active: true,
            fadt: None,
        };
        let s0ix = classify_s3_status_pure(&caps_s0ix, Some(&log), Some(0xDC60_0000), Some(0xDC63_7400));
        assert_eq!(s0ix.code, "S0IX_WARN");

        // Regression test (Issue #27 Z390 trace): BIOS shifted RealFACS by +0x40 between boots
        // (0x8EB1D040 -> 0x8EB1D080) with stale log (!from_current_boot) must NOT claim ARMED.
        let mut stale_log = log.clone();
        stale_log.from_current_boot = false;
        stale_log.real_facs = Some(0x8EB1_D040);
        stale_log.shadow_facs = Some(0x8EB9_0400);
        let caps_shifted_stock = S3Capabilities {
            s3_supported: Some(true),
            s4_supported: Some(true),
            s0ix_active: false,
            fadt: Some(win32::AcpiFadtInfo {
                firmware_ctrl: 0x8EB1_D080,
                checksum: 0,
                flags: 0,
                s0ix_fadt: false,
                length: 276,
                shadow_fadt_in_xsdt: Some(false),
            }),
        };
        let shifted = classify_s3_status_pure(
            &caps_shifted_stock,
            Some(&stale_log),
            Some(0x8EB1_D040),
            Some(0x8EB1_D080),
        );
        assert_eq!(shifted.code, "UNVERIFIED");
        assert!(shifted.detail.contains("RUN0001.TXT"));
        assert!(shifted.detail.contains("earlier boot"));
        assert_eq!(shifted.log_name, None);
        assert!(shifted.with_ui().ui.unwrap().de.detail.contains("Kein Log von diesem Start"));

        // The unlock ran at this start and stopped (E02, E10). There is a log, so nothing may say that there is none.
        let mut stopped = log.clone();
        (stopped.s3_tier1, stopped.s3_tier2, stopped.unlock_ok, stopped.stock_mode) = (false, false, false, false);
        assert!(stopped.from_current_boot);
        let stopped = classify_s3_status_pure(&caps_shifted_stock, Some(&stopped), None, None);
        assert_eq!((stopped.code.as_str(), stopped.log_name.as_deref()), ("UNVERIFIED", Some("RUN0001.TXT")));
        assert!(stopped.detail.contains("did not finish") && !stopped.detail.contains("not mounted"), "{}", stopped.detail);
        let ui = stopped.with_ui().ui.unwrap();
        assert_eq!((ui.de.detail.as_str(), ui.en.detail.as_str()), ("Bei diesem Start nicht aktiv", "Not active on this start"));

        // Even with a stale log pointing to yesterday's ShadowFACS, live XSDT proof confirms ARMED.
        let caps_live_shadow = S3Capabilities {
            s3_supported: Some(true),
            s4_supported: Some(true),
            s0ix_active: false,
            fadt: Some(win32::AcpiFadtInfo {
                firmware_ctrl: 0xDC63_7400,
                checksum: 0,
                flags: 0,
                s0ix_fadt: false,
                length: 276,
                shadow_fadt_in_xsdt: Some(true),
            }),
        };
        let live_shadow = classify_s3_status_pure(
            &caps_live_shadow,
            Some(&stale_log),
            Some(0x8EB1_D040),
            Some(0xDC63_7400),
        );
        assert_eq!(live_shadow.code, "ARMED");

        let empty_info = build_boot_log_info_text("USB", "RUN0001.TXT", false, 1, &[]);
        assert_eq!(
            empty_info,
            "Source: USB\nLatestFile: RUN0001.TXT\nAttemptFlagPresent: false\nExportedCount: 1\n"
        );
        // Diagnostic FLR logs that release SEC2 without TRANSACTION OK must not read as UNLOCKED (#58).
        let diag_flr = parse_run_log_text("[TURING-DIAG] mode=6\npost-FLR SEC2 reset released, GSP halted\n");
        assert!(!diag_flr.unlock_ok);

        let sample_power = win32::parse_cm_power_data(&{
            let mut b = Vec::new();
            b.extend_from_slice(&56u32.to_le_bytes());
            b.extend_from_slice(&1u32.to_le_bytes()); // D0
            b.extend_from_slice(&(0x01u32 | 0x08u32 | 0x80u32).to_le_bytes()); // D0, D3, WakeFromD3
            b.extend_from_slice(&0u32.to_le_bytes());
            b.extend_from_slice(&0u32.to_le_bytes());
            b.extend_from_slice(&0u32.to_le_bytes());
            for d in [0u32, 1, 4, 4, 4, 4, 4] {
                b.extend_from_slice(&d.to_le_bytes());
            }
            b.extend_from_slice(&4u32.to_le_bytes()); // S3
            b
        })
        .expect("sample power");
        let summary = vec![win32::GpuDevicePowerSummary {
            gpu_driver_subkey: "0000".to_string(),
            gpu_label: "RTX 3070".to_string(),
            pci_device_id: Some(0x2484),
            gpu_instance_id: r"PCI\VEN_10DE&DEV_2484\0".to_string(),
            gpu_power: Some(sample_power),
            root_port_instance_id: Some(r"PCI\VEN_8086&DEV_A308\0".to_string()),
            root_port_desc: Some("Intel PCIe Root Port".to_string()),
            root_port_power: None,
        }];
        let info_with_power =
            build_boot_log_info_text("ESP", "RUN0059.TXT", false, 2, &summary);
        assert!(info_with_power.contains(
            "GpuPower[0000]: RTX 3070 (0x2484) | State=D0 Caps=[D0,D3] Wake=[D3] Map(S0=D0 S1=D3 S3=D3 S4=D3 S5=D3)"
        ));
        assert!(info_with_power.contains(
            "RootPortPower[0000]: Intel PCIe Root Port | Unavailable"
        ));

        let auto_dis = boot_log("DXE-DRIVER: [AUTO-DISABLE] 3 consecutive incomplete DXE boot(s)", true);
        assert!(auto_dis.dxe_auto_disabled && auto_dis.dxe_bypassed);
        assert_eq!(classify_boot_result(Some(&auto_dis), "NOT_ARMED", None, false).code, "AUTO_DISABLED");
        for lang in ["en", "de", "zh"] {
            let txt = result_text("auto_disabled", lang);
            assert!(
                !txt.contains("[M]"),
                "auto_disabled ({lang}) needs the setup, not the pause switch: {txt}"
            );
            assert!(
                txt.contains("Universal-GPU-Unlock.exe"),
                "auto_disabled ({lang}) must name the log and the way to turn it on again: {txt}"
            );
        }

        let esc_skip = boot_log("DXE-DRIVER: [ESC BYPASS] ESC key detected", true);
        assert!(esc_skip.dxe_bypassed && !esc_skip.dxe_auto_disabled);
        assert_eq!(classify_boot_result(Some(&esc_skip), "NOT_ARMED", None, false).code, "DXE_BYPASSED");

        // Issue #56: standalone [I] / [R] menu logs are not failed unlock attempts (must not become E02).
        for line in [
            "Operator I: Requesting DXE Driver NVRAM installation",
            "Operator R: Requesting DXE Driver NVRAM removal",
        ] {
            let menu_log = boot_log(line, true);
            assert!(menu_log.menu_action_only, "{line}");
            let r = classify_boot_result(Some(&menu_log), "NOT_ARMED", None, false);
            assert_eq!((r.code, r.number), ("UNKNOWN", "E12"), "{line}: {r:?}");
        }
        // One-restart automatic setup unlocks in the same boot and never logs "Operator I:".
        let auto_setup = boot_log("Setup from Windows: installing the driver, then unlocking in the same start", true);
        assert!(!auto_setup.menu_action_only);
        for lang in ["en", "de", "zh"] {
            assert!(result_text("unfinished", lang).contains("Shift"), "unfinished ({lang}) missing cold-boot tip");
        }
        // Issue #63: zero GOP handles at boot (EFI_NOT_FOUND) is flagged for a clear monitor hint.
        let gops = boot_log("Preflight failed at Gops(): 0x800000000000000e", true);
        assert!(gops.gops_not_found);
        assert!(!auto_setup.gops_not_found);
        // Issue #147: a file with a wrong checksum, in the menu and in the driver.
        let crc = "status=0x800000000000001b mutated=0 retained=0 fault=0";
        for stop in ["STOP: stage=assets", "DXE-DRIVER: STOP at stage=dxe-assets"] {
            assert!(boot_log(&format!("{stop} {crc}"), true).files_damaged, "{stop}");
        }
        // A file that is missing, the same number at another step, or an older stop in the same log.
        for text in ["STOP: stage=assets status=0x800000000000000e".to_string(), format!("STOP: stage=preflight {crc}"),
            format!("STOP: stage=assets {crc}\nSTOP: stage=preflight status=0x8000000000000006")] {
            assert!(!boot_log(&text, true).files_damaged, "{text}");
        }
        let hybrid = boot_log("Gops: target GPU is headless/compute-only (active console on secondary/iGPU GOP)\nTRANSACTION OK\n", true);
        let multi_gpu = boot_log("Gops: target GPU is headless/compute-only (display GPU already released, no GOP left)\nTRANSACTION OK\n", true);
        assert!(hybrid.hybrid_igpu);
        assert!(!multi_gpu.hybrid_igpu);
        // Issue #70: legacy CSM video active with stage-windows-image failure classifies as E01, not E02.
        let probe = |legacy_bios: u8, stage: &str| {
            boot_log(&format!("Pre-menu CSM probe: LEGACY CSM VIDEO ACTIVE (legacy_bios={legacy_bios} attrs=0x718 nv_agent=1 ver=0x10000 size=65536)\nSTOP: stage={stage} status=0x800000000000000e"), true)
        };
        let marker = "Pre-menu CSM probe: LEGACY CSM VIDEO ACTIVE (legacy_bios=0 attrs=0 nv_agent=1 ver=0x20 size=8128)\nSetup from Windows: stopped, legacy CSM video is active";
        let ambiguous = boot_log(marker,true);
        assert!(ambiguous.uncertain_csm && ambiguous.csm_stopped);
        let incomplete = boot_log(VIDEO_CHECK_STOP, true);
        assert!(incomplete.uncertain_csm && incomplete.csm_stopped);
        // No card at all is not a question of CSM.
        let no_card = boot_log("Setup from Windows: stopped, no supported GPU found; nothing was installed\nOperator skipped: no GPU transaction, no driver release; stock Windows", true);
        assert!(!no_card.uncertain_csm && !no_card.csm_stopped);
        let result = classify_boot_result(Some(&no_card), "NOT_ARMED", None, false);
        assert_eq!((result.code, result.number), ("FAILED", "E02"));
        let acer = boot_log(&marker.replace("size=8128", "size=6944"), true);
        assert!(acer.uncertain_csm && acer.csm_stopped);
        let stop = classify_boot_result(Some(&ambiguous), "NOT_ARMED", None, false);
        assert_eq!((stop.code, stop.number), ("CSM_STOPPED","E01"));
        assert!(!stop.text.contains("#121"));
        assert!(!boot_log(&marker.replace("attrs=0","attrs=0x718"),true).uncertain_csm);
        assert!(!boot_log(&marker.replace("legacy_bios=0","legacy_bios=1"),true).uncertain_csm);
        let csm70 = probe(1, "stage-windows-image");
        assert!(csm70.csm_stopped);
        assert!(!probe(0, "stage-windows-image").csm_stopped && !probe(1, "gsp-boot").csm_stopped);
        let r70 = classify_boot_result(Some(&csm70), "NOT_ARMED", None, false);
        assert_eq!((r70.code, r70.number), ("CSM_STOPPED", "E01"));
    }

    #[test]
    fn log_freshness_rejects_stale_prior_boot_and_handles_fast_startup() {
        let ev = |time_unix, boot_type| Some(win32::KernelBootEvent { time_unix, boot_type });
        // Issue #50 timeline: RUN0002 at 18:05:12, full boot at 18:05:15 -> current.
        assert!(log_matches_current_boot(1_000.0, Some(1_003.0), ev(1_003.0, 0)));
        // Slow BitLocker/handoff (90 s gap) -> still current.
        assert!(log_matches_current_boot(1_000.0, Some(1_090.0), ev(1_090.0, 0)));
        // Next full boot at 18:13:19 (487 s later) -> RUN0002 must be stale.
        assert!(!log_matches_current_boot(1_000.0, Some(1_487.0), ev(1_487.0, 0)));
        // Fast Startup resume at 18:19:47 keeps old kernel boot_ts=18:13:19:
        // RUN0002 (18:05:12) is stale, RUN0003 (18:19:42) matches the resume event.
        assert!(!log_matches_current_boot(1_000.0, Some(1_487.0), ev(1_875.0, 1)));
        assert!(log_matches_current_boot(1_870.0, Some(1_487.0), ev(1_875.0, 1)));
        // Fallbacks when Event 27 or both timestamps are unavailable.
        assert!(!log_matches_current_boot(1_000.0, Some(1_487.0), None));
        assert!(log_matches_current_boot(1_000.0, None, None));
    }

    #[test]
    fn fast_boot_race_and_s3_blocked_split_and_boot_diagnostics() {
        // Issue #78: Alive() graph=0 maps to FAST_BOOT_RACE / E10, while SS0=0x0 alone is normal
        // (must not mislabel Gops() EFI_NOT_FOUND / #63 or other failures as Fast Boot).
        let alive = boot_log("DXE-DRIVER: Preflight failed at Alive(): 0x8000000000000003 (graph=0)", true);
        assert!(alive.fast_boot_race);
        let r_alive = classify_boot_result(Some(&alive), "NOT_ARMED", None, false);
        assert_eq!((r_alive.code, r_alive.number), ("FAST_BOOT_RACE", "E10"));
        assert!(r_alive.text.contains("ASRock B760M"));
        let cold_ss0 = boot_log("DXE-DRIVER: starting\nSelectors: SS0=0x0 [0/8 fuse-def]", true);
        assert!(!cold_ss0.fast_boot_race);
        assert_eq!(classify_boot_result(Some(&cold_ss0), "NOT_ARMED", None, false).code, "FAILED");
        let gops_missing = boot_log(
            "DXE-DRIVER: starting\nSelectors: SS0=0x0 [0/8 fuse-def]\nPreflight failed at Gops(): 0x800000000000000e",
            true,
        );
        assert!(!gops_missing.fast_boot_race);
        assert_eq!(classify_boot_result(Some(&gops_missing), "NOT_ARMED", None, false).code, "FAILED");
        let healthy = boot_log("DXE-DRIVER: starting\nSelectors: SS0=0x0\n100% UNLOCKED", true);
        assert!(!healthy.fast_boot_race);
        for lang in ["en", "de", "zh"] {
            assert!(result_text("fast_boot_race", lang).contains("ASRock B760M"));
        }

        // Discussion #58 T0: SystemS3 == 0 without ACPI FADT S0ix reports S3_BLOCKED, not S0IX_WARN.
        let caps_blocked = S3Capabilities {
            s3_supported: Some(false),
            s4_supported: Some(true),
            s0ix_active: false,
            fadt: None,
        };
        let blocked = classify_s3_status_pure(&caps_blocked, None, None, None);
        assert_eq!(blocked.code, "S3_BLOCKED");
        assert!(!blocked.s0ix_active);
        let ui = blocked.ui.as_ref().expect("S3 UI texts should be populated by Rust");
        assert!(ui.en.detail.contains("S3") && ui.de.detail.contains("S3") && ui.zh.detail.contains("S3"));

        let mut info = build_boot_log_info_text("ESP", "RUN0008.TXT", false, 1, &[]);
        append_boot_diagnostics(&mut info, &r_alive, Some(true), Some(1_766_880_000.0), "Boot0001 in BootOrder");
        assert!(info.contains("BootResult: FAST_BOOT_RACE (E10)\n"));
        assert!(info.contains("SecureBoot: on\n"));
        assert!(info.contains("LastStartUnix: 1766880000\n"));
        assert!(info.contains("BootEntry: Boot0001 in BootOrder\n"));
    }
}
