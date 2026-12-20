# Roadmap & Deferred Ideas

> **Product Principle:** Make Universal GPU Unlock the simplest, most effortless tool available — anyone should be able to set it up, verify it, and recover from issues in plain language with zero prior technical knowledge.

Tracked notes for changes I deliberately held back until active issues settle or real hardware reports arrive.

## Trigger: After Issue #45 is confirmed
- Merge `feat/v2.5.1-issue-45` into `main`, tag `v2.6.0`, build the public release archive, publish a new GitHub Release (never overwrite an existing release asset), and remove the temporary `origin/test/issue-45` branch. Note in the release notes that `v2.6.0` includes all `#45` fixes tested in `Issue45_DXE_Safety_Test_v2.5.1.zip`.
- If Issue `#41` supplies the working USB `[P]` `RUN*.TXT` and reveals a clear fix first, fold that fix into `v2.6.0` before tagging.

## Trigger: Right after the public `v2.6.0` release
- **30-second demo GIF / short walkthrough video:** Capture a real reboot (`Setup.bat` -> `[U]`/`[I]` -> `Check-GPU-Unlock.bat` `RESULT: UNLOCKED` + simplified Dashboard with the *Advanced* toggle) and embed it in `README.md` and `docs/index.html`.

## Trigger: `v2.7.0` (only after `#41` and `#45` are closed)

### Simplicity-First Wishlist ("Zero-Knowledge UX")
1. **Detect running `Setup.bat` straight from inside a `.zip`:** Warn immediately (`Right-click -> Extract All`) when started from a Windows Explorer temp ZIP preview folder.
2. **Uninstall auto-unlock directly from Windows:** Add a clear Dashboard button backed by `gpu-unlock.exe uninstall --include-esp` so users never have to hunt down their USB stick just to turn `[I]` off.
3. **Auto-detect motherboard boot-menu key:** Read `Win32_BaseBoard` (`ASUS` -> `F8`, `MSI`/`ASRock` -> `F11`, `Gigabyte`/`Lenovo` -> `F12`, `HP` -> `F9`) and display only the one key needed for this PC.
4. **Prefilled phone link / QR code before reboot:** Offer `brightraider.github.io/universal-gpu-unlock/?lang=<code>&board=<vendor>` so the user sees their exact boot key and boot-menu photo on their phone during restart.
5. **Merge `[1]` and `[2]` into one smart USB button:** Auto-detect whether a stick is empty (set up) or already prepared (update), shrinking the menu from 5 options to 4.
6. **One-click support bundle (`Setup.bat [5]`):** Pack logs + short system summary into one file and copy a ready-to-paste GitHub issue snippet to the clipboard.
7. **Traffic-light readiness summary (green / yellow / red):** Show 3 plain-language status lines at the top of `Setup.bat` and Dashboard (GPU match, Secure Boot/CSM, space for `[I]`).
8. **Make `> 32 GB` USB sticks work out of the box:** Offer to create a 1 GB FAT32 boot partition automatically (with confirmation) instead of telling users to buy a smaller stick.
9. **Friendly Windows Security / Defender guidance:** Replace generic missing-file errors (`gpu-unlock.exe` / `.efi`) with a calm 2-line Protection History guide.
10. **One-time "It worked!" confirmation after first `[I]` reboot:** Optional non-nagging first-boot check so beginners know immediately the unlock succeeded.
11. **Gentle efficiency tip after first `UNLOCKED`:** One-line hint pointing high-wattage cards (e.g. RTX 4090) to the *For AI* preset for cooler, quieter, lower-power runs.

### Maintainability & Engineering
- **Modular split of `src/s3_facs.c` (~3,200 lines):** Separate ACPI table scanning, shadow chain construction, trampoline emission, and telemetry diagnostics into smaller files once active S3 debugging finishes.

### Optional `v2.7.0` Candidates (only as real need arises)
- **S0ix / Modern Standby exploration:** Revisit only when real laptop testers without classic S3 are available to validate logs end-to-end.
- **Opportunistic splits for `src/win/src/install.rs` (~2,700 lines) and `tools/gpu_dashboard.py` (~1,700 lines):** Refactor only alongside real feature work, not purely for style.
- **Per-GPU breakdown in `gpu-unlock.exe status`:** Show individual card state, `ReBAR`, power state, and `Idle Guard` status on multi-GPU systems.
- **Short Linux / Multi-Boot guide:** Standalone doc page covering OS-agnostic UEFI boot without cluttering the Windows-focused `README.md`.
- **Optional code signing / package manager distribution** for `gpu-unlock.exe` to reduce Windows SmartScreen prompts (if justified for a free private project).

## Trigger: Only with real tester hardware & logs
- **Additional PCI IDs (`GTX 16` / `TU11x` or unlisted variants):** Never enable untested device IDs blindly; require a confirmed user hardware report and full `RUN*.TXT` capture first.
