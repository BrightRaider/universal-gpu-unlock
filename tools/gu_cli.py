"""Starting programs on this PC: gpu-unlock.exe, nvidia-smi and elevated (UAC) processes.

SPDX-License-Identifier: GPL-2.0-only
"""
import ctypes
import json
import os
import shutil
import subprocess
from ctypes import wintypes


def trusted_windows_exe(name):
    """Resolve executables for privilege elevation using Windows' system directory."""
    if os.name != "nt":
        return None
    buf = ctypes.create_unicode_buffer(32768)
    length = ctypes.WinDLL("kernel32").GetSystemDirectoryW(buf, len(buf))
    if not length or length >= len(buf):
        return None
    path = os.path.join(buf.value, name)
    return path if os.path.isfile(path) else None


def hidden_window():
    """subprocess arguments that keep a console window from flashing up on Windows."""
    if os.name != "nt":
        return {}
    si = subprocess.STARTUPINFO()
    si.dwFlags |= subprocess.STARTF_USESHOWWINDOW
    return {"startupinfo": si, "creationflags": getattr(subprocess, "CREATE_NO_WINDOW", 0)}


def run_hidden(cmd):
    """Run a command without a console window and return its output."""
    return subprocess.check_output(cmd, text=True, stderr=subprocess.PIPE, **hidden_window())


def find_nvidia_smi():
    """Return the first usable full nvidia-smi executable path, or None."""
    if os.name == "nt":
        candidates = [trusted_windows_exe("nvidia-smi.exe")]
    else:
        candidates = [shutil.which("nvidia-smi")]
    for exe in candidates:
        if not exe:
            continue
        try:
            run_hidden([exe, "--version"])
            return exe
        except Exception:
            continue
    return None


def find_gpu_unlock_cli():
    """Return path to native bin\\gpu-unlock.exe on Windows if present, else None."""
    if os.name != "nt":
        return None
    here = os.path.dirname(os.path.abspath(__file__))
    candidates = [
        os.path.join(os.path.dirname(here), "bin", "gpu-unlock.exe"),
        os.path.join(here, "gpu-unlock.exe"),
    ]
    for path in candidates:
        if os.path.isfile(path):
            return path
    return None


def run_cli_json(args, timeout=15):
    """Run gpu-unlock.exe <args> --json hidden and return (returncode, parsed_json_or_none)."""
    cli_exe = find_gpu_unlock_cli()
    if not cli_exe:
        return None, None
    try:
        proc = subprocess.run(
            [cli_exe, *args, "--json"], capture_output=True, text=True, encoding="utf-8", errors="replace",
            timeout=timeout, **hidden_window()
        )
    except Exception:
        return None, None
    out = (proc.stdout or "").strip()
    if not out:
        return proc.returncode, None
    try:
        return proc.returncode, json.loads(out)
    except Exception:
        return proc.returncode, None


def cli_available():
    """True when gpu-unlock.exe can answer a query. Never on Linux, where nvidia-smi is used instead."""
    return find_gpu_unlock_cli() is not None


def is_windows_admin():
    if os.name != "nt":
        return os.geteuid() == 0 if hasattr(os, "geteuid") else False
    try:
        return bool(ctypes.windll.shell32.IsUserAnAdmin())
    except Exception:
        return False


class _SHELLEXECUTEINFOW(ctypes.Structure):
    _fields_ = [
        ("cbSize", wintypes.DWORD),
        ("fMask", wintypes.ULONG),
        ("hwnd", wintypes.HWND),
        ("lpVerb", wintypes.LPCWSTR),
        ("lpFile", wintypes.LPCWSTR),
        ("lpParameters", wintypes.LPCWSTR),
        ("lpDirectory", wintypes.LPCWSTR),
        ("nShow", ctypes.c_int),
        ("hInstApp", wintypes.HINSTANCE),
        ("lpIDList", ctypes.c_void_p),
        ("lpClass", wintypes.LPCWSTR),
        ("hkeyClass", wintypes.HKEY),
        ("dwHotKey", wintypes.DWORD),
        ("hMonitor", wintypes.HANDLE),
        ("hProcess", wintypes.HANDLE),
    ]


def run_elevated_exe(exe_path, params, timeout_ms=20000):
    """Run an executable directly with UAC elevation via ShellExecuteExW (no shell quoting issues).

    Returns (launched: bool, exit_code: int|None, cancelled: bool, err: str).
    """
    if os.name != "nt":
        return False, None, False, "Elevation only supported on Windows."

    SEE_MASK_NOCLOSEPROCESS = 0x00000040
    SEE_MASK_FLAG_NO_UI = 0x00000400
    ERROR_CANCELLED = 1223

    sei = _SHELLEXECUTEINFOW()
    sei.cbSize = ctypes.sizeof(_SHELLEXECUTEINFOW)
    sei.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI
    sei.hwnd = None
    sei.lpVerb = "runas"
    sei.lpFile = str(exe_path)
    sei.lpParameters = str(params)
    sei.lpDirectory = None
    sei.nShow = 0  # SW_HIDE

    shell32 = ctypes.WinDLL("shell32", use_last_error=True)
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)

    shell32.ShellExecuteExW.argtypes = [ctypes.POINTER(_SHELLEXECUTEINFOW)]
    shell32.ShellExecuteExW.restype = wintypes.BOOL
    kernel32.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel32.WaitForSingleObject.restype = wintypes.DWORD
    kernel32.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    kernel32.GetExitCodeProcess.restype = wintypes.BOOL
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel32.CloseHandle.restype = wintypes.BOOL

    ok = shell32.ShellExecuteExW(ctypes.byref(sei))
    if not ok:
        err_code = ctypes.get_last_error()
        if err_code == ERROR_CANCELLED:
            return False, None, True, "UAC elevation was cancelled."
        return False, None, False, f"ShellExecuteExW failed (WinError {err_code})."

    exit_code = None
    if sei.hProcess:
        try:
            if kernel32.WaitForSingleObject(sei.hProcess, timeout_ms) != 0:
                return True, None, False, "The elevated command did not finish in time."
            code = wintypes.DWORD(0)
            if kernel32.GetExitCodeProcess(sei.hProcess, ctypes.byref(code)):
                exit_code = int(code.value)
        finally:
            kernel32.CloseHandle(sei.hProcess)
    return True, exit_code, False, ""
