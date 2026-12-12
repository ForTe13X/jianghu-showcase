#!/usr/bin/env python3
"""tools/hooks/ 两道 hook 的单测（P3：给纯 data JSON 挂内容门；G2：堵三个静默失效面）。
stdlib unittest，零依赖、不起子进程。用法：python -m unittest tools.tests.test_hooks

覆盖：
  1. 文件类型判定（is_content_json / is_scene / is_project_config / porcelain 路径）
     ——决定「什么改动触发什么门」。**漏判 = 门静默失效**，是本文件的第一职责。
  2. 分派：`.gd` → 三道单文件门（**行为须与 P3 前逐字一致**）；内容 JSON → 内容门；
     `.tscn` → 场景门；`project.godot` → 工程配置门；其余 → 放行。
  3. **两个方向的失败语义**（G2 的核心）：
     · PostToolUse 各门自身崩/超时 → fail-OPEN（0），否则卡死所有 session 的编辑；
     · Stop hook 的 GUT 超时       → fail-CLOSED（2），超时 = 无法证明测试绿。
       并断言 GUT_TIMEOUT_SEC **严格小于** .claude/settings.json 里 Stop hook 的 timeout
       （只读该文件，绝不修改——那是用户配置）。
所有子进程都被 mock 掉，故本文件不依赖 godot、不读真实内容集。
"""

import io
import json
import os
import subprocess
import sys
import unittest
from pathlib import Path
from unittest import mock

HOOKS_DIR = Path(__file__).resolve().parent.parent / "hooks"
sys.path.insert(0, str(HOOKS_DIR))
import post_gd_check as pg  # noqa: E402
import stop_gut_check as sg  # noqa: E402

ROOT = Path(pg.ROOT)


class FakeResult:
    def __init__(self, returncode=0, stdout="", stderr=""):
        self.returncode, self.stdout, self.stderr = returncode, stdout, stderr


class FakeStdin:
    """模拟真实 hook 的 stdin：一个**字节**管道 + 按 locale 解码的文本层。
    text_encoding 默认 gbk —— 复刻 Windows 上 `sys.stdin.encoding == 'gbk'` 的真实环境，
    UTF-8 的中文 payload 若走文本层就会 UnicodeDecodeError（P3 抓到的既存静默失效）。"""

    def __init__(self, payload, text_encoding="gbk"):
        data = json.dumps(payload, ensure_ascii=False).encode("utf-8")
        self.buffer = io.BytesIO(data)
        self._text_encoding = text_encoding

    def read(self):
        return self.buffer.read().decode(self._text_encoding)  # 中文 + gbk → UnicodeDecodeError


class TestGodotPath(unittest.TestCase):
    def test_explicit_override_wins(self):
        with mock.patch.dict(os.environ, {"GODOT_BIN": str(ROOT / "godot.exe")}), \
             mock.patch.object(pg.os.path, "isfile", return_value=True), \
             mock.patch.object(pg.shutil, "which", side_effect=AssertionError("不该查 PATH")):
            self.assertEqual(pg.godot_path(), str(ROOT / "godot.exe"))

    def test_missing_override_does_not_fall_back_silently(self):
        with mock.patch.dict(os.environ, {"GODOT_BIN": str(ROOT / "missing.exe")}), \
             mock.patch.object(pg.os.path, "isfile", return_value=False), \
             mock.patch.object(pg.shutil, "which", side_effect=AssertionError("不该查 PATH")):
            self.assertIsNone(pg.godot_path())

    def test_windows_gui_exe_prefers_exact_console_sibling(self):
        gui = Path("C:/Godot/Godot_v4.6.2-stable_win64.exe")
        console = gui.with_name(gui.stem + "_console.exe")
        with mock.patch.dict(os.environ, {}, clear=True), \
             mock.patch.object(pg.os, "name", "nt"), \
             mock.patch.object(pg.shutil, "which", return_value=str(gui)), \
             mock.patch.object(Path, "is_file", return_value=True):
            self.assertEqual(pg.godot_path(), str(console))

    def test_non_windows_keeps_path_result(self):
        with mock.patch.dict(os.environ, {}, clear=True), \
             mock.patch.object(pg.os, "name", "posix"), \
             mock.patch.object(pg.shutil, "which", return_value="/usr/bin/godot"):
            self.assertEqual(pg.godot_path(), "/usr/bin/godot")

    def test_windows_gui_without_console_falls_through_to_cmd(self):
        gui = "C:/Godot/Godot_v4.6.2-stable_win64.exe"
        shim = "C:/Tools/godot.cmd"
        found = {"godot.exe": gui, "godot.cmd": shim, "godot": None}
        with mock.patch.dict(os.environ, {}, clear=True), \
             mock.patch.object(pg.os, "name", "nt"), \
             mock.patch.object(pg.shutil, "which", side_effect=lambda name: found[name]), \
             mock.patch.object(Path, "is_file", return_value=False), \
             mock.patch.object(Path, "glob", return_value=[]):
            self.assertEqual(pg.godot_path(), shim)

    def test_windows_gui_with_ambiguous_consoles_never_returns_gui(self):
        gui = "C:/Godot/godot.exe"
        consoles = [Path("C:/Godot/Godot_v4.5_console.exe"), Path("C:/Godot/Godot_v4.6_console.exe")]
        with mock.patch.dict(os.environ, {}, clear=True), \
             mock.patch.object(pg.os, "name", "nt"), \
             mock.patch.object(pg.shutil, "which", return_value=gui), \
             mock.patch.object(Path, "is_file", return_value=False), \
             mock.patch.object(Path, "glob", return_value=consoles):
            self.assertIsNone(pg.godot_path())


def _feed(payload, stdin=None):
    """把 hook 的 stdin 换成给定 payload，跑 main()，返回 (rc, stderr 文本)。"""
    err = io.StringIO()
    stream = stdin if stdin is not None else FakeStdin(payload)
    with mock.patch.object(sys, "stdin", stream), mock.patch.object(sys, "stderr", err):
        rc = pg.main()
    return rc, err.getvalue()


class TestIsContentJson(unittest.TestCase):
    def _p(self, rel):
        return str(ROOT / rel.replace("/", "\\")) if sys.platform == "win32" else str(ROOT / rel)

    def test_lab_content_dirs_match(self):
        for rel in (
            "godot/labs/loot_lab/data/items/xuepo_dao.json",
            "godot/labs/combat_lab/data/skills/a.json",
            "godot/labs/combat_lab/data/schemas/skill_def.schema.json",
            "godot/labs/loot_lab/data/registries/loot_registry.json",
            "godot/labs/world_tile_lab/data/tiles/t.json",
            "godot/data/tags/tag_registry.json",
        ):
            self.assertTrue(pg.is_content_json(self._p(rel)), rel)

    def test_non_content_paths_dont_match(self):
        for rel in (
            "godot/labs/loot_lab/data/items/x.gd",       # 非 .json
            "godot/labs/loot_lab/loot_lab.json",          # godot/ 下但不在 data/
            "godot/project.godot",
            "tools/tests/fixture.json",                   # 仓库内但不在 godot/
            ".claude/settings.json",
            "godot/labs/loot_lab/data.json",              # data 只出现在文件名里，不是目录段
        ):
            self.assertFalse(pg.is_content_json(self._p(rel)), rel)

    def test_outside_repo_rejected(self):
        self.assertFalse(pg.is_content_json(str(ROOT.parent / "elsewhere" / "godot" / "data" / "x.json")))
        self.assertFalse(pg.is_content_json(""))

    def test_case_insensitive_extension(self):
        self.assertTrue(pg.is_content_json(self._p("godot/labs/loot_lab/data/items/X.JSON")))


class TestDispatch(unittest.TestCase):
    def test_gd_runs_three_gates_in_order(self):
        path = str(ROOT / "godot" / "core" / "foo.gd")
        with mock.patch.object(pg.subprocess, "run", return_value=FakeResult(0)) as run:
            rc, _ = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 0)
        scripts = [Path(c.args[0][1]).name for c in run.call_args_list]
        self.assertEqual(scripts, ["check_rng.py", "check_lab_boundary.py", "check_gd.py"])
        # 单文件门：被改文件作为唯一参数传下去（P3 前行为）
        self.assertEqual(run.call_args_list[0].args[0][2], path)

    def test_gd_gate_failure_blocks(self):
        path = str(ROOT / "godot" / "core" / "foo.gd")
        with mock.patch.object(pg.subprocess, "run", return_value=FakeResult(1, stdout="FAIL randi()")):
            rc, err = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 2)
        self.assertIn("FAIL randi()", err)

    def test_content_json_runs_content_gate_fullscan(self):
        path = str(ROOT / "godot" / "labs" / "loot_lab" / "data" / "items" / "x.json")
        with mock.patch.object(pg.subprocess, "run",
                               return_value=FakeResult(0, stdout="check_content: 扫描 205 个内容文件,0 处违规")) as run:
            rc, _ = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 0)
        self.assertEqual(len(run.call_args_list), 1)
        argv = run.call_args_list[0].args[0]
        self.assertEqual(Path(argv[1]).name, "check_content.py")
        self.assertEqual(len(argv), 2, "check_content 无单文件模式，必须全量调用（不传路径）")

    def test_content_violation_blocks_and_names_id(self):
        path = str(ROOT / "godot" / "labs" / "loot_lab" / "data" / "loot" / "t.json")
        out = "  FAIL  [R2] res://labs/loot_lab/data/loot/t.json: entries[0].item_id 引用不存在的 item ID 'item.nope'\n" \
              "check_content: 扫描 205 个内容文件,1 处违规"
        with mock.patch.object(pg.subprocess, "run", return_value=FakeResult(1, stdout=out)):
            rc, err = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 2)
        self.assertIn("item.nope", err)

    def test_other_files_pass_through_without_subprocess(self):
        with mock.patch.object(pg.subprocess, "run", side_effect=AssertionError("不该起子进程")) as run:
            for path in (str(ROOT / "README.md"), str(ROOT / "tools" / "x.py"), ""):
                rc, _ = _feed({"tool_input": {"file_path": path}})
                self.assertEqual(rc, 0)
        run.assert_not_called()

    def test_broken_stdin_passes(self):
        with mock.patch.object(sys, "stdin", io.StringIO("not json")):
            self.assertEqual(pg.main(), 0)
        self.assertEqual(_feed({})[0], 0)


class TestPayloadUtf8(unittest.TestCase):
    """既存静默失效的回归门（P3 实测）：payload 是 UTF-8，Windows 管道 stdin 却按 GBK 解码，
    `json.load(sys.stdin)` 遇中文即 UnicodeDecodeError → 被吞成放行 → **整道 hook 失效**。
    这些用例在修复前会红（实测：带中文的 payload 返回 0 而非 2）。"""

    def test_cjk_payload_still_reaches_the_gate(self):
        path = str(ROOT / "godot" / "labs" / "loot_lab" / "data" / "loot" / "探针.json")
        payload = {"tool_name": "Write", "tool_input": {
            "file_path": path, "content": '{"display_name": "破妖刀 —— 中文内容"}'}}
        with mock.patch.object(pg.subprocess, "run",
                               return_value=FakeResult(1, stdout="check_content: 扫描 206 个内容文件,1 处违规")):
            rc, _ = _feed(payload)
        self.assertEqual(rc, 2, "带中文的 payload 必须照样触发内容门")

    def test_cjk_payload_reaches_gd_gates(self):
        path = str(ROOT / "godot" / "core" / "foo.gd")
        payload = {"tool_name": "Edit", "tool_input": {
            "file_path": path, "new_string": "# 中文注释：随机只走 RngService"}}
        with mock.patch.object(pg.subprocess, "run", return_value=FakeResult(1, stdout="FAIL")) as run:
            rc, _ = _feed(payload)
        self.assertEqual(rc, 2)
        self.assertEqual(len(run.call_args_list), 3)

    def test_read_payload_decodes_utf8_not_locale(self):
        payload = {"tool_input": {"file_path": "x.gd", "content": "江湖"}}
        with mock.patch.object(sys, "stdin", FakeStdin(payload)):
            self.assertEqual(pg.read_payload(), payload)

    def test_read_payload_tolerates_text_only_stdin(self):
        """stdin 没有 .buffer（被换成 StringIO 等）时退回文本读，不炸。"""
        with mock.patch.object(sys, "stdin", io.StringIO(json.dumps({"a": 1}))):
            self.assertEqual(pg.read_payload(), {"a": 1})

    def test_read_payload_non_dict_and_garbage(self):
        for raw in ("not json", "[1,2,3]", '"just a string"', ""):
            with mock.patch.object(sys, "stdin", io.StringIO(raw)):
                self.assertEqual(pg.read_payload(), {})

    def test_stop_hook_shares_the_same_reader(self):
        self.assertIs(sg.read_payload, pg.read_payload)


class TestContentGateFailOpen(unittest.TestCase):
    """门自身出事时必须放行——阻断会把所有 session 的编辑一起卡死（P3 的最高风险）。"""

    def _run(self, **kw):
        err = io.StringIO()
        with mock.patch.object(sys, "stderr", err), mock.patch.object(pg.subprocess, "run", **kw):
            rc = pg.run_content_gate()
        return rc, err.getvalue()

    def test_crash_without_summary_line_passes(self):
        rc, err = self._run(return_value=FakeResult(1, stderr="Traceback (most recent call last): ImportError"))
        self.assertEqual(rc, 0)
        self.assertIn("门自身异常", err)

    def test_timeout_passes(self):
        rc, err = self._run(side_effect=subprocess.TimeoutExpired("check_content.py", 60))
        self.assertEqual(rc, 0)
        self.assertIn("无法执行", err)

    def test_missing_interpreter_passes(self):
        rc, err = self._run(side_effect=FileNotFoundError("python"))
        self.assertEqual(rc, 0)
        self.assertIn("无法执行", err)

    def test_real_violation_still_blocks(self):
        rc, _ = self._run(return_value=FakeResult(1, stdout="check_content: 扫描 205 个内容文件,3 处违规"))
        self.assertEqual(rc, 2)

    def test_long_output_truncated(self):
        big = "  FAIL  [R3] x\n" * 2000 + "check_content: 扫描 205 个内容文件,2000 处违规"
        rc, err = self._run(return_value=FakeResult(1, stdout=big))
        self.assertEqual(rc, 2)
        self.assertLess(len(err), pg.CONTENT_MAX_CHARS + 400)
        self.assertIn("输出过长", err)


class TestScenePredicates(unittest.TestCase):
    """G2 失效面②的判定层：`.tscn` / `project.godot` 此前**零触发**（main 直接 return 0）。"""

    def _p(self, rel):
        return str(ROOT / rel.replace("/", "\\")) if sys.platform == "win32" else str(ROOT / rel)

    def test_scenes_match(self):
        for rel in (
            "godot/labs/skeleton_lab/main.tscn",
            "godot/labs/skeleton_lab/screens/world_screen.tscn",
            "godot/labs/skeleton_lab/screens/MENU.TSCN",  # 后缀大小写不敏感
        ):
            self.assertTrue(pg.is_scene(self._p(rel)), rel)

    def test_non_scenes_and_third_party_rejected(self):
        for rel in (
            "godot/labs/skeleton_lab/main.gd",       # 非 .tscn
            "godot/addons/gut/gut_scene.tscn",       # 第三方，门禁不覆盖
            "godot/.godot/imported/x.tscn",          # 引擎缓存
            "tools/tests/fixture.tscn",              # 仓库内但不在 godot/ 工程
        ):
            self.assertFalse(pg.is_scene(self._p(rel)), rel)
        self.assertFalse(pg.is_scene(str(ROOT.parent / "elsewhere" / "godot" / "x.tscn")))
        self.assertFalse(pg.is_scene(""))

    def test_project_config_is_exactly_godot_project_godot(self):
        self.assertTrue(pg.is_project_config(self._p("godot/project.godot")))
        for rel in ("project.godot", "godot/labs/skeleton_lab/project.godot", "godot/project.godot.bak"):
            self.assertFalse(pg.is_project_config(self._p(rel)), rel)
        self.assertFalse(pg.is_project_config(""))


class TestSceneGateDispatch(unittest.TestCase):
    """`.tscn` 是**唯一「改不出编译错误、却能在 `_ready` 直接崩」**的东西 —— 必须真跑，不能 return 0。"""

    def test_tscn_reaches_scene_gate_not_pass_through(self):
        path = str(ROOT / "godot" / "labs" / "skeleton_lab" / "main.tscn")
        with mock.patch.object(pg, "godot_path", lambda: "godot.cmd"), \
             mock.patch.object(pg.subprocess, "run", return_value=FakeResult(0)) as run:
            rc, _ = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 0)
        run.assert_called_once()  # ← G2 前这里是 0 次（main 直接 return 0）
        argv = run.call_args_list[0].args[0]
        self.assertIn("--quit-after", argv, "场景门必须真加载场景跑帧（--import 实测抓不到坏 .tscn）")
        self.assertIn("res://labs/skeleton_lab/main.tscn", argv)

    def test_ready_crash_blocks_even_though_exit_code_is_zero(self):
        """探针**退出码恒为 0**（实测：坏 ext_resource / `%MissingLabel` 都 exit 0），
        故判据只能是输出里的 ERROR 行——拿 returncode 当判据 = 又一个恒放行的哑门。"""
        path = str(ROOT / "godot" / "labs" / "skeleton_lab" / "main.tscn")
        crash = ('Godot Engine v4.6.2.stable.official\n'
                 'ERROR: Node not found: "%MissingLabel" (relative to "/root/Main").\n'
                 '   at: get_node (scene/main/node.cpp:1963)\n')
        with mock.patch.object(pg, "godot_path", lambda: "godot.cmd"), \
             mock.patch.object(pg.subprocess, "run", return_value=FakeResult(0, stderr=crash)):
            rc, err = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 2)
        self.assertIn("%MissingLabel", err)

    def test_clean_scene_passes(self):
        path = str(ROOT / "godot" / "labs" / "skeleton_lab" / "main.tscn")
        with mock.patch.object(pg, "godot_path", lambda: "godot.cmd"), \
             mock.patch.object(pg.subprocess, "run",
                               return_value=FakeResult(0, stdout="Godot Engine v4.6.2.stable.official\n")):
            self.assertEqual(_feed({"tool_input": {"file_path": path}})[0], 0)

    def test_scene_gate_fails_open_on_infra_problems(self):
        """PostToolUse 侧一律 fail-OPEN：门跑不起来不该卡死所有 session 的编辑。"""
        path = str(ROOT / "godot" / "labs" / "skeleton_lab" / "main.tscn")
        with mock.patch.object(pg, "godot_path", lambda: "godot.cmd"), \
             mock.patch.object(pg.subprocess, "run",
                               side_effect=subprocess.TimeoutExpired("godot", 90)):
            rc, err = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 0)
        self.assertIn("无法执行", err)
        with mock.patch.object(pg, "godot_path", lambda: None), \
             mock.patch.object(pg.subprocess, "run", side_effect=AssertionError("不该起子进程")):
            rc, err = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 0)
        self.assertIn("找不到 godot", err)

    def test_deleted_scene_skips_without_subprocess(self):
        path = str(ROOT / "godot" / "labs" / "skeleton_lab" / "已删掉.tscn")
        with mock.patch.object(pg.subprocess, "run", side_effect=AssertionError("不该起子进程")):
            self.assertEqual(_feed({"tool_input": {"file_path": path}})[0], 0)


class TestProjectGateDispatch(unittest.TestCase):
    def test_project_godot_runs_check_project(self):
        path = str(ROOT / "godot" / "project.godot")
        with mock.patch.object(pg.subprocess, "run",
                               return_value=FakeResult(0, stdout="check_project: 校验 6 项,0 项不符")) as run:
            rc, _ = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 0)
        run.assert_called_once()  # ← G2 前这里是 0 次
        self.assertEqual(Path(run.call_args_list[0].args[0][1]).name, "check_project.py")

    def test_project_drift_blocks(self):
        path = str(ROOT / "godot" / "project.godot")
        out = ("  FAIL  display/window/size/viewport_width = 1280(期望 640)  <- 基准分辨率\n"
               "check_project: 校验 6 项,1 项不符")
        with mock.patch.object(pg.subprocess, "run", return_value=FakeResult(1, stdout=out)):
            rc, err = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 2)
        self.assertIn("viewport_width", err)

    def test_project_gate_self_crash_fails_open(self):
        path = str(ROOT / "godot" / "project.godot")
        with mock.patch.object(pg.subprocess, "run",
                               return_value=FakeResult(1, stderr="Traceback ... SyntaxError")):
            rc, err = _feed({"tool_input": {"file_path": path}})
        self.assertEqual(rc, 0)
        self.assertIn("门自身异常", err)


def _run_stop(status_out, gut=None, godot="godot.cmd", payload=None):
    """跑 Stop hook 的 main()，返回 (rc, stderr, 子进程调用列表)。

    第一次 subprocess.run 恒是 `git status --porcelain`（返回 status_out）；
    第二次是 GUT —— gut 传 FakeResult 表示结果，传异常实例表示抛出（超时/OSError）。
    """
    calls = []

    def fake_run(argv, **kw):
        calls.append((argv, kw))
        if list(argv[:2]) == ["git", "status"]:
            return FakeResult(0, stdout=status_out)
        if isinstance(gut, BaseException):
            raise gut
        return gut if gut is not None else FakeResult(0, stdout="All tests passed\n")

    err = io.StringIO()
    with mock.patch.object(sg.subprocess, "run", side_effect=fake_run), \
         mock.patch.object(sg, "godot_path", lambda: godot), \
         mock.patch.object(sg, "run_content_gate", lambda: 0), \
         mock.patch.object(sys, "stdin", FakeStdin(payload or {})), \
         mock.patch.object(sys, "stderr", err):
        rc = sg.main()
    return rc, err.getvalue(), calls


class TestStopHookGutFailClosed(unittest.TestCase):
    """G2 失效面①：GUT 子进程 `timeout=180` **没有 try/except**，而 Stop hook 自身 timeout 也是 180
    → 跨过阈值即 harness 先杀进程、退出码非 2 → 「测试红 = 任务未完成」静默退化成放行。
    修复方向是 **fail-CLOSED**（与 PostToolUse 各门的 fail-OPEN 相反，理由见 stop_gut_check 里的注释）。"""

    GD = " M godot/core/rng_service.gd\n"

    def test_gut_timeout_is_fail_closed(self):
        rc, err, _ = _run_stop(self.GD, gut=subprocess.TimeoutExpired("godot", sg.GUT_TIMEOUT_SEC))
        self.assertEqual(rc, 2, "GUT 超时必须按未通过处理 —— 超时 = 无法证明测试是绿的")
        self.assertIn("超时", err)

    def test_gut_uses_the_module_timeout_constant(self):
        _, _, calls = _run_stop(self.GD)
        gut_kw = calls[-1][1]
        self.assertEqual(gut_kw.get("timeout"), sg.GUT_TIMEOUT_SEC)

    def test_gut_uses_isolated_user_data(self):
        _, _, calls = _run_stop(self.GD)
        gut_env = calls[-1][1].get("env")
        self.assertIsInstance(gut_env, dict)
        self.assertIn("jianghu-gut-", gut_env["APPDATA"])
        self.assertIn("jianghu-gut-", gut_env["GODOT_USER_DATA_DIR"])
        self.assertNotEqual(gut_env.get("APPDATA"), os.environ.get("APPDATA"))

    def test_gut_timeout_strictly_below_stop_hook_timeout(self):
        """**只读** .claude/settings.json（那是用户配置，本棒不改）：子进程 timeout 必须严格更小，
        否则 harness 先超时杀掉 hook，fail-closed 的返回码根本没机会被写出来。"""
        settings = json.loads((ROOT / ".claude" / "settings.json").read_text(encoding="utf-8"))
        hooks = [h for group in settings.get("hooks", {}).get("Stop", [])
                 for h in group.get("hooks", []) if "stop_gut_check.py" in h.get("command", "")]
        self.assertTrue(hooks, "settings.json 的 Stop hook 里找不到 stop_gut_check.py")
        for h in hooks:
            outer = h.get("timeout")
            self.assertIsInstance(outer, int, "Stop hook 未显式配 timeout，无法保证不等式")
            self.assertLess(sg.GUT_TIMEOUT_SEC, outer,
                            f"GUT 子进程 timeout({sg.GUT_TIMEOUT_SEC}s) 必须严格小于 "
                            f"Stop hook 自身 timeout({outer}s)，否则超时时静默 fail-open")

    def test_gut_green_passes(self):
        rc, _, _ = _run_stop(self.GD, gut=FakeResult(0, stdout="All tests passed\n"))
        self.assertEqual(rc, 0)

    def test_gut_red_blocks(self):
        rc, err, _ = _run_stop(self.GD, gut=FakeResult(1, stdout="1 failing: test_foo\n"))
        self.assertEqual(rc, 2)
        self.assertIn("test_foo", err)

    def test_gut_missing_summary_line_blocks(self):
        """exit 0 但没打 "All tests passed"（GUT 自己崩在半路）同样按红处理。"""
        rc, _, _ = _run_stop(self.GD, gut=FakeResult(0, stdout="SCRIPT ERROR: ...\n"))
        self.assertEqual(rc, 2)

    def test_cleanup_failure_cannot_mask_timeout(self):
        with mock.patch.object(sg.shutil, "rmtree", side_effect=OSError("busy")):
            rc, err, _ = _run_stop(self.GD, gut=subprocess.TimeoutExpired("godot", sg.GUT_TIMEOUT_SEC))
        self.assertEqual(rc, 2)
        self.assertIn("清理失败", err)
        self.assertIn("超时", err)

    def test_cleanup_failure_cannot_mask_red_or_missing_summary(self):
        with mock.patch.object(sg.shutil, "rmtree", side_effect=OSError("busy")):
            red_rc, red_err, _ = _run_stop(self.GD, gut=FakeResult(1, stdout="1 failing\n"))
            summary_rc, summary_err, _ = _run_stop(self.GD, gut=FakeResult(0, stdout="SCRIPT ERROR\n"))
        self.assertEqual(red_rc, 2)
        self.assertEqual(summary_rc, 2)
        self.assertIn("清理失败", red_err)
        self.assertIn("清理失败", summary_err)

    def test_spawn_failure_fails_open(self):
        """起不来（OSError）与「PATH 里没有 godot」同性质：环境问题，不该卡死会话。"""
        rc, err, _ = _run_stop(self.GD, gut=OSError("shim 损坏"))
        self.assertEqual(rc, 0)
        self.assertIn("无法执行", err)

    def test_missing_godot_passes(self):
        rc, _, calls = _run_stop(self.GD, godot=None)
        self.assertEqual(rc, 0)
        self.assertEqual(len(calls), 1, "没有 godot 时不该起 GUT 子进程")

    def test_stop_hook_active_short_circuits(self):
        """熔断：这正是 fail-closed 在此处安全的前提 —— 最坏是多一次往返，不是卡死。"""
        rc, _, calls = _run_stop(self.GD, gut=subprocess.TimeoutExpired("godot", 150),
                                 payload={"stop_hook_active": True})
        self.assertEqual(rc, 0)
        self.assertEqual(calls, [])


class TestStopHookGutTriggerDetection(unittest.TestCase):
    """G2 失效面②③：`.tscn`/`project.godot` 不触发 GUT；`.gd` 判定漏掉 quotepath 引号包裹。"""

    def test_quoted_non_ascii_gd_still_detected(self):
        """core.quotepath 默认 true → 含非 ASCII 的路径被整体加引号 + 八进制转义。
        实测样本（`git status --porcelain`）：`?? "tools/hooks/\\344\\270\\264...\\.gd"`。
        修复前 `line.rstrip().endswith(".gd")` 对它恒 False → 中文命名的 .gd 改动漏检。"""
        for line in (
            r'?? "tools/hooks/\344\270\264\346\227\266\346\216\242\351\222\210.gd"',
            r' M "godot/labs/skeleton_lab/\346\265\213\350\257\225.gd"',
            r'?? "godot/labs/skeleton_lab/screens/\344\270\226\347\225\214.tscn"',
        ):
            self.assertTrue(sg.has_gut_trigger_changes(line), line)

    def test_scene_and_project_config_trigger_gut(self):
        for line in (
            " M godot/labs/skeleton_lab/screens/world_screen.tscn",
            "?? godot/labs/skeleton_lab/screens/new_screen.tscn",
            " M godot/project.godot",
            "R  godot/labs/a/old.tscn -> godot/labs/a/new.tscn",
        ):
            self.assertTrue(sg.has_gut_trigger_changes(line), line)

    def test_plain_gd_still_detected(self):
        self.assertTrue(sg.has_gut_trigger_changes(" M godot/core/rng_service.gd"))
        self.assertTrue(sg.has_gut_trigger_changes("?? godot/tests/unit/test_x.gd\n M README.md"))

    def test_unrelated_changes_dont_trigger(self):
        out = (" M README.md\n M docs/EXEC_PLAN.md\n?? tools/hooks/post_gd_check.py\n"
               " M godot/labs/loot_lab/data/items/x.json\n M godot/core/foo.gd.uid\n"
               " M tools/fakeproject.godot\n")  # 后缀带前导 `/`，不该被 xxxproject.godot 误中
        self.assertFalse(sg.has_gut_trigger_changes(out))
        self.assertFalse(sg.has_gut_trigger_changes(""))


class TestStopHookDataDetection(unittest.TestCase):
    def test_detects_data_json_changes(self):
        for line in (
            " M godot/labs/loot_lab/data/loot/market_common.json",
            "?? godot/labs/loot_lab/data/items/new_item.json",
            "A  godot/data/tags/tag_registry.json",
            'R  godot/labs/combat_lab/data/skills/a.json -> godot/labs/combat_lab/data/skills/b.json',
            ' M "godot/labs/combat_lab/data/skills/a.json"',
        ):
            self.assertTrue(sg.has_data_json_changes(line), line)

    def test_ignores_unrelated_changes(self):
        out = " M godot/core/rng_service.gd\n M README.md\n?? tools/hooks/post_gd_check.py\n M .claude/settings.json\n"
        self.assertFalse(sg.has_data_json_changes(out))
        self.assertFalse(sg.has_data_json_changes(""))

    def test_content_gate_shared_with_post_hook(self):
        """单一权威：Stop 门用的就是 PostToolUse 那份实现（含 fail-open 语义）。"""
        self.assertIs(sg.run_content_gate, pg.run_content_gate)

    def test_godot_path_shared_with_post_hook(self):
        """godot 定位同样只有一份（G2 把它下沉到 post_gd_check，场景门与 GUT 门共用）。"""
        self.assertIs(sg.godot_path, pg.godot_path)


if __name__ == "__main__":
    unittest.main(verbosity=2)
