#!/usr/bin/env python3
"""drift_partners.py（D-9 绑定查询工具）单测。stdlib unittest，零依赖，无需 godot。
用法：python -m unittest tools.tests.test_drift_partners   （或 python tools/tests/test_drift_partners.py）

组织方式：**每条判据一个 TestCase**（R1…R5 / W1 / 目录 pin / 收紧规则），
这样「去掉任一条判据 → 自测转红」是结构性成立的，而不是靠一条大而全的快照测试碰运气。

大部分用例跑在 `_fake_repo()` 造的合成仓库上（不依赖真仓库状态，否则每加一份测试本文件就红）。
末尾另有一组**视野回归钉**跑在真仓库上——它们钉的是本工具存在的理由本身
（D-2 漏掉的 `save_envelope.schema.json` + `core_lab/CONTRACT.md`），
那两条如果哪天不再被抓到，工具就白做了，宁可让它红。

纪律：每一条「必须抓到」的用例都配一条**同形状、只差一个条件**的反例（注释里的路径不算、
不存在的路径不算、跨 lab 目录不算）。否则这组测试只证明「有路径就报」，证不了判据选对了地方。
"""

import contextlib
import io
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import drift_partners as dp  # noqa: E402

REAL_REPO = Path(__file__).resolve().parent.parent.parent


# --------------------------------------------------------------------------------------
# 合成仓库
# --------------------------------------------------------------------------------------

FAKE_FILES = {
    # ---- 产品代码 ----
    "godot/core/thing.gd": (
        "class_name Thing\n"
        "const DEFAULT_PATH := \"res://data/things/thing.json\"\n"
        "func load_it() -> void:\n\tpass\n"
    ),
    "godot/labs/demo_lab/gadget.gd": "class_name DemoGadget\nfunc go() -> void:\n\tpass\n",
    "godot/labs/demo_lab/plain.gd": "func go() -> void:\n\tpass\n",
    "godot/labs/demo_lab/CONTRACT.md": "# CONTRACT\nTHING_VERSION = 3\n",
    "godot/labs/demo_lab/data/items/a.json": "{}\n",
    "godot/labs/demo_lab/data/items/b.json": "{}\n",
    "godot/labs/demo_lab/data/schemas/item.schema.json": "{}\n",
    "godot/data/things/thing.json": "{}\n",
    "godot/data/schemas/thing.schema.json": "{}\n",
    # ---- 测试 ----
    "godot/tests/unit/test_thing.gd": (
        "extends GutTest\n"
        "## 见 docs/notes.md 的说明。\n"
        "const SCHEMA_PATH := \"res://data/schemas/thing.schema.json\"\n"
        "const CONTRACT_PATH := \"res://labs/demo_lab/CONTRACT.md\"\n"
        "const MISSING_PATH := \"res://data/schemas/nope.schema.json\"\n"
        "# const COMMENTED_PATH := \"res://data/things/thing.json\"\n"
        "func test_schema_matches_code() -> void:\n"
        "\tassert_true(FileAccess.file_exists(SCHEMA_PATH))\n"
        "func test_contract_documents_version() -> void:\n"
        "\tassert_true(FileAccess.file_exists(CONTRACT_PATH))\n"
        "func test_inline() -> void:\n"
        "\tvar p := \"res://labs/demo_lab/data/items/a.json\"\n"
        "\tvar fmt := \"res://labs/demo_lab/data/items/%s.json\"\n"
        "\t# 注释里的 \"res://data/things/thing.json\" 不算\n"
    ),
    "godot/tests/unit/test_gadget.gd": "extends GutTest\nfunc test_x() -> void:\n\tpass\n",
    "godot/tests/unit/test_plain_extra.gd": "extends GutTest\nfunc test_x() -> void:\n\tpass\n",
    "godot/tests/unit/test_nothing_at_all.gd": "extends GutTest\nfunc test_x() -> void:\n\tpass\n",
    # ---- Python 门 ----
    "tools/check_demo.py": (
        "from pathlib import Path\n"
        "REPO = Path(__file__).resolve().parent.parent\n"
        "PROJECT_FILE = REPO / \"godot\" / \"project.godot\"\n"
        "DOC_TARGETS = [\"README.md\", \"docs/notes.md\"]\n"
        "CONTENT_SETS = [\n"
        "    (\"labs/demo_lab/data/items\", \"labs/demo_lab/data/schemas/item.schema.json\"),\n"
        "]\n"
        "SCAN_ROOTS = [\"godot/labs\", \"godot/core\"]\n"
        "BARE = \"godot\"\n"
    ),
    "tools/tests/test_check_demo.py": "pass\n",
    "godot/project.godot": "; fake\n",
    "README.md": "# fake\n",
    "docs/notes.md": "# notes\n",
}


def _fake_repo():
    root = Path(tempfile.mkdtemp(prefix="d9_fake_"))
    for rel, body in FAKE_FILES.items():
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(body, encoding="utf-8")
    return root


class FakeRepoCase(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.repo = _fake_repo()
        cls.graph = dp.build_graph(cls.repo)

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.repo, ignore_errors=True)

    def group(self, gate, label=""):
        for g in self.graph.groups:
            if g.gate == gate and g.label == label:
                return g
        self.fail(f"没有这个组：{gate} · {label!r}")

    def targets(self, gate, label=""):
        return {p.target for p in self.group(gate, label).pins}


# --------------------------------------------------------------------------------------
# R1 路径常量
# --------------------------------------------------------------------------------------


class TestR1PathConst(FakeRepoCase):
    def test_const_path_becomes_a_pin(self):
        t = self.targets("godot/tests/unit/test_thing.gd")
        self.assertIn("godot/data/schemas/thing.schema.json", t)
        self.assertIn("godot/labs/demo_lab/CONTRACT.md", t)

    def test_pin_names_the_assertion_that_will_go_red(self):
        pin = next(p for p in self.group("godot/tests/unit/test_thing.gd").pins
                   if p.target.endswith("thing.schema.json"))
        self.assertIn("const SCHEMA_PATH", pin.detail)
        self.assertIn("test_schema_matches_code", pin.detail)

    def test_nonexistent_path_is_dropped(self):
        """同形状反例：路径写错/文件不存在的常量没绑住任何**存在的**文件，不该出现。"""
        self.assertNotIn("godot/data/schemas/nope.schema.json",
                         self.targets("godot/tests/unit/test_thing.gd"))

    def test_commented_out_const_is_dropped(self):
        pins = self.group("godot/tests/unit/test_thing.gd").pins
        self.assertFalse([p for p in pins if "COMMENTED_PATH" in p.detail])


# --------------------------------------------------------------------------------------
# R2 内联路径
# --------------------------------------------------------------------------------------


class TestR2InlinePath(FakeRepoCase):
    def test_inline_literal_in_a_func_body_becomes_a_pin(self):
        pin = next(p for p in self.group("godot/tests/unit/test_thing.gd").pins
                   if p.target == "godot/labs/demo_lab/data/items/a.json")
        self.assertEqual(pin.kind, "R2")
        self.assertIn("test_inline", pin.detail)

    def test_format_string_degrades_to_its_parent_dir(self):
        t = self.targets("godot/tests/unit/test_thing.gd")
        self.assertIn("godot/labs/demo_lab/data/items", t)

    def test_literal_inside_a_comment_is_not_a_pin(self):
        """同形状反例：同一个路径串写在注释里就不算——注释不会让任何断言变红。"""
        pins = self.group("godot/tests/unit/test_thing.gd").pins
        self.assertFalse([p for p in pins if p.target == "godot/data/things/thing.json"])


# --------------------------------------------------------------------------------------
# R3 被测主体
# --------------------------------------------------------------------------------------


class TestR3Subject(unittest.TestCase):
    BY_CLASS = {"save_manager": ["godot/core/save_manager.gd"],
                "skeleton_battle_view": ["godot/labs/skeleton_lab/battle_view.gd"],
                "battle_view": ["godot/labs/combat_lab/battle_view.gd"]}
    BY_STEM = {"item_def": ["godot/labs/loot_lab/item_def.gd"],
               "law_sim": ["godot/labs/crime_law_lab/law_sim.gd"],
               "battle_view": ["godot/labs/combat_lab/battle_view.gd",
                               "godot/labs/skeleton_lab/battle_view.gd"]}

    def resolve(self, stem):
        return dp.resolve_subject(stem, self.BY_CLASS, self.BY_STEM)

    def test_class_name_match(self):
        self.assertEqual(self.resolve("test_save_manager")[0], "godot/core/save_manager.gd")

    def test_stem_match_when_class_name_is_lab_prefixed(self):
        """`item_def.gd` 的 class_name 是 `LtItemDef`，snake 后对不上——靠文件名兜住。"""
        self.assertEqual(self.resolve("test_item_def")[0], "godot/labs/loot_lab/item_def.gd")

    def test_suffix_trim_fallback(self):
        rel, why = self.resolve("test_law_sim_resolve_pursuit")
        self.assertEqual(rel, "godot/labs/crime_law_lab/law_sim.gd")
        self.assertIn("去尾缀", why)

    def test_class_name_wins_over_ambiguous_stem(self):
        """两个 `battle_view.gd` 同名；class_name 唯一 → 取 class_name 那个，不歧义。"""
        self.assertEqual(self.resolve("test_skeleton_battle_view")[0],
                         "godot/labs/skeleton_lab/battle_view.gd")
        self.assertEqual(self.resolve("test_battle_view")[0],
                         "godot/labs/combat_lab/battle_view.gd")

    def test_unresolvable_stays_empty(self):
        """同形状反例：解析不出就留空。猜一个 = 把无关文件写进别人的 owns。"""
        self.assertEqual(self.resolve("test_sanity"), (None, None))
        self.assertEqual(self.resolve("test_nothing_at_all"), (None, None))

    def test_non_test_file_has_no_subject(self):
        self.assertEqual(self.resolve("save_manager"), (None, None))


class TestR3SubjectInGraph(FakeRepoCase):
    def test_subject_edge_connects_product_file_into_the_group(self):
        """没有这一跳，从产品文件出发（D-2 的真实场景）什么都查不到。"""
        touching = self.graph.groups_touching("godot/core/thing.gd")
        gates = [g.gate for g, _r in touching]
        self.assertIn("godot/tests/unit/test_thing.gd", gates)
        via_test = next(g for g, _r in touching if g.gate == "godot/tests/unit/test_thing.gd")
        partners = {p.target for p in self.graph.members(via_test)}
        self.assertIn("godot/data/schemas/thing.schema.json", partners)
        self.assertIn("godot/labs/demo_lab/CONTRACT.md", partners)

    def test_product_file_with_no_test_has_no_group(self):
        """同形状反例：没有门管着的产品文件就是查不到——不许凭「同目录」之类的直觉硬连。"""
        self.assertEqual(self.graph.groups_touching("godot/labs/demo_lab/orphan.gd"), [])


# --------------------------------------------------------------------------------------
# R4 产品代码里的路径常量
# --------------------------------------------------------------------------------------


class TestR4ProductConst(FakeRepoCase):
    def test_product_code_const_binds_the_data_file(self):
        """`tag_registry.json` 的真实形状：测试只调 API，路径只在产品代码里。"""
        self.assertIn("godot/data/things/thing.json", self.targets("godot/core/thing.gd"))

    def test_query_from_the_data_file_finds_the_product_code(self):
        gates = [g.gate for g, _r in self.graph.groups_touching("godot/data/things/thing.json")]
        self.assertIn("godot/core/thing.gd", gates)


# --------------------------------------------------------------------------------------
# R5 Python 门
# --------------------------------------------------------------------------------------


class TestR5PythonGate(FakeRepoCase):
    def test_div_chain_resolves(self):
        """`REPO / "godot" / "project.godot"` 每一段单看都不像路径，合起来才是。"""
        self.assertIn("godot/project.godot", self.targets("tools/check_demo.py"))

    def test_gate_binds_its_own_unit_test(self):
        self.assertIn("tools/tests/test_check_demo.py", self.targets("tools/check_demo.py"))

    def test_all_resolving_list_becomes_its_own_subgroup(self):
        """判据 (a)：源码把几个路径写进同一个容器，就是作者在说「这几个是一组」。"""
        self.assertEqual(self.targets("tools/check_demo.py", "DOC_TARGETS"),
                         {"README.md", "docs/notes.md"})

    def test_pair_tuple_becomes_its_own_subgroup(self):
        self.assertEqual(self.targets("tools/check_demo.py", "CONTENT_SETS"),
                         {"godot/labs/demo_lab/data/items",
                          "godot/labs/demo_lab/data/schemas/item.schema.json"})

    def test_subgroup_keeps_the_query_out_of_the_other_pairs(self):
        """不分子组时这是一个巨组：查一个 item json 会连出全部 schema。实测过 74 个伙伴。"""
        touching = self.graph.groups_touching("godot/labs/demo_lab/data/items/a.json")
        labels = {(g.gate, g.label) for g, _r in touching}
        self.assertIn(("tools/check_demo.py", "CONTENT_SETS"), labels)
        self.assertNotIn(("tools/check_demo.py", "DOC_TARGETS"), labels)

    def test_all_dir_container_is_not_a_subgroup(self):
        """同形状反例：全是目录的容器是扫描面配置（SCAN_ROOTS），不是绑定集合。"""
        labels = {g.label for g in self.graph.groups if g.gate == "tools/check_demo.py"}
        self.assertNotIn("SCAN_ROOTS", labels)

    def test_bare_directory_name_is_not_a_path(self):
        """同形状反例：`BARE = "godot"` 是扫描根，不是伙伴。"""
        self.assertNotIn("godot", self.targets("tools/check_demo.py"))


# --------------------------------------------------------------------------------------
# 目录 pin 的保留面（判据 b）
# --------------------------------------------------------------------------------------


class TestDirPinScope(unittest.TestCase):
    def test_inside_a_lab_is_kept(self):
        self.assertTrue(dp.keep_dir_pin("godot/labs/demo_lab"))
        self.assertTrue(dp.keep_dir_pin("godot/labs/combat_lab/data/skills"))

    def test_resource_roots_are_kept(self):
        self.assertTrue(dp.keep_dir_pin("godot/data"))
        self.assertTrue(dp.keep_dir_pin("godot/assets/fonts"))

    def test_cross_lab_and_structural_roots_are_dropped(self):
        """留着它们，`godot/labs` 下每个文件都会凭空多出一组（实测把伙伴数从 21 撑到 64）。"""
        for rel in ("", ".", "godot", "godot/labs", "godot/core", "godot/tests",
                    "godot/tests/unit", "docs/adr", "reports", "godot/addons/gut"):
            with self.subTest(rel=rel):
                self.assertFalse(dp.keep_dir_pin(rel))


class TestDirPinMatching(FakeRepoCase):
    def test_file_under_a_pinned_dir_hits_that_group(self):
        gates = [g.gate for g, _r in
                 self.graph.groups_touching("godot/labs/demo_lab/data/items/b.json")]
        self.assertIn("godot/tests/unit/test_thing.gd", gates)

    def test_the_containing_dir_is_not_listed_as_a_partner(self):
        """查询文件所在的那个被钉住的目录是它的**身份**，不是「还要一起改的别人」。"""
        lines = dp.report_one(self.graph, "godot/labs/demo_lab/data/items/b.json", set(), True)
        body = "\n".join(lines)
        self.assertIn("组内角色", body)
        partner_lines = [l for l in lines if l.startswith("      ")]
        self.assertFalse([l for l in partner_lines
                          if l.split()[0] == "godot/labs/demo_lab/data/items"])


# --------------------------------------------------------------------------------------
# W1 弱线索
# --------------------------------------------------------------------------------------


class TestW1Hints(FakeRepoCase):
    def test_comment_reference_is_a_hint_not_a_binding(self):
        self.assertNotIn("docs/notes.md", self.targets("godot/tests/unit/test_thing.gd"))
        hints = self.graph.hints_touching("docs/notes.md")
        self.assertEqual([gate for gate, _p in hints], ["godot/tests/unit/test_thing.gd"])

    def test_hint_is_printed_in_its_own_labelled_section(self):
        body = "\n".join(dp.report_one(self.graph, "docs/notes.md", set(), True))
        self.assertIn("弱线索", body)
        self.assertIn("未经判定", body)


# --------------------------------------------------------------------------------------
# 输入归一 / 输出 / 退出码
# --------------------------------------------------------------------------------------


class TestNormalizeInput(unittest.TestCase):
    def test_three_spellings_agree(self):
        want = "godot/core/save_manager.gd"
        for arg in ("godot/core/save_manager.gd",
                    r"godot\core\save_manager.gd",
                    "res://core/save_manager.gd",
                    str(REAL_REPO / "godot" / "core" / "save_manager.gd")):
            with self.subTest(arg=arg):
                self.assertEqual(dp.normalize_input(arg), want)

    def test_outside_the_repo_is_rejected(self):
        self.assertIsNone(dp.normalize_input(str(Path(tempfile.gettempdir()) / "x.gd")))


class TestOutputShape(FakeRepoCase):
    def test_owns_list_marks_partners_already_in_it(self):
        owns = {"godot/core/thing.gd", "godot/data/schemas/thing.schema.json"}
        body = "\n".join(dp.report_one(self.graph, "godot/core/thing.gd", owns, True))
        schema = [l for l in body.splitlines() if "thing.schema.json" in l][0]
        contract = [l for l in body.splitlines() if "CONTRACT.md" in l][0]
        self.assertIn("✓已在清单内", schema)
        self.assertNotIn("✓已在清单内", contract)   # 这条就是要补进 owns 的

    def test_unbound_file_says_so_and_warns(self):
        body = "\n".join(dp.report_one(self.graph, "godot/labs/demo_lab/orphan.gd", set(), True))
        self.assertIn("没有任何门把别的文件绑在它身上", body)
        self.assertIn("不等于", body)               # 查不到 ≠ 可以分开改


class TestExitCodes(unittest.TestCase):
    def run_main(self, argv):
        buf, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(buf), contextlib.redirect_stderr(err):
            code = dp.main(argv)
        return code, buf.getvalue()

    def test_it_is_not_a_gate_so_it_never_exits_1(self):
        """**这条是本工具的身份声明**：门用 exit 1 表达「有问题」，查询工具不该有「有问题」这个状态。"""
        for argv in ([], ["--stats"], ["godot/core/save_manager.gd"],
                     ["godot/does/not/exist.gd"]):
            with self.subTest(argv=argv):
                self.assertEqual(self.run_main(argv)[0], 0)

    def test_bad_argument_is_exit_2_not_1(self):
        code, _ = self.run_main([str(Path(tempfile.gettempdir()) / "outside.gd")])
        self.assertEqual(code, 2)

    def test_blind_spots_are_printed_by_default(self):
        _code, out = self.run_main(["--stats"])
        self.assertIn("看不见", out)
        _code, quiet = self.run_main(["--stats", "--no-blind-spots"])
        self.assertNotIn("看不见", quiet)


# --------------------------------------------------------------------------------------
# 视野回归钉（真仓库）——钉的是本工具存在的理由本身
# --------------------------------------------------------------------------------------


class TestRealRepoRegression(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.graph = dp.build_graph(REAL_REPO)

    def partners(self, rel):
        return {m.target for g, _r in self.graph.groups_touching(rel)
                for m in dp.Graph.members(g) if m.target != rel}

    def test_d2_case_save_manager_lists_the_two_files_that_were_missed(self):
        """D-2 漏的就是这两个。它们哪天不再被抓到，这个工具就白做了。"""
        p = self.partners("godot/core/save_manager.gd")
        self.assertIn("godot/data/schemas/save_envelope.schema.json", p)
        self.assertIn("godot/labs/core_lab/CONTRACT.md", p)
        self.assertIn("godot/tests/unit/test_save_manager.gd", p)

    def test_p1_case_a_product_file_always_drags_in_its_test(self):
        """P1 漏的是测试文件（本仓库测试不与 lab 代码同目录）。"""
        for rel, test in (("godot/core/state_hash.gd", "godot/tests/unit/test_state_hash.gd"),
                          ("godot/labs/loot_lab/item_def.gd", "godot/tests/unit/test_item_def.gd")):
            with self.subTest(rel=rel):
                self.assertIn(test, self.partners(rel))

    def test_any_lab_schema_lists_its_test(self):
        """验收要求：任一 `godot/labs/*/data/schemas/*.json` → 必须列出对应的 test_*.gd。"""
        schemas = sorted((REAL_REPO / "godot" / "labs").glob("*/data/schemas/*.json"))
        self.assertGreaterEqual(len(schemas), 8, "schema 一份都没找到，扫描面写错了")
        # **实测发现的真实缺口**（不是工具 bug）：validation_case 是全仓唯一一份没有
        # `test_*.gd` drift 门的 lab schema——只有 `sim_analysis.gd` 的 VALIDATION_DIR
        # 与 check_content 的 CONTENT_SETS 碰它。记成已知例外而不是放宽断言：
        # 哪天有人给它补了测试，这条照样绿；哪天**别的** schema 掉出去，它会红。
        KNOWN_NO_GUT_GATE = {"godot/labs/combat_lab/data/schemas/validation_case.schema.json"}
        no_test = set()
        for s in schemas:
            rel = s.relative_to(REAL_REPO).as_posix()
            if not any(p.startswith("godot/tests/unit/test_") for p in self.partners(rel)):
                no_test.add(rel)
        self.assertEqual(no_test - KNOWN_NO_GUT_GATE, set(), "这些 schema 查不到自己的测试")

    def test_readme_and_the_other_live_docs_are_one_group(self):
        """D-22 的病灶：门数写在六份活文档里，它们是一个必须同时改的集合。"""
        p = self.partners("README.md")
        self.assertIn("CLAUDE.md", p)
        self.assertIn("docs/EXEC_PLAN.md", p)
        self.assertIn("tools/check_docs.py", p)

    def test_no_pin_points_at_a_missing_path(self):
        """判据的地基：所有 pin 都必须是真实存在的路径，否则输出是幻觉。"""
        bad = [(g.gate, p.target) for g in self.graph.groups for p in g.pins
               if not (REAL_REPO / p.target).exists()]
        self.assertEqual(bad, [])


if __name__ == "__main__":
    unittest.main()
