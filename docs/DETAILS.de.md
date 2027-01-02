# Messwerte und technische Details

[English](DETAILS.md) | [简体中文](DETAILS.zh-CN.md) | **Deutsch**

Neu hier? Dann fang mit der **[Projektseite](https://brightraider.github.io/universal-gpu-unlock/)** oder der **[README](README.de.md)** an. Hier stehen alle Optionen, Messwerte und technischen Hinweise zum Nachschlagen.

Windows 3.1.1 und beide signierten Startdateien haben die Version 3.1.1. Der Updater öffnet die App in einem neuen Ordner. Verwende künftig diese Kopie.

---

Ich habe Universal GPU Unlock als PC-Gamer gebaut, der auf demselben Rechner lokale KI-Workloads ausführt. NVIDIA drosselt in regulären GeForce-Karten die KI-Matrixrechnung (`FP16/BF16 -> FP32`), während normale Gaming-Performance komplett unberührt bleibt. Dieser UEFI-Pre-Boot-Unlocker schaltet die volle KI-Leistung frei — mit **null VBIOS-Flash**, **automatischem Start ohne USB-Stick (`[I]`)**, **Windows-Standby-Schutz (`[P]` / `[I]`)** sowie **Secure-Boot- und Riot-Vanguard-Kompatibilität** (`0` permanente Änderungen, `0 %` Unterschied beim Spielen).

- **Echte KI-Praxiswerte (neben synthetischen TFLOPS):** Bis zu **+64,2 % schneller bei FLUX.1-dev** (`25.0s -> 15.2s`, RTX 4090), **+36,3 % MiniMax-H3 Video-DiT** (`304s -> 223s`, RTX 4090), **~45 % schneller in ComfyUI** (RTX 3060 [#11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11)), **SDXL `42s -> 33s`** (RTX 2080 Ti [#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31)) und **bis zu `1.376,5 tok/s` LLM-Prefill** (`Strata` auf RTX 3070 [#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37)) — bei unverändertem `FP32`-Gaming-Werkszustand.
- **Für Windows gemacht & Web-Übersicht:** Die Entsperrung läuft im UEFI, bevor Windows startet. Das Programm, das Dashboard und `gpu-unlock.exe` sind für **Windows** gemacht. Interaktive Benchmarks und Setup-Kompass gibt es auf **[GitHub Pages](https://brightraider.github.io/universal-gpu-unlock/technical.html)** bzw. in der **[Vorschau](#demo--vorschau)**.

## 60-Sekunden-Schnellstart

1. **Einrichten (`Universal-GPU-Unlock.exe`, `v3.0.0`):** **[Programm herunterladen](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest/download/Universal-GPU-Unlock.exe)** (etwa 1 MB) und öffnen. Es prüft deinen PC und zeigt die beiden Wege nebeneinander: **Karte entsperren** für diesen PC, **USB-Stick vorbereiten** zum Ausprobieren oder für einen anderen PC. Bis du klickst, ändert es nichts. Im ZIP liegt es neben den anderen Dateien, dann lädt es nichts herunter:
   - **Karte entsperren:** Lädt die Dateien derselben Version (etwa 90 MB), prüft sie, nimmt 512 MB von einem Laufwerk für eine kleine versteckte Partition und kopiert die Dateien dorthin. Eine RTX 20 braucht meistens keine Extra-Partition, für sie reicht die Startpartition von Windows. Klicke auf **Jetzt neu starten**: Ein schwarzer Bildschirm zählt 10 Sekunden herunter, richtet die automatische Entsperrung ein und entsperrt die Karte im selben Start. Die vier Schritte kannst du in der Mitte des Bildschirms mitlesen. Der Rahmen wird grün, wenn es geklappt hat, und rot, wenn nicht. Startest du erst später neu, zeigt das Programm beim Öffnen wieder diesen Knopf, und du musst nichts noch einmal einrichten. An derselben Stelle aktualisiert das Programm auch eine ältere Version, beendet eine Pause oder tauscht eine alte Entsperrung aus, die im Weg ist.
   - **USB-Stick vorbereiten (FAT32):** Deine Dateien auf dem Stick bleiben. Ein Stick über 32 GB muss gelöscht und aufgeteilt werden; das Programm sagt das vorher in Rot und macht später auf Wunsch wieder ein ganzes Laufwerk daraus. Auf den Stick kommt immer die neueste Version.
   - **Ältere Version:** der kleine Link oben neben der Versionsnummer. Die `v2.6.0` geht auf diesen PC oder auf einen Stick, `v2.5.0` und `v2.4.1` nur auf einen Stick. Alle drei sind schon dabei. Danach steht an derselben Stelle **Zur neuesten Version**.
   - **Tempo messen:** Misst deine Karte in TFLOPS. **Ergebnis teilen** schreibt danach einen fertigen Beitrag für GitHub Discussions. Bei einer RTX 20 ohne Stick fragt Windows vorher nach Administrator-Rechten, denn nur dann kann das Programm das Log lesen.
   - **Etwas hat nicht geklappt?** Das Programm sagt es dir mit einer Fehlernummer. **Problem melden** öffnet die Seite auf GitHub. Karte, Mainboard, BIOS-Version, Windows-Version, Treiber und Fehler sind dort schon eingetragen. Du fügst noch das Log ein und schickst den Bericht ab. Vorher sieht ihn niemand. Führe keine Befehle aus, die Fremde unter deinen Bericht schreiben, ich antworte nur als BrightRaider. Zeigt ein Log, dass `v2.6.0` auf deinem PC schon lief, bringt dich ein Knopf dorthin zurück.
   - **Log speichern:** Packt die neuesten Boot-Logs in eine ZIP-Datei in `Boot-Logs\`.
   - **BIOS:** Ist dort etwas zu ändern, zeigt das Programm den Weg durch die Menüs deines Mainboards und öffnet das BIOS für dich. Mit QR-Code zum Mitlesen auf dem Handy. BitLocker pausiert für den Neustart, damit Windows nicht nach dem Schlüssel fragt.
   - **Entsperrung entfernen:** Entfernt alles, was das Programm eingerichtet hat: die Entsperrung, ihre Windows-Einstellungen und die kleine Partition. Das Laufwerk bekommt seinen Platz zurück.
   - **Neue Version:** Gibt es eine, steht neben **Tempo messen** ein grüner Knopf **Auf … aktualisieren**. Ist deine Karte noch nicht entsperrt, führt oben ein Link dorthin. Von selbst wird nichts aktualisiert.
2. **Booten & Entdrosseln (`F8` / `F11` / `F12`):** Das groß skalierte UEFI-Menü prüft beim Start live **CSM & Resizable BAR** (**`[L]`** schaltet `EN` / `简体中文` / `DE` um, **`[Space]`** pausiert):
   - `[U]` **Einmalig entsperren:** Nur für diese Sitzung *(nach komplettem Ausschalten wieder Werkszustand)*.
   - `[P]` **Unlock + Windows Standby:** Hält den Unlock über Windows Sleep (`ACPI S3`) aktiv *(unterstützt auf allen RTX 30/40 — Single- & Multi-GPU; auf RTX 20 stattdessen `[U]` oder `[I]` und nach dem Standby neu starten, Ruhezustand optional)*.
   - `[I]` **Auto-Unlock ohne USB (`Stickless`):** Installiert einen kleinen UEFI-Starttreiber, damit der PC künftig ohne USB-Stick automatisch entsperrt startet — inkl. Standby-Schutz auf **RTX 30/40** *(mit `INSTALL` + Enter bestätigen)*.
   - `[R]` **Deinstallieren** (`REMOVE` + Enter) / `[S]` **Normal (Stock) starten**.
   - *Bestehendes Stickless `[I]` aktualisieren?* Das neue Programm öffnen und auf den grünen Knopf **Aktualisieren** klicken. Mit USB-Stick: vom Stick starten und `[I]` wählen. Lehnt das Menü wegen einer älteren Version ab (`E16`), hilft `[R]` -> Neustart -> `[I]`.

   <a id="demo--vorschau"></a>
   <details>
   <summary><b>Vorschau: Vergrößertes UEFI-Bootmenü &amp; Walkthrough-Anker (<code>[L] EN / 中文 / DE</code>, Live-CSM- &amp; ReBAR-Prüfung)</b></summary>
   <br>
   <img src="images/uefi-boot-menu-de.png" alt="Universal GPU Unlock Vergrößertes UEFI-Bootmenü mit Live-CSM-, Resizable-BAR-Prüfung und Sprachumschalter" width="760" />
   <br>
   <sub><i>Demo- &amp; Walkthrough-Anker (<code>#demo--vorschau</code>): Interaktiver GPU-Vergleich &amp; Setup-Kompass auf <a href="https://brightraider.github.io/universal-gpu-unlock/technical.html#demo-preview">GitHub Pages</a>.</i></sub>
   </details>

3. **Unter Windows prüfen & optimieren:** Das Programm noch einmal öffnen. Dort steht, ob deine Karte entsperrt ist. **Tempo messen** misst sie, und **Dashboard** öffnet das große Werkzeug (Speed-Tests, Sleep-Status, 1-W-Power-Limit und Boost-Taktgrenzen).
   - *Optionales KI-Benchmark-Setup:* Das Programm misst die Geschwindigkeit auch ohne Python. Für weitere Werte (BF16, TF32) im Dashboard **64-Bit-Python (`3.10–3.13`)** + CUDA-PyTorch per `pip install torch --index-url https://download.pytorch.org/whl/cu128` installieren *(veraltetes `cu121` meiden)*. Das Dashboard hat einen eigenen Test, vergleiche deshalb nur Werte aus demselben Test.
   - **Tempo vergleichen.** Klicke vor der Einrichtung und nach dem Neustart jeweils auf **Tempo messen**. Die App misst dreimal pro Karte, ordnet die Ergebnisse über den PCI-Bus zu und vergleicht stabile Messungen desselben Tests.

> [!IMPORTANT]
> **BIOS- & RTX-20-Checkliste vor dem ersten Start:**
> - **BIOS CSM = Disabled (Pure UEFI)** ist **zwingend** nötig, um schwarze Bildschirme oder Error Code 43 zu vermeiden. **Above 4G Decoding** + **Resizable BAR** bringen optional +10–15 % Speed und blockieren den Unlock nicht, wenn sie aus sind.
> - **RTX 20 / `CMP 40HX` (Turing):** **Karte entsperren** schaltet die Einstellung für RTX-20-Karten von selbst ein. Nutzt du einen USB-Stick, schalte sie vorher im Programm ein und starte neu, damit Windows nicht mit **Error Code 43** stoppt ([#31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31), [#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18)).
> - **RTX 20 / Turing Standby:** Klassischer Windows-Standby setzt RTX-20-Karten zurück (deshalb ist `[P]` bei reinen RTX-20-Systemen ausgeblendet). Nach dem Standby einfach **neu starten** (der Ruhezustand steht optional über den Schalter im Programm bereit) ([#33](https://github.com/BrightRaider/universal-gpu-unlock/issues/33)).

---

## Unterstützte Hardware

| Generation | Architektur | Unterstützte Modelle | Stickless `[I]` ESP / Hinweis |
| :--- | :--- | :--- | :--- |
| **RTX 40 Serie** | **Ada Lovelace** | RTX 4090 / 4090D, RTX 4080 / SUPER, RTX 4070 Ti SUPER / Ti / SUPER / 4070, RTX 4060 Ti (8GB/16GB) / 4060, RTX 4090–4050 Laptop | ~85 MB ESP *(bei einer 100-MB-ESP schafft das Einrichten Platz; ACPI-S3-Sleep unterstützt — Single & Multi-GPU)* |
| **RTX 30 Serie** | **Ampere** | RTX 3090 Ti / 3090, RTX 3080 Ti / Laptop, RTX 3080 / Laptop, RTX 3070 Ti / 3070 / Laptop, RTX 3060 Ti / 3060, RTX 3050 Ti / 3050 / Laptop, RTX 2050 Mobile, CMP 90HX | ~85 MB ESP *(bei einer 100-MB-ESP schafft das Einrichten Platz; ACPI-S3-Sleep unterstützt — Single & Multi-GPU)* |
| **RTX 20 Serie** | **Turing** (`TU102`/`TU104`/`TU106`) | RTX 2080 Ti, TITAN RTX, RTX 2080 / SUPER, RTX 2070 / SUPER, RTX 2060 / SUPER / Mobile & Max-Q, CMP 50HX / 40HX, Quadro RTX | ~28 MB ESP *(passt auf `100 MB`-ESP; erfordert GSP; kein ACPI-S3-Sleep — nach Standby neu starten, Ruhezustand opt.)* |

- **Plattformen & Multi-GPU:** Läuft mit Founders Edition und Custom-Karten auf Intel (`Z390`–`Z890`) & AMD (`AM4`/`AM5`), Multi-Drive-/VeraCrypt-Systemen sowie **Multi-GPU / Headless Compute** (Bild über iGPU, dedizierte GPU für KI, inkl. Single- und Multi-GPU-Sleep auf allen unterstützten RTX-30/40-Karten).
- **Hardwaregrenzen.** RTX 50 (Blackwell), GTX 16 und USB4-/Thunderbolt-eGPUs werden nicht unterstützt.
- **Laptop mit Werkstempo (E11).** Steck das Netzteil an, miss das Tempo in der Windows-App und klicke auf **Wach halten und neu starten**. Miss danach noch einmal. Wirkt der Schutz nach einem Wechsel des Energiesparplans nur teilweise, bietet die App denselben Knopf an. Einzeln geht es mit dem Schalter **Karte wach halten**, im Dashboard heißt er **Idle Guard**. In der Windows-App brauchst du dafür kein Python. Ab der 3.1.1 bietet die App denselben Knopf schon direkt nach dem Einrichten an, damit die Entsperrung gar nicht erst verloren geht.

<details>
<summary><b>Alle PCI-Device-IDs &amp; technische Hardware-Grenzen</b></summary>
<br>

Vollständige Definitionen stehen in [src/gpu_device_ids.h](../src/gpu_device_ids.h):

| Generation | Unterstützte PCI-Device-IDs (`10DE`) |
| :--- | :--- |
| **Ada (RTX 40)** | `0x2684`, `0x2685`, `0x2689`, `0x2702`, `0x2703`, `0x2704`, `0x2705`, `0x2709`, `0x2717`, `0x2757`, `0x2782`, `0x2783`, `0x2786`, `0x2788`, `0x27a0`, `0x27e0`, `0x2803`, `0x2805`, `0x2807`, `0x2808`, `0x2820`, `0x2822`, `0x2860`, `0x2882`, `0x28a0`, `0x28a1`, `0x28e0`, `0x28e1` |
| **Ampere (RTX 30)** | `0x2203`, `0x2204`, `0x2205`, `0x2206`, `0x2207`, `0x2208`, `0x220a`, `0x220b`, `0x220d`, `0x2216`, `0x2414`, `0x2420`, `0x2460`, `0x2482`, `0x2484`, `0x2486`, `0x2487`, `0x2488`, `0x2489`, `0x249c`, `0x249d`, `0x24a0`, `0x24c9`, `0x24dc`, `0x24dd`, `0x24e0`, `0x2501`, `0x2503`, `0x2504`, `0x2507`, `0x2508`, `0x2520`, `0x2544`, `0x2560`, `0x2582`, `0x2584`, `0x25a0`, `0x25a2`, `0x25a5`, `0x25a9`, `0x25ac`, `0x25ad`, `0x25e0`, `0x25e2`, `0x25ec`, `0x25ed` |
| **Turing (RTX 20)** | `0x1E04`, `0x1E07`, `0x1E02`, `0x1E81`, `0x1E82`, `0x1E87`, `0x1E84`, `0x1E90`, `0x1E91`, `0x1ED0`, `0x1E89`, `0x1F02`, `0x1F07`, `0x1F06`, `0x1F0B`, `0x1F47`, `0x1F03`, `0x1F08`, `0x1F10`, `0x1F11`, `0x1F12`, `0x1F14`, `0x1F15`, `0x1F36`, `0x1F50`, `0x1F51`, `0x1E09`, `0x1EB0`, `0x1EB1`, `0x1E30`, `0x1E35` |

**Noch nicht auf echter Hardware bestätigt:** CMP 90HX (`0x220D` [#163](https://github.com/BrightRaider/universal-gpu-unlock/discussions/163), bisher nur mit einer vom Besitzer geänderten Version), RTX 3050 6GB Laptop (`0x25AC` [#151](https://github.com/BrightRaider/universal-gpu-unlock/issues/151), [#158](https://github.com/BrightRaider/universal-gpu-unlock/issues/158)), RTX 2050 Laptop (`0x25A9` [#156](https://github.com/BrightRaider/universal-gpu-unlock/issues/156)), RTX 3060 Ti GDDR6X (`0x24C9` [#139](https://github.com/BrightRaider/universal-gpu-unlock/issues/139)), RTX 3070 Ti Laptop (`0x24E0` [#67](https://github.com/BrightRaider/universal-gpu-unlock/issues/67)), RTX 2080 Laptop (`0x1E90`, `0x1ED0`), RTX 2070 Laptop (`0x1F10`, `0x1F14` [#65](https://github.com/BrightRaider/universal-gpu-unlock/issues/65), `0x1F50`) und RTX 2060 Laptop (`0x1F51`). Schreib mir bitte in einem Issue oder einer Diskussion, ob es geklappt hat.

- **RTX 50 (Blackwell, z. B. `GB202`/`GB206` `0x2d04`):** Besitzt denselben `FUSE_SS_FMLA32`-Limiter (`FEAT_OVR_PLM = 0xfffffb8f`, nur PL3), hat aber keinen bekannten SEC2-Falcon-Pfad (`0xbadf5720`), weshalb aktuell kein Unlock existiert.
- **GTX 16xx (`TU116`/`TU117`):** Besitzt keine Tensor Cores; selbst nach erfolgreichen UEFI-Writes bricht Windows `nvlddmkm` in `RmInitAdapter` mit **Error Code 43** ab.
- **USB4- / Thunderbolt-eGPUs (z. B. `ASM2464PD`):** Für interne PCIe-Slots entwickelt; getunnelte eGPUs bergen Risiken durch `ConnectController` / ACPI-`_PR0`/D3Cold-Ketten vor `ExitBootServices` sowie Tunnel-Resets (`Usb4DeviceRouter` / Linux `thunderbolt`).
- **Energieeinstellungen auf Laptops (#115).** Die App sichert die bisherigen Werte jedes NVIDIA-Grafikadapters und setzt `RMDisableRtd3=1` und `EnableRuntimePowerManagement=0`. Sie prüft auf Laptops auch die übergeordneten PCIe-Root-Ports und setzt im aktiven Plan für den Netzbetrieb `ASPM=0`. Bei aktivem oder teilweisem Schutz prüft sie die Werte beim Zurückkehren zum Fenster und alle 15 Sekunden auf der sichtbaren Startseite. Wechselt ein Herstellerprogramm den Plan, kann eine Warnung erscheinen. Aktiviere den Schalter dann erneut. Beim Ausschalten stellt die App gesicherte Werte wieder her und lässt spätere Änderungen bestehen.
- **Kein Log für diesen Start (E12).** Gibt es einen Eintrag in `DriverOrder`, prüfe bei allen Mainboards **BIOS → Boot → Fast Boot / Ultra Fast → Disabled**, auch wenn Windows keinen Schnellstart erkennt. Aus einem fehlenden Log allein lässt sich kein Fehlschlag ableiten.
- **Grafiktest (refs #121).** Das automatische Setup kann fortfahren, wenn kein Bildschirm an der NVIDIA-Karte hängt, eine andere GPU das Bild zeigt, kein Legacy-BIOS vorhanden ist und die Zielkarte weder VGA-Speicher noch VGA-I/O einblendet. Bei fehlenden Nachweisen hält das Setup weiterhin an, und das Log nennt jeden Bildschirm (refs #144). Zeigt das BIOS gar keine unterstützte Karte, hält das Setup auch an, und im Log steht `no supported GPU found`. Sichere dann das Log. Nach dem Countdown prüft das Setup alle Karten erneut. Die Ausnahme gilt nur bei einer einzigen Zielkarte. Auf einem Acer Nitro AN515-58 (#144) und einem AN515-45 (#135) ist es bestätigt. Die Tests auf Lenovo stehen noch aus.
- **Updates (#117).** Beim Update setzt die ältere Version genau einen Start aus, damit die neue den Bildschirm für sich hat. Brichst du mit Esc ab, läuft die Karte bis zum nächsten Neustart ohne Entsperrung. Kann die ältere Version nicht aussetzen oder ist der letzte Versuch hängen geblieben, nutzt das Menü den einfachen englischen Text des BIOS. Der Test auf dem Z790 steht noch aus.
- Auf **Lenovo-Legion**-Modellen deutet ein Boot-Logo-Freeze nach FLR mit voll drehenden Lüftern bei weiter funktionierender CapsLock-LED / `Strg+Alt+Entf` / Power-Taste auf ein EC-/FLR-Soft-Lockup hin.
- **Custom-PCB-Mobile-ReBAR & `bcdedit /application BOOTAPP`:** Bei `GA106M`-Mobile-Dies (`0x2520` / `0x2560`) auf Custom-Desktop-PCBs booten `2 GiB` / `16 GiB` ReBAR oft normal, während `32 GiB` noch vor dem OS-Kernel hängt. `BOOTX64.EFI` (`Subsystem = 10`, `EFI_APPLICATION`) lässt sich unter Windows nicht über `bcdedit /application BOOTAPP` (`Subsystem = 16`) einbinden (`0xc000007b`); stattdessen UEFI-Boot-Order oder Stickless `[I]` nutzen.
- **MSI Z390 / Z790 & DXE-Diagnose:** Siehe [OPERATIONS_AND_PERSISTENCE.md](OPERATIONS_AND_PERSISTENCE.md#dxe-dispatch-diagnostics-issue-27) (inkl. hardware-verifiziertem Workaround per interner ESP UEFI-Shell / `startup.nsh`, falls die Firmware `DriverOrder` überspringt).

</details>

<details>
<summary><b>Community-verifizierte Hardware &amp; Benchmarks</b></summary>
<br>

| Verifizierte GPU | Architektur | Mainboard & Plattform | Gemessener Durchsatz | Referenz |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 2060 (`10DE:1F08`)** | Turing (TU106) | ASUS TUF GAMING X570-PLUS Wi-Fi (`5950X`, `v2.3.4` + GSP-Modus, `172 W`, `[U]` & `[I]`) | **40.01 TFLOPS FP16** (`+51,6 %` ggü. `26,4`-Referenz, `FMLA32 40.42`, `FP32 6.25`) | [@SugarFluff-WildHeart in #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |
| **RTX 2060 SUPER** | Turing (TU106) | ASRock H510M-HDV/M.2 SE (keine Details zu Version/USB/Treiber/S3/Log gemeldet; leerer Beitragstext) | **33 TFLOPS** (keine Stock-Referenz gemeldet) | [@fchallenges25-glitch in #169](https://github.com/BrightRaider/universal-gpu-unlock/discussions/169) |
| **RTX 2070 SUPER (`10DE:1E84`)** | Turing (TU104) | BIOSTAR Group H310MHP 3.0 (BIOS `5.13`, `Windows 11 Pro 26H2` `26300`, Treiber `621.47`, Secure Boot AUS, ohne USB-Stick, kein Log gefunden) | **47 TFLOPS** (keine Stock-Referenz gemeldet) | [@daoudeddy in #62](https://github.com/BrightRaider/universal-gpu-unlock/discussions/62) |
| **RTX 2080 SUPER (`10DE:1E81`)** | Turing (TU104) | ASUS PRIME Z390-P (BIOS `2606`, Windows 10 Education `22H2 (19045)`, Treiber `591.86`, Secure Boot AUS, ohne Stick, Version nicht gefunden, kein Log) | **52 TFLOPS** (keine Stock-Referenz gemeldet) | [@XiaoCe1 in #112](https://github.com/BrightRaider/universal-gpu-unlock/discussions/112) |
| **RTX 2080** | Turing | Gigabyte X470 AORUS ULTRA GAMING-CF (keine Details zu Version/PCI-ID/S3/Referenz gemeldet) | **51 TFLOPS** (keine Stock-Referenz gemeldet) | [@domainateurope-ux in #103](https://github.com/BrightRaider/universal-gpu-unlock/discussions/103) |
| **RTX 2080 Ti 11GB (`10DE:1E04`)** | Turing (TU102) | Pure UEFI (`v2.1.5+` + GSP-Modus) | **84.82–96.0 TFLOPS FP16** (`FMLA32 81.28`, `6.73x` über FP32, SDXL `42s -> 33s`) | [@tesintest in #31](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |
| **2x RTX 2080 Ti 22GB (`10DE:1E07`, umgebaut)** | Turing (TU102) | HP Z6 G4 (ohne iGPU, `250 W`, beide Steckplätze getauscht getestet, NVLink AN `25,781 GB/s`, `p2p: true`) | **73.67–80.45 TFLOPS FP16** pro Karte (`75.80` / `80.30` mit NVLink) | [@Solismuchengxue in #49](https://github.com/BrightRaider/universal-gpu-unlock/issues/49) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | Ampere (GA107) | ASUS TUF A15 (`R5 7535HS`, Hybrid, `ReBAR 4GB`, `-lgc 405–1785`) | **26.65–26.81 TFLOPS BF16** (`+72,6 %` ggü. `15,44`), **12.27 TFLOPS TF32** (`+58,9 %` ggü. `7,72`), `14.99 FP16` | [@Udder664 in #40](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| **RTX 2050 Laptop 4GB (`10DE:25AD`)** | Ampere (GA107) | ASUS FA506NF (`v3.0.2`, ohne Stick / `AdaUnlockDxe.efi`, Hybrid, `ReBAR 4096 MiB`, `S0ix` / Ruhezustand AN) | **25.46 TFLOPS BF16**, **11.4 TFLOPS TF32**, `13.8 FP16` (`12,4 -> 13,8`, `+11,1 %`), `19 TFLOPS` built-in (`FMLA32/16: 0.98x`, `3.38x`) | [@SayaAEP in #77](https://github.com/BrightRaider/universal-gpu-unlock/discussions/77) |
| **Palit RTX 3060 12GB** | Ampere (GA106 LHR) | MSI MPG Z390 GAMING PLUS | **46.08 TFLOPS FP16** (`~45 %` schneller in ComfyUI) | [@Fr4Ckt3r in #11](https://github.com/BrightRaider/universal-gpu-unlock/issues/11) |
| **Gigabyte RTX 3060 12GB (`10DE:2504`)** | Ampere (GA106) | Gigabyte B760M D2H (`ReBAR 16GB`) | **47.0 TFLOPS FP16** (`24.2 -> 47.0`, `+94.2 %`, USB & Stickless `[I]`) | [@henry-richard7 in #24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **RTX 3060 (`10DE:2504`)** | Ampere (GA106) | ASUS ROG STRIX X570-E GAMING (BIOS `5031`, `v3.0.2`, Windows 10 Pro `22H2 (19045)`, Treiber `621.14`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, ohne Stick / `GPU_UNLOCK`, Plan-C-S3 scharf) | **40 TFLOPS** (keine Stock-Referenz gemeldet; `RUN0001.TXT` bestätigt, `PLM=OPEN`, `SS0=8/8`, S3-Wake ungetestet) | [@rgbiernat in #88](https://github.com/BrightRaider/universal-gpu-unlock/discussions/88) |
| **RTX 3060 12GB (`10DE:2504`)** | Ampere (GA106) | Gigabyte Z490 VISION G (BIOS `F24a`, `v3.0.1`, Windows 11 Pro `26H2`, Treiber `621.47`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, ohne Stick / `GPU_UNLOCK`, Plan-C-S3 scharf) | **39 TFLOPS** (S3-Wake ungetestet) | [@txrxspeed in #72](https://github.com/BrightRaider/universal-gpu-unlock/discussions/72) |
| **RTX 3060 12GB** | Ampere (GA106) | ASRock B450M-HDV R4.0 (ohne Version, S3 oder Log) | **38 TFLOPS** (keine Stock-Referenz) | [@minhtuannhn in #74](https://github.com/BrightRaider/universal-gpu-unlock/discussions/74) |
| **RTX 3050** | Ampere (GA106/GA107) | MSI A520M-A PRO (ohne Version, S3 oder Log) | **20 TFLOPS** (`11 -> 20`, `+81,8 %`; erste verifizierte Desktop-RTX-3050 im Repo) | [@djengineerllc in #73](https://github.com/BrightRaider/universal-gpu-unlock/discussions/73) |
| **RTX 3050 (`10DE:2584`)** | Ampere (GA107) | MSI PRO A620M-E (`MS-7E28`, BIOS `1.K5`, `v3.0.2`, Windows 11 Pro `26H1 (28000)`, Treiber `621.47`, Pure UEFI, `ReBAR 8192 MB`, Secure Boot AUS, ohne Stick / `GPU_UNLOCK`, Plan-C-S3 scharf trotz fehlendem `EFI_ACPI_S3_SAVE_PROTOCOL`, Aufwachen ungetestet) | **21 TFLOPS** (`14 -> 21`, `+50,0 %`; `RUN0001.TXT` bestätigt, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, `flrs=1`) | [@gprattza-a11y in #108](https://github.com/BrightRaider/universal-gpu-unlock/discussions/108) |
| **RTX 3050 (`10DE:2507`)** | Ampere (GA106) | ASUS H110M-PLUS (BIOS `4205`, `v3.0.2`, Windows 10 Pro `22H2`, Treiber `621.47`, Pure UEFI, `ReBAR N/A`, `BAR1=256 MB`, Secure Boot AUS, ohne Stick / `GPU_UNLOCK`, Plan-C-S3 scharf) | **29 TFLOPS** (`18 -> 29`, `+61,1 %`; `RUN0003.TXT` bestätigt, `PLM=OPEN`, `SS0=8/8`, S3-Wake ungetestet) | [@chokius-hub in #84](https://github.com/BrightRaider/universal-gpu-unlock/discussions/84) |
| **RTX 3060 Laptop GPU** | Ampere (GA106) | ASUS ROG G513QM (Version/USB/Treiber/S3 nicht angegeben) | **26 -> 40 TFLOPS** (`+53,8 %`) | [@KopyKat82 in #137](https://github.com/BrightRaider/universal-gpu-unlock/discussions/137) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | Ampere (GA107) | MSI Katana GF76 11UD / MS-17L2 (`subsys 1462:12EB`, BIOS `E17L2IMS.319`, `i7-11800H`, `v3.0.4` ohne Stick, Windows 11 Home `26H2 (26300)`, Treiber `621.47`, Secure Boot AUS, muxless Hybrid/iGPU-GOP, `RUN0003.TXT`, `EnableRuntimePowerManagement=0`, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, `flrs=1`) | **25 TFLOPS** (`15,5 -> 25`, **+61,3 %**) | [@Starlineitor400 in #115](https://github.com/BrightRaider/universal-gpu-unlock/issues/115) |
| **RTX 3050 Ti Laptop GPU (`10DE:25A0`)** | Ampere (GA107) | Acer Nitro AN515-58 / ADL Jimny_ADH (BIOS `V2.21`, `v3.1.1-test.1` ohne Stick, Windows 11 Home `25H2 (26200)`, Treiber `621.40`, Secure Boot AUS, muxless Hybrid/iGPU-GOP, `RUN0001.TXT`, falscher CSM-Alarm der `v3.1.0` behoben, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, `flrs=1`) | **26 TFLOPS** (keine Stock-Referenz gemeldet) | [@seson0 in #144](https://github.com/BrightRaider/universal-gpu-unlock/issues/144) |
| **RTX 3050 Ti Laptop GPU** | Ampere (GA107) | Dell 07KT7V (keine Details zu Version/USB/Treiber/S3/Log gemeldet) | **25 TFLOPS** (`16 -> 25`, `+56,3 %`) | [@hoangnc in #157](https://github.com/BrightRaider/universal-gpu-unlock/discussions/157) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | MSI PRO Z790-A WIFI DDR4 (`i5-14600KF`) | **61.23 TFLOPS FP16 (`+104.4 %`) / 61.97 TFLOPS BF16** (`60.19 BF16` bei `74 %` Last) | [@karadeveci in #22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060 Ti 8GB (`10DE:2489`)** | Ampere (GA104) | VeraCrypt `1.25.9` UEFI + Dual-GPU (`GTX 1660 SUPER` übersprungen, `ReBAR 8GB`, `S3`) | **60.95 TFLOPS FP16 / 69.34 TFLOPS BF16** (`S3 ARMED`) | [@V85Sf in #23](https://github.com/BrightRaider/universal-gpu-unlock/issues/23) |
| **Gigabyte Eagle RTX 3060 Ti** | Ampere (GA104) | ASUS ROG STRIX Z490-H GAMING (Version/USB/Treiber/S3 nicht angegeben) | **33 -> 53 TFLOPS** (`+60,6 %`) | [@rroset in #136](https://github.com/BrightRaider/universal-gpu-unlock/discussions/136) |
| **RTX 3060 Ti** | Ampere (GA104) | ASUS ROG CROSSHAIR VII HERO (`v3.1.0` USB, Screenshot; keine PCI-ID/S3/Log gemeldet) | **59 TFLOPS** (`37 -> 59`, `+59,5 %`; Fooocus `1.81 -> 2.57–2.59 it/s`, `16 -> 11 s`) | [@villetpasanen-web in #179](https://github.com/BrightRaider/universal-gpu-unlock/discussions/179) |
| **RTX 3060 Ti 8GB** | Ampere (GA104) | HP 8A98 (USB, Windows 11 Pro `26H2`, Studio-Treiber `621.47`, 64 GB RAM; Version/S3/Log nicht gemeldet) | **53 TFLOPS** (`33 -> 53`, `+60,6 %`) | [@wkelley70 in #178](https://github.com/BrightRaider/universal-gpu-unlock/discussions/178) |
| **RTX 3070 8GB (`10DE:2484`)** | Ampere (GA104) | ASUS TUF GAMING B550M-PLUS (`5600G` iGPU, `ReBAR 8GB`, `GPU_UNLOCK`, Fast Boot aus) | **71.92 TFLOPS FP16 / 72.11 TFLOPS BF16** (`+94,6 %` ggü. `36,9`, `35.63 TF32`, `S3 ARMED`) | [@orouge97 in #37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **Gigabyte RTX 3070 OC 8GB** | Ampere (GA104) | MSI MPG B550 GAMING PLUS (keine Version, S3 oder Log-Details gemeldet) | **65 TFLOPS** (ohne Baseline) | [@Dennis50300 in #97](https://github.com/BrightRaider/universal-gpu-unlock/discussions/97) |
| **RTX 3070 (`10DE:2484`)** | Ampere (GA104) | MSI MAG X570 TOMAHAWK WIFI (`MS-7C84`, BIOS `1.K1`, `v3.0.4` -> `v3.1.0` ohne Stick, `AUTOINST.FLG`, Windows 11 Pro for Workstations `26H2 (26300)`, Treiber `621.47`, **Secure Boot AN**, Pure UEFI, `ReBAR 8192 MiB`, `RUN0001.TXT`/`RUN0005.TXT`, Plan-C-S3 scharf, Aufwachen ungetestet) | **55–56 TFLOPS** (`56` mit `v3.0.4`, `55` mit `v3.1.0`; keine Stock-Referenz gemeldet) | [@ChrSch84 in #114](https://github.com/BrightRaider/universal-gpu-unlock/discussions/114), [#180](https://github.com/BrightRaider/universal-gpu-unlock/discussions/180) |
| **RTX 3070 Ti Laptop GPU (`10DE:24A0`)** | Ampere (GA104) | MSI MS-1544 (`subsys 1462:1320`, BIOS `E1544IMS.208`, `v3.0.4` ohne Stick, Windows 11 Pro `26H2 (26300)`, Treiber `591.74`, Pure UEFI, `ReBAR 8192 MiB`, `150 W`, Hybrid/iGPU-GOP, `RUN0001.TXT`, `S0ix` FADT `0x23c4f5`) | **53 TFLOPS** (`35,6 -> 53`, **+48,9 %**) | [@LaurentyuS in #110](https://github.com/BrightRaider/universal-gpu-unlock/issues/110) |
| **RTX 3070 Laptop GPU (`10DE:249D`)** | Ampere (GA104) | MECHREVO GM7TG7M (`i7-11800H`, `32 GB DDR4-3200`, `subsys 1D05:1147`, VBIOS `94.04.48.00.06`, BIOS `AMI N.1.07MRO06`, `v3.0.3` ohne Stick, Windows 11 Pro `26H1 (28000.3784)`, Treiber `617.42`, `ReBAR 8192 MiB`, `125 W / 140 W`, `dGPU/MUX`, Secure Boot AUS, Fast Boot AUS, S3 ungetestet) | **48 TFLOPS** (`28–31 -> 48`, kein `RUN*.TXT`-Log gemeldet) | [@phj233 in #107](https://github.com/BrightRaider/universal-gpu-unlock/discussions/107) |
| **RTX 3070 Laptop GPU (`10DE:24DD`)** | Ampere (GA104) | Lenovo Legion 5 15ACH6H (`82JU`, BIOS `GKCN65WW`, `v3.0.4` ohne Stick, Treiber `621.47`, Grafikmodus `Discrete`, Secure Boot AUS, `RUN0003.TXT`, S3 nicht angegeben) | **48,5 TFLOPS** (`30,7 -> 48,5`, `+58,0 %`, Median aus 7 Läufen; im Modus `Dynamic` hielt die automatische Einrichtung der `v3.0.4` an) | [@HubertGT12 in #121](https://github.com/BrightRaider/universal-gpu-unlock/issues/121) |
| **Gainward RTX 3080 Phoenix 10GB** | Ampere (GA102) | ASRock A520M-HVS (`AM4`) | **106.05 TFLOPS FP16** (`54.76 -> 106.05`, `+93.7 %`) | [@KaengiSchmaengi in #17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3080 (`10DE:2206`)** | Ampere (GA102) | MSI MAG B550 TOMAHAWK MAX WIFI (`MS-7C91`, BIOS `2.C2`, `v3.0.4` ohne Stick, **Windows Server 2022 Standard `21H2 (20348)`**, Treiber `616.92`, Pure UEFI, `ReBAR 16384 MB`, Secure Boot AUS, `RUN0001.TXT`, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, Plan-C-S3 scharf, Aufwachen ungetestet) | **100 TFLOPS** (erster bestätigter Lauf auf Windows Server 2022) | [@c1nc09 in #122](https://github.com/BrightRaider/universal-gpu-unlock/discussions/122) |
| **GT 710 + RTX 3080 (`10DE:2206`)** | Ampere (GA102) | ASRock Z390 Taichi Ultimate (BIOS `L4.34H`, `v3.0.1`, Windows 11 23H2, Treiber `621.47`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, `Driver0000` auf `GPU_UNLOCK`, S3 scharf) | **87 TFLOPS** (GT 710 sauber ignoriert; S3-Wake ungetestet) | [@southern98 in #68](https://github.com/BrightRaider/universal-gpu-unlock/discussions/68) |
| **RTX 3080 Laptop 16GB (`10DE:249c`)** | Ampere (GA104) | Notebook UEFI (Hybrid, `ReBAR 16GB`, `155 W` TGP) | **73.72 TFLOPS FP16** (`7.00x` CUDA, `0 %` Vorlast; CLI `70.70` / `76.34` BF16) | [@offbyoneBB in #26](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| **RTX 3080 Laptop GPU (`10DE:24DC`)** | Ampere (GA104) | Alienware m15 R6 (`v3.1.0` ohne Stick, `AUTOINST.FLG` im selben Start, Windows 11 Home `25H2 (26200.10253)`, Studio-Treiber `621.47 WHQL`, Hybrid Graphics AUS, `ReBAR 16384 MB`, Secure Boot AUS, `RUN0001.TXT`, Plan-C-S3 scharf, Aufwachen ungetestet) | **52 TFLOPS** (`32 -> 52`, **+62,5 %**) | [@accountno4589 in #168](https://github.com/BrightRaider/universal-gpu-unlock/discussions/168) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | ASUS PRIME Z690-A | **127.61 TFLOPS FP16** | [@crdobbs in #16](https://github.com/BrightRaider/universal-gpu-unlock/issues/16) |
| **EVGA RTX 3080 Ti 12GB** | Ampere (GA102) | MSI X570-A PRO | **119.0 TFLOPS** (`64.5 -> 119.0`, `+84.5 %`) | [@Tank-99 in #12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3080 Ti 12GB** | Ampere (GA102) | ASUS TUF GAMING Z490-PLUS (keine Details zu Version/S3/Log gemeldet) | **65 -> 99 TFLOPS** (`+52,3 %`, eingebauter Test; Follow-up `98 TFLOPS`) · 14-s-Clip `14 -> 11 Min.` (`~21 %` schneller / `1,27×`) | [@SteveReno in #66](https://github.com/BrightRaider/universal-gpu-unlock/discussions/66), [#79](https://github.com/BrightRaider/universal-gpu-unlock/discussions/79) |
| **RTX 3090 24GB** | Ampere (GA102) | MSI PRO Z790-P WIFI (`v3.1.0`, mit Stick eingerichtet, läuft ohne) | **122.6 TFLOPS** (keine Stock-Referenz gemeldet) | [@nmurphy101 in #130](https://github.com/BrightRaider/universal-gpu-unlock/discussions/130) |
| **RTX 3090 24GB** | Ampere (GA102) | Gigabyte TRX40 AORUS MASTER (`3960X`) | **117.24 TFLOPS FP16** | [@williarob in #13](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| **RTX 3090 24GB** | Ampere (GA102) | ASUS TUF GAMING B850-PLUS WIFI (ohne Version, S3 oder Log gemeldet) | **108 TFLOPS** (keine Stock-Referenz gemeldet) | [@ninjadrummer88 in #91](https://github.com/BrightRaider/universal-gpu-unlock/discussions/91) |
| **MSI RTX 3090 GAMING X TRIO 24G** | Ampere (GA102) | ASUS ROG STRIX B550-E GAMING (`5800X3D`) | **105.10 TFLOPS** | Community-verifiziert |
| **Zotac RTX 3090 Trinity OC (`10DE:2204`)** | Ampere (GA102) | ASRock B650E Phantom Gaming WiFi (`v3.0.1` USB, Windows 11, Treiber `621.47`, Pure UEFI, `ReBAR AUS (256 MB)`, Plan-C-S3 scharf trotz fehlendem `EFI_ACPI_S3_SAVE_PROTOCOL`) | **104.0 TFLOPS** (`96 %`; `RUN0001/2/4` bestätigt) | [@Richi4590 in #76](https://github.com/BrightRaider/universal-gpu-unlock/issues/76) |
| **RTX 3090 (`10DE:2204`)** | Ampere (GA102) | MSI MEG X399 CREATION (MS-7B92, BIOS `1.46`, `v3.0.4` ohne Stick, Windows 11 Pro `26H2 (26300)`, Treiber `621.47`, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot AN, `RUN0001.TXT`, S3 nicht angegeben) | **104 TFLOPS** (keine Stock-Referenz gemeldet) | [@liaoheping in #142](https://github.com/BrightRaider/universal-gpu-unlock/discussions/142) |
| **2x RTX 3090 (`10DE:2204`)** | Ampere (GA102) | MSI MPG X570 GAMING PRO CARBON WIFI (`MS-7B93`, BIOS `1.P0`, `v3.1.0` ohne Stick, `AUTOINST.FLG` im selben Start, Windows 10 Pro `22H2 (19045)`, Treiber `581.15`, **Secure Boot AN**, `ReBAR AUS (256 MB)`, verkettetes Multi-GPU-S3 `0x9e000`+`0x9d000`, `RUN0001.TXT`, Aufwachen ungetestet) | **107 + 103 TFLOPS** (keine Stock-Referenz gemeldet) | [@berkayaltug in #164](https://github.com/BrightRaider/universal-gpu-unlock/discussions/164) |
| **EVGA RTX 3090 Ti 24GB** | Ampere (GA102-350) | ASUS PRIME Z490-P (`i7-10700`) | **132.4 TFLOPS FP16 / 136.6 TFLOPS BF16** (`+102 %`) | [@m4ttfx in #495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090 Ti (`10DE:2203`)** | Ampere (GA102) | MSI MPG Z790 CARBON WIFI (`MS-7D89`, BIOS `1.90`, `v3.0.3`, Windows 11 Pro `26H2`, Treiber `621.40`, Secure Boot AN, ohne Stick, `RUN0003.TXT`, S3 Plan C scharf) | **124 TFLOPS** (Stock nicht angegeben, S3-Wake ungetestet) | [@rezakhan74 in #131](https://github.com/BrightRaider/universal-gpu-unlock/discussions/131) |
| **Dual-GPU: HP RTX 3090 (`280 W`) + EVGA 3060** | Ampere (GA102 + GA106) | ASUS TUF GAMING Z590-PLUS WIFI | **86.0 TFLOPS BF16 (`3090`) / 49.6 TFLOPS BF16 (`3060`)** | [@speechsyndev in #19](https://github.com/BrightRaider/universal-gpu-unlock/issues/19) |
| **CMP 90HX (`10DE:220D`*) + RTX 3060 12GB (`10DE:2487`)** | Ampere (GA102 + GA104) | HUANANZHI X99-QD4 rev.1.0 (BIOS `5.11`, **gepatcht** `v2.6.0`/`v3.1.0` USB, *`0x220D` ist ab `v3.1.1` im offiziellen Build, hier mit lokaler Patch in `gpu_device_ids.h` + `multi_gpu.c`, Windows 11 Pro `25H2 (26200)`, Treiber `621.40`, Secure Boot AUS, `ReBAR N/A`, `CMP 30HX 0x2189` übersprungen, `RUN0001.TXT`) | **71,92 TFLOPS FP16** (`CMP 90HX`, `69,1` BF16, `34,6` TF32, `12,5` FP32, `5.74x`) / **37,92 TFLOPS FP16** (`3060`, `39,4` BF16, `18,8` TF32, `6,0` FP32, `6.28x`) — Dashboard-`v2.6.0`-Screenshots; Text nennt außerdem `33 TFLOPS` | [@Monolit1986 in #163](https://github.com/BrightRaider/universal-gpu-unlock/discussions/163) |
| **RTX 4060 8GB** | Ada (AD107) | Desktop (`v2.3.2`) | **+30 %+** realer Speedup in ComfyUI & Topaz (8-GB-VRAM-Limit, keine OOMs) | [@khladky in #46](https://github.com/BrightRaider/universal-gpu-unlock/discussions/46) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | ASRock B550M Pro4 (BIOS `P4.00`, `v3.0.1`-Log / `v3.0.2`-Update, Windows 11 Pro `26H2`, Treiber `621.24`, Pure UEFI, `ReBAR 8192 MiB`, Secure Boot AN mit `AdaUnlock_SecureBoot.cer`, ohne Stick / `GPU_UNLOCK`, Plan-C-S3 scharf; `manage-bde -off` hat verschlüsselte Partition entsperrt) | **48 TFLOPS** (`30 -> 48`, `+60,0 %`; S3-Wake ungetestet) | [@NikosDi in #51](https://github.com/BrightRaider/universal-gpu-unlock/issues/51), [#80](https://github.com/BrightRaider/universal-gpu-unlock/discussions/80) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | MSI PRO B650M-P (`MS-7E27`, BIOS `1.J3`, `v3.0.1`, Windows 11 26H2, Treiber `621.40`, Pure UEFI, `ReBAR 8192 MiB`, Secure Boot AUS, ohne Stick / `GPU_UNLOCK`) | **46 TFLOPS** (`29 -> 46`, `+58,6 %`; S3 in `RUN0002.TXT` nicht scharf) | [@Salim-Shadman in #64](https://github.com/BrightRaider/universal-gpu-unlock/discussions/64) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | Gigabyte Z790 GAMING X AX (BIOS `F18b`, `v3.0.1` -> `v3.0.2`, Windows 11 Pro Dev `29728`, Treiber `621.47`, Pure UEFI, `ReBAR AUS` -> `ReBAR AN`, Secure Boot AUS, ohne Stick / `GPU_UNLOCK`, Plan-C-S3 scharf trotz fehlendem `EFI_ACPI_S3_SAVE_PROTOCOL`) | **45 TFLOPS** (`28 -> 45` mit `v3.0.1`; `29 -> 45` nach `ReBAR` + Standby-Wake-Test mit `v3.0.2`, `RUN0011.TXT`) | [@Numidiaware in #69](https://github.com/BrightRaider/universal-gpu-unlock/discussions/69) |
| **RTX 4060 8GB (`10DE:2882`)** | Ada (AD107) | ASRock B760M PG Lightning/D4 (BIOS `12.02`, `v3.0.2`, Windows 11 Pro `26H2`, Treiber `621.47`, Secure Boot AN, ohne Stick / `GPU_UNLOCK`, BIOS `Fast Boot` muss AUS sein — `Ultra Fast Boot` führte zu `Alive() graph=0` / `SS0=0x0`-Race; Plan-C-S3 scharf) | **~46 TFLOPS** (`~28 -> ~46`, `~+64 %`; S3-Wake ungetestet) | [@Wormix48 in #78](https://github.com/BrightRaider/universal-gpu-unlock/issues/78) |
| **RTX 4070 12GB (`10DE:2786`) + RTX 2060 6GB (`10DE:1F08`)** | Ada (AD104) + Turing (TU106) | ASUS ROG Strix B550 (`5900X`, `v2.5.0`, Dual-GPU gemischt, `GPU_UNLOCK`, Cold-/Warm-Boot OK) | **64,9 -> 88,6 TFLOPS** (`90,7` BF16, `+36,5 %`) / **23,2–24,5 -> 37,8 TFLOPS** (`+54–63 %`) | [@ECR-S in #47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4070 12GB** | Ada (AD104) | Nicht gemeldet (ohne Board, Version, S3 oder Log) | **89 TFLOPS** (`58 -> 89`, `+53,4 %`; Unsloth-Prompt-Verarbeitung wirkte schneller) | [@FlyByPC in #71](https://github.com/BrightRaider/universal-gpu-unlock/discussions/71) |
| **RTX 4070 (`10DE:2786`)** | Ada (AD104) | Board nicht gemeldet (`v3.0.4` ohne Stick, Windows 10 Home `22H2 (19045)`, Treiber `616.64`, Secure Boot AUS, `RUN0002.TXT`, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`, Plan-C-S3 scharf trotz fehlendem `EFI_ACPI_S3_SAVE_PROTOCOL`, Aufwachen ungetestet) | **84 TFLOPS** (keine Stock-Referenz gemeldet) | [@cheburektop-spec in #123](https://github.com/BrightRaider/universal-gpu-unlock/discussions/123) |
| **RTX 4060 Ti 8GB (`10DE:2788`)** | Ada (AD104/AD106) | MSI B650 (`Pure UEFI`, `ReBAR 8192 MiB`, `PCIe Gen4 x8`) | **76,0 TFLOPS** (laut Nutzer fast verdoppelt; `0x2788` nach `v2.3.1` ergänzt) | [@CangrejoDios in #35](https://github.com/BrightRaider/universal-gpu-unlock/issues/35) |
| **RTX 4060 Ti (`10DE:2803`)** | Ada (AD106) | Gigabyte Z790 EAGLE AX (BIOS `F9b`, `v3.0.2`, Windows 11 Pro `26H2 (26300)`, Treiber `621.47`, Pure UEFI, `ReBAR AUS (256 MB)`, Secure Boot AUS, ohne Stick / `GPU_UNLOCK`, Plan-C-S3 scharf) | **65 TFLOPS** (keine Stock-Referenz gemeldet; `RUN0001.TXT` bestätigt, `PLM=OPEN`, `SS0=8/8`, S3-Wake ungetestet) | [@Tinase-nau in #87](https://github.com/BrightRaider/universal-gpu-unlock/discussions/87) |
| **RTX 4060 Ti 8GB (`10DE:2803`)** | Ada (AD106) | MSI B450 GAMING PRO CARBON MAX WIFI (`MS-7B85`, BIOS `2.20`, `v3.1.0` USB, Windows 10 Enterprise `22H2 (19045)`, Treiber `610.74`, `ReBAR AUS (256 MB)`, Secure Boot AUS, `RUN0002.TXT`, `PLM=OPEN`, `SS0=8/8`, `SS1=ovr:1x`) | **67 TFLOPS** (`44 -> 67`, **+52,3 %**) | [@noob-guy-dev in #167](https://github.com/BrightRaider/universal-gpu-unlock/discussions/167) |
| **RTX 4080 Laptop GPU (`10DE:27E0`)** | Ada (AD104) | HP 8C76 (BIOS `F.20`, `v3.0.2`, Windows 11 Pro `26H2 (26300)`, Treiber `621.01`, Pure UEFI, `ReBAR AN (16384 MB)`, Secure Boot AUS, ohne Stick / `GPU_UNLOCK`, Plan-C-S3 scharf; FADT meldet Modern Standby `S0ix` `0x20c4e5`) | **85 TFLOPS** (keine Stock-Referenz gemeldet; `RUN0001.TXT` bestätigt, `PLM=OPEN`, `SS0=8/8`) | [@HUrONzgz in #92](https://github.com/BrightRaider/universal-gpu-unlock/discussions/92) |
| **RTX 4090 Laptop GPU (`10DE:2717`)** | Ada (AD103) | ASUS GX650PY (BIOS `GX650PY.324`, `v3.1.0` ohne Stick `AdaUnlockDxe.efi`, Windows 11 Pro `26H2 (26300)`, Treiber `621.47`, Secure Boot AUS, `Karte wach halten` AN: `RMDisableRtd3=1`, `EnableRuntimePowerManagement=0`, `root_port_d3cold_protected=true`, `AC ASPM=0`, Non-Identity-IOVA umgerechnet, `S0ix`-FADT `0x23c5b5`, `RUN0002.TXT`, `TRANSACTION OK`) | **96 TFLOPS** (`63 -> 96`, **+52,4 %**; erste Bestätigung von `Wach halten und neu starten` der `v3.1.0` auf echter Hardware, löst `E11` aus [#104](https://github.com/BrightRaider/universal-gpu-unlock/issues/104)) | [@drewburdick in #104](https://github.com/BrightRaider/universal-gpu-unlock/issues/104), [#152](https://github.com/BrightRaider/universal-gpu-unlock/discussions/152) |
| **RTX 4070 Laptop 8GB (`10DE:2860`)** | Ada (AD106) | ASUS G614JI (BIOS `G614JI.334`, `v3.0.2`, Windows 11 Home `26H2 (26300)`, Treiber `621.47`, Secure Boot AUS, ohne Stick / `GPU_UNLOCK`, Plan-C-S3 scharf; FADT meldet Modern Standby `S0ix` `0x23c4f5`) | **65,8–66,1 TFLOPS** (keine Stock-Referenz gemeldet; `RUN0010.TXT` bestätigt, `PLM=OPEN`, `SS0=8/8`; falsches `E17` in `v3.0.3` behoben) | [@anoshwakade10-lab in #83](https://github.com/BrightRaider/universal-gpu-unlock/issues/83) |
| **RTX 4070 Laptop GPU (`10DE:2820`)** | Ada (AD106) | Dell 0PHRDD (BIOS `1.35.0`, `v3.0.4` ohne Stick, Windows 11 Pro `26H2 (26300)`, Treiber `621.47`, Secure Boot AUS, Hybrid/iGPU-GOP, `RUN0012.TXT` in [#111](https://github.com/BrightRaider/universal-gpu-unlock/issues/111), `S0ix`-FADT `0x20c4f5`) | **31 TFLOPS** (`25 -> 31`, **+24,0 %**; `v3.0.4` löste `E11`-Rückfall) | [@the-curve-MP in #113](https://github.com/BrightRaider/universal-gpu-unlock/discussions/113) |
| **RTX 4060 Laptop 8GB (`10DE:28A0`)** | Ada (AD107) | Monster Tulpar T5 v23.1.2 (InsydeH2O, `ReBAR 8GB`, `115 W` PL) | **53.93 TFLOPS FP16 / 51.0 TFLOPS BF16** (`6.56x` CUDA, `D3cold: PROTECTED`) | [@fadedninna in #36](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| **RTX 4060 Laptop 8GB (`10DE:28E0`)** | Ada (AD107) | ASUS ROG Zephyrus G16 GU605MV (`MSHybrid`, `ReBAR 8GB`) | **53.79 TFLOPS FP16 (`+66,7 %`) / 54.38 TFLOPS BF16 (`+68,8 %`)** (ggü. `32,27` / `32,21`-Referenz) | [@KunalSoude in #39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **RTX 4050 Laptop GPU (`10DE:28E1`)** | Ada (AD107) | ASUS FA607NUQ (BIOS `FA607NUQ.300`, `v3.0.2`, Windows 11 Home Single Language `26H2 (26300)`, Treiber `621.47`, Secure Boot AUS nach Entfernen der BitLocker-verschlüsselten `GPU_UNLOCK`) | **41 TFLOPS** (keine Stock-Referenz oder Log gemeldet) | [@SHroud727 in #94](https://github.com/BrightRaider/universal-gpu-unlock/issues/94), [#95](https://github.com/BrightRaider/universal-gpu-unlock/discussions/95) |
| **RTX 4050 Laptop GPU** | Ada (AD107) | RPL Sportage_RTH (Screenshot zeigt `Update to 3.0.3`, also `≤ v3.0.2`; keine PCI-ID, S3 oder Log gemeldet) | **43 TFLOPS** (`21 -> 43`, `+104,8 %`) | [@Matrixfinder007-debug in #106](https://github.com/BrightRaider/universal-gpu-unlock/discussions/106) |
| **RTX 3050 A Laptop GPU (`10DE:2822`)** | Ada (AD106M) | HP 8DCD (`subsys 8DCD103C`, BIOS `F.08`, `v3.1.0` ohne Stick, Windows 11 Home Single Language `26H2 (26300)`, Treiber `621.47`, `30 W`, Secure Boot AUS, Hybrid/iGPU-GOP, `RUN0001.TXT` in [#149](https://github.com/BrightRaider/universal-gpu-unlock/issues/149), `TRANSACTION OK`) | **21 TFLOPS** (`16,5 -> 21`, **+27,3 %**; der Start davor fiel mit `E11` zurück, vom Start mit 21 TFLOPS gibt es kein Log) | [@saminathan2007 in #150](https://github.com/BrightRaider/universal-gpu-unlock/discussions/150) |
| **ZOTAC RTX 4080 Trinity OC** | Ada (AD103) | GIGABYTE X870 AORUS ELITE WIFI7 (`9800X3D`) | **174.29 TFLOPS FP16** | [@joobadooby in #9](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| **RTX 4080 SUPER (`10DE:2702`)** | Ada (AD103) | ASUS ROG STRIX X670E-A GAMING WIFI (BIOS `4104`, `v3.0.4`, Windows 11 Pro `26H2 / 26320`, Treiber `621.47`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AUS, `Driver0000` auf `GPU_UNLOCK`, `RUN0001.TXT`, S3 Plan C scharf) | **146 TFLOPS** (Stock nicht angegeben, S3-Wake ungetestet) | [@tighearnain in #134](https://github.com/BrightRaider/universal-gpu-unlock/discussions/134) |
| **RTX 4080 SUPER (`10DE:2702`)** | Ada (AD103) | MSI X370 GAMING PLUS (`MS-7A33`, BIOS `5.LA`, `v3.0.1`, Windows 11 25H2, Treiber `621.47`, Pure UEFI, `ReBAR 16384 MiB`, Secure Boot AN, `Driver0000` auf `GPU_UNLOCK`, S3 scharf) | **96 -> 137 TFLOPS** (`+42,7 %`, S3-Wake ungetestet) | [@Traumlewis in #59](https://github.com/BrightRaider/universal-gpu-unlock/discussions/59) |
| **RTX 4070 Ti SUPER (`10DE:2705`)** | Ada (AD103) | ASUS TUF GAMING X670E-PLUS WIFI (BIOS `2613`, `v3.0.1`, Windows 11 Pro `26H2 (26300)`, Treiber `621.47`, Secure Boot AN, ohne Stick / `DXE-DRIVER`, Plan-C-S3 scharf) | **135 TFLOPS** (keine Stock-Referenz gemeldet; `RUN0039.TXT` bestätigt, `PLM=OPEN`, `SS0=8/8`, S3-Wake ungetestet) | [@cmbsolutions in #86](https://github.com/BrightRaider/universal-gpu-unlock/discussions/86) |
| **RTX 4070 SUPER (`10DE:2783`)** | Ada (AD104) | Gigabyte B550 AORUS MASTER (BIOS `F19a`, `v3.1.0` ohne Stick `AdaUnlockDxe.efi`, Windows 11 Pro `26H2 (26300)`, Treiber `617.14`, Secure Boot AUS, `RUN0004.TXT`, `EFI_ACPI_S3_SAVE_PROTOCOL` gefunden, Plan-C-S3 scharf, Aufwachen ungetestet) | **98 TFLOPS** (keine Stock-Referenz gemeldet; erste bestätigte `RTX 4070 SUPER`) | [@tailland in #162](https://github.com/BrightRaider/universal-gpu-unlock/discussions/162) |
| **PNY RTX 4090 24GB** | Ada (AD102) | Gigabyte Z690 UD AC-Y1 (`i9-13900K`) | **255.0 TFLOPS** (`+59.4 %`, `+15–25 %` ComfyUI) | [@jacyzheng in #444](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/444) |
| **RTX 4090 24GB** | Ada (AD102) | MSI MPG X670E Carbon WIFI (`7800X3D iGPU`) | **255.0 TFLOPS FP16** (`165 -> 255`, `+54.5 %`, Multi-Drive-ESP, Headless & S3) | [@Lizardon1024 in #8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) · [#14](https://github.com/BrightRaider/universal-gpu-unlock/issues/14) · [#25](https://github.com/BrightRaider/universal-gpu-unlock/issues/25) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | MSI MAG X870 TOMAHAWK WIFI (`MS-7E51`, BIOS `1.A24`, `Ryzen 7 9800X3D`, `v2.5.0`, Windows 11 Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, Secure Boot AN) | **274,8 TFLOPS** (keine Stock-Referenz gemeldet; USB-`[I]`-Fallback-Loop in `#45`) | [@CrossssoveR in #44](https://github.com/BrightRaider/universal-gpu-unlock/discussions/44) |
| **RTX 4090 (`10DE:2684`)** | Ada (AD102) | ASUS ROG STRIX X870E-E GAMING WIFI (BIOS `2604`, `v3.1.0` ohne Stick, Windows 11 Pro `26H2 (26300)`, Treiber `621.47`, `ReBAR 32768 MiB`, `600 W`, Secure Boot AUS, `#173`-Daten; späterer Start meldete `E12` in [#173](https://github.com/BrightRaider/universal-gpu-unlock/issues/173)) | **272,1 TFLOPS** (`170 -> 272`, `+60,0 %`; `99 %` der KI-Kerne, Dashboard `RUN0006.TXT`) | [@kranktone in #172](https://github.com/BrightRaider/universal-gpu-unlock/discussions/172) |
| **ASUS ROG RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASRock Phantom Gaming X870E Nova WiFi (`Ryzen 9 9950X3D`, `v2.4.1`, Windows 11 Pure UEFI, `ReBAR 32768 MiB`, PCIe Gen4 x16, `600 W`, S3 ungetestet) | **237,64–253,06 TFLOPS** (`140,57 -> 237,64 / 239,90 / 253,06`, `+80,02 %` Peak; Bedingungen & FP32 variierten zwischen Läufen) | [@SugarFluff-WildHeart in #43](https://github.com/BrightRaider/universal-gpu-unlock/discussions/43) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASUS ROG MAXIMUS Z690 EXTREME (BIOS `4601`, `v3.0.2` USB, Windows 11 Pro `26H2`, Treiber `621.47`, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot AUS) | **244 TFLOPS** (keine Stock-Referenz gemeldet; `RUN0002.TXT` bestätigt) | [@BassBoost1981 in #81](https://github.com/BrightRaider/universal-gpu-unlock/discussions/81) |
| **RTX 4090** | Ada (AD102) | ASUS TUF GAMING B760M-PLUS II (keine Details zu Version/USB/Treiber/S3/Log gemeldet) | **245 TFLOPS** (keine Stock-Referenz gemeldet) | [@NuoLanC in #161](https://github.com/BrightRaider/universal-gpu-unlock/discussions/161) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | Gigabyte Z790 AORUS ELITE AX (BIOS `FQb`, `v3.0.3` ohne Stick `AdaUnlockDxe.efi`, Windows 11 Pro `26H2` `26300`, Treiber `621.47`, Secure Boot AUS, Plan-C-S3 scharf trotz fehlendem `EFI_ACPI_S3_SAVE_PROTOCOL`, Aufwachen ungetestet) | **240 TFLOPS** (keine Stock-Referenz gemeldet; `RUN0002.TXT` bestätigt) | [@eugendetti in #101](https://github.com/BrightRaider/universal-gpu-unlock/discussions/101) |
| **RTX 4090 24GB** | Ada (AD102) | MSI MPG X570 GAMING PLUS (keine Details zu Version/S3/Referenz gemeldet) | **238 TFLOPS** (keine Stock-Referenz gemeldet) | [@arirajs in #52](https://github.com/BrightRaider/universal-gpu-unlock/discussions/52) |
| **RTX 4090 24GB** | Ada (AD102) | ASUS ROG MAXIMUS Z790 HERO (ohne Version, S3 oder Log gemeldet) | **237 TFLOPS** (keine Stock-Referenz gemeldet) | [@leeso2021 in #128](https://github.com/BrightRaider/universal-gpu-unlock/discussions/128) |
| **RTX 4090 24GB** | Ada (AD102) | ASUS ROG STRIX B650E-F GAMING WIFI (keine Details zu Version/S3/Referenz gemeldet) | **256 TFLOPS** (keine Stock-Referenz gemeldet) | [@mikezips in #61](https://github.com/BrightRaider/universal-gpu-unlock/discussions/61) |
| **RTX 4090 24GB** | Ada (AD102) | ASUS ROG MAXIMUS Z790 DARK HERO (keine Details zu Version/S3/Referenz gemeldet) | **259 TFLOPS** (keine Stock-Referenz gemeldet) | [@gtaosama in #98](https://github.com/BrightRaider/universal-gpu-unlock/discussions/98) |
| **RTX 4090 24GB (`10DE:2684`)** | Ada (AD102) | ASUS ProArt Z790-CREATOR WIFI (BIOS `3301`, `v3.0.3` USB `[U]`, Windows 11 IoT LTSC `24H2` `26100`, Treiber `621.47`, Pure UEFI, `ReBAR 32768 MiB`, Secure Boot AUS, `RUN0002.TXT`, S3 nicht scharf) | **252 TFLOPS** (keine Stock-Referenz gemeldet) | [@kmoc in #100](https://github.com/BrightRaider/universal-gpu-unlock/discussions/100) |
| **RTX 4090 24GB** | Ada (AD102) | Hybrid iGPU / Multi-Display UEFI | Display-Handover & LoRA-Training-Speedup verifiziert | [@gabrielfougeron in #5](https://github.com/BrightRaider/universal-gpu-unlock/issues/5) |
| **ASUS WS C621E SAGE Workstation** | Multi-Socket Xeon | ASPEED AST2500 BMC / IPMI | Multi-Console-Isolation verifiziert | [@andvalb in #2](https://github.com/BrightRaider/universal-gpu-unlock/issues/2) |

> [!NOTE]
> **Weitere Turing-Berichte vor `v2.1.5` (`CMP 40HX` / `TU104-150`):** Während die **RTX 2060** inzwischen mit `v2.3.4` + GSP-Modus verifiziert ist ([Discussion #38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38)), betrafen ältere `v1.8.x`-Meldungen zu **CMP 40HX (`0x1F0B`, [#18](https://github.com/BrightRaider/universal-gpu-unlock/issues/18) / [#29](https://github.com/BrightRaider/universal-gpu-unlock/issues/29))** und **RTX 2060 `TU104-150` (`0x1E89`, [#20](https://github.com/BrightRaider/universal-gpu-unlock/issues/20))** noch die reine `v1.8.x`-Erkennung vor dem `v2.1.5`-Unlock-Fix und warten aktuell noch auf `EnableGpuFirmware=1`-Messwerte ([#15](https://github.com/BrightRaider/universal-gpu-unlock/issues/15)). Für die **CMP 40HX (`10DE:1F0B`)** bietet dieses Repo ausschließlich den Compute-Unlock (`SS0`/`SS1`); für CMP-40HX-spezifische Sperren (RT-Cores, PCIe Gen3, Display-Output) verweise ich direkt auf [Cyridd/cmpunlocker](https://github.com/Cyridd/cmpunlocker).

> [!TIP]
> Alle Messwerte wurden mit dem Tempo-Test dieses Tools (vor `v3.0.0`: `Check-GPU-Unlock.bat`) unter Windows erfasst. Die bisherigen Werte stammen aus PyTorch. Seit `v3.0.0` misst die Prüfung auch ohne Python. Sie rechnet dieselbe Aufgabe, deshalb passen ihre TFLOPS zu dieser Tabelle (verglichen bisher auf der RTX 4090). Weitere Board-/Laptop-Ergebnisse sind in Discussions oder Issues jederzeit willkommen!

</details>

---

## So viel bringt es auf deiner Karte

Grob gesagt: RTX 30 rechnet KI fast doppelt so schnell, RTX 40 meist 55 bis 85 % schneller und RTX 20 etwa 50 bis 65 % schneller. Gemessen haben das die Besitzer, vorher und nachher auf derselben Karte, in TFLOPS (`FP16`):

| Karte | Vorher | Entsperrt | Gewinn | Quelle |
| :--- | :--- | :--- | :--- | :--- |
| **RTX 4090** | 165,0 | **255,0** | **+55 %** | [#8](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| **RTX 4080 SUPER** | 113,3 | **209,4** | **+85 %** | gpu-unlock-ada #100 |
| **RTX 4080** | 100,5 | **185,5** | **+85 %** | nv-uefi-unlocker #53 |
| **RTX 4070 Ti SUPER** | 87,8 | **158,6** | **+81 %** | gpu-unlock-ada #163 |
| **RTX 4070 Ti** | 79,3 | **146,1** | **+84 %** | gpu-unlock-ada #77 |
| **RTX 4070 SUPER** | 69,0 | **122,8** | **+78 %** | gpu-unlock-ada #146 |
| **RTX 4070** | 64,9 | **88,6** | **+37 %** | [#47](https://github.com/BrightRaider/universal-gpu-unlock/issues/47) |
| **RTX 4060 Ti** | 45,6 | **77,4** | **+70 %** | nv-uefi-unlocker #87 |
| **RTX 4060** | 30 | **48** | **+60 %** | [#80](https://github.com/BrightRaider/universal-gpu-unlock/discussions/80) |
| **RTX 4060 Laptop** | 32,3 | **53,8** | **+67 %** | [#39](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| **RTX 3090 Ti** | 65,6 | **132,4** | **+102 %** | [#495](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| **RTX 3090** | 73,0 | **122,8** | **+68 %** | KohakUnlock |
| **RTX 3080 Ti** | 64,5 | **119,0** | **+84 %** | [#12](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| **RTX 3080** | 54,8 | **106,1** | **+94 %** | [#17](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| **RTX 3070 Ti** | 33,7 | **72,0** | **+114 %** | nv-uefi-unlocker #194 |
| **RTX 3070** | 36,9 | **71,9** | **+95 %** | [#37](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| **RTX 3060 Ti** | 30,0 | **61,2** | **+104 %** | [#22](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| **RTX 3060** | 24,2 | **47,0** | **+94 %** | [#24](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| **RTX 3050** | 18 | **29** | **+61 %** | [#84](https://github.com/BrightRaider/universal-gpu-unlock/discussions/84) |
| **RTX 3050 Laptop** | 16,0 | **29,1** | **+82 %** | nv-uefi-unlocker #188 |
| **RTX 2080 Ti** | 58,7 | **95,0** | **+62 %** | nv-uefi-unlocker #125 |
| **RTX 2080 SUPER** | 46,0 | **68,0** | **+48 %** | nv-uefi-unlocker #14 |
| **RTX 2070** | 36,0 | **60–63** | **+67–75 %** | nv-uefi-unlocker |
| **RTX 2060** | 26,4 | **40,0** | **+52 %** | [#38](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

Steht bei der Quelle ein Projektname, wurde die Karte mit einem anderen Unlock entsperrt. Die Tests unterscheiden sich etwas, vergleiche deshalb lieber den Gewinn als die TFLOPS. In fertigen Programmen ist der Gewinn meist kleiner, zum Beispiel etwa 45 % in ComfyUI auf der RTX 3060.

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
- **Mehr Leistung pro Watt (Taktgrenze + Undervolt statt Watt-Limit):** Statt einfach nur das Watt-Limit zu drosseln, begrenzt das **Dashboard** über **Ausgewogen** oder **Sparsam** (`2450` / `2300 MHz` Zielwert; rastet auf das nächste 15-MHz-Raster ein, z. B. `2445` / `2295 MHz` auf der RTX 4090) den maximalen GPU-Boost-Takt — in Kombination mit einem leichten **Undervolt** (`~975 mV`) wird die Karte noch effizienter. Im Langzeit-Render auf einer RTX 4090 rechnet **Ausgewogen** **66 s schneller** als ein `70 %`-Power-Limit, und **Sparsam** bleibt immer noch **34,6 s schneller** bei gleichzeitig geringerem Gesamtverbrauch — vor dem Spielen kurz **Für Spiele / Normal** drücken, damit der Takt wieder frei ist. *(Details in [DOCUMENTATION.md](../DOCUMENTATION.md#1353-ada-rtx-4090-efficiency-sweetspot--clock-capping-vs-power-limiting).)*

<details>
<summary><b>RTX-4090-Effizienztabelle: Taktgrenze vs. Power-Limit (MiniMax-H3, <code>~975 mV</code> UV + <code>+600 MHz</code> VRAM)</b></summary>
<br>

| Profil (`10,1s` / `242` Frames) | CLI / Dashboard-Preset | Renderzeit | Ø Leistung | Energie / Video | vs. `450 W` Stock |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Stock-Power-Limit (`100 %`)** | `450 W` (`-pl 450`) | `6m 24s` (`384,38 s`) | `411,4 W` | `43,93 Wh` | Referenz |
| **Ausgewogen (`2450 MHz`-Cap)** | `-lgc 210,2450` (*Ausgewogen / `--sweetspot`*) | **`6m 36s`** (`396,35 s`) | `370,8 W` | **`40,89 Wh`** | **`+3,1 %` Zeit, `-6,9 %` Energie** (**`66 s` schneller** als `70 %` PL) |
| **Sparsam (`2300 MHz`-Cap)** | `-lgc 210,2300` (*Sparsam / `--efficiency`*) | **`7m 08s`** (`427,89 s`) | `325,6 W` | **`38,74 Wh`** | **`+11,3 %` Zeit, `-11,8 %` Energie** (**`34,6 s` schneller & weniger Wh** als `70 %` PL) |
| **`70 %` Power-Limit** | `315 W` (`-pl 315`) | `7m 42s` (`462,48 s`) | `307,0 W` | `39,44 Wh` | `+20,3 %` Zeit, `-10,2 %` Energie (Takt pendelt unter `SW Power Cap`) |

> [!TIP]
> Kontrollierte `1184x896`-MiniMax-H3-Läufe mit allgemeiner **`~975 mV`-Undervolt-Kurve** und **`+600 MHz` VRAM** (`+600–700 MHz` beschleunigte das Sampling um `~3,5–4,5 %`, ab `+800 MHz` bremst GDDR6X-ECC). Vor dem Spielen per **Für Spiele / Normal** (`nvidia-smi -rgc`) zurücksetzen.

</details>

<details>
<summary><b>Technische Architektur &amp; Workload-Skalierung</b></summary>

- **Register-, `cuBLASLt`- & `-lgc`-Details:** `FUSE_SS_FMLA32` drosselt `FMLA32` (`FP16/BF16 -> FP32`), während reines `FMLA16` (`FP16 -> FP16`) ab Werk ungedrosselt läuft (der Tempo-Test prüft `FMLA32/FMLA16`; `cudnn.benchmark = True` umgeht konservative `cuBLASLt`-Heuristiken). Per `nvidia-smi -lgc` (z. B. `210,2450` / `210,2300` auf einer RTX 4090, optional mit `+600–700 MHz` VRAM) setzt **Ausgewogen** (`--sweetspot`) / **Sparsam** (`--efficiency`) die Taktgrenze und **Für Spiele / Normal** hebt sie mit `-rgc` wieder auf.

- **Warum ist der Gewinn bei $4096 \times 4096$ (+58.1 %) am größten?** AD102 hat einen **72 MB L2-Cache**; eine $4096^2$-FP16-Kachel passt komplett in den L2 (>3.5 TB/s interne Bandbreite, rein compute-limitiert), während $16384^2$ auf das externe GDDR6X-Interface auslagert. KI-Workloads arbeiten genau in $1024$–$4096$-Kacheln.
- **Warum ändert sich `Q4`-LLM-Token-Decode kaum (~0–5 %)?** Einzel-Stream-`Q4`/`Q4_K_M`/`MoE`-Decode und speicherlimitierte Videofilter hängen an der unveränderten **VRAM-Bandbreite** (`0 %`). Rechenintensive **BF16/FP16-Trainings**, **ComfyUI / FLUX / Video-DiT** und **langer LLM-Prefill** profitieren voll.

</details>

---

## Sicherheit & Anti-Cheat

- **Nur im RAM (`0` VBIOS-Schreibzugriffe):** Es wird nichts dauerhaft auf die Grafikkarte geflasht. Nach komplettem Ausschalten ist alles wieder im Werkszustand; ein temporäres Boot-Flag (`ATTEMPT.FLG`) schützt bei abgebrochenem Start vor Boot-Loops.
- **Offizielle NVIDIA-Treiber:** Läuft mit unveränderten Game-Ready- und Studio-Treibern. Dashboard und CLI prüfen Hintergrundlast (`> 15 %`), damit laufende Programme keine falschen Warnungen auslösen.
- **Standby-, Ruhezustand- & Laptop-Helfer:** Die Schalter im Programm zeigen den **S4-Ruhezustand** (`0 W` im Schlafzustand) im Startmenü an, blenden dort „Energie sparen“ aus und halten die Karte wach (**Idle Guard**, auch im Dashboard), damit Hybrid-Notebooks den Unlock im Leerlauf nicht zurücksetzen. Das Programm zeigt jeden Schalter nur auf PCs, auf denen er hilft. *(Auf Laptops verhindert ein aktiver Idle Guard das komplette `0 W`-Abschalten per `D3cold` und verbraucht dadurch im Akkubetrieb mehr Idle-Strom – unterwegs bei Bedarf einfach im Dashboard wieder ausschalten.)*

### Secure Boot & Anti-Cheat

- **Ohne Kernel-Anti-Cheat (am einfachsten):** **Secure Boot** im BIOS auf **Disabled** (bzw. *Other OS*) stellen.
- **Mit aktivem Secure Boot (Windows 11):** Im BIOS unter **Secure Boot ➔ Key Management ➔ Authorized Signatures (`db`)** `AdaUnlock_SecureBoot.cer` **anhängen (Append)** (das Programm legt die Datei auf deinen PC oder Stick) und speichern (`F10`). Fragt das BIOS vorher nach den Werksschlüsseln, wähle **No**: **Yes** lädt nur die Werksschlüssel. Hat dein BIOS keine Schlüsselverwaltung, wie bei manchen Laptops, geht die Entsperrung nur mit ausgeschaltetem Secure Boot. MOK-Schlüssel helfen nicht, weil der PC meine Dateien direkt startet. *(Niemals Werksschlüssel löschen.)*
- **BitLocker & `E02`-Tipp ([#53](https://github.com/BrightRaider/universal-gpu-unlock/issues/53)):** Verschlüsselt Windows die neue `GPU_UNLOCK`-Partition bei eingeschaltetem Secure Boot automatisch mit BitLocker, klicke im Programm auf **Entsperrung entfernen**, richte alles mit **ausgeschaltetem Secure Boot** neu ein und schalte es danach **wieder an** (mit `AdaUnlock_SecureBoot.cer` in `db`). Meldet ein Windows-Neustart `E02`, probiere einmal **komplett herunterfahren und frisch einschalten**.
- **Riot Vanguard (*Valorant* / *League of Legends*):** Secure Boot aktiviert lassen *(nur falls blockiert `AdaUnlock_SecureBoot.cer` anhängen)*, den Unlock einmal einrichten und Windows normal über **Windows Boot Manager** starten, ohne USB-Stick. Keine Treiber-Patches, Kernel-Hooks oder Runtime-Injection. *(EAC, BattlEye und Ricochet wurden nicht systematisch getestet.)*

<details>
<summary><b>Verifizierte Vanguard-, S3- &amp; Technik-Details</b></summary>

- **S4-Ruhezustand & `ReBarDxe`-Hinweis:** Reiner Register-S4-Ruhezustand (`0 W` Stromverbrauch im Schlafzustand) hat auf getesteten Systemen funktioniert; die Kombination mit fremden Pre-Boot-`ReBarDxe`-Mods (`0x610`/`0xBC0`) unter S4 Hibernate kann jedoch `Kernel-Power 41` auslösen. Idle Guard schaltet `SUB_PCIEXPRESS` `ASPM=0` nur am Netzteil aus, setzt `RMDisableRtd3=1` und `EnableRuntimePowerManagement=0` und die Root-Port-`D3cold`-Sperren (`D3ColdSupported=0`, `D3ColdEnabled=0`, `PnPCapabilities=24`) aber global in der Registry – unterwegs für volle Akkulaufzeit daher im Dashboard oder im Programm wieder ausschalten.
- **S3 Sleep + Vanguard:** Getestet mit **aktivem Secure Boot** (`Confirm-SecureBootUEFI: True`) und `vgk` / `vgtray` / Riot Client sowohl nach sticklosen Neustarts (**224.52 TFLOPS**) als auch nach ACPI S3 Sleep/Wake (**221.19 TFLOPS**). Verlässliche Sleep-Persistenz erfordert den klassischen Energiesparmodus (**ACPI S3 / Suspend to RAM**) im BIOS; bei **Modern Standby (`S0ix`)** nach dem Standby neu starten (der **S4-Ruhezustand** bleibt optional).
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
| `src\Build-Gpu-Unlock-Cli.ps1` | Führt Rust-Tests in `src\win` aus und baut `bin\gpu-unlock.exe` (`preflight`, `status`, `telemetry`, `power`, `speed`, `verify`, `logs`, `topology`, `install`, `uninstall`, `tweak`, `qr`) sowie `Universal-GPU-Unlock.exe` (das Fenster). |
| `tests\Run-MsvcHostTests.ps1` | Führt alle **15** MSVC-Host-Testsuiten aus (UEFI NVRAM, DXE, CSM, Discovery, S3, BAR0-Guard, Turing DMACTL/Unlock). |
| `tests\Run-WindowsHostTests.ps1` | Führt PowerShell-Mocks für Partitionen, USB-Sticks und Rückgängig sowie native `gpu-unlock.exe`-CLI-Regressionstests aus. |
| `python -m unittest discover -s tests -p "test_*.py" -v` | Testet Cockpit und Log-Vergleich (`-lgc`, `CARD_PROFILES`, S3-Wake-Re-Apply, PLM, dreisprachiges i18n, `compare_run_logs.py`). |
| `python tests\check_docs.py` | Prüft die Dokumente auf tote lokale Links, fehlende Überschriften und Fehlernummern ohne Erklärung. |

- **DXE-Schutz & Support-Helfer (`v2.6.0`):** `AdaUnlockDxe.efi` unterstützt den dauerhaften Bypass `\GPU-UNLOCK\DISABLE.FLG`, einmaliges Überspringen per `ESC` beim DXE-Start sowie 3-Strike-Auto-Disable über `\GPU-UNLOCK\DXE_PEND.CNT`. Unter Windows pausierst du die automatische Entsperrung mit dem Schalter **Bei jedem Start entsperren** im Programm oder mit `gpu-unlock.exe tweak auto-unlock pause|resume` und schaltest sie dort wieder ein; eine Komplett-Übersicht liefert `bin\gpu-unlock.exe status [--json]`, und zwei `RUN*.TXT`-Logs vergleicht `tools\compare_run_logs.py`.
- **Fehlernummern (`v3.0.0`):** Bootmenü, Prüfung und Setup zeigen `E01` bis `E22`, wenn etwas zu tun ist. Die **[Projektseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de#help)** erklärt jede Nummer.
- **Nichts läuft im Hintergrund (`v3.0.0`):** Nach der Einrichtung bleibt kein Programm und kein Autostart-Eintrag in Windows. Ob deine Karte entsperrt ist, siehst du, wenn du das Programm öffnest. Nur das erneute Anwenden nach dem Standby legt eine geplante Aufgabe an, und nur, wenn du es einschaltest.
- **Dokumentation & Releases:** **[DOCUMENTATION.md](../DOCUMENTATION.md)** (vollständige englische Technik-Doku) · **[CHANGELOG.md](../CHANGELOG.md)** · **[ROADMAP.md](ROADMAP.md)** ([GitHub Releases](https://github.com/BrightRaider/universal-gpu-unlock/releases)) · CI: `.github/workflows/gpu-topology-diagnostic.yml`.

<details>
<summary><b>Projektstruktur</b></summary>

```text
├── bin/                         <- Signierte BOOTX64.EFI, AdaUnlockDxe.efi, gpu-unlock.exe & begleitende Doku
├── assets/                      <- Ada (AD102), Ampere (GA102) & Turing (TU102) Microcode-Payloads
├── src/                         <- C-/ASM-Firmware, src\win\ Rust-CLI-Crate, Build- & Build-Release-Zip.ps1-Skripte
├── tests/                       <- Host-C-Tests (gemocktes UEFI), PowerShell- & Python-Unit-Tests
├── docs/                        <- Übersetzungen (README.zh-CN.md, README.de.md), Whitepaper, Archiv & images/
├── Universal-GPU-Unlock.exe     <- Die einzige Datei zum Öffnen: Einrichten, USB-Stick, Tempo, Schalter, Log, Entfernen
├── older/                       <- Boot-Dateien von v2.6.0, v2.5.0 und v2.4.1 für den Rückweg
├── tools/                       <- Dashboard und Diagnose-Werkzeuge (Python)
├── AdaUnlock_SecureBoot.cer     <- Authenticode-Zertifikat für Secure-Boot-db-Import
├── DOCUMENTATION.md             <- Vollständige englische technische Dokumentation
└── CHANGELOG.md                 <- Komplette Änderungshistorie (v1.5 - aktuell)
```

</details>
