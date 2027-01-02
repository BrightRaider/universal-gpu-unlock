/* SPDX-License-Identifier: GPL-2.0-only */
/* Repro: the second GPU of a two-GPU system must pass the preflight state check after the first GPU finished cleanly. */

#include "../src/unlock_release.c"

int printf(const char *, ...);
void *malloc(size_t);
void free(void *);

/* Stubs for symbols required by unlock_release.c */
GU_PLATFORM Gu;
GU_ASSET GuAssets[GU_ASSET_COUNT];
BOOLEAN GuAssetsValid(VOID) { return TRUE; }
const GU_ARCH_ASSETS *GuGetArchAssets(VOID) { return NULL; }
BOOLEAN GuColdEntry(VOID) { return TRUE; }
UINT32 GuRead32(UINT32 off) { (void)off; return 0; }
VOID GuWrite32(UINT32 off, UINT32 v) { (void)off; (void)v; }
VOID GuStall(UINTN us) { (void)us; }
EFI_STATUS GuFlr(VOID) { return EFI_SUCCESS; }
EFI_STATUS GuRestorePci(VOID) { return EFI_SUCCESS; }
EFI_STATUS GuEnableMaster(VOID) { return EFI_SUCCESS; }
EFI_STATUS GuClearMaster(VOID) { return EFI_SUCCESS; }
EFI_STATUS GuS3PrepareAndRegister(EFI_SYSTEM_TABLE *t) { (void)t; return EFI_SUCCESS; }
BOOLEAN GuSafeToReturn(VOID) { return TRUE; }
BOOLEAN GuFlrAllowed(VOID) { return TRUE; }
EFI_STATUS GuBootSyncLog(VOID) { return EFI_SUCCESS; }
EFI_STATUS GuBootClose(VOID) { return EFI_SUCCESS; }
VOID GuLog(const char *f, ...) { (void)f; }
BOOLEAN GuBootLogOpen(VOID) { return TRUE; }
BOOLEAN GuTargetConfig(const UINT32 *Config, UINTN Segment, UINTN Bus, UINTN Device, UINTN Function) {
  (void)Config; (void)Segment; (void)Bus; (void)Device; (void)Function; return TRUE;
}
int gpu_unlock_610_load_shared(struct pci_dev *pdev, struct gpu_unlock_610_shared *shared) {
  (void)pdev; (void)shared; return 0;
}
void gpu_unlock_610_release_shared(struct gpu_unlock_610_shared *shared) { (void)shared; }
int gpu_unlock_610_unlock(struct pci_dev *pdev, const struct gpu_unlock_610_shared *shared) {
  (void)pdev; (void)shared; return 0;
}
int gpu_unlock_execute_610(struct gpu_unlock_work_610 *w) { (void)w; return 0; }
VOID GuReleaseStagedVbiosEfiImage(VOID) {}
BOOLEAN GuGetStagedVbiosEfiImage(const UINT8 **p, UINTN *b, UINT16 *m, BOOLEAN *c) { (void)p; (void)b; (void)m; (void)c; return FALSE; }

static int failures = 0;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

/* ---- Console preflight & Alive() mocks (refs #24) ---- */
static EFI_HANDLE const MOCK_SELF      = (EFI_HANDLE)(UINTN)0x1000;
static EFI_HANDLE const MOCK_PCI_H     = (EFI_HANDLE)(UINTN)0x2000;
static EFI_HANDLE const MOCK_PCI2_H    = (EFI_HANDLE)(UINTN)0x2002;
static EFI_HANDLE const MOCK_PCI3_H    = (EFI_HANDLE)(UINTN)0x2003;
static EFI_HANDLE const MOCK_GOP_H     = (EFI_HANDLE)(UINTN)0x2001;
static EFI_HANDLE const MOCK_GOP2_H    = (EFI_HANDLE)(UINTN)0x2004;
static EFI_HANDLE const MOCK_NV_AGENT  = (EFI_HANDLE)(UINTN)0x3001;
static EFI_HANDLE const MOCK_GFX_AGENT = (EFI_HANDLE)(UINTN)0x3002;
static EFI_HANDLE const MOCK_OUT_H     = (EFI_HANDLE)(UINTN)0x4001;
static EFI_HANDLE const MOCK_IN_H      = (EFI_HANDLE)(UINTN)0x4002;
static EFI_HANDLE const MOCK_ERR_H     = (EFI_HANDLE)(UINTN)0x4003;
static EFI_HANDLE const MOCK_SIBLING_H = (EFI_HANDLE)(UINTN)0x5001;

static UINT8 MockCodeRegion[8192];
static UINT8 MockSiblingCodeRegion[8192];
static EFI_LOADED_IMAGE_PROTOCOL MockSiblingLoaded;
static int MockEnableSiblingImage = 0;
static int MockEnableMmap = 0;
static EFI_MEMORY_TYPE MockMmapMemType = EfiBootServicesCode;
static UINT32 MockPciCmd = 0x0003U;
static UINT64 MockPciAttrs = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY;
static UINT64 MockPciSupported = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER;
static UINT32 MockDisconnectClearCmdMask = 0;
static UINT64 MockDisconnectClearAttrMask = 0;
static int MockHeadless = 0;
static int MockHeadlessManaged = 0; /* the NVIDIA driver is bound to the headless card */
static int MockNoGop = 0;
static int MockSecondGop = 0;
static EFI_STATUS MockLegacyStatus = EFI_NOT_FOUND; /* what the firmware says about its legacy BIOS part */
static int MockAttrReadFails = 0;
static EFI_HANDLE MockConsoleTag = NULL; /* the console splitter uses this GOP */
static int MockStage2Detached = 0;
static int MockStage3Detached = 0;
static const UINT8 MockPciPath[] = { 1, 1, 6, 0, 0, 1, 0x7f, 0xff, 4, 0 };
static const UINT8 MockPci2Path[] = { 1, 1, 6, 0, 0, 2, 0x7f, 0xff, 4, 0 }; /* same bridge as MockIgpuGopPath */
static const UINT8 MockPci3Path[] = { 1, 1, 6, 0, 0, 3, 0x7f, 0xff, 4, 0 };
static const UINT8 MockGopPath[] = { 1, 1, 6, 0, 0, 1, 2, 0x10, 8, 0, 0, 0, 0, 0, 0x7f, 0xff, 4, 0 };
static const UINT8 MockIgpuGopPath[] = { 1, 1, 6, 0, 0, 2, 2, 0x10, 8, 0, 0, 0, 0, 0, 0x7f, 0xff, 4, 0 };
static int MockPciClaimed = 0;

static EFI_GRAPHICS_OUTPUT_MODE_INFORMATION MockGopInfo;
static EFI_GRAPHICS_OUTPUT_PROTOCOL_MODE MockGopMode;
static EFI_GRAPHICS_OUTPUT_PROTOCOL MockGopProto;
static EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL MockTextOut;
static EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL MockTextErr;
static EFI_SIMPLE_TEXT_INPUT_PROTOCOL MockTextIn;
static EFI_PCI_IO_PROTOCOL MockPciIo;
static EFI_DRIVER_BINDING_PROTOCOL MockNvBind;
static EFI_DRIVER_BINDING_PROTOCOL MockGfxBind;
static EFI_LOADED_IMAGE_PROTOCOL MockNvLoaded;
static EFI_LOADED_IMAGE_PROTOCOL MockGfxLoaded;
static EFI_BOOT_SERVICES MockPfBs;
static EFI_SYSTEM_TABLE MockPfSt;
static EFI_EVENT MockWaitEvent = (EFI_EVENT)(UINTN)0x9001;

static EFI_STATUS EFIAPI StubInReset(EFI_SIMPLE_TEXT_INPUT_PROTOCOL *T, BOOLEAN Ext) { (void)T; (void)Ext; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI StubInRead(EFI_SIMPLE_TEXT_INPUT_PROTOCOL *T, EFI_INPUT_KEY *K) { (void)T; (void)K; return EFI_NOT_READY; }
static EFI_STATUS EFIAPI StubDisconnect(EFI_HANDLE C, EFI_HANDLE D, EFI_HANDLE Ch) {
  (void)Ch;
  if (C == MOCK_GOP_H && D == MOCK_GFX_AGENT) {
    MockStage2Detached = 1;
  } else if (C == MOCK_PCI_H && D == MOCK_NV_AGENT) {
    MockStage3Detached = 1;
    MockPciCmd &= ~MockDisconnectClearCmdMask;
    MockPciAttrs &= ~MockDisconnectClearAttrMask;
  }
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI StubOpenProto(EFI_HANDLE H, EFI_GUID *P, VOID **I, EFI_HANDLE A, EFI_HANDLE C, UINT32 At) {
  (void)C;
  if (H == MOCK_PCI_H && P && Guid(P, &PciGuid) && (At & EFI_OPEN_PROTOCOL_EXCLUSIVE) && A == MOCK_SELF) {
    MockPciClaimed = 1;
    if (I) *I = &MockPciIo;
  }
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI StubCloseProto(EFI_HANDLE H, EFI_GUID *P, EFI_HANDLE A, EFI_HANDLE C) {
  (void)C;
  if (H == MOCK_PCI_H && P && Guid(P, &PciGuid) && A == MOCK_SELF) {
    MockPciClaimed = 0;
  }
  return EFI_SUCCESS;
}
static EFI_TPL EFIAPI StubRaiseTpl(EFI_TPL T) { return T; }
static VOID EFIAPI StubRestoreTpl(EFI_TPL T) { (void)T; }
static EFI_STATUS EFIAPI StubFreePool(VOID *B) { free(B); return EFI_SUCCESS; }

static EFI_STATUS EFIAPI StubGetLocation(EFI_PCI_IO_PROTOCOL *T, UINTN *S, UINTN *B, UINTN *D, UINTN *F) {
  (void)T; *S = 0; *B = 1; *D = 0; *F = 0; return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI StubPciRead(EFI_PCI_IO_PROTOCOL *T, EFI_PCI_IO_PROTOCOL_WIDTH W, UINT32 Off, UINTN Cnt, VOID *Buf) {
  (void)T; (void)W; (void)Off;
  UINT32 *c = (UINT32 *)Buf;
  for (UINTN i = 0; i < Cnt; i++) c[i] = 0;
  if (Cnt >= 2) { c[0] = 0x250410DEU; c[1] = MockPciCmd; }
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI StubPciAttrs(EFI_PCI_IO_PROTOCOL *T, EFI_PCI_IO_PROTOCOL_ATTRIBUTE_OPERATION Op, UINT64 A, UINT64 *Res) {
  (void)T;
  if (Op == EfiPciIoAttributeOperationGet && MockAttrReadFails) return EFI_DEVICE_ERROR;
  if (Op == EfiPciIoAttributeOperationGet && Res) { *Res = MockPciAttrs; return EFI_SUCCESS; }
  if (Op == EfiPciIoAttributeOperationSupported && Res) { *Res = MockPciSupported; return EFI_SUCCESS; }
  if (Op == EfiPciIoAttributeOperationEnable) {
    if ((A & MockPciSupported) != A) return EFI_UNSUPPORTED;
    MockPciAttrs |= A;
    if (A & EFI_PCI_IO_ATTRIBUTE_IO) MockPciCmd |= 1U;
    if (A & EFI_PCI_IO_ATTRIBUTE_MEMORY) MockPciCmd |= 2U;
    if (A & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER) MockPciCmd |= 4U;
    return EFI_SUCCESS;
  }
  if (Op == EfiPciIoAttributeOperationDisable) {
    MockPciAttrs &= ~A;
    if (A & EFI_PCI_IO_ATTRIBUTE_IO) MockPciCmd &= ~1U;
    if (A & EFI_PCI_IO_ATTRIBUTE_MEMORY) MockPciCmd &= ~2U;
    if (A & EFI_PCI_IO_ATTRIBUTE_BUS_MASTER) MockPciCmd &= ~4U;
    return EFI_SUCCESS;
  }
  return EFI_UNSUPPORTED;
}
static EFI_STATUS EFIAPI StubBarAttrs(EFI_PCI_IO_PROTOCOL *T, UINT8 Bar, UINT64 *Sup, VOID **Res) {
  (void)T; (void)Bar; if (Sup) *Sup = 0;
  EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR *d = (EFI_ACPI_ADDRESS_SPACE_DESCRIPTOR *)malloc(sizeof(*d));
  memset(d, 0, sizeof(*d));
  d->Desc = 0x8a; d->Len = 43; d->ResType = 0;
  d->AddrRangeMin = Gu.bar_base; d->AddrRangeMax = Gu.bar_base + 0xffffffULL; d->AddrLen = 0x1000000ULL;
  *Res = d;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI StubAllocatePool(EFI_MEMORY_TYPE PoolType, UINTN Size, VOID **Buf) {
  (void)PoolType;
  if (!Buf || !Size) return EFI_INVALID_PARAMETER;
  *Buf = malloc(Size);
  return *Buf ? EFI_SUCCESS : EFI_OUT_OF_RESOURCES;
}
static EFI_STATUS EFIAPI StubGetMemoryMap(UINTN *Size, EFI_MEMORY_DESCRIPTOR *Map, UINTN *Key, UINTN *DescSize, UINT32 *DescVer) {
  if (!MockEnableMmap || !Size || !DescSize) return EFI_UNSUPPORTED;
  *DescSize = sizeof(EFI_MEMORY_DESCRIPTOR);
  if (Key) *Key = 1;
  if (DescVer) *DescVer = 1;
  if (!Map || *Size < sizeof(EFI_MEMORY_DESCRIPTOR)) {
    *Size = sizeof(EFI_MEMORY_DESCRIPTOR);
    return EFI_BUFFER_TOO_SMALL;
  }
  memset(Map, 0, sizeof(EFI_MEMORY_DESCRIPTOR));
  Map->Type = MockMmapMemType;
  Map->PhysicalStart = (EFI_PHYSICAL_ADDRESS)(UINTN)MockSiblingCodeRegion;
  Map->NumberOfPages = 2; /* 8192 bytes */
  *Size = sizeof(EFI_MEMORY_DESCRIPTOR);
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI StubHandleProto(EFI_HANDLE H, EFI_GUID *P, VOID **I) {
  *I = NULL;
  if (Guid(P, &ConsoleOutDevGuid)) return H && H == MockConsoleTag ? EFI_SUCCESS : EFI_NOT_FOUND;
  if (Guid(P, &GopGuid) && H == MOCK_GOP2_H) { *I = &MockGopProto; return EFI_SUCCESS; }
  if (Guid(P, &PathGuid) && H == MOCK_GOP2_H) { *I = (VOID *)MockIgpuGopPath; return EFI_SUCCESS; }
  if (Guid(P, &GopGuid) && H == MOCK_GOP_H) { *I = &MockGopProto; return EFI_SUCCESS; }
  if (Guid(P, &PathGuid)) {
    if (H == MOCK_PCI_H) { *I = (VOID *)MockPciPath; return EFI_SUCCESS; }
    if (H == MOCK_PCI2_H) { *I = (VOID *)MockPci2Path; return EFI_SUCCESS; }
    if (H == MOCK_PCI3_H) { *I = (VOID *)MockPci3Path; return EFI_SUCCESS; }
    if (H == MOCK_GOP_H) { *I = (VOID *)(MockHeadless ? MockIgpuGopPath : MockGopPath); return EFI_SUCCESS; }
  }
  if (Guid(P, &PciGuid) && H == MOCK_PCI_H) { *I = &MockPciIo; return EFI_SUCCESS; }
  if (Guid(P, &BindingGuid)) {
    if (H == MOCK_NV_AGENT) { *I = &MockNvBind; return EFI_SUCCESS; }
    if (H == MOCK_GFX_AGENT) { *I = &MockGfxBind; return EFI_SUCCESS; }
  }
  if (Guid(P, &ImageGuid)) {
    if (H == MOCK_NV_AGENT) { *I = &MockNvLoaded; return EFI_SUCCESS; }
    if (H == MOCK_GFX_AGENT) { *I = &MockGfxLoaded; return EFI_SUCCESS; }
    if (H == MOCK_SIBLING_H) { *I = &MockSiblingLoaded; return EFI_SUCCESS; }
  }
  if (Guid(P, &InputGuid) && MockPfSt.ConsoleInHandle && H == MockPfSt.ConsoleInHandle && MockPfSt.ConIn) {
    *I = MockPfSt.ConIn; return EFI_SUCCESS;
  }
  if (Guid(P, &TextGuid)) {
    if (MockPfSt.ConsoleOutHandle && H == MockPfSt.ConsoleOutHandle && MockPfSt.ConOut) { *I = MockPfSt.ConOut; return EFI_SUCCESS; }
    if (MockPfSt.StandardErrorHandle && H == MockPfSt.StandardErrorHandle && MockPfSt.StdErr) { *I = MockPfSt.StdErr; return EFI_SUCCESS; }
  }
  return EFI_NOT_FOUND;
}
static EFI_STATUS EFIAPI StubLocateHandles(EFI_LOCATE_SEARCH_TYPE Type, EFI_GUID *P, VOID *Key, UINTN *Count, EFI_HANDLE **Buf) {
  (void)Key;
  if (Type == ByProtocol && P && Guid(P, &GopGuid)) {
    if (MockNoGop) { *Count = 0; *Buf = NULL; return EFI_NOT_FOUND; }
    EFI_HANDLE *h = (EFI_HANDLE *)malloc(2 * sizeof(EFI_HANDLE));
    UINTN n = 0;
    if (MockSecondGop) h[n++] = MOCK_GOP2_H;
    h[n++] = MOCK_GOP_H; *Count = n; *Buf = h; return EFI_SUCCESS;
  }
  if (Type == ByProtocol && P && Guid(P, &ImageGuid) && MockEnableSiblingImage) {
    EFI_HANDLE *h = (EFI_HANDLE *)malloc(sizeof(EFI_HANDLE));
    h[0] = MOCK_SIBLING_H; *Count = 1; *Buf = h; return EFI_SUCCESS;
  }
  if (Type == AllHandles) {
    EFI_HANDLE *h = (EFI_HANDLE *)malloc(2 * sizeof(EFI_HANDLE));
    h[0] = MOCK_PCI_H; h[1] = MOCK_GOP_H; *Count = 2; *Buf = h; return EFI_SUCCESS;
  }
  *Count = 0; *Buf = NULL; return EFI_NOT_FOUND;
}
static EFI_STATUS EFIAPI StubLocateProtocol(EFI_GUID *P, VOID *Reg, VOID **I) {
  (void)Reg;
  CHECK(Guid(P, &LegacyBiosGuid));
  *I = MockLegacyStatus == EFI_SUCCESS ? (VOID *)&MockLegacyStatus : NULL;
  return MockLegacyStatus;
}
static EFI_STATUS EFIAPI StubProtoPerHandle(EFI_HANDLE H, EFI_GUID ***Buf, UINTN *Count) {
  EFI_GUID **g = (EFI_GUID **)malloc(sizeof(EFI_GUID *));
  if (H == MOCK_PCI_H) g[0] = &PciGuid;
  else if (H == MOCK_GOP_H) g[0] = &GopGuid;
  else { free(g); *Count = 0; *Buf = NULL; return EFI_NOT_FOUND; }
  *Count = 1; *Buf = g; return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI StubOpenInfo(EFI_HANDLE H, EFI_GUID *P, EFI_OPEN_PROTOCOL_INFORMATION_ENTRY **Buf, UINTN *Count) {
  if (H == MOCK_PCI_H && Guid(P, &PciGuid)) {
    if (MockPciClaimed) {
      EFI_OPEN_PROTOCOL_INFORMATION_ENTRY *e = (EFI_OPEN_PROTOCOL_INFORMATION_ENTRY *)malloc(sizeof(*e));
      memset(e, 0, sizeof(*e));
      e->AgentHandle = MOCK_SELF;
      e->ControllerHandle = NULL;
      e->Attributes = EFI_OPEN_PROTOCOL_EXCLUSIVE;
      e->OpenCount = 1;
      *Count = 1; *Buf = e; return EFI_SUCCESS;
    }
    if ((!MockHeadless || MockHeadlessManaged) && !MockStage3Detached) {
      EFI_OPEN_PROTOCOL_INFORMATION_ENTRY *e = (EFI_OPEN_PROTOCOL_INFORMATION_ENTRY *)malloc(sizeof(*e));
      memset(e, 0, sizeof(*e));
      e->AgentHandle = MOCK_NV_AGENT;
      e->ControllerHandle = H;
      e->Attributes = EFI_OPEN_PROTOCOL_BY_DRIVER;
      e->OpenCount = 1;
      *Count = 1; *Buf = e; return EFI_SUCCESS;
    }
  } else if (H == MOCK_GOP_H && Guid(P, &GopGuid) && !MockHeadless && !MockStage2Detached) {
    EFI_OPEN_PROTOCOL_INFORMATION_ENTRY *e = (EFI_OPEN_PROTOCOL_INFORMATION_ENTRY *)malloc(sizeof(*e));
    memset(e, 0, sizeof(*e));
    e->AgentHandle = MOCK_GFX_AGENT;
    e->ControllerHandle = H;
    e->Attributes = EFI_OPEN_PROTOCOL_BY_DRIVER;
    e->OpenCount = 1;
    *Count = 1; *Buf = e; return EFI_SUCCESS;
  }
  *Count = 0; *Buf = NULL; return EFI_SUCCESS;
}
static void InitConsolePreflightMocks(void) {
  memset(&Plan, 0, sizeof(Plan));
  memset(&Gu, 0, sizeof(Gu));
  memset(&MockPfBs, 0, sizeof(MockPfBs));
  memset(&MockPfSt, 0, sizeof(MockPfSt));
  memset(&MockGopInfo, 0, sizeof(MockGopInfo));
  memset(&MockGopMode, 0, sizeof(MockGopMode));
  memset(&MockGopProto, 0, sizeof(MockGopProto));
  memset(&MockTextOut, 0, sizeof(MockTextOut));
  memset(&MockTextErr, 0, sizeof(MockTextErr));
  memset(&MockTextIn, 0, sizeof(MockTextIn));
  memset(&MockPciIo, 0, sizeof(MockPciIo));
  memset(&MockNvBind, 0, sizeof(MockNvBind));
  memset(&MockGfxBind, 0, sizeof(MockGfxBind));
  memset(&MockNvLoaded, 0, sizeof(MockNvLoaded));
  memset(&MockGfxLoaded, 0, sizeof(MockGfxLoaded));

  MockGopMode.Info = &MockGopInfo;
  MockGopMode.SizeOfInfo = sizeof(MockGopInfo);
  MockGopMode.FrameBufferBase = 0xD0000000ULL;
  MockGopMode.FrameBufferSize = 0x1000000U;
  MockGopProto.Mode = &MockGopMode;

  MockTextIn.Reset = StubInReset;
  MockTextIn.ReadKeyStroke = StubInRead;
  MockTextIn.WaitForKey = MockWaitEvent;

  MockPciIo.GetLocation = StubGetLocation;
  MockPciIo.Pci.Read = StubPciRead;
  MockPciIo.Attributes = StubPciAttrs;
  MockPciIo.GetBarAttributes = StubBarAttrs;

  MockNvLoaded.ImageBase = MockCodeRegion; MockNvLoaded.ImageSize = sizeof(MockCodeRegion); MockNvLoaded.ImageCodeType = EfiBootServicesCode;
  MockGfxLoaded.ImageBase = MockCodeRegion; MockGfxLoaded.ImageSize = sizeof(MockCodeRegion); MockGfxLoaded.ImageCodeType = EfiBootServicesCode;
  memset(&MockSiblingLoaded, 0, sizeof(MockSiblingLoaded));
  MockSiblingLoaded.ImageBase = MockSiblingCodeRegion; MockSiblingLoaded.ImageSize = sizeof(MockSiblingCodeRegion); MockSiblingLoaded.ImageCodeType = EfiBootServicesCode;
  MockEnableSiblingImage = 0; MockEnableMmap = 0; MockMmapMemType = EfiBootServicesCode;
  MockPciCmd = 0x0003U;
  MockPciAttrs = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY;
  MockPciSupported = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER;
  MockDisconnectClearCmdMask = 0;
  MockDisconnectClearAttrMask = 0;
  MockHeadless = 0;
  MockHeadlessManaged = 0;
  MockNoGop = 0;
  MockLegacyStatus = EFI_NOT_FOUND;
  MockAttrReadFails = 0;
  MockStage2Detached = 0;
  MockStage3Detached = 0;
  MockPciClaimed = 0;
  MockNvBind.Stop = (EFI_DRIVER_BINDING_STOP)(VOID *)(MockCodeRegion + 64); MockNvBind.DriverBindingHandle = MOCK_NV_AGENT; MockNvBind.ImageHandle = MOCK_NV_AGENT; MockNvBind.Version = 0x60012;
  MockGfxBind.Stop = (EFI_DRIVER_BINDING_STOP)(VOID *)(MockCodeRegion + 128); MockGfxBind.DriverBindingHandle = MOCK_GFX_AGENT; MockGfxBind.ImageHandle = MOCK_GFX_AGENT; MockGfxBind.Version = 0x10;

  MockPfBs.DisconnectController = StubDisconnect;
  MockPfBs.OpenProtocol = StubOpenProto;
  MockPfBs.CloseProtocol = StubCloseProto;
  MockPfBs.RaiseTPL = StubRaiseTpl;
  MockPfBs.RestoreTPL = StubRestoreTpl;
  MockPfBs.ProtocolsPerHandle = StubProtoPerHandle;
  MockPfBs.OpenProtocolInformation = StubOpenInfo;
  MockPfBs.LocateHandleBuffer = StubLocateHandles;
  MockPfBs.HandleProtocol = StubHandleProto;
  MockPfBs.LocateProtocol = StubLocateProtocol;
  MockPfBs.AllocatePool = StubAllocatePool;
  MockPfBs.GetMemoryMap = StubGetMemoryMap;
  MockPfBs.FreePool = StubFreePool;
  MockPfSt.BootServices = &MockPfBs;

  Gu.handle = MOCK_PCI_H; Gu.image = MOCK_SELF; Gu.bs = &MockPfBs; Gu.pci = &MockPciIo;
  Gu.bar_base = 0xA0000000ULL; Gu.profile_verified = TRUE; Gu.prom_checked = TRUE;
}

static void FinishedFirstGpu(void) {
  memset(&Plan, 0, sizeof(Plan));
  memset(&Gu, 0, sizeof(Gu));
  Plan.ready = TRUE; Plan.mutated = TRUE; Plan.stage = 3; Plan.claimed = FALSE;
  Gu.quiesced = TRUE; Gu.flrs = 1; Gu.started = TRUE;
  GuHardwareVerified = TRUE;
}

int main(void) {
  FinishedFirstGpu();
#ifdef GU_HAVE_NEXT_GPU_RESET
  CHECK(GuUnlockPrepareNextGpu());
#endif
  memset(&Gu, 0, sizeof(Gu));
  EFI_STATUS s = GuUnlockPreflight(NULL, NULL, NULL);
  printf("second GPU preflight status=%#llx\n", (unsigned long long)s);
  CHECK(s != EFI_ALREADY_STARTED);

#ifdef GU_HAVE_NEXT_GPU_RESET
  FinishedFirstGpu();
  Plan.stage = 2; Plan.claimed = TRUE; Gu.owned = TRUE;
  CHECK(!GuUnlockPrepareNextGpu());
  CHECK(Plan.mutated);

  memset(&Plan, 0, sizeof(Plan));
  memset(&Gu, 0, sizeof(Gu));
  Plan.ready = TRUE;
  CHECK(GuUnlockPrepareNextGpu());
  CHECK(!Plan.ready);
#endif

  /* Early BDS DXE without ConIn/StdErr (Fast Boot / Gigabyte B760M D2H, refs #24) */
  InitConsolePreflightMocks();
  MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
  CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
  CHECK(Plan.ready == TRUE);
  CHECK(Alive() == EFI_SUCCESS);

  /* Early BDS with completely unpopulated console handles (all NULL) */
  InitConsolePreflightMocks();
  CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
  CHECK(Plan.ready == TRUE);
  CHECK(Alive() == EFI_SUCCESS);

  /* Split ConOut != ConIn != StdErr handles (distinct ConSplitter / Serial handles) */
  InitConsolePreflightMocks();
  MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
  MockPfSt.ConsoleInHandle = MOCK_IN_H; MockPfSt.ConIn = &MockTextIn;
  MockPfSt.StandardErrorHandle = MOCK_ERR_H; MockPfSt.StdErr = &MockTextErr;
  CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
  CHECK(Alive() == EFI_SUCCESS);

  /* Invalid ConIn vtable still rejected explicitly */
  InitConsolePreflightMocks();
  MockTextIn.ReadKeyStroke = NULL;
  MockPfSt.ConsoleInHandle = MOCK_IN_H; MockPfSt.ConIn = &MockTextIn;
  CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_UNSUPPORTED);

  /* ConsoleOutHandle aliasing target physical GOP without ConSplitter defers safely */
  InitConsolePreflightMocks();
  MockPfSt.ConsoleOutHandle = MOCK_GOP_H; MockPfSt.ConOut = &MockTextOut;
  CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_NOT_READY);
  CHECK(Plan.ready == FALSE);

  /* InsydeH2O sibling DXE LoadedImage housing redirected Driver(1)->Stop (refs #36) */
  InitConsolePreflightMocks();
  MockEnableSiblingImage = 1;
  MockGfxBind.Stop = (EFI_DRIVER_BINDING_STOP)(VOID *)(MockSiblingCodeRegion + 64);
  CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
  CHECK(Plan.ready == TRUE && Plan.stop_image[1] == MOCK_SIBLING_H);
  /* TPL_NOTIFY release re-check must verify pinned sibling image without LocateHandleBuffer */
  MockPfBs.LocateHandleBuffer = NULL;
  CHECK(Driver(1) == EFI_SUCCESS);

  /* EfiBootServicesCode memory-map fallback when no LoadedImage owns Stop */
  InitConsolePreflightMocks();
  MockEnableMmap = 1;
  MockGfxBind.Stop = (EFI_DRIVER_BINDING_STOP)(VOID *)(MockSiblingCodeRegion + 128);
  CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
  CHECK(Plan.ready == TRUE && Plan.stop_mem_verified[1] == TRUE);
  /* Mutating Stop after Preflight must still fail TPL_NOTIFY check */
  MockGfxBind.Stop = (EFI_DRIVER_BINDING_STOP)(VOID *)(MockSiblingCodeRegion + 256);
  CHECK(Driver(1) == EFI_UNSUPPORTED);

  /* Negative guard: Stop inside non-code EfiBootServicesData must be rejected */
  InitConsolePreflightMocks();
  MockEnableMmap = 1;
  MockMmapMemType = EfiBootServicesData;
  MockGfxBind.Stop = (EFI_DRIVER_BINDING_STOP)(VOID *)(MockSiblingCodeRegion + 128);
  CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_UNSUPPORTED);
  CHECK(Plan.ready == FALSE);

  /* Negative guard: External/unowned Stop outside any DXE code image must be rejected */
  InitConsolePreflightMocks();
  MockGfxBind.Stop = (EFI_DRIVER_BINDING_STOP)(VOID *)(MockSiblingCodeRegion + 64);
  CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_UNSUPPORTED);
  CHECK(Plan.ready == FALSE);

  /* InsydeH2O stage-1 console detach: ConPlatform ConsoleOutDevice/StdErr tags on Plan.gop (refs #36) */
  {
    EDGE e;
    InitConsolePreflightMocks();
    Plan.pci = MOCK_PCI_H;
    Plan.gop = MOCK_GOP_H;
    Plan.console = MOCK_OUT_H;
    Plan.out_agent = MOCK_OUT_H;
    Plan.gfx_agent = MOCK_GFX_AGENT;
    Plan.nv_agent = MOCK_NV_AGENT;

    e.handle = MOCK_GOP_H; e.controller = MOCK_GOP_H; e.agent = MOCK_SIBLING_H;
    e.attributes = EFI_OPEN_PROTOCOL_BY_DRIVER; e.count = 1;
    e.protocol = ConsoleOutDevGuid;
    CHECK(Removed(&e, 1) == TRUE);

    e.protocol = StdErrDevGuid;
    CHECK(Removed(&e, 1) == TRUE);

    /* Stage 1 must NOT permit removing GOP protocol or NV agent bindings */
    e.agent = MOCK_GFX_AGENT; e.protocol = GopGuid;
    CHECK(Removed(&e, 1) == FALSE && Removed(&e, 2) == TRUE);

    e.handle = MOCK_PCI_H; e.controller = MOCK_PCI_H;
    e.agent = MOCK_NV_AGENT; e.protocol = PciGuid;
    CHECK(Removed(&e, 1) == FALSE && Removed(&e, 2) == FALSE && Removed(&e, 3) == TRUE);

    /* ConPlatform tag on primary console handle itself must stay protected */
    e.handle = MOCK_OUT_H; e.controller = MOCK_OUT_H;
    e.agent = MOCK_SIBLING_H; e.protocol = ConsoleOutDevGuid;
    CHECK(Removed(&e, 1) == FALSE && Removed(&e, 2) == FALSE && Removed(&e, 3) == FALSE);
  }

  /* Post-FLR Vendor-Specific Capability payload clear at offset 0xb8 (refs #36) */
  {
    UINT32 cfg_now[64];
    InitConsolePreflightMocks();
    Gu.flrs = 1;
    Gu.pcie_cap = 0x78;
    Plan.config[0x34 / 4] = 0x78U;
    Plan.config[0x78 / 4] = 0x0002b410U; /* PCIe Cap (0x10), next=0xb4 */
    Plan.config[0x80 / 4] = 0x00092930U; /* DevSta bits 0x90000 set pre-FLR */
    Plan.config[0xb4 / 4] = 0x00140009U; /* Vendor Cap (0x09), next=0x00, len=0x14 (0xb4..0xc7) */
    Plan.config[0xb8 / 4] = 0x06100001U; /* Vendor payload dword reset to 0 on FLR */
    memcpy(cfg_now, Plan.config, sizeof(cfg_now));
    cfg_now[0x80 / 4] = 0x00002930U;
    cfg_now[0xb8 / 4] = 0U;
    CHECK(ConfigStable(cfg_now) == TRUE);

    /* Setting bits inside vendor payload must stay refused */
    cfg_now[0xb8 / 4] = 0x06100003U;
    CHECK(ConfigStable(cfg_now) == FALSE);

    /* Mutating capability header dword at 0xb4 must stay refused */
    memcpy(cfg_now, Plan.config, sizeof(cfg_now));
    cfg_now[0xb4 / 4] = 0x00140000U;
    CHECK(ConfigStable(cfg_now) == FALSE);

    /* Clearing 0xc8 (outside len=0x14) or without FLR must stay refused */
    memcpy(cfg_now, Plan.config, sizeof(cfg_now));
    Plan.config[0xc8 / 4] = 0x1U;
    cfg_now[0xc8 / 4] = 0U;
    CHECK(ConfigStable(cfg_now) == FALSE);

    Plan.config[0xc8 / 4] = 0U;
    memcpy(cfg_now, Plan.config, sizeof(cfg_now));
    cfg_now[0xb8 / 4] = 0U;
    Gu.flrs = 0;
    CHECK(ConfigStable(cfg_now) == FALSE);

    /* Setting new bit in DevSta on FLR, clearing BAR0/VID on FLR, or mutating MSE/status must be refused */
    Gu.flrs = 1;
    memcpy(cfg_now, Plan.config, sizeof(cfg_now));
    cfg_now[0x80 / 4] = Plan.config[0x80 / 4] | 0x1U;
    CHECK(ConfigStable(cfg_now) == FALSE);

    Plan.config[0x10 / 4] = 0xfb000000U;
    memcpy(cfg_now, Plan.config, sizeof(cfg_now));
    cfg_now[0x10 / 4] = 0U; /* BAR0 wipe even under FLR */
    CHECK(ConfigStable(cfg_now) == FALSE);
    Plan.config[0x10 / 4] = 0U;

    memcpy(cfg_now, Plan.config, sizeof(cfg_now));
    cfg_now[1] = Plan.config[1] ^ 0x2U; /* Memory Space Enable bit flip */
    CHECK(ConfigStable(cfg_now) == FALSE);

    memcpy(cfg_now, Plan.config, sizeof(cfg_now));
    cfg_now[1] = Plan.config[1] ^ 0x4U; /* Bus Master bit only */
    CHECK(ConfigStable(cfg_now) == TRUE);

    /* Truncated/overflowing Vendor Cap len (ptr=0xf4, len=0x20 > 256-0xf4) must be refused */
    InitConsolePreflightMocks();
    Gu.flrs = 1;
    Plan.config[0x34 / 4] = 0xf4U;
    Plan.config[0xf4 / 4] = 0x00200009U;
    Plan.config[0xf8 / 4] = 0x12345678U;
    memcpy(cfg_now, Plan.config, sizeof(cfg_now));
    cfg_now[0xf8 / 4] = 0U;
    CHECK(ConfigStable(cfg_now) == FALSE);
  }

  /* Hardware PCI decode vs PciIo attribute sync (Dell G15 5530 discrete & Optimus, refs #42) */
  {
    /* 1. Discrete GOP mode: cmd=0x7 (decode=0x700), PciIo attrs=0x300 (BUS_MASTER untracked),
     *    Stage 3 DisconnectController clears IO|MEM (cmd drops to 0x4). Preflight stays read-only,
     *    ClaimRestore syncs BUS_MASTER + restores IO|MEM -> attrs=0x700 & cmd=0x7. */
    InitConsolePreflightMocks();
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
    MockPfSt.ConsoleInHandle = MOCK_IN_H; MockPfSt.ConIn = &MockTextIn;
    MockPfSt.StandardErrorHandle = MOCK_ERR_H; MockPfSt.StdErr = &MockTextErr;
    MockPciCmd = 0x0007U;
    MockPciAttrs = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY;
    MockDisconnectClearCmdMask = 0x0003U;
    MockDisconnectClearAttrMask = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
    CHECK(Plan.sync_attrs == EFI_PCI_IO_ATTRIBUTE_BUS_MASTER);
    CHECK(MockPciAttrs == (EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY));
    CHECK(GuUnlockRelease() == EFI_SUCCESS);
    CHECK(Plan.attributes == (EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER));
    CHECK(MockPciCmd == 0x0007U);
    CHECK(GuUnlockReleased() == TRUE);

    /* 2. Discrete GOP mode where DisconnectController clears all 3 bits (cmd drops to 0x0). */
    InitConsolePreflightMocks();
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
    MockPciCmd = 0x0007U;
    MockPciAttrs = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY;
    MockDisconnectClearCmdMask = 0x0007U;
    MockDisconnectClearAttrMask = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
    CHECK(GuUnlockRelease() == EFI_SUCCESS);
    CHECK(Plan.attributes == (EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER));
    CHECK(MockPciCmd == 0x0007U);

    /* 3. Hybrid Graphics / Optimus headless mode: cmd=0x7 (decode=0x700), PciIo attrs=0. */
    InitConsolePreflightMocks();
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
    MockHeadless = 1;
    MockPciCmd = 0x0007U;
    MockPciAttrs = 0ULL;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
    CHECK(Plan.headless == TRUE);
    CHECK(Plan.sync_attrs == (EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER));
    CHECK(MockPciAttrs == 0ULL);
    CHECK(GuUnlockRelease() == EFI_SUCCESS);
    CHECK(Plan.attributes == (EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER));
    CHECK(GuUnlockReleased() == TRUE);

    /* 4. Optimus headless where Supported omits IO (only MEMORY | BUS_MASTER supported). */
    InitConsolePreflightMocks();
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
    MockHeadless = 1;
    MockPciCmd = 0x0007U;
    MockPciAttrs = 0ULL;
    MockPciSupported = EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
    CHECK(Plan.sync_attrs == (EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER));
    CHECK(GuUnlockRelease() == EFI_SUCCESS);
    CHECK(Plan.attributes == (EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER));

    /* Issues #176 and #177: the firmware marks the second card as built in (0x2000). The values are from that log. */
    for (int rom = 0; rom < 2; rom++) for (int kept = 0; kept < 2; kept++) for (int bm = 0; bm < 2; bm++) {
      const UINT64 info = EFI_PCI_IO_ATTRIBUTE_EMBEDDED_DEVICE | (rom ? EFI_PCI_IO_ATTRIBUTE_EMBEDDED_ROM : 0ULL);
      const UINT64 on = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY | (bm ? EFI_PCI_IO_ATTRIBUTE_BUS_MASTER : 0ULL);
      InitConsolePreflightMocks();
      MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
      MockPciCmd = bm ? 0x0007U : 0x0003U;
      MockPciAttrs = info | on;
      MockDisconnectClearCmdMask = kept ? 0U : 0x0003U;
      MockDisconnectClearAttrMask = kept ? 0ULL : EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY;
      CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
      CHECK(GuUnlockRelease() == EFI_SUCCESS);
      CHECK(MockPciAttrs == (info | on) && Plan.attributes == on);
      CHECK(GuUnlockReleased() == TRUE);
      /* A bit that switches something on is still refused. */
      MockPciAttrs |= EFI_PCI_IO_ATTRIBUTE_VGA_IO;
      CHECK(GuUnlockReleased() == FALSE);
    }

    /* 5. Negative boundaries: hardware missing MEMORY, attrs exceeding cmd, or missing Supported bit must still fail. */
    InitConsolePreflightMocks();
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
    MockPciCmd = 0x0005U; /* IO | BM, MEMORY OFF */
    MockPciAttrs = EFI_PCI_IO_ATTRIBUTE_IO;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_NOT_READY);

    InitConsolePreflightMocks();
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
    MockPciCmd = 0x0003U; /* IO | MEM */
    MockPciAttrs = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY | EFI_PCI_IO_ATTRIBUTE_BUS_MASTER;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_NOT_READY);

    InitConsolePreflightMocks();
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
    MockPciCmd = 0x0007U;
    MockPciAttrs = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY;
    MockPciSupported = EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY; /* BUS_MASTER unsupported */
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_NOT_READY);
  }

  /* Two cards, the one with the monitor first (issue #49) */
  {
    GU_DISCOVERED_DEVICE d[3];
#define ORDER(a, b, c) do { memset(d, 0, sizeof(d)); d[0].handle = (a); d[1].handle = (b); d[2].handle = (c); } while (0)
    /* The monitor is on the first, the second and the third discovered card. */
    InitConsolePreflightMocks();
    ORDER(MOCK_PCI_H, MOCK_PCI2_H, MOCK_PCI3_H);
    GuDisplayGpuFirst(&MockPfSt, d, 3);
    CHECK(d[0].handle == MOCK_PCI_H && d[1].handle == MOCK_PCI2_H && d[2].handle == MOCK_PCI3_H);
    ORDER(MOCK_PCI2_H, MOCK_PCI_H, MOCK_PCI3_H);
    GuDisplayGpuFirst(&MockPfSt, d, 3);
    CHECK(d[0].handle == MOCK_PCI_H && d[1].handle == MOCK_PCI2_H && d[2].handle == MOCK_PCI3_H);
    ORDER(MOCK_PCI2_H, MOCK_PCI3_H, MOCK_PCI_H);
    GuDisplayGpuFirst(&MockPfSt, d, 3);
    CHECK(d[0].handle == MOCK_PCI_H && d[1].handle == MOCK_PCI2_H && d[2].handle == MOCK_PCI3_H);
    CHECK(Plan.table == NULL);
    /* The monitor is on another adapter (iGPU), or there is no GOP at all: nothing moves. */
    MockHeadless = 1;
    ORDER(MOCK_PCI_H, MOCK_PCI3_H, NULL);
    GuDisplayGpuFirst(&MockPfSt, d, 2);
    CHECK(d[0].handle == MOCK_PCI_H && d[1].handle == MOCK_PCI3_H);
    MockNoGop = 1;
    GuDisplayGpuFirst(&MockPfSt, d, 2);
    CHECK(d[0].handle == MOCK_PCI_H && d[1].handle == MOCK_PCI3_H);
    MockNoGop = 0; MockHeadless = 0;

    /* Two monitors: the GPU that shows the console wins, not the one that is found first. */
    MockSecondGop = 1; /* MOCK_GOP2_H belongs to MOCK_PCI2_H and is listed first */
    ORDER(MOCK_PCI2_H, MOCK_PCI_H, NULL);
    GuDisplayGpuFirst(&MockPfSt, d, 2);
    CHECK(d[0].handle == MOCK_PCI2_H); /* no console known: the first picture */
    MockPfSt.ConsoleOutHandle = MOCK_GOP_H;
    GuDisplayGpuFirst(&MockPfSt, d, 2);
    CHECK(d[0].handle == MOCK_PCI_H && d[1].handle == MOCK_PCI2_H);
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockConsoleTag = MOCK_GOP2_H;
    GuDisplayGpuFirst(&MockPfSt, d, 2);
    CHECK(d[0].handle == MOCK_PCI2_H && d[1].handle == MOCK_PCI_H);
    MockSecondGop = 0; MockConsoleTag = NULL;
#undef ORDER

    /* Without a released display card, a card without any GOP is still refused. */
    InitConsolePreflightMocks();
    DisplayReleased = FALSE; MockNoGop = 1; MockHeadless = 1; MockHeadlessManaged = 1;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_NOT_FOUND);
    CHECK(Plan.ready == FALSE);

    /* A finished headless card does not count as released display, the display card does. */
    FinishedFirstGpu(); Plan.headless = TRUE;
    CHECK(GuUnlockPrepareNextGpu() && !DisplayReleased);
    memset(&Plan, 0, sizeof(Plan)); memset(&Gu, 0, sizeof(Gu)); /* refused before any change */
    CHECK(GuUnlockPrepareNextGpu() && !DisplayReleased);
    FinishedFirstGpu();
    CHECK(GuUnlockPrepareNextGpu() && DisplayReleased);

    /* Then the next card passes as headless and its driver is detached normally. */
    InitConsolePreflightMocks();
    MockNoGop = 1; MockHeadless = 1; MockHeadlessManaged = 1;
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS);
    CHECK(Plan.headless && Plan.nv_agent == MOCK_NV_AGENT && !Plan.gop);
    CHECK(GuUnlockRelease() == EFI_SUCCESS);
    CHECK(MockStage3Detached && !MockStage2Detached && GuUnlockReleased());

    /* The same if only the virtual console GOP without a framebuffer is left. */
    InitConsolePreflightMocks();
    MockHeadless = 1; MockHeadlessManaged = 1;
    MockGopMode.FrameBufferBase = 0; MockGopMode.FrameBufferSize = 0;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS && Plan.headless);
    CHECK(GuUnlockRelease() == EFI_SUCCESS);

    /* A second card with its own monitor stays a display card, and losing its GOP stops it. */
    InitConsolePreflightMocks();
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) == EFI_SUCCESS && !Plan.headless && Plan.gop == MOCK_GOP_H);
    MockNoGop = 1;
    CHECK(GuUnlockRelease() != EFI_SUCCESS && !Plan.mutated);

    /* Its own GOP without a framebuffer does not make it headless either. */
    InitConsolePreflightMocks();
    MockGopMode.FrameBufferBase = 0; MockGopMode.FrameBufferSize = 0;
    CHECK(GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H) != EFI_SUCCESS && !Plan.headless);

    /* The order for a new run starts without the state of the last one. */
    CsmCardCount = 0;
    RememberCsmCard(MOCK_PCI2_H);
    CHECK(GuUnlockIsCsmVideo(MOCK_PCI2_H) && !GuUnlockIsCsmVideo(MOCK_PCI_H) && GuUnlockIsCsmVideo(NULL));
    CHECK(GuUnlockPrepareNextGpu() && GuUnlockIsCsmVideo(MOCK_PCI2_H)); /* survives the next GPU */
    memset(d, 0, sizeof(d)); d[0].handle = MOCK_PCI_H;
    GuDisplayGpuFirst(&MockPfSt, d, 1);
    CHECK(!DisplayReleased && !GuUnlockIsCsmVideo(NULL));
  }

  /* A PC without any monitor (issues #63 and #160) */
  {
#define NO_SCREEN() do { InitConsolePreflightMocks(); MockNoGop = 1; MockHeadless = 1; MockHeadlessManaged = 1; \
    MockNvLoaded.ImageSize = 162496; MockNvBind.Version = 0x70011; /* the real driver of the card */ \
    MockPfSt.ConsoleOutHandle = MOCK_OUT_H; MockPfSt.ConOut = &MockTextOut; } while (0)
#define PREFLIGHT() GuUnlockPreflight(&MockPfSt, MOCK_SELF, MOCK_PCI_H)
#define REFUSED() (PREFLIGHT() != EFI_SUCCESS && !Plan.ready && !Plan.mutated && !MockStage3Detached)
    DisplayReleased = FALSE;

    /* The early attempt still waits, because a screen can come up later. */
    GuUnlockAllowNoScreen(FALSE);
    NO_SCREEN();
    CHECK(PREFLIGHT() == EFI_NOT_FOUND && !Plan.ready && !Plan.mutated);

    /* The last attempt takes the card as it takes every card without a picture: only its own driver is detached. */
    GuUnlockAllowNoScreen(TRUE);
    NO_SCREEN();
    CHECK(PREFLIGHT() == EFI_SUCCESS);
    CHECK(Plan.headless && Plan.no_screen && !Plan.gop && Plan.nv_agent == MOCK_NV_AGENT);
    CHECK(GuUnlockRelease() == EFI_SUCCESS);
    CHECK(MockStage3Detached && !MockStage2Detached && GuUnlockReleased());

    /* The console of the firmware may have a GOP of its own that shows nothing. */
    NO_SCREEN();
    MockNoGop = 0; MockGopMode.FrameBufferBase = 0; MockGopMode.FrameBufferSize = 0;
    CHECK(PREFLIGHT() == EFI_SUCCESS && Plan.headless && Plan.no_screen);
    CHECK(GuUnlockRelease() == EFI_SUCCESS);

    /* No driver on the card at all: nothing to detach. */
    NO_SCREEN();
    MockHeadlessManaged = 0;
    CHECK(PREFLIGHT() == EFI_SUCCESS && Plan.no_screen && !Plan.nv_agent);
    CHECK(GuUnlockRelease() == EFI_SUCCESS && !MockStage3Detached);

    /* The old BIOS mode can show a picture without any GOP. Present or unknown: stop. */
    NO_SCREEN(); MockLegacyStatus = EFI_SUCCESS; CHECK(REFUSED());
    NO_SCREEN(); MockLegacyStatus = EFI_DEVICE_ERROR; CHECK(REFUSED());
    NO_SCREEN(); MockPfBs.LocateProtocol = NULL; CHECK(REFUSED());

    /* The card answers to the old VGA addresses, or does not say so: stop. */
    {
      static const UINT64 vga[] = {
        EFI_PCI_IO_ATTRIBUTE_VGA_MEMORY, EFI_PCI_IO_ATTRIBUTE_VGA_IO, EFI_PCI_IO_ATTRIBUTE_VGA_IO_16,
        EFI_PCI_IO_ATTRIBUTE_VGA_PALETTE_IO, EFI_PCI_IO_ATTRIBUTE_VGA_PALETTE_IO_16 };
      for (UINTN i = 0; i < sizeof(vga) / sizeof(vga[0]); i++) {
        NO_SCREEN(); MockPciAttrs |= vga[i]; CHECK(REFUSED());
      }
    }
    NO_SCREEN(); MockAttrReadFails = 1; CHECK(REFUSED());

    /* A small video driver can belong to the old BIOS mode: stop. */
    NO_SCREEN(); MockNvLoaded.ImageSize = 8128; CHECK(REFUSED());
    NO_SCREEN(); MockNvBind.Version = 0x24; CHECK(REFUSED());

    /* The card has an output of its own that is only not ready: stop. */
    InitConsolePreflightMocks();
    MockGopMode.FrameBufferBase = 0; MockGopMode.FrameBufferSize = 0;
    CHECK(REFUSED() && !Plan.headless);

    /* The monitor comes up between the check and the unlock: stop before any change. */
    NO_SCREEN();
    CHECK(PREFLIGHT() == EFI_SUCCESS && Plan.no_screen);
    MockNoGop = 0; MockHeadless = 0;
    CHECK(GuUnlockRelease() != EFI_SUCCESS && !Plan.mutated && !MockStage3Detached);

    /* A card with a monitor is released as before, and losing its GOP still stops it. */
    InitConsolePreflightMocks();
    CHECK(PREFLIGHT() == EFI_SUCCESS && !Plan.headless && !Plan.no_screen && Plan.gop == MOCK_GOP_H);
    MockNoGop = 1;
    CHECK(GuUnlockRelease() != EFI_SUCCESS && !Plan.mutated);

    /* A monitor on another adapter needs no exception. */
    InitConsolePreflightMocks();
    MockHeadless = 1; MockHeadlessManaged = 1; MockLegacyStatus = EFI_SUCCESS;
    CHECK(PREFLIGHT() == EFI_SUCCESS && Plan.headless && !Plan.no_screen);

    /* Two cards and no monitor: the second one is asked again, no display card was released. */
    FinishedFirstGpu(); Plan.headless = TRUE; Plan.no_screen = TRUE;
    CHECK(GuUnlockPrepareNextGpu() && !DisplayReleased);
    NO_SCREEN(); CHECK(PREFLIGHT() == EFI_SUCCESS && Plan.no_screen);
    NO_SCREEN(); MockLegacyStatus = EFI_SUCCESS; CHECK(REFUSED());

    GuUnlockAllowNoScreen(FALSE);
    NO_SCREEN();
    CHECK(PREFLIGHT() == EFI_NOT_FOUND);
#undef REFUSED
#undef PREFLIGHT
#undef NO_SCREEN
  }

  /* PCIe DEVSTA non-fatal latch tolerance (issue #49) */
  {
    UINT32 cfg[64];
    UINT64 mask = 0;
    memset(&Plan, 0, sizeof(Plan));
    memset(&Gu, 0, sizeof(Gu));
    Plan.config[1] = 0x00100143U;
    Plan.config[0x34 / 4] = 0x78U;
    Plan.config[0x78 / 4] = 0x00020010U; /* PCIe Cap ID 0x10, next=0 */
    Plan.config[0x80 / 4] = 0x00192916U; /* DEVCTL=0x2916, DEVSTA=0x0019 */
    CHECK(FindPcieCapInConfig(Plan.config) == 0x78U);

    memcpy(cfg, Plan.config, sizeof(cfg));
    cfg[1] = 0x00100140U; /* IO/MEM cleared by Stop(), BME still 0 */
    cfg[0x80 / 4] = 0x001b2916U; /* DEVSTA.NFED (0x00020000) latched */
    CHECK(DecodeMask(cfg, &mask) && mask == (EFI_PCI_IO_ATTRIBUTE_IO | EFI_PCI_IO_ATTRIBUTE_MEMORY));
    cfg[1] = 0x00100143U;
    CHECK(ConfigStable(cfg));

    /* Fatal Error (0x00040000) must still be refused */
    memcpy(cfg, Plan.config, sizeof(cfg));
    cfg[0x80 / 4] = 0x001d2916U;
    CHECK(!DecodeMask(cfg, &mask) && !ConfigStable(cfg));

    /* Transactions Pending (0x00200000) must still be refused */
    memcpy(cfg, Plan.config, sizeof(cfg));
    cfg[0x80 / 4] = 0x00392916U;
    CHECK(!DecodeMask(cfg, &mask) && !ConfigStable(cfg));

    /* DEVCTL (low 16 bits) must still be refused */
    memcpy(cfg, Plan.config, sizeof(cfg));
    cfg[0x80 / 4] = 0x00192917U;
    CHECK(!DecodeMask(cfg, &mask) && !ConfigStable(cfg));

    /* Adjacent DWORD (c[33]) must still be refused */
    memcpy(cfg, Plan.config, sizeof(cfg));
    cfg[0x84 / 4] = 1U;
    CHECK(!DecodeMask(cfg, &mask) && !ConfigStable(cfg));

    /* Missing PCIe Cap 0x10 must refuse offset 0x80 */
    Plan.config[0x34 / 4] = 0U;
    memcpy(cfg, Plan.config, sizeof(cfg));
    cfg[0x80 / 4] = 0x001b2916U;
    CHECK(!DecodeMask(cfg, &mask) && !ConfigStable(cfg));
  }

  if (failures) { printf("test_multi_gpu_second_preflight: %d failure(s)\n", failures); return 1; }
  printf("test_multi_gpu_second_preflight: PASS\n");
  return 0;
}
