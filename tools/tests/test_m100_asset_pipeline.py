#!/usr/bin/env python3
"""
M100 Track 3 — Unit & Anti-Tautology Test Suite for Wave 5A/5B Hero GLBs,
KTX2 (BC7/BC5) Micro-PBR Pipeline, and Offline 6-DoF Alpine Slope Prop Settling.

All temporary test artifacts are strictly created under `E:\\tmp\\jianghu\\m100_test_scratch`
(zero writes to Disk C: or D:).
"""

from __future__ import annotations

import json
import shutil
import tempfile
import unittest
from pathlib import Path

import numpy as np
from PIL import Image

from tools.cook_ktx2_pbr import (
    DEFAULT_AUDIT_MD,
    M107_AUDIT_MD,
    PBR_KTX2_DIR,
    TEXTURES_DIR,
    WAVE5_KTX2_DIR,
    WAVE5_KTX2_MANIFEST,
    WAVE5_KTX2_MAX_TOTAL_BYTES,
    _audit_wave1_4_embedded_textures,
    compute_sobel_micro_grain,
    cook_single_image_to_ktx2,
    detect_ktx_encoders,
    expected_mipmap_levels,
    is_power_of_two,
    nearest_power_of_two,
    parse_ktx2_header,
    validate_normal_map_unit_length,
    validate_standalone_pot_textures,
    validate_wave5_ktx2_pack,
)
from tools.settle_slope_props import (
    AlpineTerrain,
    build_tangent_rotation,
    evaluate_placement,
    extract_glb_base_footprint,
    rect_footprint,
    run_slope_sweep_and_negative_controls,
    settle_prop_6dof,
)
from tools.upgrade_wave1_4_hero_glbs import (
    WAVE1_4_BEFORE_BASELINE,
    audit_all_wave1_4_glbs,
)
from tools.upgrade_wave5_hero_glbs import (
    REPO_ROOT,
    WAVE5_BEFORE_BASELINE,
    audit_all_wave5_glbs,
    inspect_glb,
    validate_glb_upgrade,
)

E_TEST_SCRATCH = Path(r"E:\tmp\jianghu\m100_test_scratch")


class TestWave5HeroGlbUpgrades(unittest.TestCase):
    """Verify all 7 upgraded Wave 5A/5B Yingzao Fashi GLBs against integrity & AR7 parity gates."""

    def test_all_seven_wave5_glbs_exist_and_pass_full_integrity(self) -> None:
        results = audit_all_wave5_glbs()
        self.assertEqual(len(results), 7)
        for info in results:
            with self.subTest(glb=info["file"]):
                self.assertTrue(info["valid"], f"{info['file']} failed: {info['errors']}")
                self.assertTrue(info["all_positions_finite"])
                self.assertTrue(info["has_normals"] and info["all_normals_finite"])
                self.assertLessEqual(info["normal_unit_err_mean"], 0.01)
                self.assertLessEqual(info["normal_unit_err_max"], 0.05)
                self.assertTrue(info["has_uvs"] and info["all_uvs_finite"])
                self.assertTrue(info["has_tangents"] and info["all_tangents_finite"])
                self.assertTrue(info["indices_in_bounds"])

    def test_grounding_ar7_aabb_parity_and_density_upgrade(self) -> None:
        for fn, base in sorted(WAVE5_BEFORE_BASELINE.items()):
            glb_path = REPO_ROOT / base["rel_path"]
            self.assertTrue(glb_path.is_file(), f"Missing Wave 5 GLB: {glb_path}")
            info = inspect_glb(glb_path)
            ok, errs, parity = validate_glb_upgrade(info, base)
            with self.subTest(glb=fn):
                self.assertTrue(ok, f"{fn} failed upgrade gates: {errs}")
                # Grounded flush at y=0
                self.assertLessEqual(abs(info["y_min_m"]), 0.02)
                # AR7 bounding-box parity <= 5% on every axis
                self.assertLessEqual(parity["dx"], 0.05)
                self.assertLessEqual(parity["dy"], 0.05)
                self.assertLessEqual(parity["dz"], 0.05)
                # >= 3x triangle density and >= 4,000 hero tris
                self.assertGreaterEqual(parity["density_mult"], 3.0)
                self.assertGreaterEqual(info["tris"], 4000)
                # >= 4 distinct multi-material PBR slots with real metallicRoughness & normal maps
                self.assertGreaterEqual(info["materials"], 4)
                self.assertGreaterEqual(info["mr_textured_materials"], 4)
                self.assertGreaterEqual(info["normal_textured_materials"], 4)
                self.assertGreaterEqual(info["base_textured_materials"], 4)

    def test_negative_control_rejects_ar7_drift_and_ungrounded_glb(self) -> None:
        """Anti-tautology control: verify GLB validator rejects drifted bounds, floating base, and low tris."""
        sample_fn = "m94_lushan_white_deer_stone_gate.glb"
        base = WAVE5_BEFORE_BASELINE[sample_fn]
        real_info = inspect_glb(REPO_ROOT / base["rel_path"])

        bad_info = dict(real_info)
        bad_info["bounds_m"] = [base["bounds_m"][0] * 1.18, base["bounds_m"][1], base["bounds_m"][2]]
        bad_info["y_min_m"] = 0.25
        bad_info["tris"] = 800
        bad_info["materials"] = 2
        ok, errs, _ = validate_glb_upgrade(bad_info, base)
        self.assertFalse(ok, "Validator failed to reject corrupted/drifted GLB")
        joined = " | ".join(errs)
        self.assertIn("AR7 AABB dx drift", joined)
        self.assertIn("ungrounded base", joined)
        self.assertIn("triangle density", joined)
        self.assertIn("material slots", joined)


class TestKtx2MicroPbrPipeline(unittest.TestCase):
    """Verify PoT mipmap math, Sobel anti-clay, normal unit-length, and honest KTX2 BC7/BC5 cooking."""

    def setUp(self) -> None:
        E_TEST_SCRATCH.mkdir(parents=True, exist_ok=True)
        self.tmp_dir = Path(tempfile.mkdtemp(prefix="m100_ktx2_", dir=str(E_TEST_SCRATCH)))

    def tearDown(self) -> None:
        shutil.rmtree(self.tmp_dir, ignore_errors=True)

    def test_power_of_two_and_mipmap_level_calculations(self) -> None:
        self.assertTrue(is_power_of_two(512, 512))
        self.assertTrue(is_power_of_two(256, 512))
        self.assertFalse(is_power_of_two(240, 580))
        self.assertFalse(is_power_of_two(640, 224))
        self.assertEqual(nearest_power_of_two(240), 256)
        self.assertEqual(nearest_power_of_two(580), 512)
        self.assertEqual(expected_mipmap_levels(512, 512), 10)
        self.assertEqual(expected_mipmap_levels(256, 256), 9)
        self.assertEqual(expected_mipmap_levels(1024, 1024), 11)

    def test_negative_control_sobel_anti_clay_catches_flat_textures(self) -> None:
        """Anti-tautology control: flat clay RGB and flat ORM MUST fail Sobel micro-grain check."""
        flat_clay = np.full((64, 64, 3), 128, dtype=np.uint8)
        res_flat = compute_sobel_micro_grain(flat_clay, role="albedo")
        self.assertFalse(res_flat["anti_clay_pass"])
        self.assertEqual(res_flat["sobel_mean"], 0.0)

        flat_orm = np.full((64, 64, 3), [255, 190, 0], dtype=np.uint8)
        res_orm_flat = compute_sobel_micro_grain(flat_orm, role="orm")
        self.assertFalse(res_orm_flat["anti_clay_pass"])

        # Textured micro-grain MUST pass
        rng = np.random.default_rng(100)
        textured = np.clip(128 + rng.normal(0, 22, (64, 64, 3)), 0, 255).astype(np.uint8)
        res_tex = compute_sobel_micro_grain(textured, role="albedo")
        self.assertTrue(res_tex["anti_clay_pass"])
        self.assertGreater(res_tex["sobel_mean"], 0.02)

    def test_negative_control_normal_map_unit_length_catches_corrupted_normals(self) -> None:
        """Anti-tautology control: non-unit or inward -Z normal maps MUST fail validation."""
        # Valid outward tangent normal map (subtle relief around (0, 0, +1))
        yy, xx = np.mgrid[0:64, 0:64].astype(np.float32) / 64.0
        nx = 0.25 * np.sin(xx * 6.0 * np.pi)
        ny = 0.25 * np.cos(yy * 6.0 * np.pi)
        nz = np.sqrt(np.maximum(1.0 - nx * nx - ny * ny, 0.01))
        valid_u8 = np.clip(np.stack([nx * 0.5 + 0.5, ny * 0.5 + 0.5, nz * 0.5 + 0.5], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
        ok_res = validate_normal_map_unit_length(valid_u8)
        self.assertTrue(ok_res["normal_valid"])
        self.assertLess(ok_res["unit_err_mean"], 0.01)

        # Negative control A: flat dark invalid RGB (length != 1, nz < 0)
        bad_dark = np.full((64, 64, 3), 20, dtype=np.uint8)
        res_dark = validate_normal_map_unit_length(bad_dark)
        self.assertFalse(res_dark["normal_valid"])
        self.assertEqual(res_dark["positive_z_ratio"], 0.0)

        # Negative control B: inverted Z hemisphere (nz = -1 -> B = 0)
        bad_inv = np.full((64, 64, 3), [128, 128, 0], dtype=np.uint8)
        res_inv = validate_normal_map_unit_length(bad_inv)
        self.assertFalse(res_inv["normal_valid"])

    def test_offline_plan_only_mode_is_honest_zero_greenwashing(self) -> None:
        """When encoders are absent, cook_single_image_to_ktx2 emits a plan and NEVER fakes KTX2 files."""
        enc_disabled = detect_ktx_encoders(allow_encoders=False)
        self.assertFalse(enc_disabled["available"])
        self.assertEqual(enc_disabled["mode"], "PLAN_ONLY_ENCODER_DISABLED")

        rng = np.random.default_rng(77)
        arr = np.clip(130 + rng.normal(0, 20, (64, 64, 3)), 0, 255).astype(np.uint8)
        rec = cook_single_image_to_ktx2(
            Image.fromarray(arr, "RGB"),
            stem="plan_only_albedo",
            role="albedo",
            cook_dir=self.tmp_dir,
            encoders=enc_disabled,
        )
        self.assertFalse(rec["cooked"])
        self.assertEqual(rec["ktx2_bytes"], 0)
        self.assertEqual(rec["status"], "PLAN_ONLY_NO_ENCODER")
        self.assertIn("toktx", rec["cook_command_plan"])
        self.assertEqual(list(self.tmp_dir.glob("*.ktx2")), [])

    def test_live_bc7_and_bc5_ktx2_cooking_when_encoder_installed(self) -> None:
        """When toktx/ktx are present on machine, verify real BC7_SRGB and BC5_UNORM KTX2 output headers."""
        enc = detect_ktx_encoders(allow_encoders=True)
        if not enc["available"]:
            self.skipTest("toktx/ktx binaries not installed on this host")

        rng = np.random.default_rng(1001)
        alb_u8 = np.clip(120 + rng.normal(0, 24, (64, 64, 3)), 0, 255).astype(np.uint8)
        rec_alb = cook_single_image_to_ktx2(
            Image.fromarray(alb_u8, "RGB"),
            stem="test_bc7_albedo",
            role="albedo",
            cook_dir=self.tmp_dir,
            encoders=enc,
        )
        self.assertTrue(rec_alb["cooked"])
        hdr_alb = parse_ktx2_header(Path(rec_alb["ktx2_path"]))
        self.assertEqual(hdr_alb["vk_format"], "VK_FORMAT_BC7_SRGB_BLOCK")
        self.assertEqual(hdr_alb["level_count"], 7)
        self.assertEqual(hdr_alb["supercompression"], "ZSTANDARD")

        yy, xx = np.mgrid[0:64, 0:64].astype(np.float32) / 64.0
        nx = 0.20 * np.sin(xx * 8.0 * np.pi)
        ny = 0.20 * np.cos(yy * 8.0 * np.pi)
        nz = np.sqrt(np.maximum(1.0 - nx * nx - ny * ny, 0.05))
        nrm_u8 = np.clip(np.stack([nx * 0.5 + 0.5, ny * 0.5 + 0.5, nz * 0.5 + 0.5], axis=-1) * 255.0 + 0.5, 0, 255).astype(np.uint8)
        rec_nrm = cook_single_image_to_ktx2(
            Image.fromarray(nrm_u8, "RGB"),
            stem="test_bc5_normal",
            role="normal",
            cook_dir=self.tmp_dir,
            encoders=enc,
        )
        self.assertTrue(rec_nrm["cooked"])
        hdr_nrm = parse_ktx2_header(Path(rec_nrm["ktx2_path"]))
        self.assertEqual(hdr_nrm["vk_format"], "VK_FORMAT_BC5_UNORM_BLOCK")
        self.assertEqual(hdr_nrm["level_count"], 7)
        self.assertEqual(hdr_nrm["supercompression"], "ZSTANDARD")

    def test_existing_pbr_ktx2_headers_parse_cleanly(self) -> None:
        ktx2_files = sorted(PBR_KTX2_DIR.rglob("*.ktx2"))
        self.assertGreater(len(ktx2_files), 0)
        for kp in ktx2_files[:12]:
            hdr = parse_ktx2_header(kp)
            self.assertTrue(hdr["is_pot"])
            self.assertTrue(hdr["has_full_mipchain"])


class TestOfflineSlopeSettling(unittest.TestCase):
    """Verify offline 6-DoF alpine slope prop settling across 0..35 deg & anti-tautology negative controls."""

    def test_planar_slope_sweep_0_to_35_deg_exact_contact_and_tangent_alignment(self) -> None:
        fp = rect_footprint(1.5, 1.2, grid_n=5)
        for slope_deg in (0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0):
            for az_deg in (0.0, 37.0, 115.0):
                terr = AlpineTerrain(slope_deg=slope_deg, azimuth_deg=az_deg, undulation_amp=0.0, base_height=10.0)
                res = settle_prop_6dof(
                    f"prop_{slope_deg}_{az_deg}",
                    fp,
                    x_world=8.0,
                    z_world=-4.0,
                    yaw_deg=25.0,
                    terrain=terr,
                    max_allowed_sink_mm=1.0,
                    max_allowed_float_mm=1.0,
                    max_normal_err_deg=0.2,
                )
                with self.subTest(slope=slope_deg, az=az_deg):
                    self.assertTrue(res.passed, f"Failed at slope={slope_deg}: {res.failure_reasons}")
                    self.assertLessEqual(res.max_sink_mm, 0.05)
                    self.assertLessEqual(res.max_float_mm, 0.05)
                    self.assertLessEqual(res.normal_align_err_deg, 0.05)
                    self.assertEqual(res.contact_ratio, 1.0)

    def test_curved_alpine_ridge_clip_reduction_over_95_percent(self) -> None:
        report = run_slope_sweep_and_negative_controls()
        self.assertTrue(report["all_pass"], "Full slope settling & negative-control suite did not pass")
        ct = report["curved_alpine_test"]
        self.assertGreaterEqual(ct["clip_reduction_pct"], 95.0)
        self.assertTrue(ct["settled"]["passed"])
        self.assertFalse(ct["naive"]["passed"])

    def test_wave5_glb_real_footprints_settle_cleanly(self) -> None:
        for fn, base in sorted(WAVE5_BEFORE_BASELINE.items()):
            glb_path = REPO_ROOT / base["rel_path"]
            fp = extract_glb_base_footprint(glb_path, band_m=0.005, max_points=64)
            self.assertGreater(len(fp), 3, f"{fn} extracted too few base footprint points")
            terr = AlpineTerrain(slope_deg=15.0, azimuth_deg=20.0, undulation_amp=0.0, base_height=5.0)
            res = settle_prop_6dof(
                fn,
                fp,
                x_world=0.0,
                z_world=0.0,
                yaw_deg=10.0,
                terrain=terr,
                max_allowed_sink_mm=5.0,
                max_allowed_float_mm=5.0,
                max_normal_err_deg=0.5,
            )
            with self.subTest(glb=fn):
                self.assertTrue(res.passed, f"{fn} failed slope settling: {res.failure_reasons}")

    def test_anti_tautology_negative_control_catches_floating_unsettled_and_sunk_props(self) -> None:
        """
        Mandatory anti-tautology negative control:
        Validator MUST deterministically catch and reject:
          1. A floating prop lifted +85 mm above a 25 deg slope (even with perfect tangent alignment)
          2. An unsettled naive flat prop placed on a 25 deg slope (massive uphill sink + downhill float)
          3. A sunk prop pushed -65 mm below the terrain surface
        """
        fp = rect_footprint(1.4, 1.1, grid_n=5)
        terr = AlpineTerrain(slope_deg=25.0, azimuth_deg=0.0, undulation_amp=0.0, base_height=5.0)
        settled = settle_prop_6dof("ref_settled", fp, 0.0, 0.0, 0.0, terr, max_allowed_sink_mm=2.0, max_allowed_float_mm=2.0)
        self.assertTrue(settled.passed)

        # 1. Floating prop (+85 mm)
        floating = evaluate_placement(
            "neg_floating",
            fp,
            (settled.pos_world[0], settled.pos_world[1] + 0.085, settled.pos_world[2]),
            np.asarray(settled.rot_matrix, dtype=np.float64),
            terr,
            max_allowed_sink_mm=2.0,
            max_allowed_float_mm=2.0,
            max_normal_err_deg=0.5,
        )
        self.assertFalse(floating.passed, "ANTI-TAUTOLOGY FAILURE: validator missed floating +85 mm prop!")
        self.assertGreaterEqual(floating.max_float_mm, 80.0)
        self.assertEqual(floating.contact_ratio, 0.0)
        self.assertTrue(any("floating air-gap" in r for r in floating.failure_reasons))

        # 2. Unsettled naive flat prop on 25 deg slope
        unsettled = evaluate_placement(
            "neg_unsettled",
            fp,
            (0.0, terr.sample(0.0, 0.0).height, 0.0),
            build_tangent_rotation(np.array([0.0, 1.0, 0.0]), 0.0),
            terr,
            max_allowed_sink_mm=2.0,
            max_allowed_float_mm=2.0,
            max_normal_err_deg=0.5,
        )
        self.assertFalse(unsettled.passed, "ANTI-TAUTOLOGY FAILURE: validator missed unsettled flat prop on 25 deg slope!")
        self.assertGreater(unsettled.max_sink_mm, 200.0)
        self.assertGreater(unsettled.max_float_mm, 200.0)
        self.assertGreater(unsettled.normal_align_err_deg, 24.0)

        # 3. Sunk prop (-65 mm)
        sunk = evaluate_placement(
            "neg_sunk",
            fp,
            (settled.pos_world[0], settled.pos_world[1] - 0.065, settled.pos_world[2]),
            np.asarray(settled.rot_matrix, dtype=np.float64),
            terr,
            max_allowed_sink_mm=2.0,
            max_allowed_float_mm=2.0,
            max_normal_err_deg=0.5,
        )
        self.assertFalse(sunk.passed, "ANTI-TAUTOLOGY FAILURE: validator missed sunk -65 mm prop!")
        self.assertGreaterEqual(sunk.max_sink_mm, 60.0)
        self.assertTrue(any("sunk/clipping" in r for r in sunk.failure_reasons))


class TestAuditReportIntegrity(unittest.TestCase):
    """Verify M100 audit report exists and documents English-first/Chinese-aux required tables."""

    def test_m100_audit_markdown_contains_all_required_tables(self) -> None:
        self.assertTrue(DEFAULT_AUDIT_MD.is_file(), f"Missing audit report: {DEFAULT_AUDIT_MD}")
        txt = DEFAULT_AUDIT_MD.read_text(encoding="utf-8")
        self.assertIn("Overall Audit Verdict", txt)
        self.assertIn("Wave 5A & Wave 5B Hero GLB Upgrade", txt)
        self.assertIn("KTX2 (`BC7`/`BC5`) Mipmap & Micro-PBR Texture Audit", txt)
        self.assertIn("Offline 6-DoF Alpine Slope Prop-Settling", txt)
        self.assertIn("Anti-Tautology Negative Controls", txt)
        for fn in WAVE5_BEFORE_BASELINE:
            self.assertIn(fn, txt)


class TestM107AssetPbrUpgrade(unittest.TestCase):
    """M107 Track 1 tests: 15/15 PoT signage, Wave-5 BC7/BC5 KTX2 pack, Wave 1-4 GLBs & negative controls."""

    def setUp(self) -> None:
        E_TEST_SCRATCH.mkdir(parents=True, exist_ok=True)
        self.tmp_dir = Path(tempfile.mkdtemp(prefix="m107_asset_", dir=str(E_TEST_SCRATCH)))

    def tearDown(self) -> None:
        shutil.rmtree(self.tmp_dir, ignore_errors=True)

    def test_all_fifteen_standalone_textures_are_100_percent_pot_and_anti_clay(self) -> None:
        res = validate_standalone_pot_textures(TEXTURES_DIR)
        self.assertTrue(res["valid"], f"Standalone textures failed PoT/anti-clay gate: {res['errors']}")
        self.assertEqual(res["total"], 15)
        self.assertEqual(res["pot_ready"], 15)
        self.assertEqual(res["non_pot_flagged"], 0)
        self.assertTrue(res["all_pot"])
        self.assertTrue(res["all_anti_clay"])
        for entry in res["entries"]:
            with self.subTest(tex=entry["file"]):
                self.assertTrue(is_power_of_two(entry["size"][0], entry["size"][1]))

    def test_wave5_committed_ktx2_pack_manifest_and_disk_headers_valid(self) -> None:
        self.assertTrue(WAVE5_KTX2_MANIFEST.is_file(), f"Missing manifest: {WAVE5_KTX2_MANIFEST}")
        res = validate_wave5_ktx2_pack(WAVE5_KTX2_DIR, WAVE5_KTX2_MANIFEST)
        self.assertTrue(res["valid"], f"Wave-5 KTX2 pack validation failed: {res['errors']}")
        self.assertEqual(res["schema_version"], 1)
        self.assertEqual(res["unique_ktx2_files"], 45)
        self.assertEqual(res["entries_count"], 141)
        self.assertLess(res["total_ktx2_bytes"], WAVE5_KTX2_MAX_TOTAL_BYTES)
        self.assertEqual(res["format_counts"], {"BC7_SRGB": 15, "BC7_UNORM": 15, "BC5_UNORM": 15})

    def test_all_sixteen_wave1_4_landmark_glbs_pass_hero_and_ar7_gates(self) -> None:
        results = audit_all_wave1_4_glbs()
        self.assertEqual(len(results), 16)
        for info in results:
            with self.subTest(glb=info["file"]):
                self.assertTrue(info["valid"], f"{info['file']} failed: {info['errors']}")
                self.assertGreaterEqual(info["tris"], 4000)
                self.assertGreaterEqual(info["parity"]["density_mult"], 3.0)
                self.assertGreaterEqual(info["materials"], 5)
                self.assertGreaterEqual(info["mr_textured_materials"], 5)
                self.assertGreaterEqual(info["normal_textured_materials"], 5)
                self.assertGreaterEqual(info["base_textured_materials"], 5)
                self.assertLessEqual(abs(info["y_min_m"]), 0.02)
                self.assertLessEqual(info["parity"]["max_rel_err"], 0.05)
                self.assertTrue(info["has_tangents"] and info["all_tangents_finite"])
                self.assertTrue(info["has_normals"] and info["all_normals_finite"])
                self.assertLessEqual(info["normal_unit_err_mean"], 0.01)
                self.assertLessEqual(info["normal_unit_err_max"], 0.05)

        tex_audit = _audit_wave1_4_embedded_textures()
        self.assertTrue(tex_audit["all_pass"], f"Wave 1-4 embedded textures failed: {tex_audit}")
        self.assertEqual(tex_audit["pot_pass"], tex_audit["unique_textures"])
        self.assertEqual(tex_audit["anti_clay_pass"], tex_audit["unique_textures"])
        self.assertEqual(tex_audit["normals_pass"], tex_audit["normals_total"])

    def test_negative_control_rejects_non_pot_standalone_texture(self) -> None:
        """Anti-tautology negative control: non-PoT signage PNG (240x580) MUST be rejected."""
        rng = np.random.default_rng(10701)
        arr = np.clip(120 + rng.normal(0, 26, (580, 240, 3)), 0, 255).astype(np.uint8)
        bad_dir = self.tmp_dir / "bad_tex"
        bad_dir.mkdir(parents=True, exist_ok=True)
        Image.fromarray(arr, "RGB").save(bad_dir / "fake_non_pot_sign.png")
        res = validate_standalone_pot_textures(bad_dir)
        self.assertFalse(res["valid"], "ANTI-TAUTOLOGY FAILURE: validator accepted non-PoT 240x580 texture!")
        self.assertEqual(res["non_pot_flagged"], 1)
        self.assertTrue(any("non-PoT" in e for e in res["errors"]))

    def test_negative_control_rejects_corrupted_ktx2_header_and_sha_mismatch(self) -> None:
        """Anti-tautology negative control: corrupted KTX2 magic bytes & forged manifest SHA MUST be rejected."""
        fake_root = self.tmp_dir / "fake_assets"
        fake_pack = fake_root / "pbr" / "wave5"
        fake_pack.mkdir(parents=True, exist_ok=True)

        # Case A: Corrupted KTX2 magic bytes
        corrupt_path = fake_pack / "corrupt_albedo.bc7.ktx2"
        corrupt_path.write_bytes(b"FAKE_BAD_MAGIC_HEADER_" + b"\x00" * 96)
        with self.assertRaises(ValueError):
            parse_ktx2_header(corrupt_path)

        bad_manifest = {
            "schema_version": 1,
            "asset_root_rel": "rust/assets",
            "unique_ktx2_files": 1,
            "total_ktx2_bytes": corrupt_path.stat().st_size,
            "entries": [
                {
                    "id": "fake_glb/FakeMat/albedo",
                    "source_glb": "models/fake.glb",
                    "material_name": "FakeMat",
                    "slot": "albedo",
                    "ktx2_rel_path": "pbr/wave5/corrupt_albedo.bc7.ktx2",
                    "vk_format": "BC7_SRGB",
                    "width": 512,
                    "height": 512,
                    "mip_levels": 10,
                    "sha256": "0" * 64,
                }
            ],
        }
        m_corrupt = fake_pack / "ktx2_manifest.json"
        m_corrupt.write_text(json.dumps(bad_manifest), encoding="utf-8")
        res_a = validate_wave5_ktx2_pack(fake_pack, m_corrupt, asset_root=fake_root)
        self.assertFalse(res_a["valid"], "ANTI-TAUTOLOGY FAILURE: validator accepted corrupted KTX2 magic!")
        self.assertTrue(any("corrupted KTX2 header" in e for e in res_a["errors"]))

        # Case B: Real KTX2 header on disk, but forged SHA-256 & wrong slot vk_format in manifest
        sample_ktx2 = sorted(WAVE5_KTX2_DIR.glob("*_albedo.bc7.ktx2"))[0]
        real_copy = fake_pack / sample_ktx2.name
        shutil.copy2(sample_ktx2, real_copy)
        forged_manifest = {
            "schema_version": 1,
            "asset_root_rel": "rust/assets",
            "unique_ktx2_files": 1,
            "total_ktx2_bytes": real_copy.stat().st_size,
            "entries": [
                {
                    "id": "fake_glb/FakeMat/albedo",
                    "source_glb": "models/fake.glb",
                    "material_name": "FakeMat",
                    "slot": "albedo",
                    "ktx2_rel_path": f"pbr/wave5/{sample_ktx2.name}",
                    "vk_format": "BC7_SRGB",
                    "width": 512,
                    "height": 512,
                    "mip_levels": 10,
                    "sha256": "f" * 64,
                }
            ],
        }
        m_forged = fake_pack / "forged_manifest.json"
        m_forged.write_text(json.dumps(forged_manifest), encoding="utf-8")
        res_b = validate_wave5_ktx2_pack(fake_pack, m_forged, asset_root=fake_root)
        self.assertFalse(res_b["valid"], "ANTI-TAUTOLOGY FAILURE: validator missed forged SHA-256!")
        self.assertTrue(any("sha256 mismatch" in e for e in res_b["errors"]))

    def test_m107_audit_markdown_contains_all_required_tables(self) -> None:
        self.assertTrue(M107_AUDIT_MD.is_file(), f"Missing M107 audit report: {M107_AUDIT_MD}")
        txt = M107_AUDIT_MD.read_text(encoding="utf-8")
        self.assertIn("Overall Audit Verdict", txt)
        self.assertIn("15/15", txt)
        self.assertIn("rust/assets/pbr/wave5/ktx2_manifest.json", txt)
        self.assertIn("16/16", txt)
        for fn in WAVE1_4_BEFORE_BASELINE:
            self.assertIn(fn, txt)


if __name__ == "__main__":
    unittest.main()
