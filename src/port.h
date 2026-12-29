#pragma once
#include <Uefi.h>
#include <Protocol/PciIo.h>
#include <Protocol/DevicePath.h>
#include <IndustryStandard/Acpi10.h>
#include <stddef.h>


#include "gpu_device_ids.h"

/* USB-only Turing S3 diagnostic build (branch test/turing-s3, refs #58). */
#ifndef GU_TURING_S3_PROBE
#define GU_TURING_S3_PROBE 1
#endif

#define GU_ASSET_COUNT 6

#define GU_DEV_MATCH(id) (dev == (id)) ||

static inline BOOLEAN GuIsAdaDeviceId(UINT16 dev) {
  return (GU_ADA_DEVICE_IDS(GU_DEV_MATCH) FALSE);
}

static inline BOOLEAN GuIsAmpereDeviceId(UINT16 dev) {
  return (GU_AMPERE_DEVICE_IDS(GU_DEV_MATCH) FALSE);
}

static inline BOOLEAN GuIsTuringDeviceId(UINT16 dev) {
  return (GU_TURING_DEVICE_IDS(GU_DEV_MATCH) FALSE);
}

#undef GU_DEV_MATCH

static inline BOOLEAN GuIsSupportedDeviceId(UINT16 dev) {
  return GuIsAdaDeviceId(dev) || GuIsAmpereDeviceId(dev) || GuIsTuringDeviceId(dev);
}

static inline BOOLEAN GuIsAdaPciId(UINT32 id) {
  if ((id & 0xffffU) != 0x10deU) return FALSE;
  return GuIsAdaDeviceId((UINT16)(id >> 16));
}

static inline BOOLEAN GuIsAmperePciId(UINT32 id) {
  if ((id & 0xffffU) != 0x10deU) return FALSE;
  return GuIsAmpereDeviceId((UINT16)(id >> 16));
}

static inline BOOLEAN GuIsTuringPciId(UINT32 id) {
  if ((id & 0xffffU) != 0x10deU) return FALSE;
  return GuIsTuringDeviceId((UINT16)(id >> 16));
}

static inline BOOLEAN GuIsSupportedPciId(UINT32 id) {
  if ((id & 0xffffU) != 0x10deU) return FALSE;
  return GuIsSupportedDeviceId((UINT16)(id >> 16));
}
/* The default artifact is read-only. Legacy host containment tests are never
   a production enable switch; experimental firmware requires its own define. */
#if defined(GU_AD104_HOST_TEST) && __STDC_HOSTED__ != 1
#error GU_AD104_HOST_TEST is forbidden in firmware builds
#endif
#if defined(GU_STOCK_PROFILE_SS0) || defined(GU_STOCK_PROFILE_NAME)
#error Stock profile value and name must be derived from the explicit selector
#endif
#if (defined(GU_STOCK_PROFILE_ORIGINAL_03100062) + defined(GU_STOCK_PROFILE_OBSERVED_03000062) + defined(GU_ENTRY_LATCHED_SS1_PRESERVE) + defined(GU_ENTRY_LATCHED_SS1_FULL)) > 1
#error Select exactly one stock profile
#endif
#if defined(GU_AD104_TRANSACTION) && defined(GU_STOCK_PROFILE_ORIGINAL_03100062)
#define GU_STOCK_PROFILE_SS0 0x03100062U
#define GU_STOCK_PROFILE_NAME "original03100062"
#elif defined(GU_AD104_TRANSACTION) && defined(GU_STOCK_PROFILE_OBSERVED_03000062)
#define GU_STOCK_PROFILE_SS0 0x03000062U
#define GU_STOCK_PROFILE_NAME "observed03000062"
#elif defined(GU_AD104_TRANSACTION) && defined(GU_ENTRY_LATCHED_SS1_PRESERVE)
#define GU_STOCK_PROFILE_NAME "entryLatchedSs1Preserve"
#elif defined(GU_AD104_TRANSACTION) && defined(GU_ENTRY_LATCHED_SS1_FULL)
#define GU_STOCK_PROFILE_NAME "entryLatchedSs1Full"
#elif defined(GU_AD104_TRANSACTION)
#error Experimental firmware requires exactly one explicit stock profile
#elif defined(GU_STOCK_PROFILE_ORIGINAL_03100062) || defined(GU_STOCK_PROFILE_OBSERVED_03000062) || defined(GU_ENTRY_LATCHED_SS1_PRESERVE) || defined(GU_ENTRY_LATCHED_SS1_FULL)
#error Stock profile selection requires experimental firmware
#endif
#if defined(GU_AD104_TRANSACTION) || (defined(GU_AD104_HOST_TEST) && __STDC_HOSTED__ == 1)
#define GU_PREFLIGHT_ONLY 0
#else
#define GU_PREFLIGHT_ONLY 1
#endif
#if defined(GU_ENTRY_LATCHED_SS1_PRESERVE) || defined(GU_ENTRY_LATCHED_SS1_FULL)
#define GU_ENTRY_LATCHED 1
#endif
#define GU_SELECTOR_PHASE_ENTRY 0U
#define GU_SELECTOR_PHASE_SS0_WRITTEN 1U
#define GU_SELECTOR_PHASE_SS1_WRITE 2U
#define GU_SELECTOR_PHASE_TARGET 3U
typedef struct GU_DMA GU_DMA;
struct GU_DMA {
  GU_DMA *next;
  VOID *cpu, *mapping;
  UINT64 dma;
  UINTN bytes, pages;
  BOOLEAN mapped;
  BOOLEAN is_arena;
};
typedef struct {
  EFI_BOOT_SERVICES *bs;
  EFI_PCI_IO_PROTOCOL *pci;
  EFI_HANDLE image, handle;
  UINT64 bar_base, bar_size, ticks;
  UINT16 pm_cap, pcie_cap, msi_cap, msix_cap;
  UINT16 device_id;
  UINT32 saved_config[64];
  UINT16 saved_devctl, saved_devctl2;
  UINT8 pcie_version;
  BOOLEAN is_ampere;
  BOOLEAN is_turing;
  BOOLEAN fault, retained, started, quiesced, armed, owned, display_ok, saved;
  BOOLEAN profile_verified, prom_checked;
  BOOLEAN already_unlocked;
  BOOLEAN transaction_attempted;
  BOOLEAN master_attributes_pending;
  UINT64 master_original_attributes;
  UINT16 master_original_command;
  EFI_PCI_IO_PROTOCOL *master_pci;
  /* Containment may run at TPL_NOTIFY. Capture diagnostics without file IO;
     preserve first errors even if a later containment retry succeeds. */
  EFI_STATUS master_attribute_status, master_hardware_status;
  UINT64 master_last_attributes;
  UINT16 master_last_command;
  UINT32 flrs, mmio_writes, dma_count;
  GU_DMA *allocations;
  BOOLEAN (*display_check)(VOID);
  BOOLEAN s3_registered;
  BOOLEAN s3_persist_armed;
  BOOLEAN s3_arena_armed;
  BOOLEAN s3_arena_active;
  BOOLEAN s3_arena_non_identity;
  UINT32 s3_arena_non_identity_count;
  EFI_PHYSICAL_ADDRESS s3_arena_phys;
  UINTN s3_arena_pages;
  UINTN s3_arena_used_pages;
  EFI_STATUS s3_status;
  UINT8 wpr_meta[256];
  BOOLEAN wpr_meta_valid;
  UINT32 fuse_version;
  EFI_PHYSICAL_ADDRESS s3_fwsec_dma;
  UINT32 s3_fwsec_size;
  EFI_PHYSICAL_ADDRESS s3_booter_dma;
  UINT32 s3_booter_size;
  EFI_PHYSICAL_ADDRESS s3_v67_dma;
  EFI_PHYSICAL_ADDRESS s3_boot_dma;
  UINT32 s3_boot_size;
  EFI_PHYSICAL_ADDRESS s3_meta_dma;
  VOID *s3_meta_cpu;
  EFI_PHYSICAL_ADDRESS s3_radix_dma;
  UINT64 s3_image_size;
  UINT32 chip_id;
  UINT32 s3_fwsec_imem_size;
  UINT32 s3_fwsec_dmem_size;
  UINT32 s3_fwsec_data_off;
  UINT32 s3_fwsec_pkc_off;
  UINT32 s3_fwsec_engine_mask;
  UINT32 s3_fwsec_ucode_id;
  UINT32 s3_booter_app_code_off;
  UINT32 s3_booter_app_code_size;
  UINT32 s3_booter_os_data_off;
  UINT32 s3_booter_os_data_size;
  UINT32 s3_booter_sig_dmem;
  UINT32 s3_booter_engine_id;
  UINT32 s3_booter_ucode_id;
  BOOLEAN s3_s0ix_warning;
  UINT32 s3_fadt_flags;
  UINT64 s3_xfirmware_waking_vector;
#ifdef GU_TURING_S3_PROBE
  /* 0 = unchanged Turing unlock, 1 = post-unlock SEC2 reset only (no FLR),
   * 2 = post-unlock PCIe FLR + SEC2 reset with TU_FEAT before/after logging,
   * 3 = relock TU_FEAT_PLM (+ WPR2_LO reset if L0-writable), keep SS0/SS1,
   * 4 = revert SS0/SS1 to 0 + relock TU_FEAT_PLM (+ WPR2_LO if L0-writable), no FLR,
   * 5 = FWSEC-FRTS only (skip v67, SS0/SS1, FLR),
   * 6 = read-only BAR0 diff cold/fwsec/v67/FLR + FLR + SEC2 reset,
   * 7 = SEC2 reset + restore saved cold SW_SCRATCH[6]/GSP_FBIF/SEC2_FBIF (keep unlock, no FLR). */
  UINT8 turing_diag_mode;
#endif
} GU_PLATFORM;
extern GU_PLATFORM Gu;

#define GU_S3_ARENA_PAGES 21000ULL
EFI_STATUS GuS3AllocateArena(VOID);

VOID GuInit(EFI_BOOT_SERVICES *Bs, EFI_PCI_IO_PROTOCOL *Pci);
#ifdef GU_ENTRY_LATCHED
/* Only ColdCheck may latch, after all exact-card/cold/PROM checks. These
   values are private to port.c; the vendor core can only read/compare them. */
BOOLEAN GuLatchEntrySelectors(UINT32 Ss0, UINT32 Ss1);
BOOLEAN GuGetEntrySelectors(UINT32 *Ss0, UINT32 *Ss1);
BOOLEAN GuEntrySelectorsMatch(UINT32 Ss0, UINT32 Ss1);
#endif
#ifdef GU_ENTRY_LATCHED_SS1_FULL
/* The full policy owns the only permitted SS1 write phase. */
BOOLEAN GuSelectorPhase(UINT32 Phase);
#endif
BOOLEAN GuTargetConfig(const UINT32 *Config, UINTN Segment, UINTN Bus, UINTN Device, UINTN Function);
BOOLEAN GuSafeToReturn(VOID);
EFI_STATUS GuDmaAllocate(UINTN Bytes, VOID **Cpu, UINT64 *Dma);
EFI_STATUS GuDmaFree(VOID *Cpu, UINT64 Dma);
UINT32 GuRead32(UINT32 Offset);
VOID GuWrite32(UINT32 Offset, UINT32 Value);
EFI_STATUS GuSavePci(VOID);
EFI_STATUS GuRestorePci(VOID);
EFI_STATUS GuFlr(VOID);
EFI_STATUS GuClearMaster(VOID);
EFI_STATUS GuEnableMaster(VOID);
EFI_STATUS GuConfigRead(EFI_PCI_IO_PROTOCOL_WIDTH Width, UINT32 Offset, VOID *Value);
EFI_STATUS GuConfigWrite(EFI_PCI_IO_PROTOCOL_WIDTH Width, UINT32 Offset, VOID *Value);
VOID GuStarted(VOID);
VOID GuQuiesced(VOID);
VOID GuLog(const char *Format, ...);
VOID GuCopyFromIo(VOID *Destination, const VOID *Source, size_t Bytes);
VOID *GuAlloc(size_t Bytes);
VOID GuFree(VOID *Memory);
VOID GuStall(UINTN Microseconds);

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

static inline BOOLEAN GuBarWindowReady(BOOLEAN AllowUnsetSize) {
  return Gu.bar_base != 0ULL && (Gu.bar_base & 0xffffffULL) == 0ULL &&
         (AllowUnsetSize ? (!Gu.bar_size || Gu.bar_size == 0x1000000ULL)
                         : (Gu.bar_size == 0x1000000ULL));
}

static inline BOOLEAN GuValidateBar0ConfigAndPmcFallback(EFI_STATUS get_bar_status) {
  UINT32 cfg[6] = {0};
  EFI_STATUS ps;
  UINT64 pci_bar0;
  UINT16 cmd;
  UINT16 cls;
  if (!Gu.pci || !Gu.pci->Pci.Read) {
    GuLog("BAR0 fallback rejected: GetBarAttributes s=%#llx and Pci.Read unavailable (bar_base=%#llx bar_size=%#llx)\n",
          (unsigned long long)get_bar_status, (unsigned long long)Gu.bar_base,
          (unsigned long long)Gu.bar_size);
    return FALSE;
  }
  ps = Gu.pci->Pci.Read(Gu.pci, EfiPciIoWidthUint32, 0, 6, cfg);
  pci_bar0 = !EFI_ERROR(ps) ? GuExtractBar0Base(cfg) : 0ULL;
  cmd = (UINT16)(cfg[1] & 0xffffU);
  cls = (UINT16)(cfg[2] >> 16);
  if (EFI_ERROR(ps) || !GuIsSupportedPciId(cfg[0]) ||
      (cls != 0x0300U && cls != 0x0302U) || (cmd & 0x0002U) == 0U ||
      pci_bar0 == 0ULL || (pci_bar0 & 0xffffffULL) != 0ULL ||
      pci_bar0 != Gu.bar_base) {
    GuLog("BAR0 fallback rejected: attr_s=%#llx pci_s=%#llx c0=%#x c2=%#x cmd=%#x c4=%#x c5=%#x pci_bar0=%#llx bar_base=%#llx bar_size=%#llx\n",
          (unsigned long long)get_bar_status, (unsigned long long)ps,
          cfg[0], cfg[2], (unsigned)cmd, cfg[4], cfg[5],
          (unsigned long long)pci_bar0, (unsigned long long)Gu.bar_base,
          (unsigned long long)Gu.bar_size);
    return FALSE;
  }
  if (!Gu.pci->Mem.Read) {
    GuLog("BAR0 fallback rejected: Mem.Read unavailable (attr_s=%#llx bar_base=%#llx bar_size=%#llx c4=%#x c5=%#x)\n",
          (unsigned long long)get_bar_status, (unsigned long long)Gu.bar_base,
          (unsigned long long)Gu.bar_size, cfg[4], cfg[5]);
    return FALSE;
  }
  {
    UINT32 pmc = 0;
    EFI_STATUS ms = Gu.pci->Mem.Read(Gu.pci, EfiPciIoWidthUint32, 0, 0, 1, &pmc);
    if (EFI_ERROR(ms) || pmc == 0U || pmc == 0xffffffffU ||
        (pmc & 0xffff0000U) == 0xbadf0000U || (pmc >> 24) < 0x10U) {
      GuLog("BAR0 fallback PMC rejected: attr_s=%#llx pmc_s=%#llx pmc=%#x c4=%#x c5=%#x bar_base=%#llx bar_size=%#llx\n",
            (unsigned long long)get_bar_status, (unsigned long long)ms,
            pmc, cfg[4], cfg[5], (unsigned long long)Gu.bar_base,
            (unsigned long long)Gu.bar_size);
      return FALSE;
    }
    GuLog("BAR0 fallback accepted via PCI BAR0 + PMC_BOOT_0: attr_s=%#llx bar_base=%#llx c4=%#x c5=%#x pmc=%#x\n",
          (unsigned long long)get_bar_status, (unsigned long long)Gu.bar_base,
          cfg[4], cfg[5], pmc);
    return TRUE;
  }
}

static inline EFI_STATUS GuValidateBar0Attributes(EFI_BOOT_SERVICES *bs,
                                                  BOOLEAN allow_unset_size) {
  EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR *d = NULL;
  UINT64 support = 0;
  EFI_STATUS s;
  if (!Gu.pci || !GuBarWindowReady(allow_unset_size)) {
    GuLog("BAR0 pre-check failed: pci=%p allow_unset=%u bar_base=%#llx bar_size=%#llx\n",
          (void *)Gu.pci, allow_unset_size ? 1U : 0U,
          (unsigned long long)Gu.bar_base, (unsigned long long)Gu.bar_size);
    return EFI_UNSUPPORTED;
  }
  if (!Gu.pci->GetBarAttributes) {
    return GuValidateBar0ConfigAndPmcFallback(EFI_UNSUPPORTED) ? EFI_SUCCESS
                                                               : EFI_UNSUPPORTED;
  }
  s = Gu.pci->GetBarAttributes(Gu.pci, 0, &support, (VOID **)&d);
  if (s == EFI_SUCCESS) {
    BOOLEAN hdr_ok = d && d->Desc == 0x8a &&
                     (d->Len == 43 || d->Len == sizeof(*d)) &&
                     d->ResType == 0 && d->AddrLen == 0x1000000ULL;
    BOOLEAN base_ok = FALSE;
    BOOLEAN max_ok = FALSE;
    if (hdr_ok) {
      base_ok = (d->AddrRangeMin <= (0xffffffffffffffffULL - d->AddrTranslationOffset)) &&
                ((d->AddrRangeMin + d->AddrTranslationOffset) == Gu.bar_base);
      /* Some InsydeH2O / EDK2 PciBusDxe builds place the BAR alignment mask
       * (Length - 1 = 0xffffff) in AddrRangeMax while keeping valid AddrRangeMin
       * and strict 16 MiB AddrLen = 0x1000000 (refs #36). */
      max_ok = (d->AddrRangeMax == (d->AddrRangeMin + 0xffffffULL)) ||
               (d->AddrRangeMax == (d->AddrRangeMin + 0x1000000ULL)) ||
               (d->AddrRangeMax == 0xffffffULL);
    }
    if (!hdr_ok || !base_ok || !max_ok) {
      GuLog("BAR0 GetBarAttributes descriptor invalid: attr_s=%#llx support=%#llx bar_base=%#llx bar_size=%#llx\n",
            (unsigned long long)s, (unsigned long long)support,
            (unsigned long long)Gu.bar_base, (unsigned long long)Gu.bar_size);
      if (d) {
        GuLog("BAR0 descriptor: Desc=%#x Len=%u ResType=%u Gen=%#x Spec=%#x Gran=%#llx Min=%#llx Max=%#llx Trans=%#llx AddrLen=%#llx\n",
              (unsigned)d->Desc, (unsigned)d->Len, (unsigned)d->ResType,
              (unsigned)d->GenFlag, (unsigned)d->SpecificFlag,
              (unsigned long long)d->AddrSpaceGranularity,
              (unsigned long long)d->AddrRangeMin,
              (unsigned long long)d->AddrRangeMax,
              (unsigned long long)d->AddrTranslationOffset,
              (unsigned long long)d->AddrLen);
      } else {
        GuLog("BAR0 descriptor: NULL\n");
      }
      s = EFI_UNSUPPORTED;
    }
    if (d && bs && bs->FreePool && bs->FreePool(d) != EFI_SUCCESS) {
      GuLog("BAR0 GetBarAttributes FreePool failed\n");
      s = EFI_DEVICE_ERROR;
    }
    return s;
  }
  if (d && bs && bs->FreePool) {
    (VOID)bs->FreePool(d);
  }
  if (s == EFI_UNSUPPORTED) {
    return GuValidateBar0ConfigAndPmcFallback(s) ? EFI_SUCCESS : EFI_UNSUPPORTED;
  }
  {
    UINT32 cfg[6] = {0};
    EFI_STATUS ps = Gu.pci->Pci.Read
                        ? Gu.pci->Pci.Read(Gu.pci, EfiPciIoWidthUint32, 0, 6, cfg)
                        : EFI_UNSUPPORTED;
    GuLog("BAR0 GetBarAttributes error: attr_s=%#llx support=%#llx bar_base=%#llx bar_size=%#llx pci_s=%#llx c4=%#x c5=%#x\n",
          (unsigned long long)s, (unsigned long long)support,
          (unsigned long long)Gu.bar_base, (unsigned long long)Gu.bar_size,
          (unsigned long long)ps, cfg[4], cfg[5]);
  }
  return s;
}
