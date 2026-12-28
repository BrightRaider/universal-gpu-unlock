# SPDX-License-Identifier: GPL-2.0-only
"""Checks the documents: local links and anchors, old project names, and the error numbers.

Only files that git tracks are checked. Links to other sites are not opened.
"""
import os
import re
import subprocess
import sys
from urllib.parse import unquote

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OLD_NAMES = ("PboStudio",)
# History may keep dead links and old names. bin/ holds copies of the documents for the ZIP.
SKIPPED = ("CHANGELOG.md", "docs/ROADMAP.md", "bin/", "scratch/")


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8-sig") as f:
        return f.read()


def without_code(markdown):
    markdown = re.sub(r"^(```|~~~).*?^\1", "", markdown, flags=re.S | re.M)
    return re.sub(r"`[^`\n]*`", lambda m: " " * len(m[0]), markdown)


def anchors(path):
    """Every anchor that GitHub or the browser offers in this file."""
    text = read(path)
    found = set(re.findall(r'\b(?:id|name)="([^"]+)"', text))
    if path.endswith(".md"):
        text = re.sub(r"^(```|~~~).*?^\1", "", text, flags=re.S | re.M)
        for title in re.findall(r"^#{1,6}\s+(.+?)\s*#*\s*$", text, flags=re.M):
            title = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", title)
            title = re.sub(r"<[^>]+>|[`*]", "", title).lower()
            slug = re.sub(r"[^\w\- ]", "", title).replace(" ", "-")
            number = 0
            unique = slug
            while unique in found:
                number += 1
                unique = f"{slug}-{number}"
            found.add(unique)
    return found


def links(path):
    text = read(path)
    if path.endswith(".html"):
        text = text.split("<script", 1)[0]
        return re.findall(r'\b(?:href|src)="([^"]+)"', text)
    text = without_code(text)
    return re.findall(r"\]\(<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\)", text) + re.findall(r'\b(?:href|src)="([^"]+)"', text)


def check_links(paths):
    problems = []
    for path in paths:
        for link in links(path):
            if re.match(r"[a-z][a-z0-9+.-]*:|//", link, re.I):
                continue
            target, _, anchor = unquote(link).partition("#")
            target = target.split("?")[0]
            full = os.path.normpath(os.path.join(os.path.dirname(path), target)).replace("\\", "/") if target else path
            on_disk = os.path.join(ROOT, full)
            if not os.path.exists(on_disk):
                problems.append(f"{path}: {link} does not exist")
            elif anchor and full.endswith((".md", ".html")) and anchor not in anchors(full):
                problems.append(f"{path}: {link} has no such heading")
    return problems


def check_error_numbers():
    """Every number that a program shows must be explained on the project page, in all three languages."""
    shown = set()
    for path in ("src/uefi_lang.h", "src/win/src/logs.rs", "src/win/src/app/app.rs", "src/win/src/app/plan.rs",
                 "src/win/src/app/jobs.rs", "tools/quick_check.py"):
        numbers = set(re.findall(r"(?<!\w)E(\d\d)(?!\w)", read(path)))
        if not numbers:
            return [f"{path}: no error numbers found"]
        shown |= numbers
    problems = []
    lists = re.findall(r"^errors:\[(.*?)\]\]\],$", read("docs/index.html"), flags=re.S | re.M)
    if len(lists) != 3:
        return [f"docs/index.html: {len(lists)} lists of error numbers instead of 3"]
    for entries in lists:
        count = len(re.findall(r'^\["', entries, flags=re.M))
        if count != max(map(int, shown)):
            problems.append(f"docs/index.html explains {count} numbers, the programs show up to E{max(shown)}")
    # Ensure E10 help matches both Offer::FastBoot ("To the last step") and FAST_BOOT_RACE ("The unlock did not work").
    texts_rs = read("src/win/src/app/texts.rs")
    for idx, (label_a, label_b) in enumerate((
        ("To the last step", "The unlock did not work"),
        ("Zum letzten Schritt", "Die Entsperrung hat nicht geklappt"),
        ("前往最后一步", "解锁没有成功"),
    )):
        for required in (label_a, label_b):
            if required not in texts_rs:
                problems.append(f"texts.rs missing expected UI label {required!r}")
        rows = re.findall(r'^\["[^\n]*$', lists[idx], flags=re.M)
        if len(rows) >= 10:
            e10 = rows[9]
            for required in (label_a, label_b):
                if required not in e10:
                    problems.append(f"docs/index.html E10 ({idx}) missing {required!r}")
    return problems


def main():
    tracked = subprocess.run(["git", "ls-files", "*.md", "*.html"], cwd=ROOT, capture_output=True, text=True, check=True)
    paths = [p for p in tracked.stdout.split() if not p.startswith(SKIPPED) and os.path.isfile(os.path.join(ROOT, p))]
    problems = check_links(paths) + check_error_numbers()
    problems += [f"{p}: old name {name}" for p in paths for name in OLD_NAMES if name in read(p)]
    for problem in problems:
        print(problem)
    print(f"{len(paths)} documents checked, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
