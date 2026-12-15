<div align="center">

# Universal GPU Unlock

[English](../README.md) | [简体中文](README.zh-CN.md) | **Deutsch**

**Macht GeForce RTX 20, 30 und 40 schneller für KI.<br>Kostenlos, und an deiner Grafikkarte wird nichts dauerhaft verändert.**

[![GitHub Release](https://img.shields.io/github/v/release/BrightRaider/universal-gpu-unlock?color=blue&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/BrightRaider/universal-gpu-unlock/total?color=green&logo=github)](https://github.com/BrightRaider/universal-gpu-unlock/releases)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-Buy%20Me%20A%20Coffee-ff5e5b?style=flat&logo=kofi&logoColor=white)](https://ko-fi.com/brightraider)

### [Hier starten: Karte prüfen und den Schritten folgen](https://brightraider.github.io/universal-gpu-unlock/?lang=de)

<img src="images/dashboard-unlocked.png" alt="Das Dashboard zeigt eine entsperrte RTX 4090" width="640" />

</div>

NVIDIA bremst KI-Berechnungen auf normalen GeForce-Karten aus. Dieses Programm löst die Bremse, bevor Windows startet. Du behältst den normalen NVIDIA-Treiber, und deine Spiele laufen wie vorher.

## Klappt es mit meiner Karte?

| Deine Karte | |
| :--- | :--- |
| **RTX 40** und **RTX 30** | Ja |
| **RTX 20** | Ja, mit einem Extra-Schritt (siehe unten) |
| **Laptops** mit diesen Karten | Die meisten. Die genaue Liste steht auf der [Startseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de). |
| RTX 50, GTX 16 und älter, AMD, Intel, Karten in einer externen Box | Nein |

## Was wird schneller?

| Beispiel | Vorher | Nachher |
| :--- | ---: | ---: |
| Ein KI-Bild (FLUX, RTX 4090) | 25,0 s | **15,2 s** |
| Ein KI-Video (MiniMax-H3, RTX 4090) | 304 s | **223 s** |
| Ein KI-Bild (SDXL, RTX 2080 Ti) | 42 s | **33 s** |

Auch das Training und das Einlesen langer Texte mit einem lokalen Chatbot werden schneller. Spiele und die Schreibgeschwindigkeit der meisten lokalen Chatbots bleiben gleich.

## So geht es los

**Prüfe zuerst:**
- **CSM** muss im BIOS ausgeschaltet sein. Sonst kann der Bildschirm schwarz bleiben.
- **Secure Boot** muss im BIOS ausgeschaltet sein, oder du [fügst unseren Schlüssel hinzu](#secure-boot--anti-cheat).
- Ist deine Festplatte mit **BitLocker** verschlüsselt? Dann schreib dir vorher den Wiederherstellungsschlüssel auf.
- **Nur RTX 20:** Rechtsklick auf `tools\Toggle-Turing-GSP.bat`, „Als Administrator ausführen“ wählen und Windows neu starten.

**Dann:**
1. **Stick vorbereiten:** [ZIP herunterladen](https://github.com/BrightRaider/universal-gpu-unlock/releases/latest) und entpacken. USB-Stick (FAT32) einstecken, `Setup.bat` doppelklicken und `1` drücken.
2. **Vom Stick starten:** PC neu starten und immer wieder die Taste fürs Boot-Menü drücken: `F8` (ASUS), `F11` (MSI, ASRock) oder `F12` (Gigabyte). Den Eintrag mit „USB“ wählen.
3. **`U` drücken.** Die Karte wird entsperrt und Windows startet.
4. **Prüfen:** `Check-GPU-Unlock.bat` doppelklicken. Steht dort `UNLOCKED` oder `LOG_UNLOCK_OK`, hat es geklappt.
5. **Dauerhaft einrichten:** Noch einmal vom Stick starten, `I` drücken, `INSTALL` tippen und Enter drücken. Der PC startet von selbst neu. **Schalte ihn dabei nicht aus.** Danach brauchst du den Stick nicht mehr.

## Etwas klappt nicht?

- **Schwarzer Bildschirm:** Warte zwei Minuten, halte den Einschaltknopf gedrückt, bis der PC aus ist, und starte ihn wieder. Der nächste Start überspringt die Entsperrung, und Windows startet normal.
- **Nach dem Standby ist die Entsperrung weg:** Starte den PC neu. Mit RTX 20 nimmst du den Ruhezustand statt Standby.
- **Mehr Antworten:** [Hilfe auf der Startseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de#help).
- **Nichts hilft?** Starte `Setup.bat`, drücke `5` und hänge das Protokoll aus dem Ordner `Boot-Logs` an eine [neue Meldung auf GitHub](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose).

## Gut zu wissen

- **Nichts Dauerhaftes auf der Karte:** Ist der PC aus, ist die Karte wieder im Originalzustand.
- **Wieder entfernen:** Vom Stick starten, `R` drücken, `REMOVE` tippen und Enter drücken.
- **Auf eigenes Risiko:** Das ist ein kostenloses Projekt von Privatleuten. Es gibt keine Garantie.
- **Linux:** Die Entsperrung läuft, bevor ein Betriebssystem startet, und klappt deshalb auch mit Linux. Die Programme im ZIP sind für Windows gemacht.

### Secure Boot & Anti-Cheat

- **Am einfachsten:** Schalte Secure Boot im BIOS aus.
- **Du willst es anlassen:** Öffne im BIOS **Secure Boot → Key Management → Authorized Signatures (db)**, wähle **Append** (anhängen) und dann `AdaUnlock_SecureBoot.cer` vom Stick. Lösche nie die vorhandenen Schlüssel.
- **Valorant und League of Legends (Riot Vanguard):** Getestet mit eingeschaltetem Secure Boot und der automatischen Entsperrung (`I`). EAC, BattlEye und Ricochet sind nicht richtig getestet.

## Mehr

- [Alle Messwerte, Optionen und technischen Details](DETAILS.de.md)
- [Vollständiges Handbuch](../DOCUMENTATION.md) · [Standby und automatischer Start](OPERATIONS_AND_PERSISTENCE.md) · [Änderungen](../CHANGELOG.md) (alle auf Englisch)
- [Selbst bauen](DETAILS.de.md#build-tests--dokumentation)

## Danksagung

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pionierforschung zu GPU-Cold-States und Registerarchitektur ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Vorarbeit bei Linux `gpu-unlock` und `cmp90hx-unlock`.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Frühes Windows-WPF-Layout (inzwischen durch Python-Cockpit und `gpu-unlock.exe` ersetzt).
* **TOTORONG & JustAResearcher:** Frühe Windows-UEFI-Proof-of-Concepts.
* **Igor Wallossek (Igor'sLAB):** Technische Analysen, Leistungsverifikation und Community-Austausch.

## Unterstützung

Hat es dir Zeit gespart? Du kannst mir [auf Ko-fi einen Kaffee ausgeben](https://ko-fi.com/brightraider). Das Geld geht in Updates und Testhardware.
