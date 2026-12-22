/* SPDX-License-Identifier: GPL-2.0-only */

#include "port.h"
#include "version.h"
#include "gpu_discovery.h"
#include "profile.h"
#include "unlock_release.h"
#include "boot_io.h"
#include "compat/compat.h"
#include "driver_nvram.h"
#include "multi_gpu.h"

static EFI_STATUS GuRebootSystem(EFI_SYSTEM_TABLE *t, EFI_STATUS s) {
  (VOID) GuBootClose();
  if (t->BootServices->Stall)
    t->BootServices->Stall(3000000);
  if (t->RuntimeServices && t->RuntimeServices->ResetSystem) {
    t->RuntimeServices->ResetSystem(EfiResetWarm, EFI_SUCCESS, 0, NULL);
  }
  return s;
}

/* Common exit for every failed stage. After the GPU was touched it never
 * returns to the firmware: it reconnects the display if that is safe and halts. */
static EFI_STATUS RunFailure(EFI_SYSTEM_TABLE *t, EFI_HANDLE image,
                             const GU_DISCOVERED_DEVICE *gpu, const char *stage,
                             EFI_STATUS s) {
  GuBootUnsilence();

  if (s == EFI_SUCCESS)
    s = EFI_DEVICE_ERROR;

  GuLog("STOP: stage=%s status=%#llx mutated=%u retained=%u fault=%u\n", stage,
        (unsigned long long)s, GuUnlockMutated(), Gu.retained, Gu.fault);

  if (GuUnlockMutated() || Gu.started || Gu.retained) {

    if (Gu.started || Gu.master_attributes_pending)
      (VOID) GuClearMaster();

    (VOID) GuBootSyncLog();

    if (gpu && gpu->handle && !Gu.retained) {
      if (!GuUnlockIsCsmVideo() || Gu.flrs == 1) {
        (VOID) GuReconnectDisplayAfterUnlock(t, image, gpu->handle, FALSE);
      }
    }

    GuReleaseStagedVbiosEfiImage();

    (VOID) GuBootClose();
    GuBootHalt();
    return EFI_ABORTED;
  }

  GuReleaseStagedVbiosEfiImage();
  (VOID) GuClearSafeguardFlag();

  GuBootSay(GuBootUiStr(GU_STR_FAIL_HDR));
  GuBootSay(GuBootGetLogPath());
  GuBootSay(GuBootUiStr(GU_STR_FAIL_FTR));

  (VOID) GuBootClose();

  if (t && t->BootServices && t->BootServices->Stall)
    t->BootServices->Stall(5000000);

  return GuBootWindows();
}

/* [I]: register the DXE driver, say where it went, reboot. */
static EFI_STATUS RunInstall(EFI_HANDLE image, EFI_SYSTEM_TABLE *t) {
  GuLog("Operator I: Requesting DXE Driver NVRAM installation\n");

  EFI_STATUS s = GuInstallDriverOption(image, t);

  if (s == EFI_SUCCESS && GuDriverInstalledOnEsp()) {
    GuLog("DXE Driver installed to the internal ESP (Driver#### / DriverOrder)\n");
    GuBootSay(GuBootUiStr(GuDriverInstalledInPlace() ? GU_STR_INST_PART_OK
                                                     : GU_STR_INST_ESP_OK));
  } else if (s == EFI_SUCCESS) {
    GuLog("DXE Driver registered on the USB drive (Driver#### / DriverOrder)\n");
    GuBootSay(GuBootUiStr(GU_STR_INST_USB_OK));
  } else {
    GuLog("ERROR: Failed to install DXE Driver: %#llx\n", (unsigned long long)s);
    GuBootSay(GuBootUiStr(s == EFI_INCOMPATIBLE_VERSION ? GU_STR_INST_DRIVER_CONFLICT
                        : s == EFI_VOLUME_FULL ? GU_STR_INST_VOLUME_FULL
                        : GU_STR_INST_ERR));
    if (t->BootServices->Stall)
      t->BootServices->Stall(2000000);
  }

  return GuRebootSystem(t, s);
}

/* [R]: remove the DXE driver entry and its ESP copy, reboot. */
static EFI_STATUS RunRemove(EFI_SYSTEM_TABLE *t) {
  GuLog("Operator R: Requesting DXE Driver NVRAM removal\n");

  EFI_STATUS s = GuRemoveDriverOption(t);

  GuLog("DXE Driver removal from Driver#### / DriverOrder: status=%#llx\n",
        (unsigned long long)s);

  GuBootSay(GuBootUiStr(
      s == EFI_SUCCESS     ? GU_STR_REM_OK
      : s == EFI_NOT_FOUND ? GU_STR_REM_NOTFOUND
                           : GU_STR_REM_ERR));

  return GuRebootSystem(t, s);
}

/* [S] or timeout: hand off to Windows without active GPU discovery. */
static EFI_STATUS RunStock(VOID) {
  GuLog("Operator skipped: no GPU transaction, no driver release; stock "
        "Windows\n");

  EFI_STATUS s = GuBootWindows();
  if (s != EFI_SUCCESS) (VOID)GuBootClose();
  return s;
}

/* [U] or [P]: run the unlock on every supported GPU and hand over to Windows. */
static EFI_STATUS RunUnlock(EFI_SYSTEM_TABLE *t, EFI_HANDLE image,
                            const GU_DISCOVERED_DEVICE *gpu, UINTN device_count,
                            BOOLEAN enable_s3) {
  if (enable_s3) {
    Gu.s3_persist_armed = TRUE;
  }
  const char *stage = "assets";
  EFI_STATUS s = GuBootLoadAssets();
  if (s != EFI_SUCCESS || Gu.fault)
    return RunFailure(t, image, gpu, stage, s);

  stage = "read-only-cold-profile";
  s = GuPrepare();
  if (s != EFI_SUCCESS || Gu.fault)
    return RunFailure(t, image, gpu, stage, s);

  GuBootSay(GuBootUiStr(GU_STR_STATUS_HDR));
  GuBootSay(GuBootUiStr(GU_STR_ST_STEP12));
  if (Gu.already_unlocked) {
    GuBootSay(GuBootUiStr(GU_STR_ST_ALREADY3));
    GuBootSay(GuBootUiStr(enable_s3 ? GU_STR_ST_S3_REG : GU_STR_ST_S3_SKIP));
  } else {
    GuBootSay(GuBootUiStr(GU_STR_ST_PEND34));
  }

  GuBootSilence();

  UINTN unlocked_count = 0, failed = 0;
  UINT32 options = ((device_count > 1 || !Gu.already_unlocked) ? GU_UNLOCK_VERIFY_WINDOWS : 0U) |
                   (enable_s3 ? GU_UNLOCK_REGISTER_S3 : 0U);
  s = GuUnlockAllGpus(t, image, gpu, device_count, options, "", &stage,
                      &unlocked_count, &failed);
  if (s != EFI_SUCCESS)
    return RunFailure(t, image, &gpu[failed], stage, s);

  (VOID) GuBootSyncLog();

  /* Reconnect every GPU (see dxe_main.c): the primary display is not necessarily
   * the first discovered GPU. The fallback GOP is only offered on the last call. */
  for (UINTN g = 0; g < device_count; g++) {
    if (gpu[g].handle) {
      (VOID) GuReconnectDisplayAfterUnlock(t, image, gpu[g].handle, g + 1 == device_count);
    }
  }

  (VOID) GuClearSafeguardFlag();

  GuBootUnsilence();
  GuBootSay(GuBootUiStr(GU_STR_ST_DISP_OK));
  if (enable_s3) {
    GuBootSay(GuBootUiStr(Gu.s3_registered ? GU_STR_ST_S3_DONE : GU_STR_ST_S3_FAIL));
  } else {
    GuBootSay(GuBootUiStr(GU_STR_ST_UNLOCK_OK));
  }

  if (GuUnlockIsCsmVideo()) {
    GuBootSay(GuBootUiStr(GU_STR_WARN_CSM_POST));
  }

  if (enable_s3 && Gu.s3_s0ix_warning) {
    GuBootSay(GuBootUiStr(GU_STR_WARN_S0IX));
  }

  GuBootSay(GuBootUiStr(GU_STR_HANDOFF_WIN));
  t->BootServices->Stall(3000000);

  GuLog("TRANSACTION OK: %u of %u GPU(s) unlocked, hardware readbacks passed!\n",
        (unsigned)unlocked_count, (unsigned)device_count);

  s = GuBootWindows();

  GuBootHalt();
  return s == EFI_SUCCESS ? EFI_ABORTED : s;
}

/* TRUE when at least one GPU was found and all of them are Turing. */
static BOOLEAN AllGpusTuring(const GU_DISCOVERED_DEVICE *devices, UINTN count) {
  if (!devices || !count) return FALSE;
  for (UINTN i = 0; i < count; i++) {
    if (!devices[i].is_turing) return FALSE;
  }
  return TRUE;
}

EFI_STATUS EFIAPI UefiMain(EFI_HANDLE image, EFI_SYSTEM_TABLE *t) {

  if (!image || !t || !t->BootServices || !t->RuntimeServices)
    return EFI_INVALID_PARAMETER;

  EFI_STATUS s = GuBootOpen(image, t);
  if (s != EFI_SUCCESS)
    return s;

  GuBootEnableLargeConsole();
  GuInit(t->BootServices, NULL);

  GuLog("=== Universal Multi-Gen GPU Unlock %s (BOOTX64.EFI) ===\n", GU_VERSION_TAG);

  /* MindAllik v1.3.3 / v1.3.4 Safeguard check: If previous attempt did not complete,
   * bypass unlock immediately to prevent system boot loops. */
  if (GuCheckSafeguardFlag()) {
    GuLog("[SAFEGUARD ACTIVE] Previous unlock attempt detected (ATTEMPT.FLG present)!\n");
    GuLog("[SAFEGUARD ACTIVE] Bypassing hardware unlock to prevent boot loop. Chainloading stock Windows.\n");
    GuBootSay(GuBootUiStr(GU_STR_SAFEGUARD));
    (VOID) GuClearSafeguardFlag();
    (VOID) GuBootSyncLog();
    if (t->BootServices && t->BootServices->Stall)
      t->BootServices->Stall(3000000);
    s = GuBootLoadWindows();
    return s == EFI_SUCCESS ? GuBootWindows() : s;
  }

  GU_DISCOVERED_DEVICE devices[GU_MAX_DISCOVERED_DEVICES];
  UINTN device_count = 0;
  EFI_STATUS inventory = GuDiscoverGpusReadOnly(image, t, devices, GU_MAX_DISCOVERED_DEVICES, &device_count);
  if (inventory == EFI_SUCCESS && device_count)
    GuBindDevice(t->BootServices, image, &devices[0]);
  s = GuBootLoadWindows();
  GuBootSetCsmStatus(GuProbePreMenuCsmStatus(t));
  GuBootSetRebarStatus(GuProbePreMenuRebarStatus(t));
  /* ACPI S3 persistence is not supported on Turing: [P] would always end in
   * "S3 Reg [FAILED]", so it is hidden when every GPU is Turing. Mixed systems keep [P]
   * and register S3 only for their Ada/Ampere GPUs (see GuUnlockAllGpus). */
  GuBootSetS3Available(!(inventory == EFI_SUCCESS && AllGpusTuring(devices, device_count)));
  CHAR16 choice = L'S';
  EFI_STATUS menu_status = GuBootChoose(&choice);
  if (menu_status != EFI_SUCCESS) return RunStock();
  if (choice == L'R') return RunRemove(t);
  if (choice != L'I' && choice != L'U' && choice != L'P') return RunStock();

  BOOLEAN install = choice == L'I';
  if (!install && s != EFI_SUCCESS)
    return RunFailure(t, image, NULL, "stage-windows-image", s);
  if (!install) {
    s = GuSetSafeguardFlag();
    if (s != EFI_SUCCESS)
      return RunFailure(t, image, NULL, "safeguard", s);
  }

  s = install
      ? inventory
      : GuDiscoverAllGpus(image, t, devices, GU_MAX_DISCOVERED_DEVICES, &device_count);
  if (s != EFI_SUCCESS || device_count == 0) {
    if (install) {
      GuBootSay(GuBootUiStr(GU_STR_INST_ERR));
      return RunStock();
    }
    return RunFailure(t, image, NULL, "discover", s);
  }

  if (device_count > 1) {
    GU_DISCOVERED_DEVICE display = devices[0];
    for (UINTN i = 1; i < device_count; i++) devices[i - 1] = devices[i];
    devices[device_count - 1] = display;
  }

  const GU_DISCOVERED_DEVICE *gpu = &devices[0];

  /* Bind primary GPU for initial profile logs & asset checks */
  GuBindDevice(t->BootServices, image, gpu);

  GuLogInventory("", devices, device_count);
  if (device_count > 1) {
    GuBootSay(GuBootUiStr(GU_STR_MULTIGPU_INFO));
  }

  if (install) {
    /* Mixed architectures are supported: GuUnlockAllGpus() reloads assets per
     * architecture, so stage every detected architecture's asset set with the driver. */
    UINT32 arch_mask = 0;
    for (UINTN i = 0; i < device_count; i++) {
      arch_mask |= devices[i].is_turing ? GU_ARCH_BIT_TURING
                 : devices[i].is_ampere ? GU_ARCH_BIT_AMPERE : GU_ARCH_BIT_ADA;
    }
    if (arch_mask & (arch_mask - 1U))
      GuLog("DXE installation: mixed GPU architectures (mask=%#x); staging all required asset sets\n",
            (unsigned)arch_mask);
    GuSetInstallArchMask(arch_mask);
    EFI_STATUS inst_s = RunInstall(image, t);
    GuSetInstallArchMask(0);
    return inst_s;
  }
  return RunUnlock(t, image, devices, device_count, choice == L'P');
}
