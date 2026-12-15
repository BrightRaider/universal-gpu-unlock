# Universal GPU Unlock

[English](../README.md) | [简体中文](README.zh-CN.md) | **Deutsch** · [Projektseite mit Karten-Check](https://brightraider.github.io/universal-gpu-unlock/?lang=de)

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Stars](https://img.shields.io/github/stars/BrightRaider/universal-gpu-unlock?style=social)](https://github.com/BrightRaider/universal-gpu-unlock)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

Ich bin PC-Gamer und lasse auf demselben Rechner lokale KI laufen. NVIDIA drosselt auf normalen GeForce-Karten die KI-Berechnungen, während Spiele mit voller Leistung laufen. Universal GPU Unlock hebt diese Drossel auf, für RTX 20, 30 und 40. Es läuft vor Windows, braucht keine veränderten Treiber und schreibt nichts dauerhaft auf die Grafikkarte.

Auf meiner RTX 4090 braucht ein FLUX-Bild damit 15,2 statt 25 Sekunden und ein MiniMax-H3-Video 223 statt 304 Sekunden. **Und der Unlock bleibt auch nach dem Standby aktiv.** Das kann meines Wissens kein anderer unter Windows.

<img src="images/dashboard-v2.0.0.png" alt="Das Dashboard auf meinem PC: RTX 4090, entsperrt, 216 TFLOPS" width="640" />

## Der Unlock bleibt nach dem Standby aktiv

Geht der PC in den Standby, verliert die Karte den Strom und damit auch den Unlock. Bei anderen Windows-Lösungen heißt das: neu starten, oft wieder mit USB-Stick. Meine entsperrt die Karte beim Aufwachen erneut, noch bevor Windows weiterläuft. Auf meinem PC waren es 224,5 TFLOPS nach dem Start und 221,2 TFLOPS nach dem Standby, mit eingeschaltetem Secure Boot und laufendem Riot Vanguard.

Im Dezember 2026 habe ich die Beschreibungen von 18 anderen Windows-Projekten durchgesehen und bei keinem etwas Vergleichbares gefunden. Falls du eins kennst, schreib mir.

Es funktioniert mit RTX 30 und 40, auch mit mehreren Karten, und braucht den klassischen Standby (ACPI S3). Viele neuere Laptops haben nur noch Modern Standby. Dort und mit RTX 20 hilft der Ruhezustand oder ein Neustart.

## 60-Sekunden-Schnellstart

> [!IMPORTANT]
> Im BIOS muss **CSM ausgeschaltet** sein, sonst bleibt der Bildschirm womöglich schwarz oder Windows meldet Error Code 43. **Secure Boot** schaltest du aus, oder du [trägst meinen Schlüssel ein](#secure-boot--anti-cheat). Ist dein Laufwerk mit BitLocker verschlüsselt, schreib dir vorher den Wiederherstellungsschlüssel auf.

**1. Stick vorbereiten.** Lade das [neueste ZIP](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest) herunter, entpacke es, stecke einen FAT32-Stick ein und starte `Setup.bat`:

- `1` richtet einen neuen Stick ein, `2` aktualisiert einen vorhandenen.
- `3` legt eine versteckte 512-MB-Partition an. Die brauchst du nur, wenn auf deiner Windows-Startpartition zu wenig Platz ist.
- `4` öffnet das Dashboard, `5` speichert das letzte Boot-Log.

**2. Vom Stick starten.** Drücke beim Einschalten `F8` (ASUS), `F11` (MSI, ASRock) oder `F12` (Gigabyte) und wähle den Stick. Dann erscheint dieses Menü:

<img src="images/uefi-boot-menu-de.png" alt="Das Boot-Menü" width="760" />

- `U` entsperrt einmal. Nach dem Ausschalten ist alles wieder wie vorher. Zum Ausprobieren ist das der richtige Weg.
- `P` entsperrt ebenfalls einmal, hält aber auch den Standby durch.
- `I` installiert einen kleinen Starttreiber. Danach ist die Karte bei jedem Start entsperrt, ohne Stick, und mit RTX 30 und 40 auch nach dem Standby. Zur Bestätigung tippst du `INSTALL`. **Der PC startet dann von selbst neu, schalte ihn dabei nicht aus.**
- `R` entfernt den Starttreiber wieder (`REMOVE` tippen), `S` startet Windows ohne Unlock.

Mit `L` wechselst du die Sprache, mit der Leertaste hältst du den Countdown an.

**3. In Windows prüfen.** Öffne im entpackten Ordner eine Eingabeaufforderung und starte `.\bin\gpu-unlock.exe verify --no-bench`. Steht am Ende `LOG_UNLOCK_OK`, ist die Karte entsperrt.

<details>
<summary><b>Geschwindigkeit messen und Dashboard öffnen (braucht Python)</b></summary>

`Check-GPU-Unlock.bat` misst die Geschwindigkeit, `Launch-Dashboard.bat` zeigt alles in einem Fenster. Beide brauchen 64-Bit-Python (3.10 bis 3.13). Zum Messen brauchst du zusätzlich PyTorch mit CUDA:

```text
pip install torch --index-url https://download.pytorch.org/whl/cu128
```

</details>

Mit einer **RTX 20** startest du vorher noch `tools\Toggle-Turing-GSP.bat` als Administrator und danach Windows neu. Sonst stoppt der NVIDIA-Treiber mit Error Code 43.

Eine Anleitung, die du beim Neustart auf dem Handy mitlesen kannst, gibt es auf der [Projektseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de#steps).

## Unterstützte Karten

| Reihe | Modelle | Standby |
| :--- | :--- | :--- |
| **RTX 40** | 4090, 4090 D, 4080, 4080 SUPER, 4070 Ti SUPER, 4070 Ti, 4070 SUPER, 4070, 4060 Ti, 4060, Laptops von 4050 bis 4090 | ja |
| **RTX 30** | 3090 Ti, 3090, 3080 Ti, 3080, 3070 Ti, 3070, 3060 Ti, 3060, 3050, viele Laptops ab RTX 2050, CMP 90HX | ja |
| **RTX 20** | TITAN RTX, 2080 Ti, 2080, 2070, 2060 (auch SUPER), einige Laptops, Quadro RTX, CMP 40HX und 50HX | nein, Ruhezustand nutzen |

RTX 50 geht nicht, dafür kennt bisher niemand einen Weg. GTX 16 hat keine Tensor-Kerne, da gibt es nichts zu entsperren. Grafikkarten in externen USB4- oder Thunderbolt-Gehäusen werden auch nicht unterstützt. Die genaue Liste mit allen Geräte-IDs steht in den [Details](DETAILS.de.md#unterstützte-hardware).

Bei **Laptops** stellst du im BIOS am besten auf die dedizierte Grafikkarte um. Geht das nicht, schalte im Dashboard **Idle Guard** ein, sonst kann die Karte den Unlock im Leerlauf verlieren. Unterwegs schaltest du ihn wieder aus, weil er Akku kostet.

## Gemessen von Nutzern

Diese Werte kommen von Leuten aus den Issues und Discussions. Vorher und nachher stammen jeweils vom selben PC, in TFLOPS bei FP16, sofern nichts anderes dabeisteht.

| Karte | PC | Vorher | Nachher | |
| :--- | :--- | ---: | ---: | :--- |
| RTX 4090 | MSI X670E Carbon, 7800X3D | 165 | **255** | [@Lizardon1024](https://github.com/BrightRaider/universal-gpu-unlock/issues/8) |
| RTX 4060 Laptop | Monster Tulpar T5 | 28,5 | **53,9** | [@fadedninna](https://github.com/BrightRaider/universal-gpu-unlock/issues/36) |
| RTX 3080 10 GB | ASRock A520M-HVS | 54,8 | **106** | [@KaengiSchmaengi](https://github.com/BrightRaider/universal-gpu-unlock/issues/17) |
| RTX 3070 | ASUS TUF B550M-PLUS, 5600G | 36,9 | **71,9** | [@orouge97](https://github.com/BrightRaider/universal-gpu-unlock/issues/37) |
| RTX 3060 12 GB | Gigabyte B760M D2H | 24,2 | **47,0** | [@henry-richard7](https://github.com/BrightRaider/universal-gpu-unlock/issues/24) |
| RTX 2060 | 172 Watt | 26,4 | **40,0** | [@SugarFluff-WildHeart](https://github.com/BrightRaider/universal-gpu-unlock/discussions/38) |

<details>
<summary><b>Alle 15 Ergebnisse und ein Screenshot</b></summary>

Die übrigen Ergebnisse:

| Karte | PC | Vorher | Nachher | |
| :--- | :--- | ---: | ---: | :--- |
| RTX 4080 | Gigabyte X870 AORUS ELITE, 9800X3D | | **174** | [@joobadooby](https://github.com/BrightRaider/universal-gpu-unlock/issues/9) |
| RTX 4060 Laptop | ASUS ROG Zephyrus G16 | 32,3 | **53,8** | [@KunalSoude](https://github.com/BrightRaider/universal-gpu-unlock/issues/39) |
| RTX 3090 Ti | ASUS PRIME Z490-P, i7-10700 | 67,5 | **136,6** (BF16) | [@m4ttfx](https://github.com/windows-GPU-UNLOCK/Windows-GPU-UNLOCK/issues/495#issuecomment-7077703728) |
| RTX 3090 | Gigabyte TRX40 AORUS MASTER, 3960X | | **117** | [@williarob](https://github.com/BrightRaider/universal-gpu-unlock/issues/13) |
| RTX 3080 Ti | MSI X570-A PRO | 64,5 | **119** | [@Tank-99](https://github.com/BrightRaider/universal-gpu-unlock/issues/12) |
| RTX 3080 Laptop | 155 Watt | 39,4 | **73,7** | [@offbyoneBB](https://github.com/BrightRaider/universal-gpu-unlock/discussions/26) |
| RTX 3060 Ti | MSI PRO Z790-A, i5-14600KF | 30,0 | **61,2** | [@karadeveci](https://github.com/BrightRaider/universal-gpu-unlock/issues/22) |
| RTX 2050 Laptop | ASUS TUF A15 | 15,4 | **26,7** (BF16) | [@Udder664](https://github.com/BrightRaider/universal-gpu-unlock/issues/40) |
| RTX 2080 Ti | SDXL-Bild in 33 statt 42 s | | **96,0** | [@tesintest](https://github.com/BrightRaider/universal-gpu-unlock/issues/31) |

<a href="https://github.com/BrightRaider/universal-gpu-unlock/discussions/26"><img src="https://github.com/user-attachments/assets/9b17608a-89c6-40f1-8744-65a2beb0d66f" alt="RTX 3080 Laptop von offbyoneBB mit 73,72 TFLOPS" width="620" /></a>

<sub>Screenshot von @offbyoneBB: RTX 3080 Laptop mit 73,72 TFLOPS.</sub>

</details>

Deine Karte fehlt? Schick mir dein Ergebnis über die [Issues](https://github.com/BrightRaider/universal-gpu-unlock/issues) oder [Discussions](https://github.com/BrightRaider/universal-gpu-unlock/discussions), dann trage ich es ein.

## Was schneller wird und was nicht

Am meisten bringt es bei Bildern und Videos (FLUX, SDXL, ComfyUI), beim Training und wenn ein lokales Sprachmodell lange Texte einliest. Beim Schreiben der Antwort bremst dagegen der Grafikspeicher, da ändert sich mit Q4-Modellen kaum etwas. Spiele laufen genauso schnell wie vorher.

Im Dashboard kannst du außerdem den Takt begrenzen. Auf meiner 4090 war die Einstellung **Sweetspot** in langen MiniMax-H3-Läufen bis zu 66 Sekunden schneller als ein Power-Limit von 70 %. Vor dem Spielen klickst du auf **Gaming / Stock**.

## Secure Boot & Anti-Cheat

Am einfachsten ist es, Secure Boot im BIOS auszuschalten.

Willst du es anlassen, öffne im BIOS **Secure Boot → Key Management → Authorized Signatures (db)** und hänge `AdaUnlock_SecureBoot.cer` vom Stick an. Wichtig ist **Append** (anhängen), lösche nie die vorhandenen Schlüssel.

Mit Riot Vanguard (Valorant, League of Legends) habe ich es getestet: Secure Boot an, einmal `I`, Stick abziehen, normal starten. EAC, BattlEye und Ricochet habe ich nicht systematisch getestet.

## Wenn etwas nicht klappt

<details>
<summary><b>Der Bildschirm bleibt schwarz</b></summary>

Warte zwei Minuten, halte dann den Einschaltknopf gedrückt und starte neu. Der nächste Start überspringt den Unlock automatisch und Windows kommt normal hoch. Prüfe dann, ob CSM im BIOS ausgeschaltet ist.

</details>

<details>
<summary><b>Nach dem Start ist die Karte nicht entsperrt</b></summary>

Wurde der letzte Start unterbrochen, setzt der Unlock zur Sicherheit einmal aus. Starte noch einmal neu. Auf manchen ASUS- und MSI-Boards musst du im BIOS Fast Boot ausschalten, damit `I` funktioniert.

</details>

<details>
<summary><b>Du kommst nicht weiter</b></summary>

Starte `Setup.bat`, drücke `5` und hänge das Log an ein [Issue](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose). Ohne Log kann ich leider nur raten.

</details>

## Ist das sicher?

Auf die Karte wird nichts geflasht. Der Unlock steckt nur in flüchtigen Registern und ist weg, sobald der PC aus ist. Mit `I` liegen zusätzlich ein Treiber auf der Startpartition und ein Eintrag im UEFI, beides entfernst du mit `R`.

Das ist trotzdem mein privates Projekt und greift tief in den Startvorgang ein. Eine Garantie kann ich nicht geben, du nutzt es auf eigenes Risiko.

## Mehr

- [Details](DETAILS.de.md): alle Messwerte, Geräte-IDs und technischen Hintergründe
- [Standby und automatischer Start](OPERATIONS_AND_PERSISTENCE.md), [Handbuch](../DOCUMENTATION.md) und [Changelog](../CHANGELOG.md), auf Englisch
- [Selbst bauen](DETAILS.de.md#build-tests--dokumentation)

## Danke an

- **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab)** für die Grundlagenforschung zu Kaltstart-Zuständen und Registern ([YouTube](https://www.youtube.com/@AblationLab))
- **Zagitta & WildFlash1st** für `gpu-unlock` unter Linux und `cmp90hx-unlock`
- **[Ahsan Umair](https://github.com/ahsanumair)** für die erste Windows-Oberfläche
- **TOTORONG & JustAResearcher** für die frühen UEFI-Prototypen unter Windows
- **Igor Wallossek (Igor'sLAB)** für Analysen und Leistungsmessungen
- und alle, die mir Logs und Messwerte geschickt haben

Wenn dir das Projekt Zeit spart, freue ich mich über einen Kaffee:

<a href="https://ko-fi.com/brightraider"><img height="36" src="https://storage.ko-fi.com/cdn/kofi2.png?v=3" alt="Buy Me a Coffee at ko-fi.com" /></a>
