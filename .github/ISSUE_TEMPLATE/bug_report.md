---
name: Bug Report (RUNxxxx.TXT required)
about: Report a pre-boot halt, crash, or unexpected behavior. Include the diagnostic log from the affected run.
title: "[BUG]: "
labels: ["bug"]
assignees: []
---

## ⚠️ Before submitting: save your log with `Setup.bat` **`[5]`**

**Attach the newest `RUNxxxx.TXT` from the affected boot (or paste its full contents below).**
- Easiest way: open **`Setup.bat`** and pick **`[5]`** (*Save log for help*). It finds the latest log from your USB stick or built-in partition automatically.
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
  - Set up without a USB stick (Enter in `Setup.bat`) or with one (`[1]`)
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
PASTE THE FULL RUNxxxx.TXT HERE, OR ATTACH THE FILE (FROM Setup.bat [5]).
```

---

### 🚀 Optional: Result Once Fixed
> [!TIP]
> Once everything works, feel free to share your **speed test** result (`Setup.bat`, then `T`) (or a ComfyUI / FLUX / LLM speedup) — it helps others with the same hardware!
