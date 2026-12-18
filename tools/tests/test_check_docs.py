#!/usr/bin/env python3
"""check_docs.py（P4 文档数字门）单测。stdlib unittest，零依赖，无需 godot。
用法：python -m unittest tools.tests.test_check_docs   （或 python tools/tests/test_check_docs.py）

覆盖三类：
  1. 抓得住   —— 数字对不上 → 有 Finding、点名**行号**、`main()` exit 1 且 stdout 里带 `文件:行号`。
                 含 D-20 补的盲区：**名词在前、数字在后**（`| 聚合报告 | 28 份 | … |` 这类标签行）
                 与英文措辞（`N aggregated reports` / `N automated gates`）；
                 以及 D-22 补的**集合覆盖**（`gate_roster`）——声称了门数却没点名全部
                 `tools/check_*.py` → 红，且红字点名缺的是哪一道。
  2. 放得过   —— 下界写法（1600+ / 1700 多条 / 以上）、commit 锚点、`<!-- check_docs: ignore -->`、
                 语境化子集（一道门 / 第二道门 / 内含三道门 / 三个 Python 门 / the three gates）、正确的数字。
  3. 不误伤   —— 版本号、日期、分辨率、矩阵坐标、行号引用等一律不匹配（EXEC_PLAN P4「宁可漏报不要误报」）。
外加：实测函数（count_gut_tests 等）与真实仓库对拍——用一份独立实现（逐行 strip 前缀判定）交叉验证计数口径；
以及一条**视野回归钉**：拿故意错的 facts 去扫真 README，确认那两行真实腐烂过的表格行确实落在门的视野里
（「门跑绿了」不等于「它看见了该看的」）。

纪律：每一条「必须转红」的用例都配一条**同措辞、只有数字对了**的绿用例。否则这组测试只证明
「有数字就红」，证不了判据选对了地方。
"""

import io
import contextlib
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import check_docs as cd  # noqa: E402

REPO = Path(__file__).resolve().parent.parent.parent

# 固定的假实测值——单测不依赖真实仓库的读数（否则每加一条测试本文件就红）。
FACTS = {
    "test_total": 1714,
    "test_files": 57,
    "refcounted_files": 34,
    "gate_python": 6,
    "gate_total": 8,
    "adr": 6,
    "reports": 20,
}


def scan(text, facts=None):
    return cd.scan_text(text, "FAKE.md", facts or FACTS)


class TestTestCountRule(unittest.TestCase):
    def test_wrong_count_fails_and_names_the_line(self):
        text = "第一行\n第二行\n| 单元测试 | **1629 条 GUT 全绿** |\n第四行\n"
        found = scan(text)
        self.assertEqual(len(found), 1, found)
        self.assertEqual(found[0].line, 3)
        self.assertEqual(found[0].fact, "test_total")
        self.assertEqual((found[0].claimed, found[0].actual), (1629, 1714))

    def test_correct_count_passes(self):
        self.assertEqual(scan("**1714 条 GUT 全绿**"), [])

    def test_all_phrasings_are_caught(self):
        for line in [
            "1629 条 GUT 全绿",
            "GUT 1629 条",
            "**1629 GUT 全绿**",
            "1629 GUT tests, all green",
            "测试基线 **1629 GUT**",
            "GUT 全绿（当前基线 1629）",
            "README 含：`1622` 测试数与门数",
        ]:
            with self.subTest(line=line):
                found = scan(line)
                self.assertTrue(found, f"漏抓：{line}")
                self.assertEqual(found[0].fact, "test_total")

    def test_lower_bound_is_allowed(self):
        for line in ["1600+ 条 GUT 全绿", "1700 多条 GUT", "1600 余条 GUT",
                     "**1600+ GUT tests, all green**", "1600 以上条 GUT"]:
            with self.subTest(line=line):
                self.assertEqual(scan(line), [], f"下界写法被误伤：{line}")

    def test_lower_bound_that_no_longer_holds_still_fails(self):
        """下界不是免死金牌：实测跌破下界仍要红，否则「1800+」这种错的下界会被放过。"""
        found = scan("1800+ 条 GUT 全绿")
        self.assertEqual(len(found), 1)
        self.assertTrue(found[0].lower_bound)
        self.assertIn("下界", cd.format_finding(found[0]))

    def test_commit_anchor_exempts_the_line(self):
        for line in [
            "| P1 | ✅ 完成 | `0de7365`（GUT 1622→1629） |",
            "GUT 基线（截至 dc5e7db 为 1639 条 GUT）",
            "截至 `f35eabf` 为 1629 条 GUT",
        ]:
            with self.subTest(line=line):
                self.assertEqual(scan(line), [], f"commit 锚点未放行：{line}")

    def test_hashlike_word_without_digits_is_not_an_anchor(self):
        """纯字母的十六进制词（deadbeef / accedeed）不算 commit 锚点，否则会变成万能豁免。"""
        self.assertFalse(cd.has_commit_anchor("deadbeef 条"))
        self.assertTrue(cd.has_commit_anchor("`0de7365`"))
        self.assertTrue(scan("deadbeef：1629 条 GUT"))

    def test_ignore_marker_same_line_and_previous_line(self):
        self.assertEqual(scan("引用历史错数「1629 条 GUT」 <!-- check_docs: ignore -->"), [])
        self.assertEqual(scan("<!-- check_docs: ignore -->\n引用历史错数「1629 条 GUT」"), [])
        # 只豁免紧邻上一行，不会顺延到第三行
        self.assertTrue(scan("<!-- check_docs: ignore -->\n无关行\n「1629 条 GUT」"))


class TestGateCountRule(unittest.TestCase):
    def test_wrong_gate_count_fails(self):
        found = scan("## 七道门")
        self.assertEqual(len(found), 1)
        self.assertEqual((found[0].fact, found[0].claimed, found[0].actual), ("gate_total", 7, 8))

    def test_correct_gate_count_passes(self):
        self.assertEqual(scan("## 八道门"), [])
        self.assertEqual(scan("八道自动门守着"), [])

    def test_bold_count_on_gate_table_row(self):
        zh = "| 自动门 | **七道**（五道 Python + `--import` + GUT） | [tools/](tools/) |"
        facts = {**FACTS}
        found = {f.fact: f.claimed for f in scan(zh, facts)}
        self.assertEqual(found, {"gate_total": 7, "gate_python": 5})
        en = "| Automated gates | **Seven** (five Python + `--import` + GUT) | [tools/](tools/) |"
        found_en = {f.fact: f.claimed for f in scan(en, facts)}
        self.assertEqual(found_en, {"gate_total": 7, "gate_python": 5})
        # 改对后两条都放行
        self.assertEqual(scan("| 自动门 | **八道**（六道 Python + `--import` + GUT） |"), [])
        self.assertEqual(scan("| Automated gates | **Eight** (six Python + `--import` + GUT) |"), [])

    def test_bold_number_outside_gate_row_is_ignored(self):
        """粗体计数只在门表行生效，否则 `**18 份自带机器判定**` 之类会被误判成门数。"""
        self.assertEqual(scan("| 聚合报告 | 20 份，其中 **18 份自带机器判定** |"), [])

    def test_contextual_subsets_are_not_gate_totals(self):
        for line in [
            "**一道门都不会自动跑**",                                     # 量词习语
            "把「引用可查」变成一道门。",                                  # 量词习语
            "唯一那道 PostToolUse hook（内含三道门）只认 `.gd`",           # hook 内部的三道
            "一个 hook 内部顺序跑三道门",                                  # 同上
            "存档加载第二道门，不只查「是字符串」",                        # 序号
            "`.gd` → 全局随机守卫 + 跨 lab 边界门 + 编译门三道单文件门",   # 「三道单文件门」不是「三道门」
            "两道 hook 把上面的门机制化",                                  # 「两道 hook」不是门数
            "三个 Python 门自身也有 stdlib 单测",                          # 「有单测的门」是子集
        ]:
            with self.subTest(line=line):
                self.assertEqual(scan(line), [], f"语境化子集被误伤：{line}")

    def test_python_gate_count(self):
        self.assertEqual(scan("（五道 Python + `--import` + GUT）")[0].fact, "gate_python")
        self.assertEqual(scan("（六道 Python + `--import` + GUT）"), [])


class TestFileCountRules(unittest.TestCase):
    def test_test_file_count(self):
        self.assertEqual(scan("**1600+ 条 GUT 全绿**（57 个测试文件）"), [])
        found = scan("**1600+ 条 GUT 全绿**（56 个测试文件）")
        self.assertEqual([(f.fact, f.claimed) for f in found], [("test_files", 56)])
        self.assertEqual(scan("**1600+ GUT tests, all green** (57 test files)"), [])

    def test_refcounted_convention_count_is_a_separate_fact(self):
        """同样是「N 个测试文件」，同行出现 test_is_refcounted_not_node 时比的是另一个数（34≠57）。"""
        ok = "**34 个测试文件各带一个 `test_is_refcounted_not_node()` 约定测试**"
        self.assertEqual(scan(ok), [])
        bad = "**33 个测试文件各带一个 `test_is_refcounted_not_node()` 约定测试**"
        self.assertEqual([(f.fact, f.claimed) for f in scan(bad)], [("refcounted_files", 33)])
        en = "a `test_is_refcounted_not_node()` convention test in 34 test files"
        self.assertEqual(scan(en), [])

    def test_adr_and_report_counts(self):
        self.assertEqual(scan("| 架构决策记录 | 6 份 ADR |"), [])
        self.assertEqual(scan("- [docs/adr/](docs/adr/) —— 6 份架构决策"), [])
        self.assertEqual(scan("—— 20 份聚合报告，其中 **18 份自带机器判定**"), [])
        self.assertEqual(scan("`reports/` 20 份带断言判定的聚合报告"), [])
        self.assertEqual([(f.fact, f.claimed) for f in scan("5 份 ADR")], [("adr", 5)])
        self.assertEqual([(f.fact, f.claimed) for f in scan("19 份聚合报告")], [("reports", 19)])


class TestLabelBeforeNumber(unittest.TestCase):
    """D-20 补的盲区：**名词在前、数字在后**（`| 聚合报告 | 28 份 | … |`）。

    这类写法此前完全逃出门外——README 的中英各一行因此陈旧了三轮没人发现，而同一份 README 里
    「28 份聚合报告」（数字在前）那处一直是红的。每条红用例都配一条**同措辞但数字正确**的绿用例，
    否则这组测试只证明「有数字就红」，证不了「它看见了该看的」。
    """

    def test_stale_number_after_the_label_is_caught(self):
        """核心：标签在前、数字在后，数字陈旧 → 必须抓到，且报的是标签那个 fact。"""
        stale = "| 聚合报告 | 19 份 | [reports/](reports/) |"
        found = scan(stale)
        self.assertEqual([(f.fact, f.claimed, f.actual) for f in found], [("reports", 19, 20)])

    def test_the_same_row_with_the_right_number_passes(self):
        """配对的绿用例：同一行、同一措辞，只有数字对了 → 必须放行（否则这条门只是「见数字就红」）。"""
        self.assertEqual(scan("| 聚合报告 | 20 份 | [reports/](reports/) |"), [])

    def test_english_table_row_too(self):
        stale = "| Aggregated reports | 19, of which **18 carry machine-checked verdicts** |"
        self.assertEqual([(f.fact, f.claimed) for f in scan(stale)], [("reports", 19)])
        ok = "| Aggregated reports | 20, of which **18 carry machine-checked verdicts** |"
        self.assertEqual(scan(ok), [])

    def test_bare_count_without_a_measure_word(self):
        """`| Architecture decision records | 6 |`——量词由标签给出，值格里只有一个裸数字。"""
        self.assertEqual([(f.fact, f.claimed) for f in scan("| Architecture decision records | 5 |")],
                         [("adr", 5)])
        self.assertEqual(scan("| Architecture decision records | 6 |"), [])

    def test_only_the_head_count_is_read_not_the_subset_behind_it(self):
        """`28 份，其中 20 份自带机器判定` 里的第二个数是子集（仓库数不出来），不能被当成总数。"""
        row = "| 聚合报告 | 19 份，其中 **18 份自带机器判定** | [reports/](reports/) |"
        found = scan(row)
        self.assertEqual([(f.fact, f.claimed) for f in found], [("reports", 19)],
                         "只该报开头那个总数，不该把子集 18 也报出来")

    def test_label_must_equal_the_alias_not_merely_contain_it(self):
        """标签必须**整体**是那个名词。否则首格是别的东西的行会被整行当成断言。"""
        # 首格是序号、名词躲在别的格里 → 不判定
        self.assertEqual(scan("| 5 | 聚合报告的说明 | 正文 |"), [])
        # 首格含名词但不止名词 → 不判定（`| 聚合报告与截图 | 19 份 |` 数的是两样东西）
        self.assertEqual(scan("| 聚合报告与截图 | 19 份 |"), [])

    def test_value_must_start_with_the_count(self):
        """值区开头不是计数 → 不判定。挡住 `单元测试：跑 GUT 9.6.0` 被读成 test_total=9。"""
        self.assertEqual(scan("- 单元测试：跑 GUT 9.6.0 全绿"), [])
        self.assertEqual(scan("| 单元测试 | 跑 GUT 9.6.0 | 说明 |"), [])

    def test_definition_line_carrier(self):
        """判据是「标签 → 值」而不是「表格」：`标签：值` 这个载体同样被盯住。"""
        self.assertEqual([(f.fact, f.claimed) for f in scan("- 聚合报告：19 份")], [("reports", 19)])
        self.assertEqual(scan("- 聚合报告：20 份"), [])

    def test_unregistered_label_rows_never_fire(self):
        """没登记的标签行，即便值格开头就是数字，也必须安静（README 里这类行有几十条）。"""
        for line in [
            "| 可复算截图 / 演示 gif | 18 张 / 2 支 | [reports/shots/](reports/shots/) |",
            "| 独立 lab | 6 个（core / combat / world_tile / crime_law / loot / skeleton） | x |",
            "| 内容体量 | 34 个 loadout · 39 个遭遇 · 22 个状态特效 | x |",
            "- `shot_runner.gd`：172 行",
            "- 上次重写：2026-07-26",
        ]:
            with self.subTest(line=line):
                self.assertEqual(scan(line), [], f"未登记标签被误判：{line}")

    def test_exemptions_still_apply_to_label_rows(self):
        """下界 / commit 锚点 / ignore 标记对标签行同样有效（否则会逼人在表格里写死数字）。"""
        self.assertEqual(scan("| 单元测试 | **1600+ 条 GUT 全绿**（57 个测试文件） |"), [])
        self.assertEqual(scan("| 聚合报告 | 19 份（截至 `0de7365`） |"), [])
        self.assertEqual(scan("| 聚合报告 | 19 份 | <!-- check_docs: ignore --> |"), [])
        # 下界不是免死金牌：标签行里跌破下界照样红
        self.assertTrue(scan("| 单元测试 | **1800+ 条 GUT 全绿** |"))

    def test_a_number_hit_by_both_directions_is_reported_once(self):
        """`| 架构决策记录 | 5 份 ADR |` 同时满足旧邻接规则与新标签判据 → 只报一次。"""
        found = scan("| 架构决策记录 | 5 份 ADR | [docs/adr/](docs/adr/) |")
        self.assertEqual([(f.fact, f.claimed) for f in found], [("adr", 5)])

    def test_normalize_label_strips_markdown_noise(self):
        for raw, want in [
            (" **聚合报告** ", "聚合报告"),
            (" `Unit tests` ", "unit tests"),
            ("- [docs/adr/](docs/adr/)", "docs/adr/"),
            ("| 自动门 ", "自动门"),          # 前导竖线已在切格时去掉，这里只测残留空白
        ]:
            with self.subTest(raw=raw):
                self.assertEqual(cd.normalize_label(raw.strip("|")), want)

    def test_the_rows_that_actually_rotted_are_inside_the_field_of_view(self):
        """回归钉，冲着「门跑绿了 ≠ 它看见了该看的」去。

        单测里的合成行只证明判据本身能工作；证不了**真 README 的那两行**落在判据里。
        做法：拿一份**故意错的** facts 去扫真 README——若聚合报告那两行表格行仍不出现在
        findings 里，说明门又看不见它们了，而那正是 D-20 修的东西本身。
        """
        facts = dict(cd.measure(REPO))
        facts["reports"] += 1000                       # 保证任何真断言都对不上
        findings, _ = cd.scan_paths(["README.md"], facts, repo=REPO)
        rows = [f for f in findings if f.fact == "reports" and f.text.startswith("|")]
        self.assertGreaterEqual(
            len(rows), 2,
            "README 的「| 聚合报告 | N 份 |」表格行（中英各一）没有落在门的视野里；"
            f"实际命中的 reports 断言：{[(f.line, f.text[:40]) for f in findings if f.fact == 'reports']}")

    def test_every_label_alias_points_at_a_known_fact(self):
        for alias, fact in cd.LABEL_TO_FACT.items():
            with self.subTest(alias=alias):
                self.assertIn(fact, cd.FACT_SOURCE)
                self.assertEqual(alias, alias.lower(), "别名必须以小写登记，比对前会 lower()")


class TestGateRosterCoverage(unittest.TestCase):
    """D-22 补的第二类断言：**数字有门，集合没有**。

    落地时的实测：三份文档都写着「九道门」且 `gate_total` 验证过那个数字是对的，而 README 只点名了
    5/7 个 `tools/check_*.py`、RUN_TESTS 与 CLAUDE 各 6/7，`check_status_freshness` 三份一份都没提。
    判据：**凡是某份文档里出现了门数断言，就要求它点名每一个 `tools/check_*.py`。**

    纪律同上：每条「必须转红」都配一条**同措辞、只是集合补全了**的绿用例，否则这组测试只证明
    「有门数断言就红」，证不了判据选对了地方。
    """

    GATES = ["check_alpha", "check_beta", "check_gamma"]

    def roster(self, text):
        return cd.scan_roster(text, "FAKE.md", self.GATES)

    def test_claiming_a_gate_count_without_naming_them_all_is_caught(self):
        text = "## 八道门\n\n- `python tools/check_alpha.py`\n- `python tools/check_beta.py`\n"
        gaps = self.roster(text)
        self.assertEqual(len(gaps), 1, gaps)
        self.assertEqual(gaps[0].line, 1)
        self.assertEqual(gaps[0].missing, ("check_gamma",))
        self.assertEqual((gaps[0].named, gaps[0].total), (2, 3))

    def test_the_same_doc_with_the_full_roster_passes(self):
        """配对绿用例：同一份文档、同一句门数断言，只是把缺的那道补上 → 必须放行。"""
        text = ("## 八道门\n\n- `python tools/check_alpha.py`\n- `python tools/check_beta.py`\n"
                "- `python tools/check_gamma.py`\n")
        self.assertEqual(self.roster(text), [])

    def test_the_red_line_names_which_gate_is_missing(self):
        """红字必须点名缺的是哪一道——只说「集合不全」等于把门的活推回给读者去数。"""
        gaps = self.roster("## 八道门\n`tools/check_alpha.py`\n")
        msg = cd.format_gap(gaps[0])
        self.assertIn("check_beta", msg)
        self.assertIn("check_gamma", msg)
        self.assertIn("gate_roster", msg)
        self.assertIn("FAKE.md:1", msg)

    def test_a_doc_that_never_claims_a_count_is_not_required_to_be_complete(self):
        """触发面是「声称了总数」。只提到与自己相关的那道门的文档（各 lab 的 SPEC、CHARTER）不受管——
        否则这会变成一道天天要人加豁免的门，而那种门会被训练成「红了就加一行」。"""
        self.assertEqual(self.roster("改完 `.gd` 记得跑 `python tools/check_alpha.py`。"), [])
        self.assertEqual(self.roster("# 项目宪章\n\n本文件不谈具体工具。\n"), [])

    def test_a_python_gate_count_alone_also_triggers(self):
        """`gate_python` 数的就是 `tools/check_*.py` 这一组，声称它的基数同样要点全成员。"""
        gaps = self.roster("门表：**三道**（三道 Python + `--import` + GUT），见 tools/check_alpha.py")
        self.assertTrue(gaps)
        self.assertEqual(gaps[0].missing, ("check_beta", "check_gamma"))

    def test_naming_needs_no_path_or_command_form(self):
        """ROADMAP 用 `check_gd / check_rng / …` **裸名罗列**——合法写法，判据不能把它判红。"""
        self.assertEqual(
            self.roster("八道门（check_alpha / check_beta / check_gamma + `--import` + GUT）"), [])

    def test_pointing_at_the_directory_is_not_naming(self):
        """太松的那一端：一句「详见 tools/」不含任何 stem，必须过不了。"""
        gaps = self.roster("## 八道门\n\n详见 [tools/](tools/)。\n")
        self.assertEqual(gaps[0].missing, tuple(self.GATES))

    def test_a_stem_hidden_in_an_html_comment_does_not_count(self):
        """HTML 注释读者看不见，它没把任何人指向那道门。"""
        text = "## 八道门\n`check_alpha` `check_beta` <!-- check_gamma: 这条读者看不见 -->\n"
        self.assertEqual(self.roster(text)[0].missing, ("check_gamma",))
        # 配对绿：同一个名字挪到正文里就算数
        self.assertEqual(self.roster("## 八道门\n`check_alpha` `check_beta` `check_gamma`\n"), [])

    def test_exempt_assertion_lines_do_not_trigger_coverage(self):
        """带 commit 锚点 / ignore 标记的门数断言是历史读数，向它要**当前**的全集没有意义。"""
        self.assertEqual(self.roster("截至 `0de7365` 全仓共 八道门"), [])
        self.assertEqual(self.roster("那时是 八道门 <!-- check_docs: ignore -->"), [])

    def test_one_gap_per_document_even_with_several_count_claims(self):
        """README 有四处门数断言；报四遍同样的缺失只是噪音。"""
        text = "## 八道门\n正文\n再说一次：八道自动门\n| 自动门 | **八道** |\n"
        gaps = self.roster(text)
        self.assertEqual(len(gaps), 1)
        self.assertEqual(gaps[0].line, 1, "应报在第一处断言上")

    def test_the_roster_is_measured_from_the_filesystem_not_hardcoded(self):
        """输入面零手维护：成员表就是 `tools/check_*.py` 的实测清单。"""
        with tempfile.TemporaryDirectory() as td:
            tools = Path(td) / "tools"
            tools.mkdir()
            for name in ["check_beta.py", "check_alpha.py", "helper.py", "check_notpy.txt"]:
                (tools / name).write_text("", encoding="utf-8")
            self.assertEqual(cd.list_gate_names(Path(td)), ["check_alpha", "check_beta"])
            self.assertEqual(cd.count_python_gates(Path(td)), 2)

    def test_count_python_gates_and_list_gate_names_stay_in_sync(self):
        """「有几道门」与「有哪几道门」必须同源，否则数字绿了集合照样能烂。"""
        self.assertEqual(cd.count_python_gates(REPO), len(cd.list_gate_names(REPO)))
        self.assertIn("check_docs", cd.list_gate_names(REPO))

    def test_the_three_rotten_rosters_are_inside_the_field_of_view(self):
        """回归钉，冲着「门跑绿了 ≠ 它看见了该看的」去——同 D-20 那条的形状。

        合成文本只证明判据本身能工作；证不了**真的那三份文档**落在判据里（CLAUDE.md 一度不在：
        它当时根本没声称过门数）。做法：往实测清单里塞一道**不存在**的门，三份文档必须同时被点名。
        """
        fake = "check_a_gate_that_does_not_exist"
        roster = sorted(cd.list_gate_names(REPO) + [fake])
        for doc in ("README.md", "RUN_TESTS.md", "CLAUDE.md"):
            with self.subTest(doc=doc):
                text = (REPO / doc).read_text(encoding="utf-8", errors="replace")
                gaps = cd.scan_roster(text, doc, roster)
                self.assertTrue(gaps, f"{doc} 没有落在集合覆盖断言的视野里（它还声称门数吗？）")
                self.assertEqual(gaps[0].missing, (fake,),
                                 f"{doc} 除了那道假门还缺别的——真实清单已经不全了")

    def test_those_same_three_docs_are_complete_against_the_real_roster(self):
        """配对绿用例。它同时是一道防呆：如果「点名」判据紧到连真实文档都过不了，这里会先红。"""
        roster = cd.list_gate_names(REPO)
        for doc in ("README.md", "RUN_TESTS.md", "CLAUDE.md"):
            with self.subTest(doc=doc):
                text = (REPO / doc).read_text(encoding="utf-8", errors="replace")
                self.assertEqual(cd.scan_roster(text, doc, roster), [],
                                 f"{doc} 声称了门数却漏了门——补文档，别改判据")

    def test_charter_claims_no_gate_count_so_it_is_out_of_scope(self):
        """扫描面里确实存在「不该被这条管」的文档，说明触发面是自限的，不是「凡扫到的都要列全」。"""
        text = (REPO / "PROJECT_CHARTER.md").read_text(encoding="utf-8", errors="replace")
        self.assertEqual(cd.scan_roster(text, "PROJECT_CHARTER.md", ["check_nonexistent"]), [])


class TestEnglishPhrasings(unittest.TestCase):
    """英文正文里的同义措辞——中文侧一直有门，英文侧此前整段没有。"""

    def test_english_report_and_adr_and_gate_counts(self):
        self.assertEqual([(f.fact, f.claimed) for f in scan("- [reports/](reports/) — 19 aggregated reports")],
                         [("reports", 19)])
        self.assertEqual(scan("- [reports/](reports/) — 20 aggregated reports"), [])
        self.assertEqual([(f.fact, f.claimed) for f in scan("— 5 architecture decision records.")],
                         [("adr", 5)])
        self.assertEqual(scan("— 6 architecture decision records."), [])
        self.assertEqual([(f.fact, f.claimed) for f in scan("### The seven automated gates")],
                         [("gate_total", 7)])
        self.assertEqual(scan("### The eight automated gates"), [])

    def test_bare_gates_is_not_a_total(self):
        """裸 `gates` 不判定——README 里「the three gates in sequence」说的是 hook 内部那三道。"""
        for line in [
            "runs the three gates in sequence: it fires the moment an agent edits a `.gd` file",
            "**The three `.gd` gates had never actually run for those edits.**",
            "the hook now dispatches by file type (`.gd` → three gates / content JSON → the content linter)",
            "its gate table is still at \"six gates\" and does not yet list `check_lab_boundary`",
        ]:
            with self.subTest(line=line):
                self.assertEqual(scan(line), [], f"裸 gates 被误判成门总数：{line}")


class TestNoFalsePositives(unittest.TestCase):
    def test_unrelated_numbers_never_match(self):
        noise = "\n".join([
            "- **GUT 9.6.0** 已随仓库放在 `godot/addons/gut/`（锁 9.6.0，非 9.7.0）",
            "### 现状概览（2026-07-25）",
            "钉 640x360 / gl_compatibility / canvas_items，防漂移",
            "4 轴矩阵 `{1v1,1v3,1v6}×{normal,master}×{3 拓扑}×{kill,breakout}`",
            "`test_game_state.gd:362`、`test_skeleton_main.gd:407` 早已用文字记下这笔债",
            "GUT 9.6.0 全 82 文件在 4.6.2 下 `--check-only` 全绿",
            "> 版本 v1.0 · 2026-07-02 · 变更须走 design change ADR",
            "20×20 世界格 + 可见度雾 + 出行 + day_tick",
            "34 个 loadout · 39 个遭遇 · 22 个状态特效 · 5 张 loot 掉表",
            "支柱三：Loot/Buildcraft——30 装备 / 20 功法 / 5 build",
            "每格默认 300 场，SPEC 300–500",
            "10-lab 全量为长期路线图",
            "把三个 lab 的词汇钉进被六个 lab 共享的内核",
            "money and someone should not parse as numbers",
        ])
        self.assertEqual(scan(noise), [])

    def test_real_repo_docs_only_yield_known_facts(self):
        """真实仓库扫一遍：允许有不一致（本棒交付时确实有），但每条都必须是已声明的 fact + 合法行号。"""
        facts = cd.measure(REPO)
        findings, scanned = cd.scan_paths(cd.DOC_TARGETS, facts, repo=REPO)
        self.assertEqual(scanned, len(cd.DOC_TARGETS))
        for f in findings:
            self.assertIn(f.fact, cd.FACT_SOURCE)
            self.assertGreaterEqual(f.line, 1)
            self.assertTrue(cd.format_finding(f).startswith("  FAIL"))


class TestMeasurement(unittest.TestCase):
    def test_gut_count_matches_independent_implementation(self):
        """与 grep -rhoE '^\\s*func test_' 的等价物对拍（独立实现：逐行 lstrip 后判前缀）。"""
        unit = REPO / "godot" / "tests" / "unit"
        expected = 0
        for p in sorted(unit.rglob("*.gd")):
            for line in p.read_text(encoding="utf-8", errors="replace").splitlines():
                if line.lstrip(" \t").startswith("func test_"):
                    expected += 1
        self.assertEqual(cd.count_gut_tests(REPO), expected)
        self.assertGreater(expected, 1000, "口径漂了：单测总数不应低于四位数")

    def test_gate_total_is_python_gates_plus_two(self):
        facts = cd.measure(REPO)
        self.assertEqual(facts["gate_total"], facts["gate_python"] + 2)
        self.assertGreaterEqual(facts["gate_python"], 6, "check_docs.py 自己也要被数进 Python 门")

    def test_counts_are_positive(self):
        facts = cd.measure(REPO)
        for k, v in facts.items():
            with self.subTest(fact=k):
                self.assertGreater(v, 0)
        self.assertGreaterEqual(facts["test_files"], facts["refcounted_files"])

    def test_parse_num(self):
        self.assertEqual(cd.parse_num("1714"), 1714)
        self.assertEqual(cd.parse_num("七"), 7)
        self.assertEqual(cd.parse_num("Seven"), 7)
        self.assertEqual(cd.parse_num("twenty"), 20)
        self.assertIsNone(cd.parse_num("柒"))


class TestCli(unittest.TestCase):
    def _run(self, argv):
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = cd.main(argv)
        return code, buf.getvalue()

    def test_exit_1_and_prints_file_and_line_for_a_rotten_number(self):
        facts = cd.measure(REPO)
        wrong = facts["test_total"] - 1
        with tempfile.TemporaryDirectory() as td:
            doc = Path(td) / "FAKE_DOC.md"
            doc.write_text(f"# 标题\n\n正文一行\n\n单元测试 **{wrong} 条 GUT 全绿**\n",
                           encoding="utf-8")
            code, out = self._run([str(doc)])
        self.assertEqual(code, 1)
        self.assertIn("FAKE_DOC.md:5", out)
        self.assertIn("[test_total]", out)
        self.assertIn(str(facts["test_total"]), out)

    def test_exit_0_when_the_same_doc_uses_an_exempt_form(self):
        facts = cd.measure(REPO)
        with tempfile.TemporaryDirectory() as td:
            doc = Path(td) / "FAKE_DOC.md"
            doc.write_text(
                "# 标题\n\n"
                f"单元测试 **{facts['test_total']} 条 GUT 全绿**\n"      # 精确值
                "下界写法 **1600+ 条 GUT 全绿**\n"                        # 下界
                "锚点写法 截至 `0de7365` 为 1629 条 GUT\n"                # commit 锚点
                "历史引用「1629 条 GUT」 <!-- check_docs: ignore -->\n",  # 显式豁免
                encoding="utf-8")
            code, out = self._run([str(doc)])
        self.assertEqual(code, 0, out)
        self.assertIn("0 处数字不一致", out)

    def test_facts_flag_prints_measurements_without_checking(self):
        code, out = self._run(["--facts"])
        self.assertEqual(code, 0)
        self.assertIn("GUT", out)
        self.assertRegex(out, r"门 \d+ 道")
        for gate in cd.list_gate_names(REPO):
            self.assertIn(gate, out, "--facts 要能直接查到当前的门清单（写文档前用）")

    def test_exit_1_and_names_the_missing_gate_for_an_incomplete_roster(self):
        """集合不全走的是与数字不一致同一条 CLI 通路：exit 1 + 文件:行号 + 缺的那道门的名字。"""
        missing = cd.list_gate_names(REPO)[0]
        with tempfile.TemporaryDirectory() as td:
            doc = Path(td) / "FAKE_DOC.md"
            doc.write_text(
                "# 标题\n\n"
                f"## {cd.measure()['gate_total']} 道门\n\n"
                + "".join(f"- `python tools/{g}.py`\n" for g in cd.list_gate_names(REPO)[1:]),
                encoding="utf-8")
            code, out = self._run([str(doc)])
        self.assertEqual(code, 1, out)
        self.assertIn("[gate_roster]", out)
        self.assertIn("FAKE_DOC.md:3", out)
        self.assertIn(missing, out)
        self.assertIn("1 处门集合不全", out)

    def test_a_complete_roster_with_a_correct_count_exits_0(self):
        """配对绿用例：同一份文档，只是把缺的那道补上。"""
        with tempfile.TemporaryDirectory() as td:
            doc = Path(td) / "FAKE_DOC.md"
            doc.write_text(
                f"# 标题\n\n## {cd.measure()['gate_total']} 道门\n\n"
                + "".join(f"- `python tools/{g}.py`\n" for g in cd.list_gate_names(REPO)),
                encoding="utf-8")
            code, out = self._run([str(doc)])
        self.assertEqual(code, 0, out)
        self.assertIn("0 处门集合不全", out)

    def test_missing_path_is_skipped_not_crashed(self):
        code, out = self._run(["does/not/exist.md"])
        self.assertEqual(code, 0)
        self.assertIn("SKIP", out)

    def test_summary_line_is_always_printed(self):
        """汇总行是「门真的跑完了」的确定性信号（同 check_content 的 fail-open 纪律）。"""
        code, out = self._run(["README.md"])
        self.assertRegex(out, r"check_docs: 扫描 \d+ 份文档")
        self.assertIn("实测：", out)


class TestDocstringContract(unittest.TestCase):
    def test_every_fact_has_a_source_description(self):
        facts = cd.measure(REPO)
        self.assertEqual(set(facts), set(cd.FACT_SOURCE))

    def test_every_rule_targets_a_known_fact_and_has_num_group(self):
        for rule in cd.RULES:
            with self.subTest(pattern=rule.pattern.pattern):
                self.assertIn(rule.fact, cd.FACT_SOURCE)
                self.assertIn("num", rule.pattern.groupindex)

    def test_doc_targets_all_exist(self):
        for rel in cd.DOC_TARGETS:
            with self.subTest(doc=rel):
                self.assertTrue((REPO / rel).is_file(), f"扫描面里的 {rel} 不存在")


class TestGateScopeReconciliation(unittest.TestCase):
    """M104-Progress: Godot 9-gate baseline vs Bevy/Unified governance gate separation.

    Ensures Bevy/Unified Python gates (`check_progress_sync`, `check_critic_ratchet`) are
    reported cleanly under `bevy_python_gates` without inflating Godot's 9-gate baseline
    OR weakening D-20 / D-22 regression nails for unclassified new `tools/check_*.py` scripts.
    """

    SCRATCH_ROOT = Path(r"E:\tmp\jianghu\check_docs_test_scratch")

    def _scratch_dir(self):
        self.SCRATCH_ROOT.mkdir(parents=True, exist_ok=True)
        return tempfile.TemporaryDirectory(dir=str(self.SCRATCH_ROOT))

    def test_godot_and_bevy_gates_partition_all_check_scripts(self):
        godot_gates = cd.list_gate_names(REPO)
        bevy_gates = cd.list_bevy_gate_names(REPO)
        all_gates = cd.list_all_python_gate_names(REPO)

        self.assertEqual(set(godot_gates) & set(bevy_gates), set(),
                         "Godot and Bevy/Unified gate sets must be strictly disjoint")
        self.assertEqual(sorted(godot_gates + bevy_gates), all_gates,
                         "Partition must cover every tools/check_*.py on disk with zero silent drops")
        self.assertEqual(len(godot_gates), 7)
        self.assertEqual(cd.measure(REPO)["gate_total"], 9)
        self.assertEqual(bevy_gates, ["check_critic_ratchet", "check_progress_sync"])
        self.assertEqual(cd.measure(REPO)["bevy_python_gates"], 2)

    def test_unclassified_new_check_script_still_joins_godot_roster(self):
        """Anti-weakening negative control: any new unclassified `check_*.py` still joins Godot's roster."""
        with self._scratch_dir() as td:
            tools = Path(td) / "tools"
            tools.mkdir()
            for name in ["check_alpha.py", "check_progress_sync.py", "check_brand_new.py"]:
                (tools / name).write_text("#!/usr/bin/env python3\n", encoding="utf-8")
            self.assertEqual(cd.list_gate_names(Path(td)), ["check_alpha", "check_brand_new"])
            self.assertEqual(cd.list_bevy_gate_names(Path(td)), ["check_progress_sync"])
            self.assertEqual(cd.count_python_gates(Path(td)), 2)
            self.assertEqual(cd.count_bevy_python_gates(Path(td)), 1)

    def test_bevy_scope_marker_routes_future_bevy_gate_cleanly(self):
        """A future Bevy gate declaring `GATE_SCOPE = "bevy"` routes to Bevy without editing check_docs.py."""
        with self._scratch_dir() as td:
            tools = Path(td) / "tools"
            tools.mkdir()
            (tools / "check_godot_only.py").write_text("#!/usr/bin/env python3\n", encoding="utf-8")
            (tools / "check_future_bevy.py").write_text(
                '#!/usr/bin/env python3\nGATE_SCOPE = "bevy"\n', encoding="utf-8"
            )
            self.assertEqual(cd.list_gate_names(Path(td)), ["check_godot_only"])
            self.assertEqual(cd.list_bevy_gate_names(Path(td)), ["check_future_bevy"])

    def test_facts_prints_both_godot_and_bevy_rosters(self):
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = cd.main(["--facts"])
        out = buf.getvalue()
        self.assertEqual(code, 0)
        self.assertIn("Bevy/Unified Python", out)
        for gate in cd.list_gate_names(REPO):
            self.assertIn(gate, out)
        for gate in cd.list_bevy_gate_names(REPO):
            self.assertIn(gate, out)

    def test_non_readme_godot_docs_are_zero_drift_and_readme_has_zero_gate_or_roster_drift(self):
        """All 5 non-README DOC_TARGETS pass with 0 findings & 0 gaps; README has 0 gate/roster errors."""
        facts = cd.measure(REPO)
        roster = cd.list_gate_names(REPO)
        non_readme = [d for d in cd.DOC_TARGETS if d != "README.md"]
        findings, scanned = cd.scan_paths(non_readme, facts, repo=REPO)
        gaps = cd.scan_roster_paths(non_readme, roster, repo=REPO)
        self.assertEqual(scanned, len(non_readme))
        self.assertEqual(findings, [], f"Unexpected findings in non-README docs: {findings}")
        self.assertEqual(gaps, [], f"Unexpected roster gaps in non-README docs: {gaps}")

        readme_findings, _ = cd.scan_paths(["README.md"], facts, repo=REPO)
        readme_gaps = cd.scan_roster_paths(["README.md"], roster, repo=REPO)
        readme_gate_findings = [f for f in readme_findings if f.fact in cd.GATE_COUNT_FACTS]
        self.assertEqual(readme_gate_findings, [], f"Unexpected README gate findings: {readme_gate_findings}")
        self.assertEqual(readme_gaps, [], f"Unexpected README roster gaps: {readme_gaps}")


if __name__ == "__main__":
    unittest.main()
