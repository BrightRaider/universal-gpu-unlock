# Roadmap & Deferred Ideas

> **Product Principle:** Make Universal GPU Unlock the simplest, most effortless tool available — anyone should be able to set it up, verify it, and recover from issues in plain language with zero prior technical knowledge.

Tracked notes for changes I deliberately held back until active issues settle or real hardware reports arrive.

## Status: `v3.0.2` released (`2026-12-27`)
- **`v3.0.2`** is live on GitHub Releases as a regular release (`latest`), with `Universal-GPU-Unlock.exe` and `Universal_GPU_Unlock_v3.0.2.zip`, replacing the superseded `v3.0.2-test.1` / `v3.0.2-test.2` test builds (C/EFI binaries unchanged since `v3.0.2-test.2`).
- **Closed issues:** `#45`, `#47` / PR `#48`, `#49` (verified passing in both slot orders and with NVLink ON `25.781 GB/s`, `p2p: true` on dual 22 GB RTX 2080 Ti `10DE:1E07`), `#53` (BitLocker Secure Boot order + cold-boot `E02`), `#55` (empty `v3.0.0` report, fixed by pre-filled reports in `v3.0.2`), `#56` (`[I]`/`[R]` `E02` misclassification, fixed since `v3.0.1`), `#60` (no log attached; `v3.0.2` adds optional-update note + pre-filled reports), `#63` (`MSI PRO B650M-P` + `RTX 4060`, unlocked in `#64`, `46 TFLOPS`), `#76` (`RTX 3090`, `104 TFLOPS` / `96%`, ReBAR enabled via Zotac VBIOS update), and `#78` (`RTX 4060`, `ASRock B760M PG Lightning/D4`, `~28 -> ~46 TFLOPS` on `v3.0.2` with Secure Boot ON after disabling BIOS `Fast Boot` / `Ultra Fast Boot`).
- **Active open issues:** **`#41`** (MSI Z390 + RTX 3070, awaiting true `(BOOTX64.EFI)` `[P]` log), **`#50`** (RTX 4070 Laptop `0x2860` `GA605WI`, awaiting CachyOS `BAR0` check), **`#51`** (reopened: `v3.0.1` `E17` + empty `Save log` + 125% DPI Dashboard, awaiting `v3.0.2` report), **`#54`** (RTX A5000 16GB Mobile `10DE:24B6`, `GA104GLM`, awaiting one-click **Request support** from `v3.0.2`), **`#65`** (`RTX 2070 Max-Q` `10DE:1F14`, awaiting real-hardware confirmation on `v3.0.2`), **`#67`** (`RTX 3070 Ti Laptop` `10DE:24E0`, awaiting real-hardware confirmation on `v3.0.2`), and **`#70`** (`RTX 2070 SUPER`, `Gigabyte Z97-D3H-CF`, awaiting `v3.0.2` `mbr2gpt /validate` / `msinfo32` result).

## Planned for `v3.0.3` (zero-terminal diagnostics & pending hardware reports)
- **Always-complete problem reports (`src/win/src/app/jobs.rs`, `report.rs`, `refs #78`, `refs #51`):**
  - Include `pc.boot_number` even for `E10` (`fast_boot`), `E12` (`no_log`), and `E13` (`slept`) — `jobs.rs:296` currently drops it whenever `!pc.failed() && facts.menu.is_none()`.
  - Include `entry_state()` (`Driver####` / `DriverOrder` / `BootNext`) and `partition_encrypted()` on every problem report (not only `E17`), so boards that skip or drop `Driver####` after the first boot can be diagnosed from a single click with zero terminal commands.
  - Show the attached log's date/age and whether it belongs to the current boot or an older start (so an older successful log like `RUN0003.TXT` in `#78` is clearly separated from the current failed boot).
- **`BOOT_LOG_INFO.txt` diagnostics inside `Save log` ZIP (`src/win/src/app/jobs.rs`, `logs.rs`, `refs #78`, `refs #51`):**
  - Append privacy-safe `DriverOrder`, `BootNext`, `Secure Boot`, `last_start`, and boot result code to the existing `BOOT_LOG_INFO.txt` inside `Support_Bundle_*.zip` (no usernames, paths, or serials; no extra file needed).
- **Detect `Fast Boot` / `Ultra Fast Boot` DXE race (`src/win/src/logs.rs`, `refs #78`):**
  - Map `Preflight failed at Alive(): 0x8000000000000003` (`graph=0`) and early `Driver####` runs starting with `SS0=0x0` into a clear **`Fast Boot` (`E10`)** hint (mentioning **ASRock B760M**); evaluate `@Wormix48`'s late `StartImage` retry prototype separately afterwards (remembering `Preflight` deferral and already-armed `Plan C` S3 state).
- **Confirm pending hardware & follow-up issues:**
  - Flip `10DE:1F14` (`#65`) and `10DE:24E0` (`#67`) from "unconfirmed" to verified in docs/`index.html` once real-hardware logs arrive.
  - Check replies from `#51` (`ASRock B550M Pro4`), `#54` (`RTX A5000 Mobile` `10DE:24B6`), `#70` (`Gigabyte Z97-D3H-CF`), `#50` (`GA605WI`), and `#41` (`MSI Z390` S3 wake).
  - Pre-filled `v3.0.2` issue reports (`#78`) and **Share the result** Discussion titles (`#77`) are confirmed working in the wild; still check whether Discussions URL body prefill works.
  - Also clean up superseded remote test tags `v3.0.2-test.1` / `v3.0.2-test.2` only if desired.
- **Turing S3 testing scope (`refs #58`):**
  - Testing in Discussion `#58` covers **SS-rate-only wake stability** (stock Windows driver with `EnableGpuFirmware=1`).
  - **I do not touch TPC topology** (no `tpc_unlock` or disabled-TPC overrides).
  - External evidence: `physicsdolphin/nv-uefi-unlocker#359` (commit `f62ba21`) recorded two `0x133 DPC_WATCHDOG_VIOLATION` crashes ~5–6 min after S3 wake on `RTX 2060 Mobile` (`10DE:1F11`) when bypassing the loader with `tpc_unlock=all-off`, while stock S3 resumed cleanly.
  - No code changes are needed yet; this keeps the scope boundary explicit before publishing a `test/turing-s3` build.
  - **`v3.0.1` `[U]` baseline passed (`2026-12-28`):** `@Solismuchengxue` verified both 22 GB `RTX 2080 Ti` cards (`RUN0003.TXT`, `75.82` / `80.23` TFLOPS peaks, both NVLink links `25.781 GB/s`, classic S3 available; `RUN0001` hung only when BIOS VGA Boot Device and DisplayPort slot disagreed — good note for `#49`). First `[P]` test will run with **SLI off (bridge installed)** before testing SLI on.
- **Distinguish `S0IX_WARN` from Windows-blocked S3 (`src/win/src/win32.rs:457-459`, `logs.rs:658-669`, `refs #58`):**
  - `get_s3_capabilities()` currently flips `s0ix_active = true` whenever `GetPwrCapabilities()` returns `SystemS3 == 0`, even if `fadt.s0ix_fadt` is `false`. Split **Modern Standby (ACPI S0ix)** from **S3 temporarily blocked by Windows/driver**.
- **NVIDIA driver SSD-write bug (`7116722`):** *Removed from `Universal-GPU-Unlock.exe` in `feat/v3.0.3` per scope cleanup (unrelated to the unlock).*
- **Pending field-confirmed tips (add to UI/docs once logs confirm):**
  - **Multi-GPU display slot (`refs #49`, `refs #58`):** keep the monitor cable and BIOS primary VGA boot slot on the same GPU to avoid the `RUN0001` detach hang seen on `HP Z6 G4`.
  - **Gigabyte `F12` vs. `Boot Override` (`refs #82`):** recommend `DEL` -> `Boot Override` instead of `F12` once `v3.0.3-test.1` confirms descriptor pressure on `X570 AORUS XTREME`.
  - **Cleanup on merge (`refs #82`):** fold the 3 minor `v3.0.3-test.1` review items (`Gu.retained` guard in `GuBootFreeAssets()`, `GuReleaseStagedVbiosEfiImage()` on DXE ESC bypass, `desc_size` retry check) when merging `test/issue-82-handoff-memmap`.
- **Real-world BitLocker confirmation (`refs #51`, `refs #80`):**
  - `@NikosDi` manually decrypted the `GPU_UNLOCK` partition (`manage-bde -off`), updated to `v3.0.2` in a single restart, re-enabled Secure Boot, and reported `30 -> 48 TFLOPS` (`+60.0%`). New hardware report `#81` (`RTX 4090`, `ASUS ROG MAXIMUS Z690 EXTREME`, `v3.0.2` USB, `244 TFLOPS`) is also logged across all 7 doc tables.

## Shipped in `v3.0.2` (`2026-12-27`, released)
- **Prefill-vs.-decode one-liner (`refs #63`, `refs #71`, `refs #76`):** Added on green unlocked cards (`Universal-GPU-Unlock.exe`) and inside the Dashboard benchmark box in EN/DE/ZH.
- **Dashboard `Above 4G Decoding + ReBAR` hint (`refs #76`):** Mentions both BIOS settings (+ optional RTX 30 VBIOS update note) with clean text wrapping.
- **Dashboard DPI clamping & scrollbar (`refs #51`):** Keeps the window inside the usable area of its own monitor and adds an auto-hiding vertical scrollbar so `Advanced` stays above the taskbar at 125% DPI.
- **CMP 40HX scope note (`docs/DETAILS*.md`):** Added exclusively under `CMP 40HX` (`10DE:1F0B`).
- **`RTX 3070 Ti Laptop` (`10DE:24E0`, `GA104M`, `refs #67`):** Added in sync across C, Rust, and docs (`93` PCI IDs); marked as not confirmed on real hardware yet.
- **Power-limit fallback (`refs #65`):** Uses `nvmlDeviceGetEnforcedPowerLimit` when `nvmlDeviceGetPowerManagementLimit` returns `None` and prints `n/a` instead of `0` W.
- **`RTX 2070 Mobile / Max-Q Refresh` (`10DE:1F14`, `TU106M`, `refs #65`):** Added in sync across C, Rust, and docs; marked as not confirmed on real hardware yet.
- **One-click "Request support" button (`refs #54`, `refs #65`):** Copies `DevID`, subsystem, driver, power limit, GSP flag, and stock speed from `Offer::WrongCard` without needing terminal commands.
- **Subtle "Prepare again" link (`refs #53`):** Shown in the footer on `Offer::Prepared` and on `Offer::Failed` when `Step::Install` is not already queued (One-Click stays the default).
- **Note that updating is optional when already unlocked (`refs #60`):** Shown on quiet `Offer::Older` / `Offer::Replace` cards when `is_unlocked(pc)` is `true`.
- **Clear message for `Gops(): EFI_NOT_FOUND` (`refs #63`):** Translates `Preflight failed at Gops(): 0x800000000000000e` into a plain-language monitor / dummy-plug hint. Single-GPU headless bypass remains deferred unless a confirmed headless tester requests it.
- **Read-only `mbr2gpt /validate` check & CSM log fix (`refs #70`):** Added on `feat/v3.0.2` after `v3.0.2-test.2` (ships in final `v3.0.2`; never runs `/convert` automatically).
- **Reports that are never empty (`refs #55`, `refs #60`, `refs #75`):** The page on GitHub opens with card, mainboard and error already filled in, only the log needs `Ctrl+V`. A warning about commands from strangers stands below. For **Share the result** I still have to find out if GitHub Discussions takes over a text from the address.
- **Honest first page for RTX 20 without a stick**, and "only with PyTorch" instead of "N/A" in the Dashboard (`refs #51`, `refs #76`).
- **Reports about RTX 20 cards without a stick:** The program asks for administrator rights first, because only then it can read the log and the version on the boot partition of Windows. Why the log was missing in discussion 62 is still open.
- **Encrypted `GPU_UNLOCK` partition and no more `E17` loop (`refs #51`, `refs #53`):** The program recognizes the encryption, removes such a partition too, and offers a USB stick or a finished report after the second start without the menu. Still open: a test on a PC where Windows really encrypted the partition.
- **Second review of `v3.0.2`:** no browser with administrator rights, a clear page for more than one `GPU_UNLOCK` partition, the start time of the kernel for `E17`, identical cards matched by PCI bus, and a Dashboard that fits 1080p at 200%.

## Shipped in `v3.0.0` (originally planned as `v2.7.0`)
- **One-minute video** in English, German and Chinese playing inline at the top of each README.
- **Per-GPU breakdown in `gpu-unlock.exe status [--json]`** (`StatusGpuEntry` + `display_adapters` fallback).
- **Standalone Linux / Multi-Boot guide** (`docs/LINUX.md`, linked from `README*.md`).
- **`> 32 GB` USB stick split and joining it again** (`1 GB` FAT32 + exFAT, clear warning in red, one click that names the drive — live disk-write test still needed on a real `> 32 GB` stick).
- **Mixed-architecture `[I]`, multi-GPU display reconnect & Secure Boot `db` check (`#47` / PR `#48`):** PR `#48` integrated with `alt_gsp_path` deduplication (~80 MiB saved on Ada + Ampere), deferred CSM VBIOS GOP release, UEFI `db` certificate check, RTX 4070 threshold adjustment (`68 -> 72`), and `#47` dual-GPU benchmark; signed test build live on `origin/test/issue-47`.

- **Setup without a USB stick** (`gpu-unlock.exe install internal`): boot menu on the internal `GPU_UNLOCK` partition, started once through `BootNext`.
- **One program with a window instead of batch files and PowerShell windows** (`Universal-GPU-Unlock.exe`, about 1 MB): it checks the PC and shows what matters most at the top, each with one click. Everything else is on the same page. It gets the files of its release from GitHub on a click, or uses the ones next to it.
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

### Watching in the Field After `v3.0.0`
- **Only other PCs can show this:** the post-`c520992e` EFI rebuild on more machines, the RTX 20 way without a partition, other boards (some are known to ignore UEFI entries), BitLocker pause, in-app GitHub update download (needs a release newer than `v3.0.0`), speed values with and without PyTorch on RTX 20/30 cards, and a real `> 32 GB` stick, because I do not own one.
- **Confirm the BIOS `Fast Boot` hint on more boards (`#27`, `#37`):** `LoadOSImageStart = 0` with Fast Boot is only known from one ASUS B550-I. Ask for the value on MSI, ASRock and Gigabyte boards.
- **BIOS ways for MSI, ASRock and Gigabyte:** the names come from the documents of the makers. Correct them when someone reports a different name.

*(Already moved into `v2.6.0`: ZIP-preview warning, Dashboard Remove Auto-Unlock button, motherboard boot-key auto-detection, prefilled phone URL, smart `[1]` update detection while keeping `[1..5]`, support bundle ZIP + clipboard in `[5]`, traffic-light readiness tags, Windows Security / Protection History hints, gentle efficiency tip after `UNLOCKED`, and BrightRaider logo / `og-preview.png` / sibling links.)*

### Maintainability & Engineering
- **Modular split of `src/s3_facs.c` (~3,200 lines):** Separate ACPI table scanning, shadow chain construction, trampoline emission, and telemetry diagnostics into smaller files once active S3 debugging finishes.

### Optional Candidates (only as real need arises)
- **Single deferred DXE unlock in `StartImage()` for `Fast Boot` / `Ultra Fast Boot` boards (`refs #78`):** Revisit only if a second board hits the same `ASRock B760M` timing race (or if `@Wormix48` asks to test a signed build with `Ultra Fast Boot` ON). Instead of unlocking twice (early entry + retry), do **zero** mutations when `Driver####` entry sees `SS0=0x0` or `Alive() graph=0`, and run the single unlock once inside `AdaUnlockHookedStartImage()` right before `bootmgfw.efi` (after firmware GPU DevInit has finished and before `Plan C` S3 arms).
- **S0ix / Modern Standby exploration:** Revisit only when real laptop testers without classic S3 are available to validate logs end-to-end.
- **Opportunistic splits for `src/win/src/install.rs` (~2,700 lines) and `tools/gpu_dashboard.py` (~1,700 lines):** Refactor only alongside real feature work, not purely for style.
- **Optional code signing / package manager distribution** for `Universal-GPU-Unlock.exe` to avoid the Windows SmartScreen warning at the first start (if justified for a free private project).

## Intentionally Out of Scope ("Mache ich bewusst nicht")
Goal: a safe, one-click Tensor-rate unlock on Windows for RTX 20 / 30 / 40 — nothing more.

- **Linux support:** `docs/LINUX.md` stays on disk for reference, but I do not actively advertise or support Linux setups.
- **TPC / SM unlocking:** I do not touch shader/TPC topology (external evidence links `tpc_unlock=all-off` to `0x133` wake crashes).
- **ReBAR / VBIOS changes:** I only check and explain BIOS settings; I never flash VBIOS or modify BAR layout automatically.
- **Extra expert knobs & Dashboard features:** The Dashboard stays a read-only/expert view with no new features; everything normal users need lives in `Universal-GPU-Unlock.exe`.
- **Unrelated driver advisories:** Removed the NVIDIA `7116722` SSD-write warning from `Universal-GPU-Unlock.exe` so the app stays focused on unlocking.

## Code Signing (Separate Step After `v3.0.3`)
- Ask **SignPath** first (note: terms disallow non-open assets such as NVIDIA firmware blobs and bypass-style tooling, so check eligibility up front).
- Fallback option: **Microsoft Artifact Signing** (pricing page lists US\$9.99/month; eligibility for individuals in Germany still needs verification).
- Until signed: submit any false-positive Defender hits directly to Microsoft Security Intelligence as the developer.

## Trigger: Only with real tester hardware & logs
- **Additional PCI IDs (`GTX 16` / `TU11x` or unlisted variants):** Never enable untested device IDs blindly; require a confirmed user hardware report and full `RUN*.TXT` capture first.
