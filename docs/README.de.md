<div align="center">

# Universal GPU Unlock

[English](../README.md) | [简体中文](README.zh-CN.md) | **Deutsch** · [Interaktiver Showcase](https://brightraider.github.io/universal-gpu-unlock/) ([index.html](index.html))

Pre-Boot-UEFI-Tensor-Core-Unlocker für NVIDIA RTX 40 (Ada), RTX 30 (Ampere) & RTX 20 (Turing) GPUs.

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Release Version](https://img.shields.io/badge/Release-v2.3.6-blue?logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/tag/v2.3.6)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Safety](https://img.shields.io/badge/Safety-RAM--Only-success.svg)](#sicherheit--anti-cheat)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

<p>
  Persistenter ACPI S3 Sleep · Stickloser Auto-Boot · Secure Boot &amp; Vanguard getestet · PyTorch, CUDA &amp; WSL2
</p>

<img src="images/dashboard-v2.0.0.png" alt="Universal GPU Unlock Dashboard — Live S3 ARMED Status &amp; Power-Limit-Steuerung" width="760" />

</div>

---

Ich habe Universal GPU Unlock als PC-Gamer gebaut, der auf demselben Rechner lokale KI-Workloads ausführt. NVIDIA drosselt in regulären GeForce-Karten die KI-Matrixrechnung (`FP16/BF16 -> FP32`), während normale Gaming-Performance komplett unberührt bleibt. Dieser UEFI-Pre-Boot-Unlocker schaltet die volle KI-Leistung frei — mit **null VBIOS-Flash**, **automatischem Start ohne USB-Stick (`[I]`)**, **Windows-Standby-Schutz (`[P]` / `[I]`)** sowie **Secure-Boot- und Riot-Vanguard-Kompatibilität** (`0` permanente Änderungen, `0 %` Unterschied beim Spielen).

- **Echte KI-Praxiswerte (neben synthetischen TFLOPS):** Bis zu **+64,2 % schneller bei FLUX.1-dev** (`25.0s -> 15.2s`, RTX 4090), **+36,3 % MiniMax-H3 Video-DiT** (`304s -> 223s`, RTX 4090), **~45 % schneller in ComfyUI** (RTX 3060 [#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)), **SDXL `42s -> 33s`** (RTX 2080 Ti [#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)) und **bis zu `1.376,5 tok/s` LLM-Prefill** (`Strata` auf RTX 3070 [#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)) — bei unverändertem `FP32`-Gaming-Werkszustand.
- **Generischer Pre-OS-UEFI-Booter & Web-Übersicht:** Der Hauptfokus liegt auf **Windows** (Dashboard, `gpu-unlock.exe`, Sleep & Anti-Cheat), da die Freischaltung aber bereits **vor jedem OS-Start** im UEFI läuft, funktioniert der Unlocker generisch auch unter **Linux & Multi-Boot**. Interaktive Benchmarks und Setup-Kompass gibt es auf **[GitHub Pages](https://brightraider.github.io/universal-gpu-unlock/)** bzw. in der **[Vorschau](#demo--vorschau)**.

## 60-Sekunden-Schnellstart

1. **Vorbereiten (`Setup.bat`):** **[Universal_GPU_Unlock_v2.3.6.zip](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)** herunterladen und entpacken, FAT32-USB-Stick einstecken und **`Setup.bat`** starten:
   - `[1]` **USB-Stick neu einrichten** / `[2]` **Vorhandenen USB-Stick aktualisieren** *(inkl. automatischer BitLocker-, Secure-Boot-, Sleep- & BIOS-Vorabprüfung)*
   - `[3]` **Versteckte `512 MB` `GPU_UNLOCK`-Partition anlegen** *(optional — ermöglicht Boot ohne USB-Stick selbst auf `100 MB` kleinen Windows-Boot-Partitionen)*
   - `[4]` **Dashboard öffnen** / `[5]` **Neuestes Boot-Log exportieren** *(kopiert `RUN*.TXT` nach `Boot-Logs\`)*
2. **Booten & Entdrosseln (`F8` / `F11` / `F12`):** Das groß skalierte UEFI-Menü prüft beim Start live **CSM & Resizable BAR** (**`[L]`** schaltet `EN` / `简体中文` / `DE` um, **`[Space]`** pausiert):
   - `[U]` **Einmalig entsperren:** Nur für diese Sitzung *(nach komplettem Ausschalten wieder Werkszustand)*.
   - `[P]` **Unlock + Windows Standby:** Hält den Unlock über Windows Sleep (`ACPI S3`) aktiv *(unterstützt auf allen RTX 30/40 — Single- & Multi-GPU; auf RTX 20 stattdessen `[U]` oder `[I]` + Ruhezustand)*.
   - `[I]` **Auto-Unlock ohne USB (`Stickless`):** Installiert einen kleinen UEFI-Starttreiber, damit der PC künftig ohne USB-Stick automatisch entsperrt startet — inkl. Standby-Schutz auf **RTX 30/40** *(mit `INSTALL` + Enter bestätigen)*.
   - `[R]` **Deinstallieren** (`REMOVE` + Enter) / `[S]` **Normal (Stock) starten**.
   - *Bestehendes Stickless `[I]` aktualisieren?* Vom neuen USB-Stick starten und `[I]` wählen — `Setup.bat` warnt vorab, falls bei älteren Versionen zuerst `[R]` -> Neustart -> `[I]` nötig ist.

   <a id="demo--vorschau"></a>
   <details>
   <summary><b>Vorschau: Vergrößertes UEFI-Bootmenü &amp; Walkthrough-Anker (<code>[L] EN / 中文 / DE</code>, Live-CSM- &amp; ReBAR-Prüfung)</b></summary>
   <br>
   <img src="images/uefi-boot-menu-de.png" alt="Universal GPU Unlock Vergrößertes UEFI-Bootmenü mit Live-CSM-, Resizable-BAR-Prüfung und Sprachumschalter" width="760" />
   <br>
   <sub><i>Demo- &amp; Walkthrough-Anker (<code>#demo--vorschau</code>): Interaktiver GPU-Vergleich &amp; Setup-Kompass auf <a href="https://brightraider.github.io/universal-gpu-unlock/#demo-preview">GitHub Pages</a>.</i></sub>
   </details>

3. **Unter Windows prüfen & optimieren:** **`Launch-Dashboard.bat`** öffnen (grafisches Cockpit für Speed-Tests, Sleep-Status, 1-W-Power-Limit und Boost-Taktgrenzen) oder **`Check-GPU-Unlock.bat`** (kurzer Terminal-Check).
   - *Optionales KI-Benchmark-Setup:* **64-Bit-Python (`3.10–3.13`)** + CUDA-PyTorch per `pip install torch --index-url https://download.pytorch.org/whl/cu128` installieren *(veraltetes `cu121` meiden; `bin\gpu-unlock.exe verify --no-bench` prüft Unlock & Sleep auch ganz ohne Python)*.

> [!IMPORTANT]
> **BIOS- & RTX-20-Checkliste vor dem ersten Start:**
> - **BIOS CSM = Disabled (Pure UEFI)** ist **zwingend** nötig, um schwarze Bildschirme oder Error Code 43 zu vermeiden. **Above 4G Decoding** + **Resizable BAR** bringen optional +10–15 % Speed und blockieren den Unlock nicht, wenn sie aus sind.
> - **RTX 20 / `CMP 40HX` (Turing):** `tools\Toggle-Turing-GSP.bat` als Administrator ausführen und neu starten, damit Windows nicht mit **Error Code 43** stoppt ([#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31), [#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18)).
> - **RTX 20 / Turing Standby:** Klassischer Windows-Standby setzt RTX-20-Karten zurück (deshalb ist `[P]` bei reinen RTX-20-Systemen ausgeblendet). Nutze **Neustart** oder **Ruhezustand (`[I]` + `tools\Setup-FastResume.bat`)**, falls der Unlock über den Schlafzustand bleiben soll ([#33](https://github.com/BrightRaider/universal-gpu-unlock/issues/33)).

---

## Unterstützte Hardware

| Generation | Architektur | Unterstützte Modelle | Stickless `[I]` ESP / Hinweis |
| :--- | :--- | :--- | :--- |
| **RTX 40 Serie** | **Ada Lovelace** | RTX 4090 / 4090D, RTX 4080 / SUPER, RTX 4070 Ti SUPER / Ti / SUPER / 4070, RTX 4060 Ti (8GB/16GB) / 4060, RTX 4090–4050 Laptop | ~85 MB ESP *(bei 100-MB-ESP `Setup.bat [3]` nutzen; ACPI-S3-Sleep unterstützt — Single & Multi-GPU)* |
| **RTX 30 Serie** | **Ampere** | RTX 3090 Ti / 3090, RTX 3080 Ti / Laptop, RTX 3080 / Laptop, RTX 3070 Ti / 3070 / Laptop, RTX 3060 Ti / 3060, RTX 3050 Ti / 3050 / Laptop, RTX 2050 Mobile, CMP 90HX | ~85 MB ESP *(bei 100-MB-ESP `Setup.bat [3]` nutzen; ACPI-S3-Sleep unterstützt — Single & Multi-GPU)* |
| **RTX 20 Serie** | **Turing** (`TU102`/`TU104`/`TU106`) | RTX 2080 Ti, TITAN RTX, RTX 2080 / SUPER, RTX 2070 / SUPER, RTX 2060 / SUPER / Mobile & Max-Q, CMP 50HX / 40HX, Quadro RTX | ~28 MB ESP *(passt auf `100 MB`-ESP; erfordert GSP; kein ACPI-S3-Sleep — Neustart oder S4 Hibernate)* |

- **Plattformen & Multi-GPU:** Läuft mit Founders Edition und Custom-Karten auf Intel (`Z390`–`Z890`) & AMD (`AM4`/`AM5`), Multi-Drive-/VeraCrypt-Systemen sowie **Multi-GPU / Headless Compute** (Bild über iGPU, dedizierte GPU für KI, inkl. Single- und Multi-GPU-Sleep auf allen unterstützten RTX-30/40-Karten).
- **Hardware-Grenzen & Notebooks:** **RTX 50 (Blackwell)**, **GTX 16xx** und **USB4-/Thunderbolt-eGPUs** werden nicht unterstützt. Auf **Notebooks** möglichst im BIOS **dGPU-Direct (MUX)** wählen oder im Dashboard / über `tools\Setup-FastResume.bat` den **Idle Guard** aktivieren, damit Stromsparmechanismen die Karte im Leerlauf nicht zurücksetzen.

<details>
<summary><b>Alle PCI-Device-IDs &amp; technische Hardware-Grenzen</b></summary>
<br>

Vollständige Definitionen stehen in [src/gpu_device_ids.h](../src/gpu_device_ids.h):

| Generation | Unterstützte PCI-Device-IDs (`10DE`) |
| :--- | :--- |
| **Ada (RTX 40)** | `0x2684`, `0x2685`, `0x2689`, `0x2702`, `0x2703`, `0x2704`, `0x2705`, `0x2717`, `0x2757`, `0x2782`, `0x2783`, `0x2786`, `0x2788`, `0x27a0`, `0x27e0`, `0x2803`, `0x2805`, `0x2807`, `0x2808`, `0x2820`, `0x2860`, `0x2882`, `0x28a0`, `0x28a1`, `0x28e0`, `0x28e1` |
| **Ampere (RTX 30)** | `0x2204`, `0x2208`, `0x2206`, `0x220a`, `0x2216`, `0x2207`, `0x2420`, `0x2460`, `0x2482`, `0x2484`, `0x2487`, `0x2488`, `0x2489`, `0x249c`, `0x249d`, `0x24dc`, `0x2503`, `0x2504`, `0x2507`, `0x2508`, `0x2544`, `0x2520`, `0x2560`, `0x2582`, `0x2584`, `0x25a0`, `0x25a2`, `0x25a5`, `0x25ad`, `0x25e0`, `0x25e2`, `0x25ec`, `0x25ed` |
| **Turing (RTX 20)** | `0x1E04`, `0x1E07`, `0x1E02`, `0x1E81`, `0x1E82`, `0x1E87`, `0x1E84`, `0x1E91`, `0x1E89`, `0x1F02`, `0x1F07`, `0x1F06`, `0x1F0B`, `0x1F47`, `0x1F03`, `0x1F08`, `0x1F11`, `0x1F12`, `0x1F15`, `0x1F36`, `0x1E09`, `0x1EB0`, `0x1EB1`, `0x1E30`, `0x1E35` |

- **RTX 50 (Blackwell, z. B. `GB202`/`GB206` `0x2d04`):** Besitzt denselben `FUSE_SS_FMLA32`-Limiter (`FEAT_OVR_PLM = 0xfffffb8f`, nur PL3), hat aber keinen bekannten SEC2-Falcon-Pfad (`0xbadf5720`), weshalb aktuell kein Unlock existiert.
- **GTX 16xx (`TU116`/`TU117`):** Besitzt keine Tensor Cores; selbst nach erfolgreichen UEFI-Writes bricht Windows `nvlddmkm` in `RmInitAdapter` mit **Error Code 43** ab.
- **USB4- / Thunderbolt-eGPUs (z. B. `ASM2464PD`):** Für interne PCIe-Slots entwickelt; getunnelte eGPUs bergen Risiken durch `ConnectController` / ACPI-`_PR0`/D3Cold-Ketten vor `ExitBootServices` sowie Tunnel-Resets (`Usb4DeviceRouter` / Linux `thunderbolt`).
- **Laptop-MUX, `RTD3` & Root-Port-`D3cold`:** Auf MUX-Notebooks vor allen OS-Tweaks zuerst **`BIOS -> Graphic Device: Discrete Graphics` (`dGPU-Direct`)** wählen (verhindert Hybrid-Power-Gating komplett). Im Hybrid-/Optimus-Modus reicht auf manchen Geräten `RMDisableRtd3=1` allein (z. B. `25a2` auf ASUS TUF A15), während Systeme mit `_PR3`/`PMCSR=D3` auf dem Parent PCIe Root Port zusätzlich `D3cold`-Schutz benötigen (`Idle Guard` aktiviert beides auf Mobile-Plattformen automatisch; Thunderbolt/USB4 bei Boot-Logo-Freeze im BIOS testweise deaktivieren). Auf **Lenovo-Legion**-Modellen deutet ein Boot-Logo-Freeze nach FLR mit voll drehenden Lüftern bei weiter funktionierender CapsLock-LED / `Strg+Alt+Entf` / Power-Taste auf ein EC-/FLR-Soft-Lockup hin.
- **Custom-PCB-Mobile-ReBAR & `bcdedit /application BOOTAPP`:** Bei `GA106M`-Mobile-Dies (`0x2520` / `0x2560`) auf Custom-Desktop-PCBs booten `2 GiB` / `16 GiB` ReBAR oft normal, während `32 GiB` noch vor dem OS-Kernel hängt. `BOOTX64.EFI` (`Subsystem = 10`, `EFI_APPLICATION`) lässt sich unter Windows nicht über `bcdedit /application BOOTAPP` (`Subsystem = 16`) einbinden (`0xc000007b`); stattdessen UEFI-Boot-Order oder Stickless `[I]` nutzen.
- **MSI Z390 / Z790 & DXE-Diagnose:** Siehe [OPERATIONS_AND_PERSISTENCE.md](OPERATIONS_AND_PERSISTENCE.md#dxe-dispatch-diagnostics-issue-27) (inkl. hardware-verifiziertem Workaround per interner ESP UEFI-Shell / `startup.nsh`, falls die Firmware `DriverOrder` überspringt).

</details>

<details>
<summary><b>Community-verifizierte Hardware &amp; Benchmarks</b></summary>
<br>

| Verifizierte GPU | Architektur | Mainboard & Plattform | Gemessener Durchsatz | Referenz |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 2060** | Turing (`sm_75`) | Pure UEFI (`v2.3.4` + GSP-Modus, `172 W`, `[U]` & `[I]`) | **40.01 TFLOPS FP16** (`+51,6 %` ggü. `26,4`-Referenz, `FMLA32 40.42`, `FP32 6.25`) | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |
| **RTX 2080 Ti 11GB (`10DE:1E04`)** | Turing (TU102) | Pure UEFI (`v2.1.5+` + GSP-Modus) | **84.82–96.0 TFLOPS FP16** (`FMLA32 81.28`, `6.73x` über FP32, SDXL `42s -> 33s`) | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | Ampere (GA107) | ASUS TUF A15 (`R5 7535HS`, Hybrid, `ReBAR 4GB`, `-lgc 405–1785`) | **26.65–26.81 TFLOPS BF16** (`+72,6 %` ggü. `15,44`), **12.27 TFLOPS TF32** (`+58,9 %` ggü. `7,72`), `14.99 FP16` | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **Palit RTX 3060 12GB** | Ampere (GA106 LHR) | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS FP16** (`~45 %` schneller in ComfyUI) | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **Gigabyte RTX 3060 12GB (`10DE:2504`)** | Ampere (GA106) | Gigabyte B760M D2H (`ReBAR 16GB`) | **47.0 TFLOPS FP16** (`24.2 -> 47.0`, `+94.2 %`, USB & Stickless `[I]`) | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | MSI PRO Z790-A WIFI DDR4 (`i5-14600KF`) | **61.23 TFLOPS FP16 (`+104.4 %`) / 61.97 TFLOPS BF16** (`60.19 BF16` bei `74 %` Last) | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | VeraCrypt `1.25.9` UEFI + Dual-GPU (`GTX 1660 SUPER` übersprungen, `ReBAR 8GB`, `S3`) | **60.95 TFLOPS FP16 / 69.34 TFLOPS BF16** (`S3 ARMED`) | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **RTX 3070 8GB (`10DE:2484`)** | Ampere (GA104) | ASUS TUF GAMING B550M-PLUS (`5600G` iGPU, `ReBAR 8GB`, `GPU_UNLOCK`, Fast Boot aus) | **71.92 TFLOPS FP16 / 72.11 TFLOPS BF16** (`+94,6 %` ggü. `36,9`, `35.63 TF32`, `S3 ARMED`) | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **Gainward RTX 3080 Phoenix 10GB** | Ampere (GA102) | ASRock A520M-HVS (`AM4`) | **106.05 TFLOPS FP16** (`54.76 -> 106.05`, `+93.7 %`) | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Ampere (GA104) | Notebook UEFI (Hybrid, `ReBAR 16GB`, `155 W` TGP) | **73.72 TFLOPS FP16** (`+87,1 %` ggü. `39,4`-Referenz, `7.00x` CUDA, `0 %` Vorlast; CLI `70.70` / `76.34` BF16) | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | ASUS PRIME Z690-A | **127.61 TFLOPS FP16** | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | MSI X570-A PRO | **119.0 TFLOPS** (`64.5 -> 119.0`, `+84.5 %`) | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3090 24GB** | Ampere (GA102) | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117.24 TFLOPS FP16** | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **MSI RTX 3090 GAMING X TRIO 24G** | Ampere (GA102) | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105.10 TFLOPS** | Community-verifiziert |
| **EVGA RTX 3090 Ti 24GB** | Ampere (GA102-350) | ASUS PRIME Z490-P (`i7-10700`) | **132.4 TFLOPS FP16 / 136.6 TFLOPS BF16** (`+102 %`) | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **Dual-GPU: HP RTX 3090 (`280 W`) + EVGA 3060** | Ampere (GA102 + GA106) | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 TFLOPS BF16 (`3090`) / 49.6 TFLOPS BF16 (`3060`)** | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **RTX 4060 Laptop 8GB (`10DE:28A0`)** | Ada (AD107) | Monster Tulpar T5 v23.1.2 (InsydeH2O, `ReBAR 8GB`, `115 W` PL) | **53.93 TFLOPS FP16 / 51.0 TFLOPS BF16** (`+89,2 %` ggü. `28,5`-Referenz, `6.56x` CUDA, `D3cold: PROTECTED`) | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB (`10DE:28E0`)** | Ada (AD107) | ASUS ROG Zephyrus G16 GU605MV (`MSHybrid`, `ReBAR 8GB`) | **53.79 TFLOPS FP16 (`+66,7 %`) / 54.38 TFLOPS BF16 (`+68,8 %`)** (ggü. `32,27` / `32,21`-Referenz) | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **ZOTAC RTX 4080 Trinity OC** | Ada (AD103) | GIGABYTE X870 AORUS ELITE WIFI7 (`9800X3D`) | **174.29 TFLOPS FP16** | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **PNY RTX 4090 24GB** | Ada (AD102) | Gigabyte Z690 UD AC-Y1 (`i9-13900K`) | **255.0 TFLOPS** (`+59.4 %`, `+15–25 %` ComfyUI) | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **RTX 4090 24GB** | Ada (AD102) | MSI MPG X670E Carbon WIFI (`7800X3D iGPU`) | **255.0 TFLOPS FP16** (`165 -> 255`, `+54.5 %`, Multi-Drive-ESP, Headless & S3) | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) · [#14](https://github.com/BrightRaider/universal-gpu-unlock/issues/14) · [#25](https://github.com/BrightRaider/universal-gpu-unlock/issues/25) |
| **RTX 4090 24GB** | Ada (AD102) | Hybrid iGPU / Multi-Display UEFI | Display-Handover & LoRA-Training-Speedup verifiziert | [@gabrielfougeron in #5](https://github.com/BrightRaider/universal-gpu-unlock/issues/5) |
| **ASUS WS C621E SAGE Workstation** | Multi-Socket Xeon | ASPEED AST2500 BMC / IPMI | Multi-Console-Isolation verifiziert | [@andvalb in #2](https://github.com/BrightRaider/universal-gpu-unlock/issues/2) |

<p align="center">
  <a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26">
    <img src="https://github.com/user-attachments/assets/9b17608a-89c6-40f1-8744-65a2beb0d66f" alt="RTX 3080 Laptop 16GB entsperrt mit 73,72 TFLOPS FP16 im Universal GPU Unlock Dashboard" width="760" />
  </a>
  <br>
  <sub><b>RTX 3080 Laptop 16GB (<code>10DE:249c</code>) entsperrt mit 73,72 TFLOPS FP16</b> (+87,1 % ggü. 39,4 TFLOPS Referenz, 7.00x CUDA, 155 W TGP) — geteilt von <a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26">@offbyoneBB in Discussion #26</a>.</sub>
</p>

> [!NOTE]
> **Weitere Turing-Berichte vor `v2.1.5` (`CMP 40HX` / `TU104-150`):** Während die **RTX 2060** inzwischen mit `v2.3.4` + GSP-Modus verifiziert ist ([Discussion #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38)), betrafen ältere `v1.8.x`-Meldungen zu **CMP 40HX (`0x1F0B`, [#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18) / [#29](https://github.com/BrightRaider/universal-gpu-unlock/issues/29))** und **RTX 2060 `TU104-150` (`0x1E89`, [#20](https://github.com/BrightRaider/universal-gpu-unlock/issues/20))** noch die reine `v1.8.x`-Erkennung vor dem `v2.1.5`-Unlock-Fix und warten aktuell noch auf `EnableGpuFirmware=1`-Messwerte ([#15](https://github.com/BrightRaider/universal-gpu-unlock/issues/15)).

> [!TIP]
> Alle Messwerte wurden mit **`Check-GPU-Unlock.bat`** (bzw. **`gpu-unlock.exe verify`**) unter Windows erfasst. Weitere Board-/Laptop-Ergebnisse sind in Discussions oder Issues jederzeit willkommen!

</details>

---

## Performance-Benchmarks (RTX 4090)

| Workload / Format | Werkszustand | UEFI-Unlock | Gemessener Effekt |
| :--- | :--- | :--- | :--- |
| **FLUX.1-dev Sampling** | 1.20 it/s (25.0s) | **1.97 it/s (15.2s)** | **+64.2 % schneller** |
| **MiniMax-H3 Video DiT** | 15.20 s/it (304s) | **11.15 s/it (223s)** | **+36.3 % schneller** |
| **FP16 KI-Matrix ($4096^2$)** | 132.1 TFLOPS | **208.9 TFLOPS** | **+58.1 %** *(L2-Cache-Sweetspot)* |
| **BF16 -> FP32 KI-Matrix ($8192^2$)** | 149.3 TFLOPS | **167.4 TFLOPS** | **+12.1 %** |
| **FP32 CUDA-Shader** | 51.3 TFLOPS | **48.7 TFLOPS** | **Werkszustand** *(kein Einfluss auf Spiele)* |
| **VRAM-Kopierbandbreite** | 733.4 GB/s | **707.2 GB/s** | **Werkszustand** |

- **Warum KI schneller wird (Spiele aber gleich bleiben):** NVIDIA drosselt ab Werk speziell 32-Bit-Matrixberechnungen für KI (`FP16/BF16 -> FP32`), die Bild-/Video-Generatoren und KI-Training nutzen — normale Spiel-Shader (`FP32`) und VRAM bleiben unverändert auf Werksniveau. *(Mit `torch.backends.cudnn.benchmark = True` oder ComfyUI-Autotuning kommen oft noch **+15 % bis +35 %** oben drauf.)*
- **Mehr Leistung pro Watt (Taktgrenze statt Watt-Limit):** Statt einfach nur das Watt-Limit zu drosseln, begrenzt **`Launch-Dashboard.bat`** über **Sweetspot** oder **Max Eff** den maximalen GPU-Boost-Takt. Im Langzeit-Render auf einer RTX 4090 rechnet das bis zu **66 s schneller** und verbraucht insgesamt weniger Strom als ein `70 %`-Power-Limit — vor dem Spielen kurz **Gaming / Stock** drücken, damit der Takt wieder frei ist. *(Messwerte in [DOCUMENTATION.md](../DOCUMENTATION.md#1353-ada-rtx-4090-efficiency-sweetspot--clock-capping-vs-power-limiting).)*

<details>
<summary><b>Technische Architektur &amp; Workload-Skalierung</b></summary>

- **Register-, `cuBLASLt`- & `-lgc`-Details:** `FUSE_SS_FMLA32` drosselt `FMLA32` (`FP16/BF16 -> FP32`), während reines `FMLA16` (`FP16 -> FP16`) ab Werk ungedrosselt läuft (`Check-GPU-Unlock.bat` prüft `FMLA32/FMLA16`; `cudnn.benchmark = True` umgeht konservative `cuBLASLt`-Heuristiken). Per `nvidia-smi -lgc` (z. B. `210,2450` / `210,2300` auf einer RTX 4090, optional mit `+600–700 MHz` VRAM) setzt **Sweetspot** / **Max Eff** die Taktgrenze und **Gaming / Stock** hebt sie mit `-rgc` wieder auf.

- **Warum ist der Gewinn bei $4096 \times 4096$ (+58.1 %) am größten?** AD102 hat einen **72 MB L2-Cache**; eine $4096^2$-FP16-Kachel passt komplett in den L2 (>3.5 TB/s interne Bandbreite, rein compute-limitiert), während $16384^2$ auf das externe GDDR6X-Interface auslagert. KI-Workloads arbeiten genau in $1024$–$4096$-Kacheln.
- **Warum ändert sich `Q4`-LLM-Token-Decode kaum (~0–5 %)?** Einzel-Stream-`Q4`/`Q4_K_M`/`MoE`-Decode und speicherlimitierte Videofilter hängen an der unveränderten **VRAM-Bandbreite** (`0 %`). Rechenintensive **BF16/FP16-Trainings**, **ComfyUI / FLUX / Video-DiT** und **langer LLM-Prefill** profitieren voll.

</details>

---

## Sicherheit & Anti-Cheat

- **Nur im RAM (`0` VBIOS-Schreibzugriffe):** Es wird nichts dauerhaft auf die Grafikkarte geflasht. Nach komplettem Ausschalten ist alles wieder im Werkszustand; ein temporäres Boot-Flag (`ATTEMPT.FLG`) schützt bei abgebrochenem Start vor Boot-Loops.
- **Offizielle NVIDIA-Treiber:** Läuft mit unveränderten Game-Ready- und Studio-Treibern. Dashboard und CLI prüfen Hintergrundlast (`> 15 %`), damit laufende Programme keine falschen Warnungen auslösen.
- **Standby-, Ruhezustand- & Laptop-Helfer:** Über **Idle Guard** (im Dashboard oder `tools\Setup-FastResume.bat`) lässt sich der **S4-Ruhezustand** (`0 W` im Schlafzustand) einrichten und verhindern, dass Hybrid-Notebooks den Unlock im Leerlauf zurücksetzen (`tools\Toggle-Sleep-Button.bat` schaltet Standby im Startmenü um). *(Auf Laptops verhindert ein aktiver Idle Guard das komplette `0 W`-Abschalten per `D3cold` und verbraucht dadurch im Akkubetrieb mehr Idle-Strom – unterwegs bei Bedarf einfach im Dashboard wieder ausschalten.)*

### Secure Boot & Anti-Cheat

- **Ohne Kernel-Anti-Cheat (am einfachsten):** **Secure Boot** im BIOS auf **Disabled** (bzw. *Other OS*) stellen.
- **Mit aktivem Secure Boot (Windows 11):** Im BIOS unter **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** `AdaUnlock_SecureBoot.cer` vom USB-Stick **anhängen (Append)** und speichern (`F10`). *(Niemals Werksschlüssel löschen.)*
- **Riot Vanguard (*Valorant* / *League of Legends*):** Secure Boot aktiviert lassen *(nur falls blockiert `AdaUnlock_SecureBoot.cer` anhängen)*, Stickless **`[I]`** einmalig installieren, Stick abziehen und normal über **Windows Boot Manager** booten. Keine Treiber-Patches, Kernel-Hooks oder Runtime-Injection. *(EAC, BattlEye und Ricochet wurden nicht systematisch getestet.)*

<details>
<summary><b>Verifizierte Vanguard-, S3- &amp; Technik-Details</b></summary>

- **S4-Ruhezustand & `ReBarDxe`-Hinweis:** Reiner Register-S4-Ruhezustand (`0 W` Stromverbrauch im Schlafzustand) ist sicher; die Kombination mit fremden Pre-Boot-`ReBarDxe`-Mods (`0x610`/`0xBC0`) unter S4 Hibernate kann jedoch `Kernel-Power 41` auslösen. Idle Guard schaltet `SUB_PCIEXPRESS` `ASPM=0` nur am Netzteil aus, setzt `RMDisableRtd3=1` und die Root-Port-`D3cold`-Sperren (`D3ColdSupported=0`, `D3ColdEnabled=0`, `PnPCapabilities=24`) aber global in der Registry – unterwegs für volle Akkulaufzeit daher per Dashboard oder `tools\Setup-FastResume.bat --revert` wieder deaktivieren.
- **S3 Sleep + Vanguard:** Getestet mit **aktivem Secure Boot** (`Confirm-SecureBootUEFI: True`) und `vgk` / `vgtray` / Riot Client sowohl nach sticklosen Neustarts (**224.52 TFLOPS**) als auch nach ACPI S3 Sleep/Wake (**221.19 TFLOPS**). Verlässliche Sleep-Persistenz erfordert klassisches **ACPI S3** im BIOS; **Modern Standby (`S0ix`)** ist reine Zyklus-Glückssache (stattdessen **ACPI S3**, **Idle Guard** oder **S4-Ruhezustand** nutzen).
- **Fast Startup:** Falls nach Stromausfall `0xC00000D4` auftritt und `vgk.sys` pausiert, genügt ein normaler Windows-**Neustart** (umgeht `hiberfil.sys`).
- **Details:** [OPERATIONS_AND_PERSISTENCE.md](OPERATIONS_AND_PERSISTENCE.md) · [DOCUMENTATION.md](../DOCUMENTATION.md)

</details>

---

## Build, Tests & Dokumentation

Benötigt Visual Studio 2022 C++ Build Tools (x64); `src\Build-Gpu-Unlock-Cli.ps1` zusätzlich Rust MSVC (`cargo`). Alle Host-Tests mocken UEFI, Storage und `nvidia-smi`.

| Befehl | Funktion |
| :--- | :--- |
| `src\Build-Experimental-MSVC.ps1` / `src\Build-Dxe-Driver.ps1` | Baut `BOOTX64.EFI` und `AdaUnlockDxe.efi` (aktualisiert `bin\` bei vorhandenem Signing-Key). |
| `src\Build-Gpu-Topology-Diagnostic.ps1` | Baut die schreibgeschützte PCIe-Topologie-Diagnose-EFI. |
| `src\Build-Gpu-Unlock-Cli.ps1` | Führt Rust-Tests in `src\win` aus und baut `bin\gpu-unlock.exe` (`preflight`, `telemetry`, `power`, `verify`, `logs`, `topology`, `install`, `uninstall`, `tweak`). |
| `tests\Run-MsvcHostTests.ps1` | Führt alle **15** MSVC-Host-Testsuiten aus (UEFI NVRAM, DXE, CSM, Discovery, S3, BAR0-Guard, Turing DMACTL/Unlock). |
| `tests\Run-WindowsHostTests.ps1` | Führt PowerShell-Deploy-/Partitions-Mocks und native `gpu-unlock.exe`-CLI-Regressionstests aus. |
| `python -m unittest tests.test_clock_cap -v` | Testet `-lgc`-Parsing, Ada/Ampere/Mobile-`CARD_PROFILES`, S3-Wake-Re-Apply, PLM-Decoding und dreisprachiges i18n. |

- **Dokumentation & Releases:** **[DOCUMENTATION.md](../DOCUMENTATION.md)** (vollständige englische Technik-Doku) · **[CHANGELOG.md](../CHANGELOG.md)** ([GitHub Releases](https://github.com/BrightRaider/universal-gpu-unlock/releases)) · CI: `.github/workflows/gpu-topology-diagnostic.yml`.

<details>
<summary><b>Projektstruktur</b></summary>

```text
├── bin/                         <- Signierte BOOTX64.EFI, AdaUnlockDxe.efi, gpu-unlock.exe & begleitende Doku
├── assets/                      <- Ada (AD102), Ampere (GA102) & Turing (TU102) Microcode-Payloads
├── src/                         <- C-/ASM-Firmware, src\win\ Rust-CLI-Crate, Build- & Build-Release-Zip.ps1-Skripte
├── tests/                       <- Host-C-Tests (gemocktes UEFI), PowerShell- & Python-Unit-Tests
├── docs/                        <- Übersetzungen (README.zh-CN.md, README.de.md), Whitepaper, Archiv & images/
├── Setup.bat                    <- Launcher (1: USB-Setup, 2: Update, 3: Hidden Partition, 4: Dashboard, 5: Log)
├── Launch-Dashboard.bat         <- Primäres GUI-Cockpit (Benchmarks, S3 Armed, PL / -lgc, Log-Export)
├── Check-GPU-Unlock.bat         <- CLI-Benchmark & Telemetrie-Check (Fallback auf gpu-unlock.exe verify --no-bench)
├── tools/                       <- PowerShell- & Python-Setup-/Diagnose-Helfer
├── AdaUnlock_SecureBoot.cer     <- Authenticode-Zertifikat für Secure-Boot-db-Import
├── DOCUMENTATION.md             <- Vollständige englische technische Dokumentation
└── CHANGELOG.md                 <- Aktuelle Änderungshistorie (ältere Einträge in docs/CHANGELOG_ARCHIVE.md)
```

</details>

---

## Danksagung

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pionierforschung zu GPU-Cold-States und Registerarchitektur ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Vorarbeit bei Linux `gpu-unlock` und `cmp90hx-unlock`.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Frühes Windows-WPF-Layout (inzwischen durch Python-Cockpit und `gpu-unlock.exe` ersetzt).
* **TOTORONG & JustAResearcher:** Frühe Windows-UEFI-Proof-of-Concepts.
* **Igor Wallossek (Igor'sLAB):** Technische Analysen, Leistungsverifikation und Community-Austausch.

---

## Unterstützung

Wenn dir Universal GPU Unlock Renderzeit gespart oder deine KI-Workflows beschleunigt hat, freue ich mich über einen Kaffee zur Unterstützung weiterer Tests und Updates:

<a href='https://ko-fi.com/brightraider' target='_blank'><img height='36' style='border:0px;height:36px;' src='https://storage.ko-fi.com/cdn/kofi2.png?v=3' border='0' alt='Buy Me a Coffee at ko-fi.com' /></a>
