/* SPDX-License-Identifier: GPL-2.0-only */
/* MSVC host test for src/dxe_main.c: verifies early-BDS Plan C deferral to
 * ReadyToBoot, fallback ReadyToBoot activation, and no-S3 guard.
 * Run with tests/Run-MsvcHostTests.ps1. */
#include "../src/dxe_main.c"

int printf(const char *, ...);

GU_PLATFORM Gu;
static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

/* ---- Test state & stubs ---- */
static EFI_STATUS mock_discover_status = EFI_SUCCESS;
static UINTN mock_discover_count = 1;
static EFI_STATUS mock_unlock_status = EFI_SUCCESS;
static BOOLEAN mock_s3_armed = TRUE;
static UINTN ebs_hook_calls = 0;
static UINTN refresh_calls = 0;
static UINTN shadow_apply_calls = 0;
static UINTN restore_calls = 0;
static UINT32 mock_shadow_apply_ret = 2;
static UINTN close_event_calls = 0;
static UINTN create_ex_calls = 0;
static UINTN create_legacy_calls = 0;
static UINTN orig_start_image_calls = 0;
static UINTN crc_calls = 0;
static UINTN append_log_calls = 0;
static UINTN clear_safeguard_calls = 0;
static BOOLEAN mock_safeguard_present = FALSE;
static BOOLEAN mock_disable_present = FALSE;
static BOOLEAN mock_esc_pressed = FALSE;
static UINTN mock_esc_calls = 0;
static UINTN mock_esc_on_call = 0;
static BOOLEAN mock_setup_key_pressed = FALSE;
static BOOLEAN mock_boot_to_fw_ui = FALSE;
static UINTN init_key_notify_calls = 0;
static UINTN cleanup_key_notify_calls = 0;
static VOID (*last_setup_key_cb)(VOID) = NULL;
static UINT32 mock_pending_count = 0;
static UINTN inc_pending_calls = 0;
static UINTN clear_pending_calls = 0;
static EFI_STATUS mock_safeguard_write = EFI_SUCCESS;
static EFI_STATUS mock_boot_open = EFI_SUCCESS;
static UINTN phase_calls;
static UINT32 last_phase;
static UINT64 last_phase_status;
static UINTN unlock_calls = 0;
static UINTN free_assets_calls = 0;
static UINTN disable_driver_calls = 0;
static EFI_STATUS mock_create_ex_status = EFI_SUCCESS;
static EFI_EVENT_NOTIFY last_callback = NULL;
static VOID *last_context = NULL;
static EFI_EVENT next_event_handle = (EFI_EVENT)(UINTN)0x1001;
static VOID *const REAL_RSDP_PTR = (VOID *)(UINTN)0xDC8C1014ULL;
static VOID *const SHADOW_RSDP_PTR = (VOID *)(UINTN)0xDC637000ULL;
static EFI_CONFIGURATION_TABLE MockConfigTable[1];
static EFI_LOADED_IMAGE_PROTOCOL MockLoadedDriver;
static EFI_LOADED_IMAGE_PROTOCOL MockLoadedLoader;
static EFI_LOADED_IMAGE_PROTOCOL MockLoadedNestedLoader;
static EFI_STATUS (*on_orig_start_image)(EFI_HANDLE ImageHandle) = NULL;
static EFI_BOOT_SERVICES MockBs;
static EFI_RUNTIME_SERVICES MockRs;
static EFI_SYSTEM_TABLE MockSt;

static EFI_STATUS EFIAPI CaptureDxePhase(CHAR16 *name, EFI_GUID *guid, UINT32 attrs, UINTN bytes, VOID *data) {
  const UINT32 *values = data;
  (VOID)name;
  (VOID)guid;
  CHECK(attrs == (EFI_VARIABLE_BOOTSERVICE_ACCESS | EFI_VARIABLE_RUNTIME_ACCESS));
  CHECK(bytes == 16 && values[0] == 1);
  last_phase = values[1];
  memcpy(&last_phase_status, values + 2, sizeof(last_phase_status));
  phase_calls++;
  return EFI_SUCCESS;
}

VOID GuLog(const char *format, ...) { (void)format; }
VOID GuBootSay(const CHAR16 *text) { (void)text; }
EFI_STATUS GuBootOpen(EFI_HANDLE image, EFI_SYSTEM_TABLE *t) {
  (void)image; (void)t;
  if (mock_boot_open != EFI_SUCCESS) CHECK(phase_calls == 1 && last_phase == 1);
  return mock_boot_open;
}
EFI_STATUS GuBootSyncLog(VOID) { return EFI_SUCCESS; }
EFI_STATUS GuBootClose(VOID) { return EFI_SUCCESS; }
VOID GuBootHalt(VOID) {}
VOID GuBootAppendLog(const char *Format, ...) { (void)Format; append_log_calls++; }
BOOLEAN GuCheckSafeguardFlag(VOID) { return mock_safeguard_present; }
EFI_STATUS GuSetSafeguardFlag(VOID) { return mock_safeguard_write; }
EFI_STATUS GuClearSafeguardFlag(VOID) {
  mock_safeguard_present = FALSE;
  clear_safeguard_calls++;
  return EFI_SUCCESS;
}
BOOLEAN GuCheckDisableFlag(VOID) { return mock_disable_present; }
VOID GuInitDxeKeyNotifies(EFI_SYSTEM_TABLE *t, VOID (*on_setup_key)(VOID)) {
  (void)t;
  init_key_notify_calls++;
  last_setup_key_cb = on_setup_key;
}
VOID GuCleanupDxeKeyNotifies(VOID) { cleanup_key_notify_calls++; }
BOOLEAN GuCheckEscPressed(EFI_SYSTEM_TABLE *t) {
  (void)t;
  mock_esc_calls++;
  return mock_esc_pressed || (mock_esc_on_call != 0 && mock_esc_calls == mock_esc_on_call);
}
BOOLEAN GuCheckSetupKeyPressed(VOID) { return mock_setup_key_pressed; }
BOOLEAN GuCheckBootToFwUi(EFI_SYSTEM_TABLE *t) { (void)t; return mock_boot_to_fw_ui; }
UINT32 GuPeekDxePendingCount(VOID) { return mock_pending_count; }
EFI_STATUS GuIncrementDxePendingCount(VOID) {
  mock_pending_count++;
  inc_pending_calls++;
  return EFI_SUCCESS;
}
EFI_STATUS GuClearDxePendingCount(VOID) {
  mock_pending_count = 0;
  clear_pending_calls++;
  return EFI_SUCCESS;
}
EFI_STATUS GuBootLoadAssets(VOID) { return EFI_SUCCESS; }
VOID GuBootFreeAssets(VOID) { free_assets_calls++; }
EFI_STATUS GuPrepare(VOID) { return EFI_SUCCESS; }
BOOLEAN GuUnlockMutated(VOID) { return FALSE; }
EFI_STATUS GuClearMaster(VOID) { return EFI_SUCCESS; }
VOID GuReleaseStagedVbiosEfiImage(VOID) {}
EFI_STATUS GuDisableDriverOption(EFI_SYSTEM_TABLE *t) { (void)t; disable_driver_calls++; return EFI_SUCCESS; }

EFI_STATUS GuDiscoverAllGpus(EFI_HANDLE image, EFI_SYSTEM_TABLE *table,
                             GU_DISCOVERED_DEVICE *devices, UINTN max_devices,
                             UINTN *out_count) {
  (void)image; (void)table;
  if (mock_discover_status != EFI_SUCCESS) { *out_count = 0; return mock_discover_status; }
  UINTN n = mock_discover_count <= max_devices ? mock_discover_count : max_devices;
  for (UINTN i = 0; i < n; i++) {
    memset(&devices[i], 0, sizeof(devices[i]));
    devices[i].handle = (EFI_HANDLE)(UINTN)(0x200 + i);
    devices[i].device_id = 0x2684;
  }
  *out_count = n;
  return EFI_SUCCESS;
}

VOID GuBindDevice(EFI_BOOT_SERVICES *bs, EFI_HANDLE image, const GU_DISCOVERED_DEVICE *dev) {
  (void)bs; (void)image; (void)dev;
}

VOID GuLogInventory(const char *prefix, const GU_DISCOVERED_DEVICE *devices, UINTN count) {
  (void)prefix; (void)devices; (void)count;
}

EFI_STATUS GuUnlockAllGpus(EFI_SYSTEM_TABLE *t, EFI_HANDLE image,
                           const GU_DISCOVERED_DEVICE *devices, UINTN count,
                           UINT32 options, const char *log_prefix,
                           const char **stage, UINTN *unlocked, UINTN *failed) {
  (void)t; (void)image; (void)devices; (void)log_prefix;
  unlock_calls++;
  if (mock_unlock_status != EFI_SUCCESS) {
    *stage = "mock-fail"; *unlocked = 0; *failed = 0;
    return mock_unlock_status;
  }
  Gu.s3_registered = ((options & GU_UNLOCK_REGISTER_S3) != 0) && mock_s3_armed;
  *unlocked = count;
  *failed = 0;
  return EFI_SUCCESS;
}

/* The last discovered GPU has the monitor. */
static EFI_HANDLE reconnected[4];
static UINTN reconnect_calls, fallback_calls;
VOID GuDisplayGpuFirst(EFI_SYSTEM_TABLE *t, GU_DISCOVERED_DEVICE *devices, UINTN count) {
  (void)t;
  GU_DISCOVERED_DEVICE last = devices[count - 1];
  for (UINTN i = count - 1; i > 0; i--) devices[i] = devices[i - 1];
  devices[0] = last;
}
EFI_STATUS GuReconnectDisplayAfterUnlock(EFI_SYSTEM_TABLE *t, EFI_HANDLE image,
                                         EFI_HANDLE pci_handle, BOOLEAN allow_fallback_gop) {
  (void)t; (void)image;
  reconnected[reconnect_calls++ % 4U] = pci_handle;
  if (allow_fallback_gop) fallback_calls++;
  return EFI_SUCCESS;
}

EFI_STATUS GuAcpiRefreshShadowChain(OUT GU_ACPI_SHADOW_REFRESH_INFO *RefreshInfo OPTIONAL) {
  refresh_calls++;
  if (RefreshInfo) {
    memset(RefreshInfo, 0, sizeof(*RefreshInfo));
    RefreshInfo->real_xsdt_checksum = 0x13;
    RefreshInfo->real_fadt_checksum = 0x7A;
    RefreshInfo->shadow_xsdt_checksum = 0xCA;
    RefreshInfo->shadow_fadt_checksum = 0xE0;
    RefreshInfo->real_xsdt_length = 128;
    RefreshInfo->real_fadt_length = 276;
  }
  return EFI_SUCCESS;
}

EFI_STATUS GuAcpiInstallEbsHook(IN EFI_SYSTEM_TABLE *SystemTable) {
  (void)SystemTable;
  ebs_hook_calls++;
  return EFI_SUCCESS;
}

UINT32 GuAcpiApplyShadowConfigTable(VOID) {
  shadow_apply_calls++;
  MockConfigTable[0].VendorTable = SHADOW_RSDP_PTR;
  return mock_shadow_apply_ret;
}

UINT32 GuAcpiRestoreConfigTable(VOID) {
  restore_calls++;
  MockConfigTable[0].VendorTable = REAL_RSDP_PTR;
  return 1;
}

static EFI_STATUS EFIAPI MockCreateEventEx(UINT32 Type, EFI_TPL NotifyTpl,
                                           EFI_EVENT_NOTIFY NotifyFunction,
                                           CONST VOID *NotifyContext,
                                           CONST EFI_GUID *EventGroup,
                                           EFI_EVENT *Event) {
  (void)Type; (void)NotifyTpl; (void)EventGroup;
  create_ex_calls++;
  last_callback = NotifyFunction;
  last_context = (VOID *)NotifyContext;
  if (mock_create_ex_status != EFI_SUCCESS) {
    *Event = NULL;
    return mock_create_ex_status;
  }
  *Event = next_event_handle;
  next_event_handle = (EFI_EVENT)((UINTN)next_event_handle + 1);
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockCreateEvent(UINT32 Type, EFI_TPL NotifyTpl,
                                         EFI_EVENT_NOTIFY NotifyFunction,
                                         VOID *NotifyContext,
                                         EFI_EVENT *Event) {
  (void)Type; (void)NotifyTpl;
  create_legacy_calls++;
  last_callback = NotifyFunction;
  last_context = NotifyContext;
  *Event = next_event_handle;
  next_event_handle = (EFI_EVENT)((UINTN)next_event_handle + 1);
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockCloseEvent(EFI_EVENT Event) {
  (void)Event;
  close_event_calls++;
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockCalculateCrc32(VOID *Data, UINTN DataSize, UINT32 *Crc32) {
  (void)Data; (void)DataSize;
  crc_calls++;
  if (Crc32) *Crc32 = 0x12345678U;
  return EFI_SUCCESS;
}

static EFI_HANDLE const DRV_IMG = (EFI_HANDLE)(UINTN)0x3001;
static EFI_HANDLE const LOADER_IMG = (EFI_HANDLE)(UINTN)0x3002;
static EFI_HANDLE const WINLOAD_IMG = (EFI_HANDLE)(UINTN)0x3003;

static EFI_STATUS EFIAPI MockHandleProtocol(EFI_HANDLE Handle, EFI_GUID *Protocol, VOID **Interface) {
  static const EFI_GUID loaded_guid = EFI_LOADED_IMAGE_PROTOCOL_GUID;
  if (!Protocol || !Interface || memcmp(Protocol, &loaded_guid, sizeof(EFI_GUID)) != 0) {
    return EFI_UNSUPPORTED;
  }
  if (Handle == DRV_IMG) { *Interface = &MockLoadedDriver; return EFI_SUCCESS; }
  if (Handle == LOADER_IMG) { *Interface = &MockLoadedLoader; return EFI_SUCCESS; }
  if (Handle == WINLOAD_IMG) { *Interface = &MockLoadedNestedLoader; return EFI_SUCCESS; }
  return EFI_NOT_FOUND;
}

static EFI_STATUS EFIAPI MockOrigStartImage(EFI_HANDLE ImageHandle, UINTN *ExitDataSize, CHAR16 **ExitData) {
  (void)ExitDataSize; (void)ExitData;
  orig_start_image_calls++;
  if (on_orig_start_image) {
    return on_orig_start_image(ImageHandle);
  }
  return EFI_SUCCESS;
}

static EFI_STATUS NestWinloadCallback(EFI_HANDLE ImageHandle) {
  if (ImageHandle == LOADER_IMG) {
    CHECK(MockConfigTable[0].VendorTable == SHADOW_RSDP_PTR);
    return MockSt.BootServices->StartImage(WINLOAD_IMG, NULL, NULL);
  }
  if (ImageHandle == WINLOAD_IMG) {
    CHECK(MockConfigTable[0].VendorTable == SHADOW_RSDP_PTR);
    return EFI_SUCCESS;
  }
  return EFI_SUCCESS;
}

static VOID ResetTestState(BOOLEAN use_create_ex) {
  static const EFI_GUID acpi20 = GU_EFI_ACPI_20_TABLE_GUID;
  memset(&Gu, 0, sizeof(Gu));
  memset(&MockBs, 0, sizeof(MockBs));
  memset(&MockRs, 0, sizeof(MockRs));
  memset(&MockSt, 0, sizeof(MockSt));
  memset(&MockLoadedDriver, 0, sizeof(MockLoadedDriver));
  memset(&MockLoadedLoader, 0, sizeof(MockLoadedLoader));
  memset(&MockLoadedNestedLoader, 0, sizeof(MockLoadedNestedLoader));
  MockLoadedDriver.ImageCodeType = EfiBootServicesCode;
  MockLoadedLoader.ImageCodeType = EfiLoaderCode;
  MockLoadedNestedLoader.ImageCodeType = EfiLoaderCode;

  MockConfigTable[0].VendorGuid = acpi20;
  MockConfigTable[0].VendorTable = REAL_RSDP_PTR;

  MockBs.Hdr.HeaderSize = sizeof(MockBs);
  MockBs.CreateEventEx = use_create_ex ? MockCreateEventEx : NULL;
  MockBs.CreateEvent = MockCreateEvent;
  MockBs.CloseEvent = MockCloseEvent;
  MockBs.HandleProtocol = MockHandleProtocol;
  MockBs.StartImage = MockOrigStartImage;
  MockBs.CalculateCrc32 = MockCalculateCrc32;
  MockSt.BootServices = &MockBs;
  MockRs.SetVariable = CaptureDxePhase;
  MockSt.RuntimeServices = &MockRs;
  MockSt.NumberOfTableEntries = 1;
  MockSt.ConfigurationTable = MockConfigTable;

  mDxeImage = NULL;
  mDxeTable = NULL;
  mReadyToBootEvent = NULL;
  mPlanCReadyToBootEvent = NULL;
  mDriverExecuted = FALSE;
  mSafeguardBlocked = FALSE;
  mPlanCActivated = FALSE;
  mReadyToBootFired = FALSE;
  mOrigStartImage = NULL;
  mStartImageHookActive = FALSE;
  mStartImageDepth = 0;
  mStartImageLogCount = 0;
  mBiosSetupRequested = FALSE;
  mPendingWritten = FALSE;
  mHadPendingOnDisk = FALSE;
  mPendingCleared = FALSE;

  mock_discover_status = EFI_SUCCESS;
  mock_discover_count = 1;
  mock_unlock_status = EFI_SUCCESS;
  mock_s3_armed = TRUE;
  mock_create_ex_status = EFI_SUCCESS;
  ebs_hook_calls = 0;
  refresh_calls = 0;
  shadow_apply_calls = 0;
  restore_calls = 0;
  mock_shadow_apply_ret = 2;
  close_event_calls = 0;
  create_ex_calls = 0;
  create_legacy_calls = 0;
  orig_start_image_calls = 0;
  crc_calls = 0;
  append_log_calls = 0;
  clear_safeguard_calls = 0;
  mock_safeguard_present = FALSE;
  mock_disable_present = FALSE;
  mock_esc_pressed = FALSE;
  mock_esc_calls = 0;
  mock_esc_on_call = 0;
  mock_setup_key_pressed = FALSE;
  mock_boot_to_fw_ui = FALSE;
  init_key_notify_calls = 0;
  cleanup_key_notify_calls = 0;
  last_setup_key_cb = NULL;
  mock_pending_count = 0;
  inc_pending_calls = 0;
  clear_pending_calls = 0;
  mock_safeguard_write = EFI_SUCCESS;
  mock_boot_open = EFI_SUCCESS;
  phase_calls = 0;
  last_phase = 0;
  last_phase_status = 0;
  unlock_calls = 0;
  free_assets_calls = 0;
  disable_driver_calls = 0;
  last_callback = NULL;
  last_context = NULL;
  on_orig_start_image = NULL;
}

int main(void) {
  EFI_HANDLE img = (EFI_HANDLE)(UINTN)0x1234;

  /* 1. Early BDS succeeds with Plan C S3 armed -> deferred until ReadyToBoot,
   *    non-loader driver StartImage before ReadyToBoot keeps RealRSDP intact. */
  ResetTestState(TRUE);
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mDriverExecuted == TRUE);
  CHECK(Gu.s3_registered == TRUE);
  CHECK(ebs_hook_calls == 0);
  CHECK(shadow_apply_calls == 0);
  CHECK(create_ex_calls == 1);
  CHECK(mPlanCReadyToBootEvent != NULL);
  CHECK(mStartImageHookActive == TRUE);
  CHECK(MockBs.StartImage == AdaUnlockHookedStartImage);
  CHECK(crc_calls == 1);
  CHECK(last_callback == AdaUnlockOnPlanCReadyToBoot);

  /* Launching another DXE driver before ReadyToBoot must NOT switch to ShadowRSDP */
  CHECK(MockSt.BootServices->StartImage(DRV_IMG, NULL, NULL) == EFI_SUCCESS);
  CHECK(orig_start_image_calls == 1);
  CHECK(shadow_apply_calls == 0);
  CHECK(MockConfigTable[0].VendorTable == REAL_RSDP_PTR);

  /* Signal ReadyToBoot -> activates EBS hook and Shadow ConfigTable once */
  last_callback(mPlanCReadyToBootEvent, last_context);
  CHECK(mPlanCReadyToBootEvent == NULL);
  CHECK(close_event_calls == 1);
  CHECK(mPlanCActivated == TRUE);
  CHECK(mReadyToBootFired == TRUE);
  CHECK(ebs_hook_calls == 1);
  CHECK(shadow_apply_calls == 1);
  CHECK(MockConfigTable[0].VendorTable == SHADOW_RSDP_PTR);

  /* Second ReadyToBoot invocation must be a safe no-op */
  AdaUnlockOnPlanCReadyToBoot(NULL, NULL);
  CHECK(ebs_hook_calls == 1);
  CHECK(shadow_apply_calls == 1);

  /* 2. Early BDS succeeds WITHOUT S3 registered -> neither event nor StartImage hook armed */
  ResetTestState(TRUE);
  mock_s3_armed = FALSE;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mDriverExecuted == TRUE);
  CHECK(create_ex_calls == 0);
  CHECK(mPlanCReadyToBootEvent == NULL);
  CHECK(mStartImageHookActive == FALSE);
  CHECK(MockBs.StartImage == MockOrigStartImage);
  CHECK(ebs_hook_calls == 0);
  CHECK(shadow_apply_calls == 0);

  /* 3. Early BDS sees 0 GPUs, ReadyToBoot fallback discovers GPU, activates Plan C & hooks StartImage */
  ResetTestState(TRUE);
  mock_discover_status = EFI_NOT_FOUND;
  mock_discover_count = 0;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mDriverExecuted == FALSE);
  CHECK(create_ex_calls == 1);
  CHECK(mReadyToBootEvent != NULL);
  CHECK(last_callback == AdaUnlockOnReadyToBoot);
  CHECK(ebs_hook_calls == 0);

  /* Now PCI devices are ready when ReadyToBoot fires */
  mock_discover_status = EFI_SUCCESS;
  mock_discover_count = 1;
  last_callback(mReadyToBootEvent, last_context);
  CHECK(mDriverExecuted == TRUE);
  CHECK(mPlanCActivated == TRUE);
  CHECK(mStartImageHookActive == TRUE);
  CHECK(ebs_hook_calls == 1);
  CHECK(shadow_apply_calls == 1);

  /* 4. Legacy UEFI 1.x fallback (CreateEventEx == NULL uses CreateEvent) */
  ResetTestState(FALSE);
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(create_ex_calls == 0);
  CHECK(create_legacy_calls == 1);
  CHECK(last_callback == AdaUnlockOnPlanCReadyToBoot);
  last_callback(mPlanCReadyToBootEvent, last_context);
  CHECK(ebs_hook_calls == 1);
  CHECK(shadow_apply_calls == 1);

  /* 5. Firmware reverts ConfigurationTable after ReadyToBoot OR ReadyToBoot fails:
   *    StartImage(EfiLoaderCode -> nested EfiLoaderCode) MUST re-apply ShadowRSDP,
   *    keep it active for nested winload, and restore RealRSDP only when depth reaches 0. */
  ResetTestState(TRUE);
  mock_create_ex_status = EFI_UNSUPPORTED;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mReadyToBootFired == FALSE);
  CHECK(MockConfigTable[0].VendorTable == REAL_RSDP_PTR);
  on_orig_start_image = NestWinloadCallback;
  CHECK(MockSt.BootServices->StartImage(LOADER_IMG, NULL, NULL) == EFI_SUCCESS);
  CHECK(orig_start_image_calls == 2); /* LOADER_IMG + WINLOAD_IMG */
  CHECK(refresh_calls == 2);
  CHECK(shadow_apply_calls == 2);
  CHECK(ebs_hook_calls == 2);
  CHECK(restore_calls == 1);
  CHECK(mStartImageDepth == 0);
  CHECK(mPlanCActivated == FALSE);
  CHECK(MockConfigTable[0].VendorTable == REAL_RSDP_PTR);

  /* 6. Early BDS preflight refuses cleanly without mutation (EFI_UNSUPPORTED, refs #24):
   *    ATTEMPT.FLG MUST be cleared before ReadyToBoot retry so the fallback runs cleanly. */
  ResetTestState(TRUE);
  mock_unlock_status = EFI_UNSUPPORTED;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mDriverExecuted == FALSE);
  CHECK(clear_safeguard_calls == 1);
  CHECK(disable_driver_calls == 0);
  CHECK(mReadyToBootEvent != NULL);
  CHECK(last_callback == AdaUnlockOnReadyToBoot);

  mock_unlock_status = EFI_SUCCESS;
  last_callback(mReadyToBootEvent, last_context);
  CHECK(mDriverExecuted == TRUE);
  CHECK(clear_safeguard_calls == 2);
  CHECK(mPlanCActivated == TRUE);
  CHECK(mStartImageHookActive == TRUE);

  ResetTestState(TRUE);
  mock_safeguard_present = TRUE;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mSafeguardBlocked && !mReadyToBootEvent && !mock_safeguard_present);
  AdaUnlockOnReadyToBoot(NULL, NULL);
  CHECK(unlock_calls == 0);

  ResetTestState(TRUE);
  mock_safeguard_write = EFI_VOLUME_FULL;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mSafeguardBlocked && !mReadyToBootEvent && unlock_calls == 0);

  ResetTestState(TRUE);
  mock_boot_open = EFI_NOT_READY;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(phase_calls == 2 && last_phase == 2 && last_phase_status == EFI_NOT_READY);
  CHECK(mReadyToBootEvent != NULL && unlock_calls == 0);

  /* 7. DXE safety escape hatches (refs #45):
   *    a) DISABLE.FLG skips unlock immediately. */
  ResetTestState(TRUE);
  mock_disable_present = TRUE;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mSafeguardBlocked == TRUE && !mReadyToBootEvent && unlock_calls == 0);
  CHECK(disable_driver_calls == 0);

  /*    b) ESC buffered at DXE entry skips unlock once. */
  ResetTestState(TRUE);
  mock_esc_pressed = TRUE;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mSafeguardBlocked == TRUE && !mReadyToBootEvent && unlock_calls == 0);
  CHECK(disable_driver_calls == 0);

  /*    c) Early-BDS S3 boot increments DXE_PEND.CNT; ReadyToBoot clears it. */
  ResetTestState(TRUE);
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(inc_pending_calls == 1 && mock_pending_count == 1 && clear_pending_calls == 0);
  last_callback(mPlanCReadyToBootEvent, last_context);
  CHECK(clear_pending_calls == 1 && mock_pending_count == 0);

  /*    d) StartImage(EfiLoaderCode) also clears DXE_PEND.CNT even if ReadyToBoot never fired. */
  ResetTestState(TRUE);
  mock_create_ex_status = EFI_UNSUPPORTED;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(inc_pending_calls == 1 && mock_pending_count == 1);
  CHECK(MockSt.BootServices->StartImage(LOADER_IMG, NULL, NULL) == EFI_SUCCESS);
  CHECK(clear_pending_calls == 1 && mock_pending_count == 0);

  /*    e) 3 consecutive uncompleted DXE runs auto-disable Driver#### and clear DXE_PEND.CNT. */
  ResetTestState(TRUE);
  mock_pending_count = 3;
  mock_safeguard_present = TRUE;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mSafeguardBlocked == TRUE && !mReadyToBootEvent && unlock_calls == 0);
  CHECK(disable_driver_calls == 1 && clear_pending_calls == 1 && mock_pending_count == 0);
  CHECK(clear_safeguard_calls == 1 && !mock_safeguard_present);
  CHECK(init_key_notify_calls == 1 && cleanup_key_notify_calls == 1);

  /*    f) OsIndications BootToFwUI skips DXE_PEND.CNT increment and prevents auto-disable. */
  ResetTestState(TRUE);
  mock_pending_count = 3;
  mock_boot_to_fw_ui = TRUE;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mDriverExecuted == TRUE && disable_driver_calls == 0);
  CHECK(inc_pending_calls == 0 && mock_pending_count == 0 && clear_pending_calls >= 1);

  /*    g) Setup key pressed during DXE entry skips DXE_PEND.CNT increment. */
  ResetTestState(TRUE);
  mock_pending_count = 2;
  mock_setup_key_pressed = TRUE;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(mDriverExecuted == TRUE && disable_driver_calls == 0);
  CHECK(inc_pending_calls == 0 && mock_pending_count == 0 && clear_pending_calls >= 1);

  /*    h) Setup key pressed AFTER early-BDS unlock returns clears DXE_PEND.CNT once;
   *       ReadyToBoot unregisters key notifies cleanly. */
  ResetTestState(TRUE);
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(inc_pending_calls == 1 && mock_pending_count == 1 && last_setup_key_cb != NULL);
  CHECK(cleanup_key_notify_calls == 0);
  last_setup_key_cb();
  CHECK(clear_pending_calls == 1 && mock_pending_count == 0);
  last_setup_key_cb();
  CHECK(clear_pending_calls == 1);
  last_callback(mPlanCReadyToBootEvent, last_context);
  CHECK(cleanup_key_notify_calls == 1);

  /*    i) No-S3 success cleans up key notifies immediately and frees assets. */
  ResetTestState(TRUE);
  mock_s3_armed = FALSE;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(init_key_notify_calls == 1 && cleanup_key_notify_calls == 1 && free_assets_calls == 1);

  /*    j) ESC bypass at entry returns before loading assets; ESC after loading assets frees them. */
  ResetTestState(TRUE);
  mock_esc_pressed = TRUE;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(unlock_calls == 0 && free_assets_calls == 0);
  ResetTestState(TRUE);
  mock_esc_on_call = 2;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(unlock_calls == 0 && free_assets_calls == 1);

  /* Several GPUs: the one with the monitor is unlocked first and connected last. */
  ResetTestState(TRUE);
  mock_discover_count = 3; reconnect_calls = 0; fallback_calls = 0;
  CHECK(AdaUnlockDriverEntryPoint(img, &MockSt) == EFI_SUCCESS);
  CHECK(reconnect_calls == 3 && fallback_calls == 1);
  CHECK(reconnected[2] == (EFI_HANDLE)(UINTN)0x202 && reconnected[0] == (EFI_HANDLE)(UINTN)0x201);
  mock_discover_count = 1;

  if (failures) {
    printf("test_dxe_main: FAILED (%d failures)\n", failures);
    return 1;
  }
  printf("test_dxe_main: all checks passed\n");
  return 0;
}
