<div align="center">

# Universal GPU Unlock

**English** | [简体中文](docs/README.zh-CN.md) | [Deutsch](docs/README.de.md)

<a href="https://brightraider.github.io/universal-gpu-unlock/"><img src="docs/images/readme-hero-en.svg" alt="Faster AI on your GeForce card: one FLUX image takes 15 instead of 25 seconds on an RTX 4090" width="100%"></a>

<a href="https://brightraider.github.io/universal-gpu-unlock/"><img src="docs/images/readme-check-en.svg" alt="Check my card"></a>
&nbsp;
<a href="https://github.com/BrightRaider/universal-gpu-unlock/releases/latest"><img src="docs/images/readme-download-en.svg" alt="Download"></a>

</div>

I am a PC gamer and I run AI on the same PC. NVIDIA slows down AI calculations on normal GeForce cards, so I built this tool. It removes the limit before Windows starts. Your games run as before, and nothing is changed permanently on your card.

## What makes it different?

**As far as I know, this is the only unlock for Windows that stays active after sleep mode (S3).** You send the PC to sleep, wake it up and keep working. No restart, no USB stick.

|  | Universal GPU Unlock | Other unlocks for Windows |
| :--- | :--- | :--- |
| **After sleep mode** | ✅ Stays unlocked (RTX 30 and 40) | ❌ Gone, or not tested |
| **Getting started** | ✅ Download, double-click, press a key | Some you have to build yourself |
| **Cards** | ✅ RTX 20, 30 and 40, laptops, several cards in one PC | Often only some of them |
| **Secure Boot** | ✅ Can stay on, tested with Riot Vanguard | Usually has to be off |

<sub>I compared this with the descriptions of 18 other Windows projects in December 2026. Is something out of date? Please tell me.</sub>

## 60-second quick start

> [!IMPORTANT]
> **First, in the BIOS:** switch **CSM** off, otherwise the screen can stay black. Switch **Secure Boot** off too, or [add my key](#secure-boot--anti-cheat). Is your drive encrypted with BitLocker? Write down your recovery key first.

<table>
<tr>
<td width="33%" valign="top" align="center">
<img src="docs/images/readme-step1.svg" alt="" width="220"><br>
<b>1. Prepare a USB stick</b><br>
Download the ZIP, unpack it, double-click <code>Setup.bat</code>, press <kbd>1</kbd>.
</td>
<td width="33%" valign="top" align="center">
<img src="docs/images/readme-step2.svg" alt="" width="220"><br>
<b>2. Start from it, press U</b><br>
Restart the PC, choose the stick in the boot menu, press <kbd>U</kbd>.
</td>
<td width="33%" valign="top" align="center">
<img src="docs/images/readme-step3.svg" alt="" width="220"><br>
<b>3. Check it</b><br>
Double-click <code>Check-GPU-Unlock.bat</code>. It must say <code>UNLOCKED</code>.
</td>
</tr>
</table>

**It works? Then press <kbd>I</kbd> once.** Start from the stick again, press <kbd>I</kbd> and type <code>INSTALL</code>. The PC restarts by itself. **Do not switch it off during this restart.** From then on your card is unlocked at every start and after sleep mode, and you can put the stick away.

| Key | What it does | Without the stick | After sleep mode |
| :---: | :--- | :---: | :---: |
| <kbd>U</kbd> | Unlock once, until you switch the PC off | No | No |
| <kbd>P</kbd> | Unlock once, and keep it after sleep mode | No | ✅ Yes |
| <kbd>I</kbd> | **Unlock automatically at every start** | ✅ Yes | ✅ Yes |
| <kbd>R</kbd> | Remove the automatic unlock |  |  |
| <kbd>S</kbd> | Start Windows normally |  |  |

Sleep mode works with RTX 30 and 40 on PCs with the classic sleep mode (S3). Many new laptops only have Modern Standby: restart there after sleep, or use Hibernate. With RTX 20, use Hibernate as well.

**[Show me every step with pictures](https://brightraider.github.io/universal-gpu-unlock/#steps)**

<details>
<summary><b>RTX 20 and boot menu key</b></summary>

- **RTX 20 only:** right-click `tools\Toggle-Turing-GSP.bat`, choose "Run as administrator", then restart Windows.
- **Boot menu key:** `F8` (ASUS), `F11` (MSI, ASRock), `F12` (Gigabyte).

</details>

<details>
<summary><b>Something is not working</b></summary>

- **Black screen:** wait two minutes, hold the power button until the PC is off, and start again. The next start skips the unlock and Windows starts normally.
- **Not unlocked:** restart once more. If the last start was interrupted, the unlock is skipped one time.
- **Gone after sleep mode:** restart the PC, and use `P` or `I` next time.
- **Still stuck?** Run `Setup.bat`, press `5`, and attach the log from the folder `Boot-Logs` to a [new issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose).

</details>

<details>
<summary><b>Is it safe? How do I remove it?</b></summary>

- Nothing is written permanently to the card. When the PC is off, it is back to normal.
- **Remove it:** start from the stick, press `R`, type `REMOVE` and press Enter.
- This is my private project, and it is free. I cannot give a guarantee, you use it at your own risk.
- It also works with Linux, because it runs before any operating system. The tools in the ZIP are made for Windows.

</details>

## Does it work with my card?

✅ **RTX 40** and **RTX 30**<br>
✅ **RTX 20**, with one extra step (see above)<br>
✅ Most **laptops** with these cards<br>
❌ RTX 50, GTX, AMD, Intel

Not sure? The [start page](https://brightraider.github.io/universal-gpu-unlock/) usually finds your card by itself and shows how much faster it gets.

## What gets faster?

| Example | Card | Before | After | Faster by |
| :--- | :--- | ---: | ---: | ---: |
| One AI image (FLUX) | RTX 4090 | 25.0 s | **15.2 s** | +64 % |
| One AI video (MiniMax-H3) | RTX 4090 | 304 s | **223 s** | +36 % |
| One AI image (SDXL) | RTX 2080 Ti | 42 s | **33 s** | +27 % |
| Pure AI calculations | RTX 3070 | 36.9 TFLOPS | **71.9 TFLOPS** | +95 % |
| Pure AI calculations | RTX 3060 Ti | 30.0 TFLOPS | **61.2 TFLOPS** | +104 % |

Training and reading long texts with a local chatbot also get faster. Games and the writing speed of most local chatbots stay the same. [All measurements](docs/DETAILS.md)

## Secure Boot & Anti-Cheat

- **Easiest way:** switch Secure Boot off in the BIOS.
- **Keep it on:** open **Secure Boot → Key Management → Authorized Signatures (db)** in the BIOS, choose **Append** and select `AdaUnlock_SecureBoot.cer` from the stick. Never delete the existing keys.
- **Valorant, League of Legends (Riot Vanguard):** tested with Secure Boot on and the automatic unlock (`I`). EAC, BattlEye and Ricochet have not been tested properly.

## The Dashboard

Shows if your card is unlocked, measures the speed and saves power while your AI works. Start it with `Launch-Dashboard.bat`.

<div align="center">
<img src="docs/images/dashboard.png" alt="The Dashboard in Windows" width="560">
</div>

## More

[All measurements and technical details](docs/DETAILS.md) · [How the sleep mode works](docs/OPERATIONS_AND_PERSISTENCE.md) · [Manual](DOCUMENTATION.md) · [Changelog](CHANGELOG.md) · [Build it yourself](docs/DETAILS.md#build-tests--documentation) · [Support on Ko-fi](https://ko-fi.com/brightraider)

<details>
<summary><b>Thanks</b></summary>

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pioneering research, cold-state analysis, and register architecture insights ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Linux `gpu-unlock` research and `cmp90hx-unlock` work.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Initial Windows WPF UI layout groundwork (superseded by the Python Cockpit and `gpu-unlock.exe`).
* **TOTORONG & JustAResearcher:** Early proof-of-concept Windows UEFI implementations.
* **Igor Wallossek (Igor'sLAB):** Technical analysis, power verification, and community discussion.

</details>
