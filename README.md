<div align="center">

# Universal GPU Unlock

**English** | [简体中文](docs/README.zh-CN.md) | [Deutsch](docs/README.de.md) · [Project Page](https://brightraider.github.io/universal-gpu-unlock/)

Pre-boot UEFI Tensor Core unlocker for NVIDIA RTX 40 (Ada), RTX 30 (Ampere) & RTX 20 (Turing) GPUs.

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Safety](https://img.shields.io/badge/Safety-RAM--Only-success.svg)](#safety--anti-cheat)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

<p>
  Survives Windows Sleep (S3) · Auto-Boot Without USB · Secure Boot &amp; Vanguard Tested · PyTorch, CUDA &amp; WSL2
</p>

<a id="demo-video"></a>

https://github.com/user-attachments/assets/17642cb8-2654-4795-b643-10ac2d941006

</div>

---

I built Universal GPU Unlock as a PC gamer who runs local AI on the same machine. NVIDIA slows down AI matrix math (`FP16/BF16 -> FP32`) on GeForce cards and leaves gaming performance untouched. This tool brings back the full AI speed before Windows starts: **no VBIOS flashing**, **no USB stick needed**, **no permanent changes to the card**, and your games run exactly as before.

- **Survives Windows Sleep (S3, RTX 30/40):** As far as I know, this is the only unlock for Windows that does. It unlocks the card again while the PC wakes up. On my RTX 4090: `224.5 TFLOPS` after a start, `221.2 TFLOPS` after sleep.
- **Real AI Gains:** **FLUX.1-dev +64%** (`25.0s -> 15.2s`) and **MiniMax-H3 Video +36%** (`304s -> 223s`) on RTX 4090, **ComfyUI ~45% faster** on RTX 3060 ([#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)), **SDXL `42s -> 33s`** on RTX 2080 Ti ([#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)), and up to **`1,376.5 tok/s` LLM prefill** on RTX 3070 ([#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)).
- **Made for Windows:** The unlock runs before any operating system. One small program sets everything up and tests the speed. The **[Project Page](https://brightraider.github.io/universal-gpu-unlock/)** checks your card and guides you through the setup.

## 60-Second Quick Start

<details>
<summary><b>Preview: what it looks like (4 pictures)</b></summary>

<table>
  <tr>
    <td align="center" valign="top" width="50%"><b>1.</b> Click <b>Unlock my card</b><br><br><img src="docs/images/program.png" alt="The program before the unlock" /></td>
    <td align="center" valign="top" width="50%"><b>2.</b> Restart once<br><br><img src="docs/images/first-start.png" alt="The first restart, all four steps are green" /></td>
  </tr>
  <tr>
    <td align="center" valign="top" width="50%"><b>3.</b> Done<br><br><img src="docs/images/unlocked.png" alt="The program after the unlock, 149 to 245 TFLOPS" /></td>
    <td align="center" valign="top" width="50%">Only with a USB stick: the boot menu<br><br><img src="docs/images/uefi-boot-menu.png" alt="Preview: UEFI Boot Menu" /></td>
  </tr>
</table>

</details>

1. **Set up (`Universal-GPU-Unlock.exe`):** **[Download the program](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest/download/Universal-GPU-Unlock.exe)**, open it and click **Unlock my card**. It checks your PC, gets the files from GitHub and sets everything up. You do not need a USB stick:
   - **Restart once:** A black screen counts down 10 seconds and unlocks your card, then Windows starts. *(Keep the PC switched on until Windows is up.)* From then on, every start unlocks automatically.
   - **Rather with a USB stick?** Click **Prepare a USB stick** and go on with step 2. That is good for several PCs, or if you want to try it once first.
   - **PC without internet?** Get the **[ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)** on another PC, extract it and open the program in it.
2. **Only With a USB Stick: Boot & Unlock (`F8` / `F11` / `F12`):** Start from the USB drive and press a key. `[L]` switches the language, `[Space]` pauses:
   - `[U]` **Unlock Once:** Unlocked for this session, until you shut the PC down.
   - `[P]` **Unlock + Sleep:** Also stays unlocked after Windows Sleep *(RTX 30/40)*.
   - `[I]` **Auto-Unlock Without USB:** Installs a small boot driver. Every start unlocks automatically, and RTX 30/40 stay unlocked after sleep. Type `INSTALL` to confirm. *(The PC then restarts by itself. Keep it switched on until Windows is up.)*
   - `[R]` **Uninstall** *(type `REMOVE`)* / `[S]` **Boot Windows Normally**

3. **Verify & Tune in Windows:** Open the program again. It says if your card is unlocked, tests the speed and opens the Dashboard with Sleep status, Power Limit and Clock Caps.
   - *Python:* Only the Dashboard needs 64-bit Python (`3.10–3.13`). The speed test works without it.
   - **Compare speeds.** Choose **Test the speed** before setup and again after restarting. Each test takes three samples per card. The app compares stable results from the same test and identifies each GPU by its PCI bus.

> [!IMPORTANT]
> **First-Boot Checklist:**
> - **BIOS:** Set **CSM = Disabled** (Pure UEFI). This is required for a picture and a clean driver start. **Above 4G Decoding** + **Resizable BAR** are optional and add speed.
> - **Secure Boot:** Switch it off or [add my key](#secure-boot--anti-cheat). With BitLocker, keep your recovery key at hand.
> - **RTX 20:** The setup switches on the extra setting for these cards by itself. With a USB stick, switch it on in the program first. After sleep mode, restart the PC (Hibernate is available as an optional Start menu switch).

---

## Supported Hardware

| Generation | Architecture | Supported Models | Windows Sleep (S3) |
| :--- | :--- | :--- | :--- |
| **RTX 40 Series** | **Ada Lovelace** | RTX 4090 / 4090D, RTX 4080 / SUPER, RTX 4070 Ti SUPER / Ti / SUPER / 4070, RTX 4060 Ti / 4060, RTX 4090–4050 Laptop | Yes, single & multi-GPU |
| **RTX 30 Series** | **Ampere** | RTX 3090 Ti / 3090, RTX 3080 Ti / 3080, RTX 3070 Ti / 3070, RTX 3060 Ti / 3060, RTX 3050, RTX 3080 Ti–2050 Laptop, CMP 90HX | Yes, single & multi-GPU |
| **RTX 20 Series** | **Turing** | RTX 2080 Ti, TITAN RTX, RTX 2080 / SUPER, RTX 2070 / SUPER, RTX 2060 / SUPER / Mobile, Quadro RTX, CMP 50HX / 40HX | Restart (Hibernate optional) |

- **Platforms & Multi-GPU:** Founders Edition and custom cards, Intel (`Z390`–`Z890`) & AMD (`AM4`/`AM5`), several GPUs in one PC, and headless setups with the display on the iGPU.
- **Not supported:** RTX 50 (Blackwell), GTX 16xx, and USB4 / Thunderbolt eGPUs. All PCI Device IDs and tips for laptops are in the [details](docs/DETAILS.md#supported-hardware).

<details>
<summary><b>Community-Verified Hardware &amp; Live Benchmarks</b></summary>
<br>

| Verified GPU | Platform | Measured Throughput | Gain | Reference |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090 24GB (`10DE:2684`)** | MSI MAG X870 TOMAHAWK WIFI (`9800X3D`, `v2.5.0`, Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, Secure Boot ON) | **274.8 TFLOPS** |  | [@CrossssoveR in #44](https://github.com/BrightRaider/universal-gpu-unlock/discussions/44) |
| **RTX 4090 (`10DE:2684`)** | ASUS ROG STRIX X870E-E GAMING WIFI (`v3.1.0`, `ReBAR 32768 MiB`, `600 W`, SB off, no USB, `#173` metadata) | 170 -> **272.1 TFLOPS** | **+60.0%** | [@kranktone in #172](https://github.com/BrightRaider/universal-gpu-unlock/discussions/172) |
| **RTX 4090 24GB** | ASUS ROG MAXIMUS Z790 DARK HERO (details/version/S3 not reported) | **259 TFLOPS** |  | [@gtaosama in #98](https://github.com/BrightRaider/universal-gpu-unlock/discussions/98) |
| **RTX 4090 24GB** | ASUS ROG STRIX B650E-F GAMING WIFI (details/version/S3 not reported) | **256 TFLOPS** |  | [@mikezips in #61](https://github.com/BrightRaider/universal-gpu-unlock/discussions/61) |
| **RTX 4090 24GB** | MSI MPG X670E Carbon WIFI (`7800X3D`) | 165 -> **255.0 TFLOPS** | **+54.5%** | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **PNY RTX 4090 24GB** | Gigabyte Z690 UD AC (`i9-13900K`) | **255.0 TFLOPS** | **+59.4%** | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **ASUS ROG RTX 4090 24GB** | ASRock Phantom Gaming X870E Nova WiFi (`9950X3D`, `v2.4.1`, Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, `600 W`, S3 untested) | 140.57 -> **237.64–253.06 TFLOPS** | **+80.02%** Peak (conditions & FP32 varied) | [@SugarFluff-WildHeart in #43](https://github.com/BrightRaider/universal-gpu-unlock/discussions/43) |
| **RTX 4090 24GB (`10DE:2684`)** | ASUS ProArt Z790-CREATOR WIFI (`v3.0.3` USB, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot OFF, `RUN0002.TXT`) | **252 TFLOPS** |  | [@kmoc in #100](https://github.com/BrightRaider/universal-gpu-unlock/discussions/100) |
| **RTX 4090 24GB (`10DE:2684`)** | ASUS ROG MAXIMUS Z690 EXTREME (`v3.0.2` USB, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot OFF) | **244 TFLOPS** |  | [@BassBoost1981 in #81](https://github.com/BrightRaider/universal-gpu-unlock/discussions/81) |
| **RTX 4090** | ASUS TUF GAMING B760M-PLUS II (details/version/S3 not reported) | **245 TFLOPS** |  | [@NuoLanC in #161](https://github.com/BrightRaider/universal-gpu-unlock/discussions/161) |
| **RTX 4090 24GB (`10DE:2684`)** | Gigabyte Z790 AORUS ELITE AX (`v3.0.3`, Secure Boot OFF, no USB, `RUN0002.TXT`, S3 armed) | **240 TFLOPS** |  | [@eugendetti in #101](https://github.com/BrightRaider/universal-gpu-unlock/discussions/101) |
| **RTX 4090 24GB** | MSI MPG X570 GAMING PLUS (details/version/S3 not reported) | **238 TFLOPS** |  | [@arirajs in #52](https://github.com/BrightRaider/universal-gpu-unlock/discussions/52) |
| **RTX 4090 24GB** | ASUS ROG MAXIMUS Z790 HERO (details/version/S3 not reported) | **237 TFLOPS** |  | [@leeso2021 in #128](https://github.com/BrightRaider/universal-gpu-unlock/discussions/128) |
| **ZOTAC RTX 4080 Trinity OC** | Gigabyte X870 AORUS ELITE WIFI7 (`9800X3D`) | **174.29 TFLOPS** |  | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4080 SUPER (`10DE:2702`)** | ASUS ROG STRIX X670E-A GAMING WIFI (`v3.0.4`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, no USB, S3 armed) | **146 TFLOPS** |  | [@tighearnain in #134](https://github.com/BrightRaider/universal-gpu-unlock/discussions/134) |
| **RTX 4080 SUPER (`10DE:2702`)** | Gigabyte X870E AORUS ELITE WIFI7 (`v3.1.1`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, no USB, S3 armed) | 95 -> **138 TFLOPS** | **+45.3%** | [@ave-satanas in #195](https://github.com/BrightRaider/universal-gpu-unlock/discussions/195) |
| **RTX 4080 SUPER (`10DE:2702`)** | MSI X370 GAMING PLUS (`v3.0.1`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot ON, no USB, S3 armed) | 96 -> **137 TFLOPS** | **+42.7%** | [@Traumlewis in #59](https://github.com/BrightRaider/universal-gpu-unlock/discussions/59) |
| **RTX 4070 Ti SUPER (`10DE:2705`)** | ASUS TUF GAMING X670E-PLUS WIFI (`v3.0.1`, Secure Boot ON, no USB, `RUN0039.TXT`, S3 armed) | **135 TFLOPS** |  | [@cmbsolutions in #86](https://github.com/BrightRaider/universal-gpu-unlock/discussions/86) |
| **RTX 4070 SUPER (`10DE:2783`)** | Gigabyte B550 AORUS MASTER (`v3.1.0`, Win 11 `26H2`, driver `617.14`, SB off, no USB, `RUN0004.TXT`, S3 armed) | **98 TFLOPS** |  | [@tailland in #162](https://github.com/BrightRaider/universal-gpu-unlock/discussions/162) |
| **RTX 4070 12GB (`10DE:2786`) + RTX 2060 6GB (`10DE:1F08`)** | ASUS ROG Strix B550 (`5900X`, `v2.5.0`, mixed dual-GPU, `GPU_UNLOCK`, cold/warm boot OK) | **88.6** / **37.8 TFLOPS** (`90.7` BF16) | **+36.5%** / **+54–63%** | [@ECR-S in #47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4070** | Gigabyte B650 EAGLE (details/version/S3/log not reported) | **91 TFLOPS** |  | [@danieldanutz64-afk in #194](https://github.com/BrightRaider/universal-gpu-unlock/discussions/194) |
| **RTX 4070 12GB** | Details/board/version/S3 not reported | 58 -> **89 TFLOPS** | **+53.4%** | [@FlyByPC in #71](https://github.com/BrightRaider/universal-gpu-unlock/discussions/71) |
| **RTX 4070 (`10DE:2786`)** | Board not reported (`v3.0.4`, Win 10 `22H2`, SB off, no USB, `RUN0002.TXT`, S3 armed) | **84 TFLOPS** |  | [@cheburektop-spec in #123](https://github.com/BrightRaider/universal-gpu-unlock/discussions/123) |
| **RTX 4060 Ti 8GB (`10DE:2788`)** | MSI B650 (`Pure UEFI`, `ReBAR 8192 MiB`, `PCIe Gen4 x8`) | **76.0 TFLOPS** |  | [@CangrejoDios in #35](https://github.com/BrightRaider/universal-gpu-unlock/issues/35) |
| **RTX 4060 Ti (`10DE:2803`)** | Gigabyte Z790 EAGLE AX (`v3.0.2`, Pure UEFI, `ReBAR OFF`, Secure Boot OFF, no USB, `RUN0001.TXT`, S3 armed) | **65 TFLOPS** |  | [@Tinase-nau in #87](https://github.com/BrightRaider/universal-gpu-unlock/discussions/87) |
| **RTX 4060 Ti 16GB (`10DE:2803`)** | MSI B450 GAMING PRO CARBON MAX WIFI (`v3.1.0` USB, Win 10 `22H2`, driver `610.74`, `ReBAR OFF`, SB off, `RUN0002.TXT`) | 44 -> **67 TFLOPS** | **+52.3%** | [@noob-guy-dev in #167](https://github.com/BrightRaider/universal-gpu-unlock/discussions/167) |
| **2x RTX 4060 Ti (`10DE:2803`)** | Gigabyte Z490 AORUS ULTRA-GU (`v3.1.1`, SB off, `ReBAR 16384 MiB`, chained S3, no USB, `RUN0001.TXT`) | 44 + 44 -> **68 + 68 TFLOPS** | **+54.5%** | [@DanMike in #191](https://github.com/BrightRaider/universal-gpu-unlock/discussions/191) |
| **RTX 4060 8GB** | Desktop (`v2.3.2`) | ComfyUI & Topaz | **+30%+** | [@khladky in #46](https://github.com/BrightRaider/universal-gpu-unlock/discussions/46) |
| **RTX 4060 8GB (`10DE:2882`)** | ASRock B550M Pro4 (`v3.0.1`/`v3.0.2`, Pure UEFI, `ReBAR 8192 MiB`, Secure Boot ON, no USB, S3 armed) | 30 -> **48 TFLOPS** | **+60.0%** | [@NikosDi in #51](https://github.com/BrightRaider/universal-gpu-unlock/issues/51), [#80](https://github.com/BrightRaider/universal-gpu-unlock/discussions/80) |
| **RTX 4060 8GB (`10DE:2882`)** | MSI PRO B650M-P (`v3.0.1`, Pure UEFI, `ReBAR 8192 MiB`, Secure Boot OFF, no USB) | 29 -> **46 TFLOPS** | **+58.6%** | [@Salim-Shadman in #64](https://github.com/BrightRaider/universal-gpu-unlock/discussions/64) |
| **RTX 4060 8GB (`10DE:2882`)** | Gigabyte Z790 GAMING X AX (`v3.0.1`/`v3.0.2`, Pure UEFI, `ReBAR ON`, Secure Boot OFF, no USB, S3 wake OK) | 28–29 -> **45 TFLOPS** | **+55–61%** | [@Numidiaware in #69](https://github.com/BrightRaider/universal-gpu-unlock/discussions/69) |
| **RTX 4060 8GB (`10DE:2882`)** | ASRock B760M PG Lightning/D4 (`v3.0.2`, Secure Boot ON, no USB, BIOS `Fast Boot` OFF, S3 armed) | ~28 -> **~46 TFLOPS** | **~+64%** | [@Wormix48 in #78](https://github.com/BrightRaider/universal-gpu-unlock/issues/78) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | HP 8C76 (`v3.0.2`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, no USB, `RUN0001.TXT`, S3 armed / `S0ix` FADT) | **85 TFLOPS** |  | [@HUrONzgz in #92](https://github.com/BrightRaider/universal-gpu-unlock/discussions/92) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | ASUS GU605MZ (`v3.1.1`, SB off, `ReBAR 16384 MiB`, graphics mode `Standard`, not `Ultimate`, no USB, `RUN0001.TXT`) | 44 -> **67 TFLOPS** | **+52.3%** | [@Sciberrasluke in #182](https://github.com/BrightRaider/universal-gpu-unlock/discussions/182) |
| **RTX 4090 Laptop GPU (`10DE:2717`)** | ASUS GX650PY (`v3.1.0`, `Keep awake` ON, `EnableRuntimePowerManagement=0`, SB off, no USB, `RUN0002.TXT`) | 63 -> **96 TFLOPS** | **+52.4%** | [@drewburdick in #104](https://github.com/BrightRaider/universal-gpu-unlock/issues/104), [#152](https://github.com/BrightRaider/universal-gpu-unlock/discussions/152) |
| **RTX 4070 Laptop 8GB (`10DE:2860`)** | ASUS G614JI (`v3.0.2`, Secure Boot OFF, no USB, S3 armed / `S0ix` FADT) | **65.8–66.1 TFLOPS** |  | [@anoshwakade10-lab in #83](https://github.com/BrightRaider/universal-gpu-unlock/issues/83) |
| **RTX 4070 Laptop GPU (`10DE:2820`)** | Dell 0PHRDD (`v3.0.4`, SB off, Hybrid, no USB, `RUN0012.TXT` in `#111`) | 25 -> **31 TFLOPS** | **+24.0%** | [@the-curve-MP in #113](https://github.com/BrightRaider/universal-gpu-unlock/discussions/113) |
| **RTX 4060 Laptop 8GB** | Monster Tulpar T5 (`115 W`) | **53.93 TFLOPS** |  | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB** | ASUS ROG Zephyrus G16 | 32.27 -> **53.79 TFLOPS** | **+66.7%** | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **RTX 4050 Laptop GPU (`10DE:28E1`)** | ASUS FA607NUQ (`v3.0.2`, Secure Boot OFF after BitLocker fix) | **41 TFLOPS** |  | [@SHroud727 in #94](https://github.com/BrightRaider/universal-gpu-unlock/issues/94), [#95](https://github.com/BrightRaider/universal-gpu-unlock/discussions/95) |
| **RTX 4050 Laptop GPU** | RPL Sportage_RTH (`≤ v3.0.2` screenshot, no log/S3 reported) | 21 -> **43 TFLOPS** | **+104.8%** | [@Matrixfinder007-debug in #106](https://github.com/BrightRaider/universal-gpu-unlock/discussions/106) |
| **RTX 3050 A Laptop GPU (`10DE:2822`)** | HP 8DCD (`v3.1.0`, `30 W`, SB off, Hybrid, no USB, start log in `#149`) | 16.5 -> **21 TFLOPS** | **+27.3%** | [@saminathan2007 in #150](https://github.com/BrightRaider/universal-gpu-unlock/discussions/150) |
| **EVGA RTX 3090 Ti 24GB** | ASUS PRIME Z490-P (`i7-10700`) | 65.55 -> **132.4 TFLOPS** | **+102%** | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 Ti (`10DE:2203`)** | MSI MPG Z790 CARBON WIFI (`MS-7D89`, `v3.0.3`, Win 11 26H2, Secure Boot ON, no USB, S3 armed) | **124 TFLOPS** |  | [@rezakhan74 in #131](https://github.com/BrightRaider/universal-gpu-unlock/discussions/131) |
| **RTX 3090 24GB** | MSI PRO Z790-P WIFI (`v3.1.0`, set up with a USB stick, runs without it) | **122.6 TFLOPS** |  | [@nmurphy101 in #130](https://github.com/BrightRaider/universal-gpu-unlock/discussions/130) |
| **RTX 3090 24GB** | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117.24 TFLOPS** |  | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **RTX 3090 24GB** | ASUS TUF GAMING B850-PLUS WIFI (details/version/S3 not reported) | **108 TFLOPS** |  | [@ninjadrummer88 in #91](https://github.com/BrightRaider/universal-gpu-unlock/discussions/91) |
| **MSI RTX 3090 GAMING X TRIO** | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105.10 TFLOPS** |  | Community verified |
| **Zotac RTX 3090 Trinity OC (`10DE:2204`)** | ASRock B650E Phantom Gaming WiFi (`v3.0.1` USB, Pure UEFI, `ReBAR OFF`, S3 armed) | **104.0 TFLOPS** (`96%`) |  | [@Richi4590 in #76](https://github.com/BrightRaider/universal-gpu-unlock/issues/76) |
| **RTX 3090 (`10DE:2204`)** | MSI MEG X399 CREATION (`v3.0.4`, **SB on**, `ReBAR 32768 MiB`, no USB, `RUN0001.TXT`) | **104 TFLOPS** |  | [@liaoheping in #142](https://github.com/BrightRaider/universal-gpu-unlock/discussions/142) |
| **2x RTX 3090 (`10DE:2204`)** | MSI MPG X570 GAMING PRO CARBON WIFI (`v3.1.0`, **SB on**, same-boot `AUTOINST.FLG`, chained S3, no USB, `RUN0001.TXT`) | **107 + 103 TFLOPS** |  | [@berkayaltug in #164](https://github.com/BrightRaider/universal-gpu-unlock/discussions/164) |
| **EVGA RTX 3080 Ti 12GB** | ASUS PRIME Z690-A | **127.61 TFLOPS** |  | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | MSI X570-A PRO | 64.5 -> **119.0 TFLOPS** | **+84.5%** | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3080 Ti 12GB** | ASUS TUF GAMING Z490-PLUS (details/version/S3 not reported) | 65 -> **99 TFLOPS** (`14 -> 11 min` clip) | **+52.3%** (`~21%` faster) | [@SteveReno in #66](https://github.com/BrightRaider/universal-gpu-unlock/discussions/66), [#79](https://github.com/BrightRaider/universal-gpu-unlock/discussions/79) |
| **Gainward RTX 3080 Phoenix 10GB** | ASRock A520M-HVS | 54.76 -> **106.05 TFLOPS** | **+93.7%** | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 (`10DE:2206`)** | MSI MAG B550 TOMAHAWK MAX WIFI (`v3.0.4`, **Win Server 2022**, `ReBAR 16384 MB`, SB off, no USB, `RUN0001.TXT`, S3 armed) | **100 TFLOPS** |  | [@c1nc09 in #122](https://github.com/BrightRaider/universal-gpu-unlock/discussions/122) |
| **GT 710 + RTX 3080 (`10DE:2206`)** | ASRock Z390 Taichi Ultimate (`v3.0.1`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, no USB, S3 armed) | **87 TFLOPS** |  | [@southern98 in #68](https://github.com/BrightRaider/universal-gpu-unlock/discussions/68) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Mobile UEFI (Hybrid, `155 W` TGP) | **73.72 TFLOPS** (`7.00x` CUDA) |  | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3080 Laptop GPU (`10DE:24DC`)** | Alienware m15 R6 (`v3.1.0`, Hybrid OFF, `ReBAR 16384 MB`, SB off, no USB, `RUN0001.TXT`, S3 armed) | 32 -> **52 TFLOPS** | **+62.5%** | [@accountno4589 in #168](https://github.com/BrightRaider/universal-gpu-unlock/discussions/168) |
| **RTX 3080 Laptop GPU (`10DE:249C`)** | Acer Nitro AN515-45 (`CZ Scala_CAS`, `v3.1.1-test.1`, SB off, no MUX) | **42 TFLOPS** |  | [@NhatHuyNguyen in #135](https://github.com/BrightRaider/universal-gpu-unlock/issues/135) |
| **RTX 3070 Ti (`10DE:2482`)** | ASUS PRIME B840M-A (`v3.1.1`, **SB on**, `ReBAR 8192 MiB`, no USB, `RUN0004.TXT`) | 44 -> **70 TFLOPS** | **+59.1%** | [@ernesto707 in #187](https://github.com/BrightRaider/universal-gpu-unlock/discussions/187) |
| **RTX 3070 8GB** | ASUS TUF GAMING B550M-PLUS (`5600G`) | 36.9 -> **71.92 TFLOPS** | **+94.6%** | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **Gigabyte RTX 3070 OC 8GB** | MSI MPG B550 GAMING PLUS (details/version/S3 not reported) | **65 TFLOPS** |  | [@Dennis50300 in #97](https://github.com/BrightRaider/universal-gpu-unlock/discussions/97) |
| **RTX 3070 (`10DE:2484`)** | MSI MAG X570 TOMAHAWK WIFI (`v3.0.4`/`v3.1.0`, **SB on**, `ReBAR 8192 MiB`, no USB, `RUN0001.TXT`/`RUN0005.TXT`, S3 armed) | **55–56 TFLOPS** |  | [@ChrSch84 in #114](https://github.com/BrightRaider/universal-gpu-unlock/discussions/114), [#180](https://github.com/BrightRaider/universal-gpu-unlock/discussions/180) |
| **RTX 3070 Ti Laptop GPU (`10DE:24A0`)** | MSI MS-1544 (`v3.0.4`, `ReBAR 8192 MiB`, `150 W`, Hybrid, no USB, `RUN0001.TXT`) | 35.6 -> **53 TFLOPS** | **+48.9%** | [@LaurentyuS in #110](https://github.com/BrightRaider/universal-gpu-unlock/issues/110) |
| **RTX 3070 Laptop GPU (`10DE:249D`)** | MECHREVO GM7TG7M (`v3.0.3`, `i7-11800H`, `ReBAR 8192 MiB`, `dGPU/MUX`, SB off, no USB) | 28–31 -> **48 TFLOPS** |  | [@phj233 in #107](https://github.com/BrightRaider/universal-gpu-unlock/discussions/107) |
| **RTX 3070 Laptop GPU (`10DE:24DD`)** | Lenovo Legion 5 15ACH6H (`v3.0.4`, graphics mode `Discrete`, SB off, no USB, `RUN0003.TXT`) | 30.7 -> **48.5 TFLOPS** | **+58.0%** | [@HubertGT12 in #121](https://github.com/BrightRaider/universal-gpu-unlock/issues/121) |
| **RTX 3060 Ti 8GB** | MSI PRO Z790-A WIFI (`i5-14600KF`) | **61.23 TFLOPS** | **+104.4%** | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB** | VeraCrypt + GTX 1660 SUPER | **60.95 TFLOPS** |  | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte Eagle RTX 3060 Ti** | ASUS ROG STRIX Z490-H GAMING (version/USB/S3 not reported) | 33 -> **53 TFLOPS** | **+60.6%** | [@rroset in #136](https://github.com/BrightRaider/universal-gpu-unlock/discussions/136) |
| **RTX 3060 Ti** | ASUS ROG CROSSHAIR VII HERO (`v3.1.0` USB, screenshot; Fooocus `1.81 -> 2.57–2.59 it/s`) | 37 -> **59 TFLOPS** | **+59.5%** | [@villetpasanen-web in #179](https://github.com/BrightRaider/universal-gpu-unlock/discussions/179) |
| **RTX 3060 Ti 8GB** | HP 8A98 (USB, Win 11 `26H2`, driver `621.47`, version/S3/log not reported) | 33 -> **53 TFLOPS** | **+60.6%** | [@wkelley70 in #178](https://github.com/BrightRaider/universal-gpu-unlock/discussions/178) |
| **Gigabyte RTX 3060 12GB** | Gigabyte B760M D2H | 24.2 -> **47.0 TFLOPS** | **+94.2%** | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **Palit RTX 3060 12GB** | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS** | ComfyUI **~45%** | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **RTX 3060 (`10DE:2504`)** | ASUS ROG STRIX X570-E GAMING (`v3.0.2`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, no USB, `RUN0001.TXT`, S3 armed) | **40 TFLOPS** |  | [@rgbiernat in #88](https://github.com/BrightRaider/universal-gpu-unlock/discussions/88) |
| **RTX 3060 12GB (`10DE:2504`)** | Gigabyte Z490 VISION G (`v3.0.1`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot OFF, no USB, S3 armed) | **39 TFLOPS** |  | [@txrxspeed in #72](https://github.com/BrightRaider/universal-gpu-unlock/discussions/72) |
| **RTX 3060 (`10DE:2487`)** | ASUS TUF GAMING B550M-PLUS (WI-FI) (`v3.1.1`, SB off, `ReBAR OFF`, no USB, `RUN0001.TXT`) | 25 -> **39 TFLOPS** | **+56.0%** | [@maicolstaip in #184](https://github.com/BrightRaider/universal-gpu-unlock/discussions/184) |
| **RTX 3060 12GB** | ASRock B450M-HDV R4.0 (details/version/S3 not reported) | **38 TFLOPS** |  | [@minhtuannhn in #74](https://github.com/BrightRaider/universal-gpu-unlock/discussions/74) |
| **2x RTX 3060 (`10DE:2504`)** | ASUS ProArt Z690-CREATOR WIFI (`v3.1.1`, SB off, `ReBAR 16384 MiB`, chained S3, no USB, `RUN0009.TXT`) | **41 + 42 TFLOPS** |  | [@kgalilio in #189](https://github.com/BrightRaider/universal-gpu-unlock/discussions/189) |
| **RTX 3060 Laptop GPU** | ASUS G513QM (version/USB/S3 not reported) | 26 -> **40 TFLOPS** | **+53.8%** | [@KopyKat82 in #137](https://github.com/BrightRaider/universal-gpu-unlock/discussions/137) |
| **RTX 3060 Laptop GPU (`10DE:2520`)** | ASUS FA507RM (`v3.1.1`, **SB on**, `ReBAR 8192 MiB`, no USB, `RUN0004.TXT`) | 26 -> **40 TFLOPS** | **+53.8%** | [@ernesto707 in #188](https://github.com/BrightRaider/universal-gpu-unlock/discussions/188) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | MSI MS-17L2 (`v3.0.4`, muxless Hybrid, no USB, `RUN0003.TXT`, `EnableRuntimePowerManagement=0`) | 15.5 -> **25 TFLOPS** | **+61.3%** | [@Starlineitor400 in #115](https://github.com/BrightRaider/universal-gpu-unlock/issues/115) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | Acer Nitro AN515-58 (`v3.1.1-test.1`, muxless Hybrid, SB off, no USB, `RUN0001.TXT`) | **26 TFLOPS** |  | [@seson0 in #144](https://github.com/BrightRaider/universal-gpu-unlock/issues/144) |
| **RTX 3050 Ti Laptop GPU** | Dell 07KT7V (version/USB/S3/log not reported) | 16 -> **25 TFLOPS** | **+56.3%** | [@hoangnc in #157](https://github.com/BrightRaider/universal-gpu-unlock/discussions/157) |
| **RTX 3050** | MSI A520M-A PRO (details/version/S3 not reported) | 11 -> **20 TFLOPS** | **+81.8%** | [@djengineerllc in #73](https://github.com/BrightRaider/universal-gpu-unlock/discussions/73) |
| **RTX 3050 (`10DE:2584`)** | MSI PRO A620M-E (`v3.0.2`, `ReBAR 8192 MB`, SB off, no USB, `RUN0001.TXT`, S3 armed) | 14 -> **21 TFLOPS** | **+50.0%** | [@gprattza-a11y in #108](https://github.com/BrightRaider/universal-gpu-unlock/discussions/108) |
| **RTX 3050 (`10DE:2507`)** | ASUS H110M-PLUS (`v3.0.2`, Pure UEFI, `ReBAR N/A`, Secure Boot OFF, no USB, S3 armed) | 18 -> **29 TFLOPS** | **+61.1%** | [@chokius-hub in #84](https://github.com/BrightRaider/universal-gpu-unlock/discussions/84) |
| **RTX 3090 + RTX 3060** | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 + 49.6 TFLOPS BF16** |  | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **CMP 90HX (`10DE:220D`*) + RTX 3060 12GB (`10DE:2487`)** | HUANANZHI X99-QD4 (**patched** `v2.6.0`/`v3.1.0` USB, *without a patch from `v3.1.1` on, `CMP 30HX` skipped) | **71.92 + 37.92 TFLOPS FP16** | `5.74x` / `6.28x` CUDA | [@Monolit1986 in #163](https://github.com/BrightRaider/universal-gpu-unlock/discussions/163) |
| **RTX 2050 Laptop 4GB** | ASUS TUF A15 (`R5 7535HS`) | 15.44 -> **26.65 TFLOPS BF16** | **+72.6%** | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | ASUS FA506NF (`v3.0.2`, stickless, `ReBAR 4096 MiB`, `S0ix` / Hibernate) | **25.46 TFLOPS BF16** (`19` built-in) | `12.4 -> 13.8` FP16 (`+11.1%`) | [@SayaAEP in #77](https://github.com/BrightRaider/universal-gpu-unlock/discussions/77) |
| **RTX 2080 Ti 11GB** | GSP | **96.0 TFLOPS** | SDXL `42s -> 33s` | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **2x RTX 2080 Ti 22GB (modded)** | HP Z6 G4 (no iGPU, `250 W`, NVLink ON `25.781 GB/s`, `p2p: true`) | **73.67–80.45 TFLOPS** per card |  | [@Solismuchengxue in #49](https://github.com/BrightRaider/universal-gpu-unlock/issues/49) |
| **RTX 2080 SUPER (`10DE:1E81`)** | ASUS PRIME Z390-P (`Win 10 22H2`, driver `591.86`, SB off, no USB, no log) | **52 TFLOPS** |  | [@XiaoCe1 in #112](https://github.com/BrightRaider/universal-gpu-unlock/discussions/112) |
| **RTX 2080** | Gigabyte X470 AORUS ULTRA GAMING-CF (details/version/S3 not reported) | **51 TFLOPS** |  | [@domainateurope-ux in #103](https://github.com/BrightRaider/universal-gpu-unlock/discussions/103) |
| **RTX 2070 SUPER (`10DE:1E84`)** | BIOSTAR Group H310MHP 3.0 (`Win 11 26H2`, `621.47`, SB off, no USB, no log) | **47 TFLOPS** |  | [@daoudeddy in #62](https://github.com/BrightRaider/universal-gpu-unlock/discussions/62) |
| **RTX 2060 (`10DE:1F08`)** | ASUS TUF GAMING X570-PLUS (`5950X`, GSP, `172 W`) | 26.4 -> **40.01 TFLOPS** | **+51.6%** | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |
| **RTX 2060 (`10DE:1E89`)** | Gigabyte Z490 VISION D (`v3.1.0`, SB off, no USB) | **31 TFLOPS** |  | [@mven45-oss in #183](https://github.com/BrightRaider/universal-gpu-unlock/discussions/183) |
| **RTX 2060 (`10DE:1F08`)** | MSI MEG Z490 ACE (`v3.1.1`, Win 11, GSP, USB stick) | **29 TFLOPS** |  | [@Kazanyan1999 in #193](https://github.com/BrightRaider/universal-gpu-unlock/discussions/193) |
| **RTX 2060 SUPER** | ASRock H510M-HDV/M.2 SE (details/version/S3/log not reported) | **33 TFLOPS** |  | [@fchallenges25-glitch in #169](https://github.com/BrightRaider/universal-gpu-unlock/discussions/169) |

> [!TIP]
> Measured with the speed test of this tool in `FP16` unless noted. Share your own result in the [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) or [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues) and I will add it!

</details>

---

## Performance Benchmarks

How much faster AI runs after the unlock:

| Cards | Gain | Example |
| :--- | :--- | :--- |
| **RTX 40** | **mostly +55 to +85%** | RTX 4090: 165 -> **255 TFLOPS** |
| **RTX 30** | **almost twice as fast** | RTX 3070: 37 -> **72 TFLOPS** |
| **RTX 20** | **about +50 to +65%** | RTX 2060: 26 -> **40 TFLOPS** |

In real programs it is usually a bit less. Games run as fast as before. **[Values for 24 cards](docs/DETAILS.md#what-it-brings-on-your-card)**, including all results of my RTX 4090.

- **Save power:** For AI, click **Balanced** in the Dashboard. On my RTX 4090 it uses about 7% less energy and takes only 3% more time ([power & clock table](docs/DETAILS.md#performance-benchmarks-rtx-4090)). Before gaming, click **For Games / Normal**.

---

## Safety & Anti-Cheat

- **RAM-only (0 VBIOS writes):** Nothing is ever permanently written to your GPU. Shutting down restores 100% factory stock.
- **Boot protection:** If a start is interrupted, the next one skips unlock once. For automatic unlock (`[I]`), tap `ESC` at startup to skip once, let 3 incomplete starts auto-disable it, or pause it in Windows (switch **Unlock at every start** in the program). Run `bin\gpu-unlock.exe status` for a full read-only checklist.
- **Official NVIDIA Drivers:** Uses unmodified Game Ready / Studio drivers.
- **Laptop on battery.** Turn **Keep the card awake** off for longer battery life.

### Secure Boot & Anti-Cheat

- **Easiest:** Set **Secure Boot** to **Disabled** in the BIOS.
- **Keep Secure Boot On:** Append `AdaUnlock_SecureBoot.cer` under **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** and save (`F10`). Always **append**, so the Microsoft/OEM keys stay in place. The program puts the file on your PC or stick and shows you the way.
- **Riot Vanguard (*Valorant* / *League of Legends*):** Tested. Keep Secure Boot on, add my key, set up the unlock once and start Windows normally. *(EAC, BattlEye, and Ricochet were not systematically tested.)*

---

## Documentation & Help

- **Docs:** [Technical details](docs/DETAILS.md) · [Sleep & auto-boot](docs/OPERATIONS_AND_PERSISTENCE.md) · [Full manual](DOCUMENTATION.md) · [Changelog](CHANGELOG.md) · [Build it yourself](docs/DETAILS.md#build-tests--documentation)
- **Quick help:** [Black screen, stick, sleep mode](https://brightraider.github.io/universal-gpu-unlock/#help)
- **Questions?** Click **Save log** and then **Report the problem** in the program. It fills in the report on GitHub for you, you only paste the log and send it. Or [open an issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose) yourself. I will take a look.
- **Good to know:** This is my private project. You use it at your own risk.

---

## Acknowledgements

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pioneering research, cold-state analysis, and register architecture insights ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Linux `gpu-unlock` research and `cmp90hx-unlock` work.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Initial Windows WPF UI layout groundwork (superseded by the Python Cockpit and `gpu-unlock.exe`).
* **TOTORONG & JustAResearcher:** Early proof-of-concept Windows UEFI implementations.
* **Igor Wallossek (Igor'sLAB):** Technical analysis, power verification, and community discussion.
* I owe **[@Solismuchengxue](https://github.com/Solismuchengxue)** a special thank-you for the time, patience and care he put into the [Turing S3 investigation in #58](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58). Through repeated forced restarts on his HP Z6 G4 with two 22 GB RTX 2080 Ti cards and NVLink, he documented `RUN0004`–`RUN0018`. His exceptionally clear WinDbg analyses let me compare all nine crashes frame by frame.

---

## More Free Tools by BrightRaider

<a href="https://github.com/BrightRaider"><img src="docs/images/brightraider-logo.png" width="22" height="22" align="absmiddle" alt="BrightRaider logo"></a> **Built by [BrightRaider](https://github.com/BrightRaider)** — also check out my other free, open-source PC tools:
- **[BrightRaider](https://github.com/BrightRaider/BrightRaider)** — Single-EXE display, digital vibrance, gamma & FPS tool for PC gaming (VibranceGUI successor, no install).
- **[CoreCurve](https://github.com/BrightRaider/CoreCurve)** — Per-core AMD Ryzen Curve Optimizer tuning & stability testing GUI (great companion for Ryzen X3D systems).

---

## Support

If Universal GPU Unlock saved render time or sped up your AI workflows, feel free to buy me a coffee to support ongoing updates and hardware testing:

<a href='https://ko-fi.com/brightraider' target='_blank'><img height='36' style='border:0px;height:36px;' src='https://storage.ko-fi.com/cdn/kofi2.png?v=3' border='0' alt='Buy Me a Coffee at ko-fi.com' /></a>
