//! Setup without a USB stick: puts the boot menu on the internal GPU_UNLOCK partition and asks
//! the firmware to start it once (BootNext). Windows stays first in BootOrder, so the start
//! after that is a normal one again, even if nothing was installed.
//! RTX 20 cards need so little space that the boot partition of Windows is enough for them.
use crate::install::{
    build_usb_manifest, compute_net_required_bytes, discover_repo_root, format_rollback_details,
    resolve_boot_lang_preset, ManifestEntry, TxJournal,
};
use crate::win32::{self, EFI_GLOBAL_VARIABLE_GUID};
use crate::{disks, install, logs, preflight};
use serde::Serialize;
use std::collections::BTreeSet;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Not \EFI\BOOT\BOOTX64.EFI: firmware starts that name by itself, this one only on request.
pub const APP_DESTINATION: &str = "EFI\\GPU-UNLOCK\\GpuUnlock.efi";
const APP_FILE_PATH: &str = "\\EFI\\GPU-UNLOCK\\GpuUnlock.efi";
/// One-time permission for the boot menu to install without a typed INSTALL, see GuTakeAutoInstall
/// in src/boot_io.c. The menu deletes it before it uses it.
pub const AUTO_INSTALL_FLAG: &str = "GPU-UNLOCK\\AUTOINST.FLG";
const STAGED_DRIVER: &str = "EFI\\BOOT\\AdaUnlockDxe.efi";
pub const KEY_FILE: &str = "AdaUnlock_SecureBoot.cer";
const ENTRY_NAME: &str = "GPU Unlock Setup";
const BOOT_SCAN_SLOTS: u16 = 256;
/// Non-volatile, boot service and runtime access.
const BOOT_VAR_ATTRS: u32 = 7;
const FREE_SPACE_MARGIN: u64 = 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct InternalSetupReport {
    pub ok: bool,
    pub dry_run: bool,
    pub volume: String,
    pub total_files: usize,
    pub total_bytes: u64,
    pub boot_entry: Option<String>,
    pub boot_next_set: bool,
    /// The boot menu installs by itself after 10 seconds and unlocks in the same start.
    pub auto_install: bool,
    /// Secure Boot does not know the key yet. The next step is in the BIOS.
    pub needs_key: bool,
    pub message: String,
}

/// UEFI variables, so that the tests can use a plain map instead of the real firmware.
pub trait EfiVars {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String>;
    /// Empty data deletes the variable.
    fn set(&mut self, name: &str, data: &[u8]) -> Result<(), String>;
}

pub struct FirmwareVars<'a>(pub &'a win32::SystemEnvPrivilege);

impl EfiVars for FirmwareVars<'_> {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        Ok(win32::read_efi_variable(self.0, EFI_GLOBAL_VARIABLE_GUID, name)?.map(|(data, _)| data))
    }
    fn set(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
        win32::write_efi_variable(self.0, EFI_GLOBAL_VARIABLE_GUID, name, BOOT_VAR_ATTRS, data)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GptPartition {
    pub number: u32,
    pub first_lba: u64,
    pub sectors: u64,
    pub guid: [u8; 16],
}

fn le_u32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn le_u64(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// Finds the GPT entry that starts at `offset`. The firmware wants the position in the table as
/// the partition number, which is not always the number that Windows shows.
pub fn find_gpt_partition<R: Read + Seek>(disk: &mut R, offset: u64) -> Result<GptPartition, String> {
    let io = |e: std::io::Error| format!("Cannot read the partition table: {e}");
    let mut head = vec![0u8; 8192];
    disk.seek(SeekFrom::Start(0)).map_err(io)?;
    disk.read_exact(&mut head).map_err(io)?;
    // A copied disk can still have the old header of the other sector size.
    let mut result = Err("The disk has no GPT partition table.".to_string());
    for sector in [512usize, 4096].into_iter().filter(|&s| head[s..].starts_with(b"EFI PART")) {
        result = find_in_table(disk, &head[sector..], sector, offset);
        if result.is_ok() {
            break;
        }
    }
    result
}

fn find_in_table<R: Read + Seek>(disk: &mut R, header: &[u8], sector: usize, offset: u64) -> Result<GptPartition, String> {
    let io = |e: std::io::Error| format!("Cannot read the partition table: {e}");
    let bad = || "The GPT partition table is not readable.".to_string();
    let table_lba = le_u64(header, 72).ok_or_else(bad)?;
    let count = le_u32(header, 80).ok_or_else(bad)? as usize;
    let entry_size = le_u32(header, 84).ok_or_else(bad)? as usize;
    if table_lba < 2 || count == 0 || count > 1024 || !(128..=4096).contains(&entry_size) {
        return Err(bad());
    }
    // Raw disks can only be read in whole sectors.
    let mut table = vec![0u8; (count * entry_size).div_ceil(sector) * sector];
    let table_at = table_lba.checked_mul(sector as u64).ok_or_else(bad)?;
    disk.seek(SeekFrom::Start(table_at)).map_err(io)?;
    disk.read_exact(&mut table).map_err(io)?;
    let mut used = 0;
    for (index, entry) in table.chunks_exact(entry_size).take(count).enumerate() {
        if entry[..16].iter().all(|&b| b == 0) {
            continue;
        }
        used += 1;
        let first = le_u64(entry, 32).ok_or_else(bad)?;
        let last = le_u64(entry, 40).ok_or_else(bad)?;
        if first.checked_mul(sector as u64) == Some(offset) && last >= first {
            return Ok(GptPartition {
                number: index as u32 + 1,
                first_lba: first,
                sectors: last - first + 1,
                guid: entry[16..32].try_into().map_err(|_| bad())?,
            });
        }
    }
    Err(format!("The GPU_UNLOCK partition was not found in the partition table (offset {offset}, sector size {sector}, {used} entries)."))
}

/// The place of the partition for the boot entry. Windows also knows it if its own copy of the table is the
/// better one, for example because the first one on the disk is damaged (issues #154 and #165).
fn locate_partition(
    offset: u64,
    mut table: impl FnMut() -> Result<GptPartition, String>,
    windows: impl FnOnce() -> Option<(u64, GptPartition)>,
) -> Result<GptPartition, String> {
    let error = match table() {
        Ok(found) => return Ok(found),
        Err(error) => error,
    };
    match windows() {
        Some((at, part)) if at == offset && part.guid != [0; 16] && part.number > 0 && part.sectors > 0 => Ok(part),
        Some((at, _)) => Err(format!("{error} Windows says offset {at}.")),
        None => Err(format!("{error} Windows does not know it either.")),
    }
}

/// EFI_LOAD_OPTION with the short HD(...)/File(...) path that every UEFI firmware must accept.
pub fn build_load_option(part: &GptPartition) -> Vec<u8> {
    let utf16 = |s: &str| -> Vec<u8> {
        s.encode_utf16().chain(std::iter::once(0)).flat_map(u16::to_le_bytes).collect()
    };
    let mut path = vec![0x04, 0x01, 42, 0]; // media device path, hard drive
    path.extend_from_slice(&part.number.to_le_bytes());
    path.extend_from_slice(&part.first_lba.to_le_bytes());
    path.extend_from_slice(&part.sectors.to_le_bytes());
    path.extend_from_slice(&part.guid);
    path.extend_from_slice(&[2, 2]); // GPT, signature is the partition GUID
    let file = utf16(APP_FILE_PATH);
    path.extend_from_slice(&[0x04, 0x04]); // media device path, file path
    path.extend_from_slice(&(file.len() as u16 + 4).to_le_bytes());
    path.extend_from_slice(&file);
    path.extend_from_slice(&[0x7f, 0xff, 4, 0]);

    let mut option = 1u32.to_le_bytes().to_vec(); // LOAD_OPTION_ACTIVE
    option.extend_from_slice(&(path.len() as u16).to_le_bytes());
    option.extend_from_slice(&utf16(ENTRY_NAME));
    option.extend_from_slice(&path);
    option
}

fn is_own_entry(option: &[u8]) -> bool {
    win32::parse_efi_load_option(option).is_some_and(|o| {
        o.description == ENTRY_NAME && o.file_path.eq_ignore_ascii_case(APP_FILE_PATH)
    })
}

fn entry_name(slot: u16) -> String {
    format!("Boot{slot:04X}")
}

fn parse_order(raw: &[u8]) -> Vec<u16> {
    raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect()
}

fn order_bytes(order: &[u16]) -> Vec<u8> {
    order.iter().flat_map(|s| s.to_le_bytes()).collect()
}

/// Our own entries and the first free slot. A read error stops the scan: a slot that cannot be
/// read must never count as free.
fn scan_entries(vars: &dyn EfiVars, order: &[u16]) -> Result<(Vec<u16>, Option<u16>), String> {
    let slots: BTreeSet<u16> = (0..BOOT_SCAN_SLOTS).chain(order.iter().copied()).collect();
    let (mut own, mut free) = (Vec::new(), None);
    for slot in slots {
        match vars.get(&entry_name(slot))? {
            Some(data) if is_own_entry(&data) => own.push(slot),
            Some(_) => {}
            None if free.is_none() && slot < BOOT_SCAN_SLOTS && !order.contains(&slot) => free = Some(slot),
            None => {}
        }
    }
    Ok((own, free))
}

/// Writes a variable and reads it back, because some firmware reports success without saving.
pub fn set_verified(vars: &mut dyn EfiVars, name: &str, data: &[u8]) -> Result<(), String> {
    vars.set(name, data)?;
    if vars.get(name)?.unwrap_or_default() != data {
        return Err(format!("The mainboard did not save the UEFI variable {name}."));
    }
    Ok(())
}

/// Creates or updates our Boot#### entry and sets BootNext to it. The entry goes to the END of
/// BootOrder, because some firmware ignores or deletes entries that are not listed there.
/// If one step fails, every variable gets its old value back.
pub fn register_boot_once(vars: &mut dyn EfiVars, option: &[u8]) -> Result<String, String> {
    let old_order = vars.get("BootOrder")?.unwrap_or_default();
    let order = parse_order(&old_order);
    let (own, free) = scan_entries(vars, &order)?;
    let slot = own.first().copied().or(free).ok_or("There is no free UEFI boot entry.")?;
    let name = entry_name(slot);

    let mut wanted = vec![(name.clone(), option.to_vec())];
    if !order.contains(&slot) {
        let mut new_order = order;
        new_order.push(slot);
        wanted.push(("BootOrder".to_string(), order_bytes(&new_order)));
    }
    wanted.push(("BootNext".to_string(), slot.to_le_bytes().to_vec()));

    let mut undo: Vec<(String, Vec<u8>)> = Vec::new();
    for (var, data) in &wanted {
        let old = vars.get(var)?.unwrap_or_default();
        if old == *data {
            continue;
        }
        undo.push((var.clone(), old));
        if let Err(e) = set_verified(vars, var, data) {
            let mut stuck = Vec::new();
            for (var, old) in undo.iter().rev() {
                let unchanged = vars.get(var).map(Option::unwrap_or_default).as_ref() == Ok(old);
                if !unchanged && set_verified(vars, var, old).is_err() {
                    stuck.push(var.as_str());
                }
            }
            return Err(if stuck.is_empty() {
                format!("{e} Nothing was changed.")
            } else {
                format!("{e} Could not restore: {}.", stuck.join(", "))
            });
        }
    }
    Ok(name)
}

/// Removes our Boot#### entries again, first from BootNext and BootOrder. Returns their names.
pub fn remove_boot_entries(vars: &mut dyn EfiVars, dry_run: bool) -> Result<Vec<String>, String> {
    let raw_order = vars.get("BootOrder")?.unwrap_or_default();
    let order = parse_order(&raw_order);
    let (own, _) = scan_entries(vars, &order)?;
    if !dry_run && !own.is_empty() {
        let next = vars.get("BootNext")?.map(|raw| parse_order(&raw)).unwrap_or_default();
        if next.first().is_some_and(|slot| own.contains(slot)) {
            vars.set("BootNext", &[])?;
        }
        let kept: Vec<u16> = order.iter().copied().filter(|slot| !own.contains(slot)).collect();
        if kept != order {
            set_verified(vars, "BootOrder", &order_bytes(&kept))?;
        }
        for &slot in &own {
            vars.set(&entry_name(slot), &[])?;
        }
    }
    Ok(own.into_iter().map(entry_name).collect())
}

/// For a report: is our entry there, does the firmware list it, and is it still due? Only reads.
fn describe_entries(vars: &dyn EfiVars) -> Result<String, String> {
    let order = parse_order(&vars.get("BootOrder")?.unwrap_or_default());
    let (own, _) = scan_entries(vars, &order)?;
    let next = vars.get("BootNext")?.and_then(|raw| parse_order(&raw).first().copied());
    let next = match next {
        Some(slot) if own.contains(&slot) => "BootNext is still set",
        Some(_) => "BootNext points to something else",
        None => "BootNext is used up",
    };
    let entries: Vec<String> = own
        .iter()
        .map(|slot| match order.iter().position(|s| s == slot) {
            Some(at) => format!("{} is number {} of {} in BootOrder", entry_name(*slot), at + 1, order.len()),
            None => format!("{} is not in BootOrder", entry_name(*slot)),
        })
        .collect();
    let found = if entries.is_empty() { format!("\"{ENTRY_NAME}\" is missing ({} other entries in BootOrder)", order.len()) } else { entries.join(", ") };
    Ok(format!("{found}, {next}"))
}

/// Short summary of UEFI `DriverOrder` status for problem reports and `BOOT_LOG_INFO.txt` (read-only).
pub fn format_driver_order_state(st: &crate::install::DriverOrderStatus) -> String {
    match st.status.as_str() {
        "present_in_order" => format!("DriverOrder: {} ({} total)", st.adaunlock_slots_in_order.join(", "), st.driver_order_entries.len()),
        "not_in_order" => format!("DriverOrder: missing ({} other)", st.driver_order_entries.len()),
        "not_present" => "DriverOrder: empty/missing".into(),
        _ => "DriverOrder: read error".into(),
    }
}

/// The same for this PC (BootOrder/BootNext plus DriverOrder).
pub fn entry_state() -> String {
    let state = win32::SystemEnvPrivilege::acquire().and_then(|privilege| {
        let boot = describe_entries(&FirmwareVars(&privilege))?;
        let driver = format_driver_order_state(&crate::install::read_driver_order_status_with_priv(&privilege));
        Ok(format!("{boot}; {driver}"))
    });
    state.unwrap_or_else(|e| format!("not readable ({e})"))
}

/// A setup that still waits is over then, and so is the pause for it.
pub fn uninstall_boot_entries(privilege: &win32::SystemEnvPrivilege, dry_run: bool) -> Result<Vec<String>, String> {
    if !dry_run {
        logs::auto_unlock().end_pause_once();
    }
    remove_boot_entries(&mut FirmwareVars(privilege), dry_run)
}

/// Only what the boot menu needs. The new driver is staged next to it and not in \EFI\Drivers,
/// so an automatic unlock that is already installed keeps its file until the user confirms [I].
/// The key for Secure Boot is there too, because the BIOS can only read it from such a partition.
fn internal_manifest(usb: Vec<ManifestEntry>, turing_only: bool) -> Vec<ManifestEntry> {
    usb.into_iter()
        .filter_map(|mut entry| {
            if entry.destination.eq_ignore_ascii_case("EFI\\BOOT\\BOOTX64.EFI") {
                entry.destination = APP_DESTINATION.to_string();
            } else if entry.destination.contains("-ASSETS\\") {
                if turing_only && !entry.destination.starts_with("TU102-ASSETS\\") {
                    return None;
                }
            } else if entry.destination != STAGED_DRIVER && entry.destination != KEY_FILE {
                return None;
            }
            Some(entry)
        })
        .collect()
}

fn deploy(root: &Path, manifest: &[ManifestEntry], lang: &str) -> Result<(), String> {
    let mut tx = TxJournal::new_with_root("internal", Some(root.to_path_buf()))?;
    let result = manifest
        .iter()
        .filter(|e| !e.matches(&root.join(&e.destination)))
        .try_for_each(|e| tx.stage_verified_copy(&e.source_path, &e.sha256, &root.join(&e.destination)))
        .and_then(|()| tx.write_text_file(&root.join("EFI\\BOOT\\lang.cfg"), &format!("{lang}\n")));
    if let Err(e) = result {
        let rollback = tx.rollback();
        return Err(format_rollback_details(&e, &rollback));
    }
    tx.commit();
    Ok(())
}

const MISSED_STARTS: &str = "Starts without the boot menu: ";

// The menu then uses the plain text of the BIOS and no graphics.
const UPDATE_PREFIX: &str = "GU-TEXT-UPDATE";

/// Windows also counts in the flag how often the menu did
/// not open. The count is gone as soon as the menu has started once, because it deletes the file.
fn allow_auto_install(root: &Path, windows_start_unix: Option<f64>, plain_text: bool) -> Result<(), String> {
    use std::io::Write;
    let path = root.join(AUTO_INSTALL_FLAG);
    let missed = missed_starts(&path, windows_start_unix).max(noted_misses(&path));
    let write = || -> std::io::Result<()> {
        std::fs::create_dir_all(path.parent().unwrap_or(root))?;
        let mut file = std::fs::File::create(&path)?;
        if plain_text { write!(file, "{UPDATE_PREFIX}\r\n")?; }
        write!(file, "One installation without typing INSTALL, confirmed in Windows.\r\n{MISSED_STARTS}{missed}\r\n")?;
        file.sync_all()
    };
    write().map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

/// A driver that runs before the menu reconnects the display, and then the graphics could freeze (#117).
/// So it rests for this one start. If nobody knows whether it does, the menu goes without graphics.
fn needs_plain_text(froze: bool, driver: &install::DriverOrderStatus, rest: impl FnOnce() -> Result<(), String>) -> bool {
    froze || driver.error.is_some() || driver.adaunlock_in_driver_order && rest().is_err()
}

/// The count from before the last setup.
fn noted_misses(flag: &Path) -> u32 {
    let text = std::fs::read_to_string(flag).unwrap_or_default();
    text.lines().find_map(|l| l.strip_prefix(MISSED_STARTS)?.trim().parse().ok()).unwrap_or(0).min(99)
}

/// How often the PC has started without the boot menu, although a confirmed setup is waiting.
fn missed_starts(flag: &Path, windows_start_unix: Option<f64>) -> u32 {
    if waited_through_start(flag, windows_start_unix) { noted_misses(flag) + 1 } else { 0 }
}

/// Greater than 0 if a confirmed setup from before this start is still waiting, so the boot menu did not open.
pub fn menu_missed(windows_start_unix: Option<f64>) -> u32 {
    any_target().map_or(0, |t| missed_starts(&Path::new(&t.root).join(AUTO_INSTALL_FLAG), windows_start_unix))
}

/// `missed` from `menu_missed()`, or 0 if a log proves that the setup is done although its file is still there (#83).
pub fn menu_missed_unless_dxe_unlocked(missed: u32, logs: &[crate::logs::RunLogCandidate]) -> u32 {
    let Some(target) = any_target().filter(|_| missed > 0) else { return missed };
    let root = Path::new(&target.root);
    let prepared = std::fs::read(root.join(STAGED_DRIVER)).ok().as_deref().and_then(driver_version);
    if prepared_has_run(written_at(&root.join(AUTO_INSTALL_FLAG)), prepared.as_deref(), logs) { 0 } else { missed }
}

/// Only the unlock menu deletes AUTOINST.FLG. If the prepared driver has unlocked the card after that file was written,
/// the menu has set it up. That stays true at every later start. A driver of another version is the one from before,
/// so the menu did not open and the update is still missing. If the prepared driver is gone or not readable, no log
/// is a proof, and the next setup copies it again.
fn prepared_has_run(flag_unix: Option<f64>, prepared: Option<&str>, logs: &[crate::logs::RunLogCandidate]) -> bool {
    let Some(flag) = flag_unix else { return false };
    logs.iter().any(|l| {
        let same = prepared.is_some_and(|p| l.version.as_deref() == Some(p));
        l.internal && l.dxe_run && l.unlock_ok && same && l.mtime_unix >= flag - FAT32_STEP_SECS
    })
}

/// The version in a driver file, for example v3.0.0 or v3.0.0-test.1.
pub fn driver_version(driver: &[u8]) -> Option<String> {
    let is_part = |b: &u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-');
    (0..driver.len()).filter(|&i| driver[i] == b'v').find_map(|i| {
        let len = driver[i + 1..].iter().take(24).take_while(|b| is_part(b)).count();
        let version = std::str::from_utf8(&driver[i..i + 1 + len]).ok()?;
        let plain = version[1..].split('-').next()?;
        let numbers = plain.split('.').filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())).count();
        (numbers == 3 && plain.split('.').count() == 3).then(|| version.to_string())
    })
}

/// The driver of a setup that Windows has done since this start. The next start installs it.
pub fn waiting_driver() -> Option<PathBuf> {
    let root = PathBuf::from(any_target()?.root);
    let waits = is_before_restart(&root.join(AUTO_INSTALL_FLAG), win32::last_start_unix());
    waits.then(|| root.join(STAGED_DRIVER)).filter(|driver| driver.is_file())
}

/// FAT32 only stores every second second. A restart takes longer than that.
const FAT32_STEP_SECS: f64 = 2.0;

fn waited_through_start(flag: &Path, windows_start_unix: Option<f64>) -> bool {
    matches!((written_at(flag), windows_start_unix), (Some(written), Some(start)) if written + FAT32_STEP_SECS < start)
}

fn is_before_restart(flag: &Path, windows_start_unix: Option<f64>) -> bool {
    matches!((written_at(flag), windows_start_unix), (Some(written), Some(start)) if written + FAT32_STEP_SECS >= start)
}

fn written_at(file: &Path) -> Option<f64> {
    let time = std::fs::metadata(file).and_then(|m| m.modified()).ok()?;
    time.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs_f64())
}

struct Target {
    root: String,
    name: &'static str,
    /// The boot partition of Windows, so it only gets the files for RTX 20 cards.
    turing_only: bool,
}

/// The extra partition. A PC with only RTX 20 cards can do without it.
fn find_target() -> Result<Target, String> {
    target(|volume| is_encrypted(volume) == Some(true))
}

/// The same, only to read the files. It does not matter if the BIOS can read them too.
fn any_target() -> Option<Target> {
    target(|_| false).ok()
}

/// True if Windows has encrypted the extra partition, so the BIOS cannot read it. None if it is not known.
pub fn partition_encrypted() -> Option<bool> {
    let mut known = win32::enumerate_log_roots().into_iter().filter(is_unlock_volume).filter_map(|v| is_encrypted(&v.root_path)).peekable();
    known.peek()?;
    Some(known.any(|encrypted| encrypted))
}

/// Windows does not tell the state of a volume without a drive letter, so the first sector decides.
/// Only an administrator can read it.
fn is_encrypted(volume: &str) -> Option<bool> {
    let first_sector = || {
        let (disk, offset) = win32::query_volume_disk_offset(volume)?;
        let mut raw = std::fs::File::open(format!(r"\\.\PhysicalDrive{disk}")).ok()?;
        // Raw disks can only be read in whole sectors.
        let mut sector = vec![0u8; 4096];
        raw.seek(SeekFrom::Start(offset)).ok()?;
        raw.read_exact(&mut sector).ok()?;
        Some(is_bitlocker_sector(&sector))
    };
    first_sector().or_else(|| win32::get_bitlocker_status(volume).active)
}

/// The start of a volume with BitLocker. On FAT32 it still looks like FAT32, only the ID of BitLocker is in it.
fn is_bitlocker_sector(sector: &[u8]) -> bool {
    // {4967d63b-2e29-4ad8-8399-f6a339e3d001}, and {92a84d3b-dd80-4d0e-9e4e-b1e3284eaed8} if only the used space is encrypted.
    const IDS: [[u8; 16]; 2] = [
        [0x3b, 0xd6, 0x67, 0x49, 0x29, 0x2e, 0xd8, 0x4a, 0x83, 0x99, 0xf6, 0xa3, 0x39, 0xe3, 0xd0, 0x01],
        [0x3b, 0x4d, 0xa8, 0x92, 0x80, 0xdd, 0x0e, 0x4d, 0x9e, 0x4e, 0xb1, 0xe3, 0x28, 0x4e, 0xae, 0xd8],
    ];
    let start = &sector[..sector.len().min(512)];
    start.get(3..11) == Some(b"-FVE-FS-") || start.windows(16).any(|w| IDS.iter().any(|id| w == id))
}

/// True for the error of a setup that stopped, because there is more than one extra partition.
pub fn is_several_error(message: &str) -> bool {
    message.contains(KEEP_ONE)
}

/// True for the error of a setup that stopped, because Windows has encrypted the extra partition.
pub fn is_encrypted_error(message: &str) -> bool {
    message.contains(ENCRYPTED)
}

const ENCRYPTED: &str = "it is encrypted with BitLocker";
const KEEP_ONE: &str = "Please keep only one.";

fn target(encrypted: impl Fn(&str) -> bool) -> Result<Target, String> {
    if let Some(root) = find_unlock_volume_checked(win32::enumerate_log_roots(), encrypted)? {
        return Ok(Target { root, name: "GPU_UNLOCK", turing_only: false });
    }
    let boot_partition = || disks::windows_boot_partition().filter(|_| preflight::turing_only(&win32::enumerate_nvidia_display_adapters()));
    match boot_partition() {
        Some((root, _)) => Ok(Target { root, name: "Windows boot", turing_only: true }),
        None => Err("No internal GPU_UNLOCK partition found. Create it first: gpu-unlock.exe install partition --yes".into()),
    }
}

/// The one internal FAT32 volume named GPU_UNLOCK. USB sticks have the same name and never count.
#[cfg(test)]
fn find_unlock_volume(volumes: Vec<win32::VolumeRoot>) -> Result<Option<String>, String> {
    find_unlock_volume_checked(volumes, |_| false)
}

/// How many extra partitions this PC has. With more than one nobody knows which one the BIOS should use.
pub fn partition_count() -> usize {
    win32::enumerate_log_roots().iter().filter(|v| is_unlock_volume(v)).count()
}

/// It still counts as FAT32 if Windows has encrypted it.
fn is_unlock_volume(v: &win32::VolumeRoot) -> bool {
    let is_internal_fixed = v.drive_type == win32::DRIVE_FIXED_TYPE && v.bus_type.is_some_and(|bus| bus != win32::BUS_TYPE_USB);
    is_internal_fixed && v.filesystem.eq_ignore_ascii_case("FAT32") && matches!(v.volume_label.trim().to_ascii_uppercase().as_str(), "GPU_UNLOCK" | "UNLOCK_ESP")
}

fn find_unlock_volume_checked(
    volumes: Vec<win32::VolumeRoot>,
    is_encrypted: impl Fn(&str) -> bool,
) -> Result<Option<String>, String> {
    let mut found: Vec<_> = volumes.into_iter().filter(is_unlock_volume).collect();
    // First, because removing the unlock deletes none of them. It would only lead back here.
    if found.len() > 1 {
        return Err(format!("Found {} internal partitions named GPU_UNLOCK. {KEEP_ONE}", found.len()));
    }
    let Some(volume) = found.pop() else { return Ok(None) };
    if is_encrypted(&volume.root_path) {
        return Err(format!(
            "Found an internal GPU_UNLOCK partition ({}), but {ENCRYPTED}. Turn Secure Boot off temporarily, decrypt or remove that GPU_UNLOCK partition, run setup again, then turn Secure Boot back on with AdaUnlock_SecureBoot.cer.",
            volume.root_path
        ));
    }
    Ok(Some(volume.root_path))
}

/// `key_follows`: the user goes to the BIOS next, so a missing key for Secure Boot does not stop the setup.
/// `froze`: the menu of the last try froze, so this one goes without graphics.
pub fn install_internal(repo: Option<&Path>, assume_yes: bool, dry_run: bool, key_follows: bool, froze: bool) -> Result<InternalSetupReport, String> {
    if !win32::get_firmware_mode().is_uefi {
        return Err("Windows runs in legacy BIOS mode (CSM). Setup without a USB stick needs UEFI.".into());
    }
    let Target { root: volume, name, turing_only } = find_target()?;
    let manifest = internal_manifest(build_usb_manifest(&discover_repo_root(repo)?, None)?, turing_only);
    let total_bytes = manifest.iter().map(|e| e.size_bytes).sum();
    let root = PathBuf::from(&volume);
    let needed = compute_net_required_bytes(&root, &manifest) + FREE_SPACE_MARGIN;
    let free = win32::query_free_bytes(&volume).ok_or_else(|| format!("Cannot read the free space of the {name} partition."))?;
    if free < needed {
        return Err(format!(
            "Not enough free space on the {name} partition (need {} MB, free {} MB).",
            needed.div_ceil(1024 * 1024),
            free / (1024 * 1024)
        ));
    }
    // Part of the dry run too, so that the setup knows it before it removes an older unlock.
    let run_logs = logs::scan_run_logs(&win32::get_s3_capabilities()).logs;
    let needs_key = install::read_firmware_boot_diagnostic(win32::read_dxe_boot_phase().present, &run_logs).secure_boot_blocks;
    if needs_key && !key_follows {
        return Err("Secure Boot is on and does not know the key AdaUnlock_SecureBoot.cer, so the boot menu could not start. Add the key in the BIOS or switch Secure Boot off.".into());
    }
    let report = |boot_entry: Option<String>, auto_install: bool, message: String| InternalSetupReport {
        ok: true,
        dry_run,
        volume: volume.clone(),
        total_files: manifest.len(),
        total_bytes,
        boot_next_set: boot_entry.is_some(),
        boot_entry,
        auto_install,
        needs_key,
        message,
    };
    if dry_run {
        return Ok(report(None, false, format!(
            "Dry-run: would copy {} files ({} MB) to {volume} and start the boot menu once at the next restart, which then installs the automatic unlock.",
            manifest.len(),
            total_bytes / (1024 * 1024)
        )));
    }
    if !assume_yes {
        return Err("Setting up the internal partition requires --yes.".into());
    }
    if !win32::is_elevated() {
        return Err("Setting up the internal partition requires Administrator privileges.".into());
    }

    // Everything that can fail without a change comes first.
    let privilege = win32::SystemEnvPrivilege::acquire()?;
    let (disk, offset) = win32::query_volume_disk_offset(&volume)
        .ok_or_else(|| format!("Cannot find the disk of the {name} partition."))?;
    let table = || {
        let mut raw = std::fs::File::open(format!(r"\\.\PhysicalDrive{disk}")).map_err(|e| format!("Cannot read disk {disk}: {e}"))?;
        find_gpt_partition(&mut raw, offset)
    };
    let option = build_load_option(&locate_partition(offset, table, || disks::gpt_place(&volume, disk))?);

    deploy(&root, &manifest, resolve_boot_lang_preset())?;
    let entry = register_boot_once(&mut FirmwareVars(&privilege), &option)?;
    // Only now, because without this entry the older driver has to go on as before.
    let froze = froze || logs::frozen_menu(&run_logs, 1, crate::model::FIRMWARE_TAG).is_some();
    let driver = install::read_driver_order_status_with_priv(&privilege);
    let plain_text = needs_plain_text(froze, &driver, || logs::auto_unlock().pause_once());
    // Last, so that a setup that failed halfway never installs anything.
    let auto_install = allow_auto_install(&root, win32::last_start_unix(), plain_text);
    let message = format!(
        "Copied {} files to the {name} partition. The boot menu ({entry}) starts once at the next restart{}",
        manifest.len(),
        match &auto_install {
            Ok(()) => " and installs the automatic unlock after 10 seconds.".to_string(),
            Err(e) => format!(". Press I there, because it cannot install by itself ({e})."),
        }
    );
    Ok(report(Some(entry), auto_install.is_ok(), message))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::io::Cursor;

    /// Issue #83: the menu was open, but AUTOINST.FLG is still there. And the other way round: the menu did not open,
    /// and only the driver from before the update has unlocked the card.
    #[test]
    fn a_setup_is_done_when_its_own_driver_has_unlocked_the_card() {
        use crate::logs::RunLogCandidate;
        let log = |version: &str, mtime_unix, change: fn(&mut RunLogCandidate)| {
            let mut log = RunLogCandidate { version: Some(version.into()), dxe_run: true, unlock_ok: true, internal: true, mtime_unix, ..Default::default() };
            change(&mut log);
            log
        };
        let done = |log: RunLogCandidate| prepared_has_run(Some(1000.0), Some("v3.0.3"), &[log]);
        assert!(done(log("v3.0.3", 998.5, |l| l.from_current_boot = true)));
        // It stays true at a later start without a log.
        assert!(done(log("v3.0.3", 1010.0, |_| ())));
        // The version from before the update, also at this start.
        assert!(!done(log("v3.0.2", 1010.0, |l| l.from_current_boot = true)) && !done(log("v3.0.3-test.1", 1010.0, |_| ())));
        assert!(!done(log("v3.0.3", 990.0, |_| ())));
        assert!(!done(log("v3.0.3", 1010.0, |l| l.unlock_ok = false)));
        assert!(!done(log("v3.0.3", 1010.0, |l| l.internal = false)) && !done(log("v3.0.3", 1010.0, |l| l.dxe_run = false)));
        let good = [log("v3.0.3", 1010.0, |_| ())];
        assert!(!prepared_has_run(None, Some("v3.0.3"), &good));
        // Without the prepared driver nobody knows if the log is from it, so it proves nothing.
        assert!(!prepared_has_run(Some(1000.0), None, &good));
        assert_eq!(menu_missed_unless_dxe_unlocked(0, &good), 0);
    }

    #[derive(Default, Clone)]
    struct Mock {
        vars: BTreeMap<String, Vec<u8>>,
        /// Reports success for this name but does not save it.
        ignore: Option<&'static str>,
        unreadable: Option<&'static str>,
    }

    impl EfiVars for Mock {
        fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
            if self.unreadable == Some(name) {
                return Err("read error".into());
            }
            Ok(self.vars.get(name).cloned())
        }
        fn set(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
            if self.ignore == Some(name) {
                return Ok(());
            }
            if data.is_empty() {
                self.vars.remove(name);
            } else {
                self.vars.insert(name.into(), data.to_vec());
            }
            Ok(())
        }
    }

    fn part() -> GptPartition {
        GptPartition { number: 4, first_lba: 2048, sectors: 1_048_576, guid: [7; 16] }
    }

    fn windows_pc() -> Mock {
        let mut mock = Mock::default();
        mock.vars.insert("Boot0000".into(), vec![1, 0, 0, 0, 4, 0, b'W', 0, 0, 0, 0x7f, 0xff, 4, 0]);
        mock.vars.insert("Boot0002".into(), vec![1, 0, 0, 0, 4, 0, b'P', 0, 0, 0, 0x7f, 0xff, 4, 0]);
        mock.vars.insert("BootOrder".into(), order_bytes(&[0, 2]));
        mock
    }

    fn disk_image(sector: usize, entries: &[(usize, u64, u64, u8)]) -> Cursor<Vec<u8>> {
        let mut image = vec![0u8; sector * 2 + 128 * 128 + 8192];
        image[sector..sector + 8].copy_from_slice(b"EFI PART");
        image[sector + 72..sector + 80].copy_from_slice(&2u64.to_le_bytes());
        image[sector + 80..sector + 84].copy_from_slice(&128u32.to_le_bytes());
        image[sector + 84..sector + 88].copy_from_slice(&128u32.to_le_bytes());
        for &(index, first, last, guid) in entries {
            let at = sector * 2 + index * 128;
            image[at..at + 16].fill(0xeb);
            image[at + 16..at + 32].fill(guid);
            image[at + 32..at + 40].copy_from_slice(&first.to_le_bytes());
            image[at + 40..at + 48].copy_from_slice(&last.to_le_bytes());
        }
        Cursor::new(image)
    }

    #[test]
    fn finds_the_gpt_position_even_with_gaps_and_4k_sectors() {
        for sector in [512usize, 4096] {
            // Table position 6, although it is only the second partition on the disk.
            let mut disk = disk_image(sector, &[(0, 2048, 4095, 1), (5, 8192, 16383, 9)]);
            let found = find_gpt_partition(&mut disk, 8192 * sector as u64).unwrap();
            assert_eq!(found, GptPartition { number: 6, first_lba: 8192, sectors: 8192, guid: [9; 16] });
            assert!(find_gpt_partition(&mut disk, 12345 * sector as u64).is_err());
        }
        assert!(find_gpt_partition(&mut Cursor::new(vec![0u8; 65536]), 0).is_err());
    }

    /// A disk that was copied to one with another sector size can have both headers. Only the right table counts.
    #[test]
    fn an_old_header_of_the_other_sector_size_does_not_hide_the_partition() {
        let mut image = disk_image(4096, &[(0, 2048, 4095, 1), (3, 8192, 16383, 9)]).into_inner();
        let old = disk_image(512, &[]).into_inner();
        image[512..1024].copy_from_slice(&old[512..1024]);
        let found = find_gpt_partition(&mut Cursor::new(image), 8192 * 4096).unwrap();
        assert_eq!((found.number, found.first_lba, found.guid), (4, 8192, [9; 16]));
    }

    /// Issues #154 and #165: the setup stopped, although Windows had just made the partition itself.
    #[test]
    fn windows_helps_if_the_partition_table_does_not_have_the_partition() {
        let offset = 8192 * 512u64;
        let from_table = || find_gpt_partition(&mut disk_image(512, &[(0, 2048, 4095, 1)]), offset);
        let of_windows = GptPartition { number: 5, first_lba: 8192, sectors: 1_048_576, guid: [3; 16] };
        assert_eq!(locate_partition(offset, from_table, || Some((offset, of_windows.clone()))), Ok(of_windows.clone()));
        // The table comes first.
        assert_eq!(locate_partition(offset, || Ok(part()), || panic!("not needed")), Ok(part()));
        // Another place or no answer: nothing is guessed, and the message says what was seen.
        let error = locate_partition(offset, from_table, || Some((offset + 512, of_windows.clone()))).unwrap_err();
        assert!(error.contains("was not found in the partition table (offset 4194304, sector size 512, 1 entries).") && error.contains("offset 4194816"), "{error}");
        assert!(locate_partition(offset, from_table, || None).is_err());
        for broken in [GptPartition { guid: [0; 16], ..of_windows.clone() }, GptPartition { number: 0, ..of_windows.clone() }] {
            assert!(locate_partition(offset, from_table, || Some((offset, broken))).is_err());
        }
    }

    #[test]
    fn load_option_has_the_exact_uefi_layout() {
        let option = build_load_option(&part());
        let parsed = win32::parse_efi_load_option(&option).unwrap();
        assert_eq!((parsed.attributes, parsed.description.as_str()), (1, ENTRY_NAME));
        assert_eq!(parsed.file_path, APP_FILE_PATH);
        let path_at = 6 + (ENTRY_NAME.len() + 1) * 2;
        assert_eq!(u16::from_le_bytes([option[4], option[5]]) as usize, option.len() - path_at);
        let hd = &option[path_at..path_at + 42];
        assert_eq!(hd[..8], [4, 1, 42, 0, 4, 0, 0, 0]);
        assert_eq!(hd[8..16], 2048u64.to_le_bytes());
        assert_eq!(hd[16..24], 1_048_576u64.to_le_bytes());
        assert_eq!(hd[24..40], [7; 16]);
        assert_eq!(hd[40..], [2, 2]);
        assert!(option.ends_with(&[0x7f, 0xff, 4, 0]));
        assert!(is_own_entry(&option));
    }

    #[test]
    fn windows_stays_first_and_a_second_run_reuses_the_entry() {
        let mut pc = windows_pc();
        assert_eq!(register_boot_once(&mut pc, &build_load_option(&part())).unwrap(), "Boot0001");
        assert_eq!(parse_order(&pc.vars["BootOrder"]), [0, 2, 1]);
        assert_eq!(pc.vars["BootNext"], [1, 0]);

        // The firmware deletes BootNext at the start. The partition was made anew since then.
        pc.vars.remove("BootNext");
        let moved = build_load_option(&GptPartition { first_lba: 4096, ..part() });
        assert_eq!(register_boot_once(&mut pc, &moved).unwrap(), "Boot0001");
        assert_eq!(parse_order(&pc.vars["BootOrder"]), [0, 2, 1]);
        assert_eq!((pc.vars["Boot0001"].clone(), pc.vars["BootNext"].clone()), (moved, vec![1, 0]));
    }

    #[test]
    fn a_failed_step_restores_everything() {
        for broken in ["Boot0001", "BootOrder", "BootNext"] {
            let before = windows_pc();
            let mut pc = Mock { ignore: Some(broken), ..before.clone() };
            let err = register_boot_once(&mut pc, &build_load_option(&part())).unwrap_err();
            assert!(err.contains("Nothing was changed"), "{broken}: {err}");
            assert_eq!(pc.vars, before.vars, "{broken}");
        }
        let mut pc = Mock { unreadable: Some("Boot0001"), ..windows_pc() };
        assert!(register_boot_once(&mut pc, &build_load_option(&part())).is_err());
        assert_eq!(pc.vars, windows_pc().vars);
    }

    #[test]
    fn removal_takes_only_our_entry() {
        let mut pc = windows_pc();
        register_boot_once(&mut pc, &build_load_option(&part())).unwrap();
        let installed = pc.vars.clone();
        assert_eq!(remove_boot_entries(&mut pc, true).unwrap(), ["Boot0001"]);
        assert_eq!(pc.vars, installed);
        assert_eq!(remove_boot_entries(&mut pc, false).unwrap(), ["Boot0001"]);
        assert_eq!(pc.vars, windows_pc().vars);

        // Somebody else's BootNext stays.
        register_boot_once(&mut pc, &build_load_option(&part())).unwrap();
        pc.vars.insert("BootNext".into(), vec![2, 0]);
        remove_boot_entries(&mut pc, false).unwrap();
        assert_eq!(pc.vars["BootNext"], [2, 0]);
        assert!(remove_boot_entries(&mut pc, false).unwrap().is_empty());
    }

    #[test]
    fn a_report_says_what_the_firmware_did_with_the_entry() {
        let mut pc = windows_pc();
        assert_eq!(describe_entries(&pc).unwrap(), "\"GPU Unlock Setup\" is missing (2 other entries in BootOrder), BootNext is used up");
        register_boot_once(&mut pc, &build_load_option(&part())).unwrap();
        assert_eq!(describe_entries(&pc).unwrap(), "Boot0001 is number 3 of 3 in BootOrder, BootNext is still set");
        pc.vars.insert("BootNext".into(), vec![2, 0]);
        pc.vars.insert("BootOrder".into(), vec![0, 0, 2, 0]);
        assert_eq!(describe_entries(&pc).unwrap(), "Boot0001 is not in BootOrder, BootNext points to something else");
        let broken = Mock { unreadable: Some("BootOrder"), ..windows_pc() };
        assert!(describe_entries(&broken).is_err());
    }

    /// Issues #51 and #53: Windows encrypts the new partition by itself, and the BIOS cannot read it any more.
    #[test]
    fn an_encrypted_partition_is_known_by_its_first_sector() {
        let mut fat32 = vec![0u8; 4096];
        fat32[..11].copy_from_slice(b"\xeb\x58\x90MSDOS5.0");
        fat32[82..90].copy_from_slice(b"FAT32   ");
        assert!(!is_bitlocker_sector(&fat32) && !is_bitlocker_sector(&[]));
        // With BitLocker a FAT32 volume keeps its look. The ID is at 424.
        let id = [0x3b, 0xd6, 0x67, 0x49, 0x29, 0x2e, 0xd8, 0x4a, 0x83, 0x99, 0xf6, 0xa3, 0x39, 0xe3, 0xd0, 0x01];
        let mut encrypted = fat32.clone();
        encrypted[3..11].copy_from_slice(b"MSWIN4.1");
        assert!(!is_bitlocker_sector(&encrypted));
        encrypted[424..440].copy_from_slice(&id);
        assert!(is_bitlocker_sector(&encrypted));
        let mut ntfs = vec![0u8; 512];
        ntfs[3..11].copy_from_slice(b"-FVE-FS-");
        assert!(is_bitlocker_sector(&ntfs));
        // Data after the first 512 bytes says nothing.
        fat32[1000..1016].copy_from_slice(&id);
        assert!(!is_bitlocker_sector(&fat32));
    }

    /// Shows the state of this PC. Only reads.
    #[test]
    #[ignore]
    fn this_pc() {
        println!("encrypted: {:?}\nentries: {}\nmissed: {}", partition_encrypted(), entry_state(), menu_missed(win32::last_start_unix()));
    }

    #[test]
    fn only_an_internal_gpu_unlock_partition_counts() {
        let volume = |label: &str, drive_type, bus, fs: &str| win32::VolumeRoot {
            root_path: format!("{label}:{bus:?}"),
            volume_label: label.into(),
            filesystem: fs.into(),
            is_hidden: true,
            drive_type,
            bus_type: bus,
        };
        let fixed = win32::DRIVE_FIXED_TYPE;
        let good = volume("GPU_UNLOCK", fixed, Some(17), "FAT32");
        let others = vec![
            volume("GPU_UNLOCK", fixed, Some(win32::BUS_TYPE_USB), "FAT32"),
            volume("GPU_UNLOCK", 2, Some(17), "FAT32"),
            volume("GPU_UNLOCK", fixed, None, "FAT32"),
            volume("GPU_UNLOCK", fixed, Some(17), "exFAT"),
            volume("DATA", fixed, Some(17), "FAT32"),
        ];
        assert_eq!(find_unlock_volume(others.clone()), Ok(None));
        let mut all = others;
        all.push(good.clone());
        assert_eq!(find_unlock_volume(all.clone()), Ok(Some(good.root_path.clone())));
        let enc_err = find_unlock_volume_checked(vec![good.clone()], |p| p == good.root_path).unwrap_err();
        assert!(is_encrypted_error(&enc_err) && enc_err.contains("Secure Boot"), "{enc_err}");
        all.push(good);
        assert!(find_unlock_volume(all.clone()).unwrap_err().contains("Found 2"));
        // One of the two is encrypted: that they are two still comes first, in any order.
        for encrypted in [5, 6] {
            let mut two = all.clone();
            two[encrypted].root_path = "encrypted".into();
            let err = find_unlock_volume_checked(two, |p| p == "encrypted").unwrap_err();
            assert!(is_several_error(&err) && !is_encrypted_error(&err), "{err}");
        }
        assert!(!is_several_error(&enc_err));
    }

    #[test]
    fn copies_only_the_boot_files_and_leaves_the_active_driver_alone() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let all = || build_usb_manifest(&repo, None).unwrap();
        let small = internal_manifest(all(), true);
        assert!(small.iter().map(|e| e.size_bytes).sum::<u64>() < 31 << 20, "must fit into the 32 MB of min_esp_mib_for_adapters");
        assert!(small.iter().any(|e| e.destination.starts_with("TU102-ASSETS")) && !small.iter().any(|e| e.destination.starts_with("AD102")));
        let manifest = internal_manifest(all(), false);
        assert!(manifest.iter().any(|e| e.destination == KEY_FILE));
        assert_eq!(manifest.last().unwrap().destination, APP_DESTINATION);
        assert!(manifest.iter().any(|e| e.destination == STAGED_DRIVER));
        assert!(!manifest.iter().any(|e| e.destination.starts_with("EFI\\Drivers")
            || e.destination.eq_ignore_ascii_case("EFI\\BOOT\\BOOTX64.EFI")
            || e.destination == "Universal-GPU-Unlock.exe"));

        let root = std::env::temp_dir().join(format!("gu-internal-{}", std::process::id()));
        let active = root.join("EFI").join("Drivers").join("AdaUnlockDxe.efi");
        std::fs::create_dir_all(active.parent().unwrap()).unwrap();
        std::fs::write(&active, b"older driver").unwrap();
        let small: Vec<ManifestEntry> = manifest.into_iter().filter(|e| e.size_bytes < 4 << 20).collect();
        deploy(&root, &small, "de").unwrap();
        deploy(&root, &small, "de").unwrap();
        assert!(small.iter().all(|e| e.matches(&root.join(&e.destination))));
        assert_eq!(std::fs::read(&active).unwrap(), b"older driver");
        assert_eq!(std::fs::read_to_string(root.join("EFI\\BOOT\\lang.cfg")).unwrap(), "de\n");

        // A wrong checksum takes back what this run copied.
        let fresh = root.join("fresh");
        std::fs::create_dir_all(&fresh).unwrap();
        let mut broken = small;
        broken.last_mut().unwrap().sha256 = "0".repeat(64);
        assert!(deploy(&fresh, &broken, "de").is_err());
        assert!(!fresh.join(STAGED_DRIVER).exists() && !fresh.join(APP_DESTINATION).exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn auto_install_flag_is_where_the_boot_menu_looks() {
        let dir = std::env::temp_dir().join(format!("gu_autoinst_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64();
        allow_auto_install(&dir, Some(now - 3600.0), false).unwrap();
        assert!(dir.join("GPU-UNLOCK").join("AUTOINST.FLG").is_file());
        // Right after the setup nothing is wrong yet, only after the next start.
        let flag = dir.join(AUTO_INSTALL_FLAG);
        assert!(!waited_through_start(&flag, Some(now - 3600.0)));
        assert!(waited_through_start(&flag, Some(now + 3600.0)));
        // FAT32 rounds the time, and that alone is no start without the menu.
        let written = written_at(&flag).unwrap();
        assert!(!waited_through_start(&flag, Some(written + 1.9)) && is_before_restart(&flag, Some(written + 1.9)));
        assert!(waited_through_start(&flag, Some(written + 2.1)) && !is_before_restart(&flag, Some(written + 2.1)));
        // With Fast Startup the uptime still counts from before the setup. Only the event of the kernel shows the start.
        let kernel = win32::KernelBootEvent { time_unix: written + 600.0, boot_type: 1 };
        assert_eq!(missed_starts(&flag, win32::last_start(Some(written - 3600.0), Some(kernel))), 1);
        assert_eq!(missed_starts(&flag, win32::last_start(Some(written - 3600.0), None)), 0);
        assert!(!waited_through_start(&flag, None) && !waited_through_start(&dir.join("none"), Some(now + 3600.0)));
        // Until then the restart is still due. Without a time nothing is claimed.
        assert!(is_before_restart(&flag, Some(now - 3600.0)) && !is_before_restart(&flag, Some(now + 3600.0)));
        assert!(!is_before_restart(&flag, None) && !is_before_restart(&dir.join("none"), Some(now - 3600.0)));
        // It counts the starts without the menu. A second setup before the restart does not count.
        let (before, after) = (Some(now - 3600.0), Some(now + 3600.0));
        assert_eq!((missed_starts(&flag, before), missed_starts(&flag, after)), (0, 1));
        assert!(!std::fs::read_to_string(&flag).unwrap().starts_with(UPDATE_PREFIX));
        allow_auto_install(&dir, after, true).unwrap();
        assert!(std::fs::read_to_string(&flag).unwrap().starts_with("GU-TEXT-UPDATE\r\n"));
        assert!(include_str!("../../boot_io.c").contains(&format!("\"{UPDATE_PREFIX}\"")));
        allow_auto_install(&dir, before, false).unwrap();
        assert!(!std::fs::read_to_string(&flag).unwrap().starts_with(UPDATE_PREFIX));
        assert_eq!((missed_starts(&flag, before), missed_starts(&flag, after)), (0, 2));
        // The menu has started: the file is gone, and so is the count. The file of v3.0.1 has no count.
        std::fs::write(&flag, "One installation without typing INSTALL, confirmed in Windows.\r\n").unwrap();
        assert_eq!(missed_starts(&flag, after), 1);
        std::fs::remove_file(&flag).unwrap();
        assert_eq!(missed_starts(&flag, after), 0);
        let st_ok = crate::install::DriverOrderStatus {
            status: "present_in_order".into(),
            adaunlock_in_driver_order: true,
            adaunlock_slots_in_order: vec!["Driver0000".into()],
            driver_order_entries: vec!["Driver0000".into(), "Driver0001".into()],
            error: None,
        };
        assert_eq!(format_driver_order_state(&st_ok), "DriverOrder: Driver0000 (2 total)");
        let st_miss = crate::install::DriverOrderStatus {
            status: "not_in_order".into(),
            adaunlock_in_driver_order: false,
            adaunlock_slots_in_order: Vec::new(),
            driver_order_entries: vec!["Driver0001".into()],
            error: None,
        };
        assert_eq!(format_driver_order_state(&st_miss), "DriverOrder: missing (1 other)");
        // The block in the middle needs a start without the older driver. Otherwise it is plain text.
        let rests = || Ok(());
        assert!(!needs_plain_text(false, &st_miss, || panic!("there is no driver")));
        assert!(!needs_plain_text(false, &st_ok, rests));
        assert!(needs_plain_text(false, &st_ok, || Err("read only".into())));
        assert!(needs_plain_text(true, &st_ok, || panic!("it goes on as before")) && needs_plain_text(true, &st_miss, rests));
        let unknown = crate::install::DriverOrderStatus { error: Some("denied".into()), ..st_miss.clone() };
        assert!(needs_plain_text(false, &unknown, rests));
        let menu = include_str!("../../boot_io.c");
        assert!(menu.contains("L\"\\\\GPU-UNLOCK\\\\AUTOINST.FLG\""));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
