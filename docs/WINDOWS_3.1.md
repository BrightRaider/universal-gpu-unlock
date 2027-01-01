# Windows 3.1.0

The signed boot files, Windows app and CLI all use **v3.1.0**. Standby works as before. The boot files now always request the memory for waking up below 4 GB. The 3.0.4 updater opens 3.1.0 in a new folder. Start the new EXE from that folder on later runs. A boot log still showing 3.0.4 came from older boot files.

## Setup and repairs

The app rechecks the selected USB volume after preparing the package. If the letter is reused or Windows cannot confirm the volume GUID before formatting, setup stops. Reconnect the stick, check its contents and select it again.

The standalone app checks for Universal_GPU_Unlock_v3.1.0.zip and Universal_GPU_Unlock_v3.1.0.zip.sha256 in its own folder when it needs this version's files. Use the EXE, ZIP and checksum from a trusted source. The checksum detects damage. A checksum supplied with a file cannot prove who made it. The app also checks the bundled EXE against the one running, the signatures on both boot files and the required assets. You can also extract the entire ZIP and run the app from there.

If a setup step stops, check the last step shown. Retry checks the current state and available partitions again. E15 lets you fetch fresh files. E22 lets you review remaining removal steps. Back up your data before formatting or joining drives. Joining a split USB drive erases **both** volumes.

On an existing FAT32 volume the app records files in GPU-UNLOCK-FILES.json. It stops on files that belong to another installation or that you have edited. A stick from 3.0.4 or older has no such list. The app recognizes the signature of my unlock menu on it, replaces the old files and writes the list. Your own files stay. A Windows language change only writes to sticks with my unlock menu.

Removing the unlock also works for a setup made with 3.0.4 or older. The extra partition goes if it has the expected name and size and holds nothing but files of the unlock. It stays if there are other files on it, or if the record of this app names a different partition. If something else cannot be removed, the app continues and shows what is left at the end.

## Measure and compare

Close other GPU workloads and choose the speed test before setup. Run it again after restarting. Both tests are user initiated. The app automatically stores stable factory results and compares the same matrix workload on the same GPU model, device ID and PCI bus. Identical replacement cards in the same slot cannot be distinguished. The built-in test takes the middle of three samples. Busy cards, conflicting verdicts and a spread above 15% are flagged as uncertain. A peak percentage alone is never shown as matrix TFLOPS.

The last successful boot log supplies the reference for changes in GPU IDs, driver, Windows build, BIOS or firmware. It is not proof of measured GPU speed. The local comparison file is %LOCALAPPDATA%\\UniversalGpuUnlock\\comparisons.json. Deleting just this file resets this history. Reports and ZIPs should be reviewed before sharing. A saved ZIP includes only this export and its summary.

## Diagnostics

- **Laptop E11 (#115)**. **Keep awake and restart** turns on the switch and restarts only if the protection is active. From 3.1.1 on, laptops get this button right after the setup, next to the normal restart (refs #149). After a bad speed test the report is only a small link until you have tried it. Check the awake status, root port count, D0–D3 readings and current AC ASPM value in the problem report. Keep the card awake sets RMDisableRtd3 to 1 and EnableRuntimePowerManagement to 0 on each NVIDIA display adapter. A Windows power plan change can make the protection partial. The app checks live values again when the window regains focus and every 15 seconds while the start page is visible and the guard is active or partial. Plug in and reapply the switch to adjust the current plan. Turning it off restores saved values unless another tool has changed them since then. The [#115 report](https://github.com/BrightRaider/universal-gpu-unlock/issues/115) measured 15.5 to 25 TFLOPS on an MSI MS-17L2. The app records previous AC values separately for each plan it changes. There is no background process, no automatic change to every OEM plan and no new GPU device setting. A backup from 3.0.4 does not say which plan it belongs to. Turning the switch off applies it to the active plan, and only if power saving is off there. A plan that was deleted in the meantime is skipped.
- **Updating an existing setup (refs #117).** The older version rests for exactly one start, so the update shows the same screen as a first setup: ten seconds, four steps, and a green or red frame at the end. Press Enter to continue at once. Esc cancels the setup and opens the menu, and the card then runs without the unlock until the next restart. If the older version cannot rest, or if the last try froze, you see a simple English text instead. If the restart hangs, select **Report the problem** when you return to Windows. When the app detects the interrupted update and the older driver is still installed, the next **Update** removes the older driver first. If that attempt also fails, the card may run at stock speed. The Gigabyte Z790 hardware test is pending.
- **A drive without room (#129)**. If Windows cannot take 512 MB from a drive, nothing is changed on it. Use a USB stick or choose another drive.
- **Riot Vanguard (#127).** I tested Vanguard with Secure Boot on. In BIOS key management, append `AdaUnlock_SecureBoot.cer` to `db` and keep the existing keys. If the BIOS asks about the factory keys first, choose **No**.
- **RTX 50 (#118)**. These GPUs are unsupported. See the [device list](HARDWARE.md).
- **Missing log (#119 and #120)**. If DriverOrder has an entry and the current boot has no log, check BIOS → Boot → Fast Boot / Ultra Fast → Disabled on any board. Windows may show no sign of Fast Boot. A stock speed measurement can change E12 to E11. The hint still applies. If Secure Boot does not know my key, the page names only that step.
- **Laptop graphics mode (#121)**. If the unlock does not work, switch the graphics mode in the BIOS (Hybrid / Discrete). Some laptops need one, some the other. From 3.1.1 on, the app shows this tip only after a start that did not work. If your laptop has no direct connection between the NVIDIA card and the screen, `Discrete` can lead to a black screen (#115).
- **Video probe (refs #121, refs #135).** On a machine with a separate display GPU, automatic setup can now continue despite a small video agent on the headless target. This exception applies to one supported target only. After the countdown the app checks all target cards again before installing the driver. No screen may belong to the NVIDIA card, another graphics adapter must show the picture, the legacy BIOS protocol must be absent and both VGA decoding bits clear. Otherwise it keeps the stop, and the log names every screen (refs #144). If the probe is unclear, the app offers a USB stick. A stop by 3.1.0 or older no longer counts, so **Unlock my card** is there right away. Host tests cover the Lenovo 82S9 and Acer Nitro AN515-45 and AN515-58. The Lenovo Legion 5 15ACH6H (82JU) reports the same values as the Acer in `Dynamic` mode. The Acer Nitro AN515-58 is confirmed with `v3.1.1-test.1` (#144). Hardware confirmation is pending on the others.
- **RTX 3050 A Laptop (refs #125).** The Ada device `10DE:2822` is recognized. It is confirmed on an HP 8DCD with 16.5 to 21 TFLOPS (#150). Its low-power benchmark profile is still provisional.
- **RTX 3060 Ti GDDR6X (refs #139).** The Ampere device `10DE:24C9` is recognized. No hardware verification is claimed.
- **Problem report.** `Log says` is the line of the boot log that tells how the start ended. `Older log` means that it comes from an earlier start. With Secure Boot on, the report also says if the unlock key is in `db`. This is only known with administrator rights.

A standard user can preview removal with the CLI. If NVRAM cannot be read, the result contains the privilege_required status and a warning. A partial preview is not a successful removal.

## Checking an update locally

Run Universal-GPU-Unlock.exe --check-package from an extracted package to check the local version, boot signatures and required assets. This returns JSON and exits without opening the window, contacting GitHub or applying pending actions.

The 3.0.4 updater reads the first GU_VERSION_TAG line as the ZIP release version. Both headers contain the same 3.1.0 firmware tag.

The release asset must be named Universal_GPU_Unlock_v3.1.0.zip, with files at the archive root. An automatic update uses the digest from the release API. The .zip.sha256 file is for the separate offline workflow. For a local check from the repository with commit 7a670345 present, run python tests/check_legacy_update.py PATH_TO_ZIP. The test substitutes local release metadata and file bytes for the network calls, checks both versions and starts the bundled app in package-check mode.

## Local build

Build the Windows programs with src/Build-Gpu-Unlock-Cli.ps1. Run src/Build-Release-Zip.ps1 with -WorkingTree for local testing, or without it to archive a clean committed version. Use a fresh output directory. Both produce the ZIP and its SHA-256 file. Regenerate the hardware list with python tests/check_device_id_sync.py --write after editing [hardware.json](hardware.json). Build and sign both EFI files from the same version before packaging. The firmware support list is checked separately.
