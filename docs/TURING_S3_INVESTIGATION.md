# Turing S3 Sleep Persistence Investigation (`#58`)

> **Paused on the HP Z6 G4 as of 2026-12-30.** I stopped after `v3.0.3-test.8`. I will not build `v3.0.3-test.9` or ask @Solismuchengxue for another forced restart. Regular `v3.0.x` releases, including `v3.0.4`, support the Turing unlock on cold and warm boots only.

Across ten S3 attempts after the EFI transaction without a post-unlock PCIe function level reset (FLR), I counted nine matching `0x10E` crashes. Only `RUN0012` returned to the desktop. It had a GPU timeout and stock-level throughput after wake. **I have no confirmed clean resume with the speed gain intact.**

## Scope & Hard Rules

- I am investigating the Tensor rate across **classic ACPI S3 (Suspend to RAM)** on Turing (RTX 20). The selector registers are `TU_FEAT_SS0` (`0x00409664`) and `TU_FEAT_SS1` (`0x0040966c`). The protection register is `TU_FEAT_PLM` (`0x00409650`). I leave shader and TPC topology unchanged.
- I kept the USB-only builds (`BOOTX64.EFI` and `AdaUnlockDxe.efi`) on [`test/turing-s3` at `4fe53895`](https://github.com/BrightRaider/universal-gpu-unlock/tree/4fe53895173b57709fa7803cbde33ab4a58909d8) behind `GU_TURING_S3_PROBE`. Source line numbers below refer to that revision unless I specify another build.
- I require reliable results on at least two independent Turing systems before enabling S3 persistence in a regular release. Two cards in one workstation count as one system.

## Test System

- [Discussion #58](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58) by BrightRaider, with hardware tests and redacted WinDbg analyses from [@Solismuchengxue](https://github.com/Solismuchengxue).
- HP Z6 G4, board `81C6`, BIOS `P60 v03.00`, Xeon Platinum 8269C, 64 GB RAM, no iGPU.
- Two GeForce RTX 2080 Ti cards (`TU102`, `10DE:1E07`) modified to 22 GB each, with NVLink installed (25.781 GB/s per link). The display was on `21:00.0` and `2D:00.0` was headless.
- Windows 11, stock NVIDIA driver `621.40` (`32.0.16.2140`), `EnableGpuFirmware=1`, GSP firmware `620.73.04`. The first five detailed crash reports show `dxgmms2.sys 10.0.26100.10248`, `AnyHypervisorPresent=1`, `IsHyperV=1` and `VsmAvailable=1`. I can confirm Hyper-V was present. VSM availability alone does not establish which security services were running or implicate them in the failure.
- The [cold/warm boot baseline in #49](https://github.com/BrightRaider/universal-gpu-unlock/issues/49) reached 73.67–80.45 TFLOPS per card at 250 W in both slot orders. In `RUN0001` the BIOS primary VGA slot differed from the DisplayPort slot and the boot hung.

## Build History (`test/turing-s3`)

| USB build | Commit | Keys | What I changed |
| :--- | :--- | :--- | :--- |
| `v3.0.3-test.2` | `bc8f91cb` | `[P]`, `[U]` | I added a ShadowFACS wake probe and kept the unlock-only control. The probe reads GPU MMIO but changes PCI configuration. |
| `v3.0.3-test.3` | `7fb981bd` | `[1]`, `[2]` | I compared an extra SEC2 reset with FLR followed by an SEC2 reset. |
| `v3.0.3-test.4` | `4e4794f1` | `[3]`, `[4]` | I attempted a PLM relock, retaining the selectors in `[3]` and clearing them in `[4]`. |
| `v3.0.3-test.5` | `845482b4` | `[5]`, `[6]` | I isolated FWSEC-FRTS in `[5]` and recorded four BAR0 snapshots including FLR in `[6]`. |
| `v3.0.3-test.6` | `b54b920d` | `[7]` | I added a seven-register restore after the extra SEC2 reset, without FLR or ShadowFACS. |
| `v3.0.3-test.7` | `45307246` | `[8]` | I combined the same `mode=7` transaction with the wake probe. |
| `v3.0.3-test.8` | `4fe53895` | `[9]`, `[0]` | I added five GSP restore attempts in `mode=8` and five more FRTS/WPR2/MMU attempts in `mode=9`. Both ran without ShadowFACS. |

`v3.0.3-test.1` belongs to issue `#82` on a separate branch.

## Complete S3 Test Matrix

I used the final per-GPU readbacks for the EFI handoff. The FLR column counts EFI resets per card. It excludes any later Windows recovery action.

| Run | Build / key | EFI handoff | FLR | Outcome |
| :--- | :--- | :--- | ---: | :--- |
| Stock control | Normal Windows boot | Stock | — | **Resumed** with both devices healthy and NVLink up. |
| `RUN0004` | `test.2 [P]` | Unlocked, probe armed | 0 | `0x10E` |
| `RUN0005` | `test.2 [U]` | Unlocked, probe off | 0 | `0x10E` |
| `RUN0006` | `test.3 [1]` | Unlocked after SEC2 reset | 0 | `0x10E`. WER also recorded a separate `LiveKernelEvent 117`. |
| `RUN0007` | `test.3 [2]` | Stock after FLR and SEC2 reset | 1 | **Resumed**. Both GPUs had already lost the unlock before Windows started. |
| `RUN0008` | `test.4 [3]` | Selectors retained, PLM `0xffffffef` | 0 | `0x10E` |
| `RUN0009` | `test.4 [4]` | Selectors zero, PLM `0xffffffef` | 0 | `0x10E` despite stock readout `0x400080`. |
| `RUN0010` | `test.5 [6]` | Stock after four snapshots and FLR | 1 | No sleep attempted. Both GPUs changed at the same 53 offsets. |
| `RUN0011` | `test.5 [5]` | FWSEC only, `WPR2_HI=0x057fee00` | 0 | Code 43 on both GPUs before sleep. S3 unavailable. Both recovered on the next normal boot. |
| `RUN0012` | `test.6 [7]` | Unlocked, seven matches, probe off | 0 | **Desktop returned** with a `0x117` timeout on `2D:00.0` and stock-level performance. |
| `RUN0014` | `test.7 [8]` | Same restore, chained probe armed | 0 | `0x10E`. Pre-sleep FP16 was 65.51 and 79.12 TFLOPS at 250 W. Both limits were back at 220 W before sleep. |
| `RUN0015` | `test.7 [S]` | Stock boot after an intervening Windows boot | — | Telemetry collection only. No prior wake block printed. |
| `RUN0016` | `test.7 [7]` | Same restore, probe off | 0 | `0x10E` at 220 W without benchmarks. |
| `RUN0017` | `test.8 [9]` | Unlocked, GSP 2/5 matched | 0 | `0x10E`, probe off. |
| `RUN0018` | `test.8 [0]` | Unlocked, GSP 2/5 and FRTS/WPR2/MMU 0/5 matched | 0 | `0x10E`, probe off. |

I have no `RUN0013` attachment in #58. I have left the original numbering intact.

## What the Windows evidence establishes

I compared the [first two WinDbg reports](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20864094) with the seven later crash reports. All nine share the same ten symbolized frames and offsets, the same failure bucket and the same hash. The [last two reports](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20911168) also confirm sleep checkpoint 16 and `SleepInProgress=4`.

| Evidence | Value |
| :--- | :--- |
| Bugcheck | `VIDEO_MEMORY_MANAGEMENT_INTERNAL (0x10E)` |
| Arg1 | [`0x17` — Unexpected system command failure](https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/bug-check-0x10e---video-memory-management-internal) |
| Arg2 | `0xffffffffc00002b6`, the sign-extended [`STATUS_DEVICE_REMOVED`](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-erref/596a1078-e883-4972-9bbc-49e60bebca55) |
| WinDbg bucket | `0x10e_17_dxgmms2!VIDMM_GLOBAL::RestoreFromPurge` |
| Failure hash | `{080c4a7e-6c7f-a390-e7c9-ccc78d5fe562}` |

The graphics power thread reached `dxgkrnl!ADAPTER_RENDER::RestoreFromPurgeSegments+0x2d` and `dxgmms2!VIDMM_GLOBAL::RestoreFromPurge+0x140`. Windows [preserves and restores graphics memory during sleep transitions](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/standby-hibernate-optimizations). A [stopped adapter or a reset](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3dkmthk/nf-d3dkmthk-d3dkmtgetdevicestate) can produce this status. I cannot identify a physical PCIe disconnect, a specific GPU or the first failing firmware operation from this stack.

### Event timing and the one desktop recovery

- In [`RUN0006`](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20871879), Kernel-Power 42 occurred at 18:45:37.622, NVIDIA event 14 at 18:45:40.720 and Kernel-Power 107 at 18:45:43.650 (UTC+8). The screen stayed black. The [tester also reported a separate WER 117](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20870946).
- In `RUN0018`, Kernel-Power 42 occurred at 20:38:11.590 and event 14 at 20:38:14.676. The two strings (`\Device\Video8`, `Variable String too Large`) and binary payload match `RUN0006`. The delays were 3.086 s and 3.098 s respectively. The saved logs lack event 107 here and both 42 and 107 in `RUN0014`, `RUN0016` and `RUN0017`. I cannot date the original failure to sleep entry from a missing event.
- In [`RUN0012`](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20877495), event 153 identified `GPUID:2d00`. The WATCHDOG [`0x117` live dump](https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/bug-check-0x117---video-tdr-timeout-detected) had bucket `LKD_0x117_IMAGE_nvlddmkm.sys` and hash `{b6b0a2d8-ce7c-30b0-9856-626823269238}`. Event 14 changed the recovery action from None to PF FLR. I cannot confirm that an FLR completed or rescued the resume. After wake, FP16 measured 39.97 and 43.77 TFLOPS at 250 W. The unlocked reference came from an earlier boot. I have no post-wake selector readback.
- I matched all 42 `[TURING-RESTORE]` and `[TURING-RESIDUAL]` lines across `RUN0012`, [`RUN0014`](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20896752) and [`RUN0016`](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20907363). The two `[7]` runs had ShadowFACS off and different outcomes. A wake probe is unnecessary for the crash to occur.

## Accounting for all 53 changed offsets

In [`RUN0010`](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20875638), I counted 820 DWORD offsets per card in `gu_tu_diff_ranges[]` (`src/vendor/unlock_610.c:2240–2253`). The 53 changed offsets are the union across four **pre-Windows** snapshots. Both cards had 48 cold-to-v67 differences and 50 v67-to-FLR differences. The final snapshot includes PCI state restoration, GFW completion and a SEC2 reset. Cold and post-FLR values can differ.

| Group | Count | BAR0 offsets | Evidence |
| :--- | ---: | :--- | :--- |
| PBUS scratch | 3 | `0x001418`, `0x001400`, `0x001404` | `[7]` restored `0x001418`. The other two changed only at FLR (`5 → 4`, `0x80 → 0`). |
| Falcon timers | 4 | `0x11002c`, `0x110030`, `0x84002c`, `0x840030` | I grouped the [TIME_LOW and TIME_HIGH pairs](https://github.com/envytools/envytools/blob/master/rnndb/falcon.xml#L100-L101) as free-running counters. |
| TU_FEAT | 4 | `0x409650`, `0x409664`, `0x409668`, `0x40966c` | PLM, SS0, readout and SS1. PLM changed from `ffffff8f` to `ffffffff` and back. |
| FRTS / WPR2 / MMU | 6 | `0x1fa828`, `0x118218`, `0x11821c`, `0x1fa814`, `0x1fa818`, `0x1fa824` | WPR2_HI returned to zero after v67. The other five stayed unchanged during the `[0]` restore attempts. |
| GSP FBIF | 2 | `0x110608`, `0x110624` | Both restored in `[7]`. |
| GSP restore attempts | 5 | `0x110098`, `0x110138`, `0x11010c`, `0x110148`, `0x110240` | Two matched, one changed partially and two stayed unchanged in `[9]` and `[0]`. |
| Other GSP | 10 | `0x110008`, `0x110084`, `0x110090`, `0x1100bc`, `0x1100d0`, `0x1100d4`, `0x1100fc`, `0x110164`, `0x110340`, `0x110370` | Outside the restore lists and the residual log. |
| SEC2 FBIF | 4 | `0x840600`, `0x840604`, `0x840608`, `0x840624` | Already at the cold value `0x110` after the extra SEC2 reset, before the restore writes. |
| SEC2 residuals | 3 | `0x840094`, `0x840340`, `0x840370` | Matched cold and FLR in the residual log. |
| Other SEC2 | 12 | `0x840008`, `0x840084`, `0x8400bc`, `0x8400d0`, `0x8400d4`, `0x8400fc`, `0x84010c`, `0x840138`, `0x840148`, `0x84014c`, `0x84017c`, `0x840240` | No repeat dump of these offsets after `hold_sec2_reset("post-turing")`. |

I count **17 GSP and 19 SEC2 offsets** excluding timers. The restore, residual and final FEAT logs in `RUN0018` cover 25 distinct offsets from the 53. The other 28 include the timer pairs, two FLR-only scratch changes and the ten GSP and twelve SEC2 offsets above. I cannot infer that all 28 were still different or writable.

### Reset state and limits of the restore attempts

I found two GSP resets in `turing_fwsec_frts()` (lines 1552 and 1603), one before and one after FWSEC. The `fwsec` snapshot already includes both. Like [NVIDIA's TU102 reset routine](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/610.43.03/src/nvidia/src/kernel/gpu/falcon/arch/turing/kernel_falcon_tu102.c#L177-L193), `falcon_reset()` writes the chip ID (`0x162000a1`) to Falcon RM at `+0x84`. This explains `0x110084`. The extra `hold_sec2_reset()` does not explicitly write `0x840084`.

I see a mirrored pattern at `+0x340` and `+0x370`. Both GSP values follow `0 → 0x001c0004 → 0x001c0004 → 0` across cold, FWSEC, v67 and FLR. Both SEC2 values follow `0x001c0004 → 0x001c0004 → 0 → 0x001c0004`. The pattern alone cannot identify a fault. [NVIDIA's Falcon header](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/610.43.03/src/common/inc/swref/published/turing/tu102/dev_falcon_v4.h#L31-L71) also identifies `0x110008` as read-only IRQ status.

In `[7]` only three of seven writes changed the observed value. `0x001418` went from `0x12081800` to `0x12081000`, `0x110608` from `0x110` to `0x4` and `0x110624` from `0x110` to `0x190`.

In `[9]` and `[0]` I saw the same 14 final residuals on both cards. I counted **five successful changes, four prior matches, one partial change and seven unchanged mismatches** among the 17 restore attempts per card in `[0]`.

| Offset | Cold | Before → after in `RUN0018` |
| :--- | :--- | :--- |
| `0x110098` | `80008eed` | `00000000 → 80008eed` |
| `0x110138` | `8000198e` | `00000000 → 8000198e` |
| `0x11010c` | `00000080` | `00000001 → 00000000` |
| `0x110148` | `201f0000` | `001f0000 → 001f0000` |
| `0x110240` | `00003002` | `00003000 → 00003000` |
| `0x118218` | `00000000` | `0057fe00 → 0057fe00` |
| `0x11821c` | `00000201` | `00020201 → 00020201` |
| `0x1fa814`, `0x1fa818` | `08000000` | `08000800 → 08000800` |
| `0x1fa824` | `1ffffe00` | `05789000 → 05789000` |

I can establish that none of the five FRTS/WPR2/MMU writes restored its target from L0 in this state. Those writes left the measured values unchanged, so `[0]` did not isolate their effect on resume. I cannot assign a specific privilege level to all seven mismatches or infer write-one-to-clear behavior from the partial `DMACTL` result.

### What the controls isolate

- **MMU permissions.** `inaccessible()` rejects `0xbadf5040`. I cannot decode it as an L3 mask. `0x1fa7c8` is inside `[0x1fa700, 0x1fa900)` and absent from the changed list. The diff omits constant values. On Turing, `unlock_transaction_layout()` skips this read and logs the initial `mmu_plm=0x1` (lines 1057–1090). `pmc_dev` at `0x000600` also returned `0xbadf5040` in the post-FWSEC and pre-booter diagnostics.
- **Selector control.** In [`RUN0009`](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20873699), `mode=4` cleared SS0/SS1 but skipped the WPR2_LO write because the mask was inaccessible (`wpr2_l0_w=0`). PLM reached only `0xffffffef` versus `0xffffff8f` after FLR. This mode omitted the extra SEC2 reset. Clearing the selectors alone was insufficient. I cannot separate the effects of PLM, reset history and firmware state.
- **FLR control.** [`RUN0007`](https://github.com/BrightRaider/universal-gpu-unlock/discussions/58#discussioncomment-20870946) resumed with `SS0=SS1=0`, `READOUT=0x400080`, `WPR2_LO=0x1ffffe00` and `flr_preserved=0`. The generic post-FLR line still printed pre-FLR selectors and the EFI summary said `TRANSACTION OK`. I rely on the per-GPU `RESET BY FLR` readbacks. Both EFI messages were corrected in `test.4` (`4e4794f1`), as confirmed by the `test.5` diff run. I fixed the separate Windows `logs.rs` false positive in `v3.0.4`.
- **Cold defaults.** I observed `0x4000000`, `0x4021000`, `0x4021010`, `0x4143000` and `0x4221010` for cold SS0 on GPU 2. A zero selector after FLR need not match the original cold value.

### Why the wake path remains unresolved

I cannot reuse the Ada/Ampere sequence unchanged. A final FLR cleared both Turing selectors on this rig. An S3 power loss may also clear them, but I have no post-wake register measurement establishing when the gain disappeared. Repeating the same transaction without FLR would leave the WPR2/FRTS handoff unresolved.

The [TU102 reference implementation](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/610.43.03/src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c#L1172-L1180) checks `WPR2_HI.VAL` for an active region. `WPR2_LO=0x05789000` alone cannot establish that WPR2 is active. The EFI layout places WPR at `0x578900000` and FRTS at `0x57fe00000`, consistent with the observed `0x0057fe00` page value. NVIDIA describes [different cold and resume paths](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/610.43.03/src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c#L448-L459) and [saving the region through the end of FRTS](https://github.com/NVIDIA/open-gpu-kernel-modules/blob/610.43.03/src/nvidia/src/kernel/gpu/gsp/arch/turing/kernel_gsp_tu102.c#L1239-L1246). I cannot equate the EFI assets and public reference at `610.43.03` with the Windows driver's GSP firmware `620.73.04`.

The four-phase diff excludes PMU (`0x10a000`), XVE/PCI configuration (`0x88000`), `0x118000–0x1180ef`, the rest of the GC6 block from `0x118280`, `0x110400–0x1105ff`, `0x840400–0x8405ff`, Falcon2 (`0x111000–0x111fff` and `0x841000–0x841fff`), the remaining PFB/MMU space, FBPA (`0x9a0000`) and NVLink. Separate spot checks exist for PCI configuration and some Falcon2 registers. I have no snapshots of IMEM/DMEM, WPR2/FRTS VRAM contents or the state Windows restored at wake.

## Wake telemetry audit

I compared `src/s3_facs.c` on `test/turing-s3` (`4fe53895`) and `feat/v3.0.5` (`5a9ce666`). I have left both implementations unchanged.

| Finding | Test branch | Regular branch |
| :--- | :--- | :--- |
| PLM address | `tu_reads[]` at line 1101 reads `0x00409660`. `tests/test_s3_resume.c:2794` repeats that error. The boot path uses `GU_TU_FEAT_PLM_OFFSET=0x00409650` in `src/vendor/gfw_eval.h:29`. Only the latter changed in `RUN0010`. | No Turing wake probe. |
| Fault reporting | `GuAcpiLogPriorTelemPages()` (2711–2724) prints and consumes only status 4. A valid `UNLK` block with MMIO fault status 3 passes through this reader silently with its magic intact. | No such reader. The general telemetry logger can print status 3 if it finds the block (2695–2746). |
| Saved telemetry pointer | `GuAcpiReadTelemVar()` (2632–2652) silently returns zero for a missing or rejected variable. The page must still map as `EfiRuntimeServicesData`. | The inline check (2607–2622) also gives no reason for rejection. |
| PCI configuration | Before the Turing branch, the trampoline writes upstream bus numbers at `0x18` (849–888), bridge Command and window at `0x04` and `0x20`, GPU BAR0 at `0x10` and GPU Command at `0x04` (1003–1073). Both Command writes set MSE and BME with `0x06`. | Same setup. Both paths intentionally leave the programmed bus numbers in place. |
| Teardown | GPU Command precedes BAR0 restoration (1967–1982). A 32-bit write at `0x04` also writes the upper PCI Status half and may clear [write-one-to-clear flags](https://docs.amd.com/r/en-US/pg054-7series-pcie/Status-Register-Response-to-Error-Conditions). | Same order and access width (1929–1944). |
| Address assumptions | The allocator prefers `0xDADD9000`. Allocation and validation exclude `[0xDADDA000, 0xDC8DA000)` (2401–2448, 2647). | Same constants (2363–2410, 2618). |

I cannot tell from `RUN0015` whether the probe ran. Windows booted once before `[S]`, and the early reader could miss a rejected pointer, missing magic or fault status. The trampoline writes `0xAA02` **before** PCI setup and MMIO reads (983–995). That checkpoint alone cannot confirm completion.

**Deferred Turing-only design.** I would use the shared PLM constant in the probe and its host test, report missing or rejected variables and fault blocks, and consume valid records only after logging. I would keep a passive probe free of PCI configuration writes and report unavailable MMIO explicitly. For any separately reviewed setup that needs temporary decoding, I would assess MSE-only access, 16-bit Command writes and restoring BAR0 with decoding disabled before restoring Command. I have made no Ada/Ampere behavior changes.

## Next steps

I have stopped the HP Z6 G4 tests. I will not add `[A]` or `[B]` menus. @Solismuchengxue checked the current Windows mapping. `\Device\Video8` points to `2D:00.0`, the headless second card identified in the `RUN0012` `0x117` TDR. Windows can reassign `\Device\VideoN` across reboots, so this observation cannot establish which card an earlier event referred to.

I will revisit the investigation when a second desktop with a single stock Turing GPU, unmodified VRAM, no NVLink and classic S3 is available. That comparison could help separate this workstation's configuration from a wider Turing issue. I have reached the limit of the restore attempts I tested on this machine. I have no evidence of a universal L3 barrier.
