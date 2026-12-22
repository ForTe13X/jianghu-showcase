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
import sota_visual_critic as sota  # noqa: E402

E_SCRATCH_DIR = Path(r"E:\tmp\jianghu")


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
        E_SCRATCH_DIR.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=str(E_SCRATCH_DIR)) as td:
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


def _make_clean_textured_frame(seed: int = 7701, w: int = 640, h: int = 360) -> np.ndarray:
    rng = np.random.default_rng(seed)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    # Natural sky-to-ground gradient + organic multi-scale stone/timber grain (no RGB > 245, no flat occlusion)
    grad = 0.56 - 0.16 * (yy / h)
    detail = 0.16 * np.sin(xx * 0.09) * np.cos(yy * 0.08) + 0.12 * rng.normal(0.0, 1.0, (h, w))
    r = np.clip((grad + detail) * 0.94, 0.06, 0.86)
    g = np.clip((grad + detail) * 0.90, 0.06, 0.84)
    b = np.clip((grad + detail) * 0.84 + 0.06 * (1.0 - yy / h), 0.06, 0.82)
    return (np.stack([r, g, b], axis=-1) * 255.0).astype(np.uint8)


class TestDualTruthCriticV2NegativeControls(unittest.TestCase):
    """Dual-Truth Critic V2 negative controls proving synthetic defects ALWAYS FAIL (VIS-26)."""

    def setUp(self) -> None:
        E_SCRATCH_DIR.mkdir(parents=True, exist_ok=True)
        self.td = tempfile.TemporaryDirectory(prefix="dtv2_", dir=str(E_SCRATCH_DIR))
        self.root = Path(self.td.name)

    def tearDown(self) -> None:
        self.td.cleanup()

    def test_positive_control_clean_frame_and_clean_zh_ui_passes(self) -> None:
        img_path = self.root / "clean.png"
        Image.fromarray(_make_clean_textured_frame(), "RGB").save(img_path)
        clean_boxes = [
            {"id": "compass", "x": 400, "y": 12, "w": 220, "h": 32},
            {"id": "minimap", "x": 1680, "y": 16, "w": 200, "h": 180},
            {"id": "purse", "x": 24, "y": 1020, "w": 160, "h": 36},
        ]
        clean_texts = ["清河镇 · 辰时", "开封府 · 东京梦华", "铜钱 6420 文"]
        sr = sota.critique_frame(img_path, ui_boxes=clean_boxes, ui_texts=clean_texts, locale="zh")
        fs = qa.analyze_frame_image(img_path, ui_boxes=clean_boxes, ui_texts=clean_texts, locale="zh")
        self.assertEqual(sr.ui_overlap_count, 0)
        self.assertEqual(sr.zh_dev_tag_leaks, 0)
        self.assertLess(sr.blown_rgb245_pct, 1.0)
        self.assertLess(sr.max_flat_occlusion_pct, 5.0)
        self.assertFalse(any("BLOWN_HIGHLIGHT_RGB245" in i for i in sr.issues), sr.issues)
        self.assertFalse(any("NEAR_CAMERA_OCCLUSION" in i for i in sr.issues), sr.issues)
        self.assertFalse(any("UI_AABB_OVERLAP" in i for i in sr.issues), sr.issues)
        self.assertFalse(any("ZH_LOCALE_DEV_TAG_LEAK" in i for i in sr.issues), sr.issues)
        self.assertEqual(fs.ui_overlap_count, 0)
        self.assertEqual(fs.zh_dev_tag_leaks, 0)

    def test_negative_control_near_camera_flat_occluded_frame_fails(self) -> None:
        arr = _make_clean_textured_frame()
        # Paint a large flat smooth clay head/wall blocking 55% of the frame across the center
        arr[40:340, 120:540] = np.array([156, 132, 114], dtype=np.uint8)
        img_path = self.root / "occluded.png"
        Image.fromarray(arr, "RGB").save(img_path)

        sr = sota.critique_frame(img_path)
        fs = qa.analyze_frame_image(img_path)
        self.assertGreaterEqual(sr.max_flat_occlusion_pct, 22.0)
        self.assertTrue(any("FLAT_SURFACE" in i for i in sr.issues), sr.issues)
        self.assertTrue(any("NEAR_CAMERA_OCCLUSION" in i for i in sr.issues), sr.issues)
        self.assertLessEqual(sr.composite_sota, 68.0)
        self.assertIn(sr.grade, ("C", "F"))
        self.assertTrue(any("NEAR_CAMERA_OCCLUSION" in d for d in fs.defects), fs.defects)
        self.assertLessEqual(fs.photorealism_score, 65.0)

    def test_negative_control_blown_whiteout_rgb245_signboard_and_plaza_fails(self) -> None:
        arr = _make_clean_textured_frame()
        # Paint a blown-out RGB(254, 252, 248) clipped shop signboard / plaza patch (>4% area)
        arr[20:130, 220:430] = np.array([254, 252, 248], dtype=np.uint8)
        img_path = self.root / "blown_whiteout.png"
        Image.fromarray(arr, "RGB").save(img_path)

        sr = sota.critique_frame(img_path)
        fs = qa.analyze_frame_image(img_path)
        self.assertGreater(sr.blown_rgb245_pct, 2.5)
        self.assertGreaterEqual(sr.blown_cluster_pct, 1.0)
        self.assertTrue(any("BLOWN_HIGHLIGHT_RGB245" in i for i in sr.issues), sr.issues)
        self.assertTrue(any("BLOWN_HIGHLIGHT_RGB245" in d for d in fs.defects), fs.defects)

    def test_negative_control_overlapping_ui_boxes_fails(self) -> None:
        img_path = self.root / "ui_overlap.png"
        Image.fromarray(_make_clean_textured_frame(), "RGB").save(img_path)
        overlapping_boxes = [
            {"id": "circuit_hebei_dong", "x": 520, "y": 240, "w": 110, "h": 28},
            {"id": "circuit_yongxing", "x": 580, "y": 250, "w": 120, "h": 28},
            {"id": "circuit_huainan", "x": 540, "y": 255, "w": 110, "h": 28},
        ]
        overlaps = sota.check_ui_box_overlaps(overlapping_boxes)
        self.assertEqual(len(overlaps), 3)

        sr = sota.critique_frame(img_path, ui_boxes=overlapping_boxes)
        fs = qa.analyze_frame_image(img_path, ui_boxes=overlapping_boxes)
        self.assertEqual(sr.ui_overlap_count, 3)
        self.assertTrue(any("UI_AABB_OVERLAP" in i for i in sr.issues), sr.issues)
        self.assertLess(sr.composite_sota, 70.0)
        self.assertTrue(any("UI_AABB_OVERLAP" in d for d in fs.defects), fs.defects)

    def test_negative_control_zh_locale_dev_tag_leaks_fail(self) -> None:
        img_path = self.root / "zh_leak.png"
        Image.fromarray(_make_clean_textured_frame(), "RGB").save(img_path)
        leaked_texts = [
            {"id": "card_kaifeng", "text": "京畿路 · 开封府 (M96) PBR+GI SRTM 全域实景"},
            {"id": "card_wave", "text": "Wave 5B Final Graduation corridor quest active"},
        ]
        leaks = sota.check_zh_locale_dev_tag_leaks(leaked_texts, locale="zh")
        matched_tokens = {lk["match"] for lk in leaks}
        self.assertTrue(any("M96" in t for t in matched_tokens), matched_tokens)
        self.assertIn("PBR+GI", matched_tokens)
        self.assertIn("SRTM", matched_tokens)

        sr = sota.critique_frame(img_path, ui_texts=leaked_texts, locale="zh")
        fs = qa.analyze_frame_image(img_path, ui_texts=leaked_texts, locale="zh")
        self.assertGreaterEqual(sr.zh_dev_tag_leaks, 3)
        self.assertTrue(any("ZH_LOCALE_DEV_TAG_LEAK" in i for i in sr.issues), sr.issues)
        self.assertLess(sr.composite_sota, 70.0)
        self.assertTrue(any("ZH_LOCALE_DEV_TAG_LEAK" in d for d in fs.defects), fs.defects)

        # In En locale, Zh leak guard must not falsely fire on legitimate English text
        self.assertEqual(sota.check_zh_locale_dev_tag_leaks(leaked_texts, locale="en"), [])


if __name__ == "__main__":
    unittest.main()
