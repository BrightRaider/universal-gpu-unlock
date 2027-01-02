# Operational Architecture, Persistence & Secure Boot Telemetry

This document details the real-world operational findings gathered across **44 supervised hardware execution cycles** (`RUN0001` through `RUN0044`) on one reference GeForce RTX 4090 test bench, alongside guidance for NVRAM persistence and Secure Boot. Results below are observations from that bench and the linked issues, not guarantees for other systems.

---

## Windows 3.1.0 diagnostics

- **E11 on a laptop.** When a boot log shows success but the speed test reports factory performance, connect AC power and enable **Keep the card awake**. Windows 3.1.0 backs up both NVIDIA settings, applies `RMDisableRtd3=1` and `EnableRuntimePowerManagement=0` and checks the parent root ports. A muxless laptop can use this switch without Python or a BIOS graphics-mode toggle. From 3.1.1 on, the app offers **Keep awake and restart** right after the setup.
- **After a power plan change.** If the active plan has AC ASPM enabled, the app warns about partial protection. Reapply the switch for the active plan. The backup tracks the original AC value by plan. Turning off protection restores backed-up values that have not since been changed. The app does not force changes to every OEM plan.
- **Missing current boot log.** If `DriverOrder` has an entry, check **BIOS → Boot → Fast Boot / Ultra Fast → Disabled** even when Event 30 is unremarkable. The hint is independent of board brand. It remains relevant if measuring factory speed changes E12 to E11.
- **Boot diagnostics.** For an internal update the older driver rests for exactly one start (`ATTEMPT.FLG`), so the menu attaches its graphical console first. If the driver cannot rest, or if the last try froze, the menu uses UEFI text. After Esc the card runs without the unlock until the next restart. For #117, choose **Report the problem** after the freeze. The app finds the log of that start and names its last step. The freeze remains unresolved. For #121, 3.1.0 allows the ordinary countdown only with affirmative evidence of a separate console owner, no legacy BIOS and no VGA decoding when a small driver triggers the check. After the countdown every target must pass the video check. Only a single supported target can use this exception. Hardware tests on Lenovo and Acer (refs #135) remain pending.


## 1. Testbench Telemetry: 44 Supervised Execution Cycles

Across multiple days of continuous hardware validation, the dynamic UEFI unlock runtime has undergone 44 monitored boot cycles under diverse hardware cold states, memory training events, and firmware configurations:

| Telemetry Range | Architecture Stage | Status | Key Milestones & Hardware Findings |
| :--- | :--- | :--- | :--- |
| **RUN0001 – RUN0013** | Initial Pre-Flight Prototyping | Isolated | Refined strict UEFI handle database bounds and relaxed single-child GOP assertions. |
| **RUN0014 – RUN0026** | GOP Detach & Claim Engine | Verified | Perfected multi-stage console display decoupling without tripping host bus agents. |
| **RUN0027 – RUN0033** | Dynamic Selector Discovery | All 7 passed | Automated detection of varying cold-state selectors across cold boots. |
| **RUN0034 – RUN0044** | DXE NVRAM Autopilot & Production | All 11 passed | Autonomous execution completed under both `SS0=0x0, SS1=0x0` and `SS0=0x24145006, SS1=0x3` cold states. |

### Canonical Hardware Execution Trace (from `RUN0044`):
```text
DXE-DRIVER: Ada Lovelace GPU detected: Device ID 0x2684
GuAd104Prepare: start
Registers: cold state verified (PMC=0x192000a1, SS0=0x0, SS1=0)
FWSEC descriptor: offset=0x43e3c ROM_bytes=1048576 header=0x32c0301
FWSEC geometry: size=0x10000 engine=0x400 signatures=2 versions=0x3 bytes=768
MSI driver detach return: stage=1 status=0, stage=2 status=0, stage=3 status=0
MSI exclusive claim/decode result: status=0
asset request: gpu-unlock/610.43.03/gsp_ga10x.bin bytes=84277400 error=0
Falcon start: base=0x840000 cpuctl=0x10 code_va=0x100 sig_dmem=0x10 engine_mask=0x1 ucode=3
AD102 payload result: boot=0 halt=0 marker=0x67b00001 expected=0x67b00001 marker_ok=1
selector write: SS0=0x88888888 -> matched=1
selector write: SS1=0x8        -> matched=1
AD102 selectors-applied: readout1=0 fields=0 0 0 0 0 0 0 0 0 valid=1 full=1
PCIe FLR returned: result=0
post-FLR SEC2 reset released, GSP halted ... SS0=88888888 SS1=00000008
DXE-DRIVER: TRANSACTION OK: hardware readbacks passed!
DXE-DRIVER: Succeeded! Returning EFI_SUCCESS to DXE Dispatcher.
```

Observed in these runs on the RTX 4090 bench:
- **VBIOS untouched:** The unlock state was gone after every full power-off, and the card booted stock afterwards. The repository has no automated test for this.
- **Readout check:** `readout1=0 (valid=1 full=1)` was logged after the selector writes. The runtime treats this value as the rate limiter being disengaged.
- **Benchmarks:** FP32 shader throughput and GDDR6X memory clocks stayed at stock, and the FP16 tensor GEMM reached **>212 TFLOPS**. Other cards are listed with their own results in the README.

---

## 2. The Two Operational Modes

### Mode A: Portable USB One-Shot (Session-Based)
*Best for users who want to selectively unlock compute for heavy AI rendering or research sessions without touching their motherboard's permanent boot configuration.*
1. Prepare a FAT32 USB flash drive with `Universal-GPU-Unlock.exe` (**Prepare a USB stick**).
2. Reboot, press `F8` / `F11` / `F12` to open the UEFI Boot Menu, and boot from the USB drive.
3. Press **`[U]`** for Standard Unlock. The runtime executes in ~300 ms, displays the 4-stage progress dashboard, and immediately hands control over to Windows Boot Manager (`bootmgfw.efi`).
4. **Behavior:** The GPU remains unlocked for the entire duration of your Windows session. Once you shut down, the volatile RAM state resets, and the system boots stock on the next boot without the USB drive.

### Mode B: NVRAM Autopilot (UEFI Driver)
*For systems that should unlock on every cold boot without opening the boot menu.*

**Without a USB drive (`v3.0.0`):** open `Universal-GPU-Unlock.exe` and click **Unlock my card**. It creates the internal `GPU_UNLOCK` partition if needed (a PC with only RTX 20 cards uses the boot partition of Windows) and puts the boot menu there. At the next restart, a black screen counts down 10 seconds (`Esc` cancels), installs the driver and unlocks the card in the same start, then Windows comes up. The four steps stand in the middle of the screen, and the frame turns green or red with the result. The permission file `\GPU-UNLOCK\AUTOINST.FLG` is deleted before it is used, so it works exactly once. If legacy CSM video is active, nothing is installed or unlocked, because the screen could stay black; Windows starts and the program shows the way in the BIOS. If the unlock fails in this first start, the new driver is switched off again, so the next start is a normal one. Nothing of the tool runs in Windows afterwards; open the program again to see the result. If a board ignores the one-time start, it shows `E17`; choose "GPU Unlock Setup" in the boot-key menu then. *Tested on one PC so far (MSI MEG X570 ACE, RTX 4090, 2026-12-22) with earlier builds of `v3.0.0`, which still needed a second restart: as an update, and as a fresh setup with a new partition. Open: the single restart, the RTX 20 way and other boards.*

**Back to an older version:** click the small link **Older version** beside the version number. The boot files of `v2.6.0`, `v2.5.0` and `v2.4.1` are in `older/`. `v2.6.0` can replace the driver on the PC (after a failed start, **Back to 2.6 and report** does it with one click if a log shows that it worked here). The other two are only for a USB stick, because they do not switch themselves off after three interrupted starts.

**With a USB drive:**
1. Boot from the USB drive and press **`[I]` (Install DXE Driver to NVRAM)**. In v2.1.3, type `INSTALL` and press Enter to confirm. Removal via `[R]` requires `REMOVE` and Enter. Esc or a 30-second confirmation timeout returns to the menu.
2. **Internal ESP / Unlock partition install (`v1.9.5` multi-volume selection):** The runtime inspects non-USB `SIMPLE_FILE_SYSTEM` volumes and checks actual free bytes via `EFI_FILE_SYSTEM_INFO` (`FsInfoGuid`) against the size of `AdaUnlockDxe.efi` plus the detected GPU architecture's assets:
   - **Priority 1 — Primary Windows ESP:** Non-USB volume containing `\EFI\Microsoft\Boot\bootmgfw.efi`, if its free space fits the driver and assets.
   - **Priority 2 — Dedicated unlock partition:** Non-USB writable FAT32 partition labeled `GPU_UNLOCK` or `UNLOCK_ESP` (or already hosting `\EFI\Drivers\AdaUnlockDxe.efi`) with sufficient free space — allowing a 100 MB Windows ESP to remain untouched while placing a hidden `512 MB FAT32` `GPU_UNLOCK` partition (**Unlock my card** in `Universal-GPU-Unlock.exe` creates it without a drive letter) on an internal SSD.
   - **Priority 3 — Small internal FAT32 fallback:** Non-USB writable FAT32 volume `<= 2 GiB` with sufficient free space (larger data FAT32 volumes are ignored).
   When a candidate fits, `[I]` creates directory hierarchies step-by-step via `OpenOrCreateDirRecursive()` (`v1.9.6` fix for empty partitions lacking `\EFI`), streams `AdaUnlockDxe.efi` to `\EFI\Drivers\` and the architecture assets (`gsp_ga10x.bin` etc.) in `1 MiB` chunks onto that volume, and registers `Driver####` pointing to it so the USB drive can be removed (`RUN0110.TXT` verified `internal_esp=1` onto a hidden `512 MB FAT32` `GPU_UNLOCK` partition; a fresh stickless reboot at `25.11.2026 12:42:29` and subsequent stickless S3 sleep/wake `12:48:07` -> `12:53:44` verified `80.77 MB` used, `Confirm-SecureBootUEFI: True`, `FirmwareCtrl = 0xDC637400`, `vgk` running + `vgtray` + `Riot Client` active, and `226.64 TFLOPS` pre-sleep / `234.19 TFLOPS` post-wake FP16 on RTX 4090). In v2.1.3, the installer stages the assets first and verifies each write. Existing files are reused only when their contents match. A failed write preserves any existing driver.
3. **USB fallback & `[R]` cleanup:** A fresh installation can fall back to `\EFI\Drivers\AdaUnlockDxe.efi` on the USB drive, which must then stay connected. In `v2.1.3`, replacing a different installed driver required `[R]` before `[I]`.
4. **Direct upgrade (`v2.1.4`+):** Boot the updated USB and confirm `[I]` with `INSTALL`. The installer reuses matching assets and verifies the new driver in an update slot (`\EFI\Drivers\AdaUnlockDxe1..9.efi`) on the internal volume before switching the UEFI `Driver####` entry, retaining the previous driver file. Changed assets (such as the `v2.1.4 -> v2.1.5+` Turing `TU102-ASSETS` update) with an active `Driver####` entry stop the upgrade cleanly while leaving the existing driver untouched and instructing you to run `[R]` REMOVE, reboot, then `[I]` INSTALL; when no active `AdaUnlock` NVRAM entry exists, `[I]` automatically replaces stale orphaned assets. `[R]` removes the registered driver, all driver update/legacy copies (`AdaUnlockDxe1..9.efi` / `AdaUnlockDx1..9.efi`), and any staged `*-ASSETS` directories.
5. **Execution model:** Firmware that dispatches the registered `Driver####` entry runs the driver before Windows Boot Manager starts. Starting with local dev `v1.9.4`, `AdaUnlockDxe.efi` hooks both `ReadyToBoot` and `BootServices->StartImage` (`EfiLoaderCode`) and calls `GuAcpiRefreshShadowChain()` right before applying Plan C so `ShadowFADT`/`ShadowXSDT`/`ShadowRSDP` match final post-BDS firmware tables (`RealXSDT` / `RealFADT`) rather than stale early `Driver####` snapshots (`v1.9.3` hit an early boot BSOD due to stale `XSDT`/`FADT` checksums; `v1.9.4` in `RUN0105.TXT` verified `FirmwareCtrl = 0xDC637400` `ShadowFACS`, `Confirm-SecureBootUEFI: True`, Riot Vanguard / *League of Legends* cleanly passing before and after a ~9-hour S3 sleep/wake cycle, and **247.43 TFLOPS** `FP16 COMPUTE_16F` / **232.72 TFLOPS** `FP16 COMPUTE_32F` via cuBLAS post-wake with USB storage attached on a 100 MB ESP).
6. **On failure:** If the unlock fails after the GPU was touched, the driver first takes its own entry out of `DriverOrder` and then shuts the PC down, because only a power-off guarantees the GPU is no longer using system memory. The next boot runs without the unlock, for both the internal ESP install and the USB fallback. The entry and its files stay in place. To enable the driver again, boot the USB drive and press **`[I]`**. Press **`[R]`** to remove it. If the driver cannot change `DriverOrder`, the message says so; removing the USB drive then only helps with the USB fallback.
7. **NVRAM safety:** `[I]` uses the first free `Driver####` slot or reuses its own entry. `[R]` removes only entries whose description and file path belong to AdaUnlock (including legacy `AdaUnlockDx1..9.efi` entries), deletes `\EFI\Drivers\AdaUnlockDxe.efi`, update slots `AdaUnlockDxe1..9.efi` / `AdaUnlockDx1..9.efi`, `\EFI\BOOT\AdaUnlockDxe.efi`, and `\AD102-ASSETS` / `\GA102-ASSETS` / `\TU102-ASSETS` from internal volumes (also cleaning up orphaned files if NVRAM slots were previously cleared), and reports when neither NVRAM entries nor internal artifacts exist. If `DriverOrder` cannot be read, both options stop without changing NVRAM, and `[I]` copies nothing to the ESP.

### DXE dispatch diagnostics (Issue #27)

An RTX 4060 on MSI Z790 with AMI UEFI reportedly starts Windows at stock performance with `[I]`, while manual loading of the same installed image succeeds. Firmware may have skipped the entry, or the image may have been entered without writable runtime services.

The v2.1.3 install log records a readback of `Driver####` and `DriverOrder`. The DXE image records a best-effort, volatile phase before opening the filesystem. After a normal cold boot, run this from an elevated Windows terminal with the matching Python environment:

```powershell
python tools\quick_check.py --dxe-phase
```

| Phase | Observation |
|---|---|
| 1 | Driver entry reached |
| 2 | Early filesystem open returned the reported EFI status |
| 3 | Filesystem open at `ReadyToBoot` returned the reported EFI status |
| 4 | The safeguard blocked this boot |
| 5 | Driver processing finished with the reported EFI status |

If there is no phase, send the installation `RUN*.TXT` and the output from that cold boot. Running `bin\gpu-unlock.exe preflight` or `bin\gpu-unlock.exe verify --no-bench` as Administrator also inspects `BootCurrent` (`EFI_GLOBAL_VARIABLE_GUID`, `Boot%04X` description), `DriverOrder`, and (on `v3.0.0` when Secure Boot is enabled) UEFI `db` for `AdaUnlock_SecureBoot.cer` read-only: if the cert is missing from `db`, it reports that Secure Boot cause directly instead of blaming `DriverOrder`. A missing phase is inconclusive if runtime variable writes were unavailable. Use the same image build when comparing the manual and automatic starts. The diagnostic does not change Windows Boot Manager or firmware dispatch policy.

- **BIOS `Fast Boot` detection (`v3.0.0`):** Windows logs the start times of the firmware as event 30 of `Microsoft-Windows-Kernel-Boot` in the System log. `LoadOSImageStart` was `0` with Fast Boot and above `10000` ms with a full start on an ASUS B550-I ([`rtx4070tis-ad103-tensor-unlock`](https://github.com/A-XIANGQAQ/rtx4070tis-ad103-tensor-unlock/blob/main/docs/FASTBOOT.md)); my RTX 4090 PC, without the shortcut, shows 10,690 to 36,763 ms over 129 starts. If there is no log from this start and the value is `0`, the check and the Dashboard point to BIOS Fast Boot. A log from this start always wins, and legacy BIOS is ignored because it always reports `0`. Other boards may report the value differently, so treat it as a hint. To read it yourself: `(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-Kernel-Boot'; Id=30} -MaxEvents 1).Properties[1].Value`.
- **Hardware-verified MSI Z390 behavior (`MSI MPG Z390 GAMING PLUS`, BIOS `1.F0`, [Issue #27](https://github.com/BrightRaider/universal-gpu-unlock/issues/27)):** On AMI/MSI Z390 boards, `Driver0000` in `DriverOrder` proved intermittent in hardware testing (dispatching on the post-`[I]` boot and occasionally afterward, while being skipped on other normal boots when `BootCurrent` resolves directly to `Boot0000 ("Windows Boot Manager")`). With `Secure Boot` disabled, placing an internal-ESP EDK2 UEFI Shell entry (`Boot####`) ahead of `Windows Boot Manager` in BIOS `BootOrder` whose `startup.nsh` loads `EFI\Drivers\AdaUnlockDxe.efi` and then launches `EFI\Microsoft\Boot\bootmgfw.efi` is now hardware-verified (`3/3` across `BootNext` and unattended normal `BootOrder` reboots, plus survival and automatic re-unlock across `2` hard shutdowns, `2` resets, and `2` PSU-induced black/blue-screen crashes), yielding `DXE BootPhase phase=1 status=0x5`, `S3 ARMED (Plan C / Trampoline)`, `plm=0xffffffff`, and `[LOG_UNLOCK_OK]`. `@ArinMn` also verified setting the UEFI variable `ShellOpt` to `"-nomap -noversion -delay:0"` under shell GUID `{158DEF5A-F656-419C-B027-7A3192C079D2}` to suppress the yellow UEFI Shell drive-mapping screen before `startup.nsh` executes (`echo -off` in `startup.nsh` runs too late, and `bcdedit` rejects `loadoptions` for firmware applications), confirmed intact after reboot (`RUN0036`). Disabling MSI `Fast Boot` or booting USB `[P]` are the alternative paths without modifying `BootOrder`. Firmware `RealFACS` physical addresses can also shift slightly across stock cold boots (for example `0x8EB1D040 -> 0x8EB1D080`); since `v2.3.1`, Windows telemetry cross-checks kernel `XSDT`/`RSDT` for `ShadowFADT` (`FirmwareCtrl - 0x200`) before reporting `S3 ARMED (ShadowFACS in FADT)` when only an older-boot `RUN*.TXT` is mounted. The MSI Z790 case remains unverified on hardware.
- **Hardware-verified ASUS AM4 `Fast Boot` & Full-ESP Partition Workaround (`ASUS TUF GAMING B550M-PLUS`, BIOS `3645`, `RTX 3070 10DE:2484`, [Issue #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)):** When BIOS `Fast Boot` is enabled on this board, firmware BDS silently skips `Driver0000` in `DriverOrder` even when it points cleanly to a dedicated `GPU_UNLOCK` FAT32 partition (`AdaUnlockDxe.efi` never executes and no `RUN*.TXT` is created — firmware skips `DriverOrder` before any DXE driver code can run). Disabling **BIOS Fast Boot** fixes stickless `[I]` dispatch immediately across both cold boots and warm reboots (`S3 ARMED`, persistent across sleep). When the default `100 MB` Windows ESP lacks the `~81 MB` needed for Ada/Ampere and Windows cannot shrink `C:`, shrinking a secondary recovery partition at the end of the disk to create a dedicated `~512 MB` FAT32 `GPU_UNLOCK` partition (or **Unlock my card** in `Universal-GPU-Unlock.exe`, which since `v3.0.0` creates it on any internal drive with room) allows USB `[I]` to find and deploy to it automatically.

### Boot Behavior
- **Windows selection:** A volume with `bootmgfw.efi` always beats a generic `bootx64.efi`. If several qualify, the first active matching entry in the firmware's `BootOrder` wins. USB volumes are never selected.
- **Multiple GPUs & S3 Scope:** The boot app processes eligible GPUs sequentially. *(Historical note: in `v2.1.3`, S3 registration was skipped for multiple GPUs and `[I]` refused mixed architectures. Since `v2.3.0`, ACPI S3 persistence `[P]` / `[I]` applies to **all supported RTX 30 (Ampere) and RTX 40 (Ada) GPUs** in both **single-GPU** and **multi-GPU** configurations — up to `8` chained trampolines — and mixed Turing + Ada/Ampere setups keep S3 enabled on the Ada/Ampere cards while skipping S3 only on Turing. On `v3.0.0` (`#47` / PR `#48`), `[I]` also allows mixed-architecture installations by staging every required asset set while deduplicating the shared `gsp_ga10x.bin` on Ada + Ampere rigs, and reconnects every unlocked GPU display after FLR.)*
- **Display:** Only a GOP on the target GPU is detached, so a monitor on the integrated GPU keeps working.
- **No monitor (from 3.2.0):** The unlock also runs if no adapter has a screen. It waits for the last attempt right before Windows, and it stops if the old BIOS mode (CSM) is not ruled out. Confirmed without a monitor on an RTX 4090 with an MSI MEG X570 ACE.
- **VBIOS:** The check only confirms that the ROM is readable and plausible. It does not compare against a per-card hash.
- **Errors:** Messages stay enabled after the unlock starts. Once the NVIDIA display driver is detached, they are only visible on another display, so check the `RUNxxxx.TXT` log on the USB drive.
- **Verification status from the issues:** Ampere is confirmed on RTX 3060 ([#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)), RTX 3070 ([#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)), RTX 3080 Ti ([#12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12), [#16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16)), RTX 3090 ([#13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13)), and RTX 2050 Mobile (`GA107`, [#40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40)). Turing throughput is confirmed on RTX 2080 Ti (`#15`, `#39`), RTX 2070 SUPER Mobile, and RTX 2060 Mobile (`TU106`). *(Issue [#17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) was resolved after BAR0/discovery updates.)*

---

## 3. Secure Boot & Competitive Anti-Cheat Coexistence

A frequent concern among enthusiasts is whether unlocking the GPU compromises UEFI Secure Boot or triggers competitive kernel anti-cheat engines (such as **Riot Vanguard** for *Valorant* / *League of Legends*, **Easy Anti-Cheat**, **BattlEye**, or **Ricochet**).

**The short answer:** With Secure Boot enabled, **Riot Vanguard** works by using Option **`[I]` (`AdaUnlockDxe.efi`)** and booting Windows normally via **Windows Boot Manager (`bootmgfw.efi`)** rather than booting from the USB drive. Easy Anti-Cheat, BattlEye, and Ricochet were not tested systematically.

### What Anti-Cheat Engines Commonly Check (vendors do not publish their full criteria):
Kernel-level anti-cheat drivers query the Windows Security Subsystem (specifically `HKLM\SYSTEM\CurrentControlSet\Control\SecureBoot\State` and UEFI runtime variables):
- **Criterion 1:** Is `UEFISecureBootEnabled == 1`?
- **Criterion 2:** Is the TPM 2.0 `PCR[7]` measurement chain intact and Windows hypervisor-enforced code integrity (HVCI) operational?

Anti-cheat engines do **not** forbid users from owning and administering their motherboard's authorized signature database (`db`). The UEFI specification explicitly provides the `db` variable so hardware vendors and users can authorize proprietary hardware option ROMs, storage controllers, and custom drivers.

### How to Run Riot Vanguard (*Valorant* / *League of Legends*):
1. Keep **Secure Boot Enabled** (`Standard` mode with factory keys). If your motherboard BIOS rejects `AdaUnlockDxe.efi` under `Standard` mode, use **Append / Enroll DB Key** (never replace/erase existing Microsoft/OEM keys!) to append `AdaUnlock_SecureBoot.cer` to `db`. If the BIOS asks about the factory keys first, choose **No**: **Yes** only loads the factory keys. Without key management in the BIOS, the unlock only works with Secure Boot off. MOK keys do not help, because the firmware starts my files directly and not through shim (#138).
2. Boot from the USB drive **once** (`F8` / `F11` / `F12`) and press **`[I]`** to register `AdaUnlockDxe.efi` in UEFI `DriverOrder`.
3. On subsequent boots, start Windows normally via the internal **Windows Boot Manager (`bootmgfw.efi`)** rather than booting from the USB menu entry. *(If a 100 MB ESP falls back to USB storage for Ada/Ampere assets, leave the USB drive plugged in as storage while letting Windows boot from the internal NVMe/SSD.)*
4. **Outcome:** In Windows, `Confirm-SecureBootUEFI` reports `True` (`UEFISecureBootEnabled == 1`) and Riot Vanguard passes cleanly.

*(For non-anti-cheat setups, you can also enroll `BOOTX64.EFI` / `AdaUnlock_SecureBoot.cer` in `db` or disable Secure Boot.)*

---

## 4. Power Management & Cold-Boot Best Practices

Because the GPU unlock is strictly **volatile (RAM-only)**, internal GPU register states interact directly with Windows ACPI power states:

### 1. Windows Fast Startup ("Hiberboot" / Hybrid S4)
By default, Windows 10/11 "Shut Down" does not actually power off the system cleanly; it saves the Windows kernel session to disk in a hybrid hibernation state (`hiberfil.sys`). While routine shutdowns often appear to work fine, an unexpected power loss (`Kernel-Power 41`) or boot/partition layout change can cause the next Fast Startup resume to abort with `Kernel-Boot ID 29` (`0xC00000D4`, `STATUS_NOT_SAME_DEVICE`), leaving `vgk.sys` stopped at boot (`WIN32_EXIT_CODE: 31`) and triggering Riot Vanguard's `restartRequired=true` prompt until a genuine Windows **Restart** (which bypasses `hiberfil.sys`) completes.
* **Recovery & Best Practice:** If Vanguard stops after an unexpected reset, perform a clean Windows **Restart** (not Shut Down). To disable only Fast Startup permanently while keeping ACPI S3 Sleep intact, uncheck *"Turn on fast startup"* in Control Panel -> Power Options (or set `HiberbootEnabled = 0` under `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power`; `powercfg /h off` disables both Fast Startup and Hibernate).

### 2. Standby / Sleep (ACPI S3 vs. Modern Standby S0ix)
* **With Option `[P]` or `[I]` (Plan C S3 Persistence, `v1.9.4+` / `v2.0.0`):** Classical ACPI S3 Suspend-to-RAM is supported through the Tier 1 Boot-Script / Tier 2 ACPI FACS Shadow Trampoline (`src/s3_facs.c`), re-unlocking the GPU automatically on wake. Note that Windows **Modern Standby (`S0ix`)** is not supported for `[P]`; switch BIOS sleep mode to classic ACPI S3 if available.
* **With Option `[U]` (Cold-Boot Session Mode Only):** Entering S3 Sleep without `[P]` cuts power to the GPU and restores factory rate-limiters on wake. Use the switch **Hide "Sleep" in the Start menu** in `Universal-GPU-Unlock.exe` to hide the "Sleep" option in the Windows Start menu if you want to prevent accidental standby in `[U]` mode.

### 3. Compatibility Support Module (CSM) & Resizable BAR
On budget or older motherboard firmware (e.g., AMD AM4 platforms), factory default BIOS settings may have **CSM (Compatibility Support Module)** enabled.
* **Legacy VGA Conflicts (Code 43):** When CSM is active, the chipset routes legacy VGA memory (`0xA0000–0xBFFFF`) and VGA I/O ports (`0x3B0–0x3DF`, reported as `attrs=0x718` in diagnostic logs) to the primary PCIe slot. When a post-FLR GPU binds the native UEFI Option ROM GOP driver, the Windows display subsystem encounters a conflict between legacy VGA routing and pure UEFI GOP, resulting in **Error Code 43** and fallback to the Microsoft Basic Display Adapter.
* **Resizable BAR Blocking:** NVIDIA drivers forcefully disable Resizable BAR (ReBAR) whenever CSM is detected, preventing the CPU from mapping the full VRAM address space.
* **S4 Hibernate vs. Pre-Boot ReBAR Overrides:** Pure SS-register unlocks without pre-boot `0x610`/`0xBC0` ReBAR mutations and without forced `ConnectController` GOP reconnects have survived Windows S4 Hibernation on tested systems (`shutdown /h`). Do **not** combine third-party pre-boot ReBAR overrides (`ReBarDxe` / `0x610`/`0xBC0`) with S4 Hibernate (triggers `Kernel-Power 41`), and avoid forced GOP reconnects during S4 resume (triggers TDR reboots).
* **Best Practice:** Keep CSM **Disabled** (pure UEFI mode) in BIOS Setup, and enable native motherboard **Above 4G Decoding** + **Re-Size BAR Support** (disable S4 Hibernate if experimenting with third-party ReBarUEFI DXE mods).
