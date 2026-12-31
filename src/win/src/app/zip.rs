//! Just enough ZIP: unpack the release and pack the logs.
use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::decompress_to_vec_with_limit;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
/// Far above a release (about 100 MB), so a broken file cannot fill the disk.
const MAX_TOTAL: usize = 1 << 30;

pub fn crc32(data: &[u8]) -> u32 {
    let table: Vec<u32> = (0..256u32)
        .map(|n| (0..8).fold(n, |c, _| if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }))
        .collect();
    !data.iter().fold(!0u32, |c, b| table[((c ^ *b as u32) & 0xff) as usize] ^ (c >> 8))
}

fn u16_at(data: &[u8], at: usize) -> Option<usize> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?) as usize)
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

/// The path inside the target folder. None if it would leave the folder.
fn safe_path(name: &str) -> Option<PathBuf> {
    let path = PathBuf::from(name.replace('/', "\\"));
    let fine = |c: Component| matches!(c, Component::Normal(part) if !part.to_string_lossy().contains(':'));
    (!name.is_empty() && path.components().all(fine)).then_some(path)
}

struct Entry {
    path: PathBuf,
    is_folder: bool,
    method: usize,
    crc: u32,
    packed: usize,
    size: usize,
    at: usize,
}

fn read_index(data: &[u8]) -> Option<Vec<Result<Entry, String>>> {
    let end = (0..=data.len().checked_sub(22)?).rev().take(65_557).find(|&at| u32_at(data, at) == Some(END))?;
    let (count, mut at) = (u16_at(data, end + 10)?, u32_at(data, end + 16)? as usize);
    let mut entries = Vec::new();
    for _ in 0..count {
        if u32_at(data, at)? != CENTRAL {
            return None;
        }
        let name_len = u16_at(data, at + 28)?;
        let name = String::from_utf8_lossy(data.get(at + 46..at + 46 + name_len)?).into_owned();
        let local = u32_at(data, at + 42)? as usize;
        if u32_at(data, local)? != LOCAL {
            return None;
        }
        entries.push(match safe_path(&name) {
            None => Err(format!("Unexpected path in the ZIP file: {name}")),
            Some(path) => Ok(Entry {
                path,
                is_folder: name.ends_with(['/', '\\']),
                method: u16_at(data, at + 10)?,
                crc: u32_at(data, at + 16)?,
                packed: u32_at(data, at + 20)? as usize,
                size: u32_at(data, at + 24)? as usize,
                at: local + 30 + u16_at(data, local + 26)? + u16_at(data, local + 28)?,
            }),
        });
        at += 46 + name_len + u16_at(data, at + 30)? + u16_at(data, at + 32)?;
    }
    Some(entries)
}

/// Unpacks into a new folder. All paths are checked before the first file is written.
#[cfg(test)]
pub fn unpack(data:&[u8],folder:&Path)->Result<(),String> {
    fs::create_dir(folder).map_err(|e|e.to_string())?;
    let result=unpack_into(data,folder);
    if result.is_err() {let _=fs::remove_dir_all(folder);}
    result
}

pub fn unpack_into(data: &[u8], folder: &Path) -> Result<(), String> {
    const BROKEN: &str = "The ZIP file is damaged.";
    let entries: Vec<Entry> = read_index(data).ok_or(BROKEN)?.into_iter().collect::<Result<_, _>>()?;
    if entries.iter().map(|e| e.size).sum::<usize>() > MAX_TOTAL {
        return Err("The ZIP file is unexpectedly large.".into());
    }
    for entry in entries {
        let target = folder.join(&entry.path);
        let failed = |e: std::io::Error| format!("{}: {e}", target.display());
        if entry.is_folder {
            fs::create_dir_all(&target).map_err(failed)?;
            continue;
        }
        let packed = data.get(entry.at..entry.at + entry.packed).ok_or(BROKEN)?;
        let content = match entry.method {
            0 => packed.to_vec(),
            8 => decompress_to_vec_with_limit(packed, entry.size).map_err(|_| BROKEN)?,
            _ => return Err(BROKEN.into()),
        };
        if content.len() != entry.size || crc32(&content) != entry.crc {
            return Err(BROKEN.into());
        }
        fs::create_dir_all(target.parent().unwrap_or(folder)).map_err(failed)?;
        // A name that comes twice is an error, not a silent overwrite.
        fs::File::create_new(&target).and_then(|mut f| f.write_all(&content)).map_err(failed)?;
    }
    Ok(())
}

pub fn pack(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut out, mut index) = (Vec::new(), Vec::new());
    for (name, content) in files {
        let packed = compress_to_vec(content, 6);
        // Version 2.0, UTF-8 names, deflate, 1 January 1980.
        let mut common = Vec::new();
        for v in [20u16, 0x0800, 8, 0, 0x21] {
            common.extend(v.to_le_bytes());
        }
        for v in [crc32(content), packed.len() as u32, content.len() as u32] {
            common.extend(v.to_le_bytes());
        }
        common.extend((name.len() as u16).to_le_bytes());
        common.extend([0, 0]);
        let at = out.len() as u32;
        out.extend(LOCAL.to_le_bytes());
        out.extend(&common);
        out.extend(name.as_bytes());
        out.extend(packed);
        index.extend(CENTRAL.to_le_bytes());
        index.extend(20u16.to_le_bytes());
        index.extend(&common);
        index.extend([0; 10]);
        index.extend(at.to_le_bytes());
        index.extend(name.as_bytes());
    }
    let (at, size, count) = (out.len() as u32, index.len() as u32, (files.len() as u16).to_le_bytes());
    out.extend(index);
    out.extend(END.to_le_bytes());
    out.extend([0; 4]);
    out.extend(count);
    out.extend(count);
    out.extend(size.to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend([0, 0]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("gu-zip-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_packed_file_comes_back_the_same() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        let files = vec![("RUN0001.TXT".to_string(), b"Universal ".repeat(500)), ("a/b.bin".into(), (0..=255).collect())];
        let zip = pack(&files);
        let folder = target("same");
        unpack(&zip, &folder).unwrap();
        for (name, content) in &files {
            assert_eq!(&fs::read(folder.join(name)).unwrap(), content);
        }
        assert!(unpack(&zip, &folder).is_err(), "never into an existing folder");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn bad_files_write_nothing_outside() {
        for name in ["../evil.txt", "a/../../evil.txt", "C:/evil.txt", "/evil.txt", "a.txt:stream", "..\\evil.txt"] {
            let folder = target("evil");
            assert!(unpack(&pack(&[("ok.txt".into(), vec![1]), (name.into(), vec![1])]), &folder).is_err(), "{name}");
            assert!(!folder.exists(), "{name}");
        }
        let mut zip = pack(&[("a.txt".into(), b"hello hello hello".to_vec())]);
        zip[36] ^= 0xff;
        let folder = target("damaged");
        assert!(unpack(&zip, &folder).is_err());
        let _ = fs::remove_dir_all(&folder);
        assert!(unpack(b"PK", &target("short")).is_err());
    }
}
