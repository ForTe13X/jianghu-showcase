"""Analytic camera tests, not Blender, Pixal3D or visual-quality evidence."""
import contextlib
import io
import json
import math
import os
from pathlib import Path
import tempfile
import unittest

from tools.asset_prep.camera_plan import build_plan, corners, dot, main


class AssetCameraPlanTests(unittest.TestCase):
    def test_cardinal_camera_axes_and_projection_agree(self):
        plan = build_plan([-4, -2, 0, 7, 3, 9])
        self.assertEqual([f["view"] for f in plan["frames"]], ["front", "left", "back", "right"])
        self.assertAlmostEqual(plan["distance"], 3.119204, places=5)
        for frame in plan["frames"]:
            m = frame["transform_matrix"]
            axes = [[m[i][j] for i in range(3)] for j in range(3)]
            for i in range(3):
                for j in range(3):
                    self.assertAlmostEqual(dot(axes[i], axes[j]), float(i == j))
            self.assertEqual(axes[1], [0, 0, 1])
            self.assertAlmostEqual(dot(axes[2], [m[i][3] for i in range(3)]), plan["distance"])
            self.assertLessEqual(max(abs(v) for v in frame["projected_bounds_ndc"]), 1 / 1.1 + 1e-12)

    def test_asymmetric_bounds_share_one_scale_without_cropping(self):
        for bounds in ([-50, -2, -1, 12, 3, 1], [-1, -1, -8, 1, 1, 23],
                       [100, 200, -30, 110, 240, -20], [0, 0, 0, 1, 1, 0]):
            plan = build_plan(bounds)
            m = plan["source_to_normalized"]
            limit = 1 / 1.1
            points = [[sum(m[i][j] * (*p, 1)[j] for j in range(4)) for i in range(3)]
                      for p in corners(bounds)]
            extents = []
            for frame in plan["frames"]:
                c = frame["transform_matrix"]
                for p in points:
                    relative = [p[i] - c[i][3] for i in range(3)]
                    x, y, z = [sum(c[i][j] * relative[i] for i in range(3)) for j in range(3)]
                    self.assertLess(z, 0)
                    extents.extend([abs(x / (-z * math.tan(plan["camera_angle_x"] / 2))),
                                    abs(y / (-z * math.tan(plan["camera_angle_x"] / 2)))])
            self.assertLessEqual(max(extents), limit + 1e-12)
            self.assertAlmostEqual(max(extents), limit)

    def test_translated_bounds_keep_the_same_normalized_rig(self):
        a = build_plan([-2, -4, 0, 2, 4, 6])
        b = build_plan([8, 16, 30, 12, 24, 36])
        self.assertEqual(a["frames"], b["frames"])
        self.assertEqual(a["shared_uniform_scale"], b["shared_uniform_scale"])

    def test_invalid_or_degenerate_bounds_rejected(self):
        for bounds in ([0] * 6, [0, 0, 0, -1, 1, 1], [0, 0, 0, 1, 1],
                       [0, 0, 0, float("nan"), 1, 1], [0, 0, 0, float("inf"), 1, 1],
                       [False, 0, 0, 1, 1, 1]):
            with self.subTest(bounds=bounds), self.assertRaises(ValueError):
                build_plan(bounds)

    def test_extreme_translation_cannot_return_an_infinite_transform(self):
        with self.assertRaisesRegex(ValueError, "transform.*numeric range"):
            build_plan([1e308, 0, 0, 1e308, 1e-308, 1e-308])

    def test_cli_pins_source_and_preserves_existing_output(self):
        with tempfile.TemporaryDirectory(dir=os.environ.get("JIANGHU_ASSET_TEST_TMP")) as folder:
            source = Path(folder) / "authored.blend"
            source.write_bytes(b"synthetic source, not a Blender file")
            target = Path(folder) / "plan.json"
            args = ["--asset-id", "stone_lamp", "--source", str(source), "--bounds", "-1", "-1", "0", "1", "1", "3", "--out", str(target)]
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(main(args), 0)
            plan = json.loads(target.read_text(encoding="utf-8"))
            self.assertEqual(plan["status"], "PLANNED_NOT_RENDERED")
            self.assertEqual(plan["bounds_source"], "AUTHOR_SUPPLIED_NOT_GEOMETRY_VERIFIED")
            self.assertEqual(plan["source"]["bytes"], source.stat().st_size)
            before = target.read_bytes()
            with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
                main(args)
            self.assertEqual(error.exception.code, 2)
            self.assertEqual(target.read_bytes(), before)


if __name__ == "__main__":
    unittest.main()
