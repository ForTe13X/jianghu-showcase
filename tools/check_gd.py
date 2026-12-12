#!/usr/bin/env python3
"""GDScript 编译门:对 godot/ 下的 .gd 逐文件跑 `godot --check-only`(parse + analyze)。

用法:
    python tools/check_gd.py                 # 检查全部 .gd(跳过 .godot / addons / 含 .gdignore 的目录)
    python tools/check_gd.py <file ...>      # 只检查指定文件(hook 用;绝对路径或仓库相对路径均可)
    python tools/check_gd.py --no-import ... # 跳过前置的 --import 类缓存刷新(快,但见下)

exit 0 = 全绿(SKIP 不算失败);exit 1 = 任一文件解析失败(打印该文件的 godot 输出)。

背景(实测 Godot 4.6.2,2026-07-03):
- `--import` 对含语法错误的脚本沉默通过(exit 0、无 SCRIPT ERROR,含 class_name 的坏脚本也一样),
  不能当编译门;真编译门是每文件 `--check-only -s res://<path>`,坏脚本 exit 1 并打印 Parse Error。
- 但 `--check-only` 解析跨文件 class_name 引用靠 .godot/global_script_class_cache.cfg,
  只有 `--import` 会刷新它——新增/改名 class_name 后不刷新会对正确代码误报
  "Identifier not declared"。所以本工具默认先跑一次 `--import --quit` 再检查;
  `--no-import` 可跳过(确定没动 class_name 时)。
- 参数模式对不存在的文件(删除/改名)和门禁不覆盖的目录(.godot/addons/.gdignore)打印 SKIP,
  不算失败——否则 PostToolUse hook 在删文件、改 addons 时会误报红。
"""

import shutil
import subprocess
import sys
from pathlib import Path

# Windows 管道下默认 GBK,中文输出会乱码
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO = Path(__file__).resolve().parent.parent
GODOT_PROJ = REPO / "godot"
SKIP_DIR_NAMES = {".godot", "addons"}  # addons = 第三方(GUT 等),不作为门禁对象


def find_godot() -> str:
    exe = shutil.which("godot")
    if not exe:
        sys.exit("check_gd: 找不到 `godot`(PATH 里应有 shim,见 ADR-0001)")
    return exe


def run_godot(godot: str, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [godot, "--headless", "--path", str(GODOT_PROJ), *args],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )


def ignore_reason(f: Path) -> str | None:
    """f 已 resolve 且在 GODOT_PROJ 内;返回忽略原因,不忽略返回 None。"""
    d = GODOT_PROJ
    for part in f.relative_to(GODOT_PROJ).parts[:-1]:
        if part in SKIP_DIR_NAMES:
            return f"{part}/ 下,门禁不覆盖"
        d = d / part
        if (d / ".gdignore").exists():
            return ".gdignore 目录,门禁不覆盖"
    return None


def discover() -> list[Path]:
    found: list[Path] = []
    pending = [GODOT_PROJ]
    while pending:
        d = pending.pop()
        if d.name in SKIP_DIR_NAMES or (d / ".gdignore").exists():
            continue
        for child in sorted(d.iterdir()):
            if child.is_dir():
                pending.append(child)
            elif child.suffix == ".gd":
                found.append(child)
    return found


def main() -> int:
    godot = find_godot()
    argv = [a for a in sys.argv[1:] if a != "--no-import"]
    do_import = "--no-import" not in sys.argv[1:]

    checks: list[Path] = []
    failures = 0
    if argv:
        for a in argv:
            f = (Path(a) if Path(a).is_absolute() else REPO / a).resolve()
            try:
                rel = f.relative_to(GODOT_PROJ).as_posix()
            except ValueError:
                print(f"  FAIL  {a}(不在 godot/ 工程内)")
                failures += 1
                continue
            if not f.is_file():
                print(f"  SKIP  res://{rel}(文件不存在,可能已删除/改名)")
            elif reason := ignore_reason(f):
                print(f"  SKIP  res://{rel}({reason})")
            else:
                checks.append(f)
    else:
        checks = discover()

    if not checks and failures == 0:
        print("check_gd: 没有需要检查的 .gd 文件,视为绿")
        return 0

    if do_import and checks:
        # 刷新全局类缓存,避免跨文件 class_name 误报(见 docstring)
        proc = run_godot(godot, "--import", "--quit")
        if proc.returncode != 0:
            print(f"check_gd: 警告:--import 刷新类缓存 exit {proc.returncode},继续检查")

    for f in checks:
        res = "res://" + f.relative_to(GODOT_PROJ).as_posix()
        proc = run_godot(godot, "--check-only", "-s", res)
        if proc.returncode == 0:
            print(f"  OK    {res}")
        else:
            failures += 1
            print(f"  FAIL  {res}")
            for line in (proc.stdout + proc.stderr).splitlines():
                if line.strip():
                    print(f"        {line}")
    print(f"check_gd: 检查 {len(checks)} 个文件,{failures} 个失败")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
