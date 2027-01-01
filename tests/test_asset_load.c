/* SPDX-License-Identifier: GPL-2.0-only */
/* MSVC host test for GuBootLoadAssets() in src/boot_io.c: a damaged file is read again and then taken from another
 * drive (issue #147). Run with tests/Run-MsvcHostTests.ps1. */
#include "../src/boot_io.c"

int printf(const char *, ...);
int _vsnprintf(char *, size_t, const char *, va_list);
#pragma comment(lib, "legacy_stdio_definitions.lib")
void *malloc(size_t);
void free(void *);
char *strstr(const char *, const char *);

GU_PLATFORM Gu;
GU_ASSET GuAssets[GU_ASSET_COUNT];
static char Said[4096];
size_t GuFormatV(char *d, size_t c, const char *f, va_list a) {
  size_t at = strlen(Said);
  (void)d; (void)c;
  _vsnprintf(Said + at, sizeof(Said) - at, f, a);
  return 0;
}
static int Blocks;
VOID *GuAlloc(size_t n) { Blocks++; return malloc(n); }
VOID GuFree(VOID *p) { if (p) { Blocks--; free(p); } }
BOOLEAN GuCsmAutoOnSecondary(EFI_SYSTEM_TABLE *t) { (void)t; return FALSE; }
BOOLEAN GuIsUnlocked(VOID) { return FALSE; }
BOOLEAN GuUnlockIsCsmVideo(EFI_HANDLE pci) { (void)pci; return FALSE; }
EFI_STATUS GuAcpiRefreshShadowChain(GU_ACPI_SHADOW_REFRESH_INFO *i) { (void)i; return EFI_SUCCESS; }
EFI_STATUS GuAcpiInstallEbsHook(EFI_SYSTEM_TABLE *t) { (void)t; return EFI_SUCCESS; }
EFI_STATUS GuAcpiUninstallEbsHook(EFI_SYSTEM_TABLE *t) { (void)t; return EFI_SUCCESS; }
UINT32 GuAcpiApplyShadowConfigTable(VOID) { return 0; }
UINT32 GuAcpiRestoreConfigTable(VOID) { return 0; }

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

/* Three drives: 0 is the one the program started from. Each has the same four files. */
enum { DRIVES = 3, FILES = 4, BYTES = 2000000 };
static const CHAR16 *const Paths[FILES] = {L"\\X\\a.bin", L"\\X\\b.bin", L"\\X\\gsp.bin", L"\\Y\\gsp.bin"};
typedef struct { EFI_FILE_PROTOCOL f; int drive, file; UINTN at; } OPEN;
typedef struct { EFI_SIMPLE_FILE_SYSTEM_PROTOCOL fs; EFI_FILE_PROTOCOL root; } DRIVE;
static DRIVE Drives[DRIVES];
/* 0 = intact, 1 = missing, 2 = one wrong byte, 3 = one wrong byte only at the first read */
static int State[DRIVES][FILES], Reads[DRIVES][FILES], OpenFiles;
static UINT8 Content(int file, UINTN at) { return (UINT8)(at * 31U + (UINTN)(file == 3 ? 2 : file) * 7U + (at >> 9)); }

static EFI_STATUS EFIAPI FileRead(EFI_FILE_PROTOCOL *This, UINTN *n, VOID *to) {
  OPEN *o = (OPEN *)This;
  if (*n > BYTES - o->at) *n = BYTES - o->at;
  for (UINTN k = 0; k < *n; k++) ((UINT8 *)to)[k] = Content(o->file, o->at + k);
  int state = State[o->drive][o->file];
  if ((state == 2 || (state == 3 && Reads[o->drive][o->file] == 1)) && o->at <= 1500000 && 1500000 < o->at + *n)
    ((UINT8 *)to)[1500000 - o->at] ^= 1;
  o->at += *n;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI FileInfo(EFI_FILE_PROTOCOL *This, EFI_GUID *g, UINTN *n, VOID *to) {
  (void)This; (void)g;
  memset(to, 0, sizeof(EFI_FILE_INFO));
  ((EFI_FILE_INFO *)to)->FileSize = BYTES;
  *n = sizeof(EFI_FILE_INFO);
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI FileClose(EFI_FILE_PROTOCOL *This) { OpenFiles--; free(This); return EFI_SUCCESS; }
static EFI_STATUS EFIAPI LogWrite(EFI_FILE_PROTOCOL *This, UINTN *n, VOID *b) { (void)This; (void)n; (void)b; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI LogFlush(EFI_FILE_PROTOCOL *This) { (void)This; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI RootClose(EFI_FILE_PROTOCOL *This) { (void)This; return EFI_SUCCESS; }
static int same(const CHAR16 *a, const CHAR16 *b) { while (*a && *a == *b) { a++; b++; } return *a == *b; }
static EFI_STATUS EFIAPI RootOpen(EFI_FILE_PROTOCOL *This, EFI_FILE_PROTOCOL **out, CHAR16 *name, UINT64 mode, UINT64 attr) {
  (void)attr;
  CHECK(mode == EFI_FILE_MODE_READ);
  for (int d = 0; d < DRIVES; d++) for (int f = 0; f < FILES; f++) {
    if (This != &Drives[d].root || !same(name, Paths[f]) || State[d][f] == 1) continue;
    OPEN *o = malloc(sizeof(*o));
    memset(o, 0, sizeof(*o));
    o->drive = d; o->file = f;
    o->f.Read = FileRead; o->f.GetInfo = FileInfo; o->f.Close = FileClose;
    Reads[d][f]++; OpenFiles++;
    *out = &o->f;
    return EFI_SUCCESS;
  }
  return EFI_NOT_FOUND;
}
static EFI_STATUS EFIAPI VolumeOpen(EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *This, EFI_FILE_PROTOCOL **root) {
  *root = &((DRIVE *)This)->root;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI Locate(EFI_LOCATE_SEARCH_TYPE t, EFI_GUID *g, VOID *k, UINTN *n, EFI_HANDLE **h) {
  (void)t; (void)g; (void)k;
  *h = malloc(sizeof(EFI_HANDLE) * DRIVES);
  for (int d = 0; d < DRIVES; d++) (*h)[d] = &Drives[d];
  *n = DRIVES;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI Handle(EFI_HANDLE h, EFI_GUID *g, VOID **out) { (void)g; *out = &((DRIVE *)h)->fs; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI Pool(VOID *p) { free(p); return EFI_SUCCESS; }

static char Hashes[FILES][65];
static GU_ARCH_ASSETS Arch;
const GU_ARCH_ASSETS *GuGetArchAssets(VOID) { return &Arch; }
static BOOLEAN Intact(void) {
  for (int i = 0; i < 3; i++) {
    const UINT8 *p = GuAssets[i].firmware.data;
    if (!p || GuAssets[i].firmware.size != BYTES || !GuHashMatches(p, BYTES, Hashes[i])) return FALSE;
  }
  return TRUE;
}
static EFI_STATUS Load(void) {
  Said[0] = 0;
  memset(Reads, 0, sizeof(Reads));
  EFI_STATUS s = GuBootLoadAssets();
  CHECK(OpenFiles == 0);
  return s;
}
static void Drop(void) {
  for (int i = 0; i < GU_ASSET_COUNT; i++) { GuFree((VOID *)GuAssets[i].firmware.data); memset(&GuAssets[i], 0, sizeof(GuAssets[i])); }
  CHECK(Blocks == 0);
  memset(State, 0, sizeof(State));
}

int main(void) {
  static UINT8 buffer[BYTES];
  static const char *const names[3] = {"a.bin", "b.bin", "gsp.bin"};
  for (int f = 0; f < 3; f++) {
    UINT8 sum[32];
    for (UINTN k = 0; k < BYTES; k++) buffer[k] = Content(f, k);
    GuSha256(buffer, BYTES, sum);
    for (int i = 0; i < 32; i++) { Hashes[f][i * 2] = "0123456789abcdef"[sum[i] >> 4]; Hashes[f][i * 2 + 1] = "0123456789abcdef"[sum[i] & 15]; }
    GU_ASSET_ENTRY e = {Paths[f], names[f], Hashes[f], BYTES};
    memcpy((void *)&Arch.entries[f], &e, sizeof(e));
  }
  Arch.arch_name = "Test"; Arch.alt_gsp_path = Paths[3];
  for (int d = 0; d < DRIVES; d++) { Drives[d].fs.OpenVolume = VolumeOpen; Drives[d].root.Open = RootOpen; Drives[d].root.Close = RootClose; }
  static EFI_BOOT_SERVICES bs;
  static EFI_SYSTEM_TABLE st;
  bs.LocateHandleBuffer = Locate; bs.HandleProtocol = Handle; bs.FreePool = Pool;
  st.BootServices = &bs;
  static EFI_FILE_PROTOCOL log;
  log.Write = LogWrite; log.Flush = LogFlush;
  Log = &log; Table = &st; Root = &Drives[0].root; OwnVolume = &Drives[0];

  /* Everything is fine: each file is read once, and no other drive is touched. */
  CHECK(Load() == EFI_SUCCESS && Intact() && !strstr(Said, "damaged"));
  CHECK(Reads[0][0] == 1 && Reads[0][1] == 1 && Reads[0][2] == 1 && Reads[0][3] == 0 && Reads[1][0] == 0);
  CHECK(!GuAssets[3].name && !GuAssets[3].firmware.data);
  /* A second load releases the first one. */
  CHECK(Load() == EFI_SUCCESS && Blocks == 3);
  Drop();

  /* A bad read that is fine the second time. */
  State[0][1] = 3;
  CHECK(Load() == EFI_SUCCESS && Intact() && Reads[0][1] == 2 && Reads[1][1] == 0);
  CHECK(strstr(Said, "b.bin is damaged") && strstr(Said, "intact copy of b.bin"));
  Drop();

  /* Issue #147: the file on the own drive is damaged. The next drive has it damaged too, the last one has it intact. */
  State[0][0] = 2; State[1][0] = 2;
  CHECK(Load() == EFI_SUCCESS && Intact() && Reads[2][0] == 1);
  Drop();

  /* The large file can be in the folder of the other cards. */
  State[0][2] = 2;
  CHECK(Load() == EFI_SUCCESS && Intact() && Reads[0][3] == 1 && Reads[1][2] == 0);
  Drop();

  /* No intact copy anywhere: the log names the file, also if the last drive does not have it at all. */
  State[0][1] = 2; State[1][1] = 1; State[2][1] = 1;
  CHECK(Load() == EFI_CRC_ERROR && !GuAssets[1].firmware.data);
  CHECK(strstr(Said, "Asset load failed: b.bin (Test) is damaged and there is no intact copy"));
  Drop();

  /* A missing file is not a damaged one. */
  for (int d = 0; d < DRIVES; d++) State[d][1] = 1;
  CHECK(Load() == EFI_NOT_FOUND && strstr(Said, "Asset load failed: b.bin (Test)\n") && !strstr(Said, "damaged"));
  Drop();

  if (failures) { printf("test_asset_load: %d failure(s)\n", failures); return 1; }
  printf("test_asset_load: PASS\n");
  return 0;
}
