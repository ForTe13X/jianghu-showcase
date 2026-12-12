"""PostToolUse hook: Edit/Write 落地后，按被改文件的类型跑对应的门。

· `.gd`            → 三道单文件门：全局随机守卫（tools/check_rng.py）+ 跨 lab 边界门
                     （tools/check_lab_boundary.py）+ 编译门（tools/check_gd.py）。
· 内容 `.json`     → 内容 linter（tools/check_content.py，P3 加）。判定见 is_content_json。
· `.tscn`          → 场景门（G2 加）：真加载并跑两帧，抓 `_ready` 崩溃。判定见 is_scene。
· `project.godot`  → 工程配置门（tools/check_project.py，G2 加）。判定见 is_project_config。
· 其他文件         → 直接放行。

任一门失败 exit 2 —— stderr 作为阻断式反馈喂回给 Claude，迫使其先修再继续。
非目标文件、stdin 异常一律放行（hook 不该误伤正常流程）。

**本文件里所有「门自身跑不起来」的路径一律 fail-OPEN**（放行 + stderr 留一行告警）。
理由见 run_content_gate 的 docstring：PostToolUse 在**每一次 Edit/Write 后**都跑且**无熔断**，
恒红 = 所有 session 都编辑不了文件，连「修好这个门」的那次编辑也被挡。
对照：Stop hook 的 GUT 超时是 fail-CLOSED，理由见 stop_gut_check.main 里的注释——两者不矛盾。
"""
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GODOT_PROJ = os.path.join(ROOT, "godot")

# Windows 控制台默认 GBK；子进程（godot/check_gd/check_rng）输出是 UTF-8，必须显式指定，
# 否则 reader 线程 UnicodeDecodeError 会吞掉全部捕获输出（pipe-test 实测踩过）。
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")

# (脚本, 失败标签)——check_rng/check_lab_boundary 先跑（纯 Python，毫秒级，不需要 godot），编译门后跑。
GATES = [
    ("check_rng.py", "check_rng 全局随机守卫"),
    ("check_lab_boundary.py", "check_lab_boundary 跨 lab 边界门"),
    ("check_gd.py", "check_gd 编译门"),
]

# 内容门（P3）。check_content.py **没有单文件模式**，只能全量扫——实测 205 个内容文件 0.13s，
# 相对一次 Edit 可忽略；且全量本就更对：一处坏引用可能由「改引用方」或「改被引用方」任一侧引入，
# 单文件模式反而漏掉后者（例：删掉某个 item.json 会让引用它的掉表悬空，而被改的是 item 那侧）。
CONTENT_GATE = ("check_content.py", "check_content 内容 linter")
# check_content 正常跑完**必定**打这行汇总（`check_content: 扫描 N 个内容文件,M 处违规`）。
# 它是「真违规（exit 1）」与「门自身崩了（traceback 也是 exit 1）」的区分信号，见 run_content_gate。
CONTENT_OK_MARKER = "check_content:"
CONTENT_MAX_CHARS = 4000  # 违规输出上限（改坏 tag_registry 可产出上百条 R3，别刷屏）

# 工程配置门（G2）。同样是全量（check_project 只看 godot/project.godot 一个文件）。
PROJECT_GATE = ("check_project.py", "check_project 工程配置门")
PROJECT_OK_MARKER = "check_project:"  # 正常跑完必打 `check_project: 校验 N 项,M 项不符`

# 场景门（G2）。`.tscn` 是**唯一「改不出编译错误、却能在 `_ready` 直接崩」**的东西：
# `%UniqueName` 解析失败、ext_resource 指向已删脚本 —— check_gd 只看 .gd 语法，看不见；
# `--import` 也看不见（实测 2026-07-26：坏 .tscn 在 `--import --quit` 下仍 exit 0 且零 ERROR）。
# 实测唯一能抓到的办法：把场景当主场景真加载并跑两帧。
#   · 坏 ext_resource     → `Parse Error: [ext_resource] referenced non-existent resource`
#   · `%MissingLabel`     → `Node not found: "%MissingLabel"` + GDScript backtrace
# 成本实测 0.3–0.7s/场景，四个真实场景零噪声（main / battle / menu / world）。
SCENE_PROBE_FRAMES = "2"
SCENE_PROBE_TIMEOUT_SEC = 90
# **场景探针的退出码恒为 0**（实测：上面两种坏法都 exit 0），故判据只能是输出里的 ERROR 行。
# 子串匹配同时覆盖 `ERROR:` / `SCRIPT ERROR:` / `USER ERROR:`。
SCENE_ERROR_MARKER = "ERROR:"
SCENE_MAX_CHARS = 4000
SCENE_SKIP_DIRS = {"addons", ".godot"}  # 第三方（GUT 等）与引擎缓存，不作为门禁对象


def read_payload():
    """读 hook 的 stdin JSON payload。**必须显式按 UTF-8 解码**，不能靠 `json.load(sys.stdin)`。

    P3 实测抓到的**既存静默失效**（2026-07-26）：Claude Code 送来的 payload 是 UTF-8，而 Windows 上
    管道 stdin 默认按 locale 解码（本机 `sys.stdin.encoding == 'gbk'`）。payload 里只要出现一个非
    ASCII 字符——本仓库的中文注释 / `display_name` / Edit 的 `old_string`·`new_string` 几乎必然带——
    `json.load` 就抛 UnicodeDecodeError，被 `except: return 0` 吞成「放行」，**整道 hook 静默失效**。
    对照实验：同一个 `.gd` 语法错误，纯 ASCII 内容 → 编译门正常拦下；内容里加一个中文字 → 完全不触发。
    即这半年里凡是带中文的改动都没过门。走 `sys.stdin.buffer` 显式解码，绕开 locale。
    """
    try:
        stream = getattr(sys.stdin, "buffer", None)
        raw = stream.read() if stream is not None else sys.stdin.read()
    except Exception:  # noqa: BLE001 —— 读不到 stdin 就当没有 payload（放行）
        return {}
    if isinstance(raw, bytes):
        raw = raw.decode("utf-8", errors="replace")
    try:
        payload = json.loads(raw)
    except Exception:  # noqa: BLE001
        return {}
    return payload if isinstance(payload, dict) else {}


def godot_path():
    """返回可等待且会转发输出的 Godot 命令。找不到返回 None —— 调用方一律 fail-open。

    Windows 官方压缩包同时带 GUI 与 ``*_console.exe``。GUI 版本从 hook 启动时会立刻返回，
    既没有测试输出也无法等待真实运行结束；若 PATH 命中 GUI exe，优先提升为同目录控制台版本。
    ``GODOT_BIN`` 是显式覆盖，供没有 PATH shim 的自动化环境使用。

    stop_gut_check 直接 import 本函数（不复制第二权威）。
    """
    override = os.environ.get("GODOT_BIN")
    if override:
        return override if os.path.isfile(override) else None

    for candidate in ("godot.exe", "godot.cmd", "godot"):
        found = shutil.which(candidate)
        if found:
            if os.name == "nt" and found.lower().endswith(".exe") \
                    and not found.lower().endswith("_console.exe"):
                exe = Path(found)
                exact_console = exe.with_name(exe.stem + "_console.exe")
                if exact_console.is_file():
                    return str(exact_console)
                consoles = sorted(exe.parent.glob("Godot*_console.exe"))
                if len(consoles) == 1:
                    return str(consoles[0])
                # 不能把未知 GUI exe 当成可等待的控制台进程。继续找后面的
                # godot.cmd / godot shim；若也没有，调用方按既有语义处理 None。
                continue
            return found
    return None


def _repo_parts(file_path: str) -> list[str]:
    """把路径转成**相对仓库根**的小写路径段列表；空路径 / 仓库外 / 跨盘符一律返回 []。"""
    if not file_path:
        return []
    try:
        rel = os.path.relpath(os.path.abspath(file_path), ROOT)
    except ValueError:  # Windows 跨盘符 → 必不在仓库内
        return []
    parts = [p.lower() for p in rel.replace("\\", "/").split("/")]
    return parts if parts and parts[0] != ".." else []  # 仓库外时首段是 ".."


def is_content_json(file_path: str) -> bool:
    """内容 JSON = **仓库内** `godot/` 下、路径含 `data/` 目录段的 `*.json`。

    这正好是 check_content 的全部输入权威：
      · `godot/labs/<lab>/data/<内容集>/*.json`  内容 def（skills/loadouts/items/loot/tiles/…）
      · `godot/labs/<lab>/data/schemas/*.json`   lint 段权威（改它 = 改全部规则）
      · `godot/labs/<lab>/data/registries/*.json` R5 闭集词库
      · `godot/data/tags/tag_registry.json`      R3 tag 权威
    仓库外路径（scratchpad 临时文件、跨盘符）与 `godot/` 外的 JSON（`.claude/settings.json`、
    `tools/*.json`…）一律 False —— 内容门对它们无话可说。
    """
    if not file_path.lower().endswith(".json"):
        return False
    parts = _repo_parts(file_path)
    if len(parts) < 2 or parts[0] != "godot":
        return False
    return "data" in parts[1:-1]  # 掐头（godot）去尾（文件名）后须有 data 目录段


def is_scene(file_path: str) -> bool:
    """场景 = **仓库内** `godot/` 工程下的 `*.tscn`，且不在 addons/（第三方）或 .godot/（缓存）里。

    与 check_gd 的 SKIP_DIR_NAMES 同口径 —— 门禁只对本工程自己的场景负责。
    """
    if not file_path.lower().endswith(".tscn"):
        return False
    parts = _repo_parts(file_path)
    if len(parts) < 2 or parts[0] != "godot":
        return False
    return not (SCENE_SKIP_DIRS & set(parts[1:-1]))


def is_project_config(file_path: str) -> bool:
    """工程配置 = 仓库内的 `godot/project.godot`（ADR-0001 各项基准的唯一事实源）。"""
    return _repo_parts(file_path) == ["godot", "project.godot"]


def run_file_gates(file_path: str) -> int:
    """`.gd` 三道单文件门（P3 前的原始行为，逐字未变）。任一红 → 2。"""
    rc = 0
    for script, label in GATES:
        result = subprocess.run(
            [sys.executable, os.path.join(ROOT, "tools", script), file_path],
            capture_output=True, encoding="utf-8", errors="replace", cwd=ROOT, timeout=120,
        )
        if result.returncode != 0:
            sys.stderr.write(f"[hook:{label}] 未通过：\n" + (result.stdout or "") + (result.stderr or ""))
            rc = 2
    return rc


def _run_python_gate(script: str, label: str, ok_marker: str, timeout: int, max_chars: int) -> int:
    """跑一道全量 Python 门。返回 2 = 确认有违规；0 = 通过 **或门自身出错**（fail-open）。

    **为什么异常路径是 fail-open（放行）而不是阻断**：这道 hook 在每一次 Edit/Write 之后都跑，
    若因 linter 自身崩溃/超时/解释器缺失就 exit 2，等于把**所有** session 的编辑一起卡死，
    且卡死状态下连「修 linter」这个动作本身都做不了（改 .py 不触发内容门，但改坏 JSON 权威会——
    典型死锁：tag_registry 写坏 → JSON 解析崩 → 每次编辑都阻断）。
    真违规有确定性信号：门正常跑完必打 ok_marker 汇总行。
    缺该行 = 脚本自己出的事 → 只在 stderr 留一行告警并放行（手动门/Stop 门仍会抓到）。
    """
    try:
        result = subprocess.run(
            [sys.executable, os.path.join(ROOT, "tools", script)],
            capture_output=True, encoding="utf-8", errors="replace", cwd=ROOT, timeout=timeout,
        )
    except Exception as e:  # noqa: BLE001 —— 超时/找不到解释器/OSError 都不该卡死编辑
        sys.stderr.write(f"[hook:{label}] 跳过（无法执行：{e}）\n")
        return 0
    if result.returncode == 0:
        return 0
    out = (result.stdout or "") + (result.stderr or "")
    if ok_marker not in out:
        sys.stderr.write(f"[hook:{label}] 跳过（门自身异常，exit {result.returncode}）：\n" + out[-max_chars:])
        return 0
    if len(out) > max_chars:
        out = "（输出过长，只显示末尾）\n" + out[-max_chars:]
    sys.stderr.write(f"[hook:{label}] 未通过：\n" + out)
    return 2


def run_content_gate() -> int:
    """跑全量内容 linter（fail-open 语义见 _run_python_gate）。Stop hook 也直接用这一份。"""
    script, label = CONTENT_GATE
    return _run_python_gate(script, label, CONTENT_OK_MARKER, 60, CONTENT_MAX_CHARS)


def run_project_gate() -> int:
    """跑工程配置门（G2）。project.godot 是 640x360 / gl_compatibility 等基准的唯一事实源，
    被"顺手"改掉不会报任何错、却会静默偏离全部像素与布局假设 —— 而它此前**零触发**。"""
    script, label = PROJECT_GATE
    return _run_python_gate(script, label, PROJECT_OK_MARKER, 60, CONTENT_MAX_CHARS)


def run_scene_gate(file_path: str) -> int:
    """把 `.tscn` 当主场景真加载并跑两帧，抓 `_ready` 期崩溃（G2）。返回 2 = 有 ERROR。

    为什么必须真跑：见 SCENE_* 常量上方的注释 —— 编译门与 `--import` 对坏场景**都是瞎的**，
    而 `.tscn` 正是唯一「改不出编译错误、却能在 `_ready` 直接崩」的东西。
    环境问题（无 godot / 超时 / 起不来）一律 fail-open，理由同 _run_python_gate。
    """
    if not os.path.isfile(os.path.abspath(file_path)):
        return 0  # 删除/改名 —— 与 check_gd 的 SKIP 同口径，不算失败
    try:
        rel = os.path.relpath(os.path.abspath(file_path), GODOT_PROJ)
    except ValueError:
        return 0
    res = "res://" + rel.replace("\\", "/")
    godot = godot_path()
    if not godot:
        sys.stderr.write("[hook:场景门] 跳过（PATH 里找不到 godot，见 ADR-0001）\n")
        return 0
    try:
        result = subprocess.run(
            [godot, "--headless", "--path", GODOT_PROJ, "--quit-after", SCENE_PROBE_FRAMES, res],
            capture_output=True, encoding="utf-8", errors="replace", cwd=ROOT,
            timeout=SCENE_PROBE_TIMEOUT_SEC,
        )
    except Exception as e:  # noqa: BLE001
        sys.stderr.write(f"[hook:场景门] 跳过（无法执行：{e}）\n")
        return 0
    out = (result.stdout or "") + (result.stderr or "")
    bad = [ln for ln in out.splitlines() if SCENE_ERROR_MARKER in ln]
    if not bad:
        return 0
    sys.stderr.write(
        f"[hook:场景门] {res} 加载/`_ready` 期报错（{len(bad)} 条 ERROR）"
        "—— 编译门看不见这类问题：\n" + out[-SCENE_MAX_CHARS:])
    return 2


def main() -> int:
    payload = read_payload()
    file_path = ((payload.get("tool_input") or {}).get("file_path")) or ""
    if file_path.lower().endswith(".gd"):
        return run_file_gates(file_path)
    if is_content_json(file_path):
        return run_content_gate()
    if is_scene(file_path):
        return run_scene_gate(file_path)
    if is_project_config(file_path):
        return run_project_gate()
    return 0


if __name__ == "__main__":
    sys.exit(main())
