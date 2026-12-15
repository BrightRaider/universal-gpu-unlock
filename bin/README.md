<div align="center">

# Universal GPU Unlock

**English** | [简体中文](docs/README.zh-CN.md) | [Deutsch](docs/README.de.md)

**Makes GeForce RTX 20, 30 and 40 cards faster for AI.<br>Free, and nothing is changed permanently on your graphics card.**

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

### [Start here: check your card and follow the steps](https://brightraider.github.io/universal-gpu-unlock/)

<img src="docs/images/dashboard-unlocked.png" alt="The Dashboard shows an unlocked RTX 4090" width="640" />

</div>

NVIDIA slows down AI calculations on normal GeForce cards. This tool removes the limit before Windows starts. You keep the normal NVIDIA driver, and your games run as before.

## Does it work with my card?

| Your card | |
| :--- | :--- |
| **RTX 40** and **RTX 30** | Yes |
| **RTX 20** | Yes, with one extra step (see below) |
| **Laptops** with these cards | Most of them. The [start page](https://brightraider.github.io/universal-gpu-unlock/) has the exact list. |
| RTX 50, GTX 16 and older, AMD, Intel, cards in an external box | No |

## What gets faster?

| Example | Before | After |
| :--- | ---: | ---: |
| One AI image (FLUX, RTX 4090) | 25.0 s | **15.2 s** |
| One AI video (MiniMax-H3, RTX 4090) | 304 s | **223 s** |
| One AI image (SDXL, RTX 2080 Ti) | 42 s | **33 s** |

Training and reading long texts with a local chatbot also get faster. Games and the writing speed of most local chatbots stay the same.

## Get started

**Check these first:**
- **CSM** must be off in the BIOS. Otherwise the screen can stay black.
- **Secure Boot** must be off in the BIOS, or you [add our key](#secure-boot--anti-cheat).
- Is your drive encrypted with **BitLocker**? Write down your recovery key first.
- **RTX 20 only:** right-click `tools\Toggle-Turing-GSP.bat`, choose "Run as administrator", then restart Windows.

**Then:**
1. **Prepare the stick:** [download the ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest) and unpack it. Plug in a USB stick (FAT32), double-click `Setup.bat` and press `1`.
2. **Start from the stick:** restart the PC and press the boot menu key again and again: `F8` (ASUS), `F11` (MSI, ASRock) or `F12` (Gigabyte). Choose the entry with "USB".
3. **Press `U`.** The card is unlocked and Windows starts.
4. **Check:** double-click `Check-GPU-Unlock.bat`. `UNLOCKED` or `LOG_UNLOCK_OK` means it worked.
5. **Keep it:** start from the stick again, press `I`, type `INSTALL` and press Enter. The PC restarts by itself. **Do not switch it off during this restart.** After that you no longer need the stick.

## Something is not working?

- **Black screen:** wait two minutes, hold the power button until the PC is off, and start again. The next start skips the unlock and Windows starts normally.
- **Unlock gone after sleep mode:** restart the PC. With RTX 20, use Hibernate instead of Sleep.
- **More answers:** [help on the start page](https://brightraider.github.io/universal-gpu-unlock/#help).
- **Still stuck?** Run `Setup.bat`, press `5`, and attach the log from the folder `Boot-Logs` to a [new issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose).

## Good to know

- **Nothing permanent on the card:** when the PC is off, the card is back to normal.
- **Remove it:** start from the stick, press `R`, type `REMOVE` and press Enter.
- **At your own risk:** this is a free project by private people. There is no guarantee.
- **Linux:** the unlock runs before any operating system starts, so it also works with Linux. The tools in the ZIP are made for Windows.

### Secure Boot & Anti-Cheat

- **Easiest way:** switch Secure Boot off in the BIOS.
- **You want to keep it on:** open **Secure Boot → Key Management → Authorized Signatures (db)** in the BIOS, choose **Append** and select `AdaUnlock_SecureBoot.cer` from the stick. Never delete the existing keys.
- **Valorant and League of Legends (Riot Vanguard):** tested with Secure Boot on and the automatic unlock (`I`). EAC, BattlEye and Ricochet have not been tested properly.

## More

- [All measurements, options and technical details](docs/DETAILS.md)
- [Full manual](DOCUMENTATION.md) · [Sleep mode and automatic start](docs/OPERATIONS_AND_PERSISTENCE.md) · [Changelog](CHANGELOG.md)
- [Build it yourself](docs/DETAILS.md#build-tests--documentation)

## Acknowledgements

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pioneering research, cold-state analysis, and register architecture insights ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Linux `gpu-unlock` research and `cmp90hx-unlock` work.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Initial Windows WPF UI layout groundwork (superseded by the Python Cockpit and `gpu-unlock.exe`).
* **TOTORONG & JustAResearcher:** Early proof-of-concept Windows UEFI implementations.
* **Igor Wallossek (Igor'sLAB):** Technical analysis, power verification, and community discussion.

## Support

Did it save you time? You can [buy me a coffee on Ko-fi](https://ko-fi.com/brightraider). It pays for updates and test hardware.
