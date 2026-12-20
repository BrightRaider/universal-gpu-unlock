#!/usr/bin/env python3
"""Compare two Universal GPU Unlock RUN*.TXT logs side by side (offline support helper).

SPDX-License-Identifier: GPL-2.0-only
"""
import argparse
import json
import os
import re
import sys


FIELD_PATTERNS = [
    ("version", r"=== Universal Multi-Gen GPU Unlock\s+(v[^\s]+)"),
    ("entry", r"=== Universal Multi-Gen GPU Unlock\s+v[^\s]+\s+\(([^)]+)\)"),
    ("gpu_devid", r"DevID[= ](0x[0-9a-fA-F]+)"),
    ("plm", r"Hardware decode:\s*(PLM=.*?)(?=\s+SS0=|\r?\n|$)"),
    ("ss0", r"Hardware decode:.*?\b(SS0=\S+)"),
    ("ss1", r"Hardware decode:.*?\b(SS1=\S+)"),
    ("boot_script_status", r"UEFI Boot Script Write.*?\((0x[0-9a-fA-F]+)\)"),
    ("waking_vector", r"WakingVector=(0x[0-9a-fA-F]+)"),
    ("real_rsdp", r"RealRSDP=(0x[0-9a-fA-F]+)"),
    ("real_xsdt", r"RealXSDT=(0x[0-9a-fA-F]+)"),
    ("real_fadt", r"RealFADT=(0x[0-9a-fA-F]+)"),
    ("real_fadt_len", r"RealFADT=0x[0-9a-fA-F]+\s+\(Len=(\d+)"),
    ("real_facs", r"RealFACS=(0x[0-9a-fA-F]+)"),
    ("firmware_ctrl", r"FirmwareCtrl=(0x[0-9a-fA-F]+)"),
    ("xfirmware_ctrl", r"XFirmwareCtrl=(0x[0-9a-fA-F]+|\d+)"),
    ("shadow_rsdp", r"ShadowRSDP=(0x[0-9a-fA-F]+)"),
    ("shadow_xsdt", r"ShadowXSDT=(0x[0-9a-fA-F]+)"),
    ("shadow_fadt", r"ShadowFADT=(0x[0-9a-fA-F]+)"),
    ("shadow_facs", r"ShadowFACS=(0x[0-9a-fA-F]+)"),
    ("telemetry_page", r"TelemetryPage=(0x[0-9a-fA-F]+)"),
    ("plan_c_rtb", r"(Plan C ReadyToBoot fired:[^\r\n]+)"),
    ("s3_prior_wake", r"S3 Prior Wake Telemetry:\s*([^\r\n]+)"),
    ("s3_armed", r"(S3 Persistence: Universal ACPI FACS Trampoline armed[^\r\n]*)"),
    ("transaction", r"(TRANSACTION OK:[^\r\n]+)"),
    ("safeguard_flag", r"(\[(?:SAFEGUARD ACTIVE|DISABLED|ESC BYPASS|AUTO-DISABLE)\][^\r\n]*)"),
    ("dxe_pending", r"DXE_PEND\.CNT incremented to\s+(\d+)"),
    ("stop_stage", r"(STOP at stage=[^\r\n]+)"),
]

KEY_LABELS = [
    ("version", "Version"),
    ("entry", "Entry"),
    ("gpu_devid", "GPU DevID"),
    ("plm", "PLM"),
    ("ss0", "SS0"),
    ("ss1", "SS1"),
    ("transaction", "Transaction"),
    ("stop_stage", "Stop Stage"),
    ("safeguard_flag", "Safety Flag"),
    ("dxe_pending", "DXE Pending"),
    ("boot_script_status", "Boot Script"),
    ("s3_armed", "S3 Armed"),
    ("s3_prior_wake", "Prior Wake"),
    ("waking_vector", "WakingVector"),
    ("real_rsdp", "RealRSDP"),
    ("real_xsdt", "RealXSDT"),
    ("real_fadt", "RealFADT"),
    ("real_fadt_len", "RealFADT Len"),
    ("real_facs", "RealFACS"),
    ("firmware_ctrl", "FirmwareCtrl"),
    ("xfirmware_ctrl", "XFirmwareCtrl"),
    ("shadow_rsdp", "ShadowRSDP"),
    ("shadow_xsdt", "ShadowXSDT"),
    ("shadow_fadt", "ShadowFADT"),
    ("shadow_facs", "ShadowFACS"),
    ("telemetry_page", "TelemetryPage"),
    ("plan_c_rtb", "Plan C RTB"),
    ("start_image_calls", "StartImage Calls"),
    ("start_image_xsdt", "StartImage XSDT"),
]


def parse_run_log(text):
    """Extract normalized key fields from a RUN*.TXT log string."""
    out = {}
    for key, pattern in FIELD_PATTERNS:
        m = re.search(pattern, text)
        out[key] = m.group(1).strip() if m else None

    si_matches = re.findall(
        r"Plan C StartImage\([^\)]*\):\s*[^\r\n]*RealXSDT=([^\s]+)\s+RealFADT=([^\s]+)",
        text,
    )
    out["start_image_calls"] = str(len(si_matches)) if si_matches else "0"
    out["start_image_xsdt"] = (
        " -> ".join(f"{xsdt} (FADT {fadt})" for xsdt, fadt in si_matches)
        if si_matches
        else None
    )
    return out


def diff_parsed_logs(left, right):
    """Return list of field dicts comparing left and right parsed logs."""
    rows = []
    for key, label in KEY_LABELS:
        lv = left.get(key)
        rv = right.get(key)
        if lv is None and rv is None:
            continue
        rows.append(
            {
                "key": key,
                "label": label,
                "left": lv or "-",
                "right": rv or "-",
                "changed": (lv or "-") != (rv or "-"),
            }
        )
    return rows


def format_diff_table(left_name, right_name, rows, only_diff=False):
    filtered = [r for r in rows if (r["changed"] or not only_diff)]
    if not filtered:
        return "No differences found in tracked fields."

    lw = max([len("Field")] + [len(r["label"]) for r in filtered])
    a_w = min(48, max([len(left_name)] + [len(r["left"]) for r in filtered]))
    b_w = min(48, max([len(right_name)] + [len(r["right"]) for r in filtered]))

    def clip(val, width):
        return val if len(val) <= width else val[: width - 3] + "..."

    lines = [
        f"  {'Field':<{lw}} | {clip(left_name, a_w):<{a_w}} | {clip(right_name, b_w):<{b_w}}",
        f"  {'-' * lw}-+-{'-' * a_w}-+-{'-' * b_w}",
    ]
    for r in filtered:
        mark = "*" if r["changed"] else " "
        lines.append(
            f"{mark} {r['label']:<{lw}} | {clip(r['left'], a_w):<{a_w}} | {clip(r['right'], b_w):<{b_w}}"
        )
    return "\n".join(lines)


def main(argv=None):
    parser = argparse.ArgumentParser(
        description="Compare two Universal GPU Unlock RUN*.TXT logs side by side."
    )
    parser.add_argument("log_a", help="First RUN*.TXT log (e.g. working USB [P] boot)")
    parser.add_argument("log_b", help="Second RUN*.TXT log (e.g. ESP DXE boot)")
    parser.add_argument("--only-diff", action="store_true", help="Show only differing fields")
    parser.add_argument("--json", action="store_true", help="Output JSON")
    args = parser.parse_args(argv)

    with open(args.log_a, "r", encoding="utf-8", errors="replace") as f:
        left = parse_run_log(f.read())
    with open(args.log_b, "r", encoding="utf-8", errors="replace") as f:
        right = parse_run_log(f.read())

    rows = diff_parsed_logs(left, right)
    if args.json:
        print(
            json.dumps(
                {
                    "log_a": os.path.basename(args.log_a),
                    "log_b": os.path.basename(args.log_b),
                    "fields": rows,
                },
                indent=2,
            )
        )
        return 0

    print(
        format_diff_table(
            os.path.basename(args.log_a),
            os.path.basename(args.log_b),
            rows,
            only_diff=args.only_diff,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
