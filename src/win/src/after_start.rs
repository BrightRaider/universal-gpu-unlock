//! The result window: Windows tells the user whether the card is unlocked, without being asked.
//! After a setup it stays until it could say "unlocked" once. Later it only appears if a start ran
//! without the automatic unlock. It shows every problem once. It runs without administrator rights and changes nothing.
use crate::gpu_speed::SpeedReport;
use crate::nvml::NvmlSession;
use crate::{gpu_speed, internal_boot, logs, model, verify, win32};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const RUN_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run";
/// This name is shown on the Startup page of the Task Manager, where the user can switch it off.
const NAME: &str = "Universal GPU Unlock";
const STARTER: &str = "gpu-unlock-start.exe";
const PROGRAM: &str = "gpu-unlock.exe";
const SETUP_FILE: &str = "setup.json";
const SEEN_FILE: &str = "result-window.json";
const HELP_URL: &str = "https://brightraider.github.io/universal-gpu-unlock/";

/// Written by the setup, next to the program and only for administrators.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct SetupMark {
    id: String,
    /// The card should be unlocked at every start.
    auto_unlock: bool,
}

/// What this user has already seen, in the settings folder of the user.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Seen {
    /// The last setup that led to an unlocked card.
    setup_id: String,
    /// The last problem shown, as "setup:number".
    warned: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Show {
    Nothing,
    Result,
    Warning,
}

#[derive(Debug, Clone, Serialize)]
pub struct AfterStartReport {
    show: Show,
    pub unlocked: Option<bool>,
    pub number: String,
    pub text: String,
}

fn read_json<T: for<'a> Deserialize<'a>>(path: &Path) -> Option<T> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
    }
    fs::write(path, text).map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

fn program_dir() -> Result<PathBuf, String> {
    Ok(win32::program_files_dir().ok_or("Windows did not name the folder for programs.")?.join(NAME))
}

fn run_command(dir: &Path) -> String {
    format!("\"{}\"", dir.join(STARTER).display())
}

pub fn is_enabled() -> bool {
    win32::reg_read_hklm_sz(RUN_KEY, NAME).is_some()
}

/// Copies this program to the folder for programs, which only administrators can change, so that
/// the window still works when the user moves or deletes the folder of the download.
pub fn enable(auto_unlock: bool, dry_run: bool) -> Result<String, String> {
    let dir = program_dir()?;
    if dry_run {
        return Ok(format!("Dry-run: would copy {PROGRAM} and {STARTER} to {} and start them after the logon.", dir.display()));
    }
    if !win32::is_elevated() {
        return Err("Administrator privileges required for the result window.".into());
    }
    let own = std::env::current_exe().map_err(|e| format!("Cannot find {PROGRAM}: {e}"))?;
    if own.parent() != Some(dir.as_path()) {
        fs::create_dir_all(&dir).map_err(|e| format!("Cannot create {}: {e}", dir.display()))?;
        for (from, name) in [(own.clone(), PROGRAM), (own.with_file_name(STARTER), STARTER)] {
            fs::copy(&from, dir.join(name)).map_err(|e| format!("Cannot copy {name} to {}: {e}", dir.display()))?;
        }
    }
    let id = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0).to_string();
    write_json(&dir.join(SETUP_FILE), &SetupMark { id, auto_unlock })?;
    win32::reg_write_hklm_sz(RUN_KEY, NAME, &run_command(&dir))?;
    Ok("After the next start a window shows whether the card is unlocked.".into())
}

/// Returns false if there was nothing to remove.
pub fn disable(dry_run: bool) -> Result<bool, String> {
    let dir = program_dir()?;
    if dry_run || !(is_enabled() || dir.is_dir()) {
        return Ok(is_enabled() || dir.is_dir());
    }
    if !win32::is_elevated() {
        return Err("Administrator privileges required to remove the result window.".into());
    }
    win32::reg_delete_hklm_value(RUN_KEY, NAME)?;
    for name in [SETUP_FILE, STARTER, PROGRAM] {
        match fs::remove_file(dir.join(name)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(format!("The window is off, but {} could not be deleted: {e}", dir.join(name).display()));
            }
            _ => {}
        }
    }
    let _ = fs::remove_dir(&dir);
    Ok(true)
}

/// `unlocked` is None if neither the boot log nor the speed test gave a clear answer. `first` is
/// true until the card was unlocked once after the setup.
fn decide(first: bool, auto_unlock: bool, unlocked: Option<bool>, already_shown: bool) -> Show {
    match unlocked {
        Some(true) if first => Show::Result,
        Some(true) => Show::Nothing,
        _ if already_shown => Show::Nothing,
        _ if first => Show::Result,
        Some(false) if auto_unlock => Show::Warning,
        _ => Show::Nothing,
    }
}

/// The sentence of the check begins with English words for GitHub, which a window does not need.
fn without_prefix(sentence: &str) -> &str {
    ["NOT UNLOCKED. ", "NOT SURE. ", "UNLOCKED. "]
        .iter()
        .find_map(|p| sentence.strip_prefix(p))
        .unwrap_or(sentence)
}

fn window_text(lang: &str, unlocked: Option<bool>, auto_unlock: bool, sentence: &str, speed: &[String]) -> String {
    let head = match (unlocked, lang) {
        (Some(true), "de") => "Deine Karte ist entsperrt.",
        (Some(true), "zh") => "你的显卡已解锁。",
        (Some(true), _) => "Your card is unlocked.",
        (Some(false), "de") => "Deine Karte ist bei diesem Start nicht entsperrt.",
        (Some(false), "zh") => "这次启动时你的显卡没有解锁。",
        (Some(false), _) => "Your card is not unlocked at this start.",
        (None, "de") => "Ich konnte nicht sicher prüfen, ob deine Karte entsperrt ist.",
        (None, "zh") => "无法确定你的显卡是否已解锁。",
        (None, _) => "I could not check for sure whether your card is unlocked.",
    };
    let mut parts = vec![head.to_string()];
    if unlocked == Some(true) {
        parts.extend(speed.iter().cloned());
        parts.push(
            match (auto_unlock, lang) {
                (true, "de") => "Das passiert ab jetzt bei jedem Start von selbst. Dieses Fenster kommt nur wieder, wenn es einmal nicht klappt.",
                (true, "zh") => "以后每次开机都会自动解锁。只有解锁没有成功时，才会再次显示这个窗口。",
                (true, _) => "From now on this happens at every start by itself. This window only comes back if it ever does not work.",
                (false, "de") => "Das gilt, bis du den PC ausschaltest.",
                (false, "zh") => "关机后恢复原状。",
                (false, _) => "This lasts until you switch the PC off.",
            }
            .to_string(),
        );
    } else {
        parts.push(without_prefix(sentence).to_string());
        parts.push(
            match lang {
                "de" => "Soll ich die passende Hilfe öffnen?",
                "zh" => "要打开相关帮助吗？",
                _ => "Shall I open the help page for this?",
            }
            .to_string(),
        );
    }
    parts.join("\n\n")
}

/// Windows starts programs after the logon before the graphics driver has settled.
fn wait_for_driver() {
    std::thread::sleep(Duration::from_secs(8));
    for _ in 0..20 {
        if NvmlSession::open().is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// `preview` shows the current result at once, without a setup before it and without remembering it.
/// `dry_run` opens no window.
pub fn after_start(wait: bool, preview: bool, dry_run: bool) -> Result<AfterStartReport, String> {
    let quiet = AfterStartReport { show: Show::Nothing, unlocked: None, number: String::new(), text: String::new() };
    let mark = if preview {
        SetupMark { id: "preview".into(), auto_unlock: true }
    } else {
        match program_dir().ok().and_then(|d| read_json::<SetupMark>(&d.join(SETUP_FILE))) {
            Some(mark) => mark,
            None => return Ok(quiet),
        }
    };
    if wait {
        wait_for_driver();
    }
    let seen_path = model::get_config_dir().join(SEEN_FILE);
    let seen: Seen = read_json(&seen_path).unwrap_or_default();
    let first = preview || seen.setup_id != mark.id;

    let scan = logs::scan_run_logs(&win32::get_s3_capabilities());
    let auto_unlock = mark.auto_unlock || scan.latest.as_ref().is_some_and(|l| l.from_current_boot && l.dxe_run);
    let from_log = match scan.boot_result.code {
        "UNLOCKED" => Some(true),
        "UNKNOWN" | "FAST_BOOT" | "UNLOCKED_BEFORE_SLEEP" => None,
        _ => Some(false),
    };
    let shown_before = seen.warned.starts_with(&format!("{}:", mark.id));
    // The speed test loads the card for a second, so it only runs if the answer needs it.
    let need_speed = match from_log {
        Some(true) => first,
        Some(false) => false,
        None => auto_unlock || (first && !shown_before),
    };
    let speed = if need_speed { gpu_speed::run_isolated() } else { SpeedReport::default() };
    let unlocked = speed.unlocked().or(from_log);

    let lang = win32::get_os_ui_language();
    let (sentence, number) = if unlocked != Some(true) && internal_boot::auto_install_waiting() {
        (logs::result_text("menu_not_started", lang), logs::error_number("menu_not_started"))
    } else {
        verify::result_sentence(speed.unlocked(), &scan.boot_result, lang)
    };
    let warning = format!("{}:{number}", mark.id);
    let show = decide(first, auto_unlock, unlocked, seen.warned == warning);
    let lines: Vec<String> = speed.gpus.iter().map(|g| verify::speed_text(g, lang)).collect();
    let text = window_text(lang, unlocked, auto_unlock, sentence, &lines);

    if !preview && !dry_run {
        let now = match unlocked {
            Some(true) => Seen { setup_id: mark.id, warned: String::new() },
            _ if show != Show::Nothing => Seen { setup_id: seen.setup_id.clone(), warned: warning },
            _ => seen.clone(),
        };
        if now != seen {
            write_json(&seen_path, &now)?;
        }
    }
    let good = unlocked == Some(true);
    if show != Show::Nothing && !dry_run && win32::message_box(NAME, &text, good, !good) {
        win32::open_url(&format!("{HELP_URL}?lang={lang}#{number}"));
    }
    Ok(AfterStartReport { show, unlocked, number: number.to_string(), text })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_the_result_once_and_every_problem_once() {
        let yes = Some(true);
        let no = Some(false);
        // After a setup every answer is shown, until the card was unlocked once.
        for unlocked in [yes, no, None] {
            assert_eq!(decide(true, true, unlocked, false), Show::Result);
            assert_eq!(decide(true, false, unlocked, false), Show::Result);
        }
        assert_eq!(decide(true, true, no, true), Show::Nothing);
        assert_eq!(decide(true, false, None, true), Show::Nothing);
        assert_eq!(decide(true, true, yes, true), Show::Result, "success after a problem is worth a window");
        // Later only a clear problem of the automatic unlock.
        assert_eq!(decide(false, true, yes, false), Show::Nothing);
        assert_eq!(decide(false, true, no, false), Show::Warning);
        assert_eq!(decide(false, true, no, true), Show::Nothing);
        assert_eq!(decide(false, true, None, false), Show::Nothing);
        assert_eq!(decide(false, false, no, false), Show::Nothing);
    }

    #[test]
    fn window_has_no_english_prefix_and_offers_help_only_for_problems() {
        for lang in ["en", "de", "zh"] {
            let good = window_text(lang, Some(true), true, "UNLOCKED. x", &["318 TFLOPS".into()]);
            assert!(good.contains("318 TFLOPS") && !good.contains("UNLOCKED"));
            assert_ne!(good, window_text(lang, Some(true), false, "", &[]));
            for key in ["stock", "fast_boot", "menu_not_started", "auto_disabled"] {
                let bad = window_text(lang, Some(false), true, logs::result_text(key, lang), &["1 TFLOPS".into()]);
                assert!(!bad.contains("NOT UNLOCKED") && !bad.contains("NOT SURE") && !bad.contains("TFLOPS"));
            }
        }
    }

    #[test]
    fn seen_file_survives_missing_fields_and_garbage() {
        let dir = std::env::temp_dir().join(format!("gu_seen_{}", std::process::id()));
        let file = dir.join(SEEN_FILE);
        let seen = Seen { setup_id: "7".into(), warned: "7:E11".into() };
        write_json(&file, &seen).unwrap();
        assert_eq!(read_json::<Seen>(&file), Some(seen));
        fs::write(&file, "{\"setup_id\":\"8\"}").unwrap();
        assert_eq!(read_json::<Seen>(&file).unwrap().setup_id, "8");
        fs::write(&file, "nonsense").unwrap();
        assert!(read_json::<Seen>(&file).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn autostart_entry_is_quoted() {
        assert_eq!(run_command(Path::new("C:\\Program Files\\X")), "\"C:\\Program Files\\X\\gpu-unlock-start.exe\"");
    }
}
