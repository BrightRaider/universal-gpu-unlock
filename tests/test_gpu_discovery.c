/* SPDX-License-Identifier: GPL-2.0-only */
#define GU_DISCOVERY_HOST_TEST 1
#include "gpu_discovery_mock.h"
#include "../src/gpu_inventory.h"
#include <stdarg.h>
#include <stdio.h>
#include <string.h>

static unsigned checks;
#define CHECK(c) do { checks++; if (!(c)) { fprintf(stderr, "FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)

typedef struct {
  EFI_PCI_IO_PROTOCOL protocol;
  UINT32 dwords[64];
  UINTN segment, bus, device, function;
  int read_fail, location_fail, mutate_at_full_read;
} MOCK_DEVICE;
static MOCK_DEVICE gpu[4];
static EFI_HANDLE handles[4];
static size_t count;
static unsigned init_calls, free_calls, log_calls, resolve_calls;
static int fail_pool_free, redirect_on_refresh;
GU_PLATFORM Gu;

void GuInit(EFI_BOOT_SERVICES *bs, EFI_PCI_IO_PROTOCOL *pci) {
  init_calls++; memset(&Gu, 0, sizeof(Gu)); Gu.bs = bs; Gu.pci = pci;
}
void GuLog(const char *format, ...) { (void)format; log_calls++; }
int GuIsSupportedPciId(UINT32 pci) {
  return pci == 0x268410deU || pci == 0x220a10deU;
}
int GuIsAmpereDeviceId(UINT16 dev) { return dev == 0x220aU; }
int GuIsTuringDeviceId(UINT16 dev) { (void)dev; return 0; }
int GuCheckConfig(const UINT32 c[64], UINTN seg, UINTN bus, UINTN dev, UINTN fun, GU_CAPS *caps) {
  if (!c || !caps || seg != 0 || bus > 255 || dev > 31 || fun > 7 ||
      !GuIsSupportedPciId(c[0]) || (c[2] >> 16) != 0x0300) return 0;
  memset(caps, 0, sizeof(*caps)); caps->pm = 0x40; caps->pcie = 0x60;
  return 1;
}
static EFI_STATUS Read(EFI_PCI_IO_PROTOCOL *io, int width, UINT32 offset, UINTN n, VOID *out) {
  MOCK_DEVICE *m = (MOCK_DEVICE *)io->context;
  if (m->read_fail || width != EfiPciIoWidthUint32 || !out ||
      (offset & 3) || offset / 4 + n > 64) return 3;
  memcpy(out, m->dwords + offset / 4, n * sizeof(UINT32));
  if (m->mutate_at_full_read && n == 64)
    ((UINT32 *)out)[0x2c / 4] ^= 1U;
  return EFI_SUCCESS;
}
static EFI_STATUS GetLocation(EFI_PCI_IO_PROTOCOL *io, UINTN *seg, UINTN *bus, UINTN *dev, UINTN *fun) {
  MOCK_DEVICE *m = (MOCK_DEVICE *)io->context;
  if (m->location_fail) return 3;
  *seg = m->segment; *bus = m->bus; *dev = m->device; *fun = m->function;
  return EFI_SUCCESS;
}
static EFI_STATUS Locate(int type, EFI_GUID *guid, VOID *key, UINTN *outCount, EFI_HANDLE **outHandles) {
  (void)type; (void)guid; (void)key;
  *outCount = count; *outHandles = handles; return EFI_SUCCESS;
}
static EFI_STATUS Resolve(EFI_HANDLE h, EFI_GUID *guid, VOID **io) {
  (void)guid; resolve_calls++;
  *io = (redirect_on_refresh && resolve_calls > count) ? handles[1] : h;
  return EFI_SUCCESS;
}
static EFI_STATUS Free(VOID *p) {
  free_calls++; if (p != handles || fail_pool_free) return 3;
  return EFI_SUCCESS;
}
static EFI_BOOT_SERVICES services = { Locate, Resolve, Free };
static EFI_SYSTEM_TABLE system_table = { &services };
static EFI_STATUS Write(EFI_PCI_IO_PROTOCOL *io, int width, UINT32 offset, UINTN n, VOID *in) {
  MOCK_DEVICE *m = (MOCK_DEVICE *)io->context;
  if (!in) return 3;
  if (width == EfiPciIoWidthUint16 && offset == 4 && n == 1) {
    UINT16 val = *(UINT16 *)in;
    m->dwords[1] = (m->dwords[1] & 0xffff0000U) | val;
    return EFI_SUCCESS;
  }
  return EFI_SUCCESS;
}
static EFI_STATUS Attributes(EFI_PCI_IO_PROTOCOL *io, int op, uint64_t attrs, uint64_t *out) {
  MOCK_DEVICE *m = (MOCK_DEVICE *)io->context;
  if (op == EfiPciIoAttributeOperationSupported && out) {
    *out = EFI_PCI_IO_ATTRIBUTE_MEMORY;
    return EFI_SUCCESS;
  }
  if (op == EfiPciIoAttributeOperationEnable && (attrs & EFI_PCI_IO_ATTRIBUTE_MEMORY)) {
    m->dwords[1] |= 0x2U;
    return EFI_SUCCESS;
  }
  return EFI_SUCCESS;
}
static void Populate(size_t i, GU_GPU_IDENTITY id) {
  MOCK_DEVICE *m = &gpu[i]; memset(m, 0, sizeof(*m));
  m->protocol.GetLocation = GetLocation; m->protocol.Pci.Read = Read;
  m->protocol.Pci.Write = Write;
  m->protocol.Attributes = Attributes;
  m->protocol.context = m;
  m->dwords[0] = id.pci_id;
  m->dwords[1] = 0x00100002U; /* Memory space enabled by default */
  m->dwords[2] = 0x03000000U;
  m->dwords[0x2c / 4] = id.subsystem_id;
  m->dwords[4] = 0xfb000000U + (UINT32)(i * 0x1000000U);
  m->segment = id.segment; m->bus = id.bus;
  m->device = id.device; m->function = id.function;
  handles[i] = &m->protocol;
}
static void ResetPair(void) {
  memset(&Gu, 0, sizeof(Gu)); init_calls = free_calls = log_calls = 0;
  fail_pool_free = redirect_on_refresh = 0; resolve_calls = 0; count = 2;
  Populate(0, GuPinnedAd102); Populate(1, GuPinnedGa102);
}
#include "../src/gpu_discovery.c"

int main(void) {
  EFI_STATUS status;
  GU_DISCOVERED_DEVICE devs[GU_MAX_DISCOVERED_DEVICES];
  UINTN dev_count = 0;

  /* 1. Multi-GPU discovery finds both GPUs */
  ResetPair();
  status = GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count);
  CHECK(status == EFI_SUCCESS && dev_count == 2 && free_calls == 1);
  CHECK(devs[0].device_id == 0x2684 && !devs[0].is_ampere && !devs[0].is_turing);
  CHECK(devs[1].device_id == 0x220a && devs[1].is_ampere && !devs[1].is_turing);

  /* 2. Reversed order discovery */
  ResetPair();
  Populate(0, GuPinnedGa102); Populate(1, GuPinnedAd102);
  status = GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count);
  CHECK(status == EFI_SUCCESS && dev_count == 2 && free_calls == 1);
  CHECK(devs[0].device_id == 0x220a && devs[0].is_ampere);
  CHECK(devs[1].device_id == 0x2684 && !devs[1].is_ampere);

  /* 3. Failures in PCI reading or topology */
  ResetPair(); count = 1; gpu[0].read_fail = 1;
  CHECK(GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count) == EFI_UNSUPPORTED && dev_count == 0);
  ResetPair(); count = 1; gpu[0].location_fail = 1;
  CHECK(GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count) == EFI_UNSUPPORTED && dev_count == 0);
  ResetPair(); count = 1; fail_pool_free = 1;
  CHECK(GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count) == EFI_UNSUPPORTED && dev_count == 0);

  /* 4. Single GPU successful discovery and binding */
  ResetPair(); count = 1;
  status = GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count);
  CHECK(status == EFI_SUCCESS && dev_count == 1);
  CHECK(devs[0].handle == handles[0] && devs[0].device_id == 0x2684 && !devs[0].is_ampere);
  GuBindDevice(system_table.BootServices, (EFI_HANDLE)1, &devs[0]);
  CHECK(init_calls == 1 && Gu.handle == handles[0] && Gu.device_id == 0x2684 && !Gu.is_ampere);

  /* 5. Mutated read / invalid PCI config */
  ResetPair(); count = 1; gpu[0].mutate_at_full_read = 1;
  CHECK(GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count) == EFI_UNSUPPORTED);
  ResetPair(); count = 1; redirect_on_refresh = 1;
  CHECK(GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count) == EFI_UNSUPPORTED);

  /* 6. Unsupported Device ID */
  ResetPair(); count = 1; gpu[0].dwords[0] = 0x123410deU;
  CHECK(GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count) == EFI_UNSUPPORTED);

  /* 7. Mixed system: 1 NVIDIA GPU + 1 AMD GPU */
  ResetPair(); count = 2; gpu[1].dwords[0] = 0x164e1002U;
  status = GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count);
  CHECK(status == EFI_SUCCESS && dev_count == 1);
  CHECK(devs[0].handle == handles[0]);
  GuBindDevice(system_table.BootServices, (EFI_HANDLE)1, &devs[0]);
  CHECK(Gu.handle == handles[0]);

  /* 8. Headless / secondary compute GPU with unmapped memory space (cmd=0x0) */
  ResetPair(); count = 1; gpu[0].dwords[1] = 0x00100000U; /* cmd=0x0 */
  status = GuDiscoverAllGpus((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count);
  CHECK(status == EFI_SUCCESS && dev_count == 1);
  CHECK(devs[0].device_id == 0x2684);
  CHECK((gpu[0].dwords[1] & 0x2U) == 0x2U); /* Memory decode was activated */

  /* The pre-menu inventory must leave a secondary card's PCI command intact. */
  ResetPair();
  gpu[1].dwords[1] = 0x00100000U;
  status = GuDiscoverGpusReadOnly((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count);
  CHECK(status == EFI_SUCCESS && dev_count == 2 && devs[1].is_ampere);
  CHECK(gpu[1].dwords[1] == 0x00100000U);

  /* 9. 64-bit MMIO BAR0 must combine BAR0 low + high DWORDs */
  ResetPair(); count = 1;
  gpu[0].dwords[4] = 0xfb000004U;
  gpu[0].dwords[5] = 0x00000010U;
  status = GuDiscoverGpusReadOnly((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count);
  CHECK(status == EFI_SUCCESS && dev_count == 1);
  CHECK(devs[0].bar_base == 0x00000010fb000000ULL);
  GuBindDevice(system_table.BootServices, (EFI_HANDLE)1, &devs[0]);
  CHECK(Gu.bar_base == 0x00000010fb000000ULL && Gu.bar_size == 0x1000000ULL);

  ResetPair(); count = 1;
  gpu[0].dwords[4] = 0x00000004U;
  gpu[0].dwords[5] = 0x00000010U;
  status = GuDiscoverGpusReadOnly((EFI_HANDLE)1, &system_table, devs, GU_MAX_DISCOVERED_DEVICES, &dev_count);
  CHECK(status == EFI_SUCCESS && dev_count == 1);
  CHECK(devs[0].bar_base == 0x0000001000000000ULL);

  printf("PASS UEFI discovery adapter: %u checks; mocked protocols only\n", checks);
  return 0;
}
