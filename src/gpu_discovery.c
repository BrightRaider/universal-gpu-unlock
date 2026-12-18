/* SPDX-License-Identifier: GPL-2.0-only */
#include "gpu_discovery.h"
#ifndef GU_DISCOVERY_HOST_TEST
#include "port.h"
#include "checks.h"
#endif
#include "gpu_inventory.h"

static EFI_GUID PciGuid = EFI_PCI_IO_PROTOCOL_GUID;

typedef struct {
  EFI_BOOT_SERVICES *services;
  EFI_HANDLE *handles;
} GU_PCI_READER_CONTEXT;

static int ReadPciIdentity(void *opaque, size_t index, GU_GPU_RECORD *record) {
  GU_PCI_READER_CONTEXT *ctx = (GU_PCI_READER_CONTEXT *)opaque;
  EFI_PCI_IO_PROTOCOL *io = NULL;
  EFI_STATUS s;
  UINT32 id = 0, pci_class = 0, subsystem = 0;
  UINTN segment, bus, device, function;
  if (!ctx || !record || !ctx->handles || !ctx->services) return -1;
  s = ctx->services->HandleProtocol(ctx->handles[index], &PciGuid, (VOID **)&io);
  if (EFI_ERROR(s) || !io || !io->Pci.Read) return -1;
  s = io->Pci.Read(io, EfiPciIoWidthUint32, 0, 1, &id);
  if (EFI_ERROR(s)) return -1;
  record->handle = ctx->handles[index];
  record->pci = io;
  record->pci_id = id;
  if ((id & 0xffffU) != 0x10deU) return 0;
  if (!io->GetLocation) return -1;
  s = io->Pci.Read(io, EfiPciIoWidthUint32, 8, 1, &pci_class);
  if (EFI_ERROR(s)) return -1;
  s = io->Pci.Read(io, EfiPciIoWidthUint32, 0x2c, 1, &subsystem);
  if (EFI_ERROR(s)) return -1;
  s = io->GetLocation(io, &segment, &bus, &device, &function);
  if (EFI_ERROR(s) || segment > 0xffffU || bus > 255U ||
      device > 31U || function > 7U) return -1;
  record->class_code = (UINT16)(pci_class >> 16);
  record->subsystem_id = subsystem;
  record->segment = (UINT32)segment;
  record->bus = (UINT32)bus;
  record->device = (UINT32)device;
  record->function = (UINT32)function;
  return 0;
}

#ifndef GU_DISCOVERY_HOST_TEST
/* physicsdolphin v2.1.12-rc6 SLOT-REVIVE:
 * Secondary Bus Reset (SBR) & GOP-Decouple sequence for OEM systems (Dell/HP)
 * or fast warm reboots where PCIe slots linger in PMCSR != D0 or child 0xffff.
 * CRITICAL: GOP must always be decoupled via DisconnectController before SBR,
 * otherwise missing link transactions freeze UEFI firmware completely. */
static VOID GuSlotRevive(EFI_BOOT_SERVICES *bs, EFI_HANDLE handle,
                         EFI_PCI_IO_PROTOCOL *io, UINTN seg, UINTN bus,
                         UINTN dev, UINTN fun, UINT32 config[64]) {
  if (!bs || !handle || !io || !config) return;

  GuLog("SLOT-REVIVE: Initiating PCIe revival on seg=%u bus=%u dev=%u fun=%u (DevID=0x%08x cmd=0x%04x)\n",
        (unsigned)seg, (unsigned)bus, (unsigned)dev, (unsigned)fun, config[0], (unsigned)(config[1] & 0xffff));

  /* Step 1: Disconnect GOP / Display drivers first to avoid firmware freeze during SBR / power state switch */
  if (bs->DisconnectController) {
    (VOID)bs->DisconnectController(handle, NULL, NULL);
  }

  /* Step 2: Traverse capabilities to find PCI Power Management and force PMCSR -> D0 */
  UINT8 cap_ptr = (UINT8)(config[0x34 / 4] & 0xfcU);
  UINTN steps = 0;
  while (cap_ptr >= 0x40 && cap_ptr <= 0xf8 && ++steps < 48) {
    UINT8 cap_id = 0, next_ptr = 0;
    UINT16 pmcsr = 0;
    if (EFI_ERROR(io->Pci.Read(io, EfiPciIoWidthUint8, cap_ptr, 1, &cap_id))) break;
    if (EFI_ERROR(io->Pci.Read(io, EfiPciIoWidthUint8, cap_ptr + 1, 1, &next_ptr))) break;
    if (cap_id == 0x01) { /* EFI_PCI_CAPABILITY_ID_PMI */
      if (!EFI_ERROR(io->Pci.Read(io, EfiPciIoWidthUint16, cap_ptr + 4, 1, &pmcsr))) {
        if ((pmcsr & 3U) != 0) {
          UINT16 new_pmcsr = (UINT16)(pmcsr & ~3U);
          GuLog("SLOT-REVIVE: Waking device from D%u to D0 (PMCSR: 0x%04x -> 0x%04x)\n",
                (unsigned)(pmcsr & 3U), (unsigned)pmcsr, (unsigned)new_pmcsr);
          (VOID)io->Pci.Write(io, EfiPciIoWidthUint16, cap_ptr + 4, 1, &new_pmcsr);
          if (bs->Stall) bs->Stall(10000); /* 10ms D3hot->D0 recovery time */
        }
      }
      break;
    }
    cap_ptr = (UINT8)(next_ptr & 0xfcU);
  }

  /* Step 3: If still unresponsive or reporting child 0xffff, issue Secondary Bus Reset on upstream bridge */
  UINT32 probe_id = 0;
  (VOID)io->Pci.Read(io, EfiPciIoWidthUint32, 0, 1, &probe_id);
  if (bus > 0 && (probe_id == 0xffffffffU || (probe_id & 0xffffU) == 0xffffU) &&
      bs->LocateHandleBuffer && bs->HandleProtocol && bs->FreePool) {
    EFI_HANDLE *bridge_handles = NULL;
    UINTN bridge_count = 0;
    EFI_STATUS br_s = bs->LocateHandleBuffer(ByProtocol, &PciGuid, NULL, &bridge_count, &bridge_handles);
    if (!EFI_ERROR(br_s) && bridge_handles) {
      for (UINTN b_idx = 0; b_idx < bridge_count; b_idx++) {
        EFI_PCI_IO_PROTOCOL *bridge_io = NULL;
        if (EFI_ERROR(bs->HandleProtocol(bridge_handles[b_idx], &PciGuid, (VOID **)&bridge_io)) || !bridge_io)
          continue;
        UINTN br_seg = 0, br_bus = 0, br_dev = 0, br_fun = 0;
        if (bridge_io->GetLocation &&
            !EFI_ERROR(bridge_io->GetLocation(bridge_io, &br_seg, &br_bus, &br_dev, &br_fun)) &&
            br_seg != seg) {
          continue;
        }
        UINT8 hdr_type = 0, sec_bus = 0;
        if (EFI_ERROR(bridge_io->Pci.Read(bridge_io, EfiPciIoWidthUint8, 0x0e, 1, &hdr_type)))
          continue;
        if ((hdr_type & 0x7fU) == 0x01) { /* PCI-to-PCI Bridge */
          if (EFI_ERROR(bridge_io->Pci.Read(bridge_io, EfiPciIoWidthUint8, 0x19, 1, &sec_bus)))
            continue;
          if (sec_bus == bus) {
            UINT16 bctrl = 0;
            if (EFI_ERROR(bridge_io->Pci.Read(bridge_io, EfiPciIoWidthUint16, 0x3e, 1, &bctrl)) ||
                bctrl == 0xffffU) {
              GuLog("SLOT-REVIVE: Upstream bridge on seg=%u bus=%u BridgeCtrl read failed; skipping SBR\n",
                    (unsigned)seg, (unsigned)sec_bus);
              break;
            }
            GuLog("SLOT-REVIVE: Upstream bridge on seg=%u bus=%u found; asserting SBR (BridgeCtrl: 0x%04x)\n",
                  (unsigned)seg, (unsigned)sec_bus, (unsigned)bctrl);
            UINT16 sbr_set = (UINT16)(bctrl | 0x0040U);
            (VOID)bridge_io->Pci.Write(bridge_io, EfiPciIoWidthUint16, 0x3e, 1, &sbr_set);
            if (bs->Stall) bs->Stall(2000); /* 2ms reset assertion per PCI spec */
            UINT16 sbr_clear = (UINT16)(bctrl & ~0x0040U);
            (VOID)bridge_io->Pci.Write(bridge_io, EfiPciIoWidthUint16, 0x3e, 1, &sbr_clear);
            if (bs->Stall) bs->Stall(100000); /* 100ms link training settling time */
            break;
          }
        }
      }
      (VOID)bs->FreePool(bridge_handles);
    }
  }

  /* Step 4: Restore BAR attributes and command decode from UEFI bookkeeping */
  if (config[4] != 0 && config[4] != 0xffffffffU) {
    (VOID)io->Pci.Write(io, EfiPciIoWidthUint32, 0x10, 1, &config[4]);
  }
  if (config[5] != 0 && config[5] != 0xffffffffU) {
    (VOID)io->Pci.Write(io, EfiPciIoWidthUint32, 0x14, 1, &config[5]);
  }
  if (io->Attributes) {
    UINT64 supported = 0;
    if (!EFI_ERROR(io->Attributes(io, EfiPciIoAttributeOperationSupported, 0, &supported))) {
      if (supported & EFI_PCI_IO_ATTRIBUTE_MEMORY) {
        (VOID)io->Attributes(io, EfiPciIoAttributeOperationEnable, EFI_PCI_IO_ATTRIBUTE_MEMORY, NULL);
      }
    }
  }
  if (config[1] != 0xffffffffU) {
    UINT16 restore_cmd = (UINT16)((config[1] & 0xffffU) | 0x0006U);
    (VOID)io->Pci.Write(io, EfiPciIoWidthUint16, 0x04, 1, &restore_cmd);
  }
  if (bs->Stall) bs->Stall(5000);

  /* Step 5: Refresh config space */
  (VOID)io->Pci.Read(io, EfiPciIoWidthUint32, 0, 64, config);
  GuLog("SLOT-REVIVE: Post-revive check: DevID=0x%08x cmd=0x%04x bar0=0x%08x bar0_hi=0x%08x\n",
        config[0], (unsigned)(config[1] & 0xffff), config[4], config[5]);
}

static UINT8 GuReadPmiState(EFI_PCI_IO_PROTOCOL *io, UINT8 cap_ptr, UINT16 *out_pmcsr) {
  UINTN steps = 0;
  if (out_pmcsr) *out_pmcsr = 0;
  /* The low two bits of a capability pointer are reserved and must be masked (PCI 3.0, 6.7). */
  cap_ptr &= 0xfcU;
  while (io && io->Pci.Read && cap_ptr >= 0x40U && cap_ptr <= 0xf8U && ++steps < 48U) {
    UINT8 cap_id = 0, next_ptr = 0;
    if (EFI_ERROR(io->Pci.Read(io, EfiPciIoWidthUint8, cap_ptr, 1, &cap_id))) break;
    if (EFI_ERROR(io->Pci.Read(io, EfiPciIoWidthUint8, cap_ptr + 1U, 1, &next_ptr))) break;
    if (cap_id == 0x01U) {
      UINT16 pmcsr = 0;
      if (!EFI_ERROR(io->Pci.Read(io, EfiPciIoWidthUint16, cap_ptr + 4U, 1, &pmcsr))) {
        if (out_pmcsr) *out_pmcsr = pmcsr;
        return (UINT8)(pmcsr & 3U);
      }
      break;
    }
    cap_ptr = (UINT8)(next_ptr & 0xfcU);
  }
  return 0xffU;
}

/* Read-only diagnostic when zero NVIDIA GPUs are accepted: checks whether OEM
 * firmware zeroed Root Port Secondary/Subordinate bus registers (0x18), cleared
 * Bridge Memory Space Enable / MemBase-Limit windows, or parked ports in D1-D3. */
static VOID GuLogZeroedRootPortHint(EFI_BOOT_SERVICES *bs) {
  EFI_HANDLE *handles = NULL;
  UINTN count = 0, unresp_0xffff = 0, zeroed_rp = 0, no_mse_br = 0, zero_memwin = 0, d3_br = 0;
  if (!bs || !bs->LocateHandleBuffer || !bs->HandleProtocol || !bs->FreePool) return;
  if (EFI_ERROR(bs->LocateHandleBuffer(ByProtocol, &PciGuid, NULL, &count, &handles)) || !handles)
    return;
  for (UINTN i = 0; i < count; i++) {
    EFI_PCI_IO_PROTOCOL *io = NULL;
    UINT32 cfg[16];
    UINTN seg = 0, bus = 0, dev = 0, fun = 0;
    if (EFI_ERROR(bs->HandleProtocol(handles[i], &PciGuid, (VOID **)&io)) || !io || !io->Pci.Read)
      continue;
    if (EFI_ERROR(io->Pci.Read(io, EfiPciIoWidthUint32, 0, 16, cfg))) continue;
    if (cfg[0] == 0xffffffffU || (cfg[0] & 0xffffU) == 0xffffU) {
      if (io->GetLocation && !EFI_ERROR(io->GetLocation(io, &seg, &bus, &dev, &fun)) && bus > 0) {
        unresp_0xffff++;
      }
      continue;
    }
    if (((cfg[2] >> 16) & 0xffffU) == 0x0604U) {
      UINT16 cmd = (UINT16)(cfg[1] & 0xffffU);
      UINT8 sec = (UINT8)((cfg[0x18 / 4] >> 8) & 0xffU);
      UINT8 sub = (UINT8)((cfg[0x18 / 4] >> 16) & 0xffU);
      UINT32 mem_win = cfg[0x20 / 4];
      UINT16 pmcsr = 0;
      UINT8 d_state = GuReadPmiState(io, (UINT8)(cfg[0x34 / 4] & 0xffU), &pmcsr);
      if (sec == 0 && sub == 0) zeroed_rp++;
      if ((cmd & 0x0002U) == 0) no_mse_br++;
      if ((sec > 0 || sub > 0) && mem_win == 0U) zero_memwin++;
      if (d_state != 0xffU && d_state != 0U) d3_br++;
    }
  }
  (VOID)bs->FreePool(handles);
  if (unresp_0xffff > 0 || zeroed_rp > 0 || no_mse_br > 0 || zero_memwin > 0 || d3_br > 0) {
    GuLog("Discovery bridge/OCuLink hint: 0xFFFF_dev=%u zero_bus_br=%u no_mse_br=%u zero_memwin_br=%u non_d0_br=%u\n",
          (unsigned)unresp_0xffff, (unsigned)zeroed_rp, (unsigned)no_mse_br,
          (unsigned)zero_memwin, (unsigned)d3_br);
  }
}
#endif

static EFI_STATUS DiscoverGpus(EFI_HANDLE image, EFI_SYSTEM_TABLE *table,
                             GU_DISCOVERED_DEVICE *devices, UINTN max_devices,
                             UINTN *out_count, int allow_mutation) {
  EFI_HANDLE *handles = NULL;
  UINTN count = 0, seg, bus, dev, fun;
  GU_GPU_INVENTORY inventory;
  GU_PCI_READER_CONTEXT context;
  size_t i;
  int result;
  EFI_STATUS s, released;
  UINTN discovered = 0;

  if (!image || !table || !table->BootServices ||
      !table->BootServices->LocateHandleBuffer ||
      !table->BootServices->HandleProtocol ||
      !table->BootServices->FreePool ||
      !devices || max_devices == 0 || !out_count) return EFI_INVALID_PARAMETER;

  *out_count = 0;
  s = table->BootServices->LocateHandleBuffer(ByProtocol, &PciGuid, NULL,
                                               &count, &handles);
  if (EFI_ERROR(s)) return EFI_UNSUPPORTED;
  if (!handles || !count || count > GU_INVENTORY_MAX_HANDLES) {
    if (handles) (VOID)table->BootServices->FreePool(handles);
    return EFI_UNSUPPORTED;
  }
  context.services = table->BootServices;
  context.handles = handles;
  result = GuCollectGpuInventory((size_t)count, ReadPciIdentity, &context,
                                 &inventory);
  released = table->BootServices->FreePool(handles);
  if (result != GU_INVENTORY_OK || EFI_ERROR(released)) {
    GuLog("PCI inventory refused: scan=%d free=%#llx\n", result,
          (unsigned long long)released);
    return EFI_UNSUPPORTED;
  }

  GuLog("Discovery: scan evaluated %zu PCI handles, %zu NVIDIA candidate(s)\n",
        (size_t)count, inventory.count);

  for (i = 0; i < inventory.count && discovered < max_devices; i++) {
    const GU_GPU_RECORD *p = &inventory.nvidia[i];
    EFI_PCI_IO_PROTOCOL *io = NULL;
    UINT32 config[64];
    GU_CAPS caps = {0};

    GuLog("Discovery candidate [%zu]: DevID=0x%04x (0x%08x) loc=%u:%u:%u:%u\n",
          i + 1, (unsigned)(p->pci_id >> 16), p->pci_id,
          (unsigned)p->segment, (unsigned)p->bus, (unsigned)p->device, (unsigned)p->function);

    if (!GuIsSupportedPciId(p->pci_id)) {
      GuLog("Discovery candidate [%zu] rejected: unsupported DevID 0x%04x\n",
            i + 1, (unsigned)(p->pci_id >> 16));
      continue;
    }

    s = table->BootServices->HandleProtocol((EFI_HANDLE)p->handle,
                                            &PciGuid, (VOID **)&io);
    if (EFI_ERROR(s) || io != p->pci || !io ||
        !io->GetLocation || !io->Pci.Read) {
      GuLog("Discovery candidate [%zu] rejected: PciIo protocol error\n", i + 1);
      continue;
    }

    s = io->GetLocation(io, &seg, &bus, &dev, &fun);
    if (EFI_ERROR(s) || seg != p->segment || bus != p->bus ||
        dev != p->device || fun != p->function) {
      GuLog("Discovery candidate [%zu] rejected: location mismatch\n", i + 1);
      continue;
    }

    s = io->Pci.Read(io, EfiPciIoWidthUint32, 0, 64, config);
    if (EFI_ERROR(s)) continue;
    if (config[0] != p->pci_id ||
        config[0x2c / 4] != p->subsystem_id ||
        (config[2] >> 16) != p->class_code) {
#ifndef GU_DISCOVERY_HOST_TEST
      if (allow_mutation && (config[0] == 0xffffffffU || (config[0] & 0xffffU) == 0xffffU)) {
        GuLog("Discovery candidate [%zu]: Link unresponsive / child 0xffff; attempting SLOT-REVIVE\n", i + 1);
        GuSlotRevive(table->BootServices, (EFI_HANDLE)p->handle, io, seg, bus, dev, fun, config);
      }
#endif
      if (config[0] != p->pci_id ||
          config[0x2c / 4] != p->subsystem_id ||
          (config[2] >> 16) != p->class_code) {
        GuLog("Discovery candidate [%zu] rejected: config header mismatch (cmd=0x%x rom=0x%x)\n",
              i + 1, (unsigned)(config[1] & 0xffff), config[0x30 / 4]);
        continue;
      }
    }

    /* Headless / secondary compute card activation: if the card has no display outputs
     * or is not the primary display adapter, motherboard firmware leaves memory space decoding disabled.
     * Activate memory space decoding via PciIo protocol so BAR0 MMIO and VBIOS registers can be read. */
    if (allow_mutation && (config[1] & 0x2) == 0) {
      UINT64 supported = 0;
      GuLog("Discovery candidate [%zu]: Memory decode unmapped (cmd=0x%x); activating PCI memory space\n",
            i + 1, (unsigned)(config[1] & 0xffff));
      if (io->Attributes && !EFI_ERROR(io->Attributes(io, EfiPciIoAttributeOperationSupported, 0, &supported))) {
        if (supported & EFI_PCI_IO_ATTRIBUTE_MEMORY) {
          (VOID)io->Attributes(io, EfiPciIoAttributeOperationEnable, EFI_PCI_IO_ATTRIBUTE_MEMORY, NULL);
        }
      }
      (VOID)io->Pci.Read(io, EfiPciIoWidthUint32, 0, 64, config);
      if ((config[1] & 0x2) == 0 && io->Pci.Write) {
        UINT16 cmd = (UINT16)((config[1] & 0xffff) | 0x2);
        (VOID)io->Pci.Write(io, EfiPciIoWidthUint16, 4, 1, &cmd);
        (VOID)io->Pci.Read(io, EfiPciIoWidthUint32, 0, 64, config);
      }
    }

    if (!GuCheckConfig(config, seg, bus, dev, fun, &caps) && allow_mutation) {
#ifndef GU_DISCOVERY_HOST_TEST
      /* Check if rejected due to PMCSR != D0 */
      UINT8 p_ptr = (UINT8)(config[0x34 / 4] & 0xfcU);
      BOOLEAN not_d0 = FALSE;
      UINTN steps = 0;
      while (allow_mutation && p_ptr >= 0x40 && p_ptr <= 0xf8 && ++steps < 48) {
        UINT8 cap_id = (UINT8)(config[p_ptr / 4] & 0xffU);
        if (cap_id == 0x01) { /* PMI */
          UINT16 pmcsr = (UINT16)(config[(p_ptr + 4) / 4] & 0xffffU);
          if ((pmcsr & 3U) != 0) not_d0 = TRUE;
          break;
        }
        p_ptr = (UINT8)((config[p_ptr / 4] >> 8) & 0xfcU);
      }
      if (not_d0) {
        GuLog("Discovery candidate [%zu]: PMCSR != D0; attempting SLOT-REVIVE\n", i + 1);
        GuSlotRevive(table->BootServices, (EFI_HANDLE)p->handle, io, seg, bus, dev, fun, config);
        if (GuCheckConfig(config, seg, bus, dev, fun, &caps)) {
          GuLog("Discovery candidate [%zu]: Successfully revived to D0!\n", i + 1);
          goto candidate_accepted;
        }
      }
#endif
      GuLog("Discovery candidate [%zu] rejected: config check failed (cmd=0x%x bar0=0x%x bar0_hi=0x%x rom=0x%x)\n",
            i + 1, (unsigned)(config[1] & 0xffff), config[4], config[5], config[0x30 / 4]);
      continue;
    }
#ifndef GU_DISCOVERY_HOST_TEST
candidate_accepted:
#endif

    GU_DISCOVERED_DEVICE *d = &devices[discovered];
    d->handle = (EFI_HANDLE)p->handle;
    d->io = io;
    d->device_id = (UINT16)(p->pci_id >> 16);
    d->bar_base = GuExtractBar0Base(config);
    d->pm_cap = caps.pm;
    d->pcie_cap = caps.pcie;
    d->pcie_version = caps.pcie_version;
    d->msi_cap = caps.msi;
    d->msix_cap = caps.msix;
    d->is_ampere = (UINT8)GuIsAmpereDeviceId(d->device_id);
    d->is_turing = (UINT8)GuIsTuringDeviceId(d->device_id);
    discovered++;
  }

  *out_count = discovered;
  if (discovered == 0) {
#ifndef GU_DISCOVERY_HOST_TEST
    GuLogZeroedRootPortHint(table->BootServices);
#endif
    return EFI_UNSUPPORTED;
  }
  return EFI_SUCCESS;
}

EFI_STATUS GuDiscoverAllGpus(EFI_HANDLE image, EFI_SYSTEM_TABLE *table,
                            GU_DISCOVERED_DEVICE *devices, UINTN max_devices,
                            UINTN *out_count) {
  return DiscoverGpus(image, table, devices, max_devices, out_count, 1);
}

EFI_STATUS GuDiscoverGpusReadOnly(EFI_HANDLE image, EFI_SYSTEM_TABLE *table,
                                 GU_DISCOVERED_DEVICE *devices, UINTN max_devices,
                                 UINTN *out_count) {
  return DiscoverGpus(image, table, devices, max_devices, out_count, 0);
}

VOID GuBindDevice(EFI_BOOT_SERVICES *bs, EFI_HANDLE image, const GU_DISCOVERED_DEVICE *dev) {
  if (!bs || !dev) return;
  GuInit(bs, dev->io);
  Gu.image = image;
  Gu.handle = dev->handle;
  Gu.device_id = dev->device_id;
  Gu.is_ampere = (UINT8)dev->is_ampere;
  Gu.is_turing = (UINT8)dev->is_turing;
  Gu.bar_base = dev->bar_base;
  Gu.bar_size = (dev->bar_base != 0ULL && (dev->bar_base & 0xffffffULL) == 0ULL)
                    ? 0x1000000ULL
                    : 0ULL;
  Gu.pm_cap = dev->pm_cap;
  Gu.pcie_cap = dev->pcie_cap;
  Gu.pcie_version = dev->pcie_version;
  Gu.msi_cap = dev->msi_cap;
  Gu.msix_cap = dev->msix_cap;
}

const char *GuArchName(const GU_DISCOVERED_DEVICE *dev) {
  if (!dev) return "Unknown";
  if (dev->is_ampere) return "Ampere";
  if (dev->is_turing) return "Turing";
  return "Ada Lovelace";
}

VOID GuLogInventory(const char *prefix, const GU_DISCOVERED_DEVICE *devices, UINTN count) {
  UINTN g;
  if (!prefix) prefix = "";
  GuLog("%sPCI Multi-GPU Inventory: %u supported NVIDIA GPU(s)\n", prefix, (unsigned)count);
  for (g = 0; devices && g < count; g++)
    GuLog("%s  GPU [%u/%u]: DevID 0x%04x (%s)\n", prefix, (unsigned)(g + 1), (unsigned)count,
          (unsigned)devices[g].device_id, GuArchName(&devices[g]));
  if (count > 1)
    GuLog("%sMulti-GPU: %u GPU(s) queued for sequential unlock\n", prefix,
          (unsigned)count);
}
