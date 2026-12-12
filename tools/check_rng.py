#!/usr/bin/env python3
r"""全局随机守卫（CLAUDE.md 硬约束 #2 / ADR-0002 §3 的静态门）。

禁止在 godot/core 与 godot/labs（含 tests）里直接调用引擎全局 RNG：
    randi() randf() randi_range() randf_range() randfn() randomize()
    seed() rand_from_seed()          以及数组 .shuffle()
随机只许走 RngService 命名流（RngStream 内部用实例方法 _rng.randi_range(...)，合法）。

用法（与 check_gd.py 一致）：
    python tools/check_rng.py                # 全量扫描
    python tools/check_rng.py <file ...>     # 只扫指定文件（hook 用；绝对或仓库相对路径）

exit 0 = 无违规（SKIP 不算）；exit 1 = 存在违规（打印 文件:行:片段）。

实现要点：
- **全文状态机**先把字符串字面量（单/双/三引号，跨行）与注释（#…）内容抹成空白（保留换行以对齐行号），
  再逐「逻辑行」匹配——本仓库文档风格会在注释/报错串里写 "禁用 randi()"，不剥离必自我误报。
- **续行合并**：以 `\` 结尾的物理行与下一行拼成一逻辑行，堵住 `randi \<换行>()` 的拆分逃逸。
- `_rng.randi_range(` 这类**实例方法调用**（前有 `.`）由负向后顾放行，只抓无接收者的全局调用。
- `func shuffle()` / `func randi()` 等**定义行**（token 前紧跟 `func `）不误报。
- `shuffle_sorted_keys(`（自有确定性洗牌）、`.shuffled(`（Array 非变异版）不被 `\bshuffle\s*\(` 命中。
- 白名单：`core/rng_service.gd`、`core/rng_stream.gd`（RNG 抽象边界本体）+ addons/ + .gdignore 目录。

已知边界（对抗审查确认，静态正则够不到，靠 code review 兜底）：
- **别名/反射**：`var r = randi; r.call()`、`call("randi")`、`Callable(self,"randf").call()` 不报。
- **非 RNG 不确定源**：`Time.get_ticks_usec() % n`、`hash(...)` 等不属「全局 RNG 入口」，本门不拦——
  「过了本门」≠「确定性安全」，那是 review + golden replay 的职责。
"""

import re
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO = Path(__file__).resolve().parent.parent
GODOT_PROJ = REPO / "godot"
SCAN_ROOTS = ["core", "labs", "tests"]  # godot/ 下受本门约束的子树
SKIP_DIR_NAMES = {".godot", "addons"}
WHITELIST = {"core/rng_service.gd", "core/rng_stream.gd"}  # RNG 边界本体（相对 godot/）

# 无接收者的全局 RNG 调用（长名在前，避免被短名抢先匹配）。
_GLOBAL_RAND = re.compile(
    r"(?<![.\w])(rand_from_seed|randi_range|randf_range|randfn|randomize|randi|randf|seed)\s*\("
)
# 数组 .shuffle()（走全局 RNG）；`shuffle_sorted_keys(` / `.shuffled(` 因其后非 `(` 不被命中。
_ARRAY_SHUFFLE = re.compile(r"\bshuffle\s*\(")
# 定义行前缀：token 紧跟 `func `（含 `static func `）→ 是定义不是调用，放行。
_FUNC_DEF = re.compile(r"\bfunc\s+$")


def strip_text(text: str) -> str:
    """把字符串字面量（单/双/三引号，跨行）与 # 注释的内容抹成空白，保留换行以对齐行号。
    返回与原文等行数、仅保留「代码」的文本。"""
    out: list[str] = []
    i, n, state = 0, len(text), None  # state: None|"'"|'"'|"'''"|'\"\"\"'|'#'
    while i < n:
        c = text[i]
        if state == "#":
            if c == "\n":
                state = None
                out.append("\n")
            else:
                out.append(" ")
            i += 1
        elif state in ("'''", '"""'):
            if text[i:i + 3] == state:
                out.append("   ")
                state = None
                i += 3
            else:
                out.append("\n" if c == "\n" else " ")
                i += 1
        elif state in ("'", '"'):
            if c == "\\" and i + 1 < n:
                out.append("  ")
                i += 2
            elif c == state:
                out.append(" ")
                state = None
                i += 1
            elif c == "\n":  # 未闭合的单行串：在换行处复位
                out.append("\n")
                state = None
                i += 1
            else:
                out.append(" ")
                i += 1
        else:  # normal
            three = text[i:i + 3]
            if three in ("'''", '"""'):
                state = three
                out.append("   ")
                i += 3
            elif c in ("'", '"'):
                state = c
                out.append(" ")
                i += 1
            elif c == "#":
                state = "#"
                out.append(" ")
                i += 1
            else:
                out.append(c)
                i += 1
    return "".join(out)


def logical_lines(stripped: str):
    """把去串/去注释后的文本按 `\\` 续行合并，yield (起始行号1基, 合并后代码)。"""
    phys = stripped.split("\n")
    i = 0
    while i < len(phys):
        start = i + 1
        buf = phys[i]
        while buf.rstrip().endswith("\\"):
            buf = buf.rstrip()[:-1] + " "
            i += 1
            buf += phys[i] if i < len(phys) else ""
            if i >= len(phys):
                break
        yield start, buf
        i += 1


def _has_call(code: str) -> bool:
    """code 里是否有非定义位置的全局 RNG 调用（含数组 shuffle）。"""
    for rx in (_GLOBAL_RAND, _ARRAY_SHUFFLE):
        for m in rx.finditer(code):
            if not _FUNC_DEF.search(code[:m.start()]):  # 排除 `func <name>(` 定义
                return True
    return False


def violations_in(text: str) -> list[tuple[int, str]]:
    raw = text.split("\n")
    hits: list[tuple[int, str]] = []
    for start, code in logical_lines(strip_text(text)):
        if _has_call(code):
            hits.append((start, raw[start - 1].strip()))
    return hits


def rel(f: Path) -> str:
    return f.relative_to(GODOT_PROJ).as_posix()


def ignore_reason(f: Path) -> str | None:
    parts = f.relative_to(GODOT_PROJ).parts
    if rel(f) in WHITELIST:
        return "RNG 边界白名单"
    d = GODOT_PROJ
    for part in parts[:-1]:
        if part in SKIP_DIR_NAMES:
            return f"{part}/ 下,门禁不覆盖"
        d = d / part
        if (d / ".gdignore").exists():
            return ".gdignore 目录,门禁不覆盖"
    return None


def discover() -> list[Path]:
    found: list[Path] = []
    for root in SCAN_ROOTS:
        base = GODOT_PROJ / root
        if not base.exists():
            continue
        pending = [base]
        while pending:
            d = pending.pop()
            if d.name in SKIP_DIR_NAMES or (d / ".gdignore").exists():
                continue
            for child in sorted(d.iterdir()):
                if child.is_dir():
                    pending.append(child)
                elif child.suffix == ".gd" and rel(child) not in WHITELIST:
                    found.append(child)
    return found


def main() -> int:
    argv = sys.argv[1:]
    checks: list[Path] = []
    if argv:
        for a in argv:
            f = (Path(a) if Path(a).is_absolute() else REPO / a).resolve()
            try:
                r = rel(f)
            except ValueError:
                continue  # 不在 godot/ 内（如 tools/*.py 自身）——本门不管，静默跳过
            if not f.is_file():
                print(f"  SKIP  res://{r}(文件不存在)")
            elif not any(r.startswith(root + "/") for root in SCAN_ROOTS):
                pass  # godot/ 内但不在受管子树（如 data/、addons/）——静默跳过
            elif reason := ignore_reason(f):
                print(f"  SKIP  res://{r}({reason})")
            else:
                checks.append(f)
    else:
        checks = discover()

    total_viol = 0
    for f in checks:
        for lineno, snippet in violations_in(f.read_text(encoding="utf-8", errors="replace")):
            total_viol += 1
            print(f"  FAIL  res://{rel(f)}:{lineno}: {snippet}")
    print(f"check_rng: 扫描 {len(checks)} 个文件,{total_viol} 处违规")
    if total_viol:
        print("        随机只走 RngService 命名流（rng.stream(<name>).next_int/pick_weighted/shuffle_sorted_keys）")
    return 1 if total_viol else 0


if __name__ == "__main__":
    sys.exit(main())
