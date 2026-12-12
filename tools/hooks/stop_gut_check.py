"""Stop hook: 会话停止前，按未提交改动的类型补跑对应的门。

· 有未提交的**内容 JSON** 改动                     → 跑一次内容 linter（tools/check_content.py，P3 加）。
· 有未提交的 `.gd` / `.tscn` / `project.godot` 改动 → 跑 GUT 快速单测（后两者 G2 加，见 GUT_TRIGGER_SUFFIXES）。

失败 exit 2 —— 阻断停止并把输出喂回 Claude（"测试红 = 任务未完成"的机制化）。
防循环：stop_hook_active 为真（本次停止已是上一轮 Stop 反馈的处理结果）时直接放行。
两类改动都没有时跳过（不为纯文档/对话回合付 Godot 启动成本）。
"""
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# 同 post_gd_check.py：Windows 默认 GBK 会解码崩溃，全部子进程 I/O 钉死 UTF-8。
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")

# 内容门 + stdin 读取 + godot 定位都与 PostToolUse 用**同一份实现**，不复制第二权威。
# 导入失败（hook 文件被改坏等）不该让会话卡死 → 降级为「没有内容门 / 空 payload / 找不到 godot」。
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
try:
    from post_gd_check import godot_path, read_payload, run_content_gate
except Exception:  # noqa: BLE001
    godot_path = read_payload = run_content_gate = None

# GUT 子进程超时。**必须严格小于 .claude/settings.json 里 Stop hook 自身的 timeout**（当前 420s）：
# 一旦跨过阈值，harness 会先杀掉本进程 —— 退出码不是 2 → 「测试红 = 任务未完成」静默退化成放行，
# 与 P3 抓到的 UnicodeDecodeError 是同一形状的静默失效（门活着，但恒放行）。
# 2026-08-30 实测全量 GUT ≈ 245s / 2726 条；360s 留约 1.47x 余量，同时给 hook
# 自身留 60s 打印诊断并交还控制权。
# 该不等式由 tools/tests/test_hooks.py 读 .claude/settings.json 断言（只读，不改用户配置）。
GUT_TIMEOUT_SEC = 360

# 触发 GUT 的改动后缀。`.tscn` 与 `project.godot` 是 G2 补的 —— 此前**零触发**：
#   · `.tscn`：唯一「改不出编译错误、却能在 `_ready` 直接崩」的东西（`%UniqueName` 解析失败）。
#     GUT 真的兜得住：tests/unit/test_skeleton_main.gd preload 并 instantiate 了 main.tscn / menu_screen.tscn。
#   · `project.godot`：autoload / run/main_scene / 渲染基准改错同样静默，而 test_skeleton_main 有断言。
# `/project.godot` 带前导斜杠，避免匹配到某个叫 `xxxproject.godot` 的文件；
# 宁可宽（偶尔多跑一次 GUT）也不漏 —— 漏的代价是「绿是假的」。
GUT_TRIGGER_SUFFIXES = (".gd", ".tscn", "/project.godot")


def _run_gut(godot: str):
    """在一次性用户目录里跑 GUT；清理失败只能告警，绝不能覆盖测试结论。

    ``subprocess.run`` 的超时/启动异常原样向上抛，让 main 保持既有 fail-closed/
    fail-open 分界。若 finally 里的删除也失败，吞掉的只能是删除异常，不能把原始
    TimeoutExpired、红测结果或缺 summary 的结果替换成环境故障放行。
    """
    user_data = tempfile.mkdtemp(prefix="jianghu-gut-")
    try:
        gut_env = os.environ.copy()
        gut_env["APPDATA"] = os.path.join(user_data, "appdata")
        gut_env["GODOT_USER_DATA_DIR"] = os.path.join(user_data, "godot-user")
        return subprocess.run(
            [godot, "--headless", "--path", "godot",
             "-s", "res://addons/gut/gut_cmdln.gd", "-gdir=res://tests/unit", "-gexit"],
            capture_output=True, encoding="utf-8", errors="replace", cwd=ROOT,
            timeout=GUT_TIMEOUT_SEC, env=gut_env,
        )
    finally:
        try:
            shutil.rmtree(user_data)
        except Exception as cleanup_error:  # noqa: BLE001
            sys.stderr.write(f"[hook:gut] 临时用户目录清理失败（不改变测试结论）：{cleanup_error}\n")


def porcelain_paths(status_out: str):
    """逐行产出 `git status --porcelain` 的**去引号**路径尾段。

    **G2 修的第三个静默失效面**：core.quotepath 默认为 true，含非 ASCII 的路径会被整体加双引号
    并把字节做八进制转义 —— 实测 `?? "tools/hooks/\\344\\270\\264\\346\\227\\266\\346\\216\\242\\351\\222\\210.gd"`。
    原来 `.gd` 判定是裸的 `line.rstrip().endswith(".gd")`，引号一包就恒 False，
    于是**中文命名的 .gd 改动直接漏检**（而同文件的 has_data_json_changes 早已 rstrip('"')，是双标）。
    porcelain 的路径恒用 `/` 分隔且相对仓库根，故去掉尾引号后按后缀判断即可；
    对状态前缀（` M` / `??` / `A `）与重命名箭头（`R  old -> new`，取新路径）都免疫。
    """
    for line in status_out.splitlines():
        yield line.rstrip().rstrip('"')


def has_data_json_changes(status_out: str) -> bool:
    """输出里是否有未提交的内容 JSON 改动。

    判定口径与 post_gd_check.is_content_json 对齐（godot/ 下、含 data/ 目录段的 .json）；
    这里宁可宽（多跑一次 0.13s 的全量扫）也不漏。
    """
    for s in porcelain_paths(status_out):
        if s.endswith(".json") and "godot/" in s and "/data/" in s:
            return True
    return False


def has_gut_trigger_changes(status_out: str) -> bool:
    """输出里是否有会让 GUT 结果改变的未提交改动（见 GUT_TRIGGER_SUFFIXES）。"""
    return any(s.endswith(GUT_TRIGGER_SUFFIXES) for s in porcelain_paths(status_out))


def main() -> int:
    payload = read_payload() if read_payload else {}
    if payload.get("stop_hook_active"):
        return 0
    status = subprocess.run(
        ["git", "status", "--porcelain"], capture_output=True,
        encoding="utf-8", errors="replace", cwd=ROOT,
    )
    rc = 0
    # 内容门先跑（毫秒级、不需要 godot）；红了也继续跑 GUT，一次把两类问题都喂回去。
    if run_content_gate is not None and has_data_json_changes(status.stdout or ""):
        if run_content_gate() != 0:
            rc = 2
    if not has_gut_trigger_changes(status.stdout or ""):
        return rc
    godot = godot_path() if godot_path else None
    if not godot:
        return rc  # 环境缺 godot 不该卡死会话；编译门 hook 会以同样方式失败并暴露问题
    try:
        # 每次 GUT 使用独立用户目录。并发任务若共享 %APPDATA%/Godot，会互相读到临时存档，
        # 造成 save/cold-reload 用例顺序相关的假红；临时目录随本次 hook 自动回收。
        result = _run_gut(godot)
    except subprocess.TimeoutExpired:
        # ⚠️ 这里是 fail-CLOSED（返回 2 = 阻断），和 PostToolUse 各门的 fail-OPEN **方向相反**。
        # 不是笔误，两条分界线是这么划的：
        #  ① 证据不同。超时 = 「不知道测试是否通过」。本门的**全部作用**就是断言「测试绿」，
        #     把「不知道」当「绿」正是 P3 那类静默失效（门活着、恒放行）。而 PostToolUse 的
        #     fail-open 针对的是「门自身崩了」——那时它对被改代码**没有任何证据**，硬拦只是自伤。
        #  ② 死锁风险不同。内容门跑在每一次 Edit/Write 后且**无熔断**：一旦恒红，连「修好这个门」
        #     的那次编辑本身都被挡（tag_registry 写坏 → 每次编辑都阻断的经典死锁）。
        #     本门有熔断：函数开头 stop_hook_active 为真即放行，所以最坏情况是**多一次往返**而非卡死；
        #     且 Stop hook 不阻止任何编辑，Claude 拿到反馈后照样能改文件、能手动跑 GUT。
        sys.stderr.write(
            f"[hook:gut] 单测**超时**（{GUT_TIMEOUT_SEC}s 内未跑完，存在未提交的 .gd/.tscn/project.godot 改动）。\n"
            "超时 = 无法证明测试是绿的，按未通过处理（fail-closed）。请手动跑：\n"
            "  godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit\n"
            "若确认套件本身已变慢，请调大 stop_gut_check.GUT_TIMEOUT_SEC，"
            "并同步调大 .claude/settings.json 里 Stop hook 的 timeout（须保持前者严格更小）。\n")
        return 2
    except Exception as e:  # noqa: BLE001
        # 起不来（godot shim 损坏 / OSError）与上面 `if not godot` 同性质：环境问题，不该卡死会话。
        sys.stderr.write(f"[hook:gut] 跳过（无法执行：{e}）\n")
        return rc
    output = (result.stdout or "") + (result.stderr or "")
    if result.returncode != 0 or "All tests passed" not in output:
        sys.stderr.write(
            "[hook:gut] 单测未通过（存在未提交的 .gd/.tscn/project.godot 改动）：\n" + output[-2500:])
        return 2
    return rc


if __name__ == "__main__":
    sys.exit(main())
