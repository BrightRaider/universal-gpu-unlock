/* SPDX-License-Identifier: GPL-2.0-only */
#pragma once
#include "port.h"
#include "gpu_discovery.h"
EFI_STATUS GuUnlockPreflight(EFI_SYSTEM_TABLE *,EFI_HANDLE,EFI_HANDLE);
EFI_STATUS GuUnlockRelease(VOID);
/* TRUE: this is the last attempt before Windows. A card is then accepted although no adapter has a screen.
 * Before that a screen can still come up. GuUnlockAllGpus sets it from its options. */
VOID GuUnlockAllowNoScreen(BOOLEAN allow);
BOOLEAN GuUnlockReleased(VOID);
EFI_STATUS GuUnlockFinish(VOID);
BOOLEAN GuUnlockReadyForWindows(VOID);
BOOLEAN GuUnlockMutated(VOID);
#define GU_HAVE_NEXT_GPU_RESET 1
BOOLEAN GuUnlockClaimed(VOID);
BOOLEAN GuUnlockPrepareNextGpu(VOID);
/* Moves the GPU that drives the display to the front, the others keep their order.
 * Call it once before GuUnlockAllGpus. The display GPU is then reconnected last. */
VOID GuDisplayGpuFirst(EFI_SYSTEM_TABLE *t, GU_DISCOVERED_DEVICE *devices, UINTN count);
/* TRUE if this GPU had a legacy CSM video driver. NULL asks for any GPU of this run. */
BOOLEAN GuUnlockIsCsmVideo(EFI_HANDLE pci);
BOOLEAN GuDetectCsmVideoDriver(UINT64 pci_attributes, BOOLEAN has_nv_agent,
                               UINT32 driver_ver, UINTN driver_size);
#ifndef GU_CSM_DISABLED
#define GU_CSM_DISABLED 0U
#define GU_CSM_LEGACY_BIOS 1U
#define GU_CSM_VIDEO_ACTIVE 2U
#endif
#ifndef GU_REBAR_UNKNOWN
#define GU_REBAR_UNKNOWN 0U
#define GU_REBAR_ENABLED 1U
#define GU_REBAR_DISABLED 2U
#define GU_REBAR_UNSUPPORTED 3U
#endif
UINT32 GuProbePreMenuCsmStatus(EFI_SYSTEM_TABLE *t);
BOOLEAN GuCsmProbeComplete(VOID);
BOOLEAN GuCsmAutoOnSecondary(EFI_SYSTEM_TABLE *t);
UINT32 GuDetectRebarState(UINT64 bar1_bytes, BOOLEAN has_pcie_cap, BOOLEAN has_rebar_cap,
                          UINT32 rebar_size_code, BOOLEAN is_turing);
UINT32 GuProbePreMenuRebarStatus(EFI_SYSTEM_TABLE *t);
EFI_STATUS GuReconnectDisplayAfterUnlock(EFI_SYSTEM_TABLE *t, EFI_HANDLE image,
                                         EFI_HANDLE pci_handle, BOOLEAN allow_fallback_gop);
EFI_STATUS GuExecuteUnlock(EFI_SYSTEM_TABLE *t, EFI_HANDLE image, const char **stage);
EFI_STATUS GuRegisterS3(EFI_SYSTEM_TABLE *t);
