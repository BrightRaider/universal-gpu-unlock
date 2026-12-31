"""Tensor benchmark, expected TFLOPS per card and the unlock verdict.

Shared by quick_check.py and the Dashboard.

SPDX-License-Identifier: GPL-2.0-only
"""
import sys
from contextlib import nullcontext

import gu_boot_logs
import gu_cli
import gu_gpu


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
    "4070": {"min_unlocked": 78.0, "threshold": 72.0, "stock_typical": 58.0},  # refs #47: stock 64.9 -> 88.6 FP16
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
    # #125, AD106M at 30 W. Provisional laptop thresholds pending a paired measurement.
    "3050 a laptop": {"min_unlocked": 22.0, "threshold": 18.0, "stock_typical": 13.6},
    "3050 a mobile": {"min_unlocked": 22.0, "threshold": 18.0, "stock_typical": 13.6},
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
    if gpu_name and gu_gpu.is_gtx16_no_tensor(gpu_name):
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
    util_info = gu_gpu.get_gpu_utilization(gu_gpu.cuda_gpu_uuid(props))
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

    latest_log = gu_boot_logs.find_latest_run_log()
    gsp_enabled = gu_gpu.get_turing_gsp_enabled() if props.major == 7 else None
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


def run_builtin_speed_test(pci_bus_id=None):
    """Speed test of gpu-unlock.exe, which needs no PyTorch. pci_bus_id selects the card ("00000000:2D:00.0").

    matmul_tflops does the same job as benchmark_gemm and fits its results. tensor_tflops is close to the peak
    and reads higher, so programs show only its percent_of_peak.
    """
    _, report = gu_cli.run_cli_json(["speed"], timeout=90)
    report = report or {}
    gpus = report.get("gpus") or []
    if pci_bus_id:
        try:
            bus = int(str(pci_bus_id).split(":")[-2], 16)
        except (IndexError, ValueError):
            raise RuntimeError("The PCI bus could not be identified.") from None
        gpus = [g for g in gpus if g.get("pci_bus") == bus]
    if len(gpus) == 1:
        return gpus[0]
    if len(gpus) > 1:
        raise RuntimeError("Ambiguous GPU selection. Refresh the device list.")
    raise RuntimeError(report.get("error") or "gpu-unlock.exe could not measure this card.")


def get_quick_check_badge_tag(status_code, is_unlocked=False):
    """Map classify_unlock_status() codes to unambiguous CLI/clipboard badge labels."""
    if status_code in QUICK_CHECK_BADGE_TAGS:
        return QUICK_CHECK_BADGE_TAGS[status_code]
    return "UNLOCKED" if is_unlocked else "STOCK"


def build_quick_check_summary_badge(results, fw_str):
    """Build the single-line summary/clipboard badge without masking LOW_CLOCKS_OR_TDP."""
    if not results:
        return f"[UNKNOWN] No GPU results | BIOS: {fw_str}"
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
