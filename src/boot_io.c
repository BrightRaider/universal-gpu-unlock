/* SPDX-License-Identifier: GPL-2.0-only */

/* USB log/assets only. Windows ESP is opened read-only. Boot variables are only
 * read. */

#define GU_UEFI_LANG_IMPLEMENTATION
#include "boot_io.h"
#include "unlock_release.h"
#include "version.h"

#include "compat/compat.h"

#include "format.h"
#include "gop_menu.h"

#include "profile.h"

#include "sha256.h"
#include "s3_facs.h"

#include <Protocol/LoadedImage.h>

#include <Protocol/SimpleFileSystem.h>
#include <Protocol/SimpleTextInEx.h>

#include <Guid/FileInfo.h>

static EFI_SYSTEM_TABLE *Table;

static EFI_HANDLE Self, Windows, OwnVolume, TargetEspVolume;

static BOOLEAN OwnVolumeIsUsb = TRUE;

static EFI_FILE_PROTOCOL *Root, *Log;

static BOOLEAN Silent;
static BOOLEAN GopConNeedsInit;
static GU_GOP_CON GopCon;
static UINT32 MenuLang = GU_LANG_EN;
static BOOLEAN MenuLangExplicit = FALSE;
static UINT32 MenuCsmStatus = GU_CSM_DISABLED;
static UINT32 MenuRebarStatus = GU_REBAR_UNKNOWN;

static UINT32 GuBootActiveLang(VOID) {
  return (GopCon.enabled && GopCon.gop && MenuLang < GU_LANG_COUNT) ? MenuLang : GU_LANG_EN;
}

VOID GuBootSetCsmStatus(UINT32 status) {
  MenuCsmStatus = status;
}

VOID GuBootSetRebarStatus(UINT32 status) {
  MenuRebarStatus = status;
}

/* FALSE hides [P] like hide_s3.cfg does: app.c sets it when every discovered GPU is
 * Turing, because ACPI S3 persistence is not supported on Turing. */
static BOOLEAN MenuS3Available = TRUE;
static BOOLEAN AutoVideoKnown;
static UINTN AutoTargets;

/* targets: supported GPUs that the firmware shows. 0 stops the setup from Windows with its own reason. */
VOID GuBootSetAutoVideo(BOOLEAN known, UINTN targets) {
  AutoVideoKnown = known;
  AutoTargets = targets;
}

VOID GuBootSetS3Available(BOOLEAN available) {
  MenuS3Available = available;
}

UINT32 GuBootGetLanguage(VOID) {
  return GuBootActiveLang();
}

VOID GuBootSetLanguage(UINT32 lang) {
  MenuLang = (lang < GU_LANG_COUNT) ? lang : GU_LANG_EN;
  MenuLangExplicit = TRUE;
}

const CHAR16 *GuBootUiStr(UINT32 str_id) {
  return GuTr(GuBootActiveLang(), (GU_STR_ID)str_id);
}

static CHAR16 ActiveLogName[32] = L"\\GPU-UNLOCK\\RUN0001.TXT";

static EFI_GUID LoadedGuid = EFI_LOADED_IMAGE_PROTOCOL_GUID,
                FsGuid = EFI_SIMPLE_FILE_SYSTEM_PROTOCOL_GUID;

static EFI_GUID PathGuid = EFI_DEVICE_PATH_PROTOCOL_GUID,
                InfoGuid = EFI_FILE_INFO_ID;

static EFI_GUID GlobalGuid = {
    0x8be4df61, 0x93ca, 0x11d2, {0xaa, 0x0d, 0, 0xe0, 0x98, 0x03, 0x2b, 0x8c}};

static EFI_GUID SimpleTextInExGuid = EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL_GUID;

static EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL *DxeTextInEx = NULL;
static VOID *DxeKeyNotifyHandles[9];
static UINTN DxeKeyNotifyCount = 0;
static BOOLEAN DxeEscPressed = FALSE;
static BOOLEAN DxeSetupKeyPressed = FALSE;
static VOID (*DxeOnSetupKeyCallback)(VOID) = NULL;

static const CHAR16 *const WindowsCandidates[] = {
    L"\\EFI\\Microsoft\\Boot\\bootmgfw.efi",
    L"EFI\\Microsoft\\Boot\\bootmgfw.efi", L"\\EFI\\Boot\\bootx64.efi",
    L"EFI\\Boot\\bootx64.efi"};

#define GU_WINDOWS_NATIVE_CANDIDATES                                           \
  2U /* Leading WindowsCandidates entries that name bootmgfw.efi. */

#define GU_MAX_WINDOWS_CANDIDATES 16U

typedef struct {
  EFI_HANDLE volume;
  EFI_DEVICE_PATH_PROTOCOL *path;
  UINTN path_bytes, rank;
  const CHAR16 *name;
} GU_WINDOWS_CANDIDATE;

static UINTN GuStrLen(const CHAR16 *s) {
  UINTN len = 0;
  while (s && s[len])
    len++;
  return len;
}

/* Copies src into dst (capacity in characters, always NUL-terminated).
 * Returns the number of characters copied. */
static UINTN GuStrCopy(CHAR16 *dst, UINTN cap, const CHAR16 *src) {
  UINTN n = 0;
  if (!dst || !cap)
    return 0;
  while (src && src[n] && n + 1 < cap) {
    dst[n] = src[n];
    n++;
  }
  dst[n] = L'\0';
  return n;
}

static BOOLEAN Inspect(const EFI_DEVICE_PATH_PROTOCOL *p, UINTN *size,
                       BOOLEAN *usb, BOOLEAN *windows) {
  UINTN at = 0;
  *usb = FALSE;
  *windows = FALSE;
  if (!p)
    return FALSE;
  for (UINTN nodes = 0; nodes < 64 && at + 4 <= 4096; nodes++) {
    UINTN n = p->Length[0] + ((UINTN)p->Length[1] << 8);
    if (n < 4 || n > 4096 - at)
      return FALSE;
    if (p->Type == END_DEVICE_PATH_TYPE) {
      if (n != 4 || p->SubType != END_ENTIRE_DEVICE_PATH_SUBTYPE)
        return FALSE;
      *size = at + 4;
      return TRUE;
    }
    if (p->Type == MESSAGING_DEVICE_PATH && p->SubType == MSG_USB_DP &&
        n >= sizeof(USB_DEVICE_PATH))
      *usb = TRUE;
    if (p->Type == MEDIA_DEVICE_PATH) {
      *windows = TRUE;
    }
    at += n;
    p = (const VOID *)((const UINT8 *)p + n);
  }
  return FALSE;
}

VOID GuBootEnableLargeConsole(VOID) {
  memset(&GopCon, 0, sizeof(GopCon));
  GopCon.enabled = TRUE;
  GopConNeedsInit = TRUE;
}

VOID GuBootSay(const CHAR16 *text) {
  if (Silent || !text)
    return;
  if (GopCon.enabled && !GopCon.gop && GopConNeedsInit) {
    GopConNeedsInit = FALSE;
    (VOID)GuGopConAttach(&GopCon, Table, TRUE);
  }
  if (GopCon.enabled && GopCon.gop) {
    GuGopConWrite(&GopCon, text);
    return;
  }
  if (Table && Table->ConOut && Table->ConOut->OutputString)
    Table->ConOut->OutputString(Table->ConOut, (CHAR16 *)text);
}

VOID GuBootSilence(VOID) {
  Silent = TRUE;
  GuGopConDetach(&GopCon);
}

VOID GuBootUnsilence(VOID) {
  Silent = FALSE;
  if (GopCon.enabled) {
    GopConNeedsInit = FALSE;
    (VOID)GuGopConAttach(&GopCon, Table, FALSE);
  }
}

VOID GuLog(const char *format, ...) {

  if (!Log)
    return;

  CHAR8 buffer[2048];
  va_list args;
  va_start(args, format);

  size_t n = GuFormatV(buffer, sizeof(buffer), format, args);
  va_end(args);

  if (n == (size_t)-1 || n >= sizeof(buffer))
    return;

  UINTN bytes = n;
  EFI_STATUS s = Log->Write(Log, &bytes, buffer);

  if (s == EFI_SUCCESS && bytes == n)
    Log->Flush(Log);
}

BOOLEAN GuBootLogOpen(VOID) { return Log != NULL; }
EFI_HANDLE GuBootGetTargetEspVolume(VOID) { return TargetEspVolume; }
const CHAR16 *GuBootGetLogPath(VOID) { return ActiveLogName; }

#define GU_MAX_RUN_LOGS 50U
#define GU_PRUNE_BATCH 64U

static CHAR16 GuUpperAscii(CHAR16 c) {
  return (c >= L'a' && c <= L'z') ? (CHAR16)(c - (L'a' - L'A')) : c;
}

static UINTN ParseRunLogNumber(const CHAR16 *name) {
  UINTN num = 0;
  if (!name)
    return 0;
  if (GuUpperAscii(name[0]) != L'R' || GuUpperAscii(name[1]) != L'U' ||
      GuUpperAscii(name[2]) != L'N')
    return 0;
  for (UINTN i = 3; i < 7; i++) {
    if (name[i] < L'0' || name[i] > L'9')
      return 0;
    num = num * 10U + (UINTN)(name[i] - L'0');
  }
  if (name[7] != L'.' || GuUpperAscii(name[8]) != L'T' ||
      GuUpperAscii(name[9]) != L'X' || GuUpperAscii(name[10]) != L'T' ||
      name[11] != L'\0')
    return 0;
  return num;
}

static VOID FormatRunLogName(UINTN slot, CHAR16 name[12]) {
  static const CHAR16 tmpl[] = L"RUN0000.TXT";
  for (UINTN i = 0; i < 12; i++)
    name[i] = tmpl[i];
  for (UINTN at = 7; at > 3;) {
    at--;
    name[at] = (CHAR16)(L'0' + (slot % 10U));
    slot /= 10U;
  }
}

static UINTN RunLogOrderKey(UINTN num, BOOLEAN wrap) {
  return (wrap && num <= 100U) ? (num + 10000U) : num;
}

static VOID InsertNewestRunLog(UINT16 newest[GU_MAX_RUN_LOGS - 1U],
                               UINTN *keep_cnt, UINTN num, BOOLEAN wrap,
                               UINT16 del_list[GU_PRUNE_BATCH],
                               UINTN *del_cnt) {
  UINTN key = RunLogOrderKey(num, wrap);
  for (UINTN i = 0; i < *keep_cnt; i++) {
    if (newest[i] == (UINT16)num)
      return;
  }
  if (*keep_cnt < GU_MAX_RUN_LOGS - 1U) {
    UINTN pos = *keep_cnt;
    while (pos > 0 && RunLogOrderKey(newest[pos - 1U], wrap) > key) {
      newest[pos] = newest[pos - 1U];
      pos--;
    }
    newest[pos] = (UINT16)num;
    (*keep_cnt)++;
    return;
  }
  UINT16 oldest = newest[0];
  if (key <= RunLogOrderKey(oldest, wrap)) {
    if (*del_cnt < GU_PRUNE_BATCH)
      del_list[(*del_cnt)++] = (UINT16)num;
    return;
  }
  if (*del_cnt < GU_PRUNE_BATCH)
    del_list[(*del_cnt)++] = oldest;
  UINTN pos = 0;
  while (pos + 1U < *keep_cnt &&
         RunLogOrderKey(newest[pos + 1U], wrap) < key) {
    newest[pos] = newest[pos + 1U];
    pos++;
  }
  newest[pos] = (UINT16)num;
}

static EFI_STATUS OpenRotatedRunLog(EFI_FILE_PROTOCOL *dir,
                                    CHAR16 chosen_name[12],
                                    EFI_FILE_PROTOCOL **out_log) {
  UINTN next_num = 1U;
  BOOLEAN dir_read_ok = FALSE;

  if (dir->Read) {
    for (UINTN round = 0; round < 16U; round++) {
      UINTN count = 0, max_raw = 0, max_low = 0;
      BOOLEAN saw_high = FALSE, saw_low = FALSE;
      union {
        EFI_FILE_INFO info;
        UINT8 raw[512];
      } u;

      if (dir->SetPosition)
        (VOID)dir->SetPosition(dir, 0);

      for (;;) {
        UINTN sz = sizeof(u.raw);
        EFI_STATUS rs = dir->Read(dir, &sz, u.raw);
        if (rs != EFI_SUCCESS)
          break;
        if (sz == 0) {
          dir_read_ok = TRUE;
          break;
        }
        if (sz < offsetof(EFI_FILE_INFO, FileName) + sizeof(CHAR16) || sz > sizeof(u.raw)) {
          continue;
        }
        {
          UINTN max_chars = (sizeof(u.raw) - offsetof(EFI_FILE_INFO, FileName)) / sizeof(CHAR16);
          UINTN name_chars = (sz - offsetof(EFI_FILE_INFO, FileName)) / sizeof(CHAR16);
          if (name_chars == 0U)
            continue;
          if (name_chars >= max_chars)
            u.info.FileName[max_chars - 1U] = 0;
          else if (u.info.FileName[name_chars - 1U] != 0)
            u.info.FileName[name_chars] = 0;
        }
        dir_read_ok = TRUE;
        if (u.info.Attribute & EFI_FILE_DIRECTORY)
          continue;
        UINTN num = ParseRunLogNumber(u.info.FileName);
        if (!num)
          continue;
        count++;
        if (num >= 9900U)
          saw_high = TRUE;
        if (num <= 100U) {
          saw_low = TRUE;
          if (num > max_low)
            max_low = num;
        }
        if (num > max_raw)
          max_raw = num;
      }

      BOOLEAN wrap = (saw_high && saw_low);
      UINTN latest = wrap ? max_low : max_raw;
      next_num = (latest == 0U) ? 1U : ((latest < 9999U) ? (latest + 1U) : 1U);

      if (count < GU_MAX_RUN_LOGS)
        break;

      {
        UINT16 newest[GU_MAX_RUN_LOGS - 1U];
        UINT16 del_list[GU_PRUNE_BATCH];
        UINTN keep_cnt = 0, del_cnt = 0;

        if (dir->SetPosition)
          (VOID)dir->SetPosition(dir, 0);

        for (;;) {
          UINTN sz = sizeof(u.raw);
          EFI_STATUS rs = dir->Read(dir, &sz, u.raw);
          if (rs != EFI_SUCCESS || sz == 0)
            break;
          if (sz < offsetof(EFI_FILE_INFO, FileName) + sizeof(CHAR16) || sz > sizeof(u.raw))
            continue;
          {
            UINTN max_chars = (sizeof(u.raw) - offsetof(EFI_FILE_INFO, FileName)) / sizeof(CHAR16);
            UINTN name_chars = (sz - offsetof(EFI_FILE_INFO, FileName)) / sizeof(CHAR16);
            if (name_chars == 0U)
              continue;
            if (name_chars >= max_chars)
              u.info.FileName[max_chars - 1U] = 0;
            else if (u.info.FileName[name_chars - 1U] != 0)
              u.info.FileName[name_chars] = 0;
          }
          if (u.info.Attribute & EFI_FILE_DIRECTORY)
            continue;
          UINTN num = ParseRunLogNumber(u.info.FileName);
          if (num)
            InsertNewestRunLog(newest, &keep_cnt, num, wrap, del_list, &del_cnt);
        }

        if (del_cnt == 0)
          break;

        for (UINTN k = 0; k < del_cnt; k++) {
          CHAR16 del_name[12];
          EFI_FILE_PROTOCOL *oldf = NULL;
          FormatRunLogName(del_list[k], del_name);
          if (dir->Open(dir, &oldf, del_name,
                        EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0) == EFI_SUCCESS &&
              oldf) {
            if (oldf->Delete)
              (VOID)oldf->Delete(oldf);
            else
              (VOID)oldf->Close(oldf);
          }
        }
        if (del_cnt < GU_PRUNE_BATCH)
          break;
      }
    }
  }

  /* Verify candidate is free; if dir->Read wasn't supported, fall back to bounded scan. */
  if (dir_read_ok) {
    FormatRunLogName(next_num, chosen_name);
    EFI_FILE_PROTOCOL *existing = NULL;
    EFI_STATUS probe = dir->Open(dir, &existing, chosen_name, EFI_FILE_MODE_READ, 0);
    if (probe == EFI_SUCCESS && existing) {
      (VOID)existing->Close(existing);
      dir_read_ok = FALSE;
    } else if (probe == EFI_NOT_FOUND) {
      return dir->Open(
          dir, out_log, chosen_name,
          EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE, 0);
    }
  }

  for (UINTN slot = 1; slot <= GU_MAX_RUN_LOGS; slot++) {
    FormatRunLogName(slot, chosen_name);
    EFI_FILE_PROTOCOL *existing = NULL;
    EFI_STATUS s = dir->Open(dir, &existing, chosen_name, EFI_FILE_MODE_READ, 0);
    if (s == EFI_SUCCESS && existing) {
      s = existing->Close(existing);
      if (s != EFI_SUCCESS)
        return s;
      continue;
    }
    if (s != EFI_NOT_FOUND)
      return s;
    return dir->Open(
        dir, out_log, chosen_name,
        EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE, 0);
  }
  return EFI_OUT_OF_RESOURCES;
}

EFI_STATUS GuBootOpen(EFI_HANDLE image, EFI_SYSTEM_TABLE *t) {

  if (Table && Root)
    return EFI_ALREADY_STARTED;

  if (!image || !t || !t->BootServices)
    return EFI_INVALID_PARAMETER;

  Table = t;
  Self = image;
  MenuLang = GU_LANG_EN;
  MenuLangExplicit = FALSE;
  MenuCsmStatus = GU_CSM_DISABLED;
  GuBootSetAutoVideo(FALSE, 0);
  MenuRebarStatus = GU_REBAR_UNKNOWN;
  MenuS3Available = TRUE;

  EFI_BOOT_SERVICES *b = t->BootServices;
  EFI_LOADED_IMAGE_PROTOCOL *loaded = NULL;

  EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *fs = NULL;
  EFI_DEVICE_PATH_PROTOCOL *path = NULL;

  EFI_STATUS s = b->HandleProtocol(image, &LoadedGuid, (VOID **)&loaded);

  if (s != EFI_SUCCESS || !loaded || !loaded->DeviceHandle)
    return EFI_UNSUPPORTED;

  OwnVolume = loaded->DeviceHandle;
  s = b->HandleProtocol(OwnVolume, &PathGuid, (VOID **)&path);

  UINTN length = 0;
  BOOLEAN usb = FALSE, windows = FALSE;

  if (s != EFI_SUCCESS || !Inspect(path, &length, &usb, &windows) || (!usb && !windows))
    return EFI_ACCESS_DENIED;
  OwnVolumeIsUsb = usb;

  s = b->HandleProtocol(OwnVolume, &FsGuid, (VOID **)&fs);
  if (s != EFI_SUCCESS || !fs)
    return EFI_UNSUPPORTED;

  s = fs->OpenVolume(fs, &Root);
  if (s != EFI_SUCCESS || !Root)
    return EFI_DEVICE_ERROR;

  EFI_FILE_PROTOCOL *dir = NULL;
  BOOLEAN is_ad102_dir = FALSE;

  s = Root->Open(Root, &dir, L"\\GPU-UNLOCK",
                 EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE |
                     EFI_FILE_MODE_CREATE,
                 EFI_FILE_DIRECTORY);
  if (s != EFI_SUCCESS || !dir) {
    s = Root->Open(Root, &dir, L"\\AD102-UNLOCK",
                   EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE |
                       EFI_FILE_MODE_CREATE,
                   EFI_FILE_DIRECTORY);
    if (s == EFI_SUCCESS && dir)
      is_ad102_dir = TRUE;
  }

  if (s != EFI_SUCCESS || !dir) {
    if (usb)
      return EFI_DEVICE_ERROR;
    Log = NULL;
    if (!b->SetWatchdogTimer)
      return EFI_UNSUPPORTED;
    return b->SetWatchdogTimer(0, 0, 0, NULL);
  }

  CHAR16 log_name[12];
  s = OpenRotatedRunLog(dir, log_name, &Log);
  if (s == EFI_SUCCESS && Log) {
    UINTN cap = sizeof(ActiveLogName) / sizeof(ActiveLogName[0]);
    UINTN d = GuStrCopy(ActiveLogName, cap,
                        is_ad102_dir ? L"\\AD102-UNLOCK\\" : L"\\GPU-UNLOCK\\");
    (VOID)GuStrCopy(ActiveLogName + d, cap - d, log_name);
  }

  EFI_STATUS closed = dir->Close(dir);
  if (s != EFI_SUCCESS || !Log) {
    if (usb) {
      if (Log && Log->Close) {
        (VOID)Log->Close(Log);
        Log = NULL;
      }
      return s == EFI_SUCCESS ? EFI_OUT_OF_RESOURCES : s;
    }
    Log = NULL;
  }

  if (closed != EFI_SUCCESS) {
    if (Log && Log->Close) {
      (VOID)Log->Close(Log);
      Log = NULL;
    }
    return closed;
  }

  if (!b->SetWatchdogTimer)
    return EFI_UNSUPPORTED;

  return b->SetWatchdogTimer(0, 0, 0, NULL);
}

/* MindAllik v1.3.3 / v1.3.4 Boot-Loop Safeguard: ATTEMPT.FLG
 * Staged before hardware mutation, cleared on clean handoff.
 * Prevents system boot loops if register mutation ever hangs. */
BOOLEAN GuCheckSafeguardFlag(VOID) {
  if (!Root)
    return FALSE;

  EFI_FILE_PROTOCOL *f = NULL;
  EFI_STATUS s = Root->Open(Root, &f, L"\\GPU-UNLOCK\\ATTEMPT.FLG", EFI_FILE_MODE_READ, 0);
  if (s != EFI_SUCCESS || !f) {
    s = Root->Open(Root, &f, L"\\AD102-UNLOCK\\ATTEMPT.FLG", EFI_FILE_MODE_READ, 0);
  }

  if (s == EFI_SUCCESS && f) {
    (VOID)f->Close(f);
    return TRUE;
  }
  return FALSE;
}

EFI_STATUS GuSetSafeguardFlag(VOID) {
  if (!Root)
    return EFI_DEVICE_ERROR;

  EFI_FILE_PROTOCOL *f = NULL;
  EFI_STATUS s = Root->Open(Root, &f, L"\\GPU-UNLOCK\\ATTEMPT.FLG",
                            EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE, 0);
  if (s != EFI_SUCCESS || !f) {
    s = Root->Open(Root, &f, L"\\AD102-UNLOCK\\ATTEMPT.FLG",
                   EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE, 0);
  }

  if (s == EFI_SUCCESS && f) {
    static const CHAR8 marker[] = "GPU_UNLOCK_ATTEMPT_ACTIVE\r\n";
    UINTN len = sizeof(marker) - 1;
    s = f->Write(f, &len, (VOID *)marker);
    if (s == EFI_SUCCESS && len != sizeof(marker) - 1) s = EFI_DEVICE_ERROR;
    if (s == EFI_SUCCESS) s = f->Flush(f);
    EFI_STATUS closed = f->Close(f);
    if (s == EFI_SUCCESS) s = closed;
    if (s == EFI_SUCCESS)
      GuLog("Safeguard: Staged ATTEMPT.FLG before hardware mutation\n");
    return s;
  }
  GuLog("Safeguard: Warning: unable to stage ATTEMPT.FLG (s=%#llx)\n", (unsigned long long)s);
  return s == EFI_SUCCESS ? EFI_DEVICE_ERROR : s;
}

EFI_STATUS GuClearSafeguardFlag(VOID) {
  if (!Root)
    return EFI_DEVICE_ERROR;

  EFI_STATUS s = EFI_NOT_FOUND;
  EFI_FILE_PROTOCOL *f = NULL;

  s = Root->Open(Root, &f, L"\\GPU-UNLOCK\\ATTEMPT.FLG",
                 EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0);
  if (s == EFI_SUCCESS && f) {
    s = f->Delete(f);
    GuLog("Safeguard: Cleaned \\GPU-UNLOCK\\ATTEMPT.FLG after verified handoff (status=%#llx)\n",
          (unsigned long long)s);
    return s;
  }

  s = Root->Open(Root, &f, L"\\AD102-UNLOCK\\ATTEMPT.FLG",
                 EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0);
  if (s == EFI_SUCCESS && f) {
    s = f->Delete(f);
    GuLog("Safeguard: Cleaned \\AD102-UNLOCK\\ATTEMPT.FLG after verified handoff (status=%#llx)\n",
          (unsigned long long)s);
    return s;
  }

  return EFI_SUCCESS;
}

/* For an update Windows writes this text into ATTEMPT.FLG (src/win/src/logs.rs). Every driver
 * since v2.0.0 then skips one start and deletes the file. If it is still here, no older driver has
 * run, so there was nothing to skip and no attempt was interrupted. */
VOID GuDropPauseFromWindows(VOID) {
  static const CHAR8 pause[] = "GPU_UNLOCK_PAUSE_ONCE";
  CHAR8 text[sizeof(pause) - 1U];
  UINTN bytes = sizeof(text);
  EFI_FILE_PROTOCOL *f = NULL;
  if (!Root || Root->Open(Root, &f, L"\\GPU-UNLOCK\\ATTEMPT.FLG",
                          EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0) != EFI_SUCCESS || !f)
    return;
  if (!f->Read || f->Read(f, &bytes, text) != EFI_SUCCESS || bytes != sizeof(text) ||
      memcmp(text, pause, sizeof(text))) {
    (VOID)f->Close(f);
    return;
  }
  EFI_STATUS s = f->Delete(f);
  GuLog("Boot request: no older driver has run, so its pause is not needed (delete=%#llx)\n",
        (unsigned long long)s);
}

/* DXE safety escape hatches (refs #45):
 * - DISABLE.FLG: persistent kill-switch on the boot volume.
 * - ESC bypass: single-boot skip when SCAN_ESC (0x17) is buffered at DXE entry.
 * - DXE_PEND.CNT: tracks consecutive early-BDS DXE runs that never reached
 *   ReadyToBoot or StartImage(os_loader); auto-disables Driver#### at >= 3. */
BOOLEAN GuCheckDisableFlag(VOID) {
  if (!Root)
    return FALSE;

  EFI_FILE_PROTOCOL *f = NULL;
  EFI_STATUS s = Root->Open(Root, &f, L"\\GPU-UNLOCK\\DISABLE.FLG", EFI_FILE_MODE_READ, 0);
  if (s != EFI_SUCCESS || !f) {
    s = Root->Open(Root, &f, L"\\AD102-UNLOCK\\DISABLE.FLG", EFI_FILE_MODE_READ, 0);
  }

  if (s == EFI_SUCCESS && f) {
    (VOID)f->Close(f);
    return TRUE;
  }
  return FALSE;
}

static EFI_STATUS EFIAPI OnDxeEscKeyNotify(IN EFI_KEY_DATA *KeyData) {
  (VOID)KeyData;
  DxeEscPressed = TRUE;
  return EFI_SUCCESS;
}

static EFI_STATUS EFIAPI OnDxeSetupKeyNotify(IN EFI_KEY_DATA *KeyData) {
  (VOID)KeyData;
  DxeSetupKeyPressed = TRUE;
  if (DxeOnSetupKeyCallback)
    DxeOnSetupKeyCallback();
  return EFI_SUCCESS;
}

VOID GuCleanupDxeKeyNotifies(VOID) {
  if (DxeTextInEx && DxeTextInEx->UnregisterKeyNotify) {
    for (UINTN i = 0; i < DxeKeyNotifyCount; i++) {
      if (DxeKeyNotifyHandles[i]) {
        (VOID)DxeTextInEx->UnregisterKeyNotify(DxeTextInEx, DxeKeyNotifyHandles[i]);
      }
    }
  }
  memset(DxeKeyNotifyHandles, 0, sizeof(DxeKeyNotifyHandles));
  DxeKeyNotifyCount = 0;
  DxeTextInEx = NULL;
  DxeOnSetupKeyCallback = NULL;
}

/* Register non-destructive SimpleTextInputEx key notifications for ESC bypass
 * and BIOS setup/boot-menu keys. Never calls ReadKeyStroke(), so firmware keys
 * like Del/F11 stay intact in the console input queue. */
VOID GuInitDxeKeyNotifies(EFI_SYSTEM_TABLE *t, VOID (*on_setup_key)(VOID)) {
  static const UINT16 setup_keys[8] = {
      SCAN_DELETE, SCAN_F1, SCAN_F2, SCAN_F8,
      SCAN_F9, SCAN_F10, SCAN_F11, SCAN_F12
  };
  GuCleanupDxeKeyNotifies();
  DxeEscPressed = FALSE;
  DxeSetupKeyPressed = FALSE;
  DxeOnSetupKeyCallback = on_setup_key;
  if (!t || !t->BootServices)
    return;

  EFI_SIMPLE_TEXT_INPUT_EX_PROTOCOL *ex = NULL;
  EFI_STATUS s = EFI_UNSUPPORTED;
  if (t->ConsoleInHandle && t->BootServices->HandleProtocol) {
    s = t->BootServices->HandleProtocol(t->ConsoleInHandle, &SimpleTextInExGuid, (VOID **)&ex);
  }
  if ((EFI_ERROR(s) || !ex) && t->BootServices->LocateProtocol) {
    s = t->BootServices->LocateProtocol(&SimpleTextInExGuid, NULL, (VOID **)&ex);
  }
  if (EFI_ERROR(s) || !ex || !ex->RegisterKeyNotify)
    return;

  DxeTextInEx = ex;
  EFI_KEY_DATA kd;
  memset(&kd, 0, sizeof(kd));
  kd.Key.ScanCode = SCAN_ESC;
  VOID *h = NULL;
  if (ex->RegisterKeyNotify(ex, &kd, OnDxeEscKeyNotify, &h) == EFI_SUCCESS && h) {
    DxeKeyNotifyHandles[DxeKeyNotifyCount++] = h;
  }
  for (UINTN i = 0; i < 8U && DxeKeyNotifyCount < 9U; i++) {
    memset(&kd, 0, sizeof(kd));
    kd.Key.ScanCode = setup_keys[i];
    h = NULL;
    if (ex->RegisterKeyNotify(ex, &kd, OnDxeSetupKeyNotify, &h) == EFI_SUCCESS && h) {
      DxeKeyNotifyHandles[DxeKeyNotifyCount++] = h;
    }
  }
}

BOOLEAN GuCheckEscPressed(EFI_SYSTEM_TABLE *t) {
  (VOID)t;
  return DxeEscPressed;
}

BOOLEAN GuCheckSetupKeyPressed(VOID) {
  return DxeSetupKeyPressed;
}

BOOLEAN GuCheckBootToFwUi(EFI_SYSTEM_TABLE *t) {
  if (!t || !t->RuntimeServices || !t->RuntimeServices->GetVariable)
    return FALSE;
  UINT64 val = 0;
  UINTN sz = sizeof(val);
  EFI_STATUS s = t->RuntimeServices->GetVariable(L"OsIndications", &GlobalGuid, NULL, &sz, &val);
  return (s == EFI_SUCCESS && sz >= sizeof(val) && (val & 0x1ULL) != 0ULL);
}

UINT32 GuPeekDxePendingCount(VOID) {
  if (!Root)
    return 0;

  EFI_FILE_PROTOCOL *f = NULL;
  EFI_STATUS s = Root->Open(Root, &f, L"\\GPU-UNLOCK\\DXE_PEND.CNT", EFI_FILE_MODE_READ, 0);
  if (s != EFI_SUCCESS || !f) {
    s = Root->Open(Root, &f, L"\\AD102-UNLOCK\\DXE_PEND.CNT", EFI_FILE_MODE_READ, 0);
  }
  if (s != EFI_SUCCESS || !f)
    return 0;

  CHAR8 ch = 0;
  UINTN len = 1;
  s = f->Read(f, &len, &ch);
  (VOID)f->Close(f);
  if (s == EFI_SUCCESS && len == 1 && ch >= '1' && ch <= '9')
    return (UINT32)(ch - '0');
  return 0;
}

EFI_STATUS GuIncrementDxePendingCount(VOID) {
  if (!Root)
    return EFI_DEVICE_ERROR;

  UINT32 cur = GuPeekDxePendingCount();
  UINT32 next = cur < 9U ? cur + 1U : 9U;
  CHAR8 ch = (CHAR8)('0' + next);

  EFI_FILE_PROTOCOL *f = NULL;
  EFI_STATUS s = Root->Open(Root, &f, L"\\GPU-UNLOCK\\DXE_PEND.CNT",
                            EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE, 0);
  if (s != EFI_SUCCESS || !f) {
    s = Root->Open(Root, &f, L"\\AD102-UNLOCK\\DXE_PEND.CNT",
                   EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE, 0);
  }
  if (s != EFI_SUCCESS || !f) {
    GuLog("Safeguard: Warning: unable to write DXE_PEND.CNT (s=%#llx)\n", (unsigned long long)s);
    return s == EFI_SUCCESS ? EFI_DEVICE_ERROR : s;
  }

  UINTN len = 1;
  if (f->SetPosition) (VOID)f->SetPosition(f, 0);
  s = f->Write(f, &len, &ch);
  if (s == EFI_SUCCESS && len != 1) s = EFI_DEVICE_ERROR;
  if (s == EFI_SUCCESS && f->Flush) s = f->Flush(f);
  EFI_STATUS closed = f->Close(f);
  if (s == EFI_SUCCESS) s = closed;
  if (s == EFI_SUCCESS)
    GuLog("Safeguard: DXE_PEND.CNT incremented to %u\n", (unsigned)next);
  return s;
}

static EFI_STATUS DeletePendingCountOnRoot(EFI_FILE_PROTOCOL *root) {
  EFI_STATUS res = EFI_SUCCESS;
  static const CHAR16 *const paths[2] = {
      L"\\GPU-UNLOCK\\DXE_PEND.CNT",
      L"\\AD102-UNLOCK\\DXE_PEND.CNT",
  };
  for (UINTN i = 0; i < 2U; i++) {
    EFI_FILE_PROTOCOL *f = NULL;
    EFI_STATUS s = root->Open(root, &f, (CHAR16 *)paths[i],
                              EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0);
    if (s == EFI_SUCCESS && f) {
      EFI_STATUS ds = f->Delete(f);
      if (ds != EFI_SUCCESS && res == EFI_SUCCESS)
        res = ds;
    }
  }
  return res;
}

EFI_STATUS GuClearDxePendingCount(VOID) {
  if (Root) {
    return DeletePendingCountOnRoot(Root);
  }
  if (!Table || !Table->BootServices || !OwnVolume)
    return EFI_DEVICE_ERROR;

  EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *fs = NULL;
  EFI_FILE_PROTOCOL *temp_root = NULL;
  EFI_STATUS s = Table->BootServices->HandleProtocol(OwnVolume, &FsGuid, (VOID **)&fs);
  if (EFI_ERROR(s) || !fs)
    return s;
  s = fs->OpenVolume(fs, &temp_root);
  if (EFI_ERROR(s) || !temp_root)
    return s;
  EFI_STATUS res = DeletePendingCountOnRoot(temp_root);
  (VOID)temp_root->Close(temp_root);
  return res;
}

static EFI_STATUS ReadFileData(EFI_FILE_PROTOCOL *root, const CHAR16 *name,
                               UINTN min_size, UINTN max_size, UINTN *file_size,
                               VOID **data) {
  *data = NULL;
  if (file_size)
    *file_size = 0;
  EFI_FILE_PROTOCOL *f = NULL;
  UINT64 info_words[128];
  UINTN info_bytes = sizeof(info_words);

  EFI_STATUS s = root->Open(root, &f, (CHAR16 *)name, EFI_FILE_MODE_READ, 0);
  if (s != EFI_SUCCESS || !f)
    return s == EFI_SUCCESS ? EFI_DEVICE_ERROR : s;

  s = f->GetInfo(f, &InfoGuid, &info_bytes, info_words);
  EFI_FILE_INFO *info = (VOID *)info_words;
  if (s == EFI_SUCCESS &&
      (info_bytes < sizeof(EFI_FILE_INFO) || info_bytes > sizeof(info_words) ||
       info->FileSize < min_size || info->FileSize > max_size ||
       (info->Attribute & EFI_FILE_DIRECTORY))) {
    s = EFI_COMPROMISED_DATA;
  }

  UINTN sz = (UINTN)info->FileSize;
  VOID *p = NULL;
  if (s == EFI_SUCCESS) {
    p = GuAlloc(sz);
    if (!p)
      s = EFI_OUT_OF_RESOURCES;
  }

  for (UINTN at = 0; s == EFI_SUCCESS && at < sz;) {
    UINTN n = sz - at;
    if (n > 1048576)
      n = 1048576;
    UINTN wanted = n;
    s = f->Read(f, &n, (UINT8 *)p + at);
    if (s == EFI_SUCCESS && n != wanted)
      s = EFI_DEVICE_ERROR;
    at += n;
  }

  if (s == EFI_SUCCESS && min_size == max_size) {
    UINT8 tail;
    UINTN n = 1;
    s = f->Read(f, &n, &tail);
    if (s == EFI_SUCCESS && n)
      s = EFI_COMPROMISED_DATA;
  }

  EFI_STATUS closed = f->Close(f);
  if (s == EFI_SUCCESS)
    s = closed;
  if (s != EFI_SUCCESS) {
    GuFree(p);
    return s;
  }

  *data = p;
  if (file_size)
    *file_size = sz;
  return EFI_SUCCESS;
}

static EFI_STATUS ReadFile(EFI_FILE_PROTOCOL *root, const CHAR16 *name,
                           UINTN expected, VOID **data) {
  return ReadFileData(root, name, expected, expected, NULL, data);
}

/* Reads one file and compares its SHA-256. A damaged file counts as EFI_CRC_ERROR. */
static EFI_STATUS ReadAssetAt(EFI_FILE_PROTOCOL *root, const CHAR16 *path,
                              const GU_ASSET_ENTRY *e, VOID **data) {
  EFI_STATUS s = ReadFile(root, path, e->bytes, data);
  if (s == EFI_SUCCESS && !GuHashMatches(*data, e->bytes, e->hash)) {
    GuFree(*data);
    *data = NULL;
    s = EFI_CRC_ERROR;
  }
  return s;
}

/* From one drive. Issue #147: a single wrong byte on the drive stopped every start, although an intact copy can be
 * next to it. A bad read of a USB stick is often fine the second time. */
static EFI_STATUS ReadAsset(EFI_FILE_PROTOCOL *root, const GU_ARCH_ASSETS *arch,
                            UINTN i, VOID **data, BOOLEAN *damaged) {
  const GU_ASSET_ENTRY *e = &arch->entries[i];
  EFI_STATUS s = ReadAssetAt(root, e->path, e, data);
  if (s == EFI_CRC_ERROR) {
    *damaged = TRUE;
    GuLog("Asset check failed: %s is damaged, reading it again\n", e->name);
    s = ReadAssetAt(root, e->path, e, data);
  }
  if (s != EFI_SUCCESS && i == 2 && arch->alt_gsp_path) {
    /* Shared gsp_ga10x.bin fallback between directories */
    s = ReadAssetAt(root, arch->alt_gsp_path, e, data);
    if (s == EFI_CRC_ERROR) *damaged = TRUE;
  }
  return s;
}

EFI_STATUS GuBootLoadAssets(VOID) {
  if (!Root || Gu.started)
    return EFI_NOT_READY;
  const GU_ARCH_ASSETS *arch = GuGetArchAssets();
  for (UINTN i = 0; i < GU_ASSET_COUNT; i++) {
    if (GuAssets[i].firmware.data) {
      GuFree((VOID *)GuAssets[i].firmware.data);
      GuAssets[i].firmware.data = NULL;
      GuAssets[i].firmware.size = 0;
      GuAssets[i].name = NULL;
    }
    if (!arch->entries[i].path || !arch->entries[i].name || !arch->entries[i].bytes) {
      continue;
    }
    VOID *p = NULL;
    BOOLEAN damaged = FALSE;
    EFI_STATUS s = ReadAsset(Root, arch, i, &p, &damaged);
    if (s != EFI_SUCCESS && Table && Table->BootServices) {
      /* Multi-volume fallback: search across all available filesystem volumes */
      EFI_HANDLE *vh = NULL;
      UINTN vcount = 0;
      if (Table->BootServices->LocateHandleBuffer(ByProtocol, &FsGuid, NULL, &vcount, &vh) == EFI_SUCCESS && vh) {
        for (UINTN v = 0; v < vcount; v++) {
          if (vh[v] == OwnVolume) continue;
          EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *vfs = NULL;
          EFI_FILE_PROTOCOL *vroot = NULL;
          if (Table->BootServices->HandleProtocol(vh[v], &FsGuid, (VOID **)&vfs) == EFI_SUCCESS && vfs &&
              vfs->OpenVolume(vfs, &vroot) == EFI_SUCCESS && vroot) {
            s = ReadAsset(vroot, arch, i, &p, &damaged);
            vroot->Close(vroot);
            if (s == EFI_SUCCESS) break;
          }
        }
        Table->BootServices->FreePool(vh);
      }
    }
    if (s != EFI_SUCCESS) {
      GuLog("Asset load failed: %s (%s)%s\n", arch->entries[i].name,
            arch->arch_name, damaged ? " is damaged and there is no intact copy" : "");
      return damaged ? EFI_CRC_ERROR : s;
    }
    if (damaged)
      GuLog("Asset check: an intact copy of %s was found, going on\n", arch->entries[i].name);
    GuAssets[i].name = arch->entries[i].name;
    GuAssets[i].firmware = (struct firmware){arch->entries[i].bytes, p};
  }
  /* Every file was compared above, and GuPrepare() checks all of them once more. */
  return EFI_SUCCESS;
}

static UINT16 GuReadLe16(const UINT8 *b, UINTN off) {
  return (UINT16)((UINT32)b[off] | ((UINT32)b[off + 1U] << 8));
}

static UINT32 GuReadLe32(const UINT8 *b, UINTN off) {
  return (UINT32)b[off] | ((UINT32)b[off + 1U] << 8) |
         ((UINT32)b[off + 2U] << 16) | ((UINT32)b[off + 3U] << 24);
}

/* Accept small legitimate EFI chainloaders such as VeraCrypt DcsBoot.efi (~24 KiB)
   while enforcing PE32+ x64 EFI Application header integrity. */
static BOOLEAN ValidateWindowsPeImage(const VOID *data, UINTN size) {
  const UINT8 *b = (const UINT8 *)data;
  UINT32 lfanew;
  UINT16 machine;
  UINT16 opt_sz;
  UINT16 magic;
  UINT16 subsys;

  if (!b || size < 4096U || size > 33554432U)
    return FALSE;
  if (b[0] != 'M' || b[1] != 'Z')
    return FALSE;
  lfanew = GuReadLe32(b, 0x3CU);
  if (lfanew < 0x40U || (UINTN)lfanew > size ||
      size - (UINTN)lfanew < 24U + 72U)
    return FALSE;
  if (b[lfanew] != 'P' || b[lfanew + 1U] != 'E' || b[lfanew + 2U] != 0 ||
      b[lfanew + 3U] != 0)
    return FALSE;
  machine = GuReadLe16(b, (UINTN)lfanew + 4U);
  if (machine != 0x8664U)
    return FALSE;
  opt_sz = GuReadLe16(b, (UINTN)lfanew + 20U);
  if (opt_sz < 72U || size - (UINTN)lfanew - 24U < (UINTN)opt_sz)
    return FALSE;
  magic = GuReadLe16(b, (UINTN)lfanew + 24U);
  if (magic != 0x020BU)
    return FALSE;
  subsys = GuReadLe16(b, (UINTN)lfanew + 24U + 68U);
  return subsys == 10U ? TRUE : FALSE;
}

static EFI_STATUS ReadWindowsBinary(EFI_FILE_PROTOCOL *root, const CHAR16 *name,
                                    UINTN *file_size, VOID **data) {
  VOID *p = NULL;
  UINTN sz = 0;
  EFI_STATUS s = ReadFileData(root, name, 4096U, 33554432U, &sz, &p);
  if (s != EFI_SUCCESS) {
    if (file_size)
      *file_size = 0;
    *data = NULL;
    return s;
  }
  if (!ValidateWindowsPeImage(p, sz)) {
    GuFree(p);
    *data = NULL;
    if (file_size)
      *file_size = 0;
    return EFI_COMPROMISED_DATA;
  }
  if (file_size)
    *file_size = sz;
  *data = p;
  return EFI_SUCCESS;
}

/* Find the partition node of a device path, bounded by the caller's byte count.
 */
static const HARDDRIVE_DEVICE_PATH *FindHardDrive(const VOID *path,
                                                  UINTN limit) {
  const UINT8 *p = path;
  UINTN at = 0;
  for (UINTN nodes = 0; nodes < 64 && limit - at >= 4; nodes++) {
    UINTN n = p[at + 2] + ((UINTN)p[at + 3] << 8);
    if (n < 4 || n > limit - at || p[at] == END_DEVICE_PATH_TYPE)
      return NULL;
    if (p[at] == MEDIA_DEVICE_PATH && p[at + 1] == MEDIA_HARDDRIVE_DP &&
        n >= sizeof(HARDDRIVE_DEVICE_PATH))
      return (const VOID *)(p + at);
    at += n;
  }
  return NULL;
}

/* Among equally ranked volumes, follow the firmware's own BootOrder so the OS
 * the machine would normally boot wins. Falls back to the first candidate. */
static UINTN PreferredWindowsCandidate(const GU_WINDOWS_CANDIDATE *c,
                                       UINTN count, UINTN rank) {
  static const CHAR16 hex[] = L"0123456789ABCDEF";
  EFI_RUNTIME_SERVICES *rs = Table->RuntimeServices;
  UINT16 order[128];
  UINTN order_bytes = sizeof(order), first = count;
  UINT32 attrs = 0;
  for (UINTN i = 0; i < count; i++)
    if (c[i].rank == rank) {
      first = i;
      break;
    }
  if (!rs || !rs->GetVariable ||
      rs->GetVariable(L"BootOrder", &GlobalGuid, &attrs, &order_bytes, order) !=
          EFI_SUCCESS)
    return first;
  for (UINTN i = 0; i < order_bytes / sizeof(UINT16); i++) {
    CHAR16 name[] = L"Boot0000";
    UINT8 option[2048];
    UINTN option_bytes = sizeof(option);
    for (UINTN d = 0; d < 4; d++)
      name[7 - d] = hex[(order[i] >> (4 * d)) & 0xf];
    if (rs->GetVariable(name, &GlobalGuid, &attrs, &option_bytes, option) !=
            EFI_SUCCESS ||
        option_bytes < 8 || !(option[0] & 1))
      continue;
    UINTN list_bytes = option[4] + ((UINTN)option[5] << 8), at = 6;
    while (at + 2 <= option_bytes && (option[at] || option[at + 1]))
      at += 2;
    at += 2;
    if (at > option_bytes || list_bytes > option_bytes - at)
      continue;
    const HARDDRIVE_DEVICE_PATH *wanted =
        FindHardDrive(option + at, list_bytes);
    if (!wanted)
      continue;
    for (UINTN j = 0; j < count; j++) {
      if (c[j].rank != rank)
        continue;
      const HARDDRIVE_DEVICE_PATH *have =
          FindHardDrive(c[j].path, c[j].path_bytes);
      if (have &&
          !memcmp(have->Signature, wanted->Signature, sizeof(have->Signature)))
        return j;
    }
  }
  return first;
}

EFI_STATUS GuBootLoadWindows(VOID) {
  if (Windows || !Table || Gu.started)
    return EFI_NOT_READY;
  EFI_BOOT_SERVICES *b = Table->BootServices;
  EFI_HANDLE *h = NULL, volume = NULL;
  UINTN count = 0, matches = 0, stored = 0, path_bytes = 0;
  EFI_DEVICE_PATH_PROTOCOL *base = NULL;
  const CHAR16 *selected_name = NULL;
  GU_WINDOWS_CANDIDATE candidates[GU_MAX_WINDOWS_CANDIDATES];
  EFI_STATUS s = b->LocateHandleBuffer(ByProtocol, &FsGuid, NULL, &count, &h);
  if (s == EFI_SUCCESS && (!h || !count || count > 128))
    s = EFI_UNSUPPORTED;
  for (UINTN i = 0; s == EFI_SUCCESS && i < count; i++) {
    if (h[i] == OwnVolume)
      continue;
    EFI_DEVICE_PATH_PROTOCOL *p = NULL;
    UINTN bytes = 0;
    BOOLEAN usb = FALSE, windows = FALSE;
    if (b->HandleProtocol(h[i], &PathGuid, (VOID **)&p) == EFI_SUCCESS &&
        Inspect(p, &bytes, &usb, &windows) && !usb) {
      EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *tfs = NULL;
      EFI_FILE_PROTOCOL *troot = NULL;
      if (b->HandleProtocol(h[i], &FsGuid, (VOID **)&tfs) == EFI_SUCCESS &&
          tfs && tfs->OpenVolume(tfs, &troot) == EFI_SUCCESS && troot) {
        const CHAR16 *found_name = NULL;
        UINTN found_rank = 0;
        for (UINTN c_idx = 0;
             c_idx < sizeof(WindowsCandidates) / sizeof(WindowsCandidates[0]);
             c_idx++) {
          EFI_FILE_PROTOCOL *tf = NULL;
          if (troot->Open(troot, &tf, (CHAR16 *)WindowsCandidates[c_idx],
                          EFI_FILE_MODE_READ, 0) == EFI_SUCCESS &&
              tf) {
            tf->Close(tf);
            found_name = WindowsCandidates[c_idx];
            found_rank = c_idx < GU_WINDOWS_NATIVE_CANDIDATES ? 0 : 1;
            break;
          }
        }
        if (found_name) {
          if (stored < GU_MAX_WINDOWS_CANDIDATES) {
            candidates[stored].volume = h[i];
            candidates[stored].path = p;
            candidates[stored].path_bytes = bytes;
            candidates[stored].rank = found_rank;
            candidates[stored].name = found_name;
            stored++;
          }
          matches++;
          GuLog("GuBootLoadWindows: candidate %zu volume=%p found '%ls' (match "
                "#%zu)\n",
                i, (void *)h[i], found_name, matches);
        }
        troot->Close(troot);
      }
    }
  }
  if (h)
    b->FreePool(h);
  /* A real bootmgfw.efi always beats the generic removable-media loader. */
  UINTN best_rank = 1;
  for (UINTN i = 0; i < stored; i++)
    if (!candidates[i].rank)
      best_rank = 0;
  EFI_FILE_PROTOCOL *root = NULL;
  if (s == EFI_SUCCESS && stored) {
    const GU_WINDOWS_CANDIDATE *pick =
        &candidates[PreferredWindowsCandidate(candidates, stored, best_rank)];
    EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *selected_fs = NULL;
    volume = pick->volume;
    TargetEspVolume = volume;
    base = pick->path;
    path_bytes = pick->path_bytes;
    selected_name = pick->name;
    if (b->HandleProtocol(volume, &FsGuid, (VOID **)&selected_fs) !=
            EFI_SUCCESS ||
        !selected_fs ||
        selected_fs->OpenVolume(selected_fs, &root) != EFI_SUCCESS)
      root = NULL;
  }
  if (s != EFI_SUCCESS || !root || !selected_name) {
    GuLog("GuBootLoadWindows failed: matches=%zu volume=%p s=%#llx\n",
          (size_t)matches, (void *)volume, (unsigned long long)s);
    return EFI_NOT_FOUND;
  }
  if (matches > 1) {
    GuLog("GuBootLoadWindows: multiple targets found (%zu). Selected volume=%p "
          "path='%ls'\n",
          matches, (void *)volume, selected_name);
  }
  VOID *bytes = NULL;
  UINTN actual_size = 0;
  s = ReadWindowsBinary(root, selected_name, &actual_size, &bytes);
  EFI_STATUS closed = root->Close(root);
  if (s == EFI_SUCCESS)
    s = closed;
  UINTN name_bytes = (GuStrLen(selected_name) + 1) * sizeof(CHAR16);
  UINTN node_bytes = 4 + name_bytes, total = path_bytes - 4 + node_bytes + 4;
  UINT8 *path = NULL;
  if (s == EFI_SUCCESS) {
    path = GuAlloc(total);
    if (!path)
      s = EFI_OUT_OF_RESOURCES;
  }
  if (s == EFI_SUCCESS) {
    memcpy(path, base, path_bytes - 4);
    UINT8 *node = path + path_bytes - 4;
    node[0] = MEDIA_DEVICE_PATH;
    node[1] = MEDIA_FILEPATH_DP;
    node[2] = (UINT8)node_bytes;
    node[3] = (UINT8)(node_bytes >> 8);
    memcpy(node + 4, selected_name, name_bytes);
    node += node_bytes;
    node[0] = END_DEVICE_PATH_TYPE;
    node[1] = END_ENTIRE_DEVICE_PATH_SUBTYPE;
    node[2] = 4;
    node[3] = 0;
    s = b->LoadImage(FALSE, Self, (VOID *)path, bytes, actual_size, &Windows);
  }
  GuFree(bytes);
  GuFree(path);
  if (s == EFI_SUCCESS) {
    EFI_LOADED_IMAGE_PROTOCOL *im = NULL;
    if (b->HandleProtocol(Windows, &LoadedGuid, (VOID **)&im) == EFI_SUCCESS &&
        im && im->DeviceHandle != volume) {
      im->DeviceHandle = volume;
    }
  }
  GuLog("Windows image staged: status=%#llx matches=%zu path='%ls'\n",
        (unsigned long long)s, (size_t)matches, selected_name);
  return s;
}

/* Prints prefix, a two-digit number and suffix in a single buffer. */
static VOID GuBootSayCountdown(const CHAR16 *prefix, UINTN value, const CHAR16 *suffix) {
  CHAR16 line[128];
  if (value > 99)
    value = 99;
  UINTN pos = GuStrCopy(line, 128U, prefix);
  if (pos + 2U < 128U) {
    line[pos++] = (CHAR16)(L'0' + value / 10);
    line[pos++] = (CHAR16)(L'0' + value % 10);
    line[pos] = L'\0';
  }
  (VOID)GuStrCopy(line + pos, 128U - pos, suffix);
  GuBootSay(line);
}

static VOID GuPrintCountdownPrompt(BOOLEAN hide_s3, UINTN sec, BOOLEAN overwrite) {
  CHAR16 prefix[64];
  UINTN p = 0U;
  if (overwrite)
    prefix[p++] = L'\r';
  (VOID)GuStrCopy(prefix + p, 64U - p, GuBootUiStr(GU_STR_TIMER_PFX));
  GuBootSayCountdown(prefix, sec,
                     GuBootUiStr(hide_s3 ? GU_STR_TIMER_SFX_NOS3 : GU_STR_TIMER_SFX_ALL));
}

static UINT32 GuReadLangConfig(VOID) {
  if (!Root || !Root->Open)
    return GU_LANG_EN;
  EFI_FILE_PROTOCOL *cfg = NULL;
  EFI_STATUS cs = Root->Open(Root, &cfg, L"EFI\\BOOT\\lang.cfg", EFI_FILE_MODE_READ, 0);
  if (cs != EFI_SUCCESS || !cfg)
    return GU_LANG_EN;
  CHAR8 buf[16];
  UINTN sz = sizeof(buf) - 1U;
  memset(buf, 0, sizeof(buf));
  if (cfg->Read) {
    if (cfg->Read(cfg, &sz, buf) != EFI_SUCCESS)
      sz = 0U;
  } else {
    sz = 0U;
  }
  if (cfg->Close)
    cfg->Close(cfg);
  if (sz > sizeof(buf) - 1U)
    sz = sizeof(buf) - 1U;
  buf[sz] = '\0';
  UINTN start = 0U;
  if (sz >= 3U && (UINT8)buf[0] == 0xEFU && (UINT8)buf[1] == 0xBBU && (UINT8)buf[2] == 0xBFU)
    start = 3U;
  while (start < sz && (buf[start] == ' ' || buf[start] == '\t' || buf[start] == '\r' || buf[start] == '\n'))
    start++;
  if (sz >= start + 2U) {
    CHAR8 c0 = (buf[start] >= 'A' && buf[start] <= 'Z') ? (CHAR8)(buf[start] - 'A' + 'a') : buf[start];
    CHAR8 c1 = (buf[start + 1U] >= 'A' && buf[start + 1U] <= 'Z') ? (CHAR8)(buf[start + 1U] - 'A' + 'a') : buf[start + 1U];
    if (c0 == 'z' && c1 == 'h')
      return GU_LANG_ZH;
    if (c0 == 'd' && c1 == 'e')
      return GU_LANG_DE;
  }
  return GU_LANG_EN;
}

static VOID GuRenderChooseMenu(BOOLEAN hide_s3) {
  BOOLEAN has_gop = (GopCon.enabled && GopCon.gop != NULL);
  if (has_gop) {
    GuGopConClear(&GopCon, Table);
  }
  GuBootSay(GuBootUiStr(GU_STR_SEP_LINE));
  GuBootSay(GuBootUiStr(GU_STR_MENU_TITLE));
  GuBootSay(GuBootUiStr(GU_STR_SEP_LINE));
  GuBootSay(GuBootUiStr(GU_STR_MENU_TIMER_HDR));
  GuBootSay(GuBootUiStr(has_gop ? GU_STR_MENU_HINT_LINE : GU_STR_MENU_HINT_ASCII));
  GuBootSay(GuBootUiStr(GU_STR_SEP_LINE));
  UINT32 csm_str = GU_STR_CSM_OFF;
  if (MenuCsmStatus == GU_CSM_VIDEO_ACTIVE)
    csm_str = GU_STR_CSM_VIDEO_ACTIVE;
  else if (MenuCsmStatus == GU_CSM_LEGACY_BIOS)
    csm_str = GU_STR_CSM_LEGACY_BIOS;
  GuBootSay(GuBootUiStr(csm_str));
  if (MenuRebarStatus == GU_REBAR_ENABLED)
    GuBootSay(GuBootUiStr(GU_STR_REBAR_ON));
  else if (MenuRebarStatus == GU_REBAR_DISABLED)
    GuBootSay(GuBootUiStr(GU_STR_REBAR_OFF));
  else if (MenuRebarStatus == GU_REBAR_UNSUPPORTED)
    GuBootSay(GuBootUiStr(GU_STR_REBAR_NA));
  if (GuIsUnlocked()) {
    GuBootSay(GuBootUiStr(GU_STR_ALREADY_UNLOCKED));
  }
  GuBootSay(GuBootUiStr(GU_STR_SEP_LINE));
  if (hide_s3) {
    GuBootSay(GuBootUiStr(GU_STR_OPT_U_NOS3));
    GuBootSay(GuBootUiStr(GU_STR_OPT_I_NOS3));
  } else {
    GuBootSay(GuBootUiStr(GU_STR_OPT_U_STD));
    GuBootSay(GuBootUiStr(GU_STR_OPT_P));
    GuBootSay(GuBootUiStr(GU_STR_OPT_I_S3));
  }
  GuBootSay(GuBootUiStr(GU_STR_OPT_R));
  GuBootSay(GuBootUiStr(GU_STR_OPT_S));
  GuBootSay(GuBootUiStr(GU_STR_NVRAM_CONFIRM_NOTE));
  GuBootSay(GuBootUiStr(GU_STR_SEP_LINE));
  GuBootSay(L"\r\n");
}

#define GU_BOOT_TIMEOUT_SEC 30U
#define GU_CONFIRM_TIMEOUT_SEC 30U

static EFI_STATUS GuConfirmNvramAction(CHAR16 action, BOOLEAN *confirmed) {
  const CHAR16 *word = action == L'I' ? L"INSTALL" : L"REMOVE";
  UINTN required = GuStrLen(word);
  CHAR16 line[3U + sizeof(L"INSTALL") / sizeof(CHAR16) + 1U] = L"\r> ";
  UINTN length = 0;
  *confirmed = FALSE;
  GuBootSay(GuBootUiStr(action == L'I' ? GU_STR_CONFIRM_INSTALL : GU_STR_CONFIRM_REMOVE));
  GuBootSay(line);

  for (UINTN tick = 0; tick < GU_CONFIRM_TIMEOUT_SEC * 10U; tick++) {
    EFI_INPUT_KEY key;
    EFI_STATUS s = Table->ConIn->ReadKeyStroke(Table->ConIn, &key);
    if (s == EFI_SUCCESS) {
      CHAR16 c = GuUpperAscii(key.UnicodeChar);
      if (key.ScanCode == SCAN_ESC || c == 27)
        return EFI_SUCCESS;
      if (c == L'\r') {
        *confirmed = length == required && !memcmp(line + 3, word, length * sizeof(CHAR16));
        return EFI_SUCCESS;
      }
      if (c == L'\b') {
        if (length)
          length--;
      } else if (c >= L' ' && c <= L'~') {
        if (length == required)
          return EFI_SUCCESS;
        line[3U + length++] = c;
      }
      line[3U + length] = L' ';
      line[4U + length] = L'\0';
      GuBootSay(line);
    } else if (s != EFI_NOT_READY) {
      return s;
    }

    s = Table->BootServices->Stall(100000);
    if (s != EFI_SUCCESS)
      return s;
  }
  return EFI_SUCCESS;
}

#define GU_AUTO_INSTALL_SEC 10U
#define GU_SETUP_DONE_SEC 5U
#define GU_SETUP_FAILED_SEC 10U
#define GU_AUTO_CSM_SEC 12U
#define GU_AUTO_INSTALL_FLAG L"\\GPU-UNLOCK\\AUTOINST.FLG"

/* One-time permission to install without typing INSTALL. gpu-unlock.exe writes the file after the
 * user confirmed the setup without a USB stick in Windows. It is deleted BEFORE it is used, and it
 * only counts when it is really gone afterwards, so a failed start can never repeat itself.
 * It never counts on a USB stick, because a stick can be plugged into another PC. */
static BOOLEAN GuTakeAutoInstall(BOOLEAN *text_update) {
  *text_update = FALSE;
  if (OwnVolumeIsUsb || !Root || !Root->Open)
    return FALSE;

  EFI_FILE_PROTOCOL *f = NULL;
  EFI_STATUS s = Root->Open(Root, &f, GU_AUTO_INSTALL_FLAG,
                            EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0);
  if (s != EFI_SUCCESS || !f)
    return FALSE;
  /* The prefix only chooses the console. It never grants permission. */
  static const CHAR8 update[] = "GU-TEXT-UPDATE";
  CHAR8 prefix[sizeof(update) - 1U];
  UINTN bytes = sizeof(prefix);
  EFI_STATUS read = f->Read ? f->Read(f, &bytes, prefix) : EFI_UNSUPPORTED;
  *text_update = read != EFI_SUCCESS ||
      (bytes == sizeof(prefix) && !memcmp(prefix, update, sizeof(prefix)));
  s = f->Delete(f);

  EFI_FILE_PROTOCOL *left = NULL;
  EFI_STATUS again = Root->Open(Root, &left, GU_AUTO_INSTALL_FLAG, EFI_FILE_MODE_READ, 0);
  if (again == EFI_SUCCESS && left)
    (VOID)left->Close(left);
  BOOLEAN gone = s == EFI_SUCCESS && again == EFI_NOT_FOUND;
  GuLog("Boot request: AUTOINST.FLG used up (delete=%#llx, gone=%u)\n",
        (unsigned long long)s, gone);
  if (read != EFI_SUCCESS)
    GuLog("Boot request: could not read setup flag (status=%#llx)\n", (unsigned long long)read);
  return gone && read == EFI_SUCCESS;
}

/* Waits one second. key becomes Enter or Esc if the user pressed one of them, other keys do nothing. */
static EFI_STATUS GuWaitSecond(CHAR16 *key) {
  *key = 0;
  for (UINTN tick = 0; tick < 10U; tick++) {
    EFI_INPUT_KEY k;
    EFI_STATUS s = Table->ConIn->ReadKeyStroke(Table->ConIn, &k);
    if (s == EFI_SUCCESS) {
      if (k.ScanCode == SCAN_ESC || k.UnicodeChar == 27)
        *key = 27;
      else if (k.UnicodeChar == L'\r')
        *key = L'\r';
      if (*key)
        return EFI_SUCCESS;
    } else if (s != EFI_NOT_READY) {
      return s;
    }
    s = Table->BootServices->Stall(100000);
    if (s != EFI_SUCCESS)
      return s;
  }
  return EFI_SUCCESS;
}

/* Do not proceed with an invisible automatic update if firmware text output fails. */
static EFI_STATUS GuAutoLine(const CHAR16 *line) {
  if (GopCon.enabled && GopCon.gop) {
    GuBootSay(line);
    return EFI_SUCCESS;
  }
  if (Silent || !Table || !Table->ConOut || !Table->ConOut->OutputString)
    return EFI_UNSUPPORTED;
  return Table->ConOut->OutputString(Table->ConOut, (CHAR16 *)line);
}

/* Copies one line of a text without its line end. FALSE if the text has no such line. */
static BOOLEAN GuTextLine(const CHAR16 *text, UINTN number, CHAR16 *line, UINTN cap) {
  while (number > 0U) {
    while (*text && *text != L'\n')
      text++;
    if (!*text)
      return FALSE;
    text++;
    number--;
  }
  if (!*text)
    return FALSE;
  UINTN n = 0;
  while (text[n] && text[n] != L'\r' && text[n] != L'\n' && n + 1U < cap) {
    line[n] = text[n];
    n++;
  }
  line[n] = L'\0';
  return TRUE;
}

static BOOLEAN GuHasBlock(VOID) {
  return GopCon.enabled && GopCon.gop;
}

/* The rows of the block. Everything keeps its place, so that the user can read along. */
#define GU_ROW_TITLE 2U
#define GU_ROW_TOP 7U
#define GU_ROW_STEP(step) (GU_ROW_TOP + 2U * ((step) - 1U))
#define GU_ROW_COUNT 10U
#define GU_ROW_NOTE 14U
#define GU_ROW_RESULT 16U
#define GU_ROW_LEAVE 17U

static BOOLEAN SetupScreen;   /* The title of the setup is already there. */
static UINT32 SetupStep = 1U; /* The step that did not work if something fails now. */
static UINT32 SetupLeaveRow = GU_ROW_LEAVE;

/* A row of the block. Without it the line goes below the one before. */
static EFI_STATUS GuSetupRow(UINT32 row, const CHAR16 *line) {
  if (GuHasBlock()) {
    GopCon.cur_row = row;
    GopCon.cur_col = 0U;
    GuGopConWrite(&GopCon, *line ? L"\r " : L"\r");
    GuGopConWrite(&GopCon, line);
    return EFI_SUCCESS;
  }
  EFI_STATUS s = GuAutoLine(line);
  return s == EFI_SUCCESS ? GuAutoLine(L"\r\n") : s;
}

/* Line `number` of a text of the menu. */
static EFI_STATUS GuSetupText(UINT32 row, UINT32 text, UINTN number) {
  CHAR16 line[128];
  if (!GuTextLine(GuBootUiStr(text), number, line, sizeof(line) / sizeof(line[0])))
    return EFI_SUCCESS;
  return GuSetupRow(row, line);
}

static EFI_STATUS GuSetupTitle(UINT32 frame) {
  SetupScreen = TRUE;
  if (GuHasBlock()) {
    GopCon.frame = frame;
    GuGopConClear(&GopCon, Table);
  }
  EFI_STATUS s = GuSetupText(GU_ROW_TITLE, GU_STR_SEP_LINE, 0);
  if (s == EFI_SUCCESS) s = GuSetupText(GU_ROW_TITLE + 1U, GU_STR_MENU_TITLE, 0);
  if (s == EFI_SUCCESS) s = GuSetupText(GU_ROW_TITLE + 2U, GU_STR_SEP_LINE, 0);
  if (s == EFI_SUCCESS && !GuHasBlock()) s = GuAutoLine(L"\r\n");
  return s;
}

/* "... in 7 seconds". The text console writes over its last line, so a shorter text needs the spaces. */
static EFI_STATUS GuSetupSeconds(UINT32 row, UINT32 before, UINTN sec, UINT32 after, UINT32 after_one) {
  CHAR16 line[128], end[64];
  UINTN pos = GuStrCopy(line, 100U, GuBootUiStr(before));
  if (sec >= 10U)
    line[pos++] = (CHAR16)(L'0' + sec / 10U % 10U);
  line[pos++] = (CHAR16)(L'0' + sec % 10U);
  line[pos] = L'\0';
  if (GuTextLine(GuBootUiStr(sec == 1U ? after_one : after), 0, end, sizeof(end) / sizeof(end[0])))
    (VOID)GuStrCopy(line + pos, 128U - pos, end);
  if (GuHasBlock())
    return GuSetupRow(row, line);
  EFI_STATUS s = GuAutoLine(L"\r");
  if (s == EFI_SUCCESS) s = GuAutoLine(line);
  return s == EFI_SUCCESS ? GuAutoLine(L"  ") : s;
}

/* Counts down, then the driver is installed and the card is unlocked in the same start.
 * Esc goes to the normal menu, Enter does not wait. */
static EFI_STATUS GuAutoInstallCountdown(BOOLEAN *install) {
  static const struct { UINT32 row; UINTN line; } info[] = {
    {GU_ROW_COUNT + 1U, 0}, {GU_ROW_NOTE, 2}, {GU_ROW_RESULT, 4},
  };
  *install = FALSE;
  SetupStep = 1U;
  UINT32 row = GU_ROW_TOP;
  EFI_STATUS shown = GuSetupTitle(0U);
  if (shown == EFI_SUCCESS && MenuCsmStatus == GU_CSM_LEGACY_BIOS) {
    shown = GuSetupText(row++, GU_STR_CSM_LEGACY_BIOS, 0);
    if (shown == EFI_SUCCESS) shown = GuSetupText(row++, GU_STR_AUTO_NO_KEY, 0);
  } else if (shown == EFI_SUCCESS) {
    shown = GuSetupText(row++, GU_STR_AUTO_OK, 0);
  }
  if (shown == EFI_SUCCESS && MenuRebarStatus == GU_REBAR_DISABLED)
    shown = GuSetupText(row, GU_STR_REBAR_OFF, 0);
  for (UINTN i = 0; i < sizeof(info) / sizeof(info[0]) && shown == EFI_SUCCESS; i++)
    shown = GuSetupText(info[i].row, GU_STR_AUTO_INFO, info[i].line);
  if (shown != EFI_SUCCESS) return shown;

  CHAR16 key = 0;
  for (UINTN sec = GU_AUTO_INSTALL_SEC; sec > 0 && !key; sec--) {
    shown = GuSetupSeconds(GU_ROW_COUNT, GU_STR_AUTO_PFX, sec, GU_STR_AUTO_SFX, GU_STR_AUTO_SFX_ONE);
    if (shown == EFI_SUCCESS) shown = GuWaitSecond(&key);
    if (shown != EFI_SUCCESS) return shown;
  }
  SetupScreen = *install = key != 27;
  return GuHasBlock() ? EFI_SUCCESS : GuAutoLine(L"\r\n\r\n");
}

/* Long enough to see one step after the other. */
static VOID GuSetupPause(VOID) {
  if (Table && Table->BootServices && Table->BootServices->Stall)
    (VOID)Table->BootServices->Stall(1000000);
}

VOID GuSetupShow(GU_SETUP_STEP step) {
  switch (step) {
  case GU_SETUP_CARD:
    if (GuHasBlock())
      (VOID)GuSetupTitle(0U);
    (VOID)GuSetupText(GU_ROW_STEP(1U), GU_STR_ST_STEP12, 0);
    SetupStep = 2U;
    break;
  case GU_SETUP_FILES:
    (VOID)GuSetupText(GU_ROW_STEP(2U), GU_STR_ST_STEP12, 1);
    SetupStep = 3U;
    break;
  case GU_SETUP_UNLOCKING:
    /* The text console cannot come back to the first two lines, so it only gets the last one. */
    if (GuHasBlock()) {
      (VOID)GuSetupText(GU_ROW_STEP(3U), GU_STR_ST_PEND34, 0);
      (VOID)GuSetupText(GU_ROW_STEP(4U), GU_STR_ST_PEND34, 1);
    }
    (VOID)GuSetupText(GU_ROW_RESULT, GU_STR_ST_PEND34, 3);
    break;
  case GU_SETUP_SCREEN:
    if (GuHasBlock())
      (VOID)GuSetupRow(GU_ROW_RESULT, L"");
    (VOID)GuSetupText(GU_ROW_STEP(3U), GU_STR_ST_DISP_OK, 0);
    SetupStep = 4U;
    break;
  default:
    (VOID)GuSetupText(GU_ROW_STEP(4U), step == GU_SETUP_DONE_S3 ? GU_STR_ST_S3_DONE : GU_STR_ST_UNLOCK_OK, 0);
    if (GuUnlockIsCsmVideo(NULL)) {
      (VOID)GuSetupText(GU_ROW_NOTE, GU_STR_WARN_CSM_POST, 1);
      (VOID)GuSetupText(GU_ROW_NOTE + 1U, GU_STR_WARN_CSM_POST, 2);
    }
    GuGopConSetFrame(&GopCon, GU_GOP_GREEN);
    (VOID)GuSetupText(GU_ROW_RESULT, GU_STR_AUTO_DONE, 0);
    SetupLeaveRow = GU_ROW_LEAVE;
    return; /* GuSetupLeave() waits. */
  }
  GuSetupPause();
}

/* The line of a finished step, but with [FAILED] instead of [ OK ]. */
static VOID GuSetupStepFailed(UINT32 step) {
  static const struct { UINT32 text; UINTN line; } done[] = {
    {GU_STR_ST_STEP12, 0}, {GU_STR_ST_STEP12, 1}, {GU_STR_ST_DISP_OK, 0}, {GU_STR_ST_UNLOCK_OK, 0},
  };
  CHAR16 line[128];
  if (!GuTextLine(GuBootUiStr(done[step - 1U].text), done[step - 1U].line, line, 100U))
    return;
  for (UINTN i = 0; line[i]; i++) {
    if (!memcmp(line + i, L"[ OK ]", 6U * sizeof(CHAR16))) {
      (VOID)GuStrCopy(line + i, 128U - i, GuBootUiStr(GU_STR_AUTO_MARK));
      break;
    }
  }
  (VOID)GuSetupRow(GU_ROW_STEP(step), line);
}

VOID GuSetupFailed(UINT32 reason) {
  UINT32 row = GU_ROW_STEP(SetupStep);
  if (SetupStep == 1U && (GuHasBlock() || !SetupScreen))
    (VOID)GuSetupTitle(0U);
  GuGopConSetFrame(&GopCon, GU_GOP_RED);
  for (UINT32 r = row + 1U; r < GU_GOP_CON_ROWS && GuHasBlock(); r++)
    (VOID)GuSetupRow(r, L"");
  GuSetupStepFailed(SetupStep);
  (VOID)GuSetupText(row + 3U, GU_STR_AUTO_FAILED, 0);
  CHAR16 line[128] = L" "; /* These texts start one column further left than the ones here. */
  if (reason < GU_STR_COUNT && GuTextLine(GuBootUiStr(reason), 1, line + 1, 127U))
    (VOID)GuSetupRow(row + 4U, line);
  (VOID)GuSetupText(row + 5U, GU_STR_AUTO_HELP, 0);
  SetupLeaveRow = row + 6U;
}

VOID GuSetupLeave(BOOLEAN worked) {
  for (UINTN sec = worked ? GU_SETUP_DONE_SEC : GU_SETUP_FAILED_SEC; sec > 0; sec--) {
    (VOID)GuSetupSeconds(SetupLeaveRow, GU_STR_AUTO_WIN_PFX, sec, GU_STR_AUTO_WIN_SFX, GU_STR_AUTO_WIN_SFX_ONE);
    GuSetupPause();
  }
  if (!GuHasBlock())
    (VOID)GuAutoLine(L"\r\n");
  SetupScreen = FALSE;
}

/* With legacy CSM video the screen may stay black after the unlock, and nobody chose it here.
 * So nothing is installed and nothing is unlocked. The program in Windows reads the log line
 * (src/win/src/logs.rs) and says what to change in the BIOS. */
static EFI_STATUS GuAutoStopForCsm(VOID) {
  GuLog("Setup from Windows: stopped, legacy CSM video is active in the BIOS; nothing was changed\n");
  EFI_STATUS shown = GuSetupTitle(GU_GOP_AMBER);
  UINT32 row = GU_ROW_TOP;
  CHAR16 line[128];
  for (UINTN n = 0; shown == EFI_SUCCESS && GuTextLine(GuBootUiStr(GU_STR_AUTO_CSM), n, line, 128U); n++)
    shown = GuSetupRow(row++, line);
  if (shown == EFI_SUCCESS) shown = GuSetupText(row, GU_STR_AUTO_NO_KEY, 0);
  SetupScreen = FALSE;
  if (shown != EFI_SUCCESS) return shown;
  for (UINTN sec = 0; sec < GU_AUTO_CSM_SEC; sec++) {
    CHAR16 key;
    EFI_STATUS s = GuWaitSecond(&key);
    if (s != EFI_SUCCESS || key)
      return s;
  }
  return EFI_SUCCESS;
}

EFI_STATUS GuBootChoose(CHAR16 *choice) {

  if (!choice || !Table || !Table->ConIn || !Table->ConIn->ReadKeyStroke)
    return EFI_UNSUPPORTED;

  *choice = L'S';

  /* Consume the one-shot request before trying any graphics operation (#117).
   * Disable lazy attachment as well, including on Esc and after GuBootUnsilence. */
  BOOLEAN text_update = FALSE;
  BOOLEAN automatic = GuTakeAutoInstall(&text_update);
  /* Windows lets the older driver rest for an update. If it has run anyway, it has already
   * reconnected the display, and the graphical console could freeze (#117). */
  if (automatic && !text_update && AutoTargets && GuIsUnlocked()) {
    GuLog("Boot update: the card is already unlocked, so an older driver has run\n");
    text_update = TRUE;
  }
  if (text_update) {
    GopCon.enabled = FALSE;
    GopConNeedsInit = FALSE;
    GuGopConDetach(&GopCon);
    if (!automatic) {
      GuLog("Boot request: update flag read or deletion unconfirmed; skipping setup\n");
      return EFI_ACCESS_DENIED;
    }
    GuLog("Boot update: starting UEFI text console (#117)\n");
  }

  BOOLEAN hide_s3 = FALSE;
  if (Root && Root->Open) {
    EFI_FILE_PROTOCOL *cfg = NULL;
    EFI_STATUS cs = Root->Open(Root, &cfg, L"EFI\\BOOT\\hide_s3.cfg",
                               EFI_FILE_MODE_READ, 0);
    if (cs == EFI_SUCCESS && cfg) {
      hide_s3 = TRUE;
      if (cfg->Close)
        cfg->Close(cfg);
    }
  }
  if (!MenuS3Available && !hide_s3) {
    GuLog("Boot menu: [P] hidden - ACPI S3 persistence is not supported when every GPU is Turing\n");
    hide_s3 = TRUE;
  }

  if (GopCon.enabled) {
    if (!GopCon.gop && GopConNeedsInit) {
      GopConNeedsInit = FALSE;
      GuLog("Boot graphics: starting GOP console attachment\n");
      if (!GuGopConAttach(&GopCon, Table, TRUE))
        GuLog("Boot console: text fallback (GOP attachment declined)\n");
    }
    if (GopCon.gop) {
      if (!MenuLangExplicit)
        MenuLang = GuReadLangConfig();
      GuLog("Boot console: GOP %ux%u scaled %ux lang=%u csm=%u rebar=%u\n",
            (unsigned)GopCon.h_res, (unsigned)GopCon.v_res,
            (unsigned)GopCon.scale, (unsigned)MenuLang, (unsigned)MenuCsmStatus,
            (unsigned)MenuRebarStatus);
    }
  }

  BOOLEAN cancelled = FALSE;
  if (automatic) {
    BOOLEAN csm = MenuCsmStatus == GU_CSM_VIDEO_ACTIVE, install = FALSE;
    /* Consume even a refused request. It must not grant an unattended retry. */
    if (!AutoTargets) {
      GuLog("Setup from Windows: stopped, no supported GPU found; nothing was installed\n");
      (VOID) GuBootSyncLog();
      GuSetupFailed(GU_STR_COUNT);
      GuSetupLeave(FALSE);
      return EFI_SUCCESS;
    }
    if (!AutoVideoKnown) {
      GuLog("Setup from Windows: stopped, GPU video check inconclusive; nothing was installed\n");
      (VOID) GuBootSyncLog();
      GuSetupFailed(GU_STR_COUNT);
      GuSetupLeave(FALSE);
      return EFI_SUCCESS;
    }
    if (csm && AutoTargets == 1 && GuCsmAutoOnSecondary(Table)) {
      GuLog("Setup from Windows: AUTOINST.FLG allowed, no legacy BIOS or VGA decode, active console on another GPU (#121)\n");
      csm = FALSE;
    }
    if (text_update && !csm) GuLog("Boot update: starting text countdown (#117)\n");
    EFI_STATUS s = csm ? GuAutoStopForCsm() : GuAutoInstallCountdown(&install);
    if (text_update) GuLog("Boot console: UEFI text update returned status=%#llx\n", (unsigned long long)s);
    if (s != EFI_SUCCESS || csm || install) {
      if (GopCon.enabled && GopCon.gop)
        GuGopConClear(&GopCon, Table);
      if (s == EFI_SUCCESS && install)
        *choice = GU_CHOICE_AUTOMATIC;
      return s;
    }
    cancelled = TRUE;
  }

  GuRenderChooseMenu(hide_s3);
  if (cancelled)
    GuBootSay(GuBootUiStr(GU_STR_CONFIRM_CANCELLED));

  BOOLEAN paused = FALSE;
  UINTN tick = 0;

  while (paused || tick < GU_BOOT_TIMEOUT_SEC * 10) {
    if (!paused && tick % 10 == 0) {
      UINTN remaining = GU_BOOT_TIMEOUT_SEC - (tick / 10);
      GuPrintCountdownPrompt(hide_s3, remaining, tick > 0);
    }

    EFI_INPUT_KEY key;
    EFI_STATUS s = Table->ConIn->ReadKeyStroke(Table->ConIn, &key);

    if (s == EFI_SUCCESS) {
      if (key.UnicodeChar == ' ' && !paused) {
        paused = TRUE;
        GuBootSay(GuBootUiStr(hide_s3 ? GU_STR_PAUSED_NOS3 : GU_STR_PAUSED_ALL));
        continue;
      }

      CHAR16 c = GuUpperAscii(key.UnicodeChar);

      if (c == L'L' && GopCon.enabled && GopCon.gop) {
        MenuLang = (MenuLang + 1U) % GU_LANG_COUNT;
        MenuLangExplicit = TRUE;
        paused = TRUE;
        GuLog("Boot menu language switched: lang=%u (countdown paused)\n", (unsigned)MenuLang);
        GuRenderChooseMenu(hide_s3);
        GuBootSay(GuBootUiStr(hide_s3 ? GU_STR_PAUSED_NOS3 : GU_STR_PAUSED_ALL));
        continue;
      }

      if (key.ScanCode == SCAN_ESC || c == 27)
        c = L'S'; /* Esc */
      if (c == L'I' || c == L'R') {
        BOOLEAN confirmed;
        s = GuConfirmNvramAction(c, &confirmed);
        if (s != EFI_SUCCESS) {
          if (GopCon.enabled && GopCon.gop)
            GuGopConClear(&GopCon, Table);
          return s;
        }
        if (!confirmed) {
          GuRenderChooseMenu(hide_s3);
          GuBootSay(GuBootUiStr(GU_STR_CONFIRM_CANCELLED));
          if (paused)
            GuBootSay(GuBootUiStr(hide_s3 ? GU_STR_PAUSED_NOS3 : GU_STR_PAUSED_ALL));
          else if (tick % 10U != 0)
            GuPrintCountdownPrompt(hide_s3, GU_BOOT_TIMEOUT_SEC - tick / 10U, FALSE);
          continue;
        }
      }
      if (c == L'U' || c == L'I' || c == L'R' || c == L'S' || (c == L'P' && !hide_s3)) {
        GuBootSay(L"\r\n");
        *choice = c;
        if (GopCon.enabled && GopCon.gop)
          GuGopConClear(&GopCon, Table);
        return EFI_SUCCESS;
      }

    } else if (s != EFI_NOT_READY) {
      if (GopCon.enabled && GopCon.gop)
        GuGopConClear(&GopCon, Table);
      return s;
    }

    s = Table->BootServices->Stall(100000);
    if (s != EFI_SUCCESS) {
      if (GopCon.enabled && GopCon.gop)
        GuGopConClear(&GopCon, Table);
      return s;
    }

    if (!paused)
      tick++;
  }

  GuPrintCountdownPrompt(hide_s3, 0, TRUE);
  GuBootSay(GuBootUiStr(GU_STR_TIMEOUT_HDR));
  GuBootSay(ActiveLogName);
  GuBootSay(GuBootUiStr(GU_STR_TIMEOUT_FTR));
  if (Table->BootServices && Table->BootServices->Stall)
    Table->BootServices->Stall(2000000);

  return EFI_SUCCESS;
}

EFI_STATUS GuBootSyncLog(VOID) {
  if (!Log || !Root)
    return EFI_SUCCESS;

  EFI_STATUS s = Log->Flush(Log);
  EFI_STATUS closed = Log->Close(Log);
  Log = NULL;
  if (s == EFI_SUCCESS)
    s = closed;

  EFI_FILE_PROTOCOL *reopened = NULL;
  EFI_STATUS rs = Root->Open(
      Root, &reopened, ActiveLogName,
      EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0);
  if (rs == EFI_SUCCESS && reopened) {
    (VOID)reopened->SetPosition(reopened, ~(UINT64)0);
    Log = reopened;
  } else if (s == EFI_SUCCESS) {
    s = rs;
  }

  return s;
}

EFI_STATUS GuBootClose(VOID) {

  EFI_STATUS s = EFI_SUCCESS;
  GuGopConDetach(&GopCon);
  GopCon.enabled = FALSE;

  if (Log) {
    s = Log->Flush(Log);
    EFI_STATUS closed = Log->Close(Log);
    Log = NULL;
    if (s == EFI_SUCCESS)
      s = closed;
  }

  if (Root) {
    EFI_STATUS closed = Root->Close(Root);
    Root = NULL;
    if (s == EFI_SUCCESS)
      s = closed;
  }

  return s;
}

static size_t GuFormat(char *Destination, size_t Capacity, const char *Format, ...) {
  va_list args;
  va_start(args, Format);
  size_t n = GuFormatV(Destination, Capacity, Format, args);
  va_end(args);
  return n;
}

static VOID GuBootAppendBuffer(const CHAR8 *Buffer, UINTN Bytes) {
  if (!Buffer || Bytes == 0 || !Table || !Table->BootServices || !OwnVolume)
    return;
  EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *fs = NULL;
  EFI_FILE_PROTOCOL *root = NULL;
  EFI_STATUS s = Table->BootServices->HandleProtocol(OwnVolume, &FsGuid, (VOID **)&fs);
  if (EFI_ERROR(s) || !fs)
    return;
  s = fs->OpenVolume(fs, &root);
  if (EFI_ERROR(s) || !root)
    return;
  EFI_FILE_PROTOCOL *log = NULL;
  s = root->Open(root, &log, ActiveLogName, EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0);
  if (s == EFI_SUCCESS && log) {
    (VOID)log->SetPosition(log, ~(UINT64)0);
    UINTN bytes = Bytes;
    (VOID)log->Write(log, &bytes, (VOID *)Buffer);
    (VOID)log->Flush(log);
    (VOID)log->Close(log);
  }
  (VOID)root->Close(root);
}

VOID GuBootAppendLog(const char *Format, ...) {
  if (!Format)
    return;
  CHAR8 buffer[512];
  va_list args;
  va_start(args, Format);
  size_t n = GuFormatV(buffer, sizeof(buffer), Format, args);
  va_end(args);
  if (n == (size_t)-1 || n == 0 || n >= sizeof(buffer))
    return;
  if (Log) {
    UINTN bytes = n;
    (VOID)Log->Write(Log, &bytes, buffer);
    (VOID)Log->Flush(Log);
    return;
  }
  GuBootAppendBuffer(buffer, (UINTN)n);
}

static VOID GuBootLogError(EFI_STATUS ErrorStatus) {
  CHAR8 buffer[256];
  size_t n = GuFormat(buffer, sizeof(buffer),
                      "\n[FATAL ERROR] StartImage(Windows) returned failure: %#llx!\n",
                      (unsigned long long)ErrorStatus);
  if (n != (size_t)-1 && n < sizeof(buffer)) {
    GuBootAppendBuffer(buffer, (UINTN)n);
  }
}

EFI_STATUS GuBootWindows(VOID) {

  if (!Windows)
    return EFI_NOT_READY;

  /* Plan C: Refresh shadow chain from live ACPI tables and install EBS hook before Windows */
  (VOID)GuAcpiRefreshShadowChain(NULL);
  (VOID)GuAcpiInstallEbsHook(Table);

  /* Apply Shadow ACPI tables immediately before StartImage(Windows) */
  (VOID)GuAcpiApplyShadowConfigTable();

  GuLog("GuBootWindows: Calling StartImage(Windows=%p)...\n", Windows);
  GuGopConClose(&GopCon, Table, TRUE);
  (VOID)GuBootClose();

  EFI_STATUS s = Table->BootServices->StartImage(Windows, NULL, NULL);

  /* If StartImage returns (error or exit), cleanly uninstall hook and restore config table */
  (VOID)GuAcpiUninstallEbsHook(Table);
  (VOID)GuAcpiRestoreConfigTable();

  if (EFI_ERROR(s)) {
    GuBootLogError(s);
  }

  return s;
}

VOID GuBootHalt(VOID) {
  /* Ensure any active ExitBootServices hook is cleanly uninstalled on halt */
  (VOID)GuAcpiUninstallEbsHook(Table);

  if (Table && Table->ConIn && Table->ConIn->ReadKeyStroke) {
    EFI_INPUT_KEY discard;
    while (Table->ConIn->ReadKeyStroke(Table->ConIn, &discard) == EFI_SUCCESS)
      ;
  }
  if (!GopCon.enabled && Table && Table->ConOut && Table->ConOut->Reset) {
    Table->ConOut->Reset(Table->ConOut, FALSE);
  }
  GuBootUnsilence();

  GuBootSay(GuBootUiStr(GU_STR_HALT_HDR));
  GuBootSay(ActiveLogName);
  GuBootSay(GuBootUiStr(GU_STR_HALT_FTR));

  /* Live countdown for the automatic reboot. A key press ends it early. */
#define GU_HALT_REBOOT_SEC 15U
  BOOLEAN key_pressed = FALSE;
  for (UINTN sec = GU_HALT_REBOOT_SEC; sec > 0 && !key_pressed; sec--) {
    GuBootSayCountdown(GuBootUiStr(sec == GU_HALT_REBOOT_SEC ? GU_STR_REBOOT_PFX_INIT
                                                             : GU_STR_REBOOT_PFX_OVER),
                       sec, GuBootUiStr(GU_STR_REBOOT_SFX));
    for (UINTN tick = 0; tick < 10 && !key_pressed; tick++) {
      EFI_INPUT_KEY key;
      if (Table && Table->ConIn && Table->ConIn->ReadKeyStroke &&
          Table->ConIn->ReadKeyStroke(Table->ConIn, &key) == EFI_SUCCESS)
        key_pressed = TRUE;
      else if (Table && Table->BootServices && Table->BootServices->Stall)
        Table->BootServices->Stall(100000);
    }
  }

  GuBootSay(GuBootUiStr(GU_STR_REBOOT_NOW));
  if (Table && Table->BootServices && Table->BootServices->Stall)
    Table->BootServices->Stall(500000);

  if (Table && Table->RuntimeServices && Table->RuntimeServices->ResetSystem) {
    Table->RuntimeServices->ResetSystem(EfiResetCold, EFI_SUCCESS, 0, NULL);
  }

#if defined(_MSC_VER)

  for (;;)
    ;

#else

  for (;;)
    __asm__ volatile("pause");

#endif
}
