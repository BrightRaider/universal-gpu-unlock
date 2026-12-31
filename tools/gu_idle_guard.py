"""Idle Relock Guard: live status and toggling, both through gpu-unlock.exe.

SPDX-License-Identifier: GPL-2.0-only
"""
import os

import gu_cli
import gu_system_info


def guard_drains_battery(status):
    """True when an active Idle Guard keeps a laptop's dGPU powered while on battery."""
    return bool((status.get("active") or status.get("partial")) and status.get("mobile_platform") and status.get("ac_online") is False)


def get_idle_guard_status(preflight=None):
    """Return dict with idle guard state, mobile_platform, root_port_d3cold_protected, and AC/battery status.

    Without preflight only the guard state and the power source are known."""
    data = preflight if preflight is not None else gu_system_info.get_preflight()
    status = {
        "mobile_platform": False,
        "root_port_d3cold_protected": None,
        **gu_system_info.get_system_power_source(),
    }
    if data and "idle_guard_active" in data:
        status["active"] = bool(data["idle_guard_active"])
        status["mobile_platform"] = bool(data.get("mobile_platform"))
        status["root_port_d3cold_protected"] = data.get("root_port_d3cold_protected")
        status["partial"] = bool(data.get("idle_guard_partial"))
        status["ac_aspm"] = data.get("ac_aspm")
        status["adapter_guard"] = data.get("adapter_guard", [])
        status["root_port_count"] = data.get("root_port_count")
    else:
        status["active"] = get_idle_guard_active()
    status["battery_drain_warning"] = guard_drains_battery(status)
    return status


def get_idle_guard_active():
    """True when the guard settings match the current plan and hardware. Faster than the full status."""
    _, data = gu_cli.run_cli_json(["tweak", "idle-guard", "status"])
    return bool(isinstance(data, dict) and data.get("active"))


def set_idle_guard(enable, allow_uac=True):
    """Toggle Idle Relock Guard (ASPM AC off + RMDisableRtd3=1 + EnableRuntimePowerManagement=0 + mobile Root-Port D3cold guard) via gpu-unlock.exe."""
    if os.name != "nt":
        return False, "Idle Relock Guard requires Windows."
    cli_exe = gu_cli.find_gpu_unlock_cli()
    if not cli_exe:
        return False, "gpu-unlock.exe CLI was not found."
    action = "enable" if enable else "disable"
    if gu_cli.is_windows_admin():
        rc, data = gu_cli.run_cli_json(["tweak", "idle-guard", action], timeout=30)
        if rc == 0 and isinstance(data, dict) and data.get("ok"):
            return True, data.get("message") or f"Idle guard {action}d."
        err = (data or {}).get("error") if isinstance(data, dict) else None
        return False, err or f"Failed to {action} idle guard."
    if not allow_uac:
        return False, "Administrator permissions required for Idle Relock Guard."
    launched, exit_code, cancelled, uac_err = gu_cli.run_elevated_exe(
        cli_exe, f"tweak idle-guard {action} --json", timeout_ms=30000
    )
    if launched and exit_code == 0:
        return True, "Idle Relock Guard updated."
    if cancelled:
        return False, uac_err or "Administrator permission (UAC) was cancelled."
    return False, uac_err or f"Elevated idle-guard {action} exited with code {exit_code}."
