//! The finished text for GitHub: a problem or a result. It is copied, and only the user sends it.
//! No system calls here. It must never contain a name, a serial number or an address of the user.
use crate::plan::Worked;
use gpu_unlock::gpu_speed::SpeedReport;
use gpu_unlock::logs::RunLogCandidate;

const PROJECT: &str = "https://github.com/BrightRaider/universal-gpu-unlock";
/// GitHub takes up to 65,536 characters.
const LOG_LIMIT: usize = 50_000;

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
    pub fast_boot: bool,
    /// Of the unlock on this PC.
    pub version: String,
    /// It starts from this PC and not from a stick.
    pub on_pc: bool,
    /// Only if the unlock menu did not open after the setup (E17).
    pub menu: Option<MissedMenu>,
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

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub url: String,
    pub body: String,
}

/// A log with its text.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Log {
    pub name: String,
    pub text: String,
    /// False if it may come from another PC, for example on a stick.
    pub is_from_here: bool,
}

pub fn short_card(name: &str) -> String {
    name.replace("NVIDIA ", "").replace("GeForce ", "")
}

/// The log of the start that did not work. `version` is the one that failed, if it is not the newest log.
pub fn find_log<'a>(logs: &'a [RunLogCandidate], version: Option<&str>) -> Option<&'a RunLogCandidate> {
    let fits = |l: &&RunLogCandidate| !l.menu_action_only && version.is_none_or(|v| l.version.as_deref() == Some(v));
    let newest = logs.iter().find(|l| fits(l));
    // The start that switched the unlock off says nothing about the reason, the one before it does.
    let reason = logs.iter().filter(fits).find(|l| !l.dxe_auto_disabled && !l.unlock_ok);
    match newest {
        Some(l) if l.dxe_auto_disabled || version.is_some() => reason.or(newest),
        _ => newest,
    }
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
    let secure = facts.secure_boot.map_or("Secure Boot unknown".into(), |s| format!("Secure Boot {}", on(s)));
    let fast = if facts.fast_boot { "Fast Boot probably on" } else { "no sign of Fast Boot" };
    out + &table(&[
        ("Mainboard", facts.board.clone()),
        ("BIOS", facts.bios.clone()),
        ("Windows", facts.windows.clone()),
        ("Driver", facts.driver.clone()),
        ("Settings", format!("{secure}, {fast}")),
    ])
}

/// A path in a message can name the user.
fn without_name(message: &str) -> String {
    const USERS: &str = "\\Users\\";
    let mut parts = message.split(USERS);
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let rest = part.find('\\').map_or("", |i| &part[i..]);
        out += &format!("{USERS}...{rest}");
    }
    out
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
    format!("<details><summary>{title} ({})</summary>\n\n{}\n</details>\n", log.name, block(&shorten(&log.text)))
}

/// `failed`: the version that did not work and why. `message`: what the setup in Windows said.
pub fn problem(facts: &Facts, failed: (&str, &str), message: Option<&str>, worked: Option<&Worked>, log: Option<&Log>) -> Report {
    let from_here = log.is_none_or(|l| l.is_from_here);
    let (version, why) = failed;
    let works = worked.map(|w| format!(", {} works", w.version)).unwrap_or_default();
    let subject = if from_here { format!(": {}", subject(facts, true)) } else { String::new() };
    let what = if facts.menu.is_some() { "menu did not open" } else { "did not unlock" };
    let title = format!("{version} {what}{works}{subject}");
    let mut results = vec![(version, format!("not unlocked{}", if why.is_empty() { String::new() } else { format!(", error {why}") }))];
    if let Some(w) = worked {
        let (y, m, d) = w.date;
        results.push((&w.version, format!("worked here on {y}-{m:02}-{d:02}")));
    }
    let mut text = about_pc(facts, from_here);
    if !text.is_empty() {
        text += "\n";
    }
    text += &table(&results);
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
    }
    if let Some(message) = message {
        text += &format!("\nMessage in Windows: {}\n", without_name(message));
    }
    let log = if facts.menu.is_some() { "No log, because the unlock menu did not start.\n".into() } else { log_part("Log of the failed start", log) };
    let mut body = format!("{}\n{log}\n", block(&text));
    if !from_here {
        body += "**Which card and which mainboard does that PC have?** (please write it here)\n\n\n";
    }
    // The last question stands where the cursor is after pasting.
    body += "**What did you see on the screen?** (please write one sentence here)\n\n";
    Report { url: format!("{PROJECT}/issues/new?title={}", encode(&title)), body }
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
                let v = g.matmul_tflops.unwrap_or(g.tensor_tflops);
                if speed.gpus.len() > 1 { format!("{v:.1} TFLOPS ({})", short_card(&g.name)) } else { format!("{v:.1} TFLOPS") }
            })
            .collect();
        text += &table(&[("Stock speed", values.join(" + "))]);
    }
    let body = format!(
        "{}\n**Would you like to test an experimental build for this card?** (yes/no)\n\n",
        block(&text)
    );
    Report { url: format!("{PROJECT}/issues/new?title={}", encode(&title)), body }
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
    let value = |g: &gpu_unlock::gpu_speed::GpuSpeed| g.matmul_tflops.unwrap_or(g.tensor_tflops);
    let now: Vec<String> = speed.gpus.iter().map(|g| format!("{:.0}", value(g))).collect();
    let before = before.filter(|_| speed.gpus.len() == 1).map(|b| format!("{b:.0}"));
    let change = before.as_ref().map(|b| format!("{b} -> ")).unwrap_or_default();
    let title = format!("{}: {change}{} TFLOPS", subject(facts, true), now.join(" + "));
    let way = if facts.on_pc { "without USB stick" } else { "with USB stick" };
    // The log knows best what ran, for example from a stick.
    let version = [ran.0, &facts.version, "version not found"].into_iter().find(|v| !v.is_empty()).unwrap_or_default();
    let version = format!("{version}, {way}");
    let mut text = about_pc(facts, true) + &table(&[("Version", version)]) + "\n";
    text += &table(&[("Before", before.map(|b| format!("{b} TFLOPS")).unwrap_or_default())]);
    for (gpu, value) in speed.gpus.iter().zip(&now) {
        let name = if speed.gpus.len() > 1 { format!(" ({})", short_card(&gpu.name)) } else { String::new() };
        text += &table(&[("Now", format!("{value} TFLOPS{name}"))]);
    }
    let body = format!("{}\n{}\n", block(&text), log_part(if ran.1 { "Log of this start" } else { "No log of this start, this is the newest one" }, log));
    Report { url: format!("{PROJECT}/discussions/new?category=show-and-tell&title={}", encode(&title)), body }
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
            fast_boot: false,
            version: "v3.0.0".into(),
            on_pc: true,
            menu: None,
        }
    }

    fn log(text: &str) -> Log {
        Log { name: "RUN0042.TXT".into(), text: text.into(), is_from_here: true }
    }

    #[test]
    fn a_problem_has_everything_i_would_ask_for() {
        let worked = Worked { version: "v2.6.0".into(), date: (2026, 12, 21) };
        let r = problem(&facts(), ("v3.0.0", "E02"), None, Some(&worked), Some(&log("=== log ===\n```\nend")));
        let title = "v3.0.0%20did%20not%20unlock%2C%20v2.6.0%20works%3A%20RTX%204090%2C%20MSI%20MEG%20X570%20ACE";
        assert_eq!(r.url, format!("{PROJECT}/issues/new?title={title}"));
        for part in ["Card:        NVIDIA GeForce RTX 4090 (10DE:2684)", "Mainboard:   MSI MEG X570 ACE (MS-7C35)", "Secure Boot on", "v3.0.0:      not unlocked, error E02", "v2.6.0:      worked here on 2026-12-21", "RUN0042.TXT", "=== log ==="] {
            assert!(r.body.contains(part), "{part}\n{}", r.body);
        }
        // Only the two blocks, the log cannot end one.
        assert_eq!(r.body.matches("```").count(), 4);
        assert!(!r.body.contains("Which card"));
        let message = |m: &str| problem(&facts(), ("v3.0.0", ""), Some(m), None, None).body;
        assert!(message("disk full").contains("Message in Windows: disk full"));
        assert!(message(r"Cannot read C:\Users\Kim Lee\Downloads\a.efi (5).").contains(r"Cannot read C:\Users\...\Downloads\a.efi (5)."));
        assert!(!message(r"Cannot open C:\Users\Kim").contains("Kim"));
    }

    /// Issue #51: the menu never started, so there is no log that could say why.
    #[test]
    fn a_menu_that_did_not_open_is_explained_without_a_log() {
        let menu = |encrypted| MissedMenu { starts: 2, entry: "Boot0007 is number 4 of 4 in BootOrder, BootNext is used up".into(), encrypted };
        let of = |encrypted| problem(&Facts { menu: Some(menu(encrypted)), ..facts() }, ("v3.0.2", "E17"), None, None, None);
        let r = of(Some(true));
        assert!(r.url.contains("title=v3.0.2%20menu%20did%20not%20open%3A%20RTX%204090"), "{}", r.url);
        for part in ["v3.0.2:      not unlocked, error E17", "Menu:        did not open at 2 start(s)", "Boot entry:  Boot0007 is number 4 of 4", "GPU_UNLOCK:  encrypted with BitLocker", "No log, because the unlock menu did not start."] {
            assert!(r.body.contains(part), "{part}\n{}", r.body);
        }
        assert!(of(Some(false)).body.contains("GPU_UNLOCK:  not encrypted") && of(None).body.contains("not known if it is encrypted"));
    }

    #[test]
    fn a_log_from_another_pc_does_not_get_the_board_of_this_one() {
        let other = Log { is_from_here: false, ..log("x") };
        let r = problem(&facts(), ("v3.0.0", "E02"), None, None, Some(&other));
        assert!(!r.body.contains("X570") && !r.body.contains("4090") && !r.url.contains("X570"));
        assert!(r.body.contains("Which card and which mainboard"));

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
        let body = problem(&facts(), ("v3.0.0", "E02"), None, None, Some(&log(&text))).body;
        assert!(body.chars().count() < 60_000 && body.contains("start") && body.contains("üend\n"));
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
        for part in ["10DE:1F14", "subsystem 09E21028, power limit 80 W, GSP off", "Version:     v3.0.2", "Stock speed: 28.4 TFLOPS"] {
            assert!(r.body.contains(part), "{part}\n{}", r.body);
        }
        // A test that did not work is not left out silently.
        let broken = SpeedReport { ok: false, gpus: Vec::new(), error: Some(r"Cannot start C:\Users\Kim\gpu-unlock.exe".into()) };
        let body = support_request(&f, Some(&broken), "v3.0.2").body;
        assert!(body.contains(r"Stock speed: not measured (Cannot start C:\Users\...\gpu-unlock.exe)"), "{body}");
    }
}
