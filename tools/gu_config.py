"""User settings and saved benchmark baselines (config.json, shared with gpu-unlock.exe).

SPDX-License-Identifier: GPL-2.0-only
"""
import json
import os
import tempfile
import time


def get_config_dir():
    if os.name == "nt":
        base = os.environ.get("LOCALAPPDATA") or os.path.expanduser("~")
    else:
        base = os.environ.get("XDG_CONFIG_HOME") or os.path.join(os.path.expanduser("~"), ".config")
    return os.path.join(base, "UniversalGpuUnlock")


def load_user_config():
    path = os.path.join(get_config_dir(), "config.json")
    if not os.path.exists(path):
        return {}
    corrupt = False
    for attempt in range(3):
        try:
            with open(path, "r", encoding="utf-8") as f:
                data = json.load(f)
            if isinstance(data, dict):
                return data
            corrupt = True
            break
        except (json.JSONDecodeError, UnicodeDecodeError):
            corrupt = True
            break
        except OSError:
            if attempt < 2:
                time.sleep(0.05 * (attempt + 1))
                continue
            return {}
    if corrupt:
        try:
            quarantine = os.path.join(get_config_dir(), f"config.corrupt.{os.getpid()}.json")
            os.replace(path, quarantine)
        except OSError:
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
        "test": metrics.get("test", "pytorch"),
        "stock": bool(metrics.get("stock")),
    }
    save_user_config(cfg)
    return baselines[str(gpu_index)]


def load_benchmark_baseline(gpu_index):
    cfg = load_user_config()
    return cfg.get("baselines", {}).get(str(gpu_index))
