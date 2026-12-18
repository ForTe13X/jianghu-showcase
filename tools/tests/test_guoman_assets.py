"""Validation suite for Jianghu's Guoman Wuxia Art-Style Spec & Ink-Wash Narrative Assets.

Verifies:
  1. `rust/assets/specs/art_style_presets.json` schema, pure-integer discipline, bounds,
     safety blocklist, grading continuity invariant, and anti-tautology style distinctness.
  2. All 3 Heluo-style branching Chinese RPG encounters (M105 & M106 references + asset paths).
  3. Every image under `rust/assets/ui/guoman/`: valid format, Power-of-Two dimensions,
     `< 4 MB` total budget, non-blank high-contrast ink/art imagery, RGBA portrait cutout,
     plus synthetic negative controls proving blank/clone inputs are rejected.
"""
from __future__ import annotations

import json
import os
import re
import unittest
from pathlib import Path

try:
    from PIL import Image
except ImportError:  # pragma: no cover
    Image = None

REPO_ROOT = Path(__file__).resolve().parents[2]
SPEC_PATH = REPO_ROOT / "rust" / "assets" / "specs" / "art_style_presets.json"
GUOMAN_UI_DIR = REPO_ROOT / "rust" / "assets" / "ui" / "guoman"
STUDY_DOC_PATH = REPO_ROOT / "docs" / "design" / "GUOMAN_WUXIA_AESTHETICS_STUDY.md"

SNAKE_CASE_RE = re.compile(r"^[a-z][a-z0-9_]*$")
CJK_RE = re.compile(r"[\u4e00-\u9fff]")

BANNED_SPEC_TOKENS = (
    "..",
    "cmd",
    "powershell",
    "http://",
    "https://",
    "file://",
    "c:\\",
    "d:\\",
    "c:/",
    "d:/",
    "\x00",
)

MAX_TOTAL_ASSET_BYTES = 4 * 1024 * 1024  # Strict < 4 MB budget

EXPECTED_PLATES = {
    "cutscene_qinghe_hearth_oath.png": (1024, 512),
    "cutscene_jianmen_crypt_boulder.png": (1024, 512),
    "cutscene_yuelu_stele_duel.png": (1024, 512),
}
EXPECTED_PORTRAITS = {
    "portrait_xingzhe_halfbody.png": (512, 512),
    "portrait_linwan_halfbody.png": (512, 512),
}


def is_pow2(n: int) -> bool:
    return n > 0 and (n & (n - 1)) == 0


def assert_no_floats(obj, path: str = "root") -> None:
    if isinstance(obj, float):
        raise AssertionError(f"Float value {obj!r} forbidden at {path}; spec must use pure integers")
    if isinstance(obj, dict):
        for k, v in obj.items():
            assert_no_floats(v, f"{path}.{k}")
    elif isinstance(obj, list):
        for i, v in enumerate(obj):
            assert_no_floats(v, f"{path}[{i}]")


def validate_style_distinctness(guoman: dict, photoreal: dict) -> list[str]:
    """Returns a list of distinctness violations; empty list means genuinely distinct presets."""
    errors: list[str] = []

    if guoman["display_name_zh"] == photoreal["display_name_zh"]:
        errors.append("display_name_zh identical between styles")

    gl, pl = guoman["lighting"], photoreal["lighting"]
    if gl["sun_color_rgb"] == pl["sun_color_rgb"]:
        errors.append("sun_color_rgb identical")
    if gl["sun_illuminance_lux"] <= pl["sun_illuminance_lux"]:
        errors.append("guoman sun_illuminance_lux must exceed song_photoreal")
    if gl["sun_elevation_deg_x10"] >= pl["sun_elevation_deg_x10"]:
        errors.append("guoman sun_elevation_deg_x10 must be lower (more painterly raking angle)")
    if gl["ambient_sky_color_rgb"] == pl["ambient_sky_color_rgb"]:
        errors.append("ambient_sky_color_rgb identical")
    if gl["ambient_brightness"] <= pl["ambient_brightness"]:
        errors.append("guoman ambient_brightness must lift shadow readability above photoreal")
    if gl["lantern_warmth_bps"] <= pl["lantern_warmth_bps"]:
        errors.append("guoman lantern_warmth_bps must exceed photoreal")

    ga, pa = guoman["atmosphere"], photoreal["atmosphere"]
    if ga["fog_color_rgb"] == pa["fog_color_rgb"]:
        errors.append("fog_color_rgb identical")
    if ga["fog_density_bps"] >= pa["fog_density_bps"]:
        errors.append("guoman fog_density_bps must be cleaner than photoreal baseline")

    gc, pc = guoman["color_grading"], photoreal["color_grading"]
    if gc["post_saturation_bps"] <= pc["post_saturation_bps"] + 500:
        errors.append("guoman post_saturation_bps must be meaningfully higher (+500 bps min)")
    if gc["midtones_saturation_bps"] <= pc["midtones_saturation_bps"] + 600:
        errors.append("guoman midtones_saturation_bps must be meaningfully higher (+600 bps min)")
    if gc["bloom_intensity_bps"] <= pc["bloom_intensity_bps"] + 400:
        errors.append("guoman bloom_intensity_bps must be meaningfully higher (+400 bps min)")
    # Per c46ba4e3: warmth lives in directional sun/lantern light while ColorGrading keeps
    # rice paper neutral (|temperature_bps| <= 100) and distinct from song_photoreal.
    if gc["temperature_bps"] == pc["temperature_bps"] or abs(gc["temperature_bps"]) > 100:
        errors.append("guoman temperature_bps must stay rice-paper neutral (<=100 bps) and distinct from photoreal")

    gs, ps = guoman["stylized_shader"], photoreal["stylized_shader"]
    if gs["rim_light_strength_bps"] <= ps["rim_light_strength_bps"] + 2000:
        errors.append("guoman rim_light_strength_bps must exceed photoreal by > 2000 bps")
    if gs["foliage_vibrancy_bps"] <= ps["foliage_vibrancy_bps"] + 1500:
        errors.append("guoman foliage_vibrancy_bps must exceed photoreal by > 1500 bps")
    if gs["hero_sash_chroma_bps"] <= ps["hero_sash_chroma_bps"] + 1500:
        errors.append("guoman hero_sash_chroma_bps must boost hero silhouette pop")

    gu, pu = guoman["ui_theme"], photoreal["ui_theme"]
    if gu["choice_highlight_rgba"] == pu["choice_highlight_rgba"]:
        errors.append("choice_highlight_rgba identical")
    # Guoman highlight must be distinctly teal-cyan (G & B markedly above R)
    cr, cg, cb, _ = gu["choice_highlight_rgba"]
    if not (cb > cr + 50 and cg > cr + 40):
        errors.append(f"guoman choice_highlight_rgba {gu['choice_highlight_rgba']} must be teal-cyan")

    return errors


def evaluate_image_art_quality(im: "Image.Image", is_portrait: bool) -> list[str]:
    """Validates PoT dimensions, contrast, edge detail, and framing/alpha cutout quality."""
    errors: list[str] = []
    w, h = im.size
    if not (is_pow2(w) and is_pow2(h)):
        errors.append(f"Non-PoT dimensions: {w}x{h}")

    if is_portrait:
        if im.mode != "RGBA":
            errors.append(f"Portrait must be RGBA, got {im.mode}")
            return errors
        rgba = list(im.get_flattened_data() if hasattr(im, "get_flattened_data") else im.getdata())
        total = len(rgba)
        transparent = sum(1 for _, _, _, a in rgba if a < 12)
        opaque = sum(1 for _, _, _, a in rgba if a > 200)
        if transparent / total < 0.15:
            errors.append(f"Portrait transparent margin too small ({transparent/total:.2%})")
        if opaque / total < 0.22:
            errors.append(f"Portrait opaque figure area too small ({opaque/total:.2%})")
        fg_lums = [0.299 * r + 0.587 * g + 0.114 * b for r, g, b, a in rgba if a > 128]
        fg_sat = [max(r, g, b) - min(r, g, b) for r, g, b, a in rgba if a > 128]
        if not fg_lums:
            errors.append("Portrait has no foreground pixels")
            return errors
        mean_l = sum(fg_lums) / len(fg_lums)
        std_l = (sum((v - mean_l) ** 2 for v in fg_lums) / len(fg_lums)) ** 0.5
        mean_sat = sum(fg_sat) / len(fg_sat)
        if std_l < 28.0:
            errors.append(f"Portrait luminance contrast too flat (std={std_l:.1f})")
        if mean_sat < 14.0:
            errors.append(f"Portrait lacks painted color chroma (mean_sat={mean_sat:.1f})")
    else:
        rgb_im = im.convert("RGB")
        l_im = rgb_im.convert("L")
        gray = list(l_im.get_flattened_data() if hasattr(l_im, "get_flattened_data") else l_im.getdata())
        total = len(gray)
        mean_l = sum(gray) / total
        std_l = (sum((v - mean_l) ** 2 for v in gray) / total) ** 0.5
        if std_l < 32.0:
            errors.append(f"Cutscene plate contrast too flat (std={std_l:.1f})")
        # Interior artwork (rows 15%..85%) must contain both crisp dark ink AND luminous parchment wash
        y0, y1 = int(h * 0.15), int(h * 0.85)
        interior = gray[y0 * w : y1 * w]
        dark_ink = sum(1 for v in interior if v < 68) / len(interior)
        light_wash = sum(1 for v in interior if v > 165) / len(interior)
        if dark_ink < 0.04:
            errors.append(f"Cutscene plate lacks crisp ink linework/shadows (dark_ink={dark_ink:.2%})")
        if light_wash < 0.08:
            errors.append(f"Cutscene plate lacks bright Xuan-paper/cloud wash (light_wash={light_wash:.2%})")
        # Verify horizontal torn-ink widescreen frame borders at top & bottom strips (top/bottom 4%)
        top_strip = gray[: int(h * 0.04) * w]
        bot_strip = gray[int(h * 0.96) * w :]
        if (sum(top_strip) / len(top_strip)) > 35.0 or (sum(bot_strip) / len(bot_strip)) > 35.0:
            errors.append("Cutscene plate missing dark torn-ink horizontal widescreen matte borders")

    # Edge / brushwork gradient detail check (rejects flat solid colors or smooth featureless gradients)
    gray_im = im.convert("L")
    px = gray_im.load()
    grad_sum = 0
    grad_cnt = 0
    step = 2
    for y in range(1, h - 1, step):
        for x in range(1, w - 1, step):
            grad_sum += abs(px[x + 1, y] - px[x - 1, y]) + abs(px[x, y + 1] - px[x, y - 1])
            grad_cnt += 1
    mean_grad = grad_sum / max(1, grad_cnt)
    if mean_grad < 7.5:
        errors.append(f"Image lacks brushwork/linework detail (mean_grad={mean_grad:.2f})")

    return errors


class TestGuomanArtDirectionAndAssets(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.raw_spec = SPEC_PATH.read_text(encoding="utf-8")
        cls.spec = json.loads(cls.raw_spec)
        cls.styles_by_id = {s["id"]: s for s in cls.spec["styles"]}

    def test_design_study_document_exists_and_covers_all_pillars(self) -> None:
        self.assertTrue(STUDY_DOC_PATH.is_file(), f"Missing design doc: {STUDY_DOC_PATH}")
        text = STUDY_DOC_PATH.read_text(encoding="utf-8")
        for token in (
            "国漫绘卷",
            "写实古韵",
            "水墨国漫",
            "立绘",
            "琉璃瓦",
            "银杏",
            "桃花",
            "侠客",
            "营造法式",
            "轻功",
            "十二时辰",
            "88_35",
            "95_35",
            "ColorGrading",
            "art_style_presets.json",
        ):
            self.assertIn(token, text, f"Design study missing required topic token: {token}")

    def test_spec_schema_pure_integers_and_safety_blocklist(self) -> None:
        self.assertEqual(self.spec["schema_version"], 1)
        self.assertEqual(self.spec["doc_id"], "song_art_style_presets_v1")
        self.assertEqual(self.spec["default_style_id"], "guoman_huijuan")
        assert_no_floats(self.spec)

        lowered = self.raw_spec.lower()
        for banned in BANNED_SPEC_TOKENS:
            self.assertNotIn(banned, lowered, f"Banned spec token found: {banned!r}")

    def test_both_presets_present_bounded_and_continuous(self) -> None:
        self.assertEqual(set(self.styles_by_id.keys()), {"guoman_huijuan", "song_photoreal"})
        self.assertEqual(self.styles_by_id["guoman_huijuan"]["display_name_zh"], "国漫绘卷")
        self.assertEqual(self.styles_by_id["song_photoreal"]["display_name_zh"], "写实古韵")

        for sid, s in self.styles_by_id.items():
            self.assertRegex(sid, SNAKE_CASE_RE)
            self.assertRegex(s["display_name_zh"], CJK_RE)
            self.assertRegex(s["tagline_zh"], CJK_RE)

            lt = s["lighting"]
            for key in ("sun_color_rgb", "sunset_sun_color_rgb", "ambient_sky_color_rgb", "lantern_color_rgb"):
                self.assertEqual(len(lt[key]), 3, f"{sid}.lighting.{key}")
                self.assertTrue(all(0 <= c <= 255 for c in lt[key]))
            self.assertTrue(10_000 <= lt["sun_illuminance_lux"] <= 120_000)
            self.assertTrue(50 <= lt["sun_elevation_deg_x10"] <= 850)
            self.assertTrue(40 <= lt["sunset_elevation_deg_x10"] <= 350)
            self.assertTrue(20 <= lt["ambient_brightness"] <= 500)
            self.assertTrue(5_000 <= lt["lantern_warmth_bps"] <= 20_000)

            at = s["atmosphere"]
            self.assertEqual(len(at["fog_color_rgb"]), 3)
            self.assertEqual(len(at["fog_directional_rgba"]), 4)
            self.assertTrue(all(0 <= c <= 255 for c in at["fog_color_rgb"] + at["fog_directional_rgba"]))
            self.assertLess(at["fog_start_m"], at["fog_end_m"])
            self.assertTrue(1_000 <= at["fog_density_bps"] <= 15_000)

            cg = s["color_grading"]
            self.assertEqual(cg["tonemapping"], "AgX")
            self.assertTrue(9_000 <= cg["exposure_ev100_x1000"] <= 15_000)
            self.assertTrue(0 <= cg["bloom_intensity_bps"] <= 5_000)
            self.assertTrue(7_000 <= cg["post_saturation_bps"] <= 15_000)
            self.assertTrue(8_000 <= cg["contrast_bps"] <= 14_000)
            # main.rs continuity invariant: shadows == highlights & shadows.sat < midtones.sat
            self.assertEqual(cg["shadows_gain_bps"], cg["highlights_gain_bps"])
            self.assertEqual(cg["shadows_saturation_bps"], cg["highlights_saturation_bps"])
            self.assertLess(cg["shadows_saturation_bps"], cg["midtones_saturation_bps"])

            sh = s["stylized_shader"]
            self.assertTrue(0 <= sh["rim_light_strength_bps"] <= 10_000)
            self.assertTrue(100 <= sh["rim_light_power_x100"] <= 800)
            self.assertTrue(7_000 <= sh["foliage_vibrancy_bps"] <= 16_000)

            ui = s["ui_theme"]
            for key in (
                "dialogue_bg_rgba",
                "gold_accent_rgba",
                "choice_idle_rgba",
                "choice_highlight_rgba",
                "choice_highlight_edge_rgba",
                "text_primary_rgba",
                "text_speaker_rgba",
                "compass_bg_top_rgba",
                "compass_accent_rgba",
            ):
                self.assertEqual(len(ui[key]), 4, f"{sid}.ui_theme.{key}")
                self.assertTrue(all(0 <= c <= 255 for c in ui[key]))
            self.assertEqual(ui["continue_key_cap"], "F")
            self.assertRegex(ui["continue_key_label_zh"], CJK_RE)

    def test_presets_are_genuinely_distinct_with_negative_control(self) -> None:
        guoman = self.styles_by_id["guoman_huijuan"]
        photoreal = self.styles_by_id["song_photoreal"]
        # Positive assertion: live presets must have zero distinctness errors
        self.assertEqual(validate_style_distinctness(guoman, photoreal), [])

        # Anti-tautology negative control: cloning song_photoreal must FAIL validation!
        cloned = json.loads(json.dumps(photoreal))
        cloned_errors = validate_style_distinctness(cloned, photoreal)
        self.assertGreaterEqual(
            len(cloned_errors),
            10,
            "Negative control failed: identical style clones were not rejected!",
        )

    def test_compass_and_three_branching_chinese_rpg_encounters(self) -> None:
        compass = self.spec["compass_config"]
        self.assertEqual(len(compass["shichen_labels_zh"]), 12)
        self.assertEqual(compass["cardinals_zh"], ["西", "北", "东", "南"])
        self.assertIn("辰时", compass["sample_display_zh"])

        encounters = self.spec["story_encounters"]
        self.assertEqual(len(encounters), 3)
        milestones = {e["source_milestone"] for e in encounters}
        self.assertIn("M105", milestones)
        self.assertIn("M106", milestones)

        seen_ids = set()
        for enc in encounters:
            self.assertRegex(enc["id"], SNAKE_CASE_RE)
            self.assertNotIn(enc["id"], seen_ids)
            seen_ids.add(enc["id"])
            self.assertRegex(enc["title_zh"], CJK_RE)
            self.assertRegex(enc["speaker_name_zh"], CJK_RE)
            self.assertRegex(enc["prompt_zh"], CJK_RE)
            self.assertTrue(0 <= enc["region_id"] <= 30)

            plate_path = REPO_ROOT / "rust" / "assets" / enc["cutscene_plate"]
            portrait_path = REPO_ROOT / "rust" / "assets" / enc["portrait_asset"]
            self.assertTrue(plate_path.is_file(), f"Missing cutscene plate: {plate_path}")
            self.assertTrue(portrait_path.is_file(), f"Missing portrait asset: {portrait_path}")

            choices = enc["choices"]
            self.assertGreaterEqual(len(choices), 4)
            skilled = [c for c in choices if c["check_skill"] != "none"]
            deferred = [c for c in choices if c["outcome_tag"] == "deferred"]
            self.assertGreaterEqual(len(skilled), 3, f"{enc['id']} needs >= 3 multi-solution skill routes")
            self.assertEqual(len(deferred), 1, f"{enc['id']} needs 1 leave/defer route")
            for ch in choices:
                self.assertRegex(ch["id"], SNAKE_CASE_RE)
                self.assertRegex(ch["label_zh"], CJK_RE)
                self.assertRegex(ch["result_narration_zh"], CJK_RE)
                self.assertGreaterEqual(ch["check_threshold"], 0)

    def test_guoman_ui_assets_pot_budget_and_art_quality(self) -> None:
        self.assertTrue(GUOMAN_UI_DIR.is_dir(), f"Missing asset dir: {GUOMAN_UI_DIR}")
        files = sorted(p for p in GUOMAN_UI_DIR.iterdir() if p.is_file())
        expected_names = set(EXPECTED_PLATES) | set(EXPECTED_PORTRAITS)
        self.assertEqual({p.name for p in files}, expected_names)

        total_bytes = sum(p.stat().st_size for p in files)
        self.assertLess(
            total_bytes,
            MAX_TOTAL_ASSET_BYTES,
            f"Guoman UI assets exceed 4 MB budget: {total_bytes} bytes",
        )
        for p in files:
            self.assertGreater(p.stat().st_size, 15_000, f"Asset suspiciously tiny: {p.name}")

        if Image is None:  # pragma: no cover
            self.skipTest("Pillow not installed")

        for fname, (ew, eh) in EXPECTED_PLATES.items():
            with Image.open(GUOMAN_UI_DIR / fname) as im:
                self.assertEqual(im.size, (ew, eh), f"{fname} size mismatch")
                errs = evaluate_image_art_quality(im, is_portrait=False)
                self.assertEqual(errs, [], f"{fname} failed visual quality check: {errs}")

        for fname, (ew, eh) in EXPECTED_PORTRAITS.items():
            with Image.open(GUOMAN_UI_DIR / fname) as im:
                self.assertEqual(im.size, (ew, eh), f"{fname} size mismatch")
                errs = evaluate_image_art_quality(im, is_portrait=True)
                self.assertEqual(errs, [], f"{fname} failed portrait quality check: {errs}")

    def test_image_quality_validator_negative_controls(self) -> None:
        if Image is None:  # pragma: no cover
            self.skipTest("Pillow not installed")
        # Blank flat grey cutscene must fail
        flat_plate = Image.new("RGB", (1024, 512), (128, 128, 128))
        self.assertTrue(evaluate_image_art_quality(flat_plate, is_portrait=False))
        # Non-PoT portrait with no alpha transparency must fail
        bad_portrait = Image.new("RGBA", (300, 300), (140, 140, 140, 255))
        errs = evaluate_image_art_quality(bad_portrait, is_portrait=True)
        self.assertGreaterEqual(len(errs), 3, f"Expected >=3 negative-control failures, got {errs}")


if __name__ == "__main__":
    unittest.main()
