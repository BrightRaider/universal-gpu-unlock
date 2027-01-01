use crate::model::{lookup_gpu_device, parse_pci_device_id};
use serde::Serialize;
use std::collections::HashSet;
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ENVVAR_NOT_FOUND, ERROR_FILE_NOT_FOUND,
    ERROR_NO_MORE_ITEMS, ERROR_NOT_ALL_ASSIGNED, HANDLE, INVALID_HANDLE_VALUE, LUID, S_FALSE,
    S_OK, SYSTEMTIME,
};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, GetTokenInformation, LookupPrivilegeValueW, TokenElevation,
    LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_ELEVATION,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::Storage::FileSystem::{
    BusTypeUsb, CreateFileW, FindFirstVolumeW, FindNextVolumeW, FindVolumeClose,
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    GetVolumeNameForVolumeMountPointW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::Com::StructuredStorage::{PropVariantClear, PROPVARIANT};
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED,
    COINIT_DISABLE_OLE1DDE,
};
use windows_sys::Win32::System::Diagnostics::Debug::{SetErrorMode, SEM_FAILCRITICALERRORS};
use windows_sys::Win32::System::EventLog::{
    EvtClose, EvtNext, EvtQuery, EvtQueryChannelPath, EvtQueryReverseDirection, EvtRender,
    EvtRenderEventXml, EVT_HANDLE,
};
use windows_sys::Win32::System::Ioctl::{
    PropertyStandardQuery, StorageDeviceProperty, IOCTL_STORAGE_QUERY_PROPERTY,
    STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_QUERY, VOLUME_DISK_EXTENTS,
};
use windows_sys::Win32::System::Power::{
    GetPwrCapabilities, GetSystemPowerStatus, SYSTEM_POWER_CAPABILITIES, SYSTEM_POWER_STATUS,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW,
    RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, REG_BINARY, REG_DWORD,
    REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows_sys::Win32::System::SystemInformation::{
    GetFirmwareType, GetSystemDirectoryW, GetTickCount64,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, OpenProcessToken, WaitForSingleObject,
};
use windows_sys::Win32::System::Time::SystemTimeToTzSpecificLocalTime;
use windows_sys::Win32::System::WindowsProgramming::{
    GetFirmwareEnvironmentVariableExW, SetFirmwareEnvironmentVariableExW,
};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::UI::Shell::PropertiesSystem::{
    PSGetPropertyKeyFromName, SHGetPropertyStoreFromParsingName, GPS_DEFAULT, PROPERTYKEY,
};
use windows_sys::Win32::UI::Shell::{
    FOLDERID_Desktop, SHGetKnownFolderPath, ShellExecuteExW, SEE_MASK_FLAG_NO_UI,
    SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
};

pub const DRIVE_REMOVABLE_TYPE: u32 = 2;
pub const DRIVE_FIXED_TYPE: u32 = 3;
pub const BUS_TYPE_USB: i32 = BusTypeUsb;
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const ERROR_CANCELLED_CODE: u32 = 1223;
const ERROR_INSUFFICIENT_BUFFER_CODE: u32 = 122;
const SPDRP_DEVICE_POWER_DATA: u32 = 0x0000_001E;
const CM_POWER_DATA_MIN_SIZE: usize = 56;
const PDCAP_D0_SUPPORTED: u32 = 0x0000_0001;
const PDCAP_D1_SUPPORTED: u32 = 0x0000_0002;
const PDCAP_D2_SUPPORTED: u32 = 0x0000_0004;
const PDCAP_D3_SUPPORTED: u32 = 0x0000_0008;
const PDCAP_WAKE_FROM_D0_SUPPORTED: u32 = 0x0000_0010;
const PDCAP_WAKE_FROM_D1_SUPPORTED: u32 = 0x0000_0020;
const PDCAP_WAKE_FROM_D2_SUPPORTED: u32 = 0x0000_0040;
const PDCAP_WAKE_FROM_D3_SUPPORTED: u32 = 0x0000_0080;
const VT_I4_CODE: u16 = 3;
const VT_UI4_CODE: u16 = 19;
const IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS_CODE: u32 = 0x0056_0000;
const FILE_READ_ONLY_VOLUME_FLAG: u32 = 0x0008_0000;

const ADA_UNLOCK_BOOT_PHASE_GUID: &str = "{454a4dea-df8b-4766-8a38-2e12ab24a2d0}";
pub const EFI_GLOBAL_VARIABLE_GUID: &str = "{8be4df61-93ca-11d2-aa0d-00e098032b8c}";
pub const EFI_IMAGE_SECURITY_DATABASE_GUID: &str = "{d719b2cb-3d3a-4596-a3bc-dad00e67656f}";
pub const ADAUNLOCK_SECURE_BOOT_CERT_DER: &[u8] =
    include_bytes!("../../../AdaUnlock_SecureBoot.cer");
pub const NVIDIA_DISPLAY_CLASS_KEY: &str =
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
pub const SYSTEM_BRIDGE_CLASS_GUID: &str = "{4d36e97d-e325-11ce-bfc1-08002be10318}";
pub const SLEEP_FLYOUT_KEY: &str =
    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\FlyoutMenuSettings";

struct OwnedHandle(HANDLE);
impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

struct OwnedRegKey(HKEY);
impl Drop for OwnedRegKey {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                RegCloseKey(self.0);
            }
        }
    }
}

struct OwnedVolumeFind(HANDLE);
impl Drop for OwnedVolumeFind {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            unsafe {
                FindVolumeClose(self.0);
            }
        }
    }
}

struct OwnedEvtHandle(EVT_HANDLE);
impl Drop for OwnedEvtHandle {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                EvtClose(self.0);
            }
        }
    }
}

struct ErrorModeGuard(u32);
impl Drop for ErrorModeGuard {
    fn drop(&mut self) {
        unsafe {
            SetErrorMode(self.0);
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FirmwareModeInfo {
    pub mode: String,
    pub is_uefi: bool,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AcpiFadtInfo {
    pub firmware_ctrl: u32,
    pub checksum: u8,
    pub flags: u32,
    pub s0ix_fadt: bool,
    pub length: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow_fadt_in_xsdt: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct S3Capabilities {
    pub s3_supported: Option<bool>,
    pub s4_supported: Option<bool>,
    pub s0ix_active: bool,
    pub fadt: Option<AcpiFadtInfo>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DxeBootPhaseReport {
    pub status: String,
    pub present: bool,
    pub version: Option<u32>,
    pub phase: Option<u32>,
    pub efi_status: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EfiLoadOption {
    pub attributes: u32,
    pub description: String,
    pub file_path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UefiBootCurrentInfo {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boot_current_id: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BitLockerStatus {
    pub volume: String,
    pub code: Option<u32>,
    pub state: String,
    pub active: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DisplayAdapterInfo {
    pub subkey: String,
    pub driver_desc: String,
    pub matching_device_id: Option<String>,
    pub pci_device_id: Option<u16>,
    pub arch_family: Option<String>,
    pub known_label: Option<String>,
    pub enable_gpu_firmware: Option<u32>,
    pub rm_disable_rtd3: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct VolumeRoot {
    pub root_path: String,
    pub volume_label: String,
    pub filesystem: String,
    pub is_hidden: bool,
    pub drive_type: u32,
    pub bus_type: Option<i32>,
}

pub fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn from_wide_slice(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let _tok_guard = OwnedHandle(token);
        let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut ret_len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elev as *mut _ as *mut c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        );
        ok != 0 && elev.TokenIsElevated != 0
    }
}

pub fn system_directory() -> Option<PathBuf> {
    let mut buf = vec![0u16; 1024];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) };
    if len == 0 || len as usize >= buf.len() {
        return None;
    }
    Some(PathBuf::from(from_wide_slice(&buf[..len as usize])))
}

pub fn trusted_windows_exe(name: &str) -> Option<PathBuf> {
    let path = system_directory()?.join(name);
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

pub fn get_firmware_mode() -> FirmwareModeInfo {
    unsafe {
        let mut fw_type: i32 = 0;
        if GetFirmwareType(&mut fw_type) != 0 {
            if fw_type == 2 {
                return FirmwareModeInfo {
                    mode: "UEFI".to_string(),
                    is_uefi: true,
                    source: "GetFirmwareType".to_string(),
                };
            }
            if fw_type == 1 {
                return FirmwareModeInfo {
                    mode: "Legacy BIOS (CSM)".to_string(),
                    is_uefi: false,
                    source: "GetFirmwareType".to_string(),
                };
            }
        }
    }
    if let Some(pe) = reg_read_dword(
        HKEY_LOCAL_MACHINE,
        r"SYSTEM\CurrentControlSet\Control",
        "PEFirmwareType",
    ) {
        if pe == 2 {
            return FirmwareModeInfo {
                mode: "UEFI".to_string(),
                is_uefi: true,
                source: "Registry:PEFirmwareType".to_string(),
            };
        }
        if pe == 1 {
            return FirmwareModeInfo {
                mode: "Legacy BIOS (CSM)".to_string(),
                is_uefi: false,
                source: "Registry:PEFirmwareType".to_string(),
            };
        }
    }
    FirmwareModeInfo {
        mode: "Unknown".to_string(),
        is_uefi: false,
        source: "Unknown".to_string(),
    }
}

pub fn get_secure_boot_enabled() -> Option<bool> {
    let val = reg_read_dword(
        HKEY_LOCAL_MACHINE,
        r"SYSTEM\CurrentControlSet\Control\SecureBoot\State",
        "UEFISecureBootEnabled",
    )?;
    Some(val != 0)
}

pub fn is_msi_board() -> bool {
    reg_read_hklm_sz(r"HARDWARE\DESCRIPTION\System\BIOS", "BaseBoardManufacturer").is_some_and(|m| is_msi_name(&m))
}

fn is_msi_name(manufacturer: &str) -> bool {
    let m = manufacturer.trim().to_ascii_uppercase();
    m.starts_with("MICRO-STAR") || m == "MSI"
}

/// The 16-byte AdaUnlockBootPhase variable the DXE driver writes on every boot.
pub fn read_dxe_boot_phase() -> DxeBootPhaseReport {
    let problem = |status: &str, error: Option<String>| DxeBootPhaseReport {
        status: status.to_string(),
        error,
        ..Default::default()
    };
    let privilege = match SystemEnvPrivilege::acquire() {
        Ok(p) => p,
        Err(e) => return problem("privilege_required", Some(e)),
    };
    let data = match read_efi_variable(&privilege, ADA_UNLOCK_BOOT_PHASE_GUID, "AdaUnlockBootPhase") {
        Ok(Some((data, _))) => data,
        Ok(None) => return problem("not_present", None),
        Err(e) => return problem("read_error", Some(e)),
    };
    parse_dxe_boot_phase(&data).unwrap_or_else(|| {
        problem(
            "invalid_size",
            Some(format!("Unexpected AdaUnlockBootPhase size: {} bytes", data.len())),
        )
    })
}

/// Layout written by ReportDxePhase() in src/dxe_main.c: UINT32 version, UINT32 phase, UINT64 EFI status.
fn parse_dxe_boot_phase(data: &[u8]) -> Option<DxeBootPhaseReport> {
    if data.len() != 16 {
        return None;
    }
    Some(DxeBootPhaseReport {
        status: "present".to_string(),
        present: true,
        version: Some(u32::from_le_bytes(data[0..4].try_into().ok()?)),
        phase: Some(u32::from_le_bytes(data[4..8].try_into().ok()?)),
        efi_status: Some(u64::from_le_bytes(data[8..16].try_into().ok()?)),
        error: None,
    })
}

fn read_acpi_table_bytes(table_key: &str) -> Option<Vec<u8>> {
    let base = format!(r"HARDWARE\ACPI\{table_key}");
    let oem = reg_first_subkey(HKEY_LOCAL_MACHINE, &base)?;
    let p1 = format!(r"{base}\{oem}");
    let tbl = reg_first_subkey(HKEY_LOCAL_MACHINE, &p1)?;
    let p2 = format!(r"{p1}\{tbl}");
    let rev = reg_first_subkey(HKEY_LOCAL_MACHINE, &p2)?;
    let p3 = format!(r"{p2}\{rev}");
    reg_read_binary(HKEY_LOCAL_MACHINE, &p3, "00000000")
}

/// Plan C always allocates a 4 KiB HighAcpiPage holding ShadowFADT (+0x0200) and ShadowFACS (+0x0400)
/// and references ShadowFADT from ShadowXSDT (`HARDWARE\ACPI\RSDT\...\00000000`).
pub fn xsdt_contains_shadow_fadt(raw: &[u8], fw_ctrl: u32) -> bool {
    if fw_ctrl < 0x0010_0400 || (fw_ctrl & 0xfff) != 0x0400 || raw.len() < 40 {
        return false;
    }
    let expected_fadt = (fw_ctrl - 0x200) as u64;
    let payload = &raw[36..];
    if raw.starts_with(b"XSDT") {
        payload
            .chunks_exact(8)
            .any(|chunk| u64::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3], chunk[4], chunk[5], chunk[6], chunk[7]]) == expected_fadt)
    } else if raw.starts_with(b"RSDT") {
        payload
            .chunks_exact(4)
            .any(|chunk| u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as u64 == expected_fadt)
    } else {
        false
    }
}

pub fn read_live_acpi_fadt() -> Option<AcpiFadtInfo> {
    let raw = read_acpi_table_bytes("FADT")?;
    if raw.len() < 116 {
        return None;
    }
    let fw_ctrl = u32::from_le_bytes(raw[36..40].try_into().ok()?);
    let chk = raw[9];
    let flags = u32::from_le_bytes(raw[112..116].try_into().ok()?);
    let shadow_fadt_in_xsdt = read_acpi_table_bytes("RSDT")
        .or_else(|| read_acpi_table_bytes("XSDT"))
        .map(|xsdt| xsdt_contains_shadow_fadt(&xsdt, fw_ctrl));
    Some(AcpiFadtInfo {
        firmware_ctrl: fw_ctrl,
        checksum: chk,
        flags,
        s0ix_fadt: (flags & (1 << 21)) != 0,
        length: raw.len(),
        shadow_fadt_in_xsdt,
    })
}

pub fn get_s3_capabilities() -> S3Capabilities {
    let fadt = read_live_acpi_fadt();
    // Only ACPI FADT LOW_POWER_S0_IDLE_CAPABLE means true Modern Standby (S0ix).
    // Windows SystemS3 == 0 can also happen temporarily due to a driver/display glitch (refs #58).
    let s0ix_active = fadt.as_ref().is_some_and(|f| f.s0ix_fadt);
    let mut s3_supported = None;
    let mut s4_supported = None;

    unsafe {
        let mut caps: SYSTEM_POWER_CAPABILITIES = std::mem::zeroed();
        if GetPwrCapabilities(&mut caps) != 0 {
            s3_supported = Some(caps.SystemS3 != 0);
            s4_supported = Some(caps.SystemS4 != 0);
        }
    }

    S3Capabilities {
        s3_supported,
        s4_supported,
        s0ix_active,
        fadt,
    }
}

/// Local time of the last wake from sleep or hibernation, for display.
pub fn get_last_wake_time() -> Option<String> {
    last_wake_event_xml().and_then(|xml| parse_event_xml_local_timestamp(&xml))
}

/// The same wake as Unix time, to compare it with the time of a boot log.
pub fn get_last_wake_unix() -> Option<f64> {
    last_wake_event_xml()
        .and_then(|xml| parse_event_xml_utc(&xml))
        .map(|t| unix_from_utc(&t))
}

fn last_wake_event_xml() -> Option<String> {
    latest_system_event_xml(
        "*[System[Provider[@Name='Microsoft-Windows-Power-Troubleshooter'] and (EventID=1)]]",
    )
}

/// Windows logs each boot or Fast Startup resume in Kernel-Boot event 27.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KernelBootEvent {
    pub time_unix: f64,
    /// 0 = full boot, 1 = Fast Startup (hybrid boot), 2 = hibernate resume.
    pub boot_type: u64,
}

pub fn latest_kernel_boot_event() -> Option<KernelBootEvent> {
    let xml = latest_system_event_xml(
        "*[System[Provider[@Name='Microsoft-Windows-Kernel-Boot'] and (EventID=27)]]",
    )?;
    // A clock that was corrected after the start can have written a time that is still to come.
    parse_kernel_boot_event(&xml).filter(|ev| unix_now().is_none_or(|now| ev.time_unix <= now + 60.0))
}

/// When the PC started the last time. With Fast Startup and after Hibernate the uptime of Windows still
/// counts from the start before, so the event of the kernel comes first and the uptime only stands in for it.
pub fn last_start(uptime_start: Option<f64>, kernel_boot: Option<KernelBootEvent>) -> Option<f64> {
    match (uptime_start, kernel_boot.map(|ev| ev.time_unix)) {
        (Some(b), Some(ev)) if ev < b - 10.0 => Some(b),
        (b, ev) => ev.or(b),
    }
}

pub fn last_start_unix() -> Option<f64> {
    last_start(windows_boot_timestamp_unix(), latest_kernel_boot_event())
}

fn parse_kernel_boot_event(xml: &str) -> Option<KernelBootEvent> {
    let time_unix = unix_from_utc(&parse_event_xml_utc(xml)?);
    let boot_type = parse_event_data_u64(xml, "BootType")?;
    Some(KernelBootEvent {
        time_unix,
        boot_type,
    })
}

/// True if BIOS Fast Boot probably took a shortcut at this start and skipped `DriverOrder`.
///
/// Windows logs the start times of the firmware (Kernel-Boot event 30). On an ASUS B550-I,
/// `LoadOSImageStart` was 0 with Fast Boot and above 10000 ms with a full start. Legacy BIOS
/// always reports 0, and other boards may behave differently, so this is only a hint.
pub fn bios_fast_boot_suspected(boot_unix: Option<f64>) -> bool {
    if !get_firmware_mode().is_uefi {
        return false;
    }
    let event = latest_system_event_xml(
        "*[System[Provider[@Name='Microsoft-Windows-Kernel-Boot'] and (EventID=30)]]",
    );
    match (event, boot_unix) {
        (Some(xml), Some(boot)) => event_reports_fast_boot(&xml, boot),
        _ => false,
    }
}

fn event_reports_fast_boot(xml: &str, boot_unix: f64) -> bool {
    // An older event says nothing about this start. The clock may be corrected after the start.
    let from_this_start =
        parse_event_xml_utc(xml).is_some_and(|t| unix_from_utc(&t) > boot_unix - 300.0);
    from_this_start && parse_event_data_u64(xml, "LoadOSImageStart") == Some(0)
}

fn parse_event_data_u64(xml: &str, name: &str) -> Option<u64> {
    let after = ['\'', '"']
        .iter()
        .find_map(|q| xml.split_once(&format!("Name={q}{name}{q}>")))?
        .1;
    after.split('<').next()?.trim().parse().ok()
}

/// The newest event of the Windows System log that matches the query, as XML.
fn latest_system_event_xml(query: &str) -> Option<String> {
    unsafe {
        let ch = to_wide_null("System");
        let q = to_wide_null(query);
        let query_handle = EvtQuery(
            0,
            ch.as_ptr(),
            q.as_ptr(),
            EvtQueryChannelPath | EvtQueryReverseDirection,
        );
        if query_handle == 0 {
            return None;
        }
        let _q = OwnedEvtHandle(query_handle);

        let mut evt: EVT_HANDLE = 0;
        let mut returned = 0u32;
        if EvtNext(query_handle, 1, &mut evt, 2000, 0, &mut returned) == 0 || returned == 0 {
            return None;
        }
        let _e = OwnedEvtHandle(evt);

        let mut needed = 0u32;
        let mut prop_count = 0u32;
        let _ = EvtRender(
            0,
            evt,
            EvtRenderEventXml,
            0,
            null_mut(),
            &mut needed,
            &mut prop_count,
        );
        if needed == 0 {
            return None;
        }
        let mut buf = vec![0u16; (needed as usize / 2) + 2];
        if EvtRender(
            0,
            evt,
            EvtRenderEventXml,
            (buf.len() * 2) as u32,
            buf.as_mut_ptr() as *mut c_void,
            &mut needed,
            &mut prop_count,
        ) == 0
        {
            return None;
        }
        Some(from_wide_slice(&buf))
    }
}

/// Seconds since 1970 for a UTC date (proleptic Gregorian calendar).
fn unix_from_utc(t: &SYSTEMTIME) -> f64 {
    let (y, m, d) = (i64::from(t.wYear), i64::from(t.wMonth), i64::from(t.wDay));
    let y = if m <= 2 { y - 1 } else { y };
    let day_of_year = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let days = 365 * y + y / 4 - y / 100 + y / 400 + day_of_year - 719_468;
    (days * 86_400
        + i64::from(t.wHour) * 3_600
        + i64::from(t.wMinute) * 60
        + i64::from(t.wSecond)) as f64
}

fn parse_event_xml_utc(xml: &str) -> Option<SYSTEMTIME> {
    let key = "SystemTime=";
    let pos = xml.find(key)?;
    let after = &xml[pos + key.len()..];
    let quote = after.chars().next()?;
    if quote != '\'' && quote != '"' {
        return None;
    }
    let inner = &after[1..];
    let end = inner.find(quote)?;
    let iso = &inner[..end];
    let (date_part, time_part) = iso.split_once('T')?;
    let mut d_it = date_part.split('-');
    let year: u16 = d_it.next()?.parse().ok()?;
    let month: u16 = d_it.next()?.parse().ok()?;
    let day: u16 = d_it.next()?.parse().ok()?;
    let time_clean = time_part.trim_end_matches('Z');
    let time_hms = time_clean.split('.').next()?;
    let mut t_it = time_hms.split(':');
    let hour: u16 = t_it.next()?.parse().ok()?;
    let minute: u16 = t_it.next()?.parse().ok()?;
    let second: u16 = t_it.next()?.parse().ok()?;

    Some(SYSTEMTIME {
        wYear: year,
        wMonth: month,
        wDayOfWeek: 0,
        wDay: day,
        wHour: hour,
        wMinute: minute,
        wSecond: second,
        wMilliseconds: 0,
    })
}

fn parse_event_xml_local_timestamp(xml: &str) -> Option<String> {
    let utc = parse_event_xml_utc(xml)?;
    let mut local: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe {
        if SystemTimeToTzSpecificLocalTime(null(), &utc, &mut local) != 0 {
            return Some(format!(
                "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                local.wYear,
                local.wMonth,
                local.wDay,
                local.wHour,
                local.wMinute,
                local.wSecond
            ));
        }
    }
    Some(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}Z",
        utc.wYear, utc.wMonth, utc.wDay, utc.wHour, utc.wMinute, utc.wSecond
    ))
}

pub fn get_bitlocker_status(mount: &str) -> BitLockerStatus {
    let norm = if mount.ends_with('\\') {
        mount.to_string()
    } else {
        format!("{mount}\\")
    };
    let code = unsafe { query_bitlocker_code_shell(&norm) };
    let (state, active) = match code {
        Some(0) => ("Unencryptable / Off".to_string(), Some(false)),
        Some(1) => ("Protected (Encrypted / On)".to_string(), Some(true)),
        Some(2) => ("Off".to_string(), Some(false)),
        Some(3) => ("Encrypting".to_string(), Some(true)),
        Some(4) => ("Decrypting".to_string(), Some(false)),
        Some(5) => ("Suspended".to_string(), Some(false)),
        Some(6) => ("Locked".to_string(), Some(true)),
        Some(7) => ("Unknown (BitLocker Status 7)".to_string(), None),
        Some(8) => ("Waiting for Activation".to_string(), Some(false)),
        Some(other) => (format!("Status {other}"), None),
        None => ("Unknown".to_string(), None),
    };
    BitLockerStatus {
        volume: norm,
        code,
        state,
        active,
    }
}

/// Pauses BitLocker on the Windows drive. It switches itself on again after `starts` starts of Windows.
/// The TPM remembers what runs before Windows, so after a change there Windows would ask for the recovery key.
pub fn pause_bitlocker(starts: u32) -> Result<(), String> {
    let exe = trusted_windows_exe("manage-bde.exe").ok_or("manage-bde.exe not found.")?;
    let drive = system_drive_letter().ok_or("The Windows drive was not found.")?;
    let out = Command::new(exe)
        .args(["-protectors", "-disable", &format!("{drive}:"), "-RebootCount", &starts.to_string()])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("manage-bde.exe: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(format!("manage-bde.exe: {}", out.status)) }
}

unsafe fn query_bitlocker_code_shell(mount: &str) -> Option<u32> {
    let hr_init = CoInitializeEx(
        null(),
        (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
    );
    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe {
                    CoUninitialize();
                }
            }
        }
    }
    let _com = ComGuard(hr_init == S_OK || hr_init == S_FALSE);

    let prop_name = to_wide_null("System.Volume.BitLockerProtection");
    let mut pkey = PROPERTYKEY {
        fmtid: GUID::from_u128(0),
        pid: 0,
    };
    if PSGetPropertyKeyFromName(prop_name.as_ptr(), &mut pkey) < 0 {
        return None;
    }

    // IID_IPropertyStore = {886d8eeb-8cf2-4446-8d02-cdba1dbdcf99}
    let iid_prop_store = GUID::from_u128(0x886d_8eeb_8cf2_4446_8d02_cdba1dbdcf99);
    let path_w = to_wide_null(mount);
    let mut raw_store: *mut c_void = null_mut();
    let hr = SHGetPropertyStoreFromParsingName(
        path_w.as_ptr(),
        null_mut(),
        GPS_DEFAULT,
        &iid_prop_store,
        &mut raw_store,
    );
    if hr < 0 || raw_store.is_null() {
        return None;
    }

    #[repr(C)]
    struct IPropertyStoreVtbl {
        _query_interface: usize,
        _add_ref: usize,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        _get_count: usize,
        _get_at: usize,
        get_value:
            unsafe extern "system" fn(*mut c_void, *const PROPERTYKEY, *mut PROPVARIANT) -> i32,
        _set_value: usize,
        _commit: usize,
    }
    struct StoreGuard(*mut c_void);
    impl Drop for StoreGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let vtbl = *(self.0 as *const *const IPropertyStoreVtbl);
                    ((*vtbl).release)(self.0);
                }
            }
        }
    }
    let _store = StoreGuard(raw_store);

    let mut pv: PROPVARIANT = std::mem::zeroed();
    struct PvGuard(*mut PROPVARIANT);
    impl Drop for PvGuard {
        fn drop(&mut self) {
            unsafe {
                PropVariantClear(self.0);
            }
        }
    }
    let _pv_guard = PvGuard(&mut pv);

    let vtbl = *(raw_store as *const *const IPropertyStoreVtbl);
    if ((*vtbl).get_value)(raw_store, &pkey, &mut pv) < 0 {
        return None;
    }

    let inner = pv.Anonymous.Anonymous;
    if inner.vt == VT_I4_CODE {
        let val = inner.Anonymous.lVal;
        return u32::try_from(val).ok();
    }
    if inner.vt == VT_UI4_CODE {
        return Some(inner.Anonymous.ulVal);
    }
    None
}

fn present_nvidia_display_subkeys() -> Option<HashSet<String>> {
    let cfgmgr_path = trusted_windows_exe("cfgmgr32.dll")?;
    let lib = unsafe { libloading::Library::new(&cfgmgr_path) }.ok()?;
    type CmLocateDevNodeWFn = unsafe extern "system" fn(*mut u32, *const u16, u32) -> u32;
    let locate_devnode =
        unsafe { *lib.get::<CmLocateDevNodeWFn>(b"CM_Locate_DevNodeW\0").ok()? };

    let mut present = HashSet::new();
    for hw_id in reg_enum_subkeys(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Enum\PCI") {
        if !hw_id.to_ascii_uppercase().starts_with("VEN_10DE&") {
            continue;
        }
        let hw_key = format!(r"SYSTEM\CurrentControlSet\Enum\PCI\{hw_id}");
        for inst in reg_enum_subkeys(HKEY_LOCAL_MACHINE, &hw_key) {
            let gpu_enum_key = format!(r"{hw_key}\{inst}");
            let Some(drv) = reg_read_sz(HKEY_LOCAL_MACHINE, &gpu_enum_key, "Driver") else {
                continue;
            };
            let Some((_, drv_sub)) = drv.rsplit_once('\\') else {
                continue;
            };
            if !drv
                .get(.."{4d36e968-e325-11ce-bfc1-08002be10318}".len())
                .is_some_and(|p| p.eq_ignore_ascii_case("{4d36e968-e325-11ce-bfc1-08002be10318}"))
            {
                continue;
            }
            let gpu_instance_id = format!(r"PCI\{hw_id}\{inst}");
            let gpu_id_w = to_wide_null(&gpu_instance_id);
            let mut gpu_devinst = 0u32;
            if unsafe { locate_devnode(&mut gpu_devinst, gpu_id_w.as_ptr(), 0) } == 0 {
                present.insert(drv_sub.to_ascii_lowercase());
            }
        }
    }
    Some(present)
}

fn filter_present_display_adapters(
    adapters: Vec<DisplayAdapterInfo>,
    present_subkeys: Option<&HashSet<String>>,
) -> Vec<DisplayAdapterInfo> {
    let Some(present) = present_subkeys else {
        return adapters;
    };
    if present.is_empty() {
        return adapters;
    }
    let filtered: Vec<DisplayAdapterInfo> = adapters
        .iter()
        .filter(|a| present.contains(&a.subkey.to_ascii_lowercase()))
        .cloned()
        .collect();
    if filtered.is_empty() {
        adapters
    } else {
        filtered
    }
}

pub fn enumerate_nvidia_display_adapters() -> Vec<DisplayAdapterInfo> {
    let base = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let mut adapters = Vec::new();
    for sub in reg_enum_subkeys(HKEY_LOCAL_MACHINE, base) {
        if !sub.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let full = format!(r"{base}\{sub}");
        let Some(desc) = reg_read_sz(HKEY_LOCAL_MACHINE, &full, "DriverDesc") else {
            continue;
        };
        let low = desc.to_ascii_lowercase();
        if !low.contains("nvidia") || low.contains("virtual") {
            continue;
        }
        let matching = reg_read_sz(HKEY_LOCAL_MACHINE, &full, "MatchingDeviceId");
        let pci_id = matching.as_deref().and_then(parse_pci_device_id);
        let known = pci_id.and_then(lookup_gpu_device);
        let enable_gpu_firmware = reg_read_dword(HKEY_LOCAL_MACHINE, &full, "EnableGpuFirmware");
        let rm_disable_rtd3 = reg_read_dword(HKEY_LOCAL_MACHINE, &full, "RMDisableRtd3");
        adapters.push(DisplayAdapterInfo {
            subkey: sub,
            driver_desc: desc,
            matching_device_id: matching,
            pci_device_id: pci_id,
            arch_family: known.map(|k| k.arch.as_str().to_string()),
            known_label: known.map(|k| k.label.to_string()),
            enable_gpu_firmware,
            rm_disable_rtd3,
        });
    }
    let present = present_nvidia_display_subkeys();
    filter_present_display_adapters(adapters, present.as_ref())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParentRootPortTarget {
    pub gpu_instance_id: String,
    pub gpu_driver_subkey: String,
    pub root_port_instance_id: String,
    pub root_port_desc: String,
    pub root_port_enum_params_key: String,
    pub root_port_class_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DevicePowerMapping {
    pub s0: String,
    pub s1: String,
    pub s3: String,
    pub s4: String,
    pub s5: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DevicePowerData {
    pub current_state: String,
    pub capabilities_raw: u32,
    pub supported_d_states: Vec<String>,
    pub wake_from_d3: bool,
    pub wake_states: Vec<String>,
    pub deepest_system_wake: String,
    pub mapping: DevicePowerMapping,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GpuDevicePowerSummary {
    pub gpu_driver_subkey: String,
    pub gpu_label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pci_device_id: Option<u16>,
    pub gpu_instance_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_power: Option<DevicePowerData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_port_instance_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_port_desc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_port_power: Option<DevicePowerData>,
}

impl GpuDevicePowerSummary {
    pub fn gpu_display_name(&self) -> String {
        match self.pci_device_id {
            Some(id) => format!("{} (0x{id:04x})", self.gpu_label),
            None => self.gpu_label.clone(),
        }
    }

    pub fn root_port_display_name(&self) -> &str {
        self.root_port_desc
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("PCI Express Root Port")
    }

    pub fn gpu_power_text(&self) -> &str {
        self.gpu_power
            .as_ref()
            .map(|p| p.summary.as_str())
            .unwrap_or("Unavailable")
    }

    pub fn root_port_power_text(&self) -> &str {
        self.root_port_power
            .as_ref()
            .map(|p| p.summary.as_str())
            .unwrap_or("Unavailable")
    }
}

fn read_u32_le(bytes: &[u8], off: usize) -> Option<u32> {
    let slice = bytes.get(off..off + 4)?;
    let arr: [u8; 4] = slice.try_into().ok()?;
    Some(u32::from_le_bytes(arr))
}

fn decode_device_power_state(val: u32) -> String {
    match val {
        0 => "Unspecified".to_string(),
        1 => "D0".to_string(),
        2 => "D1".to_string(),
        3 => "D2".to_string(),
        4 => "D3".to_string(),
        n => format!("Unknown({n})"),
    }
}

fn decode_system_power_state(val: u32) -> String {
    match val {
        0 => "Unspecified".to_string(),
        1 => "S0".to_string(),
        2 => "S1".to_string(),
        3 => "S2".to_string(),
        4 => "S3".to_string(),
        5 => "S4".to_string(),
        6 => "S5".to_string(),
        n => format!("Unknown({n})"),
    }
}

pub fn format_device_power_summary(power: &DevicePowerData) -> String {
    let caps = if power.supported_d_states.is_empty() {
        "none".to_string()
    } else {
        power.supported_d_states.join(",")
    };
    let wake = if power.wake_states.is_empty() {
        "none".to_string()
    } else {
        power.wake_states.join(",")
    };
    format!(
        "State={} Caps=[{}] Wake=[{}] Map(S0={} S1={} S3={} S4={} S5={})",
        power.current_state,
        caps,
        wake,
        power.mapping.s0,
        power.mapping.s1,
        power.mapping.s3,
        power.mapping.s4,
        power.mapping.s5
    )
}

/// Parses a raw Windows `CM_POWER_DATA` (`SPDRP_DEVICE_POWER_DATA`) buffer.
pub fn parse_cm_power_data(bytes: &[u8]) -> Option<DevicePowerData> {
    if bytes.len() < CM_POWER_DATA_MIN_SIZE {
        return None;
    }
    let pd_size = read_u32_le(bytes, 0)?;
    if (pd_size as usize) < CM_POWER_DATA_MIN_SIZE || (pd_size as usize) > bytes.len() {
        return None;
    }
    let current_state = decode_device_power_state(read_u32_le(bytes, 4)?);
    let capabilities_raw = read_u32_le(bytes, 8)?;

    let mut supported_d_states = Vec::new();
    for (flag, label) in [
        (PDCAP_D0_SUPPORTED, "D0"),
        (PDCAP_D1_SUPPORTED, "D1"),
        (PDCAP_D2_SUPPORTED, "D2"),
        (PDCAP_D3_SUPPORTED, "D3"),
    ] {
        if (capabilities_raw & flag) != 0 {
            supported_d_states.push(label.to_string());
        }
    }

    let wake_from_d3 = (capabilities_raw & PDCAP_WAKE_FROM_D3_SUPPORTED) != 0;
    let mut wake_states = Vec::new();
    for (flag, label) in [
        (PDCAP_WAKE_FROM_D0_SUPPORTED, "D0"),
        (PDCAP_WAKE_FROM_D1_SUPPORTED, "D1"),
        (PDCAP_WAKE_FROM_D2_SUPPORTED, "D2"),
        (PDCAP_WAKE_FROM_D3_SUPPORTED, "D3"),
    ] {
        if (capabilities_raw & flag) != 0 {
            wake_states.push(label.to_string());
        }
    }

    // PD_PowerStateMapping[7] begins at offset 24 (SYSTEM_POWER_STATE: 1=S0, 2=S1, 4=S3, 5=S4, 6=S5).
    let mapping = DevicePowerMapping {
        s0: decode_device_power_state(read_u32_le(bytes, 24 + 4)?),
        s1: decode_device_power_state(read_u32_le(bytes, 24 + 2 * 4)?),
        s3: decode_device_power_state(read_u32_le(bytes, 24 + 4 * 4)?),
        s4: decode_device_power_state(read_u32_le(bytes, 24 + 5 * 4)?),
        s5: decode_device_power_state(read_u32_le(bytes, 24 + 6 * 4)?),
    };
    let deepest_system_wake = decode_system_power_state(read_u32_le(bytes, 52)?);

    let mut data = DevicePowerData {
        current_state,
        capabilities_raw,
        supported_d_states,
        wake_from_d3,
        wake_states,
        deepest_system_wake,
        mapping,
        summary: String::new(),
    };
    data.summary = format_device_power_summary(&data);
    Some(data)
}

/// True for a portable chassis: a lid switch, or a long-term system battery.
/// `SystemBatteriesPresent` alone is not enough: a desktop with a USB UPS reports a
/// battery too, but Windows marks UPS batteries as short-term (`BatteriesAreShortTerm`).
pub fn system_is_portable() -> bool {
    unsafe {
        let mut caps: SYSTEM_POWER_CAPABILITIES = std::mem::zeroed();
        if GetPwrCapabilities(&mut caps) == 0 {
            return false;
        }
        is_portable_power_caps(caps.LidPresent != 0, caps.SystemBatteriesPresent != 0, caps.BatteriesAreShortTerm != 0)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SystemPowerSourceInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ac_online: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_percent: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery_saver: Option<bool>,
}

impl SystemPowerSourceInfo {
    /// "58%", or "DC" when Windows does not report the charge.
    pub fn battery_text(&self) -> String {
        self.battery_percent
            .map(|p| format!("{p}%"))
            .unwrap_or_else(|| "DC".to_string())
    }
}

pub fn parse_system_power_status(
    ac_line_status: u8,
    battery_flag: u8,
    battery_life_percent: u8,
    system_status_flag: u8,
) -> SystemPowerSourceInfo {
    let ac_online = match ac_line_status {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    };
    let no_battery = (battery_flag & 128) != 0;
    let battery_percent = if no_battery || battery_life_percent == 255 {
        None
    } else {
        Some(battery_life_percent.min(100))
    };
    let battery_saver = if ac_line_status == 255 && no_battery {
        None
    } else {
        Some((system_status_flag & 1) != 0)
    };
    SystemPowerSourceInfo {
        ac_online,
        battery_percent,
        battery_saver,
    }
}

pub fn system_power_source() -> SystemPowerSourceInfo {
    unsafe {
        let mut status: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if GetSystemPowerStatus(&mut status) == 0 {
            return SystemPowerSourceInfo::default();
        }
        parse_system_power_status(
            status.ACLineStatus,
            status.BatteryFlag,
            status.BatteryLifePercent,
            status.SystemStatusFlag,
        )
    }
}

pub fn is_portable_power_caps(lid_present: bool, batteries_present: bool, batteries_short_term: bool) -> bool {
    lid_present || (batteries_present && !batteries_short_term)
}

pub fn is_mobile_gpu_device_id(pci_id: u16) -> bool {
    matches!(
        pci_id,
        0x1e90
            | 0x1e91
            | 0x1ed0
            | 0x1f10
            | 0x1f11
            | 0x1f12
            | 0x1f14
            | 0x1f15
            | 0x1f36
            | 0x1f50
            | 0x1f51
            | 0x2420
            | 0x2460
            | 0x249c
            | 0x249d
            | 0x24a0
            | 0x24dc
            | 0x24dd
            | 0x24e0
            | 0x2520
            | 0x25a0
            | 0x25a2
            | 0x25a5
            | 0x25a9
            | 0x25ac
            | 0x25ad
            | 0x25e0
            | 0x25e2
            | 0x25ec
            | 0x25ed
            | 0x2717
            | 0x2757
            | 0x27a0
            | 0x27e0
            | 0x2820
            | 0x2822
            | 0x2860
            | 0x28a0
            | 0x28a1
            | 0x28e0
            | 0x28e1
    )
}

/// Device descriptions in `Enum\...\DeviceDesc` are often indirect INF strings such as
/// `@pci.inf,%pci\cc_0604&dt_4.devicedesc%;PCI Express Root Port`: the readable text is
/// the part after the last `;`. Plain names (e.g. `FriendlyName`) are returned trimmed.
pub fn clean_device_desc(raw: &str) -> &str {
    let trimmed = raw.trim();
    if trimmed.starts_with('@') {
        match trimmed.rsplit_once(';') {
            Some((_, text)) => text.trim(),
            None => "",
        }
    } else {
        trimmed
    }
}

pub fn build_parent_root_port_target(
    gpu_instance_id: &str,
    gpu_driver_subkey: &str,
    parent_instance_id: &str,
    parent_service: Option<&str>,
    parent_class_guid: Option<&str>,
    parent_driver_rel: Option<&str>,
    parent_desc: Option<&str>,
) -> Option<ParentRootPortTarget> {
    if !parent_instance_id.to_ascii_uppercase().starts_with("PCI\\") {
        return None;
    }
    if !parent_service.is_some_and(|s| s.eq_ignore_ascii_case("pci")) {
        return None;
    }
    if let Some(guid) = parent_class_guid {
        if !guid.eq_ignore_ascii_case(SYSTEM_BRIDGE_CLASS_GUID) {
            return None;
        }
    }
    let root_port_enum_params_key =
        format!(r"SYSTEM\CurrentControlSet\Enum\{parent_instance_id}\Device Parameters");
    let root_port_class_key = parent_driver_rel.and_then(|rel| {
        let trimmed = rel.trim();
        let prefix = format!("{SYSTEM_BRIDGE_CLASS_GUID}\\");
        if trimmed.len() > prefix.len()
            && trimmed[..prefix.len()].eq_ignore_ascii_case(&prefix)
        {
            Some(format!(r"SYSTEM\CurrentControlSet\Control\Class\{trimmed}"))
        } else {
            None
        }
    });
    let desc = parent_desc
        .map(clean_device_desc)
        .filter(|s| !s.is_empty())
        .unwrap_or("PCI Express Root Port")
        .to_string();
    Some(ParentRootPortTarget {
        gpu_instance_id: gpu_instance_id.to_string(),
        gpu_driver_subkey: gpu_driver_subkey.to_string(),
        root_port_instance_id: parent_instance_id.to_string(),
        root_port_desc: desc,
        root_port_enum_params_key,
        root_port_class_key,
    })
}

#[cfg_attr(target_pointer_width = "32", repr(C, packed))]
#[cfg_attr(not(target_pointer_width = "32"), repr(C))]
struct SpDevinfoData {
    cb_size: u32,
    class_guid: GUID,
    dev_inst: u32,
    reserved: usize,
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<SpDevinfoData>() == 32);

type SetupDiCreateDeviceInfoListFn = unsafe extern "system" fn(*const GUID, *mut c_void) -> *mut c_void;
type SetupDiDestroyDeviceInfoListFn = unsafe extern "system" fn(*mut c_void) -> i32;
type SetupDiOpenDeviceInfoWFn =
    unsafe extern "system" fn(*mut c_void, *const u16, *mut c_void, u32, *mut SpDevinfoData) -> i32;
type SetupDiGetDeviceRegistryPropertyWFn = unsafe extern "system" fn(
    *mut c_void,
    *mut SpDevinfoData,
    u32,
    *mut u32,
    *mut u8,
    u32,
    *mut u32,
) -> i32;

struct OwnedDevInfoSet {
    handle: *mut c_void,
    destroy_fn: SetupDiDestroyDeviceInfoListFn,
}

impl Drop for OwnedDevInfoSet {
    fn drop(&mut self) {
        if !self.handle.is_null() && self.handle != INVALID_HANDLE_VALUE {
            unsafe {
                (self.destroy_fn)(self.handle);
            }
        }
    }
}

struct SetupApiPowerReader {
    _lib: libloading::Library,
    create_list: SetupDiCreateDeviceInfoListFn,
    destroy_list: SetupDiDestroyDeviceInfoListFn,
    open_device: SetupDiOpenDeviceInfoWFn,
    get_prop: SetupDiGetDeviceRegistryPropertyWFn,
}

impl SetupApiPowerReader {
    fn open() -> Option<Self> {
        let setupapi_path = trusted_windows_exe("setupapi.dll")?;
        let lib = unsafe { libloading::Library::new(&setupapi_path) }.ok()?;
        let (create_list, destroy_list, open_device, get_prop) = unsafe {
            let f1 = *lib
                .get::<SetupDiCreateDeviceInfoListFn>(b"SetupDiCreateDeviceInfoList\0")
                .ok()?;
            let f2 = *lib
                .get::<SetupDiDestroyDeviceInfoListFn>(b"SetupDiDestroyDeviceInfoList\0")
                .ok()?;
            let f3 = *lib
                .get::<SetupDiOpenDeviceInfoWFn>(b"SetupDiOpenDeviceInfoW\0")
                .ok()?;
            let f4 = *lib
                .get::<SetupDiGetDeviceRegistryPropertyWFn>(b"SetupDiGetDeviceRegistryPropertyW\0")
                .ok()?;
            (f1, f2, f3, f4)
        };
        Some(Self {
            _lib: lib,
            create_list,
            destroy_list,
            open_device,
            get_prop,
        })
    }

    fn read_device_power_data(&self, instance_id: &str) -> Option<DevicePowerData> {
        let raw_handle = unsafe { (self.create_list)(null(), null_mut()) };
        if raw_handle.is_null() || raw_handle == INVALID_HANDLE_VALUE {
            return None;
        }
        let info_set = OwnedDevInfoSet {
            handle: raw_handle,
            destroy_fn: self.destroy_list,
        };

        let mut dev_info: SpDevinfoData = unsafe { std::mem::zeroed() };
        dev_info.cb_size = std::mem::size_of::<SpDevinfoData>() as u32;
        let wide_id = to_wide_null(instance_id);
        if unsafe { (self.open_device)(info_set.handle, wide_id.as_ptr(), null_mut(), 0, &mut dev_info) }
            == 0
        {
            return None;
        }

        let mut buf = vec![0u8; 128];
        let mut reg_type = 0u32;
        let mut needed = 0u32;
        let ok = unsafe {
            (self.get_prop)(
                info_set.handle,
                &mut dev_info,
                SPDRP_DEVICE_POWER_DATA,
                &mut reg_type,
                buf.as_mut_ptr(),
                buf.len() as u32,
                &mut needed,
            )
        };
        let written = if ok != 0 {
            needed as usize
        } else if unsafe { GetLastError() } == ERROR_INSUFFICIENT_BUFFER_CODE
            && (needed as usize) >= CM_POWER_DATA_MIN_SIZE
            && needed <= 4096
        {
            buf.resize(needed as usize, 0);
            reg_type = 0;
            let mut needed2 = 0u32;
            let ok2 = unsafe {
                (self.get_prop)(
                    info_set.handle,
                    &mut dev_info,
                    SPDRP_DEVICE_POWER_DATA,
                    &mut reg_type,
                    buf.as_mut_ptr(),
                    buf.len() as u32,
                    &mut needed2,
                )
            };
            if ok2 == 0 {
                return None;
            }
            if needed2 > 0 {
                needed2 as usize
            } else {
                buf.len()
            }
        } else {
            return None;
        };

        if reg_type != REG_BINARY || written < CM_POWER_DATA_MIN_SIZE || written > buf.len() {
            return None;
        }
        parse_cm_power_data(&buf[..written])
    }
}

/// The PCI bus of a graphics card. It tells two cards of the same kind apart.
pub fn pci_bus_of(adapter: &DisplayAdapterInfo) -> Option<u32> {
    const PCI: &str = r"SYSTEM\CurrentControlSet\Enum\PCI";
    let driver = format!(r"{{4d36e968-e325-11ce-bfc1-08002be10318}}\{}", adapter.subkey);
    let cards = reg_enum_subkeys(HKEY_LOCAL_MACHINE, PCI).into_iter().filter(|id| id.to_ascii_uppercase().starts_with("VEN_10DE&"));
    let mut places = cards.flat_map(|id| {
        let card = format!(r"{PCI}\{id}");
        reg_enum_subkeys(HKEY_LOCAL_MACHINE, &card).into_iter().map(move |place| format!(r"{card}\{place}"))
    });
    let own = places.find(|key| reg_read_sz(HKEY_LOCAL_MACHINE, key, "Driver").is_some_and(|d| d.eq_ignore_ascii_case(&driver)))?;
    parse_pci_bus(&reg_read_sz(HKEY_LOCAL_MACHINE, &own, "LocationInformation")?)
}

/// Windows writes "@System32\drivers\pci.sys,#65536;PCI bus %1, device %2, function %3;(45,0,0)".
fn parse_pci_bus(location: &str) -> Option<u32> {
    let (_, numbers) = location.rsplit_once(";(")?;
    let numbers: Vec<u32> = numbers.strip_suffix(')')?.split(',').map(|n| n.trim().parse().ok()).collect::<Option<_>>()?;
    (numbers.len() == 3).then(|| numbers[0])
}

struct NvidiaPciNode<'a> {
    adapter: &'a DisplayAdapterInfo,
    gpu_instance_id: String,
    parent_instance_id: Option<String>,
    parent_service: Option<String>,
    parent_class_guid: Option<String>,
    parent_driver: Option<String>,
    parent_desc: Option<String>,
}

fn enumerate_nvidia_pci_nodes(adapters: &[DisplayAdapterInfo]) -> Vec<NvidiaPciNode<'_>> {
    if adapters.is_empty() {
        return Vec::new();
    }
    let Some(cfgmgr_path) = trusted_windows_exe("cfgmgr32.dll") else {
        return Vec::new();
    };
    let Ok(lib) = (unsafe { libloading::Library::new(&cfgmgr_path) }) else {
        return Vec::new();
    };

    type CmLocateDevNodeWFn = unsafe extern "system" fn(*mut u32, *const u16, u32) -> u32;
    type CmGetParentFn = unsafe extern "system" fn(*mut u32, u32, u32) -> u32;
    type CmGetDeviceIdWFn = unsafe extern "system" fn(u32, *mut u16, u32, u32) -> u32;

    let (locate_devnode, get_parent, get_device_id) = unsafe {
        let Ok(f1) = lib.get::<CmLocateDevNodeWFn>(b"CM_Locate_DevNodeW\0") else {
            return Vec::new();
        };
        let Ok(f2) = lib.get::<CmGetParentFn>(b"CM_Get_Parent\0") else {
            return Vec::new();
        };
        let Ok(f3) = lib.get::<CmGetDeviceIdWFn>(b"CM_Get_Device_IDW\0") else {
            return Vec::new();
        };
        (*f1, *f2, *f3)
    };

    let mut nodes = Vec::new();
    for hw_id in reg_enum_subkeys(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Enum\PCI") {
        if !hw_id.to_ascii_uppercase().starts_with("VEN_10DE&") {
            continue;
        }
        let hw_key = format!(r"SYSTEM\CurrentControlSet\Enum\PCI\{hw_id}");
        for inst in reg_enum_subkeys(HKEY_LOCAL_MACHINE, &hw_key) {
            let gpu_enum_key = format!(r"{hw_key}\{inst}");
            let Some(drv) = reg_read_sz(HKEY_LOCAL_MACHINE, &gpu_enum_key, "Driver") else {
                continue;
            };
            let Some((_, drv_sub)) = drv.rsplit_once('\\') else {
                continue;
            };
            if !drv
                .get(.."{4d36e968-e325-11ce-bfc1-08002be10318}".len())
                .is_some_and(|p| p.eq_ignore_ascii_case("{4d36e968-e325-11ce-bfc1-08002be10318}"))
            {
                continue;
            }
            let Some(adapter) = adapters
                .iter()
                .find(|a| a.subkey.eq_ignore_ascii_case(drv_sub))
            else {
                continue;
            };

            let gpu_instance_id = format!(r"PCI\{hw_id}\{inst}");
            let gpu_id_w = to_wide_null(&gpu_instance_id);
            let mut gpu_devinst = 0u32;
            if unsafe { locate_devnode(&mut gpu_devinst, gpu_id_w.as_ptr(), 0) } != 0 {
                continue;
            }

            let mut parent_instance_id = None;
            let mut parent_service = None;
            let mut parent_class_guid = None;
            let mut parent_driver = None;
            let mut parent_desc = None;

            let mut parent_devinst = 0u32;
            if unsafe { get_parent(&mut parent_devinst, gpu_devinst, 0) } == 0 {
                let mut id_buf = vec![0u16; 512];
                if unsafe { get_device_id(parent_devinst, id_buf.as_mut_ptr(), id_buf.len() as u32, 0) }
                    == 0
                {
                    let parent_id = from_wide_slice(&id_buf);
                    if !parent_id.is_empty() {
                        let parent_enum_key = format!(r"SYSTEM\CurrentControlSet\Enum\{parent_id}");
                        parent_service = reg_read_sz(HKEY_LOCAL_MACHINE, &parent_enum_key, "Service");
                        parent_class_guid =
                            reg_read_sz(HKEY_LOCAL_MACHINE, &parent_enum_key, "ClassGUID");
                        parent_driver = reg_read_sz(HKEY_LOCAL_MACHINE, &parent_enum_key, "Driver");
                        parent_desc =
                            reg_read_sz(HKEY_LOCAL_MACHINE, &parent_enum_key, "FriendlyName")
                                .or_else(|| {
                                    reg_read_sz(HKEY_LOCAL_MACHINE, &parent_enum_key, "DeviceDesc")
                                });
                        parent_instance_id = Some(parent_id);
                    }
                }
            }

            nodes.push(NvidiaPciNode {
                adapter,
                gpu_instance_id,
                parent_instance_id,
                parent_service,
                parent_class_guid,
                parent_driver,
                parent_desc,
            });
        }
    }
    nodes
}

pub fn enumerate_nvidia_parent_root_ports(
    adapters: &[DisplayAdapterInfo],
) -> Vec<ParentRootPortTarget> {
    let mut seen_ports = HashSet::new();
    let mut targets = Vec::new();
    for node in enumerate_nvidia_pci_nodes(adapters) {
        let Some(ref parent_id) = node.parent_instance_id else {
            continue;
        };
        if !seen_ports.insert(parent_id.to_ascii_lowercase()) {
            continue;
        }
        if let Some(target) = build_parent_root_port_target(
            &node.gpu_instance_id,
            &node.adapter.subkey,
            parent_id,
            node.parent_service.as_deref(),
            node.parent_class_guid.as_deref(),
            node.parent_driver.as_deref(),
            node.parent_desc.as_deref(),
        ) {
            targets.push(target);
        }
    }
    targets
}

pub fn enumerate_nvidia_power_states(adapters: &[DisplayAdapterInfo]) -> Vec<GpuDevicePowerSummary> {
    let nodes = enumerate_nvidia_pci_nodes(adapters);
    if nodes.is_empty() {
        return Vec::new();
    }
    let reader = SetupApiPowerReader::open();
    let mut results = Vec::new();
    for node in nodes {
        let gpu_power = reader
            .as_ref()
            .and_then(|r| r.read_device_power_data(&node.gpu_instance_id));
        let root_target = node.parent_instance_id.as_deref().and_then(|parent_id| {
            build_parent_root_port_target(
                &node.gpu_instance_id,
                &node.adapter.subkey,
                parent_id,
                node.parent_service.as_deref(),
                node.parent_class_guid.as_deref(),
                node.parent_driver.as_deref(),
                node.parent_desc.as_deref(),
            )
        });
        let (root_port_instance_id, root_port_desc, root_port_power) = match root_target {
            Some(rp) => {
                let rp_power = reader
                    .as_ref()
                    .and_then(|r| r.read_device_power_data(&rp.root_port_instance_id));
                (
                    Some(rp.root_port_instance_id),
                    Some(rp.root_port_desc),
                    rp_power,
                )
            }
            None => (None, None, None),
        };
        let gpu_label = node
            .adapter
            .known_label
            .clone()
            .unwrap_or_else(|| node.adapter.driver_desc.clone());
        results.push(GpuDevicePowerSummary {
            gpu_driver_subkey: node.adapter.subkey.clone(),
            gpu_label,
            pci_device_id: node.adapter.pci_device_id,
            gpu_instance_id: node.gpu_instance_id,
            gpu_power,
            root_port_instance_id,
            root_port_desc,
            root_port_power,
        });
    }
    results
}

pub fn windows_boot_timestamp_unix() -> Option<f64> {
    let uptime_ms = unsafe { GetTickCount64() };
    unix_now().map(|now| now - (uptime_ms as f64 / 1000.0))
}

fn unix_now() -> Option<f64> {
    SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs_f64())
}

pub fn enumerate_drive_roots() -> Vec<String> {
    let mut roots = Vec::new();
    let mask = unsafe { GetLogicalDrives() };
    for i in 0..26u8 {
        if (mask & (1u32 << i)) != 0 {
            let root = format!("{}:\\", (b'A' + i) as char);
            let root_w = to_wide_null(&root);
            let dtype = unsafe { GetDriveTypeW(root_w.as_ptr()) };
            if dtype == DRIVE_REMOVABLE_TYPE || dtype == DRIVE_FIXED_TYPE {
                roots.push(root);
            }
        }
    }
    roots
}

pub fn query_volume_bus_type(root_path: &str) -> Option<i32> {
    query_storage_bus_type(open_volume_for_query(root_path)?.0)
}

/// Physical disk number and byte offset of a volume.
pub fn query_volume_disk_offset(root_path: &str) -> Option<(u32, u64)> {
    let (disk, offset, _) = query_first_disk_extent(open_volume_for_query(root_path)?.0)?;
    Some((disk, u64::try_from(offset).ok()?))
}

fn open_volume_for_query(root_path: &str) -> Option<OwnedHandle> {
    let trimmed = root_path.trim_end_matches(['\\', '/']);
    let dev_path = if trimmed.len() == 2 && trimmed.ends_with(':') {
        format!(r"\\.\{trimmed}")
    } else if !trimmed.is_empty() {
        trimmed.to_string()
    } else {
        return None;
    };
    let dev_w = to_wide_null(&dev_path);
    let dev_handle = unsafe {
        CreateFileW(
            dev_w.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            0,
            null_mut(),
        )
    };
    if dev_handle == INVALID_HANDLE_VALUE || dev_handle.is_null() {
        return None;
    }
    Some(OwnedHandle(dev_handle))
}

pub fn enumerate_log_roots() -> Vec<VolumeRoot> {
    let mut out = Vec::new();
    let mut mounted_guids = HashSet::new();
    for drv in enumerate_drive_roots() {
        let drv_w = to_wide_null(&drv);
        let drive_type = unsafe { GetDriveTypeW(drv_w.as_ptr()) };
        let mut vbuf = vec![0u16; 256];
        let ok = unsafe {
            GetVolumeNameForVolumeMountPointW(drv_w.as_ptr(), vbuf.as_mut_ptr(), vbuf.len() as u32)
        };
        if ok != 0 {
            mounted_guids.insert(from_wide_slice(&vbuf).to_ascii_uppercase());
        }
        let (label, fs) = query_volume_label_and_fs(&drv_w).unwrap_or_default();
        let bus_type = query_volume_bus_type(&drv);
        out.push(VolumeRoot {
            root_path: drv,
            volume_label: label,
            filesystem: fs,
            is_hidden: false,
            drive_type,
            bus_type,
        });
    }

    let _err_guard = unsafe { ErrorModeGuard(SetErrorMode(SEM_FAILCRITICALERRORS)) };
    let mut buf = vec![0u16; 1024];
    let handle = unsafe { FindFirstVolumeW(buf.as_mut_ptr(), buf.len() as u32) };
    if handle == INVALID_HANDLE_VALUE || handle.is_null() {
        return out;
    }
    let _find_guard = OwnedVolumeFind(handle);

    loop {
        let vol = from_wide_slice(&buf);
        if !vol.is_empty() && !mounted_guids.contains(&vol.to_ascii_uppercase()) {
            let vol_w = to_wide_null(&vol);
            let dtype = unsafe { GetDriveTypeW(vol_w.as_ptr()) };
            if dtype == DRIVE_REMOVABLE_TYPE || dtype == DRIVE_FIXED_TYPE {
                if let Some((label, fs)) = query_volume_label_and_fs(&vol_w) {
                    if matches!(fs.to_ascii_uppercase().as_str(), "FAT32" | "FAT" | "EXFAT") {
                        let bus_type = query_volume_bus_type(&vol);
                        out.push(VolumeRoot {
                            root_path: vol,
                            volume_label: label,
                            filesystem: fs,
                            is_hidden: true,
                            drive_type: dtype,
                            bus_type,
                        });
                    }
                }
            }
        }
        if unsafe { FindNextVolumeW(handle, buf.as_mut_ptr(), buf.len() as u32) } == 0 {
            break;
        }
    }
    out
}

fn query_volume_label_and_fs(root_w: &[u16]) -> Option<(String, String)> {
    let mut lbl = vec![0u16; 256];
    let mut fs = vec![0u16; 64];
    let ok = unsafe {
        GetVolumeInformationW(
            root_w.as_ptr(),
            lbl.as_mut_ptr(),
            lbl.len() as u32,
            null_mut(),
            null_mut(),
            null_mut(),
            fs.as_mut_ptr(),
            fs.len() as u32,
        )
    };
    if ok == 0 {
        return None;
    }
    Some((from_wide_slice(&lbl), from_wide_slice(&fs)))
}

pub fn valid_nvidia_smi_tuning_args(args: &[&str]) -> bool {
    if !(args.len() == 3 || args.len() == 4) || args[0] != "-i" {
        return false;
    }
    let sel_ok = args[1].bytes().all(|b| b.is_ascii_digit())
        || crate::model::normalize_gpu_uuid(args[1]).is_some();
    if !sel_ok || args[1].is_empty() {
        return false;
    }
    if args.len() == 3 {
        return args[2] == "-rgc";
    }
    match args[2] {
        "-pl" => !args[3].is_empty() && args[3].bytes().all(|b| b.is_ascii_digit()),
        "-lgc" => {
            if let Some((a, b)) = args[3].split_once(',') {
                !a.is_empty()
                    && !b.is_empty()
                    && a.bytes().all(|c| c.is_ascii_digit())
                    && b.bytes().all(|c| c.is_ascii_digit())
            } else {
                false
            }
        }
        _ => false,
    }
}

pub fn run_elevated_nvidia_smi(args: &[&str]) -> Result<(), String> {
    if !valid_nvidia_smi_tuning_args(args) {
        return Err("Refusing invalid nvidia-smi tuning arguments.".to_string());
    }
    let exe = trusted_windows_exe("nvidia-smi.exe")
        .ok_or_else(|| "System32\\nvidia-smi.exe not found.".to_string())?;
    let param_str = args.join(" ");
    run_elevated_exe(&exe, &param_str, 20_000)?;
    Ok(())
}

pub fn run_elevated_exe(exe: &Path, params: &str, timeout_ms: u32) -> Result<u32, String> {
    let verb_w = to_wide_null("runas");
    let file_w = to_wide_null(&exe.to_string_lossy());
    let params_w = to_wide_null(params);

    let mut sei: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    sei.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI;
    sei.lpVerb = verb_w.as_ptr();
    sei.lpFile = file_w.as_ptr();
    sei.lpParameters = params_w.as_ptr();
    sei.nShow = 0;

    let ok = unsafe { ShellExecuteExW(&mut sei) };
    if ok == 0 {
        let err = unsafe { GetLastError() };
        if err == ERROR_CANCELLED_CODE {
            return Err("Administrator elevation (UAC) was cancelled.".to_string());
        }
        return Err(format!("ShellExecuteExW failed (WinError {err})."));
    }

    if sei.hProcess.is_null() {
        return Err("ShellExecuteExW returned no process handle.".to_string());
    }
    let _proc_guard = OwnedHandle(sei.hProcess);
    let wait = unsafe { WaitForSingleObject(sei.hProcess, timeout_ms) };
    if wait == 0x0000_0102 {
        return Err("Elevated process timed out.".to_string());
    }
    if wait != 0 {
        let err = unsafe { GetLastError() };
        return Err(format!("WaitForSingleObject failed (wait={wait}, WinError {err})."));
    }
    let mut exit_code = 1u32;
    let got_code = unsafe { GetExitCodeProcess(sei.hProcess, &mut exit_code) };
    if got_code == 0 {
        let err = unsafe { GetLastError() };
        return Err(format!("GetExitCodeProcess failed (WinError {err})."));
    }
    if exit_code != 0 {
        return Err(format!("Elevated command exited with code {exit_code}."));
    }
    Ok(exit_code)
}

pub fn run_command_with_timeout(
    cmd: &mut Command,
    timeout_ms: u64,
) -> Result<std::process::Output, String> {
    use std::io::Read;
    use std::process::Stdio;
    use std::thread;
    use std::time::{Duration, Instant};

    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed spawning process: {e}"))?;

    let mut out_pipe = child.stdout.take();
    let mut err_pipe = child.stderr.take();
    let out_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut p) = out_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });
    let err_thread = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(ref mut p) = err_pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    });

    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    // Detach reader threads so inherited descendant pipe handles cannot hang past timeout.
                    return Err(format!("Process timed out after {} ms.", timeout_ms));
                }
                thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("Failed waiting for process: {e}"));
            }
        }
    };

    let stdout = out_thread.join().unwrap_or_default();
    let stderr = err_thread.join().unwrap_or_default();
    Ok(std::process::Output {
        status,
        stdout,
        stderr,
    })
}

fn reg_open_read(root: HKEY, subkey: &str) -> Option<OwnedRegKey> {
    let sub_w = to_wide_null(subkey);
    let mut handle: HKEY = null_mut();
    let rc = unsafe { RegOpenKeyExW(root, sub_w.as_ptr(), 0, KEY_READ, &mut handle) };
    if rc == 0 && !handle.is_null() {
        Some(OwnedRegKey(handle))
    } else {
        None
    }
}

fn reg_enum_subkeys(root: HKEY, subkey: &str) -> Vec<String> {
    let Some(key) = reg_open_read(root, subkey) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut idx = 0u32;
    let mut name_buf = vec![0u16; 256];
    loop {
        let mut len = name_buf.len() as u32;
        let rc = unsafe {
            RegEnumKeyExW(
                key.0,
                idx,
                name_buf.as_mut_ptr(),
                &mut len,
                null_mut(),
                null_mut(),
                null_mut(),
                null_mut(),
            )
        };
        if rc == ERROR_NO_MORE_ITEMS || rc != 0 {
            break;
        }
        out.push(String::from_utf16_lossy(&name_buf[..len as usize]));
        idx += 1;
    }
    out
}

fn reg_first_subkey(root: HKEY, subkey: &str) -> Option<String> {
    reg_enum_subkeys(root, subkey).into_iter().next()
}

fn reg_read_dword(root: HKEY, subkey: &str, value_name: &str) -> Option<u32> {
    let key = reg_open_read(root, subkey)?;
    let name_w = to_wide_null(value_name);
    let mut typ = 0u32;
    let mut val = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let rc = unsafe {
        RegQueryValueExW(
            key.0,
            name_w.as_ptr(),
            null_mut(),
            &mut typ,
            &mut val as *mut u32 as *mut u8,
            &mut size,
        )
    };
    if rc == 0 && typ == REG_DWORD && size == 4 {
        Some(val)
    } else {
        None
    }
}

fn reg_read_sz(root: HKEY, subkey: &str, value_name: &str) -> Option<String> {
    let key = reg_open_read(root, subkey)?;
    let name_w = to_wide_null(value_name);
    let mut typ = 0u32;
    let mut bytes = 0u32;
    let rc = unsafe {
        RegQueryValueExW(
            key.0,
            name_w.as_ptr(),
            null_mut(),
            &mut typ,
            null_mut(),
            &mut bytes,
        )
    };
    if rc != 0 || bytes == 0 || typ != REG_SZ {
        return None;
    }
    let mut buf = vec![0u16; (bytes as usize / 2) + 2];
    let mut buf_bytes = (buf.len() * 2) as u32;
    let rc2 = unsafe {
        RegQueryValueExW(
            key.0,
            name_w.as_ptr(),
            null_mut(),
            &mut typ,
            buf.as_mut_ptr() as *mut u8,
            &mut buf_bytes,
        )
    };
    if rc2 == 0 {
        Some(from_wide_slice(&buf))
    } else {
        None
    }
}

fn reg_read_binary(root: HKEY, subkey: &str, value_name: &str) -> Option<Vec<u8>> {
    let key = reg_open_read(root, subkey)?;
    let name_w = to_wide_null(value_name);
    let mut typ = 0u32;
    let mut bytes = 0u32;
    let rc = unsafe {
        RegQueryValueExW(
            key.0,
            name_w.as_ptr(),
            null_mut(),
            &mut typ,
            null_mut(),
            &mut bytes,
        )
    };
    if rc != 0 || bytes == 0 || typ != REG_BINARY {
        return None;
    }
    let mut buf = vec![0u8; bytes as usize];
    let rc2 = unsafe {
        RegQueryValueExW(
            key.0,
            name_w.as_ptr(),
            null_mut(),
            &mut typ,
            buf.as_mut_ptr(),
            &mut bytes,
        )
    };
    if rc2 == 0 {
        buf.truncate(bytes as usize);
        Some(buf)
    } else {
        None
    }
}

pub fn get_os_ui_language() -> &'static str {
    let primary = unsafe { GetUserDefaultUILanguage() } & 0x03FF;
    match primary {
        0x04 => "zh",
        0x07 => "de",
        _ => "en",
    }
}

pub fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let mut raw_ptr: *mut u16 = null_mut();
        let hr = SHGetKnownFolderPath(id, 0, null_mut(), &mut raw_ptr);
        if hr < 0 || raw_ptr.is_null() {
            return None;
        }
        let mut len = 0usize;
        while *raw_ptr.add(len) != 0 && len < 32768 {
            len += 1;
        }
        let path = String::from_utf16_lossy(std::slice::from_raw_parts(raw_ptr, len));
        CoTaskMemFree(raw_ptr as *const c_void);
        (!path.is_empty()).then(|| PathBuf::from(path))
    }
}

pub fn get_desktop_dir() -> Option<PathBuf> {
    known_folder(&FOLDERID_Desktop).or_else(|| {
        std::env::var("USERPROFILE")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|p| PathBuf::from(p).join("Desktop"))
    })
}

pub fn reg_read_hklm_dword(subkey: &str, value_name: &str) -> Option<u32> {
    reg_read_dword(HKEY_LOCAL_MACHINE, subkey, value_name)
}

/// True when HKLM\<subkey> exists and can be opened for reading. Never creates it.
pub fn reg_hklm_key_exists(subkey: &str) -> bool {
    reg_open_read(HKEY_LOCAL_MACHINE, subkey).is_some()
}

pub fn reg_read_hklm_sz(subkey: &str, value_name: &str) -> Option<String> {
    reg_read_sz(HKEY_LOCAL_MACHINE, subkey, value_name)
}

pub fn reg_write_hklm_dword(subkey: &str, value_name: &str, value: u32) -> Result<(), String> {
    let bytes = value.to_le_bytes();
    let sub_w = to_wide_null(subkey);
    let mut handle: HKEY = null_mut();
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            sub_w.as_ptr(),
            0,
            null(),
            REG_OPTION_NON_VOLATILE,
            KEY_READ | KEY_SET_VALUE,
            null(),
            &mut handle,
            null_mut(),
        )
    };
    if rc != 0 || handle.is_null() {
        return Err(format!("Failed to open registry key HKLM\\{subkey} (WinError {rc})."));
    }
    let _key = OwnedRegKey(handle);
    let name_w = to_wide_null(value_name);
    let wrc = unsafe { RegSetValueExW(handle, name_w.as_ptr(), 0, REG_DWORD, bytes.as_ptr(), bytes.len() as u32) };
    if wrc != 0 {
        return Err(format!(
            "Failed to write HKLM\\{subkey}\\{value_name} (WinError {wrc})."
        ));
    }
    Ok(())
}

pub fn reg_delete_hklm_value(subkey: &str, value_name: &str) -> Result<bool, String> {
    let sub_w = to_wide_null(subkey);
    let mut handle: HKEY = null_mut();
    let rc = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, sub_w.as_ptr(), 0, KEY_SET_VALUE, &mut handle) };
    if rc == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    if rc != 0 || handle.is_null() {
        return Err(format!("Failed to open registry key HKLM\\{subkey} (WinError {rc})."));
    }
    let _key = OwnedRegKey(handle);
    let name_w = to_wide_null(value_name);
    let drc = unsafe { RegDeleteValueW(handle, name_w.as_ptr()) };
    if drc == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    if drc != 0 {
        return Err(format!(
            "Failed to delete HKLM\\{subkey}\\{value_name} (WinError {drc})."
        ));
    }
    Ok(true)
}

#[derive(Debug, Clone, Serialize)]
pub struct UsbTargetInfo {
    pub letter: String,
    pub root: String,
    pub label: String,
    pub filesystem: String,
    pub read_only: bool,
    pub total_bytes: u64,
    pub partition_bytes: u64,
    pub free_bytes: u64,
    pub bus_type: i32,
    pub disk_number: Option<u32>,
    pub identity: String,
}

pub fn system_drive_letter() -> Option<char> {
    let dir = system_directory()?;
    let ch = dir.to_string_lossy().chars().next()?;
    if ch.is_ascii_alphabetic() {
        Some(ch.to_ascii_uppercase())
    } else {
        None
    }
}

pub fn parse_drive_letter(input: &str) -> Result<char, String> {
    let trimmed = input.trim();
    let stripped = trimmed.trim_end_matches([':', '\\', '/']);
    if stripped.len() != 1 {
        return Err("Enter a single USB drive letter (e.g. E:).".to_string());
    }
    let ch = stripped.chars().next().unwrap();
    if !ch.is_ascii_alphabetic() {
        return Err("Enter a valid USB drive letter (e.g. E:).".to_string());
    }
    Ok(ch.to_ascii_uppercase())
}

pub fn query_free_bytes(root_path: &str) -> Option<u64> {
    let mut root = root_path.trim().to_string();
    if root.is_empty() {
        return None;
    }
    if !root.ends_with('\\') && !root.ends_with('/') {
        root.push('\\');
    }
    let root_w = to_wide_null(&root);
    let mut free_avail = 0u64;
    let mut total_bytes = 0u64;
    let mut total_free = 0u64;
    let ok = unsafe {
        GetDiskFreeSpaceExW(
            root_w.as_ptr(),
            &mut free_avail,
            &mut total_bytes,
            &mut total_free,
        )
    };
    if ok != 0 {
        Some(free_avail)
    } else {
        None
    }
}

pub fn query_usb_target(drive: &str) -> Result<UsbTargetInfo, String> {
    let letter_ch = parse_drive_letter(drive)?;
    if Some(letter_ch) == system_drive_letter() {
        return Err(format!(
            "Refusing system drive {letter_ch}: as USB deployment target."
        ));
    }
    let root = format!("{letter_ch}:\\");
    let root_w = to_wide_null(&root);
    let dtype = unsafe { GetDriveTypeW(root_w.as_ptr()) };
    if dtype != DRIVE_REMOVABLE_TYPE && dtype != DRIVE_FIXED_TYPE {
        return Err(format!(
            "Drive {letter_ch}: is not a local removable or fixed disk (DriveType={dtype})."
        ));
    }

    let dev_path = format!(r"\\.\{letter_ch}:");
    let dev_w = to_wide_null(&dev_path);
    let dev_handle = unsafe {
        CreateFileW(
            dev_w.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            0,
            null_mut(),
        )
    };
    if dev_handle == INVALID_HANDLE_VALUE || dev_handle.is_null() {
        let err = unsafe { GetLastError() };
        return Err(format!("Cannot inspect volume {letter_ch}: (WinError {err})."));
    }
    let _dev_guard = OwnedHandle(dev_handle);

    let bus_type = query_storage_bus_type(dev_handle).ok_or_else(|| {
        format!("Could not verify storage BusType for drive {letter_ch}:.")
    })?;
    if bus_type != BusTypeUsb {
        return Err(format!(
            "Drive {letter_ch}: is not on a USB bus (BusType={bus_type}). Internal disks are blocked."
        ));
    }

    // Disk numbers and drive letters can both be reused after a hot swap.
    let mut volume = [0u16; 64];
    let volume_id = if unsafe {
        GetVolumeNameForVolumeMountPointW(root_w.as_ptr(), volume.as_mut_ptr(), volume.len() as u32)
    } != 0 {
        from_wide_slice(&volume).to_ascii_lowercase()
    } else {
        String::new()
    };
    let extent = query_first_disk_extent(dev_handle);
    let (disk_number, partition_bytes, identity) = match extent {
        Some((disk_num, offset, length)) => (
            Some(disk_num),
            u64::try_from(length).unwrap_or(0),
            format!("disk-{disk_num}|{offset}|{length}|{volume_id}"),
        ),
        None => (None, 0, format!("usb-letter-{letter_ch}")),
    };

    let mut lbl = vec![0u16; 256];
    let mut fs_buf = vec![0u16; 64];
    let mut flags = 0u32;
    let info_ok = unsafe {
        GetVolumeInformationW(
            root_w.as_ptr(),
            lbl.as_mut_ptr(),
            lbl.len() as u32,
            null_mut(),
            null_mut(),
            &mut flags,
            fs_buf.as_mut_ptr(),
            fs_buf.len() as u32,
        )
    };
    let (label, filesystem, read_only) = if info_ok != 0 {
        (
            from_wide_slice(&lbl),
            from_wide_slice(&fs_buf),
            (flags & FILE_READ_ONLY_VOLUME_FLAG) != 0,
        )
    } else {
        (String::new(), String::from("RAW/Unformatted"), false)
    };

    if read_only {
        return Err(format!("USB drive {letter_ch}: is write-protected (read-only)."));
    }

    let mut free_avail = 0u64;
    let mut total_bytes = 0u64;
    let mut total_free = 0u64;
    unsafe {
        let _ = GetDiskFreeSpaceExW(
            root_w.as_ptr(),
            &mut free_avail,
            &mut total_bytes,
            &mut total_free,
        );
    }

    Ok(UsbTargetInfo {
        letter: format!("{letter_ch}:"),
        root,
        label,
        filesystem,
        read_only,
        total_bytes,
        partition_bytes,
        free_bytes: free_avail,
        bus_type,
        disk_number,
        identity,
    })
}

pub fn enumerate_usb_targets() -> Vec<UsbTargetInfo> {
    let mut out = Vec::new();
    for root in enumerate_drive_roots() {
        let drive = root.trim_end_matches('\\');
        if let Ok(info) = query_usb_target(drive) {
            out.push(info);
        }
    }
    out
}

fn query_storage_bus_type(handle: HANDLE) -> Option<i32> {
    let mut query: STORAGE_PROPERTY_QUERY = unsafe { std::mem::zeroed() };
    query.PropertyId = StorageDeviceProperty;
    query.QueryType = PropertyStandardQuery;
    #[repr(C, align(8))]
    struct AlignedBuf([u8; 1024]);
    let mut out_buf = AlignedBuf([0u8; 1024]);
    let mut returned = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_STORAGE_QUERY_PROPERTY,
            &query as *const _ as *const c_void,
            std::mem::size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            out_buf.0.as_mut_ptr() as *mut c_void,
            out_buf.0.len() as u32,
            &mut returned,
            null_mut(),
        )
    };
    if ok == 0 || (returned as usize) < std::mem::size_of::<STORAGE_DEVICE_DESCRIPTOR>() {
        return None;
    }
    let desc = unsafe { std::ptr::read_unaligned(out_buf.0.as_ptr() as *const STORAGE_DEVICE_DESCRIPTOR) };
    Some(desc.BusType)
}

fn query_first_disk_extent(handle: HANDLE) -> Option<(u32, i64, i64)> {
    let mut extents: VOLUME_DISK_EXTENTS = unsafe { std::mem::zeroed() };
    let mut returned = 0u32;
    let ok = unsafe {
        DeviceIoControl(
            handle,
            IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS_CODE,
            null(),
            0,
            &mut extents as *mut _ as *mut c_void,
            std::mem::size_of::<VOLUME_DISK_EXTENTS>() as u32,
            &mut returned,
            null_mut(),
        )
    };
    if ok == 0 || extents.NumberOfDiskExtents == 0 {
        return None;
    }
    let first = extents.Extents[0];
    Some((first.DiskNumber, first.StartingOffset, first.ExtentLength))
}

pub struct SystemEnvPrivilege {
    token: HANDLE,
    previous: TOKEN_PRIVILEGES,
    previous_len: u32,
}

impl SystemEnvPrivilege {
    pub fn acquire() -> Result<Self, String> {
        unsafe {
            let mut token: HANDLE = null_mut();
            if OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
                &mut token,
            ) == 0
            {
                let err = GetLastError();
                return Err(format!("OpenProcessToken failed (WinError {err})."));
            }
            let priv_name = to_wide_null("SeSystemEnvironmentPrivilege");
            let mut luid = LUID {
                LowPart: 0,
                HighPart: 0,
            };
            if LookupPrivilegeValueW(null(), priv_name.as_ptr(), &mut luid) == 0 {
                let err = GetLastError();
                CloseHandle(token);
                return Err(format!("LookupPrivilegeValueW failed (WinError {err})."));
            }
            let new_priv = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES {
                    Luid: luid,
                    Attributes: SE_PRIVILEGE_ENABLED,
                }],
            };
            let mut prev_priv = TOKEN_PRIVILEGES {
                PrivilegeCount: 0,
                Privileges: [LUID_AND_ATTRIBUTES {
                    Luid: LUID {
                        LowPart: 0,
                        HighPart: 0,
                    },
                    Attributes: 0,
                }],
            };
            let mut prev_len = 0u32;
            let adjusted = AdjustTokenPrivileges(
                token,
                0,
                &new_priv,
                std::mem::size_of::<TOKEN_PRIVILEGES>() as u32,
                &mut prev_priv,
                &mut prev_len,
            );
            let adj_err = GetLastError();
            if adjusted == 0 || adj_err == ERROR_NOT_ALL_ASSIGNED || adj_err != 0 {
                CloseHandle(token);
                return Err(format!(
                    "SeSystemEnvironmentPrivilege unavailable (run as Administrator; WinError {adj_err})."
                ));
            }
            Ok(Self {
                token,
                previous: prev_priv,
                previous_len: prev_len,
            })
        }
    }
}

impl Drop for SystemEnvPrivilege {
    fn drop(&mut self) {
        unsafe {
            if self.previous_len > 0 && self.previous.PrivilegeCount > 0 {
                AdjustTokenPrivileges(self.token, 0, &self.previous, 0, null_mut(), null_mut());
            }
            CloseHandle(self.token);
        }
    }
}

pub fn read_efi_variable(
    _priv: &SystemEnvPrivilege,
    guid: &str,
    name: &str,
) -> Result<Option<(Vec<u8>, u32)>, String> {
    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
    let name_w = to_wide_null(name);
    let guid_w = to_wide_null(guid);
    let mut attrs = 0u32;
    for cap in [4096usize, 65536usize, 262144usize] {
        let mut buf = vec![0u8; cap];
        let read = unsafe {
            GetFirmwareEnvironmentVariableExW(
                name_w.as_ptr(),
                guid_w.as_ptr(),
                buf.as_mut_ptr() as *mut c_void,
                buf.len() as u32,
                &mut attrs,
            )
        };
        if read > 0 {
            buf.truncate(read as usize);
            return Ok(Some((buf, attrs)));
        }
        let err = unsafe { GetLastError() };
        if err == ERROR_ENVVAR_NOT_FOUND {
            return Ok(None);
        }
        if err == ERROR_INSUFFICIENT_BUFFER && cap < 262144 {
            continue;
        }
        return Err(format!(
            "GetFirmwareEnvironmentVariableExW('{name}') failed (WinError {err})."
        ));
    }
    unreachable!()
}

pub fn secure_boot_db_contains_cert(db_bytes: &[u8], cert_der: &[u8]) -> bool {
    if cert_der.is_empty() || db_bytes.len() < cert_der.len() {
        return false;
    }
    db_bytes.windows(cert_der.len()).any(|w| w == cert_der)
}

/// Checks whether AdaUnlock_SecureBoot.cer (DER) is present in UEFI Secure Boot `db`.
/// Returns `None` when `db` cannot be read (non-elevated or firmware error).
pub fn check_adaunlock_cert_in_secure_boot_db(priv_guard: &SystemEnvPrivilege) -> Option<bool> {
    match read_efi_variable(priv_guard, EFI_IMAGE_SECURITY_DATABASE_GUID, "db") {
        Ok(Some((bytes, _))) => Some(secure_boot_db_contains_cert(
            &bytes,
            ADAUNLOCK_SECURE_BOOT_CERT_DER,
        )),
        Ok(None) => Some(false),
        Err(_) => None,
    }
}

pub fn parse_efi_boot_current(data: &[u8]) -> Option<u16> {
    if data.len() < 2 {
        return None;
    }
    Some(u16::from_le_bytes([data[0], data[1]]))
}

pub fn parse_efi_u16_list(data: &[u8]) -> Vec<u16> {
    data.chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect()
}

pub fn parse_efi_load_option(data: &[u8]) -> Option<EfiLoadOption> {
    if data.len() < 8 {
        return None;
    }
    let attributes = u32::from_le_bytes(data[0..4].try_into().ok()?);
    let file_path_list_len = u16::from_le_bytes(data[4..6].try_into().ok()?) as usize;

    let mut offset = 6usize;
    let mut desc_units = Vec::new();
    let mut found_nul = false;
    while offset + 1 < data.len() {
        let cu = u16::from_le_bytes([data[offset], data[offset + 1]]);
        offset += 2;
        if cu == 0 {
            found_nul = true;
            break;
        }
        desc_units.push(cu);
    }
    if !found_nul {
        return None;
    }
    let description = String::from_utf16_lossy(&desc_units);

    let dp_end = offset.saturating_add(file_path_list_len).min(data.len());
    let mut file_path = String::new();
    let mut dp = offset;
    while dp + 4 <= dp_end {
        let node_type = data[dp];
        let node_subtype = data[dp + 1];
        let node_len = u16::from_le_bytes([data[dp + 2], data[dp + 3]]) as usize;
        if node_len < 4 || dp + node_len > dp_end || node_type == 0x7f {
            break;
        }
        if node_type == 4 && node_subtype == 4 && node_len > 4 {
            let mut units = Vec::with_capacity((node_len - 4) / 2);
            let mut p = dp + 4;
            while p + 1 < dp + node_len {
                let cu = u16::from_le_bytes([data[p], data[p + 1]]);
                if cu == 0 {
                    break;
                }
                units.push(cu);
                p += 2;
            }
            file_path.push_str(&String::from_utf16_lossy(&units));
        }
        dp += node_len;
    }

    Some(EfiLoadOption {
        attributes,
        description,
        file_path,
    })
}

pub fn read_boot_current_with_priv(priv_guard: &SystemEnvPrivilege) -> UefiBootCurrentInfo {
    let raw = match read_efi_variable(priv_guard, EFI_GLOBAL_VARIABLE_GUID, "BootCurrent") {
        Ok(Some((bytes, _))) => bytes,
        Ok(None) => {
            return UefiBootCurrentInfo {
                status: "not_present".to_string(),
                boot_current_id: None,
                entry_name: None,
                description: None,
                file_path: None,
                error: None,
            };
        }
        Err(err) => {
            return UefiBootCurrentInfo {
                status: "read_error".to_string(),
                boot_current_id: None,
                entry_name: None,
                description: None,
                file_path: None,
                error: Some(err),
            };
        }
    };

    let Some(id) = parse_efi_boot_current(&raw) else {
        return UefiBootCurrentInfo {
            status: "read_error".to_string(),
            boot_current_id: None,
            entry_name: None,
            description: None,
            file_path: None,
            error: Some(format!("Unexpected BootCurrent size: {} byte(s).", raw.len())),
        };
    };

    let entry_name = format!("Boot{id:04X}");
    match read_efi_variable(priv_guard, EFI_GLOBAL_VARIABLE_GUID, &entry_name) {
        Ok(Some((opt_bytes, _))) => match parse_efi_load_option(&opt_bytes) {
            Some(opt) => UefiBootCurrentInfo {
                status: "ok".to_string(),
                boot_current_id: Some(id),
                entry_name: Some(entry_name),
                description: Some(opt.description),
                file_path: if opt.file_path.is_empty() {
                    None
                } else {
                    Some(opt.file_path)
                },
                error: None,
            },
            None => UefiBootCurrentInfo {
                status: "ok".to_string(),
                boot_current_id: Some(id),
                entry_name: Some(entry_name),
                description: None,
                file_path: None,
                error: Some("Failed to parse EFI_LOAD_OPTION payload.".to_string()),
            },
        },
        Ok(None) => UefiBootCurrentInfo {
            status: "ok".to_string(),
            boot_current_id: Some(id),
            entry_name: Some(entry_name.clone()),
            description: None,
            file_path: None,
            error: Some(format!("{entry_name} variable is not present.")),
        },
        Err(err) => UefiBootCurrentInfo {
            status: "ok".to_string(),
            boot_current_id: Some(id),
            entry_name: Some(entry_name),
            description: None,
            file_path: None,
            error: Some(err),
        },
    }
}

pub fn write_efi_variable(
    _priv: &SystemEnvPrivilege,
    guid: &str,
    name: &str,
    attrs: u32,
    data: &[u8],
) -> Result<(), String> {
    let name_w = to_wide_null(name);
    let guid_w = to_wide_null(guid);
    let ptr = if data.is_empty() {
        null()
    } else {
        data.as_ptr() as *const c_void
    };
    let ok = unsafe {
        SetFirmwareEnvironmentVariableExW(
            name_w.as_ptr(),
            guid_w.as_ptr(),
            ptr,
            data.len() as u32,
            attrs,
        )
    };
    if ok == 0 {
        let err = unsafe { GetLastError() };
        return Err(format!(
            "SetFirmwareEnvironmentVariableExW('{name}') failed (WinError {err})."
        ));
    }
    Ok(())
}

pub fn delete_efi_variable(
    priv_guard: &SystemEnvPrivilege,
    guid: &str,
    name: &str,
    attrs: u32,
) -> Result<(), String> {
    write_efi_variable(priv_guard, guid, name, attrs, &[])
}

pub struct MountedEspGuard {
    mountvol_exe: PathBuf,
    drive: String,
}

impl MountedEspGuard {
    pub fn root_path(&self) -> String {
        format!("{}\\", self.drive)
    }
}

impl Drop for MountedEspGuard {
    fn drop(&mut self) {
        let _ = Command::new(&self.mountvol_exe)
            .args([&self.drive, "/D"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }
}

pub fn find_unused_drive_letter() -> Option<String> {
    let mask = unsafe { GetLogicalDrives() };
    if mask == 0 {
        return None;
    }
    for ch in (b'M'..=b'Z').rev() {
        let bit = 1u32 << (ch - b'A');
        if (mask & bit) == 0 {
            return Some(format!("{}:", ch as char));
        }
    }
    None
}

pub fn mount_windows_esp() -> Result<MountedEspGuard, String> {
    if !is_elevated() {
        return Err("Mounting the protected Windows ESP requires Administrator privileges.".into());
    }
    let drive = find_unused_drive_letter().ok_or_else(|| {
        "No free drive letter (Z..M) available to temporarily mount the Windows ESP.".to_string()
    })?;
    let mountvol = trusted_windows_exe("mountvol.exe")
        .ok_or_else(|| "System32\\mountvol.exe not found.".to_string())?;
    let out = Command::new(&mountvol)
        .args([&drive, "/S"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to invoke mountvol.exe /S: {e}"))?;
    if !out.status.success() {
        return Err("mountvol.exe failed to mount the Windows ESP.".to_string());
    }
    Ok(MountedEspGuard {
        mountvol_exe: mountvol,
        drive,
    })
}

pub fn encode_utf16le_base64(script: &str) -> String {
    let mut bytes = Vec::with_capacity(script.len() * 2);
    for unit in script.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    base64_encode(&bytes)
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub fn run_powershell_encoded_with_env(
    script: &str,
    extra_env: &[(&str, &str)],
) -> Result<String, String> {
    let ps = trusted_windows_exe(r"WindowsPowerShell\v1.0\powershell.exe")
        .unwrap_or_else(|| PathBuf::from("powershell.exe"));
    let encoded = encode_utf16le_base64(script);
    let mut cmd = Command::new(&ps);
    cmd.args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded]);
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd
        .output()
        .map_err(|e| format!("Failed to invoke powershell.exe: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if !out.status.success() {
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(if detail.is_empty() {
            format!("PowerShell exited with code {:?}", out.status.code())
        } else {
            detail
        });
    }
    Ok(stdout)
}

pub fn run_powershell_encoded(script: &str) -> Result<String, String> {
    run_powershell_encoded_with_env(script, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_event_time_becomes_unix_time() {
        let xml = "<TimeCreated SystemTime='2026-12-15T16:28:30.5Z'/>";
        let t = parse_event_xml_utc(xml).unwrap();
        assert_eq!(unix_from_utc(&t), 1_797_352_110.0);
        let leap = parse_event_xml_utc("SystemTime='2024-02-29T00:00:00Z'").unwrap();
        assert_eq!(unix_from_utc(&leap), 1_709_164_800.0);
        assert!(parse_event_xml_utc("SystemTime='broken'").is_none());
    }

    #[test]
    fn fast_boot_is_read_from_the_newest_start_only() {
        let event = |load: &str| {
            format!(
                "<Event><System><EventID>30</EventID><TimeCreated SystemTime='2026-12-18T19:51:09.0528175Z'/></System>\
                 <EventData><Data Name='ResetEndStart'>0</Data><Data Name='LoadOSImageStart'>{load}</Data>\
                 <Data Name='StartOSImageStart'>17282</Data></EventData></Event>"
            )
        };
        let boot = unix_from_utc(&parse_event_xml_utc(&event("0")).unwrap()) - 1.0;
        assert!(event_reports_fast_boot(&event("0"), boot));
        assert!(!event_reports_fast_boot(&event("17261"), boot));
        // The event belongs to an earlier start, or the value is missing.
        assert!(!event_reports_fast_boot(&event("0"), boot + 3_600.0));
        assert!(!event_reports_fast_boot(&event("0").replace("LoadOSImageStart", "Other"), boot));
        assert!(!event_reports_fast_boot(&event(""), boot));
        assert_eq!(parse_event_data_u64("<Data Name=\"A\">7</Data>", "A"), Some(7));
    }

    #[test]
    fn parses_kernel_boot_event_27() {
        let ev = |bt: &str| {
            format!(
                "<Event><System><EventID>27</EventID><TimeCreated SystemTime='2026-12-23T18:19:47.0000000Z'/></System>\
                 <EventData><Data Name='BootType'>{bt}</Data></EventData></Event>"
            )
        };
        let full = parse_kernel_boot_event(&ev("0")).unwrap();
        assert_eq!(full.boot_type, 0);
        let fast = parse_kernel_boot_event(&ev("1")).unwrap();
        assert_eq!(fast.boot_type, 1);
        assert!(fast.time_unix > 0.0);
        assert_eq!(parse_kernel_boot_event(&ev("")), None);
        assert_eq!(parse_kernel_boot_event(&ev("1").replace("BootType", "Other")), None);
    }

    #[test]
    fn validates_nvidia_smi_tuning_allowlist() {
        assert!(valid_nvidia_smi_tuning_args(&[
            "-i",
            "GPU-12345678-2222-3333-4444-123456789abc",
            "-pl",
            "450"
        ]));
        assert!(valid_nvidia_smi_tuning_args(&["-i", "0", "-lgc", "210,2445"]));
        assert!(valid_nvidia_smi_tuning_args(&["-i", "0", "-rgc"]));
        assert!(!valid_nvidia_smi_tuning_args(&["-i", "0;calc", "-pl", "450"]));
        assert!(!valid_nvidia_smi_tuning_args(&["-pl", "450"]));
        assert!(!valid_nvidia_smi_tuning_args(&["-i", "0", "-c", "1"]));
    }

    #[test]
    fn msi_boards_are_recognized_by_their_manufacturer() {
        assert!(is_msi_name("Micro-Star International Co., Ltd.") && is_msi_name(" MSI "));
        assert!(!is_msi_name("ASUSTeK COMPUTER INC.") && !is_msi_name("Microsoft Corporation"));
    }

    #[test]
    fn secure_boot_db_cert_matcher_detects_embedded_der() {
        let mut fake_db = vec![0xAAu8; 32];
        assert!(!secure_boot_db_contains_cert(&fake_db, ADAUNLOCK_SECURE_BOOT_CERT_DER));
        fake_db.extend_from_slice(ADAUNLOCK_SECURE_BOOT_CERT_DER);
        fake_db.extend_from_slice(&[0x55u8; 16]);
        assert!(secure_boot_db_contains_cert(&fake_db, ADAUNLOCK_SECURE_BOOT_CERT_DER));
        assert!(!secure_boot_db_contains_cert(&fake_db, &[]));
    }

    #[test]
    fn parses_live_or_sample_firmware_mode_and_boot_timestamp() {
        assert!(windows_boot_timestamp_unix().is_some());
        // The kernel writes its event some seconds after the start of the uptime, or long after it with Fast Startup.
        let kernel = |time_unix, boot_type| Some(KernelBootEvent { time_unix, boot_type });
        assert_eq!(last_start(Some(1_000.0), kernel(1_003.0, 0)), Some(1_003.0));
        assert_eq!(last_start(Some(1_000.0), kernel(90_000.0, 1)), Some(90_000.0));
        // An event from another start, or none at all.
        assert_eq!((last_start(Some(1_000.0), kernel(500.0, 0)), last_start(Some(1_000.0), None)), (Some(1_000.0), Some(1_000.0)));
        assert_eq!((last_start(None, kernel(500.0, 0)), last_start(None, None)), (Some(500.0), None));
        assert!(last_start_unix().zip(windows_boot_timestamp_unix()).is_some_and(|(start, uptime)| start > uptime - 11.0));

        assert_eq!(parse_pci_bus(r"@System32\drivers\pci.sys,#65536;PCI bus %1, device %2, function %3;(45,0,0)"), Some(45));
        for other in ["", "PCI bus 1, device 0, function 0", "x;(45,0)", "x;(a,0,0)", "x;(1,0,0"] {
            assert_eq!(parse_pci_bus(other), None, "{other}");
        }
    }

    #[test]
    fn parses_boot_current_u16_list_and_efi_load_option() {
        assert_eq!(parse_efi_boot_current(&[0x03, 0x00]), Some(0x0003));
        assert_eq!(parse_efi_boot_current(&[0x03]), None);
        assert_eq!(parse_efi_boot_current(&[]), None);
        assert_eq!(
            parse_efi_u16_list(&[0x01, 0x00, 0x05, 0x00, 0x02, 0x00]),
            vec![0x0001, 0x0005, 0x0002]
        );

        let desc_bytes: Vec<u8> = "Windows Boot Manager\0"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let file_utf16: Vec<u8> = "\\EFI\\Microsoft\\Boot\\bootmgfw.efi\0"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let mut dp = Vec::new();
        let node_len = (4 + file_utf16.len()) as u16;
        dp.push(0x04);
        dp.push(0x04);
        dp.extend_from_slice(&node_len.to_le_bytes());
        dp.extend_from_slice(&file_utf16);
        dp.extend_from_slice(&[0x7f, 0xff, 0x04, 0x00]); // End Entire Device Path

        let mut opt = Vec::new();
        opt.extend_from_slice(&1u32.to_le_bytes());
        opt.extend_from_slice(&(dp.len() as u16).to_le_bytes());
        opt.extend_from_slice(&desc_bytes);
        opt.extend_from_slice(&dp);

        let parsed = parse_efi_load_option(&opt).expect("valid EFI_LOAD_OPTION");
        assert_eq!(parsed.attributes, 1);
        assert_eq!(parsed.description, "Windows Boot Manager");
        assert_eq!(parsed.file_path, r"\EFI\Microsoft\Boot\bootmgfw.efi");

        // Truncated or missing NUL terminator should cleanly yield None
        assert_eq!(parse_efi_load_option(&opt[..7]), None);
        assert_eq!(
            parse_efi_load_option(&[1, 0, 0, 0, 0, 0, b'A', 0, b'B', 0]),
            None
        );
    }

    #[test]
    fn builds_and_filters_parent_root_port_targets() {
        let valid = build_parent_root_port_target(
            r"PCI\VEN_10DE&DEV_25E0&SUBSYS_3E8B17AA&REV_A1\4&1111&0&0008",
            "0001",
            r"PCI\VEN_1022&DEV_1633&SUBSYS_00000000&REV_00\3&2222&0&09",
            Some("pci"),
            Some("{4d36e97d-e325-11ce-bfc1-08002be10318}"),
            Some(r"{4d36e97d-e325-11ce-bfc1-08002be10318}\0023"),
            Some("PCI Express Root Port"),
        )
        .expect("valid PCIe Root Port target");
        assert_eq!(
            valid.root_port_enum_params_key,
            r"SYSTEM\CurrentControlSet\Enum\PCI\VEN_1022&DEV_1633&SUBSYS_00000000&REV_00\3&2222&0&09\Device Parameters"
        );
        assert_eq!(
            valid.root_port_class_key.as_deref(),
            Some(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e97d-e325-11ce-bfc1-08002be10318}\0023")
        );

        // Never touch ACPI root complex, USB controllers, or non-pci services
        assert!(build_parent_root_port_target(
            r"PCI\VEN_10DE&DEV_25E0\4&1",
            "0001",
            r"ACPI\PNP0A08\0",
            Some("pci"),
            Some(SYSTEM_BRIDGE_CLASS_GUID),
            None,
            None,
        )
        .is_none());
        assert!(build_parent_root_port_target(
            r"PCI\VEN_10DE&DEV_25E0\4&1",
            "0001",
            r"PCI\VEN_8086&DEV_461E\3&1",
            Some("USBXHCI"),
            Some("{36fc9e60-c465-11cf-8056-444553540000}"),
            None,
            None,
        )
        .is_none());

        // Indirect INF DeviceDesc strings are reduced to their readable text.
        let indirect = build_parent_root_port_target(
            r"PCI\VEN_10DE&DEV_2684\4&1",
            "0000",
            r"PCI\VEN_1022&DEV_1483&SUBSYS_7C351462&REV_00\3&11583659&0&19",
            Some("pci"),
            Some(SYSTEM_BRIDGE_CLASS_GUID),
            None,
            Some(r"@pci.inf,%pci\cc_0604&dt_4.devicedesc%;PCI Express Root Port"),
        )
        .expect("valid root port");
        assert_eq!(indirect.root_port_desc, "PCI Express Root Port");
        assert_eq!(clean_device_desc("  GPP Bridge  "), "GPP Bridge");
        assert_eq!(clean_device_desc("@pci.inf,%no-text%"), "");

        // struct { UINT32 version; UINT32 phase; UINT64 status; } in src/dxe_main.c
        let mut raw = Vec::new();
        raw.extend_from_slice(&1u32.to_le_bytes());
        raw.extend_from_slice(&7u32.to_le_bytes());
        raw.extend_from_slice(&0x8000_0000_0000_0003u64.to_le_bytes()); // EFI_UNSUPPORTED
        let rep = parse_dxe_boot_phase(&raw).expect("16 bytes");
        assert!(rep.present && rep.status == "present" && rep.error.is_none());
        assert_eq!((rep.version, rep.phase), (Some(1), Some(7)));
        assert_eq!(rep.efi_status, Some(0x8000_0000_0000_0003));
        assert!(parse_dxe_boot_phase(&raw[..15]).is_none());

        // Desktop + USB UPS: battery present but short-term, no lid -> not portable.
        assert!(!is_portable_power_caps(false, true, true));
        assert!(is_portable_power_caps(false, true, false));
        assert!(is_portable_power_caps(true, false, false));
        assert!(!is_portable_power_caps(false, false, false));

        assert_eq!(
            parse_system_power_status(1, 1, 98, 0),
            SystemPowerSourceInfo {
                ac_online: Some(true),
                battery_percent: Some(98),
                battery_saver: Some(false),
            }
        );
        assert_eq!(
            parse_system_power_status(0, 2, 64, 1),
            SystemPowerSourceInfo {
                ac_online: Some(false),
                battery_percent: Some(64),
                battery_saver: Some(true),
            }
        );
        assert_eq!(
            parse_system_power_status(1, 128, 255, 0),
            SystemPowerSourceInfo {
                ac_online: Some(true),
                battery_percent: None,
                battery_saver: Some(false),
            }
        );
        assert_eq!(
            parse_system_power_status(255, 255, 255, 0),
            SystemPowerSourceInfo {
                ac_online: None,
                battery_percent: None,
                battery_saver: None,
            }
        );

        for id in [0x1e90, 0x1e91, 0x1ed0, 0x1f10, 0x1f11, 0x1f14, 0x1f50, 0x1f51, 0x24a0, 0x24dd, 0x24e0] {
            assert!(is_mobile_gpu_device_id(id), "0x{id:04x}");
        }
        assert!(is_mobile_gpu_device_id(0x2420));
        assert!(is_mobile_gpu_device_id(0x2460));
        assert!(is_mobile_gpu_device_id(0x25ad));
        assert!(is_mobile_gpu_device_id(0x25a9) && is_mobile_gpu_device_id(0x25ac));
        assert!(is_mobile_gpu_device_id(0x25e0));
        assert!(is_mobile_gpu_device_id(0x2822));
        assert!(is_mobile_gpu_device_id(0x28a1));
        assert!(is_mobile_gpu_device_id(0x28e1));
        assert!(!is_mobile_gpu_device_id(0x2684));
        assert!(!is_mobile_gpu_device_id(0x2709));

        // ShadowFACS page ends at +0x400 with ShadowFADT at fc - 0x200 inside XSDT/RSDT.
        let mut xsdt = Vec::from(&b"XSDT"[..]);
        xsdt.resize(36, 0);
        xsdt.extend_from_slice(&(0xDC63_7200u64).to_le_bytes());
        assert!(xsdt_contains_shadow_fadt(&xsdt, 0xDC63_7400));
        // Shifted stock BIOS FACS (e.g. +0x40 = 0x8EB1D080) must never match.
        assert!(!xsdt_contains_shadow_fadt(&xsdt, 0x8EB1_D080));
        assert!(!xsdt_contains_shadow_fadt(&xsdt, 0x8EB1_D400));
        let mut rsdt = b"RSDT".to_vec();
        rsdt.resize(36, 0);
        rsdt.extend_from_slice(&0xDC63_7200u32.to_le_bytes());
        assert!(xsdt_contains_shadow_fadt(&rsdt, 0xDC63_7400));
        let mut other = b"FACP".to_vec();
        other.resize(44, 0);
        assert!(!xsdt_contains_shadow_fadt(&other, 0xDC63_7400));
        let mut low = b"XSDT".to_vec();
        low.resize(36, 0);
        low.extend_from_slice(&0x1200u64.to_le_bytes());
        assert!(!xsdt_contains_shadow_fadt(&low, 0x1400));
    }

    fn build_cm_power_bytes(
        pd_size: u32,
        current_state: u32,
        caps: u32,
        s_map: [u32; 7],
        deepest_wake: u32,
    ) -> Vec<u8> {
        let mut buf = Vec::with_capacity(56);
        buf.extend_from_slice(&pd_size.to_le_bytes());
        buf.extend_from_slice(&current_state.to_le_bytes());
        buf.extend_from_slice(&caps.to_le_bytes());
        buf.extend_from_slice(&10u32.to_le_bytes()); // PD_D1Latency
        buf.extend_from_slice(&20u32.to_le_bytes()); // PD_D2Latency
        buf.extend_from_slice(&30u32.to_le_bytes()); // PD_D3Latency
        for d in s_map {
            buf.extend_from_slice(&d.to_le_bytes());
        }
        buf.extend_from_slice(&deepest_wake.to_le_bytes());
        buf
    }

    #[test]
    fn parses_cm_power_data_and_handles_missing_buffers() {
        // S0->D0(1), S1->D2(3), S2->Unspecified(0), S3->D3(4), S4->D3(4), S5->D3(4)
        let bytes = build_cm_power_bytes(
            56,
            1,
            PDCAP_D0_SUPPORTED | PDCAP_D1_SUPPORTED | PDCAP_D2_SUPPORTED | PDCAP_D3_SUPPORTED | PDCAP_WAKE_FROM_D3_SUPPORTED,
            [0, 1, 3, 0, 4, 4, 4],
            4,
        );
        let parsed = parse_cm_power_data(&bytes).expect("valid 56-byte CM_POWER_DATA");
        assert_eq!(parsed.current_state, "D0");
        assert_eq!(parsed.supported_d_states, vec!["D0", "D1", "D2", "D3"]);
        assert!(parsed.wake_from_d3);
        assert_eq!(parsed.wake_states, vec!["D3"]);
        assert_eq!(parsed.deepest_system_wake, "S3");
        assert_eq!(
            parsed.mapping,
            DevicePowerMapping {
                s0: "D0".to_string(),
                s1: "D2".to_string(),
                s3: "D3".to_string(),
                s4: "D3".to_string(),
                s5: "D3".to_string(),
            }
        );
        assert_eq!(
            parsed.summary,
            "State=D0 Caps=[D0,D1,D2,D3] Wake=[D3] Map(S0=D0 S1=D2 S3=D3 S4=D3 S5=D3)"
        );

        // Device without WakeFromD3 (e.g. D0+D3 only, deepest wake Unspecified).
        let no_wake_bytes = build_cm_power_bytes(
            56,
            4,
            PDCAP_D0_SUPPORTED | PDCAP_D3_SUPPORTED,
            [0, 1, 4, 4, 4, 4, 0],
            0,
        );
        let no_wake = parse_cm_power_data(&no_wake_bytes).expect("valid no-wake CM_POWER_DATA");
        assert_eq!(no_wake.current_state, "D3");
        assert!(!no_wake.wake_from_d3);
        assert!(no_wake.wake_states.is_empty());
        assert_eq!(no_wake.deepest_system_wake, "Unspecified");
        assert_eq!(
            no_wake.summary,
            "State=D3 Caps=[D0,D3] Wake=[none] Map(S0=D0 S1=D3 S3=D3 S4=D3 S5=Unspecified)"
        );

        // Oversized buffer matching larger PD_Size succeeds cleanly.
        let mut extended = build_cm_power_bytes(72, 1, PDCAP_D0_SUPPORTED | PDCAP_D3_SUPPORTED, [0, 1, 4, 4, 4, 4, 4], 5);
        extended.resize(72, 0);
        assert_eq!(parse_cm_power_data(&extended).unwrap().deepest_system_wake, "S4");

        // Missing, truncated, or corrupt PD_Size buffers never panic and return None.
        assert!(parse_cm_power_data(&[]).is_none());
        assert!(parse_cm_power_data(&bytes[..55]).is_none());
        let bad_small_size = build_cm_power_bytes(52, 1, 0, [0; 7], 0);
        assert!(parse_cm_power_data(&bad_small_size).is_none());
        let bad_large_size = build_cm_power_bytes(64, 1, 0, [0; 7], 0);
        assert!(parse_cm_power_data(&bad_large_size).is_none());

        // Missing SPDRP_DEVICE_POWER_DATA degrades gracefully to "Unavailable".
        let missing_summary = GpuDevicePowerSummary {
            gpu_driver_subkey: "0000".to_string(),
            gpu_label: "RTX 3070".to_string(),
            pci_device_id: Some(0x2484),
            gpu_instance_id: r"PCI\VEN_10DE&DEV_2484\0".to_string(),
            gpu_power: None,
            root_port_instance_id: Some(r"PCI\VEN_8086&DEV_A308\0".to_string()),
            root_port_desc: None,
            root_port_power: None,
        };
        assert_eq!(missing_summary.gpu_display_name(), "RTX 3070 (0x2484)");
        assert_eq!(missing_summary.root_port_display_name(), "PCI Express Root Port");
        assert_eq!(missing_summary.gpu_power_text(), "Unavailable");
        assert_eq!(missing_summary.root_port_power_text(), "Unavailable");
    }

    #[test]
    fn filter_present_display_adapters_drops_stale_registry_entries() {
        let mk = |subkey: &str, name: &str, id: u16| DisplayAdapterInfo {
            subkey: subkey.to_string(),
            driver_desc: name.to_string(),
            matching_device_id: Some(format!("pci\\ven_10de&dev_{id:04x}")),
            pci_device_id: Some(id),
            arch_family: Some("Ampere".to_string()),
            known_label: Some(name.to_string()),
            enable_gpu_firmware: None,
            rm_disable_rtd3: None,
        };
        let dup = vec![
            mk("0000", "NVIDIA GeForce RTX 3060", 0x2504),
            mk("0001", "NVIDIA GeForce RTX 3060", 0x2504),
        ];

        // Issue #96: only subkey 0001 is physically present; stale 0000 is filtered out.
        let one: HashSet<String> = ["0001".to_string()].into_iter().collect();
        let filtered = filter_present_display_adapters(dup.clone(), Some(&one));
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].subkey, "0001");

        // Real dual-GPU rig: both subkeys are present and kept.
        let both: HashSet<String> = ["0000".to_string(), "0001".to_string()].into_iter().collect();
        assert_eq!(filter_present_display_adapters(dup.clone(), Some(&both)).len(), 2);

        // Unavailable cfgmgr32, empty present set, or disjoint set keep the unfiltered list as fallback.
        assert_eq!(filter_present_display_adapters(dup.clone(), None).len(), 2);
        let empty = HashSet::new();
        assert_eq!(filter_present_display_adapters(dup.clone(), Some(&empty)).len(), 2);
        let other: HashSet<String> = ["0009".to_string()].into_iter().collect();
        assert_eq!(filter_present_display_adapters(dup, Some(&other)).len(), 2);
    }
}
