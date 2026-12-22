#!/usr/bin/env python3
"""
Critic Advanced V3 (`ADV-01..ADV-07`) Positive & Synthetic Negative-Control Test Suite.

Proves EVERY Critic Advanced gate genuinely catches synthetic defects AND passes clean controls:
  - ADV-01: Hero figure-ground camouflage, visual clutter (0% rest area), and un-scrimmed modal backdrop
  - ADV-02: CIE Lab color-cast drift (`+22 b*` yellow wash, `-20 a*` green cast)
  - ADV-03: Frame-budget tail hitch (`83 fps` mean with `42 ms` P95 spike) & strict unmeasured perf fail
  - ADV-04: Controls/kinesthetics/camera behavioral gate (no buffer/coyote, linear lerp, linear shake)
  - ADV-05: Chunk streaming & LOD hysteresis anti-thrash gate (border oscillation reloads / LOD flicker)
  - ADV-06: Localized 3-frame Z-fighting flicker (`4%` oscillating 8x8 patch) & perspective depth ratio
  - ADV-07: WCAG 2.2 low contrast (`CR=2.6:1`), red-vs-green deuteranopia pair without icon,
            machine-gun SFX (`pitch_std=0.0`), and non-ducking BGM (`0 dB`)
  - Ratchet monotonic protection over `critic_advanced_v3_gates`

All temporary scratch artifacts live strictly under `E:\\tmp\\jianghu` (zero writes to C: or D:).
"""

from __future__ import annotations

import copy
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
for p in (str(REPO_ROOT), str(TOOLS_DIR)):
    if p not in sys.path:
        sys.path.insert(0, p)

import check_critic_ratchet as cr  # noqa: E402
import frame_review_qa as qa  # noqa: E402
import m80_twelve_discipline_critic as m80  # noqa: E402
import sota_visual_critic as sota  # noqa: E402

E_SCRATCH_DIR = Path(r"E:\tmp\jianghu")


def _make_clean_hierarchy_scene(
    *,
    w: int = 640,
    h: int = 360,
    hero_pop: bool = True,
    calm_rest_areas: bool = True,
    yellow_shift: float = 0.0,
    green_shift: float = 0.0,
) -> np.ndarray:
    """Build a synthetic neutral Song scene with calm sky/plaza rest areas and optional hero value pop."""
    rng = np.random.default_rng(11201)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)

    # Smooth macro sky/ground gradient with gentle calm rest zones (upper sky + calm water strip)
    base = 0.42 + 0.14 * (1.0 - yy / h)
    # Soft rolling hills & masonry blocks (structured low/mid frequency, not chaotic noise everywhere)
    macro = 0.08 * np.sin(xx * 0.03) * np.cos(yy * 0.035)
    micro = 0.025 * rng.normal(0.0, 1.0, (h, w)) if calm_rest_areas else 0.24 * rng.normal(0.0, 1.0, (h, w))
    val = np.clip(base + macro + micro, 0.08, 0.84)

    # Calm low-gradient rest area in top 32% & bottom-left water band
    if calm_rest_areas:
        val[: int(h * 0.30), :] = np.clip(0.54 - 0.08 * (yy[: int(h * 0.30), :] / h), 0.15, 0.80)
        val[int(h * 0.72) :, : int(w * 0.45)] = 0.36 + 0.02 * np.sin(xx[int(h * 0.72) :, : int(w * 0.45)] * 0.04)

    r = np.clip(val * 0.98 + yellow_shift * 0.25 - green_shift * 0.20, 0.04, 0.94)
    g = np.clip(val * 0.97 + yellow_shift * 0.18 + green_shift * 0.22, 0.04, 0.94)
    b = np.clip(val * 0.95 - yellow_shift * 0.38 - green_shift * 0.12, 0.04, 0.94)
    rgb = np.stack([r, g, b], axis=-1)

    # Paint central hero silhouette (64x64 at center)
    cy, cx = h // 2, w // 2
    if hero_pop:
        # Sunlit warm-gold rim & bright ivory-celadon tunic popping >18 L* above calm mid-slate ground
        rgb[cy - 28 : cy + 28, cx - 22 : cx + 22] = np.array([0.82, 0.76, 0.62], dtype=np.float32)
    else:
        # Camouflaged hero matching exact surrounding cobblestone L* and chroma
        ring_med = np.median(rgb[cy - 70 : cy + 70, cx - 70 : cx + 70], axis=(0, 1))
        rgb[cy - 28 : cy + 28, cx - 22 : cx + 22] = ring_med

    return (np.clip(rgb, 0.0, 1.0) * 255.0).astype(np.uint8)


class TestCriticAdvancedV3(unittest.TestCase):
    """Comprehensive positive & synthetic negative controls for Critic Advanced V3 (`ADV-01..ADV-07`)."""

    def setUp(self) -> None:
        E_SCRATCH_DIR.mkdir(parents=True, exist_ok=True)
        self.td = tempfile.TemporaryDirectory(prefix="adv_v3_", dir=str(E_SCRATCH_DIR))
        self.root = Path(self.td.name)

    def tearDown(self) -> None:
        self.td.cleanup()

    # ------------------------------------------------------------------
    # ADV-01: Hero Figure-Ground, Clutter/Rest-Area & Modal Dimming Scrim
    # ------------------------------------------------------------------
    def test_adv01_figure_ground_positive_and_camouflaged_negative(self) -> None:
        hero_box = {"id": "hero", "x": 298, "y": 152, "w": 44, "h": 56}

        good_p = self.root / "hero_pop.png"
        Image.fromarray(_make_clean_hierarchy_scene(hero_pop=True, calm_rest_areas=True), "RGB").save(good_p)
        sr_ok = sota.critique_frame(good_p, hero_box=hero_box, strict_advanced=True)
        self.assertGreaterEqual(sr_ok.hero_delta_l, 8.0)
        self.assertGreaterEqual(sr_ok.rest_area_tiles_pct, 18.0)
        self.assertLessEqual(sr_ok.busy_grad24_pct, 24.0)
        self.assertFalse(any("HERO_FIGURE_GROUND_CAMOUFLAGE" in i for i in sr_ok.issues), sr_ok.issues)
        self.assertFalse(any("VISUAL_CLUTTER_NO_REST_AREA" in i for i in sr_ok.issues), sr_ok.issues)

        bad_p = self.root / "hero_camo.png"
        Image.fromarray(_make_clean_hierarchy_scene(hero_pop=False, calm_rest_areas=False), "RGB").save(bad_p)
        sr_bad = sota.critique_frame(bad_p, hero_box=hero_box, strict_advanced=True)
        fs_bad = qa.analyze_frame_image(bad_p, hero_box=hero_box, strict_advanced=True)
        self.assertLess(sr_bad.hero_delta_l, 8.0)
        self.assertLess(sr_bad.hero_delta_e, 12.0)
        self.assertTrue(any("HERO_FIGURE_GROUND_CAMOUFLAGE" in i for i in sr_bad.issues), sr_bad.issues)
        self.assertTrue(any("VISUAL_CLUTTER_NO_REST_AREA" in i for i in sr_bad.issues), sr_bad.issues)
        self.assertTrue(any("HERO_FIGURE_GROUND_CAMOUFLAGE" in d for d in fs_bad.defects), fs_bad.defects)
        self.assertLessEqual(sr_bad.composite_sota, 74.0)

    def test_adv01_modal_dimming_scrim_positive_and_unscrimmed_negative(self) -> None:
        base = _make_clean_hierarchy_scene(hero_pop=True, calm_rest_areas=True)
        # Un-scrimmed modal: full-brightness world visible behind modal dialogue
        unscrimmed_p = self.root / "modal_unscrimmed.png"
        Image.fromarray(base, "RGB").save(unscrimmed_p)
        sr_bad = sota.critique_frame(unscrimmed_p, is_story_modal=True, world_median_l=48.0)
        self.assertIsNotNone(sr_bad.modal_scrim_ratio)
        self.assertGreater(sr_bad.modal_scrim_ratio or 0.0, 0.65)
        self.assertTrue(any("MODAL_UNSCRIMMED_BACKDROP" in i for i in sr_bad.issues), sr_bad.issues)

        # Properly dimmed scrim modal: world backdrop dimmed to ~40% luminance
        scrimmed = (base.astype(np.float32) * 0.42).astype(np.uint8)
        scrimmed_p = self.root / "modal_scrimmed.png"
        Image.fromarray(scrimmed, "RGB").save(scrimmed_p)
        sr_ok = sota.critique_frame(scrimmed_p, is_story_modal=True, world_median_l=48.0)
        self.assertIsNotNone(sr_ok.modal_scrim_ratio)
        self.assertLessEqual(sr_ok.modal_scrim_ratio or 1.0, 0.65)
        self.assertFalse(any("MODAL_UNSCRIMMED_BACKDROP" in i for i in sr_ok.issues), sr_ok.issues)

    # ------------------------------------------------------------------
    # ADV-02: CIE Lab Color-Cast & White-Balance Gate
    # ------------------------------------------------------------------
    def test_adv02_cie_lab_color_cast_catches_yellow_wash_and_green_tint(self) -> None:
        clean_p = self.root / "lab_clean.png"
        Image.fromarray(_make_clean_hierarchy_scene(), "RGB").save(clean_p)
        sr_ok = sota.critique_frame(clean_p, art_style="song_photoreal")
        self.assertTrue(sr_ok.color_cast_ok)
        self.assertFalse(any("COLOR_CAST_DRIFT" in i for i in sr_ok.issues), sr_ok.issues)

        # Synthetic +22+ b* yellow film wash
        yellow_p = self.root / "lab_yellow.png"
        Image.fromarray(_make_clean_hierarchy_scene(yellow_shift=1.1), "RGB").save(yellow_p)
        sr_yel = sota.critique_frame(yellow_p, art_style="song_photoreal")
        fs_yel = qa.analyze_frame_image(yellow_p, art_style="song_photoreal")
        self.assertGreater(sr_yel.lab_b_mean, 14.0)
        self.assertFalse(sr_yel.color_cast_ok)
        self.assertTrue(any("COLOR_CAST_DRIFT" in i for i in sr_yel.issues), sr_yel.issues)
        self.assertTrue(any("COLOR_CAST_DRIFT" in d for d in fs_yel.defects), fs_yel.defects)

        # Synthetic negative a* green tint
        green_p = self.root / "lab_green.png"
        Image.fromarray(_make_clean_hierarchy_scene(green_shift=1.1), "RGB").save(green_p)
        sr_grn = sota.critique_frame(green_p, art_style="song_photoreal")
        self.assertLess(sr_grn.lab_a_mean, -8.0)
        self.assertFalse(sr_grn.color_cast_ok)
        self.assertTrue(any("COLOR_CAST_DRIFT" in i for i in sr_grn.issues), sr_grn.issues)

    # ------------------------------------------------------------------
    # ADV-03: Live Frame-Budget Tail-Latency (P50 / P95 / P99 / Hitch %)
    # ------------------------------------------------------------------
    def test_adv03_frame_budget_tail_hitch_fails_despite_83fps_mean(self) -> None:
        # 56 smooth 11ms frames + 4 nasty 42ms physics/GC hitches => mean ~13ms (~76-83 fps), P95 = 42ms!
        hitch_trace = [11_000] * 56 + [42_000] * 4
        fb_bad = sota.analyze_frame_budget_telemetry(perf_telemetry={"frame_times_us": hitch_trace})
        self.assertTrue(fb_bad["measured"])
        self.assertGreater(fb_bad["mean_fps"], 70.0)
        self.assertGreaterEqual(fb_bad["frame_time_p95_us"], 40_000)
        self.assertGreater(fb_bad["hitch_gt_33ms_pct"], 1.0)
        self.assertEqual(fb_bad["status"], "FRAME_BUDGET_TAIL_HITCH")
        self.assertFalse(fb_bad["passed"])

        # Smooth 60 Hz positive control (14..16 ms)
        smooth_trace = [14_200 + (i % 5) * 350 for i in range(120)]
        fb_ok = sota.analyze_frame_budget_telemetry(perf_telemetry={"frame_times_us": smooth_trace})
        self.assertTrue(fb_ok["measured"])
        self.assertTrue(fb_ok["passed"])
        self.assertLessEqual(fb_ok["frame_time_p95_us"], 16_667)

        # Missing telemetry: explicit UNMEASURED (never fake 96.0!), hard FAIL under strict_perf=True
        fb_unm = sota.analyze_frame_budget_telemetry(strict_perf=False)
        self.assertFalse(fb_unm["measured"])
        self.assertEqual(fb_unm["status"], "UNMEASURED")
        fb_strict = sota.analyze_frame_budget_telemetry(strict_perf=True)
        self.assertFalse(fb_strict["passed"])
        self.assertEqual(fb_strict["status"], "UNMEASURED_STRICT_FAIL")

        # Verify evaluate_sota_suite drops efficiency_pareto on tail hitch AND never awards 96.0 unmeasured
        p = self.root / "perf_frame.png"
        Image.fromarray(_make_clean_hierarchy_scene(), "RGB").save(p)
        suite_unm = sota.evaluate_sota_suite([p], strict_perf=False)
        self.assertLessEqual(suite_unm["axes"]["efficiency_pareto"], 85.0)
        suite_strict = sota.evaluate_sota_suite([p], strict_perf=True)
        self.assertLessEqual(suite_strict["axes"]["efficiency_pareto"], 55.0)
        self.assertGreaterEqual(suite_strict["total_issues"], 1)
        suite_hitch = sota.evaluate_sota_suite([p], perf_telemetry={"frame_times_us": hitch_trace})
        self.assertLessEqual(suite_hitch["axes"]["efficiency_pareto"], 58.0)
        self.assertFalse(suite_hitch["critic_advanced_v3"]["adv03_frame_budget"]["passed"])

    # ------------------------------------------------------------------
    # ADV-04 & ADV-05: Kinesthetics / Camera & Streaming / LOD Hysteresis
    # ------------------------------------------------------------------
    def test_adv04_kinesthetics_and_adv05_hysteresis_gates(self) -> None:
        good_kin = {
            "input_buffer_ticks": 6,
            "input_buffer_double_fire": 0,
            "coyote_ticks": 6,
            "coyote_after_jump_blocked": True,
            "camera_dt_invariance_err_m": 0.00012,
            "camera_dead_zone_suppresses_jiggle": True,
            "trauma_sq_ratio": 0.1406,  # (0.3^2)/(0.8^2)
            "hitstop_local_only": True,
            "reduce_motion_zero_shake": True,
        }
        self.assertTrue(m80.evaluate_kinesthetics_telemetry(good_kin)["passed"])

        # Negative control mirroring legacy bugs (0 buffer, 0 coyote, dt*8.5 drift, linear 0.375 shake, global freeze)
        bad_kin = {
            "input_buffer_ticks": 0,
            "input_buffer_double_fire": 1,
            "coyote_ticks": 0,
            "coyote_after_jump_blocked": False,
            "camera_dt_invariance_err_m": 0.042,
            "camera_dead_zone_suppresses_jiggle": False,
            "trauma_sq_ratio": 0.375,
            "hitstop_local_only": False,
            "reduce_motion_zero_shake": False,
        }
        ke_bad = m80.evaluate_kinesthetics_telemetry(bad_kin)
        self.assertFalse(ke_bad["passed"])
        self.assertGreaterEqual(len(ke_bad["violations"]), 7)

        good_hyst = {
            "wasted_chunk_reloads": 0,
            "chunk_unload_margin_chunks": 1,
            "lod_flicker_switches": 0,
            "lod_hysteresis_pct": 12.0,
        }
        self.assertTrue(m80.evaluate_hysteresis_telemetry(good_hyst)["passed"])

        # Negative control mirroring zero-hysteresis chunk border thrash (180 reloads) + LOD flicker
        bad_hyst = {
            "wasted_chunk_reloads": 180,
            "chunk_unload_margin_chunks": 0,
            "lod_flicker_switches": 20,
            "lod_hysteresis_pct": 0.0,
        }
        he_bad = m80.evaluate_hysteresis_telemetry(bad_hyst)
        self.assertFalse(he_bad["passed"])
        self.assertEqual(len(he_bad["violations"]), 4)

    # ------------------------------------------------------------------
    # ADV-06: Localized 3-Frame Temporal Z-Fight Flicker & Depth Ratio
    # ------------------------------------------------------------------
    def test_adv06_temporal_zfight_flicker_and_depth_ratio_gate(self) -> None:
        base = _make_clean_hierarchy_scene(w=320, h=180)
        # Positive control: 3 stable static frames -> 0% flicker
        res_ok = sota.analyze_temporal_zfight_flicker([base, base.copy(), base.copy()])
        self.assertTrue(res_ok["evaluated"])
        self.assertTrue(res_ok["passed"])
        self.assertEqual(res_ok["flicker_block_pct"], 0.0)

        # Negative control: 4%+ alternating striped Z-fighting decal patch across (f0, f1, f2)
        f0 = base.copy()
        f1 = base.copy()
        f2 = base.copy()
        # 64x48 patch on 320x180 (~5.3% area) alternating bright/dark stripes every frame
        f0[60:108, 120:184] = 210
        f1[60:108, 120:184] = 60
        f2[60:108, 120:184] = 210
        res_bad = sota.analyze_temporal_zfight_flicker([f0, f1, f2])
        self.assertFalse(res_bad["passed"])
        self.assertGreater(res_bad["flicker_block_pct"], 4.0)
        self.assertIn("TEMPORAL_ZFIGHT_FLICKER", str(res_bad["issue"]))

        # Verify through evaluate_sota_suite with 3 PNGs on disk
        paths = []
        for idx, arr in enumerate((f0, f1, f2)):
            fp = self.root / f"zfight_{idx}.png"
            Image.fromarray(arr, "RGB").save(fp)
            paths.append(fp)
        suite = sota.evaluate_sota_suite(paths)
        self.assertFalse(suite["critic_advanced_v3"]["adv06_render_pitfalls"]["temporal_zfight_flicker"]["passed"])
        self.assertLess(suite["axes"]["temporal_stability"], 70.0)

        # Perspective depth ratio check: 0.15..4500 (30k) PASS, 0.12..12000 (100k) FAIL
        self.assertTrue(sota.check_perspective_depth_ratio(0.15, 4500.0)["ok"])
        self.assertFalse(sota.check_perspective_depth_ratio(0.12, 12000.0)["ok"])
        bad_cfg = sota.audit_render_pitfall_config(
            {"perspective_near_m": 0.12, "perspective_far_m": 12000.0, "alpha_blend_foliage_count": 2}
        )
        self.assertFalse(bad_cfg["passed"])
        self.assertEqual(len(bad_cfg["violations"]), 2)

    # ------------------------------------------------------------------
    # ADV-07: WCAG 2.2 Contrast, Colorblind Separability & Acoustic Mix
    # ------------------------------------------------------------------
    def test_adv07_wcag_contrast_and_colorblind_separability(self) -> None:
        img_p = self.root / "ui_a11y.png"
        arr = _make_clean_hierarchy_scene()
        # Paint a clean high-contrast ivory-on-obsidian card and a low-contrast grey-on-slate card
        arr[20:70, 20:220] = np.array([22, 24, 28], dtype=np.uint8)
        arr[36:52, 40:200] = np.array([236, 230, 212], dtype=np.uint8)
        arr[90:140, 20:220] = np.array([82, 86, 92], dtype=np.uint8)
        arr[106:122, 40:200] = np.array([138, 142, 148], dtype=np.uint8)  # CR ~= 2.6:1!
        Image.fromarray(arr, "RGB").save(img_p)

        # Verify exact WCAG formula on grey-on-slate swatch (~2.6:1 < 4.5:1)
        cr_bad = sota.wcag_contrast_ratio([138, 142, 148], [82, 86, 92])
        self.assertLess(cr_bad, 3.0)
        cr_good = sota.wcag_contrast_ratio([236, 230, 212], [22, 24, 28])
        self.assertGreater(cr_good, 12.0)

        # Positive control: high-contrast box + blue/orange CVD-safe pair + red/green pair WITH distinct icon
        ok_boxes = [{"id": "title_card", "x": 20, "y": 20, "w": 200, "h": 50, "kind": "card"}]
        ok_pairs = [
            {"id": "faction_ok_palette", "a_rgb": [224, 92, 42], "b_rgb": [36, 138, 198], "distinct_icon": False},
            {"id": "faction_ok_icon", "a_rgb": [190, 62, 56], "b_rgb": [72, 150, 68], "distinct_icon": True},
        ]
        sr_ok = sota.critique_frame(img_p, ui_boxes=ok_boxes, status_pairs=ok_pairs)
        self.assertEqual(sr_ok.wcag_fail_count, 0)
        self.assertEqual(sr_ok.colorblind_fail_count, 0)

        # Negative control: grey-on-slate box (CR~2.6:1) + red-vs-green dot WITHOUT distinct icon
        bad_boxes = [{"id": "low_contrast_card", "x": 20, "y": 90, "w": 200, "h": 50, "kind": "card"}]
        bad_pairs = [
            {"id": "hostile_vs_friendly_dot", "a_rgb": [186, 68, 52], "b_rgb": [78, 144, 62], "distinct_icon": False}
        ]
        sr_bad = sota.critique_frame(img_p, ui_boxes=bad_boxes, status_pairs=bad_pairs)
        fs_bad = qa.analyze_frame_image(img_p, ui_boxes=bad_boxes, status_pairs=bad_pairs)
        self.assertEqual(sr_bad.wcag_fail_count, 1)
        self.assertEqual(sr_bad.colorblind_fail_count, 1)
        self.assertTrue(any("WCAG_LOW_CONTRAST" in i for i in sr_bad.issues), sr_bad.issues)
        self.assertTrue(any("COLORBLIND_UNSEPARABLE" in i for i in sr_bad.issues), sr_bad.issues)
        self.assertTrue(any("WCAG_LOW_CONTRAST" in d for d in fs_bad.defects), fs_bad.defects)
        self.assertTrue(any("COLORBLIND_UNSEPARABLE" in d for d in fs_bad.defects), fs_bad.defects)

    def test_adv07_acoustic_mix_anti_machine_gun_and_bgm_ducking(self) -> None:
        base_audio = {
            "has_audio": True,
            "audio_codec": "pcm_s16le",
            "sample_rate": 48000,
            "channels": 2,
            "audio_kbps": 1536.0,
            "mean_volume_db": -15.2,
            "max_volume_db": -1.8,
            "clipped_pct": 0.0,
            "dynamic_range_db": 13.4,
        }
        # Positive control: varied SFX pitch speeds (std ~0.052) + -4.5 dB BGM ducking
        good_mix = {
            "sfx_speeds": [0.92, 1.04, 0.96, 1.08, 0.94, 1.02, 1.07, 0.95],
            "bgm_normal_gain": 0.85,
            "bgm_ducked_gain": 0.50,  # ~4.6 dB ducking
        }
        sc_ok, ok_ok, ev_ok = m80.score_sfx_acoustic(base_audio, mix_info=good_mix)
        self.assertTrue(ok_ok, ev_ok)
        self.assertGreater(sc_ok, 90.0)

        # Negative control 1: identical 1.000 speed (machine-gunning) -> MUST FAIL
        bad_mg = {"sfx_speeds": [1.0, 1.0, 1.0, 1.0, 1.0], "bgm_duck_db": 4.5}
        sc_mg, ok_mg, ev_mg = m80.score_sfx_acoustic(base_audio, mix_info=bad_mg)
        self.assertFalse(ok_mg, ev_mg)
        self.assertLessEqual(sc_mg, 68.0)
        self.assertIn("SFX_MACHINE_GUN", ev_mg)

        # Negative control 2: 0 dB non-ducking BGM -> MUST FAIL
        bad_duck = {"sfx_speeds": [0.93, 1.05, 0.97, 1.08], "bgm_normal_gain": 0.85, "bgm_ducked_gain": 0.85}
        sc_dk, ok_dk, ev_dk = m80.score_sfx_acoustic(base_audio, mix_info=bad_duck)
        self.assertFalse(ok_dk, ev_dk)
        self.assertIn("NO_BGM_DUCKING", ev_dk)

    # ------------------------------------------------------------------
    # End-to-End Ratchet CLI & Monotonic Policy Protection for ADV-V3
    # ------------------------------------------------------------------
    def test_ratchet_cli_enforces_adv_v3_and_monotonic_policy_lock(self) -> None:
        policy_p = TOOLS_DIR / "critic_policy.json"
        old_policy = json.loads(policy_p.read_text(encoding="utf-8"))
        self.assertIn("critic_advanced_v3_gates", old_policy)

        # Monotonic lock: lowering min_wcag_normal_contrast_ratio or raising max_wasted_chunk_reloads MUST REJECT
        weakened = copy.deepcopy(old_policy)
        weakened["critic_advanced_v3_gates"]["min_wcag_normal_contrast_ratio"] = 3.0
        weakened["critic_advanced_v3_gates"]["max_wasted_chunk_reloads"] = 5
        with self.assertRaises(cr.PolicyDowngradeError) as ctx:
            cr.apply_monotonic_policy_update(old_policy, weakened)
        self.assertIn("min_wcag_normal_contrast_ratio", str(ctx.exception))
        self.assertIn("max_wasted_chunk_reloads", str(ctx.exception))

        # Write clean ADV-03/04/05/06/07 telemetry bundle -> `--live-only --critic-advanced` MUST PASS
        perf_ok = self.root / "perf_ok.json"
        kin_ok = self.root / "kin_ok.json"
        hyst_ok = self.root / "hyst_ok.json"
        mix_ok = self.root / "mix_ok.json"
        rcfg_ok = self.root / "rcfg_ok.json"
        perf_ok.write_text(json.dumps({"frame_times_us": [14_000] * 100}), encoding="utf-8")
        kin_ok.write_text(
            json.dumps(
                {
                    "input_buffer_ticks": 6,
                    "input_buffer_double_fire": 0,
                    "coyote_ticks": 6,
                    "coyote_after_jump_blocked": True,
                    "camera_dt_invariance_err_m": 0.0002,
                    "camera_dead_zone_suppresses_jiggle": True,
                    "trauma_sq_ratio": 0.1406,
                    "hitstop_local_only": True,
                    "reduce_motion_zero_shake": True,
                }
            ),
            encoding="utf-8",
        )
        hyst_ok.write_text(
            json.dumps(
                {
                    "wasted_chunk_reloads": 0,
                    "chunk_unload_margin_chunks": 1,
                    "lod_flicker_switches": 0,
                    "lod_hysteresis_pct": 12.0,
                }
            ),
            encoding="utf-8",
        )
        mix_ok.write_text(
            json.dumps({"sfx_speeds": [0.93, 1.05, 0.96, 1.08, 0.94, 1.03], "bgm_duck_db": 4.5}),
            encoding="utf-8",
        )
        rcfg_ok.write_text(
            json.dumps({"perspective_near_m": 0.15, "perspective_far_m": 4500.0, "alpha_blend_foliage_count": 0}),
            encoding="utf-8",
        )

        proc_ok = subprocess.run(
            [
                sys.executable,
                str(TOOLS_DIR / "check_critic_ratchet.py"),
                "--policy",
                str(policy_p),
                "--live-only",
                "--critic-advanced",
                "--perf-telemetry",
                str(perf_ok),
                "--kinesthetics-json",
                str(kin_ok),
                "--hysteresis-json",
                str(hyst_ok),
                "--audio-mix-json",
                str(mix_ok),
                "--render-config-json",
                str(rcfg_ok),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc_ok.returncode, 0, proc_ok.stdout + proc_ok.stderr)
        self.assertIn("SOURCE: ADV_V3_ONLY", proc_ok.stdout)
        self.assertIn("VERDICT: PASS", proc_ok.stdout)

        # Negative control: inject a single P95 hitch + 180 chunk reloads -> MUST FAIL exit 1!
        perf_bad = self.root / "perf_bad.json"
        hyst_bad = self.root / "hyst_bad.json"
        perf_bad.write_text(json.dumps({"frame_times_us": [11_000] * 56 + [42_000] * 4}), encoding="utf-8")
        hyst_bad.write_text(
            json.dumps({"wasted_chunk_reloads": 180, "chunk_unload_margin_chunks": 0, "lod_flicker_switches": 12, "lod_hysteresis_pct": 0.0}),
            encoding="utf-8",
        )
        proc_bad = subprocess.run(
            [
                sys.executable,
                str(TOOLS_DIR / "check_critic_ratchet.py"),
                "--policy",
                str(policy_p),
                "--live-only",
                "--critic-advanced",
                "--perf-telemetry",
                str(perf_bad),
                "--hysteresis-json",
                str(hyst_bad),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc_bad.returncode, 1, proc_bad.stdout + proc_bad.stderr)
        self.assertIn("max_frame_time_p95_us_60hz", proc_bad.stdout)
        self.assertIn("max_wasted_chunk_reloads", proc_bad.stdout)
        self.assertIn("VERDICT: FAIL", proc_bad.stdout)

    def test_sota_visual_critic_cli_emits_adv_v3_markdown_and_json(self) -> None:
        fdir = self.root / "cli_frames"
        fdir.mkdir()
        Image.fromarray(_make_clean_hierarchy_scene(hero_pop=True, calm_rest_areas=True), "RGB").save(fdir / "f0.png")
        out_md = self.root / "sota_adv.md"
        out_json = self.root / "sota_adv.json"
        proc = subprocess.run(
            [
                sys.executable,
                str(TOOLS_DIR / "sota_visual_critic.py"),
                "--frames-dir",
                str(fdir),
                "--pattern",
                "f*.png",
                "--art-style",
                "guoman_huijuan",
                "--label",
                "CLI_ADV_Test",
                "--out-md",
                str(out_md),
                "--out-json",
                str(out_json),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("ADV(", proc.stdout)
        md = out_md.read_text(encoding="utf-8")
        self.assertIn("2b. Critic Advanced V3 Telemetry", md)
        payload = json.loads(out_json.read_text(encoding="utf-8"))
        self.assertIn("critic_advanced_v3", payload)
        self.assertEqual(payload["critic_advanced_v3"]["adv03_frame_budget"]["status"], "UNMEASURED")


if __name__ == "__main__":
    unittest.main(verbosity=2)
