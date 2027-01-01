//! The finished text for GitHub: a problem or a result. It fills in the page there, and only the user sends it.
//! No system calls here. It must never contain a name, a serial number or an address of the user.
use crate::plan::Worked;
use gpu_unlock::gpu_speed::SpeedReport;
use gpu_unlock::logs::RunLogCandidate;

pub const PROJECT: &str = "https://github.com/BrightRaider/universal-gpu-unlock";
/// GitHub takes up to 65,536 characters.
const LOG_LIMIT: usize = 50_000;
/// As administrator the page is opened through `sys::start_as_user`, and Windows takes no command line with
/// more than 1,023 characters there. The browser would not open with a longer one.
pub const ADDRESS_LIMIT: usize = 940;

/// What the log does not know, because it is written before Windows starts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Facts {
    /// Name and PCI number of each card.
    pub cards: Vec<(String, Option<u16>)>,
    /// Optional extra details per card (subsystem, power limit, GSP flag). Never contains serials or paths.
    pub card_details: Vec<String>,
    pub board: String,
    pub bios: String,
    pub windows: String,
    pub driver: String,
    pub secure_boot: Option<bool>,
    /// The key of the unlock is in the list that Secure Boot accepts (`db`). None if that is not known.
    pub key_added: Option<bool>,
    pub fast_boot: bool,
    /// Of the unlock on this PC.
    pub version: String,
    /// It starts from this PC and not from a stick.
    pub on_pc: bool,
    /// Only if the unlock menu did not open after the setup (E17).
    pub menu: Option<MissedMenu>,
    /// Boot entry state for any installed/partitioned problem report (not only E17, #78 / #51).
    pub boot_entry: Option<String>,
    /// BitLocker state of GPU_UNLOCK when present.
    pub partition_encrypted: Option<bool>,
    /// Portable chassis or mobile GPU (`pc.laptop`).
    pub laptop: bool,
    /// State of **Keep the card awake** (Idle Guard) when shown on a laptop or active on a desktop (`refs #111`).
    pub awake: Option<bool>,
    /// True when the current boot log shows the active console on a secondary/iGPU GOP (`Hybrid/Optimus`, `refs #111`).
    pub hybrid: bool,
    /// True when Windows resumed via Fast Startup (Kernel-Boot `BootType == 1`).
    pub fast_startup: bool,
    /// The PC was in sleep mode since this start.
    pub slept: bool,
    /// Where the unlock of this start came from: a USB stick or this PC. None if no log says it.
    pub from_stick: Option<bool>,
    /// Separated by ", ", the most important part first.
    pub diagnostics: String,
}

/// Without the menu there is no log, so this is all that says why.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MissedMenu {
    pub starts: u32,
    /// What the firmware did with the boot entry.
    pub entry: String,
    /// BitLocker on the extra partition. None if it is not known.
    pub encrypted: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub url: String,
    /// What the user has to paste. Empty if everything is on the page already.
    pub body: String,
    /// The page already shows everything but the log.
    pub filled_in: bool,
    /// The whole text, for a browser that the user has to open.
    pub whole: String,
}

/// What a new issue says. Only `log` has to be pasted, the rest is on the page as soon as it opens. An address
/// takes little text, so what does not fit is left out of it in this order: `details`, `edges`, `note`, `key_line`.
#[derive(Default)]
struct Draft<'a> {
    /// The text with these details and this line of the log.
    text: Option<&'a dyn Fn(&str, &str) -> String>,
    details: &'a str,
    /// The line of the log that says why, so that it is there even if nobody presses Ctrl+V.
    key_line: &'a str,
    /// What else the log says about it, the most important line first.
    edges: &'a [String],
    /// Only on the page if the log waits in the clipboard.
    note: &'a str,
    log: &'a str,
}

fn issue(title: &str, draft: &Draft) -> Report {
    let Draft { details, key_line, edges, log, .. } = *draft;
    // Under the line that says why, in the same column.
    let with = |n: usize| edges[..n].iter().fold(key_line.to_string(), |all, e| format!("{all}\n{:13}{e}", ""));
    let text = |details: &str, key_line: &str| draft.text.map(|t| t(details, key_line)).unwrap_or_default();
    let url = address("issues/new?title=", title);
    // These may stand in an address as they are, and it stays shorter.
    let short = [("%20", "+"), ("%3A", ":"), ("%2C", ","), ("%2F", "/"), ("%28", "("), ("%29", ")"), ("%2A", "*"), ("%3D", "=")];
    let fits = |t: String| {
        let filled = format!("{url}&body={}", short.iter().fold(encode(&t), |acc, (long, s)| acc.replace(long, s)));
        (filled.len() <= ADDRESS_LIMIT).then_some(filled)
    };
    let note = if draft.note.is_empty() { String::new() } else { format!("{}\n\n", draft.note) };
    let whole = text(details, &with(edges.len())) + log;
    if let Some(filled) = fits(text(details, &with(edges.len())) + &note) {
        // It must not stick to the answer that the user may have written there.
        let body = if log.is_empty() { String::new() } else { format!("\n\n{log}") };
        return Report { url: filled, body, filled_in: true, whole };
    }
    // The log is pasted anyway, and then the details come with it. Without a log as many of them as possible stay.
    let parts: Vec<&str> = details.split(", ").collect();
    let some = (1..parts.len()).rev().filter(|_| log.is_empty()).find_map(|n| fits(text(&parts[..n].join(", "), key_line) + &note));
    let filled = some
        .or_else(|| (0..=edges.len()).rev().find_map(|n| fits(text("", &with(n)) + &note)))
        .or_else(|| fits(text("", key_line)))
        .or_else(|| fits(text("", "") + &note))
        .or_else(|| fits(text("", "")));
    match filled {
        Some(url) if log.is_empty() => Report { url, body: String::new(), filled_in: true, whole },
        Some(url) => {
            let details = if details.is_empty() { String::new() } else { block(&table(&[(DETAILS, details.into())])) + "\n" };
            Report { url, body: format!("\n\n{details}{log}"), filled_in: true, whole }
        }
        None => Report { url, body: whole.clone(), filled_in: false, whole },
    }
}

const DETAILS: &str = "Diagnostics";

/// The line of a boot log that says how the start ended. For a failed one also the step before it, which
/// usually names the check that failed.
pub fn key_line(log: &str) -> Option<String> {
    const STOPS: [&str; 2] = ["STOP: stage=", "STOP at stage="];
    const ENDS: [&str; 7] = ["Setup from Windows: stopped", "[AUTO-DISABLE]", "[SAFEGUARD ACTIVE]", "[DISABLED]", "[ESC BYPASS]", "Safeguard could not be armed", "TRANSACTION OK"];
    let lines: Vec<&str> = log.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let has = |line: &str, any: &[&str]| any.iter().any(|a| line.contains(a));
    // The last one counts: in the menu the card can still be unlocked after a safety stop.
    let line = match lines.iter().rposition(|l| has(l, &STOPS) || has(l, &ENDS)) {
        Some(i) if has(lines[i], &STOPS) => {
            // The step right before, not one of an earlier card. The list after a failed check does not count.
            let why = lines[..i].iter().rev().filter(|l| !l.contains("Device graph ")).take(6).find(|l| l.contains("failed") && !has(l, &STOPS));
            why.map(|w| format!("{w} | ")).unwrap_or_default() + lines[i]
        }
        Some(i) => lines[i].into(),
        // Without any of them the start broke off, and then the last step counts.
        None => format!("ends with: {}", lines.last().filter(|_| log.contains("GPU Unlock v"))?),
    };
    let clean: String = line.replace("DXE-DRIVER: ", "").chars().filter(|c| !c.is_control()).collect();
    Some(if clean.chars().count() > KEY_LINE_LIMIT { clean.chars().take(KEY_LINE_LIMIT).collect::<String>() + "..." } else { clean })
}

const KEY_LINE_LIMIT: usize = 200;

/// After "Expected(3) failed" the log names the connections between the drivers that are not as they should be.
/// Without them nobody can say why the start stopped (issues #153 and #174). The addresses in it mean nothing
/// alone, so they get the names from the line "Endpoints". Short, because it has to fit into the address of the
/// page: "missing gpu/gop/console 0x4cf5b200 0x10" is handle/agent/controller, protocol and attributes.
pub fn graph_edges(log: &str) -> Vec<String> {
    const KINDS: [&str; 3] = ["missing", "unexpected", "duplicate"];
    let lines: Vec<&str> = log.lines().collect();
    let Some(stop) = lines.iter().rposition(|l| l.contains("STOP: stage=") || l.contains("STOP at stage=")) else { return Vec::new() };
    let Some(failed) = lines[..stop].iter().rposition(|l| l.contains(" Expected(") && l.contains("failed")) else { return Vec::new() };
    let value = |line: &str, key: &str| line.split_whitespace().find_map(|w| w.strip_prefix(key)?.strip_prefix('=').map(str::to_string));
    let ends = lines[..failed].iter().rfind(|l| l.contains("Endpoints: ")).copied().unwrap_or_default();
    let name = |line: &str, key: &str| {
        let Some(at) = value(line, key).filter(|v| !matches!(v.as_str(), "0" | "0x0")) else { return "-" };
        let known = [("pci", "gpu"), ("gop", "gop"), ("console", "console"), ("pointer_agent", "pointer")];
        known.iter().find(|(end, _)| value(ends, end).as_ref() == Some(&at)).map_or("other", |(_, role)| role)
    };
    let mut edges = Vec::new();
    for line in &lines[failed + 1..stop] {
        let Some(edge) = line.split("Device graph ").nth(1) else { continue };
        let Some(kind) = edge.split(':').next().filter(|k| KINDS.contains(k)) else { continue };
        let places = ["handle", "agent", "controller"].map(|key| name(edge, key)).join("/");
        let rest = ["protocol", "attributes"].map(|key| value(edge, key).unwrap_or_default()).join(" ");
        edges.push(format!("{kind} {places} {rest}").chars().take(KEY_LINE_LIMIT).collect());
    }
    edges
}

/// A page of the project with the title filled in. A title that is too long loses its end, the text has all of it.
fn address(page: &str, title: &str) -> String {
    let with = |title: &str| format!("{PROJECT}/{page}{}", encode(title));
    let ends = title.char_indices().map(|(i, _)| i).rev();
    let shorter = ends.map(|i| with(&format!("{}...", title[..i].trim_end())));
    std::iter::once(with(title)).chain(shorter).find(|url| url.len() <= ADDRESS_LIMIT).unwrap_or_else(|| with(""))
}

/// A log with its text.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Log {
    pub name: String,
    pub text: String,
    /// False if it may come from another PC, for example on a stick.
    pub is_from_here: bool,
    /// Shown in `<summary>` when the log comes from an older start rather than the current boot.
    pub older_boot_note: Option<String>,
}

/// Formats a local date label for an older log without pulling in a date crate.
pub fn older_log_label(date: (u16, u16, u16)) -> String {
    let (year, m, d) = date;
    if year == 0 || m == 0 || d == 0 {
        return "older start, not current boot".into();
    }
    format!("{year:04}-{m:02}-{d:02}, older start, not current boot")
}

pub fn short_card(name: &str) -> String {
    name.replace("NVIDIA ", "").replace("GeForce ", "")
}

/// The log that says why. `version` is the one that failed, if it is not the one of the newest log.
pub fn find_log<'a>(logs: &'a [RunLogCandidate], version: Option<&str>) -> Option<&'a RunLogCandidate> {
    let fits = |l: &&RunLogCandidate| !l.menu_action_only && version.is_none_or(|v| l.version.as_deref() == Some(v));
    let newest = logs.iter().find(|l| fits(l))?;
    let mut others = logs.iter().filter(|l| fits(l) && !l.dxe_auto_disabled);
    let better = if newest.dxe_auto_disabled {
        // The start that switched the unlock off says nothing about the reason, the one before it does. It may
        // well have unlocked the card, because what counts is that the start of Windows was not finished.
        others.find(|l| l.version == newest.version)
    } else if version.is_some() {
        others.find(|l| !l.unlock_ok)
    } else {
        None
    };
    better.or(Some(newest))
}

/// A log on a drive in this PC is from here. One on a stick only if it has the same card and is from this start.
pub fn is_from_here(log: &RunLogCandidate, cards: &[(String, Option<u16>)]) -> bool {
    let same = log.cards.iter().any(|id| cards.iter().any(|(_, own)| *own == Some(*id)));
    log.internal || log.from_current_boot && same
}

fn encode(text: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-_.~".contains(&b);
    text.bytes().map(|b| if plain(b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Card and board for the title, for example "RTX 4090, MSI MEG X570 ACE".
fn subject(facts: &Facts, with_board: bool) -> String {
    let cards = facts.cards.iter().map(|(name, _)| short_card(name)).collect::<Vec<_>>().join(" + ");
    // The model number in brackets stays in the text.
    let board = facts.board.split(" (").next().unwrap_or_default();
    [cards.as_str(), board].into_iter().filter(|t| !t.is_empty()).take(if with_board { 2 } else { 1 }).collect::<Vec<_>>().join(", ")
}

/// Aligned lines. Empty values are left out.
fn table(rows: &[(&str, String)]) -> String {
    rows.iter().filter(|(_, value)| !value.is_empty()).map(|(name, value)| format!("{:<13}{value}\n", format!("{name}:"))).collect()
}

pub fn power_diagnostics(
    protected: Option<bool>, count: usize, ac: Option<u32>,
    adapters: &[gpu_unlock::tweak::AdapterGuard], devices: &[gpu_unlock::win32::GpuDevicePowerSummary],
) -> String {
    let value = |v: Option<u32>| v.map_or("unknown".into(), |n| n.to_string());
    let protected = protected.map_or("unknown".into(), |b| b.to_string());
    let mut out = format!(", root_port_d3cold_protected={protected}, root_port_count={count}, AC ASPM={}", value(ac));
    for (i, a) in adapters.iter().enumerate() {
        let id = a.device_id.map_or("?".into(), |id| format!("{id:04X}"));
        out += &format!(", GPU {} ({id}) RMDisableRtd3={} EnableRuntimePowerManagement={}",
            i+1, value(a.rm_disable_rtd3), value(a.enable_runtime_power_management));
    }
    for p in devices {
        out += &format!(", {} {} / root port {}", p.gpu_display_name(), p.gpu_power.as_ref().map_or("unknown",|d|d.current_state.as_str()),
            p.root_port_power.as_ref().map_or("unknown",|d|d.current_state.as_str()));
    }
    if devices.is_empty() { out += ", GPU power unknown"; }
    out
}

fn about_pc(facts: &Facts, from_here: bool) -> String {
    let mut out = String::new();
    for (name, id) in facts.cards.iter().filter(|_| from_here) {
        let id = id.map(|id| format!(" (10DE:{id:04X})")).unwrap_or_default();
        out += &table(&[("Card", format!("{name}{id}"))]);
    }
    if !from_here {
        return out;
    }
    let on = |on: bool| if on { "on" } else { "off" };
    let mut secure = facts.secure_boot.map_or("Secure Boot unknown".into(), |s| format!("Secure Boot {}", on(s)));
    if let Some(added) = facts.key_added.filter(|_| facts.secure_boot == Some(true)) {
        secure += if added { " (unlock key in db)" } else { " (unlock key NOT in db)" };
    }
    let fast = if facts.fast_boot { "Fast Boot probably on" } else { "no sign of Fast Boot" };
    let mut settings = format!("{secure}, {fast}");
    if facts.laptop {
        settings += ", laptop";
    }
    if let Some(awake) = facts.awake {
        settings += if awake { ", awake on" } else { ", awake off" };
    }
    if facts.hybrid {
        settings += ", display on other GPU";
    }
    if facts.fast_startup {
        settings += ", Fast Startup";
    }
    if facts.slept {
        settings += ", slept since the start";
    }
    if let Some(stick) = facts.from_stick {
        settings += if stick { ", started from USB stick" } else { ", started from this PC" };
    }
    out + &table(&[
        ("Mainboard", facts.board.clone()),
        ("BIOS", facts.bios.clone()),
        ("Windows", facts.windows.clone()),
        ("Driver", facts.driver.clone()),
        ("Settings", settings),
    ])
}

/// A path in a message can name the user, no matter how the program that wrote it spells the folder.
fn without_name(message: &str) -> String {
    let lower = message.to_ascii_lowercase();
    let slash = ['\\', '/'];
    let mut out = String::new();
    let mut done = 0;
    for (i, _) in lower.char_indices() {
        let Some(folder) = ["users", "benutzer"].into_iter().find(|f| lower[i..].starts_with(f)) else { continue };
        let after = &message[i + folder.len()..];
        let name = after.trim_start_matches(slash);
        if i < done || (i != 0 && !message[..i].ends_with(slash) && !message[..i].ends_with([' ', '"', '\'', '(', ':', '='])) || name.len() == after.len() {
            continue;
        }
        let start = message.len() - name.len();
        out += &message[done..start];
        out += "...";
        done = name.find(slash).map_or(message.len(), |end| start + end);
    }
    out + &message[done..]
}

fn block(text: &str) -> String {
    format!("```text\n{}\n```\n", text.trim_end().replace("```", "'''"))
}

/// The start and the end of a long log, because the reason is usually at the end.
fn shorten(text: &str) -> String {
    let count = text.chars().count();
    if count <= LOG_LIMIT {
        return text.into();
    }
    let start: String = text.chars().take(LOG_LIMIT / 3).collect();
    let end: String = text.chars().skip(count - LOG_LIMIT * 2 / 3).collect();
    format!("{start}\n\n[... {} characters left out ...]\n\n{end}", count - LOG_LIMIT / 3 - LOG_LIMIT * 2 / 3)
}

fn log_part(title: &str, log: Option<&Log>) -> String {
    let Some(log) = log else { return "No log was found.\n".into() };
    let label = match &log.older_boot_note {
        Some(note) if !note.is_empty() => format!("{} — {note}", log.name),
        _ => log.name.clone(),
    };
    format!("<details><summary>{title} ({label})</summary>\n\n{}\n</details>\n", block(&shorten(&without_name(&log.text))))
}

/// What a problem report is about.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct About {
    pub version: String,
    /// The error number, or empty.
    pub why: String,
    /// This version has unlocked the card at this start.
    pub unlocked: bool,
    /// The speed test has shown that, so it is certain even after sleep mode.
    pub measured: bool,
    /// Boot result code of this start (e.g. `UNLOCKED`, `UNKNOWN`, `NOT_UNLOCKED`).
    pub boot: String,
    /// Compact speed-test readout (e.g. `31.4 TFLOPS, 49%, stock`).
    pub speed: String,
}

/// Compact speed-test summary for problem reports (`refs #102`).
pub fn speed_summary(speed: &SpeedReport) -> Option<String> {
    if !speed.ok || speed.gpus.is_empty() {
        return None;
    }
    let parts: Vec<String> = speed
        .gpus
        .iter()
        .map(|g| {
            let v = g.matmul_tflops.map(|v|format!("{v:.1} TFLOPS")).unwrap_or_else(|| "matrix speed unavailable".into());
            let pct = g.percent_of_peak.map(|p| format!(", {p:.0}%")).unwrap_or_default();
            let verdict = g.verdict.to_ascii_lowercase();
            let tail = if verdict.is_empty() { String::new() } else { format!(", {verdict}") };
            if speed.gpus.len() > 1 {
                format!("{v}{pct}{tail} ({}, PCI {})", short_card(&g.name),g.pci_bus)
            } else {
                format!("{v}{pct}{tail}")
            }
        })
        .collect();
    Some(parts.join(" + "))
}

/// `message`: what the setup in Windows said.
pub fn problem(facts: &Facts, about: &About, message: Option<&str>, worked: Option<&Worked>, log: Option<&Log>) -> Report {
    let from_here = log.is_none_or(|l| l.is_from_here);
    let (version, why) = (about.version.as_str(), about.why.as_str());
    let is_setup_failure = message.is_some();
    let works = worked.filter(|_| !is_setup_failure).map(|w| format!(", {} works", w.version)).unwrap_or_default();
    let subject = if from_here { format!(": {}", subject(facts, true)) } else { String::new() };
    let slept = if about.measured { "not unlocked after sleep" } else { "status unknown after sleep" };
    let what = if is_setup_failure {
        "setup failed"
    } else if facts.menu.is_some() {
        "menu did not open"
    } else if !from_here || about.unlocked {
        "problem report"
    } else if why == "E12" {
        "status unknown"
    } else if why == "E13" {
        slept
    } else {
        "did not unlock"
    };
    let title = format!("{version} {what}{works}{subject}");
    let err_suffix = if why.is_empty() { String::new() } else { format!(", error {why}") };
    let status = if is_setup_failure {
        format!("setup failed{err_suffix}")
    } else if !from_here {
        // The state and the error number are those of this PC and say nothing about the other one.
        "see the log, it may be from another PC".into()
    } else if about.unlocked {
        format!("unlocked{err_suffix}")
    } else if why == "E12" {
        format!("status unknown{err_suffix}")
    } else if why == "E13" {
        format!("{slept}{err_suffix}")
    } else {
        format!("not unlocked{err_suffix}")
    };
    let mut results = vec![(version, status)];
    if let Some(w) = worked {
        let (y, m, d) = w.date;
        results.push((&w.version, format!("worked here on {y}-{m:02}-{d:02}")));
    }
    let mut text = about_pc(facts, from_here);
    if !text.is_empty() {
        text += "\n";
    }
    text += &table(&results);
    if from_here && !is_setup_failure && facts.menu.is_none() {
        let boot = (why == "E11" && !about.boot.is_empty()).then(|| format!("boot {}", about.boot));
        let speed = (!about.speed.is_empty()).then(|| about.speed.clone());
        let parts: Vec<String> = [boot, speed].into_iter().flatten().collect();
        if !parts.is_empty() {
            text += &table(&[("Check", parts.join(", "))]);
        }
    }
    if let Some(menu) = &facts.menu {
        let encrypted = match menu.encrypted {
            Some(true) => "encrypted with BitLocker, the BIOS cannot read it",
            Some(false) => "not encrypted",
            None => "not known if it is encrypted",
        };
        text += &table(&[
            ("Menu", format!("did not open at {} start(s)", menu.starts)),
            ("Boot entry", menu.entry.clone()),
            ("GPU_UNLOCK", encrypted.into()),
        ]);
    } else if from_here && (facts.boot_entry.is_some() || facts.partition_encrypted.is_some()) {
        let encrypted = match facts.partition_encrypted {
            Some(true) => "encrypted with BitLocker, the BIOS cannot read it".into(),
            Some(false) => "not encrypted".into(),
            None => String::new(),
        };
        text += &table(&[
            ("Boot entry", facts.boot_entry.clone().unwrap_or_default()),
            ("GPU_UNLOCK", encrypted),
        ]);
    }
    if let Some(message) = message {
        text += &format!("\nMessage in Windows: {}\n", without_name(message));
    }
    let mut body = String::new();
    if facts.menu.is_some() && log.is_none() {
        body += "No log, because the unlock menu did not start.\n\n";
    } else if facts.menu.is_some() {
        body += "A log was still found on this PC (possibly from an interrupted start before the menu finished).\n\n";
    } else if log.is_none() {
        body += &format!("{}\n", log_part("", None));
    }
    if !from_here {
        body += "**Which card and which mainboard does that PC have?** (please write it here)\n\n\n";
    }
    body += "**What did you see on the screen?** (please write one sentence here)\n\n";
    let says = log.and_then(|l| key_line(&l.text)).unwrap_or_default();
    let edges = log.map(|l| graph_edges(&l.text)).unwrap_or_default();
    let log_note = log
        .map(|l| {
            let when = if l.older_boot_note.is_some() { "older start" } else { "current boot" };
            format!("Log: {} ({when}) - press Ctrl+V below.", l.name)
        })
        .unwrap_or_default();
    let pasted = log.map(|l| {
        let heading = if !from_here {
            "Log, maybe from another PC"
        } else if facts.menu.is_some() || l.older_boot_note.is_some() {
            "Log found on this PC"
        } else if about.unlocked || matches!(why, "E11" | "E13") {
            "Log of this start"
        } else {
            "Log of the failed start"
        };
        log_part(heading, Some(l))
    });
    let text = |details: &str, key_line: &str| {
        // An older start says nothing about this one.
        let whose = if log.is_some_and(|l| l.older_boot_note.is_some()) { "Older log" } else { "Log says" };
        let more = table(&[(DETAILS, details.into()), (whose, key_line.into())]);
        format!("{}\n{body}", block(&(text.clone() + &more)))
    };
    let details = if from_here { facts.diagnostics.as_str() } else { "" };
    issue(&title, &Draft { text: Some(&text), details, key_line: &says, edges: &edges, note: &log_note, log: &pasted.unwrap_or_default() })
}

/// One-click card-info report for an unsupported GPU (#54, #65), requiring no terminal commands.
pub fn support_request(facts: &Facts, speed: Option<&SpeedReport>, version: &str) -> Report {
    let title_cards = facts
        .cards
        .iter()
        .map(|(name, id)| match id {
            Some(id) => format!("{} (10DE:{id:04X})", short_card(name)),
            None => short_card(name),
        })
        .collect::<Vec<_>>()
        .join(" + ");
    let title = if title_cards.is_empty() {
        "Request support: unsupported NVIDIA GPU".into()
    } else {
        format!("Request support: {title_cards}")
    };
    let mut text = about_pc(facts, true);
    for (i, detail) in facts.card_details.iter().enumerate().filter(|(_, d)| !d.is_empty()) {
        let label = if facts.card_details.len() > 1 { format!("Card {} info", i + 1) } else { "Card info".into() };
        text += &table(&[(&label, detail.clone())]);
    }
    text += &table(&[("Version", version.into())]);
    if let Some(speed) = speed.filter(|s| !s.ok || s.gpus.is_empty()) {
        let reason = speed.error.as_deref().map_or("no result".into(), without_name);
        text += &table(&[("Stock speed", format!("not measured ({reason})"))]);
    } else if let Some(speed) = speed {
        let values: Vec<String> = speed
            .gpus
            .iter()
            .map(|g| {
            let v = g.matmul_tflops.map(|v|format!("{v:.1} TFLOPS")).unwrap_or_else(|| gpu_unlock::verify::speed_text(g,"en"));
            if speed.gpus.len() > 1 { format!("{v} ({}, PCI {})", short_card(&g.name),g.pci_bus) } else { v }
            })
            .collect();
        text += &table(&[("Stock speed", values.join(" + "))]);
    }
    let text = |details: &str, _: &str| {
        let more = table(&[(DETAILS, details.into())]);
        format!("{}\n**Would you like to test an experimental build for this card?** (yes/no)\n\n", block(&(text.clone() + &more)))
    };
    issue(&title, &Draft { text: Some(&text), details: &facts.diagnostics, ..Draft::default() })
}

/// Extracts `XXXXXXXX` from a Plug and Play ID like `PCI\VEN_10DE&DEV_1F14&SUBSYS_09E21028&REV_A1`.
pub fn extract_subsys(matching_id: &str) -> Option<String> {
    let up = matching_id.to_ascii_uppercase();
    let rest = up.split_once("SUBSYS_")?.1;
    let hex: String = rest.chars().take(8).collect();
    (hex.len() == 8 && hex.chars().all(|c| c.is_ascii_hexdigit())).then_some(hex)
}

/// `ran`: the version in the log of this start, and if there is such a log. Without it `log` is the newest one.
pub fn result(facts: &Facts, speed: &SpeedReport, before: Option<f64>, ran: (&str, bool), log: Option<&Log>) -> Report {
    let comparable = speed.gpus.iter().all(|g| g.matmul_tflops.is_some() && !g.busy);
    let now: Vec<String> = speed.gpus.iter().map(|g| if comparable { format!("{:.0}",g.matmul_tflops.unwrap()) }
        else { gpu_unlock::verify::speed_text(g,"en") }).collect();
    let before = before.filter(|_| comparable && speed.gpus.len() == 1).map(|b| format!("{b:.0}"));
    let unit = if comparable { " TFLOPS" } else { "" };
    let change = before.as_ref().map(|b| format!("{b} -> ")).unwrap_or_default();
    let title = format!("{}: {change}{}{unit}", subject(facts, true), now.join(" + "));
    let way = if facts.on_pc { "without USB stick" } else { "with USB stick" };
    // The log knows best what ran, for example from a stick.
    let version = [ran.0, &facts.version, "version not found"].into_iter().find(|v| !v.is_empty()).unwrap_or_default();
    let version = format!("{version}, {way}");
    let mut text = about_pc(facts, true) + &table(&[("Version", version), (DETAILS, facts.diagnostics.clone())]) + "\n";
    text += &table(&[("Before", before.map(|b| format!("{b} TFLOPS")).unwrap_or_default())]);
    for (gpu, value) in speed.gpus.iter().zip(&now) {
        let name = if speed.gpus.len() > 1 { format!(" ({})", short_card(&gpu.name)) } else { String::new() };
        text += &table(&[("Now", format!("{value}{unit}{name}"))]);
    }
    let body = format!("{}\n{}\n", block(&text), log_part(if ran.1 { "Log of this start" } else { "No log of this start, this is the newest one" }, log));
    // GitHub only promises for issues that it takes over a text from the address.
    let url = address("discussions/new?category=show-and-tell&title=", &title);
    Report { url, body: body.clone(), filled_in: false, whole: body }
}

/// For example "MSI MEG X570 ACE (MS-7C35)". `maker` is the short name if it is a known one.
pub fn board_name(maker: &str, raw_maker: &str, product: &str) -> String {
    let maker = if maker.is_empty() { raw_maker.trim() } else { maker };
    let product = product.trim();
    if product.to_ascii_uppercase().starts_with(&maker.to_ascii_uppercase()) { product.into() } else { format!("{maker} {product}").trim().into() }
}

/// The date of the BIOS is in the American order in the registry.
pub fn bios_name(version: &str, date: &str) -> String {
    match date.split('/').collect::<Vec<_>>()[..] {
        [month, day, year] => format!("{} ({year}-{month}-{day})", version.trim()),
        _ => version.trim().into(),
    }
}

/// Windows 11 still calls itself Windows 10 in the registry.
pub fn windows_name(product: &str, release: &str, build: &str) -> String {
    let product = if build.parse::<u32>().is_ok_and(|b| b >= 22_000) { product.replace("Windows 10", "Windows 11") } else { product.into() };
    format!("{product} {release} ({build})").replace("  ", " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::tests::speed;

    fn facts() -> Facts {
        Facts {
            cards: vec![("NVIDIA GeForce RTX 4090".into(), Some(0x2684))],
            card_details: Vec::new(),
            board: "MSI MEG X570 ACE (MS-7C35)".into(),
            bios: "1.S3 (2026-08-18)".into(),
            windows: "Windows 10 Pro 22H2 (19045)".into(),
            driver: "610.47".into(),
            secure_boot: Some(true),
            key_added: None,
            fast_boot: false,
            version: "v3.0.0".into(),
            on_pc: true,
            menu: None,
            boot_entry: None,
            partition_encrypted: None,
            laptop: false,
            awake: None,
            hybrid: false,
            fast_startup: false,
            slept: false,
            from_stick: None,
            diagnostics: String::new(),
        }
    }

    /// The page as the user sees it after pasting.
    fn page(r: &Report) -> String {
        let Some((_, body)) = r.url.split_once("&body=") else { return r.body.clone() };
        let mut bytes = Vec::new();
        let mut rest = body.as_bytes();
        while let [first, tail @ ..] = rest {
            let (byte, skip) = match first {
                b'%' => (u8::from_str_radix(std::str::from_utf8(&tail[..2]).unwrap(), 16).unwrap(), 2),
                b'+' => (b' ', 0),
                other => (*other, 0),
            };
            bytes.push(byte);
            rest = &tail[skip..];
        }
        String::from_utf8(bytes).unwrap() + &r.body
    }

    fn about(version: &str, why: &str) -> About {
        About { version: version.into(), why: why.into(), ..About::default() }
    }

    fn log(text: &str) -> Log {
        Log { name: "RUN0042.TXT".into(), text: text.into(), is_from_here: true, older_boot_note: None }
    }

    #[test]
    fn a_problem_has_everything_i_would_ask_for() {
        let worked = Worked { version: "v2.6.0".into(), date: (2026, 12, 21) };
        let r = problem(&facts(), &about("v3.0.0", "E02"), None, Some(&worked), Some(&log("=== log ===\n```\nend")));
        let title = "v3.0.0%20did%20not%20unlock%2C%20v2.6.0%20works%3A%20RTX%204090%2C%20MSI%20MEG%20X570%20ACE";
        assert!(r.url.starts_with(&format!("{PROJECT}/issues/new?title={title}&body=")) && r.filled_in);
        // Only the log has to be pasted, everything else is on the page already (#55, #60, #75).
        assert!(r.body.starts_with("\n\n<details><summary>Log of the failed start (RUN0042.TXT)"), "{}", r.body);
        let whole = page(&r);
        for part in ["Card:        NVIDIA GeForce RTX 4090 (10DE:2684)", "Mainboard:   MSI MEG X570 ACE (MS-7C35)", "Secure Boot on", "v3.0.0:      not unlocked, error E02", "v2.6.0:      worked here on 2026-12-21", "Log: RUN0042.TXT (current boot) - press Ctrl+V below.", "RUN0042.TXT", "=== log ==="] {
            assert!(whole.contains(part), "{part}\n{whole}");
        }
        // After the way back: the older version runs and has unlocked the card, but the report is about the newer one.
        let back = problem(&facts(), &about("v3.0.3", ""), None, Some(&worked), Some(&Log { older_boot_note: Some("2026-12-20".into()), ..log("x") }));
        assert!(back.url.contains("title=v3.0.3%20did%20not%20unlock%2C%20v2.6.0%20works"), "{}", back.url);
        assert!(page(&back).contains("v3.0.3:      not unlocked\n") && page(&back).contains("Log found on this PC (RUN0042.TXT"), "{}", page(&back));
        // Only the two blocks, the log cannot end one.
        assert_eq!(whole.matches("```").count(), 4);
        assert!(!whole.contains("Which card"));
        let without_log = |m: &str| problem(&facts(), &about("v3.0.0", ""), Some(m), None, None);
        assert!(without_log("x").body.is_empty() && page(&without_log("x")).contains("No log was found."));
        let message = |m: &str| page(&without_log(m));
        assert!(message("disk full").contains("Message in Windows: disk full"));
        assert!(message(r"Cannot read C:\Users\Kim Lee\Downloads\a.efi (5).").contains(r"Cannot read C:\Users\...\Downloads\a.efi (5)."));
        assert!(!message(r"Cannot open C:\Users\Kim").contains("Kim"));
        // Python, Git and Windows itself write the same folder in other ways.
        for (written, short) in [
            (r"c:\users\Kim Lee\a.efi", r"c:\users\...\a.efi"),
            ("C:/Users/Kim.Lee/a.efi", "C:/Users/.../a.efi"),
            (r"C:\\Users\\Kim-Lee\\a.efi", r"C:\\Users\\...\\a.efi"),
            (r"\\?\C:\USERS\Kim\a.efi and /users/Kim/b", r"\\?\C:\USERS\...\a.efi and /users/.../b"),
            (r"C:\Üsers\ü\Users\Kïm", r"C:\Üsers\ü\Users\..."),
            (r"Users\Kim\log.txt", r"Users\...\log.txt"),
            (r"Pfad: Benutzer\Kim\log.txt", r"Pfad: Benutzer\...\log.txt"),
            ("2 users found, see D:\\Users", "2 users found, see D:\\Users"),
        ] {
            assert_eq!(without_name(written), short);
        }
    }

    /// Issue #51: the menu never started, so there is no log that could say why.
    #[test]
    fn a_menu_that_did_not_open_is_explained_without_a_log() {
        let menu = |encrypted| MissedMenu { starts: 2, entry: "Boot0007 is number 4 of 4 in BootOrder, BootNext is used up".into(), encrypted };
        let of = |encrypted| problem(&Facts { menu: Some(menu(encrypted)), ..facts() }, &about("v3.0.2", "E17"), None, None, None);
        let r = of(Some(true));
        assert!(r.url.contains("title=v3.0.2%20menu%20did%20not%20open%3A%20RTX%204090"), "{}", r.url);
        assert!(r.body.is_empty() && r.filled_in);
        let whole = page(&r);
        for part in ["v3.0.2:      not unlocked, error E17", "Menu:        did not open at 2 start(s)", "Boot entry:  Boot0007 is number 4 of 4", "GPU_UNLOCK:  encrypted with BitLocker", "No log, because the unlock menu did not start."] {
            assert!(whole.contains(part), "{part}\n{whole}");
        }
        assert!(page(&of(Some(false))).contains("GPU_UNLOCK:  not encrypted") && page(&of(None)).contains("not known if it is encrypted"));
        // Issue #83: if GpuUnlock.efi flashed and exited before deleting AUTOINST.FLG, keep the found log on E17.
        let found = problem(&Facts { menu: Some(menu(Some(false))), ..facts() }, &about("v3.0.2", "E17"), None, None, Some(&log("booted briefly")));
        let found_body = page(&found);
        assert!(found_body.contains("Log found on this PC (RUN0042.TXT)") && found_body.contains("booted briefly") && !found_body.contains("No log, because"));
    }

    #[test]
    fn a_log_from_another_pc_does_not_get_the_board_of_this_one() {
        let other = Log { is_from_here: false, ..log("x") };
        let r = problem(&facts(), &about("v3.0.0", "E02"), None, None, Some(&other));
        let whole = page(&r);
        assert!(!whole.contains("X570") && !whole.contains("4090") && !r.url.contains("X570"));
        assert!(whole.contains("Which card and which mainboard"));
        // The error number, the boot entry and the partition are those of this PC too.
        let here = Facts { boot_entry: Some("Boot0001".into()), partition_encrypted: Some(false), ..facts() };
        for why in ["E02", "E12", "E13"] {
            let r = problem(&here, &about("v3.0.0", why), None, None, Some(&other));
            let whole = page(&r);
            assert!(whole.contains("v3.0.0:      see the log") && whole.contains("Log, maybe from another PC (RUN0042.TXT)"), "{whole}");
            assert!(!whole.contains(why) && !whole.contains("Boot0001") && !whole.contains("GPU_UNLOCK") && !r.url.contains("unlock%3A"), "{whole}");
        }

        let cards = facts().cards;
        let found = |internal, from_current_boot, id| {
            is_from_here(&RunLogCandidate { internal, from_current_boot, cards: vec![id], ..RunLogCandidate::default() }, &cards)
        };
        assert!(found(true, false, 0x1111) && found(false, true, 0x2684));
        assert!(!found(false, true, 0x2204) && !found(false, false, 0x2684));
    }

    #[test]
    fn the_right_log_is_taken() {
        let entry = |name: &str, version: &str, ok: bool, off: bool| RunLogCandidate {
            name: name.into(),
            version: Some(version.into()),
            unlock_ok: ok,
            dxe_auto_disabled: off,
            ..RunLogCandidate::default()
        };
        let logs = [entry("5", "v2.6.0", true, false), entry("4", "v3.0.0", false, true), entry("3", "v3.0.0", false, false), entry("2", "v2.6.0", true, false)];
        let name = |logs, version| find_log(logs, version).map(|l| l.name.as_str());
        assert_eq!(name(&logs[2..], None), Some("3"));
        // The start before the unlock has switched itself off shows the reason.
        assert_eq!(name(&logs[1..], None), Some("3"));
        // What counts for that are starts of Windows that were not finished, the card was unlocked in them.
        // A failed start of another version from before has nothing to do with it (E08 after the way back).
        let counted = [entry("9", "v2.6.0", false, true), entry("8", "v2.6.0", true, false), entry("7", "v2.6.0", true, false), entry("3", "v3.0.0", false, false)];
        assert_eq!(name(&counted, None), Some("8"));
        let without = [counted[0].clone(), counted[3].clone()];
        assert_eq!(name(&without, None), Some("9"));
        assert_eq!(name(&counted, Some("v2.6.0")), Some("8"));
        // With the older version in use, the log of the newer one counts.
        assert_eq!(name(&logs, Some("v3.0.0")), Some("3"));
        assert_eq!(name(&logs[..1], Some("v3.0.0")), None);
        // Standalone [I]/[R] logs never represent a failed unlock start (#56).
        let install = RunLogCandidate { name: "6".into(), version: Some("v3.0.0".into()), menu_action_only: true, ..RunLogCandidate::default() };
        let with_install = [install.clone(), entry("3", "v3.0.0", false, false)];
        assert_eq!(name(&with_install, None), Some("3"));
        assert_eq!(name(&[install], None), None);
    }

    #[test]
    fn a_result_shows_before_and_now() {
        let r = result(&facts(), &speed(245.2, "UNLOCKED"), Some(149.0), ("v3.0.0", true), Some(&log("ok")));
        assert!(r.url.ends_with("title=RTX%204090%2C%20MSI%20MEG%20X570%20ACE%3A%20149%20-%3E%20245%20TFLOPS"), "{}", r.url);
        for part in ["Version:     v3.0.0, without USB stick", "Before:      149 TFLOPS", "Now:         245 TFLOPS", "Log of this start (RUN0042.TXT)"] {
            assert!(r.body.contains(part), "{part}\n{}", r.body);
        }
        // From a stick, so this PC has no files of the unlock (discussion 62).
        let stick = Facts { version: String::new(), on_pc: false, ..facts() };
        let of = |ran, log: Option<&Log>| result(&stick, &speed(47.0, "UNLOCKED"), None, ran, log).body;
        assert!(of(("v3.0.2", true), Some(&log("ok"))).contains("Version:     v3.0.2, with USB stick"));
        let older = of(("", false), Some(&log("ok")));
        assert!(older.contains("Version:     version not found, with USB stick") && older.contains("No log of this start, this is the newest one (RUN0042.TXT)"));
        assert!(of(("", false), None).contains("No log was found."));
        let mut two = speed(75.0, "UNLOCKED");
        two.gpus.push(two.gpus[0].clone());
        assert!(result(&facts(), &two, Some(149.0), ("", false), None).url.ends_with("75%20%2B%2075%20TFLOPS"));
    }

    #[test]
    fn a_very_long_log_still_fits_on_github() {
        let text = format!("start{}end", "ü".repeat(200_000));
        let body = page(&problem(&facts(), &about("v3.0.0", "E02"), None, None, Some(&log(&text))));
        assert!(body.chars().count() < 60_000 && body.contains("start") && body.contains("üend\n"));
    }

    /// A board and a card can have any name. The page has to open anyway, and the text has the whole name.
    #[test]
    fn a_long_title_never_makes_the_address_too_long() {
        for length in [1, 40, 150, 400, 5_000] {
            let long = Facts { board: "Ü".repeat(length), cards: vec![("NVIDIA GeForce RTX 4090".into(), Some(0x2684)); 1 + length / 40], ..facts() };
            let long = Facts { card_details: Vec::new(), ..long };
            let reports = [
                problem(&long, &about("v3.0.2", "E14"), None, None, Some(&log("end of the log"))),
                support_request(&long, None, "v3.0.2"),
                result(&long, &speed(245.2, "UNLOCKED"), Some(149.0), ("v3.0.2", true), Some(&log("ok"))),
            ];
            for r in reports {
                assert!(r.url.len() <= ADDRESS_LIMIT, "{length}: {}", r.url.len());
                assert!(r.url.contains("title=") && !r.url.ends_with('%') && r.whole.contains(&long.board));
                assert!(r.filled_in || r.body == r.whole);
                // Only a title that is really too long loses its end.
                assert!(if length == 1 { !r.url.contains("...") } else { length < 5_000 || r.url.contains("...") }, "{length}: {}", r.url);
            }
        }
        assert_eq!(address("issues/new?title=", "RTX 4090"), format!("{PROJECT}/issues/new?title=RTX%204090"));
    }

    /// Windows does not open a longer address, and then the user would see nothing at all.
    #[test]
    fn a_text_that_is_too_long_for_an_address_is_pasted_as_a_whole() {
        let of = |length: usize| problem(&facts(), &about("v3.0.2", "E14"), Some(&"ü".repeat(length)), None, Some(&log("end of the log")));
        assert!((1..400).all(|length| of(length).url.len() <= ADDRESS_LIMIT));
        // The longest usual report still fits: two cards, an older version and a menu that did not open.
        let two = Facts {
            cards: vec![("NVIDIA GeForce RTX 2080 Ti".into(), Some(0x1E07)); 2],
            board: "ASUSTeK ROG CROSSHAIR X670E EXTREME (Rev 1.xx)".into(),
            menu: Some(MissedMenu { starts: 3, entry: "0004, on the list, next start: no".into(), encrypted: Some(true) }),
            ..facts()
        };
        let worked = Worked { version: "v2.6.0".into(), date: (2026, 12, 21) };
        let long = problem(&two, &about("v3.0.2", "E17"), None, Some(&worked), None);
        assert!(long.filled_in, "{}", long.body.len());
        let r = of(400);
        assert!(!r.filled_in && !r.url.contains("&body="));
        for part in ["Mainboard:   MSI", "What did you see on the screen?", "end of the log"] {
            assert!(r.body.contains(part), "{part}\n{}", r.body);
        }
    }

    #[test]
    fn names_are_easy_to_read() {
        assert_eq!(board_name("MSI", "Micro-Star International Co., Ltd.", "MEG X570 ACE (MS-7C35)"), "MSI MEG X570 ACE (MS-7C35)");
        assert_eq!(board_name("", "Shphere Tech", "X1"), "Shphere Tech X1");
        assert_eq!(board_name("ASUS", "ASUSTeK COMPUTER INC.", "ASUS TUF"), "ASUS TUF");
        assert_eq!((bios_name("1.S3", "08/18/2026"), bios_name("F5", "")), ("1.S3 (2026-08-18)".into(), "F5".into()));
        assert_eq!(windows_name("Windows 10 Pro", "25H2", "26200"), "Windows 11 Pro 25H2 (26200)");
        assert_eq!(windows_name("Windows 10 Pro", "22H2", "19045"), "Windows 10 Pro 22H2 (19045)");
        assert_eq!(extract_subsys(r"PCI\VEN_10DE&DEV_1F14&SUBSYS_09E21028&REV_A1").as_deref(), Some("09E21028"));
        assert_eq!(extract_subsys(r"PCI\VEN_10DE&DEV_1F14"), None);
    }

    #[test]
    fn a_support_request_includes_card_details_and_stock_speed() {
        let mut f = facts();
        f.cards = vec![("NVIDIA GeForce RTX 2070 with Max-Q Design".into(), Some(0x1F14))];
        f.card_details = vec!["subsystem 09E21028, power limit 80 W, GSP off".into()];
        let r = support_request(&f, Some(&speed(28.4, "LOCKED")), "v3.0.2");
        assert!(r.url.contains("Request%20support%3A%20RTX%202070%20with%20Max-Q%20Design%20%2810DE%3A1F14%29"), "{}", r.url);
        assert!(r.body.is_empty() && r.filled_in);
        for part in ["10DE:1F14", "subsystem 09E21028, power limit 80 W, GSP off", "Version:     v3.0.2", "Stock speed: 28.4 TFLOPS"] {
            assert!(page(&r).contains(part), "{part}\n{}", page(&r));
        }
        // A test that did not work is not left out silently.
        let broken = SpeedReport { ok: false, gpus: Vec::new(), error: Some(r"Cannot start C:\Users\Kim\gpu-unlock.exe".into()) };
        let body = page(&support_request(&f, Some(&broken), "v3.0.2"));
        assert!(body.contains(r"Stock speed: not measured (Cannot start C:\Users\...\gpu-unlock.exe)"), "{body}");
    }

    #[test]
    fn non_e17_reports_keep_error_number_boot_entry_and_older_log_date() {
        let mut f = facts();
        f.boot_entry = Some("Boot0001 is number 3 of 3 in BootOrder, BootNext is used up".into());
        f.partition_encrypted = Some(false);
        let old_log = Log {
            name: "RUN0003.TXT".into(),
            older_boot_note: Some(older_log_label((2025, 12, 27))),
            ..log("old ok")
        };
        let r = problem(&f, &about("v3.0.2", "E10"), None, None, Some(&old_log));
        let body = page(&r);
        assert!(body.contains("v3.0.2:      not unlocked, error E10"), "{body}");
        assert!(body.contains("Boot entry:  Boot0001 is number 3 of 3"), "{body}");
        assert!(body.contains("GPU_UNLOCK:  not encrypted"), "{body}");
        assert!(body.contains("Log found on this PC (RUN0003.TXT — 2025-12-27, older start, not current boot)"), "{body}");
        assert_eq!(older_log_label((0, 0, 0)), "older start, not current boot");

        // Setup failure, unlocked report, E12 and E13 must not claim "not unlocked".
        let setup_err = page(&problem(&f, &about("v3.0.2", "E14"), Some("disk full"), None, None));
        assert!(setup_err.contains("setup failed") && setup_err.contains("error E14") && !setup_err.contains("not unlocked"), "{setup_err}");
        let ok_r = problem(&facts(), &About { unlocked: true, ..about("v3.0.2", "") }, None, None, None);
        let ok_rep = page(&ok_r);
        assert!(ok_r.url.contains("problem%20report") && ok_rep.contains("v3.0.2:      unlocked") && !ok_rep.contains("not unlocked"), "{}\n{ok_rep}", ok_r.url);
        let e12 = page(&problem(&f, &about("v3.0.2", "E12"), None, None, None));
        assert!(e12.contains("status unknown, error E12") && !e12.contains("not unlocked"), "{e12}");
        let e13 = page(&problem(&f, &about("v3.0.2", "E13"), None, None, None));
        assert!(e13.contains("status unknown after sleep, error E13") && !e13.contains("not unlocked"), "{e13}");
        // The speed test has shown it after sleep mode.
        let slow = problem(&f, &About { measured: true, ..about("v3.0.2", "E13") }, None, None, None);
        assert!(slow.url.contains("v3.0.2%20not%20unlocked%20after%20sleep") && page(&slow).contains("v3.0.2:      not unlocked after sleep, error E13"), "{}", page(&slow));
        // The card was unlocked at that start, or it is only slow, so its log is not one of a failed start.
        for (why, heading) in [("E13", "Log of this start"), ("E11", "Log of this start"), ("E02", "Log of the failed start")] {
            assert!(page(&problem(&facts(), &about("v3.0.2", why), None, None, Some(&log("x")))).contains(heading), "{why}");
        }
    }

    #[test]
    fn laptop_details_survive_clipboard_fallback_and_missing_matrix_results() {
        let mut f = facts();
        f.laptop = true;
        let gpu = gpu_unlock::tweak::AdapterGuard {
            device_id:Some(0x25a0), rm_disable_rtd3:Some(1), enable_runtime_power_management:None,
        };
        let state = |v| {
            let mut raw = [0u8; 64];
            raw[0] = 64;
            raw[4] = v;
            gpu_unlock::win32::parse_cm_power_data(&raw)
        };
        let power = gpu_unlock::win32::GpuDevicePowerSummary {
            gpu_driver_subkey:"0001".into(), gpu_label:"RTX 3050 Ti Laptop".into(), gpu_instance_id:"private".into(),
            pci_device_id:Some(0x25a0), gpu_power:state(4), root_port_power:state(1),
            root_port_instance_id:None, root_port_desc:None,
        };
        f.diagnostics=power_diagnostics(Some(false),1,Some(2),&[gpu],&[power]);
        for item in ["root_port_d3cold_protected=false","root_port_count=1","AC ASPM=2","RMDisableRtd3=1",
                     "EnableRuntimePowerManagement=unknown","D3 / root port D0"] {
            assert!(f.diagnostics.contains(item),"{item}");
        }
        assert!(!f.diagnostics.contains("private"));
        let r = problem(&f,&about("v3.0.4","E11"),None,None,Some(&log("x")));
        assert!(page(&r).contains(&f.diagnostics) && r.url.len()<=ADDRESS_LIMIT && r.filled_in);
        let mut m=speed(100.0,"UNLOCKED");
        m.gpus[0].matmul_tflops=None;
        assert!(!speed_summary(&m).unwrap().contains("TFLOPS"));
        assert!(!result(&f,&m,Some(50.0),("v3.0.4",true),None).whole.contains("TFLOPS"));
        assert!(!support_request(&f,Some(&m),"v3.1.0").whole.contains("TFLOPS"));
    }

    #[test]
    fn e11_and_log_reminder_preserve_diagnostics_without_breaking_url_limits() {
        let mut f = facts();
        f.laptop = true;
        f.awake = Some(false);
        f.hybrid = true;
        f.fast_startup = true;
        f.slept = true;
        f.from_stick = Some(false);
        let mut measured = speed(31.4, "STOCK");
        measured.gpus[0].percent_of_peak = Some(50.0);
        let a = About {
            version: "v3.0.3".into(),
            why: "E11".into(),
            boot: "UNLOCKED".into(),
            speed: speed_summary(&measured).unwrap(),
            ..About::default()
        };
        let old = Log { older_boot_note: Some(older_log_label((2026, 12, 28))), ..log("ok") };
        let r = problem(&f, &a, None, None, Some(&old));
        assert!(r.filled_in && r.url.len() <= ADDRESS_LIMIT, "{}", r.url.len());
        let body = page(&r);
        for part in [
            "laptop, awake off, display on other GPU, Fast Startup",
            "Check:       boot UNLOCKED, 31.4 TFLOPS, 50%, stock",
            "Log: RUN0042.TXT (older start) - press Ctrl+V below.",
        ] {
            assert!(body.contains(part), "{part}\n{body}");
        }

        // awake=Some(true) prints "awake on".
        let mut f_on = f.clone();
        f_on.awake = Some(true);
        assert!(page(&problem(&f_on, &a, None, None, Some(&old))).contains("laptop, awake on, display on other GPU, Fast Startup"));

        // Another PC's log must never inherit this PC's laptop/awake/hybrid/Fast Startup/boot/speed details.
        let other = Log { is_from_here: false, ..log("x") };
        let other_body = page(&problem(&f, &a, None, None, Some(&other)));
        for forbidden in ["laptop", "awake", "display on other GPU", "Fast Startup", "UNLOCKED", "31.4 TFLOPS"] {
            assert!(!other_body.contains(forbidden), "{forbidden}\n{other_body}");
        }
        assert!(other_body.contains("Log: RUN0042.TXT (current boot) - press Ctrl+V below."), "{other_body}");

        // When the report must be pasted as a whole, the log is already attached so no Ctrl+V reminder appears.
        let long = problem(&f, &about("v3.0.3", "E14"), Some(&"ü".repeat(400)), None, Some(&log("end")));
        assert!(!long.filled_in && !long.body.contains("press Ctrl+V below"), "{}", long.body);

        // When only the reminder line would exceed ADDRESS_LIMIT, keep the URL filled without dropping the header.
        let base_note = "Log: RUN0042.TXT (current boot) - press Ctrl+V below.";
        let plain = |text: &str, note: &str, log: &str| issue("t", &Draft { text: Some(&|_: &str, _: &str| text.into()), note, log, ..Draft::default() });
        let base_len = plain("body", "", "").url.len();
        let pad = "a".repeat(ADDRESS_LIMIT.saturating_sub(base_len + 10));
        let tight = plain(&pad, base_note, "log");
        assert!(tight.filled_in && tight.url.len() <= ADDRESS_LIMIT && !tight.url.contains("Ctrl"), "{}", tight.url);

        // speed_summary formats multi-GPU results and skips failed or empty reports.
        let mut two = speed(75.0, "UNLOCKED");
        two.gpus[0].percent_of_peak = None;
        two.gpus.push(two.gpus[0].clone());
        assert_eq!(
            speed_summary(&two).as_deref(),
            Some("75.0 TFLOPS, unlocked (RTX 4090, PCI 1) + 75.0 TFLOPS, unlocked (RTX 4090, PCI 1)")
        );
        assert_eq!(speed_summary(&SpeedReport { ok: false, gpus: Vec::new(), error: Some("err".into()) }), None);
        assert_eq!(speed_summary(&SpeedReport::default()), None);
    }

    /// Usual reports of 3.0.4 with everything that the program knows about the power settings (#99, #119, #132).
    #[test]
    fn long_details_never_empty_the_page_and_the_reason_is_always_on_it() {
        let set = |board: &str, card: &str, id: u16, laptop: bool| Facts {
            cards: vec![(card.into(), Some(id))],
            board: board.into(),
            laptop,
            awake: laptop.then_some(false),
            windows: "Windows 11 Home 26H2 (26300)".into(),
            boot_entry: Some("Boot0001 is number 2 of 2 in BootOrder, BootNext is used up; DriverOrder: Driver0000 (1 total)".into()),
            partition_encrypted: Some(false),
            diagnostics: format!("Windows app v3.1.0, firmware target v3.1.0, since last successful boot: BIOS 1804 -> 1805, root_port_d3cold_protected=false, root_port_count=1, AC ASPM=0, GPU 1 ({id:04X}) RMDisableRtd3=unknown EnableRuntimePowerManagement=unknown, {card} D0 / root port D0"),
            ..facts()
        };
        let stopped = "=== Universal Multi-Gen GPU Unlock v3.1.0 (BOOTX64.EFI) ===\nPreflight failed at Gops(): 0x800000000000000e\nPreflight: status=0x800000000000000e graph=0\nSTOP: stage=preflight status=0x800000000000000e mutated=0 retained=0 fault=0\n";
        for (f, why) in [
            (set("MSI MS-1585", "NVIDIA GeForce RTX 4070 Laptop GPU", 0x2820, true), "E11"),
            (set("Gigabyte B450M DS3H-CF", "NVIDIA GeForce RTX 2060", 0x1F08, false), "E02"),
            (set("ASUS TUF GAMING X870-PLUS WIFI", "NVIDIA GeForce RTX 4090", 0x2684, false), "E12"),
        ] {
            let on_page = |r: &Report| page(&Report { body: String::new(), ..r.clone() });
            let r = problem(&f, &about("v3.1.0", why), None, None, Some(&log(stopped)));
            assert!(r.filled_in && r.url.len() <= ADDRESS_LIMIT, "{} {}", f.board, r.url.len());
            // Even if nobody presses Ctrl+V.
            for part in [f.board.as_str(), "Log says:    Preflight failed at Gops(): 0x800000000000000e | STOP: stage=preflight", "What did you see"] {
                assert!(on_page(&r).contains(part), "{part}\n{}", on_page(&r));
            }
            // The details come with the log, and the text for a browser that the user opens has them too.
            assert!(!on_page(&r).contains("RMDisableRtd3") && r.body.contains(&f.diagnostics) && r.whole.contains(&f.diagnostics));
            assert!(r.body.find("RMDisableRtd3") < r.body.find("<details>"));
            assert_eq!(page(&r).matches("RMDisableRtd3").count(), 1);
            // Without a log there is nothing to paste, so the page keeps what fits.
            let none = problem(&f, &about("v3.1.0", why), None, None, None);
            assert!(none.filled_in && none.body.is_empty() && none.url.len() <= ADDRESS_LIMIT);
            assert!(page(&none).contains("since last successful boot: BIOS 1804 -> 1805") && none.whole.contains(&f.diagnostics), "{}", page(&none));
            let asked = support_request(&f, Some(&speed(34.6, "LOCKED")), "v3.1.0");
            assert!(asked.filled_in && asked.body.is_empty() && page(&asked).contains("Stock speed: 34.6 TFLOPS"), "{}", page(&asked));
        }
        // The line of an older start does not pass for this one.
        let old = Log { older_boot_note: Some(older_log_label((2026, 12, 28))), ..log(stopped) };
        let r = page(&problem(&facts(), &about("v3.1.0", "E12"), None, None, Some(&old)));
        assert!(r.contains("Older log:   Preflight failed") && !r.contains("Log says:"), "{r}");
    }

    /// The ends of logs from the issues.
    #[test]
    fn the_line_that_says_why_comes_out_of_the_log() {
        let of = |text: &str| key_line(&format!("=== Universal Multi-Gen GPU Unlock v3.0.4 (BOOTX64.EFI) ===\n{text}\n")).unwrap();
        // #70
        assert_eq!(of("GuBootLoadWindows failed: matches=0 volume=0 s=0\nSTOP: stage=stage-windows-image status=0x800000000000000e mutated=0 retained=0 fault=0"),
            "GuBootLoadWindows failed: matches=0 volume=0 s=0 | STOP: stage=stage-windows-image status=0x800000000000000e mutated=0 retained=0 fault=0");
        // #121 and #135
        assert_eq!(of("Setup from Windows: stopped, legacy CSM video is active in the BIOS; nothing was changed\nOperator skipped: no GPU transaction, no driver release; stock Windows"),
            "Setup from Windows: stopped, legacy CSM video is active in the BIOS; nothing was changed");
        assert_eq!(of("Setup from Windows: stopped, no supported GPU found; nothing was installed\nOperator skipped: no GPU transaction, no driver release; stock Windows"),
            "Setup from Windows: stopped, no supported GPU found; nothing was installed");
        // #147: the line names the damaged file.
        assert_eq!(of("Asset check failed: gsp_ga10x.bin is damaged, reading it again\nAsset load failed: gsp_ga10x.bin (Ampere) is damaged and there is no intact copy\nSTOP: stage=assets status=0x800000000000001b mutated=0 retained=0 fault=0"),
            "Asset load failed: gsp_ga10x.bin (Ampere) is damaged and there is no intact copy | STOP: stage=assets status=0x800000000000001b mutated=0 retained=0 fault=0");
        // #119: the unlock itself worked.
        assert_eq!(of("DXE-DRIVER: TRANSACTION OK: 1 of 1 GPU(s) unlocked, hardware readbacks passed!\nDXE-DRIVER: Handing over"),
            "TRANSACTION OK: 1 of 1 GPU(s) unlocked, hardware readbacks passed!");
        // The stop counts, even if another card was unlocked before.
        assert!(of("TRANSACTION OK: 1 of 2\nDXE-DRIVER: STOP at stage=claim status=0x1").starts_with("STOP at stage=claim"));
        assert!(of("[SAFEGUARD ACTIVE] Bypassing hardware unlock\nTRANSACTION OK: 1 of 1 GPU(s) unlocked").starts_with("TRANSACTION OK"));
        // #117: the start froze.
        assert_eq!(of("Pre-menu ReBAR probe: state=1 (ON) cap=1 bar1=32768 MB size_code=15"), "ends with: Pre-menu ReBAR probe: state=1 (ON) cap=1 bar1=32768 MB size_code=15");
        assert!(of(&"x".repeat(5_000)).chars().count() < 250);
        assert_eq!((key_line("The boot log was found but could not be read."), key_line("")), (None, None));
    }

    /// Issues #153 and #174: "Expected(3) failed" came without the connections, so nobody could say why.
    #[test]
    fn a_failed_check_of_the_drivers_names_the_wrong_connections() {
        let edge = |kind: &str, agent: &str, controller: &str| format!("Device graph {kind}: handle=0x7a100018 agent={agent} controller={controller} protocol=0x4cf5b200 attributes=0x10 count=1\n");
        let log_with = |edges: &str| format!(
            "=== Universal Multi-Gen GPU Unlock v3.1.0 (BOOTX64.EFI) ===\nEndpoints: pci=0x7a100018 gop=0x7a200018 console=0x7a300018 pointer_agent=0x0\n\
             Driver detach return: stage=3 status=0\nGuUnlockRelease: post-detach Expected(3) failed\n{edges}STOP: stage=release status=0x8000000000000006 mutated=1 retained=0 fault=0\n");
        let two = log_with(&(edge("missing", "0x7a200018", "0x7a300018") + &edge("unexpected", "0x12345678", "0x0")));
        assert_eq!(graph_edges(&two), [
            "missing gpu/gop/console 0x4cf5b200 0x10", "unexpected gpu/other/- 0x4cf5b200 0x10"]);
        // Without a failed check there is nothing to say, and accepted connections are not a reason.
        let fine = two.replace("GuUnlockRelease: post-detach Expected(3) failed\n", "");
        assert!(graph_edges(&fine).is_empty() && graph_edges("").is_empty() && graph_edges(&two.replace("STOP: ", "")).is_empty());
        assert!(graph_edges(&log_with("Device graph: accepted 2 new edges (unrelated)\nDevice graph new-unrelated: handle=0x1 agent=0x2\n")).is_empty());
        // The step that failed is found behind a long list too.
        let long = log_with(&edge("missing", "0x1", "0x2").repeat(8));
        assert!(key_line(&long).unwrap().starts_with("GuUnlockRelease: post-detach Expected(3) failed | STOP: stage=release"));

        // The PC of #153. The first connection is on the page even if nobody presses Ctrl+V.
        let f = Facts {
            cards: vec![("NVIDIA GeForce RTX 3090".into(), Some(0x2204)), ("NVIDIA GeForce RTX 4060 Ti".into(), Some(0x2805))],
            board: "MSI MPG X870E CARBON WIFI (MS-7E49)".into(),
            from_stick: Some(true),
            diagnostics: "Windows app v3.1.0, firmware target v3.1.0".into(),
            ..facts()
        };
        for text in [&two, &long] {
            let r = problem(&f, &about("v3.1.0", "E02"), None, None, Some(&log(text)));
            let on_page = page(&Report { body: String::new(), ..r.clone() });
            assert!(r.filled_in && r.url.len() <= ADDRESS_LIMIT, "{}", r.url.len());
            for part in ["started from USB stick", "post-detach Expected(3) failed | STOP", "\n             missing gpu/", "press Ctrl+V below"] {
                assert!(on_page.contains(part), "{part}\n{on_page}");
            }
            assert_eq!(r.whole.matches(" 0x4cf5b200 0x10\n").count(), graph_edges(text).len());
        }
    }

    #[test]
    fn a_report_says_if_the_key_for_secure_boot_is_missing() {
        let of = |on: Option<bool>, added: Option<bool>| page(&problem(&Facts { secure_boot: on, key_added: added, ..facts() }, &about("v3.1.0", "E17"), None, None, None));
        assert!(of(Some(true), Some(false)).contains("Settings:    Secure Boot on (unlock key NOT in db), no sign"));
        assert!(of(Some(true), Some(true)).contains("Settings:    Secure Boot on (unlock key in db), no sign"));
        // Not known without administrator rights, and it does not matter while Secure Boot is off.
        for (on, added) in [(Some(true), None), (Some(false), Some(false)), (None, Some(false))] {
            assert!(!of(on, added).contains("unlock key"), "{on:?}");
        }
    }
}
