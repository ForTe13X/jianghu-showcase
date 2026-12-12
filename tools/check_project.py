#!/usr/bin/env python3
"""工程配置门:校验 ADR-0001 基准及 ADR-0020 实时优先入口。

用法:
    python tools/check_project.py                 # 校验 godot/project.godot
    python tools/check_project.py <project.godot>  # 校验指定文件(自测/CI 用)
    # exit 0 = 全绿;exit 1 = 任一项不符

为什么需要它(而不是靠肉眼):
- project.godot 是 640x360 / gl_compatibility / canvas_items 等基准的唯一事实源
  (ADR-0001)。这些值一旦被编辑器"顺手"改掉(换分辨率试效果、切渲染器)不会报错,
  但会静默偏离所有像素/布局假设。本工具把这些决策变成可跑的断言,防漂移。
- 编译门 check_gd.py 只看 .gd 语法,碰不到 .godot 工程配置;两者互补,都进 RUN_TESTS.md。

解析说明:
- project.godot 是 Godot 自有的 INI 变体:节前有裸键(config_version)、键名含 `/` 和 `.`
  (renderer/rendering_method.mobile)、值可能带引号或是 PackedStringArray(...)。
  Python 的 configparser 会在节前裸键上抛 MissingSectionHeaderError,故手写行解析。
- Godot 的 ProjectSetting 全名 = `<节>/<键>`(如 [display] 下的 window/size/viewport_width
  即 display/window/size/viewport_width),本工具即以该全名为键,和 ProjectSettings.get() 对齐。
"""

import re
import sys
from pathlib import Path

# Windows 管道下默认 GBK,中文输出会乱码(与 check_gd.py 一致)
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO = Path(__file__).resolve().parent.parent
PROJECT_FILE = REPO / "godot" / "project.godot"

# 不锚 `$`:Godot 允许节头后跟行内注释(如 `[display] ; 基准`),锚死会把该节下的键全判"缺失"(假红)。
_SECTION_RE = re.compile(r"^\[([^\]]+)\]")


def parse_project(text: str) -> dict[str, str]:
    """把 project.godot 解析成 {ProjectSetting 全名: 原始值字符串}。"""
    settings: dict[str, str] = {}
    section = ""
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith(";"):
            continue
        m = _SECTION_RE.match(line)
        if m:
            section = m.group(1)
            continue
        if "=" not in line:
            continue
        key, value = line.split("=", 1)
        key, value = key.strip(), value.strip()
        full = f"{section}/{key}" if section else key
        settings[full] = value
    return settings


def _unquote(value: str) -> str:
    if len(value) >= 2 and value[0] == '"' and value[-1] == '"':
        return value[1:-1]
    return value


# 每条 = (ProjectSetting 全名, 校验种类, 期望值, 依据)。改基准须 ADR；入口由 ADR-0020 更新。
CHECKS = [
    ("config_version", "eq_int", 5, "project.godot 配置格式版本(Godot 4.x=5)"),
    ("application/config/name", "eq_str", "Jianghu", "工程名(确认解析到正确文件)"),
    # 没有它,`godot --path godot` 直接起不来(工程无入口)——是"游戏能不能跑"的前提,不只是配置洁癖。
    # 路由资源与真实挂载由 game/launch/tests/smoke_launch.gd 检查。
    # 旧世界仍是显式入口；不得把旧、新两个启动值同时放行而失去默认值约束。
    ("application/run/main_scene", "eq_str", "res://labs/skeleton_lab/main.tscn", "实时优先启动页(ADR-0020)"),
    # 带引号精确 token,不是裸子串:否则 "4.64"/"14.6" 也会误过(引擎版本钉死 4.6,ADR-0001)。
    ("application/config/features", "contains", '"4.6"', "引擎版本钉死 4.6(ADR-0001)"),
    ("display/window/size/viewport_width", "eq_int", 640, "基准分辨率宽 640(ADR-0001)"),
    ("display/window/size/viewport_height", "eq_int", 360, "基准分辨率高 360(ADR-0001)"),
    ("display/window/stretch/mode", "eq_str", "canvas_items", "像素拉伸模式(ADR-0001)"),
    ("rendering/renderer/rendering_method", "eq_str", "gl_compatibility", "桌面渲染后端(ADR-0001)"),
    ("rendering/renderer/rendering_method.mobile", "eq_str", "gl_compatibility", "移动渲染后端一致(ADR-0001)"),
    ("rendering/textures/canvas_textures/default_texture_filter", "eq_int", 0, "像素画最近邻过滤=0(nearest)"),
]


def check_one(settings: dict[str, str], path: str, kind: str, expected) -> str | None:
    """符合返回 None;否则返回一行失败说明。"""
    if path not in settings:
        return f"缺失(期望 {expected})"
    raw = settings[path]
    if kind == "eq_str":
        actual = _unquote(raw)
        return None if actual == expected else f"= {actual!r}(期望 {expected!r})"
    if kind == "eq_int":
        try:
            actual = int(_unquote(raw))
        except ValueError:
            return f"= {raw!r}(期望整数 {expected})"
        return None if actual == expected else f"= {actual}(期望 {expected})"
    if kind == "contains":
        return None if expected in raw else f"= {raw!r}(应含 {expected!r})"
    return f"未知校验种类 {kind}"


def main() -> int:
    target = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else PROJECT_FILE
    if not target.is_file():
        print(f"check_project: 找不到 {target}")
        return 1
    settings = parse_project(target.read_text(encoding="utf-8"))

    failures = 0
    for path, kind, expected, why in CHECKS:
        problem = check_one(settings, path, kind, expected)
        if problem is None:
            print(f"  OK    {path}")
        else:
            failures += 1
            print(f"  FAIL  {path} {problem}  <- {why}")
    print(f"check_project: 校验 {len(CHECKS)} 项,{failures} 项不符")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
