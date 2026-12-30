# Turing S3 Sleep Persistence Investigation (`#58`)

This document tracks the full investigation into keeping the **Tensor-rate unlock (`SS0`/`SS1`)** working cleanly across **classic sleep mode (`ACPI S3` / `Suspend to RAM`)** on NVIDIA Turing (RTX 20) GPUs.

> **Status (`2026-12-30`):** Active research on branch `test/turing-s3` (USB-only pre-releases `v3.0.3-test.2` through `v3.0.3-test.7`). Regular `v3.0.3` remains **Latest** with Turing S3 persistence disabled until this is proven reliable across at least two Turing systems.

## Scope & Hard Rules

- **SS-rate-only scope:** Only `TU_FEAT_SS0` (`0x00409664`), `TU_FEAT_SS1` (`0x0040966C`), and `TU_FEAT_PLM` (`0x00409660`) are touched. I do **not** modify shader / TPC topology (`tpc_unlock` or disabled-TPC overrides).
- **Safe test isolation:** All test builds live on `test/turing-s3` as USB-only pre-releases (`BOOTX64.EFI` + `AdaUnlockDxe.efi`, guarded by `GU_TURING_S3_PROBE`). I never overwrite published release assets and never enable Turing S3 in regular `v3.0.x` releases until validated.
- **Stock Windows driver (`EnableGpuFirmware=1`):** Tested with standard Windows 11 and NVIDIA drivers (`621.40` / `32.0.16.2140` on the primary test rig).
- **Sleep terminology:** This work targets **classic sleep mode (`ACPI S3` / `Suspend to RAM`)**, not `Modern Standby (S0ix)` (many laptops omit the BIOS toggle for `S3`).

## Test System

- **Thread:** [Discussion #58](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58) (`@Solismuchengxue`)
- **Workstation:** `HP Z6 G4` (motherboard `81C6`, BIOS `P60 v03.00`, `Intel Xeon Platinum 8269C`, `64 GB RAM`, no iGPU)
- **GPUs:** `2 × GeForce RTX 2080 Ti 22 GB` (`TU102`, `10DE:1E07`, modded VRAM) at PCI `21:00.0` (display) and `2D:00.0` (headless), NVLink bridge installed (`25.781 GB/s`, `p2p: true`)
- **Baseline (`v3.0.1`, `[U]`, `#49`):** `73.67–80.45 TFLOPS` per card at `250 W` (cold/warm boots passed in both slot orders; note: `RUN0001` hung only when BIOS primary VGA boot device and the DisplayPort slot disagreed).

## Build History (`test/turing-s3`)

| Pre-release | Commit (`test/turing-s3`) | Added menu option(s) | Purpose |
| :--- | :--- | :--- | :--- |
| `v3.0.3-test.2` | `bc8f91cb` | `[P]` read-only probe | Read-only `ShadowFACS` wake telemetry probe (only reads GPU registers at wake, but still writes PCI config of the bridges and the GPU, see finding 4) + `[U]` control |
| `v3.0.3-test.3` | `7fb981bd` | `[1]`, `[2]` | `[1]` SEC2 reset only (`flrs=0`, keep unlock); `[2]` post-unlock PCIe FLR + SEC2 reset (back to stock) |
| `v3.0.3-test.4` | `4e4794f1` | `[3]`, `[4]` | `[3]` relock `TU_FEAT_PLM` (+ `WPR2_LO` if L0-writable), keep `SS0`/`SS1`; `[4]` revert `SS0`/`SS1` to `0` + relock `PLM`, no FLR |
| `v3.0.3-test.5` | `845482b4` | `[5]`, `[6]` | `[5]` `FWSEC-FRTS` only (skip `v67`, `SS0`/`SS1`, FLR); `[6]` read-only 820-register BAR0 diff (`cold`/`fwsec`/`v67`/`FLR`) + FLR |
| `v3.0.3-test.6` | `b54b920d` | `[7]` | Universal cold restore of `SW_SCRATCH[6]`, `GSP_FBIF`, `SEC2_FBIF` + `hold_sec2_reset()` (`flrs=0`, keep unlock, `ShadowFACS` OFF) |
| `v3.0.3-test.7` | `45307246` | `[8]` | Combines `[7]`'s cold restore with `test.2`'s read-only `ShadowFACS` wake telemetry probe (`register_s3 = TRUE`, `[1]`–`[7]` unchanged) |

*(Note: `v3.0.3-test.1` belongs to Issue `#82` on a separate branch, not `#58`.)*

## Complete S3 Test Matrix

All six `0x10E` crashes share the exact same bugcheck signature and all 10 symbolized stack frames:
- **Bugcheck:** `VIDEO_MEMORY_MANAGEMENT_INTERNAL (0x10E)`, `Arg1 = 0x17`, `Arg2 = 0xffffffffc00002b6`
- **Bucket / Hash:** `0x10e_17_dxgmms2!VIDMM_GLOBAL::RestoreFromPurge` / `{080c4a7e-6c7f-a390-e7c9-ccc78d5fe562}`
- **Checkpoint:** `Sleep Checkpoint 16` (`Kernel-Power 41`, `SleepInProgress = 4`)
- **Top frames:** `dxgmms2!VIDMM_GLOBAL::RestoreFromPurge+0x140` <- `dxgkrnl!ADAPTER_RENDER::RestoreFromPurgeSegments+0x2d` <- `dxgkrnl!DXGADAPTER::ReleaseCoreSync+0xf4` <- `dxgkrnl!DpiPowerArbiterThread+0x636`

| Build / Option | Log | Unlocked pre-sleep | Cold-reg restore | `ShadowFACS` | `flrs` | S3 Wake Result | Key Notes |
| :--- | :--- | :--- | :--- | :--- | ---: | :--- | :--- |
| Stock Windows | — | No | — | Off | — | **Resumed** | Stock control |
| `test.2` `[P]` | `RUN0004.TXT` | Yes | No | **On** (read-only probe) | `0` | **Hung (`0x10E`)** | Proved probe vs. non-probe wasn't the sole cause |
| `test.2` `[U]` | `RUN0005.TXT` | Yes | No | Off | `0` | **Hung (`0x10E`)** | Same 10-frame `0x10E` crash without `ShadowFACS` |
| `test.3` `[1]` | `RUN0006.TXT` | Yes | No (SEC2 reset only) | Off | `0` | **Hung (`0x10E`)** | Logged `nvlddmkm` Event `14` (`Variable String too Large`) + `KP 42/107` before `0x10E` |
| `test.3` `[2]` | `RUN0007.TXT` | Reverted by FLR | Full FLR reset | Off | `1` | **Resumed** | FLR reset `SS0=0`, `SS1=0`, `READOUT=0x400080`, `PLM=0xffffff8f`, `WPR2_LO=0x1ffffe00` |
| `test.4` `[3]` | `RUN0008.TXT` | Yes (`SS0/SS1` kept) | No (`PLM=0xffffffef`) | Off | `0` | **Hung (`0x10E`)** | `MMU_PLM=0xbadf5040`, `wpr2_l0_w=0`, `WPR2_LO=0x05789000` |
| `test.4` `[4]` | `RUN0009.TXT` | **No** (`SS0=0, SS1=0`) | No (`PLM=0xffffffef`) | Off | `0` | **Hung (`0x10E`)** | **Ruled out `SS0`/`SS1` themselves** as the cause of `0x10E` |
| `test.5` `[5]` | `RUN0011.TXT` | No (`FWSEC-FRTS` only) | No | Off | `0` | Code 43 pre-sleep | `WPR2_HI=0x057fee00` stayed set; recovered next normal boot |
| `test.5` `[6]` | `RUN0010.TXT` | Reverted by FLR | Read-only diff + FLR | Off | `1` | Control diff | Both GPUs had the **exact same 53 changed offsets out of 820** |
| `test.6` `[7]` | `RUN0012.TXT` | Yes (`SS0=8/8, SS1=8`) | **Yes** (`mode=7`) | **Off** | `0` | **Resumed** | First unlocked Turing S3 resume! Stock throughput after wake (expected, no wake re-unlock); `2D:00.0` logged `LKD_0x117_IMAGE_nvlddmkm.sys` (`{b6b0a2d8-ce7c-30b0-9856-626823269238}`) with auto `PF FLR` recovery; `21:00.0` had zero TDR |
| `test.7` `[8]` | `RUN0014.TXT` | Yes (`SS0=8/8, SS1=8`) | **Yes** (`mode=7`) | **On** (read-only probe) | `0` | **Hung (`0x10E`)** | Exact same 10-frame `0x10E` crash; pre-sleep bench at `250 W` (restored to `220 W` before sleep): `21:00.0` `65.51 FP16` (`11%`), `2D:00.0` `79.12 FP16` (`0%`) |
| `test.7` `[S]` | `RUN0015.TXT` | Stock | — | Off | — | Stock | Windows booted once before `[S]`; no `Prior Wake Telemetry` printed |

## Key Technical Discoveries

1. **The unlocked `SS0`/`SS1` selectors do NOT cause `0x10E`:** `RUN0009` (`[4]`) reverted `SS0=0`, `SS1=0`, and `READOUT=0x400080` to match the passing `[2]` run, yet still crashed with the exact same 10-frame `0x10E` stack.
2. **Exact BAR0 diff (`RUN0010` `[6]`):** Across 820 sampled BAR0 offsets, both RTX 2080 Ti cards showed the exact same 53 changed offsets between `cold`, `fwsec`, `v67`, and `FLR`. Notable diffs include `0x001418` (`SW_SCRATCH[6]`), `0x110608`/`0x110624` (`GSP_FBIF`), `0x840600/04/08/24` (`SEC2_FBIF`), `0x118218/1c` (`FRTS`), `0x1fa814/18/24` (`WPR_ALLOW`/`WPR2_LO`), `0x409650` (`TU_FEAT_PLM`), and `0x1100xx..0x110240` (GSP GFW state).
3. **Only 3 of the 7 restored registers in `mode=7` actually differed from `[1]`:** `SEC2_FBIF` (`0x840600/04/08/24`) was already `0x00000110` after `hold_sec2_reset()`. The 3 real changes were:
   - `0x001418` (`SW_SCRATCH[6]`): `0x12081800 -> 0x12081000`
   - `0x110608` (`GSP_FBIF` register): `0x00000110 -> 0x00000004`
   - `0x110624` (`GSP_FBIF` `CTL`): `0x00000110 -> 0x00000190`
4. **Why `test.7` (`[8]`) is NOT yet separated cleanly from `test.6` (`[7]`):**
   - `git diff b54b920d..45307246 -- src/` confirms the **only** behavioral difference between `[7]` and `[8]` is `choice == L'8'` setting `register_s3 = TRUE` (`ShadowFACS` + chained wake trampolines).
   - Even in Turing read-only probe mode, `src/s3_facs.c` lines `1004–1073` still write upstream bridge `Cmd(0x04)`/`Mem(0x20)`, GPU `BAR0(0x10)`, and GPU `Cmd(0x04)` (`or al, 0x06`) before executing `tu_reads[]`.
   - At the same time, `[7]` only has `n = 1` passing run (`RUN0012`), and `2D:00.0` experienced a `0x117` TDR with automatic `PF FLR` recovery during that wake — so non-deterministic survival vs. `ShadowFACS` interference must be separated before changing more code.
5. **Silent telemetry drop in `GuAcpiLogPriorTelemPages()` (`src/s3_facs.c:2711`):** It iterates `GuS3TelemetryPage`..`GuS3TelemetryPage3` (`EfiRuntimeServicesData`) and silently executes `continue;` both when the NVRAM variable is missing and when `GU_TELEM_UNLOCK_MAGIC` was cleared (for example by a forced hard reset). `RUN0015.TXT` therefore cannot distinguish whether the trampoline never fired or whether the page was wiped.
6. **Side observation (host parser bug queued for `v3.0.4`):** `src/win/src/logs.rs:618` contains `|| txt.contains("post-FLR SEC2 reset released")`, causing diagnostic logs without `TRANSACTION OK` (such as `RUN0010.TXT`, `mode=6`) to be misclassified as `UNLOCKED`.

## Next Steps (Decision Tree)

**Immediate step (no rebuild required, same `v3.0.3-test.7` USB stick):** Repeat **`[7]` once** with a short S3 cycle (requested in [`discussioncomment-20904101`](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20904101)).

- **If `[7]` resumes again (`2/2`):** `ShadowFACS` / the wake trampoline is provably breaking resume on `HP Z6 G4`. Next build (`v3.0.3-test.8`) will add explicit status logging in `GuAcpiLogPriorTelemPages()` and a truly zero-config-write trampoline probe (no bridge/BAR0/Cmd writes) to verify execution and capture wake state safely.
- **If `[7]` crashes with `0x10E`:** `RUN0012` was non-deterministic (likely rescued by `2D:00.0`'s `0x117` `PF FLR`). Skip `ShadowFACS` debugging for now and bisect the remaining residual registers logged under `[TURING-RESIDUAL]` in `mode=7` (`0x110098..0x110240`, `0x118218/1c`, `0x1fa814/18/24`, `0x840094/340/370`).
- **After reliable pre-wake survival is confirmed:** Implement and verify the Turing S3 wake re-unlock path (so post-wake TFLOPS stay unlocked instead of returning to stock), then confirm on at least a **second Turing rig** before considering enabling Turing S3 in a regular release.
