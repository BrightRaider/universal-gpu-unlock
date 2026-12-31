"""Trilingual (EN / Simplified Chinese / DE) UI strings and config persistence for gpu_dashboard.py."""

import ctypes
import locale
import os

import gu_boot_logs
import gu_config
import gu_idle_guard

SUPPORTED_LANGUAGES = ("en", "zh", "de")
LANGUAGE_LABELS = {
    "en": "EN",
    "zh": "简体中文",
    "de": "DE",
}


def normalize_language(lang):
    """Normalize a language code or locale string into 'en', 'zh', or 'de'."""
    val = str(lang or "").strip().lower()
    if val.startswith("zh") or "chinese" in val or "简体" in val:
        return "zh"
    if val.startswith("de") or "german" in val or "deutsch" in val:
        return "de"
    if val in SUPPORTED_LANGUAGES:
        return val
    return "en"


def detect_system_language():
    """Detect the default Windows/OS UI language (falling back to English)."""
    if os.name == "nt":
        try:
            lang_id = ctypes.windll.kernel32.GetUserDefaultUILanguage()
            primary = lang_id & 0x3FF
            if primary == 0x04:  # LANG_CHINESE
                return "zh"
            if primary == 0x07:  # LANG_GERMAN
                return "de"
        except Exception:
            pass
    try:
        loc, _ = locale.getlocale()
        if loc:
            return normalize_language(loc)
    except Exception:
        pass
    return "en"


def load_saved_language():
    """Load persisted UI language from config.json, or detect from OS on first run."""
    try:
        cfg = gu_config.load_user_config()
        if isinstance(cfg, dict):
            ui_cfg = cfg.get("ui")
            if isinstance(ui_cfg, dict):
                raw = str(ui_cfg.get("language", "")).strip()
                if raw:
                    norm = normalize_language(raw)
                    if norm in SUPPORTED_LANGUAGES:
                        return norm
    except Exception:
        pass
    return detect_system_language()


def save_saved_language(lang, sync_boot=False):
    """Persist selected UI language into config.json under ui.language."""
    norm = normalize_language(lang)
    try:
        cfg = gu_config.load_user_config()
        if not isinstance(cfg, dict):
            cfg = {}
        ui_cfg = cfg.get("ui")
        if not isinstance(ui_cfg, dict):
            ui_cfg = {}
        ui_cfg["language"] = norm
        cfg["ui"] = ui_cfg
        gu_config.save_user_config(cfg)
        if sync_boot:
            gu_boot_logs.sync_boot_lang_cfg(norm)
    except Exception:
        pass
    return norm


def ui_font(lang, size, weight=None):
    """Return a clean Tkinter font tuple suitable for the active language."""
    if os.name == "nt":
        family = "Microsoft YaHei UI" if lang == "zh" else "Segoe UI"
    else:
        family = "Noto Sans CJK SC" if lang == "zh" else "TkDefaultFont"
    if weight:
        return (family, size, weight)
    return (family, size)


STRINGS = {
    "en": {
        "window_title": "Universal GPU Unlock - Status & Diagnostics",
        "header_title": "UNIVERSAL GPU UNLOCK DASHBOARD",
        "header_subtitle": "See if your card is unlocked, measure its speed and save power",
        "update_available": "New version {tag} is available. Click here to get it.",
        "active_device": "Card:",
        "card_hw_title": "YOUR GRAPHICS CARD",
        "hw_arch_vram": "Memory: {vram} | Type: {arch}",
        "gpu_not_detected": "No NVIDIA card found",
        "boot_yes": "Unlocked at this start: Yes",
        "boot_no": "Unlocked at this start: No",
        "boot_slept": "Unlocked at this start, but the PC slept since then. Restart to be safe",
        "boot_partial": "Only some GPUs succeeded at startup. Check each card.",
        "boot_unknown": "Unlocked at this start: Unknown (no log found)",
        "boot_fast_boot": "Unlocked at this start: Unknown. Fast Boot in the BIOS may skip the unlock",
        # Last line of the speed test. The first words stay English, see result_text() in logs.rs.
        "result_no_cli": "NOT SURE. bin\\gpu-unlock.exe is missing or blocked. Please extract the ZIP again.",
        "result_no_windows": "NOT SURE. The boot log can only be checked on Windows.",
        "result_gtx16": "NOT SUPPORTED. GTX 16 cards have no AI cores, so there is nothing to unlock.",
        "result_speed_test": "UNLOCKED. The speed test confirms it.",
        "result_stock_speed": "NOT UNLOCKED. The speed test shows normal factory speed. Open Universal-GPU-Unlock.exe and click the green button, or start from the USB stick and press U.",
        "result_stock_fast_boot": "NOT UNLOCKED. The speed test shows normal factory speed. If you use auto-unlock, Fast Boot in the BIOS probably skipped it: turn Fast Boot off in the BIOS and restart the PC.",
        "result_busy": "(Another program is using the card, so the speed test was not exact.)",
        "result_unsure": "(The speed test alone could not confirm it.)",
        "result_torch": "(PyTorch is only needed to measure the speed, not for the unlock.)",
        "card_s3_title": "AFTER SLEEP MODE",
        "fw_legacy_warn": "Old BIOS mode (CSM), see E18",
        "fw_csm_off": "BIOS: CSM is off",
        "fw_csm_on": "BIOS: CSM is on",
        "wake_label": "Last woken up: {wake}",
        "s3_label_armed": "Stays unlocked: Yes",
        "s3_label_s0ix": "Stays unlocked: Not always",
        "s3_label_s3_blocked": "Stays unlocked: Blocked",
        "s3_label_unverified": "Stays unlocked: Unknown",
        "s3_label_not_armed": "Stays unlocked: No",
        "s3_label_turing_nos3": "Stays unlocked: No (RTX 20)",
        "s3_detail_armed_log": "Confirmed by the log {log_name}",
        "s3_detail_armed_mem": "Confirmed by Windows",
        "s3_detail_s0ix": "Modern Standby (S0ix) instead of classic sleep (S3). Restart if slow after sleep",
        "s3_detail_s3_blocked": "Windows blocked classic sleep (S3) for now; restart the PC. If a restart does not help, S3 is turned off in the BIOS.",
        "s3_detail_unverified": "No log from this start was found",
        "s3_detail_inactive": "Not active on this start",
        "s3_detail_not_armed": "Press P or I in the boot menu to change this",
        "s3_detail_turing_nos3": "Restart after sleep",
        "s3_label_safeguard": "NOT UNLOCKED at this start",
        "s3_detail_safeguard": "The last start was interrupted. Restart the PC",
        "log_safeguard": "The last start was interrupted, so the unlock was skipped once to be safe. Restart the PC to unlock your card again.",
        "card_rebar_title": "RESIZABLE BAR (ReBAR)",
        "rebar_enabled": "On",
        "rebar_disabled": "Off",
        "rebar_undetected": "Unknown",
        "rebar_bar1_bios": "BAR1: {bar1} MiB. Enable Above 4G Decoding + ReBAR in BIOS (RTX 30 may need a VBIOS update)",
        "rebar_bar1_short": "BAR1: {bar1} MiB",
        "rebar_unavailable": "Could not be read",
        "bench_title": "SPEED TEST",
        "badge_ready": "READY",
        "badge_running": "MEASURING...",
        "bench_tflops_default_sub": "AI speed, higher is better",
        "speed_scope_tip": "Faster: image/video AI, training & LLM prompt reading (prefill). Single-chat token output stays near stock (VRAM-limited).",
        "bench_tflops_subtitle": "AI speed, higher is better (FP16{fmla_sub}{load_sub})",
        "bench_fmla_sub": " | FMLA32/16: {fmla:.2f}x",
        "bench_pre_load": " | Card was {util:.0f}% busy",
        "metric_fp16": "FP16 Tensor",
        "metric_bf16": "BF16 Tensor",
        "metric_tf32": "TF32 Tensor",
        "metric_fp32": "FP32 CUDA",
        "metric_tflops_ms": "{val:.1f} TFLOPS ({ms:.2f}ms)",
        "metric_tflops": "{val:.1f} TFLOPS",
        "na_value": "N/A",
        "only_pytorch": "only with PyTorch",
        "baseline_none": "No value to compare with yet. Measure once, then click 'Save to Compare'",
        "baseline_compared": "Compared with {value} from {ts}: {sign}{delta:.1f}%",
        "baseline_saved_only": "Value to compare: {value} ({ts})",
        "badge_status_unlocked": "STATUS: UNLOCKED",
        "badge_status_unlocked_load": "STATUS: UNLOCKED (CARD IS BUSY)",
        "badge_status_external_load": "STATUS: CARD IS BUSY ({util:.0f}%)",
        "badge_status_low_tflops": "STATUS: SLOWER THAN EXPECTED",
        "badge_status_turing_unverified": "STATUS: NOT CONFIRMED (RTX 20)",
        "badge_status_bf16_unverified": "STATUS: NOT CONFIRMED",
        "badge_status_rate_limited": "STATUS: NOT UNLOCKED",
        "badge_status_no_tensor": "STATUS: NOT SUPPORTED (GTX 16)",
        "badge_status_error": "THE TEST FAILED",
        "bench_verdict_unlocked": "Your card is unlocked. AI runs {ratio:.2f} times as fast as normal calculations.",
        "bench_verdict_unlocked_ext": " (The card was {util:.0f}% busy during the test.)",
        "bench_verdict_under_load": "Your card is unlocked, but {util:.0f}% busy with other programs. Close them to measure the full speed (FMLA {fmla:.2f}x).",
        "bench_verdict_external_load": "The card is {util:.0f}% busy. Close games and other programs, then measure again.",
        "bench_verdict_low_tflops": "It looks unlocked (FMLA {fmla:.2f}x), but {fp16:.1f} TFLOPS is less than the expected {thresh:.0f}. Check power limit and temperature.",
        "bench_verdict_turing_unverified": "{fp16:.1f} TFLOPS is normal factory speed (unlocked: more than {full:.0f}). Click 'RTX 20 Setup', restart, then start from the USB stick.",
        "bench_verdict_bf16_unverified": "{fp16:.1f} TFLOPS. This card is equally fast in this test with and without the unlock. Install a current PyTorch (with BF16) and measure again.",
        "bench_verdict_rate_limited": "Not unlocked: {fp16:.1f} TFLOPS. Unlocked it would be more than {thresh:.0f}. Start from the USB stick and press U.",
        "bench_verdict_no_tensor": "GTX 16 cards have no AI cores, so there is nothing to unlock.",
        "speed_subtitle": "AI cores at {percent:.0f}% (about 50% from the factory)",
        "speed_unlocked": "Your card is unlocked. It reaches {percent:.0f}% of the top speed of its AI cores. From the factory it is about 50%.",
        "speed_stock": "Not unlocked: {percent:.0f}% of the top speed of the AI cores. Open Universal-GPU-Unlock.exe and click the green button, or start from the USB stick and press U.",
        "speed_unsure": "The result is not clear, another program probably uses the card. Close games and other programs, then measure again.",
        "speed_busy": "The value is too low because another program probably uses the card. Close it, then measure again.",
        "bench_error_msg": "Error: {err}",
        "log_bench_init": "Getting ready to measure...",
        "log_cuda_unavail": "PyTorch cannot reach your NVIDIA card (CUDA is not available).",
        "log_torch_missing": "To measure the speed you need PyTorch (Python {py}). Install it with: {cmd}",
        "bench_step_fp16": "Measuring FP16 Tensor Cores on GPU {idx}...",
        "bench_step_fmla": "Measuring FMLA32/FMLA16 ratio on GPU {idx}...",
        "bench_step_bf16": "Measuring BF16 Tensor Cores on GPU {idx}...",
        "bench_step_tf32": "Measuring TF32 Tensor Cores on GPU {idx}...",
        "bench_step_fp32": "Measuring FP32 CUDA Control on GPU {idx}...",
        "pl_title": "POWER LIMIT (how much electricity the card may use)",
        "pl_querying": "Reading...",
        "pl_unavailable": "unavailable",
        "pl_locked_err": "The power limit of this card cannot be changed ({err})",
        "pl_preview_locked": "Locked",
        "pl_readout": "Limit: {cur_w} W | Now: {draw_txt} | Possible: {min_w}-{max_w} W (normal: {stock_w} W)",
        "pl_target": "{w} W ({pct}%)",
        "btn_apply_pl": "Apply",
        "btn_eco": "Save Power (~78%)",
        "btn_eco_w": "Save Power ({w} W)",
        "btn_stock": "Normal (100%)",
        "btn_stock_w": "Normal ({w} W)",
        "btn_max": "Maximum",
        "btn_max_w": "Maximum ({w} W)",
        "chk_wake_reapply": "Set again after sleep mode",
        "btn_ai_eff": "For AI",
        "btn_gaming_stock": "For Games / Normal",
        "tuning_title": "TUNING",
        "btn_tuning_advanced_show": "Advanced ▾",
        "btn_tuning_advanced_hide": "Advanced ▴",
        "pl_applying": "Setting the limit to {w} W. Please confirm the Windows question...",
        "pl_preset_applying": "Setting '{preset}'. Please confirm the Windows question...",
        "clk_title": "CLOCK LIMIT (saves power in AI work, almost as fast)",
        "clk_querying": "Reading...",
        "clk_unavailable": "The clock limit is not available ({err})",
        "clk_unsupported": "Unsupported",
        "clk_cap_locked": "Limit: {min_mhz}-{max_mhz} MHz",
        "clk_cap_unlocked": "Limit: none",
        "clk_sw_power_cap": " | Power limit reached",
        "clk_live_readout": "Now: {cur_txt} | {cap_txt} | Possible: {min_c}-{max_c} MHz{sw_cap_txt}",
        "clk_preview_max_eff": "{mhz} MHz (most economical)",
        "clk_preview_sweetspot": "{mhz} MHz (best balance)",
        "clk_preview_custom": "{mhz} MHz (your choice)",
        "btn_clk_reset": "Remove Limit",
        "btn_clk_apply": "Apply",
        "btn_clk_max_eff": "Economical (~2300)",
        "btn_clk_max_eff_val": "Economical ({mhz} MHz)",
        "btn_clk_sweetspot": "Balanced (~2450)",
        "btn_clk_sweetspot_val": "Balanced ({mhz} MHz)",
        "clk_tip": "Tip: for AI, 'Balanced' saves more power than a low power limit. Click 'Remove Limit' before you play games.",
        "clk_applying": "Limiting the clock to {mhz} MHz. Please confirm the Windows question...",
        "clk_resetting": "Removing the clock limit. Please confirm the Windows question...",
        "log_initial": "Click 'MEASURE SPEED' to see how fast your card is.",
        "btn_run_bench": "MEASURE SPEED",
        "btn_running_bench": "Measuring...",
        "btn_save_baseline": "Save to Compare",
        "btn_copy_result": "Copy Result",
        "log_result_copied": "Copied result summary to clipboard — ready to paste into Discord, Reddit or GitHub!",
        "btn_remove_auto": "Remove Auto-Unlock",
        "confirm_remove_auto_title": "Remove automatic unlock?",
        "confirm_remove_auto_body": "This removes the automatic boot unlock from this PC and cleans up its internal files. Your Windows installation and GPU stay untouched.",
        "log_remove_auto_ok": "Automatic unlock removed. Restart once to return to stock.",
        "log_remove_auto_err": "Could not remove automatic unlock ({err}).",
        "eff_tip_unlocked": " Tip: Click 'For AI' below to run cooler and quieter with almost the same AI speed.",
        "footer_brand": "Universal GPU Unlock by BrightRaider",
        "footer_brightraider": "Gaming Display / FPS: BrightRaider",
        "footer_pbostudio": "Ryzen OC: CoreCurve",
        "btn_refresh": "Refresh",
        "btn_guard_active": "Idle Guard: ON",
        "btn_guard_active_battery": "Idle Guard: ON (BATTERY!)",
        "btn_guard_default": "Idle Guard: OFF",
        "btn_guard_partial": "Idle Guard: PARTIAL",
        "guard_mobile_protected": "Idle Guard is on: the card stays unlocked when idle. Switch it off on battery (it blocks 0 W power saving)",
        "guard_mobile_battery_warn": "⚠ On battery ({pwr}): Idle Guard uses extra power (blocks 0 W). Better switch it off",
        "guard_mobile_partial": "Idle Guard is partially active. Check the power plan and apply again.",
        "guard_mobile_unprotected": "Laptop: switch on Idle Guard when plugged in, so the card stays unlocked when idle",
        "btn_devmgmt": "Device Manager",
        "btn_msinfo": "System Info",
        "utils_title": " More Tools ",
        "btn_settings": "Settings",
        "btn_export_log": "Save Log for Help",
        "btn_exporting_log": "Saving...",
        "btn_usb_setup": "Set Up / Update USB Stick",
        "log_baseline_saved": "Saved. The next test is compared with this value.",
        "log_not_found": "Not found: {rel_path}",
        "log_cli_missing": "gpu-unlock.exe is missing. Your antivirus may have removed it. Please extract the ZIP again.",
        "log_export_searching": "Looking for log files on the USB stick and on this PC...",
        "log_guard_applying": "Changing Idle Guard...",
        "log_guard_enabled_mobile": "Idle Guard is on. On battery, switch it off again, because it uses more power.",
        "log_guard_enabled": "Idle Guard is on.",
        "log_guard_disabled": "Idle Guard is off. The card can save power again.",
        "log_guard_failed": "Idle Guard could not be changed: {err}",
        "log_refreshed": "Updated.",
        "log_wake_auto_refresh": "The PC woke up from sleep mode. The display was updated.",
        "log_lang_switched": "UI language set to {label}.",
    },
    "zh": {
        "window_title": "Universal GPU Unlock 控制台 - 状态与诊断",
        "header_title": "通用 GPU 解锁控制台",
        "header_subtitle": "查看显卡是否已解锁、测试速度、降低功耗",
        "update_available": "有新版本 {tag}。点击这里获取。",
        "active_device": "显卡:",
        "card_hw_title": "你的显卡",
        "hw_arch_vram": "显存: {vram} | 架构: {arch}",
        "gpu_not_detected": "未找到 NVIDIA 显卡",
        "boot_yes": "本次启动已解锁: 是",
        "boot_no": "本次启动已解锁: 否",
        "boot_slept": "本次启动已解锁，但之后电脑睡眠过，建议重启",
        "boot_partial": "仅部分显卡启动成功。请逐个检查。",
        "boot_unknown": "本次启动已解锁: 未知 (未找到日志)",
        "boot_fast_boot": "本次启动已解锁: 未知。BIOS 中的 Fast Boot 可能跳过了解锁",
        "result_no_cli": "NOT SURE. bin\\gpu-unlock.exe 缺失或被阻止。请重新解压 ZIP。",
        "result_no_windows": "NOT SURE. 启动日志只能在 Windows 上检查。",
        "result_gtx16": "NOT SUPPORTED. GTX 16 显卡没有 AI 核心，因此没有可解锁的内容。",
        "result_speed_test": "UNLOCKED. 速度测试已确认。",
        "result_stock_speed": "NOT UNLOCKED. 速度测试显示为原厂速度。请打开 Universal-GPU-Unlock.exe 并点击绿色按钮，或从 U 盘启动并按 U。",
        "result_stock_fast_boot": "NOT UNLOCKED. 速度测试显示为原厂速度。如果你使用自动解锁，可能是 BIOS 中的 Fast Boot 跳过了它：请在 BIOS 中关闭 Fast Boot，然后重启电脑。",
        "result_busy": "（其他程序正在使用显卡，因此速度测试不够准确。）",
        "result_unsure": "（仅凭速度测试无法确认。）",
        "result_torch": "（PyTorch 仅用于测速，解锁不需要它。）",
        "card_s3_title": "睡眠之后",
        "fw_legacy_warn": "旧的 BIOS 模式（CSM），见 E18",
        "fw_csm_off": "BIOS: CSM 已关闭",
        "fw_csm_on": "BIOS: CSM 已开启",
        "wake_label": "上次唤醒: {wake}",
        "s3_label_armed": "保持解锁: 是",
        "s3_label_s0ix": "保持解锁: 不一定",
        "s3_label_s3_blocked": "保持解锁: 暂时受阻",
        "s3_label_unverified": "保持解锁: 未知",
        "s3_label_not_armed": "保持解锁: 否",
        "s3_label_turing_nos3": "保持解锁: 否 (RTX 20)",
        "s3_detail_armed_log": "已由日志 {log_name} 确认",
        "s3_detail_armed_mem": "已由 Windows 确认",
        "s3_detail_s0ix": "现代待机 (S0ix)，非传统睡眠 (S3)。睡眠后变慢请重启",
        "s3_detail_s3_blocked": "Windows 暂时阻止了传统睡眠 (S3)，请重启电脑。如果重启无效，说明 BIOS 中已关闭传统睡眠模式（S3）。",
        "s3_detail_unverified": "未找到本次启动的日志",
        "s3_detail_inactive": "本次启动未启用",
        "s3_detail_not_armed": "在启动菜单中按 P 或 I 可更改",
        "s3_detail_turing_nos3": "睡眠后请重启",
        "s3_label_safeguard": "本次启动未解锁",
        "s3_detail_safeguard": "上次启动被中断，请重启电脑",
        "log_safeguard": "上次启动被中断，为安全起见跳过了一次解锁。重启电脑即可重新解锁。",
        "card_rebar_title": "RESIZABLE BAR (显存直连)",
        "rebar_enabled": "已开启",
        "rebar_disabled": "未开启",
        "rebar_undetected": "未知",
        "rebar_bar1_bios": "BAR1: {bar1} MiB。请在 BIOS 开启 Above 4G Decoding + ReBAR（RTX 30 可能需要更新 VBIOS）",
        "rebar_bar1_short": "BAR1: {bar1} MiB",
        "rebar_unavailable": "无法读取",
        "bench_title": "速度测试",
        "badge_ready": "准备就绪",
        "badge_running": "测试中...",
        "bench_tflops_default_sub": "AI 速度，越高越好",
        "speed_scope_tip": "提速场景：图像/视频 AI、训练和 LLM 提示词读取（Prefill）。单人对话逐字输出受显存带宽限制，基本保持原速。",
        "bench_tflops_subtitle": "AI 速度，越高越好 (FP16{fmla_sub}{load_sub})",
        "bench_fmla_sub": " | FMLA32/16: {fmla:.2f}x",
        "bench_pre_load": " | 显卡占用 {util:.0f}%",
        "metric_fp16": "FP16 Tensor",
        "metric_bf16": "BF16 Tensor",
        "metric_tf32": "TF32 Tensor",
        "metric_fp32": "FP32 CUDA",
        "metric_tflops_ms": "{val:.1f} TFLOPS ({ms:.2f}ms)",
        "metric_tflops": "{val:.1f} TFLOPS",
        "na_value": "不可用",
        "only_pytorch": "仅 PyTorch 可测",
        "baseline_none": "还没有对比值。先测试一次，再点击“保存对比值”",
        "baseline_compared": "与 {ts} 的 {value} 相比: {sign}{delta:.1f}%",
        "baseline_saved_only": "对比值: {value} ({ts})",
        "badge_status_unlocked": "状态: 已解锁",
        "badge_status_unlocked_load": "状态: 已解锁 (显卡占用中)",
        "badge_status_external_load": "状态: 显卡占用中 ({util:.0f}%)",
        "badge_status_low_tflops": "状态: 低于预期速度",
        "badge_status_turing_unverified": "状态: 未确认 (RTX 20)",
        "badge_status_bf16_unverified": "状态: 未确认",
        "badge_status_rate_limited": "状态: 未解锁",
        "badge_status_no_tensor": "状态: 不支持 (GTX 16)",
        "badge_status_error": "测试失败",
        "bench_verdict_unlocked": "显卡已解锁。AI 计算速度是普通计算的 {ratio:.2f} 倍。",
        "bench_verdict_unlocked_ext": " (测试时显卡占用 {util:.0f}%。)",
        "bench_verdict_under_load": "显卡已解锁，但被其他程序占用 {util:.0f}%。关闭它们后可测得全速 (FMLA {fmla:.2f}x)。",
        "bench_verdict_external_load": "显卡占用 {util:.0f}%。请关闭游戏和其他程序后重新测试。",
        "bench_verdict_low_tflops": "看起来已解锁 (FMLA {fmla:.2f}x)，但 {fp16:.1f} TFLOPS 低于预期的 {thresh:.0f}。请检查功耗限制和温度。",
        "bench_verdict_turing_unverified": "{fp16:.1f} TFLOPS 是出厂速度 (解锁后应高于 {full:.0f})。请点击“RTX 20 设置”，重启后从 U 盘启动。",
        "bench_verdict_bf16_unverified": "{fp16:.1f} TFLOPS。此显卡在该项测试中解锁前后速度相同。请安装支持 BF16 的新版 PyTorch 后重新测试。",
        "bench_verdict_rate_limited": "未解锁: {fp16:.1f} TFLOPS。解锁后应高于 {thresh:.0f}。请从 U 盘启动并按 U。",
        "bench_verdict_no_tensor": "GTX 16 显卡没有 AI 核心，所以没有可解锁的内容。",
        "speed_subtitle": "AI 核心达到 {percent:.0f}%（出厂状态约为 50%）",
        "speed_unlocked": "显卡已解锁。达到 AI 核心最高速度的 {percent:.0f}%，出厂状态约为 50%。",
        "speed_stock": "未解锁：仅达到 AI 核心最高速度的 {percent:.0f}%。请打开 Universal-GPU-Unlock.exe 并点击绿色按钮，或从 U 盘启动并按 U。",
        "speed_unsure": "结果不明确，可能有其他程序正在使用显卡。请关闭游戏和其他程序后重新测速。",
        "speed_busy": "数值偏低，可能有其他程序正在使用显卡。请关闭它后重新测速。",
        "bench_error_msg": "错误: {err}",
        "log_bench_init": "正在准备测试...",
        "log_cuda_unavail": "PyTorch 无法访问 NVIDIA 显卡 (CUDA 不可用)。",
        "log_torch_missing": "测试速度需要 PyTorch (Python {py})。安装命令: {cmd}",
        "bench_step_fp16": "正在测试 GPU {idx} 的 FP16 Tensor Core...",
        "bench_step_fmla": "正在测试 GPU {idx} 的 FMLA32/FMLA16 比值...",
        "bench_step_bf16": "正在测试 GPU {idx} 的 BF16 Tensor Core...",
        "bench_step_tf32": "正在测试 GPU {idx} 的 TF32 Tensor Core...",
        "bench_step_fp32": "正在测试 GPU {idx} 的 FP32 CUDA 对照性能...",
        "pl_title": "功耗限制 (显卡最多使用多少电)",
        "pl_querying": "正在读取...",
        "pl_unavailable": "不可用",
        "pl_locked_err": "此显卡的功耗限制无法更改 ({err})",
        "pl_preview_locked": "已锁定",
        "pl_readout": "限制: {cur_w} W | 当前: {draw_txt} | 范围: {min_w}-{max_w} W (默认: {stock_w} W)",
        "pl_target": "{w} W ({pct}%)",
        "btn_apply_pl": "应用",
        "btn_eco": "省电 (~78%)",
        "btn_eco_w": "省电 ({w} W)",
        "btn_stock": "默认 (100%)",
        "btn_stock_w": "默认 ({w} W)",
        "btn_max": "最大",
        "btn_max_w": "最大 ({w} W)",
        "chk_wake_reapply": "睡眠后重新应用",
        "btn_ai_eff": "AI 模式",
        "btn_gaming_stock": "游戏 / 默认",
        "tuning_title": "调节选项",
        "btn_tuning_advanced_show": "高级 ▾",
        "btn_tuning_advanced_hide": "高级 ▴",
        "pl_applying": "正在设置为 {w} W，请在 Windows 提示中确认...",
        "pl_preset_applying": "正在设置“{preset}”，请在 Windows 提示中确认...",
        "clk_title": "频率限制 (AI 工作更省电，速度几乎不变)",
        "clk_querying": "正在读取...",
        "clk_unavailable": "频率限制不可用 ({err})",
        "clk_unsupported": "不支持",
        "clk_cap_locked": "限制: {min_mhz}-{max_mhz} MHz",
        "clk_cap_unlocked": "限制: 无",
        "clk_sw_power_cap": " | 已达功耗上限",
        "clk_live_readout": "当前: {cur_txt} | {cap_txt} | 范围: {min_c}-{max_c} MHz{sw_cap_txt}",
        "clk_preview_max_eff": "{mhz} MHz (最省电)",
        "clk_preview_sweetspot": "{mhz} MHz (最佳平衡)",
        "clk_preview_custom": "{mhz} MHz (自定义)",
        "btn_clk_reset": "取消限制",
        "btn_clk_apply": "应用",
        "btn_clk_max_eff": "最省电 (~2300)",
        "btn_clk_max_eff_val": "最省电 ({mhz} MHz)",
        "btn_clk_sweetspot": "平衡 (~2450)",
        "btn_clk_sweetspot_val": "平衡 ({mhz} MHz)",
        "clk_tip": "提示: 跑 AI 时，“平衡”比降低功耗限制更省电。玩游戏前请点击“取消限制”。",
        "clk_applying": "正在将频率限制为 {mhz} MHz，请在 Windows 提示中确认...",
        "clk_resetting": "正在取消频率限制，请在 Windows 提示中确认...",
        "log_initial": "点击“测试速度”，看看你的显卡有多快。",
        "btn_run_bench": "测试速度",
        "btn_running_bench": "测试中...",
        "btn_save_baseline": "保存对比值",
        "btn_copy_result": "复制结果",
        "log_result_copied": "已复制结果摘要，可直接粘贴到 Discord、Reddit 或 GitHub！",
        "btn_remove_auto": "移除自动解锁",
        "confirm_remove_auto_title": "移除自动解锁？",
        "confirm_remove_auto_body": "这会移除本机的自动启动解锁并清理其内部文件。Windows 系统与显卡不会受影响。",
        "log_remove_auto_ok": "自动解锁已移除，重启一次即可恢复默认。",
        "log_remove_auto_err": "无法移除自动解锁（{err}）。",
        "eff_tip_unlocked": " 提示：点击下方“AI 模式”可在几乎相同速度下更凉快、更省电。",
        "footer_brand": "Universal GPU Unlock by BrightRaider",
        "footer_brightraider": "游戏显示 / 帧率：BrightRaider",
        "footer_pbostudio": "锐龙超频：CoreCurve",
        "btn_refresh": "刷新",
        "btn_guard_active": "Idle Guard: 已开启",
        "btn_guard_active_battery": "Idle Guard: 已开启 (电池!)",
        "btn_guard_default": "Idle Guard: 已关闭",
        "btn_guard_partial": "Idle Guard: 部分生效",
        "guard_mobile_protected": "Idle Guard 已开启: 空闲时保持解锁。使用电池时请关闭 (会阻止 0 W 省电)",
        "guard_mobile_battery_warn": "⚠ 使用电池 ({pwr}): Idle Guard 会更耗电 (阻止 0 W)，建议关闭",
        "guard_mobile_partial": "Idle Guard 仅部分生效，请检查电源计划并重新启用。",
        "guard_mobile_unprotected": "笔记本: 插电时请开启 Idle Guard，空闲时才能保持解锁",
        "btn_devmgmt": "设备管理器",
        "btn_msinfo": "系统信息",
        "utils_title": " 更多工具 ",
        "btn_settings": "设置",
        "btn_export_log": "保存日志",
        "btn_exporting_log": "正在保存...",
        "btn_usb_setup": "制作 / 更新 U 盘",
        "log_baseline_saved": "已保存。下次测试将与该值对比。",
        "log_not_found": "未找到文件: {rel_path}",
        "log_cli_missing": "缺少 gpu-unlock.exe，可能被杀毒软件删除。请重新解压 ZIP。",
        "log_export_searching": "正在 U 盘和本机上查找日志...",
        "log_guard_applying": "正在更改 Idle Guard...",
        "log_guard_enabled_mobile": "Idle Guard 已开启。使用电池时请关闭，因为会更耗电。",
        "log_guard_enabled": "Idle Guard 已开启。",
        "log_guard_disabled": "Idle Guard 已关闭，显卡可以正常省电。",
        "log_guard_failed": "无法更改 Idle Guard: {err}",
        "log_refreshed": "已刷新。",
        "log_wake_auto_refresh": "电脑已从睡眠中唤醒，显示已更新。",
        "log_lang_switched": "界面语言已切换为 {label}。",
    },
    "de": {
        "window_title": "Universal GPU Unlock - Status & Diagnose",
        "header_title": "UNIVERSAL GPU UNLOCK DASHBOARD",
        "header_subtitle": "Sieh, ob deine Karte entsperrt ist, miss das Tempo und spare Strom",
        "update_available": "Neue Version {tag} ist da. Klicke hier, um sie zu holen.",
        "active_device": "Karte:",
        "card_hw_title": "DEINE GRAFIKKARTE",
        "hw_arch_vram": "Speicher: {vram} | Typ: {arch}",
        "gpu_not_detected": "Keine NVIDIA-Karte gefunden",
        "boot_yes": "Bei diesem Start entsperrt: Ja",
        "boot_no": "Bei diesem Start entsperrt: Nein",
        "boot_slept": "Entsperrt, aber der PC war seitdem im Standby. Starte sicherheitshalber neu",
        "boot_partial": "Nur ein Teil der GPUs war beim Start erfolgreich. Prüfe jede Karte.",
        "boot_unknown": "Bei diesem Start entsperrt: Unbekannt (kein Log)",
        "boot_fast_boot": "Entsperrt: Unbekannt. Vielleicht überspringt Fast Boot im BIOS den Unlock",
        "result_no_cli": "NOT SURE. bin\\gpu-unlock.exe fehlt oder ist blockiert. Bitte entpacke das ZIP noch einmal.",
        "result_no_windows": "NOT SURE. Das Boot-Log lässt sich nur unter Windows prüfen.",
        "result_gtx16": "NOT SUPPORTED. GTX-16-Karten haben keine KI-Kerne, deshalb gibt es nichts zu entsperren.",
        "result_speed_test": "UNLOCKED. Der Geschwindigkeitstest bestätigt es.",
        "result_stock_speed": "NOT UNLOCKED. Der Geschwindigkeitstest zeigt das normale Werkstempo. Öffne Universal-GPU-Unlock.exe und klicke auf den grünen Knopf, oder starte vom USB-Stick und drücke U.",
        "result_stock_fast_boot": "NOT UNLOCKED. Der Geschwindigkeitstest zeigt das normale Werkstempo. Nutzt du den automatischen Unlock, hat ihn vermutlich Fast Boot im BIOS übersprungen: Schalte Fast Boot im BIOS aus und starte den PC neu.",
        "result_busy": "(Ein anderes Programm nutzt gerade die Karte, deshalb war der Geschwindigkeitstest ungenau.)",
        "result_unsure": "(Der Geschwindigkeitstest allein konnte es nicht bestätigen.)",
        "result_torch": "(PyTorch brauchst du nur, um die Geschwindigkeit zu messen, nicht für die Entsperrung.)",
        "card_s3_title": "NACH DEM STANDBY",
        "fw_legacy_warn": "Alter BIOS-Modus (CSM), siehe E18",
        "fw_csm_off": "BIOS: CSM ist aus",
        "fw_csm_on": "BIOS: CSM ist an",
        "wake_label": "Zuletzt aufgewacht: {wake}",
        "s3_label_armed": "Bleibt entsperrt: Ja",
        "s3_label_s0ix": "Bleibt entsperrt: Nicht immer",
        "s3_label_s3_blocked": "Bleibt entsperrt: Blockiert",
        "s3_label_unverified": "Bleibt entsperrt: Unbekannt",
        "s3_label_not_armed": "Bleibt entsperrt: Nein",
        "s3_label_turing_nos3": "Bleibt entsperrt: Nein (RTX 20)",
        "s3_detail_armed_log": "Bestätigt durch das Log {log_name}",
        "s3_detail_armed_mem": "Bestätigt durch Windows",
        "s3_detail_s0ix": "Modern Standby (S0ix) statt klassischem Standby (S3). Danach evtl. neu starten",
        "s3_detail_s3_blocked": "Windows blockiert den klassischen Standby (S3); PC neu starten. Hilft ein Neustart nicht, ist der Energiesparmodus (S3) im BIOS ausgeschaltet.",
        "s3_detail_unverified": "Kein Log von diesem Start gefunden",
        "s3_detail_inactive": "Bei diesem Start nicht aktiv",
        "s3_detail_not_armed": "Ändern: im Boot-Menü P oder I drücken",
        "s3_detail_turing_nos3": "Nach dem Standby neu starten",
        "s3_label_safeguard": "Bei diesem Start NICHT ENTSPERRT",
        "s3_detail_safeguard": "Der letzte Start wurde unterbrochen. Starte den PC neu",
        "log_safeguard": "Der letzte Start wurde unterbrochen. Deshalb wurde das Entsperren einmal übersprungen. Starte den PC neu, dann ist deine Karte wieder entsperrt.",
        "card_rebar_title": "RESIZABLE BAR (ReBAR)",
        "rebar_enabled": "An",
        "rebar_disabled": "Aus",
        "rebar_undetected": "Unbekannt",
        "rebar_bar1_bios": "BAR1: {bar1} MiB. Im BIOS Above 4G Decoding + ReBAR aktivieren (RTX 30 evtl. mit VBIOS-Update)",
        "rebar_bar1_short": "BAR1: {bar1} MiB",
        "rebar_unavailable": "Konnte nicht gelesen werden",
        "bench_title": "TEMPO-TEST",
        "badge_ready": "BEREIT",
        "badge_running": "MISST...",
        "bench_tflops_default_sub": "KI-Tempo, höher ist besser",
        "speed_scope_tip": "Schneller: Bild-/Video-KI, Training & LLM-Prompt-Lesen (Prefill). Einzelne Chat-Tokens bleiben nah am Werkstempo (VRAM-Limit).",
        "bench_tflops_subtitle": "KI-Tempo, höher ist besser (FP16{fmla_sub}{load_sub})",
        "bench_fmla_sub": " | FMLA32/16: {fmla:.2f}x",
        "bench_pre_load": " | Karte war zu {util:.0f}% belegt",
        "metric_fp16": "FP16 Tensor",
        "metric_bf16": "BF16 Tensor",
        "metric_tf32": "TF32 Tensor",
        "metric_fp32": "FP32 CUDA",
        "metric_tflops_ms": "{val:.1f} TFLOPS ({ms:.2f}ms)",
        "metric_tflops": "{val:.1f} TFLOPS",
        "na_value": "N/V",
        "only_pytorch": "nur mit PyTorch",
        "baseline_none": "Noch kein Vergleichswert. Einmal messen, dann 'Zum Vergleich merken'",
        "baseline_compared": "Verglichen mit {value} vom {ts}: {sign}{delta:.1f}%",
        "baseline_saved_only": "Vergleichswert: {value} ({ts})",
        "badge_status_unlocked": "STATUS: ENTSPERRT",
        "badge_status_unlocked_load": "STATUS: ENTSPERRT (KARTE BELEGT)",
        "badge_status_external_load": "STATUS: KARTE BELEGT ({util:.0f}%)",
        "badge_status_low_tflops": "STATUS: LANGSAMER ALS ERWARTET",
        "badge_status_turing_unverified": "STATUS: NICHT BESTÄTIGT (RTX 20)",
        "badge_status_bf16_unverified": "STATUS: NICHT BESTÄTIGT",
        "badge_status_rate_limited": "STATUS: NICHT ENTSPERRT",
        "badge_status_no_tensor": "STATUS: GEHT NICHT (GTX 16)",
        "badge_status_error": "TEST FEHLGESCHLAGEN",
        "bench_verdict_unlocked": "Deine Karte ist entsperrt. KI läuft {ratio:.2f}-mal so schnell wie normale Berechnungen.",
        "bench_verdict_unlocked_ext": " (Die Karte war beim Test zu {util:.0f}% belegt.)",
        "bench_verdict_under_load": "Deine Karte ist entsperrt, aber zu {util:.0f}% belegt. Schließe andere Programme, um das volle Tempo zu messen (FMLA {fmla:.2f}x).",
        "bench_verdict_external_load": "Die Karte ist zu {util:.0f}% belegt. Schließe Spiele und andere Programme und miss noch einmal.",
        "bench_verdict_low_tflops": "Sieht entsperrt aus (FMLA {fmla:.2f}x), aber {fp16:.1f} TFLOPS sind weniger als die erwarteten {thresh:.0f}. Prüfe Stromlimit und Temperatur.",
        "bench_verdict_turing_unverified": "{fp16:.1f} TFLOPS sind das normale Werkstempo (entsperrt: mehr als {full:.0f}). Klicke 'RTX 20 einrichten', starte neu und dann vom USB-Stick.",
        "bench_verdict_bf16_unverified": "{fp16:.1f} TFLOPS. In diesem Test ist deine Karte mit und ohne Entsperrung gleich schnell. Installiere ein aktuelles PyTorch (mit BF16) und miss noch einmal.",
        "bench_verdict_rate_limited": "Nicht entsperrt: {fp16:.1f} TFLOPS. Entsperrt wären es mehr als {thresh:.0f}. Starte vom USB-Stick und drücke U.",
        "bench_verdict_no_tensor": "GTX-16-Karten haben keine KI-Kerne, deshalb gibt es nichts zu entsperren.",
        "speed_subtitle": "KI-Kerne bei {percent:.0f} % (ab Werk etwa 50 %)",
        "speed_unlocked": "Deine Karte ist entsperrt. Sie schafft {percent:.0f} % vom Höchsttempo der KI-Kerne. Ab Werk sind es etwa 50 %.",
        "speed_stock": "Nicht entsperrt: {percent:.0f} % vom Höchsttempo der KI-Kerne. Öffne Universal-GPU-Unlock.exe und klicke auf den grünen Knopf, oder starte vom USB-Stick und drücke U.",
        "speed_unsure": "Das Ergebnis ist nicht eindeutig, wahrscheinlich nutzt ein anderes Programm die Karte. Schließe Spiele und andere Programme und miss noch einmal.",
        "speed_busy": "Der Wert ist zu niedrig, weil wahrscheinlich ein anderes Programm die Karte nutzt. Schließe es und miss noch einmal.",
        "bench_error_msg": "Fehler: {err}",
        "log_bench_init": "Messung wird vorbereitet...",
        "log_cuda_unavail": "PyTorch erreicht deine NVIDIA-Karte nicht (CUDA ist nicht verfügbar).",
        "log_torch_missing": "Zum Messen brauchst du PyTorch (Python {py}). So installierst du es: {cmd}",
        "bench_step_fp16": "Messe FP16 Tensor Cores auf GPU {idx}...",
        "bench_step_fmla": "Messe FMLA32/FMLA16-Verhältnis auf GPU {idx}...",
        "bench_step_bf16": "Messe BF16 Tensor Cores auf GPU {idx}...",
        "bench_step_tf32": "Messe TF32 Tensor Cores auf GPU {idx}...",
        "bench_step_fp32": "Messe FP32-CUDA-Referenz auf GPU {idx}...",
        "pl_title": "STROMLIMIT (wie viel Strom die Karte nutzen darf)",
        "pl_querying": "Wird gelesen...",
        "pl_unavailable": "nicht verfügbar",
        "pl_locked_err": "Das Stromlimit dieser Karte lässt sich nicht ändern ({err})",
        "pl_preview_locked": "Gesperrt",
        "pl_readout": "Limit: {cur_w} W | Jetzt: {draw_txt} | Möglich: {min_w}-{max_w} W (normal: {stock_w} W)",
        "pl_target": "{w} W ({pct}%)",
        "btn_apply_pl": "Anwenden",
        "btn_eco": "Sparen (~78%)",
        "btn_eco_w": "Sparen ({w} W)",
        "btn_stock": "Normal (100%)",
        "btn_stock_w": "Normal ({w} W)",
        "btn_max": "Maximum",
        "btn_max_w": "Maximum ({w} W)",
        "chk_wake_reapply": "Nach dem Standby wieder setzen",
        "btn_ai_eff": "Für KI",
        "btn_gaming_stock": "Für Spiele / Normal",
        "tuning_title": "ABSTIMMUNG",
        "btn_tuning_advanced_show": "Erweitert ▾",
        "btn_tuning_advanced_hide": "Erweitert ▴",
        "pl_applying": "Limit wird auf {w} W gesetzt. Bitte die Windows-Abfrage bestätigen...",
        "pl_preset_applying": "'{preset}' wird gesetzt. Bitte die Windows-Abfrage bestätigen...",
        "clk_title": "TAKTLIMIT (spart Strom bei KI, fast gleich schnell)",
        "clk_querying": "Wird gelesen...",
        "clk_unavailable": "Das Taktlimit ist nicht verfügbar ({err})",
        "clk_unsupported": "Nicht unterstützt",
        "clk_cap_locked": "Limit: {min_mhz}-{max_mhz} MHz",
        "clk_cap_unlocked": "Limit: keins",
        "clk_sw_power_cap": " | Stromlimit erreicht",
        "clk_live_readout": "Jetzt: {cur_txt} | {cap_txt} | Möglich: {min_c}-{max_c} MHz{sw_cap_txt}",
        "clk_preview_max_eff": "{mhz} MHz (am sparsamsten)",
        "clk_preview_sweetspot": "{mhz} MHz (guter Mittelweg)",
        "clk_preview_custom": "{mhz} MHz (eigene Wahl)",
        "btn_clk_reset": "Limit aufheben",
        "btn_clk_apply": "Anwenden",
        "btn_clk_max_eff": "Sparsam (~2300)",
        "btn_clk_max_eff_val": "Sparsam ({mhz} MHz)",
        "btn_clk_sweetspot": "Ausgewogen (~2450)",
        "btn_clk_sweetspot_val": "Ausgewogen ({mhz} MHz)",
        "clk_tip": "Tipp: Für KI spart 'Ausgewogen' mehr Strom als ein niedriges Stromlimit. Klicke vor dem Spielen auf 'Limit aufheben'.",
        "clk_applying": "Takt wird auf {mhz} MHz begrenzt. Bitte die Windows-Abfrage bestätigen...",
        "clk_resetting": "Taktlimit wird aufgehoben. Bitte die Windows-Abfrage bestätigen...",
        "log_initial": "Klicke auf 'TEMPO MESSEN', um zu sehen, wie schnell deine Karte ist.",
        "btn_run_bench": "TEMPO MESSEN",
        "btn_running_bench": "Misst...",
        "btn_save_baseline": "Zum Vergleich merken",
        "btn_copy_result": "Ergebnis kopieren",
        "log_result_copied": "Ergebnis-Zusammenfassung kopiert — bereit zum Einfügen in Discord, Reddit oder GitHub!",
        "btn_remove_auto": "Auto-Unlock entfernen",
        "confirm_remove_auto_title": "Automatische Entsperrung entfernen?",
        "confirm_remove_auto_body": "Entfernt den automatischen Boot-Unlock und seine internen Dateien auf diesem PC. Windows und Grafikkarte bleiben unangetastet.",
        "log_remove_auto_ok": "Automatische Entsperrung entfernt. Einmal neu starten für den Werkszustand.",
        "log_remove_auto_err": "Entfernen fehlgeschlagen ({err}).",
        "eff_tip_unlocked": " Tipp: Mit einem Klick auf 'Für KI' unten läuft die Karte meist kühler und sparsamer bei fast gleichem Tempo.",
        "footer_brand": "Universal GPU Unlock by BrightRaider",
        "footer_brightraider": "Gaming-Display / FPS: BrightRaider",
        "footer_pbostudio": "Ryzen-OC: CoreCurve",
        "btn_refresh": "Aktualisieren",
        "btn_guard_active": "Idle Guard: AN",
        "btn_guard_active_battery": "Idle Guard: AN (AKKU!)",
        "btn_guard_default": "Idle Guard: AUS",
        "btn_guard_partial": "Idle Guard: TEILWEISE",
        "guard_mobile_protected": "Idle Guard ist an: Die Karte bleibt im Leerlauf entsperrt. Im Akkubetrieb ausschalten (verhindert 0 W Sparmodus)",
        "guard_mobile_battery_warn": "⚠ Akkubetrieb ({pwr}): Idle Guard kostet extra Strom (verhindert 0 W). Schalte es besser aus",
        "guard_mobile_partial": "Idle Guard wirkt nur teilweise. Prüfe den Energiesparplan und schalte es erneut ein.",
        "guard_mobile_unprotected": "Laptop: Schalte am Netzteil Idle Guard ein, damit die Karte im Leerlauf entsperrt bleibt",
        "btn_devmgmt": "Geräte-Manager",
        "btn_msinfo": "Systeminfo",
        "utils_title": " Weitere Werkzeuge ",
        "btn_settings": "Einstellungen",
        "btn_export_log": "Log für Hilfe speichern",
        "btn_exporting_log": "Speichert...",
        "btn_usb_setup": "USB-Stick einrichten",
        "log_baseline_saved": "Gemerkt. Die nächste Messung wird damit verglichen.",
        "log_not_found": "Nicht gefunden: {rel_path}",
        "log_cli_missing": "gpu-unlock.exe fehlt. Vielleicht hat dein Virenscanner sie entfernt. Bitte entpacke das ZIP noch einmal.",
        "log_export_searching": "Suche Log-Dateien auf dem USB-Stick und auf diesem PC...",
        "log_guard_applying": "Idle Guard wird geändert...",
        "log_guard_enabled_mobile": "Idle Guard ist an. Schalte es im Akkubetrieb wieder aus, weil es mehr Strom braucht.",
        "log_guard_enabled": "Idle Guard ist an.",
        "log_guard_disabled": "Idle Guard ist aus. Die Karte kann wieder Strom sparen.",
        "log_guard_failed": "Idle Guard konnte nicht geändert werden: {err}",
        "log_refreshed": "Aktualisiert.",
        "log_wake_auto_refresh": "Der PC ist aus dem Standby aufgewacht. Die Anzeige ist aktualisiert.",
        "log_lang_switched": "Oberflächensprache auf {label} umgestellt.",
    },
}


def t(lang, key, **kwargs):
    """Look up a localized format string, falling back safely to English."""
    norm = normalize_language(lang)
    table = STRINGS.get(norm, STRINGS["en"])
    text = table.get(key) or STRINGS["en"].get(key, key)
    if kwargs:
        try:
            return text.format(**kwargs)
        except Exception:
            return text
    return text


def is_turing_arch(arch):
    s = str(arch or "").strip().lower()
    return s == "sm_75" or "turing" in s


def translate_s3_status(lang, s3_status, fw_is_uefi, gpu_arch=None):
    """Return localized (headline_text, detail_text) for Card 2."""
    if fw_is_uefi is False:
        return t(lang, "fw_legacy_warn"), ""
    s3_status = s3_status or {}
    code = str(s3_status.get("code", "UNVERIFIED")).upper()
    if code != "SAFEGUARD" and code != "ARMED" and is_turing_arch(gpu_arch):
        return t(lang, "s3_label_turing_nos3"), t(lang, "s3_detail_turing_nos3")
    ui = s3_status.get("ui")
    if isinstance(ui, dict) and isinstance(ui.get(lang), dict):
        entry = ui[lang]
        if entry.get("label") and entry.get("detail"):
            return entry["label"], entry["detail"]
    if code == "SAFEGUARD":
        return t(lang, "s3_label_safeguard"), t(lang, "s3_detail_safeguard")
    if code == "ARMED":
        headline = t(lang, "s3_label_armed")
        log_name = s3_status.get("log_name")
        if log_name:
            detail = t(lang, "s3_detail_armed_log", log_name=log_name)
        else:
            detail = t(lang, "s3_detail_armed_mem")
        return headline, detail
    if is_turing_arch(gpu_arch):
        return t(lang, "s3_label_turing_nos3"), t(lang, "s3_detail_turing_nos3")
    if code == "S0IX_WARN":
        return t(lang, "s3_label_s0ix"), t(lang, "s3_detail_s0ix")
    if code == "S3_BLOCKED":
        return t(lang, "s3_label_s3_blocked"), t(lang, "s3_detail_s3_blocked")
    if code == "NOT_ARMED":
        return t(lang, "s3_label_not_armed"), t(lang, "s3_detail_not_armed")
    # The unlock ran at this start and stopped, so there is a log.
    return t(lang, "s3_label_unverified"), t(lang, "s3_detail_inactive" if s3_status.get("log_name") else "s3_detail_unverified")


def translate_boot_result(lang, s3_status):
    """(text, color name) for "is the card unlocked?", from the boot log."""
    code = ((s3_status or {}).get("boot_result") or {}).get("code")
    key, color = {
        "UNLOCKED": ("boot_yes", "green"),
        "PARTIAL": ("boot_partial", "yellow"),
        "UNLOCKED_BEFORE_SLEEP": ("boot_slept", "yellow"),
        "SKIPPED_ONCE": ("boot_no", "red"),
        "NOT_UNLOCKED": ("boot_no", "red"),
        "FAILED": ("boot_no", "red"),
        "FAST_BOOT_RACE": ("boot_no", "red"),
        "CSM_STOPPED": ("boot_no", "red"),
        "AUTO_DISABLED": ("boot_no", "red"),
        "DXE_BYPASSED": ("boot_no", "red"),
        "MENU_NOT_STARTED": ("boot_no", "red"),
        "FAST_BOOT": ("boot_fast_boot", "yellow"),
    }.get(code, ("boot_unknown", "dim"))
    return t(lang, key), color


def translate_idle_guard_ui(lang, guard_status):
    """Return (button_text, button_color, mobile_detail_line) for the Dashboard Idle Guard."""
    gs = guard_status or {}
    active = bool(gs.get("active"))
    mobile = bool(gs.get("mobile_platform"))
    drains_battery = gu_idle_guard.guard_drains_battery(gs)

    if drains_battery:
        button = t(lang, "btn_guard_active_battery"), "#FF9100"
    elif gs.get("partial"):
        button = t(lang, "btn_guard_partial"), "#FF9100"
    elif active:
        button = t(lang, "btn_guard_active"), "#00C853"
    else:
        button = t(lang, "btn_guard_default"), ("#FF9100" if mobile else "#2A2A2A")

    if gs.get("partial") and not drains_battery:
        detail = t(lang, "guard_mobile_partial")
        if gs.get("ac_aspm") in (1, 2):
            detail += f" (AC ASPM={gs['ac_aspm']})"
    elif not mobile:
        detail = ""
    elif not active and not drains_battery:
        detail = t(lang, "guard_mobile_unprotected")
    elif drains_battery:
        pct = gs.get("battery_percent")
        detail = t(lang, "guard_mobile_battery_warn", pwr=f"{pct}%" if pct is not None else "DC")
    elif gs.get("root_port_d3cold_protected") is False:
        detail = t(lang, "guard_mobile_partial")
    else:
        detail = t(lang, "guard_mobile_protected")

    return (*button, detail)
