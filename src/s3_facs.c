/* SPDX-License-Identifier: GPL-2.0-only */
#include "s3_facs.h"
#include "diag_decode.h"
#include "port.h"
#include "compat/compat.h"
#include <Protocol/PciRootBridgeIo.h>

typedef char gu_s3_ctx_size_assert[(sizeof(GU_S3_RESUME_CONTEXT) == GU_S3_CTX_V2_SIZE) ? 1 : -1];
typedef char gu_tramp_envelope_assert[(GU_TRAMP_ENVELOPE_SIZE == 0x0A00U && GU_TRAMP_FAR_JUMP_OFF == GU_TRAMP_ENVELOPE_SIZE) ? 1 : -1];
typedef char gu_tramp_mirror_gdt_assert[(GU_TRAMP_REAL_FACS_MIRROR_OFF + (28U * 4U) <= GU_TRAMP_RM_IDTR_OFF) ? 1 : -1];
typedef char gu_tramp_gdt_layout_assert[((GU_TRAMP_RM_IDTR_OFF + 8U <= GU_TRAMP_PM_GDTR_OFF) && (GU_TRAMP_PM_GDTR_OFF + 8U <= GU_TRAMP_GDT_BASE_OFF) && (GU_TRAMP_GDT_BASE_OFF + 40U <= GU_TRAMP_BRIDGE_TBL_OFF)) ? 1 : -1];
typedef char gu_tramp_bridge_tbl_assert[(GU_TRAMP_BRIDGE_TBL_OFF + ((GU_S3_MAX_BRIDGES + 1U) * GU_TRAMP_BRIDGE_ENTRY_SIZE) <= 4096U) ? 1 : -1];

static const EFI_GUID mAcpi20TableGuid = GU_EFI_ACPI_20_TABLE_GUID;
static const EFI_GUID mAcpi10TableGuid = GU_EFI_ACPI_10_TABLE_GUID;

static inline BOOLEAN GuCompareGuid(const EFI_GUID *g1, const EFI_GUID *g2) {
  const UINT32 *a = (const UINT32 *)g1;
  const UINT32 *b = (const UINT32 *)g2;
  return (a[0] == b[0] && a[1] == b[1] && a[2] == b[2] && a[3] == b[3]);
}

typedef struct {
  EFI_GUID guid;
  const char *label;
} GU_CONFIG_TABLE_GUID_ENTRY;

/* Standard EDK2 MdePkg / MdeModulePkg / UEFI Specification table GUIDs (read-only). */
static const GU_CONFIG_TABLE_GUID_ENTRY mConfigTableGuidLabels[] = {
  { GU_EFI_ACPI_20_TABLE_GUID, "ACPI_20" },
  { GU_EFI_ACPI_10_TABLE_GUID, "ACPI_10" },
  { { 0xeb9d2d31U, 0x2d88U, 0x11d3U, { 0x9aU, 0x16U, 0x00U, 0x90U, 0x27U, 0x3fU, 0xc1U, 0x4dU } }, "SMBIOS" },
  { { 0xf2fd1544U, 0x9794U, 0x4a2cU, { 0x99U, 0x2eU, 0xe5U, 0xbbU, 0xcfU, 0x20U, 0xe3U, 0x94U } }, "SMBIOS3" },
  { { 0x05ad34baU, 0x6f02U, 0x4214U, { 0x95U, 0x2eU, 0x4dU, 0xa0U, 0x39U, 0x8eU, 0x2bU, 0xb9U } }, "DXE_SERVICES" },
  { { 0x7739f24cU, 0x93d7U, 0x11d4U, { 0x9aU, 0x3aU, 0x00U, 0x90U, 0x27U, 0x3fU, 0xc1U, 0x4dU } }, "HOB_LIST" },
  { { 0x4c19049fU, 0x4137U, 0x4dd3U, { 0x9cU, 0x10U, 0x8bU, 0x97U, 0xa8U, 0x3fU, 0xfdU, 0xfaU } }, "MEM_TYPE_INFO" },
  { { 0x49152e77U, 0x1adaU, 0x4764U, { 0xb7U, 0xa2U, 0x7aU, 0xfeU, 0xfeU, 0xd9U, 0x5eU, 0x8bU } }, "DEBUG_IMAGE_INFO" },
  { { 0xdcfa911dU, 0x26ebU, 0x469fU, { 0xa2U, 0x20U, 0x38U, 0xb7U, 0xdcU, 0x46U, 0x12U, 0x20U } }, "MEM_ATTR_TABLE" },
  { { 0x880aaca3U, 0x4adcU, 0x4a04U, { 0x90U, 0x79U, 0xb7U, 0x47U, 0x34U, 0x08U, 0x25U, 0xe5U } }, "PROPERTIES_TABLE" },
  { { 0xeb66918aU, 0x7eefU, 0x402aU, { 0x84U, 0x2eU, 0x93U, 0x1dU, 0x21U, 0xc3U, 0x8aU, 0xe9U } }, "RT_PROPERTIES" },
  { { 0xb122a263U, 0x3661U, 0x4f68U, { 0x99U, 0x29U, 0x78U, 0xf8U, 0xb0U, 0xd6U, 0x21U, 0x80U } }, "ESRT" },
  { { 0x36122546U, 0xf7e7U, 0x4c8fU, { 0xbdU, 0x9bU, 0xebU, 0x85U, 0x25U, 0xb5U, 0x0cU, 0x0bU } }, "CONFORMANCE_PROFILES" },
  { { 0xeb9d2d2fU, 0x2d88U, 0x11d3U, { 0x9aU, 0x16U, 0x00U, 0x90U, 0x27U, 0x3fU, 0xc1U, 0x4dU } }, "MPS" },
  { { 0xeb9d2d32U, 0x2d88U, 0x11d3U, { 0x9aU, 0x16U, 0x00U, 0x90U, 0x27U, 0x3fU, 0xc1U, 0x4dU } }, "SAL" },
  { { 0xee4e5898U, 0x3914U, 0x4259U, { 0x9dU, 0x6eU, 0xdcU, 0x7bU, 0xd7U, 0x94U, 0x03U, 0xcfU } }, "LZMA_DECOMPRESS" },
  { { 0x060cc026U, 0x4c0dU, 0x4ddaU, { 0x8fU, 0x41U, 0x59U, 0x5fU, 0xefU, 0x00U, 0xa5U, 0x02U } }, "MEM_STATUS_CODE" },
  { { 0xb1b621d5U, 0xf19cU, 0x41a5U, { 0x83U, 0x0bU, 0xd9U, 0x15U, 0x2cU, 0x69U, 0xaaU, 0xe0U } }, "FDT" },
};

const char *GuConfigTableGuidLabel(IN CONST EFI_GUID *Guid OPTIONAL) {
  if (!Guid) {
    return NULL;
  }
  for (UINTN i = 0; i < (sizeof(mConfigTableGuidLabels) / sizeof(mConfigTableGuidLabels[0])); i++) {
    if (GuCompareGuid((const EFI_GUID *)Guid, &mConfigTableGuidLabels[i].guid)) {
      return mConfigTableGuidLabels[i].label;
    }
  }
  return NULL;
}

typedef struct {
  BOOLEAN installed;
  BOOLEAN applied;
  VOID *orig_rsdp;
  VOID *orig_rsdp_acpi10;
  VOID *orig_rsdp_acpi20;
  VOID *shadow_rsdp;
  VOID *high_acpi_page;
  EFI_PHYSICAL_ADDRESS high_acpi_phys;
  EFI_PHYSICAL_ADDRESS shadow_facs_phys;
  EFI_PHYSICAL_ADDRESS shadow_xsdt_phys;
  VOID *shadow_xsdt;
  UINTN shadow_xsdt_alloc_pages;
  EFI_PHYSICAL_ADDRESS trampoline_phys;
  EFI_PHYSICAL_ADDRESS telemetry_page_phys;
  VOID *low_trampoline;
  EFI_SYSTEM_TABLE *system_table;
  EFI_EXIT_BOOT_SERVICES orig_exit_boot_services;
  BOOLEAN hook_active;
  EFI_ACPI_S3_SAVE_PROTOCOL *acpi_s3_save_protocol;
  EFI_ACPI_S3_SAVE orig_s3_save;
  BOOLEAN s3_save_hook_active;
  UINT16 s3_save_call_count;
  UINT32 orig_waking_vector;
  UINT64 orig_xfirmware_waking_vector;
  BOOLEAN chain_mode;
  UINT32 chained_count;
  UINT8 *tail_trampoline;
  EFI_PHYSICAL_ADDRESS tail_trampoline_phys;
  UINT32 tail_wake_disp_off;
} GU_ACPI_SHADOW_CHAIN_STATE;

static GU_ACPI_SHADOW_CHAIN_STATE mShadowState = { 0 };

VOID GuAcpiSetChainMode(IN BOOLEAN Enable) {
  mShadowState.chain_mode = Enable;
  mShadowState.chained_count = 0;
  mShadowState.tail_trampoline = NULL;
  mShadowState.tail_trampoline_phys = 0;
  mShadowState.tail_wake_disp_off = 0;
  if (Enable) {
    mShadowState.installed = FALSE;
  }
}

static UINT8 GuAcpiCalcChecksum8(const VOID *Data, UINTN Length) {
  const UINT8 *bytes = (const UINT8 *)Data;
  UINT8 sum = 0;
  for (UINTN i = 0; i < Length; i++) {
    sum = (UINT8)(sum + bytes[i]);
  }
  return (UINT8)(0 - sum);
}

UINT32 GuAcpiApplyShadowConfigTable(VOID) {
  if (!mShadowState.installed || !mShadowState.system_table || !mShadowState.shadow_rsdp) return 0;
  EFI_SYSTEM_TABLE *st = mShadowState.system_table;
  UINT32 count = 0;
  for (UINTN i = 0; i < st->NumberOfTableEntries; i++) {
    if (GuCompareGuid(&st->ConfigurationTable[i].VendorGuid, &mAcpi20TableGuid) ||
        GuCompareGuid(&st->ConfigurationTable[i].VendorGuid, &mAcpi10TableGuid)) {
      st->ConfigurationTable[i].VendorTable = mShadowState.shadow_rsdp;
      count++;
    }
  }
  if (count > 0) {
    mShadowState.applied = TRUE;
  }
  return count;
}

UINT32 GuAcpiRestoreConfigTable(VOID) {
  if (!mShadowState.installed || !mShadowState.system_table ||
      (!mShadowState.orig_rsdp && !mShadowState.orig_rsdp_acpi10 && !mShadowState.orig_rsdp_acpi20)) return 0;
  EFI_SYSTEM_TABLE *st = mShadowState.system_table;
  UINT32 count = 0;
  for (UINTN i = 0; i < st->NumberOfTableEntries; i++) {
    if (GuCompareGuid(&st->ConfigurationTable[i].VendorGuid, &mAcpi20TableGuid)) {
      VOID *orig = mShadowState.orig_rsdp_acpi20 ? mShadowState.orig_rsdp_acpi20 : mShadowState.orig_rsdp;
      if (orig) {
        st->ConfigurationTable[i].VendorTable = orig;
        count++;
      }
    } else if (GuCompareGuid(&st->ConfigurationTable[i].VendorGuid, &mAcpi10TableGuid)) {
      VOID *orig = mShadowState.orig_rsdp_acpi10 ? mShadowState.orig_rsdp_acpi10 : mShadowState.orig_rsdp;
      if (orig) {
        st->ConfigurationTable[i].VendorTable = orig;
        count++;
      }
    }
  }
  mShadowState.applied = FALSE;
  return count;
}

EFI_STATUS EFIAPI GuHookedS3Save(
    IN EFI_ACPI_S3_SAVE_PROTOCOL *This,
    IN VOID *Context
) {
  mShadowState.s3_save_call_count++;

  if (mShadowState.low_trampoline != NULL) {
    volatile UINT16 *words = (volatile UINT16 *)((UINT8 *)mShadowState.low_trampoline + GU_TRAMP_RESTORED_COUNT_OFF);
    words[1] = mShadowState.s3_save_call_count; /* +0x502: S3SaveCount */
  }

  /*
   * PHASE 1 (Sandwich Pre-Call):
   * Revert SystemTable ConfigurationTable to RealRSDP so that AcpiS3SaveDxe
   * and SMM LockBox observe clean, genuine BIOS ACPI tables!
   */
  BOOLEAN was_applied = mShadowState.applied;
  GuAcpiRestoreConfigTable();

  EFI_STATUS Status = EFI_SUCCESS;
  if (mShadowState.orig_s3_save != NULL && (UINTN)mShadowState.orig_s3_save >= 4096U) {
    Status = mShadowState.orig_s3_save(This, Context);
  }

  /*
   * PHASE 2 (Sandwich Post-Call):
   * Only re-apply ShadowRSDP if it was previously applied!
   */
  if (was_applied) {
    GuAcpiApplyShadowConfigTable();
  }

  return Status;
}

EFI_STATUS EFIAPI GuHookedExitBootServices(
    IN EFI_HANDLE ImageHandle,
    IN UINTN MapKey
) {
  /*
   * PHASE 1 (Sandwich Pre-Call):
   * Revert SystemTable ConfigurationTable to RealRSDP so that firmware drivers,
   * SMM runtime handlers, and BIOS S3 state save observe clean, unmodified ACPI tables!
   * MANDATORY: ABSOLUTELY NO BootServices calls inside here (no Print, no CalculateCrc32, no Logging).
   */
  UINT32 restored_count = GuAcpiRestoreConfigTable();

  /* Record pre-call diagnostics in LowTrampoline buffer */
  if (mShadowState.low_trampoline != NULL) {
    volatile UINT16 *words = (volatile UINT16 *)((UINT8 *)mShadowState.low_trampoline + GU_TRAMP_RESTORED_COUNT_OFF);
    words[0] = (UINT16)restored_count; /* +0x500: RestoredCount (lower 16 bits) */
    /* words[1] (+0x502) preserves S3SaveCallCount */

    volatile UINT32 *dwords = (volatile UINT32 *)((UINT8 *)mShadowState.low_trampoline + GU_TRAMP_RESTORED_COUNT_OFF);
    dwords[1] = (UINT32)(UINTN)mShadowState.orig_rsdp; /* +0x504: Lower 32 bits of restored VendorTable ptr */

    volatile UINT16 *ebs_words = (volatile UINT16 *)((UINT8 *)mShadowState.low_trampoline + GU_TRAMP_EBS_CALL_COUNT_OFF);
    ebs_words[0]++; /* +0x508: EbsCallCount (lower 16 bits of +0x508) */
  }

  /* Call original firmware ExitBootServices */
  EFI_STATUS Status = EFI_SUCCESS;
  if (mShadowState.orig_exit_boot_services != NULL) {
    Status = mShadowState.orig_exit_boot_services(ImageHandle, MapKey);
  }

  /* Record post-call diagnostics in LowTrampoline buffer */
  if (mShadowState.low_trampoline != NULL) {
    volatile UINT16 *ebs_words = (volatile UINT16 *)((UINT8 *)mShadowState.low_trampoline + GU_TRAMP_EBS_CALL_COUNT_OFF);
    if (!EFI_ERROR(Status)) {
      ebs_words[1]++; /* +0x50A: EbsSuccessCount (upper 16 bits of +0x508) */
    }
    volatile UINT32 *dwords = (volatile UINT32 *)((UINT8 *)mShadowState.low_trampoline + GU_TRAMP_RESTORED_COUNT_OFF);
    dwords[3] = (UINT32)Status; /* +0x50C: EbsLastStatus */
  }

  /*
   * PHASE 2 (Sandwich Post-Call):
   * In v1.8.44: ONLY re-apply ShadowRSDP if ExitBootServices failed (e.g.
   * EFI_INVALID_PARAMETER retry by winload.efi after MapKey update).
   * If Status == EFI_SUCCESS, RealRSDP stays permanently in ConfigurationTable!
   * Windows winload.efi already captured ShadowRSDP prior to ExitBootServices.
   */
  if (EFI_ERROR(Status)) {
    GuAcpiApplyShadowConfigTable();
  }

  return Status;
}

EFI_STATUS GuAcpiInstallEbsHook(IN EFI_SYSTEM_TABLE *SystemTable) {
  if (!SystemTable || !SystemTable->BootServices) return EFI_INVALID_PARAMETER;
  if (!mShadowState.installed || mShadowState.hook_active) return EFI_SUCCESS;

  mShadowState.orig_exit_boot_services = SystemTable->BootServices->ExitBootServices;
  SystemTable->BootServices->ExitBootServices = GuHookedExitBootServices;

  if (SystemTable->BootServices->CalculateCrc32 != NULL) {
    SystemTable->BootServices->Hdr.CRC32 = 0;
    SystemTable->BootServices->CalculateCrc32(
        SystemTable->BootServices,
        SystemTable->BootServices->Hdr.HeaderSize,
        &SystemTable->BootServices->Hdr.CRC32
    );
  }

  mShadowState.hook_active = TRUE;
  GuLog("S3 Plan C: ExitBootServices Sandwich Hook installed (Orig=%#llx Hook=%#llx)\n",
        (unsigned long long)(UINTN)mShadowState.orig_exit_boot_services,
        (unsigned long long)(UINTN)GuHookedExitBootServices);
  return EFI_SUCCESS;
}

static BOOLEAN GuAcpiIsShadowRsdpPtr(const VOID *vt) {
  if (!vt) return FALSE;
  if (mShadowState.shadow_rsdp && vt == mShadowState.shadow_rsdp) return TRUE;
  if (mShadowState.shadow_xsdt_phys != 0 && (UINTN)vt >= 4096U) {
    const EFI_ACPI_2_0_ROOT_SYSTEM_DESCRIPTION_POINTER *r =
        (const EFI_ACPI_2_0_ROOT_SYSTEM_DESCRIPTION_POINTER *)vt;
    if (r->Signature == 0x2052545020445352ULL && r->Revision >= 2 &&
        r->XsdtAddress == (UINT64)mShadowState.shadow_xsdt_phys) {
      return TRUE;
    }
  }
  return FALSE;
}

static VOID GuAcpiRecordOrigRsdpSlots(EFI_SYSTEM_TABLE *st, const GU_ACPI_FACS_INFO *info) {
  if (!st || !info) return;
  if (info->config_table_acpi10_idx >= 0 &&
      (UINTN)info->config_table_acpi10_idx < st->NumberOfTableEntries) {
    VOID *vt = st->ConfigurationTable[info->config_table_acpi10_idx].VendorTable;
    if (vt && !GuAcpiIsShadowRsdpPtr(vt)) {
      mShadowState.orig_rsdp_acpi10 = vt;
    }
  }
  if (info->config_table_acpi20_idx >= 0 &&
      (UINTN)info->config_table_acpi20_idx < st->NumberOfTableEntries) {
    VOID *vt = st->ConfigurationTable[info->config_table_acpi20_idx].VendorTable;
    if (vt && !GuAcpiIsShadowRsdpPtr(vt)) {
      mShadowState.orig_rsdp_acpi20 = vt;
    }
  }
}

static BOOLEAN GuAcpiIsTelemetryPageMappedSafe(
    IN EFI_BOOT_SERVICES *bs,
    IN EFI_PHYSICAL_ADDRESS addr
) {
#ifdef GU_S3_HOST_TEST
  (void)bs;
  return addr != 0;
#else
  if (!bs || !bs->GetMemoryMap || !bs->AllocatePool || !bs->FreePool || addr == 0) {
    return FALSE;
  }
  UINTN map_sz = 0, map_key = 0, desc_sz = 0;
  UINT32 desc_ver = 0;
  EFI_STATUS ms = bs->GetMemoryMap(&map_sz, NULL, &map_key, &desc_sz, &desc_ver);
  if (ms != EFI_BUFFER_TOO_SMALL || desc_sz < sizeof(EFI_MEMORY_DESCRIPTOR) || map_sz == 0) {
    return FALSE;
  }
  map_sz += desc_sz * 8U;
  UINT8 *map_buf = NULL;
  if (EFI_ERROR(bs->AllocatePool(EfiBootServicesData, map_sz, (VOID **)&map_buf)) || !map_buf) {
    return FALSE;
  }
  BOOLEAN safe = FALSE;
  if (!EFI_ERROR(bs->GetMemoryMap(&map_sz, (EFI_MEMORY_DESCRIPTOR *)map_buf, &map_key, &desc_sz, &desc_ver))) {
    for (UINTN off = 0; off + desc_sz <= map_sz; off += desc_sz) {
      const EFI_MEMORY_DESCRIPTOR *d = (const EFI_MEMORY_DESCRIPTOR *)(map_buf + off);
      if (d->Type != EfiRuntimeServicesData) continue;
      if (d->NumberOfPages == 0 || d->PhysicalStart > 0xFFFFFFFFFFFFFFFFULL - (d->NumberOfPages * 4096ULL)) {
        continue;
      }
      UINT64 start = d->PhysicalStart;
      UINT64 end = start + (d->NumberOfPages * 4096ULL);
      if (addr >= start && addr + 4096ULL <= end) {
        safe = TRUE;
        break;
      }
    }
  }
  (VOID)bs->FreePool(map_buf);
  return safe;
#endif
}

EFI_STATUS GuAcpiUninstallEbsHook(IN EFI_SYSTEM_TABLE *SystemTable) {
  if (mShadowState.s3_save_hook_active && mShadowState.acpi_s3_save_protocol != NULL) {
    if (mShadowState.acpi_s3_save_protocol->S3Save == GuHookedS3Save) {
      mShadowState.acpi_s3_save_protocol->S3Save = mShadowState.orig_s3_save;
      mShadowState.s3_save_hook_active = FALSE;
    } else {
      GuLog("S3 Plan C: AcpiS3Save->S3Save was chained by another driver; leaving intact\n");
    }
  }

  if (mShadowState.hook_active && SystemTable && SystemTable->BootServices) {
    if (mShadowState.orig_exit_boot_services != NULL) {
      if (SystemTable->BootServices->ExitBootServices == GuHookedExitBootServices) {
        SystemTable->BootServices->ExitBootServices = mShadowState.orig_exit_boot_services;
        if (SystemTable->BootServices->CalculateCrc32 != NULL) {
          SystemTable->BootServices->Hdr.CRC32 = 0;
          SystemTable->BootServices->CalculateCrc32(
              SystemTable->BootServices,
              SystemTable->BootServices->Hdr.HeaderSize,
              &SystemTable->BootServices->Hdr.CRC32
          );
        }
        mShadowState.orig_exit_boot_services = NULL;
        mShadowState.hook_active = FALSE;
        GuLog("S3 Plan C: ExitBootServices Sandwich Hook uninstalled\n");
      } else {
        GuLog("S3 Plan C: ExitBootServices was chained by another driver; leaving intact\n");
      }
    } else {
      mShadowState.hook_active = FALSE;
    }
  }

  GuAcpiRestoreConfigTable();
  return EFI_SUCCESS;
}

static BOOLEAN GuidMatch(const EFI_GUID *a, const EFI_GUID *b) {
  const UINT8 *p1 = (const UINT8 *)a;
  const UINT8 *p2 = (const UINT8 *)b;
  for (UINTN i = 0; i < sizeof(EFI_GUID); i++) {
    if (p1[i] != p2[i]) return FALSE;
  }
  return TRUE;
}

/*
 * Host-Test & 64-bit safety helper:
 * In UEFI firmware, physical addresses are <= 4GB. In 64-bit host unit tests,
 * stack/heap pointers exceed 32 bits (>4GB). If addr32 is >= 1MB (not low trampoline memory)
 * and anchor pointer exceeds 4GB, merge upper 32 bits from anchor so pointers remain valid.
 */
static inline VOID *GuAcpiPaddrToPtr(UINT32 addr32, const VOID *anchor) {
  if (addr32 == 0) return NULL;
  UINTN addr = (UINTN)addr32;
#if defined(_WIN64) || defined(__x86_64__)
  if (addr32 >= 0x00100000ULL && anchor != NULL && (UINTN)anchor > 0xFFFFFFFFULL) {
    addr |= ((UINTN)anchor & ~0xFFFFFFFFULL);
  }
#endif
  return (VOID *)addr;
}

#ifdef GU_S3_HOST_TEST
VOID GuAcpiResetShadowStateForTest(VOID) {
  memset(&mShadowState, 0, sizeof(mShadowState));
}
#endif

EFI_STATUS GuAcpiLocateFadtAndFacs(
    IN EFI_SYSTEM_TABLE *SystemTable,
    OUT GU_ACPI_FACS_INFO *Info
) {
  if (!SystemTable || !Info) return EFI_INVALID_PARAMETER;
  memset(Info, 0, sizeof(GU_ACPI_FACS_INFO));

  static const EFI_GUID Acpi20Guid = GU_EFI_ACPI_20_TABLE_GUID;
  static const EFI_GUID Acpi10Guid = GU_EFI_ACPI_10_TABLE_GUID;

  EFI_ACPI_2_0_ROOT_SYSTEM_DESCRIPTION_POINTER *rsdp = NULL;

  /* 1. Search UEFI System Configuration Table for RSDP */
  Info->config_table_acpi20_idx = -1;
  Info->config_table_acpi10_idx = -1;

  for (UINTN i = 0; i < SystemTable->NumberOfTableEntries; i++) {
    if (GuidMatch(&SystemTable->ConfigurationTable[i].VendorGuid, &Acpi20Guid)) {
      if (Info->config_table_acpi20_idx < 0) {
        Info->config_table_acpi20_idx = (INTN)i;
        rsdp = (EFI_ACPI_2_0_ROOT_SYSTEM_DESCRIPTION_POINTER *)SystemTable->ConfigurationTable[i].VendorTable;
      }
    } else if (GuidMatch(&SystemTable->ConfigurationTable[i].VendorGuid, &Acpi10Guid)) {
      if (Info->config_table_acpi10_idx < 0) {
        Info->config_table_acpi10_idx = (INTN)i;
        if (!rsdp) {
          rsdp = (EFI_ACPI_2_0_ROOT_SYSTEM_DESCRIPTION_POINTER *)SystemTable->ConfigurationTable[i].VendorTable;
        }
      }
    }
  }

  /* Warm-Reset / Re-Entry Detection: ONLY recover orig_rsdp when ConfigurationTable points to our Shadow RSDP */
  if (rsdp != NULL && mShadowState.installed && mShadowState.orig_rsdp != NULL &&
      ((VOID *)rsdp == mShadowState.shadow_rsdp ||
       (mShadowState.shadow_xsdt_phys != 0 && rsdp->XsdtAddress == (UINT64)mShadowState.shadow_xsdt_phys))) {
    GuLog("GuAcpiLocateFadtAndFacs: Existing Shadow RSDP detected at %#llx; recovered Real RSDP at %#llx\n",
          (unsigned long long)(UINTN)rsdp, (unsigned long long)(UINTN)mShadowState.orig_rsdp);
    rsdp = (EFI_ACPI_2_0_ROOT_SYSTEM_DESCRIPTION_POINTER *)mShadowState.orig_rsdp;
  }

  if (!rsdp) {
    GuLog("GuAcpiLocateFadtAndFacs: ACPI RSDP not found in ConfigurationTable\n");
    return EFI_NOT_FOUND;
  }

  if (rsdp->Signature != GU_ACPI_RSDP_SIGNATURE) {
    GuLog("GuAcpiLocateFadtAndFacs: Invalid RSDP signature (%#llx)\n", (unsigned long long)rsdp->Signature);
    return EFI_UNSUPPORTED;
  }

  Info->rsdp = rsdp;
  Info->xsdt_fadt_index = -1;
  Info->rsdt_fadt_index = -1;

  EFI_ACPI_2_0_FIXED_ACPI_DESCRIPTION_TABLE *xsdt_fadt = NULL;
  EFI_PHYSICAL_ADDRESS xsdt_fadt_phys = 0;
  EFI_ACPI_2_0_FIXED_ACPI_DESCRIPTION_TABLE *rsdt_fadt = NULL;
  EFI_PHYSICAL_ADDRESS rsdt_fadt_phys = 0;

  /* 2. Traverse XSDT (64-bit table pointers) if ACPI 2.0+ */
  if (rsdp->Revision >= 2 && rsdp->XsdtAddress != 0) {
    EFI_ACPI_DESCRIPTION_HEADER *xsdt = (EFI_ACPI_DESCRIPTION_HEADER *)(UINTN)rsdp->XsdtAddress;
    if (xsdt && xsdt->Length >= sizeof(EFI_ACPI_DESCRIPTION_HEADER)) {
      Info->xsdt = xsdt;
      Info->xsdt_phys = (EFI_PHYSICAL_ADDRESS)rsdp->XsdtAddress;
      Info->xsdt_original_checksum = xsdt->Checksum;
      UINTN count = (xsdt->Length - sizeof(EFI_ACPI_DESCRIPTION_HEADER)) / sizeof(UINT64);
      UINT8 *entry_ptr = ((UINT8 *)xsdt) + sizeof(EFI_ACPI_DESCRIPTION_HEADER);
      for (UINTN i = 0; i < count; i++) {
        UINT64 table_phys = 0;
        memcpy(&table_phys, entry_ptr + i * sizeof(UINT64), sizeof(UINT64));
        EFI_ACPI_DESCRIPTION_HEADER *tbl = (EFI_ACPI_DESCRIPTION_HEADER *)(UINTN)table_phys;
        if (tbl && tbl->Signature == GU_ACPI_FADT_SIGNATURE) {
          xsdt_fadt = (EFI_ACPI_2_0_FIXED_ACPI_DESCRIPTION_TABLE *)tbl;
          xsdt_fadt_phys = (EFI_PHYSICAL_ADDRESS)table_phys;
          Info->xsdt_fadt_index = (INTN)i;
          break;
        }
      }
    }
  }

  /* 3. Traverse RSDT (32-bit table pointers) */
  if (rsdp->RsdtAddress != 0) {
    EFI_ACPI_DESCRIPTION_HEADER *rsdt = (EFI_ACPI_DESCRIPTION_HEADER *)GuAcpiPaddrToPtr(rsdp->RsdtAddress, rsdp);
    if (rsdt && rsdt->Length >= sizeof(EFI_ACPI_DESCRIPTION_HEADER)) {
      Info->rsdt = rsdt;
      Info->rsdt_phys = (EFI_PHYSICAL_ADDRESS)(UINTN)rsdt;
      Info->rsdt_original_checksum = rsdt->Checksum;
      UINTN count = (rsdt->Length - sizeof(EFI_ACPI_DESCRIPTION_HEADER)) / sizeof(UINT32);
      UINT8 *entry_ptr = ((UINT8 *)rsdt) + sizeof(EFI_ACPI_DESCRIPTION_HEADER);
      for (UINTN i = 0; i < count; i++) {
        UINT32 table_phys = 0;
        memcpy(&table_phys, entry_ptr + i * sizeof(UINT32), sizeof(UINT32));
        EFI_ACPI_DESCRIPTION_HEADER *tbl = (EFI_ACPI_DESCRIPTION_HEADER *)GuAcpiPaddrToPtr(table_phys, rsdp);
        if (tbl && tbl->Signature == GU_ACPI_FADT_SIGNATURE) {
          rsdt_fadt = (EFI_ACPI_2_0_FIXED_ACPI_DESCRIPTION_TABLE *)tbl;
          rsdt_fadt_phys = (EFI_PHYSICAL_ADDRESS)(UINTN)tbl;
          Info->rsdt_fadt_index = (INTN)i;
          break;
        }
      }
    }
  }

  /*
   * Plan B Warm-Reset / Re-Entry Detection:
   * If XSDT already points to a low-memory table (<1MB, e.g. Shadow FADT at 0x9E400),
   * or differs from RSDT's FADT, recover the true original Real FADT from RSDT!
   */
  EFI_ACPI_2_0_FIXED_ACPI_DESCRIPTION_TABLE *fadt = NULL;
  EFI_PHYSICAL_ADDRESS fadt_phys = 0;

  if (xsdt_fadt_phys != 0 && xsdt_fadt_phys < 0x00100000ULL && rsdt_fadt != NULL) {
    GuLog("GuAcpiLocateFadtAndFacs: Existing Shadow FADT detected in XSDT at %#llx; recovered Real FADT from RSDT at %#llx\n",
          (unsigned long long)xsdt_fadt_phys, (unsigned long long)rsdt_fadt_phys);
    fadt = rsdt_fadt;
    fadt_phys = rsdt_fadt_phys;
  } else if (rsdt_fadt != NULL) {
    /* Prefer RSDT's FADT since 32-bit BIOS always follows RSDT */
    fadt = rsdt_fadt;
    fadt_phys = rsdt_fadt_phys;
  } else if (xsdt_fadt != NULL) {
    fadt = xsdt_fadt;
    fadt_phys = xsdt_fadt_phys;
  }

  if (!fadt) {
    GuLog("GuAcpiLocateFadtAndFacs: FADT ('FACP') table not found in XSDT/RSDT\n");
    return EFI_NOT_FOUND;
  }

  Info->fadt = fadt;
  Info->fadt_phys = fadt_phys;
  Info->fadt_original_checksum = fadt->Header.Checksum;
  {
    UINT32 flags_end = (UINT32)((const UINT8 *)&fadt->Flags - (const UINT8 *)fadt + sizeof(fadt->Flags));
    if (fadt->Header.Length >= flags_end) {
      Info->fadt_flags = fadt->Flags;
      Info->s0ix_warning = ((fadt->Flags & GU_ACPI_FADT_FLAG_LOW_POWER_S0_IDLE) != 0U);
    }
  }

  /*
   * 4. Resolve active Real FACS address:
   * In normal boot, FirmwareCtrl points to Real FACS (e.g. 0xDC8BB000).
   * If XFirmwareCtrl is set and >= 0x00100000ULL, it could also point to Real FACS.
   * But if XFirmwareCtrl points to low memory (<1MB, e.g. 0x9E200 Shadow FACS from v1.8.37),
   * prefer FirmwareCtrl if it points to high memory (>= 1MB).
   */
  EFI_PHYSICAL_ADDRESS facs_phys = 0;
  if (fadt->FirmwareCtrl != 0 && (EFI_PHYSICAL_ADDRESS)fadt->FirmwareCtrl >= 0x00100000ULL) {
    facs_phys = (EFI_PHYSICAL_ADDRESS)(UINTN)GuAcpiPaddrToPtr(fadt->FirmwareCtrl, rsdp);
  } else if (fadt->Header.Length >= 140 && fadt->XFirmwareCtrl >= 0x00100000ULL) {
    facs_phys = (EFI_PHYSICAL_ADDRESS)fadt->XFirmwareCtrl;
  } else if (fadt->FirmwareCtrl != 0) {
    facs_phys = (EFI_PHYSICAL_ADDRESS)(UINTN)GuAcpiPaddrToPtr(fadt->FirmwareCtrl, rsdp);
  } else if (fadt->Header.Length >= 140 && fadt->XFirmwareCtrl != 0) {
    facs_phys = (EFI_PHYSICAL_ADDRESS)fadt->XFirmwareCtrl;
  }

  if (facs_phys == 0) {
    GuLog("GuAcpiLocateFadtAndFacs: FADT has NULL FirmwareCtrl / XFirmwareCtrl\n");
    return EFI_NOT_FOUND;
  }

  EFI_ACPI_2_0_FIRMWARE_ACPI_CONTROL_STRUCTURE *facs =
      (EFI_ACPI_2_0_FIRMWARE_ACPI_CONTROL_STRUCTURE *)(UINTN)facs_phys;

  if (facs->Signature != GU_ACPI_FACS_SIGNATURE) {
    GuLog("GuAcpiLocateFadtAndFacs: Invalid FACS signature at %#llx (%#x)\n",
          (unsigned long long)facs_phys, (unsigned)facs->Signature);
    return EFI_UNSUPPORTED;
  }

  /* Check if this FACS table was created by our driver during a previous warm boot */
  if (facs->Length >= 64) {
    UINT32 shadow_magic = 0;
    memcpy(&shadow_magic, facs->Reserved, sizeof(UINT32));
    if (shadow_magic == GU_SHADOW_FACS_SIGNATURE) {
      UINT64 orig_phys = 0;
      memcpy(&orig_phys, &facs->Reserved[4], sizeof(UINT64));
      if (orig_phys != 0) {
        EFI_ACPI_2_0_FIRMWARE_ACPI_CONTROL_STRUCTURE *true_real =
            (EFI_ACPI_2_0_FIRMWARE_ACPI_CONTROL_STRUCTURE *)(UINTN)orig_phys;
        if (true_real && true_real->Signature == GU_ACPI_FACS_SIGNATURE) {
          GuLog("GuAcpiLocateFadtAndFacs: Existing Shadow FACS detected at %#llx; recovered Real FACS at %#llx\n",
                (unsigned long long)facs_phys, (unsigned long long)orig_phys);
          facs = true_real;
          facs_phys = orig_phys;
        }
      }
    }
  }

  Info->real_facs = facs;
  Info->real_facs_phys = facs_phys;
  if (mShadowState.installed && mShadowState.orig_waking_vector != 0 &&
      facs->FirmwareWakingVector == (UINT32)(UINTN)mShadowState.low_trampoline) {
    Info->original_firmware_waking_vector = mShadowState.orig_waking_vector;
    Info->original_xfirmware_waking_vector = mShadowState.orig_xfirmware_waking_vector;
  } else {
    Info->original_firmware_waking_vector = facs->FirmwareWakingVector;
    if (facs->Length >= 32) {
      Info->original_xfirmware_waking_vector = facs->XFirmwareWakingVector;
    } else {
      Info->original_xfirmware_waking_vector = 0;
    }
  }
  Info->found = TRUE;

  return EFI_SUCCESS;
}

static UINT32 GuAcpiBuildTrampolineCodeChainEx(
    OUT UINT8 *Buffer,
    IN UINT32 BufferSize,
    IN EFI_PHYSICAL_ADDRESS TrampolinePhys,
    IN EFI_PHYSICAL_ADDRESS ContextPhys,
    IN EFI_PHYSICAL_ADDRESS ShadowFacsPhys,
    IN EFI_PHYSICAL_ADDRESS TelemetryPhys,
    IN EFI_PHYSICAL_ADDRESS GpuBar0Phys,
    IN UINT32 RootPortLinkReg,
    IN UINT32 GpuPmcsrReg,
    IN EFI_PHYSICAL_ADDRESS FwsecDmaPhys,
    IN CONST GU_S3_RESUME_CONTEXT *Context OPTIONAL,
    OUT UINT32 *OutWakeDispOff OPTIONAL
) {
  if (OutWakeDispOff) *OutWakeDispOff = 0U;
  if (!Buffer || BufferSize < (GU_TRAMP_BRIDGE_TBL_OFF + (GU_S3_MAX_BRIDGES + 1U) * GU_TRAMP_BRIDGE_ENTRY_SIZE)) return 0;
  /* Derive High ACPI base and target addresses */
  EFI_PHYSICAL_ADDRESS high_acpi_phys = (ShadowFacsPhys >= GU_HIGH_SHADOW_FACS_OFF) ?
      (ShadowFacsPhys - GU_HIGH_SHADOW_FACS_OFF) : ShadowFacsPhys;
#ifndef GU_S3_HOST_TEST
  if (ShadowFacsPhys > 0xFFFFFFFFULL - 0x0CULL ||
      TelemetryPhys > 0xFFFFFFFFULL ||
      GpuBar0Phys > 0xFFFFFFFFULL ||
      ContextPhys > 0xFFFFFFFFULL - 0x30000ULL ||
      FwsecDmaPhys > 0xFFFFFFFFULL) {
    GuLog("GuAcpiBuildTrampolineCodeEx: ERROR - 64-bit physical address exceeds 32-bit real-mode limit\n");
    return 0;
  }
#endif
  UINT32 shadow_wake_phys = (UINT32)(ShadowFacsPhys + 0x0C);
  UINT32 high_telem_dest = TelemetryPhys ? (UINT32)TelemetryPhys : (UINT32)(high_acpi_phys + 0x0500);
  UINT32 bar0_target = GpuBar0Phys ? (UINT32)GpuBar0Phys :
                       (Context && Context->bar_base) ? (UINT32)Context->bar_base : 0xFB000000U;
  UINT32 booter_dma = (Context && Context->booter_dma) ? (UINT32)Context->booter_dma :
                      (Gu.s3_booter_dma != 0) ? (UINT32)Gu.s3_booter_dma :
                      (ContextPhys ? (UINT32)(ContextPhys + 0x01000U) : 0x00021000U);
  UINT32 meta_dma = (Context && Context->meta_dma) ? (UINT32)Context->meta_dma :
                    (Gu.s3_meta_dma != 0) ? (UINT32)Gu.s3_meta_dma :
                    (ContextPhys ? (UINT32)(ContextPhys + 0x2A000U) : 0x0004A000U);
  UINT32 fwsec_dma = (FwsecDmaPhys != 0) ? (UINT32)FwsecDmaPhys :
                     (Gu.s3_fwsec_dma != 0) ? (UINT32)Gu.s3_fwsec_dma :
                     (ContextPhys ? (UINT32)(ContextPhys + 0x30000U) : 0xC7300000U);

  /* Resolve GPU BDF base (0xCF8 aligned to register 0), PCI VID/DID, and Chip ID (v1.9.0) */
  UINT32 gpu_bdf_base = 0x80000000U;
  if (Context && (Context->pci_cmd_port_addr & 0xFFFFFF00U) != 0U) {
    gpu_bdf_base = Context->pci_cmd_port_addr & ~0xFFU;
  } else if (Context && (Context->bus || Context->device || Context->function)) {
    gpu_bdf_base = 0x80000000U | ((UINT32)Context->bus << 16) | ((UINT32)Context->device << 11) | ((UINT32)Context->function << 8);
  } else if (GpuPmcsrReg >= 0x80000000U) {
    gpu_bdf_base = GpuPmcsrReg & 0xFFFFFF00U;
  }
  UINT8 gpu_bus = (UINT8)((gpu_bdf_base >> 16) & 0xFFU);

  UINT32 expected_pci_id = 0x268410DEU;
  if (Context && Context->pci_id) {
    expected_pci_id = (Context->pci_id > 0xFFFFU) ? Context->pci_id : ((Context->pci_id << 16) | 0x10DEU);
  } else if (Gu.device_id) {
    expected_pci_id = ((UINT32)Gu.device_id << 16) | 0x10DEU;
  }
  UINT32 expected_chip_id = (Context && Context->chip_id) ? Context->chip_id :
                            (Gu.chip_id ? Gu.chip_id : 0x192000A1U);

  /* Compute 16MB inclusive Root Port / Switch Memory Base/Limit window (Offset 0x20) from bar0_target (v1.9.0) */
  UINT32 mem_base_16  = (bar0_target >> 16) & 0xFFF0U;
  UINT32 mem_limit_16 = ((bar0_target + 0x00FFFFFFU) >> 16) & 0xFFF0U;
  UINT32 bridge_mem_win = (mem_limit_16 << 16) | mem_base_16;

  /* Resolve dynamic upstream PCI bridge chain (root -> leaf, max GU_S3_MAX_BRIDGES; no blind 0:3:1 fallback) */
  GU_S3_BRIDGE_DESC bridges[GU_S3_MAX_BRIDGES];
  memset(bridges, 0, sizeof(bridges));
  UINT32 bridge_count = 0;
  if (Context && Context->bridge_count > 0) {
    bridge_count = (Context->bridge_count <= GU_S3_MAX_BRIDGES) ? Context->bridge_count : GU_S3_MAX_BRIDGES;
    for (UINT32 k = 0; k < bridge_count; k++) {
      bridges[k] = Context->bridges[k];
    }
  } else if (RootPortLinkReg >= 0x80000000U) {
    bridge_count = 1U;
    bridges[0].bdf_base = RootPortLinkReg & 0xFFFFFF00U;
    bridges[0].bus_val  = ((UINT32)gpu_bus << 8) | ((UINT32)gpu_bus << 16);
    bridges[0].link_reg = RootPortLinkReg;
  } else if (gpu_bus > 0) {
    GuLog("GuAcpiBuildTrampolineCodeEx: ERROR - Refusing blind fallback for GPU bus %u with 0 bridges\n",
          (unsigned)gpu_bus);
    return 0;
  }

  /* Dynamic FWSEC & SEC2 Booter geometries (v1.9.0, defaults preserve verified AD102 v1.8.67 geometry) */
  UINT32 fw_imem_chunks = (Context && Context->fwsec_imem_chunks) ? Context->fwsec_imem_chunks :
                          (Gu.s3_fwsec_imem_size ? ((Gu.s3_fwsec_imem_size + 255U) / 256U) : 242U);
  UINT32 fw_dmem_chunks = (Context && Context->fwsec_dmem_chunks) ? Context->fwsec_dmem_chunks :
                          (Gu.s3_fwsec_dmem_size ? ((Gu.s3_fwsec_dmem_size + 255U) / 256U) : 14U);
  UINT32 fw_data_off    = (Context && Context->fwsec_data_off) ? Context->fwsec_data_off :
                          (Gu.s3_fwsec_data_off ? Gu.s3_fwsec_data_off : 0xF200U);
  UINT32 fw_sig_dmem    = (Context && Context->fwsec_sig_dmem) ? Context->fwsec_sig_dmem :
                          (Gu.s3_fwsec_pkc_off ? Gu.s3_fwsec_pkc_off : 0x0B24U);
  UINT32 fw_engine_mask = (Context && Context->fwsec_engine_mask) ? Context->fwsec_engine_mask :
                          (Gu.s3_fwsec_engine_mask ? Gu.s3_fwsec_engine_mask : 0x0400U);
  UINT32 fw_ucode_id    = (Context && Context->fwsec_ucode_id) ? Context->fwsec_ucode_id :
                          (Gu.s3_fwsec_ucode_id ? Gu.s3_fwsec_ucode_id : 9U);

  UINT32 bt_app_code_off = (Context && Context->booter_imem_chunks) ? Context->booter_app_code_off :
                           (Gu.s3_booter_app_code_size ? Gu.s3_booter_app_code_off : 256U);
  UINT32 bt_imem_chunks  = (Context && Context->booter_imem_chunks) ? Context->booter_imem_chunks :
                           (Gu.s3_booter_app_code_size ? ((Gu.s3_booter_app_code_size + 255U) / 256U) : 125U);
  UINT32 bt_os_data_off  = (Context && Context->booter_os_data_off) ? Context->booter_os_data_off :
                           (Gu.s3_booter_os_data_off ? Gu.s3_booter_os_data_off : 32256U);
  UINT32 bt_dmem_chunks  = (Context && Context->booter_dmem_chunks) ? Context->booter_dmem_chunks :
                           (Gu.s3_booter_os_data_size ? ((Gu.s3_booter_os_data_size + 255U) / 256U) : 96U);
  UINT32 bt_sig_dmem     = (Context && Context->booter_sig_dmem) ? Context->booter_sig_dmem :
                           (Gu.s3_booter_sig_dmem ? Gu.s3_booter_sig_dmem : 16U);
  UINT32 bt_engine_mask  = (Context && Context->booter_engine_mask) ? Context->booter_engine_mask :
                           (Gu.s3_booter_engine_id ? Gu.s3_booter_engine_id : 1U);
  UINT32 bt_ucode_id     = (Context && Context->booter_ucode_id) ? Context->booter_ucode_id :
                           (Gu.s3_booter_ucode_id ? Gu.s3_booter_ucode_id : 3U);

  /* Populate null-terminated Multi-Bridge Table at Buffer + GU_TRAMP_BRIDGE_TBL_OFF (0x0B40) */
  memset(Buffer + GU_TRAMP_BRIDGE_TBL_OFF, 0, (GU_S3_MAX_BRIDGES + 1U) * GU_TRAMP_BRIDGE_ENTRY_SIZE);
  for (UINT32 k = 0; k < bridge_count; k++) {
    UINT8 *be = Buffer + GU_TRAMP_BRIDGE_TBL_OFF + (k * GU_TRAMP_BRIDGE_ENTRY_SIZE);
    *(UINT32 *)(be + GU_TRAMP_BRIDGE_BDF_OFF) = bridges[k].bdf_base;
    *(UINT32 *)(be + GU_TRAMP_BRIDGE_BUS_OFF) = bridges[k].bus_val & 0x00FFFFFFU;
  }

  /* Pre-populate PCI probe addresses at GU_TRAMP_PCI_PROBE_ADDRS_OFF (probe direct parent bridge when present) */
  UINT32 *probe_addrs = (UINT32 *)(Buffer + GU_TRAMP_PCI_PROBE_ADDRS_OFF);
  if (bridge_count > 0) {
    UINT32 parent_idx = bridge_count - 1U;
    probe_addrs[0] = bridges[parent_idx].bdf_base | 0x00U;
    probe_addrs[1] = bridges[parent_idx].bdf_base | 0x04U;
    probe_addrs[2] = bridges[parent_idx].bdf_base | 0x18U;
    probe_addrs[3] = bridges[parent_idx].link_reg ? bridges[parent_idx].link_reg :
                     ((RootPortLinkReg >= 0x80000000U) ? RootPortLinkReg : (bridges[parent_idx].bdf_base | 0x10U));
  } else {
    probe_addrs[0] = gpu_bdf_base | 0x00U;
    probe_addrs[1] = gpu_bdf_base | 0x00U;
    probe_addrs[2] = gpu_bdf_base | 0x00U;
    probe_addrs[3] = gpu_bdf_base | 0x00U;
  }
  probe_addrs[4] = gpu_bdf_base | 0x00U;
  probe_addrs[5] = gpu_bdf_base | 0x04U;
  probe_addrs[6] = gpu_bdf_base | 0x10U;
  probe_addrs[7] = (GpuPmcsrReg >= 0x80000000U) ? GpuPmcsrReg : (gpu_bdf_base | 0x64U);

  /* Pre-populate GDT & IDTR descriptors at Buffer + GU_TRAMP_RM_IDTR_OFF (0x0900) (v1.8.59) */
  /* +0x0900: RM_IDTR (6 bytes) */
  Buffer[GU_TRAMP_RM_IDTR_OFF + 0] = 0xFF; Buffer[GU_TRAMP_RM_IDTR_OFF + 1] = 0x03; /* Limit = 0x03FF */
  Buffer[GU_TRAMP_RM_IDTR_OFF + 2] = 0x00; Buffer[GU_TRAMP_RM_IDTR_OFF + 3] = 0x00;
  Buffer[GU_TRAMP_RM_IDTR_OFF + 4] = 0x00; Buffer[GU_TRAMP_RM_IDTR_OFF + 5] = 0x00; /* Base = 0x00000000 */

  /* +0x0908: PM_GDTR (6 bytes) */
  *(UINT16 *)(Buffer + GU_TRAMP_PM_GDTR_OFF) = (UINT16)((5 * 8) - 1); /* Limit = 39 (0x0027) */
  *(UINT32 *)(Buffer + GU_TRAMP_PM_GDTR_OFF + 2) = (UINT32)(TrampolinePhys + GU_TRAMP_GDT_BASE_OFF); /* Base = TrampolinePhys + 0x0910 */

  /* +0x0910: GDT (5 descriptors = 40 bytes) */
  memset(Buffer + GU_TRAMP_GDT_BASE_OFF, 0, 8); /* Entry 0: 0x00 Null */

  /* Entry 1: 0x08 32-bit Flat Code (Base=0, Limit=4GB, G=1, D=1, P=1, DPL=0, Type=0x9A) */
  UINT8 *desc = Buffer + GU_TRAMP_GDT_BASE_OFF + 0x08;
  desc[0] = 0xFF; desc[1] = 0xFF; desc[2] = 0x00; desc[3] = 0x00;
  desc[4] = 0x00; desc[5] = 0x9A; desc[6] = 0xCF; desc[7] = 0x00;

  /* Entry 2: 0x10 32-bit Flat Data (Base=0, Limit=4GB, G=1, D=1, P=1, DPL=0, Type=0x92) */
  desc = Buffer + GU_TRAMP_GDT_BASE_OFF + 0x10;
  desc[0] = 0xFF; desc[1] = 0xFF; desc[2] = 0x00; desc[3] = 0x00;
  desc[4] = 0x00; desc[5] = 0x92; desc[6] = 0xCF; desc[7] = 0x00;

  /* Entry 3: 0x18 16-bit Code (Base=TrampolinePhys&0xFFFF0000, Limit=64KB, G=0, D=0, Type=0x9A) */
  UINT32 tramp_base16 = (UINT32)(TrampolinePhys & 0xFFFF0000ULL);
  desc = Buffer + GU_TRAMP_GDT_BASE_OFF + 0x18;
  desc[0] = 0xFF; desc[1] = 0xFF;
  desc[2] = (UINT8)(tramp_base16 & 0xFF);
  desc[3] = (UINT8)((tramp_base16 >> 8) & 0xFF);
  desc[4] = (UINT8)((tramp_base16 >> 16) & 0xFF);
  desc[5] = 0x9A; desc[6] = 0x00;
  desc[7] = (UINT8)((tramp_base16 >> 24) & 0xFF);

  /* Entry 4: 0x20 16-bit Data (Base=TrampolinePhys&0xFFFF0000, Limit=64KB, G=0, D=0, Type=0x92) */
  desc = Buffer + GU_TRAMP_GDT_BASE_OFF + 0x20;
  desc[0] = 0xFF; desc[1] = 0xFF;
  desc[2] = (UINT8)(tramp_base16 & 0xFF);
  desc[3] = (UINT8)((tramp_base16 >> 8) & 0xFF);
  desc[4] = (UINT8)((tramp_base16 >> 16) & 0xFF);
  desc[5] = 0x92; desc[6] = 0x00;
  desc[7] = (UINT8)((tramp_base16 >> 24) & 0xFF);

  UINT8 *e = Buffer + 0x000;

  *e++ = 0xFA; /* cli */
  *e++ = 0xFC; /* cld */
  *e++ = 0x8C; *e++ = 0xC8; /* mov ax, cs */
  *e++ = 0x8E; *e++ = 0xD8; /* mov ds, ax */
  *e++ = 0x89; *e++ = 0x26; *e++ = (UINT8)(GU_TRAMP_BIOS_SP_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_BIOS_SP_OFF >> 8); /* mov [GU_TRAMP_BIOS_SP_OFF], sp */
  *e++ = 0x8C; *e++ = 0x16; *e++ = (UINT8)(GU_TRAMP_BIOS_SS_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_BIOS_SS_OFF >> 8); /* mov [GU_TRAMP_BIOS_SS_OFF], ss */

  /* Set Telemetry Magic: mov dword [GU_TRAMP_MAGIC_OFF], 0x53335F54 ('S3_T') */
  *e++ = 0x66; *e++ = 0xC7; *e++ = 0x06; *e++ = (UINT8)(GU_TRAMP_MAGIC_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_MAGIC_OFF >> 8);
  *e++ = 0x54; *e++ = 0x5F; *e++ = 0x33; *e++ = 0x53;

  /* Telemetry Entry Checkpoint: mov word [GU_TRAMP_ENTRY_STATUS_OFF], 0xAA01 */
  *e++ = 0xC7; *e++ = 0x06; *e++ = (UINT8)(GU_TRAMP_ENTRY_STATUS_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_ENTRY_STATUS_OFF >> 8); *e++ = 0x01; *e++ = 0xAA;

  /* Probe loop: si=GU_TRAMP_PCI_PROBE_ADDRS_OFF, di=GU_TRAMP_PCI_PROBE_RAW_OFF, cx=8 */
  *e++ = 0xBE; *e++ = (UINT8)(GU_TRAMP_PCI_PROBE_ADDRS_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_PCI_PROBE_ADDRS_OFF >> 8); /* mov si, probe_addrs */
  *e++ = 0xBF; *e++ = (UINT8)(GU_TRAMP_PCI_PROBE_RAW_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_PCI_PROBE_RAW_OFF >> 8);     /* mov di, probe_raw */
  *e++ = 0xB9; *e++ = 0x08; *e++ = 0x00; /* mov cx, 8 */
  UINT8 *pci_loop_start = e;
  *e++ = 0x66; *e++ = 0x8B; *e++ = 0x04; /* mov eax, [si] */
  *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C; /* mov dx, 0x0CF8 */
  *e++ = 0x66; *e++ = 0xEF;             /* out dx, eax */
  *e++ = 0xBA; *e++ = 0xFC; *e++ = 0x0C; /* mov dx, 0x0CFC */
  *e++ = 0x66; *e++ = 0xED;             /* in eax, dx */
  *e++ = 0x66; *e++ = 0x89; *e++ = 0x05; /* mov [di], eax */
  *e++ = 0x83; *e++ = 0xC6; *e++ = 0x04; /* add si, 4 */
  *e++ = 0x83; *e++ = 0xC7; *e++ = 0x04; /* add di, 4 */
  *e++ = 0xE2;                           /* loop */
  INT8 loop_disp = (INT8)(pci_loop_start - (e + 1));
  *e++ = (UINT8)loop_disp;

  /*
   * Vendor-independent Upstream PCIe Bridge Chain Restore (v1.9.0):
   * Walks bridges Root -> Leaf in GU_TRAMP_BRIDGE_TBL_OFF (0x0B40), verifies Ven/DevID != 0xFFFFFFFF,
   * and restores expected Pri/Sec/Sub bus numbers at offset 0x18 preserving Latency Timer (bits 31:24).
   */
  if (bridge_count > 0) {
    *e++ = 0xBE; *e++ = (UINT8)(GU_TRAMP_BRIDGE_TBL_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_BRIDGE_TBL_OFF >> 8); /* mov si, bridge_tbl */
    UINT8 *rm_br_loop = e;
    *e++ = 0x66; *e++ = 0x8B; *e++ = 0x04;             /* mov eax, [si] (bdf_base) */
    *e++ = 0x66; *e++ = 0x85; *e++ = 0xC0;             /* test eax, eax */
    *e++ = 0x74;                                       /* jz .rm_bridges_done */
    UINT8 *rm_br_done_jmp = e++;
    *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C;             /* mov dx, 0x0CF8 */
    *e++ = 0x66; *e++ = 0xEF;                         /* out dx, eax */
    *e++ = 0xBA; *e++ = 0xFC; *e++ = 0x0C;             /* mov dx, 0x0CFC */
    *e++ = 0x66; *e++ = 0xED;                         /* in eax, dx */
    *e++ = 0x66; *e++ = 0x83; *e++ = 0xF8; *e++ = 0xFF; /* cmp eax, -1 */
    *e++ = 0x74;                                       /* je .rm_br_next */
    UINT8 *rm_br_skip_jmp = e++;
    *e++ = 0x66; *e++ = 0x8B; *e++ = 0x04;             /* mov eax, [si] */
    *e++ = 0xB0; *e++ = 0x18;                         /* mov al, 0x18 */
    *e++ = 0x66; *e++ = 0x89; *e++ = 0xC1;             /* mov ecx, eax */
    *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C;             /* mov dx, 0x0CF8 */
    *e++ = 0x66; *e++ = 0xEF;                         /* out dx, eax */
    *e++ = 0xBA; *e++ = 0xFC; *e++ = 0x0C;             /* mov dx, 0x0CFC */
    *e++ = 0x66; *e++ = 0xED;                         /* in eax, dx */
    *e++ = 0x66; *e++ = 0x25; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; *e++ = 0xFF; /* and eax, 0xFF000000 */
    *e++ = 0x66; *e++ = 0x0B; *e++ = 0x44; *e++ = 0x04; /* or eax, [si+4] */
    *e++ = 0x66; *e++ = 0x91;                         /* xchg eax, ecx */
    *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C;             /* mov dx, 0x0CF8 */
    *e++ = 0x66; *e++ = 0xEF;                         /* out dx, eax */
    *e++ = 0x66; *e++ = 0x91;                         /* xchg eax, ecx */
    *e++ = 0xBA; *e++ = 0xFC; *e++ = 0x0C;             /* mov dx, 0x0CFC */
    *e++ = 0x66; *e++ = 0xEF;                         /* out dx, eax */
    *rm_br_skip_jmp = (UINT8)(e - (rm_br_skip_jmp + 1));
    *e++ = 0x83; *e++ = 0xC6; *e++ = (UINT8)GU_TRAMP_BRIDGE_ENTRY_SIZE; /* add si, 16 */
    *e++ = 0xEB;                                       /* jmp short .rm_br_loop */
    e[0] = (UINT8)(rm_br_loop - (e + 1)); e++;
    *rm_br_done_jmp = (UINT8)(e - (rm_br_done_jmp + 1));
  }

  /* 2. Compact loop: probe GPU registers 45:0:0 into [0x0860..0x086C] */
  *e++ = 0xBE; *e++ = (UINT8)((GU_TRAMP_PCI_PROBE_ADDRS_OFF + 0x10U) & 0xFFU); *e++ = (UINT8)((GU_TRAMP_PCI_PROBE_ADDRS_OFF + 0x10U) >> 8); /* mov si, probe_addrs[4..7] */
  *e++ = 0xBF; *e++ = (UINT8)(GU_TRAMP_PCI_PROBE_POST_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_PCI_PROBE_POST_OFF >> 8);                         /* mov di, probe_post */
  *e++ = 0xB9; *e++ = 0x04; *e++ = 0x00; /* mov cx, 4 */
  UINT8 *pci_loop2_start = e;
  *e++ = 0x66; *e++ = 0x8B; *e++ = 0x04; /* mov eax, [si] */
  *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C; /* mov dx, 0x0CF8 */
  *e++ = 0x66; *e++ = 0xEF;             /* out dx, eax */
  *e++ = 0xBA; *e++ = 0xFC; *e++ = 0x0C; /* mov dx, 0x0CFC */
  *e++ = 0x66; *e++ = 0xED;             /* in eax, dx */
  *e++ = 0x66; *e++ = 0x89; *e++ = 0x05; /* mov [di], eax */
  *e++ = 0x83; *e++ = 0xC6; *e++ = 0x04; /* add si, 4 */
  *e++ = 0x83; *e++ = 0xC7; *e++ = 0x04; /* add di, 4 */
  *e++ = 0xE2;                           /* loop pci_loop2_start */
  INT8 loop2_disp = (INT8)(pci_loop2_start - (e + 1));
  *e++ = (UINT8)loop2_disp;

  /*
   * NOTE: Upstream Bridge offset 0x18 remains configured with active GPU routing
   * throughout 32-bit protected mode AND across handover to Windows OS (v1.9.0).
   */

  /*
   * 4. 16->32->16-Bit Flat Mode Bridge (v1.8.46 / v1.8.47 / v1.8.59):
   * Enables access to High Memory (HighAcpiPage > 1MB) for ShadowFACS waking vector
   * reading, 128-byte telemetry mirroring, and temporary BAR0 hardware rate-limiter unlock.
   */

  /* In 16-bit Real Mode: Load GDTR from CS:GU_TRAMP_PM_GDTR_OFF (v1.8.66) */
  *e++ = 0x2E; *e++ = 0x0F; *e++ = 0x01; *e++ = 0x16; *e++ = (UINT8)(GU_TRAMP_PM_GDTR_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_PM_GDTR_OFF >> 8); /* lgdt [cs:PM_GDTR] */

  /* Enter Protected Mode: CR0.PE = 1 */
  *e++ = 0x66; *e++ = 0x0F; *e++ = 0x20; *e++ = 0xC0; /* mov eax, cr0 */
  *e++ = 0x0C; *e++ = 0x01;                         /* or al, 1 */
  *e++ = 0x66; *e++ = 0x0F; *e++ = 0x22; *e++ = 0xC0; /* mov cr0, eax */

  /* Far jump to 32-bit flat code segment (CS=0x0008) */
  *e++ = 0x66; *e++ = 0xEA;                         /* jmp ptr16:32 */
  UINT8 *pm32_jmp_target = e;
  *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; /* placeholder dword offset */
  *e++ = 0x08; *e++ = 0x00;                         /* Selector 0x0008 */

  /* ==================== 32-BIT FLAT PROTECTED MODE (BITS 32) ==================== */
  UINT8 *pm32_start = e;
  UINT32 pm32_linear = (UINT32)(TrampolinePhys + (UINT32)(pm32_start - Buffer));
  *(UINT32 *)pm32_jmp_target = pm32_linear;

  /* Load 32-bit flat data selectors (0x0010): DS, ES, FS, GS, SS */
  *e++ = 0x66; *e++ = 0xB8; *e++ = 0x10; *e++ = 0x00; /* mov ax, 0x0010 */
  *e++ = 0x8E; *e++ = 0xD8;                         /* mov ds, ax */
  *e++ = 0x8E; *e++ = 0xC0;                         /* mov es, ax */
  *e++ = 0x8E; *e++ = 0xE0;                         /* mov fs, ax */
  *e++ = 0x8E; *e++ = 0xE8;                         /* mov gs, ax */
  *e++ = 0x8E; *e++ = 0xD0;                         /* mov ss, ax */

  /* Diagnostic Marker 0x324B4F21 ('!OK2') directly to HighAcpiPage + 0x500 (v1.8.46b) */
  *e++ = 0xC7; *e++ = 0x05;                         /* mov dword [disp32], imm32 */
  *(UINT32 *)e = high_telem_dest; e += 4;
  *e++ = 0x21; *e++ = 0x4F; *e++ = 0x4B; *e++ = 0x32; /* 0x324B4F21 ('!OK2') */

  /* Load Real-Mode IDTR (Limit=0x3FF, Base=0) while in 32-bit mode (TrampolinePhys + GU_TRAMP_RM_IDTR_OFF = 0x0900) */
  *e++ = 0x0F; *e++ = 0x01; *e++ = 0x1D;             /* lidt [disp32] */
  *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_RM_IDTR_OFF); e += 4; /* TrampolinePhys + 0x0900 */

  /* Task (a): Read real Windows waking vector from ShadowFACS + 0x0C */
  *e++ = 0x8B; *e++ = 0x35;                         /* mov esi, [disp32] */
  if (OutWakeDispOff) {
    *OutWakeDispOff = (UINT32)(e - Buffer);
  }
  *(UINT32 *)e = shadow_wake_phys; e += 4;

  /* Check for zero vector and fallback to HalpRMStub (0x00001000) */
  *e++ = 0x85; *e++ = 0xF6;                         /* test esi, esi */
  *e++ = 0x75; *e++ = 0x05;                         /* jnz .have_vec32 */
  *e++ = 0xBE; *e++ = 0x00; *e++ = 0x10; *e++ = 0x00; *e++ = 0x00; /* mov esi, 0x00001000 */

  /* Save captured vector to TrampolinePhys + GU_TRAMP_CAPTURED_VEC_OFF (0x0814) */
  *e++ = 0x89; *e++ = 0x35;                         /* mov [disp32], esi */
  *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_CAPTURED_VEC_OFF); e += 4;

  /* Convert linear ESI into Segment:Offset */
  *e++ = 0x89; *e++ = 0xF0;                         /* mov eax, esi */
  *e++ = 0x83; *e++ = 0xE0; *e++ = 0x0F;             /* and eax, 0x0F (Offset = AX & 0x0F) */
  *e++ = 0xC1; *e++ = 0xEE; *e++ = 0x04;             /* shr esi, 4    (Segment = ESI >> 4) */

  /* Pack Segment:Offset into EAX: Offset in low 16, Segment in high 16 */
  *e++ = 0xC1; *e++ = 0xE6; *e++ = 0x10;             /* shl esi, 16 */
  *e++ = 0x09; *e++ = 0xF0;                         /* or eax, esi */

  /* Store far pointer into TrampolinePhys + GU_TRAMP_FAR_JUMP_OFF (0x0800) and Telemetry + GU_TRAMP_TARGET_PTR_OFF (0x0818) */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_FAR_JUMP_OFF); e += 4; /* mov [TrampolinePhys+0x0800], eax */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_TARGET_PTR_OFF); e += 4; /* mov [TrampolinePhys+0x0818], eax */

  /* Write Exit Checkpoint 0xAA02 to TrampolinePhys + GU_TRAMP_EXIT_STATUS_OFF (0x0812) BEFORE telemetry copy */
  *e++ = 0x66; *e++ = 0xC7; *e++ = 0x05;             /* mov word [disp32], 0xAA02 */
  *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_EXIT_STATUS_OFF); e += 4;
  *e++ = 0x02; *e++ = 0xAA;

  /* Task (b): Copy 31 DWORDs (+0x0A04..+0x0A7F) to TelemetryPage + 0x04, preserving +0x00 */
  *e++ = 0xBE;                                       /* mov esi, imm32 */
  *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_RESTORED_RSDP_OFF); e += 4;
  *e++ = 0xBF;                                       /* mov edi, imm32 */
  *(UINT32 *)e = (UINT32)(high_telem_dest + 0x04); e += 4;
  *e++ = 0xB9; *e++ = 0x1F; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 31 (124 bytes) */
  *e++ = 0xFC;                                       /* cld */
  *e++ = 0xF3; *e++ = 0xA5;                         /* rep movsd */

  /* ==================== S3 WAKE HARDWARE UNLOCK VIA TEMPORARY BAR0 (v1.8.47) ==================== */
  /* Record target BAR0 address at high_telem_dest + 0x8C */
  *e++ = 0xC7; *e++ = 0x05;
  *(UINT32 *)e = (UINT32)(high_telem_dest + 0x8C); e += 4;
  *(UINT32 *)e = bar0_target; e += 4;

  /* 1 & 2. Arm all Upstream Bridges (Root -> Leaf): save Cmd(0x04)/Mem(0x20), enable MSE|BME, set 16MB inclusive BAR0 Window (v1.9.0) */
  if (bridge_count > 0) {
    *e++ = 0xBE; *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_BRIDGE_TBL_OFF); e += 4; /* mov esi, bridge_tbl */
    UINT8 *pm_br_arm_loop = e;
    *e++ = 0x8B; *e++ = 0x3E;                         /* mov edi, [esi] (bdf_base) */
    *e++ = 0x85; *e++ = 0xFF;                         /* test edi, edi */
    *e++ = 0x74;                                       /* jz .pm_br_arm_done */
    UINT8 *pm_br_arm_done = e++;

    *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C; *e++ = 0x00; *e++ = 0x00; /* mov edx, 0x0CF8 */
    *e++ = 0x89; *e++ = 0xF8;                         /* mov eax, edi */
    *e++ = 0xEF;                                       /* out dx, eax */
    *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
    *e++ = 0xED;                                       /* in eax, dx */
    *e++ = 0x83; *e++ = 0xF8; *e++ = 0xFF;             /* cmp eax, -1 */
    *e++ = 0x74;                                       /* je .pm_br_arm_next */
    UINT8 *pm_br_arm_skip = e++;

    *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
    *e++ = 0x89; *e++ = 0xF8;                         /* mov eax, edi */
    *e++ = 0x0C; *e++ = 0x04;                         /* or al, 0x04 */
    *e++ = 0xEF;                                       /* out dx, eax */
    *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
    *e++ = 0xED;                                       /* in eax, dx */
    *e++ = 0x89; *e++ = 0x46; *e++ = (UINT8)GU_TRAMP_BRIDGE_SAVED_CMD_OFF; /* mov [esi + 8], eax */
    *e++ = 0x0C; *e++ = 0x06;                         /* or al, 0x06 (MSE | BME) */
    *e++ = 0xEF;                                       /* out dx, eax */

    *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
    *e++ = 0x89; *e++ = 0xF8;                         /* mov eax, edi */
    *e++ = 0x0C; *e++ = 0x20;                         /* or al, 0x20 */
    *e++ = 0xEF;                                       /* out dx, eax */
    *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
    *e++ = 0xED;                                       /* in eax, dx */
    *e++ = 0x89; *e++ = 0x46; *e++ = (UINT8)GU_TRAMP_BRIDGE_SAVED_MEM_OFF; /* mov [esi + 12], eax */
    *e++ = 0xB8; *(UINT32 *)e = bridge_mem_win; e += 4; /* mov eax, bridge_mem_win */
    *e++ = 0xEF;                                       /* out dx, eax */

    *pm_br_arm_skip = (UINT8)(e - (pm_br_arm_skip + 1));
    *e++ = 0x83; *e++ = 0xC6; *e++ = (UINT8)GU_TRAMP_BRIDGE_ENTRY_SIZE; /* add esi, 16 */
    *e++ = 0xEB;                                       /* jmp short .pm_br_arm_loop */
    e[0] = (UINT8)(pm_br_arm_loop - (e + 1)); e++;
    *pm_br_arm_done = (UINT8)(e - (pm_br_arm_done + 1));

    /* Mirror direct parent bridge Cmd/Mem into telemetry +0xB0 / +0xB4 */
    UINT32 parent_tbl_off = (bridge_count - 1U) * GU_TRAMP_BRIDGE_ENTRY_SIZE;
    *e++ = 0xA1; *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_BRIDGE_TBL_OFF + parent_tbl_off + GU_TRAMP_BRIDGE_SAVED_CMD_OFF); e += 4;
    *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_RP_CMD_BEFORE_OFF); e += 4;
    *e++ = 0xA1; *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_BRIDGE_TBL_OFF + parent_tbl_off + GU_TRAMP_BRIDGE_SAVED_MEM_OFF); e += 4;
    *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_RP_MEM_BEFORE_OFF); e += 4;
  }

  /* 3. Assign GPU BAR0 = bar0_target (gpu_bdf_base | 0x10) */
  *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C; *e++ = 0x00; *e++ = 0x00; /* mov edx, 0x0CF8 */
  *e++ = 0xB8; *(UINT32 *)e = (gpu_bdf_base | 0x10U); e += 4;
  *e++ = 0xEF;                                       /* out dx, eax */
  *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
  *e++ = 0xED;                                       /* in eax, dx */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xBC); e += 4; /* mov [dest+0xBC], eax (save gpu_bar0) */
  *e++ = 0xB8; *(UINT32 *)e = bar0_target; e += 4;   /* mov eax, bar0_target */
  *e++ = 0xEF;                                       /* out dx, eax */

  /* 4. Enable GPU Command Memory Space Enable (bit 1) + Bus Master Enable (bit 2) (gpu_bdf_base | 0x04) */
  *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
  *e++ = 0xB8; *(UINT32 *)e = (gpu_bdf_base | 0x04U); e += 4;
  *e++ = 0xEF;                                       /* out dx, eax */
  *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
  *e++ = 0xED;                                       /* in eax, dx */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xB8); e += 4; /* mov [dest+0xB8], eax (save gpu_cmd) */
  *e++ = 0x0C; *e++ = 0x06;                         /* or al, 0x06 (MSE | BME) */
  *e++ = 0xEF;                                       /* out dx, eax */

  /* 5. MMIO Operations via Base in EBX */
  *e++ = 0xBB; *(UINT32 *)e = bar0_target; e += 4;   /* mov ebx, bar0_target */

  /* Read Chip ID from BAR0 + 0x00 */
  *e++ = 0x8B; *e++ = 0x03;                         /* mov eax, [ebx] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0x88); e += 4; /* mov [dest+0x88], eax */

  /* Check for unmapped MMIO (0xFFFFFFFF or 0xBADFxxxx) */
  *e++ = 0x83; *e++ = 0xF8; *e++ = 0xFF;             /* cmp eax, -1 (0xFFFFFFFF) */
  UINT8 *fault_jmp1 = e;
  *e++ = 0x0F; *e++ = 0x84; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; /* jz near .fault */

  *e++ = 0x89; *e++ = 0xC2;                         /* mov edx, eax */
  *e++ = 0xC1; *e++ = 0xEA; *e++ = 0x10;             /* shr edx, 16 */
  *e++ = 0x81; *e++ = 0xFA; *e++ = 0xDF; *e++ = 0xBA; *e++ = 0x00; *e++ = 0x00; /* cmp edx, 0x0000BADF */
  UINT8 *fault_jmp2 = e;
  *e++ = 0x0F; *e++ = 0x84; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; /* jz near .fault */

  UINT8 *skip_fault_jmp = NULL;
  if (Context && Context->is_turing) {
    /* ==================== TURING READ-ONLY S3 WAKE PROBE (test/turing-s3, refs #58) ====================
     * Zero GPU writes, zero Falcon resets, zero BCR_CTRL writes, zero FLR, zero TPC topology changes.
     * Captures Turing FEAT registers + WPR2/GFW/LMR/SEC2/GSP status into +0x80..+0xEF (mirrored to low RAM). */
    static const struct { UINT32 reg; UINT32 dst; } tu_reads[] = {
      { 0x00409664U, GU_TELEM_SS0_BEFORE_OFF },        /* +0x90: TU_FEAT_SS0 */
      { 0x0040966CU, GU_TELEM_SS1_BEFORE_OFF },        /* +0x94: TU_FEAT_SS1 */
      { 0x00409660U, GU_TELEM_PLM_BEFORE_OFF },        /* +0x98: TU_FEAT_PLM */
      { 0x00409668U, GU_TELEM_READOUT_BEFORE_OFF },    /* +0x9C: TU_FEAT_READOUT */
      { 0x001FA824U, GU_TELEM_SS0_AFTER_OFF },         /* +0xA0: WPR2_LO */
      { 0x001FA828U, GU_TELEM_SS1_AFTER_OFF },         /* +0xA4: WPR2_HI */
      { 0x00118234U, GU_TELEM_READOUT_AFTER_OFF },     /* +0xA8: GFW_BOOT */
      { 0x00100CE0U, GU_TELEM_PLM_AFTER_OFF },         /* +0xAC: MMU_LMR */
      { 0x00000200U, GU_TELEM_PMC_ENABLE_OFF },        /* +0xC0: PMC_ENABLE */
      { 0x008403C0U, GU_TELEM_SEC2_RESET_OFF },        /* +0xC4: SEC2_RESET */
      { 0x008400F4U, GU_TELEM_SEC2_HWCFG2_OFF },       /* +0xC8: SEC2_HWCFG2 */
      { 0x00840100U, GU_TELEM_FALCON2_BCR_OFF },       /* +0xCC: SEC2_CPUCTL */
      { 0x001100F4U, GU_TELEM_SEC2_CPUCTL_POST_OFF },  /* +0xD0: GSP_HWCFG2 */
      { 0x00110100U, GU_TELEM_FALCON2_BCR_POST_OFF },  /* +0xD4: GSP_CPUCTL */
      { 0x00110040U, GU_TELEM_BOOTER_CPUCTL_POST_OFF },/* +0xD8: GSP_MAILBOX0 */
      { 0x00840040U, GU_TELEM_BOOTER_MARKER_POST_OFF },/* +0xDC: SEC2_MAILBOX0 */
      { 0x00000600U, GU_TELEM_POST_FLR_WPR2_OFF },     /* +0xE0: PMC_DEVICE_ENABLE */
      { 0x00110094U, GU_TELEM_POST_FLR_SS0_OFF },      /* +0xE4: GSP_DEBUGINFO */
      { 0x00840094U, GU_TELEM_POST_FLR_SS1_OFF },      /* +0xE8: SEC2_DEBUGINFO */
      { 0x00840008U, GU_TELEM_POST_FLR_PLM_OFF },      /* +0xEC: SEC2_IRQSTAT */
    };
    *e++ = 0xC7; *e++ = 0x05; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_UNLOCK_STATUS_OFF); e += 4;
    *(UINT32 *)e = GU_TELEM_STATUS_TURING_PROBE; e += 4; /* mov dword [dest+0x84], 4 */
    for (UINTN ri = 0; ri < sizeof(tu_reads) / sizeof(tu_reads[0]); ri++) {
      *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = tu_reads[ri].reg; e += 4; /* mov eax, [ebx + reg] */
      *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + tu_reads[ri].dst); e += 4; /* mov [dest+dst], eax */
    }
    skip_fault_jmp = e;
    *e++ = 0xEB; *e++ = 0x00;                       /* jmp short .common_teardown */
  } else {

  /* ==================== PRE-FWSEC GFW-BOOT / VRAM GATE (v1.9.0) ==================== */
  /* Bounded Port-0x80-paced wait (~2 s max) until (BAR0+0x118234 & 0xFF) == 0xFF && (BAR0+0x100CE0) != 0 */
  *e++ = 0xB9; *(UINT32 *)e = 2000000U; e += 4;                /* mov ecx, 2000000 */
  UINT8 *gfw_gate_loop = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00118234U; e += 4; /* mov eax, [ebx + 0x00118234] */
  *e++ = 0x83; *e++ = 0xF8; *e++ = 0xFF;                        /* cmp eax, -1 */
  *e++ = 0x74;                                                  /* je .gfw_gate_next */
  UINT8 *gfw_gate_next1 = e++;
  *e++ = 0x3C; *e++ = 0xFF;                                     /* cmp al, 0xFF */
  *e++ = 0x75;                                                  /* jne .gfw_gate_next */
  UINT8 *gfw_gate_next2 = e++;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00100CE0U; e += 4; /* mov eax, [ebx + 0x00100CE0] */
  *e++ = 0x85; *e++ = 0xC0;                                     /* test eax, eax */
  *e++ = 0x74;                                                  /* jz .gfw_gate_next */
  UINT8 *gfw_gate_next3 = e++;
  *e++ = 0x83; *e++ = 0xF8; *e++ = 0xFF;                        /* cmp eax, -1 */
  *e++ = 0x75;                                                  /* jne .gfw_gate_done */
  UINT8 *gfw_gate_done = e++;
  *gfw_gate_next1 = (UINT8)(e - (gfw_gate_next1 + 1));
  *gfw_gate_next2 = (UINT8)(e - (gfw_gate_next2 + 1));
  *gfw_gate_next3 = (UINT8)(e - (gfw_gate_next3 + 1));
  *e++ = 0xE4; *e++ = 0x80;                                     /* in al, 0x80 (~1 us hardware pacing) */
  *e++ = 0x49;                                                  /* dec ecx */
  *e++ = 0x75;                                                  /* jnz .gfw_gate_loop */
  e[0] = (UINT8)(gfw_gate_loop - (e + 1)); e++;
  *gfw_gate_done = (UINT8)(e - (gfw_gate_done + 1));

  /* ==================== GSP FWSEC-FRTS SEQUENCE (v1.8.64) ==================== */
  /* 1. GSP Engine Reset & Scrub Cycle (unlock_610.c:474-482) */
  /* Assert GSP reset: Read 0x001103C0, or al, 1, write back */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001103C0U; e += 4; /* mov eax, [ebx + 0x001103C0] */
  *e++ = 0x0C; *e++ = 0x01;                                     /* or al, 0x01 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x001103C0U; e += 4; /* mov [ebx + 0x001103C0], eax */

  /* 10 dummy reads of 0x001103C0 */
  *e++ = 0x31; *e++ = 0xC9;                         /* xor ecx, ecx */
  *e++ = 0xB1; *e++ = 0x0A;                         /* mov cl, 10 */
  UINT8 *gsp_dummy1 = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001103C0U; e += 4; /* mov eax, [ebx + 0x001103C0] */
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_dummy1 */
  e[0] = (UINT8)(gsp_dummy1 - (e + 1)); e++;

  /* Poll reset assert: [ebx + 0x001103C0] & 1 == 1 */
  *e++ = 0xB1; *e++ = 0x64;                         /* mov cl, 100 */
  UINT8 *gsp_assert_poll = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001103C0U; e += 4; /* mov eax, [ebx + 0x001103C0] */
  *e++ = 0xA8; *e++ = 0x01;                                     /* test al, 0x01 */
  *e++ = 0x75;                                                 /* jnz .gsp_assert_done */
  UINT8 *gsp_assert_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_assert_poll */
  e[0] = (UINT8)(gsp_assert_poll - (e + 1)); e++;
  *gsp_assert_break = (UINT8)(e - (gsp_assert_break + 1));

  /* Release reset: read 0x001103C0, and al, ~1, write back */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001103C0U; e += 4; /* mov eax, [ebx + 0x001103C0] */
  *e++ = 0x24; *e++ = 0xFE;                                     /* and al, 0xFE */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x001103C0U; e += 4; /* mov [ebx + 0x001103C0], eax */

  /* 10 dummy reads of 0x001103C0 */
  *e++ = 0xB1; *e++ = 0x0A;                         /* mov cl, 10 */
  UINT8 *gsp_dummy2 = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001103C0U; e += 4; /* mov eax, [ebx + 0x001103C0] */
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_dummy2 */
  e[0] = (UINT8)(gsp_dummy2 - (e + 1)); e++;

  /* Poll reset release: [ebx + 0x001103C0] & 1 == 0 */
  *e++ = 0xB1; *e++ = 0x64;                         /* mov cl, 100 */
  UINT8 *gsp_rel_poll = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001103C0U; e += 4; /* mov eax, [ebx + 0x001103C0] */
  *e++ = 0xA8; *e++ = 0x01;                                     /* test al, 0x01 */
  *e++ = 0x74;                                                 /* jz .gsp_rel_done */
  UINT8 *gsp_rel_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_rel_poll */
  e[0] = (UINT8)(gsp_rel_poll - (e + 1)); e++;
  *gsp_rel_break = (UINT8)(e - (gsp_rel_break + 1));

  /* Poll 0x001100F4 Bit 12 (Scrubbing Active) == 0 (unlock_610.c:480) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *gsp_scrub_poll = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001100F4U; e += 4; /* mov eax, [ebx + 0x001100F4] */
  *e++ = 0xA9; *e++ = 0x00; *e++ = 0x10; *e++ = 0x00; *e++ = 0x00; /* test eax, 0x00001000 */
  *e++ = 0x74;                                                 /* jz .gsp_scrub_done */
  UINT8 *gsp_scrub_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_scrub_poll */
  e[0] = (UINT8)(gsp_scrub_poll - (e + 1)); e++;
  *gsp_scrub_break = (UINT8)(e - (gsp_scrub_break + 1));

  /* 2. Switch GSP Falcon out of Boot-ROM mode: write 0 to FALCON2_BCR (BAR0 + 0x00111668) (unlock_610.c:491) */
  *e++ = 0x31; *e++ = 0xC0;                                     /* xor eax, eax */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00111668U; e += 4; /* mov [ebx + 0x00111668], eax */

  /* Poll [ebx + 0x00111668] & 0x11 == 1 with bounded timeout (50,000 iterations) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *gsp_bcr_poll = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00111668U; e += 4; /* mov eax, [ebx + 0x00111668] */
  *e++ = 0x89; *e++ = 0xC2;                                     /* mov edx, eax */
  *e++ = 0x80; *e++ = 0xE2; *e++ = 0x11;                         /* and dl, 0x11 */
  *e++ = 0x80; *e++ = 0xFA; *e++ = 0x01;                         /* cmp dl, 0x01 */
  *e++ = 0x74;                                                 /* jz .gsp_bcr_done */
  UINT8 *gsp_bcr_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_bcr_poll */
  e[0] = (UINT8)(gsp_bcr_poll - (e + 1)); e++;
  *gsp_bcr_break = (UINT8)(e - (gsp_bcr_break + 1));

  /* Write Chip-ID to 0x00110084 (unlock_610.c:499) */
  *e++ = 0x8B; *e++ = 0x03;                                     /* mov eax, [ebx] */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00110084U; e += 4; /* mov [ebx + 0x00110084], eax */

  /* 3. GSP FBIF Trans Enable & Setup (unlock_610.c:651-657) */
  /* [ebx + 0x00110624] |= 0x80 */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00110624U; e += 4; /* mov eax, [ebx + 0x00110624] */
  *e++ = 0x0C; *e++ = 0x80;                                     /* or al, 0x80 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00110624U; e += 4; /* mov [ebx + 0x00110624], eax */

  /* Clear GSP Falcon IRQ Status: [ebx + 0x0011010C] = 0 */
  *e++ = 0x31; *e++ = 0xC0;                                     /* xor eax, eax */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x0011010CU; e += 4; /* mov [ebx + 0x0011010C], eax */

  /* FBIF Trans Mode: [ebx + 0x00110600] = ([ebx + 0x00110600] & ~7) | 5 */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00110600U; e += 4; /* mov eax, [ebx + 0x00110600] */
  *e++ = 0x24; *e++ = 0xF8;                                     /* and al, 0xF8 */
  *e++ = 0x0C; *e++ = 0x05;                                     /* or al, 0x05 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00110600U; e += 4; /* mov [ebx + 0x00110600], eax */

  /* 4. GSP DMA Transfers (IMEM: 242 chunks of 256; DMEM: 14 chunks of 256) */
  /* Base Low: [ebx + 0x00110110] = fwsec_dma >> 8 */
  *e++ = 0xB8; *(UINT32 *)e = (UINT32)(fwsec_dma >> 8); e += 4; /* mov eax, fwsec_dma >> 8 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00110110U; e += 4; /* mov [ebx + 0x00110110], eax */

  /* Base High: [ebx + 0x00110128] = 0 */
  *e++ = 0x31; *e++ = 0xC0;                                     /* xor eax, eax */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00110128U; e += 4; /* mov [ebx + 0x00110128], eax */

  /* Pass 1 Setup (IMEM): EDI=0, EDX=0, EBP=fw_imem_chunks, ESI=0x0614 */
  *e++ = 0x31; *e++ = 0xFF;                                     /* xor edi, edi */
  *e++ = 0x31; *e++ = 0xD2;                                     /* xor edx, edx */
  *e++ = 0xBD; *(UINT32 *)e = fw_imem_chunks; e += 4;           /* mov ebp, fw_imem_chunks */
  *e++ = 0xBE; *(UINT32 *)e = 0x0614U; e += 4;                  /* mov esi, 0x0614 */

  /* .gsp_dma_loop_entry: */
  UINT8 *gsp_dma_loop_entry = e;

  /* Poll DMA Idle: [ebx + 0x00110118] & 1 == 0 (with bounded timeout 50,000) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *gsp_dma_idle_poll = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00110118U; e += 4; /* mov eax, [ebx + 0x00110118] */
  *e++ = 0xA8; *e++ = 0x01;                                     /* test al, 0x01 */
  *e++ = 0x74;                                                 /* jz .gsp_dma_idle_ready */
  UINT8 *gsp_dma_idle_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_dma_idle_poll */
  e[0] = (UINT8)(gsp_dma_idle_poll - (e + 1)); e++;
  *gsp_dma_idle_break = (UINT8)(e - (gsp_dma_idle_break + 1));

  /* Write Dest, Offset, Cmd */
  *e++ = 0x89; *e++ = 0xBB; *(UINT32 *)e = 0x00110114U; e += 4; /* mov [ebx + 0x00110114], edi */
  *e++ = 0x89; *e++ = 0x93; *(UINT32 *)e = 0x0011011CU; e += 4; /* mov [ebx + 0x0011011C], edx */
  *e++ = 0x89; *e++ = 0xB3; *(UINT32 *)e = 0x00110118U; e += 4; /* mov [ebx + 0x00110118], esi */

  /* Advance pointers by 256 bytes per chunk */
  *e++ = 0x81; *e++ = 0xC7; *(UINT32 *)e = 256U; e += 4;        /* add edi, 256 */
  *e++ = 0x81; *e++ = 0xC2; *(UINT32 *)e = 256U; e += 4;        /* add edx, 256 */
  *e++ = 0x4D;                                                 /* dec ebp */
  *e++ = 0x75;                                                 /* jnz .gsp_dma_loop_entry */
  e[0] = (UINT8)(gsp_dma_loop_entry - (e + 1)); e++;

  /* Poll DMA Complete: [ebx + 0x00110118] & 2 == 2 (bounded timeout 50,000) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *gsp_dma_comp_poll = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00110118U; e += 4; /* mov eax, [ebx + 0x00110118] */
  *e++ = 0xA8; *e++ = 0x02;                                     /* test al, 0x02 */
  *e++ = 0x75;                                                 /* jnz .gsp_dma_comp_done */
  UINT8 *gsp_dma_comp_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_dma_comp_poll */
  e[0] = (UINT8)(gsp_dma_comp_poll - (e + 1)); e++;
  *gsp_dma_comp_break = (UINT8)(e - (gsp_dma_comp_break + 1));

  /* Check if IMEM completed (ESI == 0x0614). If so, reload for DMEM (Count=14, Offset=0, Base=fwsec_dma+0xF200, Cmd=0x0600) */
  *e++ = 0x66; *e++ = 0x81; *e++ = 0xFE; *e++ = 0x14; *e++ = 0x06; /* cmp si, 0x0614 */
  *e++ = 0x75;                                                 /* jne .gsp_dma_transfers_done */
  UINT8 *gsp_dma_done_jmp = e++;
  *e++ = 0xB8; *(UINT32 *)e = (UINT32)((fwsec_dma + fw_data_off) >> 8); e += 4; /* mov eax, (fwsec_dma + fw_data_off) >> 8 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00110110U; e += 4; /* mov [ebx + 0x00110110], eax */
  *e++ = 0x31; *e++ = 0xFF;                                     /* xor edi, edi */
  *e++ = 0x31; *e++ = 0xD2;                                     /* xor edx, edx */
  *e++ = 0xBD; *(UINT32 *)e = fw_dmem_chunks; e += 4;           /* mov ebp, fw_dmem_chunks */
  *e++ = 0xBE; *(UINT32 *)e = 0x0600U; e += 4;                  /* mov esi, 0x0600 */
  *e++ = 0xEB;                                                 /* jmp short .gsp_dma_loop_entry */
  e[0] = (UINT8)(gsp_dma_loop_entry - (e + 1)); e++;
  *gsp_dma_done_jmp = (UINT8)(e - (gsp_dma_done_jmp + 1));

  /* 5. GSP Falcon2 Registers (unlock_610.c:669-675) */
  /* [ebx + 0x00111210] = fw_sig_dmem */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00111210U; e += 4;
  *(UINT32 *)e = fw_sig_dmem; e += 4;

  /* [ebx + 0x0011119C] = fw_engine_mask */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x0011119CU; e += 4;
  *(UINT32 *)e = fw_engine_mask; e += 4;

  /* [ebx + 0x00111198] = fw_ucode_id */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00111198U; e += 4;
  *(UINT32 *)e = fw_ucode_id; e += 4;

  /* [ebx + 0x00111180] = 1 */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00111180U; e += 4;
  *(UINT32 *)e = 1U; e += 4;

  /* Entry Point Vector: [ebx + 0x00110104] = 0 (code_va) */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00110104U; e += 4;
  *(UINT32 *)e = 0U; e += 4;

  /* Mailbox 0: [ebx + 0x00110040] = 0 */
  *e++ = 0x31; *e++ = 0xC0;                                     /* xor eax, eax */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00110040U; e += 4; /* mov [ebx + 0x00110040], eax */

  /* Mailbox 1: [ebx + 0x00110044] = 0 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00110044U; e += 4; /* mov [ebx + 0x00110044], eax */

  /* 6. Start GSP CPU & Port-0x80 Paced Gate on GSP Halt (v1.8.66) */
  /* [ebx + 0x00110100] = 2 */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00110100U; e += 4;
  *(UINT32 *)e = 2U; e += 4;

  /* Initial ~100 Port-0x80 Reads (~100us) so Falcon clears any stale HALT bit 0x10 before polling */
  *e++ = 0xB9; *(UINT32 *)e = 100U; e += 4;                    /* mov ecx, 100 */
  UINT8 *gsp_kick_delay = e;
  *e++ = 0xE4; *e++ = 0x80;                                     /* in al, 0x80 (~1us I/O pacing) */
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_kick_delay */
  e[0] = (UINT8)(gsp_kick_delay - (e + 1)); e++;

  /* Bounded Poll on GSP Halt (Bit 4) == 0x10: up to 1,000,000 Port-0x80 paced iterations (~500-1000ms) */
  *e++ = 0xB9; *(UINT32 *)e = 1000000U; e += 4;                /* mov ecx, 1000000 (0x000F4240) */
  UINT8 *gsp_halt_poll = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00110100U; e += 4; /* mov eax, [ebx + 0x00110100] */
  *e++ = 0xA8; *e++ = 0x10;                                     /* test al, 0x10 */
  *e++ = 0x75;                                                 /* jnz .gsp_halt_done */
  UINT8 *gsp_halt_break = e++;
  *e++ = 0xE4; *e++ = 0x80;                                     /* in al, 0x80 (~1us I/O pacing) */
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz gsp_halt_poll */
  e[0] = (UINT8)(gsp_halt_poll - (e + 1)); e++;
  *gsp_halt_break = (UINT8)(e - (gsp_halt_break + 1));

  /* 7. Post-FWSEC 5 Telemetry Reads (+0x108..+0x118) (v1.8.64) */
  /* +0x108: Post-FWSEC WPR2_LO (BAR0 + 0x001fa824) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001fa824U; e += 4; /* mov eax, [ebx + 0x001fa824] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_POST_FWSEC_WPR2_LO_OFF); e += 4; /* mov [dest+0x108], eax */

  /* +0x10C: Post-FWSEC WPR2_HI (BAR0 + 0x001fa828) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001fa828U; e += 4; /* mov eax, [ebx + 0x001fa828] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_POST_FWSEC_WPR2_HI_OFF); e += 4; /* mov [dest+0x10C], eax */

  /* +0x110: Post-FWSEC GSP_CPUCTL (BAR0 + 0x00110100) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00110100U; e += 4; /* mov eax, [ebx + 0x00110100] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_POST_FWSEC_GSP_CPUCTL_OFF); e += 4; /* mov [dest+0x110], eax */

  /* +0x114: Post-FWSEC GSP_MAILBOX0 (BAR0 + 0x00110040) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00110040U; e += 4; /* mov eax, [ebx + 0x00110040] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_POST_FWSEC_GSP_MAILBOX0_OFF); e += 4; /* mov [dest+0x114], eax */

  /* +0x118: Post-FWSEC Scratch (BAR0 + 0x00001438) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00001438U; e += 4; /* mov eax, [ebx + 0x00001438] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_POST_FWSEC_SCRATCH_OFF); e += 4; /* mov [dest+0x118], eax */

  /* +0x134: PMC_DEVICE_ENABLE (BAR0 + 0x00000600) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00000600U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_PMC_DEV_ENABLE_OFF); e += 4;

  /* +0x138: GSP_RISCV_CPUCTL (BAR0 + 0x00111388) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00111388U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_GSP_RISCV_CPUCTL_OFF); e += 4;

  /* +0x13C: GSP_BCR (BAR0 + 0x00111668) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00111668U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_GSP_BCR_OFF); e += 4;

  /* +0x148: GSP_DEBUGINFO (BAR0 + 0x00110094) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00110094U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_GSP_DEBUGINFO_OFF); e += 4;

  /* ==================== SEC2 DIAGNOSTICS & RESET CYCLE (v1.8.51) ==================== */
  /* 1. Capture initial telemetry starting at +0xC0 */
  /* +0xC0: PMC_ENABLE (BAR0 + 0x00000200) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00000200U; e += 4; /* mov eax, [ebx + 0x00000200] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xC0); e += 4; /* mov [dest+0xC0], eax */

  /* +0xC4: SEC2_RESET (BAR0 + 0x008403C0) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x008403C0U; e += 4; /* mov eax, [ebx + 0x008403C0] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xC4); e += 4; /* mov [dest+0xC4], eax */

  /* +0xC8: SEC2_HWCFG2 (BAR0 + 0x008400F4) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x008400F4U; e += 4; /* mov eax, [ebx + 0x008400F4] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xC8); e += 4; /* mov [dest+0xC8], eax */

  /* +0xCC: FALCON2_BCR (BAR0 + 0x00841668) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00841668U; e += 4; /* mov eax, [ebx + 0x00841668] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xCC); e += 4; /* mov [dest+0xCC], eax */

  /* 2. Execute Falcon Reset Cycle (subroutine with return pointer in EBP) */
  *e++ = 0xBD; /* mov ebp, imm32 */
  UINT8 *first_ret_target = e;
  *(UINT32 *)e = 0; e += 4;

  /* ==================== SEC2 ENGINE RESET SUBROUTINE ==================== */
  /* Stack-free register-linked subroutine: called via `mov ebp, ret_target; jmp near .sec2_sub_start` */
  UINT8 *sec2_sub_start = e;
  /* 1. Assert reset: Read 0x008403C0, assert reset (or al, 1), write back */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x008403C0U; e += 4; /* mov eax, [ebx + 0x008403C0] */
  *e++ = 0x0C; *e++ = 0x01;                                     /* or al, 0x01 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x008403C0U; e += 4; /* mov [ebx + 0x008403C0], eax */

  /* 2. 10 dummy reads of 0x008403C0 for signal propagation (unlock_610.c:1630) */
  *e++ = 0x31; *e++ = 0xC9;                         /* xor ecx, ecx */
  *e++ = 0xB1; *e++ = 0x0A;                         /* mov cl, 10 */
  UINT8 *dummy_loop1 = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x008403C0U; e += 4; /* mov eax, [ebx + 0x008403C0] */
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz dummy_loop1 */
  e[0] = (UINT8)(dummy_loop1 - (e + 1)); e++;

  /* 3. Poll reset assert: [ebx + 0x008403C0] & 1 == 1 (unlock_610.c:1642) */
  *e++ = 0xB1; *e++ = 0x64;                         /* mov cl, 100 */
  UINT8 *assert_poll_start = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x008403C0U; e += 4; /* mov eax, [ebx + 0x008403C0] */
  *e++ = 0xA8; *e++ = 0x01;                                     /* test al, 0x01 */
  *e++ = 0x75;                                                 /* jnz .assert_done */
  UINT8 *assert_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz assert_poll_start */
  e[0] = (UINT8)(assert_poll_start - (e + 1)); e++;
  *assert_break = (UINT8)(e - (assert_break + 1));

  /* 4. Release reset: read 0x008403C0, and al, ~1, write back (unlock_610.c:1651) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x008403C0U; e += 4; /* mov eax, [ebx + 0x008403C0] */
  *e++ = 0x24; *e++ = 0xFE;                                     /* and al, 0xFE */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x008403C0U; e += 4; /* mov [ebx + 0x008403C0], eax */

  /* 5. 10 dummy reads of 0x008403C0 after reset release (unlock_610.c:1652) */
  *e++ = 0xB1; *e++ = 0x0A;                         /* mov cl, 10 */
  UINT8 *dummy_loop2 = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x008403C0U; e += 4; /* mov eax, [ebx + 0x008403C0] */
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz dummy_loop2 */
  e[0] = (UINT8)(dummy_loop2 - (e + 1)); e++;

  /* 6. Poll reset release: [ebx + 0x008403C0] & 1 == 0 (unlock_610.c:1660) */
  *e++ = 0xB1; *e++ = 0x64;                         /* mov cl, 100 */
  UINT8 *rel_poll_start = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x008403C0U; e += 4; /* mov eax, [ebx + 0x008403C0] */
  *e++ = 0xA8; *e++ = 0x01;                                     /* test al, 0x01 */
  *e++ = 0x74;                                                 /* jz .rel_done */
  UINT8 *rel_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz rel_poll_start */
  e[0] = (UINT8)(rel_poll_start - (e + 1)); e++;
  *rel_break = (UINT8)(e - (rel_break + 1));

  /* 7. Poll 0x008400F4 Bit 12 (Memory Scrubbing Active) == 0 with bounded timeout (unlock_610.c:1666) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *scrub_poll_start = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x008400F4U; e += 4; /* mov eax, [ebx + 0x008400F4] */
  *e++ = 0xA9; *e++ = 0x00; *e++ = 0x10; *e++ = 0x00; *e++ = 0x00; /* test eax, 0x00001000 */
  *e++ = 0x74;                                                 /* jz .scrub_done */
  UINT8 *scrub_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz scrub_poll_start */
  e[0] = (UINT8)(scrub_poll_start - (e + 1)); e++;
  *scrub_break = (UINT8)(e - (scrub_break + 1));

  /* Return to caller via EBP */
  *e++ = 0xFF; *e++ = 0xE5;                                     /* jmp ebp */

  /* .after_first_reset: */
  *(UINT32 *)first_ret_target = (UINT32)(TrampolinePhys + (UINT32)(e - Buffer));

  /* 3. Switch Falcon out of Boot-ROM mode: write 0 to FALCON2_BCR (BAR0 + 0x00841668) (v1.8.52) */
  *e++ = 0x31; *e++ = 0xC0;                                     /* xor eax, eax */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00841668U; e += 4; /* mov [ebx + 0x00841668], eax */

  /* Poll [ebx + 0x00841668] & 0x11 == 1 with bounded timeout (50,000 iterations) (v1.8.52) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *bcr_poll_start = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00841668U; e += 4; /* mov eax, [ebx + 0x00841668] */
  *e++ = 0x89; *e++ = 0xC2;                                     /* mov edx, eax */
  *e++ = 0x80; *e++ = 0xE2; *e++ = 0x11;                         /* and dl, 0x11 */
  *e++ = 0x80; *e++ = 0xFA; *e++ = 0x01;                         /* cmp dl, 0x01 */
  *e++ = 0x74;                                                 /* jz .bcr_done */
  UINT8 *bcr_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz bcr_poll_start */
  e[0] = (UINT8)(bcr_poll_start - (e + 1)); e++;
  *bcr_break = (UINT8)(e - (bcr_break + 1));

  /* Save post-switch FALCON2_BCR readback value to +0xD4 (v1.8.52) */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xD4); e += 4; /* mov [dest+0xD4], eax */

  /* Write Chip-ID to 0x00840084 */
  *e++ = 0x8B; *e++ = 0x03;                                     /* mov eax, [ebx] */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00840084U; e += 4; /* mov [ebx + 0x00840084], eax */

  /* Read 0x00840100 (CPUCTL) after BCR switch & reset cycle and save to +0xD0 */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840100U; e += 4; /* mov eax, [ebx + 0x00840100] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xD0); e += 4; /* mov [dest+0xD0], eax */

  /* 4. FBIF & Booter Chunked DMA Transfers, Falcon2 Config, CPU Start and Bounded Polling (v1.8.54) */
  /* FBIF Trans Enable: [ebx + 0x00840624] |= 0x80 */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840624U; e += 4; /* mov eax, [ebx + 0x00840624] */
  *e++ = 0x0C; *e++ = 0x80;                                     /* or al, 0x80 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00840624U; e += 4; /* mov [ebx + 0x00840624], eax */

  /* Clear Falcon IRQ Status: [ebx + 0x0084010C] = 0 */
  *e++ = 0x31; *e++ = 0xC0;                                     /* xor eax, eax */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x0084010CU; e += 4; /* mov [ebx + 0x0084010C], eax */

  /* FBIF Trans Mode Setup: [ebx + 0x00840600] = ([ebx + 0x00840600] & ~7) | 5 */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840600U; e += 4; /* mov eax, [ebx + 0x00840600] */
  *e++ = 0x24; *e++ = 0xF8;                                     /* and al, 0xF8 */
  *e++ = 0x0C; *e++ = 0x05;                                     /* or al, 0x05 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00840600U; e += 4; /* mov [ebx + 0x00840600], eax */

  /* Pass 1 Setup (IMEM):
   * [ebx + 0x00840110] = booter_dma >> 8
   * EDI = 0 (Dest inside IMEM)
   * EDX = 256 (Offset in buffer ab 256)
   * EBP = 125 (125 Chunks = 32,000 Bytes)
   * ESI = 0x0614 (Cmd IMEM)
   */
  *e++ = 0xB8; *(UINT32 *)e = (UINT32)(booter_dma >> 8); e += 4; /* mov eax, booter_dma >> 8 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00840110U; e += 4; /* mov [ebx + 0x00840110], eax */

  /* Booter DMA address high: [ebx + 0x00840128] = 0 */
  *e++ = 0x31; *e++ = 0xC0;                                     /* xor eax, eax */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00840128U; e += 4; /* mov [ebx + 0x00840128], eax */

  *e++ = 0x31; *e++ = 0xFF;                                     /* xor edi, edi */
  *e++ = 0xBA; *(UINT32 *)e = bt_app_code_off; e += 4;          /* mov edx, bt_app_code_off */
  *e++ = 0xBD; *(UINT32 *)e = bt_imem_chunks; e += 4;           /* mov ebp, bt_imem_chunks */
  *e++ = 0xBE; *(UINT32 *)e = 0x0614U; e += 4;                  /* mov esi, 0x0614 */

  /* .dma_loop_entry: */
  UINT8 *dma_loop_entry = e;

  /* Poll DMA Idle: [ebx + 0x00840118] & 1 == 0 (with bounded timeout 50,000) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *dma_idle_poll = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840118U; e += 4; /* mov eax, [ebx + 0x00840118] */
  *e++ = 0xA8; *e++ = 0x01;                                     /* test al, 0x01 */
  *e++ = 0x74;                                                 /* jz .dma_idle_ready */
  UINT8 *dma_idle_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz dma_idle_poll */
  e[0] = (UINT8)(dma_idle_poll - (e + 1)); e++;
  *dma_idle_break = (UINT8)(e - (dma_idle_break + 1));

  /* Write Dest, Offset, Cmd */
  *e++ = 0x89; *e++ = 0xBB; *(UINT32 *)e = 0x00840114U; e += 4; /* mov [ebx + 0x00840114], edi */
  *e++ = 0x89; *e++ = 0x93; *(UINT32 *)e = 0x0084011CU; e += 4; /* mov [ebx + 0x0084011C], edx */
  *e++ = 0x89; *e++ = 0xB3; *(UINT32 *)e = 0x00840118U; e += 4; /* mov [ebx + 0x00840118], esi */

  /* Advance pointers by 256 bytes per chunk */
  *e++ = 0x81; *e++ = 0xC7; *(UINT32 *)e = 256U; e += 4;        /* add edi, 256 */
  *e++ = 0x81; *e++ = 0xC2; *(UINT32 *)e = 256U; e += 4;        /* add edx, 256 */
  *e++ = 0x4D;                                                 /* dec ebp */
  *e++ = 0x75;                                                 /* jnz .dma_loop_entry */
  e[0] = (UINT8)(dma_loop_entry - (e + 1)); e++;

  /* Poll DMA Complete: [ebx + 0x00840118] & 2 == 2 (bounded timeout 50,000) (analog to unlock_610.c:556) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *dma_comp_poll = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840118U; e += 4; /* mov eax, [ebx + 0x00840118] */
  *e++ = 0xA8; *e++ = 0x02;                                     /* test al, 0x02 */
  *e++ = 0x75;                                                 /* jnz .dma_comp_done */
  UINT8 *dma_comp_break = e++;
  *e++ = 0x49;                                                 /* dec ecx */
  *e++ = 0x75;                                                 /* jnz dma_comp_poll */
  e[0] = (UINT8)(dma_comp_poll - (e + 1)); e++;
  *dma_comp_break = (UINT8)(e - (dma_comp_break + 1));

  /* Check if IMEM completed (ESI == 0x0614). If so, reload for DMEM (Count=96, Offset=0, Cmd=0x0600) */
  *e++ = 0x66; *e++ = 0x81; *e++ = 0xFE; *e++ = 0x14; *e++ = 0x06; /* cmp si, 0x0614 */
  *e++ = 0x75;                                                 /* jne .dma_transfers_done */
  UINT8 *dma_done_jmp = e++;
  *e++ = 0xB8; *(UINT32 *)e = (UINT32)((booter_dma + bt_os_data_off) >> 8); e += 4; /* mov eax, (booter_dma + bt_os_data_off) >> 8 */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00840110U; e += 4; /* mov [ebx + 0x00840110], eax */
  *e++ = 0x31; *e++ = 0xFF;                                     /* xor edi, edi */
  *e++ = 0x31; *e++ = 0xD2;                                     /* xor edx, edx */
  *e++ = 0xBD; *(UINT32 *)e = bt_dmem_chunks; e += 4;           /* mov ebp, bt_dmem_chunks */
  *e++ = 0xBE; *(UINT32 *)e = 0x0600U; e += 4;                  /* mov esi, 0x0600 */
  *e++ = 0xEB;                                                 /* jmp short .dma_loop_entry */
  e[0] = (UINT8)(dma_loop_entry - (e + 1)); e++;
  *dma_done_jmp = (UINT8)(e - (dma_done_jmp + 1));

  /* Falcon2 Registers */
  /* [ebx + 0x00841210] = bt_sig_dmem */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00841210U; e += 4;
  *(UINT32 *)e = bt_sig_dmem; e += 4;

  /* [ebx + 0x0084119C] = bt_engine_mask */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x0084119CU; e += 4;
  *(UINT32 *)e = bt_engine_mask; e += 4;

  /* [ebx + 0x00841198] = bt_ucode_id */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00841198U; e += 4;
  *(UINT32 *)e = bt_ucode_id; e += 4;

  /* [ebx + 0x00841180] = 1 */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00841180U; e += 4;
  *(UINT32 *)e = 1U; e += 4;

  /* Entry Point Vector: [ebx + 0x00840104] = bt_app_code_off (code_va) */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00840104U; e += 4;
  *(UINT32 *)e = bt_app_code_off; e += 4;

  /* Mailbox 0: [ebx + 0x00840040] = meta_dma */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00840040U; e += 4;
  *(UINT32 *)e = meta_dma; e += 4;

  /* Mailbox 1: [ebx + 0x00840044] = 0 */
  *e++ = 0x31; *e++ = 0xC0;                                     /* xor eax, eax */
  *e++ = 0x89; *e++ = 0x83; *(UINT32 *)e = 0x00840044U; e += 4; /* mov [ebx + 0x00840044], eax */

  /* Pre-Booter Diagnostic MMIO Snapshot (v1.8.63) */
  /* +0xF0: Pre-Booter WPR2_LO (BAR0 + 0x001fa824) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001fa824U; e += 4; /* mov eax, [ebx + 0x001fa824] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_PRE_BOOTER_WPR2_LO_OFF); e += 4; /* mov [dest+0xF0], eax */

  /* +0xF4: Pre-Booter WPR2_HI (BAR0 + 0x001fa828) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001fa828U; e += 4; /* mov eax, [ebx + 0x001fa828] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_PRE_BOOTER_WPR2_HI_OFF); e += 4; /* mov [dest+0xF4], eax */

  /* +0xF8: NV_PFB_PRI_MMU_LOCAL_MEMORY_RANGE (BAR0 + 0x00100ce0) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00100ce0U; e += 4; /* mov eax, [ebx + 0x00100ce0] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_MMU_LOCAL_MEM_RANGE_OFF); e += 4; /* mov [dest+0xF8], eax */

  /* +0xFC: GFW-BOOT-Completion (BAR0 + 0x00118234) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00118234U; e += 4; /* mov eax, [ebx + 0x00118234] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_GFW_BOOT_STATUS_OFF); e += 4; /* mov [dest+0xFC], eax */

  /* +0x100: GSP_HWCFG2 (BAR0 + 0x001100f4) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001100f4U; e += 4; /* mov eax, [ebx + 0x001100f4] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_GSP_HWCFG2_OFF); e += 4; /* mov [dest+0x100], eax */

  /* +0x104: GSP_CPUCTL (BAR0 + 0x00110100) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00110100U; e += 4; /* mov eax, [ebx + 0x00110100] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_GSP_CPUCTL_OFF); e += 4; /* mov [dest+0x104], eax */

  /* +0x14C: Direct Host-RAM probe at [meta_dma] before SEC2 Booter kickoff (expected 0x371a60b3) (v1.8.67) */
  *e++ = 0xA1; *(UINT32 *)e = meta_dma; e += 4;                                                 /* mov eax, [meta_dma] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_META_MAGIC_LO_OFF); e += 4;   /* mov [dest+0x14C], eax */

  /* Start Falcon CPU: [ebx + 0x00840100] = 2 */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00840100U; e += 4; /* mov dword [ebx + 0x00840100], 2 */
  *(UINT32 *)e = 2U; e += 4;

  /* Initial ~100 Port-0x80 Reads (~100us) so SEC2 clears any stale HALT bit 0x10 before polling (v1.8.67) */
  *e++ = 0xB9; *(UINT32 *)e = 100U; e += 4;                     /* mov ecx, 100 */
  UINT8 *sec2_kick_delay = e;
  *e++ = 0xE4; *e++ = 0x80;                                     /* in al, 0x80 (~1us I/O pacing) */
  *e++ = 0x49;                                                  /* dec ecx */
  *e++ = 0x75;                                                  /* jnz sec2_kick_delay */
  e[0] = (UINT8)(sec2_kick_delay - (e + 1)); e++;

  /* Port-0x80 Paced Polling on Mailbox 0 == 0x67b00001 (GU_AD102_MARKER) (6,000,000 iterations, ~5-6s budget) (v1.8.67)
   * Only sample CPUCTL Halt (Bit 4) if Mailbox 0 != meta_dma to avoid premature abort on stale Halt bit
   */
  *e++ = 0xB9; *(UINT32 *)e = 6000000U; e += 4;                 /* mov ecx, 6000000 (0x005B8D80) */
  UINT8 *halt_poll_start = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840040U; e += 4; /* mov eax, [ebx + 0x00840040] (Mailbox 0) */
  *e++ = 0x3D; *(UINT32 *)e = 0x67B00001U; e += 4;              /* cmp eax, 0x67B00001 */
  *e++ = 0x74;                                                  /* jz .halt_done */
  UINT8 *halt_break1 = e++;
  *e++ = 0x3D; *(UINT32 *)e = meta_dma; e += 4;                 /* cmp eax, meta_dma */
  *e++ = 0x74;                                                  /* jz .continue_poll */
  UINT8 *halt_continue = e++;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840100U; e += 4; /* mov eax, [ebx + 0x00840100] (CPUCTL) */
  *e++ = 0xA8; *e++ = 0x10;                                     /* test al, 0x10 */
  *e++ = 0x75;                                                  /* jnz .halt_done */
  UINT8 *halt_break2 = e++;
  *halt_continue = (UINT8)(e - (halt_continue + 1));            /* .continue_poll target */
  *e++ = 0xE4; *e++ = 0x80;                                     /* in al, 0x80 (~1us I/O pacing) */
  *e++ = 0x49;                                                  /* dec ecx */
  *e++ = 0x75;                                                  /* jnz halt_poll_start */
  e[0] = (UINT8)(halt_poll_start - (e + 1)); e++;
  *halt_break1 = (UINT8)(e - (halt_break1 + 1));                /* .halt_done target */
  *halt_break2 = (UINT8)(e - (halt_break2 + 1));

  /* Wait for SEC2 CPUCTL Halt (Bit 4) after marker 0x67b00001 before teardown/selectors (unlock_610.c:1564) (v1.8.67) */
  *e++ = 0xB9; *(UINT32 *)e = 100000U; e += 4;                  /* mov ecx, 100000 (~100ms paced budget) */
  UINT8 *sec2_halt_wait = e;
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840100U; e += 4; /* mov eax, [ebx + 0x00840100] (CPUCTL) */
  *e++ = 0xA8; *e++ = 0x10;                                     /* test al, 0x10 */
  *e++ = 0x75;                                                  /* jnz .sec2_halted */
  UINT8 *sec2_halt_break = e++;
  *e++ = 0xE4; *e++ = 0x80;                                     /* in al, 0x80 (~1us I/O pacing) */
  *e++ = 0x49;                                                  /* dec ecx */
  *e++ = 0x75;                                                  /* jnz sec2_halt_wait */
  e[0] = (UINT8)(sec2_halt_wait - (e + 1)); e++;
  *sec2_halt_break = (UINT8)(e - (sec2_halt_break + 1));

  /* Save post-booter SEC2_CPUCTL to +0xD8 */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840100U; e += 4;   /* mov eax, [ebx + 0x00840100] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_BOOTER_CPUCTL_POST_OFF); e += 4; /* mov [dest+0xD8], eax */

  /* Save post-booter Mailbox 0 / Marker to +0xDC (v1.8.54) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840040U; e += 4;   /* mov eax, [ebx + 0x00840040] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_BOOTER_MARKER_POST_OFF); e += 4; /* mov [dest+0xDC], eax */

  /* Save post-booter Mailbox 1 to +0x11C (v1.8.65) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840044U; e += 4;   /* mov eax, [ebx + 0x00840044] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_BOOTER_MAILBOX1_POST_OFF); e += 4; /* mov [dest+0x11C], eax */

  /* +0x120: SEC2_DEBUGINFO (BAR0 + 0x00840094) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840094U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_SEC2_DEBUGINFO_OFF); e += 4;

  /* +0x124: SEC2_IRQSTAT (BAR0 + 0x00840008) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00840008U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_SEC2_IRQSTAT_OFF); e += 4;

  /* +0x128: SEC2_TRACEPC (BAR0 + 0x0084140C) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x0084140CU; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_SEC2_TRACEPC_OFF); e += 4;

  /* +0x12C: SEC2_PRIV_ERR (BAR0 + 0x00841500) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00841500U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_SEC2_PRIV_ERR_OFF); e += 4;

  /* +0x130: SEC2_HUB_ERR (BAR0 + 0x00841510) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00841510U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_SEC2_HUB_ERR_OFF); e += 4;

  /* +0x140: SEC2_PRIV_INFO (BAR0 + 0x00841504) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00841504U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_SEC2_PRIV_INFO_OFF); e += 4;

  /* +0x144: SEC2_PRIV_ADDR (BAR0 + 0x00841508) (v1.8.66) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00841508U; e += 4;
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_SEC2_PRIV_ADDR_OFF); e += 4;

  /* Read pre-unlock registers: SS0 (0x82381C), SS1 (0x823820), PLM (0x823804), Readout1 (0x823818) */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x0082381CU; e += 4; /* mov eax, [ebx + 0x0082381C] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0x90); e += 4; /* mov [dest+0x90], eax */

  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00823820U; e += 4; /* mov eax, [ebx + 0x00823820] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0x94); e += 4; /* mov [dest+0x94], eax */

  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00823804U; e += 4; /* mov eax, [ebx + 0x00823804] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0x98); e += 4; /* mov [dest+0x98], eax */

  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00823818U; e += 4; /* mov eax, [ebx + 0x00823818] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0x9C); e += 4; /* mov [dest+0x9C], eax */

  /* Perform Rate-Limiter Unlock Writes */
  /* mov dword [ebx + 0x0082381C], 0x88888888 */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x0082381CU; e += 4;
  *e++ = 0x88; *e++ = 0x88; *e++ = 0x88; *e++ = 0x88;

  /* mov dword [ebx + 0x00823820], 0x00000008 */
  *e++ = 0xC7; *e++ = 0x83; *(UINT32 *)e = 0x00823820U; e += 4;
  *e++ = 0x08; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00;

  /* Read back post-unlock registers */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x0082381CU; e += 4; /* mov eax, [ebx + 0x0082381C] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xA0); e += 4; /* mov [dest+0xA0], eax */
  *e++ = 0x89; *e++ = 0xC1;                         /* mov ecx, eax */

  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00823820U; e += 4; /* mov eax, [ebx + 0x00823820] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xA4); e += 4; /* mov [dest+0xA4], eax */
  *e++ = 0x89; *e++ = 0xC2;                         /* mov edx, eax */

  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00823818U; e += 4; /* mov eax, [ebx + 0x00823818] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xA8); e += 4; /* mov [dest+0xA8], eax */

  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00823804U; e += 4; /* mov eax, [ebx + 0x00823804] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xAC); e += 4; /* mov [dest+0xAC], eax */

  /* Evaluate Status: SS0 == 0x88888888 && (SS1 & 0xF) == 0x8 -> Status = 1, else 2 */
  *e++ = 0xB8; *e++ = 0x02; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; /* mov eax, 2 (Mismatch) */
  *e++ = 0x81; *e++ = 0xF9; *e++ = 0x88; *e++ = 0x88; *e++ = 0x88; *e++ = 0x88; /* cmp ecx, 0x88888888 */
  UINT8 *stat_mismatch1 = e;
  *e++ = 0x75; *e++ = 0x00;                         /* jne .stat_done */
  *e++ = 0x83; *e++ = 0xE2; *e++ = 0x0F;             /* and edx, 0x0F */
  *e++ = 0x83; *e++ = 0xFA; *e++ = 0x08;             /* cmp edx, 0x08 */
  UINT8 *stat_mismatch2 = e;
  *e++ = 0x75; *e++ = 0x00;                         /* jne .stat_done */
  *e++ = 0x48;                                       /* dec eax (Status = 1 Success) */

  /* .stat_done: */
  stat_mismatch1[1] = (UINT8)(e - (stat_mismatch1 + 2));
  stat_mismatch2[1] = (UINT8)(e - (stat_mismatch2 + 2));
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + 0x84); e += 4; /* mov [dest+0x84], eax (status) */

  /* ==================== PCIE FLR & POST-FLR CONTAINMENT (v1.8.59, 1:1 WITH UNLOCK_610.C:1750-1840) ==================== */
  /* Dynamically determine GPU PCIe Device Control register (gpu_bdf_base | (Gu.pcie_cap + 0x08)) */
  UINT32 dev_ctl_reg = gpu_bdf_base | ((UINT32)(Gu.pcie_cap ? (Gu.pcie_cap + 8) : 0x80U) & ~3U);

  /* 1. Clear GPU Bus Master Enable (bit 2) before FLR (unlock_610.c:1769 pci_clear_master) */
  *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C; *e++ = 0x00; *e++ = 0x00; /* mov edx, 0x0CF8 */
  *e++ = 0xB8; *(UINT32 *)e = (gpu_bdf_base | 0x04U); e += 4;      /* mov eax, gpu_bdf_base | 0x04 (GPU Cmd) */
  *e++ = 0xEF;                                       /* out dx, eax */
  *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
  *e++ = 0xED;                                       /* in eax, dx */
  *e++ = 0x24; *e++ = 0xFB;                         /* and al, 0xFB (~4, clear BME) */
  *e++ = 0xEF;                                       /* out dx, eax */

  /* 2. Trigger PCIe FLR via Device Control (Gu.pcie_cap + 0x08, bit 15) (unlock_610.c:1788) */
  *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
  *e++ = 0xB8; *(UINT32 *)e = dev_ctl_reg; e += 4;  /* mov eax, dev_ctl_reg */
  *e++ = 0xEF;                                       /* out dx, eax */
  *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
  *e++ = 0xED;                                       /* in eax, dx */
  *e++ = 0x0D; *e++ = 0x00; *e++ = 0x80; *e++ = 0x00; *e++ = 0x00; /* or eax, 0x00008000 (Bit 15 Initiate FLR) */
  *e++ = 0xEF;                                       /* out dx, eax */

  /* 3. Stall ~120 ms using 120,000 Port 0x80 I/O reads (unlock_610.c:1788 / port.c:504) */
  *e++ = 0xB9; *(UINT32 *)e = 120000U; e += 4;       /* mov ecx, 120000 */
  UINT8 *flr_stall_loop = e;
  *e++ = 0xE4; *e++ = 0x80;                         /* in al, 0x80 */
  *e++ = 0x49;                                       /* dec ecx */
  *e++ = 0x75;                                       /* jnz .flr_stall_loop */
  e[0] = (UINT8)(flr_stall_loop - (e + 1)); e++;

  /* 4. Bounded Poll on GPU Config VID/DID (gpu_bdf_base) == expected_pci_id (50,000 iterations) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *flr_vid_poll = e;
  *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
  *e++ = 0xB8; *(UINT32 *)e = gpu_bdf_base; e += 4; /* mov eax, gpu_bdf_base */
  *e++ = 0xEF;                                       /* out dx, eax */
  *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
  *e++ = 0xED;                                       /* in eax, dx */
  *e++ = 0x3D; *(UINT32 *)e = expected_pci_id; e += 4; /* cmp eax, expected_pci_id */
  *e++ = 0x74;                                       /* jz .flr_vid_ready */
  UINT8 *flr_vid_break = e++;
  *e++ = 0x49;                                       /* dec ecx */
  *e++ = 0x75;                                       /* jnz flr_vid_poll */
  e[0] = (UINT8)(flr_vid_poll - (e + 1)); e++;
  *flr_vid_break = (UINT8)(e - (flr_vid_break + 1));

  /* 5. Restore GPU BAR0 = bar0_target (gpu_bdf_base | 0x10) (unlock_610.c:1801) */
  *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
  *e++ = 0xB8; *(UINT32 *)e = (gpu_bdf_base | 0x10U); e += 4; /* mov eax, gpu_bdf_base | 0x10 */
  *e++ = 0xEF;                                       /* out dx, eax */
  *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
  *e++ = 0xB8; *(UINT32 *)e = bar0_target; e += 4;   /* mov eax, bar0_target */
  *e++ = 0xEF;                                       /* out dx, eax */

  /* 6. Restore GPU Command: 0x06 (MSE | BME) (gpu_bdf_base | 0x04) (unlock_610.c:1796) */
  *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
  *e++ = 0xB8; *(UINT32 *)e = (gpu_bdf_base | 0x04U); e += 4; /* mov eax, gpu_bdf_base | 0x04 */
  *e++ = 0xEF;                                       /* out dx, eax */
  *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
  *e++ = 0xB8; *e++ = 0x06; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; /* mov eax, 0x06 */
  *e++ = 0xEF;                                       /* out dx, eax */

  /* 7. Poll BAR0 ready: [ebx] == expected_chip_id (unlock_610.c:1807 wait_post_flr_bar) */
  *e++ = 0xB9; *e++ = 0x50; *e++ = 0xC3; *e++ = 0x00; *e++ = 0x00; /* mov ecx, 50000 */
  UINT8 *bar0_poll_start = e;
  *e++ = 0x8B; *e++ = 0x03;                         /* mov eax, [ebx] */
  *e++ = 0x3D; *(UINT32 *)e = expected_chip_id; e += 4; /* cmp eax, expected_chip_id */
  *e++ = 0x74;                                       /* jz .bar0_ready */
  UINT8 *bar0_ready_break = e++;
  *e++ = 0x49;                                       /* dec ecx */
  *e++ = 0x75;                                       /* jnz bar0_poll_start */
  e[0] = (UINT8)(bar0_poll_start - (e + 1)); e++;
  *bar0_ready_break = (UINT8)(e - (bar0_ready_break + 1));

  /* 8. Call .sec2_sub_start subroutine (unlock_610.c:1816 hold_sec2_reset post-FLR) */
  *e++ = 0xBD; /* mov ebp, imm32 */
  UINT8 *second_ret_target = e;
  *(UINT32 *)e = 0; e += 4;

  *e++ = 0xE9; /* jmp near .sec2_sub_start */
  UINT8 *sec2_call_jmp = e;
  *(INT32 *)e = 0; e += 4;
  INT32 call2_disp = (INT32)(sec2_sub_start - (sec2_call_jmp + 4));
  *(INT32 *)sec2_call_jmp = call2_disp;

  /* .after_second_reset: */
  *(UINT32 *)second_ret_target = (UINT32)(TrampolinePhys + (UINT32)(e - Buffer));

  /* 9. Read back post-FLR registers to high_telem_dest (unlock_610.c:1824-1840) */
  /* Read post-FLR WPR2_HI (BAR0 + 0x001fa828) -> high_telem_dest + 0xE0 */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x001fa828U; e += 4; /* mov eax, [ebx + 0x001fa828] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_POST_FLR_WPR2_OFF); e += 4;

  /* Read post-FLR SS0 (BAR0 + 0x0082381C) -> high_telem_dest + 0xE4 */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x0082381CU; e += 4; /* mov eax, [ebx + 0x0082381C] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_POST_FLR_SS0_OFF); e += 4;

  /* Read post-FLR SS1 (BAR0 + 0x00823820) -> high_telem_dest + 0xE8 */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00823820U; e += 4; /* mov eax, [ebx + 0x00823820] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_POST_FLR_SS1_OFF); e += 4;

  /* Read post-FLR PLM (BAR0 + 0x00823804) -> high_telem_dest + 0xEC */
  *e++ = 0x8B; *e++ = 0x83; *(UINT32 *)e = 0x00823804U; e += 4; /* mov eax, [ebx + 0x00823804] */
  *e++ = 0xA3; *(UINT32 *)e = (UINT32)(high_telem_dest + GU_TELEM_POST_FLR_PLM_OFF); e += 4;

  /* Jump over fault handler to common teardown */
  skip_fault_jmp = e;
  *e++ = 0xEB; *e++ = 0x00;                         /* jmp short .common_teardown */
  } /* end !is_turing */

  /* .fault: */
  INT32 fdisp1 = (INT32)(e - (fault_jmp1 + 6));
  *(INT32 *)(fault_jmp1 + 2) = fdisp1;
  INT32 fdisp2 = (INT32)(e - (fault_jmp2 + 6));
  *(INT32 *)(fault_jmp2 + 2) = fdisp2;

  *e++ = 0xC7; *e++ = 0x05; *(UINT32 *)e = (UINT32)(high_telem_dest + 0x84); e += 4;
  *e++ = 0x03; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; /* mov dword [dest+0x84], 3 (Fault) */

  /* .common_teardown: Restore GPU and Bridge PCI config to pre-trampoline state */
  skip_fault_jmp[1] = (UINT8)(e - (skip_fault_jmp + 2));
  *e++ = 0xC7; *e++ = 0x05; *(UINT32 *)e = (UINT32)(high_telem_dest + 0x80); e += 4;
  *e++ = 0x4B; *e++ = 0x4C; *e++ = 0x4E; *e++ = 0x55; /* mov dword [dest+0x80], 0x554E4C4B ('UNLK') */

  /* Assert that telemetry mirror (+0x0880..+0x08EF) ends strictly before RM_IDTR (0x0900) */
  if ((GU_TRAMP_REAL_FACS_MIRROR_OFF + (28U * sizeof(UINT32))) > GU_TRAMP_RM_IDTR_OFF) {
    return 0;
  }

  /* Mirror 28 DWORDs (112 bytes, +0x80..+0xEF) from high_telem_dest + 0x80 to TrampolinePhys + GU_TRAMP_REAL_FACS_MIRROR_OFF (0x0880) (v1.8.59) */
  *e++ = 0xBE; *(UINT32 *)e = (UINT32)(high_telem_dest + 0x80); e += 4; /* mov esi, high_telem_dest + 0x80 */
  *e++ = 0xBF; *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_REAL_FACS_MIRROR_OFF); e += 4; /* mov edi, TrampolinePhys + 0x0880 */
  *e++ = 0xB9; *e++ = 0x1C; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00;     /* mov ecx, 28 (112 bytes) */
  *e++ = 0xFC;                                                           /* cld */
  *e++ = 0xF3; *e++ = 0xA5;                                             /* rep movsd */

  /* ==================== 4-STAGE PCIE TEARDOWN (v1.9.0: DYNAMIC GPU + LEAF->ROOT BRIDGES, PRESERVE 0x18 BUS NUMBERS) ==================== */
  /* Stage 1: Restore GPU Command register */
  *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C; *e++ = 0x00; *e++ = 0x00; /* mov edx, 0x0CF8 */
  *e++ = 0xB8; *(UINT32 *)e = (gpu_bdf_base | 0x04U); e += 4;      /* mov eax, gpu_bdf_base | 0x04 */
  *e++ = 0xEF;                                       /* out dx, eax */
  *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
  *e++ = 0xA1; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xB8); e += 4; /* mov eax, [dest+0xB8] */
  *e++ = 0xEF;                                       /* out dx, eax */

  /* Stage 2: Restore GPU BAR0 */
  *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
  *e++ = 0xB8; *(UINT32 *)e = (gpu_bdf_base | 0x10U); e += 4;      /* mov eax, gpu_bdf_base | 0x10 */
  *e++ = 0xEF;                                       /* out dx, eax */
  *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
  *e++ = 0xA1; *(UINT32 *)e = (UINT32)(high_telem_dest + 0xBC); e += 4; /* mov eax, [dest+0xBC] */
  *e++ = 0xEF;                                       /* out dx, eax */

  /* Stage 3 & 4: Restore Bridge Memory Base/Limit (0x20) and Command (0x04) Leaf -> Root (0x18 INTENTIONALLY OMITTED) */
  if (bridge_count > 0) {
    *e++ = 0xBE; *(UINT32 *)e = (UINT32)(TrampolinePhys + GU_TRAMP_BRIDGE_TBL_OFF + ((bridge_count - 1U) * GU_TRAMP_BRIDGE_ENTRY_SIZE)); e += 4; /* mov esi, last_bridge */
    *e++ = 0xB9; *(UINT32 *)e = bridge_count; e += 4; /* mov ecx, bridge_count */
    UINT8 *td_br_loop = e;
    *e++ = 0x8B; *e++ = 0x3E;                         /* mov edi, [esi] (bdf_base) */
    *e++ = 0x85; *e++ = 0xFF;                         /* test edi, edi */
    *e++ = 0x74;                                       /* jz .td_br_next */
    UINT8 *td_br_skip = e++;

    *e++ = 0xBA; *e++ = 0xF8; *e++ = 0x0C; *e++ = 0x00; *e++ = 0x00; /* mov edx, 0x0CF8 */
    *e++ = 0x89; *e++ = 0xF8;                         /* mov eax, edi */
    *e++ = 0xEF;                                       /* out dx, eax */
    *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
    *e++ = 0xED;                                       /* in eax, dx */
    *e++ = 0x83; *e++ = 0xF8; *e++ = 0xFF;             /* cmp eax, -1 */
    *e++ = 0x74;                                       /* je .td_br_next */
    UINT8 *td_br_skip2 = e++;

    /* Stage 3: Bridge Memory Base/Limit (0x20) */
    *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
    *e++ = 0x89; *e++ = 0xF8;                         /* mov eax, edi */
    *e++ = 0x0C; *e++ = 0x20;                         /* or al, 0x20 */
    *e++ = 0xEF;                                       /* out dx, eax */
    *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
    *e++ = 0x8B; *e++ = 0x46; *e++ = (UINT8)GU_TRAMP_BRIDGE_SAVED_MEM_OFF; /* mov eax, [esi + 12] */
    *e++ = 0xEF;                                       /* out dx, eax */

    /* Stage 4: Bridge Command (0x04) */
    *e++ = 0xB2; *e++ = 0xF8;                         /* mov dl, 0xF8 */
    *e++ = 0x89; *e++ = 0xF8;                         /* mov eax, edi */
    *e++ = 0x0C; *e++ = 0x04;                         /* or al, 0x04 */
    *e++ = 0xEF;                                       /* out dx, eax */
    *e++ = 0xB2; *e++ = 0xFC;                         /* mov dl, 0xFC */
    *e++ = 0x8B; *e++ = 0x46; *e++ = (UINT8)GU_TRAMP_BRIDGE_SAVED_CMD_OFF; /* mov eax, [esi + 8] */
    *e++ = 0xEF;                                       /* out dx, eax */

    *td_br_skip  = (UINT8)(e - (td_br_skip + 1));
    *td_br_skip2 = (UINT8)(e - (td_br_skip2 + 1));
    *e++ = 0x83; *e++ = 0xEE; *e++ = (UINT8)GU_TRAMP_BRIDGE_ENTRY_SIZE; /* sub esi, 16 */
    *e++ = 0x49;                                       /* dec ecx */
    *e++ = 0x75;                                       /* jnz .td_br_loop */
    e[0] = (UINT8)(td_br_loop - (e + 1)); e++;
  }

  /*
   * CRITICAL FOR S3 DISPLAY WAKE (v1.9.0):
   * Stage 5 (Restoring upstream Bridge Offset 0x18 Bus Numbers) is INTENTIONALLY OMITTED!
   * Every upstream Root Port / Switch bridge along the GPU chain retains its programmed Pri/Sec/Sub
   * bus numbers across wake so PCI transactions reach the GPU when Windows and nvlddmkm.sys resume.
   */

  /* Transition to 16-Bit Protected Mode: jmp far 0x0018:pm16_offset */
  *e++ = 0xEA;                                       /* jmp ptr16:32 */
  UINT8 *pm16_jmp_target = e;
  *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; *e++ = 0x00; /* placeholder dword offset */
  *e++ = 0x18; *e++ = 0x00;                         /* Selector 0x0018 */

  /* ==================== 16-BIT PROTECTED MODE (BITS 16) ==================== */
  UINT8 *pm16_start = e;
  UINT32 pm16_offset_in_seg = (UINT32)((TrampolinePhys & 0xFFFFULL) + (UINT32)(pm16_start - Buffer));
  *(UINT32 *)pm16_jmp_target = pm16_offset_in_seg;

  /* Load 16-bit data segment selector 0x0020 */
  *e++ = 0xB8; *e++ = 0x20; *e++ = 0x00;             /* mov ax, 0x0020 */
  *e++ = 0x8E; *e++ = 0xD8;                         /* mov ds, ax */
  *e++ = 0x8E; *e++ = 0xC0;                         /* mov es, ax */
  *e++ = 0x8E; *e++ = 0xE0;                         /* mov fs, ax */
  *e++ = 0x8E; *e++ = 0xE8;                         /* mov gs, ax */
  *e++ = 0x8E; *e++ = 0xD0;                         /* mov ss, ax */

  /* Clear CR0.PE (Bit 0) to return to Real Mode */
  *e++ = 0x66; *e++ = 0x0F; *e++ = 0x20; *e++ = 0xC0; /* mov eax, cr0 */
  *e++ = 0x24; *e++ = 0xFE;                         /* and al, 0xFE */
  *e++ = 0x66; *e++ = 0x0F; *e++ = 0x22; *e++ = 0xC0; /* mov cr0, eax */

  /* Far jump to 16-Bit Real Mode (0x9E00:rm_exit_off) */
  *e++ = 0xEA;                                       /* jmp ptr16:16 */
  UINT8 *rm_jmp_target = e;
  *e++ = 0x00; *e++ = 0x00;                         /* placeholder word offset */
  UINT16 rm_seg = (UINT16)(TrampolinePhys >> 4);
  *e++ = (UINT8)(rm_seg & 0xFF);
  *e++ = (UINT8)((rm_seg >> 8) & 0xFF);             /* Real Mode Segment (0x9E00) */

  /* ==================== 16-BIT REAL MODE (BITS 16) ==================== */
  UINT8 *rm_exit = e;
  UINT16 rm_exit_off = (UINT16)(rm_exit - Buffer);
  *(UINT16 *)rm_jmp_target = rm_exit_off;

  /* Reload real-mode data segment registers with CS (0x9E00) */
  *e++ = 0x8C; *e++ = 0xC8;                         /* mov ax, cs */
  *e++ = 0x8E; *e++ = 0xD8;                         /* mov ds, ax */
  *e++ = 0x8E; *e++ = 0xC0;                         /* mov es, ax */

  /* Restore BIOS SP / SS saved at entry [GU_TRAMP_BIOS_SP_OFF] / [GU_TRAMP_BIOS_SS_OFF] */
  *e++ = 0x8E; *e++ = 0x16; *e++ = (UINT8)(GU_TRAMP_BIOS_SS_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_BIOS_SS_OFF >> 8); /* mov ss, [GU_TRAMP_BIOS_SS_OFF] */
  *e++ = 0x8B; *e++ = 0x26; *e++ = (UINT8)(GU_TRAMP_BIOS_SP_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_BIOS_SP_OFF >> 8); /* mov sp, [GU_TRAMP_BIOS_SP_OFF] */

  /* Zero general purpose registers for clean Windows handoff */
  *e++ = 0x66; *e++ = 0x31; *e++ = 0xC0;             /* xor eax, eax */
  *e++ = 0x66; *e++ = 0x31; *e++ = 0xDB;             /* xor ebx, ebx */
  *e++ = 0x66; *e++ = 0x31; *e++ = 0xC9;             /* xor ecx, ecx */
  *e++ = 0x66; *e++ = 0x31; *e++ = 0xD2;             /* xor edx, edx */
  *e++ = 0x66; *e++ = 0x31; *e++ = 0xF6;             /* xor esi, esi */
  *e++ = 0x66; *e++ = 0x31; *e++ = 0xFF;             /* xor edi, edi */
  *e++ = 0x66; *e++ = 0x31; *e++ = 0xED;             /* xor ebp, ebp */

  /* Far indirect jump directly to Windows HalpRMStub */
  *e++ = 0x2E; *e++ = 0xFF; *e++ = 0x2E; *e++ = (UINT8)(GU_TRAMP_FAR_JUMP_OFF & 0xFFU); *e++ = (UINT8)(GU_TRAMP_FAR_JUMP_OFF >> 8); /* jmp far ptr cs:[GU_TRAMP_FAR_JUMP_OFF] */

  if ((UINT32)(e - Buffer) > GU_TRAMP_FAR_JUMP_OFF) {
    /* Machine code exceeded GU_TRAMP_ENVELOPE_SIZE (2560 bytes, would overwrite telemetry area at 0x0A00) */
    return 0;
  }

  return (UINT32)(e - Buffer);
}

UINT32 GuAcpiBuildTrampolineCodeEx(
    OUT UINT8 *Buffer,
    IN UINT32 BufferSize,
    IN EFI_PHYSICAL_ADDRESS TrampolinePhys,
    IN EFI_PHYSICAL_ADDRESS ContextPhys,
    IN EFI_PHYSICAL_ADDRESS ShadowFacsPhys,
    IN EFI_PHYSICAL_ADDRESS TelemetryPhys,
    IN EFI_PHYSICAL_ADDRESS GpuBar0Phys,
    IN UINT32 RootPortLinkReg,
    IN UINT32 GpuPmcsrReg,
    IN EFI_PHYSICAL_ADDRESS FwsecDmaPhys,
    IN CONST GU_S3_RESUME_CONTEXT *Context OPTIONAL
) {
  return GuAcpiBuildTrampolineCodeChainEx(
      Buffer, BufferSize, TrampolinePhys, ContextPhys, ShadowFacsPhys,
      TelemetryPhys, GpuBar0Phys, RootPortLinkReg, GpuPmcsrReg, FwsecDmaPhys, Context, NULL
  );
}

UINT32 GuAcpiBuildTrampolineCode(
    OUT UINT8 *Buffer,
    IN UINT32 BufferSize,
    IN EFI_PHYSICAL_ADDRESS TrampolinePhys,
    IN EFI_PHYSICAL_ADDRESS ContextPhys,
    IN EFI_PHYSICAL_ADDRESS ShadowFacsPhys,
    IN EFI_PHYSICAL_ADDRESS TelemetryPhys,
    IN EFI_PHYSICAL_ADDRESS GpuBar0Phys,
    IN UINT32 RootPortLinkReg,
    IN UINT32 GpuPmcsrReg,
    IN EFI_PHYSICAL_ADDRESS FwsecDmaPhys
) {
  return GuAcpiBuildTrampolineCodeEx(
      Buffer, BufferSize, TrampolinePhys, ContextPhys, ShadowFacsPhys,
      TelemetryPhys, GpuBar0Phys, RootPortLinkReg, GpuPmcsrReg, FwsecDmaPhys, NULL
  );
}

/*
 * Discovers the complete upstream PCIe bridge chain (Root -> Leaf, up to MaxBridges) leading to target_bus.
 * Primary path uses EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL (walking from Bus 0 down sec <= target_bus <= sub)
 * so Root Ports without EFI_PCI_IO_PROTOCOL handles (e.g. AMI Aptio V) are always discovered.
 * Fallback uses EFI_PCI_IO_PROTOCOL handles only when RootBridgeIo yields 0 bridges.
 */
static UINT32 GuDiscoverUpstreamBridgeChain(
    IN EFI_BOOT_SERVICES *bs,
    IN UINT16 target_seg,
    IN UINT8 target_bus,
    OUT GU_S3_BRIDGE_DESC *OutBridges,
    IN UINT32 MaxBridges
) {
  if (!OutBridges || MaxBridges == 0) return 0;
  memset(OutBridges, 0, sizeof(GU_S3_BRIDGE_DESC) * MaxBridges);
  if (target_bus == 0 || !bs || !bs->LocateHandleBuffer || !bs->HandleProtocol || !bs->FreePool) {
    return 0;
  }

  /* 1. Primary Path: EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL recursive bus walk starting at current_bus = 0 */
  {
    EFI_GUID rb_guid = EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL_GUID;
    EFI_HANDLE *rb_handles = NULL;
    UINTN rb_count = 0;
    EFI_STATUS rbs = bs->LocateHandleBuffer(ByProtocol, &rb_guid, NULL, &rb_count, &rb_handles);
    if (!EFI_ERROR(rbs) && rb_handles && rb_count > 0) {
      UINT32 rb_matched = 0;
      for (UINTN ri = 0; ri < rb_count && rb_matched == 0; ri++) {
        EFI_PCI_ROOT_BRIDGE_IO_PROTOCOL *root_io = NULL;
        if (EFI_ERROR(bs->HandleProtocol(rb_handles[ri], &rb_guid, (VOID **)&root_io)) || !root_io) {
          continue;
        }
        if (root_io->SegmentNumber != (UINT32)target_seg || !root_io->Pci.Read) {
          continue;
        }

        UINT8 current_bus = 0;
        while (rb_matched < MaxBridges) {
          BOOLEAN found_next = FALSE;
          for (UINT8 dev = 0; dev < 32U && !found_next; dev++) {
            UINT16 vid0 = 0xFFFFU;
            if (EFI_ERROR(root_io->Pci.Read(root_io, EfiPciWidthUint16, EFI_PCI_ADDRESS(current_bus, dev, 0, 0x00U), 1, &vid0)) ||
                vid0 == 0xFFFFU || vid0 == 0x0000U) {
              continue;
            }
            UINT8 hdr0 = 0;
            if (EFI_ERROR(root_io->Pci.Read(root_io, EfiPciWidthUint8, EFI_PCI_ADDRESS(current_bus, dev, 0, 0x0EU), 1, &hdr0))) {
              continue;
            }
            UINT8 max_func = (hdr0 & 0x80U) ? 7U : 0U;
            for (UINT8 func = 0; func <= max_func; func++) {
              UINT8 hdr_type = hdr0;
              if (func > 0) {
                UINT16 vidf = 0xFFFFU;
                if (EFI_ERROR(root_io->Pci.Read(root_io, EfiPciWidthUint16, EFI_PCI_ADDRESS(current_bus, dev, func, 0x00U), 1, &vidf)) ||
                    vidf == 0xFFFFU || vidf == 0x0000U) {
                  continue;
                }
                if (EFI_ERROR(root_io->Pci.Read(root_io, EfiPciWidthUint8, EFI_PCI_ADDRESS(current_bus, dev, func, 0x0EU), 1, &hdr_type))) {
                  continue;
                }
              }
              if ((hdr_type & 0x7FU) != 0x01U) continue; /* Not a PCI-to-PCI Bridge */

              UINT32 r18 = 0xFFFFFFFFU;
              if (EFI_ERROR(root_io->Pci.Read(root_io, EfiPciWidthUint32, EFI_PCI_ADDRESS(current_bus, dev, func, 0x18U), 1, &r18)) ||
                  r18 == 0xFFFFFFFFU) {
                continue;
              }
              UINT8 sec = (UINT8)((r18 >> 8) & 0xFFU);
              UINT8 sub = (UINT8)((r18 >> 16) & 0xFFU);
              if (sub >= sec && sec > current_bus && sec <= target_bus && target_bus <= sub) {
                UINT32 bdf_base = 0x80000000U | ((UINT32)current_bus << 16) | ((UINT32)dev << 11) | ((UINT32)func << 8);
                UINT32 link_reg = 0;
                UINT8 cap_ptr = 0;
                (VOID)root_io->Pci.Read(root_io, EfiPciWidthUint8, EFI_PCI_ADDRESS(current_bus, dev, func, 0x34U), 1, &cap_ptr);
                UINTN steps = 0;
                while (cap_ptr >= 0x40U && cap_ptr <= 0xFCU && (cap_ptr & 3U) == 0U && ++steps < 48U) {
                  UINT8 cap_id = 0, next_ptr = 0;
                  (VOID)root_io->Pci.Read(root_io, EfiPciWidthUint8, EFI_PCI_ADDRESS(current_bus, dev, func, cap_ptr), 1, &cap_id);
                  (VOID)root_io->Pci.Read(root_io, EfiPciWidthUint8, EFI_PCI_ADDRESS(current_bus, dev, func, (UINT8)(cap_ptr + 1U)), 1, &next_ptr);
                  if (cap_id == 0x10U) {
                    link_reg = bdf_base | ((UINT32)(cap_ptr + 0x10U) & ~3U);
                    break;
                  }
                  cap_ptr = next_ptr;
                }
                OutBridges[rb_matched].bdf_base = bdf_base;
                OutBridges[rb_matched].bus_val  = r18 & 0x00FFFFFFU;
                OutBridges[rb_matched].link_reg = link_reg;
                rb_matched++;
                current_bus = sec;
                found_next = TRUE;
                break;
              }
            }
          }
          if (!found_next || current_bus >= target_bus) break;
        }
      }
      bs->FreePool(rb_handles);
      if (rb_matched > 0) return rb_matched;
    } else if (rb_handles) {
      bs->FreePool(rb_handles);
    }
  }

  /* 2. Fallback Path (only when RootBridgeIo returned 0 bridges): scan EFI_PCI_IO_PROTOCOL handles */
  typedef struct {
    UINT8 sec;
    GU_S3_BRIDGE_DESC desc;
  } GU_BRIDGE_CAND;

  GU_BRIDGE_CAND cands[64];
  UINT32 matched = 0;

  EFI_GUID pci_guid = EFI_PCI_IO_PROTOCOL_GUID;
  EFI_HANDLE *handles = NULL;
  UINTN count = 0;
  EFI_STATUS s = bs->LocateHandleBuffer(ByProtocol, &pci_guid, NULL, &count, &handles);
  if (EFI_ERROR(s) || !handles) return 0;

  for (UINTN i = 0; i < count && matched < 64U; i++) {
    EFI_PCI_IO_PROTOCOL *io = NULL;
    if (EFI_ERROR(bs->HandleProtocol(handles[i], &pci_guid, (VOID **)&io)) || !io) continue;

    UINT8 hdr_type = 0;
    (VOID)io->Pci.Read(io, EfiPciIoWidthUint8, 0x0E, 1, &hdr_type);
    if ((hdr_type & 0x7FU) != 0x01U) continue; /* Not a PCI-to-PCI Bridge */

    UINTN seg = 0, bus = 0, dev = 0, func = 0;
    if (!io->GetLocation || EFI_ERROR(io->GetLocation(io, &seg, &bus, &dev, &func)) || seg != (UINTN)target_seg) {
      continue;
    }

    UINT8 pri = 0, sec = 0, sub = 0;
    (VOID)io->Pci.Read(io, EfiPciIoWidthUint8, 0x18, 1, &pri);
    (VOID)io->Pci.Read(io, EfiPciIoWidthUint8, 0x19, 1, &sec);
    (VOID)io->Pci.Read(io, EfiPciIoWidthUint8, 0x1A, 1, &sub);
    if (sub < sec) sub = sec;

    if (sec > 0 && sec <= target_bus && target_bus <= sub) {
      UINT32 bdf_base = 0x80000000U | ((UINT32)bus << 16) | ((UINT32)dev << 11) | ((UINT32)func << 8);
      UINT32 link_reg = 0;
      UINT8 cap_ptr = 0;
      (VOID)io->Pci.Read(io, EfiPciIoWidthUint8, 0x34, 1, &cap_ptr);
      UINTN steps = 0;
      while (cap_ptr >= 0x40U && cap_ptr <= 0xFCU && (cap_ptr & 3U) == 0U && ++steps < 48U) {
        UINT8 cap_id = 0, next_ptr = 0;
        (VOID)io->Pci.Read(io, EfiPciIoWidthUint8, cap_ptr, 1, &cap_id);
        (VOID)io->Pci.Read(io, EfiPciIoWidthUint8, cap_ptr + 1, 1, &next_ptr);
        if (cap_id == 0x10U) {
          link_reg = bdf_base | ((UINT32)(cap_ptr + 0x10U) & ~3U);
          break;
        }
        cap_ptr = next_ptr;
      }
      cands[matched].sec = sec;
      cands[matched].desc.bdf_base = bdf_base;
      cands[matched].desc.bus_val  = ((UINT32)sub << 16) | ((UINT32)sec << 8) | (UINT32)pri;
      cands[matched].desc.link_reg = link_reg;
      matched++;
    }
  }
  bs->FreePool(handles);

  /* Sort ascending by secondary bus number: Root Port first (index 0), Leaf Bridge last */
  for (UINT32 a = 0; a < matched; a++) {
    for (UINT32 b = a + 1; b < matched; b++) {
      if (cands[b].sec < cands[a].sec) {
        GU_BRIDGE_CAND tmp = cands[a];
        cands[a] = cands[b];
        cands[b] = tmp;
      }
    }
  }

  UINT32 out_count = (matched <= MaxBridges) ? matched : MaxBridges;
  UINT32 start_idx = (matched > MaxBridges) ? (matched - MaxBridges) : 0U;
  for (UINT32 k = 0; k < out_count; k++) {
    OutBridges[k] = cands[start_idx + k].desc;
  }
  return out_count;
}

/*
 * Discovers the PCIe Link Control & Status Register on the direct parent bridge (sec == target_bus).
 * Returns 0 without any blind 0:3:1 fallback if no upstream bridge is discovered.
 */
static UINT32 GuFindRootPortLinkReg(EFI_BOOT_SERVICES *bs, UINT16 target_seg, UINT8 target_bus) {
  GU_S3_BRIDGE_DESC chain[GU_S3_MAX_BRIDGES];
  UINT32 n = GuDiscoverUpstreamBridgeChain(bs, target_seg, target_bus, chain, GU_S3_MAX_BRIDGES);
  if (n == 0) return 0U;
  if (chain[n - 1U].link_reg != 0) return chain[n - 1U].link_reg;
  for (UINT32 i = n; i > 0; i--) {
    if (chain[i - 1U].link_reg != 0) return chain[i - 1U].link_reg;
  }
  return 0U;
}

/*
 * Discovers the Power Management Control/Status Register (PMCSR) on the GPU via PCI Cap 0x01.
 */
static UINT32 GuFindGpuPmcsrReg(EFI_BOOT_SERVICES *bs, EFI_PCI_IO_PROTOCOL *gpu_io, UINT8 gpu_bus, UINT8 gpu_dev, UINT8 gpu_func) {
  UINT32 gpu_bdf_base = 0x80000000U | ((UINT32)gpu_bus << 16) | ((UINT32)gpu_dev << 11) | ((UINT32)gpu_func << 8);
  UINT32 fallback_reg = gpu_bdf_base | 0x64U; /* Default pm_cap=0x60 + 0x04 */
  if (Gu.pm_cap >= 0x40 && Gu.pm_cap <= 0xFC) {
    UINT32 reg_off = (UINT32)(Gu.pm_cap + 0x04);
    return gpu_bdf_base | (reg_off & ~3U);
  }

  if (!gpu_io && bs && bs->LocateHandleBuffer && bs->HandleProtocol && bs->FreePool) {
    EFI_GUID pci_guid = EFI_PCI_IO_PROTOCOL_GUID;
    EFI_HANDLE *handles = NULL;
    UINTN count = 0;
    if (!EFI_ERROR(bs->LocateHandleBuffer(ByProtocol, &pci_guid, NULL, &count, &handles)) && handles) {
      for (UINTN i = 0; i < count; i++) {
        EFI_PCI_IO_PROTOCOL *io = NULL;
        if (!EFI_ERROR(bs->HandleProtocol(handles[i], &pci_guid, (VOID **)&io)) && io) {
          UINTN seg = 0, bus = 0, dev = 0, func = 0;
          if (io->GetLocation && !EFI_ERROR(io->GetLocation(io, &seg, &bus, &dev, &func))) {
            if (bus == gpu_bus && dev == gpu_dev && func == gpu_func) {
              gpu_io = io;
              break;
            }
          }
        }
      }
      bs->FreePool(handles);
    }
  }

  if (gpu_io) {
    UINT8 cap_ptr = 0;
    (VOID)gpu_io->Pci.Read(gpu_io, EfiPciIoWidthUint8, 0x34, 1, &cap_ptr);
    UINTN steps = 0;
    while (cap_ptr >= 0x40 && cap_ptr <= 0xFC && (cap_ptr & 3) == 0 && ++steps < 48) {
      UINT8 cap_id = 0, next_ptr = 0;
      (VOID)gpu_io->Pci.Read(gpu_io, EfiPciIoWidthUint8, cap_ptr, 1, &cap_id);
      (VOID)gpu_io->Pci.Read(gpu_io, EfiPciIoWidthUint8, cap_ptr + 1, 1, &next_ptr);
      if (cap_id == 0x01) { /* PCI Power Management Capability */
        UINT32 reg_off = (UINT32)(cap_ptr + 0x04);
        UINTN seg = 0, bus = gpu_bus, dev = 0, func = 0;
        if (gpu_io->GetLocation) {
          (VOID)gpu_io->GetLocation(gpu_io, &seg, &bus, &dev, &func);
        }
        UINT32 pci_addr = 0x80000000U | ((UINT32)bus << 16) | ((UINT32)dev << 11) | ((UINT32)func << 8) | (reg_off & ~3U);
        return pci_addr;
      }
      cap_ptr = next_ptr;
    }
  }

  return fallback_reg;
}

/*
 * Allocates a dedicated 4KB telemetry page of EfiRuntimeServicesData
 * strictly OUTSIDE the 27MB NVS zone (0xDADDA000..0xDC8DA000) so that nt!HalpRestoreNvsArea
 * does NOT overwrite it during S3 wake (v1.8.46c), and Windows NT maps it via SetVirtualAddressMap()
 * so that kd.exe can read it via !dd in Windows (v1.8.62).
 */
static EFI_PHYSICAL_ADDRESS GuAcpiAllocateTelemetryPage(
    IN EFI_BOOT_SERVICES *bs
) {
  if (!bs || !bs->AllocatePages) return 0;

  EFI_PHYSICAL_ADDRESS telem_phys = 0;
  EFI_STATUS s;

  /* Strategy 0: Try fixed clean address below 27MB NVS zone (v1.8.62) */
  telem_phys = 0xDADD9000ULL;
  s = bs->AllocatePages(AllocateAddress, EfiRuntimeServicesData, 1, &telem_phys);
  if (!EFI_ERROR(s)) {
    memset((VOID *)(UINTN)telem_phys, 0, 4096);
    return telem_phys;
  }

  /* Strategy 1: AllocateMaxAddress <= 0xDADD9000 (below 27MB NVS block) as EfiRuntimeServicesData */
  telem_phys = 0xDADD9000ULL;
  s = bs->AllocatePages(AllocateMaxAddress, EfiRuntimeServicesData, 1, &telem_phys);
  if (!EFI_ERROR(s) && telem_phys >= 0x00100000ULL && (telem_phys < 0xDADDA000ULL || telem_phys >= 0xDC8DA000ULL)) {
    memset((VOID *)(UINTN)telem_phys, 0, 4096);
    return telem_phys;
  }

  /* Strategy 2: Try candidate physical addresses outside the NVS zone */
  static const EFI_PHYSICAL_ADDRESS candidate_addrs[] = {
    0xD8261000ULL, 0xDA000000ULL, 0xD9000000ULL, 0xD8000000ULL,
    0xDD000000ULL, 0xDE000000ULL, 0xDF000000ULL
  };
  for (UINTN i = 0; i < sizeof(candidate_addrs)/sizeof(candidate_addrs[0]); i++) {
    telem_phys = candidate_addrs[i];
    s = bs->AllocatePages(AllocateAddress, EfiRuntimeServicesData, 1, &telem_phys);
    if (!EFI_ERROR(s)) {
      memset((VOID *)(UINTN)telem_phys, 0, 4096);
      return telem_phys;
    }
  }

  /* Strategy 3: AllocateMaxAddress 4GB with NVS bounds check as EfiRuntimeServicesData */
  telem_phys = 0xFFFFFFFFULL;
  s = bs->AllocatePages(AllocateMaxAddress, EfiRuntimeServicesData, 1, &telem_phys);
  if (!EFI_ERROR(s)) {
    if (telem_phys < 0xDADDA000ULL || telem_phys >= 0xDC8DA000ULL) {
      memset((VOID *)(UINTN)telem_phys, 0, 4096);
      return telem_phys;
    }
    if (bs->FreePages) {
      bs->FreePages(telem_phys, 1);
    }
  }

  return 0;
}

static BOOLEAN GuAcpiEnsureRealFacsVector(
    IN OUT EFI_ACPI_2_0_FIRMWARE_ACPI_CONTROL_STRUCTURE *RealFacs,
    IN EFI_PHYSICAL_ADDRESS TrampolinePhys
) {
  if (!RealFacs || !TrampolinePhys || RealFacs->Length < 32U) return FALSE;
  BOOLEAN rearmed = (RealFacs->FirmwareWakingVector != (UINT32)TrampolinePhys) ||
                    (RealFacs->XFirmwareWakingVector != 0) ||
                    (RealFacs->Flags != 0);
  RealFacs->FirmwareWakingVector = (UINT32)TrampolinePhys;
  RealFacs->XFirmwareWakingVector = 0;
  RealFacs->Flags = 0;
  if (RealFacs->Length >= 64) {
    UINT8 *rf_raw = (UINT8 *)RealFacs;
    *(UINT32 *)(rf_raw + 0x20) = 0; /* Version at +0x20 */
    *(UINT32 *)(rf_raw + 0x24) = 0; /* OspmFlags at +0x24 */
  }
  return rearmed;
}

static EFI_STATUS GuAcpiPopulateShadowChainTables(
    IN EFI_BOOT_SERVICES *bs,
    IN OUT GU_ACPI_FACS_INFO *Info,
    IN UINT8 *high_acpi_base,
    IN EFI_PHYSICAL_ADDRESS high_acpi_phys,
    IN EFI_PHYSICAL_ADDRESS shadow_facs_phys
) {
  if (!Info || !Info->fadt || !Info->rsdp || !high_acpi_base || !high_acpi_phys || !shadow_facs_phys) {
    return EFI_INVALID_PARAMETER;
  }

  /* Shadow FADT at HighAcpiPage + 0x200 */
  EFI_PHYSICAL_ADDRESS shadow_fadt_phys = high_acpi_phys + GU_HIGH_SHADOW_FADT_OFF;
  EFI_ACPI_2_0_FIXED_ACPI_DESCRIPTION_TABLE *shadow_fadt =
      (EFI_ACPI_2_0_FIXED_ACPI_DESCRIPTION_TABLE *)(high_acpi_base + GU_HIGH_SHADOW_FADT_OFF);
  UINT32 max_fadt_len = GU_HIGH_SHADOW_FACS_OFF - GU_HIGH_SHADOW_FADT_OFF;
  UINT32 fadt_len = Info->fadt->Header.Length;
  if (fadt_len < sizeof(EFI_ACPI_DESCRIPTION_HEADER) || fadt_len > max_fadt_len) {
    return EFI_BAD_BUFFER_SIZE;
  }
  memcpy(shadow_fadt, Info->fadt, fadt_len);
  shadow_fadt->FirmwareCtrl = (UINT32)shadow_facs_phys;
  if (fadt_len >= 140) {
    shadow_fadt->XFirmwareCtrl = 0;
  }
  shadow_fadt->Header.Checksum = 0;
  shadow_fadt->Header.Checksum = GuAcpiCalcChecksum8(shadow_fadt, fadt_len);

  /* Shadow XSDT at HighAcpiPage + 0x080 (or cached NVS page if > 384 bytes) */
  EFI_ACPI_DESCRIPTION_HEADER *shadow_xsdt = NULL;
  EFI_PHYSICAL_ADDRESS shadow_xsdt_phys = 0;
  if (Info->xsdt != NULL) {
    UINT32 max_inline_xsdt = GU_HIGH_SHADOW_FADT_OFF - GU_HIGH_SHADOW_XSDT_OFF;
    if (Info->xsdt->Length <= max_inline_xsdt) {
      shadow_xsdt = (EFI_ACPI_DESCRIPTION_HEADER *)(high_acpi_base + GU_HIGH_SHADOW_XSDT_OFF);
      shadow_xsdt_phys = high_acpi_phys + GU_HIGH_SHADOW_XSDT_OFF;
    } else {
      UINTN needed_pages = ((UINTN)Info->xsdt->Length + 4095U) / 4096U;
      if (mShadowState.shadow_xsdt != NULL && mShadowState.shadow_xsdt_alloc_pages >= needed_pages) {
        shadow_xsdt = (EFI_ACPI_DESCRIPTION_HEADER *)mShadowState.shadow_xsdt;
        shadow_xsdt_phys = mShadowState.shadow_xsdt_phys;
      } else if (bs && bs->AllocatePages) {
        EFI_PHYSICAL_ADDRESS alloc_phys = 0xFFFFFFFFULL;
        EFI_STATUS as = bs->AllocatePages(AllocateMaxAddress, EfiACPIMemoryNVS, needed_pages, &alloc_phys);
        if (!EFI_ERROR(as)) {
          shadow_xsdt = (EFI_ACPI_DESCRIPTION_HEADER *)(UINTN)alloc_phys;
          shadow_xsdt_phys = alloc_phys;
          mShadowState.shadow_xsdt = (VOID *)shadow_xsdt;
          mShadowState.shadow_xsdt_phys = shadow_xsdt_phys;
          mShadowState.shadow_xsdt_alloc_pages = needed_pages;
        }
      }
    }
  }

  if (shadow_xsdt != NULL && Info->xsdt != NULL) {
    memcpy(shadow_xsdt, Info->xsdt, Info->xsdt->Length);
    if (Info->xsdt_fadt_index >= 0) {
      UINT8 *entry_ptr = ((UINT8 *)shadow_xsdt) + sizeof(EFI_ACPI_DESCRIPTION_HEADER);
      UINT64 sf_phys64 = (UINT64)shadow_fadt_phys;
      memcpy(entry_ptr + Info->xsdt_fadt_index * sizeof(UINT64), &sf_phys64, sizeof(UINT64));
    }
    shadow_xsdt->Checksum = 0;
    shadow_xsdt->Checksum = GuAcpiCalcChecksum8(shadow_xsdt, shadow_xsdt->Length);
  }

  /* Shadow RSDP at HighAcpiPage + 0x000 */
  EFI_ACPI_2_0_ROOT_SYSTEM_DESCRIPTION_POINTER *shadow_rsdp =
      (EFI_ACPI_2_0_ROOT_SYSTEM_DESCRIPTION_POINTER *)(high_acpi_base + GU_HIGH_SHADOW_RSDP_OFF);
  EFI_PHYSICAL_ADDRESS shadow_rsdp_phys = high_acpi_phys + GU_HIGH_SHADOW_RSDP_OFF;
  UINT32 max_rsdp_len = GU_HIGH_SHADOW_XSDT_OFF - GU_HIGH_SHADOW_RSDP_OFF;
  BOOLEAN is_acpi2 = (Info->rsdp->Revision >= 2 && Info->rsdp->Length >= 36);
  UINT32 rsdp_len = is_acpi2 ? Info->rsdp->Length : 20U;
  if (rsdp_len > max_rsdp_len) {
    return EFI_BAD_BUFFER_SIZE;
  }
  memcpy(shadow_rsdp, Info->rsdp, rsdp_len);
  if (is_acpi2) {
    shadow_rsdp->XsdtAddress = (UINT64)shadow_xsdt_phys;
  }
  shadow_rsdp->RsdtAddress = Info->rsdp->RsdtAddress;

  shadow_rsdp->Checksum = 0;
  shadow_rsdp->Checksum = GuAcpiCalcChecksum8(shadow_rsdp, 20);
  if (is_acpi2) {
    shadow_rsdp->ExtendedChecksum = 0;
    shadow_rsdp->ExtendedChecksum = GuAcpiCalcChecksum8(shadow_rsdp, rsdp_len);
  }

  Info->shadow_fadt = shadow_fadt;
  Info->shadow_fadt_phys = shadow_fadt_phys;
  Info->shadow_xsdt = shadow_xsdt;
  Info->shadow_xsdt_phys = shadow_xsdt_phys;
  Info->shadow_rsdp = shadow_rsdp;
  Info->shadow_rsdp_phys = shadow_rsdp_phys;
  Info->shadow_rsdp_checksum = shadow_rsdp->Checksum;
  Info->shadow_rsdp_extended_checksum = shadow_rsdp->ExtendedChecksum;
  Info->shadow_xsdt_checksum = shadow_xsdt ? shadow_xsdt->Checksum : 0;

  if (shadow_xsdt_phys != 0 && mShadowState.shadow_xsdt_phys == 0) {
    mShadowState.shadow_xsdt_phys = shadow_xsdt_phys;
  }
  return EFI_SUCCESS;
}

EFI_STATUS GuAcpiRefreshShadowChain(
    OUT GU_ACPI_SHADOW_REFRESH_INFO *RefreshInfo OPTIONAL
) {
  if (RefreshInfo) memset(RefreshInfo, 0, sizeof(*RefreshInfo));
  if (!mShadowState.installed || !mShadowState.system_table ||
      !mShadowState.high_acpi_page || !mShadowState.high_acpi_phys ||
      !mShadowState.shadow_facs_phys) {
    return EFI_NOT_READY;
  }

  GU_ACPI_FACS_INFO info;
  EFI_STATUS s = GuAcpiLocateFadtAndFacs(mShadowState.system_table, &info);
  if (EFI_ERROR(s) || !info.found || !info.rsdp || !info.fadt || !info.real_facs) {
    return EFI_ERROR(s) ? s : EFI_NOT_FOUND;
  }

  s = GuAcpiPopulateShadowChainTables(
      mShadowState.system_table->BootServices,
      &info,
      (UINT8 *)mShadowState.high_acpi_page,
      mShadowState.high_acpi_phys,
      mShadowState.shadow_facs_phys
  );
  if (EFI_ERROR(s)) return s;

  BOOLEAN rearmed = GuAcpiEnsureRealFacsVector(info.real_facs, mShadowState.trampoline_phys);
  mShadowState.orig_rsdp = (VOID *)(UINTN)info.rsdp;
  GuAcpiRecordOrigRsdpSlots(mShadowState.system_table, &info);
  mShadowState.shadow_rsdp = (VOID *)(UINTN)info.shadow_rsdp_phys;

  if (RefreshInfo) {
    RefreshInfo->real_xsdt_checksum = info.xsdt ? info.xsdt->Checksum : 0;
    RefreshInfo->real_fadt_checksum = info.fadt->Header.Checksum;
    RefreshInfo->shadow_xsdt_checksum = info.shadow_xsdt_checksum;
    RefreshInfo->shadow_fadt_checksum = info.shadow_fadt ? info.shadow_fadt->Header.Checksum : 0;
    RefreshInfo->real_xsdt_length = info.xsdt ? info.xsdt->Length : 0;
    RefreshInfo->real_fadt_length = info.fadt->Header.Length;
    RefreshInfo->real_facs_rearmed = rearmed;
  }
  return EFI_SUCCESS;
}

static const EFI_GUID mGuTelemVarGuid = {
  0x454a4dea, 0xdf8b, 0x4766, { 0x8a, 0x38, 0x2e, 0x12, 0xab, 0x24, 0xa2, 0xd0 }
};

static const CHAR16 *const mGuTelemVarNames[4] = {
  L"GuS3TelemetryPage",
  L"GuS3TelemetryPage1",
  L"GuS3TelemetryPage2",
  L"GuS3TelemetryPage3",
};

static EFI_PHYSICAL_ADDRESS GuAcpiReadTelemVar(
    IN EFI_SYSTEM_TABLE *SystemTable,
    IN const CHAR16 *VarName
) {
  if (!SystemTable || !SystemTable->RuntimeServices || !SystemTable->RuntimeServices->GetVariable ||
      !SystemTable->BootServices) return 0;
  UINTN vlen = sizeof(EFI_PHYSICAL_ADDRESS);
  UINT32 vattrs = 0;
  EFI_PHYSICAL_ADDRESS vval = 0;
  EFI_STATUS vs = SystemTable->RuntimeServices->GetVariable(
      (CHAR16 *)VarName, (EFI_GUID *)&mGuTelemVarGuid, &vattrs, &vlen, &vval);
  if (!EFI_ERROR(vs) &&
      vattrs == (EFI_VARIABLE_NON_VOLATILE | EFI_VARIABLE_BOOTSERVICE_ACCESS) &&
      vlen == sizeof(vval) &&
      vval >= 0x00100000ULL && vval < 0x100000000ULL && (vval & 0xFFFULL) == 0ULL &&
      (vval < 0xDADDA000ULL || vval >= 0xDC8DA000ULL) &&
      GuAcpiIsTelemetryPageMappedSafe(SystemTable->BootServices, vval)) {
    return vval;
  }
  return 0;
}

static VOID GuAcpiLogTuringProbeBlock(
    IN UINTN SlotIdx,
    IN EFI_PHYSICAL_ADDRESS PagePhys,
    IN const UINT8 *p
) {
  UINT16 entry_status = *(const UINT16 *)(p + 0x10U);
  UINT16 exit_status  = *(const UINT16 *)(p + 0x12U);
  UINT32 full_vec     = *(const UINT32 *)(p + 0x14U);
  UINT32 chip         = *(const UINT32 *)(p + GU_TELEM_CHIP_ID_OFF);
  UINT32 bar0_target  = *(const UINT32 *)(p + GU_TELEM_BAR0_ASSIGNED_OFF);
  UINT32 ss0          = *(const UINT32 *)(p + GU_TELEM_SS0_BEFORE_OFF);
  UINT32 ss1          = *(const UINT32 *)(p + GU_TELEM_SS1_BEFORE_OFF);
  UINT32 plm          = *(const UINT32 *)(p + GU_TELEM_PLM_BEFORE_OFF);
  UINT32 readout      = *(const UINT32 *)(p + GU_TELEM_READOUT_BEFORE_OFF);
  UINT32 wpr2_lo      = *(const UINT32 *)(p + GU_TELEM_SS0_AFTER_OFF);
  UINT32 wpr2_hi      = *(const UINT32 *)(p + GU_TELEM_SS1_AFTER_OFF);
  UINT32 gfw_boot     = *(const UINT32 *)(p + GU_TELEM_READOUT_AFTER_OFF);
  UINT32 mmu_lmr      = *(const UINT32 *)(p + GU_TELEM_PLM_AFTER_OFF);
  UINT32 rp_cmd       = *(const UINT32 *)(p + GU_TELEM_RP_CMD_BEFORE_OFF);
  UINT32 rp_mem       = *(const UINT32 *)(p + GU_TELEM_RP_MEM_BEFORE_OFF);
  UINT32 gpu_cmd      = *(const UINT32 *)(p + GU_TELEM_GPU_CMD_BEFORE_OFF);
  UINT32 gpu_bar0     = *(const UINT32 *)(p + GU_TELEM_GPU_BAR0_BEFORE_OFF);
  UINT32 pmc_en       = *(const UINT32 *)(p + GU_TELEM_PMC_ENABLE_OFF);
  UINT32 sec2_rst     = *(const UINT32 *)(p + GU_TELEM_SEC2_RESET_OFF);
  UINT32 sec2_hwcfg2  = *(const UINT32 *)(p + GU_TELEM_SEC2_HWCFG2_OFF);
  UINT32 sec2_cpuctl  = *(const UINT32 *)(p + GU_TELEM_FALCON2_BCR_OFF);
  UINT32 gsp_hwcfg2   = *(const UINT32 *)(p + GU_TELEM_SEC2_CPUCTL_POST_OFF);
  UINT32 gsp_cpuctl   = *(const UINT32 *)(p + GU_TELEM_FALCON2_BCR_POST_OFF);
  UINT32 gsp_mb0      = *(const UINT32 *)(p + GU_TELEM_BOOTER_CPUCTL_POST_OFF);
  UINT32 sec2_mb0     = *(const UINT32 *)(p + GU_TELEM_BOOTER_MARKER_POST_OFF);
  UINT32 pmc_dev_en   = *(const UINT32 *)(p + GU_TELEM_POST_FLR_WPR2_OFF);
  UINT32 gsp_dbg      = *(const UINT32 *)(p + GU_TELEM_POST_FLR_SS0_OFF);
  UINT32 sec2_dbg     = *(const UINT32 *)(p + GU_TELEM_POST_FLR_SS1_OFF);
  UINT32 sec2_irq     = *(const UINT32 *)(p + GU_TELEM_POST_FLR_PLM_OFF);
  CHAR8 ss0_d[64], ss1_d[24], plm_d[48];
  GuLog("[TURING-S3-PROBE] GPU#%u Wake Telemetry (Page %#llx): Entry=%#04x Exit=%#04x Vec=%#08x Chip=%#08x BAR0=%#08x\n",
        (unsigned)SlotIdx, (unsigned long long)PagePhys,
        (unsigned)entry_status, (unsigned)exit_status, (unsigned)full_vec,
        (unsigned)chip, (unsigned)bar0_target);
  GuLog("  PCI Raw: RP_CMD=%#08x RP_MEM=%#08x GPU_CMD=%#08x GPU_BAR0=%#08x\n",
        (unsigned)rp_cmd, (unsigned)rp_mem, (unsigned)gpu_cmd, (unsigned)gpu_bar0);
  GuLog("  TU_FEAT: SS0=%#08x [%s] SS1=%#08x [%s] PLM=%#08x [%s] READOUT=%#08x\n",
        (unsigned)ss0, GuRateSelectorDecode(ss0, 1, ss0_d, sizeof(ss0_d)),
        (unsigned)ss1, GuRateSelectorDecode(ss1, 0, ss1_d, sizeof(ss1_d)),
        (unsigned)plm, GuPlmDecode(plm, plm_d, sizeof(plm_d)),
        (unsigned)readout);
  GuLog("  Boot/WPR2: WPR2_LO=%#08x WPR2_HI=%#08x (HI.VAL=%u) GFW_BOOT=%#08x MMU_LMR=%#08x\n",
        (unsigned)wpr2_lo, (unsigned)wpr2_hi, (unsigned)(wpr2_hi >> 4),
        (unsigned)gfw_boot, (unsigned)mmu_lmr);
  GuLog("  PMC/SEC2/GSP: PMC_EN=%#08x PMC_DEV=%#08x SEC2_RST=%#08x SEC2_HW2=%#08x SEC2_CTL=%#08x SEC2_MB0=%#08x\n",
        (unsigned)pmc_en, (unsigned)pmc_dev_en, (unsigned)sec2_rst,
        (unsigned)sec2_hwcfg2, (unsigned)sec2_cpuctl, (unsigned)sec2_mb0);
  GuLog("  GSP/Dbg: GSP_HW2=%#08x GSP_CTL=%#08x GSP_MB0=%#08x GSP_DBG=%#08x SEC2_DBG=%#08x SEC2_IRQ=%#08x\n",
        (unsigned)gsp_hwcfg2, (unsigned)gsp_cpuctl, (unsigned)gsp_mb0,
        (unsigned)gsp_dbg, (unsigned)sec2_dbg, (unsigned)sec2_irq);
}

VOID GuAcpiLogPriorTelemPages(IN EFI_SYSTEM_TABLE *SystemTable) {
  for (UINTN i = 0; i < sizeof(mGuTelemVarNames) / sizeof(mGuTelemVarNames[0]); i++) {
    EFI_PHYSICAL_ADDRESS phys = GuAcpiReadTelemVar(SystemTable, mGuTelemVarNames[i]);
    if (!phys) continue;
    UINT8 *p = (UINT8 *)(UINTN)phys;
    if (*(const UINT32 *)(p + GU_TELEM_UNLOCK_MAGIC_OFF) != GU_TELEM_UNLOCK_MAGIC) continue;
    UINT32 status = *(const UINT32 *)(p + GU_TELEM_UNLOCK_STATUS_OFF);
    if (status == GU_TELEM_STATUS_TURING_PROBE) {
      GuAcpiLogTuringProbeBlock(i, phys, p);
      *(UINT32 *)(p + GU_TELEM_UNLOCK_MAGIC_OFF) = 0U;
      *(UINT32 *)(p + GU_TRAMP_MAGIC_OFF) = 0U;
    }
  }
}

EFI_STATUS GuAcpiInstallShadowFacs(
    IN EFI_SYSTEM_TABLE *SystemTable,
    IN GU_S3_RESUME_CONTEXT *Context,
    IN VOID *NvsBuffer,
    IN EFI_PHYSICAL_ADDRESS NvsPhys,
    IN VOID *LowTrampBuffer,
    IN EFI_PHYSICAL_ADDRESS LowTrampPhys,
    OUT GU_ACPI_FACS_INFO *Info
) {
  if (!SystemTable || !Context || !NvsBuffer || !NvsPhys || !LowTrampBuffer || !LowTrampPhys || !Info) {
    return EFI_INVALID_PARAMETER;
  }

  /* 1. Discover FADT and Real FACS */
  EFI_STATUS s = GuAcpiLocateFadtAndFacs(SystemTable, Info);
  if (EFI_ERROR(s) || !Info->found || !Info->fadt || !Info->real_facs) {
    GuLog("GuAcpiInstallShadowFacs: Failed to locate ACPI tables (%#llx)\n", (unsigned long long)s);
    return s;
  }

  /* Read optional persisted telemetry page address (avoids blind physical RAM scanning). */
  EFI_PHYSICAL_ADDRESS saved_telem_phys = GuAcpiReadTelemVar(SystemTable, mGuTelemVarNames[0]);
  /* Log and consume any prior-wake Turing probe telemetry pages (GPU#0..#3). */
  GuAcpiLogPriorTelemPages(SystemTable);

  /* Check for prior wake telemetry in our own low trampoline buffer. */
  UINT8 *low_base = (UINT8 *)LowTrampBuffer;
  UINT8 *telemetry_page = NULL;
  EFI_PHYSICAL_ADDRESS telemetry_phys = 0;

  if (*(UINT32 *)(low_base + GU_TRAMP_MAGIC_OFF) == GU_TRAMP_TELEMETRY_MAGIC) {
    UINT16 entry_chk = *(UINT16 *)(low_base + GU_TRAMP_ENTRY_STATUS_OFF);
    if (entry_chk == 0xAA01 || entry_chk == 0xDEAD) {
      telemetry_page = low_base;
      telemetry_phys = LowTrampPhys;
    }
  }

  if (telemetry_page != NULL) {
    UINT16 entry_status = *(UINT16 *)(telemetry_page + GU_TRAMP_ENTRY_STATUS_OFF);
    UINT16 exit_status  = *(UINT16 *)(telemetry_page + GU_TRAMP_EXIT_STATUS_OFF);
    UINT32 full_vec     = *(UINT32 *)(telemetry_page + GU_TRAMP_CAPTURED_VEC_OFF);
    UINT16 tgt_off      = *(UINT16 *)(telemetry_page + GU_TRAMP_TARGET_PTR_OFF);
    UINT16 tgt_seg      = *(UINT16 *)(telemetry_page + GU_TRAMP_TARGET_PTR_OFF + 2);
    GuLog("S3 Prior Wake Telemetry (Page %#llx): Magic=S3_T Entry=%#04x Vector=%#08x Target=%04x:%04x Exit=%#04x\n",
          (unsigned long long)telemetry_phys,
          (unsigned)entry_status, (unsigned)full_vec, (unsigned)tgt_seg, (unsigned)tgt_off, (unsigned)exit_status);

    UINT32 br_id   = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_RAW_OFF + 0x00);
    UINT32 br_cmd  = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_RAW_OFF + 0x04);
    UINT32 br_bus  = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_RAW_OFF + 0x08);
    UINT32 br_lnk  = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_RAW_OFF + 0x0C);
    UINT32 gpu_id  = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_RAW_OFF + 0x10);
    UINT32 gpu_cmd = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_RAW_OFF + 0x14);
    UINT32 gpu_bar = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_RAW_OFF + 0x18);
    UINT32 gpu_pm  = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_RAW_OFF + 0x1C);
    UINT32 post_id = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_POST_OFF + 0x00);
    UINT32 post_cmd= *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_POST_OFF + 0x04);
    UINT32 post_bar= *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_POST_OFF + 0x08);
    UINT32 post_pm = *(UINT32 *)(telemetry_page + GU_TRAMP_PCI_PROBE_POST_OFF + 0x0C);

    UINT16 lnk_status = (UINT16)(br_lnk >> 16);
    BOOLEAN dllla = (lnk_status & 0x2000U) != 0;
    BOOLEAN training = (lnk_status & 0x0800U) != 0;
    UINT8 speed = (UINT8)(lnk_status & 0x000FU);
    UINT8 width = (UINT8)((lnk_status >> 4) & 0x003FU);

    GuLog("S3 Wake Pre-OS Hardware Telemetry (Raw Before Config):\n"
          "  Upstream Bridge   -> DevID=%#08x Cmd/Stat=%#08x BusNum=%#08x\n"
          "  PCIe Link Status  -> Raw=%#04x (DLLLA=%u Training=%u Speed=Gen%u Width=x%u)\n"
          "  GPU Target        -> DevID=%#08x Cmd/Stat=%#08x BAR0=%#08x PMCSR=%#08x\n"
          "S3 Wake Pre-OS Hardware Telemetry (After Temporary Bridge Arming):\n"
          "  GPU Target        -> DevID=%#08x Cmd/Stat=%#08x BAR0=%#08x PMCSR=%#08x\n"
          "  Upstream Bridge   -> BusNum retained (%#08x)\n",
          (unsigned)br_id, (unsigned)br_cmd, (unsigned)br_bus,
          (unsigned)lnk_status, dllla ? 1 : 0, training ? 1 : 0, (unsigned)speed, (unsigned)width,
          (unsigned)gpu_id, (unsigned)gpu_cmd, (unsigned)gpu_bar, (unsigned)gpu_pm,
          (unsigned)post_id, (unsigned)post_cmd, (unsigned)post_bar, (unsigned)post_pm,
          (unsigned)br_bus);

    /* Check for S3 Wake Hardware Unlock Telemetry block at +0x80 ('UNLK' = 0x554E4C4B) (v1.8.47 / v1.8.59) */
    UINT8 *unlk_page = telemetry_page;
    if (*(UINT32 *)(telemetry_page + GU_TRAMP_REAL_FACS_MIRROR_OFF) == GU_TELEM_UNLOCK_MAGIC) {
      unlk_page = telemetry_page + (GU_TRAMP_REAL_FACS_MIRROR_OFF - GU_TELEM_UNLOCK_MAGIC_OFF);
      GuLog("S3 Prior Wake Telemetry: Located mirrored hardware unlock telemetry at low offset +%#x\n",
            (unsigned)GU_TRAMP_REAL_FACS_MIRROR_OFF);
    } else if (*(UINT32 *)(unlk_page + GU_TELEM_UNLOCK_MAGIC_OFF) != GU_TELEM_UNLOCK_MAGIC &&
               saved_telem_phys != 0) {
      UINT8 *cand = (UINT8 *)(UINTN)saved_telem_phys;
      if (*(UINT32 *)(cand + GU_TELEM_UNLOCK_MAGIC_OFF) == GU_TELEM_UNLOCK_MAGIC) {
        unlk_page = cand;
        GuLog("S3 Prior Wake Telemetry: Located saved high hardware unlock telemetry at %#llx\n",
              (unsigned long long)saved_telem_phys);
      }
    }

    if (*(UINT32 *)(unlk_page + GU_TELEM_UNLOCK_MAGIC_OFF) == GU_TELEM_UNLOCK_MAGIC) {
      UINT32 unlk_status = *(UINT32 *)(unlk_page + GU_TELEM_UNLOCK_STATUS_OFF);
      if (unlk_status == GU_TELEM_STATUS_TURING_PROBE) {
        GuAcpiLogTuringProbeBlock(0, telemetry_phys, unlk_page);
        if (unlk_page != telemetry_page) {
          *(UINT32 *)(unlk_page + GU_TELEM_UNLOCK_MAGIC_OFF) = 0;
        }
      } else {
      UINT32 unlk_chip   = *(UINT32 *)(unlk_page + GU_TELEM_CHIP_ID_OFF);
      UINT32 unlk_bar0   = *(UINT32 *)(unlk_page + GU_TELEM_BAR0_ASSIGNED_OFF);
      UINT32 bcr_post      = *(UINT32 *)(unlk_page + GU_TELEM_FALCON2_BCR_POST_OFF);
      UINT32 cpuctl_post   = *(UINT32 *)(unlk_page + GU_TELEM_SEC2_CPUCTL_POST_OFF);
      UINT32 booter_cpuctl = *(UINT32 *)(unlk_page + GU_TELEM_BOOTER_CPUCTL_POST_OFF);
      UINT32 booter_marker = *(UINT32 *)(unlk_page + GU_TELEM_BOOTER_MARKER_POST_OFF);
      UINT32 ss0_before    = *(UINT32 *)(unlk_page + GU_TELEM_SS0_BEFORE_OFF);
      UINT32 ss1_before    = *(UINT32 *)(unlk_page + GU_TELEM_SS1_BEFORE_OFF);
      UINT32 ss0_after     = *(UINT32 *)(unlk_page + GU_TELEM_SS0_AFTER_OFF);
      UINT32 ss1_after     = *(UINT32 *)(unlk_page + GU_TELEM_SS1_AFTER_OFF);
      UINT32 ro_after      = *(UINT32 *)(unlk_page + GU_TELEM_READOUT_AFTER_OFF);
      UINT32 post_wpr2     = *(UINT32 *)(unlk_page + GU_TELEM_POST_FLR_WPR2_OFF);
      UINT32 post_ss0      = *(UINT32 *)(unlk_page + GU_TELEM_POST_FLR_SS0_OFF);
      UINT32 post_ss1      = *(UINT32 *)(unlk_page + GU_TELEM_POST_FLR_SS1_OFF);
      UINT32 post_plm      = *(UINT32 *)(unlk_page + GU_TELEM_POST_FLR_PLM_OFF);
      UINT32 pre_wpr2_lo   = *(UINT32 *)(unlk_page + GU_TELEM_PRE_BOOTER_WPR2_LO_OFF);
      UINT32 pre_wpr2_hi   = *(UINT32 *)(unlk_page + GU_TELEM_PRE_BOOTER_WPR2_HI_OFF);
      UINT32 mmu_lmr       = *(UINT32 *)(unlk_page + GU_TELEM_MMU_LOCAL_MEM_RANGE_OFF);
      UINT32 gfw_boot      = *(UINT32 *)(unlk_page + GU_TELEM_GFW_BOOT_STATUS_OFF);
      UINT32 gsp_hwcfg2    = *(UINT32 *)(unlk_page + GU_TELEM_GSP_HWCFG2_OFF);
      UINT32 gsp_cpuctl    = *(UINT32 *)(unlk_page + GU_TELEM_GSP_CPUCTL_OFF);
      CHAR8 ss0_b[64], ss0_a[64], ss1_b[24], ss1_a[24], plm_dec[48];
      CHAR8 p_ss0[64], p_ss1[24];
      GuLog("S3 Wake Hardware Unlock Telemetry: Magic=UNLK Status=%u Chip=%#08x AssignedBAR0=%#08x\n"
            "  BCR_Post: %#08x CPUCTL_Post: %#08x Booter_CPUCTL: %#08x Mailbox0/Marker: %#08x\n"
            "  Pre-Booter: WPR2_LO=%#08x WPR2_HI=%#08x LMR=%#08x GFW_BOOT=%#08x GSP_HWCFG2=%#08x GSP_CPUCTL=%#08x\n"
            "  SS0: %#08x [%s] -> %#08x [%s] (Target 0x88888888)\n"
            "  SS1: %#08x [%s] -> %#08x [%s] (Target 0x00000008)\n"
            "  Readout1: %#08x (Full-Rate = 0x00000000)\n"
            "  Post-FLR: WPR2_HI=%#08x (HI.VAL=%u) SS0=%#08x [%s] SS1=%#08x [%s] PLM=%#08x [%s]\n",
            (unsigned)unlk_status, (unsigned)unlk_chip, (unsigned)unlk_bar0,
            (unsigned)bcr_post, (unsigned)cpuctl_post, (unsigned)booter_cpuctl, (unsigned)booter_marker,
            (unsigned)pre_wpr2_lo, (unsigned)pre_wpr2_hi, (unsigned)mmu_lmr,
            (unsigned)gfw_boot, (unsigned)gsp_hwcfg2, (unsigned)gsp_cpuctl,
            (unsigned)ss0_before, GuRateSelectorDecode(ss0_before, 1, ss0_b, sizeof(ss0_b)),
            (unsigned)ss0_after, GuRateSelectorDecode(ss0_after, 1, ss0_a, sizeof(ss0_a)),
            (unsigned)ss1_before, GuRateSelectorDecode(ss1_before, 0, ss1_b, sizeof(ss1_b)),
            (unsigned)ss1_after, GuRateSelectorDecode(ss1_after, 0, ss1_a, sizeof(ss1_a)),
            (unsigned)ro_after,
            (unsigned)post_wpr2, (unsigned)(post_wpr2 >> 4),
            (unsigned)post_ss0, GuRateSelectorDecode(post_ss0, 1, p_ss0, sizeof(p_ss0)),
            (unsigned)post_ss1, GuRateSelectorDecode(post_ss1, 0, p_ss1, sizeof(p_ss1)),
            (unsigned)post_plm, GuPlmDecode(post_plm, plm_dec, sizeof(plm_dec)));
      if (unlk_page != telemetry_page) {
        *(UINT32 *)(unlk_page + GU_TELEM_UNLOCK_MAGIC_OFF) = 0;
      }
      }
    }

    /* Zero out the telemetry magic on the found page after reading */
    *(UINT32 *)(telemetry_page + GU_TRAMP_MAGIC_OFF) = 0;
  } else {
    GuLog("S3 Prior Wake Telemetry: none found\n");
  }

  /* Dynamically discover upstream PCIe bridge chain before mutating RealFACS or allocating NVS (v1.9.1) */
  UINT16 target_gpu_seg = Context ? Context->segment : 0U;
  UINT8 target_gpu_bus  = Context ? Context->bus : 0U;
  UINT8 target_gpu_dev  = Context ? Context->device : 0U;
  UINT8 target_gpu_func = Context ? Context->function : 0U;

  if (Context && Context->bridge_count == 0 && target_gpu_bus > 0) {
    Context->bridge_count = GuDiscoverUpstreamBridgeChain(
        SystemTable->BootServices, target_gpu_seg, target_gpu_bus, Context->bridges, GU_S3_MAX_BRIDGES);
  }
  if (Context && Context->bridge_count > 0) {
    for (UINT32 bi = 0; bi < Context->bridge_count && bi < GU_S3_MAX_BRIDGES; bi++) {
      UINT32 bv = Context->bridges[bi].bus_val;
      GuLog("S3 PCIe Bridge[%u]: BDF=%#08x (pri=%u sec=%u sub=%u) LinkReg=%#08x\n",
            (unsigned)bi, (unsigned)Context->bridges[bi].bdf_base,
            (unsigned)(bv & 0xFFU), (unsigned)((bv >> 8) & 0xFFU), (unsigned)((bv >> 16) & 0xFFU),
            (unsigned)Context->bridges[bi].link_reg);
    }
  }
  if (target_gpu_bus > 0 && (!Context || Context->bridge_count == 0)) {
    GuLog("GuAcpiInstallShadowFacs: ERROR - No upstream PCIe bridge found for GPU %04x:%02x:%02x.%x (aborting without blind 0:3:1 fallback)\n",
          (unsigned)target_gpu_seg, (unsigned)target_gpu_bus, (unsigned)target_gpu_dev, (unsigned)target_gpu_func);
    return EFI_NOT_FOUND;
  }

  /* Multi-GPU S3 chain append (v2.3.0): secondary Ada/Ampere GPUs share the active ShadowRSDP/ShadowFACS
   * and extend the Real-Mode wake trampoline tail (Tramp[0] -> Tramp[1] -> ... -> OS WakingVector). */
  if (mShadowState.chain_mode && mShadowState.installed && mShadowState.high_acpi_page != NULL &&
      mShadowState.shadow_facs_phys != 0 && mShadowState.tail_trampoline != NULL &&
      LowTrampPhys != mShadowState.tail_trampoline_phys) {
    if (mShadowState.chained_count >= GU_S3_MAX_CHAIN_GPUS || mShadowState.tail_wake_disp_off == 0) {
      GuLog("GuAcpiInstallShadowFacs: Multi-GPU S3 chain limit reached (%u/%u)\n",
            (unsigned)mShadowState.chained_count, (unsigned)GU_S3_MAX_CHAIN_GPUS);
      return EFI_OUT_OF_RESOURCES;
    }

    UINT32 root_port_link_reg = 0U;
    if (Context && Context->bridge_count > 0) {
      UINT32 n_br = (Context->bridge_count <= GU_S3_MAX_BRIDGES) ? Context->bridge_count : GU_S3_MAX_BRIDGES;
      for (UINT32 idx = n_br; idx > 0; idx--) {
        if (Context->bridges[idx - 1U].link_reg != 0) {
          root_port_link_reg = Context->bridges[idx - 1U].link_reg;
          break;
        }
      }
    }
    if (root_port_link_reg == 0U && target_gpu_bus > 0) {
      root_port_link_reg = GuFindRootPortLinkReg(SystemTable->BootServices, target_gpu_seg, target_gpu_bus);
    }
    UINT32 gpu_pmcsr_reg = GuFindGpuPmcsrReg(
        SystemTable->BootServices, Gu.pci, target_gpu_bus, target_gpu_dev, target_gpu_func);
    if (Context) {
      Context->root_port_link_reg = root_port_link_reg;
      Context->gpu_pmcsr_reg = gpu_pmcsr_reg;
    }

    memset(low_base, 0, 4096);
    *(UINT32 *)(low_base + GU_TRAMP_REAL_FACS_MIRROR_OFF) = mShadowState.orig_waking_vector;
    *(UINT64 *)(low_base + GU_TRAMP_REAL_FACS_MIRROR_OFF + 8) = mShadowState.orig_xfirmware_waking_vector;

    EFI_PHYSICAL_ADDRESS telem_page_phys = GuAcpiAllocateTelemetryPage(SystemTable->BootServices);
    if (telem_page_phys == 0) {
      telem_page_phys = NvsPhys + 0x2F000ULL;
    } else if (mShadowState.chained_count < (sizeof(mGuTelemVarNames) / sizeof(mGuTelemVarNames[0])) &&
               SystemTable->RuntimeServices && SystemTable->RuntimeServices->SetVariable) {
      (VOID)SystemTable->RuntimeServices->SetVariable(
          (CHAR16 *)mGuTelemVarNames[mShadowState.chained_count],
          (EFI_GUID *)&mGuTelemVarGuid,
          EFI_VARIABLE_NON_VOLATILE | EFI_VARIABLE_BOOTSERVICE_ACCESS,
          sizeof(telem_page_phys), &telem_page_phys);
    }
    EFI_PHYSICAL_ADDRESS gpu_bar0_phys = (Context && Context->bar_base) ? Context->bar_base : 0xFB000000ULL;
    UINT32 wake_disp_off = 0;
    UINT32 tramp_bytes = GuAcpiBuildTrampolineCodeChainEx(
        low_base, 4096, LowTrampPhys, NvsPhys, mShadowState.shadow_facs_phys,
        telem_page_phys, gpu_bar0_phys, root_port_link_reg, gpu_pmcsr_reg,
        Gu.s3_fwsec_dma, Context, &wake_disp_off
    );
    if (tramp_bytes == 0 || wake_disp_off == 0) {
      GuLog("GuAcpiInstallShadowFacs: Failed to build chained GPU trampoline\n");
      return EFI_DEVICE_ERROR;
    }

    UINT32 slot_idx = mShadowState.chained_count - 1U;
    UINT32 slot_off = GU_HIGH_CHAIN_SLOTS_OFF + (slot_idx * (UINT32)sizeof(UINT32));
    UINT8 *hi_bytes = (UINT8 *)mShadowState.high_acpi_page;
    *(UINT32 *)(hi_bytes + slot_off) = (UINT32)LowTrampPhys;
    *(UINT32 *)(mShadowState.tail_trampoline + mShadowState.tail_wake_disp_off) =
        (UINT32)(mShadowState.high_acpi_phys + slot_off);

    mShadowState.tail_trampoline = low_base;
    mShadowState.tail_trampoline_phys = LowTrampPhys;
    mShadowState.tail_wake_disp_off = wake_disp_off;
    mShadowState.chained_count++;

    Info->high_acpi_phys = mShadowState.high_acpi_phys;
    Info->shadow_facs_phys = mShadowState.shadow_facs_phys;
    Info->trampoline_phys = mShadowState.trampoline_phys;
    Info->telemetry_page_phys = telem_page_phys;
    Info->s3_save_hook_installed = mShadowState.s3_save_hook_active;
    Info->ebs_hook_installed = FALSE;

    GuLog("S3 Persistence: Chained GPU trampoline #%u (%u bytes) at %#llx (wake slot +%#x, head=%#llx)\n",
          (unsigned)mShadowState.chained_count, (unsigned)tramp_bytes,
          (unsigned long long)LowTrampPhys, (unsigned)slot_off,
          (unsigned long long)mShadowState.trampoline_phys);
    return EFI_SUCCESS;
  }

  /*
   * Dedicated High (>1MB, <4GB) ACPI NVS Allocation:
   * Holds Shadow ACPI tables: ShadowRSDP (+0x000), ShadowXSDT (+0x080),
   * ShadowFADT (+0x0200), and ShadowFACS (+0x0400).
   * This guarantees ZERO bytes of "RSD PTR " or "FACS" reside below 1MB!
   */
  EFI_PHYSICAL_ADDRESS high_acpi_phys = 0xFFFFFFFFULL;
  UINT8 *high_acpi_base = NULL;
  if (SystemTable->BootServices && SystemTable->BootServices->AllocatePages) {
    EFI_STATUS as = SystemTable->BootServices->AllocatePages(
        AllocateMaxAddress,
        EfiACPIMemoryNVS,
        1,
        &high_acpi_phys
    );
    if (!EFI_ERROR(as) && high_acpi_phys >= 0x00100000ULL) {
      high_acpi_base = (UINT8 *)(UINTN)high_acpi_phys;
      memset(high_acpi_base, 0, 4096);
    }
  }

  if (high_acpi_base == NULL) {
    /* Fallback if high allocation unavailable: use NvsBuffer (>1MB) */
    high_acpi_base = (UINT8 *)NvsBuffer + 0x30000;
    high_acpi_phys = NvsPhys + 0x30000;
    memset(high_acpi_base, 0, 4096);
  }

  Info->high_acpi_phys = high_acpi_phys;

  /*
   * 2. Setup Shadow FACS at HighAcpiPage + GU_HIGH_SHADOW_FACS_OFF (0x0400, 64-byte aligned):
   */
  EFI_PHYSICAL_ADDRESS shadow_facs_phys = high_acpi_phys + GU_HIGH_SHADOW_FACS_OFF;
  EFI_ACPI_2_0_FIRMWARE_ACPI_CONTROL_STRUCTURE *shadow_facs =
      (EFI_ACPI_2_0_FIRMWARE_ACPI_CONTROL_STRUCTURE *)(high_acpi_base + GU_HIGH_SHADOW_FACS_OFF);

  /* Clone Real FACS into Shadow FACS */
  memcpy(shadow_facs, Info->real_facs, sizeof(EFI_ACPI_2_0_FIRMWARE_ACPI_CONTROL_STRUCTURE));
  shadow_facs->FirmwareWakingVector = 0;
  shadow_facs->XFirmwareWakingVector = 0;
  shadow_facs->Flags = 0;
  UINT8 *sf_raw = (UINT8 *)shadow_facs;
  *(UINT32 *)(sf_raw + 0x20) = 0; /* Version at +0x20 */
  *(UINT32 *)(sf_raw + 0x24) = 0; /* OspmFlags at +0x24 */

  /* Tag Shadow FACS with signature and real FACS address for warm reset recovery */
  *(UINT32 *)(sf_raw + 0x28) = GU_SHADOW_FACS_SIGNATURE;
  memcpy(sf_raw + 0x2C, &Info->real_facs_phys, sizeof(UINT64));

  /* Clear all 64-bit wake flags in both tables for rock-solid 16-bit real mode wake */
  Info->real_facs->Flags = 0;
  Info->real_facs->XFirmwareWakingVector = 0;
  if (Info->real_facs->Length >= 64) {
    UINT8 *rf_raw = (UINT8 *)Info->real_facs;
    *(UINT32 *)(rf_raw + 0x20) = 0; /* Version at +0x20 */
    *(UINT32 *)(rf_raw + 0x24) = 0; /* OspmFlags at +0x24 */
  }

  /*
   * 3. Low (<1MB) ACPI NVS Allocation (4096 bytes):
   * +0x00000: Pure 16-bit Real Mode S3 Resume Trampoline Machine Code (<380 bytes)
   * +0x00200..0x0027F: Zero-initialized (NO FACS signature below 1MB!)
   * +0x00280: Real FACS Vector Mirror (32-bit at 0x280, 64-bit at 0x288)
   * +0x00300: Telemetry Checkpoints & Waking Vector capture
   * +0x00320: PCI Probe Addresses Table (8 dwords)
   * +0x00340: PCI Probe Raw Results (8 dwords)
   * +0x00360: PCI Probe Post-Arm Results (4 dwords)
   * +0x00370: Saved BIOS SP / SS
   */
  EFI_PHYSICAL_ADDRESS trampoline_phys = LowTrampPhys;

  /* Clear the entire low trampoline memory page */
  memset(low_base, 0, 4096);

  /* Store Real FACS original vectors as backup mirror in low memory at +0x0880 / +0x0888 (v1.8.59) */
  *(UINT32 *)(low_base + GU_TRAMP_REAL_FACS_MIRROR_OFF) = Info->original_firmware_waking_vector;
  *(UINT64 *)(low_base + GU_TRAMP_REAL_FACS_MIRROR_OFF + 8) = Info->original_xfirmware_waking_vector;

  /* Resolve direct parent bridge Link Status and GPU PMCSR (v1.9.1: no blind 0x80001900/0x80001960 fallback) */
  UINT32 root_port_link_reg = 0U;
  if (Context && Context->bridge_count > 0) {
    UINT32 n_br = (Context->bridge_count <= GU_S3_MAX_BRIDGES) ? Context->bridge_count : GU_S3_MAX_BRIDGES;
    for (UINT32 idx = n_br; idx > 0; idx--) {
      if (Context->bridges[idx - 1U].link_reg != 0) {
        root_port_link_reg = Context->bridges[idx - 1U].link_reg;
        break;
      }
    }
  }
  if (root_port_link_reg == 0U && target_gpu_bus > 0) {
    root_port_link_reg = GuFindRootPortLinkReg(SystemTable->BootServices, target_gpu_seg, target_gpu_bus);
  }
  UINT32 gpu_pmcsr_reg = GuFindGpuPmcsrReg(
      SystemTable->BootServices, Gu.pci, target_gpu_bus, target_gpu_dev, target_gpu_func);

  if (Context) {
    Context->root_port_link_reg = root_port_link_reg;
    Context->gpu_pmcsr_reg = gpu_pmcsr_reg;
  }
  GuLog("S3 Hardware Recon Config: ParentLinkReg=%#08x (Cap 0x10+0x10), GPU PMCSR=%#08x (Cap 0x01+0x04)\n",
        (unsigned)root_port_link_reg, (unsigned)gpu_pmcsr_reg);

  /* Preflight warnings for Modern Standby (S0ix) and 64-bit XFirmwareWakingVector (v1.9.0).
   * Design invariant for S4 Hibernate safety: Universal GPU Unlock uses a pure
   * SS0/SS1 unlock and never mutates pre-boot ReBAR BAR1 overrides (0x610/0xBC0)
   * or forces UEFI ConnectController GOP reconnects during sleep/hibernate resume
   * (pre-boot ReBAR overrides trigger Kernel-Power 41 under S4; GOP reconnect triggers TDR). */
  if (Info->s0ix_warning) {
    GuLog("S3 Preflight WARNING: Board FADT Flags (%#08x) advertises LOW_POWER_S0_IDLE_CAPABLE (S0ix/Modern Standby) instead of classic S3!\n",
          (unsigned)Info->fadt_flags);
  }
  if (Info->original_xfirmware_waking_vector != 0) {
    GuLog("S3 Preflight WARNING: Real FACS had non-zero 64-bit XFirmwareWakingVector=%#llx (cleared for 16-bit Real Mode trampoline).\n",
          (unsigned long long)Info->original_xfirmware_waking_vector);
  }

  /* Allocate dedicated 4KB telemetry page outside the 27MB NVS zone (v1.8.46c) */
  EFI_PHYSICAL_ADDRESS telem_page_phys = GuAcpiAllocateTelemetryPage(SystemTable->BootServices);
  Info->telemetry_page_phys = telem_page_phys;
  mShadowState.telemetry_page_phys = telem_page_phys;
  if (telem_page_phys != 0) {
    if (telem_page_phys != saved_telem_phys &&
        SystemTable->RuntimeServices && SystemTable->RuntimeServices->SetVariable) {
      (VOID)SystemTable->RuntimeServices->SetVariable(
          L"GuS3TelemetryPage", (EFI_GUID *)&mGuTelemVarGuid,
          EFI_VARIABLE_NON_VOLATILE | EFI_VARIABLE_BOOTSERVICE_ACCESS,
          sizeof(telem_page_phys), &telem_page_phys);
    }
    GuLog("S3 Dedicated Telemetry Page: Allocated at %#llx (outside NVS 0xdadda000..0xdc8da000)\n",
          (unsigned long long)telem_page_phys);
  } else {
    GuLog("S3 Dedicated Telemetry Page: Allocation failed, falling back to HighAcpiPage+0x500\n");
  }

  /* 4. Build Pure 16-bit Real Mode S3 Resume Trampoline machine code in low memory (<1MB) */
  EFI_PHYSICAL_ADDRESS gpu_bar0_phys = (Context && Context->bar_base) ? Context->bar_base : 0xFB000000ULL;
  UINT32 wake_disp_off = 0;
  UINT32 tramp_bytes = GuAcpiBuildTrampolineCodeChainEx(
      low_base,
      4096,
      trampoline_phys,
      NvsPhys,
      shadow_facs_phys,
      telem_page_phys,
      gpu_bar0_phys,
      root_port_link_reg,
      gpu_pmcsr_reg,
      Gu.s3_fwsec_dma,
      Context,
      &wake_disp_off
  );

  if (tramp_bytes == 0) {
    GuLog("GuAcpiInstallShadowFacs: Failed to build trampoline machine code\n");
    return EFI_DEVICE_ERROR;
  }
  GuLog("S3 Resume Trampoline: Built %u bytes at %#llx (HighTelem=%#llx, FWSEC_DMA=%#llx)\n",
        (unsigned)tramp_bytes, (unsigned long long)trampoline_phys,
        (unsigned long long)telem_page_phys, (unsigned long long)Gu.s3_fwsec_dma);

  Info->shadow_facs_phys = shadow_facs_phys;
  Info->trampoline_phys = trampoline_phys;

  EFI_PHYSICAL_ADDRESS shadow_fadt_phys = high_acpi_phys + GU_HIGH_SHADOW_FADT_OFF;
  EFI_ACPI_2_0_FIXED_ACPI_DESCRIPTION_TABLE *shadow_fadt =
      (EFI_ACPI_2_0_FIXED_ACPI_DESCRIPTION_TABLE *)(high_acpi_base + GU_HIGH_SHADOW_FADT_OFF);
  Info->shadow_fadt = shadow_fadt;
  Info->shadow_fadt_phys = shadow_fadt_phys;

  /*
   * Plan C: Complete Shadow Chain Architecture (v1.8.45)
   * Real ACPI tables (RealRSDP, RealRSDT, RealXSDT, RealFADT) remain 100% UNTOUCHED byte-for-byte.
   * Complete shadow hierarchy is constructed in high EfiACPIMemoryNVS:
   * ShadowRSDP -> ShadowXSDT -> ShadowFADT -> ShadowFACS (high_acpi_phys + 0x400)
   */
  GuLog("S3 Plan C Pre-Build: RealRSDP=%#llx RealXSDT=%#llx (Chk=%#02x) RealFADT=%#llx (Len=%u Chk=%#02x)\n",
        (unsigned long long)(UINTN)Info->rsdp,
        (unsigned long long)Info->xsdt_phys, (unsigned)Info->xsdt_original_checksum,
        (unsigned long long)Info->fadt_phys, (unsigned)Info->fadt->Header.Length,
        (unsigned)Info->fadt_original_checksum);

  /*
   * 5-7. Populate ShadowFADT, ShadowXSDT, ShadowRSDP in HighAcpiPage
   */
  s = GuAcpiPopulateShadowChainTables(
      SystemTable->BootServices,
      Info,
      high_acpi_base,
      high_acpi_phys,
      shadow_facs_phys
  );
  if (EFI_ERROR(s)) {
    return s;
  }

  /*
   * 8. State registration:
   */
  mShadowState.installed = TRUE;
  mShadowState.applied = FALSE;
  mShadowState.orig_rsdp = (VOID *)(UINTN)Info->rsdp;
  GuAcpiRecordOrigRsdpSlots(SystemTable, Info);
  mShadowState.shadow_rsdp = (VOID *)(UINTN)Info->shadow_rsdp_phys;
  mShadowState.high_acpi_page = (VOID *)high_acpi_base;
  mShadowState.high_acpi_phys = high_acpi_phys;
  mShadowState.shadow_facs_phys = shadow_facs_phys;
  mShadowState.trampoline_phys = trampoline_phys;
  mShadowState.low_trampoline = (VOID *)low_base;
  mShadowState.system_table = SystemTable;
  mShadowState.orig_exit_boot_services = NULL;
  mShadowState.hook_active = FALSE;
  mShadowState.orig_waking_vector = Info->original_firmware_waking_vector;
  mShadowState.orig_xfirmware_waking_vector = Info->original_xfirmware_waking_vector;
  mShadowState.chained_count = 1U;
  mShadowState.tail_trampoline = low_base;
  mShadowState.tail_trampoline_phys = trampoline_phys;
  mShadowState.tail_wake_disp_off = wake_disp_off;
  if (!mShadowState.s3_save_hook_active) {
    mShadowState.acpi_s3_save_protocol = NULL;
    mShadowState.orig_s3_save = NULL;
    mShadowState.s3_save_call_count = 0;
  }

  /*
   * NOTE: GuAcpiApplyShadowConfigTable() is deliberately DEFERRED until
   * GuBootWindows() / StartImage() immediately before OS loader execution.
   * ConfigurationTable stays 100% on RealRSDP throughout early driver dispatch.
   */

  /*
   * 9. Hook Real FACS waking vector to point to Low Trampoline (<1MB)
   *    RealFACS is what AMI Aptio V PEI wakes to!
   *    RealFADT and RealXSDT are 100% UNTOUCHED!
   */
  (VOID)GuAcpiEnsureRealFacsVector(Info->real_facs, trampoline_phys);

  /*
   * 10. LEAK 3: Detect and sandwich EFI_ACPI_S3_SAVE_PROTOCOL (EDK2 AcpiS3SaveDxe)
   */
  static EFI_GUID s3_save_guid = EFI_ACPI_S3_SAVE_PROTOCOL_GUID;
  EFI_ACPI_S3_SAVE_PROTOCOL *acpi_s3_save = NULL;
  EFI_STATUS s_s3save = EFI_NOT_FOUND;
  if (SystemTable->BootServices && SystemTable->BootServices->LocateProtocol) {
    s_s3save = SystemTable->BootServices->LocateProtocol(&s3_save_guid, NULL, (VOID **)&acpi_s3_save);
  }

  if (!EFI_ERROR(s_s3save) && acpi_s3_save != NULL && acpi_s3_save->S3Save != NULL) {
    GuLog("S3 Plan C: EFI_ACPI_S3_SAVE_PROTOCOL found at %#llx (S3Save=%#llx)\n",
          (unsigned long long)(UINTN)acpi_s3_save,
          (unsigned long long)(UINTN)acpi_s3_save->S3Save);
    mShadowState.acpi_s3_save_protocol = acpi_s3_save;
    if (acpi_s3_save->S3Save != GuHookedS3Save) {
      mShadowState.orig_s3_save = acpi_s3_save->S3Save;
      acpi_s3_save->S3Save = GuHookedS3Save;
    }
    mShadowState.s3_save_hook_active = TRUE;
    Info->s3_save_hook_installed = TRUE;
  } else {
    GuLog("S3 Plan C: EFI_ACPI_S3_SAVE_PROTOCOL not found (%#llx)\n", (unsigned long long)s_s3save);
    Info->s3_save_hook_installed = FALSE;
  }

  /* Read-Only Forensics Logging */
  GuLog("RealFADT Forensic: FirmwareCtrl=%#08x XFirmwareCtrl=%#llx (Len=%u)\n",
        (unsigned)Info->fadt->FirmwareCtrl,
        (Info->fadt->Header.Length >= 140) ? (unsigned long long)Info->fadt->XFirmwareCtrl : 0ULL,
        (unsigned)Info->fadt->Header.Length);

  GuLog("UEFI ConfigurationTable Forensic (%u entries):\n", (unsigned)SystemTable->NumberOfTableEntries);
  for (UINTN i = 0; i < SystemTable->NumberOfTableEntries; i++) {
    const EFI_GUID *g = &SystemTable->ConfigurationTable[i].VendorGuid;
    const char *label = GuConfigTableGuidLabel(g);
    GuLog("  [%02u] GUID={%08x-%04x-%04x-%02x%02x-%02x%02x%02x%02x%02x%02x}%s%s%s Table=%#llx\n",
          (unsigned)i,
          (unsigned)g->Data1, (unsigned)g->Data2, (unsigned)g->Data3,
          (unsigned)g->Data4[0], (unsigned)g->Data4[1], (unsigned)g->Data4[2], (unsigned)g->Data4[3],
          (unsigned)g->Data4[4], (unsigned)g->Data4[5], (unsigned)g->Data4[6], (unsigned)g->Data4[7],
          label ? " [" : "",
          label ? label : "",
          label ? "]" : "",
          (unsigned long long)(UINTN)SystemTable->ConfigurationTable[i].VendorTable);
  }

  VOID *acpi10_ptr = NULL;
  if (Info->config_table_acpi10_idx >= 0 && (UINTN)Info->config_table_acpi10_idx < SystemTable->NumberOfTableEntries) {
    acpi10_ptr = SystemTable->ConfigurationTable[Info->config_table_acpi10_idx].VendorTable;
  }
  if (acpi10_ptr != NULL) {
    const UINT8 *r10 = (const UINT8 *)acpi10_ptr;
    UINT32 rsdt_addr = *(const UINT32 *)(r10 + 0x10);
    UINT32 rsdt_entry0 = 0;
    if (Info->rsdt != NULL && Info->rsdt->Length >= (sizeof(EFI_ACPI_DESCRIPTION_HEADER) + sizeof(UINT32))) {
      rsdt_entry0 = *(UINT32 *)((UINT8 *)Info->rsdt + sizeof(EFI_ACPI_DESCRIPTION_HEADER));
    } else if (rsdt_addr != 0) {
      EFI_ACPI_DESCRIPTION_HEADER *rsdt_ptr = (EFI_ACPI_DESCRIPTION_HEADER *)GuAcpiPaddrToPtr(rsdt_addr, acpi10_ptr);
      if (rsdt_ptr != NULL && rsdt_ptr->Length >= (sizeof(EFI_ACPI_DESCRIPTION_HEADER) + sizeof(UINT32))) {
        rsdt_entry0 = *(UINT32 *)((UINT8 *)rsdt_ptr + sizeof(EFI_ACPI_DESCRIPTION_HEADER));
      }
    }
    GuLog("ACPI 1.0 RSDP Forensic: Ptr=%#llx RsdtAddress=%#08x RSDT.Entry[0]=%#08x\n",
          (unsigned long long)(UINTN)acpi10_ptr, (unsigned)rsdt_addr, (unsigned)rsdt_entry0);
    GuLog("  RSDP10 Bytes (20b): %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x %02x\n",
          r10[0], r10[1], r10[2], r10[3], r10[4], r10[5], r10[6], r10[7],
          r10[8], r10[9], r10[10], r10[11], r10[12], r10[13], r10[14], r10[15],
          r10[16], r10[17], r10[18], r10[19]);
  }

  if (mShadowState.orig_s3_save != NULL && (UINTN)mShadowState.orig_s3_save >= 4096U) {
    const UINT8 *fn_bytes = (const UINT8 *)(UINTN)mShadowState.orig_s3_save;
    GuLog("AcpiS3Save->S3Save Code Hex Dump (256 bytes at %#llx):\n", (unsigned long long)(UINTN)fn_bytes);
    for (UINTN row = 0; row < 16; row++) {
      UINTN off = row * 16;
      GuLog("  +%03x: %02x %02x %02x %02x %02x %02x %02x %02x  %02x %02x %02x %02x %02x %02x %02x %02x\n",
            (unsigned)off,
            fn_bytes[off+0], fn_bytes[off+1], fn_bytes[off+2], fn_bytes[off+3],
            fn_bytes[off+4], fn_bytes[off+5], fn_bytes[off+6], fn_bytes[off+7],
            fn_bytes[off+8], fn_bytes[off+9], fn_bytes[off+10], fn_bytes[off+11],
            fn_bytes[off+12], fn_bytes[off+13], fn_bytes[off+14], fn_bytes[off+15]);
    }
  }

  /* Record trampoline physical address for telemetry & tests */
  Info->trampoline_phys = trampoline_phys;
  Info->ebs_hook_installed = FALSE;

  GuLog("S3 Plan C Complete Shadow Chain Armed:\n"
        "  RealRSDP=%#llx RealXSDT=%#llx RealFADT=%#llx RealFACS=%#llx (WakingVector=%#08x)\n"
        "  ShadowRSDP=%#llx (Chk20=%#02x ExtChk36=%#02x) -> ShadowXSDT=%#llx (Chk=%#02x)\n"
        "  ShadowXSDT [idx=%d] -> ShadowFADT=%#llx (FirmwareCtrl=%#08x XFirmwareCtrl=0 Chk=%#02x)\n"
        "  ShadowFACS=%#llx LowTrampoline=%#llx HighAcpiPage=%#llx\n"
        "  TelemetryPage=%#llx (outside 0xdadda000..0xdc8da000)\n"
        "  ConfigTable In-Place Patching: DEFERRED to GuBootWindows()\n",
        (unsigned long long)(UINTN)Info->rsdp, (unsigned long long)Info->xsdt_phys,
        (unsigned long long)Info->fadt_phys, (unsigned long long)Info->real_facs_phys,
        (unsigned)Info->real_facs->FirmwareWakingVector,
        (unsigned long long)Info->shadow_rsdp_phys, (unsigned)Info->shadow_rsdp_checksum, (unsigned)Info->shadow_rsdp_extended_checksum,
        (unsigned long long)Info->shadow_xsdt_phys, (unsigned)Info->shadow_xsdt_checksum,
        (int)Info->xsdt_fadt_index, (unsigned long long)Info->shadow_fadt_phys,
        Info->shadow_fadt ? (unsigned)Info->shadow_fadt->FirmwareCtrl : 0U,
        Info->shadow_fadt ? (unsigned)Info->shadow_fadt->Header.Checksum : 0U,
        (unsigned long long)shadow_facs_phys, (unsigned long long)trampoline_phys,
        (unsigned long long)high_acpi_phys,
        (unsigned long long)telem_page_phys);

  return EFI_SUCCESS;
}
