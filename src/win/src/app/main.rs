//! Universal-GPU-Unlock.exe: the window for setup, switches, USB stick and help.
#![windows_subsystem = "windows"]
mod app;
mod draw;
mod jobs;
mod pc;
mod plan;
mod release;
mod sys;
mod texts;
mod window;
mod zip;

use app::{App, Cmd};
use gpu_unlock::{gpu_speed, install, win32};
use texts::Lang;

/// How this program starts itself again, for example as administrator.
#[derive(Debug, Default, PartialEq)]
struct Options {
    lang: Option<Lang>,
    cmd: Option<Cmd>,
    drive: Option<String>,
    position: Option<(i32, i32)>,
}

impl Options {
    /// Anything unknown is ignored.
    fn parse(args: &[String]) -> Options {
        let mut options = Options::default();
        for pair in args.windows(2) {
            let value = pair[1].as_str();
            match pair[0].as_str() {
                "--lang" => options.lang = Some(Lang::from_code(value)),
                "--do" => options.cmd = Cmd::from_word(value),
                "--drive" => options.drive = Some(value.to_ascii_uppercase()).filter(|d| d.len() == 1),
                "--pos" => options.position = value.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))),
                _ => (),
            }
        }
        options
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The speed test runs in its own process, so that a crash in a driver cannot close the window.
    if args == ["speed", "--json"] {
        println!("{}", serde_json::to_string(&gpu_speed::measure_all()).unwrap_or_default());
        return;
    }
    if args.is_empty() && window::show_existing() {
        return;
    }
    std::panic::set_hook(Box::new(|info| sys::show_error(&format!("Universal GPU Unlock stopped.\n\n{info}"))));
    let options = Options::parse(&args);
    let lang = options.lang.unwrap_or_else(|| Lang::from_code(install::resolve_boot_lang_preset()));
    let mut app = App::new(lang, win32::is_elevated(), release::find_files(&jobs::exe_folder()));
    app.pending = options.cmd;
    app.drive = options.drive;
    window::run(app, options.position);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_start_gets_everything_it_needs() {
        let args = |text: &str| text.split(' ').map(String::from).collect::<Vec<_>>();
        assert_eq!(
            Options::parse(&args("--lang de --do setup --drive d --pos -20,40")),
            Options { lang: Some(Lang::De), cmd: Some(Cmd::Setup), drive: Some("D".into()), position: Some((-20, 40)) }
        );
        assert_eq!(Options::parse(&args("--do format --drive C:\\ --pos here --what")), Options::default());
    }
}


#[cfg(test)]
mod pictures {
    use crate::app::tests::{app, installed, speed, stick};
    use crate::app::*;
    use crate::plan::*;
    use crate::texts::{Lang, T};

    /// `cargo test pictures -- --ignored` with GU_PICTURES set to a folder draws every page.
    #[test]
    #[ignore]
    fn every_page_in_every_language() {
        let folder = std::path::PathBuf::from(std::env::var_os("GU_PICTURES").expect("GU_PICTURES"));
        for (name, mut app) in pages() {
            for lang in Lang::ALL {
                app.lang = lang;
                crate::draw::save_png(&app.view(), lang, 1.5, &folder.join(format!("{name}_{}.png", lang.code())));
            }
        }
    }

    fn pages() -> Vec<(&'static str, App)> {
        let release = |tag: &str| Release { tag: tag.into(), url: String::new(), size: 92_000_000, sha256: String::new() };
        let at = |change: &dyn Fn(&mut Pc), page: Page| {
            let mut a = app(true, change);
            a.page = page;
            a
        };
        let new = |_: &mut Pc| ();
        let mut start = app(false, new);
        start.files = None;
        start.receive(Event::Release(Some(release("v3.0.0"))));
        let mut done = app(false, installed);
        done.receive(Event::Release(Some(release("v9.0.0"))));
        done.receive(Event::Speed(speed(245.0, "UNLOCKED")));
        let mut notes = app(false, |p| {
            p.bitlocker = true;
            p.modern_standby = true;
            p.fast_boot = true;
            p.boot = "MENU_NOT_STARTED";
        });
        notes.note = Some(T::Stopped);
        let mut slow = app(false, |p| {
            installed(p);
            p.boot = "NOT_UNLOCKED";
            p.boot_number = "E11";
        });
        slow.receive(Event::Speed(speed(149.0, "STOCK")));
        let paused = |p: &mut Pc| {
            installed(p);
            p.paused = true;
            p.switches[0].1 = false;
        };
        let turing_laptop = |p: &mut Pc| {
            installed(p);
            p.cards[0].name = "NVIDIA GeForce RTX 2070 Laptop GPU".into();
            p.laptop = true;
            p.switches.push((Switch::Gsp, true));
        };
        let by_stick = |p: &mut Pc| p.boot = "UNLOCKED";
        let undo = UndoPlan { action: "delete".into(), size_mb: 512, grow: "D".into(), ..UndoPlan::default() };
        let fail = Page::Failed { message: "The connection to github.com failed (12007).".into(), number: "E21", hint: Some(T::LoadFailed) };
        let sticks = vec![stick(StickAction::Copy), stick(StickAction::Split)];
        let no_key = |p: &mut Pc| p.key_missing = true;
        vec![
            ("01_start", start),
            ("02_fertig", done),
            ("03_hinweise", notes),
            ("04_langsam", slow),
            ("05_pause", at(&paused, Page::Start)),
            ("05b_laptop_rtx20", at(&turing_laptop, Page::Start)),
            ("05c_vom_stick", at(&by_stick, Page::Start)),
            ("05d_karte_passt_nicht", at(&|p: &mut Pc| p.cards[0].supported = false, Page::Start)),
            ("06_secureboot", at(&no_key, Page::Start)),
            ("07_bios", at(&no_key, Page::Bios(Topic::SecureBoot))),
            ("08_laden", at(&new, Page::Working(T::DoLoad, None, Some(0.4)))),
            ("09_neustart", at(&new, Page::SetupDone { installed: true, by_itself: true, gsp_failed: false })),
            ("10_laufwerke", at(&new, Page::Drives)),
            ("11_sticks", at(&new, Page::Sticks(sticks))),
            ("12_stick_neu", at(&new, Page::Stick(stick(StickAction::Copy)))),
            ("13_stick_loeschen", at(&new, Page::Stick(stick(StickAction::Split)))),
            ("14_stick_fertig", at(&no_key, Page::StickDone)),
            ("15_rueckgaengig", at(&installed, Page::Undo(undo))),
            ("16_rueckgaengig_fertig", at(&installed, Page::UndoDone)),
            ("17_log", at(&installed, Page::Log("C:/Users/Name/Desktop/Support_Bundle_20261222.zip".into()))),
            ("18_fehler", at(&new, fail)),
            ("19_python", at(&installed, Page::PythonMissing)),
        ]
    }
}
