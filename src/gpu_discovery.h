/* SPDX-License-Identifier: GPL-2.0-only */
#pragma once

#ifdef GU_DISCOVERY_HOST_TEST
#include "../tests/gpu_discovery_mock.h"
#else
#include <Uefi.h>
#include <Protocol/PciIo.h>
#endif

#define GU_MAX_DISCOVERED_DEVICES 8U

typedef struct {
  EFI_HANDLE handle;
  EFI_PCI_IO_PROTOCOL *io;
  UINT16 device_id;
  UINT64 bar_base;
  UINT16 pm_cap, pcie_cap, msi_cap, msix_cap;
  UINT8 pcie_version;
  UINT8 is_ampere;
  UINT8 is_turing;
} GU_DISCOVERED_DEVICE;

#ifndef GU_EXTRACT_BAR0_BASE_DEFINED
#define GU_EXTRACT_BAR0_BASE_DEFINED 1
static inline UINT64 GuExtractBar0Base(const UINT32 *Config) {
  UINT64 lo;
  if (!Config || (Config[4] & 0x1U) != 0U) return 0ULL;
  lo = (UINT64)(Config[4] & ~0xfU);
  if ((Config[4] & 0x6U) == 0x4U) {
    return lo | ((UINT64)Config[5] << 32);
  }
  return lo;
}
#endif

/* Multi-GPU discovery: populates up to max_devices verified NVIDIA GPUs. */
EFI_STATUS GuDiscoverAllGpus(EFI_HANDLE image, EFI_SYSTEM_TABLE *table,
                             GU_DISCOVERED_DEVICE *devices, UINTN max_devices,
                             UINTN *out_count);
EFI_STATUS GuDiscoverGpusReadOnly(EFI_HANDLE image, EFI_SYSTEM_TABLE *table,
                                 GU_DISCOVERED_DEVICE *devices, UINTN max_devices,
                                 UINTN *out_count);

/* Bind a specific discovered device into the global Gu execution context */
VOID GuBindDevice(EFI_BOOT_SERVICES *bs, EFI_HANDLE image, const GU_DISCOVERED_DEVICE *dev);

/* "Ada Lovelace", "Ampere" or "Turing". */
const char *GuArchName(const GU_DISCOVERED_DEVICE *dev);

/* Logs the discovered GPUs, each line prefixed with prefix. */
VOID GuLogInventory(const char *prefix, const GU_DISCOVERED_DEVICE *devices, UINTN count);
