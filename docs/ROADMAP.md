# Roadmap & Deferred Ideas

> **Product Principle:** Make Universal GPU Unlock the simplest, most effortless tool available — anyone should be able to set it up, verify it, and recover from issues in plain language with zero prior technical knowledge.

Tracked notes for changes I deliberately held back until active issues settle or real hardware reports arrive.

## Status: `v2.6.0` released (`2026-12-21`) — `v3.0.0` ready for release
- `v2.6.0` (`a96e430`) is live on GitHub Releases (includes all `#45` safety fixes). `#45` and `#47` / PR `#48` are closed; `origin/test/issue-45` has been removed.
- Active open issues: **`#41`** (awaiting `@ArinMn`'s true `(BOOTX64.EFI)` `[P]` log), **`#49`** (verified passing in both slot orders on dual 22 GB RTX 2080 Ti; fix ported to `feat/v2.7.0` in `e2403a9a`, optional NVLink check), and **`#50`** (RTX 4070 Laptop `0x2860` `GA605WI`, awaiting CachyOS `BAR0` check; `s3_facs.c` UB and `logs.rs` freshness fixed in `c520992e`).

## Trigger: Right after the public `v2.6.0` release
- **30-second demo GIF / short walkthrough video:** Capture a real setup (`Universal-GPU-Unlock.exe`: **Unlock my card**, one restart with the 5-second countdown, "Your card is unlocked" with the speed bars) and embed it in `README.md` and `docs/index.html`.

## `v3.0.0` (planned as `v2.7.0`, branch `feat/v2.7.0`)

### Built, not released yet
- **Per-GPU breakdown in `gpu-unlock.exe status [--json]`** (`StatusGpuEntry` + `display_adapters` fallback).
- **Standalone Linux / Multi-Boot guide** (`docs/LINUX.md`, linked from `README*.md`).
- **`> 32 GB` USB stick split and joining it again** (`1 GB` FAT32 + exFAT, clear warning in red, one click that names the drive — live disk-write test still needed on a real `> 32 GB` stick).
- **Mixed-architecture `[I]`, multi-GPU display reconnect & Secure Boot `db` check (`#47` / PR `#48`):** PR `#48` integrated with `alt_gsp_path` deduplication (~80 MiB saved on Ada + Ampere), deferred CSM VBIOS GOP release, UEFI `db` certificate check, RTX 4070 threshold adjustment (`68 -> 72`), and `#47` dual-GPU benchmark; signed test build live on `origin/test/issue-47`.

- **Setup without a USB stick** (`gpu-unlock.exe install internal`): boot menu on the internal `GPU_UNLOCK` partition, started once through `BootNext`.
- **One program with a window instead of batch files and PowerShell windows** (`Universal-GPU-Unlock.exe`, less than 1 MB): it checks the PC and shows what matters most at the top, each with one click. Everything else is on the same page. It gets the files of its release from GitHub on a click, or uses the ones next to it.
- **No `I`, no `INSTALL` and only one restart** after a confirmed setup: a black screen counts down 5 seconds, installs and unlocks in the same start, once. It stops by itself if CSM is on.
- **RTX 20 without an extra partition:** the boot partition of Windows is enough.
- **BIOS help for each mainboard** (ASUS, MSI, ASRock, Gigabyte), after everything else is prepared, and a BitLocker pause for the restart.
- **Finished reports:** **Report the problem** and **Share the result** write the text for GitHub, the user sends it.
- **The way back:** `v2.6.0`, `v2.5.0` and `v2.4.1` are included, with one button back to `v2.6.0` if it worked on this PC.
- **Multi-GPU order (`#49`):** the card with the monitor first.
- **Nothing stays behind in Windows:** no program, no autostart entry and no window that opens by itself. The program shows the result when you open it.
- **Update with one click** in the program. It never updates by itself.
- **Remove the unlock** with one button, including the partition and the Windows settings.
- **A simple start page:** every button says what it does, the switches stand in one line each.
- **BIOS `Fast Boot` hint (`#27`, `#37`):** new result code `FAST_BOOT` from Kernel-Boot event 30, shown by the check, the Dashboard and the `DriverOrder` diagnostics.

- **Speed test without Python** (`gpu-unlock.exe speed`, `verify --builtin`), one result per card. Checked on my RTX 4090 with and without the unlock (99% and 49%).
- **Error numbers `E01` to `E22`** in the boot menu, the check and the setup, explained on the project page.
- **Setup help:** another drive for the partition, or a USB stick instead.
- **Dashboard:** remembers the locked speed by itself, *Copy Result* shows before and after.
- **Logo and icon** in both programs, the Dashboard and `docs/technical.html`, and links to my other projects in the program, with a small strip about BrightRaider.
- **Document test** `tests/check_docs.py` for links, headings, old project names and error numbers.

### Remaining before `v3.0.0`
1. **Quick real-PC sanity check of the latest boot build (`c520992e`) on my PC** (MSI MEG X570 ACE, RTX 4090): earlier final builds already passed the one-restart update, S3 sleep (`241.5 TFLOPS`), undo, fresh partition, and going back to `v2.6.0`.
2. **Release `v3.0.0` directly as a regular release** (same as `v2.0.0`–`v2.6.0`, no pre-release label), with the single honest `Not yet tested on hardware` line tucked inside `<details>`.

**Only other PCs can show this:** the RTX 20 way without a partition, other boards (some are known to ignore UEFI entries), BitLocker, speed values with and without PyTorch from other cards, and a `> 32 GB` stick, because I do not own one.

### After `v3.0.0`
- **Live test of the update** (needs a release newer than `v3.0.0`). *Remove the unlock* worked on my PC.
- **Confirm the BIOS `Fast Boot` hint on more boards (`#27`, `#37`):** `LoadOSImageStart = 0` with Fast Boot is only known from one ASUS B550-I. Ask for the value on MSI, ASRock and Gigabyte boards.
- **BIOS ways for MSI, ASRock and Gigabyte:** the names come from the documents of the makers. Correct them when someone reports a different name.

*(Already moved into `v2.6.0`: ZIP-preview warning, Dashboard Remove Auto-Unlock button, motherboard boot-key auto-detection, prefilled phone URL, smart `[1]` update detection while keeping `[1..5]`, support bundle ZIP + clipboard in `[5]`, traffic-light readiness tags, Windows Security / Protection History hints, gentle efficiency tip after `UNLOCKED`, and BrightRaider logo / `og-preview.png` / sibling links.)*

### Maintainability & Engineering
- **Modular split of `src/s3_facs.c` (~3,200 lines):** Separate ACPI table scanning, shadow chain construction, trampoline emission, and telemetry diagnostics into smaller files once active S3 debugging finishes.

### Optional Candidates (only as real need arises)
- **S0ix / Modern Standby exploration:** Revisit only when real laptop testers without classic S3 are available to validate logs end-to-end.
- **Opportunistic splits for `src/win/src/install.rs` (~2,700 lines) and `tools/gpu_dashboard.py` (~1,700 lines):** Refactor only alongside real feature work, not purely for style.
- **Optional code signing / package manager distribution** for `Universal-GPU-Unlock.exe` to avoid the Windows SmartScreen warning at the first start (if justified for a free private project).

## Trigger: Only with real tester hardware & logs
- **Additional PCI IDs (`GTX 16` / `TU11x` or unlisted variants):** Never enable untested device IDs blindly; require a confirmed user hardware report and full `RUN*.TXT` capture first.
