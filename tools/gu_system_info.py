"""State of this PC outside the GPU: firmware mode, preflight, sleep and power source.

SPDX-License-Identifier: GPL-2.0-only
"""
import ctypes
import os
from ctypes import wintypes

import gu_cli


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


def get_preflight():
    """Parsed `gpu-unlock.exe preflight --json`, or None. Takes about half a second.

    Pass the result to get_idle_guard_status() and get_last_wake_time() when both are
    needed, so preflight runs only once."""
    if not gu_cli.cli_available():
        return None
    rc, data = gu_cli.run_cli_json(["preflight"], timeout=20)
    return data if rc in (0, 1) and isinstance(data, dict) else None


def get_dxe_boot_phase(preflight=None):
    """Boot phase report of the DXE driver: {"status", "phase", "efi_status", "error", ...}, or None.

    Reading the UEFI variable needs administrator rights; "status" says so when they are missing."""
    data = preflight if preflight is not None else get_preflight()
    return (data or {}).get("dxe_boot_phase")


def get_last_wake_time(preflight=None):
    """Time of the last wake from sleep or hibernation, or None.

    This only says that Windows woke up at some point. It does not show that the
    GPU unlock survived the sleep."""
    data = preflight if preflight is not None else get_preflight()
    return (data or {}).get("last_wake_time")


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


def parse_version_tuple(tag):
    import re

    m = re.search(r"(\d+)\.(\d+)\.(\d+)", str(tag or ""))
    if not m:
        return None
    return tuple(int(m.group(i)) for i in (1, 2, 3))


def get_local_version():
    import os
    import re

    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    try:
        with open(os.path.join(root, "src", "win", "Cargo.toml"), encoding="utf-8") as f:
            match = re.search(r'^version\s*=\s*"([^"]+)"', f.read(), re.M)
            if match:
                return match.group(1)
    except OSError:
        pass
    for rel in (os.path.join("src", "version.h"), os.path.join("bin", "version.h")):
        path = os.path.join(root, rel)
        try:
            with open(path, "r", encoding="utf-8", errors="ignore") as f:
                m = re.search(r'GU_VERSION_STRING\s+"([^"]+)"', f.read())
                if m:
                    return m.group(1)
        except OSError:
            pass
    return None


def check_latest_release(current_version=None, timeout=2.0):
    """Best-effort check of GitHub releases/latest; returns tag string if newer, else None."""
    import json
    import urllib.request

    cur = parse_version_tuple(current_version or get_local_version())
    if cur is None:
        return None
    req = urllib.request.Request(
        "https://api.github.com/repos/BrightRaider/universal-gpu-unlock/releases/latest",
        headers={
            "User-Agent": "UniversalGpuUnlock",
            "Accept": "application/vnd.github+json",
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            data = json.loads(resp.read(1 << 20).decode("utf-8", errors="ignore"))
        tag = data.get("tag_name") if isinstance(data, dict) else None
        latest = parse_version_tuple(tag)
        if latest is not None and latest > cur:
            return str(tag)
    except Exception:
        return None
    return None
