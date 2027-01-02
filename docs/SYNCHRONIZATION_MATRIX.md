# Synchronization Matrix & Component Dependencies
**Universal GPU Unlock (One-Click UEFI Tool)**

This document serves as the central reference and checklist for all development, testing, and release steps. It defines which components are interconnected so that every change keeps dependent modules, GUIs, tests, and documentation in sync.

Update the affected documentation in the same change as the behavior. Keep the three README and DETAILS languages, both web pages, the Windows guide and changelog consistent. Keep reported measurements tied to the version that produced them. Distinguish an improved diagnostic from a confirmed fix.


---

## 1. Component Overview & Dependency Graph

Release images are built under `src/build` and `src/build_dxe`. The maintained `bin` images are replaced only after signing with the existing release key. Sign and verify both EFI images, then create the versioned release ZIP from the matching commit.

```mermaid
flowchart TD
    subgraph SOT["Single Sources of Truth"]
        VH["src/version.h<br/>(Firmware version)"]
        CW["src/win/Cargo.toml<br/>(Windows release)"]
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

    subgraph CLI["Dashboard and checks (Python)"]
        COCKPIT["tools/gpu_dashboard.py<br/>tools/dashboard_i18n.py<br/>tools/gu_*.py<br/>tools/quick_check.py"]
    end

    subgraph WIN_CORE["Native Windows Programs (Rust / Win32 / NVML)"]
        RUST_WIN["src/win/src/ (lib.rs with preflight.rs, disks.rs, install.rs, internal_boot.rs, older.rs, logs.rs, tweak.rs, verify.rs, gpu_speed.rs, spirv.rs, win32.rs, nvml.rs, topology.rs)<br/>src/win/build.rs"]
        RUST_APP["src/win/src/app/ (app.rs, view.rs, texts.rs, plan.rs, pc.rs, jobs.rs, report.rs, release.rs, draw.rs, window.rs, disk.ps1)"]
        BIN_APP["Universal-GPU-Unlock.exe<br/>(the only file to open: setup, USB stick, switches, speed, log, report, removal)"]
        BIN_WIN["bin/gpu-unlock.exe<br/>(preflight, status, telemetry, power, speed, verify, logs, topology, install, uninstall, tweak)"]
    end

    subgraph TESTS["Test Harness (MSVC / Cargo / Python)"]
        TEST_RUN["tests/Run-MsvcHostTests.ps1<br/>tests/Run-WindowsHostTests.ps1<br/>tests/test_clock_cap.py<br/>tests/check_docs.py"]
    end

    subgraph DOCS["Documentation & Release"]
        README["README.md / docs/README.*.md"]
        DOC["DOCUMENTATION.md"]
        CHANGELOG["CHANGELOG.md"]
        ZIP["Universal_GPU_Unlock_vX.X.X.zip<br/>(Unified Release Package + bin/*.md)"]
    end

    VH --> APP & NVRAM & RUST_WIN
    CW --> RUST_WIN & README & CHANGELOG & ZIP
    DEV --> RUST_WIN & TESTS
    NVRAM & APP --> BIN_BOOT & BIN_DXE
    REL & S3 --> BIN_BOOT & BIN_DXE
    RUST_WIN --> BIN_WIN & RUST_APP
    RUST_APP --> BIN_APP
    BIN_APP --> COCKPIT
    BIN_BOOT & BIN_DXE & BIN_WIN & BIN_APP --> ZIP
    DOC & README & CHANGELOG --> ZIP
```

---

## 2. Detailed Synchronization Matrix

| When the following changes ... | ... these files must be updated & synchronized | Check / Verification Step |
| :--- | :--- | :--- |
| **UEFI Boot Menu, i18n & Pre-Menu CSM Probe** | 1. `src/gop_menu.h` & `src/uefi_lang.h` (`8x16` ASCII/DE umlauts + GNU Unifont `16x16` CJK, `2x–3x` scrolling `GuGopCon`)<br/>2. `src/boot_io.c` / `src/boot_io.h` / `src/app.c` (`[L]` language toggle, `EFI\BOOT\lang.cfg`, `GuBootSetCsmStatus`, `GuBootSilence`/`Unsilence`)<br/>3. `src/unlock_release.c` / `src/unlock_release.h` (`GuProbePreMenuCsmStatus`)<br/>4. `src/win/src/install.rs`, `tools/dashboard_i18n.py`, `tools/gu_boot_logs.py` (`lang.cfg` preset sync)<br/>5. `bin/BOOTX64.EFI` & `bin/AdaUnlockDxe.efi`, `docs/images/uefi-*.png`, `DOCUMENTATION.md` (`13.55`) | `tests/Run-MsvcHostTests.ps1` (`test_boot_select.c`, `test_csm_handover.c`)<br/>`python -m unittest tests.test_clock_cap -v`<br/>`src/Build-Experimental-MSVC.ps1` |
| **New Python module in `tools/`** | 1. `src/win/src/install.rs` (`TOOL_FILES`)<br/>2. `bin/gpu-unlock.exe` and `Universal-GPU-Unlock.exe` (rebuild) | `python -m unittest tests.test_clock_cap` (`test_every_python_tool_is_deployed_to_usb`) |
| **Error numbers (`E01`–`E22`)** | 1. Where the number is shown: `src/uefi_lang.h` (`GU_HELP`), `src/win/src/logs.rs` (`error_number()`), `src/win/src/app/app.rs` and `jobs.rs`, `tools/quick_check.py`<br/>2. `docs/index.html` (`errors` lists in EN, DE and ZH, same order; `err_no` names the highest number)<br/>3. EFI files, `bin/gpu-unlock.exe` and `Universal-GPU-Unlock.exe` (rebuild if their number changed) | `python tests/check_docs.py` |
| **Pages, buttons and texts of `Universal-GPU-Unlock.exe`** | 1. `src/win/src/app/plan.rs` (what is offered), `app.rs` (clicks), `view.rs` (what stands on a page), `texts.rs` (EN, DE and ZH in one line)<br/>2. Button names are quoted in `README*.md`, `docs/DETAILS*.md`, `docs/index.html` (steps and `errors`), `docs/technical.html` and the bug report form<br/>3. `docs/images/program.png`, `program-de.png`, `program-zh.png` (page `01_start` of the picture test: `cargo test --bin Universal-GPU-Unlock -- --include-ignored pictures` with `GU_PICTURES` set to a folder; the height is also in `docs/index.html`), `unlocked*.png` (upper part of page `02b_gemessen`), `first-start*.png` (last screen of the first start) and `uefi-boot-menu*.png`. All four stand in the fold-out preview of `README*.md` | `cargo test --locked` |
| **BIOS ways for each mainboard** | 1. `src/win/src/app/plan.rs` (`Board::way()`, `key_menu()`)<br/>2. `docs/index.html` (`WAYS`) | `cargo test --locked` |
| **Files for the card (loading, checksums, copying)** | 1. `src/boot_io.c` (`ReadAsset()`, `GuBootLoadAssets()`)<br/>2. `src/win/src/install.rs` (`copy_and_read_back()`, `usb_changes()`) | `tests/Run-MsvcHostTests.ps1` (`test_asset_load`)<br/>`cargo test --locked` |
| **Older versions (`older/`)** | 1. `src/win/src/older.rs` (list, checksums, which one may go on the PC)<br/>2. `older/<version>/` with `BOOTX64.EFI` and `AdaUnlockDxe.efi`, unchanged from that release<br/>3. Text `OlderNote` in `texts.rs`, `docs/DETAILS*.md`, `docs/OPERATIONS_AND_PERSISTENCE.md` | `cargo test --locked` |
| **Text of the log that the program reads** | 1. `src/boot_io.c` (`Setup from Windows: stopped, ...`), first line and `DevID` in `src/`<br/>2. `src/win/src/logs.rs` (`log_version()`, `log_cards()`, `csm_stopped`) and `tools/gu_boot_logs.py` | `cargo test --locked` |
| **Partitions and USB sticks (`src/win/src/app/disk.ps1`)** | 1. `src/win/src/app/jobs.rs` (`disk()`, `disk_values()`)<br/>2. `src/win/src/disks.rs` (which stick may be used)<br/>3. ASCII only, because the script reaches PowerShell through stdin | `tests/Run-WindowsHostTests.ps1` (stand-ins only, never a real drive) |
| **One-time installation (`AUTOINST.FLG`)** | 1. `src/boot_io.c` (`GU_AUTO_INSTALL_FLAG`, `GuTakeAutoInstall`)<br/>2. `src/win/src/internal_boot.rs` (`AUTO_INSTALL_FLAG`) and `src/win/src/install.rs` (removal)<br/>3. Both EFI files and `bin/gpu-unlock.exe` (rebuild) | `tests/Run-MsvcHostTests.ps1`<br/>`cargo test --locked` |
| **Built-in speed test (`speed`, `verify --builtin`)** | 1. `src/win/src/verify.rs` (`speed_text`) and `tools/gpu_dashboard.py` (`display_builtin_speed`): TFLOPS only from `matmul_tflops`, never from `tensor_tflops`<br/>2. `tools/gu_benchmark.py` (`benchmark_gemm`): same matrix size as `SIZE` in `src/win/src/spirv.rs`<br/>3. `tools/dashboard_i18n.py` (`speed_*`, `baseline_*`)<br/>4. `bin/gpu-unlock.exe` (rebuild) | `cargo test --locked`<br/>`python -m unittest tests.test_clock_cap` |
| **Files on the `GPU_UNLOCK` partition** | 1. `src/win/src/internal_boot.rs` (`internal_manifest`)<br/>2. `src/win/src/install.rs` (`collect_internal_uninstall_paths`)<br/>3. `src/win/src/app/disk.ps1` (`Get-GuForeignEntries`; an unknown name keeps the partition) | `tests/Run-WindowsHostTests.ps1` |
| **Release ZIP and updater** | Keep the EXE, ZIP and `.zip.sha256` together for offline use. The 3.0.4 client expects the exact ZIP name, an unprefixed archive and the matching firmware tag in the archived `src/version.h`. | `python tests/check_legacy_update.py PATH_TO_ZIP` and `Universal-GPU-Unlock.exe --check-package` |
| **New C source file for `BOOTX64.EFI` / `AdaUnlockDxe.efi`** | 1. `src/Build-EfiCommon.ps1` (`$GuEfiSharedSources`, used by both images)<br/>2. `tests/Run-MsvcHostTests.ps1` (only if a host test links the file) | Run `src\Build-Experimental-MSVC.ps1` and `src\Build-Dxe-Driver.ps1`. |
| **Windows release** | Update `src/win/Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `DOCUMENTATION.md`, the Windows guide and `docs/index.html`. Build both programs with `src/Build-Gpu-Unlock-Cli.ps1`. Build and sign the matching EFI pair. | `python tests/check_docs.py` and `src/Build-Release-Zip.ps1 -WorkingTree` for a local package |
| **Laptop power and boot diagnostics** | Keep the native app, CLI, Dashboard, README and DETAILS translations, troubleshooting pages and operational notes consistent. | Check partial protection after plan changes, E11/E12 and ambiguous CSM reports. |
| **Hardware reports** | Update the seven results tables. Keep `docs/hardware.json` and the generated card data on the project page in sync. | `python tests/check_device_id_sync.py --write` followed by the same command without `--write` |
| **ESP capacity, partitioning, or cold-boot persistence** | 1. `src/driver_nvram.c` (`OpenOrCreateDirRecursive`, `StageArchAssetsToVolume`, `CopyFileBetweenVolumes`, `EFI_VOLUME_FULL` handling)<br/>2. `src/app.c` (`RunInstall`, screen message)<br/>3. `src/win/src/preflight.rs` (BitLocker, Secure Boot, ESP size, S0ix) & `src/win/src/app/disk.ps1` (hidden FAT32 partition)<br/>4. `src/win/src/logs.rs` (`logs export --include-esp`)<br/>5. `README.md`, `DOCUMENTATION.md`, `docs/OPERATIONS_AND_PERSISTENCE.md` & `bin/` copies | `tests/Run-WindowsHostTests.ps1`<br/>`tests/test_driver_nvram.c`<br/>`tests/test_s3_resume.c` |
| **S3 Sleep Persistence (`[P]` / `[I]` mode & telemetry)** | 1. `src/s3_resume.c` / `src/s3_resume.h` / `src/s3_facs.c` / `src/s3_save.h`<br/>2. `src/port.h` / `src/port.c` / `src/vendor/unlock_610.c` (S3 Arena & IOMMU non-identity repack)<br/>3. `src/app.c` / `src/dxe_main.c` (`[P]` / `[I]` / `GuAcpiRefreshShadowChain`)<br/>4. `src/win/src/install.rs` (`hide_s3.cfg`, `TOOL_FILES`)<br/>5. Switches in `src/win/src/app/` (`plan.rs`, `pc.rs`, `jobs.rs`)<br/>6. `tools/gu_boot_logs.py`, `tools/gu_idle_guard.py`, `tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tools/quick_check.py`, `src/win/` (`S3-ARMED` telemetry, trilingual UI, `--reapply-pl` & `-lgc` Clock Cap)<br/>7. `DOCUMENTATION.md` & `docs/OPERATIONS_AND_PERSISTENCE.md` | `tests/test_s3_resume.c`<br/>`tests/test_s3_non_identity.c`<br/>`tests/test_dxe_main.c`<br/>`tests/test_clock_cap.py`<br/>`cargo test --locked` (`src/win`)<br/>`python tools/quick_check.py --no-pause` |
| **Silicon detection for already-unlocked GPUs (`already_unlocked`)** | 1. `src/port.h` (`already_unlocked` in `GU_PLATFORM`)<br/>2. `src/profile.h` & `src/profile.c` (`GuIsUnlocked()`, `Registers()`, `GuPrepare()` handover)<br/>3. `src/multi_gpu.c` (`GuUnlockAllGpus` bypass of redundant transactions & S3 registration)<br/>4. `src/app.c` (`RunUnlock` status monitor, `RunFailure` freeze protection via Windows boot)<br/>5. `src/boot_io.c` (live silicon status banner in menu)<br/>6. `DOCUMENTATION.md` (Section 11)<br/>7. `tests/test_already_unlocked.c` | `tests/test_already_unlocked.c` (MSVC Host Test Suite) |
| **Multi-GPU / Headless / Framebuffer logic** | 1. `src/unlock_release.c` (`GuUnlockPrepareNextGpu`, `GuDisplayGpuFirst`, `NoScreenAnywhere`)<br/>2. `src/gpu_discovery.c` (sequential loop & logging)<br/>3. `src/multi_gpu.c` / `src/multi_gpu.h` (options, set in `src/app.c` and `src/dxe_main.c`)<br/>4. `tests/test_multi_gpu_second_preflight.c`<br/>5. `docs/DETAILS*.md` & `DOCUMENTATION.md` (Headless & Multi-GPU section) | `tests/test_multi_gpu_second_preflight.c` (MSVC Host Test Suite) |
| **New supported GPUs / PCI Device IDs** | 1. `src/gpu_device_ids.h` (`GU_ADA_DEVICE_IDS`, `GU_AMPERE_DEVICE_IDS`, `GU_TURING_DEVICE_IDS`)<br/>2. `src/win/build.rs` (generates Rust lookup table from `src/gpu_device_ids.h` -> rebuild `bin/gpu-unlock.exe` and `Universal-GPU-Unlock.exe`)<br/>3. `tests/test_turing_local.c` / `tests/test_gpu_inventory.c`<br/>5. `docs/DETAILS*.md` (PCI ID and community tables)<br/>6. `docs/index.html` (`CARDS`) & `docs/technical.html` (`PCI_IDS`, `BENCHMARKS`) | `tests/test_gpu_inventory.c`<br/>`tests/test_turing_local.c`<br/>`src/Build-Gpu-Unlock-Cli.ps1` |
| **Documentation & UI localization updates (`README`, `DOCUMENTATION`, `CHANGELOG`, i18n)** | 1. `README.md`, `docs/README.zh-CN.md`, `docs/README.de.md` (short, for new users), `docs/DETAILS*.md` (measurements and technical notes), `DOCUMENTATION.md`, `CHANGELOG.md`<br/>2. `bin/README.md`, `bin/DOCUMENTATION.md`, `bin/CHANGELOG.md` are gitignored and auto-synced into `bin/` and the release ZIP by `src/Build-Release-Zip.ps1`<br/>3. `tools/dashboard_i18n.py` and `src/win/src/app/texts.rs`<br/>4. `Universal_GPU_Unlock_v<VERSION>.zip` (contains all synchronized files) | `python tests/check_docs.py`<br/>`python -m unittest tests.test_clock_cap -v` |

---

## 3. Standard Checklist Before Every Release / Push

- [ ] **1. Versions.** Do the Windows programs match `src/win/Cargo.toml` and the signed boot files match `bin/version.h`? In the repository, both firmware headers are identical. Both headers in the ZIP must match the release tag.
- [ ] **2. Binaries.** Verify that both EFI files carry the project signature and release version. Rebuild both Windows programs with the project script.
- [ ] **3. Toolchain in Sync:**
  - Are both native programs (`src/win/` -> `Universal-GPU-Unlock.exe` and `bin/gpu-unlock.exe`) and the Dashboard (`tools/gpu_dashboard.py`, `tools/dashboard_i18n.py`, `tools/gu_system_info.py`) on the same revision, and are all tools listed in `TOOL_FILES`?
- [ ] **4. Tests.** Run the relevant Rust, Python and Windows host tests, `python tests/check_device_id_sync.py` and `python tests/check_docs.py`. Check the update path using the packaged ZIP.
- [ ] **5. Document copies.** The packer refreshes `bin/README.md`, `bin/DOCUMENTATION.md` and `bin/CHANGELOG.md` from the repository root and checks the corresponding archive entries. Run `python tests/check_docs.py --check-bin` to verify local copies.
- [ ] **6. Release Package:** Was the all-in-one archive `Universal_GPU_Unlock_v<VERSION>.zip` packaged cleanly from `HEAD` via `src/Build-Release-Zip.ps1` (`git archive` + `.gitattributes` `export-ignore`, excluding `.github/`, `.gitignore`, `.gitattributes`, `REDDIT_POST.md`, `HANDOFF.md`, `scratch/`, `*.obj`)? Is `Universal-GPU-Unlock.exe` from the same commit attached to the release as a second file? The README and the project page link to it.
- [ ] **7. Privacy & Security:** No local usernames, local paths, or private details in commit messages or files?
- [ ] **8. Git Rules:** No auto-closing keywords (`fixes #X`), only non-closing references (`refs #X`)?
- [ ] **9. Issue Closing Standard Reply:** Always confirm issues explicitly with the user before closing, and include the standard `> [!TIP]` closing block asking for **unlocked GPU screenshots** (speed test in the program or Dashboard, plus before/after or post-S3 benchmarks) alongside the **[Ko-fi support link](https://ko-fi.com/brightraider)** (strict first-person singular `"I"`/`"me"`/`"my"`, never `"we"`/`"us"`/`"our"`).
- [ ] **10. GitHub Release Notes Style:** Keep the top section user-friendly and plain-language (`What's New` + `Quick Upgrade / Setup`, avoiding internal code/register jargon), and place deep technical details, verification outputs, and `SHA-256` checksums inside a collapsible `<details><summary><b>Technical Notes, Verification &amp; SHA-256 Checksums (Click to expand)</b></summary>` block at the bottom (see Section 5). Never use `--clobber` or overwrite assets on already published releases.

---

## 4. Standard GitHub Issue Closing Block

```markdown
---
> [!TIP]
> **A little favor to support the project:**
> If you have a moment back in Windows, please feel free to share a quick **screenshot of your unlocked GPU results** (speed test in the program or the Dashboard, including before/after or post-S3 wake benchmarks) right here or in Discussions! Real unlocked screenshots help showcase verified setups and help other users on similar hardware. 🚀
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

1. Download **`Universal-GPU-Unlock.exe`**, open it and click the green button.
2. Stickless `[I]` upgrade note (if applicable).
3. Restart, open the program again and click **Test the speed**.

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
