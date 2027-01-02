<div align="center">

# Universal GPU Unlock

[English](../README.md) | [简体中文](README.zh-CN.md) | **Deutsch** · [Projektseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de)

Pre-Boot-UEFI-Tensor-Core-Unlocker für NVIDIA RTX 40 (Ada), RTX 30 (Ampere) & RTX 20 (Turing) GPUs.

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Safety](https://img.shields.io/badge/Safety-RAM--Only-success.svg)](#sicherheit--anti-cheat)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

<p>
  Übersteht den Windows-Standby (S3) · Auto-Boot ohne USB-Stick · Secure Boot &amp; Vanguard getestet · PyTorch, CUDA &amp; WSL2
</p>

<a id="demo-video"></a>

https://github.com/user-attachments/assets/55701b42-b203-4256-8f43-73f3788ba844

</div>

---

Ich habe Universal GPU Unlock als PC-Gamer gebaut, der auf demselben Rechner lokale KI laufen lässt. NVIDIA drosselt auf GeForce-Karten die KI-Matrixrechnung (`FP16/BF16 -> FP32`), während die Gaming-Performance unberührt bleibt. Dieses Programm schaltet die volle KI-Leistung frei, noch bevor Windows startet: **kein VBIOS-Flash**, **kein USB-Stick nötig**, **keine dauerhaften Änderungen an der Karte**, und deine Spiele laufen genau wie vorher.

- **Übersteht den Windows-Standby (S3, RTX 30/40):** Soweit ich weiß, kann das kein anderer Unlock für Windows. Die Karte wird beim Aufwachen des PCs wieder entsperrt. Auf meiner RTX 4090: `224,5 TFLOPS` nach dem Start, `221,2 TFLOPS` nach dem Standby.
- **Echte KI-Praxiswerte:** **FLUX.1-dev +64 %** (`25.0s -> 15.2s`) und **MiniMax-H3-Video +36 %** (`304s -> 223s`) auf RTX 4090, **ComfyUI ~45 % schneller** auf RTX 3060 ([#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)), **SDXL `42s -> 33s`** auf RTX 2080 Ti ([#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)) und bis zu **`1.376,5 tok/s` LLM-Prefill** auf RTX 3070 ([#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)).
- **Für Windows gemacht:** Der Unlock arbeitet vor jedem Betriebssystem. Ein kleines Programm richtet alles ein und misst das Tempo. Die **[Projektseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de)** prüft deine Karte und führt dich durch die Einrichtung.

## 60-Sekunden-Schnellstart

<details>
<summary><b>Vorschau: So sieht das aus (4 Bilder)</b></summary>

<table>
  <tr>
    <td align="center" valign="top" width="50%"><b>1.</b> Auf <b>Karte entsperren</b> klicken<br><br><img src="images/program-de.png" alt="Das Programm vor der Entsperrung" /></td>
    <td align="center" valign="top" width="50%"><b>2.</b> Einmal neu starten<br><br><img src="images/first-start-de.png" alt="Der erste Neustart, alle vier Schritte sind grün" /></td>
  </tr>
  <tr>
    <td align="center" valign="top" width="50%"><b>3.</b> Fertig<br><br><img src="images/unlocked-de.png" alt="Das Programm nach der Entsperrung, 149 auf 245 TFLOPS" /></td>
    <td align="center" valign="top" width="50%">Nur mit USB-Stick: das Bootmenü<br><br><img src="images/uefi-boot-menu-de.png" alt="Vorschau: UEFI-Bootmenü" /></td>
  </tr>
</table>

</details>

1. **Einrichten (`Universal-GPU-Unlock.exe`):** **[Programm herunterladen](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest/download/Universal-GPU-Unlock.exe)**, öffnen und auf **Karte entsperren** klicken. Es prüft deinen PC, holt die Dateien von GitHub und richtet alles ein. Einen USB-Stick brauchst du nicht:
   - **Einmal neu starten:** Ein schwarzer Bildschirm zählt 10 Sekunden herunter und entsperrt deine Karte, danach startet Windows. *(Lass den PC an, bis Windows da ist.)* Ab dann entsperrt jeder Start automatisch.
   - **Lieber mit USB-Stick?** Auf **USB-Stick vorbereiten** klicken und mit Schritt 2 weitermachen. Das ist gut für mehrere PCs, oder wenn du es erst einmal ausprobieren willst.
   - **PC ohne Internet?** Das **[ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)** an einem anderen PC herunterladen, entpacken und das Programm darin öffnen.
2. **Nur mit USB-Stick: Booten & Entsperren (`F8` / `F11` / `F12`):** Vom USB-Stick starten und eine Taste drücken. `[L]` wechselt die Sprache, `[Leertaste]` pausiert:
   - `[U]` **Einmalig entsperren:** Für diese Sitzung, bis du den PC ausschaltest.
   - `[P]` **Unlock + Standby:** Bleibt auch nach dem Windows-Standby aktiv *(RTX 30/40)*.
   - `[I]` **Auto-Unlock ohne USB-Stick:** Installiert einen kleinen Starttreiber. Jeder Start entsperrt automatisch, und RTX 30/40 bleiben auch nach dem Standby entsperrt. Mit `INSTALL` bestätigen. *(Der PC startet dann von selbst neu. Lass ihn an, bis Windows da ist.)*
   - `[R]` **Deinstallieren** *(`REMOVE` tippen)* / `[S]` **Windows normal starten**

3. **Unter Windows prüfen & optimieren:** Das Programm noch einmal öffnen. Es sagt dir, ob deine Karte entsperrt ist, misst das Tempo und öffnet das Dashboard mit Standby-Status, Power-Limit und Taktgrenzen.
   - *Python:* Nur das Dashboard braucht 64-Bit-Python (`3.10–3.13`). Der Tempo-Test läuft ohne.
   - **Tempo vergleichen.** Klicke vor der Einrichtung und nach dem Neustart jeweils auf **Tempo messen**. Die App misst dreimal pro Karte, ordnet die Ergebnisse über den PCI-Bus zu und vergleicht stabile Messungen desselben Tests.

> [!IMPORTANT]
> **Checkliste vor dem ersten Start:**
> - **BIOS:** **CSM = Disabled** einstellen (Pure UEFI). Das ist nötig für ein Bild und einen sauberen Treiberstart. **Above 4G Decoding** + **Resizable BAR** sind optional und bringen Tempo.
> - **Secure Boot:** Ausschalten oder [meinen Schlüssel hinzufügen](#secure-boot--anti-cheat). Mit BitLocker den Wiederherstellungsschlüssel bereithalten.
> - **RTX 20:** Die Extra-Einstellung für diese Karten schaltet das Einrichten von selbst ein. Mit USB-Stick schaltest du sie vorher im Programm ein. Nach dem Standby einfach neu starten (der Ruhezustand steht optional als Startmenü-Schalter bereit).

---

## Unterstützte Hardware

| Generation | Architektur | Unterstützte Modelle | Windows-Standby (S3) |
| :--- | :--- | :--- | :--- |
| **RTX 40 Serie** | **Ada Lovelace** | RTX 4090 / 4090D, RTX 4080 / SUPER, RTX 4070 Ti SUPER / Ti / SUPER / 4070, RTX 4060 Ti / 4060, RTX 4090–4050 Laptop | Ja, Single- & Multi-GPU |
| **RTX 30 Serie** | **Ampere** | RTX 3090 Ti / 3090, RTX 3080 Ti / 3080, RTX 3070 Ti / 3070, RTX 3060 Ti / 3060, RTX 3050, RTX 3080 Ti–2050 Laptop, CMP 90HX | Ja, Single- & Multi-GPU |
| **RTX 20 Serie** | **Turing** | RTX 2080 Ti, TITAN RTX, RTX 2080 / SUPER, RTX 2070 / SUPER, RTX 2060 / SUPER / Mobile, Quadro RTX, CMP 50HX / 40HX | Neustart (Ruhezustand opt.) |

- **Plattformen & Multi-GPU:** Founders Edition und Custom-Karten, Intel (`Z390`–`Z890`) & AMD (`AM4`/`AM5`), mehrere GPUs in einem PC und Headless-Systeme mit Bild über die iGPU.
- **Nicht unterstützt:** RTX 50 (Blackwell), GTX 16xx und USB4-/Thunderbolt-eGPUs. Alle PCI-Device-IDs und Tipps für Laptops stehen in den [Details](DETAILS.de.md#unterstützte-hardware).

<details>
<summary><b>Community-verifizierte Hardware &amp; Live-Benchmarks</b></summary>
<br>

| Verifizierte GPU | Plattform | Gemessener Durchsatz | Gewinn | Referenz |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090 24GB (`10DE:2684`)** | MSI MAG X870 TOMAHAWK WIFI (`9800X3D`, `v2.5.0`, Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, Secure Boot AN) | **274,8 TFLOPS** |  | [@CrossssoveR in #44](https://github.com/BrightRaider/universal-gpu-unlock/discussions/44) |
| **RTX 4090 (`10DE:2684`)** | ASUS ROG STRIX X870E-E GAMING WIFI (`v3.1.0`, `ReBAR 32768 MiB`, `600 W`, SB aus, ohne Stick, `#173`-Daten) | 170 -> **272,1 TFLOPS** | **+60,0 %** | [@kranktone in #172](https://github.com/BrightRaider/universal-gpu-unlock/discussions/172) |
| **RTX 4090 24GB** | ASUS ROG MAXIMUS Z790 DARK HERO (Details/Version/S3 nicht gemeldet) | **259 TFLOPS** |  | [@gtaosama in #98](https://github.com/BrightRaider/universal-gpu-unlock/discussions/98) |
| **RTX 4090 24GB** | ASUS ROG STRIX B650E-F GAMING WIFI (Details/Version/S3 nicht gemeldet) | **256 TFLOPS** |  | [@mikezips in #61](https://github.com/BrightRaider/universal-gpu-unlock/discussions/61) |
| **RTX 4090 24GB** | MSI MPG X670E Carbon WIFI (`7800X3D`) | 165 -> **255,0 TFLOPS** | **+54,5 %** | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **PNY RTX 4090 24GB** | Gigabyte Z690 UD AC (`i9-13900K`) | **255,0 TFLOPS** | **+59,4 %** | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **ASUS ROG RTX 4090 24GB** | ASRock Phantom Gaming X870E Nova WiFi (`9950X3D`, `v2.4.1`, Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, `600 W`, S3 ungetestet) | 140,57 -> **237,64–253,06 TFLOPS** | **+80,02 %** Peak (Bedingungen & FP32 variierten) | [@SugarFluff-WildHeart in #43](https://github.com/BrightRaider/universal-gpu-unlock/discussions/43) |
| **RTX 4090 24GB (`10DE:2684`)** | ASUS ProArt Z790-CREATOR WIFI (`v3.0.3` USB, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot AUS, `RUN0002.TXT`) | **252 TFLOPS** |  | [@kmoc in #100](https://github.com/BrightRaider/universal-gpu-unlock/discussions/100) |
| **RTX 4090 24GB (`10DE:2684`)** | ASUS ROG MAXIMUS Z690 EXTREME (`v3.0.2` USB, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot AUS) | **244 TFLOPS** |  | [@BassBoost1981 in #81](https://github.com/BrightRaider/universal-gpu-unlock/discussions/81) |
| **RTX 4090** | ASUS TUF GAMING B760M-PLUS II (Details/Version/S3 nicht gemeldet) | **245 TFLOPS** |  | [@NuoLanC in #161](https://github.com/BrightRaider/universal-gpu-unlock/discussions/161) |
| **RTX 4090 24GB (`10DE:2684`)** | Gigabyte Z790 AORUS ELITE AX (`v3.0.3`, Secure Boot AUS, ohne Stick, `RUN0002.TXT`, S3 scharf) | **240 TFLOPS** |  | [@eugendetti in #101](https://github.com/BrightRaider/universal-gpu-unlock/discussions/101) |
| **RTX 4090 24GB** | MSI MPG X570 GAMING PLUS (Details/Version/S3 nicht gemeldet) | **238 TFLOPS** |  | [@arirajs in #52](https://github.com/BrightRaider/universal-gpu-unlock/discussions/52) |
| **RTX 4090 24GB** | ASUS ROG MAXIMUS Z790 HERO (Details/Version/S3 nicht gemeldet) | **237 TFLOPS** |  | [@leeso2021 in #128](https://github.com/BrightRaider/universal-gpu-unlock/discussions/128) |
| **ZOTAC RTX 4080 Trinity OC** | Gigabyte X870 AORUS ELITE WIFI7 (`9800X3D`) | **174,29 TFLOPS** |  | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4080 SUPER (`10DE:2702`)** | ASUS ROG STRIX X670E-A GAMING WIFI (`v3.0.4`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, ohne Stick, S3 scharf) | **146 TFLOPS** |  | [@tighearnain in #134](https://github.com/BrightRaider/universal-gpu-unlock/discussions/134) |
| **RTX 4080 SUPER (`10DE:2702`)** | Gigabyte X870E AORUS ELITE WIFI7 (`v3.1.1`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, ohne Stick, S3 scharf) | 95 -> **138 TFLOPS** | **+45,3 %** | [@ave-satanas in #195](https://github.com/BrightRaider/universal-gpu-unlock/discussions/195) |
| **RTX 4080 SUPER (`10DE:2702`)** | MSI X370 GAMING PLUS (`v3.0.1`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AN, ohne Stick, S3 scharf) | 96 -> **137 TFLOPS** | **+42,7 %** | [@Traumlewis in #59](https://github.com/BrightRaider/universal-gpu-unlock/discussions/59) |
| **RTX 4070 Ti SUPER (`10DE:2705`)** | ASUS TUF GAMING X670E-PLUS WIFI (`v3.0.1`, Secure Boot AN, ohne Stick, `RUN0039.TXT`, S3 scharf) | **135 TFLOPS** |  | [@cmbsolutions in #86](https://github.com/BrightRaider/universal-gpu-unlock/discussions/86) |
| **RTX 4070 SUPER (`10DE:2783`)** | Gigabyte B550 AORUS MASTER (`v3.1.0`, Win 11 `26H2`, Treiber `617.14`, SB aus, ohne Stick, `RUN0004.TXT`, S3 scharf) | **98 TFLOPS** |  | [@tailland in #162](https://github.com/BrightRaider/universal-gpu-unlock/discussions/162) |
| **RTX 4070 12GB (`10DE:2786`) + RTX 2060 6GB (`10DE:1F08`)** | ASUS ROG Strix B550 (`5900X`, `v2.5.0`, Dual-GPU gemischt, `GPU_UNLOCK`, Cold-/Warm-Boot OK) | **88,6** / **37,8 TFLOPS** (`90,7` BF16) | **+36,5 %** / **+54–63 %** | [@ECR-S in #47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4070** | Gigabyte B650 EAGLE (Details/Version/S3/Log nicht gemeldet) | **91 TFLOPS** |  | [@danieldanutz64-afk in #194](https://github.com/BrightRaider/universal-gpu-unlock/discussions/194) |
| **RTX 4070 12GB** | Board/Version/S3 nicht gemeldet | 58 -> **89 TFLOPS** | **+53,4 %** | [@FlyByPC in #71](https://github.com/BrightRaider/universal-gpu-unlock/discussions/71) |
| **RTX 4070 (`10DE:2786`)** | Board nicht gemeldet (`v3.0.4`, Win 10 `22H2`, SB aus, ohne Stick, `RUN0002.TXT`, S3 scharf) | **84 TFLOPS** |  | [@cheburektop-spec in #123](https://github.com/BrightRaider/universal-gpu-unlock/discussions/123) |
| **RTX 4060 Ti 8GB (`10DE:2788`)** | MSI B650 (`Pure UEFI`, `ReBAR 8192 MiB`, `PCIe Gen4 x8`) | **76,0 TFLOPS** |  | [@CangrejoDios in #35](https://github.com/BrightRaider/universal-gpu-unlock/issues/35) |
| **RTX 4060 Ti (`10DE:2803`)** | Gigabyte Z790 EAGLE AX (`v3.0.2`, Pure UEFI, `ReBAR AUS`, Secure Boot AUS, ohne Stick, `RUN0001.TXT`, S3 scharf) | **65 TFLOPS** |  | [@Tinase-nau in #87](https://github.com/BrightRaider/universal-gpu-unlock/discussions/87) |
| **RTX 4060 Ti 16GB (`10DE:2803`)** | MSI B450 GAMING PRO CARBON MAX WIFI (`v3.1.0` USB, Win 10 `22H2`, Treiber `610.74`, `ReBAR AUS`, SB aus, `RUN0002.TXT`) | 44 -> **67 TFLOPS** | **+52,3 %** | [@noob-guy-dev in #167](https://github.com/BrightRaider/universal-gpu-unlock/discussions/167) |
| **2x RTX 4060 Ti (`10DE:2803`)** | Gigabyte Z490 AORUS ULTRA-GU (`v3.1.1`, SB aus, `ReBAR 16384 MiB`, verkettetes S3, ohne Stick, `RUN0001.TXT`) | 44 + 44 -> **68 + 68 TFLOPS** | **+54,5 %** | [@DanMike in #191](https://github.com/BrightRaider/universal-gpu-unlock/discussions/191) |
| **RTX 4060 8GB** | Desktop (`v2.3.2`) | ComfyUI & Topaz | **+30 %+** | [@khladky in #46](https://github.com/BrightRaider/universal-gpu-unlock/discussions/46) |
| **RTX 4060 8GB (`10DE:2882`)** | ASRock B550M Pro4 (`v3.0.1`/`v3.0.2`, Pure UEFI, `ReBAR 8192 MiB`, Secure Boot AN, ohne Stick, S3 scharf) | 30 -> **48 TFLOPS** | **+60,0 %** | [@NikosDi in #51](https://github.com/BrightRaider/universal-gpu-unlock/issues/51), [#80](https://github.com/BrightRaider/universal-gpu-unlock/discussions/80) |
| **RTX 4060 8GB (`10DE:2882`)** | MSI PRO B650M-P (`v3.0.1`, Pure UEFI, `ReBAR 8192 MiB`, Secure Boot AUS, ohne Stick) | 29 -> **46 TFLOPS** | **+58,6 %** | [@Salim-Shadman in #64](https://github.com/BrightRaider/universal-gpu-unlock/discussions/64) |
| **RTX 4060 8GB (`10DE:2882`)** | Gigabyte Z790 GAMING X AX (`v3.0.1`/`v3.0.2`, Pure UEFI, `ReBAR AN`, Secure Boot AUS, ohne Stick, S3-Wake OK) | 28–29 -> **45 TFLOPS** | **+55–61 %** | [@Numidiaware in #69](https://github.com/BrightRaider/universal-gpu-unlock/discussions/69) |
| **RTX 4060 8GB (`10DE:2882`)** | ASRock B760M PG Lightning/D4 (`v3.0.2`, Secure Boot AN, ohne Stick, BIOS `Fast Boot` AUS, S3 scharf) | ~28 -> **~46 TFLOPS** | **~+64 %** | [@Wormix48 in #78](https://github.com/BrightRaider/universal-gpu-unlock/issues/78) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | HP 8C76 (`v3.0.2`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, ohne Stick, `RUN0001.TXT`, S3 scharf / `S0ix`-FADT) | **85 TFLOPS** |  | [@HUrONzgz in #92](https://github.com/BrightRaider/universal-gpu-unlock/discussions/92) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | ASUS GU605MZ (`v3.1.1`, SB aus, `ReBAR 16384 MiB`, Grafikmodus `Standard`, nicht `Ultimate`, ohne Stick, `RUN0001.TXT`) | 44 -> **67 TFLOPS** | **+52,3 %** | [@Sciberrasluke in #182](https://github.com/BrightRaider/universal-gpu-unlock/discussions/182) |
| **RTX 4090 Laptop GPU (`10DE:2717`)** | ASUS GX650PY (`v3.1.0`, `Karte wach halten` AN, `EnableRuntimePowerManagement=0`, SB aus, ohne Stick, `RUN0002.TXT`) | 63 -> **96 TFLOPS** | **+52,4 %** | [@drewburdick in #104](https://github.com/BrightRaider/universal-gpu-unlock/issues/104), [#152](https://github.com/BrightRaider/universal-gpu-unlock/discussions/152) |
| **RTX 4070 Laptop 8GB (`10DE:2860`)** | ASUS G614JI (`v3.0.2`, Secure Boot AUS, ohne Stick, S3 scharf / `S0ix`-FADT) | **65,8–66,1 TFLOPS** |  | [@anoshwakade10-lab in #83](https://github.com/BrightRaider/universal-gpu-unlock/issues/83) |
| **RTX 4070 Laptop GPU (`10DE:2820`)** | Dell 0PHRDD (`v3.0.4`, SB aus, Hybrid, ohne Stick, `RUN0012.TXT` in `#111`) | 25 -> **31 TFLOPS** | **+24,0 %** | [@the-curve-MP in #113](https://github.com/BrightRaider/universal-gpu-unlock/discussions/113) |
| **RTX 4060 Laptop 8GB** | Monster Tulpar T5 (`115 W`) | **53,93 TFLOPS** |  | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB** | ASUS ROG Zephyrus G16 | 32,27 -> **53,79 TFLOPS** | **+66,7 %** | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **RTX 4050 Laptop GPU (`10DE:28E1`)** | ASUS FA607NUQ (`v3.0.2`, Secure Boot AUS nach BitLocker-Fix) | **41 TFLOPS** |  | [@SHroud727 in #94](https://github.com/BrightRaider/universal-gpu-unlock/issues/94), [#95](https://github.com/BrightRaider/universal-gpu-unlock/discussions/95) |
| **RTX 4050 Laptop GPU** | RPL Sportage_RTH (`≤ v3.0.2` Screenshot, kein Log/S3 gemeldet) | 21 -> **43 TFLOPS** | **+104,8 %** | [@Matrixfinder007-debug in #106](https://github.com/BrightRaider/universal-gpu-unlock/discussions/106) |
| **RTX 3050 A Laptop GPU (`10DE:2822`)** | HP 8DCD (`v3.1.0`, `30 W`, SB aus, Hybrid, ohne Stick, Start-Log in `#149`) | 16,5 -> **21 TFLOPS** | **+27,3 %** | [@saminathan2007 in #150](https://github.com/BrightRaider/universal-gpu-unlock/discussions/150) |
| **EVGA RTX 3090 Ti 24GB** | ASUS PRIME Z490-P (`i7-10700`) | 65,55 -> **132,4 TFLOPS** | **+102 %** | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 Ti (`10DE:2203`)** | MSI MPG Z790 CARBON WIFI (`MS-7D89`, `v3.0.3`, Win 11 26H2, Secure Boot AN, ohne Stick, S3 scharf) | **124 TFLOPS** |  | [@rezakhan74 in #131](https://github.com/BrightRaider/universal-gpu-unlock/discussions/131) |
| **RTX 3090 24GB** | MSI PRO Z790-P WIFI (`v3.1.0`, mit Stick eingerichtet, läuft ohne) | **122,6 TFLOPS** |  | [@nmurphy101 in #130](https://github.com/BrightRaider/universal-gpu-unlock/discussions/130) |
| **RTX 3090 24GB** | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117,24 TFLOPS** |  | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **RTX 3090 24GB** | ASUS TUF GAMING B850-PLUS WIFI (Details/Version/S3 nicht gemeldet) | **108 TFLOPS** |  | [@ninjadrummer88 in #91](https://github.com/BrightRaider/universal-gpu-unlock/discussions/91) |
| **MSI RTX 3090 GAMING X TRIO** | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105,10 TFLOPS** |  | Community-verifiziert |
| **Zotac RTX 3090 Trinity OC (`10DE:2204`)** | ASRock B650E Phantom Gaming WiFi (`v3.0.1` USB, Pure UEFI, `ReBAR AUS`, S3 scharf) | **104,0 TFLOPS** (`96 %`) |  | [@Richi4590 in #76](https://github.com/BrightRaider/universal-gpu-unlock/issues/76) |
| **RTX 3090 (`10DE:2204`)** | MSI MEG X399 CREATION (`v3.0.4`, **SB an**, `ReBAR 32768 MiB`, ohne Stick, `RUN0001.TXT`) | **104 TFLOPS** |  | [@liaoheping in #142](https://github.com/BrightRaider/universal-gpu-unlock/discussions/142) |
| **2x RTX 3090 (`10DE:2204`)** | MSI MPG X570 GAMING PRO CARBON WIFI (`v3.1.0`, **SB an**, `AUTOINST.FLG` im selben Start, verkettetes S3, ohne Stick, `RUN0001.TXT`) | **107 + 103 TFLOPS** |  | [@berkayaltug in #164](https://github.com/BrightRaider/universal-gpu-unlock/discussions/164) |
| **EVGA RTX 3080 Ti 12GB** | ASUS PRIME Z690-A | **127,61 TFLOPS** |  | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | MSI X570-A PRO | 64,5 -> **119,0 TFLOPS** | **+84,5 %** | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3080 Ti 12GB** | ASUS TUF GAMING Z490-PLUS (Details/Version/S3 nicht gemeldet) | 65 -> **99 TFLOPS** (`14 -> 11 Min.` Clip) | **+52,3 %** (`~21 %` schneller) | [@SteveReno in #66](https://github.com/BrightRaider/universal-gpu-unlock/discussions/66), [#79](https://github.com/BrightRaider/universal-gpu-unlock/discussions/79) |
| **Gainward RTX 3080 Phoenix 10GB** | ASRock A520M-HVS | 54,76 -> **106,05 TFLOPS** | **+93,7 %** | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 (`10DE:2206`)** | MSI MAG B550 TOMAHAWK MAX WIFI (`v3.0.4`, **Win Server 2022**, `ReBAR 16384 MB`, SB aus, ohne Stick, `RUN0001.TXT`, S3 scharf) | **100 TFLOPS** |  | [@c1nc09 in #122](https://github.com/BrightRaider/universal-gpu-unlock/discussions/122) |
| **GT 710 + RTX 3080 (`10DE:2206`)** | ASRock Z390 Taichi Ultimate (`v3.0.1`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, ohne Stick, S3 scharf) | **87 TFLOPS** |  | [@southern98 in #68](https://github.com/BrightRaider/universal-gpu-unlock/discussions/68) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Notebook UEFI (Hybrid, `155 W` TGP) | **73,72 TFLOPS** (`7.00x` CUDA) |  | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3080 Laptop GPU (`10DE:24DC`)** | Alienware m15 R6 (`v3.1.0`, Hybrid AUS, `ReBAR 16384 MB`, SB aus, ohne Stick, `RUN0001.TXT`, S3 scharf) | 32 -> **52 TFLOPS** | **+62,5 %** | [@accountno4589 in #168](https://github.com/BrightRaider/universal-gpu-unlock/discussions/168) |
| **RTX 3080 Laptop GPU (`10DE:249C`)** | Acer Nitro AN515-45 (`CZ Scala_CAS`, `v3.1.1-test.1`, SB aus, ohne MUX) | **42 TFLOPS** |  | [@NhatHuyNguyen in #135](https://github.com/BrightRaider/universal-gpu-unlock/issues/135) |
| **RTX 3070 Ti (`10DE:2482`)** | ASUS PRIME B840M-A (`v3.1.1`, **SB an**, `ReBAR 8192 MiB`, ohne Stick, `RUN0004.TXT`) | 44 -> **70 TFLOPS** | **+59,1 %** | [@ernesto707 in #187](https://github.com/BrightRaider/universal-gpu-unlock/discussions/187) |
| **RTX 3070 8GB** | ASUS TUF GAMING B550M-PLUS (`5600G`) | 36,9 -> **71,92 TFLOPS** | **+94,6 %** | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **Gigabyte RTX 3070 OC 8GB** | MSI MPG B550 GAMING PLUS (Details/Version/S3 nicht gemeldet) | **65 TFLOPS** |  | [@Dennis50300 in #97](https://github.com/BrightRaider/universal-gpu-unlock/discussions/97) |
| **RTX 3070 (`10DE:2484`)** | MSI MAG X570 TOMAHAWK WIFI (`v3.0.4`/`v3.1.0`, **SB an**, `ReBAR 8192 MiB`, ohne Stick, `RUN0001.TXT`/`RUN0005.TXT`, S3 scharf) | **55–56 TFLOPS** |  | [@ChrSch84 in #114](https://github.com/BrightRaider/universal-gpu-unlock/discussions/114), [#180](https://github.com/BrightRaider/universal-gpu-unlock/discussions/180) |
| **RTX 3070 Ti Laptop GPU (`10DE:24A0`)** | MSI MS-1544 (`v3.0.4`, `ReBAR 8192 MiB`, `150 W`, Hybrid, ohne Stick, `RUN0001.TXT`) | 35,6 -> **53 TFLOPS** | **+48,9 %** | [@LaurentyuS in #110](https://github.com/BrightRaider/universal-gpu-unlock/issues/110) |
| **RTX 3070 Laptop GPU (`10DE:249D`)** | MECHREVO GM7TG7M (`v3.0.3`, `i7-11800H`, `ReBAR 8192 MiB`, `dGPU/MUX`, SB aus, ohne Stick) | 28–31 -> **48 TFLOPS** |  | [@phj233 in #107](https://github.com/BrightRaider/universal-gpu-unlock/discussions/107) |
| **RTX 3070 Laptop GPU (`10DE:24DD`)** | Lenovo Legion 5 15ACH6H (`v3.0.4`, Grafikmodus `Discrete`, SB aus, ohne Stick, `RUN0003.TXT`) | 30,7 -> **48,5 TFLOPS** | **+58,0 %** | [@HubertGT12 in #121](https://github.com/BrightRaider/universal-gpu-unlock/issues/121) |
| **RTX 3060 Ti 8GB** | MSI PRO Z790-A WIFI (`i5-14600KF`) | **61,23 TFLOPS** | **+104,4 %** | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB** | VeraCrypt + GTX 1660 SUPER | **60,95 TFLOPS** |  | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte Eagle RTX 3060 Ti** | ASUS ROG STRIX Z490-H GAMING (Version/USB/S3 nicht angegeben) | 33 -> **53 TFLOPS** | **+60,6 %** | [@rroset in #136](https://github.com/BrightRaider/universal-gpu-unlock/discussions/136) |
| **RTX 3060 Ti** | ASUS ROG CROSSHAIR VII HERO (`v3.1.0` USB, Screenshot; Fooocus `1.81 -> 2.57–2.59 it/s`) | 37 -> **59 TFLOPS** | **+59,5 %** | [@villetpasanen-web in #179](https://github.com/BrightRaider/universal-gpu-unlock/discussions/179) |
| **RTX 3060 Ti 8GB** | HP 8A98 (USB, Win 11 `26H2`, Treiber `621.47`, Version/S3/Log nicht gemeldet) | 33 -> **53 TFLOPS** | **+60,6 %** | [@wkelley70 in #178](https://github.com/BrightRaider/universal-gpu-unlock/discussions/178) |
| **Gigabyte RTX 3060 12GB** | Gigabyte B760M D2H | 24,2 -> **47,0 TFLOPS** | **+94,2 %** | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **Palit RTX 3060 12GB** | MSI MPG Z390 GAMING PLUS | **46,08 TFLOPS** | ComfyUI **~45 %** | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **RTX 3060 (`10DE:2504`)** | ASUS ROG STRIX X570-E GAMING (`v3.0.2`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, ohne Stick, `RUN0001.TXT`, S3 scharf) | **40 TFLOPS** |  | [@rgbiernat in #88](https://github.com/BrightRaider/universal-gpu-unlock/discussions/88) |
| **RTX 3060 12GB (`10DE:2504`)** | Gigabyte Z490 VISION G (`v3.0.1`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, ohne Stick, S3 scharf) | **39 TFLOPS** |  | [@txrxspeed in #72](https://github.com/BrightRaider/universal-gpu-unlock/discussions/72) |
| **RTX 3060 (`10DE:2487`)** | ASUS TUF GAMING B550M-PLUS (WI-FI) (`v3.1.1`, SB aus, `ReBAR OFF`, ohne Stick, `RUN0001.TXT`) | 25 -> **39 TFLOPS** | **+56,0 %** | [@maicolstaip in #184](https://github.com/BrightRaider/universal-gpu-unlock/discussions/184) |
| **RTX 3060 12GB** | ASRock B450M-HDV R4.0 (Version/S3 nicht gemeldet) | **38 TFLOPS** |  | [@minhtuannhn in #74](https://github.com/BrightRaider/universal-gpu-unlock/discussions/74) |
| **2x RTX 3060 (`10DE:2504`)** | ASUS ProArt Z690-CREATOR WIFI (`v3.1.1`, SB aus, `ReBAR 16384 MiB`, verkettetes S3, ohne Stick, `RUN0009.TXT`) | **41 + 42 TFLOPS** |  | [@kgalilio in #189](https://github.com/BrightRaider/universal-gpu-unlock/discussions/189) |
| **RTX 3060 Laptop GPU** | ASUS G513QM (Version/USB/S3 nicht angegeben) | 26 -> **40 TFLOPS** | **+53,8 %** | [@KopyKat82 in #137](https://github.com/BrightRaider/universal-gpu-unlock/discussions/137) |
| **RTX 3060 Laptop GPU (`10DE:2520`)** | ASUS FA507RM (`v3.1.1`, **SB an**, `ReBAR 8192 MiB`, ohne Stick, `RUN0004.TXT`) | 26 -> **40 TFLOPS** | **+53,8 %** | [@ernesto707 in #188](https://github.com/BrightRaider/universal-gpu-unlock/discussions/188) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | MSI MS-17L2 (`v3.0.4`, muxless Hybrid, ohne Stick, `RUN0003.TXT`, `EnableRuntimePowerManagement=0`) | 15,5 -> **25 TFLOPS** | **+61,3 %** | [@Starlineitor400 in #115](https://github.com/BrightRaider/universal-gpu-unlock/issues/115) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | Acer Nitro AN515-58 (`v3.1.1-test.1`, muxless Hybrid, Secure Boot AUS, ohne Stick, `RUN0001.TXT`) | **26 TFLOPS** |  | [@seson0 in #144](https://github.com/BrightRaider/universal-gpu-unlock/issues/144) |
| **RTX 3050 Ti Laptop GPU** | Dell 07KT7V (Version/USB/S3/Log nicht gemeldet) | 16 -> **25 TFLOPS** | **+56,3 %** | [@hoangnc in #157](https://github.com/BrightRaider/universal-gpu-unlock/discussions/157) |
| **RTX 3050** | MSI A520M-A PRO (Version/S3 nicht gemeldet) | 11 -> **20 TFLOPS** | **+81,8 %** | [@djengineerllc in #73](https://github.com/BrightRaider/universal-gpu-unlock/discussions/73) |
| **RTX 3050 (`10DE:2584`)** | MSI PRO A620M-E (`v3.0.2`, `ReBAR 8192 MB`, SB aus, ohne Stick, `RUN0001.TXT`, S3 scharf) | 14 -> **21 TFLOPS** | **+50,0 %** | [@gprattza-a11y in #108](https://github.com/BrightRaider/universal-gpu-unlock/discussions/108) |
| **RTX 3050 (`10DE:2507`)** | ASUS H110M-PLUS (`v3.0.2`, Pure UEFI, `ReBAR N/A`, Secure Boot AUS, ohne Stick, S3 scharf) | 18 -> **29 TFLOPS** | **+61,1 %** | [@chokius-hub in #84](https://github.com/BrightRaider/universal-gpu-unlock/discussions/84) |
| **RTX 3090 + RTX 3060** | ASUS TUF GAMING Z590-PLUS WIFI | **86,0 + 49,6 TFLOPS BF16** |  | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **CMP 90HX (`10DE:220D`*) + RTX 3060 12GB (`10DE:2487`)** | HUANANZHI X99-QD4 (**gepatcht** `v2.6.0`/`v3.1.0` USB, *ab `v3.1.1` ohne Patch, `CMP 30HX` übersprungen) | **71,92 + 37,92 TFLOPS FP16** | `5.74x` / `6.28x` CUDA | [@Monolit1986 in #163](https://github.com/BrightRaider/universal-gpu-unlock/discussions/163) |
| **RTX 2050 Laptop 4GB** | ASUS TUF A15 (`R5 7535HS`) | 15,44 -> **26,65 TFLOPS BF16** | **+72,6 %** | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | ASUS FA506NF (`v3.0.2`, ohne Stick, `ReBAR 4096 MiB`, `S0ix` / Ruhezustand) | **25,46 TFLOPS BF16** (`19` built-in) | `12,4 -> 13,8` FP16 (`+11,1 %`) | [@SayaAEP in #77](https://github.com/BrightRaider/universal-gpu-unlock/discussions/77) |
| **RTX 2080 Ti 11GB** | GSP | **96,0 TFLOPS** | SDXL `42s -> 33s` | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **2x RTX 2080 Ti 22GB (umgebaut)** | HP Z6 G4 (ohne iGPU, `250 W`, NVLink AN `25,781 GB/s`, `p2p: true`) | **73,67–80,45 TFLOPS** pro Karte |  | [@Solismuchengxue in #49](https://github.com/BrightRaider/universal-gpu-unlock/issues/49) |
| **RTX 2080 SUPER (`10DE:1E81`)** | ASUS PRIME Z390-P (`Win 10 22H2`, Treiber `591.86`, SB aus, ohne Stick, kein Log) | **52 TFLOPS** |  | [@XiaoCe1 in #112](https://github.com/BrightRaider/universal-gpu-unlock/discussions/112) |
| **RTX 2080** | Gigabyte X470 AORUS ULTRA GAMING-CF (Details/Version/S3 nicht gemeldet) | **51 TFLOPS** |  | [@domainateurope-ux in #103](https://github.com/BrightRaider/universal-gpu-unlock/discussions/103) |
| **RTX 2070 SUPER (`10DE:1E84`)** | BIOSTAR Group H310MHP 3.0 (`Win 11 26H2`, `621.47`, SB aus, ohne Stick, kein Log) | **47 TFLOPS** |  | [@daoudeddy in #62](https://github.com/BrightRaider/universal-gpu-unlock/discussions/62) |
| **RTX 2060 (`10DE:1F08`)** | ASUS TUF GAMING X570-PLUS (`5950X`, GSP, `172 W`) | 26,4 -> **40,01 TFLOPS** | **+51,6 %** | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |
| **RTX 2060 (`10DE:1E89`)** | Gigabyte Z490 VISION D (`v3.1.0`, SB aus, ohne Stick) | **31 TFLOPS** |  | [@mven45-oss in #183](https://github.com/BrightRaider/universal-gpu-unlock/discussions/183) |
| **RTX 2060 (`10DE:1F08`)** | MSI MEG Z490 ACE (`v3.1.1`, Win 11, GSP, USB-Stick) | **29 TFLOPS** |  | [@Kazanyan1999 in #193](https://github.com/BrightRaider/universal-gpu-unlock/discussions/193) |
| **RTX 2060 SUPER** | ASRock H510M-HDV/M.2 SE (Details/Version/S3/Log nicht gemeldet) | **33 TFLOPS** |  | [@fchallenges25-glitch in #169](https://github.com/BrightRaider/universal-gpu-unlock/discussions/169) |

> [!TIP]
> Gemessen mit dem Tempo-Test dieses Tools, in `FP16`, sofern nichts anderes dabeisteht. Teile dein eigenes Ergebnis in den [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) oder [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues), ich trage es ein!

</details>

---

## Performance-Benchmarks

So viel schneller rechnet KI nach dem Entsperren:

| Karten | Gewinn | Beispiel |
| :--- | :--- | :--- |
| **RTX 40** | **meist +55 bis +85 %** | RTX 4090: 165 -> **255 TFLOPS** |
| **RTX 30** | **fast doppelt so schnell** | RTX 3070: 37 -> **72 TFLOPS** |
| **RTX 20** | **etwa +50 bis +65 %** | RTX 2060: 26 -> **40 TFLOPS** |

In fertigen Programmen ist es meist etwas weniger. Spiele laufen gleich schnell wie vorher. **[Werte für 24 Karten](DETAILS.de.md#so-viel-bringt-es-auf-deiner-karte)**, auch alle Messungen meiner RTX 4090.

- **Strom sparen:** Klicke für KI im Dashboard auf **Ausgewogen**. Das braucht auf meiner RTX 4090 etwa 7 % weniger Energie und nur 3 % mehr Zeit ([Takt- & Power-Tabelle](DETAILS.de.md#performance-benchmarks-rtx-4090)). Vor dem Spielen auf **Für Spiele / Normal** klicken.

---

## Sicherheit & Anti-Cheat

- **Nur im RAM (0 VBIOS-Schreibzugriffe):** Auf die Grafikkarte wird nie etwas dauerhaft geschrieben. Nach dem Ausschalten ist sie zu 100 % im Werkszustand.
- **Boot-Schutz:** Wird ein Start unterbrochen, überspringt der nächste den Unlock einmal. Beim automatischen Unlock (`[I]`) überspringt `ESC` beim Start einmalig, 3 abgebrochene Starts schalten ihn selbst ab, und unter Windows kannst du ihn pausieren (Schalter **Bei jedem Start entsperren** im Programm). Eine Komplett-Übersicht liefert `bin\gpu-unlock.exe status`.
- **Offizielle NVIDIA-Treiber:** Läuft mit unveränderten Game-Ready- und Studio-Treibern.
- **Laptop im Akkubetrieb.** Schalte **Karte wach halten** für längere Akkulaufzeit aus.

### Secure Boot & Anti-Cheat

- **Am einfachsten:** **Secure Boot** im BIOS auf **Disabled** stellen.
- **Secure Boot anlassen:** `AdaUnlock_SecureBoot.cer` unter **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** **anhängen (Append)** und speichern (`F10`). Immer anhängen, dann bleiben die Schlüssel von Microsoft und dem Hersteller erhalten. Das Programm legt die Datei auf deinen PC oder Stick und zeigt dir den Weg.
- **Riot Vanguard (*Valorant* / *League of Legends*):** Getestet. Secure Boot anlassen, meinen Schlüssel hinzufügen, einmal einrichten und Windows normal starten. *(EAC, BattlEye und Ricochet wurden nicht systematisch getestet.)*

---

## Dokumentation & Hilfe

- **Doku:** [Technische Details](DETAILS.de.md) · [Standby & Auto-Boot](OPERATIONS_AND_PERSISTENCE.md) · [Handbuch](../DOCUMENTATION.md) · [Changelog](../CHANGELOG.md) · [Selbst bauen](DETAILS.de.md#build-tests--dokumentation)
- **Schnelle Hilfe:** [Schwarzer Bildschirm, Stick, Standby](https://brightraider.github.io/universal-gpu-unlock/?lang=de#help)
- **Fragen?** Im Programm auf **Log speichern** und dann auf **Problem melden** klicken. Es füllt den Bericht auf GitHub für dich aus, du fügst nur noch das Log ein und schickst ihn ab. Oder selbst ein [Issue öffnen](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose). Ich schaue es mir an.
- **Gut zu wissen:** Das ist mein privates Projekt. Du nutzt es auf eigenes Risiko.

---

## Danksagung

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pionierforschung zu GPU-Cold-States und Registerarchitektur ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Vorarbeit bei Linux `gpu-unlock` und `cmp90hx-unlock`.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Frühes Windows-WPF-Layout (inzwischen durch Python-Cockpit und `gpu-unlock.exe` ersetzt).
* **TOTORONG & JustAResearcher:** Frühe Windows-UEFI-Proof-of-Concepts.
* **Igor Wallossek (Igor'sLAB):** Technische Analysen, Leistungsverifikation und Community-Austausch.
* Ich danke **[@Solismuchengxue](https://github.com/Solismuchengxue)** besonders für seine Zeit, seine Geduld und seinen Einsatz bei der [Turing-S3-Untersuchung in #58](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58). Trotz vieler erzwungener Neustarts auf seiner HP Z6 G4 mit zwei RTX 2080 Ti à 22 GB und NVLink hat er `RUN0004` bis `RUN0018` sorgfältig dokumentiert. Dank seiner außergewöhnlich klaren WinDbg-Analysen konnte ich alle neun Abstürze Frame für Frame vergleichen.

---

## Weitere kostenlose Tools von BrightRaider

<a href="https://github.com/BrightRaider"><img src="images/brightraider-logo.png" width="22" height="22" align="absmiddle" alt="BrightRaider Logo"></a> **Von [BrightRaider](https://github.com/BrightRaider)** — schau dir gern auch meine anderen kostenlosen Open-Source-PC-Tools an:
- **[BrightRaider](https://github.com/BrightRaider/BrightRaider)** — Display-, Digital-Vibrance-, Gamma- & FPS-Tool für PC-Gaming (1 EXE ohne Installation, VibranceGUI-Nachfolger).
- **[CoreCurve](https://github.com/BrightRaider/CoreCurve)** — Per-Core-GUI für AMD-Ryzen-Curve-Optimizer-Tuning & Stabilitätstests (ideal für Ryzen-X3D-Systeme).

---

## Unterstützung

Wenn dir Universal GPU Unlock Renderzeit gespart oder deine KI-Workflows beschleunigt hat, freue ich mich über einen Kaffee zur Unterstützung weiterer Tests und Updates:

<a href='https://ko-fi.com/brightraider' target='_blank'><img height='36' style='border:0px;height:36px;' src='https://storage.ko-fi.com/cdn/kofi2.png?v=3' border='0' alt='Buy Me a Coffee at ko-fi.com' /></a>
