"""Boot logs (RUN*.TXT), the S3 status derived from them, and the boot menu language on USB/ESP.

SPDX-License-Identifier: GPL-2.0-only
"""
import ctypes
import os
import subprocess
from ctypes import wintypes

import gu_cli


def _list_drive_roots():
    if os.name != "nt":
        return []
    roots = []
    try:
        mask = ctypes.windll.kernel32.GetLogicalDrives()
        for i in range(26):
            if mask & (1 << i):
                roots.append(f"{chr(65 + i)}:\\")
    except Exception:
        pass
    return roots


def _enumerate_hidden_fat32_roots():
    """Return unmounted/hidden FAT32 \\\\?\\Volume{...}\\ roots (e.g. GPU_UNLOCK) without requiring admin."""
    if os.name != "nt":
        return []
    roots = []
    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    k32.SetThreadErrorMode.argtypes = [wintypes.DWORD, ctypes.POINTER(wintypes.DWORD)]
    k32.SetThreadErrorMode.restype = wintypes.BOOL
    k32.FindFirstVolumeW.argtypes = [wintypes.LPWSTR, wintypes.DWORD]
    k32.FindFirstVolumeW.restype = wintypes.HANDLE
    k32.FindNextVolumeW.argtypes = [wintypes.HANDLE, wintypes.LPWSTR, wintypes.DWORD]
    k32.FindNextVolumeW.restype = wintypes.BOOL
    k32.FindVolumeClose.argtypes = [wintypes.HANDLE]
    k32.FindVolumeClose.restype = wintypes.BOOL
    k32.GetDriveTypeW.argtypes = [wintypes.LPCWSTR]
    k32.GetDriveTypeW.restype = wintypes.UINT
    k32.GetVolumeNameForVolumeMountPointW.argtypes = [wintypes.LPCWSTR, wintypes.LPWSTR, wintypes.DWORD]
    k32.GetVolumeNameForVolumeMountPointW.restype = wintypes.BOOL
    k32.GetVolumeInformationW.argtypes = [
        wintypes.LPCWSTR, wintypes.LPWSTR, wintypes.DWORD,
        ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p,
        wintypes.LPWSTR, wintypes.DWORD,
    ]
    k32.GetVolumeInformationW.restype = wintypes.BOOL

    mounted_guids = set()
    for drv in _list_drive_roots():
        try:
            vbuf = ctypes.create_unicode_buffer(256)
            if k32.GetVolumeNameForVolumeMountPointW(drv, vbuf, 256):
                mounted_guids.add(vbuf.value.upper())
        except Exception:
            pass

    invalid = wintypes.HANDLE(-1).value
    handle = invalid
    old_mode = wintypes.DWORD(0)
    mode_changed = bool(k32.SetThreadErrorMode(0x0001, ctypes.byref(old_mode)))  # SEM_FAILCRITICALERRORS
    try:
        buf = ctypes.create_unicode_buffer(1024)
        handle = k32.FindFirstVolumeW(buf, 1024)
        if handle == invalid:
            return roots
        while True:
            vol = buf.value
            if vol and vol.upper() not in mounted_guids:
                if k32.GetDriveTypeW(vol) in (2, 3):  # DRIVE_REMOVABLE / DRIVE_FIXED
                    lbl = ctypes.create_unicode_buffer(256)
                    fs = ctypes.create_unicode_buffer(64)
                    if k32.GetVolumeInformationW(vol, lbl, 256, None, None, None, fs, 64):
                        if fs.value.upper() in ("FAT32", "FAT", "EXFAT"):
                            roots.append((vol, lbl.value or ""))
            if not k32.FindNextVolumeW(handle, buf, 1024):
                break
    except Exception:
        pass
    finally:
        if handle != invalid:
            try:
                k32.FindVolumeClose(handle)
            except Exception:
                pass
        if mode_changed:
            try:
                k32.SetThreadErrorMode(old_mode.value, None)
            except Exception:
                pass
    return roots


def _list_log_search_roots():
    """Return (root_path, volume_label, is_hidden) tuples across drive letters and hidden FAT32 volumes."""
    entries = [(root, "", False) for root in _list_drive_roots()]
    for vol, lbl in _enumerate_hidden_fat32_roots():
        entries.append((vol, lbl, True))
    return entries


def sync_boot_lang_cfg(lang):
    """Only the Windows CLI can verify the USB installation receipt."""
    code = str(lang or "en").lower()[:2]
    if code not in ("zh", "de", "en"):
        code = "en"
    rc, report = gu_cli.run_cli_json(["logs", "sync-lang", "--lang", code])
    return (report or {}).get("updated_paths", []) if rc == 0 else []


def get_boot_log_export_dir(repo_dir=None):
    """Return writable Boot-Logs export directory (prefer repo_dir/Boot-Logs, fallback LOCALAPPDATA)."""
    if repo_dir:
        cand = os.path.join(repo_dir, "Boot-Logs")
        try:
            os.makedirs(cand, exist_ok=True)
            probe = os.path.join(cand, ".write_test")
            with open(probe, "w", encoding="utf-8") as f:
                f.write("ok")
            os.remove(probe)
            return cand
        except Exception:
            pass
    local_app = os.environ.get("LOCALAPPDATA") or os.path.expanduser("~")
    cand = os.path.join(local_app, "UniversalGpuUnlock", "Boot-Logs")
    os.makedirs(cand, exist_ok=True)
    return cand


def export_latest_boot_logs(repo_dir=None, max_files=10, allow_uac=True):
    """Copy newest RUN*.TXT logs from USB / hidden GPU_UNLOCK (or elevated ESP) into Boot-Logs.

    Returns (ok, latest_exported_path, status_message).
    """
    cli_exe = gu_cli.find_gpu_unlock_cli()
    if not cli_exe:
        return False, None, "gpu-unlock.exe was not found; it is needed to export boot logs."
    dest_dir = get_boot_log_export_dir(repo_dir)
    rc, data = gu_cli.run_cli_json(["logs", "export", "--dest", dest_dir, "--max", str(int(max_files))], timeout=20)
    if rc == 0 and isinstance(data, dict) and data.get("ok") and data.get("exported_files"):
        files = data["exported_files"]
        return True, files[0], data.get("message") or f"Exported {len(files)} log(s) to Boot-Logs."

    if isinstance(data, dict) and data.get("message") and not data["message"].startswith("No RUN"):
        return False, None, data["message"]
    not_found = "No RUN*.TXT logs were found on USB, hidden GPU_UNLOCK, or the Windows ESP."
    if not allow_uac or gu_cli.is_windows_admin():
        return False, None, not_found
    # The logs may be on the EFI System Partition, which needs administrator rights.
    before = {}
    try:
        for fn in os.listdir(dest_dir):
            if fn.upper().startswith("RUN") and fn.upper().endswith(".TXT"):
                full = os.path.join(dest_dir, fn)
                before[full] = os.stat(full).st_mtime_ns
    except OSError:
        pass
    params = subprocess.list2cmdline(
        ["logs", "export", "--include-esp", "--dest", dest_dir, "--max", str(int(max_files)), "--json"]
    )
    launched, exit_code, cancelled, uac_err = gu_cli.run_elevated_exe(cli_exe, params, timeout_ms=30000)
    if not launched:
        return False, None, uac_err or ("Administrator elevation cancelled." if cancelled else "Failed to launch elevated log exporter.")
    if exit_code != 0:
        return False, None, not_found
    fresh = []
    try:
        for fn in os.listdir(dest_dir):
            if fn.upper().startswith("RUN") and fn.upper().endswith(".TXT"):
                full = os.path.join(dest_dir, fn)
                mt = os.stat(full).st_mtime_ns
                if before.get(full) != mt:
                    fresh.append((mt, full))
    except OSError:
        pass
    if fresh:
        # The CLI creates new files in newest-source-first order. Their
        # modification times are copy times. Never select an old export.
        def export_order(item):
            mt, path = item
            try:
                created = os.stat(path).st_ctime_ns
            except OSError:
                created = mt
            return mt, created, os.path.basename(path).casefold()
        latest_path = min(fresh, key=export_order)[1]
        try:
            with open(os.path.join(dest_dir, "BOOT_LOG_INFO.txt"), encoding="utf-8") as report:
                name = next((line[12:].strip() for line in report if line.startswith("LatestFile: ")), None)
            latest_path = next((p for _,p in fresh if name and os.path.basename(p).casefold() == name.casefold()), latest_path)
        except (OSError, UnicodeError):
            pass
        count = len(fresh)
    else:
        return False, None, not_found
    return True, latest_path, f"Exported {count} log(s) from EFI System Partition to Boot-Logs ({os.path.basename(latest_path)})."


def _scan_logs():
    """Parsed `gpu-unlock.exe logs scan --json`, or {} without the CLI (always on Linux)."""
    rc, data = gu_cli.run_cli_json(["logs", "scan"])
    return data if rc == 0 and isinstance(data, dict) else {}


def find_latest_run_log():
    """Newest RUN*.TXT on USB, hidden GPU_UNLOCK or mounted drives as parsed by gpu-unlock.exe, or None."""
    return _scan_logs().get("latest") or None


def get_s3_armed_status():
    """Whether S3 persistence is armed: {"code", "label", "detail", ...} from gpu-unlock.exe."""
    report = _scan_logs()
    status = report.get("s3_status")
    if isinstance(status, dict) and {"code", "label", "detail"} <= status.keys():
        # From the same scan, so the Dashboard needs no second process: see get_boot_result().
        return dict(status, boot_result=report["boot_result"]) if "boot_result" in report else status
    return {
        "code": "UNVERIFIED",
        "label": "S3 STATUS UNKNOWN",
        "detail": (
            "gpu-unlock.exe is missing or did not answer."
            if os.name == "nt"
            else "S3 persistence can only be checked on Windows."
        ),
    }


def get_boot_result():
    """Is the card unlocked, according to the newest boot log? {"code", "text"} with one plain sentence.

    Codes: UNLOCKED, UNLOCKED_BEFORE_SLEEP, SKIPPED_ONCE, AUTO_DISABLED, DXE_BYPASSED, NOT_UNLOCKED,
    FAILED (the unlock ran and did not finish), FAST_BOOT_RACE (the GPU was not ready at startup), CSM_STOPPED (CSM is on in the BIOS),
    MENU_NOT_STARTED (the setup still waits for the boot menu), FAST_BOOT (no log, BIOS Fast Boot suspected), UNKNOWN.
    The text is in the language of Windows, or None if gpu-unlock.exe did not answer."""
    result = _scan_logs().get("boot_result")
    if isinstance(result, dict) and {"code", "text"} <= result.keys():
        return result
    return {"code": "UNKNOWN", "text": None}
