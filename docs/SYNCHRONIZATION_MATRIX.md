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
        COCKPIT["tools/gpu_dashboard.py<br/>tools/dashboard_i18n.py<br/>tools/gu_system_info.py<br/>tools/quick_check.py"]
    end

    subgraph GUI["Universal Control Center (WPF GUI)"]
        UCC_XAML["tools/Universal-Control-Center.xaml<br/>(WPF UI & Tabs 1-7)"]
        UCC_PS["tools/Universal-Control-Center.ps1<br/>(Control Wiring & Logs)"]
        UCC_DET["tools/Universal-Control-Center-Detection.ps1<br/>(Get-PreflightChecks & ESP)"]
        UCC_DEP["tools/Universal-Control-Center-Deployment.ps1<br/>(GUI Deploy Engine)"]
    end

    subgraph TESTS["Test Harness (MSVC)"]
        TEST_RUN["tests/Run-MsvcHostTests.ps1<br/>(12 Host Test Suites)"]
    end

    subgraph DOCS["Documentation & Release"]
        README["README.md / docs/README.*.md<br/>bin/README.md"]
        DOC["DOCUMENTATION.md"]
        BIN_DOC["bin/DOCUMENTATION.md"]
        CHANGELOG["CHANGELOG.md / bin/CHANGELOG.md"]
        ZIP["Universal_GPU_Unlock_vX.X.X.zip<br/>(Unified Release Package)"]
    end

    VH --> APP & NVRAM & DEP_COMM & UCC_PS & README & CHANGELOG & ZIP
    DEV --> DEP_COMM & SETUP_PS & UCC_DET & TESTS
    NVRAM & APP --> BIN_BOOT & BIN_DXE
    REL & S3 --> BIN_BOOT & BIN_DXE
    DEP_COMM --> SETUP_PS & UCC_DEP & COCKPIT
    UCC_DET --> UCC_PS
    UCC_XAML --> UCC_PS
    BIN_BOOT & BIN_DXE --> ZIP
    DOC --> BIN_DOC & ZIP
    README & CHANGELOG --> ZIP
```

---

## 2. Detailed Synchronization Matrix

| When the following changes ... | ... these files must be updated & synchronized | Check / Verification Step |
| :--- | :--- | :--- |
| **UEFI Boot Menu, i18n & Pre-Menu CSM Probe** | 1. `src/gop_menu.h` & `src/uefi_lang.h` (`8x16` ASCII/DE umlauts + GNU Unifont `16x16` CJK, `2x–3x` scrolling `GuGopCon`)<br/>2. `src/boot_io.c` / `src/boot_io.h` / `src/app.c` (`[L]` language toggle, `EFI\BOOT\lang.cfg`, `GuBootSetCsmStatus`, `GuBootSilence`/`Unsilence`)<br/>3. `src/unlock_release.c` / `src/unlock_release.h` (`GuProbePreMenuCsmStatus`)<br/>4. `tools/Deploy-UsbCommon.ps1`, `tools/dashboard_i18n.py`, `tools/gu_system_info.py` (`lang.cfg` preset sync)<br/>5. `bin/BOOTX64.EFI` & `bin/AdaUnlockDxe.efi`, `docs/images/uefi-*.png`, `DOCUMENTATION.md` (`13.55`) | `tests/Run-MsvcHostTests.ps1` (`test_boot_select.c`, `test_csm_handover.c`)<br/>`python -m unittest tests.test_clock_cap -v`<br/>`src/Build-Experimental-MSVC.ps1` |
| **Version number (e.g., bump from v2.0.0 to v2.0.1)** | 1. `src/version.h` & `bin/version.h` (`GU_VERSION_STRING`, `GU_VERSION_TAG`, etc.)<br/>2. `CHANGELOG.md` & `bin/CHANGELOG.md` (new version section with date; older history in `docs/CHANGELOG_ARCHIVE.md`)<br/>3. `README.md` & `bin/README.md` (badge & download link)<br/>4. `bin/BOOTX64.EFI` & `bin/AdaUnlockDxe.efi` (recompile & sign)<br/>5. `Universal_GPU_Unlock_v<VERSION>.zip` (repackage) | `Select-String -Path "bin\*.EFI" -Pattern "vX.X.X"`<br/>`powershell tests/Run-MsvcHostTests.ps1` |
| **ESP capacity, partitioning, or cold-boot persistence** | 1. `src/driver_nvram.c` (`OpenOrCreateDirRecursive`, `StageArchAssetsToVolume`, `CopyFileBetweenVolumes`, `EFI_VOLUME_FULL` handling)<br/>2. `src/app.c` (`RunInstall`, screen message)<br/>3. `tools/Setup-AdaUnlock.ps1` (pre-flight checks for BitLocker, Secure Boot, ESP size, S0ix)<br/>4. `tools/Universal-Control-Center-Detection.ps1` (`Get-SystemWindowsEspPartition`, `EspSize` check)<br/>5. `tools/Universal-Control-Center.xaml` (Tab 2 Pre-Flight Safety, Tab 3 Deployer, Tab 4 Internal ESP)<br/>6. `tools/Universal-Control-Center.ps1` (event handlers, deploy dialogs, status)<br/>7. `README.md`, `DOCUMENTATION.md`, `docs/OPERATIONS_AND_PERSISTENCE.md` & `bin/` copies | WPF XAML test (`XamlReader::Load`)<br/>`tests/test_driver_nvram.c`<br/>`tests/test_s3_resume.c` |
| **S3 Sleep Persistence (`[P]` / `[I]` mode & telemetry)** | 1. `src/s3_resume.c` / `src/s3_resume.h` / `src/s3_facs.c` / `src/s3_save.h`<br/>2. `src/port.h` / `src/port.c` / `src/vendor/unlock_610.c` (S3 Arena & IOMMU non-identity repack)<br/>3. `src/app.c` / `src/dxe_main.c` (`[P]` / `[I]` / `GuAcpiRefreshShadowChain`)<br/>4. `tools/Deploy-UsbCommon.ps1` (`hide_s3.cfg` handler & `Get-GuUsbToolFiles`)<br/>5. `tools/Toggle-Sleep-Button.bat` & `tools/Setup-FastResume.bat`<br/>6. `tools/gu_system_info.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tools/quick_check.py` (S3-ARMED telemetry, trilingual UI, `--reapply-pl` & `-lgc` Clock Cap)<br/>7. `tools/Universal-Control-Center.xaml` & `tools/Universal-Control-Center.ps1` (`ChkHideS3` checkbox)<br/>8. `DOCUMENTATION.md` & `docs/OPERATIONS_AND_PERSISTENCE.md` | `tests/test_s3_resume.c`<br/>`tests/test_s3_non_identity.c`<br/>`tests/test_dxe_main.c`<br/>`tests/test_clock_cap.py`<br/>`python tools/quick_check.py --no-pause` |
| **Silicon detection for already-unlocked GPUs (`already_unlocked`)** | 1. `src/port.h` (`already_unlocked` in `GU_PLATFORM`)<br/>2. `src/profile.h` & `src/profile.c` (`GuIsUnlocked()`, `Registers()`, `GuPrepare()` handover)<br/>3. `src/multi_gpu.c` (`GuUnlockAllGpus` bypass of redundant transactions & S3 registration)<br/>4. `src/app.c` (`RunUnlock` status monitor, `RunFailure` freeze protection via Windows boot)<br/>5. `src/boot_io.c` (live silicon status banner in menu)<br/>6. `DOCUMENTATION.md` (Section 11)<br/>7. `tests/test_already_unlocked.c` | `tests/test_already_unlocked.c` (MSVC Host Test Suite) |
| **Multi-GPU / Headless / Framebuffer logic** | 1. `src/unlock_release.c` (`GuUnlockPrepareNextGpu`, GOP rotation)<br/>2. `src/gpu_discovery.c` (sequential loop & logging)<br/>3. `src/multi_gpu.c` / `src/multi_gpu.h`<br/>4. `tests/test_multi_gpu_second_preflight.c`<br/>5. `README.md` & `DOCUMENTATION.md` (Headless & Multi-GPU section) | `tests/test_multi_gpu_second_preflight.c` (MSVC Host Test Suite) |
| **New supported GPUs / PCI Device IDs** | 1. `src/gpu_device_ids.h` (`GU_ADA_DEVICE_IDS`, `GU_AMPERE_DEVICE_IDS`, `GU_TURING_DEVICE_IDS`)<br/>2. `tools/Deploy-UsbCommon.ps1` (reads header automatically)<br/>3. `tools/Universal-Control-Center-Detection.ps1` (reads header automatically)<br/>4. `tools/Setup-AdaUnlock.ps1` (reads header automatically)<br/>5. `tests/test_turing_local.c` / `tests/test_gpu_inventory.c`<br/>6. `README.md` (Community Verified Hardware table) | `tests/test_gpu_inventory.c`<br/>`tests/test_turing_local.c` |
| **Documentation & UI localization updates (`README`, `DOCUMENTATION`, `CHANGELOG`, i18n)** | 1. `README.md`, `docs/README.zh-CN.md`, `docs/README.de.md`, `DOCUMENTATION.md`, `CHANGELOG.md`<br/>2. `bin/README.md`, `bin/DOCUMENTATION.md`, `bin/CHANGELOG.md` (copies must always remain bit-identical!)<br/>3. `tools/dashboard_i18n.py` & `tools/Deploy-UsbCommon.ps1` (`Get-GuUsbToolFiles`)<br/>4. `Universal_GPU_Unlock_v<VERSION>.zip` (contains all synchronized files) | SHA-256 / Diff against `bin/*`<br/>`python -m unittest tests.test_clock_cap -v` |

---

## 3. Standard Checklist Before Every Release / Push

- [ ] **1. Single Source of Truth:** Are `src/version.h` and `bin/version.h` up to date & synchronized?
- [ ] **2. EFI Binaries:** Are `bin/BOOTX64.EFI` and `bin/AdaUnlockDxe.efi` compiled with the current version and Authenticode-signed?
- [ ] **3. Toolchain in Sync:**
  - Are Launcher & Setup (`Setup.bat`, `tools/Setup-AdaUnlock.ps1`, `tools/Update-USB.bat`, `tools/Create-Unlock-Partition.bat`), WPF GUI (`tools/Universal-Control-Center.ps1` / `.xaml` / `.Detection.ps1`), and Cockpit (`Launch-Dashboard.bat`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tools/gu_system_info.py`) on the same revision and registered in `Get-GuUsbToolFiles`?
- [ ] **4. Test Suite:** Do all 12 MSVC host test suites pass (`powershell -ExecutionPolicy Bypass -File tests/Run-MsvcHostTests.ps1`)?
- [ ] **5. GUI & Python Validation:** Does the GUI XAML load cleanly (`[System.Windows.Markup.XamlReader]::Load`) and do `py_compile` + telemetry smoke checks pass?
- [ ] **6. Doc Copies:** Are `bin/README.md`, `bin/DOCUMENTATION.md`, and `bin/CHANGELOG.md` bit-identical to their root counterparts?
- [ ] **7. Release Package:** Was the all-in-one archive `Universal_GPU_Unlock_v<VERSION>.zip` packaged cleanly from `HEAD` via `src/Build-Release-Zip.ps1` (`git archive` + `.gitattributes` `export-ignore`, excluding `.github/`, `.gitignore`, `.gitattributes`, `REDDIT_POST.md`, `scratch/`, `*.obj`)?
- [ ] **8. Privacy & Security:** No local usernames, local paths, or private details in commit messages or files?
- [ ] **9. Git Rules:** No auto-closing keywords (`fixes #X`), only non-closing references (`refs #X`)?
- [ ] **10. Issue Closing Standard Reply:** Always confirm issues explicitly with the user before closing, and include the standard `> [!TIP]` closing block asking for **unlocked GPU screenshots** (`Check-GPU-Unlock.bat` / `Launch-Dashboard.bat` results, plus before/after or post-S3 benchmarks) alongside the **[Ko-fi support link](https://ko-fi.com/brightraider)** (strict first-person singular `"I"`/`"me"`/`"my"`, never `"we"`/`"us"`/`"our"`).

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
