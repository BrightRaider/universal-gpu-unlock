/* SPDX-License-Identifier: GPL-2.0-only */
#pragma once
#include "port.h"
#include "gpu_discovery.h"

/* Options for GuUnlockAllGpus. */
#define GU_UNLOCK_REGISTER_S3    0x1U /* register the S3 boot script after each unlock */
#define GU_UNLOCK_VERIFY_WINDOWS 0x2U /* run GuUnlockReadyForWindows after each unlock */
#ifdef GU_TURING_S3_PROBE
#define GU_UNLOCK_TURING_SEC2_RESET       0x4U  /* hold_sec2_reset() after Turing unlock (no FLR) */
#define GU_UNLOCK_TURING_POST_FLR         0x8U  /* post-unlock PCIe FLR + SEC2 reset, log TU_FEAT */
#define GU_UNLOCK_TURING_RELOCK_PLM       0x10U /* relock TU_FEAT_PLM (+ WPR2_LO if writable), keep SS0/SS1 */
#define GU_UNLOCK_TURING_REVERT_SELECTORS 0x20U /* revert SS0/SS1 to 0 + relock PLM (+ WPR2_LO if writable), no FLR */
#define GU_UNLOCK_TURING_FWSEC_ONLY       0x40U  /* FWSEC-FRTS only: skip v67, SS0/SS1, and FLR */
#define GU_UNLOCK_TURING_REG_DIFF         0x80U  /* read-only BAR0 diff cold/fwsec/v67/FLR + FLR */
#define GU_UNLOCK_TURING_RESTORE_REGS     0x100U /* SEC2 reset + restore cold SW_SCRATCH[6]/FBIF, keep unlock, no FLR */
#define GU_UNLOCK_TURING_RESTORE_GSP      0x200U /* mode=7 + restore 5 cold GSP Falcon/GFW regs, keep unlock, no FLR */
#define GU_UNLOCK_TURING_RESTORE_ALL      0x400U /* mode=8 + try restoring 5 cold FRTS/WPR2/MMU regs, keep unlock, no FLR */
#endif

/* Runs the unlock on every GPU in devices, one after the other.
 *
 * Before the call, devices[0] must be bound, its assets loaded and GuPrepare done.
 * A secondary GPU whose asset load or GuPrepare fails is skipped and stays stock;
 * both only read from the GPU. A failed unlock on any GPU stops the run.
 *
 * On success, *unlocked is the number of unlocked GPUs and Gu is clean.
 * On failure, Gu stays bound to the failed GPU, *failed is its index and *stage
 * names the step, so the caller can run its normal failure path. */
EFI_STATUS GuUnlockAllGpus(EFI_SYSTEM_TABLE *t, EFI_HANDLE image,
                           const GU_DISCOVERED_DEVICE *devices, UINTN count,
                           UINT32 options, const char *log_prefix,
                           const char **stage, UINTN *unlocked, UINTN *failed);
