/* SPDX-License-Identifier: GPL-2.0-only */
/* MSVC host test for the Windows volume selection in src/boot_io.c:
 * bootmgfw.efi ranking, BootOrder preference and device-path bounds.
 * Run with tests/Run-MsvcHostTests.ps1. */
#include "../src/boot_io.c"

static BOOLEAN MockProvenOtherConsole;
BOOLEAN GuCsmAutoOnSecondary(EFI_SYSTEM_TABLE *t) {
  return t == Table && MockProvenOtherConsole;
}

int printf(const char *, ...);
int strncmp(const char *, const char *, size_t);

GU_PLATFORM Gu;
GU_ASSET GuAssets[GU_ASSET_COUNT];
/* The last log line that says why the setup from Windows stopped. */
static const char *MockStopLine;
size_t GuFormatV(char *d, size_t c, const char *f, va_list a) {
  (void)d; (void)c; (void)a;
  if (!strncmp(f, "Setup from Windows: stopped", 27)) MockStopLine = f;
  return 0;
}
BOOLEAN GuAssetsValid(VOID) { return TRUE; }
static BOOLEAN MockUnlocked, MockCsmAfter;
BOOLEAN GuIsUnlocked(VOID) { return MockUnlocked; }
BOOLEAN GuUnlockIsCsmVideo(EFI_HANDLE pci) { (void)pci; return MockCsmAfter; }
const GU_ARCH_ASSETS *GuGetArchAssets(VOID) { return NULL; }
VOID *GuAlloc(size_t n) { (void)n; return NULL; }
VOID GuFree(VOID *p) { (void)p; }
EFI_STATUS GuAcpiRefreshShadowChain(GU_ACPI_SHADOW_REFRESH_INFO *RefreshInfo) { (void)RefreshInfo; return EFI_SUCCESS; }
EFI_STATUS GuAcpiInstallEbsHook(EFI_SYSTEM_TABLE *SystemTable) { (void)SystemTable; return EFI_SUCCESS; }
EFI_STATUS GuAcpiUninstallEbsHook(EFI_SYSTEM_TABLE *SystemTable) { (void)SystemTable; return EFI_SUCCESS; }
UINT32 GuAcpiApplyShadowConfigTable(VOID) { return 0; }
UINT32 GuAcpiRestoreConfigTable(VOID) { return 0; }

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

typedef struct { const CHAR16 *name; UINT8 data[256]; UINTN size; } VAR;
static VAR Vars[8];
static int nvars;
static int weq(const CHAR16 *a, const CHAR16 *b) { while (*a && *a == *b) { a++; b++; } return *a == *b; }

static UINTN MockKeyReadCalls = 0;
static UINTN MockKeyUnregCalls = 0;
static UINTN MockKeyRegCount = 0;
static UINTN MockKeySetupCbCalls = 0;
static EFI_KEY_NOTIFY_FUNCTION MockKeyRegFn[16];
static UINT16 MockKeyRegScan[16];
static EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL MockKeyEx;

static EFI_STATUS EFIAPI MockKeyReadNever(EFI_SIMPLE_TEXT_INPUT_PROTOCOL *This, EFI_INPUT_KEY *Key) {
  (void)This; (void)Key;
  MockKeyReadCalls++;
  return EFI_NOT_READY;
}
static EFI_STATUS EFIAPI MockKeyRegister(EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL *This, EFI_KEY_DATA *KeyData,
                                         EFI_KEY_NOTIFY_FUNCTION Fn, VOID **NotifyHandle) {
  (void)This;
  if (MockKeyRegCount >= 16U) return EFI_OUT_OF_RESOURCES;
  MockKeyRegFn[MockKeyRegCount] = Fn;
  MockKeyRegScan[MockKeyRegCount] = KeyData->Key.ScanCode;
  MockKeyRegCount++;
  *NotifyHandle = (VOID *)(UINTN)MockKeyRegCount;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockKeyUnregister(EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL *This, VOID *NotifyHandle) {
  (void)This; (void)NotifyHandle;
  MockKeyUnregCalls++;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockKeyHandleEx(EFI_HANDLE Handle, EFI_GUID *Proto, VOID **Iface) {
  (void)Handle;
  if (Proto && memcmp(Proto, &SimpleTextInExGuid, sizeof(EFI_GUID)) == 0) {
    *Iface = &MockKeyEx;
    return EFI_SUCCESS;
  }
  return EFI_UNSUPPORTED;
}
static EFI_STATUS EFIAPI MockKeyGetOsInd(CHAR16 *Name, EFI_GUID *Guid, UINT32 *Attrs, UINTN *Size, VOID *Data) {
  (void)Guid; (void)Attrs;
  if (weq(Name, L"OsIndications") && *Size >= sizeof(UINT64)) {
    UINT64 v = 1ULL;
    memcpy(Data, &v, sizeof(v));
    *Size = sizeof(v);
    return EFI_SUCCESS;
  }
  return EFI_NOT_FOUND;
}
static VOID MockKeyOnSetupCb(VOID) { MockKeySetupCbCalls++; }
static EFI_STATUS EFIAPI GetVar(CHAR16 *n, EFI_GUID *g, UINT32 *a, UINTN *s, VOID *d) {
  (void)g; (void)a;
  for (int i = 0; i < nvars; i++)
    if (weq(Vars[i].name, n)) {
      if (*s < Vars[i].size) return EFI_BUFFER_TOO_SMALL;
      memcpy(d, Vars[i].data, Vars[i].size);
      *s = Vars[i].size;
      return EFI_SUCCESS;
    }
  return EFI_NOT_FOUND;
}
/* [HD node with signature][End] */
static void hd(UINT8 *o, UINT8 sig) {
  HARDDRIVE_DEVICE_PATH *h = (HARDDRIVE_DEVICE_PATH *)o;
  memset(h, 0, sizeof(*h));
  o[0] = MEDIA_DEVICE_PATH; o[1] = MEDIA_HARDDRIVE_DP; o[2] = (UINT8)sizeof(*h);
  h->Signature[0] = sig; h->SignatureType = 2;
  o[sizeof(*h)] = 0x7f; o[sizeof(*h) + 1] = 0xff; o[sizeof(*h) + 2] = 4; o[sizeof(*h) + 3] = 0;
}
static void boot_order(const UINT16 *o, UINTN n) {
  VAR *v = &Vars[nvars++];
  v->name = L"BootOrder"; memcpy(v->data, o, n * 2); v->size = n * 2;
}
static void option(const CHAR16 *name, UINT8 active, UINT8 sig, UINT16 bogus_len) {
  VAR *v = &Vars[nvars++];
  UINTN list = sizeof(HARDDRIVE_DEVICE_PATH) + 4;
  UINT16 len = bogus_len ? bogus_len : (UINT16)list;
  v->name = name; memset(v->data, 0, sizeof(v->data));
  v->data[0] = active;
  v->data[4] = (UINT8)len; v->data[5] = (UINT8)(len >> 8);
  v->data[6] = 'W'; /* description "W" + NUL */
  hd(v->data + 10, sig);
  v->size = 10 + list;
}

static EFI_HANDLE mock_drv_vol = (EFI_HANDLE)(UINTN)0x7001;
static EFI_HANDLE mock_drv_img = (EFI_HANDLE)(UINTN)0x7002;
static UINT8 mock_hd_path[] = {
  MEDIA_DEVICE_PATH, MEDIA_HARDDRIVE_DP, sizeof(HARDDRIVE_DEVICE_PATH), 0,
  1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
  0x7f, 0xff, 4, 0
};
typedef struct { CHAR16 name[16]; BOOLEAN is_dir; BOOLEAN alive; } MOCK_ENTRY;
static MOCK_ENTRY MockEntries[256];
static UINTN MockReadCursor;
static EFI_FILE_PROTOCOL MockRootDir;
static EFI_FILE_PROTOCOL MockUnlockDir;
static EFI_FILE_PROTOCOL MockOpenFiles[8];

static int MockNameEqNoCase(const CHAR16 *a, const CHAR16 *b) {
  while (*a && GuUpperAscii(*a) == GuUpperAscii(*b)) { a++; b++; }
  return GuUpperAscii(*a) == GuUpperAscii(*b);
}
static const CHAR16 *SkipLeadingSlash(const CHAR16 *p) {
  while (*p == L'\\') p++;
  return p;
}
static EFI_STATUS EFIAPI MockFileClose(EFI_FILE_PROTOCOL *This) { (void)This; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI MockFileWrite(EFI_FILE_PROTOCOL *This, UINTN *Sz, VOID *Buf) { (void)This; (void)Sz; (void)Buf; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI MockFileFlush(EFI_FILE_PROTOCOL *This) { (void)This; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI MockFileSetPos(EFI_FILE_PROTOCOL *This, UINT64 Pos) { (void)This; if (Pos == 0) MockReadCursor = 0; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI MockFileDelete(EFI_FILE_PROTOCOL *This) {
  UINTN idx = (UINTN)(This - MockOpenFiles);
  for (UINTN i = 0; i < 256; i++) {
    if (MockEntries[i].alive && (UINTN)MockEntries[i].name[15] == idx) {
      MockEntries[i].alive = FALSE;
      MockEntries[i].name[15] = 0;
      break;
    }
  }
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockFileDeleteFails(EFI_FILE_PROTOCOL *This) { (void)This; return EFI_WARN_DELETE_FAILURE; }
static EFI_STATUS EFIAPI MockDirRead(EFI_FILE_PROTOCOL *This, UINTN *BufSize, VOID *Buf) {
  (void)This;
  while (MockReadCursor < 256 && !MockEntries[MockReadCursor].alive) MockReadCursor++;
  if (MockReadCursor >= 256) { *BufSize = 0; return EFI_SUCCESS; }
  MOCK_ENTRY *e = &MockEntries[MockReadCursor++];
  UINTN nchars = GuStrLen(e->name) + 1U;
  UINTN needed = OFFSET_OF(EFI_FILE_INFO, FileName) + nchars * sizeof(CHAR16);
  if (*BufSize < needed) { *BufSize = needed; return EFI_BUFFER_TOO_SMALL; }
  EFI_FILE_INFO *fi = (EFI_FILE_INFO *)Buf;
  memset(fi, 0, needed);
  fi->Size = needed;
  fi->Attribute = e->is_dir ? EFI_FILE_DIRECTORY : 0;
  GuStrCopy(fi->FileName, nchars, e->name);
  *BufSize = needed;
  return EFI_SUCCESS;
}
static const char *MockLangCfgData = NULL;
static UINTN MockLangCfgCursor = 0U;
static EFI_FILE_PROTOCOL MockLangCfgFile;

static EFI_STATUS EFIAPI MockLangCfgRead(EFI_FILE_PROTOCOL *This, UINTN *Size, VOID *Buf) {
  (void)This;
  if (!Size || !Buf || !MockLangCfgData) return EFI_DEVICE_ERROR;
  UINTN avail = strlen(MockLangCfgData);
  UINTN rem = (MockLangCfgCursor < avail) ? (avail - MockLangCfgCursor) : 0U;
  UINTN copy = (*Size < rem) ? *Size : rem;
  if (copy > 0U) memcpy(Buf, MockLangCfgData + MockLangCfgCursor, copy);
  MockLangCfgCursor += copy;
  *Size = copy;
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI MockDirOpen(EFI_FILE_PROTOCOL *This, EFI_FILE_PROTOCOL **NewH,
                                     CHAR16 *FileName, UINT64 Mode, UINT64 Attr) {
  (void)Attr;
  const CHAR16 *clean = SkipLeadingSlash(FileName);
  if (This == &MockRootDir) {
    if (MockNameEqNoCase(clean, L"GPU-UNLOCK")) { *NewH = &MockUnlockDir; MockReadCursor = 0; return EFI_SUCCESS; }
    if (!memcmp(clean, L"GPU-UNLOCK\\", 11U * sizeof(CHAR16)))
      return MockDirOpen(&MockUnlockDir, NewH, FileName + (clean - FileName) + 11, Mode, Attr);
    if (MockLangCfgData && MockNameEqNoCase(clean, L"EFI\\BOOT\\lang.cfg")) {
      memset(&MockLangCfgFile, 0, sizeof(MockLangCfgFile));
      MockLangCfgFile.Read = MockLangCfgRead;
      MockLangCfgFile.Close = MockFileClose;
      MockLangCfgCursor = 0U;
      *NewH = &MockLangCfgFile;
      return EFI_SUCCESS;
    }
    return EFI_NOT_FOUND;
  }
  for (UINTN i = 0; i < 256; i++) {
    if (MockEntries[i].alive && MockNameEqNoCase(MockEntries[i].name, clean)) {
      MockEntries[i].name[15] = (CHAR16)(i & 7U);
      *NewH = &MockOpenFiles[i & 7U];
      return EFI_SUCCESS;
    }
  }
  if (Mode & EFI_FILE_MODE_CREATE) {
    for (UINTN i = 0; i < 256; i++) {
      if (!MockEntries[i].alive) {
        memset(&MockEntries[i], 0, sizeof(MockEntries[i]));
        MockEntries[i].alive = TRUE;
        GuStrCopy(MockEntries[i].name, 15, clean);
        MockEntries[i].name[15] = (CHAR16)(i & 7U);
        *NewH = &MockOpenFiles[i & 7U];
        return EFI_SUCCESS;
      }
    }
    return EFI_OUT_OF_RESOURCES;
  }
  return EFI_NOT_FOUND;
}
static EFI_STATUS EFIAPI MockOpenVol(EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *This, EFI_FILE_PROTOCOL **R) {
  (void)This; *R = &MockRootDir; return EFI_SUCCESS;
}
static EFI_LOADED_IMAGE_PROTOCOL MockLogImg;
static EFI_SIMPLE_FILE_SYSTEM_PROTOCOL MockLogFs;
static EFI_BOOT_SERVICES MockLogBs;
static EFI_SYSTEM_TABLE MockLogSt;
static EFI_STATUS EFIAPI MockLogHandleProto(EFI_HANDLE H, EFI_GUID *P, VOID **I) {
  if (H == mock_drv_img && memcmp(P, &LoadedGuid, sizeof(EFI_GUID)) == 0) { *I = &MockLogImg; return EFI_SUCCESS; }
  if (H == mock_drv_vol && memcmp(P, &PathGuid, sizeof(EFI_GUID)) == 0) { *I = mock_hd_path; return EFI_SUCCESS; }
  if (H == mock_drv_vol && memcmp(P, &FsGuid, sizeof(EFI_GUID)) == 0) { *I = &MockLogFs; return EFI_SUCCESS; }
  return EFI_UNSUPPORTED;
}
static EFI_STATUS EFIAPI MockSetWatchdog(UINTN T, UINT64 C, UINTN D, CHAR16 *Data) {
  (void)T; (void)C; (void)D; (void)Data; return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockFreshRequest(EFI_FILE_PROTOCOL *file, UINTN *bytes, VOID *buf) {
  (void)file; (void)buf; *bytes = 0;
  return EFI_SUCCESS;
}
static VOID InitMockLogFs(VOID) {
  memset(MockEntries, 0, sizeof(MockEntries));
  MockReadCursor = 0;
  memset(&MockRootDir, 0, sizeof(MockRootDir));
  memset(&MockUnlockDir, 0, sizeof(MockUnlockDir));
  memset(MockOpenFiles, 0, sizeof(MockOpenFiles));
  MockRootDir.Open = MockDirOpen; MockRootDir.Close = MockFileClose;
  MockUnlockDir.Open = MockDirOpen; MockUnlockDir.Close = MockFileClose;
  MockUnlockDir.Read = MockDirRead; MockUnlockDir.SetPosition = MockFileSetPos;
  for (UINTN i = 0; i < 8; i++) {
    MockOpenFiles[i].Read = MockFreshRequest;
    MockOpenFiles[i].Close = MockFileClose; MockOpenFiles[i].Delete = MockFileDelete;
    MockOpenFiles[i].Write = MockFileWrite; MockOpenFiles[i].Flush = MockFileFlush;
  }
  memset(&MockLogImg, 0, sizeof(MockLogImg)); MockLogImg.DeviceHandle = mock_drv_vol;
  memset(&MockLogFs, 0, sizeof(MockLogFs)); MockLogFs.OpenVolume = MockOpenVol;
  memset(&MockLogBs, 0, sizeof(MockLogBs));
  MockLogBs.HandleProtocol = MockLogHandleProto; MockLogBs.SetWatchdogTimer = MockSetWatchdog;
  memset(&MockLogSt, 0, sizeof(MockLogSt)); MockLogSt.BootServices = &MockLogBs;
  Table = NULL; Self = NULL; OwnVolume = NULL; Root = NULL; Log = NULL;
}
static VOID SeedRunEntry(const CHAR16 *name) {
  for (UINTN i = 0; i < 256; i++) {
    if (!MockEntries[i].alive) {
      memset(&MockEntries[i], 0, sizeof(MockEntries[i]));
      MockEntries[i].alive = TRUE;
      GuStrCopy(MockEntries[i].name, 15, name);
      return;
    }
  }
}
static UINTN CountAliveRunLogs(VOID) {
  UINTN c = 0;
  for (UINTN i = 0; i < 256; i++)
    if (MockEntries[i].alive && ParseRunLogNumber(MockEntries[i].name) > 0) c++;
  return c;
}
static BOOLEAN HasAliveEntry(const CHAR16 *name) {
  for (UINTN i = 0; i < 256; i++)
    if (MockEntries[i].alive && MockNameEqNoCase(MockEntries[i].name, name)) return TRUE;
  return FALSE;
}

static UINTN MockGopFillCalls, MockGopBufCalls, MockGopOobCalls;
/* The picture, if a test wants to look at it. */
static UINT32 *MockScreen;
static UINTN MockConOutClears, MockConOutSayCalls, MockGopKeyPos;
static CHAR16 MockGopKeys[24];
static UINTN MockGopStallTicks;
static EFI_HANDLE MockGopConHandle = (EFI_HANDLE)(UINTN)0x7009;
static EFI_GRAPHICS_OUTPUT_MODE_INFORMATION MockGopInfo;
static EFI_GRAPHICS_OUTPUT_PROTOCOL_MODE MockGopMode;
static EFI_GRAPHICS_OUTPUT_PROTOCOL MockGopProto;

static EFI_STATUS EFIAPI MockGopBlt(
    EFI_GRAPHICS_OUTPUT_PROTOCOL *This, EFI_GRAPHICS_OUTPUT_BLT_PIXEL *BltBuffer,
    EFI_GRAPHICS_OUTPUT_BLT_OPERATION BltOperation, UINTN SourceX, UINTN SourceY,
    UINTN DestinationX, UINTN DestinationY, UINTN Width, UINTN Height, UINTN Delta) {
  (void)SourceX; (void)SourceY;
  if (!This || !This->Mode || !This->Mode->Info || !BltBuffer) return EFI_INVALID_PARAMETER;
  UINT32 h = This->Mode->Info->HorizontalResolution, v = This->Mode->Info->VerticalResolution;
  if (DestinationX + Width > h || DestinationY + Height > v) MockGopOobCalls++;
  for (UINTN y = 0; MockScreen && y < Height && DestinationY + y < v; y++)
    for (UINTN x = 0; x < Width && DestinationX + x < h; x++) {
      const EFI_GRAPHICS_OUTPUT_BLT_PIXEL *p =
          BltOperation == EfiBltVideoFill ? BltBuffer : &BltBuffer[y * Width + x];
      MockScreen[(DestinationY + y) * h + DestinationX + x] =
          (UINT32)p->Red << 16 | (UINT32)p->Green << 8 | p->Blue;
    }
  if (BltOperation == EfiBltVideoFill) MockGopFillCalls++;
  else if (BltOperation == EfiBltBufferToVideo) {
    if (Delta != Width * sizeof(EFI_GRAPHICS_OUTPUT_BLT_PIXEL)) MockGopOobCalls++;
    MockGopBufCalls++;
  }
  return EFI_SUCCESS;
}
/* What is in a row of the block, without the second half of wide letters. */
static const CHAR16 *BlockRow(UINT32 row) {
  static CHAR16 line[GU_GOP_CON_COLS + 1U];
  UINTN n = 0;
  for (UINTN k = 0; GopCon.rows[row][k]; k++)
    if (GopCon.rows[row][k] != GU_GOP_WIDE_TRAIL) line[n++] = GopCon.rows[row][k];
  line[n] = L'\0';
  return line;
}
/* One letter for each row: . empty, t title, g green, r red, w white, * any color, = goes on with the text. */
static BOOLEAN BlockIs(const char *want) {
  char is[GU_GOP_CON_ROWS + 1U];
  BOOLEAN same = TRUE;
  for (UINT32 r = 0; r < GU_GOP_CON_ROWS; r++) {
    const CHAR16 *line = BlockRow(r);
    UINT32 color = GuGopPickLineColor(GopCon.rows[r]); /* the row as it is drawn */
    is[r] = !line[0] ? '.' : r >= 2U && r <= 4U ? 't' : color == GU_GOP_GREEN ? 'g' : color == GU_GOP_RED ? 'r' : 'w';
    if (want[r] != is[r] && !((want[r] == '*' || want[r] == '=') && line[0])) same = FALSE;
  }
  is[GU_GOP_CON_ROWS] = 0;
  if (!same) printf("  block is %s, expected %s\n", is, want);
  return same;
}
static UINTN MockConsoleLookups, MockCursorChanges, MockFailOutputAt, MockPauses;
static BOOLEAN MockWatchFlag, MockFlagReadFailed, MockFresh;
static EFI_STATUS EFIAPI MockUpdateRead(EFI_FILE_PROTOCOL *file, UINTN *bytes, VOID *buf) {
  (void)file;
  if (MockFlagReadFailed) return EFI_DEVICE_ERROR;
  const CHAR8 *data = MockFresh ? "One installation" : "GU-TEXT-UPDATE\r\n";
  CHECK(*bytes == 14);
  if (*bytes > 14) return EFI_BAD_BUFFER_SIZE;
  memcpy(buf, data, *bytes);
  return EFI_SUCCESS;
}
static const CHAR8 *MockAttempt;
static EFI_STATUS EFIAPI MockAttemptRead(EFI_FILE_PROTOCOL *file, UINTN *bytes, VOID *buf) {
  (void)file;
  UINTN n = 0;
  if (!MockAttempt) return EFI_DEVICE_ERROR;
  while (n < *bytes && MockAttempt[n]) n++;
  memcpy(buf, MockAttempt, n);
  *bytes = n;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockGopHandleProto(EFI_HANDLE H, EFI_GUID *G, VOID **Out) {
  EFI_GUID gop_guid = EFI_GRAPHICS_OUTPUT_PROTOCOL_GUID;
  if (H == MockGopConHandle && G && memcmp(G, &gop_guid, sizeof(gop_guid)) == 0) {
    MockConsoleLookups++;
    *Out = &MockGopProto; return EFI_SUCCESS;
  }
  return EFI_UNSUPPORTED;
}
static EFI_STATUS EFIAPI MockGopStall(UINTN us) {
  if (us == 100000U) MockGopStallTicks++;
  if (us == 1000000U) MockPauses++;
  return EFI_SUCCESS;
}
static UINTN MockGopStallUntilKey = 0U;

static EFI_STATUS EFIAPI MockGopReadKey(EFI_SIMPLE_TEXT_INPUT_PROTOCOL *This, EFI_INPUT_KEY *Key) {
  (void)This;
  if (MockGopKeyPos == 1U && MockGopStallUntilKey > 0U) {
    MockGopStallUntilKey--;
    return EFI_NOT_READY;
  }
  if (MockGopKeyPos >= (sizeof(MockGopKeys) / sizeof(MockGopKeys[0])) || MockGopKeys[MockGopKeyPos] == 0) return EFI_NOT_READY;
  CHAR16 c = MockGopKeys[MockGopKeyPos++];
  Key->ScanCode = c == 27 ? SCAN_ESC : 0;
  Key->UnicodeChar = c == 27 ? 0 : c;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockGopConOutStr(EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL *This, CHAR16 *S) {
  (void)This; (void)S;
  if (MockWatchFlag) CHECK(!HasAliveEntry(L"AUTOINST.FLG"));
  MockConOutSayCalls++;
  return MockConOutSayCalls == MockFailOutputAt ? EFI_DEVICE_ERROR : EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockGopConOutClear(EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL *This) {
  (void)This; MockConOutClears++; return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockGopConOutCursorPos(EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL *This, UINTN C, UINTN R) {
  (void)This; (void)C; (void)R; return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI MockGopConOutEnableCursor(EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL *This, BOOLEAN V) {
  (void)This; (void)V; MockCursorChanges++; return EFI_SUCCESS;
}

int main(void) {
  static EFI_RUNTIME_SERVICES rs;
  static EFI_SYSTEM_TABLE st;
  static UINT8 p0[64], p1[64], p2[64];
  GU_WINDOWS_CANDIDATE c[3];
  UINTN pl = sizeof(HARDDRIVE_DEVICE_PATH) + 4;
  rs.GetVariable = GetVar; st.RuntimeServices = &rs; Table = &st;
  hd(p0, 0xA0); hd(p1, 0xB0); hd(p2, 0xC0);
  c[0] = (GU_WINDOWS_CANDIDATE){(EFI_HANDLE)(UINTN)1, (VOID *)p0, pl, 1, L"generic"}; /* bootx64.efi only */
  c[1] = (GU_WINDOWS_CANDIDATE){(EFI_HANDLE)(UINTN)2, (VOID *)p1, pl, 0, L"windows-1"};
  c[2] = (GU_WINDOWS_CANDIDATE){(EFI_HANDLE)(UINTN)3, (VOID *)p2, pl, 0, L"windows-2"};

  nvars = 0;
  CHECK(PreferredWindowsCandidate(c, 3, 0) == 1); /* no BootOrder: first bootmgfw volume */
  CHECK(PreferredWindowsCandidate(c, 3, 1) == 0); /* only the generic rank */

  { UINT16 o[2] = {5, 6}; nvars = 0; boot_order(o, 2); option(L"Boot0005", 1, 0xC0, 0); option(L"Boot0006", 1, 0xB0, 0); }
  CHECK(PreferredWindowsCandidate(c, 3, 0) == 2); /* BootOrder beats enumeration order */

  { UINT16 o[2] = {5, 6}; nvars = 0; boot_order(o, 2); option(L"Boot0005", 0, 0xC0, 0); option(L"Boot0006", 1, 0xB0, 0); }
  CHECK(PreferredWindowsCandidate(c, 3, 0) == 1); /* inactive option is skipped */

  { UINT16 o[2] = {0xA, 6}; nvars = 0; boot_order(o, 2); option(L"Boot000A", 1, 0xC0, 0); option(L"Boot0006", 1, 0xB0, 0); }
  CHECK(PreferredWindowsCandidate(c, 3, 0) == 2); /* upper-case hex variable name */

  { UINT16 o[1] = {5}; nvars = 0; boot_order(o, 1); option(L"Boot0005", 1, 0xA0, 0); }
  CHECK(PreferredWindowsCandidate(c, 3, 0) == 1); /* a lower-ranked volume is never chosen */

  { UINT16 o[1] = {5}; nvars = 0; boot_order(o, 1); option(L"Boot0005", 1, 0xC0, 9000); }
  CHECK(PreferredWindowsCandidate(c, 3, 0) == 1); /* malformed list length is ignored */

  { UINT8 bad[8] = {4, 1, 2, 0, 0, 0, 0, 0}; CHECK(FindHardDrive(bad, 8) == NULL); } /* node length < 4 */
  { UINT8 cut[8] = {4, 1, 42, 0, 0, 0, 0, 0}; CHECK(FindHardDrive(cut, 8) == NULL); } /* node past limit */

  /* PE32+ EFI application validation (including ~24 KiB VeraCrypt DcsBoot.efi, refs #23) */
  {
    static UINT8 vc[24088];
    UINTN i;
    for (i = 0; i < sizeof(vc); i++) vc[i] = 0;
    vc[0] = 'M'; vc[1] = 'Z';
    vc[0x3C] = 0x80;
    vc[0x80] = 'P'; vc[0x81] = 'E';
    vc[0x84] = 0x64; vc[0x85] = 0x86; /* IMAGE_FILE_MACHINE_AMD64 (0x8664) */
    vc[0x94] = 0xF0; vc[0x95] = 0x00; /* SizeOfOptionalHeader = 240 */
    vc[0x98] = 0x0B; vc[0x99] = 0x02; /* PE32+ Magic (0x020B) */
    vc[0xDC] = 10;                    /* IMAGE_SUBSYSTEM_EFI_APPLICATION (10) */

    CHECK(ValidateWindowsPeImage(vc, sizeof(vc)) == TRUE);
    CHECK(ValidateWindowsPeImage(vc, 4096U) == TRUE);
    CHECK(ValidateWindowsPeImage(vc, 4095U) == FALSE);
    CHECK(ValidateWindowsPeImage(NULL, sizeof(vc)) == FALSE);
    CHECK(ValidateWindowsPeImage(vc, 33554433U) == FALSE);

    vc[0] = 'X'; CHECK(ValidateWindowsPeImage(vc, sizeof(vc)) == FALSE); vc[0] = 'M';
    vc[0x80] = 'X'; CHECK(ValidateWindowsPeImage(vc, sizeof(vc)) == FALSE); vc[0x80] = 'P';
    vc[0x84] = 0x4C; vc[0x85] = 0x01; CHECK(ValidateWindowsPeImage(vc, sizeof(vc)) == FALSE);
    vc[0x84] = 0x64; vc[0x85] = 0x86;
    vc[0x98] = 0x0B; vc[0x99] = 0x01; CHECK(ValidateWindowsPeImage(vc, sizeof(vc)) == FALSE);
    vc[0x98] = 0x0B; vc[0x99] = 0x02;
    vc[0xDC] = 2; CHECK(ValidateWindowsPeImage(vc, sizeof(vc)) == FALSE);
    vc[0xDC] = 10;
    vc[0x94] = 64; CHECK(ValidateWindowsPeImage(vc, sizeof(vc)) == FALSE);
    vc[0x94] = 0xF0;
    vc[0x3C] = 0x20; CHECK(ValidateWindowsPeImage(vc, sizeof(vc)) == FALSE);
    vc[0x3C] = 0xFF; vc[0x3D] = 0xFF; vc[0x3E] = 0xFF; vc[0x3F] = 0x7F;
    CHECK(ValidateWindowsPeImage(vc, sizeof(vc)) == FALSE);
  }

  /* UEFI Boot Log rotation (max 50 RUNxxxx.TXT files + wraparound 9999 -> 1) */
  {
    CHAR16 tmp[12];
    CHECK(ParseRunLogNumber(L"RUN0001.TXT") == 1U);
    CHECK(ParseRunLogNumber(L"run9999.txt") == 9999U);
    CHECK(ParseRunLogNumber(L"RUN0000.TXT") == 0U);
    CHECK(ParseRunLogNumber(L"ATTEMPT.FLG") == 0U);
    CHECK(ParseRunLogNumber(L"RUN0001.TXT2") == 0U);
    FormatRunLogName(42U, tmp);
    CHECK(MockNameEqNoCase(tmp, L"RUN0042.TXT"));

    /* 1. Empty directory -> opens RUN0001.TXT */
    InitMockLogFs();
    CHECK(GuBootOpen(mock_drv_img, &MockLogSt) == EFI_SUCCESS);
    CHECK(GuBootLogOpen() == TRUE);
    CHECK(MockNameEqNoCase(GuBootGetLogPath(), L"\\GPU-UNLOCK\\RUN0001.TXT"));
    CHECK(CountAliveRunLogs() == 1U);
    CHECK(GuBootClose() == EFI_SUCCESS);

    /* 2. 55 existing logs + ATTEMPT.FLG + README.TXT -> prunes 1..6, keeps 7..55 + creates RUN0056.TXT (total 50) */
    InitMockLogFs();
    SeedRunEntry(L"ATTEMPT.FLG");
    SeedRunEntry(L"README.TXT");
    for (UINTN n = 1; n <= 55; n++) { FormatRunLogName(n, tmp); SeedRunEntry(tmp); }
    CHECK(GuBootOpen(mock_drv_img, &MockLogSt) == EFI_SUCCESS);
    CHECK(MockNameEqNoCase(GuBootGetLogPath(), L"\\GPU-UNLOCK\\RUN0056.TXT"));
    CHECK(CountAliveRunLogs() == 50U);
    CHECK(!HasAliveEntry(L"RUN0001.TXT"));
    CHECK(!HasAliveEntry(L"RUN0006.TXT"));
    CHECK(HasAliveEntry(L"RUN0007.TXT"));
    CHECK(HasAliveEntry(L"RUN0056.TXT"));
    CHECK(HasAliveEntry(L"ATTEMPT.FLG"));
    CHECK(HasAliveEntry(L"README.TXT"));
    CHECK(GuBootClose() == EFI_SUCCESS);

    /* 3. Multi-round prune: 150 old logs -> trims down cleanly to 50 (102..151) */
    InitMockLogFs();
    for (UINTN n = 1; n <= 150; n++) { FormatRunLogName(n, tmp); SeedRunEntry(tmp); }
    CHECK(GuBootOpen(mock_drv_img, &MockLogSt) == EFI_SUCCESS);
    CHECK(MockNameEqNoCase(GuBootGetLogPath(), L"\\GPU-UNLOCK\\RUN0151.TXT"));
    CHECK(CountAliveRunLogs() == 50U);
    CHECK(!HasAliveEntry(L"RUN0101.TXT"));
    CHECK(HasAliveEntry(L"RUN0102.TXT"));
    CHECK(HasAliveEntry(L"RUN0151.TXT"));
    CHECK(GuBootClose() == EFI_SUCCESS);

    /* 4. Counter wraparound 9995..9999 + 1..48 (53 logs) -> prunes 9995..9998, creates RUN0049.TXT */
    InitMockLogFs();
    for (UINTN n = 9995; n <= 9999; n++) { FormatRunLogName(n, tmp); SeedRunEntry(tmp); }
    for (UINTN n = 1; n <= 48; n++) { FormatRunLogName(n, tmp); SeedRunEntry(tmp); }
    CHECK(GuBootOpen(mock_drv_img, &MockLogSt) == EFI_SUCCESS);
    CHECK(MockNameEqNoCase(GuBootGetLogPath(), L"\\GPU-UNLOCK\\RUN0049.TXT"));
    CHECK(CountAliveRunLogs() == 50U);
    CHECK(!HasAliveEntry(L"RUN9995.TXT"));
    CHECK(!HasAliveEntry(L"RUN9998.TXT"));
    CHECK(HasAliveEntry(L"RUN9999.TXT"));
    CHECK(HasAliveEntry(L"RUN0049.TXT"));
    CHECK(GuBootClose() == EFI_SUCCESS);
  }

  /* Scaled 2x-3x scrolling GOP console tests (menu + follow-up status + silence/unsilence) */
  {
    CHECK(GuGopConPickScale(3840U, 2160U) == 3U);
    CHECK(GuGopConPickScale(2560U, 1440U) == 2U);
    CHECK(GuGopConPickScale(1920U, 1080U) == 2U);
    CHECK(GuGopConPickScale(1280U, 720U) == 2U);
    CHECK(GuGopConPickScale(1024U, 768U) == 0U);

    static EFI_SYSTEM_TABLE gm_st;
    static EFI_BOOT_SERVICES gm_bs;
    static EFI_SIMPLE_TEXT_INPUT_PROTOCOL gm_in;
    static EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL gm_out;
    memset(&gm_st, 0, sizeof(gm_st)); memset(&gm_bs, 0, sizeof(gm_bs));
    memset(&gm_in, 0, sizeof(gm_in)); memset(&gm_out, 0, sizeof(gm_out));
    memset(&MockGopInfo, 0, sizeof(MockGopInfo)); memset(&MockGopMode, 0, sizeof(MockGopMode));
    memset(&MockGopProto, 0, sizeof(MockGopProto));
    gm_bs.HandleProtocol = MockGopHandleProto; gm_bs.Stall = MockGopStall;
    gm_in.ReadKeyStroke = MockGopReadKey;
    gm_out.OutputString = MockGopConOutStr; gm_out.ClearScreen = MockGopConOutClear;
    gm_out.SetCursorPosition = MockGopConOutCursorPos; gm_out.EnableCursor = MockGopConOutEnableCursor;
    gm_st.BootServices = &gm_bs; gm_st.ConsoleOutHandle = MockGopConHandle;
    gm_st.ConOut = &gm_out; gm_st.ConIn = &gm_in;
    MockGopInfo.HorizontalResolution = 2560U; MockGopInfo.VerticalResolution = 1440U;
    MockGopMode.Info = &MockGopInfo; MockGopProto.Mode = &MockGopMode; MockGopProto.Blt = MockGopBlt;

    Table = &gm_st; Root = NULL; Silent = FALSE;
    MockGopFillCalls = 0; MockGopBufCalls = 0; MockGopOobCalls = 0;
    MockConOutClears = 0; MockConOutSayCalls = 0; MockGopKeyPos = 0;
    MockGopKeys[0] = L' '; MockGopKeys[1] = L'p'; MockGopKeys[2] = 0;
    GuBootEnableLargeConsole();
    CHAR16 picked = L'S';
    CHECK(GuBootChoose(&picked) == EFI_SUCCESS);
    CHECK(picked == L'P');
    CHECK(GopCon.scale == 2U);
    CHECK(MockGopFillCalls >= 4U);
    CHECK(MockGopBufCalls > 0U);
    CHECK(MockGopOobCalls == 0U);
    CHECK(MockConOutSayCalls == 0U);

    /* Follow-up status messages before/after Silence->Unsilence stay in GOP console */
    GuBootSay(L" [1/4] Discovery [ OK ]\r\n");
    UINTN before_buf = MockGopBufCalls;
    CHECK(before_buf > 0U);
    GuBootSilence();
    CHECK(GopCon.gop == NULL);
    GuBootUnsilence();
    CHECK(GopCon.gop == &MockGopProto);
    CHECK(MockGopBufCalls > before_buf);
    GuBootSay(L" [3/4] Handover [ OK ]\r\n");
    GuGopConClose(&GopCon, Table, TRUE);
    CHECK(MockConOutClears >= 1U);

    /* Fallback to standard ConOut when resolution is too small for 2x scaling */
    MockGopInfo.HorizontalResolution = 1024U; MockGopInfo.VerticalResolution = 768U;
    MockGopFillCalls = 0; MockGopBufCalls = 0; MockConOutSayCalls = 0; MockGopKeyPos = 0;
    MockGopKeys[0] = L'u'; MockGopKeys[1] = 0;
    GuBootEnableLargeConsole();
    CHECK(GuBootChoose(&picked) == EFI_SUCCESS);
    CHECK(picked == L'U');
    CHECK(MockGopFillCalls == 0U);
    CHECK(MockGopBufCalls == 0U);
    CHECK(MockConOutSayCalls > 0U);
    (VOID)GuBootClose();
    Table = NULL;
  }

  /* Trilingual GOP boot menu: lang.cfg preset, [L] cycle EN->ZH->DE->EN, wide CJK wrap, and CSM colors */
  {
    EFI_BOOT_SERVICES gm_bs;
    EFI_SIMPLE_TEXT_INPUT_PROTOCOL gm_in;
    EFI_SIMPLE_TEXT_OUTPUT_PROTOCOL gm_out;
    EFI_SYSTEM_TABLE gm_st;
    memset(&gm_bs, 0, sizeof(gm_bs)); memset(&gm_in, 0, sizeof(gm_in));
    memset(&gm_out, 0, sizeof(gm_out)); memset(&gm_st, 0, sizeof(gm_st));
    memset(&MockGopInfo, 0, sizeof(MockGopInfo)); memset(&MockGopMode, 0, sizeof(MockGopMode));
    memset(&MockGopProto, 0, sizeof(MockGopProto));
    gm_bs.HandleProtocol = MockGopHandleProto; gm_bs.Stall = MockGopStall;
    gm_in.ReadKeyStroke = MockGopReadKey;
    gm_out.OutputString = MockGopConOutStr; gm_out.ClearScreen = MockGopConOutClear;
    gm_out.SetCursorPosition = MockGopConOutCursorPos; gm_out.EnableCursor = MockGopConOutEnableCursor;
    gm_st.BootServices = &gm_bs; gm_st.ConsoleOutHandle = MockGopConHandle;
    gm_st.ConIn = &gm_in; gm_st.ConOut = &gm_out;
    MockGopInfo.HorizontalResolution = 3840U; MockGopInfo.VerticalResolution = 2160U;
    MockGopMode.Info = &MockGopInfo; MockGopProto.Mode = &MockGopMode; MockGopProto.Blt = MockGopBlt;

    InitMockLogFs();
    Root = &MockRootDir;
    Table = &gm_st;
    MenuLang = GU_LANG_EN;
    MenuLangExplicit = FALSE;
    MockLangCfgData = "zh\n";
    MockGopFillCalls = 0; MockGopBufCalls = 0; MockGopOobCalls = 0;
    MockConOutSayCalls = 0; MockGopKeyPos = 0;
    MockGopKeys[0] = L'l'; /* ZH -> DE */
    MockGopKeys[1] = L'L'; /* DE -> EN */
    MockGopKeys[2] = L'l'; /* EN -> ZH */
    MockGopKeys[3] = L' '; /* pause in ZH */
    MockGopKeys[4] = L'u'; /* select U */
    MockGopKeys[5] = 0;

    GuBootSetCsmStatus(GU_CSM_LEGACY_BIOS);
    GuBootEnableLargeConsole();
    CHAR16 picked = 0;
    CHECK(GuBootChoose(&picked) == EFI_SUCCESS);
    CHECK(picked == L'U');
    CHECK(GopCon.scale == 3U);
    CHECK(GuBootGetLanguage() == GU_LANG_ZH);
    CHECK(MockGopOobCalls == 0U);
    CHECK(MockGopBufCalls > 0U);

    /* Wrap guard: writing 75 ASCII columns + 1 wide CJK glyph wraps cleanly without overflow */
    GopCon.enabled = TRUE;
    GopCon.gop = &MockGopProto;
    GopCon.scale = 3U;
    GuGopConClear(&GopCon, Table);
    CHAR16 edge_buf[77];
    for (UINTN k = 0; k < 75U; k++) edge_buf[k] = L'A';
    edge_buf[75] = 0x89E3U; /* '解' */
    edge_buf[76] = L'\0';
    GuGopConWrite(&GopCon, edge_buf);
    CHECK(GopCon.cur_row == 1U);
    CHECK(GopCon.cur_col == 2U);
    CHECK(GopCon.rows[0][75] == L'\0');
    CHECK(GopCon.rows[1][0] == 0x89E3U);
    CHECK(GopCon.rows[1][1] == GU_GOP_WIDE_TRAIL);
    CHECK(MockGopOobCalls == 0U);

    /* Semantic CSM & ReBAR colors and 75-col safety across all 3 languages */
    for (UINT32 l = 0; l < GU_LANG_COUNT; l++) {
      CHECK(GuGopPickLineColor(GuTr(l, GU_STR_CSM_OFF)) == 0x3FB950U);
      CHECK(GuGopPickLineColor(GuTr(l, GU_STR_CSM_LEGACY_BIOS)) == 0xD29922U);
      CHECK(GuGopPickLineColor(GuTr(l, GU_STR_CSM_VIDEO_ACTIVE)) == 0xF85149U);
      CHECK(GuGopPickLineColor(GuTr(l, GU_STR_REBAR_ON)) == 0x3FB950U);
      CHECK(GuGopPickLineColor(GuTr(l, GU_STR_REBAR_OFF)) == 0x58A6FFU);
      CHECK(GuGopPickLineColor(GuTr(l, GU_STR_REBAR_NA)) == 0x58A6FFU);
    }

    /* Every UI text: only characters with a glyph, and no line wider than 75 columns */
    for (UINT32 id = 0; id < GU_STR_COUNT; id++) {
      for (UINT32 l = 0; l < GU_LANG_COUNT; l++) {
        const CHAR16 *text = GuTr(l, (GU_STR_ID)id);
        UINT32 col = 0, widest = 0, missing = 0;
        for (UINTN k = 0; text[k]; k++) {
          CHAR16 ch = text[k];
          if (ch == L'\r' || ch == L'\n') { col = 0; continue; }
          BOOLEAN wide = ch >= 0x2000U && GuLookupWideGlyph(ch) != NULL;
          if (!wide && (ch < 0x20U || ch > 0x7EU) && GuLookupGermanGlyph(ch) < 0) missing++;
          col += wide ? 2U : 1U;
          if (col > widest) widest = col;
        }
        if (missing || widest > 75U)
          printf("UI text %u lang %u: %u missing glyphs, %u columns\n", id, l, missing, widest);
        CHECK(missing == 0U);
        CHECK(widest <= 75U);
      }
    }
    /* The countdown line is built from two texts and two digits. */
    for (UINT32 l = 0; l < GU_LANG_COUNT; l++) {
      UINT32 col = 2U;
      const CHAR16 *parts[2] = {GuTr(l, GU_STR_TIMER_PFX), GuTr(l, GU_STR_TIMER_SFX_ALL)};
      CHECK(GuStrLen(parts[0]) < 62U);
      for (UINTN p = 0; p < 2U; p++)
        for (UINTN k = 0; parts[p][k]; k++)
          col += parts[p][k] >= 0x2000U ? 2U : 1U;
      CHECK(col <= 75U);
    }

    /* Boot menu with ReBAR status must stay within 20 rows and 0 OOB */
    (VOID)GuBootClose();
    InitMockLogFs();
    Root = &MockRootDir;
    Table = &gm_st;
    MenuLang = GU_LANG_EN;
    MenuLangExplicit = FALSE;
    MockLangCfgData = NULL;
    MockGopInfo.HorizontalResolution = 1920U; MockGopInfo.VerticalResolution = 1080U;
    MockGopOobCalls = 0U;
    MockGopKeyPos = 0; MockGopKeys[0] = L'u'; MockGopKeys[1] = 0;
    GuBootSetCsmStatus(GU_CSM_DISABLED);
    GuBootSetRebarStatus(GU_REBAR_DISABLED);
    GuBootEnableLargeConsole();
    picked = 0;
    CHECK(GuBootChoose(&picked) == EFI_SUCCESS);
    CHECK(picked == L'U');
    CHECK(MockGopOobCalls == 0U);
    CHECK(GopCon.cur_row < GU_GOP_CON_ROWS);
    GuBootSetRebarStatus(GU_REBAR_UNKNOWN);

    /* Pressing [L] must also pause the 30s countdown (>300 ticks without timing out to [S]) */
    (VOID)GuBootClose();
    InitMockLogFs();
    Root = &MockRootDir;
    Table = &gm_st;
    MenuLang = GU_LANG_EN;
    MenuLangExplicit = FALSE;
    MockLangCfgData = NULL;
    MockGopInfo.HorizontalResolution = 1920U; MockGopInfo.VerticalResolution = 1080U;
    MockGopKeyPos = 0;
    MockGopStallUntilKey = 350U;
    MockGopKeys[0] = L'l'; /* EN -> ZH and pause timer */
    MockGopKeys[1] = L'u'; /* arrives after 350 idle ticks (>30s) */
    MockGopKeys[2] = 0;
    GuBootEnableLargeConsole();
    picked = 0;
    CHECK(GuBootChoose(&picked) == EFI_SUCCESS);
    CHECK(picked == L'U');
    CHECK(GuBootGetLanguage() == GU_LANG_ZH);
    MockGopStallUntilKey = 0U;

    /* Small GOP (<1280x680) must force ASCII English fallback and ignore [L] */
    (VOID)GuBootClose();
    InitMockLogFs();
    Root = &MockRootDir;
    Table = &gm_st;
    MenuLang = GU_LANG_EN;
    MenuLangExplicit = FALSE;
    MockLangCfgData = "zh\n";
    MockGopInfo.HorizontalResolution = 1024U; MockGopInfo.VerticalResolution = 768U;
    MockGopKeyPos = 0; MockGopKeys[0] = L'l'; MockGopKeys[1] = L'u'; MockGopKeys[2] = 0;
    GuBootEnableLargeConsole();
    picked = 0;
    CHECK(GuBootChoose(&picked) == EFI_SUCCESS);
    CHECK(picked == L'U');
    CHECK(GopCon.gop == NULL);
    CHECK(GuBootGetLanguage() == GU_LANG_EN);

    /* A persistent action is selected only after the matching word and Enter. */
    static const struct {
      const CHAR16 *keys;
      CHAR16 expected;
    } confirmation_cases[] = {
      {L"iinstall\r", L'I'},
      {L"RremovX\be\r", L'R'},
      {L"I\rU", L'U'},
      {L"iREMOVE\rU", L'U'},
      {L"iINSTALL \rU", L'U'},
      {L"iIN\x1b" L"S", L'S'},
      {L"iINSTALL", L'S'},
      {L"R", L'S'},
    };
    for (UINTN i = 0; i < sizeof(confirmation_cases) / sizeof(confirmation_cases[0]); i++) {
      (VOID)GuStrCopy(MockGopKeys, sizeof(MockGopKeys) / sizeof(MockGopKeys[0]), confirmation_cases[i].keys);
      MockGopKeyPos = 0;
      MockGopStallTicks = 0;
      picked = 0;
      CHECK(GuBootChoose(&picked) == EFI_SUCCESS);
      CHECK(picked == confirmation_cases[i].expected);
      if (i >= 6U)
        CHECK(MockGopStallTicks == (GU_CONFIRM_TIMEOUT_SEC + GU_BOOT_TIMEOUT_SEC) * 10U);
    }

    /* Exercise the confirmation UI on the scaled, localized console. */
    MockGopInfo.HorizontalResolution = 1920U; MockGopInfo.VerticalResolution = 1080U;
    MockGopOobCalls = 0;
    (VOID)GuStrCopy(MockGopKeys, sizeof(MockGopKeys) / sizeof(MockGopKeys[0]), L"iINSTALL\r");
    MockGopKeyPos = 0;
    GuBootEnableLargeConsole();
    picked = 0;
    CHECK(GuBootChoose(&picked) == EFI_SUCCESS && picked == L'I');
    CHECK(GuBootGetLanguage() == GU_LANG_ZH && MockGopOobCalls == 0U);

    /* Turing-only system: [P] is hidden and the key is ignored; other keys still work. */
    GuBootSetS3Available(FALSE);
    (VOID)GuStrCopy(MockGopKeys, sizeof(MockGopKeys) / sizeof(MockGopKeys[0]), L"pu");
    MockGopKeyPos = 0;
    picked = 0;
    CHECK(GuBootChoose(&picked) == EFI_SUCCESS && picked == L'U');
    GuBootSetS3Available(TRUE);
    (VOID)GuStrCopy(MockGopKeys, sizeof(MockGopKeys) / sizeof(MockGopKeys[0]), L"p");
    MockGopKeyPos = 0;
    picked = 0;
    CHECK(GuBootChoose(&picked) == EFI_SUCCESS && picked == L'P');

    GuBootSetAutoVideo(TRUE, 1U);
    /* Setup confirmed in Windows: the flag allows one installation without typing INSTALL. */
    static const struct {
      const CHAR16 *keys;
      BOOLEAN usb, flag, stuck;
      CHAR16 expected;
      UINTN ticks;
    } auto_cases[] = {
      {L"", FALSE, TRUE, FALSE, L'A', 100U},      /* no key: starts after 10 seconds */
      {L"", FALSE, FALSE, FALSE, L'S', 300U},     /* no flag: normal menu, starts Windows */
      {L"xuS\r", FALSE, TRUE, FALSE, L'A', 3U},   /* other keys do nothing, Enter does not wait */
      {L"\x1b" L"u", FALSE, TRUE, FALSE, L'U', 0U}, /* Esc: normal menu */
      {L"\x1b", FALSE, TRUE, FALSE, L'S', 300U},  /* Esc and nothing else: normal menu runs out */
      {L"", TRUE, TRUE, FALSE, L'S', 300U},       /* never on a USB stick */
      {L"", FALSE, TRUE, TRUE, L'S', 300U},       /* flag cannot be deleted: normal menu */
    };
    for (UINTN i = 0; i < sizeof(auto_cases) / sizeof(auto_cases[0]); i++) {
      InitMockLogFs();
      Root = &MockRootDir;
      Table = &gm_st;
      if (auto_cases[i].flag) SeedRunEntry(L"AUTOINST.FLG");
      if (auto_cases[i].stuck)
        for (UINTN f = 0; f < 8U; f++) MockOpenFiles[f].Delete = MockFileDeleteFails;
      OwnVolumeIsUsb = auto_cases[i].usb;
      memset(MockGopKeys, 0, sizeof(MockGopKeys));
      (VOID)GuStrCopy(MockGopKeys, sizeof(MockGopKeys) / sizeof(MockGopKeys[0]), auto_cases[i].keys);
      MockGopKeyPos = 0;
      MockGopStallTicks = 0;
      MockGopOobCalls = 0;
      picked = 0;
      CHECK(GuBootChoose(&picked) == EFI_SUCCESS);
      CHECK(picked == auto_cases[i].expected);
      CHECK(MockGopStallTicks == auto_cases[i].ticks);
      CHECK(MockGopOobCalls == 0U);
      /* Used up by the first start, so the next one shows the normal menu again. */
      CHECK(HasAliveEntry(L"AUTOINST.FLG") == (auto_cases[i].flag && (auto_cases[i].usb || auto_cases[i].stuck)));
      if (auto_cases[i].expected == GU_CHOICE_AUTOMATIC) {
        memset(MockGopKeys, 0, sizeof(MockGopKeys));
        MockGopKeyPos = 0;
        picked = 0;
        CHECK(GuBootChoose(&picked) == EFI_SUCCESS && picked == L'S');
      }
    }
    /* #117: start with a working 4K GOP. Updates must never even look it up. */
    for (UINTN n = 0; n < 11; n++) {
      InitMockLogFs(); Root = &MockRootDir; Table = &gm_st;
      SeedRunEntry(L"AUTOINST.FLG");
      MockOpenFiles[0].Read = MockUpdateRead;
      if (n == 5) MockOpenFiles[0].Delete = MockFileDeleteFails;
      MockFresh = n == 7;
      MockFlagReadFailed = n == 8;
      OwnVolumeIsUsb = n == 6;
      GuBootEnableLargeConsole();
      GuBootSetCsmStatus(n == 4 || n == 9 ? GU_CSM_VIDEO_ACTIVE : GU_CSM_DISABLED);
      MockProvenOtherConsole = n == 9;
      MockFailOutputAt = n == 3 ? 2 : 0;
      gm_out.OutputString = n == 10 ? NULL : MockGopConOutStr;
      MockWatchFlag = n != 5 && n != 6;
      MockConsoleLookups = MockCursorChanges = MockConOutSayCalls = 0;
      MockGopFillCalls = MockGopBufCalls = MockGopKeyPos = MockGopStallTicks = 0;
      (VOID)GuStrCopy(MockGopKeys, 8, n == 1 ? L"\r" : n == 2 ? L"\x1b" L"s" : L"");
      picked = 0;
      EFI_STATUS result = GuBootChoose(&picked);
      CHECK(result == (n == 3 ? EFI_DEVICE_ERROR : (n == 5 || n == 8) ? EFI_ACCESS_DENIED :
                       n == 10 ? EFI_UNSUPPORTED : EFI_SUCCESS));
      CHECK(picked == (n == 0 || n == 1 || n == 7 || n == 9 ? GU_CHOICE_AUTOMATIC : L'S'));
      CHECK(HasAliveEntry(L"AUTOINST.FLG") == (n == 5 || n == 6));
      if (n == 6 || n == 7) {
        CHECK(MockConsoleLookups && MockGopBufCalls);
      } else {
        GuBootSilence(); GuBootUnsilence();
        CHECK(!MockConsoleLookups && !MockCursorChanges && !MockGopFillCalls && !MockGopBufCalls);
        CHECK(!GopCon.enabled && !GopCon.gop && !GopConNeedsInit);
        if (n == 0 || n == 9) CHECK(MockGopStallTicks == 100 && MockConOutSayCalls >= 9);
        if (n == 1 || n == 2 || n == 3) CHECK(!MockGopStallTicks);
        if (n == 4) CHECK(MockGopStallTicks == 120);
      }
    }
    gm_out.OutputString = MockGopConOutStr;
    MockWatchFlag = MockFlagReadFailed = MockFresh = MockProvenOtherConsole = FALSE;
    MockFailOutputAt = 0;
    GuBootSetCsmStatus(GU_CSM_DISABLED);
    /* No text update was asked for, but the card is already unlocked: an older driver has run in this
     * start and has reconnected the display. The graphics stay off then too (#117). */
    for (UINTN ran = 0; ran < 2; ran++) {
      InitMockLogFs(); Root = &MockRootDir; Table = &gm_st; OwnVolumeIsUsb = FALSE;
      SeedRunEntry(L"AUTOINST.FLG");
      GuBootEnableLargeConsole();
      MockUnlocked = ran != 0;
      MockGopKeyPos = MockConsoleLookups = MockGopBufCalls = MockGopStallTicks = 0; MockGopKeys[0] = 0;
      picked = 0;
      CHECK(GuBootChoose(&picked) == EFI_SUCCESS && picked == GU_CHOICE_AUTOMATIC && MockGopStallTicks == 100);
      CHECK((MockConsoleLookups == 0 && MockGopBufCalls == 0) == (ran != 0));
    }
    MockUnlocked = FALSE;
    /* The pause from Windows is still there, so no older driver has run: nothing to skip.
     * The file of an interrupted start stays, also if it cannot be read. */
    static const struct { const CHAR8 *text; BOOLEAN stays; } attempts[] = {
      {"GPU_UNLOCK_PAUSE_ONCE\r\n", FALSE}, {"GPU_UNLOCK_ATTEMPT_ACTIVE\r\n", TRUE}, {"GPU_UNLOCK", TRUE}, {NULL, TRUE},
    };
    for (UINTN i = 0; i < sizeof(attempts) / sizeof(attempts[0]); i++) {
      InitMockLogFs(); Root = &MockRootDir; Table = &gm_st;
      SeedRunEntry(L"ATTEMPT.FLG");
      for (UINTN f = 0; f < 8; f++) MockOpenFiles[f].Read = MockAttemptRead;
      MockAttempt = attempts[i].text;
      GuDropPauseFromWindows();
      CHECK(HasAliveEntry(L"ATTEMPT.FLG") == attempts[i].stays);
    }
    InitMockLogFs(); Root = &MockRootDir;
    GuDropPauseFromWindows();
    CHECK(!HasAliveEntry(L"ATTEMPT.FLG"));
    Root = NULL;
    GuDropPauseFromWindows();
    Table = &gm_st;
    /* GOP declined: use and check all ten text counts, plus the CSM warning. */
    GuBootEnableLargeConsole(); GopConNeedsInit = FALSE;
    MockGopKeyPos = MockGopStallTicks = MockConOutSayCalls = 0;
    MockGopKeys[0] = 0;
    BOOLEAN proceed = FALSE;
    CHECK(GuAutoInstallCountdown(&proceed) == EFI_SUCCESS && proceed && MockConOutSayCalls >= 9);
    for (UINTN line = 2; line <= 3; line++) {
      MockFailOutputAt = line;
      MockConOutSayCalls = MockGopStallTicks = 0;
      CHECK(GuAutoStopForCsm() == EFI_DEVICE_ERROR && !MockGopStallTicks);
      MockConOutSayCalls = 0;
      CHECK(GuAutoInstallCountdown(&proceed) == EFI_DEVICE_ERROR && !proceed && !MockGopStallTicks);
    }
    MockFailOutputAt = 0;
    for (UINTN multi = 0; multi < 2; multi++) {
      InitMockLogFs(); Root = &MockRootDir; Table = &gm_st; OwnVolumeIsUsb = FALSE;
      SeedRunEntry(L"AUTOINST.FLG");
      GuBootSetAutoVideo(multi != 0, multi ? 2U : 1U);
      GuBootSetCsmStatus(multi ? GU_CSM_VIDEO_ACTIVE : GU_CSM_DISABLED);
      MockProvenOtherConsole = TRUE; MockGopStallTicks = MockPauses = 0;
      CHECK(GuBootChoose(&picked) == EFI_SUCCESS && picked == L'S');
      CHECK(MockGopStallTicks == (multi ? 120 : 0) && MockPauses == (multi ? 0 : 10) && !HasAliveEntry(L"AUTOINST.FLG"));
    }
    /* No card: the log must say so. "Check inconclusive" would send the user to the CSM help. */
    for (UINTN targets = 0; targets < 2; targets++) {
      InitMockLogFs(); Root = &MockRootDir; Table = &gm_st; OwnVolumeIsUsb = FALSE;
      SeedRunEntry(L"AUTOINST.FLG");
      GuBootSetAutoVideo(FALSE, targets);
      GuBootSetCsmStatus(GU_CSM_DISABLED);
      EFI_FILE_PROTOCOL run_log = MockOpenFiles[7];
      Log = &run_log;
      MockGopStallTicks = MockPauses = 0; MockStopLine = NULL; picked = 0;
      CHECK(GuBootChoose(&picked) == EFI_SUCCESS && picked == L'S' && !MockGopStallTicks && MockPauses == 10);
      Log = NULL;
      CHECK(!HasAliveEntry(L"AUTOINST.FLG"));
      CHECK(MockStopLine && !strcmp(MockStopLine, targets
          ? "Setup from Windows: stopped, GPU video check inconclusive; nothing was installed\n"
          : "Setup from Windows: stopped, no supported GPU found; nothing was installed\n"));
    }
    GuBootSetAutoVideo(TRUE, 1U); GuBootSetCsmStatus(GU_CSM_DISABLED); MockProvenOtherConsole = FALSE;
    /* The seconds count down in their own line, and the lines below stay where they are. */
    for (UINT32 l = 0; l < GU_LANG_COUNT; l++) {
      InitMockLogFs(); Root = &MockRootDir; Table = &gm_st;
      OwnVolumeIsUsb = FALSE;
      SeedRunEntry(L"AUTOINST.FLG");
      memset(MockGopKeys, 0, sizeof(MockGopKeys)); MockGopKeyPos = 0; MockGopStallTicks = 0;
      GuBootEnableLargeConsole();
      (VOID)GuGopConAttach(&GopCon, Table, TRUE);
      GopConNeedsInit = FALSE;
      GuBootSetLanguage(l);
      GuBootSetRebarStatus(GU_REBAR_DISABLED);
      BOOLEAN go = FALSE;
      CHECK(GuAutoInstallCountdown(&go) == EFI_SUCCESS && go && MockGopStallTicks == 100U);
      /* Every row has its place and its color, and nothing is wider than the block. */
      CHECK(BlockIs("..ttt..g*.w=..w.w..."));
      CHECK(GopCon.frame == 0U && MockGopOobCalls == 0U);
      CHECK(GuGopStrHas(BlockRow(8U), L"Resizable BAR") && GuGopStrHas(BlockRow(10U), L" 1 "));
      MockPauses = 0;
      GuSetupShow(GU_SETUP_CARD); CHECK(BlockIs("..ttt..g............"));
      GuSetupShow(GU_SETUP_FILES); CHECK(BlockIs("..ttt..g.g.........."));
      GuSetupShow(GU_SETUP_UNLOCKING); CHECK(BlockIs("..ttt..g.g.w.w..w..."));
      CHECK(MockPauses == 3U && GopCon.frame == 0U);
      GuBootSilence(); GuBootUnsilence();
      GuSetupShow(GU_SETUP_SCREEN); CHECK(BlockIs("..ttt..g.g.g.w......"));
      GuSetupShow(l == 1U ? GU_SETUP_DONE : GU_SETUP_DONE_S3); CHECK(BlockIs("..ttt..g.g.g.g..g..."));
      GuSetupLeave(TRUE); CHECK(BlockIs("..ttt..g.g.g.g..gw.."));
      CHECK(GuGopStrHas(BlockRow(17U), L" 1 ") && MockPauses == 9U && GopCon.frame == GU_GOP_GREEN);
      /* A failure in each of the steps: that row and the border become red, the rest stays as it was. */
      static const char *const red[] = {
        "..ttt..r..r.ww......", "..ttt..g.r..r.ww....", "..ttt..g.g.r..r.ww..", "..ttt..g.g.g.r..r.ww",
      };
      for (UINT32 step = 1U; step <= 4U; step++) {
        GuBootEnableLargeConsole(); (VOID)GuGopConAttach(&GopCon, Table, TRUE); GopConNeedsInit = FALSE;
        SetupStep = 1U; SetupScreen = FALSE;
        if (step > 1U) GuSetupShow(GU_SETUP_CARD);
        if (step > 2U) { GuSetupShow(GU_SETUP_FILES); GuSetupShow(GU_SETUP_UNLOCKING); }
        if (step > 3U) GuSetupShow(GU_SETUP_SCREEN);
        MockPauses = 0;
        GuSetupFailed(GU_STR_COUNT); GuSetupLeave(FALSE);
        CHECK(BlockIs(red[step - 1U]) && GopCon.frame == GU_GOP_RED && MockPauses == 10U);
      }
      CHECK(MockGopOobCalls == 0U);
      CHECK(GuGopPickLineColor(GuTr(l, GU_STR_AUTO_CSM)) == GU_GOP_AMBER);
      /* The reason stands below, in the same column as the rest. */
      static const UINT32 reasons[] = {GU_STR_INST_VOLUME_FULL, GU_STR_INST_DRIVER_CONFLICT, GU_STR_INST_ERR};
      for (UINTN r = 0; r < 3; r++) {
        GuBootEnableLargeConsole(); (VOID)GuGopConAttach(&GopCon, Table, TRUE); GopConNeedsInit = FALSE;
        SetupStep = 1U; SetupScreen = FALSE;
        GuSetupShow(GU_SETUP_CARD); GuSetupFailed(reasons[r]);
        CHECK(BlockIs(r == 2U ? "..ttt..g.r..rrw....." : "..ttt..g.r..rww....."));
        CHECK(BlockRow(13U)[1] == L' ' && BlockRow(13U)[2] == L'[');
      }

      /* Legacy CSM video: Windows starts, nothing is chosen, and the permission is used up. */
      InitMockLogFs(); Root = &MockRootDir; Table = &gm_st;
      SeedRunEntry(L"AUTOINST.FLG");
      GuBootSetCsmStatus(GU_CSM_VIDEO_ACTIVE);
      MockGopKeyPos = 0; MockGopStallTicks = 0;
      picked = 0;
      CHECK(GuBootChoose(&picked) == EFI_SUCCESS && picked == L'S' && MockGopStallTicks == 120U);
      CHECK(!HasAliveEntry(L"AUTOINST.FLG"));
      /* The probe in test_csm_handover supplies this evidence for a headless target.
       * Keep the original menu status, normal confirmation timer and one-shot flag. */
      InitMockLogFs(); Root = &MockRootDir; Table = &gm_st;
      SeedRunEntry(L"AUTOINST.FLG");
      MockProvenOtherConsole = TRUE;
      MockGopKeyPos = 0; MockGopStallTicks = 0;
      picked = 0;
      CHECK(GuBootChoose(&picked) == EFI_SUCCESS && picked == GU_CHOICE_AUTOMATIC);
      CHECK(MockGopStallTicks == 100U && !HasAliveEntry(L"AUTOINST.FLG"));
      CHECK(MenuCsmStatus == GU_CSM_VIDEO_ACTIVE);
      MockProvenOtherConsole = FALSE;
      GuBootSetCsmStatus(GU_CSM_DISABLED);
      GuBootSetRebarStatus(GU_REBAR_UNKNOWN);
    }
    OwnVolumeIsUsb = TRUE;
    for (UINT32 l = 0; l < GU_LANG_COUNT; l++) {
      UINT32 col = 1U;
      const CHAR16 *parts[2] = {GuTr(l, GU_STR_AUTO_PFX), GuTr(l, GU_STR_AUTO_SFX)};
      CHECK(GuStrLen(parts[0]) < 62U);
      for (UINTN p = 0; p < 2U; p++)
        for (UINTN k = 0; parts[p][k]; k++)
          col += parts[p][k] >= 0x2000U ? 2U : 1U;
      CHECK(col <= 75U);
    }

    MockLangCfgData = NULL;
    GuBootSetCsmStatus(GU_CSM_DISABLED);
    GuBootSetRebarStatus(GU_REBAR_UNKNOWN);
    GuBootSetLanguage(GU_LANG_EN);
    MenuLangExplicit = FALSE;
    (VOID)GuBootClose();
    Root = NULL;
    Table = NULL;
  }

  /* Non-destructive SimpleTextInputEx key-notify tests (#2/#3):
   * ReadKeyStroke must never be called. */
  {
    EFI_SIMPLE_TEXT_INPUT_PROTOCOL MockConIn;
    EFI_BOOT_SERVICES MockKeyBs;
    EFI_RUNTIME_SERVICES MockKeyRs;
    EFI_SYSTEM_TABLE MockKeySt;

    MockKeyReadCalls = 0;
    MockKeyUnregCalls = 0;
    MockKeyRegCount = 0;
    MockKeySetupCbCalls = 0;
    memset(&MockKeyEx, 0, sizeof(MockKeyEx));
    memset(&MockConIn, 0, sizeof(MockConIn));
    memset(&MockKeyBs, 0, sizeof(MockKeyBs));
    memset(&MockKeyRs, 0, sizeof(MockKeyRs));
    memset(&MockKeySt, 0, sizeof(MockKeySt));
    MockKeyEx.RegisterKeyNotify = MockKeyRegister;
    MockKeyEx.UnregisterKeyNotify = MockKeyUnregister;
    MockConIn.ReadKeyStroke = MockKeyReadNever;
    MockKeyBs.HandleProtocol = MockKeyHandleEx;
    MockKeyRs.GetVariable = MockKeyGetOsInd;
    MockKeySt.BootServices = &MockKeyBs;
    MockKeySt.RuntimeServices = &MockKeyRs;
    MockKeySt.ConIn = &MockConIn;
    MockKeySt.ConsoleInHandle = (EFI_HANDLE)(UINTN)0x9001;

    GuInitDxeKeyNotifies(&MockKeySt, MockKeyOnSetupCb);
    CHECK(MockKeyRegCount == 9U);
    CHECK(GuCheckEscPressed(&MockKeySt) == FALSE);
    CHECK(GuCheckSetupKeyPressed() == FALSE);
    CHECK(MockKeyReadCalls == 0U);
    CHECK(GuCheckBootToFwUi(&MockKeySt) == TRUE);

    for (UINTN i = 0; i < MockKeyRegCount; i++) {
      EFI_KEY_DATA kd;
      memset(&kd, 0, sizeof(kd));
      kd.Key.ScanCode = MockKeyRegScan[i];
      if (MockKeyRegScan[i] == SCAN_ESC) {
        (void)MockKeyRegFn[i](&kd);
        CHECK(GuCheckEscPressed(&MockKeySt) == TRUE);
      } else if (MockKeyRegScan[i] == SCAN_DELETE) {
        (void)MockKeyRegFn[i](&kd);
        CHECK(GuCheckSetupKeyPressed() == TRUE);
      }
    }
    CHECK(MockKeySetupCbCalls == 1U);
    CHECK(MockKeyReadCalls == 0U);
    GuCleanupDxeKeyNotifies();
    CHECK(MockKeyUnregCalls == 9U);
    CHECK(MockKeyReadCalls == 0U);
  }

  if (failures) printf("test_boot_select: %d FAILED\n", failures);
  else printf("test_boot_select: all checks passed\n");
  return failures != 0;
}
