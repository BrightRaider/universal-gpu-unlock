"""
Universal GPU Rate-Limiter Dashboard & Benchmark GUI
SPDX-License-Identifier: GPL-2.0-only
"""
import ctypes
import os
import subprocess
import sys
import threading
import tkinter as tk
import webbrowser
from tkinter import messagebox, ttk

# Shared helpers (gu_*.py, dashboard_i18n.py) live next to this script.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from dashboard_i18n import (  # noqa: E402
    LANGUAGE_LABELS,
    SUPPORTED_LANGUAGES,
    is_turing_arch,
    load_saved_language,
    save_saved_language,
    t,
    translate_idle_guard_ui,
    translate_boot_result,
    translate_s3_status,
    ui_font,
)
from gu_benchmark import get_torch_install_guidance, run_builtin_speed_test, run_tensor_benchmark  # noqa: E402
from gu_boot_logs import export_latest_boot_logs, get_s3_armed_status  # noqa: E402
from gu_cli import cli_available, find_gpu_unlock_cli, is_windows_admin, run_elevated_exe  # noqa: E402
from gu_config import load_benchmark_baseline, load_user_config, save_benchmark_baseline  # noqa: E402
from gu_gpu import cuda_gpu_uuid, get_nvml_gpu_list, get_rebar_info  # noqa: E402
from gu_idle_guard import (  # noqa: E402
    get_idle_guard_active,
    get_idle_guard_status,
    guard_drains_battery,
    set_idle_guard,
)
from gu_system_info import (  # noqa: E402
    check_latest_release,
    get_firmware_mode,
    get_last_wake_time,
    get_preflight,
    get_system_power_source,
    get_total_sleep_ms,
)
from gu_tuning import (  # noqa: E402
    _gpu_selector_matches,
    apply_efficiency_profile,
    configure_wake_reapply_task,
    get_clock_cap_info,
    get_power_limit_info,
    get_tuning_info,
    reset_sm_clock_cap,
    set_power_limit,
    set_sm_clock_cap,
    snap_clock_mhz,
)


def get_gpu_list():
    gpus = []
    try:
        import torch
        if torch.cuda.is_available():
            count = torch.cuda.device_count()
            for i in range(count):
                name = torch.cuda.get_device_name(i)
                props = torch.cuda.get_device_properties(i)
                vram_gb = props.total_memory / (1024**3)
                arch = f"sm_{props.major}{props.minor}"
                sm = props.multi_processor_count
                gpus.append({
                    "index": i,
                    "smi_id": cuda_gpu_uuid(props),
                    "name": name,
                    "arch": arch,
                    "sm": sm,
                    "vram": f"{vram_gb:.1f} GB",
                    "props": props,
                    "torch_ok": True,
                })
            if gpus:
                return gpus
    except Exception:
        pass

    # Fallback to native gpu-unlock.exe NVML or nvidia-smi if torch not imported
    nvml_gpus = get_nvml_gpu_list()
    if nvml_gpus:
        return nvml_gpus

    return [{
        "index": 0,
        "smi_id": None,
        "name": None,
        "arch": "Unknown",
        "sm": 0,
        "vram": "N/A",
        "props": None,
        "torch_ok": False,
    }]


POLL_INTERVAL_MS = 15000
# After a wake the NVIDIA driver and the event log need a moment before they answer.
WAKE_SETTLE_MS = 5000


def read_system_state():
    """Everything on the cards that does not depend on the selected GPU. Slow: call from a worker."""
    preflight = get_preflight()
    return {
        "gpus": get_gpu_list(),
        "firmware": get_firmware_mode(),
        "s3_wake": get_last_wake_time(preflight),
        "s3_status": get_s3_armed_status(),
        "guard_status": get_idle_guard_status(preflight),
    }


def read_gpu_state(smi_id, gpu_name):
    """ReBAR, power limit and clocks of one GPU. Slow: call from a worker."""
    pl_info, clk_info = get_tuning_info(smi_id, gpu_name)
    return {
        "rebar": get_rebar_info(smi_id),
        "pl_info": pl_info,
        "clk_info": clk_info,
    }


def speed_value(value, test):
    """Both speed tests store TFLOPS. "percent" is the built-in test with a driver that cannot do the large matrices."""
    return f"{value:.0f}%" if test == "percent" else f"{value:.1f} TFLOPS"


START_WIDTH = 1020
# Narrower than that, texts in the cards are cut off as soon as the scroll bar is there.
MIN_WIDTH, MIN_HEIGHT = 1000, 680
# What Windows draws around the window: the title bar and the edges.
FRAME_WIDTH, FRAME_HEIGHT = 16, 40
# Space beside the cards. A small screen only leaves the smaller one.
MARGIN, SMALL_MARGIN = 20, 6


def fit_width(room, needed):
    """Margin and width of the content. If it is wider than the room, the lower scroll bar shows the rest."""
    margin = max(SMALL_MARGIN, min(MARGIN, (room - needed) // 2))
    return margin, max(room, needed + 2 * margin)


def wheel_steps(rest, delta):
    """Whole steps of the mouse wheel and what is left over. A touchpad sends one step in many small pieces."""
    if rest * delta < 0:
        rest = 0
    rest += delta
    steps = int(rest / 120)
    return steps, rest - steps * 120


class GpuUnlockApp(tk.Tk):
    def __init__(self):
        super().__init__()
        self.lang = load_saved_language()
        self.title(self._t("window_title"))
        self._set_window_icon()
        self._is_placed = False
        self.bind("<Map>", self._on_first_map)
        self.configure(bg="#121212")

        # Color Palette
        self.c_bg = "#121212"
        self.c_card = "#1E1E1E"
        self.c_card_border = "#2D2D2D"
        self.c_text_bright = "#FFFFFF"
        self.c_text_dim = "#A0A0A0"
        self.c_green = "#00E676"
        self.c_yellow = "#FFD600"
        self.c_red = "#FF5252"
        self.c_blue = "#2979FF"

        # First paint: only the quick queries. Wake time and the full Idle Guard status need
        # gpu-unlock.exe preflight and arrive with the first background refresh.
        self.gpus = get_gpu_list()
        self.selected_gpu_idx = 0
        self.gpu_info = self.gpus[0]
        self.fw_mode, self.fw_is_uefi = get_firmware_mode()
        self.s3_wake = None
        self.s3_status = get_s3_armed_status()
        self.guard_status = {"active": get_idle_guard_active(), **get_system_power_source()}
        self._set_gpu_state(read_gpu_state(self.gpu_info["smi_id"], self._gpu_display_name()))

        # Each background refresh has a number; only the newest result is shown.
        self._system_refresh_seq = 0
        self._system_refresh_running = False
        self._gpu_refresh_seq = 0
        self._gpu_refresh_pending = False
        self._pl_busy = False
        self._last_sleep_ms = get_total_sleep_ms()
        self.last_metrics = None
        self.last_benchmark_args = None
        self.last_speed = None
        self.benchmark_running = False
        self._slider_syncing = False
        self._clk_slider_syncing = False
        self._tuning_advanced_open = False
        self._latest_release_tag = None
        self.lang_buttons = {}

        self.build_ui()
        self.apply_language_texts(initial=True)
        if os.name == "nt" and not cli_available():
            self.lbl_log.config(text=self._t("log_cli_missing"), fg=self.c_red)
        elif self.s3_status.get("code") == "SAFEGUARD":
            self.lbl_log.config(text=self._t("log_safeguard"), fg=self.c_red)
        self.refresh_all(log_key=None)
        self.after(POLL_INTERVAL_MS, self._poll_power_and_wake)
        threading.Thread(target=self._check_update_bg, daemon=True).start()

    def _check_update_bg(self):
        tag = check_latest_release()
        if tag:
            self._latest_release_tag = tag
            try:
                self.after(0, self._show_update_notice)
            except Exception:
                pass

    def _show_update_notice(self):
        if self._latest_release_tag and hasattr(self, "lbl_update_notice"):
            self.lbl_update_notice.config(
                text=self._t("update_available", tag=self._latest_release_tag),
                font=self._font(8, "bold"),
            )
            self.lbl_update_notice.pack(anchor="w", pady=(2, 0))

    def _t(self, key, **kwargs):
        return t(self.lang, key, **kwargs)

    def _font(self, size, weight=None):
        return ui_font(self.lang, size, weight=weight)

    def _gpu_display_name(self):
        return self.gpu_info.get("name") or self._t("gpu_not_detected")

    def get_repo_dir(self):
        return os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

    def get_repo_path(self, rel_path):
        repo_dir = self.get_repo_dir()
        p = os.path.join(repo_dir, rel_path)
        if os.path.exists(p):
            return p
        p_tools = os.path.join(os.path.dirname(os.path.abspath(__file__)), os.path.basename(rel_path))
        if os.path.exists(p_tools):
            return p_tools
        p_root = os.path.join(repo_dir, os.path.basename(rel_path))
        if os.path.exists(p_root):
            return p_root
        return p

    def _is_turing(self):
        return is_turing_arch(self.gpu_info.get("arch"))

    def _s3_card_colors(self):
        code = self.s3_status.get("code")
        if code == "ARMED":
            return self.c_green
        if code == "SAFEGUARD":
            return self.c_red
        if self._is_turing() and self.fw_is_uefi is not False:
            return "#40C4FF"
        if code in ("S0IX_WARN", "S3_BLOCKED"):
            return self.c_yellow
        if code == "UNVERIFIED":
            return "#40C4FF" if self.fw_is_uefi else self.c_red
        return self.c_red

    def _s3_card_headline(self):
        headline, _ = translate_s3_status(
            self.lang, self.s3_status, self.fw_is_uefi, self.gpu_info.get("arch")
        )
        return headline

    def _rebar_texts(self, include_bios_hint=True):
        if self.rebar_active:
            txt = self._t("rebar_enabled")
            color = self.c_green
        elif self.rebar_active is False:
            txt = self._t("rebar_disabled")
            color = self.c_red
        else:
            txt = self._t("rebar_undetected")
            color = self.c_text_dim

        if self.bar1:
            if include_bios_hint and self.rebar_active is False:
                detail = self._t("rebar_bar1_bios", bar1=self.bar1)
            else:
                detail = self._t("rebar_bar1_short", bar1=self.bar1)
        else:
            detail = self._t("rebar_unavailable")
        return txt, color, detail

    def _usable_work_rect(self):
        """Usable part (left, top, right, bottom) of the monitor with this window, without the taskbar."""
        if os.name == "nt":
            try:
                class _MonitorInfo(ctypes.Structure):
                    _fields_ = [("size", ctypes.c_ulong), ("monitor", ctypes.c_long * 4),
                                ("work", ctypes.c_long * 4), ("flags", ctypes.c_ulong)]
                user32 = ctypes.WinDLL("user32")
                user32.MonitorFromWindow.restype = ctypes.c_void_p
                info = _MonitorInfo(size=ctypes.sizeof(_MonitorInfo))
                # 2: the nearest one, if the window is on none of them.
                monitor = user32.MonitorFromWindow(ctypes.c_void_p(int(self.wm_frame(), 16)), 2)
                if user32.GetMonitorInfoW(ctypes.c_void_p(monitor), ctypes.byref(info)):
                    left, top, right, bottom = info.work
                    if right - left >= 640 and bottom - top >= 480:
                        return left, top, right, bottom
            except (OSError, ValueError, AttributeError):
                pass
        return 0, 0, int(self.winfo_screenwidth()), max(480, int(self.winfo_screenheight()) - 48)

    def _usable_window_bounds(self):
        """The largest window that ends above the taskbar."""
        left, top, right, bottom = self._usable_work_rect()
        return max(640, right - left - FRAME_WIDTH), max(440, bottom - top - FRAME_HEIGHT)

    def _update_scroll_region(self, _event=None):
        if not hasattr(self, "_scroll_window"):
            return
        room = self._scroll_canvas.winfo_width()
        # The size of the frame itself still has the old margin after a change, so its parts are measured.
        needed = max((part.winfo_reqwidth() for part in self._scroll_content.pack_slaves()), default=0)
        margin, width = fit_width(room, needed)
        if margin != self._margin:
            self._margin = margin
            self._scroll_content.configure(padx=margin)
        self._scroll_canvas.itemconfigure(self._scroll_window, width=width)
        if width > room > 1:
            if not self._scroll_bar_x.winfo_ismapped():
                self._scroll_bar_x.pack(side="bottom", fill="x", before=self._scroll_canvas)
        elif self._scroll_bar_x.winfo_ismapped():
            self._scroll_bar_x.pack_forget()
            self._scroll_canvas.xview_moveto(0.0)
        self._scroll_canvas.configure(scrollregion=self._scroll_canvas.bbox("all"))
        canvas_h = self._scroll_canvas.winfo_height()
        content_h = self._scroll_content.winfo_reqheight()
        if content_h > canvas_h + 2:
            if not self._scroll_bar.winfo_ismapped():
                self._scroll_bar.pack(side="right", fill="y")
        elif self._scroll_bar.winfo_ismapped():
            self._scroll_bar.pack_forget()
            self._scroll_canvas.yview_moveto(0.0)

    def _on_mousewheel(self, event):
        if not hasattr(self, "_scroll_canvas") or not self._scroll_bar.winfo_ismapped():
            return
        # The open list of a selection box belongs to Tk itself, so only its name arrives here.
        if isinstance(event.widget, (str, ttk.Combobox, tk.Scale)):
            return
        steps, self._wheel_rest = wheel_steps(self._wheel_rest, event.delta)
        if steps:
            self._scroll_canvas.yview_scroll(-steps, "units")

    def _fit_window_height(self, at_start=False):
        """Fits the height to the content. The window only moves if it would end under the taskbar."""
        self.after_idle(self._update_scroll_region)
        max_w, max_h = self._usable_window_bounds()
        self.minsize(min(MIN_WIDTH, max_w), min(MIN_HEIGHT, max_h))
        if self.state() == "zoomed":
            return
        self.update_idletasks()
        want_h = self._header_frame.winfo_reqheight() + self._scroll_content.winfo_reqheight() + 8
        height = min(max(want_h, MIN_HEIGHT), max_h)
        if not self.winfo_ismapped():
            # Windows chooses the place. After that it can still be too far down on a small screen.
            self.geometry(f"{min(START_WIDTH, max_w)}x{height}")
            return
        width = min(max(self.winfo_width(), MIN_WIDTH), max_w)
        left, top, right, bottom = self._usable_work_rect()
        x, y = self.winfo_x(), max(top, min(self.winfo_y(), bottom - height - FRAME_HEIGHT))
        if at_start:
            x = max(left, min(x, right - width - FRAME_WIDTH))
        place = f"+{x}+{y}" if (x, y) != (self.winfo_x(), self.winfo_y()) else ""
        self.geometry(f"{width}x{height}{place}")

    def _on_first_map(self, event):
        if event.widget is self and not self._is_placed:
            self._is_placed = True
            self.after_idle(lambda: self._fit_window_height(at_start=True))

    def build_ui(self):
        self._build_header()
        body = tk.Frame(self, bg=self.c_bg)
        body.pack(fill="both", expand=True)
        self._scroll_canvas = tk.Canvas(body, bg=self.c_bg, highlightthickness=0, bd=0)
        self._scroll_bar = ttk.Scrollbar(body, orient="vertical", command=self._scroll_canvas.yview)
        self._scroll_bar_x = ttk.Scrollbar(body, orient="horizontal", command=self._scroll_canvas.xview)
        self._scroll_canvas.configure(yscrollcommand=self._scroll_bar.set, xscrollcommand=self._scroll_bar_x.set)
        self._scroll_canvas.pack(side="left", fill="both", expand=True)

        self._margin = MARGIN
        self._wheel_rest = 0
        container = tk.Frame(self._scroll_canvas, bg=self.c_bg, padx=MARGIN)
        self._scroll_content = container
        self._scroll_window = self._scroll_canvas.create_window((0, 0), window=container, anchor="nw")
        container.bind("<Configure>", self._update_scroll_region)
        self._scroll_canvas.bind("<Configure>", self._update_scroll_region)
        self.bind_all("<MouseWheel>", self._on_mousewheel)

        self._build_status_cards(container)
        self._build_benchmark_box(container)
        self._build_tuning_controls(container)
        self._build_action_row(container)
        self._build_tools_row(container)
        self._build_footer(container)
        self.after_idle(self._fit_window_height)

    def _build_header(self):
        header = tk.Frame(self, bg=self.c_bg, padx=20, pady=12)
        self._header_frame = header
        header.pack(fill="x")

        title_frame = tk.Frame(header, bg=self.c_bg)
        title_frame.pack(side="left", fill="both")

        self.lbl_header_title = tk.Label(
            title_frame,
            text=self._t("header_title"),
            font=self._font(16, "bold"),
            fg=self.c_text_bright,
            bg=self.c_bg,
        )
        self.lbl_header_title.pack(anchor="w")

        self.lbl_header_subtitle = tk.Label(
            title_frame,
            text=self._t("header_subtitle"),
            font=self._font(10),
            fg=self.c_text_dim,
            bg=self.c_bg,
        )
        self.lbl_header_subtitle.pack(anchor="w")

        self.lbl_update_notice = tk.Label(
            title_frame,
            text="",
            font=self._font(8, "bold"),
            fg="#FFD54F",
            bg=self.c_bg,
            cursor="hand2",
        )
        self.lbl_update_notice.bind("<Button-1>", lambda _event: self.open_program())

        # Compact Top-Right Language Switcher (EN / 简体中文 / DE)
        lang_frame = tk.Frame(header, bg=self.c_bg)
        lang_frame.pack(side="right", padx=(10, 0), anchor="n")
        for code in SUPPORTED_LANGUAGES:
            lbl = LANGUAGE_LABELS[code]
            btn = tk.Button(
                lang_frame,
                text=lbl,
                font=ui_font(code, 8, "bold"),
                relief="flat",
                padx=8,
                pady=3,
                cursor="hand2",
                command=lambda c=code: self.set_language(c),
            )
            btn.pack(side="left", padx=2)
            self.lang_buttons[code] = btn

        if len(self.gpus) > 1:
            sel_frame = tk.Frame(header, bg=self.c_bg)
            sel_frame.pack(side="right", padx=10)
            self.lbl_active_device = tk.Label(
                sel_frame,
                text=self._t("active_device"),
                font=self._font(9, "bold"),
                fg=self.c_text_dim,
                bg=self.c_bg,
            )
            self.lbl_active_device.pack(anchor="e")
            self.gpu_combo = ttk.Combobox(
                sel_frame,
                values=[f"GPU {g['index']}: {g['name'] or self._t('gpu_not_detected')}" for g in self.gpus],
                state="readonly",
                width=28,
                font=self._font(9),
            )
            self.gpu_combo.current(0)
            self.gpu_combo.bind("<<ComboboxSelected>>", self.on_gpu_selected)
            self.gpu_combo.pack(anchor="e")

    def _build_status_cards(self, container):
        cards_frame = tk.Frame(container, bg=self.c_bg)
        cards_frame.pack(fill="x", pady=4)
        cards_frame.columnconfigure((0, 1, 2), weight=1, uniform="card")

        # Card 1: GPU Identity
        self.card_gpu = self.create_card(cards_frame, 0, self._t("card_hw_title"), self._gpu_display_name())
        self.lbl_card_title_gpu = self._last_card_title
        self.lbl_arch = tk.Label(
            self.card_gpu,
            text=self._t("hw_arch_vram", arch=self.gpu_info["arch"], vram=self.gpu_info["vram"]),
            font=self._font(9), fg=self.c_text_dim, bg=self.c_card,
        )
        self.lbl_arch.pack(anchor="w", padx=12)
        self.lbl_boot = tk.Label(
            self.card_gpu, font=self._font(9, "bold"), bg=self.c_card, wraplength=270, justify="left",
        )
        self.lbl_boot.pack(anchor="w", padx=12, pady=(2, 10))
        self._show_boot_result()

        # Card 2: Firmware & S3 Persistence Live Traffic Light
        self.card_fw = self.create_card(
            cards_frame, 1, self._t("card_s3_title"), self._s3_card_headline(), val_color=self._s3_card_colors()
        )
        self.lbl_card_title_s3 = self._last_card_title
        self.lbl_card_val_s3 = self._last_card_val
        self.lbl_fw_detail = tk.Label(
            self.card_fw, text=self.firmware_detail_text(),
            font=self._font(8), fg=self.c_text_dim, bg=self.c_card, wraplength=270, justify="left",
        )
        self.lbl_fw_detail.pack(anchor="w", padx=12, pady=(0, 10))

        # Card 3: Resizable BAR
        rebar_txt, rebar_color, bar_sub = self._rebar_texts(include_bios_hint=True)
        self.card_rebar = self.create_card(cards_frame, 2, self._t("card_rebar_title"), rebar_txt, val_color=rebar_color)
        self.lbl_card_title_rebar = self._last_card_title
        self.lbl_card_val_rebar = self._last_card_val
        self.lbl_rebar_detail = tk.Label(
            self.card_rebar, text=bar_sub,
            font=self._font(9), fg=self.c_text_dim, bg=self.c_card,
            wraplength=270, justify="left",
        )
        self.lbl_rebar_detail.pack(anchor="w", padx=12, pady=(0, 10))

    def _build_benchmark_box(self, container):
        bench_box = tk.Frame(container, bg=self.c_card, highlightbackground=self.c_card_border, highlightthickness=1)
        bench_box.pack(fill="x", pady=8)

        bench_header = tk.Frame(bench_box, bg=self.c_card, padx=16, pady=8)
        bench_header.pack(fill="x")

        self.lbl_bench_title = tk.Label(
            bench_header, text=self._t("bench_title"), font=self._font(11, "bold"),
            fg=self.c_text_bright, bg=self.c_card,
        )
        self.lbl_bench_title.pack(side="left")

        self.lbl_status_badge = tk.Label(
            bench_header, text=self._t("badge_ready"), font=self._font(10, "bold"),
            fg=self.c_text_bright, bg="#333333", padx=10, pady=4,
        )
        self.lbl_status_badge.pack(side="right")

        tflops_center = tk.Frame(bench_box, bg=self.c_card, pady=4)
        tflops_center.pack(fill="x")

        self.lbl_tflops_big = tk.Label(
            tflops_center, text="--.- TFLOPS", font=self._font(34, "bold"),
            fg=self.c_text_bright, bg=self.c_card,
        )
        self.lbl_tflops_big.pack()

        self.lbl_tflops_subtitle = tk.Label(
            tflops_center, text=self._t("bench_tflops_default_sub"),
            font=self._font(9), fg=self.c_text_dim, bg=self.c_card,
        )
        self.lbl_tflops_subtitle.pack()

        self.lbl_baseline_delta = tk.Label(
            tflops_center, text=self.baseline_summary_text(),
            font=self._font(9, "bold"), fg="#82B1FF", bg=self.c_card,
        )
        self.lbl_baseline_delta.pack(pady=(2, 0))

        self.lbl_speed_scope_tip = tk.Label(
            tflops_center, text=self._t("speed_scope_tip"),
            font=self._font(8), fg=self.c_text_dim, bg=self.c_card,
            wraplength=860, justify="center",
        )
        self.lbl_speed_scope_tip.pack(pady=(3, 0))

        metrics_frame = tk.Frame(bench_box, bg=self.c_card, padx=20, pady=8)
        metrics_frame.pack(fill="x")
        metrics_frame.columnconfigure((0, 1, 2, 3), weight=1)

        self.lbl_m_fp16, self.lbl_m_title_fp16 = self.create_metric_col(metrics_frame, 0, self._t("metric_fp16"), "--")
        self.lbl_m_bf16, self.lbl_m_title_bf16 = self.create_metric_col(metrics_frame, 1, self._t("metric_bf16"), "--")
        self.lbl_m_tf32, self.lbl_m_title_tf32 = self.create_metric_col(metrics_frame, 2, self._t("metric_tf32"), "--")
        self.lbl_m_fp32, self.lbl_m_title_fp32 = self.create_metric_col(metrics_frame, 3, self._t("metric_fp32"), "--")

    def _build_tuning_controls(self, container):
        """Compact 1-click preset row with collapsible Advanced sliders."""
        tuning_box = tk.Frame(container, bg=self.c_card, highlightbackground=self.c_card_border, highlightthickness=1, padx=14, pady=9)
        tuning_box.pack(fill="x", pady=6)

        row = tk.Frame(tuning_box, bg=self.c_card)
        row.pack(fill="x")

        self.lbl_tuning_title = tk.Label(
            row, text=self._t("tuning_title"), font=self._font(10, "bold"),
            fg=self.c_text_bright, bg=self.c_card,
        )
        self.lbl_tuning_title.pack(side="left", padx=(0, 12))

        self.btn_prof_ai = tk.Button(
            row, text=self._t("btn_ai_eff"), font=self._font(9, "bold"),
            bg="#00695C", fg="#FFFFFF", activebackground="#00897B", relief="flat", padx=12, pady=4,
            cursor="hand2", command=lambda: self.apply_quick_profile("ai"),
        )
        self.btn_prof_ai.pack(side="left", padx=(0, 6))

        self.btn_prof_gaming = tk.Button(
            row, text=self._t("btn_gaming_stock"), font=self._font(9, "bold"),
            bg="#2E2E2E", fg="#FFFFFF", activebackground="#424242", relief="flat", padx=12, pady=4,
            cursor="hand2", command=lambda: self.apply_quick_profile("gaming"),
        )
        self.btn_prof_gaming.pack(side="left", padx=(0, 12))

        self.wake_reapply_var = tk.BooleanVar(value=self.wake_reapply_active())
        self.chk_wake_reapply = tk.Checkbutton(
            row,
            text=self._t("chk_wake_reapply"),
            variable=self.wake_reapply_var,
            command=self.on_wake_reapply_toggled,
            bg=self.c_card,
            fg=self.c_text_bright,
            selectcolor="#121212",
            activebackground=self.c_card,
            activeforeground=self.c_text_bright,
            font=self._font(8),
        )
        self.chk_wake_reapply.pack(side="left")

        self.btn_tuning_advanced = tk.Button(
            row,
            text=self._t("btn_tuning_advanced_show"),
            font=self._font(8, "bold"),
            bg="#263238",
            fg="#B0BEC5",
            activebackground="#37474F",
            activeforeground="#FFFFFF",
            relief="flat",
            padx=10,
            pady=4,
            cursor="hand2",
            command=self.toggle_tuning_advanced,
        )
        self.btn_tuning_advanced.pack(side="right")

        self.tuning_advanced_frame = tk.Frame(container, bg=self.c_bg)
        self._build_power_limit_card(self.tuning_advanced_frame)
        self._build_clock_cap_card(self.tuning_advanced_frame)

    def toggle_tuning_advanced(self):
        self._tuning_advanced_open = not self._tuning_advanced_open
        if self._tuning_advanced_open:
            self.tuning_advanced_frame.pack(fill="x", before=self._action_row_frame if hasattr(self, "_action_row_frame") else None)
            self.btn_tuning_advanced.config(text=self._t("btn_tuning_advanced_hide"))
        else:
            self.tuning_advanced_frame.pack_forget()
            self.btn_tuning_advanced.config(text=self._t("btn_tuning_advanced_show"))
        self.after_idle(self._fit_window_height)

    def _build_power_limit_card(self, container):
        """Stepless slider and Eco/Stock/Max markers (inside Advanced panel)."""
        pl_box = tk.Frame(container, bg=self.c_card, highlightbackground=self.c_card_border, highlightthickness=1, padx=14, pady=10)
        pl_box.pack(fill="x", pady=(0, 6))

        pl_top = tk.Frame(pl_box, bg=self.c_card)
        pl_top.pack(fill="x")

        self.lbl_pl_title = tk.Label(
            pl_top, text=self._t("pl_title"), font=self._font(10, "bold"),
            fg=self.c_text_bright, bg=self.c_card,
        )
        self.lbl_pl_title.pack(side="left")

        self.lbl_pl_live = tk.Label(
            pl_top, text=self._t("pl_querying"), font=self._font(9),
            fg=self.c_text_dim, bg=self.c_card,
        )
        self.lbl_pl_live.pack(side="right")

        pl_slider_row = tk.Frame(pl_box, bg=self.c_card, pady=4)
        pl_slider_row.pack(fill="x")

        self.pl_var = tk.IntVar(value=0)
        self.pl_scale = tk.Scale(
            pl_slider_row,
            from_=100,
            to=500,
            resolution=1,
            orient="horizontal",
            variable=self.pl_var,
            showvalue=False,
            bg=self.c_card,
            fg=self.c_text_bright,
            troughcolor="#2E2E2E",
            activebackground="#2979FF",
            highlightthickness=0,
            bd=0,
            command=self.on_pl_slider_move,
        )
        self.pl_scale.pack(side="left", fill="x", expand=True, padx=(0, 12))

        self.lbl_pl_preview = tk.Label(
            pl_slider_row, text="-- W (--%)", font=self._font(10, "bold"),
            fg="#FFD600", bg=self.c_card, width=16, anchor="e",
        )
        self.lbl_pl_preview.pack(side="left", padx=(0, 8))

        self.btn_pl_apply = tk.Button(
            pl_slider_row, text=self._t("btn_apply_pl"), font=self._font(9, "bold"),
            bg="#1565C0", fg="#FFFFFF", activebackground="#1E88E5", activeforeground="#FFFFFF",
            relief="flat", padx=12, pady=4, cursor="hand2", command=self.apply_slider_power_limit,
        )
        self.btn_pl_apply.pack(side="right")

        pl_markers_row = tk.Frame(pl_box, bg=self.c_card)
        pl_markers_row.pack(fill="x", pady=(2, 0))

        self.btn_pl_eco = tk.Button(
            pl_markers_row, text=self._t("btn_eco"), font=self._font(8, "bold"),
            bg="#263238", fg="#80CBC4", activebackground="#37474F", relief="flat", padx=8, pady=3,
            cursor="hand2", command=lambda: self.snap_power_marker("eco"),
        )
        self.btn_pl_eco.pack(side="left", padx=(0, 4))

        self.btn_pl_stock = tk.Button(
            pl_markers_row, text=self._t("btn_stock"), font=self._font(8, "bold"),
            bg="#263238", fg="#FFFFFF", activebackground="#37474F", relief="flat", padx=8, pady=3,
            cursor="hand2", command=lambda: self.snap_power_marker("stock"),
        )
        self.btn_pl_stock.pack(side="left", padx=4)

        self.btn_pl_max = tk.Button(
            pl_markers_row, text=self._t("btn_max"), font=self._font(8, "bold"),
            bg="#263238", fg="#FFAB91", activebackground="#37474F", relief="flat", padx=8, pady=3,
            cursor="hand2", command=lambda: self.snap_power_marker("max"),
        )
        self.btn_pl_max.pack(side="left", padx=4)

    def _build_clock_cap_card(self, container):
        """SM clock cap (-lgc): beats -pl power throttling in render speed and Wh."""
        clk_box = tk.Frame(container, bg=self.c_card, highlightbackground=self.c_card_border, highlightthickness=1, padx=14, pady=9)
        clk_box.pack(fill="x", pady=(2, 6))

        clk_top = tk.Frame(clk_box, bg=self.c_card)
        clk_top.pack(fill="x")

        self.lbl_clk_title = tk.Label(
            clk_top, text=self._t("clk_title"), font=self._font(10, "bold"),
            fg=self.c_text_bright, bg=self.c_card,
        )
        self.lbl_clk_title.pack(side="left")

        self.lbl_clk_live = tk.Label(
            clk_top, text=self._t("clk_querying"), font=self._font(9),
            fg=self.c_text_dim, bg=self.c_card,
        )
        self.lbl_clk_live.pack(side="right")

        clk_slider_row = tk.Frame(clk_box, bg=self.c_card, pady=3)
        clk_slider_row.pack(fill="x")

        self.clk_var = tk.IntVar(value=2295)
        self.clk_scale = tk.Scale(
            clk_slider_row,
            from_=210,
            to=3105,
            resolution=15,
            orient="horizontal",
            variable=self.clk_var,
            showvalue=False,
            bg=self.c_card,
            fg=self.c_text_bright,
            troughcolor="#2E2E2E",
            activebackground="#00897B",
            highlightthickness=0,
            bd=0,
            command=self.on_clk_slider_move,
        )
        self.clk_scale.pack(side="left", fill="x", expand=True, padx=(0, 12))

        self.lbl_clk_preview = tk.Label(
            clk_slider_row, text="---- MHz", font=self._font(10, "bold"),
            fg="#80CBC4", bg=self.c_card, width=22, anchor="e",
        )
        self.lbl_clk_preview.pack(side="left", padx=(0, 8))

        self.btn_clk_reset = tk.Button(
            clk_slider_row, text=self._t("btn_clk_reset"), font=self._font(9),
            bg="#37474F", fg="#FFFFFF", activebackground="#455A64", activeforeground="#FFFFFF",
            relief="flat", padx=10, pady=4, cursor="hand2", command=self.reset_clock_cap_clicked,
        )
        self.btn_clk_reset.pack(side="right", padx=(4, 0))

        self.btn_clk_apply = tk.Button(
            clk_slider_row, text=self._t("btn_clk_apply"), font=self._font(9, "bold"),
            bg="#00695C", fg="#FFFFFF", activebackground="#00897B", activeforeground="#FFFFFF",
            relief="flat", padx=12, pady=4, cursor="hand2", command=self.apply_slider_clock_cap,
        )
        self.btn_clk_apply.pack(side="right")

        clk_markers_row = tk.Frame(clk_box, bg=self.c_card)
        clk_markers_row.pack(fill="x", pady=(2, 0))

        self.btn_clk_eff = tk.Button(
            clk_markers_row, text=self._t("btn_clk_max_eff"), font=self._font(8, "bold"),
            bg="#263238", fg="#80CBC4", activebackground="#37474F", relief="flat", padx=8, pady=3,
            cursor="hand2", command=lambda: self.snap_clock_marker("efficiency"),
        )
        self.btn_clk_eff.pack(side="left", padx=(0, 4))

        self.btn_clk_sweet = tk.Button(
            clk_markers_row, text=self._t("btn_clk_sweetspot"), font=self._font(8, "bold"),
            bg="#263238", fg="#FFD54F", activebackground="#37474F", relief="flat", padx=8, pady=3,
            cursor="hand2", command=lambda: self.snap_clock_marker("sweetspot"),
        )
        self.btn_clk_sweet.pack(side="left", padx=4)

        self.lbl_clk_tip = tk.Label(
            clk_markers_row,
            text=self._t("clk_tip"),
            font=self._font(8),
            fg=self.c_text_dim,
            bg=self.c_card,
        )
        self.lbl_clk_tip.pack(side="right")

    def _build_action_row(self, container):
        # Progress / Status Log Line
        self.lbl_log = tk.Label(
            container, text=self._t("log_initial"),
            font=self._font(9, "italic"), fg=self.c_text_dim, bg=self.c_bg,
            wraplength=920, justify="left",
        )
        self.lbl_log.pack(anchor="w", pady=(2, 4))
        self._action_row_frame = self.lbl_log

        # Action Buttons Frame (Row 1: Primary Controls)
        btn_frame1 = tk.Frame(container, bg=self.c_bg)
        btn_frame1.pack(fill="x", pady=4)

        self.btn_run = tk.Button(
            btn_frame1, text=self._t("btn_run_bench"), font=self._font(11, "bold"),
            bg="#00C853", fg="#FFFFFF", activebackground="#00E676", activeforeground="#FFFFFF",
            relief="flat", padx=16, pady=8, cursor="hand2", command=self.start_benchmark_thread,
        )
        self.btn_run.pack(side="left", padx=(0, 6))

        self.btn_save_baseline = tk.Button(
            btn_frame1, text=self._t("btn_save_baseline"), font=self._font(9, "bold"),
            bg="#2A2A2A", fg=self.c_text_bright, activebackground="#3A3A3A", activeforeground="#FFFFFF",
            relief="flat", padx=10, pady=8, cursor="hand2", command=self.save_current_baseline,
            state="disabled",
        )
        self.btn_save_baseline.pack(side="left", padx=4)

        self.btn_copy_result = tk.Button(
            btn_frame1, text=self._t("btn_copy_result"), font=self._font(9),
            bg="#2A2A2A", fg=self.c_text_bright, activebackground="#3A3A3A", activeforeground="#FFFFFF",
            relief="flat", padx=10, pady=8, cursor="hand2", command=self.copy_result_clicked,
            state="disabled",
        )
        self.btn_copy_result.pack(side="left", padx=4)

        self.btn_refresh = tk.Button(
            btn_frame1, text=self._t("btn_refresh"), font=self._font(10),
            bg="#2A2A2A", fg=self.c_text_bright, activebackground="#3A3A3A", activeforeground="#FFFFFF",
            relief="flat", padx=10, pady=8, cursor="hand2", command=self.refresh_all,
        )
        self.btn_refresh.pack(side="left", padx=4)

        guard_txt, guard_col, _ = self._guard_ui()
        self.btn_guard = tk.Button(
            btn_frame1, text=guard_txt, font=self._font(9),
            bg=guard_col, fg=self.c_text_bright, activebackground="#3A3A3A", activeforeground="#FFFFFF",
            relief="flat", padx=10, pady=8, cursor="hand2", command=self.toggle_idle_guard,
        )
        self.btn_guard.pack(side="left", padx=4)

        self.btn_devmgmt = tk.Button(
            btn_frame1, text=self._t("btn_devmgmt"), font=self._font(9),
            bg="#2A2A2A", fg=self.c_text_bright, activebackground="#3A3A3A", activeforeground="#FFFFFF",
            relief="flat", padx=10, pady=8, cursor="hand2",
            command=lambda: os.startfile("devmgmt.msc") if os.name == "nt" else subprocess.Popen(["devmgmt.msc"]),
        )
        self.btn_devmgmt.pack(side="right")

        self.btn_msinfo = tk.Button(
            btn_frame1, text=self._t("btn_msinfo"), font=self._font(9),
            bg="#2A2A2A", fg=self.c_text_bright, activebackground="#3A3A3A", activeforeground="#FFFFFF",
            relief="flat", padx=10, pady=8, cursor="hand2", command=lambda: subprocess.Popen(["msinfo32.exe"]),
        )
        self.btn_msinfo.pack(side="right", padx=4)

    def _build_tools_row(self, container):
        self.tools_box = tk.LabelFrame(
            container, text=self._t("utils_title"),
            font=self._font(9, "bold"), fg=self.c_text_dim, bg=self.c_bg, padx=10, pady=6,
        )
        self.tools_box.pack(fill="x", pady=(6, 6))

        self.btn_settings = tk.Button(
            self.tools_box, text=self._t("btn_settings"), font=self._font(9),
            bg="#242424", fg=self.c_text_bright, activebackground="#333333", relief="flat", padx=6, pady=5,
            command=self.open_program,
        )
        self.btn_settings.pack(side="left", padx=3)

        self.btn_export_log = tk.Button(
            self.tools_box, text=self._t("btn_export_log"), font=self._font(9),
            bg="#2E7D32", fg="#FFFFFF", activebackground="#388E3C", relief="flat", padx=6, pady=5,
            command=self.export_boot_log_clicked,
        )
        self.btn_export_log.pack(side="left", padx=3)

        self.btn_usb_setup = tk.Button(
            self.tools_box, text=self._t("btn_usb_setup"), font=self._font(9, "bold"),
            bg="#1565C0", fg="#FFFFFF", activebackground="#1E88E5", relief="flat", padx=8, pady=5,
            command=self.open_program,
        )
        self.btn_usb_setup.pack(side="right", padx=3)

        self.btn_remove_auto = tk.Button(
            self.tools_box, text=self._t("btn_remove_auto"), font=self._font(9),
            bg="#4E2626", fg="#FFCDD2", activebackground="#6D3333", activeforeground="#FFFFFF",
            relief="flat", padx=6, pady=5, cursor="hand2", command=self.remove_auto_unlock_clicked,
        )
        self.btn_remove_auto.pack(side="right", padx=3)

    def _set_window_icon(self):
        if os.name != "nt":
            return
        try:
            # Otherwise the taskbar shows the icon of Python.
            ctypes.windll.shell32.SetCurrentProcessExplicitAppUserModelID("BrightRaider.UniversalGpuUnlock")
            self.iconbitmap(default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "brightraider.ico"))
        except (OSError, AttributeError, tk.TclError):
            pass  # only decoration

    def _build_footer(self, container):
        footer = tk.Frame(container, bg=self.c_bg, pady=4)
        footer.pack(fill="x", side="bottom")
        self._br_logo_img = None
        logo_path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "brightraider-logo-24.png")
        if os.path.isfile(logo_path):
            try:
                self._br_logo_img = tk.PhotoImage(file=logo_path)
                lbl_logo = tk.Label(footer, image=self._br_logo_img, bg=self.c_bg, cursor="hand2")
                lbl_logo.pack(side="left", padx=(0, 6))
                lbl_logo.bind("<Button-1>", lambda _e: webbrowser.open("https://github.com/BrightRaider"))
            except Exception:
                self._br_logo_img = None
        self.lbl_footer_brand = tk.Label(
            footer, text=self._t("footer_brand"), font=self._font(8),
            fg=self.c_text_dim, bg=self.c_bg, cursor="hand2",
        )
        self.lbl_footer_brand.pack(side="left")
        self.lbl_footer_brand.bind("<Button-1>", lambda _e: webbrowser.open("https://github.com/BrightRaider/universal-gpu-unlock"))

        self.lbl_footer_pbo = tk.Label(
            footer, text=self._t("footer_pbostudio"), font=self._font(8),
            fg="#82B1FF", bg=self.c_bg, cursor="hand2",
        )
        self.lbl_footer_pbo.pack(side="right", padx=(10, 0))
        self.lbl_footer_pbo.bind("<Button-1>", lambda _e: webbrowser.open("https://github.com/BrightRaider/CoreCurve"))

        self.lbl_footer_br = tk.Label(
            footer, text=self._t("footer_brightraider"), font=self._font(8),
            fg="#80DEEA", bg=self.c_bg, cursor="hand2",
        )
        self.lbl_footer_br.pack(side="right")
        self.lbl_footer_br.bind("<Button-1>", lambda _e: webbrowser.open("https://github.com/BrightRaider/BrightRaider"))

    def copy_result_clicked(self):
        if not self.last_metrics:
            return
        name = self._gpu_display_name()
        fp16 = self.last_metrics.get("fp16", 0.0)
        bf16 = self.last_metrics.get("bf16", 0.0)
        stock_now, test = self.last_metrics["stock"], self.last_metrics["test"]
        unit = {"percent": " of peak AI speed", "builtin": " FP16 (built-in test)"}.get(test, " FP16")
        base = self._matching_baseline()
        if base and not stock_now:
            pct = ((fp16 - base["fp16"]) / base["fp16"]) * 100.0
            before, after = ("Stock ", "Unlocked ") if base.get("stock") else ("", "")
            perf = f"{before}{speed_value(base['fp16'], test)} -> {after}{speed_value(fp16, test)}{unit} ({pct:+.0f}%)"
        elif bf16 > 0 and self.last_benchmark_args and self.last_benchmark_args[8].get("unlocked_via") == "bf16":
            perf = f"{bf16:.2f} TFLOPS BF16"
        else:
            perf = f"{'Stock ' if stock_now else ''}{speed_value(fp16, test)}{unit}"
        snippet = (
            f"{name}: {perf} | Universal GPU Unlock by BrightRaider\n"
            f"https://brightraider.github.io/universal-gpu-unlock/"
        )
        self.clipboard_clear()
        self.clipboard_append(snippet)
        self.lbl_log.config(text=self._t("log_result_copied"), fg=self.c_green)

    def remove_auto_unlock_clicked(self):
        cli = find_gpu_unlock_cli()
        if not cli:
            self.lbl_log.config(text=self._t("log_cli_missing"), fg=self.c_red)
            return
        if not messagebox.askyesno(
            self._t("confirm_remove_auto_title"),
            self._t("confirm_remove_auto_body"),
            parent=self,
        ):
            return
        def _run():
            try:
                if is_windows_admin():
                    res = subprocess.run(
                        [cli, "uninstall", "--include-esp"],
                        capture_output=True, text=True, timeout=60,
                        creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
                    )
                    ok = res.returncode == 0
                    err = (res.stderr or res.stdout or f"exit {res.returncode}").strip()
                else:
                    launched, rc, _, err_txt = run_elevated_exe(cli, "uninstall --include-esp", timeout_ms=60000)
                    ok = launched and rc == 0
                    err = err_txt or f"exit {rc}"
            except Exception as exc:
                ok, err = False, str(exc)
            def _done():
                if ok:
                    self.lbl_log.config(text=self._t("log_remove_auto_ok"), fg=self.c_green)
                    self.refresh_all(log_key=None)
                else:
                    self.lbl_log.config(text=self._t("log_remove_auto_err", err=err[:120]), fg=self.c_red)
            try:
                self.after(0, _done)
            except Exception:
                pass
        threading.Thread(target=_run, daemon=True).start()

    def _update_lang_buttons(self):
        for code, btn in self.lang_buttons.items():
            active = code == self.lang
            btn.config(
                bg="#1976D2" if active else "#242424",
                fg="#FFFFFF" if active else self.c_text_dim,
                activebackground="#1E88E5" if active else "#333333",
                activeforeground="#FFFFFF",
            )

    def _safe_after(self, delay_ms, callback):
        try:
            self.after(delay_ms, callback)
        except (tk.TclError, RuntimeError):
            pass

    def set_language(self, lang_code):
        self.lang = save_saved_language(lang_code, sync_boot=False)
        self.apply_language_texts(initial=False)
        if not self.benchmark_running and not self._pl_busy:
            self.lbl_log.config(
                text=self._t("log_lang_switched", label=LANGUAGE_LABELS[self.lang]),
                fg=self.c_text_dim,
            )

    def apply_language_texts(self, initial=False):
        self._update_lang_buttons()
        self.title(self._t("window_title"))
        self.lbl_header_title.config(text=self._t("header_title"), font=self._font(16, "bold"))
        self.lbl_header_subtitle.config(text=self._t("header_subtitle"), font=self._font(10))
        if self._latest_release_tag:
            self.lbl_update_notice.config(
                text=self._t("update_available", tag=self._latest_release_tag),
                font=self._font(8, "bold"),
            )

        if hasattr(self, "lbl_active_device"):
            self.lbl_active_device.config(text=self._t("active_device"), font=self._font(9, "bold"))

        # Cards 1-3
        self.lbl_card_title_gpu.config(text=self._t("card_hw_title"), font=self._font(8, "bold"))
        self.lbl_card_val_gpu.config(text=self._gpu_display_name(), font=self._font(10, "bold"))
        self.lbl_arch.config(
            text=self._t("hw_arch_vram", arch=self.gpu_info["arch"], vram=self.gpu_info["vram"]),
            font=self._font(9),
        )

        self.lbl_card_title_s3.config(text=self._t("card_s3_title"), font=self._font(8, "bold"))
        self._show_boot_result()
        self.lbl_card_val_s3.config(text=self._s3_card_headline(), fg=self._s3_card_colors(), font=self._font(10, "bold"))
        self.lbl_fw_detail.config(text=self.firmware_detail_text(), font=self._font(8))

        rebar_txt, rebar_color, bar_sub = self._rebar_texts(include_bios_hint=True)
        self.lbl_card_title_rebar.config(text=self._t("card_rebar_title"), font=self._font(8, "bold"))
        self.lbl_card_val_rebar.config(text=rebar_txt, fg=rebar_color, font=self._font(10, "bold"))
        self.lbl_rebar_detail.config(text=bar_sub, font=self._font(9))

        # Benchmark box & metrics
        self.lbl_bench_title.config(text=self._t("bench_title"), font=self._font(11, "bold"))
        self.lbl_m_title_fp16.config(text=self._t("metric_fp16"), font=self._font(9))
        self.lbl_m_title_bf16.config(text=self._t("metric_bf16"), font=self._font(9))
        self.lbl_m_title_tf32.config(text=self._t("metric_tf32"), font=self._font(9))
        self.lbl_m_title_fp32.config(text=self._t("metric_fp32"), font=self._font(9))
        self.lbl_m_fp16.config(font=self._font(12, "bold"))
        self.lbl_m_bf16.config(font=self._font(12, "bold"))
        self.lbl_m_tf32.config(font=self._font(12, "bold"))
        self.lbl_m_fp32.config(font=self._font(12, "bold"))
        self.lbl_tflops_big.config(font=self._font(34, "bold"))
        self.lbl_tflops_subtitle.config(font=self._font(9))
        self.lbl_baseline_delta.config(font=self._font(9, "bold"))
        self.lbl_speed_scope_tip.config(text=self._t("speed_scope_tip"), font=self._font(8))

        if self.last_benchmark_args is not None:
            self.display_benchmark_results(*self.last_benchmark_args)
        elif self.last_speed is not None:
            self.display_builtin_speed(self.last_speed)
        else:
            badge_key = "badge_running" if self.benchmark_running else "badge_ready"
            self.lbl_status_badge.config(text=self._t(badge_key), font=self._font(10, "bold"))
            self.lbl_tflops_subtitle.config(text=self._t("bench_tflops_default_sub"))
            self.lbl_baseline_delta.config(text=self.baseline_summary_text())

        # PL & Clock Cards
        self.lbl_tuning_title.config(text=self._t("tuning_title"), font=self._font(10, "bold"))
        adv_key = "btn_tuning_advanced_hide" if self._tuning_advanced_open else "btn_tuning_advanced_show"
        self.btn_tuning_advanced.config(text=self._t(adv_key), font=self._font(8, "bold"))
        self.lbl_pl_title.config(text=self._t("pl_title"), font=self._font(10, "bold"))
        self.lbl_pl_live.config(font=self._font(9))
        self.lbl_pl_preview.config(font=self._font(10, "bold"))
        self.btn_pl_apply.config(text=self._t("btn_apply_pl"), font=self._font(9, "bold"))
        self.btn_pl_eco.config(font=self._font(8, "bold"))
        self.btn_pl_stock.config(font=self._font(8, "bold"))
        self.btn_pl_max.config(font=self._font(8, "bold"))
        self.chk_wake_reapply.config(text=self._t("chk_wake_reapply"), font=self._font(8))
        self.btn_prof_ai.config(text=self._t("btn_ai_eff"), font=self._font(9, "bold"))
        self.btn_prof_gaming.config(text=self._t("btn_gaming_stock"), font=self._font(9, "bold"))

        self.lbl_clk_title.config(text=self._t("clk_title"), font=self._font(10, "bold"))
        self.lbl_clk_live.config(font=self._font(9))
        self.lbl_clk_preview.config(font=self._font(10, "bold"))
        self.btn_clk_reset.config(text=self._t("btn_clk_reset"), font=self._font(9))
        self.btn_clk_apply.config(text=self._t("btn_clk_apply"), font=self._font(9, "bold"))
        self.btn_clk_eff.config(font=self._font(8, "bold"))
        self.btn_clk_sweet.config(font=self._font(8, "bold"))
        self.lbl_clk_tip.config(text=self._t("clk_tip"), font=self._font(8))

        self.sync_power_limit_ui()
        self.sync_clock_cap_ui()

        # Primary Buttons & Utilities
        run_key = "btn_running_bench" if self.benchmark_running else "btn_run_bench"
        self.btn_run.config(text=self._t(run_key), font=self._font(11, "bold"))
        self.btn_save_baseline.config(text=self._t("btn_save_baseline"), font=self._font(9, "bold"))
        self.btn_copy_result.config(text=self._t("btn_copy_result"), font=self._font(9))
        self.btn_refresh.config(text=self._t("btn_refresh"), font=self._font(10))
        self.btn_guard.config(
            text=self._guard_ui()[0],
            bg=self._guard_ui()[1],
            font=self._font(9),
        )
        self.btn_devmgmt.config(text=self._t("btn_devmgmt"), font=self._font(9))
        self.btn_msinfo.config(text=self._t("btn_msinfo"), font=self._font(9))

        self.tools_box.config(text=self._t("utils_title"), font=self._font(9, "bold"))
        self.btn_settings.config(text=self._t("btn_settings"), font=self._font(9))
        export_key = "btn_exporting_log" if getattr(self, "_export_busy", False) else "btn_export_log"
        self.btn_export_log.config(text=self._t(export_key), font=self._font(9))
        self.btn_usb_setup.config(text=self._t("btn_usb_setup"), font=self._font(9, "bold"))
        self.btn_remove_auto.config(text=self._t("btn_remove_auto"), font=self._font(9))
        self.lbl_footer_brand.config(text=self._t("footer_brand"), font=self._font(8))
        self.lbl_footer_br.config(text=self._t("footer_brightraider"), font=self._font(8))
        self.lbl_footer_pbo.config(text=self._t("footer_pbostudio"), font=self._font(8))

        self.lbl_log.config(font=self._font(9, "italic"))
        if initial:
            self.lbl_log.config(text=self._t("log_initial"))

    def _set_tuning_controls_state(self, state):
        pl_adj = bool(self.pl_info and self.pl_info.get("adjustable"))
        clk_adj = bool(self.clk_info and self.clk_info.get("adjustable"))
        pl_widgets = (self.pl_scale, self.btn_pl_apply, self.btn_pl_eco, self.btn_pl_stock, self.btn_pl_max)
        clk_widgets = (self.clk_scale, self.btn_clk_apply, self.btn_clk_reset, self.btn_clk_eff, self.btn_clk_sweet)
        for w in pl_widgets:
            w.config(state=state if pl_adj else "disabled")
        for w in clk_widgets:
            w.config(state=state if clk_adj else "disabled")
        any_adj = pl_adj or clk_adj
        for w in (self.chk_wake_reapply, self.btn_prof_ai, self.btn_prof_gaming):
            w.config(state=state if any_adj else "disabled")

    def sync_power_limit_ui(self):
        info = self.pl_info
        adjustable = bool(info and info.get("adjustable"))
        if not adjustable:
            err = info.get("error") if info else self._t("pl_unavailable")
            self.lbl_pl_live.config(text=self._t("pl_locked_err", err=err or "VBIOS"))
            self.lbl_pl_preview.config(text=self._t("pl_preview_locked"), fg=self.c_text_dim)
            self.btn_pl_eco.config(text=self._t("btn_eco"))
            self.btn_pl_stock.config(text=self._t("btn_stock"))
            self.btn_pl_max.config(text=self._t("btn_max"))
            self._set_tuning_controls_state("normal")
            return

        min_w = int(round(info["min_w"]))
        max_w = int(round(info["max_w"]))
        cur_w = int(round(info["current_w"] if info["current_w"] is not None else info["stock_w"]))
        draw_txt = f"{info['draw_w']:.1f} W" if info.get("draw_w") is not None else self._t("na_value")
        self.lbl_pl_live.config(
            text=self._t(
                "pl_readout",
                cur_w=cur_w,
                draw_txt=draw_txt,
                min_w=min_w,
                max_w=max_w,
                stock_w=info["stock_w"],
            )
        )
        self.btn_pl_eco.config(text=self._t("btn_eco_w", w=info["eco_w"]))
        self.btn_pl_stock.config(text=self._t("btn_stock_w", w=info["stock_w"]))
        self.btn_pl_max.config(text=self._t("btn_max_w", w=max_w))

        self._slider_syncing = True
        self.pl_scale.config(from_=min_w, to=max_w)
        self.pl_var.set(cur_w)
        self._slider_syncing = False
        self.update_pl_preview(cur_w)
        self._set_tuning_controls_state("normal")

    def sync_clock_cap_ui(self):
        cinfo = self.clk_info
        adjustable = bool(cinfo and cinfo.get("adjustable"))
        if not adjustable:
            err = cinfo.get("error") if cinfo else self._t("pl_unavailable")
            self.lbl_clk_live.config(text=self._t("clk_unavailable", err=err or self._t("clk_unsupported")))
            self.lbl_clk_preview.config(text=self._t("na_value"), fg=self.c_text_dim)
            self.btn_clk_eff.config(text=self._t("btn_clk_max_eff"))
            self.btn_clk_sweet.config(text=self._t("btn_clk_sweetspot"))
            self._set_tuning_controls_state("normal")
            return

        min_c = int(cinfo["min_sm_mhz"])
        max_c = int(cinfo["max_sm_mhz"])
        cur_sm = cinfo.get("current_sm_mhz")
        cur_txt = f"{cur_sm} MHz" if cur_sm is not None else self._t("na_value")
        sw_cap_txt = self._t("clk_sw_power_cap") if cinfo.get("sw_power_cap") else ""
        if cinfo.get("lock_enabled") and cinfo.get("locked_max_mhz"):
            cap_txt = self._t(
                "clk_cap_locked",
                min_mhz=cinfo["locked_min_mhz"] if cinfo.get("locked_min_mhz") is not None else min_c,
                max_mhz=cinfo["locked_max_mhz"],
            )
            slider_val = int(cinfo["locked_max_mhz"])
        else:
            cap_txt = self._t("clk_cap_unlocked")
            slider_val = int(cinfo["sweetspot_mhz"] or max_c)

        self.lbl_clk_live.config(
            text=self._t(
                "clk_live_readout",
                cur_txt=cur_txt,
                cap_txt=cap_txt,
                min_c=min_c,
                max_c=max_c,
                sw_cap_txt=sw_cap_txt,
            )
        )
        self.btn_clk_eff.config(text=self._t("btn_clk_max_eff_val", mhz=cinfo["efficiency_mhz"]))
        self.btn_clk_sweet.config(text=self._t("btn_clk_sweetspot_val", mhz=cinfo["sweetspot_mhz"]))

        self._clk_slider_syncing = True
        self.clk_scale.config(from_=min_c, to=max_c)
        self.clk_var.set(slider_val)
        self._clk_slider_syncing = False
        self.update_clk_preview(slider_val)
        self._set_tuning_controls_state("normal")

    def update_clk_preview(self, mhz):
        cinfo = self.clk_info or {}
        snapped = snap_clock_mhz(
            mhz,
            cinfo.get("supported_clocks") or None,
            cinfo.get("min_sm_mhz") or 210,
            cinfo.get("max_sm_mhz") or 3500,
        )
        eff = cinfo.get("efficiency_mhz")
        sweet = cinfo.get("sweetspot_mhz")
        if eff and snapped == eff:
            preview = self._t("clk_preview_max_eff", mhz=snapped)
        elif sweet and snapped == sweet:
            preview = self._t("clk_preview_sweetspot", mhz=snapped)
        else:
            preview = self._t("clk_preview_custom", mhz=snapped)
        self.lbl_clk_preview.config(text=preview, fg="#80CBC4")

    def on_clk_slider_move(self, val):
        if self._clk_slider_syncing:
            return
        try:
            self.update_clk_preview(int(float(val)))
        except Exception:
            pass

    def snap_clock_marker(self, marker):
        if not self.clk_info or not self.clk_info.get("adjustable"):
            return
        target = self.clk_info["efficiency_mhz"] if marker == "efficiency" else self.clk_info["sweetspot_mhz"]
        self.clk_var.set(target)
        self.update_clk_preview(target)
        self.apply_clock_cap_value(target)

    def apply_slider_clock_cap(self):
        self.apply_clock_cap_value(self.clk_var.get())

    def apply_clock_cap_value(self, target_mhz):
        if self._pl_busy:
            return
        cinfo = self.clk_info or {}
        snapped = snap_clock_mhz(
            target_mhz,
            cinfo.get("supported_clocks") or None,
            cinfo.get("min_sm_mhz") or 210,
            cinfo.get("max_sm_mhz") or 3500,
        )
        if self.benchmark_running:
            return
        if hasattr(self, "gpu_combo"):
            self.gpu_combo.config(state="disabled")
        self._pl_busy = True
        self._set_tuning_controls_state("disabled")
        self.lbl_log.config(text=self._t("clk_applying", mhz=snapped), fg=self.c_yellow)
        idx = self.gpu_info["smi_id"]
        repo_dir = self.get_repo_dir()
        want_wake = bool(self.wake_reapply_var.get())
        fallback_clk = self.clk_info

        def worker():
            ok = False
            readback = fallback_clk
            msg = ""
            wake_msg = None
            try:
                ok, readback, msg = set_sm_clock_cap(idx, snapped, allow_uac=True)
                if ok and want_wake:
                    _, wake_msg = configure_wake_reapply_task(
                        True, repo_dir, idx,
                        clock_min_mhz=readback.get("locked_min_mhz"),
                        clock_max_mhz=readback.get("locked_max_mhz"),
                        clock_enabled=True,
                    )
            except Exception as e:
                msg = str(e)
            try:
                self.after(0, lambda: self._finish_apply_clock_cap(ok, readback, msg, wake_msg))
            except Exception:
                pass

        threading.Thread(target=worker, daemon=True).start()

    def reset_clock_cap_clicked(self):
        if self._pl_busy:
            return
        if self.benchmark_running:
            return
        if hasattr(self, "gpu_combo"):
            self.gpu_combo.config(state="disabled")
        self._pl_busy = True
        self._set_tuning_controls_state("disabled")
        self.lbl_log.config(text=self._t("clk_resetting"), fg=self.c_yellow)
        idx = self.gpu_info["smi_id"]
        fallback_clk = self.clk_info

        def worker():
            ok = False
            readback = fallback_clk
            msg = ""
            try:
                ok, readback, msg = reset_sm_clock_cap(idx, allow_uac=True)
            except Exception as e:
                msg = str(e)
            self._safe_after(0, lambda: self._finish_apply_clock_cap(ok, readback, msg, None))

        threading.Thread(target=worker, daemon=True).start()

    def _finish_apply_clock_cap(self, ok, readback, msg, wake_msg=None):
        self.clk_info = readback
        self.sync_clock_cap_ui()
        self._tuning_finished(f"{msg} | {wake_msg}" if ok and wake_msg else msg, self.c_green if ok else self.c_red)

    def update_pl_preview(self, watts):
        stock_w = (self.pl_info or {}).get("stock_w") or 1
        pct = (float(watts) / float(stock_w)) * 100.0
        self.lbl_pl_preview.config(text=self._t("pl_target", w=int(watts), pct=f"{pct:.0f}"), fg="#FFD600")

    def on_pl_slider_move(self, val):
        if self._slider_syncing:
            return
        try:
            self.update_pl_preview(int(float(val)))
        except Exception:
            pass

    def snap_power_marker(self, marker):
        if not self.pl_info or not self.pl_info.get("adjustable"):
            return
        if marker == "eco":
            target = self.pl_info["eco_w"]
        elif marker == "stock":
            target = self.pl_info["stock_w"]
        else:
            target = int(round(self.pl_info["max_w"]))
        self.pl_var.set(target)
        self.update_pl_preview(target)
        self.apply_power_limit_value(target)

    def apply_slider_power_limit(self):
        self.apply_power_limit_value(self.pl_var.get())

    def apply_power_limit_value(self, target_w, enable_wake_after=None):
        if self._pl_busy:
            return
        if self.benchmark_running:
            return
        if hasattr(self, "gpu_combo"):
            self.gpu_combo.config(state="disabled")
        self._pl_busy = True
        self._set_tuning_controls_state("disabled")
        self.lbl_log.config(text=self._t("pl_applying", w=int(target_w)), fg=self.c_yellow)
        idx = self.gpu_info["smi_id"]
        repo_dir = self.get_repo_dir()
        want_wake = enable_wake_after if enable_wake_after is not None else bool(self.wake_reapply_var.get())
        fallback_pl = self.pl_info

        def worker():
            ok = False
            readback = fallback_pl
            msg = ""
            wake_msg = None
            try:
                ok, readback, msg = set_power_limit(idx, target_w, allow_uac=True)
                if ok:
                    if want_wake:
                        _, wake_msg = configure_wake_reapply_task(True, repo_dir, idx, target_w)
                    elif enable_wake_after is False:
                        _, wake_msg = configure_wake_reapply_task(False, repo_dir, idx, target_w)
            except Exception as e:
                msg = str(e)
            try:
                self.after(0, lambda: self._finish_apply_power_limit(ok, readback, msg, wake_msg))
            except Exception:
                pass

        threading.Thread(target=worker, daemon=True).start()

    def _finish_apply_power_limit(self, ok, readback, msg, wake_msg):
        self.pl_info = readback
        self.sync_power_limit_ui()
        self._tuning_finished(f"{msg} | {wake_msg}" if ok and wake_msg else msg, self.c_green if ok else self.c_red)

    def on_wake_reapply_toggled(self):
        if self._pl_busy:
            return
        if self.benchmark_running:
            return
        if hasattr(self, "gpu_combo"):
            self.gpu_combo.config(state="disabled")
        self._pl_busy = True
        self._set_tuning_controls_state("disabled")
        enabled = bool(self.wake_reapply_var.get())
        pl_adj = bool(self.pl_info and self.pl_info.get("adjustable"))
        cur_w = self.pl_info.get("current_w") if pl_adj else None
        target = int(round(cur_w)) if cur_w is not None else (self.pl_var.get() if pl_adj else None)
        cinfo = self.clk_info or {}
        clk_enabled = bool(cinfo.get("lock_enabled"))
        clk_min = cinfo.get("locked_min_mhz")
        clk_max = cinfo.get("locked_max_mhz")
        idx = self.gpu_info["smi_id"]
        repo_dir = self.get_repo_dir()

        def worker():
            ok = False
            msg = ""
            try:
                ok, msg = configure_wake_reapply_task(
                    enabled, repo_dir, idx, target,
                    clock_min_mhz=clk_min, clock_max_mhz=clk_max, clock_enabled=clk_enabled,
                )
            except Exception as e:
                msg = str(e)
            self._safe_after(0, lambda: self._finish_wake_toggle(ok, msg))

        threading.Thread(target=worker, daemon=True).start()

    def _finish_wake_toggle(self, ok, msg):
        self.wake_reapply_var.set(self.wake_reapply_active())
        self.sync_power_limit_ui()
        self.sync_clock_cap_ui()
        self._tuning_finished(msg, self.c_green if ok else self.c_yellow)

    def apply_quick_profile(self, mode):
        if self._pl_busy:
            return
        pl_adj = bool(self.pl_info and self.pl_info.get("adjustable"))
        clk_adj = bool(self.clk_info and self.clk_info.get("adjustable"))
        if not pl_adj and not clk_adj:
            return

        if mode == "ai":
            target_w = int(round(self.pl_info["max_w"])) if pl_adj else None
            target_clk = self.clk_info["sweetspot_mhz"] if clk_adj else None
            unlock_clks = False
            wake_after = True
        else:
            target_w = int(round(self.pl_info["stock_w"])) if pl_adj else None
            target_clk = None
            unlock_clks = True
            wake_after = False

        if self.benchmark_running:
            return
        if target_w is not None:
            self.pl_var.set(target_w)
            self.update_pl_preview(target_w)
        if target_clk is not None:
            self.clk_var.set(target_clk)
            self.update_clk_preview(target_clk)

        if hasattr(self, "gpu_combo"):
            self.gpu_combo.config(state="disabled")
        self._pl_busy = True
        self._set_tuning_controls_state("disabled")
        label = self._t("btn_ai_eff") if mode == "ai" else self._t("btn_gaming_stock")
        self.lbl_log.config(text=self._t("pl_preset_applying", preset=label), fg=self.c_yellow)
        idx = self.gpu_info["smi_id"]
        repo_dir = self.get_repo_dir()
        fallback_pl = self.pl_info
        fallback_clk = self.clk_info

        def worker():
            ok = False
            new_pl = fallback_pl
            new_clk = fallback_clk
            msg = ""
            wake_msg = None
            try:
                ok, new_pl, new_clk, msg = apply_efficiency_profile(
                    idx, target_watts=target_w, clock_max_mhz=target_clk,
                    unlock_clocks=unlock_clks, allow_uac=True,
                )
                if ok:
                    _, wake_msg = configure_wake_reapply_task(
                        wake_after, repo_dir, idx, watts=target_w,
                        clock_min_mhz=new_clk.get("locked_min_mhz"),
                        clock_max_mhz=new_clk.get("locked_max_mhz"),
                        clock_enabled=bool(new_clk.get("lock_enabled")),
                    )
            except Exception as e:
                msg = str(e)
            self._safe_after(0, lambda: self._finish_apply_profile(ok, new_pl, new_clk, msg, wake_msg))

        threading.Thread(target=worker, daemon=True).start()

    def _finish_apply_profile(self, ok, new_pl, new_clk, msg, wake_msg):
        self.pl_info = new_pl
        self.clk_info = new_clk
        self.wake_reapply_var.set(self.wake_reapply_active())
        self.sync_power_limit_ui()
        self.sync_clock_cap_ui()
        self._tuning_finished(f"{msg} | {wake_msg}" if ok and wake_msg else msg, self.c_green if ok else self.c_red)

    def _poll_power_and_wake(self):
        """Every 15 s: two Win32 calls, no process start. Detects a wake and AC/battery changes."""
        try:
            sleep_ms = get_total_sleep_ms()
            if sleep_ms is not None and self._last_sleep_ms is not None and sleep_ms - self._last_sleep_ms > 1000:
                self.after(WAKE_SETTLE_MS, lambda: self.refresh_all(log_key="log_wake_auto_refresh", force=True))
            self._last_sleep_ms = sleep_ms

            power = get_system_power_source()
            if any(power[key] != self.guard_status.get(key) for key in ("ac_online", "battery_percent")):
                self.guard_status = {**self.guard_status, **power}
                self.update_idle_guard_ui()
        finally:
            self.after(POLL_INTERVAL_MS, self._poll_power_and_wake)

    def wake_reapply_active(self):
        config = load_user_config()
        selector = self.gpu_info["smi_id"]
        return bool(selector and any(
            _gpu_selector_matches(profile.get("gpu_index"), selector) and profile.get("reapply_on_wake")
            for profile in (config.get("power_limit", {}), config.get("clock_lock", {}))
        ))

    def baseline_summary_text(self):
        base = self._matching_baseline()
        if not base:
            return self._t("baseline_none")
        if self.last_metrics and self.last_metrics.get("fp16", 0) > 0:
            delta_pct = ((self.last_metrics["fp16"] - base["fp16"]) / base["fp16"]) * 100.0
            sign = "+" if delta_pct >= 0 else ""
            return self._t(
                "baseline_compared",
                value=speed_value(base["fp16"], base.get("test")),
                ts=base["saved_at"],
                sign=sign,
                delta=delta_pct,
            )
        return self._t("baseline_saved_only", value=speed_value(base["fp16"], base.get("test")), ts=base["saved_at"])

    def save_current_baseline(self):
        if not self.last_metrics or not self.gpu_info.get("smi_id"):
            return
        save_benchmark_baseline(self.gpu_info["smi_id"], self._gpu_display_name(), self.last_metrics)
        self.lbl_baseline_delta.config(text=self.baseline_summary_text(), fg="#00E676")
        self.lbl_log.config(text=self._t("log_baseline_saved"), fg=self.c_green)

    def _clear_measurement(self):
        self.last_metrics = self.last_benchmark_args = self.last_speed = None
        self.btn_save_baseline.config(state="disabled")
        self.btn_copy_result.config(state="disabled")
        self.lbl_status_badge.config(text="—")
        self.lbl_tflops_big.config(text="—")
        self.lbl_tflops_subtitle.config(text=self._t("bench_tflops_default_sub"))
        for widget in (self.lbl_m_fp16, self.lbl_m_bf16, self.lbl_m_tf32, self.lbl_m_fp32):
            widget.config(text="—")


    def on_gpu_selected(self, event=None):
        if not self.gpus or self.gpu_combo.current() < 0:
            return
        self.selected_gpu_idx = self.gpu_combo.current()
        self.gpu_info = self.gpus[self.selected_gpu_idx]
        self._clear_measurement()
        self.wake_reapply_var.set(self.wake_reapply_active())
        self._show_system_state()
        self.lbl_baseline_delta.config(text=self.baseline_summary_text())
        # The sliders still hold the previous GPU's range until its values arrive.
        self._set_tuning_controls_state("disabled")
        self.refresh_gpu_state()

    def _guard_ui(self):
        """(button text, button color, detail line) for the current Idle Guard status."""
        return translate_idle_guard_ui(self.lang, self.guard_status)

    def firmware_detail_text(self):
        csm = self._t("fw_csm_off") if self.fw_is_uefi else self._t("fw_csm_on")
        wake = f" | {self._t('wake_label', wake=self.s3_wake)}" if self.s3_wake else ""
        _, s3_detail = translate_s3_status(
            self.lang, self.s3_status, self.fw_is_uefi, self.gpu_info.get("arch")
        )
        if not s3_detail:
            s3_detail = self.s3_status.get("detail", "")
        guard_line = self._guard_ui()[2]
        extra = f"\n{guard_line}" if guard_line else ""
        return f"{csm}{wake}\n{s3_detail}{extra}"

    def open_program(self):
        """The window for setup, switches, USB stick and new versions."""
        name = "Universal-GPU-Unlock.exe"
        program = self.get_repo_path(name)
        if not os.path.exists(program):
            self.lbl_log.config(text=self._t("log_not_found", rel_path=name), fg=self.c_red)
            return
        os.startfile(program)

    def export_boot_log_clicked(self):
        if getattr(self, "_export_busy", False):
            return
        self._export_busy = True
        self.btn_export_log.config(state="disabled", text=self._t("btn_exporting_log"))
        self.lbl_log.config(text=self._t("log_export_searching"), fg=self.c_yellow)
        repo_dir = self.get_repo_dir()

        def worker():
            ok, latest_path, msg, s3_status = False, None, "", None
            try:
                ok, latest_path, msg = export_latest_boot_logs(repo_dir=repo_dir, max_files=10, allow_uac=True)
                if ok and latest_path:
                    s3_status = get_s3_armed_status()
            except Exception as e:
                msg = str(e)
            self._safe_after(0, lambda: self._finish_export_boot_log(ok, latest_path, msg, s3_status))

        threading.Thread(target=worker, daemon=True).start()

    def _finish_export_boot_log(self, ok, latest_path, msg, s3_status):
        self._export_busy = False
        self.btn_export_log.config(state="normal", text=self._t("btn_export_log"))
        if ok and latest_path:
            self.s3_status = s3_status or self.s3_status
            self._show_system_state()
            self.lbl_log.config(text=msg, fg=self.c_green)
            try:
                if os.name == "nt":
                    norm_path = os.path.normpath(latest_path)
                    if '"' not in norm_path:
                        subprocess.Popen(f'explorer.exe /select,"{norm_path}"')
            except Exception:
                pass
        else:
            self.lbl_log.config(text=msg, fg=self.c_yellow)

    def create_card(self, parent, col, title, val_text, val_color=None):
        if val_color is None:
            val_color = self.c_text_bright
        card = tk.Frame(parent, bg=self.c_card, highlightbackground=self.c_card_border, highlightthickness=1)
        card.grid(row=0, column=col, padx=4, sticky="nsew")

        lbl_title = tk.Label(card, text=title, font=self._font(8, "bold"), fg=self.c_text_dim, bg=self.c_card)
        lbl_title.pack(anchor="w", padx=12, pady=(10, 2))
        lbl_val = tk.Label(card, text=val_text, font=self._font(10, "bold"), fg=val_color, bg=self.c_card)
        lbl_val.pack(anchor="w", padx=12, pady=(0, 4))
        self._last_card_title = lbl_title
        self._last_card_val = lbl_val
        if col == 0:
            self.lbl_card_val_gpu = lbl_val
        return card

    def create_metric_col(self, parent, col, title, initial_val):
        frame = tk.Frame(parent, bg=self.c_card)
        frame.grid(row=0, column=col, sticky="nsew")
        lbl_title = tk.Label(frame, text=title, font=self._font(9), fg=self.c_text_dim, bg=self.c_card)
        lbl_title.pack()
        lbl_val = tk.Label(frame, text=initial_val, font=self._font(12, "bold"), fg=self.c_text_bright, bg=self.c_card)
        lbl_val.pack()
        return lbl_val, lbl_title

    def update_idle_guard_ui(self):
        text, color, _ = self._guard_ui()
        self.btn_guard.config(text=text, bg=color)
        self.lbl_fw_detail.config(text=self.firmware_detail_text())

    def toggle_idle_guard(self):
        want_enable = not (self.guard_status.get("active") or guard_drains_battery(self.guard_status))
        self.lbl_log.config(text=self._t("log_guard_applying"), fg=self.c_yellow)
        self.btn_guard.config(state="disabled")

        def worker():
            try:
                ok, msg = set_idle_guard(want_enable, allow_uac=True)
                active = get_idle_guard_status()
            except Exception as error:
                ok, msg, active = False, str(error), None
            self._safe_after(0, lambda: self._finish_toggle_idle_guard(ok, msg, active))

        try:
            threading.Thread(target=worker, daemon=True).start()
        except RuntimeError as error:
            self._finish_toggle_idle_guard(False, str(error), None)

    def _finish_toggle_idle_guard(self, ok, msg, active):
        self.btn_guard.config(state="normal")
        if not ok and active:
            self.guard_status = active
            self.update_idle_guard_ui()
        if not ok:
            self.lbl_log.config(text=self._t("log_guard_failed", err=msg), fg=self.c_red)
            return
        self.guard_status = active
        self.update_idle_guard_ui()
        if active.get("partial"):
            msg_key, msg_col = "guard_mobile_partial", "#FFAB00"
        elif active.get("active"):
            mobile = self.guard_status.get("mobile_platform")
            msg_key = "log_guard_enabled_mobile" if mobile else "log_guard_enabled"
            msg_col = "#FFAB00" if guard_drains_battery(self.guard_status) else self.c_green
        else:
            msg_key, msg_col = "log_guard_disabled", self.c_text_dim
        self.lbl_log.config(text=self._t(msg_key), fg=msg_col)
        # A refresh started before the toggle would bring back the old state: start a new one.
        self.refresh_all(log_key=None, force=True)

    # --- Background refresh -------------------------------------------------
    # All queries below start gpu-unlock.exe or nvidia-smi and may take seconds, so they run
    # in workers. Only the _apply_* and _show_* methods touch widgets, always on the Tk thread.

    def refresh_all(self, log_key="log_refreshed", force=False):
        """Reload everything. log_key is the message shown when done (None: keep the current one)."""
        if self._system_refresh_running and not force:
            return
        self._system_refresh_running = True
        self._system_refresh_seq += 1
        seq = self._system_refresh_seq
        self.btn_refresh.config(state="disabled")
        self.refresh_gpu_state()

        def worker():
            try:
                state = read_system_state()
            except Exception:
                state = None
            self._safe_after(0, lambda: self._apply_system_state(seq, state, log_key))

        threading.Thread(target=worker, daemon=True).start()

    def _apply_system_state(self, seq, state, log_key):
        if seq != self._system_refresh_seq:
            return
        self._system_refresh_running = False
        self.btn_refresh.config(state="normal")
        if state is None:
            return
        if self._pl_busy or self.benchmark_running:
            self._safe_after(300, lambda: self._apply_system_state(seq, state, log_key))
            return
        old_selector = self.gpu_info.get("smi_id")
        self.gpus = state["gpus"]
        if not self.gpus:
            self._gpu_refresh_seq += 1
            self._gpu_refresh_pending = False
            self.gpu_info = {"smi_id": None, "name": "", "arch": "—", "vram": "—"}
            self._clear_measurement()
            self._set_tuning_controls_state("disabled")
            self.lbl_card_val_gpu.config(text=self._t("gpu_not_detected"))
            self.lbl_arch.config(text="—")
            self.lbl_card_val_rebar.config(text="—")
            self.lbl_rebar_detail.config(text="")
            self.btn_run.config(state="disabled")
            if hasattr(self, "gpu_combo"):
                self.gpu_combo.set("")
                self.gpu_combo.config(values=(), state="disabled")
            return
        if old_selector is None:
            self.btn_run.config(state="normal")
            if hasattr(self, "gpu_combo"):
                self.gpu_combo.config(state="readonly")
        self.selected_gpu_idx = next((i for i,g in enumerate(self.gpus)
                                      if old_selector and g.get("smi_id") == old_selector), 0)
        self.gpu_info = self.gpus[self.selected_gpu_idx]
        if not old_selector or self.gpu_info.get("smi_id") != old_selector:
            self._clear_measurement()
            self._set_tuning_controls_state("disabled")
        if hasattr(self, "gpu_combo"):
            self.gpu_combo["values"] = [
                f"GPU {g['index']}: {g['name'] or self._t('gpu_not_detected')}" for g in self.gpus
            ]
            self.gpu_combo.current(self.selected_gpu_idx)
        self.wake_reapply_var.set(self.wake_reapply_active())
        self.fw_mode, self.fw_is_uefi = state["firmware"]
        self.s3_wake = state["s3_wake"]
        self.s3_status = state["s3_status"]
        self.guard_status = state["guard_status"]
        self._show_system_state()
        self.update_idle_guard_ui()
        if not old_selector or self.gpu_info.get("smi_id") != old_selector:
            self.refresh_gpu_state()
        if log_key and not self.benchmark_running and not self._pl_busy:
            self.lbl_log.config(text=self._t(log_key), fg=self.c_green)

    def _show_boot_result(self):
        """Answer "is my card unlocked?" from the boot log, without a speed test."""
        text, color = translate_boot_result(self.lang, self.s3_status)
        colors = {"green": self.c_green, "yellow": self.c_yellow, "red": self.c_red, "dim": self.c_text_dim}
        self.lbl_boot.config(text=text, fg=colors[color], font=self._font(9, "bold"))

    def _show_system_state(self):
        """Update the GPU and firmware/S3 cards from the current fields."""
        self.lbl_card_val_gpu.config(text=self._gpu_display_name())
        self.lbl_arch.config(
            text=self._t("hw_arch_vram", arch=self.gpu_info["arch"], vram=self.gpu_info["vram"])
        )
        self._show_boot_result()
        self.lbl_card_val_s3.config(text=self._s3_card_headline(), fg=self._s3_card_colors())
        self.lbl_fw_detail.config(text=self.firmware_detail_text())

    def refresh_gpu_state(self):
        """Reload ReBAR, power limit and clocks of the selected GPU."""
        self._gpu_refresh_pending = True
        self._gpu_refresh_seq += 1
        seq = self._gpu_refresh_seq
        smi_id, name = self.gpu_info["smi_id"], self._gpu_display_name()

        def worker():
            try:
                state = read_gpu_state(smi_id, name)
            except Exception:
                state = None
            self._safe_after(0, lambda: self._apply_gpu_state(seq, state))

        threading.Thread(target=worker, daemon=True).start()

    def _set_gpu_state(self, state):
        self.bar1, self.fb, self.rebar_active = state["rebar"]
        self.pl_info = state["pl_info"]
        self.clk_info = state["clk_info"]

    def _apply_gpu_state(self, seq, state):
        if seq != self._gpu_refresh_seq:
            return
        if self._pl_busy:
            # A power or clock change is running and these values may predate it. The refresh
            # stays pending, and _tuning_finished reads again.
            return
        self._gpu_refresh_pending = False
        if state is None:
            return
        self._set_gpu_state(state)
        rebar_txt, rebar_color, bar_sub = self._rebar_texts(include_bios_hint=True)
        self.lbl_card_val_rebar.config(text=rebar_txt, fg=rebar_color)
        self.lbl_rebar_detail.config(text=bar_sub)
        self.sync_power_limit_ui()
        self.sync_clock_cap_ui()
        self.lbl_baseline_delta.config(text=self.baseline_summary_text())

    def _tuning_finished(self, msg, color):
        """Common end of every power/clock action, after the caller has synced its controls."""
        self._pl_busy = False
        if hasattr(self, "gpu_combo") and not self.benchmark_running:
            self.gpu_combo.config(state="readonly")
        self.lbl_log.config(text=msg, fg=color)
        if self._gpu_refresh_pending:
            self.refresh_gpu_state()

    def start_benchmark_thread(self):
        if self.benchmark_running or self._pl_busy:
            return
        self.benchmark_running = True
        if hasattr(self, "gpu_combo"):
            self.gpu_combo.config(state="disabled")
        self.btn_run.config(state="disabled", text=self._t("btn_running_bench"), bg="#555555")
        self.lbl_status_badge.config(text=self._t("badge_running"))
        self.lbl_log.config(text=self._t("log_bench_init"), fg=self.c_yellow)
        threading.Thread(target=self.run_benchmark_worker, args=(dict(self.gpu_info),), daemon=True).start()

    def run_benchmark_worker(self, gpu):
        def deliver(callback):
            def when_current():
                if self.gpu_info != gpu:
                    self.finish_benchmark_error(self._t("gpu_not_detected"))
                else:
                    callback()
            self._safe_after(0, when_current)

        try:
            # Without a working PyTorch, gpu-unlock.exe measures.
            if not gpu.get("torch_ok") and cli_available():
                if len(self.gpus) > 1 and not gpu.get("pci_bus_id"):
                    raise RuntimeError(self._t("gpu_not_detected"))
                speed = run_builtin_speed_test(gpu.get("pci_bus_id"))
                deliver(lambda: self.display_builtin_speed(speed))
                return
            import torch
            if not torch.cuda.is_available():
                self._safe_after(0, lambda: self.finish_benchmark_error(self._t("log_cuda_unavail")))
                return

            dev_idx = gpu["index"]

            def show_step(name):
                self._safe_after(0, lambda: self.lbl_log.config(text=self._t(f"bench_step_{name}", idx=dev_idx)))

            bench = run_tensor_benchmark(torch, dev_idx, on_step=show_step)
            (ms_fp16, fp16), (ms_bf16, bf16) = bench["fp16"], bench["bf16"]
            (ms_tf32, tf32), (ms_fp32, fp32) = bench["tf32"], bench["fp32"]
            deliver(lambda: self.display_benchmark_results(
                fp16, ms_fp16, bf16, ms_bf16, tf32, ms_tf32, fp32, ms_fp32,
                bench["verdict"], bench["tensor_cuda_ratio"], bench["profile"],
            ))

        except ImportError as e:
            if getattr(e, "name", None) == "torch" or "No module named 'torch'" in str(e):
                guide = get_torch_install_guidance()
                msg = self._t("log_torch_missing", py=guide["python_version"], cmd=guide["command"])
                if guide["note"]:
                    msg = f"{msg} ({guide['note']})"
            else:
                msg = str(e)
            self._safe_after(0, lambda err=msg: self.finish_benchmark_error(err))
        except Exception as e:
            self._safe_after(0, lambda err=str(e): self.finish_benchmark_error(err))

    def display_benchmark_results(self, fp16, ms16, bf16, msbf, tf32, mstf, fp32, ms32, verdict, ratio, profile):
        code = verdict["code"]
        self.last_benchmark_args = (fp16, ms16, bf16, msbf, tf32, mstf, fp32, ms32, verdict, ratio, profile)
        self.last_speed = None
        self._remember_metrics({"fp16": fp16, "bf16": bf16, "tf32": tf32, "fp32": fp32, "test": "pytorch"}, code == "STOCK")
        fmla_ratio = verdict.get("fmla_ratio")
        gpu_util = verdict.get("gpu_util")

        headline_val = f"{bf16:.2f} TFLOPS (BF16)" if (verdict.get("unlocked_via") == "bf16" and bf16 > 0) else f"{fp16:.2f} TFLOPS"
        self.lbl_tflops_big.config(text=headline_val)
        fmla_sub = self._t("bench_fmla_sub", fmla=fmla_ratio) if fmla_ratio is not None else ""
        load_sub = self._t("bench_pre_load", util=gpu_util) if gpu_util is not None else ""
        self.lbl_tflops_subtitle.config(
            text=self._t("bench_tflops_subtitle", fmla_sub=fmla_sub, load_sub=load_sub)
        )
        for label in (self.lbl_m_bf16, self.lbl_m_tf32, self.lbl_m_fp32):
            label.config(font=self._font(12, "bold"), fg=self.c_text_bright)
        self.lbl_m_fp16.config(text=self._t("metric_tflops_ms", val=fp16, ms=ms16))
        self.lbl_m_bf16.config(text=self._t("metric_tflops", val=bf16) if bf16 > 0 else self._t("na_value"))
        self.lbl_m_tf32.config(text=self._t("metric_tflops", val=tf32) if tf32 > 0 else self._t("na_value"))
        self.lbl_m_fp32.config(text=self._t("metric_tflops_ms", val=fp32, ms=ms32))
        self.lbl_baseline_delta.config(text=self.baseline_summary_text(), fg="#82B1FF")

        if code == "UNLOCKED":
            self.lbl_tflops_big.config(fg=self.c_green)
            self.lbl_status_badge.config(text=self._t("badge_status_unlocked"), bg="#00C853", fg="#FFFFFF")
            log_text = self._t("bench_verdict_unlocked", ratio=ratio)
            if verdict.get("under_load") and gpu_util is not None:
                log_text += self._t("bench_verdict_unlocked_ext", util=gpu_util)
            default_w = (self.pl_info or {}).get("default_w") or 0
            if default_w >= 300:
                log_text += self._t("eff_tip_unlocked")
            self.lbl_log.config(text=log_text, fg=self.c_green)
        elif code == "UNLOCKED_UNDER_LOAD":
            self.lbl_tflops_big.config(fg=self.c_green)
            self.lbl_status_badge.config(text=self._t("badge_status_unlocked_load"), bg="#00C853", fg="#FFFFFF")
            log_text = self._t("bench_verdict_under_load", util=gpu_util, fmla=fmla_ratio)
            self.lbl_log.config(text=log_text, fg=self.c_yellow)
        elif code == "EXTERNAL_LOAD":
            self.lbl_tflops_big.config(fg=self.c_yellow)
            self.lbl_status_badge.config(
                text=self._t("badge_status_external_load", util=gpu_util), bg="#FFAB00", fg="#121212"
            )
            log_text = self._t("bench_verdict_external_load", util=gpu_util)
            self.lbl_log.config(text=log_text, fg=self.c_yellow)
        elif code == "UNLOCKED_LOW_TFLOPS":
            self.lbl_tflops_big.config(fg=self.c_yellow)
            self.lbl_status_badge.config(text=self._t("badge_status_low_tflops"), bg="#FFAB00", fg="#121212")
            log_text = self._t(
                "bench_verdict_low_tflops",
                fmla=fmla_ratio,
                fp16=fp16,
                thresh=profile["threshold"],
            )
            self.lbl_log.config(text=log_text, fg=self.c_yellow)
        elif code == "TURING_UNVERIFIED":
            self.lbl_tflops_big.config(fg=self.c_yellow)
            self.lbl_status_badge.config(text=self._t("badge_status_turing_unverified"), bg="#FFAB00", fg="#121212")
            log_text = self._t(
                "bench_verdict_turing_unverified",
                fp16=fp16,
                full=verdict.get("full_threshold") or profile.get("full_threshold") or profile["threshold"],
            )
            self.lbl_log.config(text=log_text, fg=self.c_yellow)
        elif code == "BF16_UNVERIFIED":
            self.lbl_tflops_big.config(fg=self.c_yellow)
            self.lbl_status_badge.config(text=self._t("badge_status_bf16_unverified"), bg="#FFAB00", fg="#121212")
            self.lbl_log.config(text=self._t("bench_verdict_bf16_unverified", fp16=fp16), fg=self.c_yellow)
        elif code == "NO_TENSOR_CORES":
            self.lbl_tflops_big.config(fg="#80D8FF")
            self.lbl_status_badge.config(text=self._t("badge_status_no_tensor"), bg="#263238", fg="#FFFFFF")
            log_text = self._t("bench_verdict_no_tensor")
            self.lbl_log.config(text=log_text, fg="#80D8FF")
        else:
            self.lbl_tflops_big.config(fg=self.c_red)
            self.lbl_status_badge.config(text=self._t("badge_status_rate_limited"), bg="#D50000", fg="#FFFFFF")
            log_text = self._t("bench_verdict_rate_limited", fp16=fp16, thresh=profile["threshold"])
            self.lbl_log.config(text=log_text, fg=self.c_red)

        self._benchmark_finished()

    def display_builtin_speed(self, speed):
        """Show the result of the speed test of gpu-unlock.exe.

        matmul_tflops fits the PyTorch results. The verdict and the percent come from a test close to the peak."""
        self.last_speed = speed
        self.last_benchmark_args = None
        verdict = speed["verdict"]
        percent = min(speed.get("percent_of_peak") or 0.0, 100.0)
        tflops = speed.get("matmul_tflops")
        measured, test = (tflops, "builtin") if tflops else (percent, "percent")
        value = speed_value(measured, test) if measured else self._t("na_value")
        self.last_metrics = None
        # A value from a busy card is shown, but not kept for comparing or copying.
        if measured and not speed.get("busy"):
            self._remember_metrics({"fp16": measured, "test": test}, verdict == "STOCK")
        badge, badge_bg, badge_fg, text_key, color = {
            "UNLOCKED": ("badge_status_unlocked", "#00C853", "#FFFFFF", "speed_unlocked", self.c_green),
            "STOCK": ("badge_status_rate_limited", "#D50000", "#FFFFFF", "speed_stock", self.c_red),
        }.get(verdict, ("badge_status_bf16_unverified", "#FFAB00", "#121212", "speed_unsure", self.c_yellow))
        if speed.get("busy"):
            text_key, color = "speed_busy", self.c_yellow
        self.lbl_status_badge.config(text=self._t(badge), bg=badge_bg, fg=badge_fg)
        self.lbl_tflops_big.config(text=value, fg=color)
        subtitle = self._t("speed_subtitle", percent=percent) if percent else self._t("bench_tflops_default_sub")
        self.lbl_tflops_subtitle.config(text=subtitle)
        self.lbl_m_fp16.config(text=value)
        for label in (self.lbl_m_bf16, self.lbl_m_tf32, self.lbl_m_fp32):
            label.config(text=self._t("only_pytorch"), font=self._font(10), fg=self.c_text_dim)
        self.lbl_baseline_delta.config(text=self.baseline_summary_text(), fg="#82B1FF")
        self.lbl_log.config(text=self._t(text_key, percent=percent), fg=color)
        self._benchmark_finished()

    def _remember_metrics(self, metrics, is_stock):
        """Keep the values for the comparison. A measurement of the locked card is saved by itself."""
        metrics["stock"] = is_stock
        self.last_metrics = metrics
        self.btn_save_baseline.config(state="normal")
        self.btn_copy_result.config(state="normal")
        smi_id = self.gpu_info.get("smi_id")
        if is_stock and smi_id and not self._matching_baseline():
            save_benchmark_baseline(smi_id, self._gpu_display_name(), metrics)

    def _matching_baseline(self):
        """The saved value, if it was measured with the same test as the current one."""
        base = load_benchmark_baseline(self.gpu_info.get("smi_id"))
        if not base or not base.get("fp16"):
            return None
        if self.last_metrics and base.get("test", "pytorch") != self.last_metrics["test"]:
            return None
        return base

    def _benchmark_finished(self):
        self.btn_run.config(state="normal", text=self._t("btn_run_bench"), bg="#00C853")
        self.benchmark_running = False
        if hasattr(self, "gpu_combo"):
            self.gpu_combo.config(state="readonly")

    def finish_benchmark_error(self, err_msg):
        self.lbl_status_badge.config(text=self._t("badge_status_error"), bg="#D50000")
        self.lbl_log.config(text=self._t("bench_error_msg", err=err_msg), fg=self.c_red)
        self._benchmark_finished()


if __name__ == "__main__":
    app = GpuUnlockApp()
    app.mainloop()
