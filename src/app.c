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
#include "s3_resume.h"

/* The setup was confirmed in Windows: install the driver and unlock in the same start. */
static BOOLEAN Automatic;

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
      if (!GuUnlockIsCsmVideo(gpu->handle) || Gu.flrs == 1) {
        (VOID) GuReconnectDisplayAfterUnlock(t, image, gpu->handle, FALSE);
      }
    }

    GuReleaseStagedVbiosEfiImage();

    if (Automatic) {
      /* The driver was installed a moment ago. It would stop in the same way at the next start. */
      EFI_STATUS disabled = GuDisableDriverOption(t);
      GuLog("Setup from Windows: driver switched off after the failed unlock: status=%#llx\n",
            (unsigned long long)disabled);
    }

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

/* Registers the DXE driver for these GPUs. A failure is shown and logged. */
static EFI_STATUS InstallDriver(EFI_HANDLE image, EFI_SYSTEM_TABLE *t,
                                const GU_DISCOVERED_DEVICE *devices, UINTN count) {
  /* Mixed architectures are supported: GuUnlockAllGpus() reloads assets per
   * architecture, so stage every detected architecture's asset set with the driver. */
  UINT32 arch_mask = 0;
  for (UINTN i = 0; i < count; i++) {
    arch_mask |= devices[i].is_turing ? GU_ARCH_BIT_TURING
               : devices[i].is_ampere ? GU_ARCH_BIT_AMPERE : GU_ARCH_BIT_ADA;
  }
  if (arch_mask & (arch_mask - 1U))
    GuLog("DXE installation: mixed GPU architectures (mask=%#x); staging all required asset sets\n",
          (unsigned)arch_mask);

  GuSetInstallArchMask(arch_mask);
  EFI_STATUS s = GuInstallDriverOption(image, t);
  GuSetInstallArchMask(0);

  if (s == EFI_SUCCESS) {
    GuLog(GuDriverInstalledOnEsp()
              ? "DXE Driver installed to the internal ESP (Driver#### / DriverOrder)\n"
              : "DXE Driver registered on the USB drive (Driver#### / DriverOrder)\n");
    return s;
  }
  GuLog("ERROR: Failed to install DXE Driver: %#llx\n", (unsigned long long)s);
  GuBootSay(GuBootUiStr(s == EFI_INCOMPATIBLE_VERSION ? GU_STR_INST_DRIVER_CONFLICT
                      : s == EFI_VOLUME_FULL ? GU_STR_INST_VOLUME_FULL
                      : GU_STR_INST_ERR));
  if (t->BootServices->Stall)
    t->BootServices->Stall(2000000);
  return s;
}

/* [I]: register the DXE driver, say where it went, reboot. */
static EFI_STATUS RunInstall(EFI_HANDLE image, EFI_SYSTEM_TABLE *t,
                             const GU_DISCOVERED_DEVICE *devices, UINTN count) {
  GuLog("Operator I: Requesting DXE Driver NVRAM installation\n");

  EFI_STATUS s = InstallDriver(image, t, devices, count);
  if (s == EFI_SUCCESS)
    GuBootSay(GuBootUiStr(!GuDriverInstalledOnEsp()   ? GU_STR_INST_USB_OK
                          : GuDriverInstalledInPlace() ? GU_STR_INST_PART_OK
                                                       : GU_STR_INST_ESP_OK));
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

static BOOLEAN AllGpusTuring(const GU_DISCOVERED_DEVICE *devices, UINTN count);

/* [U], [P], or (on test/turing-s3) [1]/[2]: run the unlock on every supported GPU and hand over to Windows. */
static EFI_STATUS RunUnlock(EFI_SYSTEM_TABLE *t, EFI_HANDLE image,
                            const GU_DISCOVERED_DEVICE *gpu, UINTN device_count,
                            BOOLEAN enable_s3, UINT32 extra_options) {
  if (enable_s3 && !AllGpusTuring(gpu, device_count)) {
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
                   (enable_s3 ? GU_UNLOCK_REGISTER_S3 : 0U) |
                   extra_options;
  s = GuUnlockAllGpus(t, image, gpu, device_count, options, "", &stage,
                      &unlocked_count, &failed);
  if (s != EFI_SUCCESS) {
    /* The display GPU is finished by then. Without it nobody could read the message. */
    if (failed > 0 && GuUnlockMutated())
      (VOID) GuReconnectDisplayAfterUnlock(t, image, gpu[0].handle, FALSE);
    return RunFailure(t, image, &gpu[failed], stage, s);
  }

  (VOID) GuBootSyncLog();

  /* Reconnect every GPU (see dxe_main.c). The display GPU is the first one, so it is
   * connected last. The fallback GOP is only offered on that call. */
  for (UINTN g = device_count; g > 0; g--) {
    if (gpu[g - 1].handle)
      (VOID) GuReconnectDisplayAfterUnlock(t, image, gpu[g - 1].handle, g == 1);
  }

  (VOID) GuClearSafeguardFlag();

  GuBootUnsilence();
  GuBootSay(GuBootUiStr(GU_STR_ST_DISP_OK));
  /* Nobody asked for sleep mode in the automatic setup, so only [P] reports that it failed. */
  if (enable_s3 && (Gu.s3_registered || !Automatic)) {
    GuBootSay(GuBootUiStr(Gu.s3_registered ? GU_STR_ST_S3_DONE : GU_STR_ST_S3_FAIL));
  } else {
    GuBootSay(GuBootUiStr(GU_STR_ST_UNLOCK_OK));
  }

  if (GuUnlockIsCsmVideo(NULL)) {
    GuBootSay(GuBootUiStr(GU_STR_WARN_CSM_POST));
  }

  if (enable_s3 && Gu.s3_s0ix_warning && !Automatic) {
    GuBootSay(GuBootUiStr(GU_STR_WARN_S0IX));
  }

  GuBootSay(GuBootUiStr(GU_STR_HANDOFF_WIN));
  t->BootServices->Stall(3000000);

#ifdef GU_TURING_S3_PROBE
  if (extra_options & (GU_UNLOCK_TURING_POST_FLR | GU_UNLOCK_TURING_RELOCK_PLM |
                       GU_UNLOCK_TURING_REVERT_SELECTORS | GU_UNLOCK_TURING_FWSEC_ONLY |
                       GU_UNLOCK_TURING_REG_DIFF)) {
    GuLog("[TURING-DIAG] Bisect finished on %u of %u GPU(s) — see per-GPU TU_FEAT readbacks above (opts=%#x)\n",
          (unsigned)unlocked_count, (unsigned)device_count, (unsigned)extra_options);
  } else
#endif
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
#ifdef GU_TURING_S3_PROBE
  GuLog("[TURING-S3-PROBE] v3.0.3-test.8 USB-only Turing S3 probe ([9]=mode7+5 GSP cold regs, [0]=[9]+try 5 FRTS/WPR2/MMU cold regs, ShadowFACS off, [1]-[8] unchanged)\n");
  GuAcpiLogPriorTelemPages(t);
#endif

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

  Automatic = FALSE;
  GU_DISCOVERED_DEVICE devices[GU_MAX_DISCOVERED_DEVICES];
  UINTN device_count = 0;
  EFI_STATUS inventory = GuDiscoverGpusReadOnly(image, t, devices, GU_MAX_DISCOVERED_DEVICES, &device_count);
  if (inventory == EFI_SUCCESS && device_count)
    GuBindDevice(t->BootServices, image, &devices[0]);
  s = GuBootLoadWindows();
  GuBootSetCsmStatus(GuProbePreMenuCsmStatus(t));
  GuBootSetRebarStatus(GuProbePreMenuRebarStatus(t));
  /* ACPI S3 persistence is not supported on Turing in regular builds.
   * On branch test/turing-s3 (GU_TURING_S3_PROBE), [P] is exposed for read-only S3 wake telemetry. */
#ifdef GU_TURING_S3_PROBE
  GuBootSetS3Available(TRUE);
#else
  GuBootSetS3Available(!(inventory == EFI_SUCCESS && AllGpusTuring(devices, device_count)));
#endif
  CHAR16 choice = L'S';
  EFI_STATUS menu_status = GuBootChoose(&choice);
  if (menu_status != EFI_SUCCESS) return RunStock();
  if (choice == L'R') return RunRemove(t);
  Automatic = choice == GU_CHOICE_AUTOMATIC;
  UINT32 extra_options = 0U;
#ifdef GU_TURING_S3_PROBE
  if (choice == L'1') extra_options = GU_UNLOCK_TURING_SEC2_RESET;
  else if (choice == L'2') extra_options = GU_UNLOCK_TURING_POST_FLR;
  else if (choice == L'3') extra_options = GU_UNLOCK_TURING_RELOCK_PLM;
  else if (choice == L'4') extra_options = GU_UNLOCK_TURING_REVERT_SELECTORS;
  else if (choice == L'5') extra_options = GU_UNLOCK_TURING_FWSEC_ONLY;
  else if (choice == L'6') extra_options = GU_UNLOCK_TURING_REG_DIFF;
  else if (choice == L'7' || choice == L'8') extra_options = GU_UNLOCK_TURING_RESTORE_REGS;
  else if (choice == L'9') extra_options = GU_UNLOCK_TURING_RESTORE_GSP;
  else if (choice == L'0') extra_options = GU_UNLOCK_TURING_RESTORE_ALL;
  if (choice != L'I' && choice != L'U' && choice != L'P' && choice != L'1' && choice != L'2' &&
      choice != L'3' && choice != L'4' && choice != L'5' && choice != L'6' && choice != L'7' &&
      choice != L'8' && choice != L'9' && choice != L'0' && !Automatic)
    return RunStock();
#else
  if (choice != L'I' && choice != L'U' && choice != L'P' && !Automatic) return RunStock();
#endif

  if (choice == L'I' || Automatic) {
    if (inventory != EFI_SUCCESS || device_count == 0) {
      GuLog("DXE installation: no supported GPU found (%#llx)\n", (unsigned long long)inventory);
      GuBootSay(GuBootUiStr(GU_STR_INST_ERR));
      return RunStock();
    }
    GuLogInventory("", devices, device_count);
    /* Without a Windows image to start from here, the driver does its work at the next start. */
    if (!Automatic || s != EFI_SUCCESS)
      return RunInstall(image, t, devices, device_count);
    GuLog("Setup from Windows: installing the driver, then unlocking in the same start\n");
    if (InstallDriver(image, t, devices, device_count) != EFI_SUCCESS)
      return RunStock();
  }

  if (s != EFI_SUCCESS)
    return RunFailure(t, image, NULL, "stage-windows-image", s);
  s = GuSetSafeguardFlag();
  if (s != EFI_SUCCESS)
    return RunFailure(t, image, NULL, "safeguard", s);
  s = GuDiscoverAllGpus(image, t, devices, GU_MAX_DISCOVERED_DEVICES, &device_count);
  if (s != EFI_SUCCESS || device_count == 0)
    return RunFailure(t, image, NULL, "discover", s);

  GuDisplayGpuFirst(t, devices, device_count);

  const GU_DISCOVERED_DEVICE *gpu = &devices[0];

  /* Bind primary GPU for initial profile logs & asset checks */
  GuBindDevice(t->BootServices, image, gpu);

  GuLogInventory("", devices, device_count);
  if (device_count > 1) {
    GuBootSay(GuBootUiStr(GU_STR_MULTIGPU_INFO));
  }

  /* The driver keeps the unlock through sleep mode from the next start on, so do the same now. */
  return RunUnlock(t, image, devices, device_count,
                   choice == L'P' ||
#ifdef GU_TURING_S3_PROBE
                   choice == L'8' ||
#endif
                   (Automatic && !AllGpusTuring(devices, device_count)),
                   extra_options);
}
