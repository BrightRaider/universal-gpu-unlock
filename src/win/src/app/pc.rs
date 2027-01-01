//! Reads the state of this PC for the start page.
use crate::plan::{is_newer, version_order, Board, Card, Choice, Drive, Pc, Switch, ToUefi, Worked};
use crate::report::{self, Facts, MissedMenu};
use crate::sys;
use gpu_unlock::logs::RunLogCandidate;
use gpu_unlock::model::{self, FIRMWARE_TAG as VERSION_TAG};
use gpu_unlock::older::Older;
use gpu_unlock::preflight::{collect_preflight_report, turing_only};
use gpu_unlock::{disks, install, internal_boot, logs, tweak, win32};
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

const BIOS: &str = r"HARDWARE\DESCRIPTION\System\BIOS";
/// The name in config.json.
const CHOICE: &str = "older_version";

fn is_blackwell(name: &str, id: Option<u16>) -> bool {
    id == Some(0x2c05) || name.to_ascii_uppercase().contains("BLACKWELL")
        || name.to_ascii_uppercase().replace(' ', "").split_once("RTX50")
            .is_some_and(|(_,tail)| tail.as_bytes().get(..2).is_some_and(|s|s.iter().all(u8::is_ascii_digit)) && !tail.starts_with("00"))
}

pub fn look(files: Option<&Path>) -> Pc {
    snapshot(files).0
}

pub fn snapshot(files: Option<&Path>) -> (Pc, gpu_unlock::preflight::PreflightReport) {
    let report = collect_preflight_report(files);
    let turing = |a: &win32::DisplayAdapterInfo| a.arch_family.as_deref() == Some("Turing");
    let cards: Vec<Card> = report
        .display_adapters
        .iter()
        .map(|a| Card {
            name: if a.driver_desc.trim().is_empty() {
                a.pci_device_id.and_then(model::catalog_name).unwrap_or("NVIDIA GPU").into()
            } else { a.driver_desc.clone() },
            supported: a.arch_family.is_some(),
            no_tensor: a.arch_family.is_none() && model::has_no_tensor_cores(&a.driver_desc, a.pci_device_id),
            needs_gsp: turing(a) && a.enable_gpu_firmware != Some(1),
        })
        .collect();
    let has_partition = report.internal_esp.has_gpu_unlock_partition;
    let no_partition_needed = report.internal_esp.boot_partition_fits;
    let drives = if has_partition || no_partition_needed { Vec::new() } else { disks::drives_with_space() };
    let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
    let found = &report.stickless_status;
    let version = found.active_binary.as_ref().and_then(|p| std::fs::read(p).ok()).as_deref().and_then(internal_boot::driver_version).unwrap_or_default();
    let failed = matches!(report.boot_result.code, "FAILED" | "AUTO_DISABLED" | "FAST_BOOT_RACE");
    // A newer program than the one that was replaced may offer itself again.
    let older = choice().filter(|c| c.version == version && !is_newer(&c.instead_of, VERSION_TAG));
    let start_log = report.latest_boot_log.as_ref().filter(|l| l.from_current_boot);
    let (boot, boot_number, uncertain_csm) = this_start(report.boot_result.code, report.boot_result.number, start_log);
    let raw_missed = internal_boot::menu_missed(win32::last_start_unix());
    let run_logs = report.run_logs.as_slice();
    let missed = internal_boot::menu_missed_unless_dxe_unlocked(raw_missed, run_logs);
    let board = board();
    let frozen_after = logs::frozen_menu(run_logs, missed, VERSION_TAG).and_then(|l| l.frozen_after);
    // A hung update has used up the one-shot file. Only offer the removal
    // retry if the installed binary really is older than our target.
    let missed = update_misses(missed, frozen_after, &version);
    let mut diagnostics = format!("Windows app {}, firmware target {}",model::VERSION_TAG,VERSION_TAG);
    if report.idle_guard_partial { diagnostics += ", awake partial"; }
    if start_log.is_some_and(|l| l.uncertain_csm) { diagnostics += ", automatic setup stopped on ambiguous video probe (#121, #135)"; }
    if let Some(step) = frozen_after { diagnostics += &format!(", menu froze before it was visible, last step: {step} (#117)"); }
    let mut ids: Vec<_> = report.display_adapters.iter().filter_map(|a| a.pci_device_id.map(|id|format!("{id:04X}"))).collect();
    ids.sort();
    let (changes,baselines) = crate::history::compare(crate::history::Facts::from([
        ("GPU".into(),ids.join("+")), ("BIOS".into(),from_bios("BIOSVersion")),
        ("Windows".into(),win32::reg_read_hklm_sz(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion","CurrentBuild").unwrap_or_default()),
        ("NVIDIA".into(),report.nvml.driver_version.clone().unwrap_or_default()),
        ("Firmware".into(),version.clone()),
    ]),report.boot_result.code=="UNLOCKED" && !ids.is_empty());
    if !changes.is_empty() { diagnostics += &format!(", since last successful boot: {changes}"); }
    // It is the longest part, so it comes last: without a log the report leaves out the end.
    diagnostics += &report::power_diagnostics(report.root_port_d3cold_protected, report.root_port_count,
        report.ac_aspm, &report.adapter_guard, &report.device_power);
    let pc = Pc {
        changes,baselines,
        console_gap: frozen_after.is_some(),
        vanguard: win32::reg_hklm_key_exists(r"SYSTEM\CurrentControlSet\Services\vgk"),
        driver_without_log: found.adaunlock_in_driver_order
            && !run_logs.iter().any(|log| log.from_current_boot),
        uncertain_csm,
        guard_aspm: report.ac_aspm,
        blackwell_only: report.display_adapters.iter().any(|a| is_blackwell(&a.driver_desc,a.pci_device_id))
            && report.display_adapters.iter().all(|a| is_blackwell(&a.driver_desc,a.pci_device_id) || model::has_no_tensor_cores(&a.driver_desc,a.pci_device_id)),
        guard_partial: report.idle_guard_partial,
        diagnostics,
        before: before(&cards),
        uefi: report.firmware.is_uefi,
        to_uefi: if report.firmware.is_uefi { ToUefi::default() } else { to_uefi() },
        key_missing: report.firmware_boot.secure_boot_blocks,
        // Without the files of this version, or if the PC has a newer one, the version in the driver decides.
        status: decide_status(&found.status, version_order(&version), version_order(VERSION_TAG)).to_string(),
        installed: found.installed_on_disk || found.adaunlock_in_driver_order,
        paused: report.dxe_safety.disable_flag_present,
        prepared: internal_boot::waiting_driver().is_some_and(|d| is_prepared(&d, found.target_sha256.as_deref())),
        worked: worked(run_logs, &version).filter(|_| failed),
        instead_ran: older.as_ref().is_some_and(|c| ran(run_logs, &c.instead_of)),
        older,
        version,
        partial: report.latest_boot_log.as_ref().and_then(|l| l.partial),
        boot,
        boot_number,
        from_stick: boot == "CSM_STOPPED" && run_logs.iter().find(|l| !l.menu_action_only).is_some_and(|l| !l.internal),
        missed,
        two_partitions: internal_boot::partition_count() > 1,
        encrypted: has_partition && internal_boot::partition_encrypted() == Some(true),
        no_display_at_boot: failed && no_display(run_logs),
        damaged: damaged(run_logs).filter(|_| failed),
        has_log: report.firmware_boot.has_current_boot_log_proof,
        out_of_sight: !report.elevated && !has_partition && !found.installed_on_disk && turing_only(&report.display_adapters),
        fast_boot: report.firmware_boot.fast_boot_suspected,
        bitlocker: report.bitlocker_c.active == Some(true),
        lock_unknown: report.bitlocker_c.active.is_none(),
        modern_standby: report.acpi_s3.s0ix_active,
        laptop: report.mobile_platform,
        has_partition,
        no_partition_needed,
        drives: drives
            .into_iter()
            .map(|d| Drive { letter: d.letter.into(), label: d.label, free_gb: gb(d.free_bytes), total_gb: gb(d.total_bytes) })
            .collect(),
        switches: switches_with(report.display_adapters.iter().any(turing), Some(report.idle_guard_active)),
        board,
        cards,
    };
    (pc,report)
}

fn from_bios(name: &str) -> String {
    win32::reg_read_hklm_sz(BIOS, name).unwrap_or_default()
}

/// Asks mbr2gpt of Windows if the change to UEFI is possible. It only looks, `/convert` is never used.
fn to_uefi() -> ToUefi {
    if !win32::is_elevated() {
        return ToUefi::NeedsAdmin;
    }
    // Without its own folder it writes its logs into the folder of Windows.
    let logs = std::env::temp_dir().join(format!("gpu-unlock-mbr2gpt-{}", std::process::id()));
    let ran = win32::trusted_windows_exe("mbr2gpt.exe").filter(|_| std::fs::create_dir_all(&logs).is_ok()).and_then(|exe| {
        let mut check = Command::new(exe);
        check.args(["/validate", "/allowFullOS"]).arg(format!("/logs:{}", logs.display())).creation_flags(win32::CREATE_NO_WINDOW);
        win32::run_command_with_timeout(&mut check, 30_000).ok()
    });
    let _ = std::fs::remove_dir_all(&logs);
    ToUefi::from_code(ran.and_then(|out| out.status.code()))
}

/// The card had no monitor at the start that did not work. The start that switched the unlock off
/// says nothing about the reason, the one before it does.
fn no_display(logs: &[RunLogCandidate]) -> bool {
    logs.iter().find(|l| !l.menu_action_only && !l.dxe_auto_disabled).is_some_and(|l| l.gops_not_found)
}

/// The start stopped at a damaged file: true if it is on a stick.
fn damaged(logs: &[RunLogCandidate]) -> Option<bool> {
    logs.iter().find(|l| !l.menu_action_only && !l.dxe_auto_disabled).filter(|l| l.files_damaged).map(|l| !l.internal && !l.dxe_run)
}

fn board() -> Board {
    Board::new(&from_bios("BaseBoardManufacturer"), &from_bios("BaseBoardProduct"))
}

/// The driver lists the cards in another order than Windows. Two of the same kind only differ in their PCI bus.
/// If that is not known either, the report rather says nothing than something about the wrong card.
fn this_card<'a, G>(bus: Option<u32>, alone: bool, same: &[(Option<u32>, &'a G)]) -> Option<&'a G> {
    match same {
        [(_, only)] if alone => Some(only),
        _ => {
            let mut there = same.iter().filter(|(other, _)| bus.is_some() && *other == bus);
            there.next().filter(|_| there.next().is_none()).map(|(_, card)| *card)
        }
    }
}

/// From "00000000:2D:00.0".
fn nvml_bus(place: &str) -> Option<u32> {
    u32::from_str_radix(place.split(':').nth(1)?, 16).ok()
}

/// What a report says about this PC. No names, serial numbers or addresses.
pub fn facts(pc: &Pc, snapshot: &gpu_unlock::preflight::PreflightReport) -> Facts {
    let windows = |name| win32::reg_read_hklm_sz(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", name).unwrap_or_default();
    let adapters = &snapshot.display_adapters;
    let driver = snapshot.nvml.driver_version.clone().unwrap_or_default();
    let telemetry = &snapshot.nvml.gpus;
    let card_details = adapters
        .iter()
        .map(|a| {
            let same: Vec<_> = telemetry.iter().filter(|g| a.pci_device_id == Some(g.pci_device_id)).map(|g| (nvml_bus(&g.pci_bus_id), g)).collect();
            let alone = adapters.iter().filter(|b| b.pci_device_id == a.pci_device_id).count() == 1;
            let known = this_card(win32::pci_bus_of(a), alone, &same);
            let subsystem = known.and_then(|g| g.pci_subsystem.clone()).or_else(|| a.matching_device_id.as_deref().and_then(report::extract_subsys));
            let gsp = match a.enable_gpu_firmware {
                None => "GSP default".into(),
                Some(0) => "GSP off".into(),
                Some(1) => "GSP on".into(),
                Some(v) => format!("EnableGpuFirmware={v}"),
            };
            let power = known.and_then(|g| g.power_limit_w).map(|w| format!("power limit {w:.0} W"));
            [subsystem.map(|s| format!("subsystem {s}")), power, Some(gsp)].into_iter().flatten().collect::<Vec<_>>().join(", ")
        })
        .collect();
    let need_entry = pc.installed || pc.has_partition || pc.missed > 0;
    let entry = need_entry
        .then(internal_boot::entry_state)
        .filter(|e| !e.starts_with("not readable"));
    let encrypted = need_entry.then(internal_boot::partition_encrypted).flatten();
    let menu = (pc.missed > 0).then(|| MissedMenu {
        starts: pc.missed,
        entry: entry.clone().unwrap_or_default(),
        encrypted,
    });
    Facts {
        cards: adapters.iter().map(|a| (a.driver_desc.clone(), a.pci_device_id)).collect(),
        card_details,
        board: report::board_name(pc.board.maker, &from_bios("BaseBoardManufacturer"), &from_bios("BaseBoardProduct")),
        bios: report::bios_name(&from_bios("BIOSVersion"), &from_bios("BIOSReleaseDate")),
        windows: report::windows_name(&windows("ProductName"), &windows("DisplayVersion"), &windows("CurrentBuild")),
        driver,
        secure_boot: snapshot.secure_boot_enabled,
        key_added: snapshot.firmware_boot.secure_boot_cert_in_db,
        fast_boot: pc.fast_boot,
        version: pc.version.clone(),
        on_pc: pc.installed,
        menu,
        boot_entry: entry,
        partition_encrypted: encrypted,
        laptop: pc.laptop,
        awake: pc.switches.iter().find(|&&(s, _)| s == Switch::Awake).filter(|&&(_, on)| pc.laptop || on).map(|&(_, on)| on),
        hybrid: false,
        fast_startup: snapshot.fast_startup_resume,
        // Windows also notes the end of a Fast Startup as a wake-up, right after the start.
        slept: win32::get_last_wake_unix().zip(win32::last_start_unix()).is_some_and(|(wake, start)| wake > start + 180.0),
        from_stick: None,
        diagnostics: pc.diagnostics.clone(),
    }
}

/// The newest start in which an older version has unlocked a card, from a drive in this PC.
fn worked(logs: &[RunLogCandidate], installed: &str) -> Option<Worked> {
    let fits = |l: &&RunLogCandidate| {
        let older = l.version.as_deref().and_then(Older::find);
        l.internal && l.unlock_ok && older.is_some_and(|o| o.on_pc && o.tag != installed)
    };
    logs.iter().find(fits).map(|l| Worked { version: l.version.clone().unwrap_or_default(), date: sys::local_date(l.mtime_unix) })
}

/// True if the last automatic start of this version has unlocked the card. The start right after the
/// setup does not count, because the version from before may still have done it.
fn ran(logs: &[RunLogCandidate], version: &str) -> bool {
    logs.iter().find(|l| l.internal && l.dxe_run && l.version.as_deref() == Some(version)).is_some_and(|l| l.unlock_ok)
}

/// The older version that the user went back to.
pub fn choice() -> Option<Choice> {
    serde_json::from_value(model::load_user_config().extra.get(CHOICE)?.clone()).ok()
}

pub fn save_choice(choice: Option<&Choice>) {
    let folder = model::get_config_dir();
    let mut config = model::load_user_config_for_write(&folder);
    let known = config.extra.contains_key(CHOICE);
    match choice.and_then(|c| serde_json::to_value(c).ok()) {
        Some(value) => drop(config.extra.insert(CHOICE.into(), value)),
        None if known => drop(config.extra.remove(CHOICE)),
        None => return,
    }
    let _ = model::save_user_config_to(&folder, &config);
}

/// Result and error number of this start, and whether it stopped because the check for CSM was unclear.
/// Up to v3.0.4 the menu always stopped there, and v3.1.0 still did so on some laptops (#144). A stop of
/// an older menu must not keep anybody from the setup that solves it (#121).
fn this_start(code: &'static str, number: &'static str, log: Option<&RunLogCandidate>) -> (&'static str, &'static str, bool) {
    let unclear = code == "CSM_STOPPED" && log.is_some_and(|l| l.uncertain_csm);
    let outdated = log.and_then(|l| version_order(l.version.as_deref()?)).is_some_and(|v| v < ([3, 1, 1], false));
    if unclear && outdated { ("UNKNOWN", "E12", false) } else { (code, number, unclear) }
}

fn update_misses(missed: u32, step: Option<&str>, installed: &str) -> u32 {
    if logs::interrupted_setup(step) && is_newer(installed, VERSION_TAG) {
        missed.max(1)
    } else {
        missed
    }
}

fn decide_status<T: PartialOrd>(status: &str, installed: Option<T>, own: Option<T>) -> &str {
    match status {
        // This program is older than the unlock on the PC. It must never go back.
        "in_place_ok" | "reinstall_via_remove_recommended" | "unknown" if installed > own => "up_to_date",
        "unknown" if installed.is_some() && installed == own => "up_to_date",
        "unknown" if installed.is_some() => "in_place_ok",
        other => other,
    }
}

/// The driver that waits for the restart is the one of this program, or of a newer one.
/// `own_sha256`: of the driver next to this program. Without it the version decides.
fn is_prepared(waiting: &Path, own_sha256: Option<&str>) -> bool {
    let version = std::fs::read(waiting).ok().as_deref().and_then(internal_boot::driver_version).as_deref().and_then(version_order);
    let own = version_order(VERSION_TAG);
    version > own
        || match own_sha256 {
            Some(own) => install::sha256_file(waiting).is_ok_and(|(sha, _)| sha == own),
            None => version == own,
        }
}

pub fn switches(turing: bool) -> Vec<(Switch, bool)> {
    switches_with(turing,tweak::tweak_idle_guard("status",true).ok().and_then(|r|r.active))
}

fn switches_with(turing: bool, guard: Option<bool>) -> Vec<(Switch, bool)> {
    let unlock = logs::auto_unlock();
    let active = |report: Result<tweak::TweakReport, String>| report.ok().and_then(|r| r.active);
    let found = [
        (Switch::Unlock, (!unlock.folders.is_empty()).then_some(!unlock.paused)),
        (Switch::Hibernate, active(tweak::tweak_hibernate("status", true))),
        (Switch::Awake, guard),
        (Switch::Sleep, active(tweak::tweak_sleep_button("status", false, true))),
        (Switch::Gsp, if turing { active(tweak::tweak_gsp("status", true)) } else { None }),
    ];
    found.into_iter().filter_map(|(switch, on)| Some((switch, on?))).collect()
}

/// A value of the locked card that the Dashboard has saved. Only with one card, because the entry has no clear
/// owner otherwise. A value that this program has measured itself goes first.
fn before(cards: &[Card]) -> Option<f64> {
    let [card] = cards else { return None };
    let config = model::load_user_config();
    let saved = config.extra.get("baselines")?.as_object()?;
    saved.values().find_map(|entry| saved_speed(entry, &card.name))
}

fn saved_speed(entry: &serde_json::Value, card: &str) -> Option<f64> {
    let short = |name: &str| name.replace("NVIDIA ", "").replace("GeForce ", "");
    let fits = entry["stock"] == true && entry["test"] != "percent" && short(entry["gpu_name"].as_str()?) == short(card);
    entry["fp16"].as_f64().filter(|v| fits && *v > 0.0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_unclear_stop_of_an_older_menu_does_not_block_the_setup() {
        let log = |version: Option<&str>, unclear| RunLogCandidate { version: version.map(Into::into), uncertain_csm: unclear, csm_stopped: true, ..Default::default() };
        let start = |version, unclear| this_start("CSM_STOPPED", "E01", Some(&log(version, unclear)));
        for old in ["v3.0.0", "v3.0.4", "v3.1.0-test.1", "v3.1.0"] {
            assert_eq!(start(Some(old), true), ("UNKNOWN", "E12", false), "{old}");
            // CSM that is really on has to be turned off for every version.
            assert_eq!(start(Some(old), false), ("CSM_STOPPED", "E01", false), "{old}");
        }
        for stays in [Some("v3.1.1-test.1"), Some("v3.1.1"), Some("v3.2.0"), None] {
            assert_eq!(start(stays, true), ("CSM_STOPPED", "E01", true), "{stays:?}");
        }
        assert_eq!(this_start("UNLOCKED", "", Some(&log(Some("v3.0.4"), true))), ("UNLOCKED", "", false));
        assert_eq!(this_start("UNKNOWN", "E12", None), ("UNKNOWN", "E12", false));
    }

    #[test]
    fn consumer_blackwell_does_not_match_workstation_rtx_5000() {
        assert!(is_blackwell("NVIDIA GeForce RTX 5090 Laptop GPU",None));
        assert!(is_blackwell("Video",Some(0x2c05)));
        assert_eq!(model::catalog_name(0x2684),Some("RTX 4090"));
        assert_eq!(model::catalog_name(0x2c05),None);
        assert!(!is_blackwell("RTX 5000 Ada",None));
        assert!(!is_blackwell("RTX 4090",None));
    }
    use super::*;

    #[test]
    fn an_older_program_never_replaces_a_newer_unlock() {
        let (old, own, new) = (Some([2, 6, 0]), Some([3, 0, 0]), Some([3, 1, 0]));
        assert_eq!(decide_status("in_place_ok", new, own), "up_to_date");
        assert_eq!(decide_status("in_place_ok", old, own), "in_place_ok");
        // The same version can still be a different build.
        assert_eq!(decide_status("in_place_ok", own, own), "in_place_ok");
        assert_eq!(decide_status("unknown", own, own), "up_to_date");
        assert_eq!(decide_status("unknown", old, own), "in_place_ok");
        assert_eq!(decide_status("unknown", None, own), "unknown");
        assert_eq!(decide_status("installed_not_in_driver_order", new, own), "installed_not_in_driver_order");
        // A test version is older than the release that came out of it.
        assert_eq!(decide_status("unknown", version_order("v3.0.3-test.1"), version_order("v3.0.3")), "in_place_ok");
        assert_eq!(decide_status("in_place_ok", version_order("v3.0.4-test.1"), version_order("v3.0.3")), "up_to_date");
    }

    /// The registry and the driver can list two cards of the same kind in opposite order.
    #[test]
    fn two_cards_of_the_same_kind_are_told_apart_by_their_place() {
        assert_eq!((nvml_bus("00000000:2D:00.0"), nvml_bus("0000:01:00.0"), nvml_bus("")), (Some(45), Some(1), None));
        let (first, second) = ("bus 1", "bus 45");
        let both = [(Some(45), &second), (Some(1), &first)];
        assert_eq!((this_card(Some(1), false, &both), this_card(Some(45), false, &both)), (Some(&first), Some(&second)));
        // Rather nothing than something about the wrong card.
        assert_eq!((this_card(None, false, &both), this_card(Some(7), false, &both)), (None, None));
        assert_eq!(this_card(None, false, &[(None, &first), (None, &second)]), None);
        assert_eq!(this_card(Some(1), false, &[(Some(1), &first), (Some(1), &second)]), None);
        // The driver only sees one of the two.
        assert_eq!((this_card(None, false, &both[1..]), this_card(Some(1), false, &both[1..])), (None, Some(&first)));
        // A single card needs no place.
        assert_eq!((this_card(None, true, &both[1..]), this_card(None, true, &[])), (Some(&first), None::<&&str>));
    }

    #[test]
    fn only_a_waiting_driver_that_is_not_older_counts() {
        let file = std::env::temp_dir().join(format!("gu_waiting_{}", std::process::id()));
        let is_ready = |version: &str, same_file: Option<bool>| {
            std::fs::write(&file, format!("driver {version}\0")).unwrap();
            let sha = install::sha256_file(&file).unwrap().0;
            is_prepared(&file, same_file.map(|same| if same { sha } else { "0".repeat(64) }).as_deref())
        };
        assert!(is_ready(VERSION_TAG, None) && is_ready(VERSION_TAG, Some(true)));
        // Another build of the same version has to be copied first.
        assert!(!is_ready(VERSION_TAG, Some(false)));
        assert!(!is_ready("v2.6.0", None) && !is_ready("v2.6.0", Some(false)));
        assert!(!is_ready(&format!("{VERSION_TAG}-test.1"), None));
        // An older program does not replace what a newer one has prepared.
        assert!(is_ready("v99.0.0", None) && is_ready("v99.0.0", Some(false)));
        std::fs::remove_file(&file).unwrap();
        assert!(!is_prepared(&file, None));
    }

    #[test]
    fn consumed_update_only_suggests_retry_for_an_older_driver() {
        let step = Some("UEFI text countdown");
        assert_eq!(update_misses(0, step, "v3.0.4"), 1);
        assert_eq!(update_misses(2, step, "v3.0.4"), 2);
        for version in [VERSION_TAG, "v99.0.0", ""] {
            assert_eq!(update_misses(0, step, version), 0);
        }
        assert_eq!(update_misses(0, None, "v3.0.4"), 0);
    }

    #[test]
    fn the_version_is_read_from_the_driver() {
        let version_in = internal_boot::driver_version;
        assert_eq!(version_in(b"\0driver v1 v.2 v3.10.4\0rest").as_deref(), Some("v3.10.4"));
        assert_eq!(version_in(b"vv1.2 v3.0.3-test.1\0").as_deref(), Some("v3.0.3-test.1"));
        assert_eq!((version_in(b"nothing v"), version_in(b"v1.2.3.4 v1..2")), (None, None));
        let driver = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(r"..\..\bin\AdaUnlockDxe.efi")).unwrap();
        assert_eq!(version_in(&driver).as_deref(), Some(VERSION_TAG));
    }

    #[test]
    fn an_older_version_counts_only_if_it_unlocked_this_pc() {
        let log = |version: &str, unlock_ok: bool, internal: bool| RunLogCandidate {
            version: Some(version.into()),
            unlock_ok,
            internal,
            mtime_unix: 1_797_854_400.0,
            ..RunLogCandidate::default()
        };
        let found = |logs: &[RunLogCandidate]| worked(logs, "v3.0.0").map(|w| (w.version, w.date));
        let good = log("v2.6.0", true, true);
        assert_eq!(found(&[log("v3.0.0", false, true), good.clone()]), Some(("v2.6.0".into(), (2026, 12, 21))));
        // From a stick, not unlocked, or without the protection against interrupted starts.
        assert_eq!(found(&[log("v2.6.0", true, false), log("v2.6.0", false, true), log("v2.5.0", true, true)]), None);
        assert_eq!(worked(&[good], "v2.6.0"), None);

        // The one that was replaced: its last start by itself counts, not the one right after the setup.
        let by_itself = |unlock_ok: bool| RunLogCandidate { dxe_run: true, ..log("v3.0.0", unlock_ok, true) };
        assert!(ran(&[log("v3.0.0", true, true), by_itself(true)], "v3.0.0"));
        assert!(!ran(&[by_itself(false), by_itself(true)], "v3.0.0"));
        assert!(!ran(&[log("v3.0.0", true, true)], "v3.0.0"));
    }

    #[test]
    fn the_monitor_hint_stays_after_the_unlock_switched_itself_off() {
        let log = |gops_not_found: bool, dxe_auto_disabled: bool| RunLogCandidate { gops_not_found, dxe_auto_disabled, ..RunLogCandidate::default() };
        assert!(no_display(&[log(true, false)]) && no_display(&[log(false, true), log(true, false)]));
        // An older start with another reason says nothing.
        assert!(!no_display(&[log(false, false), log(true, false)]) && !no_display(&[log(false, true)]) && !no_display(&[]));
        let menu = RunLogCandidate { menu_action_only: true, ..RunLogCandidate::default() };
        assert!(no_display(&[menu, log(true, false)]));
    }

    #[test]
    fn a_damaged_file_is_replaced_where_it_is() {
        let log = |files_damaged: bool, internal: bool, dxe_run: bool| RunLogCandidate { files_damaged, internal, dxe_run, ..RunLogCandidate::default() };
        assert_eq!(damaged(&[log(true, false, false)]), Some(true));
        // The driver of this PC also counts if its log is on a stick that was plugged in.
        assert_eq!((damaged(&[log(true, true, false)]), damaged(&[log(true, false, true)])), (Some(false), Some(false)));
        // Only the newest start counts, but not one where the menu only set something up.
        assert_eq!((damaged(&[log(false, true, true), log(true, true, true)]), damaged(&[])), (None, None));
        let menu = RunLogCandidate { menu_action_only: true, ..log(false, true, false) };
        assert_eq!(damaged(&[menu, log(true, true, true)]), Some(false));
    }


    #[test]
    fn only_a_value_of_the_locked_card_is_a_before() {
        let entry = |stock: bool, test: &str| serde_json::json!({"gpu_name": "NVIDIA GeForce RTX 4090", "fp16": 149.2, "stock": stock, "test": test});
        assert_eq!(saved_speed(&entry(true, "pytorch"), "NVIDIA GeForce RTX 4090"), Some(149.2));
        assert_eq!(saved_speed(&entry(false, "pytorch"), "NVIDIA GeForce RTX 4090"), None);
        assert_eq!(saved_speed(&entry(true, "percent"), "NVIDIA GeForce RTX 4090"), None);
        assert_eq!(saved_speed(&entry(true, "pytorch"), "NVIDIA GeForce RTX 4080"), None);
    }

    /// Shows what the program sees on this PC. Only reads.
    #[test]
    #[ignore]
    fn this_pc() {
        println!("{:#?}", look(Some(&Path::new(env!("CARGO_MANIFEST_DIR")).join(r"..\.."))));
        let (pc,scan) = snapshot(None);
        println!("without files: {}\n{:#?}", pc.status, facts(&pc,&scan));
    }
}
