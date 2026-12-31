# SPDX-License-Identifier: GPL-2.0-only
"""Checks the documents: local links and anchors, old project names, and the error numbers.

Checks the repository and extracted packages offline. Links to other sites are not opened.
"""
import os
from pathlib import Path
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
        "Hybrid", "Dynamic", "Discrete", "Yes", "No", "Custom", "Key Management", "db", "Authorized Signatures",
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


def check_release_docs(check_bin):
    problems = []
    def hardware_refs(path):
        rows = "\n".join(line for line in read(path).splitlines() if line.startswith("|"))
        return set(re.findall(r"universal-gpu-unlock/((?:issues|discussions)/\d+)", rows))
    refs = hardware_refs("README.md")
    for path in ("docs/README.de.md", "docs/README.zh-CN.md", "docs/DETAILS.md",
                 "docs/DETAILS.de.md", "docs/DETAILS.zh-CN.md"):
        for ref in sorted(refs - hardware_refs(path)):
            problems.append(f"{path}: missing hardware reference {ref}")
    # The catalog has one primary and one additional result per model.
    # Check all new reports since the 3.1 hardware catalog was introduced.
    for path in ("docs/technical.html", "docs/hardware.json", "docs/index.html", "docs/HARDWARE.md"):
        body = read(path)
        for ref in sorted(refs):
            if int(ref.split("/")[-1]) >= 115 and not re.search("/" + ref + r"\b", body):
                problems.append(f"{path}: missing hardware reference {ref}")
    version = re.search(r'^version\s*=\s*"([^"]+)"', read("src/win/Cargo.toml"), re.M).group(1)
    firmware = re.search(r'^#define GU_VERSION_TAG\s+"([^"]+)"', read("bin/version.h"), re.M).group(1)
    if firmware != "v" + version or read("src/version.h") != read("bin/version.h"):
        problems.append("Release version mismatch between Windows and the firmware headers")
    guide = "docs/WINDOWS_" + ".".join(version.split(".")[:2]) + ".md"
    checks = {
        "DOCUMENTATION.md": [f"**Windows version** v{version}", f"**Signed firmware** {firmware}"],
        "CHANGELOG.md": [f"## [v{version}]"],
        "docs/index.html": [f'var VERSION="{version}"'],
        guide: [f"# Windows {version}", firmware],
    }
    # The READMEs show the version in the release badge.
    for path in ("docs/DETAILS.md", "docs/DETAILS.de.md", "docs/DETAILS.zh-CN.md", "docs/technical.html"):
        label = "Windows 应用" if path.endswith(".zh-CN.md") else "Windows"
        checks[path] = [f"{label} {version}", firmware.lstrip("v")]
    for path, markers in checks.items():
        doc = read(path) if os.path.isfile(os.path.join(ROOT, path)) else ""
        for marker in markers:
            if marker not in doc:
                problems.append(f"{path} lacks the current release reference {marker}")
    if check_bin:
        for name in ("README.md", "DOCUMENTATION.md", "CHANGELOG.md"):
            original = Path(ROOT, name)
            copy = Path(ROOT, "bin", name)
            if not copy.is_file() or original.read_bytes() != copy.read_bytes():
                problems.append(f"bin/{name} is missing or out of date")
    return problems


def main():
    if os.path.exists(os.path.join(ROOT, ".git")):
        tracked = subprocess.run(["git", "ls-files", "-z", "*.md", "*.html"], cwd=ROOT, capture_output=True, check=True)
        files = set(tracked.stdout.decode("utf-8").split("\0"))
        files.add("docs/HARDWARE.md")
        files.update("docs/" + p.name for p in Path(ROOT, "docs").glob("WINDOWS_*.md"))
    else:
        files = set()
        for folder, dirs, names in os.walk(ROOT):
            dirs[:] = [d for d in dirs if d not in (".git", "bin", "target", "scratch", "__pycache__")]
            for name in names:
                if name.endswith((".md", ".html")):
                    files.add(os.path.relpath(os.path.join(folder, name), ROOT).replace(os.sep, "/"))
    paths = sorted(p for p in files if p and not p.startswith(SKIPPED) and os.path.isfile(os.path.join(ROOT, p)))
    problems = check_links(paths) + check_error_numbers() + check_bios_ways()
    problems += check_release_docs("--check-bin" in sys.argv or not os.path.exists(os.path.join(ROOT, ".git")))
    problems += [f"{p}: old name {name}" for p in paths for name in OLD_NAMES if name in read(p)]
    for problem in problems:
        print(problem)
    print(f"{len(paths)} documents checked, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
