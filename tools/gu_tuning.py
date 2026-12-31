"""Power limit, SM clock cap and the scheduled task that applies both again after a wake.

SPDX-License-Identifier: GPL-2.0-only
"""
import base64
import os
import re
import subprocess
from xml.sax.saxutils import escape

import gu_cli
import gu_config
import gu_gpu


WAKE_TASK_NAME = "UniversalGpuUnlock_ReapplyPL"


def _gpu_selector_matches(saved, current):
    if saved is None or current is None:
        return False
    norm_saved = gu_gpu.normalize_gpu_uuid(saved)
    norm_cur = gu_gpu.normalize_gpu_uuid(current)
    if norm_saved and norm_cur:
        return norm_saved.lower() == norm_cur.lower()
    return str(saved).strip().lower() == str(current).strip().lower()


def _parse_power_info_cli(data):
    return {
        "draw_w": data.get("power_draw_w"),
        "current_w": data.get("power_limit_w"),
        "default_w": data.get("power_default_w"),
        "min_w": data.get("power_min_w"),
        "max_w": data.get("power_max_w"),
        "eco_w": data.get("eco_w"),
        "stock_w": data.get("stock_w"),
        "adjustable": bool(data.get("power_adjustable")),
        "error": None,
    }


def _parse_clock_info_cli(data, gpu_index, gpu_name=""):
    clocks = list(data.get("supported_graphics_clocks_mhz") or [])
    info = {
        "name": gpu_name or data.get("name") or "",
        "current_sm_mhz": data.get("sm_clock_mhz"),
        "max_sm_mhz": data.get("max_sm_clock_mhz"),
        "min_sm_mhz": data.get("min_sm_clock_mhz"),
        "sw_power_cap": data.get("sw_power_cap"),
        "supported_clocks": clocks,
        "adjustable": bool(data.get("clock_adjustable")),
        "efficiency_mhz": data.get("efficiency_mhz"),
        "sweetspot_mhz": data.get("sweetspot_mhz"),
        "is_ada": bool(data.get("is_ada")),
        "lock_enabled": False,
        "locked_min_mhz": None,
        "locked_max_mhz": None,
        "error": None,
    }
    if info["adjustable"] and gpu_name and info["min_sm_mhz"] is not None and info["max_sm_mhz"] is not None:
        presets = resolve_clock_cap_presets(
            info["name"], info["min_sm_mhz"], info["max_sm_mhz"], clocks
        )
        info["efficiency_mhz"] = presets["efficiency_mhz"]
        info["sweetspot_mhz"] = presets["sweetspot_mhz"]
        info["is_ada"] = presets["is_ada"]
    cfg = gu_config.load_user_config()
    clk_cfg = cfg.get("clock_lock", {})
    if clk_cfg.get("enabled") and _gpu_selector_matches(clk_cfg.get("gpu_index", 0), gpu_index):
        info["lock_enabled"] = True
        info["locked_min_mhz"] = clk_cfg.get("min_mhz")
        info["locked_max_mhz"] = clk_cfg.get("max_mhz")
    elif data.get("lock_enabled"):
        info["lock_enabled"] = True
        info["locked_min_mhz"] = data.get("locked_min_mhz")
        info["locked_max_mhz"] = data.get("locked_max_mhz")
    return info


def get_tuning_info(gpu_index=0, gpu_name=""):
    """Fetch (power_limit_info, clock_cap_info) with a single gpu-unlock.exe call when available."""
    if gpu_index is not None and gu_cli.cli_available():
        rc, data = gu_cli.run_cli_json(["power", "info", "--gpu", str(gpu_index)])
        if rc == 0 and isinstance(data, dict) and "power_adjustable" in data and "clock_adjustable" in data:
            return _parse_power_info_cli(data), _parse_clock_info_cli(data, gpu_index, gpu_name)
    return get_power_limit_info(gpu_index), get_clock_cap_info(gpu_index, gpu_name)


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
    if gpu_index is not None and gu_cli.cli_available():
        rc, data = gu_cli.run_cli_json(["power", "info", "--gpu", str(gpu_index)])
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

    exe = gu_cli.find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        result["error"] = "nvidia-smi not found"
        return result

    try:
        out = gu_cli.run_hidden([
            exe, "-i", str(gpu_index),
            "--query-gpu=power.draw,power.limit,power.default_limit,power.min_limit,power.max_limit",
            "--format=csv,noheader,nounits",
        ])
        parts = [p.strip() for p in out.strip().splitlines()[0].split(",")]
        if len(parts) >= 5:
            result["draw_w"] = gu_gpu.parse_float(parts[0])
            result["current_w"] = gu_gpu.parse_float(parts[1])
            result["default_w"] = gu_gpu.parse_float(parts[2])
            result["min_w"] = gu_gpu.parse_float(parts[3])
            result["max_w"] = gu_gpu.parse_float(parts[4])
    except Exception:
        pass

    # Fallback to "-q -d POWER" when CSV fields are unavailable on older drivers.
    if result["current_w"] is None or result["max_w"] is None:
        try:
            q_out = gu_cli.run_hidden([exe, "-i", str(gpu_index), "-q", "-d", "POWER"])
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
                        result[key] = gu_gpu.parse_float(m.group(1))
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
    exe = gu_cli.find_nvidia_smi()
    if not exe:
        return False, "nvidia-smi not found."
    if not cmd_arg_lists:
        return True, "No changes requested."

    clean_lists = [[str(tok) for tok in args] for args in cmd_arg_lists]
    if not all(_valid_tuning_args(args) for args in clean_lists):
        return False, "Invalid GPU tuning arguments."
    if os.name != "nt" or gu_cli.is_windows_admin():
        try:
            for args in clean_lists:
                proc = subprocess.run([exe] + args, capture_output=True, text=True, **gu_cli.hidden_window())
                if proc.returncode != 0:
                    detail = (proc.stderr or proc.stdout or f"nvidia-smi exited with code {proc.returncode}").strip()
                    return False, detail
            return True, ""
        except Exception as e:
            return False, str(e)

    if os.name == "nt" and allow_uac:
        exe = gu_cli.trusted_windows_exe("nvidia-smi.exe")
        if not exe:
            return False, "System NVIDIA SMI executable was not found."
        if len(clean_lists) == 1:
            launched, exit_code, cancelled, error = gu_cli.run_elevated_exe(exe, subprocess.list2cmdline(clean_lists[0]))
        else:
            ps_exe = gu_cli.trusted_windows_exe(r"WindowsPowerShell\v1.0\powershell.exe")
            if not ps_exe:
                return False, "System PowerShell executable was not found."
            exe_ps = exe.replace("'", "''")
            lines = []
            for args in clean_lists:
                toks = ", ".join(f"'{a}'" for a in args)
                lines.append(f"& '{exe_ps}' {toks}; if ($LASTEXITCODE -ne 0) {{ exit $LASTEXITCODE }}")
            encoded = base64.b64encode("\n".join(lines).encode("utf-16le")).decode("ascii")
            launched, exit_code, cancelled, error = gu_cli.run_elevated_exe(
                ps_exe, f"-NoProfile -NonInteractive -EncodedCommand {encoded}"
            )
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

    if gu_cli.cli_available():
        cli_args = ["power", "set-limit", "--gpu", str(gpu_index), "--watts", str(target_w)]
        if allow_uac:
            cli_args.append("--elevate")
        rc, data = gu_cli.run_cli_json(cli_args, timeout=30)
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
    is_ada = any(tok in low_name for tok in ("rtx 40", "3050 a", "4090", "4080", "4070", "4060", "4050", "rtx 6000 ada", "rtx 5000 ada", "rtx 4000 ada", "l40"))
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
    if gpu_index is not None and gu_cli.cli_available():
        rc, data = gu_cli.run_cli_json(["power", "info", "--gpu", str(gpu_index)])
        if rc == 0 and isinstance(data, dict) and "clock_adjustable" in data:
            return _parse_clock_info_cli(data, gpu_index, gpu_name)

    exe = gu_cli.find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        info["error"] = "nvidia-smi not found"
        return info

    try:
        out = gu_cli.run_hidden([
            exe, "-i", str(gpu_index),
            "--query-gpu=name,clocks.current.sm,clocks.max.sm,clocks_event_reasons.sw_power_cap",
            "--format=csv,noheader,nounits",
        ])
        parts = [p.strip() for p in out.strip().splitlines()[0].split(",")]
        if len(parts) >= 4:
            if not info["name"] and parts[0]:
                info["name"] = parts[0]
            cur_f = gu_gpu.parse_float(parts[1])
            max_f = gu_gpu.parse_float(parts[2])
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
        sup_out = gu_cli.run_hidden([exe, "-i", str(gpu_index), "-q", "-d", "SUPPORTED_CLOCKS"])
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

    cfg = gu_config.load_user_config()
    clk_cfg = cfg.get("clock_lock", {})
    if clk_cfg.get("enabled") and _gpu_selector_matches(clk_cfg.get("gpu_index", 0), gpu_index):
        info["lock_enabled"] = True
        info["locked_min_mhz"] = clk_cfg.get("min_mhz")
        info["locked_max_mhz"] = clk_cfg.get("max_mhz")

    return info


def _save_clock_lock_state(gpu_index, enabled, min_mhz=None, max_mhz=None, reapply_on_wake=None):
    cfg = gu_config.load_user_config()
    clk_cfg = cfg.setdefault("clock_lock", {})
    if not _gpu_selector_matches(clk_cfg.get("gpu_index"), gpu_index):
        clk_cfg.clear()
    clk_cfg["gpu_index"] = gpu_index
    clk_cfg["enabled"] = bool(enabled)
    if min_mhz is not None:
        clk_cfg["min_mhz"] = int(min_mhz)
    if max_mhz is not None:
        clk_cfg["max_mhz"] = int(max_mhz)
    if reapply_on_wake is not None:
        clk_cfg["reapply_on_wake"] = bool(reapply_on_wake)
    gu_config.save_user_config(cfg)


def set_sm_clock_cap(gpu_index, max_mhz, min_mhz=None, allow_uac=True):
    """Lock GPU SM clock ceiling via nvidia-smi -lgc <min>,<max> while keeping low idle clocks."""
    info = get_clock_cap_info(gpu_index)
    if not info["adjustable"]:
        return False, info, "SM clock capping is unavailable on this GPU."

    floor_mhz = int(min_mhz) if min_mhz is not None else int(info["min_sm_mhz"])
    floor_mhz = snap_clock_mhz(floor_mhz, info["supported_clocks"], info["min_sm_mhz"], info["max_sm_mhz"])
    ceil_mhz = snap_clock_mhz(max_mhz, info["supported_clocks"], floor_mhz, info["max_sm_mhz"])

    if gu_cli.cli_available():
        cli_args = [
            "power", "set-clocks", "--gpu", str(gpu_index),
            "--min", str(floor_mhz), "--max", str(ceil_mhz),
        ]
        if allow_uac:
            cli_args.append("--elevate")
        rc, data = gu_cli.run_cli_json(cli_args, timeout=30)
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
    if gu_cli.cli_available():
        cli_args = ["power", "reset-clocks", "--gpu", str(gpu_index)]
        if allow_uac:
            cli_args.append("--elevate")
        rc, data = gu_cli.run_cli_json(cli_args, timeout=30)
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


def _change_windows_wake_task(xml_content):
    powershell = gu_cli.trusted_windows_exe(r"WindowsPowerShell\v1.0\powershell.exe")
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
    if gu_cli.is_windows_admin():
        return subprocess.run(
            [powershell, *args], capture_output=True, timeout=30,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        ).returncode == 0
    launched, exit_code, _, _ = gu_cli.run_elevated_exe(powershell, subprocess.list2cmdline(args))
    return launched and exit_code == 0


def configure_wake_reapply_task(enable, repo_root, gpu_index=0, watts=None, clock_max_mhz=None, clock_min_mhz=None, clock_enabled=None):
    """Register a system executable with fixed, UUID-scoped tuning arguments."""
    cfg = gu_config.load_user_config()
    pl_cfg = cfg.setdefault("power_limit", {})
    clk_cfg = cfg.setdefault("clock_lock", {})
    selector = gu_gpu.normalize_gpu_uuid(gpu_index)
    commands = []
    xml_content = None
    if enable:
        if not selector:
            return False, "Wake tuning needs a verified GPU UUID."
        if _gpu_selector_matches(pl_cfg.get("gpu_index"), selector) and watts is None:
            watts = pl_cfg.get("target_watts")
        if _gpu_selector_matches(clk_cfg.get("gpu_index"), selector) and clock_enabled is None:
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
            exe = gu_cli.trusted_windows_exe("nvidia-smi.exe")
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
        if not _gpu_selector_matches(clk_cfg.get("gpu_index"), selector):
            clk_cfg.clear()
        clk_cfg.update(gpu_index=selector, enabled=bool(clock_enabled),
                       reapply_on_wake=bool(clock_enabled and clock_min_mhz is not None and clock_max_mhz is not None),
                       min_mhz=clock_min_mhz, max_mhz=clock_max_mhz)
    else:
        pl_cfg["reapply_on_wake"] = False
        clk_cfg["reapply_on_wake"] = False
    gu_config.save_user_config(cfg)
    return True, "Wake tuning scheduled." if enable else "Wake tuning disabled."
