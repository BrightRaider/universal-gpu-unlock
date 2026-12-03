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

    for raw_line in content.lines() {
        let line = raw_line.trim_end_matches('\r');
        if let Some(s) = parse_status_line(line) {
            state = Some(s.to_string());
        }
        if let Some(c) = parse_counts_line(line) {
            counts = Some(c);
        }
    }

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

    Some(TopologyReport {
        status: status.to_string(),
        badge,
        summary: summary.clone(),
        scope: "Read-only PCI/GOP topology".to_string(),
        limitations: "The diagnostic does not execute the DXE installer or qualify a GPU."
            .to_string(),
        next_step: "Collect a boot log for startup or GPU validation failures.".to_string(),
        capture_count: 1,
        pci_nodes: Some(pci_nodes),
        gop_nodes: Some(gop_nodes),
        conout_paths: Some(conout_paths),
        checks: vec![TopologyCheckEntry {
            name: "Read-only UEFI topology capture".to_string(),
            passed: state == "COMPLETE",
            state,
            code: "topology".to_string(),
            detail: summary.clone(),
            message: summary,
        }],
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_parser_rejects_unrelated_and_accepts_valid_capture() {
        assert!(parse_topology_content("not a capture").is_none());

        let sample = "\
READ_ONLY=1 CAN_DETACH=0 CAN_UNLOCK=0 CAN_FLR=0\r\n\
PCI_CAPTURE=1 GOP_CAPTURE=1 CONOUT_CAPTURE=1 PCI_NODES=3 GOP_NODES=2 CONOUT_PATHS=1\r\n\
STATUS=COMPLETE TOPOLOGY=0 EXACT_PAIR=1 HARDWARE_TESTED=0 PHYSICAL_DISPLAY_OWNER=UNKNOWN\r\n\
DIAGNOSTIC FINISHED; GPU hardware untouched.\r\n";

        let report = parse_topology_content(sample).expect("valid topology");
        assert_eq!(report.capture_count, 1);
        assert_eq!(report.status, "needs_data");
        assert_eq!(report.pci_nodes, Some(3));
        assert_eq!(report.gop_nodes, Some(2));
        assert_eq!(report.conout_paths, Some(1));
        assert!(report.checks[0].passed);
    }
}
