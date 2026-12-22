# Roadmap & Deferred Ideas

> **Product Principle:** Make Universal GPU Unlock the simplest, most effortless tool available — anyone should be able to set it up, verify it, and recover from issues in plain language with zero prior technical knowledge.

Tracked notes for changes I deliberately held back until active issues settle or real hardware reports arrive.

## Status: `v2.6.0` released (`2026-12-21`) & `#45` closed
- `v2.6.0` (`a96e430`) is live on GitHub Releases (includes all `#45` safety fixes). `#45` is closed (`completed`) and `origin/test/issue-45` has been removed.
- Active open issues: **`#41`** (awaiting `@ArinMn`'s `v2.5.0` ESP log) and **`#47` / PR `#48`** (awaiting `@ECR-S`'s test of the signed `feat/v2.7.0` overlay on `origin/test/issue-47`).

## Trigger: Right after the public `v2.6.0` release
- **30-second demo GIF / short walkthrough video:** Capture a real reboot (`Setup.bat` -> `[U]`/`[I]` -> `Check-GPU-Unlock.bat` `RESULT: UNLOCKED` + simplified Dashboard with the *Advanced* toggle) and embed it in `README.md` and `docs/index.html`.

## Trigger: `v2.7.0` (after `#41` and `#47` settle)

### Implemented on `feat/v2.7.0` (unreleased)
- **Per-GPU breakdown in `gpu-unlock.exe status [--json]`** (`StatusGpuEntry` + `display_adapters` fallback).
- **Standalone Linux / Multi-Boot guide** (`docs/LINUX.md`, linked from `README*.md`).
- **`> 32 GB` USB stick split + trilingual restore tool** (`Setup-AdaUnlock.ps1` `1 GB` FAT32 + exFAT split with clear erase warning & typed confirmation, plus `tools\Restore-USB-Stick.bat/.ps1` with `-DryRun` and `same`-drive guard — live disk-write test still needed on a real `> 32 GB` stick).
- **Mixed-architecture `[I]`, multi-GPU display reconnect & Secure Boot `db` check (`#47` / PR `#48`):** PR `#48` integrated with `alt_gsp_path` deduplication (~80 MiB saved on Ada + Ampere), deferred CSM VBIOS GOP release, UEFI `db` certificate check, RTX 4070 threshold adjustment (`68 -> 72`), and `#47` dual-GPU benchmark; signed test build live on `origin/test/issue-47`.

- **Setup without a USB stick** (`gpu-unlock.exe install internal`, new choice in `Setup.bat [1]`): boot menu on the internal `GPU_UNLOCK` partition, started once through `BootNext`.
- **BIOS `Fast Boot` hint (`#27`, `#37`):** new result code `FAST_BOOT` from Kernel-Boot event 30, shown by the check, the Dashboard and the `DriverOrder` diagnostics.

### Remaining for `v2.7.0`
0. **Live test of the setup without a USB stick:** first on my RTX 4090 PC, then on MSI and ASRock boards, which are known to ignore some UEFI entries. After that, update `README*.md` and the project page, which still describe the USB stick only.
*(Already moved into `v2.6.0`: ZIP-preview warning, Dashboard Remove Auto-Unlock button, motherboard boot-key auto-detection, prefilled phone URL, smart `[1]` update detection while keeping `[1..5]`, support bundle ZIP + clipboard in `[5]`, traffic-light readiness tags, Windows Security / Protection History hints, gentle efficiency tip after `UNLOCKED`, and BrightRaider logo / `og-preview.png` / sibling links.)*
1. **Live hardware test of `> 32 GB` USB split & `Restore-USB-Stick.bat`** on a real `> 32 GB` USB drive before shipping.
2. **Finish BrightRaider logo/icon integration:**
   - Replace the default Tkinter feather icon in `tools/gpu_dashboard.py` with the BrightRaider logo (window titlebar & taskbar).
   - Add favicon, OpenGraph meta tags, and header logo to `docs/technical.html`.
   - Embed a multi-size `.ico` icon in `bin/gpu-unlock.exe` via `rc.exe` in `src/win/build.rs` (zero new Cargo crates).
3. **Board-specific Secure Boot `db` guide in `Setup.bat [1]`:** Trigger only when the new UEFI `db` check confirms `AdaUnlock_SecureBoot.cer` is missing, showing the exact 3-line BIOS steps for the detected board brand (ASUS, MSI, ASRock, Gigabyte).
4. **Architecture-aware `[I]` space pre-check (`Setup.bat [1]`):** Calculate the real required space (`~30 MB` Turing, `~85 MB` Ada/Ampere, `~115 MB` Ada/Ampere + Turing) and offer `Setup.bat [3]` directly before reboot when free space is short.
5. **Confirm the BIOS `Fast Boot` hint on more boards (`#27`, `#37`):** the hint is built in, but `LoadOSImageStart = 0` with Fast Boot is only known from one ASUS B550-I. Ask for the value on MSI, ASRock and Gigabyte boards. Also consider a concise Windows Fast Startup warning when detected.
6. **Auto-captured Stock -> Unlocked card & *Copy Result* upgrade:** Remember Stock benchmarks automatically when `boot_result` is `NOT UNLOCKED` and turn *Copy Result* into a clean `Stock -> Unlocked (+XX%)` summary.
7. **Multi-GPU check loop in `Check-GPU-Unlock.bat`:** Measure and print each supported card individually (parity with `gpu-unlock.exe status` and `#47`).
8. **Link `Restore-USB-Stick.bat` from `Setup.bat`:** Make the `> 32 GB` undo tool reachable from the menu instead of only inside `tools\`.
9. **Lightweight doc link & anchor test:** Check local Markdown links/anchors and stale repo names (e.g. `PboStudio` -> `CoreCurve`) alongside `tests/check_device_id_sync.py`.
10. **Optional full `[1]` + `[2]` menu merge:** Only consider if menu numbers across docs, `uefi_lang.h`, and issue templates are updated together.

### Maintainability & Engineering
- **Modular split of `src/s3_facs.c` (~3,200 lines):** Separate ACPI table scanning, shadow chain construction, trampoline emission, and telemetry diagnostics into smaller files once active S3 debugging finishes.

### Optional `v2.7.0` Candidates (only as real need arises)
- **Terminal ASCII QR code for the prefilled phone guide** (nice-to-have only if implemented cleanly with zero heavy dependencies).
- **S0ix / Modern Standby exploration:** Revisit only when real laptop testers without classic S3 are available to validate logs end-to-end.
- **Opportunistic splits for `src/win/src/install.rs` (~2,700 lines) and `tools/gpu_dashboard.py` (~1,700 lines):** Refactor only alongside real feature work, not purely for style.
- **Optional code signing / package manager distribution** for `gpu-unlock.exe` to reduce Windows SmartScreen prompts (if justified for a free private project).

## Trigger: Only with real tester hardware & logs
- **Additional PCI IDs (`GTX 16` / `TU11x` or unlisted variants):** Never enable untested device IDs blindly; require a confirmed user hardware report and full `RUN*.TXT` capture first.
