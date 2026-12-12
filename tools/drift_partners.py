#!/usr/bin/env python3
r"""drift_partners —— 给一个文件，列出被门绑在它身上的其它文件（EXEC_PLAN D-9）。

**这是查询工具，不是门。** 它永远 exit 0（参数错才 exit 2）。理由见文件末尾「为什么不做成门」，
一句话：本工具要修的失败模式是**「写棒的人漏列了 owns」**——那不是仓库状态的错误，是流程的错误，
而门只能对仓库状态判红绿。

## 由来

docs/EXEC_PLAN.md「使用约定」记着同一个错犯了两次，两次都是**写棒的人**错、做棒的子 agent 反而对：
  - P1：按 lab 目录列 owns → 漏了测试文件（本仓库的测试不与 lab 代码同目录）；
  - D-2：列了 `core/save_manager.gd` → 漏了被 drift 门绑在它身上的 `save_envelope.schema.json`
    与 `core_lab/CONTRACT.md`（`test_schema_matches_code` / `test_contract_documents_current_save_version`
    会红）。
一般形式：**挂了 drift 门的文件从来不是单独一个，门定义了一个必须一起动的集合。**
而这些集合此前**只存在于各测试内部的常量里**，没有任何机器可读的记录。本工具把它们读出来。

## 判据

**一条绑定 = 一份可执行的门（GUT 测试 / `tools/*.py`）在自己的源码里，用一个「能解析成仓库真实路径」
的字面量，把另一个文件钉在了它的断言上。** 三个词都是收紧条件：

  - **可执行的门**——不是任意 import 关系。只有能红的东西才构成「必须一起动」。
  - **源码里的字面量**——不是运行时拼出来的路径。静态可见才谈得上机器可读。
  - **能解析成真实路径**——写错的/不存在的字面量直接丢（如 `test_shot_runner` 里用于测透传的
    `res://labs/combat_lab/data/encounters/x.json`）：它没绑住任何**存在的**文件。

具体形状（每条都在真仓库上实测过，误报/漏报见本棒报告）：

  R1 **路径常量**  测试里 `const NAME := "res://…"`（含 `:= preload("res://…")`）。主力判据，
      实测 57 条 / 29 份测试。`test_save_manager` 的 SCHEMA_PATH / CONTRACT_PATH 就是它。
  R2 **内联路径**  测试**函数体**里的 `"res://…"` 字面量（注释行不算）。为什么也要：`test_battle_log`
      用内联 load 读 `action_executor.gd` 做源码级断言、`test_sim_analysis` 五处内联 `sim_runner.gd`
      ——只认 const 会整类漏掉。含 `%s` 的格式串**降级为父目录**（真正被钉住的是那个目录的内容形状）。
  R3 **被测主体**  `test_<X>.gd` → 产品 `.gd`。这是把产品文件接进组里的那一跳，没有它
      `drift_partners godot/core/save_manager.gd` 什么都查不到（D-2 正是从产品文件出发的）。
      解析顺序：snake(class_name) == X → 文件名 stem == X → 逐段去尾缀重试（`law_sim_pursuit` → `law_sim`）。
      **每档都要求唯一命中一个真实存在的产品 .gd**，多解或无解一律留空——`test_sanity` /
      `test_font_coverage` 本就没有单一主体，硬塞一个才是误报。实测 58 份测试：53 唯一、0 歧义、5 留空。
  R4 **产品代码里的路径常量**  非测试 `.gd` 的 `const NAME := "res://…"`。为什么要：
      `core/tag_registry.gd` 的 `DEFAULT_PATH` 是 `tag_registry.json` 与代码之间**唯一**的机器可见连线
      （`test_tag_registry` 走 `TagRegistry.load_default()`，测试源码里根本没有那个路径）。
      少了它，「改 tag_registry.json 要动谁」会答成「没人」——正是比没有工具更糟的那种错。
  R5 **Python 门里的路径字面量**  `tools/*.py` 的 AST 里的字符串常量与 `/` 连接链
      （`REPO / "godot" / "project.godot"`），能在仓库根或 `godot/` 下解析成真实路径的。
      为什么要：D-22 的病灶（README 声称九道门却没点名 `check_status_freshness`）就是这一类；
      `check_docs.DOC_TARGETS` 把六份活文档绑成了一个必须同时改的集合。
      **另外**：门与它自己的 `tools/tests/test_<stem>.py` 互绑（改判据必须改自测）。

  W1 **弱线索（注释引用，不是判据）**  测试/门的**注释**里提到、且能解析成真实仓库文件的相对路径。
      单栏输出并标注「未经判定」。为什么不当判据：实测 12 处里只有 1 处是真绑定
      （`test_tag_registry` 的 GOLDEN 计数注明「源自 docs/ids_and_tags.md §2」），其余是
      「详见 reports/xxx.md」式引文。**当判据会误报，删掉会漏掉那 1 处**——所以既不算数、也不隐藏。

### 两条防淹没的收紧（都是实测逼出来的，不是先验设计）

  **(a) 配对子组**：一道门可以定义**多个**组。`tools/*.py` 里「元素全部能解析成真实路径的
  列表/元组/集合」（`CONTENT_SETS` 的每个 `(内容目录, schema)` 二元组、`DOC_TARGETS` 六份活文档、
  `check_rng.WHITELIST` 两个 RNG 边界文件）各自成组。
  **理由**：不这么做时 `check_content` 是一个 34 成员的巨组，于是查一个 encounter json 会返回
  **74 个伙伴**——把「改这个 json 要一起改 schema」这条真话埋进 60 条废话里。源码把两个路径写进
  同一个元组，就是作者在说「这两个是一对」，判据照读即可，不需要额外知识。

  **(b) 跨 lab 的目录 pin 一律丢弃**：目录 pin 只在它落进**某一个 lab 之内**
  （`godot/labs/<lab>/…`）或资源根（`godot/data/**`、`godot/assets/**`）时保留。
  `godot/labs`（`test_font_coverage.DATA_DIRS` 扫全部 lab 找 display_name）、`godot/core`、
  `godot/tests`、仓库根 `.` 这些是**仓库结构**，不是任何一道门的绑定集合——留着它们，
  `godot/labs` 下每一个文件都会凭空多出一组。丢掉的这部分记在下方「看不见」第 1 条。

**目录 pin 的语义**：钉住目录 = 该目录下**所有**文件都算被绑。这是 seed 内容目录门
（`SEED_DIR` / `CONTENT_SETS`）的本来意思：往目录里加一个 json 就要过那道门。

## 用法

    python tools/drift_partners.py godot/core/save_manager.gd     # 查一个文件的伙伴
    python tools/drift_partners.py a.gd b.json c.md               # 查一份 owns 清单（已在清单内的伙伴标 ✓）
    python tools/drift_partners.py                                # 全仓绑定图
    python tools/drift_partners.py --stats                        # 只打印规模统计
路径可用仓库相对 / 绝对 / `res://` 三种写法，正反斜杠都行。
exit 0 = 正常（**任何情况下都不用 exit 1 表达「有问题」——它不是门**）；exit 2 = 参数错。

自测：python -m unittest tools.tests.test_drift_partners（stdlib，无需 godot）。

## 为什么不做成门（本棒被要求必答）

1. **门要对仓库状态判红绿，而这里的错不在仓库状态里。** D-2 那天仓库是**对的**：schema、CONTRACT、
   代码三者一致，全绿。错的是**一份正在被写的棒书漏列了 owns**——门看不见棒书。
2. **没有第二个真相源可以对拍。** 门的形状是「文档说 N，仓库数出来 M，N≠M 就红」。本工具的输出
   **就是**从仓库派生的，拿它跟自己比永远绿 = 假门。要建真门只能建成「绑定集合必须登记在某张表里」，
   而那张表要人手维护、它自己就会腐烂——check_docs 的 D-22 长注释已经把这条写死：**输入面零手维护**。
3. **它会天天要人加豁免。** 任何一次正常重构（挪一个 seed json、给测试加个 fixture 常量）都会改变
   绑定集合。**一道天天要人加豁免的门，会被训练成「红了就加一行」**（G4 的教训）。
4. 一个现实约束，**不是理由、但确实是事实**：叫成 `tools/check_*.py` 会触发 check_docs 的
   `gate_roster`，要求所有声称门数的文档点名它——那要改 README / CLAUDE.md。把它算进判断：
   **门是一条写进全仓文档的公共纪律，查询工具不是**；加一道门的成本远不止一个文件。

**那它怎么真的被用到**：写进 docs/EXEC_PLAN.md「使用约定」那条 ⚠️ 的正下方——
**派棒前把 owns 清单整个喂给它，输出里没打 ✓ 的就是要补进 owns 的**；
RUN_TESTS.md 把它记在门清单**之外**的位置，避免被当成收工前要跑的东西。
"""

import argparse
import ast
import re
import sys
from collections import namedtuple
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO = Path(__file__).resolve().parent.parent

GODOT_REL = "godot"
UNIT_REL = "godot/tests/unit"
TOOLS_REL = "tools"
RES_PREFIX = "res://"
GD_SKIP_DIRS = (".godot", "addons")          # 第三方插件与引擎缓存不参与
# 目录 pin 的保留面，见判据 (b)。
DIR_PIN_ROOTS = ("godot/data", "godot/assets")

# `const NAME := "res://…"` / `const NAME: String = "res://…"` / `const NAME := preload("res://…")`
CONST_RES = re.compile(
    r"^\s*const\s+([A-Za-z_]\w*)\s*(?::\s*\w+\s*)?:?=\s*(?:preload\s*\(\s*)?\"(res://[^\"]*)\"")
RES_LITERAL = re.compile(r"\"(res://[^\"]*)\"")
CLASS_DECL = re.compile(r"^class_name\s+(\w+)", re.M)
FUNC_DEF = re.compile(r"^func\s+(\w+)\s*\(", re.M)
SNAKE_BOUNDARY = re.compile(r"(?<=[a-z0-9])(?=[A-Z])")
# W1 弱线索：注释里出现的仓库相对路径。只认「一看就是仓库文件」的形状。
COMMENT_PATH = re.compile(
    r"(?<![\w/.])((?:docs|tools|reports|reviews|godot)/[\w./\-]+\.\w+"
    r"|[\w/]*(?:CONTRACT|STATUS|SPEC|CLAUDE|README|ROADMAP)\.md)")

# 一条绑定边。kind = G0 门本体 / R1…R5 / W1；target = 仓库相对 posix 路径；detail = 给人看的依据。
Pin = namedtuple("Pin", "kind target is_dir detail")
# 一个绑定组：gate 这道门通过 label（默认组为空串）声明的一组必须一起动的文件。
Group = namedtuple("Group", "gate label pins")


def _rel(path, repo=REPO):
    return path.relative_to(repo).as_posix()


def _read(path):
    return path.read_text(encoding="utf-8", errors="replace")


def snake_case(name):
    return SNAKE_BOUNDARY.sub("_", name).lower()


def keep_dir_pin(rel):
    """目录 pin 是否保留。判据 (b)：必须落在某个 lab 之内或资源根之内。"""
    if not rel or rel == "." or rel == GODOT_REL:
        return False
    parts = rel.split("/")
    if any(p in GD_SKIP_DIRS for p in parts):
        return False
    if rel.startswith("godot/labs/") and len(parts) >= 3:
        return True
    return any(rel == r or rel.startswith(r + "/") for r in DIR_PIN_ROOTS)


# --------------------------------------------------------------------------------------
# 路径解析
# --------------------------------------------------------------------------------------


def resolve_res(res_path, repo=REPO):
    """`res://x/y` → (仓库相对路径, 是否目录)；解析不到真实文件/目录返回 (None, False)。

    含 `%s` 的格式串降级为父目录：真正被钉住的是那个目录下的内容形状，不是某一个具体文件。
    """
    if not res_path.startswith(RES_PREFIX):
        return None, False
    rest = res_path[len(RES_PREFIX):]
    if "%" in rest:
        rest = rest.rsplit("/", 1)[0] if "/" in rest else ""
    rest = rest.strip("/")
    if not rest:
        return None, False
    target = repo / GODOT_REL / rest
    if target.is_dir():
        return f"{GODOT_REL}/{rest}", True
    if target.is_file():
        return f"{GODOT_REL}/{rest}", False
    return None, False


def resolve_repo_path(raw, repo=REPO):
    """仓库相对 / godot 相对的普通字符串 → (仓库相对路径, 是否目录)；解析不到返回 (None, False)。"""
    if raw.startswith(RES_PREFIX):
        return resolve_res(raw, repo)
    cand = raw.replace("\\", "/").strip("/")
    if not cand or cand.startswith("..") or cand == ".":
        return None, False
    for base, prefix in ((repo, ""), (repo / GODOT_REL, GODOT_REL + "/")):
        p = base / cand
        if p.is_dir():
            return prefix + cand, True
        if p.is_file():
            return prefix + cand, False
    return None, False


def _looks_like_path(s):
    """裸目录名（`godot` / `core` / `reports`）不算——它们是全量扫描门的扫描根，见「看不见」第 1 条。"""
    return "/" in s or "." in s


# --------------------------------------------------------------------------------------
# .gd 源码分析（R1 / R2 / R3 / R4 / W1）
# --------------------------------------------------------------------------------------


def split_funcs(text):
    """[(函数名, 起始行号, 函数体文本)]。用于给每条常量标出「会红的是哪几条断言」。"""
    out = []
    marks = [(m.start(), m.group(1)) for m in FUNC_DEF.finditer(text)]
    for i, (pos, name) in enumerate(marks):
        end = marks[i + 1][0] if i + 1 < len(marks) else len(text)
        out.append((name, text.count("\n", 0, pos) + 1, text[pos:end]))
    return out


def tests_using(funcs, const_name):
    """引用了该常量的 `test_` 函数名。"""
    pat = re.compile(r"\b%s\b" % re.escape(const_name))
    return [n for n, _l, body in funcs if n.startswith("test_") and pat.search(body)]


def _assert_note(names):
    if not names:
        return ""
    if len(names) <= 2:
        return " · 断言 " + "、".join(names)
    return f" · 断言 {names[0]}、{names[1]} 等 {len(names)} 条"


def scan_gd_paths(gd_rel, text, is_test, repo=REPO):
    """R1/R2（测试）或 R4（产品代码）：一份 .gd 里的路径 pin。"""
    funcs = split_funcs(text) if is_test else []
    pins, seen = [], set()

    def add(kind, res, detail):
        target, is_dir = resolve_res(res, repo)
        if target is None or target == gd_rel:
            return
        if is_dir and not keep_dir_pin(target):
            return
        if target in seen:
            return
        seen.add(target)
        pins.append(Pin(kind, target, is_dir, detail))

    lines = text.splitlines()
    const_lines = set()
    for idx, line in enumerate(lines, start=1):
        m = CONST_RES.match(line)
        if not m:
            continue
        const_lines.add(idx)
        name, res = m.group(1), m.group(2)
        add("R1" if is_test else "R4",
            res, f"const {name} @{gd_rel}:{idx}{_assert_note(tests_using(funcs, name))}")

    if not is_test:
        return pins

    for idx, line in enumerate(lines, start=1):
        if idx in const_lines or line.lstrip().startswith("#"):
            continue
        for m in RES_LITERAL.finditer(line):
            owner = [n for n, start, body in funcs
                     if start <= idx < start + body.count("\n") + 1]
            note = f" · 断言 {owner[0]}" if owner and owner[0].startswith("test_") else ""
            add("R2", m.group(1), f"内联路径 @{gd_rel}:{idx}{note}")
    return pins


def scan_gd_comment_hints(gd_rel, text, repo=REPO):
    """W1：注释里提到的仓库文件。**不是判据**，单栏输出。"""
    hints, seen = [], set()
    for idx, line in enumerate(text.splitlines(), start=1):
        if not line.lstrip().startswith("#"):
            continue
        for m in COMMENT_PATH.finditer(line):
            cand = m.group(1)
            for base, prefix in ((repo, ""), (repo / GODOT_REL, GODOT_REL + "/")):
                if (base / cand).is_file():
                    target = prefix + cand
                    if target not in seen and target != gd_rel:
                        seen.add(target)
                        hints.append(Pin("W1", target, False, f"注释提到 @{gd_rel}:{idx}"))
                    break
    return hints


def build_class_index(repo=REPO):
    """产品 .gd 的 (snake(class_name) → [相对路径]) 与 (文件名 stem → [相对路径])。"""
    by_class, by_stem = {}, {}
    for p in iter_product_gd(repo):
        rel = _rel(p, repo)
        by_stem.setdefault(p.stem, []).append(rel)
        m = CLASS_DECL.search(_read(p))
        if m:
            by_class.setdefault(snake_case(m.group(1)), []).append(rel)
    return by_class, by_stem


def iter_product_gd(repo=REPO):
    root = repo / GODOT_REL
    if not root.is_dir():
        return
    for p in sorted(root.rglob("*.gd")):
        parts = p.relative_to(repo).parts
        if any(part in GD_SKIP_DIRS for part in parts) or "tests" in parts:
            continue
        yield p


def resolve_subject(test_stem, by_class, by_stem):
    """R3：`test_<X>.gd` → (产品文件相对路径, 依据说明)；解析不出返回 (None, None)。

    三档，**每档都要求唯一命中一个真实存在的产品 .gd**，多解或无解即放弃——
    宁可留空也不猜（猜错 = 把无关文件写进别人的 owns）。
    """
    if not test_stem.startswith("test_"):
        return None, None
    full = test_stem[len("test_"):]
    x = full
    while x:
        trimmed = "" if x == full else f"（去尾缀 {full} → {x}）"
        hits = by_class.get(x)
        if hits and len(hits) == 1:
            pascal = "".join(w.title() for w in x.split("_"))
            return hits[0], f"文件名 {test_stem}{trimmed} ← class_name {pascal}"
        hits = by_stem.get(x)
        if hits and len(hits) == 1:
            return hits[0], f"文件名 {test_stem}{trimmed} ← 同名产品文件 {x}.gd"
        if "_" not in x:
            return None, None
        x = x.rsplit("_", 1)[0]          # 去尾缀重试：law_sim_pursuit → law_sim
    return None, None


# --------------------------------------------------------------------------------------
# tools/*.py 分析（R5）
# --------------------------------------------------------------------------------------


def _div_chain(node):
    """`a / "x" / "y"` 链上从左到右的字符串字面量；遇到不认识的节点返回 None（放弃）。"""
    if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
        left = _div_chain(node.left)
        if left is None:
            return None
        if isinstance(node.right, ast.Constant) and isinstance(node.right.value, str):
            return left + [node.right.value]
        return None
    if isinstance(node, ast.Constant) and isinstance(node.value, str):
        return [node.value]
    if isinstance(node, (ast.Name, ast.Attribute, ast.Call)):
        return []                         # 链根（REPO / Path(...)），不贡献字面量
    return None


def _container_subgroups(tree, repo):
    """判据 (a)：元素全部能解析成真实路径的 list/tuple/set → 一个子组。

    返回 (子组列表, 已被子组消费的 Constant 节点 id 集合)。子组标签取所在模块级赋值的常量名。
    """
    subgroups, consumed = [], set()
    for stmt in tree.body:
        if isinstance(stmt, ast.Assign) and stmt.targets and isinstance(stmt.targets[0], ast.Name):
            label = stmt.targets[0].id
        elif isinstance(stmt, ast.AnnAssign) and isinstance(stmt.target, ast.Name):
            label = stmt.target.id
        else:
            continue
        for node in ast.walk(stmt):
            if not isinstance(node, (ast.List, ast.Tuple, ast.Set)):
                continue
            elts = node.elts
            if len(elts) < 2 or not all(
                    isinstance(e, ast.Constant) and isinstance(e.value, str) for e in elts):
                continue
            resolved = [resolve_repo_path(e.value, repo) for e in elts]
            if any(t is None for t, _d in resolved):
                continue
            members = []
            for (target, is_dir), e in zip(resolved, elts):
                if is_dir and not keep_dir_pin(target):
                    continue
                members.append(Pin("R5", target, is_dir, f"{label} 同组成员 \"{e.value}\""))
            # 全是目录的子组 = 扫描面配置（本文件的 DIR_PIN_ROOTS 就是活样本），不是绑定集合。
            # 真正的配对子组总有一个具体文件（CONTENT_SETS 的 schema、DOC_TARGETS 的六份文档）。
            if len(members) < 2 or all(m.is_dir for m in members):
                continue
            for e in elts:
                consumed.add(id(e))
            subgroups.append((label, members))
    return subgroups, consumed


def scan_py_gate(py_path, repo=REPO):
    """R5：一份 tools/*.py 定义的绑定组（默认组 + 若干配对子组）。"""
    gate = _rel(py_path, repo)
    try:
        tree = ast.parse(_read(py_path))
    except SyntaxError:
        return []
    subgroups, consumed = _container_subgroups(tree, repo)
    groups = [Group(gate, label, pins) for label, pins in subgroups]

    pins, seen = [], set()

    def add(target, is_dir, detail):
        if target is None or target == gate or target in seen:
            return
        if is_dir and not keep_dir_pin(target):
            return
        seen.add(target)
        pins.append(Pin("R5", target, is_dir, detail))

    for node in ast.walk(tree):
        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
            parts = _div_chain(node)
            if parts and len(parts) >= 2:
                raw = "/".join(parts)
                target, is_dir = resolve_repo_path(raw, repo)
                add(target, is_dir, f"路径字面量 \"{raw}\" @{gate}")
        elif isinstance(node, ast.Constant) and isinstance(node.value, str):
            if id(node) in consumed or not _looks_like_path(node.value):
                continue
            target, is_dir = resolve_repo_path(node.value, repo)
            add(target, is_dir, f"路径字面量 \"{node.value}\" @{gate}")

    own_test = f"{TOOLS_REL}/tests/test_{py_path.stem}.py"
    if (repo / own_test).is_file():
        add(own_test, False, f"本门自身单测（改判据必须同步改它）")
    if pins:
        groups.append(Group(gate, "", pins))
    return groups


# --------------------------------------------------------------------------------------
# 绑定图
# --------------------------------------------------------------------------------------


class Graph:
    def __init__(self, groups, hints):
        self.groups = groups              # [Group]
        self.hints = hints                # [(gate, Pin)]，W1 弱线索

    @staticmethod
    def members(group):
        """组的全部成员 = 门本体 + 全部 pin。"""
        return [Pin("G0", group.gate, False, "门本体（改组内任何一个，先跑它）")] + list(group.pins)

    def groups_touching(self, rel):
        """[(Group, 查询文件在组内的角色 Pin)]。目录 pin 用前缀包含匹配。"""
        out = []
        for g in self.groups:
            if g.gate == rel:
                out.append((g, Pin("G0", rel, False, "查询的就是门本体")))
                continue
            for p in g.pins:
                if p.target == rel or (p.is_dir and rel.startswith(p.target + "/")):
                    out.append((g, p))
                    break
        return out

    def hints_touching(self, rel):
        return [(gate, p) for gate, p in self.hints if p.target == rel]


def dedupe_pins(pins):
    """同一个 target 被两条判据同时命中时合并成一行（如 `test_shot_runner` 的被测主体
    与 `const RUNNER` 指的是同一个 `shot_runner.gd`）——列两遍只会让人以为是两个文件。"""
    out, index = [], {}
    for p in pins:
        i = index.get(p.target)
        if i is None:
            index[p.target] = len(out)
            out.append(p)
        else:
            out[i] = out[i]._replace(detail=f"{out[i].detail} ＋ {p.detail}")
    return out


def build_graph(repo=REPO):
    by_class, by_stem = build_class_index(repo)
    groups, hints = [], []

    unit = repo / UNIT_REL
    if unit.is_dir():
        for p in sorted(unit.rglob("*.gd")):
            rel, text = _rel(p, repo), _read(p)
            pins = scan_gd_paths(rel, text, is_test=True, repo=repo)
            subject, why = resolve_subject(p.stem, by_class, by_stem)
            if subject:
                pins.insert(0, Pin("R3", subject, False, f"被测主体（{why}）"))
            if pins:
                groups.append(Group(rel, "", dedupe_pins(pins)))
            hints.extend((rel, h) for h in scan_gd_comment_hints(rel, text, repo))

    for p in iter_product_gd(repo):
        rel = _rel(p, repo)
        pins = scan_gd_paths(rel, _read(p), is_test=False, repo=repo)
        if pins:
            groups.append(Group(rel, "", pins))

    tools = repo / TOOLS_REL
    if tools.is_dir():
        for p in sorted(tools.glob("*.py")):
            groups.extend(scan_py_gate(p, repo))

    return Graph(groups, hints)


# --------------------------------------------------------------------------------------
# 输入归一 / 输出
# --------------------------------------------------------------------------------------


def normalize_input(arg, repo=REPO):
    """仓库相对 / 绝对 / `res://` → 仓库相对 posix 路径；不在仓库内返回 None。"""
    s = arg.replace("\\", "/").strip()
    if s.startswith(RES_PREFIX):
        s = f"{GODOT_REL}/{s[len(RES_PREFIX):]}"
    p = Path(s)
    if not p.is_absolute():
        p = repo / s
    try:
        return p.resolve().relative_to(repo).as_posix()
    except ValueError:
        return None


KIND_LABEL = {
    "G0": "门本体", "R1": "路径常量", "R2": "内联路径", "R3": "被测主体",
    "R4": "产品代码路径常量", "R5": "门里的路径字面量", "W1": "弱线索",
}

BLIND_SPOTS = """本工具的**边界**（显式声明，不是遗漏）。会多报的一类：
  0. **目录 pin 不带后缀过滤**：`test_font_coverage` 只扫 `res://labs/skeleton_lab` 下的 `.tscn` 文案，
     但工具把该目录下的 `.gd` 也算成了它的伙伴。判据看得见「钉了哪个目录」，看不见「只吃哪种后缀」。
     宁可这样多报——反过来漏掉一整个内容目录才是致命的。全仓只有两处这种宽目录 pin。

看不见的绑定：
  1. **全量扫描门 / 跨 lab 扫描面**：check_gd·check_rng·check_lab_boundary 扫全部 `.gd`；
     check_docs 的计数面覆盖 `godot/tests/unit/**` 与 `tools/check_*.py` 全体；
     `test_font_coverage` 扫 `res://labs` 下所有 json 的 display_name。它们对**每一个**同类文件都成立，
     逐条列出只会淹掉输出（实测：不丢弃时一个 encounter json 会返回 74 个伙伴）。规矩记在 CLAUDE.md。
  2. **路径藏在产品代码里、测试只调 API 的**：`test_tag_registry` 走 `TagRegistry.load_default()`，
     测试源码里没有那个 json 路径。R4 从 `core/tag_registry.gd` 的 `DEFAULT_PATH` 把它接了回来，
     但只在「产品代码把路径写成 const」时有效；拼出来的路径一律看不见。
  3. **数值 GOLDEN ← 文档**：`test_tag_registry.GOLDEN_DOMAIN_COUNTS` 注明「源自 docs/ids_and_tags.md §2」，
     代码里只有一个数字，没有那份文档的任何机器可见引用。这类只会出现在 W1 弱线索里。
  4. **运行时拼出来的路径**：`"…/%s.json" % name` 降级成了父目录（还算看得见），
     `dir.path_join(var)` 这类全动态拼接看不见。
  5. **散文契约**：CONTRACT.md / SPEC.md 里「改了 X 要同步 Y」的人话约定，除非有测试拿正则去对拍
     （`test_save_manager.CONTRACT_VERSION_PATTERN` 是全仓唯一一处），否则看不见。
  6. **谁也没写下来的**：两个文件因设计意图必须一起改、却没有任何门管着——
     **本工具查不到 = 没有门在管，不等于可以分开改。**"""

FOOTER = ("drift_partners 是**查询工具不是门**：永远 exit 0，不该出现在收工前的门清单里。"
          "用法见 docs/EXEC_PLAN.md「使用约定」。")


def group_title(g):
    return f"{g.gate} · {g.label}" if g.label else g.gate


def report_one(graph, rel, owns, exists):
    head = f"== {rel} ==" + ("" if exists else "   ⚠ 该路径在仓库里不存在（照样按名字查）")
    lines = [head]
    touching = graph.groups_touching(rel)
    if not touching:
        lines.append("  没有任何门把别的文件绑在它身上。")
        lines.append("  ⚠ 这**不等于**可以单独改它——见文末「看不见」第 6 条。")
    else:
        # 查询文件所在的那个被钉住的目录**不算伙伴**——它就是查询文件在组里的身份，
        # 再列一遍等于把「你自己」当成「还要一起改的别人」。
        partners = {m.target for g, role in touching for m in Graph.members(g)
                    if m.target not in (rel, role.target)}
        lines.append(f"  {len(partners)} 个伙伴文件，来自 {len(touching)} 组绑定：")
        for g, role in touching:
            lines.append("")
            lines.append(f"  [组] {group_title(g)}")
            lines.append(f"       组内角色：[{KIND_LABEL[role.kind]}] {role.detail}")
            for m in Graph.members(g):
                if m.target in (rel, role.target):
                    continue
                mark = " ✓已在清单内" if m.target in owns else ""
                lines.append(f"      {m.target:<56} [{KIND_LABEL[m.kind]}] {m.detail}{mark}")
    for gate, p in graph.hints_touching(rel):
        lines.append("")
        lines.append("  弱线索（注释里提到它，**未经判定**，人工确认）：")
        lines.append(f"      {gate:<56} {p.detail}")
    return lines


def report_graph(graph):
    lines = ["== 全仓绑定图 =="]
    for g in graph.groups:
        lines.append("")
        lines.append(f"  [组] {group_title(g)}   （{len(g.pins)} 个伙伴）")
        for p in g.pins:
            lines.append(f"      {p.target:<56} [{KIND_LABEL[p.kind]}] {p.detail}")
    return lines


def stats(graph):
    kinds, targets = {}, set()
    for g in graph.groups:
        for p in g.pins:
            kinds[p.kind] = kinds.get(p.kind, 0) + 1
            targets.add(p.target)
    order = [k for k in ("R1", "R2", "R3", "R4", "R5") if k in kinds]
    return [
        f"绑定组 {len(graph.groups)} 个 · 绑定边 {sum(kinds.values())} 条 · 被钉住的路径 {len(targets)} 个",
        "  " + " · ".join(f"{k} {KIND_LABEL[k]} {kinds[k]}" for k in order),
        f"  W1 弱线索 {len(graph.hints)} 条（不计入绑定）",
    ]


def main(argv=None):
    parser = argparse.ArgumentParser(
        prog="drift_partners",
        description="给一个文件，列出被门绑在它身上的其它文件。查询工具，不是门（永远 exit 0）。")
    parser.add_argument("paths", nargs="*",
                        help="要查的文件（仓库相对 / 绝对 / res://）。不给 = 打印全仓绑定图")
    parser.add_argument("--stats", action="store_true", help="只打印规模统计")
    parser.add_argument("--no-blind-spots", action="store_true",
                        help="不打印文末「看不见」清单（默认打印）")
    args = parser.parse_args(list(sys.argv[1:] if argv is None else argv))

    graph = build_graph()
    out = []
    if args.stats:
        out += stats(graph)
    elif not args.paths:
        out += report_graph(graph)
        out.append("")
        out += stats(graph)
    else:
        owns = set()
        for a in args.paths:
            rel = normalize_input(a)
            if rel is None:
                print(f"drift_partners: {a} 不在仓库内（{REPO}）", file=sys.stderr)
                return 2
            owns.add(rel)
        for a in args.paths:
            out += report_one(graph, normalize_input(a), owns, (REPO / normalize_input(a)).exists())
            out.append("")
    print("\n".join(out).rstrip())
    if not args.no_blind_spots:
        print()
        print(BLIND_SPOTS)
    print()
    print(FOOTER)
    return 0


if __name__ == "__main__":
    sys.exit(main())
