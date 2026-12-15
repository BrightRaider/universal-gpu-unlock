<div align="center">

# Universal GPU Unlock

[English](../README.md) | [简体中文](README.zh-CN.md) | **Deutsch**

<a href="https://brightraider.github.io/universal-gpu-unlock/?lang=de"><img src="images/readme-hero-de.svg" alt="Schnellere KI auf deiner GeForce: Ein FLUX-Bild dauert mit einer RTX 4090 nur 15 statt 25 Sekunden" width="100%"></a>

<a href="https://brightraider.github.io/universal-gpu-unlock/?lang=de"><img src="images/readme-check-de.svg" alt="Meine Karte prüfen"></a>
&nbsp;
<a href="https://github.com/BrightRaider/universal-gpu-unlock/releases/latest"><img src="images/readme-download-de.svg" alt="Herunterladen"></a>

</div>

Ich bin PC-Gamer und lasse auf demselben Rechner KI laufen. NVIDIA bremst KI-Berechnungen auf normalen GeForce-Karten aus, deshalb habe ich dieses Programm gebaut. Es löst die Bremse, bevor Windows startet. Deine Spiele laufen wie vorher, und an deiner Karte wird nichts dauerhaft verändert.

## Was ist hier anders?

**Soweit ich weiß, ist das der einzige Unlock für Windows, der auch nach dem Standby (S3) aktiv bleibt.** Du schickst den PC schlafen, weckst ihn auf und arbeitest weiter. Ohne Neustart und ohne USB-Stick.

|  | Universal GPU Unlock | Andere Unlocks für Windows |
| :--- | :--- | :--- |
| **Nach dem Standby** | ✅ Bleibt entsperrt (RTX 30 und 40) | ❌ Weg oder nicht getestet |
| **Einrichten** | ✅ Herunterladen, doppelklicken, Taste drücken | Manche musst du selbst bauen |
| **Karten** | ✅ RTX 20, 30 und 40, Laptops, mehrere Karten in einem PC | Oft nur ein Teil davon |
| **Secure Boot** | ✅ Kann anbleiben, mit Riot Vanguard getestet | Muss meistens aus sein |

<sub>Ich habe im Dezember 2026 die Beschreibungen von 18 anderen Windows-Projekten verglichen. Stimmt etwas nicht mehr? Sag mir bitte Bescheid.</sub>

## 60-Sekunden-Schnellstart

> [!IMPORTANT]
> **Vorher im BIOS:** Schalte **CSM** aus, sonst kann der Bildschirm schwarz bleiben. Schalte auch **Secure Boot** aus oder [füge meinen Schlüssel hinzu](#secure-boot--anti-cheat). Ist deine Festplatte mit BitLocker verschlüsselt? Dann schreib dir vorher den Wiederherstellungsschlüssel auf.

<table>
<tr>
<td width="33%" valign="top" align="center">
<img src="images/readme-step1.svg" alt="" width="220"><br>
<b>1. USB-Stick vorbereiten</b><br>
ZIP herunterladen und entpacken, <code>Setup.bat</code> doppelklicken, <kbd>1</kbd> drücken.
</td>
<td width="33%" valign="top" align="center">
<img src="images/readme-step2.svg" alt="" width="220"><br>
<b>2. Vom Stick starten, U drücken</b><br>
PC neu starten, im Boot-Menü den Stick wählen, <kbd>U</kbd> drücken.
</td>
<td width="33%" valign="top" align="center">
<img src="images/readme-step3.svg" alt="" width="220"><br>
<b>3. Prüfen</b><br>
<code>Check-GPU-Unlock.bat</code> doppelklicken. Dort muss <code>UNLOCKED</code> stehen.
</td>
</tr>
</table>

**Es klappt? Dann drücke einmal <kbd>I</kbd>.** Starte noch einmal vom Stick, drücke <kbd>I</kbd> und tippe <code>INSTALL</code>. Der PC startet dann von selbst neu. **Schalte ihn dabei nicht aus.** Ab dann ist deine Karte bei jedem Start und auch nach dem Standby entsperrt, und der Stick kann in die Schublade.

| Taste | Was sie macht | Ohne Stick | Nach dem Standby |
| :---: | :--- | :---: | :---: |
| <kbd>U</kbd> | Einmal entsperren, bis du den PC ausschaltest | Nein | Nein |
| <kbd>P</kbd> | Einmal entsperren, bleibt nach dem Standby aktiv | Nein | ✅ Ja |
| <kbd>I</kbd> | **Bei jedem Start automatisch entsperren** | ✅ Ja | ✅ Ja |
| <kbd>R</kbd> | Automatisches Entsperren entfernen |  |  |
| <kbd>S</kbd> | Windows normal starten |  |  |

Der Standby klappt mit RTX 30 und 40 auf PCs mit klassischem Standby (S3). Viele neue Laptops haben nur Modern Standby: Starte dort nach dem Standby neu oder nimm den Ruhezustand. Auch mit RTX 20 nimmst du den Ruhezustand.

**[Zeig mir jeden Schritt mit Bildern](https://brightraider.github.io/universal-gpu-unlock/?lang=de#steps)**

<details>
<summary><b>RTX 20 und Taste fürs Boot-Menü</b></summary>

- **Nur RTX 20:** Rechtsklick auf `tools\Toggle-Turing-GSP.bat`, „Als Administrator ausführen“ wählen, dann Windows neu starten.
- **Taste fürs Boot-Menü:** `F8` (ASUS), `F11` (MSI, ASRock), `F12` (Gigabyte).

</details>

<details>
<summary><b>Etwas klappt nicht</b></summary>

- **Schwarzer Bildschirm:** Warte zwei Minuten, halte den Einschaltknopf gedrückt, bis der PC aus ist, und starte ihn wieder. Der nächste Start überspringt die Entsperrung, und Windows startet normal.
- **Nicht entsperrt:** Starte noch einmal neu. Wurde der letzte Start unterbrochen, wird die Entsperrung einmal übersprungen.
- **Nach dem Standby weg:** Starte den PC neu und nimm beim nächsten Mal `P` oder `I`.
- **Nichts hilft?** Starte `Setup.bat`, drücke `5` und hänge das Protokoll aus dem Ordner `Boot-Logs` an eine [neue Meldung auf GitHub](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose).

</details>

<details>
<summary><b>Ist es sicher? Wie werde ich es wieder los?</b></summary>

- An der Karte wird nichts dauerhaft gespeichert. Ist der PC aus, ist sie wieder im Originalzustand.
- **Entfernen:** Vom Stick starten, `R` drücken, `REMOVE` tippen und Enter drücken.
- Das ist mein privates Projekt, und es ist kostenlos. Eine Garantie kann ich nicht geben, du nutzt es auf eigenes Risiko.
- Es klappt auch mit Linux, weil es vor dem Betriebssystem läuft. Die Programme im ZIP sind für Windows gemacht.

</details>

## Klappt es mit meiner Karte?

✅ **RTX 40** und **RTX 30**<br>
✅ **RTX 20**, mit einem Extra-Schritt (siehe oben)<br>
✅ Die meisten **Laptops** mit diesen Karten<br>
❌ RTX 50, GTX, AMD, Intel

Nicht sicher? Die [Startseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de) erkennt deine Karte meist selbst und zeigt, wie viel schneller sie wird.

## Was wird schneller?

| Beispiel | Karte | Vorher | Nachher | Schneller um |
| :--- | :--- | ---: | ---: | ---: |
| Ein KI-Bild (FLUX) | RTX 4090 | 25,0 s | **15,2 s** | +64 % |
| Ein KI-Video (MiniMax-H3) | RTX 4090 | 304 s | **223 s** | +36 % |
| Ein KI-Bild (SDXL) | RTX 2080 Ti | 42 s | **33 s** | +27 % |
| Reine KI-Berechnungen | RTX 3070 | 36,9 TFLOPS | **71,9 TFLOPS** | +95 % |
| Reine KI-Berechnungen | RTX 3060 Ti | 30,0 TFLOPS | **61,2 TFLOPS** | +104 % |

Auch das Training und das Einlesen langer Texte mit einem lokalen Chatbot werden schneller. Spiele und die Schreibgeschwindigkeit der meisten lokalen Chatbots bleiben gleich. [Alle Messwerte](DETAILS.de.md)

## Secure Boot & Anti-Cheat

- **Am einfachsten:** Schalte Secure Boot im BIOS aus.
- **Anlassen:** Öffne im BIOS **Secure Boot → Key Management → Authorized Signatures (db)**, wähle **Append** (anhängen) und dann `AdaUnlock_SecureBoot.cer` vom Stick. Lösche nie die vorhandenen Schlüssel.
- **Valorant, League of Legends (Riot Vanguard):** Getestet mit eingeschaltetem Secure Boot und der automatischen Entsperrung (`I`). EAC, BattlEye und Ricochet sind nicht richtig getestet.

## Das Dashboard

Zeigt, ob deine Karte entsperrt ist, misst das Tempo und spart Strom, während deine KI arbeitet. Starte es mit `Launch-Dashboard.bat`.

<div align="center">
<img src="images/dashboard.png" alt="Das Dashboard in Windows" width="560">
</div>

## Mehr

[Alle Messwerte und technischen Details](DETAILS.de.md) · [So funktioniert der Standby](OPERATIONS_AND_PERSISTENCE.md) · [Handbuch](../DOCUMENTATION.md) · [Änderungen](../CHANGELOG.md) · [Selbst bauen](DETAILS.de.md#build-tests--dokumentation) · [Auf Ko-fi unterstützen](https://ko-fi.com/brightraider)

<details>
<summary><b>Danke</b></summary>

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pionierforschung zu GPU-Cold-States und Registerarchitektur ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Vorarbeit bei Linux `gpu-unlock` und `cmp90hx-unlock`.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Frühes Windows-WPF-Layout (inzwischen durch Python-Cockpit und `gpu-unlock.exe` ersetzt).
* **TOTORONG & JustAResearcher:** Frühe Windows-UEFI-Proof-of-Concepts.
* **Igor Wallossek (Igor'sLAB):** Technische Analysen, Leistungsverifikation und Community-Austausch.

</details>
