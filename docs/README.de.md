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

<img src="images/dashboard-v2.0.0.png" alt="Universal GPU Unlock Dashboard auf meiner RTX 4090" width="760" />

</div>

---

Ich habe Universal GPU Unlock als PC-Gamer gebaut, der auf demselben Rechner lokale KI laufen lässt. NVIDIA drosselt auf GeForce-Karten die KI-Matrixrechnung (`FP16/BF16 -> FP32`), während die Gaming-Performance unberührt bleibt. Dieses Programm schaltet die volle KI-Leistung frei, noch bevor Windows startet: **kein VBIOS-Flash**, **kein USB-Stick nötig**, **keine dauerhaften Änderungen an der Karte**, und deine Spiele laufen genau wie vorher.

- **Für Windows gemacht, ohne Kompilieren:** Ein einzelnes Setup-Fenster (`Universal-GPU-Unlock.exe`, `< 1 MB`) mit fertigen Boot-Dateien (selbstsigniertes `AdaUnlock_SecureBoot.cer`), ohne Visual Studio/LLVM oder Python, mit eingebautem Tempo-Test, Laptop-**Idle Guard** (`D3cold`) und **komplett RAM-only**. Läuft auch vor Linux.
- **Übersteht den Windows-Standby (S3, RTX 30/40):** Soweit ich weiß, kann das kein anderer Unlock für Windows. Die Karte wird beim Aufwachen des PCs wieder entsperrt. Auf meiner RTX 4090: `224,5 TFLOPS` nach dem Start, `221,2 TFLOPS` nach dem Standby. *(RTX 20 & Modern Standby / S0ix nutzen Ruhezustand.)*
- **Echte KI-Praxiswerte:** **FLUX.1-dev +64,2 %** (`25.0s -> 15.2s`) und **MiniMax-H3-Video +36,3 %** (`304s -> 223s`) auf RTX 4090, **ComfyUI ~45 % schneller** auf RTX 3060 ([#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)), **SDXL `42s -> 33s`** auf RTX 2080 Ti ([#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)) und bis zu **`1.376,5 tok/s` `Strata`-LLM-Prefill** auf RTX 3070 ([#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)).
- **Prüfung & Details:** Die **[Projektseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de)** prüft deine Karte und führt dich durch die Einrichtung.

<a id="demo-video"></a>
<!-- TODO(v3.0): Replace with 60-90s demo video / GIF link after recording -->
<details>
<summary><b>Vorschau: Setup-Fenster (<code>Universal-GPU-Unlock.exe</code>) &amp; Platz für Demo-Video</b></summary>
<br>
<img src="images/program-de.png" alt="Universal GPU Unlock v3.0 Setup-Fenster unter Windows" width="660" />
<br>
<sub><i>Platzhalter für ein 60–90-Sekunden-Demo-Video (Setup-Fenster &rarr; Neustart-Countdown &rarr; Windows-Tempo-Test &rarr; Vorher/Nachher). Weitere Ansichten auf <a href="https://brightraider.github.io/universal-gpu-unlock/technical.html#demo-preview">GitHub Pages</a>.</i></sub>
</details>

## 60-Sekunden-Schnellstart

1. **Einrichten (`Universal-GPU-Unlock.exe`):** **[Programm herunterladen](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest/download/Universal-GPU-Unlock.exe)**, öffnen und auf **Karte entsperren** klicken. Es prüft deinen PC, holt die Dateien von GitHub und richtet alles ein. Einen USB-Stick brauchst du nicht:
   - **Einmal neu starten:** Ein schwarzer Bildschirm zählt 5 Sekunden herunter und entsperrt deine Karte, danach startet Windows. *(Lass den PC an, bis Windows da ist.)* Ab dann entsperrt jeder Start automatisch.
   - **Lieber mit USB-Stick?** Auf **USB-Stick vorbereiten** klicken und mit Schritt 2 weitermachen. Das ist gut für mehrere PCs, oder wenn du es erst einmal ausprobieren willst.
   - **PC ohne Internet?** Das **[ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)** an einem anderen PC herunterladen, entpacken und das Programm darin öffnen.
2. **Nur mit USB-Stick: Booten & Entsperren (`F8` / `F11` / `F12`):** Vom USB-Stick starten und eine Taste drücken. `[L]` wechselt die Sprache, `[Leertaste]` pausiert:
   - `[U]` **Einmalig entsperren:** Für diese Sitzung, bis du den PC ausschaltest.
   - `[P]` **Unlock + Standby:** Bleibt auch nach dem Windows-Standby aktiv *(RTX 30/40)*.
   - `[I]` **Auto-Unlock ohne USB-Stick:** Installiert einen kleinen Starttreiber. Jeder Start entsperrt automatisch, und RTX 30/40 bleiben auch nach dem Standby entsperrt. Mit `INSTALL` bestätigen. *(Der PC startet dann von selbst neu. Lass ihn an, bis Windows da ist.)*
   - `[R]` **Deinstallieren** *(`REMOVE` tippen)* / `[S]` **Windows normal starten**

   <details>
   <summary><b>Vorschau: UEFI-Bootmenü</b></summary>
   <br>
   <img src="images/uefi-boot-menu-de.png" alt="Vorschau: UEFI-Bootmenü" width="760" />
   </details>

3. **Unter Windows prüfen & optimieren:** Das Programm noch einmal öffnen. Es sagt dir, ob deine Karte entsperrt ist, misst das Tempo und öffnet das Dashboard mit Standby-Status, Power-Limit und Taktgrenzen.
   - *Python:* Nur das Dashboard braucht 64-Bit-Python (`3.10–3.13`). Der Tempo-Test läuft ohne.

> [!IMPORTANT]
> **Checkliste vor dem ersten Start:**
> - **BIOS:** **CSM = Disabled** einstellen (Pure UEFI). Das ist nötig für ein Bild und einen sauberen Treiberstart. **Above 4G Decoding** + **Resizable BAR** sind optional und bringen Tempo.
> - **Secure Boot:** Ausschalten oder [meinen Schlüssel hinzufügen](#secure-boot--anti-cheat). Mit BitLocker den Wiederherstellungsschlüssel bereithalten.
> - **RTX 20:** Die Extra-Einstellung für diese Karten schaltet das Einrichten von selbst ein. Mit USB-Stick schaltest du sie vorher im Programm ein. Für den Standby den **Ruhezustand** nutzen (das Programm legt dir auf Wunsch einen Knopf dafür auf den Desktop).

---

## Unterstützte Hardware

| Generation | Architektur | Unterstützte Modelle | Windows-Standby (S3) |
| :--- | :--- | :--- | :--- |
| **RTX 40 Serie** | **Ada Lovelace** | RTX 4090 / 4090D, RTX 4080 / SUPER, RTX 4070 Ti SUPER / Ti / SUPER / 4070, RTX 4060 Ti / 4060, RTX 4090–4050 Laptop | Ja, Single- & Multi-GPU |
| **RTX 30 Serie** | **Ampere** | RTX 3090 Ti / 3090, RTX 3080 Ti / 3080, RTX 3070 Ti / 3070, RTX 3060 Ti / 3060, RTX 3050, RTX 3080 Ti–2050 Laptop, CMP 90HX | Ja, Single- & Multi-GPU |
| **RTX 20 Serie** | **Turing** | RTX 2080 Ti, TITAN RTX, RTX 2080 / SUPER, RTX 2070 / SUPER, RTX 2060 / SUPER / Mobile, Quadro RTX, CMP 50HX / 40HX | Per Ruhezustand |

- **Plattformen & Multi-GPU:** Founders Edition und Custom-Karten, Intel (`Z390`–`Z890`) & AMD (`AM4`/`AM5`), gemischte Ada-+Turing-Dual-GPU-Setups und Headless-Systeme mit Bild über die iGPU.
- **Laptops:** Im BIOS **dGPU-Direct (MUX)** wählen, falls vorhanden (inkl. verifizierter InsydeH2O-Notebooks), oder im Dashboard **Idle Guard** einschalten, um `RTD3`-/`D3cold`-Resets zu verhindern.
- **Nicht unterstützt:** RTX 50 (Blackwell), GTX 16xx und USB4-/Thunderbolt-eGPUs. Alle 91 PCI-Device-IDs (inkl. RTX 2050 `0x25AD`, RTX 4070 AD103 `0x2709`, RTX 2060 `0x1F08`/`0x1F11`) stehen in den [Details](DETAILS.de.md#unterstützte-hardware).

<details>
<summary><b>Community-verifizierte Hardware &amp; Live-Benchmarks</b></summary>
<br>

| Verifizierte GPU | Plattform | Gemessener Durchsatz | Gewinn | Referenz |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090 24GB (`10DE:2684`)** | MSI MAG X870 TOMAHAWK WIFI (`9800X3D`, `v2.5.0`, Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, Secure Boot AN) | **274,8 TFLOPS** |  | [@CrossssoveR in #44](https://github.com/BrightRaider/universal-gpu-unlock/discussions/44) |
| **RTX 4090 24GB** | MSI MPG X670E Carbon WIFI (`7800X3D`) | 165 -> **255,0 TFLOPS** | **+54,5 %** | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **PNY RTX 4090 24GB** | Gigabyte Z690 UD AC (`i9-13900K`) | **255,0 TFLOPS** | **+59,4 %** | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **ASUS ROG RTX 4090 24GB** | ASRock Phantom Gaming X870E Nova WiFi (`9950X3D`, `v2.4.1`, Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, `600 W`, S3 ungetestet) | 140,57 -> **237,64–253,06 TFLOPS** | **+80,02 %** Peak (Bedingungen & FP32 variierten) | [@SugarFluff-WildHeart in #43](https://github.com/BrightRaider/universal-gpu-unlock/discussions/43) |
| **ZOTAC RTX 4080 Trinity OC** | Gigabyte X870 AORUS ELITE WIFI7 (`9800X3D`) | **174,29 TFLOPS** |  | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4070 12GB (`10DE:2786`) + RTX 2060 6GB (`10DE:1F08`)** | ASUS ROG Strix B550 (`5900X`, `v2.5.0`, Dual-GPU gemischt, `GPU_UNLOCK`, Cold-/Warm-Boot OK) | **88,6** / **37,8 TFLOPS** (`90,7` BF16) | **+36,5 %** / **+54–63 %** | [@ECR-S in #47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4060 8GB** | Desktop (`v2.3.2`) | ComfyUI & Topaz | **+30 %+** | [@khladky in #46](https://github.com/BrightRaider/universal-gpu-unlock/discussions/46) |
| **RTX 4060 Laptop 8GB** | Monster Tulpar T5 (`115 W`) | 28,5 -> **53,93 TFLOPS** | **+89,2 %** | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB** | ASUS ROG Zephyrus G16 | 32,27 -> **53,79 TFLOPS** | **+66,7 %** | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **EVGA RTX 3090 Ti 24GB** | ASUS PRIME Z490-P (`i7-10700`) | **136,6 TFLOPS BF16** | **+102 %** | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 24GB** | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117,24 TFLOPS** |  | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **MSI RTX 3090 GAMING X TRIO** | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105,10 TFLOPS** |  | Community-verifiziert |
| **EVGA RTX 3080 Ti 12GB** | ASUS PRIME Z690-A | **127,61 TFLOPS** |  | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | MSI X570-A PRO | 64,5 -> **119,0 TFLOPS** | **+84,5 %** | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **Gainward RTX 3080 Phoenix 10GB** | ASRock A520M-HVS | 54,76 -> **106,05 TFLOPS** | **+93,7 %** | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Notebook UEFI (Hybrid, `155 W` TGP) | 39,4 -> **73,72 TFLOPS** (`7.00x` CUDA) | **+87,1 %** | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3070 8GB** | ASUS TUF GAMING B550M-PLUS (`5600G`) | 36,9 -> **71,92 TFLOPS** | **+94,6 %** | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **RTX 3060 Ti 8GB** | MSI PRO Z790-A WIFI (`i5-14600KF`) | **61,23 TFLOPS** | **+104,4 %** | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB** | VeraCrypt + GTX 1660 SUPER | **60,95 TFLOPS** |  | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte RTX 3060 12GB** | Gigabyte B760M D2H | 24,2 -> **47,0 TFLOPS** | **+94,2 %** | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **Palit RTX 3060 12GB** | MSI MPG Z390 GAMING PLUS | **46,08 TFLOPS** | ComfyUI **~45 %** | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **RTX 3090 + RTX 3060** | ASUS TUF GAMING Z590-PLUS WIFI | **86,0 + 49,6 TFLOPS BF16** |  | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **RTX 2050 Laptop 4GB** | ASUS TUF A15 (`R5 7535HS`) | 15,44 -> **26,65 TFLOPS BF16** | **+72,6 %** | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2080 Ti 11GB** | GSP | **96,0 TFLOPS** | SDXL `42s -> 33s` | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **RTX 2060 (`10DE:1F08`)** | ASUS TUF GAMING X570-PLUS (`5950X`, GSP, `172 W`) | 26,4 -> **40,01 TFLOPS** | **+51,6 %** | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

> [!TIP]
> Gemessen mit dem Tempo-Test dieses Tools, in `FP16`, sofern nichts anderes dabeisteht. Teile dein eigenes Ergebnis in den [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) oder [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues), ich trage es ein!

</details>

---

## Performance-Benchmarks (RTX 4090)

| Workload / Format | Werkszustand | Entsperrt | Gemessener Effekt |
| :--- | :--- | :--- | :--- |
| **FLUX.1-dev Sampling** | 1.20 it/s (25.0s) | **1.97 it/s (15.2s)** | **+64,2 % schneller** |
| **MiniMax-H3 Video DiT** | 15.20 s/it (304s) | **11.15 s/it (223s)** | **+36,3 % schneller** |
| **FP16 KI-Matrix ($4096^2$)** | 132.1 TFLOPS | **208.9 TFLOPS** | **+58,1 %** |
| **BF16 -> FP32 KI-Matrix ($8192^2$)** | 149.3 TFLOPS | **167.4 TFLOPS** | **+12,1 %** |
| **FP32 CUDA-Shader** | 51.3 TFLOPS | **48.7 TFLOPS** | **Werkszustand** *(Spiele)* |
| **VRAM-Kopierbandbreite** | 733.4 GB/s | **707.2 GB/s** | **Werkszustand** |

- **Warum KI schneller wird (und Spiele gleich bleiben):** NVIDIA drosselt nur die gemischte Rechnung (`FP16/BF16 -> FP32`), die Bild- und Videogeneratoren und KI-Training nutzen. Spiele-Shader (`FP32`) und VRAM laufen vorher wie nachher mit Werksleistung.
- **Mehr Leistung pro Watt (Taktgrenze + Undervolt schlägt Power-Limit):** Klicke für KI im Dashboard auf **Ausgewogen** oder **Sparsam** (`2445` / `2295 MHz` auf der RTX 4090), idealerweise zusammen mit einem leichten **Undervolt** (`~975 mV`). Gegenüber einem `70 %`-Power-Limit war **Ausgewogen** **66 s schneller**, und **Sparsam** rechnete immer noch **34,6 s schneller** bei gleichzeitig weniger Gesamtenergie ([Takt- & Power-Tabelle](DETAILS.de.md#performance-benchmarks-rtx-4090)). Vor dem Spielen auf **Für Spiele / Normal** klicken.

Mehr in den [technischen Details](DETAILS.de.md).

---

## Sicherheit & Anti-Cheat

- **Nur im RAM (0 VBIOS-Schreibzugriffe):** Auf die Grafikkarte wird nie etwas dauerhaft geschrieben. Nach dem Ausschalten ist sie zu 100 % im Werkszustand.
- **Boot-Schutz:** Wird ein Start unterbrochen, überspringt der nächste den Unlock einmal. Beim automatischen Unlock (`[I]`) überspringt `ESC` beim Start einmalig, 3 abgebrochene Starts schalten ihn selbst ab, und unter Windows kannst du ihn pausieren (Schalter **Bei jedem Start entsperren** im Programm). Eine Komplett-Übersicht liefert `bin\gpu-unlock.exe status`.
- **Offizielle NVIDIA-Treiber:** Läuft mit unveränderten Game-Ready- und Studio-Treibern.
- **Laptop im Akkubetrieb:** Für maximale Laufzeit **Idle Guard** im Dashboard ausschalten.

### Secure Boot & Anti-Cheat

- **Am einfachsten:** **Secure Boot** im BIOS auf **Disabled** stellen.
- **Secure Boot anlassen:** `AdaUnlock_SecureBoot.cer` vom USB-Stick unter **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** **anhängen (Append)** und speichern (`F10`). Immer anhängen, dann bleiben die Schlüssel von Microsoft und dem Hersteller erhalten.
- **Riot Vanguard (*Valorant* / *League of Legends*):** Getestet. Secure Boot anlassen, einmal **`[I]`** installieren, Stick abziehen und normal booten. *(EAC, BattlEye und Ricochet wurden nicht systematisch getestet.)*

---

## Dokumentation & Hilfe

- **Doku:** [Technische Details](DETAILS.de.md) · [Standby & Auto-Boot](OPERATIONS_AND_PERSISTENCE.md) · [Linux / Multi-Boot](LINUX.md) · [Handbuch](../DOCUMENTATION.md) · [Changelog](../CHANGELOG.md) · [Selbst bauen](DETAILS.de.md#build-tests--dokumentation)
- **Schnelle Hilfe:** [Schwarzer Bildschirm, Stick, Standby](https://brightraider.github.io/universal-gpu-unlock/?lang=de#help)
- **Fragen?** Im Programm auf **Log speichern** und dann auf **Problem melden** klicken. Es schreibt den Bericht mit dem Log für dich, du fügst ihn nur noch ein und schickst ihn ab. Oder selbst ein [Issue öffnen](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose). Ich schaue es mir an.
- **Gut zu wissen:** Das ist mein privates Projekt. Du nutzt es auf eigenes Risiko.

---

## Danksagung

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pionierforschung zu GPU-Cold-States und Registerarchitektur ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Vorarbeit bei Linux `gpu-unlock` und `cmp90hx-unlock`.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Frühes Windows-WPF-Layout (inzwischen durch Python-Cockpit und `gpu-unlock.exe` ersetzt).
* **TOTORONG & JustAResearcher:** Frühe Windows-UEFI-Proof-of-Concepts.
* **Igor Wallossek (Igor'sLAB):** Technische Analysen, Leistungsverifikation und Community-Austausch.

---

## Weitere kostenlose Tools von BrightRaider

<a href="https://github.com/BrightRaider"><img src="images/brightraider-logo.png" width="22" height="22" align="absmiddle" alt="BrightRaider Logo"></a> **Von [BrightRaider](https://github.com/BrightRaider)** — schau dir gern auch meine anderen kostenlosen Open-Source-PC-Tools an:
- **[BrightRaider](https://github.com/BrightRaider/BrightRaider)** — Display-, Digital-Vibrance-, Gamma- & FPS-Tool für PC-Gaming (1 EXE ohne Installation, VibranceGUI-Nachfolger).
- **[CoreCurve](https://github.com/BrightRaider/CoreCurve)** — Per-Core-GUI für AMD-Ryzen-Curve-Optimizer-Tuning & Stabilitätstests (ideal für Ryzen-X3D-Systeme).

---

## Unterstützung

Wenn dir Universal GPU Unlock Renderzeit gespart oder deine KI-Workflows beschleunigt hat, freue ich mich über einen Kaffee zur Unterstützung weiterer Tests und Updates:

<a href='https://ko-fi.com/brightraider' target='_blank'><img height='36' style='border:0px;height:36px;' src='https://storage.ko-fi.com/cdn/kofi2.png?v=3' border='0' alt='Buy Me a Coffee at ko-fi.com' /></a>
