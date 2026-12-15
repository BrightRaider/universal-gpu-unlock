<div align="center">

# Universal GPU Unlock

[English](../README.md) | [简体中文](README.zh-CN.md) | **Deutsch**

<a href="https://brightraider.github.io/universal-gpu-unlock/?lang=de"><img src="images/readme-hero-de.svg" alt="Schnellere KI auf deiner GeForce: Ein FLUX-Bild dauert mit einer RTX 4090 nur 15 statt 25 Sekunden" width="100%"></a>

<a href="https://brightraider.github.io/universal-gpu-unlock/?lang=de"><img src="images/readme-check-de.svg" alt="Meine Karte prüfen"></a>
&nbsp;
<a href="https://github.com/BrightRaider/universal-gpu-unlock/releases/latest"><img src="images/readme-download-de.svg" alt="Herunterladen"></a>

</div>

NVIDIA bremst KI-Berechnungen auf normalen GeForce-Karten aus. Dieses Programm löst die Bremse, bevor Windows startet. Deine Spiele laufen wie vorher.

## Klappt es mit meiner Karte?

✅ **RTX 40** und **RTX 30**<br>
✅ **RTX 20**, mit einem Extra-Schritt<br>
✅ Die meisten **Laptops** mit diesen Karten<br>
❌ RTX 50, GTX, AMD, Intel

Nicht sicher? Die [Startseite](https://brightraider.github.io/universal-gpu-unlock/?lang=de) erkennt deine Karte meist selbst und zeigt, wie viel schneller sie wird.

## Drei Schritte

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

**Zufrieden?** Starte noch einmal vom Stick und drücke <kbd>I</kbd>. Ab dann ist deine Karte bei jedem Start entsperrt, ohne Stick.

**[Zeig mir jeden Schritt mit Bildern](https://brightraider.github.io/universal-gpu-unlock/?lang=de#steps)**

<details>
<summary><b>Das zuerst im BIOS prüfen</b></summary>

- **CSM** muss aus sein. Sonst kann der Bildschirm schwarz bleiben.
- **Secure Boot** muss aus sein, oder du [fügst unseren Schlüssel hinzu](#secure-boot--anti-cheat).
- **BitLocker:** Ist deine Festplatte verschlüsselt, schreib dir vorher den Wiederherstellungsschlüssel auf.
- **Nur RTX 20:** Rechtsklick auf `tools\Toggle-Turing-GSP.bat`, „Als Administrator ausführen“ wählen, dann Windows neu starten.
- **Taste fürs Boot-Menü:** `F8` (ASUS), `F11` (MSI, ASRock), `F12` (Gigabyte).

</details>

<details>
<summary><b>Etwas klappt nicht</b></summary>

- **Schwarzer Bildschirm:** Warte zwei Minuten, halte den Einschaltknopf gedrückt, bis der PC aus ist, und starte ihn wieder. Der nächste Start überspringt die Entsperrung, und Windows startet normal.
- **Nicht entsperrt:** Starte noch einmal neu. Wurde der letzte Start unterbrochen, wird die Entsperrung einmal übersprungen.
- **Nach dem Standby weg:** Starte den PC neu. Mit RTX 20 nimmst du den Ruhezustand statt Standby.
- **Nichts hilft?** Starte `Setup.bat`, drücke `5` und hänge das Protokoll aus dem Ordner `Boot-Logs` an eine [neue Meldung auf GitHub](https://github.com/BrightRaider/universal-gpu-unlock/issues/new/choose).

</details>

<details>
<summary><b>Ist es sicher? Wie werde ich es wieder los?</b></summary>

- An der Karte wird nichts dauerhaft gespeichert. Ist der PC aus, ist sie wieder im Originalzustand.
- **Entfernen:** Vom Stick starten, `R` drücken, `REMOVE` tippen und Enter drücken.
- Das ist ein kostenloses Projekt von Privatleuten. Es gibt keine Garantie, du nutzt es auf eigenes Risiko.
- Es klappt auch mit Linux, weil es vor dem Betriebssystem läuft. Die Programme im ZIP sind für Windows gemacht.

</details>

### Secure Boot & Anti-Cheat

- **Am einfachsten:** Schalte Secure Boot im BIOS aus.
- **Anlassen:** Öffne im BIOS **Secure Boot → Key Management → Authorized Signatures (db)**, wähle **Append** (anhängen) und dann `AdaUnlock_SecureBoot.cer` vom Stick. Lösche nie die vorhandenen Schlüssel.
- **Valorant, League of Legends (Riot Vanguard):** Getestet mit eingeschaltetem Secure Boot und der automatischen Entsperrung (`I`). EAC, BattlEye und Ricochet sind nicht richtig getestet.

## Mehr

[Alle Messwerte und technischen Details](DETAILS.de.md) · [Handbuch](../DOCUMENTATION.md) · [Änderungen](../CHANGELOG.md) · [Selbst bauen](DETAILS.de.md#build-tests--dokumentation) · [Auf Ko-fi unterstützen](https://ko-fi.com/brightraider)

<details>
<summary><b>Danke</b></summary>

* **[geodnb](https://github.com/geodnb) / [Ablation Lab](https://github.com/Ablation-Lab):** Pionierforschung zu GPU-Cold-States und Registerarchitektur ([GitHub](https://github.com/Ablation-Lab) · [YouTube @AblationLab](https://www.youtube.com/@AblationLab)).
* **Zagitta & WildFlash1st:** Vorarbeit bei Linux `gpu-unlock` und `cmp90hx-unlock`.
* **[Ahsan Umair (@ahsanumair)](https://github.com/ahsanumair):** Frühes Windows-WPF-Layout (inzwischen durch Python-Cockpit und `gpu-unlock.exe` ersetzt).
* **TOTORONG & JustAResearcher:** Frühe Windows-UEFI-Proof-of-Concepts.
* **Igor Wallossek (Igor'sLAB):** Technische Analysen, Leistungsverifikation und Community-Austausch.

</details>
