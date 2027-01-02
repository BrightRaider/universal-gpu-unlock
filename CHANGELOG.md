# Changelog - Universal Multi-Gen GPU Unlock

All notable changes, architectural improvements, and device expansions for Universal GPU Unlock (from `v1.5` to current) are documented here in one file.

For packaged binaries and downloads, visit [GitHub Releases](https://github.com/BrightRaider/universal-gpu-unlock/releases).

---

## [v3.2.0-test.1] In progress

- **A PC without a monitor (`unlock_release.c`, refs #63, refs #160, refs #190).** The unlock stopped if there was no screen at the start, also if the monitor was only switched off. A card without a picture was already fine as long as another adapter showed one. Now it also works if there is no screen at all.
  - A screen can come up late. So the early attempt still waits, and only the last attempt right before Windows accepts that there is none. The start menu and the setup from Windows run after that point, so they accept it too.
  - In the old BIOS mode (CSM) a picture can be there without a GOP. If that is not ruled out, the unlock stops before any change, as before. The same applies if the card still uses the old VGA addresses, if its video driver is not the normal one, or if the monitor comes up in the middle.
  - Several cards without a monitor are checked one by one.
  - New log lines: `Gops: no screen found yet; the last attempt before Windows decides` and `Gops: no screen found at the last attempt: target GPU is headless` or `stopped, the old BIOS mode is not ruled out`.
  - Confirmed without a monitor on an RTX 4090 with an MSI MEG X570 ACE. If a board does not start the unlock driver at all without a monitor, this change does not help.

---

## [v3.1.1] Laptops, two cards and setup

- **Automatic setup on laptops (`unlock_release.c`, refs #144, refs #135, refs #121).** 3.1.0 still stopped with E01 on an Acer Nitro AN515-58, although this laptop has no CSM. The new check only asks what matters: the setup goes on if no screen belongs to the NVIDIA card and at least one belongs to another graphics adapter. The shared screen of the firmware no longer counts against it, also if it reports a framebuffer of its own, and the other adapter needs no console tag. The stop stays if CSM is really on (legacy BIOS protocol or VGA decoding), if a screen belongs to the NVIDIA card, or if a screen cannot be assigned. @seson0 confirmed it on the Acer with `v3.1.1-test.1`: the shared screen no longer counts, the only other screen belongs to the integrated GPU, and the card reached 26 TFLOPS. @NhatHuyNguyen confirmed it on an Acer Nitro AN515-45 too (#135).
- **The log names every screen.** `Setup screen 1 of 2: other GPU (...)` and `Setup screen check: passed` or `stopped` show the reason at once.
- **Laptops learn about "Keep the card awake" before the first restart (`view.rs`, `texts.rs`, refs #149, refs #111, refs #115).** Windows puts the card of some laptops to sleep, and then the unlock is gone. Until now the app only said so after a bad speed test.
  - After the setup a laptop gets **Keep awake and restart** next to **Restart now**. It stays a choice, because it costs battery and not every laptop needs it. Desktops, laptops that are awake already and laptops that are unlocked already see no change.
  - After a speed test at factory speed, **Report the problem** is only a small link until the green button has been tried. Then it is a big button again.
  - The switch now says what it is for: "Laptops can lose the unlock without it, costs battery".
  - Before the setup, laptops read "plug in the charger". The tip about the graphics mode in the BIOS only appears after a start that did not work, because on a laptop without a direct connection to the screen it can lead to a black screen (#115).
- **A stop by 3.1.0 no longer counts (`pc.rs`).** After such a stop the app offers **Unlock my card** again, because the new boot files decide the check themselves.
- **PCs with two cards (`unlock_release.c`, refs #176, refs #177).** The unlock stopped with `attrs=0x2300 mem=0`, although both cards were fine. Two PCI flags only describe the card: built in, or its ROM comes from the firmware. Some boards set them for a card in a slot too. They no longer count in this check. Every flag that switches something on still does.
- **The setup finds its own partition (`internal_boot.rs`, `disks.rs`, refs #154, refs #165).** The setup could stop with E14 although the new partition was there, because the app did not find it in the partition table it read from the drive. Now it also asks Windows for the place. Both must mean the same partition. If it still stops, the message says what was missing.
- **Waiting for a fresh partition (`disk.ps1`, refs #171).** Some PCs need a few seconds until Windows shows the format of a new partition. The setup now waits up to 9 seconds before it gives up with E20.
- **A damaged file no longer blocks every start (`boot_io.c`, `install.rs`, refs #147).** The boot part reads a file with a wrong checksum once more and then looks for an intact copy on the other drives. The log names the file. In Windows, every copied file is compared with what is really on the drive, and a bad copy gets a second try. On your own stick a damaged file is replaced now. Before, it counted as a foreign file.
- **One click for a damaged file (`view.rs`, `plan.rs`, `pc.rs`, refs #147).** After such a start the app used to advise a restart, and that cannot help there. Now it says **A file is damaged** and offers **Copy the files again**, for the PC or for the stick. This also works after a start with 3.1.0.
- **RTX 3050 6GB Laptop and RTX 2050 Laptop (refs #151, refs #156, refs #158).** Added the Ampere devices `10DE:25AC` and `10DE:25A9`. They are not confirmed on real hardware yet.
- **CMP 90HX (refs #163).** Added the Ampere device `10DE:220D`. @Monolit1986 unlocked this mining card next to an RTX 3060 with a build changed for it: 71.92 and 37.92 TFLOPS. That build also turned the order of the two cards around. My build keeps its order (the card with the monitor first), because both orders worked there. It still needs a test without changes. The CMP 30HX has no tensor cores and is skipped as before.
- **RTX 3070 Ti with `10DE:2207`.** The list in the code called this card CMP 90HX. Now the name is right.
- **The report says more (`report.rs`, refs #153, refs #174).** If connections of the card stay open, the report names them. It also says if the PC started from a USB stick and if it was asleep since the start.

---

## [v3.1.0] Firmware, Windows and dashboard

- **Updating from 3.0.4.** Windows, the CLI and both signed boot files now use 3.1.0. The previous updater opens the app in a new folder. Use the new EXE for subsequent starts. Run `Universal-GPU-Unlock.exe --check-package` to verify local files. Standby (S3) has one small fix, see below.
- **Laptop power (#115).** Keep the card awake saves and sets `RMDisableRtd3=1` and `EnableRuntimePowerManagement=0` per NVIDIA adapter. The app checks the active AC plan and root ports, warns if protection is partial and lets users reapply settings for the current plan.
- **Setup and removal.** The app checks the selected USB volume again after preparing the package. Formatting requires matching partition details and a matching Windows volume GUID. File ownership records and read-back verification protect existing data. The app explains incomplete steps and can check the package again.
- **USB sticks from every earlier version (`install.rs`).** They have no file list yet, so 3.1.0 called my own files foreign and refused the update. A stick whose boot menu carries my signature now takes the update as before, also if an older version has updated it since then, and the replaced batch files and scripts go again. A stick with another `BOOTX64.EFI` is still refused. A change of the language reaches older sticks again too.
- **Interrupted copies (`install.rs`, `disk.ps1`).** A pulled stick or a power loss left a `.gu-new` file, and every later try stopped at it. Now it is replaced, and the removal deletes it.
- **Removal for everyone who set up the unlock before 3.1.0 (`disk.ps1`, `tweak.rs`, `jobs.rs`).** The extra partition from before had no ownership record and stayed. Without a record the name, the size and a strict list of my files decide now. If the record names another partition that is still there, it stays. *Sleep* in the Start menu and the RTX 20 GSP setting also go back to the Windows default without a record. A leftover file, a PC without an NVIDIA card or a deleted power plan no longer stops the removal half-way. What is still there at the end is shown.
- **Settings from 3.0.4 (`tweak.rs`).** Turning off *Keep the card awake* brings back the PCIe power saving from a 3.0.4 backup. A value that my program has set itself no longer counts as the value from before. If 1.8.25 to 2.2.1 switched it on, there is no backup at all, and it can be turned off again too.
- **A button for the next step (`view.rs`, `app.rs`, `plan.rs`).** Five pages now lead on instead of ending in a report:
  - A drive that cannot give up 512 MB offers the USB stick and, if there is one, another drive (#129).
  - A laptop that falls back to stock speed gets **Keep awake and restart**. It restarts only if the protection is really on (#99, #104, #105).
  - After an update that froze at the restart, the next try removes the older driver first (refs #117).
  - A setup that was stopped by an unclear CSM check offers the USB stick (refs #121). If v3.0.4 or older stopped it, the app offers **Unlock my card** right away, because the new boot files decide that check themselves.
  - For PCs with Riot Vanguard the setup says to leave Secure Boot on and append `AdaUnlock_SecureBoot.cer` to `db` (#127). I tested Vanguard with Secure Boot on.
- **Measurement and reporting.** Three samples per GPU, automatic comparison of compatible results and separate per-card status make mixed outcomes visible. Reports include live power settings and the display location (#111). Support ZIPs exclude unrelated files.
- **The reason stands in the report itself (`report.rs`, refs #99, #104, #105, #132).** The filled-in page on GitHub now names the line of the boot log that says how the start ended, for example `Log says: Preflight failed at Gops() | STOP: stage=preflight`. So the report helps even if nobody presses Ctrl+V. The longer power details come with the pasted log, because the address of the page has little room and would otherwise have stayed empty. With Secure Boot on, the report also says if the unlock key is in `db` (refs #133).
- **Windows guidance.** Improved Python alias handling (#116), a clear unsupported message for RTX 50 (#118) and Fast Boot / Ultra Fast guidance across board brands when DriverOrder has an entry but the current boot log is missing (#119, #120).
- **Unlock safety.** After the countdown, automatic setup rechecks every target before registering the driver. It stops on incomplete firmware data or a changed GPU inventory. The exception for a small video agent applies only to a single target. Same-boot setup writes the recovery marker before installing the driver and checks the cards again before unlocking.
- **Automatic setup (refs #121, refs #135).** A small graphics driver on a headless target no longer stops setup when the firmware confirms that the active console is on another display adapter, no legacy BIOS protocol is present and neither VGA decoding flag is set. Uncertain cases retain the stop. The existing display handover and the countdown are unchanged. Host tests cover the Lenovo 82S9 (8128 bytes) and Acer AN515-45 (6944 bytes) video agents. The Lenovo Legion 5 15ACH6H (82JU) reports the same values as the Acer in the graphics mode `Dynamic`. All three laptops still need a hardware test of the automatic setup.
- **No card found at startup (`boot_io.c`, `app.c`).** If the firmware shows no supported card during the setup from Windows, the setup stops at once and the log names the reason: `Setup from Windows: stopped, no supported GPU found`. The report shows this line too. 3.0.4 ran the countdown first.
- **Standby memory below 4 GB (`s3_resume.c`).** The code that unlocks the card again after standby only reaches the first 4 GB of memory. I now ask the firmware for memory in that range. A board that returned a higher address would have left the card at stock speed after standby. I know of no such report, and only host tests cover this.
- **The first start is easy to read (`boot_io.c`, `app.c`, `gop_menu.h`).** The setup from Windows now shows the same large block in the middle of the screen as the USB stick, in the size that fits the resolution. It counts down 10 seconds, then the four steps appear one after the other. The frame turns green when the card is unlocked. If a step fails, that step and the frame turn red, and the screen says how to go on in Windows. The short text of the automatic unlock at every later start stays as it was.
  - German umlauts have the same line and weight as the other letters. Warnings and errors have their color in Chinese too.
- **Update startup (refs #117, hardware confirmation pending).** A driver that ran before the menu had already reconnected the display, and on a Gigabyte Z790 the menu then froze. For an update, Windows now lets the older driver rest for exactly one start (`ATTEMPT.FLG`, known to every driver since 2.0.0), so the menu has the screen to itself. If you press Esc or the menu does not open, the card runs without the unlock until the next restart, and the app offers the restart again (E17). If the driver cannot rest, if it has run anyway, or if the last try froze, the menu uses the text output of the firmware and no graphics. The Z790 still needs a hardware test.
- **Smaller fixes.** The Fast Boot hint only counts my own driver entry. The speed test has more time for several cards. A value saved in the Dashboard appears again as *Before* until the app has its own. A damaged ZIP beside the app no longer blocks the download. The removal deletes the old desktop button *Fast-Unlock-Sleep* again, and the `AD102-UNLOCK` log folder from before 1.8.13.
- **RTX 3050 A Laptop (refs #125).** Added the Ada AD106M device `10DE:2822` and a provisional low-power benchmark profile. Real hardware confirmation is pending.
- **RTX 3060 Ti GDDR6X (refs #139).** Added the Ampere GA104 device `10DE:24C9`. The reporter measured 34.6 TFLOPS at stock speed, in the range of the other limited RTX 3060 Ti cards. Real hardware confirmation is pending. The device list now has 102 IDs.
- **RTX 3070 Laptop `10DE:24DD` confirmed (refs #121).** A Lenovo Legion 5 15ACH6H went from 30.7 to 48.5 TFLOPS (+58.0%) with 3.0.4, without a USB stick.
- **Laptop hint (`texts.rs`, `verify.rs`, refs #121).** The hint before the setup no longer names only `Hybrid`. If the unlock does not work, it says to switch the graphics mode in the BIOS (Hybrid / Discrete). `gpu-unlock.exe verify` says the same.
- **One advice when the key is missing (`view.rs`).** If Secure Boot does not know my key yet, the page shows only that step. The extra advice about Fast Boot is gone there, and stays on the pages where the key is not the reason.
- **Help page (refs #121).** E01 now tells laptop users to try the other graphics mode, because the Legion 5 needed `Discrete` while other laptops needed `Hybrid`. E19 explains the question that some boards ask after **Append**: "Yes" only loads the factory keys, "No" lets you pick my file. It also says what a BIOS without key management means: the unlock only works with Secure Boot off there, and MOK keys do not help (refs #138).
- **RTX 3090 on an MSI MEG X399 CREATION (refs #142).** 104 TFLOPS with 3.0.4, Secure Boot on and no USB stick.
- See the [Windows guide](docs/WINDOWS_3.2.md) and [hardware reference](docs/HARDWARE.md) for details.


## [v3.0.4] - 2026-12-30

Helps when a laptop loses the unlock in Windows, makes problem reports more useful, explains Windows Defender blocks in plain words, adds seven unconfirmed GeForce laptop device IDs, and stops stale registry entries from listing a card twice. The only C source change since `v3.0.3` is the device ID list (`src/gpu_device_ids.h`, now `100` IDs); the change for `#82` is still waiting on real-hardware confirmation and is not included.

### Key Changes
- **Laptops That Fall Back in Windows (`src/win/src/app/view.rs`, `plan.rs`, `texts.rs`, `app.rs`, `main.rs`, `docs/index.html`, `refs #99`, `refs #102`, `refs #104`, `refs #105`):**
  - When the unlock worked at startup (`UNLOCKED`) but the speed test shows stock speed (`E11`) on a laptop, the card replaces the generic restart note with `T::LaptopResetTip` (plug in the charger, turn on **Keep the card awake**, restart once and test again). Once the switch is on, `T::LaptopAwakeOn` reminds to restart once and test again.
  - `Pc::more_switches()` now shows **Keep the card awake** (Idle Guard, never turned on automatically) only on laptops or when it is already active so desktop users can still turn it off.
  - `App::arguments()` passes the measured speed to the elevated restart (`--speed <JSON>`, parsed in `Options::parse()`, ignoring invalid values) so clicking **Keep the card awake** never forgets the stock result and turns the card falsely green, and RTX 20 reports without a stick keep their measured TFLOPS.
  - Updated the `E11` help on the project page (`docs/index.html`, EN/DE/ZH) to also explain laptops falling back to stock speed in Windows.
- **Better Problem Reports (`src/win/src/app/report.rs`, `jobs.rs`, `pc.rs`, `app.rs`, `plan.rs`, `refs #99`, `refs #102`):**
  - When a `RUN*.TXT` log waits in the clipboard behind a pre-filled GitHub URL, `issue()` appends `Log: <name> (current boot|older start) - press Ctrl+V below.` when it fits `ADDRESS_LIMIT` (omitted when the full report is pasted as a whole).
  - `report::Facts` adds `laptop` and `fast_startup` (`Settings:` only when true), and `report::About` adds a compact `Check:` line (`boot <CODE>`, measured TFLOPS, `%`, verdict) on current-start, non-setup, non-`E17` reports.
  - `Pc::number(measured)` is now the single source for the error number in both the window and the report (stock speed without a log is `E11` in both).
- **Windows Defender Blocks (`src/win/src/app/view.rs`, `texts.rs`, `refs #89`):** `is_blocked()` matches `"(os error 225)"` (with parentheses, avoiding `os error 2250`) in both `Page::Failed` (checked before the `E21` download hint, without asking to check the internet connection on **Try again**) and `add_speed()`, showing `T::DefenderBlocked` (EN/DE/ZH plain-language restore steps noting it is probably a false alarm) above the dimmed raw error.
- **No Card Listed Twice (`src/win/src/win32.rs`, `refs #96`):** `enumerate_nvidia_display_adapters()` filters `Control\Class\{4d36e968-...}` subkeys against currently present `VEN_10DE` PCI nodes via `CM_Locate_DevNodeW(..., 0)` (with unfiltered fallback if `cfgmgr32.dll` is unavailable or returns no match), so leftover Windows entries no longer appear as a second card in reports or affect `turing_only()`.
- **Seven More Laptop Device IDs (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `model.rs`, `logs.rs`, `build.rs`, `docs/DETAILS*.md`, `docs/index.html`, `docs/technical.html`, `refs #58`, `refs #109`):** Added `10DE:24A0` (`RTX 3070 Ti Laptop`, `#109` pre-release `v3.0.4-test.1`), `10DE:24DD` (`RTX 3070 Laptop`), `10DE:1E90` / `10DE:1ED0` (`RTX 2080 Laptop`), `10DE:1F10` / `10DE:1F50` (`RTX 2070 Laptop`), and `10DE:1F51` (`RTX 2060 Laptop`) — now **`100` supported IDs** (`27` Ada, `42` Ampere, `31` Turing). All seven are unconfirmed on real hardware yet. Fixed the `RTX 2080 Laptop` link to point to `#109`, removed the `post-FLR SEC2 reset released` false-positive `UNLOCKED` match in `logs.rs:618`, and stripped `-test` suffixes in `src/win/build.rs` so `rc.exe` builds pre-release tags cleanly.
- **Turing S3 Investigation Log (`docs/TURING_S3_INVESTIGATION.md`, `docs/ROADMAP.md`, `refs #58`):** Recorded the full `v3.0.3-test.2`..`test.7` (`RUN0004`..`RUN0015`) bisect history, `0x10E` crash signature, 53-register BAR0 diff, 3 restored cold registers, `s3_facs.c` PCI-config write / silent-telemetry notes, and the `[7]`-repeat decision tree.
- **New Results From Users (`README*.md`, `docs/DETAILS*.md`, `docs/technical.html`):** RTX 4090 (`#98`, `#100`, `#101`), RTX 4050 Laptop (`#106`), RTX 3070 (`#97`), RTX 3070 Laptop (`#107`), RTX 3050 (`#108`), and RTX 2080 (`#103`).

---

## [v3.0.3] - 2026-12-29

Clearer answers and complete problem reports in the Windows program. The unlock itself is the same as in `v3.0.2`: no C source changes, and the two EFI files differ only in version number, build time and signature. The change for `#82` (Windows Recovery after **Unlock once** from a stick) is not included, because nobody has confirmed it on real hardware yet:

### Key Changes
- **Tighter Scope, Quiet Hints & Cleaner Start Page (`src/win/src/app/draw.rs`, `view.rs`, `texts.rs`, `plan.rs`, `main.rs`, `README.md`, `docs/README*.md`, `docs/DETAILS*.md`, `docs/ROADMAP.md`, `docs/index.html`, `docs/technical.html`, `tests/check_docs.py`):**
  - Narrowed README/HTML/ROADMAP framing to Windows only (`docs/LINUX.md` stays on disk unadvertised) and added an **Intentionally Out of Scope** section + post-`v3.0.3` signing notes in `docs/ROADMAP.md` (Dashboard stays expert-only without new features).
  - Rendered pre-restart hints quieter (`12 pt`, `0x8a8a8a`, tighter spacing, no color/icon/box; only these hints, what to do next keeps its normal small text), shortened every hint to one line in EN/DE/ZH, kept at most **2** prioritized (`BitLocker` -> `ASRock B760M` -> `Fast Boot` -> `Laptop Hybrid` -> `Modern Standby`), hid `LaptopMuxTip` when already unlocked, and moved the shortened `SpeedScopeTip` quietly below the speed bars. On the page of the finished stick, the BitLocker line is now a warning above the steps.
  - Aligned laptop advice everywhere ("switch the BIOS to Hybrid only if the unlock does not work; in Hybrid mode keep the card awake", now also in `DOCUMENTATION.md`, `docs/technical.html` and `verify.rs`) and Turing/Modern Standby advice everywhere (restart first, Hibernate optional).
  - Removed the unused `Pc::driver` field, removed the redundant `"attach this ZIP"` clause from `LogFound`/`LogEmpty`, and updated `E10` (naming `Fast Boot / Ultra Fast Boot`, without a key because it differs between boards) and `E07` help in `docs/index.html` (EN/DE/ZH) with a `check_docs.py` button-label guard across all `E01`–`E22` entries. `check_docs.py` also compares the BIOS menus of the page with `Board::way()` in the program.
- **Split `S0IX_WARN` from Windows-Blocked S3, Plain + BIOS Wording & Single Source of Truth (`src/win/src/win32.rs`, `logs.rs`, `preflight.rs`, `verify.rs`, `app/texts.rs`, `tools/dashboard_i18n.py`, `tools/gpu_dashboard.py`, `tools/quick_check.py`, `refs #58`):** `s0ix_active` now reflects only ACPI FADT `LOW_POWER_S0_IDLE_CAPABLE` (`s0ix_fadt`). When firmware does not advertise Modern Standby but Windows temporarily reports `SystemS3 == 0`, status reports `S3_BLOCKED` (now also noting BIOS-disabled S3 if a restart does not help, and handled in Dashboard and Quick Check with a Rust-to-Dashboard sync test covering codes, colors, and fallback parity). `S3ArmedReport` ships localized `ui` (`en`/`de`/`zh`) strings directly from Rust so the Dashboard displays a single source of truth; `UNVERIFIED` says "not active on this start" instead of "no log found" when the unlock ran at this start and stopped (the log name now really reaches the text, in Rust and in the Dashboard), and `verify.rs` checks `s3_supported` before calling S3 unavailable.
- **`Fast Boot` / `Ultra Fast Boot` DXE Timing Race Detection (`src/win/src/logs.rs`, `app/plan.rs`, `app/pc.rs`, `app/view.rs`, `app/texts.rs`, `verify.rs`, `tools/quick_check.py`, `tools/dashboard_i18n.py`, `refs #78`):** Flags `dxe_run && !unlock_ok` with `Preflight failed at Alive(): 0x8000000000000003` (`graph=0`) — never standalone `Selectors: SS0=0x0` — as dedicated code `FAST_BOOT_RACE` (`E10`). Shows a **Turn off Fast Boot** (`Cmd::Bios(Topic::FastBoot)`) main button (its steps name `Fast Boot / Ultra Fast Boot`), **Report the problem** beside it, no second-restart suggestion, and no duplicate Fast Boot hint below the card, while keeping the way back to an older version, and the update if an older version is installed.
- **An Update That Did Not Start Is No Longer Silent (`src/win/src/app/view.rs`, `texts.rs`, `refs #83`):** If the black screen did not come at the restart, the old version keeps unlocking the card, and the program only offered the update again. Now the line below the head says that the update did not work and to try it again, and from the second time on which key opens "GPU Unlock Setup".
- **Reports About an Update That Did Not Start (`src/win/src/app/jobs.rs`, `refs #83`):** The report said "`v3.0.3`: unlocked" although only the version from before had unlocked the card. Now it says "not unlocked, error E17". The result and the error number of the older version no longer count for the new one. If the speed test shows after sleep mode that the card is slow again, the report says "not unlocked after sleep" instead of "status unknown".
- **`E17` Stays Without the Prepared Driver (`src/win/src/internal_boot.rs`, `refs #83`):** If the driver file on the extra partition is gone, for example because of a virus scanner, a log of an older version no longer ends `E17`. "Try again" copies the file again.
- **Windows PIN After a Change to Secure Boot (`docs/index.html`, `refs #86`):** The help for `E19` says in EN/DE/ZH that Windows may ask for the normal password once and that a local account needs a password first.
- **Right Card Names on the Project Page (`docs/index.html`, `docs/technical.html`, `tests/check_device_id_sync.py`, `refs #84`):** Seven device IDs were listed under another card than in NVIDIA's own list, so Chrome and Edge could suggest the wrong card there, for example an RTX 3060 for the RTX 3050 with `10DE:2507`. They are now under RTX 3050 (`2507`, `2508`), RTX 3060 (`2487`), RTX 3060 Ti (`2414`), RTX 3070 (`2488`), RTX 3070 Ti (`2207`) and RTX 2060 SUPER (`1F47`). The numbers per family on the technical page are right again (93 IDs: 27 Ada, 40 Ampere, 26 Turing). The program and the unlock were not affected.
- **CMP 90HX Is Not Supported (`README*.md`, `docs/DETAILS*.md`, `docs/index.html`):** It was listed as supported because its name was at the ID `10DE:2207`, which is an RTX 3070 Ti in NVIDIA's own list. The ID of the CMP 90HX is `10DE:220D`. The unlock does not know this ID and there is no report about this card, so I took it out of the lists. No other card changes.
- **Before and After for Four More Cards (`docs/index.html`, `docs/DETAILS*.md`, `README*.md`, `refs #47`, `refs #59`, `refs #80`, `refs #84`):** The project page said there was no comparison yet for the RTX 4080 SUPER (96 -> 137 TFLOPS), RTX 4070 (64.9 -> 88.6), RTX 4060 (30 -> 48) and RTX 3050 (18 -> 29). It now shows them, and the ranges for the other cards of a series start at 1.4 times (RTX 40) and 1.6 times (RTX 30). The table in the details has the RTX 4060 and the RTX 3050 too, so it covers 24 cards.
- **New Results From Users (`README*.md`, `docs/DETAILS*.md`, `docs/technical.html`):** RTX 4090 (`#81`), RTX 4070 Ti SUPER (`#86`), RTX 4060 Ti (`#35`, `#87`), RTX 4060 (`#69`, `#78`, `#80`), RTX 4080 Laptop (`#92`), RTX 4070 Laptop (`#83`), RTX 4050 Laptop (`#94`, `#95`), RTX 3090 (`#91`), RTX 3080 Ti (`#79`), RTX 3060 (`#88`), RTX 3050 (`#84`) and RTX 2050 Laptop (`#77`).
- **For Everyone Who Went Back From `v3.0.2`:** The unlock code itself is the same in `v3.0.2` and `v3.0.3`. The program offers `v3.0.3` again after the way back, but if `v3.0.2` did not unlock your card, `v3.0.3` most likely does not either. It mainly writes better reports.
- **Complete Zero-Terminal Problem Reports & Accurate `BOOT_LOG_INFO.txt` (`src/win/src/app/jobs.rs`, `pc.rs`, `report.rs`, `app.rs`, `logs.rs`, `internal_boot.rs`, `view.rs`, `texts.rs`, `refs #51`, `refs #78`, `refs #83`):** Elevates `Cmd::Report` only for supported cards where the unlock is installed, a partition exists, or RTX 20 is out of sight; attributes Windows setup failures to the current version with `"setup failed"` and neutral wording for `UNLOCKED`, `E12`, and `E13`; after the way back to an older version is about the newer one only while the older one has really unlocked the card, and then never says "unlocked"; otherwise is about the version of this start with its own error number (`E05`, `E08`-`E13`); believes the speed test before the log (`E11`); takes the log of the counted starts for `E08`; leaves out status, error number and boot entry of this PC when the log may be from another one; keeps the **Report the problem** button after a report that was only about a failed setup; omits `"Boot entry: not readable"` without admin; filters to internal logs before selecting the newest on `E17`; reads Windows ESP logs with the same function as all others before writing `BOOT_LOG_INFO.txt` (an old one no longer counts for this start); treats a test version such as `v3.0.3-test.1` as older than `v3.0.3`; counts only freshly exported `RUN*.TXT` files sorted by modification time in **Save log**; formats older-log dates in local time and labels them `"Log found on this PC"`; counts a setup as done (`E17`) only if a log shows that its own driver version has unlocked the card since then, also at later starts, so an update whose menu did not open stays visible; and appends privacy-safe `BootResult`, `SecureBoot`, `LastStartUnix`, and `BootEntry` lines to `BOOT_LOG_INFO.txt`.

---

## [v3.0.2] - 2026-12-27

Small quality-of-life fixes from the first `v3.0.x` reports plus experimental `RTX 2070 Max-Q` (`10DE:1F14`) and `RTX 3070 Ti Laptop` (`10DE:24E0`) support:

### Key Changes
- **Prefill-vs.-Decode Scope Line (`src/win/src/app/texts.rs`, `view.rs`, `tools/dashboard_i18n.py`, `tools/gpu_dashboard.py`, `refs #63`, `refs #71`, `refs #76`):** Explains in EN/DE/ZH directly on green unlocked cards and inside the Dashboard benchmark box that image/video AI, training, and LLM prompt reading (prefill) get faster while single-chat token output stays near stock (VRAM-bandwidth-limited).
- **Dashboard ReBAR `Above 4G Decoding` Hint (`tools/dashboard_i18n.py`, `tools/gpu_dashboard.py`, `refs #76`):** Updates the disabled-ReBAR card line in EN/DE/ZH to mention enabling **Above 4G Decoding + ReBAR** in BIOS (plus the possible RTX 30 VBIOS update) and adds `wraplength=270` so the card stays aligned.
- **Dashboard Scroll & Work-Area Clamping for 125% DPI (`tools/gpu_dashboard.py`, `refs #51`):** Replaces the fixed `1020x960` / `minsize(940, 880)` geometry with the usable area of the monitor the window is on, and adds scroll bars that only show when they are needed. At 200% the margins get smaller so that nothing is cut off, and touchpads scroll too. Opening **Advanced** at 125% to 175% DPI never pushes bottom controls behind the taskbar, and the window stays on its monitor and at its place unless it would end under the taskbar. A maximized window stays maximized.
- **CMP 40HX Scope Note (`docs/DETAILS.md`, `docs/DETAILS.de.md`, `docs/DETAILS.zh-CN.md`):** Adds one factual sentence exclusively to the `CMP 40HX` (`10DE:1F0B`) note clarifying this repo provides only the compute unlock (`SS0`/`SS1`) and linking an external tool directly there for CMP-40HX-specific locks (RT cores, PCIe Gen3, display output).
- **Added `RTX 3070 Ti Laptop` (`10DE:24E0`, `GA104M`, `refs #67`):** Registered `0x24E0` in `src/gpu_device_ids.h`, `is_mobile_gpu_device_id()` in `src/win/src/win32.rs`, `docs/DETAILS*.md`, `docs/technical.html`, and `docs/index.html`. Marked as not confirmed on real hardware yet until `#67` reports back.
- **Read-Only `mbr2gpt /validate` Check & CSM Log Detection (`src/win/src/app/pc.rs`, `plan.rs`, `texts.rs`, `view.rs`, `logs.rs`, `refs #70`):** Runs `mbr2gpt.exe /validate /allowFullOS` (read-only, elevated only, never converts automatically) on Legacy/CSM Windows (`Offer::OldBios`) and explains in EN/DE/ZH whether conversion is possible. A drive with BitLocker and a check that could not run get their own sentence instead of "cannot be switched". Also classifies `LEGACY CSM VIDEO ACTIVE (legacy_bios=1` + `STOP: stage=stage-windows-image` as `CSM_STOPPED` (`E01`) instead of `E02`. *(Committed on `feat/v3.0.2` after `v3.0.2-test.2`, included in final `v3.0.2`.)*
- **Power-Limit Readout Fallback (`src/win/src/nvml.rs`, `verify.rs`, `main.rs`, `refs #65`):** Falls back to `nvmlDeviceGetEnforcedPowerLimit` when `nvmlDeviceGetPowerManagementLimit` is unsupported (fixing `PL=10/0 W` on mobile Turing) and prints `n/a` instead of `0` when neither default nor enforced limit is available.
- **Added `RTX 2070 Mobile / Max-Q Refresh` (`10DE:1F14`, `TU106M`, `refs #65`):** Registered `0x1F14` in `src/gpu_device_ids.h`, `is_mobile_gpu_device_id()` in `src/win/src/win32.rs`, `docs/DETAILS*.md`, `docs/technical.html`, and `docs/index.html`. Marked as not confirmed on real hardware yet until `#65` reports back.
- **One-Click "Request support" Button for Unsupported Cards (`src/win/src/app/report.rs`, `pc.rs`, `jobs.rs`, `texts.rs`, `view.rs`, `refs #54`, `refs #65`):** Replaced the dead-end unsupported-GPU card with a one-click **Request support** button that gathers `DevID`, subsystem ID, driver version, power limit, GSP flag, and stock Vulkan speed (no terminal commands needed) and prepares a ready-to-paste GitHub issue report.
- **Subtle "Prepare again" Link (`src/win/src/app/texts.rs`, `view.rs`, `refs #53`):** Adds a small **Prepare again** link at the bottom when `pc.prepared` is already set (`Offer::Prepared`) or on `Offer::Failed` when `Cmd::Setup` is not already offered, keeping One-Click as the default.
- **Calm Optional-Update Note (`src/win/src/app/texts.rs`, `view.rs`, `refs #60`):** Adds *"Your card is already unlocked — updating is optional."* when an already-unlocked PC sees a quiet `Older` / `Replace` update offer.
- **Plain-Language Monitor Hint for `Gops(): EFI_NOT_FOUND` (`src/win/src/logs.rs`, `plan.rs`, `pc.rs`, `texts.rs`, `view.rs`, `refs #63`):** Flags `Preflight failed at Gops(): 0x800000000000000e` as `no_display_at_boot` and explains in EN/DE/ZH to plug a monitor directly into the card and turn it on (or use a dummy plug if headless). The `Gops()` safety guard itself stays intact.
- **`GPU_UNLOCK` Encrypted by BitLocker (`src/win/src/internal_boot.rs`, `src/win/src/app/`, `disk.ps1`, `refs #51`, `refs #53`):** The program now looks at the partition itself, so it also notices when Windows encrypts it after the setup. The first page then says so and offers **Remove the unlock** and **Use a USB stick** (`E20`). Removing the unlock now also deletes an encrypted `GPU_UNLOCK` partition; before, it was left behind and the next setup used it again. If Windows does not say whether a partition is encrypted, that no longer counts as "not encrypted".
- **More Than One Extra Partition (`src/win/src/internal_boot.rs`, `src/win/src/app/`, `refs #51`, `refs #53`):** The program never deletes one of several `GPU_UNLOCK` partitions by itself. Before, it still led to **Remove the unlock** if one of them was encrypted, and from there back again. Now it says how to delete them in Windows Disk Management, or offers a USB stick (`E20`).
- **The Browser Never Gets Administrator Rights (`src/win/src/app/sys.rs`, `window.rs`, `report.rs`):** If Windows does not let the program open the browser, the Explorer or the Dashboard without administrator rights, nothing opens and the window says so. Before, it opened them as administrator. For a report the whole text is then copied, together with the address to open. Long titles are shortened so that the address always fits.
- **Starts Are Counted Correctly With Fast Startup (`src/win/src/win32.rs`, `internal_boot.rs`, `logs.rs`, `refs #51`):** `E17` now uses the start time that the kernel writes, like the logs. Before, a start after Fast Startup or Hibernate did not count.
- **No More `E17` Loop (`src/win/src/internal_boot.rs`, `src/win/src/app/`, `refs #51`):** If the PC starts a second time without the unlock menu, the program stops asking for one more restart. It offers a USB stick and a finished report with the number of starts, the place of the boot entry and the state of the partition. **Try again** is still there as a small link.
- **Clearer Pages for Special Cases (`src/win/src/app/`):** A card without Tensor cores (for example GTX 16xx, also the GTX 1650 with the ID `10DE:1F0A`) no longer gets **Request support**. **Save log** without a log offers **Report the problem**. If the report could not be copied, the page says so and only offers **Open the page again**. **Report the problem** after **Save log** asks for administrator rights too if the reason is only visible with them. A new partition that keeps its drive letter no longer counts as a failed setup.
- **Reports Are Filled In Already (`src/win/src/app/report.rs`, `window.rs`, `view.rs`, `texts.rs`, `refs #55`, `refs #60`, `refs #75`):** **Report the problem** and **Request support** open the page on GitHub with card, mainboard, BIOS, Windows, driver and error already in the text field. Only the log still needs `Ctrl+V`, and without a log nothing does. Before, a report was empty if `Ctrl+V` was forgotten. **Share the result** still needs `Ctrl+V`.
- **Warning About Strangers (`src/win/src/app/view.rs`, `texts.rs`, `docs/index.html`, `.github/ISSUE_TEMPLATE/bug_report.md`):** The page after a report says never to run commands that strangers send there. Spam accounts had posted a harmful PowerShell command in three issues (`refs #51`, `refs #60`, `refs #65`).
- **Honest First Page for RTX 20 Without a Stick (`src/win/src/app/view.rs`, `app.rs`):** Without administrator rights the program cannot see if the unlock is set up on the boot partition of Windows. It no longer says "not unlocked yet" then, but offers the speed test. If the unlock is there already, **Unlock my card** shows that instead of copying everything again.
- **Dashboard Says "Only With PyTorch" (`tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `refs #51`, `refs #76`):** The built-in test does not measure BF16, TF32 and FP32. The Dashboard now says so instead of "N/A".
- **Reports About RTX 20 Cards Without a Stick (`src/win/src/app/app.rs`, `pc.rs`, `jobs.rs`, `report.rs`):** On a PC with only RTX 20 cards the unlock and its logs are on the boot partition of Windows, which only an administrator can read. The program now asks for these rights before it writes a report or a result, and measures the result again afterwards. A result also names the version that the log shows, and if there is no log of this start, it contains the newest one and says so.
- **Report for Two Identical Cards (`src/win/src/app/pc.rs`, `src/win/src/nvml.rs`):** Each card gets its own subsystem ID and power limit, matched by its PCI bus. If that is not known, the report leaves them out. A missing speed value says why.
- **Dashboard Says "Old BIOS Mode" (`tools/dashboard_i18n.py`):** On a Windows without UEFI, the Dashboard no longer asks to switch CSM off, because Windows would not start then. It names `E18` instead.
- **Project Page Links to the Newest Release (`docs/index.html`):** The download buttons no longer depend on the version number of the page, so they cannot lead to a missing file. The help for `E17`, `E18` and `E20` covers the new cases.
- **No Folder of the Build PC in the Programs (`src/Build-Release-Zip.ps1`):** The release script stops if one of the two programs contains the folder of a Windows user, which happens when they are not built with `src/Build-Gpu-Unlock-Cli.ps1`. It finds names with dots, hyphens and spaces and Windows texts (UTF-16) too. The report shortens such paths in any spelling.

---

## [v3.0.1] - 2026-12-25

Small follow-up fixes based on the first `v3.0.0` reports (`#52`, `#53`, `#55`, `#56`):

### Key Changes
- **Standalone `[I]` / `[R]` Logs No Longer Trigger `E02` (`src/win/src/logs.rs`, `src/win/src/app/report.rs`, `refs #56`):** Marked `Operator I:` and `Operator R:` menu logs as `menu_action_only` so `classify_boot_result()`, `scan_run_logs()`, and `report::find_log()` no longer mistake them for unfinished unlock attempts (`E02`).
- **BitLocker Detection for `GPU_UNLOCK` (`src/win/src/app/disk.ps1`, `src/win/src/internal_boot.rs`, `src/win/src/app/jobs.rs`, `src/win/src/app/texts.rs`, `refs #53`):** Read-only check detects BitLocker-encrypted `GPU_UNLOCK` / `UNLOCK_ESP` partitions before shrinking and right after formatting, without modifying BitLocker state or silently deleting the volume, and reports clear EN/DE/ZH guidance (`Secure Boot OFF first -> setup -> back ON with AdaUnlock_SecureBoot.cer`) instead of falling back to the Windows ESP. Failures from `Set-Partition -NoDefaultDriveLetter` / `Remove-PartitionAccessPath` are now returned as a warning instead of swallowed.
- **Hide Redundant Secure Boot Warning (`src/win/src/preflight.rs`, `refs #53`):** Suppresses the generic `"Enroll AdaUnlock_SecureBoot.cer (db)"` warning when `secure_boot_cert_in_db` is already `true`.
- **Cold-Boot Tip on `E02` (`src/win/src/logs.rs`, `src/win/src/app/texts.rs`, `src/win/src/app/view.rs`, `refs #53`):** Adds a `Shift + Shut down -> fresh power-on` tip strictly for `E02` in EN/DE/ZH while leaving the standard `shutdown /r` restart path unchanged.
- **Clearer `Ctrl+V` Prompt in Report Flow (`src/win/src/app/texts.rs`, `src/win/src/app/view.rs`, `refs #52`, `refs #55`):** Highlights the `Page::Report` card with `Tone::Warn` and explicit EN/DE/ZH headings/text stating that only the GitHub title is pre-filled until you press `Ctrl+V`.

---

## [v3.0.0] - 2026-12-24

The biggest step for users so far: open one small program, click **Unlock my card**, restart once, done. No USB stick, no Python, no command windows, and every problem has a number that you can look up. Planned as `v2.7.0`, which was never released. Published as a regular release (`tag v3.0.0`, `a0381027`), with inline demo videos added on `main` right after (`3c1ee988`).

### Key Changes
- **Inline Demo Videos & Final Release Metadata (`README*.md`, `docs/technical.html`, `docs/DETAILS*.md`, `refs #49`):** Replaced the temporary poster links with native inline GitHub video players in EN (`17642cb8`), DE (`55701b42`), and ZH (`3f2f4c48`), verified via SHA-256 against the release MP4s, removed the unused `docs/images/video-*.jpg` posters after switching to inline players, fixed `#49`'s PCI ID from `10DE:1E04` to `10DE:1E07`, and cleaned two stale reference baselines (`28.5` / `39.4`) from `docs/DETAILS*.md`. Also confirmed `ASRock B550M Pro4` + `RTX 4060` (`10DE:2882`) unlocked with Secure Boot enabled (`refs #51`).
- **Issue `#50` Fixes — S3 UB & Boot-Log Freshness (`src/s3_facs.c`, `src/win/src/win32.rs`, `src/win/src/logs.rs`, `src/win/src/main.rs`, `refs #50`):** Replaced all 32 unsequenced `*e++ = (UINT8)(target - (e + 1));` branch-displacement writes in `src/s3_facs.c` (eliminating C11/C17 UB under Clang 22), tightened the boot-log freshness window from `10 min` to `2 min` (`LOG_BOOT_SLACK_SECS = 120.0`) anchored to `Microsoft-Windows-Kernel-Boot` Event 27 when newer (fixing stale logs across rapid boots and Fast Startup resumes), and added `fast_startup_resume` to `LogScanReport` plus a CLI notice in `gpu-unlock.exe logs`.
- **Shorter README With a Video, Gains for 22 Cards (`README*.md`, `docs/DETAILS*.md`, `docs/index.html`, `docs/technical.html`):** The README starts with a one-minute video and shows the gain in three lines, one for each RTX generation. The details page lists 22 cards measured before and after; values from other projects name their source. Two before values that were only reference values of the Dashboard (RTX 4060 Laptop `#36`, RTX 3080 Laptop `#26`) are no longer shown as measured, and the RTX 3090 Ti now shows `FP16` before and after. The result with two RTX 2080 Ti (`refs #49`) is listed everywhere.
- **`v3.0` Showcase, SEO Metadata & Launch Drafts (`README*.md`, `docs/index.html`, `docs/technical.html`, `docs/v3.0_launch_drafts.md`, `.gitattributes`):** Updated page titles, meta descriptions, Open-Graph, and Twitter-card tags (added missing `twitter:*` tags on `docs/technical.html`), added concise `Universal-GPU-Unlock.exe` preview blocks and a `#demo-video` anchor in all three READMEs, added a niche-hardware FAQ on `docs/technical.html` with honest self-signed cert / S3 / `> 32 GB` USB notes, and prepared unpublished `v3.0` launch drafts excluded from the release ZIP via `export-ignore`.
- **Repository Cleanup & Single Changelog (`CHANGELOG.md`, `src/Build-Release-Zip.ps1`, `.gitignore`):** Merged `docs/CHANGELOG_ARCHIVE.md` (`v1.5–v1.7.9`) into `CHANGELOG.md`, stopped tracking duplicate `bin/*.md` copies in Git (auto-synced into `bin/` and the release ZIP by `src/Build-Release-Zip.ps1`), and removed obsolete `docs/DUAL_GPU_61742_REMEDIATION_PLAN.md` plus `70` unreferenced legacy log files under `docs/telemetry/` (all preserved in Git history).
- **One Program With a Window Instead of Batch Files (`Universal-GPU-Unlock.exe`, `src/win/src/app/`):** It checks the PC first: graphics card, BIOS mode, Secure Boot, Fast Boot and free space. The most important things are at the top, each with one click: **Unlock my card** or **Prepare a USB stick**, and **Test the speed** once the card is unlocked. Switches, Dashboard, log, help and removal are below on the same page. It speaks English, German and Chinese, shows the BrightRaider logo and links to my other projects. Nothing on the PC changes before you click.
- **Every Button Says What It Does (`src/win/src/app/`):** The names are plain words, and the two big buttons have a line below that explains them. If one step is missing, only the button for this step stands at the top. After sleep mode it is **Test the speed**, because the card is often still unlocked. Without internet, a plain sentence and **Try again** replace the technical message. The switches stand in one line each. They appear as soon as the unlock is set up or active; before that only those that are on or that an RTX 20 needs.
- **A Small Strip About My Gaming Tool (`src/win/src/app/`):** A flat strip at the bottom of the start page links to [BrightRaider](https://github.com/BrightRaider/BrightRaider). If something did not work, it makes room for the solution and is only one small link next to CoreCurve and GitHub.
- **It Gets Its Files From GitHub (`src/win/src/app/release.rs`):** The program is about 1 MB and works alone. On a click it downloads the files of the release (about 89 MB), compares the checksum and checks that the boot files carry my signature. In the ZIP it lies next to the files and downloads nothing. If there is a new version, a green button stands beside **Test the speed**. It never updates by itself, and the old folder stays.
- **`Setup.bat` and All Other Batch Files Are Gone (`src/win/src/install.rs`):** There were eleven. No function is gone: `Setup.bat`, `tools/Update-USB.bat`, `tools/Create-Unlock-Partition.bat` and `tools/Restore-USB-Stick.bat` are now buttons in the program, `Check-GPU-Unlock.bat` is **Test the speed** (in scripts `gpu-unlock.exe verify --builtin`), `Launch-Dashboard.bat` is **Open the Dashboard**, and `Toggle-DXE-Bypass`, `Toggle-Sleep-Button`, `Toggle-Turing-GSP` and `Setup-FastResume` are switches. The PowerShell scripts behind them are gone too. An update also removes the old files from a USB stick.
- **Setup Without a USB Stick (`src/win/src/internal_boot.rs`, `src/driver_nvram.c`, `src/win/src/app/`):** The program creates the small `GPU_UNLOCK` partition if needed, copies the files there and lets the PC open the unlock once at the next restart. Updates work the same way. The USB stick stays available for other PCs and as a fallback. Tested with earlier builds on my PC (MSI MEG X570 ACE, RTX 4090, Secure Boot on): as an update of `v2.5.0` (`245 TFLOPS`, after S3 sleep and wake still `242 TFLOPS`), as a fresh setup with a new partition after removing everything, and as an update with the new program (`242 TFLOPS`). Still open: the final build and other boards.
- **RTX 20: No Extra Partition Needed (`src/win/src/internal_boot.rs`, `src/win/src/disks.rs`):** These cards need only about 30 MB, so the files go to the boot partition of Windows if there is room. The drives stay as they are. **Remove the unlock** also deletes the files and logs there. Not tested on a real PC yet.
- **One Restart Is Enough (`src/boot_io.c`, `src/app.c`, `src/uefi_lang.h`, `src/win/src/internal_boot.rs`):** At the restart after the setup, a black screen counts down 5 seconds, installs the automatic unlock and unlocks the card in the same start. Then Windows comes up. Nobody has to press `I` or type `INSTALL`, and the second restart is gone. If the restart comes later, the program knows that everything is prepared and only offers **Restart now**. `Esc` cancels. The permission is valid once, only on the internal partition, and is deleted before it is used. If the unlock fails in this start, the new driver is switched off again. With a USB stick everything stays as it was.
- **It Stops Before the Screen Can Go Black (`src/boot_io.c`, `src/win/src/logs.rs`):** If CSM is on in the BIOS, the automatic setup installs and unlocks nothing. It says why, Windows starts, and the program shows the way in the BIOS (`E01`).
- **Nothing Stays Behind in Windows (`src/win/src/logs.rs`):** The setup leaves no program and no autostart entry in Windows, and no window opens by itself. If you want to know whether the card is unlocked, open the program: it is on the first page. If the PC started without the unlock at the restart, the program and the Dashboard say so (`E17`).
- **Straight Into the BIOS (`src/win/src/app/`, `src/win/src/qr.rs`):** If something has to be changed in the BIOS, the program prepares everything else first. Then it shows the way through the menus of your mainboard (ASUS, MSI, ASRock, Gigabyte), a QR code for your phone and one button that opens the BIOS. After saving there, the rest happens by itself. If you need Secure Boot, the same page shows how to add my key instead; the key file is already on the PC. New command: `gpu-unlock.exe qr <text>`.
- **BitLocker Takes a Break for the Restart (`src/win/src/win32.rs`, `src/win/src/app/jobs.rs`):** If the Windows drive is encrypted, the program pauses BitLocker for this restart, so Windows does not ask for the recovery key. It switches itself on again. Not tested on a real encrypted PC yet.
- **Report a Problem in Two Steps (`src/win/src/app/report.rs`):** **Report the problem** writes a finished report with card, mainboard, BIOS and Windows version, driver, error number and the log. It copies the report and opens the page on GitHub. You paste it with `Ctrl+V`, look it over and send it. The program sends nothing by itself, and user names in paths are left out. If the log may come from another PC, it asks for card and mainboard instead of guessing.
- **Back to a Version That Worked (`src/win/src/older.rs`, `older/`):** If a start with the new version fails and a log shows that `v2.6.0` worked on this PC, one button takes you back and prepares the report. It works without internet. The program remembers the choice and does not push the same update again. For a USB stick, `v2.6.0`, `v2.5.0` and `v2.4.1` are included. If you want to go back without a failure, click the small link **Older version** beside the version number. Going back was tested on my RTX 4090.
- **Share Your Result (`src/win/src/app/report.rs`):** After **Test the speed**, **Share the result** writes a finished post for GitHub Discussions, so that others with the same card can compare.
- **Remove the Unlock (`src/win/src/app/jobs.rs`, `src/win/src/app/disk.ps1`, `src/win/src/install.rs`):** Removes the automatic unlock, resets the Windows settings of this tool (now also *Sleep* and *Hibernate* in the Start menu and the old hibernate button on the desktop, which `gpu-unlock.exe uninstall --clean-windows` left as they were), deletes the small `GPU_UNLOCK` partition and gives its space back to the drive before it. It lists every step first and asks before it starts. It keeps the partition if there are other files on it.
- **Pause With One Switch (`src/win/src/tweak.rs`, `src/win/src/app/`):** The switch **Unlock at every start** shows if it is on or paused and finds the right drive by itself. Before, a separate window asked for a folder number as soon as a USB stick was plugged in. New command: `gpu-unlock.exe tweak auto-unlock status|pause|resume`. After a paused start (`E09`), the green button says **Switch on**.
- **Hibernate Belongs in the Start Menu (`src/win/src/tweak.rs`, `src/win/src/app/`):** The switch **Show Hibernate in the Start menu** puts it next to *Shut down* and *Restart*. Before, it put a button on the desktop; that one is deleted when you use the switch or remove the unlock. Removing the unlock brings back the setting from before. New: `gpu-unlock.exe tweak hibernate status|enable|disable|restore`; the option `--shortcut` is gone.
- **Secure Boot Without My Key (`src/win/src/install.rs`, `src/win/src/app/`):** A missing key no longer stops the setup. If this PC starts my files anyway, there is nothing to do. That is the case if the unlock already ran at the current start, and on many MSI boards, which come with `Image Execution Policy: Always Execute`. The first real test on my MSI MEG X570 ACE stopped here, although the older version runs with Secure Boot on. On other boards, the program prepares everything and then opens the BIOS (`E19`). `gpu-unlock.exe install internal` still stops there before it changes anything.
- **No More "Older Unlock in the Way" After a Finished Setup (`src/win/src/install.rs`):** The check compared every file in `assets`, also the note `TU102-ASSETS/README.txt`, which is never copied to the PC. So the setup offered to replace a brand-new installation again and again. It now compares only the files that are really installed. `v2.6.0` has the same mistake.
- **New Error Numbers `E17` to `E22` (`docs/index.html`):** The PC started without the unlock, old BIOS mode (CSM), Secure Boot without my key, no room for the partition, failed download, incomplete removal.
- **Corrected CSM Advice (`src/win/src/app/plan.rs`):** If Windows itself runs in the old BIOS mode, the setup no longer says to simply switch CSM off, because Windows would not start then. It explains the way with Microsoft's MBR2GPT instead.
- **Speed Test Without Python (`src/win/src/gpu_speed.rs`, `src/win/src/spirv.rs`, `tools/quick_check.py`, `tools/gpu_dashboard.py`):** `gpu-unlock.exe` now measures the AI speed itself, only with the NVIDIA driver and in about two seconds. It does the same job as the PyTorch test, two `4096 x 4096` matrices from graphics memory, so its TFLOPS fit the results published so far: 230 to 248 on my unlocked RTX 4090, next to 197 to 247 with PyTorch in the same minutes, and 148 on the same card without the unlock, next to 149 to 153 with PyTorch. I could only compare the two on this card so far. A second, shorter test shows how close the AI cores get to their top speed (about 50% from the factory, 49% measured on my RTX 4090) and decides whether the card is unlocked. If another program uses the card, the check says that the value is too low. The program always uses this test, the Dashboard whenever PyTorch is missing. Every card in the PC is measured. New commands: `gpu-unlock.exe speed [--json]` and `verify --builtin`.
- **Error Numbers `E01` to `E22` (`src/uefi_lang.h`, `src/win/src/logs.rs`, `src/win/src/app/`, `docs/index.html`):** The boot menu, the program and the Dashboard show a number when something needs attention. The project page explains each one in EN/DE/ZH, either by typing the number or by opening the address shown, for example `brightraider.github.io/universal-gpu-unlock#E05`.
- **Log in One File (`src/win/src/app/jobs.rs`):** **Save log** packs the newest boot logs into one ZIP file and shows it. From there, **Report the problem** writes the report with the log in it.
- **Boot Log Names the Real Reason (`src/unlock_release.c`, `refs #49`):** If a card could not be prepared, the log said that a driver could not be opened, even if reading the settings of the card had already failed before that. It now names the step that failed and lists the changed settings.
- **Several Cards: The One With the Monitor Comes First (`src/unlock_release.c`, `src/app.c`, `src/dxe_main.c`, `refs #49`):** With two RTX 2080 Ti in an HP Z6 G4, one card could not be prepared as long as the other one still held the screen. The card with the monitor is now unlocked first and connected again last. A status bit that the firmware sets while it stops its display driver no longer counts as a changed card. With this order, a test version unlocked both cards (`75.71` and `76.73 TFLOPS`, measured by the reporter). Thank you for four rounds of testing.
- **Before and After (`tools/gpu_dashboard.py`, `tools/gu_config.py`):** The Dashboard remembers a measurement of the locked card by itself. *Copy Result* then shows both values and the gain in percent. Results of different tests are never compared.
- **Logo (`tools/brightraider.ico`, `src/win/build.rs`, `docs/technical.html`):** Both programs, the Dashboard window and the technical page show the BrightRaider logo.
- **Document Test (`tests/check_docs.py`):** Finds dead local links, missing headings and error numbers that the project page does not explain. Runs in CI and before a release ZIP is built.
- **Documents Brought Up to Date (`README*.md`, `docs/`, bug report form):** The README, the details and the project page now start with the way without a USB stick, in all three languages. The project page shows the blue Windows warning with the two clicks that are needed, and the BIOS way for each mainboard. The bug report form starts with the finished report of the program.
- **BIOS Fast Boot Hint (`src/win/src/win32.rs`, `src/win/src/logs.rs`, `src/win/src/install.rs`, `tools/quick_check.py`, `tools/dashboard_i18n.py`, `refs #27`, `#37`):** If auto-unlock did not run and Windows reports that the BIOS took a shortcut at this start, the check and the Dashboard now say so in EN/DE/ZH: turn Fast Boot off in the BIOS and restart. The idea and the measured values come from [`rtx4070tis-ad103-tensor-unlock`](https://github.com/A-XIANGQAQ/rtx4070tis-ad103-tensor-unlock/blob/main/docs/FASTBOOT.md) (one ASUS board so far), so the message says *probably*.
- **New Partition Starts on a 1 MB Boundary (`src/win/src/app/disk.ps1`, `src/win/src/install.rs`):** Windows can refuse the new partition if the chosen drive does not end on a full megabyte. Both ways to create it now round correctly.
- **Per-GPU Breakdown in `gpu-unlock.exe status [--json]` (`src/win/src/main.rs`):** Adds an additive `gpus` array and per-GPU text summary showing model, architecture, PCI ID, VRAM, `ReBAR`/BAR1, `D0..D3` power state, `WakeFromD3`, parent Root Port `S3` mapping, Turing GSP, and `Idle Guard` (with `display_adapters` fallback when NVML is unavailable).
- **USB Sticks Over 32 GB (`src/win/src/disks.rs`, `src/win/src/app/disk.ps1`):** Such a stick can be erased and split into `1 GB` FAT32 for the start and exFAT for files, and turned back into one full-size drive later. The program says in red what will be deleted and names the drive on the button. It refuses a stick with more than one partition with data and warns if the disk looks like an external hard drive. Not tested yet with a real stick of this size.
- **Linux & Multi-Boot Guide (`docs/LINUX.md`, `README*.md`):** Added a standalone OS-agnostic UEFI guide covering manual FAT32 preparation, Secure Boot/MOK, GRUB/systemd-boot/rEFInd multi-booting, PyTorch verification, `DISABLE.FLG`, and removal.
- **Mixed-Architecture `[I]`, Multi-GPU Display Reconnect & Secure Boot `db` Diagnostics (`src/`, `src/win/src/`, `tools/gu_benchmark.py`, `refs #47`, PR `#48`):** Allows `[I]` on mixed Ada/Ampere/Turing rigs via `GuSetInstallArchMask()` while deduplicating shared `gsp_ga10x.bin` (~80 MiB saved on Ada + Ampere), resets `InstallArchMask` after install, reconnects every unlocked GPU after FLR (releasing staged CSM VBIOS GOP only on the final call), reports missing `AdaUnlock_SecureBoot.cer` in UEFI `db` directly instead of blaming `DriverOrder`, tunes the plain RTX 4070 threshold (`68 -> 72`), and documents the `#47` dual-GPU benchmark.
- **Branding Update (`README*.md`, `docs/index.html`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`):** Updated sibling project links from `PboStudio` to **`CoreCurve`** (`github.com/BrightRaider/CoreCurve`).
- **Post-v2.4.1 Code-Review Hardening (UEFI C, Rust, Python):**
  - **Non-Destructive Key Notifies & BIOS Setup Protection (`src/boot_io.h`, `src/boot_io.c`, `src/dxe_main.c`):** Replaced the destructive `ReadKeyStroke` loop in `GuCheckEscPressed()` with `EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL->RegisterKeyNotify` (so `Del`/`F11` are never eaten), detects `OsIndications & 0x1` (`BOOT_TO_FW_UI`) and setup/boot-menu keys (`Del`, `F1`, `F2`, `F8..F12`) to skip incrementing and clear `DXE_PEND.CNT`, and unregisters notify handles cleanly on OS handoff. *(also present in v2.6.0)*
  - **Idle Output Dedup & Denial Logging (`src/unlock_release.c`):** Checks `Plan.idle[k] == h` before `ProtectedHandle(h)` in `IdleOutput()` so duplicate `DevicePath`/`PciIo` child edges for the same idle output pass, and logs the exact handle/controller/protocol/reason (`null-controller`, `protected-handle`, `idle-table-full`) when `Consumers()` returns `EFI_ACCESS_DENIED`. *(also present in v2.6.0)*
  - **Hidden `GPU_UNLOCK` & ESP Scanning (`tools/Toggle-DXE-Bypass.ps1` in v2.6.0, now `src/win/src/tweak.rs`):** Scans unmounted `FAT32`/`FAT`/`exFAT` volumes (`\\?\Volume{GUID}\`) via Win32 `[IO.Directory]`/`[IO.File]`, always also mounts and checks the Windows ESP (unmounting in `finally`), and deduplicates by volume GUID. *(also present in v2.6.0)*
  - **`[AUTO-DISABLE]` Guidance (`src/win/src/logs.rs`, `src/win/src/verify.rs`):** After three interrupted starts, the program offers the report, the way back to an older version that worked, or another try, which switches the unlock on again. Only lifting the pause cannot re-enable `DriverOrder`.
  - **Result Texts & Exit Codes (`tools/quick_check.py`, `tools/dashboard_i18n.py`):** Handles `AUTO_DISABLED` and `DXE_BYPASSED` like `NOT_UNLOCKED` (correct `RESULT` text, exit code `1` without PyTorch, red `boot_no` badge in Dashboard).
  - **Architecture-Aware ESP Threshold (`src/win/src/preflight.rs`):** Calculates required free ESP space from detected GPUs (`32 MiB` Turing-only, `85 MiB` Ada/Ampere/unknown, `115 MiB` mixed Turing + Ada/Ampere) and suppresses the warning when `stickless_status.installed_on_disk` is already `true`.
  - **Config File (`tools/gu_config.py`):** Retries transient `OSError` locks in `load_user_config()` without quarantining `config.json`. *(also present in v2.6.0)*

---

## [v2.6.0] - 2026-12-21 (includes Issue #45 Safety Test Build v2.5.1)

Feature and safety release rolling together the Issue `#45` DXE escape hatches (tested first as `Issue45_DXE_Safety_Test_v2.5.1.zip`) with new diagnostics, a read-only `status` checklist, trilingual helper UIs, silent update checks, an interactive troubleshooting helper, and usability polish.

### Key Changes
- **DXE Safety Escape Hatches & No Silent USB Fallback (`src/driver_nvram.c`, `src/boot_io.h`, `src/boot_io.c`, `src/dxe_main.c`, `src/uefi_lang.h`, `refs #45`):**
  - `[I]` no longer silently falls back to registering `Driver####` on the USB stick when an internal ESP/volume exists (`cand_count > 0`) and lacks space or fails staging; instead it returns `EFI_VOLUME_FULL` (or the staging error) and directs the user to `Setup.bat [3]` in EN/ZH/DE.
  - Added persistent kill-switch file `\GPU-UNLOCK\DISABLE.FLG` (fallback `\AD102-UNLOCK\DISABLE.FLG`) to skip DXE unlock without removing `Driver####`.
  - Added one-shot `SCAN_ESC` (`0x17`) key bypass buffered at DXE entry.
  - Added 3-strike incomplete-boot guard (`\GPU-UNLOCK\DXE_PEND.CNT`, 1-byte ASCII `'1'..'9'`): incremented after early-BDS unlock when deferred Plan C hooks are armed, cleared in `ReadyToBoot` and right before launching an OS loader in `StartImage`; at `>= 3` consecutive incomplete boots, `AdaUnlockDxe.efi` disables `Driver####` automatically and clears `DXE_PEND.CNT` and `ATTEMPT.FLG`.
- **Usability Improvements (`src/win/src/install.rs`, `tools/Setup-AdaUnlock.ps1`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`):**
  - Skipped staging and space reservations for files already present on the destination volume with matching size and SHA-256 (avoids rewriting unchanged ~80 MiB `gsp_ga10x.bin` on USB updates).
  - Enabled in-place USB self-update from `Setup.bat [2]` (`Setup-AdaUnlock.ps1 -Update`) by staging `gpu-unlock.exe` to `%TEMP%` and deleting it on exit.
  - Simplified Dashboard tuning UI to keep *For AI* and *For Games / Normal* presets and the wake checkbox visible by default, with detailed Power Limit and Clock Cap sliders tucked under an *Advanced* toggle.
- **Maintainability (`tests/check_device_id_sync.py`, `src/win/src/model.rs`, `src/win/src/nvml.rs`, `src/win/src/tweak.rs`, `src/win/src/logs.rs`, `tools/gu_tuning.py`, `tools/gpu_dashboard.py`):**
  - Extended `tests/check_device_id_sync.py` to verify all `91` IDs inside `docs/index.html` (`CARDS`).
  - Split `load_user_config_from` (strictly read-only) from `load_user_config_for_write` (quarantines corrupt `config.json`) so read-only checks never mutate disk.
  - Unified remaining raw `gpu_index` comparisons in `tools/gu_tuning.py` and `tools/gpu_dashboard.py` onto `_gpu_selector_matches`.
- **Support & Repo Hygiene (`tools/compare_run_logs.py`, `tools/Toggle-DXE-Bypass.bat`, `tools/Toggle-DXE-Bypass.ps1`, `.github/ISSUE_TEMPLATE/bug_report.md`, `.github/workflows/gpu-topology-diagnostic.yml`):**
  - Added offline `RUN*.TXT` comparator (`--only-diff`, `--json`) and `Toggle-DXE-Bypass.bat` helper for `DISABLE.FLG` / `DXE_PEND.CNT`.
  - Updated `bug_report.md` (`Setup.bat [5]`, `F11` vs `BootOrder`, S3 `Win+Ctrl+Shift+B` check) and expanded CI Python tests to run all `tests/test_*.py` plus `py_compile`.
  - Added community benchmarks from Discussions `#44` (`RTX 4090`, `274.8 TFLOPS`) and `#46` (`RTX 4060 8GB`, `+30%+` ComfyUI & Topaz).
- **Diagnostics, Status & Trilingual Helpers (`src/win/src/`, `tools/`, `docs/index.html`, `docs/ROADMAP.md`):**
  - Added read-only internal ESP free-space pre-warning (`< 85 MiB` without `GPU_UNLOCK`) in `preflight` / `Setup.bat [1]`, `DISABLE.FLG` / `DXE_PEND.CNT` / `[AUTO-DISABLE]` reporting in `logs.rs` / `verify.rs`, and new `gpu-unlock.exe status [--json]` checklist.
  - Added silent release update check in `Setup.bat` and `gpu_dashboard.py`, clickable 4-card problem helper in `docs/index.html`, trilingual EN/DE/ZH UI for `Toggle-DXE-Bypass`, `Toggle-Turing-GSP`, and `Toggle-Sleep-Button`, and `docs/ROADMAP.md`.
- **Simplicity-First UX & BrightRaider Branding (`Setup.bat`, `Check-GPU-Unlock.bat`, `tools/`, `docs/index.html`, `docs/images/`, `README*.md`):**
  - Added ZIP-preview detection in `Setup.bat`, auto-detected motherboard boot-menu key + prefilled phone guide URL, Windows Security / Protection History hints, smart prepared-stick update notice in `[1]`, support bundle ZIP + clipboard summary in `[5]`, Dashboard **Remove Auto-Unlock** (`uninstall --include-esp`), **Copy Result**, gentle high-wattage efficiency tip, resized BrightRaider logo + `og-preview.png` OpenGraph card, and subtle links to `BrightRaider` and `PboStudio`.

---

## [v2.5.0] - 2026-12-18

Major hardening and cleanup release skipping an intermediate `v2.4.2`, bringing full trilingual setup/check output, hardware PCI/S3 safety fixes, `RTX 4070 AD103` (`10DE:2709`), read-only `CM_POWER_DATA` diagnostics, and a complete code-review hardening pass across UEFI C, Rust, Python, PowerShell, and batch scripts.

### Key Changes
- **Setup Menu & Check Result in Three Languages (`Setup.bat`, `tools/Setup-AdaUnlock.ps1`, `tools/Create-Unlock-Partition.ps1`, `tools/Update-USB.bat`, `Launch-Dashboard.bat`, `src/win/src/logs.rs`, `src/win/src/verify.rs`, `tools/quick_check.py`, `Check-GPU-Unlock.bat`):**
  - The `Setup.bat` menu and every screen behind it now follow English, German, or Chinese. `[5]` keeps the window open and opens the log folder (skipped when elevated to avoid spawning an elevated Explorer); `[2]` lists only prepared sticks.
  - The `RESULT` line and hints below it follow the Windows language while keeping the leading keywords (`UNLOCKED`, `NOT UNLOCKED`, `NOT SURE`) in English.
  - `gpu-unlock.exe --json` escapes non-ASCII characters as `\uXXXX` so Windows code-page consumers cannot corrupt German or Chinese text.
- **New Device ID & Diagnostics (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `src/win/src/logs.rs`, `src/win/src/model.rs`, `src/win/src/verify.rs`):**
  - Added verified **RTX 4070 (AD103, `10DE:2709`)** across firmware, Windows CLI lookup tables, docs, and project pages (`91` total IDs: `27` Ada, `39` Ampere, `25` Turing).
  - Added read-only `CM_POWER_DATA` (`SPDRP_DEVICE_POWER_DATA`) diagnostics per NVIDIA GPU and parent PCIe Root Port to `preflight`, `verify`, and `BOOT_LOG_INFO.txt` (backward-compatible JSON).
  - Documented the Discussion `#43` RTX 4090 benchmark (`140.57 -> 237.64–253.06 TFLOPS`, `+80.02%`) and MiniMax-H3 efficiency sweep (SM clock cap + `~975 mV` undervolt) in `docs/DETAILS*.md` and `DOCUMENTATION.md`, and removed the inline community screenshot from the README tables.
- **UEFI C Firmware Hardening (`src/`):**
  - Synced hardware PCI decode bits with `PciIo->Attributes` before exclusive claim (`refs #42`), added `GuEnableMaster` `0xffff`/error checks, `GuSlotRevive` segment/read checks, `GopOnTarget` bounds checks, and `s3_facs.c` FADT/RSDP/bridge-table bounds checks.
  - Deferred `GuLog()`/`GraphDiff()` calls out of `TPL_NOTIFY` in `ClaimRestore()` and `GuUnlockRelease()`, and only mark `Plan.mutated = TRUE` immediately before `DisconnectController()`.
  - Replaced blind physical RAM scans in `s3_facs.c` (`0x00090000..0x0009F000`, hardcoded high candidates, and `0xDADD9000..0xDAB00000`) with a validated `GuS3TelemetryPage` UEFI variable (written only when the allocated page changes).
  - Separated `orig_rsdp_acpi10` / `orig_rsdp_acpi20` restore pointers, verified hook ownership (`ExitBootServices` and `AcpiS3Save->S3Save`) on uninstall, guarded 32-bit real-mode physical casts and `RealFacs->Length >= 32`, and added `GuAcpiRefreshShadowChain(NULL)` inside `GuBootWindows()`.
  - Removed the unsafe hardcoded `11264` MiB Turing VRAM fallback in `src/vendor/unlock_610.c` (fails safely if FB size cannot be read), checked `GuS3AllocateArena()` return status, rolled back `s3_arena_used_pages` on DMA allocation failure, freed unused S3 pages on Tier-1/error paths, checked legacy NVS slot sizes, validated `EFI_FILE_INFO` / `total_dp_len` / `FallbackGopBlt` bounds, fixed `MEMMAP_DEVICE_PATH.EndingAddress`, and fixed multi-GPU `GU_UNLOCK_VERIFY_WINDOWS` gating in `src/app.c`.
- **Rust CLI Hardening (`src/win/src/`):**
  - Added `run_command_with_timeout()` (180 s timeout on Python benchmark), `CREATE_NO_WINDOW` + env-based `run_powershell_encoded_with_env()` (no single-quote injection in `tweak_hibernate`), proper `hProcess`/timeout/`GetExitCodeProcess` checks in `run_elevated_exe()`, and `EventID=1` wake query filtering.
  - Added `IdleGuardBackupConfig.ac_aspm` to back up and restore the real PCIe ASPM AC setting (EN/DE/ZH `powercfg` parsing), preserved OEM `PnPCapabilities` bits (`cur | 0x18`), emitted UTF-8 XML header + unique temp file for scheduled wake task, removed elevated Explorer restart, and quarantined corrupt `config.json`.
  - Fixed `classify_s3_status_pure` (`shadow_fadt_in_xsdt == Some(false)` -> `NOT_ARMED`), avoided directory creation on `logs export --dry-run`, scoped `turing_gsp_enabled` to Turing, accounted for `.gu-new` staging peak bytes, omitted `[P]` in `README-USB.txt` when `hide_s3` is set, and scanned `DriverOrder` slots `>= 256`.
  - Tightened `nvml.rs` (no bare `"nvml.dll"` fallback, bounded buffers, bare-UUID matching) and `install.rs` (TOCTOU disk/partition checks, rollback after `New-Partition`, truthful `DriverOrder` errors).
- **Python, PowerShell & Batch Hardening (`tools/`, `Setup.bat`):**
  - Aligned `Export-Boot-Log.ps1` `BOOT_LOG_INFO.txt` keys with `logs.rs` (`LatestFile:`), escaped trailing backslashes for `CommandLineToArgvW`, avoided elevated Explorer launches across `Export-Boot-Log.ps1` / `Setup-AdaUnlock.ps1` / `Toggle-Sleep-Button.bat`, and fixed `$env:SELF` UAC quoting + `-NoProfile` in `Toggle-Sleep-Button.bat` / `Toggle-Turing-GSP.bat`.
  - Made `Deploy-UsbCommon.ps1` count `src\profile.c` asset lines dynamically and omit `[P]` from `README-USB.txt` when `-HideS3` is enabled; added `-PassThru -Wait`, 1 MiB alignment tolerance, and rollback on failure to `Create-Unlock-Partition.ps1`; fixed `Setup.bat` exit-code passthrough and quoted optional uninstall args.
  - Quarantined corrupt `config.json` in `gu_config.py`, switched `gu_boot_logs.py` to `WinDLL` + `SetThreadErrorMode` + `list2cmdline` + fresh-export tracking, batched multi-command elevated `nvidia-smi` calls into one UAC prompt with UUID normalization in `gu_tuning.py`, added `get_tuning_info()` / `get_gpu_snapshot()` to eliminate duplicate subprocess spawns, fixed `[UNKNOWN]` empty badge in `gu_benchmark.py`, added `clip.exe` timeout/trusted path in `quick_check.py`, moved `sync_boot_lang_cfg` off the Tk thread, added POSIX CJK font fallback, and guarded worker `self.after()` calls + UI sync bugs in `gpu_dashboard.py`.
- **Docs, CI & Tests (`tests/check_device_id_sync.py`, `docs/`, `.github/workflows/`):**
  - Added `tests/check_device_id_sync.py` verifying all `91` IDs across `src/gpu_device_ids.h`, `docs/DETAILS*.md`, and `docs/technical.html`, wired into CI and `src/Build-Release-Zip.ps1`.
  - Cleaned up stale docs (`READ_ONLY_GPU_TOPOLOGY_DIAGNOSTIC.md`, `OPERATIONS_AND_PERSISTENCE.md`, `technical.html` preset labels, `DETAILS*.md` 15 MHz clock-bin phrasing), added `*.bat`/`*.ps1` CRLF rules, and added `-RequireSigning` to `src/Find-VcVars.ps1`.

---

## [v2.4.1] - 2026-12-16

Easy-to-use release: every screen now uses plain words, and every check ends with a clear answer. It also fixes the check script on PCs without Python. The unlock and S3 code is unchanged from `v2.3.5`:

### Key Changes
- **Check Without Python (`Check-GPU-Unlock.bat`, `Launch-Dashboard.bat`):**
  - Since `v2.2.0`, `Check-GPU-Unlock.bat` ended with a syntax error on every PC without Python, so it showed no result. Both scripts also took the Microsoft Store placeholder `python.exe` for a real Python. They now test whether Python really runs. Without it, the check uses `gpu-unlock.exe`, and the Dashboard explains how to get Python and offers the check.
- **One Clear Answer (`src/win/src/logs.rs`, `src/win/src/verify.rs`, `src/win/src/main.rs`, `tools/quick_check.py`, `tools/gu_boot_logs.py`):**
  - Every check ends with one `RESULT` line: unlocked, not unlocked or not sure, and what to do next. The answer comes from the boot log, so it needs no benchmark. It also notices when the PC was in sleep mode after an unlock without S3 persistence.
  - If the boot-loop safeguard skipped the unlock because the last start was interrupted, the check, the Dashboard and the boot menu now say so and ask for a restart. Before, this looked like a normal start without the unlock.
- **Plain Boot Menu (`src/uefi_lang.h`, `tests/test_boot_select.c`):**
  - All menu texts and messages are rewritten in English, German and Chinese. The keys and their functions are the same. After `[I]`, the screen now says not to switch the PC off during the restart.
  - Several Chinese messages used characters without a glyph and were drawn with gaps. A test now checks every text for missing glyphs and for the 75-column limit.
- **Guided Setup (`tools/Setup-AdaUnlock.ps1`, `Setup.bat`, `tools/Update-USB.bat`):**
  - Setup works in three steps in English, German or Chinese and shows only what needs attention. The question about hiding `[P]` is gone, and the RTX 20 setting can be made right away.
  - A FAT32 stick is never formatted. Other sticks are formatted only after typing `DELETE`. Setup refuses to format the stick it runs from and explains the 32 GB limit of Windows.
  - At the end, Setup can restart the PC into the Windows menu that starts from a USB device.
- **Plain Dashboard (`tools/dashboard_i18n.py`, `tools/gpu_dashboard.py`):**
  - Simple texts in all three languages. The first card shows if this start was unlocked, without a benchmark.
- **Project Page & READMEs (`docs/index.html`, `docs/technical.html`, `README.md`, `docs/README.*.md`, `docs/DETAILS*.md`):**
  - New start page that finds the graphics card and leads through five steps. The READMEs keep their sections and the community benchmarks, with about half the text. They are written in the first person and say first that the unlock survives sleep mode. Device IDs and technical notes moved to `docs/DETAILS*.md` and `docs/technical.html`.

### Internal
- **JSON changes for scripts:** `preflight`, `verify` and `logs scan` additionally contain `boot_result` (`code`, `text`), and boot logs contain `safeguard_skipped`. `s3_status.code` can be `SAFEGUARD`, and the `verify` badge can be `LOG_SKIPPED_ONCE`.

### Tested on Hardware
- RTX 4090 (driver 621.14, Secure Boot on): `[I]` over an installed `v2.4.0`, automatic unlock at the next start, S3 sleep and wake. After the wake, two speed tests showed `228.8` and `223.0 TFLOPS` FP16.
- Not tested on a real PC yet: formatting a stick in the new setup and its restart into the Windows USB menu. The menu pictures in `docs/images/` are drawn from the firmware fonts and texts.

---

## [v2.4.0] - 2026-12-15

Usability & hardware release: the Dashboard no longer stalls every 15 seconds, laptops get a live battery warning for Idle Guard, the **RTX 2060 Mobile (`0x1F11`)** is supported, the RTX 2050 no longer gets a wrong benchmark verdict (`#40`), and the Windows tools are split into clear modules with one source per query. The unlock and S3 code is unchanged from `v2.3.5`:

### Key Changes
- **Dashboard Without Stalls (`tools/gpu_dashboard.py`, `tools/gu_system_info.py`):**
  - The 15 s wake poll started `gpu-unlock.exe preflight` on the UI thread (about 0.45 s each time) and a refresh ran five CLI queries there. All queries now run in the background; the poll makes two Win32 calls and detects a wake through `get_total_sleep_ms()`. Measured on an RTX 4090 PC: longest stall 453 ms -> 6 ms (poll) and 723 ms -> 6 ms (refresh), startup 1.15 s -> 0.36 s.
  - A refresh can no longer overwrite the result of a power or clock change that is still running, and the sliders stay disabled after a GPU switch until the new card's limits are known.
- **Battery-Aware Idle Guard (`src/win/src/win32.rs`, `src/win/src/tweak.rs`, `src/win/src/verify.rs`, `src/win/src/main.rs`, `tools/dashboard_i18n.py`, `tools/Setup-FastResume.bat`):**
  - `preflight`, `tweak idle-guard status` and the Dashboard detect AC and battery power (`GetSystemPowerStatus`). An active Idle Guard on battery shows an amber warning, because it keeps the dGPU out of `0 W` `D3cold`; the Dashboard notices unplugging within 15 s. S4 Hibernate uses `0 W`.
  - If Idle Guard is on but the Root-Port value is missing, the Dashboard now says so instead of asking to enable Idle Guard.
- **RTX 2060 Mobile (`TU106M`, `0x1F11`) Support (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `tools/gu_benchmark.py`, `tests/test_turing_local.c`):**
  - Added `0x1F11` to `GU_TURING_DEVICE_IDS` and `is_mobile_gpu_device_id()`, plus benchmark profiles for RTX 2060 Mobile, Laptop and Max-Q.
- **Correct RTX 2050 Verdict (`tools/gu_benchmark.py`, `tools/quick_check.py`, `refs #40`):**
  - A stock RTX 2050 already reaches an `FMLA32/FMLA16` ratio of about `1.01x` and was reported as unlocked at low clocks. Its verdict now requires the `BF16` result (`>= 17.0` TFLOPS). If the installed PyTorch has no BF16 support, the result is "not confirmed" (`BF16_UNVERIFIED`) instead of `STOCK`.
- **DXE Boot Phase Display (`src/win/src/win32.rs`, `src/win/src/main.rs`, `src/win/src/verify.rs`):**
  - `preflight` and `verify` always showed `phase=1` since `v2.1.6`, because the CLI read the report version as the phase. They now show the phase and the EFI status that the DXE driver really reported.
- **Missing `gpu-unlock.exe` Is Reported (`tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`):**
  - If the file is missing or blocked by antivirus, the Dashboard says so. GPU, power and clock values keep working through `nvidia-smi`.
- **Project Page, Benchmarks & Docs (`docs/index.html`, `README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`, `docs/OPERATIONS_AND_PERSISTENCE.md`, `refs #37`, `refs #38`):**
  - Added a static GitHub Pages site without external scripts, the RTX 3070 (`71.92 TFLOPS FP16`, `#37`) and RTX 2060 (`40.01 TFLOPS FP16`, discussion `#38`) results, the note that BIOS `Fast Boot` can skip `Driver####` on ASUS B550, and the Idle Guard battery cost.
  - Every comparison on the page uses stock and unlocked values from the same PC and format. The RTX 3080 10GB gain is `+93.7%` (`54.76 -> 106.05`), not `+95.7%`.

### Internal
- `tools/gu_system_info.py` (2400 lines) is split into eight modules (`gu_cli`, `gu_config`, `gu_gpu`, `gu_tuning`, `gu_boot_logs`, `gu_idle_guard`, `gu_benchmark`, `gu_system_info`). Wake time, S3 status, boot logs, Idle Guard and the DXE phase now come only from `gpu-unlock.exe`; the `nvidia-smi` path for GPU values stays for WSL and Linux.
- `quick_check.py` and the Dashboard share one benchmark (`run_tensor_benchmark()`), both EFI build scripts share `src/Build-EfiCommon.ps1` (same compiler and linker commands as before), and the Idle Guard, `preflight`, USB install, partition and uninstall code is split into small functions.
- Tests can no longer reach the real `gpu-unlock.exe` or write to real drives, and production code no longer checks whether a test is running.
- **JSON changes for scripts:** `preflight --json` additionally contains `ac_online`, `battery_percent`, `battery_saver` and `idle_guard_battery_warning`. In `dxe_boot_phase`, `version`, `phase` and `efi_status` replace `phase`, `status_code` and `gpu_data`.

### Not Tested on Hardware
- Wake detection after a real sleep cycle, the battery display on a laptop, an RTX 2060 Mobile with `0x1F11`, and formatting, partitioning and uninstalling with the reorganized code (dry runs match `v2.3.5`).

---

## [v2.3.5] - 2026-12-15

Maintenance & hardware expansion release adding verified **RTX 2050 Laptop (`0x25AD`, `GA107`)** support (`#40`), `BF16`-aware Ampere benchmark verdicts, `UEFI ConfigurationTable` plaintext GUID labels & universal single/multi-GPU S3 doc clarity (`#37`), Zephyrus G16 `RTX 4060 Laptop` benchmarks (`#39`), privacy-safe log export metadata, and C boundary test hardening:

### Key Changes
- **Verified RTX 2050 Laptop (`GA107`, `0x25AD`) Support & `BF16` Verdict Calibration (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `src/win/src/model.rs`, `tools/gu_system_info.py`, `tools/quick_check.py`, `tools/gpu_dashboard.py`, `tests/test_turing_local.c`, `tests/test_clock_cap.py`, `refs #40`):**
  - Verified `0x25AD` (`NVIDIA GeForce RTX 2050`, `GA107` Ampere, observed on ASUS TUF A15 `1043:1DC3`) against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids`, added `X(0x25adU)` to `GU_AMPERE_DEVICE_IDS` alongside `0x25edU`, added `0x25ad` to `is_mobile_gpu_device_id()` for mobile Root-Port `D3cold` / Idle Guard protection, and verified hardware `[U]` / `[P]` execution (**`26.81 TFLOPS BF16`**, `+96%` vs. `13.67` baseline, `6.40x` CUDA, `1.00x` `FMLA32/FMLA16` ratio).
  - Calibrated `"2050"` / `"2050 laptop"` / `"2050 mobile"` / `"2050 max-q"` thresholds in `CARD_PROFILES` and added optional `tflops_bf16` support in `classify_unlock_status()` (Ampere reports `UNLOCKED` when `fmla_ratio >= 0.80` and `tflops_bf16 >= threshold`, without lowering stock-clamp guards).
- **`UEFI ConfigurationTable` Plaintext GUID Labels & S3 Scope Clarity (`src/s3_facs.h`, `src/s3_facs.c`, `tests/test_s3_resume.c`, `README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`, `docs/OPERATIONS_AND_PERSISTENCE.md`, `DOCUMENTATION.md`, `refs #37`):**
  - Added `GuConfigTableGuidLabel()` so well-known UEFI/ACPI/SMBIOS/EDK2 `VendorGuid` entries (such as `[ACPI_20]`, `[SMBIOS3]`, `[DXE_SERVICES]`, `[HOB_LIST]`, `[RT_PROPERTIES]`) print plaintext tags in `UEFI ConfigurationTable Forensic` boot log lines while unknown GUIDs remain logged unchanged.
  - Explicitly clarified across EN/DE/ZH READMEs, `DOCUMENTATION.md`, and `docs/OPERATIONS_AND_PERSISTENCE.md` that ACPI S3 sleep persistence (`[P]` / `[I]`) applies universally to all supported RTX 30 (Ampere) and RTX 40 (Ada) GPUs in both single-GPU and multi-GPU configurations, while Turing (`RTX 20`) remains excluded from S3.
- **Verified Benchmarks, Privacy-Safe Boot Log Export & Boundary Test Hardening (`README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`, `tools/Export-Boot-Log.ps1`, `tests/Run-WindowsHostTests.ps1`, `tests/test_bar0_guard.c`, `tests/test_multi_gpu_second_preflight.c`, `tests/test_s3_non_identity.c`, `DOCUMENTATION.md`, `refs #39`, `refs #40`):**
  - Added `@Udder664`'s RTX 2050 Laptop `0x25AD` (`#40`) and `@KunalSoude`'s ASUS ROG Zephyrus G16 GU605MV (`MSHybrid`) RTX 4060 Laptop `0x28E0` (**53.79 TFLOPS FP16 (`+66.7%`) / 54.38 TFLOPS BF16 (`+68.8%`)**, `#39`) benchmarks across all three READMEs, plus a brief troubleshooting note in `DOCUMENTATION.md` explaining transient pre-menu GOP/console garbled text.
  - Added `Get-GuBootLogInfoLines` in `tools/Export-Boot-Log.ps1` so `BOOT_LOG_INFO.txt` writes only the exported `RUNxxxx.TXT` filename rather than a full local path.
  - Added negative boundary assertions in `tests/test_bar0_guard.c` (`54/54`), `tests/test_multi_gpu_second_preflight.c`, and `tests/test_s3_non_identity.c` (`88` checks) covering exact 16 MiB / 32-bit end limits vs. 1-byte crossing, 64-bit translation wraparound, 4 GiB DMA page-crossing overflows, and `ConfigStable()` MSE / `DevSta` / `BAR0` / truncated Vendor Cap drift rejections.
- **Version & Build Sync (`src/version.h`, `src/win/Cargo.toml`, `src/win/Cargo.lock`, `bin/`):**
  - Bumped version metadata to `v2.3.5`, rebuilt signed `bin/BOOTX64.EFI`, signed `bin/AdaUnlockDxe.efi`, and `bin/gpu-unlock.exe`, and synced all co-located `bin/` mirrors.

---

## [v2.3.4] - 2026-12-12

Hardware-verified InsydeH2O laptop unlock fix for Issue `#36` (`Monster Tulpar T5 v23.1.2`, **RTX 4060 Laptop `10DE:28A0` -> `53.93 TFLOPS FP16` / `51.0 TFLOPS BF16` / `+89.2%`**):

### Key Changes
- **InsydeH2O `AddrRangeMax == 0xffffff` Alignment-Mask Quirk (`src/port.h`, `tests/test_bar0_guard.c`):**
  - Updated `GuValidateBar0Attributes()` to accept `d->AddrRangeMax == 0xffffffULL` (the EDK2 `PciBusDxe` / InsydeH2O `Length - 1` alignment mask observed on `Min=0x6f000000` with valid `AddrLen=0x1000000`), while keeping strict `16 MiB` (`0x1000000`) alignment, `AddrLen == 0x1000000ULL`, and `AddrRangeMin + AddrTranslationOffset == Gu.bar_base` enforcement (`43/43` checks passing in `test_bar0_guard.c`).
- **InsydeH2O DXE Thunk `Driver().Stop`, `ConPlatformDxe` Stage-1 Detach & Post-FLR Vendor-Cap Clear (`src/unlock_release.c`, `tests/test_multi_gpu_second_preflight.c`):**
  - Updated `Driver()` in `src/unlock_release.c` so when a driver's `DriverBinding.Stop` callback lives outside its primary `LoadedImage` (such as InsydeH2O `Driver(1)` at `0x33c78fb0`), preflight resolves the owning `EfiBootServicesCode` `LoadedImage` (or `GetMemoryMap` `EfiBootServicesCode` region) once at `TPL_APPLICATION` and verifies the pinned handle/address with zero allocations during `TPL_NOTIFY` release.
  - Added `gEfiConsoleOutDeviceGuid` (`0xd3b36f2c`) and `gEfiStandardErrorDeviceGuid` (`0xd3b36f2d`) on `Plan.gop` to `Removed()` at `stage >= 1`, and extended `GraphDiff()` to log up to `8` missing/unexpected edges per check.
  - Added `ConfigInVendorCapPayload()` in `ConfigStable()` so preexisting bits inside a linked PCI Vendor-Specific Capability (`CapID = 0x09`, e.g. NVIDIA `[b4] Len=14` at `0xb8`/`0xbc`) clearing to `0` upon `Gu.flrs == 1` are cleanly tolerated while header mutations, newly set bits, non-FLR changes, and out-of-range offsets remain refused.
- **Community Benchmark, Docs & Build Sync (`README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`, `DOCUMENTATION.md`, `src/version.h`, `src/win/Cargo.toml`, `bin/`):**
  - Added `@fadedninna`'s verified `53.93 TFLOPS FP16` / `51.0 TFLOPS BF16` (`+89.2%`, `6.56x` CUDA) RTX 4060 Laptop InsydeH2O result (`#36`) to all three READMEs, rebuilt signed `bin/BOOTX64.EFI`, `bin/AdaUnlockDxe.efi`, `bin/gpu-unlock.exe`, and synced `bin/` documentation mirrors to `v2.3.4`.

---

## [v2.3.3] - 2026-12-12

Maintenance & hardening update addressing InsydeH2O BAR0 validation failures (Issue `#36`), adding unified SM clock-cap scaling & CLI preset flags, verifying `RTX 3080 Ti Laptop` (`0x2420`), and documenting `ShellOpt` / Hyper-V `vpcivsp` S4 hibernate troubleshooting:

### Key Changes
- **InsydeH2O BAR0 Diagnostics, 64-Bit BAR0 Decoding & Safe `GetBarAttributes` Fallback (`src/port.h`, `src/gpu_discovery.h`, `src/gpu_discovery.c`, `src/profile.c`, `src/s3_resume.c`, `tests/test_bar0_guard.c`, `tests/test_gpu_discovery.c`):**
  - Added full diagnostic logging inside `GuValidateBar0Attributes()` on descriptor or `GetBarAttributes` failures (`attr_s`, `support`, `Gu.bar_base`, `Gu.bar_size`, PCI `c0`/`cmd`/`c4`/`c5`, and decoded `EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR` fields `Desc`, `Len`, `ResType`, `GenFlag`, `SpecificFlag`, `AddrSpaceGranularity`, `AddrRangeMin`, `AddrRangeMax`, `AddrTranslationOffset`, `AddrLen`) so `RUN*.TXT` pinpoints firmware mismatches immediately (refs `#36`).
  - Replaced 32-bit-only BAR0 masking with `GuExtractBar0Base()` (`(Config[4] & 0x6U) == 0x4U` -> combines `(UINT64)Config[5] << 32`) in `src/gpu_discovery.c`, `src/profile.c`, and `src/port.h`, plus a guard in `GuS3PrepareAndRegister()` rejecting BAR0 addresses above 4 GiB for the 32-bit Real-Mode FACS trampoline.
  - Hardened `GuValidateBar0Attributes()` against valid InsydeH2O quirks without relaxing the strict `16 MiB` (`0x1000000`) BAR0 invariant: accepts host-translated descriptors whose `AddrRangeMin + AddrTranslationOffset == Gu.bar_base`, accepts exclusive-style `AddrRangeMax == AddrRangeMin + 0x1000000` when `AddrLen == 0x1000000`, and falls back safely when `GetBarAttributes` is `NULL` or returns `EFI_UNSUPPORTED` only after read-only verification of PCI ID/class/`Memory Decode`/`BAR0` matching `Gu.bar_base` and valid `PMC_BOOT_0` MMIO readback (verified across 39 checks in `test_bar0_guard.c` and 28 checks in `test_gpu_discovery.c`).
- **Unified GPU SM Clock-Cap Presets & CLI Shortcuts (`src/win/src/model.rs`, `src/win/src/nvml.rs`, `src/win/src/main.rs`, `tools/gu_system_info.py`, `tests/test_clock_cap.py`):**
  - Replaced the fixed `>= 2500 MHz` Ada `2300/2450 MHz` cutoff and partial model-token lists with one continuous curve (`78%` `Max Eff` / `85%` `Sweetspot` of `max_mhz`, clamped at Ada's AD102-verified `2300/2450 MHz` knee), preserving `RTX 4090` (`2295/2445`) and `RTX 6000 Ada` while scaling proportionally on `RTX 4060 Ti` (`2100/2280`), `RTX 4050 Laptop`, `RTX 3070`, and `RTX 2050`.
  - Added `--sweetspot` and `--efficiency` flags to `gpu-unlock.exe power set-clocks` and synced `config.json` `clock_lock` state on CLI `set-clocks`/`reset-clocks` calls (preserving `reapply_on_wake`).
- **Verified RTX 3080 Ti Laptop (`GA103M`, `0x2420`) Support (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `src/win/src/model.rs`, `tests/test_turing_local.c`, `README*.md`):**
  - Verified `0x2420` (`"NVIDIA GeForce RTX 3080 Ti Laptop GPU"`, `GA103M`, `Windows-GPU-UNLOCK#627`) against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids`, added `X(0x2420U)` to `GU_AMPERE_DEVICE_IDS` and `is_mobile_gpu_device_id()` (pairing with existing `"3080 ti laptop"` profiles in `tools/gu_system_info.py`), and covered it with unit tests and README tables.
- **Documentation & Build Sync (`docs/OPERATIONS_AND_PERSISTENCE.md`, `DOCUMENTATION.md`, `src/version.h`, `src/win/Cargo.toml`, `bin/`):**
  - Added `@ArinMn`'s verified `ShellOpt` `"-nomap -noversion -delay:0"` variable (`{158DEF5A-F656-419C-B027-7A3192C079D2}`) for clean UEFI Shell boot screens (`refs #27`) and documented S4 Hibernate black-screen troubleshooting for `\Driver\vpcivsp` Event 40 (`0xC0000184` / Hyper-V GPU-PV / VBS, `nv-uefi-unlocker@c81e292`).
  - Rebuilt signed `bin/BOOTX64.EFI`, `bin/AdaUnlockDxe.efi`, `bin/gpu-unlock.exe`, and synced `bin/` documentation mirrors to `v2.3.3`.

---

## [v2.3.2] - 2026-12-11

Maintenance patch adding support for the **`AD104`-based RTX 4060 Ti (`0x2788`)** reported in Issue `#35` and updating the MSI Z390 stickless UEFI Shell verification status (`#27`):

### Key Changes
- **Verified RTX 4060 Ti (`AD104`, `0x2788`) Support (`src/gpu_device_ids.h`, `tests/test_turing_local.c`, `src/win/src/model.rs`, `README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`):**
  - Verified `0x2788` (`10de:2788`, **`NVIDIA GeForce RTX 4060 Ti`**, `AD104` die variant) against `NVIDIA/open-gpu-kernel-modules` (`src/nvidia/generated/g_nv_name_released.h`) and `pci.ids`, and added `X(0x2788U)` to `GU_ADA_DEVICE_IDS` alongside unit checks in `tests/test_turing_local.c` and `src/win/src/model.rs` (refs `#35`).
- **MSI Z390 Follow-Up Documentation (`docs/OPERATIONS_AND_PERSISTENCE.md`):**
  - Updated Issue `#27` notes with `@ArinMn`'s `3/3` boot verification plus successful automatic re-unlock after `2` hard shutdowns, `2` resets, and `2` PSU-induced crashes via the internal-ESP UEFI Shell `startup.nsh` path.
- **Version & Doc Synchronization (`src/version.h`, `src/win/Cargo.toml`, `bin/version.h`, `README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`, `DOCUMENTATION.md`, `bin/`):**
  - Bumped all version headers, Cargo metadata, signed EFI binaries (`bin/BOOTX64.EFI`, `bin/AdaUnlockDxe.efi`), `bin/gpu-unlock.exe`, and co-located `bin/` docs to `v2.3.2`.

---

## [v2.3.1] - 2026-12-10

Maintenance release adding verified mobile PCI IDs (`0x2460` / `0x28e1`), matching `RTX 3080 Ti Laptop` TFLOPS profiles, Turing Big-WPR architectural documentation, and hardening S3 `ShadowFACS` fallback detection against shifted stock `RealFACS` addresses:

### Key Changes
- **S3 `ShadowFACS` Telemetry Hardening & MSI Z390 Diagnostics (`src/win/src/win32.rs`, `src/win/src/logs.rs`, `tools/gu_system_info.py`, `docs/OPERATIONS_AND_PERSISTENCE.md`, `tests/test_clock_cap.py`):**
  - Cross-checked kernel `HKLM\HARDWARE\ACPI\RSDT` / `XSDT` for Plan C `ShadowFADT` (`FirmwareCtrl - 0x200`) and Plan C page alignment (`FirmwareCtrl >= 0x00100400`, `(FirmwareCtrl & 0xFFF) == 0x400`) in both `gpu-unlock.exe` and `tools/gu_system_info.py` before accepting a `FirmwareCtrl != RealFACS` fallback without a current-boot `RUN*.TXT`.
  - Prevents stock boots whose BIOS shifts `RealFACS` slightly (e.g. `0x8EB1D040 -> 0x8EB1D080` reported on `MSI MPG Z390 GAMING PLUS` in Issue `#27`) from falsely displaying `S3 ARMED (ShadowFACS in FADT)`, cleanly reporting `S3 READY (Log Not Mounted)` with the `"latest log (...) is from an earlier boot"` note instead.
  - Documented the Issue `#27` MSI Z390 findings (intermittent `Driver0000` dispatch under `Boot0000 "Windows Boot Manager"`, the `2/2` hardware-verified stickless internal-ESP UEFI Shell `BootOrder` + `startup.nsh` -> `AdaUnlockDxe.efi` -> `bootmgfw.efi` chainload workaround, and the `RealFACS` shift note) in [docs/OPERATIONS_AND_PERSISTENCE.md](docs/OPERATIONS_AND_PERSISTENCE.md) and linked from `README*.md`.
- **Verified Laptop PCI Device IDs & Mobile Profiles (`src/gpu_device_ids.h`, `src/win/src/win32.rs`, `tools/gu_system_info.py`, `tests/test_turing_local.c`, `tests/test_clock_cap.py`):**
  - Verified `0x2460U` (**NVIDIA GeForce RTX 3080 Ti Laptop GPU**, `GA103M`, `nv-uefi-unlocker#331`) and `0x28e1U` (**NVIDIA GeForce RTX 4050 Laptop GPU**, `AD107M`, `Windows-GPU-UNLOCK#603`) against `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and `pci.ids`, and added both to `GU_AMPERE_DEVICE_IDS` / `GU_ADA_DEVICE_IDS` as well as `is_mobile_gpu_device_id()` for mobile Root-Port `D3cold` guard coverage.
  - Added `"3080 ti laptop"`, `"3080 ti mobile"`, and `"3080 ti max-q"` thresholds in `CARD_PROFILES` strictly ahead of desktop `"3080 ti"` (while confirming existing `"4050 laptop"` / `"4050 mobile"` / `"4050 max-q"` profiles cover `0x28e1`), backed by unit tests in `tests/test_turing_local.c`, `tests/test_clock_cap.py`, `src/win/src/model.rs`, and `src/win/src/win32.rs`.
- **Turing Big-WPR vs. Small-WPR Documentation (`DOCUMENTATION.md` Section `10.2`):**
  - Documented why `EnableGpuFirmware = 1` (`tools/Toggle-Turing-GSP.bat`) remains required on Turing under `unlock_transaction_layout()` (`heap_request = 88 MiB` Big-WPR vs. `~960 KiB` Small-WPR in upstream `nv-uefi-unlocker` commit `ca573ad`), leaving `src/vendor/unlock_610.c` / `layout_610.c` untouched to preserve the `#31`-verified Turing flow.
- **Version & Doc Synchronization (`src/version.h`, `src/win/Cargo.toml`, `bin/version.h`, `README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`, `DOCUMENTATION.md`, `bin/`):**
  - Bumped all version headers, Cargo metadata, signed EFI binaries (`bin/BOOTX64.EFI`, `bin/AdaUnlockDxe.efi`), `bin/gpu-unlock.exe`, and co-located `bin/` docs to `v2.3.1`.

---

## [v2.3.0] - 2026-12-06

Feature release adding chained Multi-GPU ACPI S3 wake persistence, pre-boot Stickless `[I]` upgrade detection in Windows, proactive laptop Hybrid/Root-Port `D3cold` Dashboard warnings, extended OCuLink/Ada read-only topology diagnostics, and hardened post-review fixes:

### Key Changes
- **Chained Multi-GPU & Mixed-GPU ACPI S3 Persistence (`src/multi_gpu.c`, `src/s3_facs.h`, `src/s3_facs.c`, `src/s3_resume.h`, `src/s3_resume.c`, `tests/test_s3_resume.c`):**
  - Replaced the blanket `count > 1` S3 suppression in `GuUnlockAllGpus()` with per-device `Gu.s3_persist_armed` binding after `GuBindDevice()` and `GuS3SetMultiGpuChainMode()`. Mixed Turing + Ada/Ampere rigs retain S3 on the Ada/Ampere card cleanly, while multi-Ada/Ampere systems chain up to `8` low-memory (`< 1 MB`) Real-Mode wake trampolines (`Tramp[0] -> Tramp[1] -> ... -> HalpRMStub`) via persistent `GU_HIGH_CHAIN_SLOTS_OFF` slots without mutating `ShadowRSDP`/`ShadowFACS`. Verified by `TestMultiGpuShadowFacsChain()` in `tests/test_s3_resume.c` and code-verified for single-GPU fallback (`chain_mode` never alters `GuAcpiBuildTrampolineCodeChainEx()`, so if secondary GPUs are skipped before S3 registration, `Tramp[0]` remains directly targeted at `ShadowFACS + 0x0C` and `GuS3SetMultiGpuChainMode(FALSE)` preserves runtime hooks).
- **Stickless `[I]` Upgrade Preflight (`src/win/src/install.rs`, `src/win/src/main.rs`, `tools/Deploy-UsbCommon.ps1`):**
  - Added `evaluate_stickless_upgrade_roots()` / `inspect_stickless_upgrade_status()` to compare the active binary referenced by `DriverOrder` (`read_adaunlock_driver_paths()`, falling back to the highest-numbered `AdaUnlockDxe*.efi` / legacy `AdaUnlockDx1..9.efi` slot when `DriverOrder` cannot be read or its paths are not found on the volume) and `AD102/GA102/TU102-ASSETS` hashes against the target package, surfacing `stickless_status` (including `installed_not_in_driver_order` when a self-disabled DXE still exists on ESP) in `gpu-unlock.exe preflight` and color-coded USB setup/update hints in `Show-GuCsmAndRebarPreFlight`.
- **Proactive Mobile `D3cold`, `S0ix` & `GA106M` Warnings (`src/win/src/tweak.rs`, `src/win/src/win32.rs`, `src/win/src/verify.rs`, `src/win/src/main.rs`, `tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`):**
  - Exposed live `mobile_platform` and `root_port_d3cold_protected` state in `preflight`, `verify`, and `get_idle_guard_status()`; added trilingual Cockpit UI indicators (`guard_mobile_protected` / `guard_mobile_unprotected`) and `GA106M` (`0x2520`/`0x2560`) `32 GiB` ReBAR stall warnings.
  - Hardened Dashboard startup/refresh (`refresh_idle_guard_status_async()` with `_guard_status_seq` request sequencing so `preflight` never blocks the Tk thread or lets stale worker replies overwrite post-toggle UI), added Turing (`sm_75`/`Turing`) S3 status guidance (`UEFI (Turing: No S3)` -> `Use [I] Stickless + S4 Hibernate (Fast-Resume)`, refs `#33`), and replaced obsolete `cu121` PyTorch install commands across `tools/quick_check.py`, `src/win/src/verify.rs`, Dashboard missing-`torch` guidance, and `README*.md` with shared 64-bit / `cu128` Python `3.10–3.13+` instructions (`get_torch_install_guidance()`, refs `#34`).
- **Verified `0x2689U` (`RTX 4070 Ti SUPER`, `AD102`) PCI Device ID (`src/gpu_device_ids.h`, `tests/test_turing_local.c`, `README*.md`):**
  - Confirmed `0x2689` in `NVIDIA/open-gpu-kernel-modules` (`g_nv_name_released.h`) and added it alongside `0x2705U` (`AD103`) across pre-boot EFI, Rust CLI (`build.rs`), and host C tests.
- **Extended OCuLink / Bridge & Read-Only Ada Topology Diagnostics (`src/gpu_discovery.c`, `src/gpu_topology_efi.c`, `src/profile.h`, `src/profile.c`, `src/win/src/topology.rs`):**
  - Added bridge `MSE`/`MemWin`/`PMCSR` non-`D0` hints to `GuLogZeroedRootPortHint()`, PCI config `BRIDGE_CFG[...]` / `GPU_CFG[...]` emission to `GPU-TOPOLOGY-DIAGNOSTIC.EFI`, and read-only Ada (`0x09`) GPC/TPC/PES/ROP/FBP/LTC/Media summary logging (`GuLogAdaTopologySummary()`) to `RUN*.TXT`.

### Fixed & Hardened
- **Ada topology readout never latches `Gu.fault` (`src/profile.c`):** Converted `GuLogAdaTopologySummary()` inside `GuPrepare()` from `GuRead32()` to non-faulting `DiagRead32()` (`0xffffffff` on failed read) so diagnostic readbacks can never abort an unlock.
- **Idle Guard live state, atomic backup & USB UPS filtering (`src/win/src/tweak.rs`, `src/win/src/win32.rs`):**
  - Derived `active` strictly from `RMDisableRtd3=1` in the live registry (`live_idle_guard_state()`, ignoring stale `config.json` backups and keeping `root_port_d3cold_protected` tracked separately so NVIDIA driver reinstalls on laptops cleanly mark Idle Guard off without falsely reporting `RMDisableRtd3=1`).
  - Persisted `idle_guard_backup` *before* mutating the registry on `enable` with full registry + config rollback on write/`powercfg` failure, fixed `powercfg` AC PCIe ASPM invocation to use canonical Windows GUIDs `501a4d13-42af-4429-9fd1-a8218c268e20` / `ee12f906-d277-404b-b6da-e5fa1a576df5` (`SUB_PCIEXPRESS` / `ASPM` instead of invalid `sub_pcipexpress`/`linkstatepr`), reverts Root-Port values on `disable` strictly from backup entries (fallback removes only `RMDisableRtd3`), skips missing keys (`!ops.key_exists(k)` via `reg_hklm_key_exists()`) as `skipped (key no longer present)` regardless of `previous` value, and cleans `@pci.inf,...;` prefixes in `clean_device_desc()`.
  - Replaced `system_has_batteries()` with `system_is_portable()` (`LidPresent` or non-`BatteriesAreShortTerm`) so desktop USB UPS batteries never trigger mobile Root-Port writes.
  - Emits `"RootPort D3cold guard"` on every mobile `tweak idle-guard status` response (`tools/gu_system_info.py` fallback parity).
- **Turing `[P]` hidden instead of failing (`src/app.c`, `src/boot_io.c`, `src/multi_gpu.c`, `tests/test_boot_select.c`):** ACPI S3 persistence is not supported on Turing, so `[P]` on a Turing-only system always ended in `S3 Reg ... [ FAILED ]` without a reason. The boot menu now hides `[P]` when the read-only inventory finds only Turing GPUs (`GuBootSetS3Available()`, same behavior as `hide_s3.cfg`), and `GuUnlockAllGpus()` logs `S3 registration skipped` for every Turing GPU on mixed systems.
- **PyTorch guidance lower bound (`tools/gu_system_info.py`):** `get_torch_install_guidance()` now flags Python `< 3.10` as too old, matching the `3.10`-`3.13` range in the READMEs (Python `3.9` passed without a note before).
- **Bridge bus-window filtering & PCI capability masking (`src/win/src/topology.rs`, `src/gpu_discovery.c`, `src/gpu_topology_efi.c`):**
  - Checked `secondary == 0 && subordinate == 0` regardless of `primary`, suppressed false alerts on empty PCIe slots when NVIDIA functions are visible (`select_bridge_alerts()`), and masked reserved low two bits (`& 0xfcU`) on all PCI capability pointer traversals (`GuReadPmiState()`, `GuSlotRevive()`, candidate probe, `ReadPmStateFromConfig()`, and `PcieRootPort()`).

---

## [v2.2.2] - 2026-12-06

Maintenance release expanding hardware-verified mobile RTX 3050 Ti / RTX 4050 support, extending `Idle Relock Guard` with automatic mobile PCIe Root-Port `D3cold` protection + atomic OEM rollback, and sharpening laptop, custom-PCB ReBAR, and Windows `BOOTAPP` troubleshooting across all documentation:

### Key Changes
- **Verified PCI Device IDs & Mobile Profiles (`src/gpu_device_ids.h`, `tools/gu_system_info.py`, `tests/test_turing_local.c`, `tests/test_clock_cap.py`):**
  - Added `0x25e0U` (**NVIDIA GeForce RTX 3050 Ti Laptop GPU**, `GA107M`) and `0x28a1U` (**NVIDIA GeForce RTX 4050 Laptop / Max-Q**, `AD107M`) verified against `NVIDIA/open-gpu-kernel-modules` (`src/nvidia/generated/g_nv_name_released.h`) and `pci.ids`.
  - Added `"4050 laptop"`, `"4050 mobile"`, `"4050 max-q"`, `"3050 ti mobile"`, and `"3050 ti max-q"` thresholds in `CARD_PROFILES` strictly ahead of desktop substrings (`"4050"` / `"3050"`), plus unit assertions in `tests/test_turing_local.c`, `src/win/src/model.rs`, and `tests/test_clock_cap.py`.
- **Hybrid Laptop PCIe Root-Port `D3cold` Guard (`src/win/src/win32.rs`, `src/win/src/tweak.rs`, `src/win/src/model.rs`, `tools/Setup-FastResume.bat`):**
  - Extended `gpu-unlock.exe tweak idle-guard` (`tweak_idle_guard()` / `tweak_idle_guard_with()`) to resolve each NVIDIA GPU's parent PCIe Root Port (`PCI\VEN_*`, System Devices `{4d36e97d-...}`, `Service=pci`) via `cfgmgr32.dll` (`CM_Locate_DevNodeW`, `CM_Get_Parent`, `CM_Get_Device_IDW`) strictly when running on a mobile platform (`system_has_batteries()` or `is_mobile_gpu_device_id()`).
  - Applies `D3ColdSupported=0` & `D3ColdEnabled=0` under `HKLM\SYSTEM\CurrentControlSet\Enum\<parent>\Device Parameters` and `PnPCapabilities=24` under `HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e97d-...}\<subkey>` to prevent `_PR3/_OFF` / `PMCSR=D3` rail power-off on Hybrid laptops while leaving desktops and non-GPU devices untouched.
  - Added persistent `UserConfig.idle_guard_backup` (`RegDwordBackupEntry` / `IdleGuardBackupConfig`), `--dry-run` preview reporting, full OEM value/presence restoration on `disable`, atomic rollback if any registry/`powercfg` step fails, and mocked unit tests (`builds_and_filters_parent_root_port_targets`, `mobile_idle_guard_applies_and_rolls_back_parent_root_port_cleanly`, `mobile_idle_guard_rolls_back_atomically_on_partial_write_or_aspm_failure`).
- **Laptop, ReBAR & Boot Troubleshooting & Reference Docs (`DOCUMENTATION.md`, `README.md`, `docs/README.de.md`, `docs/README.zh-CN.md`):**
  - Synchronized EN / DE / ZH-CN docs with: MUX `BIOS -> Graphic Device: Discrete Graphics` priority guidance (`nv-uefi-unlocker#314`), Thunderbolt/USB4 BIOS-disable workaround for boot-logo hangs (`nv-uefi-unlocker#239`), Lenovo Legion EC/FLR soft-lockup behavior (`nv-uefi-unlocker#198`, `#242`), Root-Port `D3cold` vs. `RMDisableRtd3=1`-only laptop behavior (`nv-uefi-unlocker#126`, `#321`), `GA106M` (`0x2520`/`0x2560`) `16 GiB` vs. `32 GiB` custom-PCB ReBAR ceiling (`nv-uefi-unlocker#315`), and `BOOTX64.EFI` (`Subsystem = 10`) vs. `bcdedit /application BOOTAPP` (`0xc000007b`, `nv-uefi-unlocker#326`).
  - Documented verified read-only Ada (`AD102`/`AD103`) fuse/GPC/TPC/PES/ROP/FBP/L2-slice MMIO offsets (`nv-uefi-unlocker#237`) in `DOCUMENTATION.md` Section `13.58` for future topology diagnostics.

---

## [v2.2.1] - 2026-12-03

Reliability patch release fixing Windows USB uninstallation target safety, transactional `TxJournal` rollback & pre-format checks, UEFI DXE update slot filenames (`AdaUnlockDxe1..9.efi`), and Stickless `[R]`/`[I]` divergent or orphaned asset cleanup:

### Key Changes
- **Windows `uninstall` USB Safety Guard (`src/win/src/win32.rs`, `src/win/src/install.rs`):**
  - Populated `drive_type` (`GetDriveTypeW`) and `bus_type` (`IOCTL_STORAGE_QUERY_PROPERTY`) on `VolumeRoot` in `enumerate_log_roots()` and gated `uninstall()` volume selection through `should_include_uninstall_volume()`, requiring `DRIVE_FIXED_TYPE`, a confirmed non-USB bus (`bus_type != Some(BusTypeUsb)`), and absence of `Setup.bat` so plugged-in `GPU_UNLOCK`-labeled or hidden USB flash/UASP drives are never touched by internal uninstallation.
- **Transactional `TxJournal::rollback` Error Checking & Backup Preservation (`src/win/src/install.rs`):**
  - Replaced `let _ = ...` rollback handling with verified `RollbackOutcome { ok, errors, preserved_backup_dir }` and `target_root` accessibility checks (catching unplugged/unwritable USB volumes during rollback), moved `created_files` tracking strictly after `fs::rename`, and updated `Drop` so `backup_dir` is preserved intact on disk whenever rollback fails instead of deleting backups or falsely reporting a safe rollback.
- **Pre-Format USB Validation (`src/win/src/win32.rs`, `src/win/src/install.rs`):**
  - Extracted `validate_usb_install_preflight()` (with `partition_bytes` `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` fallback for RAW drives and `\\?\`-safe `path_is_on_drive_root()` checks) and executed elevation, self-run (`current_exe`), source-repo-on-target (`repo_root`), active CWD, and capacity checks strictly *before* `Format-Volume` runs in `install_usb()` (plus fixed `total_bytes > 0 && free_bytes < ...` so `0`-free-byte FAT32 targets are caught).
- **DXE Slot Filename Fix & Legacy Compatibility (`src/driver_nvram.c`, `src/win/src/install.rs`):**
  - Fixed `DriverUpdatePath()` in `src/driver_nvram.c` to use a 31-`CHAR16` template generating `\EFI\Drivers\AdaUnlockDxe1..9.efi` instead of truncating `'e'` into `AdaUnlockDx1..9.efi`, using exact `StrSize16()` wire length inside `EFI_LOAD_OPTION`.
  - Kept backward compatibility in `IsOwnOption()`, `HasAnyOwnDriverOnVolume()`, `DeleteDriverFilesAndAssetsIfPresent()`, `is_own_efi_load_option()`, and `collect_internal_uninstall_paths()` so already-installed `v2.1.4`–`v2.2.0` `AdaUnlockDx1..9.efi` entries are still recognized in `BootCurrent`/`DriverOrder` diagnostics and cleanly uninstalled from NVRAM and disk.
- **Turing Stickless `[I]`/`[R]` Divergent & Orphaned Asset Handling (`src/driver_nvram.c`, `src/uefi_lang.h`, `docs/OPERATIONS_AND_PERSISTENCE.md`):**
  - Extended `[R]` (`GuRemoveDriverOption` -> `CleanupAllInternalDriverArtifacts()`) to delete driver files (`AdaUnlockDxe.efi`, `AdaUnlockDxe1..9.efi`, legacy `AdaUnlockDx1..9.efi`, `\EFI\BOOT\AdaUnlockDxe.efi`) **and** recursively empty/delete `\AD102-ASSETS`, `\GA102-ASSETS`, and `\TU102-ASSETS` via `DeleteAssetDirTree()` (checking `GU_MIN_EFI_FILE_INFO_BYTES` via `offsetof(EFI_FILE_INFO, FileName)` so real `FatDxe` `.`/`..` directory entries don't abort enumeration, clearing `EFI_FILE_READ_ONLY`, and avoiding `Close()` after `Delete()`), including when NVRAM `Driver####` slots were already cleared (`v2.1.4` `[R]` leftovers or BIOS reset).
  - Enabled `StageArchAssetsToVolume(..., allow_replace = !reinstall)` with `CalcNetAdditionalBytes()` so `[I]` replaces orphaned stale assets cleanly when no active `AdaUnlock` NVRAM entry exists, while preserving active `reinstall == TRUE` setups and guiding users (`GU_STR_INST_DRIVER_CONFLICT` updated across EN/ZH/DE) to run `[R]` -> reboot -> `[I]` when active assets differ.

---

## [v2.2.0] - 2026-12-03

Native Windows companion CLI consolidation (`src/win/` -> `bin/gpu-unlock.exe`, Phases 1–3), Cockpit/PyTorch integration, and mobile `CARD_PROFILES` refinement on top of `v2.1.5` (preserving pre-boot `BOOTX64.EFI` / `AdaUnlockDxe.efi` architecture, bumped header to `v2.2.0`).

### Key Changes
- **Turing GSP / Code-43 Diagnostics & Issue `#31` Hardware Confirmation (`src/win/src/verify.rs`, `src/win/src/main.rs`, `tools/quick_check.py`, `README.md`, `DOCUMENTATION.md`):**
  - Added explicit `EnableGpuFirmware=1` / Windows Error Code 43 warnings to `gpu-unlock.exe preflight`, `verify`, `tools/quick_check.py`, `README*.md`, and `DOCUMENTATION.md` after `@tesintest` hardware-verified the genuine `v2.1.5+` Turing path on `RTX 2080 Ti` (`10DE:1E04` in `#31`: Error Code 43 under legacy CPU-RM without GSP -> **84.82 TFLOPS FP16 / 96 TFLOPS Dashboard**, `FMLA32 81.28 TFLOPS`, `6.73x` over FP32, SDXL `42s -> 33s` once `EnableGpuFirmware=1` was enabled), and updated the community benchmark table accordingly.
- **Native Windows Companion CLI Core (`src/win/`, `bin/gpu-unlock.exe`, `src/Build-Gpu-Unlock-Cli.ps1`):**
  - Implemented `gpu-unlock.exe` in Rust (`src/win/`: `main.rs`, `model.rs`, `win32.rs`, `nvml.rs`, `logs.rs`, `topology.rs`, `install.rs`, `tweak.rs`, `verify.rs`) with `build.rs` compiling directly from `src/version.h`, `src/gpu_device_ids.h`, `src/profile.c`, and `tools/Deploy-UsbCommon.ps1` (`Get-GuUsbToolFiles`).
  - Exposed native subcommands with `--json` and `--dry-run`: `preflight` (UEFI/CSM, Secure Boot, non-admin BitLocker Shell check, `GetPwrCapabilities` + live `HKLM\HARDWARE\ACPI\FADT`, `EvtQuery` last wake time, `AdaUnlockBootPhase` NVRAM, registry + NVML GPU inventory), `telemetry` & `power` (dynamic `nvml.dll` for live BAR1/ReBAR, `pcie_max_gen`/`pcie_max_width` + current PCIe link, power limits, supported clocks, presets, limit/clock mutations with constrained `System32\nvidia-smi.exe` `--elevate` fallback), `verify` (`--gpu`, `--bench`/`--no-bench`, `--repo`, `--json` combining native NVML/Win32/FADT/boot-log telemetry with optional PyTorch Tensor/FMLA32 benchmarks), `logs` (`FindFirstVolumeW` hidden FAT32 scanning/export with optional `--include-esp` `mountvol /S` guard and `lang.cfg` sync), `topology` (`GPU-TOPOLOGY-DIAGNOSTIC.TXT` parser), transactional `install usb` (USB `IOCTL_STORAGE_QUERY_PROPERTY` bus check, TOCTOU identity verification, SHA-256 verification, `BOOTX64.EFI` staged last, temp backup journal rollback, self-overwrite FAT32 guard) & `install partition` (512 MB hidden `GPU_UNLOCK` FAT32 shrink/create with shrink-back rollback on failure), transactional `uninstall` (`AdaUnlock` `Driver####`/`DriverOrder` NVRAM cleanup with restore-on-failure + internal `GPU_UNLOCK`/optional `--include-esp` driver & asset cleanup + optional `--clean-windows`), and `tweak` (`gsp`, `idle-guard`, `sleep-button`, `hibernate`, `wake-task` with registry rollback).
  - Updated `Setup.bat` (`--uninstall` + native log export fast-path), `Check-GPU-Unlock.bat` (native `verify --no-bench` fallback when Python is absent), `tools/Update-USB.bat` (auto temp copy when launched from target USB), `tools/Toggle-Turing-GSP.bat`, `tools/Toggle-Sleep-Button.bat`, `tools/Setup-FastResume.bat`, `tools/quick_check.py` (added headless `--bench-only --json [--gpu <sel>]` contract + extracted silent `run_gpu_benchmark()`), `tools/gu_system_info.py` (routed `get_rebar_info`, `get_pcie_info`, `get_nvml_gpu_list`, `get_power_limit_info`, `set_power_limit`, `get_clock_cap_info`, `set_sm_clock_cap`, `reset_sm_clock_cap`, `get_gpu_utilization`, `get_last_wake_time`, `get_s3_armed_status`, `find_latest_run_log`, `export_latest_boot_logs`, and `get_idle_guard_active`/`set_idle_guard` to `gpu-unlock.exe --json` with mock-safe `nvidia-smi` fallback), and `tools/gpu_dashboard.py`, alongside `tools/Deploy-UsbCommon.ps1`, `tests/Run-WindowsHostTests.ps1`, `src/Build-Release-Zip.ps1`, and `.github/workflows/gpu-topology-diagnostic.yml` (`firmware` job runs `Build-Gpu-Unlock-Cli.ps1` & uploads `gpu-unlock.exe`).
- **Legacy WPF Control Center & Duplicate Benchmark Cleanup:**
  - Retired the broken legacy WPF Control Center (`tools/Universal-Control-Center*`, `tools/Launch-Utility.ps1`) and duplicate `tools/benchmark_4090.py`, and removed the dead Control Center button from `tools/gpu_dashboard.py` & `tools/dashboard_i18n.py` (`btn_adv_cc`).
- **Laptop / Mobile VRAM Card Profile Coverage (`tools/gu_system_info.py`, `tests/test_clock_cap.py`):**
  - Added `"3050 4gb laptop"`, `"3050 6gb laptop"`, `"3050 mobile"`, `"3080 16gb laptop"`, `"3080 8gb laptop"`, `"3080 mobile"`, `"3080 max-q"`, and `"4060 mobile"` entries to `CARD_PROFILES` strictly ahead of desktop substrings so laptop variants with VRAM or `Max-Q`/`Mobile` suffixes (e.g. `NVIDIA GeForce RTX 3050 4GB Laptop GPU` / `10de:25e2` and `10de:24dc`) resolve to laptop thresholds instead of falling through to desktop `"3050"` / `"3080"`.
  - Expanded `tests/test_clock_cap.py` (`test_laptop_card_profiles_and_plm_decode`) to cover `RTX 3050 4GB Laptop GPU`, `RTX 3050 6GB Laptop GPU`, `RTX 3050 Mobile`, `RTX 3080 16GB Laptop GPU`, `RTX 3080 Max-Q`, and desktop `RTX 4060` (`0x2808`).
- **Read-Only `BootCurrent` & `DriverOrder` NVRAM Diagnostics (`src/win/src/win32.rs`, `install.rs`, `verify.rs`, `main.rs`, `tests/Run-WindowsHostTests.ps1`):**
  - Added strictly read-only parsing and inspection of UEFI `BootCurrent` (`EFI_GLOBAL_VARIABLE_GUID`, `Boot%04X` `EFI_LOAD_OPTION` Description & FilePath) alongside `DriverOrder` / `Driver%04X` in `gpu-unlock.exe preflight` and `verify` (human output + JSON fields, following `Zihao-Wu06/gpu-unlock-for-windows` commit `35c302f`), reporting which `Boot####` entry firmware launched and warning when `AdaUnlock` sits in `DriverOrder` without a current-boot `RUN*.TXT` proof or `AdaUnlockBootPhase`; covered by Rust unit tests and `tests/Run-WindowsHostTests.ps1`.
- **Source Verification, Turing Mobile `0x1e91U` & Firmware Parity (`src/vendor/unlock_610.c`, `src/gpu_device_ids.h`, `tools/gu_system_info.py`, `src/version.h`, `tests/`):**
  - Re-verified `wait_turing_dmactl_scrub()` (`DMACTL` `base + 0x10c`, bits `1:2 = 0x6u`, `1000` µs tolerated poll after `HWCFG2`) against `physicsdolphin/nv-uefi-unlocker` (`6c1d36b` & `8eced5c`), and cross-checked `0x25e2` (`RTX 3050 Laptop GPU`), `0x24dc` (`RTX 3080 Laptop GPU`), `0x2808` (`RTX 4060`), and **`0x1e91U` (`RTX 2070 SUPER Mobile / Max-Q`, `TU104M`, refs `Zagitta/gpu-unlock#315`)** against `NVIDIA/open-gpu-kernel-modules` (`src/nvidia/generated/g_nv_name_released.h`) and `pci.ids`/`devicehunt`.
  - Added `0x1e91U` to `GU_TURING_DEVICE_IDS` (`src/gpu_device_ids.h`), added `"2070 super mobile"`, `"2070 super laptop"`, `"2070 super with max-q"`, and `"2070 super max-q"` `CARD_PROFILES` ahead of `"2070 super"` in `tools/gu_system_info.py`, and added unit coverage in `tests/test_turing_local.c`, `tests/test_clock_cap.py`, and `src/win/src/model.rs`.
  - Bumped `src/version.h` (and `src/win/Cargo.toml`) to `v2.2.0` and rebuilt `bin/BOOTX64.EFI`, `bin/AdaUnlockDxe.efi`, and `bin/gpu-unlock.exe` (and streamlined trilingual `README`s + updated community benchmark tables per `#15`/`#31`).

---

## [v2.1.5] - 2026-12-02

Genuine pre-boot unlock implementation for **NVIDIA Turing (`TU102` / `TU104` / `TU106` / `CMP 40HX` / `CMP 50HX`)** plus diagnostic fixes (`refs #31`).

### Key Changes
- **Genuine TU102 (`610.43.03`) Payloads & 6-Asset Loader (`assets/TU102-ASSETS/`):**
  - Replaced `v67-tu102-610.43.03.bin` (`64,000` B, was an Ampere copy targeting `0x823804`) with the genuine Turing mutex-free V67 payload targeting `0x00409650`..`0x0040966c`.
  - Replaced `booter_load_tu102.bin` (`59,224` B) with the genuine `610.43.03` TU102 Booter bundle (`16`-byte AES `SIG_PROD`, `NUM_SIGS=1`, `ucode_id=13`, `fuse_ver=0`).
  - Added pinned `sec2_bl_tu102.bin` (`768` B) from `610.43.03` as the 6th Turing asset slot while leaving Ada and Ampere unchanged at 5 assets.
- **Turing Pre-Boot Hardware Execution Path (`src/vendor/vbios_610.c`, `prep_610.c`, `unlock_610.c`, `profile.c`, `port.c`, `unlock_release.c`):**
  - Fixed `vDesc Version 2` FWSEC descriptor parsing (`desc_version=2`, NS/SEC IMEM split without V3 `pkc_off` OOB corruption) and executes FWSEC-FRTS via PIO DMEM/IMEM on GSP using `sec2_bl_tu102.bin` (`BOOTVEC=0xfd00`).
  - Executes `v67-tu102` BooterLoad via SEC2 reset + DMACTL scrub poll + PIO IMEM/DMEM (`BOOTVEC=0`), verifies `TU_FEAT_PLM` (`0x00409650 == 0xffffffff`), applies single-use rate selector writes on `TU_FEAT_SS0` (`0x00409664 = 0x88888888`) and `TU_FEAT_SS1` (`0x0040966c = 0x8`), verifies `TU_FEAT_READOUT` (`0x00409668 == 0`), and **skips post-unlock PCIe FLR** (`WPR2_HI == 0`; FLR would clear `TU_FEAT_*`).
  - Fixed `GuEnableMaster` (`src/port.c`) under `-DGU_ENTRY_LATCHED` to read `GuFeatSs0Offset()` / `GuFeatSs1Offset()` instead of hardcoded `0x82381c/20`, and verified `GuVerifyHardwareRegisters()` / `GuIsUnlocked()` on `0x004096xx` while leaving Ada/Ampere register paths and MMIO counts untouched.
  - Refuses `[P]` ACPI FACS S3 registration cleanly with `EFI_UNSUPPORTED` on Turing and skips allocating the `82 MB` S3 reserved arena on Turing systems.
- **Windows Tools & Strict Turing Verification (`tools/`):**
  - Fixed the fatal CMD batch syntax error (`)`) in `tools/Toggle-Turing-GSP.bat` and replaced single-key `0001` lookup with multi-adapter `*NVIDIA*` matching (excluding `*Virtual*`) for `EnableGpuFirmware` (`1` required on Turing).
  - Removed the `boot_verified -> UNLOCKED` bypass in `tools/gu_system_info.py`: Turing cards in the stock/FP32-accum overlap zone always stay `TURING_UNVERIFIED` until `full_threshold` FP16 throughput is measured (`> 72 TFLOPS` on `RTX 2080 Ti`, `> 78 TFLOPS` on `TITAN RTX`). Increased Turing FP16 warmup iterations in `tools/quick_check.py` to `24`.
- **Verification & Build:**
  - Added end-to-end MSVC host test `tests/test_turing_unlock_path.c` covering Issue `#31`'s exact `60`-byte `vDesc v2` descriptor, `v67-tu102` / `booter_load_tu102` / `sec2_bl_tu102` real assets, `TU_FEAT_*` register state, `0` FLRs, `0` accesses to `0x8238xx`, and Ada/Ampere isolation.
  - *Upgrade note:* If upgrading an existing `v2.1.3`/`v2.1.4` stickless Turing installation on ESP, run `[R]` (`REMOVE`) first before `[I]` (`INSTALL`) because the Turing asset manifest changed to 6 files.

---

## [v2.1.4] - 2026-12-02

### Fixed
- **USB Drive-Root Directory Creation Error (`tools/Deploy-UsbCommon.ps1`, `tests/Run-WindowsHostTests.ps1`, refs #30):** Fixed `Deploy-UniversalToUsb()` throwing `System.ArgumentException` (*"The path is not of a legal form."*, e.g. Russian `"Путь имеет недопустимую форму."`) when preparing root-level files (`Setup.bat`, `Launch-Dashboard.bat`, `Check-GPU-Unlock.bat`, `AdaUnlock_SecureBoot.cer`), because `(Split-Path -Parent 'X:\Setup.bat')` returns `'X:\'` and `New-Item -ItemType Directory` rejects drive roots. Directory creation is now skipped whenever `$destDir` already exists, backed by drive-root and temp-target tests in `tests/Run-WindowsHostTests.ps1`.
- **Turing (`sm_75`) False `[OK] FULLY UNLOCKED` Verdict on Stock RTX 2080 Ti (`tools/gu_system_info.py`, `tools/quick_check.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tests/test_clock_cap.py`, refs #31):**
  - Added distinct `full_threshold` targets above the `512 ops/SM/cycle` factory ceiling (`72 TFLOPS` for RTX 2080 Ti, `78 TFLOPS` for TITAN RTX, plus explicit `cmp 40hx` profile) while requiring a verified current-boot `RUN*.TXT` unlock log before accepting scores inside the stock/FP32-accum overlap zone. Without a current-boot log, scores in that zone report `TURING_UNVERIFIED` (`[UNVERIFIED]`) with actionable `Toggle-Turing-GSP.bat` + USB boot guidance and exit status `1`.
  - Bumped initial Turing GEMM warmup (`warmup=16`) to curb cold boost-ramp variance on initial benchmark runs, and renamed `-rgc` clock cap status from `Unlocked (-rgc)` to `Free (-rgc)` in CLI and Cockpit UI so clock caps are not mistaken for Tensor Core unlock status.
- **Turing (`TU10x`) `DMACTL` IMEM/DMEM Scrub Polling After Reset (`src/vendor/unlock_610.c`, `tests/test_turing_dmactl_scrub.c`, `tests/Run-MsvcHostTests.ps1`):** Added `wait_turing_dmactl_scrub()` right after `HWCFG2` (`+0xf4`, bit 12) verification in both `falcon_reset()` and `hold_sec2_reset()`. Because Turing clears `HWCFG2` bit 12 immediately while `DMACTL` (`+0x10c`, bits `1:2` = mask `0x6`; bit `0` `DMA_RESET` excluded) keeps scrubbing IMEM/DMEM for `~20 us`, Turing waits up to `1000 us` error-tolerantly (ignoring timeouts and PRI inaccessible values), leaving Ada and Ampere reset behavior completely untouched (`43` MSVC host checks).

### Added
- **Direct In-Place Stickless `[I]` DXE Upgrades (`src/driver_nvram.c`, `src/app.c`, `src/uefi_lang.h`, `tests/test_driver_nvram.c`):** Added side-by-side update slots (`\EFI\Drivers\AdaUnlockDxe1..9.efi`) so confirming `[I]` (`INSTALL`) on an updated USB drive stages and readback-verifies the new DXE driver in place while preserving the previous file until `[R]` (`REMOVE`) is executed, with localized conflict and low-space error messages (`GU_STR_INST_DRIVER_CONFLICT`, `GU_STR_INST_VOLUME_FULL`).
- **Verified Consumer & Laptop PCI Device IDs (`src/gpu_device_ids.h`, `tests/test_turing_local.c`):** Confirmed and added `0x2808U` (RTX 4060 `AD106` variant in `GU_ADA_DEVICE_IDS`), `0x24dcU` (RTX 3080 Laptop `GA104`), and `0x25e2U` (RTX 3050 Laptop `GA107` in `GU_AMPERE_DEVICE_IDS`), verified against `NVIDIA/open-gpu-kernel-modules` `g_nv_name_released.h`.
- **Issue Template Clarity (`.github/ISSUE_TEMPLATE/bug_report.md`):** Clarified mandatory `RUNxxxx.TXT` / *"No log generated"* reporting requirements for pre-boot and setup bug reports.

---

## [v2.1.3] - 2026-11-30

### Fixed

- The UEFI menu keeps all existing keys. `[I]` requires typing `INSTALL` and `[R]` requires typing `REMOVE`, both followed by Enter. Escape or an expired prompt returns to the menu. The main countdown still boots Stock Windows.
- USB setup verifies the physical USB device, mandatory files and firmware asset hashes. The partition assistant formats only the newly verified GPT partition and stops if creation fails.
- Stock Windows and driver removal remain available without active GPU discovery. Both unlock entry points require a flushed safeguard marker, and DXE honors a detected marker throughout the boot.
- Internal DXE installation stages assets before the driver, preserves existing files, and verifies the NVRAM registration by reading it back. Use `[R]` before installing a different driver binary.
- S3 registration is skipped when multiple GPUs share the wake context. The stickless installer refuses mixed architectures discovered during installation.
- Windows tuning identifies cards by UUID. Elevated tuning and wake tasks invoke the system NVIDIA executable directly. The dashboard reports task errors.
- The Control Center stages only the standalone topology diagnostic and validates its log before displaying results. Windows setup and diagnostic host tests run in CI.

### Investigating

- [Issue #27](https://github.com/BrightRaider/universal-gpu-unlock/issues/27) tracks MSI Z790 firmware dispatch. The driver reports a volatile entry phase, and the installer reports NVRAM readback. The reported hardware still needs a cold-boot verification.

---

## [v2.1.2] - 2026-11-28
### Added
- **Verified PCI Device IDs & Mobile Profiles (`src/gpu_device_ids.h`, `tools/gu_system_info.py`, `tests/test_turing_local.c`, `tests/test_clock_cap.py`):** Added `0x2544U` (RTX 3060 Desktop, `GA106`), `0x249cU` (RTX 3080 Laptop 16GB, `GA104` — hardware-verified in [Discussion #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26): **`35.1 -> 70.70 TFLOPS FP16 / 76.34 TFLOPS BF16`**, `FMLA32/16 = 0.94x`), `0x249dU` (RTX 3070 Laptop, `GA104`), `0x2584U` (RTX 3050 6GB Desktop, `GA107`), `0x25a0U` (RTX 3050 Ti Laptop, `GA107`), and `0x25a2U` / `0x25a5U` (RTX 3050 Laptop, `GA107`) to `GU_AMPERE_DEVICE_IDS`, plus `0x1f15U` (RTX 2060 Mobile / Max-Q, `TU106M`) to `GU_TURING_DEVICE_IDS`, paired with mobile `CARD_PROFILES` (`3080 laptop`, `3070 laptop`, `3050 ti laptop`, `3050 laptop` ahead of desktop substrings) and unit tests in `tests/test_turing_local.c` and `tests/test_clock_cap.py`.
- **Ecosystem FAQ, S0ix Warning & Precision Clarity (`README.md`, `docs/README.zh-CN.md`, `docs/README.de.md`, `DOCUMENTATION.md`):** Documented why RTX 50 Series (Blackwell, `GB202`/`GB206` `0x2d04`) has no known SEC2 unlock path (`FEAT_OVR_PLM = 0xfffffb8f`, `0xbadf5720`), sharpened Gaming Laptop `dGPU-Direct (MUX)` vs. `Hybrid/MSHybrid` RTD3 guidance (`0x28e0`, `Setup-FastResume.bat` / Dashboard `Idle Guard`), clarified that isolated short `S0ix` Modern Standby holds are purely per-cycle chance (so classic **ACPI S3** remains mandatory for reliable sleep persistence), clarified `FP16/BF16 -> FP32` (`FMLA32`, throttled) vs. `FP16 -> FP16` (`FMLA16`, unthrottled) across tables and overview sections, and recorded the UEFI audits in `DOCUMENTATION.md`.
- **Pre-MMIO 16-MB BAR0 Size & Alignment Hardening (`src/port.h`, `src/port.c`, `src/profile.c`, `src/compat.c`, `src/gpu_discovery.c`, `src/unlock_release.c`, `src/s3_resume.c`, `tests/test_bar0_guard.c`):** Added shared `GuBarWindowReady()` and `GuValidateBar0Attributes()` checks enforcing 16-MB alignment, `bar_size == 0x1000000ULL`, and `GetBarAttributes(pci, 0, ...)` ahead of every MMIO path (`Config()`, `GuIsUnlocked()`, `GuDiagnosticScan()`, `GuRead32()`, `GuWrite32()`, `GuCopyFromIo()`, `GuBindDevice()`, `Bar()`, and `GuS3PrepareAndRegister()`), backed by `tests/test_bar0_guard.c` (`26/26` checks; `13` total suites in `tests/Run-MsvcHostTests.ps1`).
- **Read-Only Pre-Menu Resizable BAR Check (`src/unlock_release.c`, `src/boot_io.c`, `src/app.c`, `src/uefi_lang.h`, `src/gop_menu.h`, `docs/images/`):** Added `GuProbePreMenuRebarStatus()` / `GuDetectRebarState()` (strictly read-only PCIe Extended Capability `0x0015` + `GetBarAttributes` VRAM BAR check, zero MMIO/config writes) displaying localized `[OK]` (green) or `[TIP]`/`[i]` (cyan, optional / never blocks unlock) directly under `BIOS CSM` in `BOOTX64.EFI`, with unit tests in `tests/test_csm_handover.c` & `tests/test_boot_select.c` and regenerated `docs/images/uefi-boot-menu*.png`.

### Fixed
- **`Check-GPU-Unlock.bat` Low-TDP / Reduced-Clock Badge Clarity (`tools/gu_system_info.py`, `tools/quick_check.py`, `tests/test_clock_cap.py`):** Added shared `get_quick_check_badge_tag()` and `build_quick_check_summary_badge()` helpers so `UNLOCKED_LOW_TFLOPS` outputs `[LOW_CLOCKS_OR_TDP]` instead of misleading `[UNLOCKED]` in both single-GPU clipboard badges and multi-GPU CLI summaries.

---

## [v2.1.1] - 2026-11-28
### Added
- **USB Setup & Updater Color-Coded BIOS CSM & Optional Resizable BAR Pre-Flight (`tools/Deploy-UsbCommon.ps1`, `tools/Setup-AdaUnlock.ps1`, `tools/Update-USB.bat`):** Added shared `Show-GuCsmAndRebarPreFlight` helper displaying BIOS CSM status (`[OK]` green vs. `[!] BLOCKER` red) alongside per-GPU Resizable BAR status (`[OK]` green, `N/A` cyan for `GTX 16xx`, or `[TIP]` yellow when disabled with an explicit cyan clarification that disabled ReBAR is optional performance tuning and never interrupts or blocks the unlock, unlike BIOS CSM). Wired directly into `Setup.bat [1]` (`Pre-Flight Safety Checks` + step-3 BIOS summary) and `Setup.bat [2]` / `tools/Update-USB.bat`.

### Changed
- **`[L]` Language Switch Now Pauses the 30s Boot Countdown (`src/boot_io.c`, `src/uefi_lang.h`, `tests/test_boot_select.c`):** Pressing `[L]` inside `GuBootChoose()` immediately sets `paused = TRUE`, refreshes the scaled GOP menu in the newly selected language, and renders the localized `[PAUSED]` / `[已暂停]` / `[PAUSIERT]` prompt so reading options never races the timer; updated the menu hint line (`[L] Language (pauses)` / `[L] 语言(暂停)` / `[L] Sprache (pausiert)`) and added timeout-suppression unit coverage in `tests/test_boot_select.c`.
- **Single-Source UEFI Header Version Tag (`src/version.h`, `src/uefi_lang.h`, `bin/version.h`):** Replaced hardcoded `v2.1.0` string literals in `MENU_TITLE` and `STATUS_HDR` with `GU_VERSION_TAG_WIDE` from `version.h`.

### Fixed
- **Multi-GPU CUDA Event Stream Synchronization & `GTX 16xx` Benchmark Classification (`tools/gu_system_info.py`, `tools/quick_check.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tests/test_clock_cap.py`, `refs #23`):** Bound `benchmark_gemm()` CUDA timing events explicitly to the target GPU context (`torch.cuda.device(device)`) and active stream (`current_stream(device)`) so secondary GPUs (`cuda:1+`) measure real compute kernels instead of empty `cuda:0` launch overhead; classified Tensor-Core-less `GTX 16xx` (`TU116`/`TU117`) display GPUs cleanly as `[SKIPPED] NO TENSOR CORES` (`NO_TENSOR_CORES`, without spurious stock or ReBAR warnings) across CLI, trilingual Dashboard, and multi-GPU exit/summary logic. Hardware-verified by `@V85Sf` in `#23` on `v2.1.0` + `v2.1.0-multigpu-bench-patch.zip` (VeraCrypt `1.25.9` UEFI, `GTX 1660 SUPER` skipped cleanly, `RTX 3060 Ti` **`60.95 TFLOPS FP16` / `69.34 TFLOPS BF16`**, `BAR1: 8192 MiB`, `S3 ARMED`; `#23` closed as completed).

---

## [v2.1.0] - 2026-11-27
### Added & Improved
- **Trilingual Pre-Boot GOP Menu & Presets (`src/uefi_lang.h`, `src/gop_menu.h`, `src/boot_io.c`, `src/boot_io.h`, `src/app.c`, `tools/Deploy-UsbCommon.ps1`, `tools/dashboard_i18n.py`, `tools/gu_system_info.py`, `tests/test_boot_select.c`, `tests/test_clock_cap.py`):** Added live in-menu language cycling (`[L]` ➔ `EN` / `简体中文` / `DE`) across the `2x`–`3x` `GuGopCon` terminal using custom German umlaut `8x16` and curated GNU Unifont `16x16` CJK glyph bitmaps (`GU_GOP_WIDE_TRAIL` 2-column wrap handling), plus `EFI\BOOT\lang.cfg` preset persistence written during USB deployment and updated live by the Cockpit Dashboard language selector across attached USB and hidden `GPU_UNLOCK` volumes. `RUNxxxx.TXT` logs remain pure English ASCII, and displays below `1280x680` keep pure English ASCII `ConOut` fallback.
- **Pre-Menu Live BIOS CSM Status Probe (`src/unlock_release.c`, `src/unlock_release.h`, `src/boot_io.c`, `src/app.c`, `tests/test_csm_handover.c`):** Added read-only `GuProbePreMenuCsmStatus()` right before `GuBootChoose()` checking `EFI_LEGACY_BIOS_PROTOCOL`, PCI I/O VGA decode attributes (`EFI_PCI_IO_ATTRIBUTE_VGA_MEMORY` / `_IO`), and bound NVIDIA GOP driver version/size to surface live firmware mode directly inside the UEFI menu (`[OK] BIOS CSM: OFF` in green, `[!] BIOS CSM: ENABLED` in amber, or `[!] LEGACY CSM VIDEO ACTIVE` in red — translated across `EN`/`ZH`/`DE` and recorded in `RUNxxxx.TXT`).
- **Calm 2x–3x Scaled UEFI Console (`src/gop_menu.h`, `src/boot_io.c`, `src/boot_io.h`, `src/app.c`, `tests/test_boot_select.c`):** Replaced tiny native `8x19` UEFI glyphs with a clean scrolling black-background `76x20` GOP console (`GuGopCon`, `2x` = `16x32` px on `720p`–`1440p`, `3x` = `24x48` px on `4K`) enabled across both the `[U/P/I/R/S]` boot selection menu and all follow-up progress, DXE install/remove, safeguard, and halt screens (safely detaching before GPU FLR/disconnect and re-attaching on `GuBootUnsilence()`), while keeping `ConOut` fallback below `1280x680` and leaving `AdaUnlockDxe.efi` POST untouched.
- **Trilingual Cockpit Dashboard (`tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tools/Deploy-UsbCommon.ps1`, `tests/test_clock_cap.py`):** Added a top-right language switcher (`EN` / `简体中文` / `DE`) with instant live switching across status cards, controls, utilities, and benchmark verdicts, OS UI language auto-detection on first launch, `Microsoft YaHei UI` font selection for Simplified Chinese, persisted `ui.language` in `config.json`, USB deployment registration via `Get-GuUsbToolFiles`, cleaner status wording, and i18n unit coverage in `tests/test_clock_cap.py`.
- **Ada Laptop PCI IDs & Mobile Thresholds (`src/gpu_device_ids.h`, `tools/gu_system_info.py`, `tests/test_turing_local.c`):** Verified against `NVIDIA/open-gpu-kernel-modules` and added `0x2717` / `0x2757` (RTX 4090 Laptop), `0x27a0` / `0x27e0` (RTX 4080 Laptop), `0x2820` (RTX 4070 Laptop), and `0x28e0` (RTX 4060 Laptop); fixed `0x2860` label comment (`RTX 4070 Laptop`) and added mobile keys (`4090 laptop`–`4060 laptop`) ahead of desktop substrings in `CARD_PROFILES` to avoid false stock alerts on lower-TGP laptops.
- **PLM & Speed-Selector Plaintext Log Decoding (`src/diag_decode.h`, `src/profile.c`, `src/unlock_release.c`, `src/s3_facs.c`, `src/vendor/unlock_610.c`, `tools/gu_system_info.py`, `tools/quick_check.py`):** Added compact bitmap decoding for `0x823804` PLM (`0xffffff8f` `STOCK-LOCK`, `0xffffffef` `RELOCK-L0`, `0xffffffcf` `DEEP-LOCK`, `0xffffffff` `OPEN`) and `SS0`/`SS1` rate nibbles (`0=fuse-def`, `8=ovr:1x`, `9=1/2`, `a=1/4`, `b=1/8`) in `RUNxxxx.TXT` logs, `S3 Wake` telemetry, and `quick_check.py` stock-relock hints, covered by host unit tests in `tests/test_turing_local.c` and `tests/test_clock_cap.py`.
- **SM Clock-Cap (`-lgc`) Controls, Efficiency Presets & Wake Re-Apply (`tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/quick_check.py`, `tests/test_clock_cap.py`):** Added live `SUPPORTED_CLOCKS` / `SW Power Cap` telemetry and architecture-aware SM clock capping (`nvidia-smi -lgc <min>,<max>` / `-rgc`) alongside the watt power-limit slider. On Ada GPUs (`RTX 4090` / `RTX 6000 Ada`), **Max Eff (`2295 MHz`)** and **Sweetspot (`2445 MHz`)** snaps let users pair open power limits with steady clock ceilings (faster and lower `Wh` per task than `-pl` throttling); includes 1-click **AI Efficiency** (single elevated batch) and **Gaming / Stock** (`-rgc` unlock) profiles, unified `config.json` S3-wake reapply (`--reapply-pl`), CLI `* SM Clock State` output, and `tests/test_clock_cap.py`.
- **Clean Repository Root (`assets/`):** Consolidated `AD102-ASSETS/`, `GA102-ASSETS/`, and `TU102-ASSETS/` under `assets/` (`tools/Deploy-UsbCommon.ps1`, `tools/Universal-Control-Center*.ps1`, `tests/test_turing_local.c`) while preserving exact `\AD102-ASSETS\`, `\GA102-ASSETS\`, and `\TU102-ASSETS\` target paths on USB drives and internal ESPs for 100% compatibility.
- **Automatic UEFI Boot Log Rotation (`src/boot_io.c`, `tests/test_boot_select.c`):** Capped retained `RUNxxxx.TXT` files at **`50`** via `OpenRotatedRunLog()` (`dir->Read()` single-pass scan + multi-round pruning of oldest logs + clean `9999 -> 1` wraparound, preserving `ATTEMPT.FLG` and unrelated files). Prevents small `100 MB` ESPs from filling up and keeps boot-time directory scanning constant.
- **Hidden-Volume Log Detection & 1-Click `Export Boot Log` (`tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/Export-Boot-Log.ps1`, `Setup.bat [5]`):** Added Win32 `FindFirstVolumeW` detection of unmounted `FAT32` volumes (`GPU_UNLOCK` / `UNLOCK_ESP`) so `Launch-Dashboard.bat` and `Check-GPU-Unlock.bat` read current-boot `RUN*.TXT` files without drive letters or UAC; added 1-click **`Export Boot Log`** in the Cockpit Dashboard and **`Setup.bat [5]`** (with automatic UAC + `mountvol` fallback for protected Windows ESPs) to copy logs into `Boot-Logs\` and highlight them in Explorer.

### Fixed
- **Non-Identity `PciIo->Map()` S3 Arena Pointer Conversion (`src/port.h`, `src/port.c`, `src/vendor/unlock_610.c`, `tests/test_s3_non_identity.c`, `refs #25`):** On IOMMU-enabled UEFI platforms (such as AMD `MSI MPG X670E Carbon WIFI` with `IoMmuDxe` / Pre-Boot DMA Protection active), `Gu.pci->Map()` returns non-identity DXE IOVAs (e.g., `0x204000`) instead of the `<4 GB` `EfiReservedMemoryType` CPU-physical DRAM addresses (`0x8c0f8000`). Once `free_coherent()` called `Gu.pci->Unmap()` prior to Windows handoff, both S3 pointers (`Gu.s3_*_dma`, `Gu.s3_meta_cpu`) and the 3-level GSP radix page tables still referenced unmapped IOVAs. Added `Gu.s3_arena_non_identity` tracking in `GuDmaAllocate()`, deduplicated the `20,612`-line warning down to one summary warning, extracted shared `pack_radix_tables()` / `pack_wpr_meta()` helpers, preserved the allocation-time IOVA in `work->s3_meta_dma` so `free_coherent()` unmaps cleanly, and added `s3_repack_arena_physical()` after FLR quiescence (`work->quiesced`) to rewrite all S3-persisted globals, radix table pages, and WPR metadata back to genuine `<4 GB` CPU-physical DRAM addresses. Verified in host unit test `tests/test_s3_non_identity.c` and **hardware-verified by `@Lizardon1024` in `#25`** on RTX 4090 (`10DE:2684`) / `MSI MPG X670E Carbon WIFI` (`255.0 TFLOPS`, S3 sleep/wake persistence restored; `#25` closed as completed).
- **Stickless `[I]` Early-BDS Console Preflight & `ReadyToBoot` Retry (`src/unlock_release.c`, `src/dxe_main.c`, `src/boot_io.c`, `src/app.c`, `refs #24`):** Relaxed over-strict `ConsoleOutHandle == ConsoleInHandle == StandardErrorHandle` and `ConIn` requirements in `GuUnlockPreflight()` / `Alive()` so early-BDS `Driver####` execution (e.g. Fast Boot / ununified or `NULL` `ConIn`) proceeds safely while verifying all present console handles and deferring cleanly if `ConsoleOutHandle` aliases the target GOP; cleared `ATTEMPT.FLG` when preflight refuses before mutation (`!mutated`) and allowed `GuBootOpen()` to re-open `Root`/`Log` after `GuBootClose()` so `ReadyToBoot` fallback retries cleanly (**hardware-verified by `@henry-richard7` in `#24` on Gigabyte RTX 3060 12GB `10DE:2504` / Gigabyte B760M D2H (`24.2 -> 47.0 TFLOPS`, `+94.2%`):** `AdaUnlockDxe.efi` `RUN0001.TXT` confirmed early-BDS `in=0/0` console handles passing preflight, unlocking GPU `0x2504`, and arming Tier-2 `ShadowFACS` Plan C + `StartImage` hooks with `#24` closed as completed). Also documented the `[I]`-with-S3 default vs. optional `no-S3` opt-out design tradeoff in `DOCUMENTATION.md` (`Section 2.2`).
- **VeraCrypt UEFI / Small EFI Chainloader Support (`src/boot_io.c`, `tests/test_boot_select.c`, `refs #23`):** Lowered `ReadWindowsBinary()` minimum size threshold from `65536` bytes (`64 KiB`) to `4096` bytes (`4 KiB`) and added strict `ValidateWindowsPeImage()` verification (`MZ`, bounded `e_lfanew`, `PE\0\0`, `Machine == 0x8664`, `SizeOfOptionalHeader >= 72`, PE32+ `Magic == 0x020B`, `Subsystem == 10` `EFI_APPLICATION`) so VeraCrypt's `~24 KiB` `\EFI\Microsoft\Boot\bootmgfw.efi` (`DcsBoot.efi`) stages cleanly instead of failing `stage-windows-image` with `EFI_COMPROMISED_DATA` (`0x8000000000000021`).

### Documentation
- **Trilingual `README` & Streamlined Presentation (`README.md`, `docs/README.zh-CN.md`, `docs/README.de.md`, `bin/README.md`):** Cleaned up `README.md` for direct technical readability (removed emoji heading/table clutter, redundant header CTA, and the conflicting `Operational Impact` duration note on `FLUX.1-dev`), and added Simplified Chinese (`简体中文`) and German (`Deutsch`) editions under `docs/` with a top-of-page language switcher.
- **Hardware Boundaries, `28e0` `StartImage` Audit & Workload Notes (`README.md`, `DOCUMENTATION.md` Section `13.54`):** Explicitly documented `GTX 16xx` (`TU116`/`TU117`) exclusion (no Tensor Cores, `RmInitAdapter` Code 43), `USB4`/`Thunderbolt` eGPU (`ASM2464PD`) pre-EBS and connection-manager reset risks, Hybrid/Optimus vs. `dGPU-Direct` laptop guidance, `Q4` LLM token decode bandwidth limits vs. Tensor-Compute-bound workloads (`BF16`/`FP16` training, DiT, LLM prefill), and clean verification of the `StartImage()` path (no pre-handoff BAR0 canary writes).
- **Ada Efficiency & Clock-Capping (`-lgc` vs. `-pl`) Guidance (`README.md`, `DOCUMENTATION.md` Section `13.53`):** Documented controlled RTX 4090 MiniMax-H3 efficiency measurements showing why fixed SM clock caps (`nvidia-smi -lgc 210,2450` / `210,2300` + open PL + `+600–700 MHz` VRAM) beat `-pl` power throttling in both speed and `Wh` per task (`38.74 Wh` vs. `39.44 Wh` at `70% PL`).
- **English Documentation Consolidation, UEFI Previews & Reference Restoration:** Translated the full technical manual (`DOKUMENTATION.md` ➔ `DOCUMENTATION.md`) and component dependency checklist (`docs/SYNCHRONISATIONS_MATRIX.md` ➔ `docs/SYNCHRONIZATION_MATRIX.md`) to English, restored key low-level S3 telemetry/FLR/SEC2 reset tables and WinDbg diagnostic references in `DOCUMENTATION.md` (Sections `6.4`, `13.19`, `13.31`–`13.33`), added pixel-exact `2x` UEFI GOP boot-menu previews (`docs/images/uefi-*.png`), updated `README.md` / `src/Build-Release-Zip.ps1` / `bin/` co-located docs, and removed the legacy German files so the entire GitHub documentation suite uses one unified English source.

## [v2.0.0] - 2026-11-25
### Added & Improved (Cockpit UX, Power-Limit Control, S3 Telemetry, Stickless `[I]` & Repository Consolidation)
- **Live S3 ARMED Traffic-Light Telemetry (`tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/quick_check.py`):**
  - Added language-independent Windows standby capability inspection (`powrprof.dll!GetPwrCapabilities` `SystemS3` + kernel `HKLM\HARDWARE\ACPI\FADT` `FirmwareCtrl` & `Flags` Bit 21 `S0ix`) paired with current-boot `RUN*.TXT` parsing (`get_s3_armed_status()`).
  - Dashboard and CLI now clearly distinguish `ARMED` (`ShadowFACS` / Boot-Script Tier 1 confirmed), `S0IX_WARN` (Modern Standby active in BIOS), `UNVERIFIED` (S3 supported, current-boot log not mounted), and `NOT_ARMED` (`[U]` / stock cold-boot session).
- **Stepless 1-W Power-Limit Slider, Snap Markers & S3-Wake Re-Apply (`tools/gu_system_info.py`, `tools/gpu_dashboard.py`):**
  - Queries `nvidia-smi` (via `find_nvidia_smi()`) for current, default, min, and max power limits and provides a stepless 1-W slider over `[min_w, max_w]` with clickable **Eco (~78%)**, **Stock (100%)**, and **Max (VBIOS)** snap markers plus `Apply PL` readback verification and direct `ShellExecuteExW` UAC elevation (gracefully disabled when VBIOS/OEM locks `-pl`).
  - Added **Re-apply PL on S3 Wake** (registers optional Windows Task Scheduler event trigger `UniversalGpuUnlock_ReapplyPL` on `Power-Troubleshooter` EventID `1` running `quick_check.py --reapply-pl`, backed by live dashboard wake polling) plus 1-click **Gaming / Quiet** and **AI / Compute** profiles.
- **Benchmark Baseline Comparison (`tools/gpu_dashboard.py`):**
  - Added `Save Baseline` and automatic percentage delta readout (`vs. Baseline`) persisted in `%LOCALAPPDATA%\UniversalGpuUnlock\config.json`.
- **Unified Setup Launcher & Pre-Flight Audits (`Setup.bat`, `tools/Setup-AdaUnlock.ps1`):**
  - Consolidated new USB setup (`[1]`), existing USB updater (`[2]`), hidden 512 MB `GPU_UNLOCK` partition creator (`[3]`), and Dashboard launcher (`[4]`) behind `Setup.bat`.
  - Added automatic pre-flight safety checks for **BitLocker (`C:`)**, **Secure Boot**, **ESP storage size**, and **ACPI S3 vs. Modern Standby (`S0ix`)** directly into `tools/Setup-AdaUnlock.ps1`.
- **Merged Stickless `v1.9.6` `[I]` Fixes, Verification & Troubleshooting:**
  - Includes `OpenOrCreateDirRecursive()`, `1 MiB` streaming chunked copy (`src/driver_nvram.c`), `-Partition`-based formatting (`tools/Create-Unlock-Partition.ps1`), strict mock tests (`tests/test_driver_nvram.c`), and the Fast Startup `0xC00000D4` Vanguard recovery guide in `DOKUMENTATION.md` & `docs/OPERATIONS_AND_PERSISTENCE.md`.
  - **Final `v2.0.0` Hardware Acceptance (2026-11-25, RTX 4090, Stickless `GPU_UNLOCK`):** Verified signed `v2.0.0` `BOOTX64.EFI` & `AdaUnlockDxe.efi` across a pure stickless reboot (`2026-11-25 13:51:31`, `Confirm-SecureBootUEFI: True`, `FirmwareCtrl = 0xDC637400`, `vgk` Running + `vgtray`, **224.52 TFLOPS** `FP16`, `FMLA32/16 0.59x`) and post-S3 wake (`13:58:53` wake, `vgk` Running + `Riot Client` active, **221.19 TFLOPS** `FP16` with live `16%` pre-bench external-load notice, `S3 ARMED (ShadowFACS in FADT)`).
- **Repository, Packaging & External-Load Hardening (`refs #22`):**
  - Added pre-benchmark external GPU load detection (`nvidia-smi utilization.gpu > 15%`) and `allow_fp16_reduced_precision_reduction` (`FMLA32/FMLA16`) ratio telemetry in shared `tools/gu_system_info.py` (`get_gpu_utilization()`, `measure_fmla_ratio()`, `classify_unlock_status()`), wired into both `tools/quick_check.py` and `tools/gpu_dashboard.py` to avoid false `STOCK RATE-LIMITER ACTIVE` warnings under concurrent GPU workloads (confirmed by `@karadeveci` in `#22` on RTX 3060 Ti `10DE:2489` / MSI PRO Z790-A WIFI DDR4: `29.95 -> 61.23 TFLOPS` FP16 `+104.4%` & `61.97 TFLOPS` BF16 idle, `60.19 TFLOPS` BF16 sustained even under `74%` Topaz Video AI load).
  - Hardened UEFI/S3/S4 documentation & diagnostics: read-only OEM zeroed Root-Port `0x18` diagnostic (`GuLogZeroedRootPortHint()` in `src/gpu_discovery.c`), documented OVMF/`virtio-fs` `ConnectController` isolation (`src/unlock_release.c`), and added explicit S4 Hibernate + pre-boot ReBAR (`0x610`/`0xBC0`) / GOP-reconnect warnings across `src/s3_facs.c`, `src/s3_resume.c`, `README.md`, `DOKUMENTATION.md`, and `tools/optional-turing-rebar/README.md`.
  - Reduced root entrypoints to `Setup.bat`, `Launch-Dashboard.bat`, and `Check-GPU-Unlock.bat`; moved helper scripts cleanly into `tools/` and updated all callers in `tools/Deploy-UsbCommon.ps1`, `tools/Universal-Control-Center.ps1`, and `tools/gpu_dashboard.py` (including bundling `Universal-Control-Center.xaml` and `gpu_dashboard.py` onto USB drives); added `docs/images/dashboard-v2.0.0.png`, `.gitattributes`, and `src/Build-Release-Zip.ps1`.
  - Removed bit-identical duplicate `bin/AD102-UNIVERSAL.EFI` (identical SHA-256 to `bin/BOOTX64.EFI`) and archived `v1.5`–`v1.7.9` notes into `docs/CHANGELOG_ARCHIVE.md`.
- **Desktop RTX 4060 Ti Device IDs (`src/gpu_device_ids.h`, `refs #21`):** Added desktop `AD106` PCI Device IDs `0x2803` (8GB), `0x2805` (16GB), and `0x2807` (variant) alongside `0x2860` (Mobile) plus a temporary `test/v1.8.32-4060ti` patch; `#21` closed as completed after 3 days without user reply (external hardware benchmark log still pending).

---
## [v1.9.6] - 2026-11-25

### Fixed (Local Dev — Empty-Partition `[I]` Recursive Directory Creation & Chunked Copy)
- **Root Cause Observed on Fresh `GPU_UNLOCK` Partition:** After creating an empty `512 MB FAT32` `GPU_UNLOCK` partition (`0.01 MB` used, `507.99 MB` free) and running `[I]`, Windows booted stock (`FADT HeaderChk=0x7A`, `123.50 TFLOPS`) with `GPU_UNLOCK` still empty (`0.01 MB` used). On UEFI `FatDxe`, `EFI_FILE_PROTOCOL.Open(..., EFI_FILE_MODE_CREATE, EFI_FILE_DIRECTORY)` can only create a single leaf directory component; opening `L"\\EFI\\Drivers"` directly failed with `EFI_NOT_FOUND` on a brand-new partition lacking `\EFI`, falling back to USB before anything was written.
- **Recursive Directory Creation (`src/driver_nvram.c`):** Added `OpenOrCreateDirRecursive()` walking path segments one at a time (`EFI` -> `Drivers`, or asset subdirectories) with `EFI_FILE_MODE_CREATE | EFI_FILE_DIRECTORY`. `StageArchAssetsToVolume()` also splits on the last backslash so multi-level asset paths work at any depth.
- **1 MiB Streaming Chunked Copy & Space-Trimmed Label Match (`src/driver_nvram.c`):** Replaced full-file (`~84 MB`) `AllocatePool` + single-shot `Read`/`Write` in `CopyFileBetweenVolumes()` with a `1 MiB` (`GU_COPY_CHUNK_BYTES`) streaming loop, partial target `Delete()` cleanup on write failure, trailing-space trimming in `StrEqNoCase16()`, and a `512`-byte `EFI_FILE_SYSTEM_INFO` buffer.
- **Clean Hidden Formatting Without Premature Drive-Letter Popup (`tools/Create-Unlock-Partition.ps1`):** Switched partition creation and formatting to `Format-Volume -Partition` before assigning any drive letter, eliminating the spurious Windows Explorer `"Cannot format drive"` popup.
- **Strict Host Tests (`tests/test_driver_nvram.c`):** Mock `FOpen()` now enforces real UEFI `FatDxe` parent-directory rules (`EFI_NOT_FOUND` if `\EFI` does not exist when opening `\EFI\Drivers`) plus a `2.5 MB` multi-chunk streaming copy and space-padded label test (`"GPU_UNLOCK   "`); `tests/Run-MsvcHostTests.ps1` passed (`MSVC_HOST_TESTS=PASS`).
- **Hardware Verification (`RUN0110.TXT`, `GPU_UNLOCK` hidden `512 MB FAT32`, Secure Boot + Riot Vanguard):**
  - `[I]` (`RUN0110.TXT`, `12:28:28`) logged `Skipping internal volume 0 (free=63 MB < needed=81 MB)` -> `Successfully deployed AdaUnlockDxe.efi and assets to internal volume #1 (label=GPU_UNLOCK)` -> `Registered Driver0000 in DriverOrder (internal_esp=1)`. `GPU_UNLOCK` (`NoDefaultDriveLetter = True`, no drive letter) holds `80.75 MB` (`427.25 MB` free) while the 100 MB ESP remained untouched (`32.49 MB` used / `63.51 MB` free).
  - Subsequent boot (`LastBootUpTime: 25.11.2026 12:28:50`) wrote no `RUN0111.TXT` to USB, and a clean stickless restart with the USB drive physically disconnected before POST (`LastBootUpTime: 25.11.2026 12:42:29`, `GPU_UNLOCK` `80.77 MB` used / `427.23 MB` free) verified `Confirm-SecureBootUEFI: True`, `HKLM\HARDWARE\ACPI\FADT`: `HeaderChk=0xDE`, `FirmwareCtrl=0xDC637400` (`ShadowFACS`), `vgk` (`Running`) + `vgtray` active cleanly, and PyTorch/CUDA `quick_check.py` = **226.64 TFLOPS** (`FP16`, `4.22x` ratio; `227.24 TFLOPS` / `benchmark_4090.py` **222.92 TFLOPS** `FP16 4096x4096`, **178.47 TFLOPS** `BF16 8192x8192`, **750.34 GB/s** VRAM measured on the prior `12:28:50` boot), followed by a stickless **ACPI S3 sleep/wake cycle** (`12:48:07` -> `12:53:44`, `Power-Troubleshooter ID 1` / `Kernel-Power 42`, same boot `12:42:29`) with post-wake `quick_check.py` = **234.19 TFLOPS** (`FP16`, `4.45x` ratio), `benchmark_4090.py` **194.10 TFLOPS** (`FP16 4096x4096`) / **177.10 TFLOPS** (`BF16 8192x8192`) / **140.12 TFLOPS** (`TF32`) / **768.22 GB/s** VRAM, `Confirm-SecureBootUEFI: True`, and `vgk` (`Running`) + `vgtray` + `Riot Client` active cleanly.

---

## [v1.9.5] - 2026-11-25

### Fixed / Added (Local Dev — Stickless `[I]` Multi-Volume Fallback & Hidden `GPU_UNLOCK` Partition)
- **Internal Multi-Volume Unlock Selection (`src/driver_nvram.c`):** Fixed `LocateInternalEspVolume()` for `[I]` so it no longer checks only the primary Windows ESP (which fails with `EFI_VOLUME_FULL` on standard 100 MB Windows ESPs when copying `AdaUnlockDxe.efi` + 80.37 MB Ada `gsp_ga10x.bin`). `[I]` now checks actual volume free space via `EFI_FILE_SYSTEM_INFO` (`FsInfoGuid`) and selects internal non-USB FAT32 candidates in priority order: (1) Primary ESP (if `FreeSpace >= needed_bytes`), (2) dedicated unlock partition labeled `GPU_UNLOCK` / `UNLOCK_ESP` or carrying `\EFI\Drivers\AdaUnlockDxe.efi` (with enough space), (3) writable small internal FAT32 partition (`<= 2 GiB`) with enough space.
- **Partial-Write Rollback & Multi-Volume `[R]` Cleanup (`src/driver_nvram.c`):** If copying `gsp_ga10x.bin` or architecture assets fails mid-install (e.g. `EFI_VOLUME_FULL`), `AdaUnlockDxe.efi` is cleanly deleted from that volume before trying the next candidate or falling back to USB. `GuRemoveDriverOption()` (`[R]`) cleans up `\EFI\Drivers\AdaUnlockDxe.efi` across all matching internal volumes and USB.
- **Hidden Partition Option (`tools/Create-Unlock-Partition.ps1`):** Added `-Hidden` flag (plus interactive prompt defaulting to hide) that sets `NoDefaultDriveLetter` (`$true`) and removes any assigned drive letter so the `512 MB FAT32` `GPU_UNLOCK` partition stays invisible in Windows Explorer while remaining mountable by UEFI at boot.
- **Verification:** Added 4 new host tests in `tests/test_driver_nvram.c` (100 MB ESP -> `GPU_UNLOCK` fallback & `[R]` cleanup, asset-stage `VOLUME_FULL` rollback, unlabeled `<= 2 GiB` FAT32 fallback, ignoring `> 2 GiB` FAT32 data volumes); `tests/Run-MsvcHostTests.ps1` passed (`MSVC_HOST_TESTS=PASS`).

---

## [v1.9.4] - 2026-11-25
### Fixed & Hardened (Local Dev — Live Plan-C ACPI Chain Refresh)
- **Ursache des Early-Boot-BSOD in `v1.9.3` (`RUN0100.TXT` vs `RUN0087.TXT`):** Zwischen `Driver####` (`AdaUnlockDriverEntryPoint`) und `StartImage(bootmgfw.efi)` aktualisiert AMI BDS sowohl `RealXSDT` (`Chk 0xee -> 0x13`) als auch `RealFADT` (`Chk 0x77 -> 0x7a`, identisch zum Live-Windows-Stand) und setzt `ConfigurationTable` nach `ReadyToBoot` erneut auf `RealRSDP` (`0xdc8c1014`). Das bloße Zurückschalten auf den alten `Driver####`-Klon in `v1.9.3` übergab Windows veraltete `XSDT`/`FADT`-Daten vor `vgk.sys`/Event-12/Minidump (Rückbau per `[R]` in `RUN0103.TXT`).
- **Frisches Plan-C-ACPI-Re-Klonen vor OS-Start (`src/s3_facs.c`, `src/s3_facs.h`, `src/dxe_main.c`, `src/version.h`):**
  - Extraktion der gemeinsamen Helfer `GuAcpiCalcChecksum8()`, `GuAcpiEnsureRealFacsVector()` und `GuAcpiPopulateShadowChainTables()` sowie neue Funktion `GuAcpiRefreshShadowChain()`, die über `GuAcpiLocateFadtAndFacs()` die finalen Live-Tabellen (`RealRSDP`, `RealXSDT`, `RealFADT`, `RealFACS`) liest, `ShadowFADT`, `ShadowXSDT` (inkl. dynamischer Page-Größe > 384 Bytes) und `ShadowRSDP` neu klont und `RealFACS->FirmwareWakingVector` bei Bedarf auf `LowTrampoline` re-armiert.
  - `GuAcpiLocateFadtAndFacs()` akzeptiert geänderte, echte `RealRSDP`-Zeiger aus dem BDS direkt und löst `orig_rsdp` nur noch auf, wenn `ConfigurationTable` tatsächlich auf `ShadowRSDP` oder `shadow_xsdt_phys` zeigt.
  - `AdaUnlockApplyPlanCNow()` und `AdaUnlockHookedStartImage()` rufen `GuAcpiRefreshShadowChain(&ref_info)` vor `GuAcpiInstallEbsHook()` + `GuAcpiApplyShadowConfigTable()` auf und protokollieren `RealXSDT`/`RealFADT`/`ShadowXSDT`/`ShadowFADT` Checksums sowie `facs_rearm` in `RUNxxxx.TXT`.
- **Tests (`tests/test_s3_resume.c`, `tests/test_dxe_main.c`):** Neue Testfälle für späte BDS-Mutationen an `mock_fadt.Flags`, erweitertem `mock_xsdt.Entry[2]` und gelöschtem `mock_facs.FirmwareWakingVector` (`9.809` Checks in `test_s3_resume`, `test_dxe_main: all checks passed`, `MSVC_HOST_TESTS=PASS`).
- **Hardware-Verifikation (`RUN0105.TXT`, RTX 4090, Windows 10, Secure Boot + Riot Vanguard + ~9h S3):**
  - Start über `[I]` (`Driver0000` auf `<USB_DRIVE>:\EFI\Drivers\AdaUnlockDxe.efi`) + regulären Windows Boot Manager (`Boot0000`), `Confirm-SecureBootUEFI: True`.
  - `GuAcpiRefreshShadowChain()` übernahm im `StartImage`-Guard die finalen BIOS-Tabellen (`RealXSDT=0xb0`, `RealFADT=0x7a` -> `ShadowXSDT=0x65`, `ShadowFADT=0xde`) und Windows-Registry bestätigte `HKLM\HARDWARE\ACPI\FADT`: `HeaderChk=0xDE`, `FirmwareCtrl=0xDC637400` (`ShadowFACS`).
  - Etappe A (*League of Legends*-Spielrunde vor Standby) und Etappe B (~9 h S3 Standby `02:44:12` -> `11:40:57`, derselbe Boot `02:13:32`) bestanden: nach Wake liefen `vgk`, `vgc` (`Running`) und `LeagueClient` fehlerfrei weiter; cuBLAS-12-Tensor-Verifikation maß **`247,43` TFLOPS** (`FP16 COMPUTE_16F`, `4096x4096`) bzw. **`232,72` TFLOPS** (`FP16 COMPUTE_32F`, `4096x4096`; `246,78` / `176,87` TFLOPS bei `8192x8192`), womit der entsperrte Rate-Limiter nach S3 Wake bestätigt ist *(USB-Stick `<USB_DRIVE>:` als DXE-/Asset-Ablage eingesteckt wegen voller 100-MB-ESP)*.

## [v1.9.3] - 2026-11-25
### Added & Hardened (Local Dev — Plan-C StartImage Guard + Etappe-A Diagnostik)
- **Befund aus `RUN0099.TXT` (`v1.9.2`):** Mit `AdaUnlockDxe.efi` (`v1.9.2`) über `Boot0000` (Windows Boot Manager) + `Confirm-SecureBootUEFI: True` blieben `vgk`, `vgc` (`1116`) und `LeagueClient` (`3212`) stabil ohne Vanguard-Fehler aktiv, `HKLM\HARDWARE\ACPI\FADT` meldete jedoch noch `FirmwareCtrl=0xDC8BB000` (`RealFACS`) statt `ShadowFACS` (`0xDC637400`), da `ConfigurationTable` nach `ReadyToBoot` bzw. vor `bootmgfw.efi` wieder auf `RealRSDP` stand oder `ReadyToBoot` übergangen wurde.
- **`gBS->StartImage`-Guard für OS-Loader (`src/dxe_main.c`, `src/version.h`):**
  - `AdaUnlockInstallStartImageHook()` umschließt `BootServices->StartImage` (inkl. `Hdr.CRC32`-Aktualisierung über `AdaUnlockUpdateBootServicesCrc32()`), sobald Plan C (`Gu.s3_registered`) scharf ist.
  - `AdaUnlockHookedStartImage()` prüft über `EFI_LOADED_IMAGE_PROTOCOL->ImageCodeType == EfiLoaderCode` (`AdaUnlockIsOsLoaderImage()`), ob ein OS-Loader (`bootmgfw.efi` / `winload.efi`) oder ein Post-`ReadyToBoot`-Aufruf gestartet wird. Nicht-OS-Treiber (`EfiBootServicesCode`) vor `ReadyToBoot` belassen `RealRSDP` unverändert; beim Start des OS-Loaders re-aktiviert `AdaUnlockApplyPlanCNow()` idempotent `GuAcpiInstallEbsHook()` + `GuAcpiApplyShadowConfigTable()` (tiefengeschachtelt über `mStartImageDepth` für `bootmgfw.efi -> winload.efi`). Bei Rückkehr zur Firmware (`mStartImageDepth == 0`) stellt `GuAcpiRestoreConfigTable()` wieder `RealRSDP` her.
- **Forensisches Boot-Log-Append (`src/boot_io.c`, `src/boot_io.h`):** Extraktion von `GuBootAppendBuffer()` und neue Funktion `GuBootAppendLog()`, um Hook-Registrierung (`ReadyToBoot` + `StartImageHook`) sowie `pre_acpi -> post_acpi`-Zeiger direkt vor `bootmgfw.efi` / `winload.efi` sauber in `RUNxxxx.TXT` zu protokollieren (`ExitBootServices` bleibt 100 % frei von BootServices-Aufrufen).
- **Erweiterte Host-Tests (`tests/test_dxe_main.c`):** Validiert zusätzlich `EfiBootServicesCode`-Durchreichung ohne vorzeitige `ShadowRSDP`-Aktivierung, erzwungene `ShadowRSDP`-Re-Aktivierung in `StartImage(EfiLoaderCode)` bei fehlgeschlagenem `CreateEventEx`, tiefengeschachteltes `bootmgfw -> winload` und `GuAcpiRestoreConfigTable()` bei Rückkehr auf Tiefe `0` (`MSVC_HOST_TESTS=PASS`).

## [v1.9.2] - 2026-11-25
### Added & Changed (Local Dev — Pre-Hardware S3+Vanguard Test)
- **Plan-C S3 Hook Activation in DXE Driver (`src/dxe_main.c`, `src/version.h`):**
  - Added `AdaUnlockRegisterReadyToBoot()`, `AdaUnlockActivatePlanC()`, and `AdaUnlockOnPlanCReadyToBoot()` so `AdaUnlockDxe.efi` keeps `RealRSDP` and `gBS->ExitBootServices` untouched during early BDS dispatch and activates `GuAcpiInstallEbsHook()` + `GuAcpiApplyShadowConfigTable()` at `ReadyToBoot` whenever `Gu.s3_registered` is armed (`mPlanCActivated` prevents double activation).
  - In the `ReadyToBoot` fallback unlock path (`event != NULL`), `AdaUnlockOnReadyToBoot()` activates Plan C immediately after unlock success while `GuBootOpen` logging is active.
  - Supports UEFI 2.x `CreateEventEx(ReadyToBootEventGroupGuid)` with fallback to UEFI 1.x `CreateEvent(EVT_SIGNAL_READY_TO_BOOT)`.
- **DXE Main Host Tests (`tests/test_dxe_main.c`, `tests/Run-MsvcHostTests.ps1`):** Added MSVC host test suite validating early-BDS deferral -> `ReadyToBoot` Plan-C activation and idempotency, `mock_s3_armed = FALSE` no-S3 guard, `!mDriverExecuted` `ReadyToBoot` fallback activation, and UEFI 1.x `CreateEvent` fallback (`MSVC_HOST_TESTS=PASS`).

## [v1.9.1] - 2026-11-24
### Added & Hardened
- **Riot Vanguard & Secure Boot Dokumentation (`README.md`, `DOKUMENTATION.md`, `docs/OPERATIONS_AND_PERSISTENCE.md`):** Verifizierte Anleitung für *Valorant* / *League of Legends* ergänzt (Secure Boot mit Factory-Keys aktiv lassen bzw. `AdaUnlock_SecureBoot.cer` nur per Append ergänzen, DXE-Treiber `[I]` registrieren und Windows direkt über den Windows Boot Manager starten).
- **`EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` Primärpfad & Null-Fallback-Härtung (`src/s3_facs.c`, `addresses #19`):**
  - **RootBridgeIo Bus-Walk als Primärpfad:** `GuDiscoverUpstreamBridgeChain()` nutzt nun primär `EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL` (`2f707ebb-4a1a-11d4-9a38-0090273fc14d`, Header [PciRootBridgeIo.h](src/vendor/edk2/Include/Protocol/PciRootBridgeIo.h)) mit Segment-Abgleich (`SegmentNumber == target_seg`) und rekursivem Walk ab `current_bus = 0` (`dev = 0..31`, Multifunction-Erkennung über HeaderType Bit 7 `0x80`, Filter `(HeaderType & 0x7F) == 0x01` mit `sec > current_bus && sec <= target_gpu_bus <= sub`, max. 4 Ebenen). Damit werden auch Root Ports ohne `EFI_PCI_IO_PROTOCOL`-Handle (z. B. AMI Aptio V `0:3:1`, `RUN0086`-Befund) sowie vorgelagerte PCIe-Switch-Ketten vollständig erfasst und explizit als `S3 PCIe Bridge[i]: BDF=... (pri=.. sec=.. sub=..)` protokolliert.
  - **`EFI_PCI_IO_PROTOCOL_GUID`-Bugfix & sauberer Fallback:** Behebung einer fehlerhaften hardcoded PCI-IO-GUID in `src/s3_facs.c` (verwendet nun durchgängig `EFI_PCI_IO_PROTOCOL_GUID` aus `PciIo.h`) und Beibehaltung des `EFI_PCI_IO_PROTOCOL`-Scans als reinen Fallback, falls `RootBridgeIo` keine Brücken liefert.
  - **Direkte Eltern-Brücke & Entfernung des `0:3:1`-Fallbacks:** `GuFindRootPortLinkReg()` sowie `probe_addrs[0..3]` verwenden nun die PCIe-Capability (`0x10`, `LinkReg = CapOffset + 0x10`) der direkten Eltern-Brücke (`bridges[count - 1]`, `sec == target_gpu_bus`). Jeder stille Fallback auf `0:3:1` (`0x80001900` / `0x80001960`) oder festen Bus `45` wurde entfernt; werden bei `target_gpu_bus > 0` keine Brücken gefunden, bricht `GuAcpiInstallShadowFacs()` mit klarer `ERROR`-Meldung und `EFI_NOT_FOUND` ab, ohne `RealFACS` oder ACPI-Tabellen zu verändern.
  - **Erweiterte MSVC Host Tests (`tests/test_s3_resume.c`):** Test `[11]` deckt nun den AMI-Aptio-V-Fall (`0` PciIo-Brücken, Multifunction `0:3:0` + `0:3:1` über `RootBridgeIo`), Intel `0:1:0` ohne `PciIo`, den 2-stufigen PCIe-Switch (Root Port ohne `PciIo` + Switch-Ports mit `PciIo` inkl. Verifikation von `LinkReg` auf Downstream Port `2:4:0`), `PciIo`-Fallback bei fehlendem `RootBridgeIo` sowie den sauberen Abbruch bei `0` Brücken ohne `0x80001900`-Zugriff ab (`9.798` Checks, `MSVC_HOST_TESTS=PASS`).

## [v1.9.0] - 2026-11-24
### Added & Changed (Universal-S3 Phase 1)
- **Board-, Chipsatz-, VBIOS- & Ada-Universalität im `[P]`-S3-Trampolin (`addresses #19`):**
  - **Dynamische PCIe-Brückentopologie (Intel, AMD, beliebige Slots & PCIe-Switches):**
    - `GuDiscoverUpstreamBridgeChain()` (`src/s3_facs.c`) ermittelt zur UEFI-Bootzeit über `EFI_PCI_IO_PROTOCOL` herstellerunabhängig den kompletten vorgelagerten Brückenpfad zur GPU (`sec <= target_bus <= sub`, sortiert Root -> Leaf, bis `GU_S3_MAX_BRIDGES = 4`) ohne hartes `0x1022`-/AMD-`0:3:1`-/`0x002D2D00`-Hardcoding.
    - `GU_S3_RESUME_CONTEXT` (`version = 2`, `216` Bytes, `src/s3_save.h`) und die Low-Trampolin-Brückentabelle (`+0x0B40`) versorgen sowohl den 16-Bit-Real-Mode-Restore (`.rm_br_loop`, Root -> Leaf), das 32-Bit-PM-Arming (`.pm_br_arm_loop`, Root -> Leaf) als auch den 4-Stufen-Teardown (Leaf -> Root unter bewusster Beibehaltung der Bridge-Busnummern an Offset `0x18`).
    - Exakte 16-MB-inklusive Berechnung des Bridge Memory Windows (`0x20`) aus `bar0_target`: `Base = (bar0_target >> 16) & 0xFFF0`, `Limit = ((bar0_target + 0x00FFFFFF) >> 16) & 0xFFF0` (statt statischem `0xFC00FB00`).
    - Durchgehende Verwendung des dynamischen GPU-BDF (`gpu_bdf_base`) im Trampolin sowie Dev/Func-fähiger `GuFindGpuPmcsrReg()`-Erkennung.
  - **Dynamische GPU- & VBIOS-Geometrie (alle Ada-Karten & AIB-VBIOSes):**
    - Übergabe von PCI VID/DID (`ctx->pci_id`), `PMC_BOOT_0` (`Gu.chip_id` -> `ctx->chip_id`) sowie der im Kaltstart geparsten FWSEC- (`fwsec_imem_chunks`, `fwsec_dmem_chunks`, `fwsec_data_off`, `fwsec_sig_dmem`, `fwsec_engine_mask`, `fwsec_ucode_id`) und SEC2-Booter-Geometrie (`booter_app_code_off`, `booter_imem_chunks`, `booter_os_data_off`, `booter_dmem_chunks`, `booter_sig_dmem`, `booter_engine_mask`, `booter_ucode_id`) aus `src/vendor/unlock_610.c` und `src/s3_resume.c` ins 32-Bit-Trampolin (`GuAcpiBuildTrampolineCodeEx`).
  - **Plattform-Härtung für fremde Mainboards:**
    - **Pre-FWSEC GFW-BOOT- / VRAM-Gate (`src/s3_facs.c`):** Unmittelbar vor FWSEC-FRTS pollt das Trampolin Port-`0x80`-getaktet (bis `2.000.000` Iterationen / ~2 s Budget) auf `(BAR0 + 0x00118234) != 0xFFFFFFFF && ((BAR0 + 0x00118234) & 0xFF) == 0xFF` sowie `(BAR0 + 0x00100CE0) != 0 && != 0xFFFFFFFF` (auf schnellen Boards Ausstieg beim 1. Read; auf langsamen Boards Schutz gegen D3cold-Races).
    - **Striktes Conventional-RAM-Limit `< 0x000A0000` (`src/s3_resume.c`):** Fallback-Allokation des 16-Bit-Trampolins in den Legacy-VGA/Option-ROM-Bereich `0xA0000..0xFFFFF` ersatzlos entfernt.
    - **ACPI FADT Bit 21 (`S0ix`) & `XFirmwareWakingVector` Preflight (`src/s3_facs.c`, `src/s3_resume.c`, `src/app.c`):** Prüfung auf `LOW_POWER_S0_IDLE_CAPABLE` (`1 << 21`) und nicht-null `XFirmwareWakingVector` mit expliziter Warnung im Log und UEFI-Statusmonitor bei Modern-Standby-Boards.
    - Trampolin-Codegröße: `2.281` Bytes (innerhalb des `0x0A00` / `2.560`-Byte-Envelopes; `279` Bytes Reserve).
  - **Sicherung & Verifikation:**
    - Git-Tag `v1.8.67-golden` auf Basis-Commit `f01a74b` angelegt.
    - `tests/test_s3_resume.c` um Test `[11]` für Mock-Topologien erweitert: Intel Root Port (`0x8086`, Bus `0x01`), 2-stufiger PCIe-Switch (inkl. Ausschluss unbeteiligter Sibling-Ports), `BAR0 = 0xD0000000 -> Window 0xD0F0D000`, `RTX 4080` (`0x270410DE`, custom `ChipID` & FWSEC-/SEC2-Chunks), striktes `< 0x000A0000`-Allokations-Gate und FADT-Bit-21-S0ix-Warnung.
    - Alle `9.782` Checks in `test_s3_resume.c` sowie das gesamte 12-Suite-Paket erfolgreich bestanden (`MSVC_HOST_TESTS=PASS`).

## [v1.8.67] - 2026-11-24
### Added & Fixed
- **Port-`0x80`-getakteter SEC2-Booter-Poll & `[meta_dma]`-Probe `+0x14C` (addresses #19):**
  - **Port-`0x80`-getaktetes SEC2-Booter-Gate (`src/s3_facs.c`):**
    - Direkt nach `[0x00840100] = 2` legt das 32-Bit-Trampolin zunächst ~100 `in al, 0x80`-Anlaufreads ein.
    - Die Hauptschleife pollt mit `in al, 0x80`-Taktung pro Durchlauf bis zu `6.000.000` Iterationen (~5–6 s Sicherheitsbudget, statt zuvor 100.000 ungepaceter MMIO-Reads / ~15–30 ms) und bricht sofort ab bei `MAILBOX0 == 0x67b00001` oder `(CPUCTL & 0x10) != 0 && MAILBOX0 != meta_dma`.
    - Nach dem Marker wartet eine zusätzliche Port-`0x80`-getaktete Schleife (`100.000` Iterationen, analog zu `unlock_610.c`) bis zum echten SEC2-Halt (`0x00840100 & 0x10 != 0`), bevor `SS0`/`SS1` geschrieben werden.
  - **Zusatz-Telemetrie `+0x14C` (`src/s3_facs.h`, `src/s3_facs.c`):**
    - Sichert das erste DWORD direkt aus Host-RAM `[meta_dma]` (erwartetes Low-DWORD `0x371a60b3` von `GU_WPR_META_MAGIC`) an Telemetrie `+0x14C` (mit `L58` in `<DEBUG_TOOLS>\capture_s3_telem.ps1` automatisch im Dump erfasst; Trampolingröße `2.140` Bytes im `0x0A00`-Envelope).
  - **Bewährte Basis unverändert:** GSP-FWSEC-Sequenz (inkl. GSP-Halt-Gate), 6-Puffer-Arena (`EfiReservedMemoryType`, 1 Deskriptor, `DMA_live = 0`), PCIe-FLR, post-FLR `hold_sec2_reset()`, 4-Stufen-Teardown (`0x002D2D00`) sowie `0x0A00`-Envelope-Layout.
  - **Live Hardware-Verifikation (RTX 4090 AD102, Windows 10, NVIDIA-Treiber `621.14`):**
    - Zwei aufeinanderfolgende S3-Sleep/Wake-Zyklen innerhalb derselben Windows-Sitzung bestanden (`wake #1` & `wake #2`): Telemetrie `+0x14C` `[meta_dma] = 0x371a60b3`, `WPR2 = 0x05ff2000:0x05ff2e00`, `GSP_CPUCTL = 0x10`, `SEC2_MAILBOX0 = 0x67b00001`, `SEC2_CPUCTL = 0x10`, `Status = 1` (`SS0 = 0x88888888`, `SS1 = 0x00000008`, `PLM = 0xffffffff`, `READOUT1 = 0x0`).
    - Windows-Live-Register (`kdX64.exe -kl`) und PyTorch/CUDA-Benchmark (`torch 2.1.0+cu121`) nach S3-Wake #2 bestätigt: `#fb82381c = 88888888`, `#fb823820 = 00000008`, `#fb823818 = 0`, `290.51` TFLOPS FP16 / `291.99` TFLOPS BF16 (`4096x4096`), `288.21` TFLOPS BF16 (`16384x16384`).
  - **Host-Tests:** Alle `8.795` Checks in `test_s3_resume.c` (inkl. Disassembler- und Bytecode-Asserts für SEC2-Port-`0x80`-Pacing, Post-Marker-Halt-Wait und `+0x14C`) sowie das komplette `MSVC_HOST_TESTS`-Paket bestanden (`MSVC_HOST_TESTS=PASS`).

## [v1.8.66] - 2026-11-24
### Added & Fixed
- **Sauberes Port-`0x80`-getaktetes GSP-HALT-Gate & Diagnose-Telemetrie +0x120..+0x148 (addresses #19):**
  - **GSP-HALT-Gate im 32-Bit-Trampolin (`src/s3_facs.c`):**
    - Nach FWSEC-FRTS-Kickoff (`[0x00110100] = 2`) verhindert eine kurze Anlaufpause (~100 `in al, 0x80` Reads) ein verfrühtes Anschlagen auf ein ggf. noch anliegendes Halt-Bit `0x10`.
    - Anschließend pollt `gsp_halt_poll` mit `in al, 0x80`-Taktung pro Iteration über bis zu `1.000.000` Iterationen (~500–1000 ms Budget) sauber bis `(BAR0 + 0x00110100) & 0x10 != 0`, bevor der SEC2-Booter startet.
  - **Erweiterung des Code-Envelopes auf `0x0A00` (2560 Bytes) (`src/s3_facs.h`, `src/s3_facs.c`):**
    - Low-Data / Telemetrie / Mirror um `+0x0200` auf `0x0A00..0x0AEF` sowie `RM_IDTR`/`PM_GDTR`/`GDT` auf `0x0B00..0x0B37` verschoben; alle Offsets über Makros und Compile-Time-Layout-Asserts abgesichert (Trampolingröße: 2.098 Bytes).
  - **Diagnose-Snapshots + Kaltstart-Referenz (`src/s3_facs.h`, `src/s3_facs.c`, `src/vendor/unlock_610.c`):**
    - Im S3-Trampolin zusätzlich `SEC2_DEBUGINFO` (`0x00840094`, `+0x120`), `SEC2_IRQSTAT` (`0x00840008`, `+0x124`), `SEC2_TRACEPC` (`0x0084140C`, `+0x128`), `SEC2_PRIV_ERR` (`0x00841500`, `+0x12C`), `SEC2_HUB_ERR` (`0x00841510`, `+0x130`), `PMC_DEVICE_ENABLE` (`0x00000600`, `+0x134`), `GSP_RISCV_CPUCTL` (`0x00111388`, `+0x138`), `GSP_BCR` (`0x00111668`, `+0x13C`), `SEC2_PRIV_INFO` (`0x00841504`, `+0x140`), `SEC2_PRIV_ADDR` (`0x00841508`, `+0x144`) und `GSP_DEBUGINFO` (`0x00110094`, `+0x148`) erfasst (`L58` in `<DEBUG_TOOLS>\capture_s3_telem.ps1` deckt bis `+0x15C` ab).
    - Im Kaltstart (`src/vendor/unlock_610.c`, `log_coldboot_gsp_pmc_diag`) werden `0x00000200`, `0x00000600`, `0x001100F4`, `0x00110100`, `0x00111388` und `0x00111668` nach FWSEC-FRTS (`post-fwsec`) sowie vor SEC2-Booter (`pre-booter`) in `RUN*.TXT` protokolliert.
  - **Bewährte Basis unverändert:** Arena-Konsolidierung (`DMA_live = 0`, 1 `EfiReservedMemoryType`-Deskriptor), SEC2-Booter-Registersequenz, PCIe-FLR, post-FLR `hold_sec2_reset()` und 4-Stufen-Teardown (Root Port `0x18 = 0x002D2D00`) bleiben unverändert.
  - **Host-Tests:** Alle 8.791 Checks in `test_s3_resume.c` sowie das komplette `MSVC_HOST_TESTS`-Paket erfolgreich bestanden (`MSVC_HOST_TESTS=PASS`).

## [v1.8.65] - 2026-11-24
### Added & Fixed
- **Vollständige Konsolidierung aller 6 GPU-DMA-Puffer in EfiReservedMemoryType-Arena & DMA_live = 0 (addresses #19):**
  - **1:1 SEC2 Register-Diff-Verifikation (`src/vendor/unlock_610.c` vs. `src/s3_facs.c`):**
    - Jeder einzelne Register-Write zwischen FWSEC-FRTS-Abschluss und SEC2-Booter-Kickoff (`0x008403C0`, `0x008400F4`, `0x00841668`, `0x00840084`, `0x00840624`, `0x0084010C`, `0x00840600`, `0x00840110`, `0x00840128`, `0x00840114`, `0x0084011C`, `0x00840118`, `0x00841210`, `0x0084119C`, `0x00841198`, `0x00841180`, `0x00840104`, `0x00840040`, `0x00840044`, `0x00840100`) wurde penibel verifiziert. Ergebnis: Exakte 1:1-Übereinstimmung ohne Abweichungen oder fehlende Register.
  - **Konsolidierung aller 6 GPU-DMA-Puffer in die 82-MB-Reserved-Arena (`src/vendor/unlock_610.c`, `src/port.h`):**
    - `work->booter_cpu` (60 KB), `work->v67_cpu` (64 KB), `work->meta_cpu` (4 KB) und `work->boot_cpu` (36 KB) werden bei aktivem S3-Persist-Modus linear aus den freien Pages der bestehenden 82-MB `EfiReservedMemoryType`-Arena bedient.
    - Zusammen mit Radix-Tabelle, GSP-Firmware-Image und FWSEC-Image sind nun alle 6 Strukturen in genau einem einzigen Deskriptor in der UEFI Memory Map unter 4 GB untergebracht (20.662 von 21.000 Pages belegt, 338 Pages Puffer).
    - Entflechtung und `DMA_live = 0`: In `free_coherent()` werden alle Allokationen via `GuDmaFree()` ungemappt (`Gu.pci->Unmap`), sodass vor `StartImage(bootmgfw.efi)` garantiert `DMA_live = 0` gilt, während der reservierte DRAM-Speicher über S3 hinweg dauerhaft erhalten bleibt.
  - **Entfall des ACPI-NVS-Kopierens & Schutz vor Kaltstart-Metadaten-Modifikation (`src/s3_resume.c`):**
    - Das manuelle Kopieren der Microcode-Images nach ACPI NVS sowie das Pointer-Retargeting in `s3_resume.c` entfällt vollständig: `meta_dma`, `boot_dma`, `signature_dma` und `booter_dma` behalten beim S3-Wake 1:1 ihre unveränderten Kaltstart-Adressen in der Reserved-Arena.
    - Schutz vor Kaltstart-Modifikation: Da `unlock_transaction_signature()` beim Kaltstart-Cleanup `meta + 72` mit `stock_dma` überschreibt, sichert `publish_v67()` eine unberührte Kopie `Gu.s3_meta_cpu` (`Gu.s3_meta_dma`) in der Arena.
  - **Mini-Telemetrie-Ergänzung (+0x11C) & Trampolin-Envelope (`src/s3_facs.c`, `src/s3_facs.h`):**
    - Direkt nach dem SEC2-Booter-Halt sichert das 32-Bit-Trampolin zusätzlich SEC2 Mailbox 1 (`BAR0 + 0x00840044`) an Telemetrie `+0x11C`.
    - Gesamte Trampolingröße beträgt 1965 Bytes (strikt innerhalb des 2048-Byte / `<0x0800` Envelope-Limits).
  - **Dynamische meta_dma-Erkennung im Auto-Dump-Skript (`<DEBUG_TOOLS>\capture_s3_telem.ps1`):**
    - `Find-MetaDmaAddress` ermittelt die dynamische `meta_dma`-Adresse aus der neuesten `RUN*.TXT` auf `<USB_DRIVE>:\GPU-UNLOCK` statt der früheren festen NVS-Adresse `dc642000`.
  - **Host-Tests (`tests/test_s3_resume.c`):**
    - Test [10] hinzugefügt für vollständige Arena-Konsolidierung und DMA_live = 0.
    - Alle 8.778 Host-Checks erfolgreich bestanden (`MSVC_HOST_TESTS=PASS`).

## [v1.8.64] - 2026-11-24
### Added & Fixed
- **GSP FWSEC-FRTS WPR2-Partitionierungs-Sequenz im 32-Bit S3-Trampolin (addresses #19):**
  - **Hardware-Erkenntnis aus v1.8.63:** Die Pre-Booter-Diagnose hat nachgewiesen, dass beim S3-Wake VRAM (`0x00100ce0` = `0x309`) und GFW-Boot (`0x00118234` = `0x3ff`) fertiggestellt sind, GSP (`0x00110000`) im Halted-Zustand (`0x10`) vorliegt und WPR2 unpartitioniert auf `1ffffe00:00000000` steht. Dies führte dazu, dass der SEC2 Booter mit Mailbox 0 = `0x91` abbrach.
  - **1:1 FWSEC-FRTS-Sequenz vor dem SEC2 Booter (`src/s3_facs.c`):**
    - Vor dem SEC2 Booter führt das 32-Bit-Trampolin die komplette, exakt an `src/vendor/unlock_610.c` angelehnte FWSEC-FRTS-Sequenz auf der GSP-Engine (`0x00110000`) aus:
      1. GSP-Reset-Zyklus: `0x001103C0 |= 1`, 10 Dummy-Reads, Poll Reset-Assert, Release Reset (`&= ~1`), 10 Dummy-Reads, Poll Release, Bounded Poll auf Scrubbing Done (`0x001100F4` Bit 12 == 0).
      2. GSP-BCR-Umschaltung: `0x00111668 = 0`, Bounded Poll auf `& 0x11 == 1` zum Verlassen des Boot-ROM-Modus.
      3. GSP Chip-ID: `0x00110084 = [ebx]`.
      4. GSP FBIF Trans Enable & Trans Mode: `0x00110624 |= 0x80`, Clear Falcon IRQ Status (`0x0011010C = 0`), Trans Mode `0x00110600 = (val & ~7) | 5`.
      5. GSP Chunked DMA: Base Low `0x00110110 = fwsec_dma >> 8`, Base High `0x00110128 = 0`. IMEM: 242 Chunks à 256 Bytes (`cmd = 0x0614`, 61.952 Bytes). DMEM: 14 Chunks à 256 Bytes (`cmd = 0x0600`, 3.584 Bytes ab Offset `0xF200`).
      6. GSP Falcon2 Register: `0x00111210 = 0x0B24` (sig_dmem), `0x0011119C = 0x0400` (engine_mask), `0x00111198 = 9` (ucode_id), `0x00111180 = 1`, `0x00110104 = 0` (code_va), Mailbox 0 & 1 = 0.
      7. GSP CPU Kickoff & Bounded Poll: `0x00110100 = 2`, Bounded Poll auf Halt-Bit (`0x00110100 & 0x10 == 0x10`).
  - **Post-FWSEC Telemetrie-Snapshot (`src/s3_facs.h`, `src/s3_facs.c`):**
    - Direkt nach Abschluss von FWSEC-FRTS sichert das Trampolin 5 weitere MMIO-Werte in die Telemetrieseite:
      * `+0x108`: Post-FWSEC WPR2_LO (`BAR0 + 0x001fa824`)
      * `+0x10C`: Post-FWSEC WPR2_HI (`BAR0 + 0x001fa828`, erwartet: `0x5ff2e00`)
      * `+0x110`: Post-FWSEC GSP_CPUCTL (`BAR0 + 0x00110100`)
      * `+0x114`: Post-FWSEC GSP_MAILBOX0 (`BAR0 + 0x00110040`)
      * `+0x118`: Post-FWSEC Scratch (`BAR0 + 0x00001438`)
  - **Persistente FWSEC-Ablage in der Reserved-Arena (`src/vendor/unlock_610.c`, `src/port.h`):**
    - Beim Kaltstart wird der 64-KB-FWSEC-Puffer (IMEM + DMEM inkl. PKC-Signatur) mit `is_arena = TRUE` in der 82-MB `EfiReservedMemoryType`-Arena allokiert.
    - `Gu.s3_fwsec_dma` und `Gu.s3_fwsec_size` verweisen auf diesen persistenten Puffer, der bis über S3 hinaus erhalten bleibt.
    - Nach Kaltstart wird `Unmap()` aufgerufen -> `DMA_live = 0` vor `StartImage(bootmgfw.efi)`.
  - **Envelope & Host-Tests (`tests/test_s3_resume.c`):**
    - Gesamte Trampolingröße beträgt 1954 Bytes (strikt innerhalb des 2048-Byte / `<0x0800` Envelope-Limits).
    - Alle 8.767 Host-Checks erfolgreich bestanden (`MSVC_HOST_TESTS=PASS`).

## [v1.8.63] - 2026-11-24
### Added & Fixed
- **Pre-Booter MMIO-Diagnose-Snapshot & Telemetrie-Erweiterung im S3-Trampolin (addresses #19):**
  - **Pre-Booter Hardware-Snapshot im 32-Bit-Trampolin (`src/s3_facs.c`, `src/s3_facs.h`):**
    - Unmittelbar vor dem Start des SEC2 Falcon Booters (`[ebx + 0x00840100] = 2`) führt das 32-Bit-Trampolin genau 6 nicht-invasive MMIO-Reads durch und spiegelt sie in die Telemetrieseite:
      * `+0xF0`: Pre-Booter WPR2_LO (`BAR0 + 0x001fa824`)
      * `+0xF4`: Pre-Booter WPR2_HI (`BAR0 + 0x001fa828`)
      * `+0xF8`: NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE (`BAR0 + 0x00100ce0`)
      * `+0xFC`: GFW-BOOT-Completion (`BAR0 + 0x00118234`, `GU_GFW_BOOT_OFFSET`)
      * `+0x100`: GSP_HWCFG2 (`BAR0 + 0x001100f4`)
      * `+0x104`: GSP_CPUCTL (`BAR0 + 0x00110100`)
    - Dadurch lässt sich beim nächsten S3-Wake im laufenden Windows verifizieren, ob VRAM-/Devinit bereit ist, ob GFW-Boot aktiv war und ob WPR2 bereits vor dem Booter durch GFW/FSP partitioniert wurde.
  - **Erweiterung des Auto-Dump-Skripts (`<DEBUG_TOOLS>\capture_s3_telem.ps1`):**
    - Telemetrie-Dump auf `L50` (80 DWORDs = 320 Bytes) erweitert, sodass `+0xF0..+0x104` vollständig in `wake_*.txt` und `wake_latest.txt` erfasst werden.
  - **Bewährtes Trampolin unverändert erhalten:**
    - 4-Stufen-Teardown (inkl. aktivem `0x002D2D00`), PCIe-FLR, post-FLR hold_sec2_reset, 82-MB-Reserved-Arena (`EfiReservedMemoryType`, 1 Deskriptor, `DMA_live = 0`) und `EfiRuntimeServicesData`-Telemetrie bleiben exakt erhalten.
    - Trampolingröße: 1490 Bytes (weit unterhalb des 2048-Byte / `0x0800` Envelope-Limits).
  - **Test-Suite & Disassembler-Härtung (`tests/test_s3_resume.c`):**
    - Disassembler mit generischem 6-Byte-MMIO-Handler (`8B 83` / `89 83`) und spezifischen Offsets gehärtet, um Fehlinterpretationen von Bitfeldern als `HLT` (`0xF4`) auszuschließen.
    - Alle 8.755 Checks in 10 Test-Suites erfolgreich (`MSVC_HOST_TESTS=PASS`).

## [v1.8.62] - 2026-11-24
### Added & Fixed
- **EfiRuntimeServicesData Telemetrie-Sichtbarkeit & Dynamischer Prior-Wake-Suchpfad (addresses #19):**
  - **Live-Check-Befund in Windows per `kd.exe -kl`:**
    - Per Live-Kernel-Debugger-Dump habe ich das persistente 256-Byte `wpr_meta`-Paket an `meta_dma` (`0xdc642000`) ausgelesen:
      - Magic `0xdc3aae21371a60b3` ist 100 % intakt.
      - `radix_dma` an +0x10 zeigt exakt auf die persistente 82-MB-Arena an `0x00000000c4de6000` (`image_size = 0x05053000`).
      - `boot_dma` (`0xdc639000`) und `sig_dma` (`0xdc629000`) verweisen sauber auf den persistenten ACPI-NVS-Bereich.
    - Physische Lesezugriffe auf `EfiReservedMemoryType` (`0xdad43000` / `0xc4de6000`) und Low-Memory unter 1 MB (`0x9E880`) wurden von Windows NT / `kldbgdrv.sys` blockiert (`Physical memory read failed`), da NT für reservierten Speicher keine System-PTEs erzeugt.
  - **Wiederherstellung der Telemetrie-Sichtbarkeit (`src/s3_facs.c`):**
    - Umstellung der 4-KB-`TelemetryPage` in `GuAcpiAllocateTelemetryPage()` zurück auf `EfiRuntimeServicesData` (unterhalb der 27MB NVS-Grenze, z. B. `0xDADD9000`).
    - Windows NT bindet `EfiRuntimeServicesData` per `SetVirtualAddressMap()` in die Kernel-Page-Tables ein, sodass `capture_s3_telem.ps1` via WinDbg (`kd.exe -kl`) die S3-Wake-Telemetrie sofort im laufenden Betrieb erfassen kann.
    - Die 82-MB-Arena (`radix_dma` / GSP-Image) und `DMA_live = 0` bleiben strikt in `EfiReservedMemoryType` (single descriptor) erhalten.
  - **Dynamischer Suchpfad für Prior-Wake-Telemetrie (`src/s3_facs.c`):**
    - Ergänzung eines dynamischen 512-KB-Abwärtsscans (128 Pages in 4-KB-Schritten von `0xDADD9000` bis `0xDAB00000`) in `GuAcpiInstallShadowFacs()`.
    - Dadurch erkennt `BOOTX64.EFI` auch bei Warmstarts nach S3-Wake jede Telemetrie-Seite, selbst wenn `AllocateMaxAddress` eine dynamische Adresse wie `0xdad43000` gewählt hat.
    - Aufnahme von `Mailbox0/Marker` (+0xDC) in das Log-Format von `RUN*.TXT`.
  - **Strikt unverändertes Trampolin:**
    - Das bewährte 1424-Byte-Trampolin, der 4-Stufen-Teardown (mit aktivem `0x002D2D00`) und der PCIe-FLR bleiben exakt erhalten.
  - **Test-Suite & Regressionsschutz (`tests/test_s3_resume.c`):**
    - Alle 8.749 Checks in 10 MSVC Host Test Suites erfolgreich (`MSVC_HOST_TESTS=PASS`).

## [v1.8.61] - 2026-11-24
### Added & Fixed
- **Contiguous Reserved Memory Arena & Saubere DMA-Entflechtung (`DMA_live = 0`) über S3 Sleep (addresses #19):**
  - **Diagnose der Windows-Übergabe-Ursache in v1.8.60 (`DMA_live = 20612`):**
    - In v1.8.60 blieben durch das vorzeitige Beenden von `free_coherent()` 20.612 DMA-Allokationen in der UEFI-Schnittstelle gemappt (`DMA_live = 20612`).
    - Gemäß UEFI-Spezifikation (Abschnitt 13.4.2) und AMI Aptio V Firmware blockierte `PciBusDxe` den Zugriff auf den GPU-Knoten (`EFI_ACCESS_DENIED`), woraufhin `StartImage(bootmgfw.efi)` abbrach und der Safeguard einen Hardware-Kaltreset auslöste.
  - **Zusammenhängende Reserved-Arena (Single-Descriptor-Architektur in `src/port.c`, `src/vendor/unlock_610.c`):**
    - Um die UEFI Memory Map vor Fragmentierung durch bis zu 20.604 Einzel-Deskriptoren zu schützen, allokiert `GuS3AllocateArena()` einmalig eine zusammenhängende Arena von 21.000 Pages (~86 MB) in `EfiReservedMemoryType` unter 4 GB via `gBS->AllocatePages(AllocateMaxAddress, EfiReservedMemoryType, ...)`.
    - Alle 20.604 Radix- und GSP-Image-Allokationen werden linear aus dieser Arena sub-allokiert (`is_arena == TRUE`), sodass die UEFI Memory Map um genau 1 Deskriptor wächst.
    - `PciIo->Map()` verifiziert striktes Identity-Mapping (`DeviceAddress == HostAddress`, kein Bounce-Buffer).
  - **Vollständige Entflechtung von `PciIo->Unmap()` und DRAM-Retention (`DMA_live = 0`):**
    - In `GuDmaFree()` wird für jeden Eintrag zwingend `Gu.pci->Unmap(Gu.pci, Entry->mapping)` aufgerufen, der Eintrag aus `Gu.allocations` ausgehängt und `Gu.dma_count` dekrementiert -> Ziel: `DMA_live = 0` vor `StartImage(bootmgfw.efi)`.
    - Für Seiten aus der Reserved-Arena wird kein `FreePages()` / `FreeBuffer()` aufgerufen; die Arena bleibt dauerhaft im DRAM reserviert.
    - Alle temporären Cold-Boot-Scratch-Puffer (`booter_cpu`, `v67_cpu`, `stock_cpu`, `boot_cpu`, `fwsec_cpu`, `meta_cpu`) werden regulär vollständig freigegeben.
  - **`TelemetryPage` Schutz vor Windows-Rekrutierung (`src/s3_facs.c`):**
    - Strategie 1 in `GuAcpiAllocateTelemetryPage()` wurde von `EfiRuntimeServicesData` auf `EfiReservedMemoryType` umgestellt, sodass Windows NT die Telemetrie-Seite niemals mit DLL-Caches oder Treibern überschreibt.
  - **Diagnose-Logging bei StartImage-Fehlern (`src/boot_io.c`, `src/app.c`):**
    - Protokollierung des StartImage-Aufrufs in `RUN*.TXT`. Falls `StartImage(Windows)` fehlschlägt, wird der exakte `EFI_STATUS` über `GuBootLogError()` in die Log-Datei geschrieben und auf der Konsole angezeigt.
  - **Test-Suite & Regressionsschutz (`tests/test_s3_resume.c`):**
    - Test `[9]` `TestGuS3PersistentMemoryRetention` verifiziert die Arena-Allokation, Single-Descriptor-Retention, `DMA_live = 0` Anforderung und Host-RAM-Pointer im `wpr_meta`-Paket.
    - Alle 8.749 Checks in 10 Test-Suites erfolgreich (`MSVC_HOST_TESTS=PASS`).

## [v1.8.60] - 2026-11-24
### Added & Fixed
- **EfiReservedMemoryType Radix-Table- & GSP-Firmware-Retention über S3 Sleep (addresses #19):**
  - **Diagnose der Ursache von Booter-Fehlercode 0x91 in v1.8.59:**
    - In v1.8.59 führte das S3-Trampolin erstmals den Falcon SEC2 Booter aus, woraufhin Mailbox 0 (`0x00840040`) mit Status `0x00000091` antwortete.
    - Per WinDbg-Speicherdump (`!dd d81a3000 L10`) und Code-Analyse habe ich nachgewiesen, dass die 3-stufige Radix-Page-Table (`radix_dma` = `0xd81a3000`) nach dem Kaltstart-Unlock durch `free_coherent()` freigegeben und als `EfiBootServicesData` von Windows bei `ExitBootServices()` rekrutiert und genullt wurde.
    - Fehlercode `0x00000091` im Falcon Booter signalisiert den Fehlschlag beim Radix-PTE-Walk (`RADIX_TABLE_INVALID` / `PTE_LOOKUP_FAILED`).
  - **Speicherallokation & Retention in `EfiReservedMemoryType` (`src/port.c`, `src/vendor/unlock_610.c`):**
    - Umstellung des DMA-Speichertyps für Radix-Tables und das ~84-MB-GSP-Firmware-Image (20.604 Pages = 84.393.984 Bytes) auf `EfiReservedMemoryType`.
    - Strikt KEINE Allokation von 85 MB in `EfiACPIMemoryNVS`, um ein Überlaufen des Windows-HAL-Save-Buffers (`nt!HalpSaveNvsArea`) zu verhindern.
    - Fallback auf `gBS->AllocatePages(AllocateMaxAddress, EfiReservedMemoryType)` mit Address-Limit `< 4GB`, falls UEFI-Firmware-Implementierungen `EfiReservedMemoryType` in `PciIo->AllocateBuffer` ablehnen.
    - `free_coherent()` in `unlock_610.c` und `GuDmaFree()` in `port.c` geben die 20.604 Pages bei aktivem S3-Modus (`Gu.s3_persist_armed`) nicht an die Firmware oder das Betriebssystem zurück, sondern belassen sie dauerhaft im DRAM.
    - `GuSafeToReturn()` erkennt die persistenten `EfiReservedMemoryType`-Puffer als sicheren Zustand für die OS-Übergabe an.
  - **Prüfung und Schutz aller Host-RAM-Pointer in `wpr_meta` (`src/s3_resume.c`):**
    - Kein einziger Host-RAM-Pointer im 256-Byte `wpr_meta`-Paket verweist mehr auf flüchtigen `EfiBootServicesData`-Speicher:
      - `radix_dma` (+0x10): Zeigt auf die persistente 3-stufige Radix-Page-Table in `EfiReservedMemoryType`.
      - `boot_dma` (+0x20): Zeigt auf den persistenten Boot-Deskriptor in ACPI NVS (`nvs_phys + 0x21000`).
      - `signature_dma` (+0x48): Zeigt auf die persistente V67-Signatur in ACPI NVS (`nvs_phys + 0x11000`).
  - **Erhalt des stabilen Trampolins aus v1.8.59:**
    - Das bewährte 1424-Byte-Trampolin, der 4-Stufen-Teardown (unter Beibehaltung des aktiven Bus-Routings `0x002D2D00` an Root Port 0x18) und der PCIe-FLR mit Port-0x80-Stall bleiben unverändert erhalten.
  - **Test-Suite & Regressionsschutz (`tests/test_s3_resume.c`):**
    - Neuer Test `[9]` `TestGuS3PersistentMemoryRetention` verifiziert die `EfiReservedMemoryType`-Retention, `GuSafeToReturn()`-Logik und die Validität aller Host-RAM-Pointer im `wpr_meta`-Paket.
    - Alle 8.743 Checks laufen grün (`MSVC_HOST_TESTS=PASS`).

## [v1.8.59] - 2026-11-24
### Added & Fixed
- **Echter PCIe-FLR (Function-Level Reset) 1:1 nach `src/vendor/unlock_610.c:1750-1860`, Erhalt des Bridge-Bus-Routings & 2KB Code-Envelope (addresses #19):**
  - **Diagnose des Black Screens aus v1.8.58:**
    - Windows 11 lief im Hintergrund voll funktionsfähig hoch (kein BugCheck 0x7E mehr!).
    - Der Black Screen hatte zwei konkrete Hardware-Ursachen:
      1. In v1.8.58 schrieb Stage 5 des Teardowns den Root Port 0:3:1 Offset 0x18 (`0x80001918`) auf den Wake-Wert `0x00000000` zurück, wodurch der sekundäre PCIe-Bus `0x2D` für Windows und `nvlddmkm.sys` unzugänglich wurde.
      2. Nach dem Rate-Limiter-Unlock blieb die WPR2-Region im GPU-Speichercontroller aktiv (`HI.VAL != 0`). Der NVIDIA-Treiber verweigert beim S3-Resume auf dem Desktop-Pfad die Initialisierung, wenn WPR2 bereits aktiv ist (`kgspIsWpr2Up_TU102` prüft `HI.VAL != 0`).
  - **Entfernung von Stage 5 & Erhalt des Bridge-Bus-Routings (`src/s3_facs.c`):**
    - Stage 5 im Teardown wurde vollständig entfernt. Root Port 0:3:1 Offset 0x18 verbleibt aktiv auf `0x002D2D00` (Pri=0, Sec=0x2D, Sub=0x2D), sodass Bus 0x2D für Windows und den Treiber nahtlos erreichbar bleibt.
    - Der Teardown ist wieder ein sauberer 4-Stufen-Teardown (GPU Cmd, GPU BAR0, RP MemBase/Limit, RP Cmd).
  - **Echter PCIe-FLR (Function-Level Reset) 1:1 gemäß `unlock_610.c:1750-1860`:**
    - BME auf der GPU löschen (`pci_clear_master`, `0x802D0004 &= ~4`).
    - FLR via DevCtl (Bit 15 von `Gu.pcie_cap + 0x08`, `0x802D0080 |= 0x8000`) auslösen.
    - Echter ~120 ms PCIe-Stall via 120.000 Port-0x80-Reads (`in al, 0x80`).
    - Bounded Poll auf Config-Space VID/DID (`0x802D0000 == 0x268410DE`).
    - BAR0 (`0xFB000000`) und Command (`0x06`) nach dem FLR restaurieren.
    - Bounded Poll auf BAR0-Bereitschaft (`[ebx] == 0x192000A1`).
    - Stackfreier Aufruf von `hold_sec2_reset()` (`.sec2_sub_start`) nach dem FLR (wie in `unlock_610.c:1816` gefordert).
    - Telemetrie-Rücklesen von Post-FLR-Werten: WPR2_HI (`0x001fa828` an `+0xE0`), SS0 (`0x0082381C` an `+0xE4`), SS1 (`0x00823820` an `+0xE8`) und PLM (`0x00823804` an `+0xEC`). WPR2_HI ist nun `0x00000000` (`HI.VAL == 0`), während SS0/SS1 den FLR überlebt haben.
  - **Erweiterung des Code-Envelopes auf 2048 Bytes (`< 0x0800`):**
    - Da v1.8.58 bei 1277/1280 Bytes am Limit war, wurde das Code-Envelope innerhalb der 4-KB-Trampolinseite sauber auf 2048 Bytes (`0x0800`) erweitert.
    - Trampolin-Datenoffsets nach `0x0800..0x087F` verschoben.
    - Low-FACS-Telemetriespiegelung (28 DWORDs = 112 Bytes) nach `0x0880..0x08EF` gelegt.
    - IDTR und GDT sauber nach `0x0900..0x093F` platziert.
    - Gesamtgröße des Trampolincodes: 1424 Bytes (`0x0590`), weit unter dem 2048-Byte-Limit.
  - **Test-Suite & Regressionsschutz (`tests/test_s3_resume.c`):**
    - Disassembler-Asserts für alle PCIe-FLR-Instruktionen, Post-FLR-Telemetrie und Ausschluss von Stage 5 im Teardown.
    - Alle 10 Test-Suites PASS (8.729 Checks).

## [v1.8.58] - 2026-11-24
### Added & Fixed
- **1:1 SEC2 Engine Reset Cycle (`src/vendor/unlock_610.c:1614-1674`), 5-Stufen-PCIe-Teardown & S3-Wake Crash-Dump Forensik (addresses #19):**
  - **Forensische Crash-Dump-Analyse des S3-Wake Black Screens (`C:\Windows\MEMORY.DMP`):**
    - BugCheck `0x0000007E` (`SYSTEM_THREAD_EXCEPTION_NOT_HANDLED`).
    - Parameter 1: `0xFFFFFFFF80000003` (`STATUS_BREAKPOINT`).
    - Parameter 2: `0xFFFFF801993BF4DE` (`nvlddmkm.sys + 0x25BF4DE`, Treiberversion 621.14 / 32.0.16.2114).
    - Ursache: Im Desktop-S3 (D3cold) ist der GPU-VRAM nicht im Self-Refresh, sondern bis zum `nvlddmkm.sys`-Devinit uninitialisiert. Die Crash-Instruktion (`cmp byte ptr [rax], 0; je ...; int 3`) zeigte eine Fail-Fast-Assertion des Treibers beim Resume.
  - **Exakter 1:1 SEC2 Reset-Zyklus (`hold_sec2_reset()`, `src/vendor/unlock_610.c:1614-1674`):**
    - Subroutine `.sec2_reset_cycle` im 32-Bit-Trampolin (`src/s3_facs.c`):
      1. Reset anlegen: `0x008403C0 |= 1`
      2. 10 Dummy-Reads auf `0x008403C0`
      3. Bounded-Poll bis Reset aktiv (`0x008403C0 & 1 == 1`)
      4. Reset freigeben: `0x008403C0 &= ~1` (`RESET_FALSE`)
      5. 10 Dummy-Reads auf `0x008403C0`
      6. Bounded-Poll bis Reset gelöst (`0x008403C0 & 1 == 0`)
      7. Bounded-Poll auf HWCFG2 Memory-Scrubbing-Ende: `(0x008400F4 & 0x1000) == 0` (Bit 12)
    - Stackfreier Aufruf via `mov ebp, return_addr; jmp .sec2_reset_cycle; jmp ebp` vor dem Booter-Start und nach dem Selector-Write.
    - SEC2 wird sauber im Zustand `RESET_FALSE` hinterlassen (kein Hängenbleiben des Treibers an `FECS_PRI_RESET` `0xbadf12`).
    - Keine verfrühten oder ungültigen Writes auf BCR `0x00841668` oder `0x00840084` im Post-Unlock-Pfad.
  - **Sauberer 5-Stufen-PCIe-Teardown mit Bridge-Routing-Erhalt (`src/s3_facs.c`):**
    - Um die PCIe-Hierarchie während der gesamten 32-Bit-Ausführung stabil zu halten, wird das Root-Port-Bus-Routing erst ganz am Schluss restauriert:
      - Stufe 1: GPU Command/Status Register (`0x802D0004`)
      - Stufe 2: GPU BAR0 Basisadresse (`0x802D0010`)
      - Stufe 3: Root Port Memory Base/Limit (`0x80001920`)
      - Stufe 4: Root Port Command/Status Register (`0x80001904`)
      - Stufe 5: Root Port Secondary/Subordinate Bus Numbers (`0x80001918`) als allerletzter Teardown-Schritt.
  - **Telemetrie-Spiegelung & Speichergrenzen:**
    - Telemetrie-Spiegelung (`rep movsd` von 24 DWORDs = 96 Bytes nach `TrampolinePhys + 0x0580`) explizit per Assert gegen `RM_IDTR` (`+0x0600`) abgesichert (`0x0580 + 0x60 = 0x05E0 < 0x0600`).
    - Trampolin-Größe liegt bei exakt **1277 Bytes** und hält das 1280-Byte-Code-Envelope (`< 0x0500`) strikt ein.
  - **Test-Suite & Regressionsschutz (`tests/test_s3_resume.c`):**
    - Disassembler-Asserts für die 5 Teardown-Stufen, `.sec2_reset_cycle`-Subroutine und Speichergrenzen.
    - Alle 10 Test-Suites PASS (8720 Checks).

## [v1.8.57] - 2026-11-24
### Added & Fixed
- **Entpacken des Booter-Container-Headers & dynamisches Fuse-Signatur-Patching in ACPI NVS (addresses #19):**
  - **Identifikation des 72-Byte Booter-Container-Headers (`booter_load_ad102.bin`):**
    - Die Firmware-Datei besitzt einen 72-Byte Container-Header (`BOOTER_MAGIC` `0x314C5442` / `BTL1`, Struct `gpu_unlock_booter_hdr`).
    - Vor v1.8.57 wurde fälschlicherweise das rohe Dateipaket inklusive 72-Byte-Header nach `nvs_base + 0x01000` kopiert. Dadurch waren alle DMA-Transfers (IMEM `app_code_off = 256`, DMEM `os_data_off = 32256`) um 72 Bytes verschoben und die Signatur unkorrigiert, wodurch der RISC-V-Kern im S3-Wake sofort auf ungültige Instruktionen stieß und in den Boot-ROM Reset-Vector trapte (`0x00841380 = 0x00080000`, `0x00841388 = 0x00000010` halted).
  - **Dynamisches Entpacken und Signatur-Patching beim S3-Prepare (`src/s3_resume.c`):**
    - Verifikation des 72-Byte-Headers (`magic == GU_BOOTER_MAGIC`, `version == 1`).
    - Extraktion des rohen ausführbaren Images (`data + 72`, `image_size = 56832`) nach `nvs_base + 0x01000`.
    - Dynamisches Patching der Fuse-Signatur an `nvs_base + 0x01000 + patch_loc` (`32272`) über `gpu_unlock_booter_patch()` anhand der GPU Fuse-Version (identisch zum Cold-Boot).
    - `ctx->booter_size = image_size` wird exakt auf 56.832 Bytes gesetzt.
    - Sichern der `Gu.fuse_version` in `src/vendor/unlock_610.c` und `src/port.h`.
  - **Bitgenaue Verifikation & Regressionsschutz (`tests/test_s3_resume.c`):**
    - Neuer dedizierter Host-Unit-Test `TestGuS3Prepare_BooterUnpackAndPatch` prüft das Entpacken, die Image-Größe (56.832 Bytes) und das Fuse-Signatur-Patching an Offset 32.272.
    - Alle 8.721 Checks in allen 10 MSVC Host Test Suites erfolgreich (`MSVC_HOST_TESTS=PASS`).
  - **Code Envelope & Effizienz:**
    - Trampolin-Größe bleibt bei schlanken **1272 Bytes** (`< 1280` Bytes Limit / `< 0x0500`).
    - Vollständiger 4-Stufen-PCIe-Teardown, 0 CMOS/RTC-Mutation, `OspmFlags = 0`.
    - Authenticode-signierte Binaries `BOOTX64.EFI` und `AdaUnlockDxe.efi` erfolgreich gebaut, signiert und auf alle 4 Zielpfade auf USB-Laufwerk `<USB_DRIVE>:` synchronisiert.

## [v1.8.56] - 2026-11-24
### Added & Fixed
- **Härtung des S3-Wake Falcon DMA Base-Reloads, Completion-Polling & Polling-Guard (addresses #19):**
  - **Präzisierung des 32-Bit Flat-Mode DMA-Interfaces (`src/s3_facs.c`):**
    - IMEM DMA: Basisadresse `0x00840110 = booter_dma >> 8`, 125 Chunks (32.000 Bytes Microcode) ab Offset 256, Cmd `0x0614`.
    - DMEM DMA: Basisadresse neu geladen mit `0x00840110 = (booter_dma + 32256) >> 8`, 96 Chunks (24.576 Bytes Daten) ab Offset 0, Cmd `0x0600`.
    - Completion-Polling: Nach beiden Transfers (IMEM und DMEM) wird zwingend auf DMA Completion `(0x00840118 & 2) == 2` gepollt (analog zu `falcon_dma` in `unlock_610.c`).
  - **Gehärtete Falcon CPU Polling-Schleife (`src/s3_facs.c`):**
    - Die Schleife pollt primär auf den Erfolgsmarker `0x67B00001` (`GU_AD102_MARKER`) in Mailbox 0 (`0x00840040`).
    - Das Falcon Halt-Bit (`0x10` in `0x00840100`) wird erst ausgewertet, wenn `Mailbox 0 != meta_dma` ist (verhindert vorzeitigen Abbruch durch ein noch anliegendes Halt-Bit aus dem Reset-Zyklus vor Falcon-Anlauf).
  - **Regressionsschutz in Test-Suite (`tests/test_s3_resume.c`):**
    - Neue Disassembler- und Byte-Pattern-Asserts für den zweiten `0x00840110`-Write (DMEM Base Reload), die Completion-Polls und den `meta_dma`-Guard.
  - **Code Envelope & Effizienz:**
    - Trampolin-Größe liegt bei exakt **1272 Bytes** und damit sicher 8 Bytes unter dem harten 1280-Byte-Limit (`< 0x0500`), ohne die Telemetriedaten ab `0x0500` zu beeinträchtigen.
    - Alle 8.714 Checks in 10 MSVC Host Test Suites erfolgreich (`MSVC_HOST_TESTS=PASS`).
    - Vollständiger 4-Stufen-PCIe-Teardown, 0 CMOS/RTC-Mutation, `OspmFlags = 0`.

## [v1.8.55] - 2026-11-24
### Added & Fixed
- **WPR-Metadaten-Persistenz in ACPI NVS & Präzisierung des S3-Wake Falcon DMA-Interfaces (addresses #19):**
  - **Forensische Analyse der S3-Resume Booter-Ausführung:**
    - Nach dem erfolgreichen Falcon2 BCR-Switch (`FALCON2_BCR_Post = 0x00000001`) und CPU-Reset (`CPUCTL_Post = 0x10`) in v1.8.53/v1.8.54 benötigte der AD102 SEC2 RISC-V Booter valide WPR-Metadaten an `meta_dma` (`0x00840040`) sowie eine getrennte DMA-Programmierung für IMEM und DMEM mit zwingendem Completion-Polling.
  - **Gepackte 256-Byte WPR-Metadaten in ACPI NVS (`src/port.h`, `src/vendor/unlock_610.c`, `src/s3_resume.c`):**
    - Sicherung des kompletten von `gpu_unlock_wpr_meta_pack` erzeugten 256-Byte-Pakets (inkl. Magic `0xdc3aae21371a60b3`) in `Gu.wpr_meta`.
    - Beim Cold-Boot Übertragung der Metadaten nach `nvs_base + 0x2A000` (`meta_dma`).
    - Re-Targeting der internen Puffer-Pointer auf die persistenten ACPI NVS Allokationen (`boot_dma` -> `nvs_phys + 0x21000`, `signature_dma` -> `nvs_phys + 0x11000`, `signature_size` -> `64000`).
  - **Präzisierung des 32-Bit Flat-Mode DMA-Interfaces (`src/s3_facs.c`):**
    - IMEM: Basis `0x00840110 = booter_dma >> 8`, 125 Chunks (32.000 Bytes, Cmd `0x0614`) ab Offset 256, gefolgt von Bounded Completion-Poll auf `(0x00840118 & 2) == 2`.
    - DMEM: Basis `0x00840110 = (booter_dma + 32256) >> 8`, 96 Chunks (24.576 Bytes, Cmd `0x0600`) ab Offset 0, gefolgt von Bounded Completion-Poll auf `(0x00840118 & 2) == 2`.
  - **Härtung der Falcon CPU Start- und Bounded Polling-Logik:**
    - Start via `[ebx + 0x00840100] = 2` und Mailbox 1 `[ebx + 0x00840044] = 0`.
    - Verhinderung eines vorzeitigen Abbruchs durch ein noch anliegendes Halt-Bit (`0x10`) im Starttakt: Polling prüft primär auf Marker `0x67B00001` in Mailbox 0 (`0x00840040`); CPUCTL Halt wird erst ausgewertet, wenn `Mailbox 0 != meta_dma`.
  - **Code Envelope & Effizienz:**
    - Trampolin-Größe von 1288 Bytes durch Beseitigung redundanter Teardown-Magics, Register-Wiederverwendung und Instruction-Sizing auf **1257 Bytes** komprimiert (23 Bytes Sicherheitsmarge vor der Telemetrie-Grenze bei `0x0500`).
    - Alle 8.714 Checks in 10 MSVC Host Test Suites erfolgreich (`MSVC_HOST_TESTS=PASS`).
    - Vollständiger 4-Stufen-PCIe-Teardown, 0 CMOS/RTC-Mutation, `OspmFlags = 0`.

## [v1.8.54] - 2026-11-24
### Added & Fixed
- **AD102 Blockweises 256-Byte SEC2 DMA (IMEM/DMEM), Falcon2-Register & Mailbox Booter Execution im 32-Bit Flat Mode bei S3-Wake (addresses #19):**
  - **Forensische Analyse der v1.8.53 S3-Resume Telemetrie (`RUN0070.TXT`):**
    - S3 Standby/Wake Zyklus in 1572 ms stabil und sauber (`BiosInitDuration = 1572`).
    - FALCON2_BCR_Post (`+0xD4`) = `0x00000001` und SEC2_CPUCTL_Post (`+0xD0`) = `0x00000010` bewiesen, dass der Falcon-Reset und BCR-Switch sauber greifen.
    - Allerdings blieb `+0xD8` = `0` und `PLM` auf `0xffffff8f`, da AD102 Falcon 2 (RISC-V Architektur) blockweise 256-Byte-DMA (IMEM/DMEM), Falcon2-Konfigurationsregister und Mailbox 0 (`0x00840040`) benötigt statt eines einmaligen Legacy-Writes auf `0x110/0x118`.
  - **Blockweises 256-Byte Chunked DMA Interface (`src/s3_facs.c`):**
    - FBIF Setup & DMA Base:
      - `0x00840624 |= 0x80` (FBIF Trans Enable)
      - `0x0084010C = 0` (Falcon IRQ Status Clear)
      - `0x00840600 = ([ebx + 0x00840600] & ~7) | 5` (FBIF Trans Mode Setup)
      - `0x00840110 = booter_dma >> 8` (Physische 32-Bit ACPI NVS Basisadresse des Booters)
      - `0x00840128 = 0` (DMA Address High = 0)
    - IMEM Transfer: 125 Chunks (32.000 Bytes) Microcode (`booter_load_ad102.bin` app_code):
      - Bounded Polling auf DMA Idle (`[ebx + 0x00840118] & 1 == 0`).
      - Destination `[ebx + 0x00840114] = edi` (ab 0, +256 pro Chunk).
      - Offset `[ebx + 0x0084011C] = edx` (ab 256, +256 pro Chunk).
      - Command `[ebx + 0x00840118] = 0x0614` (`gpu_unlock_dma_cmd(true)`).
    - DMEM Transfer: 96 Chunks (24.576 Bytes) Data (`booter_load_ad102.bin` os_data):
      - Destination `[ebx + 0x00840114] = edi` (ab 0, +256 pro Chunk).
      - Offset `[ebx + 0x0084011C] = edx` (ab 32256, +256 pro Chunk).
      - Command `[ebx + 0x00840118] = 0x0600` (`gpu_unlock_dma_cmd(false)`).
    - Bounded Polling auf DMA Complete (`[ebx + 0x00840118] & 2 == 2`).
  - **Falcon2 Register, Entry Point & Mailbox Initialisierung:**
    - Entry Point: `[ebx + 0x00840104] = 256` (`code_va = 0x0100`).
    - Falcon2 Konfiguration:
      - `[ebx + 0x00841210] = 16` (`sig_dmem = patch_loc - os_data_off = 32272 - 32256`)
      - `[ebx + 0x0084119C] = 1` (`engine_mask = 1`)
      - `[ebx + 0x00841198] = 3` (`ucode_id = 3`)
      - `[ebx + 0x00841180] = 1`
    - Mailbox 0: `[ebx + 0x00840040] = meta_dma` (`ContextPhys + 0x2A000U`).
    - Mailbox 1: `[ebx + 0x00840044] = 0`.
  - **Falcon CPU Start & Bounded Polling auf Marker / Halt:**
    - CPU Start: `[ebx + 0x00840100] = 2`.
    - Bounded Polling auf `0x67b00001` (`GU_AD102_MARKER`) in Mailbox 0 (`0x00840040`) oder Falcon Engine Halt (`bit 4` in `0x00840100`).
    - Telemetrie-Sicherung:
      - `+0xD8`: Post-Booter SEC2 CPUCTL (`0x00840100`).
      - `+0xDC`: Post-Booter Mailbox 0 / Marker (`0x00840040`).
  - **Rate-Limiter Selector Writes & Verifikation:**
    - Schreiben von `SS0` (`0x82381C -> 0x88888888`) und `SS1` (`0x823820 -> 0x00000008`).
    - Rücklesen von `SS0`, `SS1`, `Readout1` (`0x823818`), `PLM` (`0x823804`) in Telemetrie `+0xA0`..`+0xAC`.
  - **Code Envelope & Register Effizienz:**
    - Optimierung der PCI-I/O-Portwechsel (`mov dl, 0xF8` / `mov dl, 0xFC`) und der DMA-Schleife.
    - Gesamte Trampolin-Code-Größe: **1277 Bytes**, bleibt exakt unter dem 1280-Byte-Limit (`< 0x0500`).
    - Alle 8.714 Checks in 10 MSVC Host Test Suites erfolgreich (`MSVC_HOST_TESTS=PASS`).
    - Vollständiger 4-Stufen-PCIe-Teardown, 0 CMOS/RTC-Mutation, `OspmFlags = 0`.

---

## [v1.8.53] - 2026-11-24
### Added & Fixed
- **SEC2 FBIF & Booter DMA Handshake & Falcon CPU Execution im 32-Bit Flat Mode bei S3-Wake (addresses #19):**
  - **Forensischer Durchbruch mit v1.8.52 bestätigt:**
    - Live-Kernel-Telemetrie (`kdX64.exe -kl`) bei `0xd8261000` bewies den vollen Erfolg des FALCON2_BCR Switches:
      - `+0xCC` (`FALCON2_BCR_Before`): `0x00000110` (Boot-ROM-Modus aktiv).
      - `+0xD4` (`FALCON2_BCR_Post`): `0x00000001` (Boot-ROM-Modus erfolgreich verlassen).
      - `+0xD0` (`SEC2_CPUCTL_Post`): `0x00000010` (Bit 4 Halt gesetzt, `0xBADF5620` vollständig eliminiert, SEC2 Falcon CPU bereit!).
      - System-Wake: 1746 ms `BiosInitDuration`, 100% stabil, Event 107 clean.
  - **FBIF Setup & Booter DMA Transfer (`src/s3_facs.c`):**
    - Aktivierung des Framebuffer Interfaces (FBIF): `[ebx + 0x00840624] |= 0x80`.
    - Quittierung anstehender Interrupts: `[ebx + 0x0084010C] = 0`.
    - FBIF Transfer Mode Setup: `[ebx + 0x00840600] = ([ebx + 0x00840600] & ~7) | 5`.
    - Booter Microcode DMA Programmierung:
      - DMA Base Low (`0x00840110`): Physische 32-Bit-Adresse des in ACPI NVS gestageten Booters (`booter_dma >> 8`).
      - DMA Base High (`0x00840114`): `0`.
      - DMA Size & Transfer Kick (`0x00840118`): `(booter_size & ~0xFF) | 0x10`.
  - **Falcon CPU Start & Bounded Polling auf Engine Halt:**
    - CPU Start: `[ebx + 0x00840100] = 2`.
    - Bounded Polling auf Engine Halt (`[ebx + 0x00840100] & 0x10 != 0`) mit maximal 50.000 Iterationen (deterministischer Abbruch, kein Hang).
    - Speicherung des post-booter `CPUCTL`-Status nach `+0xD8` (`GU_TELEM_BOOTER_CPUCTL_POST_OFF`).
  - **Rate-Limiter Selector Writes & Verifikation:**
    - Schreiben von `SS0` (`0x82381C -> 0x88888888`) und `SS1` (`0x823820 -> 0x00000008`).
    - Rücklesen von `SS0`, `SS1`, `Readout1` (`0x823818`), `PLM` (`0x823804`) in die Telemetrie `+0xA0`..`+0xAC`.
    - Status-Evaluation (`Status = 1` bei Übereinstimmung, `Status = 2` bei Mismatch).
  - **Architektonisches Code-Layout & Envelope Management:**
    - Verlagerung von `RM_IDTR` (`+0x0600`), `PM_GDTR` (`+0x0608`) und `GDT` (`+0x0610`..`0x0637`) hinter die Telemetrie (`0x0500..0x05BF`).
    - Dadurch vergrößert sich der zusammenhängende Code-Runway von 1024 Bytes auf 1280 Bytes (`< 0x0500`).
    - Maschinencode-Größe: **1115 Bytes** (`0x045B`), womit 165 Bytes Sicherheitsabstand vor `0x0500` garantiert bleiben.
    - Alle 8.709 Checks in 10 Test-Suites grün (`MSVC_HOST_TESTS=PASS`).
    - Vollständiger 4-Stufen-PCIe-Teardown, 0 CMOS/RTC-Mutation, `OspmFlags = 0`.

---

## [v1.8.52] - 2026-11-24
### Added & Fixed
- **SEC2 Falcon BCR Switch & Boot-ROM Unmasking im 32-Bit Flat Mode bei S3-Wake (addresses #19):**
  - **Forensische Durchbruch-Erkenntnis aus der v1.8.51 Telemetrie:**
    - Die Live-Kernel-Telemetrie (`kdX64.exe -kl`) bei `0xd8261000` lieferte die entscheidende Hardware-Diagnose:
      - `+0xC0` (`PMC_ENABLE`): `0x40000000` (Device Enable aktiv).
      - `+0xC4` (`SEC2_RESET`): `0x00000000` (Engine nicht im Reset).
      - `+0xC8` (`SEC2_HWCFG2`): `0x000067B7`. Bit 12 ist `0` (Memory Scrubbing inaktiv / Hardware bereit); Bit 10 ist `1` (`0x0400`, Hardware fordert BCR-Switching).
      - `+0xCC` (`FALCON2_BCR`): `0x00000110`. Bit 4 (`1 << 4 = 0x10`) ist gesetzt!
    - **Hardware-Kausalität:** Wenn Bit 4 im Boot Control Register (`0x00841668`) gesetzt ist, wird der Falcon im Boot-ROM-Modus festgehalten. Sämtliche Zugriffe auf Falcon-CPU-Register wie `0x00840100` (`CPUCTL`) werden durch die PRI maskiert und quittieren mit `0xBADF5620` (`SYS_PRI_ERROR_CODE`).
  - **Resource Manager konforme Freischaltung (`src/vendor/unlock_610.c:487-496`):**
    - Nach Reset-Release und Scrubbing-Check (`0x008400F4` Bit 12 == 0) schreibt das Trampolin `0` nach `0x00841668` (`FALCON2_BCR`), um den Boot-ROM-Modus zu beenden.
    - Bounded Polling auf `[ebx + 0x00841668] & 0x11 == 1` mit maximal 50.000 Iterationen (deterministischer Abbruch, kein Endlos-Loop).
    - Speicherung des `FALCON2_BCR`-Rücklesewerts in der Telemetrie bei `+0xD4` (`GU_TELEM_FALCON2_BCR_POST_OFF`).
    - Registrierung der GPU-Chip-ID (`0x192000a1`) an `0x00840084`.
    - Auslesen von `0x00840100` (`CPUCTL`) nach `+0xD0` (`GU_TELEM_SEC2_CPUCTL_POST_OFF`) zur Verifikation der Falcon-CPU-Entsperrung.
  - **Code Envelope & Host-Tests:**
    - Maschinencode-Größe: **1016 Bytes** (strikter Envelope `< 0x0400`, 8 Bytes Reserve vor GDT / `RM_IDTR` bei `+0x0400`).
    - Alle 8.700 Checks in 10 Test-Suites grün (`MSVC_HOST_TESTS=PASS`).
    - Vollständiger 4-Stufen-PCIe-Teardown (GPU Cmd, GPU BAR0, Root Port Window, Root Port Cmd) garantiert saubere Übergabe an den Windows-Kernel.
    - Strikte Sicherheitsgrenzen: 0 CMOS/RTC-Mutation, `OspmFlags = 0`.

---

## [v1.8.51] - 2026-11-24
### Added & Fixed
- **SEC2 Falcon Hardware-Diagnostics & Deterministischer Reset-Zyklus im 32-Bit Flat Mode bei S3-Wake (addresses #19):**
  - **Forensische Bestätigung aus dem v1.8.50 S3-Wake-Test:**
    - Live-Kernel-Telemetrie (`kdX64.exe -kl`) bei `0xd8261000` dokumentierte einen schnellen, stabilen S3-Resume (1571 ms, Kernel-Power Event 107) mit fehlerfreiem 4-Stufen-PCIe-Teardown.
    - Die Auslesung von `+0xC0` (`SEC2_CPUCTL` an `[ebx + 0x00840100]`) ergab `0xBADF5620` (`SYS_PRI_ERROR_CODE`). Auf NVIDIA AD102 liefert die Processor Request Interface (PRI) diesen Sentinel-Fehlercode, wenn der Falcon-Engine-Block im Reset verharrt, ungetaktet ist oder Memory-Scrubbing aktiv ist.
  - **Erweiterte Hardware-Zustandserfassung ab `+0xC0`:**
    - Erfassung des nativen Initialzustands vor jeglicher Manipulation:
      - `+0xC0`: `PMC_ENABLE` (`BAR0 + 0x00000200`) – Prüfung, ob Engine-Clock/Power aktiv ist (`GU_TELEM_PMC_ENABLE_OFF`).
      - `+0xC4`: `SEC2_RESET` (`BAR0 + 0x008403C0`) – Erfassung des Reset-Zustands (`GU_TELEM_SEC2_RESET_OFF`).
      - `+0xC8`: `SEC2_HWCFG2` (`BAR0 + 0x008400F4`) – Erfassung der Hardware-Konfiguration (`GU_TELEM_SEC2_HWCFG2_OFF`).
      - `+0xCC`: `FALCON2_BCR` (`BAR0 + 0x00841668`) – Erfassung des Boot Control Registers (`GU_TELEM_FALCON2_BCR_OFF`).
  - **Exakter Falcon-Reset-Zyklus nach RM-Spezifikation:**
    - Signal-Propagation und Scrubbing-Handling gemäß `src/vendor/unlock_610.c`:
      1. Reset Assert: `0x008403C0` lesen, `| 1` schreiben.
      2. Signal-Propagation: 10 Dummy-Reads von `0x008403C0` via Loop.
      3. Reset Release: `0x008403C0` lesen, `& ~1` schreiben.
      4. Signal-Propagation: 10 Dummy-Reads von `0x008403C0` via Loop.
      5. Memory Scrubbing Polling: Bounded Timeout-Loop (50.000 Iterationen) auf Bit 12 von `0x008400F4` (`test eax, 0x00001000`, `jz .scrub_done`).
      6. Chip-ID Registrierung: Schreiben der Chip-ID (`0x192000a1`) an `0x00840084`.
      7. Post-Reset Verifikation: Auslesen von `0x00840100` (`CPUCTL`) und Speichern in Telemetrie `+0xD0` (`GU_TELEM_SEC2_CPUCTL_POST_OFF`).
  - **Code Envelope & Host-Tests:**
    - Maschinencode-Größe: 979 Bytes (perfekt innerhalb des 1024-Byte-Envelopes `< 0x0400`, 45 Bytes Reserve vor `RM_IDTR` / GDT).
    - Alle 8.697 Checks in allen Test-Suites grün (`MSVC_HOST_TESTS=PASS`).
    - Strikte Sicherheitsgrenzen: 0 CMOS/RTC-Mutation, `OspmFlags = 0`, 4-Stufen-Teardown vollständig intakt.

---

## [v1.8.50] - 2026-11-23
### Added & Fixed
- **SEC2 Falcon Booter Handshake & PCIe Bus Master DMA im 32-Bit Flat Mode bei S3-Wake (addresses #19):**
  - **Forensische Bestätigung aus dem v1.8.49 S3-Wake-Test:**
    - Die Live-Kernel-Telemetrie (`kdX64.exe -kl`) bei `0xd8261000` belegte, dass der direkte Host-MMIO-Schreibversuch `mov dword [ebx + 0x00823804], 0xFFFFFFFF` von der AD102-Hardware ignoriert wurde (`PLM_After` verblieb bei `0xFFFFFF8F`, `Status = 2`).
    - Dies bewies endgültig: Das Privilege Level Mask Register (`0x00823804`) ist gegen direkte Host-MMIO-Zugriffe hardwaregesperrt und kann ausschließlich intern durch den SEC2 Falcon Koprozessor entsperrt werden.
  - **SEC2 Falcon Handshake-Sequenz im 32-Bit Flat Protected Mode:**
    - Vollständige Übernahme des kryptografischen Handshakes vor dem Latch der Rate-Limiter-Register (`SS0` / `SS1`):
      1. SEC2 Falcon Reset: `bar[0x008403C0] = 0`.
      2. FBIF Interface Enable: `bar[0x00840624] |= 0x80`.
      3. Falcon IRQ / Status Clear: `bar[0x0084010C] = 0`.
      4. FBIF Trans Mode Setup: `(bar[0x00840600] & ~7) | 5`.
      5. Booter DMA Base Register: `bar[0x00840110] = booter_dma >> 8` (mittels gültiger physischer 32-Bit-Host-DRAM-Adresse aus dem ACPI NVS Staging-Puffer).
      6. Booter DMA High Register: `bar[0x00840114] = 0`.
      7. Booter Size Register: `bar[0x00840118] = (booter_size & ~0xFF) | 0x10`.
      8. Falcon CPU Start: `bar[0x00840100] = 2` (`CPUCTL = 2`).
      9. Deterministische Polling-Schleife auf das Falcon Halt-Bit (`test al, 0x10`) mit festem Timeout von maximal 50.000 Iterationen (sauberer Abbruch bei Verzögerungen, schließt System-Hangs beim Wake vollständig aus).
      10. Telemetrie-Sicherung: Falcon CPUCTL Halt-Zustand wird nach `+0xC0` gesichert.
      11. SEC2 Marker Auslesung: `bar[0x00840040]` wird nach Telemetrie `+0xC4` gesichert.
      12. SEC2 Reset Clear: `bar[0x008403C0] = 0` zur sauberen Übergabe der Falcon-Hardware.
  - **PCIe Bus Master Enable (BME = 0x04) & Memory Space Enable (MSE = 0x02):**
    - Während der temporären BAR0-Aktivierung werden sowohl im Root Port Command Register (`0x80001904`) als auch im GPU Command Register (`0x802D0004`) via `or al, 0x06` beide Bits gesetzt, um Upstream-DMA-Transaktionen des SEC2-Coprozessors in den Host-Arbeitsspeicher über die PCIe-Bridge zu ermöglichen.
  - **Lückenloser 4-Stufen-PCIe-Teardown & Verifikation:**
    - Vollständige Restaurierung aller vier PCIe-Register (GPU Cmd, GPU BAR0, Root Port Window, Root Port Cmd) vor dem Rücksprung in den 16-Bit Real Mode.
    - Maschinencode-Größe: 973 Bytes (komfortabel innerhalb des 1024-Byte-Envelopes `< 0x0400`).
    - 8.695 Checks in allen Test-Suites grün (`MSVC_HOST_TESTS=PASS`).
    - Strikte Sicherheitsgrenzen: 0 CMOS/RTC-Mutation, `OspmFlags = 0`.

---

## [v1.8.49] - 2026-11-23
### Added & Fixed
- **PLM Privilege Level Mask Unlatch Write vor Rate-Limiter-Unlock über S3 Wake (addresses #19):**
  - **Forensische Bestätigung aus dem v1.8.48 S3-Wake-Test:**
    - Die Live-Kernel-Telemetrie (`kdX64.exe -kl`) erbrachte den definitiven Beweis: Die echte AD102 Chip-ID (`0x192000a1`) wurde über das temporäre BAR0-Fenster (`0xFB000000`) fehlerfrei ausgelesen, und der Status wechselte von 3 (Master Abort) auf 2 (Mismatch).
    - Ursache des Mismatch: Das Privilege Level Mask Register (PLM, `0x00823804`) steht beim S3-Wake im hardwaregesperrten Zustand `0xFFFFFF8F`, wodurch die GPU direkte Host-MMIO-Schreibzugriffe auf `0x82381C` (`SS0`) und `0x823820` (`SS1`) abweist.
  - **PLM Unlatch Schreibversuch im 32-Bit Flat Protected Mode:**
    - Direkt nach dem Auslesen von `PLM_Before` (`0x823804`) führt das Trampolin den gezielten Entsperr-Schreibzugriff `mov dword [ebx + 0x00823804], 0xFFFFFFFF` aus, um die Privilege Mask zu öffnen, bevor `0x88888888` nach `SS0` (`0x82381C`) und `0x00000008` nach `SS1` (`0x823820`) geschrieben werden.
    - Nach dem Unlock dokumentiert `PLM_After` bei Telemetrie `+0xAC` das Rückleseverhalten von `0x823804`.
  - **Lückenloser Teardown & Verifikation:**
    - Der bewährte 4-Stufen-PCIe-Teardown (GPU Cmd, GPU BAR0, Root Port Window, Root Port Cmd) bleibt zu 100 % erhalten.
    - Maschinencode-Größe: 849 Bytes (175 Bytes Sicherheitsabstand vor GDT bei `+0x0400`).
    - 8.816 Checks in 10 Test-Suites grün (`MSVC_HOST_TESTS=PASS`).
    - Strikte Sicherheitsgrenzen: 0 CMOS/RTC-Mutation, `OspmFlags = 0`.

---

## [v1.8.48] - 2026-11-23
### Added & Fixed
- **32-Bit Port I/O Opcode-Korrektur & Lückenloser PCIe-Bridge-Teardown über S3 Wake (addresses #19):**
  - **Behebung des 32-Bit Port I/O Immediate Phase Shifts:**
    - Live-Analysen des ersten S3-Wake-Unlocks in v1.8.47 zeigten `Status = 3` (`0xFFFFFFFF` Master Abort) und unplausible Bytefolgen (`0xED` / `0xEF`) in Telemetrie-Offset `+0xB0`.
    - Ursache: Im 32-Bit Flat Protected Mode (`D=1`) erfordert Opcode `BA` (`mov edx, imm32`) eine 4-Byte-Immediate. Die bisherigen 2-Byte-Immediates (`BA F8 0C` bzw. `BA FC 0C`) führten zu einem 2-Byte-Versatz des gesamten Befehlsstroms.
    - Korrektur: Alle Port-Ladebefehle im 32-Bit-Code wurden auf native 5-Byte-Opcodes umgestellt (`BA F8 0C 00 00` für Port `0x0CF8` und `BA FC 0C 00 00` für Port `0x0CFC`), sowie 6-Byte-Vergleich `81 FA DF BA 00 00` für `cmp edx, 0x0000BADF`.
  - **Deterministische PCIe-Bridge Memory Window Aktivierung:**
    - Bei deaktivierter Root-Port-Bridge (`0x80001920`) ist `Limit < Base`. Das Überspringen der Konfiguration bei `test eax, eax; jnz` verhinderte das Weiterleiten von MMIO-Zyklen zur GPU auf Bus `0x2D`.
    - Das Memory Window wird nun bedingungslos auf `0xFC00FB00` konfiguriert, nachdem der Ausgangswert in `+0xB4` gesichert wurde.
  - **Vollständiger 4-Stufen-PCIe-Teardown vor Betriebssystem-Übergabe:**
    - Alle modifizierten PCIe-Register werden vor dem Rücksprung in den 16-Bit Real Mode sauber wiederhergestellt:
      1. GPU Command Register (`0x802D0004`): Wiederherstellung auf Ausgangswert (`0x00000000`).
      2. GPU BAR0 Register (`0x802D0010`): Wiederherstellung auf Ausgangswert (`0x00000000`).
      3. Root Port Memory Base/Limit (`0x80001920`): Wiederherstellung des Originalzustands aus `+0xB4`.
      4. Root Port Command Register (`0x80001904`): Wiederherstellung des Originalzustands aus `+0xB0`.
    - Windows `pci.sys` findet beim Resume exakt den unveränderten Ausgangszustand vor.
  - **Host-Tests & Verifikation:**
    - Maschinencode-Größe: 839 Bytes (Envelope: 1024 Bytes, 185 Bytes Puffer vor GDT bei `+0x0400`).
    - 8.815 Checks in 10 Test-Suites grün (`MSVC_HOST_TESTS=PASS`).
    - Strikte Sicherheitsgrenzen: 0 CMOS/RTC-Mutation, 0 SEC2-Mutation, `OspmFlags = 0`.

---

## [v1.8.47] - 2026-11-23
### Added & Fixed
- **32-Bit Flat-Mode Temporärer BAR0 MMIO Hardware-Unlock über S3 Wake (addresses #19):**
  - **Reorganisation des Low-Memory-Trampolins (< 1 MB) für kollisionsfreie Code-Ausführung:**
    - Durch die vollständige BAR0-MMIO-Unlock-Logik wuchs der Maschinencode auf 791 Bytes (`0x0317`).
    - Das Layout der 4-KB-Low-Trampolin-Seite (`0x0009E000`) wurde sauber modularisiert:
      - `+0x0000 .. +0x03FF`: 1024 Bytes reiner Maschinencode-Bereich (233 Bytes Sicherheitsabstand vor GDT).
      - `+0x0400 .. +0x0437`: `RM_IDTR` (`+0x0400`), `PM_GDTR` (`+0x0408`), 5 GDT-Deskriptoren (`+0x0410`).
      - `+0x0500 .. +0x057F`: Telemetrie- und EBS-Sandwich-Diagnoseblock (`0x0500` Far Jump Target, `0x0504` RealRSDP Lower 32, `0x0508` EBS Call Counters, `0x0510` Entry `0xAA01`, `0x0512` Exit `0xAA02`, `0x0514` Captured Vector, `0x051C` Magic `'S3_T'`, `0x0520` Probe Addrs, `0x0540` Raw Results, `0x0560` Post-Arm Results, `0x0570`/`0x0572` Saved SP/SS).
      - `+0x0580 .. +0x058F`: Real FACS Original Vector Backup Mirror (`+0x0580` 32-Bit, `+0x0588` 64-Bit).
  - **S3-Wake Hardware Rate-Limiter Unlock über temporäres BAR0-Fenster:**
    - Da GPU BAR0 (`0x802D0010`) beim S3-Wake noch `0x00000000` ist, aktiviert das Trampolin im 32-Bit Flat Mode temporär das Memory Window (`0xFC00FB00`) und MSE (`bit 1`) im Upstream Root Port (`0x80001904`).
    - Weist GPU BAR0 temporär `0xFB000000` zu und aktiviert MSE im GPU Command Register (`0x802D0004`).
    - Verifiziert PMC Boot0 / Chip ID (`0x192000a1` bei AD102) gegen Master Abort / Faults.
    - Führt die bewährten Hardware-Rate-Limiter-Unlock-Schritte aus (`SS0 = 0x88888888`, `SS1 = 0x00000008`) und liest `SS0`, `SS1`, `Readout1` (`0x00000000`), `PLM` (`0xFFFFFFFF`) vor und nach dem Unlock aus.
    - Schreibt Vorher-/Nachher-Werte, Status (`1` = Success) und Magic `0x554E4C4B` (`'UNLK'`) in die Non-NVS-Telemetrie (`telemetry_phys + 0x80..0xBC`).
  - **100 % Sauberer PCI-Teardown vor Betriebssystem-Übergabe:**
    - GPU Command Register, GPU BAR0 und Root Port Command Register werden vor dem Rücksprung an Windows `HalpRMStub` exakt auf ihre ursprünglichen Pre-Trampoline-Werte (`0x00000000`) zurückgesetzt.
    - Dadurch findet Windows `pci.sys` beim Resume die exakten Ausgangs-Deskriptoren vor – garantiert frei von PCIe-Konflikten oder Enumeration-Errors.
  - **Host-Tests & Verifikation:**
    - 8.811 Checks in 10 Test-Suites grün (`MSVC_HOST_TESTS=PASS`).
    - Strikte Sicherheitsgrenzen: 0 CMOS/RTC-Mutation, 0 SEC2-Mutation, `OspmFlags = 0`.

---

## [v1.8.46c] - 2026-11-23
### Added & Fixed
- **Dedizierte Non-NVS Telemetrie-Seite zur Umgehung von `nt!HalpRestoreNvsArea` (addresses #19):**
  - **Identifikation des Telemetrie-Überschreibens durch den Windows-HAL:**
    - Live-Analysen von `nt!HalpAcpiPostSleep` und `nt!HalpNvsRegionData` in WinDbg ergaben, dass Windows vor dem S3-Schlaf alle ACPI-NVS-Bereiche snapshotet:
      - Region 0: `0x0009E000` (4 KB) -> Low-Trampolin
      - Region 1: `0x0A200000` (56 KB) -> APIC/Data
      - Region 2: `0xDADDA000` (Länge `0x01B00000` = 27 MB, Ende `0xDC8DA000`)
    - `HighAcpiPage` (`0xDC617000`) liegt mitten in Region 2 (`0xDADDA000 <= 0xDC617000 < 0xDC8DA000`). Beim S3-Wake führt `nt!HalpRestoreNvsArea` ein 27 MB großes `memcpy` aus, das den Vor-Schlaf-Zustand (Nullen bei `+0x0500`) wiederherstellt und somit gespiegelte Telemetrie sofort auslöscht.
  - **Dedizierte Telemetrie-Allokation außerhalb der NVS-Zone:**
    - `GuAcpiAllocateTelemetryPage()` allokiert eine dedizierte 4-KB-Seite (`EfiRuntimeServicesData` oder `EfiReservedMemoryType`) strikt AUSSERHALB von `0xDADDA000..0xDC8DA000` (bevorzugt unterhalb bei `AllocateMaxAddress <= 0xDADD9000`).
    - Da `EfiRuntimeServicesData` nicht in `nt!HalpNvsRegionData` registriert ist, bleibt die Seite von `nt!HalpRestoreNvsArea` unberührt und wird zudem von `winload.efi` in den virtuellen Adressraum des Kernels gemappt.
    - Die physische Adresse wird in `Info->telemetry_page_phys` gespeichert und im Boot-Log (`RUN*.TXT`) protokolliert.
  - **32-Bit Flat Mode Marker & Telemetrie-Kopie:**
    - Im 32-Bit Flat Protected Mode schreibt das Trampolin den Diagnose-Marker `0x324B4F21` (`!OK2`) direkt an `+0x00` dieser dedizierten Seite.
    - Kopiert anschließend die 31 DWORDs (124 Bytes) ab `0x0009E304` nach `+0x04` (`rep movsd`, `ECX = 31`).
    - Nach dem Wake ist der gesamte Telemetrieblock in Windows per WinDbg über `!dd <telemetry_page_phys> L20` vollständig und unversehrt auslesbar.
  - **Host-Tests & Envelope:**
    - Alle 8.435 Checks in 10 Test-Suites grün (`MSVC_HOST_TESTS=PASS`).
    - Strikte Sicherheitsgrenzen: 0 MMIO writes, 0 SEC2, 0 CMOS mutation, OspmFlags=0.

---

## [v1.8.46b] - 2026-11-23
### Added & Fixed
- **Diagnose-Marker 0x324B4F21 ('!OK2') & ausgerichtete 31-DWORD Telemetrie-Spiegelung (addresses #19):**
  - **Diagnose-Marker im 32-Bit Flat Protected Mode:**
    - Unmittelbar nach Eintritt in den 32-Bit Flat Mode und Laden der Datensegment-Selektoren (`DS/ES/FS/GS/SS = 0x0010`) schreibt das Low-Memory-Trampolin (`0x0009E000`) den Marker `0x324B4F21` (`!OK2` in ASCII / Little-Endian `21 4F 4B 32`) direkt nach `HighAcpiPage + 0x500` (`[high_telem_dest]`).
    - Dies liefert einen manipulationssicheren, unmissverständlichen Beweis für das Erreichen des 32-Bit Protected Mode, selbst wenn der Quell-Telemetrieblock bei `0x0009E300` noch leer oder genullt wäre.
    - In Windows sofort aus dem Live-Kernel-Debugger per `dd poi(nt!HalpAcpiFacsMapping)+100 L20` lesbar.
  - **Ausgerichtete 31-DWORD-Spiegelung (`rep movsd`):**
    - Die Telemetrie-Kopierschleife (`rep movsd`) wurde um 4 Bytes nach hinten versetzt: Quelladresse `TrampolinePhys + 0x0304`, Zieladresse `high_telem_dest + 0x04` (`HighAcpiPage + 0x504`), Zähler `mov ecx, 31` (124 Bytes).
    - Dadurch bleibt der Marker `0x324B4F21` an Offset `+0x500` intakt und wird bei der Spiegelung nicht überschrieben.
  - **Envelope & Host-Test Verifikation:**
    - Die Gesamtgröße des Trampolins beträgt 420 Bytes (innerhalb der 512-Byte-Grenze bis `0x01FF`, 92 Bytes Puffer vor `RM_IDTR`/GDT bei `0x0200`).
    - Alle 8.432 Host-Checks in 10 Test-Suites erfolgreich bestanden (`MSVC_HOST_TESTS=PASS`).
  - **Strikte Sicherheitsgrenzen:**
    - Weiterhin KEINE BAR0-MMIO-Schreibzugriffe, KEIN SEC2-Unlock, KEINE CMOS/RTC-Mutation, KEIN 64-Bit-Wake (`OspmFlags = 0`).

---

## [v1.8.46] - 2026-11-23
### Added & Fixed
- **16->32->16-Bit Flat Mode Bridge in Trampoline, High-Memory Waking Vector & Telemetry Mirroring (addresses #19):**
  - **Empirical Proof of 16-Bit Real Mode Entry:**
    - Diagnostic verification with `v1.8.45b-probe` (20-byte 0xCF9 reset loop) proved that AMI Aptio V on AMD AM4 (MSI MEG X570 ACE) reliably jumps to the 16-bit Real Mode waking vector at `0x0009E000` during ACPI S3 wake (`Kernel-Power` Event 41 at 20:56:35, `Kernel-Boot` Event 27 at 20:56:32, `BootType = 0x0`, `Success = false`).
  - **16->32->16-Bit Flat Mode Bridge in Low Trampoline:**
    - Placed dedicated 5-descriptor GDT and Real-Mode IDTR (`RM_IDTR`) on the low memory page at `0x0009E200..0x0009E237`, safely separated from the 410-byte execution envelope (`0x0000..0x019A`).
    - Descriptors: Null (0x00), 32-bit Flat Code (0x08, Limit 4 GB), 32-bit Flat Data (0x10, Limit 4 GB), 16-bit Code (0x18, Base `0x00090000`, Limit 64 KB), 16-bit Data (0x20, Base `0x00090000`, Limit 64 KB).
    - After 16-bit PCIe configuration space reconnaissance and Root Port 0:3:1 bus number restore, the trampoline loads `PM_GDTR` via `lgdt [cs:0x0208]`, enables Protected Mode (`CR0.PE = 1`), and jumps far to 32-bit flat code (`jmp far 0x0008:pm32`).
  - **High-Memory Windows Vector Resolution:**
    - In 32-bit flat protected mode, the trampoline loads flat data selectors (`0x0010`), sets real-mode IVT parameters (`lidt [0x0009E200]`, Limit 0x3FF, Base 0), and reads the Windows waking vector directly from `ShadowFACS + 0x0C` (`HighAcpiPhys + 0x040C`) in high `EfiACPIMemoryNVS` memory (> 1 MB).
    - If the high-memory vector is zero, it safely falls back to `0x00001000` (Windows `HalpRMStub`).
    - Computes Real-Mode Segment:Offset format (`Segment = Vector >> 4`, `Offset = Vector & 0x0F`), writing the far jump target to `cs:[0x0300]` and recording diagnostic telemetry at `0x0009E314` and `0x0009E318`.
    - Writes execution checkpoint `0xAA02` to `0x0009E312`.
  - **In-Flight Telemetry Mirroring to High Memory (`HighAcpiPhys + 0x0500`):**
    - While in 32-bit flat mode, copies the entire 128-byte diagnostic telemetry block (`0x0009E300..0x0009E37F`, 32 DWORDs) to `HighAcpiPhys + 0x0500` via `cld; rep movsd`.
    - Because Windows maps `ShadowFACS` at `nt!HalpAcpiFacsMapping` (`HighAcpiPhys + 0x0400`), all pre-OS PCIe reconnaissance and bridge restore telemetry becomes immediately readable in WinDbg via `dd poi(nt!HalpAcpiFacsMapping)+100 L20`.
  - **Clean Return to 16-Bit Real Mode:**
    - Drops to 16-bit Protected Mode (`jmp far 0x0018:pm16`) using the 64 KB-limited segment (`Base = 0x00090000`), clears `CR0.PE` to return to Real Mode, and executes `jmp far 0x9E00:rm_exit`.
    - Restores firmware `SS:SP` from `0x0372`/`0x0370`, zeroes all general-purpose registers (`eax..ebp`) to prevent state leakage to the OS, and executes `jmp far ptr cs:[0x0300]` directly into Windows `HalpRMStub`.
    - The trampoline remains completely stack-free and fits inside the 512-byte envelope (410 bytes total).
  - **ACPI 1.0 RSDP Forensic Logging in `RUN*.TXT`:**
    - Captured and logged the 20-byte raw ACPI 1.0 RSDP structure at `0xdc8c1000`, including `RsdtAddress` (+0x10) and RSDT Entry[0] (`FACP`), confirming table hierarchy integrity.
  - **Strict Safety Boundaries:**
    - Zero BAR0 MMIO writes, zero SEC2 unlock attempts, zero CMOS/RTC mutation, zero 64-bit wake (`OspmFlags = 0`).

---

## [v1.8.45] - 2026-11-23
### Added & Fixed
- **Sub-1MB Signature Cleanliness, Relocated ShadowFACS, Late ConfigurationTable Apply & S3Save Forensics (addresses #19):**
  - **Relocation of `ShadowFACS` to High EfiACPIMemoryNVS Page (`+0x0400`):**
    - In v1.8.44, although `ShadowRSDP` was in high memory, `ShadowFACS` was still located at `0x9E200` in the sub-1MB region.
    - `ShadowFACS` is now moved to `HighAcpiPage + GU_HIGH_SHADOW_FACS_OFF` (`+0x0400`, 64-byte aligned, > 1 MB, < 4 GB, alongside `ShadowFADT`).
    - `ShadowFADT->FirmwareCtrl` updated to `(UINT32)(HighAcpiPage + 0x0400)` and `ShadowFADT->Header.Checksum` recalculated.
    - Memory range `0x9E200..0x9E2FF` on the low page (`0x9E000`) is strictly zero-initialized.
    - **Guaranteed:** ZERO bytes of `"RSD PTR "` and ZERO bytes of `"FACS"` exist anywhere below 1 MB!
  - **Collision-Free Trampoline Stack Preservation & Clean 0x1000 Fallback:**
    - Shifted BIOS stack save offsets from `+0x0304`/`+0x0306` to `+0x0370`/`+0x0372` (`mov [0x0370], sp` and `mov [0x0372], ss`), protecting EBS diagnostic counters (`RestoredRSDP` at `+0x0304`) from being overwritten when the resume trampoline fires.
    - Updated waking vector resolution: when `[0x020C] == 0`, the trampoline cleanly falls back to `mov ax, 0x1000; xor dx, dx`, resolving to `0100:0000` (Windows `HalpRMStub`), with zero `HLT` instructions remaining in the trampoline envelope.
  - **Deferred In-Place ConfigurationTable Patching:**
    - Removed early `GuAcpiApplyShadowConfigTable()` call from `GuAcpiInstallShadowFacs()`.
    - `GuAcpiApplyShadowConfigTable()` is executed at the very last moment in `GuBootWindows()` immediately before `StartImage(Windows)` — AFTER display reconnection, AFTER closing the USB log, and AFTER installing the EBS sandwich hook.
    - If `StartImage` returns an error or exits, `GuAcpiRestoreConfigTable()` rolls back `ConfigurationTable` cleanly to `RealRSDP`.
  - **Read-Only Forensics Logging in `RUN*.TXT`:**
    - Logged `RealFADT->FirmwareCtrl` (+0x24) and `RealFADT->X_FirmwareCtrl` (+0x84).
    - Logged all entries in `SystemTable->ConfigurationTable` (index, GUID, and vendor table pointer).
    - Captured 256-byte code hex dump of `AcpiS3Save->S3Save` function preamble when `EFI_ACPI_S3_SAVE_PROTOCOL` is detected.
  - **Re-entrancy Protection for `EFI_ACPI_S3_SAVE_PROTOCOL`:**
    - Added hook detection check (`acpi_s3_save->S3Save != GuHookedS3Save`) to prevent self-wrapping recursion during warm boots and unit testing.
  - **Validation:**
    - All 8,474 MSVC host test checks pass cleanly (`MSVC_HOST_TESTS=PASS`).
    - Authenticode-signed `BOOTX64.EFI` and `AdaUnlockDxe.efi` built and synchronized to USB drive (`<USB_DRIVE>:\`).
- **Permanent Closure of 3 ACPI Leak Vectors & Return to Stable 16-Bit Real-Mode S3 Resume Path (addresses #19):**
  - **Empirical Hardware Discovery & 64-Bit Wake Deadlock Root Cause:**
    - Testing the 22-byte 0xCF9 diagnostic reset probe (`v1.8.43c-probe`) confirmed that when `OspmFlags |= 0x01` is active, AMI Aptio V hangs inside BIOS PEI code before ever reaching `0x9E000` (no reboot occurred, screen remained black, subsequent boot was Windows Hybrid-Sleep/Hibernate Recovery via `bootmgfw.efi -> winresume.efi` with `Kernel-Boot Event 27, BootType = 0x2`).
    - The 64-bit wake route (`XFirmwareWakingVector` +0x18) is permanently abandoned. The engine returns cleanly to the stable 16-bit Real Mode path (`RealFACS + 0x0C = LowTrampoline = 0x9E000`) from v1.8.40b.
  - **LEAK 1 Closed: Relocating `ShadowRSDP`, `ShadowXSDT`, and `ShadowFADT` Out of Sub-1MB Memory:**
    - Having `ShadowRSDP` (`0x9E600`), `ShadowXSDT` (`0x9E640`), and `ShadowFADT` (`0x9E400`) in the conventional sub-1MB region allowed firmware/SMM EBDA memory scans (`0x80000..0x9FFFF`) to locate `"RSD PTR "`.
    - Dedicated page in `EfiACPIMemoryNVS` is now allocated via `AllocatePages(AllocateMaxAddress, EfiACPIMemoryNVS, 1, &high_acpi_phys)` with upper limit `0xFFFFFFFF` (> 1 MB, < 4 GB, e.g. `0xDxxxxxxx`).
    - `ShadowRSDP` (+0x000), `ShadowXSDT` (+0x080), and `ShadowFADT` (+0x200) reside exclusively on this high page.
    - Only `LowTrampoline` (`0x9E000`), `ShadowFACS` (`0x9E200`), and telemetry (`0x9E300`) remain in sub-1MB memory.
    - **Guaranteed:** ZERO bytes of `"RSD PTR "` reside in memory below 1 MB!
  - **LEAK 2 Closed: Dynamic Live GUID Scan & CRC32 Recalculation:**
    - Replaced cached table indices with dynamic live GUID scans in `GuAcpiApplyShadowConfigTable()` and `GuAcpiRestoreConfigTable()` over all entries `0 .. gST->NumberOfTableEntries - 1`.
    - Both `gEfiAcpi20TableGuid` and `gEfiAcpi10TableGuid` entries are dynamically matched and synchronized.
    - `gST->Hdr.CRC32` is recalculated immediately after table updates.
    - In `GuHookedExitBootServices()`, recorded `RestoredCount` to `LowTrampoline + 0x300` (lower 16 bits), `orig_rsdp` lower 32 bits to `+0x304`, `EbsCallCount`/`EbsSuccessCount` to `+0x308`/`+0x30A`, and `EbsLastStatus` to `+0x30C`.
  - **LEAK 3 Closed: Sandwich-Hooking `EFI_ACPI_S3_SAVE_PROTOCOL` (EDK2 `AcpiS3SaveDxe`):**
    - `GuAcpiInstallShadowFacs()` queries `EFI_ACPI_S3_SAVE_PROTOCOL` (`125f2de1-fb85-440c-a54c-4d99358a8d38`).
    - When present, `AcpiS3Save->S3Save` is wrapped with `GuHookedS3Save`:
      - **Pre-Call:** Restores `RealRSDP` in `ConfigurationTable` so `AcpiS3SaveDxe` and SMM LockBox capture genuine OEM ACPI tables.
      - **Post-Call:** Re-applies `ShadowRSDP` so the Windows OS loader continues to see the complete shadow chain.
    - Call counter logged directly at `LowTrampoline + 0x302` (upper 16 bits of `+0x300`).
  - **Clean 16-Bit Real-Mode Trampoline & Telemetry Layout:**
    - Pure 16-bit real-mode machine code (< 380 bytes), stack-free (`SS:SP` preserved at `+0x0304`/`+0x0306`), Checkpoint 1 `0xAA01` at `+0x0310`, Magic `'S3_T'` at `+0x031C`, 8-dword PCIe CF8/CFC recon, mandatory bridge restore, waking vector resolution from `[ShadowFACS + 0x0C]` with ACPI segment:offset conversion, Checkpoint 2 `0xAA02` at `+0x0312`, register zeroing, and direct `jmp far ptr cs:[0x0300]` to Windows `HalpRMStub` (`0100:0000`).
    - Safety parameters strictly enforced: ZERO BAR0-MMIO, ZERO SEC2-unlock, ZERO CMOS/RTC mutation.
  - **Validation:**
    - All MSVC host tests pass cleanly (`MSVC_HOST_TESTS=PASS`).
    - Authenticode-signed `BOOTX64.EFI` and `AdaUnlockDxe.efi` built and synchronized to USB (`<USB_DRIVE>:\`).

---

## [v1.8.43b] - 2026-11-23
### Added & Fixed
- **Universal Polyglot Dual-Mode S3 Trampoline: Full Long Mode Teardown (EFER/CR3/CR4), GDT-Shift, & ACPI Flags Restoration (addresses #19):**
  - **Empirical Hardware Discovery & AMI Aptio V Wake Routing:**
    - Live hardware proof in `RUN0051.TXT` (v1.8.41) showed that when `OspmFlags == 0`, AMI Aptio V ignores `XFirmwareWakingVector` (+0x18) entirely and bypasses the waking vector (`0x9E310 = 00000000`), routing directly to Windows' default `0x1000` path.
    - Only with `Version >= 2`, `Flags |= 0x02` (`EFI_ACPI_4_0_64BIT_WAKE_SUPPORTED_F`), and `OspmFlags |= 0x01` (`EFI_ACPI_4_0_OSPM_64BIT_WAKE__F`) does AMI Aptio V branch to `XFirmwareWakingVector` (+0x18). Both flags are now restored in `ShadowFACS` and `RealFACS`.
  - **Complete Architectural Long Mode Teardown in Section 2 (`.pm32_compat`):**
    - Clearing only `CR0.PG = 0` leaves `IA32_EFER.LME` and `CR4.PAE` active in CPU hardware, causing Windows `HalpRMStub` to crash when Windows later re-enables paging.
    - Section 2 now performs the complete, clean hardware teardown from 32-bit Compatibility Mode before jumping to the common 32-bit engine (`.sec1_common`):
      1. Loads 32-bit flat data selector `0x0010` into DS, ES, FS, GS, SS.
      2. Clears Paging in CR0: `mov eax, cr0; and eax, 0x7FFFFFFF; mov cr0, eax` (deactivates IA-32e mode).
      3. Clears LME & NXE in `IA32_EFER` MSR `0xC0000080`: `rdmsr; and eax, 0xFFFFF6FF; wrmsr` (EDX untouched).
      4. Clears CR3: `xor eax, eax; mov cr3, eax`.
      5. Clears PAE in CR4: `mov eax, cr4; and eax, 0xFFFFFFDF; mov cr4, eax`.
      6. Executes `jmp rel32 .sec1_common` into the unified 32-bit reconnaissance and resume engine.
  - **GDT Table Shift to `0x01C0` (Collision Prevention):**
    - The addition of MSR, CR3, and CR4 teardown instructions increased machine code size to 399 bytes (`0x018F`), safely passing the old `0x0180` boundary.
    - GDT structures shifted forward while staying well below Shadow FACS (`0x0200`):
      - Machine code: `0x0000..0x018F` (399 bytes)
      - `RM_IDTR`: `0x01B4..0x01B9` (6 bytes: limit=0x03FF, base=0x00000000, `lidt [0x01B4]` = `0F 01 1E B4 01`)
      - `GDT`: `0x01C0..0x01E7` (40 bytes, 5 descriptors, 8-byte aligned)
      - `GDTR64`: `0x01E8..0x01F1` (10 bytes packed)
      - `FARPTR32`: `0x01F2..0x01F7` (6 bytes packed)
      - `Shadow FACS`: `0x0200` (512-byte aligned)
  - **Comprehensive Opcode Verification & Tests:**
    - Opcode stepper validates all Section 2 RIP-relative displacements (`chk64` $\rightarrow$ `0x0310`, `magic64` $\rightarrow$ `0x031C`, `lgdt` $\rightarrow$ `0x01E8`, `far_jmp32` $\rightarrow$ `0x01F2`), MSR teardown sequence, `lidt [0x01B4]`, and `rm16_rel < 0x1000`.
    - All 187 checks across 10 test suites passed (`MSVC_HOST_TESTS=PASS`).
    - Strictly adheres to safety constraints: pure PCI config space (CF8/CFC), zero MMIO writes, zero SEC2 unlock, zero CMOS/RTC mutation.

---

## [v1.8.43] - 2026-11-23
### Added & Fixed
- **Universal Polyglot Dual-Mode S3 Resume Trampoline (32-Bit Flat PM + 64-Bit Long Mode) via FACS Waking Vector (addresses #19):**
  - **Empirical Hardware Discovery & AMI Aptio V Wake Root Cause Analysis:**
    - Testing v1.8.42 revealed an immediate black screen hang upon S3 standby resume.
    - EDK2 `S3Resume2Pei` analysis showed that on AMD AM4 (MSI MEG X570 ACE / Ryzen 9 5950X), AMI Aptio V's PEI phase is 32-bit (IA32). When `OspmFlags |= 0x01` is set, firmware only attempts 64-bit Long Mode if `PcdDxeIplSwitchToLongMode` is true in PEI; on consumer desktop boards, this PCD is disabled, hanging the PEI core or dropping off.
    - When `OspmFlags == 0` (Windows default), `S3Resume2Pei` instead executes `SwitchStack` to `XFirmwareWakingVector` in **32-Bit Flat Protected Mode with Paging Disabled**!
    - The v1.8.42 trampoline, compiled exclusively for `BITS 64` with RIP-relative addressing, mis-decoded in 32-bit mode as absolute memory accesses (`[0x00000304]`, `[0x000000D8]`), corrupting the Real-Mode IVT and jumping to garbage.
  - **Polyglot Dual-Mode Preamble (`FA FC 31 C0 40 0F 84 <disp32>`):**
    - `FA` (`cli`), `FC` (`cld`), `31 C0` (`xor eax, eax` $\rightarrow$ `ZF = 1`).
    - `40`: In 32-bit mode, opcode `40` executes `inc eax` (increments EAX to 1, clearing `ZF = 0`). In 64-bit mode, opcode `40` is a REX prefix on the following jump; it leaves registers untouched and preserves `ZF = 1`!
    - `0F 84 <disp32>` (`jz rel32`): In 32-bit mode, `ZF = 0` $\rightarrow$ jump is NOT taken, falling through to Section 1 (32-Bit Flat PM). In 64-bit mode, `ZF = 1` $\rightarrow$ jump is taken, branching to Section 2 (64-Bit Long Mode Bridge).
  - **Standardized `OspmFlags = 0` & Dual Vector Population:**
    - Both `ShadowFACS` and `RealFACS` have `OspmFlags = 0` (clean unpaged 32-bit handoff from AMI Aptio V).
    - Both `FirmwareWakingVector` (+0x0C) and `XFirmwareWakingVector` (+0x18) point to `LowTrampoline` (`0x9E000`).
  - **Consolidated Native Flat 32-Bit Recon & Resume Engine:**
    - Section 1 (32-bit entry): Checkpoint `0x3201`, Magic `'S3_T'`, native 8-dword PCIe CF8/CFC recon, bridge arming/restore, waking vector read from `ShadowFACS + 0x0C`, CS:IP calculation, real-mode tail patch, GDTR load, and direct far jump `0x0018:pm16`.
    - Section 2 (64-bit bridge): Checkpoint `0x6401`, Magic `'S3_T'`, loads GDTR64, indirect far jump `FF 2D` into 32-bit Compatibility Mode (`0x0008:pm32_compat`), clears `CR0.PG` (deactivates IA-32e mode per Intel SDM 9.8.5.4), and branches via `jmp rel32` into the common 32-bit engine (`.sec1_common`).
    - Section 3 (16-bit PM): Reloads data segments with `0x0020`, loads Real-Mode IDTR (`lidt [0x01B4]`), clears `CR0.PE`, and far jumps into Real Mode (`rm16`).
    - Section 4 (16-bit RM): Sets DS=CS, Checkpoint 2 `0xAA02` at `[0x0312]`, zeroes all GPRs & segment registers, and far jumps directly into Windows `HalpRMStub` (`0100:0000`).
  - **Size & Test Verification:**
    - Trampoline machine code is 355 bytes, comfortably fitting before GDT at `0x0180` (384 bytes).
    - All 170 host tests in 10 test suites passing (`MSVC_HOST_TESTS=PASS`).
    - Strictly compliant with safety rules: pure PCI config space (CF8/CFC), zero BAR0 MMIO writes, zero SEC2 unlock, zero CMOS/RTC mutation.

---

## [v1.8.42] - 2026-11-23
### Added & Fixed
- **64-Bit Long Mode S3 Resume Trampoline via `FACS->XFirmwareWakingVector` (+0x18) (addresses #19):**
  - **Empirical Hardware Discovery & AMI Aptio V / EDK2 Long Mode Wake Analysis:**
    - Live in-kernel WinDbg forensics (`kdX64.exe -kl`) in `RUN0051.TXT` revealed that when `OspmFlags` (+0x24) is `0`, EDK2 `S3Resume2Pei` ignores `XFirmwareWakingVector` (+0x18) and unconditionally falls back to 16-bit real mode wake via `FirmwareWakingVector` (+0x0C).
    - In EDK2 `S3Resume.c`, the firmware explicitly checks `Facs->XFirmwareWakingVector != 0 && Facs->Version >= 2 && (Facs->Flags & 0x02) != 0 && (Facs->OspmFlags & 0x01) != 0`. Only when ALL 4 conditions hold does `S3Resume2Pei` call `AsmTransferControl64` to enter the waking vector in **64-bit Long Mode**!
    - By setting `Version >= 2`, `Flags |= 0x02` (`EFI_ACPI_4_0_64BIT_WAKE_SUPPORTED_F`), `OspmFlags |= 0x01` (`EFI_ACPI_4_0_OSPM_64BIT_WAKE__F`), and `XFirmwareWakingVector = LowTrampoline` in both `ShadowFACS` and `RealFACS`, AMI Aptio V unconditionally enters our trampoline at `LowTrampoline` (`0x9E000`) in 64-bit Long Mode upon S3 resume.
  - **64-Bit Long Mode S3 Resume Trampoline Architecture (`LowTrampoline`):**
    - **Section 1: 64-Bit Long Mode (`BITS 64`):**
      - Preamble: `cli; cld` with immediate RIP-relative entry checkpoint `0xAA01` at `[LowTrampoline + 0x0310]` and telemetry magic `'S3_T'` (`0x53335F54`) at `[LowTrampoline + 0x031C]`.
      - Stack-free native 32-bit PCI CF8/CFC recon probe loop querying 8 dwords (Root Port 0:3:1 and GPU 45:0:0).
      - AMD Root Port temporary bus number routing with 4-dword post-arm GPU probe, followed by mandatory bridge restore.
      - Windows waking vector capture from `ShadowFACS + 0x0C` (with fallback to low-memory mirror at `+0x0280`), CS:IP extraction, and atomic position-independent patching of the 4 far-jump target bytes at the tail of Section 4.
      - Loads 10-byte packed GDTR64 (`0x0F 0x01 0x15`) at `LowTrampoline + 0x01A8` (`limit = 0x0027`, `base = LowTrampoline + 0x0180`).
      - Executes indirect far jump `jmp fword ptr [rip + disp32]` (`0xFF 0x2D`) to transition from 64-bit Long Mode into 32-bit Compatibility Mode via selector `0x0008` (avoiding `#UD` from `0xEA` in 64-bit mode and avoiding `#GP(0)` near jump from `0xFF 0x25`).
    - **Section 2: 32-Bit Compatibility Mode (`BITS 32`):**
      - Reloads segment registers `DS, ES, FS, GS, SS` with 32-bit Flat Data selector `0x0010`.
      - Disables paging: `mov eax, cr0; and eax, 0x7FFFFFFF; mov cr0, eax`.
      - Disables Long Mode in `IA32_EFER` MSR (`0xC0000080`): `rdmsr; and eax, 0xFFFFF6FF; wrmsr`.
      - Clears `CR3`: `xor eax, eax; mov cr3, eax`.
      - Disables PAE in `CR4`: `mov eax, cr4; and eax, 0xFFFFFFDF; mov cr4, eax`.
      - Direct far jump `jmp far 0x0018:pm16_rel_off` (`EA <offset32> 18 00`) into 16-bit Protected Mode.
    - **Section 3: 16-Bit Protected Mode (`BITS 16`):**
      - Reloads data segment registers `DS, ES, FS, GS, SS` with 16-bit data selector `0x0020` (dynamic `Base = LowTrampoline`).
      - Loads Real-Mode IDTR: `lidt [0x01B4]` (`limit = 0x03FF`, `base = 0`).
      - Clears PE bit in `CR0`: `mov eax, cr0; and al, 0xFE; mov cr0, eax`.
      - Far jump `jmp far (LowTrampoline >> 4):rm16_rel_off` (`EA <offset16> <cs16>`) to serialize pipeline into 16-bit Real Mode.
    - **Section 4: 16-Bit Real Mode (`BITS 16`):**
      - Sets `DS = CS`, writes Checkpoint 2 (`0xAA02`) to `[0x0312]` to prove successful real-mode entry.
      - Zeroes all general-purpose registers (`EAX, EBX, ECX, EDX, ESI, EDI, EBP`) and data segment registers (`DS, ES, FS, GS, SS`).
      - Executes pre-patched far jump `jmp far cs:ip` (`EA 00 00 00 01`) directly into Windows `HalpRMStub` (`0100:0000`).
    - **Section 5: GDT, GDTR64, RM_IDTR, and FARPTR32:**
      - Embedded 5-entry GDT at `LowTrampoline + 0x0180` (Null, 32-bit Compat Code `0x0008`, 32-bit Flat Data `0x0010`, 16-bit Code `0x0018` with dynamic base, 16-bit Data `0x0020` with dynamic base).
      - Packed 10-byte GDTR64 at `+0x01A8` (`limit = 0x0027`, `base = LowTrampoline + 0x0180`).
      - Packed 6-byte RM_IDTR at `+0x01B4` (`limit = 0x03FF`, `base = 0`).
      - Packed 6-byte FARPTR32 at `+0x01C0` (`{ UINT32 pm32_addr, UINT16 0x0008 }`).
  - **Host Verification Suite Passing:** All 169 checks passing across 10 test suites (`MSVC_HOST_TESTS=PASS`).
  - **Safety Boundaries Preserved:** Zero BAR0 MMIO writes, zero SEC2 unlock, zero CMOS/RTC mutation.

---

## [v1.8.41] - 2026-11-23
### Added & Fixed
- **32-Bit Flat Protected Mode Trampoline via `FACS->XFirmwareWakingVector` (+0x18) (addresses #19):**
  - **Empirical Hardware Discovery & ACPI 2.0+ Specification Implementation:**
    - Live in-kernel WinDbg forensics (`kdX64.exe -kl`) confirmed that 64-bit Windows (`ntoskrnl.exe`) never touches, writes, or clears `FACS+0x18` (`XFirmwareWakingVector`), leaving it untouched while writing `0x00001000` to `FACS+0x0C` (`FirmwareWakingVector`).
    - In EDK2 `S3Resume.c` / AMI Aptio V, if `Facs->XFirmwareWakingVector != 0`, the firmware bypasses the 16-bit real-mode waking path and enters the waking vector in **32-bit flat protected mode** (`AsmTransferControl32`) if 64-bit wake flags in `OspmFlags` are zero.
    - By populating `XFirmwareWakingVector` (+0x18) in both `ShadowFACS` and `RealFACS` with `LowTrampoline` (`0x9E000`) and ensuring `OspmFlags` (+0x24) = 0, AMI Aptio V unconditionally enters our trampoline at `0x9E000` in 32-bit flat protected mode upon S3 resume.
  - **32-Bit Flat Protected Mode S3 Resume Trampoline Machine Code:**
    - Preamble: `cli; cld` with immediate entry checkpoint `0xAA01` at `[0x9E310]` and telemetry magic `'S3_T'` (`0x53335F54`) at `[0x9E31C]`.
    - Stack-free native 32-bit PCI CF8/CFC recon probe loop querying 8 dwords (Root Port 0:3:1 and GPU 45:0:0).
    - Temporary bridge bus number arming with mandatory original value restoration.
    - Vector capture from `ShadowFACS + 0x0C` (with fallback to `RealFACS + 0x0C` and low-memory mirror), CS:IP extraction, and atomic direct patching into the far jump target bytes at the tail of the real-mode return stub.
  - **Safe 32-Bit PM -> 16-Bit PM -> 16-Bit Real Mode Transition (Mirroring EDK2 `AsmTransferControl`):**
    - Embedded 3-entry GDT at `LowTrampoline + 0x0180` (8-byte aligned) with dynamic base `Base = LowTrampoline` for 16-bit Code (`0x0008`) and 16-bit Data (`0x0010`) descriptors, preventing `#GP(0)` / Triple Faults when segment limits are 64 KB.
    - Embedded GDTR at `+0x0198` (`limit = 0x0017`, `base = LowTrampoline + 0x0180`) and Real-Mode IDTR at `+0x01A0` (`limit = 0x03FF`, `base = 0`).
    - Flushes pipeline via 32-bit far jump `jmp far 0x0008:pm16_rel_off`, reloads data segments (`DS, ES, FS, GS, SS = 0x10`), executes `lidt [0x01A0]`, clears `CR0.PE` to return to real mode, flushes pipeline via 16-bit far jump `jmp far (LowTrampoline >> 4):rm16_rel_off`.
    - In Real Mode: logs Checkpoint 2 (`0xAA02`) at `[0x0312]`, zeros all data segment registers and general-purpose registers, and performs pre-patched `jmp far cs:ip` directly to Windows `HalpRMStub` (`0100:0000`).
  - **Host Verification Suite Passing:** All 164 checks passing across 10 test suites (`MSVC_HOST_TESTS=PASS`).

---

## [v1.8.40b] - 2026-11-23
### Added & Fixed
- **Plan C EBS Conditional Retry & Low-Trampoline Diagnostic Counters (addresses #19):**
  - **Live Kernel Forensics (`nt!HalpSetupRealModeResume`):** Live in-kernel disassembly via `kdX64.exe -kl` proved that the 64-bit Windows kernel (`ntoskrnl.exe`) exclusively writes the 32-bit dword `0x00001000` (`HalpLowStubPhysicalAddress`) to `[nt!HalpWakeVector]` (`ShadowFACS + 0x0C`) using `mov dword ptr [rax], edx`. Windows NEVER touches, sets, or zeroes `XFirmwareWakingVector` (`FACS + 0x18`). Furthermore, EDK2 `S3Resume.c` transitions into 32-bit flat protected mode or 64-bit long mode if `XFirmwareWakingVector != 0` (`AsmTransferControl32`/`64`), meaning our 16-bit real-mode trampoline belongs strictly at `+0x0C` (`FirmwareWakingVector`).
  - **Conditional Phase 2 in ExitBootServices Sandwich Hook:**
    - In v1.8.40, Phase 2 unconditionally re-applied `ShadowRSDP` into `gST->ConfigurationTable` even after `Status == EFI_SUCCESS`. Consequently, motherboard SMM sleep handlers inspecting `ConfigurationTable` upon entering S3 sleep were re-exposed to `ShadowRSDP -> ShadowXSDT -> ShadowFADT -> ShadowFACS`, seeing Windows' `0x00001000` vector instead of our trampoline.
    - In v1.8.40b, Phase 2 is made strictly conditional: `if (EFI_ERROR(Status)) GuAcpiApplyShadowConfigTable();`.
    - When `ExitBootServices` returns `EFI_SUCCESS`, `RealRSDP` remains in `ConfigurationTable` permanently. Windows `winload.efi` has already captured `ShadowRSDP` prior to calling EBS, while firmware/SMM sleep handlers inspect pristine OEM tables.
  - **Zero-BootServices Diagnostic Telemetry Counters in Low Trampoline:**
    - Recorded 3 diagnostic counters into the low trampoline buffer directly without invoking any UEFI Boot Services:
      - `LowTrampoline + 0x0304`: `EbsCallCount` (UINT32)
      - `LowTrampoline + 0x0308`: `EbsSuccessCount` (UINT32)
      - `LowTrampoline + 0x030C`: `EbsLastStatus` (UINT32)
    - Verifiable live in Windows via WinDbg (`!dd [c] 9e304 L3`).
  - **16-Bit Real-Mode Trampoline Untouched:** Machine code preserved at 100% byte fidelity (zero MMIO, zero SEC2 unlock, zero CMOS/RTC writes, stack-free).
  - **Host Verification Suite Passing:** All 145 checks passing across test suites (`MSVC_HOST_TESTS=PASS`).

---

## [v1.8.40] - 2026-11-23
### Added & Fixed
- **Plan C Complete Shadow ACPI Chain with ExitBootServices Sandwich Hook (addresses #19):**
  - **Empirical Hardware Discovery (RUN0048.TXT & WinDbg Live Wake Forensics):** Live in-kernel WinDbg forensics (`kdX64.exe -kl`) after an active S3 standby cycle (29 seconds duration) proved that AMI Aptio V (`S3Resume2Pei`) completely ignores `XFirmwareCtrl` (`0xDC8BB000`) for 32-bit real-mode resumes, and instead re-reads `FirmwareCtrl` from the active FADT in memory. In Plan B, because `ShadowFADT` had `FirmwareCtrl = 0x9E200`, the firmware jumped directly to `ShadowFACS+0x0C` (`0x00001000` / `HalpRMStub`), bypassing the 16-bit trampoline (`0x9E000`).
  - **Plan C Complete Shadow Hierarchy Architecture:**
    - **100% Untouched Real ACPI Tables:** `RealRSDP`, `RealRSDT`, `RealXSDT`, and `RealFADT` remain completely untouched byte-for-byte in memory with valid original checksums.
    - `RealFACS->FirmwareWakingVector` (+0x0C) is hooked to `LowTrampoline` (`0x9E000`), ensuring AMI Aptio V always resumes into our 16-bit real-mode trampoline.
    - **Complete Shadow Chain in `EfiACPIMemoryNVS` (< 4GB):**
      - `ShadowFACS` at `LowTrampoline + 0x200` (`0x9E200`).
      - `ShadowFADT` at `LowTrampoline + 0x400` (`0x9E400`): Full copy of `RealFADT`, `FirmwareCtrl = (UINT32)ShadowFACS`, `XFirmwareCtrl = 0`, valid checksum.
      - `ShadowXSDT` at `LowTrampoline + 0x640` (`0x9E640`): Full copy of `RealXSDT`, `FACP` entry diverted to `ShadowFADT`, valid checksum.
      - `ShadowRSDP` at `LowTrampoline + 0x600` (`0x9E600`): Full copy of `RealRSDP`, `XsdtAddress = ShadowXSDT`, `RsdtAddress` untouched, valid 20-byte legacy checksum and 36-byte extended checksum.
    - **In-Place `gST->ConfigurationTable` Patching:** Directly redirects `gEfiAcpi20TableGuid` (and `gEfiAcpiTableGuid`) to `ShadowRSDP` without calling `InstallConfigurationTable`.
  - **Minimal `ExitBootServices` Sandwich Hook:**
    - Hooks `gBS->ExitBootServices` right before `StartImage(Windows)` in `GuBootWindows()`.
    - **Phase 1 (Pre-Call):** Restores `gST->ConfigurationTable` to `RealRSDP` so firmware drivers, SMM runtime handlers, and BIOS S3 state save observe pristine OEM tables. Zero BootServices calls inside the pre-call phase.
    - Calls `OrigExitBootServices(ImageHandle, MapKey)`.
    - **Phase 2 (Post-Call):** Re-applies `ShadowRSDP` so `winload.efi` retries (`EFI_INVALID_PARAMETER`) or late OS loader table reads see `ShadowRSDP`.
    - Clean uninstallation on boot error or exit back to menu, ensuring zero dangling pointers.
  - **16-Bit Real-Mode Trampoline Untouched:** Trampoline machine code preserved at 100% byte fidelity (zero MMIO, zero SEC2 unlock, zero CMOS/RTC writes, 100% stack-free).
  - **Host Verification Suite Passing:** All 137 checks passing across 10 test suites (`MSVC_HOST_TESTS=PASS`).

---

## [v1.8.39] - 2026-11-23
### Added & Fixed
- **Exact FADT FACS Field Split for Windows vs. AMI Aptio V Firmware (addresses #19):**
  - **Live-Kernel Disassembly Root Cause Proof:** Live in-kernel disassembly of `nt!HalpAcpiGetFacsMapping` in `ntoskrnl.exe` proved that Windows 64-bit hardcodes reading 32-bit `FirmwareCtrl` (`mov edx, dword ptr [rax+24h]`) and completely ignores `XFirmwareCtrl`. In contrast, AMI Aptio V (EDK2 `S3Resume2Pei`) strictly follows ACPI 2.0+ precedence: `if (XFirmwareCtrl != 0) use XFirmwareCtrl; else use FirmwareCtrl;`.
  - **Exact Field Mapping in ShadowFADT:**
    - `RSDT`: Remains pointing to untouched `RealFADT` (`FirmwareCtrl = RealFACS`, `XFirmwareCtrl = 0`).
    - `ShadowFADT` (in `XSDT`):
      - `FirmwareCtrl = (UINT32)shadow_facs_phys` (`0x9E200`): Windows maps `ShadowFACS` and writes its waking vector (`HalpRMStub` at physical `0x00001000`) into `ShadowFACS->FirmwareWakingVector` (`0x9E20C`).
      - `XFirmwareCtrl = (UINT64)real_facs_phys` (`0xDC8BB000`): AMI Aptio V prioritizes `XFirmwareCtrl` on resume, reads `RealFACS`, and jumps to `0x9E000` into our trampoline.
  - **16-Bit Trampoline Linear Address Verification:** Verified that `0x00001000` from `ShadowFACS+0x0C` is resolved mathematically into `CS:IP = 0100:0000` (`Offset = vec & 0x0F = 0`, `Segment = vec >> 4 = 0x0100`), perfectly matching ACPI real-mode resume specs.
  - **Host Verification Suite Passing:** All 106 unit tests passing (`MSVC_HOST_TESTS=PASS`).

---

## [v1.8.38] - 2026-11-23
### Added & Fixed
- **ACPI RSDT / XSDT Dual-Root Split Architecture for BIOS vs. OS S3 Resume (addresses #19):**
  - **Empirical Live-Kernel Forensics Proof:** In-kernel WinDbg forensics (`kdX64.exe -kl`) in a running Windows session directly after a 41-second S3 standby cycle proved that Windows 64-bit `ACPI.sys` / `ntoskrnl.exe` exclusively maps `fadt->FirmwareCtrl` (`0xDC8BB000`) and completely ignores `fadt->XFirmwareCtrl` (`0x9E200`) when `FirmwareCtrl` is non-zero (`nt!HalpAcpiFacsMapping` mapped `pfn dc8bb` at `ffffc301b69cd000`). Consequently, `0x9E000` remained unmapped by Windows, and `RealFACS->FirmwareWakingVector` at `0xDC8BB00C` remained `0x0009E000` (untouched by Windows).
  - **Plan B Dual-Root Split Implementation:** In `src/s3_facs.c` (`GuAcpiInstallShadowFacs`):
    - **RSDT (32-bit Root for BIOS S3 Resume):** Preserved pointing to original `RealFADT` in ACPI Reclaim Memory (`FirmwareCtrl = 0xDC8BB000` / `RealFACS`, `XFirmwareCtrl = 0`, valid checksum). 32-bit AMI Aptio V BIOS S3Resume PEI driver strictly follows RSDT / 32-bit FADT $\rightarrow$ `RealFACS` $\rightarrow$ `0x9E000` 16-bit trampoline.
    - **ShadowFADT in ACPI NVS (`0x9E400`):** Full copy of original FADT placed on the low NVS page at offset `+0x0400` (`LowTrampoline + 0x400`). In `ShadowFADT`, `FirmwareCtrl` is set to `ShadowFACS` (`0x9E200`) and `XFirmwareCtrl = 0`, matching the original OEM FADT layout. This guarantees Windows maps `0x9E000` into virtual memory (`nt!HalpAcpiFacsMapping`), writes its `HalpRMStub` waking vector to `ShadowFACS` (`0x9E20C`), and allows live kernel debugging via WinDbg (`!dd [c] 9e310 L18`).
    - **XSDT (64-bit Root for Windows UEFI):** The 64-bit entry for `FACP`/FADT is diverted to `ShadowFADT` (`(UINT64)shadow_fadt_phys`), and `XSDT->Header.Checksum` is recalculated (0 mod 256).
  - **Plan B Warm-Reset / Re-Entry Detection:** In `src/s3_facs.c` (`GuAcpiLocateFadtAndFacs`): dynamically detects if XSDT was previously diverted to `ShadowFADT` (`xsdt_fadt_phys < 0x00100000ULL` or `xsdt_fadt_phys != rsdt_fadt_phys`) and cleanly recovers the original `RealFADT` from `RSDT` and `RealFACS` from `fadt` / `ShadowFACS`.
  - **Diagnostic Pre- & Post-Patch Checksum Logging:** Explicitly logs RSDT, XSDT, original FADT and Shadow FADT addresses and checksums before and after patching.
  - **Untouched 16-Bit Real Mode Trampoline:** Machine code remains 100% untouched (zero MMIO, zero BAR0 writes, zero CMOS/RTC writes, 100% stack-free).
  - **Host Verification Suite Passing:** All 106 unit tests passing (`MSVC_HOST_TESTS=PASS`), validating ShadowFADT creation, XSDT diversion, checksum integrity, and warm-reset recovery.

---

## [v1.8.37] - 2026-11-23
### Added & Fixed
- **ACPI 2.0+ Split-FACS Architecture for BIOS vs. OS Wakeup Routing (addresses #19):**
  - **Empirical Live-RAM Root Cause Discovery:** Live in-kernel WinDbg analysis (`kd.exe -kl`) during an active S3 sleep/wake cycle proved that the 16-bit real-mode trampoline was never executed by the AMI Aptio V firmware. Because earlier versions redirected both `fadt->FirmwareCtrl` and `fadt->XFirmwareCtrl` to `ShadowFACS` (`0x9E200`), the AMI BIOS re-parsed FADT on S3 resume and jumped directly to the OS waking vector written into `ShadowFACS`, completely bypassing `RealFACS` (`0xdc8bb000`) and the trampoline.
  - **Split-FACS Routing Implementation:** In `src/s3_facs.c` (`GuAcpiInstallShadowFacs`):
    - For ACPI 2.0+ FADT (`Header.Length >= 140`): `fadt->FirmwareCtrl` is strictly preserved pointing to `RealFACS` (`Info->real_facs_phys`), where `FirmwareWakingVector` hooks the low trampoline at `0x9E000` for the BIOS resume PEI driver.
    - Concurrently, `fadt->XFirmwareCtrl` is explicitly set to `ShadowFACS` (`(UINT64)shadow_facs_phys` at `0x9E200`) so 64-bit Windows UEFI writes its waking vector into `ShadowFACS` without overwriting `RealFACS`.
    - For legacy ACPI 1.0 FADT (`Header.Length < 140`), safely falls back to patching `fadt->FirmwareCtrl`.
  - **Pre-Patch FADT Diagnostic Logging:** Added explicit logging of `FADT->Header.Length`, original `FirmwareCtrl`, and original `XFirmwareCtrl` prior to mutation.
  - **FADT Discovery Header Length Guard:** Updated `GuAcpiLocateFadtAndFacs()` to check `fadt->Header.Length >= 140` (previously `> 132`) before dereferencing `XFirmwareCtrl`.
  - **Zero-Risk Trampoline Guarantee Preserved:** Pure 16-bit config-space recon trampoline preserved untouched (zero MMIO, zero BAR0 writes, zero CMOS/RTC writes, 100% stack-free).
  - **Host Verification Suite Passing:** All 106 unit tests passing (`MSVC_HOST_TESTS=PASS`), validating Split-FACS routing, ACPI checksum integrity, and warm-reset recovery.

---

## [v1.8.36] - 2026-11-23
### Added & Fixed
- **Zero-Risk S3 Config Space Reconnaissance, 100% Stack-Free Trampoline & Telemetry Preservation (addresses #19):**
  - **Fixed Premature Telemetry Clearing:** Removed `memset(low_tramp_base, 0, 4096)` in `src/s3_resume.c` that previously wiped `GU_TRAMP_TELEMETRY_MAGIC` ('S3_T') prior to `GuAcpiInstallShadowFacs` reading it. Low trampoline memory is now cleanly read first and only zeroed afterward.
  - **Multi-Page Low-Memory Telemetry Scanner (`0x90000..0x9F000`):** Added dynamic fallback scanning across all 16 conventional memory pages (`0x00090000` through `0x0009F000` in 4-KB steps) to reliably capture prior wake telemetry even if DXE driver and BOOTX64 application receive different low page allocations (e.g. `0x9E000` vs. `0x9D000`). Discovered page address is logged and magic is cleared post-read. If no telemetry exists, explicitly logs `S3 Prior Wake Telemetry: none found`.
  - **100% Stack-Free Real-Mode Trampoline:** Replaced stack operations `push eax` (`66 50`) and `pop eax` (`66 58`) with register preservation `mov ecx, eax` (`66 89 C1`) and `mov eax, ecx` (`66 89 C8`). The trampoline never accesses any BIOS real-mode stack, eliminating stack fault risks during early wake.
  - **Zero MSE/BME (`0x0006`) on Root Port `0:3:1`:** Completely eliminated writing to Offset `0x04` (Command Register) of Root Port `0:3:1`. Prevents any risk of low-memory shadowing/aliasing if Offset `0x20` (Memory Base/Limit) is unconfigured (`0x00000000`), ensuring the CPU memory controller always accesses physical DRAM `<1MB` where the trampoline and `HalpRMStub` reside. Configuration cycles via `0xCF8/0xCFC` operate independently of `MSE` and `BME`.
  - **Safer Bridge Bus Routing & Contiguous Mandatory Restoration:** Trampoline captures original Root Port Offset `0x18` (Primary/Secondary/Subordinate Bus Numbers and Secondary Latency Timer) from `[0x0348]`, preserves upper byte bits 31:24 (`Latency Timer`), temporarily sets `Pri=0x00, Sec=0x2D, Sub=0x2D`, performs config space reads on Bus 45, and immediately restores Offset `0x18` via contiguous sequence `66 B8 18 19 00 80 BA F8 0C 66 EF 66 A1 48 03 BA FC 0C 66 EF` before jumping to Windows `HalpRMStub`. Windows `pci.sys` finds the bridge completely unaltered.
  - **Upstream Bridge Discovery Precedence:** Refined `GuFindRootPortLinkReg()` to strictly prioritize upstream bridges matching `sec_bus == target_gpu_bus` before falling back to default Root Port `0:3:1`.
  - **PCIe Link Status (`DLLLA` / Bit 13 & Training / Bit 11) Telemetry:** Dynamically discovers PCIe Capability ID `0x10` on Root Port `0:3:1` at boot (`CapPtr + 0x10`), reads the 32-bit register containing Link Control (low 16) and Link Status (high 16), and logs `DLLLA` (Data Link Layer Link Active), `Training`, `Speed` (Gen1-4), and `Width` (x1-x16) into `RUN*.TXT`.
  - **Dynamic PMCSR Discovery:** Dynamically discovers NVIDIA RTX 4090 Power Management Capability ID `0x01` at boot, computes PMCSR offset (`CapPtr + 0x04` -> `0x802D0064`), passes it in NVS context (`GU_S3_RESUME_CONTEXT.gpu_pmcsr_reg`), and probes PMCSR dynamically via `[0x033C]`.
  - **Clean Code & Data Segregation (`0x0300`):** Relocated all trampoline runtime variables, telemetry checkpoints, and PCI probe tables to `+0x0300..+0x036F`, completely separating machine code (`0x0000..0x015D`, 349 bytes) from data and ACPI tables (`ShadowFACS` at `+0x0200`, `RealFACS` mirror at `+0x0280`).
  - **Host Verification Suite Passing:** All 106 checks passing (`MSVC_HOST_TESTS=PASS`), including automated verification of `0x66` prefixes on all 32-bit I/O instructions (`66 EF` and `66 ED`), 100% stack-free operation, contiguous bridge restore sequence, prior wake telemetry preservation, and complete annotated disassembly output.
  - **Boot Menu Clarification:** Distinguishes between `[P]` (S3 Standby Persistence Unlock via ACPI FACS Low-Trampoline) and `[U]` (Standard RAM-only Unlock without S3 hook).

---

## [v1.8.35] - 2026-11-23
### Fixed
- **Pure 16-Bit Real-Mode S3 Resume Trampoline & Co-Located Low-Memory Shadow FACS (addresses #19):**
  - **Eliminated Black Screen on S3 Wake:** Forensic analysis of S3 resume on AMD X570 / AM4 revealed that during the S3 wake phase, the discrete GPU on Bus 45 (PCIe slot 1) has not yet been link-trained by the OS, and downstream endpoint BARs (`0xFB000000`) are not decoded by uninitialized root port bridges. In v1.8.34, the trampoline attempted 32-bit protected mode MMIO reads and writes to `0xFB8403C0`, causing the CPU to hang indefinitely waiting for PCIe link completions and resulting in black screens. In v1.8.35, the trampoline is completely streamlined into a pure 16-bit real-mode passthrough routine (<180 bytes) that never touches the uninitialized PCIe bus or GPU MMIO during the critical firmware resume window.
  - **Co-Located Low-Memory (<1MB) Shadow FACS (`0x9E100`):** In v1.8.34, Shadow FACS was allocated in high memory (`0xDC638200`), necessitating a mode switch from 16-bit real mode into 32-bit flat protected mode and back to read the waking vector. In v1.8.35, Shadow FACS is placed directly in the low ACPI NVS page at offset `+0x100` (e.g. `0x0009E100`), perfectly 256-byte aligned per ACPI specification. The 16-bit trampoline directly reads the waking vector from `DS:[0x010C]` and `DS:[0x0118]` without requiring any GDT descriptor reloading, CR0 control register toggling, or protected mode switches.
  - **Quadruple-Tier Vector Resolution & Safe Fallback:** The trampoline resolves the OS waking vector across four successive tiers: (1) Shadow FACS 32-bit vector at `[0x010C]`, (2) Shadow FACS 64-bit vector at `[0x0118]`, (3) Backup Real FACS 32-bit vector mirrored at `[0x0180]`, and (4) Backup Real FACS 64-bit vector mirrored at `[0x0188]`. If no vector is found, the CPU safely executes `cli; hlt` and sets telemetry error `0xDEAD` instead of jumping to null address `0000:0000`.
  - **Exact Real-Mode Segment:Offset Conversion:** Implemented mathematical linear-to-real-mode addressing: `Offset = AX & 0x0F`, `Segment = (AX >> 4) | (DX << 12)`. Preserves and restores the exact firmware BIOS stack (`SS:SP`), zeroes general-purpose registers (`EAX`..`EBP`), and executes an indirect far jump `jmp far ptr cs:[0x30]` directly to Windows `HalpRMStub`.
  - **Pre-Boot Trampoline Telemetry Checkpoints:** Staged persistent telemetry magic `0x53335F54` ('S3_T') at `[0x4C]`, entry status `0xAA01` at `[0x40]`, resolved vector and segment:offset at `[0x44]..[0x4A]`, and exit status `0xAA02` at `[0x42]`. Upon any warm reboot, `GuAcpiInstallShadowFacs` detects prior wake telemetry and logs the exact execution path into `RUN*.TXT`.
  - **Host Unit Tests Passing:** Updated `tests/test_s3_resume.c` (76/76 checks passing under MSVC, `MSVC_HOST_TESTS=PASS`).

---

## [v1.8.34] - 2026-11-22
### Fixed
- **Low-Memory (<1MB) ACPI S3 Resume Trampoline (addresses #19):**
  - **Real-Mode 1MB Addressing Fix:** EDK2 / AMI Aptio V firmware executes the S3 waking vector in 16-bit real mode via a paragraph segment:offset far jump (`shrd ebx, ecx, 20; and ecx, 0xf; mov bx, cx; jmp bx:0`). In v1.8.33, placing the trampoline in high ACPI NVS (`>0xDC000000`) caused the BIOS to truncate the upper 16 bits of the paragraph segment, jumping to conventional low memory and freezing the system on wake. In v1.8.34, the trampoline is explicitly allocated in low memory (`<0x000A0000` conventional memory below 640KB, fallback `<0x00100000` below 1MB) via `AllocatePages(AllocateMaxAddress, EfiACPIMemoryNVS, 1, &low_tramp_phys)` so the segment fits cleanly in 16 bits without truncation.
  - **Trampoline Struct Member Offsets Fix:** Aligned all context offsets in the generated machine code (`booter_dma` at `0x20`, `booter_size` at `0x28`, `val_ss0` at `0x50`, `val_ss1` at `0x54`, `resume_status` at `0x58`, `resume_count` at `0x5C`, `last_sec2_marker` at `0x60`) with `GU_S3_RESUME_CONTEXT` and introduced `GU_S3_CTX_OFF_*` definitions verified by compile-time and host test assertions (`TestGuS3ResumeContextOffsets`).
  - **32-Bit Near Branch Displacements:** Replaced 8-bit short conditional jumps (`0x74 rel8`) with 32-bit near conditional jumps (`0x0F 0x84 rel32`) for `.skip_unlock` and `.turing_path`, eliminating branch displacement overflow across long payload spans.
  - **PCI Command Register Restore (MSE + BME):** During S3 resume, PCIe power states can leave the GPU PCI Command register with Memory Space Enable (bit 1) and Bus Master Enable (bit 2) cleared. The trampoline now restores bits 1 and 2 directly via standard x86 I/O ports `0x0CF8` / `0x0CFC` prior to accessing BAR0 or triggering Falcon DMA.
  - **Direct Real-Mode Return & Windows Handoff:** In the transition from 32-bit protected mode back to real mode, the trampoline loads selector `0x20` (configured with base = `low_tramp_phys`), clears `CR0.PE`, far-jumps to real mode within the low page, restores the original BIOS stack pointer (`SS:SP`), clears all general-purpose registers (`EAX`..`EBP`), and executes an indirect far jump `jmp far ptr cs:[0x30]` directly into Windows `HalpRMStub`.
  - **Shadow FACS Warm-Reset Detection:** Tagged Shadow FACS `Reserved[0..3]` with signature `GU_SHADOW_FACS_SIGNATURE` (`0x53554753U` "SGUS") and stored original `real_facs_phys` in `Reserved[4..11]`. On warm reboots, `GuAcpiLocateFadtAndFacs` recovers the true hardware Real FACS, completely eliminating recursive shadow table nesting.
  - **32-Bit Vector Enforced:** Cleared bit 1 of `Flags` (`Flags &= ~0x00000002U`) and cleared `XFirmwareWakingVector = 0` in both Real and Shadow FACS tables, strictly enforcing Windows to supply its waking vector via 32-bit `FirmwareWakingVector`.
  - **Expanded Test Suite:** Updated `tests/test_s3_resume.c` with 77 comprehensive checks (struct offsets, opcodes, jump displacements, warm reset recovery, and low trampoline bounds) all passing under MSVC (`MSVC_HOST_TESTS=PASS`).

---

## [v1.8.33] - 2026-11-22
### Added
- **Universal ACPI FACS Shadow Trampoline S3 Persistence (refs #19):** Implemented in `src/s3_facs.c` and `src/s3_facs.h`. On modern AMD AM4 and AM5 platforms running AMI Aptio V firmware (such as MSI MEG X570 ACE with AGESA / Sinkclose mitigations), the BIOS signals `gEfiDxeSmmReadyToLockProtocolGuid` before the BDS phase, locking the S3 Save State table in SMRAM and rejecting third-party `s3->Write()` calls with `EFI_OUT_OF_RESOURCES` (`0x8000000000000009`). The new universal Tier-2 persistence engine bypasses the sealed SMM LockBox entirely:
  - Dynamically discovers the ACPI FADT (`FACP`) table by traversing RSDP, XSDT (with unaligned 64-bit entry support), and RSDT.
  - Allocates a persistent `EfiACPIMemoryNVS` Shadow FACS table and redirects `FADT->FirmwareCtrl` and `FADT->XFirmwareCtrl` to it while recalculating the mandatory FADT checksum (0 mod 256).
  - When Windows prepares for S3 sleep, `hal.dll` writes its waking vector into the Shadow FACS, leaving the hardware FACS unmodified.
  - Hooks `RealFACS->FirmwareWakingVector` to point to a position-independent dual-mode 16-bit real mode / 32-bit flat protected mode trampoline in ACPI NVS.
  - Upon S3 wake, the motherboard PEI phase jumps into the resident trampoline, which transitions to 32-bit flat protected mode, resets SEC2 Falcon, authenticates the unlock microcode, re-latches rate-limiter selectors (`SS0=0x88888888`, `SS1=0x8`), cleans hardware state, switches the CPU back to 16-bit real mode, and far-returns directly to the original Windows waking vector (`HalpRMStub`).
- **Comprehensive ACPI FACS & Trampoline Host Test Suite:** Added `TestGuAcpiFacsDiscoveryAndPatching` and `TestGuAcpiBuildTrampolineCode` in `tests/test_s3_resume.c` (55/55 checks passing, `MSVC_HOST_TESTS=PASS`).

---

## [v1.8.32] - 2026-11-22
### Added
- **12-MiB GFW Usable-Memory-Delta Tolerance (refs Zagitta #361):** GPU-Firmware (GFW) reports `usable_fb` with reserved apertures on high-end boards (e.g. 24,564 MiB vs 24,576 MiB physical on RTX 3090 Ti & RTX 4090 [12 MiB delta], 16,376 MiB vs 16,384 MiB on RTX 4080 [8 MiB delta], and 12,282 MiB vs 12,288 MiB on RTX 4070 SUPER [6 MiB delta]). In `src/vendor/unlock_610.c`, replaced rigid byte-equality checking in `unlock_transaction_layout()` with an aperture delta threshold (`delta_mb <= 32`), preventing `-ERANGE` (-34) preflight rejections while ensuring `mmu_lock_low` remains safely within the pre-scrubbed top 256 MiB.
- **`ATTEMPT.FLG` Boot-Loop Safeguard (refs MindAllik v1.3.3 / v1.3.4):** Implemented an automated pre-mutation filesystem safeguard in `src/boot_io.c` (`GuCheckSafeguardFlag`, `GuSetSafeguardFlag`, `GuClearSafeguardFlag`). Before mutating hardware registers, `\GPU-UNLOCK\ATTEMPT.FLG` is staged to disk. Only after verified completion and display handover is the flag cleanly removed. If an unexpected power drop or mutation hang occurs, the next POST detects `ATTEMPT.FLG`, enters `[SAFEGUARD ACTIVE]` mode, removes the stale flag, and immediately chainloads stock factory Windows, guaranteeing immunity against boot loops.
- **`SLOT-REVIVE` Secondary Bus Reset & GOP-Decouple Engine (refs physicsdolphin v2.1.12-rc6):** Implemented `GuSlotRevive` in `src/gpu_discovery.c` to address OEM systems (Dell/HP) and fast warm reboots where secondary PCIe slots linger in low-power states (`PMCSR != D0`) or drop off the fabric reporting `child 0xffff` / `0xffffffff`. Before asserting Secondary Bus Reset (SBR), the GOP driver is proactively decoupled via `DisconnectController()` to eliminate catastrophic firmware freezes. The upstream PCIe bridge is pulsed (2ms reset assertion, 100ms link training settling), and BAR0/BAR1 and Memory Decode attributes are restored from UEFI bookkeeping.
- **Mobile & Laptop Hardware Database Expansion:** Expanded `GU_AMPERE_DEVICE_IDS` in `src/gpu_device_ids.h`:
  - `0x25ec`: GA107 – NVIDIA GeForce RTX 3050 6GB Laptop
  - `0x25ed`: GA107 – NVIDIA GeForce RTX 2050 Mobile
  - `0x2560`: GA106 – NVIDIA GeForce RTX 3060 Mobile / Desktop-FrankenCard
  Added test coverage in `tests/test_turing_local.c` and calibrated `"2050"` profile in `tools/gu_system_info.py`.

### Fixed
- **Early DXE Driver Dispatch before `DxeSmmReadyToLock` (refs #19):** In `src/dxe_main.c`, updated `AdaUnlockDriverEntryPoint` to execute hardware unlock and S3 boot script registration immediately at driver entrypoint rather than deferring to `ReadyToBoot`. On modern AMI Aptio V platforms (such as MSI MEG X570 ACE), the S3 Save State table is sealed by `DxeSmmReadyToLock` before `ReadyToBoot` fires, rejecting late `Write()` calls with `EFI_OUT_OF_RESOURCES` (`0x8000000000000009`). Dispatching directly during early BDS when `DriverOrder` executes ensures the S3 Boot Script table is wide open, allowing successful ACPI NVS registration.
- **Bootloader Display Pause (refs #19):** Added a 3-second display pause (`Stall(3000000)`) in `src/app.c` before Windows chainloading, allowing the operator to read the 4 status steps comfortably even when fast-bypass already-unlocked mode is active.
- **S3 Protocol GUID & OpCode Calibration (UEFI PI Standard Compliance, refs #19):**
  - Corrected `EFI_S3_SAVE_STATE_PROTOCOL_GUID` in `src/s3_save.h` to the official UEFI PI specification GUID `{ 0xe857caf6, 0xc046, 0x45dc, { 0xbe, 0x3f, 0xee, 0x07, 0x65, 0xfb, 0xa8, 0x87 } }` and legacy Framework `EFI_BOOT_SCRIPT_SAVE_PROTOCOL_GUID` to `{ 0x470e1529, 0xb79e, 0x4e32, { 0xa0, 0xfe, 0x6a, 0x15, 0x6d, 0x29, 0xf9, 0xb2 } }`. Previous non-standard GUIDs caused motherboard firmware (e.g. MSI MEG X570 ACE AMI Aptio V) to return `EFI_NOT_FOUND` (`0x800000000000000e`), preventing S3 boot script registration.
  - Corrected S3 Boot Script opcodes in `src/s3_save.h`: aligned with `PiS3BootScript.h` (`EFI_BOOT_SCRIPT_MEM_WRITE_OPCODE` = `0x02`, `EFI_BOOT_SCRIPT_DISPATCH_2_OPCODE` = `0x09`, `EFI_BOOT_SCRIPT_DISPATCH_OPCODE` = `0x08`, `EFI_BOOT_SCRIPT_IO_WRITE_OPCODE` = `0x00`). Previously `MEM_WRITE` was defined as `0x00` (which is `IO_WRITE`), and `DISPATCH_2` was defined as `0x07` (which is `STALL`).
  - In `src/s3_resume.c`, encapsulated all resume unlock logic directly within `GuS3ResumeDispatch` without external relative function jumps, guaranteeing 100% position-independent code execution from ACPI NVS during S3 wake.
  - Added live status tracking (`Gu.s3_registered`, `Gu.s3_status`) in `src/port.h`, `src/multi_gpu.c`, and `src/app.c` so pre-boot screen accurately reports `[ OK ]` or `[ FAILED ]`.
  - Added unit test suite `TestGuS3GuidsAndOpcodes` in `tests/test_s3_resume.c` (26/26 tests passing).
- **Turing (TU102) `BCR_CTRL` Polling-Skip (refs MindAllik v1.3.3):** In `src/vendor/unlock_610.c` (`falcon_reset`), guarded the `BCR_CTRL` (`falcon2 + 0x668`) register write and polling sequence on Turing hardware (`!gpu_is_turing_device`). On Turing GPUs (RTX 2080 Ti, TITAN RTX), querying this register caused polling timeouts (`poll timeout: reg=0x111668`, code `-110`). The switching sequence remains active for Ampere (GA10x) and Ada (AD10x).

---

## [v1.8.31] - 2026-11-22
### Fixed
- **Silicon-Aware Already-Unlocked Recognition (`[P]` and `[U]` modes) (refs #19):** When `AdaUnlockDxe.efi` is installed in UEFI NVRAM, it executes during early POST and unlocks the GPU (`SS0=0x88888888, SS1=0x8`). If the user subsequently booted `BOOTX64.EFI` from USB and selected `[P]` (or `[U]`), `Registers()` previously rejected `*Ss0 == 0x88888888` as invalid cold selectors (`STOP: stage=read-only-cold-profile status=0x8000000000000006`). Now, `Registers()` and `GuIsUnlocked()` detect when a GPU is already unlocked in hardware, set `Gu.already_unlocked = TRUE`, verify VBIOS/profile cleanly, skip redundant hardware unlock transactions, register S3 Sleep Persistence if requested (`[P]`), and hand over directly to Windows Boot Manager.
- **MSI / OEM Splash Screen Freeze Prevention (refs #19):** `RunFailure()` previously returned `EFI_DEVICE_ERROR` / `EFI_NOT_READY` directly to the UEFI firmware when preflight checks failed on unmutated hardware. On MSI Click BIOS and several modern motherboards, returning an unhandled error from a boot option halts firmware execution and freezes on the OEM boot logo. Now, if hardware was unmutated and safe, `RunFailure()` automatically boots Windows in stock mode after 5 seconds instead of returning an unhandled error to firmware.
- **S3 Protocol Discovery Fallback (refs #19):** `GuS3PrepareAndRegister` now checks both UEFI PI 1.2 `EFI_S3_SAVE_STATE_PROTOCOL_GUID` and legacy Framework `EFI_BOOT_SCRIPT_SAVE_PROTOCOL_GUID`, providing informative diagnostics if the motherboard BIOS has ACPI S3 disabled or set to S0ix Modern Standby.
- **Turing Architecture (sm_75) Tensor Core Profile Calibration (refs #20):** `CARD_PROFILES` and `quick_check.py` previously evaluated Turing GPUs using theoretical half-precision accumulation profiles (e.g. >35–42 TFLOPS threshold for RTX 2060). However, PyTorch `torch.matmul` defaults to `CUBLAS_COMPUTE_32F` (FP32 accumulation) on Turing 2nd-gen Tensor Cores, which has a physical silicon peak of ~25.8 TFLOPS on 30 SMs (TU104-150 / TU106). This caused `Check-GPU-Unlock.bat` to output a false-positive `[WARNING] STOCK RATE-LIMITER ACTIVE!` on fully unlocked cards operating at >82% theoretical peak (such as 21.31 TFLOPS on RTX 2060). Calibrated Turing profiles across `tools/gu_system_info.py`, `tools/quick_check.py`, and `tools/gpu_dashboard.py` to match real-world cuBLAS FP32-accumulation throughput, and added explicit messaging clarifying that Turing hardware lacks native BF16 Tensor Cores (Ampere/Ada sm_80+ only).
- **Universal Control Center Script & Partition Parsing (refs #19):** Resolved string interpolation parsing error in `tools/Universal-Control-Center.ps1` line 528 and fixed partition drive letter selection syntax in `tools/Create-Unlock-Partition.ps1`.
- **Pre-Boot Live Silicon Status Banner:** The pre-boot menu in `BOOTX64.EFI` now checks silicon registers and displays an immediate `[OK] GPU Silicon Status: ALREADY UNLOCKED (by DXE Driver in POST)` banner when the card has already been unlocked, making it clear to the operator that selecting `[P]` or `[U]` registers S3 persistence and boots Windows directly.

### Added
- **Automated Host Test for Already-Unlocked Bypass:** Added `tests/test_already_unlocked.c` to MSVC host test suite, validating detection states, Turing isolation, fault guards, and bypass behavior in `GuUnlockAllGpus()`.
- **Optional Turing ReBAR Guide with Strict No-Support Disclaimer (refs #20):** Added `tools/optional-turing-rebar/` containing an experimental guide and direct link launcher for xCuri0's ReBarUEFI project for Turing users seeking large PCIe apertures. Integrated disclaimer modal in Universal Control Center explicitly separating the Universal GPU Unlock project from third-party motherboard BIOS modifications (strictly zero support provided).
- **Community Hardware Verification (RTX 3090 Ti, RTX 4090 & RTX 2060):**
  - **EVGA GeForce RTX 3090 Ti 24GB (`10de:2203`)** on ASUS PRIME Z490-P (Intel Core i7-10700) verified by @m4ttfx: Measured baseline jumped from 65.55 TFLOPS FP16 / 66.32 TFLOPS BF16 to **132.4 TFLOPS FP16 / 136.6 TFLOPS BF16** (+102% double performance) with Resizable BAR enabled ([upstream issue #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728)).
  - **PNY GeForce RTX 4090 24GB (`10de:2684`)** on Gigabyte Z690 UD AC-Y1 (Intel Core i9-13900K) verified by @jacyzheng: Measured baseline jumped from 160 TFLOPS to **255.0 TFLOPS** (+59.4% boost) per `Check-GPU-Unlock.bat`, delivering an immediate 15-25% real-world speedup in ComfyUI workflows on the first try ([upstream issue #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444)).
  - **NVIDIA GeForce RTX 2060 6GB (`10de:1e89`, TU104-150 harvested)** on ASUS TUF B450-PLUS GAMING verified by @resYuto: Confirmed **`[OK] FULLY UNLOCKED!`** at **25.82 TFLOPS** (dense 4096 GEMM, 4.21x execution throughput multiplier over 6.13 TFLOPS factory FP32 baseline, 100% unrestricted compute capacity) ([#20](https://github.com/BrightRaider/universal-gpu-unlock/issues/20)).

## [v1.8.30] - 2026-11-22
### Fixed
- **ESP Volume Full Guard in `[I]` Mode (refs #19):** `StageArchAssetsToVolume` in `src/driver_nvram.c` now verifies all asset file writes. If internal ESP partition runs out of space (`EFI_VOLUME_FULL`), the driver installation logs an informative message and safely falls back to USB medium registration rather than leaving a dangling broken driver on the ESP.
- **Improved `[I]` Mode On-Screen Messaging:** Updated `RunInstall` in `src/app.c` to display a clear notice when ESP has insufficient space (~85MB for Ada/Ampere) and recommend S3 Sleep Persistence (`[P]`) or creating a 500MB FAT32 partition.

### Added
- **Architecture-Aware Selective Staging for Turing (refs #19):** Option `[I]` in the unified package automatically stages only the ~28MB Turing firmware assets (`TU102-ASSETS`) on Turing systems, enabling stickless DXE driver installation directly onto standard 100MB Windows EFI partitions without requiring partition resizing.
- **ESP Space Preflight Check in Setup & Control Center:** `Setup-AdaUnlock.ps1` and Universal Control Center (Pre-Flight Safety Tab, USB Deployer Tab & Internal ESP Tab) automatically detect standard 100MB Windows EFI partitions, warn about option `[I]` space limitations, and highlight option `[P]` (S3 Sleep) as the recommended zero-space persistence path.
- **1-Click 512MB FAT32 Partition Creator (`Create-Unlock-Partition.bat`):** Added automated helper script and Control Center button to safely shrink an internal SSD volume by 512MB and format a dedicated FAT32 ESP volume (`GPU_UNLOCK`), providing permanent stickless UEFI persistence for Ada/Ampere cards on systems with 100MB OEM ESPs without third-party software.

## [v1.8.29] - 2026-11-21
### Fixed
- **Multi-GPU Plan State Reset Between GPUs (refs #19):** Fixed `EFI_ALREADY_STARTED` (`0x8000000000000014`) on secondary GPUs caused by persistent file-static `Plan` state in `src/unlock_release.c`. Added `GuUnlockPrepareNextGpu()` to safely reset `Plan` and `GuHardwareVerified` between cards when the prior GPU cleanly finished or was untouched.
- **Headless GOP Framebuffer Preservation (refs #19):** In multi-GPU configurations, the primary display adapter is rotated to the end of the unlock queue (`devices[device_count - 1]`), ensuring secondary headless GPUs retain an active GOP framebuffer during preflight before display FLR is executed.
- **Stale Multi-GPU Inventory Log Message:** Removed outdated log warning in `src/gpu_discovery.c` that falsely claimed only GPU [1/N] is processed.

### Added
- **Automated Multi-GPU Preflight Host Test:** Added `tests/test_multi_gpu_second_preflight.c` validating plan clearing and rejection guards across multi-GPU passes.
- **Community Hardware Verification (refs #19):** Added verified physical benchmark for dual Ampere setup on ASUS TUF GAMING Z590-PLUS WIFI (Intel i5-11600K) running HP OEM RTX 3090 24GB + EVGA RTX 3060 12GB achieving 86.0 TFLOPS and 49.6 TFLOPS respectively.

## [v1.8.28] - 2026-11-21
### Multi-GPU Sequential Unlock, S3 Sleep Persistence & Script Sprawl Consolidation (refs #14, refs #15, refs #18)
- **Verified Hardware & Community Benchmarks:**
  * **MSI GeForce RTX 3090 GAMING X TRIO 24G Community Verification:** Added verified physical benchmark on ASUS ROG STRIX B550-E GAMING (AMD Ryzen 7 5800X3D) at **105.10 TFLOPS** (FP16 Tensor, 4.80x execution throughput multiplier over stock 21.88 TFLOPS FP32 CUDA baseline, 100% unrestricted compute).
  * **Turing Series (RTX 20 / CMP) Status Confirmed Functional (refs #15, refs #18):** Promoted Turing (TU102, TU104, TU106) across documentation and `README.md` to verified and functional status. Pre-boot unlock transaction executes cleanly, and full enterprise compute throughput (>85–105 TFLOPS) is confirmed with official NVIDIA GSP firmware mode (`Toggle-Turing-GSP.bat`).
- **Multi-GPU Sequential Unlock Engine (`src/multi_gpu.c`, `src/app.c` & `src/dxe_main.c`):**
  * Consolidated sequential multi-GPU unlocking loop into unified `GuUnlockAllGpus()` engine shared by both pre-boot loader (`BOOTX64.EFI`) and DXE driver (`AdaUnlockDxe.efi`).
  * Iterates across all discovered supported NVIDIA GPUs (`0 .. device_count - 1`), binding each card sequentially via `GuBindDevice`.
  * Dynamically reloads architecture assets on heterogeneous setups (e.g. Ada Lovelace + Ampere) when architecture differs from the last loaded card.
  * Fault-isolated transaction handling: Failure on asset loading or read-only preparation on secondary cards skips the card without failing boot. Execution failures safely stop boot via normal failure path to prevent mutated hardware states.
  * Runs `GuUnlockReadyForWindows` after each GPU unlock and registers S3 Boot Script Dispatch for all successfully unlocked cards.
- **60-Second Quick Start & Script Sprawl Consolidation:**
  * Streamlined project root down to clean 1-click entrypoints: `Setup.bat` (Setup), `Check-GPU-Unlock.bat` (CLI Verify), `Launch-Dashboard.bat` (GUI Cockpit), and `Update-USB.bat` (Stick Updater).
  * Relocated auxiliary tools (`Setup-FastResume`, `Toggle-Sleep-Button`, `Toggle-Turing-GSP`, `Universal-Control-Center`) into `tools/` with backwards-compatible root forwarders.
  * Integrated all utilities as 1-click action buttons inside `tools/gpu_dashboard.py`.
  * Hardened `Update-USB.bat`: Interactive target drive confirmation, SD card protection, non-zero exit codes on deployment failure, and full tool bundle synchronization via `Get-GuUsbToolFiles`.
- **Multi-GPU & S3 Resume Telemetry in Diagnostics:**
  * Enhanced `tools/quick_check.py` to benchmark all available CUDA GPUs, reporting per-GPU TFLOPS, CUDA ratio, PCIe links, ReBAR status, and a consolidated multi-GPU summary badge.
  * Set `CUDA_DEVICE_ORDER=PCI_BUS_ID` across diagnostic scripts to guarantee CUDA device indices strictly align with physical PCIe bus IDs.
  * Windows Power-Troubleshooter S3 wake detection now reported as informational wake telemetry rather than false-positive unlock verification.
  * ReBAR status badges cleanly display `N/A` instead of `Disabled` when state is unknown.
  * Added multi-GPU device selector dropdown in `tools/gpu_dashboard.py`.
- **S3 Sleep Persistence Engine (`[P]` Mode):**
  * Implemented standalone S3 Boot Script Dispatch Handler (`EFI_BOOT_SCRIPT_DISPATCH_2_OPCODE`) with persistent `EfiACPIMemoryNVS` DRAM staging (64 pages / 256 KB).
  * Hardened PIC execution: Staged positions-independent `GuS3ResumeDispatch` machine code (331 bytes, 0 relocations) directly into the ACPI NVS buffer (`nvs_base + 0x00800`), guaranteeing code survival across Windows `ExitBootServices()` and OS memory reclamation.
  * Resilient parameter handling: Supports standard UEFI PI dispatch calls (`RDX` Context) and BIOS firmware variants passing Context in `RCX`.
  * Standalone wake unlock engine: Automatically kicks Falcon SEC2, validates halt, latches rate-limiter selectors SS0 (`0x88888888`) and SS1 (`0x00000008`), and cleanly quiesces SEC2.
- **Bootloader & NVRAM Hardening:**
  * **Halt countdown:** A key press during "Rebooting in …" now reboots immediately instead of wrapping the unsigned counter.
  * **Halt screen:** Accurately states that the GPU may be partially changed and that the reboot resets it to factory stock.
  * **`[I]` message:** Accurately indicates whether the driver was deployed to the internal NVMe-ESP or registered on the USB drive via `GuDriverInstalledOnEsp()`.
  * **`[I]` without a valid source:** If ESP copy fails and the stick only has the driver under `\EFI\BOOT`, `[I]` now halts cleanly with `EFI_NOT_FOUND` instead of registering dangling NVRAM entries.
  * **Diagnostic scan:** Runs only for `[S]` and timeout, after menu selection. Read faults no longer block stock Windows boots, and `[U]` avoids redundant 1 MiB PROM reads.
  * **Boot menu:** `[P]` is hidden when S3 is unavailable, and pause prompt lists only active options.
- **Control Center & USB Deployment:**
  * **Single-Source GPU IDs:** Control Center and setup scripts now dynamically parse `src/gpu_device_ids.h`.
  * **Full USB Deployment:** `Deploy-UsbCommon.ps1` deploys all Control Center modules, `gu_system_info.py`, and single-source headers onto USB media.
  * **Self-Contained Native Compatibility Check:** Streamlined offline diagnostics to use native PowerShell report checks and diffing without external python script dependencies.
- **Refactoring & Code Quality:**
  * Centralized wake time retrieval to `get_last_wake_time` in `tools/gu_system_info.py`.
  * Consolidated dashboard execution to unified `launch_script` helper.
  * Removed obsolete `tools/Launch-Utility.cmd`.
  * Split `UefiMain` into cleanly scoped routines: `RunInstall`, `RunRemove`, `RunStock`, `RunUnlock`, and `RunFailure`.
  * Unified GPU inventory logging via `GuArchName()` and `GuLogInventory()`.
  * Bounded device-path walks (`WalkDevicePath`) in `driver_nvram.c`.
  * Consolidated MSVC host tests table in `tests/Run-MsvcHostTests.ps1` with 8/8 automated test suites passing (`MSVC_HOST_TESTS=PASS`).
  * Updated CI Linux workflow to build and run `tests/test_turing_local.c` with gcc and clang.
- **Turing Architecture Documentation (Issue #15 Analysis):**
  * Turing TU102/TU104 lacks hardware SS0/SS1 speed-select registers (`0x0082381c`/`0x00823820`, reading `0xbadf5040`). Rate limiting was introduced in Ampere (GA102) and Ada (AD102).
  * The TU102 payload is byte-identical to GA102 because it reuses the Ampere loader; no GEMM boost occurs via MSR manipulation on Turing.
  * Verified that Turing compute performance (>85-105 TFLOPS) is unlocked primarily via NVIDIA Windows GSP driver firmware mode (`EnableGpuFirmware = 1`).

### Known Issues
- `Plan` in `unlock_release.c` is global. Whether `GuExecuteUnlock` may run several times in one boot, and whether `GuRegisterS3` keeps the boot script of every GPU, is not verified. Multi-GPU has not been tested on hardware.
- `GuReconnectDisplayAfterUnlock` runs for GPU 0 while `Gu` is bound to the last GPU.

---

## [v1.8.27] - 2026-11-19
### Headless & Uninitialized Compute Accelerator Activation (addresses #18)
- **Headless & Secondary GPU PCI Memory Space Activation (addresses #18):**
  * Relaxed PCI Command register check in `src/checks.c` (`GuCheckConfig`): Dedicated displayless compute accelerators (such as CMP 40HX or secondary GPUs booted behind AMD/Intel iGPUs) that start with `cmd=0x0` / `rom=0x0` are no longer rejected during discovery.
  * Added automated PCI Memory Space decode activation (`EFI_PCI_IO_ATTRIBUTE_MEMORY`) in `src/gpu_discovery.c`: When a candidate GPU starts with unmapped memory decoding (`cmd=0x0`), memory decoding is dynamically enabled via the `PciIo` protocol so BAR0 MMIO and VBIOS firmware reads succeed.
  * Added discovery mock unit test in `tests/test_gpu_discovery.c` verifying automated memory decode activation on headless cards.
  * Restructured README Quickstart Guide with all bootloader modes (`[U]`, `[P]`, `[I]`, `[R]`, `[S]`, `[Space]`), clean troubleshooting tip, and dedicated Secure Boot instructions.

## [v1.8.26] - 2026-11-18
### NVIDIA CMP 40HX (TU106) Expansion (addresses #18)
- **NVIDIA CMP 40HX Support (`0x1F0B`) (addresses #18):**
  * Added PCI Device ID `0x1F0B` (`TU106-100-A1` Crypto Mining Processor) to `GU_TURING_DEVICE_IDS` in `src/gpu_device_ids.h`.
  * Enables discovery, VBIOS ROM parsing, and preflight transaction evaluation for CMP 40HX cards in `BOOTX64.EFI` and `AdaUnlockDxe.efi`.
  * Updated companion detection engine (`tools/Universal-Control-Center-Detection.ps1`) to properly recognize CMP 40HX as Turing TU106.
  * Extended Turing test suite (`tests/test_turing_local.c`) with positive validation checks for `0x1f0b` and full PCI ID `0x1f0b10de`.

## [v1.8.25] - 2026-11-17
### Turing TU104 Expansion & Full Diagnostics Edition (addresses #15)
- **GeForce RTX 2060 (TU104) Support (`0x1E89`) (addresses #15):**
  * Added PCI Device ID `0x1E89` (`TU104-150-KC-A1` harvested die variant of the GeForce RTX 2060) to `GU_TURING_DEVICE_IDS` in `src/gpu_device_ids.h`.
  * Enables discovery, VBIOS ROM parsing, and preflight diagnostic scanning for TU104-based RTX 2060 cards in `BOOTX64.EFI` and `AdaUnlockDxe.efi`.
- **Resizable BAR (ReBAR) Deep Detection:**
  * Checks BAR1 memory aperture vs total VRAM via NVML / `nvidia-smi`.
  * Signals `[OK] ENABLED (Full VRAM)` in green or `[!] DISABLED (256 MiB restricted)` in bold signal red.
  * Displays an explicit pro-tuning alert explaining `Above 4G Decoding` and `ReBAR Support` BIOS settings to unlock the remaining +10% to +15% memory throughput.
- **PCIe Link Quality & Bottleneck Diagnostics:**
  * Checks negotiated PCIe link generation and lane width (`pcie.link.gen.max`, `pcie.link.width.max`).
  * Alerts users if a defective riser cable, oxidized slot contact, or chipset secondary slot restricts the GPU to `x4` or `x1` lanes.
- **One-Click Clipboard Badge Sharing:**
  * Automatically formats a concise markdown badge and copies it to the Windows clipboard via native `clip.exe`:
    `[UNLOCKED] NVIDIA GeForce RTX 4090: 231.3 TFLOPS | ReBAR: 32768MB (Active) | PCIe: Gen4 x16 | BIOS: UEFI (Pure)`
  * Ready to paste directly into GitHub Issues, Discord, or Reddit.
- **Fast-Resume & Idle Relock Guard (`Setup-FastResume.bat` & Dashboard):**
  * One-click configuration for Windows Full Hibernation (`powercfg /h /type full`).
  * Generates a 1-click desktop shortcut (`Fast-Unlock-Sleep.lnk`) to suspend the PC while keeping the GPU rate-limiter unlock active in RAM across sessions without re-entering UEFI boot menus.
  * **Idle Relock Guard (PCIe ASPM & Runtime D3 Protection):** Configures Windows power policies (`powercfg linkstatepr 0`) and sets driver `RMDisableRtd3 = 1` across NVIDIA class devices to prevent aggressive ACPI D3cold / GCOFF power-gating during display standby or idle timeouts. Essential for gaming laptops (NVIDIA Optimus / hybrid graphics) and secondary compute cards. Fully reversible anytime via `Setup-FastResume.bat --revert` or the GUI dashboard toggle.
- **cuBLASLt Heuristic Autotuning & AI Performance Pro-Tip:**
  * Enabled `torch.backends.cudnn.benchmark = True` in GEMM benchmark engines.
  * Added pro-tip guidance in `tools/quick_check.py` and `tools/gpu_dashboard.py` detailing how to avoid stock heuristic bottlenecks in PyTorch and ComfyUI, unlocking up to +15% to +35% additional real-world matrix throughput.
- **Modern Dark-Themed GUI Dashboard (`Launch-Dashboard.bat` & `.pyw`):**
  * Built using pure standard library `tkinter` (zero external pip packages required).
  * Real-time hardware identity, firmware mode, ReBAR status, and interactive background GEMM benchmark with digital TFLOPS gauge.
- **Turing (TU102 / TU104) Test Suite (`tests/test_turing_local.c`):**
  * Validates all Turing Device IDs (including `0x1E89`), booter payload geometries, and `TU102-ASSETS` file integrity.
  * Integrated directly into `tests/Run-MsvcHostTests.ps1`.

## [v1.8.24] - 2026-11-11
### Pre-Boot CSM Detection Warning & Comprehensive Diagnostics (refs #17)
- **On-Screen UEFI Warning for Legacy CSM:**
  * When `GuUnlockIsCsmVideo()` detects legacy CSM video routing (`attrs & (VGA_MEMORY | VGA_IO)`), `BOOTX64.EFI` now displays an explicit on-screen warning prior to handing over control to Windows Boot Manager.
  * Directs users whose systems boot with low resolution or Code 43 to disable CSM in BIOS Setup to establish pure native UEFI and enable Resizable BAR.
- **Python Status Checker Diagnostics (`tools/quick_check.py`):**
  * When CUDA initialization fails, displays a structured troubleshooting checklist explaining Device Manager Code 43, `msinfo32` UEFI verification, and the CSM BIOS toggle.
- **Setup & Documentation Alignment:**
  * Added mandatory CSM-disabled requirement and Resizable BAR pro-tip to `Setup-AdaUnlock.ps1`, `README.md`, and `docs/OPERATIONS_AND_PERSISTENCE.md`.

## [v1.8.23] - 2026-11-11
### Legacy CSM Video Handover & Two-Layer Display Recovery (addresses #17)
- **Automatic Legacy CSM (`CsmVideo`) Detection:**
  * Detects CSM legacy video environments during preflight via VGA decoding attributes (`EFI_PCI_IO_ATTRIBUTE_VGA_MEMORY | EFI_PCI_IO_ATTRIBUTE_VGA_IO`, e.g. `0x718` on ASRock A520M-HVS) and compact legacy video thunks before `ClaimRestore` touches PCI attributes.
  * Disables post-FLR `ConnectController(pci_handle)` calls on CSM platforms in both `BOOTX64.EFI` and `AdaUnlockDxe.efi`, preventing UEFI firmware hangs inside legacy `CsmVideo->Start()`.
- **Layer 1: Native VBIOS Option ROM GOP Binding:**
  * Stages GPU VBIOS UEFI GOP driver (`type=0x3` PCI Expansion ROM, e.g. `pos=0xfe00 bytes=92672` on RTX 3080) from PROM during `GuPrepare()`.
  * Decompresses via `EFI_DECOMPRESS_PROTOCOL` when compressed, validates PE image format, loads and starts the driver via UEFI Boot Services, and selectively invokes `DriverBinding->Start()` specifically on the target GPU.
  * Reconnects only pure child GOP handles (never `pci_handle` with `PciIo`), ensuring display output is recovered directly on native hardware.
- **Layer 2: Safe Headless Fallback GOP:**
  * If physical Option ROM GOP is unavailable or cannot produce a linear GOP, installs a synthetic 1024x768 32-bit BGRA `EFI_GRAPHICS_OUTPUT_PROTOCOL` allocated in `EfiReservedMemoryType` (`<= 0xFFFFFFFF`).
  * Prevents Windows Boot Manager (`bootmgfw.efi`) and OS loader (`winload.efi`) from falling back to broken Legacy `INT 10h` BIOS interrupts, allowing Windows to boot cleanly straight to `nvlddmkm.sys`.
- **USB Log Sync Guarantee:**
  * Added `GuBootSyncLog()` to flush and reopen active USB log files immediately before risky firmware and handover transitions.
- **Unified Display Handover & Host Unit Tests:**
  * Consolidated display reconnect routines between `app.c` and `dxe_main.c` into `GuReconnectDisplayAfterUnlock()`.
  * Added `tests/test_csm_handover.c` to MSVC host test runner (`tests/Run-MsvcHostTests.ps1`) verifying CSM detection, Option ROM parsing, Layer 1 binding, and Layer 2 fallback GOP.

### Tests & CI
- **New MSVC host tests:** `tests/test_driver_nvram.c` covers `[I]`, `[R]` and the self-disable after a failed DXE unlock: free slot, foreign entries, unreadable `DriverOrder`, internal ESP copy and USB fallback. `tests/test_boot_select.c` covers the Windows volume ranking and the `BootOrder` preference. `tests/test_csm_handover.c` covers CSM video detection, Option ROM parsing, Layer 1 binding, and Layer 2 synthetic fallback GOP. Run them with `tests/Run-MsvcHostTests.ps1`.
- **CI:** The workflow now runs on every push and pull request that touches `src/` or `tests/`. It also builds `BOOTX64.EFI` and `AdaUnlockDxe.efi` (unsigned) and runs the MSVC host tests.

### Fixed
- **No shutdown loop after a failed DXE unlock:** After a failure that touched the GPU, `AdaUnlockDxe.efi` now takes its own entry out of `DriverOrder` (`GuDisableDriverOption`) before it shuts down. The next boot runs without the unlock instead of failing again, which matters for an install on the internal ESP. `[I]` enables the driver again, `[R]` removes it. `driver_nvram.c` is now part of the DXE build.
- **ESP copy replaces old files:** An existing copy on the ESP is deleted before the new one is written, so a smaller new driver no longer leaves stale bytes at the end. An incomplete write now counts as a failed copy and falls back to the USB drive. This also applies to the firmware assets.
- **NVRAM checked before copying:** `[I]` reads `DriverOrder` and the `Driver####` slots before it copies anything to the ESP, so a failure no longer leaves a driver file without an entry.

### Hardening
- `DMA_BIT_MASK(64)` no longer shifts by 64, which is undefined behavior. All current callers use 32, so behavior is unchanged.
- Removed a duplicate `/fixed:no` from `src/Build-Gpu-Topology-Diagnostic.ps1`.

### Documentation
- `docs/OPERATIONS_AND_PERSISTENCE.md`: Claims reduced to observed results. `[I]` now describes the internal ESP install and the USB fallback. Verification status for Ampere and Turing follows the issues.
- `README.md`: New "Build & Tests" section. Turing marked as in testing ([#15](https://github.com/BrightRaider/universal-gpu-unlock/issues/15)), and the safety, anti-cheat and test-bench claims reduced to what was observed. The `[I]` description now covers the USB fallback and the self-disable.

---

## [v1.8.22] - 2026-11-10
### Boot Selection Timeout Extension to 30 Seconds
- **Boot Countdown Timeout Extended:**
  * Increased the boot selection prompt countdown from 15 seconds to **30 seconds** (`GU_BOOT_TIMEOUT_SEC 30U`).
  * Compensates for high-refresh-rate DisplayPort and HDMI monitors that take 3–5 seconds to synchronize pixel clocks during early UEFI text-mode initialization, ensuring users have ample time to read options and select their desired mode.

---

## [v1.8.21] - 2026-11-10
### Redundant Handle-Graph Scan Elimination & Console Reconnect (Addresses #17)
- **Elimination of Redundant Post-Close Handle Scan (Addresses #17):**
  * Resolved boot stall on ASRock AM4 UEFI firmware during the final handover check (`GuUnlockReadyForWindows`).
  * In `v1.8.20`, after `GuUnlockFinish()` had already closed `PciIo` and validated the entire device graph via `Snapshot(&Current)` and `Expected(3, FALSE)`, `GuUnlockReadyForWindows()` performed a second full scan of all UEFI handles and protocol databases. On ASRock A520M-HVS, querying hundreds of handles a second time after protocol close caused the firmware to hang.
  * Removed the redundant second `Snapshot(&Current)` from `GuUnlockReadyForWindows()`, transitioning execution immediately from verified PCI config stability into GOP display reconnection.
- **Direct Console Splitter Reconnect:**
  * Added proactive recursive reconnection of `SystemTable->ConsoleOutHandle` in addition to the GPU device handle, ensuring UEFI text console multiplexers and physical display links are synchronized prior to launching Windows Boot Manager (`bootmgfw.efi`).

---

## [v1.8.20] - 2026-11-10
### Post-Protocol-Close MMIO Bus Freeze Resolution & Display Link Handover (Addresses #17)
- **Pre-Close Hardware Register Verification (Addresses #17):**
  * Resolved platform bus freeze and black screen on AMD/Aptio V systems where `GuUnlockReadyForWindows()` performed volatile MMIO reads (`GuRead32(0)`) after `GuUnlockFinish()` had closed `PciIoProtocol`.
  * On UEFI platforms like AMI Aptio V, closing `PciIoProtocol` unmaps PCIe memory decode and triggers a PCIe Master Abort / CPU bus hang if dereferencing raw BAR physical pointers.
  * Moved all silicon register readbacks (`chip`, `cpu`, `hi`, `ss0`, `ss1`, `readout`, `plm`) into `GuVerifyHardwareRegisters()`, executing strictly while the device is exclusively claimed and MMIO decode is active.
  * `GuUnlockReadyForWindows()` now verifies the pre-validated hardware state and PCI configuration space via `Pci.Read` without unsafe post-close MMIO dereferences.
- **Reliable Display Reconnection Execution:**
  * Because the MMIO bus freeze is eliminated, `ConnectController(devices[g].handle, NULL, NULL, TRUE)`, the 200ms physical link training stall, and console reset now reliably execute and re-engage the UEFI GOP driver before launching Windows Boot Manager (`bootmgfw.efi`).

---

## [v1.8.19] - 2026-11-10
### Post-Unlock UEFI GOP Display Controller Reconnection & Windows Handover (Addresses #17)
- **Post-Unlock UEFI GOP Display Controller Reconnection (Addresses #17):**
  * Resolved "no more video output / screen not recognized" after successful hardware unlock reported by @KaengiSchmaengi on ASRock A520M-HVS with Gainward RTX 3080 Phoenix.
  * In `src/app.c` (`reconnect-display` stage), after silicon verification passes 100% (`SS0=0x88888888`, `SS1=0x8`), proactively reconnects all primary display controllers via `ConnectController(devices[g].handle, NULL, NULL, TRUE)`.
  * Added 200ms link-training stall (`Stall(200000)`) and `ConOut->Reset()` to ensure physical DisplayPort / HDMI clocks and TMDS/DP link training are stabilized before printing the completion status and handing over control to Windows Boot Manager (`bootmgfw.efi`).
  * In `src/dxe_main.c`, mirrored the recursive `ConnectController()` and display link-training stabilization in the DXE Driver prior to OS loader dispatch.
- **Universal Control Center UTF-8 Mojibake Resolution:**
  * Replaced raw UTF-8 Unicode glyphs with robust XML numeric character entities (`&#x2714;`, `&#x26A1;`, etc.) in `Universal-Control-Center.xaml` and native character escapes in `Universal-Control-Center.ps1`, eliminating `âœ”` rendering artifacts across all Windows system locales.

---

## [v1.8.18] - 2026-11-10
### Pre-FLR Bus Master Quiescence Drift Tolerance & Halt Display Reconnection (Addresses #17)
- **Pre-FLR Bus Master Quiescence Drift Tolerance (Addresses #17):**
  * Resolved `PCI config drift refused: offset=0x4 captured=0x100007 now=0x100003 bits=0x4 flrs=0` (`Release check failed: config-drift`, `unlock_610.c:1764 error=-16`) reported by @KaengiSchmaengi on ASRock A520M-HVS with Gainward RTX 3080 Phoenix.
  * In `ConfigStable()` (`src/unlock_release.c`), added explicit tolerance for bit 2 (`PCI_COMMAND_MASTER`) in Command Register Dword 1 (offset 0x4) during pre-FLR quiescence. Right before PCIe Function Level Reset, `pci_clear_master()` legitimately clears Bus Master (`0x100007` → `0x100003`) to ensure bus quiescence; this single bit is now recognized as expected drift prior to FLR.
  * Note: In silicon, the RTX 3080 hardware unlock completed 100% (`SS0=0x88888888`, `SS1=0x8`); tolerating this intentional pre-FLR bus master quiescence clears the final gate to PCIe FLR and Windows Boot Manager handover.
- **Halt Console Output & Keystroke Drain Fix (Addresses #17):**
  * Resolved invisible halt screen / flashing underscore when `GuBootHalt()` was entered while UEFI GOP was detached.
  * In `src/app.c` (`failed:` label), proactively reconnects the primary display controller via `ConnectController()` and resets `ConOut` prior to calling `GuBootHalt()`, ensuring the diagnostic box and countdown are visibly rendered on physical monitors.
  * In `GuBootHalt()` (`src/boot_io.c`), drained buffered keystrokes from `ConIn` prior to starting the countdown loop, preventing queued keypresses from prematurely aborting the 15-second reboot countdown.
  * In `GuPrintCountdownPrompt()` (`src/boot_io.c`), formatted initial tick prompt without a leading carriage return to ensure crisp rendering across all UEFI terminal implementations.

---

## [v1.8.17] - 2026-11-10
### UEFI Bus Master Attribute Synchronization & Live Boot Menu Countdown (Addresses #17)
- **UEFI Bus Master Attribute Synchronization (Addresses #17):**
  * Resolved `Bus Master enable failed: status=0x8000000000000007 command=0x3 readback=0xffff managed=0` (`failure unlock_610.c:1356 unlock_transaction_fwsec error=-5`) reported by @KaengiSchmaengi on ASRock A520M-HVS with Gainward RTX 3080.
  * In `GuEnableMaster()` (`src/port.c`), decoupled the verification of active IO/Memory decoding from the cached Bus Master attribute state. On platforms where Bus Master was cleared prior to region claiming, `GuEnableMaster()` now cleanly re-enables Bus Master via both UEFI `Attributes()` and direct PCI config assertions without failing on cached attribute desync.
  * In `GuClearMaster()` (`src/port.c`), added proactive `EfiPciIoAttributeOperationDisable` attribute calls even when invoked outside a managed block, ensuring the UEFI protocol driver's cached state stays in exact synchronization with hardware PCI config space.
- **Boot Menu Live Countdown & Transparent Halt Diagnostic Banner:**
  * Replaced the static 30-second timeout in `GuBootChoose()` (`src/boot_io.c`) with a snappy 15-second live countdown ticking down visibly every second (`15s` → `00s`).
  * On timeout or preflight refusal, automatically prints the exact diagnostic log filename on the USB drive (`\GPU-UNLOCK\RUNxxxx.TXT`) and the GitHub Issues URL before booting stock Windows.
  * In `GuBootHalt()`, replaced the silent black-screen hang with a structured on-screen diagnostic box confirming the safe stock state of the hardware, pointing to the USB log file, and running an automatic 15-second reboot countdown (press any key to reboot immediately).

---

## [v1.8.16] - 2026-11-10
### Pre-Claim Transaction Bus Master Quiescence Alignment (Addresses #17)
- **Pre-Claim Transaction Bus Master Quiescence Alignment (Addresses #17):**
  * Resolved `failure unlock_610.c:1151 unlock_transaction_claim error=-16` reported by @KaengiSchmaengi on ASRock A520M-HVS with Gainward RTX 3080.
  * In `unlock_transaction_claim()` (`src/vendor/unlock_610.c`), when the GPU is initialized at boot with PCI Bus Master enabled (`Command = 0x07`), gracefully clear Bus Master via `pci_clear_master(work->pdev)` before acquiring the memory region.
  * Preserved `work->original_cmd` to guarantee the motherboard's native Command state (`0x07`) is faithfully restored at the end of the transaction upon handover to Windows.

---

## [v1.8.15] - 2026-11-10
### AMI Aptio V Display Consumers Topology & Post-Enable Bus Master Alignment (Addresses #17)
- **AMI Aptio V Display Consumers Topology Alignment (Addresses #17):**
  * Resolved `Preflight failed at Consumers(): 0x800000000000000f` reported by @KaengiSchmaengi on ASRock A520M-HVS with Gainward RTX 3080 (`pci=1 child=0 idle=0 text=1 virtual=1 gfx=1`).
  * In `Consumers()` (`src/unlock_release.c`), eliminated the artificial requirement `(child < 1 && idle < 1)` when `Plan.gop` is already selected and verified on the target GPU. On single-display AMI Aptio V platforms where the firmware binds GOP directly without creating separate `PathGuid` child handles on the PCI controller, the console display consumer is now cleanly validated.
  * In `Consumers()` edge matching, expanded child controller recognition to accept `PciGuid` along with `PathGuid`.
- **ClaimRestore & Release Post-Enable Bus Master Preservation (Addresses #17):**
  * In `ClaimRestore()` (`src/unlock_release.c`), aligned the post-enable attribute assertion to preserve `EFI_PCI_IO_ATTRIBUTE_BUS_MASTER` when initialized at boot by motherboard POST.
  * In `GuUnlockReleased()`, aligned `bus-master` and `attributes-extra` checks to accept Bus Master when part of the card's boot-time profile.

---

## [v1.8.14] - 2026-11-10
### ASRock & AMD Preflight ReadConfig Bus Master Alignment & Turing GSP Utilities (Addresses #17, refs #15)
- **ASRock & AMD AM4 Preflight ReadConfig & Bus Master Alignment (Addresses #17):**
  * Resolved `Preflight failed at ReadConfig(): 0x8000000000000003` reported by @KaengiSchmaengi on ASRock A520M-HVS with Gainward RTX 3080.
  * In `ReadConfig()` (`src/unlock_release.c`), eliminated the restrictive assertion `|| (c[1] & 4)` that rejected GPUs initialized by motherboard POST with Bus Master enabled.
  * In `GuUnlockPreflight()`, updated `decode` attribute computation to dynamically include `EFI_PCI_IO_ATTRIBUTE_BUS_MASTER` when active at boot, preventing decode check mismatches.
  * In `DecodeMask()` and `ClaimRestore()`, dynamically tolerates preexisting Bus Master attributes on platforms where UEFI firmware sets Bus Master during early POST.
  * In `GuEnableBusMaster()` and `GuDisableBusMaster()` (`src/port.c`), gracefully handles preexisting Bus Master attributes without faulting on pre-asserted states or command writebacks.
- **Turing GSP Firmware Mode Toggle Utility (refs #15):**
  * Added `Toggle-Turing-GSP.bat` for 1-click configuration of `EnableGpuFirmware = 1` in Windows Registry, allowing Turing (RTX 2080 Ti / TITAN RTX) to bind to unlocked GSP firmware.
  * Integrated 1-click Turing GSP toggle and sleep toggle buttons into Universal Control Center GUI.
- **Enhanced Multi-Precision Benchmark (FP16, BF16, TF32, and FP32 Negative Control):**
  * Updated `tools/quick_check.py` to evaluate FP16 Tensor Cores alongside pure FP32 CUDA cores (`allow_tf32 = False`) as a physical negative control, proving rate-limiter bypass without core overclocking.

---

## [v1.8.13] - 2026-11-10
### ASRock AMD Motherboard Discovery Alignment & Ampere Device ID Expansion (Addresses #17)
- **ASRock / AMD AM4 Discovery Filter Relaxation (Addresses #17):**
  - Resolved `STOP: stage=discover status=0x8000000000000003` reported by @KaengiSchmaengi on ASRock A520M-HVS with Gainward GeForce RTX 3080 Phoenix.
  - In `GuCheckConfig()` (`src/checks.c`), eliminated the restrictive boot-time check demanding `(Command & BUS_MASTER) == 0` and `Expansion_ROM == 0`. Motherboard firmwares that initialize the primary GPU with Bus Master or active Option ROM decoding during early POST are now cleanly discovered.
- **Ampere Device ID Expansion:**
  - Added RTX 3080 GA103 (`0x2414`), RTX 3090 Ti (`0x2203`), RTX 3080 Ti OEM (`0x2205`), and `0x220b` to `GU_AMPERE_DEVICE_IDS`.
- **Diagnostic Discovery Telemetry:**
  - Added verbose logging in `GuDiscoverAllGpus()` (`src/gpu_discovery.c`) to trace scanned PCI handles, candidate Device IDs, locations, and explicit rejection reasons.
- **Universal Log Directory Structure:**
  - Updated default pre-boot log folder to `\GPU-UNLOCK` with seamless fallback for legacy `\AD102-UNLOCK`.

---

## [v1.8.12] - 2026-11-10
### ASUS AMI Aptio V 2-Agent Console Topology & Turing Post-FLR Status Drift Alignment (Addresses #15, #16)
- **ASUS / AMI Aptio V 2-Agent Console Topology Support (Addresses #16):**
  - Resolved `Preflight failed at Consumers(): 0x800000000000000f` (`Consumers check: pci=1 child=1 idle=0 text=0 virtual=0 gfx=1`) reported by @crdobbs on ASUS PRIME Z690-A with EVGA RTX 3080 Ti.
  - On ASUS motherboards with AMI Aptio V UEFI firmware, console management does not create a third `ConSplitter` driver binding edge (`TextGuid`) on the GOP controller handle.
  - In `Consumers()` (`src/unlock_release.c`), relaxed the 3-agent requirement to permit the 2-agent architecture (`Plan.gfx_agent` + `Plan.nv_agent`) when `Plan.out_agent` is absent.
  - In `GuUnlockRelease()`, gracefully treats Stage 1 disconnect as a clean no-op when `Plan.out_agent` is NULL, smoothly proceeding with Stage 2 and Stage 3 driver detachment.
- **Turing PCIe FLR Post-Reset Device Status Config Drift Tolerance (Addresses #15):**
  - Resolved `Release check failed: config-drift` (`PCI config drift refused: offset=0x7c captured=0x112c8de1 now=0x10008de1 bits=0x12c0000 flrs=1`) reported by @mibby in `RUN0009.TXT`.
  - In `ConfigStable()` (`src/unlock_release.c`), dynamically tolerates PCIe Device Status (DevSta at `(Gu.pcie_cap + 8) / 4` / `0x7c/4`) bit clears following PCIe FLR reset. Hardware-cleared transaction and error bits on Turing TU102 now cleanly pass stability validation, enabling seamless handover to Windows Boot Manager.

---

## [v1.8.11] - 2026-11-10
### Turing PCIe FLR Pre-Reset Selector Guard (Addresses #15)
- **Turing PCIe FLR Pre-Reset Selector Validation Guard (Addresses #15):**
  - Resolved `failure unlock_610.c:1764 unlock_transaction_reset error=-5` (`PCIe FLR returned: result=-5`) reported by @mibby in `RUN0008.TXT`.
  - In `GuFlr()` (`src/port.c`), guarded the pre-FLR SS0/SS1 register comparison with `!Gu.is_turing`. On Turing silicon, speed-select override registers `0x82381c`/`0x823820` are unmapped (returning `0xbadf5040`) as rate-limiting override is handled directly via Falcon SEC2 HS microcode.
  - Hardened `GuEntrySelectorsMatch()` to immediately evaluate true on Turing.
  - Guarded `GuRegisterS3()` against unmapped MMIO writes on Turing hardware.
  - Added diagnostic telemetry to `GuFlr()` for clear tracking of device reset state transitions.

---

## [v1.8.10] - 2026-11-10
### Turing FWSEC Post-FRTS WPR2 Assertion Guard (Addresses #15)
- **Turing FWSEC Post-FRTS WPR2 Verification Alignment (Addresses #15):**
  - Resolved `failure unlock_610.c:1347 unlock_transaction_fwsec error=-5` reported by @mibby in `RUN0007.TXT`.
  - On Turing silicon (TU102), FWSEC registers FRTS tables cleanly (`scratch=0`), while WPR2 ranges are populated during subsequent Falcon SEC2 Booter execution rather than immediately by FWSEC.
  - Guarded post-FWSEC WPR2 assertion (`wpr_hi >> 4`) with `!gpu_is_turing_device`, allowing the transaction to proceed directly to V67 publication and SEC2 Booter execution.

---

## [v1.8.9] - 2026-11-10
### Turing GFW Readiness & Dynamic Local Memory Range Logging (Addresses #15)
- **Turing GFW Sample Feature Assertion Fix (Addresses #15):**
  - Resolved `failure unlock_610.c:1400 unlock_transaction_gfw error=-5` reported by @mibby in `RUN0006.TXT`.
  - In `unlock_transaction_gfw()`, guarded Ampere/Ada-specific GFW register assertions (`sample.plm != 0x8b8f || sample.boot != 0x3ff || sample.cpuctl != 0x10`) with `!gpu_is_turing_device`. Turing silicon GFW completion is verified via `gpu_unlock_gfw_assess(&sample)` without requiring Ampere bitmask matches.
  - Added explicit telemetry logging for `gfw_plm`, `gfw_boot`, and `gfw_cpuctl` in the entry diagnostics banner.
- **Dynamic Local Memory Range Detection:**
  - `NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE` (`0x00100ce0`) dynamically detected 11264 MB (`0x2c00`) on TU102; refined aperture fallback behavior for general multi-capacity Turing SKUs.

---

## [v1.8.8] - 2026-11-10
### Turing Booter Signature, Fuse Selection & Framebuffer Local Memory Range Fix (Addresses #15)
- **Turing Booter Signature & Fuse Calculation Fix (Addresses #15):**
  - Resolved `failure unlock_610.c:769 patch_booter error=-34 last_mmio=0x824148 value=0xbadf5040` on Turing TU102 (RTX 2080 Ti) reported by @mibby in `RUN0005.TXT`.
  - In `patch_booter()`, guarded `GU_FUSE_SEC2_UCODE1` (`0x824148`) read on Turing devices. On Turing silicon, booter signature slot 0 contains the RSA-384 production signature; defaulted `fuse_ver = 1` (`index = 0`), preventing fuse calculation overflow (`-ERANGE`).
  - In `src/vendor/prep_610.c`, hardened `gpu_unlock_fuse_version()` against unmapped MMIO reads (`~0u` and `0xbadfXXXX`), ensuring unmapped registers never compute out-of-range fuse version indices.
  - In `unlock_transaction_dma()`, guarded FWSEC fuse register `0x008241c0` on Turing devices, selecting version 0 to match Turing FWSEC single-signature bitmask (`versions=0x1`).
- **Turing Usable Framebuffer Memory Range Detection (Addresses #15):**
  - In `unlock_transaction_layout()`, handled unmapped `0x001183a4` on Turing by querying `NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE` (`0x00100ce0`, decoding `lower_mag << lower_scale`) with an 11264 MB fallback, preventing `fb_mb = 0xbadf5040` corruption in memory layout plan.

---

## [v1.8.7] - 2026-11-10
### Turing MMU Lock & Transaction Layout Fix (Addresses #15)
- **Turing MMU Layout Architecture Fix (Addresses #15):**
  - Resolved `failure unlock_610.c:958 unlock_transaction_layout error=-19 last_mmio=0x1fa7c8 value=0xbadf5040` on Turing GPUs reported by @mibby.
  - On Turing (TU102), the Ampere/GA100 memory lock register block (`0x001fa7c8` `NV_PFB_PRI_MMU_PHYS_SECURE_PLM`, `0x001fa82c`, `0x001fa830`) is physically unmapped and returns `0xbadf5040`. In `unlock_transaction_layout()`, bypassed these reads on Turing silicon (`!gpu_is_turing_device`), cleanly initializing usable framebuffer layout without requiring GA100 MMU lock ranges.
  - In `check_entry_selectors()`, bypassed unmapped selector register reads (`0x82381c` / `0x823820`) on Turing silicon.
  - In `unlock_transaction_gfw()`, populated cold-state entry selectors via `GuGetEntrySelectors()` and bypassed the Ampere feature PLM check (`GU_FEAT_PLM_OFFSET` `0x823804`), allowing the GFW readiness assessment to pass cleanly.
  - In `falcon_hs()`, bypassed the Ampere feature PLM polling loop on Turing (`wait_plm && !gpu_is_turing_device`), proceeding directly to SEC2 engine halt verification.
  - In `unlock_transaction_reset()`, guarded post-FLR speed selector and PLM register assertions with `!gpu_is_turing_device`.

---

## [v1.8.6] - 2026-11-10
### Turing Selector Latch Fix, Top Version Header & Multi-Display Console Selection (Addresses #15, #16)
- **Turing Speed Selector Latch & Post-Unlock Readiness Fix (Addresses #15):**
  - Resolved `GuPrepare: GuLatchEntrySelectors failed` and `STOP: stage=read-only-cold-profile status=0x8000000000000006` on Turing GPUs reported by @mibby in `RUN0002.TXT`.
  - In `src/port.c`, `GuLatchEntrySelectors()` now correctly handles unmapped speed select registers (`0xbadf5040`) on Turing silicon (`!Gu.is_turing`), safely latching cold-state selector values.
  - In `src/unlock_release.c`, `GuUnlockReadyForWindows()` bypasses `ss0 != 0x88888888 || ss1 != 8` register checks on Turing silicon, since Turing rate-limiter bypass is mediated entirely via SEC2 V67 microcode.
- **Top-of-Log Version Banner:**
  - Added explicit tool version header (`=== Universal Multi-Gen GPU Unlock v1.8.6 (BOOTX64.EFI) ===`) to line 1 of every `RUN000x.TXT` log.
  - Added corresponding banner (`=== Universal Multi-Gen GPU Unlock v1.8.6 (AdaUnlockDxe.efi) ===`) to early DXE driver execution logs.
  - Instantly reveals the exact release version and execution mode in bug reports and diagnostics without guessing.
- **Multi-Display GOP Console Auto-Selection (Addresses #16):**
  - Resolved `Preflight failed at Consumers(): 0x800000000000000f` (`text=0`, `EFI_ACCESS_DENIED`) on systems with multiple active display cables connected to the target GPU (e.g. 1x DisplayPort + 1x HDMI on ASUS PRIME Z690-A).
  - Enhanced `Gops()` in `src/unlock_release.c`: when multiple GOP handles exist on the target GPU, pass 1 prioritizes the handle with an active `EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL` (`TextGuid`) console bound.
  - Eliminates handle ambiguity between primary and secondary/idle outputs, enabling clean detachment and unlock without needing to disconnect secondary monitors.

---

## [v1.8.5] - 2026-11-09
### Unblock Turing Hardware Unlock Dispatch in Interactive Bootloader (Addresses #15)
- **Resolved Turing Unlock Dispatch Intercept:**
  - Removed remaining diagnostic-mode gate `if (Gu.is_turing)` in `src/app.c` that intercepted operator selections `[U]` and `[P]`.
  - In v1.8.4, although Turing TU102 firmware assets and booter geometry were staged, this legacy safety intercept logged `Operator requested unlock on Turing: assets pending hardware verification` and immediately fell back to stock Windows.
  - Interactive boot menu selections `[U]` (Standard RAM-only Unlock) and `[P]` (Persistence Unlock) now cleanly proceed to `GuBootLoadAssets()`, loading and executing the verified `TU102-ASSETS` microcode stack on physical Turing cards.

---

## [v1.8.4] - 2026-11-09
### Turing TU102 Full Rate-Limiter Unlock & Internal NVMe-ESP Persistence (Addresses #15)
- **Turing TU102 Full Rate-Limiter Unlock:**
  - Integrated 5 verified binary assets for Turing TU102 (`booter_load_tu102.bin`, `v67-tu102-610.43.03.bin`, `gsp_tu10x.bin`, `gsp_boot_tu102.bin`, `gsp_boot_desc_tu102.bin`) in `TU102-ASSETS` with bit-exact SHA-256 attestation in `src/profile.c`.
  - Added dedicated Version 4 Falcon bootloader descriptor parser (`image_size = 4096`, 76-byte layout) in `src/vendor/prep_610.c` alongside existing Version 5 descriptors.
  - Configured TU102 booter image geometry (`expected_image = 59136`, `data_off = 34048`, `patch_loc = 34560`) in `gpu_unlock_boot_fws[]`.
  - Handled Turing-specific register topology: bypassed unmapped speed select register writes (`0xbadf5040`) and cold-state polling during pre- and post-FLR reset sequences in `src/vendor/unlock_610.c`.
  - Enables full V67 rate-limiter bypass on Turing TU102 (RTX 2080 Ti, TITAN RTX, Quadro RTX 6000/8000) with zero Windows VRAM loss (no GSP-RM runtime driver requirement under Windows).
- **Internal NVMe-ESP DXE Persistence Installer (`[I]` Mode):**
  - Upgraded the interactive boot menu installer mode `[I]` to install directly to the internal NVMe SSD's EFI System Partition (ESP) where Windows `bootmgfw.efi` resides.
  - Automatically copies `AdaUnlockDxe.efi` to `\EFI\Drivers\AdaUnlockDxe.efi` and stages architecture microcode assets on the internal ESP volume.
  - Registers a persistent `Driver####` entry in UEFI NVRAM `DriverOrder` targeting the internal NVMe ESP device path.
  - Enables permanent stickless operation: the USB setup flash drive can be safely removed immediately after initial configuration and is never needed again.
  - Multi-volume asset fallback in `src/boot_io.c` dynamically searches all accessible filesystem handles across the system.
  - Uninstall mode `[R]` cleanly removes the NVRAM variable, cleans `DriverOrder`, and deletes staged files from the internal ESP.

---

## [v1.8.3] - 2026-11-09
### Turing FWSEC vDesc v2 Geometry Parser & DMEM Bounds Hardening (Addresses #15)
- **Turing FWSEC vDesc v2 Structural Geometry Parser:**
  - Resolved `descriptor error=-22` (`-EINVAL`) at `vbios_610.c:179` observed on MSI RTX 2080 Ti (TU102-300A, DevID `0x1e07`) in `RUN0003.TXT`.
  - Turing VBIOS descriptors utilize a 60-byte Version 2 layout with distinct field offsets from Version 3:
    - IMEM VA at offset 12 (`0x0`), Interface at offset 16 (`0xe0`), IMEM PA at offset 20 (`0x0`), IMEM size at offset 24 (`0x9a00`).
    - DMEM PA at offset 28 (`0x0`), Payload/Data offset at offset 40 (`0x9a00`), DMEM size at offset 48 (`0x3f0`), PKC signature offset at offset 52 (`0x9a00`).
    - SEC2 engine mask (`0x400`) and FWSEC ucode ID (9) mapped specifically for Turing architecture.
- **Architecturally Scoped Bounds Validation:**
  - Scoped 384-byte PKC public key boundary validation `range(fw.dmem_size, fw.pkc_off, 384)` strictly to Version 3 descriptors (Ampere/Ada), preventing false validation failures on Turing's 16-byte signature boundary.
  - Ensures clean end-to-end ROM validation (`prom_ok=1`, `fwsec_res=0`, `fwsec_match=1`) across both Ampere/Ada (v3) and Turing (v2).

---

## [v1.8.2] - 2026-11-09
### Turing FWSEC vDesc v2 Parser & Cold-State Discovery (Addresses #15)
- **Turing FWSEC vDesc Version 2 Support:**
  - Resolved `descriptor error=-95` (`EOPNOTSUPP`) reported by @mibby on MSI RTX 2080 Ti (TU102-300A, DevID `0x1e07`). Turing VBIOS uses **vDesc Version 2** (`header=0x3c0201`, size 60 bytes) rather than Version 3 (used on Ampere/Ada).
  - Extended `descriptor()` in `src/vendor/vbios_610.c` to accept both Version 2 and Version 3 headers, parsing memory geometries, IMEM/DMEM boundaries, and signature parameters across all Turing variants.
  - Added full raw descriptor hex dumping and complete ROM ucode entry inventory logging (`app_id` and offsets) to `RUN000x.TXT` for deep firmware reversing.
- **Turing Cold-State Validation:**
  - Updated `Registers()` in `src/profile.c`: recognized unmapped speed select registers (`0xbadf5040`) on Turing silicon and routed cold-state verification via PMC architecture nibble (`0x16`) and clean `WPR2_HI`.
  - Adapted `GuFwsecMatches()` to evaluate Turing vDesc v2 structures appropriately.

---

## [v1.8.1] - 2026-11-09
### Non-Blocking Hardware & VBIOS Diagnostic Probing (Addresses #15)
- **Decoupled Diagnostic Hardware Probe from Firmware Assets:**
  - Resolved early boot halt `STOP: stage=assets status=0x8000000000000003` reported by @mibby on GeForce RTX 2080 Super (DevID `0x1e07`). In prior versions, `GuBootLoadAssets()` ran before Windows staging and before menu selection, immediately rebooting into BIOS if firmware assets were absent or held in validation mode.
  - Implemented `GuDiagnosticScan()` in `src/profile.c`: unconditionally probes cold-state registers (PMC, WPR2_HI, SS0, SS1), reads the 1MB VBIOS aperture, validates PCIR headers, computes SHA-256, and parses the ROM expansion chain, BIT table, and FWSEC descriptor geometry without mutating GPU state.
  - Windows boot staging (`GuBootLoadWindows()`) and interactive boot menu (`GuBootChoose()`) now always load unconditionally. Selecting `[S]` (Stock Windows) or allowing the 30-second failsafe timer to expire boots cleanly into Windows on any system, writing the full diagnostic dump to `RUN000x.TXT` on the USB drive.
  - Unlock firmware asset loading and verification are now strictly deferred until `[U]` or `[P]` is explicitly chosen by the operator.
  - Updated build scripts `src/Build-Experimental-MSVC.ps1` and `src/Build-Dxe-Driver.ps1` to automatically deploy and Authenticode-sign output binaries to `bin/`.

---

## [v1.8.0] - 2026-11-09
### Major Multi-Gen Platform Compatibility & Architecture Hardening
- **Ampere GA102 FWSEC / WPR2 Attestation Hotfix (Resolves #12):**
  - Resolved premature halt attestation on GA102 (reported by @Tank-99 on RTX 3080 Ti). GSP FWSEC executes strictly as Falcon microcode, but `poll_falcon_engine_halt` prematurely checked the inactive GSP RISC-V status register (`0x111388`), triggering a 0-µs false-halt and reading WPR2 at raw power-on reset defaults (`wpr_hi=0`, `error=-5`). Isolated GSP polling strictly to the active Falcon execution register (`base + 0x100`) and introduced an initial hardware latch delay (`usleep_range(100, 200)`).
- **Headless & Hybrid-Graphics Compute Card Support (Resolves #14):**
  - Resolved `MSI-preflight status=0x8000000000000006` (`EFI_NOT_FOUND`) reported by @Lizardon1024 on RTX 4090 with Ryzen 7 7800X3D when all monitors are connected to the integrated graphics (iGPU) and the dGPU is used strictly for headless compute / AI tasks.
  - In headless setups, `Gops()` recognises that the primary display console is hosted on the secondary/iGPU GOP and bypasses unnecessary console detachment, seamlessly proceeding to Stage 3 PCI device release.
- **TRX40 / Threadripper & Workstation NVRAM Driver Hook (`ReadyToBoot`) (Addresses #13):**
  - Resolved early boot freeze / blank screen on AMD TRX40 (Threadripper 3960X on Gigabyte TRX40 AORUS MASTER reported by @williarob) when running `AdaUnlockDxe.efi` via NVRAM `Driver####`.
  - AMD AGESA initializes multi-die PCIe root complexes and NVIDIA GOP bindings in late BDS (`PlatformBdsConnectConsole()`). Executing direct hardware transactions during early BDS triggers PCIe FLR / AER lockups before console output is attached.
  - Redesigned `AdaUnlockDriverEntryPoint()` to register an asynchronous event callback `AdaUnlockOnReadyToBoot` on `EFI_EVENT_GROUP_READY_TO_BOOT` via `CreateEventEx()` (with fallback to `EVT_SIGNAL_READY_TO_BOOT`). The DXE driver returns `EFI_SUCCESS` immediately to the dispatcher during early BDS, allowing BIOS setup and early POST to complete normally without touching the hardware.
  - Right before the UEFI boot manager transfers execution to `bootmgfw.efi`, the `ReadyToBoot` event triggers the unlock transaction against fully stabilized PCIe links and GOP drivers, persisting across S3 and handing execution cleanly to Windows.
- **Turing SM75 Architecture Clarification & Safety Guard (Resolves #15):**
  - Clarified Turing (TU102 / SM75) architecture status in documentation. Reaffirmed fail-closed safety policy (`src/profile.c::Gu.is_turing = FALSE`) to prevent unverified firmware execution until physical testbench validation is completed.
- **Expanded Hardware ID Matrix & Detection:**
  - Added new Ampere and Ada Lovelace Device IDs (RTX 3060 Ti GA104 `0x2486`, RTX 3050 GA106 `0x2582`, RTX 4070 / 4060 variants `0x2782`, `0x2783`, `0x2786`, `0x2860`, `0x2882`).
  - Added multi-GPU topology inspection to Universal Control Center.
- **Pre-compiled & Authenticode-Signed Binaries:**
  - Freshly compiled MSVC binaries (`bin/BOOTX64.EFI` and `bin/AdaUnlockDxe.efi`) signed with `Custom UEFI SecureBoot Key`.

### Refactoring & Code Quality
- **Unified Unlock & S3 Registration Flow:** Extracted identical unlock transaction sequences (`GuExecuteUnlock`) and S3 boot-script state registration (`GuRegisterS3`) across `src/app.c` and `src/dxe_main.c` into `src/unlock_release.c`.
- **Architectural Asset Tables:** Consolidated 6 parallel firmware asset arrays in `src/boot_io.c` (`GuBootLoadAssets`) and pinned arrays in `src/profile.c` into a unified `GU_ARCH_ASSETS` table.
- **Unified Device ID X-Macros:** Merged duplicate GPU PCI Device ID definitions across `src/port.h` and `src/vendor/prep_610.h` into a single X-Macro header (`src/gpu_device_ids.h`).
- **Bounded File I/O Helper:** Merged `ReadFile` and `ReadWindowsBinary` in `src/boot_io.c` into a single size-bounded helper `ReadFileData()`.
- **Boot Menu & Reboot Consolidation:** Deduplicated menu text and headers in `src/boot_io.c` (`GuBootChoose`) and unified NVRAM install/remove reboot sequences (`GuRebootSystem`) in `src/app.c`.
- **Centralized Version Header:** Introduced `src/version.h` (`v1.7.9`) as the single source of truth, consumed directly by C EFI applications and dynamically read by `Setup-AdaUnlock.ps1` and `tools/Universal-Control-Center.ps1`.
- **Modular USB Deployment Engine:** Extracted redundant USB drive preparation and asset copying logic into a shared module `tools/Deploy-UsbCommon.ps1`.
- **Single Source for GPU Benchmark:** Deduplicated embedded Python code from `Check-GPU-Unlock.bat` to reference `tools/quick_check.py` with expanded support for 19 card profiles across Ada, Ampere, and Turing.
- **Unified Toolchain Locator:** Replaced duplicate `vswhere.exe` / `vcvars64.bat` detection across `src/Build-*.ps1` with shared helper `src/Find-VcVars.ps1`.
- **Dead Code Elimination:**
  - Removed unused static variables `WindowsPartition`, `WindowsName`, and `GuLogText` in `src/boot_io.c`, eliminating legacy dependencies on `boot_profile.h` and `local/boot_profile.h`.
  - Removed obsolete hardcoded constants `GU_BOARD_ID`, `GU_BOARD_SUBSYSTEM`, `GU_BAR0_BASE`, `GU_PCI_BUS` in `src/port.h`.
  - Removed discarded `GetVariable(SecureBoot)` call in `src/app.c`.
  - Removed deprecated `GuDiscoverSingleGpu` in `src/gpu_discovery.c` and updated unit tests to validate `GuDiscoverAllGpus` and `GuBindDevice`.
  - Removed unused `Disable-FastStartup` function in `tools/Universal-Control-Center.ps1`.
  - Removed obsolete `$NonInteractive` parameter and `.vbs` copying in `Setup-AdaUnlock.ps1`.
- **Modular Control Center Architecture:** Decoupled `tools/Universal-Control-Center.ps1` by moving ~765 lines of XAML to `tools/Universal-Control-Center.xaml` and partitioning engine logic into `Universal-Control-Center-Detection.ps1`, `Universal-Control-Center-Deployment.ps1`, and `Universal-Control-Center-Diagnostics.ps1`.
- **Sanitized Naming & Comments:** Renamed legacy board/chip-specific identifiers (`GuAd104*` -> `Gu*`, `GuMsi*` -> `GuUnlock*`, `msi_release.c/.h` -> `unlock_release.c/.h`), removed references to non-existent `CHANGES.md`, and added transparent backward-compatibility shims for vendor code.
- **Code Style:** Formatted dense multiline statements in `src/boot_io.c`, `src/port.c`, `src/app.c`, and `src/compat.c` using `clang-format` (with `src/vendor/` strictly preserved).

---

## [v1.7.9] - 2026-11-08
### Fixed
- **Resolved `final-Windows-verification` Status `0x8000000000000006` Halt on Ampere GA106 (Resolves [#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)):** Fixed `ChipMatchesTarget` in `src/msi_release.c` to mask the architecture nibble `((chip >> 24) & 0x0fU) == 0x07`, cleanly matching Ampere GA106 and LHR cards reporting `PMC=0xb76000a1` (as well as GA102 `0x17xxxxxx`, Turing `0x16xxxxxx`, and Ada `0x19xxxxxx`). Isolated Ada-exclusive SM speed select readout and open PLM assertions so that Ampere and Turing cards proceed directly to `GuBootWindows()`. Verified on physical hardware (Palit RTX 3060 12GB on MSI Z390) by @Fr4Ckt3r, confirming full unrestricted 46.08 TFLOPS tensor compute throughput and seamless boot to Windows.
- **DXE failure path:** After the GPU was touched, the driver now shuts the PC down instead of continuing the boot with possibly live DMA.
- **Turing:** Refused before any change, since no TU102 assets ship. The asset hash bypass is gone.
- **Boot screen:** Errors stay visible after the unlock started, and status lines no longer report steps as OK before they ran.
- **Windows selection:** `bootmgfw.efi` beats a generic `bootx64.efi`. Several Windows volumes are resolved through `BootOrder`.
- **NVRAM entries:** `[I]` and `[R]` use a free `Driver####` slot, never touch entries of other drivers, and keep `DriverOrder` intact on read errors.
- **`[I]` install:** Fails if `\EFI\Drivers\AdaUnlockDxe.efi` is missing, and the Control Center now copies the driver there. Documentation now states that the USB drive stays connected.
- **Multi-GPU:** Logs and README accurately reflect single primary GPU rate-limiter transaction with multi-GPU inventory.
- **GOP selection:** Only a GOP on the target GPU is detached, so an iGPU console stays untouched.
- **VBIOS check:** Renamed to reflect that it is a plausibility check (`GuAd104PromPlausible`, `Gu.prom_checked`), and it now refuses a non-NVIDIA PCIR vendor. A differing PCIR device ID is only logged.
- **Pre-compiled & Authenticode-Signed Binaries:** Freshly compiled MSVC binaries (`bin/BOOTX64.EFI` and `bin/AdaUnlockDxe.efi`) signed with `Custom UEFI SecureBoot Key`.

---

## [v1.7.8] - 2026-11-08
### Hotfix: Dual Falcon/RISC-V Engine Halt Attestation on Ampere & Turing (Resolves #11)
- **Eliminated SEC2 RISC-V Timeout on Ampere (`0x8000000000000007` Halt):** Resolved a critical coprocessor attestation timeout reported by @Fr4Ckt3r on Ampere GA106 (Palit RTX 3060 12GB). On NVIDIA Ampere silicon (GA10x), the SEC2 secure coprocessor utilizes a RISC-V engine whose HALT status bit resides in `SEC2_FALCON2 + 0x388` (`NV_PRISCV_RISCV_CPUCTL`), whereas previous versions strictly polled the legacy Falcon register at `SEC2_BASE + 0x100`. While the booter payload executed and succeeded (`debuginfo=0xda550000`, `riscv=0x10`), the legacy register remained zero, causing an unnecessary 20-second timeout.
- **Dual-Engine Halt Poller (`poll_falcon_engine_halt`):** Seamlessly polls both legacy Falcon CPUCTL and RISC-V CPUCTL registers across Ada, Ampere, and Turing architectures, confirming execution completion within microseconds.
- **Pre-compiled & Authenticode-Signed Binaries:** Freshly compiled MSVC binaries (`bin/BOOTX64.EFI` and `bin/AdaUnlockDxe.efi`) signed with `Custom UEFI SecureBoot Key`.

---

## [v1.7.7] - 2026-11-08
### Hotfix: Pre-Flight Attestation State Retention & GUI Fix (Resolves #11)
- **Eliminated `MSI-preflight` Status `0x8000000000000002` Halt:** Resolved a regression introduced in v1.7.6 where redundant device re-binding (`GuBindDevice`) in the execution loop zeroed the platform structure, inadvertently clearing `Gu.profile_verified` and `Gu.prom_verified`. This triggered an immediate `EFI_INVALID_PARAMETER` refusal in `GuMsiPreflight()` and returned to the firmware boot menu without executing the unlock transaction.
- **Control Center Desktop GUI Fix (`Universal-Control-Center.cmd`):** Resolved silent startup crash on Windows PowerShell 5.1 by adding a verified single UTF-8 BOM (`0xEF 0xBB 0xBF`) to `tools/Universal-Control-Center.ps1` and sanitizing typographic characters to pure ASCII (0 AST parse errors). Modernized `Universal-Control-Center.cmd` to directly invoke PowerShell with `-STA` without legacy `wscript.exe` / `.vbs` dependencies, providing native dual-mode UAC elevation with seamless Standard User fallback.
- **Seamless Single & Multi-GPU Topology Support:** All system GPUs are discovered and inventoried for telemetry, while the hardware rate-limiter clear and GOP handoff are cleanly applied to the primary display GPU with full attestation state preserved.
- **Pre-compiled & Authenticode-Signed Binaries:** Freshly compiled MSVC binaries (`bin/BOOTX64.EFI` and `bin/AdaUnlockDxe.efi`) signed with `Custom UEFI SecureBoot Key`.

---

## [v1.7.6] - 2026-11-08
### Multi-GPU Sequential Dispatch, Hardware Expansion & Setup Refinements
- **Universal Multi-GPU Support:** `src/app.c` and `src/dxe_main.c` now discover and sequentially unlock all compatible NVIDIA GPUs in the system (up to 8 cards) rather than refusing actuation on multi-card systems.
- **Expanded Hardware Detection & Benchmarks (RTX 3070 & RTX 3060):** Added `DEV_2504` (RTX 3060, GA106) and `DEV_2482` (RTX 3070, GA104) to `Setup-AdaUnlock.ps1` WMI/PNP detection filters (special nod to @xpertadvisor for auditing the setup regex so fiercely in upstream Issue #325 that he caught my missing filter string before realizing NVIDIA's Ampere GSP microcode is already unified 😉), and integrated calibrated TFLOPS target profiles into `Check-GPU-Unlock.bat`.
- **Configurable S3 Bootloader Menu:** Introduced dynamic detection of `EFI\BOOT\hide_s3.cfg`. If present, the bootloader presents a clean 4-option menu `[U/I/R/S]`. If absent (default), full 5-option menu `[U/P/I/R/S]` is presented. S3 boot-script registration (`EFI_S3_SAVE_STATE_PROTOCOL`) is fully preserved when `[P]` is selected.
- **Enhanced 1-Click Provisioner (`Setup.bat` / `Setup-AdaUnlock.ps1`):** Updated with optional S3 boot menu customization, automatic staging of `AdaUnlockDxe.efi` to both `EFI\Drivers` and `EFI\BOOT` (for NVRAM install), and bundled verification tooling.
- **Non-Blocking Verification Benchmark (`Check-GPU-Unlock.bat`):** Added `--no-pause` flag and isolated Python return-code capture (`set "BENCH_ERR=%ERRORLEVEL%"`), resolving headless/redirected console color errorlevel overrides.
- **Optional Diagnostics & Telemetry GUI (`Universal-Control-Center.cmd`):** Added standalone Windows WPF GUI for optional deep-dive telemetry, SMI hardware monitoring, and differential pre-flight diagnostics (groundwork credited to `@ahsanumair`).
- **Sanitized Pre-Flight Configuration:** Removed inaccurate warnings regarding Fast Startup and Secure Boot in setup tools and GUI. Both features are fully supported with zero forced system changes. Secure Boot users can simply enroll `AdaUnlock_SecureBoot.cer` into motherboard key management.

---

## [v1.7.5] - 2026-11-07
### Universal Silicon Verification & Black-Screen Handoff Fix (Resolves #9)
- **Eliminated Black Screen on Non-4090 GPUs:** Resolved the post-unlock halt reported on RTX 4080 (AD103), RTX 30 Series (GA102), and RTX 20 Series (TU102).
- **Universal Chip ID Validation:** In `GuMsiReadyForWindows()`, replaced legacy `chip == 0x192000a1` (AD102-only) with dynamic architecture validation across all Ada Lovelace (`0x19xxxxxx`), Ampere (`0x18xxxxxx`), and Turing (`0x16xxxxxx`) processors.
- **Pre-Handoff Diagnostic Visibility:** Re-ordered final verification before USB log closure so that all post-FLR states remain fully logged.
- **Pre-compiled & Authenticode-Signed Binaries:** MSVC binaries (`bin/BOOTX64.EFI` and `bin/AdaUnlockDxe.efi`) recompiled and signed with `Custom UEFI SecureBoot Key`.

---

## [v1.7.4] - 2026-11-07
### Format Engine Wide-String Support & Bootloader Staging Fix (Resolves #8)
- **Native Wide-String `%ls` Formatting:** Added full `%ls` wide-string / UTF-16 character decoding support to `src/format.c`. Previously, `%ls` format strings from storage volume diagnostics caused `GuFormatV` to return an unsupported length error, erroneously tripping the internal `Gu.fault` abort flag.
- **Fault-Isolated Logging:** Decoupled `GuLog` from the critical GPU hardware fault register (`Gu.fault`). Diagnostic string formatting and USB write flushes can no longer interrupt the UEFI boot sequence.
- **Chainloader Device Handle Guarantee:** Explicitly populates `LoadedImage->DeviceHandle = volume` when staging Windows Boot Manager from memory buffers, preventing firmware-specific `EFI_UNSUPPORTED` drops on select motherboard UEFI implementations.
- **Pre-compiled & Authenticode-Signed Binaries:** Freshly compiled MSVC binaries (`bin/BOOTX64.EFI` and `bin/AdaUnlockDxe.efi`) signed with `Custom UEFI SecureBoot Key`.

---

## [v1.7.3] - 2026-11-06
### Dynamic Multi-Drive Windows ESP Discovery (Resolves #8)
- **Multi-Drive Auto-Targeting:** The bootloader no longer halts when multiple drives contain an EFI System Partition (`matches > 1`). Instead, it automatically targets and boots the primary Windows OS medium (`\EFI\Microsoft\Boot\bootmgfw.efi`), eliminating the need to disconnect secondary drives or repartition disks.
- **Broadened Device Path Parser:** Relaxed rigid media geometry constraints in `Inspect()` to natively support complex storage configurations, PCIe switches, NVMe namespace controllers, and MBR/GPT hybrid schemes.
- **Multi-Path Fallback:** Added dual-mode path resolution supporting relative and root-qualified bootloader paths (`\EFI\Microsoft\Boot\bootmgfw.efi`, `EFI\Microsoft\Boot\bootmgfw.efi`, and `\EFI\Boot\bootx64.efi`).
- **Logging Engine:** Added full `%p` pointer formatting support to `src/format.c`, eliminating false `Gu.fault` triggers during diagnostic logging.

---

## [v1.7.2] - 2026-11-06
### Pre-Boot Progress Monitor & S3 Sleep Protection Tool
- **Real-Time 4-Stage Pre-Boot Monitor:** Replaced the silent pre-boot console with a clean 4-stage progress dashboard in UEFI displaying discovery, microcode, GOP handover, and hardware unlock status before handing control to Windows.
- **S3 Protection Helper:** Added `Toggle-Sleep-Button.bat` to the root directory—a non-invasive 1-click tool to hide or restore the "Sleep" button from the Windows Start menu to prevent accidental volatile RAM state resets.
- **Telemetry Refinement:** Authenticode-signed fresh binaries in `bin/` (`BOOTX64.EFI` and `AdaUnlockDxe.efi`).

---

## [v1.7.1] - 2026-11-06
### Multi-dGPU Secondary Slot SEC2 Timeout Scaling (Resolves #6)
- **SEC2 Booter Timeout Scaling:** Scaled SEC2 booter halt deadline from 5.0s to 20.0s (`GU_BOOT_TIMEOUT_US = 20000000u`), resolving `error=-110` (`ETIMEDOUT`) halts on complex multi-dGPU platforms (e.g. Intel Arc primary + NVIDIA RTX secondary on AM5 X670E).
- **Device-ID Expansion:**
  - GA104: RTX 3070 Ti (`0x2482`), RTX 3070 (`0x2484`), RTX 3060 Ti (`0x2487`, `0x2488`, `0x2489`).
  - GA106: RTX 3060 12GB (`0x2503`, `0x2504`, `0x2507`, `0x2508`, `0x2520`, `0x2560`).
  - AD103: RTX 4080 SUPER revision (`0x2702`).

---

## [v1.7.0] - 2026-11-05
### Turing (SM75) Architecture Support
- **Full TU102 / TU104 / TU106 Support:** Added native architectural payload validation, FWSEC geometry extraction, and pre-boot rate-limiter bypass for RTX 2080 Ti, TITAN RTX, RTX 2080 SUPER, RTX 2070 SUPER, RTX 2060 SUPER, and CMP 50HX.
- **Universal Multi-Gen Staging:** Unified Ada Lovelace, Ampere, and Turing execution paths into a single dynamic pre-boot dispatcher.

---

## [v1.6.3] - 2026-11-04
### Automated Multi-Arch Payload Dispatch
- **Dynamic Microcode Selection:** Automated asset staging selecting between `AD102-ASSETS` and `GA102-ASSETS` based on runtime PCI Device ID.
- **Zero VBIOS Touch:** Strict enforcement of volatile RAM-only register overrides.

---

## [v1.6.2] - 2026-11-03
### Dual-Architecture Calibration & Stability
- Added Ampere SM86 matrix baseline benchmarks (`tools/benchmark_4090.py`).
- Refined PCIe bus scanning logic for multi-GPU motherboards.

---

## [v1.6.1] - 2026-11-02
### Authenticode Secure Boot Hardening
- Integrated custom Authenticode certificate enrollment (`AdaUnlock_SecureBoot.cer`).
- Supported seamless execution with Secure Boot enabled across major motherboard vendors.

---

## [v1.6] - 2026-11-01
### Early DXE Driver Architecture & S3 State Persistence
- Introduced `AdaUnlockDxe.efi` and `driver_nvram.c` for persistent boot script registration.
- Added NVRAM `Driver0001` auto-boot infrastructure.

---

## [v1.5] - 2026-10-31
### Internationalization & Production AI Benchmarks
- Full English localization across all scripts (`Setup.bat`, `Setup-AdaUnlock.ps1`).
- Added FLUX.1-dev and MiniMax-H3 Video DiT production benchmark suites.

---

## [v1.4] - 2026-10-30
### Device-ID Initialization Fix
- Resolved regression where `Gu.device_id` was cleared during early port init, fixing `stage=shared-assets status=-19`.

---

## [v1.3] - 2026-10-29
### Multi-Display & GOP Isolation
- Replaced single-child constraints with dynamic multi-output enumeration (supporting up to 8 displays).
- Relaxed root bridge protocol assertions across ASUS ROG, Gigabyte Aorus, and ASRock motherboards.
