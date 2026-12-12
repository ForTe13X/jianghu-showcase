#!/usr/bin/env python3
"""check_status_freshness.py（STATUS 新鲜度门）单测。stdlib unittest，零依赖、不需要 godot。
用法：python -m unittest tools.tests.test_check_status_freshness

每个用例在临时目录里现建一个**真 git 仓库**（本门的全部判据都是 git 查询，mock 掉 git
就等于没测）。覆盖：
  · STATUS 与代码同提交 → 落后 0、exit 0
  · STATUS 落后 N 提交 → exit 1 且报告点名该 lab 与落后数
  · 纯文档提交（只改 CONTRACT/STATUS 自己）**不算**代码变了（刻意漏报的那一条）
  · --exclude 豁免（在途 lab）
  · --threshold 边界（恰好等于阈值放行、超一条转红）
  · core_lab 的 godot/core/ 特例映射
  · `_TEMPLATE` 脚手架不算 lab；无 STATUS.md 的目录不算 lab
  · STATUS.md 从未提交 → NEVER 且无条件失败
"""

import io
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import check_status_freshness as csf  # noqa: E402


def _run(repo: Path, *args):
    subprocess.run(
        ["git"] + list(args),
        cwd=str(repo),
        check=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )


class RepoFixture:
    """临时 git 仓库：write() 落文件、commit() 提交。"""

    def __init__(self, root: Path):
        self.root = root
        _run(root, "init", "-q", "-b", "main")
        _run(root, "config", "user.email", "t@example.com")
        _run(root, "config", "user.name", "t")
        _run(root, "config", "commit.gpgsign", "false")

    def write(self, rel: str, text: str = "x\n"):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")
        return p

    def commit(self, subject: str):
        _run(self.root, "add", "-A")
        _run(self.root, "commit", "-q", "-m", subject)

    def lab_file(self, lab: str, rel: str, text: str = "x\n"):
        return self.write("godot/labs/%s/%s" % (lab, rel), text)


class FreshnessTestCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.repo = Path(self._tmp.name).resolve()
        self.fx = RepoFixture(self.repo)

    def tearDown(self):
        self._tmp.cleanup()

    # ---- helpers ----

    def check(self, threshold=csf.DEFAULT_THRESHOLD, exclude=()):
        return csf.check(self.repo, threshold, exclude)

    def row(self, rows, lab):
        for r in rows:
            if r["lab"] == lab:
                return r
        self.fail("报告里没有 lab %r（有的是 %r）" % (lab, [r["lab"] for r in rows]))

    def cli(self, *args):
        buf = io.StringIO()
        with redirect_stdout(buf):
            code = csf.main(["--repo", str(self.repo)] + list(args))
        return code, buf.getvalue()


# ---------- 1) 基线：STATUS 与代码同提交 ----------

class TestInSync(FreshnessTestCase):
    def test_status_committed_with_code_is_zero_behind(self):
        self.fx.lab_file("alpha_lab", "STATUS.md", "# alpha STATUS\n")
        self.fx.lab_file("alpha_lab", "alpha.gd", "extends Node\n")
        self.fx.commit("[alpha] 初始交付 + STATUS")

        rows, code = self.check()
        self.assertEqual(code, 0)
        r = self.row(rows, "alpha_lab")
        self.assertEqual(len(r["behind"]), 0)
        self.assertFalse(r["failed"])

    def test_zero_behind_passes_even_at_threshold_zero(self):
        """收工态应能过 ROADMAP §F 原文字面的零容忍。"""
        self.fx.lab_file("alpha_lab", "STATUS.md")
        self.fx.lab_file("alpha_lab", "alpha.gd")
        self.fx.commit("[alpha] 交付")
        rows, code = self.check(threshold=0)
        self.assertEqual(code, 0)
        self.assertEqual(len(self.row(rows, "alpha_lab")["behind"]), 0)

    def test_status_updated_after_code_resets_to_zero(self):
        """先码后档（同 session 内两个提交）也算收尾了。"""
        self.fx.lab_file("alpha_lab", "STATUS.md")
        self.fx.lab_file("alpha_lab", "alpha.gd")
        self.fx.commit("[alpha] 初始")
        self.fx.lab_file("alpha_lab", "alpha.gd", "extends Node2D\n")
        self.fx.commit("[alpha] 改代码")
        self.fx.lab_file("alpha_lab", "STATUS.md", "# 更新过\n")
        self.fx.commit("[alpha] 收尾更新 STATUS")

        rows, code = self.check()
        self.assertEqual(code, 0)
        self.assertEqual(len(self.row(rows, "alpha_lab")["behind"]), 0)


# ---------- 2) 落后 N 提交 → exit 1 且点名 ----------

class TestStale(FreshnessTestCase):
    def _make_stale(self, n: int, lab: str = "alpha_lab"):
        self.fx.lab_file(lab, "STATUS.md")
        self.fx.lab_file(lab, "alpha.gd")
        self.fx.commit("[%s] 初始交付 + STATUS" % lab)
        for i in range(n):
            self.fx.lab_file(lab, "alpha.gd", "extends Node  # %d\n" % i)
            self.fx.commit("[%s] 未记账交付 #%d" % (lab, i + 1))

    def test_three_behind_fails_at_default_threshold(self):
        self._make_stale(3)
        rows, code = self.check()
        self.assertEqual(code, 1)
        r = self.row(rows, "alpha_lab")
        self.assertEqual(len(r["behind"]), 3)
        self.assertTrue(r["failed"])

    def test_report_names_the_lab_and_the_lag(self):
        self._make_stale(3)
        code, out = self.cli()
        self.assertEqual(code, 1)
        self.assertIn("alpha_lab", out)
        self.assertIn("落后 3 个代码提交", out)
        self.assertIn("1 个超标", out)
        # 超标的 lab 逐条列出未记账提交，便于直接照着补记
        self.assertIn("未记账交付 #3", out)

    def test_six_behind_lists_every_unaccounted_commit(self):
        self._make_stale(6)
        code, out = self.cli()
        self.assertEqual(code, 1)
        for i in range(1, 7):
            self.assertIn("未记账交付 #%d" % i, out)

    def test_threshold_boundary(self):
        """恰好等于阈值 → 放行；超一条 → 转红（阈值语义是「容忍 ≤N」）。"""
        self._make_stale(2)
        _, code = self.check(threshold=2)
        self.assertEqual(code, 0)
        _, code = self.check(threshold=1)
        self.assertEqual(code, 1)

    def test_only_the_stale_lab_is_named(self):
        self._make_stale(3, "alpha_lab")
        self.fx.lab_file("beta_lab", "STATUS.md")
        self.fx.lab_file("beta_lab", "beta.gd")
        self.fx.commit("[beta] 交付 + STATUS")
        rows, code = self.check()
        self.assertEqual(code, 1)
        self.assertTrue(self.row(rows, "alpha_lab")["failed"])
        self.assertFalse(self.row(rows, "beta_lab")["failed"])


# ---------- 3) 刻意漏报：纯文档提交不算「代码变了」 ----------

class TestDocOnlyCommitsDoNotCount(FreshnessTestCase):
    def setUp(self):
        super().setUp()
        self.fx.lab_file("alpha_lab", "STATUS.md")
        self.fx.lab_file("alpha_lab", "alpha.gd")
        self.fx.commit("[alpha] 初始交付 + STATUS")

    def test_contract_only_commit_does_not_count(self):
        for i in range(5):
            self.fx.lab_file("alpha_lab", "CONTRACT.md", "# 契约 rev %d\n" % i)
            self.fx.commit("[alpha] 纯文档：改 CONTRACT #%d" % i)
        rows, code = self.check(threshold=0)
        self.assertEqual(code, 0, "只改 .md 不该推高落后数（宁可漏报不要误报）")
        self.assertEqual(len(self.row(rows, "alpha_lab")["behind"]), 0)

    def test_mixed_commit_counts(self):
        """同一提交里既有 .md 也有 .gd → 算代码变了（不是纯文档提交）。"""
        self.fx.lab_file("alpha_lab", "CONTRACT.md", "# rev\n")
        self.fx.lab_file("alpha_lab", "alpha.gd", "extends Node2D\n")
        self.fx.commit("[alpha] 代码 + 契约")
        rows, _ = self.check()
        self.assertEqual(len(self.row(rows, "alpha_lab")["behind"]), 1)

    def test_data_json_counts_as_code(self):
        """跨 lab 顺带往 data/ 写内容文件也是交付（实测 S3 写 jingang_trial.json 的形状）。"""
        self.fx.lab_file("alpha_lab", "data/encounter_triggers/boss.json", "{}\n")
        self.fx.commit("[beta] 顺带往 alpha 的 data 写了一个触发器")
        rows, _ = self.check()
        self.assertEqual(len(self.row(rows, "alpha_lab")["behind"]), 1)

    def test_is_code_change_unit(self):
        self.assertFalse(csf.is_code_change(["godot/labs/a/STATUS.md", "godot/labs/a/CONTRACT.md"]))
        self.assertTrue(csf.is_code_change(["godot/labs/a/STATUS.md", "godot/labs/a/x.gd"]))
        self.assertTrue(csf.is_code_change(["godot/labs/a/data/x.json"]))
        self.assertFalse(csf.is_code_change([]))


# ---------- 4) --exclude 豁免在途 lab ----------

class TestExclude(FreshnessTestCase):
    def setUp(self):
        super().setUp()
        self.fx.lab_file("alpha_lab", "STATUS.md")
        self.fx.lab_file("alpha_lab", "alpha.gd")
        self.fx.commit("[alpha] 初始")
        for i in range(4):
            self.fx.lab_file("alpha_lab", "alpha.gd", "# %d\n" % i)
            self.fx.commit("[alpha] 在途 #%d" % (i + 1))

    def test_excluded_lab_does_not_fail_the_gate(self):
        rows, code = self.check(exclude=["alpha_lab"])
        self.assertEqual(code, 0)
        r = self.row(rows, "alpha_lab")
        self.assertTrue(r["excluded"])
        self.assertFalse(r["failed"])

    def test_excluded_lab_still_reported(self):
        """豁免只关掉失败面，报告面照常——不然「在途」会变成永久隐身。"""
        code, out = self.cli("--exclude", "alpha_lab")
        self.assertEqual(code, 0)
        self.assertIn("EXEMPT", out)
        self.assertIn("落后 4 个代码提交", out)

    def test_unknown_exclude_name_is_harmless(self):
        rows, code = self.check(exclude=["no_such_lab"])
        self.assertEqual(code, 1)
        self.assertTrue(self.row(rows, "alpha_lab")["failed"])


# ---------- 5) core_lab 的 godot/core/ 特例映射 ----------

class TestCoreLabMapping(FreshnessTestCase):
    def test_core_dir_change_counts_toward_core_lab(self):
        self.fx.lab_file("core_lab", "STATUS.md")
        self.fx.write("godot/core/save_manager.gd", "extends RefCounted\n")
        self.fx.commit("[core] 初始 + STATUS")
        for i in range(3):
            self.fx.write("godot/core/save_manager.gd", "# bump %d\n" % i)
            self.fx.commit("[core] 改 core #%d" % (i + 1))

        rows, code = self.check()
        self.assertEqual(code, 1)
        self.assertEqual(len(self.row(rows, "core_lab")["behind"]), 3)

    def test_mapping_is_declared_not_inferred(self):
        self.assertIn("godot/core", csf.LAB_EXTRA_CODE_PATHS["core_lab"])
        self.assertIn("godot/core", csf.code_paths("core_lab"))
        self.assertNotIn("godot/core", csf.code_paths("combat_lab"))


# ---------- 6) 谁算一个 lab ----------

class TestDiscovery(FreshnessTestCase):
    def test_template_scaffold_and_statusless_dirs_are_not_labs(self):
        self.fx.write("godot/labs/_TEMPLATE/STATUS.md")
        self.fx.write("godot/labs/no_status_lab/x.gd")
        self.fx.lab_file("alpha_lab", "STATUS.md")
        self.fx.commit("初始")
        labs = csf.discover_labs(self.repo)
        self.assertEqual(labs, ["alpha_lab"])

    def test_shared_test_dir_is_not_attributed_to_any_lab(self):
        """godot/tests/ 不为单个 lab 所有（同 check_lab_boundary 的扫描范围定案）。"""
        self.fx.lab_file("alpha_lab", "STATUS.md")
        self.fx.lab_file("alpha_lab", "alpha.gd")
        self.fx.commit("[alpha] 初始 + STATUS")
        for i in range(5):
            self.fx.write("godot/tests/unit/test_alpha.gd", "# %d\n" % i)
            self.fx.write("tools/check_x.py", "# %d\n" % i)
            self.fx.commit("[tools] 只动共享测试与工具 #%d" % (i + 1))
        rows, code = self.check(threshold=0)
        self.assertEqual(code, 0)
        self.assertEqual(len(self.row(rows, "alpha_lab")["behind"]), 0)

    def test_empty_repo_reports_nothing_and_passes(self):
        self.fx.write("README.md")
        self.fx.commit("空仓库")
        code, out = self.cli()
        self.assertEqual(code, 0)
        self.assertIn("未发现任何带 STATUS.md 的 lab", out)


# ---------- 7) STATUS.md 从未被提交 ----------

class TestNeverCommitted(FreshnessTestCase):
    def test_uncommitted_status_is_never_and_fails(self):
        self.fx.lab_file("alpha_lab", "alpha.gd")
        self.fx.commit("[alpha] 只有代码")
        # STATUS.md 落盘但不提交（工作区可见、交接面不存在）
        self.fx.lab_file("alpha_lab", "STATUS.md")

        rows, code = self.check(threshold=99)
        self.assertEqual(code, 1, "阈值再大也拦不住「交接面从未存在」")
        r = self.row(rows, "alpha_lab")
        self.assertTrue(r["never"])
        self.assertEqual(r["status_sha"], "")

    def test_never_shows_in_report(self):
        self.fx.lab_file("alpha_lab", "alpha.gd")
        self.fx.commit("[alpha] 只有代码")
        self.fx.lab_file("alpha_lab", "STATUS.md")
        code, out = self.cli()
        self.assertEqual(code, 1)
        self.assertIn("NEVER", out)


# ---------- 8) 工作区未提交的改动不计（只看已提交历史） ----------

class TestWorkingTreeIgnored(FreshnessTestCase):
    def test_uncommitted_code_change_does_not_count(self):
        self.fx.lab_file("alpha_lab", "STATUS.md")
        self.fx.lab_file("alpha_lab", "alpha.gd")
        self.fx.commit("[alpha] 初始 + STATUS")
        self.fx.lab_file("alpha_lab", "alpha.gd", "# 改了但没提交\n")
        rows, code = self.check(threshold=0)
        self.assertEqual(code, 0, "未提交的改动还没进交接面，此刻要求它进 STATUS 属误报")
        self.assertEqual(len(self.row(rows, "alpha_lab")["behind"]), 0)


# ---------- 9) CLI 契约 ----------

class TestCli(FreshnessTestCase):
    def test_list_commits_lists_even_for_healthy_labs(self):
        self.fx.lab_file("alpha_lab", "STATUS.md")
        self.fx.lab_file("alpha_lab", "alpha.gd")
        self.fx.commit("[alpha] 初始 + STATUS")
        self.fx.lab_file("alpha_lab", "alpha.gd", "# 一条\n")
        self.fx.commit("[alpha] 在阈值内但仍未记账")
        code, out = self.cli("--list-commits")
        self.assertEqual(code, 0)
        self.assertIn("在阈值内但仍未记账", out)

    def test_help_explains_threshold_and_distance(self):
        """--help 必须说清阈值与「怎么算距离」（任务书硬要求）。"""
        buf = io.StringIO()
        with redirect_stdout(buf):
            with self.assertRaises(SystemExit):
                csf.main(["--help"])
        out = buf.getvalue()
        self.assertIn("怎么算距离", out)
        self.assertIn("阈值", out)
        self.assertIn("宁可漏报不要误报", out)
        self.assertIn("--exclude", out)

    def test_bad_repo_returns_two_not_one(self):
        """非 git 仓库 → 报错码 2（与「有 lab 落后」的 1 区分开，免得 CI 误读）。"""
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / "godot" / "labs" / "alpha_lab").mkdir(parents=True)
            (root / "godot" / "labs" / "alpha_lab" / "STATUS.md").write_text("x", encoding="utf-8")
            buf = io.StringIO()
            with redirect_stdout(buf):
                code = csf.main(["--repo", str(root)])
            self.assertEqual(code, 2)


# ---------- 10) 对真实仓库的集成检查 ----------

class TestRealRepo(unittest.TestCase):
    def test_real_repo_discovers_the_six_labs(self):
        labs = csf.discover_labs(csf.REPO)
        for expected in ("combat_lab", "core_lab", "crime_law_lab", "loot_lab",
                         "skeleton_lab", "world_tile_lab"):
            self.assertIn(expected, labs)
        self.assertNotIn("_TEMPLATE", labs)

    def test_real_repo_runs_without_git_error(self):
        rows, code = csf.check(csf.REPO, threshold=99)
        self.assertEqual(code, 0, "阈值 99 下不该有 lab 超标（除非某 lab 的 STATUS 从未提交）")
        self.assertTrue(all(isinstance(r["behind"], list) for r in rows))


if __name__ == "__main__":
    unittest.main()
