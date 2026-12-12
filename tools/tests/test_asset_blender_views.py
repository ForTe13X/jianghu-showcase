"""Input/failure gates only: no Blender, rendered pixels or visual acceptance."""
import copy
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest

from tools.asset_prep import blender_views, camera_plan


class AssetBlenderViewsTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=os.environ.get("JIANGHU_ASSET_TEST_TMP"))
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name).resolve()
        self.source = self.root / "authored.blend"
        self.source.write_bytes(b"Synthetic file: not a Blender scene")
        self.plan = camera_plan.build_plan([-2, -3, 0, 4, 3, 5])
        self.plan.update(asset_id="test_hut", source=camera_plan.pin_file(self.source),
                         producer=camera_plan.pin_file(camera_plan.__file__))
        self.path = self.root / "camera_plan.json"
        self.write_plan()

    def write_plan(self, value=None):
        self.path.write_text(json.dumps(self.plan if value is None else value), encoding="utf-8")

    def test_planner_output_is_accepted_without_importing_blender(self):
        actual, pin = blender_views.read_plan(self.path)
        self.assertEqual(actual, self.plan)
        self.assertEqual(pin, camera_plan.pin_file(self.path))
        result = subprocess.run([sys.executable, "-B", "-c", "import sys; import tools.asset_prep.blender_views; assert 'bpy' not in sys.modules"],
                                cwd=Path(__file__).resolve().parents[2], capture_output=True, timeout=20)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_forged_camera_crop_scale_projection_or_output_path_is_rejected(self):
        for change in (lambda d: d["frames"][0]["transform_matrix"][0].__setitem__(3, 100),
                       lambda d: d["frames"][0].__setitem__("file_path", "../escaped.png"),
                       lambda d: d.__setitem__("shared_uniform_scale", 0.5),
                       lambda d: d.__setitem__("projection", "ORTHOGRAPHIC"),
                       lambda d: d.__setitem__("resolution", [512, 512]),
                       lambda d: d.__setitem__("mesh_scale", True)):
            with self.subTest(change=change):
                value = copy.deepcopy(self.plan)
                change(value)
                self.write_plan(value)
                with self.assertRaisesRegex(ValueError, "canonical"):
                    blender_views.read_plan(self.path)
        self.assertEqual(sorted(p.name for p in self.root.iterdir()), ["authored.blend", "camera_plan.json"])

    def test_changed_source_is_rejected_before_any_output(self):
        self.source.write_bytes(b"Changed source")
        with self.assertRaisesRegex(ValueError, "pinned input changed"):
            blender_views.read_plan(self.path)
        self.assertFalse((self.root / "out").exists())

    def test_identical_foreign_planner_is_not_current_producer(self):
        other = self.root / "camera_plan.py"
        other.write_bytes(Path(camera_plan.__file__).read_bytes())
        self.plan["producer"] = camera_plan.pin_file(other)
        self.write_plan()
        with self.assertRaisesRegex(ValueError, "current camera planner"):
            blender_views.read_plan(self.path)

    def test_duplicate_fields_and_nonfinite_json_are_rejected(self):
        for data in ('{"source_bounds": [0,0,0,1,1,1], "source_bounds": [0,0,0,2,2,2]}',
                     '{"source_bounds": [0,0,0,NaN,1,1]}'):
            self.path.write_text(data, encoding="utf-8")
            with self.assertRaises(ValueError):
                blender_views.read_plan(self.path)

    def test_missing_extra_and_invalid_identity_fields_are_rejected(self):
        for alter in (lambda d: d.pop("source"), lambda d: d.__setitem__("extra", 1),
                      lambda d: d.__setitem__("asset_id", "../foreign")):
            value = copy.deepcopy(self.plan)
            alter(value)
            self.write_plan(value)
            with self.assertRaises(ValueError):
                blender_views.read_plan(self.path)

    def test_explicit_mesh_membership_has_no_duplicates_or_empty_names(self):
        blender_views.validate_names("Baked", ["Roof", "Walls"])
        for scene, meshes in (("", ["Roof"]), ("Baked", []), ("Baked", ["Roof", "Roof"]),
                              ("Baked", [" "]), ("Bad\nScene", ["Roof"])):
            with self.assertRaises(ValueError):
                blender_views.validate_names(scene, meshes)

    def test_output_refuses_existing_missing_parent_relative_or_traversal(self):
        existing = self.root / "existing"
        existing.mkdir()
        marker = existing / "keep.txt"
        marker.write_bytes(b"original")
        for path in (existing, Path("relative"), self.root / "missing" / "child", self.root / ".." / "escape"):
            with self.assertRaises((ValueError, OSError)):
                blender_views.fresh_output(path)
        self.assertEqual(marker.read_bytes(), b"original")
        new = self.root / "fresh"
        self.assertEqual(blender_views.fresh_output(new), new)
        self.assertFalse(new.exists())

    def test_measured_bounds_tolerance_does_not_hide_wrong_meshes(self):
        self.assertEqual(blender_views.compare_bounds([-2, -3, 0, 4, 3, 5], self.plan["source_bounds"]), 0)
        self.assertLess(blender_views.compare_bounds([-2.00001, -3, 0, 4, 3, 5], self.plan["source_bounds"]), 1e-4)
        for actual in ([-2.01, -3, 0, 4, 3, 5], [0, 0, 0, 1, 1, 1], [0, 0, 0, float("inf"), 1, 1]):
            with self.assertRaises(ValueError):
                blender_views.compare_bounds(actual, self.plan["source_bounds"])

    def test_file_pins_require_exact_regular_file_records(self):
        pin = camera_plan.pin_file(self.source)
        for altered in ({**pin, "bytes": True}, {**pin, "sha256": "0" * 64},
                        {**pin, "extra": 1}, {**pin, "path": "authored.blend"}):
            with self.assertRaises(ValueError):
                blender_views.checked_pin(altered)

    def test_non_blend_source_is_rejected(self):
        other = self.root / "other.txt"
        other.write_bytes(self.source.read_bytes())
        self.plan["source"] = camera_plan.pin_file(other)
        self.write_plan()
        with self.assertRaisesRegex(ValueError, ".blend"):
            blender_views.read_plan(self.path)

    def test_png_header_checks_dimensions_depth_and_alpha_only(self):
        png = self.root / "header.png"
        prefix = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR"
        for width, height, depth, color in ((512, 1024, 8, 6), (1024, 1024, 8, 2), (1024, 1024, 16, 6)):
            png.write_bytes(prefix + struct.pack(">IIBB", width, height, depth, color) + b"\0" * 7)
            with self.assertRaises(ValueError):
                blender_views.png_header(png)
        png.write_bytes(prefix + struct.pack(">IIBB", 1024, 1024, 8, 6) + b"\0" * 7)
        self.assertEqual(blender_views.png_header(png)["validation"], "HEADER_ONLY_NOT_COMPLETE_PIXEL_DECODE")


if __name__ == "__main__":
    unittest.main()
