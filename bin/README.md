<div align="center">

# Universal GPU Unlock

**English** | [简体中文](docs/README.zh-CN.md) | [Deutsch](docs/README.de.md)

<a href="https://brightraider.github.io/universal-gpu-unlock/"><img src="docs/images/readme-hero-en.svg" alt="Faster AI on your GeForce card: one FLUX image takes 15 instead of 25 seconds on an RTX 4090" width="100%"></a>

<a href="https://brightraider.github.io/universal-gpu-unlock/"><img src="docs/images/readme-check-en.svg" alt="Check my card"></a>
&nbsp;
<a href="https://github.com/BrightRaider/universal-gpu-unlock/releases/latest"><img src="docs/images/readme-download-en.svg" alt="Download"></a>

</div>

NVIDIA slows down AI calculations on normal GeForce cards. This tool removes the limit before Windows starts. Your games run as before.

## Does it work with my card?

✅ **RTX 40** and **RTX 30**<br>
✅ **RTX 20**, with one extra step<br>
✅ Most **laptops** with these cards<br>
❌ RTX 50, GTX, AMD, Intel

Not sure? The [start page](https://brightraider.github.io/universal-gpu-unlock/) usually finds your card by itself and shows how much faster it gets.

## Three steps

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

**Happy with it?** Start from the stick again and press <kbd>I</kbd>. From then on, your card is unlocked at every start, without the stick.

**[Show me every step with pictures](https://brightraider.github.io/universal-gpu-unlock/#steps)**

<details>
<summary><b>Check this in the BIOS first</b></summary>

- **CSM** must be off. Otherwise the screen can stay black.
- **Secure Boot** must be off, or you [add our key](#secure-boot--anti-cheat).
- **BitLocker:** if your drive is encrypted, write down your recovery key first.
- **RTX 20 only:** right-click `tools\Toggle-Turing-GSP.bat`, choose "Run as administrator", then restart Windows.
- **Boot menu key:** `F8` (ASUS), `F11` (MSI, ASRock), `F12` (Gigabyte).

</details>

<details>
<summary><b>Something is not working</b></summary>

- **Black screen:** wait two minutes, hold the power button until the PC is off, and start again. The next start skips the unlock and Windows starts normally.
- **Not unlocked:** restart once more. If the last start was interrupted, the unlock is skipped one time.
- **Gone after sleep mode:** restart the PC. With RTX 20, use Hibernate instead of Sleep.
- **Still stuck?** Run `Setup.bat`, press `5`, and attach the log from the folder `Boot-Logs` to a [new issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose).

</details>

<details>
<summary><b>Is it safe? How do I remove it?</b></summary>

- Nothing is written permanently to the card. When the PC is off, it is back to normal.
- **Remove it:** start from the stick, press `R`, type `REMOVE` and press Enter.
- This is a free project by private people. There is no guarantee, you use it at your own risk.
- It also works with Linux, because it runs before any operating system. The tools in the ZIP are made for Windows.

</details>

### Secure Boot & Anti-Cheat

- **Easiest way:** switch Secure Boot off in the BIOS.
- **Keep it on:** open **Secure Boot → Key Management → Authorized Signatures (db)** in the BIOS, choose **Append** and select `AdaUnlock_SecureBoot.cer` from the stick. Never delete the existing keys.
- **Valorant, League of Legends (Riot Vanguard):** tested with Secure Boot on and the automatic unlock (`I`). EAC, BattlEye and Ricochet have not been tested properly.

## More

[All measurements and technical details](docs/DETAILS.md) · [Manual](DOCUMENTATION.md) · [Changelog](CHANGELOG.md) · [Build it yourself](docs/DETAILS.md#build-tests--documentation) · [Support on Ko-fi](https://ko-fi.com/brightraider)

<details>
<summary><b>Thanks</b></summary>

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pioneering research, cold-state analysis, and register architecture insights ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Linux `gpu-unlock` research and `cmp90hx-unlock` work.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Initial Windows WPF UI layout groundwork (superseded by the Python Cockpit and `gpu-unlock.exe`).
* **TOTORONG & JustAResearcher:** Early proof-of-concept Windows UEFI implementations.
* **Igor Wallossek (Igor'sLAB):** Technical analysis, power verification, and community discussion.

</details>
