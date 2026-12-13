#!/usr/bin/env python3
"""Stdlib unit tests for unified Frame-Review QA (Photorealism + SOTA Visual Critic + Domain Functional Expertise)."""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np
from PIL import Image

REPO_ROOT = Path(__file__).resolve().parent.parent.parent
TOOLS_DIR = REPO_ROOT / "tools"
if str(TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(TOOLS_DIR))

import frame_review_qa as qa  # noqa: E402


SAMPLE_DOMAIN_STDOUT_PASS = """
=== M53 Domain-Expertise Reality Check & 5-Axis Pareto Balance Audit ===
  [PASS] architecture_archviz (北宋营造与空间验房) | score=100.00% | ArchViz=100.0 (50/50 rooms, 0 wall clips, 0 prop overlaps, 0 stair blocks) | trade-off: Cutaway roofs preserve instant combat visibility
  [PASS] urbanism_cs2       (北宋城规与交通通达) | score=98.40% | CS2 Urbanism=98.4 across 7 regions | trade-off: Compact hub walkability
M53_DOMAIN_SUMMARY : 2/2 PASS | overall=99.20% | elapsed=42.5 ms | hash=abcdef123456
"""

SAMPLE_DOMAIN_STDOUT_FAIL = """
  [PASS] architecture_archviz (北宋营造与空间验房) | score=100.00% | ok | trade-off: balanced
  [FAIL] maritime_silk_road   (泉州海丝航运与季风) | score=61.00% | tariff drift | trade-off: monsoon clamp
M53_DOMAIN_SUMMARY : 1/2 PASS | overall=80.50% | elapsed=18.2 ms | hash=deadbeef0001
"""


class TestUnifiedFrameReviewQa(unittest.TestCase):
    def test_parse_domain_audit_stdout_pass_and_fail(self) -> None:
        p_ok = qa.parse_domain_audit_stdout(SAMPLE_DOMAIN_STDOUT_PASS)
        self.assertTrue(p_ok["available"])
        self.assertTrue(p_ok["all_passed"])
        self.assertEqual(p_ok["passed"], 2)
        self.assertEqual(p_ok["total"], 2)
        self.assertAlmostEqual(p_ok["overall_pct"], 99.20, places=2)
        self.assertEqual(p_ok["checks"][0]["code"], "architecture_archviz")

        p_bad = qa.parse_domain_audit_stdout(SAMPLE_DOMAIN_STDOUT_FAIL)
        self.assertTrue(p_bad["available"])
        self.assertFalse(p_bad["all_passed"])
        self.assertEqual(p_bad["passed"], 1)
        self.assertEqual(p_bad["total"], 2)

    def test_unified_cli_runs_both_sota_visual_and_domain_expertise(self) -> None:
        with tempfile.TemporaryDirectory(dir=r"E:\tmp\jianghu") as td:
            root = Path(td)
            fdir = root / "frames"
            fdir.mkdir()

            # Synthetic 640x360 textured mineral scene with rich detail & lighting
            rng = np.random.default_rng(6601)
            yy, xx = np.mgrid[0:360, 0:640].astype(np.float32)
            base = 0.45 + 0.18 * np.sin(xx * 0.08) * np.cos(yy * 0.07) + 0.14 * rng.normal(0.0, 1.0, (360, 640))
            rgb = np.stack(
                [
                    np.clip(base * 0.96, 0.08, 0.88),
                    np.clip(base * 0.91, 0.08, 0.86),
                    np.clip(base * 0.82, 0.08, 0.82),
                ],
                axis=-1,
            )
            Image.fromarray((rgb * 255).astype(np.uint8), "RGB").save(fdir / "f_00.png")

            track_log = fdir / "track_log.jsonl"
            track_log.write_text(
                json.dumps(
                    {
                        "frame": 0,
                        "day": 1,
                        "region": "清河镇",
                        "biome_code": "settlement",
                        "biome_zh": "清河长街",
                        "x_m": 0.0,
                        "y_m": 0.0,
                        "z_m": 0.0,
                        "slope_deg": 0.0,
                        "foot_gap_m": 0.0,
                        "is_indoors": False,
                        "on_rooftop": False,
                        "fps": 60.0,
                        "anomalies": [],
                        "keyframe": "f_00.png",
                    },
                    ensure_ascii=False,
                )
                + "\n",
                encoding="utf-8",
            )

            dom_json = root / "domain.json"
            dom_json.write_text(
                json.dumps(
                    {
                        "passed": 2,
                        "total": 2,
                        "overall_pct": 98.5,
                        "elapsed_ms": 12.0,
                        "hash": "abc123",
                        "checks": [
                            {
                                "passed": True,
                                "code": "architecture_archviz",
                                "title_zh": "北宋营造与空间验房",
                                "score_pct": 100.0,
                                "observation": "50/50 rooms clean",
                                "trade_off": "Cutaway clarity",
                            },
                            {
                                "passed": True,
                                "code": "gastronomy_supply",
                                "title_zh": "北宋庖厨供应链",
                                "score_pct": 97.0,
                                "observation": "Zero phantom goods",
                                "trade_off": "Compact recipe DAG",
                            },
                        ],
                    },
                    ensure_ascii=False,
                ),
                encoding="utf-8",
            )

            out_md = root / "qa.md"
            out_json = root / "qa.json"
            out_sheet = root / "sheet.jpg"
            res = subprocess.run(
                [
                    sys.executable,
                    str(TOOLS_DIR / "frame_review_qa.py"),
                    "--frames-dir",
                    str(fdir),
                    "--pattern",
                    "f_*.png",
                    "--track-log",
                    str(track_log),
                    "--domain-json",
                    str(dom_json),
                    "--label",
                    "UnitTest",
                    "--out-md",
                    str(out_md),
                    "--out-json",
                    str(out_json),
                    "--out-sheet",
                    str(out_sheet),
                ],
                capture_output=True,
                text=True,
                encoding="utf-8",
                check=False,
            )
            self.assertEqual(res.returncode, 0, msg=res.stderr + res.stdout)
            md = out_md.read_text(encoding="utf-8")
            self.assertIn("SOTA-Frontier 9-Axis Real-World Visual Critic Scorecard", md)
            self.assertIn("Domain Functional Expertise Reality Check", md)
            self.assertIn("architecture_archviz", md)
            self.assertIn("runtime.grounding_p95", md)
            self.assertTrue(out_sheet.is_file())

            js = json.loads(out_json.read_text(encoding="utf-8"))
            self.assertIsNotNone(js["sota_visual_critic"])
            self.assertTrue(js["domain_functional_expertise"]["all_passed"])
            self.assertEqual(len(js["runtime_functional_checks"]), 3)


if __name__ == "__main__":
    unittest.main()
