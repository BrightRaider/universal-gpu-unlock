# SPDX-License-Identifier: GPL-2.0-only
"""Unit tests for SM clock-cap parsing, Ada/Ampere/Turing presets, and wake reapply."""
import io
import json
import os
import re
import string
import sys
import shutil
import subprocess
import tempfile
import unittest
from contextlib import redirect_stdout
from unittest import mock

TOOLS_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "tools"))
if TOOLS_DIR not in sys.path:
    sys.path.insert(0, TOOLS_DIR)

import dashboard_i18n as di18n  # noqa: E402
import gu_benchmark  # noqa: E402
import gu_boot_logs  # noqa: E402
import gu_cli  # noqa: E402
import gu_config  # noqa: E402
import gu_gpu  # noqa: E402
import gu_idle_guard  # noqa: E402
import gu_system_info  # noqa: E402
import gu_tuning  # noqa: E402


SAMPLE_SUPPORTED_4090 = "\n".join(
    ["    Supported Clocks", "        Memory : 10501 MHz"]
    + [f"            Graphics : {mhz} MHz" for mhz in range(3105, 209, -15)]
    + ["        Memory : 810 MHz", "            Graphics : 210 MHz"]
)


FAKE_CLI = r"C:\fake\gpu-unlock.exe"


class ClockCapTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self._cfg_patch = mock.patch.object(gu_config, "get_config_dir", return_value=self._tmp.name)
        self._cfg_patch.start()
        # No test may reach the real gpu-unlock.exe: it would read, or even change, this PC.
        # Tests that cover the CLI path patch gu_cli.find_gpu_unlock_cli and gu_cli.run_cli_json themselves.
        self._cli_patch = mock.patch.object(gu_cli, "find_gpu_unlock_cli", return_value=None)
        self._cli_patch.start()
        # Saving a language writes lang.cfg to every boot volume: no test may touch a plugged-in stick.
        self._roots_patch = mock.patch.object(gu_boot_logs, "_list_log_search_roots", return_value=[])
        self._roots_patch.start()

    def tearDown(self):
        self._roots_patch.stop()
        self._cli_patch.stop()
        self._cfg_patch.stop()
        self._tmp.cleanup()

    def test_wake_task_requires_a_stable_gpu_and_preserves_state_on_failure(self):
        first = "GPU-12345678-2222-3333-4444-123456789abc"
        second = "GPU-87654321-2222-3333-4444-123456789abc"
        self.assertEqual(gu_gpu.cuda_gpu_uuid(mock.Mock(uuid=first)), first)
        self.assertIsNone(gu_gpu.cuda_gpu_uuid(mock.Mock(uuid=0)))
        with mock.patch.object(gu_cli.os, "name", "nt"), \
                mock.patch.object(gu_cli, "trusted_windows_exe", return_value=r"C:\Windows\System32\nvidia-smi.exe"), \
                mock.patch.object(gu_tuning, "_change_windows_wake_task", return_value=True) as task:
            self.assertTrue(gu_tuning.configure_wake_reapply_task(True, ".", first, watts=400)[0])
            self.assertIn(first, task.call_args.args[0])
            self.assertNotIn("quick_check.py", task.call_args.args[0])
            self.assertFalse(gu_tuning.configure_wake_reapply_task(True, ".", second)[0])
            self.assertEqual(task.call_count, 1)

            task.return_value = False
            self.assertFalse(gu_tuning.configure_wake_reapply_task(False, ".")[0])
            saved = gu_config.load_user_config()["power_limit"]
            self.assertTrue(saved["reapply_on_wake"])
            self.assertEqual(saved["gpu_index"], first)

    def test_parse_and_snap_discrete_clocks(self):
        clocks = gu_tuning._parse_supported_graphics_clocks(SAMPLE_SUPPORTED_4090)
        self.assertEqual(clocks[0], 210)
        self.assertEqual(clocks[-1], 3105)
        self.assertEqual(len(clocks), len(set(clocks)))
        self.assertEqual(gu_tuning.snap_clock_mhz(2300, clocks, 210, 3105), 2295)
        self.assertEqual(gu_tuning.snap_clock_mhz(2450, clocks, 210, 3105), 2445)
        self.assertEqual(gu_tuning.snap_clock_mhz(100, clocks, 210, 3105), 210)
        self.assertEqual(gu_tuning.snap_clock_mhz(4000, clocks, 210, 3105), 3105)

    def test_3050_a_laptop_takes_ada_profile_before_generic_3050(self):
        for suffix in ("Laptop GPU", "Mobile"):
            name = "NVIDIA GeForce RTX 3050 A " + suffix
            profile = gu_benchmark.resolve_card_profile(name, 8, 9, 14)
            self.assertEqual(profile["stock_typical"], 13.6)
            self.assertTrue(gu_tuning.resolve_clock_cap_presets(name, 210, 2355, [])["is_ada"])
        self.assertFalse(gu_tuning.resolve_clock_cap_presets("RTX 3050 Laptop", 210, 2355, [])["is_ada"])

    def test_architecture_presets(self):
        ada_clocks = list(range(210, 3120, 15))
        ada = gu_tuning.resolve_clock_cap_presets("NVIDIA GeForce RTX 4090", 210, 3105, ada_clocks)
        self.assertTrue(ada["is_ada"])
        self.assertEqual(ada["efficiency_mhz"], 2295)
        self.assertEqual(ada["sweetspot_mhz"], 2445)

        ada_ws = gu_tuning.resolve_clock_cap_presets("NVIDIA RTX 6000 Ada Generation", 210, 2955, list(range(210, 2970, 15)))
        self.assertTrue(ada_ws["is_ada"])
        self.assertEqual(ada_ws["efficiency_mhz"], 2295)
        self.assertEqual(ada_ws["sweetspot_mhz"], 2445)

        ada_mid = gu_tuning.resolve_clock_cap_presets("NVIDIA GeForce RTX 4060 Ti", 210, 2685, ada_clocks)
        self.assertTrue(ada_mid["is_ada"])
        self.assertEqual(ada_mid["efficiency_mhz"], 2100)
        self.assertEqual(ada_mid["sweetspot_mhz"], 2280)

        ada_mob = gu_tuning.resolve_clock_cap_presets("NVIDIA GeForce RTX 4050 Laptop GPU", 210, 2355, ada_clocks)
        self.assertTrue(ada_mob["is_ada"])
        self.assertEqual(ada_mob["efficiency_mhz"], 1830)
        self.assertEqual(ada_mob["sweetspot_mhz"], 1995)

        amp_clocks = list(range(210, 2115, 15))
        amp = gu_tuning.resolve_clock_cap_presets("NVIDIA GeForce RTX 3090", 210, 2100, amp_clocks)
        self.assertFalse(amp["is_ada"])
        self.assertLess(amp["efficiency_mhz"], amp["sweetspot_mhz"])
        self.assertIn(amp["efficiency_mhz"], amp_clocks)
        self.assertIn(amp["sweetspot_mhz"], amp_clocks)
        self.assertLess(amp["sweetspot_mhz"], 1900)

        amp_mid = gu_tuning.resolve_clock_cap_presets("NVIDIA GeForce RTX 3070", 210, 2025, amp_clocks)
        self.assertEqual(amp_mid["efficiency_mhz"], 1575)
        self.assertEqual(amp_mid["sweetspot_mhz"], 1725)

        rtx2050 = gu_tuning.resolve_clock_cap_presets("NVIDIA GeForce RTX 2050", 210, 1740, amp_clocks)
        self.assertEqual(rtx2050["efficiency_mhz"], 1350)
        self.assertEqual(rtx2050["sweetspot_mhz"], 1485)

    def test_get_clock_cap_info_and_config_state(self):
        gu_tuning._save_clock_lock_state(0, True, min_mhz=210, max_mhz=2295, reapply_on_wake=True)

        def fake_hidden(cmd):
            joined = " ".join(str(x) for x in cmd)
            if "clocks.current.sm" in joined:
                return "NVIDIA GeForce RTX 4090, 2295, 3105, Active\n"
            if "SUPPORTED_CLOCKS" in joined:
                return SAMPLE_SUPPORTED_4090
            raise RuntimeError(f"Unexpected cmd: {cmd}")

        with mock.patch.object(gu_cli, "find_nvidia_smi", return_value="nvidia-smi"), \
             mock.patch.object(gu_cli, "run_hidden", side_effect=fake_hidden):
            info = gu_tuning.get_clock_cap_info(0)

        self.assertTrue(info["adjustable"])
        self.assertEqual(info["current_sm_mhz"], 2295)
        self.assertEqual(info["min_sm_mhz"], 210)
        self.assertEqual(info["max_sm_mhz"], 3105)
        self.assertTrue(info["sw_power_cap"])
        self.assertTrue(info["lock_enabled"])
        self.assertEqual(info["locked_max_mhz"], 2295)

    def test_set_power_and_clock_limits_and_profile(self):
        recorded = []
        current_pl = [450.0]

        def fake_hidden(cmd):
            joined = " ".join(cmd)
            if "power.draw" in joined:
                return f"40.0, {current_pl[0]}, 450.0, 150.0, 450.0\n"
            if "clocks.current.sm" in joined:
                return "NVIDIA GeForce RTX 4090, 345, 3105, Not Active\n"
            if "SUPPORTED_CLOCKS" in joined:
                return SAMPLE_SUPPORTED_4090
            raise RuntimeError(f"Unexpected query: {cmd}")

        def fake_batch(cmds, allow_uac=True, action_label="GPU tuning"):
            recorded.append((cmds, allow_uac))
            for args in cmds:
                if "-pl" in args:
                    current_pl[0] = float(args[args.index("-pl") + 1])
            return True, ""

        with mock.patch.object(gu_cli, "find_nvidia_smi", return_value="nvidia-smi"), \
             mock.patch.object(gu_cli, "run_hidden", side_effect=fake_hidden), \
             mock.patch.object(gu_tuning, "_run_nvidia_smi_batch", side_effect=fake_batch):
            ok, clk_info, msg = gu_tuning.set_sm_clock_cap(0, 2300, allow_uac=True)
            self.assertTrue(ok, msg)
            self.assertEqual(recorded[-1][0], [["-i", "0", "-lgc", "210,2295"]])
            self.assertTrue(clk_info["lock_enabled"])
            self.assertEqual(clk_info["locked_max_mhz"], 2295)

            recorded.clear()
            ok_pl, _, msg_pl = gu_tuning.set_power_limit(0, 450, allow_uac=False)
            self.assertTrue(ok_pl, msg_pl)
            self.assertEqual(recorded[0][0], [["-i", "0", "-pl", "450"]])
            self.assertFalse(recorded[0][1])  # allow_uac=False must reach the batch runner

            # Gaming / Stock profile clears -lgc in a single batch call
            recorded.clear()
            ok_prof, _, clk_after, _ = gu_tuning.apply_efficiency_profile(0, target_watts=450, unlock_clocks=True)
            self.assertTrue(ok_prof)
            self.assertEqual(recorded[0][0], [["-i", "0", "-pl", "450"], ["-i", "0", "-rgc"]])
            self.assertFalse(clk_after["lock_enabled"])

    def test_laptop_card_profiles_and_plm_decode(self):
        p_desktop = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 4090", 8, 9, 128)
        p_laptop_4090 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 4090 Laptop GPU", 8, 9, 76)
        p_laptop_4080 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 4080 Laptop GPU", 8, 9, 58)
        p_laptop_4070 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 4070 Laptop GPU", 8, 9, 36)
        p_laptop_4060 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 4060 Laptop GPU", 8, 9, 24)
        p_laptop_4050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 4050 Laptop GPU", 8, 9, 20)
        p_mobile_4050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 4050 Mobile", 8, 9, 20)
        p_maxq_4050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 4050 Max-Q", 8, 9, 20)
        p_desktop_3080 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3080", 8, 6, 68)
        p_desktop_3080ti = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3080 Ti", 8, 6, 80)
        p_laptop_3080ti = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3080 Ti Laptop GPU", 8, 6, 58)
        p_mobile_3080ti = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3080 Ti Mobile", 8, 6, 58)
        p_maxq_3080ti = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3080 Ti Max-Q", 8, 6, 58)
        p_laptop_3080 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3080 Laptop GPU", 8, 6, 48)
        p_desktop_3070 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3070", 8, 6, 46)
        p_laptop_3070 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3070 Laptop GPU", 8, 6, 40)
        p_desktop_3050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3050", 8, 6, 20)
        p_laptop_3050ti = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3050 Ti Laptop GPU", 8, 6, 20)
        p_mobile_3050ti = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3050 Ti Mobile", 8, 6, 20)
        p_maxq_3050ti = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3050 Ti Max-Q", 8, 6, 20)
        p_laptop_3050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3050 Laptop GPU", 8, 6, 16)
        p_laptop_3050_4gb = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3050 4GB Laptop GPU", 8, 6, 16)
        p_laptop_3050_6gb = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3050 6GB Laptop GPU", 8, 6, 20)
        p_mobile_3050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3050 Mobile", 8, 6, 16)
        p_2050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2050", 8, 6, 16)
        p_laptop_2050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2050 Laptop GPU", 8, 6, 16)
        p_maxq_2050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2050 Max-Q", 8, 6, 16)
        p_mobile_3080 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3080 16GB Laptop GPU", 8, 6, 48)
        p_maxq_3080 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3080 Max-Q", 8, 6, 48)
        p_desktop_4060 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 4060", 8, 9, 24)
        self.assertGreater(p_desktop["threshold"], p_laptop_4090["threshold"])
        self.assertEqual(p_laptop_4090["threshold"], 120.0)
        self.assertEqual(p_laptop_4080["threshold"], 82.0)
        self.assertEqual(p_laptop_4070["threshold"], 46.0)
        self.assertEqual(p_laptop_4060["threshold"], 32.0)
        self.assertEqual(p_laptop_4050["threshold"], 24.0)
        self.assertEqual(p_mobile_4050["threshold"], 24.0)
        self.assertEqual(p_maxq_4050["threshold"], 22.0)
        self.assertEqual(p_desktop_4060["threshold"], 34.0)
        self.assertGreater(p_desktop_3080["threshold"], p_laptop_3080["threshold"])
        self.assertGreater(p_desktop_3080ti["threshold"], p_laptop_3080ti["threshold"])
        self.assertGreater(p_laptop_3080ti["threshold"], p_laptop_3080["threshold"])
        self.assertEqual(p_laptop_3080ti["threshold"], 72.0)
        self.assertEqual(p_mobile_3080ti["threshold"], 72.0)
        self.assertEqual(p_maxq_3080ti["threshold"], 64.0)
        self.assertEqual(p_desktop_3080ti["threshold"], 92.0)
        self.assertGreater(p_desktop_3070["threshold"], p_laptop_3070["threshold"])
        self.assertGreater(p_laptop_3050ti["threshold"], p_laptop_3050["threshold"])
        self.assertGreater(p_desktop_3050["threshold"], p_laptop_3050["threshold"])
        self.assertEqual(p_laptop_3080["threshold"], 64.0)
        self.assertEqual(p_mobile_3080["threshold"], 64.0)
        self.assertEqual(p_maxq_3080["threshold"], 64.0)
        self.assertEqual(p_laptop_3070["threshold"], 46.0)
        self.assertEqual(p_laptop_3050ti["threshold"], 22.0)
        self.assertEqual(p_mobile_3050ti["threshold"], 22.0)
        self.assertEqual(p_maxq_3050ti["threshold"], 19.0)
        self.assertEqual(p_laptop_3050["threshold"], 18.0)
        self.assertEqual(p_laptop_3050_4gb["threshold"], 18.0)
        self.assertEqual(p_laptop_3050_6gb["threshold"], 20.0)
        self.assertEqual(p_mobile_3050["threshold"], 18.0)
        self.assertEqual(p_2050["threshold"], 17.0)
        self.assertEqual(p_laptop_2050["threshold"], 17.0)
        self.assertEqual(p_maxq_2050["threshold"], 17.0)
        self.assertGreater(p_maxq_2050["threshold"], 15.44)
        self.assertEqual(p_2050["stock_typical"], 13.0)

        p_desktop_2070s = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2070 SUPER", 7, 5, 40)
        p_mobile_2070s = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2070 SUPER Mobile", 7, 5, 40)
        p_maxq_2070s = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2070 SUPER Max-Q", 7, 5, 40)
        p_with_maxq_2070s = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2070 Super with Max-Q Design", 7, 5, 40)
        self.assertEqual(p_desktop_2070s["full_threshold"], 40.0)
        self.assertEqual(p_mobile_2070s["full_threshold"], 34.0)
        self.assertEqual(p_maxq_2070s["full_threshold"], 31.0)
        self.assertEqual(p_with_maxq_2070s["full_threshold"], 31.0)
        self.assertEqual(gu_benchmark.classify_unlock_status(26.1, p_maxq_2070s, {}, None, 7, 5, gpu_name="NVIDIA GeForce RTX 2070 SUPER Max-Q")["code"], "TURING_UNVERIFIED")
        self.assertEqual(gu_benchmark.classify_unlock_status(37.9, p_maxq_2070s, {}, None, 7, 5, gpu_name="NVIDIA GeForce RTX 2070 SUPER Max-Q")["code"], "UNLOCKED")
        self.assertEqual(gu_benchmark.classify_unlock_status(37.9, p_mobile_2070s, {}, None, 7, 5, gpu_name="NVIDIA GeForce RTX 2070 SUPER Mobile")["code"], "UNLOCKED")

        p_desktop_2060 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2060", 7, 5, 30)
        p_mobile_2060 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2060 Mobile", 7, 5, 30)
        p_laptop_2060 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2060 Laptop GPU", 7, 5, 30)
        p_maxq_2060 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2060 with Max-Q Design", 7, 5, 30)
        self.assertEqual(p_desktop_2060["full_threshold"], 32.0)
        self.assertEqual(p_mobile_2060["full_threshold"], 26.0)
        self.assertEqual(p_laptop_2060["full_threshold"], 26.0)
        self.assertEqual(p_maxq_2060["full_threshold"], 24.0)
        self.assertEqual(gu_benchmark.classify_unlock_status(20.5, p_mobile_2060, {}, None, 7, 5, gpu_name="NVIDIA GeForce RTX 2060 Mobile")["code"], "TURING_UNVERIFIED")
        self.assertEqual(gu_benchmark.classify_unlock_status(29.8, p_mobile_2060, {}, None, 7, 5, gpu_name="NVIDIA GeForce RTX 2060 Mobile")["code"], "UNLOCKED")
        self.assertEqual(gu_benchmark.classify_unlock_status(26.5, p_maxq_2060, {}, None, 7, 5, gpu_name="NVIDIA GeForce RTX 2060 with Max-Q Design")["code"], "UNLOCKED")


    def test_dashboard_i18n_key_parity_and_formatting(self):
        self.assertEqual(di18n.SUPPORTED_LANGUAGES, ("en", "zh", "de"))
        en_keys = set(di18n.STRINGS["en"])
        fmt = string.Formatter()

        for lang in di18n.SUPPORTED_LANGUAGES:
            self.assertEqual(set(di18n.STRINGS[lang]), en_keys, f"Key mismatch for {lang}")

        for key in en_keys:
            base_fields = {fname for _, fname, _, _ in fmt.parse(di18n.STRINGS["en"][key]) if fname is not None}
            for lang in di18n.SUPPORTED_LANGUAGES:
                val = di18n.STRINGS[lang][key]
                self.assertTrue(isinstance(val, str) and len(val) > 0, f"Empty string {lang}.{key}")
                lang_fields = {fname for _, fname, _, _ in fmt.parse(val) if fname is not None}
                self.assertEqual(lang_fields, base_fields, f"Placeholder mismatch in {lang}.{key}")
                self.assertIsNone(re.search(r"\b(we|us|our|wir|uns)\b", val, re.IGNORECASE), val)
                self.assertNotIn("我们", val)

    def test_dashboard_i18n_persistence_and_s3_translation(self):
        self.assertEqual(di18n.normalize_language("zh-CN"), "zh")
        self.assertEqual(di18n.normalize_language("de_DE"), "de")
        self.assertEqual(di18n.normalize_language("fr"), "en")

        saved_zh = di18n.save_saved_language("zh-CN")
        self.assertEqual(saved_zh, "zh")
        self.assertEqual(di18n.load_saved_language(), "zh")
        self.assertEqual(gu_config.load_user_config()["ui"]["language"], "zh")

        saved_de = di18n.save_saved_language("de-DE")
        self.assertEqual(saved_de, "de")
        self.assertEqual(di18n.load_saved_language(), "de")

        for lang in di18n.SUPPORTED_LANGUAGES:
            h_arm, d_arm = di18n.translate_s3_status(
                lang, {"code": "ARMED", "log_name": "RUN0001.TXT", "shadow_facs": "0xDC637400"}, True
            )
            self.assertTrue(h_arm)
            self.assertIn("RUN0001.TXT", d_arm)

            h_s0ix, d_s0ix = di18n.translate_s3_status(lang, {"code": "S0IX_WARN"}, True)
            self.assertNotEqual(h_s0ix, h_arm)
            self.assertIn("S0ix", d_s0ix)

            # An interrupted start must be named, even on a PC with Modern Standby or an RTX 20.
            for arch in (None, "sm_75"):
                h_skip, d_skip = di18n.translate_s3_status(lang, {"code": "SAFEGUARD"}, True, gpu_arch=arch)
                self.assertEqual(h_skip, di18n.STRINGS[lang]["s3_label_safeguard"])
                self.assertEqual(d_skip, di18n.STRINGS[lang]["s3_detail_safeguard"])

            h_unv, _ = di18n.translate_s3_status(lang, {"code": "UNVERIFIED"}, True)
            self.assertTrue(h_unv)

            h_csm, _ = di18n.translate_s3_status(lang, {"code": "ARMED"}, False)
            self.assertIn("CSM", h_csm)
            # Windows would not start any more, so the Dashboard must not ask to switch CSM off.
            self.assertIn("E18", h_csm)
            self.assertNotIn("switch", h_csm)

            for arch in ("sm_75", "Turing"):
                h_tu, d_tu = di18n.translate_s3_status(lang, {"code": "NOT_ARMED"}, True, gpu_arch=arch)
                self.assertIn("RTX 20", h_tu)
                self.assertTrue(d_tu)
                h_tu_arm, _ = di18n.translate_s3_status(lang, {"code": "ARMED", "log_name": "RUN0001.TXT"}, True, gpu_arch=arch)
                self.assertEqual(h_tu_arm, h_arm)

    def test_language_change_leaves_foreign_boot_volumes_alone(self):
        with tempfile.TemporaryDirectory() as tmp:
            vol_boot = os.path.join(tmp, "vol_boot")
            vol_empty = os.path.join(tmp, "vol_empty")
            boot_dir = os.path.join(vol_boot, "EFI", "BOOT")
            os.makedirs(boot_dir, exist_ok=True)
            os.makedirs(vol_empty, exist_ok=True)
            with open(os.path.join(boot_dir, "BOOTX64.EFI"), "wb") as f:
                f.write(b"MZ")

            cfg_file = os.path.join(boot_dir, "lang.cfg")
            with mock.patch.object(gu_cli, "run_cli_json", return_value=(0, {"updated_paths": []})) as cli:
                self.assertEqual(gu_boot_logs.sync_boot_lang_cfg("de-DE"), [])
                cli.assert_called_once_with(["logs", "sync-lang", "--lang", "de"])
                self.assertEqual(di18n.save_saved_language("zh-CN"), "zh")
                self.assertEqual(cli.call_count, 1)
            self.assertFalse(os.path.exists(cfg_file))
            self.assertFalse(os.path.exists(os.path.join(vol_empty, "EFI", "BOOT", "lang.cfg")))

    def test_multigpu_benchmark_stream_and_gtx16_classification(self):
        events = []

        class _DevCtx:
            def __init__(self, dev):
                self.dev = dev

            def __enter__(self):
                events.append(("enter", str(self.dev)))
                return self

            def __exit__(self, *args):
                events.append(("exit", str(self.dev)))
                return False

        class _FakeEvent:
            def __init__(self, enable_timing=True):
                self.stream = None

            def record(self, stream=None):
                events.append(("record", stream))
                self.stream = stream

            def elapsed_time(self, other):
                return 20.0

        class _FakeCuda:
            def device(self, dev):
                return _DevCtx(dev)

            def current_stream(self, dev):
                return f"stream:{dev}"

            def synchronize(self, dev=None):
                events.append(("sync", str(dev)))

            def Event(self, enable_timing=True):
                return _FakeEvent(enable_timing=enable_timing)

        class _FakeTorch:
            backends = type("B", (), {"cudnn": type("C", (), {"benchmark": False})()})()
            cuda = _FakeCuda()

            def randn(self, shape, dtype=None, device=None):
                return ("t", str(device))

            def matmul(self, a, b):
                return ("m", a[1])

        avg_ms, tflops = gu_benchmark.benchmark_gemm(_FakeTorch(), "cuda:1", "fp16", size=4096, warmup=1, runs=5)
        self.assertAlmostEqual(avg_ms, 4.0)
        self.assertGreater(tflops, 30.0)
        self.assertIn(("enter", "cuda:1"), events)
        self.assertIn(("exit", "cuda:1"), events)
        self.assertEqual(events.count(("record", "stream:cuda:1")), 2)
        self.assertEqual(events.count(("sync", "cuda:1")), 2)

        prof = {"min_unlocked": 18.0, "threshold": 14.0, "stock_typical": 10.0}
        v_1660 = gu_benchmark.classify_unlock_status(0.59, prof, {}, None, 7, 5, gpu_name="NVIDIA GeForce GTX 1660 SUPER")
        self.assertEqual(v_1660["code"], "NO_TENSOR_CORES")
        self.assertFalse(v_1660["is_unlocked"])

        v_3060ti = gu_benchmark.classify_unlock_status(61.2, prof, {}, {"supported": True, "ratio": 1.01}, 8, 6, gpu_name="NVIDIA GeForce RTX 3060 Ti")
        self.assertEqual(v_3060ti["code"], "UNLOCKED")
        self.assertTrue(v_3060ti["is_unlocked"])

        prof_3080m = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 3080 Laptop GPU", 8, 6, 48)
        v_3080m_low = gu_benchmark.classify_unlock_status(35.1, prof_3080m, {}, {"supported": True, "ratio": 0.96}, 8, 6, gpu_name="NVIDIA GeForce RTX 3080 Laptop GPU")
        self.assertEqual(v_3080m_low["code"], "UNLOCKED_LOW_TFLOPS")
        self.assertTrue(v_3080m_low["is_unlocked"])

        prof_2050 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2050", 8, 6, 16)
        v_2050_bf16 = gu_benchmark.classify_unlock_status(
            14.95, prof_2050, {}, {"supported": True, "ratio": 1.00}, 8, 6,
            gpu_name="NVIDIA GeForce RTX 2050", tflops_bf16=26.81,
        )
        self.assertEqual(v_2050_bf16["code"], "UNLOCKED")
        self.assertTrue(v_2050_bf16["is_unlocked"])
        self.assertEqual(v_2050_bf16["unlocked_via"], "bf16")

        prof_2050_maxq = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2050 Max-Q", 8, 6, 16)
        v_2050_maxq_unlocked = gu_benchmark.classify_unlock_status(
            14.99, prof_2050_maxq, {}, {"supported": True, "ratio": 1.03}, 8, 6,
            gpu_name="NVIDIA GeForce RTX 2050 Max-Q", tflops_bf16=26.65,
        )
        self.assertEqual(v_2050_maxq_unlocked["code"], "UNLOCKED")
        self.assertTrue(v_2050_maxq_unlocked["is_unlocked"])
        self.assertEqual(v_2050_maxq_unlocked["unlocked_via"], "bf16")
        self.assertLess(15.44, prof_2050_maxq["threshold"])

        v_2050_stock = gu_benchmark.classify_unlock_status(
            13.67, prof_2050, {}, {"supported": True, "ratio": 0.50}, 8, 6,
            gpu_name="NVIDIA GeForce RTX 2050", tflops_bf16=13.0,
        )
        self.assertEqual(v_2050_stock["code"], "STOCK")
        self.assertFalse(v_2050_stock["is_unlocked"])

        # Hardware-observed Issue #40 stock [S] on GA107 RTX 2050: FMLA32/FMLA16 already reads 1.01x
        # while BF16 stays at 15.44 TFLOPS (< 17.0 threshold); must report STOCK, never UNLOCKED_LOW_TFLOPS.
        v_2050_stock_fmla_parity = gu_benchmark.classify_unlock_status(
            13.76, prof_2050, {}, {"supported": True, "ratio": 1.01}, 8, 6,
            gpu_name="NVIDIA GeForce RTX 2050", tflops_bf16=15.44,
        )
        self.assertEqual(v_2050_stock_fmla_parity["code"], "STOCK")
        self.assertFalse(v_2050_stock_fmla_parity["is_unlocked"])

        # Same card, but PyTorch offers no BF16: FP16 cannot decide, so it must not say STOCK.
        v_2050_no_bf16 = gu_benchmark.classify_unlock_status(
            14.99, prof_2050, {}, {"supported": True, "ratio": 1.03}, 8, 6,
            gpu_name="NVIDIA GeForce RTX 2050", tflops_bf16=None,
        )
        self.assertEqual(v_2050_no_bf16["code"], "BF16_UNVERIFIED")
        self.assertFalse(v_2050_no_bf16["is_unlocked"])
        self.assertTrue(v_2050_no_bf16["inconclusive"])
        self.assertEqual(gu_benchmark.get_quick_check_badge_tag("BF16_UNVERIFIED"), "UNVERIFIED")

        v_2050_load_below_bf16 = gu_benchmark.classify_unlock_status(
            11.0, prof_2050, {"under_load": True, "gpu_util": 55.0}, {"supported": True, "ratio": 1.01}, 8, 6,
            gpu_name="NVIDIA GeForce RTX 2050", tflops_bf16=12.5,
        )
        self.assertEqual(v_2050_load_below_bf16["code"], "EXTERNAL_LOAD")
        self.assertFalse(v_2050_load_below_bf16["is_unlocked"])

        badge_low = gu_benchmark.build_quick_check_summary_badge([
            {
                "dev_idx": 0,
                "name": "NVIDIA GeForce RTX 3080 Laptop GPU",
                "tflops": 35.1,
                "is_unlocked": True,
                "status_code": "UNLOCKED_LOW_TFLOPS",
                "rebar_active": True,
                "bar1": 16384,
                "gen_max": 3,
                "width_max": 16,
            }
        ], "UEFI (Pure)")
        self.assertTrue(badge_low.startswith("[LOW_CLOCKS_OR_TDP] NVIDIA GeForce RTX 3080 Laptop GPU: 35.1 TFLOPS"))
        self.assertEqual(gu_benchmark.get_quick_check_badge_tag("UNLOCKED", True), "UNLOCKED")
        self.assertEqual(gu_benchmark.get_quick_check_badge_tag("UNLOCKED_UNDER_LOAD", True), "UNLOCKED_UNDER_LOAD")
        self.assertEqual(gu_benchmark.get_quick_check_badge_tag("STOCK", False), "STOCK")

        multi_low = gu_benchmark.build_quick_check_summary_badge([
            {"dev_idx": 0, "name": "RTX 4090", "tflops": 280.0, "is_unlocked": True, "status_code": "UNLOCKED"},
            {"dev_idx": 1, "name": "RTX 3080 Laptop GPU", "tflops": 35.1, "is_unlocked": True, "status_code": "UNLOCKED_LOW_TFLOPS"},
        ], "UEFI (Pure)")
        self.assertTrue(multi_low.startswith("[LOW_CLOCKS_OR_TDP x2]"))

    def test_turing_stock_vs_unlocked_classification(self):
        prof_2080ti = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2080 Ti", 7, 5, 68)
        self.assertGreater(prof_2080ti["full_threshold"], 55.0)
        # Stock RTX 2080 Ti (43.4-52 TFLOPS) with no current-boot unlock log must NOT claim UNLOCKED.
        v_stock_2080ti = gu_benchmark.classify_unlock_status(
            43.39, prof_2080ti, {"under_load": False, "gpu_util": 1.0}, {"supported": True, "ratio": 1.00},
            7, 5, gpu_name="NVIDIA GeForce RTX 2080 Ti", boot_log=None, gsp_enabled=False,
        )
        self.assertEqual(v_stock_2080ti["code"], "TURING_UNVERIFIED")
        self.assertFalse(v_stock_2080ti["is_unlocked"])
        self.assertEqual(gu_benchmark.get_quick_check_badge_tag("TURING_UNVERIFIED", False), "UNVERIFIED")

        # Stock-range score with stale or stock-mode log must still stay UNVERIFIED.
        v_stale = gu_benchmark.classify_unlock_status(
            52.0, prof_2080ti, {}, {"supported": True, "ratio": 1.00}, 7, 5,
            gpu_name="NVIDIA GeForce RTX 2080 Ti",
            boot_log={"from_current_boot": False, "unlock_ok": True, "stock_mode": False},
        )
        self.assertEqual(v_stale["code"], "TURING_UNVERIFIED")
        self.assertFalse(v_stale["is_unlocked"])

        # True FMLA16 / GSP throughput above stock ceiling succeeds even without a mounted RUN*.TXT.
        v_full_2080ti = gu_benchmark.classify_unlock_status(
            95.0, prof_2080ti, {}, {"supported": True, "ratio": 0.55}, 7, 5,
            gpu_name="NVIDIA GeForce RTX 2080 Ti", boot_log=None, gsp_enabled=True,
        )
        self.assertEqual(v_full_2080ti["code"], "UNLOCKED")
        self.assertTrue(v_full_2080ti["is_unlocked"])

        # RTX 2060 (25.8 TFLOPS FP32-accum stock overlap) must remain TURING_UNVERIFIED even with RUN*.TXT,
        # never falsely claiming UNLOCKED below full_threshold.
        prof_2060 = gu_benchmark.resolve_card_profile("NVIDIA GeForce RTX 2060", 7, 5, 30)
        v_2060_boot = gu_benchmark.classify_unlock_status(
            25.82, prof_2060, {}, {"supported": True, "ratio": 0.99}, 7, 5,
            gpu_name="NVIDIA GeForce RTX 2060",
            boot_log={"from_current_boot": True, "unlock_ok": True, "stock_mode": False, "name": "RUN0001.TXT"},
            gsp_enabled=True,
        )
        self.assertEqual(v_2060_boot["code"], "TURING_UNVERIFIED")
        self.assertFalse(v_2060_boot["is_unlocked"])
        self.assertTrue(v_2060_boot["boot_verified"])

        # Same check for RTX 2080 Ti stock-range 43.39 TFLOPS with EnableGpuFirmware=1 & current-boot RUN*.TXT (Issue #31).
        v_2080ti_stock_with_log = gu_benchmark.classify_unlock_status(
            43.39, prof_2080ti, {"under_load": False, "gpu_util": 1.0}, {"supported": True, "ratio": 1.00}, 7, 5,
            gpu_name="NVIDIA GeForce RTX 2080 Ti",
            boot_log={"from_current_boot": True, "unlock_ok": True, "stock_mode": False, "name": "RUN0001.TXT"},
            gsp_enabled=True,
        )
        self.assertEqual(v_2080ti_stock_with_log["code"], "TURING_UNVERIFIED")
        self.assertFalse(v_2080ti_stock_with_log["is_unlocked"])
        self.assertTrue(v_2080ti_stock_with_log["boot_verified"])

        # Real unlocked RTX 2060 (> 32 TFLOPS full_threshold) classifies as UNLOCKED.
        v_2060_unlocked = gu_benchmark.classify_unlock_status(
            42.8, prof_2060, {}, {"supported": True, "ratio": 0.99}, 7, 5,
            gpu_name="NVIDIA GeForce RTX 2060",
            boot_log={"from_current_boot": True, "unlock_ok": True, "stock_mode": False, "name": "RUN0001.TXT"},
            gsp_enabled=True,
        )
        self.assertEqual(v_2060_unlocked["code"], "UNLOCKED")
        self.assertTrue(v_2060_unlocked["is_unlocked"])

        prof_40hx = gu_benchmark.resolve_card_profile("NVIDIA CMP 40HX", 7, 5, 34)
        v_40hx = gu_benchmark.classify_unlock_status(54.2, prof_40hx, {}, None, 7, 5, gpu_name="NVIDIA CMP 40HX")
        self.assertEqual(v_40hx["code"], "UNLOCKED")
        self.assertTrue(v_40hx["is_unlocked"])

    def test_cli_json_bridge_routes_telemetry_power_clocks_and_wake(self):
        fake_telem = {
            "nvml_available": True,
            "gpus": [{
                "index": 0,
                "uuid": "GPU-11111111-2222-3333-4444-555555555555",
                "name": "NVIDIA GeForce RTX 4090",
                "arch_family": "Ada",
                "fb_total_mib": 24564,
                "bar1_total_mib": 32768,
                "rebar_active": True,
                "utilization_gpu_pct": 12,
                "utilization_mem_pct": 4,
                "pcie_gen": 1,
                "pcie_width": 16,
                "pcie_max_gen": 4,
                "pcie_max_width": 16,
            }],
        }
        fake_power = {
            "name": "NVIDIA GeForce RTX 4090",
            "power_draw_w": 28.5,
            "power_limit_w": 450.0,
            "power_default_w": 450.0,
            "power_min_w": 150.0,
            "power_max_w": 479.0,
            "eco_w": 351,
            "stock_w": 450,
            "power_adjustable": True,
            "sm_clock_mhz": 2445,
            "max_sm_clock_mhz": 3105,
            "min_sm_clock_mhz": 210,
            "sw_power_cap": False,
            "supported_graphics_clocks_mhz": [210, 2295, 2445, 3105],
            "clock_adjustable": True,
            "efficiency_mhz": 2295,
            "sweetspot_mhz": 2445,
            "is_ada": True,
            "lock_enabled": False,
        }

        def fake_cli(args, timeout=15):
            if args[:1] == ["telemetry"]:
                return 0, fake_telem
            if args[:2] == ["power", "info"]:
                return 0, fake_power
            if args[:3] == ["tweak", "idle-guard", "status"]:
                return 0, {"ok": True, "active": True}
            if args[:1] == ["preflight"]:
                return 0, {"last_wake_time": "2026-12-03 09:47:39"}
            return 1, None

        with mock.patch.object(gu_cli.os, "name", "nt"), \
             mock.patch.object(gu_cli, "find_gpu_unlock_cli", return_value=FAKE_CLI), \
             mock.patch.object(gu_cli, "run_cli_json", side_effect=fake_cli):
            self.assertEqual(gu_gpu.get_rebar_info(0), (32768, 24564, True))
            # Prefer pcie_max_gen=4 over idle ASPM current gen=1.
            self.assertEqual(gu_gpu.get_pcie_info(0), (4, 16, False))
            self.assertEqual(gu_gpu.get_gpu_utilization(0)["gpu_util"], 12.0)
            pl = gu_tuning.get_power_limit_info(0)
            self.assertTrue(pl["adjustable"])
            self.assertEqual(pl["eco_w"], 351)
            clk = gu_tuning.get_clock_cap_info(0)
            self.assertEqual(clk["sweetspot_mhz"], 2445)
            self.assertTrue(gu_idle_guard.get_idle_guard_active())
            self.assertEqual(gu_system_info.get_last_wake_time(), "2026-12-03 09:47:39")

    def test_quick_check_bench_only_json_contract(self):
        import quick_check as qc

        fake_props = mock.Mock(major=8, minor=9, multi_processor_count=128, uuid="11111111-2222-3333-4444-555555555555")
        fake_torch = mock.Mock()
        fake_torch.float16 = "fp16"
        fake_torch.bfloat16 = "bf16"
        fake_torch.float32 = "fp32"
        fake_torch.device.return_value = "cuda:0"
        fake_torch.cuda.is_available.return_value = True
        fake_torch.cuda.device_count.return_value = 1
        fake_torch.cuda.is_bf16_supported.return_value = True
        fake_torch.cuda.get_device_name.return_value = "NVIDIA GeForce RTX 4090"
        fake_torch.cuda.get_device_properties.return_value = fake_props
        fake_torch.backends.cuda.matmul.allow_fp16_reduced_precision_reduction = True
        fake_torch.backends.cuda.matmul.allow_tf32 = True

        buf = io.StringIO()
        with mock.patch.dict(sys.modules, {"torch": fake_torch}), \
             mock.patch.object(qc, "get_firmware_mode", return_value=("UEFI (Pure)", True)), \
             mock.patch.object(gu_gpu, "get_gpu_utilization", return_value={"gpu_util": 1.0, "mem_util": 2.0, "under_load": False}), \
             mock.patch.object(gu_benchmark, "benchmark_gemm", side_effect=[(0.46, 298.0), (0.47, 290.0), (0.91, 150.0), (1.67, 82.0)]), \
             mock.patch.object(gu_benchmark, "measure_fmla_ratio", return_value={"supported": True, "fmla16_tflops": 298.0, "fmla32_tflops": 149.0, "fmla32_ms": 0.92, "ratio": 0.50}), \
             mock.patch.object(gu_boot_logs, "find_latest_run_log", return_value=None), \
             mock.patch.object(qc, "get_rebar_info", return_value=(32768, 24564, True)), \
             mock.patch.object(qc, "get_pcie_info", return_value=(4, 16, False)), \
             redirect_stdout(buf):
            rc = qc._run_bench_only_json(gpu_selector="0")

        self.assertEqual(rc, 0)
        parsed = json.loads(buf.getvalue())
        self.assertTrue(parsed["ok"])
        self.assertTrue(parsed["all_unlocked"])
        self.assertEqual(parsed["bench_status"], "ok")
        self.assertEqual(parsed["gpus"][0]["status_code"], "UNLOCKED")
        self.assertEqual(parsed["gpus"][0]["fp16_tflops"], 298.0)
        self.assertNotIn("\033[", buf.getvalue())

        # Verify clean torch_missing JSON payload and exit code 3.
        real_import = __import__

        def fail_torch(name, *args, **kwargs):
            if name == "torch":
                raise ImportError("No module named torch")
            return real_import(name, *args, **kwargs)

        buf2 = io.StringIO()
        with mock.patch("builtins.__import__", side_effect=fail_torch), redirect_stdout(buf2):
            rc2 = qc._run_bench_only_json()
        self.assertEqual(rc2, 3)
        parsed2 = json.loads(buf2.getvalue())
        self.assertFalse(parsed2["ok"])
        self.assertEqual(parsed2["bench_status"], "torch_missing")

    def test_idle_guard_status_prefers_preflight_mobile_fields(self):
        sample = {
            "idle_guard_active": True,
            "mobile_platform": True,
            "root_port_d3cold_protected": True,
        }
        with mock.patch.object(gu_cli, "find_gpu_unlock_cli", return_value=FAKE_CLI), \
             mock.patch.object(gu_cli, "run_cli_json", return_value=(0, sample)), \
             mock.patch.object(gu_cli.os, "name", "nt"):
            st = gu_idle_guard.get_idle_guard_status()
        self.assertTrue(st["active"])
        self.assertTrue(st["mobile_platform"])
        self.assertTrue(st["root_port_d3cold_protected"])

    def test_idle_guard_status_without_preflight_keeps_the_guard_state(self):
        def fake_cli(args, timeout=15):
            return (2, None) if args == ["preflight"] else (0, {"ok": True, "active": True})

        power = {"ac_online": True, "battery_percent": 80, "battery_saver": False}
        with mock.patch.object(gu_cli, "find_gpu_unlock_cli", return_value=FAKE_CLI), \
             mock.patch.object(gu_cli, "run_cli_json", side_effect=fake_cli), \
             mock.patch.object(gu_system_info, "get_system_power_source", return_value=power):
            st = gu_idle_guard.get_idle_guard_status()
        self.assertTrue(st["active"])
        self.assertFalse(st["mobile_platform"])
        self.assertIsNone(st["root_port_d3cold_protected"])
        self.assertEqual(st["battery_percent"], 80)

    def test_idle_guard_power_source_and_battery_warning_ui(self):
        ac_pwr = gu_system_info.parse_system_power_status(1, 1, 100, 0)
        self.assertTrue(ac_pwr["ac_online"])
        self.assertEqual(ac_pwr["battery_percent"], 100)
        self.assertFalse(ac_pwr["battery_saver"])

        dc_pwr = gu_system_info.parse_system_power_status(0, 2, 47, 1)
        self.assertFalse(dc_pwr["ac_online"])
        self.assertEqual(dc_pwr["battery_percent"], 47)
        self.assertTrue(dc_pwr["battery_saver"])

        nobatt = gu_system_info.parse_system_power_status(1, 128, 255, 0)
        self.assertTrue(nobatt["ac_online"])
        self.assertIsNone(nobatt["battery_percent"])

        sample_batt = {
            "idle_guard_active": True,
            "mobile_platform": True,
            "root_port_d3cold_protected": True,
        }
        # The power source is read directly, not taken from the (older) preflight answer.
        on_battery = {"ac_online": False, "battery_percent": 52, "battery_saver": False}
        on_ac = {"ac_online": True, "battery_percent": 100, "battery_saver": False}
        with mock.patch.object(gu_cli, "find_gpu_unlock_cli", return_value=FAKE_CLI), \
             mock.patch.object(gu_cli, "run_cli_json", return_value=(0, sample_batt)), \
             mock.patch.object(gu_system_info, "get_system_power_source", return_value=on_battery), \
             mock.patch.object(gu_cli.os, "name", "nt"):
            st_batt = gu_idle_guard.get_idle_guard_status()
        self.assertTrue(st_batt["battery_drain_warning"])
        self.assertFalse(st_batt["ac_online"])
        self.assertEqual(st_batt["battery_percent"], 52)

        with mock.patch.object(gu_cli, "find_gpu_unlock_cli", return_value=FAKE_CLI), \
             mock.patch.object(gu_cli, "run_cli_json", return_value=(0, sample_batt)), \
             mock.patch.object(gu_system_info, "get_system_power_source", return_value=on_ac), \
             mock.patch.object(gu_cli.os, "name", "nt"):
            st_ac = gu_idle_guard.get_idle_guard_status()
        self.assertFalse(st_ac["battery_drain_warning"])

        for lang in di18n.SUPPORTED_LANGUAGES:
            b_txt, b_col, b_det = di18n.translate_idle_guard_ui(lang, st_batt)
            self.assertEqual(b_col, "#FF9100")
            self.assertIn("52%", b_det)
            self.assertIn("0 W", b_det)
            self.assertTrue(b_txt)

            a_txt, a_col, a_det = di18n.translate_idle_guard_ui(lang, st_ac)
            self.assertEqual(a_col, "#00C853")
            self.assertIn("0 W", a_det)
            self.assertNotIn("52%", a_det)
            self.assertTrue(a_txt)

    def test_idle_guard_ui_active_without_root_port_protection(self):
        base = {"active": True, "mobile_platform": True, "root_port_d3cold_protected": False, "battery_percent": 50}
        for lang in di18n.SUPPORTED_LANGUAGES:
            strings = di18n.STRINGS[lang]
            # On AC: say that the root-port value is missing, not "enable Idle Guard".
            text, _, detail = di18n.translate_idle_guard_ui(lang, dict(base, ac_online=True))
            self.assertEqual(text, strings["btn_guard_active"])
            self.assertEqual(detail, strings["guard_mobile_partial"])
            # On battery: button and detail line must both be about the battery.
            text, color, detail = di18n.translate_idle_guard_ui(lang, dict(base, ac_online=False))
            self.assertEqual((text, color), (strings["btn_guard_active_battery"], "#FF9100"))
            self.assertIn("50%", detail)
            # Off: the hint to enable it stays.
            _, _, detail = di18n.translate_idle_guard_ui(lang, dict(base, active=False, ac_online=True))
            self.assertEqual(detail, strings["guard_mobile_unprotected"])

    def test_preflight_runs_once_for_wake_time_and_guard_status(self):
        data = {"idle_guard_active": True, "mobile_platform": False, "last_wake_time": "2026-12-15 08:00:00"}
        with mock.patch.object(gu_cli, "find_gpu_unlock_cli", return_value=FAKE_CLI), \
             mock.patch.object(gu_cli, "run_cli_json", return_value=(0, data)) as cli, \
             mock.patch.object(gu_cli.os, "name", "nt"):
            preflight = gu_system_info.get_preflight()
            self.assertEqual(gu_system_info.get_last_wake_time(preflight), "2026-12-15 08:00:00")
            self.assertTrue(gu_idle_guard.get_idle_guard_status(preflight)["active"])
        self.assertEqual(cli.call_count, 1)

    def test_shared_benchmark_reports_steps_and_restores_flags(self):
        props = mock.Mock(major=8, minor=6, multi_processor_count=16, uuid=None)
        torch = mock.Mock()
        torch.cuda.get_device_name.return_value = "NVIDIA GeForce RTX 2050"
        torch.cuda.get_device_properties.return_value = props
        torch.cuda.is_bf16_supported.return_value = False
        torch.backends.cuda.matmul.allow_fp16_reduced_precision_reduction = False
        torch.backends.cuda.matmul.allow_tf32 = True
        fmla = {"supported": True, "ratio": 1.02, "fmla32_tflops": 15.0, "fmla32_ms": 1.0}
        steps = []
        with mock.patch.object(gu_gpu, "get_gpu_utilization", return_value={}), \
             mock.patch.object(gu_benchmark, "benchmark_gemm", side_effect=[(9.0, 14.99), (18.0, 7.5), (32.0, 4.2)]), \
             mock.patch.object(gu_benchmark, "measure_fmla_ratio", return_value=fmla), \
             mock.patch.object(gu_boot_logs, "find_latest_run_log", return_value=None):
            bench = gu_benchmark.run_tensor_benchmark(torch, 0, on_step=steps.append)
        self.assertEqual(steps, ["fp16", "fmla", "tf32", "fp32"])
        self.assertEqual(bench["verdict"]["code"], "BF16_UNVERIFIED")
        self.assertFalse(torch.backends.cuda.matmul.allow_fp16_reduced_precision_reduction)
        self.assertTrue(torch.backends.cuda.matmul.allow_tf32)

        torch.backends.cuda.matmul.allow_tf32 = True
        with mock.patch.object(gu_gpu, "get_gpu_utilization", return_value={}), \
             mock.patch.object(gu_benchmark, "benchmark_gemm", side_effect=RuntimeError("out of memory")):
            with self.assertRaises(RuntimeError):
                gu_benchmark.run_tensor_benchmark(torch, 0)
        self.assertFalse(torch.backends.cuda.matmul.allow_fp16_reduced_precision_reduction)
        self.assertTrue(torch.backends.cuda.matmul.allow_tf32)

    def test_torch_install_guidance_and_no_legacy_cu121(self):
        g312 = gu_benchmark.get_torch_install_guidance((3, 12), 64)
        self.assertIn("https://download.pytorch.org/whl/cu128", g312["command"])
        self.assertTrue(g312["is_64bit"])
        self.assertIsNone(g312["note"])

        g313 = gu_benchmark.get_torch_install_guidance((3, 13), 64, force_reinstall=True)
        self.assertEqual(
            g313["command"],
            "pip install --force-reinstall torch --index-url https://download.pytorch.org/whl/cu128",
        )
        self.assertIsNone(g313["note"])

        g314 = gu_benchmark.get_torch_install_guidance((3, 14), 64)
        self.assertIn("3.14", g314["note"])
        self.assertIn("cu121", g314["note"])

        g39 = gu_benchmark.get_torch_install_guidance((3, 9), 64)
        self.assertIn("too old", g39["note"])
        self.assertIsNone(gu_benchmark.get_torch_install_guidance((3, 10), 64)["note"])

        g32 = gu_benchmark.get_torch_install_guidance((3, 12), 32)
        self.assertFalse(g32["is_64bit"])
        self.assertIn("32-bit", g32["note"])

        qc_path = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "tools", "quick_check.py")
        with open(qc_path, "r", encoding="utf-8") as f:
            qc_src = f.read()
        self.assertNotIn("download.pytorch.org/whl/cu121", qc_src)
        self.assertIn("get_torch_install_guidance", qc_src)

        for lang in di18n.SUPPORTED_LANGUAGES:
            msg = di18n.t(lang, "log_torch_missing", py="3.13", cmd=g312["command"])
            self.assertIn("3.13", msg)
            self.assertIn("cu128", msg)

    def test_s3_status_and_logs_come_from_the_cli_only(self):
        # The S3 rules live in src/win/src/logs.rs (classify_s3_status_pure) and are tested there.
        armed = {"code": "ARMED", "label": "S3 ARMED (ShadowFACS Active)", "detail": "x", "log_name": "RUN0002.TXT"}
        latest = {"name": "RUN0002.TXT", "from_current_boot": True, "unlock_ok": True}
        with mock.patch.object(gu_cli, "run_cli_json", return_value=(0, {"s3_status": armed, "latest": latest})):
            self.assertEqual(gu_boot_logs.get_s3_armed_status(), armed)
            self.assertEqual(gu_boot_logs.find_latest_run_log()["name"], "RUN0002.TXT")
        # No CLI (Linux, or blocked by antivirus): unknown, never "armed", and no log.
        for answer in ((None, None), (1, {"error": "x"}), (0, {"s3_status": {"code": "ARMED"}})):
            with mock.patch.object(gu_cli, "run_cli_json", return_value=answer):
                status = gu_boot_logs.get_s3_armed_status()
                self.assertEqual((status["code"], status["label"]), ("UNVERIFIED", "S3 STATUS UNKNOWN"))
                self.assertIsNone(gu_boot_logs.find_latest_run_log())

    def test_boot_log_export_paths(self):
        export = gu_boot_logs.export_latest_boot_logs
        dest = os.path.join(self._tmp.name, "Boot-Logs")
        ok, path, msg = export(repo_dir=self._tmp.name)
        self.assertEqual((ok, path), (False, None))
        self.assertIn("gpu-unlock.exe", msg)

        with mock.patch.object(gu_cli, "find_gpu_unlock_cli", return_value=FAKE_CLI), \
             mock.patch.object(gu_cli, "is_windows_admin", return_value=False), \
             mock.patch.object(gu_cli, "run_elevated_exe") as elevated, \
             mock.patch.object(gu_cli, "run_cli_json") as cli:
            cli.return_value = (0, {"ok": True, "exported_files": ["A", "B"], "message": "done"})
            self.assertEqual(export(repo_dir=self._tmp.name), (True, "A", "done"))
            elevated.assert_not_called()

            # Nothing on USB or hidden volumes: ask for administrator rights and look on the ESP.
            cli.return_value = (1, {"ok": False})
            self.assertFalse(export(repo_dir=self._tmp.name, allow_uac=False)[0])
            elevated.assert_not_called()
            elevated.return_value = (False, None, True, "UAC elevation was cancelled.")
            self.assertEqual(export(repo_dir=self._tmp.name), (False, None, "UAC elevation was cancelled."))
            elevated.return_value = (True, 1, False, "")
            self.assertIn("No RUN*.TXT", export(repo_dir=self._tmp.name)[2])

            for name, mtime in (("RUN0001.TXT", 100), ("RUN0002.TXT", 200), ("notes.txt", 300)):
                with open(os.path.join(dest, name), "w", encoding="utf-8") as f:
                    f.write("x")
                os.utime(os.path.join(dest, name), (mtime, mtime))
            elevated.return_value = (True, 0, False, "")
            ok, path, msg = export(repo_dir=self._tmp.name)
            self.assertFalse(ok)
            self.assertIsNone(path)
            def copies(*args, **kwargs):
                for name, when in [("RUN0010.TXT", 101), ("RUN0009.TXT", 102)]:
                    path = os.path.join(dest, name)
                    with open(path, "w") as stream:
                        stream.write("new")
                    os.utime(path, (when, when))
                return True, 0, False, ""
            elevated.side_effect = copies
            self.assertEqual(os.path.basename(export(repo_dir=self._tmp.name)[1]), "RUN0010.TXT")
            def tie(*args, **kwargs):
                for name in ("RUN0011.TXT", "RUN0012.TXT"):
                    path = os.path.join(dest, name)
                    with open(path, "w") as stream:
                        stream.write("new")
                    os.utime(path, (100, 100))
                with open(os.path.join(dest, "BOOT_LOG_INFO.txt"), "w") as stream:
                    stream.write("LatestFile: run0012.txt\n")
                return True, 0, False, ""
            elevated.side_effect = tie
            self.assertEqual(os.path.basename(export(repo_dir=self._tmp.name)[1]), "RUN0012.TXT")
            cli.return_value = (1, {"ok": False, "message": "Failed to copy RUN0003.TXT"})
            self.assertIn("Failed to copy", export(repo_dir=self._tmp.name)[2])
            self.assertIn("--include-esp", elevated.call_args.args[1])

    def test_dxe_phase_output(self):
        import quick_check as qc

        def run(report):
            buf = io.StringIO()
            with mock.patch.object(qc, "get_dxe_boot_phase", return_value=report), redirect_stdout(buf):
                return qc._print_dxe_phase(), buf.getvalue()

        rc, out = run({"status": "present", "present": True, "version": 1, "phase": 7, "efi_status": 0x8000000000000003})
        self.assertEqual((rc, out), (0, "DXE_REPORT_VERSION=1 PHASE=7 EFI_STATUS=0x8000000000000003\n"))
        self.assertEqual(run({"status": "not_present", "present": False})[0], 0)
        rc, out = run({"status": "privilege_required", "present": False, "error": "run as Administrator"})
        self.assertEqual(rc, 1)
        self.assertIn("run as Administrator", out)
        self.assertEqual(run(None)[0], 1)

    def test_dashboard_shows_the_boot_result(self):
        for code, color in (("UNLOCKED", "green"), ("UNLOCKED_BEFORE_SLEEP", "yellow"), ("SKIPPED_ONCE", "red"),
                            ("NOT_UNLOCKED", "red"), ("FAILED", "red"), ("FAST_BOOT_RACE", "red"), ("CSM_STOPPED", "red"), ("AUTO_DISABLED", "red"), ("DXE_BYPASSED", "red"), ("MENU_NOT_STARTED", "red"),
                            ("FAST_BOOT", "yellow"), ("UNKNOWN", "dim"), (None, "dim")):
            for lang in di18n.SUPPORTED_LANGUAGES:
                text, got = di18n.translate_boot_result(lang, {"boot_result": {"code": code}} if code else None)
                self.assertEqual(got, color)
                self.assertTrue(text)
        armed = {"code": "ARMED", "label": "x", "detail": "y"}
        with mock.patch.object(gu_boot_logs, "_scan_logs", return_value={"s3_status": armed, "boot_result": {"code": "UNLOCKED"}}):
            self.assertEqual(gu_boot_logs.get_s3_armed_status(), dict(armed, boot_result={"code": "UNLOCKED"}))

    def test_every_rust_s3_code_is_handled_by_dashboard(self):
        import re
        from pathlib import Path
        import quick_check

        logs_rs = Path(__file__).resolve().parents[1] / "src" / "win" / "src" / "logs.rs"
        codes = set(re.findall(r'S3ArmedReport\s*\{\s*code:\s*"([A-Z0-9_]+)"', logs_rs.read_text(encoding="utf-8")))
        self.assertIn("S3_BLOCKED", codes)
        self.assertIn("S0IX_WARN", codes)
        self.assertIn("FAST_BOOT_RACE", quick_check.BOOT_NOT_UNLOCKED_CODES)
        for lang in di18n.SUPPORTED_LANGUAGES:
            unknown_head, unknown_detail = di18n.translate_s3_status(lang, {"code": "UNVERIFIED"}, True)
            for code in sorted(codes):
                head, detail = di18n.translate_s3_status(lang, {"code": code}, True)
                self.assertTrue(head and detail, f"{lang}/{code}")
                if code != "UNVERIFIED":
                    self.assertNotEqual((head, detail), (unknown_head, unknown_detail), f"{lang}/{code} fell back to UNVERIFIED")
        dash_py = (Path(__file__).resolve().parents[1] / "tools" / "gpu_dashboard.py").read_text(encoding="utf-8")
        qc_py = (Path(__file__).resolve().parents[1] / "tools" / "quick_check.py").read_text(encoding="utf-8")
        self.assertIn('"S3_BLOCKED"', dash_py)
        self.assertIn('"S3_BLOCKED"', qc_py)
        # Verify S3_BLOCKED color mapping is yellow (not red fallback) in Quick Check and Dashboard.
        self.assertRegex(dash_py, r'if code in \([^)]*"S3_BLOCKED"[^)]*\):\s*\n\s*return self\.c_yellow')
        self.assertRegex(qc_py, r'C_YELLOW if code in \([^)]*"S3_BLOCKED"[^)]*\)')
        # Verify Rust s3_ui_texts() fallback strings match dashboard_i18n.py for every static code.
        logs_src = logs_rs.read_text(encoding="utf-8")
        for code in ("SAFEGUARD", "S0IX_WARN", "S3_BLOCKED", "NOT_ARMED"):
            m_block = re.search(rf'"{code}"\s*=>\s*S3UiTexts\s*\{{(.*?)\n\s*\}},', logs_src, re.S)
            self.assertIsNotNone(m_block, f"missing s3_ui_texts block for {code}")
            for lang in di18n.SUPPORTED_LANGUAGES:
                m_line = re.search(rf'{lang}:\s*mk\(\s*"([^"]+)",\s*"([^"]+)"', m_block.group(1))
                self.assertIsNotNone(m_line, f"missing {code}/{lang} in s3_ui_texts")
                py_h, py_d = di18n.translate_s3_status(lang, {"code": code}, True)
                self.assertEqual((m_line.group(1), m_line.group(2)), (py_h, py_d), f"Rust/Python mismatch for {code}/{lang}")
        # ARMED and UNVERIFIED have one text with a log of this start and one without.
        for code, start in (("ARMED", '"ARMED"'), ("UNVERIFIED", "_")):
            both = re.search(rf'\n        {start} => match log_name \{{(.*?)\n        \}},', logs_src, re.S)
            self.assertIsNotNone(both, f"missing s3_ui_texts block for {code}")
            parts = both.group(1).split("None => S3UiTexts")
            self.assertEqual(len(parts), 2, code)
            for part, log_name in zip(parts, ("RUN0042.TXT", None)):
                for lang in di18n.SUPPORTED_LANGUAGES:
                    m_line = re.search(rf'{lang}:\s*mk\(\s*"([^"]+)",\s*(?:&format!\()?"([^"]+)"', part)
                    self.assertIsNotNone(m_line, f"missing {code}/{lang} in s3_ui_texts")
                    expected = (m_line.group(1), m_line.group(2).replace("{name}", "RUN0042.TXT"))
                    self.assertEqual(expected, di18n.translate_s3_status(lang, {"code": code, "log_name": log_name}, True), f"{code}/{lang}")
        # Rust-provided `ui` texts take precedence over the Python fallback table.
        rust_s3 = {
            "code": "S3_BLOCKED",
            "ui": {
                "en": {"label": "EN L", "detail": "EN D"},
                "de": {"label": "DE L", "detail": "DE D"},
                "zh": {"label": "ZH L", "detail": "ZH D"},
            },
        }
        self.assertEqual(di18n.translate_s3_status("en", rust_s3, True), ("EN L", "EN D"))
        self.assertEqual(di18n.translate_s3_status("de", rust_s3, True), ("DE L", "DE D"))
        self.assertEqual(di18n.translate_s3_status("zh", rust_s3, True), ("ZH L", "ZH D"))

    def test_result_sentence_is_always_clear(self):
        import quick_check

        boot = {"code": "UNLOCKED", "text": "UNLOCKED. Your card was unlocked at this start."}
        skipped = {"code": "SKIPPED_ONCE", "text": "NOT UNLOCKED. The last start was interrupted."}
        auto_dis = {"code": "AUTO_DISABLED", "text": "NOT UNLOCKED. Auto-unlock disabled itself."}
        bypassed = {"code": "DXE_BYPASSED", "text": "NOT UNLOCKED. Auto-unlock was bypassed."}
        unknown = {"code": "UNKNOWN", "text": "NOT SURE. There is no log from this start."}
        fast_boot = {"code": "FAST_BOOT", "text": "NOT SURE. Fast Boot in the BIOS probably skipped it."}
        for codes, log, start in (
            (["UNLOCKED"], unknown, "UNLOCKED. The speed test"),
            (["UNLOCKED", "NO_TENSOR_CORES"], unknown, "UNLOCKED. The speed test"),
            (["UNLOCKED", "STOCK"], boot, "NOT UNLOCKED."),
            (["STOCK"], skipped, "NOT UNLOCKED. The last start was interrupted."),
            (["STOCK"], auto_dis, "NOT UNLOCKED. Auto-unlock disabled itself."),
            (["STOCK"], bypassed, "NOT UNLOCKED. Auto-unlock was bypassed."),
            (["STOCK"], fast_boot, "NOT UNLOCKED. The speed test shows normal factory speed. If you use auto-unlock, Fast Boot"),
            (["STOCK"], {"code": "FAST_BOOT_RACE", "text": "NOT UNLOCKED. The GPU was not ready yet at startup.", "number": "E10"}, "NOT UNLOCKED. The GPU was not ready yet at startup. (E10)"),
            (["UNLOCKED"], fast_boot, "UNLOCKED. The speed test"),
            ([], fast_boot, "NOT SURE. Fast Boot"),
            (["EXTERNAL_LOAD"], boot, "UNLOCKED. Your card was unlocked at this start. (Another program"),
            (["TURING_UNVERIFIED"], unknown, "NOT SURE."),
            (["NO_TENSOR_CORES"], boot, "NOT SUPPORTED."),
            ([], skipped, "NOT UNLOCKED."),
        ):
            with self.subTest(codes=codes, boot=log["code"]):
                self.assertTrue(quick_check.build_result_sentence(codes, log).startswith(start))

                # The first words are the same in every language, so anyone can read a pasted result.
                english = quick_check.build_result_sentence(codes, log)
                for lang in ("de", "zh"):
                    text = quick_check.build_result_sentence(codes, log, lang)
                    self.assertEqual(text.split(".")[0], english.split(".")[0])

        # Without gpu-unlock.exe the answer names the missing file.
        missing = gu_boot_logs.get_boot_result()
        self.assertEqual(missing["code"], "UNKNOWN")
        for lang in di18n.SUPPORTED_LANGUAGES:
            self.assertTrue(quick_check.build_result_sentence([], missing, lang).startswith("NOT SURE. "))
        with mock.patch.object(gu_cli, "find_gpu_unlock_cli", return_value="x"), \
                mock.patch.object(gu_cli, "cli_available", return_value=True), \
                mock.patch.object(gu_cli, "run_cli_json", return_value=(0, {"boot_result": skipped})):
            self.assertEqual(gu_boot_logs.get_boot_result(), skipped)

    def test_every_python_tool_is_deployed_to_usb(self):
        """The tools import each other, so one file missing on the stick breaks all of them."""
        tools = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "tools")
        with open(os.path.join(os.path.dirname(tools), "src", "win", "src", "install.rs"), encoding="utf-8") as f:
            src = f.read()
        body = src[src.index("const TOOL_FILES"):]
        listed = set(re.findall(r'"([\w-]+\.py)"', body[:body.index("];")]))
        self.assertEqual(listed, {fn for fn in os.listdir(tools) if fn.endswith(".py")})

    def test_batch2_hardening_guards(self):
        # Corrupt config.json must be quarantined instead of silently wiped on next save.
        cfg_dir = os.path.join(self._tmp.name, "UniversalGpuUnlock")
        os.makedirs(cfg_dir, exist_ok=True)
        cfg_path = os.path.join(cfg_dir, "config.json")
        with open(cfg_path, "w", encoding="utf-8") as f:
            f.write("{not valid json")
        with mock.patch.object(gu_config, "get_config_dir", return_value=cfg_dir):
            self.assertEqual(gu_config.load_user_config(), {})
        self.assertFalse(os.path.exists(cfg_path))
        quarantined = [fn for fn in os.listdir(cfg_dir) if fn.startswith("config.corrupt.")]
        self.assertEqual(len(quarantined), 1)

        # Empty benchmark results must never report [STOCK].
        badge = gu_benchmark.build_quick_check_summary_badge([], "UEFI")
        self.assertTrue(badge.startswith("[UNKNOWN]"))

        # UUID selector matching ignores case and optional GPU- prefix.
        u1 = "GPU-12345678-1234-1234-1234-1234567890AB"
        u2 = "12345678-1234-1234-1234-1234567890ab"
        self.assertTrue(gu_tuning._gpu_selector_matches(u1, u2))
        self.assertFalse(gu_tuning._gpu_selector_matches(u1, "0"))

        # Non-Windows CJK font fallback uses a CJK-capable font instead of Segoe UI.
        with mock.patch.object(di18n.os, "name", "posix"):
            self.assertEqual(di18n.ui_font("zh", 10)[0], "Noto Sans CJK SC")

    def test_config_transient_oserror_does_not_quarantine(self):
        cfg_dir = os.path.join(self._tmp.name, "TransientCfg")
        os.makedirs(cfg_dir, exist_ok=True)
        cfg_path = os.path.join(cfg_dir, "config.json")
        with open(cfg_path, "w", encoding="utf-8") as f:
            json.dump({"idle_guard": {"backup": True}}, f)

        real_open = open
        calls = {"n": 0}

        def fail_twice(path, *args, **kwargs):
            if os.path.abspath(str(path)) == os.path.abspath(cfg_path) and calls["n"] < 2:
                calls["n"] += 1
                raise PermissionError("locked")
            return real_open(path, *args, **kwargs)

        with mock.patch.object(gu_config, "get_config_dir", return_value=cfg_dir), \
                mock.patch("builtins.open", side_effect=fail_twice), \
                mock.patch.object(gu_config.time, "sleep"):
            self.assertEqual(gu_config.load_user_config(), {"idle_guard": {"backup": True}})
        self.assertTrue(os.path.exists(cfg_path))
        self.assertEqual([fn for fn in os.listdir(cfg_dir) if fn.startswith("config.corrupt.")], [])

        with mock.patch.object(gu_config, "get_config_dir", return_value=cfg_dir), \
                mock.patch("builtins.open", side_effect=PermissionError("still locked")), \
                mock.patch.object(gu_config.time, "sleep"):
            self.assertEqual(gu_config.load_user_config(), {})
        self.assertTrue(os.path.exists(cfg_path))
        self.assertEqual([fn for fn in os.listdir(cfg_dir) if fn.startswith("config.corrupt.")], [])

        # Non-dict JSON is still quarantined.
        with open(cfg_path, "w", encoding="utf-8") as f:
            f.write("[1, 2, 3]")
        with mock.patch.object(gu_config, "get_config_dir", return_value=cfg_dir):
            self.assertEqual(gu_config.load_user_config(), {})
        self.assertFalse(os.path.exists(cfg_path))
        self.assertEqual(len([fn for fn in os.listdir(cfg_dir) if fn.startswith("config.corrupt.")]), 1)

    def test_quick_check_no_torch_exits_nonzero_for_bypass_and_autodisable(self):
        import builtins
        import quick_check

        real_import = builtins.__import__

        def block_torch(name, *args, **kwargs):
            if name == "torch":
                raise ImportError("no torch")
            return real_import(name, *args, **kwargs)

        for code in ("SKIPPED_ONCE", "NOT_UNLOCKED", "FAILED", "CSM_STOPPED", "AUTO_DISABLED", "DXE_BYPASSED", "MENU_NOT_STARTED"):
            s3 = {"code": "NOT_ARMED", "label": "Off", "detail": "d",
                  "boot_result": {"code": code, "text": f"NOT UNLOCKED. {code}."}}
            with mock.patch.object(builtins, "__import__", side_effect=block_torch), \
                    mock.patch.object(sys, "argv", ["quick_check.py"]), \
                    mock.patch.object(quick_check, "find_gpu_unlock_cli", return_value=None), \
                    mock.patch.object(quick_check, "get_firmware_mode", return_value=("UEFI", True)), \
                    mock.patch.object(quick_check, "get_last_wake_time", return_value=None), \
                    mock.patch.object(quick_check, "get_s3_armed_status", return_value=s3), \
                    mock.patch.object(quick_check, "get_tuning_info", return_value=({}, {})), \
                    mock.patch.object(quick_check, "get_gpu_snapshot", return_value=((None, None, None), (None, None, None))), \
                    mock.patch("builtins.print"):
                with self.assertRaises(SystemExit) as cm:
                    quick_check.main()
                self.assertEqual(cm.exception.code, 1, f"Expected exit 1 for {code}")

    def test_cuda_help_precedes_native_check_and_keeps_its_exit_code(self):
        import quick_check as qc
        torch = mock.Mock()
        torch.cuda.is_available.return_value = False
        output = io.StringIO()
        with mock.patch.dict(sys.modules, {"torch": torch}), \
                mock.patch.object(sys, "argv", ["quick_check.py"]), \
                mock.patch.object(qc, "get_firmware_mode", return_value=("UEFI", True)), \
                mock.patch.object(qc, "get_last_wake_time", return_value=None), \
                mock.patch.object(qc, "get_s3_armed_status", return_value={}), \
                mock.patch.object(qc, "get_tuning_info", return_value=({}, {})), \
                mock.patch.object(qc, "find_gpu_unlock_cli", return_value=FAKE_CLI), \
                mock.patch.object(qc.subprocess, "call", return_value=7), redirect_stdout(output):
            with self.assertRaises(SystemExit) as result:
                qc.main()
        self.assertEqual(result.exception.code, 7)
        for hint in ("CPU-only", "Error Code 43", "EnableGpuFirmware"):
            self.assertIn(hint, output.getvalue())

    def test_without_pytorch_gpu_unlock_exe_does_the_check(self):
        import quick_check

        with mock.patch.object(quick_check, "find_gpu_unlock_cli", return_value="gpu-unlock.exe"), \
                mock.patch.object(quick_check.subprocess, "call", return_value=2) as call:
            with self.assertRaises(SystemExit) as cm:
                quick_check._run_builtin_check()
        self.assertEqual(cm.exception.code, 2)
        call.assert_called_once_with(["gpu-unlock.exe", "verify", "--builtin"])
        with mock.patch.object(quick_check, "find_gpu_unlock_cli", return_value="gpu-unlock.exe"), mock.patch.object(quick_check.subprocess, "call", return_value=2) as call, mock.patch.object(sys, "argv", ["quick_check.py","--gpu","1"]), self.assertRaises(SystemExit):
            quick_check._run_builtin_check()
        call.assert_called_with(["gpu-unlock.exe","verify","--builtin","--gpu","1"])

    def test_builtin_speed_test_picks_the_selected_card(self):
        gpus = [{"pci_bus": 1, "verdict": "STOCK"}, {"pci_bus": 0x2D, "verdict": "UNLOCKED"}]
        with mock.patch.object(gu_cli, "run_cli_json", return_value=(1, {"ok": True, "gpus": gpus})):
            self.assertEqual(gu_benchmark.run_builtin_speed_test("00000000:2D:00.0")["verdict"], "UNLOCKED")
            with self.assertRaisesRegex(RuntimeError, "Ambiguous"):
                gu_benchmark.run_builtin_speed_test()
            self.assertEqual(gu_benchmark.run_builtin_speed_test("2D:00.0")["verdict"], "UNLOCKED")
            with self.assertRaises(RuntimeError):
                gu_benchmark.run_builtin_speed_test("00000000:05:00.0")
        with mock.patch.object(gu_cli, "run_cli_json", return_value=(2, {"ok": False, "gpus": [], "error": "driver too old"})):
            with self.assertRaisesRegex(RuntimeError, "driver too old"):
                gu_benchmark.run_builtin_speed_test()

    def test_partial_boot_and_guard_do_not_show_green(self):
        for lang in di18n.SUPPORTED_LANGUAGES:
            self.assertEqual(di18n.translate_boot_result(lang, {"boot_result": {"code": "PARTIAL"}})[1], "yellow")
            gs = {"mobile_platform": True, "partial": True, "active": False, "ac_online": True}
            _, color, detail = di18n.translate_idle_guard_ui(lang, gs)
            self.assertNotEqual(color, "#00C853")
            self.assertEqual(detail, di18n.STRINGS[lang]["guard_mobile_partial"])
            gs["ac_aspm"] = 2
            self.assertIn("AC ASPM=2", di18n.translate_idle_guard_ui(lang, gs)[2])
            gs.update(ac_online=False, battery_percent=55)
            self.assertIn("55%", di18n.translate_idle_guard_ui(lang, gs)[2])

    def test_refresh_matches_uuid_and_discards_measurements_when_the_card_leaves(self):
        import gpu_dashboard
        a = dict(index=0, name="RTX", smi_id="GPU-A")
        b = dict(index=1, name="RTX", smi_id="GPU-B")
        app = mock.MagicMock(gpu_info=b, selected_gpu_idx=1, _system_refresh_seq=3, _pl_busy=False, benchmark_running=False)
        state = dict(gpus=[b,a], firmware=("UEFI", True), s3_wake=None, s3_status={}, guard_status={})
        update = gpu_dashboard.GpuUnlockApp._apply_system_state
        update(app, 3, state, None)
        self.assertEqual(app.selected_gpu_idx, 0)
        self.assertEqual(app.gpu_info, b)
        app._clear_measurement.assert_not_called()
        update(app, 3, dict(state,gpus=[a]), None)
        app._clear_measurement.assert_called_once()
        self.assertEqual(app.gpu_info, a)

    def test_smi_fallback_provides_pci_bus(self):
        row = "1, NVIDIA, 8192 MiB, GPU-1234, 00000000:2D:00.0"
        with mock.patch.object(gu_cli, "cli_available", return_value=False), \
             mock.patch.object(gu_cli, "find_nvidia_smi", return_value="smi"), \
             mock.patch.object(gu_cli, "run_hidden", return_value=row):
            self.assertEqual(gu_gpu.get_nvml_gpu_list()[0]["pci_bus_id"], "00000000:2D:00.0")


    def test_results_of_different_speed_tests_are_never_compared(self):
        import gpu_dashboard

        app = mock.Mock(gpu_info={"smi_id": "GPU-1"}, last_metrics={"fp16": 232.0, "test": "builtin", "stock": False})
        matching = gpu_dashboard.GpuUnlockApp._matching_baseline
        for test, expected in (("builtin", True), ("percent", False), ("pytorch", False), (None, False)):
            base = {"fp16": 116.0, "stock": True}
            if test:
                base["test"] = test
            with mock.patch.object(gpu_dashboard, "load_benchmark_baseline", return_value=base):
                self.assertEqual(matching(app) is not None, expected, test)
                if expected:
                    app._matching_baseline.return_value = base
                    app._gpu_display_name.return_value = "RTX 4090"
                    gpu_dashboard.GpuUnlockApp.copy_result_clicked(app)
                    self.assertIn("Stock 116.0 TFLOPS -> Unlocked 232.0 TFLOPS FP16 (built-in test) (+100%)", app.clipboard_append.call_args[0][0])

    def test_built_in_test_shows_tflops_and_percent_only_without_them(self):
        import gpu_dashboard
        from dashboard_i18n import STRINGS

        speed = {"verdict": "UNLOCKED", "percent_of_peak": 98.4, "tensor_tflops": 316.2, "matmul_tflops": 232.1}
        for lang in STRINGS:
            for tflops, shown, test in ((232.1, "232.1 TFLOPS", "builtin"), (None, "98%", "percent")):
                app = mock.Mock()
                app._t = lambda key, lang=lang, **kw: STRINGS[lang][key].format(**kw)
                gpu_dashboard.GpuUnlockApp.display_builtin_speed(app, {**speed, "matmul_tflops": tflops})
                self.assertEqual(app.lbl_tflops_big.config.call_args.kwargs["text"], shown)
                self.assertIn("98", app.lbl_tflops_subtitle.config.call_args.kwargs["text"])
                self.assertEqual(app._remember_metrics.call_args.args[0]["test"], test)
                # The built-in test does not measure these, and "N/A" looked like an error (#51, #76).
                for label in (app.lbl_m_bf16, app.lbl_m_tf32, app.lbl_m_fp32):
                    self.assertEqual(label.config.call_args.kwargs["text"], STRINGS[lang]["only_pytorch"])
                    self.assertIn("PyTorch", STRINGS[lang]["only_pytorch"])
            app = mock.Mock()
            app._t = lambda key, lang=lang, **kw: STRINGS[lang][key].format(**kw)
            gpu_dashboard.GpuUnlockApp.display_builtin_speed(app, {**speed, "matmul_tflops": 94.0, "busy": True})
            app._remember_metrics.assert_not_called()
            self.assertEqual(app.lbl_log.config.call_args.kwargs["text"], STRINGS[lang]["speed_busy"])

    def test_dashboard_guard_worker_recovers_and_running_benchmark_keeps_sliders(self):
        import gpu_dashboard as dashboard
        app = mock.Mock()
        app.guard_status = {}
        app._safe_after = lambda delay, f: f()
        app._finish_toggle_idle_guard = lambda *args: dashboard.GpuUnlockApp._finish_toggle_idle_guard(app, *args)
        with mock.patch.object(dashboard, "set_idle_guard", side_effect=OSError("test")), \
                mock.patch.object(dashboard.threading, "Thread") as thread:
            thread.side_effect = lambda target, daemon: mock.Mock(start=target)
            dashboard.GpuUnlockApp.toggle_idle_guard(app)
            app.btn_guard.config.assert_called_with(state="normal")
        app._pl_busy = False
        app.benchmark_running = True
        app.pl_info = {"adjustable": True, "max_w": 100}
        app.clk_info = None
        dashboard.GpuUnlockApp.apply_quick_profile(app, "ai")
        app.pl_var.set.assert_not_called()
        app.benchmark_running = False
        app._system_refresh_seq = 7
        app._gpu_refresh_seq = 3
        app.gpu_info = {"smi_id": "old"}
        dashboard.GpuUnlockApp._apply_system_state(app, 7, {"gpus": []}, None)
        self.assertIsNone(app.gpu_info["smi_id"])
        self.assertEqual(app._gpu_refresh_seq, 4)
        app.btn_run.config.assert_called_with(state="disabled")

    def test_a_small_screen_shows_the_whole_dashboard(self):
        from gpu_dashboard import MARGIN, MIN_WIDTH, SMALL_MARGIN, fit_width

        # Usual size: full margins. The content gets all the room there is.
        self.assertEqual(fit_width(MIN_WIDTH, 903), (MARGIN, MIN_WIDTH))
        # 1920x1080 with 200 %, beside the scroll bar: smaller margins, and nothing is cut off.
        margin, width = fit_width(927, 903)
        self.assertEqual((margin, width), (12, 927))
        # Too narrow for all of it: the content keeps its width, so that the lower scroll bar can show the rest.
        self.assertEqual(fit_width(747, 903), (SMALL_MARGIN, 903 + 2 * SMALL_MARGIN))
        for room in range(300, 1400):
            margin, width = fit_width(room, 903)
            self.assertTrue(width >= room and width - 2 * margin >= 903)

    def test_a_touchpad_scrolls_too(self):
        from gpu_dashboard import wheel_steps

        def scroll(deltas):
            rest, total = 0, 0
            for delta in deltas:
                steps, rest = wheel_steps(rest, delta)
                total += steps
            return total, rest

        self.assertEqual((scroll([120]), scroll([-240])), ((1, 0), (-2, 0)))
        # Before, every one of these counted as nothing.
        self.assertEqual((scroll([-15] * 8), scroll([-15] * 7)), ((-1, 0), (0, -105)))
        self.assertEqual(scroll([7] * 100), (5, 100))
        # In the other direction nothing old is left to work off.
        self.assertEqual((scroll([100, -120]), scroll([0])), ((-1, 0), (0, 0)))


if __name__ == "__main__":
    unittest.main(verbosity=2)
