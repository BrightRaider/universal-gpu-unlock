# Roadmap & Deferred Ideas

> **Product Principle:** Make Universal GPU Unlock the simplest, most effortless tool available — anyone should be able to set it up, verify it, and recover from issues in plain language with zero prior technical knowledge.

Tracked notes for changes I deliberately held back until active issues settle or real hardware reports arrive.

## Status: `v3.0.3` released (`2026-12-29`)
- **`v3.0.3`** is a regular release (`latest`), with `Universal-GPU-Unlock.exe` and `Universal_GPU_Unlock_v3.0.3.zip`. The unlock itself is the same as in `v3.0.2`: the two EFI files differ only in version number, build time and signature.
- **Closed issues:** `#45`, `#47` / PR `#48`, `#49` (verified passing in both slot orders and with NVLink ON `25.781 GB/s`, `p2p: true` on dual 22 GB RTX 2080 Ti `10DE:1E07`), `#53` (BitLocker Secure Boot order + cold-boot `E02`), `#55` (empty `v3.0.0` report, fixed by pre-filled reports in `v3.0.2`), `#56` (`[I]`/`[R]` `E02` misclassification, fixed since `v3.0.1`), `#60` (no log attached; `v3.0.2` adds optional-update note + pre-filled reports), `#63` (`MSI PRO B650M-P` + `RTX 4060`, unlocked in `#64`, `46 TFLOPS`), `#76` (`RTX 3090`, `104 TFLOPS` / `96%`, ReBAR enabled via Zotac VBIOS update), `#78` (`RTX 4060`, `ASRock B760M PG Lightning/D4`, `~28 -> ~46 TFLOPS` on `v3.0.2` with Secure Boot ON after disabling BIOS `Fast Boot` / `Ultra Fast Boot`), `#83` (`RTX 4070 Laptop`, stale `E17`, fixed in `v3.0.3`), and `#94` (`RTX 4050 Laptop`, `GPU_UNLOCK` was encrypted by BitLocker, `41 TFLOPS`).
- **Active open issues:** **`#65`** (`RTX 2070 Max-Q` `10DE:1F14`, awaiting real-hardware confirmation on `v3.0.2`), **`#67`** (`RTX 3070 Ti Laptop` `10DE:24E0`, awaiting real-hardware confirmation on `v3.0.2`), **`#70`** (`RTX 2070 SUPER`, `Gigabyte Z97-D3H-CF`, awaiting `v3.0.2` `mbr2gpt /validate` / `msinfo32` result), **`#82`** (`RTX 3090`, `X570 AORUS XTREME`, awaiting the `v3.0.3-test.1` result, not part of `v3.0.3`), **`#85`** (`RTX 3060`, `ASUS TUF GAMING B660M-PLUS WIFI D4`, `v3.0.2` did not unlock, log missing), **`#89`** (`RTX 3080 Ti`, `ASUS PRIME B550M-A AC`, Windows Defender blocked `bin\gpu-unlock.exe` with `os error 225`, a false positive), and **`#93`** (`RTX 4060`, `MSI B760M GAMING PLUS WIFI DDR4`, `E17`, the BIOS dropped the boot entry).
- **Closed without a new log (`2026-12-28`), to be reopened when one arrives:** `#41` (MSI Z390 + RTX 3070), `#50` (RTX 4070 Laptop `0x2860` `GA605WI`), and `#54` (RTX A5000 Mobile `10DE:24B6`, awaiting its details from **Request support**). `#51` is solved (`GPU_UNLOCK` was encrypted by BitLocker).

## Shipped in `v3.0.3` (`2026-12-29`, released)
- **Clearer answers, complete reports and scope cleanup (no C source changes):**
  - Complete problem reports (`pc.boot_number`, `Boot entry` when readable, `GPU_UNLOCK` encryption state, local older-log dates, internal-first log filtering on `E17`, accurate `setup failed` / neutral `UNLOCKED` / `E12` / `E13` phrasing, and failed-rollback version attribution).
  - `BOOT_LOG_INFO.txt` diagnostics (`BootResult`, `SecureBoot`, `LastStartUnix`, `BootEntry`), accurate ESP log parsing, and export-scoped `RUN*.TXT` count/newest filename on **Save log**.
  - Dedicated `FAST_BOOT_RACE` (`E10`) from `Alive() graph=0` only (no standalone `SS0=0x0`), with BIOS button + Ultra Fast Boot hint + way back + update of an older version.
  - `S3_BLOCKED` split from `S0IX_WARN` (including BIOS-disabled S3 hint) and Rust-provided `S3ArmedReport.ui` (`en`/`de`/`zh`) as single source of truth for the Dashboard.
  - Quiet 12 pt pre-restart hints (max 2, prioritized: BitLocker → `ASRock B760M` → Fast Boot → Laptop Hybrid → Modern Standby), quiet `SpeedScopeTip` under the bars, Windows-only README framing, and consistent Hybrid / Restart-first doc wording.
  - A line on the start page if an update did not start at the restart, and `E17` that stays until a log proves the new version (`refs #83`).
  - Right card names on the project page (NVIDIA's own list), before and after for four more cards, and no CMP 90HX in the lists, because its ID `10DE:220D` is not supported.

## Next After `v3.0.3`
- **Open points:**
  - Merge `test/issue-82-handoff-memmap` (`v3.0.3-test.1`, `#82`) once somebody has confirmed it. It changes the boot part for everyone, so the EFI files have to be built and signed again.
  - Flip `10DE:1F14` (`#65`) and `10DE:24E0` (`#67`) from "unconfirmed" to verified in docs/`index.html` once real-hardware logs arrive.
  - Check replies from `#58` (waiting on `[7]` repeat on `v3.0.3-test.7`; full log in [TURING_S3_INVESTIGATION.md](TURING_S3_INVESTIGATION.md)), `#82`, `#85`, `#89`, `#93`, `#96`, `#99`, and `#102`. (`#65`, `#67`, `#70` closed `NOT_PLANNED` after 48 h without reply.)
  - Clean up superseded remote test tags `v3.0.2-test.1` / `v3.0.2-test.2` only if desired.
- **Log files and Hibernate / Fast Startup (not new in `v3.0.3`, planned for `v3.0.4`):**
  - **What happens:** `AdaUnlockDxe.efi` writes `RUN*.TXT`, `ATTEMPT.FLG` and `DXE_PEND.CNT` at every start and does not check whether Windows only comes back from Hibernate (S4) or Fast Startup. Windows keeps both FAT32 partitions mounted during that time: its own boot partition, and `GPU_UNLOCK` too, although it has no drive letter. After the start it goes on with its old view of the files. Restart, a full shutdown and classic sleep (S3) are not affected.
  - **What can go wrong:** the newest log disappears, `AUTOINST.FLG` seems to be there still (a wrong `E17`), or files get damaged. The boot partition of Windows matters most: `[I]` from a USB stick installs there first, and so does the RTX 20 setup without an extra partition.
  - **What I know:** another project got a report about damaged log files on the boot partition of Windows. On my own PC, the only Fast Startup since the setup without a stick left no log, while every full start did. I have no report of damaged files from this project, and I have not reproduced it.
  - **Plan:** write no files at such a start, and first find a safe way to recognize it. Build it together with `#82`, because both need new signed EFI files. Until then, show Fast Startup in the report, and correct "Hibernate is safe" in `DETAILS*.md` and `OPERATIONS_AND_PERSISTENCE.md`.
  - **Also check:** the unlock keeps reserved memory for sleep. If it lies somewhere else at the next start, Windows can refuse to come back from Hibernate (`0xC0000411`).
- **Windows Defender (`refs #89`, app hint implemented locally on `feat/v3.0.4`):** `Universal-GPU-Unlock.exe` now replaces raw `os error 225` errors with a plain-language EN/DE/ZH Protection History restore hint (`T::DefenderBlocked`) in both `Page::Failed` and `add_speed()`. Send the file to Microsoft as a false positive when releasing.
- **Boot entry dropped by the BIOS (`refs #93`):** the program already names the missing entry in the report and offers the USB stick after the second start. Ask whether the PC was restarted or shut down, because a wrong `E17` after Fast Startup looks similar.
- **Duplicate/stale NVIDIA display-adapter registry entries (`refs #96`, implemented locally on `feat/v3.0.4`):** `enumerate_nvidia_display_adapters()` now filters registry subkeys under `Control\Class\{4d36e968-...}` against currently present `VEN_10DE` PCI nodes via `CM_Locate_DevNodeW(..., 0)` (with unfiltered fallback if `cfgmgr32.dll` is unavailable or yields no match), preventing leftover entries from appearing twice in reports or skewing `turing_only()`.
- **Richer `E11` & log-paste reminder in problem reports (`refs #99`, `refs #102`, implemented locally on `feat/v3.0.4`):** Pre-filled problem report URLs now add `Log: <name> (current boot|older start) - press Ctrl+V below.` when a log sits in the clipboard (if it fits `ADDRESS_LIMIT`), include `laptop` / `Fast Startup` in `Settings:` when true, and show a compact `Check:` line (`boot <CODE>` on `E11` plus measured TFLOPS / `%` / verdict) without attributing metrics across versions or leaking them onto foreign-PC logs.
- **7 missing GeForce Laptop PCI IDs + `logs.rs:618` + `build.rs` (`refs #58`, `refs #109`, implemented locally on `feat/v3.0.4`):** Added `0x24A0` (`RTX 3070 Ti Laptop`, `#109` pre-release `v3.0.4-test.1`), `0x24DD` (`RTX 3070 Laptop`), `0x1E90`/`0x1ED0` (`RTX 2080 Laptop`), `0x1F10`/`0x1F50` (`RTX 2070 Laptop`), and `0x1F51` (`RTX 2060 Laptop`) — now `100` PCI IDs total (`27` Ada, `42` Ampere, `31` Turing). Also removed the `post-FLR SEC2 reset released` false-positive `UNLOCKED` check (`logs.rs:618`) and stripped `-test` suffixes for `rc.exe` (`build.rs:58`).
- **Turing S3 testing scope (`refs #58`):**
  - Full timeline, build hashes, register diffs, and next-step decision tree live in [TURING_S3_INVESTIGATION.md](TURING_S3_INVESTIGATION.md) (`v3.0.3-test.2`..`test.7`, `RUN0004`..`RUN0015`).
  - Testing in Discussion `#58` covers **SS-rate-only wake stability** (stock Windows driver with `EnableGpuFirmware=1`); **I do not touch TPC topology** (`tpc_unlock` or disabled-TPC overrides).
  - **`v3.0.3-test.6` `[7]` (`RUN0012`)** achieved the first unlocked Turing S3 resume to desktop (`flrs=0`, 3 cold registers restored: `0x001418`, `0x110608`, `0x110624`; `2D:00.0` logged a `0x117` TDR with auto `PF FLR`). **`v3.0.3-test.7` `[8]` (`RUN0014`)** added `ShadowFACS` read-only probe and hit `0x10E` again; next step is repeating `[7]` once to separate `ShadowFACS` interference from `RUN0012` flakiness.
  - External evidence: `physicsdolphin/nv-uefi-unlocker#359` (commit `f62ba21`) recorded two `0x133 DPC_WATCHDOG_VIOLATION` crashes ~5–6 min after S3 wake on `RTX 2060 Mobile` (`10DE:1F11`) when bypassing the loader with `tpc_unlock=all-off`, while stock S3 resumed cleanly.
  - **`v3.0.1` `[U]` baseline passed (`2026-12-28`):** `@Solismuchengxue` verified both 22 GB `RTX 2080 Ti` cards (`RUN0003.TXT`, `75.82` / `80.23` TFLOPS peaks, both NVLink links `25.781 GB/s`, classic S3 available; `RUN0001` hung only when BIOS VGA Boot Device and DisplayPort slot disagreed — good note for `#49`). First `[P]` test runs with **SLI off (bridge installed)** before testing SLI on.
- **Pending field-confirmed tips (add to UI/docs once logs confirm):**
  - **Multi-GPU display slot (`refs #49`, `refs #58`):** keep the monitor cable and BIOS primary VGA boot slot on the same GPU to avoid the `RUN0001` detach hang seen on `HP Z6 G4`.
  - **Gigabyte `F12` vs. `Boot Override` (`refs #82`):** recommend `DEL` -> `Boot Override` instead of `F12` once `v3.0.3-test.1` confirms descriptor pressure on `X570 AORUS XTREME`.
  - **Cleanup on merge (`refs #82`):** fold the 3 minor `v3.0.3-test.1` review items (`Gu.retained` guard in `GuBootFreeAssets()`, `GuReleaseStagedVbiosEfiImage()` on DXE ESC bypass, `desc_size` retry check) when merging `test/issue-82-handoff-memmap`.
- **Real-world BitLocker confirmation (`refs #51`, `refs #80`):**
  - `@NikosDi` manually decrypted the `GPU_UNLOCK` partition (`manage-bde -off`), updated to `v3.0.2` in a single restart, re-enabled Secure Boot, and reported `30 -> 48 TFLOPS` (`+60.0%`). The verified hardware reports up to `#95` are logged across all 7 doc tables.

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
