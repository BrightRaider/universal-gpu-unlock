"""Unit tests for tools/compare_run_logs.py.

SPDX-License-Identifier: GPL-2.0-only
"""
import io
import json
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOOLS_DIR = os.path.join(REPO_ROOT, "tools")
if TOOLS_DIR not in sys.path:
    sys.path.insert(0, TOOLS_DIR)

import compare_run_logs  # noqa: E402


SAMPLE_USB = """\
=== Universal Multi-Gen GPU Unlock v2.5.0 (BOOTX64.EFI) ===
Discovery candidate [1]: DevID=0x2484 (0x248410de) loc=0:1:0:0
Hardware decode: PLM=OPEN(R:L0-3 W:L0-3) SS0=8/8 ovr:1x SS1=ovr:1x
S3 Persistence: UEFI Boot Script Write locked/rejected (0x8000000000000009). SMM LockBox active.
S3 Prior Wake Telemetry: none found
S3 Resume Trampoline: Built 2281 bytes at 0x9e000 (HighTelem=0x8f1b2000, FWSEC_DMA=0x8e06b000)
S3 Plan C Pre-Build: RealRSDP=0x8ea00000 RealXSDT=0x8ea000a8 (Chk=0xf2) RealFADT=0x8ea00180 (Len=132 Chk=0x14)
RealFADT Forensic: FirmwareCtrl=0x8eb1d040 XFirmwareCtrl=0 (Len=132)
  RealRSDP=0x8ea00000 RealXSDT=0x8ea000a8 RealFADT=0x8ea00180 RealFACS=0x8eb1d040 (WakingVector=0x09e000)
  ShadowRSDP=0x8e9ac000 (Chk20=0xdc ExtChk36=0x74) -> ShadowXSDT=0x8e9ac080 (Chk=0x9)
  ShadowXSDT [idx=0] -> ShadowFADT=0x8e9ac200 (FirmwareCtrl=0x8e9ac400 XFirmwareCtrl=0 Chk=0x77)
  ShadowFACS=0x8e9ac400 LowTrampoline=0x9e000 HighAcpiPage=0x8e9ac000
  TelemetryPage=0x8f1b2000 (outside 0xdadda000..0xdc8da000)
S3 Persistence: Universal ACPI FACS Trampoline armed successfully!
"""

SAMPLE_DXE = SAMPLE_USB.replace("BOOTX64.EFI", "AdaUnlockDxe.efi") + """\
DXE-DRIVER: TRANSACTION OK: 1 of 1 GPU(s) unlocked, hardware readbacks passed!
DXE-DRIVER: Plan C ReadyToBoot fired: acpi=0x8ea00000->0x8e9ac000 activated=1
DXE-DRIVER: Plan C StartImage(depth=1 type=1 rtb=1): ref=0 RealXSDT=0x2c(220) RealFADT=0xfe(132) -> ShadowXSDT=0x5c ShadowFADT=0x61
DXE-DRIVER: Plan C StartImage(depth=1 type=1 rtb=1): ref=0 RealXSDT=0xdd(228) RealFADT=0xee(132) -> ShadowXSDT=0x1d ShadowFADT=0x51
"""


class CompareRunLogsTests(unittest.TestCase):
    def test_parse_and_diff_detects_entry_and_start_image_changes(self):
        left = compare_run_logs.parse_run_log(SAMPLE_USB)
        right = compare_run_logs.parse_run_log(SAMPLE_DXE)
        self.assertEqual(left["entry"], "BOOTX64.EFI")
        self.assertEqual(right["entry"], "AdaUnlockDxe.efi")
        self.assertEqual(left["start_image_calls"], "0")
        self.assertEqual(right["start_image_calls"], "2")
        rows = {r["key"]: r for r in compare_run_logs.diff_parsed_logs(left, right)}
        self.assertTrue(rows["entry"]["changed"])
        self.assertFalse(rows["real_rsdp"]["changed"])
        self.assertTrue(rows["start_image_calls"]["changed"])
        self.assertIn("0x2c(220)", rows["start_image_xsdt"]["right"])
        self.assertIn("0xdd(228)", rows["start_image_xsdt"]["right"])

    def test_cli_json_output_and_only_diff(self):
        with tempfile.TemporaryDirectory() as tmp:
            pa = os.path.join(tmp, "RUN0001.TXT")
            pb = os.path.join(tmp, "RUN0065.TXT")
            with open(pa, "w", encoding="utf-8") as f:
                f.write(SAMPLE_USB)
            with open(pb, "w", encoding="utf-8") as f:
                f.write(SAMPLE_DXE)
            buf = io.StringIO()
            with redirect_stdout(buf):
                rc = compare_run_logs.main([pa, pb, "--json"])
            self.assertEqual(rc, 0)
            payload = json.loads(buf.getvalue())
            self.assertEqual(payload["log_a"], "RUN0001.TXT")
            self.assertEqual(payload["log_b"], "RUN0065.TXT")
            self.assertTrue(any(r["key"] == "entry" and r["changed"] for r in payload["fields"]))

            buf2 = io.StringIO()
            with redirect_stdout(buf2):
                rc2 = compare_run_logs.main([pa, pb, "--only-diff"])
            self.assertEqual(rc2, 0)
            table = buf2.getvalue()
            self.assertIn("BOOTX64.EFI", table)
            self.assertIn("AdaUnlockDxe.efi", table)
            self.assertNotIn("RealRSDP", table)


if __name__ == "__main__":
    unittest.main()
