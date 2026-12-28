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
    # Verify quoted button/heading labels across ALL E01-E22 help entries match real strings in texts.rs.
    texts_rs = read("src/win/src/app/texts.rs")
    all_ui_strings = set(re.findall(r'"([^"]+)"', texts_rs))
    # Action words that legitimately appear in index.html prose/BIOS menus rather than texts.rs buttons.
    ignored_quotes = {
        "Ultimate", "Discrete", "Custom", "Key Management", "db", "Authorized Signatures",
        "Append", "Delete", "Clear", "GPU Unlock Setup",
        "Windows 安全中心", "开始", "磁盘管理", "Nur dedizierte Grafik", "仅独立显卡",
    }
    for lang_idx, quote_re in enumerate((r'\\"([^\\"]+)\\"', r'„([^“]+)“', r'“([^”]+)”')):
        rows = re.findall(r'^\["[^\n]*$', lists[lang_idx], flags=re.M)
        for num, row in enumerate(rows, 1):
            prose = re.sub(r"<[^>]+>", "", row)
            for quoted in re.findall(quote_re, prose):
                if quoted in ignored_quotes or re.fullmatch(r"E\d\d", quoted):
                    continue
                if quoted not in all_ui_strings:
                    problems.append(f"docs/index.html E{num:02d} (lang {lang_idx}) quotes {quoted!r} which is not in texts.rs")
        # Both pages about Fast Boot have a button that opens the BIOS.
        for key in ("FastBootOff", "LastStep"):
            name = re.search(rf'^ +{key}: "([^"]+)", "([^"]+)", "([^"]+)";', texts_rs, flags=re.M)[lang_idx + 1]
            if name not in re.findall(quote_re, rows[9]):
                problems.append(f"docs/index.html E10 (lang {lang_idx}) does not name the button {name!r}")
    return problems


def ways_of_the_program(plan_rs):
    """{(number, board): [key, way, ...]} from Board::way(). The older MSI menu comes first."""
    body = re.search(r"pub fn way\(&self.*?\n    \}\n", plan_rs, flags=re.S)[0]
    windows = re.search(r'const WINDOWS: &str = "([^"]+)"', body)[1]
    number = {"Csm": 1, "FastBoot": 10, "SecureBoot": 19}
    ways = {}
    for board, topic, newer, key, chips in re.findall(
            r'\(("\w+"|_), Topic::(\w+)\)( if self\.newer_msi)? => \("(\w*)", &\[(.*?)\]\)', body):
        names = [windows if name == "WINDOWS" else name.strip('"') for name in chips.split(", ")]
        place = ways.setdefault((number[topic], board.strip('"_')), [key])
        place.insert(len(place) if newer else 1, "|".join(names))
    return ways


def ways_of_the_page(html):
    """The same from WAYS on the project page."""
    body = re.search(r"^var WAYS=\{\n(.*?)^\};", html, flags=re.S | re.M)[1]
    ways = {}
    for number, boards in re.findall(r"^(\d+):\{(.*)\},?$", body, flags=re.M):
        for board, entry in re.findall(r'(\w+|""):\[([^\]]*)\]', boards):
            ways[(int(number), board.strip('"'))] = re.findall(r'"([^"]*)"', entry)
    return ways


def check_bios_ways():
    """The project page and the program name the same menus of the BIOS."""
    program = ways_of_the_program(read("src/win/src/app/plan.rs"))
    page = ways_of_the_page(read("docs/index.html"))
    if len(program) < 11:
        return [f"src/win/src/app/plan.rs: only {len(program)} ways found in Board::way()"]
    return [f"E{number:02d} {board or 'other boards'}: the program says {program.get((number, board))}, "
            f"docs/index.html {page.get((number, board))}"
            for number, board in sorted(program.keys() | page.keys())
            if program.get((number, board)) != page.get((number, board))]


def main():
    tracked = subprocess.run(["git", "ls-files", "*.md", "*.html"], cwd=ROOT, capture_output=True, text=True, check=True)
    paths = [p for p in tracked.stdout.split() if not p.startswith(SKIPPED) and os.path.isfile(os.path.join(ROOT, p))]
    problems = check_links(paths) + check_error_numbers() + check_bios_ways()
    problems += [f"{p}: old name {name}" for p in paths for name in OLD_NAMES if name in read(p)]
    for problem in problems:
        print(problem)
    print(f"{len(paths)} documents checked, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
