# Synchronization Matrix & Component Dependencies
**Universal GPU Unlock (One-Click UEFI Tool)**

This document serves as the central reference and checklist for all development, testing, and release steps. It defines which components are interconnected so that every change keeps dependent modules, GUIs, tests, and documentation in sync.

---

## 1. Component Overview & Dependency Graph

Release images are built under `src/build` and `src/build_dxe`. The maintained `bin` images are replaced only after signing with the existing release key. Sign and verify both EFI images, then create the versioned release ZIP from the matching commit.

```mermaid
flowchart TD
    subgraph SOT["Single Sources of Truth"]
        VH["src/version.h<br/>(Version Number)"]
        DEV["src/gpu_device_ids.h<br/>(Supported GPU IDs)"]
    end

    subgraph EFI["EFI Core & Firmware (C / EDK2)"]
        APP["src/app.c<br/>src/boot_io.c / src/gop_menu.h<br/>(Boot Menu UI & Messages)"]
        NVRAM["src/driver_nvram.c<br/>(ESP/USB Driver Staging)"]
        REL["src/unlock_release.c<br/>(Multi-GPU Plan & GOP)"]
        S3["src/s3_resume.c<br/>(S3 Suspend-to-RAM)"]
        BIN_BOOT["bin/BOOTX64.EFI<br/>(Signed Bootloader)"]
        BIN_DXE["bin/AdaUnlockDxe.efi<br/>(Signed DXE Driver)"]
    end

    subgraph DEPLOY["Shared Deployment Engine"]
        DEP_COMM["tools/Deploy-UsbCommon.ps1<br/>(Deploy-UniversalToUsb)"]
    end

    subgraph CLI["CLI / Setup Tools (PowerShell / Batch / Python)"]
        SETUP_PS["tools/Setup-AdaUnlock.ps1<br/>(Preflight & Drive Scanner)"]
        SETUP_BAT["Setup.bat<br/>tools/Update-USB.bat"]
        PART_BAT["tools/Create-Unlock-Partition.bat<br/>tools/Create-Unlock-Partition.ps1<br/>(512MB FAT32 Creator)"]
        TOOLS_WIN["Check-GPU-Unlock.bat<br/>Launch-Dashboard.bat<br/>tools/Toggle-Turing-GSP.bat<br/>tools/Toggle-Sleep-Button.bat<br/>tools/Setup-FastResume.bat"]
        COCKPIT["tools/gpu_dashboard.py<br/>tools/dashboard_i18n.py<br/>tools/gu_*.py<br/>tools/quick_check.py"]
    end

    subgraph WIN_CORE["Native Windows Companion CLI (Rust / Win32 / NVML)"]
        RUST_WIN["src/win/ (build.rs, main.rs, win32.rs, nvml.rs, logs.rs, topology.rs, install.rs, internal_boot.rs, tweak.rs, verify.rs, gpu_speed.rs, spirv.rs)"]
        BIN_WIN["bin/gpu-unlock.exe<br/>(preflight, status, telemetry, power, speed, verify, logs, topology, install, uninstall, tweak)"]
    end

    subgraph TESTS["Test Harness (MSVC / Cargo / Python)"]
        TEST_RUN["tests/Run-MsvcHostTests.ps1<br/>tests/Run-WindowsHostTests.ps1<br/>tests/test_clock_cap.py<br/>tests/check_docs.py"]
    end

    subgraph DOCS["Documentation & Release"]
        README["README.md / docs/README.*.md<br/>bin/README.md"]
        DOC["DOCUMENTATION.md"]
        BIN_DOC["bin/DOCUMENTATION.md"]
        CHANGELOG["CHANGELOG.md / bin/CHANGELOG.md"]
        ZIP["Universal_GPU_Unlock_vX.X.X.zip<br/>(Unified Release Package)"]
    end

    VH --> APP & NVRAM & DEP_COMM & RUST_WIN & README & CHANGELOG & ZIP
    DEV --> DEP_COMM & SETUP_PS & RUST_WIN & TESTS
    NVRAM & APP --> BIN_BOOT & BIN_DXE
    REL & S3 --> BIN_BOOT & BIN_DXE
    RUST_WIN --> BIN_WIN
    DEP_COMM --> SETUP_PS & COCKPIT
    BIN_BOOT & BIN_DXE & BIN_WIN --> ZIP
    DOC --> BIN_DOC & ZIP
    README & CHANGELOG --> ZIP
```

---

## 2. Detailed Synchronization Matrix

| When the following changes ... | ... these files must be updated & synchronized | Check / Verification Step |
| :--- | :--- | :--- |
| **UEFI Boot Menu, i18n & Pre-Menu CSM Probe** | 1. `src/gop_menu.h` & `src/uefi_lang.h` (`8x16` ASCII/DE umlauts + GNU Unifont `16x16` CJK, `2x–3x` scrolling `GuGopCon`)<br/>2. `src/boot_io.c` / `src/boot_io.h` / `src/app.c` (`[L]` language toggle, `EFI\BOOT\lang.cfg`, `GuBootSetCsmStatus`, `GuBootSilence`/`Unsilence`)<br/>3. `src/unlock_release.c` / `src/unlock_release.h` (`GuProbePreMenuCsmStatus`)<br/>4. `tools/Deploy-UsbCommon.ps1`, `tools/dashboard_i18n.py`, `tools/gu_boot_logs.py` (`lang.cfg` preset sync)<br/>5. `bin/BOOTX64.EFI` & `bin/AdaUnlockDxe.efi`, `docs/images/uefi-*.png`, `DOCUMENTATION.md` (`13.55`) | `tests/Run-MsvcHostTests.ps1` (`test_boot_select.c`, `test_csm_handover.c`)<br/>`python -m unittest tests.test_clock_cap -v`<br/>`src/Build-Experimental-MSVC.ps1` |
| **New Python module in `tools/`** | 1. `tools/Deploy-UsbCommon.ps1` (`Get-GuUsbToolFiles`)<br/>2. `bin/gpu-unlock.exe` (rebuild: `src/win/build.rs` embeds the list for `install usb`) | `python -m unittest tests.test_clock_cap` (`test_every_python_tool_is_deployed_to_usb`) |
| **Error numbers (`E01`–`E22`)** | 1. Where the number is shown: `src/uefi_lang.h` (`GU_HELP`), `src/win/src/logs.rs` (`error_number()`), `tools/Setup-AdaUnlock.ps1` (`Stop-GuSetup`, `Get-GuStartPlan`), `tools/Update-Release.ps1`, `tools/Undo-Everything.ps1`, `tools/quick_check.py`<br/>2. `docs/index.html` (`errors` lists in EN, DE and ZH, same order; `err_no` names the highest number)<br/>3. EFI files and `bin/gpu-unlock.exe` (rebuild if their number changed) | `python tests/check_docs.py` |
| **`Setup.bat` start screen** | 1. `tools/Setup-AdaUnlock.ps1` (`Get-GuStartPlan` for Enter; `m1`…`m8` for *More*, in three languages, exit code `10 + number`)<br/>2. `Setup.bat` (label for the exit code)<br/>3. `docs/DETAILS*.md` (quick start and file tree), `README*.md`, `docs/index.html` | `tests/Run-WindowsHostTests.ps1` |
| **One-time installation (`AUTOINST.FLG`)** | 1. `src/boot_io.c` (`GU_AUTO_INSTALL_FLAG`, `GuTakeAutoInstall`)<br/>2. `src/win/src/internal_boot.rs` (`AUTO_INSTALL_FLAG`) and `src/win/src/install.rs` (removal)<br/>3. Both EFI files and `bin/gpu-unlock.exe` (rebuild) | `tests/Run-MsvcHostTests.ps1`<br/>`cargo test --locked` |
| **Built-in speed test (`speed`, `verify --builtin`)** | 1. `src/win/src/verify.rs` (`speed_text`) and `tools/gpu_dashboard.py` (`display_builtin_speed`): TFLOPS only from `matmul_tflops`, never from `tensor_tflops`<br/>2. `tools/gu_benchmark.py` (`benchmark_gemm`): same matrix size as `SIZE` in `src/win/src/spirv.rs`<br/>3. `tools/dashboard_i18n.py` (`speed_*`, `baseline_*`)<br/>4. `bin/gpu-unlock.exe` (rebuild) | `cargo test --locked`<br/>`python -m unittest tests.test_clock_cap` |
| **Result window** | 1. `src/win/src/after_start.rs`, `src/win/src/bin/gpu-unlock-start.rs`<br/>2. `src/win/src/logs.rs` (`result_text`, `error_number`)<br/>3. `bin/gpu-unlock.exe` and `bin/gpu-unlock-start.exe` (rebuild both) | `cargo test --locked`<br/>`bin\gpu-unlock.exe after-start --preview` |
| **Files on the `GPU_UNLOCK` partition** | 1. `src/win/src/internal_boot.rs` (`internal_manifest`)<br/>2. `src/win/src/install.rs` (`collect_internal_uninstall_paths`)<br/>3. `tools/Undo-Everything.ps1` (`Get-GuForeignEntries`; an unknown name keeps the partition) | `tests/Run-WindowsHostTests.ps1` |
| **Name or layout of the release ZIP, signing certificate** | `tools/Update-Release.ps1` (older versions check the new release with their own rules) | `tests/Run-WindowsHostTests.ps1` |
| **New C source file for `BOOTX64.EFI` / `AdaUnlockDxe.efi`** | 1. `src/Build-EfiCommon.ps1` (`$GuEfiSharedSources`, used by both images)<br/>2. `tests/Run-MsvcHostTests.ps1` (only if a host test links the file) | Run `src\Build-Experimental-MSVC.ps1` and `src\Build-Dxe-Driver.ps1`. |
| **Version number (e.g., bump from v2.0.0 to v2.0.1)** | 1. `src/version.h` & `bin/version.h` (`GU_VERSION_STRING`, `GU_VERSION_TAG`, etc.)<br/>2. `CHANGELOG.md` & `bin/CHANGELOG.md` (new version section with date; older history in `docs/CHANGELOG_ARCHIVE.md`)<br/>3. `docs/index.html` (`VERSION` and `SIZE_MB` at the top of the script)<br/>4. `src/win/Cargo.toml` & `src/win/Cargo.lock`<br/>5. `bin/BOOTX64.EFI`, `bin/AdaUnlockDxe.efi` (recompile & sign), `bin/gpu-unlock.exe` & `bin/gpu-unlock-start.exe` (rebuild; the starter carries the version only in its file properties)<br/>6. `Universal_GPU_Unlock_v<VERSION>.zip` (`src/Build-Release-Zip.ps1`, packs the last commit, so commit first) | `Select-String -Path "bin\*.EFI" -Pattern "vX.X.X"`<br/>`powershell tests/Run-MsvcHostTests.ps1` |
| **ESP capacity, partitioning, or cold-boot persistence** | 1. `src/driver_nvram.c` (`OpenOrCreateDirRecursive`, `StageArchAssetsToVolume`, `CopyFileBetweenVolumes`, `EFI_VOLUME_FULL` handling)<br/>2. `src/app.c` (`RunInstall`, screen message)<br/>3. `tools/Setup-AdaUnlock.ps1` & `tools/Create-Unlock-Partition.ps1` (pre-flight checks for BitLocker, Secure Boot, ESP size, S0ix, hidden FAT32 creation)<br/>4. `src/win/` (`gpu-unlock.exe preflight`, `logs export --include-esp`)<br/>5. `README.md`, `DOCUMENTATION.md`, `docs/OPERATIONS_AND_PERSISTENCE.md` & `bin/` copies | `tests/Run-WindowsHostTests.ps1`<br/>`tests/test_driver_nvram.c`<br/>`tests/test_s3_resume.c` |
| **S3 Sleep Persistence (`[P]` / `[I]` mode & telemetry)** | 1. `src/s3_resume.c` / `src/s3_resume.h` / `src/s3_facs.c` / `src/s3_save.h`<br/>2. `src/port.h` / `src/port.c` / `src/vendor/unlock_610.c` (S3 Arena & IOMMU non-identity repack)<br/>3. `src/app.c` / `src/dxe_main.c` (`[P]` / `[I]` / `GuAcpiRefreshShadowChain`)<br/>4. `tools/Deploy-UsbCommon.ps1` (`hide_s3.cfg` handler & `Get-GuUsbToolFiles`)<br/>5. `tools/Toggle-Sleep-Button.bat` & `tools/Setup-FastResume.bat`<br/>6. `tools/gu_boot_logs.py`, `tools/gu_idle_guard.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tools/quick_check.py`, `src/win/` (`S3-ARMED` telemetry, trilingual UI, `--reapply-pl` & `-lgc` Clock Cap)<br/>7. `DOCUMENTATION.md` & `docs/OPERATIONS_AND_PERSISTENCE.md` | `tests/test_s3_resume.c`<br/>`tests/test_s3_non_identity.c`<br/>`tests/test_dxe_main.c`<br/>`tests/test_clock_cap.py`<br/>`cargo test --locked` (`src/win`)<br/>`python tools/quick_check.py --no-pause` |
| **Silicon detection for already-unlocked GPUs (`already_unlocked`)** | 1. `src/port.h` (`already_unlocked` in `GU_PLATFORM`)<br/>2. `src/profile.h` & `src/profile.c` (`GuIsUnlocked()`, `Registers()`, `GuPrepare()` handover)<br/>3. `src/multi_gpu.c` (`GuUnlockAllGpus` bypass of redundant transactions & S3 registration)<br/>4. `src/app.c` (`RunUnlock` status monitor, `RunFailure` freeze protection via Windows boot)<br/>5. `src/boot_io.c` (live silicon status banner in menu)<br/>6. `DOCUMENTATION.md` (Section 11)<br/>7. `tests/test_already_unlocked.c` | `tests/test_already_unlocked.c` (MSVC Host Test Suite) |
| **Multi-GPU / Headless / Framebuffer logic** | 1. `src/unlock_release.c` (`GuUnlockPrepareNextGpu`, GOP rotation)<br/>2. `src/gpu_discovery.c` (sequential loop & logging)<br/>3. `src/multi_gpu.c` / `src/multi_gpu.h`<br/>4. `tests/test_multi_gpu_second_preflight.c`<br/>5. `docs/DETAILS*.md` & `DOCUMENTATION.md` (Headless & Multi-GPU section) | `tests/test_multi_gpu_second_preflight.c` (MSVC Host Test Suite) |
| **New supported GPUs / PCI Device IDs** | 1. `src/gpu_device_ids.h` (`GU_ADA_DEVICE_IDS`, `GU_AMPERE_DEVICE_IDS`, `GU_TURING_DEVICE_IDS`)<br/>2. `tools/Deploy-UsbCommon.ps1` & `tools/Setup-AdaUnlock.ps1` (read header automatically)<br/>3. `src/win/build.rs` (generates Rust lookup table from `src/gpu_device_ids.h` -> rebuild `bin/gpu-unlock.exe`)<br/>4. `tests/test_turing_local.c` / `tests/test_gpu_inventory.c`<br/>5. `docs/DETAILS*.md` (PCI ID and community tables)<br/>6. `docs/index.html` (`CARDS`) & `docs/technical.html` (`PCI_IDS`, `BENCHMARKS`) | `tests/test_gpu_inventory.c`<br/>`tests/test_turing_local.c`<br/>`src/Build-Gpu-Unlock-Cli.ps1` |
| **Documentation & UI localization updates (`README`, `DOCUMENTATION`, `CHANGELOG`, i18n)** | 1. `README.md`, `docs/README.zh-CN.md`, `docs/README.de.md` (short, for new users), `docs/DETAILS*.md` (measurements and technical notes), `DOCUMENTATION.md`, `CHANGELOG.md`<br/>2. `bin/README.md`, `bin/DOCUMENTATION.md`, `bin/CHANGELOG.md` (copies must always remain bit-identical!)<br/>3. `tools/dashboard_i18n.py` & `tools/Deploy-UsbCommon.ps1` (`Get-GuUsbToolFiles`)<br/>4. `Universal_GPU_Unlock_v<VERSION>.zip` (contains all synchronized files) | SHA-256 / Diff against `bin/*`<br/>`python -m unittest tests.test_clock_cap -v` |

---

## 3. Standard Checklist Before Every Release / Push

- [ ] **1. Single Source of Truth:** Are `src/version.h` and `bin/version.h` up to date & synchronized?
- [ ] **2. Binaries:** Are `bin/BOOTX64.EFI` and `bin/AdaUnlockDxe.efi` compiled with the current version and Authenticode-signed, and is `bin/gpu-unlock.exe` rebuilt via `src/Build-Gpu-Unlock-Cli.ps1`?
- [ ] **3. Toolchain in Sync:**
  - Are Launcher & Setup (`Setup.bat`, `tools/Setup-AdaUnlock.ps1`, `tools/Update-USB.bat`, `tools/Create-Unlock-Partition.bat`), native CLI (`src/win/` -> `bin/gpu-unlock.exe`), and Cockpit (`Launch-Dashboard.bat`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tools/gu_system_info.py`) on the same revision and registered in `Get-GuDeploymentFiles` / `Get-GuUsbToolFiles`?
- [ ] **4. Test Suite:** Do all 15 MSVC host test suites (`tests/Run-MsvcHostTests.ps1`), Rust tests (`cargo test --locked`), Python tests (`python -m unittest tests.test_clock_cap -v`), and Windows host checks (`tests/Run-WindowsHostTests.ps1`) pass? Does `python tests/check_docs.py` report 0 problems?
- [ ] **5. Doc Copies:** Are `bin/README.md`, `bin/DOCUMENTATION.md`, and `bin/CHANGELOG.md` bit-identical to their root counterparts?
- [ ] **6. Release Package:** Was the all-in-one archive `Universal_GPU_Unlock_v<VERSION>.zip` packaged cleanly from `HEAD` via `src/Build-Release-Zip.ps1` (`git archive` + `.gitattributes` `export-ignore`, excluding `.github/`, `.gitignore`, `.gitattributes`, `REDDIT_POST.md`, `HANDOFF.md`, `scratch/`, `*.obj`)?
- [ ] **7. Privacy & Security:** No local usernames, local paths, or private details in commit messages or files?
- [ ] **8. Git Rules:** No auto-closing keywords (`fixes #X`), only non-closing references (`refs #X`)?
- [ ] **9. Issue Closing Standard Reply:** Always confirm issues explicitly with the user before closing, and include the standard `> [!TIP]` closing block asking for **unlocked GPU screenshots** (`Check-GPU-Unlock.bat` / `Launch-Dashboard.bat` results, plus before/after or post-S3 benchmarks) alongside the **[Ko-fi support link](https://ko-fi.com/brightraider)** (strict first-person singular `"I"`/`"me"`/`"my"`, never `"we"`/`"us"`/`"our"`).
- [ ] **10. GitHub Release Notes Style:** Keep the top section user-friendly and plain-language (`What's New` + `Quick Upgrade / Setup`, avoiding internal code/register jargon), and place deep technical details, verification outputs, and `SHA-256` checksums inside a collapsible `<details><summary><b>Technical Notes, Verification &amp; SHA-256 Checksums (Click to expand)</b></summary>` block at the bottom (see Section 5). Never use `--clobber` or overwrite assets on already published releases.

---

## 4. Standard GitHub Issue Closing Block

```markdown
---
> [!TIP]
> **A little favor to support the project:**
> If you have a moment back in Windows, please feel free to share a quick **screenshot of your unlocked GPU results** (`Check-GPU-Unlock.bat` or the `Launch-Dashboard.bat` Cockpit, including before/after or post-S3 wake benchmarks) right here or in Discussions! Real unlocked screenshots help showcase verified setups and help other users on similar hardware. 🚀
>
> And if you'd like to support the ongoing firmware research, development, and hardware testing behind this project, you can always [buy me a coffee on Ko-fi](https://ko-fi.com/brightraider). ☕

Cheers,
**BrightRaider**
```

---

## 5. Standard GitHub Release Notes Template

````markdown
<div align="center">

# Universal GPU Unlock `vX.Y.Z`

Short plain-language highlights separated by ·

</div>

---

1–2 plain sentences summarizing what this release improves for end users.

*(0 permanent VBIOS writes · 0% gaming difference · Official signed NVIDIA drivers & Secure Boot compatible)*

---

## What's New in `vX.Y.Z`

### 1. User-Facing Highlight
- Plain-language explanation without register/struct/internal symbol jargon.

---

## Quick Upgrade / Setup

1. Download **`Universal_GPU_Unlock_vX.Y.Z.zip`**, extract cleanly, and run **`Setup.bat`**.
2. Stickless `[I]` upgrade note (if applicable).
3. Verify in Windows (`Launch-Dashboard.bat` / `Check-GPU-Unlock.bat`).

---

<details>
<summary><b>Technical Notes, Verification &amp; SHA-256 Checksums (Click to expand)</b></summary>

### Technical Changelog
- Module/symbol-level changes, device IDs, and issue refs (`refs #X`).

### Verification Scope
- Exact local and CI test counts and commands.

### SHA-256 Checksums
```text
Universal_GPU_Unlock_vX.Y.Z.zip : ...
bin/BOOTX64.EFI                 : ...
bin/AdaUnlockDxe.efi            : ...
bin/gpu-unlock.exe              : ...
```

</details>
````
