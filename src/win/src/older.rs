//! Back to an older version. Its two boot files come with this version, so it works without the internet.
//! The firmware files are the same in all of these versions.
use crate::install::{self, TxJournal};
use crate::internal_boot::{self, EfiVars};
use crate::{logs, win32};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub struct Older {
    pub tag: &'static str,
    /// It switches itself off after three interrupted starts, so it may also go on the PC itself.
    pub on_pc: bool,
    menu_sha256: &'static str,
    driver_sha256: &'static str,
}

/// The newest one first.
pub const VERSIONS: [Older; 3] = [
    Older {
        tag: "v2.6.0",
        on_pc: true,
        menu_sha256: "58fd9d54210d93bdb77c8c88d04d65a25d00dc3e52e69895427d9b22895f2d3e",
        driver_sha256: "5a1094a8e0c65204d559670c4171941ff4c3820f9b42bbd460f0ef36fe22b340",
    },
    Older {
        tag: "v2.5.0",
        on_pc: false,
        menu_sha256: "37dfa3ba111348b75b7543b6ad43553b347c1aa4b5e1dde3ded3a18ffb8c1229",
        driver_sha256: "c59beaf2fb03812d6dac31900890680d48f1fbd1b4df97604be847d59c79fe02",
    },
    Older {
        tag: "v2.4.1",
        on_pc: false,
        menu_sha256: "566eda9baff7cd6f237911c119c23798bfe24b88ed352437afeed001fbec8bfa",
        driver_sha256: "a6897539d5f81c9720d57ff8721b77931b733ffc6c1c26194aee0fe42ee81f15",
    },
];

const DRIVER: &str = "AdaUnlockDxe.efi";
const SLOTS: u16 = 256;

impl Older {
    pub fn find(tag: &str) -> Option<&'static Older> {
        VERSIONS.iter().find(|v| v.tag == tag)
    }

    /// For a file of bin: where the same file of this version is, and its checksum.
    pub fn replaces(&self, file: &str) -> Option<(String, &'static str)> {
        let (name, sha256) = match file {
            "bin\\BOOTX64.EFI" => ("BOOTX64.EFI", self.menu_sha256),
            "bin\\AdaUnlockDxe.efi" => (DRIVER, self.driver_sha256),
            _ => return None,
        };
        Some((format!("older\\{}\\{name}", self.tag), sha256))
    }
}

fn name_of(slot: u16) -> String {
    format!("Driver{slot:04X}")
}

/// The own Driver#### entries with the file that each of them starts.
fn own_entries(vars: &dyn EfiVars, order: &[u16]) -> Result<Vec<(u16, String)>, String> {
    let slots: BTreeSet<u16> = (0..SLOTS).chain(order.iter().copied()).collect();
    let mut own = Vec::new();
    for slot in slots {
        if let Some(data) = vars.get(&name_of(slot))?.filter(|d| install::is_own_efi_load_option(d)) {
            own.extend(win32::parse_efi_load_option(&data).map(|o| (slot, o.file_path)));
        }
    }
    Ok(own)
}

/// Puts another driver in the place of the one that the mainboard already knows, and switches it on.
/// The entry itself stays, because only the firmware knows the full path of the drive.
fn switch_driver(vars: &mut dyn EfiVars, roots: &[PathBuf], driver: &Path, sha256: &str, dry_run: bool) -> Result<PathBuf, String> {
    let raw_order = vars.get("DriverOrder")?.unwrap_or_default();
    let order = win32::parse_efi_u16_list(&raw_order);
    let mut own = own_entries(vars, &order)?;
    // The active one first.
    own.sort_by_key(|(slot, _)| order.iter().position(|s| s == slot).unwrap_or(usize::MAX));
    let (slot, file) = own
        .iter()
        .find_map(|(slot, path)| {
            let files = roots.iter().map(|r| r.join(path.trim_start_matches('\\')));
            files.into_iter().find(|f| f.is_file()).map(|f| (*slot, f))
        })
        .ok_or("The automatic unlock is not set up on this PC.")?;
    if dry_run {
        return Ok(file);
    }

    let folder = file.parent().ok_or("Unexpected path of the driver.")?.to_path_buf();
    let mut tx = TxJournal::new("older")?;
    let mut change = || -> Result<(), String> {
        tx.stage_verified_copy(driver, sha256, &file)?;
        // Copies from earlier updates. Nothing starts them any more.
        let numbered = (1..=9).flat_map(|n| [format!("AdaUnlockDxe{n}.efi"), format!("AdaUnlockDx{n}.efi")]);
        for other in std::iter::once(DRIVER.to_string()).chain(numbered).map(|n| folder.join(n)) {
            if !other.file_name().unwrap_or_default().eq_ignore_ascii_case(file.file_name().unwrap_or_default()) {
                tx.remove_file_backed(&other)?;
            }
        }
        let others = order.iter().filter(|s| !own.iter().any(|(o, _)| o == *s));
        let wanted: Vec<u8> = std::iter::once(&slot).chain(others).flat_map(|s| s.to_le_bytes()).collect();
        if wanted != raw_order {
            if let Err(e) = internal_boot::set_verified(vars, "DriverOrder", &wanted) {
                let _ = vars.set("DriverOrder", &raw_order);
                return Err(e);
            }
        }
        Ok(())
    };
    if let Err(e) = change() {
        let rollback = tx.rollback();
        return Err(install::format_rollback_details(&e, &rollback));
    }
    tx.commit();
    Ok(file)
}

/// The next start uses the older version. Needs an automatic unlock that is already on this PC.
pub fn install_on_pc(repo: &Path, older: &Older, dry_run: bool) -> Result<String, String> {
    if !older.on_pc {
        return Err(format!("{} is only for a USB stick.", older.tag));
    }
    let (file, sha256) = older.replaces("bin\\AdaUnlockDxe.efi").ok_or("Unexpected file.")?;
    let driver = repo.join(file);
    match install::sha256_file(&driver) {
        Ok((found, _)) if found == sha256 => (),
        _ => return Err(format!("Invalid source file: {}", driver.display())),
    }
    if !dry_run && !win32::is_elevated() {
        return Err("Going back to an older version requires Administrator privileges.".into());
    }
    let privilege = win32::SystemEnvPrivilege::acquire()?;
    let roots = install::internal_uninstall_roots(None);
    let place = switch_driver(&mut internal_boot::FirmwareVars(&privilege), &roots, &driver, sha256, dry_run)?;
    if !dry_run {
        // A setup that still waits would put the newer version back.
        for flag in roots.iter().map(|r| r.join(internal_boot::AUTO_INSTALL_FLAG)).filter(|f| f.is_file()) {
            std::fs::remove_file(&flag).map_err(|e| format!("Cannot delete {}: {e}", flag.display()))?;
        }
        internal_boot::uninstall_boot_entries(&privilege, false)?;
        logs::auto_unlock().resume(false)?;
    }
    Ok(format!("{}{} is now at {}.", if dry_run { "Dry-run: " } else { "" }, older.tag, place.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default, Clone)]
    struct Mock {
        vars: BTreeMap<String, Vec<u8>>,
        broken: bool,
    }

    impl EfiVars for Mock {
        fn get(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
            Ok(self.vars.get(name).cloned())
        }
        fn set(&mut self, name: &str, data: &[u8]) -> Result<(), String> {
            if !self.broken {
                self.vars.insert(name.into(), data.to_vec());
            }
            Ok(())
        }
    }

    fn entry(file: &str) -> Vec<u8> {
        let utf16 = |s: &str| s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
        let name = utf16(file);
        let mut path = vec![4, 4];
        path.extend((name.len() as u16 + 4).to_le_bytes());
        path.extend(name);
        path.extend([0x7f, 0xff, 4, 0]);
        let mut option = vec![1, 0, 0, 0];
        option.extend((path.len() as u16).to_le_bytes());
        option.extend(utf16("AdaUnlock"));
        option.extend(path);
        option
    }

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
    }

    #[test]
    fn the_older_files_are_the_released_ones() {
        for older in &VERSIONS {
            for file in ["bin\\BOOTX64.EFI", "bin\\AdaUnlockDxe.efi"] {
                let (path, sha256) = older.replaces(file).unwrap();
                assert_eq!(install::sha256_file(&repo().join(&path)).unwrap().0, sha256, "{path}");
            }
        }
        assert!(Older::find("v2.6.0").unwrap().on_pc && Older::find("v2.3.0").is_none());
        assert_eq!(VERSIONS[0].replaces("bin\\gpu-unlock.exe"), None);
    }

    #[test]
    fn the_older_driver_takes_the_place_of_the_active_one() {
        let root = std::env::temp_dir().join(format!("gu-older-{}", std::process::id()));
        let folder = root.join("EFI\\Drivers");
        std::fs::create_dir_all(&folder).unwrap();
        let fill = || {
            for name in ["AdaUnlockDxe.efi", "AdaUnlockDxe2.efi"] {
                std::fs::write(folder.join(name), name).unwrap();
            }
            std::fs::write(folder.join("Other.efi"), "other").unwrap();
        };
        fill();
        let (file, sha256) = VERSIONS[0].replaces("bin\\AdaUnlockDxe.efi").unwrap();
        let driver = repo().join(file);
        // A failed unlock has taken the entry out of the order. A driver of somebody else stays.
        let mut pc = Mock::default();
        pc.vars.insert("Driver0003".into(), entry("\\EFI\\Drivers\\AdaUnlockDxe2.efi"));
        pc.vars.insert("Driver0001".into(), vec![1, 2, 3]);
        pc.vars.insert("DriverOrder".into(), vec![1, 0]);
        let roots = [PathBuf::from("Q:\\none"), root.clone()];

        assert_eq!(switch_driver(&mut pc.clone(), &roots, &driver, sha256, true).unwrap(), folder.join("AdaUnlockDxe2.efi"));
        assert!(folder.join("AdaUnlockDxe.efi").is_file());

        // The mainboard does not save the order: everything is as before.
        let mut broken = Mock { broken: true, ..pc.clone() };
        assert!(switch_driver(&mut broken, &roots, &driver, sha256, false).is_err());
        assert_eq!(std::fs::read(folder.join("AdaUnlockDxe2.efi")).unwrap(), b"AdaUnlockDxe2.efi");
        assert!(folder.join("AdaUnlockDxe.efi").is_file());

        switch_driver(&mut pc, &roots, &driver, sha256, false).unwrap();
        assert_eq!(pc.vars["DriverOrder"], [3, 0, 1, 0]);
        assert_eq!(install::sha256_file(&folder.join("AdaUnlockDxe2.efi")).unwrap().0, sha256);
        assert!(!folder.join("AdaUnlockDxe.efi").exists() && folder.join("Other.efi").is_file());
        // A second time changes nothing.
        switch_driver(&mut pc, &roots, &driver, sha256, false).unwrap();
        assert_eq!(pc.vars["DriverOrder"], [3, 0, 1, 0]);

        pc.vars.remove("Driver0003");
        assert!(switch_driver(&mut pc, &roots, &driver, sha256, false).unwrap_err().contains("not set up"));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
