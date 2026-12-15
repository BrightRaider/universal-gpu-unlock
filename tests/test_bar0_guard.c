/* SPDX-License-Identifier: GPL-2.0-only */
#define GU_S3_HOST_TEST 1
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>

#undef NULL
#include "../src/port.h"
#include "../src/profile.h"
#include "../src/compat/compat.h"

GU_PLATFORM Gu;
static int g_checks = 0;
static int g_failures = 0;
static int g_mem_read_calls = 0;
static int g_mem_write_calls = 0;
static int g_pci_read_calls = 0;
static int g_bar_attr_calls = 0;
static int g_alloc_count = 0;
static int g_free_count = 0;

static UINT8 g_mock_desc_res_type = 0;
static UINT64 g_mock_desc_min = 0xfb000000ULL;
static UINT64 g_mock_desc_max = 0xfbffffffULL;
static UINT64 g_mock_desc_trans = 0;
static UINT64 g_mock_desc_len = 0x1000000ULL;
static EFI_STATUS g_mock_bar_attr_status = EFI_SUCCESS;
static BOOLEAN g_mock_pci_ok = FALSE;
static UINT32 g_mock_pci_cfg[6] = {0};
static UINT32 g_mock_pmc_boot_0 = 0x192000a1U;

#define CHECK(cond, msg)                                                       \
  do {                                                                         \
    g_checks++;                                                                \
    if (!(cond)) {                                                             \
      fprintf(stderr, "FAIL [%s:%d]: %s\n", __FILE__, __LINE__, (msg));        \
      g_failures++;                                                            \
    }                                                                          \
  } while (0)

VOID GuLog(const char *Format, ...) {
  (void)Format;
}

BOOLEAN GuFindVbiosEfiOptionRom(const UINT8 *rom, UINTN length,
                                GU_VBIOS_EFI_IMAGE *out) {
  (void)rom;
  (void)length;
  (void)out;
  return FALSE;
}

static EFI_STATUS EFIAPI MockAllocatePool(EFI_MEMORY_TYPE PoolType, UINTN Size,
                                          VOID **Buffer) {
  (void)PoolType;
  if (!Buffer || !Size)
    return EFI_INVALID_PARAMETER;
  *Buffer = calloc(1, Size);
  if (!*Buffer)
    return EFI_OUT_OF_RESOURCES;
  g_alloc_count++;
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockFreePool(VOID *Buffer) {
  if (!Buffer)
    return EFI_INVALID_PARAMETER;
  free(Buffer);
  g_free_count++;
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockGetLocation(EFI_PCI_IO_PROTOCOL *This,
                                         UINTN *SegmentNumber, UINTN *BusNumber,
                                         UINTN *DeviceNumber,
                                         UINTN *FunctionNumber) {
  (void)This;
  *SegmentNumber = 0;
  *BusNumber = 1;
  *DeviceNumber = 0;
  *FunctionNumber = 0;
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockPciRead(EFI_PCI_IO_PROTOCOL *This,
                                     EFI_PCI_IO_PROTOCOL_WIDTH Width,
                                     UINT32 Offset, UINTN Count, VOID *Buffer) {
  (void)This;
  (void)Width;
  g_pci_read_calls++;
  if (g_mock_pci_ok && Buffer && (Offset % 4U) == 0U &&
      (Offset / 4U) + Count <= 6U) {
    UINT32 *out = (UINT32 *)Buffer;
    for (UINTN i = 0; i < Count; i++) {
      out[i] = g_mock_pci_cfg[(Offset / 4U) + i];
    }
    return EFI_SUCCESS;
  }
  if (Buffer)
    memset(Buffer, 0xff, sizeof(UINT32));
  return EFI_UNSUPPORTED;
}

static EFI_STATUS EFIAPI MockMemRead(EFI_PCI_IO_PROTOCOL *This,
                                     EFI_PCI_IO_PROTOCOL_WIDTH Width,
                                     UINT8 BarIndex, UINT64 Offset,
                                     UINTN Count, VOID *Buffer) {
  (void)This;
  (void)Width;
  (void)BarIndex;
  (void)Count;
  g_mem_read_calls++;
  UINT32 val = 0xffffffffU;
  if (Offset == 0)
    val = g_mock_pmc_boot_0;
  else if (Offset == 0x82381cULL)
    val = 0x88888888U;
  else if (Offset == 0x823820ULL)
    val = 0x00000008U;
  if (Buffer && Count == 1)
    *(UINT32 *)Buffer = val;
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockMemWrite(EFI_PCI_IO_PROTOCOL *This,
                                      EFI_PCI_IO_PROTOCOL_WIDTH Width,
                                      UINT8 BarIndex, UINT64 Offset,
                                      UINTN Count, VOID *Buffer) {
  (void)This;
  (void)Width;
  (void)BarIndex;
  (void)Offset;
  (void)Count;
  (void)Buffer;
  g_mem_write_calls++;
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockGetBarAttributes(EFI_PCI_IO_PROTOCOL *This,
                                              UINT8 BarIndex, UINT64 *Supports,
                                              VOID **Resources) {
  EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR *desc = NULL;
  (void)This;
  g_bar_attr_calls++;
  if (BarIndex != 0 || !Resources)
    return EFI_INVALID_PARAMETER;
  if (Supports)
    *Supports = 0;
  if (EFI_ERROR(g_mock_bar_attr_status))
    return g_mock_bar_attr_status;
  desc = (EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR *)calloc(1, sizeof(*desc));
  if (!desc)
    return EFI_OUT_OF_RESOURCES;
  g_alloc_count++;
  desc->Desc = 0x8a;
  desc->Len = 43;
  desc->ResType = g_mock_desc_res_type;
  desc->AddrRangeMin = g_mock_desc_min;
  desc->AddrRangeMax = g_mock_desc_max;
  desc->AddrTranslationOffset = g_mock_desc_trans;
  desc->AddrLen = g_mock_desc_len;
  *Resources = desc;
  return EFI_SUCCESS;
}

static EFI_BOOT_SERVICES g_mock_bs;
static EFI_PCI_IO_PROTOCOL g_mock_pci;

static void ResetHarness(UINT64 bar_base, UINT64 bar_size, UINT64 desc_len) {
  memset(&Gu, 0, sizeof(Gu));
  memset(&g_mock_bs, 0, sizeof(g_mock_bs));
  memset(&g_mock_pci, 0, sizeof(g_mock_pci));

  g_mock_bs.AllocatePool = MockAllocatePool;
  g_mock_bs.FreePool = MockFreePool;

  g_mock_pci.GetLocation = MockGetLocation;
  g_mock_pci.Pci.Read = MockPciRead;
  g_mock_pci.Mem.Read = MockMemRead;
  g_mock_pci.Mem.Write = MockMemWrite;
  g_mock_pci.GetBarAttributes = MockGetBarAttributes;

  Gu.bs = &g_mock_bs;
  Gu.pci = &g_mock_pci;
  Gu.bar_base = bar_base;
  Gu.bar_size = bar_size;

  g_mem_read_calls = 0;
  g_mem_write_calls = 0;
  g_pci_read_calls = 0;
  g_bar_attr_calls = 0;

  g_mock_desc_res_type = 0;
  g_mock_desc_min = bar_base;
  g_mock_desc_max = bar_base + (desc_len ? desc_len - 1ULL : 0ULL);
  g_mock_desc_trans = 0;
  g_mock_desc_len = desc_len;
  g_mock_bar_attr_status = EFI_SUCCESS;
  g_mock_pci_ok = FALSE;
  memset(g_mock_pci_cfg, 0, sizeof(g_mock_pci_cfg));
  g_mock_pmc_boot_0 = 0x192000a1U;
}

int main(void) {
  UINT8 prom_buf[64];

  /* 1. Undersized BAR0 (< 16 MB) reported by GetBarAttributes */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x800000ULL);
  CHECK(!GuIsUnlocked(), "GuIsUnlocked must reject 8 MB BAR0");
  CHECK(g_mem_read_calls == 0, "GuIsUnlocked must issue 0 MMIO reads on 8 MB BAR0");
  CHECK(g_bar_attr_calls == 1, "GuIsUnlocked must query GetBarAttributes");
  CHECK(!Gu.fault, "GuIsUnlocked pre-check must not latch Gu.fault");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 1a)");

  CHECK(GuDiagnosticScan() == EFI_UNSUPPORTED,
        "GuDiagnosticScan must return EFI_UNSUPPORTED on 8 MB BAR0");
  CHECK(g_mem_read_calls == 0 && g_pci_read_calls == 0,
        "GuDiagnosticScan must perform 0 MMIO/config reads on 8 MB BAR0");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 1b)");

  CHECK(GuPrepare() != EFI_SUCCESS,
        "GuPrepare must fail before MMIO on 8 MB BAR0");
  CHECK(g_mem_read_calls == 0 && g_pci_read_calls == 0,
        "GuPrepare must perform 0 MMIO reads on 8 MB BAR0");

  CHECK(!GuColdEntry(), "GuColdEntry must return FALSE on 8 MB BAR0");
  CHECK(g_mem_read_calls == 0 && g_pci_read_calls == 0,
        "GuColdEntry must perform 0 MMIO reads on 8 MB BAR0");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 1c)");

  /* 2. Misaligned bar_base */
  ResetHarness(0xfb001000ULL, 0x1000000ULL, 0x1000000ULL);
  CHECK(!GuIsUnlocked(), "GuIsUnlocked must reject unaligned BAR0");
  CHECK(GuDiagnosticScan() == EFI_UNSUPPORTED,
        "GuDiagnosticScan must reject unaligned BAR0");
  CHECK(g_bar_attr_calls == 0 && g_mem_read_calls == 0,
        "Misaligned BAR0 must fail before GetBarAttributes and MMIO");

  memset(prom_buf, 0xAA, sizeof(prom_buf));
  GuCopyFromIo(prom_buf, (VOID *)(UINTN)(0xfb001000ULL + 0x300000ULL),
               sizeof(prom_buf));
  CHECK(Gu.fault && prom_buf[0] == 0 && g_mem_read_calls == 0,
        "GuCopyFromIo must zero buffer, fault, and skip MMIO when BAR0 is unaligned");

  /* 3. Direct GuRead32 / GuWrite32 / GuCopyFromIo with undersized Gu.bar_size */
  ResetHarness(0xfb000000ULL, 0x800000ULL, 0x1000000ULL);
  CHECK(GuRead32(0x1fa828U) == 0xffffffffU && Gu.fault && g_mem_read_calls == 0,
        "GuRead32(WPR2_HI) must fault with 0 MMIO reads when Gu.bar_size != 16 MB");

  ResetHarness(0xfb000000ULL, 0x800000ULL, 0x1000000ULL);
  Gu.profile_verified = TRUE;
  Gu.armed = TRUE;
  Gu.owned = TRUE;
  Gu.display_ok = TRUE;
  GuWrite32(0x82381cU, 0x88888888U);
  CHECK(Gu.fault && g_mem_write_calls == 0,
        "GuWrite32 must fault with 0 MMIO writes when Gu.bar_size != 16 MB");

  /* 4. Non-memory ResType or translated BAR0 descriptor */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_desc_res_type = 1;
  CHECK(!GuIsUnlocked() && g_mem_read_calls == 0,
        "Non-memory BAR0 ResType must be rejected without MMIO");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 4a)");

  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_desc_trans = 0x1000ULL;
  CHECK(GuDiagnosticScan() == EFI_UNSUPPORTED && g_mem_read_calls == 0,
        "Non-zero AddrTranslationOffset must be rejected without MMIO");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 4b)");

  /* 5. Valid 16-MB aligned BAR0 window permits read-only GuIsUnlocked check */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  CHECK(GuIsUnlocked(), "Valid 16 MB BAR0 must succeed GuIsUnlocked readback");
  CHECK(g_bar_attr_calls == 1 && g_mem_read_calls == 3 && !Gu.fault,
        "Valid GuIsUnlocked must verify GetBarAttributes once and read PMC+SS0+SS1");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 5)");

  /* 6. InsydeH2O GetBarAttributes == EFI_UNSUPPORTED with valid PCI config BAR0 + PMC_BOOT_0 */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_bar_attr_status = EFI_UNSUPPORTED;
  g_mock_pci_ok = TRUE;
  g_mock_pci_cfg[0] = 0x28a010deU; /* RTX 4060 Laptop */
  g_mock_pci_cfg[1] = 0x00100002U; /* MEM decode enabled */
  g_mock_pci_cfg[2] = 0x03000000U; /* VGA display controller */
  g_mock_pci_cfg[4] = 0xfb000000U;
  CHECK(GuValidateBar0Attributes(Gu.bs, FALSE) == EFI_SUCCESS,
        "GetBarAttributes==EFI_UNSUPPORTED fallback must succeed with valid PCI BAR0 + PMC_BOOT_0");
  CHECK(GuIsUnlocked(), "GuIsUnlocked must succeed via InsydeH2O PCI+PMC fallback");
  CHECK(g_pci_read_calls == 2 && g_mem_read_calls == 5,
        "Fallback must read PCI config + PMC_BOOT_0 before SS0/SS1");

  /* 7. NULL GetBarAttributes with valid PCI config + PMC_BOOT_0 */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_pci.GetBarAttributes = NULL;
  g_mock_pci_ok = TRUE;
  g_mock_pci_cfg[0] = 0x28a010deU;
  g_mock_pci_cfg[1] = 0x00100002U;
  g_mock_pci_cfg[2] = 0x03000000U;
  g_mock_pci_cfg[4] = 0xfb000000U;
  CHECK(GuIsUnlocked(), "NULL GetBarAttributes fallback must succeed with valid PCI BAR0 + PMC_BOOT_0");

  /* 8. Fallback must reject PCI BAR0 mismatch without MMIO */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_bar_attr_status = EFI_UNSUPPORTED;
  g_mock_pci_ok = TRUE;
  g_mock_pci_cfg[0] = 0x28a010deU;
  g_mock_pci_cfg[1] = 0x00100002U;
  g_mock_pci_cfg[2] = 0x03000000U;
  g_mock_pci_cfg[4] = 0xfa000000U; /* wrong BAR0 */
  CHECK(!GuIsUnlocked() && g_mem_read_calls == 0,
        "Fallback must reject mismatched PCI BAR0 with 0 MMIO reads");

  /* 9. Fallback must reject invalid PMC_BOOT_0 (0xffffffff / 0xbadf0000) */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_bar_attr_status = EFI_UNSUPPORTED;
  g_mock_pci_ok = TRUE;
  g_mock_pci_cfg[0] = 0x28a010deU;
  g_mock_pci_cfg[1] = 0x00100002U;
  g_mock_pci_cfg[2] = 0x03000000U;
  g_mock_pci_cfg[4] = 0xfb000000U;
  g_mock_pmc_boot_0 = 0xbadf0001U;
  CHECK(!GuIsUnlocked() && GuValidateBar0Attributes(Gu.bs, FALSE) == EFI_UNSUPPORTED,
        "Fallback must reject 0xbadfxxxx PMC_BOOT_0 readback");

  /* 10. Non-EFI_UNSUPPORTED GetBarAttributes error (e.g. EFI_DEVICE_ERROR) must fail with 0 MMIO */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_bar_attr_status = EFI_DEVICE_ERROR;
  g_mock_pci_ok = TRUE;
  g_mock_pci_cfg[0] = 0x28a010deU;
  g_mock_pci_cfg[1] = 0x00100002U;
  g_mock_pci_cfg[2] = 0x03000000U;
  g_mock_pci_cfg[4] = 0xfb000000U;
  CHECK(GuValidateBar0Attributes(Gu.bs, FALSE) == EFI_DEVICE_ERROR && g_mem_read_calls == 0,
        "EFI_DEVICE_ERROR from GetBarAttributes must fail without MMIO fallback");

  /* 11. Host-translated ACPI descriptor where AddrRangeMin + AddrTranslationOffset == Gu.bar_base */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_desc_min = 0xd0000000ULL;
  g_mock_desc_max = 0xd0ffffffULL;
  g_mock_desc_trans = 0x2b000000ULL;
  CHECK(GuIsUnlocked() && !Gu.fault,
        "Host-translated descriptor matching Gu.bar_base must pass");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 11)");

  /* 12. Off-by-one exclusive AddrRangeMax (Min + 0x1000000) with strict AddrLen == 16 MiB */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_desc_max = 0xfb000000ULL + 0x1000000ULL;
  CHECK(GuIsUnlocked() && !Gu.fault,
        "Exclusive-style AddrRangeMax == Min + 16 MiB with AddrLen == 16 MiB must pass");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 12)");

  /* 13. 64-bit BAR0 above 4 GiB validated via both GetBarAttributes and fallback */
  ResetHarness(0x00000010fb000000ULL, 0x1000000ULL, 0x1000000ULL);
  CHECK(GuIsUnlocked() && !Gu.fault,
        "64-bit BAR0 descriptor above 4 GiB must pass");
  g_mock_bar_attr_status = EFI_UNSUPPORTED;
  g_mock_pci_ok = TRUE;
  g_mock_pci_cfg[0] = 0x28a010deU;
  g_mock_pci_cfg[1] = 0x00100002U;
  g_mock_pci_cfg[2] = 0x03000000U;
  g_mock_pci_cfg[4] = 0xfb000004U; /* 64-bit MMIO low DWORD */
  g_mock_pci_cfg[5] = 0x00000010U; /* high DWORD */
  CHECK(GuValidateBar0Attributes(Gu.bs, FALSE) == EFI_SUCCESS,
        "64-bit BAR0 fallback must combine BAR0 low + high DWORDs");

  /* 14. InsydeH2O / EDK2 PciBusDxe AddrRangeMax == 0xffffff alignment-mask quirk (refs #36) */
  ResetHarness(0x6f000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_desc_min = 0x6f000000ULL;
  g_mock_desc_max = 0xffffffULL;
  g_mock_desc_trans = 0ULL;
  CHECK(GuIsUnlocked() && !Gu.fault,
        "InsydeH2O AddrRangeMax == 0xffffff with valid 16 MiB AddrLen and Min == bar_base must pass");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 14a)");

  ResetHarness(0x6f000000ULL, 0x1000000ULL, 0x800000ULL);
  g_mock_desc_min = 0x6f000000ULL;
  g_mock_desc_max = 0xffffffULL;
  CHECK(!GuIsUnlocked() && g_mem_read_calls == 0,
        "AddrRangeMax == 0xffffff must still reject undersized AddrLen without MMIO");

  ResetHarness(0x6f000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_desc_min = 0x6e000000ULL;
  g_mock_desc_max = 0xffffffULL;
  CHECK(!GuIsUnlocked() && g_mem_read_calls == 0,
        "AddrRangeMax == 0xffffff must still reject mismatched AddrRangeMin without MMIO");

  /* 15. Exact 16 MiB end boundary vs 1-byte crossing overflow in GuRead32 / GuCopyFromIo */
  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  CHECK(GuRead32(0x1000000U - 4U) == 0xffffffffU && !Gu.fault && g_mem_read_calls == 1,
        "GuRead32 at exact 16 MiB end dword must succeed without faulting");
  CHECK(GuRead32(0x1000000U) == 0xffffffffU && Gu.fault && g_mem_read_calls == 1,
        "GuRead32 crossing 16 MiB end boundary must fault without issuing MMIO read");

  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  memset(prom_buf, 0xAA, 4);
  GuCopyFromIo(prom_buf, (VOID *)(UINTN)(0xfb000000ULL + 0x1000000ULL - 4ULL), 4);
  CHECK(!Gu.fault && g_mem_read_calls == 1,
        "GuCopyFromIo ending at exact 16 MiB limit must succeed");

  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  memset(prom_buf, 0xAA, 4);
  GuCopyFromIo(prom_buf, (VOID *)(UINTN)(0xfb000000ULL + 0x1000000ULL - 3ULL), 4);
  CHECK(Gu.fault && prom_buf[0] == 0 && g_mem_read_calls == 0,
        "GuCopyFromIo crossing 16 MiB boundary by 1 byte must zero, fault, and skip MMIO");

  /* 16. Exact 32-bit top window, 64-bit translation wraparound, overshoot, and I/O BAR fallback */
  ResetHarness(0xff000000ULL, 0x1000000ULL, 0x1000000ULL);
  CHECK(GuIsUnlocked() && !Gu.fault,
        "Exact 32-bit top 16 MiB window (0xff000000..0xffffffff) must pass");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 16a)");

  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_desc_min = 0xfffffffffb000000ULL;
  g_mock_desc_max = 0xfffffffffbffffffULL;
  g_mock_desc_trans = 0x100000000ULL;
  CHECK(!GuIsUnlocked() && g_mem_read_calls == 0,
        "64-bit AddrRangeMin + AddrTranslationOffset wraparound must be rejected without MMIO");
  CHECK(g_alloc_count == g_free_count, "Descriptor must be freed (case 16b)");

  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_desc_max = 0xfb000000ULL + 0x1000001ULL;
  CHECK(!GuIsUnlocked() && g_mem_read_calls == 0,
        "AddrRangeMax exceeding Min + 16 MiB by 1 byte must be rejected without MMIO");

  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000001ULL);
  CHECK(!GuIsUnlocked() && g_mem_read_calls == 0,
        "AddrLen exceeding 16 MiB by 1 byte must be rejected without MMIO");

  ResetHarness(0xfb000000ULL, 0x1000000ULL, 0x1000000ULL);
  g_mock_bar_attr_status = EFI_UNSUPPORTED;
  g_mock_pci_ok = TRUE;
  g_mock_pci_cfg[0] = 0x28a010deU;
  g_mock_pci_cfg[1] = 0x00100002U;
  g_mock_pci_cfg[2] = 0x03000000U;
  g_mock_pci_cfg[4] = 0xfb000001U; /* I/O space bit set */
  CHECK(!GuIsUnlocked() && g_mem_read_calls == 0,
        "Fallback must reject I/O BAR0 without MMIO");

  printf("BAR0 pre-MMIO guard tests: %d/%d checks passed\n",
         g_checks - g_failures, g_checks);
  return g_failures ? 1 : 0;
}
