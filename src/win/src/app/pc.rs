//! Reads the state of this PC for the start page.
use crate::plan::{parse_version, Board, Card, Drive, Pc, Switch};
use gpu_unlock::model::{self, VERSION_TAG};
use gpu_unlock::preflight::{collect_preflight_report, PreflightReport};
use gpu_unlock::{disks, logs, tweak, win32};
use std::path::Path;

pub fn look(files: Option<&Path>) -> Pc {
    let report = collect_preflight_report(files);
    let turing = |a: &win32::DisplayAdapterInfo| a.arch_family.as_deref() == Some("Turing");
    let cards: Vec<Card> = report
        .display_adapters
        .iter()
        .map(|a| Card {
            name: a.driver_desc.clone(),
            supported: a.arch_family.is_some(),
            needs_gsp: turing(a) && a.enable_gpu_firmware != Some(1),
        })
        .collect();
    let has_partition = report.internal_esp.has_gpu_unlock_partition;
    let drives = if has_partition { Vec::new() } else { disks::drives_with_space() };
    let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
    let maker = win32::reg_read_hklm_sz(r"HARDWARE\DESCRIPTION\System\BIOS", "BaseBoardManufacturer");
    Pc {
        before: before(&cards),
        uefi: report.firmware.is_uefi,
        key_missing: report.firmware_boot.secure_boot_blocks,
        status: status(&report),
        installed: report.stickless_status.installed_on_disk || report.stickless_status.adaunlock_in_driver_order,
        paused: report.dxe_safety.disable_flag_present,
        boot: report.boot_result.code,
        boot_number: report.boot_result.number,
        has_log: report.firmware_boot.has_current_boot_log_proof,
        fast_boot: report.firmware_boot.fast_boot_suspected,
        bitlocker: report.bitlocker_c.active == Some(true),
        modern_standby: report.acpi_s3.s0ix_active,
        laptop: report.mobile_platform,
        has_partition,
        drives: drives
            .into_iter()
            .map(|d| Drive { letter: d.letter.into(), label: d.label, free_gb: gb(d.free_bytes), total_gb: gb(d.total_bytes) })
            .collect(),
        switches: switches(report.display_adapters.iter().any(turing)),
        board: Board::from_maker(&maker.unwrap_or_default()),
        cards,
    }
}

/// Without the files of this version, or if the PC has a newer one, the version in the driver decides.
fn status(report: &PreflightReport) -> String {
    let found = &report.stickless_status;
    let driver = found.active_binary.as_ref().and_then(|p| std::fs::read(p).ok());
    decide_status(&found.status, driver.as_deref().and_then(version_in), parse_version(VERSION_TAG)).to_string()
}

fn decide_status(status: &str, installed: Option<[u32; 3]>, own: Option<[u32; 3]>) -> &str {
    match status {
        // This program is older than the unlock on the PC. It must never go back.
        "in_place_ok" | "reinstall_via_remove_recommended" | "unknown" if installed > own => "up_to_date",
        "unknown" if installed.is_some() && installed == own => "up_to_date",
        "unknown" if installed.is_some() => "in_place_ok",
        other => other,
    }
}

/// The text v3.0.0 in the driver file.
fn version_in(driver: &[u8]) -> Option<[u32; 3]> {
    let is_part = |b: &u8| b.is_ascii_digit() || *b == b'.';
    (0..driver.len()).filter(|&i| driver[i] == b'v').find_map(|i| {
        let len = driver[i + 1..].iter().take(20).take_while(|b| is_part(b)).count();
        parse_version(std::str::from_utf8(&driver[i..i + 1 + len]).ok()?)
    })
}

pub fn switches(turing: bool) -> Vec<(Switch, bool)> {
    let unlock = logs::auto_unlock();
    let active = |report: Result<tweak::TweakReport, String>| report.ok().and_then(|r| r.active);
    // Hibernation itself may be on for other reasons, so the button on the desktop counts.
    let button = tweak::tweak_hibernate("status", false, true).ok().map(|r| r.affected.iter().any(|p| Path::new(p).is_file()));
    let found = [
        (Switch::Unlock, (!unlock.folders.is_empty()).then_some(!unlock.paused)),
        (Switch::Hibernate, button),
        (Switch::Awake, active(tweak::tweak_idle_guard("status", true))),
        (Switch::Sleep, active(tweak::tweak_sleep_button("status", false, true))),
        (Switch::Gsp, if turing { active(tweak::tweak_gsp("status", true)) } else { None }),
    ];
    found.into_iter().filter_map(|(switch, on)| Some((switch, on?))).collect()
}

/// A value of the locked card that the Dashboard has saved. Only with one card, because the entry has no clear owner otherwise.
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
    }

    #[test]
    fn the_version_is_read_from_the_driver() {
        assert_eq!(version_in(b"\0driver v1 v.2 v3.10.4\0rest"), Some([3, 10, 4]));
        assert_eq!(version_in(b"nothing v"), None);
        let driver = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(r"..\..\bin\AdaUnlockDxe.efi")).unwrap();
        assert_eq!(version_in(&driver), parse_version(VERSION_TAG));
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
        println!("without files: {}", look(None).status);
    }
}
