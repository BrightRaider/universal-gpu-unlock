//! Small helpers around Windows: start programs, open pages, restart, clipboard.
use gpu_unlock::win32::{is_elevated, known_folder, to_wide_null, trusted_windows_exe, CREATE_NO_WINDOW};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HANDLE, HWND, WAIT_OBJECT_0};
use windows_sys::Win32::Security::{
    DuplicateTokenEx, SecurityImpersonation, TokenPrimary, TOKEN_ADJUST_DEFAULT, TOKEN_ADJUST_SESSIONID,
    TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_QUERY,
};
use windows_sys::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Threading::{
    CreateProcessWithTokenW, GetExitCodeProcess, OpenProcess, OpenProcessToken, WaitForSingleObject, PROCESS_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, STARTUPINFOW,
};
use windows_sys::Win32::UI::Shell::{
    FOLDERID_Downloads, ShellExecuteExW, ShellExecuteW, SEE_MASK_NOASYNC,
    SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetShellWindow, GetWindowThreadProcessId, MessageBoxW, MB_ICONERROR, SW_SHOWNORMAL,
};

const CF_UNICODETEXT: u32 = 13;

/// Quotes an argument the way Windows programs take it apart again.
pub fn quote(arg: &str) -> String {
    let mut out = String::from("\"");
    let mut slashes = 0;
    for c in arg.chars() {
        if c == '\\' {
            slashes += 1;
            continue;
        }
        let repeat = if c == '"' { slashes * 2 + 1 } else { slashes };
        out.push_str(&"\\".repeat(repeat));
        slashes = 0;
        out.push(c);
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}

type Start = fn(&Path, &str, Option<&Path>) -> Option<OwnedHandle>;

/// Runs a program as the signed-in user, although this one may run as administrator.
/// Browsers and Python must not get administrator rights just because the setup has them,
/// so rather nothing starts at all. Then the result is None.
pub fn start_as_user(exe: &Path, args: &str, folder: Option<&Path>) -> Option<OwnedHandle> {
    let start: Start = if is_elevated() { start_with_shell_token } else { start_directly };
    start(exe, args, folder)
}

/// False if Windows does not let this program start others without administrator rights.
pub fn can_start_as_user() -> bool {
    !is_elevated() || trusted_windows_exe("cmd.exe").is_some_and(|cmd| start_with_shell_token(&cmd, "/c exit", None).is_some())
}

/// With the rights of this program.
fn start_directly(exe: &Path, args: &str, folder: Option<&Path>) -> Option<OwnedHandle> {
    let mut cmd = Command::new(exe);
    cmd.raw_arg(args).creation_flags(CREATE_NO_WINDOW);
    if let Some(folder) = folder {
        cmd.current_dir(folder);
    }
    cmd.spawn().ok().map(OwnedHandle::from)
}

/// The exit code, or None if it takes too long.
pub fn wait(process: &OwnedHandle, timeout_ms: u32) -> Option<u32> {
    let mut code = 1;
    unsafe {
        let handle = process.as_raw_handle();
        (WaitForSingleObject(handle, timeout_ms) == WAIT_OBJECT_0 && GetExitCodeProcess(handle, &mut code) != 0).then_some(code)
    }
}

fn start_with_shell_token(exe: &Path, args: &str, folder: Option<&Path>) -> Option<OwnedHandle> {
    unsafe fn owned(handle: HANDLE) -> Option<OwnedHandle> {
        (!handle.is_null()).then(|| OwnedHandle::from_raw_handle(handle))
    }
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetShellWindow(), &mut pid);
        let shell = owned(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid))?;
        let mut token = null_mut();
        OpenProcessToken(shell.as_raw_handle(), TOKEN_DUPLICATE, &mut token);
        let token = owned(token)?;
        let rights = TOKEN_QUERY | TOKEN_ASSIGN_PRIMARY | TOKEN_DUPLICATE | TOKEN_ADJUST_DEFAULT | TOKEN_ADJUST_SESSIONID;
        let mut primary = null_mut();
        DuplicateTokenEx(token.as_raw_handle(), rights, null(), SecurityImpersonation, TokenPrimary, &mut primary);
        let primary = owned(primary)?;
        let app = to_wide_null(&exe.to_string_lossy());
        let mut line = to_wide_null(&format!("{} {args}", quote(&exe.to_string_lossy())));
        let dir = folder.map(|f| to_wide_null(&f.to_string_lossy()));
        let dir = dir.as_ref().map_or(null(), |d| d.as_ptr());
        let mut start: STARTUPINFOW = std::mem::zeroed();
        start.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
        let mut info: PROCESS_INFORMATION = std::mem::zeroed();
        CreateProcessWithTokenW(primary.as_raw_handle(), 0, app.as_ptr(), line.as_mut_ptr(), CREATE_NO_WINDOW, null(), dir, &start, &mut info);
        owned(info.hThread);
        owned(info.hProcess)
    }
}

/// Opens a page in the browser of the user. False if it did not open.
pub fn open_page(url: &str) -> bool {
    open_with(url, is_elevated(), start_with_shell_token, |url| {
        let (verb, url) = (to_wide_null("open"), to_wide_null(url));
        // Up to 32 it is the number of an error.
        unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), url.as_ptr(), null(), null(), SW_SHOWNORMAL) as usize > 32 }
    })
}

/// `directly` gives the browser the rights of this program, so never as administrator.
fn open_with(url: &str, elevated: bool, as_user: Start, directly: impl FnOnce(&str) -> bool) -> bool {
    if !url.starts_with("https://") {
        return false;
    }
    if !elevated {
        return directly(url);
    }
    let rundll = trusted_windows_exe("rundll32.exe");
    rundll.is_some_and(|exe| as_user(&exe, &format!("url.dll,FileProtocolHandler {url}"), None).is_some())
}

/// Shows a file in the Explorer. False if it did not open.
pub fn show_file(path: &Path) -> bool {
    std::env::var_os("SystemRoot").is_some_and(|windows| {
        start_as_user(&PathBuf::from(windows).join("explorer.exe"), &format!("/select,{}", quote(&path.to_string_lossy())), None).is_some()
    })
}

/// Starts this program again with administrator rights. False if the user said no.
pub fn start_as_admin(window: HWND, args: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let (verb, file, args) = (to_wide_null("runas"), to_wide_null(&exe.to_string_lossy()), to_wide_null(args));
    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOASYNC;
        info.hwnd = window;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = args.as_ptr();
        info.nShow = SW_SHOWNORMAL;
        ShellExecuteExW(&mut info) != 0
    }
}

/// `how`: nothing for a normal restart, /o for the start menu of Windows, /fw for the BIOS.
pub fn restart(how: &str) -> bool {
    let Some(shutdown) = trusted_windows_exe("shutdown.exe") else { return false };
    let mut cmd = Command::new(shutdown);
    cmd.arg("/r").args(Some(how).filter(|h| !h.is_empty())).args(["/t", "3"]).creation_flags(CREATE_NO_WINDOW);
    cmd.output().is_ok_and(|out| out.status.success())
}

pub fn show_error(text: &str) {
    let (text, title) = (to_wide_null(text), to_wide_null("Universal GPU Unlock"));
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
}

pub fn copy_text(window: HWND, text: &str) -> bool {
    let wide = to_wide_null(text);
    // Another program may use the clipboard right now.
    let opened = (0..10).any(|_| {
        let open = unsafe { OpenClipboard(window) } != 0;
        if !open {
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        open
    });
    if !opened {
        return false;
    }
    unsafe {
        EmptyClipboard();
        let memory = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2);
        let target = GlobalLock(memory) as *mut u16;
        let mut done = false;
        if !target.is_null() {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), target, wide.len());
            GlobalUnlock(memory);
            done = !SetClipboardData(CF_UNICODETEXT, memory).is_null();
        }
        CloseClipboard();
        done
    }
}

pub fn downloads() -> Option<PathBuf> {
    known_folder(&FOLDERID_Downloads)
}

/// A folder on a fixed drive where this program may create files.
pub fn is_good_place(folder: &Path) -> bool {
    let root: PathBuf = folder.components().take(2).collect();
    let root = to_wide_null(&root.to_string_lossy());
    let fixed = unsafe { windows_sys::Win32::Storage::FileSystem::GetDriveTypeW(root.as_ptr()) } == gpu_unlock::win32::DRIVE_FIXED_TYPE;
    fixed && can_write(folder)
}

pub fn can_write(folder: &Path) -> bool {
    let probe = folder.join(format!("gu-{}.tmp", std::process::id()));
    std::fs::File::create_new(&probe).map(drop).is_ok() && std::fs::remove_file(&probe).is_ok()
}

/// Year, month and day on the clock of the user.
pub fn local_date(unix: f64) -> (u16, u16, u16) {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    let ticks = ((unix + 11_644_473_600.0).max(0.0) * 1e7) as u64;
    let time = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    unsafe {
        let (mut utc, mut local): (SYSTEMTIME, SYSTEMTIME) = (std::mem::zeroed(), std::mem::zeroed());
        FileTimeToSystemTime(&time, &mut utc);
        SystemTimeToTzSpecificLocalTime(null(), &utc, &mut local);
        (local.wYear, local.wMonth, local.wDay)
    }
}

pub fn today() -> (u16, u16, u16) {
    let mut t = unsafe { std::mem::zeroed() };
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    (t.wYear, t.wMonth, t.wDay)
}

/// The local time for a file name, for example 20261222-184041.
pub fn timestamp() -> String {
    let mut t = unsafe { std::mem::zeroed() };
    unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t) };
    format!("{:04}{:02}{:02}-{:02}{:02}{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_survive_spaces_quotes_and_slashes() {
        assert_eq!(quote(r"C:\A B\file.py"), r#""C:\A B\file.py""#);
        assert_eq!(quote(r#"a"b"#), r#""a\"b""#);
        assert_eq!(quote(r"C:\A B\"), r#""C:\A B\\""#);
        assert!(downloads().is_some_and(|d| d.is_absolute()));
        assert!(!is_good_place(Path::new(r"Q:\does\not\exist")));
        // Noon in Greenwich is the same day in every inhabited place but a few islands.
        assert_eq!(local_date(1_797_854_400.0), (2026, 12, 21));
    }

    fn has_standard_user_shell() -> bool {
        use std::ffi::c_void;
        use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION};
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(GetShellWindow(), &mut pid);
            if pid == 0 {
                return false;
            }
            let shell = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if shell.is_null() {
                return false;
            }
            let shell = OwnedHandle::from_raw_handle(shell);
            let mut token = null_mut();
            if OpenProcessToken(shell.as_raw_handle(), TOKEN_QUERY, &mut token) == 0 || token.is_null() {
                return false;
            }
            let token = OwnedHandle::from_raw_handle(token);
            let mut elev = TOKEN_ELEVATION { TokenIsElevated: 1 };
            let mut ret_len = 0u32;
            let ok = GetTokenInformation(
                token.as_raw_handle(),
                TokenElevation,
                &mut elev as *mut _ as *mut c_void,
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            );
            ok != 0 && elev.TokenIsElevated == 0
        }
    }

    /// If Windows gives no way to start it as the user, nothing starts, and never with administrator rights.
    #[test]
    fn a_browser_never_gets_administrator_rights() {
        let page = "https://github.com/BrightRaider";
        let never = |_: &str| -> bool { panic!("opened with administrator rights") };
        assert!(!open_with(page, true, |_, _, _| None, never));
        assert!(!open_with("file:///C:/x", true, |_, _, _| panic!("no page"), never) && !open_with("calc.exe", false, |_, _, _| None, never));
        assert!(open_with(page, false, |_, _, _| panic!("not needed"), |url| url == page) && !open_with(page, false, |_, _, _| None, |_| false));
        // More than Windows takes there. Before, exactly this one opened the browser as administrator.
        let too_long = format!("{page}?{}", "x".repeat(1_100));
        assert!(!open_with(&too_long, true, start_with_shell_token, never));
        if is_elevated() {
            let file = std::env::temp_dir().join(format!("gu-elevated-{}.txt", std::process::id()));
            let args = format!("/c echo x > {} & rem {}", quote(&file.to_string_lossy()), "x".repeat(1_100));
            assert!(start_as_user(&trusted_windows_exe("cmd.exe").unwrap(), &args, None).is_none());
            std::thread::sleep(std::time::Duration::from_millis(500));
            assert!(!file.exists());
        }
    }

    /// Above 1,023 characters it would not open at all.
    #[test]
    fn the_longest_address_opens_without_administrator_rights() {
        let rundll = trusted_windows_exe("rundll32.exe").unwrap();
        let length = quote(&rundll.to_string_lossy()).len() + " url.dll,FileProtocolHandler ".len() + crate::report::ADDRESS_LIMIT;
        assert!(length <= 1_010, "{length}");
        fn check_launch(exe:&Path,args:&str,_:Option<&Path>)->Option<OwnedHandle>{
            assert!(exe.ends_with("rundll32.exe"));
            assert!(args.starts_with("url.dll,FileProtocolHandler https://"));
            assert!(quote(&exe.to_string_lossy()).len()+1+args.len()<=1010);
            None
        }
        let url=format!("https://{}", "x".repeat(crate::report::ADDRESS_LIMIT-8));
        assert!(!open_with(&url,true,check_launch,|_|panic!("elevated fallback")));
        if is_elevated() && !has_standard_user_shell() {
            return;
        }
        let cmd = trusted_windows_exe("cmd.exe").unwrap();
        let args = "/c exit 7 & rem ";
        let args = format!("{args}{}", "x".repeat(1_010 - args.len() - 1 - quote(&cmd.to_string_lossy()).len()));
        // A normal desktop session starts directly. Only elevated launches use the shell.
        let process = start_as_user(&cmd, &args, None).expect("started");
        assert_eq!(wait(&process, 20_000), Some(7));
    }

    #[test]
    fn a_program_runs_without_administrator_rights() {
        // CI runners execute everything elevated with no standard-user shell session to borrow.
        if is_elevated() && !has_standard_user_shell() {
            eprintln!("skipped: no non-elevated shell session on this machine");
            return;
        }
        // whoami lists the group S-1-16-12288 (high) only for an elevated process.
        let folder = std::env::temp_dir();
        let out = folder.join(format!("gu-user-{}.txt", std::process::id()));
        // The full path, because Git has a whoami of its own.
        let whoami = trusted_windows_exe("whoami.exe").unwrap();
        let args = format!("/c {} /groups > {}", whoami.display(), quote(&out.to_string_lossy()));
        let cmd = trusted_windows_exe("cmd.exe").unwrap();
        let process = start_as_user(&cmd, &args, Some(&folder)).expect("started");
        assert_eq!(wait(&process, 20_000), Some(0));
        let groups = String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned();
        std::fs::remove_file(&out).unwrap();
        assert!(!groups.contains("S-1-16-12288"), "{groups}");
    }
}
