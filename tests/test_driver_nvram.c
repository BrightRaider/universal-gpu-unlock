/* SPDX-License-Identifier: GPL-2.0-only */
/* MSVC host test for src/driver_nvram.c: the [I] and [R] boot-menu options
 * against a mock NVRAM, a mock USB volume and a mock internal ESP.
 * Run with tests/Run-MsvcHostTests.ps1. */
#include "../src/driver_nvram.c"

int printf(const char *, ...);
void *malloc(size_t);
void free(void *);

VOID GuLog(const char *format, ...) { (void)format; }
static EFI_HANDLE TargetEsp;
EFI_HANDLE GuBootGetTargetEspVolume(VOID) { return TargetEsp; }
static const GU_ARCH_ASSETS *MockArchAssets = NULL;
static const GU_ARCH_ASSETS *MockAdaAssets = NULL;
static const GU_ARCH_ASSETS *MockAmpereAssets = NULL;
static const GU_ARCH_ASSETS *MockTuringAssets = NULL;
const GU_ARCH_ASSETS *GuGetArchAssets(VOID) { return MockArchAssets; }
const GU_ARCH_ASSETS *GuGetArchAssetsFor(BOOLEAN is_ampere, BOOLEAN is_turing) {
  if (is_turing) return MockTuringAssets;
  return is_ampere ? MockAmpereAssets : MockAdaAssets;
}

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

/* ---- Mock NVRAM ---- */
typedef struct { CHAR16 name[32]; UINT8 data[2048]; UINTN size; int used; } VAR;
static VAR Vars[300];
static int writes;
static EFI_STATUS order_err;
static int corrupt_entry_readback;

static int weq(const CHAR16 *a, const CHAR16 *b) { while (*a && *a == *b) { a++; b++; } return *a == *b; }
static void wcopy(CHAR16 *d, const CHAR16 *s, UINTN max) {
  UINTN i = 0;
  while (s[i] && i + 1 < max) { d[i] = s[i]; i++; }
  d[i] = 0;
}
static VAR *find(const CHAR16 *n) {
  for (int i = 0; i < 300; i++) if (Vars[i].used && weq(Vars[i].name, n)) return &Vars[i];
  return NULL;
}
static void put(const CHAR16 *n, const void *d, UINTN s) {
  VAR *v = find(n);
  for (int i = 0; i < 300 && !v; i++) if (!Vars[i].used) v = &Vars[i];
  wcopy(v->name, n, 32);
  memcpy(v->data, d, s);
  v->size = s;
  v->used = 1;
}
static EFI_STATUS EFIAPI GetVar(CHAR16 *n, EFI_GUID *g, UINT32 *a, UINTN *s, VOID *d) {
  (void)g; (void)a;
  if (order_err && weq(n, L"DriverOrder")) return order_err;
  VAR *v = find(n);
  if (!v) return EFI_NOT_FOUND;
  if (*s < v->size) { *s = v->size; return EFI_BUFFER_TOO_SMALL; }
  memcpy(d, v->data, v->size);
  if (corrupt_entry_readback && writes && weq(n, L"Driver0000")) {
    ((UINT8 *)d)[0] ^= 1;
    corrupt_entry_readback = 0;
  }
  *s = v->size;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI SetVar(CHAR16 *n, EFI_GUID *g, UINT32 a, UINTN s, VOID *d) {
  (void)g; (void)a;
  writes++;
  if (!s) { VAR *v = find(n); if (v) v->used = 0; return EFI_SUCCESS; }
  put(n, d, s);
  return EFI_SUCCESS;
}

/* ---- Mock volumes: USB stick (handle 2) and internal ESP (handle 3) ---- */
#define FILE_BYTES 4096U
#define USB_HANDLE      ((EFI_HANDLE)(UINTN)2)
#define ESP_HANDLE      ((EFI_HANDLE)(UINTN)3)
#define UNLOCK_HANDLE   ((EFI_HANDLE)(UINTN)4)
#define SMALLFAT_HANDLE ((EFI_HANDLE)(UINTN)5)
#define DATAFAT_HANDLE  ((EFI_HANDLE)(UINTN)6)
typedef struct VOL VOL;
typedef struct { EFI_FILE_PROTOCOL p; VOL *v; int kind; UINTN slot; int is_legacy; } MFILE;
enum { MF_ROOT = 0, MF_EFI_DIR, MF_DRIVERS_DIR, MF_ASSETS_DIR, MF_RFILE, MF_WDRIVER, MF_WASSET, MF_TU_ASSET };
struct VOL {
  EFI_SIMPLE_FILE_SYSTEM_PROTOCOL fs; /* must stay first */
  UINT8 path[64];
  const CHAR16 *files[8];
  int has_bootmgfw, has_fs_info, read_only, fail_write, short_write, deleted, fail_after_writes;
  int has_efi_dir, has_drivers_dir, has_assets_dir, driver_present, asset_present;
  int tu_dir_present, tu_asset_present, tu_asset_deleted, tu_dir_deleted;
  UINT8 file_fill_byte, tu_asset_fill_byte;
  UINT64 dir_cursor, src_pos;
  UINT64 vol_size, free_space, asset_written_bytes, src_file_size, tu_asset_bytes;
  CHAR16 label[32];
  UINTN written, total_writes, write_calls;
  CHAR16 written_name[64];
  MFILE root, dir, sub_efi, sub_assets, sub_tu_assets, rfile, wfile, wasset, tu_asset;
  MFILE updates[GU_DRIVER_UPDATE_SLOTS];
  MFILE legacy_updates[GU_DRIVER_UPDATE_SLOTS];
  UINTN update_bytes[GU_DRIVER_UPDATE_SLOTS];
  UINTN legacy_update_bytes[GU_DRIVER_UPDATE_SLOTS];
  int corrupt_update;
};
static VOL Usb, Esp, UnlockVol, SmallFatVol, DataFatVol;
static int esp_present, unlock_present, small_fat_present, data_fat_present;

static EFI_STATUS EFIAPI FOpen(EFI_FILE_PROTOCOL *This, EFI_FILE_PROTOCOL **New, CHAR16 *Name, UINT64 Mode, UINT64 Attr) {
  MFILE *mf = (MFILE *)This;
  VOL *v = mf->v;
  if (Attr & EFI_FILE_DIRECTORY) {
    /* Enforce real UEFI FatDxe rule: Open(..., CREATE, DIRECTORY) cannot create
     * multi-segment paths unless all intermediate parent directories exist. */
    if (mf->kind == MF_ROOT) {
      if (weq(Name, L"\\EFI\\Drivers") || weq(Name, L"EFI\\Drivers")) {
        if (!v->has_efi_dir) return EFI_NOT_FOUND;
        v->has_drivers_dir = 1;
        *New = &v->dir.p;
        return EFI_SUCCESS;
      }
      if (weq(Name, L"EFI") || weq(Name, L"\\EFI")) {
        v->has_efi_dir = 1;
        *New = &v->sub_efi.p;
        return EFI_SUCCESS;
      }
      if (weq(Name, L"AD102-ASSETS") || weq(Name, L"\\AD102-ASSETS")) {
        v->has_assets_dir = 1;
        *New = &v->sub_assets.p;
        return EFI_SUCCESS;
      }
      if (weq(Name, L"TU102-ASSETS") || weq(Name, L"\\TU102-ASSETS")) {
        v->tu_dir_present = 1;
        *New = &v->sub_tu_assets.p;
        return EFI_SUCCESS;
      }
      if (weq(Name, L"Drivers")) return EFI_NOT_FOUND;
    } else if (mf->kind == MF_EFI_DIR) {
      if (weq(Name, L"Drivers")) {
        if (!v->has_efi_dir) return EFI_NOT_FOUND;
        v->has_drivers_dir = 1;
        *New = &v->dir.p;
        return EFI_SUCCESS;
      }
    }
    return EFI_NOT_FOUND;
  }
  if ((mf->kind == MF_ROOT) && (weq(Name, L"\\TU102-ASSETS") || weq(Name, L"TU102-ASSETS"))) {
    if (!v->tu_dir_present) return EFI_NOT_FOUND;
    v->dir_cursor = 0;
    *New = &v->sub_tu_assets.p;
    return EFI_SUCCESS;
  }
  if (!(Mode & EFI_FILE_MODE_CREATE)) {
    for (int i = 0; i < 8; i++) {
      if (v->files[i] && weq(Name, v->files[i])) {
        if (weq(Name, L"\\TU102-ASSETS\\booter_load_tu102.bin")) {
          v->src_pos = 0;
          *New = &v->tu_asset.p;
        } else {
          *New = &v->rfile.p;
        }
        return EFI_SUCCESS;
      }
    }
  }
  if ((mf->kind == MF_ASSETS_DIR && (weq(Name, L"booter_load_tu102.bin"))) ||
      (mf->kind == MF_ROOT && weq(Name, L"\\TU102-ASSETS\\booter_load_tu102.bin"))) {
    if (!(Mode & EFI_FILE_MODE_CREATE) && !v->tu_asset_present) return EFI_NOT_FOUND;
    if (Mode & EFI_FILE_MODE_CREATE) {
      v->tu_dir_present = 1;
      v->tu_asset_present = 1;
      v->tu_asset_bytes = 0;
      v->tu_asset_fill_byte = v->file_fill_byte ? v->file_fill_byte : 0xab;
    }
    *New = &v->tu_asset.p;
    return EFI_SUCCESS;
  }
  for (UINTN i = 1; i <= GU_DRIVER_UPDATE_SLOTS; i++) {
    CHAR16 path[GU_DRIVER_UPDATE_MAX_CHARS];
    DriverUpdatePath(path, i);
    if (weq(Name, path) || weq(Name, path + sizeof(L"\\EFI\\Drivers\\") / sizeof(CHAR16) - 1)) {
      if (!(Mode & EFI_FILE_MODE_CREATE) && !v->update_bytes[i - 1]) return EFI_NOT_FOUND;
      *New = &v->updates[i - 1].p;
      return EFI_SUCCESS;
    }
    CHAR16 leg_path[sizeof(DriverLegacyUpdateTemplate) / sizeof(CHAR16)];
    DriverLegacyUpdatePath(leg_path, i);
    if (weq(Name, leg_path) || weq(Name, leg_path + sizeof(L"\\EFI\\Drivers\\") / sizeof(CHAR16) - 1)) {
      if (!(Mode & EFI_FILE_MODE_CREATE) && !v->legacy_update_bytes[i - 1]) return EFI_NOT_FOUND;
      *New = &v->legacy_updates[i - 1].p;
      return EFI_SUCCESS;
    }
  }
  if (Mode & EFI_FILE_MODE_CREATE) {
    wcopy(v->written_name, Name, 64);
    if (weq(Name, L"AdaUnlockDxe.efi")) {
      v->driver_present = 1;
      *New = &v->wfile.p;
    } else {
      v->asset_present = 1;
      *New = &v->wasset.p;
    }
    return EFI_SUCCESS;
  }
  if (v->has_bootmgfw && weq(Name, L"\\EFI\\Microsoft\\Boot\\bootmgfw.efi")) { *New = &v->rfile.p; return EFI_SUCCESS; }
  /* An existing copy, opened by full path ([R]) or relative to \EFI\Drivers (copy). */
  if (v->driver_present && (weq(Name, L"\\EFI\\Drivers\\AdaUnlockDxe.efi") || weq(Name, L"AdaUnlockDxe.efi"))) {
    *New = &v->wfile.p;
    return EFI_SUCCESS;
  }
  return EFI_NOT_FOUND;
}
static EFI_STATUS EFIAPI FClose(EFI_FILE_PROTOCOL *This) { (void)This; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI FFlush(EFI_FILE_PROTOCOL *This) { (void)This; return EFI_SUCCESS; }
static EFI_STATUS EFIAPI FSetPosition(EFI_FILE_PROTOCOL *This, UINT64 Position) {
  MFILE *mf = (MFILE *)This;
  if (mf->kind == MF_ASSETS_DIR) mf->v->dir_cursor = Position;
  else mf->v->src_pos = Position;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI FDelete(EFI_FILE_PROTOCOL *This) {
  MFILE *mf = (MFILE *)This;
  VOL *v = mf->v;
  if (mf->slot) {
    if (mf->is_legacy) v->legacy_update_bytes[mf->slot - 1] = 0;
    else v->update_bytes[mf->slot - 1] = 0;
  } else if (mf->kind == MF_WDRIVER) {
    v->deleted++;
    v->written = 0;
    v->driver_present = 0;
  } else if (mf->kind == MF_WASSET) {
    v->asset_present = 0;
  } else if (mf->kind == MF_TU_ASSET) {
    v->tu_asset_present = 0;
    v->tu_asset_bytes = 0;
    v->tu_asset_deleted++;
  } else if (mf->kind == MF_ASSETS_DIR) {
    if (v->tu_asset_present) return EFI_WARN_DELETE_FAILURE;
    v->tu_dir_present = 0;
    v->tu_dir_deleted++;
  }
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI FRead(EFI_FILE_PROTOCOL *This, UINTN *Size, VOID *Buffer) {
  MFILE *mf = (MFILE *)This;
  VOL *v = mf->v;
  if (mf->kind == MF_ASSETS_DIR) {
    if (!v->tu_dir_present) {
      *Size = 0;
      return EFI_SUCCESS;
    }
    /* Emulate real EDK2 FatDxe returning "." (84 B) and ".." (86 B) before child files
     * using offsetof(EFI_FILE_INFO, FileName) + string bytes (strictly < 88 B sizeof(EFI_FILE_INFO)). */
    const CHAR16 *entry_name = NULL;
    UINTN name_bytes = 0;
    UINT64 attr = 0;
    UINT64 fsz = 0;
    if (v->dir_cursor == 0) {
      entry_name = L".";
      name_bytes = sizeof(L".");
      attr = EFI_FILE_DIRECTORY;
    } else if (v->dir_cursor == 1) {
      entry_name = L"..";
      name_bytes = sizeof(L"..");
      attr = EFI_FILE_DIRECTORY;
    } else if (v->dir_cursor == 2 && v->tu_asset_present) {
      entry_name = L"booter_load_tu102.bin";
      name_bytes = sizeof(L"booter_load_tu102.bin");
      fsz = v->tu_asset_bytes ? v->tu_asset_bytes : FILE_BYTES;
    } else {
      *Size = 0;
      return EFI_SUCCESS;
    }
    UINTN need = (UINTN)offsetof(EFI_FILE_INFO, FileName) + name_bytes;
    if (*Size < need) { *Size = need; return EFI_BUFFER_TOO_SMALL; }
    memset(Buffer, 0, need);
    EFI_FILE_INFO *info = (EFI_FILE_INFO *)Buffer;
    info->Size = need;
    info->FileSize = fsz;
    info->Attribute = attr;
    memcpy(info->FileName, entry_name, name_bytes);
    *Size = need;
    v->dir_cursor++;
    return EFI_SUCCESS;
  }
  if (mf->kind == MF_TU_ASSET) {
    UINT8 fill = v->tu_asset_fill_byte ? v->tu_asset_fill_byte : (v->file_fill_byte ? v->file_fill_byte : 0xab);
    memset(Buffer, fill, *Size);
    return EFI_SUCCESS;
  }
  UINT8 fill = (mf->slot && !mf->is_legacy && v->corrupt_update) ? 0xcd : (v->file_fill_byte ? v->file_fill_byte : 0xab);
  memset(Buffer, fill, *Size);
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI FWrite(EFI_FILE_PROTOCOL *This, UINTN *Size, VOID *Buffer) {
  MFILE *mf = (MFILE *)This;
  VOL *v = mf->v;
  if (v->fail_write) return EFI_DEVICE_ERROR;
  if (v->fail_after_writes && v->total_writes >= (UINTN)v->fail_after_writes) return EFI_VOLUME_FULL;
  if (v->has_fs_info && v->free_space < *Size) return EFI_VOLUME_FULL;
  if (v->short_write) *Size /= 2;
  v->write_calls++;
  if (mf->slot) {
    if (mf->is_legacy) v->legacy_update_bytes[mf->slot - 1] += *Size;
    else v->update_bytes[mf->slot - 1] += *Size;
  } else if (mf->kind == MF_WDRIVER) {
    v->written += *Size;
    if (*Size > 0 && Buffer) v->file_fill_byte = ((const UINT8 *)Buffer)[0];
  } else if (mf->kind == MF_TU_ASSET) {
    v->tu_asset_bytes += *Size;
    if (*Size > 0 && Buffer) v->tu_asset_fill_byte = ((const UINT8 *)Buffer)[0];
  }
  v->total_writes++;
  v->asset_written_bytes += *Size;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI FGetInfo(EFI_FILE_PROTOCOL *This, EFI_GUID *Type, UINTN *Size, VOID *Buffer) {
  MFILE *mf = (MFILE *)This;
  VOL *v = mf->v;
  if (Type && !memcmp(Type, &FsInfoGuid, sizeof(*Type))) {
    if (!v->has_fs_info) return EFI_UNSUPPORTED;
    UINTN need = sizeof(GU_EFI_FILE_SYSTEM_INFO) + 64;
    if (*Size < need) { *Size = need; return EFI_BUFFER_TOO_SMALL; }
    memset(Buffer, 0, need);
    GU_EFI_FILE_SYSTEM_INFO *fsi = Buffer;
    fsi->Size = need;
    fsi->ReadOnly = v->read_only ? TRUE : FALSE;
    fsi->VolumeSize = v->vol_size;
    fsi->FreeSpace = v->free_space;
    fsi->BlockSize = 4096;
    wcopy(fsi->VolumeLabel, v->label, 32);
    *Size = need;
    return EFI_SUCCESS;
  }
  EFI_FILE_INFO *info = Buffer;
  (void)mf;
  if (*Size < sizeof(*info)) { *Size = sizeof(*info); return EFI_BUFFER_TOO_SMALL; }
  memset(info, 0, sizeof(*info));
  info->Size = sizeof(*info);
  info->FileSize = mf->slot ? (mf->is_legacy ? v->legacy_update_bytes[mf->slot - 1] : v->update_bytes[mf->slot - 1]) :
                   mf->kind == MF_TU_ASSET ? (v->tu_asset_bytes ? v->tu_asset_bytes : FILE_BYTES) :
                   mf->kind == MF_WDRIVER && v->written ? v->written :
                   (v->src_file_size ? v->src_file_size : FILE_BYTES);
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI OpenVol(EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *Fs, EFI_FILE_PROTOCOL **Root) {
  *Root = &((VOL *)Fs)->root.p;
  return EFI_SUCCESS;
}
/* [PCI or USB node][HD node with signature][End] */
static void mkpath(UINT8 *p, int usb, UINT8 sig) {
  memset(p, 0, 64);
  p[0] = usb ? 3 : 1; p[1] = usb ? 5 : 1; p[2] = 6;
  p[6] = 4; p[7] = 1; p[8] = 42; p[6 + 24] = sig;
  p[48] = 0x7f; p[49] = 0xff; p[50] = 4;
}
static void mkfile(MFILE *f, VOL *v, int kind) {
  memset(f, 0, sizeof(*f));
  f->v = v;
  f->kind = kind;
  f->p.Revision = EFI_FILE_PROTOCOL_REVISION;
  f->p.Open = FOpen; f->p.Close = FClose; f->p.Delete = FDelete;
  f->p.Read = FRead; f->p.Write = FWrite; f->p.GetInfo = FGetInfo; f->p.Flush = FFlush;
  f->p.SetPosition = FSetPosition;
}
static void mkvol(VOL *v, int usb, UINT8 sig) {
  memset(v, 0, sizeof(*v));
  v->fs.OpenVolume = OpenVol;
  mkpath(v->path, usb, sig);
  mkfile(&v->root, v, MF_ROOT); mkfile(&v->dir, v, MF_DRIVERS_DIR);
  mkfile(&v->sub_efi, v, MF_EFI_DIR); mkfile(&v->sub_assets, v, MF_ASSETS_DIR);
  mkfile(&v->sub_tu_assets, v, MF_ASSETS_DIR);
  mkfile(&v->rfile, v, MF_RFILE); mkfile(&v->wfile, v, MF_WDRIVER);
  mkfile(&v->wasset, v, MF_WASSET); mkfile(&v->tu_asset, v, MF_TU_ASSET);
  for (UINTN i = 0; i < GU_DRIVER_UPDATE_SLOTS; i++) {
    mkfile(&v->updates[i], v, MF_WDRIVER);
    v->updates[i].slot = i + 1;
    v->updates[i].is_legacy = 0;
    mkfile(&v->legacy_updates[i], v, MF_WDRIVER);
    v->legacy_updates[i].slot = i + 1;
    v->legacy_updates[i].is_legacy = 1;
  }
}

/* ---- Mock boot services ---- */
static EFI_LOADED_IMAGE_PROTOCOL Loaded;
static VOL *VolForHandle(EFI_HANDLE h) {
  if (h == USB_HANDLE) return &Usb;
  if (h == ESP_HANDLE) return &Esp;
  if (h == UNLOCK_HANDLE) return &UnlockVol;
  if (h == SMALLFAT_HANDLE) return &SmallFatVol;
  if (h == DATAFAT_HANDLE) return &DataFatVol;
  return NULL;
}
static EFI_STATUS EFIAPI Handle(EFI_HANDLE h, EFI_GUID *g, VOID **o) {
  VOL *v = VolForHandle(h);
  if (!memcmp(g, &LoadedGuid, sizeof(*g))) { *o = &Loaded; return EFI_SUCCESS; }
  if (!v) return EFI_UNSUPPORTED;
  if (!memcmp(g, &PathGuid, sizeof(*g))) { *o = v->path; return EFI_SUCCESS; }
  if (!memcmp(g, &FsGuid, sizeof(*g))) { *o = &v->fs; return EFI_SUCCESS; }
  return EFI_UNSUPPORTED;
}
static EFI_STATUS EFIAPI Locate(EFI_LOCATE_SEARCH_TYPE t, EFI_GUID *g, VOID *k, UINTN *n, EFI_HANDLE **b) {
  (void)t; (void)g; (void)k;
  *b = malloc(5 * sizeof(EFI_HANDLE));
  (*b)[0] = USB_HANDLE;
  *n = 1;
  if (esp_present) (*b)[(*n)++] = ESP_HANDLE;
  if (unlock_present) (*b)[(*n)++] = UNLOCK_HANDLE;
  if (small_fat_present) (*b)[(*n)++] = SMALLFAT_HANDLE;
  if (data_fat_present) (*b)[(*n)++] = DATAFAT_HANDLE;
  return EFI_SUCCESS;
}
static EFI_STATUS EFIAPI Alloc(EFI_MEMORY_TYPE t, UINTN s, VOID **o) { (void)t; *o = malloc(s); return *o ? EFI_SUCCESS : EFI_OUT_OF_RESOURCES; }
static EFI_STATUS EFIAPI Free(VOID *p) { free(p); return EFI_SUCCESS; }

static EFI_BOOT_SERVICES Bs;
static EFI_RUNTIME_SERVICES Rs;
static EFI_SYSTEM_TABLE St;

static void reset(void) {
  memset(Vars, 0, sizeof(Vars));
  writes = 0; order_err = 0;
  esp_present = 0; unlock_present = 0; small_fat_present = 0; data_fat_present = 0;
  TargetEsp = NULL; MockArchAssets = NULL;
  mkvol(&Usb, 1, 0xA0);
  mkvol(&Esp, 0, 0xB0);
  mkvol(&UnlockVol, 0, 0xC0);
  mkvol(&SmallFatVol, 0, 0xD0);
  mkvol(&DataFatVol, 0, 0xE0);
  Usb.files[0] = L"\\EFI\\Drivers\\AdaUnlockDxe.efi";
  Esp.has_bootmgfw = 1;
  wcopy(UnlockVol.label, L"GPU_UNLOCK", 32);
  UnlockVol.has_fs_info = 1;
  UnlockVol.vol_size = 512ULL * 1024 * 1024;
  UnlockVol.free_space = 500ULL * 1024 * 1024;
  wcopy(SmallFatVol.label, L"EXTRA_EFI", 32);
  SmallFatVol.has_fs_info = 1;
  SmallFatVol.vol_size = 512ULL * 1024 * 1024;
  SmallFatVol.free_space = 450ULL * 1024 * 1024;
  wcopy(DataFatVol.label, L"DATA_FAT", 32);
  DataFatVol.has_fs_info = 1;
  DataFatVol.vol_size = 10ULL * 1024 * 1024 * 1024;
  DataFatVol.free_space = 8ULL * 1024 * 1024 * 1024;
}
static void foreign(const CHAR16 *n) {
  UINT8 o[64] = {1,0,0,0,4,0,'V',0,0,0,0x7f,0xff,4,0};
  put(n, o, 14);
}
static UINTN order_count(void) { VAR *v = find(L"DriverOrder"); return v ? v->size / 2 : 0; }
static UINT16 order_at(UINTN i) { return ((UINT16 *)find(L"DriverOrder")->data)[i]; }
/* Device path of a Driver#### entry starts after attributes, length and description. */
static int entry_on(const CHAR16 *slot, const VOL *vol) {
  VAR *v = find(slot);
  return v && !memcmp(v->data + 6 + sizeof(DriverDescription), vol->path, 48);
}

int main(void) {
  EFI_HANDLE image = (EFI_HANDLE)(UINTN)1;
  Rs.GetVariable = GetVar; Rs.SetVariable = SetVar;
  Bs.HandleProtocol = Handle; Bs.LocateHandleBuffer = Locate; Bs.AllocatePool = Alloc; Bs.FreePool = Free;
  St.BootServices = &Bs; St.RuntimeServices = &Rs;
  Loaded.DeviceHandle = USB_HANDLE;

  /* A foreign Driver0001 survives install and remove. */
  reset(); foreign(L"Driver0001"); { UINT16 o[1] = {1}; put(L"DriverOrder", o, 2); }
  VAR saved = *find(L"Driver0001");
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(entry_on(L"Driver0000", &Usb));
  CHECK(find(L"Driver0001")->size == saved.size && !memcmp(find(L"Driver0001")->data, saved.data, saved.size));
  CHECK(order_count() == 2 && order_at(0) == 0 && order_at(1) == 1);
  /* Reinstalling reuses the slot and does not duplicate the order entry. */
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(order_count() == 2 && find(L"Driver0002") == NULL);
  CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS);
  CHECK(find(L"Driver0000") == NULL && find(L"Driver0001") != NULL);
  CHECK(order_count() == 1 && order_at(0) == 1);

  /* Removing with nothing of ours writes nothing. */
  writes = 0;
  CHECK(GuRemoveDriverOption(&St) == EFI_NOT_FOUND);
  CHECK(writes == 0 && find(L"Driver0001") != NULL && order_count() == 1);

  /* An unreadable DriverOrder leaves NVRAM untouched for both options. */
  reset(); foreign(L"Driver0001"); { UINT16 o[1] = {1}; put(L"DriverOrder", o, 2); }
  order_err = EFI_DEVICE_ERROR;
  CHECK(GuInstallDriverOption(image, &St) == EFI_DEVICE_ERROR);
  CHECK(GuRemoveDriverOption(&St) == EFI_DEVICE_ERROR);
  CHECK(writes == 0);

  /* An oversized DriverOrder is not replaced. */
  order_err = EFI_BUFFER_TOO_SMALL; writes = 0;
  CHECK(GuInstallDriverOption(image, &St) == EFI_BUFFER_TOO_SMALL);
  CHECK(writes == 0);

  /* A missing driver file registers nothing. */
  reset(); Usb.files[0] = NULL;
  CHECK(GuInstallDriverOption(image, &St) == EFI_NOT_FOUND);
  CHECK(writes == 0 && find(L"DriverOrder") == NULL);

  /* Fresh system: the order is created, removing the last entry deletes it. */
  reset();
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(order_count() == 1 && order_at(0) == 0);
  CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS);
  CHECK(find(L"DriverOrder") == NULL && find(L"Driver0000") == NULL);

  /* An entry from the old fixed-slot installer is still recognised. */
  reset(); CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  put(L"Driver0001", find(L"Driver0000")->data, find(L"Driver0000")->size);
  find(L"Driver0000")->used = 0;
  { UINT16 o[1] = {1}; put(L"DriverOrder", o, 2); }
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(find(L"Driver0000") == NULL && find(L"Driver0001") != NULL && order_count() == 1);

  /* All scanned slots belong to other drivers. */
  reset();
  for (UINTN s = 0; s < GU_DRIVER_SCAN_SLOTS; s++) { CHAR16 n[] = L"Driver0000"; SetDriverSlot(n, s); foreign(n); }
  writes = 0;
  CHECK(GuInstallDriverOption(image, &St) == EFI_OUT_OF_RESOURCES);
  CHECK(writes == 0);

  /* With an internal ESP the driver is copied there and the entry points to it. */
  reset(); esp_present = 1;
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(Esp.written == FILE_BYTES && weq(Esp.written_name, L"AdaUnlockDxe.efi"));
  CHECK(entry_on(L"Driver0000", &Esp));
  CHECK(GuDriverInstalledOnEsp());
  CHECK(Esp.deleted == 0); /* nothing to replace on a fresh ESP */
  CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS);
  CHECK(Esp.deleted == 1 && find(L"Driver0000") == NULL);

  /* Direct upgrade keeps the old file and changes the existing entry in place. */
  reset(); esp_present = 1;
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  VAR old_option = *find(L"Driver0000");
  Esp.written = 3 * FILE_BYTES;
  Esp.has_fs_info = 1;
  Esp.free_space = FILE_BYTES - 1;
  CHECK(GuInstallDriverOption(image, &St) == EFI_VOLUME_FULL);
  CHECK(!memcmp(find(L"Driver0000")->data, old_option.data, old_option.size));
  Esp.free_space = FILE_BYTES;
  Esp.corrupt_update = 1;
  CHECK(GuInstallDriverOption(image, &St) == EFI_DEVICE_ERROR);
  CHECK(!memcmp(find(L"Driver0000")->data, old_option.data, old_option.size));
  Esp.corrupt_update = 0;
  writes = 0;
  corrupt_entry_readback = 1;
  CHECK(GuInstallDriverOption(image, &St) == EFI_DEVICE_ERROR);
  CHECK(!memcmp(find(L"Driver0000")->data, old_option.data, old_option.size));
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(Esp.deleted == 0 && Esp.written == 3 * FILE_BYTES && Esp.update_bytes[0] == FILE_BYTES);
  CHECK(memcmp(find(L"Driver0000")->data, old_option.data, old_option.size));
  CHECK(GuDisableDriverOption(&St) == EFI_SUCCESS);
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS);
  CHECK(!Esp.update_bytes[0] && !Esp.driver_present && !find(L"Driver0000"));

  /* Byte-identical drivers can be registered again without changing the file. */
  reset(); esp_present = 1; Esp.written = FILE_BYTES; Esp.driver_present = 1;
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(Esp.deleted == 0 && Esp.total_writes == 0 && entry_on(L"Driver0000", &Esp));

  /* A short write counts as a failed copy and refuses silent USB fallback (refs #45). */
  reset(); esp_present = 1; Esp.short_write = 1;
  CHECK(GuInstallDriverOption(image, &St) == EFI_DEVICE_ERROR);
  CHECK(find(L"Driver0000") == NULL && !GuDriverInstalledOnEsp());

  /* An unreadable DriverOrder stops the install before anything is copied. */
  reset(); esp_present = 1; order_err = EFI_DEVICE_ERROR;
  CHECK(GuInstallDriverOption(image, &St) == EFI_DEVICE_ERROR);
  CHECK(Esp.written == 0 && writes == 0);

  /* A failed ESP copy refuses silent USB fallback when an internal ESP exists (refs #45). */
  reset(); esp_present = 1; Esp.fail_write = 1;
  CHECK(GuInstallDriverOption(image, &St) == EFI_DEVICE_ERROR);
  CHECK(find(L"Driver0000") == NULL && !GuDriverInstalledOnEsp());

  /* Without an ESP copy the entry needs \EFI\Drivers\AdaUnlockDxe.efi on the stick;
   * a copy only under \EFI\BOOT must not produce a dangling entry. */
  reset(); Usb.files[0] = L"\\EFI\\BOOT\\AdaUnlockDxe.efi";
  CHECK(GuInstallDriverOption(image, &St) == EFI_NOT_FOUND);
  CHECK(writes == 0 && find(L"Driver0000") == NULL && !GuDriverInstalledOnEsp());

  /* The driver may also come from \EFI\BOOT on the stick. */
  reset(); esp_present = 1; Usb.files[0] = L"\\EFI\\BOOT\\AdaUnlockDxe.efi";
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(Esp.written == FILE_BYTES && entry_on(L"Driver0000", &Esp));

  /* After a failed DXE unlock the entry leaves DriverOrder but stays registered. */
  reset(); foreign(L"Driver0001"); { UINT16 o[1] = {1}; put(L"DriverOrder", o, 2); }
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(GuDisableDriverOption(&St) == EFI_SUCCESS);
  CHECK(find(L"Driver0000") != NULL && find(L"Driver0001") != NULL);
  CHECK(order_count() == 1 && order_at(0) == 1);
  writes = 0;
  CHECK(GuDisableDriverOption(&St) == EFI_SUCCESS && writes == 0); /* already disabled */
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);       /* [I] enables it again */
  CHECK(order_count() == 2 && order_at(0) == 0 && find(L"Driver0002") == NULL);

  /* Disabling the only entry deletes DriverOrder and keeps the entry for [I]/[R]. */
  reset();
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(GuDisableDriverOption(&St) == EFI_SUCCESS);
  CHECK(find(L"DriverOrder") == NULL && find(L"Driver0000") != NULL);
  CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS && find(L"Driver0000") == NULL);

  /* Nothing of ours, or an unreadable DriverOrder: nothing is written. */
  reset(); foreign(L"Driver0001"); { UINT16 o[1] = {1}; put(L"DriverOrder", o, 2); }
  writes = 0;
  CHECK(GuDisableDriverOption(&St) == EFI_NOT_FOUND && writes == 0);
  order_err = EFI_DEVICE_ERROR;
  CHECK(GuDisableDriverOption(&St) == EFI_DEVICE_ERROR && writes == 0);

  /* Dedicated 512MB GPU_UNLOCK fallback when 100MB primary ESP lacks free space. */
  static GU_ARCH_ASSETS mock_ada;
  memset(&mock_ada, 0, sizeof(mock_ada));
  mock_ada.arch_name = "Ada";
  mock_ada.entries[0].path = L"\\AD102-ASSETS\\gsp_ga10x.bin";
  mock_ada.entries[0].name = "ad102/gsp_ga10x.bin";
  mock_ada.entries[0].bytes = 84277400U;

  reset();
  esp_present = 1; unlock_present = 1;
  MockArchAssets = &mock_ada;
  Usb.files[1] = L"\\AD102-ASSETS\\gsp_ga10x.bin";
  Esp.has_fs_info = 1; Esp.vol_size = 100ULL * 1024 * 1024; Esp.free_space = 64ULL * 1024 * 1024;
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(GuDriverInstalledOnEsp());
  CHECK(Esp.total_writes == 0); /* skipped upfront without wasting writes on full 100MB ESP */
  CHECK(UnlockVol.total_writes == 2 && UnlockVol.written == FILE_BYTES);
  CHECK(entry_on(L"Driver0000", &UnlockVol));
  CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS);
  CHECK(UnlockVol.deleted == 1 && find(L"Driver0000") == NULL);

  /* Rollback removes partial AdaUnlockDxe.efi from primary ESP when asset staging hits VOLUME_FULL. */
  reset();
  esp_present = 1; unlock_present = 1;
  MockArchAssets = &mock_ada;
  Usb.files[1] = L"\\AD102-ASSETS\\gsp_ga10x.bin";
  Esp.has_fs_info = 0;
  Esp.fail_after_writes = 1; /* Asset write succeeds, driver write hits VOLUME_FULL */
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(GuDriverInstalledOnEsp());
  CHECK(Esp.deleted == 1 && Esp.written == 0);
  CHECK(UnlockVol.total_writes == 2 && entry_on(L"Driver0000", &UnlockVol));
  /* Check manual small FAT32 partition (<2GiB) works even without GPU_UNLOCK label. */
  reset();
  esp_present = 1; small_fat_present = 1;
  MockArchAssets = &mock_ada;
  Usb.files[1] = L"\\AD102-ASSETS\\gsp_ga10x.bin";
  Esp.has_fs_info = 1; Esp.vol_size = 100ULL * 1024 * 1024; Esp.free_space = 60ULL * 1024 * 1024;
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(GuDriverInstalledOnEsp());
  CHECK(SmallFatVol.total_writes == 2 && entry_on(L"Driver0000", &SmallFatVol));

  /* Giant unrelated FAT32 data volume (>2GiB, unlabeled) must NOT be chosen automatically,
   * and silent USB fallback is refused when an internal ESP exists (refs #45). */
  reset();
  esp_present = 1; data_fat_present = 1;
  MockArchAssets = &mock_ada;
  Usb.files[1] = L"\\AD102-ASSETS\\gsp_ga10x.bin";
  Esp.has_fs_info = 1; Esp.vol_size = 100ULL * 1024 * 1024; Esp.free_space = 60ULL * 1024 * 1024;
  CHECK(GuInstallDriverOption(image, &St) == EFI_VOLUME_FULL);
  CHECK(!GuDriverInstalledOnEsp());
  CHECK(DataFatVol.total_writes == 0 && find(L"Driver0000") == NULL);

  /* Empty GPU_UNLOCK (no pre-existing \EFI folder, trailing spaces in FAT label)
   * + >1 MiB streaming chunked copy across multiple 1 MiB chunks. */
  reset();
  esp_present = 1; unlock_present = 1;
  MockArchAssets = &mock_ada;
  Usb.files[1] = L"\\AD102-ASSETS\\gsp_ga10x.bin";
  Usb.src_file_size = 2500000ULL;
  Esp.has_fs_info = 1; Esp.vol_size = 100ULL * 1024 * 1024; Esp.free_space = 60ULL * 1024 * 1024;
  wcopy(UnlockVol.label, L"GPU_UNLOCK   ", 32);
  CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
  CHECK(GuDriverInstalledOnEsp());
  CHECK(UnlockVol.has_efi_dir && UnlockVol.has_drivers_dir && UnlockVol.has_assets_dir);
  CHECK(UnlockVol.asset_written_bytes == 5000000ULL);
  CHECK(UnlockVol.write_calls == 6); /* 3 chunks (1M+1M+452K) x 2 files */
  CHECK(entry_on(L"Driver0000", &UnlockVol));

  /* Finding 5: DriverUpdatePath must generate AdaUnlockDxe1..9.efi (not AdaUnlockDx1..9.efi),
   * while IsOwnOption and [R] must still recognize and remove legacy AdaUnlockDx1..9.efi. */
  {
    CHAR16 upd[GU_DRIVER_UPDATE_MAX_CHARS];
    DriverUpdatePath(upd, 1);
    CHECK(weq(upd, L"\\EFI\\Drivers\\AdaUnlockDxe1.efi"));
    DriverUpdatePath(upd, 9);
    CHECK(weq(upd, L"\\EFI\\Drivers\\AdaUnlockDxe9.efi"));
    CHAR16 leg[sizeof(DriverLegacyUpdateTemplate) / sizeof(CHAR16)];
    DriverLegacyUpdatePath(leg, 3);
    CHECK(weq(leg, L"\\EFI\\Drivers\\AdaUnlockDx3.efi"));

    reset();
    esp_present = 1;
    Esp.legacy_update_bytes[2] = FILE_BYTES;
    Esp.driver_present = 0;
    /* Build legacy Driver0002 option referencing \EFI\Drivers\AdaUnlockDx3.efi */
    UINT8 leg_opt[256];
    memset(leg_opt, 0, sizeof(leg_opt));
    UINTN leg_path_bytes = sizeof(leg);
    UINTN fn_len = 4U + leg_path_bytes;
    UINTN dp_len = 44U + fn_len + 4U; /* 48 - 4 + fn + end */
    *(UINT32 *)leg_opt = LOAD_OPTION_ACTIVE;
    *(UINT16 *)(leg_opt + 4) = (UINT16)dp_len;
    memcpy(leg_opt + 6, DriverDescription, sizeof(DriverDescription));
    UINTN at = 6U + sizeof(DriverDescription);
    memcpy(leg_opt + at, Esp.path, 44U);
    at += 44U;
    leg_opt[at] = 0x04; leg_opt[at + 1] = 0x04;
    leg_opt[at + 2] = (UINT8)(fn_len & 0xffU);
    leg_opt[at + 3] = (UINT8)((fn_len >> 8) & 0xffU);
    at += 4U;
    memcpy(leg_opt + at, leg, leg_path_bytes);
    at += leg_path_bytes;
    leg_opt[at] = 0x7f; leg_opt[at + 1] = 0xff; leg_opt[at + 2] = 0x04; leg_opt[at + 3] = 0x00;
    at += 4U;
    CHECK(IsOwnOption(leg_opt, at));
    put(L"Driver0002", leg_opt, at);
    { UINT16 o[1] = {2}; put(L"DriverOrder", o, 2); }
    /* Remove cleans BOTH legacy NVRAM slot AND AdaUnlockDx3.efi on ESP */
    CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS);
    CHECK(find(L"Driver0002") == NULL && find(L"DriverOrder") == NULL);
    CHECK(Esp.legacy_update_bytes[2] == 0);

    /* Direct upgrade from AdaUnlockDxe.efi writes exact AdaUnlockDxe1.efi wire path */
    reset();
    esp_present = 1;
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
    Esp.written = 2 * FILE_BYTES; /* change content length so slot 1 triggers */
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
    CHECK(Esp.update_bytes[0] == FILE_BYTES && !Esp.legacy_update_bytes[0]);
    VAR *d0 = find(L"Driver0000");
    CHECK(d0 != NULL && IsOwnOption(d0->data, d0->size));
    {
      const CHAR16 *expected_upd = L"\\EFI\\Drivers\\AdaUnlockDxe1.efi";
      int found_new_path = 0;
      for (UINTN off = 0; off + 62U <= d0->size; off++) {
        if (!memcmp(d0->data + off, expected_upd, 62U)) { found_new_path = 1; break; }
      }
      CHECK(found_new_path);
    }
    CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS);
    CHECK(Esp.update_bytes[0] == 0 && !Esp.driver_present);
  }

  /* Finding 4: Turing divergent asset upgrade ([I] conflict + [R] full asset cleanup -> [I] clean install)
   * and orphaned stale asset replacement when NVRAM has no active AdaUnlock entry. */
  {
    static GU_ARCH_ASSETS mock_turing;
    memset(&mock_turing, 0, sizeof(mock_turing));
    mock_turing.arch_name = "Turing";
    mock_turing.entries[0].path = L"\\TU102-ASSETS\\booter_load_tu102.bin";
    mock_turing.entries[0].name = "tu102/booter_load_tu102.bin";
    mock_turing.entries[0].bytes = FILE_BYTES;

    /* 4a. Active v2.1.4 Turing installation with differing TU102 asset -> [I] preserves active setup & refuses,
     * [R] cleans NVRAM + driver + \TU102-ASSETS dir tree, and subsequent [I] installs cleanly. */
    reset();
    esp_present = 1;
    MockArchAssets = &mock_turing;
    Usb.files[1] = L"\\TU102-ASSETS\\booter_load_tu102.bin";
    Usb.file_fill_byte = 0x55;
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
    /* Mutate ESP TU102 asset to simulate prior v2.1.4 asset while active Driver0000 exists */
    Esp.tu_asset_fill_byte = 0x22;
    CHECK(GuInstallDriverOption(image, &St) == EFI_INCOMPATIBLE_VERSION);
    CHECK(find(L"Driver0000") != NULL && Esp.tu_asset_fill_byte == 0x22);
    /* Run [R]: removes Driver0000, driver files, AND deletes TU102-ASSETS child + directory! */
    CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS);
    CHECK(find(L"Driver0000") == NULL && !Esp.driver_present);
    CHECK(!Esp.tu_asset_present && Esp.tu_asset_deleted >= 1);
    CHECK(!Esp.tu_dir_present && Esp.tu_dir_deleted >= 1);
    /* Now [I] installs clean v2.2.x Turing assets + driver */
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
    CHECK(GuDriverInstalledOnEsp() && Esp.tu_asset_present && Esp.tu_asset_fill_byte == 0x55);

    /* 4b. Orphaned stale TU102-ASSETS from pre-fix [R] (no Driver#### in NVRAM, no driver on ESP):
     * [I] automatically replaces stale orphaned assets cleanly and succeeds. */
    reset();
    esp_present = 1;
    MockArchAssets = &mock_turing;
    Usb.files[1] = L"\\TU102-ASSETS\\booter_load_tu102.bin";
    Usb.file_fill_byte = 0x77;
    Esp.has_fs_info = 1; Esp.vol_size = 100ULL * 1024 * 1024; Esp.free_space = 50ULL * 1024 * 1024;
    Esp.tu_dir_present = 1;
    Esp.tu_asset_present = 1;
    Esp.tu_asset_bytes = FILE_BYTES;
    Esp.tu_asset_fill_byte = 0x11; /* old v2.1.4 orphan asset */
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
    CHECK(GuDriverInstalledOnEsp());
    CHECK(Esp.tu_asset_deleted >= 1 && Esp.tu_asset_fill_byte == 0x77);

    /* 4c. Running [R] when NVRAM is already empty still cleans orphaned TU102-ASSETS if present. */
    find(L"Driver0000")->used = 0;
    find(L"DriverOrder")->used = 0;
    CHECK(GuRemoveDriverOption(&St) == EFI_SUCCESS);
    CHECK(!Esp.tu_dir_present && !Esp.driver_present);

    /* 5. Multi-architecture install mask sizing & shared gsp_ga10x.bin deduplication (refs #47 / PR #48). */
    static GU_ARCH_ASSETS mock_ada, mock_ampere;
    memset(&mock_ada, 0, sizeof(mock_ada));
    mock_ada.arch_name = "Ada";
    mock_ada.entries[0].path = L"\\AD102-ASSETS\\booter_load_ad102.bin";
    mock_ada.entries[0].name = "ad102/booter";
    mock_ada.entries[0].bytes = 1000;
    mock_ada.entries[2].path = L"\\AD102-ASSETS\\gsp_ga10x.bin";
    mock_ada.entries[2].name = "ad102/gsp";
    mock_ada.entries[2].bytes = 84277400;
    memset(&mock_ampere, 0, sizeof(mock_ampere));
    mock_ampere.arch_name = "Ampere";
    mock_ampere.alt_gsp_path = L"\\AD102-ASSETS\\gsp_ga10x.bin";
    mock_ampere.entries[0].path = L"\\GA102-ASSETS\\booter_load_ga102.bin";
    mock_ampere.entries[0].name = "ga102/booter";
    mock_ampere.entries[0].bytes = 2000;
    mock_ampere.entries[2].path = L"\\GA102-ASSETS\\gsp_ga10x.bin";
    mock_ampere.entries[2].name = "ga102/gsp";
    mock_ampere.entries[2].bytes = 84277400;
    MockAdaAssets = &mock_ada;
    MockAmpereAssets = &mock_ampere;
    MockTuringAssets = &mock_turing;

    GuSetInstallArchMask(GU_ARCH_BIT_ADA);
    UINT64 ada_bytes = CalcRequiredInternalBytes(&Bs, (EFI_HANDLE)&Usb, L"\\EFI\\Drivers\\AdaUnlockDxe.efi");
    GuSetInstallArchMask(GU_ARCH_BIT_ADA | GU_ARCH_BIT_AMPERE);
    UINT64 ada_amp_bytes = CalcRequiredInternalBytes(&Bs, (EFI_HANDLE)&Usb, L"\\EFI\\Drivers\\AdaUnlockDxe.efi");
    CHECK(SkipDuplicateSharedGsp(1, 2) == TRUE);
    CHECK(SkipDuplicateSharedGsp(0, 2) == FALSE);
    CHECK(ada_amp_bytes == ada_bytes + 2000ULL);
    GuSetInstallArchMask(GU_ARCH_BIT_ADA | GU_ARCH_BIT_TURING);
    UINT64 ada_tur_bytes = CalcRequiredInternalBytes(&Bs, (EFI_HANDLE)&Usb, L"\\EFI\\Drivers\\AdaUnlockDxe.efi");
    CHECK(ada_tur_bytes == ada_bytes + FILE_BYTES);
    GuSetInstallArchMask(0);
    MockAdaAssets = MockAmpereAssets = MockTuringAssets = NULL;
  }

  /* Setup without a USB stick: the menu runs from the internal GPU_UNLOCK partition. */
  {
    static GU_ARCH_ASSETS big;
    memset(&big, 0, sizeof(big));
    big.arch_name = "Ada";
    big.entries[0].path = L"\\TU102-ASSETS\\booter_load_tu102.bin";
    big.entries[0].name = "big asset";
    big.entries[0].bytes = 84277400U;

    /* a. Registered in place, although the ESP has room. Only the driver is written, and the
     *    assets that are already there do not count as missing space. */
    reset();
    esp_present = 1; unlock_present = 1;
    MockArchAssets = &big;
    Loaded.DeviceHandle = UNLOCK_HANDLE;
    UnlockVol.files[0] = L"\\EFI\\BOOT\\AdaUnlockDxe.efi";
    UnlockVol.tu_dir_present = 1; UnlockVol.tu_asset_present = 1; UnlockVol.tu_asset_bytes = 84277400U;
    UnlockVol.free_space = 10ULL * 1024 * 1024;
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
    CHECK(GuDriverInstalledOnEsp() && GuDriverInstalledInPlace());
    CHECK(Esp.total_writes == 0 && UnlockVol.total_writes == 1 && UnlockVol.written == FILE_BYTES);
    CHECK(entry_on(L"Driver0000", &UnlockVol) && order_count() == 1);

    /* b. Update: the active older driver is kept, the staged new one gets its own file. */
    UnlockVol.written = 1000;
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS);
    CHECK(GuDriverInstalledInPlace() && Esp.total_writes == 0);
    CHECK(UnlockVol.written == 1000 && UnlockVol.update_bytes[0] == FILE_BYTES);
    CHECK(entry_on(L"Driver0000", &UnlockVol) && order_count() == 1 && find(L"Driver0001") == NULL);

    /* c. An installation on the ESP is updated there and does not move. */
    reset();
    esp_present = 1; unlock_present = 1;
    Loaded.DeviceHandle = USB_HANDLE;
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS && entry_on(L"Driver0000", &Esp));
    CHECK(!GuDriverInstalledInPlace());
    Loaded.DeviceHandle = UNLOCK_HANDLE;
    UnlockVol.files[0] = L"\\EFI\\BOOT\\AdaUnlockDxe.efi";
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS && entry_on(L"Driver0000", &Esp));
    CHECK(GuDriverInstalledOnEsp() && !GuDriverInstalledInPlace() && UnlockVol.total_writes == 0);

    /* d. Without a staged copy, \EFI\Drivers is the source, and the file is not rewritten. */
    reset();
    unlock_present = 1;
    UnlockVol.files[0] = L"\\EFI\\Drivers\\AdaUnlockDxe.efi";
    UnlockVol.driver_present = 1; UnlockVol.written = FILE_BYTES;
    CHECK(GuInstallDriverOption(image, &St) == EFI_SUCCESS && GuDriverInstalledInPlace());
    CHECK(UnlockVol.total_writes == 0 && entry_on(L"Driver0000", &UnlockVol));
    Loaded.DeviceHandle = USB_HANDLE;
  }

  if (failures) printf("test_driver_nvram: %d FAILED\n", failures);
  else printf("test_driver_nvram: all checks passed\n");
  return failures != 0;
}
