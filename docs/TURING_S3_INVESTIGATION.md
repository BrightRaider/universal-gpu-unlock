# Turing S3 Sleep Persistence Investigation (`#58`)

This document tracks the full investigation into keeping the **Tensor-rate unlock (`SS0`/`SS1`)** working cleanly across **classic sleep mode (`ACPI S3` / `Suspend to RAM`)** on NVIDIA Turing (RTX 20) GPUs.

> **Status (`2026-12-30`):** Active research on branch `test/turing-s3` (USB-only pre-releases `v3.0.3-test.2` through `v3.0.3-test.8`). Regular `v3.0.4` is now **Latest** with Turing S3 persistence disabled until this is proven reliable across at least two Turing systems.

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
| `v3.0.3-test.8` | `4fe53895` | `[9]`, `[0]` | `[9]` (`mode=8`): `[7]` + restore 5 GSP Falcon/GFW regs; `[0]` (`mode=9`): `[9]` + try restoring 5 FRTS/WPR2/MMU regs when `WPR2_HI` is inactive (`ShadowFACS` off on `[9]`/`[0]`, `[1]`–`[8]` unchanged) |

*(Note: `v3.0.3-test.1` belongs to Issue `#82` on a separate branch, not `#58`.)*

## Complete S3 Test Matrix

All **seven** `0x10E` crashes share the exact same bugcheck signature and all 10 symbolized stack frames:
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
| `test.7` `[7]` repeat | `RUN0016.TXT` | Yes (`SS0=8/8, SS1=8`) | **Yes** (`mode=7`) | **Off** | `0` | **Hung (`0x10E`)** | Identical 10-frame `0x10E` crash **without `ShadowFACS`** (`NOT_ARMED`, `shadow_facs=null`, `220 W`, no benchmarks, no `KP 42/107`, no `nvlddmkm 14/153`, no `0x117`). Byte-identical `[TURING-RESTORE]` + `[TURING-RESIDUAL]` lines vs. `RUN0012` and `RUN0014` (`42/42` lines) |

## Key Technical Discoveries

1. **The unlocked `SS0`/`SS1` selectors do NOT cause `0x10E`:** `RUN0009` (`[4]`) reverted `SS0=0`, `SS1=0`, and `READOUT=0x400080` to match the passing `[2]` run, yet still crashed with the exact same 10-frame `0x10E` stack.
2. **Exact BAR0 diff (`RUN0010` `[6]`):** Across 820 sampled BAR0 offsets, both RTX 2080 Ti cards showed the exact same 53 changed offsets between `cold`, `fwsec`, `v67`, and `FLR`. Notable diffs include `0x001418` (`SW_SCRATCH[6]`), `0x110608`/`0x110624` (`GSP_FBIF`), `0x840600/04/08/24` (`SEC2_FBIF`), `0x118218/1c` (`FRTS`), `0x1fa814/18/24` (`WPR_ALLOW`/`WPR2_LO`), `0x409650` (`TU_FEAT_PLM`), and `0x1100xx..0x110240` (GSP GFW state).
3. **Only 3 of the 7 restored registers in `mode=7` actually differed from `[1]`:** `SEC2_FBIF` (`0x840600/04/08/24`) was already `0x00000110` after `hold_sec2_reset()`. The 3 real changes were:
   - `0x001418` (`SW_SCRATCH[6]`): `0x12081800 -> 0x12081000`
   - `0x110608` (`GSP_FBIF` register): `0x00000110 -> 0x00000004`
   - `0x110624` (`GSP_FBIF` `CTL`): `0x00000110 -> 0x00000190`
4. **`ShadowFACS` cleared as sole cause (`RUN0016` `[7]` repeat, `2026-12-30`):**
   - `git diff b54b920d..45307246 -- src/` confirms the **only** behavioral difference between `[7]` and `[8]` is `choice == L'8'` setting `register_s3 = TRUE` (`ShadowFACS` + chained wake trampolines).
   - Repeating `[7]` on `v3.0.3-test.7` (`RUN0016.TXT`, `ShadowFACS` OFF, `shadow_facs=null`, `220 W`, no benchmarks) still produced the **exact same 7th matching 10-frame `0x10E` crash** (`Sleep Checkpoint 16`, zero `nvlddmkm 14/153` or `0x117` TDR). All 42 `[TURING-RESTORE]` and `[TURING-RESIDUAL]` lines match `RUN0012.TXT` and `RUN0014.TXT` identically.
   - Therefore `ShadowFACS` / the wake trampoline is **not** the sole cause of `0x10E` (though note `src/s3_facs.c` lines `1004–1073` still write upstream bridge `Cmd`/`Mem`, GPU `BAR0`, and GPU `Cmd` even in read-only probe mode, which should still be cleaned up when wake probing returns).
   - `RUN0012.TXT` (`test.6` `[7]`) remains the only unlocked run that reached desktop — and it had a `0x117` TDR with automatic `PF FLR` on `2D:00.0` (which cannot yet be proven to have rescued it, though it is consistent with the passing `[2]` FLR control).
5. **Narrowed delta vs. cold / passing `[2]` (`RUN0010` vs. `RUN0016`):** Out of the 14 `[TURING-RESIDUAL]` offsets logged in `mode=7`, 4 already match `cold`/`flr` (`0x1fa828=0x0`, `0x840094=0x0`, `0x840340=0x001c0004`, `0x840370=0x001c0004`). Only **10 offsets** still differ from `cold`/`flr` (identical on both GPUs):
   - **GSP Falcon / GFW (`5`):** `0x110098` (`0x80008eed -> 0x0`), `0x11010c` (`0x80 -> 0x1`), `0x110138` (`0x8000198e -> 0x0`), `0x110148` (`0x201f0000 -> 0x001f0000`), `0x110240` (`0x3002 -> 0x3000`)
   - **FRTS / WPR2 / MMU (`5`):** `0x118218` (`0x0 -> 0x0057fe00`), `0x11821c` (`0x201 -> 0x00020201`), `0x1fa814` (`0x08000000 -> 0x08000800`), `0x1fa818` (`0x08000000 -> 0x08000800`), `0x1fa824` (`WPR2_LO`: `0x1ffffe00 -> 0x05789000`)
6. **Silent telemetry drop in `GuAcpiLogPriorTelemPages()` (`src/s3_facs.c:2711`):** It iterates `GuS3TelemetryPage`..`GuS3TelemetryPage3` (`EfiRuntimeServicesData`) and silently executes `continue;` both when the NVRAM variable is missing and when `GU_TELEM_UNLOCK_MAGIC` was cleared (for example by a forced hard reset). `RUN0015.TXT` therefore cannot distinguish whether the trampoline never fired or whether the page was wiped.
7. **Side observation (fixed in `v3.0.4`):** `src/win/src/logs.rs:618` previously contained `|| txt.contains("post-FLR SEC2 reset released")`, causing diagnostic logs without `TRANSACTION OK` (such as `RUN0010.TXT`, `mode=6`) to be misclassified as `UNLOCKED`. Removed in `v3.0.4`.

## Next Steps (Decision Tree)

- **Resolved bisect (`RUN0016`, `2026-12-30`):** `[7]` crashed with the exact same `0x10E` without `ShadowFACS`, so skip `ShadowFACS` debugging for now and focus strictly on the **10 remaining non-cold residual registers** (plus any state outside the 820 sampled BAR0 offsets that only PCIe FLR clears).
- **Current test build (`v3.0.3-test.8`, `4fe53895`, live USB-only pre-release; [`discussioncomment-20907747`](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20907747)):**
  - Keeps `ShadowFACS` OFF on both new modes (`[1]`–`[8]` unchanged).
  - **`[9]` (`mode=8`):** `[7]` + restores the **5 GSP Falcon / GFW registers** (`0x110098`, `0x11010c`, `0x110138`, `0x110148`, `0x110240`) to cold values, and logs `MMU_PLM` (`0x1fa7c8`) + `WPR2_HI`.
  - **`[0]` (`mode=9`, run only if `[9]` still hits `0x10E`):** `[9]` + attempts cold restore on the **5 FRTS/WPR2/MMU registers** (`0x118218`, `0x11821c`, `0x1fa814`, `0x1fa818`, `0x1fa824`) when `WPR2_HI` is inactive, logging `before`/`after`/`match` to distinguish L0-writable vs. L3-locked registers in one boot.
- **After reliable pre-wake survival is confirmed:** Add explicit status logging in `GuAcpiLogPriorTelemPages()`, switch wake telemetry probing to zero config writes, implement and verify the Turing S3 wake re-unlock path (so post-wake TFLOPS stay unlocked instead of returning to stock), and confirm on at least a **second Turing rig** before enabling Turing S3 in a regular release.
