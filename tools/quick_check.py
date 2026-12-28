"""
Universal GPU Rate-Limiter Hardware Status Checker (Ada Lovelace, Ampere & Turing)
SPDX-License-Identifier: GPL-2.0-only
"""
import json
import re
import sys
import os
import subprocess

# Shared helpers (gu_*.py) live next to this script.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from dashboard_i18n import detect_system_language, t  # noqa: E402
from gu_benchmark import (  # noqa: E402
    build_quick_check_summary_badge,
    get_quick_check_badge_tag,
    get_torch_install_guidance,
    run_builtin_speed_test,
    run_tensor_benchmark,
)
from gu_boot_logs import get_boot_result, get_s3_armed_status  # noqa: E402
from gu_cli import find_gpu_unlock_cli, hidden_window, trusted_windows_exe  # noqa: E402
from gu_gpu import (  # noqa: E402
    cuda_gpu_uuid,
    get_gpu_snapshot,
    get_pcie_info,
    get_rebar_info,
    is_gtx16_no_tensor,
    normalize_gpu_uuid,
)
from gu_system_info import get_dxe_boot_phase, get_firmware_mode, get_last_wake_time  # noqa: E402
from gu_tuning import get_clock_cap_info, get_power_limit_info, get_tuning_info  # noqa: E402

C_GREEN = "\033[92m"
C_GREEN_BOLD = "\033[92;1m"
C_RED_BOLD = "\033[91;1m"
C_YELLOW = "\033[93m"
C_CYAN = "\033[96m"
C_RESET = "\033[0m"


def _enable_windows_ansi():
    if os.name == "nt":
        try:
            os.system("")
        except Exception:
            pass


def _flag_value(argv, flag):
    prefix = f"{flag}="
    for idx, arg in enumerate(argv):
        if arg.startswith(prefix):
            return arg[len(prefix):]
        if arg == flag and idx + 1 < len(argv):
            return argv[idx + 1]
    return None


def _matches_gpu_selector(dev_idx, props, selector):
    if selector is None or str(selector).strip() == "":
        return True
    sel = str(selector).strip()
    if sel.isdigit():
        return int(sel) == int(dev_idx)
    norm_sel = normalize_gpu_uuid(sel)
    norm_dev = cuda_gpu_uuid(props)
    if norm_sel and norm_dev:
        return norm_sel.lower() == norm_dev.lower()
    return False


def copy_to_clipboard(text):
    if os.name == "nt":
        try:
            clip = trusted_windows_exe("clip.exe") or "clip.exe"
            proc = subprocess.Popen(
                [clip], stdin=subprocess.PIPE, stderr=subprocess.DEVNULL, **hidden_window()
            )
            try:
                proc.communicate(input=text.encode("utf-16le"), timeout=5)
                return proc.returncode == 0
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.communicate()
                return False
        except Exception:
            pass
    return False

def run_gpu_benchmark(torch_mod, dev_idx):
    """Execute silent CUDA Tensor/FMLA32 benchmarks for dev_idx and return structured metrics."""
    bench = run_tensor_benchmark(torch_mod, dev_idx)
    props = bench["props"]
    verdict = bench["verdict"]
    util_info = bench["util_info"]
    fmla_info = bench["fmla_info"]
    latest_log = bench["latest_log"]
    ms_fp16, tflops_fp16 = bench["fp16"]
    ms_bf16, tflops_bf16 = bench["bf16"]
    ms_tf32, tflops_tf32 = bench["tf32"]
    ms_fp32, tflops_fp32 = bench["fp32"]
    gpu_uuid = cuda_gpu_uuid(props)
    (bar1, fb, rebar_active), (gen_max, width_max, is_throttled) = get_gpu_snapshot(gpu_uuid)

    return {
        "dev_idx": dev_idx,
        "uuid": gpu_uuid,
        "name": bench["gpu_name"],
        "arch": f"sm_{props.major}{props.minor}",
        "major": props.major,
        "minor": props.minor,
        "sm_count": props.multi_processor_count,
        "size": bench["size"],
        "tflops": tflops_fp16,
        "fp16_tflops": tflops_fp16,
        "fp16_ms": ms_fp16,
        "fmla32_tflops": fmla_info.get("fmla32_tflops"),
        "fmla32_ms": fmla_info.get("fmla32_ms"),
        "fmla_ratio": verdict["fmla_ratio"],
        "supports_fmla_verdict": verdict["supports_fmla_verdict"],
        "has_bf16": bench["has_bf16"],
        "bf16_tflops": tflops_bf16,
        "bf16_ms": ms_bf16,
        "has_tf32": bench["has_tf32"],
        "tf32_tflops": tflops_tf32,
        "tf32_ms": ms_tf32,
        "fp32_tflops": tflops_fp32,
        "fp32_ms": ms_fp32,
        "tensor_cuda_ratio": bench["tensor_cuda_ratio"],
        "is_unlocked": verdict["is_unlocked"],
        "status_code": verdict["code"],
        "inconclusive": verdict["inconclusive"],
        "under_load": verdict["under_load"],
        "gpu_util": verdict["gpu_util"],
        "mem_util": util_info.get("mem_util"),
        "boot_verified": verdict.get("boot_verified"),
        "boot_log_name": verdict.get("boot_log_name") or (latest_log.get("name") if latest_log else None),
        "gsp_enabled": bench["gsp_enabled"],
        "relock_detected": bool(latest_log and latest_log.get("relock_detected")),
        "plm_hex": latest_log.get("plm_hex") if latest_log else None,
        "plm_summary": latest_log.get("plm_summary") if latest_log else None,
        "rebar_active": rebar_active,
        "bar1": bar1,
        "fb": fb,
        "gen_max": gen_max,
        "width_max": width_max,
        "is_throttled": is_throttled,
        "profile": bench["profile"],
        "_verdict": verdict,
        "_util_info": util_info,
        "_fmla_info": fmla_info,
        "_latest_log": latest_log,
    }


def evaluate_gpu(dev_idx, dev_count, fw_str):
    torch_mod = globals().get("torch")
    if torch_mod is None:
        import torch as torch_mod
    res = run_gpu_benchmark(torch_mod, dev_idx)
    gpu_name = res["name"]
    arch = res["arch"]
    major = res["major"]
    sm_count = res["sm_count"]
    size = res["size"]
    ms_fp16 = res["fp16_ms"]
    tflops_fp16 = res["fp16_tflops"]
    ms_bf16 = res["bf16_ms"]
    tflops_bf16 = res["bf16_tflops"]
    ms_tf32 = res["tf32_ms"]
    tflops_tf32 = res["tf32_tflops"]
    ms_fp32 = res["fp32_ms"]
    tflops_fp32 = res["fp32_tflops"]
    has_bf16 = res["has_bf16"]
    has_tf32 = res["has_tf32"]
    verdict = res["_verdict"]
    util_info = res["_util_info"]
    fmla_info = res["_fmla_info"]
    latest_log = res["_latest_log"]
    gsp_enabled = res["gsp_enabled"]
    profile = res["profile"]
    is_unlocked = res["is_unlocked"]
    code = res["status_code"]
    ratio = res["tensor_cuda_ratio"]
    fmla_ratio = res["fmla_ratio"]
    bar1 = res["bar1"]
    fb = res["fb"]
    rebar_active = res["rebar_active"]
    gen_max = res["gen_max"]
    width_max = res["width_max"]
    is_throttled = res["is_throttled"]

    prefix = f"GPU [{dev_idx + 1}/{dev_count}]: " if dev_count > 1 else ""
    print(f"  {prefix}Hardware        : {gpu_name}")
    print(f"  {prefix}Architecture    : {arch} ({sm_count} Streaming Multiprocessors)")
    if util_info.get("gpu_util") is not None:
        u_gpu = util_info["gpu_util"]
        u_mem = util_info.get("mem_util")
        mem_txt = f", {u_mem:.0f}% Mem" if u_mem is not None else ""
        if util_info["under_load"]:
            print(f"  {prefix}Pre-Bench Load  : {C_YELLOW}[!] {u_gpu:.0f}% GPU{mem_txt} (External workload active!){C_RESET}")
        else:
            print(f"  {prefix}Pre-Bench Load  : {C_GREEN}[OK] {u_gpu:.0f}% GPU{mem_txt} (Idle){C_RESET}")
    if rebar_active is True:
        print(f"  {prefix}Resizable BAR   : {C_GREEN}[OK] ENABLED (BAR1: {bar1} MiB / VRAM: {fb} MiB){C_RESET}")
    elif rebar_active is False and (code == "NO_TENSOR_CORES" or is_gtx16_no_tensor(gpu_name)):
        print(f"  {prefix}Resizable BAR   : {C_CYAN}Unsupported natively (Turing GTX 16xx {bar1} MiB){C_RESET}")
    elif rebar_active is False:
        print(f"  {prefix}Resizable BAR   : {C_RED_BOLD}[!] DISABLED (BAR1: {bar1} MiB restricted) -> Turn ON in BIOS!{C_RESET}")
    else:
        print(f"  {prefix}Resizable BAR   : Undetected")
    if gen_max and width_max:
        if is_throttled:
            print(f"  {prefix}PCIe Slot Link  : {C_RED_BOLD}[!] THROTTLED: Gen{gen_max} x{width_max} (Riser or Slot Bottleneck!){C_RESET}")
        else:
            print(f"  {prefix}PCIe Slot Link  : {C_GREEN}[OK] Gen{gen_max} x{width_max} (Full Bandwidth){C_RESET}")
    else:
        print(f"  {prefix}PCIe Slot Link  : Undetected")
    print(f"  {prefix}Matrix Dimension: {size}x{size} Dense Matrix Multiply (GEMM)")
    print("-" * 72)
    print(f"  [1] FP16 Tensor Cores   : {tflops_fp16:>6.2f} TFLOPS ({ms_fp16:.3f} ms)  -> Primary Rate-Limiter Metric")
    if fmla_info.get("supported") and fmla_info.get("fmla32_tflops") is not None:
        print(
            f"  [1b] FP16 FMLA32 Strict : {fmla_info['fmla32_tflops']:>6.2f} TFLOPS ({fmla_info['fmla32_ms']:.3f} ms)"
            f"  -> FP32-Accum Indicator"
        )
    if has_bf16:
        print(f"  [2] BF16 Tensor Cores   : {tflops_bf16:>6.2f} TFLOPS ({ms_bf16:.3f} ms)  -> Bfloat16 AI Training Format")
    elif major == 7:
        print(f"  [2] BF16 Tensor Cores   :    N/A (Turing {arch} lacks hardware BF16; Ampere/Ada sm_80+ only)")
    if has_tf32:
        print(f"  [3] TF32 Tensor Cores   : {tflops_tf32:>6.2f} TFLOPS ({ms_tf32:.3f} ms)  -> Ampere/Ada 19-bit Format")
    print(f"  [4] FP32 CUDA Control   : {tflops_fp32:>6.2f} TFLOPS ({ms_fp32:.3f} ms)  -> Standard Physical Control")
    print("-" * 72)
    print("  PHYSICAL PROOF OF MECHANISM (Negative Control Analysis):")
    print(f"  * Tensor/CUDA Ratio     : {ratio:.2f}x execution throughput multiplier")
    if fmla_ratio is not None:
        if verdict["supports_fmla_verdict"]:
            fmla_note = "~1.00x = unlocked vs. ~0.50x = stock clamped"
        else:
            fmla_note = "native 1:2 FMLA32:FMLA16 hardware ratio on this architecture"
        print(f"  * FMLA32/FMLA16 Ratio   : {fmla_ratio:.2f}x ({fmla_note})")
    print(f"  * FP32 CUDA Baseline    : {tflops_fp32:.2f} TFLOPS (Factory stock compute preserved)")
    if code == "UNLOCKED":
        print("  * Hardware Invariance   : Confirms rate-limiter bypass WITHOUT core overclocking.")
    elif code == "UNLOCKED_UNDER_LOAD":
        print("  * Hardware Invariance   : FMLA32/FMLA16 ratio confirms unlock despite background GPU load.")
    elif code == "EXTERNAL_LOAD":
        print("  * Hardware Status       : Raw TFLOPS suppressed by concurrent GPU load (status inconclusive).")
    elif code == "UNLOCKED_LOW_TFLOPS":
        print("  * Hardware Status       : FMLA32/FMLA16 ratio looks unlocked; inspect power limit or clocks.")
    elif code == "TURING_UNVERIFIED":
        print("  * Hardware Status       : Matches Turing stock range (full unlocked target not yet reached).")
    elif code == "BF16_UNVERIFIED":
        print("  * Hardware Status       : BF16 result missing; FP16 alone cannot confirm the unlock on this GPU.")
    elif code == "NO_TENSOR_CORES":
        print("  * Hardware Status       : GTX 16-series GPU lacks Tensor Cores (intentionally skipped at boot).")
    else:
        print("  * Hardware Status       : Tensor datapath is restricted by factory rate-limiter.")
    print("-" * 72)

    if code == "UNLOCKED":
        if verdict.get("unlocked_via") == "bf16" and tflops_bf16 > tflops_fp16:
            print(f"  {C_GREEN_BOLD}STATUS: [OK] FULLY UNLOCKED! ({tflops_bf16:.1f} TFLOPS BF16 | {tflops_fp16:.1f} FP16){C_RESET}")
        else:
            print(f"  {C_GREEN_BOLD}STATUS: [OK] FULLY UNLOCKED! ({tflops_fp16:.1f} TFLOPS){C_RESET}")
        print(f"  {C_GREEN}Hardware rate-limiter is INACTIVE.{C_RESET}")
        print(f"  {C_GREEN}GPU is running at 100% full unrestricted tensor compute capacity.{C_RESET}")
        if util_info.get("under_load"):
            print(f"  {C_YELLOW}[i] Note: GPU had {util_info['gpu_util']:.0f}% external load; pause apps for peak score.{C_RESET}")
        if major >= 8:
            print(f"  {C_CYAN}[i] AI PERFORMANCE PRO-TIP (cuBLASLt Kernel Heuristics):{C_RESET}")
            print(f"      cuBLASLt defaults to stock-calibrated kernels on GeForce cards.")
            print(f"      In PyTorch & ComfyUI, enable autotuning for maximum throughput (+15% to +35%):")
            print(f"      -> torch.backends.cudnn.benchmark = True{C_RESET}")
    elif code == "UNLOCKED_UNDER_LOAD":
        print(f"  {C_GREEN_BOLD}STATUS: [OK] UNLOCKED (Under {util_info['gpu_util']:.0f}% External Load | {tflops_fp16:.1f} TFLOPS){C_RESET}")
        print(f"  {C_YELLOW}[WARNING] GPU is under external load ({util_info['gpu_util']:.0f}%) - pause games/renders/upscalers for an accurate peak TFLOPS check.{C_RESET}")
        print(f"  {C_GREEN}FMLA32/FMLA16 ratio ({fmla_ratio:.2f}x) confirms unthrottled tensor execution despite competing GPU work.{C_RESET}")
    elif code == "EXTERNAL_LOAD":
        print(f"  {C_YELLOW}STATUS: [WARNING] EXTERNAL GPU LOAD DETECTED ({util_info['gpu_util']:.0f}% util | {tflops_fp16:.1f} TFLOPS){C_RESET}")
        print(f"  {C_YELLOW}GPU is under external load - pause games/renders/upscalers for an accurate status check.{C_RESET}")
        print(f"  Benchmark skipped stock verdict: concurrent workloads share GPU time, VRAM bandwidth, and power budget.")
    elif code == "UNLOCKED_LOW_TFLOPS":
        print(f"  {C_YELLOW}STATUS: [!] LIKELY UNLOCKED AT REDUCED CLOCKS/POWER ({tflops_fp16:.1f} TFLOPS | FMLA {fmla_ratio:.2f}x){C_RESET}")
        print(f"  Expected idle unrestricted throughput: > {profile['threshold']:.0f} TFLOPS. Check Power Limit / thermals.")
    elif code == "TURING_UNVERIFIED":
        full_thresh = verdict.get("full_threshold") or profile.get("full_threshold") or profile["threshold"]
        gsp_txt = "Enabled" if gsp_enabled is True else ("Disabled / Not Set" if gsp_enabled is False else "Unknown")
        print(f"  {C_YELLOW}STATUS: [!] UNLOCK NOT CONFIRMED ({tflops_fp16:.1f} TFLOPS | Turing Stock Range){C_RESET}")
        if verdict.get("boot_verified"):
            log_name = verdict.get("boot_log_name") or (latest_log or {}).get("name", "RUN*.TXT")
            print(f"  Current-boot {log_name} exists, yet {tflops_fp16:.1f} TFLOPS remains in Turing stock range.")
        else:
            print(f"  Measured {tflops_fp16:.1f} TFLOPS remains in Turing factory stock range (target: > {full_thresh:.0f} TFLOPS).")
        print(f"  Expected full unlocked throughput: > {full_thresh:.0f} TFLOPS (EnableGpuFirmware: {gsp_txt}).")
        print("  Next steps: 1) Open Universal-GPU-Unlock.exe and switch the RTX 20 setting on (EnableGpuFirmware = 1);")
        print("              2) Boot cold via USB [U] / [I] and confirm 'Turing FEAT UNLOCKED' in RUN*.TXT.")
    elif code == "BF16_UNVERIFIED":
        print(f"  {C_YELLOW}STATUS: [!] UNLOCK NOT CONFIRMED ({tflops_fp16:.1f} TFLOPS FP16 | no BF16 result){C_RESET}")
        print("  This GPU reaches the same FP16 speed with and without the unlock; only BF16 tells them apart.")
        print("  Next step: install a current PyTorch with BF16 support and run the check again.")
    elif code == "NO_TENSOR_CORES":
        print(f"  {C_CYAN}STATUS: [SKIPPED] NO TENSOR CORES (GTX 16xx TU116/TU117){C_RESET}")
        print("  GTX 16-series cards have no hardware Tensor Cores and are intentionally bypassed.")
    else:
        expected_thresh = profile.get("full_threshold", profile["threshold"]) if major == 7 else profile["threshold"]
        print(f"  {C_RED_BOLD}STATUS: [WARNING] STOCK RATE-LIMITER ACTIVE! ({tflops_fp16:.1f} TFLOPS){C_RESET}")
        print(f"  Expected unlocked performance: > {expected_thresh:.0f} TFLOPS (typical ~{profile['min_unlocked']:.0f} TFLOPS).")
        print("  Recommendation: Boot via USB [U]/[P]/[I] (or S4 Hibernation without pre-boot ReBAR overrides).")
        if latest_log and latest_log.get("relock_detected"):
            print(f"  Boot Log PLM State ({latest_log['name']}): {latest_log['plm_hex']} [{latest_log['plm_summary']}]")
        if major == 7:
            print("  Note for Turing: Verify EnableGpuFirmware = 1 is configured in Windows Registry.")

    if rebar_active is False and code != "NO_TENSOR_CORES":
        print("-" * 72)
        print(f"  {C_RED_BOLD}[!] PRO-TUNING ALERT (Resizable BAR):{C_RESET}")
        print(f"  {C_YELLOW}Resizable BAR is currently DISABLED in your BIOS (BAR1 = 256 MiB restricted).{C_RESET}")
        print(f"  {C_YELLOW}-> Enable 'Above 4G Decoding' and 'ReBAR Support' in your motherboard BIOS{C_RESET}")
        print(f"  {C_YELLOW}   to unlock full PCIe VRAM aperture and boost AI & gaming by +10% to +15%!{C_RESET}")

    if is_throttled:
        print("-" * 72)
        print(f"  {C_RED_BOLD}[!] PCIe LINK BOTTLENECK DETECTED:{C_RESET}")
        print(f"  {C_YELLOW}Your GPU is running at Gen{gen_max} x{width_max} instead of full x16.{C_RESET}")
        print(f"  {C_YELLOW}-> Check your PCIe riser cable, clean slot contacts, or move the GPU{C_RESET}")
        print(f"  {C_YELLOW}   to the primary top PCIe slot directly attached to the CPU.{C_RESET}")

    return {
        "dev_idx": dev_idx,
        "name": gpu_name,
        "tflops": tflops_fp16,
        "is_unlocked": is_unlocked,
        "status_code": code,
        "under_load": verdict["under_load"],
        "gpu_util": verdict["gpu_util"],
        "fmla_ratio": fmla_ratio,
        "rebar_active": rebar_active,
        "bar1": bar1,
        "gen_max": gen_max,
        "width_max": width_max,
        "profile": profile,
    }

def _run_bench_only_json(gpu_selector=None):
    """Run silent PyTorch Tensor/FMLA32 benchmark and emit structured JSON for gpu-unlock.exe verify."""
    try:
        import torch as torch_mod
    except ImportError:
        guide = get_torch_install_guidance()
        err = f"PyTorch is not installed in this Python {guide['python_version']} environment. Install via: {guide['command']}"
        if guide["note"]:
            err = f"{err} ({guide['note']})"
        payload = {
            "ok": False,
            "torch_available": False,
            "cuda_available": False,
            "bench_status": "torch_missing",
            "device_count": 0,
            "all_unlocked": None,
            "summary_badge": None,
            "error": err,
            "gpus": [],
        }
        print(json.dumps(payload, indent=2))
        return 3

    if not torch_mod.cuda.is_available():
        payload = {
            "ok": False,
            "torch_available": True,
            "cuda_available": False,
            "bench_status": "cuda_unavailable",
            "device_count": 0,
            "all_unlocked": None,
            "summary_badge": None,
            "error": "CUDA is not available in PyTorch (check CSM/Error Code 43 or install CUDA-enabled torch).",
            "gpus": [],
        }
        print(json.dumps(payload, indent=2))
        return 2

    dev_count = torch_mod.cuda.device_count()
    selected_indices = [
        idx
        for idx in range(dev_count)
        if _matches_gpu_selector(idx, torch_mod.cuda.get_device_properties(idx), gpu_selector)
    ]
    if not selected_indices:
        payload = {
            "ok": False,
            "torch_available": True,
            "cuda_available": True,
            "bench_status": "gpu_not_found",
            "device_count": dev_count,
            "all_unlocked": None,
            "summary_badge": None,
            "error": f"No matching CUDA GPU found for selector '{gpu_selector}'.",
            "gpus": [],
        }
        print(json.dumps(payload, indent=2))
        return 1

    fw_str, _ = get_firmware_mode()
    raw_results = [run_gpu_benchmark(torch_mod, idx) for idx in selected_indices]
    clean_results = [
        {k: v for k, v in item.items() if not k.startswith("_")}
        for item in raw_results
    ]
    supported = [r for r in clean_results if r.get("status_code") != "NO_TENSOR_CORES"]
    all_unlocked = bool(supported) and all(r["is_unlocked"] for r in supported)
    summary_badge = build_quick_check_summary_badge(clean_results, fw_str)
    payload = {
        "ok": True,
        "torch_available": True,
        "cuda_available": True,
        "bench_status": "ok",
        "device_count": len(clean_results),
        "all_unlocked": all_unlocked,
        "summary_badge": summary_badge,
        "error": None,
        "gpus": clean_results,
    }
    print(json.dumps(payload, indent=2))
    return 0 if all_unlocked else 1


def _print_system_header(fw_str, s3_status, pl_info, clk_info, wake_time):
    """Title plus firmware, S3, power-limit, clock and wake lines, shown before every result."""
    print("=" * 72)
    print("     UNIVERSAL GPU RATE-LIMITER STATUS CHECK (ADA, AMPERE & TURING)")
    print("=" * 72)
    print("  SYSTEM HARDWARE ENVIRONMENT:")
    print(f"  * Firmware Mode      : {fw_str}")

    code = s3_status["code"]
    col = C_GREEN if code == "ARMED" else (C_YELLOW if code in ("S0IX_WARN", "S3_BLOCKED", "UNVERIFIED") else C_RED_BOLD)
    print(f"  * S3 Persistence     : {col}{s3_status['label']}{C_RESET} ({s3_status['detail']})")

    if pl_info.get("current_w") is not None:
        rng = (
            f"Range {pl_info['min_w']:.0f}-{pl_info['max_w']:.0f} W, Default {pl_info['default_w']:.0f} W"
            if pl_info.get("adjustable") and pl_info.get("default_w") is not None
            else "Read-only"
        )
        print(f"  * Power Limit        : {pl_info['current_w']:.0f} W ({rng})")

    if clk_info and clk_info.get("current_sm_mhz") is not None:
        if clk_info.get("lock_enabled") and clk_info.get("locked_max_mhz"):
            cap_str = f"Locked {clk_info.get('locked_min_mhz')}-{clk_info.get('locked_max_mhz')} MHz (-lgc)"
        elif clk_info.get("adjustable"):
            cap_str = f"Free (-rgc | Range {clk_info['min_sm_mhz']}-{clk_info['max_sm_mhz']} MHz)"
        else:
            cap_str = "Default"
        sw_cap = " | SW Power Cap: ACTIVE" if clk_info.get("sw_power_cap") else ""
        print(f"  * SM Clock State     : {clk_info['current_sm_mhz']} MHz ({cap_str}{sw_cap})")

    if wake_time:
        print(f"  * Last Wake (S3/S4)  : {wake_time}")


BOOT_NOT_UNLOCKED_CODES = ("SKIPPED_ONCE", "NOT_UNLOCKED", "FAILED", "FAST_BOOT_RACE", "CSM_STOPPED", "AUTO_DISABLED", "DXE_BYPASSED", "MENU_NOT_STARTED")


def build_result_sentence(status_codes, boot, lang="en"):
    """The last line for the user: is the card unlocked? Speed test first, boot log if the test cannot tell.

    Problems end with a number such as (E05), which the project page explains.
    """
    boot_text = boot["text"] or t(lang, "result_no_cli" if os.name == "nt" else "result_no_windows")
    if boot.get("number"):
        boot_text += f" ({boot['number']})"
    codes = [c for c in status_codes if c != "NO_TENSOR_CORES"]
    if status_codes and not codes:
        return t(lang, "result_gtx16")
    if codes and all(c in ("UNLOCKED", "UNLOCKED_UNDER_LOAD") for c in codes):
        return t(lang, "result_speed_test")
    if "STOCK" in codes:
        if boot["code"] in ("UNLOCKED_BEFORE_SLEEP",) + BOOT_NOT_UNLOCKED_CODES:
            return boot_text
        if boot["code"] == "FAST_BOOT":
            return f"{t(lang, 'result_stock_fast_boot')} (E10)"
        return f"{t(lang, 'result_stock_speed')} (E11)"
    if "EXTERNAL_LOAD" in codes:
        return f"{boot_text} {t(lang, 'result_busy')}"
    if codes:
        return f"{boot_text} {t(lang, 'result_unsure')}"
    return boot_text


def _print_dxe_phase():
    """Print what the DXE driver reported on this boot; returns the exit code."""
    report = get_dxe_boot_phase()
    if not report:
        print("Could not read the UEFI diagnostic variable: gpu-unlock.exe is missing or did not answer.")
        return 1
    if report.get("status") == "not_present":
        print("No DXE phase was recorded this boot.")
        return 0
    if not report.get("present"):
        print(f"Could not read the UEFI diagnostic variable: {report.get('error') or report.get('status')}")
        return 1
    print(f"DXE_REPORT_VERSION={report['version']} PHASE={report['phase']} EFI_STATUS=0x{report['efi_status']:016x}")
    return 0


def _run_builtin_check():
    """Without PyTorch gpu-unlock.exe does the whole check, with its own speed test. Ends the program."""
    cli = find_gpu_unlock_cli()
    if cli:
        sys.stdout.flush()
        sys.exit(subprocess.call([cli, "verify", "--builtin"]))


def main():
    if "--dxe-phase" in sys.argv:
        sys.exit(_print_dxe_phase())
    if "--reapply-pl" in sys.argv:
        print("Re-enable wake tuning in the dashboard to update the legacy scheduled task.")
        sys.exit(1)

    # Redirected output uses the code page of Windows, which may lack some characters.
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")

    json_mode = "--json" in sys.argv
    bench_only = "--bench-only" in sys.argv
    gpu_selector = _flag_value(sys.argv[1:], "--gpu")

    if json_mode or bench_only:
        if json_mode:
            sys.exit(_run_bench_only_json(gpu_selector))
        _enable_windows_ansi()
    else:
        _enable_windows_ansi()

    fw_str, fw_is_uefi = get_firmware_mode()
    wake_time = get_last_wake_time()
    s3_status = get_s3_armed_status()
    pl_info, clk_info = get_tuning_info(0)

    try:
        global torch
        import torch
    except ImportError:
        _run_builtin_check()
        (bar1, fb, rebar_active), (gen_max, width_max, is_throttled) = get_gpu_snapshot(0)
        _print_system_header(fw_str, s3_status, pl_info, clk_info, wake_time)
        if rebar_active is True:
            print(f"  * Resizable BAR      : {C_GREEN}[OK] ENABLED (BAR1: {bar1} MiB / VRAM: {fb} MiB){C_RESET}")
        elif rebar_active is False:
            print(f"  * Resizable BAR      : {C_RED_BOLD}[!] DISABLED (BAR1: {bar1} MiB restricted) -> Turn ON in BIOS!{C_RESET}")
        else:
            print(f"  * Resizable BAR      : Undetected (BAR1: {bar1 if bar1 else 'N/A'})")
        if gen_max and width_max:
            if is_throttled:
                print(f"  * PCIe Slot Link     : {C_RED_BOLD}[!] THROTTLED: Gen{gen_max} x{width_max} (Riser or Slot Bottleneck!){C_RESET}")
            else:
                print(f"  * PCIe Slot Link     : {C_GREEN}[OK] Gen{gen_max} x{width_max} (Full Bandwidth){C_RESET}")
        guide = get_torch_install_guidance()
        print("-" * 72)
        print(f"  [INFO] PyTorch with CUDA is required for the live TFLOPS compute test (Python {guide['python_version']}).")
        print("  To install PyTorch with CUDA support, run:")
        print(f"    {guide['command']}")
        if guide["note"]:
            print(f"  [!] Note: {guide['note']}")
        boot = s3_status.get("boot_result") if isinstance(s3_status.get("boot_result"), dict) else get_boot_result()
        lang = detect_system_language()
        print("-" * 72)
        print(f"  RESULT: {build_result_sentence([], boot, lang)}")
        print(f"  {t(lang, 'result_torch')}")
        print("=" * 72)
        if boot["code"] in BOOT_NOT_UNLOCKED_CODES:
            sys.exit(1)
        if boot["code"] in ("UNKNOWN", "FAST_BOOT"):
            sys.exit(2)
        sys.exit(0)

    if not torch.cuda.is_available():
        try:
            run_builtin_speed_test()
        except RuntimeError:
            pass  # The driver does not work either, so explain that below.
        else:
            _run_builtin_check()
        guide = get_torch_install_guidance(force_reinstall=True)
        print("=" * 72)
        print("  [ERROR] CUDA is not available. NVIDIA driver could not be contacted.")
        print("=" * 72)
        print("  DIAGNOSIS & TROUBLESHOOTING:")
        print("  1. Check Windows Device Manager (Win + X -> Device Manager -> Display adapters):")
        print("     - If your GPU shows Error Code 43 or 'Microsoft Basic Display Adapter':")
        print("       1) Ensure BIOS CSM is [Disabled] (pure UEFI mode; Win + R -> msinfo32 -> BIOS Mode: UEFI).")
        print("       2) On Turing (RTX 20 / CMP 40HX): open Universal-GPU-Unlock.exe and switch the RTX 20 setting on (EnableGpuFirmware = 1)")
        print("          and reboot cleanly; legacy CPU-RM hits Error Code 43 after a v2.1.5+ Turing unlock.")
        print("  2. If your NVIDIA GeForce GPU is working normally in Device Manager:")
        print("     - PyTorch in this Python environment is running on a CPU-only wheel.")
        print(f"     - Reinstall PyTorch with native CUDA support (Python {guide['python_version']}):")
        print(f"       {guide['command']}")
        if guide["note"]:
            print(f"     - Note: {guide['note']}")
        print("=" * 72)
        sys.exit(2)

    dev_count = torch.cuda.device_count()
    gpu_uuid = cuda_gpu_uuid(torch.cuda.get_device_properties(0)) if dev_count else None
    if gpu_uuid:
        pl_info, clk_info = get_tuning_info(gpu_uuid)
    elif dev_count == 0:
        pl_info, clk_info = get_tuning_info(None)

    _print_system_header(fw_str, s3_status, pl_info, clk_info, wake_time)
    print(f"  * NVIDIA CUDA GPUs   : {dev_count} device(s) detected")
    print("-" * 72)

    selected_indices = [
        i
        for i in range(dev_count)
        if _matches_gpu_selector(i, torch.cuda.get_device_properties(i), gpu_selector)
    ]
    if not selected_indices:
        print(f"  {C_RED_BOLD}[ERROR] No matching CUDA GPU found for selector '{gpu_selector}'.{C_RESET}")
        sys.exit(1)

    results = []
    for pos, i in enumerate(selected_indices):
        if pos > 0:
            print("\n" + "=" * 72)
        res = evaluate_gpu(i, len(selected_indices), fw_str)
        results.append(res)

    supported_results = [r for r in results if r.get("status_code") != "NO_TENSOR_CORES"]
    all_unlocked = bool(supported_results) and all(r["is_unlocked"] for r in supported_results)

    if dev_count > 1:
        print("\n" + "=" * 72)
        print("  MULTI-GPU SYSTEM STATUS SUMMARY:")
        print("-" * 72)
        for res in results:
            sc = res.get("status_code")
            label = get_quick_check_badge_tag(sc, res["is_unlocked"])
            if sc == "UNLOCKED":
                tag = f"{C_GREEN}[{label}]{C_RESET}"
            elif sc == "NO_TENSOR_CORES":
                tag = f"{C_CYAN}[SKIPPED - NO TENSOR CORES]{C_RESET}"
            elif sc in ("UNLOCKED_LOW_TFLOPS", "UNLOCKED_UNDER_LOAD", "EXTERNAL_LOAD", "TURING_UNVERIFIED", "BF16_UNVERIFIED"):
                tag = f"{C_YELLOW}[{label.replace('_', ' ')}]{C_RESET}"
            else:
                tag = f"{C_RED_BOLD}[{label}]{C_RESET}"
            print(f"  * GPU {res['dev_idx']} [{res['name']}]: {res['tflops']:.1f} TFLOPS  {tag}")
        print("-" * 72)
        if all_unlocked:
            skipped_cnt = len(results) - len(supported_results)
            skip_note = f" ({skipped_cnt} skipped: no Tensor Cores)" if skipped_cnt else ""
            print(f"  {C_GREEN_BOLD}OVERALL STATUS: ALL {len(supported_results)} SUPPORTED GPU(S) FULLY UNLOCKED!{skip_note}{C_RESET}")
        else:
            unlocked_num = sum(1 for r in supported_results if r["is_unlocked"])
            print(f"  {C_YELLOW}OVERALL STATUS: {unlocked_num} of {len(supported_results) or dev_count} supported GPU(s) verified unlocked.{C_RESET}")

    # Build clipboard summary badge
    summary_badge = build_quick_check_summary_badge(results, fw_str)

    print("-" * 72)
    if copy_to_clipboard(summary_badge):
        print(f"  {C_CYAN}[+] Result badge copied to clipboard! Ready to paste into GitHub / Reddit:{C_RESET}")
        print(f"      {summary_badge}")
    else:
        print(f"  {C_CYAN}Summary: {summary_badge}{C_RESET}")

    print("-" * 72)
    sentence = build_result_sentence([r.get("status_code") for r in results], get_boot_result(), detect_system_language())
    color = C_GREEN_BOLD if sentence.startswith("UNLOCKED") else (C_YELLOW if sentence.startswith("NOT SURE") else C_RED_BOLD)
    print(f"  {color}RESULT: {sentence}{C_RESET}")
    number = re.search(r"\((E\d\d)\)", sentence)
    if number:
        print(f"  {number[1]}: https://brightraider.github.io/universal-gpu-unlock/#{number[1]}")
    print("=" * 72)
    sys.exit(0 if all_unlocked else 1)

if __name__ == "__main__":
    main()
