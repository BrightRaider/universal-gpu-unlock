# Roadmap & Deferred Ideas

> **Product Principle:** Make Universal GPU Unlock the simplest, most effortless tool available — anyone should be able to set it up, verify it, and recover from issues in plain language with zero prior technical knowledge.

Tracked notes for changes I deliberately held back until active issues settle or real hardware reports arrive.

## Next versions
**`v3.1.1`** (`2027-01-02`) is the current release.

- **`v3.1.1`:** only errors that people reported after `v3.1.0`: the automatic setup on laptops that 3.1.0 still stopped with E01 (confirmed in `#144` and `#135`, `refs #121`), laptops learn about **Keep the card awake** right after the setup (`refs #149`), PCs with two cards that stopped for no reason (`refs #176`, `refs #177`), a setup that stopped at its new partition (`refs #154`, `refs #165`, `refs #171`), damaged files (`refs #147`), two more laptop cards (`refs #151`, `refs #156`, `refs #158`), the CMP 90HX (`refs #163`) and clearer reports (`refs #153`, `refs #174`).
- **`v3.2.0`:**
  - **A shorter start page on GitHub:** the files of the package move into one folder and the documents into `docs/`. Inside the ZIP nothing changes.
  - **Compare your speed:** after the speed test, the program shows what others reach with the same card. The values are built in, nothing goes to the internet.
  - **A PC without a monitor (`refs #63`, `refs #160`, `refs #190`):** built and confirmed on an RTX 4090 with an MSI MEG X570 ACE. A confirmation from another PC is missing.
  - **When the start menu does not open (`refs #119`, `refs #120`, `refs #133`, `refs #143`):** improve these cases once there are reports about `v3.1.0`.
- **Later, only if somebody needs it:** a Dashboard without Python, and a signed program (see "Code Signing" below).

## Where `v3.0.4` stood (`2026-12-30`)
- **`v3.0.4`** was a regular release, with `Universal-GPU-Unlock.exe` and `Universal_GPU_Unlock_v3.0.4.zip`. The only C source change since `v3.0.3` is the device ID list (`src/gpu_device_ids.h`, now `100` IDs); both EFI files were rebuilt and signed with the existing certificate.
- **Closed issues (since `v3.0.3`):** `#65` (`RTX 2070 Max-Q` `10DE:1F14`), `#67` (`RTX 3070 Ti Laptop` `10DE:24E0`), and `#70` (`RTX 2070 SUPER`, `Gigabyte Z97-D3H-CF`) closed `NOT_PLANNED` after 48 h without reply; `#110` (`RTX 3070 Ti Laptop` `10DE:24A0`) and `#111` (`RTX 4070 Laptop` `10DE:2820`, `Dell 0PHRDD`, resolved via `v3.0.4` + `#113`) closed `COMPLETED` / `verified-hardware`. Verified hardware discussions added across all 7 tables: `#97` (`RTX 3070`), `#98`, `#100`, `#101` (`RTX 4090`), `#103` (`RTX 2080`), `#106` (`RTX 4050 Laptop`), `#107` (`RTX 3070 Laptop`), `#108` (`RTX 3050`), `#112` (`RTX 2080 SUPER`), `#113` (`RTX 4070 Laptop`), and `#114` (`RTX 3070`, Secure Boot ON).
- **Open issues at that time:** **`#82`** (`RTX 3090`, `X570 AORUS XTREME`, awaiting the `v3.0.3-test.1` result, not part of `v3.0.4`), **`#85`** (`RTX 3060`, `ASUS TUF GAMING B660M-PLUS WIFI D4`, `v3.0.2` did not unlock, log missing), **`#89`** (`RTX 3080 Ti`, `ASUS PRIME B550M-A AC`, Windows Defender `os error 225`), **`#93`** (`RTX 4060`, `MSI B760M GAMING PLUS WIFI DDR4`, `E17`, BIOS dropped boot entry), **`#96`** (duplicate/stale NVIDIA registry entries), **`#99`**, **`#102`**, **`#104`**, **`#105`** (laptop `E11` / report diagnostics), and **`#109`** (`RTX 3070 Ti Laptop` `10DE:24A0`, awaiting `v3.0.4-test.1` / `v3.0.4` result).
- **Previously closed issues (`v3.0.3` and earlier):** `#45`, `#47` / PR `#48`, `#49`, `#51`, `#53`, `#55`, `#56`, `#60`, `#63`, `#76`, `#78`, `#83`, `#94`; closed without a new log: `#41`, `#50`, `#54`.

## Shipped in `v3.0.4` (`2026-12-30`, released)
- **Laptop `E11` guidance, Idle Guard visibility & `--speed` across elevation (`refs #99`, `refs #102`, `refs #104`, `refs #105`):** Replaces generic restart advice with `T::LaptopResetTip` (plug in charger, enable **Keep the card awake**, restart once and test again) or `T::LaptopAwakeOn` once enabled; shows `Switch::Awake` only on laptops or when already active (never auto-enabled); passes `--speed` JSON across admin elevation so the stock result is preserved; unifies error numbering in `Pc::number(measured)`; and updates `E11` help in `docs/index.html` (EN/DE/ZH).
- **Richer problem reports & log-paste reminder (`refs #99`, `refs #102`):** Appends `Log: <name> (current boot|older start) - press Ctrl+V below.` when a log sits in the clipboard behind a pre-filled URL, adds `laptop` / `Fast Startup` to `Settings:` when true, and renders a compact `Check:` line (`boot <CODE>`, TFLOPS, `%`, verdict) on current-start, non-setup, non-`E17` reports.
- **Windows Defender plain-language hint (`refs #89`):** Matches `"(os error 225)"` before `E21` in `Page::Failed` (without asking to check the internet connection on **Try again**) and in `add_speed()`, showing `T::DefenderBlocked` (EN/DE/ZH, noting it is probably a false alarm).
- **Stale NVIDIA registry filter (`refs #96`):** `enumerate_nvidia_display_adapters()` checks `Control\Class\{4d36e968-...}` subkeys against currently present `VEN_10DE` PCI nodes via `CM_Locate_DevNodeW(..., 0)` (with unfiltered fallback).
- **7 GeForce Laptop PCI IDs + `logs.rs:618` + `build.rs` (`refs #58`, `refs #109`):** Added `0x24A0`, `0x24DD`, `0x1E90`, `0x1ED0`, `0x1F10`, `0x1F50`, and `0x1F51` (**`100` PCI IDs total**: `27` Ada, `42` Ampere, `31` Turing; unconfirmed on real hardware yet). Fixed the `RTX 2080 Laptop` link (`#109`), removed the `post-FLR SEC2 reset released` false-positive `UNLOCKED` match (`logs.rs:618`), and stripped `-test` suffixes for `rc.exe` (`build.rs:58`).
- **Turing S3 investigation log (`refs #58`):** Added [TURING_S3_INVESTIGATION.md](TURING_S3_INVESTIGATION.md) covering `v3.0.3-test.2`..`test.7` (`RUN0004`..`RUN0015`), the `0x10E` crash signature, `s3_facs.c` PCI-config writes, and the `[7]`-repeat decision tree.
- **Verified hardware results:** `#97`, `#98`, `#100`, `#101`, `#103`, `#106`, `#107`, `#108`.

## Shipped in `v3.0.3` (`2026-12-29`, released)
- **Clearer answers, complete reports and scope cleanup (no C source changes):**
  - Complete problem reports (`pc.boot_number`, `Boot entry` when readable, `GPU_UNLOCK` encryption state, local older-log dates, internal-first log filtering on `E17`, accurate `setup failed` / neutral `UNLOCKED` / `E12` / `E13` phrasing, and failed-rollback version attribution).
  - `BOOT_LOG_INFO.txt` diagnostics (`BootResult`, `SecureBoot`, `LastStartUnix`, `BootEntry`), accurate ESP log parsing, and export-scoped `RUN*.TXT` count/newest filename on **Save log**.
  - Dedicated `FAST_BOOT_RACE` (`E10`) from `Alive() graph=0` only (no standalone `SS0=0x0`), with BIOS button + Ultra Fast Boot hint + way back + update of an older version.
  - `S3_BLOCKED` split from `S0IX_WARN` (including BIOS-disabled S3 hint) and Rust-provided `S3ArmedReport.ui` (`en`/`de`/`zh`) as single source of truth for the Dashboard.
  - Quiet 12 pt pre-restart hints (max 2, prioritized: BitLocker → `ASRock B760M` → Fast Boot → Laptop Hybrid → Modern Standby), quiet `SpeedScopeTip` under the bars, Windows-only README framing, and consistent Hybrid / Restart-first doc wording.
  - A line on the start page if an update did not start at the restart, and `E17` that stays until a log proves the new version (`refs #83`).
  - Right card names on the project page (NVIDIA's own list), before and after for four more cards, and no CMP 90HX in the lists, because its ID `10DE:220D` is not supported.

## Shipped in `v3.1.0` (`2026-12-31`, released) and still open

- The [Windows guide](WINDOWS_3.2.md) covers the 3.0.4 update, offline package checks, safer USB handling, comparable benchmarks, power diagnostics and setup recovery. #111, #115, #116, #118, #119 and #120 are included in this work.
- The [MSI report](https://github.com/BrightRaider/universal-gpu-unlock/issues/115) measured 15.5 to 25 TFLOPS with the added runtime power setting. Confirm the packaged switch on the affected laptop and check the same symptom on the Lenovo. A successful boot log alone cannot confirm Windows speed.
- **Hardware confirmation.** Test the conditional setup change on the Lenovo and Acer (refs #121, refs #135) and check an update on the Z790, where the older driver now rests for one start (refs #117). The freeze is still open. The RTX 3050 A Laptop (refs #125) is confirmed since #150: 16.5 to 21 TFLOPS.
- **Open points from earlier work**
  - Merge `test/issue-82-handoff-memmap` (`v3.0.3-test.1`, `#82`) once somebody has confirmed it. It changes the boot part for everyone, so the EFI files have to be built and signed again.
  - Flip `10DE:1F14` (`#65`), `10DE:24E0` (`#67`), and the remaining five `v3.0.4` laptop IDs (`10DE:1E90`, `1ED0`, `1F10`, `1F50`, `1F51`) from "unconfirmed" to verified in docs/`index.html` once real-hardware logs arrive. (`10DE:24A0` is now **verified** via `#110`, `MSI MS-1544`, `35.6 -> 53 TFLOPS`, `+48.9%` on `v3.0.4` stickless! `10DE:24DD` is **verified** via `#121`, Lenovo Legion 5 15ACH6H, `30.7 -> 48.5 TFLOPS`.)
  - The [Turing investigation](TURING_S3_INVESTIGATION.md) remains paused. The reported Video8 association is specific to the observed boot. The 3.1.0 Windows package leaves this path unchanged.
  - Send `Universal-GPU-Unlock.exe` / `bin\gpu-unlock.exe` to Microsoft as a false positive when releasing (`refs #89`).
  - Clean up superseded remote test tags `v3.0.2-test.1` / `v3.0.2-test.2` only if desired.
- **Log files and Hibernate / Fast Startup (deferred past `v3.0.4`, planned for a later release):**
  - **What happens:** `AdaUnlockDxe.efi` writes `RUN*.TXT`, `ATTEMPT.FLG` and `DXE_PEND.CNT` at every start and does not check whether Windows only comes back from Hibernate (S4) or Fast Startup. Windows keeps both FAT32 partitions mounted during that time: its own boot partition, and `GPU_UNLOCK` too, although it has no drive letter. After the start it goes on with its old view of the files. Restart, a full shutdown and classic sleep (S3) are not affected.
  - **What can go wrong:** the newest log disappears, `AUTOINST.FLG` seems to be there still (a wrong `E17`), or files get damaged. The boot partition of Windows matters most: `[I]` from a USB stick installs there first, and so does the RTX 20 setup without an extra partition.
  - **What I know:** another project got a report about damaged log files on the boot partition of Windows. On my own PC, the only Fast Startup since the setup without a stick left no log, while every full start did. I have no report of damaged files from this project, and I have not reproduced it.
  - **Plan:** write no files at such a start, and first find a safe way to recognize it. Build it together with `#82`, because both need new signed EFI files. Until then, `v3.0.4` shows Fast Startup in the report, and `DETAILS*.md` / `OPERATIONS_AND_PERSISTENCE.md` still need the "Hibernate is safe" correction.
  - **Also check:** the unlock keeps reserved memory for sleep. If it lies somewhere else at the next start, Windows can refuse to come back from Hibernate (`0xC0000411`).
- **Boot entry dropped by the BIOS (`refs #93`):** the program already names the missing entry in the report and offers the USB stick after the second start. Ask whether the PC was restarted or shut down, because a wrong `E17` after Fast Startup looks similar.
- **Turing S3 testing scope (`refs #58`):**
  - Full timeline, build hashes, register diffs, and next-step decision tree live in [TURING_S3_INVESTIGATION.md](TURING_S3_INVESTIGATION.md) (`v3.0.3-test.2`..`test.8`, `RUN0004`..`RUN0018`).
  - Testing in Discussion `#58` covers **SS-rate-only wake stability** (stock Windows driver with `EnableGpuFirmware=1`); **I do not touch TPC topology** (`tpc_unlock` or disabled-TPC overrides).
  - **`v3.0.3-test.8` (`RUN0017` `[9]`, `RUN0018` `[0]`):** The tested restores did not prevent the crash (`9/9` identical `0x10E` crashes across `[P]`, `[U]`, `[1]`, `[3]`, `[4]`, `[8]`, `[7]` repeat, `[9]`, `[0]`). GSP restored `2/5` (`0x110098`, `0x110138`; `0x11010c` cleared `0x1->0x0`); the remaining 7 differing registers (`0x110148`, `0x110240`, `0x118218`, `0x11821c`, `0x1fa814`, `0x1fa818`, `0x1fa824` / `WPR2_LO`) remained different. The read returned 0xbadf5040, an inaccessible value that cannot establish an L3 permission mask. Pause forced-restart bisect on `HP Z6 G4` and seek a second, single-GPU stock Turing desktop to check whether `0x10E` is universal or rig-specific.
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
- **No `I`, no `INSTALL` and only one restart** after a confirmed setup: a black screen counts down 10 seconds, installs and unlocks in the same start, once. It stops by itself if CSM is on.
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
