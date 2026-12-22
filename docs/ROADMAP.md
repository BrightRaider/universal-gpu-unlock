# Roadmap & Deferred Ideas

> **Product Principle:** Make Universal GPU Unlock the simplest, most effortless tool available — anyone should be able to set it up, verify it, and recover from issues in plain language with zero prior technical knowledge.

Tracked notes for changes I deliberately held back until active issues settle or real hardware reports arrive.

## Status: `v2.6.0` released (`2026-12-21`) & `#45` closed
- `v2.6.0` (`a96e430`) is live on GitHub Releases (includes all `#45` safety fixes). `#45` is closed (`completed`) and `origin/test/issue-45` has been removed.
- Active open issues: **`#41`** (awaiting `@ArinMn`'s `v2.5.0` ESP log) and **`#47` / PR `#48`** (awaiting `@ECR-S`'s test of the signed `feat/v2.7.0` overlay on `origin/test/issue-47`).

## Trigger: Right after the public `v2.6.0` release
- **30-second demo GIF / short walkthrough video:** Capture a real reboot (`Setup.bat` -> `[U]`/`[I]` -> `Check-GPU-Unlock.bat` `RESULT: UNLOCKED` + simplified Dashboard with the *Advanced* toggle) and embed it in `README.md` and `docs/index.html`.

## `v3.0.0` (planned as `v2.7.0`, branch `feat/v2.7.0`)

### Built, not released yet
- **Per-GPU breakdown in `gpu-unlock.exe status [--json]`** (`StatusGpuEntry` + `display_adapters` fallback).
- **Standalone Linux / Multi-Boot guide** (`docs/LINUX.md`, linked from `README*.md`).
- **`> 32 GB` USB stick split + trilingual restore tool** (`Setup-AdaUnlock.ps1` `1 GB` FAT32 + exFAT split with clear erase warning & typed confirmation, plus `tools\Restore-USB-Stick.bat/.ps1` with `-DryRun` and `same`-drive guard — live disk-write test still needed on a real `> 32 GB` stick).
- **Mixed-architecture `[I]`, multi-GPU display reconnect & Secure Boot `db` check (`#47` / PR `#48`):** PR `#48` integrated with `alt_gsp_path` deduplication (~80 MiB saved on Ada + Ampere), deferred CSM VBIOS GOP release, UEFI `db` certificate check, RTX 4070 threshold adjustment (`68 -> 72`), and `#47` dual-GPU benchmark; signed test build live on `origin/test/issue-47`.

- **Setup without a USB stick** (`gpu-unlock.exe install internal`): boot menu on the internal `GPU_UNLOCK` partition, started once through `BootNext`.
- **One button:** `Setup.bat` checks the PC and offers one thing to do. Everything else is under *More*.
- **No `I` and no `INSTALL`** after a confirmed setup: the boot menu installs by itself after 10 seconds, once.
- **Result window** in Windows after the restart, later only if a start ran without the unlock.
- **Straight into the BIOS**, with the steps and a QR code for the phone.
- **Update with one click** from the Dashboard or with `U` in the setup.
- **Undo everything** (`Setup.bat [7]`), including the partition.
- **BIOS `Fast Boot` hint (`#27`, `#37`):** new result code `FAST_BOOT` from Kernel-Boot event 30, shown by the check, the Dashboard and the `DriverOrder` diagnostics.

- **Speed test without Python** (`gpu-unlock.exe speed`, `verify --builtin`), one result per card.
- **Error numbers `E01` to `E22`** in the boot menu, the check, the setup and the result window, explained on the project page.
- **Setup help:** Secure Boot steps, offer to make room for the automatic unlock, `Setup.bat [6]` for the restore tool.
- **Dashboard:** remembers the locked speed by itself, *Copy Result* shows before and after.
- **Logo and icon** in the Dashboard, `gpu-unlock.exe` and `docs/technical.html`.
- **Document test** `tests/check_docs.py` for links, headings, old project names and error numbers.

### Remaining before `v3.0.0`
1. **Setup without a USB stick on more PCs:** the update, the countdown, the result window and S3 sleep work on my PC (MSI MEG X570 ACE, RTX 4090, 2026-12-22). Still open: a first setup that has to create the partition, and other MSI and ASRock boards, which are known to ignore some UEFI entries. Then update `README*.md` and the project page, which still describe the USB stick only.
2. **One start without the unlock** (`tools\Toggle-DXE-Bypass.bat`, or `[S]` if no automatic unlock is installed) to measure a locked card with the built-in speed test. Its limits for a locked card come from NVIDIA's figures so far.
3. **Public beta** as a pre-release. It should also bring speed values with and without PyTorch from other cards, because I could only compare the two on my RTX 4090. I do not own a `> 32 GB` stick, so the split and `Setup.bat [6]` need a volunteer with an empty one.

### After `v3.0.0`
- **Live test of the update** (needs a release newer than `v3.0.0`) and of *Undo everything* on a real PC.
- **Confirm the BIOS `Fast Boot` hint on more boards (`#27`, `#37`):** `LoadOSImageStart = 0` with Fast Boot is only known from one ASUS B550-I. Ask for the value on MSI, ASRock and Gigabyte boards.
- **Secure Boot steps for MSI and Gigabyte:** these boards get the general menu path until someone confirms the exact names.

*(Already moved into `v2.6.0`: ZIP-preview warning, Dashboard Remove Auto-Unlock button, motherboard boot-key auto-detection, prefilled phone URL, smart `[1]` update detection while keeping `[1..5]`, support bundle ZIP + clipboard in `[5]`, traffic-light readiness tags, Windows Security / Protection History hints, gentle efficiency tip after `UNLOCKED`, and BrightRaider logo / `og-preview.png` / sibling links.)*

### Maintainability & Engineering
- **Modular split of `src/s3_facs.c` (~3,200 lines):** Separate ACPI table scanning, shadow chain construction, trampoline emission, and telemetry diagnostics into smaller files once active S3 debugging finishes.

### Optional Candidates (only as real need arises)
- **S0ix / Modern Standby exploration:** Revisit only when real laptop testers without classic S3 are available to validate logs end-to-end.
- **Opportunistic splits for `src/win/src/install.rs` (~2,700 lines) and `tools/gpu_dashboard.py` (~1,700 lines):** Refactor only alongside real feature work, not purely for style.
- **Optional code signing / package manager distribution** for `gpu-unlock.exe` to reduce Windows SmartScreen prompts (if justified for a free private project).

## Trigger: Only with real tester hardware & logs
- **Additional PCI IDs (`GTX 16` / `TU11x` or unlisted variants):** Never enable untested device IDs blindly; require a confirmed user hardware report and full `RUN*.TXT` capture first.
