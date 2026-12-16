<div align="center">

# Universal GPU Unlock

[English](../README.md) | [简体中文](README.zh-CN.md) | **Deutsch** · [Projektseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de)

Pre-Boot-UEFI-Tensor-Core-Unlocker für NVIDIA RTX 40 (Ada), RTX 30 (Ampere) & RTX 20 (Turing) GPUs.

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

<img src="images/dashboard-v2.0.0.png" alt="Universal GPU Unlock Dashboard auf meiner RTX 4090" width="560" />

</div>

Ich habe das als PC-Gamer gebaut, der auf demselben Rechner lokale KI laufen lässt. NVIDIA drosselt KI-Berechnungen (`FP16/BF16`) auf GeForce-Karten. Dieses Programm schaltet die volle Leistung frei, noch bevor Windows startet, und deine Spiele laufen genau wie vorher.

- **Übersteht den Windows-Standby (S3):** Soweit ich weiß, kann das kein anderer Unlock für Windows *(RTX 30/40)*.
- **Echte KI-Praxiswerte:** FLUX.1-dev **+64 %** und MiniMax-H3-Video **+36 %** auf RTX 4090, ComfyUI **~45 %** schneller auf RTX 3060.
- **Auto-Boot ohne USB-Stick:** Einmal einrichten, danach entsperrt jeder Start von selbst.
- **Sicher für deine Karte:** Kein VBIOS-Flash, keine dauerhaften Änderungen, offizielle NVIDIA-Treiber.

## 60-Sekunden-Schnellstart

1. **Vorbereiten:** Das **[neueste ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)** herunterladen und entpacken, FAT32-USB-Stick einstecken, **`Setup.bat`** starten und `1` drücken.
2. **Entsperren:** Neu starten, mit `F8`, `F11` oder `F12` das Bootmenü öffnen, den USB-Stick wählen und eine Taste drücken:

   | Taste | Was sie macht |
   | :---: | :--- |
   | `U` | **Einmalig entsperren**, bis du den PC ausschaltest |
   | `P` | **Unlock + Standby**, auch nach dem Windows-Standby *(RTX 30/40)* |
   | `I` | **Auto-Unlock ohne USB-Stick** bei jedem Start. `INSTALL` tippen und den PC beim Neustart anlassen |

3. **Prüfen:** Unter Windows **`Check-GPU-Unlock.bat`** starten *(mit Python)* oder **`bin\gpu-unlock.exe verify --no-bench`** *(ohne)*. `UNLOCKED` oder `LOG_UNLOCK_OK` heißt: Es hat geklappt.

> [!IMPORTANT]
> **Vor dem ersten Start:** Im BIOS **CSM = Disabled** einstellen und **Secure Boot** ausschalten oder [meinen Schlüssel hinzufügen](#secure-boot--anti-cheat). Mit BitLocker den Wiederherstellungsschlüssel bereithalten.
>
> **RTX 20:** Zusätzlich `tools\Toggle-Turing-GSP.bat` als Administrator ausführen und neu starten.

<details>
<summary><b>Alle Optionen &amp; Vorschau des Bootmenüs</b></summary>
<br>

**`Setup.bat`:** `1` neuer USB-Stick · `2` USB-Stick aktualisieren · `3` versteckte `512 MB`-Partition, falls deine Windows-Boot-Partition für `I` zu klein ist · `4` Dashboard · `5` Boot-Log speichern

**Bootmenü:** `R` deinstallieren *(`REMOVE` tippen)* · `S` Windows normal starten · `L` Sprache · `Leertaste` Pause

**BIOS:** **Above 4G Decoding** und **Resizable BAR** sind optional und bringen Tempo.

**Boot-Schutz:** Wird ein Start unterbrochen, startet der nächste ganz normales Windows. Einmal neu starten, und der Unlock ist wieder da.

<img src="images/uefi-boot-menu-de.png" alt="UEFI-Bootmenü" width="760" />

</details>

<details>
<summary><b>Dashboard, Speed-Test &amp; Strom sparen</b></summary>
<br>

**`Launch-Dashboard.bat`** zeigt Live-Speed-Tests, Standby-Status, Power-Limit und Taktgrenzen. Es braucht 64-Bit-Python (`3.10–3.13`), der Speed-Test zusätzlich CUDA-PyTorch:

```
pip install torch --index-url https://download.pytorch.org/whl/cu128
```

**Taktgrenze schlägt Power-Limit:** Klicke im Dashboard auf **Sweetspot**. In meinen MiniMax-H3-Renderings auf der RTX 4090 war das bis zu **66 s schneller** als ein `70 %`-Power-Limit und hat insgesamt weniger Strom verbraucht. Vor dem Spielen klickst du auf **Gaming / Stock**.

</details>

## Unterstützte Hardware

| Generation | Karten | Windows-Standby |
| :--- | :--- | :--- |
| **RTX 40** (Ada) | RTX 4060 bis 4090, mit Ti, SUPER und 4090D · Laptops 4050 bis 4090 | Ja |
| **RTX 30** (Ampere) | RTX 3050 bis 3090 Ti · Laptops 2050 bis 3080 Ti · CMP 90HX | Ja |
| **RTX 20** (Turing) | RTX 2060 bis 2080 Ti, mit SUPER · einige Laptops · TITAN RTX · Quadro RTX · CMP 40HX / 50HX | Per Ruhezustand |

**Nicht unterstützt:** RTX 50, GTX 16 und eGPUs (USB4 / Thunderbolt).

<details>
<summary><b>Laptops, Multi-GPU &amp; Device-IDs</b></summary>
<br>

- **Laptops:** Im BIOS **dGPU-Direct (MUX)** wählen, falls vorhanden, oder im Dashboard **Idle Guard** einschalten. Er hält den Unlock im Leerlauf aktiv. Im Akkubetrieb ausschalten, dann hält der Akku am längsten.
- **Multi-GPU:** Mehrere Karten in einem PC funktionieren, auch mit Bild über die iGPU.
- **RTX 20 & Ruhezustand:** `I` nutzen und einmal `tools\Setup-FastResume.bat` ausführen. Nach dem Ruhezustand ist die Karte wieder entsperrt.
- **Device-IDs:** Alle PCI-IDs stehen in den [technischen Details](DETAILS.de.md#unterstützte-hardware).

</details>

## Performance-Benchmarks (RTX 4090)

| Workload | Werkszustand | Entsperrt | Gewinn |
| :--- | :--- | :--- | :--- |
| **FLUX.1-dev-Bild** | 25,0 s | **15,2 s** | **+64,2 %** |
| **MiniMax-H3-Video** | 304 s | **223 s** | **+36,3 %** |
| **FP16-KI-Matrix** | 132,1 TFLOPS | **208,9 TFLOPS** | **+58,1 %** |

<details>
<summary><b>Community-verifizierte Hardware &amp; Live-Benchmarks (21 Ergebnisse)</b></summary>
<br>

| Verifizierte GPU | Plattform | Gemessener Durchsatz | Gewinn | Referenz |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090 24GB** | MSI MPG X670E Carbon WIFI (`7800X3D`) | 165 -> **255,0 TFLOPS** | **+54,5 %** | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **PNY RTX 4090 24GB** | Gigabyte Z690 UD AC (`i9-13900K`) | **255,0 TFLOPS** | **+59,4 %** | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **ZOTAC RTX 4080 Trinity OC** | Gigabyte X870 AORUS ELITE WIFI7 (`9800X3D`) | **174,29 TFLOPS** |  | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4060 Laptop 8GB** | Monster Tulpar T5 (`115 W`) | 28,5 -> **53,93 TFLOPS** | **+89,2 %** | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB** | ASUS ROG Zephyrus G16 | 32,27 -> **53,79 TFLOPS** | **+66,7 %** | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **EVGA RTX 3090 Ti 24GB** | ASUS PRIME Z490-P (`i7-10700`) | **136,6 TFLOPS BF16** | **+102 %** | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 24GB** | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117,24 TFLOPS** |  | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **MSI RTX 3090 GAMING X TRIO** | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105,10 TFLOPS** |  | Community-verifiziert |
| **EVGA RTX 3080 Ti 12GB** | ASUS PRIME Z690-A | **127,61 TFLOPS** |  | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | MSI X570-A PRO | 64,5 -> **119,0 TFLOPS** | **+84,5 %** | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **Gainward RTX 3080 Phoenix 10GB** | ASRock A520M-HVS | 54,76 -> **106,05 TFLOPS** | **+93,7 %** | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 Laptop 16GB** | `155 W` TGP | 39,4 -> **73,72 TFLOPS** | **+87,1 %** | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3070 8GB** | ASUS TUF GAMING B550M-PLUS (`5600G`) | 36,9 -> **71,92 TFLOPS** | **+94,6 %** | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **RTX 3060 Ti 8GB** | MSI PRO Z790-A WIFI (`i5-14600KF`) | **61,23 TFLOPS** | **+104,4 %** | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB** | VeraCrypt + GTX 1660 SUPER | **60,95 TFLOPS** |  | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte RTX 3060 12GB** | Gigabyte B760M D2H | 24,2 -> **47,0 TFLOPS** | **+94,2 %** | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **Palit RTX 3060 12GB** | MSI MPG Z390 GAMING PLUS | **46,08 TFLOPS** | ComfyUI **~45 %** | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **RTX 3090 + RTX 3060** | ASUS TUF GAMING Z590-PLUS WIFI | **86,0 + 49,6 TFLOPS BF16** |  | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **RTX 2050 Laptop 4GB** | ASUS TUF A15 (`R5 7535HS`) | 15,44 -> **26,65 TFLOPS BF16** | **+72,6 %** | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2080 Ti 11GB** | GSP | **96,0 TFLOPS** | SDXL `42s -> 33s` | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **RTX 2060** | GSP, `172 W` | 26,4 -> **40,01 TFLOPS** | **+51,6 %** | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

Gemessen mit **`Check-GPU-Unlock.bat`**, in `FP16`, sofern nichts anderes dabeisteht. Teile dein eigenes Ergebnis in den [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions) oder [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues), ich trage es ein!

<a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26"><img src="https://github.com/user-attachments/assets/9b17608a-89c6-40f1-8744-65a2beb0d66f" alt="RTX 3080 Laptop, 73,72 TFLOPS" width="620" /></a>

<sub><b>RTX 3080 Laptop 16GB entsperrt mit 73,72 TFLOPS</b> (+87,1 %), geteilt von <a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26">@offbyoneBB</a>.</sub>

</details>

## Secure Boot & Anti-Cheat

- **Am einfachsten:** **Secure Boot** im BIOS auf **Disabled** stellen.
- **Anlassen:** Unter **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** die Datei `AdaUnlock_SecureBoot.cer` vom USB-Stick **anhängen (Append)**. Die vorhandenen Schlüssel bleiben erhalten.
- **Riot Vanguard (*Valorant* / *League of Legends*):** Getestet mit Secure Boot an und `I`, ohne Stick. *(EAC, BattlEye und Ricochet wurden nicht systematisch getestet.)*

## Dokumentation & Hilfe

[Schnelle Hilfe](https://brightraider.github.io/universal-gpu-unlock/?lang=de#help) · [Technische Details](DETAILS.de.md) · [Standby & Auto-Boot](OPERATIONS_AND_PERSISTENCE.md) · [Handbuch](../DOCUMENTATION.md) · [Changelog](../CHANGELOG.md) · [Selbst bauen](DETAILS.de.md#build-tests--dokumentation)

**Fragen?** `Setup.bat` starten, `5` drücken und das Log an ein [Issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose) hängen. Ich schaue es mir an. Das ist mein privates Projekt, du nutzt es auf eigenes Risiko.

## Danksagung

**[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)** (wegweisende Forschung, [YouTube](https://www.youtube.com/@AblationLab)), **Zagitta & WildFlash1st** (`gpu-unlock` für Linux, `cmp90hx-unlock`), **[Ahsan Umair](https://github.com/ahsanumair)** (erste Windows-Oberfläche), **TOTORONG & JustAResearcher** (frühe UEFI-Versionen für Windows), **Igor Wallossek (Igor'sLAB)** (Analyse und Messungen) und alle, die ihre Ergebnisse geteilt haben.

Wenn dir das Renderzeit spart, kannst du mir gern einen Kaffee ausgeben:

<a href="https://ko-fi.com/brightraider"><img height="36" src="https://storage.ko-fi.com/cdn/kofi2.png?v=3" alt="Buy Me a Coffee at ko-fi.com" /></a>
