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

  if (Automatic) {
    (VOID) GuBootSyncLog();
    GuSetupFailed(GU_STR_COUNT);
    GuSetupLeave(FALSE); /* GuBootClose() takes the block off the screen. */
    (VOID) GuBootClose();
  } else {
    GuBootSay(GuBootUiStr(GU_STR_FAIL_HDR));
    GuBootSay(GuBootGetLogPath());
    GuBootSay(GuBootUiStr(GU_STR_FAIL_FTR));
    (VOID) GuBootClose();
    if (t && t->BootServices && t->BootServices->Stall)
      t->BootServices->Stall(5000000);
  }

  return GuBootWindows();
}

/* Registers the DXE driver for these GPUs. A failure is logged. */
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
  return s;
}

static UINT32 InstallFailedText(EFI_STATUS s) {
  return s == EFI_INCOMPATIBLE_VERSION ? GU_STR_INST_DRIVER_CONFLICT
         : s == EFI_VOLUME_FULL        ? GU_STR_INST_VOLUME_FULL
                                       : GU_STR_INST_ERR;
}

/* [I]: register the DXE driver, say where it went, reboot. */
static EFI_STATUS RunInstall(EFI_HANDLE image, EFI_SYSTEM_TABLE *t,
                             const GU_DISCOVERED_DEVICE *devices, UINTN count) {
  GuLog("Operator I: Requesting DXE Driver NVRAM installation\n");

  EFI_STATUS s = InstallDriver(image, t, devices, count);
  if (s == EFI_SUCCESS) {
    GuBootSay(GuBootUiStr(!GuDriverInstalledOnEsp()   ? GU_STR_INST_USB_OK
                          : GuDriverInstalledInPlace() ? GU_STR_INST_PART_OK
                                                       : GU_STR_INST_ESP_OK));
  } else {
    GuBootSay(GuBootUiStr(InstallFailedText(s)));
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

  if (Automatic) {
    GuSetupShow(GU_SETUP_FILES);
    GuSetupShow(GU_SETUP_UNLOCKING);
  } else {
    GuBootSay(GuBootUiStr(GU_STR_STATUS_HDR));
    GuBootSay(GuBootUiStr(GU_STR_ST_STEP12));
    if (Gu.already_unlocked) {
      GuBootSay(GuBootUiStr(GU_STR_ST_ALREADY3));
      GuBootSay(GuBootUiStr(enable_s3 ? GU_STR_ST_S3_REG : GU_STR_ST_S3_SKIP));
    } else {
      GuBootSay(GuBootUiStr(GU_STR_ST_PEND34));
    }
  }

  GuBootSilence();

  UINTN unlocked_count = 0, failed = 0;
  /* This program is a boot entry, so the firmware has started every screen it is going to start. */
  UINT32 options = GU_UNLOCK_NO_SCREEN_OK |
                   ((device_count > 1 || !Gu.already_unlocked) ? GU_UNLOCK_VERIFY_WINDOWS : 0U) |
                   (enable_s3 ? GU_UNLOCK_REGISTER_S3 : 0U);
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
  GuLog("TRANSACTION OK: %u of %u GPU(s) unlocked, hardware readbacks passed!\n",
        (unsigned)unlocked_count, (unsigned)device_count);

  GuBootUnsilence();
  if (Automatic) {
    /* Nobody asked for sleep mode here, so the screen does not say that it failed. */
    GuSetupShow(GU_SETUP_SCREEN);
    GuSetupShow(enable_s3 && Gu.s3_registered ? GU_SETUP_DONE_S3 : GU_SETUP_DONE);
    GuSetupLeave(TRUE);
  } else {
    GuBootSay(GuBootUiStr(GU_STR_ST_DISP_OK));
    GuBootSay(GuBootUiStr(!enable_s3 ? GU_STR_ST_UNLOCK_OK
                          : Gu.s3_registered ? GU_STR_ST_S3_DONE
                                             : GU_STR_ST_S3_FAIL));
    if (GuUnlockIsCsmVideo(NULL)) {
      GuBootSay(GuBootUiStr(GU_STR_WARN_CSM_POST));
    }
    if (enable_s3 && Gu.s3_s0ix_warning) {
      GuBootSay(GuBootUiStr(GU_STR_WARN_S0IX));
    }
    GuBootSay(GuBootUiStr(GU_STR_HANDOFF_WIN));
    t->BootServices->Stall(3000000);
  }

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

/* Re-enumeration may reorder handles, but must never add a target that
 * did not pass the read-only checks. Reject duplicate handles as well. */
static BOOLEAN SameSetupTargets(const GU_DISCOVERED_DEVICE *expected, UINTN n,
                                const GU_DISCOVERED_DEVICE *now, UINTN count) {
  if (!n || n != count || n > GU_MAX_DISCOVERED_DEVICES) return FALSE;
  for (UINTN i = 0; i < n; ++i) {
    UINTN j = 0;
    while (j < n && now[i].handle != expected[j].handle) ++j;
    if (j == n || !now[i].handle || !now[i].io || now[i].io != expected[j].io ||
        now[i].device_id != expected[j].device_id) return FALSE;
    for (UINTN k = 0; k < i; ++k)
      if (now[i].handle == now[k].handle) return FALSE;
  }
  return TRUE;
}

/* The countdown checked the first card. Recheck every target before
 * installing anything, including the path that installs for the next boot. */
static BOOLEAN ConfirmSetupVideo(EFI_HANDLE image, EFI_SYSTEM_TABLE *t,
                                 const GU_DISCOVERED_DEVICE *expected, UINTN count) {
  GU_DISCOVERED_DEVICE now[GU_MAX_DISCOVERED_DEVICES];
  UINTN n = 0;
  if (GuDiscoverGpusReadOnly(image, t, now, GU_MAX_DISCOVERED_DEVICES, &n) != EFI_SUCCESS ||
      !SameSetupTargets(expected, count, now, n)) return FALSE;
  for (UINTN i = 0; i < n; ++i) {
    GuBindDevice(t->BootServices, image, &now[i]);
    UINT32 video = GuProbePreMenuCsmStatus(t);
    if (!GuCsmProbeComplete() ||
        (video == GU_CSM_VIDEO_ACTIVE && (n != 1 || !GuCsmAutoOnSecondary(t)))) {
      GuLog("Setup video check failed on GPU %zu of %zu (status=%u)\n", i+1, n, (unsigned)video);
      return FALSE;
    }
  }
  GuBindDevice(t->BootServices, image, &expected[0]);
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

  GuDropPauseFromWindows();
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
  BOOLEAN ready = inventory == EFI_SUCCESS && device_count && device_count <= GU_MAX_DISCOVERED_DEVICES;
  if (ready) {
    /* Probe the other targets first. Leave the primary bound for the menu
     * and retain its console evidence for the single-target exception. */
    for (UINTN i = 1; i < device_count; ++i) {
      GuBindDevice(t->BootServices, image, &devices[i]);
      UINT32 video = GuProbePreMenuCsmStatus(t);
      if (!GuCsmProbeComplete() || video == GU_CSM_VIDEO_ACTIVE) ready = FALSE;
    }
    GuBindDevice(t->BootServices, image, &devices[0]);
  }
  s = GuBootLoadWindows();
  GuBootSetCsmStatus(GuProbePreMenuCsmStatus(t));
  BOOLEAN initial_video_known = ready && GuCsmProbeComplete();
  GuBootSetAutoVideo(initial_video_known, inventory == EFI_SUCCESS ? device_count : 0);
  GuBootSetRebarStatus(GuProbePreMenuRebarStatus(t));
  /* ACPI S3 persistence is not supported on Turing: [P] would always end in
   * "S3 Reg [FAILED]", so it is hidden when every GPU is Turing. Mixed systems keep [P]
   * and register S3 only for their Ada/Ampere GPUs (see GuUnlockAllGpus). */
  GuBootSetS3Available(!(inventory == EFI_SUCCESS && AllGpusTuring(devices, device_count)));
  CHAR16 choice = L'S';
  EFI_STATUS menu_status = GuBootChoose(&choice);
  if (menu_status != EFI_SUCCESS) return RunStock();
  if (choice == L'R') return RunRemove(t);
  Automatic = choice == GU_CHOICE_AUTOMATIC;
  if (choice != L'I' && choice != L'U' && choice != L'P' && !Automatic) return RunStock();

  if (choice == L'I' || Automatic) {
    if (inventory != EFI_SUCCESS || device_count == 0) {
      GuLog("DXE installation: no supported GPU found (%#llx)\n", (unsigned long long)inventory);
      GuBootSay(GuBootUiStr(GU_STR_INST_ERR));
      return RunStock();
    }
    if (Automatic && (!initial_video_known || !ConfirmSetupVideo(image, t, devices, device_count))) {
      GuLog("Setup from Windows: stopped, GPU video check inconclusive; nothing was installed\n");
      (VOID) GuBootSyncLog();
      GuSetupFailed(GU_STR_COUNT);
      GuSetupLeave(FALSE);
      return RunStock();
    }
    GuLogInventory("", devices, device_count);
    if (Automatic)
      GuSetupShow(GU_SETUP_CARD);
    /* Without a Windows image to start from here, the driver does its work at the next start. */
    if (!Automatic || s != EFI_SUCCESS)
      return RunInstall(image, t, devices, device_count);
    GuLog("Setup from Windows: installing the driver, then unlocking in the same start\n");
    /* Do not arm the persistent driver if the recovery marker cannot be flushed. */
    s = GuSetSafeguardFlag();
    if (s != EFI_SUCCESS)
      return RunFailure(t, image, NULL, "safeguard", s);
    s = InstallDriver(image, t, devices, device_count);
    if (s != EFI_SUCCESS) {
      (VOID) GuClearSafeguardFlag();
      GuSetupFailed(InstallFailedText(s));
      GuSetupLeave(FALSE);
      return RunStock();
    }
  }

  if (s != EFI_SUCCESS)
    return RunFailure(t, image, NULL, "stage-windows-image", s);
  if (!Automatic) {
    s = GuSetSafeguardFlag();
    if (s != EFI_SUCCESS)
      return RunFailure(t, image, NULL, "safeguard", s);
  }
  GU_DISCOVERED_DEVICE approved[GU_MAX_DISCOVERED_DEVICES];
  UINTN approved_count = device_count;
  if (Automatic)
    for (UINTN i = 0; i < approved_count; ++i) approved[i] = devices[i];
  s = GuDiscoverAllGpus(image, t, devices, GU_MAX_DISCOVERED_DEVICES, &device_count);
  if (Automatic && (s != EFI_SUCCESS || !SameSetupTargets(approved, approved_count, devices, device_count))) {
    EFI_STATUS disabled = GuDisableDriverOption(t);
    GuLog("Setup from Windows: GPU inventory changed before unlock; driver disable status=%#llx\n",
          (unsigned long long)disabled);
    if (disabled != EFI_SUCCESS) {
      GuLog("STOP: stage=setup-inventory; keeping ATTEMPT.FLG for the next start\n");
      (VOID) GuBootSyncLog();
      GuSetupFailed(GU_STR_COUNT);
      GuSetupLeave(FALSE);
      return RunStock();
    }
    return RunFailure(t, image, NULL, "setup-inventory", EFI_ABORTED);
  }
  if (s != EFI_SUCCESS || device_count == 0)
    return RunFailure(t, image, NULL, "discover", s);

  GuDisplayGpuFirst(t, devices, device_count);

  const GU_DISCOVERED_DEVICE *gpu = &devices[0];

  /* Bind primary GPU for initial profile logs & asset checks */
  GuBindDevice(t->BootServices, image, gpu);

  GuLogInventory("", devices, device_count);
  if (device_count > 1 && !Automatic) {
    GuBootSay(GuBootUiStr(GU_STR_MULTIGPU_INFO));
  }

  /* The driver keeps the unlock through sleep mode from the next start on, so do the same now. */
  return RunUnlock(t, image, devices, device_count,
                   choice == L'P' || (Automatic && !AllGpusTuring(devices, device_count)));
}
