//! Local comparison data only. No account IDs, paths, raw logs or serial numbers.
use gpu_unlock::{
    gpu_speed::{GpuSpeed, SpeedReport},
    model,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

pub type Facts = BTreeMap<String, String>;
pub type Baselines = BTreeMap<String, f64>;

#[derive(Default, Serialize, Deserialize)]
struct History {
    #[serde(default)]
    good: Facts,
    #[serde(default)]
    stock: Baselines,
}
fn load(dir: &Path) -> History {
    fs::read(dir.join("comparisons.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
fn save(dir: &Path, h: &History) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!("comparisons-{}.tmp", std::process::id()));
    fs::write(&tmp, serde_json::to_vec_pretty(h)?)?;
    fs::rename(tmp, dir.join("comparisons.json"))
}

fn changes(prev: &Facts, now: &Facts) -> String {
    now.iter()
        .filter_map(|(k, v)| {
            let old = prev.get(k)?;
            (old != v && !old.is_empty() && !v.is_empty()).then(|| format!("{k} {old} → {v}"))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn compare(now: Facts, good: bool) -> (String, Baselines) {
    let dir = model::get_config_dir();
    let mut h = load(&dir);
    let delta = changes(&h.good, &now);
    if good && h.good != now {
        h.good = now;
        let _ = save(&dir, &h);
    }
    (delta, h.stock)
}

pub fn key(g: &GpuSpeed) -> String {
    format!("matrix-{:04x}-{:02x}-{}", g.pci_device_id, g.pci_bus, g.name)
}
fn record(h: &mut History, r: &SpeedReport) -> bool {
    if !r.ok {
        return false;
    }
    let mut changed = false;
    for g in &r.gpus {
        if let Some(value) = g
            .matmul_tflops
            .filter(|v| v.is_finite() && *v > 0.0 && !g.busy && g.verdict == "STOCK")
        {
            h.stock.insert(key(g), value);
            changed = true;
        }
    }
    changed
}
pub fn remember(r: &SpeedReport) {
    let dir = model::get_config_dir();
    let mut h = load(&dir);
    if record(&mut h, r) {
        let _ = save(&dir, &h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_known_fields_and_good_stock_values_are_compared() {
        let a = Facts::from([("BIOS".into(), "1".into()), ("GPU".into(), "".into())]);
        let b = Facts::from([("BIOS".into(), "2".into()), ("GPU".into(), "RTX".into())]);
        assert_eq!(changes(&a, &b), "BIOS 1 → 2");
        let mut h = History::default();
        let mut r = crate::app::tests::speed(129.0, "STOCK");
        assert!(record(&mut h, &r));
        r.gpus[0].pci_bus += 1;
        r.gpus[0].busy = true;
        assert!(!record(&mut h, &r));
        assert!(!h.stock.contains_key(&key(&r.gpus[0])));
        r.gpus[0].busy = false;
        r.gpus[0].matmul_tflops = None;
        assert!(!record(&mut h, &r));
    }
}
