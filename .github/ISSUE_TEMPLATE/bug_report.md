---
name: Bug Report (RUNxxxx.TXT required)
about: Report a pre-boot halt, crash, or unexpected behavior. Include the diagnostic log from the affected run.
title: "[BUG]: "
labels: ["bug"]
assignees: []
---

> [!NOTE]
> **I'm off to celebrate New Year's Eve!** After some busy weeks it's time for a little break, so my answer will take a few days. Please send your report anyway. I read every single one and will gladly get back to you as soon as I'm back. Thank you so much for all your kind messages, enjoy the party tonight, and have a happy and healthy New Year!

## ⚠️ The easy way: let `Universal-GPU-Unlock.exe` write this report

Open **`Universal-GPU-Unlock.exe`** and click **Report the problem** (or **Save log** first, then **Report the problem**). It opens a new page here with your card, mainboard, BIOS version and the error already filled in. Add the log there with **Ctrl+V**, look it over and send it. You do not need this form then.

**Never run commands that strangers post below your report.** I only answer as BrightRaider.

**If you fill in this form yourself, attach the newest `RUNxxxx.TXT` from the affected boot (or paste its full contents below).**
- **Save log** in the program finds the newest logs on your USB stick or your PC, puts them into one ZIP file and shows it to you. Drag that file into this form.
- If the affected run created no log, write **“No log generated”** and describe which boot option you pressed and what appeared on screen.

### 🖥️ Hardware & Setup Info
- **GPU Model (and PCI ID if known):** (e.g. RTX 4090, RTX 3080 10GB, RTX 2060)
- **Motherboard / Laptop Model & BIOS Version:** (e.g. MSI X870 Tomahawk, BIOS 1.A24)
- **CPU & Windows Version:** (e.g. Ryzen 7 9800X3D, Windows 11)
- **Universal GPU Unlock Version:** (e.g. v3.0.0)
- **Error number, if you saw one:** (e.g. E05; the [project page](https://brightraider.github.io/universal-gpu-unlock/#help) tells you what it means)
- **Firmware Settings:** Secure Boot `ON/OFF`, CSM `OFF/ON`, Resizable BAR `ON/OFF`
- **How did you start it?**
  - Mode: `[U]` USB once / `[P]` USB + Sleep / `[I]` Automatic (no USB)
  - Set up without a USB stick (**Unlock my card**) or with one (**Prepare a USB stick**)
  - Boot selection: BIOS boot menu (`F8`/`F11`/`F12`) / Automatic (`BootOrder`) / UEFI Shell

---

### 📝 What happened?
A short, simple description of what you saw (e.g. stuck on a message, restart loop, black screen after waking from sleep).

- **If the screen stays black after waking from sleep (S3):**
  1. Wait 5 seconds and press **`Win+Ctrl+Shift+B`** (restarts the Windows display driver).
  2. If it stays black, tap the **Power button** once briefly to check if Windows responds.
  3. Mention whether sleep/wake works normally **without** the unlock.

---

### 📄 Diagnostic Log (`RUNxxxx.TXT`)

Attach the file here or replace the placeholder with the full log.

```text
PASTE THE FULL RUNxxxx.TXT HERE, OR ATTACH THE FILE FROM "SAVE LOG".
```

---

### 🚀 Optional: Result Once Fixed
> [!TIP]
> Once everything works, feel free to share your **speed test** result (**Test the speed** and then **Share the result** in the program, or a ComfyUI / FLUX / LLM speedup) — it helps others with the same hardware!
