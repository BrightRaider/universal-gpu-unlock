# Technical Documentation: Universal GPU Unlock (Multi-Gen)

> **Tool:** Universal GPU Unlock  
> **Windows version** v3.2.0-test.1 · **Signed firmware** v3.2.0-test.1<br>
> **Architectures:** NVIDIA Ada Lovelace (RTX 40), Ampere (RTX 30), Turing (RTX 20 / CMP)  
> **Supported Operating Systems:** Windows 10, Windows 11, WSL2 / Ubuntu CUDA Containers  

---

### Firmware and Windows v3.2.0-test.1

See the [Windows guide](docs/WINDOWS_3.2.md) for setup, repairs and offline verification. Both signed boot files and both Windows programs use version 3.2.0-test.1. The updater from 3.0.4 and 3.1.0 opens a new folder. S3 has had one fix since 3.0.4: the memory for the wake code is requested below 4 GB.

- **Package version.** `src/win/Cargo.toml`, `src/version.h` and `bin/version.h` must agree. The old updater reads the real firmware tag. The ZIP contains both headers without any extra version marker. `Universal-GPU-Unlock.exe --check-package` verifies the adjacent files without starting setup.
- **Setup and removal.** Setup checks the source package before changing a disk. It rechecks USB identity, protects edited files using `GPU-UNLOCK-FILES.json` and verifies copied files. A stick without that list is still mine if `BOOTX64.EFI` carries my certificate (`is_older_stick()` in `install.rs`). Then the update replaces every file of the package, removes `OLD_STICK_FILES` and writes the list. Removal preserves unknown files. The extra partition stays if `partition-id.txt` names another partition that still exists. Without that record, which versions before 3.1.0 did not write, the name, the size and the strict file list in `Get-GuUnknownFiles` decide. `value_from_before()` in `tweak.rs` treats a value that my program sets as set by it, so it goes back to the Windows default. `remove_all()` in `jobs.rs` goes on after a warning and only reports what a second pass still finds. E15 checks the package again. E22 offers a review of incomplete removal steps.
- **Measurements.** Start the built-in test before setup and after restarting. The app samples each GPU three times and keeps the median run. A busy GPU, inconsistent verdicts or a spread above 15% makes the verdict uncertain. Comparisons use the same matrix workload and GPU identity. Peak percentages stay separate from TFLOPS. A partial boot transaction never counts as success for all cards.
- **Reports (#111, #115).** Windows reports the current AC ASPM value, root-port count and protection, live device power states and both NVIDIA runtime settings. The phrase `display on other GPU` describes the boot console, which can be on another discrete card or an iGPU. Reports for another PC omit the local settings. Each support ZIP includes only logs from that export and its summary.
- **What stands on the page (`report.rs`, refs #99, #104, #105, #132, #133).** `ADDRESS_LIMIT` leaves 940 characters for the address of a new issue. `key_line()` takes the last line of the log that reports an end: `STOP` with the failed step before it, a stopped setup, a safety stop or `TRANSACTION OK`. Without any of them the start broke off, and the last line of the log counts. `issue()` leaves out what does not fit in this order: the diagnostics, the Ctrl+V note, the log line. The diagnostics then come with the pasted log. Without a log the page keeps as many of them as fit, so the power readings stand last. The row is called `Older log` if the log is not from this start. `Facts::key_added` comes from `secure_boot_cert_in_db` and is only known with administrator rights.
- **Laptop power (#115).** The Windows switch and Dashboard share one implementation. See [the operating notes](docs/OPERATIONS_AND_PERSISTENCE.md#windows-310-diagnostics). The app can detect incomplete protection after a plan change. Users choose whether to reapply it.
- **Windows troubleshooting.** The app checks Python execution aliases and Tkinter for Dashboard startup (#116). The built-in speed test needs no Python. RTX 50 owners see the unsupported status (#118). If DriverOrder exists without a current log, check Fast Boot or Ultra Fast on any board, even with no Windows indication (#119, #120).
- **Automatic setup (refs #121).** `GuDetectCsmVideoDriver()` is unchanged. For the one-shot Windows installation only, an agent-based warning can proceed to the ordinary countdown if the legacy BIOS protocol is confirmed absent, a successful PCI attribute read shows no VGA memory or VGA I/O decoding, no GOP belongs to the target, and at least one GOP with a framebuffer maps to a different PCI display controller. A target-owned display, missing protocol evidence or a GOP behind a device that is no display controller keeps the stop. The manual path and display handover are unchanged. The Acer AN515-45 is confirmed with `v3.1.1-test.1` (#135). Hardware checks on the Lenovo 82S9 and the Lenovo 82JU in `Dynamic` mode are pending. The 82JU reports the same agent as the Acer (`ver=0x20 size=6944`).
  - **After #144.** On an Acer AN515-58 3.1.0 still stopped. `GuCsmAutoOnSecondary()` had refused a GOP on `ConsoleOutHandle` with a framebuffer but without a PCI device behind it, and an adapter without the `ConsoleOutDev` tag. Neither says anything about the NVIDIA card, and `Gops()` of the manual unlock accepts both. A GOP that leads to no PCI device is now the shared console and counts for nothing. Every GOP is logged with its owner, console rank, class and framebuffer. `tests/test_csm_handover.c` covers these cases. Which of the two it was on the Acer is open, because the old log did not say it.
  - After the countdown, the boot app compares the supported GPU handles, PCI interfaces and device IDs with a fresh read-only inventory. It checks each target again. The small-agent exception requires exactly one supported target. Incomplete probes stop automatic installation even when the original detector reports no legacy video. The Windows app offers the existing USB and report options.
  - `GuBootSetAutoVideo(known, targets)` hands the menu the number of supported GPUs from the read-only inventory. With 0 targets the one-shot setup stops before the countdown and logs `Setup from Windows: stopped, no supported GPU found; nothing was installed`. Windows shows this start as `FAILED` (E02), and `key_line()` puts the line into the report. An unclear video check keeps its own line and E01. Covered by `tests/test_boot_select.c`, `tests/test_app.c` and `logs.rs`.
  - For same-boot automatic unlock, the boot app flushes `ATTEMPT.FLG` before registering the driver. If active discovery changes the target set, the app skips the unlock and attempts to remove its driver from DriverOrder. If that fails, the marker stays for recovery. The separate install-and-reboot path still relies on the driver's own safeguard.
- **No screen on any adapter (`unlock_release.c`, `multi_gpu.c`, refs #63, #160, #190).** `Gops()` used to return `EFI_NOT_FOUND` if no adapter had a GOP, and `EFI_NOT_READY` if only the console splitter had one without a framebuffer. Now `NoScreenAnywhere()` decides, and the card then takes the existing headless path: only its own driver is detached at stage 3.
  - `GU_UNLOCK_NO_SCREEN_OK` allows it. `dxe_main.c` sets the option at ReadyToBoot only, not for the early call at the driver entry, because a screen can still come up in between. `app.c` always sets it, because a boot entry starts after ReadyToBoot. `GuUnlockAllGpus()` writes it anew for every run.
  - `EFI_LEGACY_BIOS_PROTOCOL` must be confirmed absent, the PCI attributes must be readable, and none of the five VGA attributes may be set. After the driver check, `GuDetectCsmVideoDriver()` must not see a small or old video agent either. Otherwise the run stops at the preflight with `mutated=0`.
  - If a GOP appears on the card between the preflight and stage 3, `Gops(FALSE)` stops before the first detach. `Plan.no_screen` does not count as a released display card, so every further card is checked again.
  - Covered by `tests/test_multi_gpu_second_preflight.c`, `tests/test_dxe_main.c`, `tests/test_app.c` and `tests/test_already_unlocked.c`. Confirmed without a monitor on an RTX 4090 with an MSI MEG X570 ACE.
- **Next steps in the window (`view.rs`, `app.rs`, `plan.rs`, `pc.rs`).**
  - `NO_SHRINK` ends in `Event::Failed` with the hint `T::DriveUntouched`. The page then shows the stick and, with more than one drive, `Cmd::Drives` instead of a report (#129).
  - `Cmd::AwakeRestart` presses `Toggle(Awake, true)` and sets `restart_after`. Only a foreground `Event::Guard` with `active` restarts the PC. If the protection stays partial, `awake_tried` changes the button to a normal restart, because a second try would not help (#99, #104, #105).
  - `may_fall_asleep()` (laptop, not unlocked, `Switch::Awake` off) decides where a laptop reads about it early (refs #149). `restart_card()` then shows `Cmd::AwakeRestart` next to `Cmd::Restart`. If the protection stays partial there, the page says so and keeps the normal restart. In `locked_card()` the report is a `Look::Link` until `awake_tried` is set or the switch is on. Covered by `a_laptop_learns_about_staying_awake_right_after_the_setup` and `a_laptop_that_falls_back_needs_one_click`.
  - `make_plan()` puts `Step::Remove` before `Step::Install` if the menu froze (`console_gap`) and the setup is still missing. This removal keeps the logs. If the next start freezes too, the card stays at stock speed until the next setup (refs #117).
  - `this_start()` in `pc.rs` ignores an unclear CSM stop (`uncertain_csm`) if the log comes from a menu before v3.1.1. The start then counts as unknown (E12), so the page offers the setup. A confirmed CSM stop keeps its instructions for every version (refs #121).
  - `Pc::vanguard` only looks for the service key `vgk` of Riot Vanguard. The first setup says that Vanguard was tested with Secure Boot on and asks for the project certificate in `db`. On 2026-12-31 Vanguard and League of Legends ran on my MSI MEG X570 ACE with Secure Boot on and the card unlocked. The certificate was not in `db` then, because this board starts the files without it. Other boards need it. Reports omit the service check (#127).
  - `start_card()` leaves out `T::DriverBoot` when the page is about the missing key (`Offer::SecureBoot`, or `Offer::Waiting` with `Pc::key_missing`). `T::LaptopMuxTip` and the note in `verify.rs` name both graphics modes, Hybrid and Discrete (refs #121). The tip only appears after a start that stopped or failed (`FAILED`, `CSM_STOPPED`, `AUTO_DISABLED`, `NOT_UNLOCKED`). Before that, `T::LaptopChargerTip` takes its place (refs #115, refs #149). Covered by `a_missing_key_is_the_only_advice_on_its_page`.
- **Standby memory (`s3_resume.c`).** `GuS3PrepareAndRegister()` requests its 256 KB of ACPI NVS with `AllocateMaxAddress` and the limit `0xFFFFFFFF`, like the other standby buffers. Before, it used `AllocateAnyPages`. `GuAcpiBuildTrampolineCodeEx()` refuses addresses above 4 GB, so a board that returned one had no wake code and the card came back locked after standby. `tests/test_s3_resume.c` checks the request. No board with this problem is known.
- **Screen of the setup (`GuSetupShow()`, `GuSetupFailed()`, `GuSetupLeave()` in `src/boot_io.c`).** Every step has its own row in the 76x20 block of `gop_menu.h`, so nothing scrolls. `GU_GOP_CON.frame` holds the color of the border: grey, green, red, or amber if CSM stops the setup. `SetupStep` is the step that failed if something goes wrong. Without graphics the same lines go to `ConOut` one below the other. After a stop with a changed card (`GuBootHalt()`) the text of the firmware is used as before, because the display may not be connected then. `tests/test_boot_select.c` checks each row and color in three languages, `tests/test_app.c` the order.
- **Boot console (refs #117).** `install_internal()` lets an older driver rest for one start. `AutoUnlock::pause_once()` writes `GPU_UNLOCK_PAUSE_ONCE` to `ATTEMPT.FLG` beside the driver, and every driver since v2.0.0 skips the unlock and deletes the file. This happens after `BootNext` is set, so a setup that failed changes nothing. `GuDropPauseFromWindows()` deletes the file if no driver has run, otherwise the menu would take it for an interrupted start. `uninstall_boot_entries()` ends a pause that is not needed any more.
  - `needs_plain_text()` adds `GU-TEXT-UPDATE` to the start of `AUTOINST.FLG` if the pause cannot be written, if DriverOrder cannot be read or if the last menu froze (`console_gap`). The menu also uses text if the card is already unlocked before the countdown, because then an older driver has run. The prefix selects the console only. The internal request must be read, deleted and confirmed absent before automatic setup. USB ignores it.
  - If the driver has rested and the menu did not open, `menu_is_missing()` reports E17 and not E05 (interrupted start).
  - In text mode the menu uses English UEFI text, including after Esc. It skips graphical console attachment, cursor changes and frame drawing. An output failure during the countdown cancels automatic installation. The GPU safety probes and display handover remain in place. Firmware can still use graphics internally.
  - A log ending at `Boot graphics: starting GOP console attachment`, `Boot update: starting UEFI text console` or `Boot update: starting text countdown` can identify an interruption even after flag deletion (`interrupted_setup()`). Windows checks for a newer log from the target driver before offering recovery. A log shows where progress stopped. Only a hardware test can confirm whether this avoids the freeze on the reported Gigabyte Z790.
- **After 3.1.0: two cards, partitions and damaged files.**
  - `GetAttributes()` in `unlock_release.c` clears `GU_PCI_DESCRIPTIVE_ATTRS` (`EMBEDDED_DEVICE` and `EMBEDDED_ROM`) in all four places that read the PCI attributes. `ClaimRestore()` had refused `0x2300` with two cards (refs #176, refs #177). Any other extra bit still fails. Covered by `tests/test_multi_gpu_second_preflight.c`.
  - `locate_partition()` in `internal_boot.rs` looks in the GPT on the drive first, with 512 and 4096 byte sectors. If the partition is not there, `gpt_place()` in `disks.rs` asks Windows with `IOCTL_DISK_GET_PARTITION_INFO_EX`. Its offset must match the one of the volume. The error text names the offset, the sector size and the number of entries (refs #154, refs #165).
  - `Wait-GuFormatted` in `disk.ps1` asks for file system and name up to 20 times, every half second. Before, a single answer without the name ended in E20 (refs #171).
  - `ReadAsset()` in `boot_io.c` compares the SHA-256 right after reading. A wrong one is read once more. Then `GuBootLoadAssets()` goes on with the other drives. Without an intact copy it returns `EFI_CRC_ERROR`, before the card is touched. `GuPrepare()` still checks everything again. Covered by `tests/test_asset_load.c` (refs #147).
  - `copy_and_read_back()` in `install.rs` reads a copied file with `FILE_FLAG_NO_BUFFERING`, because Windows would answer from its memory. Two bad copies in a row end the setup. `usb_changes()` replaces a changed file on a stick only if my file list names it, it has the size of the package and it is one of the files for the card.
  - `files_damaged()` in `logs.rs` recognizes `EFI_CRC_ERROR` at the stages `assets` and `dxe-assets`, also in logs of older versions. `Pc::damaged` says if the file is on a stick or on this PC. `failed_card()` then shows `T::FileDamaged` with `Cmd::Prepare` (`plan_once_more()` adds `Step::Install`, although the version is current) or `Cmd::Stick`. The tips about a cold start and the graphics mode stay out (refs #147).
  - `graph_edges()` in `report.rs` turns the `Device graph` lines into short names such as `missing gpu/gop/console 0x4cf5b200 0x10`: who holds the connection, the protocol and the attributes. They stay out of the page address if it gets too long (refs #153, refs #174).
  - `10DE:25AC` (RTX 3050 6GB Laptop) and `10DE:25A9` (RTX 2050 Laptop) use the GA107 path. No unlocked result is claimed (refs #151, refs #156, refs #158).
  - `10DE:220D` (CMP 90HX) uses the GA102 path (refs #163). The report comes from a changed build, which also ran `GuUnlockAllGpus()` backwards. In v2.6.0, without `GuDisplayGpuFirst()`, backwards meant RTX 3060 (with the monitor) and then CMP. In v3.1.0 it meant CMP and then RTX 3060. Both starts unlocked both cards, so the order here stays as it is. The comment at `2207` in `gpu_device_ids.h` now names the RTX 3070 Ti, and `NVIDIA_NAMES` in `check_device_id_sync.py` no longer needs an exception for it.
- **Hardware (refs #125).** `10DE:2822` is an RTX 3050 A Laptop using AD106M, classified as Ada. The 30 W profile uses a reported factory reference of 13.6 TFLOPS and provisional laptop thresholds. The first unlocked result is 21 TFLOPS on an HP 8DCD (#150).
- **Hardware (refs #139).** `10DE:24C9` is the RTX 3060 Ti with GDDR6X (GA104). It uses the existing GA104 path. The stock value of 34.6 TFLOPS comes from the reporter. No unlocked result is claimed. The boot app does not check if a card has the limit at all, so I only add a device ID after a stock measurement.


The versioned sections below describe earlier releases and their behavior at the time.

### `v3.0.4` (2026-12-30, released; only `src/gpu_device_ids.h` changed in C source, without `#82`)
- **Stale NVIDIA display-adapter registry filter (`src/win/src/win32.rs`, `refs #96`):** `enumerate_nvidia_display_adapters()` filters registry subkeys under `Control\Class\{4d36e968-...}` against currently present `VEN_10DE` PCI nodes via `CM_Locate_DevNodeW(..., 0)` (with unfiltered fallback if `cfgmgr32.dll` is unavailable or returns no match), preventing leftover entries from appearing twice in reports or skewing `turing_only()`.
- **Verified user results (`README*.md`, `docs/DETAILS*.md`, `docs/technical.html`):** `#97` (`RTX 3070`), `#98`, `#100`, `#101` (`RTX 4090`), `#103` (`RTX 2080`), `#106` (`RTX 4050 Laptop`), `#107` (`RTX 3070 Laptop`), and `#108` (`RTX 3050`).
- **Richer problem reports & log-paste reminder (`src/win/src/app/report.rs`, `jobs.rs`, `pc.rs`, `app.rs`, `refs #99`, `refs #102`):**
  - When a `RUN*.TXT` log waits in the clipboard behind a pre-filled URL (`filled_in: true`), `issue()` appends `Log: <name> (current boot|older start) - press Ctrl+V below.` inside the URL body when it fits within `ADDRESS_LIMIT` (falling back gracefully without the reminder rather than dropping the URL body). Overlong reports pasted as a whole omit the reminder because the log is already attached.
  - `report::Facts` now carries `laptop` (`pc.laptop`) and `fast_startup` (`scan.fast_startup_resume` from Kernel-Boot `BootType == 1`), appended to `Settings:` only when true.
  - `report::About` now carries `boot` and `speed` (`report::speed_summary(&SpeedReport)`), rendered as a compact `Check:` line (`boot <CODE>, <TFLOPS>, <pct>%, <verdict>`) on `from_here` non-setup, non-`E17` reports. `jobs::about()` omits `boot`/`speed` on setup failures, rollbacks, and stale `E17` reports so metrics are never attributed to the wrong version.
- **Turing S3 investigation log (`docs/TURING_S3_INVESTIGATION.md`, `docs/ROADMAP.md`, `refs #58`):** Documented the complete `v3.0.3-test.2`..`test.7` (`RUN0004`..`RUN0015`) bisect history, exact `0x10E` stack signature, 53-register BAR0 diff, 3 restored cold registers (`0x001418`, `0x110608`, `0x110624`), `s3_facs.c` config-write & silent-telemetry observations, and the `[7]`-repeat decision tree.
- **7 missing GeForce Laptop PCI IDs & `logs.rs`/`build.rs` fixes (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `model.rs`, `logs.rs`, `build.rs`, `docs/DETAILS*.md`, `docs/index.html`, `docs/technical.html`, `refs #58`, `refs #109`):**
  - Added `0x24A0` (`RTX 3070 Ti Laptop`, `#109`, pre-release `v3.0.4-test.1`), `0x24DD` (`RTX 3070 Laptop`), `0x1E90`/`0x1ED0` (`RTX 2080 Laptop`), `0x1F10`/`0x1F50` (`RTX 2070 Laptop`), and `0x1F51` (`RTX 2060 Laptop`) — **`100` supported NVIDIA PCI IDs** total (`27` Ada, `42` Ampere, `31` Turing), marked unconfirmed on real hardware.
  - Removed `|| txt.contains("post-FLR SEC2 reset released")` from `parse_run_log_text()` (`logs.rs:618`) so diagnostic FLR logs without `TRANSACTION OK` no longer read as `UNLOCKED`.
  - Fixed `embed_resources()` in `src/win/build.rs` (`version.split('-').next()`) so `-test` versions compile cleanly with `rc.exe`.
- **Plain-language laptop `E11` & Defender `os error 225` hints (`src/win/src/app/texts.rs`, `view.rs`, `main.rs`, `app.rs`, `refs #89`, `refs #99`, `refs #102`, `refs #104`, `refs #105`):**
  - On laptops where `boot == "UNLOCKED"`, measured speed is stock (`E11`), and `Switch::Awake` is off, `locked_card()` replaces `T::WhyRestart` with `T::LaptopResetTip` (pointing directly to the visible **Keep the card awake** switch in EN/DE/ZH) and sets the inline link to `E11`.
  - `Pc::more_switches()` (`plan.rs`) now shows `Switch::Awake` (Idle Guard, never auto-enabled) only on laptops (`self.laptop && in_use`) or when it is already active (`on == true`) so desktop users can still turn it off.
  - When `Page::Failed` or `add_speed()` encounters `os error 225`, `Universal-GPU-Unlock.exe` displays `T::DefenderBlocked` (EN/DE/ZH plain-language false-positive restore tip) above the dimmed raw error.
- **Review fixes (`src/win/src/app/app.rs`, `main.rs`, `plan.rs`, `jobs.rs`, `view.rs`, `texts.rs`, `docs/index.html`, `docs/ROADMAP.md`, `docs/TURING_S3_INVESTIGATION.md`, `refs #89`, `refs #99`, `refs #105`):**
  - `App::arguments()` hands the measured speed over to the second start as administrator (`--speed <SpeedReport as JSON>`, read in `Options::parse()`; anything unreadable is ignored). Before, the new window forgot the result: after a click on **Keep the card awake** it said "unlocked" in green although the card ran at stock speed, and a report about an RTX 20 card without a stick could say `unlocked` without any TFLOPS.
  - `T::LaptopAwakeOn` (EN/DE/ZH) takes the place of `T::LaptopResetTip` as soon as the switch is on: restart once and test again.
  - `Pc::number(measured)` (`plan.rs`) is the only place for the error number, so the window and the report agree. Stock speed without a log is now `E11` in both (the window said `E12`).
  - `is_blocked()` (`view.rs`) looks for `(os error 225)` with the brackets, so `os error 2250` no longer matches. `Page::Failed` checks it before the download page (`E21`), and `T::DefenderBlocked` says "probably a false alarm". There the button **Try again** no longer asks to check the internet connection.
  - `E11` on the project page (EN/DE/ZH) also explains the laptop that falls back to stock speed in Windows. The note for `RTX 2080 Laptop` links to `#109` instead of the sleep discussion `#58`.
  - `ROADMAP.md`: `#65`, `#67` and `#70` are closed. `TURING_S3_INVESTIGATION.md`: the `[P]` probe writes no GPU registers at wake, but it does write PCI config.

### `v3.0.3` (2026-12-29, released; no C source changes, without the change for `#82`)
- **Second-review fixes & quiet UI (`src/win/src/app/draw.rs`, `view.rs`, `texts.rs`, `plan.rs`, `jobs.rs`, `pc.rs`, `report.rs`, `app.rs`, `logs.rs`, `internal_boot.rs`, `verify.rs`, `tools/dashboard_i18n.py`, `tools/gpu_dashboard.py`, `tools/quick_check.py`, `README*.md`, `docs/DETAILS*.md`, `docs/ROADMAP.md`, `docs/index.html`, `docs/technical.html`, `tests/check_docs.py`, `tests/test_clock_cap.py`, `refs #51`, `refs #58`, `refs #63`, `refs #78`, `refs #83`):** Quiet 12 pt / `0x8a8a8a` one-line pre-restart hints (max 2, prioritized: BitLocker → `ASRock B760M` → Fast Boot → Laptop Hybrid → Modern Standby), quiet `SpeedScopeTip` under the speed bars, `FAST_BOOT_RACE` (`E10`) BIOS button (`Fast Boot / Ultra Fast Boot`, no key named because it differs between boards, no duplicate hint or second-restart line), consistent Hybrid-on-failure & restart-first wording across docs and Dashboard, `S3_BLOCKED` BIOS-disabled hint + `S3ArmedReport.ui` single source of truth + color/fallback sync tests, accurate failed-rollback / setup-failure / `UNLOCKED` / `E12` / `E13` report wording, stale-`E17` suppression, internal-first `E17` log selection, parsed Windows ESP logs in `BOOT_LOG_INFO.txt`, export-scoped `Save log` mtime ordering, omitted unreadable `Boot entry`, local older-log dates, and `all-E` button-label checks in `check_docs.py`.
- **Third-review fixes (`src/win/src/app/jobs.rs`, `report.rs`, `plan.rs`, `pc.rs`, `view.rs`, `draw.rs`, `texts.rs`, `logs.rs`, `internal_boot.rs`, `verify.rs`, `tools/dashboard_i18n.py`, `docs/*`, `tests/check_docs.py`, `tests/test_clock_cap.py`, `refs #39`, `refs #51`, `refs #58`, `refs #78`, `refs #83`):**
  - **Reports:** `jobs::about()` decides what a report is about. `Pc::replaced(measured)` names the newer version only while the older one has really unlocked the card. The speed test counts more than the log. If the menu did not open after a setup, the report says `E17` and "not unlocked" for this version, also if the driver from before has unlocked the card. After sleep mode (`E13`) the state is unknown, unless the speed test has shown that the card is slow again (`About::measured`).
  - **`E17`:** `prepared_has_run()` counts a setup as done if a log on an internal drive shows an unlock by the driver version that was set up, written after `AUTOINST.FLG`. It no longer needs a log of this start. If the prepared driver is missing or not readable, no log is a proof, so `E17` stays and the next setup copies the driver again.
  - **Versions:** `internal_boot::driver_version()` reads `v3.0.3-test.1` as a whole, and `plan::version_order()` puts it before `v3.0.3`.
  - **Logs:** `logs_on()` reads the logs of every drive, also of the Windows boot partition, so the time decides everywhere if a log is from this start. `UNVERIFIED` with a log of this start says "not active on this start" in Rust and in the Dashboard.
  - **Window:** `CardView::hints` holds the quiet hints, `CardView::under` everything else in the normal small text. The page for `FAST_BOOT_RACE` has **Turn off Fast Boot** and, for an older version, the update.
  - **Update that did not start:** `offer_card()` shows `T::UpdateMissed` or, from the second missed start on, `T::UpdateStuck` with the boot key instead of `T::UpdateOptional`, because with the log of the older driver the result stays `UNLOCKED` and never becomes `E17`.
  - **Windows PIN (`refs #86`):** A change to Secure Boot or to `db` changes `PCR 7` of the TPM, so Windows Hello asks for the password and a new PIN. The `E19` help on the project page warns about it, the program itself does not.
  - **Checks:** `check_docs.py` compares `WAYS` on the project page with `Board::way()`. A layout test keeps every hint on one line in all languages.
  - **Card names (`refs #84`):** `CARDS` on the project page uses the names from NVIDIA's `g_nv_name_released.h`, not the comments in `src/gpu_device_ids.h`, which put `1F47`, `2207`, `2414`, `2487`, `2488`, `2507` and `2508` under another card. `check_device_id_sync.py` holds these seven names, allows every ID only once and compares the numbers per family in `docs/technical.html` with the header.
  - **CMP 90HX:** Its ID is `10DE:220D`, which is not in `src/gpu_device_ids.h` (the comment at `2207` there is wrong), so the lists of supported cards no longer name it. `check_device_id_sync.py` reports a card on the project page that has no ID.
  - **Values on the project page:** `CARDS` has the results from #47, #59, #80 and #84. `RANGE` covers the values of all cards shown there, so change it together with them.

### `v3.0.2` (2026-12-27, released)
- **Prefill-vs.-decode one-liner (`src/win/src/app/texts.rs`, `view.rs`, `tools/dashboard_i18n.py`, `tools/gpu_dashboard.py`, `refs #63`, `refs #71`, `refs #76`):** Added `T::SpeedScopeTip` (`Line::Dim` on `Tone::Good` cards in `start_card()`) and `speed_scope_tip` (`lbl_speed_scope_tip` under the Dashboard baseline line) in EN/DE/ZH clarifying that image/video AI, training, and LLM prefill get faster while single-chat token output stays VRAM-bandwidth-limited.
- **Dashboard `Above 4G Decoding + ReBAR` hint (`tools/dashboard_i18n.py`, `tools/gpu_dashboard.py`, `refs #76`):** Updated `rebar_bar1_bios` in EN/DE/ZH to state `Above 4G Decoding + ReBAR` (plus optional RTX 30 VBIOS update note) and added `wraplength=270, justify="left"` on `lbl_rebar_detail`.
- **Dashboard DPI work-area clamp & scrollbar (`tools/gpu_dashboard.py`, `refs #51`):** Added `_usable_work_rect()` (`MonitorFromWindow` + `GetMonitorInfoW`, so the monitor the window is on), `_usable_window_bounds()`, `_fit_window_height()`, `_update_scroll_region()`, and `_on_mousewheel()` (skipping `ttk.Combobox`, its open list, and `tk.Scale`), replacing fixed `1020x960` / `minsize(940, 880)` and wrapping the body in a `tk.Canvas` + two auto-hiding `ttk.Scrollbar`s. Windows chooses the first place, `_on_first_map()` corrects it once. After that the window only moves up if it would end under the taskbar, never sideways, and a maximized window is left alone. `MIN_WIDTH` is 1000, or the width of the work area if that is smaller. `fit_width()` then makes the margins smaller (20 down to 6), which is enough for 1080p at 200%. Below that, the content keeps the width it needs and a horizontal scroll bar shows the rest. It measures the parts of the content and not the frame around them, because the frame still has its old margin right after a change, and that ended in an endless loop. `wheel_steps()` adds up the small deltas of touchpads to whole steps of 120. **Checked on simulated screens** (1080p at 100% to 200%, 1366x768 at 125% and 175%, two neighbouring monitors, EN/DE/ZH), **not on a real second monitor.**
- **CMP 40HX scope note (`docs/DETAILS.md`, `docs/DETAILS.de.md`, `docs/DETAILS.zh-CN.md`):** Noted exclusively under `CMP 40HX` (`10DE:1F0B`) that this repo covers only the compute unlock (`SS0`/`SS1`) and links an external tool there for RT cores, PCIe Gen3, and display output.
- **Added `RTX 3070 Ti Laptop` (`10DE:24E0`, `GA104M`, `refs #67`):** Added `X(0x24e0U)` in `src/gpu_device_ids.h`, `0x24e0` in `is_mobile_gpu_device_id()` (`src/win/src/win32.rs`), unit assertions in `win32.rs` and `model.rs`, and synced `docs/DETAILS*.md`, `docs/technical.html`, and `docs/index.html` (`DEVICE_ID_SYNC=OK`, `93` IDs total). Marked as not confirmed on real hardware yet until `#67` confirms unlock.
- **Read-only `mbr2gpt /validate` check & CSM log fix (`src/win/src/app/pc.rs`, `plan.rs`, `texts.rs`, `view.rs`, `logs.rs`, `refs #70`):** On Legacy/CSM Windows (`!report.firmware.is_uefi`), elevated runs execute `trusted_windows_exe("mbr2gpt.exe") /validate /allowFullOS` (read-only, never modifies disks) and surface EN/DE/ZH guidance on `Offer::OldBios`. `ToUefi` in `plan.rs` keeps the answers apart: exit code `0` possible, `7` the layout does not fit, `6` BitLocker, anything else or no answer within 30 seconds unknown. The logs of the check go to a temporary folder that is deleted afterwards, not to the Windows folder. Also sets `csm_stopped = true` (`E01`) when `LEGACY CSM VIDEO ACTIVE (legacy_bios=1` accompanies `STOP: stage=stage-windows-image`. Added on `feat/v3.0.2` after `v3.0.2-test.2` for inclusion in final `v3.0.2`.
- **Power-limit fallback (`src/win/src/nvml.rs`, `verify.rs`, `main.rs`, `refs #65`):** Added `nvmlDeviceGetEnforcedPowerLimit` fallback behind `nvmlDeviceGetPowerManagementLimit` and replaced `.unwrap_or(0.0)` printing with `.or(g.power_default_w)` / `"n/a"` so mobile Turing GPUs no longer report `PL=10/0 W`.
- **Added `RTX 2070 Mobile / Max-Q Refresh` (`10DE:1F14`, `TU106M`, `refs #65`):** Added `X(0x1f14U)` in `src/gpu_device_ids.h` (auto-generated into `model.rs` via `build.rs`), added `0x1f14` to `is_mobile_gpu_device_id()` in `src/win/src/win32.rs`, added unit assertions in `win32.rs` and `model.rs`, and updated `docs/DETAILS*.md`, `docs/technical.html`, and `docs/index.html`. Marked as not confirmed on real hardware yet until `#65` confirms unlock.
- **One-click `Request support` on `Offer::WrongCard` (`src/win/src/app/report.rs`, `pc.rs`, `jobs.rs`, `texts.rs`, `view.rs`, `refs #54`, `refs #65`):** Added `report::support_request()`, `report::extract_subsys()`, and `Facts::card_details` (subsystem ID, NVML power limit, `EnableGpuFirmware` state — zero serials or paths), running `gpu_speed::run_isolated()` automatically when `problem()` is invoked from an unsupported-only PC. Replaces terminal commands (`nvidia-smi -q`, `verify --builtin`) with a single button.
- **Subtle `Prepare again` link (`src/win/src/app/texts.rs`, `view.rs`, `refs #53`):** Rendered in `card.foot.left` on `Offer::Prepared` and on `Offer::Failed` when `Step::Install` is not already queued, keeping One-Click as the default without adding a "Manual mode" toggle.
- **Calm optional-update line (`src/win/src/app/texts.rs`, `view.rs`, `refs #60`):** Displays `T::UpdateOptional` on quiet `Offer::Older` / `Offer::Replace` cards when `is_unlocked(pc)` is `true`.
- **Plain-language `Gops(): EFI_NOT_FOUND` hint (`src/win/src/logs.rs`, `plan.rs`, `pc.rs`, `texts.rs`, `view.rs`, `refs #63`):** Parses `Preflight failed at Gops(): 0x800000000000000e` into `gops_not_found` -> `Pc::no_display_at_boot` and shows `T::NoDisplayTip` (EN/DE/ZH) instead of the generic `ColdBootTip`. The `Gops()` safety guard in `src/unlock_release.c` stays unchanged.
- **`GPU_UNLOCK` and BitLocker (`internal_boot.rs`, `plan.rs`, `disk.ps1`, `refs #51`, `refs #53`):** `partition_encrypted()` reads the first sector of the partition. A FAT32 volume with BitLocker keeps its FAT32 look and has the BitLocker GUID at offset 424, so `is_bitlocker_sector()` looks for the GUIDs and for `-FVE-FS-` at offset 3; only without the raw sector it asks WMI. `Offer::Encrypted` comes before `Offer::Prepared`, because the BIOS cannot read such a partition. `Get-GuExtraPartition` in `disk.ps1` lists every FAT32 partition with the right label once, together with its BitLocker state, so removing the unlock deletes an encrypted one too. The state is `on`, `off`, or the reason why Windows gave none; that last case counts as neither, and the first sector decides before anything is copied. `Get-BitLockerVolume` gets `X:` or `\\?\Volume{...}\` with the backslash at its end. On Windows 10 22H2 it also answers without that backslash, but then its module takes the name for a folder and looks the volume up in a second way. **Not tested on a really encrypted partition:** the tests use made-up sectors and stand-ins for the disk commands.
- **More than one extra partition (`internal_boot.rs`, `plan.rs`, `view.rs`, `jobs.rs`):** `find_unlock_volume_checked()` counts the partitions before it looks at BitLocker, and `Offer::TwoPartitions` comes before `Offer::Encrypted`. `Get-GuUndoPlan` keeps all of them (`many`), so the button **Remove the unlock** would lead back to the same page. The page names Windows Disk Management and the two labels instead, and `setup_failed()` uses the same text.
- **Never with administrator rights (`sys.rs`, `window.rs`, `jobs.rs`):** `start_as_user()` and `open_page()` return nothing or `false` if the token of the shell is not available (for example without the service *Secondary Logon*) or if the command line is too long. The ways around it through `Command::new` and `ShellExecuteW` are only left for a program that has no administrator rights itself. `App::say()` shows the result: `T::NotOpened` for links, files and the Dashboard, and for a report `T::ReportClosed` with the address and `Report::whole` in the clipboard. `can_start_as_user()` keeps the Dashboard from claiming that Python is missing.
- **Time of the last start (`win32.rs`, `internal_boot.rs`, `logs.rs`):** `last_start()` prefers event 27 of Kernel-Boot and only falls back to `GetTickCount64`, which goes on counting through Fast Startup and Hibernate. The logs and the count for `E17` share it. An event more than 60 seconds in the future is ignored (the clock was corrected after the start). `FAT32_STEP_SECS` allows for the 2 seconds of a FAT32 time.
- **Second start without the menu (`internal_boot.rs`, `plan.rs`, `view.rs`, `report.rs`, `refs #51`):** `AUTOINST.FLG` has a second line with the number of starts without the boot menu; the boot menu only checks that the file is there and deletes it. `menu_missed()` returns that number. From the second one on, the first page offers the USB stick and the report (`Cmd::Report`) instead of one more restart. `entry_state()` writes into the report whether the boot entry exists, its place in `BootOrder` and whether `BootNext` is still set.
- **Own commands instead of guesses (`app.rs`, `jobs.rs`):** `Cmd::Prepare` (**Prepare again**) and **Try again** say themselves which steps they need (`enum How`), so **Prepare again** also copies the files if they are already there.
- **Reports about RTX 20 cards without a stick (`pc.rs`, `app.rs`, `jobs.rs`, `report.rs`):** `windows_boot_partition()` finds the volume without administrator rights, but its folders are locked (`UnauthorizedAccessException`), while `GPU_UNLOCK` can be read by everyone. `Pc::out_of_sight` is set if the program runs without these rights, all supported cards are Turing and nothing was found. `Cmd::Report` and `Cmd::Share` on the first page then start the program again as administrator. `Share` has no measured value there, so it measures first (`share_after`). The first page then says "Your card can be unlocked" and offers the test, instead of claiming that the card is not unlocked. After a test that says unlocked, it offers **Remove the unlock** too. If **Unlock my card** finds the unlock as administrator, it only shows the state and copies nothing (`Offer::Done`). `result()` takes the version from the log of this start, then from the installed driver, otherwise it says "version not found". Without a log of this start it adds the newest one from this PC. The report in discussion 62 came from a PC with administrator rights (it knew `DriverOrder`), so its missing log has another reason that I do not know yet.
- **Several cards in one report (`pc.rs`, `nvml.rs`):** the subsystem ID and the power limit come from NVML for each card. `this_card()` matches identical cards by their PCI bus (`LocationInformation` in the registry, `pci_bus_id` in NVML), because both lists can have another order. Without a bus the report leaves the values out. `has_no_tensor_cores()` in `model.rs` recognizes GTX 16xx and older cards by their PCI ID, also `10DE:1F0A` (GTX 1650 with a TU106), and by their name only without an ID.
- **Links of the project page (`docs/index.html`):** `PROGRAM` and `LATEST` point to `releases/latest`. `VERSION` is only the number in the text of the button.
- **User folder in the programs:** `Find-UserFolder` in `src/Build-Release-Zip.ps1` looks for `\Users\<name>\` in both programs and stops, in UTF-8 and in UTF-16 from an even and from an odd byte. A name can have dots, hyphens and spaces. `tests/Run-WindowsHostTests.ps1` loads the function and the list of forbidden files from the script. The programs from the commit before this one (`117c1543`) contained it.

---

### `v3.0.0` (2026-12-24, released)
- **Published `v3.0.0` release & inline README videos (`a0381027`, `3c1ee988`, `refs #49`, `refs #51`):** Fast-forwarded `main` from `feat/v2.7.0`, tagged `v3.0.0`, and published the regular release with `Universal-GPU-Unlock.exe` (`1,046,528 B`), `Universal_GPU_Unlock_v3.0.0.zip` (`89.35 MB`, `287` entries, `docs/v3.0_launch_drafts.md` excluded via `export-ignore`), and the three 64-second MP4 walkthrough videos (`en`, `de`, `zh`). Immediately after release, embedded the three GitHub `user-attachments` inline video players in `README.md` (`EN`), `docs/README.de.md` (`DE`), and `docs/README.zh-CN.md` (`ZH`) with exact SHA-256 language verification, fixed `#49`'s PCI ID (`10DE:1E07`) in `docs/technical.html` / `docs/DETAILS*.md`, cleaned two stale reference baselines (`28.5`, `39.4`) from `docs/DETAILS*.md`, and removed the unused `docs/images/video-*.jpg` poster files. Also logged field confirmation of `ASRock B550M Pro4` + `RTX 4060` (`10DE:2882`) unlocked with Secure Boot enabled (`#51`).
- **Issue `#50` fixes (`src/s3_facs.c`, `src/win/src/win32.rs`, `src/win/src/logs.rs`, `src/win/src/main.rs`, `refs #50`):**
  - **S3 trampoline pointer sequencing:** Replaced all 32 unsequenced `*e++ = (UINT8)(target - (e + 1));` branch-displacement writes in `src/s3_facs.c` with `e[0] = (UINT8)(target - (e + 1)); e++;` (identical emitted bytes, zero C11/C17 undefined behavior under Clang 22).
  - **Boot-log freshness & Fast Startup (`Kernel-Boot` Event 27):** Added `win32::latest_kernel_boot_event()`, tightened `LOG_BOOT_SLACK_SECS` from `600.0` to `120.0` seconds in `logs.rs` (`log_matches_current_boot()`), anchored against Event 27 when newer than `GetTickCount64()` (so an 8-minute-old log is no longer marked current across a new full boot or Fast Startup resume), and exposed additive `fast_startup_resume` on `LogScanReport` (plus a notice in `gpu-unlock.exe logs`).
- **`v3.0` visibility, SEO metadata & launch drafts (`README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`, `docs/index.html`, `docs/technical.html`, `docs/v3.0_launch_drafts.md`, `.gitattributes`):** Sharpened `<title>`, `<meta name="description">`, Open-Graph, and Twitter-card tags (including the previously missing `twitter:*` tags on `docs/technical.html`) for the single-window `Universal-GPU-Unlock.exe` package with self-signed EFI boot files, no compiling/LLVM, RAM-only operation, and RTX 30/40 S3 sleep persistence (Hibernate on RTX 20 / Modern Standby). Added compact top-level highlights (`Strata` label on the existing RTX 3070 prefill claim, setup-window preview using `program*.png` + `<a id="demo-video">` anchor for a 60–90s demo video) in all three READMEs while keeping them concise, added a Hardware & Compatibility Notes FAQ on `docs/technical.html` covering verified niche hardware (`RTX 2050 Laptop 0x25AD`, `RTX 4070 AD103 0x2709`, `RTX 2060 0x1F08/0x1F11`, `RTX 4060 Laptop InsydeH2O`, mixed Ada + Turing, self-signed cert, `> 32 GB` USB caveat), and drafted unpublished release notes, community post, 60–90s video script, and GitHub Topics in `docs/v3.0_launch_drafts.md` (marked `export-ignore` in `.gitattributes` so it stays out of the release ZIP).
- **Lean repository & single changelog (`CHANGELOG.md`, `src/Build-Release-Zip.ps1`, `.gitignore`):** Merged `docs/CHANGELOG_ARCHIVE.md` (`v1.5–v1.7.9`) into `CHANGELOG.md` so one file holds the entire history, untracked the duplicate `bin/README.md`, `bin/DOCUMENTATION.md`, and `bin/CHANGELOG.md` mirrors (now auto-copied into `bin/` and added to `bin/` inside the ZIP by `src/Build-Release-Zip.ps1`), and removed obsolete `docs/DUAL_GPU_61742_REMEDIATION_PLAN.md` plus `70` unreferenced legacy files under `docs/telemetry/` (all preserved in Git history).
- **One program with a window (`Universal-GPU-Unlock.exe`, `src/win/src/app/`):** replaces `Setup.bat`, seven PowerShell scripts and their menus. It needs no Python and no runtime, is about 1 MB and shares its code with `gpu-unlock.exe` through the library crate in `src/win/src/lib.rs`.
  - **Parts:** `plan.rs` decides what is offered, `app.rs` holds the pages and what a click does, `view.rs` says what stands on a page, `texts.rs` has every text in EN, DE and ZH in one line, `pc.rs` reads the PC, `jobs.rs` does the work on a second thread, `report.rs` writes the report and the shared result, `release.rs` and `zip.rs` get the files, `draw.rs` and `window.rs` draw the window with GDI and no extra library. `plan.rs`, `app.rs`, `view.rs` and `report.rs` never touch Windows, so the tests click through them with simulated PCs.
  - **Decision:** `make_plan()` turns the state of the PC into one offer. Order: card, UEFI mode, a setup that waits for the restart, a failed start that has nothing to set up again, finished installation (paused, skipped by Secure Boot or Fast Boot), room for the partition, then the setup in its different forms (new, update, replace, switched off, waiting for the restart, stopped by CSM). A missing Secure Boot key is no reason to stop: the setup prepares everything and goes to the BIOS afterwards.
  - **Waiting for the restart:** until then the old driver is still the installed one, so comparing it is not enough. `waiting_driver()` in `internal_boot.rs` looks at `AUTOINST.FLG`: written after the start of Windows means that the restart is still due, written before it means that the menu did not open (`E17`). Only the driver of this program, or of a newer one, counts as prepared (`is_prepared()` in `pc.rs`); another build is copied again.
  - **Start page:** the top box has what matters most, each with one click. Not unlocked: **Unlock my card** and **Prepare a USB stick** side by side. Unlocked: **Test the speed**, the speed bars and the switch **Unlock at every start**. Below are one line per switch (`more_switches()` in `plan.rs`: all of them once the unlock is set up or active, before that only what is on and what an RTX 20 needs) and a row of small buttons. The strip about BrightRaider (`Strip` in `view.rs`) stands on every start page without a problem. Its line has to fit next to the button in every language, a test in `draw.rs` measures that. Crosshair and autorun belong to the paid part of BrightRaider, so the line must keep saying that Pro is optional.
  - **One main button per page:** if one step is missing before the card can be unlocked (`restart_first()` in `view.rs`: restart, CSM, Secure Boot, Fast Boot or a skipped start), the speed test is not offered, because it could only show the old speed. After sleep mode it is the main button, and the restart stands beside it. A failed download has **Try again**, which repeats the last click (`tried` in `app.rs`). Messages from the other program parts are technical and in English, so a plain sentence in the chosen language stands above them.
  - **Nothing happens before a click:** at the start, the program only reads the PC and asks the GitHub API for the newest version. It sends nothing about the PC. Without an answer from GitHub everything else still works.
  - **Files:** if the files of the same version lie next to the program (as in the ZIP) or in `Universal_GPU_Unlock_v<VERSION>` in the same folder or in *Downloads*, they are used. Otherwise "Unlock my card", "Prepare a USB stick" and the Dashboard download the ZIP first.
  - **Secure Boot (`secure_boot_blocks` in `preflight --json`):** decided only in `secure_boot_blocks()` in `src/win/src/install.rs`; the program and `install internal` (also with `--dry-run`) both use it. It is true if my certificate is not in `db`, the unlock did not run at the current start (boot log or `AdaUnlockBootPhase`), and the board is not from MSI. [MSI ships about 290 boards](https://www.tomshardware.com/news/security-researcher-discovers-secure-boot-disabled-on-290-msi-motherboards) with `Image Execution Policy: Always Execute`: they check signatures, but start every file. Windows cannot read that setting. If it is on `Deny Execute`, the unlock does not start, Windows starts as usual, and the program shows `E17`. If `secure_boot_blocks` is true, the program still copies everything (`key_follows` in `install_internal()`), also `AdaUnlock_SecureBoot.cer`, because the BIOS can only read the key from such a partition. Then it shows the BIOS page. The command line stops instead. Seen on my MEG X570 ACE on 2026-12-22: Secure Boot on, key not in `db`, and both the boot menu (started through `BootNext`) and the driver ran.
  - **Up to date or not:** `evaluate_stickless_upgrade_roots()` compares the active driver and the `.bin` files of each `*-ASSETS` folder with the release. Notes in these folders are not copied to the PC and do not count. A program that is older than the unlock on the PC never replaces it (`decide_status()` in `pc.rs`).
  - **Rights:** the program starts without administrator rights. A click that needs them starts it once more through UAC, at the same place on the screen and with the same page (`--lang`, `--do`, `--drive`, `--pos`). There the check runs again, because only an administrator can read the Secure Boot `db` and `DriverOrder`. A drive is only made smaller if the user has seen its letter (`--drive`), and a stick is only written if it is still the same one. `--do` accepts only fixed words, never a path; undoing and erasing always ask again in the window.
  - **Steps of "Unlock my card":** RTX 20 setting if needed, end a pause, create the partition (not with RTX 20 only, see below), `install internal` as a dry run, remove an older unlock if it is in the way, `install internal`. The dry run comes before the removal, so a PC never loses a working unlock because of a setup that cannot finish.
  - **Partitions and sticks (`disk.ps1`):** the only PowerShell that is left. It is compiled into the program and reaches a hidden `powershell.exe` through stdin, so there is no script file on the PC and no execution policy in the way. It answers with one line of JSON and has no texts for the user. Actions: `partition`, `split`, `join`, `undo-plan`, `undo`.
  - **BIOS:** `shutdown /r /fw` with a second try, because some PCs refuse the first request. `Board::way()` in `plan.rs` has the key for the full menus and the way for ASUS, MSI (older and newer boards), ASRock and Gigabyte, and a general one for all others; `docs/index.html` has the same names in `WAYS`. The QR code (`src/win/src/qr.rs`) opens the project page for this board on the phone.
  - **BitLocker (`pause_bitlocker()` in `win32.rs`, `disk.ps1`, `internal_boot.rs`):** the TPM remembers what runs before Windows, so Windows may ask for the recovery key after the setup. If the Windows drive is protected, `manage-bde -protectors -disable C: -RebootCount` pauses it for one start, or for two if the BIOS comes in between. Windows switches it on again by itself. If the pause fails, the page says that the key may be needed. For `GPU_UNLOCK`, `disk.ps1` and `internal_boot.rs` perform a read-only BitLocker check (never disabling BitLocker or deleting encrypted volumes) and report clear guidance to set up with Secure Boot off first and re-enable it afterwards with `AdaUnlock_SecureBoot.cer` (`refs #53`). Any failure hiding the drive letter is returned as a warning rather than swallowed.
  - **While it works on the PC,** the window cannot be closed. A second start brings the open window to the front.
- **One-time installation by the boot menu (`GuTakeAutoInstall`, `GuAutoInstallCountdown` in `src/boot_io.c`):** the last step of `install internal` writes `\GPU-UNLOCK\AUTOINST.FLG`. The menu ignores it on USB, deletes it before the countdown and only goes on if the file is really gone, so it can never repeat. After 10 seconds (`Esc` cancels), `BOOTX64.EFI` installs the driver and unlocks in the same start, with S3 persistence on RTX 30/40. If Windows cannot be started from there, it restarts and the driver does the work. If the unlock fails, `GuDisableDriverOption()` switches the new driver off, because it would stop in the same way at the next start. With legacy CSM video (`GuAutoStopForCsm`) nothing is installed or unlocked; the log line is what `CSM_STOPPED` in `logs.rs` reads. If the flag cannot be written, the setup asks for `I` and `INSTALL` as before.
- **Did it work? (`BootResult` in `src/win/src/logs.rs`):** no part of this tool starts with Windows. `Universal-GPU-Unlock.exe`, `gpu-unlock.exe status` and the Dashboard read the newest boot log when the user opens them. `MENU_NOT_STARTED` (`E17`) means that there is no log from this start and `AUTOINST.FLG` is older than this start, so the boot menu never ran. `FAILED` (`E02`) means that the unlock ran and did not finish (standalone `Operator I:` / `Operator R:` logs are marked `menu_action_only` and ignored as unlock attempts, `refs #56`; `E02` also shows a `Shift + Shut down` cold-boot tip, `refs #53`), `CSM_STOPPED` (`E01`) that it stopped because of CSM.
- **Download and update (`src/win/src/app/release.rs`):** reads the newest release from the GitHub API, accepts only the ZIP file of this repository, and compares size and SHA-256 with the values of GitHub. After unpacking into a new folder, version and structure must fit, and `BOOTX64.EFI` and `AdaUnlockDxe.efi` must carry my certificate, which is built into the program. The checksum comes from the same place as the file, so it finds a broken download; the signature is what protects the boot files. The two Windows programs are not signed. An update also opens the program of the new folder; the old folder stays. Nothing is updated without a click. While the card is unlocked, an update is not urgent: `update_button()` in `view.rs` puts it beside **Test the speed**, and the line at the top says which version is in use. In every other state the link to a newer release is in the line at the top. **Not tested yet:** the download inside the window, because no release has the program yet (the parts are tested with a prepared ZIP).
- **Remove the unlock (`undo_plan()` and `undo()` in `jobs.rs`, `Get-GuUndoPlan` in `disk.ps1`):** the page lists every step first. Then the same code as `gpu-unlock.exe uninstall --include-esp --clean-windows` runs and everything stops if it fails. `uninstall_windows_settings()` in `install.rs` resets every setting that has a switch or a command: wake task, Idle Guard, RTX 20 setting, *Sleep* and *Hibernate* in the Start menu. Hibernation itself stays on, because Windows may use it for other things. The partition is only deleted if there is exactly one, on an internal GPT disk, with the expected label, type and size, neither boot nor system, and without foreign files. It must still be the one that the page showed. Only a lettered drive directly before it grows, and only by that space.
- **Log (`save_log()` in `jobs.rs`):** copies the newest `RUN*.TXT` files into `Boot-Logs\` next to the files of the tool and packs them into `Support_Bundle_<time>.zip`. It asks for administrator rights only if the log is on the boot partition of Windows.
- **Report and result (`src/win/src/app/report.rs`):** `problem()` and `result()` write the title and the finished text for a GitHub issue or a post in GitHub Discussions. For an issue, the title and the table go into the address (`title=` and `body=`, both described by GitHub), and only the log goes into the clipboard. As administrator the program opens the page through `sys::start_as_user`, so that the browser gets no administrator rights. `CreateProcessWithTokenW` takes no command line with more than 1,023 characters (measured), and the browser does not open with a longer one. So above `ADDRESS_LIMIT` (940) the address only has the title and the clipboard has everything, as before `v3.0.2`. `address()` shortens a title that would be too long by itself, for issues and discussions. Usual reports need 500 to 900 characters. `Report::filled_in` tells the page in the window which of the two it is. If the text could not be copied, the browser is not opened either, and the page only has the button **Open the page again**. Without a log nothing is copied and there is one step less. A post in GitHub Discussions still has only the title in its address, because GitHub does not say that a text works there. These details reach GitHub when the page opens, which is after the click on **Report the problem**. 9 of the first 16 posts that the program had prepared since `v3.0.0` came without the table (problem reports `#55`, `#60` and `#75`, and 6 results), most likely because the user had not pressed Ctrl+V. `T::ReportSafe` stands below, because spam accounts had posted a harmful PowerShell command in three issues (`#51`, `#60`, `#65`). The log itself does not know mainboard, BIOS version and Windows version (it is written before Windows), so the program adds them. That only happens if the log is from this PC (`is_from_here()`: on an internal drive, or from this start and with the same card); otherwise the report asks for them. A log over 50,000 characters is shortened in the middle, because GitHub takes 65,536. `without_name()` removes user names from paths, no matter how `Users` and the slashes are written. There is no serial number and no network address in it, and the program sends nothing by itself.
- **Older versions (`src/win/src/older.rs`, `older/`):** the two boot files of `v2.6.0`, `v2.5.0` and `v2.4.1`, about 1.7 MB together, with their checksums in the code. The firmware files are the same in all of them. For a stick, `build_usb_manifest()` takes the older boot files. On the PC, `install_on_pc()` puts the older driver in the place of the present one and keeps the `Driver####` entry, because only the firmware knows the full path of the drive; every step is undone if one fails. Only `v2.6.0` may go on the PC, because older drivers do not switch themselves off after three interrupted starts. The link **Older version** is small on purpose: beside the version number at the top (`by()` in `view.rs`), where **To the newest version** stands afterwards, and on the page after a failed start. **Prepare a USB stick** always takes the newest version. **Back to 2.6 and report** only appears if a log on this PC shows that this version unlocked the same card (`way_back()` in `plan.rs`). The choice is saved, so the program does not offer the same update again until there is a newer one. After the way back, **Report a problem with 3.0** stands beside **Test the speed**, but only if the replaced version did not run here: `ran()` in `pc.rs` looks at the last start in which its driver worked alone, because right after a setup the driver from before may still have unlocked the card. The button goes away after the report or as soon as there is something newer.
- **Built-in speed test (`src/win/src/gpu_speed.rs`, `spirv.rs`, `gpu-unlock.exe speed [--json]`, `verify --builtin`):**
  - **How it works:** a Vulkan compute shader multiplies FP16 cooperative matrices, which run on the tensor cores. The shader is put together in `spirv.rs`, so no SDK and no extra crate is needed. A second shader measures normal FP32 speed. The test runs in its own process with a time limit of 60 seconds, so a driver crash cannot take the check with it.
  - **Verdict:** the result is compared with `1024 FLOP x SM count x measured SM clock`. NVIDIA's Ada whitepaper (appendix A) lists the same value as the peak for RTX 20, 30 and 40, and half of it with FP32 accumulation, which is what a locked card reaches. `>= 75%` is `UNLOCKED`. `<= 60%` is `STOCK`, but only if the FP32 shader reaches at least `60%` of its own peak, because otherwise the card is busy or throttled. Everything else is `UNSURE`, and then the boot log decides.
  - **TFLOPS that fit the published results (`matmul_tflops`):** the verdict comes from a shader that keeps its small matrices close to the cores. That reads higher than PyTorch (302 to 316 instead of 246 to 248 TFLOPS on my RTX 4090), so its TFLOPS are only in `speed --json` (`tensor_tflops`) and the programs show its percent. For the TFLOPS value, a third shader does the same job as `benchmark_gemm` in `tools/gu_benchmark.py`: `C = A x B` with two `4096 x 4096` FP16 matrices in VRAM and FP32 sums. The driver splits the tiles itself (`VK_NV_cooperative_matrix2`). Four tile sizes are tried briefly, and the fastest is measured seven times (median).
  - **Compared with PyTorch:** seven rounds in turn on my idle RTX 4090 gave 230 to 248 TFLOPS here and 197 to 247 with PyTorch, which varies more from run to run. The last three rounds, with the finished program: 248, 246 and 248 here, 246, 247 and 210 with PyTorch. I checked six numbers of the result matrix against a calculation on the CPU. Without the unlock (`DISABLE.FLG`, 2026-12-22), three rounds in turn: 148 to 149 here, 149 to 153 with PyTorch. A locked card needs the small tile `128 x 64 x 32`; without it, only 139 came out. **Not compared yet:** all other cards. A report with both values from another card helps.
  - **Busy card (`busy`):** a program that fills the VRAM slows down the large test much more than the peak test (94 TFLOPS instead of 232 next to a running chat model, with the peak test still at 95%). Below half of the peak test the programs say that the value is too low, and the Dashboard does not keep it.
  - **Without `VK_NV_cooperative_matrix2`** (older driver) or without 100 MB of free VRAM, only the percent are shown.
  - **Peak test on my RTX 4090 (unlocked):** 302 to 319 TFLOPS, 94 to 99%. **Locked:** 158 TFLOPS, 49%, the same in every round, so both limits of the verdict have plenty of room. **Not measured yet:** any RTX 20 or RTX 30.
  - **Use:** **Test the speed** in `Universal-GPU-Unlock.exe` starts the program a second time as `speed --json`, so that a problem in the graphics driver cannot close the window. `gpu-unlock.exe verify --builtin` runs the same test. The Dashboard prefers PyTorch if it is there. `gu_config.py` stores which test produced a value, and only values of the same test are compared.
- **Error numbers `E01` to `E22`:** `src/uefi_lang.h` (`GU_HELP`, `E01` to `E07` and `E16`), `error_number()` in `src/win/src/logs.rs` (`E01`, `E02`, `E05`, `E08` to `E13`, `E17`), `src/win/src/app/app.rs` (`E08`, `E10`, `E17` to `E20`) and `src/win/src/app/jobs.rs` (`E14`, `E15`, `E20` to `E22`). The explanations are the `errors` lists in `docs/index.html`, in the same order in all three languages. A new number needs an entry there; `tests/check_docs.py` checks that.
- **Secure Boot steps after preparing a stick:** they only appear if the UEFI `db` was read and the certificate is not in it. The page is the same as after the setup without a stick: switch Secure Boot off, or keep it and add the key. `key_menu()` in `plan.rs` has the documented menu names of ASUS and ASRock and a general path for all others.
- **Icon and version of both programs:** `src/win/build.rs` runs `rc.exe` of the Windows SDK. Without it, the build still works and the programs have the default icon. `Universal-GPU-Unlock.exe` also gets `app.manifest` (no administrator rights at the start, sharp on every screen).
- **Setup without a USB stick (`gpu-unlock.exe install internal`, **Unlock my card** in `Universal-GPU-Unlock.exe`):**
  - **Files:** the assets, `\EFI\BOOT\AdaUnlockDxe.efi`, `\EFI\BOOT\lang.cfg` and, last, the boot menu as `\EFI\GPU-UNLOCK\GpuUnlock.efi` go to the internal FAT32 volume `GPU_UNLOCK` (about 189 MB, SHA-256 checked, rolled back on error). If the PC has only RTX 20 cards and no such volume, `find_target()` takes the boot partition of Windows (`windows_boot_partition()` in `disks.rs`: the only EFI system partition on the disk of Windows) with the `TU102-ASSETS` files only, about 30 MB. The menu is not named `BOOTX64.EFI`, so the firmware never starts it by itself. A driver that is already active in `\EFI\Drivers` is not touched until the boot menu installs the new one.
  - **Start:** one `Boot####` entry named `GPU Unlock Setup` (short `HD()` + file path, values read from the GPT) is added at the end of `BootOrder`, and `BootNext` points to it once. Windows stays first. Every variable is read back; if one step fails, all of them get their old values again.
  - **Refused when:** Windows runs in legacy BIOS mode, Secure Boot is on without `AdaUnlock_SecureBoot.cer` in `db`, there is no place for the files or more than one `GPU_UNLOCK` volume, or space is short. `--dry-run` works without administrator rights.
  - **`[I]` from the internal partition (`src/driver_nvram.c`):** the source partition is now a valid target and comes first, the staged driver in `\EFI\BOOT` is preferred over the active one, and files that are already there do not count as missing space. An installation on another internal volume is still updated in its place.
  - **Removal:** `gpu-unlock.exe uninstall --include-esp` also removes the boot entry, its place in `BootOrder`, a matching `BootNext` and `GpuUnlock.efi`.
  - **Tests:** GPT parsing (512 and 4096 byte sectors), the load option layout, rollback of every variable, removal, and four `[I]` cases with mocked volumes. **Tested on real hardware (2026-12-22, MSI MEG X570 ACE, RTX 4090, Secure Boot on, with an earlier build):** `BootNext`, countdown, installation, S3 sleep, undoing everything, and a fresh setup with a new partition (512 MB from the end of a data drive). The same day, an update with `Universal-GPU-Unlock.exe` and the final boot files: `BootNext`, `AUTOINST.FLG` used once, installation (`RUN0004.TXT`), unlock at the next start (`RUN0005.TXT`), `242 TFLOPS`, no driver errors. Undo and a new partition with the program itself also worked there. On 2026-12-23, an update with the final build and only one restart on the same PC: `AUTOINST.FLG` used once, driver replaced, card unlocked in the same start (`RUN0006.TXT` by the old driver, then `RUN0007.TXT` by the setup, which keeps an unlocked card as it is). 70 s from the click to the sign-in, 36 s of them between Windows off and Windows on, including the countdown of 5 s. S3 sleep after this start: still unlocked, `241.5 TFLOPS`, no driver errors. Then back to `v2.6.0` with the program: the older driver was swapped in at once and unlocked the card at the next start (`RUN0008.TXT`). That was a normal restart without a setup: 58 s from the click to the sign-in, 20 s of them between Windows off and Windows on. **Not tested yet:** the way forward again, a start in which the final driver unlocks by itself, the boot partition way for RTX 20, the BitLocker pause, and other boards. Some may ignore `BootNext`; the program then points to the boot-key menu and the USB stick. The boot files were built again after these tests (`c520992e`, same behavior intended, `refs #50`); this last build has not run on the real PC yet.
- **BIOS `Fast Boot` hint (`src/win/src/win32.rs`, `logs.rs`, `install.rs`, `tools/quick_check.py`, `tools/dashboard_i18n.py`, `refs #27`, `#37`):**
  - **Signal:** `bios_fast_boot_suspected()` reads the newest `Microsoft-Windows-Kernel-Boot` event 30 (no administrator rights needed) and reports `true` only if the PC runs in UEFI mode, the event belongs to this start and `LoadOSImageStart` is exactly `0`.
  - **Result:** without a log from this start, `classify_boot_result()` returns the new code `FAST_BOOT` instead of `UNKNOWN`. The sentence starts with `NOT SURE.`, or with `NOT UNLOCKED.` if the speed test shows factory speed. `quick_check.py` keeps exit code `2` without PyTorch. A log from this start always wins.
  - **Administrator diagnostics:** `FirmwareBootDiagnostic` has the new field `fast_boot_suspected`. If `AdaUnlock` is in `DriverOrder` but did not run, the hint names Fast Boot; a missing certificate in `db` still comes first.
  - **Limits:** the values with Fast Boot come from one ASUS B550-I. How to read the value by hand is in `docs/OPERATIONS_AND_PERSISTENCE.md`.
- **1 MB alignment of the `GPU_UNLOCK` partition:** the source volume gives up 512 MB plus the odd rest above the last 1 MB boundary, because `New-Partition` can reject an unaligned offset.
- **Per-GPU breakdown in `gpu-unlock.exe status [--json]` (`src/win/src/main.rs`):**
  - Added additive `gpus` array (`StatusGpuEntry`) to `StatusChecklist` JSON output and compact per-GPU lines in text mode showing model, architecture, PCI ID, VRAM, `ReBAR` state/BAR1 size, `CM_POWER_DATA` current state (`D0..D3`), `WakeFromD3`, parent Root Port `S3` mapping, Turing GSP state, and `Idle Guard`. Falls back to `display_adapters` when NVML is unavailable.
- **USB sticks over 32 GB (`src/win/src/disks.rs`, `src/win/src/app/disk.ps1`):**
  - Only a USB disk that is not a boot, system, read-only, offline or clustered disk and has an ID can be chosen. The disk from which the program runs is refused, and so is a stick with more than one partition with data.
  - The page says in red that everything will be deleted, and the button names the drive. Then the stick gets `1 GB` FAT32 (`GPU_UNLOCK`) for the start and exFAT (`USB_DATA`) for files. A disk that looks like an external hard drive gets an extra warning. The same page can turn a split stick back into one full-size exFAT drive. *Not tested yet with a real stick over 32 GB.*
- **Standalone Linux & Multi-Boot guide (`docs/LINUX.md`):**
  - Documented OS-agnostic UEFI boot, manual USB layout, Secure Boot / MOK notes, multi-boot `Driver####` behavior with GRUB/systemd-boot/rEFInd, PyTorch verification, `DISABLE.FLG` pause, and removal (linked from `README*.md`).
- **Mixed-architecture `[I]` installs, multi-GPU display reconnect & Secure Boot `db` diagnostics (`src/`, `src/win/src/`, `tools/gu_benchmark.py`, `refs #47`, PR `#48`):**
  - Adopted PR `#48` (`GuSetInstallArchMask`, `GuGetArchAssetsFor`, reconnect loop across every GPU in `app.c` / `dxe_main.c`), plus two review fixes: deduplicated the byte-identical `gsp_ga10x.bin` via `alt_gsp_path` on Ada + Ampere installs (saving ~80 MiB), deferred `GuReleaseStagedVbiosEfiImage()` until `allow_fallback_gop == TRUE`, logged accurate `needed_mb` on `EFI_VOLUME_FULL`, and reset `InstallArchMask` after `RunInstall()`.
  - Added read-only UEFI `db` check (`win32::check_adaunlock_cert_in_secure_boot_db`, `read_efi_variable` expanded to 256 KiB) so missing `AdaUnlock_SecureBoot.cer` is reported directly in `preflight` / `DriverOrder` diagnostics instead of blaming board `DriverOrder` bugs.
  - Raised plain RTX 4070 benchmark threshold (`68.0 -> 72.0`, `stock_typical 52.0 -> 58.0`) and documented the `#47` mixed RTX 4070 + RTX 2060 benchmark across `README*.md`, `docs/DETAILS*.md`, and `docs/technical.html`.
- **13-Point Post-v2.4.1 Code-Review Hardening (`src/`, `src/win/src/`, `tools/`):**
  - **UEFI key notifies & `DXE_PEND.CNT`:** `GuInitDxeKeyNotifies()` uses `EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL->RegisterKeyNotify` for `SCAN_ESC` and setup/boot-menu keys (`Del`, `F1`, `F2`, `F8..F12`) without calling `ReadKeyStroke()`, unregisters handles cleanly on OS handoff, and pairs with `OsIndications & 0x1` (`BOOT_TO_FW_UI`) to avoid counting BIOS Setup visits toward the 3-strike `[AUTO-DISABLE]`. *Caveat: keys tapped before `AdaUnlockDriverEntryPoint` runs are not retroactively observed by `RegisterKeyNotify`; live firmware behavior must be validated on hardware.*
  - **Idle output child edges:** `IdleOutput()` checks `Plan.idle[k] == h` before `ProtectedHandle(h)` so duplicate `DevicePath`/`PciIo` child edges for the same idle output succeed, and `Consumers()` logs the refusal reason (`null-controller`, `protected-handle`, `idle-table-full`) with handle/controller/protocol/attrs.
  - **Switches (`plan.rs`, `pc.rs`, `jobs.rs`, `v3.0.0`):** the page shows automatic unlock, *Hibernate* in the Start menu, Idle Guard, *Sleep* in the Start menu and, only with an RTX 20 card, GSP. They use the same functions as `gpu-unlock.exe tweak <target> status|enable|disable`. On a PC without the unlock only the switches appear that are on, and the one for RTX 20, because a start from the stick needs it too. *Hibernate* does not appear there, because many people have it on anyway. `tweak_hibernate()` in `tweak.rs` sets `ShowHibernateOption` under `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\FlyoutMenuSettings` (`1` shown, `0` hidden) and, when switched on, also runs `powercfg /hibernate on`. The first change saves the old value as `hibernate_backup` in `config.json`. The removal puts it back (`restore`) and changes nothing if the switch was never used. Every change also deletes `Fast-Unlock-Sleep.lnk`, the desktop button of older versions.
  - **Files on a USB stick (`TOOL_FILES`, `OLD_STICK_FILES` in `src/win/src/install.rs`):** an update of the stick also removes `Setup.bat` and the other replaced files of older versions, inside the same transaction.
  - **Pause (`gpu-unlock.exe tweak auto-unlock status|pause|resume`, `v3.0.0`):** the driver reads `DISABLE.FLG` only on the drive it starts from. `auto_unlock()` in `src/win/src/logs.rs` therefore counts a pause next to the driver on an internal drive, and on a stick only if no internal drive has the driver. Switching on again removes `DISABLE.FLG` and the start counter `DXE_PEND.CNT` from every drive. The switch and the button **Switch on** in the program use the same code.
  - **Messages & exit codes:** `[AUTO-DISABLE]` texts in `logs.rs` / `verify.rs` instruct users to boot from the USB stick and press `I`. `quick_check.py` and `dashboard_i18n.py` treat `AUTO_DISABLED` and `DXE_BYPASSED` as `NOT_UNLOCKED` (exit `1` without PyTorch, red Dashboard status).
  - **ESP threshold, scripts & config:** `min_esp_mib_for_adapters()` sets `32 MiB` (Turing-only), `85 MiB` (Ada/Ampere/unknown), or `115 MiB` (mixed Turing + Ada/Ampere) and suppresses the warning when `installed_on_disk` is `true`. Fixed `!ERRORLEVEL!` delayed expansion in `Setup-FastResume.bat` (since removed) and added a transient `OSError` retry without quarantine in `tools/gu_config.py`.

---

### v2.6.0 operations & safety updates (includes Issue #45 test build v2.5.1)
- **DXE safety escape hatches (`src/dxe_main.c`, `src/boot_io.c`, `src/boot_io.h`, `refs #45`):**
  - Create `\GPU-UNLOCK\DISABLE.FLG` (or `\AD102-UNLOCK\DISABLE.FLG`) on the boot volume to persistently bypass `AdaUnlockDxe.efi` without deleting `Driver####`.
  - Tap `ESC` early during POST (`SCAN_ESC` buffered before DXE entry) for a one-boot skip.
  - `\GPU-UNLOCK\DXE_PEND.CNT` auto-disables `Driver####` after 3 consecutive early-BDS DXE boots that never reach `ReadyToBoot` or OS-loader `StartImage`.
- **No silent USB fallback (`src/driver_nvram.c`, `src/uefi_lang.h`, `refs #45`):**
  - When an internal ESP/volume exists and lacks space or fails staging, `[I]` now refuses to silently register `Driver####` on the USB stick and points to `Setup.bat [3]` in EN/ZH/DE.
- **Simplicity-First Polish & Subtle BrightRaider Branding (`Setup.bat`, `tools/Setup-AdaUnlock.ps1`, `Check-GPU-Unlock.bat`, `tools/gpu_dashboard.py`, `docs/index.html`, `docs/images/`, `README*.md`):**
  - Added ZIP-preview detection warning in `Setup.bat`, motherboard boot-menu key auto-detection (`Win32_BaseBoard`) + prefilled `?lang=..&board=..` phone URL in `Setup-AdaUnlock.ps1` and `docs/index.html`, traffic-light readiness colors, Windows Security / Protection History guidance, smart prepared-stick update hint in `[1]` (preserving menu numbers `[1..5]`), and one-click `Support_Bundle_*.zip` + clipboard summary in `[5]`.
  - Added Dashboard **Copy Result** share snippet, **Remove Auto-Unlock** button (`gpu-unlock.exe uninstall --include-esp`), gentle efficiency tip for `>= 300 W` unlocked cards, resized BrightRaider logo assets (`docs/images/brightraider-logo.png`, `tools/brightraider-logo-24.png`), `docs/images/og-preview.png` OpenGraph card, and subtle links to sibling public projects `BrightRaider` and `CoreCurve` (formerly `CoreCurve`; plus signature lines in `Check-GPU-Unlock.bat` and `gpu-unlock.exe status`).
- **Pre-Flight ESP Check, Bypass Diagnostics, Status Checklist & Multilingual Helpers (`src/win/src/`, `tools/`, `docs/index.html`, `docs/ROADMAP.md`):**
  - `gpu-unlock.exe preflight` (and `Setup.bat [1]`) now checks internal EFI free space when elevated and warns before `[I]` if `< 85 MiB` free and no `GPU_UNLOCK` partition exists; `logs.rs` / `verify.rs` surface `DISABLE.FLG`, `DXE_PEND.CNT`, `[ESC BYPASS]`, and `[AUTO-DISABLE]`.
  - Added read-only `gpu-unlock.exe status [--json]` all-in-one checklist (`Result`, `S3`, `DriverOrder`, `ESP / Space`, `DISABLE.FLG`, `DXE_PEND.CNT`, `Idle Guard`, `Turing GSP`, `Wake Re-Apply`, `Latest Log`).
  - Added silent 2-second `/releases/latest` update notice in `Setup.bat` and background thread in `gpu_dashboard.py`, clickable 4-card Troubleshooting helper in `docs/index.html` (`#help`), trilingual EN/DE/ZH `.ps1` UIs for `Toggle-DXE-Bypass`, `Toggle-Turing-GSP`, and `Toggle-Sleep-Button`, and deferred backlog notes in `docs/ROADMAP.md`.
- **Support & Tooling Helpers (`tools/compare_run_logs.py`, `tools/Toggle-DXE-Bypass.bat`, `tools/Toggle-DXE-Bypass.ps1`, `.github/ISSUE_TEMPLATE/bug_report.md`, `.github/workflows/gpu-topology-diagnostic.yml`):**
  - Added offline `RUN*.TXT` side-by-side comparison helper `tools/compare_run_logs.py` (`--only-diff`, `--json`) and `tools/Toggle-DXE-Bypass.bat` (`DISABLE.FLG` / `DXE_PEND.CNT` toggle, temporary ESP mount/unmount when needed).
  - Updated `bug_report.md` to guide users to `Setup.bat [5]`, `F11`/BIOS `BootOrder` info, and `Win+Ctrl+Shift+B` / Power-button checks for S3 black screens.
  - Expanded CI Python step in `.github/workflows/gpu-topology-diagnostic.yml` to run all `tests/test_*.py` suites and `py_compile` across `tools/*.py`.
- **Community Benchmarks (`README*.md`, `docs/DETAILS*.md`, `docs/technical.html`, `refs discussion #44`, `refs discussion #46`):** Added `@CrossssoveR`'s `RTX 4090 24GB` (`MSI MAG X870 TOMAHAWK WIFI`, `9800X3D`, `v2.5.0`, `274.8 TFLOPS`, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot ON, `#45` USB fallback tracked) and `@khladky`'s `RTX 4060 8GB` (`v2.3.2`, `+30%+` in ComfyUI & Topaz).
- **Usability & maintainability:** SHA-256 skip for unchanged files during USB updates (`src/win/src/install.rs`), self-update in `Setup.bat [2]` (`tools/Setup-AdaUnlock.ps1`), collapsible *Advanced* tuning sliders in `tools/gpu_dashboard.py`, read-only `load_user_config_from` vs. write-path `load_user_config_for_write` (`src/win/src/model.rs`), `docs/index.html` `CARDS` check in `tests/check_device_id_sync.py`, and unified `_gpu_selector_matches`.

### v2.5.0 operations & fixes
- Trilingual setup/check output (`Setup.bat`, `Check-GPU-Unlock.bat`, `gpu-unlock.exe`), `RTX 4070 AD103` (`10DE:2709`), read-only `CM_POWER_DATA` diagnostics, Discussion `#43` RTX 4090 benchmark, and comprehensive UEFI C / Rust / Python / PowerShell / Batch hardening. See `CHANGELOG.md` for full details.

### v2.4.1 operations & fixes
- **Check without Python, one clear answer & plain words:** `Check-GPU-Unlock.bat` works without Python again, every check ends with a `RESULT` line, and boot menu, setup and Dashboard use simple texts. Details: sections 13.67 and 13.68. The unlock and S3 code is unchanged from `v2.3.5`.

### v2.4.0 operations & fixes

- **Dashboard Without Stalls & Battery-Aware Idle Guard (`tools/gpu_dashboard.py`, `tools/gu_system_info.py`, `src/win/src/`):**
  - All hardware queries run in the background (longest stall 453 ms -> 6 ms), and an active Idle Guard on battery power is flagged within 15 s of unplugging.
- **RTX 2060 Mobile (`0x1F11`) & RTX 2050 Verdict (`src/gpu_device_ids.h`, `tools/gu_system_info.py`, `refs #40`):**
  - Added the RTX 2060 Mobile ID and profiles. The RTX 2050 verdict requires the `BF16` result, because stock cards already show an `FMLA32/FMLA16` ratio of about `1.01x`.
- **Windows Tools in Modules & Correct DXE Phase (`tools/gu_*.py`, `src/win/src/`):**
  - `gu_system_info.py` is split by topic, every Windows query has one source, and `preflight` shows the real DXE boot phase.
- Details: sections 13.65 and 13.66. The unlock and S3 code is unchanged from `v2.3.5`.

### v2.3.5 operations & fixes

- **RTX 2050 Mobile (`0x25AD`, `GA107`) Support & `BF16` Verdict Calibration (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `tools/gu_system_info.py`, `tools/quick_check.py`, `tools/gpu_dashboard.py`, `refs #40`):**
  - Added verified `0x25AD` (`GU_AMPERE_DEVICE_IDS` & `is_mobile_gpu_device_id()`), validated `[U]` / `[P]` execution on ASUS TUF A15 (**`26.81 TFLOPS BF16`**, `+96%` vs. `13.67` baseline, `1.00x` `FMLA32/FMLA16`), calibrated `"2050"` / `"2050 laptop"` / `"2050 mobile"` / `"2050 max-q"` thresholds, and added `tflops_bf16` Ampere `UNLOCKED` verdict support.
- **`UEFI ConfigurationTable` Plaintext GUID Labels, S3 Scope Clarity & Zephyrus G16 Verification (`src/s3_facs.c`, `docs/OPERATIONS_AND_PERSISTENCE.md`, `README*.md`, `refs #37`, `refs #39`):**
  - Added `GuConfigTableGuidLabel()` plaintext tags for standard UEFI/ACPI/SMBIOS/EDK2 tables in `RUN*.TXT`, clarified universal single-GPU & multi-GPU S3 support across RTX 30/40 (keeping RTX 20 excluded), logged `@KunalSoude`'s Zephyrus G16 GU605MV `MSHybrid` RTX 4060 Laptop result (`53.79 TFLOPS FP16` / `54.38 TFLOPS BF16`), hardened C boundary tests (`test_bar0_guard.c`, `test_multi_gpu_second_preflight.c`, `test_s3_non_identity.c`), sanitized `BOOT_LOG_INFO.txt` exported paths, and added initial GOP garbled-text troubleshooting notes.

### v2.3.4 operations & fixes

- **InsydeH2O Laptop Complete Fix & Hardware Verification (`src/port.h`, `src/unlock_release.c`, `tests/test_bar0_guard.c`, `tests/test_multi_gpu_second_preflight.c`, `refs #36`):**
  - Fixed all four InsydeH2O firmware quirks discovered sequentially on `Monster Tulpar T5 v23.1.2` (`InsydeH2O 1.07.18RFO`, `RTX 4060 Laptop 10DE:28A0`, `v2.3.4-test1..test4` verified on hardware at **`53.93 TFLOPS FP16`** / **`51.0 TFLOPS BF16`**, **`+89.2%`**): `AddrRangeMax == 0xffffff` BAR0 alignment mask in `GuValidateBar0Attributes()`, sibling `EfiBootServicesCode` `LoadedImage` / memory-map resolution for redirected `Driver(1)->Stop` callbacks, `ConPlatformDxe` `gEfiConsoleOutDeviceGuid` (`0xd3b36f2c`) / `gEfiStandardErrorDeviceGuid` (`0xd3b36f2d`) stage-1 console teardown on `Plan.gop`, and post-FLR (`Gu.flrs == 1`) clearing of linked Vendor-Specific Capability (`CapID = 0x09`) payload DWORDs (`0xb8`, `0xbc`) in `ConfigStable()`.

### v2.3.3 operations & fixes

- **InsydeH2O BAR0 Diagnostics, 64-Bit BAR0 Decoding & Safe Fallback (`src/port.h`, `src/gpu_discovery.h`, `src/gpu_discovery.c`, `src/profile.c`, `src/s3_resume.c`, `refs #36`):**
  - Added full diagnostic logging on `GuValidateBar0Attributes()` failures (`attr_s`, `support`, `Gu.bar_base`, `Gu.bar_size`, PCI config `c0`/`cmd`/`c4`/`c5`, and ACPI resource descriptor fields), implemented 64-bit `GuExtractBar0Base()` (`(Config[4] & 0x6U) == 0x4U` -> `(UINT64)Config[5] << 32`, with >4 GiB S3 guard in `GuS3PrepareAndRegister()`), and added safe InsydeH2O support (host-translated descriptors matching `Gu.bar_base`, exclusive `Max == Min + 16 MiB`, and read-only PCI BAR0 + `PMC_BOOT_0` fallback when `GetBarAttributes` returns `EFI_UNSUPPORTED`/`NULL`) while keeping the strict `16 MiB` BAR0 guard intact.
- **Unified SM Clock-Cap Presets & CLI Shortcuts (`src/win/src/model.rs`, `src/win/src/nvml.rs`, `src/win/src/main.rs`, `tools/gu_system_info.py`):**
  - Unified `resolve_clock_cap_presets()` around `78%` (`Max Eff`) / `85%` (`Sweetspot`) of GPU `max_mhz` clamped on Ada at `2300 / 2450 MHz`, added `--sweetspot` / `--efficiency` CLI flags, and synced `config.json` `clock_lock` updates.
- **Verified RTX 3080 Ti Laptop (`GA103M`, `0x2420`) & Operations Docs (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `docs/OPERATIONS_AND_PERSISTENCE.md`, `DOCUMENTATION.md`):**
  - Added kernel/PCI-ID-verified `0x2420U` to `GU_AMPERE_DEVICE_IDS` and `is_mobile_gpu_device_id()`, documented `@ArinMn`'s `ShellOpt` `"-nomap -noversion -delay:0"` (`{158DEF5A-F656-419C-B027-7A3192C079D2}`, `refs #27`), and added S4 Hibernate `\Driver\vpcivsp` Event 40 (`0xC0000184`) / Hyper-V / VBS troubleshooting notes.

### v2.3.2 operations & fixes

- **Verified RTX 4060 Ti (`AD104`) Device ID `0x2788U` (`src/gpu_device_ids.h`, `tests/test_turing_local.c`, `src/win/src/model.rs`):**
  - Verified `0x2788` (`"NVIDIA GeForce RTX 4060 Ti"`, `AD104` die variant) against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids`, added `X(0x2788U)` to `GU_ADA_DEVICE_IDS`, and added unit tests in `tests/test_turing_local.c` and `src/win/src/model.rs` (refs `#35`).
- **MSI Z390 Follow-Up (`docs/OPERATIONS_AND_PERSISTENCE.md`):**
  - Updated `#27` notes with `3/3` UEFI Shell `BootOrder` verification plus survival and clean re-unlock across `2` hard shutdowns, `2` resets, and `2` PSU crash reboots.

### v2.3.1 operations & fixes

- **Verified Mobile PCI Device IDs & Profiles (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `tools/gu_system_info.py`):**
  - Added hardware/kernel-verified mobile IDs `0x2460U` (**RTX 3080 Ti Laptop GPU**, `GA103M`, `nv-uefi-unlocker#331`) and `0x28e1U` (**RTX 4050 Laptop GPU**, `AD107M`, `Windows-GPU-UNLOCK#603`) verified against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids`, updated `is_mobile_gpu_device_id()` in `src/win/src/win32.rs`, and added `"3080 ti laptop"` / `"3080 ti mobile"` / `"3080 ti max-q"` `CARD_PROFILES` strictly ahead of desktop `"3080 ti"` (while confirming existing `"4050 laptop"` / `"4050 mobile"` / `"4050 max-q"` thresholds fit `0x28e1`).
- **Turing Big-WPR vs. Small-WPR Architectural Documentation (`DOCUMENTATION.md`):**
  - Documented in Section `10.2` why `EnableGpuFirmware = 1` (`tools/Toggle-Turing-GSP.bat`) remains mandatory on Turing (`unlock_transaction_layout()` allocates `heap_request = 88 MiB` Big-WPR vs. ~`960 KiB` Small-WPR) while keeping `src/vendor/unlock_610.c` / `layout_610.c` completely untouched.
- **S3 `ShadowFACS` Fallback Hardening (`src/win/src/win32.rs`, `src/win/src/logs.rs`, `tools/gu_system_info.py`, `docs/OPERATIONS_AND_PERSISTENCE.md`):**
  - Hardened the no-current-boot `FirmwareCtrl != RealFACS` fallback by verifying kernel `HKLM\HARDWARE\ACPI\RSDT` / `XSDT` contains Plan C `ShadowFADT` (`FirmwareCtrl - 0x200`) and Plan C `+0x400` page alignment, preventing shifted stock `RealFACS` addresses (such as `0x8EB1D040 -> 0x8EB1D080` observed on `MSI MPG Z390 GAMING PLUS` in Issue `#27`) from falsely reporting `S3 ARMED (ShadowFACS in FADT)`, clearly flagging stale `RUN*.TXT` logs as `"from an earlier boot"`, and documenting the `2/2` hardware-verified internal-ESP UEFI Shell `startup.nsh` workaround for intermittent Z390 `DriverOrder` dispatch.

### v2.3.0 operations & fixes

> The v2.3.0 review hardening (Idle Guard status/backup/disable, Dashboard freeze, bridge diagnostics, stickless check, Ada readout, Turing `[P]`) is described in section 13.59 and under `Fixed & Hardened` in the v2.3.0 entry of `CHANGELOG.md`.

- **Chained Multi-GPU ACPI S3 Persistence (`src/multi_gpu.c`, `src/s3_facs.c`, `src/s3_facs.h`, `src/s3_resume.c`, `tests/test_s3_resume.c`):**
  - Removed the blanket `count > 1` S3 disable in `GuUnlockAllGpus()`; mixed setups containing Turing cards register S3 on the Ada/Ampere GPU, while multi-Ada/Ampere rigs arm `GuS3SetMultiGpuChainMode(TRUE)` and chain each GPU's low `< 1 MB` Real-Mode wake trampoline (`Tramp[0] -> Tramp[1] -> ... -> OS WakingVector`) through `GU_HIGH_CHAIN_SLOTS_OFF` (`HighAcpiPage + 0x0700`) sharing one `ShadowRSDP`/`ShadowFACS` hierarchy.
- **Stickless `[I]` Upgrade Preflight (`src/win/src/install.rs`, `src/win/src/main.rs`, `tools/Deploy-UsbCommon.ps1`):**
  - Added `inspect_stickless_upgrade_status()` / `evaluate_stickless_upgrade_roots()` comparing active internal `AdaUnlockDxe*.efi` slots (`AdaUnlockDxe1..9.efi` / legacy `AdaUnlockDx1..9.efi`) and on-disk asset trees against the local package, exposing `stickless_status` in `gpu-unlock.exe preflight` and advising `[R] -> reboot -> [I]` ahead of reboot in `Setup.bat [1]/[2]` whenever clean replacement is required.
- **Proactive Laptop Root-Port `D3cold`, `S0ix` & `GA106M` Warnings (`src/win/src/tweak.rs`, `src/win/src/verify.rs`, `src/win/src/main.rs`, `tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`):**
  - Added `inspect_idle_guard_platform()` and shared `build_mobile_and_rebar_warnings()` surfacing `mobile_platform` and `root_port_d3cold_protected` in `preflight`, `verify`, and `get_idle_guard_status()`, highlighting unprotected Hybrid laptops (amber button / MUX vs. Idle Guard hint in EN/ZH/DE) and `GA106M` (`0x2520`/`0x2560`) `32 GiB` ReBAR warnings.
- **Extended Read-Only Discovery & Topology Diagnostics (`src/gpu_discovery.c`, `src/gpu_topology_efi.c`, `src/profile.c`, `src/profile.h`, `src/win/src/topology.rs`):**
  - Extended `GuLogZeroedRootPortHint()` to report `no_mse_br`, `zero_memwin_br`, and `non_d0_br` for OCuLink/eGPU troubleshooting; added pure PCI config `BRIDGE_CFG[...]` / `GPU_CFG[...]` dump lines in `GPU-TOPOLOGY-DIAGNOSTIC.EFI` (parsed by `topology.rs`) and read-only Ada (`0x09`) fuse topology logging (`GuLogAdaTopologySummary()`) in `GuPrepare()` / `GuDiagnosticScan()`.

### v2.2.2 operations & fixes

- **Verified Mobile PCI Device IDs & Profiles (`src/gpu_device_ids.h`, `tools/gu_system_info.py`, `tests/test_turing_local.c`, `tests/test_clock_cap.py`):**
  - Added hardware-confirmed mobile IDs `0x25e0U` (**RTX 3050 Ti Laptop**, `GA107M`) and `0x28a1U` (**RTX 4050 Max-Q / Mobile**, `AD107M`) verified against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids`, along with `"4050 laptop"`, `"4050 mobile"`, `"4050 max-q"`, `"3050 ti mobile"`, and `"3050 ti max-q"` thresholds in `CARD_PROFILES` ahead of desktop substrings.
- **Mobile PCIe Root-Port `D3cold` Guard in `Idle Relock Guard` (`src/win/src/win32.rs`, `src/win/src/tweak.rs`, `src/win/src/model.rs`, `tools/Setup-FastResume.bat`):**
  - Resolves each active NVIDIA GPU's parent PCIe Root Port (`PCI\VEN_*`) via `cfgmgr32.dll` (`CM_Locate_DevNodeW`, `CM_Get_Parent`, `CM_Get_Device_IDW`) filtered to `{4d36e97d-e325-11ce-bfc1-08002be10318}` / `Service=pci`, gated strictly on mobile platforms (`system_is_portable()` - lid or long-term battery, so a desktop USB UPS does not count - or `is_mobile_gpu_device_id()`) so desktop systems and non-GPU devices are never modified.
  - On mobile `idle-guard enable`, applies `D3ColdSupported=0` & `D3ColdEnabled=0` (`Enum\...\Device Parameters`) and `PnPCapabilities=24` (`Control\Class\{4d36e97d-...}\<Driver>`) alongside `RMDisableRtd3=1` / ASPM `0` with `UserConfig.idle_guard_backup` persistence (saved before any write), `--dry-run` preview, atomic rollback on partial failure, and restoration of the backed-up OEM values on `disable` (root-port values without a backup entry are never touched; see 13.59), backed by mocked Rust unit tests.
- **Laptop, ReBAR, `BOOTAPP` Troubleshooting & Ada Topology Reference (`DOCUMENTATION.md`, `README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`):**
  - Added MUX `Discrete Graphics` priority step, Thunderbolt/USB4 boot-logo freeze workaround, Lenovo Legion EC/FLR soft-lockup signature, `GA106M` (`0x2520`/`0x2560`) `16 GiB` vs. `32 GiB` ReBAR ceiling, `bcdedit /application BOOTAPP` (`0xc000007b` / `Subsystem = 10`) clarification, and read-only Ada (`AD102`/`AD103`) fuse/GPC/TPC/L2-slice MMIO offsets (`Section 13.58`).

### v2.2.1 operations & fixes

- **Windows CLI Safety & Rollback Fixes (`src/win/src/win32.rs`, `src/win/src/install.rs`):**
  - `uninstall()` filters `enumerate_log_roots()` with `should_include_uninstall_volume()` (`DRIVE_FIXED_TYPE`, confirmed `bus_type != Some(BusTypeUsb)`, no `Setup.bat`), preventing deletion on `GPU_UNLOCK`-labeled or hidden USB sticks.
  - `TxJournal::rollback()` returns structured `RollbackOutcome` (`target_root` accessibility check, error aggregation across `staged_temps`/`created_files`/`backed_up_files`/`created_dirs`, `Drop` backup preservation on failed rollback) and `deploy_manifest_transactional()` reports `DeployFailure`.
  - `install_usb()` runs `validate_usb_install_preflight()` (with `partition_bytes` RAW fallback and `\\?\`-normalized `path_is_on_drive_root()`) before `Format-Volume`.
- **UEFI Stickless DXE Slot Naming & Asset Cleanup (`src/driver_nvram.c`, `src/uefi_lang.h`, `src/win/src/install.rs`, `tests/test_driver_nvram.c`):**
  - Fixed `DriverUpdatePath()` off-by-one (`AdaUnlockDx1..9.efi` -> `AdaUnlockDxe1..9.efi`) with backward-compatible recognition/removal of legacy `AdaUnlockDx1..9.efi` in both `src/driver_nvram.c` and Windows `gpu-unlock.exe` (`is_own_efi_load_option()`, `collect_internal_uninstall_paths()`).
  - Updated `[R]` (`GuRemoveDriverOption()`) to clean `\AD102-ASSETS`, `\GA102-ASSETS`, and `\TU102-ASSETS` trees via `DeleteAssetDirTree()` (`GU_MIN_EFI_FILE_INFO_BYTES` `offsetof`-safe directory reads across real `FatDxe` `.`/`..` entries, `EFI_FILE_READ_ONLY` clearing, spec-compliant `DeleteOpenedFile()`), including orphan cleanups when NVRAM is empty; enabled orphan asset replacement in `[I]` when `!reinstall`, and updated `GU_STR_INST_DRIVER_CONFLICT` (EN/ZH/DE) to direct active-conflict upgrades to `[R]` -> reboot -> `[I]`.

### v2.2.0 operations & fixes

- **Native Windows Companion CLI Consolidation (`src/win/` → `bin/gpu-unlock.exe`, Phases 1–3):**
  - Replaced fragile PowerShell/WPF/`nvidia-smi` duplication (`Universal-Control-Center*`, `Launch-Utility.ps1`, `benchmark_4090.py`) with a single statically linked Rust Win32 + dynamic `nvml.dll` CLI (`preflight`, `telemetry`, `power`, `verify`, `logs`, `topology`, transactional `install`/`uninstall` with `--dry-run`/rollback, and `tweak`), compile-time synced from `src/version.h`, `src/gpu_device_ids.h`, `src/profile.c`, and `tools/Deploy-UsbCommon.ps1`.
  - Connected `Setup.bat`, `Check-GPU-Unlock.bat` (with native `verify --no-bench` fallback when Python is missing), `tools/Update-USB.bat`, `tools/Toggle-Turing-GSP.bat`, `tools/Toggle-Sleep-Button.bat`, `tools/Setup-FastResume.bat`, `tools/gu_system_info.py`, `tools/gpu_dashboard.py`, and `tools/quick_check.py --bench-only --json` cleanly to `bin/gpu-unlock.exe`.
- **Laptop / Mobile VRAM `CARD_PROFILES` Matching & Source Audit (`tools/gu_system_info.py`, `tests/test_clock_cap.py`, `src/vendor/unlock_610.c`, `src/gpu_device_ids.h`):**
  - Added `"3050 4gb laptop"`, `"3050 6gb laptop"`, `"3050 mobile"`, `"3080 16gb laptop"`, `"3080 8gb laptop"`, `"3080 mobile"`, `"3080 max-q"`, and `"4060 mobile"` entries ahead of desktop substrings in `CARD_PROFILES` (preventing strings such as `NVIDIA GeForce RTX 3050 4GB Laptop GPU` from falling through to desktop `"3050"`), covered by expanded assertions in `tests/test_clock_cap.py`.
  - Audited `wait_turing_dmactl_scrub()` (`DMACTL` `base + 0x10c`, mask `0x6u`, `1000` µs budget) against `physicsdolphin/nv-uefi-unlocker` (`6c1d36b`, `8eced5c`) and verified `0x25e2` / `0x24dc` / `0x2808` against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci-ids.ucw.cz`.
  - Added read-only `BootCurrent` (`EFI_GLOBAL_VARIABLE_GUID`, `Boot%04X` `EFI_LOAD_OPTION` description & path) and `DriverOrder` NVRAM diagnostics to `gpu-unlock.exe preflight` and `verify` (`src/win/src/win32.rs`, `install.rs`, `verify.rs`, `main.rs`, inspired by `Zihao-Wu06/gpu-unlock-for-windows` commit `35c302f`), surfacing a clear hint when `AdaUnlock` is in `DriverOrder` without a current-boot `RUN*.TXT` proof or `AdaUnlockBootPhase`.
  - Verified and added Turing Mobile device ID `0x1e91U` (`RTX 2070 SUPER Mobile / Max-Q`, `TU104M`) against `NVIDIA/open-gpu-kernel-modules` (`src/nvidia/generated/g_nv_name_released.h`), `devicehunt`/`pci.ids`, and `Zagitta/gpu-unlock#315` (`src/gpu_device_ids.h`), plus `"2070 super mobile"`, `"2070 super laptop"`, `"2070 super with max-q"`, and `"2070 super max-q"` `CARD_PROFILES` ahead of `"2070 super"` (`tools/gu_system_info.py`, `tests/test_turing_local.c`, `tests/test_clock_cap.py`).

### v2.1.5 operations & fixes

- **Genuine Turing (`TU102`/`TU104`/`TU106`/`CMP 40HX`/`CMP 50HX`) Unlock Path & 6-Asset Loader (`assets/TU102-ASSETS/`, `src/profile.c`, `src/vendor/vbios_610.c`, `prep_610.c`, `unlock_610.c`, `port.c`, `unlock_release.c`, `s3_resume.c`, `multi_gpu.c`, refs #31):**
  - Replaced `v67-tu102-610.43.03.bin` (`64,000` B) with the genuine mutex-free TU102 V67 payload targeting `0x00409650`..`0x0040966c`, replaced `booter_load_tu102.bin` (`59,224` B) with the genuine `16`-byte-signature `610.43.03` bundle (`NUM_SIGS=1`, `ucode_id=13`, `fuse_ver=0`), and added `sec2_bl_tu102.bin` (`768` B) as nullable asset slot `[5]` while keeping Ada and Ampere at 5 assets.
  - Fixed `vDesc Version 2` FWSEC descriptor offsets (`desc_version=2`, NS/SEC IMEM split without V3 `pkc_off` overwrite), runs FWSEC-FRTS via PIO DMEM/IMEM on GSP using `sec2_bl_tu102.bin` (`BOOTVEC=0xfd00`), runs SEC2 Booter via PIO IMEM/DMEM (`BOOTVEC=0`), verifies `TU_FEAT_PLM` (`0x00409650 == 0xffffffff`), latches single-use `TU_FEAT_SS0`/`TU_FEAT_SS1` (`0x00409664`/`0x0040966c`), verifies `TU_FEAT_READOUT` (`0x00409668 == 0`), and **skips post-unlock PCIe FLR** (`WPR2_HI == 0` verified; `GuExpectedFlrStateOk` allows `flrs <= 1` on Turing while keeping `flrs == 1` strict on Ada/Ampere).
  - Updated `GuEnableMaster()` (`src/port.c`) under `-DGU_ENTRY_LATCHED` to read `GuFeatSs0Offset()`/`GuFeatSs1Offset()`, updated `GuIsUnlocked()` and `GuVerifyHardwareRegisters()` for `0x004096xx` without altering Ada/Ampere 3-read MMIO behavior, and cleanly rejects `[P]` ACPI FACS S3 registration on Turing (`EFI_UNSUPPORTED`, skips the `82 MB` reserved arena allocation).
- **`Toggle-Turing-GSP.bat` & Strict Benchmark Classification (`tools/Toggle-Turing-GSP.bat`, `tools/gu_system_info.py`, `tools/quick_check.py`, `tests/test_clock_cap.py`, `tests/test_turing_unlock_path.c`, refs #31):**
  - Fixed the fatal unescaped `)` inside `tools/Toggle-Turing-GSP.bat` and replaced hardcoded `\0001` registry handling with dynamic `*NVIDIA*` display-adapter enumeration (excluding `*Virtual*`) for `EnableGpuFirmware=1`.
  - Removed the `boot_verified -> UNLOCKED` bypass in `tools/gu_system_info.py` so Turing scores inside the stock/FP32-accum zone remain `TURING_UNVERIFIED` until `full_threshold` FP16 throughput (`> 72 TFLOPS` on RTX 2080 Ti, `> 78 TFLOPS` on TITAN RTX) is measured (`fp16_warmup = 24` on Turing in `tools/quick_check.py`).
  - Added end-to-end MSVC host test `tests/test_turing_unlock_path.c` covering Issue `#31`'s exact `60`-byte `vDesc v2` descriptor, real `TU102-ASSETS` hashes, `0x004096xx` unlock flow, `0` FLRs, `0` reads/writes to `0x8238xx`, and Ada isolation.

### v2.1.4 operations & fixes

- **USB Drive-Root Directory Fix (`tools/Deploy-UsbCommon.ps1`, `tests/Run-WindowsHostTests.ps1`, refs #30):** `Deploy-UniversalToUsb()` previously called `New-Item -ItemType Directory -Path (Split-Path -Parent $destination)` unconditionally for root-level files (`Setup.bat`, `Launch-Dashboard.bat`, `Check-GPU-Unlock.bat`, `AdaUnlock_SecureBoot.cer`), causing PowerShell 5.1 to throw `ArgumentException` (*"The path is not of a legal form."*) on drive roots such as `I:\`. `Deploy-UniversalToUsb()` now skips directory creation when `$destDir` already exists, covered by mocked drive-root and temp-target tests in `tests/Run-WindowsHostTests.ps1`.
- **Direct In-Place DXE Upgrades (`src/driver_nvram.c`, `src/app.c`, `src/uefi_lang.h`, `tests/test_driver_nvram.c`):** Stickless `[I]` upgrades now support up to 9 side-by-side driver update slots (`AdaUnlockDxe1..9.efi`), readback-verifying each image and `Driver####` / `DriverOrder` switch before dropping old slots during `[R]`, with localized error strings (`GU_STR_INST_DRIVER_CONFLICT`, `GU_STR_INST_VOLUME_FULL`).
- **Turing (`sm_75`) Unverified Stock Guard & Clock Label Clarity (`tools/gu_system_info.py`, `tools/quick_check.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, refs #31):** Raised Turing `full_threshold` above the factory `512 ops/SM/cycle` ceiling (`72 TFLOPS` on RTX 2080 Ti, `78 TFLOPS` on TITAN RTX, added `cmp 40hx` profile), classified scores inside the stock/FP32-accum overlap zone as `TURING_UNVERIFIED` unless a current-boot `RUN*.TXT` unlock log confirms pre-boot execution, increased Turing cold-clock warmup (`warmup=16`) to reduce initial-run variance, and renamed `-rgc` clock cap status from `Unlocked (-rgc)` to `Free (-rgc)`.
- **Turing (`TU10x`) `DMACTL` Scrub Wait & PCI Device IDs (`src/vendor/unlock_610.c`, `src/gpu_device_ids.h`, `tests/test_turing_dmactl_scrub.c`, `tests/test_turing_local.c`):** Added `wait_turing_dmactl_scrub()` polling `(reg & 0x6u) == 0` on `base + 0x10c` (`DMACTL` IMEM/DMEM scrub bits `1:2`; bit `0` `DMA_RESET` untouched, `1000 us` error-tolerated budget) in both `falcon_reset()` and `hold_sec2_reset()` while leaving Ada/Ampere unchanged; added `NVIDIA/open-gpu-kernel-modules` verified PCI IDs `0x2808U` (RTX 4060 `AD106`), `0x24dcU` (RTX 3080 Laptop `GA104`), and `0x25e2U` (RTX 3050 Laptop `GA107`).

### v2.1.3 operations

- NVRAM actions require confirmation in the UEFI menu. Type `INSTALL` after `[I]` or `REMOVE` after `[R]`, then press Enter. Escape or a 30-second confirmation timeout returns to the menu. The menu countdown defaults to Stock Windows.
- USB setup accepts a verified external USB partition. It checks the source package before formatting and verifies copied files before reporting success.
- The internal partition assistant verifies the disk identity, the original partition, and the newly created partition. A partial failure ends the operation and leaves the resulting layout available in Windows Disk Management.
- The DXE installer preserves an existing installation when files differ. When replacing an older DXE binary, use `[R]` before `[I]`. *(Historical `v2.1.3` behavior: `[I]` previously skipped mixed architectures and disabled multi-GPU S3; since `v2.3.0`, mixed rigs and multi-GPU Ada/Ampere S3 chaining are supported cleanly — see Sections 13.59 and 10.2.)*
- The Windows dashboard uses GPU UUIDs for tuning and wake targets. Re-enable wake tuning once to replace a task created by an older version. The current task calls the system NVIDIA executable with fixed arguments.
- The release-signing build step updates the published `bin` output only when the matching private key is available. The [release checklist](docs/SYNCHRONIZATION_MATRIX.md) and [DXE dispatch diagnostics](docs/OPERATIONS_AND_PERSISTENCE.md#dxe-dispatch-diagnostics-issue-27) describe the remaining verification.

## 1. Introduction & How It Works

### 1.1 What Is Universal GPU Unlock?
NVIDIA restricts consumer and mining graphics cards in firmware via an artificial rate-limiter (`FUSE_SS_FMLA32`) on **`FP16/BF16 -> FP32` Tensor Core accumulation (`FMLA32`)** *(while pure **`FP16 -> FP16`** reduced-precision accumulation, `FMLA16`, remains unthrottled at factory stock)*. *Universal GPU Unlock* lifts this clamp at the UEFI pre-boot level in volatile RAM before the Windows kernel and display driver load, restoring full FP16/BF16 -> FP32 Tensor Core throughput for AI, deep learning, and LLM workloads (PyTorch, Stable Diffusion, ComfyUI, vLLM).

### 1.2 Limits & Gaming Behavior
- **No Gaming Boost:** The unlock does not alter shader, rasterizer, or DLSS performance in PC games. In pure gaming workloads, the performance delta is 0%.
- **100% RAM-Only / Reversible:** No permanent VBIOS flashing takes place. After a full power-off (cold boot), the GPU reverts cleanly to factory stock.
- **Secure Boot & Anti-Cheat Compatible:** With Authenticode signing, Secure Boot stays enabled; Riot Vanguard (*Valorant* / *League of Legends*) works cleanly via option **`[I]`** (`AdaUnlockDxe.efi`) when booting normally through the Windows Boot Manager (`bootmgfw.efi`) (see [Section 4](#4-secure-boot-configuration)).

---

## 2. Bootloader Modes & Options

When booting from the USB flash drive, a 30-second countdown menu appears:

| Key | Mode | Description |
| :---: | :--- | :--- |
| **`[U]`** | **Standard Unlock** | Proven, robust volatile unlock in RAM. Reverts cleanly to factory stock on cold power-off. |
| **`[P]`** | **S3 Persistence Unlock** | Verified S3 persistence architecture (Tier 1 Boot Script + Tier 2 Universal ACPI FACS Shadow Trampoline & Arena) keeping the unlock alive across classic ACPI S3 sleep/wake cycles for **all supported RTX 30 (Ampere) and RTX 40 (Ada) GPUs** in both **single-GPU and multi-GPU** configurations (disabled on RTX 20 / Turing; hidden when only Turing GPUs are present). |
| **`[I]`** | **Install to NVRAM** | Copies `AdaUnlockDxe.efi` + architecture assets onto the best internal FAT32 volume (`v1.9.5`/`v1.9.6` checks free bytes via `EFI_FILE_SYSTEM_INFO` across primary ESP, `GPU_UNLOCK`/`UNLOCK_ESP`, and small FAT32 volumes `<= 2 GiB`, creates directories recursively, streams in `1 MiB` chunks with rollback on `VOLUME_FULL`) and registers the driver in UEFI NVRAM `DriverOrder` (including `ReadyToBoot`, `StartImage`, and live ACPI refresh Plan-C activation). |
| **`[R]`** | **Remove DXE Driver** | Cleanly removes the DXE driver from UEFI NVRAM and all internal FAT32 partitions. |
| **`[S]`** | **Stock Windows** | Performs hardware diagnostic scans and logs to the USB drive, skips the unlock, and boots stock Windows. |
| **`[Space]`** | **Pause Countdown** | Pauses the 30-second menu timer so you can read and select options without time pressure. |
| **`[L]`** | **Switch Language (Pauses)** | Cycles `EN` ➔ `简体中文` ➔ `DE`, redraws the menu immediately, and automatically pauses the 30-second countdown. |

### 2.1 EFI System Partition (ESP) Space Requirements for Option `[I]`
By default, Windows Setup creates an EFI System Partition (ESP) of only 100 MB, of which Windows itself already consumes 30–50 MB.
* **Firmware Asset Sizes:**
  * **Ada Lovelace (RTX 40) & Ampere (RTX 30):** Require NVIDIA's signed GSP firmware `gsp_ga10x.bin` (**80.37 MB**). A standard 100 MB ESP usually lacks enough free space. Starting with `v1.9.5`/`v1.9.6`, `[I]` inspects free space upfront via `EFI_FILE_SYSTEM_INFO`, automatically falls back to a dedicated internal FAT32 partition (`GPU_UNLOCK` / `UNLOCK_ESP` or `<= 2 GiB`), creates subdirectories recursively (`OpenOrCreateDirRecursive()`), streams in `1 MiB` blocks, preserves existing files on errors, and can fall back to USB on a fresh install.
  * **Turing (RTX 20 / CMP):** Requires only `TU102-ASSETS` (**28.1 MB**). Because the unified release bootloader detects the installed GPU architecture automatically, option `[I]` on Turing cards copies only the compact Turing assets—fitting directly onto standard 100 MB ESPs without manual partitioning.
* **Solutions & Best Practices:**
  1. **Option `[P]` (S3 Sleep Persistence - Recommended):** Users who put their PC to sleep (ACPI S3 Suspend-to-RAM) rather than shutting down do not need `[I]` at all. Unlock once from USB—the ACPI NVS dispatcher restores the unlock on wake in under 3 seconds with zero ESP footprint.
  2. **Dedicated FAT32 Partition (**Unlock my card** in `Universal-GPU-Unlock.exe`):** shrinks an internal drive by 512 MB and formats the new partition directly via `Format-Volume -Partition` as FAT32 labeled `GPU_UNLOCK` (no Windows format popups). It has no drive letter (`NoDefaultDriveLetter`), so it stays hidden in Windows Explorer while UEFI mounts it at boot and option `[I]` (`v1.9.6+`) automatically deploys the DXE driver and assets there (the USB stick can then be unplugged).
  3. **Expand ESP:** Enlarge the existing 100 MB ESP to ~500 MB using a partition manager.
* **Automatic Detection in Setup:** `Universal-GPU-Unlock.exe` checks BitLocker, Secure Boot, S0ix and CSM (the same code as `bin\gpu-unlock.exe preflight`) and uses its own `GPU_UNLOCK` partition, so the size of the Windows ESP does not matter. Only a PC with nothing but RTX 20 cards uses the Windows ESP, if it has 32 MB of free space.

### 2.2 Architecture Note: Stickless `[I]` with S3 Included vs. Optional No-S3 Opt-Out

By design, the boot menu stays fixed at five keys (`[U / P / I / R / S]`) with option **`[I]` (`AdaUnlockDxe.efi`)** passing `GU_UNLOCK_REGISTER_S3` (`src/dxe_main.c`):

- **Why S3 stays enabled in `[I]` by default:**
  - Reboot persistence and ACPI S3 sleep persistence work together without requiring separate menu branches or user choices.
  - On boards where `GuRegisterS3()` returns an error, `GuUnlockAllGpus()` (`src/multi_gpu.c`) logs `[!] S3 Persistence registration returned ...` without aborting the GPU unlock itself.
  - Pre-mutation early-BDS issues (such as `#24`) fail in `GuUnlockPreflight()` (`src/unlock_release.c`) *before* any GPU or S3 step executes, so disabling S3 would not prevent them.
- **What `GU_UNLOCK_REGISTER_S3` adds compared to a hypothetical S3-free DXE build:**
  - Allocates persistent `EfiACPIMemoryNVS`, an `EfiReservedMemoryType` DMA arena, and a `< 0xA0000` low-memory trampoline (`src/s3_resume.c`).
  - When Tier 1 (`EFI_S3_SAVE_STATE_PROTOCOL`) is locked down by SMM LockBox, Tier 2 (`ShadowFACS` / Plan C) clones `RSDP`/`XSDT`/`FADT`/`FACS`, hooks `BootServices->StartImage` & `ExitBootServices`, and recalculates `BootServices->Hdr.CRC32` (`src/dxe_main.c`, `src/s3_facs.c`).
- **Planned Escape Hatch (Future Opt-Out Without Menu Bloat):** Should an ACPI/BIOS edge case, dual-boot loader (`GRUB`/`rEFInd`), S0ix/S4 conflict, or third-party anti-cheat specifically collide with Plan-C ACPI tables or hooks on a system that never uses S3 sleep, the clean solution is a silent flag file (e.g. `\GPU-UNLOCK\NO_S3.FLG`) or install option passed in NVRAM `LoadOptions` checked in `src/dxe_main.c` (`0U` instead of `GU_UNLOCK_REGISTER_S3`), keeping the `[U / P / I / R / S]` menu clean.

---

## 3. Headless Compute & Secondary GPUs (e.g., NVIDIA CMP 40HX)

### 3.1 The Uninitialized PCI Command Register Problem
Compute accelerators without physical display outputs (such as the TU106-based NVIDIA CMP 40HX) or secondary GPUs in systems running primary display on integrated Intel/AMD graphics (iGPU) are frequently left uninitialized by motherboard UEFI POST. The firmware leaves the PCI Command register at `0x0000` (Memory Space decode disabled, `rom=0x0`).

### 3.2 The Solution (from v1.8.27)
1. **Relaxed Pre-Check (`GuCheckConfig` in `src/checks.c`):** Uninitialized compute accelerators are no longer rejected solely because the Memory Decode bit in the PCI Command register is still cleared at entry.
2. **Dynamic PCI Memory Space Activation (`src/gpu_discovery.c`):** Before reading MMIO registers (`BAR0 + 0x300000` VBIOS PROM), the bootloader dynamically enables Memory Space decoding (`EFI_PCI_IO_ATTRIBUTE_MEMORY`) via `EFI_PCI_IO_PROTOCOL` and updates the PCI Command register directly when required.

---

## 4. Secure Boot Configuration

The UEFI binaries (`BOOTX64.EFI` and `AdaUnlockDxe.efi`) are signed with a dedicated Authenticode certificate.

- **Option A (Without Anti-Cheat, easiest):** Temporarily set **Secure Boot** to **Disabled** in BIOS.
- **Option B (Keep Secure Boot Enabled):**
  1. In BIOS Setup navigate to **Security ➔ Secure Boot ➔ Key Management** (or *Custom Key Management*).
  2. Under **Authorized Signatures (`db`)**, select **Append Key** / **Enroll Signature** (*never* delete or replace existing Microsoft/OEM factory keys!). If the BIOS asks about the factory keys first, choose **No**: **Yes** only loads the factory keys.
  3. Browse to the USB drive and select **`AdaUnlock_SecureBoot.cer`**.
  4. Save with **F10** and reboot.

### 4.1 Riot Vanguard (*Valorant* / *League of Legends*)
1. **Keep Secure Boot Enabled** (`Standard` mode with factory keys intact; if your BIOS blocks the USB drive or `AdaUnlockDxe.efi`, **append `AdaUnlock_SecureBoot.cer`** to `db` — never clear factory keys).
2. **Install `[I]` Once:** Boot from USB once (`F8` / `F11` / `F12`), press **`[I]`** (`AdaUnlockDxe.efi` is registered in UEFI NVRAM), and let it reboot.
3. **Boot Windows Normally (do not boot from USB):** Afterward always start Windows normally via **Windows Boot Manager (`bootmgfw.efi`)** *(if your 100 MB ESP is too small for Ada/Ampere assets, leave the USB drive plugged in as storage or use **Unlock my card** in `Universal-GPU-Unlock.exe`, which creates a hidden 512 MB FAT32 `GPU_UNLOCK` partition — always booting through the internal Windows Boot Manager)*.
4. **Stickless S3 Sleep with `[I]` (`v1.9.4`–`v2.0.0`, live-verified):** `AdaUnlockDxe.efi` (`v1.9.4+`) calls `GuAcpiRefreshShadowChain()` inside the `BootServices->StartImage` guard (`EfiLoaderCode`) immediately before `bootmgfw.efi` / `winload.efi`, cleanly re-cloning `ShadowFADT`, `ShadowXSDT`, and `ShadowRSDP` from the final post-BDS tables (`RealXSDT`/`RealFADT`). In `RUN0105.TXT` (`v1.9.4`, USB storage) and stickless from `v1.9.6` / `v2.0.0` (`RUN0110.TXT` on hidden 512 MB `GPU_UNLOCK`, `Confirm-SecureBootUEFI: True`, `FirmwareCtrl=0xDC637400`), Riot Vanguard (`vgk`/`vgtray`/`Riot Client`) + RTX 4090 unlock ran across both stickless cold/warm reboots (**226.64** TFLOPS) and ACPI S3 sleep/wake (**234.19** TFLOPS `FP16` / **768.22 GB/s** VRAM) with zero USB drive attached.

---

## 5. Troubleshooting & Best Practices

- **Disable CSM:** CSM (Compatibility Support Module) must be set to **Disabled** (Pure UEFI Mode) to avoid legacy VGA conflicts (Error Code 43).
- **Above 4G Decoding & Resizable BAR:** Enable in BIOS to eliminate the 256 MB PCIe BAR1 bottleneck (+10% to +15% throughput gain).
- **Turing / CMP Cards:** **Unlock my card** in `Universal-GPU-Unlock.exe` switches the RTX 20 setting on by itself; with a USB stick, use the switch in the program or `gpu-unlock.exe tweak gsp enable` to bind the NVIDIA driver to GSP firmware mode.
- **RTX 50 Series (Blackwell, e.g., `GB202` / `GB206` `0x2d04`) Unsupported:** Although Blackwell implements the same `FUSE_SS_FMLA32` rate-limiter pattern (`FEAT_OVR_PLM = 0xfffffb8f`, L3 write-restricted), no SEC2 Falcon access path exists (`0xbadf5720` MMIO fault / unmapped path). No unlock mechanism currently exists, so Blackwell IDs remain excluded.
- **GTX 16xx (`TU116` / `TU117`) Unsupported:** Excluded intentionally from `GU_TURING_DEVICE_IDS` (`src/gpu_device_ids.h`). These GPUs have no Tensor Cores and fail Windows `nvlddmkm` `RmInitAdapter` with **Error Code 43** even when pre-boot writes succeed.
- **USB4 / Thunderbolt eGPUs (`ASM2464PD`):** Unsupported/experimental compared to direct internal PCIe slots. Even though `BOOTX64.EFI` avoids early blanket `ConnectController` calls prior to user choice and targets only `pci_handle` / `ConsoleOutHandle` in `GuReconnectDisplayAfterUnlock()` (`src/unlock_release.c`), pre-`ExitBootServices()` binding can still hang inside platform ACPI power-dependency chains (`_PR0` / `D3Cold`), and OS USB4 Connection Managers (`Usb4DeviceRouter` / Linux `thunderbolt`) perform a domain reset during tunnel setup.
- **Laptop power while Windows is running.** Plug in and enable **Keep the card awake** in the Windows app or **Idle Guard** in the Dashboard. The tool saves the previous values and applies `RMDisableRtd3=1` and `EnableRuntimePowerManagement=0` on each NVIDIA display adapter. On laptops it also checks the parent PCIe root ports. AC ASPM applies to the selected plan. The registry settings can increase battery use even when unplugged. Turn the switch off for longer battery life. See [the 3.1.0 guide](docs/WINDOWS_3.2.md) for recovery after a plan change.
- **Laptop Boot-Logo Freezes (Thunderbolt/USB4 & Lenovo Legion EC/FLR Soft-Lockup):**
  - If a laptop hangs on the OEM boot logo immediately after the pre-boot unlock, test disabling **Thunderbolt / USB4** in BIOS as a workaround.
  - On **Lenovo Legion** notebooks (e.g. Y9000P / Pro 7), a firmware boot-logo freeze after FLR/scrub where cooling fans spin at maximum while `CapsLock` LED, `Ctrl+Alt+Del`, or the power button still respond indicates a known **EC/FLR soft lockup** (keyboard/EC alive while dGPU display handover stalls).
- **`GA106M` (`0x2520` / `0x2560`) Custom-PCB ReBAR Ceiling:** When running mobile `GA106M` (`0x2520` / `0x2560`) dies adapted onto custom desktop PCBs, `2 GiB` and `16 GiB` Resizable BAR sizes can boot cleanly whereas `32 GiB` ReBAR hangs before the OS kernel loads. Lower the BIOS ReBAR aperture to `16 GiB` or `2 GiB` if `32 GiB` stalls pre-OS.
- **`bcdedit /application BOOTAPP` (`0xc000007b`):** `BOOTX64.EFI` is linked as PE32+ `Subsystem = 10` (`EFI_APPLICATION`), not `Subsystem = 16` (`WINDOWS_BOOT_APPLICATION`). Attempting to register `BOOTX64.EFI` with `bcdedit /application BOOTAPP` fails with Windows Boot Manager status `0xc000007b`; always chain via UEFI firmware Boot Order / `F8`/`F11`/`F12` or Stickless `[I]`.
- **Workload Scaling (`Q4` LLM Decode vs. Training / DiT / Prefill):** Single-batch quantized **`Q4` / `Q4_K_M` LLM decode** is physically VRAM-bandwidth-bound and sees minimal gain (~0–5%); maximum speedups occur in Tensor-Compute-bound **BF16/FP16 training**, **ComfyUI / FLUX / Video DiT**, and **long-context LLM prefill**.
- **Windows Fast Startup (`HiberbootEnabled = 1`) & Vanguard (`0xC00000D4`):** Standard Fast Startup works normally during routine boots; however, after an unexpected power loss/hard reset (`Kernel-Power 41`) or partition changes, the next Fast Startup resume can fail with `Kernel-Boot ID 29` (`0xC00000D4`), causing `vgk.sys` to fail once with Code `31` (`restartRequired=true` in Riot Client). Performing one normal Windows **Restart** (which bypasses `hiberfil.sys`) resolves this immediately; optionally, Fast Startup alone (`HiberbootEnabled = 0`) can be disabled permanently while keeping S3 sleep unaffected.
- **S4 Hibernate Black Screen with `\Driver\vpcivsp` Event 40 (`0xC0000184`):** If Windows S4 Hibernation stalls on a black screen with fans/LEDs still running after unlock and Event Viewer logs `\Driver\vpcivsp` / `Kernel-Power 40` (`STATUS_INVALID_DEVICE_STATE 0xC0000184` in `SharedProxyMux::DevicesCanSleep` when Hyper-V VPCI/GPU-PV assigned devices are active), the blocker is typically Hyper-V VM device assignment or VBS/HVCI rather than the GPU unlock itself (`nv-uefi-unlocker@c81e292`). Stop running Hyper-V/Docker VMs (`wsl --shutdown`) before hibernating, and test toggling VBS/HVCI if the stall persists.
- **VeraCrypt System Encryption (`DcsBoot.efi` at `\EFI\Microsoft\Boot\bootmgfw.efi`, `main` / post-`v2.0.0`, `refs #23`):** VeraCrypt replaces Microsoft's `~1.6 MB` `bootmgfw.efi` with the `~24 KiB` `DcsBoot.efi` UEFI chainloader (preserving Microsoft's binary as `bootmgfw_ms.vc`). `ReadWindowsBinary()` (`src/boot_io.c`) validates full PE32+ x64 EFI Application headers (`>= 4 KiB` up to `32 MiB`) instead of enforcing an artificial `64 KiB` floor, ensuring `DcsBoot.efi` stages and launches cleanly so pre-boot decryption runs before `bootmgfw_ms.vc` and `winload.efi`.
- **Stickless `[I]` `EFI_UNSUPPORTED` (`0x8000000000000003`) on Fast Boot / Early-BDS Boards (`main` / post-`v2.0.0`, `refs #24`):** Boards where `ConIn`/`StdErr` are `NULL` or split during early `Driver####` dispatch now pass `GuUnlockPreflight()` safely, and `ReadyToBoot` fallback retries cleanly with `ATTEMPT.FLG` / `GuBootOpen()` cleanup if any pre-mutation check defers.
- **Accessing Logs on Hidden `GPU_UNLOCK` or Protected ESPs (`main` / post-`v2.0.0`):** the Dashboard and the check read hidden `GPU_UNLOCK` / `UNLOCK_ESP` partitions directly in Windows via Win32 `FindFirstVolumeW` (no drive letter or Admin required). For manual inspection or attaching logs to bug reports, click **Save log** in `Universal-GPU-Unlock.exe` or **`Export Boot Log`** in the Dashboard. The newest `RUN*.TXT` files are copied into `Boot-Logs\` (with UAC and a temporary `mountvol` if they are on a protected Windows ESP), and the program also packs them into one ZIP file.
- **Brief Garbled Text Before the Boot Menu:** On some firmwares, a brief flash of garbled/stretched characters right before the scaled boot menu appears is caused by the initial UEFI firmware GOP/Console text mode resolution before the menu initializes its scaled layout. It does not indicate a corrupt USB drive or a failed GPU unlock.

---

## 6. S3 Persistence Architecture & Boot Script Dispatch (`[P]` Mode)

Applies universally across **all supported NVIDIA Ada Lovelace (RTX 40) and Ampere (RTX 30)** desktop/mobile GPUs in both **single-GPU** (including headless compute + iGPU configurations) and **multi-GPU** systems (`<= 8` chained trampolines). Turing (`RTX 20` / `CMP 40HX` / `50HX`) GPUs do not support ACPI S3 wake persistence and skip S3 registration intentionally.

### 6.1 The Hardware Challenge of S3 Sleep (Suspend-to-RAM)
When entering ACPI S3 sleep, the OS and motherboard power management remove power from the GPU (power gating). On resume (S3 wake), the GPU undergoes a hardware power-on reset:
- All internal GPU control and configuration registers revert to factory defaults.
- The hardware rate-limiter registers at `0x0082381c` (SS0) and `0x00823820` (SS1) become hardware-locked again.
- Plain MMIO writes (`EFI_BOOT_SCRIPT_MEM_WRITE_OPCODE`) are ignored after reset because the NVIDIA SEC2 Falcon microcontroller must first complete cryptographic authentication of the V67 microcode payload.
- Without re-running this handshake, the display driver resumes with throttled Tensor Core performance.
- **Modern Standby (`S0ix`) Practical Reality:** Even if occasional short **S0ix** standby cycles happen to preserve the unlock, retention is purely **per-cycle chance** (whether Windows drops the dGPU power rail during that transition) and does not run the ACPI S3 trampoline. For reliable sleep persistence, classic **ACPI S3** in BIOS (`FADT` Bit 21 `LOW_POWER_S0_IDLE_CAPABLE = 0`) remains mandatory. On S0ix-only systems, restart after sleep. **S4 Hibernate** stays optional, and the switch **Hide "Sleep" in the Start menu** in `Universal-GPU-Unlock.exe` prevents sleep by mistake. **Idle Guard** (switch **Keep the card awake**) only helps while the PC is awake and the card is idle.

### 6.2 ACPI NVS Boot Script Dispatch Architecture
To preserve the unlock across S3 standby cycles without rebooting, `[P]` mode implements a multi-stage architecture:

1. **Persistent Memory Staging (`EfiACPIMemoryNVS`):**
   - Standard UEFI Boot Services memory (`EfiBootServicesCode`, `EfiBootServicesData`) is reclaimed and overwritten by Windows after `ExitBootServices()`.
   - Therefore, I allocate 64 pages (256 KB) of persistent `EfiACPIMemoryNVS` (Non-Volatile Sleeping Memory), marked reserved in the ACPI memory map, kept powered during S3 self-refresh, and left untouched by Windows.
   - All required payloads (Booter ~60 KB, V67 microcode 64 KB, boot descriptor, metadata) and `GU_S3_RESUME_CONTEXT` are copied into this buffer.

2. **Boot Script Dispatch Registration (`EFI_BOOT_SCRIPT_DISPATCH_2_OPCODE`):**
   - Registers the Dispatch-2 opcode into the motherboard boot script via `EFI_S3_SAVE_STATE_PROTOCOL`.
   - **Self-Contained PIC Code Mirroring:** Because regular executable code in `EfiBootServicesCode` or `EfiLoaderCode` is freed after `ExitBootServices()`, the position-independent machine code of `GuS3ResumeDispatch` (331 bytes, 0 relocations) is copied directly into the protected NVS buffer (`nvs_base + 0x00800`).
   - The Dispatch-2 entry targets `nvs_phys + 0x00800`, ensuring the resume routine is never overwritten even under full Windows memory pressure.
   - **Parameter Resilience:** Supports both standard UEFI PI invocation (`PeiServices` in `RCX`, `Context` in `RDX`) and BIOS implementations that pass `Context` directly in `RCX`.
   - Fallback MMIO writes for SS0 and SS1 are also queued in case a BIOS skips Dispatch-2 execution.

3. **Self-Contained Resume Engine (`GuS3ExecuteResumeUnlock`):**
   - Executed by the motherboard BIOS on S3 wake before handing control back to Windows.
   - Resets the SEC2 Falcon controller, configures the FBIF interface, runs the Booter via DMA, polls Falcon halt, and latches rate-limiter selectors `0x88888888` and `0x00000008`.
   - Leaves SEC2 clean and records status in the NVS header (`resume_status = 1`, incremented `resume_count`).

### 6.3 Two-Tier S3 Persistence: Tier 1 (Boot Script) & Tier 2 (Universal ACPI FACS Shadow Trampoline)
On modern AMD AM4/AM5 platforms with AMI Aptio V firmware (such as MSI MEG X570 ACE with AGESA / Sinkclose mitigations), platform firmware signals `DxeSmmReadyToLock` at the end of internal DXE before external `Driver####` drivers or bootloaders load. Every subsequent `EFI_S3_SAVE_STATE_PROTOCOL->Write()` call fails with `EFI_OUT_OF_RESOURCES` (`0x8000000000000009`).

To solve this universally across motherboard vendors, I implemented a two-tier persistence engine:
1. **Tier 1 (UEFI S3 Save State Protocol):** Used on platforms without early SMM lockdown (e.g., Intel Z690/Z790 and many workstation boards).
2. **Tier 2 (Universal ACPI FACS Shadow Trampoline, `src/s3_facs.c`):**
   - **ACPI Table Discovery:** Locates RSDP in `ConfigurationTable`, walks XSDT (supporting unaligned 64-bit pointers) and RSDT to find FADT (`FACP`), and resolves the physical FACS address.
   - **Shadow FACS Allocation:** Allocates a shadow copy of FACS inside persistent `EfiACPIMemoryNVS` and redirects `FADT->FirmwareCtrl` and `FADT->XFirmwareCtrl` to it.
   - **FADT Checksum Recalculation:** Recomputes the 8-bit FADT checksum (0 mod 256) so Windows `ACPI.sys` accepts the modified table cleanly.
   - **Hardware FACS Hooking:** Redirects `RealFACS->FirmwareWakingVector` to the machine-code S3 resume trampoline.
   - **Sleep Flow:** Windows writes its true waking address (`HalpRMStub`) into the shadow FACS while the real FACS remains intact for the BIOS.
   - **Wake Flow:** The BIOS reads the real FACS from LockBox and jumps straight into the trampoline.
   - **Dual-Mode Trampoline:** Starts in 16-bit Real Mode, loads an embedded 5-entry GDT, transitions to 32-bit Flat Protected Mode, resets SEC2 Falcon, re-authenticates the unlock payload, latches `SS0 = 0x88888888` and `SS1 = 0x8`, returns cleanly to 16-bit Real Mode, and jumps (`jmp far`) directly into Windows `HalpRMStub`.
   - **Result:** 100% volatile, vendor-agnostic S3 persistence with zero VBIOS flash and zero SMM dependency.

### 6.4 Advanced S3 Architecture: Teardown, Reserved Memory Arena & Live Telemetry (from v1.8.59)
Initially brought up on Ada Lovelace (RTX 4090 / AD102) and generalized across all Ampere & Ada GPUs in `v1.9.0+` (`src/s3_resume.c`, `src/s3_facs.c`) using GSP firmware and WPR2 partitioning, the S3 trampoline implements a multi-stage hardware control flow:
1. **4-Stage Hardware Teardown & PCIe FLR (v1.8.59):**
   - Isolates and resets GPU engines cleanly before SEC2 execution:
     - Root Port `0:3:1` upstream bridge routing (`Offset 0x18`) is kept active (`0x002D2D00`: `Sec=0x2D`, `Sub=0x2D`) for Windows handoff.
     - PCIe Function-Level Reset (FLR, PCIe Device Control Bit 15) resets all Falcon and DMA engines synchronously.
     - Bounded polling on BAR0 Boot0 (`0x192000A1`) verifies full link readiness after FLR.
2. **Single-Descriptor Reserved Memory Arena & DMA Unmapping (v1.8.61):**
   - **Retention:** The ~84 MB GSP firmware image and 3-level radix page table are reserved at cold boot inside a single contiguous 82 MB arena in `EfiReservedMemoryType` below 4 GB (`is_arena = TRUE`), adding exactly 1 descriptor to the UEFI Memory Map.
   - **DMA Unmapping (`DMA_live = 0`):** Prior to `StartImage(bootmgfw.efi)`, all UEFI DMA mappings are unmapped via `PciIo->Unmap()`, while physical DRAM retention persists across S3.
3. **EfiRuntimeServicesData Live Telemetry (v1.8.62):**
   - A 4 KB telemetry page (`TelemetryPage`) is allocated in `EfiRuntimeServicesData` so Windows (`kldbgdrv.sys` / `kd.exe -kl`) maps and inspects wake telemetry immediately after S3 wake (`!dd <telemetry_phys> L20` or `dd poi(nt!HalpAcpiFacsMapping)+100 L20`).
   - A dynamic 512 KB downward scan in `GuAcpiInstallShadowFacs()` detects prior-wake telemetry across warm reboots.
4. **Pre-Booter Hardware Snapshot (v1.8.63):**
   - Immediately prior to SEC2 Booter kickoff, the trampoline saves 6 key MMIO registers into the telemetry page (inspectable via WinDbg `!dd <Addr> L50`):
     * `+0xF0`: Pre-Booter `WPR2_LO` (`BAR0 + 0x001fa824`)
     * `+0xF4`: Pre-Booter `WPR2_HI` (`BAR0 + 0x001fa828`)
     * `+0xF8`: `NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE` (`BAR0 + 0x00100ce0`)
     * `+0xFC`: GFW Boot Completion (`BAR0 + 0x00118234`, `GU_GFW_BOOT_OFFSET`)
     * `+0x100`: `GSP_HWCFG2` (`BAR0 + 0x001100f4`)
     * `+0x104`: `GSP_CPUCTL` (`BAR0 + 0x00110100`)
5. **GSP FWSEC-FRTS WPR2 Partitioning Sequence (v1.8.64):**
   - Before SEC2 starts, the 32-bit trampoline executes the complete 1:1 FWSEC-FRTS sequence on GSP (`0x00110000`):
     * GSP Reset & Scrub (`0x001103C0`, `0x001100F4` Bit 12 == 0)
     * GSP BCR switch to non-secure mode (`0x00111668 = 0`, Poll `& 0x11 == 1`)
     * GSP FBIF & chunked DMA (IMEM 242 chunks of 256 bytes `cmd=0x0614`; DMEM 14 chunks of 256 bytes `cmd=0x0600`) from `EfiReservedMemoryType` (`Gu.s3_fwsec_dma`)
     * GSP Falcon2 config (`sig_dmem = 0x0B24`, `engine_mask = 0x0400`, `ucode_id = 9`, `config = 1`, `code_va = 0`, Mailboxes = 0)
     * GSP Start CPU (`0x00110100 = 2`) and bounded poll on halt bit (`0x00110100 & 0x10 == 0x10`)
     * Post-FWSEC telemetry snapshot (`+0x108..+0x118`: `WPR2_LO`, `WPR2_HI`, `GSP_CPUCTL`, `GSP_MAILBOX0`, Scratch `0x00001438`)
   - Properly partitions WPR2 (`low = 0x5ff2000`, `high = 0x5ff2e00`) before SEC2 runs, eliminating Booter error `0x91`.
6. **Consolidation of All 6 GPU DMA Buffers in Reserved Arena & `DMA_live = 0` (v1.8.65):**
   - Consolidates Radix table, GSP firmware image, FWSEC image, Booter, V67 payload, Boot image, and untouched WPR metadata into one contiguous 82 MB `EfiReservedMemoryType` arena (20,662 of 21,000 pages used).
   - `free_coherent()` ensures `GuDmaFree()` unmaps every DMA handle before `StartImage` (`DMA_live = 0`).
   - **IOMMU / Non-Identity DXE Mapping Guard (`refs #25`):** When `Gu.pci->Map()` returns non-identity DXE IOVAs (e.g., `IoMmuDxe` on MSI X670E), `s3_repack_arena_physical()` converts all persisted `Gu.s3_*_dma` globals, `Gu.s3_meta_cpu`, and 3-level GSP radix table pages back to `<4 GB` CPU-physical DRAM addresses after FLR quiescence and before `free_coherent()` unmaps DMA handles.
   - `publish_v67()` preserves an untouched copy of WPR metadata (`Gu.s3_meta_cpu` / `Gu.s3_meta_dma`) before cold-boot `unlock_transaction_signature()` mutates `meta + 72`.
   - Captures SEC2 Mailbox 1 (`BAR0 + 0x00840044`) at `+0x11C`.
7. **GSP HALT Gate, `0x0A00` Code Envelope & Diagnostic Snapshots `+0x120..+0x148` (v1.8.66):**
   - Port-`0x80`-paced GSP halt gate (~100 warm-up `in al, 0x80` reads, then up to 1,000,000 iterations) waits reliably for `(BAR0 + 0x00110100) & 0x10 != 0`.
   - Expanded code envelope to `0x0A00` (2,560 bytes; low data `0x0A00..0x0AEF`, `RM_IDTR`/`PM_GDTR`/`GDT` `0x0B00..0x0B37`).
   - Extended telemetry (`+0x120..+0x148` — inspectable in WinDbg via `!dd <Addr> L58` up to `+0x15C`) logs post-booter SEC2 diagnostics (`SEC2_DEBUGINFO`, `SEC2_IRQSTAT`, `SEC2_TRACEPC`, `SEC2_PRIV_ERR`, `SEC2_HUB_ERR`, `SEC2_PRIV_INFO`, `SEC2_PRIV_ADDR`) plus `PMC_DEVICE_ENABLE`, `GSP_RISCV_CPUCTL`, `GSP_BCR`, and `GSP_DEBUGINFO`, matched against cold-boot reference snapshots (`0x200` / `0x600` / `0x1100F4` / `0x110100` / `0x111388` / `0x111668`) in `RUN*.TXT`.
8. **Port-`0x80` SEC2 Booter Poll & `[meta_dma]` Probe `+0x14C` (v1.8.67):**
   - Up to `6,000,000` port-`0x80`-paced iterations (~5–6 s budget) on `MAILBOX0 == 0x67b00001` or `(CPUCTL & 0x10) != 0 && MAILBOX0 != meta_dma`, plus post-marker `100,000`-iteration halt poll before writing `SS0`/`SS1`.
   - Probes `[meta_dma]` first DWORD (expected `0x371a60b3`, low DWORD of `GU_WPR_META_MAGIC`) into `+0x14C`.
   - Verified across consecutive S3 sleep/wake cycles on RTX 4090 (Windows 10, driver `621.14`, `290.51` TFLOPS FP16 / `291.99` TFLOPS BF16).
9. **Universal-S3 Phase 1 — Dynamic Bridges, Chipsets, VBIOS Geometry & Ada Universality (`v1.9.0`):**
   - `GuDiscoverUpstreamBridgeChain()` dynamically walks up to `4` upstream PCI-to-PCI bridges (`Root -> Leaf`), computing the 16 MB inclusive bridge memory window from `bar0_target` (`Base = (bar0 >> 16) & 0xFFF0`, `Limit = ((bar0 + 0x00FFFFFF) >> 16) & 0xFFF0`) and passing `ctx->pci_id`, `PMC_BOOT_0` (`ctx->chip_id`), and parsed FWSEC/SEC2 VBIOS geometries (`app_code_off`, `os_data_off`, `sig_dmem`, `engine_mask`, `ucode_id`) via `GU_S3_RESUME_CONTEXT` (`version = 2`, `216` bytes; `2,281 / 2,560` bytes code envelope).
   - Port-`0x80`-paced pre-FWSEC GFW boot/VRAM gate (`(0x118234 & 0xFF) == 0xFF && 0x100CE0 != 0`), strict `< 0x000A0000` low-RAM allocation, and `[P]` preflight warnings for Modern Standby (`FADT` Bit 21 `LOW_POWER_S0_IDLE_CAPABLE`) and non-zero `XFirmwareWakingVector` (`9,782` host checks passed).
10. **Universal-S3 `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` Primary Discovery (`v1.9.1`):**
    - Uses `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` (`SegmentNumber == target_seg`, `dev = 0..31`, multifunction `0x80` -> `func = 0..7`, filter `(HeaderType & 0x7F) == 0x01`, `sec > current_bus && sec <= target_gpu_bus <= sub`, up to 4 levels; logged as `S3 PCIe Bridge[i]: BDF=... (pri=.. sec=.. sub=..)`) to catch root ports without `EFI_PCI_IO_PROTOCOL` handles (e.g., AMI Aptio V `0:3:1`), falling back cleanly to corrected EDK2 `EFI_PCI_IO_PROTOCOL_GUID` and resolving `GuFindRootPortLinkReg()` via PCIe capability `0x10` (`LinkReg = CapOffset + 0x10` on `bridges[count - 1]`). Removes hardcoded `0:3:1` fallbacks and aborts cleanly with `EFI_NOT_FOUND` on `0` bridges for `target_gpu_bus > 0` (`9,798` checks).
11. **Plan-C S3 Hook Activation in `AdaUnlockDxe.efi` (`v1.9.2`):**
    - Defers `GuAcpiInstallEbsHook()` + `GuAcpiApplyShadowConfigTable()` from early BDS to `ReadyToBoot` via `AdaUnlockOnPlanCReadyToBoot()`.
12. **`gBS->StartImage` Guard (`EfiLoaderCode`) & Forensic Log Append (`v1.9.3`):**
    - `AdaUnlockHookedStartImage()` re-applies Plan C right before OS loaders (`EfiLoaderCode`, nested across `bootmgfw.efi -> winload.efi`) while leaving non-OS boot drivers on `RealRSDP`, logging pointer transitions via `GuBootAppendLog()`.
13. **Live ACPI Shadow Refresh `GuAcpiRefreshShadowChain()` Before OS Boot (`v1.9.4`):**
    - Re-clones `ShadowFADT`, `ShadowXSDT`, and `ShadowRSDP` live from post-BDS `RealXSDT`/`RealFADT` inside the `StartImage` guard (fixing early-kernel BSODs caused by late AMI BDS ACPI updates) and re-arms `RealFACS->FirmwareWakingVector`. Live-verified with Riot Vanguard + Secure Boot + ~9 h S3 sleep (`247.43` TFLOPS post-wake).
14. **Stickless `[I]` Multi-Volume Fallback & Hidden `GPU_UNLOCK` Partition (`v1.9.5`):**
    - Inspects free bytes via `EFI_FILE_SYSTEM_INFO` across primary ESP, `GPU_UNLOCK`/`UNLOCK_ESP`, and `<= 2 GiB` internal FAT32 volumes, with `VOLUME_FULL` rollback and `-Hidden` formatting in `tools/Create-Unlock-Partition.ps1`.
15. **Recursive Directory Creation & 1 MiB Chunked Streaming Copy (`v1.9.6`):**
    - `OpenOrCreateDirRecursive()` walks subdirectories step-by-step for UEFI `FatDxe` compatibility on empty partitions, and `CopyFileBetweenVolumes()` streams `1 MiB` blocks (`GU_COPY_CHUNK_BYTES`). Live-verified completely USB-free on hidden `512 MB` `GPU_UNLOCK` (`226.64` TFLOPS cold reboot, `234.19` TFLOPS / `768.22 GB/s` after S3 sleep/wake, Secure Boot + Riot Vanguard active).
16. **Cockpit UX, `S3 ARMED` Telemetry, Stepless Power-Limit Slider & Root Consolidation (`v2.0.0`):**
    - Live `S3 ARMED` dashboard status (`GetPwrCapabilities()` + live `FADT` + `RUN*.TXT`), stepless `1-W` power-limit slider with `Eco`/`Stock`/`Max` snap markers, direct `ShellExecuteExW` UAC elevation, optional `Re-apply PL on S3 Wake` (`UniversalGpuUnlock_ReapplyPL` / `--reapply-pl`), baseline delta readout, BitLocker/Secure Boot/S0ix pre-flight checks in `tools/Setup-AdaUnlock.ps1`, root cleanup to 3 entrypoints (`Setup.bat`, `Launch-Dashboard.bat`, `Check-GPU-Unlock.bat`), and archival of old changelog entries into `docs/CHANGELOG_ARCHIVE.md`.

---

## 7. Security Architecture & Containment (Code Review Summary)

### 7.1 Two-Stage Hardware Containment
- **Zero Mutation (`!GuUnlockMutated()`):** On unsupported cards or pre-flight refusal, the GPU remains completely untouched. The bootloader displays the reason and returns cleanly to the BIOS/boot menu after 5 seconds.
- **Active Mutation (`GuUnlockMutated()`):** If a failure occurs mid-transaction, the bootloader immediately clears Bus Master Enable (`GuClearMaster()`), restores PCI attributes, and executes a controlled halt (`GuBootHalt()`) so Windows never inherits an inconsistent DMA state.

### 7.2 CSM Video Isolation & GOP Recovery
- Detects legacy CSM video adapters (`pci_attributes & VGA_MEMORY/VGA_IO`).
- Prevents calling `ConnectController` on legacy VGA handles.
- **Layer 1:** Stages and binds the native UEFI GOP driver from the VBIOS Option ROM.
- **Layer 2:** Installs a safe fallback GOP protocol onto the EFI ConsoleOut handle when required.

### 7.3 DXE Self-Disable Safeguard (`AdaUnlockDxe.efi`)
- If a failure occurs during permanent DXE execution, the driver disables its own `Driver####` NVRAM entry before shutting down.
- This guarantees the system boots cleanly into stock Windows on the next power-on without boot loops.

### 7.4 Host Test Coverage (MSVC Host Suites)
All core components are validated against mocked firmware services (`tests/Run-MsvcHostTests.ps1`):
1. `test_driver_nvram`: NVRAM load options, `DriverOrder`, recursive directory creation, and chunked copying.
2. `test_boot_select`: Countdown timer and keyboard selection.
3. `test_csm_handover`: CSM detection and two-layer GOP recovery.
4. `test_gpu_inventory`: Multi-GPU inventory parser (57 checks).
5. `test_gpu_topology`: Negative topology isolation (44 checks).
6. `test_gpu_discovery`: PCI I/O adapter and Memory Space activation (21 checks).
7. `test_turing_local`: Ada/Ampere/Turing device IDs (including Ada Laptop IDs and `TU11x` exclusion), `GU_FEAT_PLM` / `SS0` / `SS1` decoder unit checks (`src/diag_decode.h`), and asset validation.
8. `test_s3_resume`: Universal S3 Resume engine, ACPI FACS shadow intercept, and trampoline checks (9,809+ checks).
9. `test_dxe_main`: Early-BDS deferral, `ReadyToBoot` / `StartImage` guards, and live ACPI refresh.
10. `test_multi_gpu_second_preflight` & `test_already_unlocked`: Multi-GPU plan reset and post-POST `already_unlocked` detection.
11. `test_bar0_guard`: Pre-MMIO 16-MB BAR0 alignment & `GetBarAttributes` boundary checks across `GuIsUnlocked()`, `GuDiagnosticScan()`, `GuPrepare()`, `GuColdEntry()`, `GuRead32()`, `GuWrite32()`, and `GuCopyFromIo()` (26 checks).
12. `test_s3_non_identity`: Non-identity `PciIo->Map()` S3 arena tracking, warning deduplication, `<4 GB` CPU-physical radix/WPR metadata repack, and clean DMA unmap (77 checks).

---

## 8. Multi-GPU Sequential Unlock Engine (from v1.8.28)

### 8.1 Multi-GPU Challenge
In workstations and multi-GPU rigs (e.g., Dual RTX 4090 or RTX 4090 + RTX 3090), older bootloader versions processed only the primary display adapter (`gpu[0]`), leaving secondary GPUs capped at factory stock.

### 8.2 Sequential Unlock Loop
Starting in `v1.8.28`, both the bootloader (`src/app.c`) and DXE driver (`src/dxe_main.c`) share `GuUnlockAllGpus` (`src/multi_gpu.c`):
1. **Sequential Binding:** Iterates through all discovered supported NVIDIA GPUs (`0 .. device_count - 1`) via `GuBindDevice`.
2. **Dynamic Asset Reload:** Detects architecture changes (`is_ampere` / `is_turing`) on heterogeneous rigs (e.g., Ada + Ampere) and reloads matching firmware payloads (`AD102-ASSETS` vs `GA102-ASSETS`).
3. **Fault Handling:** If read-only asset loading or `GuPrepare` fails on a secondary card, that card is skipped and left stock. If an active unlock transaction fails mid-flight, the standard containment path aborts safely.
4. **S3 Boot Script Registration:** Registers S3 persistence after each successfully unlocked GPU (`[P]` / `[I]` modes).
5. **Plan Reset Between GPUs (`GuUnlockPrepareNextGpu`):** Resets static `Plan` state and `GuHardwareVerified` between cards once the preceding GPU is either completely verified or untouched (preventing `EFI_ALREADY_STARTED` `0x8000000000000014`, refs `#19`).
6. **Display GPU first (`GuDisplayGpuFirst`, refs `#49`):** The card with the boot console is unlocked first and reconnected last. The other cards are headless then, also if no GOP is left. Without any screen the order stays as it is, see `NoScreenAnywhere()` above.
7. **Console Reconnect:** Reconnects the primary display controller only after all GPU transactions succeed.

---

## 9. The 60-Second Quick-Start Principle & Root Cleanup

### 9.1 Eliminating Script Sprawl
A core goal of this project is a **60-Second Quick Start**: going from download to unlocked GPU within one minute. Accumulating standalone wrapper scripts (`Setup-FastResume.bat`, `Toggle-Sleep-Button.bat`, `Toggle-Turing-GSP.bat`, and the legacy WPF `Universal-Control-Center.*`) added clutter and duplicate Windows status logic. They are gone since `v3.0.0`; older entries in this document still use their names. The legacy WPF Control Center and standalone `benchmark_4090.py` were retired in favor of the unified Python Cockpit (`tools/gpu_dashboard.py`, `tools/quick_check.py`) backed by the native Rust companion CLI (`src/win/` → `bin/gpu-unlock.exe`).

### 9.2 Consolidated Structure (v3.0.0+)
As of `v3.0.0`, there is exactly **1 file to open**, `Universal-GPU-Unlock.exe` (`v2.0.0` to `v2.6.0` had three batch files in the root folder and eight more in `tools/`):
- **`Universal-GPU-Unlock.exe` (`src\win\src\app\`):** One window. The top box has what matters most with one click: unlock this PC or prepare a USB stick, update, switch on again, the one thing that is still missing, or the speed test once the card is unlocked. Below are the switches, the Dashboard, the log and *Remove the unlock*. If something fails, it offers a finished report and the way back to a version that worked. Help is at the top, links to my other projects are at the bottom, with a small strip about BrightRaider. It also works alone, without the other files, and downloads them on a click.
- **Dashboard:** Cockpit GUI (`tools/gpu_dashboard.py` + `tools/dashboard_i18n.py` — live `EN` / `简体中文` / `DE` language switcher persisted in `config.json`, `S3 ARMED` indicator, stepless 1-W power-limit slider, SM clock-cap `-lgc` controls with S3-wake re-apply, baseline comparison, multi-GPU selector and benchmark). Needs 64-bit Python.
- **`tools/quick_check.py`:** the check with PyTorch (TFLOPS, `FMLA32/16`, S3 persistence, power limit, CUDA ratio, ReBAR, PCIe link and last wake time) with 64-bit Python `3.10–3.13+` + CUDA `cu128`. The Dashboard uses it.
- **`bin\gpu-unlock.exe` (`src\win\`):** Native Rust Win32 + dynamic `nvml.dll` CLI core (`preflight`, `telemetry`, `power` with max PCIe Gen/Width telemetry, `verify` combining native checks with `tools\quick_check.py --bench-only --json`, `logs`, `topology`, transactional `install`/`uninstall` with `--dry-run`/rollback, and `tweak` registry/power/task controls), built with the Windows version from `src/win/Cargo.toml` and firmware metadata from `src/version.h`, `src\gpu_device_ids.h` and `src\profile.c` via `src\Build-Gpu-Unlock-Cli.ps1`, and used by `tools\gu_system_info.py`, `tools\gpu_dashboard.py` and scripts.

`tools/` holds only the Dashboard and its Python modules, the Cockpit screenshot sits at `docs/images/dashboard-v2.0.0.png`, and `.gitattributes` (`export-ignore`) + `src/Build-Release-Zip.ps1` (`git archive HEAD`) ensure clean release archives without dev/meta files.

---

## 10. Turing Architecture, `0x004096xx` FEAT Registers & GSP Reality (Issue #15, #20 & #31)

### 10.1 Analysis & Layout of `TU102-ASSETS` (`610.43.03`)
Unlike Ada (`AD102`, 5 files) and Ampere (`GA102`, 5 files), Turing requires **6 asset files** under `TU102-ASSETS/`:
1. `booter_load_tu102.bin` (`59,224` B) — genuine `610.43.03` TU102 BooterLoadUcode container using a single `16`-byte AES `SIG_PROD` signature (`NUM_SIGS=1`, `ucode_id=13`, `fuse_ver=0`, `patch_loc=34560`), loaded into SEC2 via PIO IMEM/DMEM.
2. `v67-tu102-610.43.03.bin` (`64,000` B) — genuine mutex-free Turing V67 HS payload targeting `0x00409650` (`TU_FEAT_PLM`), `0x00409664` (`TU_FEAT_SS0`), `0x00409668` (`TU_FEAT_READOUT`), and `0x0040966c` (`TU_FEAT_SS1`). *(Earlier releases prior to `v2.1.5` shipped a misnamed Ampere copy here and a broken `59,976` B booter signature.)*
3. `gsp_tu10x.bin` (`29,352,832` B) — pinned Turing GSP firmware image (`.fwimage` + `.fwsignature_tu10x`).
4. `gsp_boot_tu102.bin` (`4,096` B) & `gsp_boot_desc_tu102.bin` (`76` B, v4 descriptor) — GSP RM bootloader image and descriptor.
5. `sec2_bl_tu102.bin` (`768` B) — pinned `610.43.03` Falcon PIO bootloader used on GSP (`BOOTVEC=0xfd00`) to bootstrap `FWSEC-FRTS` from VBIOS `vDesc Version 2`.

### 10.2 Hardware Execution Path (`0x004096xx` FEAT Registers vs. Ampere/Ada `0x008238xx`)
1. **Separate Register Bank on Turing:**
   NVIDIA placed Turing's FEAT protection and speed-selector registers at **`0x00409650`** (`TU_FEAT_PLM`), **`0x00409664`** (`TU_FEAT_SS0`), **`0x00409668`** (`TU_FEAT_READOUT`), and **`0x0040966c`** (`TU_FEAT_SS1`) rather than Ampere/Ada's `0x008238xx` range. Attempting to access `0x0082381c`/`0x00823820` on Turing returns `0xbadf5040`.
2. **PIO Execution & `vDesc Version 2`:**
   `vbios_610.c` parses Turing's `60`-byte `vDesc v2` layout with separate NS and secure IMEM regions (`imem_ns_size`, `imem_sec_pa`, `imem_sec_size`) without applying Ampere/Ada V3 PKC copying. GSP executes `FWSEC-FRTS` via PIO DMEM/IMEM using `sec2_bl_tu102.bin` (`BOOTVEC=0xfd00`) to initialize `WPR2`, then SEC2 executes `v67-tu102` via PIO IMEM/DMEM (`BOOTVEC=0`) after `DMACTL` scrub polling (`0x0084010c` bits `1:2 == 0`).
3. **No Post-Unlock PCIe FLR & Mandatory GSP Requirement (`EnableGpuFirmware = 1`):**
   Once SEC2 halts cleanly (`TU_FEAT_PLM == 0xffffffff`, `mailbox0 == 0`), `unlock_610.c` writes `TU_FEAT_SS0 = 0x88888888` and `TU_FEAT_SS1 = 0x8`, verifies `TU_FEAT_READOUT == 0` and `WPR2_HI == 0`, and **skips post-unlock PCIe FLR** (since FLR resets `TU_FEAT_*` on Turing). Windows must also have NVIDIA's GSP firmware mode enabled (`EnableGpuFirmware = 1`, automated across all NVIDIA display adapters by **Unlock my card** in `Universal-GPU-Unlock.exe` or `bin/gpu-unlock.exe tweak gsp enable`) — leaving legacy CPU-RM active after the genuine `v2.1.5+` unlock produces **Windows Error Code 43** until `EnableGpuFirmware = 1` is enabled and rebooted:
   ```cmd
   reg add "HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000" /v EnableGpuFirmware /t REG_DWORD /d 1 /f
   ```
   - **Why `EnableGpuFirmware = 1` Is Mandatory Today (Big-WPR `88 MiB` vs. Small-WPR `~960 KiB`):** In `src/vendor/unlock_610.c`, `unlock_transaction_layout()` allocates **`in->heap_request = 88ull << 20` (`88 MiB`, Big-WPR geometry matching Ampere/Ada)** on all architectures including Turing, rather than a compact **Small-WPR** geometry (`~960 KiB` heap, such as upstream `nv-uefi-unlocker` commit `ca573ad`). Under Big-WPR geometry on `TU10x`, Windows' legacy CPU-RM stack (`EnableGpuFirmware = 0`) hits initialization conflicts resulting in **Code 43**, whereas enabling Windows GSP mode (`EnableGpuFirmware = 1`) bypasses that conflict. This `88 MiB` layout is kept intentionally unchanged to preserve the hardware-verified `#31` Turing path without introducing WPR regression risk.
   **Hardware Proof (`@tesintest` in `#31`, `v2.1.5` on RTX 2080 Ti `10de:1e04`):** With GSP disabled (`EnableGpuFirmware` unset), Windows reported Error Code 43; immediately after enabling GSP and rebooting, `RUN0002.TXT` (`PLM=0xffffffff [OPEN]`, `SS0=0x88888888`, `SS1=0x8`, `flrs=0`) held across handoff, boosting `Check-GPU-Unlock.bat` from **~52 TFLOPS** stock to **84.82 TFLOPS FP16** (`96 TFLOPS` peak in Dashboard, `81.28 TFLOPS FMLA32`, `6.73x` over FP32 CUDA) and cutting real SDXL render time from **42s to 33s**.
4. **Known Caveats (`10de:1e04` Code 43 Without GSP & No S3 `[P]`):**
   - ACPI S3 persistence (`[P]`) is intentionally disabled on Turing (`GuUnlockAllGpus()` never calls `GuRegisterS3()` for a Turing GPU and logs `S3 registration skipped`; `GuS3PrepareAndRegister()` would return `EFI_UNSUPPORTED`; the `82 MB` S3 arena is skipped; since v2.3.0 the boot menu hides `[P]` when every GPU is Turing) — use `[U]` or `[I]` on Turing systems and cold-reboot cleanly after full power-off.
   - If Turing boots unlocked without `EnableGpuFirmware = 1` (legacy CPU-RM), Windows `nvlddmkm` raises **Error Code 43**; `gpu-unlock.exe preflight` and `verify` warn cleanly from the registry adapter check even while Code 43 is active (`#31`). Pre-boot verification also enforces `WPR2_HI == 0` after SEC2 completes.

### 10.4 Turing Threshold Calibration & BF16 Clarification (Issue #20 & #31)
1. **cuBLAS FP32 Accumulation on Turing (`sm_75`):**
   In PyTorch (`torch.matmul`), FP16 matrices default to FP32 accumulation (`CUBLAS_COMPUTE_32F`) to preserve precision, which runs at half the issue rate of FP16-accumulate on 2nd-gen Tensor Cores.
   For an RTX 2060 (30 SMs) at 1680 MHz boost, the theoretical physical peak under FP32 accumulation is:
   $$30 \text{ SMs} \times 512 \text{ Ops/clock} \times 1.68 \text{ GHz} = 25.8 \text{ TFLOPS}$$
   The **25.82 TFLOPS** measured by `@resYuto` in Issue #20 (a `4.21x` multiplier over the 6.13 TFLOPS FP32 CUDA baseline) matches **100% of theoretical hardware capacity**.
2. **Threshold Calibration (`gu_system_info.py`):**
   Earlier checks expected 35 TFLOPS on RTX 2060 (derived from FP16-accumulate math) and produced false stock warnings. Recalibrating every Turing entry solely down to `~0.7x` of FP32-accum peak later caused stock `RTX 2080 Ti` cards (`~43–55 TFLOPS` at factory default) to pass the `40 TFLOPS` check without unlocking (Issue `#31`). Since `v2.1.5`, the temporary `boot_verified -> UNLOCKED` bypass is completely removed: any Turing score inside the stock/FP32-accum overlap zone strictly reports `TURING_UNVERIFIED` (`[UNVERIFIED]`), while `[OK] FULLY UNLOCKED` requires passing `full_threshold` (`> 72 TFLOPS` on `RTX 2080 Ti`, `> 78 TFLOPS` on `TITAN RTX`). `tools/quick_check.py` also runs `24` FP16 warmup passes on Turing (`sm_75`).
3. **No Hardware BF16 on Turing:**
   Hardware BF16 Tensor Cores arrived with Ampere (`sm_80` / `sm_86`). On Turing (`sm_75`), BF16 falls back to slow CUDA emulation (~3.5 TFLOPS); the verification tools explicitly note this.
4. **Driver GSP Version Independence:**
   The Windows driver's GSP firmware version does **not** need to match the `610.43.03` pre-boot assets. UEFI pre-boot initialization is volatile; Windows loads its own GSP firmware normally (`560.xx`, `570.xx`, `572.xx+` all work).
5. **ReBAR on Turing (ReBarUEFI) & Strict No-Support Disclaimer:**
   Turing GPUs ship without ReBAR-enabled VBIOS firmware (`BAR1` = 256 MB). Enthusiasts can optionally test the external open-source ReBarUEFI project (xCuri0).
   > [!CAUTION]
   > **STRICT SUPPORT DISCLAIMER (NO SUPPORT FOR REBARUEFI):**
   > * The Universal GPU Unlock project provides **NO TECHNICAL SUPPORT, ASSISTANCE, OR WARRANTY** for ReBarUEFI or modifying/flashing motherboard BIOS ROMs!
   > * The GPU unlock operates via BAR0 and achieves **100% of physical tensor compute** without ReBAR (e.g., 25.82 TFLOPS on RTX 2060). ReBAR only optimizes PCIe transfers and does not increase raw Tensor Core compute throughput.
   > * **S4 Hibernate Warning:** Experimental pre-boot ReBAR overrides (`0x610`/`0xBC0` or `ReBarDxe`) combined with Windows S4 Hibernation trigger hard `Kernel-Power 41` hangs, and forced `ConnectController` GOP reconnects during S4 resume cause TDR reboots. Universal GPU Unlock leaves BAR1 untouched across S3/S4 resume (pure SS unlock without ReBAR mutations or resume GOP reconnects).
   > * An optional experimental guide lives in `tools/optional-turing-rebar/`.

---

## 11. Silicon Detection for Already-Unlocked GPUs & Boot Freeze Protection (from v1.8.31)

### 11.1 The Pre-Installed DXE Driver Conflict
When `AdaUnlockDxe.efi` is permanently installed via `[I]` (`Driver####`), UEFI runs it early in POST before the USB boot menu. By the time `BOOTX64.EFI` launches, the GPU is already unlocked (`SS0=0x88888888, SS1=0x8`). Earlier versions aborted with `PREFLIGHT REFUSED` when `[P]` or `[U]` was selected afterward because `Registers()` expected cold-state values, causing some motherboards (notably MSI Click BIOS) to freeze on the splash screen when an error status returned to UEFI.

### 11.2 The v1.8.31 Fix
1. **Live Silicon Detection (`GuIsUnlocked`):** `BOOTX64.EFI` inspects `BAR0 + 0x0082381c`/`0x00823820` on Ada/Ampere or `BAR0 + 0x00409650`/`0x00409664`/`0x00409668`/`0x0040966c` on Turing. If already unlocked in POST, the menu displays `[OK] GPU Silicon Status: ALREADY UNLOCKED (by DXE Driver in POST)`.
2. **Seamless Forwarding:** Selecting `[P]` or `[U]` skips the redundant hardware unlock, registers S3 persistence if `[P]` was chosen, and chains cleanly into Windows.
3. **Freeze Protection in `RunFailure`:** If preflight fails before any hardware mutation, the bootloader avoids handing an unhandled error status back to BIOS and safely boots stock Windows after a 5-second pause.
4. **S3 Protocol Fallback:** `GuS3PrepareAndRegister` checks both `EFI_S3_SAVE_STATE_PROTOCOL_GUID` (PI 1.2+) and `EFI_BOOT_SCRIPT_SAVE_PROTOCOL_GUID` (Framework) and logs clear diagnostics if ACPI S3 is disabled in BIOS.

---

## 12. Ecosystem Enhancements & Hardware Stability (from v1.8.32)

### 12.1 12 MiB / 32 MiB GFW Usable-Memory Delta Tolerance (Zagitta PR #361)
On 24 GB+ cards (RTX 3090 Ti and RTX 4090), GPU firmware (GFW) reports **24,564 MiB** instead of 24,576 MiB pre-driver due to a 12 MiB aperture reservation delta (similarly 8 MiB on RTX 4080, 6 MiB on RTX 4070 SUPER). Strict byte-equality checks caused `-ERANGE` (`-34`) aborts. `src/vendor/unlock_610.c` now allows up to a 32 MiB delta (`delta_mb <= 32`) while validating that `mmu_lock_low` sits safely inside the upper pre-scrubbed 256 MiB window.

### 12.2 `ATTEMPT.FLG` Boot-Loop Safeguard (MindAllik v1.3.3 / v1.3.4)
To guarantee recovery if a hardware mutation freezes mid-flight:
1. Prior to the first hardware write, the loader creates `\GPU-UNLOCK\ATTEMPT.FLG` on ESP/USB.
2. The flag is removed only after transaction verification and display handover complete.
3. If `BOOTX64.EFI` or `AdaUnlockDxe.efi` sees an existing `ATTEMPT.FLG` on the next POST, it enters `[SAFEGUARD ACTIVE]`, logs a warning, clears the flag, and chainloads stock Windows immediately.
4. For an update Windows writes the same file on purpose, with the text `GPU_UNLOCK_PAUSE_ONCE`, so that the older driver skips one start (refs #117). `BOOTX64.EFI` deletes a file with this text and goes on.

### 12.3 `SLOT-REVIVE` via Secondary Bus Reset & GOP Decouple (physicsdolphin v2.1.12-rc6)
On OEM systems (Dell/HP) or fast warm reboots, PCIe slots can stall out of `D0` or report `0xffff` / `0xffffffff`. Triggering a Secondary Bus Reset (SBR) while UEFI GOP is still bound causes fatal MMIO aborts, so `GuSlotRevive` (`src/gpu_discovery.c`) executes a strict 5-step sequence:
1. **GOP Decouple:** `DisconnectController()` releases active display/GOP bindings.
2. **PMCSR D0:** Forces power state bits 1:0 to D0 (`pmcsr & ~3U`) with 10 ms settle delay.
3. **SBR Pulse:** Pulses Secondary Bus Reset (offset `0x3E`, bit 6) on the upstream bridge for 2 ms, clears it, and waits 100 ms for link retraining.
4. **Bookkeeping Restore:** Restores BAR0/BAR1 and re-enables Memory Decode & Bus Master in PCI Command.
5. **Config Refresh:** Re-reads PCI headers for clean discovery.

### 12.4 Turing (TU102) `BCR_CTRL` Polling Skip (MindAllik v1.3.3)
On Turing GPUs (RTX 2080 Ti, TITAN RTX), polling `BCR_CTRL` (`falcon2 + 0x668`) triggers timeout `-110` (`poll timeout: reg=0x111668`). `src/vendor/unlock_610.c` skips this poll cleanly for `GU_ARCH_TURING` while keeping it active for Ampere and Ada.

### 12.5 Hardware Database Expansion (Mobile & Laptop GPUs)
`src/gpu_device_ids.h` added mobile Ampere IDs including `0x25ec` (RTX 3050 6GB Laptop, GA107), `0x25ed` (RTX 2050 Mobile, GA107), and `0x2560` (RTX 3060 Mobile / FrankenCard, GA106), matched in `tools/gu_system_info.py` and `tests/test_turing_local.c`.

### 12.6 S3 Persistence Protocol & Opcode Fixes (UEFI PI Standard)
Earlier revisions in `src/s3_save.h` used non-standard GUIDs (returning `EFI_NOT_FOUND` on MSI MEG X570 ACE / AMI Aptio V) and swapped opcodes (`MEM_WRITE` vs `IO_WRITE`, `DISPATCH_2` vs `STALL`). These were corrected to official UEFI PI definitions (`EFI_S3_SAVE_STATE_PROTOCOL_GUID` `{e857caf6-...}`, `EFI_BOOT_SCRIPT_SAVE_PROTOCOL_GUID` `{470e1529-...}`, `MEM_WRITE = 0x02`, `DISPATCH_2 = 0x09`), paired with position-independent `GuS3ResumeDispatch` mirroring in `src/s3_resume.c` and honest pre-boot `[ OK ]` / `[ FAILED ]` telemetry.

---

## 13. Universal ACPI FACS Shadow Trampoline Architecture for S3 Standby (from v1.8.33 / v1.8.34)

### 13.1 The Problem: Sealed SMM LockBox on AMI Aptio V for AMD AM4/AM5
On modern AMD AM4 and AM5 motherboards (such as MSI MEG X570 ACE with AGESA 1.2.0.Cb / Sinkclose security updates), firmware signals `gEfiDxeSmmReadyToLockProtocolGuid` before BDS (Boot Device Selection) executes.
This irrevocably seals the SMRAM S3 Save State table. Any subsequent third-party bootloader or DXE driver call to `s3->Write()` is rejected with `EFI_OUT_OF_RESOURCES` (`0x8000000000000009`).
Earlier approaches lost the GPU unlock on S3 wake or had to rely solely on S4 hibernation.

### 13.2 The FACS Shadowing Principle
To bypass a sealed SMM LockBox completely, Universal GPU Unlock (`v1.8.33+`) installs a universal ACPI FACS shadow intercept:
1. **FADT Discovery:** Walks the UEFI Configuration Table for RSDP, traverses XSDT/RSDT to find `FACP` (Fixed ACPI Description Table), and resolves the real FACS address.
2. **Shadow FACS Allocation:** Allocates a shadow copy of FACS inside persistent `EfiACPIMemoryNVS` DRAM.
3. **FADT Redirection:** Updates FADT `FirmwareCtrl` and `XFirmwareCtrl` to point to the shadow FACS and recalculates the 8-bit FADT checksum (`0 mod 256`).
4. **Waking Vector Intercept:** Windows (`hal.dll` / `ACPI.sys`) writes its waking vector (`HalpRMStub`) into the shadow FACS while real FACS stays untouched.
5. **Real FACS Hook:** `RealFACS->FirmwareWakingVector` points to the machine-code S3 resume trampoline.

### 13.3 The v1.8.34 Low-Memory (< 1 MB) Trampoline Solution
Early `v1.8.33` tests woke from S3 to a black screen (requiring reset and hybrid-sleep recovery). Forensic analysis of EDK2/AMI Aptio V (`BootScriptExecutorDxe`) exposed the root cause:
Firmware invokes the S3 waking vector in **16-bit Real Mode** using a segment:offset far jump:
```nasm
mov ecx, [ebp + 8]   ; FirmwareWakingVector
shrd ebx, ecx, 20
and ecx, 0xf
mov bx, cx
mov [@jmp_addr + 1], ebx
retf
BITS 16
@jmp_addr: jmp 0x0:0x0 ; 16-bit far jump
```
Whenever the trampoline sat in high NVS (`> 1 MB`, e.g., `0xDC638300`), the segment truncated to 16 bits (`0x3830:0x0000 = 0x00038300`), crashing in conventional RAM.

In **v1.8.34**, I redesigned the low trampoline:
1. **Low-Memory Allocation (< 1 MB):** `AllocatePages(AllocateMaxAddress, EfiACPIMemoryNVS, 1, &low_tramp_phys)` places the trampoline below 640 KB (`< 0x000A0000`, fallback `< 0x00100000`), guaranteeing `Segment <= 0x9000` fits 16 bits without truncation.
2. **PCI Command Restoration (MSE + BME):** Re-enables Memory Space Enable (bit 1) and Bus Master Enable (bit 2) via `0x0CF8`/`0x0CFC` before BAR0/DMA access.
3. **Struct Offsets & Rel32 Branches:** Aligned `GU_S3_RESUME_CONTEXT` fields (`booter_dma` `0x20`, `booter_size` `0x28`, `val_ss0` `0x50`, `val_ss1` `0x54`, `resume_status` `0x58`, `resume_count` `0x5C`, `last_sec2_marker` `0x60`) verified by `TestGuS3ResumeContextOffsets`, with `0x0F 0x84 rel32` forward jumps.
4. **Clean Real-Mode Return & OS Handoff:** Switches back via a 16-bit PM descriptor (`Base = low_tramp_phys`), clears `CR0.PE`, restores BIOS `SS:SP`, zeroes GPRs, and executes `jmp far ptr cs:[0x30]` to `HalpRMStub`.
5. **Warm-Boot Resilience (Shadow FACS Tagging):** Tags shadow FACS `Reserved[0..3]` with `GU_SHADOW_FACS_SIGNATURE` (`0x53554753U` `"SGUS"`) and stores the original `RealFACS` pointer in `Reserved[4..11]` so warm restarts recover cleanly instead of nesting shadows.
6. **32-Bit Wake Vector Enforcement:** Clears bit 1 in FACS `Flags` and zeroes `XFirmwareWakingVector` so Windows uses the 32-bit Real-Mode vector.

### 13.4 The v1.8.35 Pure 16-Bit Real-Mode Passthrough & Low-Memory Shadow FACS
1. **Root Cause of v1.8.34 Black Screen:** Forensic checks showed that on S3 wake the discrete GPU was not yet link-trained or bridge-routed by `pci.sys`, so unprotected BAR0 MMIO access at `0xFB8403C0` triggered an unrecoverable PCIe Master Abort / Machine Check stall.
2. **Pure 16-Bit Real-Mode Passthrough (No MMIO):** Executed purely in 16-bit Real Mode without GDT/CR0 transitions.
3. **Co-Located Shadow FACS (`0x9E200`):** Placed 64-byte shadow FACS on the same low NVS page at `+0x0200`, read directly via `DS:[0x020C]` / `DS:[0x0218]`.
4. **4-Stage Vector Resolution:** Resolves shadow/backup vectors safely without crashing to `0`.
5. **Exact Segment:Offset Math & Telemetry:** Converts vector (`Offset = AX & 0x0F`, `Segment = (AX >> 4) | (DX << 12)`) and hands off to `HalpRMStub` cleanly (< 1.7s wake).

### 13.5 The v1.8.36 Risk-Free Pre-OS Config-Space Recon, Bridge Restore & PCIe Link Status (`DLLLA`)
1. **No `MSE/BME` (`0x0006`) on Root Port `0:3:1`:** Removed writing `0x0006` into bridge offset `0x04` during passive recon; when offset `0x20` reads `0x00000000` (`Base=0, Limit=0x000FFFFF`), enabling `MSE` covers `< 1 MB` DRAM and cuts the CPU off from `0x9E000` and `HalpRMStub`. Plain `0xCF8`/`0xCFC` config cycles require neither `MSE` nor `BME`.
2. **Temporary Bus Routing & Mandatory Bridge Restore:** Saves Root Port `0:3:1` offset `0x18` (preserving Latency Timer bits 31:24) in `[0x0348]`, sets `Pri=0x00, Sec=0x2D, Sub=0x2D` to probe Bus 45, and immediately restores offset `0x18` before jumping to `HalpRMStub`.
3. **PCIe Link Status (`DLLLA`) & Dynamic PMCSR Discovery:** Dynamically locates PCIe Capability `0x10` (`CapPtr + 0x10`) on the Root Port and PM Capability `0x01` (`CapPtr + 0x04`) on the GPU for warm-wake telemetry logging (`DLLLA` bit 13, Training bit 11, link speed/width).
4. **Strict Code/Data Separation & Host Verification:** Code (`0x0000..0x015B`, 347 bytes), ACPI tables (`0x0200`/`0x0280`), and telemetry (`0x0300..0x036F`) verified across 106 MSVC host tests (asserting `0x66` operand-size overrides on all 32-bit `in`/`out` instructions and no writes to `0x80001904`).

### 13.6 The v1.8.37 Split-FACS Experiment (Historical)
Live `kd.exe` kernel measurements during S3 confirmed that if both `FirmwareCtrl` and `XFirmwareCtrl` point to `ShadowFACS`, AMI BIOS re-reads FADT on wake and jumps directly to Windows' vector in `ShadowFACS`, skipping `RealFACS`. `v1.8.37` attempted splitting `FirmwareCtrl = RealFACS` vs `XFirmwareCtrl = ShadowFACS`.

### 13.8 The v1.8.39 Exact FADT Field Mapping (Windows vs. AMI Aptio V)
1. **Live Kernel Disassembly (`ntoskrnl.exe`):** Disassembling `nt!HalpAcpiGetFacsMapping` proved:
   ```asm
   nt!HalpAcpiGetFacsMapping:
   fffff801`085bb087 mov edx, dword ptr [rax+24h] ; Reads offset 0x24 = FirmwareCtrl!
   fffff801`085bb0b1 call nt!HalpAcpiCheckAndMapTable
   ```
   64-bit Windows reads exclusively 32-bit `FirmwareCtrl` (`0x24`) and ignores `XFirmwareCtrl`.
2. **Firmware Behavior (AMI Aptio V / EDK2 `S3Resume2Pei`):** Follows `if (FADT->Header.Length >= 140 && FADT->XFirmwareCtrl != 0) Facs = FADT->XFirmwareCtrl; else Facs = FADT->FirmwareCtrl;`.
3. **`v1.8.39` Mapping:** `RSDT` pointed to original FADT, while `ShadowFADT` (in `XSDT`) set `FirmwareCtrl = ShadowFACS` and `XFirmwareCtrl = RealFACS`. Verified across 106 host tests (`MSVC_HOST_TESTS=PASS`).

### 13.9 The v1.8.40 Plan-C Full Shadow Chain & `ExitBootServices` Sandwich Hook
1. **Live S3 Observation (`RUN0048.TXT` & WinDbg):** AMI `S3Resume2Pei` ignored `XFirmwareCtrl` for 32-bit Real-Mode resume and also read `FirmwareCtrl` (`0x9E200`), skipping `RealFACS` whenever FADT `FirmwareCtrl` was modified in place.
2. **Plan-C Architecture (Complete Shadow Chain):**
   - **Original Tables 100% Untouched:** `RealRSDP`, `RealRSDT`, `RealXSDT`, and `RealFADT` stay byte-identical; only `RealFACS + 0x0C` points to `LowTrampoline` (`0x9E000`).
   - **Complete Shadow Chain in `EfiACPIMemoryNVS`:** `ShadowFACS` (`0x9E200`) -> `ShadowFADT` (`0x9E400`, `FirmwareCtrl = ShadowFACS`, `XFirmwareCtrl = 0`) -> `ShadowXSDT` (`0x9E640`) -> `ShadowRSDP` (`0x9E600`, recomputed 20-byte + 36-byte checksums).
   - **In-Place `ConfigurationTable` Patch:** Switches `gEfiAcpi20TableGuid` / `gEfiAcpiTableGuid` to `ShadowRSDP`.
3. **Minimal `ExitBootServices` Sandwich Hook:**
   - **Pre-Call:** Restores `ConfigurationTable` to `RealRSDP` immediately before calling `OrigExitBootServices()` so firmware/SMM S3-save handlers capture genuine OEM ACPI tables (zero BootServices calls inside hook).
   - **Post-Call:** Restores `ShadowRSDP` on retry (`winload.efi` `EFI_INVALID_PARAMETER`).
   - Verified across 137 tests in 10 suites (`MSVC_HOST_TESTS=PASS`).

### 13.10 The v1.8.40b EBS Conditional Retry & Low-Trampoline Diagnostic Counters
1. **Kernel Forensics (`HalpSetupRealModeResume`):** Confirmed Windows writes `0x00001000` (`HalpLowStubPhysicalAddress`) into `ShadowFACS + 0x0C` and leaves `XFirmwareWakingVector` (`+0x18`) untouched.
2. **Conditional Phase 2:** Restores `ShadowRSDP` on return from `OrigExitBootServices()` **only** when `EFI_ERROR(Status)` (retry). On `EFI_SUCCESS`, `RealRSDP` stays installed cleanly since `winload.efi` already consumed the shadow chain.
3. **BootServices-Free Counters:** Records `EbsCallCount` (`+0x304`), `EbsSuccessCount` (`+0x308`), and `EbsLastStatus` (`+0x30C`) (145 host tests passing).

### 13.11 The v1.8.41 32-Bit Flat Protected Mode Trampoline via `XFirmwareWakingVector` (`+0x18`)
Explored ACPI 2.0+ vector priority (`XFirmwareWakingVector != 0`, `OspmFlags = 0` -> EDK2 `AsmTransferControl32` 32-bit PM entry) using an embedded 5-entry GDT (`+0x0180`, dynamic 16-bit descriptors with `Base = LowTrampoline` avoiding `#GP(0)` 64 KB limit faults) and 32-bit PM -> 16-bit PM -> Real Mode teardown (`164` tests passing).

### 13.12 The v1.8.42 64-Bit Long Mode S3 Resume Trampoline via `XFirmwareWakingVector` (`+0x18`)
Implemented a 4-stage `64-bit Long Mode -> 32-bit Compat Mode -> 32-bit Flat PM -> 16-bit PM -> 16-bit Real Mode` transition using indirect `FF 2D <disp32>` far jump (`0xEA` is invalid `#UD` in 64-bit mode), 10-byte `GDTR64`, RIP-relative addressing, and full opcode-stepper verification (`169` host tests passing).

### 13.13 The v1.8.43b Full Long-Mode Teardown (`EFER`/`CR3`/`CR4`), GDT Shift (`0x01C0`) & `OspmFlags |= 0x01`
Re-enabled `OspmFlags |= 0x01` + `Flags |= 0x02` + `Version >= 2`, implemented a stack-free **polyglot dual-mode preamble** (`FA FC 31 C0 40 0F 84 <disp32>`, branching via `0x40` acting as `inc eax` in 32-bit vs silent REX prefix in 64-bit), cleared `CR0.PG`, `IA32_EFER.LME/NXE` (`0xC0000080`), `CR3`, and `CR4.PAE`, and shifted tables to `0x01C0` (`187` host checks passing).

---

### 13.14 The v1.8.44 Closure of 3 ACPI Leak Vectors & Return to Stable 16-Bit Real Mode

1. **Hardware Finding on 64-Bit Wake (`RUN0057.TXT` & WinDbg):**
   - The empirical 22-byte `0xCF9` reset probe (`v1.8.43c-probe`) at `0x9E000` was never reached when `OspmFlags |= 0x01` was set: AMI Aptio V on AMD AM4 stalled inside BIOS PEI before jumping to any waking vector.
   - The 64-bit wake (`XFirmwareWakingVector` `+0x18`) was permanently retired in favor of the reliable 16-bit Real-Mode path (`RealFACS + 0x0C = LowTrampoline = 0x9E000`).

2. **LEAK 1 Closed (`ShadowRSDP`/`ShadowXSDT`/`ShadowFADT` in High Memory `> 1 MB, < 4 GB`):**
   - Moved `ShadowRSDP` (`+0x000`), `ShadowXSDT` (`+0x080`), and `ShadowFADT` (`+0x200`) onto a dedicated high NVS page (`AllocateMaxAddress = 0xFFFFFFFF`), removing every `"RSD PTR "` signature below 1 MB.

3. **LEAK 2 Closed (Dynamic Live GUID Scan & `CRC32` Update):**
   - `GuAcpiApplyShadowConfigTable()` and `GuAcpiRestoreConfigTable()` scan `gST->ConfigurationTable` dynamically on every call and recompute `gST->Hdr.CRC32`.

4. **LEAK 3 Closed (`EFI_ACPI_S3_SAVE_PROTOCOL` Sandwich Hook):**
   - Hooks EDK2 `AcpiS3SaveDxe` (`125f2de1-fb85-440c-a54c-4d99358a8d38`) so SMM LockBox saves genuine OEM `RealRSDP`/`RealFACS` before swapping `ShadowRSDP` back in for Windows.

5. **Pure 16-Bit Real-Mode Trampoline (< 380 Bytes):** Saves BIOS `SS:SP`, writes `'S3_T'` + `0xAA01`, probes 8 PCIe DWORDs with clean bridge restore, resolves waking vector, restores stack, writes `0xAA02`, clears GPRs, and executes `jmp far ptr cs:[0x0300]` (`MSVC_HOST_TESTS=PASS`).

---

### 13.15 The v1.8.45 Sub-1MB Signature Cleanup, High-Memory `ShadowFACS`, Late `ConfigurationTable` Apply & S3Save Forensics

1. **Banning `ShadowFACS` from `< 1 MB` (`+0x0400`):** Moved `ShadowFACS` to `HighAcpiPage + 0x0400` (`ShadowFADT->FirmwareCtrl = HighAcpiPage + 0x0400`) and zeroed `0x9E200..0x9E2FF`. Below 1 MB neither `"RSD PTR "` nor `"FACS"` exists.
2. **Collision-Free Stack Save (`+0x0370`/`+0x0372`):** Shifted BIOS `SS:SP` save away from EBS diagnostic fields (`+0x0304`), with a clean `0x1000` (`0100:0000`) fallback if `[0x020C] == 0`.
3. **Deferred `ConfigurationTable` Patching:** Applies `ShadowRSDP` only right before `gBS->StartImage(Windows)` in `GuBootWindows()` after display reconnect and USB log close, rolling back cleanly on error.
4. **Forensic Read-Only Logging & Re-Entrancy Guard:** Logs `RealFADT` vectors, `ConfigurationTable` entries, and 256-byte `S3Save` dump (`8,474` host checks passing).

### 13.16 The v1.8.46 16->32->16-Bit Flat Mode Bridge, High-Memory Vector Read & Telemetry Mirroring

1. **Empirical Confirmation of 16-Bit Real-Mode Entry (`v1.8.45b-probe`):** A 20-byte `0xCF9` hard-reset probe at `0x0009E000` triggered on AMI Aptio V S3 wake (`Kernel-Power 41`), proving 100% firmware entry into Real Mode at `0x9E000`.
2. **Solving High-Memory Access (`> 1 MB`) & WinDbg Visibility:** Built a stack-free 16->32->16-bit PM bridge (`410` bytes inside `512` bytes) using a 5-entry GDT at `+0x0200..0x0237` (16-bit code/data base `0x00090000`) to read `ShadowFACS + 0x0C` at `HighAcpiPhys + 0x040C` and mirror 32 DWORDs of telemetry (`0x9E300..0x9E37F`) to `HighAcpiPhys + 0x0500` (`8,431` checks passing).

---

### 13.17 The v1.8.46b Diagnostic Marker `0x324B4F21` (`'!OK2'`) & Aligned 31-DWORD Mirror

Writes `0x324B4F21` (`'!OK2'`) immediately at `+0x0500` upon entering 32-bit PM, followed by copying 31 DWORDs (`0x0009E304 -> +0x0504`) (`420` bytes code, `8,432` host checks passing).

---

### 13.18 The v1.8.46c Dedicated Non-NVS Telemetry Page Bypassing `nt!HalpRestoreNvsArea`

1. **HAL Telemetry Wipe Diagnosis:** `kdX64.exe -kl` inspection of `nt!HalpNvsRegionData` proved `HighAcpiPage` (`0xDC617000`) resided inside a 27 MB BIOS NVS region (`0xDADDA000..0xDC8DA000`). On wake, `nt!HalpRestoreNvsArea` overwrote all 27 MB with the pre-sleep snapshot, wiping `0x324B4F21` back to zero.
2. **Non-NVS Page Fix:** `GuAcpiAllocateTelemetryPage()` allocates a dedicated 4 KB page below `0xDADD9000` as `EfiRuntimeServicesData` (not restored by `nt!HalpRestoreNvsArea`, yet virtual-mapped by `winload.efi` for live WinDbg `!dd <phys> L20` inspection; `8,435` host checks passing).

---

### 13.19 The v1.8.47 32-Bit Flat-Mode Temporary BAR0 MMIO Hardware Unlock on S3 Wake

1. **Telemetry Proof from `v1.8.46c` (`0xd8261000`):** Proved clean execution through the bridge (`324B4F21`, `0xAA01`, `0xAA02`, 1603 ms wake) and showed GPU (`0x2D:0:0`) in D0 with `BAR0 = 0x00000000` and `MSE` cleared.
2. **4 KB Low-Trampoline Memory Layout (`0x0009E000`):**
   - `+0x0000..+0x03FF` (1024 bytes): Executable machine code (`791` bytes used, `233` bytes guard).
   - `+0x0400..+0x0437` (56 bytes): `RM_IDTR` (`+0x0400`), `PM_GDTR` (`+0x0408`), 5 GDT descriptors (`+0x0410`).
   - `+0x0438..+0x04FF` (200 bytes): Zero-initialized guard region.
   - `+0x0500..+0x057F` (128 bytes): Telemetry & EBS-sandwich diagnostics (`0x0500` far jump target, `0x0504` `RealRSDP` low32, `0x0508` EBS counters, `0x0510` `0xAA01`, `0x0512` `0xAA02`, `0x0514` vector, `0x051C` `'S3_T'`, `0x0520` probes, `0x0540` raw, `0x0560` post-arm, `0x0570`/`0x0572` saved `SP`/`SS`).
   - `+0x0580..+0x058F` (16 bytes): Real FACS original vector mirror (`+0x0580` 32-bit, `+0x0588` 64-bit); `+0x0590..+0x0FFF` guard.
3. **32-Bit Unlock Flow & Non-NVS Telemetry Reference (`telemetry_phys + 0x80..0xBC`):**
   Temporarily routes Root Port `0:3:1` memory window (`0xFC00FB00`), assigns GPU `BAR0 = 0xFB000000` + `MSE`, reads Chip ID (`0x192000a1`, aborts to teardown on `0xFFFFFFFF` / `0xBADFxxxx`), writes `SS0 = 0x88888888` / `SS1 = 0x00000008`, and restores all PCI config registers cleanly before returning to Real Mode (`8,811` host checks):

   | Offset | Field | Description / Expected Value |
   | :---: | :--- | :--- |
   | `+0x80` | `Magic` | `0x554E4C4B` (`'UNLK'`) |
   | `+0x84` | `Status` | `1` = Success, `2` = Mismatch, `3` = Fault / Bad Chip |
   | `+0x88` | `ChipID` | GPU Chip ID (`0x192000a1` on `AD102`) |
   | `+0x8C` | `AssignedBAR0` | Temporary BAR0 aperture (`0xFB000000`) |
   | `+0x90` | `SS0_Before` | `SS0` (`+0x82381C`) prior to unlock |
   | `+0x94` | `SS1_Before` | `SS1` (`+0x823820`) prior to unlock |
   | `+0x98` | `Readout1_Before` | SM speed status (`+0x823818`) prior to unlock |
   | `+0x9C` | `PLM_Before` | Privilege Level Mask (`+0x823804`) prior to unlock |
   | `+0xA0` | `SS0_After` | `SS0` after unlock (`0x88888888`) |
   | `+0xA4` | `SS1_After` | `SS1` after unlock (`0x00000008`, bits 3:0 == `0x8`) |
   | `+0xA8` | `Readout1_After` | SM speed status after unlock (`0x00000000` = Full Rate) |
   | `+0xAC` | `PLM_After` | Privilege Level Mask after unlock (`0xFFFFFFFF`) |
   | `+0xB0` | `OrigRootPortCmd` | Pre-trampoline Root Port Command register |
   | `+0xB4` | `OrigRootPortMem` | Pre-trampoline Root Port Memory Base/Limit |
   | `+0xB8` | `OrigGpuCmd` | Pre-trampoline GPU Command register (`0x00000000`) |
   | `+0xBC` | `OrigGpuBar0` | Pre-trampoline GPU BAR0 register (`0x00000000`) |

---

### 13.20 The v1.8.48 32-Bit Port I/O Opcode Fix & Complete PCIe Bridge Teardown

1. **Root Cause 1 (32-Bit Immediate Phase Shift):** Fixed 2-byte `mov edx` port opcodes (`BA F8 0C`) emitted in 32-bit PM mode (which caused the CPU to consume subsequent instruction bytes as 4-byte immediates and throw PCIe Master Abort) to proper 5-byte `mov edx, imm32` (`BA F8 0C 00 00` / `BA FC 0C 00 00`) and 6-byte `cmp edx, 0x0000BADF`.
2. **Root Cause 2 & 4-Stage Teardown:** Unconditionally routes `0xFC00FB00` after saving `+0xB4`, then restores GPU Command -> GPU BAR0 -> Root Port Memory Base/Limit -> Root Port Command in reverse order (`839` bytes code, `8,815` host checks passing).

---

### 13.21 The v1.8.49 PLM Privilege Level Mask Unlatch Write in 32-Bit Flat Mode

Confirmed real `AD102` Chip ID `0x192000a1` readback in Windows (`Status = 2` mismatch) and exposed `PLM_Before = 0xFFFFFF8F` (`0x00823804`), testing direct host MMIO PLM unlock write (`0xFFFFFFFF`) ahead of `SS0`/`SS1` (`849` bytes code, `8,816` checks passing).

---

### 13.22 The v1.8.50 SEC2 Falcon Booter Handshake & PCIe Bus Master DMA in 32-Bit Flat Mode on S3 Wake

1. **Forensic Proof from `v1.8.49`:** Confirmed AD102 ignores host MMIO writes to `0x00823804` (`PLM` stayed `0xFFFFFF8F`, proving PLM can only be opened internally by executing the SEC2 Falcon Booter).
2. **SEC2 Falcon Handshake & PCIe `BME` (`0x04`) + `MSE` (`0x02`):** Enabled `MSE | BME` (`or al, 0x06`) on Root Port `0x80001904` and GPU `0x802D0004`, performed SEC2 setup (`0x00840624 |= 0x80`, `0x0084010C = 0`, FBIF mode `( & ~7) | 5`, DMA base/size, `CPUCTL = 2`), bounded halt poll (`50,000` iters), and logged `CPUCTL` (`+0xC0`) & marker (`+0xC4`) (`973` bytes code, `8,695` host checks).

---

### 13.23 The v1.8.51 SEC2 Falcon Hardware Diagnostics & Deterministic Reset Cycle in 32-Bit Flat Mode

1. **Diagnosis (`0xBADF5620`):** `+0xC0` read `0xBADF5620` (`SYS_PRI_ERROR_CODE` — SEC2 still reset/clock-gated/scrubbing).
2. **Telemetry Expansion (`+0xC0..+0xD0`):** Captures `PMC_ENABLE` (`0x00000200`), `SEC2_RESET` (`0x008403C0`), `SEC2_HWCFG2` (`0x008400F4`), `FALCON2_BCR` (`0x00841668`), and post-reset `CPUCTL` (`+0xD0`).
3. **RM-Exact Falcon Reset Cycle:** Assert bit 0 on `0x008403C0`, 10 dummy reads, release bit 0, 10 dummy reads, bounded scrub poll on `0x008400F4` bit 12 == 0, and write Chip ID to `0x00840084` (`979` bytes, `8,697` host checks).

---

### 13.24 The v1.8.52 SEC2 Falcon BCR Mode Switch & Boot-ROM Unmask in 32-Bit Flat Mode

1. **Hardware Root Cause from `v1.8.51` (`kdX64.exe -kl`):**
   ```text
   +0xC0: 40000000 (PMC_ENABLE, BAR0 + 0x00000200) -> Device Enable active
   +0xC4: 00000000 (SEC2_RESET, BAR0 + 0x008403C0) -> Engine reset released
   +0xC8: 000067B7 (SEC2_HWCFG2, BAR0 + 0x008400F4) -> Bit 12 = 0 (scrub idle), Bit 10 = 1 (BCR required)
   +0xCC: 00000110 (FALCON2_BCR, BAR0 + 0x00841668) -> Bit 4 set (Boot-ROM mode active!)
   +0xD0: BADF5620 (SEC2_CPUCTL, BAR0 + 0x00840100) -> SYS_PRI_ERROR_CODE
   ```
   Bit 4 (`0x10`) in `FALCON2_BCR` traps the RISC-V core in Boot-ROM mode and blocks PRI CPU register reads with `0xBADF5620`.
2. **RM BCR Mode Switch (`0x00841668 = 0`, poll `& 0x11 == 1`):** Clears Boot-ROM mode deterministically (`50,000` iter bound), records `+0xD4` (`FALCON2_BCR_POST`), and unlocks `CPUCTL` (`1,016` bytes code, `8,700` checks).

---

### 13.25 The v1.8.53 SEC2 FBIF & Booter DMA Handshake & Falcon Execution

1. **Breakthrough Confirmed (`kdX64.exe -kl`):** `+0xD4` transitioned `0x00000110 -> 0x00000001`, `+0xD0` (`SEC2_CPUCTL_Post`) became **`0x00000010`** (`0xBADF5620` gone completely!).
2. **Expanded Envelope:** Relocated `RM_IDTR`/`PM_GDTR`/`GDT` to `+0x0600..0x0637` past telemetry (`0x0500..0x05BF`), expanding code envelope from 1024 to 1280 bytes (`1,115` bytes used, `8,709` host checks).

---

### 13.26 The v1.8.54 AD102 Chunked 256-Byte SEC2 DMA (IMEM/DMEM), Falcon2 Registers & Mailbox Booter Execution

Completed chunked 256-byte RISC-V SEC2 DMA inside the 32-bit trampoline:
1. **Finding from `v1.8.53` (`RUN0070.TXT`):** Single legacy `0x110/0x118` writes left `+0xD8 = 0` because AD102 Falcon 2 requires 256-byte chunked IMEM/DMEM DMA plus Falcon2 registers and `MAILBOX0`.
2. **Chunked DMA Engine (`src/s3_facs.c`):**
   - FBIF setup (`0x00840624 |= 0x80`, `0x0084010C = 0`, `0x00840600 = ( & ~7) | 5`, `0x00840110 = booter_dma >> 8`, `0x00840128 = 0`).
   - IMEM Transfer: 125 chunks (32,000 bytes microcode from offset `256`, `cmd = 0x0614`).
   - DMEM Transfer: 96 chunks (24,576 bytes data from offset `32,256`, `cmd = 0x0600`).
3. **Falcon2 Config & Mailbox (`0x00840104 = 256`, `0x00841210 = 16`, `0x0084119C = 1`, `0x00841198 = 3`, `0x00841180 = 1`, `MAILBOX0 = meta_dma`, `CPUCTL = 2`):** Polls `0x67b00001` (`GU_AD102_MARKER`) or halt bit, writes `SS0`/`SS1`, and stays at `1,275` bytes (`< 1,280` bytes limit; `8,714` checks).

---

### 13.28 The v1.8.56 Falcon DMA Base-Reload, Completion Poll & `meta_dma` Guard Hardening

1. **DMEM Base Reload & Dual Completion Polls (`src/s3_facs.c`):** Reloads `0x00840110 = (booter_dma + 32256) >> 8` for offset `0` in DMEM pass and enforces DMA completion polling (`(0x00840118 & 2) == 2`) after both IMEM and DMEM transfers.
2. **Polling Guard:** Ignores stale reset Halt bit while `MAILBOX0 == meta_dma` (`1,272` bytes code, `8,714` host checks).

---

### 13.29 The v1.8.57 Booter Container Header Unpacking & Dynamic Fuse Signature Patching in ACPI NVS

1. **72-Byte Booter Container Root Cause (`booter_load_ad102.bin`):** `unlock_610.c` unpacks the executable image past its 72-byte `BTL1` (`0x314C5442`) header (`image_size = 56,832`) and patches the GPU fuse signature at `patch_loc = 32,272`. Prior S3 prep copied the raw container, shifting IMEM/DMEM DMA by 72 bytes and leaving RISC-V trapped at Boot-ROM (`0x00841380 = 0x00080000`).
2. **S3 Prepare Fix (`src/s3_resume.c`):** Validates `GU_BOOTER_MAGIC`, extracts `data + 72` (`56,832` bytes) to `nvs_base + 0x01000`, patches `Gu.fuse_version` via `gpu_unlock_booter_patch()`, and sets `ctx->booter_size = 56,832` (`8,721` host checks).

---

### 13.31 The v1.8.58 1:1 SEC2 Engine Reset Cycle, 5-Stage PCIe Teardown & Wake Crash-Dump Forensics

1. **1:1 `hold_sec2_reset()` Harmonization (`src/s3_facs.c` vs. `src/vendor/unlock_610.c:1614-1674`):**
   - SEC2 must exit reset with `RESET_FALSE` (`SEC2_BASE + 0x3c0` bit 0 = 0); leaving `RESET_TRUE` causes subsequent host reads to return `FECS_PRI_RESET` (`0xbadf12` in bits 31:8), stalling driver scrub waits indefinitely. `0x00841668` (`FALCON2_BCR`) is strictly pre-bootrom only (`falcon_reset()`) and is never re-written in post-unlock cleanup.
   - Stack-free `.sec2_reset_cycle` (`jmp ebp`): (1) `0x008403C0 |= 1`, (2) 10 dummy reads, (3) bounded poll `& 1 == 1` (`1000 us`), (4) `0x008403C0 &= ~1`, (5) 10 dummy reads, (6) bounded poll `& 1 == 0` (`1000 us`), (7) bounded poll `0x008400F4` bit 12 (`0x1000`) == 0 (`1000000 us`). Invoked both pre-booter and post-selector write.
2. **Crash-Dump Forensics (`C:\Windows\MEMORY.DMP`):**
   - `BugCheck 0x0000007E` (`SYSTEM_THREAD_EXCEPTION_NOT_HANDLED`), `P1 = 0xFFFFFFFF80000003` (`STATUS_BREAKPOINT`), `P2 = nvlddmkm.sys + 0x25BF4DE` (driver `621.14 / 32.0.16.2114`) firing fail-fast `int 3`.
   - Root cause: discrete desktop GPUs reside in `D3cold` across S3 wake (onboard VRAM unpowered until `nvlddmkm.sys` devinit); if Root Port bridge routing stays disabled or SEC2 scrub is incomplete, the driver triggers fail-fast `int 3` (`black screen`).
3. **5-Stage PCIe Teardown & Telemetry Bounds (`src/s3_facs.c`):**
   - Reverse restore sequence: Stage 1 GPU Command (`0x802D0004`), Stage 2 GPU BAR0 (`0x802D0010`), Stage 3 Root Port Memory Base/Limit (`0x80001920`), Stage 4 Root Port Command (`0x80001904`), Stage 5 Root Port Sec/Sub Bus (`0x80001918`).
   - Telemetry copy (`rep movsd` of 24 DWORDs = 96 bytes to `+0x0580..+0x05E0`) stays asserted strictly below `RM_IDTR` (`+0x0600`) (`1,277` bytes code `< 1,280`; `8,720` host checks).

---

### 13.32 The v1.8.59 True PCIe FLR, Preserved Bridge Bus Routing & 2 KB Code Envelope

1. **Remaining S3-Wake Black Screen Root Causes Fixed:**
   - **Windows Confirmed Alive:** Kernel ran cleanly without `BugCheck 0x7E`, proving `v1.8.58` `hold_sec2_reset()` cured the driver crash.
   - **Removed Stage 5 Bus Zeroing:** `v1.8.58` Stage 5 wrote `0x00000000` back to Root Port `0:3:1` offset `0x18` (`0x80001918`), cutting bus `0x2D` off from Windows. Removing Stage 5 preserves `0x002D2D00` (`Pri=0, Sec=0x2D, Sub=0x2D`) active through the 4-stage teardown (`0x802D0004`, `0x802D0010`, `0x80001920`, `0x80001904`).
   - **Pre-Existing `WPR2` Lockout (`src/vendor/unlock_610.c:1835-1840`):** `kgspIsWpr2Up_TU102` rejects cold-D3cold resume if `(hi >> 4)` is non-zero (`"post-FLR WPR2 remains enabled ... stock driver requires HI.VAL=0"`, returning `-EBUSY`).
2. **8-Step True PCIe Function-Level Reset (`src/vendor/unlock_610.c:1750-1860`):**
   Immediately after `SS0`/`SS1` writes: (a) clear Bus Master `0x802D0004 &= ~0x04`, (b) assert FLR bit 15 (`0x8000`) at `Gu.pcie_cap + 0x08` (`0x802D0080`), (c) ~120 ms stall via `120,000` port-`0x80` reads, (d) poll `0x802D0000 == 0x268410DE` (`50,000` iters), (e) restore `BAR0 = 0xFB000000` & `Cmd = 0x06` (`MSE | BME`), (f) poll `[ebx] == 0x192000A1` (`50,000` iters), (g) run stack-free `.sec2_sub_start`, (h) log post-FLR `WPR2_HI` (`+0xE0` == `0x00000000`), `SS0` (`+0xE4`), `SS1` (`+0xE8`), and `PLM` (`+0xEC`).
3. **2048-Byte Code Envelope Map (`< 0x0800`):**
   - `0x0000..0x07FF`: Executable code (`1,424` bytes used = `0x0590`); `0x0800..0x087F`: Data/checkpoints; `0x0880..0x08EF`: Low FACS mirror (28 DWORDs = 112 bytes, compile/runtime asserted via `GU_TRAMP_REAL_FACS_MIRROR_OFF + 112 <= GU_TRAMP_RM_IDTR_OFF`); `0x0900..0x0905` `RM_IDTR`; `0x0908..0x090D` `PM_GDTR`; `0x0910..0x093F` GDT (`8,729` host checks).

---

### 13.33 The v1.8.60 Radix Table & GSP Firmware Retention in `EfiReservedMemoryType` Across S3 Sleep

1. **Booter `0x91` Root Cause (`!dd d81a3000 L10`):** `EfiBootServicesData` radix tables were reclaimed and zeroed by Windows after `ExitBootServices()`, causing SEC2 Booter `RADIX_TABLE_INVALID` / `PTE_LOOKUP_FAILED` (`0x00000091`) on S3 wake.
2. **Strict `EfiReservedMemoryType` Allocation (NEVER `EfiACPIMemoryNVS`):** Allocates the ~84 MB GSP firmware image (`0x05053000` bytes) + 41 radix pages (`20,604` pages = `84,393,984` bytes total) in `EfiReservedMemoryType` (`< 4 GB`), with `GuDmaAllocate()` falling back to `gBS->AllocatePages(AllocateMaxAddress, EfiReservedMemoryType, 0xFFFFFFFFULL)` when `PciIo->AllocateBuffer` restricts memory types. Using `EfiACPIMemoryNVS` for 85 MB would overflow `nt!HalpSaveNvsArea` during sleep/hibernate; `free_coherent()` / `GuDmaFree()` preserve allocations when `Gu.s3_persist_armed` is set (`wpr_meta` `0xdc642000` pointers: `radix_dma +0x10`, `boot_dma +0x20`, `signature_dma +0x48`; `8,743` host checks).

---

### 13.34 The v1.8.61 Contiguous Reserved Memory Arena & Clean DMA Unmapping (`DMA_live = 0`)

1. **Fixing `StartImage` Failure (`DMA_live = 20612`):** Splitting 20,604 single allocations fragmented UEFI Memory Map and left active DMA mappings blocking `bootmgfw.efi` (`PciBusDxe` UEFI Spec 13.4.2).
2. **Single-Descriptor 82 MB Arena (`GuS3AllocateArena()`):** Allocates 1 contiguous `21,000`-page `EfiReservedMemoryType` block (`< 4 GB`, +1 UEFI memory descriptor total), sub-allocates all GSP/radix entries linearly, and unmaps every `PciIo->Map()` handle in `GuDmaFree()` so `DMA_live = 0` strictly before OS handoff (`8,749` checks).

---

### 13.35 The v1.8.62 `EfiRuntimeServicesData` Telemetry Visibility & Dynamic Prior-Wake Scan

Switched `TelemetryPage` back to `EfiRuntimeServicesData` below `0xDADD9000` (so `kd.exe -kl` maps it via `SetVirtualAddressMap()` while keeping the 82 MB arena in `EfiReservedMemoryType`), plus added a 512 KB downward prior-wake scan (`0xDADD9000..0xDAB00000`) (`8,749` host checks).

---

### 13.36 The v1.8.63 Pre-Booter MMIO Diagnostic Snapshot

Added non-invasive 6-register pre-booter telemetry (`+0xF0..+0x104`: `WPR2_LO`, `WPR2_HI`, `0x00100ce0`, `0x00118234`, `0x001100f4`, `0x00110100`; `1,490` bytes trampoline, `8,755` host checks).

### 13.37 The v1.8.64 GSP FWSEC-FRTS WPR2 Partitioning in the S3 Trampoline

Added full 7-stage GSP (`0x00110000`) FWSEC-FRTS sequence ahead of SEC2 using persistent `Gu.s3_fwsec_dma` (`64 KB`, `EfiReservedMemoryType`, `DMA_live = 0`) + post-FWSEC telemetry (`+0x108..+0x118`; `1,954` bytes, `8,767` checks).

### 13.38 The v1.8.65 Consolidation of All 6 GPU DMA Buffers into the Arena

Consolidated all 6 DMA structures (`20,662` of `21,000` pages) into the single reserved descriptor (`DMA_live = 0`, zero ACPI-NVS image copies, untouched `Gu.s3_meta_cpu`/`Gu.s3_meta_dma`), adding Mailbox 1 (`+0x11C`) (`1,965` bytes, Test `[10]`, `8,778` checks).

### 13.39 The v1.8.66 Port-`0x80` GSP Halt Gate & `0x0A00` Envelope

Added port-`0x80`-paced `gsp_halt_poll` (`1,000,000` iterations on `0x00110100 & 0x10`), expanded code envelope to `0x0A00` (`2,560` bytes; data `0x0A00..0x0AEF`, `GDT/IDTR` `0x0B00..0x0B37`), and added `+0x120..+0x148` snapshots (`2,098` bytes, `8,791` checks).

### 13.40 The v1.8.67 Port-`0x80` SEC2 Poll, `[meta_dma]` Probe & Dual-S3 Verification

Added up to `6,000,000` port-`0x80` iterations on SEC2 Booter (`0x67b00001`), `100,000`-iter post-marker halt poll, and `[meta_dma]` probe (`+0x14C`, `2,140` bytes). Verified live across two consecutive S3 sleep/wake cycles on RTX 4090 (Windows 10, driver `621.14`: `290.51` TFLOPS FP16 / `291.99` TFLOPS BF16 `4096x4096`; `8,795` checks).

### 13.41 The v1.9.0 Universal-S3 Phase 1: Dynamic Bridges & VBIOS Geometry

Added dynamic upstream PCIe bridge path discovery (`GuDiscoverUpstreamBridgeChain()`, `GU_S3_MAX_BRIDGES = 4`, dynamic 16 MB memory windows, `GU_S3_RESUME_CONTEXT` `version = 2`, `216` bytes), dynamic Ada FWSEC/SEC2 VBIOS geometries (`2,281 / 2,560` bytes), pre-FWSEC GFW boot/VRAM gate, strict `< 0x000A0000` allocation, and S0ix/`XFirmwareWakingVector` preflight warnings (`9,782` checks incl. Test `[11]`).

### 13.42 The v1.9.1 `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` Path & Riot Vanguard Guide

Switched `GuDiscoverUpstreamBridgeChain()` to walk `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` as primary path (catching root ports without `PciIo` handles like AMI Aptio V `0:3:1`), corrected `EFI_PCI_IO_PROTOCOL_GUID` fallback, removed hardcoded `0:3:1` / bus-45 fallbacks in favor of clean `EFI_NOT_FOUND` abort (`9,798` checks), and documented verified Riot Vanguard usage via `[I]` + `bootmgfw.efi`.

### 13.43 The v1.9.2 Plan-C S3 Activation in `AdaUnlockDxe.efi` (`ReadyToBoot` + `ExitBootServices`)

Deferred Plan-C `ConfigurationTable` + `ExitBootServices` hook activation in `src/dxe_main.c` (`AdaUnlockDriverEntryPoint()`) from early BDS to `ReadyToBoot` via `AdaUnlockOnPlanCReadyToBoot()` (`GuAcpiInstallEbsHook()` + `GuAcpiApplyShadowConfigTable()`), keeping early BDS/SMM on `RealRSDP` (`test_dxe_main` passing).

### 13.44 The v1.9.3 `gBS->StartImage` Guard (`EfiLoaderCode`) & Log Append

Closed the gap observed in `RUN0099.TXT` (where AMI BDS reset `ConfigurationTable` back to `RealRSDP` between `ReadyToBoot` and `bootmgfw.efi`): `AdaUnlockInstallStartImageHook()` wraps `BootServices->StartImage` (recomputing `Hdr.CRC32`) to re-apply Plan C deterministically for `EfiLoaderCode` OS loaders (`bootmgfw.efi -> winload.efi` nested depth tracking) while preserving `RealRSDP` for early drivers, and `GuBootAppendLog()` records pointers into `RUNxxxx.TXT` (`test_dxe_main` passing).

### 13.45 The v1.9.4 Live ACPI Shadow Refresh `GuAcpiRefreshShadowChain()` Before OS Boot

Fixed the early-kernel BSOD in `v1.9.3` (`RUN0100.TXT`) caused by late AMI BDS updates to `RealXSDT` (`0xee -> 0x13`) and `RealFADT` (`0x77 -> 0x7a`) after `Driver####` ran: `GuAcpiRefreshShadowChain()` clones `ShadowFADT`, `ShadowXSDT`, and `ShadowRSDP` fresh from live post-BDS tables inside `StartImage(EfiLoaderCode)` and re-arms `RealFACS->FirmwareWakingVector`. Live-verified in `RUN0105.TXT` (`FirmwareCtrl=0xDC637400`, `Confirm-SecureBootUEFI: True`, *League of Legends* + Riot Vanguard across ~9 h S3 sleep, `247.43` TFLOPS post-wake).

### 13.46 The v1.9.5 / v1.9.6 Stickless `[I]` Multi-Volume, Recursive Directories & `1 MiB` Copy

`CollectInternalInstallCandidates()` (`src/driver_nvram.c`) selects internal FAT32 targets by actual free bytes via `EFI_FILE_SYSTEM_INFO` (`Primary ESP` -> `GPU_UNLOCK`/`UNLOCK_ESP` -> small FAT32 `<= 2 GiB`). `OpenOrCreateDirRecursive()` walks subdirectories step-by-step for UEFI `FatDxe` compatibility on fresh partitions, `CopyFileBetweenVolumes()` streams `1 MiB` chunks with partial rollback cleanup, and `tools/Create-Unlock-Partition.ps1 -Hidden` formats cleanly via `Format-Volume -Partition` with `NoDefaultDriveLetter = True`. Live-verified 100% USB-free on RTX 4090 (`RUN0110.TXT` on hidden `512 MB` `GPU_UNLOCK`: `226.64` TFLOPS stickless reboot, `234.19` TFLOPS / `768.22 GB/s` after stickless S3 sleep/wake, `Confirm-SecureBootUEFI: True`, Riot Vanguard `vgk` active).

### 13.47 The v2.0.0 Cockpit UX, Live `S3 ARMED` Status, Power-Limit Slider & Root Consolidation

1. **Live `S3 ARMED` Status Indicator (`tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/quick_check.py`):** Combines `powrprof.dll!GetPwrCapabilities()` (`SystemS3`), live ACPI FADT (`FirmwareCtrl` & `Flags` Bit 21 `S0ix`), and current-boot `RUN*.TXT` logs (`ARMED`, `S0IX_WARN`, `UNVERIFIED`, `NOT_ARMED`).
2. **Stepless 1-W Power-Limit Slider, UAC Elevation & S3-Wake Re-Apply:** `get_power_limit_info()` / `set_power_limit()` provide 1-W steps over `[min_w, max_w]` with `Eco (~78%)`/`Stock`/`Max` markers, direct `ShellExecuteExW` UAC elevation (`_pl_busy` thread guard), readback verification, optional S3-wake re-apply (`UniversalGpuUnlock_ReapplyPL` / `--reapply-pl`), and 1-click *Gaming/Quiet* + *AI/Compute* profiles.
3. **Baseline Comparison & Pre-Flight Audits:** Persistent local benchmark baseline delta readout (`vs. Baseline`); automatic **BitLocker (`C:`)**, **Secure Boot**, **ESP size**, and **ACPI S3 vs S0ix** pre-flight audits in `tools/Setup-AdaUnlock.ps1`.
4. **Root Cleanup & Archival:** Reduced root to `Setup.bat`, `Launch-Dashboard.bat`, and `Check-GPU-Unlock.bat`; moved helper utilities into `tools/`; archived `v1.5–v1.7.9` history into `docs/CHANGELOG_ARCHIVE.md`; added `docs/images/dashboard-v2.0.0.png`, `.gitattributes`, and `src/Build-Release-Zip.ps1`.

### 13.48 Hardening in `v2.0.0`: External-Load Guard (`refs #22`), FMLA Diagnostics & UEFI/S3/S4 Audit

1. **External-Load Detection & `FMLA32/FMLA16` Ratio (`tools/gu_system_info.py`, `tools/quick_check.py`, `tools/gpu_dashboard.py` — `refs #22`):**
   - `get_gpu_utilization()` checks `nvidia-smi` (`utilization.gpu`, `utilization.memory`) ahead of the benchmark. Under `> 15%` external GPU load, CLI and Dashboard warn explicitly instead of raising false `STOCK RATE-LIMITER ACTIVE` alarms (confirmed in `#22` on RTX 3060 Ti `10DE:2489` / MSI PRO Z790-A WIFI DDR4: idle `+104.4%` from `29.95` to `61.23 TFLOPS` FP16 / `61.97 TFLOPS` BF16; under `74%` Topaz Video AI load `BF16` remained unthrottled at `60.19 TFLOPS`).
   - `measure_fmla_ratio()` compares `FP16` with `allow_fp16_reduced_precision_reduction = True` vs `False` (`try...finally` restored). On Ampere (`sm_80`/`sm_86`), unlocked `FMLA32/FMLA16` sits near `~1.00x` vs `~0.50x` clamped; on Ada (`sm_89`, e.g. RTX 4090 `~0.56–0.63x`) and Turing (`sm_75`), `< 0.7x` under `False` reflects architecture behavior natively, handled properly by `classify_unlock_status()`.
2. **UEFI, OVMF & S4 Hibernate Audit (`src/gpu_discovery.c`, `src/unlock_release.c`, `src/s3_facs.c`, `src/s3_resume.c`):**
   - **OEM Zeroed Root Port Bus (`0xFFFF` Empty Slot):** `GuSlotRevive()` handles previously identified `0xFFFF` slots while `GuLogZeroedRootPortHint()` logs unintrusive read-only diagnostics on `discovered == 0` when OEM firmware zeroes bridge offset `0x18` (`sec=0/sub=0`) before discovery.
   - **Proxmox / OVMF (`virtio-fs`):** `GuReconnectDisplayAfterUnlock()` and `ConnectChildGopHandles()` (`src/unlock_release.c`) never blindly call `ConnectController` across `AllHandles`, targeting only isolated GPU/child/console handles.
   - **S4 Hibernate & Pre-Boot ReBAR Safety:** `src/s3_facs.c` and `src/s3_resume.c` enforce a pure SS0/SS1 unlock without mutating pre-boot ReBAR BAR1 registers (`0x610`/`0xBC0`) or forcing `ConnectController` during S3/S4 resume (preventing `Kernel-Power 41` hangs and TDR reboots).
3. **Final `v2.0.0` Hardware Acceptance (2026-11-25, Stickless `GPU_UNLOCK` + S3 + Riot Vanguard):**
   - Verified on stickless reboot (`USB_DRIVES_MOUNTED = 0`, `Confirm-SecureBootUEFI: True`, `FirmwareCtrl = 0xDC637400`, `vgk` Running + `vgtray`, **`224.52 TFLOPS`** `FP16`, `FMLA32/FMLA16 = 0.59x`, `S3 ARMED (ShadowFACS in FADT)`) and subsequent S3 sleep/wake (`vgk`, `vgtray`, `Riot Client`, `Confirm-SecureBootUEFI: True`, `ShadowFACS = 0xDC637400`, **`221.19 TFLOPS`** with live `16%` external-load notice, `4.12x` CUDA ratio, `FMLA32/FMLA16 = 0.64x`, `[OK] FULLY UNLOCKED!`).
4. **Desktop RTX 4060 Ti (`AD106`) Device IDs (`src/gpu_device_ids.h`, `refs #21`):**
   - Added desktop PCI IDs `0x2803` (8GB), `0x2805` (16GB), and `0x2807` alongside `0x2860` (Mobile) in `v2.0.0` (and temporary `test/v1.8.32-4060ti` patch). `#21` was closed as completed after 3 days without user response (external hardware `RUN*.TXT` / benchmark confirmation remains pending).

### 13.49 VeraCrypt DCS & Small EFI Chainloader PE32+ Validation (`v2.1.0`, `refs #23`)

- **Root Cause (`EFI_COMPROMISED_DATA` / `0x8000000000000021` at `stage-windows-image`):** Systems protected by VeraCrypt UEFI Full System Encryption replace `\EFI\Microsoft\Boot\bootmgfw.efi` with `DcsBoot.efi` (`~24,088` bytes) and back up the original Microsoft Boot Manager to `bootmgfw_ms.vc`. Previously, `ReadWindowsBinary()` (`src/boot_io.c`) passed a hardcoded `65536`-byte (`64 KiB`) floor to `ReadFileData()`, rejecting valid compact chainloaders before the boot menu opened.
- **Strict Structural Fix (`ValidateWindowsPeImage()`):** Lowered the minimum file bound in `ReadWindowsBinary()` to `4096` bytes (`4 KiB`) and replaced the `MZ`-only check with full bounds-checked little-endian PE32+ validation (`e_lfanew >= 0x40`, `"PE\0\0"`, `Machine == 0x8664`, `SizeOfOptionalHeader >= 72`, `Magic == 0x020B`, `Subsystem == 10` `EFI_APPLICATION`), keeping `bootmgfw.efi` (`DcsBoot.efi`) as the staged OS loader so VeraCrypt pre-boot authentication runs normally prior to `bootmgfw_ms.vc`. Verified via host unit tests in `tests/test_boot_select.c`.
- **Hardware Verification (`@V85Sf` in `#23`, closed `COMPLETED`):** Confirmed on VeraCrypt `1.25.9` UEFI system encryption with Dual-GPU **GTX 1660 SUPER (`0x21c4`, intentionally skipped) + RTX 3060 Ti (`0x2489`)** on `v2.1.0` + `v2.1.0-multigpu-bench-patch.zip` (`Check-GPU-Unlock.bat` measured **60.95 TFLOPS FP16**, `FMLA32` **61.30 TFLOPS / `1.01x`**, **69.34 TFLOPS BF16**, **31.95 TFLOPS TF32**, **10.13 TFLOPS FP32**, `Resizable BAR: 8192 MiB`, and `S3 ARMED` `ShadowFACS 0xCA7AF400` surviving sleep/wake). Also resolved the secondary-GPU CUDA `Event.record(stream)` timing bug (`benchmark_gemm()` in `tools/gu_system_info.py`) and added clean `NO_TENSOR_CORES` (`GTX 16xx`) handling.

### 13.50 Stickless `[I]` Early-BDS Console Preflight & `ReadyToBoot` Fallback Fix (`v2.1.0`, `refs #24`)

- **Root Cause (`STOP at stage=preflight status=0x8000000000000003` in `AdaUnlockDxe.efi` while USB `BOOTX64.EFI` worked):**
  1. During early `Driver####` dispatch before BDS finishes `ConSplitter` / USB keyboard connection (e.g. Gigabyte B760M D2H with Fast Boot), `t->ConIn`, `t->ConsoleInHandle`, or `t->StandardErrorHandle` can be `NULL` or distinct from `t->ConsoleOutHandle`. `GuUnlockPreflight()` (`src/unlock_release.c`) silently rejected non-unified handles or missing `ConIn` with `EFI_UNSUPPORTED` (`0x8000000000000003`) before any GPU/GOP diagnostic ran.
  2. Furthermore, the early-BDS failure left `ATTEMPT.FLG` on the ESP (`dxe_main.c` only cleared it after success/safeguard trigger, even when `mutated == 0`) and `GuBootClose()` kept `Table` non-`NULL` while zeroing `Root`/`Log`, causing `GuBootOpen()` to return `EFI_ALREADY_STARTED` with `Root == NULL` when the `ReadyToBoot` fallback fired (`GuBootLoadAssets()` failed silently with `EFI_NOT_READY`).
- **Fix & Tests (`src/unlock_release.c`, `src/dxe_main.c`, `src/boot_io.c`, `src/app.c`):**
  1. `GuUnlockPreflight()` and `Alive()` allow optional or split console handles (`ConsoleOutHandle`, `ConsoleInHandle`, `StandardErrorHandle`) while continuing to verify integrity of every populated handle/protocol, routing `InputGuid` checks via `ConsoleHost()`, explicitly logging all refusal reasons, and cleanly deferring if `ConsoleOutHandle` directly aliases `Plan.gop` without `ConSplitter`.
  2. Both `dxe_main.c` and `app.c` clear `ATTEMPT.FLG` immediately when preflight refuses without touching hardware (`!mutated && !started && !retained`); `GuBootOpen()` checks `if (Table && Root)` and `GuBootLoadAssets()` frees any stale asset buffer before reloading so `ReadyToBoot` retries cleanly in the same boot.
  3. Verified in `tests/test_multi_gpu_second_preflight.c` (no-`ConIn`, all-`NULL`, split handles, invalid `ConIn` vtable, GOP-alias deferral) and `tests/test_dxe_main.c` (pre-mutation refusal clearing `ATTEMPT.FLG` followed by `ReadyToBoot` Plan-C completion).
  4. **Hardware Verification (`@henry-richard7` in `#24`, closed `COMPLETED`):** Gigabyte GeForce RTX 3060 12GB (`10DE:2504`) on Gigabyte B760M D2H (Rev. 1.0, ReBAR `16384 MB` active, PCIe Gen4 x16) measured **24.2 ➔ 47.0 TFLOPS** (**+94.2%**) in USB mode (`BOOTX64.EFI`, `RUN0003.TXT`); Stickless `[I]` confirmed working with `test/v2.0.0-dxe-preflight` (`AdaUnlockDxe.efi` `RUN0001.TXT`: `Preflight console: non-unified handles (out=0x33340e98/... in=0/0 ...)`, `SS0=0x88888888`, `SS1=0x8`, Tier-2 `ShadowFACS` Plan C + `StartImage` `patched=2`).

### 13.51 Automatic UEFI Log Rotation (Max 50 Logs) & Hidden-Volume Log Access (`v2.1.0`)

- **UEFI Log Rotation (`src/boot_io.c`, `tests/test_boot_select.c`):** Replaced the `1..9999` linear `Open` loop inside `GuBootOpen()` with `OpenRotatedRunLog()` (`GU_MAX_RUN_LOGS = 50`). It scans `\GPU-UNLOCK` (`\AD102-UNLOCK`) via `dir->Read()`, prunes older `RUN*.TXT` files whenever 50 or more exist (multi-round batch pruning up to 64 files/round, preserving `ATTEMPT.FLG` and unrelated files), handles `9999 -> 1` wraparound cleanly via `RunLogOrderKey()`, and falls back to bounded linear probing only if `dir->Read()` is unavailable. This caps ESP usage at `< 1 MB` even on `100 MB` Turing ESPs and prevents boot slowdown after hundreds of boots. Verified via 4 mock filesystem rotation tests in `tests/test_boot_select.c`.
- **Hidden-Volume Log Discovery & 1-Click Export (`tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/Export-Boot-Log.ps1`, `Setup.bat [5]`):** Added Win32 `FindFirstVolumeW` / `GetVolumeInformationW` enumeration (`_enumerate_hidden_fat32_roots()`, 64-bit `wintypes.HANDLE` safe + `SEM_FAILCRITICALERRORS`) so both `gpu_dashboard.py` and `quick_check.py` read live `RUN*.TXT` files from unmounted `GPU_UNLOCK` / `UNLOCK_ESP` partitions without drive letters or UAC. Added **`Export Boot Log`** in the Dashboard and **`Setup.bat [5]`** (`tools/Export-Boot-Log.ps1`), copying the newest logs to `Boot-Logs\` (with UAC + `mountvol` cleanup fallback for ACL-protected Windows ESPs) and selecting the newest log in Windows Explorer.

### 13.52 Non-Identity `PciIo->Map()` S3 Arena Pointer Conversion (`v2.1.0`, `refs #25`)

- **Root Cause (`MSI MPG X670E Carbon WIFI` + RTX 4090 S3 Sleep Re-Lock despite `ShadowFACS` Armed):**
  - On UEFI platforms with `IoMmuDxe` / Pre-Boot DMA Protection enabled, `Gu.pci->Map(..., EfiPciIoOperationBusMasterCommonBuffer, ...)` remaps the `21,000`-page `<4 GB` `EfiReservedMemoryType` S3 arena (`Gu.s3_arena_phys`, e.g., `0x8c0f8000`) to temporary DXE IOVAs (e.g., `0x00204000..0x052bc000`).
  - While cold-boot unlock succeeds using those active IOVAs, `free_coherent()` unmaps every DMA mapping via `Gu.pci->Unmap()` before Windows handoff (`DMA_live = 0`). After `Unmap()` and S3 sleep/wake, the unmapped IOVAs stored in `Gu.s3_*_dma`, `Gu.s3_meta_cpu`, and every entry of the 3-level GSP radix page table no longer match physical DRAM addresses.
  - Additionally, `GuDmaAllocate()` (`src/port.c`) logged `WARNING: PciIo->Map non-identity mapping` on every arena allocation (`20,612` repetitive log lines).
- **Fix & Verification (`src/port.h`, `src/port.c`, `src/vendor/unlock_610.c`, `tests/test_s3_non_identity.c`):**
  1. Added `s3_arena_non_identity` and `s3_arena_non_identity_count` in `GU_PLATFORM`, logging the non-identity warning once per unlock transaction instead of `20,612` times.
  2. Extracted shared helpers `pack_radix_tables(work, use_cpu_phys)` and `pack_wpr_meta(work, dest, use_cpu_phys)` in `src/vendor/unlock_610.c` and preserved the allocation-time IOVA in `work->s3_meta_dma` so `free_coherent()` continues unmapping all `GU_DMA` handles cleanly.
  3. Added `s3_repack_arena_physical(work)` right after FLR quiescence (`work->quiesced`) and before `unlock_transaction_unwind(work)`: when `Gu.s3_arena_non_identity` is set, it validates every `<4 GB` `.cpu` buffer pointer (`<= 0xFFFFFFFF`), repacks all radix table pages (`work->pages[0..table_pages-1]`), updates `Gu.s3_meta_cpu` / `Gu.wpr_meta`, and converts `Gu.s3_fwsec_dma`, `Gu.s3_booter_dma`, `Gu.s3_v67_dma`, `Gu.s3_boot_dma`, `Gu.s3_meta_dma`, and `Gu.s3_radix_dma` to CPU-physical DRAM addresses.
  4. Verified cleanly in host unit suite `tests/test_s3_non_identity.c` (covering identity `dma == cpu`, synthetic IOMMU non-identity `0x204000..`, `>4 GB` bounds rejection `-ERANGE`, 3-level radix repacking, WPR metadata repack, single-warning deduplication, and `free_coherent()` unmap parity).
  5. **Hardware Verification (`@Lizardon1024` in `#25`, closed `COMPLETED`):** Confirmed on MSI MPG X670E Carbon WIFI (Ryzen 7 7800X3D iGPU, RTX 4090 `10DE:2684`, `255.0 TFLOPS`) with `test/v2.0.0-x670e-s3`: `[P]` unlock now survives ACPI S3 sleep/wake cleanly without needing to disable BIOS `IOMMU` (disabling BIOS `IOMMU` / `Pre-Boot DMA Protection` remains an optional fallback on boards whose PEI firmware also blocks physical wake DMA).

### 13.53 Ada (RTX 4090) Efficiency Sweetspot — Clock-Capping vs. Power Limiting

Controlled `25`-run measurements on an unlocked RTX 4090 (MiniMax-H3 Video DiT, `1184×896`, `INT8` UNet & Video VAE, `975 mV` undervolt curve, `+600 MHz` memory OC unless stated) explain why Ada workstation silicon such as the RTX 6000 Ada runs near `300 W` and why a fixed SM clock cap (`nvidia-smi -lgc`) outperforms raw power-limit throttling (`nvidia-smi -pl`):

1. **V/F Efficiency Cliff Above `~2,445 MHz` (`5.0s` / `125`-Frame & `10.1s` / `242`-Frame Sweeps):**
   - Above `~2,450 MHz`, dense AI sampling gains only `+1.4–3.1%` runtime (`396.35 s` at `2,450 MHz` vs. `384.38 s` at `450 W` full boost) while demanding `+40–60 W` extra board power (`370.8 W` vs. `411.4 W` overall average).
   - Pure `-pl` throttling (`315 W` / `70%`) keeps tripping `SW Power Cap`, causing the SM clock to oscillate between `1,965` and `2,775 MHz` (`2,108 MHz` average on `10.1s` renders, `462.48 s`, `39.44 Wh`). Below `65%` PL (`270 W`), total Wh/video rises again (`12.91 Wh` vs. `12.73 Wh` at `293 W` on `5.0s` renders) because VRAM and system idle overhead stay active for `+15 s` longer.
   - Locking SM clocks via **`nvidia-smi -lgc 210,2300`** with open `450 W` PL eliminates clock oscillation (`2,295 MHz` steady), completing the `242`-frame render **34.6 seconds faster** (`427.89 s` vs. `462.48 s`) while consuming **less total energy** (**`38.74 Wh`** vs. `39.44 Wh`, `-11.8%` vs. `450 W`). **`nvidia-smi -lgc 210,2450`** finishes in `396.35 s` (`+3.1%` vs. `450 W`, `66 s` faster than `70% PL`, `40.89 Wh` / `-6.9%` energy):

   | Profile (`10.1s` / `242` Frames, `~975 mV` UV + `+600 MHz` VRAM) | Setting | Render Time | Avg Power | Energy / Video | vs. `450 W` Stock |
   | :--- | :--- | :--- | :--- | :--- | :--- |
   | **Stock Power Limit (`100%`)** | `450 W` (`-pl 450`) | `384.38 s` (`6m 24s`) | `411.4 W` | `43.93 Wh` | Baseline |
   | **Balanced / Sweetspot (`2450 MHz`)** | `-lgc 210,2450` | **`396.35 s`** (`6m 36s`) | `370.8 W` | **`40.89 Wh`** | `+3.1%` time, `-6.9%` energy (`66 s` faster than `70% PL`) |
   | **Economical / Max Eff (`2300 MHz`)** | `-lgc 210,2300` | **`427.89 s`** (`7m 08s`) | `325.6 W` | **`38.74 Wh`** | `+11.3%` time, `-11.8%` energy (`34.6 s` faster & fewer Wh than `70% PL`) |
   | **`70%` Power Limit** | `315 W` (`-pl 315`) | `462.48 s` (`7m 42s`) | `307.0 W` | `39.44 Wh` | `+20.3%` time, `-10.2%` energy (`SW Power Cap` clock oscillation) |
2. **CUDA `P2` State Memory OC & GDDR6X ECC Behavior:**
   - NVIDIA's driver ignores `-lmc` in CUDA `P2` compute state on GeForce cards (`10,851 MHz` remained locked across CLI attempts).
   - Over `+0` to `+900 MHz` memory offsets (Afterburner), **`+600` to `+700 MHz`** (`10,851–10,951 MHz` in `P2`) represents the clear plateau: `~3.5–4.5%` faster pure DiT sampling (`118.88–120.46 s` vs. `124.28 s` at `+0 MHz`) at unchanged energy, while **`+800` and `+900 MHz`** deliver zero extra speedup due to GDDR6X timing/ECC overhead.
3. **Gaming Coexistence:** Always reset with **`nvidia-smi -rgc`** after compute runs so games can use the full boost table normally.
4. **Cockpit & CLI Integration (`tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/quick_check.py`):**
   - `get_clock_cap_info()` queries `nvidia-smi -q -d SUPPORTED_CLOCKS`, live SM frequency, and `clocks_event_reasons.sw_power_cap`, computing architecture-aware snaps via `resolve_clock_cap_presets()` (snapped to discrete `15 MHz` bins, e.g., `2295` / `2445 MHz` on RTX 4090 vs. scaled `78%`/`85%` on Ampere/Turing).
   - `gpu_dashboard.py` provides a dedicated **SM CLOCK CAP (`-lgc`)** bar with `Max Eff`, `Sweetspot`, `Apply Cap`, and `Reset (-rgc)` plus 1-click **AI Efficiency** (open PL + `-lgc` in one UAC call) and **Gaming / Stock** (`Stock PL` + `-rgc`) presets persisted cleanly across S3 wake (`--reapply-pl`), alongside the trilingual `EN` / `简体中文` / `DE` switcher (`tools/dashboard_i18n.py`). Verified via mocked unit suite `tests/test_clock_cap.py`.

### 13.54 Ada Laptop Device IDs, PLM/Rate Log Decoding & Hardware Boundaries (`v2.1.0`)

1. **Ada Mobile PCI Device IDs & Profile Calibration (`src/gpu_device_ids.h`, `tools/gu_system_info.py`, `tests/test_turing_local.c`):**
   - Verified official consumer Ada Mobile IDs against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and added **`0x2717U` / `0x2757U`** (RTX 4090 Laptop, `AD103`), **`0x27a0U` / `0x27e0U`** (RTX 4080 Laptop, `AD104`), **`0x2820U`** (RTX 4070 Laptop, `AD106`), and **`0x28e0U`** (RTX 4060 Laptop, `AD107`), while correcting the `0x2860U` comment from `RTX 4060 Ti Mobile` to **`RTX 4070 Laptop` (`AD106`)**. All consumer Ada dies share the `AD102-ASSETS` transaction pipeline and `ChipMatchesTarget()` (`arch == 0x09U`) check.
   - Added laptop-specific entries (`"4090 laptop"`, `"4080 laptop"`, `"4070 laptop"`, `"4060 laptop"`) ahead of desktop keys in `CARD_PROFILES` (`tools/gu_system_info.py`) so lower-TGP mobile GPUs are not evaluated against desktop AD102/AD103 TFLOPS thresholds.
2. **PLM (`0x823804`) & Speed-Selector (`SS0` `0x82381c` / `SS1` `0x823820`) Plaintext Decoding (`src/diag_decode.h`, `src/profile.c`, `src/unlock_release.c`, `src/s3_facs.c`, `src/vendor/unlock_610.c`):**
   - Added header-only `GuPlmDecode()` (`bits[3:0]` = `L0..L3` read, `bits[7:4]` = `L0..L3` write: `0xffffff8f` `STOCK-LOCK(R:L0-3 W:L3)`, `0xffffffef` `RELOCK-L0(R:L0-3 W:L1,L2,L3)`, `0xffffffcf` `DEEP-LOCK(R:L0-3 W:L2,L3)`, `0xffffffff` `OPEN(R:L0-3 W:L0-3)`) and `GuRateSelectorDecode()` (`bit3` = override enable, `bits[2:0]` = `0:1x`, `1:1/2`, `2:1/4`, `3:1/8`, `0x0` = fuse default `fuse-def`, `0x8` = active `1x`).
   - Surfaced decoded diagnostics inline in `RUNxxxx.TXT` logs (cold entry `Selectors:`, `Hardware decode:`, `AD102 permission ...`, and `S3 Wake Hardware Unlock Telemetry`) and added `decode_plm_mask()` / `plm_summary` inspection to `tools/gu_system_info.py` + `tools/quick_check.py`.
3. **Pre-`StartImage` & Hardware Boundary Audit (`src/boot_io.c`, `src/dxe_main.c`, `src/unlock_release.c`):**
   - Confirmed `GuBootWindows()` (`src/boot_io.c`) and `AdaUnlockHookedStartImage()` (`src/dxe_main.c`) perform zero BAR0 scratch/canary writes prior to OS handoff `StartImage()` (avoiding post-`StartImage` hangs reported elsewhere on `28e0` laptops), mutating only in-RAM ACPI shadow pointers when `Gu.s3_registered` is active.
   - Kept `GTX 16xx` (`TU116` / `TU117`) excluded (no Tensor Cores + Windows `nvlddmkm` `RmInitAdapter` Code 43) and documented `USB4`/`Thunderbolt` eGPU (`ASM2464PD`) pre-EBS / Connection-Manager reset boundaries alongside `Q4` LLM decode bandwidth limits across `README.md` and `DOCUMENTATION.md`.

### 13.55 Scaled Trilingual GOP UEFI Console & Live Pre-Menu CSM Probe (`v2.1.0`)

1. **Unified 2x–3x Scrolling GOP Terminal (`src/gop_menu.h`, `src/boot_io.c`, `src/app.c`):**
   - `GuBootEnableLargeConsole()` (invoked exclusively by `BOOTX64.EFI` in `UefiMain()`, leaving `AdaUnlockDxe.efi` silent POST completely untouched) backs `GuBootSay()` and `GuBootChoose()` with a scrolling `76x20` GOP console (`GuGopCon`): `2x` (`16x32` px narrow / `32x32` px wide) on `1280x680`–`3199x1599` displays (HD/1080p/1440p) and `3x` (`24x48` px narrow / `48x48` px wide) on `>= 3200x1400` (4K) panels over a calm pure-black terminal palette (`~22 KiB` static `.bss`, zero heap allocations).
   - Both the `[U/P/I/R/S]` boot selection menu and all follow-up status screens (`[1/4]`–`[4/4]` unlock progress, DXE NVRAM install/removal, safeguard, and halt countdowns) share the same readable scale. `GuBootSilence()` detaches the pre-unlock `GOP` pointer prior to `DisconnectController` / FLR, and `GuBootUnsilence()` re-queries `ConsoleOutHandle` GOP to redraw preserved lines seamlessly; displays below `1280x680` (including Legacy CSM `1024x768` fallback GOP) use standard `ConOut->OutputString`.
2. **Trilingual Boot Menu (`EN` / `简体中文` / `DE`) & Preset Sync (`src/uefi_lang.h`, `tools/Deploy-UsbCommon.ps1`, `tools/gu_system_info.py`, `tools/dashboard_i18n.py`):**
   - Pressing **`[L]`** inside `GuBootChoose()` cycles `MenuLang` (`EN` ➔ `ZH` ➔ `DE` ➔ `EN`), sets `paused = TRUE` to stop the 30-second countdown, immediately redraws the selection menu with the localized `[PAUSED]`/`[已暂停]`/`[PAUSIERT]` prompt, and keeps the chosen language across follow-up `[1/4]`–`[4/4]` status, install/remove, safeguard, and halt screens.
   - `GuFont8x16German` provides crisp `8x16` German umlauts/eszett (`Ä`, `Ö`, `Ü`, `ß`, `ä`, `ö`, `ü`) and `GuFont16x16Wide` embeds curated sorted GNU Unifont `18.0.01` `16x16` (`GU_GOP_WIDE_TRAIL` 2-cell tracking with automatic column-75 wrap guard). When `!GopCon.gop` (`<1280x680` / serial ConOut), `GuBootActiveLang()` enforces pure English ASCII so BIOS ROMs without CJK fonts never render `□`. `RUNxxxx.TXT` logs via `GuLog()` always remain pure English ASCII.
   - `GuReadLangConfig()` reads `EFI\BOOT\lang.cfg` (`en` / `zh` / `de`) at boot menu entry; USB deployment (`tools/Deploy-UsbCommon.ps1`) and the Cockpit Dashboard (`tools/dashboard_i18n.py` ➔ `sync_boot_lang_cfg()`) keep `lang.cfg` synchronized across attached USB drives and hidden `GPU_UNLOCK` volumes. Verified in `tests/test_boot_select.c` and `tests/test_clock_cap.py`.
3. **Read-Only Pre-Menu BIOS CSM Probe (`src/unlock_release.c`, `src/unlock_release.h`, `tests/test_csm_handover.c`):**
   - Right before `GuBootChoose()`, `UefiMain()` calls `GuProbePreMenuCsmStatus(t)` which inspects `EFI_LEGACY_BIOS_PROTOCOL` (`0xdb9a1e3d-...`), target GPU PCI I/O decode attributes (`EfiPciIoAttributeOperationGet`), and bound `EFI_DRIVER_BINDING_PROTOCOL` / `EFI_LOADED_IMAGE_PROTOCOL` image metrics via `GuDetectCsmVideoDriver()` without mutating `Plan`.
   - Displays `[OK] BIOS CSM: OFF` (green), `[!] BIOS CSM: ENABLED` (amber), or `[!] LEGACY CSM VIDEO ACTIVE` (red, Code 43 warning) directly inside the boot menu in all three languages, covered by `TestProbePreMenuCsmStatus()` in `tests/test_csm_handover.c`.

### 13.56 `v2.1.1` Maintenance Release: Multi-GPU Benchmark Fix, `[L]` Timer Pause & Setup ReBAR Pre-Flight

1. **Multi-GPU CUDA Event Stream Synchronization & `GTX 16xx` Benchmark Classification (`tools/gu_system_info.py`, `tools/quick_check.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tests/test_clock_cap.py`, `refs #23`):**
   - `benchmark_gemm()` now binds `torch.cuda.Event(enable_timing=True)` explicitly to `with torch.cuda.device(device):` and `stream = torch.cuda.current_stream(device)` (`start.record(stream)` / `end.record(stream)` / `end.synchronize()`), ensuring secondary GPUs (`cuda:1+`) measure real Tensor Core kernel duration rather than empty `cuda:0` stream intervals.
   - `GTX 16xx` (`TU116`/`TU117`) display GPUs without Tensor Cores are detected via `is_gtx16_no_tensor()` / `classify_unlock_status()` and reported as `NO_TENSOR_CORES` (`[SKIPPED] NO TENSOR CORES`, without stock warnings or ReBAR warnings) across CLI, trilingual Dashboard, and exit logic. Verified by `@V85Sf` in `#23` on VeraCrypt `1.25.9` UEFI (`GTX 1660 SUPER` + `RTX 3060 Ti`: `60.95 TFLOPS FP16`, `69.34 TFLOPS BF16`, `BAR1: 8192 MiB`, `S3 ARMED`).
2. **`[L]` Language Switch Auto-Pauses Countdown & Single-Source `GU_VERSION_TAG_WIDE` (`src/boot_io.c`, `src/uefi_lang.h`, `src/version.h`, `tests/test_boot_select.c`):**
   - Pressing `L`/`l` in `GuBootChoose()` sets `paused = TRUE`, redraws the menu, and renders `GU_STR_PAUSED_ALL` / `GU_STR_PAUSED_NOS3`, covered by the timeout-suppression mock test in `tests/test_boot_select.c`.
   - `src/uefi_lang.h` includes `"version.h"` and renders `GU_VERSION_TAG_WIDE` in `MENU_TITLE` and `STATUS_HDR` instead of hardcoded version strings.
3. **Color-Coded BIOS CSM vs. Optional Resizable BAR Pre-Flight (`tools/Deploy-UsbCommon.ps1`, `tools/Setup-AdaUnlock.ps1`, `tools/Update-USB.bat`):**
   - Added shared `Show-GuCsmAndRebarPreFlight` checking `$env:firmware_type`, `PEFirmwareType`, and `Confirm-SecureBootUEFI` for BIOS CSM (`Green` OK vs. `Red` `[!] BLOCKER`) and querying `nvidia-smi` (`--query-gpu=index,name` + `-q -d MEMORY`) for per-GPU Resizable BAR (`Green` ENABLED, `Cyan` N/A for `GTX 16xx`, or `Yellow` DISABLED + explicit `Cyan` notice clarifying that disabled ReBAR is optional performance tuning and **never** blocks or interrupts the unlock, unlike BIOS CSM). Integrated into `Setup.bat [1]` (`Pre-Flight Safety Checks` + step-3 BIOS summary) and `Setup.bat [2]` / `Update-USB.bat`.

### 13.57 `v2.1.2`: Device ID Expansion, Hardware FAQ & Read-Only UEFI Code Audit

1. **Verified PCI Device IDs & Mobile Profiles (`src/gpu_device_ids.h`, `tools/gu_system_info.py`, `tests/test_turing_local.c`, `tests/test_clock_cap.py`):**
   - Added `0x2544U` (**NVIDIA GeForce RTX 3060 Desktop**, `GA106`), `0x249cU` (**RTX 3080 Laptop 16GB**, `GA104` — live-verified on `[U]` by `@offbyoneBB` in [Discussion #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26): `RUN0002.TXT` `PMC=0xb74000a1`, `SS0=0x15004000 -> 0x88888888`, `SS1=0x7 -> 0x8`, `PLM=0xffffffff`, **`35.1 -> 70.70 TFLOPS` FP16 (+101.4%) / `76.34 TFLOPS` BF16**, `FMLA32/16 = 0.94x`, `155 W` TGP, `16384 MiB ReBAR`, under `26% GPU / 100% Mem` background load), `0x249dU` (**RTX 3070 Laptop**, `GA104`), `0x2584U` (**RTX 3050 6GB Desktop**, `GA107`), `0x25a0U` (**RTX 3050 Ti Laptop**, `GA107`), and `0x25a2U` / `0x25a5U` (**RTX 3050 Laptop**, `GA107`) to `GU_AMPERE_DEVICE_IDS`, plus `0x1f15U` (**NVIDIA GeForce RTX 2060 Mobile / Max-Q**, `TU106M`) to `GU_TURING_DEVICE_IDS` (verified against `NVIDIA/open-gpu-kernel-modules` `g_nv_name_released.h` and `pci.ids`).
   - Added matching `GuIsAmpereDeviceId()` / `GuIsTuringDeviceId()` / `GuIsSupportedPciId()` host assertions and negative exclusion coverage for Blackwell `GB206` (`0x2d04U`) in `tests/test_turing_local.c`.
   - Added mobile TFLOPS profiles (`"3080 laptop"`, `"3070 laptop"`, `"3050 ti laptop"`, `"3050 laptop"`) ahead of desktop substrings (`"3080"`, `"3070"`, `"3050"`) in `CARD_PROFILES` (`tools/gu_system_info.py`), and added shared `get_quick_check_badge_tag()` / `build_quick_check_summary_badge()` helpers so `tools/quick_check.py` clipboard and multi-GPU badges render `[LOW_CLOCKS_OR_TDP]` instead of misleading `[UNLOCKED]` for `UNLOCKED_LOW_TFLOPS` (`tests/test_clock_cap.py`).
2. **Hardware Boundaries, S0ix Warning & Precision Clarity (`README.md`, `docs/README.zh-CN.md`, `docs/README.de.md`, `DOCUMENTATION.md`):**
   - Documented why **RTX 50 Series (Blackwell, `GB202`/`GB206` `0x2d04`)** has no unlock mechanism (`FUSE_SS_FMLA32` / `FEAT_OVR_PLM = 0xfffffb8f` present, but no known SEC2 Falcon path `0xbadf5720`), sharpened **Laptop `dGPU-Direct` (MUX) vs. `Hybrid/MSHybrid` RTD3** guidance (`0x28e0`, `tools\Setup-FastResume.bat` / Dashboard **Idle Guard**), and distinguished **`FP16/BF16 -> FP32` (`FMLA32`, throttled)** from **`FP16 -> FP16` (`FMLA16`, unthrottled)**.
   - Clarified the practical **Modern Standby (`S0ix`)** behavior across `DOCUMENTATION.md` and trilingual READMEs: isolated short `S0ix` cycles holding the unlock are strictly per-cycle chance (dependent on dGPU power-rail gating), so classic **ACPI S3** remains mandatory for reliable sleep persistence (otherwise disable sleep / use S4 Hibernate + Idle Guard).
3. **UEFI Code Audits & Pre-MMIO BAR0 Window Enforcement (`src/port.h`, `src/port.c`, `src/profile.c`, `src/compat.c`, `src/gpu_discovery.c`, `src/unlock_release.c`, `src/s3_resume.c`, `tests/test_bar0_guard.c`):**
   - **Pre-MMIO 16-MB BAR0 Size & Alignment Closure:** Audit revealed that `GuIsUnlocked()`, `GuDiagnosticScan()` (which previously discarded `Config()` return status), `GuPrepare()`, `GuColdEntry()`, `GuRead32()`, and `GuCopyFromIo()` could perform BAR0 MMIO reads (`0`, `0x1fa828` `WPR2_HI`, `0x82381c/20`, `BAR0 + 0x300000`) before `GuUnlockPreflight()` ran `Bar()`. Added shared `GuBarWindowReady()` and `GuValidateBar0Attributes()` (`src/port.h`) enforcing non-zero 16-MB aligned `Gu.bar_base`, `Gu.bar_size == 0x1000000ULL`, and live `GetBarAttributes(pci, 0, ...)` ahead of every MMIO path (`Config()`, `GuIsUnlocked()`, `GuDiagnosticScan()`, `GuRead32()`, `GuWrite32()`, `GuCopyFromIo()`, `GuBindDevice()`, `Bar()`, and `GuS3PrepareAndRegister()`), backed by `tests/test_bar0_guard.c` (`26/26` checks) inside `tests/Run-MsvcHostTests.ps1` (`13` suites).
   - **`GuDmaFree()` List Traversal (`src/port.c`, `src/vendor/unlock_610.c`):** `GuDmaAllocate()` prepends nodes LIFO (`Gu.allocations`), while `free_coherent()` releases `work->pages[0 .. pages_allocated-1]` (`~20,600+` `4 KiB` buffers) FIFO from tail (`O(N^2)` in-RAM pointer scans, zero disk flushes). Kept intentionally untouched to avoid risky churn in `unlock_610.c`/`port.c`; `GuDmaFree()` only executes `PciIo->Unmap()` (once per handle) and `FreeBuffer()` for `!Entry->is_arena`.
   - **`GuLog()` Flush & Snapshot Audits (`src/boot_io.c`, `src/profile.c`, `src/unlock_release.c`):** `GuLog()` calls `Log->Flush(Log)` per line for crash/safeguard durability before GPU FLR, while `GuDmaAllocate()` already throttles progress logs every `2048` allocations and non-identity IOMMU warnings once per run. `Config()` (`src/profile.c`) validates 64 DWORDs (`256` bytes) in memory with 1 summary log line, and `Snapshot()` (`src/unlock_release.c`) performs zero file flushes across handle enumeration.
   - **`ConnectController` Display Handover vs. USB4 eGPUs (`src/unlock_release.c`):** Unlike early blanket `ConnectController(AllHandles)` scans, `GuProbePreMenuCsmStatus()` performs zero connects before menu selection, and `GuReconnectDisplayAfterUnlock()` calls targeted `ConnectController(pci_handle)` + `ConnectController(ConsoleOutHandle)` strictly post-unlock on native UEFI. However, pre-`ExitBootServices()` `ASM2464PD` USB4 binding can still trigger platform `_PR0`/`D3Cold` hangs, keeping tunneled USB4/TB eGPUs unsupported/experimental.
4. **Read-Only Pre-Menu Resizable BAR Check & Previews (`src/unlock_release.c`, `src/boot_io.c`, `src/app.c`, `src/uefi_lang.h`, `src/gop_menu.h`, `tests/test_csm_handover.c`, `tests/test_boot_select.c`, `docs/images/`):**
   - Added `GuProbePreMenuRebarStatus()` and `GuDetectRebarState()` reading only PCIe Extended Capability `0x0015` (`Pci.Read`) and read-only `GetBarAttributes()` on the VRAM BAR (zero PCI config writes, zero MMIO reads, zero `ConnectController`), calling `GuBootSetRebarStatus()` from `src/app.c` right alongside `GuProbePreMenuCsmStatus()`.
   - Added localized `GU_STR_REBAR_ON` (Green `[OK]`), `GU_STR_REBAR_OFF` (Cyan `[TIP]` / `[提示]` clarifying optionality and non-blocking behavior), and `GU_STR_REBAR_NA` (Cyan ` [i] `), merged `9` sorted 16x16 GNU Unifont glyphs into `GuFont16x16Wide[]` (`233` glyphs), and added unit coverage in `TestProbePreMenuRebarStatus()` and `tests/test_boot_select.c`.
   - Regenerated pixel-exact `docs/images/uefi-boot-menu*.png` (`CSM` + `Resizable BAR`).

### 13.58 `v2.2.2`: Verified Mobile IDs, Parent Root-Port `D3cold` Guard & Ada (`AD102`) Fuse Reference

1. **Parent PCIe Root-Port `D3cold` Guard Architecture (`src/win/src/win32.rs`, `src/win/src/tweak.rs`, `src/win/src/model.rs`):**
   - `gpu-unlock.exe tweak idle-guard` (`v2.2.2+`) complements GPU-side `RMDisableRtd3=1` and `powercfg` ASPM disable with parent PCIe Root-Port `D3cold` suppression solely on mobile targets (`system_is_portable()` via `GetPwrCapabilities` - lid present or a non-short-term battery - or any enumerated NVIDIA adapter in `is_mobile_gpu_device_id()`; changed from battery-only detection after v2.3.0, see 13.59).
   - `enumerate_nvidia_parent_root_ports()` walks up one node per NVIDIA adapter using `cfgmgr32.dll` (`CM_Locate_DevNodeW` -> `CM_Get_Parent` -> `CM_Get_Device_IDW`), filtering to `PCI\VEN_*` bridges belonging to System Devices class `{4d36e97d-e325-11ce-bfc1-08002be10318}` (`Service=pci`). On `enable`, `tweak_idle_guard_with()` writes `D3ColdSupported=0` & `D3ColdEnabled=0` in `Enum\<instance>\Device Parameters` and `PnPCapabilities=24` in the bridge's `Control\Class` key while saving original values/presence in `%LOCALAPPDATA%\UniversalGpuUnlock\config.json` (`idle_guard_backup`) and restoring them cleanly on `disable` or partial write failure.
2. **Read-Only Ada (`AD102` / `AD103`) Fuse, GPC, TPC & L2-Slice MMIO Reference (Future Topology Diagnostics):**
   - Documented from passive `595.44.15` HAL 52/53 & BAR0 register analysis for future read-only diagnostics (not written or polled by `BOOTX64.EFI` / `AdaUnlockDxe.efi` at runtime):
     - **GPC Disable Mask:** `0x00820c1c` (`GraphicsManager +0x120` query `0xff00002d`, `gpc = 0..11` on `AD102`, `0xf80` = 7 live GPCs on `AD103`).
     - **Per-GPC TPC Disable Mask:** `0x00820c38 + 4*gpc` (`STATUS_OPT_TPC_GPC[gpc]`), `0x00820838 + 4*gpc` (`CTRL_OPT`), and `0x00822800 + 4*gpc` (`TPC_RECFG_ADA`).
     - **Per-GPC PES / PPC & ROP Disable Masks:** `0x00820dbc + 4*gpc` (`STATUS_OPT_PES_GPC[gpc]`, `0x008209bc + 4*gpc` `CTRL_OPT_PES_GPC[gpc]`) and `0x00822880 + 4*gpc` (`ROP_GPC_ADA`).
     - **FBP & L2 Cache Partition (`LTC`) / Slice (`LTS`) Paths:** `0x00820d38` (`FBP` disable mask, `0x0` on `AD102`, `0x30` on `AD103`), `BAR0 + 0x00022450` bits `4:0` (`LTC`s per `FBP` = `2` on Ada), and `0x00820d70 + 4*fbp` (2-bit per-FBP `LTC` mask). Each active `LTC`'s per-slice (`LTS`, e.g. RTX 4090 `3-of-4` = `72 MiB / 96 MiB`) floorsweep lives in bits `13:10` (`(~(val >> 10)) & 0xf`) at offset `+0x2c` of its mapped PRI aperture *(distinct from `0x00822900 + 4*fbp`, which belongs to `GH100`/`GB20x` HALs)*.
     - **Media / VF Fuse Words:** `0x00820c24` (`NVDEC`), `0x00820d68` (`NVENC`), `0x00820e34` (`OFA`), and `0x008213a0..0x008213ac` (`ClockManager` 6+4 signed VF/Speedo trims).

### 13.59 `v2.3.0` Hardening: Idle Guard semantics, Dashboard UI, bridge diagnostics & stickless check

This section summarizes the finalized `v2.3.0` hardening guarantees integrated alongside Multi-GPU S3 chaining, Stickless preflight, and Ada/bridge diagnostics.

1. **Idle Relock Guard (`src/win/src/tweak.rs`, `src/win/src/win32.rs`, `src/win/src/model.rs`):**
   - **Status:** `active` is derived strictly from the live registry (`RMDisableRtd3=1` on any NVIDIA display adapter in `live_idle_guard_state()`). `idle_guard_backup` in `%LOCALAPPDATA%\UniversalGpuUnlock\config.json` is never used as a status indicator, and `root_port_d3cold_protected` (`D3ColdSupported=0`, `D3ColdEnabled=0`, and optional class `PnPCapabilities=24`) is tracked independently so a clean NVIDIA driver reinstall that removes `RMDisableRtd3` marks the guard off (`DEFAULT`) even on laptops where Root-Port keys persist (instead of misreporting `RMDisableRtd3=1`).
   - **Enable:** reads current values, persists `idle_guard_backup` **before** any registry write (preserving existing original values on repeated `enable`), then writes `RMDisableRtd3=1`, mobile Root-Port values, and AC ASPM off (`powercfg /setacvalueindex scheme_current 501a4d13-42af-4429-9fd1-a8218c268e20 ee12f906-d277-404b-b6da-e5fa1a576df5 0`, i.e., `SUB_PCIEXPRESS` / `ASPM`). If saving config fails, nothing is touched; if a registry write or `powercfg` fails, both registry and config roll back atomically. Note that while `powercfg` ASPM is written only for AC (`setacvalueindex`), registry-based `RMDisableRtd3=1` and mobile Root-Port `D3cold` suppression apply across both AC and battery power, keeping the dGPU out of `0 W` `D3cold` while active (trade-off: higher idle battery draw when unplugged; toggle off via Dashboard or `tools\Setup-FastResume.bat --revert`, while S4 Hibernate itself draws `0 W` suspended).
   - **Disable:** restores `idle_guard_backup` entries in reverse order. Without a backup entry, only `RMDisableRtd3` is deleted so OEM/user Root-Port settings are never touched blindly. Any key that no longer exists (`!ops.key_exists(k)`, whether `previous` was `Some` or `None`) is skipped cleanly and reported as `skipped (key no longer present)` without recreating stale keys.
   - **Mobile detection & naming:** `system_is_portable()` (lid switch or non-short-term system battery) or an NVIDIA mobile PCI ID (`is_mobile_gpu_device_id()`). Desktops with a USB UPS (`BatteriesAreShortTerm`) stay desktop platforms with Root Ports untouched. Indirect `@pci.inf,...;` strings are trimmed by `clean_device_desc()`, and mobile `tweak idle-guard status` responses always name the `"RootPort D3cold guard"` state (active or default).

2. **Dashboard (`tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`):**
   - All hardware queries run in worker threads (`refresh_all()` / `refresh_gpu_state()`); only `_apply_*` and `_show_*` touch widgets. Each refresh has a sequence number, so an older result cannot overwrite a newer one. v2.3.0-v2.3.5 moved only the Idle Guard status off the Tk thread; see 13.65 item 7 for the complete version.
   - Card 2 (`translate_s3_status(..., gpu_arch=...)`) shows `UEFI (Turing: No S3)` / `Use [I] Stickless + S4 Hibernate (Fast-Resume)` when a `sm_75` / `Turing` GPU is active without `ARMED` status (`#33`).
   - Replaced legacy `cu121` PyTorch install prompts across `tools/quick_check.py`, `src/win/src/verify.rs` (`build_recommendations()`), `run_benchmark_worker()` (`log_torch_missing`), and `README*.md` with shared guidance pointing to `https://download.pytorch.org/whl/cu128` for 64-bit Python `3.10`-`3.13` (`get_torch_install_guidance()` in `tools/gu_system_info.py` adds a note for 32-bit Python, Python `< 3.10` and Python `>= 3.14`, refs `#34`).

3. **Bridge diagnostics & PCI capability walks (`src/win/src/topology.rs`, `src/gpu_topology_efi.c`, `src/gpu_discovery.c`):**
   - `BRIDGE_CFG[i] ... BUS=primary-secondary-subordinate`: tests `secondary == 0 && subordinate == 0` regardless of `primary`, and filters alerts to bridges enclosing a visible `10de:` bus (listing all problem bridges only when zero NVIDIA GPUs are visible).
   - All PCI capability walks (`GuReadPmiState()`, `GuSlotRevive()`, candidate probe, `ReadPmStateFromConfig()`, and `PcieRootPort()`) mask the reserved low two bits (`& 0xfcU`).

4. **Ada topology readout (`src/profile.c`):** `GuLogAdaTopologySummary()` reads BAR0 offsets via non-faulting `DiagRead32()`, logging `0xffffffff` on failed reads without touching `Gu.fault` during `GuPrepare()`.

5. **Stickless `[I]` check (`src/win/src/install.rs`, `tools/Deploy-UsbCommon.ps1`):** `evaluate_stickless_upgrade_roots()` compares the binary path referenced by `DriverOrder` (`read_adaunlock_driver_paths()`, falling back to the highest-numbered `AdaUnlockDxe*.efi` / legacy `AdaUnlockDx1..9.efi` slot when `DriverOrder` is unreadable or its paths are not found on the volume), and distinguishes `installed_not_in_driver_order` when an ESP binary exists without an active `DriverOrder` entry.

6. **Multi-GPU S3 chain mode verification (`src/multi_gpu.c`, `src/s3_facs.c`):** Verified safe when `GuS3SetMultiGpuChainMode(TRUE)` is chosen before per-GPU skips: `GuAcpiBuildTrampolineCodeChainEx()` never reads `chain_mode` and always builds every trampoline targeting `ShadowFACS + 0x0C` (`GU_HIGH_CHAIN_SLOTS_OFF` patching happens only when a second GPU enters `GuAcpiInstallShadowFacs()` with `mShadowState.installed == TRUE`), and `GuS3SetMultiGpuChainMode(FALSE)` at the end of `GuUnlockAllGpus()` clears only chaining cursors while leaving runtime ACPI/S3 state intact.

7. **Device IDs (`src/gpu_device_ids.h`, `tests/test_turing_local.c`, `README*.md`):** Added `0x2689U` (`NVIDIA GeForce RTX 4070 Ti SUPER`, `AD102` die variant, from `NVIDIA/open-gpu-kernel-modules` `g_nv_name_released.h`) to `GU_ADA_DEVICE_IDS`; the Rust CLI picks it up through `src/win/build.rs`.

8. **Turing and `[P]` (`src/app.c`, `src/boot_io.c`, `src/multi_gpu.c`, `tests/test_boot_select.c`):** ACPI S3 persistence is not supported on Turing, so `[P]` on a Turing-only system always ended in `S3 Reg ... [ FAILED ]` without a reason. `app.c` now calls `GuBootSetS3Available(FALSE)` when the read-only inventory found only Turing GPUs; the menu then hides `[P]` exactly like `hide_s3.cfg` and ignores the key (log: `Boot menu: [P] hidden ...`). Mixed systems keep `[P]`; `GuUnlockAllGpus()` logs `GPU [n/m] is Turing: ACPI S3 persistence is not supported, S3 registration skipped` for each Turing GPU and registers S3 only for the Ada/Ampere GPUs. If the inventory fails, `[P]` stays visible.

### 13.60 `v2.3.1` Maintenance: Verified Laptop Device IDs (`0x2460` / `0x28e1`) & Turing WPR Architecture Note

1. **Additional Verified Mobile Device IDs (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `tools/gu_system_info.py`):**
   - Verified `0x2460` (**NVIDIA GeForce RTX 3080 Ti Laptop GPU**, `GA103M`) and `0x28e1` (**NVIDIA GeForce RTX 4050 Laptop GPU**, `AD107M`) against `NVIDIA/open-gpu-kernel-modules` (`src/nvidia/generated/g_nv_name_released.h`) and `pci.ids`. Added both IDs to `GU_AMPERE_DEVICE_IDS` / `GU_ADA_DEVICE_IDS` and `is_mobile_gpu_device_id()`, added `"3080 ti laptop"` / `"3080 ti mobile"` / `"3080 ti max-q"` thresholds ahead of desktop `"3080 ti"` in `CARD_PROFILES`, confirmed `"4050 laptop"` / `"4050 mobile"` / `"4050 max-q"` matching for `0x28e1`, and added unit coverage in `tests/test_turing_local.c`, `tests/test_clock_cap.py`, `src/win/src/model.rs`, and `src/win/src/win32.rs`.
2. **Turing Big-WPR vs. Small-WPR Documentation (`DOCUMENTATION.md` Section `10.2`):**
   - Added a technical explanation of why `unlock_transaction_layout()` (`src/vendor/unlock_610.c`, `heap_request = 88ull << 20`) makes Windows GSP mode (`EnableGpuFirmware = 1`) mandatory on Turing compared to `~960 KiB` Small-WPR geometries (`nv-uefi-unlocker` `ca573ad`), while intentionally leaving `unlock_610.c` / `layout_610.c` unmodified.
3. **S3 `ShadowFACS` Telemetry Hardening & MSI Z390 Note (`src/win/src/win32.rs`, `src/win/src/logs.rs`, `tools/gu_system_info.py`, `docs/OPERATIONS_AND_PERSISTENCE.md`, `tests/test_clock_cap.py`):**
   - Verified kernel `HKLM\HARDWARE\ACPI\RSDT` / `XSDT` entries (`xsdt_contains_shadow_fadt()`) for Plan C `ShadowFADT` (`FirmwareCtrl - 0x200`) before accepting a `FirmwareCtrl != RealFACS` fallback without a current-boot `RUN*.TXT`.
   - When an Issue `#27`-style stock boot shifts `RealFACS` (for example `0x8EB1D040 -> 0x8EB1D080` on `MSI MPG Z390 GAMING PLUS`) with an older `RUN*.TXT` on disk, `classify_s3_status_pure()` and `get_s3_armed_status()` now return `UNVERIFIED` (`S3 READY (Log Not Mounted)`) with `"latest log (<name>) is from an earlier boot"` instead of falsely claiming `S3 ARMED`.
   - Documented the `MSI MPG Z390 GAMING PLUS` (`BIOS 1.F0`) intermittent `DriverOrder` dispatch behavior and the `2/2` hardware-verified internal-ESP UEFI Shell `BootOrder` (`startup.nsh` loading `EFI\Drivers\AdaUnlockDxe.efi` before `EFI\Microsoft\Boot\bootmgfw.efi`) workaround in `docs/OPERATIONS_AND_PERSISTENCE.md`, covered both Rust and Python regression paths with unit tests, and linked the Z390/Z790 guidance from `README*.md`.

### 13.61 `v2.3.2` Maintenance: Verified RTX 4060 Ti (`AD104`, `0x2788`) & Z390 `3/3` Follow-Up

1. **RTX 4060 Ti `AD104` Variant (`src/gpu_device_ids.h`, `tests/test_turing_local.c`, `src/win/src/model.rs`):**
   - Issue `#35` (`MSI B650`, `RTX 4060 Ti 8GB`) reported `Discovery candidate [1] rejected: unsupported DevID 0x2788`. Verified `{ 0x2788, 0x0000, 0x0000, "NVIDIA GeForce RTX 4060 Ti" }` against `NVIDIA/open-gpu-kernel-modules` (`src/nvidia/generated/g_nv_name_released.h`) and `pci.ids`, added `X(0x2788U) /* RTX 4060 Ti (AD104) */` to `GU_ADA_DEVICE_IDS`, synced the Ada ID tables across `README.md` / `docs/README.de.md` / `docs/README.zh-CN.md`, and covered `0x2788U` in `tests/test_turing_local.c` and `src/win/src/model.rs`.
2. **MSI Z390 Persistence Follow-Up (`docs/OPERATIONS_AND_PERSISTENCE.md`):**
   - Updated the `#27` operational note to reflect `3/3` verified boots plus automatic unlock re-application across `2` hard shutdowns, `2` resets, and `2` PSU crash cycles via the internal-ESP UEFI Shell `startup.nsh` entry.

### 13.62 `v2.3.3` Maintenance: InsydeH2O BAR0 Validation, RTX 3080 Ti Laptop (`0x2420`), Unified Clock-Cap Curve & S4/Shell Notes

1. **Unified `Max Eff` / `Sweetspot` Scaling & CLI Preset Flags (`src/win/src/model.rs`, `src/win/src/nvml.rs`, `src/win/src/main.rs`, `tools/gu_system_info.py`, `tests/test_clock_cap.py`):**
   - Previously, `is_ada && max_mhz >= 2500` pinned `2300 / 2450 MHz` even on lower-boost Ada GPUs (`RTX 4060 Ti` / laptop Ada), leaving `Sweetspot` close to stock boost and causing a steep drop below `2500 MHz`. Both Rust and Python now compute `78% / 85%` of `max_mhz` universally (clamped on Ada to `min(eff, 2300)` / `min(sweet, 2450)`), keeping `RTX 4090` (`2295 / 2445 MHz`) and `RTX 6000 Ada` intact while scaling smoothly for every desktop/mobile SKU.
   - `gpu-unlock.exe power set-clocks` accepts `--sweetspot` or `--efficiency` directly alongside `--max <MHz>` (mutually exclusive), and `set_locked_clocks()` / `reset_locked_clocks()` update `%LOCALAPPDATA%\UniversalGpuUnlock\config.json` (`clock_lock`, preserving `reapply_on_wake`) so CLI and Dashboard stay in sync.
2. **InsydeH2O BAR0 Diagnostics, 64-Bit BAR0 Support & Safe Fallback (`src/port.h`, `src/gpu_discovery.h`, `src/gpu_discovery.c`, `src/profile.c`, `src/s3_resume.c`, `tests/test_bar0_guard.c`, `tests/test_gpu_discovery.c`, `refs #36`):**
   - On InsydeH2O systems where `GuDiscoverAllGpus()` succeeds cleanly (`0x28a0` on Monster Tulpar T5 v23.1.2) yet `Config()` stops on `GuValidateBar0Attributes()` (`stage=read-only-cold-profile`), `GuValidateBar0Attributes()` now logs exact failure diagnostics (`attr_s`, `support`, `Gu.bar_base`, `Gu.bar_size`, PCI `c0`/`cmd`/`c4`/`c5`, and ACPI `EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR` fields).
   - `GuExtractBar0Base()` decodes 64-bit MMIO BAR0 (`(Config[4] & 0x6U) == 0x4U` -> combines `(UINT64)Config[5] << 32`) cleanly across `src/gpu_discovery.c`, `src/profile.c`, and `src/port.h`, and `GuS3PrepareAndRegister()` guards against BAR0 > 4 GiB that cannot fit the 32-bit Real-Mode S3 trampoline.
   - `GuValidateBar0Attributes()` accepts host-translated descriptors whose `AddrRangeMin + AddrTranslationOffset == Gu.bar_base`, tolerates exclusive-style `AddrRangeMax == AddrRangeMin + 0x1000000` when `AddrLen == 0x1000000` strictly matches, and safely handles `GetBarAttributes == EFI_UNSUPPORTED` / `NULL` via read-only PCI config BAR0 + `PMC_BOOT_0` readback verification (covered by 39 checks in `test_bar0_guard.c` and 28 checks in `test_gpu_discovery.c`).
3. **Verified RTX 3080 Ti Laptop (`GA103M`, `0x2420`) Support (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `src/win/src/model.rs`, `tests/test_turing_local.c`, `README*.md`):**
   - Verified `0x2420` (`NVIDIA GeForce RTX 3080 Ti Laptop GPU`, `GA103M`, `Windows-GPU-UNLOCK#627`) against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids`, added `X(0x2420U)` to `GU_AMPERE_DEVICE_IDS` and `is_mobile_gpu_device_id()`, and added unit checks and README device-table entries.
4. **Operations & S4 Troubleshooting Notes (`docs/OPERATIONS_AND_PERSISTENCE.md`, `DOCUMENTATION.md`):**
   - Added `@ArinMn`'s verified `ShellOpt` `"-nomap -noversion -delay:0"` variable (`{158DEF5A-F656-419C-B027-7A3192C079D2}`) for suppressing the UEFI Shell drive map screen ahead of `startup.nsh` (`refs #27`), plus `\Driver\vpcivsp` Event 40 (`0xC0000184`) S4 Hibernate troubleshooting guidance in Section `5`.

### 13.63 `v2.3.4` Maintenance: Full InsydeH2O Laptop Support (`src/port.h`, `src/unlock_release.c`, `refs #36`)

Four incremental hardware-verified fixes (`v2.3.4-test1` through `v2.3.4-test4` on `Monster Tulpar T5 v23.1.2`, `InsydeH2O 1.07.18RFO`, `RTX 4060 Laptop 0x28a0`, achieving `53.93 TFLOPS FP16` / `51.0 TFLOPS BF16`, `+89.2%`, `6.56x CUDA` baseline, `ATTEMPT.FLG` cleaned, `Mobile Root-Port D3cold: PROTECTED`):

1. **EDK2/InsydeH2O `AddrRangeMax == 0xffffff` Mask (`src/port.h`, `tests/test_bar0_guard.c`):** Accepted `d->AddrRangeMax == 0xffffffULL` in `GuValidateBar0Attributes()` while enforcing strict `16 MiB` `AddrLen` and `AddrRangeMin + AddrTranslationOffset == Gu.bar_base` (`43/43` checks).
2. **Sibling DXE Code Verification for Redirected `Driver().Stop` (`src/unlock_release.c`, `tests/test_multi_gpu_second_preflight.c`):** Added `FindLoadedCodeImageForStop()` and `VerifyStopInBootServicesCodeMap()` during `TPL_APPLICATION` preflight (caching `Plan.stop_image[which]` / `Plan.stop_addr[which]` for zero-allocation re-checks under `TPL_NOTIFY`) when `InsydeH2O` places `GraphicsConsole` `Stop()` in a separate `EfiBootServicesCode` module (`0x33c78fb0`).
3. **`ConPlatformDxe` Stage-1 Console Tags & Multi-Edge Diff Logging (`src/unlock_release.c`, `tests/test_multi_gpu_second_preflight.c`):** Added `gEfiConsoleOutDeviceGuid` (`0xd3b36f2c`) and companion `gEfiStandardErrorDeviceGuid` (`0xd3b36f2d`) on `Plan.gop` to `Removed()` at `stage >= 1` while leaving `GopGuid`, `Plan.pci`, `Plan.nv_agent`, and `Plan.console` strictly protected, and allowed `GraphDiff()` to log up to `8` edges per check.
4. **Post-FLR Vendor-Specific Capability Clear (`src/unlock_release.c`, `tests/test_multi_gpu_second_preflight.c`):** Added `ConfigInVendorCapPayload()` in `ConfigStable()` so `Gu.flrs == 1` clearing of linked `CapID = 0x09` payload DWORDs (`0xb8`, `0xbc` inside `[b4] Len=14`) is cleanly tolerated while header mutations, newly set bits, non-FLR drift, and out-of-range offsets remain refused.

### 13.64 Release `v2.3.5` Hardening & Verification (`refs #37, #39, #40`)

1. **`UEFI ConfigurationTable` Plaintext GUID Labels (`src/s3_facs.h`, `src/s3_facs.c`, `tests/test_s3_resume.c`, `refs #37`):**
   - Added `GuConfigTableGuidLabel()` mapping well-known UEFI/ACPI/SMBIOS/EDK2 `VendorGuid` values (`ACPI_20`, `ACPI_10`, `SMBIOS`, `SMBIOS3`, `DXE_SERVICES`, `HOB_LIST`, `MEM_TYPE_INFO`, `DEBUG_IMAGE_INFO`, `MEM_ATTR_TABLE`, `PROPERTIES_TABLE`, `RT_PROPERTIES`, `ESRT`, `CONFORMANCE_PROFILES`, `MPS`, `SAL`, `LZMA_DECOMPRESS`, `MEM_STATUS_CODE`, `FDT`) to short plaintext tags in `UEFI ConfigurationTable Forensic` boot log lines while emitting unknown GUIDs cleanly without extra brackets (`TestGuConfigTableGuidLabel()` + end-to-end logging assertions in `test_s3_resume.c`).
2. **Documentation S3 Scope Clarity (`README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`, `DOCUMENTATION.md`, `docs/OPERATIONS_AND_PERSISTENCE.md`, `refs #37`):**
   - Explicitly clarified across all READMEs and technical docs that ACPI S3 sleep persistence (`[P]` / `[I]`) applies to **all supported RTX 30 (Ampere) and RTX 40 (Ada) GPUs in both single-GPU and multi-GPU** configurations (including headless iGPU compute setups), updating the stale pre-`v2.3.0` multi-GPU/mixed-architecture note in Section `v2.1.3 operations` and `docs/OPERATIONS_AND_PERSISTENCE.md`, while keeping RTX 20 (Turing) explicitly excluded from S3.
3. **Privacy-Safe `BOOT_LOG_INFO.txt` Export Metadata (`tools/Export-Boot-Log.ps1`, `tests/Run-WindowsHostTests.ps1`):**
   - Added `Get-GuBootLogInfoLines` in `tools/Export-Boot-Log.ps1` so `BOOT_LOG_INFO.txt` writes only the exported filename (`RUNxxxx.TXT`, matching `src/win/src/logs.rs`) instead of a full local filesystem path under `C:\Users\...`, covered by a mocked AST regression check in `tests/Run-WindowsHostTests.ps1`.
4. **Verified RTX 2050 Mobile (`GA107`, `0x25AD`) Support & `BF16` Verdict Calibration (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `src/win/src/model.rs`, `tools/gu_system_info.py`, `tools/quick_check.py`, `tools/gpu_dashboard.py`, `tests/test_turing_local.c`, `tests/test_clock_cap.py`, `README*.md`, `refs #40`):**
   - Verified `0x25AD` (`NVIDIA GeForce RTX 2050`, `GA107` Ampere, observed on ASUS TUF A15 `1043:1DC3`) against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids`, added `X(0x25adU)` to `GU_AMPERE_DEVICE_IDS` alongside `0x25edU`, added `0x25ad` to `is_mobile_gpu_device_id()` for mobile Root-Port `D3cold` / Idle Guard protection, synced the Ampere ID tables across all READMEs, and covered `0x25ad` in `tests/test_turing_local.c`, `src/win/src/win32.rs`, and `src/win/src/model.rs`.
   - Hardware test in Issue `#40` (`BOOTX64_v2.3.4-test1_issue40.zip`) confirmed `[U]` and `[P]` completion (`SS0=0x88888888`, `SS1=0x8`, `PLM=OPEN`, S0ix `FADT Flags=0x20c5bd`), reaching **26.81 TFLOPS BF16** (`+96%` vs. `13.67` baseline, `6.40x` CUDA, `1.00x` `FMLA32/FMLA16` ratio) while TGP-limited `4096^2 FP16` ran at `14.95–15.7 TFLOPS` (`4.19 TFLOPS FP32` under `-lgc 405–1785`). Refined `CARD_PROFILES` (`"2050 max-q"` / `"2050 laptop"` / `"2050 mobile"` / `"2050"`) and added `tflops_bf16` support to `classify_unlock_status()` (when `fmla_ratio >= 0.80` on Ampere) in `tools/gu_system_info.py`, `tools/quick_check.py`, and `tools/gpu_dashboard.py`, covered by `tests/test_clock_cap.py` (noting also that `MSI Afterburner` resets / idle transitions on hybrid laptops require active **Idle Guard** to avoid `D3cold` relock).
5. **ASUS ROG Zephyrus G16 GU605MV (`RTX 4060 Laptop 0x28E0`) `MSHybrid` vs. `Ultimate` EDID Verification (`README*.md`, `refs #39`):**
   - Confirmed on hardware in Issue `#39` (`RUN0003.TXT`) that switching Armoury Crate / BIOS MUX from `Ultimate` (dGPU-only, holding ASUS panel `EFI_EDID_DISCOVERED_PROTOCOL_GUID` `0x1c0c34f6` `BY_DRIVER` across stage-3 detach) to `Standard (MSHybrid)` runs the RTX 4060 headless during UEFI POST (`Driver detach return: stage=3 status=0`, `TRANSACTION OK`) while preserving Windows **NVIDIA Advanced Optimus**, achieving **53.79 TFLOPS FP16 (`+66.7%`) / 54.38 TFLOPS BF16 (`+68.8%`)** (paired with `Setup.bat` `[3]` `GPU_UNLOCK` when the `100 MB` Windows ESP lacks `~85 MB`).
6. **C Boundary Test Hardening & Pre-Menu GOP Garbled-Text Note (`tests/test_bar0_guard.c`, `tests/test_multi_gpu_second_preflight.c`, `tests/test_s3_non_identity.c`, `DOCUMENTATION.md`):**
   - Added negative boundary assertions for exact `16 MiB` (`GuRead32` / `GuCopyFromIo`), `0xff000000` 32-bit top BAR0, 64-bit `AddrRangeMin + AddrTranslationOffset` wraparound, `+1`-byte window/len overshoots, I/O BAR0 fallback rejection (`test_bar0_guard.c`, `54/54` checks), `ConfigStable()` MSE / `DevSta` / `BAR0` / truncated Vendor Cap rejections (`test_multi_gpu_second_preflight.c`), and `GuDmaAllocate()` 4 GiB page-crossing vs. aligned `0xfffff000 + 4096` boundaries (`test_s3_non_identity.c`, `88` checks), plus Section 5 guidance on transient initial firmware GOP/Console garbled text.

### 13.65 Release `v2.4.0`: Dashboard, Battery-Aware Idle Guard, RTX 2060 Mobile & RTX 2050 Verdict (`refs #37, #38, #40`)

1. **Power-Source-Aware Idle Guard (`src/win/src/win32.rs`, `src/win/src/tweak.rs`, `src/win/src/verify.rs`, `src/win/src/main.rs`, `tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tools/Setup-FastResume.bat`):**
   - Added live AC vs. battery detection via Win32 `GetSystemPowerStatus` (`SystemPowerSourceInfo` / `parse_system_power_status()` in Rust and `get_system_power_source()` in Python) to `preflight`, `tweak idle-guard status`, `get_idle_guard_status()`, and Dashboard Card 2. The Dashboard re-reads the power source every 15 s, so plugging or unplugging shows up without a refresh.
   - Clarified across the CLI, Dashboard (`en`/`zh`/`de`), `tools/Setup-FastResume.bat`, `README*.md`, and `DOCUMENTATION.md` that S4 Hibernate uses `0 W` suspended while active Idle Guard (`RMDisableRtd3=1` and mobile Root-Port `D3cold` suppression) also blocks `0 W` `D3cold` on battery power, raising an explicit warning (`battery_drain_warning` / amber `Idle Guard: ON (BATTERY!)` state) whenever enabled while unplugged; covered by new unit tests in `win32::tests`, `tweak::tests`, `verify::tests`, and `tests/test_clock_cap.py`.
2. **RTX 2050 Laptop (`0x25AD`, `GA107`) Controlled Baseline, `STOCK` FMLA Guard & Max-Q Threshold (`tools/gu_system_info.py`, `tests/test_clock_cap.py`, `README*.md`, `refs #40`):**
   - Updated `@Udder664`'s community benchmark entry across `README.md`, `docs/README.de.md`, and `docs/README.zh-CN.md` to reflect the identical-condition Stock (`[S]`) vs. Unlocked (`[U]`, `-lgc 405–1785`) comparison (`BF16`: `15.44 -> 26.65` TFLOPS / `+72.6%`, `26.81` peak; `TF32`: `7.72 -> 12.27` TFLOPS / `+58.9%`; `FP16`: `13.76 -> 14.99`; `FP32 CUDA` steady control: `4.21 -> 4.18` TFLOPS).
   - Raised `"2050 max-q"` `CARD_PROFILES` threshold in `tools/gu_system_info.py` from `15.5` (`min_unlocked: 20.0`, `stock_typical: 12.0`) to `17.0` (`min_unlocked: 21.0`, `stock_typical: 13.5`) and added `"bf16_verdict_required": True` to all `2050*` profiles because `GA107` RTX 2050 already reports `FMLA32/FMLA16 ~1.01x` at stock (`13.76 FP16`, `15.44 BF16`), preventing false `UNLOCKED_LOW_TFLOPS` verdicts on genuine stock runs while preserving `UNLOCKED` once `BF16 >= 17.0`.
3. **RTX 3070 8GB (`10DE:2484`) Benchmark & ASUS B550M `Fast Boot` / Recovery-Partition Docs (`README*.md`, `docs/OPERATIONS_AND_PERSISTENCE.md`, `refs #37`):**
   - Added `@orouge97`'s hardware-verified RTX 3070 8GB (`ASUS TUF GAMING B550M-PLUS`, BIOS `3645`, `Ryzen 5 5600G` iGPU headless, `ReBAR 8GB` via VBIOS update) benchmark (`71.92 TFLOPS FP16` / `72.11 BF16`, `+94.6%` over `36.9`, `35.63 TF32`, `S3 ARMED`) across all three READMEs.
   - Documented in `docs/OPERATIONS_AND_PERSISTENCE.md` that enabling BIOS `Fast Boot` silently skips `Driver0000` (`GPU_UNLOCK`) in BDS before DXE execution (resolved across cold & warm boots by disabling BIOS `Fast Boot`) and that shrinking a secondary recovery partition when `C:` cannot shrink creates a working `GPU_UNLOCK` FAT32 target for `[I]`.
4. **RTX 2060 (`sm_75`, Turing) Benchmark Confirmation (`README*.md`, `refs discussion #38`):**
   - Added `@SugarFluff-WildHeart`'s hardware-verified `RTX 2060` (`172 W`, `v2.3.4` + `EnableGpuFirmware=1`, both `[U]` and stickless `[I]`) result (**`40.01 TFLOPS FP16`**, `+51.6%` over `~26.4` stock, `40.42 TFLOPS FMLA32`, `6.25 TFLOPS FP32`) to `Community-Verified Hardware & Live Benchmarks` across all three READMEs and updated the pre-`v2.1.5` Turing note accordingly.
5. **Interactive GitHub Pages App & README Outreach Sharpening (`docs/index.html`, `docs/.nojekyll`, `README*.md`, `bin/`):**
   - Added a zero-external-CDN static GitHub Pages showcase (`docs/index.html` + `docs/.nojekyll`) built strictly from verified repo facts (`README.md`, `DOCUMENTATION.md`, `src/gpu_device_ids.h`: `90` PCI Device IDs), featuring an interactive GPU/benchmark comparator, end-to-end AI highlights, an interactive Windows Setup Compass, a RAM-only prebuilt positioning table, and a walkthrough preview anchor.
   - Highlighted verified end-to-end AI speedups (`FLUX.1-dev`, `MiniMax-H3`, `ComfyUI`, `SDXL`, `Strata` LLM prefill), the generic pre-OS compatibility note (Windows-focused + Linux/multi-boot compatible), and links to the interactive Pages app across `README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`, and `bin/`.
6. **RTX 2060 Mobile (`0x1F11`, `TU106M`) Device ID & Mobile Benchmark Profiles (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `src/win/src/model.rs`, `tools/gu_system_info.py`, `tests/test_turing_local.c`, `tests/test_clock_cap.py`, `README*.md`, `docs/index.html`):**
   - Verified `0x1F11` (`NVIDIA GeForce RTX 2060`, `TU106M [GeForce RTX 2060 Mobile]`) against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids`, added `X(0x1f11U)` to `GU_TURING_DEVICE_IDS` alongside `0x1f12U`/`0x1f15U`, added `0x1f11` to `is_mobile_gpu_device_id()` for mobile Root-Port `D3cold` protection, and added `"2060 mobile"`, `"2060 laptop"`, `"2060 with max-q"`, and `"2060 max-q"` `CARD_PROFILES` ahead of desktop `"2060"`, covered in `tests/test_turing_local.c`, `tests/test_clock_cap.py`, `win32::tests`, and `model::tests`.
7. **Dashboard stalls, battery display, RTX 2050 verdict & cleanup (`tools/`, `src/win/src/`, `src/Build-*.ps1`, `docs/index.html`):**
   - **Dashboard no longer blocks (`tools/gpu_dashboard.py`, `tools/gu_system_info.py`):** The 15 s wake poll ran `gpu-unlock.exe preflight` on the Tk thread (about 0.45 s each time, up to 15 s on a hang), and a refresh ran five CLI queries there. The poll now makes two Win32 calls and starts no process: `get_total_sleep_ms()` (`GetTickCount64` minus `QueryUnbiasedInterruptTime`) grows only when the PC slept, and a wake triggers a refresh after 5 s (`WAKE_SETTLE_MS`). Everything else is read in workers by `read_system_state()` and `read_gpu_state()`, with one shared `preflight` per refresh. Measured on an RTX 4090 PC: longest stall 453 ms (poll) / 723 ms (refresh) before, 6 ms after; startup 1.15 s before, 0.36 s after.
   - **Refresh and tuning:** A refresh that ends while a power or clock change is running is discarded and repeated afterwards (`_gpu_refresh_pending`, `_tuning_finished()`). After switching the GPU the sliders stay disabled until the new card's limits have arrived.
   - **Battery display:** `_poll_power_and_wake()` also compares the power source, so the battery warning appears within 15 s of unplugging. If the guard is on but the Root-Port value is missing, the detail line says so (`guard_mobile_partial`) instead of asking to enable Idle Guard.
   - **RTX 2050 without BF16 (`BF16_UNVERIFIED`):** If the installed PyTorch reports no BF16 support, `classify_unlock_status()` returns the inconclusive `BF16_UNVERIFIED` for profiles with `bf16_verdict_required`, not `STOCK`: FP16 alone cannot tell stock from unlocked on this card.
   - **Showcase numbers (`docs/index.html`, `README*.md`):** Each row now compares stock and unlocked values from the same PC and format: RTX 3060 Ti `30.0 -> 61.23` FP16, RTX 3080 Ti `64.5 -> 119.0`, RTX 2050 `15.44 -> 26.65` BF16. The second systems moved to the details. RTX 3080 10GB is `+93.7%` (`54.76 -> 106.05`), not `+95.7%`.
   - **Less duplicated code:** `run_tensor_benchmark()` is the only benchmark, used by `quick_check.py` and the Dashboard. `build_ui()` is split into one `_build_*` method per area. In Rust, the Idle Guard actions are `idle_guard_status/enable/disable()` on an `IdleGuardContext`, preflight is split into `collect_preflight_report()`, `preflight_findings()` and `print_preflight_human()`, and `read_dxe_boot_phase()` uses the shared `SystemEnvPrivilege`. Both EFI build scripts call `Build-EfiImage` in `src/Build-EfiCommon.ps1`; **new C files are added there once**. The generated compiler and linker commands are unchanged.
   - **Tests no longer steer production code:** `_ORIG_HOOKS` and the three `_can_use_cli_*()` checks are gone; `gu_cli.cli_available()` replaces them. `ClockCapTests.setUp()` hides the real `gpu-unlock.exe` from every test; a test of the CLI path patches `gu_cli.find_gpu_unlock_cli` and `gu_cli.run_cli_json`.
   - **Removed unused code:** `apply_saved_power_limits()`, `GuAd104Prepare()` and the production copy of `tweak_idle_guard_with()`. The other four `GuAd104*` wrappers stay: `src/vendor/unlock_610.c` calls them.
   - **JSON:** `preflight --json` additionally contains `battery_saver`. A missing privilege for `dxe_boot_phase` is always reported as `privilege_required`.
   - **Not tested on hardware:** a real sleep/wake cycle with the new detection, and the battery display on a laptop.
8. **Version & Build Sync (`src/version.h`, `src/win/Cargo.toml`, `src/win/Cargo.lock`, `bin/`):**
   - Version metadata is `v2.4.0`; `bin/BOOTX64.EFI`, `bin/AdaUnlockDxe.efi` (both signed) and `bin/gpu-unlock.exe` are rebuilt from this source, and the `bin/` copies of the docs and `version.h` are synced.

### 13.66 Release `v2.4.0`: Python modules, one source per query & boot phase fix

1. **`tools/gu_system_info.py` is split by topic.** The 2400-line file is now eight modules; code that stayed was moved unchanged. The modules import each other as modules (`gu_cli.run_cli_json()`), so a test patches a function in exactly one place.

   | Module | Contents |
   |---|---|
   | `gu_cli.py` | Starts `gpu-unlock.exe`, `nvidia-smi` and elevated (UAC) processes |
   | `gu_config.py` | `config.json` and saved benchmark baselines |
   | `gu_gpu.py` | GPU list, ReBAR, PCIe link, load, Turing GSP mode |
   | `gu_tuning.py` | Power limit, SM clock cap, wake task |
   | `gu_boot_logs.py` | `RUN*.TXT` logs, S3 status, boot menu language on USB/ESP |
   | `gu_idle_guard.py` | Idle Guard status and toggling |
   | `gu_benchmark.py` | Card profiles, benchmark, unlock verdict, PyTorch guidance |
   | `gu_system_info.py` | Firmware mode, preflight, sleep detection, power source |

   A new module must be added to `TOOL_FILES` in `src/win/src/install.rs`, and both programs must be rebuilt. `test_every_python_tool_is_deployed_to_usb` fails if the list is incomplete.

2. **One source per query.**
   - Wake time, S3 status, boot logs, Idle Guard and the DXE boot phase existed twice: in `gpu-unlock.exe` and as a Windows-only Python copy. The copies are gone (about 450 lines). The rules are tested in Rust (`logs.rs`, `win32.rs`, `model.rs`); the cases that only the Python tests had were added there.
   - GPU queries and tuning keep the `nvidia-smi` path, because WSL and Linux have no `gpu-unlock.exe`.
   - Without `gpu-unlock.exe` on Windows (for example, blocked by antivirus) the Dashboard still starts, shows GPU, power and clock values, reports the S3 status as unknown and names the missing file (`log_cli_missing`).

3. **DXE boot phase was decoded wrongly by `gpu-unlock.exe` (since `v2.1.6`).** `ReportDxePhase()` in `src/dxe_main.c` writes `UINT32 version, UINT32 phase, UINT64 status`. The CLI read the version as the phase, so `preflight` and `verify` always showed `phase=1`. They now show the real phase and the EFI status. JSON `dxe_boot_phase`: `version`, `phase`, `efi_status` replace `phase`, `status_code`, `gpu_data`. `quick_check.py --dxe-phase` uses the same source and prints the same line as before.

4. **`src/win/src/install.rs`:** `install_usb`, `install_partition` and `uninstall` are split into steps (`select_usb_target`, `format_usb_target`, `create_partition_script`, `uninstall_nvram`, `remove_driver_slots`, `uninstall_files`, ...). Order of operations, rollback and messages are unchanged, and the PowerShell scripts for formatting and partitioning are identical line by line. The dry-run output matches the code before the split. A real format, partition or uninstall run has not been repeated.

### 13.67 Release `v2.4.1`: simple project page & short READMEs

1. **New start page (`docs/index.html`):** It answers "Does my card work?" first, then shows what gets faster, a short checklist, five steps and help for common problems, in English, German and Chinese. It loads nothing from other servers.
   - Chrome and Edge report the graphics card through WebGL, so the page can select it. This runs in the browser and nothing is sent. Firefox only reports a similar card, which is ignored.
   - The card list contains all 90 IDs of `src/gpu_device_ids.h`. A new device ID must be added to `CARDS` in `docs/index.html` and to `PCI_IDS` in `docs/technical.html`.
   - For a release, change only `VERSION` and `SIZE_MB` at the top of the script.
2. **Technical page (`docs/technical.html`):** The former start page with all benchmarks, the setup compass, the comparison and the PCI IDs. It no longer contains a version number or the empty video placeholder. The anchor `#demo-preview` exists on both pages.
3. **Short READMEs:** `README.md`, `docs/README.de.md` and `docs/README.zh-CN.md` keep the sections, titles and tables of the former READMEs, with about half the text (1800 instead of 3500 words). Sleep mode (S3) comes first, and they are written in the first person. The community table shows platform, throughput and gain of every result; test details such as `FMLA32` values are in the details files. The comparison is based on the READMEs of 18 other Windows projects, checked in December 2026; none of them describes an unlock that survives S3. The Linux project `Zagitta/gpu-unlock` does handle a resume, so the claim is limited to Windows. The PCI IDs, benchmarks, community results, boot menu options, Secure Boot background and build notes moved unchanged to `docs/DETAILS.md`, `docs/DETAILS.de.md` and `docs/DETAILS.zh-CN.md`. New measurements and device IDs belong there. The READMEs contain no version number any more; they link to the latest release.

### 13.68 Release `v2.4.1`: plain words, one clear answer & check without Python

1. **`Check-GPU-Unlock.bat` without Python.** In the branch without Python, `%BENCH_ERR%` was expanded before it was set, because it stood in the same parenthesized block. `cmd` then stopped with a syntax error. The script now uses labels instead of blocks. `:TryPython` accepts only a Python that runs `import sys` (Dashboard: `import tkinter`), because a new Windows has a placeholder that opens the Microsoft Store. `test_start_scripts_work_without_python` covers both cases.
2. **`boot_result`.** `classify_boot_result()` in `logs.rs` turns the newest boot log into one sentence:

   | Code | Meaning |
   |---|---|
   | `UNLOCKED` | The log of this start reports a finished unlock |
   | `UNLOCKED_BEFORE_SLEEP` | Unlocked, but the PC woke up later and S3 persistence is not armed |
   | `SKIPPED_ONCE` | The boot-loop safeguard skipped the unlock (`[SAFEGUARD ACTIVE]` in the log) |
   | `NOT_UNLOCKED` | Started without the unlock, or the unlock did not finish |
   | `UNKNOWN` | No log from this start |

   Python reads it through `gu_boot_logs.get_boot_result()`. `quick_check.py` prefers its speed test and uses the log when the test cannot tell. `s3_status.code` is `SAFEGUARD` after a skipped unlock.
3. **Boot menu texts (`src/uefi_lang.h`).** New texts may only use ASCII, the German characters and the CJK glyphs in that file, with at most 75 columns per line (a CJK character takes two). `GuGopPickLineColor()` finds the color by words such as `[OK]`, `[!]`, `REFUSED` or `LEGACY CSM VIDEO`, so these must stay. `tests/test_boot_select.c` checks glyphs, width and colors of every text.
4. **Setup (`tools/Setup-AdaUnlock.ps1`).** The checks come from `gpu-unlock.exe preflight --json`, the copy from `gpu-unlock.exe install usb`. The file needs a UTF-8 BOM for PowerShell 5.1. `-LoadOnly` loads the functions for `tests/Run-WindowsHostTests.ps1`, which checks texts, findings and the decision between copying and formatting.

### 13.69 Release `v2.5.0`: hardening, trilingual setup/check & diagnostics

- **RTX 2060 (`10DE:1F08`, `TU106`) Hardware Details (`README*.md`, `docs/DETAILS*.md`, `docs/technical.html`, `refs discussion #38`):** Added `@SugarFluff-WildHeart`'s attached `RUN0001.TXT` (`[I]` `internal_esp=1`, `Driver0000`) and `RUN0002.TXT` (`DevID=0x1f08`, `FWSEC V2`, `PLM=0xffffffff`, `SS0=0x88888888`, `SS1=0x8`) platform details (**ASUS TUF GAMING X570-PLUS Wi-Fi**, **Ryzen 9 5950X**) to the community benchmark tables.
- **Setup menu in three languages (`Setup.bat`, `tools/Setup-AdaUnlock.ps1`):** All setup texts are in `$GuSetupTexts` in `tools/Setup-AdaUnlock.ps1`, because batch files cannot show Chinese reliably. `Create-Unlock-Partition.ps1` loads them with `-LoadOnly`, and batch files print single texts with `-Say key1,key2`. The language follows the Windows display language. `tests/Run-WindowsHostTests.ps1` checks that every text exists in all languages, that every menu number is handled and that every jump label in the batch files exists.
- **Check result in three languages (`src/win/src/logs.rs`, `tools/quick_check.py`):** `result_text()` holds the sentences from the boot log, the `result_*` keys in `tools/dashboard_i18n.py` those of the speed test. Both follow the Windows display language, and the first words stay English in every language; tests check that. `print_json()` writes ASCII only (`\uXXXX`), because PowerShell 5.1 and other callers decode the output with the code page of Windows.
- **RTX 4070 (`AD103`, `10DE:2709`):** Verified `0x2709` against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids` as the desktop `NVIDIA GeForce RTX 4070` (`AD103`) variant. Added `0x2709U` to `GU_ADA_DEVICE_IDS` (`src/gpu_device_ids.h`, bringing Ada to `27` and total supported PCI IDs to `91`), along with host unit tests (`src/win/src/model.rs`, `src/win/src/win32.rs`, `tests/test_turing_local.c`) and documentation/GitHub-Pages tables (`docs/DETAILS*.md`, `docs/index.html`, `docs/technical.html`).
- **Read-Only `CM_POWER_DATA` GPU & Root Port Power-State Diagnostics (`src/win/src/win32.rs`, `main.rs`, `verify.rs`, `logs.rs`):** Added `SetupDiGetDeviceRegistryPropertyW(SPDRP_DEVICE_POWER_DATA)` querying via `setupapi.dll` alongside `get_s3_capabilities()` to read `PD_MostRecentPowerState`, `PD_Capabilities` (`D0`–`D3`, `WakeFromD0`–`WakeFromD3`), `PD_DeepestSystemWake`, and `PD_PowerStateMapping` (`S0`, `S1`, `S3`, `S4`, `S5`) for every NVIDIA GPU and its parent PCIe Root Port (`enumerate_nvidia_power_states()` / `parse_cm_power_data()`), extracted shared `cfgmgr32` topology enumeration (`enumerate_nvidia_pci_nodes()`), exposed `device_power` backwards-compatibly in `preflight`/`verify` text and `--json` plus `BOOT_LOG_INFO.txt` on `logs export` without cluttering Dashboard UI cards, and added unit tests covering valid, non-wake, extended, and truncated/missing buffers.
- **PCI Command vs. `PciIo` Attribute Decode Sync (`src/unlock_release.c`, `src/port.c`, `tests/test_multi_gpu_second_preflight.c`, `refs #42`):** When firmware initializes PCI decode bits (`IO | MEMORY | BUS_MASTER`, `0x700`) directly in hardware Command without recording all of them in `EFI_PCI_IO_PROTOCOL->Attributes(Get)` (e.g. Dell G15 5530 `attrs=0x300 decode=0x700` in Discrete mode and `attrs=0 decode=0x700` in Hybrid/Optimus mode), `GuUnlockPreflight()` now verifies read-only that `MEMORY` is active, no unexpected attribute bit is set, and `Supported` covers the missing hardware bits (`Plan.sync_attrs`), while `ClaimRestore()` syncs those missing attributes via `Attributes(Enable, ...)` under exclusive ownership and updates `Plan.attributes` before `GuUnlockReleased()` and `GuEnableMaster()` (which also tolerates unsupported `IO` in `Supported`); covered with end-to-end discrete, Optimus, and negative C host tests.
- **RTX 4090 (`ASUS ROG`, `ASRock Phantom Gaming X870E Nova WiFi`) Community Benchmark (`README*.md`, `docs/DETAILS*.md`, `docs/index.html`, `docs/technical.html`, `refs discussion #43`):** Documented `@SugarFluff-WildHeart`'s Windows 11 Pure UEFI `v2.4.1` result on `ASUS ROG RTX 4090 24GB` + `ASRock Phantom Gaming X870E Nova WiFi` (`Ryzen 9 9950X3D`, `ReBAR 32768 MiB`, `PCIe Gen4 x16`, `600 W`): `140.57` (Stock) -> `237.64–253.06 TFLOPS` Unlocked (`237.64` / `239.90` / `253.06`, `+80.02%` peak), explicitly noting that S3 persistence on this board has not yet been tested and benchmark conditions / FP32 comparisons varied between runs.
- **RTX 4090 Efficiency Table & Undervolting Guidance (`README*.md`, `docs/DETAILS*.md`, `DOCUMENTATION.md#1353`, `refs discussion #43`):** Added the `10.1s` MiniMax-H3 `SM Clock Cap` vs. `Power Limit` comparison table (`450 W`, `Balanced -lgc 210,2450`, `Economical -lgc 210,2300`, `70% PL`) to `docs/DETAILS*.md` and `DOCUMENTATION.md` alongside general `~975 mV` undervolting & `+600–700 MHz` VRAM guidance, and clarified the short efficiency summary in `README*.md` (`Balanced` `66 s` faster vs. `Economical` `34.6 s` faster & fewer `Wh` than `70% PL`) with direct links to `DETAILS*.md` instead of adding extra tables to the short READMEs.
- **Compact Community Benchmark Table Cleanup (`README*.md`, `docs/DETAILS*.md`, `refs discussion #26`):** Removed the standalone inline `RTX 3080 Laptop 16GB` screenshot block inside `Community-Verified Hardware & Live Benchmarks` and folded its remaining platform/CUDA details (`10DE:249c`, `Mobile UEFI (Hybrid, 155 W TGP)`, `7.00x` CUDA) directly into the table row (`@offbyoneBB in #26`).
- **Stage-1 Code Review Safety & Hygiene Fixes (`src/`, `src/win/`, `tools/`, `docs/`, `.github/`, `.gitattributes`, `.gitignore`):**
  - **UEFI/C:** Guarded `GuEnableMaster()` (`src/port.c`) and `GuSlotRevive()` (`src/gpu_discovery.c`) against writing `0xFFFF` on failed PCI reads, added PCI segment matching + `bctrl` read check in `GuSlotRevive()`, added `at <= 4096-4` & destination node-length checks in `GopOnTarget()` and stopped `Consumers()` from adding rejected/protected handles to `Plan.idle[]` (`src/unlock_release.c`), and tightened `BufferSize`, `fadt_len`, and ACPI 1.0/2.0 `rsdp_len` bounds in `src/s3_facs.c`.
  - **Rust CLI (`src/win/`):** Fixed unaligned `STORAGE_DEVICE_DESCRIPTOR` cast (`#[repr(C, align(8))]` + `read_unaligned`), switched `find_unused_drive_letter()` to `GetLogicalDrives()`, added `EventID=1` to `EvtQuery` (`win32.rs`); removed bare `"nvml.dll"` DLL-hijack fallback, bounded `c_signed_buf_to_string()`, clamped power/clock counts safely, added bare-UUID matching and unit tests (`nvml.rs`); fixed `--version --json` (`main.rs`), quarantined corrupt `config.json` (`model.rs`), switched `PnPCapabilities` check to bitmask and stopped spawning elevated `explorer.exe`/`taskkill` (`tweak.rs`); added `UniqueId`/`Guid` verification + post-`New-Partition` rollback + `|ROLLED=` parsing and truthful `DriverOrder`/NVRAM error handling (`install.rs`).
  - **Python / PowerShell / Batch:** Snapshotted Tk vars/state before spawning worker threads, replaced `shell=True` script launch with `CREATE_NEW_CONSOLE`, and displayed BF16 throughput in the `UNLOCKED` headline when `unlocked_via == "bf16"` (`tools/gpu_dashboard.py`); split `cli_failed` from `cli_missing` (`tools/Setup-AdaUnlock.ps1`); kept Stickless `[I]` upgrade check running without `nvidia-smi` (`tools/Deploy-UsbCommon.ps1`); fixed `Start-Process -PassThru -Wait` exit codes and honest `--revert` messaging (`tools/Setup-FastResume.bat`), trailing-backslash quoting + drive validation + copy check (`tools/Update-USB.bat`), and exit code `2` (yellow) for `UNKNOWN` without PyTorch (`tools/quick_check.py`, `Check-GPU-Unlock.bat`); enforced `*.bat`/`*.ps1` CRLF via `.gitattributes` and normalized LF-only `.bat` files.
  - **Docs, CI & Release Gate:** Added the 6 missing Ampere PCI IDs (`0x2203`, `0x2205`, `0x220b`, `0x2414`, `0x2486`, `0x2501`) and current Dashboard preset labels across `docs/DETAILS*.md`, fixed the ZH Secure Boot anchor in `docs/index.html`, renumbered `docs/SYNCHRONIZATION_MATRIX.md`, updated `.gitignore` (`HANDOFF.md`, deduped `scratch/`), expanded CI `paths:` and job name (`15` suites), added `-RequireSigning` to `src/Find-VcVars.ps1`, and added `Cargo.toml`/`docs/index.html` version parity + extra forbidden entries to `src/Build-Release-Zip.ps1`.
- **`v2.5.0` Full Hardening Batches (`src/`, `src/win/`, `tools/`, `Setup.bat`, `tests/`, `docs/`):**
  - **Rust CLI (`src/win/src/`):** Added `CREATE_NO_WINDOW`, `run_command_with_timeout()` (180 s Python benchmark timeout), `run_powershell_encoded_with_env()` (no single-quote injection), and strict `hProcess`/timeout/`GetExitCodeProcess` checks in `run_elevated_exe()`; added `IdleGuardBackupConfig.ac_aspm` backup/restore with EN/DE/ZH `powercfg` parsing, OEM-preserving `PnPCapabilities` (`cur | 0x18`), UTF-8 XML header + unique temp file for scheduled wake tasks; guarded `classify_s3_status_pure` (`shadow_fadt_in_xsdt == Some(false)` -> `NOT_ARMED`), avoided `create_dir_all` on `logs export --dry-run`, scoped `turing_gsp_enabled` to Turing, added `.gu-new` peak byte staging accounting, omitted `[P]` in `README-USB.txt` when `hide_s3` is set, and scanned `DriverOrder` slots `>= 256`.
  - **Python, PowerShell & Batch (`tools/`, `Setup.bat`):** Aligned `Export-Boot-Log.ps1` keys with `logs.rs` (`LatestFile:`), escaped trailing backslashes, prevented elevated Explorer restarts (`Export-Boot-Log.ps1`, `Setup-AdaUnlock.ps1`, `Toggle-Sleep-Button.bat`), fixed `$env:SELF` UAC quoting + `-NoProfile` (`Toggle-Sleep-Button.bat`, `Toggle-Turing-GSP.bat`), made `Deploy-UsbCommon.ps1` asset count dynamic and `-HideS3`-aware in `README-USB.txt`, added `-PassThru -Wait` / 1 MiB alignment tolerance / rollback to `Create-Unlock-Partition.ps1`, fixed `Setup.bat` exit codes and quoted optional uninstall args; added corrupt-config quarantine (`gu_config.py`), `WinDLL` + `SetThreadErrorMode` + `list2cmdline` + fresh-export tracking (`gu_boot_logs.py`), single-UAC multi-command `nvidia-smi` batching + UUID normalization + `get_tuning_info()` (`gu_tuning.py`), `get_gpu_snapshot()` (`gu_gpu.py`), `[UNKNOWN]` empty badge (`gu_benchmark.py`), `clip.exe` timeout/trusted path (`quick_check.py`), non-Windows CJK font fallback (`dashboard_i18n.py`), async boot-language sync and `_safe_after()`/UI sync fixes (`gpu_dashboard.py`).
  - **UEFI C Firmware (`src/`):** Deferred `GuLog()`/`GraphDiff()` out of `TPL_NOTIFY` and moved `Plan.mutated = TRUE` to actual `DisconnectController()` calls, guarded `GuProbePreMenuRebarStatus` (`0xFFCU`), fixed `MEMMAP_DEVICE_PATH.EndingAddress`, and added overflow/`Delta` guards in `FallbackGopBlt` (`unlock_release.c`); replaced blind RAM scans in `s3_facs.c` (`0x00090000..0x0009F000`, high candidates, `0xDADD9000..0xDAB00000`) with a validated `GuS3TelemetryPage` UEFI variable, separated `orig_rsdp_acpi10` / `orig_rsdp_acpi20` restore pointers, verified hook ownership on uninstall, guarded 32-bit real-mode casts (`#ifndef GU_S3_HOST_TEST`) and `RealFacs->Length >= 32`; added `GuAcpiRefreshShadowChain(NULL)` to `GuBootWindows()`, `EFI_FILE_INFO` bounds/NUL termination and error cleanup (`boot_io.c`), `total_dp_len` checks (`driver_nvram.c`), legacy NVS slot bounds and Tier-1/error page frees (`s3_resume.c`), `s3_arena_used_pages` rollback and `Gu.bs->Stall` NULL check (`port.c`), `Gu.pci` NULL check (`compat.c`), multi-GPU `GU_UNLOCK_VERIFY_WINDOWS` gating (`app.c`), and removed the hardcoded `11264` MiB Turing VRAM fallback while checking `GuS3AllocateArena()` status (`vendor/unlock_610.c`).
  - **Device ID Sync Check & Stale Docs:** Added `tests/check_device_id_sync.py` verifying all `91` PCI IDs (`ADA=27`, `AMPERE=39`, `TURING=25`) across `src/gpu_device_ids.h`, `docs/DETAILS*.md`, and `docs/technical.html`, wired into `.github/workflows/gpu-topology-diagnostic.yml` and `src/Build-Release-Zip.ps1`; updated `docs/READ_ONLY_GPU_TOPOLOGY_DIAGNOSTIC.md`, `docs/OPERATIONS_AND_PERSISTENCE.md`, `docs/technical.html` preset labels, and `docs/DETAILS*.md` 15 MHz clock-bin phrasing.
  - **Pre-Release Regression Audit Fixes (`v2.5.0`):** Guarded `GuAcpiRecordOrigRsdpSlots()` against overwriting `orig_rsdp_acpi10`/`orig_rsdp_acpi20` with `shadow_rsdp` on `AdaUnlockDxe.efi` re-entry, validated `GuS3TelemetryPage` `vattrs` and `EfiRuntimeServicesData` mapping via `GetMemoryMap()`, preserved chained hook state in `GuAcpiUninstallEbsHook()`, allowed unmanaged headless GPUs in `GuUnlockPrepareNextGpu()`, aligned `ClaimRestore()` pre-enable checks with `Plan.sync_attrs`, and avoided truncating non-NUL-terminated `EFI_FILE_INFO` names (`s3_facs.c`, `unlock_release.c`, `boot_io.c`); switched `compute_net_required_bytes()` to sequential staging peak (`install.rs`), replaced UTF-8 `powercfg` parsing with locale-independent `powrprof.dll` queries (`PowerGetActiveScheme` + `PowerReadACValueIndex`), kept `existing.ac_aspm` on re-enable, switched wake-task XML to UTF-16LE with BOM + write-failure cleanup, detached timed-out pipe reader threads (`win32.rs`), handled timeouts and mixed GTX 16xx adapters in `verify.rs`; fixed masked `test_clock_cap` exit code in CI, removed the ignored `[Y/N]` prompt in `Toggle-Sleep-Button.bat`, added `DisableDelayedExpansion` around `SELF` in `Toggle-*.bat`, hardened `Setup.bat :uninstall` and `Update-USB.bat` error expansion, added `$shrinkVerified` + `$created` rollback guards in `Create-Unlock-Partition.ps1`, serialized atomic `sync_boot_lang_cfg()` writes (`gu_boot_logs.py`), cleared stale tuning info on `dev_count == 0` (`quick_check.py`), and skipped WindowsApps `python.exe` stub in `Build-Release-Zip.ps1`.
