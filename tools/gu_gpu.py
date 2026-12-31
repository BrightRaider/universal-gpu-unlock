"""What the installed NVIDIA GPUs report: list, ReBAR, PCIe link, load and Turing GSP mode.

Every query asks gpu-unlock.exe (NVML) first and falls back to nvidia-smi, which also covers Linux and WSL.

SPDX-License-Identifier: GPL-2.0-only
"""
import os
import re

import gu_cli


EXTERNAL_LOAD_THRESHOLD = 15.0


def normalize_gpu_uuid(value):
    value = str(value or "")
    if re.fullmatch(r"(?:GPU-)?[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", value, re.I):
        return "GPU-" + value.lower().removeprefix("gpu-")
    return None


def cuda_gpu_uuid(properties):
    """Return a stable nvidia-smi selector for a CUDA device, when available."""
    return normalize_gpu_uuid(getattr(properties, "uuid", None))


def is_gtx16_no_tensor(gpu_name):
    """Return True for Turing TU116/TU117 GTX 16-series cards (no Tensor Cores)."""
    low = str(gpu_name or "").lower()
    return bool(re.search(r"\bgtx\s*16\d{2}\b|\b16(?:30|50|60)\b", low))


def parse_float(val):
    try:
        s = str(val).strip()
        if not s or s.upper() in ("N/A", "[N/A]", "NOT SUPPORTED"):
            return None
        return float(s)
    except Exception:
        return None


def _cli_gpu_telemetry(gpu_index):
    """NVML record of one GPU from gpu-unlock.exe, or None when the CLI has no answer."""
    if gpu_index is None or not gu_cli.cli_available():
        return None
    rc, data = gu_cli.run_cli_json(["telemetry", "--gpu", str(gpu_index)])
    if rc != 0 or not isinstance(data, dict) or not data.get("nvml_available"):
        return None
    gpus = data.get("gpus") or []
    return gpus[0] if gpus else None


def get_nvml_gpu_list():
    """Fallback GPU list via native gpu-unlock.exe telemetry or nvidia-smi."""
    gpus = []
    if gu_cli.cli_available():
        rc, data = gu_cli.run_cli_json(["telemetry"])
        if rc == 0 and isinstance(data, dict) and data.get("nvml_available"):
            for g in data.get("gpus") or []:
                fb_mib = g.get("fb_total_mib")
                vram_txt = f"{fb_mib / 1024.0:.1f} GB" if fb_mib else "N/A"
                gpus.append({
                    "index": g.get("index", 0),
                    "smi_id": g.get("uuid"),
                    "pci_bus_id": g.get("pci_bus_id"),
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
        exe = gu_cli.find_nvidia_smi()
        if exe:
            out = gu_cli.run_hidden([exe, "--query-gpu=index,name,memory.total,uuid,pci.bus_id", "--format=csv,noheader"])
            for line in out.strip().splitlines():
                parts = [p.strip() for p in line.split(",")]
                if len(parts) == 5:
                    gpus.append({
                        "index": int(parts[0]),
                        "smi_id": parts[3],
                        "pci_bus_id": parts[4],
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


def get_gpu_snapshot(gpu_index=0):
    """Fetch ((bar1, fb, rebar_active), (gen_max, width_max, is_throttled)) with one CLI call."""
    g0 = _cli_gpu_telemetry(gpu_index)
    if g0:
        rebar = (
            (g0.get("bar1_total_mib"), g0.get("fb_total_mib"), g0.get("rebar_active"))
            if g0.get("bar1_total_mib") is not None
            else get_rebar_info(gpu_index)
        )
        gen_max = g0.get("pcie_max_gen") if g0.get("pcie_max_gen") is not None else g0.get("pcie_gen")
        width_max = g0.get("pcie_max_width") if g0.get("pcie_max_width") is not None else g0.get("pcie_width")
        pcie = (
            (gen_max, width_max, (width_max < 8 or gen_max < 3))
            if (gen_max is not None and width_max is not None)
            else get_pcie_info(gpu_index)
        )
        return rebar, pcie
    return get_rebar_info(gpu_index), get_pcie_info(gpu_index)


def get_rebar_info(gpu_index=0):
    g0 = _cli_gpu_telemetry(gpu_index)
    if g0 and g0.get("bar1_total_mib") is not None:
        return g0.get("bar1_total_mib"), g0.get("fb_total_mib"), g0.get("rebar_active")

    exe = gu_cli.find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        return None, None, None
    try:
        out = gu_cli.run_hidden([exe, "-i", str(gpu_index), "-q", "-d", "MEMORY"])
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

    exe = gu_cli.find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        return None, None, False
    try:
        out = gu_cli.run_hidden([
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

    exe = gu_cli.find_nvidia_smi() if gpu_index is not None else None
    if not exe:
        return result

    try:
        out = gu_cli.run_hidden([
            exe, "-i", str(gpu_index),
            "--query-gpu=utilization.gpu,utilization.memory",
            "--format=csv,noheader,nounits",
        ])
        parts = [p.strip() for p in out.strip().splitlines()[0].split(",")]
        if len(parts) >= 1:
            result["gpu_util"] = parse_float(parts[0])
        if len(parts) >= 2:
            result["mem_util"] = parse_float(parts[1])
    except Exception:
        pass

    if result["gpu_util"] is None:
        try:
            q_out = gu_cli.run_hidden([exe, "-i", str(gpu_index), "-q", "-d", "UTILIZATION"])
            m_gpu = re.search(r"Gpu\s*:\s*([0-9.]+)\s*%", q_out)
            m_mem = re.search(r"Memory\s*:\s*([0-9.]+)\s*%", q_out)
            if m_gpu:
                result["gpu_util"] = parse_float(m_gpu.group(1))
            if m_mem:
                result["mem_util"] = parse_float(m_mem.group(1))
        except Exception:
            pass

    if result["gpu_util"] is not None:
        result["under_load"] = result["gpu_util"] > float(threshold)
    return result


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
