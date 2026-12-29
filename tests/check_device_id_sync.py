#!/usr/bin/env python3
"""Verify src/gpu_device_ids.h stays synchronized across docs/DETAILS*.md, docs/technical.html, and docs/index.html.

SPDX-License-Identifier: GPL-2.0-only
"""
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
