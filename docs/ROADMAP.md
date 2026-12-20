# Roadmap & Deferred Ideas

> **Product Principle:** Make Universal GPU Unlock the simplest, most effortless tool available — anyone should be able to set it up, verify it, and recover from issues in plain language with zero prior technical knowledge.

Tracked notes for changes I deliberately held back until active issues settle or real hardware reports arrive.

## Trigger: After Issue #45 is confirmed
- Merge `feat/v2.5.1-issue-45` into `main`, tag `v2.6.0`, build the public release archive, publish a new GitHub Release (never overwrite an existing release asset), and remove the temporary `origin/test/issue-45` branch. Note in the release notes that `v2.6.0` includes all `#45` fixes tested in `Issue45_DXE_Safety_Test_v2.5.1.zip`.
- If Issue `#41` supplies the working USB `[P]` `RUN*.TXT` and reveals a clear fix first, fold that fix into `v2.6.0` before tagging.

## Trigger: Right after the public `v2.6.0` release
- **30-second demo GIF / short walkthrough video:** Capture a real reboot (`Setup.bat` -> `[U]`/`[I]` -> `Check-GPU-Unlock.bat` `RESULT: UNLOCKED` + simplified Dashboard with the *Advanced* toggle) and embed it in `README.md` and `docs/index.html`.

## Trigger: `v2.7.0` (only after `#41` and `#45` are closed)

### Implemented on `feat/v2.7.0` (awaiting real `> 32 GB` stick test / `v2.6.0` ship)
- **Per-GPU breakdown in `gpu-unlock.exe status [--json]`** (`StatusGpuEntry` + `display_adapters` fallback).
- **Standalone Linux / Multi-Boot guide** (`docs/LINUX.md`, linked from `README*.md`).
- **`> 32 GB` USB stick split + trilingual restore tool** (`Setup-AdaUnlock.ps1` `1 GB` FAT32 + exFAT split with clear erase warning & typed confirmation, plus `tools\Restore-USB-Stick.bat/.ps1` with `-DryRun` and `same`-drive guard — live disk-write test still needed on a real `> 32 GB` stick).

### Remaining for `v2.7.0`
*(Already moved into `v2.6.0`: ZIP-preview warning, Dashboard Remove Auto-Unlock button, motherboard boot-key auto-detection, prefilled phone URL, smart `[1]` update detection while keeping `[1..5]`, support bundle ZIP + clipboard in `[5]`, traffic-light readiness tags, Windows Security / Protection History hints, gentle efficiency tip after `UNLOCKED`, and BrightRaider logo / `og-preview.png` / sibling links.)*
1. **Live hardware test of `> 32 GB` USB split & `Restore-USB-Stick.bat`** on a real `> 32 GB` USB drive before shipping.
2. **Optional full `[1]` + `[2]` menu merge:** Only consider if menu numbers across docs, `uefi_lang.h`, and issue templates are updated together.

### Maintainability & Engineering
- **Modular split of `src/s3_facs.c` (~3,200 lines):** Separate ACPI table scanning, shadow chain construction, trampoline emission, and telemetry diagnostics into smaller files once active S3 debugging finishes.

### Optional `v2.7.0` Candidates (only as real need arises)
- **S0ix / Modern Standby exploration:** Revisit only when real laptop testers without classic S3 are available to validate logs end-to-end.
- **Opportunistic splits for `src/win/src/install.rs` (~2,700 lines) and `tools/gpu_dashboard.py` (~1,700 lines):** Refactor only alongside real feature work, not purely for style.
- **Optional code signing / package manager distribution** for `gpu-unlock.exe` to reduce Windows SmartScreen prompts (if justified for a free private project).

## Trigger: Only with real tester hardware & logs
- **Additional PCI IDs (`GTX 16` / `TU11x` or unlisted variants):** Never enable untested device IDs blindly; require a confirmed user hardware report and full `RUN*.TXT` capture first.
