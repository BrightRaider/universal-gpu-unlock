# Linux & Multi-Boot Guide (Universal GPU Unlock)

Universal GPU Unlock runs entirely in **UEFI before any operating system starts**. It never writes to your VBIOS, never installs kernel modules, and works regardless of whether the bootloader hands off to Windows or Linux.

> [!NOTE]
> My own day-to-day testing happens on **Windows 11 Pure UEFI**. Linux boot, suspend/resume (`S3`), and Secure Boot MOK flows vary more across distributions — treat the notes below as an OS-agnostic UEFI guide and share a `RUN*.TXT` log in a GitHub Issue if something behaves differently on your distro.

---

## 1. Prepare a USB Stick (No Windows Required)

You only need **any FAT32-formatted USB stick** (`1–32 GB`, or a `> 32 GB` stick with a `1 GB` FAT32 partition):

1. Download the latest release ZIP from [Releases](https://github.com/BrightRaider/universal-gpu-unlock/releases) and extract it.
2. Copy the UEFI bootloader (`bin/BOOTX64.EFI` -> `<USB>/EFI/BOOT/BOOTX64.EFI`), `bin/AdaUnlockDxe.efi` (if using `[I]`), and the required firmware asset folders (`AD102-ASSETS/` for RTX 40, `GA102-ASSETS/` for RTX 30, `TU102-ASSETS/` for RTX 20) to the root of the FAT32 USB stick, matching the layout expected by `src/profile.c`.
3. Optionally create `<USB>/EFI/BOOT/lang.cfg` containing `en`, `de`, or `zh`.

> **Tip:** If you have a Windows PC (or VM with USB passthrough) available, **Prepare a USB stick** in `Universal-GPU-Unlock.exe` handles layout, SHA-256 verification, and asset copying automatically.

---

## 2. Firmware Requirements (Same on Every OS)

- **Pure UEFI** with **CSM disabled**.
- **Secure Boot:** either **disabled**, or enroll `AdaUnlock_SecureBoot.cer` in your BIOS / MOK (`mokutil --import` only enrolls for shim/grub — most motherboards need the cert added directly to UEFI `db` if booting `BOOTX64.EFI` directly without shim).
- **Resizable BAR (ReBAR):** optional, recommended for best throughput.

---

## 3. Booting & Choosing a Mode

Restart, open your motherboard boot menu (`F8` ASUS, `F11` MSI/ASRock, `F12` Gigabyte/Lenovo/Dell, `F9` HP), and pick the **UEFI USB** entry:

- **`[U]`** — One-shot unlock for the current boot (resets to stock on full shutdown/reboot).
- **`[P]`** — One-shot unlock with S3 sleep persistence (where supported by your board/firmware).
- **`[I]`** — Install `AdaUnlockDxe.efi` as a UEFI `Driver####` entry for automatic unlock on every boot.
- **`[R]`** — Remove automatic unlock (`Driver####`).
- **`[S]`** — Skip unlock and chainload the OS normally.

### Multi-Boot Notes (Windows + Linux)
- Because `AdaUnlockDxe.efi` is registered as a UEFI **`Driver####`** entry (not a replacement for `bootmgfw.efi` or `grubx64.efi`), **GRUB, systemd-boot, rEFInd, and Windows Boot Manager stay untouched**.
- Whichever OS you pick next receives the already-unlocked GPU in RAM.
- Hold **`Esc`** during startup to bypass `[I]` once, or place an empty `\GPU-UNLOCK\DISABLE.FLG` file on your ESP (`sudo touch /boot/efi/GPU-UNLOCK/DISABLE.FLG` or wherever your ESP is mounted) to pause auto-unlock cleanly without touching NVRAM.

---

## 4. Verifying Inside Linux

Check that the GPU is detected normally and measure FP16 / BF16 Tensor throughput with PyTorch:

```bash
nvidia-smi
python3 -c "import torch, time; a=torch.randn(4096,4096,device='cuda',dtype=torch.float16); b=a.clone(); [a@b for _ in range(5)]; torch.cuda.synchronize(); t=time.perf_counter(); [a@b for _ in range(40)]; torch.cuda.synchronize(); dt=time.perf_counter()-t; print(f'{40*2*(4096**3)/dt/1e12:.2f} TFLOPS FP16')"
```

Notes:
- **NVIDIA Open vs. Proprietary Kernel Modules:** No change to the unlock itself; keep your driver up to date (RTX 20 / Turing cards require GSP firmware enabled, which is enabled by default on modern Linux drivers).
- **Power & Efficiency:** For high-wattage cards like the RTX 4090, a modest power limit (`sudo nvidia-smi -pl 350`) or clock cap keeps temperatures and fan noise low with minimal AI throughput loss.
- **Suspend / Resume (`S3`):** Verify your system actually uses `deep` sleep (`cat /sys/power/mem_sleep`), not `s2idle` (Modern Standby). If your card reverts to stock rates after resume, reboot or avoid `s2idle`.

---

## 5. Removing It Cleanly

- **Temporary pause:** `sudo touch <ESP>/GPU-UNLOCK/DISABLE.FLG` (remove the file to re-enable).
- **Full removal of `[I]`:** Boot the USB stick, press **`[R]`**, type `REMOVE`, and press Enter — or remove the `AdaUnlock` `Driver####` entry with `efibootmgr` (check carefully before deleting any NVRAM entry).
- **One-shot `[U]` / `[P]`:** Just shut down or reboot normally.
