---
name: Bug Report (RUNxxxx.TXT required)
about: Report a pre-boot halt, crash, or unexpected behavior. Include the diagnostic log from the affected run.
title: "[BUG]: "
labels: ["bug"]
assignees: []
---

## ⚠️ Before submitting: include your `RUNxxxx.TXT` log

**For every bug report, attach the `RUNxxxx.TXT` from the affected run or paste its full contents in the Diagnostic Log section below.** For a USB boot, look in the root of the USB drive.

If the affected run created no log, write **“No log generated”** and say which boot option you used and what happened. If a separate setup or installation run produced a log, attach it and label it accordingly.

### 🖥️ Hardware & Platform Information
- **GPU Model:** (e.g. RTX 4090, RTX 3080 10GB, RTX 2080 Ti)
- **Motherboard / Chipset:** (e.g. ASUS ROG X670E, MSI Z790, Gigabyte B550)
- **Release Version:** (e.g. v2.0.0)
- **Storage Configuration:** (e.g. 1x NVMe M.2, 2x SSDs, etc.)
- **Display Setup:** (e.g. 1x DP on target GPU, multi-monitor, etc.)

---

### 📝 Problem Description
A clear and concise description of what happened (e.g. halted at pre-flight, screen behavior, boot loop, etc.).

---

### 📄 Diagnostic Log (`RUNxxxx.TXT`)

Attach the file here or replace the placeholder with the full log. If no log was generated, describe the affected boot as noted above.

```text
PASTE THE FULL RUNxxxx.TXT HERE, OR REPLACE THIS BLOCK WITH THE ATTACHMENT OR “NO LOG GENERATED” DETAILS.
```

---

### 🚀 Community Benchmarks (Once Resolved / "Little Thank-You")
> [!TIP]
> **Once your issue is resolved and your unlock is running:**  
> As a small thank-you to the project and community, feel free to run **`Check-GPU-Unlock.bat`** (or your favorite PyTorch / ComfyUI / FLUX benchmark) and post a quick screenshot or your TFLOPS numbers here! It helps everyone see real-world performance gains across different hardware setups.
