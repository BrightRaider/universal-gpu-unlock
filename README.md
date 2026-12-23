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

<img src="docs/images/dashboard-v2.0.0.png" alt="Universal GPU Unlock Dashboard on my RTX 4090" width="760" />

</div>

---

I built Universal GPU Unlock as a PC gamer who runs local AI on the same machine. NVIDIA slows down AI matrix math (`FP16/BF16 -> FP32`) on GeForce cards and leaves gaming performance untouched. This tool brings back the full AI speed before Windows starts: **no VBIOS flashing**, **no USB stick needed**, **no permanent changes to the card**, and your games run exactly as before.

- **Built for Windows, Zero Compiling:** One `< 1 MB` setup window (`Universal-GPU-Unlock.exe`) with prebuilt boot files (self-signed `AdaUnlock_SecureBoot.cer`), no Visual Studio/LLVM or Python needed, a built-in speed test, laptop **Idle Guard** (`D3cold`), and **100% RAM-only** operation. Works before Linux too.
- **Survives Windows Sleep (S3, RTX 30/40):** As far as I know, this is the only unlock for Windows that does. It unlocks the card again while the PC wakes up. On my RTX 4090: `224.5 TFLOPS` after a start, `221.2 TFLOPS` after sleep. *(RTX 20 & Modern Standby / S0ix use Hibernate.)*
- **Real AI Gains:** **FLUX.1-dev +64.2%** (`25.0s -> 15.2s`) and **MiniMax-H3 Video +36.3%** (`304s -> 223s`) on RTX 4090, **ComfyUI ~45% faster** on RTX 3060 ([#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)), **SDXL `42s -> 33s`** on RTX 2080 Ti ([#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)), and up to **`1,376.5 tok/s` `Strata` LLM prefill** on RTX 3070 ([#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)).
- **Guided Check & Details:** The **[Project Page](https://brightraider.github.io/universal-gpu-unlock/)** checks your card and guides you through the setup.

<a id="demo-video"></a>
<!-- TODO(v3.0): Replace with 60-90s demo video / GIF link after recording -->
<details>
<summary><b>Preview: Setup Window (<code>Universal-GPU-Unlock.exe</code>) &amp; Demo Video Slot</b></summary>
<br>
<img src="docs/images/program.png" alt="Universal GPU Unlock v3.0 single setup window on Windows" width="660" />
<br>
<sub><i>60–90s demo walkthrough video placeholder (setup window &rarr; reboot countdown &rarr; Windows speed test &rarr; before/after). More views on <a href="https://brightraider.github.io/universal-gpu-unlock/technical.html#demo-preview">GitHub Pages</a>.</i></sub>
</details>

## 60-Second Quick Start

1. **Set up (`Universal-GPU-Unlock.exe`):** **[Download the program](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest/download/Universal-GPU-Unlock.exe)**, open it and click **Unlock my card**. It checks your PC, gets the files from GitHub and sets everything up. You do not need a USB stick:
   - **Restart once:** A black screen counts down 5 seconds and unlocks your card, then Windows starts. *(Keep the PC switched on until Windows is up.)* From then on, every start unlocks automatically.
   - **Rather with a USB stick?** Click **Prepare a USB stick** and go on with step 2. That is good for several PCs, or if you want to try it once first.
   - **PC without internet?** Get the **[ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)** on another PC, extract it and open the program in it.
2. **Only With a USB Stick: Boot & Unlock (`F8` / `F11` / `F12`):** Start from the USB drive and press a key. `[L]` switches the language, `[Space]` pauses:
   - `[U]` **Unlock Once:** Unlocked for this session, until you shut the PC down.
   - `[P]` **Unlock + Sleep:** Also stays unlocked after Windows Sleep *(RTX 30/40)*.
   - `[I]` **Auto-Unlock Without USB:** Installs a small boot driver. Every start unlocks automatically, and RTX 30/40 stay unlocked after sleep. Type `INSTALL` to confirm. *(The PC then restarts by itself. Keep it switched on until Windows is up.)*
   - `[R]` **Uninstall** *(type `REMOVE`)* / `[S]` **Boot Windows Normally**

   <details>
   <summary><b>Preview: UEFI Boot Menu</b></summary>
   <br>
   <img src="docs/images/uefi-boot-menu.png" alt="Preview: UEFI Boot Menu" width="760" />
   </details>

3. **Verify & Tune in Windows:** Open the program again. It says if your card is unlocked, tests the speed and opens the Dashboard with Sleep status, Power Limit and Clock Caps.
   - *Python:* Only the Dashboard needs 64-bit Python (`3.10–3.13`). The speed test works without it.

> [!IMPORTANT]
> **First-Boot Checklist:**
> - **BIOS:** Set **CSM = Disabled** (Pure UEFI). This is required for a picture and a clean driver start. **Above 4G Decoding** + **Resizable BAR** are optional and add speed.
> - **Secure Boot:** Switch it off or [add my key](#secure-boot--anti-cheat). With BitLocker, keep your recovery key at hand.
> - **RTX 20:** The setup switches on the extra setting for these cards by itself. With a USB stick, switch it on in the program first. For sleep, use **Hibernate** (the program can put a button for it on the desktop).

---

## Supported Hardware

| Generation | Architecture | Supported Models | Windows Sleep (S3) |
| :--- | :--- | :--- | :--- |
| **RTX 40 Series** | **Ada Lovelace** | RTX 4090 / 4090D, RTX 4080 / SUPER, RTX 4070 Ti SUPER / Ti / SUPER / 4070, RTX 4060 Ti / 4060, RTX 4090–4050 Laptop | Yes, single & multi-GPU |
| **RTX 30 Series** | **Ampere** | RTX 3090 Ti / 3090, RTX 3080 Ti / 3080, RTX 3070 Ti / 3070, RTX 3060 Ti / 3060, RTX 3050, RTX 3080 Ti–2050 Laptop, CMP 90HX | Yes, single & multi-GPU |
| **RTX 20 Series** | **Turing** | RTX 2080 Ti, TITAN RTX, RTX 2080 / SUPER, RTX 2070 / SUPER, RTX 2060 / SUPER / Mobile, Quadro RTX, CMP 50HX / 40HX | Via Hibernate |

- **Platforms & Multi-GPU:** Founders Edition and custom cards, Intel (`Z390`–`Z890`) & AMD (`AM4`/`AM5`), mixed Ada + Turing dual-GPU setups, and headless compute with the display on the iGPU.
- **Laptops:** Switch the BIOS to **dGPU-Direct (MUX)** if available (incl. verified InsydeH2O notebooks), or turn on **Idle Guard** in the Dashboard to prevent `RTD3` / `D3cold` resets.
- **Not supported:** RTX 50 (Blackwell), GTX 16xx, and USB4 / Thunderbolt eGPUs. All 91 PCI Device IDs (incl. RTX 2050 `0x25AD`, RTX 4070 AD103 `0x2709`, RTX 2060 `0x1F08`/`0x1F11`) are in the [details](docs/DETAILS.md#supported-hardware).

<details>
<summary><b>Community-Verified Hardware &amp; Live Benchmarks</b></summary>
<br>

| Verified GPU | Platform | Measured Throughput | Gain | Reference |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090 24GB (`10DE:2684`)** | MSI MAG X870 TOMAHAWK WIFI (`9800X3D`, `v2.5.0`, Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, Secure Boot ON) | **274.8 TFLOPS** |  | [@CrossssoveR in #44](https://github.com/BrightRaider/universal-gpu-unlock/discussions/44) |
| **RTX 4090 24GB** | MSI MPG X670E Carbon WIFI (`7800X3D`) | 165 -> **255.0 TFLOPS** | **+54.5%** | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **PNY RTX 4090 24GB** | Gigabyte Z690 UD AC (`i9-13900K`) | **255.0 TFLOPS** | **+59.4%** | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **ASUS ROG RTX 4090 24GB** | ASRock Phantom Gaming X870E Nova WiFi (`9950X3D`, `v2.4.1`, Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, `600 W`, S3 untested) | 140.57 -> **237.64–253.06 TFLOPS** | **+80.02%** Peak (conditions & FP32 varied) | [@SugarFluff-WildHeart in #43](https://github.com/BrightRaider/universal-gpu-unlock/discussions/43) |
| **ZOTAC RTX 4080 Trinity OC** | Gigabyte X870 AORUS ELITE WIFI7 (`9800X3D`) | **174.29 TFLOPS** |  | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4070 12GB (`10DE:2786`) + RTX 2060 6GB (`10DE:1F08`)** | ASUS ROG Strix B550 (`5900X`, `v2.5.0`, mixed dual-GPU, `GPU_UNLOCK`, cold/warm boot OK) | **88.6** / **37.8 TFLOPS** (`90.7` BF16) | **+36.5%** / **+54–63%** | [@ECR-S in #47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4060 8GB** | Desktop (`v2.3.2`) | ComfyUI & Topaz | **+30%+** | [@khladky in #46](https://github.com/BrightRaider/universal-gpu-unlock/discussions/46) |
| **RTX 4060 Laptop 8GB** | Monster Tulpar T5 (`115 W`) | 28.5 -> **53.93 TFLOPS** | **+89.2%** | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB** | ASUS ROG Zephyrus G16 | 32.27 -> **53.79 TFLOPS** | **+66.7%** | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **EVGA RTX 3090 Ti 24GB** | ASUS PRIME Z490-P (`i7-10700`) | **136.6 TFLOPS BF16** | **+102%** | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 24GB** | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117.24 TFLOPS** |  | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **MSI RTX 3090 GAMING X TRIO** | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105.10 TFLOPS** |  | Community verified |
| **EVGA RTX 3080 Ti 12GB** | ASUS PRIME Z690-A | **127.61 TFLOPS** |  | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | MSI X570-A PRO | 64.5 -> **119.0 TFLOPS** | **+84.5%** | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **Gainward RTX 3080 Phoenix 10GB** | ASRock A520M-HVS | 54.76 -> **106.05 TFLOPS** | **+93.7%** | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Mobile UEFI (Hybrid, `155 W` TGP) | 39.4 -> **73.72 TFLOPS** (`7.00x` CUDA) | **+87.1%** | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3070 8GB** | ASUS TUF GAMING B550M-PLUS (`5600G`) | 36.9 -> **71.92 TFLOPS** | **+94.6%** | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **RTX 3060 Ti 8GB** | MSI PRO Z790-A WIFI (`i5-14600KF`) | **61.23 TFLOPS** | **+104.4%** | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB** | VeraCrypt + GTX 1660 SUPER | **60.95 TFLOPS** |  | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte RTX 3060 12GB** | Gigabyte B760M D2H | 24.2 -> **47.0 TFLOPS** | **+94.2%** | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **Palit RTX 3060 12GB** | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS** | ComfyUI **~45%** | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **RTX 3090 + RTX 3060** | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 + 49.6 TFLOPS BF16** |  | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **RTX 2050 Laptop 4GB** | ASUS TUF A15 (`R5 7535HS`) | 15.44 -> **26.65 TFLOPS BF16** | **+72.6%** | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2080 Ti 11GB** | GSP | **96.0 TFLOPS** | SDXL `42s -> 33s` | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **RTX 2060 (`10DE:1F08`)** | ASUS TUF GAMING X570-PLUS (`5950X`, GSP, `172 W`) | 26.4 -> **40.01 TFLOPS** | **+51.6%** | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

> [!TIP]
> Measured with the speed test of this tool in `FP16` unless noted. Share your own result in the [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) or [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues) and I will add it!

</details>

---

## Performance Benchmarks (RTX 4090)

| Workload / Format | Factory Stock | Unlocked | Measured Change |
| :--- | :--- | :--- | :--- |
| **FLUX.1-dev Sampling** | 1.20 it/s (25.0s) | **1.97 it/s (15.2s)** | **+64.2% faster** |
| **MiniMax-H3 Video DiT** | 15.20 s/it (304s) | **11.15 s/it (223s)** | **+36.3% faster** |
| **FP16 AI Matrix Math ($4096^2$)** | 132.1 TFLOPS | **208.9 TFLOPS** | **+58.1%** |
| **BF16 -> FP32 AI Matrix Math ($8192^2$)** | 149.3 TFLOPS | **167.4 TFLOPS** | **+12.1%** |
| **FP32 CUDA Shaders** | 51.3 TFLOPS | **48.7 TFLOPS** | **Stock parity** *(games)* |
| **VRAM Copy Bandwidth** | 733.4 GB/s | **707.2 GB/s** | **Stock parity** |

- **Why AI Speeds Up (and Gaming Stays Untouched):** NVIDIA only throttles the mixed-precision math (`FP16/BF16 -> FP32`) that image and video generators and AI training use. Gaming shaders (`FP32`) and VRAM run at factory speed, before and after.
- **Better Efficiency (Clock Cap + Undervolt beats Power Limit):** For AI, click **Balanced** or **Economical** in the Dashboard (`2445` / `2295 MHz` on RTX 4090) and pair it with a mild **undervolt** (`~975 mV`). Compared to a `70%` power limit, `Balanced` finished **66s faster** and `Economical` still ran **34.6s faster** while using less total energy ([power & clock table](docs/DETAILS.md#performance-benchmarks-rtx-4090)). Click **For Games / Normal** before you play.

More in the [technical details](docs/DETAILS.md).

---

## Safety & Anti-Cheat

- **RAM-only (0 VBIOS writes):** Nothing is ever permanently written to your GPU. Shutting down restores 100% factory stock.
- **Boot protection:** If a start is interrupted, the next one skips unlock once. For automatic unlock (`[I]`), tap `ESC` at startup to skip once, let 3 incomplete starts auto-disable it, or pause it in Windows (switch **Unlock at every start** in the program). Run `bin\gpu-unlock.exe status` for a full read-only checklist.
- **Official NVIDIA Drivers:** Uses unmodified Game Ready / Studio drivers.
- **Laptop on battery:** Turn **Idle Guard** off in the Dashboard for maximum battery life.

### Secure Boot & Anti-Cheat

- **Easiest:** Set **Secure Boot** to **Disabled** in the BIOS.
- **Keep Secure Boot On:** Append `AdaUnlock_SecureBoot.cer` from your USB drive under **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** and save (`F10`). Always **append**, so the Microsoft/OEM keys stay in place.
- **Riot Vanguard (*Valorant* / *League of Legends*):** Tested. Keep Secure Boot on, install **`[I]`** once, remove the USB drive and boot normally. *(EAC, BattlEye, and Ricochet were not systematically tested.)*

---

## Documentation & Help

- **Docs:** [Technical details](docs/DETAILS.md) · [Sleep & auto-boot](docs/OPERATIONS_AND_PERSISTENCE.md) · [Linux / Multi-Boot](docs/LINUX.md) · [Full manual](DOCUMENTATION.md) · [Changelog](CHANGELOG.md) · [Build it yourself](docs/DETAILS.md#build-tests--documentation)
- **Quick help:** [Black screen, stick, sleep mode](https://brightraider.github.io/universal-gpu-unlock/#help)
- **Questions?** Click **Save log** and then **Report the problem** in the program. It writes the report with the log for you, you only paste and send it. Or [open an issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose) yourself. I will take a look.
- **Good to know:** This is my private project. You use it at your own risk.

---

## Acknowledgements

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pioneering research, cold-state analysis, and register architecture insights ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Linux `gpu-unlock` research and `cmp90hx-unlock` work.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Initial Windows WPF UI layout groundwork (superseded by the Python Cockpit and `gpu-unlock.exe`).
* **TOTORONG & JustAResearcher:** Early proof-of-concept Windows UEFI implementations.
* **Igor Wallossek (Igor'sLAB):** Technical analysis, power verification, and community discussion.

---

## More Free Tools by BrightRaider

<a href="https://github.com/BrightRaider"><img src="docs/images/brightraider-logo.png" width="22" height="22" align="absmiddle" alt="BrightRaider logo"></a> **Built by [BrightRaider](https://github.com/BrightRaider)** — also check out my other free, open-source PC tools:
- **[BrightRaider](https://github.com/BrightRaider/BrightRaider)** — Single-EXE display, digital vibrance, gamma & FPS tool for PC gaming (VibranceGUI successor, no install).
- **[CoreCurve](https://github.com/BrightRaider/CoreCurve)** — Per-core AMD Ryzen Curve Optimizer tuning & stability testing GUI (great companion for Ryzen X3D systems).

---

## Support

If Universal GPU Unlock saved render time or sped up your AI workflows, feel free to buy me a coffee to support ongoing updates and hardware testing:

<a href='https://ko-fi.com/brightraider' target='_blank'><img height='36' style='border:0px;height:36px;' src='https://storage.ko-fi.com/cdn/kofi2.png?v=3' border='0' alt='Buy Me a Coffee at ko-fi.com' /></a>
