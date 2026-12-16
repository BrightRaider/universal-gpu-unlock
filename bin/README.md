<div align="center">

# Universal GPU Unlock

**English** | [简体中文](docs/README.zh-CN.md) | [Deutsch](docs/README.de.md) · [Project Page](https://brightraider.github.io/universal-gpu-unlock/)

Pre-boot UEFI Tensor Core unlocker for NVIDIA RTX 40 (Ada), RTX 30 (Ampere) & RTX 20 (Turing) GPUs.

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

<img src="docs/images/dashboard-v2.0.0.png" alt="Universal GPU Unlock Dashboard on my RTX 4090" width="560" />

</div>

I built this as a PC gamer who runs local AI on the same machine. NVIDIA slows down AI math (`FP16/BF16`) on GeForce cards. This tool brings back the full speed before Windows starts, and your games run exactly as before.

- **Survives Windows Sleep (S3):** As far as I know, the only unlock for Windows that does *(RTX 30/40)*.
- **Real AI Gains:** FLUX.1-dev **+64%** and MiniMax-H3 video **+36%** on RTX 4090, ComfyUI **~45%** faster on RTX 3060.
- **Auto-Boot Without USB:** Set it up once, and every start unlocks by itself.
- **Safe for Your Card:** No VBIOS flash, no permanent changes, official NVIDIA drivers.

## 60-Second Quick Start

1. **Prepare:** Download and extract the **[latest ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)**, plug in a FAT32 USB drive, run **`Setup.bat`** and press `1`.
2. **Unlock:** Restart, open the boot menu with `F8`, `F11` or `F12`, choose the USB drive and press a key:

   | Key | What it does |
   | :---: | :--- |
   | `U` | **Unlock Once**, until you shut the PC down |
   | `P` | **Unlock + Sleep**, also after Windows Sleep *(RTX 30/40)* |
   | `I` | **Auto-Unlock Without USB** at every start. Type `INSTALL` and keep the PC on while it restarts |

3. **Check:** In Windows, run **`Check-GPU-Unlock.bat`** *(with Python)* or **`bin\gpu-unlock.exe verify --no-bench`** *(without)*. `UNLOCKED` or `LOG_UNLOCK_OK` means it worked.

> [!IMPORTANT]
> **Before the first start:** In the BIOS, set **CSM = Disabled** and switch **Secure Boot** off, or [add my key](#secure-boot--anti-cheat). With BitLocker, keep your recovery key at hand.
>
> **RTX 20:** Also run `tools\Toggle-Turing-GSP.bat` as Administrator and reboot.

<details>
<summary><b>All Options &amp; Boot Menu Preview</b></summary>
<br>

**`Setup.bat`:** `1` new USB drive · `2` update your USB drive · `3` hidden `512 MB` partition, if your Windows boot partition is too small for `I` · `4` Dashboard · `5` save the boot log

**Boot menu:** `R` uninstall *(type `REMOVE`)* · `S` start Windows normally · `L` language · `Space` pause

**BIOS:** **Above 4G Decoding** and **Resizable BAR** are optional and add speed.

**Boot protection:** If a start is interrupted, the next one boots plain Windows. Restart once and the unlock is back.

<img src="docs/images/uefi-boot-menu.png" alt="UEFI Boot Menu" width="760" />

</details>

<details>
<summary><b>Dashboard, Speed Test &amp; Power Saving</b></summary>
<br>

**`Launch-Dashboard.bat`** shows live speed tests, Sleep status, Power Limit and Clock Caps. It needs 64-bit Python (`3.10–3.13`), the speed test also CUDA PyTorch:

```
pip install torch --index-url https://download.pytorch.org/whl/cu128
```

**Clock Cap beats Power Limit:** Click **Sweetspot** in the Dashboard. In my MiniMax-H3 renders on the RTX 4090, that was up to **66s faster** than a `70%` power limit and used less total energy. Click **Gaming / Stock** before you play.

</details>

## Supported Hardware

| Generation | Cards | Windows Sleep |
| :--- | :--- | :--- |
| **RTX 40** (Ada) | RTX 4060 to 4090, with Ti, SUPER and 4090D · Laptops 4050 to 4090 | Yes |
| **RTX 30** (Ampere) | RTX 3050 to 3090 Ti · Laptops 2050 to 3080 Ti · CMP 90HX | Yes |
| **RTX 20** (Turing) | RTX 2060 to 2080 Ti, with SUPER · some laptops · TITAN RTX · Quadro RTX · CMP 40HX / 50HX | Via Hibernate |

**Not supported:** RTX 50, GTX 16 and eGPUs (USB4 / Thunderbolt).

<details>
<summary><b>Laptops, Multi-GPU &amp; Device IDs</b></summary>
<br>

- **Laptops:** Switch the BIOS to **dGPU-Direct (MUX)** if available, or turn on **Idle Guard** in the Dashboard. It keeps the unlock active when the GPU is idle. Turn it off on battery for the longest battery life.
- **Multi-GPU:** Several cards in one PC work, also with the display on the iGPU.
- **RTX 20 & Hibernate:** Use `I` and run `tools\Setup-FastResume.bat` once. After Hibernate, the card is unlocked again.
- **Device IDs:** All PCI IDs are in the [technical details](docs/DETAILS.md#supported-hardware).

</details>

## Performance Benchmarks (RTX 4090)

| Workload | Stock | Unlocked | Gain |
| :--- | :--- | :--- | :--- |
| **FLUX.1-dev image** | 25.0 s | **15.2 s** | **+64.2%** |
| **MiniMax-H3 video** | 304 s | **223 s** | **+36.3%** |
| **FP16 AI matrix math** | 132.1 TFLOPS | **208.9 TFLOPS** | **+58.1%** |

<details>
<summary><b>Community-Verified Hardware &amp; Live Benchmarks (21 results)</b></summary>
<br>

| Verified GPU | Platform | Measured Throughput | Gain | Reference |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090 24GB** | MSI MPG X670E Carbon WIFI (`7800X3D`) | 165 -> **255.0 TFLOPS** | **+54.5%** | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **PNY RTX 4090 24GB** | Gigabyte Z690 UD AC (`i9-13900K`) | **255.0 TFLOPS** | **+59.4%** | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **ZOTAC RTX 4080 Trinity OC** | Gigabyte X870 AORUS ELITE WIFI7 (`9800X3D`) | **174.29 TFLOPS** |  | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4060 Laptop 8GB** | Monster Tulpar T5 (`115 W`) | 28.5 -> **53.93 TFLOPS** | **+89.2%** | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB** | ASUS ROG Zephyrus G16 | 32.27 -> **53.79 TFLOPS** | **+66.7%** | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **EVGA RTX 3090 Ti 24GB** | ASUS PRIME Z490-P (`i7-10700`) | **136.6 TFLOPS BF16** | **+102%** | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 24GB** | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117.24 TFLOPS** |  | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **MSI RTX 3090 GAMING X TRIO** | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105.10 TFLOPS** |  | Community verified |
| **EVGA RTX 3080 Ti 12GB** | ASUS PRIME Z690-A | **127.61 TFLOPS** |  | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | MSI X570-A PRO | 64.5 -> **119.0 TFLOPS** | **+84.5%** | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **Gainward RTX 3080 Phoenix 10GB** | ASRock A520M-HVS | 54.76 -> **106.05 TFLOPS** | **+93.7%** | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 Laptop 16GB** | `155 W` TGP | 39.4 -> **73.72 TFLOPS** | **+87.1%** | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3070 8GB** | ASUS TUF GAMING B550M-PLUS (`5600G`) | 36.9 -> **71.92 TFLOPS** | **+94.6%** | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **RTX 3060 Ti 8GB** | MSI PRO Z790-A WIFI (`i5-14600KF`) | **61.23 TFLOPS** | **+104.4%** | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB** | VeraCrypt + GTX 1660 SUPER | **60.95 TFLOPS** |  | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte RTX 3060 12GB** | Gigabyte B760M D2H | 24.2 -> **47.0 TFLOPS** | **+94.2%** | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **Palit RTX 3060 12GB** | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS** | ComfyUI **~45%** | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **RTX 3090 + RTX 3060** | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 + 49.6 TFLOPS BF16** |  | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **RTX 2050 Laptop 4GB** | ASUS TUF A15 (`R5 7535HS`) | 15.44 -> **26.65 TFLOPS BF16** | **+72.6%** | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2080 Ti 11GB** | GSP | **96.0 TFLOPS** | SDXL `42s -> 33s` | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **RTX 2060** | GSP, `172 W` | 26.4 -> **40.01 TFLOPS** | **+51.6%** | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

Measured with **`Check-GPU-Unlock.bat`** in `FP16` unless noted. Share your own result in the [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) or [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues) and I will add it!

<a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26"><img src="https://github.com/user-attachments/assets/9b17608a-89c6-40f1-8744-65a2beb0d66f" alt="RTX 3080 Laptop, 73.72 TFLOPS" width="620" /></a>

<sub><b>RTX 3080 Laptop 16GB unlocked at 73.72 TFLOPS</b> (+87.1%), shared by <a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26">@offbyoneBB</a>.</sub>

</details>

## Secure Boot & Anti-Cheat

- **Easiest:** Set **Secure Boot** to **Disabled** in the BIOS.
- **Keep it on:** In **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)**, **append** `AdaUnlock_SecureBoot.cer` from the USB drive. The existing keys stay in place.
- **Riot Vanguard (*Valorant* / *League of Legends*):** Tested with Secure Boot on and `I`, USB drive removed. *(EAC, BattlEye and Ricochet were not systematically tested.)*

## Documentation & Help

[Quick help](https://brightraider.github.io/universal-gpu-unlock/#help) · [Technical details](docs/DETAILS.md) · [Sleep & auto-boot](docs/OPERATIONS_AND_PERSISTENCE.md) · [Manual](DOCUMENTATION.md) · [Changelog](CHANGELOG.md) · [Build it yourself](docs/DETAILS.md#build-tests--documentation)

**Questions?** Run `Setup.bat`, press `5` and attach the log to an [issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose). I will take a look. This is my private project, you use it at your own risk.

## Acknowledgements

**[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)** (pioneering research, [YouTube](https://www.youtube.com/@AblationLab)), **Zagitta & WildFlash1st** (`gpu-unlock` on Linux, `cmp90hx-unlock`), **[Ahsan Umair](https://github.com/ahsanumair)** (first Windows UI), **TOTORONG & JustAResearcher** (early UEFI versions for Windows), **Igor Wallossek (Igor'sLAB)** (analysis and measurements) and everyone who shared results.

If this saves you render time, feel free to buy me a coffee:

<a href="https://ko-fi.com/brightraider"><img height="36" src="https://storage.ko-fi.com/cdn/kofi2.png?v=3" alt="Buy Me a Coffee at ko-fi.com" /></a>
