use serde::Serialize;
use std::fs;
use std::path::Path;

const MAX_CAPTURE_BYTES: u64 = 131_072;

#[derive(Debug, Clone, Serialize)]
pub struct TopologyCheckEntry {
    pub name: String,
    pub passed: bool,
    pub state: String,
    pub code: String,
    pub detail: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TopologyReport {
    pub status: String,
    pub badge: String,
    pub summary: String,
    pub scope: String,
    pub limitations: String,
    pub next_step: String,
    pub capture_count: u32,
    pub pci_nodes: Option<u32>,
    pub gop_nodes: Option<u32>,
    pub conout_paths: Option<u32>,
    pub checks: Vec<TopologyCheckEntry>,
    pub raw_text: String,
}

pub fn analyze_topology_folder(folder: &Path) -> Result<TopologyReport, String> {
    if !folder.exists() {
        return Err(format!("Capture directory '{}' not found.", folder.display()));
    }
    let candidate = folder.join("GPU-TOPOLOGY-DIAGNOSTIC.TXT");
    if let Ok(meta) = fs::metadata(&candidate) {
        if meta.is_file() && meta.len() <= MAX_CAPTURE_BYTES {
            if let Ok(content) = fs::read_to_string(&candidate) {
                if let Some(report) = parse_topology_content(&content) {
                    return Ok(report);
                }
            }
        }
    }

    let summary = "The folder does not contain a complete topology diagnostic file.".to_string();
    Ok(TopologyReport {
        status: "invalid_data".to_string(),
        badge: "[NO VALID CAPTURE]".to_string(),
        summary: summary.clone(),
        scope: "Read-only PCI/GOP topology".to_string(),
        limitations: "The diagnostic does not execute the DXE installer or qualify a GPU."
            .to_string(),
        next_step: "Collect a boot log for startup or GPU validation failures.".to_string(),
        capture_count: 0,
        pci_nodes: None,
        gop_nodes: None,
        conout_paths: None,
        checks: Vec::new(),
        raw_text: summary,
    })
}

pub fn parse_topology_content(content: &str) -> Option<TopologyReport> {
    if content.is_empty()
        || !content.contains("READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0")
        || !content.contains("DIAGNOSTIC FINISHED; GPU hardware untouched.")
    {
        return None;
    }

    let mut state: Option<String> = None;
    let mut counts: Option<(u32, u32, u32)> = None;
    let mut bridges: Vec<BridgeCfg> = Vec::new();
    let mut nvidia_buses: Vec<u32> = Vec::new();

    for raw_line in content.lines() {
        let line = raw_line.trim_end_matches('\r');
        if let Some(s) = parse_status_line(line) {
            state = Some(s.to_string());
        }
        if let Some(c) = parse_counts_line(line) {
            counts = Some(c);
        }
        if let Some(b) = parse_bridge_cfg(line) {
            bridges.push(b);
        }
        if let Some(bus) = parse_nvidia_pci_bus(line) {
            nvidia_buses.push(bus);
        }
    }
    let bridge_alerts = select_bridge_alerts(&bridges, &nvidia_buses);

    let state = state?;
    let (pci_nodes, gop_nodes, conout_paths) = counts?;

    let status = if state == "ERROR" {
        "invalid_data"
    } else {
        "needs_data"
    };
    let badge = format!("[TOPOLOGY {state}]");
    let summary = format!(
        "The capture contains {pci_nodes} PCI devices, {gop_nodes} GOP handles and {conout_paths} console paths. Unlock compatibility remains unverified."
    );

    let mut checks = vec![TopologyCheckEntry {
        name: "Read-only UEFI topology capture".to_string(),
        passed: state == "COMPLETE",
        state,
        code: "topology".to_string(),
        detail: summary.clone(),
        message: summary.clone(),
    }];
    if !bridge_alerts.is_empty() {
        let joined = bridge_alerts.join("; ");
        checks.push(TopologyCheckEntry {
            name: "PCIe bridge config & power state".to_string(),
            passed: false,
            state: "WARNING".to_string(),
            code: "bridge_cfg".to_string(),
            detail: joined.clone(),
            message: joined,
        });
    }

    Some(TopologyReport {
        status: status.to_string(),
        badge,
        summary,
        scope: "Read-only PCI/GOP topology".to_string(),
        limitations: "The diagnostic does not execute the DXE installer or qualify a GPU."
            .to_string(),
        next_step: "Collect a boot log for startup or GPU validation failures.".to_string(),
        capture_count: 1,
        pci_nodes: Some(pci_nodes),
        gop_nodes: Some(gop_nodes),
        conout_paths: Some(conout_paths),
        checks,
        raw_text: content.to_string(),
    })
}

fn parse_status_line(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("STATUS=")?;
    let (state, tail) = rest.split_once(" TOPOLOGY=")?;
    if !matches!(state, "COMPLETE" | "PARTIAL" | "ERROR") {
        return None;
    }
    let (topo, tail) = tail.split_once(" EXACT_PAIR=")?;
    if topo.parse::<i32>().is_err() {
        return None;
    }
    let (exact, tail) = tail.split_once(" HARDWARE_TESTED=0 PHYSICAL_DISPLAY_OWNER=UNKNOWN")?;
    if !matches!(exact, "0" | "1") || !tail.is_empty() {
        return None;
    }
    Some(state)
}

fn parse_counts_line(line: &str) -> Option<(u32, u32, u32)> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 6 {
        return None;
    }
    let p_cap = parts[0].strip_prefix("PCI_CAPTURE=")?;
    let g_cap = parts[1].strip_prefix("GOP_CAPTURE=")?;
    let c_cap = parts[2].strip_prefix("CONOUT_CAPTURE=")?;
    if !matches!(p_cap, "0" | "1")
        || !matches!(g_cap, "0" | "1")
        || !matches!(c_cap, "0" | "1")
    {
        return None;
    }
    let pci_nodes = parse_bounded_u32(parts[3].strip_prefix("PCI_NODES=")?)?;
    let gop_nodes = parse_bounded_u32(parts[4].strip_prefix("GOP_NODES=")?)?;
    let conout_paths = parse_bounded_u32(parts[5].strip_prefix("CONOUT_PATHS=")?)?;
    Some((pci_nodes, gop_nodes, conout_paths))
}

fn parse_bounded_u32(raw: &str) -> Option<u32> {
    if raw.is_empty() || raw.len() > 5 || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse().ok()
}

/// One `BRIDGE_CFG[i] CMD=.. BUS=primary-secondary-subordinate MEMWIN=.. PMCSR=.. D=..` line.
struct BridgeCfg {
    idx: String,
    secondary: u32,
    subordinate: u32,
    issues: Vec<String>,
}

fn parse_hex_u32(raw: &str) -> Option<u32> {
    u32::from_str_radix(raw.trim_start_matches("0x").trim_start_matches("0X"), 16).ok()
}

fn parse_bridge_cfg(line: &str) -> Option<BridgeCfg> {
    let idx = line
        .strip_prefix("BRIDGE_CFG[")?
        .split(']')
        .next()?
        .trim()
        .to_string();
    let mut cmd: Option<u32> = None;
    let mut memwin: Option<u32> = None;
    let mut d_state: Option<u32> = None;
    let mut bus: Option<(u32, u32)> = None;
    for tok in line.split_whitespace().skip(1) {
        if let Some(v) = tok.strip_prefix("CMD=") {
            cmd = parse_hex_u32(v);
        } else if let Some(v) = tok.strip_prefix("MEMWIN=") {
            memwin = parse_hex_u32(v);
        } else if let Some(v) = tok.strip_prefix("BUS=") {
            // primary-secondary-subordinate; only secondary/subordinate describe the window,
            // so a zeroed downstream port on bus 3 ("03-00-00") is caught as well.
            let parts: Vec<&str> = v.split('-').collect();
            if parts.len() == 3 {
                if let (Some(sec), Some(sub)) = (parse_hex_u32(parts[1]), parse_hex_u32(parts[2])) {
                    bus = Some((sec, sub));
                }
            }
        } else if let Some(v) = tok.strip_prefix("D=") {
            d_state = v.parse::<u32>().ok();
        }
    }
    let mut issues = Vec::new();
    if let Some(c) = cmd {
        if (c & 0x0002) == 0 {
            issues.push(format!("MSE disabled (CMD=0x{c:04x})"));
        }
    }
    let (secondary, subordinate) = bus.unwrap_or((0, 0));
    if bus.is_some() && secondary == 0 && subordinate == 0 {
        issues.push("secondary/subordinate bus 00".to_string());
    }
    if memwin == Some(0) {
        issues.push("MEMWIN=0".to_string());
    }
    if let Some(d) = d_state {
        if (1..=3).contains(&d) {
            issues.push(format!("PM=D{d}"));
        }
    }
    Some(BridgeCfg {
        idx,
        secondary,
        subordinate,
        issues,
    })
}

/// Bus number of an NVIDIA function from a `PCI[i] SSSS:BB:DD.F 10de:DEVID ...` line.
fn parse_nvidia_pci_bus(line: &str) -> Option<u32> {
    if !line.starts_with("PCI[") {
        return None;
    }
    let mut toks = line.split_whitespace().skip(1);
    let location = toks.next()?;
    let ids = toks.next()?;
    if !ids.to_ascii_lowercase().starts_with("10de:") {
        return None;
    }
    parse_hex_u32(location.split(':').nth(1)?)
}

/// Empty slots routinely have MSE off, a closed memory window or a low power state, so a
/// bridge is only reported when it leads to a visible NVIDIA function. When no NVIDIA
/// function is visible at all (the GPU is hidden, e.g. behind a broken OCuLink link),
/// every bridge with an issue is reported as a hint.
fn select_bridge_alerts(bridges: &[BridgeCfg], nvidia_buses: &[u32]) -> Vec<String> {
    bridges
        .iter()
        .filter(|b| !b.issues.is_empty())
        .filter(|b| {
            nvidia_buses.is_empty()
                || nvidia_buses
                    .iter()
                    .any(|&bus| b.secondary != 0 && b.secondary <= bus && bus <= b.subordinate)
        })
        .map(|b| format!("Bridge {}: {}", b.idx, b.issues.join(", ")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_parser_rejects_unrelated_and_accepts_valid_capture() {
        assert!(parse_topology_content("not a capture").is_none());

        let sample = "\
READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0\r\n\
PCI_CAPTURE=1 GOP_CAPTURE=1 CONOUT_CAPTURE=1 PCI_NODES=3 GOP_NODES=2 CONOUT_PATHS=1\r\n\
BRIDGE_CFG[0] CMD=0x0000 BUS=00-05-05 MEMWIN=0x00000000 PMCSR=0x0003 D=3\r\n\
STATUS=COMPLETE TOPOLOGY=0 EXACT_PAIR=1 HARDWARE_TESTED=0 PHYSICAL_DISPLAY_OWNER=UNKNOWN\r\n\
DIAGNOSTIC FINISHED; GPU hardware untouched.\r\n";

        let report = parse_topology_content(sample).expect("valid topology");
        assert_eq!(report.capture_count, 1);
        assert_eq!(report.status, "needs_data");
        assert_eq!(report.pci_nodes, Some(3));
        assert_eq!(report.gop_nodes, Some(2));
        assert_eq!(report.conout_paths, Some(1));
        assert!(report.checks[0].passed);
        assert_eq!(report.checks.len(), 2);
        assert_eq!(report.checks[1].code, "bridge_cfg");
        assert!(report.checks[1].detail.contains("MSE disabled"));
        assert!(report.checks[1].detail.contains("PM=D3"));
    }

    #[test]
    fn bridge_alerts_follow_the_gpu_path_and_catch_zeroed_downstream_ports() {
        let with_gpu = "\
READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0\r\n\
PCI_CAPTURE=1 GOP_CAPTURE=1 CONOUT_CAPTURE=1 PCI_NODES=4 GOP_NODES=1 CONOUT_PATHS=1\r\n\
PCI[0] 0000:00:01.0 8086:a70d SUB=0000:0000 CLASS=0604 ROOTPORT=1 BUSWINDOW=01-01 BY_DRIVER=0 KNOWN=0 AGENT=0 PATH=0\r\n\
BRIDGE_CFG[0] CMD=0x0006 BUS=00-01-01 MEMWIN=0xfb00fa00 PMCSR=0x0000 D=0\r\n\
PCI[1] 0000:00:1c.0 8086:7ab8 SUB=0000:0000 CLASS=0604 ROOTPORT=1 BUSWINDOW=00-00 BY_DRIVER=0 KNOWN=0 AGENT=0 PATH=0\r\n\
BRIDGE_CFG[1] CMD=0000 BUS=00-00-00 MEMWIN=00000000 PMCSR=0x0003 D=3\r\n\
PCI[2] 0000:01:00.0 10de:2684 SUB=10de:16f3 CLASS=0300 ROOTPORT=0 BUSWINDOW=00-00 BY_DRIVER=1 KNOWN=1 AGENT=0 PATH=0\r\n\
STATUS=COMPLETE TOPOLOGY=0 EXACT_PAIR=1 HARDWARE_TESTED=0 PHYSICAL_DISPLAY_OWNER=UNKNOWN\r\n\
DIAGNOSTIC FINISHED; GPU hardware untouched.\r\n";
        let report = parse_topology_content(with_gpu).expect("valid capture");
        // GPU on bus 1 behind a healthy bridge; the empty slot (bridge 1) must not warn.
        assert_eq!(report.checks.len(), 1);

        let gpu_path_broken = with_gpu.replace(
            "BRIDGE_CFG[0] CMD=0x0006 BUS=00-01-01 MEMWIN=0xfb00fa00 PMCSR=0x0000 D=0",
            "BRIDGE_CFG[0] CMD=0x0004 BUS=00-01-01 MEMWIN=0xfb00fa00 PMCSR=0x0000 D=0",
        );
        let report = parse_topology_content(&gpu_path_broken).expect("valid capture");
        assert_eq!(report.checks.len(), 2);
        assert!(report.checks[1].detail.contains("Bridge 0: MSE disabled"));
        assert!(!report.checks[1].detail.contains("Bridge 1"));

        // No GPU visible: a zeroed downstream port on bus 3 is reported although primary != 0.
        let hidden_gpu = "\
READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0\r\n\
PCI_CAPTURE=1 GOP_CAPTURE=1 CONOUT_CAPTURE=1 PCI_NODES=1 GOP_NODES=1 CONOUT_PATHS=1\r\n\
BRIDGE_CFG[5] CMD=0x0006 BUS=03-00-00 MEMWIN=0xfb00fa00 PMCSR=0x0000 D=0\r\n\
STATUS=COMPLETE TOPOLOGY=0 EXACT_PAIR=0 HARDWARE_TESTED=0 PHYSICAL_DISPLAY_OWNER=UNKNOWN\r\n\
DIAGNOSTIC FINISHED; GPU hardware untouched.\r\n";
        let report = parse_topology_content(hidden_gpu).expect("valid capture");
        assert_eq!(report.checks.len(), 2);
        assert!(report.checks[1].detail.contains("Bridge 5: secondary/subordinate bus 00"));
    }
}
