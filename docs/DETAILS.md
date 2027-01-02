# Measurements and Technical Details

**English** | [简体中文](DETAILS.zh-CN.md) | [Deutsch](DETAILS.de.md)

New here? Start with the **[project page](https://brightraider.github.io/universal-gpu-unlock/)** or the **[README](../README.md)**. This page is the reference with all options, measurements and technical notes.

Windows 3.1.1 and both signed boot files use version 3.1.1. The updater opens the app in a new folder. Use that copy for later starts.

---

I built Universal GPU Unlock as a PC gamer who runs local AI workloads on the same machine. NVIDIA slows down AI matrix math (`FP16/BF16 -> FP32`) in consumer GeForce firmware while keeping normal gaming performance completely untouched. With this pre-boot UEFI unlocker, you get full AI compute speed with **no VBIOS flashing**, **no USB stick needed after setup (`[I]`)**, **Windows Sleep support (`[P]` / `[I]`)**, and **Secure Boot / Riot Vanguard compatibility** (`0` permanent changes, `0%` gaming difference).

- **Verified End-to-End AI Gains (beyond synthetic TFLOPS):** Up to **+64.2% faster FLUX.1-dev** (`25.0s -> 15.2s`, RTX 4090), **+36.3% MiniMax-H3 Video DiT** (`304s -> 223s`, RTX 4090), **~45% faster ComfyUI** (RTX 3060 [#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)), **SDXL `42s -> 33s`** (RTX 2080 Ti [#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)), and **up to `1,376.5 tok/s` LLM prefill** (`Strata` on RTX 3070 [#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)) — while gaming (`FP32`) stays at stock parity.
- **Made for Windows & Web Guide:** The unlock runs in UEFI before Windows starts. The program, the Dashboard and `gpu-unlock.exe` are made for **Windows**. Explore benchmarks and the setup advisor on **[GitHub Pages](https://brightraider.github.io/universal-gpu-unlock/technical.html)** or jump to the **[Visual Preview &amp; Walkthrough](#demo--visual-preview)**.

## 60-Second Quick Start

1. **Set up (`Universal-GPU-Unlock.exe`, `v3.0.0`):** **[Download the program](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest/download/Universal-GPU-Unlock.exe)** (about 1 MB) and open it. It checks your PC and shows the two ways side by side: **Unlock my card** for this PC, **Prepare a USB stick** for trying it out or for another PC. Until you click, it changes nothing. In the ZIP it lies next to the other files, then nothing is downloaded:
   - **Unlock my card:** Downloads the files of the same release (about 90 MB), checks them, takes 512 MB from a drive for a small hidden partition and copies the files there. An RTX 20 usually needs no extra partition, the boot partition of Windows is enough for it. Click **Restart now**: a black screen counts down 10 seconds, sets up the automatic unlock and unlocks the card in the same start. You can read each of the four steps in the middle of the screen. The frame turns green when it worked and red when it did not. If you restart later, the program shows this button again when you open it, and nothing has to be set up twice. In the same place, the program also updates an older version, ends a pause or replaces an old unlock that is in the way.
   - **Prepare a USB stick (FAT32):** Your files on the stick stay. A stick over 32 GB has to be erased and split; the program says so in red first and can turn it back into one full-size drive later. The stick always gets the newest version.
   - **Older version:** the small link beside the version number at the top. `v2.6.0` can go on this PC or on a stick, `v2.5.0` and `v2.4.1` only on a stick. All three are included. Afterwards **To the newest version** stands in the same place.
   - **Test the speed:** Measures your card in TFLOPS. **Share the result** then writes a finished post for GitHub Discussions. With an RTX 20 card and no stick, Windows asks for administrator rights first, because only then the program can read the log.
   - **Something did not work?** The program says so with an error number. **Report the problem** opens the page on GitHub, with your card, mainboard, BIOS version, Windows version, driver and the error already filled in. You paste the log there and send the report. Nobody sees it before you send it. Never run commands that strangers post below your report, I only answer as BrightRaider. If a log shows that `v2.6.0` worked on your PC, one button takes you back to it.
   - **Save log:** Puts the newest boot logs into one ZIP file in `Boot-Logs\`.
   - **BIOS:** If something has to be changed there, the program shows the way in the menus for your mainboard and opens the BIOS for you. A QR code lets you read along on your phone. BitLocker is paused for the restart, so Windows does not ask for its key.
   - **Remove the unlock:** Removes everything that the program has set up: the unlock, its Windows settings and the small partition. The drive gets its space back.
   - **New version:** When there is one, a green button **Update to …** stands beside **Test the speed**. If your card is not unlocked yet, a link at the top leads to it. Nothing is updated by itself.
2. **Boot & Unlock (`F8` / `F11` / `F12`):** The scaled UEFI menu checks **CSM & Resizable BAR** live on boot (press **`[L]`** to switch language `EN` / `简体中文` / `DE`, or **`[Space]`** to pause):
   - `[U]` **Unlock Once:** Unlocks for this session *(resets when you shut the PC down)*.
   - `[P]` **Unlock + Sleep:** Keeps the unlock active across Windows Sleep (`ACPI S3`) *(supported on all RTX 30/40 GPUs — single & multi-GPU; on RTX 20 use `[U]` or `[I]` and restart after sleep, Hibernate optional)*.
   - `[I]` **Auto-Unlock Without USB (`Stickless`):** Installs a small UEFI boot driver so every startup unlocks automatically with no USB attached, and enables Sleep persistence on **RTX 30/40** *(confirm with `INSTALL` + Enter)*.
   - `[R]` **Uninstall** (`REMOVE` + Enter) / `[S]` **Boot Windows Normally (Stock)**.
   - *Upgrading an existing Stickless `[I]` setup?* Open the new program and click the green **Update** button. With a USB drive: boot from it and pick `[I]`. If the menu refuses because of an older version (`E16`), use `[R]` -> reboot -> `[I]`.

   <a id="demo--visual-preview"></a>
   <details>
   <summary><b>Preview: Scaled UEFI Boot Menu &amp; Walkthrough Anchor (<code>[L] EN / 中文 / DE</code>, Live CSM &amp; ReBAR Check)</b></summary>
   <br>
   <img src="images/uefi-boot-menu.png" alt="Universal GPU Unlock Scaled UEFI Boot Menu with live BIOS CSM, Resizable BAR check, and language switcher" width="760" />
   <br>
   <sub><i>Demo &amp; Walkthrough Anchor (<code>#demo--visual-preview</code>): Interactive GPU comparator &amp; Windows setup compass live on <a href="https://brightraider.github.io/universal-gpu-unlock/technical.html#demo-preview">GitHub Pages</a>.</i></sub>
   </details>

3. **Verify & Tune in Windows:** Open the program again. It says if your card is unlocked. **Test the speed** measures it, and **Dashboard** opens the big tool (live speed tests, Sleep status, 1-W Power Limit, and Boost Clock Caps).
   - *Optional AI Benchmark Setup:* The program measures the speed without Python. For more values (BF16, TF32) in the Dashboard, install **64-bit Python (`3.10–3.13`)** + CUDA PyTorch (`pip install torch --index-url https://download.pytorch.org/whl/cu128`; avoid older `cu121`). The Dashboard has its own test, so only compare numbers from the same test.
   - **Compare speeds.** Choose **Test the speed** before setup and again after restarting. Each test takes three samples per card. The app compares stable results from the same test and identifies each GPU by its PCI bus.

> [!IMPORTANT]
> **First-Boot BIOS & RTX 20 (Turing) Checklist:**
> - **BIOS CSM = Disabled (Pure UEFI)** is **required** to avoid blank screens or Error Code 43. **Above 4G Decoding** + **Resizable BAR** add optional speed (+10–15%) and won't block the unlock if disabled.
> - **RTX 20 / `CMP 40HX` (Turing):** **Unlock my card** switches the RTX 20 setting on by itself. If you use a USB drive, switch it on in the program first (and reboot) so Windows does not hit **Error Code 43** ([#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31), [#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18)).
> - **RTX 20 / Turing Sleep:** Standard Windows Sleep resets RTX 20 cards (`[P]` is hidden in the menu when only RTX 20 cards are present). **Restart** after sleep (Hibernate is available optionally via the switch in the program) ([#33](https://github.com/BrightRaider/universal-gpu-unlock/issues/33)).

---

## Supported Hardware

| Generation | Architecture | Supported Models | Stickless `[I]` ESP / Notes |
| :--- | :--- | :--- | :--- |
| **RTX 40 Series** | **Ada Lovelace** | RTX 4090 / 4090D, RTX 4080 / SUPER, RTX 4070 Ti SUPER / Ti / SUPER / 4070, RTX 4060 Ti (8GB/16GB) / 4060, RTX 4090–4050 Laptop | ~85 MB ESP *(the setup makes room if your ESP has only 100 MB; ACPI S3 sleep supported — single & multi-GPU)* |
| **RTX 30 Series** | **Ampere** | RTX 3090 Ti / 3090, RTX 3080 Ti / Laptop, RTX 3080 / Laptop, RTX 3070 Ti / 3070 / Laptop, RTX 3060 Ti / 3060, RTX 3050 Ti / 3050 / Laptop, RTX 2050 Mobile, CMP 90HX | ~85 MB ESP *(the setup makes room if your ESP has only 100 MB; ACPI S3 sleep supported — single & multi-GPU)* |
| **RTX 20 Series** | **Turing** (`TU102`/`TU104`/`TU106`) | RTX 2080 Ti, TITAN RTX, RTX 2080 / SUPER, RTX 2070 / SUPER, RTX 2060 / SUPER / Mobile & Max-Q, CMP 50HX / 40HX, Quadro RTX | ~28 MB ESP *(fits `100 MB` ESP; requires GSP; no ACPI S3 sleep — restart after sleep, Hibernate optional)* |

- **Platforms & Multi-GPU:** Works across Founders Edition / custom cards, Intel (`Z390`–`Z890`) & AMD (`AM4`/`AM5`), Multi-Drive / VeraCrypt systems, and **Multi-GPU / Headless Compute** (display on iGPU, discrete GPU for AI, with both Single- and Multi-GPU ACPI S3 Sleep across all supported RTX 30/40 cards).
- **Hardware limits.** RTX 50 (Blackwell), GTX 16 and USB4 / Thunderbolt eGPUs are unsupported.
- **Laptop at factory speed (E11).** Plug in, test the speed in the Windows app and click **Keep awake and restart**. Then test again. If a power plan change leaves protection partial, the app offers the same button. The switch **Keep the card awake** does it on its own, the Dashboard calls it **Idle Guard**. No Python is needed for the Windows switch. From 3.1.1 on, the app offers the same button right after the setup, so the unlock does not get lost in the first place.

<details>
<summary><b>Full PCI Device IDs &amp; Technical Boundaries</b></summary>
<br>

Full ID definitions live in [src/gpu_device_ids.h](../src/gpu_device_ids.h):

| Generation | Supported PCI Device IDs (`10DE`) |
| :--- | :--- |
| **Ada (RTX 40)** | `0x2684`, `0x2685`, `0x2689`, `0x2702`, `0x2703`, `0x2704`, `0x2705`, `0x2709`, `0x2717`, `0x2757`, `0x2782`, `0x2783`, `0x2786`, `0x2788`, `0x27a0`, `0x27e0`, `0x2803`, `0x2805`, `0x2807`, `0x2808`, `0x2820`, `0x2822`, `0x2860`, `0x2882`, `0x28a0`, `0x28a1`, `0x28e0`, `0x28e1` |
| **Ampere (RTX 30)** | `0x2203`, `0x2204`, `0x2205`, `0x2206`, `0x2207`, `0x2208`, `0x220a`, `0x220b`, `0x220d`, `0x2216`, `0x2414`, `0x2420`, `0x2460`, `0x2482`, `0x2484`, `0x2486`, `0x2487`, `0x2488`, `0x2489`, `0x249c`, `0x249d`, `0x24a0`, `0x24c9`, `0x24dc`, `0x24dd`, `0x24e0`, `0x2501`, `0x2503`, `0x2504`, `0x2507`, `0x2508`, `0x2520`, `0x2544`, `0x2560`, `0x2582`, `0x2584`, `0x25a0`, `0x25a2`, `0x25a5`, `0x25a9`, `0x25ac`, `0x25ad`, `0x25e0`, `0x25e2`, `0x25ec`, `0x25ed` |
| **Turing (RTX 20)** | `0x1E04`, `0x1E07`, `0x1E02`, `0x1E81`, `0x1E82`, `0x1E87`, `0x1E84`, `0x1E90`, `0x1E91`, `0x1ED0`, `0x1E89`, `0x1F02`, `0x1F07`, `0x1F06`, `0x1F0B`, `0x1F47`, `0x1F03`, `0x1F08`, `0x1F10`, `0x1F11`, `0x1F12`, `0x1F14`, `0x1F15`, `0x1F36`, `0x1F50`, `0x1F51`, `0x1E09`, `0x1EB0`, `0x1EB1`, `0x1E30`, `0x1E35` |

**Not confirmed on real hardware yet:** CMP 90HX (`0x220D` [#163](https://github.com/BrightRaider/universal-gpu-unlock/discussions/163), so far only with a build the owner changed), RTX 3050 6GB Laptop (`0x25AC` [#151](https://github.com/BrightRaider/universal-gpu-unlock/issues/151), [#158](https://github.com/BrightRaider/universal-gpu-unlock/issues/158)), RTX 2050 Laptop (`0x25A9` [#156](https://github.com/BrightRaider/universal-gpu-unlock/issues/156)), RTX 3060 Ti GDDR6X (`0x24C9` [#139](https://github.com/BrightRaider/universal-gpu-unlock/issues/139)), RTX 3070 Ti Laptop (`0x24E0` [#67](https://github.com/BrightRaider/universal-gpu-unlock/issues/67)), RTX 2080 Laptop (`0x1E90`, `0x1ED0`), RTX 2070 Laptop (`0x1F10`, `0x1F14` [#65](https://github.com/BrightRaider/universal-gpu-unlock/issues/65), `0x1F50`), and RTX 2060 Laptop (`0x1F51`). Please tell me in an issue or discussion if it worked.

- **RTX 50 (Blackwell, e.g., `GB202`/`GB206` `0x2d04`):** Shares a similar `FUSE_SS_FMLA32` limiter (`FEAT_OVR_PLM = 0xfffffb8f`, L3 write-only), but has no known SEC2 Falcon access path (`0xbadf5720`), so no unlock mechanism currently exists.
- **GTX 16xx (`TU116`/`TU117`):** Excluded because these GPUs have no Tensor Cores and fail Windows `nvlddmkm` `RmInitAdapter` with **Error Code 43** even after successful pre-boot register writes.
- **USB4 / Thunderbolt eGPUs (e.g., `ASM2464PD`):** Built for internal PCIe slots; tunneled eGPUs risk pre-`ExitBootServices` `ConnectController` / ACPI power-chain hangs (`_PR0`/D3Cold) and OS Connection Manager tunnel resets (`Usb4DeviceRouter` / Linux `thunderbolt`).
- **Laptop power settings (#115).** The switch saves and sets `RMDisableRtd3=1` and `EnableRuntimePowerManagement=0` on each NVIDIA display adapter. It checks the parent PCIe root ports on laptops and applies `ASPM=0` for AC power on the active plan. The app checks again when it regains focus and every 15 seconds on the visible start page while protection is active or partial. An OEM plan change can trigger a warning. Reapply the switch for that plan. Turning it off restores saved values that are still in effect.
- **No log for this boot (E12).** If `DriverOrder` has an entry, check **BIOS → Boot → Fast Boot / Ultra Fast → Disabled** on any board, even when Windows sees no sign of Fast Boot. A missing log alone does not establish whether the unlock worked.
- **Video check (refs #121).** Automatic setup can continue when no screen belongs to the NVIDIA card, another GPU shows the picture, and there is no legacy BIOS and no VGA memory or I/O decoding on the target. An inconclusive check still stops setup, and the log names every screen (refs #144). If the firmware shows no supported card at all, setup stops too, and the log says `no supported GPU found`. Save the log. Setup rechecks every card after the countdown. Only a single target can use this exception. An Acer Nitro AN515-58 (#144) and an AN515-45 (#135) are confirmed. On a Lenovo 82S9 (#121) the setup and the unlock at startup work with `v3.1.1`, but Windows puts the card back to stock speed. The test on the Lenovo 82JU in `Dynamic` mode is pending.
- **Updates (#117).** For an update the older version rests for exactly one start, so the new one has the screen to itself. If you cancel with Esc, the card runs without the unlock until the next restart. If the older version cannot rest, or if the last try froze, the menu uses the simple English text of the BIOS. The Z790 test is pending.
- On **Lenovo Legion** notebooks, a post-FLR boot-logo freeze with fans at max while CapsLock / `Ctrl+Alt+Del` / power button still respond indicates an EC/FLR soft lockup rather than a hard hang.
- **Custom-PCB Mobile ReBAR & Windows `bcdedit` Notes:** On `GA106M` (`0x2520` / `0x2560`) mobile dies mounted on custom desktop PCBs, `2 GiB` / `16 GiB` ReBAR can boot normally while `32 GiB` hangs before OS kernel initialization. In Windows Boot Manager, never register `BOOTX64.EFI` via `bcdedit /application BOOTAPP` (`Subsystem = 10` `EFI_APPLICATION`, triggers `0xc000007b` vs. `Subsystem = 16`); use UEFI Boot Order or Stickless `[I]`.
- **MSI Z390 / Z790 & DXE Diagnostics:** See [docs/OPERATIONS_AND_PERSISTENCE.md](OPERATIONS_AND_PERSISTENCE.md#dxe-dispatch-diagnostics-issue-27) (includes the hardware-verified internal-ESP UEFI Shell `startup.nsh` workaround when firmware skips `DriverOrder`).

</details>

<details>
<summary><b>Community-Verified Hardware &amp; Live Benchmarks</b></summary>
<br>

| Verified GPU | Architecture | Platform | Measured Throughput | Reference |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 2060 (`10DE:1F08`)** | Turing (TU106) | ASUS TUF GAMING X570-PLUS Wi-Fi (`5950X`, `v2.3.4` + GSP Mode, `172 W`, `[U]` & `[I]`) | **40.01 TFLOPS FP16** (`+51.6%` vs. `26.4` baseline, `FMLA32 40.42`, `FP32 6.25`) | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |
| **RTX 2060 (`10DE:1E89`)** | Turing (TU104) | Gigabyte Z490 VISION D (BIOS `F21`, `v3.1.0` stickless, Windows 11 Pro `26H2 (26300)`, driver `621.47`, Secure Boot OFF) | **31 TFLOPS** (no stock baseline reported) | [@mven45-oss in #183](https://github.com/BrightRaider/universal-gpu-unlock/discussions/183) |
| **RTX 2060 (`10DE:1F08`)** | Turing (TU106) | MSI MEG Z490 ACE (`v3.1.1` from a USB stick, Windows 11, driver `610.88`, `ReBAR OFF`, GSP setting on; app and GPU-Z screenshot, no log) | **29 TFLOPS** (no stock baseline reported) | [@Kazanyan1999 in #193](https://github.com/BrightRaider/universal-gpu-unlock/discussions/193) |
| **RTX 2060 SUPER** | Turing (TU106) | ASRock H510M-HDV/M.2 SE (no version/USB/driver/S3/log reported; post body empty) | **33 TFLOPS** (no stock baseline reported) | [@fchallenges25-glitch in #169](https://github.com/BrightRaider/universal-gpu-unlock/discussions/169) |
| **RTX 2070 SUPER (`10DE:1E84`)** | Turing (TU104) | BIOSTAR Group H310MHP 3.0 (BIOS `5.13`, `Windows 11 Pro 26H2` `26300`, driver `621.47`, Secure Boot OFF, stickless / no USB, no log found) | **47 TFLOPS** (no stock baseline reported) | [@daoudeddy in #62](https://github.com/BrightRaider/universal-gpu-unlock/discussions/62) |
| **RTX 2080 SUPER (`10DE:1E81`)** | Turing (TU104) | ASUS PRIME Z390-P (BIOS `2606`, Windows 10 Education `22H2 (19045)`, driver `591.86`, Secure Boot OFF, stickless, version not found, no log) | **52 TFLOPS** (no stock baseline reported) | [@XiaoCe1 in #112](https://github.com/BrightRaider/universal-gpu-unlock/discussions/112) |
| **RTX 2080** | Turing | Gigabyte X470 AORUS ULTRA GAMING-CF (no version/PCI ID/S3/baseline details reported) | **51 TFLOPS** (no stock baseline reported) | [@domainateurope-ux in #103](https://github.com/BrightRaider/universal-gpu-unlock/discussions/103) |
| **RTX 2080 Ti 11GB (`10DE:1E04`)** | Turing (TU102) | Pure UEFI (`v2.1.5+` + GSP Mode) | **84.82–96.0 TFLOPS FP16** (`FMLA32 81.28`, `6.73x` over FP32, SDXL `42s -> 33s`) | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **2x RTX 2080 Ti 22GB (`10DE:1E07`, modded)** | Turing (TU102) | HP Z6 G4 (no iGPU, `250 W`, both slot orders, NVLink ON `25.781 GB/s`, `p2p: true`) | **73.67–80.45 TFLOPS FP16** per card (`75.80` / `80.30` w/ NVLink) | [@Solismuchengxue in #49](https://github.com/BrightRaider/universal-gpu-unlock/issues/49) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | Ampere (GA107) | ASUS TUF A15 (`R5 7535HS`, Hybrid, `ReBAR 4GB`, `-lgc 405–1785`) | **26.65–26.81 TFLOPS BF16** (`+72.6%` vs. `15.44`), **12.27 TFLOPS TF32** (`+58.9%` vs. `7.72`), `14.99 FP16` | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | Ampere (GA107) | ASUS FA506NF (`v3.0.2`, stickless / `AdaUnlockDxe.efi`, Hybrid, `ReBAR 4096 MiB`, `S0ix` / Hibernate ON) | **25.46 TFLOPS BF16**, **11.4 TFLOPS TF32**, `13.8 FP16` (`12.4 -> 13.8`, `+11.1%`), `19 TFLOPS` built-in (`FMLA32/16: 0.98x`, `3.38x`) | [@SayaAEP in #77](https://github.com/BrightRaider/universal-gpu-unlock/discussions/77) |
| **Palit RTX 3060 12GB** | Ampere (GA106 LHR) | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS FP16** (`~45%` ComfyUI speedup) | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **Gigabyte RTX 3060 12GB (`10DE:2504`)** | Ampere (GA106) | Gigabyte B760M D2H (`ReBAR 16GB`) | **47.0 TFLOPS FP16** (`24.2 -> 47.0`, `+94.2%`, USB & Stickless `[I]`) | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **RTX 3060 (`10DE:2504`)** | Ampere (GA106) | ASUS ROG STRIX X570-E GAMING (BIOS `5031`, `v3.0.2`, Windows 10 Pro `22H2 (19045)`, driver `621.14`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, stickless / `GPU_UNLOCK`, Plan C S3 armed) | **40 TFLOPS** (no stock baseline reported; `RUN0001.TXT` verified, `PLM=OPEN`, `SS0=8/8`, S3 wake untested) | [@rgbiernat in #88](https://github.com/BrightRaider/universal-gpu-unlock/discussions/88) |
| **RTX 3060 12GB (`10DE:2504`)** | Ampere (GA106) | Gigabyte Z490 VISION G (BIOS `F24a`, `v3.0.1`, Windows 11 Pro `26H2`, driver `621.47`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, stickless / `GPU_UNLOCK`, Plan C S3 armed) | **39 TFLOPS** (S3 wake untested) | [@txrxspeed in #72](https://github.com/BrightRaider/universal-gpu-unlock/discussions/72) |
| **RTX 3060 (`10DE:2487`)** | Ampere (GA104) | ASUS TUF GAMING B550M-PLUS (WI-FI) (BIOS `3631`, `v3.1.1` stickless, Windows 10 Pro `22H2 (19045)`, driver `621.24`, Secure Boot OFF, `ReBAR OFF`, `RUN0001.TXT`; Plan C S3 armed, wake untested) | **39 TFLOPS** (`25 -> 39`, `+56.0%`) | [@maicolstaip in #184](https://github.com/BrightRaider/universal-gpu-unlock/discussions/184) |
| **RTX 3060 12GB** | Ampere (GA106) | ASRock B450M-HDV R4.0 (no version, S3, or log reported) | **38 TFLOPS** (no baseline reported) | [@minhtuannhn in #74](https://github.com/BrightRaider/universal-gpu-unlock/discussions/74) |
| **2x RTX 3060 (`10DE:2504`)** | Ampere (GA106) | ASUS ProArt Z690-CREATOR WIFI (BIOS `4701`, `v3.1.1` stickless, `AUTOINST.FLG` same-boot install + unlock, Windows 11 Pro `26H2 (26300)`, driver `621.47`, Secure Boot OFF, `ReBAR 16384 MiB`, chained Multi-GPU S3, `RUN0009.TXT`, wake untested) | **41 + 42 TFLOPS** (no stock baseline reported) | [@kgalilio in #189](https://github.com/BrightRaider/universal-gpu-unlock/discussions/189) |
| **RTX 3050** | Ampere (GA106/GA107) | MSI A520M-A PRO (no version, S3, or log reported) | **20 TFLOPS** (`11 -> 20`, `+81.8%`; first verified desktop RTX 3050 in this repo) | [@djengineerllc in #73](https://github.com/BrightRaider/universal-gpu-unlock/discussions/73) |
| **RTX 3050 (`10DE:2584`)** | Ampere (GA107) | MSI PRO A620M-E (`MS-7E28`, BIOS `1.K5`, `v3.0.2`, Windows 11 Pro `26H1 (28000)`, driver `621.47`, Pure UEFI, `ReBAR 8192 MB`, Secure Boot OFF, stickless / `GPU_UNLOCK`, Plan C S3 armed despite missing `EFI_ACPI_S3_SAVE_PROTOCOL`, wake untested) | **21 TFLOPS** (`14 -> 21`, `+50.0%`; `RUN0001.TXT` verified, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, `flrs=1`) | [@gprattza-a11y in #108](https://github.com/BrightRaider/universal-gpu-unlock/discussions/108) |
| **RTX 3050 (`10DE:2507`)** | Ampere (GA106) | ASUS H110M-PLUS (BIOS `4205`, `v3.0.2`, Windows 10 Pro `22H2`, driver `621.47`, Pure UEFI, `ReBAR N/A`, `BAR1=256 MB`, Secure Boot OFF, stickless / `GPU_UNLOCK`, Plan C S3 armed) | **29 TFLOPS** (`18 -> 29`, `+61.1%`; `RUN0003.TXT` verified, `PLM=OPEN`, `SS0=8/8`, S3 wake untested) | [@chokius-hub in #84](https://github.com/BrightRaider/universal-gpu-unlock/discussions/84) |
| **RTX 3060 Laptop GPU** | Ampere (GA106) | ASUS ROG G513QM (version/USB/driver/S3 not reported) | **26 -> 40 TFLOPS** (`+53.8%`) | [@KopyKat82 in #137](https://github.com/BrightRaider/universal-gpu-unlock/discussions/137) |
| **RTX 3060 Laptop GPU (`10DE:2520`)** | Ampere (GA106) | ASUS FA507RM (BIOS `FA507RM.315`, `v3.1.1` stickless, Windows 11 Pro `26H2 (26300)`, driver `621.47`, **Secure Boot ON**, `ReBAR 8192 MiB`, `RUN0004.TXT`; Plan C S3 armed, wake untested) | **40 TFLOPS** (`26 -> 40`, `+53.8%`) | [@ernesto707 in #188](https://github.com/BrightRaider/universal-gpu-unlock/discussions/188) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | Ampere (GA107) | MSI Katana GF76 11UD / MS-17L2 (`subsys 1462:12EB`, BIOS `E17L2IMS.319`, `i7-11800H`, `v3.0.4` stickless, Windows 11 Home `26H2 (26300)`, driver `621.47`, Secure Boot OFF, muxless Hybrid/iGPU GOP, `RUN0003.TXT`, `EnableRuntimePowerManagement=0`, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, `flrs=1`) | **25 TFLOPS** (`15.5 -> 25`, **+61.3%**) | [@Starlineitor400 in #115](https://github.com/BrightRaider/universal-gpu-unlock/issues/115) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | Ampere (GA107) | Acer Nitro AN515-58 / ADL Jimny_ADH (BIOS `V2.21`, `v3.1.1-test.1` stickless, Windows 11 Home `25H2 (26200)`, driver `621.40`, Secure Boot OFF, muxless Hybrid/iGPU GOP, `RUN0001.TXT`, false CSM alarm of `v3.1.0` fixed, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, `flrs=1`) | **26 TFLOPS** (no stock baseline reported) | [@seson0 in #144](https://github.com/BrightRaider/universal-gpu-unlock/issues/144) |
| **RTX 3050 Ti Laptop GPU** | Ampere (GA107) | Dell 07KT7V (no version/USB/driver/S3/log reported) | **25 TFLOPS** (`16 -> 25`, `+56.3%`) | [@hoangnc in #157](https://github.com/BrightRaider/universal-gpu-unlock/discussions/157) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | MSI PRO Z790-A WIFI DDR4 (`i5-14600KF`) | **61.23 TFLOPS FP16 (`+104.4%`) / 61.97 TFLOPS BF16** (`60.19 BF16` @ `74%` load) | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | VeraCrypt `1.25.9` UEFI + Dual-GPU (`GTX 1660 SUPER` skipped, `ReBAR 8GB`, `S3`) | **60.95 TFLOPS FP16 / 69.34 TFLOPS BF16** (`S3 ARMED`) | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte Eagle RTX 3060 Ti** | Ampere (GA104) | ASUS ROG STRIX Z490-H GAMING (version/USB/driver/S3 not reported) | **33 -> 53 TFLOPS** (`+60.6%`) | [@rroset in #136](https://github.com/BrightRaider/universal-gpu-unlock/discussions/136) |
| **RTX 3060 Ti** | Ampere (GA104) | ASUS ROG CROSSHAIR VII HERO (`v3.1.0` USB, screenshot; no PCI ID/S3/log reported) | **59 TFLOPS** (`37 -> 59`, `+59.5%`; Fooocus `1.81 -> 2.57–2.59 it/s`, `16 -> 11 s`) | [@villetpasanen-web in #179](https://github.com/BrightRaider/universal-gpu-unlock/discussions/179) |
| **RTX 3060 Ti 8GB** | Ampere (GA104) | HP 8A98 (USB, Windows 11 Pro `26H2`, Studio driver `621.47`, 64 GB RAM; version/S3/log not reported) | **53 TFLOPS** (`33 -> 53`, `+60.6%`) | [@wkelley70 in #178](https://github.com/BrightRaider/universal-gpu-unlock/discussions/178) |
| **RTX 3070 Ti (`10DE:2482`)** | Ampere (GA104) | ASUS PRIME B840M-A (BIOS `1670`, `v3.1.1` stickless, Windows 11 Pro `26H2 (26300)`, driver `621.47`, **Secure Boot ON**, `ReBAR 8192 MiB`, `RUN0004.TXT`; Plan C S3 armed, wake untested) | **70 TFLOPS** (`44 -> 70`, `+59.1%`) | [@ernesto707 in #187](https://github.com/BrightRaider/universal-gpu-unlock/discussions/187) |
| **RTX 3070 8GB (`10DE:2484`)** | Ampere (GA104) | ASUS TUF GAMING B550M-PLUS (`5600G` iGPU, `ReBAR 8GB`, `GPU_UNLOCK`, Fast Boot OFF) | **71.92 TFLOPS FP16 / 72.11 TFLOPS BF16** (`+94.6%` vs. `36.9`, `35.63 TF32`, `S3 ARMED`) | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **Gigabyte RTX 3070 OC 8GB** | Ampere (GA104) | MSI MPG B550 GAMING PLUS (no version, S3, or log details reported) | **65 TFLOPS** (no stock baseline reported) | [@Dennis50300 in #97](https://github.com/BrightRaider/universal-gpu-unlock/discussions/97) |
| **RTX 3070 (`10DE:2484`)** | Ampere (GA104) | MSI MAG X570 TOMAHAWK WIFI (`MS-7C84`, BIOS `1.K1`, `v3.0.4` -> `v3.1.0` stickless, `AUTOINST.FLG`, Windows 11 Pro for Workstations `26H2 (26300)`, driver `621.47`, **Secure Boot ON**, Pure UEFI, `ReBAR 8192 MiB`, `RUN0001.TXT`/`RUN0005.TXT`, Plan C S3 armed, wake untested) | **55–56 TFLOPS** (`56` on `v3.0.4`, `55` on `v3.1.0`; no stock baseline reported) | [@ChrSch84 in #114](https://github.com/BrightRaider/universal-gpu-unlock/discussions/114), [#180](https://github.com/BrightRaider/universal-gpu-unlock/discussions/180) |
| **RTX 3070 Ti Laptop GPU (`10DE:24A0`)** | Ampere (GA104) | MSI MS-1544 (`subsys 1462:1320`, BIOS `E1544IMS.208`, `v3.0.4` stickless, Windows 11 Pro `26H2 (26300)`, driver `591.74`, Pure UEFI, `ReBAR 8192 MiB`, `150 W`, Hybrid/iGPU GOP, `RUN0001.TXT`, `S0ix` FADT `0x23c4f5`) | **53 TFLOPS** (`35.6 -> 53`, **+48.9%**) | [@LaurentyuS in #110](https://github.com/BrightRaider/universal-gpu-unlock/issues/110) |
| **RTX 3070 Laptop GPU (`10DE:249D`)** | Ampere (GA104) | MECHREVO GM7TG7M (`i7-11800H`, `32 GB DDR4-3200`, `subsys 1D05:1147`, VBIOS `94.04.48.00.06`, BIOS `AMI N.1.07MRO06`, `v3.0.3` stickless, Windows 11 Pro `26H1 (28000.3784)`, driver `617.42`, `ReBAR 8192 MiB`, `125 W / 140 W`, `dGPU/MUX`, Secure Boot OFF, Fast Boot OFF, S3 untested) | **48 TFLOPS** (`28–31 -> 48`, no `RUN*.TXT` log reported) | [@phj233 in #107](https://github.com/BrightRaider/universal-gpu-unlock/discussions/107) |
| **RTX 3070 Laptop GPU (`10DE:24DD`)** | Ampere (GA104) | Lenovo Legion 5 15ACH6H (`82JU`, BIOS `GKCN65WW`, `v3.0.4` stickless, driver `621.47`, graphics mode `Discrete`, Secure Boot OFF, `RUN0003.TXT`, S3 not reported) | **48.5 TFLOPS** (`30.7 -> 48.5`, `+58.0%`, median of 7 runs; automatic setup of `v3.0.4` stopped in `Dynamic` mode) | [@HubertGT12 in #121](https://github.com/BrightRaider/universal-gpu-unlock/issues/121) |
| **Gainward RTX 3080 Phoenix 10GB** | Ampere (GA102) | ASRock A520M-HVS (`AM4`) | **106.05 TFLOPS FP16** (`54.76 -> 106.05`, `+93.7%`) | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 (`10DE:2206`)** | Ampere (GA102) | MSI MAG B550 TOMAHAWK MAX WIFI (`MS-7C91`, BIOS `2.C2`, `v3.0.4` stickless, **Windows Server 2022 Standard `21H2 (20348)`**, driver `616.92`, Pure UEFI, `ReBAR 16384 MB`, Secure Boot OFF, `RUN0001.TXT`, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, Plan C S3 armed, wake untested) | **100 TFLOPS** (first confirmed Windows Server 2022 run) | [@c1nc09 in #122](https://github.com/BrightRaider/universal-gpu-unlock/discussions/122) |
| **GT 710 + RTX 3080 (`10DE:2206`)** | Ampere (GA102) | ASRock Z390 Taichi Ultimate (BIOS `L4.34H`, `v3.0.1`, Windows 11 23H2, driver `621.47`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, `Driver0000` on `GPU_UNLOCK`, S3 armed) | **87 TFLOPS** (GT 710 ignored cleanly; S3 wake untested) | [@southern98 in #68](https://github.com/BrightRaider/universal-gpu-unlock/discussions/68) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Ampere (GA104) | Mobile UEFI (Hybrid, `ReBAR 16GB`, `155 W` TGP) | **73.72 TFLOPS FP16** (`7.00x` CUDA, `0%` pre-load; CLI `70.70` / `76.34` BF16) | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3080 Laptop GPU (`10DE:24DC`)** | Ampere (GA104) | Alienware m15 R6 (`v3.1.0` stickless, `AUTOINST.FLG` same-boot install + unlock, Windows 11 Home `25H2 (26200.10253)`, Studio driver `621.47 WHQL`, Hybrid Graphics OFF, `ReBAR 16384 MB`, Secure Boot OFF, `RUN0001.TXT`, Plan C S3 armed, wake untested) | **52 TFLOPS** (`32 -> 52`, **+62.5%**) | [@accountno4589 in #168](https://github.com/BrightRaider/universal-gpu-unlock/discussions/168) |
| **RTX 3080 Laptop GPU (`10DE:249C`)** | Ampere (GA104) | Acer Nitro AN515-45 (`CZ Scala_CAS`, BIOS `V1.14`, `v3.1.1-test.1`, Windows 10 IoT Enterprise LTSC 2021, driver `596.49`, Secure Boot OFF, no MUX) | **42 TFLOPS** (no stock baseline reported) | [@NhatHuyNguyen in #135](https://github.com/BrightRaider/universal-gpu-unlock/issues/135) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | ASUS PRIME Z690-A | **127.61 TFLOPS FP16** | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | MSI X570-A PRO | **119.0 TFLOPS** (`64.5 -> 119.0`, `+84.5%`) | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3080 Ti 12GB** | Ampere (GA102) | ASUS TUF GAMING Z490-PLUS (no version/S3/log details reported) | **65 -> 99 TFLOPS** (`+52.3%`, built-in; `98 TFLOPS` follow-up) · 14s clip `14 -> 11 min` (`~21%` faster / `1.27×`) | [@SteveReno in #66](https://github.com/BrightRaider/universal-gpu-unlock/discussions/66), [#79](https://github.com/BrightRaider/universal-gpu-unlock/discussions/79) |
| **RTX 3090 24GB** | Ampere (GA102) | MSI PRO Z790-P WIFI (`v3.1.0`, set up with a USB stick, runs without it) | **122.6 TFLOPS** (no stock baseline reported) | [@nmurphy101 in #130](https://github.com/BrightRaider/universal-gpu-unlock/discussions/130) |
| **RTX 3090 24GB** | Ampere (GA102) | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117.24 TFLOPS FP16** | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **RTX 3090 24GB** | Ampere (GA102) | ASUS TUF GAMING B850-PLUS WIFI (no version, S3, or log details reported) | **108 TFLOPS** (no stock baseline reported) | [@ninjadrummer88 in #91](https://github.com/BrightRaider/universal-gpu-unlock/discussions/91) |
| **MSI RTX 3090 GAMING X TRIO 24G** | Ampere (GA102) | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105.10 TFLOPS** | Community Verified |
| **Zotac RTX 3090 Trinity OC (`10DE:2204`)** | Ampere (GA102) | ASRock B650E Phantom Gaming WiFi (`v3.0.1` USB, Windows 11, driver `621.47`, Pure UEFI, `ReBAR OFF (256 MB)`, Plan C S3 armed despite missing `EFI_ACPI_S3_SAVE_PROTOCOL`) | **104.0 TFLOPS** (`96%`; `RUN0001/2/4` verified) | [@Richi4590 in #76](https://github.com/BrightRaider/universal-gpu-unlock/issues/76) |
| **RTX 3090 (`10DE:2204`)** | Ampere (GA102) | MSI MEG X399 CREATION (MS-7B92, BIOS `1.46`, `v3.0.4` stickless, Windows 11 Pro `26H2 (26300)`, driver `621.47`, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot ON, `RUN0001.TXT`, S3 not reported) | **104 TFLOPS** (no stock baseline reported) | [@liaoheping in #142](https://github.com/BrightRaider/universal-gpu-unlock/discussions/142) |
| **2x RTX 3090 (`10DE:2204`)** | Ampere (GA102) | MSI MPG X570 GAMING PRO CARBON WIFI (`MS-7B93`, BIOS `1.P0`, `v3.1.0` stickless, `AUTOINST.FLG` same-boot install + unlock, Windows 10 Pro `22H2 (19045)`, driver `581.15`, **Secure Boot ON**, `ReBAR OFF (256 MB)`, chained Multi-GPU S3 `0x9e000`+`0x9d000`, `RUN0001.TXT`, wake untested) | **107 + 103 TFLOPS** (no stock baseline reported) | [@berkayaltug in #164](https://github.com/BrightRaider/universal-gpu-unlock/discussions/164) |
| **EVGA RTX 3090 Ti 24GB** | Ampere (GA102-350) | ASUS PRIME Z490-P (`i7-10700`) | **132.4 TFLOPS FP16 / 136.6 TFLOPS BF16** (`+102%`) | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 Ti (`10DE:2203`)** | Ampere (GA102) | MSI MPG Z790 CARBON WIFI (`MS-7D89`, BIOS `1.90`, `v3.0.3`, Windows 11 Pro `26H2`, driver `621.40`, Secure Boot ON, no USB, `RUN0003.TXT`, S3 Plan C armed) | **124 TFLOPS** (stock not reported, S3 wake untested) | [@rezakhan74 in #131](https://github.com/BrightRaider/universal-gpu-unlock/discussions/131) |
| **Dual GPU: HP RTX 3090 (`280 W`) + EVGA 3060** | Ampere (GA102 + GA106) | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 TFLOPS BF16 (`3090`) / 49.6 TFLOPS BF16 (`3060`)** | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **CMP 90HX (`10DE:220D`*) + RTX 3060 12GB (`10DE:2487`)** | Ampere (GA102 + GA104) | HUANANZHI X99-QD4 rev.1.0 (BIOS `5.11`, **patched** `v2.6.0`/`v3.1.0` USB, *`0x220D` is in the official build from `v3.1.1` on, here with a local patch in `gpu_device_ids.h` + `multi_gpu.c`, Windows 11 Pro `25H2 (26200)`, driver `621.40`, Secure Boot OFF, `ReBAR N/A`, `CMP 30HX 0x2189` skipped, `RUN0001.TXT`) | **71.92 TFLOPS FP16** (`CMP 90HX`, `69.1` BF16, `34.6` TF32, `12.5` FP32, `5.74x`) / **37.92 TFLOPS FP16** (`3060`, `39.4` BF16, `18.8` TF32, `6.0` FP32, `6.28x`) — Dashboard `v2.6.0` screenshots; text also notes `33 TFLOPS` | [@Monolit1986 in #163](https://github.com/BrightRaider/universal-gpu-unlock/discussions/163) |
| **RTX 4060 8GB** | Ada (AD107) | Desktop (`v2.3.2`) | **+30%+** real-world speedup in ComfyUI & Topaz (8 GB VRAM bottleneck, no OOMs) | [@khladky in #46](https://github.com/BrightRaider/universal-gpu-unlock/discussions/46) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | ASRock B550M Pro4 (BIOS `P4.00`, `v3.0.1` log / `v3.0.2` update, Windows 11 Pro `26H2`, driver `621.24`, Pure UEFI, `ReBAR 8192 MiB`, Secure Boot ON with `AdaUnlock_SecureBoot.cer`, stickless / `GPU_UNLOCK`, Plan C S3 armed; `manage-bde -off` unblocked encrypted partition) | **48 TFLOPS** (`30 -> 48`, `+60.0%`; S3 wake untested) | [@NikosDi in #51](https://github.com/BrightRaider/universal-gpu-unlock/issues/51), [#80](https://github.com/BrightRaider/universal-gpu-unlock/discussions/80) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | MSI PRO B650M-P (`MS-7E27`, BIOS `1.J3`, `v3.0.1`, Windows 11 26H2, driver `621.40`, Pure UEFI, `ReBAR 8192 MiB`, Secure Boot OFF, stickless / `GPU_UNLOCK`) | **46 TFLOPS** (`29 -> 46`, `+58.6%`; S3 not armed in `RUN0002.TXT`) | [@Salim-Shadman in #64](https://github.com/BrightRaider/universal-gpu-unlock/discussions/64) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | Gigabyte Z790 GAMING X AX (BIOS `F18b`, `v3.0.1` -> `v3.0.2`, Windows 11 Pro Dev `29728`, driver `621.47`, Pure UEFI, `ReBAR OFF` -> `ReBAR ON`, Secure Boot OFF, stickless / `GPU_UNLOCK`, Plan C S3 armed despite missing `EFI_ACPI_S3_SAVE_PROTOCOL`) | **45 TFLOPS** (`28 -> 45` on `v3.0.1`; `29 -> 45` after enabling `ReBAR` + sleep/wake test on `v3.0.2`, `RUN0011.TXT`) | [@Numidiaware in #69](https://github.com/BrightRaider/universal-gpu-unlock/discussions/69) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | ASRock B760M PG Lightning/D4 (BIOS `12.02`, `v3.0.2`, Windows 11 Pro `26H2`, driver `621.47`, Secure Boot ON, stickless / `GPU_UNLOCK`, BIOS `Fast Boot` must be Disabled — `Ultra Fast Boot` caused `Alive() graph=0` / `SS0=0x0` race; Plan C S3 armed) | **~46 TFLOPS** (`~28 -> ~46`, `~+64%`; S3 wake untested) | [@Wormix48 in #78](https://github.com/BrightRaider/universal-gpu-unlock/issues/78) |
| **RTX 4070 12GB (`10DE:2786`) + RTX 2060 6GB (`10DE:1F08`)** | Ada (AD104) + Turing (TU106) | ASUS ROG Strix B550 (`5900X`, `v2.5.0`, mixed dual-GPU, `GPU_UNLOCK`, cold/warm boot OK) | **64.9 -> 88.6 TFLOPS** (`90.7` BF16, `+36.5%`) / **23.2–24.5 -> 37.8 TFLOPS** (`+54–63%`) | [@ECR-S in #47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4070** | Ada (AD104) | Gigabyte B650 EAGLE (no version/USB/driver/S3/log reported) | **91 TFLOPS** (no stock baseline reported) | [@danieldanutz64-afk in #194](https://github.com/BrightRaider/universal-gpu-unlock/discussions/194) |
| **RTX 4070 12GB** | Ada (AD104) | Not reported (no board, version, S3, or log) | **89 TFLOPS** (`58 -> 89`, `+53.4%`; Unsloth prompt reading felt faster) | [@FlyByPC in #71](https://github.com/BrightRaider/universal-gpu-unlock/discussions/71) |
| **RTX 4070 (`10DE:2786`)** | Ada (AD104) | Board not reported (`v3.0.4` stickless, Windows 10 Home `22H2 (19045)`, driver `616.64`, Secure Boot OFF, `RUN0002.TXT`, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, Plan C S3 armed despite missing `EFI_ACPI_S3_SAVE_PROTOCOL`, wake untested) | **84 TFLOPS** (no stock baseline reported) | [@cheburektop-spec in #123](https://github.com/BrightRaider/universal-gpu-unlock/discussions/123) |
| **RTX 4060 Ti 8GB (`10DE:2788`)** | Ada (AD104/AD106) | MSI B650 (`Pure UEFI`, `ReBAR 8192 MiB`, `PCIe Gen4 x8`) | **76.0 TFLOPS** (almost doubled per user; `0x2788` added after `v2.3.1`) | [@CangrejoDios in #35](https://github.com/BrightRaider/universal-gpu-unlock/issues/35) |
| **RTX 4060 Ti (`10DE:2803`)** | Ada (AD106) | Gigabyte Z790 EAGLE AX (BIOS `F9b`, `v3.0.2`, Windows 11 Pro `26H2 (26300)`, driver `621.47`, Pure UEFI, `ReBAR OFF (256 MB)`, Secure Boot OFF, stickless / `GPU_UNLOCK`, Plan C S3 armed) | **65 TFLOPS** (no stock baseline reported; `RUN0001.TXT` verified, `PLM=OPEN`, `SS0=8/8`, S3 wake untested) | [@Tinase-nau in #87](https://github.com/BrightRaider/universal-gpu-unlock/discussions/87) |
| **RTX 4060 Ti 16GB (`10DE:2803`)** | Ada (AD106) | MSI B450 GAMING PRO CARBON MAX WIFI (card: Gigabyte WINDFORCE OC, `MS-7B85`, BIOS `2.20`, `v3.1.0` USB, Windows 10 Enterprise `22H2 (19045)`, driver `610.74`, `ReBAR OFF (256 MB)`, Secure Boot OFF, `RUN0002.TXT`, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`) | **67 TFLOPS** (`44 -> 67`, **+52.3%**) | [@noob-guy-dev in #167](https://github.com/BrightRaider/universal-gpu-unlock/discussions/167) |
| **2x RTX 4060 Ti (`10DE:2803`)** | Ada (AD106) | Gigabyte Z490 AORUS ULTRA-GU (BIOS `F24c`, `v3.1.1` stickless, `AUTOINST.FLG` same-boot install + unlock, Windows 11 Pro `26H2 (26300)`, driver `621.24`, Secure Boot OFF, `ReBAR 16384 MiB`, chained Multi-GPU S3, `RUN0001.TXT`, wake untested, see [#177](https://github.com/BrightRaider/universal-gpu-unlock/issues/177)) | **68 + 68 TFLOPS** (`44 -> 68` each, `+54.5%`) | [@DanMike in #191](https://github.com/BrightRaider/universal-gpu-unlock/discussions/191) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | Ada (AD104) | HP 8C76 (BIOS `F.20`, `v3.0.2`, Windows 11 Pro `26H2 (26300)`, driver `621.01`, Pure UEFI, `ReBAR ON (16384 MB)`, Secure Boot OFF, stickless / `GPU_UNLOCK`, Plan C S3 armed; FADT advertises Modern Standby `S0ix` `0x20c4e5`) | **85 TFLOPS** (no stock baseline reported; `RUN0001.TXT` verified, `PLM=OPEN`, `SS0=8/8`) | [@HUrONzgz in #92](https://github.com/BrightRaider/universal-gpu-unlock/discussions/92) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | Ada (AD104) | ASUS GU605MZ (BIOS `GU605MZ.329`, `v3.1.1` stickless, Windows 11 Home SL `25H2 (26200)`, driver `621.47`, Secure Boot OFF, `ReBAR 16384 MiB`, graphics mode `Standard`, not `Ultimate`, `RUN0001.TXT`; Plan C S3 armed, wake untested) | **67 TFLOPS** (`44 -> 67`, `+52.3%`) | [@Sciberrasluke in #182](https://github.com/BrightRaider/universal-gpu-unlock/discussions/182) |
| **RTX 4090 Laptop GPU (`10DE:2717`)** | Ada (AD103) | ASUS GX650PY (BIOS `GX650PY.324`, `v3.1.0` stickless `AdaUnlockDxe.efi`, Windows 11 Pro `26H2 (26300)`, driver `621.47`, Secure Boot OFF, `Keep awake` ON: `RMDisableRtd3=1`, `EnableRuntimePowerManagement=0`, `root_port_d3cold_protected=true`, `AC ASPM=0`, non-identity IOVA converted, `S0ix` FADT `0x23c5b5`, `RUN0002.TXT`, `TRANSACTION OK`) | **96 TFLOPS** (`63 -> 96`, **+52.4%**; first real-hardware confirmation of `v3.1.0` `Keep awake and restart`, resolving `E11` in [#104](https://github.com/BrightRaider/universal-gpu-unlock/issues/104)) | [@drewburdick in #104](https://github.com/BrightRaider/universal-gpu-unlock/issues/104), [#152](https://github.com/BrightRaider/universal-gpu-unlock/discussions/152) |
| **RTX 4070 Laptop 8GB (`10DE:2860`)** | Ada (AD106) | ASUS G614JI (BIOS `G614JI.334`, `v3.0.2`, Windows 11 Home `26H2 (26300)`, driver `621.47`, Secure Boot OFF, stickless / `GPU_UNLOCK`, Plan C S3 armed; FADT advertises Modern Standby `S0ix` `0x23c4f5`) | **65.8–66.1 TFLOPS** (no stock baseline reported; `RUN0010.TXT` verified, `PLM=OPEN`, `SS0=8/8`; stale `E17` fixed in `v3.0.3`) | [@anoshwakade10-lab in #83](https://github.com/BrightRaider/universal-gpu-unlock/issues/83) |
| **RTX 4070 Laptop GPU (`10DE:2820`)** | Ada (AD106) | Dell 0PHRDD (BIOS `1.35.0`, `v3.0.4` stickless, Windows 11 Pro `26H2 (26300)`, driver `621.47`, Secure Boot OFF, Hybrid/iGPU GOP, `RUN0012.TXT` in [#111](https://github.com/BrightRaider/universal-gpu-unlock/issues/111), `S0ix` FADT `0x20c4f5`) | **31 TFLOPS** (`25 -> 31`, **+24.0%**; `v3.0.4` resolved `E11` fallback) | [@the-curve-MP in #113](https://github.com/BrightRaider/universal-gpu-unlock/discussions/113) |
| **RTX 4060 Laptop 8GB (`10DE:28A0`)** | Ada (AD107) | Monster Tulpar T5 v23.1.2 (InsydeH2O, `ReBAR 8GB`, `115 W` PL) | **53.93 TFLOPS FP16 / 51.0 TFLOPS BF16** (`6.56x` CUDA, `D3cold: PROTECTED`) | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB (`10DE:28E0`)** | Ada (AD107) | ASUS ROG Zephyrus G16 GU605MV (`MSHybrid`, `ReBAR 8GB`) | **53.79 TFLOPS FP16 (`+66.7%`) / 54.38 TFLOPS BF16 (`+68.8%`)** (vs. `32.27` / `32.21` baseline) | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **RTX 4050 Laptop GPU (`10DE:28E1`)** | Ada (AD107) | ASUS FA607NUQ (BIOS `FA607NUQ.300`, `v3.0.2`, Windows 11 Home Single Language `26H2 (26300)`, driver `621.47`, Secure Boot OFF after removing BitLocker-encrypted `GPU_UNLOCK`) | **41 TFLOPS** (no stock baseline or log reported) | [@SHroud727 in #94](https://github.com/BrightRaider/universal-gpu-unlock/issues/94), [#95](https://github.com/BrightRaider/universal-gpu-unlock/discussions/95) |
| **RTX 4050 Laptop GPU** | Ada (AD107) | RPL Sportage_RTH (app screenshot shows `Update to 3.0.3`, so `≤ v3.0.2`; no PCI ID, S3, or log reported) | **43 TFLOPS** (`21 -> 43`, `+104.8%`) | [@Matrixfinder007-debug in #106](https://github.com/BrightRaider/universal-gpu-unlock/discussions/106) |
| **RTX 3050 A Laptop GPU (`10DE:2822`)** | Ada (AD106M) | HP 8DCD (`subsys 8DCD103C`, BIOS `F.08`, `v3.1.0` stickless, Windows 11 Home Single Language `26H2 (26300)`, driver `621.47`, `30 W`, Secure Boot OFF, Hybrid/iGPU GOP, `RUN0001.TXT` in [#149](https://github.com/BrightRaider/universal-gpu-unlock/issues/149), `TRANSACTION OK`) | **21 TFLOPS** (`16.5 -> 21`, **+27.3%**; the start before fell back with `E11`, no log of the start with 21 TFLOPS) | [@saminathan2007 in #150](https://github.com/BrightRaider/universal-gpu-unlock/discussions/150) |
| **ZOTAC RTX 4080 Trinity OC** | Ada (AD103) | GIGABYTE X870 AORUS ELITE WIFI7 (`9800X3D`) | **174.29 TFLOPS FP16** | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4080 SUPER (`10DE:2702`)** | Ada (AD103) | ASUS ROG STRIX X670E-A GAMING WIFI (BIOS `4104`, `v3.0.4`, Windows 11 Pro `26H2 / 26320`, driver `621.47`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, `Driver0000` on `GPU_UNLOCK`, `RUN0001.TXT`, S3 Plan C armed) | **146 TFLOPS** (stock not reported, S3 wake untested) | [@tighearnain in #134](https://github.com/BrightRaider/universal-gpu-unlock/discussions/134) |
| **RTX 4080 SUPER (`10DE:2702`)** | Ada (AD103) | Gigabyte X870E AORUS ELITE WIFI7 (BIOS `F4a`, `v3.1.1`, Windows 11 Pro `26H2 / 26300`, driver `621.14`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, `Driver0000` on `GPU_UNLOCK`, `RUN0001.TXT`, S3 Plan C armed) | **95 -> 138 TFLOPS** (`+45.3%`, S3 wake untested) | [@ave-satanas in #195](https://github.com/BrightRaider/universal-gpu-unlock/discussions/195) |
| **RTX 4080 SUPER (`10DE:2702`)** | Ada (AD103) | MSI X370 GAMING PLUS (`MS-7A33`, BIOS `5.LA`, `v3.0.1`, Windows 11 25H2, driver `621.47`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot ON, `Driver0000` on `GPU_UNLOCK`, S3 armed) | **96 -> 137 TFLOPS** (`+42.7%`, S3 wake untested) | [@Traumlewis in #59](https://github.com/BrightRaider/universal-gpu-unlock/discussions/59) |
| **RTX 4070 Ti SUPER (`10DE:2705`)** | Ada (AD103) | ASUS TUF GAMING X670E-PLUS WIFI (BIOS `2613`, `v3.0.1`, Windows 11 Pro `26H2 (26300)`, driver `621.47`, Secure Boot ON, stickless / `DXE-DRIVER`, Plan C S3 armed) | **135 TFLOPS** (no stock baseline reported; `RUN0039.TXT` verified, `PLM=OPEN`, `SS0=8/8`, S3 wake untested) | [@cmbsolutions in #86](https://github.com/BrightRaider/universal-gpu-unlock/discussions/86) |
| **RTX 4070 SUPER (`10DE:2783`)** | Ada (AD104) | Gigabyte B550 AORUS MASTER (BIOS `F19a`, `v3.1.0` stickless `AdaUnlockDxe.efi`, Windows 11 Pro `26H2 (26300)`, driver `617.14`, Secure Boot OFF, `RUN0004.TXT`, `EFI_ACPI_S3_SAVE_PROTOCOL` found, Plan C S3 armed, wake untested) | **98 TFLOPS** (no stock baseline reported; first confirmed `RTX 4070 SUPER`) | [@tailland in #162](https://github.com/BrightRaider/universal-gpu-unlock/discussions/162) |
| **PNY RTX 4090 24GB** | Ada (AD102) | Gigabyte Z690 UD AC-Y1 (`i9-13900K`) | **255.0 TFLOPS** (`+59.4%`, `+15–25%` ComfyUI) | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **RTX 4090 24GB** | Ada (AD102) | MSI MPG X670E Carbon WIFI (`7800X3D iGPU`) | **255.0 TFLOPS FP16** (`165 -> 255`, `+54.5%`, Multi-Drive ESP, Headless & S3) | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) · [#14](https://github.com/BrightRaider/universal-gpu-unlock/issues/14) · [#25](https://github.com/BrightRaider/universal-gpu-unlock/issues/25) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | MSI MAG X870 TOMAHAWK WIFI (`MS-7E51`, BIOS `1.A24`, `Ryzen 7 9800X3D`, `v2.5.0`, Windows 11 Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, Secure Boot ON) | **274.8 TFLOPS** (no stock baseline reported; USB `[I]` fallback loop tracked in `#45`) | [@CrossssoveR in #44](https://github.com/BrightRaider/universal-gpu-unlock/discussions/44) |
| **RTX 4090 (`10DE:2684`)** | Ada (AD102) | ASUS ROG STRIX X870E-E GAMING WIFI (BIOS `2604`, `v3.1.0` stickless, Windows 11 Pro `26H2 (26300)`, driver `621.47`, `ReBAR 32768 MiB`, `600 W`, Secure Boot OFF, `#173` metadata; later boot hit `E12` in [#173](https://github.com/BrightRaider/universal-gpu-unlock/issues/173)) | **272.1 TFLOPS** (`170 -> 272`, `+60.0%`; `99%` of AI cores, Dashboard `RUN0006.TXT`) | [@kranktone in #172](https://github.com/BrightRaider/universal-gpu-unlock/discussions/172) |
| **ASUS ROG RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASRock Phantom Gaming X870E Nova WiFi (`Ryzen 9 9950X3D`, `v2.4.1`, Windows 11 Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, `600 W`, S3 untested) | **237.64–253.06 TFLOPS** (`140.57 -> 237.64 / 239.90 / 253.06`, `+80.02%` peak; conditions & FP32 varied between runs) | [@SugarFluff-WildHeart in #43](https://github.com/BrightRaider/universal-gpu-unlock/discussions/43) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASUS ROG MAXIMUS Z690 EXTREME (BIOS `4601`, `v3.0.2` USB, Windows 11 Pro `26H2`, driver `621.47`, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot OFF) | **244 TFLOPS** (no stock baseline reported; `RUN0002.TXT` verified) | [@BassBoost1981 in #81](https://github.com/BrightRaider/universal-gpu-unlock/discussions/81) |
| **RTX 4090** | Ada (AD102) | ASUS TUF GAMING B760M-PLUS II (no version/USB/driver/S3/log reported) | **245 TFLOPS** (no stock baseline reported) | [@NuoLanC in #161](https://github.com/BrightRaider/universal-gpu-unlock/discussions/161) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | Gigabyte Z790 AORUS ELITE AX (BIOS `FQb`, `v3.0.3` stickless `AdaUnlockDxe.efi`, Windows 11 Pro `26H2` `26300`, driver `621.47`, Secure Boot OFF, Plan C S3 armed despite missing `EFI_ACPI_S3_SAVE_PROTOCOL`, wake untested) | **240 TFLOPS** (no stock baseline reported; `RUN0002.TXT` verified) | [@eugendetti in #101](https://github.com/BrightRaider/universal-gpu-unlock/discussions/101) |
| **RTX 4090 24GB** | Ada (AD102) | MSI MPG X570 GAMING PLUS (no version/S3/baseline details reported) | **238 TFLOPS** (no stock baseline reported) | [@arirajs in #52](https://github.com/BrightRaider/universal-gpu-unlock/discussions/52) |
| **RTX 4090 24GB** | Ada (AD102) | ASUS ROG MAXIMUS Z790 HERO (no version, S3, or log details reported) | **237 TFLOPS** (no stock baseline reported) | [@leeso2021 in #128](https://github.com/BrightRaider/universal-gpu-unlock/discussions/128) |
| **RTX 4090 24GB** | Ada (AD102) | ASUS ROG STRIX B650E-F GAMING WIFI (no version/S3/baseline details reported) | **256 TFLOPS** (no stock baseline reported) | [@mikezips in #61](https://github.com/BrightRaider/universal-gpu-unlock/discussions/61) |
| **RTX 4090 24GB** | Ada (AD102) | ASUS ROG MAXIMUS Z790 DARK HERO (no version/S3/baseline details reported) | **259 TFLOPS** (no stock baseline reported) | [@gtaosama in #98](https://github.com/BrightRaider/universal-gpu-unlock/discussions/98) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASUS ProArt Z790-CREATOR WIFI (BIOS `3301`, `v3.0.3` USB `[U]`, Windows 11 IoT LTSC `24H2` `26100`, driver `621.47`, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot OFF, `RUN0002.TXT`, S3 not armed) | **252 TFLOPS** (no stock baseline reported) | [@kmoc in #100](https://github.com/BrightRaider/universal-gpu-unlock/discussions/100) |
| **RTX 4090 24GB** | Ada (AD102) | Hybrid iGPU / Multi-Display UEFI | Display handover & LoRA training speedup verified | [@gabrielfougeron in #5](https://github.com/BrightRaider/universal-gpu-unlock/issues/5) |
| **ASUS WS C621E SAGE Workstation** | Multi-Socket Xeon | ASPEED AST2500 BMC / IPMI | Multi-Console Isolation verified | [@andvalb in #2](https://github.com/BrightRaider/universal-gpu-unlock/issues/2) |

> [!NOTE]
> **Other Pre-`v2.1.5` Turing (`CMP 40HX` / `TU104-150`) Logs:** While **RTX 2060** is now verified on `v2.3.4` + GSP Mode ([Discussion #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38)), earlier `v1.8.x` reports on **CMP 40HX (`0x1F0B`, [#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18) / [#29](https://github.com/BrightRaider/universal-gpu-unlock/issues/29))** and **RTX 2060 `TU104-150` (`0x1E89`, [#20](https://github.com/BrightRaider/universal-gpu-unlock/issues/20))** only tested pre-`v2.1.5` UEFI discovery/boot and await `EnableGpuFirmware=1` re-benchmarking (see [#15](https://github.com/BrightRaider/universal-gpu-unlock/issues/15)). For the **CMP 40HX (`10DE:1F0B`)**, this repository provides only the compute unlock (`SS0`/`SS1`); for CMP-40HX-specific locks (RT cores, PCIe Gen3, display output), I point directly to [Cyridd/cmpunlocker](https://github.com/Cyridd/cmpunlocker).

> [!TIP]
> Measured with the speed test of this tool (before `v3.0.0`: `Check-GPU-Unlock.bat`) under Windows. The results so far come from PyTorch. Since `v3.0.0` the check also measures without Python. It does the same job, so its TFLOPS fit this table (compared on the RTX 4090 so far). Share new board/laptop results in Discussions or Issues!

</details>

---

## What It Brings on Your Card

Roughly: RTX 30 runs AI almost twice as fast, RTX 40 mostly 55 to 85% faster and RTX 20 about 50 to 65% faster. The owners measured this before and after on the same card, in TFLOPS (`FP16`):

| Card | Before | Unlocked | Gain | Source |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090** | 165.0 | **255.0** | **+55%** | [#8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **RTX 4080 SUPER** | 113.3 | **209.4** | **+85%** | gpu-unlock-ada #100 |
| **RTX 4080** | 100.5 | **185.5** | **+85%** | nv-uefi-unlocker #53 |
| **RTX 4070 Ti SUPER** | 87.8 | **158.6** | **+81%** | gpu-unlock-ada #163 |
| **RTX 4070 Ti** | 79.3 | **146.1** | **+84%** | gpu-unlock-ada #77 |
| **RTX 4070 SUPER** | 69.0 | **122.8** | **+78%** | gpu-unlock-ada #146 |
| **RTX 4070** | 64.9 | **88.6** | **+37%** | [#47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4060 Ti** | 45.6 | **77.4** | **+70%** | nv-uefi-unlocker #87 |
| **RTX 4060** | 30 | **48** | **+60%** | [#80](https://github.com/BrightRaider/universal-gpu-unlock/discussions/80) |
| **RTX 4060 Laptop** | 32.3 | **53.8** | **+67%** | [#39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **RTX 3090 Ti** | 65.6 | **132.4** | **+102%** | [#495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090** | 73.0 | **122.8** | **+68%** | KohakUnlock |
| **RTX 3080 Ti** | 64.5 | **119.0** | **+84%** | [#12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3080** | 54.8 | **106.1** | **+94%** | [#17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3070 Ti** | 33.7 | **72.0** | **+114%** | nv-uefi-unlocker #194 |
| **RTX 3070** | 36.9 | **71.9** | **+95%** | [#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **RTX 3060 Ti** | 30.0 | **61.2** | **+104%** | [#22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060** | 24.2 | **47.0** | **+94%** | [#24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **RTX 3050** | 18 | **29** | **+61%** | [#84](https://github.com/BrightRaider/universal-gpu-unlock/discussions/84) |
| **RTX 3050 Laptop** | 16.0 | **29.1** | **+82%** | nv-uefi-unlocker #188 |
| **RTX 2080 Ti** | 58.7 | **95.0** | **+62%** | nv-uefi-unlocker #125 |
| **RTX 2080 SUPER** | 46.0 | **68.0** | **+48%** | nv-uefi-unlocker #14 |
| **RTX 2070** | 36.0 | **60–63** | **+67–75%** | nv-uefi-unlocker |
| **RTX 2060** | 26.4 | **40.0** | **+52%** | [#38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

If the source is a project name, the card was unlocked with a different unlock. The tests differ a little, so compare the gain rather than the TFLOPS. In real programs the gain is usually smaller, for example about 45% in ComfyUI on the RTX 3060.

## Performance Benchmarks (RTX 4090)

| Workload / Format | Factory Stock | Unlocked UEFI | Measured Change |
| :--- | :--- | :--- | :--- |
| **FLUX.1-dev Sampling** | 1.20 it/s (25.0s) | **1.97 it/s (15.2s)** | **+64.2% faster** |
| **MiniMax-H3 Video DiT** | 15.20 s/it (304s) | **11.15 s/it (223s)** | **+36.3% faster** |
| **FP16 AI Matrix Math ($4096^2$)** | 132.1 TFLOPS | **208.9 TFLOPS** | **+58.1%** *(L2 cache sweet spot)* |
| **BF16 -> FP32 AI Matrix Math ($8192^2$)** | 149.3 TFLOPS | **167.4 TFLOPS** | **+12.1%** |
| **FP32 CUDA Shaders** | 51.3 TFLOPS | **48.7 TFLOPS** | **Stock parity** *(no gaming impact)* |
| **VRAM Copy Bandwidth** | 733.4 GB/s | **707.2 GB/s** | **Stock parity** |

- **Why AI Speeds Up (and Gaming Stays Untouched):** NVIDIA specifically throttles mixed-precision AI math (`FP16/BF16 -> FP32`) used by image/video generators and training, while regular gaming shaders (`FP32`) and VRAM speed stay at factory stock. *(Enabling `torch.backends.cudnn.benchmark = True` or ComfyUI autotuning often adds another **+15% to +35%**.)*
- **Better Efficiency (Clock Cap + Undervolt beats Power Limit):** Instead of just lowering the Watt limit, clicking **Balanced** or **Economical** in the **Dashboard** (`2450` / `2300 MHz` preset targets; snaps to nearest 15 MHz bin such as `2445` / `2295 MHz` on RTX 4090) caps the GPU's top boost clock — and pairing it with a mild **undervolt** (`~975 mV`) improves efficiency even further. In RTX 4090 MiniMax-H3 renders, **Balanced** finished **66s faster** than a `70%` power limit while **Economical** still ran **34.6s faster** and used less total energy — just click **For Games / Normal** before playing games. *(Full notes in [DOCUMENTATION.md](../DOCUMENTATION.md#1353-ada-rtx-4090-efficiency-sweetspot--clock-capping-vs-power-limiting).)*

<details>
<summary><b>RTX 4090 Efficiency Table: SM Clock Cap vs. Power Limit (MiniMax-H3, <code>~975 mV</code> UV + <code>+600 MHz</code> VRAM)</b></summary>
<br>

| Profile (`10.1s` / `242` Frames) | CLI / Dashboard Preset | Render Time | Avg Power | Energy / Video | vs. `450 W` Stock |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stock Power Limit (`100%`)** | `450 W` (`-pl 450`) | `6m 24s` (`384.38 s`) | `411.4 W` | `43.93 Wh` | Baseline |
| **Balanced (`2450 MHz` cap)** | `-lgc 210,2450` (*Balanced / `--sweetspot`*) | **`6m 36s`** (`396.35 s`) | `370.8 W` | **`40.89 Wh`** | **`+3.1%` time, `-6.9%` energy** (**`66s` faster** than `70%` PL) |
| **Economical (`2300 MHz` cap)** | `-lgc 210,2300` (*Economical / `--efficiency`*) | **`7m 08s`** (`427.89 s`) | `325.6 W` | **`38.74 Wh`** | **`+11.3%` time, `-11.8%` energy** (**`34.6s` faster & fewer Wh** than `70%` PL) |
| **`70%` Power Limit** | `315 W` (`-pl 315`) | `7m 42s` (`462.48 s`) | `307.0 W` | `39.44 Wh` | `+20.3%` time, `-10.2%` energy (clock oscillates under `SW Power Cap`) |

> [!TIP]
> Controlled `1184x896` MiniMax-H3 renders using a general **`~975 mV` V/F undervolt curve** and **`+600 MHz` VRAM offset** (`+600–700 MHz` improved sampling by `~3.5–4.5%`, whereas `>= +800 MHz` slowed runs down due to GDDR6X ECC). Reset with **For Games / Normal** (`nvidia-smi -rgc`) before gaming.

</details>

<details>
<summary><b>Technical Architecture &amp; Workload Scaling Notes</b></summary>

- **Register, `cuBLASLt` & `-lgc` Details:** `FUSE_SS_FMLA32` throttles `FMLA32` (`FP16/BF16 -> FP32`), whereas pure `FMLA16` (`FP16 -> FP16`) is unthrottled at stock (the speed test compares `FMLA32/FMLA16` directly; `cudnn.benchmark = True` bypasses conservative consumer `cuBLASLt` heuristics). Under the hood, **Balanced** (`--sweetspot`) / **Economical** (`--efficiency`) apply `nvidia-smi -lgc` (e.g. `210,2450` / `210,2300` on RTX 4090, optionally paired with `+600–700 MHz` VRAM) and **For Games / Normal** runs `-rgc`.

- **Why is the boost largest at $4096 \times 4096$ (+58.1%)?** AD102 has a **72 MB L2 cache**; a $4096^2$ FP16 tile stays inside L2 (>3.5 TB/s internal bandwidth, purely compute-bound), whereas $16384^2$ overflows to external GDDR6X VRAM. AI training and diffusion slice tensors into $1024$–$4096$ tiles right inside this sweet spot.
- **Why does quantized `Q4` LLM token decode barely change (~0–5%)?** Single-stream `Q4`/`Q4_K_M`/`MoE` decode and memory-bound video filters are bottlenecked by **VRAM bandwidth** (unchanged at stock). Compute-bound **BF16/FP16 training**, **ComfyUI / FLUX / Video DiT**, and **long-context LLM prefill** gain substantially.

</details>

---

## Safety & Anti-Cheat

- **RAM-only (0 VBIOS writes):** Nothing is ever permanently written to your GPU. Shutting down restores 100% factory stock, and a temporary boot flag (`ATTEMPT.FLG`) automatically reverts if a boot fails midway.
- **Official NVIDIA Drivers:** Uses unmodified Game Ready / Studio drivers. The Dashboard and CLI check background GPU load (`> 15%`) so running apps don't trigger false stock warnings.
- **Sleep, Hibernate & Laptop Helpers:** The switches of the program show Windows **S4 Hibernate** (`0 W` when asleep) in the Start menu, hide *Sleep* there, and keep the card awake (**Idle Guard**, also in the Dashboard), so that hybrid laptops do not reset the unlock while idle. The program shows each switch only on PCs where it helps. *(On laptops, leaving Idle Guard on prevents `D3cold` `0 W` power-off and uses more idle battery — switch it off in the Dashboard when running unplugged for maximum battery life.)*

### Secure Boot & Anti-Cheat

- **No Kernel Anti-Cheat (easiest):** Set **Secure Boot** to **Disabled** (or *Other OS*) in BIOS.
- **Keep Secure Boot On (Windows 11):** Append `AdaUnlock_SecureBoot.cer` (the program puts it on your PC or stick) under BIOS **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** and save (`F10`). If the BIOS asks about the factory keys first, choose **No**: **Yes** only loads the factory keys. If your BIOS has no key management, as on some laptops, the unlock only works with Secure Boot off. MOK keys do not help, because the PC starts my files directly. *(Always **append** — never delete Microsoft/OEM keys.)*
- **BitLocker auto-encryption & `E02` tip ([#53](https://github.com/BrightRaider/universal-gpu-unlock/issues/53)):** If Windows automatically encrypts the new `GPU_UNLOCK` partition while Secure Boot is on, click **Remove the unlock** in the program, run the setup again with **Secure Boot off** and turn it **back on afterwards** (with `AdaUnlock_SecureBoot.cer` in `db`). If a Windows Restart hits `E02`, try a **full shutdown + fresh power-on**.
- **Riot Vanguard (*Valorant* / *League of Legends*):** Keep Secure Boot on *(append `AdaUnlock_SecureBoot.cer` only if blocked)*, set up the unlock once and start Windows normally via **Windows Boot Manager**, without a USB stick. No driver patches, kernel hooks, or runtime memory injection. *(EAC, BattlEye, and Ricochet were not systematically tested.)*

<details>
<summary><b>Verified Vanguard, Sleep Internals &amp; Architecture Notes</b></summary>

- **S4 Hibernate & Third-Party `ReBarDxe` Warning:** Pure register-based S4 Hibernate (`0 W` suspended power draw) has worked on tested systems. However, combining third-party `ReBarDxe` overrides (`0x610`/`0xBC0`) with S4 Hibernation can trigger `Kernel-Power 41`. Idle Guard sets `SUB_PCIEXPRESS` `ASPM=0` on AC power, but writes `RMDisableRtd3=1` and `EnableRuntimePowerManagement=0` and mobile parent Root-Port `D3cold` suppression (`D3ColdSupported=0`, `D3ColdEnabled=0`, `PnPCapabilities=24`) globally in the Registry — so toggle it off via the Dashboard or the program when you want maximum battery runtime on the road.
- **S3 Sleep + Vanguard:** Tested with **Secure Boot enabled** (`Confirm-SecureBootUEFI: True`) and `vgk` / `vgtray` / Riot Client active across stickless reboots (**224.52 TFLOPS**) and ACPI S3 sleep/wake (**221.19 TFLOPS**). Reliable sleep persistence requires classic **ACPI S3** in BIOS; **Modern Standby (`S0ix`)** is not reliable, so restart after sleep (**S4 Hibernate** stays optional).
- **Fast Startup note:** If power loss triggers `0xC00000D4` and temporarily stops `vgk.sys`, run one normal Windows **Restart** (bypasses `hiberfil.sys`).
- **Deep-Dive:** [OPERATIONS_AND_PERSISTENCE.md](OPERATIONS_AND_PERSISTENCE.md) · [DOCUMENTATION.md](../DOCUMENTATION.md)

</details>

---

## Build, Tests & Documentation

Requires Visual Studio 2022 C++ Build Tools (x64); `src\Build-Gpu-Unlock-Cli.ps1` additionally requires Rust MSVC (`cargo`). All automated host tests mock UEFI firmware, storage, and `nvidia-smi`.

| Command | Purpose |
| :--- | :--- |
| `src\Build-Experimental-MSVC.ps1` / `src\Build-Dxe-Driver.ps1` | Builds `BOOTX64.EFI` and `AdaUnlockDxe.efi` (updates `bin\` when the signing key is present). |
| `src\Build-Gpu-Topology-Diagnostic.ps1` | Builds the read-only PCIe topology diagnostic EFI. |
| `src\Build-Gpu-Unlock-Cli.ps1` | Runs Rust tests in `src\win` and builds/stages `bin\gpu-unlock.exe` (`preflight`, `status`, `telemetry`, `power`, `speed`, `verify`, `logs`, `topology`, `install`, `uninstall`, `tweak`, `qr`) and `Universal-GPU-Unlock.exe` (the window). |
| `tests\Run-MsvcHostTests.ps1` | Runs all **15** MSVC host test suites (UEFI NVRAM, DXE, CSM, discovery, S3, BAR0 guard, Turing DMACTL/unlock). |
| `tests\Run-WindowsHostTests.ps1` | Runs PS5 mocks for partitions, USB sticks and undo, and native `gpu-unlock.exe` CLI regressions. |
| `python -m unittest discover -s tests -p "test_*.py" -v` | Runs cockpit and log-comparison unit tests (`-lgc`, `CARD_PROFILES`, S3 reapply, PLM, trilingual i18n, `compare_run_logs.py`). |
| `python tests\check_docs.py` | Checks the documents for dead local links, missing headings, and error numbers without an explanation. |

- **DXE Safety & Support Helpers (`v2.6.0`):** `AdaUnlockDxe.efi` supports persistent `\GPU-UNLOCK\DISABLE.FLG` bypass, one-shot `ESC` skip at DXE entry, and 3-strike `\GPU-UNLOCK\DXE_PEND.CNT` auto-disable. Pause and resume the automatic unlock in Windows with the switch **Unlock at every start** in the program or with `gpu-unlock.exe tweak auto-unlock pause|resume`, inspect everything read-only via `bin\gpu-unlock.exe status [--json]`, and diff two `RUN*.TXT` logs via `tools\compare_run_logs.py`.
- **Error Numbers (`v3.0.0`):** The boot menu, the check and the setup show `E01` to `E22` when something needs attention. The **[project page](https://brightraider.github.io/universal-gpu-unlock/#help)** explains each number.
- **Nothing Runs in the Background (`v3.0.0`):** After the setup, no program and no autostart entry of this tool stays in Windows. Open the program to see whether your card is unlocked. Only the re-apply after sleep adds a scheduled task, and only if you switch it on.
- **Documentation & Releases:** **[DOCUMENTATION.md](../DOCUMENTATION.md)** (full technical manual) · **[CHANGELOG.md](../CHANGELOG.md)** · **[ROADMAP.md](ROADMAP.md)** ([GitHub Releases](https://github.com/BrightRaider/universal-gpu-unlock/releases)) · CI workflow: `.github/workflows/gpu-topology-diagnostic.yml`.

<details>
<summary><b>Repository Structure</b></summary>

```text
├── bin/                         <- Signed BOOTX64.EFI, AdaUnlockDxe.efi, gpu-unlock.exe & co-located docs
├── assets/                      <- Ada (AD102), Ampere (GA102) & Turing (TU102) microcode payloads
├── src/                         <- C/ASM firmware, src\win\ Rust CLI crate, build & Build-Release-Zip.ps1 scripts
├── tests/                       <- Host C tests (mocked UEFI), PowerShell & Python unit tests
├── docs/                        <- Translations (README.zh-CN.md, README.de.md), whitepapers, archive & images/
├── Universal-GPU-Unlock.exe     <- The only file to open: setup, USB stick, speed, switches, log, removal
├── older/                       <- Boot files of v2.6.0, v2.5.0 and v2.4.1 for the way back
├── tools/                       <- Dashboard and diagnostic tools (Python)
├── AdaUnlock_SecureBoot.cer     <- Authenticode certificate for Secure Boot db enrollment
├── DOCUMENTATION.md             <- Full English technical documentation
└── CHANGELOG.md                 <- Complete release history (v1.5 - current)
```

</details>
