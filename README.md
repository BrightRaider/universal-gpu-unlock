# Universal GPU Unlock

**English** | [简体中文](docs/README.zh-CN.md) | [Deutsch](docs/README.de.md) · [Project page with card check](https://brightraider.github.io/universal-gpu-unlock/)

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

I am a PC gamer and I run local AI on the same machine. NVIDIA throttles AI calculations on normal GeForce cards, while games get the full speed. Universal GPU Unlock removes that limit on RTX 20, 30 and 40. It runs before Windows, needs no modified drivers and writes nothing permanent to the graphics card.

On my RTX 4090, a FLUX image takes 15.2 instead of 25 seconds, and a MiniMax-H3 video 223 instead of 304 seconds. **And the unlock stays active after sleep mode**, which as far as I know no other one on Windows does.

<img src="docs/images/dashboard-v2.0.0.png" alt="The Dashboard on my PC: RTX 4090, unlocked, 216 TFLOPS" width="640" />

## The unlock survives sleep mode

When a PC goes to sleep, the card loses power, and the unlock with it. With other Windows solutions you then have to restart, often from the USB stick again. Mine unlocks the card once more while the PC wakes up, before Windows continues. On my PC I measured 224.5 TFLOPS after a normal start and 221.2 TFLOPS after sleep, with Secure Boot on and Riot Vanguard running.

In December 2026 I went through the descriptions of 18 other Windows projects and found nothing like it. If you know one, tell me.

It works with RTX 30 and 40, also with several cards, and needs the classic sleep mode (ACPI S3). Many newer laptops only have Modern Standby. There, and with RTX 20, use Hibernate or restart the PC.

## 60-second quick start

> [!IMPORTANT]
> **CSM must be off** in the BIOS. Otherwise the screen can stay black, or Windows reports Error Code 43. Switch **Secure Boot** off as well, or [add my key](#secure-boot--anti-cheat). If your drive is encrypted with BitLocker, write down the recovery key first.

**1. Prepare the stick.** Download the [latest ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest), unpack it, plug in a FAT32 stick and start `Setup.bat`:

- `1` sets up a new stick, `2` updates one you already have.
- `3` creates a hidden 512 MB partition. You only need it if your Windows boot partition is too small.
- `4` opens the Dashboard, `5` saves the latest boot log.

**2. Start from the stick.** Press `F8` (ASUS), `F11` (MSI, ASRock) or `F12` (Gigabyte) while the PC starts and choose the stick. You get this menu:

<img src="docs/images/uefi-boot-menu.png" alt="The boot menu" width="760" />

- `U` unlocks once. After you switch the PC off, everything is as before. Start with this one to try it out.
- `P` also unlocks once, but survives sleep mode.
- `I` installs a small boot driver. From then on the card is unlocked at every start, without the stick, and on RTX 30 and 40 after sleep mode too. You confirm by typing `INSTALL`. **The PC then restarts by itself. Do not switch it off while it does.**
- `R` removes the boot driver again (type `REMOVE`), `S` starts Windows without the unlock.

`L` changes the language, the space bar stops the countdown.

**3. Check it in Windows.** Open a terminal in the unpacked folder and run `.\bin\gpu-unlock.exe verify --no-bench`. If the summary says `LOG_UNLOCK_OK`, your card is unlocked.

<details>
<summary><b>Measure the speed and open the Dashboard (needs Python)</b></summary>

`Check-GPU-Unlock.bat` measures the speed, `Launch-Dashboard.bat` shows everything in one window. Both need 64-bit Python (3.10 to 3.13). To measure, you also need PyTorch with CUDA:

```text
pip install torch --index-url https://download.pytorch.org/whl/cu128
```

</details>

With an **RTX 20**, first run `tools\Toggle-Turing-GSP.bat` as administrator and restart Windows. Otherwise the NVIDIA driver stops with Error Code 43.

There is also a guide on the [project page](https://brightraider.github.io/universal-gpu-unlock/#steps) that you can read on your phone while the PC restarts.

## Supported cards

| Series | Models | Sleep mode |
| :--- | :--- | :--- |
| **RTX 40** | 4090, 4090 D, 4080, 4080 SUPER, 4070 Ti SUPER, 4070 Ti, 4070 SUPER, 4070, 4060 Ti, 4060, laptops from 4050 to 4090 | yes |
| **RTX 30** | 3090 Ti, 3090, 3080 Ti, 3080, 3070 Ti, 3070, 3060 Ti, 3060, 3050, many laptops from RTX 2050 up, CMP 90HX | yes |
| **RTX 20** | TITAN RTX, 2080 Ti, 2080, 2070, 2060 (also SUPER), some laptops, Quadro RTX, CMP 40HX and 50HX | no, use Hibernate |

RTX 50 does not work, nobody has found a way yet. GTX 16 has no Tensor Cores, so there is nothing to unlock. Cards in external USB4 or Thunderbolt boxes are not supported either. The full list with all device IDs is in the [details](docs/DETAILS.md#supported-hardware).

On **laptops**, switch the BIOS to the dedicated graphics card if you can. If not, turn on **Idle Guard** in the Dashboard, otherwise the card can lose the unlock when it is idle. Turn it off again on battery, because it uses more power.

## Measured by users

These numbers come from people in the issues and discussions. Before and after always come from the same PC, in TFLOPS at FP16 unless noted.

| Card | PC | Before | After | |
| :--- | :--- | ---: | ---: | :--- |
| RTX 4090 | MSI X670E Carbon, 7800X3D | 165 | **255** | [@Lizardon1024](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| RTX 4060 Laptop | Monster Tulpar T5 | 28.5 | **53.9** | [@fadedninna](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| RTX 3080 10 GB | ASRock A520M-HVS | 54.8 | **106** | [@KaengiSchmaengi](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| RTX 3070 | ASUS TUF B550M-PLUS, 5600G | 36.9 | **71.9** | [@orouge97](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| RTX 3060 12 GB | Gigabyte B760M D2H | 24.2 | **47.0** | [@henry-richard7](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| RTX 2060 | 172 W | 26.4 | **40.0** | [@SugarFluff-WildHeart](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

<details>
<summary><b>All 15 results and a screenshot</b></summary>

The other results:

| Card | PC | Before | After | |
| :--- | :--- | ---: | ---: | :--- |
| RTX 4080 | Gigabyte X870 AORUS ELITE, 9800X3D | | **174** | [@joobadooby](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| RTX 4060 Laptop | ASUS ROG Zephyrus G16 | 32.3 | **53.8** | [@KunalSoude](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| RTX 3090 Ti | ASUS PRIME Z490-P, i7-10700 | 67.5 | **136.6** (BF16) | [@m4ttfx](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| RTX 3090 | Gigabyte TRX40 AORUS MASTER, 3960X | | **117** | [@williarob](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| RTX 3080 Ti | MSI X570-A PRO | 64.5 | **119** | [@Tank-99](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| RTX 3080 Laptop | 155 W | 39.4 | **73.7** | [@offbyoneBB](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| RTX 3060 Ti | MSI PRO Z790-A, i5-14600KF | 30.0 | **61.2** | [@karadeveci](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| RTX 2050 Laptop | ASUS TUF A15 | 15.4 | **26.7** (BF16) | [@Udder664](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| RTX 2080 Ti | SDXL image in 33 instead of 42 s | | **96.0** | [@tesintest](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |

<a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26"><img src="https://github.com/user-attachments/assets/9b17608a-89c6-40f1-8744-65a2beb0d66f" alt="RTX 3080 Laptop of offbyoneBB at 73.72 TFLOPS" width="620" /></a>

<sub>Screenshot by @offbyoneBB: RTX 3080 Laptop at 73.72 TFLOPS.</sub>

</details>

Is your card missing? Send me your result through the [issues](https://github.com/BrightRaider/universal-gpu-unlock/issues) or [discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) and I will add it.

## What gets faster, and what does not

Images and videos gain the most (FLUX, SDXL, ComfyUI), then training, and local language models when they read long texts. While they write the answer, the graphics memory is the limit, so little changes with Q4 models. Games run exactly as fast as before.

You can also cap the clock in the Dashboard. On my 4090, the **Sweetspot** setting was up to 66 seconds faster in long MiniMax-H3 runs than a 70% power limit. Click **Gaming / Stock** before you play.

## Secure Boot & Anti-Cheat

The easiest way is to switch Secure Boot off in the BIOS.

If you want to keep it on, open **Secure Boot → Key Management → Authorized Signatures (db)** in the BIOS and add `AdaUnlock_SecureBoot.cer` from the stick. Choose **Append**, and never delete the existing keys.

I tested it with Riot Vanguard (Valorant, League of Legends): Secure Boot on, `I` once, remove the stick, start normally. I have not tested EAC, BattlEye and Ricochet systematically.

## If something does not work

<details>
<summary><b>The screen stays black</b></summary>

Wait two minutes, then hold the power button and start again. The next start skips the unlock by itself and Windows comes up normally. Then check that CSM is off in the BIOS.

</details>

<details>
<summary><b>The card is not unlocked after a start</b></summary>

If the last start was interrupted, the unlock pauses once to be safe. Restart once more. On some ASUS and MSI boards you have to switch off Fast Boot in the BIOS so that `I` works.

</details>

<details>
<summary><b>You are stuck</b></summary>

Start `Setup.bat`, press `5` and attach the log to an [issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose). Without the log I can only guess.

</details>

## Is it safe?

Nothing is flashed to the card. The unlock only lives in volatile registers and is gone as soon as the PC is off. With `I`, there is also a driver on the boot partition and an entry in the UEFI. `R` removes both.

Still, this is my private project, and it works deep in the boot process. I cannot give a guarantee, you use it at your own risk.

## More

- [Details](docs/DETAILS.md): all measurements, device IDs and technical background
- [Sleep mode and automatic start](docs/OPERATIONS_AND_PERSISTENCE.md), [manual](DOCUMENTATION.md) and [changelog](CHANGELOG.md)
- [Build it yourself](docs/DETAILS.md#build-tests--documentation)

## Thanks to

- **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)** for the basic research on cold states and registers ([YouTube](https://www.youtube.com/@AblationLab))
- **Zagitta & WildFlash1st** for `gpu-unlock` on Linux and `cmp90hx-unlock`
- **[Ahsan Umair](https://github.com/ahsanumair)** for the first Windows interface
- **TOTORONG & JustAResearcher** for the early UEFI prototypes on Windows
- **Igor Wallossek (Igor'sLAB)** for analysis and measurements
- and everyone who sent me logs and results

If this project saves you time, you can buy me a coffee:

<a href="https://ko-fi.com/brightraider"><img height="36" src="https://storage.ko-fi.com/cdn/kofi2.png?v=3" alt="Buy Me a Coffee at ko-fi.com" /></a>
