//! Which drives can give up space and what is on a USB stick. Only reads, works without administrator rights.
use crate::internal_boot::GptPartition;
use crate::win32::{self, UsbTargetInfo};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    BusTypeAta, BusTypeMmc, BusTypeNvme, BusTypeRAID, BusTypeSCM, BusTypeSas, BusTypeSata, BusTypeScsi, BusTypeUfs,
    CreateFileW, GetDiskFreeSpaceExW, GetDriveTypeW, GetVolumeInformationW, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows_sys::Win32::System::Ioctl::{
    DISK_GEOMETRY_EX, DRIVE_LAYOUT_INFORMATION_EX, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_DISK_GET_DRIVE_LAYOUT_EX,
    IOCTL_DISK_GET_PARTITION_INFO_EX, PARTITION_INFORMATION_EX, PARTITION_STYLE_GPT, PARTITION_STYLE_MBR,
};
use windows_sys::Win32::System::IO::DeviceIoControl;

const EFI_SYSTEM: u128 = 0xc12a7328_f81f_11d2_ba4b_00a0c93ec93b;
const BASIC_DATA: u128 = 0xebd0a0a2_b9e5_4433_87c0_68b6b72699c7;
const RESERVED: u128 = 0xe3c9e316_0b5c_4db8_817d_f92df00215ae;
const GIB: u64 = 1 << 30;

#[derive(Debug, Clone, PartialEq)]
pub struct InternalDrive {
    pub letter: char,
    pub label: String,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StickDisk {
    pub total_bytes: u64,
    /// Partitions that can hold files of the user.
    pub data_partitions: usize,
    /// Drive letters of the same disk.
    pub letters: Vec<String>,
    /// More like an external hard drive than like a stick.
    pub looks_external: bool,
}

struct Device(HANDLE);

impl Drop for Device {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

impl Device {
    fn open(path: &str) -> Option<Device> {
        let path = win32::to_wide_null(path);
        let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
        let handle = unsafe { CreateFileW(path.as_ptr(), 0, share, null(), OPEN_EXISTING, 0, null_mut()) };
        (handle != INVALID_HANDLE_VALUE && !handle.is_null()).then_some(Device(handle))
    }

    /// Asks the driver into `out`. Returns how many bytes it has written.
    fn ask(&self, code: u32, out: &mut [u64]) -> Option<usize> {
        let mut got = 0u32;
        let size = std::mem::size_of_val(out) as u32;
        let ok = unsafe { DeviceIoControl(self.0, code, null(), 0, out.as_mut_ptr() as *mut c_void, size, &mut got, null_mut()) };
        (ok != 0).then_some(got as usize)
    }
}

fn guid(g: &windows_sys::core::GUID) -> u128 {
    let mut low = 0u64;
    for b in g.data4 {
        low = (low << 8) | b as u64;
    }
    ((g.data1 as u128) << 96) | ((g.data2 as u128) << 80) | ((g.data3 as u128) << 64) | low as u128
}

/// The kind of a partition on a GPT disk. `device` has no backslash at the end.
fn gpt_type(device: &str) -> Option<u128> {
    gpt_info(device).map(|info| guid(unsafe { &info.Anonymous.Gpt.PartitionType }))
}

fn gpt_info(device: &str) -> Option<PARTITION_INFORMATION_EX> {
    let mut buffer = [0u64; 32];
    let got = Device::open(device)?.ask(IOCTL_DISK_GET_PARTITION_INFO_EX, &mut buffer)?;
    if got < std::mem::size_of::<PARTITION_INFORMATION_EX>() {
        return None;
    }
    let info = unsafe { *(buffer.as_ptr() as *const PARTITION_INFORMATION_EX) };
    (info.PartitionStyle == PARTITION_STYLE_GPT).then_some(info)
}

/// `X:\` or `\\?\Volume{...}\` as the name of a device.
fn device_of(root: &str) -> String {
    match root.trim_end_matches('\\') {
        drive if drive.len() == 2 => format!(r"\\.\{drive}"),
        volume => volume.to_string(),
    }
}

/// Where Windows says that a volume is: the offset in bytes and the values for a boot entry.
pub fn gpt_place(root: &str, disk: u32) -> Option<(u64, GptPartition)> {
    let info = gpt_info(&device_of(root))?;
    let mut buffer = [0u64; 64];
    Device::open(&format!(r"\\.\PhysicalDrive{disk}"))?.ask(IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &mut buffer)?;
    let sector = unsafe { (*(buffer.as_ptr() as *const DISK_GEOMETRY_EX)).Geometry.BytesPerSector } as u64;
    place(u64::try_from(info.StartingOffset).ok()?, u64::try_from(info.PartitionLength).ok()?, info.PartitionNumber, sector, unsafe { &info.Anonymous.Gpt.PartitionId })
}

fn place(offset: u64, bytes: u64, number: u32, sector: u64, id: &windows_sys::core::GUID) -> Option<(u64, GptPartition)> {
    if !matches!(sector, 512 | 4096) || offset % sector != 0 || bytes % sector != 0 {
        return None;
    }
    // On the disk the first three parts are little endian.
    let mut guid = [0u8; 16];
    guid[..4].copy_from_slice(&id.data1.to_le_bytes());
    guid[4..6].copy_from_slice(&id.data2.to_le_bytes());
    guid[6..8].copy_from_slice(&id.data3.to_le_bytes());
    guid[8..].copy_from_slice(&id.data4);
    Some((offset, GptPartition { number, first_lba: offset / sector, sectors: bytes / sector, guid }))
}

/// A normal data partition on a GPT disk.
fn is_basic_gpt(letter: char) -> bool {
    gpt_type(&format!(r"\\.\{letter}:")) == Some(BASIC_DATA)
}

/// The boot partition of Windows: the only EFI system partition on the disk of the Windows drive.
/// Returns its root and the free bytes.
pub fn windows_boot_partition() -> Option<(String, u64)> {
    let disk = |root: &str| win32::query_volume_disk_offset(root).map(|(disk, _)| disk);
    let windows = disk(&format!("{}:\\", win32::system_drive_letter()?))?;
    let mut found = win32::enumerate_log_roots().into_iter().filter(|v| {
        v.filesystem.eq_ignore_ascii_case("FAT32")
            && v.drive_type == win32::DRIVE_FIXED_TYPE
            && v.bus_type.is_some_and(|bus| bus != win32::BUS_TYPE_USB)
            && disk(&v.root_path) == Some(windows)
            && gpt_type(&device_of(&v.root_path)) == Some(EFI_SYSTEM)
    });
    let (Some(only), None) = (found.next(), found.next()) else { return None };
    let free = win32::query_free_bytes(&only.root_path)?;
    Some((only.root_path, free))
}

/// Drives that can give up 512 MB, the best one first. The same rules as New-GuUnlockPartition in disk.ps1.
pub fn drives_with_space() -> Vec<InternalDrive> {
    let internal = [BusTypeScsi, BusTypeAta, BusTypeRAID, BusTypeSas, BusTypeSata, BusTypeMmc, BusTypeNvme, BusTypeSCM, BusTypeUfs];
    let mut found = Vec::new();
    for root in win32::enumerate_drive_roots() {
        let Some(letter) = root.chars().next().map(|c| c.to_ascii_uppercase()) else { continue };
        if !win32::query_volume_bus_type(&root).is_some_and(|bus| internal.contains(&bus)) || !is_basic_gpt(letter) {
            continue;
        }
        let wide = win32::to_wide_null(&root);
        let (mut label, mut system) = ([0u16; 256], [0u16; 64]);
        let (mut free, mut total) = (0u64, 0u64);
        let known = unsafe {
            GetDriveTypeW(wide.as_ptr()) == win32::DRIVE_FIXED_TYPE
                && GetVolumeInformationW(wide.as_ptr(), label.as_mut_ptr(), 256, null_mut(), null_mut(), null_mut(), system.as_mut_ptr(), 64) != 0
                && GetDiskFreeSpaceExW(wide.as_ptr(), null_mut(), &mut total, &mut free) != 0
        };
        if known && win32::from_wide_slice(&system) == "NTFS" && free >= GIB {
            found.push(InternalDrive { letter, label: win32::from_wide_slice(&label), free_bytes: free, total_bytes: total });
        }
    }
    sort_drives(&mut found, win32::system_drive_letter());
    found
}

/// The Windows drive comes last, otherwise the one with the most space first.
fn sort_drives(drives: &mut [InternalDrive], system: Option<char>) {
    drives.sort_by_key(|d| (Some(d.letter) == system, std::cmp::Reverse(d.free_bytes)));
}

/// Kind and size of the partitions of a disk: (GPT type or MBR type, bytes).
fn count_data_partitions(partitions: &[(Result<u128, u8>, i64)]) -> usize {
    let holds_files = |kind: &Result<u128, u8>, bytes: i64| match kind {
        Ok(gpt) => *gpt != 0 && *gpt != RESERVED,
        // 0 is an empty entry, 5 and 15 only contain other partitions.
        Err(0 | 5 | 15) => false,
        Err(_) => bytes >= 16 << 20,
    };
    partitions.iter().filter(|(kind, bytes)| holds_files(kind, *bytes)).count()
}

/// The whole disk of a stick. `all` are the sticks of this PC.
pub fn stick_disk(stick: &UsbTargetInfo, all: &[UsbTargetInfo]) -> Option<StickDisk> {
    let number = stick.disk_number?;
    let device = Device::open(&format!(r"\\.\PhysicalDrive{number}"))?;
    let mut buffer = vec![0u64; 4096];
    device.ask(IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &mut buffer)?;
    let total_bytes = unsafe { (*(buffer.as_ptr() as *const DISK_GEOMETRY_EX)).DiskSize } as u64;

    let got = device.ask(IOCTL_DISK_GET_DRIVE_LAYOUT_EX, &mut buffer)?;
    let layout = buffer.as_ptr() as *const DRIVE_LAYOUT_INFORMATION_EX;
    let entry = std::mem::size_of::<PARTITION_INFORMATION_EX>();
    let first = std::mem::offset_of!(DRIVE_LAYOUT_INFORMATION_EX, PartitionEntry);
    let count = (unsafe { (*layout).PartitionCount } as usize).min(got.saturating_sub(first) / entry);
    let partitions: Vec<_> = (0..count)
        .map(|i| unsafe {
            let p = &*((buffer.as_ptr() as *const u8).add(first + i * entry) as *const PARTITION_INFORMATION_EX);
            let kind = match p.PartitionStyle {
                PARTITION_STYLE_GPT => Ok(guid(&p.Anonymous.Gpt.PartitionType)),
                PARTITION_STYLE_MBR => Err(p.Anonymous.Mbr.PartitionType),
                _ => Err(0),
            };
            (kind, p.PartitionLength)
        })
        .collect();
    let root = win32::to_wide_null(&stick.root);
    let fixed = unsafe { GetDriveTypeW(root.as_ptr()) } == win32::DRIVE_FIXED_TYPE;
    Some(StickDisk {
        total_bytes,
        data_partitions: count_data_partitions(&partitions),
        letters: all.iter().filter(|s| s.disk_number == Some(number)).map(|s| s.letter.clone()).collect(),
        looks_external: fixed || total_bytes > 256 * GIB,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Issues #154 and #165: the boot entry must get exactly the bytes that are on the disk.
    #[test]
    fn a_place_from_windows_has_the_bytes_of_the_disk() {
        let id = windows_sys::core::GUID { data1: 0x0403_0201, data2: 0x0605, data3: 0x0807, data4: [9, 10, 11, 12, 13, 14, 15, 16] };
        for sector in [512u64, 4096] {
            let (offset, part) = place(8192 * sector, 512 << 20, 5, sector, &id).unwrap();
            assert_eq!(offset, 8192 * sector);
            let guid = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
            assert_eq!(part, GptPartition { number: 5, first_lba: 8192, sectors: (512 << 20) / sector, guid });
        }
        assert!(place(8192 * 512 + 1, 512, 5, 512, &id).is_none() && place(0, 512, 5, 0, &id).is_none() && place(0, 520, 5, 520, &id).is_none());
        assert_eq!((device_of("C:\\"), device_of(r"\\?\Volume{x}\")), (r"\\.\C:".to_string(), r"\\?\Volume{x}".to_string()));
    }

    /// Only reads: Windows and the partition table of this PC must say the same. Needs administrator rights.
    #[test]
    #[ignore]
    fn windows_and_the_partition_table_agree_on_this_pc() {
        let mut seen = 0;
        for root in win32::enumerate_log_roots().into_iter().map(|v| v.root_path) {
            let Some((disk, offset)) = win32::query_volume_disk_offset(&root) else { continue };
            let Some((at, part)) = gpt_place(&root, disk) else { continue };
            let mut raw = std::fs::File::open(format!(r"\\.\PhysicalDrive{disk}")).unwrap();
            let table = crate::internal_boot::find_gpt_partition(&mut raw, offset).unwrap();
            assert_eq!((at, part.first_lba, part.sectors, part.guid), (offset, table.first_lba, table.sectors, table.guid));
            println!("disk {disk}: number {} in the table, {} in Windows", table.number, part.number);
            seen += 1;
        }
        assert!(seen > 0);
    }

    #[test]
    fn the_windows_drive_is_the_last_choice() {
        let drive = |letter, free| InternalDrive { letter, label: String::new(), free_bytes: free * GIB, total_bytes: 1000 * GIB };
        let mut drives = vec![drive('C', 900), drive('D', 20), drive('E', 300)];
        sort_drives(&mut drives, Some('C'));
        assert_eq!(drives.iter().map(|d| d.letter).collect::<String>(), "EDC");
    }

    #[test]
    fn only_partitions_with_files_count() {
        let gb = GIB as i64;
        assert_eq!(count_data_partitions(&[(Err(7), 60 * gb), (Err(0), 0), (Err(0), 0)]), 1);
        assert_eq!(count_data_partitions(&[(Ok(RESERVED), 16 << 20), (Ok(BASIC_DATA), gb), (Ok(BASIC_DATA), 57 * gb)]), 2);
        // An unknown type may be Linux, so it counts too.
        assert_eq!(count_data_partitions(&[(Err(0x83), 20 * gb), (Err(12), 30 * gb), (Err(5), 9 * gb), (Err(0xef), 4 << 20)]), 2);
        let g = windows_sys::core::GUID::from_u128(BASIC_DATA);
        assert_eq!(guid(&g), BASIC_DATA);
    }
}
