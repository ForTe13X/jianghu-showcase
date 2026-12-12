#!/usr/bin/env python3
"""check_lab_boundary.py（硬约束 #5 的门）单测。stdlib unittest，零依赖。
用法：python -m unittest tools.tests.test_check_lab_boundary

覆盖：strip_text 复用双胞胎行为（注释/字符串剥离）、lab_id_of/is_prototype_path 路径判定、
violations_in 四类判据（同 lab 放行 / core 放行 / 白名单放行 / prototype 恒拒 / 未登记默认拒绝）、
以及对真实仓库的集成检查（已知类归属 + 全量 0 违规回归锁）。"""

import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import check_lab_boundary as clb  # noqa: E402


class TestStripText(unittest.TestCase):
    def test_strips_line_comment(self):
        out = clb.strip_text("var x = 1 # ActionExecutor mentioned here\n")
        self.assertNotIn("ActionExecutor", out)
        self.assertIn("var x = 1", out)

    def test_strips_string_literal(self):
        out = clb.strip_text('var s = "BattleSim lives here"\n')
        self.assertNotIn("BattleSim", out)

    def test_preserves_line_count(self):
        text = "a\nb # BattleSim\nc\n"
        self.assertEqual(len(clb.strip_text(text).split("\n")), len(text.split("\n")))


class TestLabIdOf(unittest.TestCase):
    def test_core_file(self):
        self.assertEqual(clb.lab_id_of(clb.CORE_ROOT / "foo.gd"), "core")

    def test_lab_file(self):
        self.assertEqual(clb.lab_id_of(clb.LABS_ROOT / "combat_lab" / "x.gd"), "combat_lab")

    def test_nested_lab_file(self):
        self.assertEqual(clb.lab_id_of(clb.LABS_ROOT / "combat_lab" / "sim" / "y.gd"), "combat_lab")

    def test_template_scaffold_excluded(self):
        self.assertIsNone(clb.lab_id_of(clb.LABS_ROOT / "_TEMPLATE" / "x.gd"))

    def test_outside_managed_subtree(self):
        self.assertIsNone(clb.lab_id_of(clb.GODOT_PROJ / "tests" / "unit" / "x.gd"))


class TestIsPrototypePath(unittest.TestCase):
    def test_prototype_dir_flagged(self):
        f = clb.LABS_ROOT / "combat_lab" / "prototype" / "x.gd"
        self.assertTrue(clb.is_prototype_path(f, "combat_lab"))

    def test_non_prototype_not_flagged(self):
        f = clb.LABS_ROOT / "combat_lab" / "x.gd"
        self.assertFalse(clb.is_prototype_path(f, "combat_lab"))

    def test_core_never_prototype(self):
        f = clb.CORE_ROOT / "x.gd"
        self.assertFalse(clb.is_prototype_path(f, "core"))


class TestViolationsIn(unittest.TestCase):
    """构造合成 owner/proto/pattern，绕开真实仓库扫描，只测判据逻辑本身。"""

    def setUp(self):
        self.owner = {
            "AllowedThing": "lab_b", "ForbiddenThing": "lab_b",
            "ProtoThing": "lab_b", "SameLabThing": "lab_a", "CoreThing": "core",
        }
        self.proto = {
            "AllowedThing": False, "ForbiddenThing": False,
            "ProtoThing": True, "SameLabThing": False, "CoreThing": False,
        }
        clb.WHITELIST["lab_a"] = {"lab_b": {"AllowedThing"}}
        names = sorted(self.owner, key=len, reverse=True)
        self.pattern = re.compile(r"\b(" + "|".join(re.escape(n) for n in names) + r")\b")

    def tearDown(self):
        clb.WHITELIST.pop("lab_a", None)

    def _hits(self, code: str) -> list[tuple[int, str, str]]:
        with tempfile.NamedTemporaryFile("w", suffix=".gd", delete=False, encoding="utf-8") as fh:
            fh.write(code)
            path = Path(fh.name)
        try:
            return clb.violations_in(path, "lab_a", self.owner, self.proto, self.pattern)
        finally:
            path.unlink()

    def test_whitelisted_cross_lab_ref_passes(self):
        self.assertEqual(self._hits("var x = AllowedThing.new()\n"), [])

    def test_non_whitelisted_cross_lab_ref_fails(self):
        hits = self._hits("var x = ForbiddenThing.new()\n")
        self.assertEqual(len(hits), 1)
        self.assertEqual(hits[0][1], "ForbiddenThing")

    def test_prototype_ref_always_fails_even_if_whitelisted(self):
        clb.WHITELIST["lab_a"]["lab_b"].add("ProtoThing")
        hits = self._hits("var x = ProtoThing.new()\n")
        self.assertEqual(len(hits), 1)
        self.assertIn("prototype", hits[0][2])

    def test_same_lab_ref_passes(self):
        self.assertEqual(self._hits("var x = SameLabThing.new()\n"), [])

    def test_core_ref_always_passes(self):
        self.assertEqual(self._hits("var x = CoreThing.new()\n"), [])

    def test_lab_with_no_whitelist_entry_denies_all(self):
        clb.WHITELIST.pop("lab_a", None)  # 未声明任何条目
        hits = self._hits("var x = AllowedThing.new()\n")
        self.assertEqual(len(hits), 1)

    def test_commented_mention_does_not_trigger(self):
        self.assertEqual(self._hits("# ForbiddenThing mentioned only in prose\n"), [])


class TestRealRepoIntegration(unittest.TestCase):
    """对真实仓库的轻量集成检查：已知类归属 + 全量 0 违规回归锁。"""

    @classmethod
    def setUpClass(cls):
        cls.owner, cls.proto = clb.build_class_registry()

    def test_known_class_ownership(self):
        self.assertEqual(self.owner.get("BattleSim"), "combat_lab")
        self.assertEqual(self.owner.get("SaveManager"), "core")
        self.assertEqual(self.owner.get("WorldGrid"), "world_tile_lab")
        self.assertEqual(self.owner.get("SkeletonMain"), "skeleton_lab")

    def test_skeleton_combat_projection_boundary_is_narrow(self):
        allowed = clb.WHITELIST["skeleton_lab"]["combat_lab"]
        self.assertIn("CbtBuildPreview", allowed)
        self.assertIn("CbtDefeatAnalysis", allowed)
        self.assertNotIn("LoadoutDef", allowed)

    def test_ledger_geometry_uses_only_public_rt_grid_query_boundary(self):
        allowed = clb.WHITELIST["skeleton_lab"]["combat_rt_lab"]
        self.assertIn("RtGridRules", allowed)
        loot_allowed = clb.WHITELIST["skeleton_lab"]["loot_lab"]
        self.assertIn("LtRichBuildCatalogV2", loot_allowed)
        self.assertIn("LtInventoryStudyV2", loot_allowed)
        self.assertIn("RtBattleSession", allowed)
        self.assertNotIn("RtBattleStep", allowed)
        self.assertNotIn("RtBattleFactory", allowed)

    def test_no_class_currently_flagged_as_prototype(self):
        # 本仓库当前没有任何 lab 落地 prototype/ 目录（见 BACKLOG check_lab_boundary 条目）。
        self.assertFalse(any(self.proto.values()))

    def test_full_repo_scan_zero_violations(self):
        non_core = [c for c, o in self.owner.items() if o != "core"]
        pattern = re.compile(r"\b(" + "|".join(
            re.escape(c) for c in sorted(non_core, key=len, reverse=True)) + r")\b")
        total = 0
        for lab, root in clb._scan_units():
            for f in clb._discover_gd(root):
                total += len(clb.violations_in(f, lab, self.owner, self.proto, pattern))
        self.assertEqual(total, 0)


if __name__ == "__main__":
    unittest.main()
