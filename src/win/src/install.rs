use crate::logs::{self, normalize_lang_code};
use crate::model::{load_user_config, FIRMWARE_ASSETS, USB_TOOL_FILES, VERSION_TAG};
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

pub struct TxJournal {
    backup_dir: PathBuf,
    backed_up_files: Vec<(PathBuf, PathBuf)>,
    created_files: Vec<PathBuf>,
    created_dirs: Vec<PathBuf>,
    staged_temps: Vec<PathBuf>,
    committed: bool,
    rolled_back: bool,
}

impl TxJournal {
    pub fn new(prefix: &str) -> Result<Self, String> {
        let seq = TX_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = env::temp_dir().join(format!("gu-tx-{prefix}-{}-{seq}", std::process::id()));
        fs::create_dir_all(&dir)
            .map_err(|e| format!("Failed to create transaction backup directory: {e}"))?;
        Ok(Self {
            backup_dir: dir,
            backed_up_files: Vec::new(),
            created_files: Vec::new(),
            created_dirs: Vec::new(),
            staged_temps: Vec::new(),
            committed: false,
            rolled_back: false,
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
        let staged = PathBuf::from(format!("{}.gu-new", dest.to_string_lossy()));
        self.staged_temps.push(staged.clone());
        fs::copy(src, &staged).map_err(|e| {
            format!(
                "Failed to stage {} -> {}: {e}",
                src.display(),
                staged.display()
            )
        })?;

        let (actual_hash, _) = sha256_file(&staged)?;
        if actual_hash != expected_sha256 {
            return Err(format!(
                "USB copy failed SHA-256 verification for {} (expected {}, got {actual_hash}).",
                dest.display(),
                expected_sha256
            ));
        }

        let existed = self.backup_existing(dest)?;
        if existed {
            fs::remove_file(dest).map_err(|e| {
                format!(
                    "Failed to replace existing file {}: {e}",
                    dest.display()
                )
            })?;
        } else {
            self.created_files.push(dest.to_path_buf());
        }
        fs::rename(&staged, dest).map_err(|e| {
            format!(
                "Failed to finalize {} -> {}: {e}",
                staged.display(),
                dest.display()
            )
        })?;
        self.staged_temps.pop();
        Ok(())
    }

    pub fn write_text_file(&mut self, dest: &Path, contents: &str) -> Result<(), String> {
        if let Some(parent) = dest.parent() {
            self.ensure_dir(parent)?;
        }
        let staged = PathBuf::from(format!("{}.gu-new", dest.to_string_lossy()));
        self.staged_temps.push(staged.clone());
        fs::write(&staged, contents.as_bytes()).map_err(|e| {
            format!("Failed to write staged file {}: {e}", staged.display())
        })?;

        let existed = self.backup_existing(dest)?;
        if existed {
            fs::remove_file(dest).map_err(|e| {
                format!("Failed to replace existing file {}: {e}", dest.display())
            })?;
        } else {
            self.created_files.push(dest.to_path_buf());
        }
        fs::rename(&staged, dest).map_err(|e| {
            format!(
                "Failed to finalize {} -> {}: {e}",
                staged.display(),
                dest.display()
            )
        })?;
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

    pub fn rollback(&mut self) -> bool {
        if self.committed || self.rolled_back {
            return self.rolled_back;
        }
        for tmp in self.staged_temps.drain(..) {
            let _ = fs::remove_file(tmp);
        }
        for created in self.created_files.drain(..).rev() {
            let _ = fs::remove_file(created);
        }
        for (orig, bak) in self.backed_up_files.drain(..).rev() {
            if let Some(parent) = orig.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::copy(&bak, &orig);
        }
        for dir in self.created_dirs.drain(..).rev() {
            let _ = fs::remove_dir(dir);
        }
        self.rolled_back = true;
        true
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
        let _ = fs::remove_dir_all(&self.backup_dir);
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

pub fn sha256_file(path: &Path) -> Result<(String, u64), String> {
    let mut file = fs::File::open(path)
        .map_err(|e| format!("Failed to open {} for SHA-256: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut total = 0u64;
    loop {
        let n = file
            .read(&mut buf)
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

pub fn build_usb_manifest(repo_root: &Path) -> Result<Vec<ManifestEntry>, String> {
    let mut pairs: Vec<(String, String)> = vec![
        ("EFI\\Drivers\\AdaUnlockDxe.efi".into(), "bin\\AdaUnlockDxe.efi".into()),
        ("EFI\\BOOT\\AdaUnlockDxe.efi".into(), "bin\\AdaUnlockDxe.efi".into()),
        ("bin\\gpu-unlock.exe".into(), "bin\\gpu-unlock.exe".into()),
        ("Setup.bat".into(), "Setup.bat".into()),
        ("Launch-Dashboard.bat".into(), "Launch-Dashboard.bat".into()),
        ("Check-GPU-Unlock.bat".into(), "Check-GPU-Unlock.bat".into()),
        ("AdaUnlock_SecureBoot.cer".into(), "AdaUnlock_SecureBoot.cer".into()),
        ("src\\version.h".into(), "src\\version.h".into()),
        ("src\\gpu_device_ids.h".into(), "src\\gpu_device_ids.h".into()),
        ("src\\profile.c".into(), "src\\profile.c".into()),
    ];

    for tool_name in USB_TOOL_FILES {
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
    for (dest_rel, src_rel) in pairs {
        let src_path = repo_root.join(&src_rel);
        let meta = fs::metadata(&src_path)
            .map_err(|e| format!("Invalid source file {}: {e}", src_path.display()))?;
        if !meta.is_file() || meta.len() == 0 {
            return Err(format!("Invalid source file: {}", src_path.display()));
        }
        let (sha, size) = sha256_file(&src_path)?;
        if let Some(&(exp_hash, exp_size)) = expected_assets.get(&dest_rel) {
            if size != exp_size || sha != exp_hash {
                return Err(format!(
                    "Firmware asset failed integrity verification: {} (size={size}/{exp_size}, sha={sha})",
                    src_path.display()
                ));
            }
        }
        if src_rel.to_ascii_lowercase().ends_with(".efi") {
            let raw = fs::read(&src_path)
                .map_err(|e| format!("Failed to read EFI {}: {e}", src_path.display()))?;
            if !bytes_contain_ascii(&raw, VERSION_TAG) {
                return Err(format!(
                    "EFI version does not match {VERSION_TAG} in {}. Build the matching EFI files first.",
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

pub fn install_usb(
    drive_opt: Option<&str>,
    repo_opt: Option<&Path>,
    hide_s3: bool,
    format_fat32: bool,
    assume_yes: bool,
    dry_run: bool,
) -> Result<UsbInstallReport, String> {
    let repo_root = discover_repo_root(repo_opt)?;
    let manifest = build_usb_manifest(&repo_root)?;

    let target = match drive_opt {
        Some(d) => win32::query_usb_target(d)?,
        None => {
            let all = win32::enumerate_usb_targets();
            if all.len() == 1 {
                all.into_iter().next().unwrap()
            } else if all.is_empty() {
                return Err(
                    "No writable USB storage drive found. Plug in a FAT32 USB flash drive or specify --drive <X:>."
                        .to_string(),
                );
            } else {
                let list = all
                    .iter()
                    .map(|t| format!("{} ({}, {})", t.letter, t.filesystem, t.label))
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(format!(
                    "Multiple USB drives detected ({list}). Specify --drive <X:>."
                ));
            }
        }
    };

    if format_fat32 && !assume_yes && !dry_run {
        return Err("Formatting a USB volume non-interactively requires --yes.".to_string());
    }

    if !target.filesystem.eq_ignore_ascii_case("FAT32") && !format_fat32 {
        return Err(format!(
            "UEFI deployment requires a FAT32 target (drive {} is {}). Pass --format --yes to quick-format FAT32.",
            target.letter, target.filesystem
        ));
    }

    let assets_count = manifest
        .iter()
        .filter(|m| m.destination.contains("-ASSETS\\"))
        .count();
    let total_bytes: u64 = manifest.iter().map(|m| m.size_bytes).sum();
    let lang = resolve_boot_lang_preset().to_string();

    if format_fat32 && !dry_run {
        let before = win32::query_usb_target(&target.letter)?;
        if before.identity != target.identity {
            return Err("The selected USB drive changed before formatting.".to_string());
        }
        let letter_only = target.letter.trim_end_matches(':');
        let ps = format!(
            "$ErrorActionPreference='Stop'; \
             $part=Get-Partition -DriveLetter '{letter_only}' -ErrorAction Stop; \
             $disk=Get-Disk -Number $part.DiskNumber -ErrorAction Stop; \
             if($disk.BusType -ne 'USB' -or $disk.IsBoot -or $disk.IsSystem){{ throw 'Unsafe USB format target'; }}; \
             Format-Volume -Partition $part -FileSystem FAT32 -NewFileSystemLabel 'GPU_UNLOCK' -Confirm:$false -ErrorAction Stop | Out-Null"
        );
        win32::run_powershell_encoded(&ps)?;
    }

    let live_target = if format_fat32 && !dry_run {
        let recheck = win32::query_usb_target(&target.letter)?;
        if !recheck.filesystem.eq_ignore_ascii_case("FAT32") {
            return Err(format!(
                "USB format finished, but filesystem is '{}' instead of FAT32.",
                recheck.filesystem
            ));
        }
        recheck
    } else {
        target.clone()
    };

    let target_root = PathBuf::from(&live_target.root);
    if !dry_run {
        if let Ok(cur_exe) = env::current_exe() {
            let cur_low = cur_exe.to_string_lossy().to_ascii_lowercase();
            let root_low = live_target.root.to_ascii_lowercase();
            if cur_low.starts_with(&root_low) {
                return Err(format!(
                    "Running gpu-unlock.exe from target drive {} cannot overwrite itself in-place on FAT32; run from a temp copy or extracted release folder.",
                    live_target.letter
                ));
            }
        }
    }
    let net_needed = if format_fat32 {
        total_bytes
    } else {
        compute_net_required_bytes(&target_root, &manifest)
    };
    if live_target.free_bytes > 0 && live_target.free_bytes < net_needed + 65536 {
        return Err(format!(
            "Insufficient free space on {} (need ~{} MB, free {} MB).",
            live_target.letter,
            net_needed / (1024 * 1024),
            live_target.free_bytes / (1024 * 1024)
        ));
    }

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
        return Ok(UsbInstallReport {
            ok: true,
            dry_run: true,
            drive: live_target.root,
            identity: live_target.identity,
            filesystem: live_target.filesystem,
            formatted: format_fat32,
            hide_s3,
            lang: lang.clone(),
            total_files: manifest.len(),
            assets_count,
            total_bytes,
            free_bytes: live_target.free_bytes,
            rolled_back: false,
            message: format!(
                "Dry-run: verified {} files ({} firmware assets, {:.1} MB) for {}{fmt_note} (lang={lang}, hide_s3={hide_s3}).",
                manifest.len(),
                assets_count,
                total_bytes as f64 / (1024.0 * 1024.0),
                live_target.letter
            ),
            planned_files: planned,
        });
    }

    let deploy_res = deploy_manifest_transactional(
        &target_root,
        &manifest,
        hide_s3,
        &lang,
        Some((&live_target.letter, &live_target.identity)),
        None,
    );
    match deploy_res {
        Ok(()) => Ok(UsbInstallReport {
            ok: true,
            dry_run: false,
            drive: live_target.root.clone(),
            identity: live_target.identity,
            filesystem: live_target.filesystem,
            formatted: format_fat32,
            hide_s3,
            lang,
            total_files: manifest.len(),
            assets_count,
            total_bytes,
            free_bytes: live_target.free_bytes,
            rolled_back: false,
            message: format!(
                "Verified & deployed {} files ({} firmware assets) atomically to {}.",
                manifest.len(),
                assets_count,
                live_target.root
            ),
            planned_files: Vec::new(),
        }),
        Err((err_msg, rolled_back)) => Err(if rolled_back {
            format!("{err_msg} (rolled back partial USB changes safely).")
        } else {
            err_msg
        }),
    }
}

fn compute_net_required_bytes(target_root: &Path, manifest: &[ManifestEntry]) -> u64 {
    let mut delta = 0u64;
    for entry in manifest {
        let dest = target_root.join(&entry.destination);
        let existing_len = fs::metadata(dest).map(|m| m.len()).unwrap_or(0);
        if entry.size_bytes > existing_len {
            delta += entry.size_bytes - existing_len;
        }
    }
    delta
}

pub fn deploy_manifest_transactional(
    target_root: &Path,
    manifest: &[ManifestEntry],
    hide_s3: bool,
    lang: &str,
    identity_check: Option<(&str, &str)>,
    fail_after_count: Option<usize>,
) -> Result<(), (String, bool)> {
    let mut tx = TxJournal::new("usb").map_err(|e| (e, false))?;
    let res: Result<(), String> = (|| {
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
            tx.stage_verified_copy(&item.source_path, &item.sha256, &dest)?;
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
        tx.write_text_file(&readme, &build_usb_readme())?;
        Ok(())
    })();

    if let Err(err) = res {
        let rolled = tx.rollback();
        return Err((err, rolled));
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

fn build_usb_readme() -> String {
    format!(
        "\
# UNIVERSAL GPU UNLOCK {VERSION_TAG} - Bootable USB Drive
Hardware Rate-Limiter Override for Ada Lovelace, Ampere & Turing GPUs

## Boot Menu Modes:
- [U] Full GPU Unlock (Volatile RAM-only)
- [P] S3 Sleep Persistence Unlock (Tier 1 Boot-Script + Tier 2 ACPI FACS Trampoline)
- [I] Install DXE Driver to Internal ESP / GPU_UNLOCK & UEFI NVRAM (Stickless auto-boot)
- [R] Remove DXE Driver from Internal ESP & UEFI NVRAM
- [S] Stock Windows (Skip unlock, normal boot)

Type INSTALL after [I] or REMOVE after [R], then press Enter. Esc returns to the menu.
"
    )
}

#[derive(serde::Deserialize)]
struct PsPartitionProbe {
    existing: Option<ExistingUnlockPartition>,
    candidates: Vec<PartitionCandidate>,
}

pub fn install_partition(
    target_drive: Option<&str>,
    hidden: bool,
    assume_yes: bool,
    dry_run: bool,
) -> Result<PartitionInstallReport, String> {
    let probe_script = r#"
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
            is_system_drive = ($v.DriveLetter -eq 'C')
        }
    }
}
$sorted = @($candidates | Sort-Object @{ Expression = 'is_system_drive' }, @{ Expression = 'free_gb'; Descending = $true })
[pscustomobject]@{ existing = $existing; candidates = $sorted } | ConvertTo-Json -Depth 4 -Compress
"#;

    let raw_json = win32::run_powershell_encoded(probe_script)?;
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

    let hidden_flag = if hidden { "$true" } else { "$false" };
    let exec_script = format!(
        "$ErrorActionPreference = 'Stop'\n\
         $diskNum = {}\n\
         $partNum = {}\n\
         $shrinkBytes = 512MB\n\
         $disk = Get-Disk -Number $diskNum -ErrorAction Stop\n\
         $source = Get-Partition -DiskNumber $diskNum -PartitionNumber $partNum -ErrorAction Stop\n\
         $origDiskId = $disk.UniqueId\n\
         $origGuid = $source.Guid\n\
         $origSize = $source.Size\n\
         $targetSize = $origSize - $shrinkBytes\n\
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
             if ($shrunkDone -and -not $newPart) {{\n\
                 try {{ Resize-Partition -DiskNumber $diskNum -PartitionNumber $partNum -Size $origSize -ErrorAction Stop; $rolled = $true }} catch {{ }}\n\
             }}\n\
             throw \"$errMsg|ROLLED=$rolled\"\n\
         }}",
        selected.disk_number, selected.partition_number
    );

    match win32::run_powershell_encoded(&exec_script) {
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
        Err(err) => Err(format!("Partition creation failed: {err}")),
    }
}

pub fn uninstall(
    include_esp: bool,
    clean_windows: bool,
    dry_run: bool,
) -> Result<UninstallReport, String> {
    let mut warnings = Vec::new();
    let mut nvram_slots_removed = Vec::new();
    let mut files_removed = Vec::new();
    let mut dirs_removed = Vec::new();
    let mut windows_cleaned = Vec::new();
    let nvram_status: String;

    // Step A: Scan (and optionally remove) AdaUnlock Driver#### / DriverOrder in UEFI NVRAM
    let mut nvram_rollback_slots: Vec<(String, Vec<u8>, u32)> = Vec::new();
    let mut prev_order: Option<(Vec<u8>, u32)> = None;

    match win32::SystemEnvPrivilege::acquire() {
        Ok(priv_guard) => {
            let own_slots = scan_own_driver_slots(&priv_guard, &mut nvram_rollback_slots);
            if own_slots.is_empty() {
                nvram_status = "none_present".to_string();
            } else {
                for slot in &own_slots {
                    nvram_slots_removed.push(format!("Driver{slot:04X}"));
                }
                if dry_run {
                    nvram_status = format!("would_remove_{}", own_slots.len());
                } else {
                    if let Ok(Some((order_bytes, order_attrs))) =
                        win32::read_efi_variable(&priv_guard, EFI_GLOBAL_VARIABLE_GUID, "DriverOrder")
                    {
                        prev_order = Some((order_bytes.clone(), order_attrs));
                        let new_order = filter_driver_order(&order_bytes, &own_slots);
                        if new_order != order_bytes {
                            if let Err(e) = win32::write_efi_variable(
                                &priv_guard,
                                EFI_GLOBAL_VARIABLE_GUID,
                                "DriverOrder",
                                order_attrs,
                                &new_order,
                            ) {
                                return Err(format!("Failed updating UEFI DriverOrder: {e}"));
                            }
                        }
                    }

                    let mut deleted_so_far: Vec<(String, Vec<u8>, u32)> = Vec::new();
                    let mut nv_err: Option<String> = None;
                    for (name, data, attrs) in &nvram_rollback_slots {
                        if let Err(e) = win32::delete_efi_variable(
                            &priv_guard,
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
                        for (name, data, attrs) in deleted_so_far.into_iter().rev() {
                            let _ = win32::write_efi_variable(
                                &priv_guard,
                                EFI_GLOBAL_VARIABLE_GUID,
                                &name,
                                attrs,
                                &data,
                            );
                        }
                        if let Some((po, pa)) = prev_order {
                            let _ = win32::write_efi_variable(
                                &priv_guard,
                                EFI_GLOBAL_VARIABLE_GUID,
                                "DriverOrder",
                                pa,
                                &po,
                            );
                        }
                        return Err(format!("UEFI NVRAM uninstall failed (rolled back): {e}"));
                    }
                    nvram_status = format!("removed_{}", own_slots.len());
                }
            }
        }
        Err(e) => {
            if !dry_run {
                return Err(format!(
                    "Cannot access UEFI NVRAM during uninstall: {e}"
                ));
            }
            nvram_status = "privilege_required".to_string();
            warnings.push(e);
        }
    }

    // Step B: Collect internal FAT32 volume targets (never touches USB sticks or Windows OS boot files)
    let _esp_guard = if include_esp {
        if dry_run && !win32::is_elevated() {
            warnings.push("Skipping live Windows ESP mount in --dry-run (not Administrator).".into());
            None
        } else {
            match win32::mount_windows_esp() {
                Ok(g) => Some(g),
                Err(e) => {
                    if !dry_run {
                        return Err(e);
                    }
                    warnings.push(e);
                    None
                }
            }
        }
    } else {
        None
    };

    let mut internal_roots: Vec<(PathBuf, bool)> = Vec::new();
    let mut seen_roots = HashSet::new();
    for vol in win32::enumerate_log_roots() {
        let upper_lbl = vol.volume_label.to_ascii_uppercase();
        let is_dedicated_part = upper_lbl == "GPU_UNLOCK" || upper_lbl == "UNLOCK_ESP";
        if is_dedicated_part || vol.is_hidden {
            let norm = vol.root_path.to_ascii_lowercase();
            if seen_roots.insert(norm) {
                internal_roots.push((PathBuf::from(&vol.root_path), is_dedicated_part));
            }
        }
    }
    if let Some(ref esp) = _esp_guard {
        let root = esp.root_path();
        if seen_roots.insert(root.to_ascii_lowercase()) {
            internal_roots.push((PathBuf::from(root), false));
        }
    }

    let mut candidate_files = Vec::new();
    let mut candidate_asset_dirs = Vec::new();
    for (root, _is_dedicated) in &internal_roots {
        collect_internal_uninstall_paths(root, &mut candidate_files, &mut candidate_asset_dirs);
    }

    if dry_run {
        files_removed = candidate_files
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        dirs_removed = candidate_asset_dirs
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
    } else if !candidate_files.is_empty() || !candidate_asset_dirs.is_empty() {
        let mut tx = TxJournal::new("uninstall")?;
        for file in &candidate_files {
            if let Err(e) = tx.remove_file_backed(file) {
                let rolled = tx.rollback();
                return Err(format!(
                    "File removal failed during uninstall (rolled_back={rolled}): {e}"
                ));
            }
            files_removed.push(file.to_string_lossy().into_owned());
        }
        tx.commit();

        for dir in &candidate_asset_dirs {
            if dir.is_dir() && fs::remove_dir_all(dir).is_ok() {
                dirs_removed.push(dir.to_string_lossy().into_owned());
            }
        }
    }

    // Step C: Optional Windows tweaks/task cleanup
    if clean_windows {
        if let Ok(r) = tweak::tweak_wake_task("disable", None, None, None, None, dry_run) {
            if r.changed || dry_run {
                windows_cleaned.push(format!("wake-task: {}", r.message));
            }
        }
        match tweak::tweak_idle_guard("disable", dry_run) {
            Ok(r) => windows_cleaned.push(format!("idle-guard: {}", r.message)),
            Err(e) => warnings.push(format!("idle-guard cleanup: {e}")),
        }
        match tweak::tweak_gsp("disable", dry_run) {
            Ok(r) => windows_cleaned.push(format!("gsp: {}", r.message)),
            Err(e) => warnings.push(format!("gsp cleanup: {e}")),
        }
    }

    let verb = if dry_run { "Dry-run uninstall" } else { "Uninstall" };
    Ok(UninstallReport {
        ok: true,
        dry_run,
        nvram_status,
        nvram_slots_removed: nvram_slots_removed.clone(),
        files_removed: files_removed.clone(),
        dirs_removed: dirs_removed.clone(),
        windows_cleaned: windows_cleaned.clone(),
        rolled_back: false,
        warnings,
        message: format!(
            "{verb}: {} NVRAM slot(s), {} file(s), {} asset dir(s), {} Windows setting(s).",
            nvram_slots_removed.len(),
            files_removed.len(),
            dirs_removed.len(),
            windows_cleaned.len()
        ),
    })
}

fn scan_own_driver_slots(
    priv_guard: &win32::SystemEnvPrivilege,
    captured: &mut Vec<(String, Vec<u8>, u32)>,
) -> Vec<u16> {
    let mut own = Vec::new();
    for slot in 0..DRIVER_SCAN_SLOTS {
        let name = format!("Driver{slot:04X}");
        if let Ok(Some((data, attrs))) =
            win32::read_efi_variable(priv_guard, EFI_GLOBAL_VARIABLE_GUID, &name)
        {
            if is_own_efi_load_option(&data) {
                own.push(slot as u16);
                captured.push((name, data, attrs));
            }
        }
    }
    own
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

pub fn evaluate_firmware_boot_diagnostic(
    boot_current: win32::UefiBootCurrentInfo,
    driver_order: DriverOrderStatus,
    has_dxe_boot_phase: bool,
    run_logs: &[logs::RunLogCandidate],
) -> FirmwareBootDiagnostic {
    let has_current_boot_log_proof = run_logs
        .iter()
        .any(|log| log.from_current_boot && log.unlock_ok);
    let driver_order_possibly_ignored =
        driver_order.adaunlock_in_driver_order && !has_current_boot_log_proof && !has_dxe_boot_phase;

    let diagnostic_hint = if driver_order_possibly_ignored {
        let slots_txt = driver_order.adaunlock_slots_in_order.join(", ");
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
    } else {
        None
    };

    FirmwareBootDiagnostic {
        boot_current,
        driver_order,
        has_current_boot_log_proof,
        has_dxe_boot_phase,
        driver_order_possibly_ignored,
        diagnostic_hint,
    }
}

pub fn read_firmware_boot_diagnostic(
    has_dxe_boot_phase: bool,
    run_logs: &[logs::RunLogCandidate],
) -> FirmwareBootDiagnostic {
    let (boot_current, driver_order) = match win32::SystemEnvPrivilege::acquire() {
        Ok(priv_guard) => (
            win32::read_boot_current_with_priv(&priv_guard),
            read_driver_order_status_with_priv(&priv_guard),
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
        ),
    };
    evaluate_firmware_boot_diagnostic(boot_current, driver_order, has_dxe_boot_phase, run_logs)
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
    }
    let boot_dxe = root.join("EFI").join("BOOT").join("AdaUnlockDxe.efi");
    if boot_dxe.is_file() {
        files_out.push(boot_dxe);
    }
    for asset_dir in ["AD102-ASSETS", "GA102-ASSETS", "TU102-ASSETS"] {
        let full = root.join(asset_dir);
        if full.is_dir() {
            dirs_out.push(full);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_adaunlock_efi_load_option_and_filters_driver_order() {
        let mut opt = Vec::new();
        opt.extend_from_slice(&1u32.to_le_bytes()); // LOAD_OPTION_ACTIVE
        let dp_bytes: Vec<u8> = [
            vec![0x04, 0x04, 0, 0], // dummy media dp header
            "\\EFI\\Drivers\\AdaUnlockDxe2.efi\0"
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
        assert!(is_own_efi_load_option(&opt));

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

        let err = deploy_manifest_transactional(&usb_dir, &manifest, false, "de", None, Some(1))
            .unwrap_err();
        assert!(err.1, "expected rollback flag");
        assert_eq!(fs::read(usb_dir.join("a.bin")).unwrap(), b"original-a");
        assert!(!usb_dir.join("sub").join("b.bin").exists());
        assert!(!usb_dir.join("a.bin.gu-new").exists());

        // Succeed on normal commit
        deploy_manifest_transactional(&usb_dir, &manifest, true, "de", None, None).unwrap();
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
    fn manifest_and_dry_run_verify_real_repo_assets() {
        if let Ok(repo) = discover_repo_root(None) {
            let manifest = build_usb_manifest(&repo).expect("repo manifest");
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
            shadow_facs: Some(0x1234),
            real_facs: Some(0x5678),
            plm_hex: Some("0xffffffff".into()),
            plm_summary: Some("OPEN".into()),
            relock_detected: false,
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
            ..stale_log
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
        let diag_none = evaluate_firmware_boot_diagnostic(sample_boot, not_in_order, false, &[]);
        assert!(!diag_none.driver_order_possibly_ignored);
        assert!(diag_none.diagnostic_hint.is_none());
    }
}
