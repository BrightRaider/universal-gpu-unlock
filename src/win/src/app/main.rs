//! Universal-GPU-Unlock.exe: the window for setup, switches, USB stick and help.
#![windows_subsystem = "windows"]
mod app;
mod draw;
mod history;
mod jobs;
mod pc;
mod plan;
mod release;
mod report;
mod sys;
mod texts;
mod view;
mod window;
mod zip;

use app::{App, Cmd};
use gpu_unlock::gpu_speed::{self, SpeedReport};
use gpu_unlock::{install, win32};
use texts::Lang;

/// How this program starts itself again, for example as administrator.
#[derive(Debug, Default, PartialEq)]
struct Options {
    lang: Option<Lang>,
    cmd: Option<Cmd>,
    drive: Option<String>,
    speed: Option<SpeedReport>,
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
                "--speed" => options.speed = serde_json::from_str(value).ok(),
                "--pos" => options.position = value.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))),
                _ => (),
            }
        }
        options
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Offline validation of a handoff, before single-instance handling, hardware
    // checks, networking or any pending action. Never run --do in this mode.
    if args.iter().any(|arg| arg == "--check-package") {
        let options = Options::parse(&args);
        let result = release::check_package(&jobs::exe_folder());
        let reply = serde_json::json!({
            "ok": result.is_ok(),
            "version_tag": gpu_unlock::model::VERSION_TAG,
            "firmware_tag": gpu_unlock::model::FIRMWARE_TAG,
            "language": options.lang.map(Lang::code),
            "position": options.position,
            "action": options.cmd.as_ref().and_then(Cmd::word),
            "error": result.as_ref().err(),
        });
        println!("{reply}");
        std::process::exit(i32::from(result.is_err()));
    }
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
    app.speed = options.speed;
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
            Options { lang: Some(Lang::De), cmd: Some(Cmd::Setup), drive: Some("D".into()), speed: None, position: Some((-20, 40)) }
        );
        assert_eq!(Options::parse(&args("--do format --drive C:\\ --speed fast --pos here --what")), Options::default());
        let mut app = App::new(Lang::De, false, None);
        app.speed = Some(crate::app::tests::speed(31.0, "STOCK"));
        let again = Options::parse(&app.arguments(Some("report")));
        assert_eq!(again.speed.and_then(|s| s.unlocked()), Some(false));
    }
}

#[cfg(test)]
mod pictures {
    use crate::app::tests::{app, failed, installed, speed, stick, went_back};
    use crate::app::*;
    use crate::plan::*;
    use crate::report::Report;
    use crate::texts::{Lang, T};

    /// `cargo test pictures -- --ignored` with GU_PICTURES set to a folder draws every page.
    #[test]
    #[ignore]
    fn every_page_in_every_language() {
        let folder = std::path::PathBuf::from(std::env::var_os("GU_PICTURES").expect("GU_PICTURES"));
        for (name, mut app) in pages() {
            for lang in Lang::ALL {
                app.lang = lang;
                if let (Page::Failed { message, number: "E21", .. }, false) = (&mut app.page, name.contains("defender")) {
                    *message = crate::texts::fill(T::NoGitHub, lang, &["12007"]);
                }
                if let (Page::Failed { message, .. }, true) = (&mut app.page, name.contains("voll")) {
                    *message = crate::texts::fill(T::NoShrink, lang, &["C:"]);
                }
                crate::draw::save_png(&app.view(), lang, 1.5, &folder.join(format!("{name}_{}.png", lang.code())));
            }
        }
    }

    fn pages() -> Vec<(&'static str, App)> {
        let release = |tag: &str| Release { tag: tag.into(), url: String::new(), size: 92_000_000, sha256: String::new() };
        let at = |change: &dyn Fn(&mut Pc), page: Page| {
            let mut a = app(true, |p| {
                p.board = Board::new("ASUSTeK COMPUTER INC.", "TUF GAMING B650-PLUS");
                change(p);
            });
            a.receive(Event::Release(Some(release(gpu_unlock::model::VERSION_TAG))));
            a.page = page;
            a
        };
        let start = |change: &dyn Fn(&mut Pc)| at(change, Page::Start);
        let new = |_: &mut Pc| ();
        let no_room = || Page::Failed {
            message: String::new(),
            number: "E20",
            hint: Some(T::DriveUntouched),
        };
        let after = |mut a: App, event: Event| {
            a.receive(event);
            a
        };
        let mut without_files = after(start(&new), Event::Release(Some(release("v9.1.0"))));
        without_files.files = None;
        let mut stopped = start(&|p: &mut Pc| (p.bitlocker, p.modern_standby, p.fast_boot) = (true, true, true));
        stopped.note = Some(T::Stopped);
        let turing = |p: &mut Pc| {
            p.cards[0].name = "NVIDIA GeForce RTX 2080 Ti".into();
            p.no_partition_needed = true;
            p.drives.clear();
            p.switches = vec![(Switch::Gsp, false)];
        };
        let boot = |boot: &'static str, number: &'static str| move |p: &mut Pc| {
            installed(p);
            (p.boot, p.boot_number, p.has_log) = (boot, number, false);
        };
        let first_failure = |p: &mut Pc| {
            failed(p);
            p.worked = None;
        };
        let paused = |p: &mut Pc| {
            installed(p);
            p.paused = true;
            p.switches[0].1 = false;
        };
        let quiet_update = |p: &mut Pc| {
            went_back(p);
            p.older = None;
        };
        let two_cards = |p: &mut Pc| {
            quiet_update(p);
            p.cards.push(p.cards[0].clone());
        };
        let old_update = |p: &mut Pc| {
            quiet_update(p);
            (p.boot, p.has_partition) = ("NO_LOG", false);
        };
        let no_key = |p: &mut Pc| (p.key_missing, p.bitlocker) = (true, true);
        let msi = |p: &mut Pc| p.board = Board::new("Micro-Star International Co., Ltd.", "MEG X570 ACE (MS-7C35)");
        let unknown = |p: &mut Pc| p.board = Board::default();
        let undo = UndoPlan { action: "delete".into(), size_mb: 512, grow: "D".into(), ..UndoPlan::default() };
        let no_download = Page::Failed { message: String::new(), number: "E21", hint: Some(T::LoadFailed) };
        let copy_failed = Page::Failed { message: "The file AdaUnlockDxe.efi could not be written (5).".into(), number: "E14", hint: None };
        let sticks = vec![stick(StickAction::Copy), stick(StickAction::Split)];
        let split = Stick { is_split: true, prepared: true, ..stick(StickAction::Copy) };
        let report = |is_result: bool, older: Option<&'static str>| {
            let report = Report { body: "log".into(), filled_in: !is_result, ..Report::default() };
            Page::Report { report, is_result, older, bitlocker: Lock::None }
        };
        let no_log = Page::Report { report: Report { filled_in: true, ..Report::default() }, is_result: false, older: None, bitlocker: Lock::None };
        let out_of_sight = |p: &mut Pc| {
            turing(p);
            p.out_of_sight = true;
        };
        let bios = |topic: Topic, bitlocker: Lock| Page::Bios { topic, prepared: true, bitlocker };
        let setup_done = |by_itself: bool, gsp_failed: bool, bitlocker: Lock| Page::SetupDone { by_itself, gsp_failed, bitlocker };
        let mut older_stick = at(&new, Page::Sticks(sticks.clone()));
        older_stick.stick_version = Some("v2.5.0");
        vec![
            ("01_start", start(&new)),
            ("01b_ohne_dateien", without_files),
            ("01c_rtx20", start(&turing)),
            ("01d_hinweise", stopped),
            ("01e_rtx20_ohne_rechte", start(&out_of_sight)),
            ("01f_rtx20_gemessen", after(start(&out_of_sight), Event::Speed(speed(58.0, "UNLOCKED")))),
            ("01g_laptop", start(&|p: &mut Pc| {
                p.laptop = true;
                p.switches = vec![(Switch::Awake, false)];
                p.modern_standby = true;
            })),
            ("01h_asrock_b760m", start(&|p: &mut Pc| {
                p.board = Board::new("ASRock", "B760M PG Lightning/D4");
                p.bitlocker = true;
                p.fast_boot = true;
                p.modern_standby = true;
            })),
            ("02_entsperrt", start(&installed)),
            ("02b_gemessen", after(start(&installed), Event::Speed(speed(245.0, "UNLOCKED")))),
            ("02c_vom_stick", start(&|p: &mut Pc| p.boot = "UNLOCKED")),
            ("03_fehler_26_lief", start(&failed)),
            ("03b_fehler", start(&first_failure)),
            ("03c_drei_abbrueche", start(&|p: &mut Pc| {
                failed(p);
                (p.boot, p.boot_number) = ("AUTO_DISABLED", "E08");
            })),
            ("03d_fehler_vom_stick", start(&|p: &mut Pc| (p.boot, p.boot_number) = ("FAILED", "E02"))),
            ("03e_kein_monitor", start(&|p: &mut Pc| {
                (p.boot, p.boot_number) = ("FAILED", "E02");
                p.no_display_at_boot = true;
            })),
            ("03j_datei_beschaedigt", start(&|p: &mut Pc| {
                installed(p);
                (p.boot, p.boot_number, p.damaged) = ("FAILED", "E02", Some(false));
            })),
            ("03k_datei_beschaedigt_stick", start(&|p: &mut Pc| (p.boot, p.boot_number, p.damaged) = ("FAILED", "E02", Some(true)))),
            ("03f_fast_boot_race", start(&|p: &mut Pc| {
                installed(p);
                (p.boot, p.boot_number) = ("FAST_BOOT_RACE", "E10");
            })),
            ("03g_fast_boot_race_b760m", start(&|p: &mut Pc| {
                installed(p);
                p.board = Board::new("ASRock", "B760M PG Lightning/D4");
                p.fast_boot = true;
                (p.boot, p.boot_number) = ("FAST_BOOT_RACE", "E10");
            })),
            ("03h_fast_boot_race_wayback", start(&|p: &mut Pc| {
                failed(p);
                (p.boot, p.boot_number) = ("FAST_BOOT_RACE", "E10");
            })),
            ("03i_fast_boot_race_aeltere", start(&|p: &mut Pc| {
                failed(p);
                (p.status, p.version) = ("in_place_ok".into(), "v3.0.1".into());
                (p.boot, p.boot_number) = ("FAST_BOOT_RACE", "E10");
            })),
            ("04_26_nicht_gemeldet", after(start(&went_back), Event::Speed(speed(245.0, "UNLOCKED")))),
            ("04a_26_freiwillig", after(start(&|p: &mut Pc| {
                went_back(p);
                p.instead_ran = true;
            }), Event::Speed(speed(245.0, "UNLOCKED")))),
            ("04b_26_neuere_da", after(start(&went_back), Event::Release(Some(release("v9.1.0"))))),
            ("05_update", start(&quiet_update)),
            ("05e_update_nicht_geklappt", start(&|p: &mut Pc| {
                quiet_update(p);
                (p.version, p.missed) = ("v3.0.2".into(), 1);
            })),
            ("05f_update_wieder_nicht", start(&|p: &mut Pc| {
                quiet_update(p);
                (p.version, p.missed) = ("v3.0.2".into(), 2);
            })),
            ("05g_update_ohne_taste", start(&|p: &mut Pc| {
                quiet_update(p);
                (p.version, p.missed, p.board.boot_key) = ("v3.0.2".into(), 2, "");
            })),
            ("05a_update_von_github", after(start(&installed), Event::Release(Some(release("v9.1.0"))))),
            ("05c_update_zwei_karten", start(&two_cards)),
            ("05b_update_laufwerk", start(&old_update)),
            ("05d_wartet_auf_neustart", start(&|p: &mut Pc| {
                quiet_update(p);
                p.prepared = true;
            })),
            ("06_pause", start(&paused)),
            ("07_langsam", after(start(&boot("NOT_UNLOCKED", "E11")), Event::Speed(speed(149.0, "STOCK")))),
            ("07d_laptop_e11", after(start(&|p: &mut Pc| {
                boot("UNLOCKED", "")(p);
                p.laptop = true;
            }), Event::Speed(speed(31.0, "STOCK")))),
            ("07f_laptop_wach", after(start(&|p: &mut Pc| {
                boot("UNLOCKED", "")(p);
                p.laptop = true;
                p.switches.iter_mut().filter(|s| s.0 == Switch::Awake).for_each(|s| s.1 = true);
            }), Event::Speed(speed(31.0, "STOCK")))),
            ("07g_defender_download", at(&new, Page::Failed {
                message: r"bin\gpu-unlock.exe: file contains a virus (os error 225)".into(),
                number: "E21",
                hint: Some(T::LoadFailed),
            })),
            ("07e_defender_225", {
                let mut a = start(&installed);
                a.receive(Event::Failed {
                    message: r"Failed to open bin\gpu-unlock.exe for SHA-256: file contains a virus (os error 225)".into(),
                    number: "E14",
                    hint: None,
                });
                a
            }),
            ("07b_standby", start(&boot("UNLOCKED_BEFORE_SLEEP", "E13"))),
            ("07c_uebersprungen", start(&boot("SKIPPED_ONCE", "E05"))),
            ("08_noch_einmal", start(&boot("MENU_NOT_STARTED", "E17"))),
            ("08a_startet_nie", start(&|p: &mut Pc| {
                boot("MENU_NOT_STARTED", "E17")(p);
                p.missed = 2;
            })),
            ("08e_verschluesselt", start(&|p: &mut Pc| (p.has_partition, p.encrypted) = (true, true))),
            ("08b_csm", start(&boot("CSM_STOPPED", "E01"))),
            ("08c_secureboot", start(&|p: &mut Pc| {
                boot("NO_LOG", "E19")(p);
                p.key_missing = true;
            })),
            ("08d_fastboot", start(&|p: &mut Pc| {
                boot("NO_LOG", "E10")(p);
                p.fast_boot = true;
            })),
            ("09_karte_passt_nicht", start(&|p: &mut Pc| p.cards[0].supported = false)),
            ("09a_keine_tensor_kerne", start(&|p: &mut Pc| {
                p.cards[0] = Card { name: "NVIDIA GeForce GTX 1660 SUPER".into(), no_tensor: true, ..Card::default() };
            })),
            ("09b_kein_platz", start(&|p: &mut Pc| p.drives.clear())),
            ("09g_zwei_partitionen", start(&|p: &mut Pc| (p.has_partition, p.encrypted, p.two_partitions) = (true, true, true))),
            ("09c_altes_bios", start(&|p: &mut Pc| p.uefi = false)),
            ("09d_altes_bios_geht", start(&|p: &mut Pc| (p.uefi, p.to_uefi) = (false, ToUefi::Possible))),
            ("09e_altes_bios_bitlocker", start(&|p: &mut Pc| (p.uefi, p.to_uefi) = (false, ToUefi::Encrypted))),
            ("09f_altes_bios_unbekannt", start(&|p: &mut Pc| (p.uefi, p.to_uefi) = (false, ToUefi::Unknown))),
            ("10_neustart", at(&new, setup_done(true, false, Lock::None))),
            ("10d_neustart_laptop", at(&|p: &mut Pc| {
                p.laptop = true;
                p.switches = vec![(Switch::Unlock, true), (Switch::Awake, false)];
            }, setup_done(true, false, Lock::None))),
            ("10b_neustart_alles", at(&new, setup_done(false, true, Lock::Failed))),
            ("10c_pause_vorbei", at(&paused, Page::SwitchedOn)),
            ("11_bios_asus", at(&no_key, bios(Topic::SecureBoot, Lock::Paused))),
            ("11b_bios_msi", at(&msi, bios(Topic::Csm, Lock::None))),
            ("11f_bios_asrock", at(&|p: &mut Pc| p.board = Board::new("ASRock", "B760M PG Lightning/D4"), bios(Topic::SecureBoot, Lock::None))),
            ("11c_bios_unbekannt", at(&unknown, bios(Topic::FastBoot, Lock::Failed))),
            ("11d_schluessel", at(&no_key, Page::Key { bitlocker: Lock::Paused, on_stick: false })),
            ("11e_bitlocker", at(&no_key, Page::PauseFailed)),
            ("12_bericht_und_26", at(&failed, report(false, Some("v2.6.0")))),
            ("12b_bericht", at(&failed, report(false, None))),
            ("12e_bericht_ohne_log", at(&failed, no_log.clone())),
            ("12f_karte_melden", at(&|p: &mut Pc| p.cards[0].supported = false, no_log)),
            ("12d_nicht_kopiert", {
                let mut a = at(&failed, report(false, None));
                a.say(T::CopyFailed);
                a
            }),
            ("12g_browser_ging_nicht_auf", {
                let mut a = at(&failed, report(false, Some("v2.6.0")));
                a.say(T::ReportClosed);
                a
            }),
            ("12h_nicht_geoeffnet", {
                let mut a = at(&installed, Page::Start);
                a.say(T::NotOpened);
                a
            }),
            ("12c_teilen", at(&installed, report(true, None))),
            ("13_aeltere", at(&installed, Page::Older)),
            ("13b_zur_26", at(&installed, Page::OlderDone("v2.6.0", Lock::Paused))),
            ("14_stick_einstecken", at(&new, Page::Sticks(Vec::new()))),
            ("14b_sticks", at(&new, Page::Sticks(sticks))),
            ("14c_sticks_aeltere", older_stick),
            ("14d_stick_geteilt", at(&new, Page::Stick(split))),
            ("14e_stick_loeschen", at(&new, Page::Stick(stick(StickAction::Split)))),
            ("15_stick_fertig", at(&new, Page::StickDone)),
            ("15b_stick_fertig_bios", at(&no_key, Page::StickDone)),
            ("16_laufwerke", at(&new, Page::Drives)),
            ("17_entfernen", at(&installed, Page::Undo(undo))),
            ("17b_entfernt", at(&installed, Page::UndoDone(Lock::None))),
            ("18b_kein_log", at(&installed, Page::LogNone)),
            ("18_log", at(&installed, Page::Log { path: "C:/Users/Name/Desktop/Support_Bundle_20261222.zip".into(), count: 2, latest: "RUN0008.TXT".into() })),
            ("19_kein_download", at(&new, no_download)),
            ("19b_kopieren_fehlt", at(&new, copy_failed)),
            ("20_laden", at(&new, Page::Working(T::DoLoad, None, Some(0.4)))),
            ("21_python", at(&installed, Page::PythonMissing)),
            ("22_asus", start(&|p| {
                installed(p);
                p.boot="UNKNOWN";
                p.boot_number="E12";
                p.driver_without_log=true;
                p.changes="NVIDIA 570.1 → 590.1, BIOS 1805 → 1900".into();
            })),
            ("23_blackwell", start(&|p| {
                p.cards[0].name="NVIDIA GeForce RTX 5090".into();
                p.cards[0].supported=false;
                p.blackwell_only=true;
            })),
            ("24_guard", after(start(&|p| {
                installed(p);
                p.laptop=true;
                p.guard_partial=true;
                p.guard_aspm=Some(2);
                p.cards[0].name="NVIDIA GeForce RTX 3050 Ti Laptop GPU".into();
            }),Event::Speed(speed(15.5,"STOCK")))),
            ("25_partial", {
                let mut m=speed(232.0,"UNLOCKED");
                let mut second=speed(119.0,"STOCK").gpus.remove(0);
                second.pci_bus=45;
                m.gpus.push(second);
                after(start(&|p| {
                    installed(p);
                    p.cards.push(p.cards[0].clone());
                    p.boot="PARTIAL";
                    p.partial=Some((1,2));
                }),Event::Speed(m))
            }),
            ("28_csm_probe",start(&|p| {
                installed(p);
                p.boot="CSM_STOPPED";
                p.uncertain_csm=true;
                p.laptop=true;
                p.cards[0].name="NVIDIA GeForce RTX 3060 Laptop GPU".into();
            })),
            ("29_gigabyte",after(start(&|p| {
                installed(p);p.boot="UNKNOWN";p.boot_number="E12";p.driver_without_log=true;
                p.board=Board::new("Gigabyte","X870 AORUS STEALTH");
                p.cards[0].name="NVIDIA GeForce RTX 2080".into();
            }),Event::Speed(speed(35.5,"STOCK")))),
            ("29b_schluessel_fehlt", start(&|p| {
                installed(p);
                (p.status, p.boot, p.boot_number) = ("up_to_date".into(), "UNKNOWN", "E12");
                (p.has_log, p.driver_without_log, p.key_missing) = (false, true, true);
                p.board = Board::new("ASUSTeK COMPUTER INC.", "TUF GAMING X870-PLUS WIFI");
            })),
            ("26_console", start(&|p| {failed(p);p.console_gap=true;})),
            ("26b_update_haengt", start(&|p| {
                quiet_update(p);
                (p.version, p.missed, p.console_gap) = ("v3.0.3".into(), 1, true);
            })),
            ("30_voll", at(&|p| p.drives.truncate(1), no_room())),
            ("30b_voll_zwei", at(&new, no_room())),
            ("31_vanguard", start(&|p| p.vanguard = true)),
            ("27_long_labels", {
                let mut m=speed(232.0,"UNLOCKED");
                m.gpus[0].name="NVIDIA GeForce RTX 4090 Laptop GPU with a very long model name".into();
                let mut second=m.gpus[0].clone();
                second.pci_bus=45;
                m.gpus.push(second);
                after(start(&installed), Event::Speed(m))
            }),
        ]
    }
}
