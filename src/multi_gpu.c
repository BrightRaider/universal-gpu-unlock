/* SPDX-License-Identifier: GPL-2.0-only */
/* multi_gpu.c - Runs the unlock on every discovered GPU, shared by BOOTX64.EFI and the DXE driver. */
#include "multi_gpu.h"
#include "boot_io.h"
#include "profile.h"
#include "s3_resume.h"
#include "unlock_release.h"

static BOOLEAN Failed(EFI_STATUS s) {
  return s != EFI_SUCCESS || Gu.fault;
}

/* The loaded assets depend only on the architecture. */
static BOOLEAN SameAssets(const GU_DISCOVERED_DEVICE *a, const GU_DISCOVERED_DEVICE *b) {
  return a && b && a->is_ampere == b->is_ampere && a->is_turing == b->is_turing;
}

EFI_STATUS GuUnlockAllGpus(EFI_SYSTEM_TABLE *t, EFI_HANDLE image,
                           const GU_DISCOVERED_DEVICE *devices, UINTN count,
                           UINT32 options, const char *log_prefix,
                           const char **stage, UINTN *unlocked, UINTN *failed) {
  const GU_DISCOVERED_DEVICE *assets_for = devices;
  EFI_STATUS s = EFI_SUCCESS;
  EFI_STATUS last_refusal = EFI_NOT_FOUND;
  UINTN g, s3_eligible = 0;
  BOOLEAN any_s3_registered = FALSE;
  BOOLEAN any_s0ix_warning = FALSE;

  if (!t || !devices || !count || !stage || !unlocked || !failed) return EFI_INVALID_PARAMETER;
  if (!log_prefix) log_prefix = "";
  *unlocked = 0;
  *failed = 0;

  if (options & GU_UNLOCK_REGISTER_S3) {
    for (g = 0; g < count; g++) {
#ifdef GU_TURING_S3_PROBE
      s3_eligible++;
#else
      if (!devices[g].is_turing) s3_eligible++;
#endif
    }
    if (s3_eligible > 1) {
      GuLog("%sMulti-GPU S3 persistence enabled across %u eligible GPU(s) (chained wake trampolines)\n",
            log_prefix, (unsigned)s3_eligible);
    }
    GuS3SetMultiGpuChainMode(s3_eligible > 1);
  } else {
    GuS3SetMultiGpuChainMode(FALSE);
  }
  Gu.s3_persist_armed = ((options & GU_UNLOCK_REGISTER_S3) != 0) && !devices[0].is_turing;
#ifdef GU_TURING_S3_PROBE
  {
    UINT8 mode = 0U;
    if (options & GU_UNLOCK_TURING_RESTORE_ALL) mode = 9U;
    else if (options & GU_UNLOCK_TURING_RESTORE_GSP) mode = 8U;
    else if (options & GU_UNLOCK_TURING_RESTORE_REGS) mode = 7U;
    else if (options & GU_UNLOCK_TURING_REG_DIFF) mode = 6U;
    else if (options & GU_UNLOCK_TURING_FWSEC_ONLY) mode = 5U;
    else if (options & GU_UNLOCK_TURING_REVERT_SELECTORS) mode = 4U;
    else if (options & GU_UNLOCK_TURING_RELOCK_PLM) mode = 3U;
    else if (options & GU_UNLOCK_TURING_POST_FLR) mode = 2U;
    else if (options & GU_UNLOCK_TURING_SEC2_RESET) mode = 1U;
    Gu.turing_diag_mode = mode;
  }
#endif

  for (g = 0; g < count; g++) {
    const GU_DISCOVERED_DEVICE *dev = &devices[g];
    const char *skip_reason = NULL;
#ifdef GU_TURING_S3_PROBE
    BOOLEAN register_this_s3 = ((options & GU_UNLOCK_REGISTER_S3) != 0);
#else
    BOOLEAN register_this_s3 = ((options & GU_UNLOCK_REGISTER_S3) != 0) && !dev->is_turing;
#endif

    if (g > 0) {
      /* Binding resets Gu, so the previous GPU's state is gone from here on. */
      GuBindDevice(t->BootServices, image, dev);
      Gu.s3_persist_armed = ((options & GU_UNLOCK_REGISTER_S3) != 0) && !dev->is_turing;
#ifdef GU_TURING_S3_PROBE
      {
        UINT8 mode = 0U;
        if (options & GU_UNLOCK_TURING_RESTORE_ALL) mode = 9U;
        else if (options & GU_UNLOCK_TURING_RESTORE_GSP) mode = 8U;
        else if (options & GU_UNLOCK_TURING_RESTORE_REGS) mode = 7U;
        else if (options & GU_UNLOCK_TURING_REG_DIFF) mode = 6U;
        else if (options & GU_UNLOCK_TURING_FWSEC_ONLY) mode = 5U;
        else if (options & GU_UNLOCK_TURING_REVERT_SELECTORS) mode = 4U;
        else if (options & GU_UNLOCK_TURING_RELOCK_PLM) mode = 3U;
        else if (options & GU_UNLOCK_TURING_POST_FLR) mode = 2U;
        else if (options & GU_UNLOCK_TURING_SEC2_RESET) mode = 1U;
        Gu.turing_diag_mode = mode;
      }
#endif
      if (!SameAssets(dev, assets_for)) {
        *stage = "secondary-assets";
        s = GuBootLoadAssets();
        assets_for = Failed(s) ? NULL : dev;
        if (Failed(s)) skip_reason = "asset load";
      }
      if (!skip_reason) {
        *stage = "secondary-cold-profile";
        s = GuPrepare();
        if (Failed(s)) skip_reason = "prepare";
      }
    }

    if (skip_reason) {
      /* Asset load and GuPrepare only read from the GPU, so it is still stock.
       * Binding it again clears their fault flags, so they cannot fail the
       * handover of the GPUs that were unlocked. */
      GuLog("%sGPU [%u/%u] %s failed (%#llx); skipped, it stays stock\n", log_prefix,
            (unsigned)(g + 1), (unsigned)count, skip_reason, (unsigned long long)s);
      GuBindDevice(t->BootServices, image, dev);
      continue;
    }

    UINTN seg = 0, bus = 0, slot = 0, fun = 0;
    if (dev->io && dev->io->GetLocation)
      (VOID)dev->io->GetLocation(dev->io, &seg, &bus, &slot, &fun);
    GuLog("%s--- Processing GPU [%u/%u]: DevID 0x%04x (%s) loc=%u:%u:%u:%u ---\n", log_prefix,
          (unsigned)(g + 1), (unsigned)count, (unsigned)dev->device_id, GuArchName(dev),
          (unsigned)seg, (unsigned)bus, (unsigned)slot, (unsigned)fun);
#ifdef GU_TURING_S3_PROBE
    if (dev->is_turing && Gu.turing_diag_mode != 0U) {
      const char *desc = "SEC2 reset only, no FLR";
      if (Gu.turing_diag_mode == 2U) desc = "post-unlock PCIe FLR + SEC2 reset";
      else if (Gu.turing_diag_mode == 3U) desc = "relock TU_FEAT_PLM (+ WPR2_LO if L0-writable), keep SS0/SS1";
      else if (Gu.turing_diag_mode == 4U) desc = "revert SS0/SS1 to 0 + relock PLM (+ WPR2_LO if L0-writable), no FLR";
      else if (Gu.turing_diag_mode == 5U) desc = "FWSEC-FRTS only (skip v67, SS0/SS1, FLR)";
      else if (Gu.turing_diag_mode == 6U) desc = "read-only BAR0 diff cold/fwsec/v67/FLR + FLR";
      else if (Gu.turing_diag_mode == 7U) desc = "SEC2 reset + restore cold SW_SCRATCH[6]/GSP_FBIF/SEC2_FBIF (keep unlock, no FLR)";
      else if (Gu.turing_diag_mode == 8U) desc = "mode=7 + restore 5 cold GSP Falcon/GFW regs (keep unlock, no FLR, ShadowFACS off)";
      else if (Gu.turing_diag_mode == 9U) desc = "mode=8 + try restoring 5 cold FRTS/WPR2/MMU regs (keep unlock, no FLR, ShadowFACS off)";
      GuLog("%s[TURING-DIAG] GPU [%u/%u] mode=%u (%s)\n", log_prefix,
            (unsigned)(g + 1), (unsigned)count, (unsigned)Gu.turing_diag_mode, desc);
    }
#endif
    if ((options & GU_UNLOCK_REGISTER_S3) && dev->is_turing) {
#ifdef GU_TURING_S3_PROBE
      GuLog("%s[TURING-S3-PROBE] GPU [%u/%u] is Turing: arming read-only S3 wake telemetry (no wake GPU writes)\n",
            log_prefix, (unsigned)(g + 1), (unsigned)count);
#else
      /* Log only: the S3 decision itself is register_this_s3 above. */
      GuLog("%sGPU [%u/%u] is Turing: ACPI S3 persistence is not supported, S3 registration skipped\n",
            log_prefix, (unsigned)(g + 1), (unsigned)count);
#endif
    }

    if (Gu.already_unlocked) {
      GuLog("%sGPU [%u/%u] is already unlocked (SS0=0x88888888, SS1=0x8); skipping hardware unlock transaction\n",
            log_prefix, (unsigned)(g + 1), (unsigned)count);
      if (register_this_s3) {
        EFI_STATUS s3_ret = GuRegisterS3(t);
        if (EFI_ERROR(s3_ret)) {
          GuLog("%s[!] S3 Persistence registration returned %#llx\n", log_prefix, (unsigned long long)s3_ret);
        } else {
          any_s3_registered = TRUE;
          if (Gu.s3_s0ix_warning) any_s0ix_warning = TRUE;
        }
      }
      (*unlocked)++;
      if (g + 1 < count && !GuUnlockPrepareNextGpu()) {
        *stage = "next-gpu-reset";
        *failed = g;
        GuS3SetMultiGpuChainMode(FALSE);
        return EFI_NOT_READY;
      }
      continue;
    }

    s = GuExecuteUnlock(t, image, stage);
    if (Failed(s)) {
      if (!GuUnlockMutated() && !GuUnlockClaimed() && !Gu.started && !Gu.retained &&
          GuUnlockPrepareNextGpu()) {
        GuLog("%sGPU [%u/%u] refused at stage=%s before any change (%#llx); skipped, it stays stock\n",
              log_prefix, (unsigned)(g + 1), (unsigned)count, *stage, (unsigned long long)s);
        GuBindDevice(t->BootServices, image, dev);
        *failed = g;
        last_refusal = s != EFI_SUCCESS ? s : EFI_DEVICE_ERROR;
        continue;
      }
      *failed = g;
      GuS3SetMultiGpuChainMode(FALSE);
      return s != EFI_SUCCESS ? s : EFI_DEVICE_ERROR;
    }

    if (register_this_s3) {
      EFI_STATUS s3_ret = GuRegisterS3(t);
      if (EFI_ERROR(s3_ret)) {
        GuLog("%s[!] S3 Persistence registration returned %#llx\n", log_prefix, (unsigned long long)s3_ret);
      } else {
        any_s3_registered = TRUE;
        if (Gu.s3_s0ix_warning) any_s0ix_warning = TRUE;
      }
    }

    if (options & GU_UNLOCK_VERIFY_WINDOWS) {
      *stage = "final-Windows-verification";
      if (!GuUnlockReadyForWindows()) {
        *failed = g;
        GuS3SetMultiGpuChainMode(FALSE);
        return EFI_NOT_READY;
      }
    }
    (*unlocked)++;

    if (g + 1 < count && !GuUnlockPrepareNextGpu()) {
      *stage = "next-gpu-reset";
      *failed = g;
      GuS3SetMultiGpuChainMode(FALSE);
      return EFI_NOT_READY;
    }
  }
  GuS3SetMultiGpuChainMode(FALSE);
  if (any_s3_registered) {
    Gu.s3_registered = TRUE;
  }
  if (any_s0ix_warning) {
    Gu.s3_s0ix_warning = TRUE;
  }
  if (*unlocked == 0) return last_refusal;
  return EFI_SUCCESS;
}
