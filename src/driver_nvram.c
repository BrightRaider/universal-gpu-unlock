/* SPDX-License-Identifier: GPL-2.0-only */
#include "port.h"
#include "compat/compat.h"
#include "boot_io.h"
#include "profile.h"
#include <Protocol/LoadedImage.h>
#include <Protocol/DevicePath.h>
#include <Protocol/SimpleFileSystem.h>
#include <Guid/FileInfo.h>

static EFI_GUID GlobalGuid = {0x8be4df61, 0x93ca, 0x11d2, {0xaa, 0x0d, 0, 0xe0, 0x98, 0x03, 0x2b, 0x8c}};
static EFI_GUID LoadedGuid = EFI_LOADED_IMAGE_PROTOCOL_GUID;
static EFI_GUID PathGuid = EFI_DEVICE_PATH_PROTOCOL_GUID;
static EFI_GUID FsGuid = EFI_SIMPLE_FILE_SYSTEM_PROTOCOL_GUID;
static EFI_GUID InfoGuid = EFI_FILE_INFO_ID;
static EFI_GUID FsInfoGuid = {
    0x09576e93, 0x6d3f, 0x11d2, {0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b}};

typedef struct {
  UINT64  Size;
  BOOLEAN ReadOnly;
  UINT64  VolumeSize;
  UINT64  FreeSpace;
  UINT32  BlockSize;
  CHAR16  VolumeLabel[1];
} GU_EFI_FILE_SYSTEM_INFO;

/* Minimum valid EFI_FILE_INFO buffer includes fixed fields through Attribute plus
 * at least a NUL CHAR16 FileName. On x64, sizeof(EFI_FILE_INFO) is 88 due to struct
 * tail padding, whereas EDK2 FatDxe emits "." in 84 bytes and ".." in 86 bytes. */
#define GU_MIN_EFI_FILE_INFO_BYTES ((UINTN)offsetof(EFI_FILE_INFO, FileName) + sizeof(CHAR16))

#define GU_MAX_FS_HANDLES        64U
#define GU_MAX_AUTO_PART_BYTES   (2ULL * 1024ULL * 1024ULL * 1024ULL)
#define GU_FALLBACK_DRIVER_BYTES (256ULL * 1024ULL)
#define GU_COPY_CHUNK_BYTES      (1024ULL * 1024ULL)

#ifndef LOAD_OPTION_ACTIVE
#define LOAD_OPTION_ACTIVE 0x00000001U
#endif

#define GU_DRIVER_SCAN_SLOTS 256U
#define GU_DRIVER_ORDER_MAX 128U
#define GU_DRIVER_VAR_ATTRS (EFI_VARIABLE_NON_VOLATILE | EFI_VARIABLE_BOOTSERVICE_ACCESS | EFI_VARIABLE_RUNTIME_ACCESS)

static const CHAR16 DriverDescription[] = L"AdaUnlock";
static const CHAR16 DriverFile[] = L"\\EFI\\Drivers\\AdaUnlockDxe.efi";
static const CHAR16 DriverUpdateTemplate[] = L"\\EFI\\Drivers\\AdaUnlockDxe0.efi";
static const CHAR16 DriverLegacyUpdateTemplate[] = L"\\EFI\\Drivers\\AdaUnlockDx0.efi";
#define GU_DRIVER_UPDATE_SLOTS 9U
#define GU_DRIVER_UPDATE_MAX_CHARS (sizeof(DriverUpdateTemplate) / sizeof(CHAR16))

static UINTN StrSize16(const CHAR16 *s) {
  UINTN len = 0;
  while (s && s[len]) len++;
  return (len + 1U) * sizeof(CHAR16);
}

static VOID DriverBasePath(CHAR16 path[GU_DRIVER_UPDATE_MAX_CHARS]) {
  memcpy(path, DriverFile, sizeof(DriverFile));
}

static VOID DriverUpdatePath(CHAR16 path[GU_DRIVER_UPDATE_MAX_CHARS], UINTN slot) {
  memcpy(path, DriverUpdateTemplate, sizeof(DriverUpdateTemplate));
  path[sizeof(DriverUpdateTemplate) / sizeof(CHAR16) - 6] = (CHAR16)(L'0' + slot);
}

static VOID DriverLegacyUpdatePath(CHAR16 path[sizeof(DriverLegacyUpdateTemplate) / sizeof(CHAR16)], UINTN slot) {
  memcpy(path, DriverLegacyUpdateTemplate, sizeof(DriverLegacyUpdateTemplate));
  path[sizeof(DriverLegacyUpdateTemplate) / sizeof(CHAR16) - 6] = (CHAR16)(L'0' + slot);
}

#define GU_DEVICE_PATH_MAX_BYTES 4096U
#define GU_DEVICE_PATH_MAX_NODES 64U

/* Walks a device path with a byte and node limit, so a malformed path from the
 * firmware cannot run past its end. Returns the size including the end node,
 * or 0 if the path is malformed. Optionally reports USB and media nodes. */
static UINTN WalkDevicePath(const EFI_DEVICE_PATH_PROTOCOL *dp, BOOLEAN *has_usb, BOOLEAN *has_media) {
  const UINT8 *p = (const UINT8 *)dp;
  UINTN at = 0;
  if (has_usb) *has_usb = FALSE;
  if (has_media) *has_media = FALSE;
  if (!dp) return 0;
  for (UINTN nodes = 0; nodes < GU_DEVICE_PATH_MAX_NODES && at + 4 <= GU_DEVICE_PATH_MAX_BYTES; nodes++) {
    UINTN len = (UINTN)p[at + 2] | ((UINTN)p[at + 3] << 8);
    if (len < 4 || len > GU_DEVICE_PATH_MAX_BYTES - at) return 0;
    if (p[at] == 0x7f && p[at + 1] == 0xff) return at + 4;
    if (p[at] == 0x03 && p[at + 1] == 0x05 && has_usb) *has_usb = TRUE; /* MESSAGING / MSG_USB_DP */
    if (p[at] == 0x04 && has_media) *has_media = TRUE;                   /* MEDIA_DEVICE_PATH */
    at += len;
  }
  return 0;
}

static UINTN GetDevicePathSize(const EFI_DEVICE_PATH_PROTOCOL *dp) {
  return WalkDevicePath(dp, NULL, NULL);
}

static BOOLEAN LastInstallOnEsp = FALSE;
static BOOLEAN LastInstallInPlace = FALSE;
BOOLEAN GuDriverInstalledOnEsp(VOID) { return LastInstallOnEsp; }
BOOLEAN GuDriverInstalledInPlace(VOID) { return LastInstallOnEsp && LastInstallInPlace; }

static VOID SetDriverSlot(CHAR16 name[11], UINTN slot) {
  static const CHAR16 hex[] = L"0123456789ABCDEF";
  for (UINTN digit = 0; digit < 4; digit++) name[9 - digit] = hex[(slot >> (4 * digit)) & 0xf];
}

/* An entry is ours only if both its description and its file path are ours. */
static BOOLEAN IsOwnOption(const UINT8 *option, UINTN size) {
  UINTN header = sizeof(UINT32) + sizeof(UINT16);
  if (size < header + sizeof(DriverDescription) + sizeof(DriverFile)) return FALSE;
  if (memcmp(option + header, DriverDescription, sizeof(DriverDescription))) return FALSE;
  UINTN list_bytes = option[4] + ((UINTN)option[5] << 8);
  UINTN list_at = header + sizeof(DriverDescription);
  if (list_bytes > size - list_at || list_bytes < sizeof(DriverFile)) return FALSE;
  for (UINTN at = 0; at + sizeof(DriverFile) <= list_bytes; at++) {
    const UINT8 *path = option + list_at + at;
    if (!memcmp(path, DriverFile, sizeof(DriverFile))) return TRUE;
    for (UINTN slot = 1; slot <= GU_DRIVER_UPDATE_SLOTS; slot++) {
      CHAR16 legacy_path[sizeof(DriverLegacyUpdateTemplate) / sizeof(CHAR16)];
      DriverLegacyUpdatePath(legacy_path, slot);
      if (!memcmp(path, legacy_path, sizeof(legacy_path))) return TRUE;
      if (at + sizeof(DriverUpdateTemplate) <= list_bytes) {
        CHAR16 update_path[GU_DRIVER_UPDATE_MAX_CHARS];
        DriverUpdatePath(update_path, slot);
        if (!memcmp(path, update_path, sizeof(update_path))) return TRUE;
      }
    }
  }
  return FALSE;
}

/* A read error aborts the scan: an unreadable slot must never count as free. */
static EFI_STATUS ScanDriverOptions(EFI_RUNTIME_SERVICES *rs, BOOLEAN own[GU_DRIVER_SCAN_SLOTS],
                                    UINTN *first_own, UINTN *first_free) {
  *first_own = *first_free = GU_DRIVER_SCAN_SLOTS;
  for (UINTN slot = 0; slot < GU_DRIVER_SCAN_SLOTS; slot++) {
    CHAR16 name[] = L"Driver0000";
    UINT8 option[1024];
    UINTN size = sizeof(option);
    UINT32 attrs = 0;
    SetDriverSlot(name, slot);
    own[slot] = FALSE;
    EFI_STATUS s = rs->GetVariable(name, &GlobalGuid, &attrs, &size, option);
    if (s == EFI_NOT_FOUND) {
      if (*first_free == GU_DRIVER_SCAN_SLOTS) *first_free = slot;
      continue;
    }
    if (s == EFI_BUFFER_TOO_SMALL) continue; /* Larger than any entry we write. */
    if (s != EFI_SUCCESS) return s;
    if (IsOwnOption(option, size)) {
      own[slot] = TRUE;
      if (*first_own == GU_DRIVER_SCAN_SLOTS) *first_own = slot;
    }
  }
  return EFI_SUCCESS;
}

/* Only a missing variable means "empty"; any other failure must not rewrite it. */
static EFI_STATUS ReadDriverOrder(EFI_RUNTIME_SERVICES *rs, UINT16 order[GU_DRIVER_ORDER_MAX], UINTN *count) {
  UINTN size = GU_DRIVER_ORDER_MAX * sizeof(UINT16);
  UINT32 attrs = 0;
  EFI_STATUS s = rs->GetVariable(L"DriverOrder", &GlobalGuid, &attrs, &size, order);
  *count = 0;
  if (s == EFI_NOT_FOUND) return EFI_SUCCESS;
  if (s != EFI_SUCCESS) return s;
  if (size % sizeof(UINT16)) return EFI_COMPROMISED_DATA;
  *count = size / sizeof(UINT16);
  return EFI_SUCCESS;
}

static EFI_STATUS DriverFilePresentOnVolume(EFI_BOOT_SERVICES *bs, EFI_HANDLE volume, const CHAR16 *path) {
  EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *fs = NULL;
  EFI_FILE_PROTOCOL *root = NULL, *file = NULL;
  EFI_STATUS s = bs->HandleProtocol(volume, &FsGuid, (VOID **)&fs);
  if (s != EFI_SUCCESS || !fs) return EFI_UNSUPPORTED;
  s = fs->OpenVolume(fs, &root);
  if (s != EFI_SUCCESS || !root) return EFI_DEVICE_ERROR;
  s = root->Open(root, &file, (CHAR16 *)path, EFI_FILE_MODE_READ, 0);
  if (s == EFI_SUCCESS && file) file->Close(file);
  root->Close(root);
  return s;
}

static EFI_STATUS OpenOrCreateDirRecursive(EFI_FILE_PROTOCOL *root, const CHAR16 *dir_path,
                                           EFI_FILE_PROTOCOL **out_dir) {
  if (!root || !out_dir) return EFI_INVALID_PARAMETER;
  *out_dir = NULL;
  if (!dir_path || !*dir_path) {
    *out_dir = root;
    return EFI_SUCCESS;
  }

  /* UEFI EFI_FILE_PROTOCOL.Open(..., EFI_FILE_MODE_CREATE, EFI_FILE_DIRECTORY)
   * can only create the leaf component; intermediate parents must already exist. */
  EFI_FILE_PROTOCOL *cur = root;
  const CHAR16 *p = dir_path;
  while (*p) {
    while (*p == L'\\') p++;
    if (!*p) break;

    CHAR16 seg[64];
    UINTN len = 0;
    while (p[len] && p[len] != L'\\') {
      if (len + 1 >= 64) {
        if (cur != root) (VOID)cur->Close(cur);
        return EFI_INVALID_PARAMETER;
      }
      seg[len] = p[len];
      len++;
    }
    seg[len] = 0;
    p += len;

    EFI_FILE_PROTOCOL *next = NULL;
    EFI_STATUS s = cur->Open(cur, &next, seg,
                             EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE,
                             EFI_FILE_DIRECTORY);
    if (cur != root) (VOID)cur->Close(cur);
    if (s != EFI_SUCCESS || !next) return (s == EFI_SUCCESS) ? EFI_DEVICE_ERROR : s;
    cur = next;
  }

  *out_dir = cur;
  return EFI_SUCCESS;
}

static EFI_STATUS CopyFileBetweenVolumes(EFI_BOOT_SERVICES *bs,
                                         EFI_HANDLE src_vol, const CHAR16 *src_path,
                                         EFI_HANDLE dst_vol, const CHAR16 *dst_dir, const CHAR16 *dst_file,
                                         BOOLEAN verify_only, BOOLEAN allow_replace) {
  if (!bs || !src_vol || !dst_vol || !src_path || !dst_file) return EFI_INVALID_PARAMETER;
  EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *src_fs = NULL, *dst_fs = NULL;
  EFI_FILE_PROTOCOL *src_root = NULL, *dst_root = NULL, *src_file = NULL, *dst_dir_proto = NULL, *dst_file_proto = NULL;
  EFI_STATUS s;

  s = bs->HandleProtocol(src_vol, &FsGuid, (VOID **)&src_fs);
  if (s != EFI_SUCCESS || !src_fs) return s;
  s = src_fs->OpenVolume(src_fs, &src_root);
  if (s != EFI_SUCCESS || !src_root) return s;

  s = src_root->Open(src_root, &src_file, (CHAR16 *)src_path, EFI_FILE_MODE_READ, 0);
  if (s != EFI_SUCCESS || !src_file) {
    src_root->Close(src_root);
    return s;
  }

  UINT64 info_buf[128];
  UINTN info_sz = sizeof(info_buf);
  s = src_file->GetInfo(src_file, &InfoGuid, &info_sz, info_buf);
  if (s != EFI_SUCCESS || info_sz < GU_MIN_EFI_FILE_INFO_BYTES) {
    src_file->Close(src_file);
    src_root->Close(src_root);
    return (s == EFI_SUCCESS) ? EFI_DEVICE_ERROR : s;
  }

  UINT64 file_sz = ((EFI_FILE_INFO *)info_buf)->FileSize;
  UINTN buf_sz = (file_sz > 0 && file_sz < GU_COPY_CHUNK_BYTES)
                     ? (UINTN)file_sz
                     : (file_sz ? (UINTN)GU_COPY_CHUNK_BYTES : 1U);
  VOID *buf = NULL;
  s = bs->AllocatePool(EfiBootServicesData, 2 * buf_sz, (VOID **)&buf);
  if (s != EFI_SUCCESS || !buf) {
    src_file->Close(src_file);
    src_root->Close(src_root);
    return EFI_OUT_OF_RESOURCES;
  }

  s = bs->HandleProtocol(dst_vol, &FsGuid, (VOID **)&dst_fs);
  if (s != EFI_SUCCESS || !dst_fs) {
    bs->FreePool(buf);
    src_file->Close(src_file);
    src_root->Close(src_root);
    return (s == EFI_SUCCESS) ? EFI_UNSUPPORTED : s;
  }
  s = dst_fs->OpenVolume(dst_fs, &dst_root);
  if (s != EFI_SUCCESS || !dst_root) {
    bs->FreePool(buf);
    src_file->Close(src_file);
    src_root->Close(src_root);
    return (s == EFI_SUCCESS) ? EFI_DEVICE_ERROR : s;
  }

  s = OpenOrCreateDirRecursive(dst_root, dst_dir, &dst_dir_proto);
  if (s != EFI_SUCCESS || !dst_dir_proto) {
    dst_root->Close(dst_root);
    bs->FreePool(buf);
    src_file->Close(src_file);
    src_root->Close(src_root);
    return (s == EFI_SUCCESS) ? EFI_DEVICE_ERROR : s;
  }

  /* Never overwrite a file that may belong to an active installation.
   * A byte-identical file can be reused; when no active NVRAM entry owns it
   * (allow_replace=TRUE), stale differing files can be cleanly replaced. */
  EFI_FILE_PROTOCOL *old_file = NULL;
  s = dst_dir_proto->Open(dst_dir_proto, &old_file, (CHAR16 *)dst_file, EFI_FILE_MODE_READ, 0);
  if (s == EFI_SUCCESS && old_file) {
    info_sz = sizeof(info_buf);
    s = old_file->GetInfo(old_file, &InfoGuid, &info_sz, info_buf);
    if (s == EFI_SUCCESS &&
        (info_sz < GU_MIN_EFI_FILE_INFO_BYTES || ((EFI_FILE_INFO *)info_buf)->FileSize != file_sz))
      s = EFI_INCOMPATIBLE_VERSION;
    UINT64 remaining = file_sz;
    while (s == EFI_SUCCESS && remaining) {
      UINTN chunk = remaining > buf_sz ? buf_sz : (UINTN)remaining;
      UINTN source_bytes = chunk, old_bytes = chunk;
      s = src_file->Read(src_file, &source_bytes, buf);
      if (s == EFI_SUCCESS)
        s = old_file->Read(old_file, &old_bytes, (UINT8 *)buf + buf_sz);
      if (s == EFI_SUCCESS && (source_bytes != chunk || old_bytes != chunk ||
                              memcmp(buf, (UINT8 *)buf + buf_sz, chunk) != 0))
        s = EFI_INCOMPATIBLE_VERSION;
      remaining -= chunk;
    }
    EFI_STATUS closed = old_file->Close(old_file);
    if (s == EFI_SUCCESS) s = closed;
    if (s == EFI_INCOMPATIBLE_VERSION && allow_replace && !verify_only) {
      EFI_FILE_PROTOCOL *del_file = NULL;
      EFI_STATUS ds = dst_dir_proto->Open(dst_dir_proto, &del_file, (CHAR16 *)dst_file,
                                          EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0);
      if (ds == EFI_SUCCESS && del_file) {
        ds = del_file->Delete ? del_file->Delete(del_file) : EFI_UNSUPPORTED;
      } else if (del_file) {
        (VOID)del_file->Close(del_file);
      }
      if (ds == EFI_SUCCESS) {
        if (src_file->SetPosition) {
          ds = src_file->SetPosition(src_file, 0);
        } else {
          (VOID)src_file->Close(src_file);
          src_file = NULL;
          ds = src_root->Open(src_root, &src_file, (CHAR16 *)src_path, EFI_FILE_MODE_READ, 0);
        }
      }
      if (ds == EFI_SUCCESS && src_file) {
        s = dst_dir_proto->Open(dst_dir_proto, &dst_file_proto, (CHAR16 *)dst_file,
                                EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE, 0);
        if (s == EFI_SUCCESS && !dst_file_proto) s = EFI_DEVICE_ERROR;
      } else {
        s = (ds == EFI_SUCCESS) ? EFI_DEVICE_ERROR : ds;
      }
    }
  } else if (s == EFI_NOT_FOUND && !verify_only) {
    s = dst_dir_proto->Open(dst_dir_proto, &dst_file_proto, (CHAR16 *)dst_file,
                            EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE, 0);
    if (s == EFI_SUCCESS && !dst_file_proto) s = EFI_DEVICE_ERROR;
  } else if (s == EFI_SUCCESS) {
    s = EFI_DEVICE_ERROR;
  }
  if (s == EFI_SUCCESS && dst_file_proto) {
    UINT64 remaining = file_sz;
    while (s == EFI_SUCCESS && remaining > 0) {
      UINTN chunk = (remaining > (UINT64)buf_sz) ? buf_sz : (UINTN)remaining;
      UINTN read_bytes = chunk;
      s = src_file->Read(src_file, &read_bytes, buf);
      if (s == EFI_SUCCESS && read_bytes != chunk) s = EFI_DEVICE_ERROR;
      if (s == EFI_SUCCESS) {
        UINTN write_bytes = chunk;
        s = dst_file_proto->Write(dst_file_proto, &write_bytes, buf);
        if (s == EFI_SUCCESS && write_bytes != chunk) s = EFI_DEVICE_ERROR;
      }
      if (s == EFI_SUCCESS) remaining -= (UINT64)chunk;
    }
    if (s == EFI_SUCCESS)
      s = dst_file_proto->Flush ? dst_file_proto->Flush(dst_file_proto) : EFI_UNSUPPORTED;
    if (s == EFI_SUCCESS) {
      s = dst_file_proto->Close(dst_file_proto);
    } else {
      if (dst_file_proto->Delete) (VOID)dst_file_proto->Delete(dst_file_proto);
      else (VOID)dst_file_proto->Close(dst_file_proto);
    }
  }

  if (dst_dir_proto != dst_root) dst_dir_proto->Close(dst_dir_proto);
  dst_root->Close(dst_root);
  bs->FreePool(buf);
  if (src_file) src_file->Close(src_file);
  src_root->Close(src_root);
  return s;
}

static UINT32 InstallArchMask = 0;

VOID GuSetInstallArchMask(UINT32 mask) { InstallArchMask = mask; }

#define GU_INSTALL_ARCH_SLOTS 3U

/* Returns the asset set for install slot idx (0..2), or NULL when not selected.
 * With mask == 0, only slot 0 is used: the currently bound GPU's architecture. */
static const GU_ARCH_ASSETS *InstallArchAt(UINTN idx) {
  if (!InstallArchMask) return idx == 0 ? GuGetArchAssets() : NULL;
  switch (idx) {
    case 0: return (InstallArchMask & GU_ARCH_BIT_ADA)    ? GuGetArchAssetsFor(FALSE, FALSE) : NULL;
    case 1: return (InstallArchMask & GU_ARCH_BIT_AMPERE) ? GuGetArchAssetsFor(TRUE, FALSE)  : NULL;
    case 2: return (InstallArchMask & GU_ARCH_BIT_TURING) ? GuGetArchAssetsFor(FALSE, TRUE)  : NULL;
    default: return NULL;
  }
}

/* Ada and Ampere share the byte-identical gsp_ga10x.bin (84,277,400 bytes), and
 * boot_io.c resolves alt_gsp_path when loading entry index 2. Skip staging a
 * second copy under \GA102-ASSETS when \AD102-ASSETS is already staged. */
static BOOLEAN SkipDuplicateSharedGsp(UINTN slot, UINTN entry_idx) {
  return slot == 1 && entry_idx == 2 &&
         (InstallArchMask & GU_ARCH_BIT_ADA) &&
         (InstallArchMask & GU_ARCH_BIT_AMPERE);
}

static EFI_STATUS StageArchAssetsToVolume(EFI_BOOT_SERVICES *bs, EFI_HANDLE src_vol, EFI_HANDLE dst_vol,
                                          BOOLEAN allow_replace, UINT64 needed_bytes) {
  if (!src_vol || !dst_vol || src_vol == dst_vol) return EFI_SUCCESS;
  for (UINTN a = 0; a < GU_INSTALL_ARCH_SLOTS; a++) {
    const GU_ARCH_ASSETS *arch = InstallArchAt(a);
    if (!arch) continue;

    for (UINTN i = 0; i < GU_ASSET_COUNT; i++) {
      if (SkipDuplicateSharedGsp(a, i)) continue;
      const CHAR16 *path = arch->entries[i].path;
      if (!path) continue;
      const CHAR16 *last_slash = NULL;
      for (const CHAR16 *q = path; *q; q++) {
        if (*q == L'\\') last_slash = q;
      }
      if (last_slash && last_slash[1]) {
        CHAR16 dir[64];
        UINTN dir_len = (UINTN)(last_slash - path);
        if (dir_len < 63) {
          for (UINTN k = 0; k < dir_len; k++) dir[k] = path[k];
          dir[dir_len] = 0;
          const CHAR16 *name = last_slash + 1;
          EFI_STATUS s = CopyFileBetweenVolumes(bs, src_vol, path, dst_vol, dir, name, FALSE, allow_replace);
          if (s != EFI_SUCCESS) {
            GuLog("StageArchAssetsToVolume: failed to stage %s to internal volume (s=%#llx)%s (needed ~%llu MB)\n",
                  arch->entries[i].name, (unsigned long long)s,
                  s == EFI_VOLUME_FULL ? " [VOLUME FULL]" : "",
                  (unsigned long long)((needed_bytes + 1048575ULL) >> 20));
            return s;
          }
        }
      }
    }
  }
  return EFI_SUCCESS;
}

static CHAR16 AsciiToUpper16(CHAR16 c) {
  return (c >= L'a' && c <= L'z') ? (CHAR16)(c - L'a' + L'A') : c;
}

static BOOLEAN StrEqNoCase16(const CHAR16 *a, const CHAR16 *b) {
  if (!a || !b) return FALSE;
  UINTN la = 0, lb = 0;
  while (a[la]) la++;
  while (b[lb]) lb++;
  while (la > 0 && a[la - 1] == L' ') la--;
  while (lb > 0 && b[lb - 1] == L' ') lb--;
  if (la != lb) return FALSE;
  for (UINTN i = 0; i < la; i++) {
    if (AsciiToUpper16(a[i]) != AsciiToUpper16(b[i])) return FALSE;
  }
  return TRUE;
}

static BOOLEAN IsInternalNonUsbFsHandle(EFI_BOOT_SERVICES *bs, EFI_HANDLE h) {
  if (!bs || !h) return FALSE;
  EFI_DEVICE_PATH_PROTOCOL *p = NULL;
  if (bs->HandleProtocol(h, &PathGuid, (VOID **)&p) != EFI_SUCCESS || !p) return FALSE;
  BOOLEAN is_usb = FALSE, is_media = FALSE;
  return WalkDevicePath(p, &is_usb, &is_media) && is_media && !is_usb;
}

static BOOLEAN GetVolumeFsStats(EFI_BOOT_SERVICES *bs, EFI_HANDLE vol,
                                BOOLEAN *out_ro, UINT64 *out_vol_sz,
                                UINT64 *out_free_sz, CHAR16 *out_label, UINTN label_cap) {
  if (out_ro) *out_ro = FALSE;
  if (out_vol_sz) *out_vol_sz = 0;
  if (out_free_sz) *out_free_sz = 0;
  if (out_label && label_cap) out_label[0] = 0;
  if (!bs || !vol) return FALSE;

  EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *fs = NULL;
  EFI_FILE_PROTOCOL *root = NULL;
  if (bs->HandleProtocol(vol, &FsGuid, (VOID **)&fs) != EFI_SUCCESS || !fs) return FALSE;
  if (fs->OpenVolume(fs, &root) != EFI_SUCCESS || !root || !root->GetInfo) {
    if (root) root->Close(root);
    return FALSE;
  }

  UINT64 buf[64];
  UINTN sz = sizeof(buf);
  EFI_STATUS s = root->GetInfo(root, &FsInfoGuid, &sz, buf);
  root->Close(root);
  if (s != EFI_SUCCESS || sz < offsetof(GU_EFI_FILE_SYSTEM_INFO, VolumeLabel)) return FALSE;

  const GU_EFI_FILE_SYSTEM_INFO *info = (const GU_EFI_FILE_SYSTEM_INFO *)buf;
  if (out_ro) *out_ro = info->ReadOnly;
  if (out_vol_sz) *out_vol_sz = info->VolumeSize;
  if (out_free_sz) *out_free_sz = info->FreeSpace;
  if (out_label && label_cap > 0) {
    UINTN max_chars = (sz - offsetof(GU_EFI_FILE_SYSTEM_INFO, VolumeLabel)) / sizeof(CHAR16);
    UINTN i = 0;
    while (i < max_chars && i + 1 < label_cap && info->VolumeLabel[i]) {
      out_label[i] = info->VolumeLabel[i];
      i++;
    }
    out_label[i] = 0;
  }
  return TRUE;
}

static UINT64 GetFileByteSize(EFI_BOOT_SERVICES *bs, EFI_HANDLE vol, const CHAR16 *path) {
  if (!bs || !vol || !path) return 0;
  EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *fs = NULL;
  EFI_FILE_PROTOCOL *root = NULL, *file = NULL;
  if (bs->HandleProtocol(vol, &FsGuid, (VOID **)&fs) != EFI_SUCCESS || !fs) return 0;
  if (fs->OpenVolume(fs, &root) != EFI_SUCCESS || !root) return 0;
  UINT64 out_size = 0;
  if (root->Open(root, &file, (CHAR16 *)path, EFI_FILE_MODE_READ, 0) == EFI_SUCCESS && file) {
    UINT64 info_buf[128];
    UINTN info_sz = sizeof(info_buf);
    if (file->GetInfo(file, &InfoGuid, &info_sz, info_buf) == EFI_SUCCESS &&
        info_sz >= GU_MIN_EFI_FILE_INFO_BYTES) {
      out_size = ((const EFI_FILE_INFO *)info_buf)->FileSize;
    }
    file->Close(file);
  }
  root->Close(root);
  return out_size;
}

static UINT64 CalcRequiredInternalBytes(EFI_BOOT_SERVICES *bs, EFI_HANDLE src_vol,
                                        const CHAR16 *src_driver_path) {
  UINT64 driver_sz = GetFileByteSize(bs, src_vol, src_driver_path);
  if (driver_sz == 0) driver_sz = GU_FALLBACK_DRIVER_BYTES;

  UINT64 assets_sz = 0;
  for (UINTN a = 0; a < GU_INSTALL_ARCH_SLOTS; a++) {
    const GU_ARCH_ASSETS *arch = InstallArchAt(a);
    if (!arch) continue;
    for (UINTN i = 0; i < GU_ASSET_COUNT; i++) {
      if (SkipDuplicateSharedGsp(a, i)) continue;
      if (arch->entries[i].path && arch->entries[i].bytes > 0) {
        assets_sz += (UINT64)arch->entries[i].bytes;
      }
    }
  }
  if (assets_sz > 0) assets_sz += 1048576ULL; /* 1 MiB FAT32 cluster overhead */
  return driver_sz + assets_sz;
}

static UINT64 CalcNetAdditionalBytes(EFI_BOOT_SERVICES *bs, EFI_HANDLE cand,
                                     UINT64 total_needed_bytes) {
  UINT64 reclaimable = GetFileByteSize(bs, cand, DriverFile);
  for (UINTN a = 0; a < GU_INSTALL_ARCH_SLOTS; a++) {
    const GU_ARCH_ASSETS *arch = InstallArchAt(a);
    if (!arch) continue;
    for (UINTN i = 0; i < GU_ASSET_COUNT; i++) {
      if (SkipDuplicateSharedGsp(a, i)) continue;
      if (arch->entries[i].path) {
        reclaimable += GetFileByteSize(bs, cand, arch->entries[i].path);
      }
    }
  }
  return (total_needed_bytes > reclaimable) ? (total_needed_bytes - reclaimable) : 0ULL;
}

static BOOLEAN HasAnyOwnDriverOnVolume(EFI_BOOT_SERVICES *bs, EFI_HANDLE vol) {
  if (DriverFilePresentOnVolume(bs, vol, DriverFile) == EFI_SUCCESS) return TRUE;
  for (UINTN slot = 1; slot <= GU_DRIVER_UPDATE_SLOTS; slot++) {
    CHAR16 upd_path[GU_DRIVER_UPDATE_MAX_CHARS];
    DriverUpdatePath(upd_path, slot);
    if (DriverFilePresentOnVolume(bs, vol, upd_path) == EFI_SUCCESS) return TRUE;
    CHAR16 leg_path[sizeof(DriverLegacyUpdateTemplate) / sizeof(CHAR16)];
    DriverLegacyUpdatePath(leg_path, slot);
    if (DriverFilePresentOnVolume(bs, vol, leg_path) == EFI_SUCCESS) return TRUE;
  }
  return FALSE;
}

/* UEFI EFI_FILE_PROTOCOL.Delete() always closes the handle even if deletion fails
 * (e.g. EFI_ACCESS_DENIED / EFI_WARN_DELETE_FAILURE). Only call Close() if Delete is NULL. */
static BOOLEAN DeleteOpenedFile(EFI_FILE_PROTOCOL *f) {
  if (!f) return FALSE;
  if (f->Delete) return f->Delete(f) == EFI_SUCCESS;
  if (f->Close) (VOID)f->Close(f);
  return FALSE;
}

static BOOLEAN DeleteAssetDirTree(EFI_FILE_PROTOCOL *root, const CHAR16 *dir_path) {
  if (!root || !dir_path) return FALSE;
  EFI_FILE_PROTOCOL *dir = NULL;
  if (root->Open(root, &dir, (CHAR16 *)dir_path, EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0)
      != EFI_SUCCESS || !dir) {
    return FALSE;
  }

  BOOLEAN deleted_any = FALSE;
  if (dir->Read) {
    for (UINTN pass = 0; pass < 64U; pass++) {
      BOOLEAN deleted_in_pass = FALSE;
      if (dir->SetPosition) (VOID)dir->SetPosition(dir, 0);
      for (;;) {
        union {
          EFI_FILE_INFO info;
          UINT8 raw[1024];
        } u;
        UINTN sz = sizeof(u.raw);
        EFI_STATUS rs = dir->Read(dir, &sz, u.raw);
        if (rs != EFI_SUCCESS || sz < GU_MIN_EFI_FILE_INFO_BYTES) break;
        UINTN max_name_chars = (sz - (UINTN)offsetof(EFI_FILE_INFO, FileName)) / sizeof(CHAR16);
        if (max_name_chars == 0U) continue;
        u.info.FileName[max_name_chars - 1U] = 0;
        if (!u.info.FileName[0]) continue;
        if ((u.info.FileName[0] == L'.' && u.info.FileName[1] == 0) ||
            (u.info.FileName[0] == L'.' && u.info.FileName[1] == L'.' && u.info.FileName[2] == 0))
          continue;
        if (u.info.Attribute & EFI_FILE_DIRECTORY) continue;
        EFI_FILE_PROTOCOL *child = NULL;
        if (dir->Open(dir, &child, u.info.FileName,
                      EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0) == EFI_SUCCESS && child) {
          if ((u.info.Attribute & EFI_FILE_READ_ONLY) && child->SetInfo) {
            u.info.Attribute &= ~(UINT64)EFI_FILE_READ_ONLY;
            (VOID)child->SetInfo(child, &InfoGuid, sz, &u.info);
          }
          if (DeleteOpenedFile(child)) {
            deleted_in_pass = TRUE;
            deleted_any = TRUE;
          }
        }
      }
      if (!deleted_in_pass) break;
    }
  }

  if (DeleteOpenedFile(dir)) deleted_any = TRUE;
  return deleted_any;
}

static BOOLEAN DeleteDriverFilesAndAssetsIfPresent(EFI_BOOT_SERVICES *bs, EFI_HANDLE vol,
                                                   BOOLEAN include_assets) {
  if (!bs || !vol) return FALSE;
  static const CHAR16 *AssetDirs[3] = {
      L"\\AD102-ASSETS", L"\\GA102-ASSETS", L"\\TU102-ASSETS"};
  BOOLEAN removed_any = FALSE;
  EFI_SIMPLE_FILE_SYSTEM_PROTOCOL *fs = NULL;
  EFI_FILE_PROTOCOL *root = NULL, *file = NULL;
  if (bs->HandleProtocol(vol, &FsGuid, (VOID **)&fs) == EFI_SUCCESS && fs &&
      fs->OpenVolume(fs, &root) == EFI_SUCCESS && root) {
    file = NULL;
    if (root->Open(root, &file, (CHAR16 *)DriverFile,
                   EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0) == EFI_SUCCESS && file) {
      if (DeleteOpenedFile(file)) removed_any = TRUE;
    }
    for (UINTN slot = 1; slot <= GU_DRIVER_UPDATE_SLOTS; slot++) {
      CHAR16 upd_path[GU_DRIVER_UPDATE_MAX_CHARS];
      DriverUpdatePath(upd_path, slot);
      file = NULL;
      if (root->Open(root, &file, upd_path,
                     EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0) == EFI_SUCCESS && file) {
        if (DeleteOpenedFile(file)) removed_any = TRUE;
      }
      CHAR16 leg_path[sizeof(DriverLegacyUpdateTemplate) / sizeof(CHAR16)];
      DriverLegacyUpdatePath(leg_path, slot);
      file = NULL;
      if (root->Open(root, &file, leg_path,
                     EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0) == EFI_SUCCESS && file) {
        if (DeleteOpenedFile(file)) removed_any = TRUE;
      }
    }
    file = NULL;
    if (root->Open(root, &file, L"\\EFI\\BOOT\\AdaUnlockDxe.efi",
                   EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE, 0) == EFI_SUCCESS && file) {
      if (DeleteOpenedFile(file)) removed_any = TRUE;
    }
    if (include_assets) {
      for (UINTN d = 0; d < 3U; d++) {
        if (DeleteAssetDirTree(root, AssetDirs[d])) removed_any = TRUE;
      }
    }
    root->Close(root);
  }
  return removed_any;
}

static VOID AddCandidateUnique(EFI_HANDLE *list, UINTN *count, UINTN cap, EFI_HANDLE h) {
  if (!h || *count >= cap) return;
  for (UINTN i = 0; i < *count; i++) {
    if (list[i] == h) return;
  }
  list[(*count)++] = h;
}

static EFI_HANDLE LocateInternalEspVolume(EFI_BOOT_SERVICES *bs) {
  EFI_HANDLE target = GuBootGetTargetEspVolume();
  if (target) return target;

  EFI_HANDLE *h = NULL;
  UINTN count = 0;
  EFI_STATUS s = bs->LocateHandleBuffer(ByProtocol, &FsGuid, NULL, &count, &h);
  if (s != EFI_SUCCESS || !h) return NULL;

  for (UINTN i = 0; i < count; i++) {
    if (IsInternalNonUsbFsHandle(bs, h[i]) &&
        DriverFilePresentOnVolume(bs, h[i], L"\\EFI\\Microsoft\\Boot\\bootmgfw.efi") == EFI_SUCCESS) {
      target = h[i];
      break;
    }
  }
  bs->FreePool(h);
  return target;
}

static BOOLEAN CleanupAllInternalDriverArtifacts(EFI_BOOT_SERVICES *bs) {
  if (!bs) return FALSE;
  BOOLEAN removed_any = FALSE;
  EFI_HANDLE primary_esp = LocateInternalEspVolume(bs);
  if (primary_esp && DeleteDriverFilesAndAssetsIfPresent(bs, primary_esp, TRUE)) {
    removed_any = TRUE;
  }

  EFI_HANDLE *h = NULL;
  UINTN fs_count = 0;
  if (bs->LocateHandleBuffer(ByProtocol, &FsGuid, NULL, &fs_count, &h) == EFI_SUCCESS && h) {
    for (UINTN i = 0; i < fs_count; i++) {
      if (h[i] && h[i] != primary_esp && IsInternalNonUsbFsHandle(bs, h[i])) {
        if (DeleteDriverFilesAndAssetsIfPresent(bs, h[i], TRUE)) {
          removed_any = TRUE;
        }
      }
    }
    bs->FreePool(h);
  }
  return removed_any;
}

static UINTN CollectInternalInstallCandidates(EFI_BOOT_SERVICES *bs,
                                            EFI_HANDLE src_vol,
                                            UINT64 needed_bytes,
                                            const UINT8 *previous_option, UINTN previous_size,
                                            BOOLEAN *matched_previous_volume,
                                            EFI_HANDLE *out_list,
                                            UINTN out_cap) {
  UINTN total = 0;
  EFI_HANDLE primary_esp = LocateInternalEspVolume(bs);
  /* Setup without a USB stick: the menu runs from an internal partition that already holds
   * every file, so that partition is the first choice. */
  BOOLEAN src_internal = IsInternalNonUsbFsHandle(bs, src_vol);
  if (src_internal) AddCandidateUnique(out_list, &total, out_cap, src_vol);
  if (primary_esp && primary_esp != src_vol) {
    AddCandidateUnique(out_list, &total, out_cap, primary_esp);
  }

  EFI_HANDLE *h = NULL;
  UINTN fs_count = 0;
  if (bs->LocateHandleBuffer(ByProtocol, &FsGuid, NULL, &fs_count, &h) != EFI_SUCCESS || !h) {
    return total;
  }

  EFI_HANDLE labeled[GU_MAX_FS_HANDLES];
  EFI_HANDLE small_fat[GU_MAX_FS_HANDLES];
  UINTN labeled_n = 0, small_n = 0;

  for (UINTN i = 0; i < fs_count; i++) {
    EFI_HANDLE cand = h[i];
    if (!cand || (cand == src_vol && !src_internal)) continue;
    if (!IsInternalNonUsbFsHandle(bs, cand)) continue;

    EFI_DEVICE_PATH_PROTOCOL *path = NULL;
    if (previous_size &&
        bs->HandleProtocol(cand, &PathGuid, (VOID **)&path) == EFI_SUCCESS) {
      UINTN path_size = GetDevicePathSize(path);
      UINTN offset = sizeof(UINT32) + sizeof(UINT16) + sizeof(DriverDescription);
      if (path_size > 4 && previous_size >= offset + path_size &&
          !memcmp(previous_option + offset, path, path_size - 4) &&
          previous_option[offset + path_size - 4] == 0x04 &&
          previous_option[offset + path_size - 3] == 0x04) {
        out_list[0] = cand;
        *matched_previous_volume = TRUE;
        bs->FreePool(h);
        return 1;
      }
    }
    if (cand == primary_esp || cand == src_vol) continue;
    BOOLEAN ro = FALSE;
    UINT64 vol_sz = 0, free_sz = 0;
    CHAR16 label[64];
    BOOLEAN fs_ok = GetVolumeFsStats(bs, cand, &ro, &vol_sz, &free_sz, label, 64);
    if (fs_ok && ro) continue;

    BOOLEAN is_marked =
        (fs_ok && (StrEqNoCase16(label, L"GPU_UNLOCK") || StrEqNoCase16(label, L"UNLOCK_ESP"))) ||
        DriverFilePresentOnVolume(bs, cand, L"\\GPU-UNLOCK") == EFI_SUCCESS ||
        HasAnyOwnDriverOnVolume(bs, cand);
    if (is_marked) {
      AddCandidateUnique(labeled, &labeled_n, GU_MAX_FS_HANDLES, cand);
    } else if (fs_ok && vol_sz > 0 && vol_sz <= GU_MAX_AUTO_PART_BYTES && free_sz >= needed_bytes) {
      AddCandidateUnique(small_fat, &small_n, GU_MAX_FS_HANDLES, cand);
    }
  }
  bs->FreePool(h);

  for (UINTN i = 0; i < labeled_n; i++) AddCandidateUnique(out_list, &total, out_cap, labeled[i]);
  for (UINTN i = 0; i < small_n; i++) AddCandidateUnique(out_list, &total, out_cap, small_fat[i]);
  return total;
}

EFI_STATUS GuInstallDriverOption(EFI_HANDLE image, EFI_SYSTEM_TABLE *t) {
  if (!image || !t || !t->BootServices || !t->RuntimeServices) return EFI_INVALID_PARAMETER;
  EFI_BOOT_SERVICES *bs = t->BootServices;
  EFI_RUNTIME_SERVICES *rs = t->RuntimeServices;

  LastInstallOnEsp = FALSE;
  LastInstallInPlace = FALSE;
  EFI_LOADED_IMAGE_PROTOCOL *loaded = NULL;
  EFI_STATUS s = bs->HandleProtocol(image, &LoadedGuid, (VOID **)&loaded);
  if (s != EFI_SUCCESS || !loaded || !loaded->DeviceHandle) return EFI_UNSUPPORTED;

  /* Verify source driver file exists on the boot medium */
  /* On an internal partition, \\EFI\\Drivers may hold the older driver that is active right now.
   * The new one is staged in \\EFI\\BOOT, so that copy comes first there. */
  static const CHAR16 StagedDriverFile[] = L"\\EFI\\BOOT\\AdaUnlockDxe.efi";
  BOOLEAN src_internal = IsInternalNonUsbFsHandle(bs, loaded->DeviceHandle);
  const CHAR16 *src_driver_path = src_internal ? StagedDriverFile : DriverFile;
  s = DriverFilePresentOnVolume(bs, loaded->DeviceHandle, src_driver_path);
  if (s != EFI_SUCCESS) {
    src_driver_path = src_internal ? DriverFile : StagedDriverFile;
    s = DriverFilePresentOnVolume(bs, loaded->DeviceHandle, src_driver_path);
    if (s != EFI_SUCCESS) return s;
  }

  // Read NVRAM first: if it cannot be read, nothing is copied and nothing is registered.
  UINT16 order[GU_DRIVER_ORDER_MAX];
  UINTN count = 0, first_own = 0, first_free = 0;
  BOOLEAN own[GU_DRIVER_SCAN_SLOTS];
  s = ReadDriverOrder(rs, order, &count);
  if (s != EFI_SUCCESS) return s;
  s = ScanDriverOptions(rs, own, &first_own, &first_free);
  if (s != EFI_SUCCESS) return s;
  BOOLEAN reinstall = first_own != GU_DRIVER_SCAN_SLOTS;
  UINTN slot = reinstall ? first_own : first_free;
  if (slot == GU_DRIVER_SCAN_SLOTS) return EFI_OUT_OF_RESOURCES;
  BOOLEAN listed = FALSE;
  for (UINTN i = 0; i < count; i++) {
    if (order[i] < GU_DRIVER_SCAN_SLOTS && own[order[i]]) {
      slot = order[i];
      listed = TRUE;
      break;
    }
  }
  if (!listed && count == GU_DRIVER_ORDER_MAX) return EFI_OUT_OF_RESOURCES;

  CHAR16 name[] = L"Driver0000";
  SetDriverSlot(name, slot);
  UINT8 previous_option[1024];
  UINTN previous_size = 0;
  UINT32 previous_attrs = GU_DRIVER_VAR_ATTRS;
  if (reinstall) {
    previous_size = sizeof(previous_option);
    s = rs->GetVariable(name, &GlobalGuid, &previous_attrs, &previous_size, previous_option);
    if (s != EFI_SUCCESS) return s;
    if (!IsOwnOption(previous_option, previous_size)) return EFI_COMPROMISED_DATA;
  }

  EFI_HANDLE install_vol = loaded->DeviceHandle;
  BOOLEAN is_internal = FALSE;
  CHAR16 install_path[GU_DRIVER_UPDATE_MAX_CHARS];
  DriverBasePath(install_path);
  UINT64 needed_bytes = CalcRequiredInternalBytes(bs, loaded->DeviceHandle, src_driver_path);
  EFI_HANDLE candidates[GU_MAX_FS_HANDLES];
  BOOLEAN matched_previous_volume = FALSE;
  UINTN cand_count = CollectInternalInstallCandidates(
      bs, loaded->DeviceHandle, needed_bytes, previous_option, previous_size,
      &matched_previous_volume, candidates, GU_MAX_FS_HANDLES);

  EFI_STATUS last_internal_err = EFI_VOLUME_FULL;
  for (UINTN ci = 0; ci < cand_count; ci++) {
    DriverBasePath(install_path);
    EFI_HANDLE cand = candidates[ci];
    BOOLEAN ro = FALSE;
    UINT64 vol_sz = 0, free_sz = 0;
    CHAR16 label[64];
    BOOLEAN fs_ok = GetVolumeFsStats(bs, cand, &ro, &vol_sz, &free_sz, label, 64);
    BOOLEAN existing_driver = matched_previous_volume || HasAnyOwnDriverOnVolume(bs, cand);
    if ((existing_driver || reinstall) && fs_ok && ro) return EFI_WRITE_PROTECTED;
    UINT64 required_free = (cand == loaded->DeviceHandle || (!reinstall && !existing_driver))
                               ? CalcNetAdditionalBytes(bs, cand, needed_bytes)
                               : needed_bytes;
    if (!existing_driver && fs_ok && (ro || free_sz < required_free)) {
      GuLog("GuInstallDriverOption: Skipping internal volume %u (free=%llu MB < needed=%llu MB)\n",
            (unsigned)ci, (unsigned long long)(free_sz >> 20), (unsigned long long)(required_free >> 20));
      continue;
    }

    s = StageArchAssetsToVolume(bs, loaded->DeviceHandle, cand, !reinstall, needed_bytes);
    if (s == EFI_SUCCESS) {
      for (UINTN i = 0; i <= GU_DRIVER_UPDATE_SLOTS; i++) {
        if (i) DriverUpdatePath(install_path, i);
        const CHAR16 *file = install_path + sizeof(L"\\EFI\\Drivers\\") / sizeof(CHAR16) - 1;
        s = CopyFileBetweenVolumes(bs, loaded->DeviceHandle, src_driver_path,
                                   cand, L"\\EFI\\Drivers", file, FALSE, !reinstall);
        if (s == EFI_INCOMPATIBLE_VERSION) continue;
        if (s == EFI_SUCCESS) {
          s = CopyFileBetweenVolumes(bs, loaded->DeviceHandle, src_driver_path,
                                     cand, L"\\EFI\\Drivers", file, TRUE, FALSE);
          if (s == EFI_INCOMPATIBLE_VERSION) s = EFI_DEVICE_ERROR;
        }
        break;
      }
      if (s == EFI_SUCCESS) {
        install_vol = cand;
        is_internal = TRUE;
        LastInstallInPlace = cand == loaded->DeviceHandle;
        GuLog("GuInstallDriverOption: Successfully deployed AdaUnlockDxe.efi and assets to internal volume #%u (label=%ls)\n",
              (unsigned)ci, (fs_ok && label[0]) ? label : L"(ESP)");
        break;
      }
    }
    GuLog("GuInstallDriverOption: staging failed on volume #%u (s=%#llx)\n",
          (unsigned)ci, (unsigned long long)s);
    last_internal_err = s;
    if (s == EFI_INCOMPATIBLE_VERSION) {
      GuLog("GuInstallDriverOption: existing assets differ or no matching or free DXE filename is available; run [R] then [I]\n");
      return s;
    }
    if (existing_driver || reinstall) {
      GuLog("GuInstallDriverOption: existing installation preserved\n");
      return s;
    }
  }
  if (!is_internal && cand_count > 0) {
    GuLog("GuInstallDriverOption: Refusing silent USB fallback because an internal volume exists (status=%#llx). Run Universal-GPU-Unlock.exe in Windows to prepare a GPU_UNLOCK partition.\n",
          (unsigned long long)last_internal_err);
    return last_internal_err;
  }
  if (!is_internal) DriverBasePath(install_path);

  /* The USB fallback still requires the canonical file under EFI\\Drivers. */
  if (!is_internal && src_driver_path != DriverFile) {
    GuLog("GuInstallDriverOption: no internal ESP copy and no \\EFI\\Drivers\\AdaUnlockDxe.efi on the USB drive\n");
    return EFI_NOT_FOUND;
  }

  EFI_DEVICE_PATH_PROTOCOL *vol_path = NULL;
  s = bs->HandleProtocol(install_vol, &PathGuid, (VOID **)&vol_path);
  if (s != EFI_SUCCESS || !vol_path) return EFI_UNSUPPORTED;

  UINTN vol_size = GetDevicePathSize(vol_path);
  if (vol_size < 4 || vol_size > 1024U) return EFI_UNSUPPORTED;
  UINTN vol_nodes_size = vol_size - 4; // exclude end node

  UINTN path_bytes = StrSize16(install_path);
  if (path_bytes < 2 || path_bytes > 512U) return EFI_BAD_BUFFER_SIZE;
  UINTN file_node_len = 4 + path_bytes;
  UINTN total_dp_len = vol_nodes_size + file_node_len + 4; // plus end node
  if (file_node_len > 0xFFFFU || total_dp_len > 1024U || total_dp_len > 0xFFFFU) {
    return EFI_BAD_BUFFER_SIZE;
  }
  UINTN desc_bytes = sizeof(DriverDescription);

  UINTN load_opt_size = sizeof(UINT32) + sizeof(UINT16) + desc_bytes + total_dp_len;
  UINT8 *buf = NULL;
  s = bs->AllocatePool(EfiBootServicesData, 2 * load_opt_size, (VOID **)&buf);
  if (s != EFI_SUCCESS || !buf) return EFI_OUT_OF_RESOURCES;

  UINT8 *p = buf;
  // 1. Attributes
  *(UINT32 *)p = LOAD_OPTION_ACTIVE; p += sizeof(UINT32);
  // 2. FilePathListLength
  *(UINT16 *)p = (UINT16)total_dp_len; p += sizeof(UINT16);
  // 3. Description (null-terminated)
  for (UINTN i = 0; i < desc_bytes; i++) p[i] = ((const UINT8 *)DriverDescription)[i];
  p += desc_bytes;

  // 4. FilePathList: Volume Device Path (without end node)
  for (UINTN i = 0; i < vol_nodes_size; i++) p[i] = ((const UINT8 *)vol_path)[i];
  p += vol_nodes_size;

  // File Path Node: Type=4 (Media), SubType=4 (FilePath)
  p[0] = 0x04; p[1] = 0x04;
  p[2] = (UINT8)(file_node_len & 0xff);
  p[3] = (UINT8)((file_node_len >> 8) & 0xff);
  p += 4;
  for (UINTN i = 0; i < path_bytes; i++) p[i] = ((const UINT8 *)install_path)[i];
  p += path_bytes;

  // End Node: Type=0x7f, SubType=0xff, Len=4
  p[0] = 0x7f; p[1] = 0xff; p[2] = 0x04; p[3] = 0x00;

  s = rs->SetVariable(name, &GlobalGuid, GU_DRIVER_VAR_ATTRS, load_opt_size, buf);
  BOOLEAN entry_written = s == EFI_SUCCESS;
  if (s == EFI_SUCCESS) {
    UINTN readback_size = load_opt_size;
    UINT32 attrs = 0;
    s = rs->GetVariable(name, &GlobalGuid, &attrs, &readback_size, buf + load_opt_size);
    if (s == EFI_SUCCESS &&
        (readback_size != load_opt_size || memcmp(buf, buf + load_opt_size, load_opt_size)))
      s = EFI_DEVICE_ERROR;
  }
  bs->FreePool(buf);

  // Prepend our slot to DriverOrder unless it is already listed.
  BOOLEAN order_written = FALSE;
  if (s == EFI_SUCCESS && !listed) {
    UINT16 new_order[GU_DRIVER_ORDER_MAX + 1];
    new_order[0] = (UINT16)slot;
    for (UINTN i = 0; i < count; i++) new_order[i + 1] = order[i];
    s = rs->SetVariable(L"DriverOrder", &GlobalGuid, GU_DRIVER_VAR_ATTRS, (count + 1) * sizeof(UINT16), new_order);
    order_written = s == EFI_SUCCESS;
  }

  if (s == EFI_SUCCESS) {
    UINT16 verified_order[GU_DRIVER_ORDER_MAX];
    UINTN verified_count;
    s = ReadDriverOrder(rs, verified_order, &verified_count);
    if (s == EFI_SUCCESS) {
      listed = FALSE;
      for (UINTN i = 0; i < verified_count; i++) if (verified_order[i] == slot) listed = TRUE;
      if (!listed) s = EFI_DEVICE_ERROR;
    }
  }
  if (s != EFI_SUCCESS && entry_written) {
    if (order_written &&
        rs->SetVariable(L"DriverOrder", &GlobalGuid, GU_DRIVER_VAR_ATTRS,
                        count * sizeof(UINT16), count ? order : NULL) != EFI_SUCCESS)
      GuLog("GuInstallDriverOption: failed to restore previous DriverOrder\n");
    if (rs->SetVariable(name, &GlobalGuid, previous_attrs, previous_size,
                        previous_size ? previous_option : NULL) != EFI_SUCCESS)
      GuLog("GuInstallDriverOption: failed to restore previous Driver entry\n");
  }
  if (s == EFI_SUCCESS) {
    LastInstallOnEsp = is_internal;
    GuLog("GuInstallDriverOption: Registered Driver%04x in DriverOrder (internal_esp=%u)\n",
          (unsigned)slot, (unsigned)is_internal);
    GuLog("GuInstallDriverOption: NVRAM readback verified. Automatic dispatch depends on platform firmware.\n");
  }
  return s;
}

/* Removes every AdaUnlock slot from DriverOrder. The Driver#### entries stay. */
static EFI_STATUS DropOwnFromOrder(EFI_RUNTIME_SERVICES *rs, const UINT16 *order, UINTN count,
                                   const BOOLEAN own[GU_DRIVER_SCAN_SLOTS]) {
  UINT16 kept[GU_DRIVER_ORDER_MAX];
  UINTN kept_count = 0;
  for (UINTN i = 0; i < count; i++) {
    if (order[i] >= GU_DRIVER_SCAN_SLOTS || !own[order[i]]) kept[kept_count++] = order[i];
  }
  if (kept_count == count) return EFI_SUCCESS;
  return rs->SetVariable(L"DriverOrder", &GlobalGuid, GU_DRIVER_VAR_ATTRS,
                         kept_count * sizeof(UINT16), kept_count ? kept : NULL);
}

/* Called by the DXE driver after a failed unlock. The entry and its files stay,
 * but the entry leaves DriverOrder, so the next boot runs without the unlock
 * instead of failing and shutting down again. [I] adds it back, [R] removes it. */
EFI_STATUS GuDisableDriverOption(EFI_SYSTEM_TABLE *t) {
  if (!t || !t->RuntimeServices) return EFI_INVALID_PARAMETER;
  EFI_RUNTIME_SERVICES *rs = t->RuntimeServices;

  UINT16 order[GU_DRIVER_ORDER_MAX];
  UINTN count = 0, first_own = 0, first_free = 0;
  BOOLEAN own[GU_DRIVER_SCAN_SLOTS];
  EFI_STATUS s = ReadDriverOrder(rs, order, &count);
  if (s != EFI_SUCCESS) return s;
  s = ScanDriverOptions(rs, own, &first_own, &first_free);
  if (s != EFI_SUCCESS) return s;
  if (first_own == GU_DRIVER_SCAN_SLOTS) return EFI_NOT_FOUND;
  return DropOwnFromOrder(rs, order, count, own);
}

EFI_STATUS GuRemoveDriverOption(EFI_SYSTEM_TABLE *t) {
  if (!t || !t->RuntimeServices) return EFI_INVALID_PARAMETER;
  EFI_RUNTIME_SERVICES *rs = t->RuntimeServices;

  UINT16 order[GU_DRIVER_ORDER_MAX];
  UINTN count = 0, first_own = 0, first_free = 0;
  BOOLEAN own[GU_DRIVER_SCAN_SLOTS];
  EFI_STATUS s = ReadDriverOrder(rs, order, &count);
  if (s != EFI_SUCCESS) return s;
  s = ScanDriverOptions(rs, own, &first_own, &first_free);
  if (s != EFI_SUCCESS) return s;

  BOOLEAN had_nvram = (first_own != GU_DRIVER_SCAN_SLOTS);
  EFI_STATUS result = EFI_SUCCESS;
  if (had_nvram) {
    s = DropOwnFromOrder(rs, order, count, own);
    if (s != EFI_SUCCESS) return s;

    for (UINTN slot = first_own; slot < GU_DRIVER_SCAN_SLOTS; slot++) {
      if (!own[slot]) continue;
      CHAR16 name[] = L"Driver0000";
      SetDriverSlot(name, slot);
      s = rs->SetVariable(name, &GlobalGuid, GU_DRIVER_VAR_ATTRS, 0, NULL);
      if (s != EFI_SUCCESS && result == EFI_SUCCESS) result = s;
    }
  }

  /* Clean up driver files (canonical + Dxe1..9 + legacy Dx1..9) and *-ASSETS
   * from internal ESP and any dedicated unlock partition—even if NVRAM slots
   * were previously cleared or wiped. */
  BOOLEAN removed_files = t->BootServices ? CleanupAllInternalDriverArtifacts(t->BootServices) : FALSE;
  if (!had_nvram && !removed_files) return EFI_NOT_FOUND;

  return result;
}
