/* SPDX-License-Identifier: GPL-2.0-only */
/* MSVC host test for src/app.c: what each choice in the boot menu does, and in which order.
 * Mainly the setup from Windows, which installs the driver and unlocks in the same start.
 * Run with tests/Run-MsvcHostTests.ps1. */
#include "../src/app.c"

int printf(const char *, ...);

GU_PLATFORM Gu;
static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

/* Every step leaves one letter:
 * F safeguard set, f safeguard cleared, I installed, D driver switched off, O display order,
 * U unlocked, C reconnected, K fallback picture offered, W Windows started, H halted, R restart.
 * The screen of the setup from Windows: 1 card, 2 files, 3 unlocking, 4 screen, 5 done, 6 done with
 * sleep mode, X did not work, l counts down after success, x after a failure, P pause dropped. */
static char steps[64];
static UINTN step_count;
static void Step(char c) { if (step_count + 1U < sizeof(steps)) steps[step_count++] = c; }
static BOOLEAN Steps(const char *want) {
  steps[step_count] = 0;
  UINTN i = 0;
  while (steps[i] && steps[i] == want[i]) i++;
  if (steps[i] == want[i]) return TRUE;
  printf("  steps are %s, expected %s\n", steps, want);
  return FALSE;
}

static struct {
  CHAR16 choice;
  EFI_STATUS windows, install, unlock, inventory, safeguard, disable;
  UINTN gpus, failed, probes, incomplete, video_active, inventories, targets;
  BOOLEAN other_console, changed, changed_active;
  BOOLEAN turing, mutated, s3_works, video_known;
  UINT32 options, install_mask, last_mask;
  EFI_HANDLE first_connected, last_connected;
  UINTN said_s3_failed, said_unlock_ok, said_restart_text;
  UINT32 reason;
  BOOLEAN paused, interrupted;
} m;

VOID GuLog(const char *format, ...) { (void)format; }
VOID GuInit(EFI_BOOT_SERVICES *bs, EFI_PCI_IO_PROTOCOL *pci) { (void)bs; (void)pci; }
EFI_STATUS GuBootOpen(EFI_HANDLE i, EFI_SYSTEM_TABLE *t) { (void)i; (void)t; return EFI_SUCCESS; }
static BOOLEAN Closed;
EFI_STATUS GuBootClose(VOID) { Closed = TRUE; return EFI_SUCCESS; }
EFI_STATUS GuBootSyncLog(VOID) { return EFI_SUCCESS; }
VOID GuBootSilence(VOID) {}
VOID GuBootUnsilence(VOID) {}
VOID GuBootEnableLargeConsole(VOID) {}
VOID GuBootHalt(VOID) { Step('H'); }
EFI_STATUS GuBootWindows(VOID) { Step('W'); return EFI_SUCCESS; }
EFI_STATUS GuBootLoadWindows(VOID) { return m.windows; }
EFI_STATUS GuBootLoadAssets(VOID) { return EFI_SUCCESS; }
const CHAR16 *GuBootGetLogPath(VOID) { return L"RUN0001.TXT"; }
const CHAR16 *GuBootUiStr(UINT32 id) {
  if (id == GU_STR_ST_S3_FAIL) m.said_s3_failed++;
  if (id == GU_STR_ST_UNLOCK_OK) m.said_unlock_ok++;
  if (id == GU_STR_INST_PART_OK || id == GU_STR_INST_ESP_OK || id == GU_STR_INST_USB_OK) m.said_restart_text++;
  return L"";
}
VOID GuBootSay(const CHAR16 *text) { (void)text; }
VOID GuSetupShow(GU_SETUP_STEP step) { Step((char)('1' + step)); }
VOID GuSetupFailed(UINT32 reason) { Step('X'); m.reason = reason; }
/* GuBootClose() takes the block off the screen, so it has to come later. */
VOID GuSetupLeave(BOOLEAN worked) { CHECK(!Closed); Step(worked ? 'l' : 'x'); }
VOID GuDropPauseFromWindows(VOID) { if (m.paused) { Step('P'); m.paused = FALSE; } }
VOID GuBootSetCsmStatus(UINT32 s) { (void)s; }
VOID GuBootSetAutoVideo(BOOLEAN known, UINTN targets) { m.video_known = known; m.targets = targets; }
VOID GuBootSetRebarStatus(UINT32 s) { (void)s; }
VOID GuBootSetS3Available(BOOLEAN a) { (void)a; }
UINT32 GuProbePreMenuCsmStatus(EFI_SYSTEM_TABLE *t) {
  (void)t;
  return ++m.probes == m.video_active ? GU_CSM_VIDEO_ACTIVE : GU_CSM_DISABLED;
}
BOOLEAN GuCsmProbeComplete(VOID) { return m.probes != m.incomplete; }
BOOLEAN GuCsmAutoOnSecondary(EFI_SYSTEM_TABLE *t) { (void)t; return m.other_console; }
UINT32 GuProbePreMenuRebarStatus(EFI_SYSTEM_TABLE *t) { (void)t; return 0; }
EFI_STATUS GuBootChoose(CHAR16 *choice) { *choice = m.choice; return EFI_SUCCESS; }
BOOLEAN GuCheckSafeguardFlag(VOID) { return m.paused || m.interrupted; }
EFI_STATUS GuSetSafeguardFlag(VOID) { Step('F'); return m.safeguard; }
EFI_STATUS GuClearSafeguardFlag(VOID) { Step('f'); return EFI_SUCCESS; }

static EFI_STATUS Fill(GU_DISCOVERED_DEVICE *d, UINTN *count) {
  *count = m.inventory == EFI_SUCCESS ? m.gpus : 0;
  for (UINTN i = 0; i < *count; i++) {
    memset(&d[i], 0, sizeof(d[i]));
    d[i].handle = (EFI_HANDLE)(UINTN)(0x200 + i);
    d[i].io = (EFI_PCI_IO_PROTOCOL *)(UINTN)(0x300 + i);
    d[i].is_turing = m.turing;
  }
  return m.inventory;
}
EFI_STATUS GuDiscoverAllGpus(EFI_HANDLE i, EFI_SYSTEM_TABLE *t, GU_DISCOVERED_DEVICE *d, UINTN max, UINTN *n) {
  (void)i; (void)t; (void)max;
  EFI_STATUS s = Fill(d, n);
  if (m.changed_active && *n) d[0].device_id++;
  return s;
}
EFI_STATUS GuDiscoverGpusReadOnly(EFI_HANDLE i, EFI_SYSTEM_TABLE *t, GU_DISCOVERED_DEVICE *d, UINTN max, UINTN *n) {
  (void)i; (void)t; (void)max;
  EFI_STATUS s = Fill(d, n);
  if (++m.inventories == 2 && m.changed && *n) d[0].handle = NULL;
  return s;
}
VOID GuBindDevice(EFI_BOOT_SERVICES *bs, EFI_HANDLE i, const GU_DISCOVERED_DEVICE *d) { (void)bs; (void)i; (void)d; }
VOID GuLogInventory(const char *p, const GU_DISCOVERED_DEVICE *d, UINTN n) { (void)p; (void)d; (void)n; }
EFI_STATUS GuPrepare(VOID) { return EFI_SUCCESS; }
VOID GuReleaseStagedVbiosEfiImage(VOID) {}
EFI_STATUS GuClearMaster(VOID) { return EFI_SUCCESS; }
BOOLEAN GuUnlockMutated(VOID) { return m.mutated; }
BOOLEAN GuUnlockIsCsmVideo(EFI_HANDLE pci) { (void)pci; return FALSE; }

/* The last discovered GPU has the monitor. */
VOID GuDisplayGpuFirst(EFI_SYSTEM_TABLE *t, GU_DISCOVERED_DEVICE *d, UINTN n) {
  (void)t;
  Step('O');
  GU_DISCOVERED_DEVICE last = d[n - 1];
  for (UINTN i = n - 1; i > 0; i--) d[i] = d[i - 1];
  d[0] = last;
}
EFI_STATUS GuUnlockAllGpus(EFI_SYSTEM_TABLE *t, EFI_HANDLE i, const GU_DISCOVERED_DEVICE *d, UINTN n,
                           UINT32 options, const char *p, const char **stage, UINTN *unlocked, UINTN *failed) {
  (void)t; (void)i; (void)d; (void)p;
  Step('U');
  *stage = "mock";
  *unlocked = m.unlock == EFI_SUCCESS ? n : 0;
  *failed = m.failed;
  m.options = options;
  Gu.s3_registered = (options & GU_UNLOCK_REGISTER_S3) != 0 && m.s3_works;
  return m.unlock;
}
EFI_STATUS GuReconnectDisplayAfterUnlock(EFI_SYSTEM_TABLE *t, EFI_HANDLE i, EFI_HANDLE pci, BOOLEAN fallback) {
  (void)t; (void)i;
  Step('C');
  if (fallback) Step('K');
  if (!m.first_connected) m.first_connected = pci;
  m.last_connected = pci;
  return EFI_SUCCESS;
}
VOID GuSetInstallArchMask(UINT32 mask) { if (mask) m.install_mask = mask; m.last_mask = mask; }
EFI_STATUS GuInstallDriverOption(EFI_HANDLE i, EFI_SYSTEM_TABLE *t) { (void)i; (void)t; Step('I'); return m.install; }
BOOLEAN GuDriverInstalledOnEsp(VOID) { return TRUE; }
BOOLEAN GuDriverInstalledInPlace(VOID) { return TRUE; }
EFI_STATUS GuRemoveDriverOption(EFI_SYSTEM_TABLE *t) { (void)t; return EFI_SUCCESS; }
EFI_STATUS GuDisableDriverOption(EFI_SYSTEM_TABLE *t) { (void)t; Step('D'); return m.disable; }

static EFI_STATUS EFIAPI MockStall(UINTN us) { (void)us; return EFI_SUCCESS; }
static VOID EFIAPI MockReset(EFI_RESET_TYPE k, EFI_STATUS s, UINTN n, VOID *d) { (void)k; (void)s; (void)n; (void)d; Step('R'); }
static EFI_BOOT_SERVICES Bs;
static EFI_RUNTIME_SERVICES Rs;
static EFI_SYSTEM_TABLE St;

static void Fresh(CHAR16 choice) {
  Closed = FALSE;
  memset(&m, 0, sizeof(m)); memset(&Gu, 0, sizeof(Gu));
  step_count = 0;
  m.choice = choice; m.gpus = 1; m.s3_works = TRUE;
}
static void Run(void) { (void)UefiMain((EFI_HANDLE)(UINTN)0x10, &St); }

int main(void) {
  Bs.Stall = MockStall; Rs.ResetSystem = MockReset;
  St.BootServices = &Bs; St.RuntimeServices = &Rs;

  /* The keys of the menu do what they always did. */
  Fresh(L'S'); Run(); CHECK(Steps("W"));
  Fresh(L'U'); Run(); CHECK(Steps("FOUCKfWH") && !(m.options & GU_UNLOCK_REGISTER_S3));
  CHECK((m.options & GU_UNLOCK_NO_SCREEN_OK) != 0); /* started after ReadyToBoot: no screen comes up any more (#160) */
  Fresh(L'P'); Run(); CHECK(Steps("FOUCKfWH") && (m.options & GU_UNLOCK_REGISTER_S3));
  Fresh(L'P'); m.s3_works = FALSE; Run(); CHECK(m.said_s3_failed == 1 && m.said_unlock_ok == 0);
  Fresh(L'I'); Run(); CHECK(Steps("IR") && m.said_restart_text == 1);
  CHECK(m.install_mask == GU_ARCH_BIT_ADA && m.last_mask == 0);

  /* Windows setup: safeguard first, then install and unlock without restarting. */
  Fresh(GU_CHOICE_AUTOMATIC); Run();
  CHECK(Steps("1FIO23UCKf46lWH") && (m.options & GU_UNLOCK_REGISTER_S3) && m.said_restart_text == 0);
  Fresh(GU_CHOICE_AUTOMATIC); m.s3_works = FALSE; Run();
  CHECK(Steps("1FIO23UCKf45lWH") && m.said_s3_failed == 0);
  Fresh(GU_CHOICE_AUTOMATIC); m.turing = TRUE; Run();
  CHECK(Steps("1FIO23UCKf45lWH") && !(m.options & GU_UNLOCK_REGISTER_S3) && m.install_mask == GU_ARCH_BIT_TURING);

  /* No installation or active discovery after an incomplete or changed probe. */
  Fresh(GU_CHOICE_AUTOMATIC); m.incomplete = 1; Run(); CHECK(Steps("XxW"));
  Fresh(GU_CHOICE_AUTOMATIC); m.incomplete = 2; Run(); CHECK(Steps("XxW"));
  Fresh(GU_CHOICE_AUTOMATIC); m.changed = TRUE; Run(); CHECK(Steps("XxW") && m.reason == GU_STR_COUNT);
  Fresh(GU_CHOICE_AUTOMATIC); m.video_active = 2; Run(); CHECK(Steps("XxW"));
  Fresh(GU_CHOICE_AUTOMATIC); m.video_active = 2; m.other_console = TRUE; Run(); CHECK(Steps("1FIO23UCKf46lWH"));
  Fresh(GU_CHOICE_AUTOMATIC); m.gpus = 2; m.video_active = 3; m.other_console = TRUE; Run(); CHECK(Steps("XxW"));
  Fresh(GU_CHOICE_AUTOMATIC); m.gpus = 2; m.incomplete = 3; m.windows = EFI_NOT_FOUND; Run(); CHECK(Steps("XxW"));
  Fresh(GU_CHOICE_AUTOMATIC); m.gpus = 2; Run(); CHECK(Steps("1FIO23UCCKf46lWH"));
  Fresh(GU_CHOICE_AUTOMATIC); m.changed_active = TRUE; Run(); CHECK(Steps("1FIDfXxW"));

  /* It could not be installed: nothing is unlocked, Windows starts. */
  Fresh(GU_CHOICE_AUTOMATIC); m.install = EFI_VOLUME_FULL; Run();
  CHECK(Steps("1FIfXxW") && m.reason == GU_STR_INST_VOLUME_FULL);
  Fresh(L'I'); m.install = EFI_VOLUME_FULL; Run(); CHECK(Steps("IR"));
  Fresh(GU_CHOICE_AUTOMATIC); m.safeguard = EFI_DEVICE_ERROR; Run(); CHECK(Steps("1FfXxW"));
  Fresh(GU_CHOICE_AUTOMATIC); m.changed_active = TRUE; m.disable = EFI_WRITE_PROTECTED; Run(); CHECK(Steps("1FIDXxW"));
  Fresh(GU_CHOICE_AUTOMATIC); m.inventory = EFI_NOT_FOUND; Run(); CHECK(Steps("W"));
  /* The menu is told that there is no card, which is something else than an unclear video check. */
  CHECK(m.targets == 0 && !m.video_known);
  Fresh(L'S'); m.incomplete = 1; Run(); CHECK(m.targets == 1 && !m.video_known);
  Fresh(L'S'); m.gpus = 2; Run(); CHECK(m.targets == 2 && m.video_known);
  /* No Windows image to start from here: the way with two restarts. */
  Fresh(GU_CHOICE_AUTOMATIC); m.windows = EFI_NOT_FOUND; Run(); CHECK(Steps("1IR"));
  Fresh(L'U'); m.windows = EFI_NOT_FOUND; Run(); CHECK(Steps("fW"));

  /* The unlock was refused before any change: Windows starts, the driver stays. */
  Fresh(GU_CHOICE_AUTOMATIC); m.unlock = EFI_NOT_READY; Run(); CHECK(Steps("1FIO23UfXxW") && m.reason == GU_STR_COUNT);
  /* It stopped in the middle: the driver must not repeat that at the next start. */
  Fresh(GU_CHOICE_AUTOMATIC); m.unlock = EFI_NOT_READY; m.mutated = TRUE; Run(); CHECK(Steps("1FIO23UCDH"));
  Fresh(L'U'); m.unlock = EFI_NOT_READY; m.mutated = TRUE; Run(); CHECK(Steps("FOUCH"));

  /* The pause for the older driver is still there, so none has run: the setup goes on.
   * After a start that was really interrupted nothing is unlocked. */
  Fresh(GU_CHOICE_AUTOMATIC); m.paused = TRUE; Run(); CHECK(Steps("P1FIO23UCKf46lWH"));
  Fresh(GU_CHOICE_AUTOMATIC); m.interrupted = TRUE; Run(); CHECK(Steps("fW"));

  /* Two GPUs: the one with the monitor is first in the unlock and last to be connected. */
  Fresh(L'U'); m.gpus = 2; Run();
  CHECK(Steps("FOUCCKfWH") && m.last_connected == (EFI_HANDLE)(UINTN)0x201);
  /* The second one fails: the monitor is connected first, so the message can be read. */
  Fresh(L'U'); m.gpus = 2; m.unlock = EFI_NOT_READY; m.mutated = TRUE; m.failed = 1; Run();
  CHECK(Steps("FOUCCH") && m.first_connected == (EFI_HANDLE)(UINTN)0x201);

  if (failures) printf("test_app: %d FAILED\n", failures);
  else printf("test_app: all checks passed\n");
  return failures != 0;
}
