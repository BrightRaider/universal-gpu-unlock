//! Finds the newest release on GitHub, downloads it and checks it before anything is used.
use crate::app::Release;
use crate::plan::{is_newer, parse_version};
use crate::texts::T;
use crate::{sys, zip};
use gpu_unlock::model::VERSION_TAG;
use gpu_unlock::win32::{to_wide_null, ADAUNLOCK_SECURE_BOOT_CERT_DER};
use sha2::{Digest, Sha256};
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{GetLastError, CERT_E_UNTRUSTEDROOT, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::Security::WinTrust::*;

pub const EXE: &str = "Universal-GPU-Unlock.exe";
const API: &str = "https://api.github.com/repos/BrightRaider/universal-gpu-unlock/releases/latest";
const FILES: &str = "https://github.com/BrightRaider/universal-gpu-unlock/releases/download/";
/// A release has about 90 MB.
const MAX_SIZE: u64 = 500 << 20;

#[derive(Debug, Clone, PartialEq)]
pub enum LoadError {
    /// GitHub cannot be reached. The number is from Windows or from the server.
    NoConnection(u32),
    Other(String),
}

impl From<String> for LoadError {
    fn from(text: String) -> Self {
        LoadError::Other(text)
    }
}

/// The ZIP file of a release. Without a checksum from GitHub nothing is downloaded.
fn read_release(json: &[u8]) -> Result<Release, String> {
    let json: serde_json::Value = serde_json::from_slice(json).map_err(|_| "GitHub gave an unexpected answer.")?;
    let tag = json["tag_name"].as_str().unwrap_or_default();
    if parse_version(tag).is_none() {
        return Err(format!("Unexpected version: {tag}"));
    }
    let name = format!("Universal_GPU_Unlock_{tag}.zip");
    let files = json["assets"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut found = files.iter().filter(|f| f["name"].as_str() == Some(&name));
    let (Some(file), None) = (found.next(), found.next()) else {
        return Err(format!("The release {tag} has no ZIP file."));
    };
    let url = file["browser_download_url"].as_str().unwrap_or_default();
    if url != format!("{FILES}{tag}/{name}") {
        return Err(format!("Unexpected address: {url}"));
    }
    let sha256 = file["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).unwrap_or_default();
    if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("GitHub gives no checksum for {name}."));
    }
    let size = file["size"].as_u64().filter(|s| (1..=MAX_SIZE).contains(s)).ok_or("Unexpected file size.")?;
    Ok(Release { tag: tag.into(), url: url.into(), size, sha256: sha256.to_ascii_lowercase() })
}

/// The newest release, or None if this program is newer.
pub fn find_latest(timeout_ms: i32) -> Result<Option<Release>, LoadError> {
    let release = read_release(&get(API, 4 << 20, timeout_ms, &mut |_| ())?)?;
    Ok((!is_newer(&release.tag, VERSION_TAG)).then_some(release))
}

struct Http(*mut c_void);

impl Http {
    fn new(handle: *mut c_void) -> Result<Http, LoadError> {
        if handle.is_null() { Err(last_error()) } else { Ok(Http(handle)) }
    }
}

impl Drop for Http {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

fn last_error() -> LoadError {
    LoadError::NoConnection(unsafe { GetLastError() })
}

/// Downloads one HTTPS address. `progress` gets the number of bytes so far.
fn get(url: &str, limit: usize, timeout_ms: i32, progress: &mut dyn FnMut(usize)) -> Result<Vec<u8>, LoadError> {
    let rest = url.strip_prefix("https://").ok_or("Unexpected address.".to_string())?;
    let (host, path) = rest.split_once('/').ok_or("Unexpected address.".to_string())?;
    let (agent, host, path, verb) = (to_wide_null("UniversalGpuUnlock"), to_wide_null(host), to_wide_null(&format!("/{path}")), to_wide_null("GET"));
    let check = |ok: i32| if ok == 0 { Err(last_error()) } else { Ok(()) };
    unsafe {
        let session = Http::new(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
        check(WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms))?;
        let server = Http::new(WinHttpConnect(session.0, host.as_ptr(), 443, 0))?;
        let request = Http::new(WinHttpOpenRequest(server.0, verb.as_ptr(), path.as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE))?;
        check(WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0))?;
        check(WinHttpReceiveResponse(request.0, null_mut()))?;
        let (mut status, mut size) = (0u32, 4u32);
        check(WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), &mut status as *mut u32 as *mut c_void, &mut size, null_mut()))?;
        if status != 200 {
            return Err(LoadError::NoConnection(status));
        }
        let mut out = Vec::new();
        let mut part = vec![0u8; 256 * 1024];
        loop {
            let mut got = 0u32;
            check(WinHttpReadData(request.0, part.as_mut_ptr() as *mut c_void, part.len() as u32, &mut got))?;
            if got == 0 {
                return Ok(out);
            }
            out.extend_from_slice(&part[..got as usize]);
            if out.len() > limit {
                return Err("The download is larger than expected.".to_string().into());
            }
            progress(out.len());
        }
    }
}

/// Downloads a release into a new folder and returns that folder. `beside` is the preferred place.
pub fn load(release: &Release, beside: Option<&Path>, progress: &mut dyn FnMut(T, Option<f32>)) -> Result<PathBuf, LoadError> {
    if release.size == 0 || release.size > MAX_SIZE {
        return Err(LoadError::Other("Invalid release size.".into()));
    }
    let size = release.size as usize;
    let mut fetch = || {
        progress(T::DoLoad, Some(0.0));
        let mut shown = 0;
        get(&release.url, size, 30_000, &mut |got| {
            let percent = got.min(size) * 100 / size;
            if percent > shown {
                shown = percent;
                progress(T::DoLoad, Some(percent as f32 / 100.0));
            }
        })
    };
    let data = match fetch() {
        Err(LoadError::NoConnection(408|500|502|503|504|12002|12030)) => fetch()?,
        Ok(data) if data.len()<size => fetch()?,
        other => other?,
    };
    unpack_checked(release,beside,data,None,progress)
}

/// An offline package is an explicit pair of files beside the running application.
/// The sidecar detects corruption. It only has independent authority when obtained separately.
pub fn offline(folder:&Path,progress:&mut dyn FnMut(T,Option<f32>)) -> Result<Option<PathBuf>,LoadError> {
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;
    offline_for(folder,&exe,progress)
}

fn offline_for(folder:&Path,exe:&Path,progress:&mut dyn FnMut(T,Option<f32>))->Result<Option<PathBuf>,LoadError> {
    let name = format!("Universal_GPU_Unlock_{VERSION_TAG}.zip");
    let file = folder.join(&name);
    let digest = folder.join(format!("{name}.sha256"));
    if !file.is_file() || !digest.is_file() { return Ok(None); }
    progress(T::DoCheck,None);
    let size = fs::metadata(&file).map_err(|e|e.to_string())?.len();
    if !(1..=MAX_SIZE).contains(&size) || fs::metadata(&digest).map_err(|e|e.to_string())?.len()>1024 {
        return Err("Invalid local ZIP or checksum size.".to_string().into());
    }
    let raw = fs::read_to_string(&digest).map_err(|e|e.to_string())?;
    let hash = raw.split_whitespace().next().unwrap_or_default();
    if hash.len()!=64 || !hash.bytes().all(|b|b.is_ascii_hexdigit()) {
        return Err("Invalid SHA-256 file.".to_string().into());
    }
    let release = Release {tag:VERSION_TAG.into(),size,sha256:hash.to_ascii_lowercase(),url:String::new()};
    let data = fs::read(file).map_err(|e|e.to_string())?;
    unpack_checked(&release,Some(folder),data,Some(exe),progress).map(Some)
}

fn unpack_checked(release:&Release,beside:Option<&Path>,data:Vec<u8>,local_exe:Option<&Path>,progress:&mut dyn FnMut(T,Option<f32>)) -> Result<PathBuf,LoadError> {
    let size = release.size as usize;
    progress(T::DoCheck, None);
    if data.len() != size {
        return Err(format!("The download is incomplete ({} of {size} bytes).", data.len()).into());
    }
    let hash: String = Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
    if hash != release.sha256 {
        return Err("The checksum of the download is wrong.".to_string().into());
    }
    let place = beside.filter(|p| sys::is_good_place(p)).map(Path::to_path_buf).or_else(sys::downloads);
    let folder = free_folder(&place.ok_or("There is no folder for the download.".to_string())?, &release.tag);
    // Under a temporary name until everything is checked, so that nobody starts a broken folder.
    let temporary = folder.with_file_name(format!("{}.{}.new",folder.file_name().unwrap_or_default().to_string_lossy(),std::process::id()));
    fs::create_dir(&temporary).map_err(|e|format!("{}: {e}",temporary.display()))?;
    let result = zip::unpack_into(&data, &temporary)
        .and_then(|()| check_folder(&temporary, &release.tag))
        .and_then(|()| {
            if let Some(exe)=local_exe {
                if gpu_unlock::install::sha256_file(exe)? != gpu_unlock::install::sha256_file(&temporary.join(EXE))? {
                    return Err("Local ZIP does not match this program.".into());
                }
            }
            if release.tag==VERSION_TAG { gpu_unlock::install::build_usb_manifest(&temporary,None)?; }
            Ok(())
        })
        .and_then(|()| fs::rename(&temporary, &folder).map_err(|e| format!("{}: {e}", folder.display())));
    if let Err(text) = result {
        // Only the folder that this run created itself.
        let _ = fs::remove_dir_all(&temporary);
        return Err(text.into());
    }
    Ok(folder)
}

/// Never an existing folder.
fn free_folder(place: &Path, tag: &str) -> PathBuf {
    let name = format!("Universal_GPU_Unlock_{tag}");
    let numbered = (2..).map(|n| place.join(format!("{name}_{n}")));
    std::iter::once(place.join(&name)).chain(numbered).find(|f| !f.exists()).expect("endless")
}

/// The files of exactly this version.
fn has_files(folder: &Path, tag: &str) -> bool {
    let version = fs::read_to_string(folder.join(r"src\win\Cargo.toml")).unwrap_or_default();
    let needed = ["src\\profile.c", "bin\\BOOTX64.EFI", "bin\\AdaUnlockDxe.efi", "bin\\gpu-unlock.exe"];
    let own = version.lines().map(str::trim).skip_while(|line| *line != "[package]").skip(1)
        .take_while(|line| !line.starts_with('['))
        .find_map(|line| line.strip_prefix("version = ")).map(|v| v.trim().trim_matches('"'));
    own.is_some() && own == tag.strip_prefix('v') && needed.iter().all(|f| folder.join(f).is_file())
}

/// The version must fit, and the boot files must carry my signature.
pub fn check_folder(folder: &Path, tag: &str) -> Result<(), String> {
    if !has_files(folder, tag) || !folder.join(EXE).is_file() {
        return Err(format!("Files of {tag} are missing in the download."));
    }
    ["bin\\BOOTX64.EFI", "bin\\AdaUnlockDxe.efi"].iter().try_for_each(|f| check_signature(&folder.join(f)))
}

/// Verify only the files beside this executable. Do not fetch anything or run setup.
pub fn check_package(folder: &Path) -> Result<(), String> {
    check_folder(folder, VERSION_TAG)?;
    gpu_unlock::install::build_usb_manifest(folder, None).map(|_| ())
}

/// Looks for the files of this version: next to the program, then where a download puts them.
pub fn find_files(exe_folder: &Path) -> Option<PathBuf> {
    if has_files(exe_folder, VERSION_TAG) {
        return Some(exe_folder.to_path_buf());
    }
    let name = format!("Universal_GPU_Unlock_{VERSION_TAG}");
    let places = [Some(exe_folder.to_path_buf()), sys::downloads()];
    places.into_iter().flatten().find_map(|place| {
        let mut found: Vec<PathBuf> = fs::read_dir(place).ok()?.flatten().map(|e| e.path()).collect();
        found.retain(|p| {
            let file = p.file_name().unwrap_or_default().to_string_lossy();
            let rest = file.strip_prefix(&name);
            rest.is_some_and(|r| r.is_empty() || r.starts_with('_')) && has_files(p, VERSION_TAG)
        });
        found.sort();
        found.pop()
    })
}

/// Unchanged since I signed it, with exactly my certificate. Windows does not know that certificate,
/// so an unknown root is fine here.
fn check_signature(file: &Path) -> Result<(), String> {
    let wide = to_wide_null(&file.to_string_lossy());
    let result = unsafe {
        let mut info: WINTRUST_FILE_INFO = std::mem::zeroed();
        info.cbStruct = std::mem::size_of::<WINTRUST_FILE_INFO>() as u32;
        info.pcwszFilePath = wide.as_ptr();
        let mut data: WINTRUST_DATA = std::mem::zeroed();
        data.cbStruct = std::mem::size_of::<WINTRUST_DATA>() as u32;
        data.dwUIChoice = WTD_UI_NONE;
        data.fdwRevocationChecks = WTD_REVOKE_NONE;
        data.dwUnionChoice = WTD_CHOICE_FILE;
        data.Anonymous.pFile = &mut info;
        data.dwStateAction = WTD_STATEACTION_VERIFY;
        data.dwProvFlags = WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE;
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let status = WinVerifyTrust(INVALID_HANDLE_VALUE, &mut action, &mut data as *mut _ as *mut c_void);
        let fine = matches!(status, 0 | CERT_E_UNTRUSTEDROOT) && signer(&data) == Some(ADAUNLOCK_SECURE_BOOT_CERT_DER);
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(INVALID_HANDLE_VALUE, &mut action, &mut data as *mut _ as *mut c_void);
        fine
    };
    if result { Ok(()) } else { Err(format!("The signature of {} is not mine.", file.file_name().unwrap_or_default().to_string_lossy())) }
}

unsafe fn signer(data: &WINTRUST_DATA) -> Option<&'static [u8]> {
    let provider = WTHelperProvDataFromStateData(data.hWVTStateData);
    let signer = if provider.is_null() { null_mut() } else { WTHelperGetProvSignerFromChain(provider, 0, 0, 0) };
    let cert = if signer.is_null() { null_mut() } else { WTHelperGetProvCertFromChain(signer, 0) };
    if cert.is_null() || (*cert).pCert.is_null() {
        return None;
    }
    let context = &*(*cert).pCert;
    Some(std::slice::from_raw_parts(context.pbCertEncoded, context.cbCertEncoded as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn json(tag: &str, url: &str, digest: &str) -> Vec<u8> {
        format!(r#"{{"tag_name":"{tag}","assets":[{{"name":"notes.txt"}},{{"name":"Universal_GPU_Unlock_{tag}.zip","browser_download_url":"{url}","digest":"{digest}","size":1000}}]}}"#).into_bytes()
    }

    #[test]
    fn only_my_release_with_a_checksum_is_accepted() {
        let url = format!("{FILES}v3.1.0/Universal_GPU_Unlock_v3.1.0.zip");
        let digest = format!("sha256:{}", "Ab".repeat(32));
        let good = read_release(&json("v3.1.0", &url, &digest)).unwrap();
        assert_eq!((good.tag.as_str(), good.size, good.sha256), ("v3.1.0", 1000, "ab".repeat(32)));
        for bad in [
            json("v3.1.0", "https://example.com/Universal_GPU_Unlock_v3.1.0.zip", &digest),
            json("v3.1.0", &url.replace("v3.1.0/", "v3.1.0/../"), &digest),
            json("v3.1.0", &url, "sha256:1234"),
            json("v3.1.0", &url, ""),
            json("v3.1.0-beta", &url, &digest),
            json("../x", &url, &digest),
            b"<html>".to_vec(),
        ] {
            assert!(read_release(&bad).is_err());
        }
    }

    #[test]
    fn only_boot_files_with_my_signature_are_accepted() {
        let bin = Path::new(env!("CARGO_MANIFEST_DIR")).join(r"..\..\bin");
        assert_eq!(check_signature(&bin.join("BOOTX64.EFI")), Ok(()));
        assert_eq!(check_signature(&bin.join("AdaUnlockDxe.efi")), Ok(()));
        // Changed by one byte, without a signature, and signed by somebody else.
        let mut changed = fs::read(bin.join("BOOTX64.EFI")).unwrap();
        changed[4096] ^= 1;
        let file = std::env::temp_dir().join(format!("gu-signature-{}.efi", std::process::id()));
        fs::write(&file, &changed).unwrap();
        assert!(check_signature(&file).is_err());
        fs::remove_file(&file).unwrap();
        assert!(check_signature(&bin.join("gpu-unlock.exe")).is_err());
        assert!(check_signature(&gpu_unlock::win32::trusted_windows_exe("ntdll.dll").unwrap()).is_err());
    }

    /// Optional local integration test of the two artifacts created by the release build.
    #[test]
    #[ignore]
    fn built_zip_works_offline() {
        let dir = PathBuf::from(std::env::var_os("GU_PACKAGE_TEST_DIR").expect("temporary staging directory"));
        let exe=dir.join(EXE);
        let mut steps=Vec::new();
        let package=offline_for(&dir,&exe,&mut |t,_|steps.push(t)).unwrap().unwrap();
        assert_eq!(package.parent(),Some(dir.as_path()));
        assert!(has_files(&package,VERSION_TAG));
        assert!(steps.contains(&T::DoCheck));
        assert!(package.join("tools/gpu_dashboard.py").is_file());
        assert_eq!(find_files(&dir),Some(package.clone()));
        assert!(gpu_unlock::install::build_usb_manifest(&package,None).is_ok());
    }

    #[test]
    fn offline_rejects_missing_or_wrong_digest_before_unpacking() {
        let dir = std::env::temp_dir().join(format!("gu-offline-{}",std::process::id()));
        fs::create_dir(&dir).unwrap();
        let name=format!("Universal_GPU_Unlock_{VERSION_TAG}.zip");
        fs::write(dir.join(&name),b"broken").unwrap();
        assert_eq!(offline(&dir,&mut |_,_|{}),Ok(None));
        for hash in ["bad".to_string(),"0".repeat(64)] {
            fs::write(dir.join(format!("{name}.sha256")),hash).unwrap();
            assert!(offline(&dir,&mut |_,_|{}).is_err());
        }
        assert_eq!(fs::read_dir(&dir).unwrap().count(),2);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn files_are_found_only_for_the_same_version() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(r"..\..");
        assert!(has_files(&root, VERSION_TAG) && !has_files(&root, "v0.0.1"));
        let place = std::env::temp_dir().join(format!("gu-files-{}", std::process::id()));
        fs::create_dir_all(place.join("Universal_GPU_Unlock_v9.9.9")).unwrap();
        assert_eq!(free_folder(&place, "v9.9.9"), place.join("Universal_GPU_Unlock_v9.9.9_2"));
        fs::remove_dir_all(&place).unwrap();
    }

    /// Asks GitHub, so it only runs on request.
    #[test]
    #[ignore]
    fn github_answers() {
        let json = get(API, 4 << 20, 10_000, &mut |_| ()).unwrap();
        println!("{:?}", read_release(&json));
    }
}
