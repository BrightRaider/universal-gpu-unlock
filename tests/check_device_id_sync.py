#!/usr/bin/env python3
"""Verify src/gpu_device_ids.h stays synchronized across docs/DETAILS*.md, docs/technical.html, and docs/index.html.

SPDX-License-Identifier: GPL-2.0-only
"""
import json
from pathlib import Path
import os
import re
import sys

# Names from NVIDIA's list (open-gpu-kernel-modules, g_nv_name_released.h) for IDs that a comment in
# src/gpu_device_ids.h puts under another card. The project page chooses the card of the visitor by them.
NVIDIA_NAMES = {
    "0x1f47": "RTX 2060 SUPER",
    "0x2207": "RTX 3070 Ti",
    "0x2414": "RTX 3060 Ti",
    "0x2487": "RTX 3060",
    "0x2488": "RTX 3070",
    "0x2507": "RTX 3050",
    "0x2508": "RTX 3050",
}


def parse_header_ids(header_path):
    with open(header_path, "r", encoding="utf-8") as f:
        text = f.read()

    families = {}
    for macro in ("GU_ADA_DEVICE_IDS", "GU_AMPERE_DEVICE_IDS", "GU_TURING_DEVICE_IDS"):
        m = re.search(
            rf"#define\s+{macro}\(X\)\s*(.*?)(?:\n\s*\n|\Z)",
            text,
            re.DOTALL,
        )
        if not m:
            raise ValueError(f"Macro {macro} not found in {header_path}")
        raw_ids = re.findall(r"X\((0x[0-9a-fA-F]{4})U\)", m.group(1))
        if not raw_ids:
            raise ValueError(f"No X(0x....U) entries found for {macro}")
        families[macro] = [rid.lower() for rid in raw_ids]
    return families


def main():
    repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    header = os.path.join(repo_root, "src", "gpu_device_ids.h")
    families = parse_header_ids(header)

    seen = {}
    errors = []
    all_ids = set()
    for macro, ids in families.items():
        for dev_id in ids:
            if dev_id in seen:
                errors.append(f"Duplicate device ID {dev_id} in {macro} and {seen[dev_id]}")
            seen[dev_id] = macro
            all_ids.add(dev_id)

    targets = [
        os.path.join(repo_root, "docs", "DETAILS.md"),
        os.path.join(repo_root, "docs", "DETAILS.de.md"),
        os.path.join(repo_root, "docs", "DETAILS.zh-CN.md"),
        os.path.join(repo_root, "docs", "technical.html"),
    ]
    for path in targets:
        rel = os.path.relpath(path, repo_root)
        with open(path, "r", encoding="utf-8") as f:
            content = f.read().lower()
        missing = sorted(did for did in all_ids if did not in content)
        if missing:
            errors.append(f"{rel} is missing {len(missing)} device ID(s): {', '.join(missing)}")

    # The number itself is written there several times too.
    with open(targets[-1], "r", encoding="utf-8") as f:
        written = re.findall(r"\b(\d+) (?:verified |supported )?(?:NVIDIA )?PCI (?:Device )?IDs|Supported IDs \((\d+)\)", f.read())
    wrong = sorted({a or b for a, b in written} - {str(len(all_ids))})
    if wrong or not written:
        errors.append(f"docs\\technical.html names {', '.join(wrong) or 'no number of'} PCI IDs instead of {len(all_ids)}")

    # So are the numbers per family, in the text and on the buttons.
    with open(targets[-1], "r", encoding="utf-8") as f:
        text = f.read()
    for name, count in [("All", len(all_ids))] + [(m.split("_")[1].capitalize(), len(v)) for m, v in families.items()]:
        found = re.findall(rf"\b(\d+) {name}\b(?= |,|\))|>{name}(?: Lovelace)? \((\d+)\)<", text)
        numbers = [int(a or b) for a, b in found]
        if not numbers or set(numbers) != {count}:
            errors.append(f"docs\\technical.html names {numbers} IDs for {name} instead of {count}")

    index_path = os.path.join(repo_root, "docs", "index.html")
    with open(index_path, "r", encoding="utf-8") as f:
        index_text = f.read()
    catalog = json.loads(Path(repo_root, "docs", "hardware.json").read_text(encoding="utf-8"))
    rows = catalog["cards"]
    notes = catalog["unconfirmed"]
    additional = catalog["additional_results"]
    more_reports = catalog.get("more_reports", [])
    for gpu, item in additional.items():
        if gpu not in {r[0] for r in rows} or not re.fullmatch(r"/discussions/[0-9]+", item["source"]):
            errors.append(f"Invalid additional hardware result for {gpu}")
    for entry in more_reports:
        if len(entry) != 3 or not re.fullmatch(r"/(?:issues|discussions)/[0-9]+", entry[2]):
            errors.append(f"Invalid more_reports entry: {entry}")
    encode = lambda x: json.dumps(x, ensure_ascii=False, separators=(",", ":"))
    js_cards = "var CARDS=[\n" + ",\n".join(map(encode, rows)) + "\n];"
    js_notes = "var UNCONFIRMED=" + encode(notes) + ";"
    js_more = "var MORE_REPORTS=" + encode(more_reports) + ";"
    generated = re.sub(r"var CARDS=\[.*?\];", lambda _: js_cards, index_text, count=1, flags=re.S)
    generated = re.sub(r"var UNCONFIRMED=\{.*?\};", lambda _: js_notes, generated, count=1, flags=re.S)
    generated = re.sub(r"var MORE_REPORTS=\[.*?\];", lambda _: js_more, generated, count=1, flags=re.S)
    js_results = "var EXTRA_RESULTS=" + encode(additional) + ";"
    generated = re.sub(r"var EXTRA_RESULTS=.*?;", lambda _: js_results, generated, count=1)
    if js_results not in generated:
        errors.append("Missing EXTRA_RESULTS on the project page")
    if js_more not in generated:
        errors.append("Missing MORE_REPORTS on the project page")
    lines = ["# Hardware reference", "",
             "Generated from [hardware.json](hardware.json). Inclusion in the device list alone does not confirm a hardware test.",
             "", "| GPU | PCI device IDs (10DE) | Community notes |", "| --- | --- | --- |"]
    for name, family, mobile, devices, *extras in rows:
        links = [s for s in extras if isinstance(s, str) and s.startswith(("/issues/", "/discussions/"))]
        if name in additional:
            links.append(additional[name]["source"])
        if name in notes:
            links.append(notes[name])
        refs = " ".join(f"[#{s.split('/')[-1]}](https://github.com/BrightRaider/universal-gpu-unlock{s})" for s in links)
        if name in notes:
            refs = "Needs confirmation " + refs
        lines.append(f"| {name} | {devices.upper()} | {refs} |")
    if more_reports:
        lines += ["", "## Additional community reports", ""]
        for gpu, note, src in more_reports:
            num = src.split("/")[-1]
            lines.append(f"- **{gpu}** — {note} ([#{num}](https://github.com/BrightRaider/universal-gpu-unlock{src}))")
    md = Path(repo_root, "docs", "HARDWARE.md")
    content = "\n".join(lines) + "\n"
    if "--write" in sys.argv:
        Path(index_path).write_text(generated, encoding="utf-8")
        md.write_text(content, encoding="utf-8")
        index_text = generated
    if generated != index_text or not md.is_file() or md.read_text(encoding="utf-8") != content:
        errors.append("Regenerate the page and hardware list with python tests/check_device_id_sync.py --write")

    m_cards = re.search(r"var\s+CARDS\s*=\s*\[(.*?)\];", index_text, re.DOTALL)
    if not m_cards:
        errors.append("docs\\index.html is missing `var CARDS = [...]`")
    else:
        index_ids = {}
        for card, entry in re.findall(r'\["([^"]+)"\s*,\s*"[^"]+"\s*,\s*\d+\s*,\s*"([^"]*)"', m_cards.group(1)):
            if not entry.split():
                errors.append(f"docs\\index.html CARDS says {card} works, but it has no device ID")
            for tok in entry.split():
                if re.fullmatch(r"[0-9a-fA-F]{4}", tok):
                    index_ids.setdefault(f"0x{tok.lower()}", []).append(card)
        for dev_id, cards in sorted(index_ids.items()):
            wanted = NVIDIA_NAMES.get(dev_id, cards[0])
            if cards != [wanted]:
                errors.append(f"docs\\index.html CARDS has {dev_id} under {', '.join(cards)} instead of {wanted}")
        if set(index_ids) - all_ids:
            errors.append(f"Hardware catalog has undocumented IDs {sorted(set(index_ids) - all_ids)}")
        missing_idx = sorted(all_ids - set(index_ids))
        if missing_idx:
            errors.append(f"docs\\index.html CARDS is missing {len(missing_idx)} device ID(s): {', '.join(missing_idx)}")

    if errors:
        for err in errors:
            print(f"[FAIL] {err}", file=sys.stderr)
        return 1

    counts = ", ".join(f"{k.replace('GU_', '').replace('_DEVICE_IDS', '')}={len(v)}" for k, v in families.items())
    print(f"DEVICE_ID_SYNC=OK ({counts}, total={len(all_ids)})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
