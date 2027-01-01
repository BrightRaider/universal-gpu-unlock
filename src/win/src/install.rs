use crate::disks;
use crate::internal_boot;
use crate::logs::{self, normalize_lang_code};
use crate::model::{load_user_config, FIRMWARE_ASSETS, FIRMWARE_TAG, VERSION_TAG};
use crate::older::Older;
use crate::tweak;
use crate::win32::{self, EFI_GLOBAL_VARIABLE_GUID};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const PARTITION_SIZE_BYTES: u64 = 512 * 1024 * 1024;
const DRIVER_SCAN_SLOTS: usize = 256;
const BACKUP_SEQ_INITIAL: u64 = 1;
static TX_COUNTER: AtomicU64 = AtomicU64::new(BACKUP_SEQ_INITIAL);

#[derive(Debug, Clone)]
pub struct ManifestEntry {
    pub source_path: PathBuf,
    pub destination: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsbInstallReport {
    pub ok: bool,
    pub dry_run: bool,
    pub drive: String,
    pub identity: String,
    pub filesystem: String,
    pub formatted: bool,
    pub hide_s3: bool,
    pub lang: String,
    pub total_files: usize,
    pub assets_count: usize,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub rolled_back: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub planned_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct PartitionCandidate {
    pub drive_letter: String,
    pub label: String,
    pub disk_number: u32,
    pub disk_name: String,
    pub partition_number: u32,
    pub total_gb: f64,
    pub free_gb: f64,
    pub is_system_drive: bool,
    #[serde(default)]
    pub disk_unique_id: String,
    #[serde(default)]
    pub partition_guid: String,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct ExistingUnlockPartition {
    pub drive_letter: Option<String>,
    pub label: String,
    pub size_mb: u64,
    pub filesystem: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PartitionInstallReport {
    pub ok: bool,
    pub dry_run: bool,
    pub already_exists: Option<ExistingUnlockPartition>,
    pub selected: Option<PartitionCandidate>,
    pub candidates: Vec<PartitionCandidate>,
    pub hidden: bool,
    pub shrink_bytes: u64,
    pub created_drive_letter: Option<String>,
    pub rolled_back: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UninstallReport {
    pub ok: bool,
    pub dry_run: bool,
    pub nvram_status: String,
    pub nvram_slots_removed: Vec<String>,
    pub files_removed: Vec<String>,
    pub dirs_removed: Vec<String>,
    pub windows_cleaned: Vec<String>,
    pub rolled_back: bool,
    pub warnings: Vec<String>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollbackOutcome {
    pub ok: bool,
    pub errors: Vec<String>,
    pub preserved_backup_dir: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct DeployFailure {
    pub message: String,
    pub rollback: RollbackOutcome,
}

pub struct TxJournal {
    backup_dir: PathBuf,
    target_root: Option<PathBuf>,
    backed_up_files: Vec<(PathBuf, PathBuf)>,
    created_files: Vec<PathBuf>,
    created_dirs: Vec<PathBuf>,
    staged_temps: Vec<PathBuf>,
    /// Copied in this run and compared with what is really on the drive.
    read_back: HashSet<PathBuf>,
    committed: bool,
    rolled_back: bool,
    rollback_outcome: Option<RollbackOutcome>,
}

impl TxJournal {
    pub fn new(prefix: &str) -> Result<Self, String> {
        Self::new_with_root(prefix, None)
    }

    pub fn new_with_root(prefix: &str, target_root: Option<PathBuf>) -> Result<Self, String> {
        let seq = TX_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = env::temp_dir().join(format!("gu-tx-{prefix}-{}-{seq}", std::process::id()));
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create transaction backup directory: {e}"))?;
        Ok(Self {
            backup_dir: dir,
            target_root,
            backed_up_files: Vec::new(),
            created_files: Vec::new(),
            created_dirs: Vec::new(),
            staged_temps: Vec::new(),
            read_back: HashSet::new(),
            committed: false,
            rolled_back: false,
            rollback_outcome: None,
        })
    }

    pub fn ensure_dir(&mut self, dir: &Path) -> Result<(), String> {
        let s = dir.to_string_lossy();
        let trimmed = s.trim_end_matches(['\\', '/']);
        if trimmed.len() == 2 && trimmed.ends_with(':') {
            return Ok(());
        }
        if dir.is_dir() {
            return Ok(());
        }
        let mut missing = Vec::new();
        let mut cur = dir.to_path_buf();
        while !cur.exists() {
            let cs = cur.to_string_lossy();
            let ct = cs.trim_end_matches(['\\', '/']);
            if (ct.len() == 2 && ct.ends_with(':')) || cur.parent().is_none() {
                break;
            }
            missing.push(cur.clone());
            cur = cur.parent().unwrap().to_path_buf();
        }
        fs::create_dir_all(dir)
            .map_err(|e| format!("Failed to create directory {}: {e}", dir.display()))?;
        for m in missing.into_iter().rev() {
            self.created_dirs.push(m);
        }
        Ok(())
    }

    fn backup_existing(&mut self, dest: &Path) -> Result<bool, String> {
        if !dest.exists() {
            return Ok(false);
        }
        let idx = self.backed_up_files.len();
        let name = dest
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file.bak");
        let bak_path = self.backup_dir.join(format!("{idx:04}_{name}"));
        fs::copy(dest, &bak_path).map_err(|e| {
            format!(
                "Failed to back up existing file {} -> {}: {e}",
                dest.display(),
                bak_path.display()
            )
        })?;
        self.backed_up_files.push((dest.to_path_buf(), bak_path));
        Ok(true)
    }

    pub fn stage_verified_copy(
        &mut self,
        src: &Path,
        expected_sha256: &str,
        dest: &Path,
    ) -> Result<(), String> {
        if let Some(parent) = dest.parent() {
            self.ensure_dir(parent)?;
        }
        // After a power loss or a pulled stick this file is still there. It is only a part of a copy.
        let staged = PathBuf::from(format!("{}{STAGED}", dest.to_string_lossy()));
        self.staged_temps.push(staged.clone());
        copy_and_read_back(&staged, expected_sha256, dest, || {
            fs::copy(src, &staged).map(|_| ()).map_err(|e| format!("Failed to stage {} -> {}: {e}", src.display(), staged.display()))
        })?;

        let existed = self.backup_existing(dest)?;
        if existed {
            fs::remove_file(dest).map_err(|e| {
                format!(
                    "Failed to replace existing file {}: {e}",
                    dest.display()
                )
            })?;
        }
        fs::rename(&staged, dest).map_err(|e| {
            format!(
                "Failed to finalize {} -> {}: {e}",
                staged.display(),
                dest.display()
            )
        })?;
        if !existed {
            self.created_files.push(dest.to_path_buf());
        }
        self.staged_temps.pop();
        self.read_back.insert(dest.to_path_buf());
        Ok(())
    }

    pub fn write_text_file(&mut self, dest: &Path, contents: &str) -> Result<(), String> {
        if let Some(parent) = dest.parent() {
            self.ensure_dir(parent)?;
        }
        // After a power loss or a pulled stick this file is still there. It is only a part of a copy.
        let staged = PathBuf::from(format!("{}{STAGED}", dest.to_string_lossy()));
        self.staged_temps.push(staged.clone());
        fs::write(&staged, contents.as_bytes()).map_err(|e| {
            format!("Failed to write staged file {}: {e}", staged.display())
        })?;

        let existed = self.backup_existing(dest)?;
        if existed {
            fs::remove_file(dest).map_err(|e| {
                format!("Failed to replace existing file {}: {e}", dest.display())
            })?;
        }
        fs::rename(&staged, dest).map_err(|e| {
            format!(
                "Failed to finalize {} -> {}: {e}",
                staged.display(),
                dest.display()
            )
        })?;
        if !existed {
            self.created_files.push(dest.to_path_buf());
        }
        self.staged_temps.pop();
        Ok(())
    }

    pub fn remove_file_backed(&mut self, target: &Path) -> Result<bool, String> {
        if !target.is_file() {
            return Ok(false);
        }
        self.backup_existing(target)?;
        fs::remove_file(target)
            .map_err(|e| format!("Failed to delete {}: {e}", target.display()))?;
        Ok(true)
    }

    pub fn rollback(&mut self) -> RollbackOutcome {
        if self.committed {
            return RollbackOutcome {
                ok: true,
                errors: Vec::new(),
                preserved_backup_dir: None,
            };
        }
        if let Some(ref existing) = self.rollback_outcome {
            return existing.clone();
        }

        let mut errors = Vec::new();
        let target_root_accessible = self
            .target_root
            .as_ref()
            .map(|r| r.is_dir())
            .unwrap_or(true);
        let had_mutations = !self.staged_temps.is_empty()
            || !self.created_files.is_empty()
            || !self.backed_up_files.is_empty()
            || !self.created_dirs.is_empty();

        if !target_root_accessible && had_mutations {
            if let Some(ref root) = self.target_root {
                errors.push(format!(
                    "Target root {} is no longer accessible (device may have been disconnected or unmounted).",
                    root.display()
                ));
            }
        }

        for tmp in self.staged_temps.drain(..) {
            if let Err(e) = fs::remove_file(&tmp) {
                if e.kind() != std::io::ErrorKind::NotFound || !target_root_accessible {
                    errors.push(format!(
                        "Failed to clean staged temp {}: {e}",
                        tmp.display()
                    ));
                }
            }
        }

        for created in self.created_files.drain(..).rev() {
            let parent_accessible = created
                .parent()
                .map(|p| p.is_dir())
                .unwrap_or(target_root_accessible);
            if let Err(e) = fs::remove_file(&created) {
                if e.kind() != std::io::ErrorKind::NotFound
                    || !target_root_accessible
                    || !parent_accessible
                {
                    errors.push(format!(
                        "Failed to remove newly created file {}: {e}",
                        created.display()
                    ));
                }
            }
        }

        for (orig, bak) in self.backed_up_files.drain(..).rev() {
            let expected_len = match fs::metadata(&bak) {
                Ok(m) if m.is_file() => m.len(),
                Ok(_) => {
                    errors.push(format!(
                        "Backup entry is not a file: {} (for {}).",
                        bak.display(),
                        orig.display()
                    ));
                    continue;
                }
                Err(e) => {
                    errors.push(format!(
                        "Missing backup file {} (for {}): {e}",
                        bak.display(),
                        orig.display()
                    ));
                    continue;
                }
            };
            if let Some(parent) = orig.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    errors.push(format!(
                        "Failed to ensure parent directory {} for {}: {e}",
                        parent.display(),
                        orig.display()
                    ));
                    continue;
                }
            }
            match fs::copy(&bak, &orig) {
                Ok(copied) if copied == expected_len => {}
                Ok(copied) => {
                    errors.push(format!(
                        "Incomplete backup restore {} -> {}: copied {copied}/{expected_len} bytes.",
                        bak.display(),
                        orig.display()
                    ));
                }
                Err(e) => {
                    errors.push(format!(
                        "Failed to restore backup {} -> {}: {e}",
                        bak.display(),
                        orig.display()
                    ));
                }
            }
        }

        for dir in self.created_dirs.drain(..).rev() {
            if let Err(e) = fs::remove_dir(&dir) {
                let not_empty = e.raw_os_error() == Some(145);
                if (e.kind() != std::io::ErrorKind::NotFound && !not_empty)
                    || !target_root_accessible
                {
                    errors.push(format!(
                        "Failed to remove created directory {}: {e}",
                        dir.display()
                    ));
                }
            }
        }

        let ok = errors.is_empty();
        let preserved_backup_dir = if ok {
            let _ = fs::remove_dir_all(&self.backup_dir);
            None
        } else {
            Some(self.backup_dir.clone())
        };
        let outcome = RollbackOutcome {
            ok,
            errors,
            preserved_backup_dir,
        };
        self.rolled_back = true;
        self.rollback_outcome = Some(outcome.clone());
        outcome
    }

    pub fn commit(mut self) {
        self.committed = true;
        let _ = fs::remove_dir_all(&self.backup_dir);
    }
}

impl Drop for TxJournal {
    fn drop(&mut self) {
        if !self.committed && !self.rolled_back {
            let _ = self.rollback();
        }
        let can_cleanup = self.committed
            || self
                .rollback_outcome
                .as_ref()
                .is_some_and(|o| o.ok);
        if can_cleanup {
            let _ = fs::remove_dir_all(&self.backup_dir);
        }
    }
}

pub fn discover_repo_root(explicit: Option<&Path>) -> Result<PathBuf, String> {
    let mut candidates = Vec::new();
    if let Some(p) = explicit {
        candidates.push(p.to_path_buf());
    }
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd);
    }
    if let Ok(exe) = env::current_exe() {
        let mut cur = exe.parent().map(Path::to_path_buf);
        while let Some(dir) = cur {
            candidates.push(dir.clone());
            cur = dir.parent().map(Path::to_path_buf);
        }
    }
    for cand in candidates {
        if cand.join("src").join("profile.c").is_file()
            && cand.join("bin").join("BOOTX64.EFI").is_file()
        {
            return Ok(cand);
        }
    }
    Err("Could not locate Universal GPU Unlock repository root (pass --repo <path>).".to_string())
}

/// A drive that writes a wrong byte now and then gets a second try, one that does it again is not usable (issue #147).
fn copy_and_read_back(staged: &Path, expected: &str, dest: &Path, mut copy: impl FnMut() -> Result<(), String>) -> Result<(), String> {
    let mut actual = String::new();
    for _ in 0..2 {
        copy()?;
        actual = sha256_on_drive(staged)?;
        if actual == expected {
            return Ok(());
        }
    }
    Err(format!("The copy of {} on the drive is damaged, also at the second try. The drive may be failing. (expected {expected}, got {actual})", dest.display()))
}

/// The checksum of what is really on the drive. Right after the copying Windows would answer from its memory, and
/// then a wrong byte on a stick or an SSD stays unnoticed until the next start.
fn sha256_on_drive(path: &Path) -> Result<String, String> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_NO_BUFFERING;
    const PART: usize = 1 << 20;
    const PAGE: usize = 4096;
    // A write-protected copy cannot be opened for that. The read below still goes past the memory of Windows.
    if let Ok(file) = fs::OpenOptions::new().write(true).open(path) {
        file.sync_all().map_err(|e| format!("Cannot finish writing {}: {e}", path.display()))?;
    }
    // Some file systems cannot do that.
    let Ok(file) = fs::OpenOptions::new().read(true).custom_flags(FILE_FLAG_NO_BUFFERING).open(path) else {
        return sha256_file(path).map(|(hash, _)| hash);
    };
    // Such a read only goes to memory on a page boundary.
    let mut memory = vec![0u8; PART + PAGE];
    let start = memory.as_ptr().align_offset(PAGE);
    sha256_of(file, &mut memory[start..start + PART], path).map(|(hash, _)| hash)
}

pub fn sha256_file(path: &Path) -> Result<(String, u64), String> {
    let file = fs::File::open(path)
        .map_err(|e| format!("Failed to open {} for SHA-256: {e}", path.display()))?;
    sha256_of(file, &mut [0u8; 65536], path)
}

fn sha256_of(mut file: fs::File, buf: &mut [u8], path: &Path) -> Result<(String, u64), String> {
    let mut hasher = Sha256::new();
    let mut total = 0u64;
    loop {
        let n = file
            .read(buf)
            .map_err(|e| format!("Read failed on {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for b in digest {
        hex.push_str(&format!("{b:02x}"));
    }
    Ok((hex, total))
}

/// The program with the window, in the main folder of the release and of the stick.
const PROGRAM: &str = "Universal-GPU-Unlock.exe";

/// The Dashboard and the check, which need Python.
const TOOL_FILES: [&str; 14] = [
    "quick_check.py",
    "gpu_dashboard.py",
    "dashboard_i18n.py",
    "gu_benchmark.py",
    "gu_boot_logs.py",
    "gu_cli.py",
    "gu_config.py",
    "gu_gpu.py",
    "gu_idle_guard.py",
    "gu_system_info.py",
    "gu_tuning.py",
    "compare_run_logs.py",
    "brightraider-logo-24.png",
    "brightraider.ico",
];

/// Older versions put these on the stick. The program with the window has replaced them.
const OLD_STICK_FILES: [&str; 28] = [
    "Setup.bat",
    "Launch-Dashboard.bat",
    "Check-GPU-Unlock.bat",
    "Toggle-Sleep-Button.bat",
    "Toggle-Turing-GSP.bat",
    "Universal-Control-Center.cmd",
    "tools\\Create-Unlock-Partition.bat",
    "tools\\Create-Unlock-Partition.ps1",
    "tools\\Deploy-UsbCommon.ps1",
    "tools\\Export-Boot-Log.ps1",
    "tools\\Restore-USB-Stick.bat",
    "tools\\Restore-USB-Stick.ps1",
    "tools\\Setup-AdaUnlock.ps1",
    "tools\\Setup-FastResume.bat",
    "tools\\Toggle-DXE-Bypass.bat",
    "tools\\Toggle-DXE-Bypass.ps1",
    "tools\\Toggle-Sleep-Button.bat",
    "tools\\Toggle-Sleep-Button.ps1",
    "tools\\Toggle-Turing-GSP.bat",
    "tools\\Toggle-Turing-GSP.ps1",
    "tools\\Undo-Everything.ps1",
    "tools\\Universal-Control-Center.cmd",
    "tools\\Universal-Control-Center.ps1",
    "tools\\Universal-Control-Center.xaml",
    "tools\\Universal-Control-Center-Deployment.ps1",
    "tools\\Universal-Control-Center-Detection.ps1",
    "tools\\Universal-Control-Center-Diagnostics.ps1",
    "tools\\Update-USB.bat",
];

/// End of the name while a file is being copied.
const STAGED: &str = ".gu-new";

// A legacy file name alone never establishes ownership. Store exactly what this
// installation wrote, so even an update will leave a user's modified files intact.
const USB_RECEIPT: &str = "GPU-UNLOCK-FILES.json";
type Receipt = BTreeMap<String, String>;

const MENU_FILE: &str = r"EFI\BOOT\BOOTX64.EFI";
/// Every unlock menu since 1.0 is signed with this key, so it is in the file.
const MY_KEY: &[u8] = include_bytes!("../../../AdaUnlock_SecureBoot.cer");

/// A stick from a version that did not write a file list yet, or that such a version has updated since then.
/// The menu on it has my signature, so it is not a stick of another program.
fn is_older_stick(root: &Path) -> bool {
    let Ok(menu) = fs::read(root.join(MENU_FILE)) else { return false };
    let listed = match fs::read(root.join(USB_RECEIPT)) {
        Ok(b) => {
            let Ok(known) = serde_json::from_slice::<Receipt>(&b) else { return false };
            known.get(MENU_FILE) == Some(&format!("{:x}", Sha256::digest(&menu)))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => return false,
    };
    !listed && menu.windows(MY_KEY.len()).any(|part| part == MY_KEY)
}

/// One of the old scripts, and not a file of the user with the same name.
fn is_own_script(path: &Path) -> bool {
    // The short ones only start another file of this project.
    let words = ["unlock", "gpu_dashboard", "Universal-Control-Center", "Toggle-Sleep-Button", "Toggle-Turing-GSP"];
    fs::read(path).is_ok_and(|text| words.iter().any(|word| text.windows(word.len()).any(|part| part.eq_ignore_ascii_case(word.as_bytes()))))
}

fn usb_changes(root: &Path, manifest: &[ManifestEntry], hide: bool, lang: &str) -> Result<Receipt, String> {
    let path = root.join(USB_RECEIPT);
    let older = is_older_stick(root);
    let known: Receipt = match fs::read(&path) {
        Ok(_) if older => Receipt::new(),
        Ok(b) => serde_json::from_slice(&b).map_err(|_| format!("Unreadable file list: {}", path.display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Receipt::new(),
        Err(e) => return Err(e.to_string()),
    };
    let mut next = Receipt::new();
    for item in manifest {
        next.insert(item.destination.clone(), item.sha256.clone());
    }
    let extras = [
        (r"EFI\BOOT\lang.cfg", Some(format!("{lang}\n"))),
        ("README-USB.txt", Some(build_usb_readme(hide))),
        (r"EFI\BOOT\hide_s3.cfg", hide.then(|| "HIDE_S3=1\r\n".to_string())),
    ];
    for (name, value) in extras {
        if let Some(text) = value {
            next.insert(name.into(), format!("{:x}", Sha256::digest(text.as_bytes())));
        }
    }
    let mut names: Vec<_> = next.keys().map(String::as_str).collect();
    if !hide { names.push(r"EFI\BOOT\hide_s3.cfg"); }
    for name in names.into_iter().filter(|_| !older) {
        let dest = safe_join_relative(root, name)?;
        if !dest.try_exists().map_err(|e| e.to_string())? { continue; }
        let (hash, _) = sha256_file(&dest)?;
        if next.get(name) == Some(&hash) || known.get(name) == Some(&hash) { continue; }
        // A file for the card that this program has put there, in the right size but with other content, is damaged
        // and not the work of somebody else (issue #147).
        let size = fs::metadata(&dest).map_err(|e| e.to_string())?.len();
        let ours = known.contains_key(name) && manifest.iter().any(|m| m.destination == name && m.size_bytes == size);
        if ours && name.contains(r"-ASSETS\") { continue; }
        return Err(format!("USB_CONFLICT {name}"));
    }
    Ok(next)
}

/// A language change may only update a file we recorded on our own stick.
pub fn owns_boot_folder(root: &Path) -> bool {
    if is_older_stick(root) { return true; }
    let Some(known) = fs::read(root.join(USB_RECEIPT)).ok()
        .and_then(|b| serde_json::from_slice::<Receipt>(&b).ok()) else { return false };
    [r"EFI\BOOT\BOOTX64.EFI",r"EFI\BOOT\AdaUnlockDxe.efi"].iter().all(|&name| {
        sha256_file(&root.join(name)).is_ok_and(|(hash,_)| known.get(name) == Some(&hash))
    })
}

pub fn sync_owned_lang(root: &Path, code: &str) -> Result<(), String> {
    if is_older_stick(root) {
        // There is no file list to keep in step. The next update writes one.
        let mut tx = TxJournal::new_with_root("language", Some(root.to_owned()))?;
        tx.write_text_file(&root.join(r"EFI\BOOT\lang.cfg"), &format!("{code}\n"))?;
        tx.commit();
        return Ok(());
    }
    let receipt = root.join(USB_RECEIPT);
    let mut known: Receipt = serde_json::from_slice(&fs::read(&receipt).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let name = r"EFI\BOOT\lang.cfg";
    let dest = root.join(name);
    if !owns_boot_folder(root) || known.get(name) != Some(&sha256_file(&dest)?.0) {
        return Err("Language file changed outside the program.".into());
    }
    let mut tx = TxJournal::new_with_root("language", Some(root.to_owned()))?;
    let text = format!("{code}\n");
    known.insert(name.into(),format!("{:x}", Sha256::digest(text.as_bytes())));
    tx.write_text_file(&dest, &text)?;
    tx.write_text_file(&receipt, &serde_json::to_string(&known).map_err(|e| e.to_string())?)?;
    tx.commit();
    Ok(())
}

/// `older`: the boot files of that version instead of the ones of this version.
pub fn build_usb_manifest(repo_root: &Path, older: Option<&Older>) -> Result<Vec<ManifestEntry>, String> {
    let mut pairs: Vec<(String, String)> = vec![
        ("EFI\\Drivers\\AdaUnlockDxe.efi".into(), "bin\\AdaUnlockDxe.efi".into()),
        ("EFI\\BOOT\\AdaUnlockDxe.efi".into(), "bin\\AdaUnlockDxe.efi".into()),
        ("bin\\gpu-unlock.exe".into(), "bin\\gpu-unlock.exe".into()),
        (PROGRAM.into(), PROGRAM.into()),
        ("AdaUnlock_SecureBoot.cer".into(), "AdaUnlock_SecureBoot.cer".into()),
        ("src\\version.h".into(), "src\\version.h".into()),
        ("src\\win\\Cargo.toml".into(), "src\\win\\Cargo.toml".into()),
        ("src\\gpu_device_ids.h".into(), "src\\gpu_device_ids.h".into()),
        ("src\\profile.c".into(), "src\\profile.c".into()),
    ];

    for tool_name in TOOL_FILES {
        pairs.push((format!("tools\\{tool_name}"), format!("tools\\{tool_name}")));
    }

    let mut expected_assets: BTreeMap<String, (&str, u64)> = BTreeMap::new();
    for asset in FIRMWARE_ASSETS {
        let mut src_rel = format!("assets\\{}", asset.relative_path);
        if src_rel.eq_ignore_ascii_case("assets\\GA102-ASSETS\\gsp_ga10x.bin")
            && !repo_root.join(&src_rel).is_file()
        {
            src_rel = "assets\\AD102-ASSETS\\gsp_ga10x.bin".to_string();
        }
        expected_assets.insert(asset.relative_path.to_string(), (asset.sha256, asset.size_bytes));
        pairs.push((asset.relative_path.to_string(), src_rel));
    }

    // Stage BOOTX64.EFI strictly last so partial copies never replace the boot entry early.
    pairs.push(("EFI\\BOOT\\BOOTX64.EFI".into(), "bin\\BOOTX64.EFI".into()));

    let mut manifest = Vec::with_capacity(pairs.len());
    for (dest_rel, mut src_rel) in pairs {
        let replaced = older.and_then(|o| o.replaces(&src_rel));
        let known_sha = replaced.map(|(path, sha)| {
            src_rel = path;
            sha
        });
        let src_path = repo_root.join(&src_rel);
        let meta = fs::metadata(&src_path)
            .map_err(|e| format!("Invalid source file {}: {e}", src_path.display()))?;
        if !meta.is_file() || meta.len() == 0 {
            return Err(format!("Invalid source file: {}", src_path.display()));
        }
        let (sha, size) = sha256_file(&src_path)?;
        if known_sha.is_some_and(|known| known != sha) {
            return Err(format!("Invalid source file: {}", src_path.display()));
        }
        if let Some(&(exp_hash, exp_size)) = expected_assets.get(&dest_rel) {
            if size != exp_size || sha != exp_hash {
                return Err(format!(
                    "Firmware asset failed integrity verification: {} (size={size}/{exp_size}, sha={sha})",
                    src_path.display()
                ));
            }
        }
        if known_sha.is_none() && src_rel.to_ascii_lowercase().ends_with(".efi") {
            let raw = fs::read(&src_path)
                .map_err(|e| format!("Failed to read EFI {}: {e}", src_path.display()))?;
            if !bytes_contain_ascii(&raw, FIRMWARE_TAG) {
                return Err(format!(
                    "EFI version does not match {FIRMWARE_TAG} in {}. Build the matching EFI files first.",
                    src_path.display()
                ));
            }
        }
        manifest.push(ManifestEntry {
            source_path: src_path,
            destination: dest_rel,
            size_bytes: size,
            sha256: sha,
        });
    }

    Ok(manifest)
}

fn bytes_contain_ascii(haystack: &[u8], needle: &str) -> bool {
    let n = needle.as_bytes();
    if n.is_empty() {
        return true;
    }
    haystack.windows(n.len()).any(|w| w == n)
}

pub fn resolve_boot_lang_preset() -> &'static str {
    let cfg = load_user_config();
    if let Some(ref lang) = cfg.ui.language {
        if !lang.trim().is_empty() {
            return normalize_lang_code(lang);
        }
    }
    win32::get_os_ui_language()
}

/// The requested USB drive, or the only one plugged in.
fn select_usb_target(drive_opt: Option<&str>) -> Result<win32::UsbTargetInfo, String> {
    match drive_opt {
        Some(d) => win32::query_usb_target(d),
        None => {
            let all = win32::enumerate_usb_targets();
            if all.len() == 1 {
                Ok(all.into_iter().next().unwrap())
            } else if all.is_empty() {
                Err(
                    "No writable USB storage drive found. Plug in a FAT32 USB flash drive or specify --drive <X:>."
                        .to_string(),
                )
            } else {
                let list = all
                    .iter()
                    .map(|t| format!("{} ({}, {})", t.letter, t.filesystem, t.label))
                    .collect::<Vec<_>>()
                    .join(", ");
                Err(format!(
                    "Multiple USB drives detected ({list}). Specify --drive <X:>."
                ))
            }
        }
    }
}

/// Formats the drive as FAT32 and returns its new state. Checks right before that it is still
/// the drive that was selected, and afterwards that it is FAT32 with enough free space.
fn valid_volume_id(volume: &str) -> bool {
    let Some(id) = volume.strip_prefix(r"\\?\volume{").and_then(|s| s.strip_suffix(r"}\")) else { return false };
    id.len() == 36 && id.bytes().enumerate().all(|(i,b)| {
        if matches!(i,8|13|18|23) { b == b'-' } else { b.is_ascii_hexdigit() }
    })
}

fn check_usb_selection(identity: &str, confirmed: Option<&str>) -> Result<(), String> {
    if !identity.rsplit_once('|').is_some_and(|(_,volume)| valid_volume_id(volume)) {
        return Err("Cannot verify the USB volume. Reconnect it and select it again.".into());
    }
    if confirmed.is_some_and(|expected| expected != identity) {
        return Err("The selected USB drive changed. Select it again.".into());
    }
    Ok(())
}

fn format_usb_target(target: &win32::UsbTargetInfo, total_bytes: u64) -> Result<win32::UsbTargetInfo, String> {
    let before = win32::query_usb_target(&target.letter)?;
    if before.identity != target.identity {
        return Err("The selected USB drive changed before formatting.".to_string());
    }
    let Some((extent, volume)) = target.identity.rsplit_once('|') else {
        return Err("Cannot verify the USB partition before formatting.".into());
    };
    if !valid_volume_id(volume) {
        return Err("Cannot verify the USB volume before formatting.".into());
    }
    let letter_only = target.letter.trim_end_matches(':');
    let ps = format!(
        "$ErrorActionPreference='Stop'; \
         $part=Get-Partition -DriveLetter '{letter_only}' -ErrorAction Stop; \
         $disk=Get-Disk -Number $part.DiskNumber -ErrorAction Stop; \
         if($disk.BusType -ne 'USB' -or $disk.IsBoot -or $disk.IsSystem){{ throw 'Unsafe USB format target'; }}; \
         if(('disk-'+$disk.Number+'|'+$part.Offset+'|'+$part.Size) -ne '{extent}' -or $part.AccessPaths -notcontains '{volume}'){{ throw 'The USB stick changed.' }}; \
         Format-Volume -Partition $part -FileSystem FAT32 -NewFileSystemLabel 'GPU_UNLOCK' -Confirm:$false -ErrorAction Stop | Out-Null"
    );
    win32::run_powershell_encoded(&ps)?;

    let recheck = win32::query_usb_target(&target.letter)?;
    check_usb_selection(&recheck.identity, Some(&target.identity))?;
    if !recheck.filesystem.eq_ignore_ascii_case("FAT32") {
        return Err(format!(
            "USB format finished, but filesystem is '{}' instead of FAT32.",
            recheck.filesystem
        ));
    }
    if recheck.total_bytes > 0 && recheck.free_bytes < total_bytes.saturating_add(65_536) {
        return Err(format!(
            "Insufficient free space on {} after formatting (need ~{} MB, free {} MB).",
            recheck.letter,
            total_bytes / (1024 * 1024),
            recheck.free_bytes / (1024 * 1024)
        ));
    }
    Ok(recheck)
}

pub fn install_usb(
    drive_opt: Option<&str>,
    confirmed: Option<&str>,
    repo_opt: Option<&Path>,
    hide_s3: bool,
    format_fat32: bool,
    assume_yes: bool,
    dry_run: bool,
    older: Option<&Older>,
) -> Result<UsbInstallReport, String> {
    let repo_root = discover_repo_root(repo_opt)?;
    let manifest = build_usb_manifest(&repo_root, older)?;

    let target = select_usb_target(drive_opt)?;
    check_usb_selection(&target.identity, confirmed)?;
    let assets_count = manifest
        .iter()
        .filter(|m| m.destination.contains("-ASSETS\\"))
        .count();
    let total_bytes: u64 = manifest.iter().map(|m| m.size_bytes).sum();
    let lang = resolve_boot_lang_preset().to_string();
    let pre_root = PathBuf::from(&target.root);
    let net_needed_pre = if format_fat32 {
        total_bytes
    } else {
        compute_net_required_bytes(&pre_root, &manifest)
    };
    let cur_exe = env::current_exe().ok();
    let cur_dir = env::current_dir().ok();
    validate_usb_install_preflight(
        &target,
        total_bytes,
        net_needed_pre,
        format_fat32,
        assume_yes,
        dry_run,
        cur_exe.as_deref(),
        &repo_root,
        cur_dir.as_deref(),
        win32::is_elevated(),
    )?;

    if !format_fat32 { usb_changes(&pre_root, &manifest, hide_s3, &lang)?; }
    let live_target = if format_fat32 && !dry_run {
        format_usb_target(&target, total_bytes)?
    } else {
        target
    };
    let report = |dry_run: bool, message: String, planned_files: Vec<String>| UsbInstallReport {
        ok: true,
        dry_run,
        drive: live_target.root.clone(),
        identity: live_target.identity.clone(),
        filesystem: live_target.filesystem.clone(),
        formatted: format_fat32,
        hide_s3,
        lang: lang.clone(),
        total_files: manifest.len(),
        assets_count,
        total_bytes,
        free_bytes: live_target.free_bytes,
        rolled_back: false,
        message,
        planned_files,
    };

    if dry_run {
        let mut planned: Vec<String> = manifest.iter().map(|m| m.destination.clone()).collect();
        if hide_s3 {
            planned.push("EFI\\BOOT\\hide_s3.cfg".into());
        }
        planned.push("EFI\\BOOT\\lang.cfg".into());
        planned.push("README-USB.txt".into());
        let fmt_note = if format_fat32 {
            " + quick-format FAT32"
        } else {
            ""
        };
        let message = format!(
            "Dry-run: verified {} files ({} firmware assets, {:.1} MB) for {}{fmt_note} (lang={lang}, hide_s3={hide_s3}).",
            manifest.len(),
            assets_count,
            total_bytes as f64 / (1024.0 * 1024.0),
            live_target.letter
        );
        return Ok(report(true, message, planned));
    }

    let deploy_res = deploy_manifest_transactional(
        Path::new(&live_target.root),
        &manifest,
        hide_s3,
        &lang,
        Some((&live_target.letter, &live_target.identity)),
        None,
    );
    if let Err(fail) = deploy_res {
        return Err(format_deploy_failure(&fail));
    }
    let message = format!(
        "Verified & deployed {} files ({} firmware assets) atomically to {}.",
        manifest.len(),
        assets_count,
        live_target.root
    );
    Ok(report(false, message, Vec::new()))
}

pub fn format_rollback_details(msg: &str, rb: &RollbackOutcome) -> String {
    if rb.ok {
        format!("{msg} (rolled back partial changes safely).")
    } else {
        let mut details = vec![format!(
            "{msg} (WARNING: rollback incomplete — device may have been unplugged or write-protected"
        )];
        if let Some(ref bak_dir) = rb.preserved_backup_dir {
            details.push(format!("backups preserved at {}", bak_dir.display()));
        }
        if !rb.errors.is_empty() {
            details.push(format!("details: {})", rb.errors.join("; ")));
        } else {
            details.push(")".to_string());
        }
        details.join("; ")
    }
}

fn format_deploy_failure(fail: &DeployFailure) -> String {
    format_rollback_details(&fail.message, &fail.rollback)
}

fn normalize_win_path_str(path: &Path) -> String {
    let resolved = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let s = resolved.to_string_lossy().to_ascii_lowercase();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

pub fn path_is_on_drive_root(path: &Path, drive_root: &str) -> bool {
    let norm = normalize_win_path_str(path);
    let root_trim = drive_root.trim_end_matches(['\\', '/']).to_ascii_lowercase();
    if root_trim.is_empty() {
        return false;
    }
    norm == root_trim || norm.starts_with(&format!(r"{root_trim}\"))
}

#[allow(clippy::too_many_arguments)]
pub fn validate_usb_install_preflight(
    target: &win32::UsbTargetInfo,
    total_bytes: u64,
    net_needed: u64,
    format_fat32: bool,
    assume_yes: bool,
    dry_run: bool,
    exe_path: Option<&Path>,
    repo_root: &Path,
    cwd_path: Option<&Path>,
    is_elevated: bool,
) -> Result<(), String> {
    const FAT32_FORMAT_OVERHEAD_BYTES: u64 = 4 * 1024 * 1024;
    const NON_FORMAT_MARGIN_BYTES: u64 = 65_536;

    if format_fat32 && !assume_yes && !dry_run {
        return Err("Formatting a USB volume non-interactively requires --yes.".to_string());
    }

    if !target.filesystem.eq_ignore_ascii_case("FAT32") && !format_fat32 {
        return Err(format!(
            "UEFI deployment requires a FAT32 target (drive {} is {}). Pass --format --yes to quick-format FAT32.",
            target.letter, target.filesystem
        ));
    }

    if !dry_run {
        if let Some(cur_exe) = exe_path {
            if path_is_on_drive_root(cur_exe, &target.root) {
                return Err(format!(
                    "Running gpu-unlock.exe from target drive {} cannot overwrite or format itself in-place on FAT32; run from a temp copy or extracted release folder.",
                    target.letter
                ));
            }
        }
    }

    if format_fat32 {
        if path_is_on_drive_root(repo_root, &target.root) {
            return Err(format!(
                "Cannot format target drive {}: source repository / firmware assets reside on that drive and would be erased before deployment.",
                target.letter
            ));
        }
        if !dry_run {
            if let Some(cwd) = cwd_path {
                if path_is_on_drive_root(cwd, &target.root) {
                    return Err(format!(
                        "Cannot format target drive {} while current working directory is inside it; switch to another drive first.",
                        target.letter
                    ));
                }
            }
            if !is_elevated {
                return Err(format!(
                    "Formatting USB drive {} requires Administrator privileges.",
                    target.letter
                ));
            }
        }
        let cap_bytes = if target.total_bytes > 0 {
            target.total_bytes
        } else {
            target.partition_bytes
        };
        if cap_bytes > 0
            && cap_bytes < total_bytes.saturating_add(FAT32_FORMAT_OVERHEAD_BYTES)
        {
            return Err(format!(
                "Insufficient capacity on {} to format & deploy (need ~{} MB + FAT32 overhead, capacity {} MB).",
                target.letter,
                total_bytes / (1024 * 1024),
                cap_bytes / (1024 * 1024)
            ));
        }
    } else if target.total_bytes > 0
        && target.free_bytes < net_needed.saturating_add(NON_FORMAT_MARGIN_BYTES)
    {
        return Err(format!(
            "Insufficient free space on {} (need ~{} MB, free {} MB).",
            target.letter,
            net_needed / (1024 * 1024),
            target.free_bytes / (1024 * 1024)
        ));
    }

    Ok(())
}

impl ManifestEntry {
    /// TRUE if `dest` already holds exactly this file.
    pub fn matches(&self, dest: &Path) -> bool {
        dest_matches_entry(dest, self.size_bytes, &self.sha256)
    }
}

fn dest_matches_entry(dest: &Path, expected_size: u64, expected_sha256: &str) -> bool {
    match fs::metadata(dest) {
        Ok(m) if m.is_file() && m.len() == expected_size => {}
        _ => return false,
    }
    match sha256_file(dest) {
        Ok((actual, size)) => size == expected_size && actual == expected_sha256,
        Err(_) => false,
    }
}

pub fn compute_net_required_bytes(target_root: &Path, manifest: &[ManifestEntry]) -> u64 {
    let mut delta = 0u64;
    let mut peak = 0u64;
    for entry in manifest {
        let dest = target_root.join(&entry.destination);
        if dest_matches_entry(&dest, entry.size_bytes, &entry.sha256) {
            continue;
        }
        let existing_len = fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
        // Peak while staging `<dest>.gu-new` alongside the existing file before replacement.
        peak = peak.max(delta.saturating_add(entry.size_bytes));
        if entry.size_bytes > existing_len {
            delta = delta.saturating_add(entry.size_bytes - existing_len);
        }
        peak = peak.max(delta);
    }
    peak
}

pub fn deploy_manifest_transactional(
    target_root: &Path,
    manifest: &[ManifestEntry],
    hide_s3: bool,
    lang: &str,
    identity_check: Option<(&str, &str)>,
    fail_after_count: Option<usize>,
) -> Result<(), DeployFailure> {
    let mut tx = TxJournal::new_with_root("usb", Some(target_root.to_path_buf())).map_err(|e| {
        DeployFailure {
            message: e,
            rollback: RollbackOutcome {
                ok: false,
                errors: Vec::new(),
                preserved_backup_dir: None,
            },
        }
    })?;
    let res: Result<(), String> = (|| {
        let next = usb_changes(target_root, manifest, hide_s3, lang)?;
        let old_scripts: &[&str] = if is_older_stick(target_root) { &OLD_STICK_FILES } else { &[] };
        for (idx, item) in manifest.iter().enumerate() {
            if let Some(limit) = fail_after_count {
                if idx >= limit {
                    return Err("Simulated mid-deployment write fault.".to_string());
                }
            }
            let is_boot_efi = item.destination.eq_ignore_ascii_case("EFI\\BOOT\\BOOTX64.EFI");
            if is_boot_efi {
                if let Some((letter, expected_id)) = identity_check {
                    let cur = win32::query_usb_target(letter)?;
                    if cur.identity != expected_id {
                        return Err(
                            "The selected USB drive changed before finalizing BOOTX64.EFI."
                                .to_string(),
                        );
                    }
                }
            }
            let dest = safe_join_relative(target_root, &item.destination)?;
            if !dest_matches_entry(&dest, item.size_bytes, &item.sha256) {
                tx.stage_verified_copy(&item.source_path, &item.sha256, &dest)?;
            }
        }

        let hide_cfg = safe_join_relative(target_root, "EFI\\BOOT\\hide_s3.cfg")?;
        if hide_s3 {
            tx.write_text_file(&hide_cfg, "HIDE_S3=1\r\n")?;
        } else if hide_cfg.exists() {
            let _ = tx.remove_file_backed(&hide_cfg)?;
        }

        let lang_cfg = safe_join_relative(target_root, "EFI\\BOOT\\lang.cfg")?;
        tx.write_text_file(&lang_cfg, &format!("{lang}\n"))?;

        let readme = safe_join_relative(target_root, "README-USB.txt")?;
        tx.write_text_file(&readme, &build_usb_readme(hide_s3))?;

        for old in old_scripts {
            let path = safe_join_relative(target_root, old)?;
            if is_own_script(&path) {
                tx.remove_file_backed(&path)?;
            }
        }

        // A successful copy includes a read-back. Keep the journal until it passes.
        for (name, expected) in &next {
            if tx.read_back.contains(&target_root.join(name)) {
                continue;
            }
            if &sha256_file(&target_root.join(name))?.0 != expected {
                return Err(format!("USB read-back failed: {name}"));
            }
        }
        tx.write_text_file(&target_root.join(USB_RECEIPT), &serde_json::to_string(&next).map_err(|e| e.to_string())?)?;
        Ok(())
    })();

    if let Err(err) = res {
        let rollback = tx.rollback();
        return Err(DeployFailure {
            message: err,
            rollback,
        });
    }
    tx.commit();
    Ok(())
}

fn safe_join_relative(root: &Path, rel: &str) -> Result<PathBuf, String> {
    if rel.contains("..") || rel.starts_with(['\\', '/']) {
        return Err(format!("Unsafe relative path '{rel}'."));
    }
    Ok(root.join(rel))
}

fn build_usb_readme(hide_s3: bool) -> String {
    let p_line = if hide_s3 {
        ""
    } else {
        "   - [P] Like U, but the card also stays unlocked after sleep mode\n"
    };
    format!(
        "\
# UNIVERSAL GPU UNLOCK {VERSION_TAG} - USB stick

## Start from this stick
1. Restart the PC and press the boot menu key again and again: F8 (ASUS), F11 (MSI, ASRock), F12 (Gigabyte).
2. Choose the entry with 'USB'.
3. Press a key in the menu:
   - [U] Unlock once (until you switch the PC off)
{p_line}   - [I] Always unlock automatically, without the stick (type INSTALL and press Enter)
   - [R] Remove the automatic unlock (type REMOVE and press Enter)
   - [S] Start Windows normally, without unlocking
4. In Windows, start Universal-GPU-Unlock.exe. It says if your card is unlocked.
   For a full read-only checklist, run: bin\\gpu-unlock.exe status

## Emergency bypass (auto-unlock [I])
- Tap ESC early during startup to skip auto-unlock once.
- After 3 incomplete starts, auto-unlock turns itself off automatically.
- In Windows, Universal-GPU-Unlock.exe has a switch to pause auto-unlock.

Help with pictures: https://brightraider.github.io/universal-gpu-unlock/
"
    )
}

#[derive(serde::Deserialize)]
struct PsPartitionProbe {
    existing: Option<ExistingUnlockPartition>,
    candidates: Vec<PartitionCandidate>,
}

/// Lists an existing unlock partition and the GPT volumes that can give up 512 MB. Read-only.
const PARTITION_PROBE_PS: &str = r#"
$ErrorActionPreference = 'Stop'
$existing = $null
try {
    $ex = Get-Disk -ErrorAction Stop |
        Where-Object { $_.PartitionStyle -eq 'GPT' -and $_.BusType -in 'ATA','SATA','SAS','NVMe','RAID','SCSI','SCM','UFS','MMC' } |
        Get-Partition -ErrorAction SilentlyContinue |
        Where-Object { -not $_.IsBoot -and -not $_.IsSystem -and $_.GptType -eq '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}' -and $_.Size -le 2GB } |
        Get-Volume -ErrorAction SilentlyContinue |
        Where-Object { $_.FileSystemLabel -in 'GPU_UNLOCK','UNLOCK_ESP' -and $_.FileSystem -eq 'FAT32' } |
        Select-Object -First 1
    if ($ex) {
        $existing = [pscustomobject]@{
            drive_letter = if ($ex.DriveLetter) { [string]$ex.DriveLetter } else { $null }
            label = [string]$ex.FileSystemLabel
            size_mb = [uint64][math]::Round($ex.Size / 1MB)
            filesystem = [string]$ex.FileSystem
        }
    }
} catch { }

$candidates = @()
$vols = Get-Volume -ErrorAction SilentlyContinue | Where-Object {
    $_.DriveType -eq 'Fixed' -and $_.DriveLetter -and ($_.FileSystem -in 'NTFS','ReFS') -and $_.SizeRemaining -ge 1073741824
}
foreach ($v in $vols) {
    $part = Get-Partition -DriveLetter $v.DriveLetter -ErrorAction SilentlyContinue
    if (-not $part) { continue }
    $disk = Get-Disk -Number $part.DiskNumber -ErrorAction SilentlyContinue
    if ($disk -and $disk.PartitionStyle -eq 'GPT' -and $disk.UniqueId -and $part.Guid -and
        $disk.BusType -in 'ATA','SATA','SAS','NVMe','RAID','SCSI','SCM','UFS','MMC') {
        $candidates += [pscustomobject]@{
            drive_letter = [string]$v.DriveLetter
            label = if ($v.FileSystemLabel) { [string]$v.FileSystemLabel } else { '(No Label)' }
            disk_number = [uint32]$part.DiskNumber
            disk_name = [string]$disk.FriendlyName
            partition_number = [uint32]$part.PartitionNumber
            total_gb = [math]::Round($v.Size / 1GB, 1)
            free_gb = [math]::Round($v.SizeRemaining / 1GB, 1)
            is_system_drive = ($v.DriveLetter -eq $env:SystemDrive.TrimEnd(':'))
            disk_unique_id = [string]$disk.UniqueId
            partition_guid = [string]$part.Guid
        }
    }
}
$sorted = @($candidates | Sort-Object @{ Expression = 'is_system_drive' }, @{ Expression = 'free_gb'; Descending = $true })
[pscustomobject]@{ existing = $existing; candidates = $sorted } | ConvertTo-Json -Depth 4 -Compress
"#;

/// Shrinks the selected volume by 512 MB and creates the FAT32 partition. The script checks the
/// result of every step and grows the volume back if no new partition was created.
fn create_partition_script(selected: &PartitionCandidate, hidden: bool) -> String {
    let hidden_flag = if hidden { "$true" } else { "$false" };
    let expected_disk_id = selected.disk_unique_id.replace('\'', "''");
    let expected_part_guid = selected.partition_guid.replace('\'', "''");
    format!(
        "$ErrorActionPreference = 'Stop'\n\
         $diskNum = {}\n\
         $partNum = {}\n\
         $expectedDiskId = '{expected_disk_id}'\n\
         $expectedGuid = '{expected_part_guid}'\n\
         $shrinkBytes = 512MB\n\
         $disk = Get-Disk -Number $diskNum -ErrorAction Stop\n\
         $source = Get-Partition -DiskNumber $diskNum -PartitionNumber $partNum -ErrorAction Stop\n\
         $origDiskId = $disk.UniqueId\n\
         $origGuid = $source.Guid\n\
         if ($expectedDiskId -and $origDiskId -ne $expectedDiskId) {{ throw 'Target disk changed since preflight (UniqueId mismatch).' }}\n\
         if ($expectedGuid -and $origGuid -ne $expectedGuid) {{ throw 'Target partition changed since preflight (GUID mismatch).' }}\n\
         $origSize = $source.Size\n\
         # New-Partition can refuse an offset that is not on a 1 MB boundary.\n\
         $targetSize = $origSize - $shrinkBytes - (($source.Offset + $origSize) % 1MB)\n\
         $supported = Get-PartitionSupportedSize -InputObject $source -ErrorAction Stop\n\
         if ($targetSize -lt $supported.SizeMin) {{ throw 'Partition cannot be shrunk by 512 MB (SizeMin limit).' }}\n\
         $shrunkDone = $false\n\
         $newPart = $null\n\
         try {{\n\
             Resize-Partition -InputObject $source -Size $targetSize -ErrorAction Stop\n\
             $shrunkDone = $true\n\
             $shrunk = Get-Partition -DiskNumber $diskNum -PartitionNumber $partNum -ErrorAction Stop\n\
             if ($shrunk.Guid -ne $origGuid -or $shrunk.Size -ne $targetSize -or (Get-Disk -Number $diskNum).UniqueId -ne $origDiskId) {{ throw 'Shrink result mismatch.' }}\n\
             $offset = $shrunk.Offset + $shrunk.Size\n\
             $created = New-Partition -InputObject $disk -Offset $offset -Size $shrinkBytes -ErrorAction Stop\n\
             $newPart = Get-Partition -DiskNumber $diskNum -PartitionNumber $created.PartitionNumber -ErrorAction Stop\n\
             $null = Format-Volume -Partition $newPart -FileSystem FAT32 -NewFileSystemLabel 'GPU_UNLOCK' -Confirm:$false -ErrorAction Stop\n\
             if ({hidden_flag}) {{\n\
                 Set-Partition -InputObject $newPart -NoDefaultDriveLetter $true -ErrorAction Stop\n\
                 $newPart = Get-Partition -DiskNumber $diskNum -PartitionNumber $newPart.PartitionNumber -ErrorAction Stop\n\
                 if ($newPart.DriveLetter) {{ Remove-PartitionAccessPath -InputObject $newPart -AccessPath \"$($newPart.DriveLetter):\\\" -ErrorAction Stop }}\n\
             }} elseif (-not $newPart.DriveLetter) {{\n\
                 Add-PartitionAccessPath -InputObject $newPart -AssignDriveLetter -ErrorAction Stop\n\
                 $newPart = Get-Partition -DiskNumber $diskNum -PartitionNumber $newPart.PartitionNumber -ErrorAction Stop\n\
             }}\n\
             $dl = if ($newPart.DriveLetter) {{ [string]$newPart.DriveLetter }} else {{ '' }}\n\
             Write-Output \"OK|$dl\"\n\
         }} catch {{\n\
             $errMsg = $_.Exception.Message\n\
             $rolled = $false\n\
             if ($newPart) {{\n\
                 try {{ Remove-Partition -InputObject $newPart -Confirm:$false -ErrorAction Stop; $newPart = $null }} catch {{ }}\n\
             }}\n\
             if ($shrunkDone -and -not $newPart) {{\n\
                 try {{ Resize-Partition -DiskNumber $diskNum -PartitionNumber $partNum -Size $origSize -ErrorAction Stop; $rolled = $true }} catch {{ }}\n\
             }}\n\
             throw \"$errMsg|ROLLED=$rolled\"\n\
         }}",
        selected.disk_number, selected.partition_number
    )
}

pub fn install_partition(
    target_drive: Option<&str>,
    hidden: bool,
    assume_yes: bool,
    dry_run: bool,
) -> Result<PartitionInstallReport, String> {
    let raw_json = win32::run_powershell_encoded(PARTITION_PROBE_PS)?;
    let probe: PsPartitionProbe = serde_json::from_str(&raw_json)
        .map_err(|e| format!("Failed to inspect GPT partition candidates: {e}"))?;

    if let Some(ex) = probe.existing {
        return Ok(PartitionInstallReport {
            ok: true,
            dry_run,
            already_exists: Some(ex.clone()),
            selected: None,
            candidates: probe.candidates,
            hidden,
            shrink_bytes: 0,
            created_drive_letter: ex.drive_letter.clone(),
            rolled_back: false,
            message: format!(
                "Dedicated unlock partition '{}' ({} MB {}) already exists.",
                ex.label, ex.size_mb, ex.filesystem
            ),
        });
    }

    if probe.candidates.is_empty() {
        return Err(
            "No suitable GPT NTFS/ReFS volumes with >= 1 GB free space were found.".to_string(),
        );
    }

    let selected = if let Some(td) = target_drive {
        let ch = win32::parse_drive_letter(td)?.to_string();
        probe
            .candidates
            .iter()
            .find(|c| c.drive_letter.eq_ignore_ascii_case(&ch))
            .cloned()
            .ok_or_else(|| format!("Target volume {ch}: is not eligible for shrinking."))?
    } else {
        probe.candidates[0].clone()
    };

    if dry_run {
        return Ok(PartitionInstallReport {
            ok: true,
            dry_run: true,
            already_exists: None,
            selected: Some(selected.clone()),
            candidates: probe.candidates,
            hidden,
            shrink_bytes: PARTITION_SIZE_BYTES,
            created_drive_letter: None,
            rolled_back: false,
            message: format!(
                "Dry-run: would shrink {}:\\ (Disk {}, {} GB free) by 512 MB and create FAT32 partition 'GPU_UNLOCK' (hidden={hidden}).",
                selected.drive_letter, selected.disk_number, selected.free_gb
            ),
        });
    }

    if !assume_yes {
        return Err("Creating the 512 MB partition non-interactively requires --yes.".to_string());
    }
    if !win32::is_elevated() {
        return Err("Partition creation requires Administrator privileges.".to_string());
    }

    match win32::run_powershell_encoded(&create_partition_script(&selected, hidden)) {
        Ok(out) => {
            let dl = out
                .strip_prefix("OK|")
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            Ok(PartitionInstallReport {
                ok: true,
                dry_run: false,
                already_exists: None,
                selected: Some(selected.clone()),
                candidates: probe.candidates,
                hidden,
                shrink_bytes: PARTITION_SIZE_BYTES,
                created_drive_letter: dl.clone(),
                rolled_back: false,
                message: match dl {
                    Some(l) => format!("Created 512 MB FAT32 partition 'GPU_UNLOCK' at {l}:."),
                    None => "Created hidden 512 MB FAT32 partition 'GPU_UNLOCK'.".to_string(),
                },
            })
        }
        Err(err) => {
            let rolled = err.contains("|ROLLED=True") || err.contains("|ROLLED=true");
            let clean = err
                .split("|ROLLED=")
                .next()
                .unwrap_or(&err)
                .trim();
            if rolled {
                Err(format!("Partition creation failed (rolled back): {clean}"))
            } else {
                Err(format!("Partition creation failed: {clean}"))
            }
        }
    }
}

/// What a step of uninstall removed (or would remove), plus warnings.
#[derive(Default)]
struct UninstallLog {
    nvram_slots_removed: Vec<String>,
    files_removed: Vec<String>,
    dirs_removed: Vec<String>,
    windows_cleaned: Vec<String>,
    warnings: Vec<String>,
}

pub fn uninstall(
    include_esp: bool,
    clean_windows: bool,
    dry_run: bool,
) -> Result<UninstallReport, String> {
    let mut log = UninstallLog::default();

    // Step A: AdaUnlock Driver#### / DriverOrder in UEFI NVRAM
    let nvram_status = uninstall_nvram(dry_run, &mut log)?;

    // Step B: files on internal FAT32 volumes (never touches USB sticks or Windows OS boot files).
    // The ESP stays mounted until the guard is dropped.
    let esp_guard = if include_esp { mount_esp_for_uninstall(dry_run, &mut log)? } else { None };
    let mut files = Vec::new();
    let mut asset_dirs = Vec::new();
    for root in internal_uninstall_roots(esp_guard.as_ref().map(|g| g.root_path()).as_deref()) {
        collect_internal_uninstall_paths(&root, &mut files, &mut asset_dirs);
    }
    uninstall_files(&files, &asset_dirs, dry_run, &mut log)?;

    // Step C: Optional Windows tweaks/task cleanup
    if clean_windows {
        // The logs on the extra partition go with it. On the boot partition of Windows nothing may stay.
        if let Some((root, _)) = disks::windows_boot_partition() {
            remove_leftovers(Path::new(&root), dry_run, &mut log);
        }
        uninstall_windows_settings(dry_run, &mut log);
    }

    let verb = if dry_run { "Dry-run uninstall" } else { "Uninstall" };
    let message = format!(
        "{verb}: {} NVRAM slot(s), {} file(s), {} asset dir(s), {} Windows setting(s).",
        log.nvram_slots_removed.len(),
        log.files_removed.len(),
        log.dirs_removed.len(),
        log.windows_cleaned.len()
    );
    Ok(UninstallReport {
        ok: log.warnings.is_empty(),
        dry_run,
        nvram_status,
        nvram_slots_removed: log.nvram_slots_removed,
        files_removed: log.files_removed,
        dirs_removed: log.dirs_removed,
        windows_cleaned: log.windows_cleaned,
        rolled_back: false,
        warnings: log.warnings,
        message,
    })
}

/// Finds our Driver#### options and, unless this is a dry run, removes them. Returns the NVRAM status.
fn uninstall_nvram(dry_run: bool, log: &mut UninstallLog) -> Result<String, String> {
    let priv_guard = match win32::SystemEnvPrivilege::acquire() {
        Ok(p) => p,
        Err(e) if dry_run => {
            log.warnings.push(e);
            return Ok("privilege_required".to_string());
        }
        Err(e) => return Err(format!("Cannot access UEFI NVRAM during uninstall: {e}")),
    };
    // The boot menu entry of a setup without a USB stick. It never blocks the real removal.
    match internal_boot::uninstall_boot_entries(&priv_guard, dry_run) {
        Ok(names) => log.nvram_slots_removed.extend(names),
        Err(e) => log.warnings.push(format!("Boot menu entry: {e}")),
    }
    let mut captured: Vec<(String, Vec<u8>, u32)> = Vec::new();
    let own_slots = scan_own_driver_slots(&priv_guard, &mut captured);
    if own_slots.is_empty() {
        return Ok("none_present".to_string());
    }
    log.nvram_slots_removed
        .extend(own_slots.iter().map(|slot| format!("Driver{slot:04X}")));
    if dry_run {
        return Ok(format!("would_remove_{}", own_slots.len()));
    }
    remove_driver_slots(&priv_guard, &own_slots, &captured)?;
    Ok(format!("removed_{}", own_slots.len()))
}

/// Takes our slots out of DriverOrder, then deletes them. A failed delete restores everything.
fn remove_driver_slots(
    priv_guard: &win32::SystemEnvPrivilege,
    own_slots: &[u16],
    captured: &[(String, Vec<u8>, u32)],
) -> Result<(), String> {
    let mut prev_order: Option<(Vec<u8>, u32)> = None;
    match win32::read_efi_variable(priv_guard, EFI_GLOBAL_VARIABLE_GUID, "DriverOrder") {
        Ok(Some((order_bytes, order_attrs))) => {
            prev_order = Some((order_bytes.clone(), order_attrs));
            let new_order = filter_driver_order(&order_bytes, own_slots);
            if new_order != order_bytes {
                if let Err(e) = win32::write_efi_variable(
                    priv_guard,
                    EFI_GLOBAL_VARIABLE_GUID,
                    "DriverOrder",
                    order_attrs,
                    &new_order,
                ) {
                    return Err(format!("Failed updating UEFI DriverOrder: {e}"));
                }
            }
        }
        Ok(None) => {}
        Err(e) => return Err(format!("Failed reading UEFI DriverOrder: {e}")),
    }

    let mut deleted_so_far: Vec<(String, Vec<u8>, u32)> = Vec::new();
    let mut nv_err: Option<String> = None;
    for (name, data, attrs) in captured {
        if let Err(e) = win32::delete_efi_variable(
            priv_guard,
            EFI_GLOBAL_VARIABLE_GUID,
            name,
            *attrs,
        ) {
            nv_err = Some(e);
            break;
        }
        deleted_so_far.push((name.clone(), data.clone(), *attrs));
    }
    if let Some(e) = nv_err {
        let mut rollback_ok = true;
        for (name, data, attrs) in deleted_so_far.into_iter().rev() {
            if win32::write_efi_variable(
                priv_guard,
                EFI_GLOBAL_VARIABLE_GUID,
                &name,
                attrs,
                &data,
            )
            .is_err()
            {
                rollback_ok = false;
            }
        }
        if let Some((po, pa)) = prev_order {
            if win32::write_efi_variable(
                priv_guard,
                EFI_GLOBAL_VARIABLE_GUID,
                "DriverOrder",
                pa,
                &po,
            )
            .is_err()
            {
                rollback_ok = false;
            }
        }
        if rollback_ok {
            return Err(format!("UEFI NVRAM uninstall failed (rolled back): {e}"));
        } else {
            return Err(format!(
                "UEFI NVRAM uninstall failed (INCOMPLETE ROLLBACK — verify DriverOrder/Driver####): {e}"
            ));
        }
    }
    Ok(())
}

/// Mounts the Windows ESP. A dry run without administrator rights skips it with a warning.
fn mount_esp_for_uninstall(dry_run: bool, log: &mut UninstallLog) -> Result<Option<win32::MountedEspGuard>, String> {
    if dry_run && !win32::is_elevated() {
        log.warnings
            .push("Skipping live Windows ESP mount in --dry-run (not Administrator).".into());
        return Ok(None);
    }
    match win32::mount_windows_esp() {
        Ok(g) => Ok(Some(g)),
        Err(e) if dry_run => {
            log.warnings.push(e);
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

/// Internal volumes that may hold our files, each once, plus the mounted ESP.
pub fn internal_uninstall_roots(esp_root: Option<&str>) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mut seen = HashSet::new();
    for vol in win32::enumerate_log_roots() {
        if should_include_uninstall_volume(&vol, Path::new(&vol.root_path))
            && seen.insert(vol.root_path.to_ascii_lowercase())
        {
            roots.push(PathBuf::from(&vol.root_path));
        }
    }
    if let Some(root) = esp_root {
        if seen.insert(root.to_ascii_lowercase()) {
            roots.push(PathBuf::from(root));
        }
    }
    roots
}

/// Removes our files (rolled back together if one fails), then the asset folders.
fn uninstall_files(
    files: &[PathBuf],
    asset_dirs: &[PathBuf],
    dry_run: bool,
    log: &mut UninstallLog,
) -> Result<(), String> {
    let text = |p: &PathBuf| p.to_string_lossy().into_owned();
    if dry_run {
        log.files_removed.extend(files.iter().map(text));
        log.dirs_removed.extend(asset_dirs.iter().map(text));
        return Ok(());
    }
    if files.is_empty() && asset_dirs.is_empty() {
        return Ok(());
    }
    let mut tx = TxJournal::new("uninstall")?;
    for file in files {
        if let Err(e) = tx.remove_file_backed(file) {
            let rb = tx.rollback();
            return Err(format_rollback_details(
                &format!("File removal failed during uninstall: {e}"),
                &rb,
            ));
        }
        log.files_removed.push(text(file));
    }
    tx.commit();

    for dir in asset_dirs.iter().filter(|d| d.is_dir()) {
        match fs::remove_dir(dir) {
            Ok(()) => log.dirs_removed.push(text(dir)),
            Err(e) => log.warnings.push(format!(
                "Failed to remove asset directory {}: {e}",
                dir.display()
            )),
        }
    }
    Ok(())
}

/// The logs, and folders of the unlock that are empty now.
fn remove_leftovers(root: &Path, dry_run: bool, log: &mut UninstallLog) {
    // Before 1.8.13 the logs were in the second folder.
    for logs in ["GPU-UNLOCK", "AD102-UNLOCK"].map(|f| root.join(f)).iter().filter(|f| f.is_dir()) {
        if !dry_run {
            for entry in fs::read_dir(logs).into_iter().flatten().flatten() {
                let name = entry.file_name().to_string_lossy().to_ascii_uppercase();
                let run = name.strip_prefix("RUN").and_then(|n| n.strip_suffix(".TXT"))
                    .is_some_and(|s| s.len()==4 && s.bytes().all(|b| b.is_ascii_digit()));
                if run || matches!(name.as_str(), "DXE_PEND.CNT"|"ATTEMPT.FLG"|"DISABLE.FLG") {
                    if let Err(e) = fs::remove_file(entry.path()) { log.warnings.push(e.to_string()); }
                }
            }
        }
        match if dry_run { Ok(()) } else { fs::remove_dir(logs) } {
            Ok(()) => log.dirs_removed.push(logs.to_string_lossy().into_owned()),
            Err(e) => log.warnings.push(format!("Failed to remove {}: {e}", logs.display())),
        }
    }
    if !dry_run {
        for folder in ["EFI\\GPU-UNLOCK", "EFI\\Drivers"] {
            // Fails if something is in it, and then it stays.
            let _ = fs::remove_dir(root.join(folder));
        }
    }
}

fn uninstall_windows_settings(dry_run: bool, log: &mut UninstallLog) {
    match tweak::tweak_wake_task("disable", None, None, None, None, dry_run) {
        Ok(r) if r.changed || dry_run => log.windows_cleaned.push(format!("wake-task: {}",r.message)),
        Ok(_) => (),
        Err(e) => log.warnings.push(format!("wake-task cleanup: {e}")),
    }
    for (name, result) in [
        ("idle-guard", tweak::tweak_idle_guard("disable", dry_run)),
        ("gsp", tweak::tweak_gsp("restore", dry_run)),
        // Sleep and Hibernate in the Start menu.
        ("sleep-button", tweak::tweak_sleep_button("restore", false, dry_run)),
        ("hibernate", tweak::tweak_hibernate("restore", dry_run)),
    ] {
        match result {
            Ok(r) => log.windows_cleaned.push(format!("{name}: {}", r.message)),
            Err(e) => log.warnings.push(format!("{name} cleanup: {e}")),
        }
    }
}

fn scan_own_driver_slots(
    priv_guard: &win32::SystemEnvPrivilege,
    captured: &mut Vec<(String, Vec<u8>, u32)>,
) -> Vec<u16> {
    let mut slots: std::collections::BTreeSet<u16> = (0..DRIVER_SCAN_SLOTS as u16).collect();
    if let Ok(Some((order_bytes, _))) =
        win32::read_efi_variable(priv_guard, EFI_GLOBAL_VARIABLE_GUID, "DriverOrder")
    {
        for chunk in order_bytes.chunks_exact(2) {
            slots.insert(u16::from_le_bytes([chunk[0], chunk[1]]));
        }
    }
    let mut own = Vec::new();
    for slot in slots {
        let name = format!("Driver{slot:04X}");
        if let Ok(Some((data, attrs))) =
            win32::read_efi_variable(priv_guard, EFI_GLOBAL_VARIABLE_GUID, &name)
        {
            if is_own_efi_load_option(&data) {
                own.push(slot);
                captured.push((name, data, attrs));
            }
        }
    }
    own
}

pub fn should_include_uninstall_volume(vol: &win32::VolumeRoot, root_path: &Path) -> bool {
    let upper_lbl = vol.volume_label.trim().to_ascii_uppercase();
    let is_dedicated_part = upper_lbl == "GPU_UNLOCK" || upper_lbl == "UNLOCK_ESP";
    if !is_dedicated_part && !vol.is_hidden {
        return false;
    }
    if vol.drive_type != win32::DRIVE_FIXED_TYPE {
        return false;
    }
    if !matches!(vol.bus_type, Some(bus) if bus != win32::BUS_TYPE_USB) {
        return false;
    }
    // Only a stick has the program in its main folder.
    if [PROGRAM, "Setup.bat"].iter().any(|name| root_path.join(name).is_file()) {
        return false;
    }
    true
}

pub fn is_own_efi_load_option(option: &[u8]) -> bool {
    let header_len = 6usize;
    let desc_utf16: Vec<u8> = "AdaUnlock\0"
        .encode_utf16()
        .flat_map(|u| u.to_le_bytes())
        .collect();
    if option.len() < header_len + desc_utf16.len() {
        return false;
    }
    if &option[header_len..header_len + desc_utf16.len()] != desc_utf16.as_slice() {
        return false;
    }
    let list_len = u16::from_le_bytes([option[4], option[5]]) as usize;
    let list_at = header_len + desc_utf16.len();
    if list_len > option.len().saturating_sub(list_at) {
        return false;
    }
    let list_slice = &option[list_at..list_at + list_len];
    let mut candidates = vec!["\\EFI\\Drivers\\AdaUnlockDxe.efi\0".to_string()];
    for slot in 1..=9 {
        candidates.push(format!("\\EFI\\Drivers\\AdaUnlockDxe{slot}.efi\0"));
        candidates.push(format!("\\EFI\\Drivers\\AdaUnlockDx{slot}.efi\0"));
    }
    for cand in candidates {
        let pattern: Vec<u8> = cand.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        if list_slice.windows(pattern.len()).any(|w| w == pattern.as_slice()) {
            return true;
        }
    }
    false
}

pub fn filter_driver_order(order_bytes: &[u8], own_slots: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(order_bytes.len());
    for pair in order_bytes.chunks_exact(2) {
        let val = u16::from_le_bytes([pair[0], pair[1]]);
        if !own_slots.contains(&val) {
            out.extend_from_slice(pair);
        }
    }
    out
}

#[derive(Debug, Clone, Serialize)]
pub struct DriverOrderStatus {
    pub status: String,
    pub adaunlock_in_driver_order: bool,
    pub adaunlock_slots_in_order: Vec<String>,
    pub driver_order_entries: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FirmwareBootDiagnostic {
    pub boot_current: win32::UefiBootCurrentInfo,
    pub driver_order: DriverOrderStatus,
    pub has_current_boot_log_proof: bool,
    pub has_dxe_boot_phase: bool,
    pub driver_order_possibly_ignored: bool,
    pub fast_boot_suspected: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secure_boot_cert_in_db: Option<bool>,
    pub secure_boot_blocks: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostic_hint: Option<String>,
}

pub fn read_driver_order_status_with_priv(priv_guard: &win32::SystemEnvPrivilege) -> DriverOrderStatus {
    let raw = match win32::read_efi_variable(priv_guard, EFI_GLOBAL_VARIABLE_GUID, "DriverOrder") {
        Ok(Some((bytes, _))) => bytes,
        Ok(None) => {
            return DriverOrderStatus {
                status: "not_present".to_string(),
                adaunlock_in_driver_order: false,
                adaunlock_slots_in_order: Vec::new(),
                driver_order_entries: Vec::new(),
                error: None,
            };
        }
        Err(err) => {
            return DriverOrderStatus {
                status: "read_error".to_string(),
                adaunlock_in_driver_order: false,
                adaunlock_slots_in_order: Vec::new(),
                driver_order_entries: Vec::new(),
                error: Some(err),
            };
        }
    };

    let slots = win32::parse_efi_u16_list(&raw);
    let driver_order_entries: Vec<String> = slots.iter().map(|s| format!("Driver{s:04X}")).collect();
    let mut adaunlock_slots_in_order = Vec::new();
    for slot in &slots {
        let name = format!("Driver{slot:04X}");
        if let Ok(Some((data, _))) =
            win32::read_efi_variable(priv_guard, EFI_GLOBAL_VARIABLE_GUID, &name)
        {
            if is_own_efi_load_option(&data) {
                adaunlock_slots_in_order.push(name);
            }
        }
    }
    let adaunlock_in_driver_order = !adaunlock_slots_in_order.is_empty();
    let status = if adaunlock_in_driver_order {
        "present_in_order"
    } else {
        "not_in_order"
    }
    .to_string();

    DriverOrderStatus {
        status,
        adaunlock_in_driver_order,
        adaunlock_slots_in_order,
        driver_order_entries,
        error: None,
    }
}

#[cfg(test)]
pub fn evaluate_firmware_boot_diagnostic(
    boot_current: win32::UefiBootCurrentInfo,
    driver_order: DriverOrderStatus,
    has_dxe_boot_phase: bool,
    run_logs: &[logs::RunLogCandidate],
) -> FirmwareBootDiagnostic {
    evaluate_firmware_boot_diagnostic_with_sb(
        boot_current,
        driver_order,
        has_dxe_boot_phase,
        run_logs,
        None,
        false,
    )
}

pub fn evaluate_firmware_boot_diagnostic_with_sb(
    boot_current: win32::UefiBootCurrentInfo,
    driver_order: DriverOrderStatus,
    has_dxe_boot_phase: bool,
    run_logs: &[logs::RunLogCandidate],
    secure_boot_cert_in_db: Option<bool>,
    fast_boot_suspected: bool,
) -> FirmwareBootDiagnostic {
    let has_current_boot_log_proof = run_logs
        .iter()
        .any(|log| log.from_current_boot && log.unlock_ok);
    let driver_order_possibly_ignored =
        driver_order.adaunlock_in_driver_order && !has_current_boot_log_proof && !has_dxe_boot_phase;

    let diagnostic_hint = if driver_order_possibly_ignored {
        let slots_txt = driver_order.adaunlock_slots_in_order.join(", ");
        if secure_boot_cert_in_db == Some(false) {
            Some(format!(
                "AdaUnlock ({slots_txt}) is present in UEFI DriverOrder, but Secure Boot is enabled and AdaUnlock_SecureBoot.cer is NOT enrolled in UEFI db — firmware skipped loading the driver. Enroll AdaUnlock_SecureBoot.cer in BIOS Key Management (db -> Append) or disable Secure Boot."
            ))
        } else if fast_boot_suspected {
            Some(format!(
                "AdaUnlock ({slots_txt}) is present in UEFI DriverOrder but did not run, and Windows reports that the firmware took a shortcut at this start (Kernel-Boot event 30, LoadOSImageStart = 0). BIOS Fast Boot probably skipped the driver: turn Fast Boot off in the BIOS and restart."
            ))
        } else {
            let boot_target = match (
                boot_current.entry_name.as_deref(),
                boot_current.description.as_deref().filter(|s| !s.is_empty()),
            ) {
                (Some(entry), Some(desc)) => format!("{entry} (\"{desc}\")"),
                (Some(entry), None) => entry.to_string(),
                _ => "an unknown Boot#### entry".to_string(),
            };
            Some(format!(
                "AdaUnlock ({slots_txt}) is present in UEFI DriverOrder, but neither a current-boot RUN*.TXT unlock log nor AdaUnlockBootPhase was recorded; firmware booted {boot_target} instead and may have ignored DriverOrder (seen on some MSI/ASRock boards; see docs/OPERATIONS_AND_PERSISTENCE.md#dxe-dispatch-diagnostics-issue-27)."
            ))
        }
    } else {
        None
    };

    FirmwareBootDiagnostic {
        boot_current,
        driver_order,
        has_current_boot_log_proof,
        has_dxe_boot_phase,
        driver_order_possibly_ignored,
        fast_boot_suspected,
        secure_boot_cert_in_db,
        secure_boot_blocks: false,
        diagnostic_hint,
    }
}

/// Will Secure Boot stop my boot files? A missing key alone does not prove it: many MSI boards come with
/// "Image Execution Policy: Always Execute" and start files with an unknown key as well. If a file with my
/// key already ran at this start, this PC lets it through too.
/// If an MSI board does stop them, Windows starts as usual and the program shows E17.
fn secure_boot_blocks(cert_in_db: Option<bool>, ran_this_start: bool, msi_board: bool) -> bool {
    cert_in_db == Some(false) && !ran_this_start && !msi_board
}

pub fn read_firmware_boot_diagnostic(
    has_dxe_boot_phase: bool,
    run_logs: &[logs::RunLogCandidate],
) -> FirmwareBootDiagnostic {
    let sb_on = win32::get_secure_boot_enabled() == Some(true);
    let (boot_current, driver_order, sb_cert_in_db) = match win32::SystemEnvPrivilege::acquire() {
        Ok(priv_guard) => (
            win32::read_boot_current_with_priv(&priv_guard),
            read_driver_order_status_with_priv(&priv_guard),
            if sb_on {
                win32::check_adaunlock_cert_in_secure_boot_db(&priv_guard)
            } else {
                None
            },
        ),
        Err(err) => (
            win32::UefiBootCurrentInfo {
                status: "privilege_required".to_string(),
                boot_current_id: None,
                entry_name: None,
                description: None,
                file_path: None,
                error: Some(err.clone()),
            },
            DriverOrderStatus {
                status: "privilege_required".to_string(),
                adaunlock_in_driver_order: false,
                adaunlock_slots_in_order: Vec::new(),
                driver_order_entries: Vec::new(),
                error: Some(err),
            },
            None,
        ),
    };
    let mut diagnostic = evaluate_firmware_boot_diagnostic_with_sb(
        boot_current,
        driver_order,
        has_dxe_boot_phase,
        run_logs,
        sb_cert_in_db,
        win32::bios_fast_boot_suspected(win32::windows_boot_timestamp_unix()),
    );
    let ran_this_start = has_dxe_boot_phase || diagnostic.has_current_boot_log_proof;
    diagnostic.secure_boot_blocks = secure_boot_blocks(sb_cert_in_db, ran_this_start, win32::is_msi_board());
    diagnostic
}

#[derive(Debug, Clone, Serialize)]
pub struct SticklessUpgradeStatus {
    pub installed_on_disk: bool,
    pub adaunlock_in_driver_order: bool,
    pub legacy_slot_names_present: bool,
    pub active_slot_count: usize,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_volume: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_binary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_sha256: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub asset_mismatches: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<String>,
}

fn find_active_dxe_slot_on_volume(root: &Path) -> (Option<PathBuf>, bool, usize) {
    let drivers_dir = root.join("EFI").join("Drivers");
    let mut legacy_present = false;
    let mut slot_count = 0usize;
    let mut latest: Option<PathBuf> = None;

    for slot in 1..=9 {
        let legacy = drivers_dir.join(format!("AdaUnlockDx{slot}.efi"));
        if legacy.is_file() {
            legacy_present = true;
            slot_count += 1;
            latest = Some(legacy);
        }
        let modern = drivers_dir.join(format!("AdaUnlockDxe{slot}.efi"));
        if modern.is_file() {
            slot_count += 1;
            latest = Some(modern);
        }
    }
    let main_dxe = drivers_dir.join("AdaUnlockDxe.efi");
    if main_dxe.is_file() {
        slot_count += 1;
        if latest.is_none() {
            latest = Some(main_dxe);
        }
    }
    // Next to the internal boot menu this copy only waits for [I], so it is not installed yet.
    let boot_dxe = root.join("EFI").join("BOOT").join("AdaUnlockDxe.efi");
    let staged = root.join(internal_boot::APP_DESTINATION).is_file();
    if latest.is_none() && boot_dxe.is_file() && !staged {
        slot_count += 1;
        latest = Some(boot_dxe);
    }
    (latest, legacy_present, slot_count)
}

/// Decides whether a stickless (internal ESP) install is current.
///
/// `active_driver_paths` are the file paths of the AdaUnlock Driver#### options in
/// DriverOrder (e.g. `\EFI\Drivers\AdaUnlockDxe2.efi`). The binary they point to is the
/// one the firmware runs, so it is compared first; the highest-numbered slot file is only
/// a fallback when the paths are unknown (no privilege) or not found on the volume.
pub fn evaluate_stickless_upgrade_roots(
    roots: &[PathBuf],
    target_repo: Option<&Path>,
    driver_order: &DriverOrderStatus,
    active_driver_paths: &[String],
) -> SticklessUpgradeStatus {
    let target_dxe = target_repo.map(|r| r.join("bin").join("AdaUnlockDxe.efi"));
    let target_sha256 = target_dxe
        .as_ref()
        .filter(|p| p.is_file())
        .and_then(|p| sha256_file(p).ok().map(|(h, _)| h));

    let mut chosen_root: Option<&PathBuf> = None;
    let mut chosen_bin: Option<PathBuf> = None;
    let mut legacy_slot_names_present = false;
    let mut active_slot_count = 0usize;

    for root in roots {
        let (latest, legacy, slots) = find_active_dxe_slot_on_volume(root);
        let from_driver_order = active_driver_paths
            .iter()
            .map(|p| root.join(p.trim().trim_start_matches(['\\', '/'])))
            .find(|p| p.is_file());
        if let Some(bin) = from_driver_order.or(latest) {
            chosen_root = Some(root);
            chosen_bin = Some(bin);
            legacy_slot_names_present = legacy;
            active_slot_count = slots;
            break;
        }
    }

    let installed_sha256 = chosen_bin
        .as_ref()
        .and_then(|p| sha256_file(p).ok().map(|(h, _)| h));

    let mut asset_mismatches = Vec::new();
    if let (Some(root), Some(repo)) = (chosen_root, target_repo) {
        for family in ["AD102-ASSETS", "GA102-ASSETS", "TU102-ASSETS"] {
            let installed_dir = root.join(family);
            let source_dir = repo.join("assets").join(family);
            if installed_dir.is_dir() && source_dir.is_dir() {
                if let Ok(entries) = fs::read_dir(&source_dir) {
                    for entry in entries.flatten() {
                        let src_file = entry.path();
                        // Notes such as TU102-ASSETS/README.txt are never copied to the PC.
                        if !src_file.is_file() || src_file.extension().is_none_or(|e| e != "bin") {
                            continue;
                        }
                        let Some(name) = src_file.file_name() else {
                            continue;
                        };
                        let dst_file = installed_dir.join(name);
                        let mismatch = if !dst_file.is_file() {
                            true
                        } else {
                            match (sha256_file(&src_file), sha256_file(&dst_file)) {
                                (Ok((sa, _)), Ok((sb, _))) => sa != sb,
                                _ => true,
                            }
                        };
                        if mismatch {
                            asset_mismatches.push(format!("{family}/{}", name.to_string_lossy()));
                        }
                    }
                }
            }
        }
    }

    let installed_on_disk = chosen_bin.is_some();
    let in_order = driver_order.adaunlock_in_driver_order;
    // Without the SystemEnvironment privilege DriverOrder is unknown, not empty.
    let order_known = !matches!(driver_order.status.as_str(), "privilege_required" | "read_error");

    let (status, recommendation) = if !installed_on_disk && !in_order {
        ("not_installed".to_string(), None)
    } else if in_order
        && (legacy_slot_names_present
            || active_slot_count >= 9
            || !asset_mismatches.is_empty())
    {
        (
            "reinstall_via_remove_recommended".to_string(),
            Some(
                "Stickless [I] installation uses legacy/full DXE slots or differing assets. Run Universal-GPU-Unlock.exe and click the green button, which replaces it. With a USB stick: press [R] -> reboot -> [I] instead of direct [I]."
                    .to_string(),
            ),
        )
    } else if installed_on_disk && order_known && !in_order {
        // The DXE disables itself (leaves DriverOrder) after a failed unlock, so a file on
        // disk alone does not mean the stickless unlock runs.
        (
            "installed_not_in_driver_order".to_string(),
            Some(
                "AdaUnlockDxe.efi is on the internal ESP but not in DriverOrder, so it does not run (it disables itself after a failed unlock). Run Universal-GPU-Unlock.exe and click the green button to enable it again. With a USB stick: press [I] to enable it, or [R] to remove it."
                    .to_string(),
            ),
        )
    } else if installed_on_disk
        && target_sha256.is_some()
        && installed_sha256 == target_sha256
        && asset_mismatches.is_empty()
    {
        ("up_to_date".to_string(), None)
    } else if installed_on_disk && target_sha256.is_some() {
        (
            "in_place_ok".to_string(),
            Some(
                "Stickless [I] update available: run Universal-GPU-Unlock.exe and click the green button, or boot the updated USB and choose [I]."
                    .to_string(),
            ),
        )
    } else {
        ("unknown".to_string(), None)
    };

    SticklessUpgradeStatus {
        installed_on_disk,
        adaunlock_in_driver_order: in_order,
        legacy_slot_names_present,
        active_slot_count,
        status,
        installed_volume: chosen_root.map(|r| r.to_string_lossy().into_owned()),
        active_binary: chosen_bin.map(|p| p.to_string_lossy().into_owned()),
        installed_sha256,
        target_sha256,
        asset_mismatches,
        recommendation,
    }
}

/// `repo_root` holds the files of this version. Without it the status is "unknown" if something is installed.
pub fn inspect_stickless_upgrade_status(
    repo_root: Option<&Path>,
    driver_order: &DriverOrderStatus,
) -> SticklessUpgradeStatus {
    let volumes = win32::enumerate_log_roots();
    let internal_roots: Vec<PathBuf> = volumes
        .into_iter()
        .filter(|v| {
            let p = Path::new(&v.root_path);
            should_include_uninstall_volume(v, p)
        })
        .map(|v| PathBuf::from(v.root_path))
        .collect();
    let active_driver_paths = read_adaunlock_driver_paths(driver_order);
    evaluate_stickless_upgrade_roots(
        &internal_roots,
        repo_root,
        driver_order,
        &active_driver_paths,
    )
}

/// File paths of the AdaUnlock Driver#### options listed in DriverOrder, in boot order.
/// Empty when the SystemEnvironment privilege is missing or no option could be parsed.
fn read_adaunlock_driver_paths(driver_order: &DriverOrderStatus) -> Vec<String> {
    if driver_order.adaunlock_slots_in_order.is_empty() {
        return Vec::new();
    }
    let Ok(priv_guard) = win32::SystemEnvPrivilege::acquire() else {
        return Vec::new();
    };
    driver_order
        .adaunlock_slots_in_order
        .iter()
        .filter_map(|name| {
            match win32::read_efi_variable(&priv_guard, EFI_GLOBAL_VARIABLE_GUID, name) {
                Ok(Some((data, _))) => win32::parse_efi_load_option(&data)
                    .map(|opt| opt.file_path)
                    .filter(|p| !p.is_empty()),
                _ => None,
            }
        })
        .collect()
}

pub fn format_boot_current_summary(info: &win32::UefiBootCurrentInfo) -> String {
    match (&info.entry_name, &info.description, &info.file_path) {
        (Some(entry), Some(desc), Some(path)) if !desc.is_empty() => {
            format!("{entry} \"{desc}\" ({path})")
        }
        (Some(entry), Some(desc), _) if !desc.is_empty() => format!("{entry} \"{desc}\""),
        (Some(entry), _, _) => entry.clone(),
        _ => info.status.clone(),
    }
}

pub fn format_driver_order_summary(order: &DriverOrderStatus) -> String {
    if order.adaunlock_in_driver_order {
        format!(
            "present ({}; order=[{}])",
            order.adaunlock_slots_in_order.join(", "),
            order.driver_order_entries.join(", ")
        )
    } else if !order.driver_order_entries.is_empty() {
        format!(
            "{} (order=[{}])",
            order.status,
            order.driver_order_entries.join(", ")
        )
    } else {
        order.status.clone()
    }
}

/// Firmware files for RTX 20 that earlier versions copied under the same names.
const OLDER_FIRMWARE: [(&str, &str); 2] = [
    (r"TU102-ASSETS\booter_load_tu102.bin", "3ae2cccc2666e5de1fee0db68a41ba37086124425eaed4d90718e194d5d48276"),
    (r"TU102-ASSETS\v67-tu102-610.43.03.bin", "2a0aa1f86d0b6afff5214d641d87d46dc98ef06ed908ff05d0ddbad5ffb7e197"),
];

fn collect_internal_uninstall_paths(
    root: &Path,
    files_out: &mut Vec<PathBuf>,
    dirs_out: &mut Vec<PathBuf>,
) {
    let drivers_dir = root.join("EFI").join("Drivers");
    let main_dxe = drivers_dir.join("AdaUnlockDxe.efi");
    if main_dxe.is_file() {
        files_out.push(main_dxe);
    }
    for slot in 1..=9 {
        let upd = drivers_dir.join(format!("AdaUnlockDxe{slot}.efi"));
        if upd.is_file() {
            files_out.push(upd);
        }
        let legacy_upd = drivers_dir.join(format!("AdaUnlockDx{slot}.efi"));
        if legacy_upd.is_file() {
            files_out.push(legacy_upd);
        }
    }
    let boot_dxe = root.join("EFI").join("BOOT").join("AdaUnlockDxe.efi");
    if boot_dxe.is_file() {
        files_out.push(boot_dxe);
    }
    let setup_app = root.join(internal_boot::APP_DESTINATION);
    let set_up_here = setup_app.is_file();
    if set_up_here {
        files_out.push(setup_app);
    }
    // Only the setup without a USB stick puts these two there.
    let setup_files = ["EFI\\BOOT\\lang.cfg", internal_boot::KEY_FILE].map(|f| root.join(f));
    files_out.extend(setup_files.into_iter().filter(|f| set_up_here && f.is_file()));
    let auto_install = root.join(internal_boot::AUTO_INSTALL_FLAG);
    if auto_install.is_file() {
        files_out.push(auto_install);
    }
    // Parts of a copy that was interrupted.
    for folder in ["", "EFI\\BOOT", "EFI\\Drivers", "EFI\\GPU-UNLOCK", "AD102-ASSETS", "GA102-ASSETS", "TU102-ASSETS"] {
        let entries = fs::read_dir(root.join(folder)).into_iter().flatten().flatten().map(|e| e.path());
        files_out.extend(entries.filter(|p| p.is_file() && p.to_string_lossy().ends_with(STAGED)));
    }
    for asset_dir in ["AD102-ASSETS", "GA102-ASSETS", "TU102-ASSETS"] {
        let full = root.join(asset_dir);
        if full.is_dir() {
            for asset in FIRMWARE_ASSETS {
                let file = root.join(asset.relative_path);
                let own = dest_matches_entry(&file, asset.size_bytes, asset.sha256)
                    || OLDER_FIRMWARE.iter().any(|(path, sha256)| *path == asset.relative_path && sha256_file(&file).is_ok_and(|(sum, _)| sum == *sha256));
                if file.parent() == Some(full.as_path()) && own {
                    files_out.push(file);
                }
            }
            dirs_out.push(full);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_adaunlock_efi_load_option_and_filters_driver_order() {
        let make_opt = |rel_path: &str| -> Vec<u8> {
            let mut opt = Vec::new();
            opt.extend_from_slice(&1u32.to_le_bytes()); // LOAD_OPTION_ACTIVE
            let dp_bytes: Vec<u8> = [
                vec![0x04, 0x04, 0, 0], // dummy media dp header
                format!("{rel_path}\0")
                    .encode_utf16()
                    .flat_map(|u| u.to_le_bytes())
                    .collect(),
            ]
            .concat();
            opt.extend_from_slice(&(dp_bytes.len() as u16).to_le_bytes());
            opt.extend(
                "AdaUnlock\0"
                    .encode_utf16()
                    .flat_map(|u| u.to_le_bytes()),
            );
            opt.extend_from_slice(&dp_bytes);
            opt
        };

        assert!(is_own_efi_load_option(&make_opt("\\EFI\\Drivers\\AdaUnlockDxe.efi")));
        assert!(is_own_efi_load_option(&make_opt("\\EFI\\Drivers\\AdaUnlockDxe2.efi")));
        assert!(is_own_efi_load_option(&make_opt("\\EFI\\Drivers\\AdaUnlockDx3.efi")));
        assert!(!is_own_efi_load_option(&make_opt("\\EFI\\Other\\Driver.efi")));

        let order = [0x0001u16, 0x0005u16, 0x0002u16]
            .into_iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>();
        let filtered = filter_driver_order(&order, &[0x0005u16]);
        let decoded: Vec<u16> = filtered
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(decoded, vec![0x0001u16, 0x0002u16]);

        let seq = TX_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = env::temp_dir().join(format!("gu-test-collect-{}-{seq}", std::process::id()));
        let drv_dir = tmp.join("EFI").join("Drivers");
        fs::create_dir_all(&drv_dir).unwrap();
        fs::write(drv_dir.join("AdaUnlockDxe.efi"), b"main").unwrap();
        fs::write(drv_dir.join("AdaUnlockDxe2.efi"), b"new-upd").unwrap();
        fs::write(drv_dir.join("AdaUnlockDx3.efi"), b"legacy-upd").unwrap();
        let mut files = Vec::new();
        let mut dirs = Vec::new();
        let setup_app = tmp.join(internal_boot::APP_DESTINATION);
        fs::create_dir_all(setup_app.parent().unwrap()).unwrap();
        fs::write(&setup_app, b"menu").unwrap();
        collect_internal_uninstall_paths(&tmp, &mut files, &mut dirs);
        assert!(files.contains(&setup_app));
        assert!(files.contains(&drv_dir.join("AdaUnlockDxe.efi")));
        assert!(files.contains(&drv_dir.join("AdaUnlockDxe2.efi")));
        assert!(files.contains(&drv_dir.join("AdaUnlockDx3.efi")));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn a_prepared_internal_menu_is_not_an_installed_unlock() {
        let seq = TX_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = env::temp_dir().join(format!("gu-test-staged-{}-{seq}", std::process::id()));
        let staged = tmp.join("EFI").join("BOOT").join("AdaUnlockDxe.efi");
        fs::create_dir_all(staged.parent().unwrap()).unwrap();
        fs::write(&staged, b"new").unwrap();
        assert_eq!(find_active_dxe_slot_on_volume(&tmp).0, Some(staged));
        let setup_app = tmp.join(internal_boot::APP_DESTINATION);
        fs::create_dir_all(setup_app.parent().unwrap()).unwrap();
        fs::write(&setup_app, b"menu").unwrap();
        assert_eq!(find_active_dxe_slot_on_volume(&tmp).0, None);
        let active = tmp.join("EFI").join("Drivers").join("AdaUnlockDxe.efi");
        fs::create_dir_all(active.parent().unwrap()).unwrap();
        fs::write(&active, b"old").unwrap();
        assert_eq!(find_active_dxe_slot_on_volume(&tmp).0, Some(active));
        let _ = fs::remove_dir_all(&tmp);
    }

    /// A stick from 3.0.4 or older has no file list. It must still take an update.
    #[test]
    fn an_older_stick_takes_the_update_and_a_foreign_one_does_not() {
        let root = env::temp_dir().join(format!("gu-test-stick-{}", std::process::id()));
        let src = root.join("new.bin");
        fs::create_dir_all(&root).unwrap();
        fs::write(&src, [b"new", MY_KEY].concat()).unwrap();
        let (sha256, size_bytes) = sha256_file(&src).unwrap();
        let entry = |to: &str| ManifestEntry { source_path: src.clone(), destination: to.into(), size_bytes, sha256: sha256.clone() };
        let manifest = [entry("bin\\gpu-unlock.exe"), entry(MENU_FILE)];
        let stick = |name: &str, menu: &[u8]| {
            let stick = root.join(name);
            for folder in ["EFI\\BOOT", "bin", "tools"] { fs::create_dir_all(stick.join(folder)).unwrap(); }
            for (file, text) in [(MENU_FILE, menu), ("bin\\gpu-unlock.exe", b"3.0.4"), ("EFI\\BOOT\\lang.cfg", b"en\n"), ("README-USB.txt", b"old"),
                ("Setup.bat", b"echo GPU Unlock"), ("tools\\Update-USB.bat", b"rem my own file"), ("photo.jpg", b"mine")] {
                fs::write(stick.join(file), text).unwrap();
            }
            stick
        };
        let copy = |to: &Path| deploy_manifest_transactional(to, &manifest, false, "de", None, None).map_err(|e| e.message);

        // The released boot files count as mine.
        let released = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        for file in ["bin\\BOOTX64.EFI", "older\\v2.6.0\\BOOTX64.EFI", "older\\v2.4.1\\BOOTX64.EFI"] {
            let own = stick("own", &fs::read(released.join(file)).unwrap());
            assert!(owns_boot_folder(&own), "{file}");
            sync_owned_lang(&own, "zh").unwrap();
            assert_eq!(fs::read(own.join("EFI\\BOOT\\lang.cfg")).unwrap(), b"zh\n");
            copy(&own).unwrap();
            assert_eq!(fs::read(own.join(MENU_FILE)).unwrap(), fs::read(&src).unwrap());
            assert_eq!(fs::read(own.join("EFI\\BOOT\\lang.cfg")).unwrap(), b"de\n");
            assert!(!own.join("Setup.bat").exists() && own.join("tools\\Update-USB.bat").exists() && own.join("photo.jpg").exists());
            // From now on the file list protects what the user has changed.
            assert!(own.join(USB_RECEIPT).is_file() && !is_older_stick(&own));
            fs::write(own.join("bin\\gpu-unlock.exe"), b"edited").unwrap();
            assert!(copy(&own).unwrap_err().contains("USB_CONFLICT"));
            // A legacy update is supported. A damaged receipt must not grant overwrite permission.
            fs::write(own.join(MENU_FILE), [b"3.0.4", MY_KEY].concat()).unwrap();
            copy(&own).unwrap();
            fs::write(own.join(USB_RECEIPT), b"").unwrap();
            fs::write(own.join("bin\\gpu-unlock.exe"), b"mine").unwrap();
            assert!(copy(&own).unwrap_err().contains("Unreadable file list"));
            assert_eq!(fs::read(own.join("bin\\gpu-unlock.exe")).unwrap(), b"mine");
            fs::remove_file(own.join(USB_RECEIPT)).unwrap();
        }

        let foreign = stick("foreign", b"another boot program");
        assert!(!owns_boot_folder(&foreign) && copy(&foreign).unwrap_err().contains("USB_CONFLICT"));
        assert!(foreign.join("Setup.bat").exists());
        assert_eq!(fs::read(foreign.join(MENU_FILE)).unwrap(), b"another boot program");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_logs_of_every_version_go_but_no_other_file() {
        let root = env::temp_dir().join(format!("gu-test-logs-{}", std::process::id()));
        for (file, text) in [("GPU-UNLOCK\\RUN0003.TXT", "log"), ("GPU-UNLOCK\\DXE_PEND.CNT", "1"), ("AD102-UNLOCK\\RUN0001.TXT", "log"), ("AD102-UNLOCK\\mine.txt", "mine")] {
            fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
            fs::write(root.join(file), text).unwrap();
        }
        let mut log = UninstallLog::default();
        remove_leftovers(&root, true, &mut log);
        assert!(root.join("GPU-UNLOCK\\RUN0003.TXT").is_file(), "a dry run deletes nothing");
        let mut log = UninstallLog::default();
        remove_leftovers(&root, false, &mut log);
        assert!(!root.join("GPU-UNLOCK").exists() && !root.join("AD102-UNLOCK\\RUN0001.TXT").exists());
        assert!(root.join("AD102-UNLOCK\\mine.txt").is_file() && log.warnings.len() == 1);
        let _ = fs::remove_dir_all(&root);
    }

    /// With GU_OLD_STICKS set to a folder of rebuilt sticks this updates every one of them (they are changed).
    #[test]
    #[ignore]
    fn sticks_of_every_release_take_the_update() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let mut manifest = build_usb_manifest(&repo, None).unwrap();
        // The three big firmware files would need 200 MB for each stick.
        manifest.retain(|f| f.size_bytes < 20_000_000);
        let mut sticks: Vec<_> = fs::read_dir(env::var_os("GU_OLD_STICKS").unwrap()).unwrap().map(|e| e.unwrap().path()).collect();
        sticks.sort();
        assert!(!sticks.is_empty());
        for stick in sticks {
            assert!(is_older_stick(&stick), "{}", stick.display());
            deploy_manifest_transactional(&stick, &manifest, false, "de", None, None).map_err(|e| e.message).unwrap();
            for file in &manifest {
                assert_eq!(sha256_file(&stick.join(&file.destination)).unwrap().0, file.sha256, "{} {}", stick.display(), file.destination);
            }
            let left: Vec<_> = OLD_STICK_FILES.iter().filter(|f| stick.join(f).exists()).collect();
            assert!(left.is_empty(), "{} {left:?}", stick.display());
            assert_eq!(fs::read(stick.join("mine.txt")).unwrap(), b"mine");
            assert!(!is_older_stick(&stick));
        }
    }

    /// A pulled stick or a power loss leaves a part of a copy. The next try must not stop there.
    #[test]
    fn a_part_of_an_interrupted_copy_does_not_block_the_next_one() {
        let root = env::temp_dir().join(format!("gu-test-part-{}", std::process::id()));
        fs::create_dir_all(root.join("to\\EFI\\BOOT")).unwrap();
        let src = root.join("driver.efi");
        fs::write(&src, b"driver").unwrap();
        let (sha256, size_bytes) = sha256_file(&src).unwrap();
        let entry = ManifestEntry { source_path: src, destination: "EFI\\BOOT\\AdaUnlockDxe.efi".into(), size_bytes, sha256 };
        let to = root.join("to");
        for name in ["EFI\\BOOT\\AdaUnlockDxe.efi.gu-new", "EFI\\BOOT\\lang.cfg.gu-new"] { fs::write(to.join(name), b"dri").unwrap(); }
        let (mut files, mut dirs) = (Vec::new(), Vec::new());
        collect_internal_uninstall_paths(&to, &mut files, &mut dirs);
        assert_eq!(files.len(), 2, "the removal takes them too");
        assert!(OLDER_FIRMWARE.iter().all(|(path, _)| FIRMWARE_ASSETS.iter().any(|a| a.relative_path == *path)));
        deploy_manifest_transactional(&to, &[entry], false, "de", None, None).unwrap();
        assert_eq!(fs::read(to.join("EFI\\BOOT\\AdaUnlockDxe.efi")).unwrap(), b"driver");
        assert!(!to.join("EFI\\BOOT\\AdaUnlockDxe.efi.gu-new").exists() && !to.join("EFI\\BOOT\\lang.cfg.gu-new").exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// Issue #147: a wrong byte on the drive was only noticed at the next start.
    #[test]
    fn a_copy_is_compared_with_what_is_on_the_drive() {
        let root = env::temp_dir().join(format!("gu-test-drive-{}-{}", std::process::id(), TX_COUNTER.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir_all(&root).unwrap();
        let file = root.join("copy.bin");
        let content = |size: usize| (0..size).map(|i| (i * 31 + (i >> 9)) as u8).collect::<Vec<u8>>();
        // Also sizes that do not end with a sector or with a part.
        for size in [0, 1, 4095, 4096, (1 << 20) - 1, 1 << 20, (1 << 20) + 1, 3_000_001] {
            fs::write(&file, content(size)).unwrap();
            assert_eq!(sha256_on_drive(&file).unwrap(), sha256_file(&file).unwrap().0, "{size}");
        }
        let mut access = fs::metadata(&file).unwrap().permissions();
        access.set_readonly(true);
        fs::set_permissions(&file, access.clone()).unwrap();
        assert_eq!(sha256_on_drive(&file).unwrap(), sha256_file(&file).unwrap().0);
        #[allow(clippy::permissions_set_readonly_false)]
        access.set_readonly(false);
        fs::set_permissions(&file, access).unwrap();

        // One bad copy is made again. After two bad ones the drive is not used.
        let good = content(5000);
        let expected = format!("{:x}", Sha256::digest(&good));
        for (bad, ok) in [(0, true), (1, true), (2, false), (9, false)] {
            let mut copies = 0;
            let result = copy_and_read_back(&file, &expected, Path::new("gsp.bin"), || {
                let mut now = good.clone();
                now[1234] ^= (copies < bad) as u8;
                copies += 1;
                fs::write(&file, now).map_err(|e| e.to_string())
            });
            assert_eq!((result.is_ok(), copies), (ok, if bad == 0 { 1 } else { 2 }));
            assert!(ok || result.unwrap_err().starts_with("The copy of gsp.bin on the drive is damaged"));
        }

        // On the own stick a damaged file is replaced. The same content without our list is somebody else's file.
        let (src, usb) = (root.join("gsp.bin"), root.join("usb"));
        fs::write(&src, &good).unwrap();
        fs::create_dir_all(&usb).unwrap();
        let name = r"GA102-ASSETS\gsp.bin";
        let manifest = [ManifestEntry { source_path: src, destination: name.into(), size_bytes: 5000, sha256: expected }];
        let deploy = || deploy_manifest_transactional(&usb, &manifest, false, "de", None, None).map_err(|e| e.message);
        deploy().unwrap();
        let mut damaged = good.clone();
        damaged[7] ^= 1;
        fs::write(usb.join(name), &damaged).unwrap();
        deploy().unwrap();
        assert_eq!(fs::read(usb.join(name)).unwrap(), good);
        fs::write(usb.join(name), b"another size").unwrap();
        assert!(deploy().unwrap_err().contains("USB_CONFLICT"));
        fs::write(usb.join(name), &damaged).unwrap();
        fs::remove_file(usb.join(USB_RECEIPT)).unwrap();
        assert!(deploy().unwrap_err().contains("USB_CONFLICT"));
        assert_eq!(fs::read(usb.join(name)).unwrap(), damaged);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn transactional_deploy_rolls_back_cleanly_on_failure() {
        let seq = TX_COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = env::temp_dir().join(format!("gu-test-tx-{}-{seq}", std::process::id()));
        let src_dir = root.join("src");
        let usb_dir = root.join("usb");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&usb_dir).unwrap();

        let src_a = src_dir.join("a.bin");
        let src_b = src_dir.join("b.bin");
        fs::write(&src_a, b"new-content-a").unwrap();
        fs::write(&src_b, b"new-content-b").unwrap();
        let (sha_a, size_a) = sha256_file(&src_a).unwrap();
        let (sha_b, size_b) = sha256_file(&src_b).unwrap();

        // Pre-existing file at destination a.bin + EFI\BOOT\hide_s3.cfg
        fs::write(usb_dir.join("a.bin"), b"original-a").unwrap();
        fs::create_dir_all(usb_dir.join("EFI").join("BOOT")).unwrap();
        fs::write(usb_dir.join("EFI").join("BOOT").join("hide_s3.cfg"), b"HIDE_S3=1\r\n").unwrap();

        let manifest = vec![
            ManifestEntry {
                source_path: src_a,
                destination: "a.bin".into(),
                size_bytes: size_a,
                sha256: sha_a,
            },
            ManifestEntry {
                source_path: src_b,
                destination: "sub\\b.bin".into(),
                size_bytes: size_b,
                sha256: sha_b,
            },
        ];

        let boot = usb_dir.join(r"EFI\BOOT\BOOTX64.EFI");
        fs::write(&boot, "other program").unwrap();
        let other = ManifestEntry { destination: r"EFI\BOOT\BOOTX64.EFI".into(), ..manifest[0].clone() };
        assert!(deploy_manifest_transactional(&usb_dir,&[other],false,"de",None,None).unwrap_err().message.contains("USB_CONFLICT"));
        assert_eq!(fs::read_to_string(&boot).unwrap(), "other program");
        let known = Receipt::from([
            ("a.bin".to_string(),sha256_file(&usb_dir.join("a.bin")).unwrap().0),
            (r"EFI\BOOT\hide_s3.cfg".to_string(),sha256_file(&usb_dir.join(r"EFI\BOOT\hide_s3.cfg")).unwrap().0),
        ]);
        fs::write(usb_dir.join(USB_RECEIPT), serde_json::to_vec(&known).unwrap()).unwrap();
        let err = deploy_manifest_transactional(&usb_dir, &manifest, false, "de", None, Some(1))
            .unwrap_err();
        assert!(err.rollback.ok, "expected clean rollback: {:?}", err.rollback.errors);
        assert!(err.rollback.preserved_backup_dir.is_none());
        assert_eq!(fs::read(usb_dir.join("a.bin")).unwrap(), b"original-a");
        assert!(!usb_dir.join("sub").join("b.bin").exists());
        assert!(!usb_dir.join("a.bin.gu-new").exists());

        // Succeed on normal commit. The files that the program has replaced go, files of the user stay.
        fs::create_dir_all(usb_dir.join("tools")).unwrap();
        for name in ["Setup.bat", "tools\\Update-USB.bat", "tools\\mine.bat"] {
            fs::write(usb_dir.join(name), b"old").unwrap();
        }
        deploy_manifest_transactional(&usb_dir, &manifest, true, "de", None, None).unwrap();
        assert!(usb_dir.join("Setup.bat").exists() && usb_dir.join("tools\\Update-USB.bat").exists());
        assert!(usb_dir.join("tools\\mine.bat").exists());
        assert_eq!(fs::read(usb_dir.join("a.bin")).unwrap(), b"new-content-a");
        assert_eq!(
            fs::read(usb_dir.join("sub").join("b.bin")).unwrap(),
            b"new-content-b"
        );
        assert_eq!(
            fs::read_to_string(usb_dir.join("EFI").join("BOOT").join("lang.cfg")).unwrap(),
            "de\n"
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tx_rollback_failure_preserves_backups_and_reports_incomplete() {
        let seq = TX_COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = env::temp_dir().join(format!("gu-test-rb-fail-{}-{seq}", std::process::id()));
        let usb_dir = root.join("usb_unplugged");
        let src_dir = root.join("src");
        fs::create_dir_all(&usb_dir).unwrap();
        fs::create_dir_all(&src_dir).unwrap();

        let orig = usb_dir.join("orig.bin");
        fs::write(&orig, b"precious-original").unwrap();
        let replacement = src_dir.join("new.bin");
        fs::write(&replacement, b"replacement-data").unwrap();
        let (rep_sha, _) = sha256_file(&replacement).unwrap();

        let preserved_dir: PathBuf;
        {
            let mut tx = TxJournal::new_with_root("usb-unplug", Some(usb_dir.clone())).unwrap();
            tx.stage_verified_copy(&replacement, &rep_sha, &orig).unwrap();
            // Simulate unplugging/losing the USB volume mid-transaction before rollback.
            let _ = fs::remove_dir_all(&usb_dir);

            let outcome = tx.rollback();
            assert!(!outcome.ok, "rollback must report failure when USB target vanishes");
            assert!(!outcome.errors.is_empty());
            preserved_dir = outcome
                .preserved_backup_dir
                .clone()
                .expect("backup directory must be preserved when rollback fails");
            assert!(preserved_dir.join("0000_orig.bin").is_file());
        }
        // Even after TxJournal::drop runs, preserved backup must STILL survive on disk.
        assert!(preserved_dir.join("0000_orig.bin").is_file());
        assert_eq!(
            fs::read(preserved_dir.join("0000_orig.bin")).unwrap(),
            b"precious-original"
        );

        // Also simulate non-writable destination during rollback on an existing root.
        let ro_root = root.join("usb_readonly");
        fs::create_dir_all(&ro_root).unwrap();
        let ro_orig = ro_root.join("lock.bin");
        fs::write(&ro_orig, b"before-lock").unwrap();
        let preserved_ro: PathBuf;
        {
            let mut tx = TxJournal::new_with_root("usb-ro", Some(ro_root.clone())).unwrap();
            assert!(tx.remove_file_backed(&ro_orig).unwrap());
            // Block restoring ro_orig by making a directory with the exact destination name.
            fs::create_dir(&ro_orig).unwrap();
            let outcome = tx.rollback();
            assert!(!outcome.ok, "rollback must fail when destination restore is blocked");
            assert!(!outcome.errors.is_empty());
            preserved_ro = outcome.preserved_backup_dir.clone().unwrap();
            assert!(preserved_ro.join("0000_lock.bin").is_file());
        }
        assert!(preserved_ro.join("0000_lock.bin").is_file());

        let _ = fs::remove_dir_all(&preserved_dir);
        let _ = fs::remove_dir_all(&preserved_ro);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn uninstall_resets_every_windows_setting_that_has_a_switch() {
        let mut log = UninstallLog::default();
        uninstall_windows_settings(true, &mut log);
        let done = [log.windows_cleaned, log.warnings].concat();
        for name in ["wake-task", "idle-guard", "gsp", "sleep-button", "hibernate"] {
            assert!(done.iter().any(|line| line.starts_with(name)), "{name}: {done:?}");
        }
    }

    #[test]
    fn uninstall_volume_filter_excludes_usb_sticks_with_gpu_unlock_label() {
        let seq = TX_COUNTER.fetch_add(1, Ordering::Relaxed);
        let base = env::temp_dir().join(format!("gu-test-vol-{}-{seq}", std::process::id()));
        let clean_dir = base.join("clean");
        let setup_dir = base.join("usb_setup");
        fs::create_dir_all(&clean_dir).unwrap();
        fs::create_dir_all(&setup_dir).unwrap();
        fs::write(setup_dir.join(PROGRAM), b"x").unwrap();

        let usb_stick = win32::VolumeRoot {
            root_path: "F:\\".into(),
            volume_label: "GPU_UNLOCK".into(),
            filesystem: "FAT32".into(),
            is_hidden: false,
            drive_type: win32::DRIVE_REMOVABLE_TYPE,
            bus_type: Some(win32::BUS_TYPE_USB),
        };
        assert!(!should_include_uninstall_volume(&usb_stick, &clean_dir));

        let usb_uasp_fixed = win32::VolumeRoot {
            root_path: "G:\\".into(),
            volume_label: "GPU_UNLOCK".into(),
            filesystem: "FAT32".into(),
            is_hidden: false,
            drive_type: win32::DRIVE_FIXED_TYPE,
            bus_type: Some(win32::BUS_TYPE_USB),
        };
        assert!(!should_include_uninstall_volume(&usb_uasp_fixed, &clean_dir));

        let usb_hidden = win32::VolumeRoot {
            root_path: r"\\?\Volume{1111}\".into(),
            volume_label: "".into(),
            filesystem: "FAT32".into(),
            is_hidden: true,
            drive_type: win32::DRIVE_REMOVABLE_TYPE,
            bus_type: Some(win32::BUS_TYPE_USB),
        };
        assert!(!should_include_uninstall_volume(&usb_hidden, &clean_dir));

        let unknown_bus = win32::VolumeRoot {
            root_path: "H:\\".into(),
            volume_label: "GPU_UNLOCK".into(),
            filesystem: "FAT32".into(),
            is_hidden: false,
            drive_type: win32::DRIVE_FIXED_TYPE,
            bus_type: None,
        };
        assert!(!should_include_uninstall_volume(&unknown_bus, &clean_dir));

        let nvme_with_setup_bat = win32::VolumeRoot {
            root_path: "I:\\".into(),
            volume_label: "GPU_UNLOCK".into(),
            filesystem: "FAT32".into(),
            is_hidden: false,
            drive_type: win32::DRIVE_FIXED_TYPE,
            bus_type: Some(17),
        };
        assert!(!should_include_uninstall_volume(&nvme_with_setup_bat, &setup_dir));

        let internal_gpu_unlock = win32::VolumeRoot {
            root_path: r"\\?\Volume{2222}\".into(),
            volume_label: "GPU_UNLOCK".into(),
            filesystem: "FAT32".into(),
            is_hidden: true,
            drive_type: win32::DRIVE_FIXED_TYPE,
            bus_type: Some(17),
        };
        assert!(should_include_uninstall_volume(&internal_gpu_unlock, &clean_dir));

        let internal_visible_unlock_esp = win32::VolumeRoot {
            root_path: "Z:\\".into(),
            volume_label: "UNLOCK_ESP".into(),
            filesystem: "FAT32".into(),
            is_hidden: false,
            drive_type: win32::DRIVE_FIXED_TYPE,
            bus_type: Some(11),
        };
        assert!(should_include_uninstall_volume(&internal_visible_unlock_esp, &clean_dir));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn usb_selection_survives_manifest_check_but_rejects_reused_disk_number() {
        let first = r"disk-6|1048576|32000000000|\\?\volume{aaaaaaaa-1111-2222-3333-444444444444}\";
        let swapped = r"disk-6|1048576|32000000000|\\?\volume{bbbbbbbb-1111-2222-3333-444444444444}\";
        assert!(check_usb_selection(first, Some(first)).is_ok());
        assert!(check_usb_selection(swapped, Some(first)).is_err());
        assert!(check_usb_selection(swapped, Some("")).is_err());
        assert!(check_usb_selection("disk-6|1|2|", None).is_err());
        assert!(!valid_volume_id(r"\\?\volume{aaaaaaaa-1111-2222-3333-44444444444'}\"));
        assert!(!valid_volume_id(r"\\?\volume{aaaaaaaa01111-2222-3333-444444444444}\"));
    }

    #[test]
    fn usb_format_preflight_checks_self_run_repo_and_capacity_before_format() {
        let base_target = win32::UsbTargetInfo {
            letter: "E:".into(),
            root: "E:\\".into(),
            label: "MY_USB".into(),
            filesystem: "NTFS".into(),
            read_only: false,
            total_bytes: 2 * 1024 * 1024 * 1024,
            partition_bytes: 2 * 1024 * 1024 * 1024,
            free_bytes: 1024 * 1024 * 1024,
            bus_type: win32::BUS_TYPE_USB,
            disk_number: Some(2),
            identity: "disk-2|0|2147483648".into(),
        };
        let need = 190 * 1024 * 1024u64;
        let safe_exe = Path::new(r"C:\Tools\bin\gpu-unlock.exe");
        let safe_repo = Path::new(r"C:\Tools");
        let safe_cwd = Path::new(r"C:\Tools");

        // Running exe from target drive must fail BEFORE formatting
        let err_self = validate_usb_install_preflight(
            &base_target,
            need,
            need,
            true,
            true,
            false,
            Some(Path::new(r"E:\bin\gpu-unlock.exe")),
            safe_repo,
            Some(safe_cwd),
            true,
        )
        .unwrap_err();
        assert!(err_self.contains("cannot overwrite or format itself"));

        // Source repo on target drive must fail BEFORE formatting (including dry-run!)
        let err_repo = validate_usb_install_preflight(
            &base_target,
            need,
            need,
            true,
            true,
            true,
            Some(safe_exe),
            Path::new(r"E:\release"),
            Some(safe_cwd),
            true,
        )
        .unwrap_err();
        assert!(err_repo.contains("source repository"));

        // CWD inside target drive must fail BEFORE formatting
        let err_cwd = validate_usb_install_preflight(
            &base_target,
            need,
            need,
            true,
            true,
            false,
            Some(safe_exe),
            safe_repo,
            Some(Path::new(r"E:\EFI")),
            true,
        )
        .unwrap_err();
        assert!(err_cwd.contains("current working directory"));

        // Small RAW partition (using partition_bytes fallback when total_bytes == 0) must fail BEFORE format
        let small_raw = win32::UsbTargetInfo {
            filesystem: "RAW/Unformatted".into(),
            total_bytes: 0,
            partition_bytes: 128 * 1024 * 1024,
            free_bytes: 0,
            ..base_target.clone()
        };
        let err_cap = validate_usb_install_preflight(
            &small_raw,
            need,
            need,
            true,
            true,
            false,
            Some(safe_exe),
            safe_repo,
            Some(safe_cwd),
            true,
        )
        .unwrap_err();
        assert!(err_cap.contains("Insufficient capacity"));

        // Non-format FAT32 full stick (total_bytes > 0, free_bytes == 0) must fail
        let full_fat32 = win32::UsbTargetInfo {
            filesystem: "FAT32".into(),
            total_bytes: 2 * 1024 * 1024 * 1024,
            free_bytes: 0,
            ..base_target.clone()
        };
        let err_free = validate_usb_install_preflight(
            &full_fat32,
            need,
            need,
            false,
            false,
            false,
            Some(safe_exe),
            safe_repo,
            Some(safe_cwd),
            false,
        )
        .unwrap_err();
        assert!(err_free.contains("Insufficient free space"));

        // Non-format self-update from temp exe (a program that was copied from the stick) with repo on target drive succeeds
        assert!(validate_usb_install_preflight(
            &win32::UsbTargetInfo {
                filesystem: "FAT32".into(),
                ..base_target.clone()
            },
            need,
            0,
            false,
            false,
            false,
            Some(Path::new(r"C:\Temp\gpu-unlock.exe")),
            Path::new(r"E:\"),
            Some(safe_cwd),
            false,
        )
        .is_ok());

        // Valid format preflight succeeds
        assert!(validate_usb_install_preflight(
            &base_target,
            need,
            need,
            true,
            true,
            false,
            Some(safe_exe),
            safe_repo,
            Some(safe_cwd),
            true,
        )
        .is_ok());
    }

    #[test]
    fn manifest_and_dry_run_verify_real_repo_assets() {
        if let Ok(repo) = discover_repo_root(None) {
            let manifest = build_usb_manifest(&repo, None).expect("repo manifest");
            assert_eq!(
                manifest.last().unwrap().destination,
                "EFI\\BOOT\\BOOTX64.EFI"
            );
            let assets = manifest
                .iter()
                .filter(|m| m.destination.contains("-ASSETS\\"))
                .count();
            assert_eq!(assets, 16);
        }
    }

    #[test]
    fn evaluates_driver_order_ignored_diagnostic_matrix() {
        let sample_boot = win32::UefiBootCurrentInfo {
            status: "ok".into(),
            boot_current_id: Some(0),
            entry_name: Some("Boot0000".into()),
            description: Some("Windows Boot Manager".into()),
            file_path: Some(r"\EFI\Microsoft\Boot\bootmgfw.efi".into()),
            error: None,
        };
        let in_order = DriverOrderStatus {
            status: "present_in_order".into(),
            adaunlock_in_driver_order: true,
            adaunlock_slots_in_order: vec!["Driver0001".into()],
            driver_order_entries: vec!["Driver0001".into(), "Driver0002".into()],
            error: None,
        };
        let stale_log = logs::RunLogCandidate {
            path: "C:\\Boot-Logs\\RUN0001.TXT".into(),
            name: "RUN0001.TXT".into(),
            folder: "C:\\Boot-Logs".into(),
            volume_label: "GPU_UNLOCK".into(),
            filesystem: "FAT32".into(),
            is_hidden: true,
            mtime_unix: 100.0,
            from_current_boot: false,
            attempt_flag_present: false,
            s3_tier1: false,
            s3_tier2: true,
            unlock_ok: true,
            stock_mode: false,
            safeguard_skipped: false,
            disable_flag_present: false,
            dxe_pending_count: 0,
            dxe_bypassed: false,
            dxe_auto_disabled: false,
            dxe_run: false,
            shadow_facs: Some(0x1234),
            real_facs: Some(0x5678),
            plm_hex: Some("0xffffffff".into()),
            plm_summary: Some("OPEN".into()),
            ..logs::RunLogCandidate::default()
        };

        // Case 1: AdaUnlock in DriverOrder, no current-boot log proof and no DXE BootPhase -> warning
        let diag_ignored = evaluate_firmware_boot_diagnostic(
            sample_boot.clone(),
            in_order.clone(),
            false,
            std::slice::from_ref(&stale_log),
        );
        assert!(diag_ignored.driver_order_possibly_ignored);
        let hint = diag_ignored.diagnostic_hint.expect("expected hint");
        assert!(hint.contains("Boot0000"));
        assert!(hint.contains("Windows Boot Manager"));
        assert!(hint.contains("Driver0001"));
        assert!(hint.contains("DriverOrder"));

        // Case 2: Current-boot DXE BootPhase recorded -> NOT ignored
        let diag_phase = evaluate_firmware_boot_diagnostic(
            sample_boot.clone(),
            in_order.clone(),
            true,
            std::slice::from_ref(&stale_log),
        );
        assert!(!diag_phase.driver_order_possibly_ignored);
        assert!(diag_phase.diagnostic_hint.is_none());

        // Case 3: Current-boot RUN*.TXT unlock_ok log recorded -> NOT ignored
        let current_log = logs::RunLogCandidate {
            from_current_boot: true,
            ..stale_log.clone()
        };
        let diag_log = evaluate_firmware_boot_diagnostic(
            sample_boot.clone(),
            in_order,
            false,
            &[current_log],
        );
        assert!(!diag_log.driver_order_possibly_ignored);
        assert!(diag_log.diagnostic_hint.is_none());

        // Case 4: AdaUnlock not in DriverOrder -> NOT flagged
        let not_in_order = DriverOrderStatus {
            status: "not_in_order".into(),
            adaunlock_in_driver_order: false,
            adaunlock_slots_in_order: Vec::new(),
            driver_order_entries: vec!["Driver0002".into()],
            error: None,
        };
        let diag_none = evaluate_firmware_boot_diagnostic(sample_boot.clone(), not_in_order, false, &[]);
        assert!(!diag_none.driver_order_possibly_ignored);
        assert!(diag_none.diagnostic_hint.is_none());

        // Case 5: Secure Boot ON with AdaUnlock_SecureBoot.cer missing from UEFI db -> exact hint
        let in_order_sb = DriverOrderStatus {
            status: "present_in_order".into(),
            adaunlock_in_driver_order: true,
            adaunlock_slots_in_order: vec!["Driver0001".into()],
            driver_order_entries: vec!["Driver0001".into()],
            error: None,
        };
        let diag_sb = evaluate_firmware_boot_diagnostic_with_sb(
            sample_boot.clone(),
            in_order_sb.clone(),
            false,
            std::slice::from_ref(&stale_log),
            Some(false),
            true,
        );
        assert!(diag_sb.driver_order_possibly_ignored);
        assert_eq!(diag_sb.secure_boot_cert_in_db, Some(false));
        let sb_hint = diag_sb.diagnostic_hint.expect("expected SB hint");
        assert!(sb_hint.contains("AdaUnlock_SecureBoot.cer"));
        assert!(sb_hint.contains("UEFI db"));

        // Case 6: firmware shortcut at this start -> Fast Boot hint, but only if the driver did not run
        let with_fast_boot = |phase: bool| {
            evaluate_firmware_boot_diagnostic_with_sb(
                sample_boot.clone(),
                in_order_sb.clone(),
                phase,
                std::slice::from_ref(&stale_log),
                Some(true),
                true,
            )
        };
        assert!(with_fast_boot(false).diagnostic_hint.unwrap().contains("turn Fast Boot off"));
        assert!(with_fast_boot(true).diagnostic_hint.is_none());
    }

    #[test]
    fn a_missing_key_only_blocks_if_nothing_speaks_against_it() {
        assert!(secure_boot_blocks(Some(false), false, false));
        // The older unlock ran at this start, although its key is not in the BIOS.
        assert!(!secure_boot_blocks(Some(false), true, false));
        assert!(!secure_boot_blocks(Some(false), false, true));
        assert!(!secure_boot_blocks(Some(true), false, false));
        // Secure Boot off, or no administrator rights to read the keys.
        assert!(!secure_boot_blocks(None, false, false));
    }

    #[test]
    fn evaluates_stickless_upgrade_preflight_states() {
        let base = env::temp_dir().join(format!(
            "gu_stickless_up_{}",
            TX_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let repo = base.join("repo");
        let vol = base.join("vol");
        fs::create_dir_all(repo.join("bin")).unwrap();
        fs::create_dir_all(repo.join("assets").join("TU102-ASSETS")).unwrap();
        fs::create_dir_all(vol.join("EFI").join("Drivers")).unwrap();
        fs::create_dir_all(vol.join("TU102-ASSETS")).unwrap();

        fs::write(repo.join("bin").join("AdaUnlockDxe.efi"), b"v230-dxe").unwrap();
        fs::write(
            repo.join("assets").join("TU102-ASSETS").join("gsp.bin"),
            b"new-asset",
        )
        .unwrap();

        let not_in_order = DriverOrderStatus {
            status: "not_in_order".into(),
            adaunlock_in_driver_order: false,
            adaunlock_slots_in_order: Vec::new(),
            driver_order_entries: Vec::new(),
            error: None,
        };
        let in_order = DriverOrderStatus {
            status: "present_in_order".into(),
            adaunlock_in_driver_order: true,
            adaunlock_slots_in_order: vec!["Driver0000".into()],
            driver_order_entries: vec!["Driver0000".into()],
            error: None,
        };

        fs::write(repo.join("assets").join("TU102-ASSETS").join("README.txt"), b"note").unwrap();

        // 1. No binaries and not in DriverOrder -> not_installed
        let s_none = evaluate_stickless_upgrade_roots(&[], Some(&repo), &not_in_order, &[]);
        assert_eq!(s_none.status, "not_installed");
        assert!(s_none.recommendation.is_none());

        // 2. Identical binary & assets -> up_to_date, although the note is not on the volume
        fs::write(
            vol.join("EFI").join("Drivers").join("AdaUnlockDxe.efi"),
            b"v230-dxe",
        )
        .unwrap();
        fs::write(vol.join("TU102-ASSETS").join("gsp.bin"), b"new-asset").unwrap();
        let s_same =
            evaluate_stickless_upgrade_roots(std::slice::from_ref(&vol), Some(&repo), &in_order, &[]);
        assert_eq!(s_same.status, "up_to_date");

        // 3. Different DXE binary, identical assets, modern slot -> in_place_ok
        fs::write(
            vol.join("EFI").join("Drivers").join("AdaUnlockDxe.efi"),
            b"v221-dxe",
        )
        .unwrap();
        let s_inplace =
            evaluate_stickless_upgrade_roots(std::slice::from_ref(&vol), Some(&repo), &in_order, &[]);
        assert_eq!(s_inplace.status, "in_place_ok");
        assert!(s_inplace.recommendation.is_some());

        // 4. Asset mismatch (e.g. TU102-ASSETS differs) -> reinstall_via_remove_recommended
        fs::write(vol.join("TU102-ASSETS").join("gsp.bin"), b"old-asset").unwrap();
        let s_asset =
            evaluate_stickless_upgrade_roots(std::slice::from_ref(&vol), Some(&repo), &in_order, &[]);
        assert_eq!(s_asset.status, "reinstall_via_remove_recommended");
        assert!(s_asset
            .asset_mismatches
            .contains(&"TU102-ASSETS/gsp.bin".to_string()));

        // 5. Legacy AdaUnlockDx1.efi slot -> reinstall_via_remove_recommended
        fs::write(vol.join("TU102-ASSETS").join("gsp.bin"), b"new-asset").unwrap();
        fs::write(
            vol.join("EFI").join("Drivers").join("AdaUnlockDx1.efi"),
            b"legacy-slot",
        )
        .unwrap();
        let s_legacy =
            evaluate_stickless_upgrade_roots(std::slice::from_ref(&vol), Some(&repo), &in_order, &[]);
        assert_eq!(s_legacy.status, "reinstall_via_remove_recommended");
        assert!(s_legacy.legacy_slot_names_present);
        fs::remove_file(vol.join("EFI").join("Drivers").join("AdaUnlockDx1.efi")).unwrap();

        // 6. Installed on disk but not in DriverOrder (self-disabled) -> not reported as current
        fs::write(vol.join("EFI").join("Drivers").join("AdaUnlockDxe.efi"), b"v230-dxe").unwrap();
        let s_disabled = evaluate_stickless_upgrade_roots(
            std::slice::from_ref(&vol),
            Some(&repo),
            &not_in_order,
            &[],
        );
        assert_eq!(s_disabled.status, "installed_not_in_driver_order");
        assert!(s_disabled.recommendation.is_some());

        // 7. DriverOrder unknown (no privilege) -> hash comparison still decides
        let unknown_order = DriverOrderStatus {
            status: "privilege_required".into(),
            adaunlock_in_driver_order: false,
            adaunlock_slots_in_order: Vec::new(),
            driver_order_entries: Vec::new(),
            error: Some("privilege".into()),
        };
        let s_unknown = evaluate_stickless_upgrade_roots(
            std::slice::from_ref(&vol),
            Some(&repo),
            &unknown_order,
            &[],
        );
        assert_eq!(s_unknown.status, "up_to_date");

        // 8. The file DriverOrder points to wins over a stale higher-numbered slot
        fs::write(vol.join("EFI").join("Drivers").join("AdaUnlockDxe2.efi"), b"v230-dxe").unwrap();
        fs::write(vol.join("EFI").join("Drivers").join("AdaUnlockDxe5.efi"), b"stale-old").unwrap();
        let by_order = evaluate_stickless_upgrade_roots(
            std::slice::from_ref(&vol),
            Some(&repo),
            &in_order,
            &[r"\EFI\Drivers\AdaUnlockDxe2.efi".to_string()],
        );
        assert_eq!(by_order.status, "up_to_date");
        assert!(by_order.active_binary.unwrap().ends_with("AdaUnlockDxe2.efi"));
        let by_slot = evaluate_stickless_upgrade_roots(
            std::slice::from_ref(&vol),
            Some(&repo),
            &in_order,
            &[],
        );
        assert_eq!(by_slot.status, "in_place_ok", "fallback picks the highest slot (stale file)");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn unchanged_file_skips_staging_and_requires_zero_bytes() {
        let base = env::temp_dir().join(format!(
            "gu_skip_unchanged_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let src_dir = base.join("src");
        let dst_dir = base.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();

        let src_file = src_dir.join("gsp_ga10x.bin");
        let payload = vec![0xA5u8; 4096];
        fs::write(&src_file, &payload).unwrap();
        let (sha, size) = sha256_file(&src_file).unwrap();

        let entry = ManifestEntry {
            destination: "AD102-ASSETS\\gsp_ga10x.bin".to_string(),
            source_path: src_file.clone(),
            sha256: sha.clone(),
            size_bytes: size,
        };
        let dst_file = dst_dir.join("AD102-ASSETS").join("gsp_ga10x.bin");
        fs::create_dir_all(dst_file.parent().unwrap()).unwrap();
        fs::write(&dst_file, &payload).unwrap();

        // Identical destination needs 0 staging bytes and stays untouched.
        assert_eq!(compute_net_required_bytes(&dst_dir, std::slice::from_ref(&entry)), 0);
        deploy_manifest_transactional(&dst_dir, std::slice::from_ref(&entry), false, "en", None, None).unwrap();
        assert_eq!(fs::read(&dst_file).unwrap(), payload);

        // Changed content of a file that is on our list (same size, different SHA-256) is damaged and must be replaced (#147).
        let mut stale = payload.clone();
        stale[0] = 0x5A;
        fs::write(&dst_file, &stale).unwrap();
        assert_eq!(compute_net_required_bytes(&dst_dir, std::slice::from_ref(&entry)), size);
        deploy_manifest_transactional(&dst_dir, std::slice::from_ref(&entry), false, "en", None, None).unwrap();
        assert_eq!(fs::read(&dst_file).unwrap(), payload);

        let _ = fs::remove_dir_all(&base);
    }
}
