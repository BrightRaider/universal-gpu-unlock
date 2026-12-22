use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let src_dir = manifest_dir.parent().expect("src/ parent");
    let repo_dir = src_dir.parent().expect("repo root parent");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));

    let version_path = src_dir.join("version.h");
    let ids_path = src_dir.join("gpu_device_ids.h");
    let profile_path = src_dir.join("profile.c");
    let deploy_common_path = repo_dir.join("tools").join("Deploy-UsbCommon.ps1");

    println!("cargo:rerun-if-changed={}", version_path.display());
    println!("cargo:rerun-if-changed={}", ids_path.display());
    println!("cargo:rerun-if-changed={}", profile_path.display());
    println!("cargo:rerun-if-changed={}", deploy_common_path.display());

    // 1. Parse src/version.h
    let version_txt = fs::read_to_string(&version_path).expect("read src/version.h");
    let ver_str = parse_c_define_str(&version_txt, "GU_VERSION_STRING")
        .expect("GU_VERSION_STRING in src/version.h");
    let ver_tag = parse_c_define_str(&version_txt, "GU_VERSION_TAG")
        .expect("GU_VERSION_TAG in src/version.h");
    println!("cargo:rustc-env=GU_VERSION_STRING={ver_str}");
    println!("cargo:rustc-env=GU_VERSION_TAG={ver_tag}");

    // 2. Parse src/gpu_device_ids.h -> generated_ids.rs
    let ids_txt = fs::read_to_string(&ids_path).expect("read src/gpu_device_ids.h");
    let generated_ids = generate_device_ids(&ids_txt);
    fs::write(out_dir.join("generated_ids.rs"), generated_ids).expect("write generated_ids.rs");

    // 3. Parse src/profile.c + tools/Deploy-UsbCommon.ps1 -> generated_assets.rs
    let profile_txt = fs::read_to_string(&profile_path).expect("read src/profile.c");
    let deploy_txt =
        fs::read_to_string(&deploy_common_path).expect("read tools/Deploy-UsbCommon.ps1");
    let mut generated_assets = generate_assets_manifest(&profile_txt);
    generated_assets.push_str(&generate_usb_tool_files(&deploy_txt));
    fs::write(out_dir.join("generated_assets.rs"), generated_assets)
        .expect("write generated_assets.rs");

    // 4. Icon and version of gpu-unlock.exe
    embed_resources(&repo_dir.join("tools").join("brightraider.ico"), &ver_str, &out_dir);
}

/// Needs rc.exe of the Windows SDK, which is there wherever the MSVC linker is. Without it the
/// program works the same and only shows the default icon.
fn embed_resources(icon: &Path, version: &str, out_dir: &Path) {
    println!("cargo:rerun-if-changed={}", icon.display());
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=rc.exe not found: gpu-unlock.exe gets no icon.");
        return;
    };
    let numbers = version.replace('.', ",");
    let icon_path = icon.display().to_string().replace('\\', "/");
    let script = format!(
        r#"1 ICON "{icon_path}"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILETYPE 1
{{
  BLOCK "StringFileInfo"
  {{
    BLOCK "040904B0"
    {{
      VALUE "CompanyName", "BrightRaider"
      VALUE "FileDescription", "Universal GPU Unlock"
      VALUE "FileVersion", "{version}"
      VALUE "LegalCopyright", "GPL-2.0-only"
      VALUE "OriginalFilename", "gpu-unlock.exe"
      VALUE "ProductName", "Universal GPU Unlock"
      VALUE "ProductVersion", "{version}"
    }}
  }}
  BLOCK "VarFileInfo"
  {{
    VALUE "Translation", 0x409, 1200
  }}
}}
"#
    );
    let (rc_file, res_file) = (out_dir.join("app.rc"), out_dir.join("app.res"));
    fs::write(&rc_file, script).expect("write app.rc");
    let status = Command::new(rc_exe)
        .args(["/nologo", "/fo"])
        .arg(&res_file)
        .arg(&rc_file)
        .status()
        .expect("run rc.exe");
    assert!(status.success(), "rc.exe failed");
    println!("cargo:rustc-link-arg-bins={}", res_file.display());
}

/// The newest rc.exe of the installed Windows SDKs.
fn find_rc_exe() -> Option<PathBuf> {
    let kits = PathBuf::from(env::var_os("ProgramFiles(x86)")?).join("Windows Kits/10/bin");
    let mut found: Vec<PathBuf> = fs::read_dir(kits)
        .ok()?
        .flatten()
        .map(|entry| entry.path().join("x64/rc.exe"))
        .filter(|path| path.is_file())
        .collect();
    found.sort();
    found.pop()
}

fn parse_c_define_str(src: &str, name: &str) -> Option<String> {
    for line in src.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("#define") {
            let rest = rest.trim_start();
            if let Some(after_name) = rest.strip_prefix(name) {
                let val_part = after_name.trim_start();
                if let Some(start) = val_part.find('"') {
                    let after_q = &val_part[start + 1..];
                    if let Some(end) = after_q.find('"') {
                        return Some(after_q[..end].to_string());
                    }
                }
            }
        }
    }
    None
}

fn generate_device_ids(src: &str) -> String {
    let mut current_arch: Option<&'static str> = None;
    let mut entries: Vec<(u16, &'static str, String)> = Vec::new();

    for raw_line in src.lines() {
        let line = raw_line.trim();
        if line.starts_with("#define GU_ADA_DEVICE_IDS") {
            current_arch = Some("Ada");
        } else if line.starts_with("#define GU_AMPERE_DEVICE_IDS") {
            current_arch = Some("Ampere");
        } else if line.starts_with("#define GU_TURING_DEVICE_IDS") {
            current_arch = Some("Turing");
        }

        let Some(arch) = current_arch else {
            continue;
        };

        let comment = extract_c_comment(line).unwrap_or_else(|| format!("NVIDIA {arch} GPU"));
        let mut search = line;
        while let Some(pos) = search.find("X(0x") {
            let after = &search[pos + 4..];
            let hex_len = after
                .bytes()
                .take_while(|b| b.is_ascii_hexdigit())
                .count();
            if hex_len > 0 {
                if let Ok(id) = u16::from_str_radix(&after[..hex_len], 16) {
                    entries.push((id, arch, comment.clone()));
                }
            }
            search = &after[hex_len..];
        }

        if !line.ends_with('\\') && !line.starts_with("#define") && !line.is_empty() {
            current_arch = None;
        }
    }

    assert!(
        entries.len() >= 50,
        "Unexpectedly low GPU device count parsed from gpu_device_ids.h: {}",
        entries.len()
    );

    let mut out = String::new();
    out.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]\n");
    out.push_str("pub enum GpuArch {\n    Ada,\n    Ampere,\n    Turing,\n}\n\n");
    out.push_str("impl GpuArch {\n");
    out.push_str("    pub const fn as_str(self) -> &'static str {\n");
    out.push_str("        match self {\n");
    out.push_str("            Self::Ada => \"Ada\",\n");
    out.push_str("            Self::Ampere => \"Ampere\",\n");
    out.push_str("            Self::Turing => \"Turing\",\n");
    out.push_str("        }\n    }\n}\n\n");
    out.push_str("#[derive(Debug, Clone, Copy)]\n");
    out.push_str("pub struct KnownGpuDevice {\n");
    out.push_str("    pub device_id: u16,\n");
    out.push_str("    pub arch: GpuArch,\n");
    out.push_str("    pub label: &'static str,\n");
    out.push_str("}\n\n");
    out.push_str("pub const KNOWN_GPU_DEVICES: &[KnownGpuDevice] = &[\n");
    for (id, arch, label) in &entries {
        let esc = label.replace('\\', "\\\\").replace('"', "\\\"");
        out.push_str(&format!(
            "    KnownGpuDevice {{ device_id: 0x{id:04x}, arch: GpuArch::{arch}, label: \"{esc}\" }},\n"
        ));
    }
    out.push_str("];\n\n");
    out.push_str("pub fn lookup_gpu_device(device_id: u16) -> Option<&'static KnownGpuDevice> {\n");
    out.push_str("    KNOWN_GPU_DEVICES.iter().find(|d| d.device_id == device_id)\n");
    out.push_str("}\n");
    out
}

fn extract_c_comment(line: &str) -> Option<String> {
    let start = line.find("/*")?;
    let rest = &line[start + 2..];
    let end = rest.find("*/")?;
    let body = rest[..end].trim();
    if body.is_empty() {
        None
    } else {
        Some(body.to_string())
    }
}

fn generate_assets_manifest(src: &str) -> String {
    let mut assets: Vec<(String, String, String, u64)> = Vec::new();
    for raw_line in src.lines() {
        let line = raw_line.trim();
        let Some(start_l) = line.find("{L\"\\\\") else {
            continue;
        };
        let rest = &line[start_l + 5..];
        let Some(end_path) = rest.find('"') else {
            continue;
        };
        let win_rel = rest[..end_path].replace("\\\\", "\\");

        let mut parts = Vec::new();
        let mut cursor = &rest[end_path + 1..];
        for _ in 0..2 {
            let Some(q1) = cursor.find('"') else { break };
            let after_q1 = &cursor[q1 + 1..];
            let Some(q2) = after_q1.find('"') else { break };
            parts.push(after_q1[..q2].to_string());
            cursor = &after_q1[q2 + 1..];
        }
        if parts.len() != 2 {
            continue;
        }
        let logical_name = parts[0].clone();
        let sha256 = parts[1].clone();
        if sha256.len() != 64 || !sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let num_str: String = cursor
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit())
            .collect();
        let Ok(bytes) = num_str.parse::<u64>() else {
            continue;
        };
        assets.push((win_rel, logical_name, sha256, bytes));
    }

    assert_eq!(
        assets.len(),
        16,
        "Expected 16 asset entries in src/profile.c, found {}",
        assets.len()
    );

    let mut out = String::new();
    out.push_str("#[allow(dead_code)]\n");
    out.push_str("#[derive(Debug, Clone, Copy)]\n");
    out.push_str("pub struct FirmwareAssetSpec {\n");
    out.push_str("    pub relative_path: &'static str,\n");
    out.push_str("    pub logical_name: &'static str,\n");
    out.push_str("    pub sha256: &'static str,\n");
    out.push_str("    pub size_bytes: u64,\n");
    out.push_str("}\n\n");
    out.push_str("#[allow(dead_code)]\n");
    out.push_str("pub const FIRMWARE_ASSETS: &[FirmwareAssetSpec] = &[\n");
    for (rel, name, sha, size) in &assets {
        let rel_esc = rel.replace('\\', "\\\\");
        out.push_str(&format!(
            "    FirmwareAssetSpec {{ relative_path: \"{rel_esc}\", logical_name: \"{name}\", sha256: \"{sha}\", size_bytes: {size} }},\n"
        ));
    }
    out.push_str("];\n");
    out
}

fn generate_usb_tool_files(src: &str) -> String {
    let mut tools: Vec<String> = Vec::new();
    let mut in_fn = false;
    for raw_line in src.lines() {
        let trimmed = raw_line.trim();
        if trimmed.starts_with("function Get-GuUsbToolFiles") {
            in_fn = true;
            continue;
        }
        if in_fn {
            if trimmed == ")" {
                break;
            }
            if let Some(q1) = trimmed.find('\'') {
                let rest = &trimmed[q1 + 1..];
                if let Some(q2) = rest.find('\'') {
                    let name = rest[..q2].trim();
                    if !name.is_empty() {
                        tools.push(name.to_string());
                    }
                }
            }
        }
    }
    assert!(
        tools.len() >= 10,
        "Expected >= 10 entries in Get-GuUsbToolFiles, found {}",
        tools.len()
    );
    let mut out = String::new();
    out.push_str("\n#[allow(dead_code)]\n");
    out.push_str("pub const USB_TOOL_FILES: &[&str] = &[\n");
    for t in &tools {
        out.push_str(&format!("    \"{t}\",\n"));
    }
    out.push_str("];\n");
    out
}
