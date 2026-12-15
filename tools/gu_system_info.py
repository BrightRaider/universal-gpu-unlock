"""
Shared system checks, Power Limit control, S3 persistence detection, and GPU profiles
for quick_check.py and gpu_dashboard.py.
SPDX-License-Identifier: GPL-2.0-only
"""
import base64
import ctypes
from contextlib import nullcontext
from ctypes import wintypes
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import time
import tempfile
from xml.sax.saxutils import escape

WAKE_TASK_NAME = "UniversalGpuUnlock_ReapplyPL"
EXTERNAL_LOAD_THRESHOLD = 15.0


def find_nvidia_smi():
    """Return the first usable full nvidia-smi executable path, or None."""
    if os.name == "nt":
        candidates = [_trusted_windows_exe("nvidia-smi.exe")]
    else:
        candidates = [shutil.which("nvidia-smi")]
    for exe in candidates:
        if not exe:
            continue
        try:
            _run_hidden([exe, "--version"])
            return exe
        except Exception:
            continue
    return None


def cuda_gpu_uuid(properties):
    """Return a stable nvidia-smi selector for a CUDA device, when available."""
    return _normalize_gpu_uuid(getattr(properties, "uuid", None))


def _normalize_gpu_uuid(value):
    value = str(value or "")
    if re.fullmatch(r"(?:GPU-)?[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", value, re.I):
        return "GPU-" + value.lower().removeprefix("gpu-")
    return None


def _trusted_windows_exe(name):
    """Resolve executables for privilege elevation using Windows' system directory."""
    if os.name != "nt":
        return None
    buf = ctypes.create_unicode_buffer(32768)
    length = ctypes.WinDLL("kernel32").GetSystemDirectoryW(buf, len(buf))
    if not length or length >= len(buf):
        return None
    path = os.path.join(buf.value, name)
    return path if os.path.isfile(path) else None


def _run_hidden(cmd):
    """Run subprocess without flashing a console window on Windows."""
    kwargs = {"text": True, "stderr": subprocess.PIPE}
    if os.name == "nt":
        si = subprocess.STARTUPINFO()
        si.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        kwargs["startupinfo"] = si
        kwargs["creationflags"] = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    return subprocess.check_output(cmd, **kwargs)


def _find_gpu_unlock_cli():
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


def _run_cli_json(args, timeout=15):
    """Run gpu-unlock.exe <args> --json hidden and return (returncode, parsed_json_or_none)."""
    cli_exe = _find_gpu_unlock_cli()
    if not cli_exe:
        return None, None
    kwargs = {"capture_output": True, "text": True, "timeout": timeout}
    if os.name == "nt":
        si = subprocess.STARTUPINFO()
        si.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        kwargs["startupinfo"] = si
        kwargs["creationflags"] = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    try:
        proc = subprocess.run([cli_exe, *args, "--json"], **kwargs)
    except Exception:
        return None, None
    out = (proc.stdout or "").strip()
    if not out:
        return proc.returncode, None
    try:
        return proc.returncode, json.loads(out)
    except Exception:
        return proc.returncode, None


def _cli_available():
    """True when the native gpu-unlock.exe can answer a query; otherwise the Python fallback runs."""
    return _find_gpu_unlock_cli() is not None


def _cli_gpu_telemetry(gpu_index):
    """NVML record of one GPU from gpu-unlock.exe, or None when the CLI has no answer."""
    if gpu_index is None or not _cli_available():
        return None
    rc, data = _run_cli_json(["telemetry", "--gpu", str(gpu_index)])
    if rc != 0 or not isinstance(data, dict) or not data.get("nvml_available"):
        return None
    gpus = data.get("gpus") or []
    return gpus[0] if gpus else None


def read_dxe_boot_phase():
    """Read the driver's current-boot UEFI diagnostic variable."""
    if os.name != "nt":
        raise RuntimeError("The boot phase reader requires Windows.")

    class Luid(ctypes.Structure):
        _fields_ = [("low", wintypes.DWORD), ("high", wintypes.LONG)]

    class Privileges(ctypes.Structure):
        _fields_ = [("count", wintypes.DWORD), ("luid", Luid), ("attributes", wintypes.DWORD)]

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    security = ctypes.WinDLL("advapi32", use_last_error=True)
    kernel.GetCurrentProcess.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel.GetFirmwareEnvironmentVariableW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR, ctypes.c_void_p, wintypes.DWORD]
    kernel.GetFirmwareEnvironmentVariableW.restype = wintypes.DWORD
    security.OpenProcessToken.argtypes = [wintypes.HANDLE, wintypes.DWORD, ctypes.POINTER(wintypes.HANDLE)]
    security.LookupPrivilegeValueW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR, ctypes.POINTER(Luid)]
    security.AdjustTokenPrivileges.argtypes = [
        wintypes.HANDLE, wintypes.BOOL, ctypes.POINTER(Privileges),
        wintypes.DWORD, ctypes.POINTER(Privileges), ctypes.POINTER(wintypes.DWORD),
    ]

    token = wintypes.HANDLE()
    if not security.OpenProcessToken(kernel.GetCurrentProcess(), 0x0028, ctypes.byref(token)):
        raise ctypes.WinError(ctypes.get_last_error())
    previous = Privileges()
    previous_size = wintypes.DWORD()
    try:
        privilege = Privileges(count=1, attributes=2)
        if not security.LookupPrivilegeValueW(None, "SeSystemEnvironmentPrivilege", ctypes.byref(privilege.luid)):
            raise ctypes.WinError(ctypes.get_last_error())
        ctypes.set_last_error(0)
        adjusted = security.AdjustTokenPrivileges(
            token, False, ctypes.byref(privilege), ctypes.sizeof(previous),
            ctypes.byref(previous), ctypes.byref(previous_size),
        )
        error = ctypes.get_last_error()
        if not adjusted or error:
            raise ctypes.WinError(error)
        data = ctypes.create_string_buffer(16)
        read = kernel.GetFirmwareEnvironmentVariableW(
            "AdaUnlockBootPhase", "{454a4dea-df8b-4766-8a38-2e12ab24a2d0}", data, ctypes.sizeof(data)
        )
        if not read:
            error = ctypes.get_last_error()
            if error == 203:
                return None
            raise ctypes.WinError(error)
        if read != len(data):
            raise RuntimeError("Unexpected DXE boot phase size.")
        return struct.unpack("<IIQ", data.raw)
    finally:
        if previous_size.value and previous.count:
            security.AdjustTokenPrivileges(token, False, ctypes.byref(previous), 0, None, None)
        kernel.CloseHandle(token)


def get_firmware_mode():
    try:
        ft = ctypes.c_uint()
        if hasattr(ctypes, "windll") and hasattr(ctypes.windll, "kernel32"):
            if ctypes.windll.kernel32.GetFirmwareType(ctypes.byref(ft)):
                if ft.value == 2:
                    return "UEFI (Pure)", True
                elif ft.value == 1:
                    return "Legacy BIOS (CSM Active)", False
    except Exception:
        pass
    if os.path.exists("/sys/firmware/efi"):
        return "UEFI", True
    return "Unknown", None


def get_rebar_info(gpu_index=0):
    g0 = _cli_gpu_telemetry(gpu_index)
    if g0 and g0.get("bar1_total_mib") is not None:
        return g0.get("bar1_total_mib"), g0.get("fb_total_mib"), g0.get("rebar_active")

    exe = find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        return None, None, None
    try:
        out = _run_hidden([exe, "-i", str(gpu_index), "-q", "-d", "MEMORY"])
        m_bar = re.search(r"BAR1 Memory Usage\s*\n\s*Total\s*:\s*(\d+)\s*MiB", out)
        m_fb = re.search(r"FB Memory Usage\s*\n\s*Total\s*:\s*(\d+)\s*MiB", out)
        bar1 = int(m_bar.group(1)) if m_bar else None
        fb = int(m_fb.group(1)) if m_fb else None
        if bar1 is not None:
            is_active = bar1 > 1024 or (fb is not None and bar1 >= fb)
            return bar1, fb, is_active
    except Exception:
        pass
    return None, None, None


def get_pcie_info(gpu_index=0):
    """Query max PCIe link generation and width via native NVML CLI or nvidia-smi."""
    g0 = _cli_gpu_telemetry(gpu_index)
    if g0:
        gen_max = g0.get("pcie_max_gen") if g0.get("pcie_max_gen") is not None else g0.get("pcie_gen")
        width_max = g0.get("pcie_max_width") if g0.get("pcie_max_width") is not None else g0.get("pcie_width")
        if gen_max is not None and width_max is not None:
            return gen_max, width_max, (width_max < 8 or gen_max < 3)

    exe = find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        return None, None, False
    try:
        out = _run_hidden([
            exe, "-i", str(gpu_index),
            "--query-gpu=pcie.link.gen.max,pcie.link.width.max",
            "--format=csv,noheader,nounits",
        ])
        parts = [p.strip() for p in out.strip().splitlines()[0].split(",")]
        if len(parts) >= 2:
            gen_max = int(parts[0])
            width_max = int(parts[1])
            return gen_max, width_max, (width_max < 8 or gen_max < 3)
    except Exception:
        pass
    return None, None, False


def get_nvml_gpu_list():
    """Fallback GPU list via native gpu-unlock.exe telemetry or nvidia-smi."""
    gpus = []
    if _cli_available():
        rc, data = _run_cli_json(["telemetry"])
        if rc == 0 and isinstance(data, dict) and data.get("nvml_available"):
            for g in data.get("gpus") or []:
                fb_mib = g.get("fb_total_mib")
                vram_txt = f"{fb_mib / 1024.0:.1f} GB" if fb_mib else "N/A"
                gpus.append({
                    "index": g.get("index", 0),
                    "smi_id": g.get("uuid"),
                    "name": g.get("name"),
                    "arch": g.get("arch_family") or "NVIDIA",
                    "sm": 0,
                    "vram": vram_txt,
                    "props": None,
                    "torch_ok": False,
                })
            if gpus:
                return gpus

    try:
        exe = find_nvidia_smi()
        if exe:
            out = _run_hidden([exe, "--query-gpu=index,name,memory.total,uuid", "--format=csv,noheader"])
            for line in out.strip().splitlines():
                parts = [p.strip() for p in line.split(",")]
                if len(parts) == 4:
                    gpus.append({
                        "index": int(parts[0]),
                        "smi_id": parts[3],
                        "name": parts[1],
                        "arch": "NVIDIA",
                        "sm": 0,
                        "vram": parts[2],
                        "props": None,
                        "torch_ok": False,
                    })
    except Exception:
        pass
    return gpus


def _parse_float(val):
    try:
        s = str(val).strip()
        if not s or s.upper() in ("N/A", "[N/A]", "NOT SUPPORTED"):
            return None
        return float(s)
    except Exception:
        return None


def get_power_limit_info(gpu_index=0):
    """Query draw, current/default/min/max power limit and compute Eco/Stock/Max markers."""
    result = {
        "draw_w": None,
        "current_w": None,
        "default_w": None,
        "min_w": None,
        "max_w": None,
        "eco_w": None,
        "stock_w": None,
        "adjustable": False,
        "error": None,
    }
    if gpu_index is not None and _cli_available():
        rc, data = _run_cli_json(["power", "info", "--gpu", str(gpu_index)])
        if rc == 0 and isinstance(data, dict) and "power_adjustable" in data:
            result["draw_w"] = data.get("power_draw_w")
            result["current_w"] = data.get("power_limit_w")
            result["default_w"] = data.get("power_default_w")
            result["min_w"] = data.get("power_min_w")
            result["max_w"] = data.get("power_max_w")
            result["eco_w"] = data.get("eco_w")
            result["stock_w"] = data.get("stock_w")
            result["adjustable"] = bool(data.get("power_adjustable"))
            return result

    exe = find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        result["error"] = "nvidia-smi not found"
        return result

    try:
        out = _run_hidden([
            exe, "-i", str(gpu_index),
            "--query-gpu=power.draw,power.limit,power.default_limit,power.min_limit,power.max_limit",
            "--format=csv,noheader,nounits",
        ])
        parts = [p.strip() for p in out.strip().splitlines()[0].split(",")]
        if len(parts) >= 5:
            result["draw_w"] = _parse_float(parts[0])
            result["current_w"] = _parse_float(parts[1])
            result["default_w"] = _parse_float(parts[2])
            result["min_w"] = _parse_float(parts[3])
            result["max_w"] = _parse_float(parts[4])
    except Exception:
        pass

    # Fallback to "-q -d POWER" when CSV fields are unavailable on older drivers.
    if result["current_w"] is None or result["max_w"] is None:
        try:
            q_out = _run_hidden([exe, "-i", str(gpu_index), "-q", "-d", "POWER"])
            patterns = {
                "draw_w": r"(?:Average Power Draw|Power Draw)\s*:\s*([0-9.]+)\s*W",
                "current_w": r"(?:Current Power Limit|Power Limit)\s*:\s*([0-9.]+)\s*W",
                "default_w": r"Default Power Limit\s*:\s*([0-9.]+)\s*W",
                "min_w": r"Min Power Limit\s*:\s*([0-9.]+)\s*W",
                "max_w": r"Max Power Limit\s*:\s*([0-9.]+)\s*W",
            }
            for key, pat in patterns.items():
                if result[key] is None:
                    m = re.search(pat, q_out)
                    if m:
                        result[key] = _parse_float(m.group(1))
        except Exception as e:
            result["error"] = str(e)

    min_w = result["min_w"]
    max_w = result["max_w"]
    def_w = result["default_w"] if result["default_w"] is not None else result["current_w"]
    if min_w is not None and max_w is not None and max_w > min_w:
        result["adjustable"] = True
        base_w = def_w if def_w is not None else (min_w + max_w) / 2.0
        stock_w = max(int(round(min_w)), min(int(round(max_w)), int(round(base_w))))
        eco_w = max(int(round(min_w)), min(int(round(max_w)), int(round(base_w * 0.78))))
        result["stock_w"] = stock_w
        result["eco_w"] = eco_w
    elif def_w is not None:
        result["stock_w"] = int(round(def_w))

    return result


def _is_windows_admin():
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


def _run_elevated_exe(exe_path, params, timeout_ms=20000):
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


def _valid_tuning_args(args):
    if len(args) not in (3, 4) or args[0] != "-i":
        return False
    if not re.fullmatch(r"[0-9]+|GPU-[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", args[1], re.I):
        return False
    if len(args) == 3:
        return args[2] == "-rgc"
    return bool(
        (args[2] == "-pl" and re.fullmatch(r"\d+", args[3]))
        or (args[2] == "-lgc" and re.fullmatch(r"\d+,\d+", args[3]))
    )


def _run_nvidia_smi_batch(cmd_arg_lists, allow_uac=True, action_label="GPU tuning"):
    """Execute validated nvidia-smi invocations directly."""
    exe = find_nvidia_smi()
    if not exe:
        return False, "nvidia-smi not found."
    if not cmd_arg_lists:
        return True, "No changes requested."

    clean_lists = [[str(tok) for tok in args] for args in cmd_arg_lists]
    if not all(_valid_tuning_args(args) for args in clean_lists):
        return False, "Invalid GPU tuning arguments."
    if os.name != "nt" or _is_windows_admin():
        try:
            kwargs = {"capture_output": True, "text": True}
            if os.name == "nt":
                si = subprocess.STARTUPINFO()
                si.dwFlags |= subprocess.STARTF_USESHOWWINDOW
                kwargs["startupinfo"] = si
                kwargs["creationflags"] = getattr(subprocess, "CREATE_NO_WINDOW", 0)
            for args in clean_lists:
                proc = subprocess.run([exe] + args, **kwargs)
                if proc.returncode != 0:
                    detail = (proc.stderr or proc.stdout or f"nvidia-smi exited with code {proc.returncode}").strip()
                    return False, detail
            return True, ""
        except Exception as e:
            return False, str(e)

    if os.name == "nt" and allow_uac:
        exe = _trusted_windows_exe("nvidia-smi.exe")
        if not exe:
            return False, "System NVIDIA SMI executable was not found."
        for args in clean_lists:
            launched, exit_code, cancelled, error = _run_elevated_exe(exe, subprocess.list2cmdline(args))
            if cancelled:
                return False, "Administrator permission (UAC) was cancelled."
            if not launched or exit_code != 0:
                return False, error or f"Elevated {action_label} exited with code {exit_code}."
        return True, ""

    return False, f"Administrator permissions required for {action_label}."


def set_power_limit(gpu_index, watts, allow_uac=True):
    """Clamp watts to [min_w, max_w], apply via nvidia-smi -pl, and read back."""
    info = get_power_limit_info(gpu_index)
    if not info["adjustable"]:
        return False, info, "Power limit adjustment is locked or unavailable on this GPU."

    min_w = int(round(info["min_w"]))
    max_w = int(round(info["max_w"]))
    target_w = max(min_w, min(max_w, int(round(float(watts)))))

    if _cli_available():
        cli_args = ["power", "set-limit", "--gpu", str(gpu_index), "--watts", str(target_w)]
        if allow_uac:
            cli_args.append("--elevate")
        rc, data = _run_cli_json(cli_args, timeout=30)
        if rc == 0 and isinstance(data, dict) and data.get("applied"):
            readback = get_power_limit_info(gpu_index)
            actual_w = readback.get("current_w")
            if actual_w is not None and abs(actual_w - target_w) <= 2.0:
                return True, readback, f"Power limit set to {actual_w:.0f} W (readback verified)."
            return True, readback, data.get("message") or f"Power limit set to {target_w} W."
        if isinstance(data, dict) and data.get("error"):
            err = str(data["error"])
            if "cancelled" in err.lower():
                return False, info, err
            if not allow_uac:
                return False, get_power_limit_info(gpu_index), err

    applied, err_msg = _run_nvidia_smi_batch(
        [["-i", str(gpu_index), "-pl", str(target_w)]],
        allow_uac=allow_uac,
        action_label="power limit adjustment",
    )
    if not applied and "cancelled" in err_msg.lower():
        return False, info, err_msg

    readback = get_power_limit_info(gpu_index)
    actual_w = readback.get("current_w")
    if actual_w is not None and abs(actual_w - target_w) <= 2.0 and applied:
        return True, readback, f"Power limit set to {actual_w:.0f} W (readback verified)."

    detail = err_msg or f"Readback is {actual_w} W instead of {target_w} W (admin permissions may be required)."
    return False, readback, detail


def _parse_supported_graphics_clocks(raw_text):
    """Parse unique sorted Graphics MHz steps from nvidia-smi -q -d SUPPORTED_CLOCKS."""
    vals = []
    seen = set()
    for m in re.finditer(r"^\s*Graphics\s*:\s*(\d+)\s*MHz\s*$", raw_text or "", re.MULTILINE):
        mhz = int(m.group(1))
        if mhz > 0 and mhz not in seen:
            seen.add(mhz)
            vals.append(mhz)
    vals.sort()
    return vals


def snap_clock_mhz(target_mhz, supported_clocks, min_mhz, max_mhz):
    """Clamp target MHz and snap to nearest supported discrete clock step if known."""
    target = max(int(min_mhz), min(int(max_mhz), int(round(float(target_mhz)))))
    if supported_clocks:
        return min(supported_clocks, key=lambda c: (abs(c - target), c))
    step = 15
    return max(int(min_mhz), min(int(max_mhz), int(round(target / float(step))) * step))


def resolve_clock_cap_presets(gpu_name, min_mhz, max_mhz, supported_clocks=None):
    """Compute universal VF-curve Max-Efficiency (78%) and Sweetspot (85%) SM clock caps."""
    low_name = (gpu_name or "").lower()
    is_ada = any(tok in low_name for tok in ("rtx 40", "4090", "4080", "4070", "4060", "4050", "rtx 6000 ada", "rtx 5000 ada", "rtx 4000 ada", "l40"))
    eff_raw = int(round(max_mhz * 0.78))
    sweet_raw = int(round(max_mhz * 0.85))
    if is_ada:
        eff_raw = min(eff_raw, 2300)
        sweet_raw = min(sweet_raw, 2450)

    eff = snap_clock_mhz(eff_raw, supported_clocks, min_mhz, max_mhz)
    sweet = snap_clock_mhz(sweet_raw, supported_clocks, min_mhz, max_mhz)
    if sweet < eff:
        sweet = eff
    return {
        "efficiency_mhz": eff,
        "sweetspot_mhz": sweet,
        "is_ada": is_ada,
    }


def get_clock_cap_info(gpu_index=0, gpu_name=""):
    """Query live SM clock, SW Power Cap state, supported clock range, and saved lock state."""
    info = {
        "name": gpu_name or "",
        "current_sm_mhz": None,
        "max_sm_mhz": None,
        "min_sm_mhz": None,
        "sw_power_cap": None,
        "supported_clocks": [],
        "adjustable": False,
        "efficiency_mhz": None,
        "sweetspot_mhz": None,
        "is_ada": False,
        "lock_enabled": False,
        "locked_min_mhz": None,
        "locked_max_mhz": None,
        "error": None,
    }
    if gpu_index is not None and _cli_available():
        rc, data = _run_cli_json(["power", "info", "--gpu", str(gpu_index)])
        if rc == 0 and isinstance(data, dict) and "clock_adjustable" in data:
            if not info["name"] and data.get("name"):
                info["name"] = data["name"]
            info["current_sm_mhz"] = data.get("sm_clock_mhz")
            info["max_sm_mhz"] = data.get("max_sm_clock_mhz")
            info["min_sm_mhz"] = data.get("min_sm_clock_mhz")
            info["sw_power_cap"] = data.get("sw_power_cap")
            clocks = list(data.get("supported_graphics_clocks_mhz") or [])
            info["supported_clocks"] = clocks
            info["adjustable"] = bool(data.get("clock_adjustable"))
            info["efficiency_mhz"] = data.get("efficiency_mhz")
            info["sweetspot_mhz"] = data.get("sweetspot_mhz")
            info["is_ada"] = bool(data.get("is_ada"))
            if info["adjustable"] and gpu_name and info["min_sm_mhz"] is not None and info["max_sm_mhz"] is not None:
                presets = resolve_clock_cap_presets(
                    info["name"], info["min_sm_mhz"], info["max_sm_mhz"], clocks
                )
                info["efficiency_mhz"] = presets["efficiency_mhz"]
                info["sweetspot_mhz"] = presets["sweetspot_mhz"]
                info["is_ada"] = presets["is_ada"]
            cfg = load_user_config()
            clk_cfg = cfg.get("clock_lock", {})
            if clk_cfg.get("enabled") and str(clk_cfg.get("gpu_index", 0)) == str(gpu_index):
                info["lock_enabled"] = True
                info["locked_min_mhz"] = clk_cfg.get("min_mhz")
                info["locked_max_mhz"] = clk_cfg.get("max_mhz")
            elif data.get("lock_enabled"):
                info["lock_enabled"] = True
                info["locked_min_mhz"] = data.get("locked_min_mhz")
                info["locked_max_mhz"] = data.get("locked_max_mhz")
            return info

    exe = find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        info["error"] = "nvidia-smi not found"
        return info

    try:
        out = _run_hidden([
            exe, "-i", str(gpu_index),
            "--query-gpu=name,clocks.current.sm,clocks.max.sm,clocks_event_reasons.sw_power_cap",
            "--format=csv,noheader,nounits",
        ])
        parts = [p.strip() for p in out.strip().splitlines()[0].split(",")]
        if len(parts) >= 4:
            if not info["name"] and parts[0]:
                info["name"] = parts[0]
            cur_f = _parse_float(parts[1])
            max_f = _parse_float(parts[2])
            if cur_f is not None:
                info["current_sm_mhz"] = int(round(cur_f))
            if max_f is not None:
                info["max_sm_mhz"] = int(round(max_f))
            cap_str = parts[3].strip().lower()
            if cap_str == "active":
                info["sw_power_cap"] = True
            elif cap_str in ("not active", "none"):
                info["sw_power_cap"] = False
    except Exception:
        pass

    try:
        sup_out = _run_hidden([exe, "-i", str(gpu_index), "-q", "-d", "SUPPORTED_CLOCKS"])
        clocks = _parse_supported_graphics_clocks(sup_out)
        if clocks:
            info["supported_clocks"] = clocks
            info["min_sm_mhz"] = clocks[0]
            info["max_sm_mhz"] = clocks[-1]
    except Exception:
        pass

    if info["min_sm_mhz"] is None and info["max_sm_mhz"] is not None and info["max_sm_mhz"] > 400:
        info["min_sm_mhz"] = 210

    if info["min_sm_mhz"] is not None and info["max_sm_mhz"] is not None and info["max_sm_mhz"] > info["min_sm_mhz"]:
        info["adjustable"] = True
        presets = resolve_clock_cap_presets(
            info["name"], info["min_sm_mhz"], info["max_sm_mhz"], info["supported_clocks"]
        )
        info["efficiency_mhz"] = presets["efficiency_mhz"]
        info["sweetspot_mhz"] = presets["sweetspot_mhz"]
        info["is_ada"] = presets["is_ada"]

    cfg = load_user_config()
    clk_cfg = cfg.get("clock_lock", {})
    if clk_cfg.get("enabled") and str(clk_cfg.get("gpu_index", 0)) == str(gpu_index):
        info["lock_enabled"] = True
        info["locked_min_mhz"] = clk_cfg.get("min_mhz")
        info["locked_max_mhz"] = clk_cfg.get("max_mhz")

    return info


def _save_clock_lock_state(gpu_index, enabled, min_mhz=None, max_mhz=None, reapply_on_wake=None):
    cfg = load_user_config()
    clk_cfg = cfg.setdefault("clock_lock", {})
    if str(clk_cfg.get("gpu_index")) != str(gpu_index):
        clk_cfg.clear()
    clk_cfg["gpu_index"] = gpu_index
    clk_cfg["enabled"] = bool(enabled)
    if min_mhz is not None:
        clk_cfg["min_mhz"] = int(min_mhz)
    if max_mhz is not None:
        clk_cfg["max_mhz"] = int(max_mhz)
    if reapply_on_wake is not None:
        clk_cfg["reapply_on_wake"] = bool(reapply_on_wake)
    save_user_config(cfg)


def set_sm_clock_cap(gpu_index, max_mhz, min_mhz=None, allow_uac=True):
    """Lock GPU SM clock ceiling via nvidia-smi -lgc <min>,<max> while keeping low idle clocks."""
    info = get_clock_cap_info(gpu_index)
    if not info["adjustable"]:
        return False, info, "SM clock capping is unavailable on this GPU."

    floor_mhz = int(min_mhz) if min_mhz is not None else int(info["min_sm_mhz"])
    floor_mhz = snap_clock_mhz(floor_mhz, info["supported_clocks"], info["min_sm_mhz"], info["max_sm_mhz"])
    ceil_mhz = snap_clock_mhz(max_mhz, info["supported_clocks"], floor_mhz, info["max_sm_mhz"])

    if _cli_available():
        cli_args = [
            "power", "set-clocks", "--gpu", str(gpu_index),
            "--min", str(floor_mhz), "--max", str(ceil_mhz),
        ]
        if allow_uac:
            cli_args.append("--elevate")
        rc, data = _run_cli_json(cli_args, timeout=30)
        if rc == 0 and isinstance(data, dict) and data.get("applied"):
            _save_clock_lock_state(gpu_index, True, min_mhz=floor_mhz, max_mhz=ceil_mhz)
            readback = get_clock_cap_info(gpu_index)
            return True, readback, f"SM clock cap locked to {floor_mhz}-{ceil_mhz} MHz (-lgc)."
        if isinstance(data, dict) and data.get("error"):
            err = str(data["error"])
            if "cancelled" in err.lower() or not allow_uac:
                return False, get_clock_cap_info(gpu_index), err

    ok, err_msg = _run_nvidia_smi_batch(
        [["-i", str(gpu_index), "-lgc", f"{floor_mhz},{ceil_mhz}"]],
        allow_uac=allow_uac,
        action_label="SM clock cap",
    )
    if ok:
        _save_clock_lock_state(gpu_index, True, min_mhz=floor_mhz, max_mhz=ceil_mhz)
        readback = get_clock_cap_info(gpu_index)
        return True, readback, f"SM clock cap locked to {floor_mhz}-{ceil_mhz} MHz (-lgc)."
    return False, get_clock_cap_info(gpu_index), err_msg


def reset_sm_clock_cap(gpu_index, allow_uac=True):
    """Reset any SM clock lock via nvidia-smi -rgc."""
    if _cli_available():
        cli_args = ["power", "reset-clocks", "--gpu", str(gpu_index)]
        if allow_uac:
            cli_args.append("--elevate")
        rc, data = _run_cli_json(cli_args, timeout=30)
        if rc == 0 and isinstance(data, dict) and data.get("applied"):
            _save_clock_lock_state(gpu_index, False)
            readback = get_clock_cap_info(gpu_index)
            return True, readback, "SM clock lock cleared (-rgc); full dynamic boost active."
        if isinstance(data, dict) and data.get("error"):
            err = str(data["error"])
            if "cancelled" in err.lower() or not allow_uac:
                return False, get_clock_cap_info(gpu_index), err

    ok, err_msg = _run_nvidia_smi_batch(
        [["-i", str(gpu_index), "-rgc"]],
        allow_uac=allow_uac,
        action_label="SM clock reset",
    )
    if ok:
        _save_clock_lock_state(gpu_index, False)
        readback = get_clock_cap_info(gpu_index)
        return True, readback, "SM clock lock cleared (-rgc); full dynamic boost active."
    return False, get_clock_cap_info(gpu_index), err_msg


def apply_efficiency_profile(gpu_index, target_watts=None, clock_max_mhz=None, unlock_clocks=False, allow_uac=True):
    """Apply the supported power and clock controls in order."""
    pl_info = get_power_limit_info(gpu_index)
    clk_info = get_clock_cap_info(gpu_index)
    cmds = []

    final_w = None
    if target_watts is not None and pl_info.get("adjustable"):
        min_w = int(round(pl_info["min_w"]))
        max_w = int(round(pl_info["max_w"]))
        final_w = max(min_w, min(max_w, int(round(float(target_watts)))))
        cmds.append(["-i", str(gpu_index), "-pl", str(final_w)])

    final_min_clk = None
    final_max_clk = None
    if unlock_clocks and clk_info.get("adjustable"):
        cmds.append(["-i", str(gpu_index), "-rgc"])
    elif clock_max_mhz is not None and clk_info.get("adjustable"):
        floor = snap_clock_mhz(
            clk_info["min_sm_mhz"], clk_info["supported_clocks"],
            clk_info["min_sm_mhz"], clk_info["max_sm_mhz"]
        )
        ceil = snap_clock_mhz(
            clock_max_mhz, clk_info["supported_clocks"],
            floor, clk_info["max_sm_mhz"]
        )
        final_min_clk = floor
        final_max_clk = ceil
        cmds.append(["-i", str(gpu_index), "-lgc", f"{floor},{ceil}"])

    if not cmds:
        return False, pl_info, clk_info, "Neither power limit nor SM clock controls are adjustable on this GPU."

    ok, err_msg = _run_nvidia_smi_batch(cmds, allow_uac=allow_uac, action_label="efficiency profile")
    if ok:
        if unlock_clocks:
            _save_clock_lock_state(gpu_index, False)
        elif final_max_clk is not None:
            _save_clock_lock_state(gpu_index, True, min_mhz=final_min_clk, max_mhz=final_max_clk)

    new_pl = get_power_limit_info(gpu_index)
    new_clk = get_clock_cap_info(gpu_index)
    if not ok:
        return False, new_pl, new_clk, err_msg

    parts = []
    if final_w is not None:
        parts.append(f"PL={final_w} W")
    if unlock_clocks:
        parts.append("Clocks=Unlocked (-rgc)")
    elif final_max_clk is not None:
        parts.append(f"SM Cap={final_min_clk}-{final_max_clk} MHz")
    return True, new_pl, new_clk, "Applied " + ", ".join(parts) + "."


def get_config_dir():
    if os.name == "nt":
        base = os.environ.get("LOCALAPPDATA") or os.path.expanduser("~")
    else:
        base = os.environ.get("XDG_CONFIG_HOME") or os.path.join(os.path.expanduser("~"), ".config")
    return os.path.join(base, "UniversalGpuUnlock")


def load_user_config():
    path = os.path.join(get_config_dir(), "config.json")
    try:
        if os.path.exists(path):
            with open(path, "r", encoding="utf-8") as f:
                data = json.load(f)
                if isinstance(data, dict):
                    return data
    except Exception:
        pass
    return {}


def save_user_config(data):
    cfg_dir = get_config_dir()
    os.makedirs(cfg_dir, exist_ok=True)
    path = os.path.join(cfg_dir, "config.json")
    temp_path = None
    try:
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=cfg_dir, delete=False) as f:
            temp_path = f.name
            json.dump(data, f, indent=2)
        os.replace(temp_path, path)
    finally:
        if temp_path and os.path.exists(temp_path):
            os.unlink(temp_path)
    return path


def save_benchmark_baseline(gpu_index, gpu_name, metrics):
    cfg = load_user_config()
    baselines = cfg.setdefault("baselines", {})
    baselines[str(gpu_index)] = {
        "gpu_name": gpu_name,
        "saved_at": time.strftime("%Y-%m-%d %H:%M:%S"),
        "fp16": round(float(metrics.get("fp16", 0.0)), 2),
        "bf16": round(float(metrics.get("bf16", 0.0)), 2),
        "tf32": round(float(metrics.get("tf32", 0.0)), 2),
        "fp32": round(float(metrics.get("fp32", 0.0)), 2),
    }
    save_user_config(cfg)
    return baselines[str(gpu_index)]


def load_benchmark_baseline(gpu_index):
    cfg = load_user_config()
    return cfg.get("baselines", {}).get(str(gpu_index))


def _change_windows_wake_task(xml_content):
    powershell = _trusted_windows_exe(r"WindowsPowerShell\v1.0\powershell.exe")
    if not powershell:
        return False

    script = (
        "$ErrorActionPreference='Stop'; "
        "$scheduler=New-Object -ComObject 'Schedule.Service'; "
        "$scheduler.Connect(); $folder=$scheduler.GetFolder('\\'); "
    )
    if xml_content is not None:
        xml_literal = xml_content.replace("'", "''")
        script += f"$null=$folder.RegisterTask('{WAKE_TASK_NAME}','{xml_literal}',6,$null,$null,3)"
    else:
        script += (
            f"try {{ $folder.DeleteTask('{WAKE_TASK_NAME}',0) }} "
            "catch { if ($_.Exception.GetBaseException().HResult -ne -2147024894) { throw } }"
        )
    encoded = base64.b64encode(script.encode("utf-16le")).decode("ascii")
    args = ["-NoProfile", "-NonInteractive", "-EncodedCommand", encoded]
    if _is_windows_admin():
        return subprocess.run(
            [powershell, *args], capture_output=True, timeout=30,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        ).returncode == 0
    launched, exit_code, _, _ = _run_elevated_exe(powershell, subprocess.list2cmdline(args))
    return launched and exit_code == 0


def configure_wake_reapply_task(enable, repo_root, gpu_index=0, watts=None, clock_max_mhz=None, clock_min_mhz=None, clock_enabled=None):
    """Register a system executable with fixed, UUID-scoped tuning arguments."""
    cfg = load_user_config()
    pl_cfg = cfg.setdefault("power_limit", {})
    clk_cfg = cfg.setdefault("clock_lock", {})
    selector = _normalize_gpu_uuid(gpu_index)
    commands = []
    xml_content = None
    if enable:
        if not selector:
            return False, "Wake tuning needs a verified GPU UUID."
        if str(pl_cfg.get("gpu_index")) == selector and watts is None:
            watts = pl_cfg.get("target_watts")
        if str(clk_cfg.get("gpu_index")) == selector and clock_enabled is None:
            clock_enabled = clk_cfg.get("enabled")
            clock_min_mhz = clk_cfg.get("min_mhz")
            clock_max_mhz = clk_cfg.get("max_mhz")
        if watts is not None:
            commands.append(["-i", selector, "-pl", str(int(round(float(watts))))])
        if clock_enabled and clock_min_mhz is not None and clock_max_mhz is not None:
            commands.append(["-i", selector, "-lgc", f"{int(clock_min_mhz)},{int(clock_max_mhz)}"])
        if not commands or not all(_valid_tuning_args(args) for args in commands):
            return False, "No valid tuning settings are available for this GPU."
        if os.name == "nt":
            exe = _trusted_windows_exe("nvidia-smi.exe")
            if not exe:
                return False, "System NVIDIA SMI executable was not found."
            actions = "".join(
                f"<Exec><Command>{escape(exe)}</Command><Arguments>{escape(subprocess.list2cmdline(args))}</Arguments></Exec>"
                for args in commands
            )
            xml_content = f"""<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<Triggers><EventTrigger><Enabled>true</Enabled>
<Subscription>&lt;QueryList&gt;&lt;Query Id="0" Path="System"&gt;&lt;Select Path="System"&gt;*[System[Provider[@Name='Microsoft-Windows-Power-Troubleshooter'] and (EventID=1)]]&lt;/Select&gt;&lt;/Query&gt;&lt;/QueryList&gt;</Subscription>
</EventTrigger></Triggers>
<Principals><Principal id="Author"><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries></Settings>
<Actions Context="Author">{actions}</Actions></Task>"""

    if os.name == "nt" and not _change_windows_wake_task(xml_content):
        return False, "Windows did not apply the scheduled task change."
    if enable:
        pl_cfg.clear()
        pl_cfg.update(gpu_index=selector, reapply_on_wake=watts is not None, target_watts=watts)
        if str(clk_cfg.get("gpu_index")) != selector:
            clk_cfg.clear()
        clk_cfg.update(gpu_index=selector, enabled=bool(clock_enabled),
                       reapply_on_wake=bool(clock_enabled and clock_min_mhz is not None and clock_max_mhz is not None),
                       min_mhz=clock_min_mhz, max_mhz=clock_max_mhz)
    else:
        pl_cfg["reapply_on_wake"] = False
        clk_cfg["reapply_on_wake"] = False
    save_user_config(cfg)
    return True, "Wake tuning scheduled." if enable else "Wake tuning disabled."


def _read_acpi_table_bytes(table_key):
    """Read raw ACPI table bytes from HKLM\\HARDWARE\\ACPI\\<table_key>."""
    if os.name != "nt":
        return None
    try:
        import winreg
        base = rf"HARDWARE\ACPI\{table_key}"
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, base) as root:
            oem = winreg.EnumKey(root, 0)
            with winreg.OpenKey(root, oem) as k1:
                tbl = winreg.EnumKey(k1, 0)
                with winreg.OpenKey(k1, tbl) as k2:
                    rev = winreg.EnumKey(k2, 0)
                    with winreg.OpenKey(k2, rev) as k3:
                        raw, _ = winreg.QueryValueEx(k3, "00000000")
                        if isinstance(raw, (bytes, bytearray)):
                            return bytes(raw)
    except Exception:
        pass
    return None


def xsdt_contains_shadow_fadt(raw, fw_ctrl):
    """Return True if kernel XSDT/RSDT references Plan C ShadowFADT at fw_ctrl - 0x200."""
    if not raw or fw_ctrl is None or fw_ctrl < 0x00100400 or (fw_ctrl & 0xFFF) != 0x0400 or len(raw) < 40:
        return False
    expected_fadt = fw_ctrl - 0x200
    payload = raw[36:]
    if raw.startswith(b"XSDT"):
        step = 8
    elif raw.startswith(b"RSDT"):
        step = 4
    else:
        return False
    limit = len(payload) - (len(payload) % step)
    for off in range(0, limit, step):
        if int.from_bytes(payload[off:off + step], "little") == expected_fadt:
            return True
    return False


def read_live_acpi_fadt():
    """Read live Windows kernel ACPI FADT table bytes from HKLM\\HARDWARE\\ACPI\\FADT."""
    raw = _read_acpi_table_bytes("FADT")
    if not raw or len(raw) < 116:
        return None
    fw_ctrl = int.from_bytes(raw[36:40], "little")
    chk = raw[9]
    flags = int.from_bytes(raw[112:116], "little")
    xsdt_raw = _read_acpi_table_bytes("RSDT")
    if xsdt_raw is None:
        xsdt_raw = _read_acpi_table_bytes("XSDT")
    shadow_fadt_in_xsdt = xsdt_contains_shadow_fadt(xsdt_raw, fw_ctrl) if xsdt_raw is not None else None
    return {
        "firmware_ctrl": fw_ctrl,
        "checksum": chk,
        "flags": flags,
        "s0ix_fadt": bool(flags & (1 << 21)),
        "length": len(raw),
        "shadow_fadt_in_xsdt": shadow_fadt_in_xsdt,
    }


def get_s3_capabilities():
    """Return kernel ACPI S3 availability and Modern Standby (S0ix) status."""
    s3_supported = None
    s4_supported = None
    s0ix_active = False

    fadt = read_live_acpi_fadt()
    if fadt:
        s0ix_active = fadt["s0ix_fadt"]

    if os.name == "nt":
        try:
            buf = ctypes.create_string_buffer(128)
            if ctypes.windll.powrprof.GetPwrCapabilities(buf):
                raw = buf.raw
                # winnt.h SYSTEM_POWER_CAPABILITIES: SystemS3 at offset 5, SystemS4 at offset 6
                s3_supported = bool(raw[5])
                s4_supported = bool(raw[6])
                if not s3_supported:
                    s0ix_active = True
        except Exception:
            pass
    return {
        "s3_supported": s3_supported,
        "s4_supported": s4_supported,
        "s0ix_active": s0ix_active,
        "fadt": fadt,
    }


def _get_windows_boot_timestamp():
    if os.name != "nt":
        return None
    try:
        uptime_ms = ctypes.windll.kernel32.GetTickCount64()
        return time.time() - (uptime_ms / 1000.0)
    except Exception:
        return None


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
    k32 = ctypes.windll.kernel32
    k32.SetErrorMode.argtypes = [wintypes.UINT]
    k32.SetErrorMode.restype = wintypes.UINT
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
    old_mode = k32.SetErrorMode(0x0001)  # SEM_FAILCRITICALERRORS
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
        try:
            k32.SetErrorMode(old_mode)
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
    """Best-effort sync of EFI\\BOOT\\lang.cfg ('en'/'zh'/'de') across USB & hidden FAT32 boot volumes."""
    raw = str(lang or "en").strip().lower()
    if raw.startswith("zh"):
        code = "zh"
    elif raw.startswith("de"):
        code = "de"
    else:
        code = "en"
    updated = []
    seen = set()
    for root, _label, _hidden in _list_log_search_roots():
        norm_root = os.path.normcase(os.path.normpath(root))
        if norm_root in seen:
            continue
        seen.add(norm_root)
        boot_dir = os.path.join(root, "EFI", "BOOT")
        boot_efi = os.path.join(boot_dir, "BOOTX64.EFI")
        try:
            if not os.path.isfile(boot_efi):
                continue
            cfg_path = os.path.join(boot_dir, "lang.cfg")
            with open(cfg_path, "w", encoding="ascii", newline="\n") as f:
                f.write(code + "\n")
            updated.append(cfg_path)
        except Exception:
            pass
    return updated


def _collect_run_log_candidates():
    candidates = []
    for root, label, is_hidden in _list_log_search_roots():
        for sub in ("GPU-UNLOCK", "AD102-UNLOCK", "GA102-UNLOCK", "RTX3090-UNLOCK"):
            folder = os.path.join(root, sub)
            try:
                if not os.path.isdir(folder):
                    continue
                for fn in os.listdir(folder):
                    up = fn.upper()
                    if up.startswith("RUN") and up.endswith(".TXT"):
                        full = os.path.join(folder, fn)
                        st = os.stat(full)
                        candidates.append({
                            "mtime": st.st_mtime,
                            "path": full,
                            "name": fn,
                            "folder": folder,
                            "volume_label": label,
                            "is_hidden": is_hidden,
                        })
            except Exception:
                continue
    candidates.sort(key=lambda item: (item["mtime"], item["name"]), reverse=True)
    return candidates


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
    dest_dir = get_boot_log_export_dir(repo_dir)
    cli_exe = _find_gpu_unlock_cli()
    if cli_exe:
        rc, data = _run_cli_json(["logs", "export", "--dest", dest_dir, "--max", str(int(max_files))], timeout=20)
        if rc == 0 and isinstance(data, dict) and data.get("ok") and data.get("exported_files"):
            files = data["exported_files"]
            return True, files[0], data.get("message") or f"Exported {len(files)} log(s) to Boot-Logs."
        if allow_uac and not _is_windows_admin():
            params = f'logs export --include-esp --dest "{dest_dir}" --max {int(max_files)} --json'
            launched, exit_code, cancelled, uac_err = _run_elevated_exe(cli_exe, params, timeout_ms=30000)
            if launched and exit_code == 0:
                exported_files = []
                try:
                    for fn in os.listdir(dest_dir):
                        if fn.upper().startswith("RUN") and fn.upper().endswith(".TXT"):
                            full = os.path.join(dest_dir, fn)
                            exported_files.append((os.stat(full).st_mtime, full))
                except Exception:
                    pass
                if exported_files:
                    exported_files.sort(key=lambda x: x[0], reverse=True)
                    latest_path = exported_files[0][1]
                    return True, latest_path, f"Exported {len(exported_files)} log(s) from EFI System Partition to Boot-Logs ({os.path.basename(latest_path)})."
            if not launched and cancelled:
                return False, None, uac_err or "Administrator elevation cancelled."

    candidates = _collect_run_log_candidates()
    if candidates:
        exported = []
        attempt_found = False
        for item in candidates[:max_files]:
            dst = os.path.join(dest_dir, item["name"])
            if os.path.exists(dst):
                try:
                    st_dst = os.stat(dst)
                    st_src = os.stat(item["path"])
                    if st_dst.st_size != st_src.st_size or int(st_dst.st_mtime) != int(st_src.st_mtime):
                        stamp = time.strftime("%Y%m%d_%H%M%S", time.localtime(item["mtime"]))
                        base, ext = os.path.splitext(item["name"])
                        dst = os.path.join(dest_dir, f"{base}_{stamp}{ext}")
                except Exception:
                    pass
            shutil.copy2(item["path"], dst)
            exported.append(dst)
            if os.path.exists(os.path.join(item["folder"], "ATTEMPT.FLG")):
                attempt_found = True

        src_tag = (
            f"hidden partition ({candidates[0]['volume_label'] or 'FAT32'})"
            if candidates[0]["is_hidden"]
            else candidates[0]["folder"]
        )
        msg = f"Exported {len(exported)} log(s) from {src_tag} to Boot-Logs ({os.path.basename(exported[0])})."
        if attempt_found:
            msg += " [ATTEMPT.FLG present]"
        return True, exported[0], msg

    if not allow_uac or os.name != "nt":
        return False, None, "No RUN*.TXT logs found on mounted drives or hidden FAT32 volumes."

    script_candidates = []
    if repo_dir:
        script_candidates.append(os.path.join(repo_dir, "tools", "Export-Boot-Log.ps1"))
    script_candidates.append(os.path.join(os.path.dirname(os.path.abspath(__file__)), "Export-Boot-Log.ps1"))
    ps_script = next((p for p in script_candidates if os.path.exists(p)), None)
    if not ps_script:
        return False, None, "Export-Boot-Log.ps1 not found for protected ESP fallback."

    params = f'-NoProfile -ExecutionPolicy Bypass -File "{ps_script}" -Destination "{dest_dir}" -MaxFiles {int(max_files)} -Quiet -Elevated'
    launched, exit_code, cancelled, uac_err = _run_elevated_exe("powershell.exe", params, timeout_ms=30000)
    if not launched:
        return False, None, uac_err or ("Administrator elevation cancelled." if cancelled else "Failed to launch elevated log exporter.")
    if exit_code != 0:
        return False, None, "No RUN*.TXT logs were found on USB, hidden GPU_UNLOCK, or Windows ESP."

    exported_files = []
    try:
        for fn in os.listdir(dest_dir):
            if fn.upper().startswith("RUN") and fn.upper().endswith(".TXT"):
                full = os.path.join(dest_dir, fn)
                exported_files.append((os.stat(full).st_mtime, full))
    except Exception:
        pass
    if not exported_files:
        return False, None, "Elevated ESP export finished, but no RUN*.TXT file appeared in Boot-Logs."
    exported_files.sort(key=lambda x: x[0], reverse=True)
    latest_path = exported_files[0][1]
    return True, latest_path, f"Exported {len(exported_files)} log(s) from EFI System Partition to Boot-Logs ({os.path.basename(latest_path)})."


def decode_plm_mask(plm_val):
    """Return a concise human-readable PLM decode string (read L0-L3, write L0-L3)."""
    if plm_val is None:
        return None
    if (plm_val & 0xFFFF0000) == 0xBADF0000:
        return "badf-pri (PRI error)"
    rmask = plm_val & 0x0F
    wmask = (plm_val >> 4) & 0x0F
    if plm_val == 0xFFFFFFFF:
        tag = "OPEN (L0-3 write)"
    elif plm_val == 0xFFFFFF8F:
        tag = "STOCK-LOCK (L3-only write)"
    elif plm_val == 0xFFFFFFEF:
        tag = "RELOCK-L0 (Host/L0 locked, L1-3 write)"
    elif plm_val == 0xFFFFFFCF:
        tag = "DEEP-LOCK (L2-3 write only)"
    elif (wmask & 0x01) == 0:
        tag = f"L0-LOCKED (R:0x{rmask:x} W:0x{wmask:x})"
    else:
        tag = f"CUSTOM (R:0x{rmask:x} W:0x{wmask:x})"
    return tag


def find_latest_run_log():
    """Find the most recent RUN*.TXT log across mounted drives & hidden FAT32 volumes and parse S3 markers."""
    if _cli_available():
        rc, data = _run_cli_json(["logs", "scan"])
        if rc == 0 and isinstance(data, dict):
            top = data.get("latest")
            if not top:
                return None
            return {
                "path": top.get("path"),
                "name": top.get("name"),
                "mtime": top.get("mtime_unix"),
                "from_current_boot": bool(top.get("from_current_boot")),
                "is_hidden": bool(top.get("is_hidden")),
                "volume_label": top.get("volume_label") or "",
                "s3_tier1": bool(top.get("s3_tier1")),
                "s3_tier2": bool(top.get("s3_tier2")),
                "unlock_ok": bool(top.get("unlock_ok")),
                "stock_mode": bool(top.get("stock_mode")),
                "shadow_facs": top.get("shadow_facs"),
                "real_facs": top.get("real_facs"),
                "plm_hex": top.get("plm_hex"),
                "plm_summary": top.get("plm_summary"),
                "relock_detected": bool(top.get("relock_detected")),
            }

    boot_ts = _get_windows_boot_timestamp()
    candidates = _collect_run_log_candidates()
    if not candidates:
        return None

    top = candidates[0]
    mtime, full_path, name = top["mtime"], top["path"], top["name"]
    from_current_boot = (boot_ts is None) or (mtime >= boot_ts - 600.0)

    info = {
        "path": full_path,
        "name": name,
        "mtime": mtime,
        "from_current_boot": from_current_boot,
        "is_hidden": top["is_hidden"],
        "volume_label": top["volume_label"],
        "s3_tier1": False,
        "s3_tier2": False,
        "unlock_ok": False,
        "stock_mode": False,
        "shadow_facs": None,
        "real_facs": None,
        "plm_hex": None,
        "plm_summary": None,
        "relock_detected": False,
    }
    try:
        with open(full_path, "r", encoding="utf-8", errors="ignore") as f:
            txt = f.read()
        info["s3_tier1"] = "Registered via UEFI Boot Script Protocol" in txt
        info["s3_tier2"] = (
            "Universal ACPI FACS Trampoline armed successfully" in txt
            or "GuAcpiRefreshShadowChain" in txt
            or "ShadowFACS=" in txt
        )
        info["unlock_ok"] = (
            "100% UNLOCKED" in txt
            or "Fully Unlocked" in txt
            or "TRANSACTION OK" in txt
            or "post-FLR SEC2 reset released" in txt
        )
        info["stock_mode"] = "Stock Windows" in txt or "skipping unlock" in txt.lower()
        m_sf = re.search(r"ShadowFACS=(0x[0-9a-fA-F]+)", txt)
        if m_sf:
            info["shadow_facs"] = int(m_sf.group(1), 16)
        m_rf = re.search(r"RealFACS=(0x[0-9a-fA-F]+)", txt)
        if m_rf:
            info["real_facs"] = int(m_rf.group(1), 16)
        plm_matches = re.findall(r"\b(?:PLM|plm)=(0x[0-9a-fA-F]+)\b", txt)
        if plm_matches:
            plm_val = int(plm_matches[-1], 16)
            info["plm_hex"] = f"0x{plm_val:08x}"
            info["plm_summary"] = decode_plm_mask(plm_val)
            info["relock_detected"] = plm_val in (0xFFFFFFEF, 0xFFFFFF8F, 0xFFFFFFCF)
    except Exception:
        pass
    return info


def get_s3_armed_status():
    """Determine live ACPI S3 capability and whether S3 Persistence is currently armed."""
    if _cli_available():
        rc, data = _run_cli_json(["logs", "scan"])
        if rc == 0 and isinstance(data, dict) and isinstance(data.get("s3_status"), dict):
            s3 = data["s3_status"]
            if "code" in s3 and "label" in s3 and "detail" in s3:
                return s3

    caps = get_s3_capabilities()
    fadt = caps.get("fadt")
    fw_ctrl = fadt["firmware_ctrl"] if fadt else None
    log = find_latest_run_log()

    cfg = load_user_config()
    known_real_facs = cfg.get("acpi", {}).get("real_facs")
    if log and log.get("real_facs") and known_real_facs != log["real_facs"]:
        cfg.setdefault("acpi", {})["real_facs"] = log["real_facs"]
        save_user_config(cfg)
        known_real_facs = log["real_facs"]

    if caps["s0ix_active"] or caps["s3_supported"] is False:
        return {
            "code": "S0IX_WARN",
            "label": "S3 WARN (Modern Standby S0ix)",
            "detail": "BIOS/Windows uses Modern Standby (S0ix); switch BIOS to classic ACPI S3 for [P].",
            "s3_supported": caps["s3_supported"],
            "s0ix_active": True,
            "firmware_ctrl": fw_ctrl,
            "shadow_facs": log.get("shadow_facs") if log else None,
            "log_name": log.get("name") if log else None,
        }

    # Positive live confirmation from current boot log + kernel FADT check
    if log and log["from_current_boot"]:
        if log["s3_tier2"]:
            sf = log.get("shadow_facs")
            if fw_ctrl is not None and sf is not None and fw_ctrl == sf:
                return {
                    "code": "ARMED",
                    "label": "S3 ARMED (ShadowFACS Active)",
                    "detail": f"Tier 2 ShadowFACS 0x{fw_ctrl:08X} active in kernel FADT ({log['name']}).",
                    "s3_supported": caps["s3_supported"],
                    "s0ix_active": False,
                    "firmware_ctrl": fw_ctrl,
                    "shadow_facs": sf,
                    "log_name": log["name"],
                }
            if fw_ctrl is not None and known_real_facs is not None and fw_ctrl == known_real_facs:
                return {
                    "code": "NOT_ARMED",
                    "label": "S3 NOT ARMED (RealFACS)",
                    "detail": f"Kernel FADT points to RealFACS 0x{fw_ctrl:08X}. Boot [P] or [I] via UEFI.",
                    "s3_supported": caps["s3_supported"],
                    "s0ix_active": False,
                    "firmware_ctrl": fw_ctrl,
                    "shadow_facs": sf,
                    "log_name": log["name"],
                }
            return {
                "code": "ARMED",
                "label": "S3 ARMED (Plan C Logged)",
                "detail": f"S3 Trampoline armed in {log['name']} (FADT FirmwareCtrl=0x{fw_ctrl:08X})." if fw_ctrl else f"S3 Trampoline armed in {log['name']}.",
                "s3_supported": caps["s3_supported"],
                "s0ix_active": False,
                "firmware_ctrl": fw_ctrl,
                "shadow_facs": sf,
                "log_name": log["name"],
            }
        if log["s3_tier1"]:
            return {
                "code": "ARMED",
                "label": "S3 ARMED (Boot-Script Tier 1)",
                "detail": f"UEFI Boot-Script Dispatch armed in {log['name']}.",
                "s3_supported": caps["s3_supported"],
                "s0ix_active": False,
                "firmware_ctrl": fw_ctrl,
                "shadow_facs": None,
                "log_name": log["name"],
            }
        if log["unlock_ok"] or log["stock_mode"]:
            return {
                "code": "NOT_ARMED",
                "label": "COLD-BOOT ONLY ([U] / Stock)",
                "detail": f"Current session ({log['name']}) booted without S3 persistence.",
                "s3_supported": caps["s3_supported"],
                "s0ix_active": False,
                "firmware_ctrl": fw_ctrl,
                "shadow_facs": None,
                "log_name": log["name"],
            }

    # Hidden partition / USB unplugged fallback using XSDT ShadowFADT or ShadowFACS page signature
    if fw_ctrl is not None and known_real_facs is not None and fw_ctrl != known_real_facs:
        xsdt_confirmed = fadt.get("shadow_fadt_in_xsdt") if fadt else None
        page_pattern_ok = fw_ctrl >= 0x00100400 and (fw_ctrl & 0xFFF) == 0x0400
        stale_log_matches = True if (not log or log["from_current_boot"]) else (log.get("shadow_facs") == fw_ctrl)
        if xsdt_confirmed is True or (xsdt_confirmed is None and page_pattern_ok and stale_log_matches):
            return {
                "code": "ARMED",
                "label": "S3 ARMED (ShadowFACS in FADT)",
                "detail": f"Kernel FADT FirmwareCtrl=0x{fw_ctrl:08X} differs from RealFACS 0x{known_real_facs:08X}.",
                "s3_supported": caps["s3_supported"],
                "s0ix_active": False,
                "firmware_ctrl": fw_ctrl,
                "shadow_facs": fw_ctrl,
                "log_name": None,
            }

    stale_log = log if (log and not log["from_current_boot"]) else None
    if fw_ctrl is not None and stale_log is not None:
        detail = f"ACPI S3 supported (FADT FirmwareCtrl=0x{fw_ctrl:08X}); latest log ({stale_log['name']}) is from an earlier boot."
    elif fw_ctrl is not None:
        detail = f"ACPI S3 supported (FADT FirmwareCtrl=0x{fw_ctrl:08X}); current-boot RUN*.TXT not mounted."
    elif stale_log is not None:
        detail = f"ACPI S3 supported; latest log ({stale_log['name']}) is from an earlier boot."
    else:
        detail = "ACPI S3 supported; current-boot RUN*.TXT not mounted."

    return {
        "code": "UNVERIFIED",
        "label": "S3 READY (Log Not Mounted)",
        "detail": detail,
        "s3_supported": caps["s3_supported"],
        "s0ix_active": False,
        "firmware_ctrl": fw_ctrl,
        "shadow_facs": None,
        "log_name": None,
    }


CARD_PROFILES = {
    # Laptop variants MUST appear before desktop substrings ("4090 laptop" before "4090", etc.).
    "4090 laptop": {"min_unlocked": 140.0, "threshold": 120.0, "stock_typical": 90.0},
    "4080 laptop": {"min_unlocked": 100.0, "threshold": 82.0, "stock_typical": 60.0},
    "4070 laptop": {"min_unlocked": 56.0, "threshold": 46.0, "stock_typical": 33.0},
    "4060 laptop": {"min_unlocked": 42.0, "threshold": 32.0, "stock_typical": 24.0},
    "4060 mobile": {"min_unlocked": 42.0, "threshold": 32.0, "stock_typical": 24.0},
    "4050 laptop": {"min_unlocked": 32.0, "threshold": 24.0, "stock_typical": 17.0},
    "4050 mobile": {"min_unlocked": 32.0, "threshold": 24.0, "stock_typical": 17.0},
    "4050 max-q": {"min_unlocked": 28.0, "threshold": 22.0, "stock_typical": 15.0},
    "4090": {"min_unlocked": 200.0, "threshold": 175.0, "stock_typical": 135.0},
    "4080": {"min_unlocked": 115.0, "threshold": 98.0, "stock_typical": 80.0},
    "4070 ti super": {"min_unlocked": 100.0, "threshold": 88.0, "stock_typical": 70.0},
    "4070 ti": {"min_unlocked": 95.0, "threshold": 82.0, "stock_typical": 64.0},
    "4070 super": {"min_unlocked": 88.0, "threshold": 76.0, "stock_typical": 60.0},
    "4070": {"min_unlocked": 78.0, "threshold": 68.0, "stock_typical": 52.0},
    "4060 ti": {"min_unlocked": 55.0, "threshold": 48.0, "stock_typical": 36.0},
    "4060": {"min_unlocked": 40.0, "threshold": 34.0, "stock_typical": 26.0},
    "3080 ti laptop": {"min_unlocked": 86.0, "threshold": 72.0, "stock_typical": 48.0},
    "3080 ti mobile": {"min_unlocked": 86.0, "threshold": 72.0, "stock_typical": 48.0},
    "3080 ti max-q": {"min_unlocked": 76.0, "threshold": 64.0, "stock_typical": 44.0},
    "3080 16gb laptop": {"min_unlocked": 76.0, "threshold": 64.0, "stock_typical": 44.0},
    "3080 8gb laptop": {"min_unlocked": 76.0, "threshold": 64.0, "stock_typical": 44.0},
    "3080 laptop": {"min_unlocked": 76.0, "threshold": 64.0, "stock_typical": 44.0},
    "3080 mobile": {"min_unlocked": 76.0, "threshold": 64.0, "stock_typical": 44.0},
    "3080 max-q": {"min_unlocked": 76.0, "threshold": 64.0, "stock_typical": 44.0},
    "3070 laptop": {"min_unlocked": 56.0, "threshold": 46.0, "stock_typical": 33.0},
    "3060 laptop": {"min_unlocked": 38.0, "threshold": 30.0, "stock_typical": 22.0},
    "3050 ti laptop": {"min_unlocked": 27.0, "threshold": 22.0, "stock_typical": 15.0},
    "3050 ti mobile": {"min_unlocked": 27.0, "threshold": 22.0, "stock_typical": 15.0},
    "3050 ti max-q": {"min_unlocked": 24.0, "threshold": 19.0, "stock_typical": 13.5},
    "3050 6gb laptop": {"min_unlocked": 24.0, "threshold": 20.0, "stock_typical": 13.5},
    "3050 4gb laptop": {"min_unlocked": 22.0, "threshold": 18.0, "stock_typical": 12.5},
    "3050 laptop": {"min_unlocked": 22.0, "threshold": 18.0, "stock_typical": 12.5},
    "3050 mobile": {"min_unlocked": 22.0, "threshold": 18.0, "stock_typical": 12.5},
    "3090 ti": {"min_unlocked": 125.0, "threshold": 105.0, "stock_typical": 78.0},
    "3090": {"min_unlocked": 115.0, "threshold": 95.0, "stock_typical": 72.0},
    "3080 ti": {"min_unlocked": 110.0, "threshold": 92.0, "stock_typical": 70.0},
    "3080": {"min_unlocked": 95.0, "threshold": 80.0, "stock_typical": 62.0},
    "3070 ti": {"min_unlocked": 75.0, "threshold": 62.0, "stock_typical": 48.0},
    "3070": {"min_unlocked": 65.0, "threshold": 54.0, "stock_typical": 40.0},
    "3060 ti": {"min_unlocked": 55.0, "threshold": 46.0, "stock_typical": 34.0},
    "3060": {"min_unlocked": 40.0, "threshold": 32.0, "stock_typical": 24.0},
    "3050": {"min_unlocked": 28.0, "threshold": 22.0, "stock_typical": 15.0},
    # On GA107 RTX 2050 Laptop (4 GB / 64-bit), stock [S] already shows FMLA32/FMLA16 ~1.01x,
    # so BF16 >= threshold separates stock (~15.44 BF16) from unlocked (~26.65 BF16).
    "2050 max-q": {"min_unlocked": 21.0, "threshold": 17.0, "stock_typical": 13.5, "bf16_verdict_required": True},
    "2050 laptop": {"min_unlocked": 22.0, "threshold": 17.0, "stock_typical": 13.0, "bf16_verdict_required": True},
    "2050 mobile": {"min_unlocked": 22.0, "threshold": 17.0, "stock_typical": 13.0, "bf16_verdict_required": True},
    "2050": {"min_unlocked": 22.0, "threshold": 17.0, "stock_typical": 13.0, "bf16_verdict_required": True},
    # Turing Architecture (sm_75): 2nd-gen Tensor Cores.
    # threshold = stock/FP32-accum floor (512 ops/SM/cycle); full_threshold = FMLA16/GSP target above stock.
    "titan rtx": {"min_unlocked": 95.0, "threshold": 45.0, "full_threshold": 78.0, "stock_typical": 55.0},
    "2080 ti": {"min_unlocked": 85.0, "threshold": 40.0, "full_threshold": 72.0, "stock_typical": 50.0},
    "2080 super": {"min_unlocked": 65.0, "threshold": 31.0, "full_threshold": 52.0, "stock_typical": 36.0},
    "2080": {"min_unlocked": 60.0, "threshold": 28.0, "full_threshold": 46.0, "stock_typical": 32.0},
    # Mobile Turing variants must appear before desktop substrings.
    "2070 super mobile": {"min_unlocked": 42.0, "threshold": 20.0, "full_threshold": 34.0, "stock_typical": 22.0},
    "2070 super laptop": {"min_unlocked": 42.0, "threshold": 20.0, "full_threshold": 34.0, "stock_typical": 22.0},
    "2070 super with max-q": {"min_unlocked": 36.0, "threshold": 18.0, "full_threshold": 31.0, "stock_typical": 20.0},
    "2070 super max-q": {"min_unlocked": 36.0, "threshold": 18.0, "full_threshold": 31.0, "stock_typical": 20.0},
    "2070 super": {"min_unlocked": 52.0, "threshold": 25.0, "full_threshold": 40.0, "stock_typical": 28.0},
    "2070": {"min_unlocked": 45.0, "threshold": 21.0, "full_threshold": 35.0, "stock_typical": 24.0},
    "2060 super": {"min_unlocked": 42.0, "threshold": 20.0, "full_threshold": 34.0, "stock_typical": 22.0},
    "2060 mobile": {"min_unlocked": 28.0, "threshold": 16.0, "full_threshold": 26.0, "stock_typical": 18.0},
    "2060 laptop": {"min_unlocked": 28.0, "threshold": 16.0, "full_threshold": 26.0, "stock_typical": 18.0},
    "2060 with max-q": {"min_unlocked": 25.0, "threshold": 14.5, "full_threshold": 24.0, "stock_typical": 16.0},
    "2060 max-q": {"min_unlocked": 25.0, "threshold": 14.5, "full_threshold": 24.0, "stock_typical": 16.0},
    "2060": {"min_unlocked": 35.0, "threshold": 18.0, "full_threshold": 32.0, "stock_typical": 20.0},
    "cmp 50hx": {"min_unlocked": 60.0, "threshold": 30.0, "full_threshold": 46.0, "stock_typical": 32.0},
    "cmp 40hx": {"min_unlocked": 50.0, "threshold": 22.0, "full_threshold": 42.0, "stock_typical": 22.0},
}


def get_turing_gsp_enabled():
    """Return True if EnableGpuFirmware == 1 on any NVIDIA Windows display key, False if unset/0, else None."""
    if os.name != "nt":
        return None
    try:
        import winreg
    except ImportError:
        return None
    base_key = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}"
    saw_nvidia = False
    try:
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, base_key) as root_key:
            idx = 0
            while True:
                try:
                    sub_name = winreg.EnumKey(root_key, idx)
                    idx += 1
                except OSError:
                    break
                if not sub_name.isdigit():
                    continue
                try:
                    with winreg.OpenKey(root_key, sub_name) as sub:
                        desc, _ = winreg.QueryValueEx(sub, "DriverDesc")
                        if "nvidia" not in str(desc).lower():
                            continue
                        saw_nvidia = True
                        try:
                            val, _ = winreg.QueryValueEx(sub, "EnableGpuFirmware")
                            if int(val) == 1:
                                return True
                        except OSError:
                            continue
                except OSError:
                    continue
    except OSError:
        return None
    return False if saw_nvidia else None


class _SYSTEM_POWER_STATUS(ctypes.Structure):
    _fields_ = [
        ("ACLineStatus", ctypes.c_ubyte),
        ("BatteryFlag", ctypes.c_ubyte),
        ("BatteryLifePercent", ctypes.c_ubyte),
        ("SystemStatusFlag", ctypes.c_ubyte),
        ("BatteryLifeTime", wintypes.DWORD),
        ("BatteryFullLifeTime", wintypes.DWORD),
    ]


def parse_system_power_status(ac_line_status, battery_flag, battery_life_percent, system_status_flag=0):
    """Decode Win32 SYSTEM_POWER_STATUS bytes into AC/battery metadata."""
    if ac_line_status == 0:
        ac_online = False
    elif ac_line_status == 1:
        ac_online = True
    else:
        ac_online = None
    no_battery = bool(battery_flag & 128)
    if no_battery or battery_life_percent == 255:
        battery_percent = None
    else:
        battery_percent = min(100, max(0, int(battery_life_percent)))
    battery_saver = None if (ac_line_status == 255 and no_battery) else bool(system_status_flag & 1)
    return {
        "ac_online": ac_online,
        "battery_percent": battery_percent,
        "battery_saver": battery_saver,
    }


def get_system_power_source():
    """Query Windows AC vs battery state via Win32 GetSystemPowerStatus."""
    if os.name != "nt":
        return {"ac_online": None, "battery_percent": None, "battery_saver": None}
    try:
        st = _SYSTEM_POWER_STATUS()
        if ctypes.windll.kernel32.GetSystemPowerStatus(ctypes.byref(st)):
            return parse_system_power_status(
                st.ACLineStatus,
                st.BatteryFlag,
                st.BatteryLifePercent,
                st.SystemStatusFlag,
            )
    except Exception:
        pass
    return {"ac_online": None, "battery_percent": None, "battery_saver": None}


def get_total_sleep_ms():
    """Milliseconds this boot has spent in sleep or hibernation, or None.

    GetTickCount64 counts sleep, QueryUnbiasedInterruptTime does not. The value grows
    only when the PC slept, so the Dashboard can poll it to detect a wake without
    starting a process or reading the event log."""
    if os.name != "nt":
        return None
    try:
        kernel = ctypes.WinDLL("kernel32")
        kernel.GetTickCount64.restype = ctypes.c_ulonglong
        kernel.QueryUnbiasedInterruptTime.argtypes = [ctypes.POINTER(ctypes.c_ulonglong)]
        kernel.QueryUnbiasedInterruptTime.restype = wintypes.BOOL
        awake_100ns = ctypes.c_ulonglong()
        if not kernel.QueryUnbiasedInterruptTime(ctypes.byref(awake_100ns)):
            return None
        return max(0, int(kernel.GetTickCount64()) - awake_100ns.value // 10000)
    except Exception:
        return None


def get_preflight():
    """Parsed `gpu-unlock.exe preflight --json`, or None. Takes about half a second.

    Pass the result to get_idle_guard_status() and get_last_wake_time() when both are
    needed, so preflight runs only once."""
    if not _cli_available():
        return None
    rc, data = _run_cli_json(["preflight"], timeout=20)
    return data if rc in (0, 1) and isinstance(data, dict) else None


def guard_drains_battery(status):
    """True when an active Idle Guard keeps a laptop's dGPU powered while on battery."""
    return bool(status.get("active") and status.get("mobile_platform") and status.get("ac_online") is False)


def get_idle_guard_status(preflight=None):
    """Return dict with idle guard state, mobile_platform, root_port_d3cold_protected, and AC/battery status."""
    pwr = get_system_power_source()
    res = {
        "active": False,
        "mobile_platform": False,
        "root_port_d3cold_protected": None,
        "root_port_count": 0,
        "ac_online": pwr.get("ac_online"),
        "battery_percent": pwr.get("battery_percent"),
        "battery_drain_warning": False,
    }
    if os.name == "nt":
        _fill_idle_guard_state(res, preflight)
    res["battery_drain_warning"] = guard_drains_battery(res)
    return res


def _fill_idle_guard_state(res, preflight):
    """Guard state from the best source: preflight, else `tweak idle-guard status`, else the registry."""
    data = preflight if preflight is not None else get_preflight()
    if data and "idle_guard_active" in data:
        res["active"] = bool(data.get("idle_guard_active"))
        res["mobile_platform"] = bool(data.get("mobile_platform"))
        res["root_port_d3cold_protected"] = data.get("root_port_d3cold_protected")
        for key in ("ac_online", "battery_percent"):
            if key in data:
                res[key] = data[key]
        return
    if _cli_available():
        rc, data = _run_cli_json(["tweak", "idle-guard", "status"])
        if rc == 0 and isinstance(data, dict) and data.get("active") is not None:
            res["active"] = bool(data["active"])
            affected = [str(x) for x in (data.get("affected") or [])]
            rp_lines = [line for line in affected if line.startswith("RootPort ")]
            res["root_port_count"] = len(rp_lines)
            # gpu-unlock.exe (v2.3.0+) names the "RootPort D3cold guard" in the status
            # message on every mobile platform, active or not; desktops never get it.
            if rp_lines and "RootPort D3cold guard" in str(data.get("message") or ""):
                res["mobile_platform"] = True
                res["root_port_d3cold_protected"] = all("[D3cold guard active]" in line for line in rp_lines)
            return
    res["active"] = get_idle_guard_active()


def get_idle_guard_active():
    """Return True if RMDisableRtd3 == 1 on any NVIDIA Windows display key."""
    if os.name != "nt":
        return False
    if _cli_available():
        rc, data = _run_cli_json(["tweak", "idle-guard", "status"])
        if rc == 0 and isinstance(data, dict) and data.get("active") is not None:
            return bool(data["active"])
    try:
        import winreg
        base_key = r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}"
        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, base_key) as root:
            for i in range(32):
                try:
                    sub = winreg.EnumKey(root, i)
                except OSError:
                    break
                if not sub.isdigit():
                    continue
                try:
                    with winreg.OpenKey(root, sub) as k:
                        desc, _ = winreg.QueryValueEx(k, "DriverDesc")
                        if "NVIDIA" in str(desc).upper():
                            val, _ = winreg.QueryValueEx(k, "RMDisableRtd3")
                            if int(val) == 1:
                                return True
                except OSError:
                    continue
    except Exception:
        pass
    return False


def set_idle_guard(enable, allow_uac=True):
    """Toggle Idle Relock Guard (ASPM AC off + RMDisableRtd3=1 + mobile Root-Port D3cold guard) via gpu-unlock.exe."""
    if os.name != "nt":
        return False, "Idle Relock Guard requires Windows."
    cli_exe = _find_gpu_unlock_cli()
    if not cli_exe:
        return False, "gpu-unlock.exe CLI was not found."
    action = "enable" if enable else "disable"
    if _is_windows_admin():
        rc, data = _run_cli_json(["tweak", "idle-guard", action], timeout=30)
        if rc == 0 and isinstance(data, dict) and data.get("ok"):
            return True, data.get("message") or f"Idle guard {action}d."
        err = (data or {}).get("error") if isinstance(data, dict) else None
        return False, err or f"Failed to {action} idle guard."
    if not allow_uac:
        return False, "Administrator permissions required for Idle Relock Guard."
    launched, exit_code, cancelled, uac_err = _run_elevated_exe(
        cli_exe, f"tweak idle-guard {action} --json", timeout_ms=30000
    )
    if launched and exit_code == 0:
        return True, "Idle Relock Guard updated."
    if cancelled:
        return False, uac_err or "Administrator permission (UAC) was cancelled."
    return False, uac_err or f"Elevated idle-guard {action} exited with code {exit_code}."


def get_last_wake_time(preflight=None):
    """Time of the last wake from sleep or hibernation, or None.

    This only says that Windows woke up at some point. It does not show that the
    GPU unlock survived the sleep."""
    if os.name != "nt":
        return None
    data = preflight if preflight is not None else get_preflight()
    if data and "last_wake_time" in data:
        return data.get("last_wake_time")
    try:
        cmd = [
            "powershell", "-NoProfile", "-Command",
            "(Get-WinEvent -FilterHashtable @{LogName='System'; ProviderName='Microsoft-Windows-Power-Troubleshooter'} -MaxEvents 1 -ErrorAction SilentlyContinue | Select-Object -ExpandProperty TimeCreated).ToString('yyyy-MM-dd HH:mm:ss')"
        ]
        res = _run_hidden(cmd).strip()
        return res or None
    except Exception:
        return None


def get_gpu_utilization(gpu_index=0, threshold=EXTERNAL_LOAD_THRESHOLD):
    """Query pre-benchmark GPU/memory utilization via native NVML CLI or nvidia-smi."""
    result = {"gpu_util": None, "mem_util": None, "under_load": False}
    g0 = _cli_gpu_telemetry(gpu_index)
    if g0:
        u_gpu = g0.get("utilization_gpu_pct")
        u_mem = g0.get("utilization_mem_pct")
        if u_gpu is not None:
            result["gpu_util"] = float(u_gpu)
            result["under_load"] = result["gpu_util"] > float(threshold)
        if u_mem is not None:
            result["mem_util"] = float(u_mem)
        return result

    exe = find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        return result

    try:
        out = _run_hidden([
            exe, "-i", str(gpu_index),
            "--query-gpu=utilization.gpu,utilization.memory",
            "--format=csv,noheader,nounits",
        ])
        parts = [p.strip() for p in out.strip().splitlines()[0].split(",")]
        if len(parts) >= 1:
            result["gpu_util"] = _parse_float(parts[0])
        if len(parts) >= 2:
            result["mem_util"] = _parse_float(parts[1])
    except Exception:
        pass

    if result["gpu_util"] is None:
        try:
            q_out = _run_hidden([exe, "-i", str(gpu_index), "-q", "-d", "UTILIZATION"])
            m_gpu = re.search(r"Gpu\s*:\s*([0-9.]+)\s*%", q_out)
            m_mem = re.search(r"Memory\s*:\s*([0-9.]+)\s*%", q_out)
            if m_gpu:
                result["gpu_util"] = _parse_float(m_gpu.group(1))
            if m_mem:
                result["mem_util"] = _parse_float(m_mem.group(1))
        except Exception:
            pass

    if result["gpu_util"] is not None:
        result["under_load"] = result["gpu_util"] > float(threshold)
    return result


def resolve_card_profile(gpu_name, major, minor, sm_count):
    """Return expected unlocked/stock TFLOPS thresholds for a CUDA GPU."""
    gpu_lower = str(gpu_name).lower()
    for key, prof in CARD_PROFILES.items():
        if key in gpu_lower:
            return dict(prof)

    if major == 8 and minor == 9:
        threshold = sm_count * 1.35
    elif major == 8 and minor in (0, 6):
        threshold = sm_count * 1.15
    elif major == 7 and minor == 5:
        threshold = sm_count * 0.65
        return {
            "min_unlocked": threshold * 1.85,
            "threshold": threshold,
            "full_threshold": threshold * 1.6,
            "stock_typical": threshold * 0.70,
        }
    else:
        threshold = sm_count * 1.0
    return {
        "min_unlocked": threshold * 1.15,
        "threshold": threshold,
        "stock_typical": threshold * 0.70,
    }


def is_gtx16_no_tensor(gpu_name):
    """Return True for Turing TU116/TU117 GTX 16-series cards (no Tensor Cores)."""
    low = str(gpu_name or "").lower()
    return bool(re.search(r"\bgtx\s*16\d{2}\b|\b16(?:30|50|60)\b", low))


def benchmark_gemm(torch_mod, device, dtype, size=4096, warmup=5, runs=25):
    """Run synchronized square CUDA GEMM on the target device stream and return (avg_ms, tflops)."""
    if hasattr(torch_mod.backends, "cudnn") and hasattr(torch_mod.backends.cudnn, "benchmark"):
        torch_mod.backends.cudnn.benchmark = True
    flops = 2.0 * (size ** 3)
    cuda_mod = getattr(torch_mod, "cuda", None)
    dev_ctx = cuda_mod.device(device) if (cuda_mod and hasattr(cuda_mod, "device")) else nullcontext()
    with dev_ctx:
        a = torch_mod.randn((size, size), dtype=dtype, device=device)
        b = torch_mod.randn((size, size), dtype=dtype, device=device)

        for _ in range(warmup):
            c = torch_mod.matmul(a, b)
        if cuda_mod and hasattr(cuda_mod, "synchronize"):
            cuda_mod.synchronize(device)

        stream = (
            cuda_mod.current_stream(device)
            if (cuda_mod and hasattr(cuda_mod, "current_stream"))
            else None
        )
        start_ev = cuda_mod.Event(enable_timing=True)
        end_ev = cuda_mod.Event(enable_timing=True)
        if stream is not None:
            start_ev.record(stream)
        else:
            start_ev.record()
        for _ in range(runs):
            c = torch_mod.matmul(a, b)
        if stream is not None:
            end_ev.record(stream)
        else:
            end_ev.record()
        if cuda_mod and hasattr(cuda_mod, "synchronize"):
            cuda_mod.synchronize(device)

        avg_ms = start_ev.elapsed_time(end_ev) / runs
        tflops = (flops / (avg_ms * 1e-3)) / 1e12 if avg_ms > 0 else 0.0
        del a, b, c
        return avg_ms, tflops


def measure_fmla_ratio(torch_mod, device, size=4096, tflops_fmla16=None):
    """Compare FP16 FMLA16 (reduced=True) vs FMLA32 (reduced=False) and restore setting."""
    matmul = getattr(getattr(torch_mod.backends, "cuda", None), "matmul", None)
    if matmul is None or not hasattr(matmul, "allow_fp16_reduced_precision_reduction"):
        return {
            "supported": False,
            "fmla16_tflops": tflops_fmla16,
            "fmla32_tflops": None,
            "fmla32_ms": None,
            "ratio": None,
        }

    orig_val = matmul.allow_fp16_reduced_precision_reduction
    try:
        if tflops_fmla16 is None:
            matmul.allow_fp16_reduced_precision_reduction = True
            _, tflops_fmla16 = benchmark_gemm(torch_mod, device, torch_mod.float16, size=size, warmup=6, runs=20)

        matmul.allow_fp16_reduced_precision_reduction = False
        ms_fmla32, tflops_fmla32 = benchmark_gemm(torch_mod, device, torch_mod.float16, size=size, warmup=4, runs=15)
    finally:
        matmul.allow_fp16_reduced_precision_reduction = orig_val

    ratio = (tflops_fmla32 / tflops_fmla16) if (tflops_fmla16 and tflops_fmla16 > 0) else None
    return {
        "supported": True,
        "fmla16_tflops": tflops_fmla16,
        "fmla32_tflops": tflops_fmla32,
        "fmla32_ms": ms_fmla32,
        "ratio": ratio,
    }


def classify_unlock_status(
    tflops_fp16,
    profile,
    util_info,
    fmla_info,
    major,
    minor,
    gpu_name=None,
    boot_log=None,
    gsp_enabled=None,
    tflops_bf16=None,
):
    """Determine unlock verdict without misclassifying external load or Turing stock baselines.

    On Ampere (sm_80/sm_86), FMLA32/FMLA16 stays near ~1.00x when unlocked vs ~0.50x
    when stock rate-limited, independent of absolute TFLOPS drops under load.
    On Turing (sm_75), factory stock ~512 ops/SM/cycle (~43-55 TFLOPS on RTX 2080 Ti)
    is classified UNLOCKED only when measured throughput reaches full_threshold
    (> ~72 TFLOPS on RTX 2080 Ti); intermediate/stock-overlap scores stay TURING_UNVERIFIED.
    """
    if gpu_name and is_gtx16_no_tensor(gpu_name):
        gpu_util = util_info.get("gpu_util") if util_info else None
        fmla_ratio = fmla_info.get("ratio") if (fmla_info and fmla_info.get("supported")) else None
        return {
            "code": "NO_TENSOR_CORES",
            "is_unlocked": False,
            "supported_for_unlock": False,
            "inconclusive": False,
            "under_load": bool(util_info and util_info.get("under_load")),
            "gpu_util": gpu_util,
            "fmla_ratio": fmla_ratio,
            "supports_fmla_verdict": False,
        }

    is_turing_tensor = (major == 7 and minor == 5)
    full_threshold = profile.get("full_threshold") or (profile["threshold"] * 1.6) if is_turing_tensor else profile["threshold"]
    tflops_ok = tflops_fp16 >= (full_threshold if is_turing_tensor else profile["threshold"])
    under_load = bool(util_info and util_info.get("under_load"))
    gpu_util = util_info.get("gpu_util") if util_info else None
    fmla_ratio = fmla_info.get("ratio") if (fmla_info and fmla_info.get("supported")) else None
    supports_fmla_verdict = (major == 8 and minor != 9)
    fmla_unlocked = supports_fmla_verdict and (fmla_ratio is not None) and (fmla_ratio >= 0.80)
    # Require BF16/FP16 threshold confirmation when stock GPUs already report ~1.0x FMLA ratio (e.g. RTX 2050 GA107).
    fmla_fallback_reliable = fmla_unlocked and not profile.get("bf16_verdict_required")
    bf16_ok = (
        supports_fmla_verdict
        and fmla_unlocked
        and (tflops_bf16 is not None)
        and (tflops_bf16 >= profile["threshold"])
    )

    if tflops_ok or bf16_ok:
        return {
            "code": "UNLOCKED",
            "is_unlocked": True,
            "inconclusive": False,
            "under_load": under_load,
            "gpu_util": gpu_util,
            "fmla_ratio": fmla_ratio,
            "supports_fmla_verdict": supports_fmla_verdict,
            "unlocked_via": "fp16" if tflops_ok else "bf16",
            "full_threshold": full_threshold,
            "gsp_enabled": gsp_enabled,
        }

    if is_turing_tensor and tflops_fp16 >= profile["threshold"]:
        boot_verified = bool(
            boot_log
            and boot_log.get("from_current_boot")
            and boot_log.get("unlock_ok")
            and not boot_log.get("stock_mode")
        )
        return {
            "code": "TURING_UNVERIFIED",
            "is_unlocked": False,
            "inconclusive": True,
            "boot_verified": boot_verified,
            "boot_log_name": boot_log.get("name") if boot_log else None,
            "under_load": under_load,
            "gpu_util": gpu_util,
            "fmla_ratio": fmla_ratio,
            "supports_fmla_verdict": False,
            "full_threshold": full_threshold,
            "gsp_enabled": gsp_enabled,
        }

    if under_load:
        if fmla_fallback_reliable:
            return {
                "code": "UNLOCKED_UNDER_LOAD",
                "is_unlocked": True,
                "inconclusive": True,
                "under_load": True,
                "gpu_util": gpu_util,
                "fmla_ratio": fmla_ratio,
                "supports_fmla_verdict": supports_fmla_verdict,
            }
        return {
            "code": "EXTERNAL_LOAD",
            "is_unlocked": False,
            "inconclusive": True,
            "under_load": True,
            "gpu_util": gpu_util,
            "fmla_ratio": fmla_ratio,
            "supports_fmla_verdict": supports_fmla_verdict,
        }

    if fmla_unlocked and profile.get("bf16_verdict_required") and tflops_bf16 is None:
        # FP16 and the FMLA ratio cannot tell stock from unlocked on this card, and the
        # installed PyTorch offers no BF16: say so instead of claiming STOCK.
        return {
            "code": "BF16_UNVERIFIED",
            "is_unlocked": False,
            "inconclusive": True,
            "under_load": False,
            "gpu_util": gpu_util,
            "fmla_ratio": fmla_ratio,
            "supports_fmla_verdict": supports_fmla_verdict,
        }

    if fmla_fallback_reliable and tflops_fp16 >= 5.0:
        return {
            "code": "UNLOCKED_LOW_TFLOPS",
            "is_unlocked": True,
            "inconclusive": True,
            "under_load": False,
            "gpu_util": gpu_util,
            "fmla_ratio": fmla_ratio,
            "supports_fmla_verdict": supports_fmla_verdict,
        }

    return {
        "code": "STOCK",
        "is_unlocked": False,
        "inconclusive": False,
        "under_load": False,
        "gpu_util": gpu_util,
        "fmla_ratio": fmla_ratio,
        "supports_fmla_verdict": supports_fmla_verdict,
    }


def run_tensor_benchmark(torch_mod, dev_idx, on_step=None):
    """Run the FP16/FMLA32/BF16/TF32/FP32 benchmark on one CUDA device and classify it.

    Shared by quick_check.py and the Dashboard. on_step(name) is called before each
    stage ("fp16", "fmla", "bf16", "tf32", "fp32"); stages the GPU lacks are skipped.
    PyTorch's matmul flags are always restored."""
    step = on_step or (lambda name: None)
    device = torch_mod.device(f"cuda:{dev_idx}")
    gpu_name = torch_mod.cuda.get_device_name(dev_idx)
    props = torch_mod.cuda.get_device_properties(dev_idx)
    size = 4096

    # External load must be read before the first CUDA kernel runs.
    util_info = get_gpu_utilization(cuda_gpu_uuid(props))
    profile = resolve_card_profile(gpu_name, props.major, props.minor, props.multi_processor_count)

    matmul = getattr(getattr(torch_mod.backends, "cuda", None), "matmul", None)
    has_fmla_flag = matmul is not None and hasattr(matmul, "allow_fp16_reduced_precision_reduction")
    has_tf32 = props.major >= 8 and matmul is not None and hasattr(matmul, "allow_tf32")
    # Turing (sm_75) has no hardware BF16.
    has_bf16 = props.major >= 8 and hasattr(torch_mod.cuda, "is_bf16_supported") and torch_mod.cuda.is_bf16_supported()
    orig_fmla = getattr(matmul, "allow_fp16_reduced_precision_reduction", True) if matmul else True
    orig_tf32 = getattr(matmul, "allow_tf32", True) if matmul else True
    ms_bf16 = tflops_bf16 = ms_tf32 = tflops_tf32 = 0.0

    try:
        if has_fmla_flag:
            matmul.allow_fp16_reduced_precision_reduction = True
        step("fp16")
        fp16_warmup = 24 if props.major == 7 else 8
        ms_fp16, tflops_fp16 = benchmark_gemm(torch_mod, device, torch_mod.float16, size=size, warmup=fp16_warmup, runs=25)

        # Load-independent indicator: FMLA32 (reduced=False) against FMLA16 (reduced=True).
        if has_fmla_flag:
            step("fmla")
        fmla_info = measure_fmla_ratio(torch_mod, device, size=size, tflops_fmla16=tflops_fp16)

        if has_bf16:
            step("bf16")
            ms_bf16, tflops_bf16 = benchmark_gemm(torch_mod, device, torch_mod.bfloat16, size=size, warmup=4, runs=15)
        if has_tf32:
            matmul.allow_tf32 = True
            step("tf32")
            ms_tf32, tflops_tf32 = benchmark_gemm(torch_mod, device, torch_mod.float32, size=size, warmup=4, runs=15)
            matmul.allow_tf32 = False
        # Negative control: plain FP32 CUDA cores, unaffected by the rate limiter.
        step("fp32")
        ms_fp32, tflops_fp32 = benchmark_gemm(torch_mod, device, torch_mod.float32, size=size, warmup=4, runs=15)
    finally:
        if has_fmla_flag:
            matmul.allow_fp16_reduced_precision_reduction = orig_fmla
        if has_tf32:
            matmul.allow_tf32 = orig_tf32
        torch_mod.cuda.empty_cache()

    latest_log = find_latest_run_log()
    gsp_enabled = get_turing_gsp_enabled() if props.major == 7 else None
    verdict = classify_unlock_status(
        tflops_fp16, profile, util_info, fmla_info, props.major, props.minor,
        gpu_name=gpu_name, boot_log=latest_log, gsp_enabled=gsp_enabled,
        tflops_bf16=tflops_bf16 if has_bf16 else None,
    )
    return {
        "gpu_name": gpu_name,
        "props": props,
        "size": size,
        "util_info": util_info,
        "profile": profile,
        "fp16": (ms_fp16, tflops_fp16),
        "has_bf16": has_bf16,
        "bf16": (ms_bf16, tflops_bf16),
        "has_tf32": has_tf32,
        "tf32": (ms_tf32, tflops_tf32),
        "fp32": (ms_fp32, tflops_fp32),
        "fmla_info": fmla_info,
        "latest_log": latest_log,
        "gsp_enabled": gsp_enabled,
        "verdict": verdict,
        "tensor_cuda_ratio": tflops_fp16 / tflops_fp32 if tflops_fp32 > 0 else 1.0,
    }


QUICK_CHECK_BADGE_TAGS = {
    "UNLOCKED": "UNLOCKED",
    "UNLOCKED_UNDER_LOAD": "UNLOCKED_UNDER_LOAD",
    "UNLOCKED_LOW_TFLOPS": "LOW_CLOCKS_OR_TDP",
    "EXTERNAL_LOAD": "EXTERNAL_LOAD",
    "TURING_UNVERIFIED": "UNVERIFIED",
    "BF16_UNVERIFIED": "UNVERIFIED",
    "NO_TENSOR_CORES": "NO_TENSOR_CORES",
    "STOCK": "STOCK",
}


def get_quick_check_badge_tag(status_code, is_unlocked=False):
    """Map classify_unlock_status() codes to unambiguous CLI/clipboard badge labels."""
    if status_code in QUICK_CHECK_BADGE_TAGS:
        return QUICK_CHECK_BADGE_TAGS[status_code]
    return "UNLOCKED" if is_unlocked else "STOCK"


def build_quick_check_summary_badge(results, fw_str):
    """Build the single-line summary/clipboard badge without masking LOW_CLOCKS_OR_TDP."""
    if not results:
        return f"[STOCK] No GPU results | BIOS: {fw_str}"
    if len(results) == 1:
        r0 = results[0]
        tag = get_quick_check_badge_tag(r0.get("status_code"), r0.get("is_unlocked", False))
        rebar_str = (
            f"{r0['bar1']}MB (Active)"
            if r0.get("rebar_active")
            else ("Disabled" if r0.get("rebar_active") is False else "N/A")
        )
        pcie_str = f"Gen{r0['gen_max']} x{r0['width_max']}" if r0.get("gen_max") else "N/A"
        return (
            f"[{tag}] {r0['name']}: {r0['tflops']:.1f} TFLOPS | "
            f"ReBAR: {rebar_str} | PCIe: {pcie_str} | BIOS: {fw_str}"
        )

    supported_results = [r for r in results if r.get("status_code") != "NO_TENSOR_CORES"]
    all_unlocked = bool(supported_results) and all(r.get("is_unlocked") for r in supported_results)
    if all_unlocked and any(r.get("status_code") == "UNLOCKED_LOW_TFLOPS" for r in supported_results):
        tag = "LOW_CLOCKS_OR_TDP"
    elif all_unlocked:
        tag = "UNLOCKED"
    else:
        tag = "PARTIAL"
    gpu_snippets = " | ".join(
        f"GPU {r['dev_idx']}: No-Tensor"
        if r.get("status_code") == "NO_TENSOR_CORES"
        else f"GPU {r['dev_idx']}: {r['tflops']:.1f} TF"
        for r in results
    )
    return f"[{tag} x{len(results)}] {gpu_snippets} | BIOS: {fw_str}"


def get_torch_install_guidance(py_version=None, pointer_bits=None, force_reinstall=False):
    """Return a PyTorch CUDA install command and compatibility note for the current Python."""
    if py_version is None:
        py_version = sys.version_info[:2]
    else:
        py_version = tuple(py_version[:2])
    if pointer_bits is None:
        pointer_bits = 64 if sys.maxsize > 2**32 else 32

    reinstall_flag = "--force-reinstall " if force_reinstall else ""
    cmd = f"pip install {reinstall_flag}torch --index-url https://download.pytorch.org/whl/cu128"
    ver_str = f"{py_version[0]}.{py_version[1]}"
    note = None

    if pointer_bits != 64:
        note = f"32-bit Python ({ver_str}) has no PyTorch CUDA wheels; install 64-bit Python 3.12 or 3.13."
    elif py_version >= (3, 14):
        note = (
            f"Python {ver_str} detected (legacy cu121/cu124 lack {ver_str} wheels; "
            "if cu128 also has no wheel yet, use 64-bit Python 3.12 or 3.13)."
        )
    elif py_version < (3, 10):
        # Same lower bound as the README ("64-bit Python 3.10-3.13").
        note = f"Python {ver_str} is too old for current PyTorch CUDA wheels; install 64-bit Python 3.12 or 3.13."

    return {
        "command": cmd,
        "python_version": ver_str,
        "is_64bit": pointer_bits == 64,
        "note": note,
    }
