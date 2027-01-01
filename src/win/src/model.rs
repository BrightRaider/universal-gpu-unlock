use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

include!(concat!(env!("OUT_DIR"), "/generated_ids.rs"));
include!(concat!(env!("OUT_DIR"), "/generated_assets.rs"));

pub const VERSION_STRING: &str = env!("CARGO_PKG_VERSION");
pub const VERSION_TAG: &str = concat!("v", env!("CARGO_PKG_VERSION"));
pub const FIRMWARE_TAG: &str = env!("GU_FIRMWARE_TAG");

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AcpiConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub real_facs: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PowerLimitConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_index: Option<serde_json::Value>,
    #[serde(default)]
    pub reapply_on_wake: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_watts: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClockLockConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_index: Option<serde_json::Value>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub reapply_on_wake: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_mhz: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_mhz: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegDwordBackupEntry {
    pub key_path: String,
    pub value_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IdleGuardBackupConfig {
    #[serde(default)]
    pub active: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entries: Vec<RegDwordBackupEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ac_aspm: Option<u32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub schemes: std::collections::BTreeMap<String,u32>,
}

impl IdleGuardBackupConfig {
    pub fn is_empty(&self) -> bool {
        !self.active && self.entries.is_empty() && self.ac_aspm.is_none() && self.schemes.is_empty()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserConfig {
    #[serde(default)]
    pub ui: UiConfig,
    #[serde(default)]
    pub acpi: AcpiConfig,
    #[serde(default)]
    pub power_limit: PowerLimitConfig,
    #[serde(default)]
    pub clock_lock: ClockLockConfig,
    #[serde(default, skip_serializing_if = "IdleGuardBackupConfig::is_empty")]
    pub idle_guard_backup: IdleGuardBackupConfig,
    /// Hibernate in the Start menu, as it was before this tool changed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hibernate_backup: Option<RegDwordBackupEntry>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Shared display names. Firmware eligibility always comes from gpu_device_ids.h.
pub fn catalog_name(id:u16) -> Option<&'static str> {
    static CATALOG: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    let catalog = CATALOG.get_or_init(|| serde_json::from_str(include_str!("../../../docs/hardware.json")).expect("hardware catalog"));
    let hex = format!("{id:04x}");
    catalog["cards"].as_array()?.iter().find(|row| row[3].as_str().is_some_and(|ids|ids.split_whitespace().any(|s|s==hex)))?[0].as_str()
}

pub fn get_config_dir() -> PathBuf {
    if let Ok(local) = env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("UniversalGpuUnlock");
        }
    }
    if let Ok(profile) = env::var("USERPROFILE") {
        if !profile.trim().is_empty() {
            return PathBuf::from(profile)
                .join("AppData")
                .join("Local")
                .join("UniversalGpuUnlock");
        }
    }
    env::temp_dir().join("UniversalGpuUnlock")
}

pub fn load_user_config_from(dir: &Path) -> UserConfig {
    let path = dir.join("config.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return UserConfig::default();
    };
    serde_json::from_str::<UserConfig>(&raw).unwrap_or_default()
}

/// Loads `config.json` for a write path, quarantining corrupt JSON so the next
/// save starts cleanly without losing the unreadable file for diagnostics.
pub fn load_user_config_for_write(dir: &Path) -> UserConfig {
    let path = dir.join("config.json");
    let Ok(raw) = fs::read_to_string(&path) else {
        return UserConfig::default();
    };
    match serde_json::from_str::<UserConfig>(&raw) {
        Ok(cfg) => cfg,
        Err(_) => {
            let quarantine = dir.join(format!("config.corrupt.{}.json", std::process::id()));
            let _ = fs::rename(&path, &quarantine);
            UserConfig::default()
        }
    }
}

pub fn load_user_config() -> UserConfig {
    load_user_config_from(&get_config_dir())
}

pub fn save_user_config_to(dir: &Path, cfg: &UserConfig) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("create config dir failed: {e}"))?;
    let path = dir.join("config.json");
    let tmp = dir.join(format!("config.{}.tmp", std::process::id()));
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("serialize config failed: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("write temp config failed: {e}"))?;
    if let Err(e) = fs::rename(&tmp, &path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("replace config.json failed: {e}"));
    }
    Ok(path)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockCapTarget {
    Max(u32),
    Efficiency,
    Sweetspot,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClockPresets {
    pub efficiency_mhz: u32,
    pub sweetspot_mhz: u32,
    pub is_ada: bool,
}

pub fn snap_clock_mhz(
    target_mhz: u32,
    supported_clocks: &[u32],
    min_mhz: u32,
    max_mhz: u32,
) -> u32 {
    let lo = min_mhz.min(max_mhz);
    let hi = min_mhz.max(max_mhz);
    let clamped = target_mhz.clamp(lo, hi);
    if !supported_clocks.is_empty() {
        return *supported_clocks
            .iter()
            .min_by_key(|&&c| (c.abs_diff(clamped), c))
            .expect("non-empty clocks");
    }
    let step = 15u32;
    let rounded = ((clamped as f64 / step as f64).round() as u32) * step;
    rounded.clamp(lo, hi)
}

pub fn resolve_clock_cap_presets(
    gpu_name: &str,
    min_mhz: u32,
    max_mhz: u32,
    supported_clocks: &[u32],
) -> ClockPresets {
    let low = gpu_name.to_ascii_lowercase();
    let is_ada = [
        "rtx 40",
        "3050 a",
        "4090",
        "4080",
        "4070",
        "4060",
        "4050",
        "rtx 6000 ada",
        "rtx 5000 ada",
        "rtx 4000 ada",
        "l40",
    ]
    .iter()
    .any(|tok| low.contains(tok));

    // Universal VF-curve ratios across Turing, Ampere, and Ada (78% / 85%).
    // Ada clamps at the AD102-verified voltage/frequency knee (2300 / 2450 MHz)
    // so top bins keep 2295 / 2445 MHz while mid-range & laptop Ada scale smoothly.
    let base_eff = (max_mhz as f64 * 0.78).round() as u32;
    let base_sweet = (max_mhz as f64 * 0.85).round() as u32;
    let (eff_raw, sweet_raw) = if is_ada {
        (base_eff.min(2300), base_sweet.min(2450))
    } else {
        (base_eff, base_sweet)
    };

    let eff = snap_clock_mhz(eff_raw, supported_clocks, min_mhz, max_mhz);
    let mut sweet = snap_clock_mhz(sweet_raw, supported_clocks, min_mhz, max_mhz);
    if sweet < eff {
        sweet = eff;
    }
    ClockPresets {
        efficiency_mhz: eff,
        sweetspot_mhz: sweet,
        is_ada,
    }
}

pub fn decode_plm_mask(plm_val: u32) -> String {
    if (plm_val & 0xFFFF_0000) == 0xBADF_0000 {
        return "badf-pri (PRI error)".to_string();
    }
    let rmask = plm_val & 0x0F;
    let wmask = (plm_val >> 4) & 0x0F;
    match plm_val {
        0xFFFF_FFFF => "OPEN (L0-3 write)".to_string(),
        0xFFFF_FF8F => "STOCK-LOCK (L3-only write)".to_string(),
        0xFFFF_FFEF => "RELOCK-L0 (Host/L0 locked, L1-3 write)".to_string(),
        0xFFFF_FFCF => "DEEP-LOCK (L2-3 write only)".to_string(),
        _ if (wmask & 0x01) == 0 => format!("L0-LOCKED (R:0x{rmask:x} W:0x{wmask:x})"),
        _ => format!("CUSTOM (R:0x{rmask:x} W:0x{wmask:x})"),
    }
}

/// Cards without tensor cores. There is nothing to unlock on them, so support is not possible.
/// All chips before Volta, TU117 and TU116 (GTX 16, MX450, T400 to T1000), and the GTX 1650 with a TU106,
/// where they are switched off.
pub fn has_no_tensor_cores(name: &str, pci_device_id: Option<u16>) -> bool {
    match pci_device_id {
        Some(id) => id < 0x1D80 || id == 0x1F0A || (0x1F80..=0x1FFF).contains(&id) || (0x2180..=0x21FF).contains(&id),
        None => name.to_ascii_uppercase().contains("GTX"),
    }
}

pub fn is_gtx16_no_tensor(gpu_name: &str) -> bool {
    let low = gpu_name.to_ascii_lowercase();
    if low.contains("gtx") {
        if let Some(pos) = low.find("16") {
            let rest = &low[pos..];
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.len() == 4 {
                return true;
            }
        }
    }
    for tok in ["1630", "1650", "1660"] {
        if has_word_token(&low, tok) {
            return true;
        }
    }
    false
}

fn has_word_token(haystack: &str, token: &str) -> bool {
    let bytes = haystack.as_bytes();
    let tlen = token.len();
    let mut idx = 0usize;
    while let Some(found) = haystack[idx..].find(token) {
        let start = idx + found;
        let end = start + tlen;
        let left_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let right_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if left_ok && right_ok {
            return true;
        }
        idx = start + 1;
    }
    false
}

pub fn normalize_gpu_uuid(value: &str) -> Option<String> {
    let s = value.trim();
    let hex_part = if s.len() >= 4 && s[..4].eq_ignore_ascii_case("GPU-") {
        &s[4..]
    } else {
        s
    };
    let groups: Vec<&str> = hex_part.split('-').collect();
    if groups.len() != 5 {
        return None;
    }
    let expected = [8usize, 4, 4, 4, 12];
    for (g, len) in groups.iter().zip(expected.iter()) {
        if g.len() != *len || !g.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
    }
    Some(format!("GPU-{}", hex_part.to_ascii_lowercase()))
}

pub fn parse_pci_device_id(id_str: &str) -> Option<u16> {
    let low = id_str.to_ascii_lowercase();
    if !low.contains("ven_10de") {
        return None;
    }
    let pos = low.find("dev_")?;
    let hex = low.get(pos + 4..pos + 8)?;
    if hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        u16::from_str_radix(hex, 16).ok()
    } else {
        None
    }
}

pub fn config_gpu_matches_selector(
    saved: &Option<serde_json::Value>,
    index: u32,
    uuid: Option<&str>,
) -> bool {
    let Some(val) = saved else {
        return false;
    };
    match val {
        serde_json::Value::Number(n) => n.as_u64() == Some(index as u64),
        serde_json::Value::String(s) => {
            if let Ok(parsed) = s.trim().parse::<u32>() {
                return parsed == index;
            }
            match (normalize_gpu_uuid(s), uuid.and_then(normalize_gpu_uuid)) {
                (Some(a), Some(b)) => a == b,
                _ => false,
            }
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_device_ids_cover_ada_ampere_turing() {
        let rtx4090 = lookup_gpu_device(0x2684).expect("RTX 4090");
        assert_eq!(rtx4090.arch, GpuArch::Ada);

        let rtx4060 = lookup_gpu_device(0x2808).expect("RTX 4060 AD106");
        assert_eq!(rtx4060.arch, GpuArch::Ada);

        let rtx4060ti_ad104 = lookup_gpu_device(0x2788).expect("RTX 4060 Ti AD104 2788");
        assert_eq!(rtx4060ti_ad104.arch, GpuArch::Ada);
        assert!(rtx4060ti_ad104.label.contains("4060 Ti"));

        let rtx4070_ad103 = lookup_gpu_device(0x2709).expect("RTX 4070 AD103 2709");
        assert_eq!(rtx4070_ad103.arch, GpuArch::Ada);
        assert!(rtx4070_ad103.label.contains("4070"));

        let rtx3050_mob = lookup_gpu_device(0x25e2).expect("RTX 3050 Laptop");
        assert_eq!(rtx3050_mob.arch, GpuArch::Ampere);

        let rtx2050_mob = lookup_gpu_device(0x25ad).expect("RTX 2050 Laptop 25ad");
        assert_eq!(rtx2050_mob.arch, GpuArch::Ampere);
        assert!(rtx2050_mob.label.contains("2050"));

        let rtx3050ti_mob = lookup_gpu_device(0x25e0).expect("RTX 3050 Ti Laptop 25e0");
        assert_eq!(rtx3050ti_mob.arch, GpuArch::Ampere);
        assert!(rtx3050ti_mob.label.contains("3050 Ti"));

        // #156, #151 with #158, and #163
        for (id, name) in [(0x25a9, "RTX 2050"), (0x25ac, "RTX 3050 6GB Laptop"), (0x220d, "CMP 90HX"), (0x2207, "RTX 3070 Ti")] {
            let card = lookup_gpu_device(id).expect(name);
            assert!(card.arch == GpuArch::Ampere && card.label.contains(name), "{}", card.label);
        }

        // #139
        let gddr6x = lookup_gpu_device(0x24c9).expect("RTX 3060 Ti GDDR6X");
        assert_eq!(gddr6x.arch, GpuArch::Ampere);
        assert!(gddr6x.label.contains("3060 Ti"));

        let a = lookup_gpu_device(0x2822).expect("RTX 3050 A Laptop");
        assert_eq!(a.arch, GpuArch::Ada);
        assert!(a.label.contains("3050 A"));
        let rtx4050_mob = lookup_gpu_device(0x28a1).expect("RTX 4050 Laptop / Max-Q 28a1");
        assert_eq!(rtx4050_mob.arch, GpuArch::Ada);
        assert!(rtx4050_mob.label.contains("4050"));

        let rtx4050_mob2 = lookup_gpu_device(0x28e1).expect("RTX 4050 Laptop / Max-Q 28e1");
        assert_eq!(rtx4050_mob2.arch, GpuArch::Ada);
        assert!(rtx4050_mob2.label.contains("4050"));

        let rtx3080ti_mob_2420 = lookup_gpu_device(0x2420).expect("RTX 3080 Ti Laptop 2420");
        assert_eq!(rtx3080ti_mob_2420.arch, GpuArch::Ampere);
        assert!(rtx3080ti_mob_2420.label.contains("3080 Ti Laptop"));

        let rtx3080ti_mob = lookup_gpu_device(0x2460).expect("RTX 3080 Ti Laptop 2460");
        assert_eq!(rtx3080ti_mob.arch, GpuArch::Ampere);
        assert!(rtx3080ti_mob.label.contains("3080 Ti Laptop"));

        let rtx3080_mob = lookup_gpu_device(0x24dc).expect("RTX 3080 Laptop");
        assert_eq!(rtx3080_mob.arch, GpuArch::Ampere);

        let rtx2080ti = lookup_gpu_device(0x1e07).expect("RTX 2080 Ti");
        assert_eq!(rtx2080ti.arch, GpuArch::Turing);

        let rtx2070s_mob = lookup_gpu_device(0x1e91).expect("RTX 2070 SUPER Mobile / Max-Q");
        assert_eq!(rtx2070s_mob.arch, GpuArch::Turing);
        assert!(rtx2070s_mob.label.contains("2070 SUPER Mobile"));

        let rtx2060_mob = lookup_gpu_device(0x1f11).expect("RTX 2060 Mobile / Max-Q 1f11");
        assert_eq!(rtx2060_mob.arch, GpuArch::Turing);
        assert!(rtx2060_mob.label.contains("2060"));
        let rtx2070_maxq = lookup_gpu_device(0x1f14).expect("RTX 2070 Mobile / Max-Q Refresh 1f14");
        assert_eq!(rtx2070_maxq.arch, GpuArch::Turing);
        assert!(rtx2070_maxq.label.contains("2070"));
        for (id, arch) in [
            (0x1e90, GpuArch::Turing),
            (0x1ed0, GpuArch::Turing),
            (0x1f10, GpuArch::Turing),
            (0x1f50, GpuArch::Turing),
            (0x1f51, GpuArch::Turing),
            (0x24a0, GpuArch::Ampere),
            (0x24dd, GpuArch::Ampere),
        ] {
            assert_eq!(lookup_gpu_device(id).expect("missing laptop ID").arch, arch, "0x{id:04x}");
        }
        let rtx3070ti_mob = lookup_gpu_device(0x24e0).expect("RTX 3070 Ti Laptop 24e0");
        assert_eq!(rtx3070ti_mob.arch, GpuArch::Ampere);
        assert!(rtx3070ti_mob.label.contains("3070 Ti Laptop"));

        assert_eq!(FIRMWARE_ASSETS.len(), 16);
    }

    #[test]
    fn plm_decode_and_clock_presets_match_python_contract() {
        assert!(decode_plm_mask(0xFFFF_FFFF).contains("OPEN"));
        assert!(decode_plm_mask(0xFFFF_FF8F).contains("STOCK-LOCK"));
        assert!(decode_plm_mask(0xFFFF_FFEF).contains("RELOCK-L0"));
        assert!(decode_plm_mask(0xFFFF_FFCF).contains("DEEP-LOCK"));
        assert!(decode_plm_mask(0xBADF_1234).contains("badf-pri"));

        let clocks: Vec<u32> = (210..=3105).step_by(15).collect();
        assert_eq!(snap_clock_mhz(2300, &clocks, 210, 3105), 2295);
        assert_eq!(snap_clock_mhz(2450, &clocks, 210, 3105), 2445);
        assert_eq!(snap_clock_mhz(100, &clocks, 210, 3105), 210);
        assert_eq!(snap_clock_mhz(4000, &clocks, 210, 3105), 3105);

        let ada = resolve_clock_cap_presets("NVIDIA GeForce RTX 4090", 210, 3105, &clocks);
        assert!(ada.is_ada);
        assert_eq!(ada.efficiency_mhz, 2295);
        assert_eq!(ada.sweetspot_mhz, 2445);

        let ada_mid = resolve_clock_cap_presets("NVIDIA GeForce RTX 4060 Ti", 210, 2685, &clocks);
        assert!(ada_mid.is_ada);
        assert_eq!(ada_mid.efficiency_mhz, 2100);
        assert_eq!(ada_mid.sweetspot_mhz, 2280);

        let ada_mob = resolve_clock_cap_presets("NVIDIA GeForce RTX 4050 Laptop GPU", 210, 2355, &clocks);
        assert!(ada_mob.is_ada);
        assert!(resolve_clock_cap_presets("RTX 3050 A Laptop GPU", 210, 2355, &clocks).is_ada);
        assert!(!resolve_clock_cap_presets("RTX 3050 Laptop GPU", 210, 2355, &clocks).is_ada);
        assert_eq!(ada_mob.efficiency_mhz, 1830);
        assert_eq!(ada_mob.sweetspot_mhz, 1995);

        let amp_mid = resolve_clock_cap_presets("NVIDIA GeForce RTX 3070", 210, 2025, &clocks);
        assert!(!amp_mid.is_ada);
        assert_eq!(amp_mid.efficiency_mhz, 1575);
        assert_eq!(amp_mid.sweetspot_mhz, 1725);

        let turing_mob = resolve_clock_cap_presets("NVIDIA GeForce RTX 2050", 210, 1740, &clocks);
        assert!(!turing_mob.is_ada);
        assert_eq!(turing_mob.efficiency_mhz, 1350);
        assert_eq!(turing_mob.sweetspot_mhz, 1485);

        assert!(is_gtx16_no_tensor("NVIDIA GeForce GTX 1660 Ti"));
        for id in [0x1B06, 0x1D01, 0x1F0A, 0x1F82, 0x1FB1, 0x2182, 0x21C4] {
            assert!(has_no_tensor_cores("x", Some(id)), "{id:04X}");
        }
        assert!(has_no_tensor_cores("NVIDIA GeForce GTX 1080", None) && !has_no_tensor_cores("NVIDIA GeForce RTX 5090", None));
        assert!(!has_no_tensor_cores("NVIDIA GeForce RTX 5090", Some(0x2B85)));
        // Never one of the cards that work.
        for id in (0..=u16::MAX).filter(|id| lookup_gpu_device(*id).is_some()) {
            assert!(!has_no_tensor_cores("NVIDIA GeForce RTX", Some(id)), "{id:04X}");
        }
        assert!(!is_gtx16_no_tensor("NVIDIA GeForce RTX 4060"));
        assert_eq!(parse_pci_device_id(r"PCI\VEN_10DE&DEV_2684&SUBSYS_0000"), Some(0x2684));
        assert_eq!(
            normalize_gpu_uuid("12345678-2222-3333-4444-123456789ABC").as_deref(),
            Some("GPU-12345678-2222-3333-4444-123456789abc")
        );
    }

    #[test]
    fn read_only_load_keeps_corrupt_config_while_write_load_quarantines() {
        let dir = env::temp_dir().join(format!("gu_cfg_ro_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.json");
        fs::write(&path, "{not-valid-json").unwrap();

        let _ = load_user_config_from(&dir);
        assert!(path.is_file(), "read-only load must not quarantine corrupt config.json");

        let _ = load_user_config_for_write(&dir);
        assert!(!path.exists(), "write load must quarantine corrupt config.json");
        let quarantine = dir.join(format!("config.corrupt.{}.json", std::process::id()));
        assert!(quarantine.is_file());

        let _ = fs::remove_dir_all(&dir);
    }
}
