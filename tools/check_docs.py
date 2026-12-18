#!/usr/bin/env python3
r"""文档数字门（EXEC_PLAN P4）。把「文档里写死、仓库里能数出来」的数字变成 exit code。

**为什么有这道门**：2026-07-25 的外部对抗审阅抓到，README 里硬编码的「1629 条 GUT」在仓库的
任何一个 commit 上都对不上（写 README 时工作树是 1622 + 7 个未提交的测试；补提交后短暂成真；
之后继续涨）。更糟的是那次「修口径漂移」的提交把这个错数扩散进了 ROADMAP.md 与 docs/EXEC_PLAN.md。
仓库有全套 check_*.py 把架构纪律编译成 exit code，却让一个**一眼可验**的数字腐烂并扩散——补这个缺口。

校验的断言（每条都有「文档怎么写」→「仓库怎么数」的一一对应）：
    test_total       「N 条 GUT」/「N GUT tests」/「测试基线 N」/「`N` 测试数」
                     ← godot/tests/unit/ 下 .gd 里 `^\s*func test_` 的行数
                       （已验证与 GUT 报的 Tests 数 1:1 对应；等价于
                        grep -rhoE "^\s*func test_" godot/tests/unit/ | wc -l）
    gate_total       「N 道门」/「N 道自动门」/ 门表行里的「**N 道**」「**Seven**」
                     ← len(tools/check_*.py) + 2（`--import` 与 GUT 两道非 Python 门）
    gate_python      「N 道 Python」/「(N Python」
                     ← len(tools/check_*.py)
    test_files       「N 个测试文件」/「(N test files)」
                     ← godot/tests/unit/test_*.gd 的份数
    refcounted_files 同上措辞，但**同一行出现 test_is_refcounted_not_node**（硬约束 #3 的约定测试）
                     ← 含该函数名的测试文件份数（与 test_files 是两个不同的数，故分开判）
    adr              「N 份 ADR」/「N 份架构决策」/「N architecture decision records」
                     ← docs/adr/*.md 的份数
    reports          「N 份…聚合报告 / 断言报告」/「N aggregated reports」 ← reports/*.md 的份数

以上都是**数字在名词之前**的邻接模式。文档里还有一类**反过来**的写法（名词在前、数字在后），
由「标签 → 值」判据补上，见下方 FACT_LABELS 段的长注释——D-20 补的就是这个盲区。

以上全部只校验**数**。还有一条校验**集合**的断言（D-22 补，见下方 scan_roster 的长注释）：
    gate_roster      凡是某份文档里出现了门数断言（gate_total / gate_python），
                     就要求该文档**点名每一个** `tools/check_*.py`（缺谁报谁）。

两种**不会腐烂的写法**被豁免（否则这道门会逼着大家写死数字，适得其反）：
    1. 下界表述  `1600+ 条 GUT` / `1700 多条` / `1600 余条` / `1600 以上`
       → 不要求相等，只要求 **实测 >= 下界**（下界被跌破仍会红，因为那时它是真的错了）。
    2. commit 锚点  同一行里出现 git 短/长 hash（如 `` `0de7365` `` 或「截至 dc5e7db 为 1639」）
       → 整行放行。带锚点的数字是「某次提交时的读数」，是历史记录，不会腐烂。
    3. 显式豁免标记 `<!-- check_docs: ignore -->`（同一行或紧邻上一行）
       → 整行放行。给「刻意引用一个历史错数」这类场景用（如 EXEC_PLAN 复述 P4 事故原文）。

**宁可漏报不要误报**（EXEC_PLAN P4 风险段的硬要求）：只匹配有明确上下文的模式（「N 条 GUT」
「N 道门」），绝不泛匹配任意数字——版本号（GUT 9.6.0）、日期（2026-07-25）、分辨率（640x360）、
矩阵坐标（1v6）都必须安全通过。为此刻意**不做**几类看似可查的断言：
    - lab 数：「把三个 lab 的词汇钉进被六个 lab 共享的内核」——同一句里既有子集又有总数，无法区分。
    - 「N 道」不带「门」：「两道 hook」「三道单文件门」都会误伤。
    - 「N 个 Python 门自身也有单测」：那是「有单测的门」的子集，不是门总数
      （它本身可以数——tools/check_X.py 有没有对应的 tools/tests/test_check_X.py——但措辞
       太自由，为它写规则等于把一句话硬编码进门里。留给 review）。
几类语境化的子集说法也被显式放行：`第N道门`（序号）、`一道门`（量词习语，如「一道门都不会自动跑」
「变成一道门」）、`内含/内部/顺序跑 三道门`（那道 PostToolUse hook 内部的三道，不是总数）。

扫描面（DOC_TARGETS）= **活文档**。刻意不扫：
    docs/journal/**（有日期的历史快照，写的就是当时的读数）、reports/**（留档）、
    docs/BACKLOG.md（append-only 任务日志，满是「GUT 946→948」这类历史增量）、
    reviews/**、各 lab 的 STATUS/CONTRACT（同理）、godot/addons/**。

用法（与 check_rng.py / check_content.py 一致）：
    python tools/check_docs.py               # 全量：扫 DOC_TARGETS
    python tools/check_docs.py README.md     # 只扫指定 .md（可用于试算任意文档，含扫描面外的）
    python tools/check_docs.py --facts       # 只打印实测值与门清单，不校验
exit 0 = 无不一致；exit 1 = 存在不一致（打印 文件:行号 · 断言 · 文档值 · 实测值；集合不全则点名缺的门）。

本门自身有单测：python -m unittest tools.tests.test_check_docs（stdlib，无需 godot）。
"""

import re
import sys
from collections import namedtuple
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO = Path(__file__).resolve().parent.parent

# 扫描面：活文档。理由与刻意排除项见文件头。
DOC_TARGETS = [
    "README.md",
    "ROADMAP.md",
    "RUN_TESTS.md",
    "CLAUDE.md",
    "PROJECT_CHARTER.md",
    "docs/EXEC_PLAN.md",
]

IGNORE_MARK = "check_docs: ignore"

# --------------------------------------------------------------------------------------
# 实测：仓库里怎么数
# --------------------------------------------------------------------------------------

GUT_TEST_FUNC = re.compile(r"^\s*func test_", re.MULTILINE)

# Bevy/Unified governance gates (`tools/check_*.py`) governing the Bevy/Rust 3D +
# M97-M104 unified progress/critic plane rather than the Godot 9-gate baseline
# documented in DOC_TARGETS (README/ROADMAP/RUN_TESTS/CLAUDE/EXEC_PLAN).
# Follows the repo's explicit boundary-constant discipline (check_lab_boundary.py
# WHITELIST / check_status_freshness.py LAB_EXTRA_CODE_PATHS). Any NEW `tools/check_*.py`
# not listed here (and without an explicit `GATE_SCOPE = "bevy"` header marker)
# automatically joins `list_gate_names()` and turns Godot docs RED until documented —
# preserving D-22's zero-hand-maintained Godot roster discipline.
BEVY_UNIFIED_GATES = frozenset({
    "check_critic_ratchet",
    "check_progress_sync",
})
_BEVY_SCOPE_MARKER = re.compile(r'^\s*GATE_SCOPE\s*=\s*["\']bevy["\']', re.MULTILINE)


def _read(path):
    return path.read_text(encoding="utf-8", errors="replace")


def _is_bevy_gate_file(path):
    """Return True if `tools/check_*.py` belongs to the Bevy/Unified governance scope."""
    if path.stem in BEVY_UNIFIED_GATES:
        return True
    try:
        return bool(_BEVY_SCOPE_MARKER.search(_read(path)))
    except OSError:
        return False


def count_gut_tests(repo=REPO):
    """godot/tests/unit/ 下 .gd 里 `^\\s*func test_` 的总行数。

    等价于 `grep -rhoE "^\\s*func test_" godot/tests/unit/ | wc -l`——已验证与 GUT 报的 Tests
    数 1:1 对应（内部类里缩进的 test_ 函数同样计入，正是 GUT 的收集口径）。
    """
    unit = repo / "godot" / "tests" / "unit"
    if not unit.is_dir():
        return 0
    return sum(len(GUT_TEST_FUNC.findall(_read(p))) for p in sorted(unit.rglob("*.gd")))


def count_test_files(repo=REPO):
    unit = repo / "godot" / "tests" / "unit"
    return len(list(unit.rglob("test_*.gd"))) if unit.is_dir() else 0


def count_refcounted_files(repo=REPO):
    """带 test_is_refcounted_not_node() 约定测试的测试文件数（硬约束 #3 的「长在 GUT 里的门」）。"""
    unit = repo / "godot" / "tests" / "unit"
    if not unit.is_dir():
        return 0
    return sum(1 for p in unit.rglob("test_*.gd") if "test_is_refcounted_not_node" in _read(p))


def list_all_python_gate_names(repo=REPO):
    """All `tools/check_*.py` stems on disk across both Godot and Bevy/Unified scopes."""
    tools_dir = repo / "tools"
    if not tools_dir.is_dir():
        return []
    return sorted(p.stem for p in tools_dir.glob("check_*.py"))


def list_bevy_gate_names(repo=REPO):
    """Bevy/Unified `tools/check_*.py` stems (separate from the Godot 9-gate baseline)."""
    tools_dir = repo / "tools"
    if not tools_dir.is_dir():
        return []
    return sorted(p.stem for p in tools_dir.glob("check_*.py") if _is_bevy_gate_file(p))


def list_gate_names(repo=REPO):
    """Godot 基线 `tools/check_*.py` 的文件名 stem（`check_rng` / `check_status_freshness` …），排序后返回。

    这是 `gate_python` 数的**同一组文件**，只是保留了名字而不只是个数——集合覆盖断言
    （scan_roster）就建在它上面，所以「有几道门」和「有哪几道门」永远同源，不会各自漂移。
    Bevy/Unified 治理门由 `list_bevy_gate_names()` 独立计数并随 `--facts` 一并汇报，
    未登记且无 `GATE_SCOPE = "bevy"` 标记的任何新增 `tools/check_*.py` 仍自动落入本清单。
    """
    tools_dir = repo / "tools"
    if not tools_dir.is_dir():
        return []
    return sorted(p.stem for p in tools_dir.glob("check_*.py") if not _is_bevy_gate_file(p))


def count_python_gates(repo=REPO):
    """Godot 基线 `tools/check_*.py` 的份数（**含本文件自己**——它自己也是一道 Python 门；刻意不写序号，
    序号会随新增门腐烂，而这里正是干这个的地方）。"""
    return len(list_gate_names(repo))


def count_bevy_python_gates(repo=REPO):
    """Bevy/Unified 治理面 `tools/check_*.py` 的份数。"""
    return len(list_bevy_gate_names(repo))


def measure(repo=REPO):
    """把所有「仓库里能数出来的数」一次数完，返回 fact 名 → int。"""
    py_gates = count_python_gates(repo)
    bevy_py_gates = count_bevy_python_gates(repo)
    adr_dir = repo / "docs" / "adr"
    reports_dir = repo / "reports"
    return {
        "test_total": count_gut_tests(repo),
        "test_files": count_test_files(repo),
        "refcounted_files": count_refcounted_files(repo),
        "gate_python": py_gates,
        # 非 Python 的两道：`--import` 类/资源注册 + GUT 单测。
        "gate_total": py_gates + 2,
        "bevy_python_gates": bevy_py_gates,
        "adr": len(list(adr_dir.glob("*.md"))) if adr_dir.is_dir() else 0,
        "reports": len(list(reports_dir.glob("*.md"))) if reports_dir.is_dir() else 0,
    }


FACT_SOURCE = {
    "test_total": "godot/tests/unit/ 的 `func test_` 计数",
    "test_files": "godot/tests/unit/test_*.gd 份数",
    "refcounted_files": "含 test_is_refcounted_not_node 的测试文件份数",
    "gate_python": "tools/check_*.py 中 Godot 基线 Python 门份数（不含 Bevy/Unified 门）",
    "gate_total": "Godot Python 门份数 + `--import` + GUT",
    "bevy_python_gates": "tools/check_*.py 中 Bevy/Unified 治理 Python 门份数",
    "adr": "docs/adr/*.md 份数",
    "reports": "reports/*.md 份数",
}

# --------------------------------------------------------------------------------------
# 匹配：文档里怎么写
# --------------------------------------------------------------------------------------

ZH_NUM = {
    "一": 1, "两": 2, "二": 2, "三": 3, "四": 4, "五": 5, "六": 6, "七": 7, "八": 8, "九": 9,
    "十": 10, "十一": 11, "十二": 12, "十三": 13, "十四": 14, "十五": 15, "十六": 16,
    "十七": 17, "十八": 18, "十九": 19, "二十": 20,
}
EN_NUM = {
    "one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7, "eight": 8,
    "nine": 9, "ten": 10, "eleven": 11, "twelve": 12, "thirteen": 13, "fourteen": 14,
    "fifteen": 15, "sixteen": 16, "seventeen": 17, "eighteen": 18, "nineteen": 19, "twenty": 20,
}

_ZH_ALT = "|".join(sorted(ZH_NUM, key=len, reverse=True))
_EN_ALT = "|".join(sorted(EN_NUM, key=len, reverse=True))

# 数字 token：阿拉伯数字 / 中文数词 / 英文数词（英文加词边界，防 "money" 里的 "one"）。
NUM = rf"(?P<num>\d{{1,5}}|{_ZH_ALT}|(?i:\b(?:{_EN_ALT})\b))"
NUM_D = r"(?P<num>\d{1,5})"          # 只认阿拉伯数字的场合
# token 间允许的分隔：空白、markdown 粗体星号、反引号、全角空格。不含 `+`（那是下界标记）。
SEP = r"[\s*`\u3000]*"
# 下界标记：紧跟数字之后。命中则该处只要求「实测 >= 文档值」。
LB = r"(?P<lb>[+＋]|多|余|以上)?"


def _n(numpat=NUM_D):
    """数字 + 可选下界标记 + 分隔。拼在单位前面。"""
    return numpat + SEP + LB + SEP


Rule = namedtuple("Rule", "fact pattern require forbid")


def _rule(fact, pattern, require=None, forbid=None):
    return Rule(fact, re.compile(pattern), require, forbid)


RULES = [
    # ---- 测试总数 ----
    _rule("test_total", _n() + r"条" + SEP + r"GUT"),                       # 1629 条 GUT / 1600+ 条 GUT
    _rule("test_total", r"GUT" + SEP + _n() + r"条"),                       # GUT 1629 条
    _rule("test_total", _n() + r"GUT" + SEP + r"(?:tests|全绿)"),           # 1600+ GUT tests / 1629 GUT 全绿
    _rule("test_total", r"(?:测试)?基线" + SEP + r"(?:是|为|=|：|:)?" + SEP + _n().rstrip()),  # 测试基线 **1629**
    _rule("test_total", _n() + r"测试数"),                                  # `1622` 测试数
    # ---- 门数 ----
    # 「N 道门」/「N 道自动门」。语境化子集（第N道 / 一道 / 内含·内部·顺序跑 三道）在 _skip_gate_ctx 里放行。
    _rule("gate_total", _n(NUM) + r"道" + SEP + r"(?:自动)?门"),
    # 门表行里的独立粗体计数：`| 自动门 | **七道** …` / `| Automated gates | **Seven** …`
    _rule("gate_total", r"\*\*" + NUM + r"\s*道?\*\*", require=("自动门", "Automated gates")),
    # ---- Python 门数 ----
    _rule("gate_python", _n(NUM) + r"道" + SEP + r"Python"),                # 五道 Python
    _rule("gate_python", r"\(" + _n(NUM) + r"Python"),                      # (five Python + --import + GUT)
    # ---- 测试文件数（与「带约定测试的文件数」是两个数，靠同行是否出现该函数名区分）----
    _rule("test_files", _n() + r"个测试文件", forbid=("test_is_refcounted_not_node",)),
    _rule("test_files", r"\(" + _n() + r"test files", forbid=("test_is_refcounted_not_node",)),
    _rule("refcounted_files", _n() + r"个测试文件", require=("test_is_refcounted_not_node",)),
    _rule("refcounted_files", r"in" + SEP + _n() + r"test files", require=("test_is_refcounted_not_node",)),
    # ---- ADR / 报告份数 ----
    _rule("adr", _n() + r"份" + SEP + r"ADR"),
    _rule("adr", _n() + r"份架构决策"),
    _rule("reports", _n() + r"份[^\n]{0,8}?(?:聚合报告|断言报告)"),
    # ---- 英文正文里的同义措辞（中文侧一直有门，英文侧此前整段没有）----
    # 只挑「量词短语本身就唯一指向该 fact」的三条：`automated gates`（裸 `gates` 会误伤
    # 「the three gates in sequence」这类 hook 内部子集）、`architecture decision records`、
    # `aggregated reports`。
    _rule("gate_total", _n(NUM) + r"(?i:automated)" + SEP + r"(?i:gates)"),
    _rule("adr", _n() + r"(?i:architecture)" + SEP + r"(?i:decision)" + SEP + r"(?i:records?)"),
    _rule("reports", _n() + r"(?i:aggregated)" + SEP + r"(?i:reports?)"),
]

# --------------------------------------------------------------------------------------
# 「标签 → 值」：名词在前、数字在后的写法（D-20 补的盲区）
# --------------------------------------------------------------------------------------
# **病灶**：上面 RULES 里的每一条都是「数字 + 量词 + 名词」的邻接模式，隐含要求**数字在名词之前**。
# 而这份仓库最常用的事实面板恰恰是反过来的——Markdown 表格行 `| 聚合报告 | 28 份 | … |`：
# 名词在标签列、数字在值列，中间隔着一个 `|`。README 的中英各一行因此**陈旧了三轮没人发现**，
# 而同一份 README 里「28 份聚合报告」（数字在前）那处一直被盯着。一道有盲区的门，对被漏掉的那一行
# 和一道不存在的门是一样的。
#
# **判据不是「表格」，而是「标签 → 值」结构**：一段文本先声明自己在数什么（标签），紧接着给出计数
# （值）。之所以落在这个结构上而不是「名词与数字同行即判定」——后者会把子集、并列项、链接里的数字
# 全卷进来，变成一道天天要人加豁免的门，而那种门会被训练成「红了就加一行」（G4 的教训）。
# 「标签 → 值」在 Markdown 里有两种可机械识别的载体，两者共用同一套判据：
#     1. **表格行**：第一个单元格 = 标签，紧随其后的那个单元格 = 值。
#     2. **定义行** `标签：值`（`- 聚合报告：28 份`）。同一个结构，换了个分隔符而已。
#
# 两条收紧条件把误报压到 0（实测：本判据在 6 份活文档上命中 8 处，其中 3 处是旧规则够不着的新增覆盖，
# 另 5 处与旧规则命中同一个数字（去重），**0 误报**）：
#     A. **标签必须整体等于**某个登记别名（归一化后精确相等），不是「含有」。否则
#        `| 3 | core 与 sim 不依赖场景树 | …**34 个测试文件**… |` 这种行会被整行当成对 3 的断言。
#     B. **计数必须是值区的开头**（只许隔着空白/`*`/反引号这类强调符）。两个作用：
#        - `| 聚合报告 | 28 份，其中 **20 份自带机器判定** |` 里的 20 是子集（自带判定的份数，
#          仓库根本数不出来），不是总数——只认开头就只认到 28。
#        - 挡住定义行里「标签后面接的不是计数」的正文，例如 `单元测试：跑 GUT 9.6.0` 会被
#          当成 test_total=9。**这类误报比漏报贵得多**，所以宁可放过 `| 聚合报告 | 共 28 份 |`
#          这种带前缀词的写法（实测 8 处命中的计数全都在值区开头，代价当前为 0）。
#
# 别名故意只登记「**整格就是这个名词**」的写法。没登记的 fact（gate_python / refcounted_files）是因为
# 它们在文档里**从不作为标签独立成格**，只作为括号里的补充（`**九道**（七道 Python + …）`）——
# 那种写法由上面的邻接规则覆盖，硬造一个标签别名只会增加没有实据的匹配面。

FACT_LABELS = {
    "test_total": ("单元测试", "测试总数", "unit tests"),
    "test_files": ("测试文件", "test files"),
    "gate_total": ("自动门", "自动门数", "automated gates"),
    "adr": ("架构决策记录", "adr", "architecture decision records"),
    "reports": ("聚合报告", "断言报告", "aggregated reports"),
}

LABEL_TO_FACT = {alias.lower(): fact for fact, aliases in FACT_LABELS.items() for alias in aliases}

_MD_LINK = re.compile(r"\[([^\]]*)\]\([^)]*\)")
_LABEL_NOISE = re.compile(r"[*`~　]")
_LABEL_LEAD = re.compile(r"^[\s>#*\-+—·]+")
_LABEL_TAIL = re.compile(r"[\s.。，,、]+$")
# 值区**开头**的计数：（强调符/空白）数字 + 可选下界标记。不强制量词——
# `| Architecture decision records | 6 |` 这类裸计数正是标签结构存在的理由（量词由标签给出了）。
VALUE_HEAD_COUNT = re.compile(SEP + NUM + SEP + LB)
# 定义行的标签不会很长；超过这个宽度基本就是正文而非标签，直接不当标签看（省一堆无谓匹配）。
LABEL_MAX_LEN = 40


def normalize_label(text):
    """把一格/一段标签文本归一成可精确比对的形式：去链接语法、去强调符、去列表前导符，转小写。"""
    s = _MD_LINK.sub(r"\1", text)
    s = _LABEL_NOISE.sub("", s)
    s = _LABEL_LEAD.sub("", s)
    s = _LABEL_TAIL.sub("", s)
    return s.strip().lower()


def label_value_spans(line):
    """产出该行里的 (标签文本, 值区起点, 值区终点)。见上方长注释里的两种载体。"""
    stripped = line.lstrip()
    if stripped.startswith("|"):
        bar = line.index("|")
        bounds, start = [], bar + 1
        for i in range(bar + 1, len(line)):
            if line[i] == "|":
                bounds.append((start, i))
                start = i + 1
        bounds.append((start, len(line)))
        if len(bounds) >= 2:
            yield line[bounds[0][0]:bounds[0][1]], bounds[1][0], bounds[1][1]
        return
    m = re.search(r"[：:]", line)
    if m and m.start() <= LABEL_MAX_LEN:
        yield line[:m.start()], m.end(), len(line)

# git hash 锚点：7–40 位十六进制、且同时含数字与字母（"added"/"decade" 这类纯字母词不算）。
_HEX_TOKEN = re.compile(r"(?:^|[^0-9A-Za-z_])([0-9a-f]{7,40})(?![0-9A-Za-z_])")
# 「N 道门」前面的语境化子集线索（说的不是门总数）。
_GATE_SUBSET_CUES = ("内含", "内部", "顺序跑", "其中")


def has_commit_anchor(line):
    """同一行是否带 git hash 锚点 → 该行的数字是「某次提交时的读数」，不会腐烂，放行。"""
    for m in _HEX_TOKEN.finditer(line):
        tok = m.group(1)
        if any(c.isdigit() for c in tok) and any(c.isalpha() for c in tok):
            return True
    return False


def parse_num(token):
    """'1629' / '七' / 'Seven' → int；无法解析返回 None。"""
    if token.isdigit():
        return int(token)
    if token in ZH_NUM:
        return ZH_NUM[token]
    return EN_NUM.get(token.lower())


def _skip_gate_ctx(line, start, value):
    """「N 道门」的语境化放行：序号（第N道门）、量词习语（一道门）、hook 内部那三道。"""
    if value == 1:
        return True
    prev = line[:start]
    if prev.endswith("第"):
        return True
    return any(cue in prev[-12:] for cue in _GATE_SUBSET_CUES)


Finding = namedtuple("Finding", "file line fact claimed actual lower_bound text")
# 一处断言命中：行号 · 行文本 · 哪个 fact · 文档声称的数 · 是不是下界写法。
Assertion = namedtuple("Assertion", "line text fact claimed lower_bound")


def _line_assertions(line, idx, fact_names, seen):
    """一行里的全部断言命中（已去重、已应用语境化放行），返回 [(fact, claimed, lower_bound)]。

    两遍：先跑邻接模式 RULES（数字在名词前），再跑「标签 → 值」（名词在数字前）。
    两遍共用同一个 `seen`，键含**该数字在行内的偏移**——同一个数字被两侧同时命中时只算一次
    （`| 架构决策记录 | 6 份 ADR |` 就同时满足两边）。
    """
    out = []

    def take(fact, m):
        claimed = parse_num(m.group("num"))
        if claimed is None:
            return
        start = m.start("num")
        if fact in ("gate_total", "gate_python") and _skip_gate_ctx(line, start, claimed):
            return
        key = (idx, fact, start)
        if key in seen:
            return
        seen.add(key)
        out.append((fact, claimed, bool(m.groupdict().get("lb"))))

    for rule in RULES:
        if rule.fact not in fact_names:
            continue
        if rule.require and not any(k in line for k in rule.require):
            continue
        if rule.forbid and any(k in line for k in rule.forbid):
            continue
        for m in rule.pattern.finditer(line):
            take(rule.fact, m)
    # 第二遍：名词在前、数字在后的「标签 → 值」写法。
    for label, vstart, vend in label_value_spans(line):
        fact = LABEL_TO_FACT.get(normalize_label(label))
        if fact is None or fact not in fact_names:
            continue
        m = VALUE_HEAD_COUNT.match(line, vstart, vend)       # 只认值区**开头**的计数
        if m is not None:
            take(fact, m)
    return out


def iter_assertions(text, fact_names):
    """产出该文档里**活的**断言（Assertion）。行级豁免（ignore 标记 / commit 锚点）在此统一应用。

    数字比对（scan_text）与集合覆盖（scan_roster）**共用这一个检测器**——这样「门认得出这条
    断言」与「门据此要求这份文档点名全部成员」永远是同一个判定，不会一边改了另一边没跟上。
    """
    lines = text.splitlines()
    seen = set()
    for idx, line in enumerate(lines, start=1):
        if IGNORE_MARK in line:
            continue
        if idx >= 2 and IGNORE_MARK in lines[idx - 2]:
            continue
        if has_commit_anchor(line):
            continue
        for fact, claimed, lower_bound in _line_assertions(line, idx, fact_names, seen):
            yield Assertion(idx, line, fact, claimed, lower_bound)


def scan_text(text, rel_path, facts):
    """扫一份文档的正文，返回 Finding 列表。facts 由 measure() 提供（可注入，便于单测）。"""
    findings = []
    for a in iter_assertions(text, set(facts)):
        actual = facts[a.fact]
        if a.claimed == actual or (a.lower_bound and a.claimed <= actual):
            continue
        findings.append(
            Finding(rel_path, a.line, a.fact, a.claimed, actual, a.lower_bound, a.text.strip()))
    return findings


# --------------------------------------------------------------------------------------
# 集合覆盖：数字有门，集合也要有门（D-22）
# --------------------------------------------------------------------------------------
# **病灶**：三份文档都写着「九道门」，而 `gate_total` **验证过那个数字是对的**。但 README 只点名了
# 5/7 个 `tools/check_*.py`，RUN_TESTS 与 CLAUDE 各 6/7，`check_status_freshness` 三份一份都没提。
# 也就是说：**「九道」这个数全绿，而九道里有两道从没被写进 README。** 数字会腐烂，我们给它建了门；
# 「这个数字对应的那一组东西」同样会腐烂，而它没有门。一道没人知道要跑的门 = 一条从没被执行过的纪律。
#
# **触发面 = 「这份文档声称了门数」**（`gate_total` 或 `gate_python`，由上面那个检测器识别，
# 不是另起一套匹配）。理由：**声称一个集合的基数，就是在承诺你知道这个集合的成员**。
# 之所以不用更宽的触发面（如「文档里出现过任一门名」或「出现过可跑的门命令」）——那会把
# 「某个 lab 的 SPEC 只提与它相关的那道门」也卷进来，逼人加豁免，而**一道天天要人加豁免的门
# 会被训练成「红了就加一行」**（G4 的教训）。没声称总数的文档（PROJECT_CHARTER、各 lab 的 SPEC）
# 不受这条管，这是刻意的。
#
# **「点名」= 正文里出现该门的文件名 stem**（`check_status_freshness`），不要求写成路径或命令：
#   - 太松的那一端已经被挡住：一句「详见 `tools/`」不含任何 stem，过不了。
#   - 不能更紧：ROADMAP 用 `check_gd / check_rng / …` 裸名罗列（无 `tools/` 前缀、无 `.py`），
#     那是完全合法的写法，判据要求路径或命令形式就会把它判红——**误报会训练人忽略这道门**。
#   - HTML 注释里的出现**不算**（`<!-- check_docs: ignore -->` 里的那个 `check_docs` 读者看不见，
#     它没有把任何人指向那道门）。
#   - 判据到此为止：**门只管集合全不全，「写得清不清楚」归 review。** 硬要求「stem 必须出现在一行
#     `python tools/...` 命令旁边」既会误伤裸名罗列，也照样能被一行假命令绕过——那是把可读性
#     伪装成可判定性。
#
# **输入面零手维护**：成员表就是 `list_gate_names()` 的实测清单，与 `gate_python` 数的是同一组文件。
# 新增一道门 → 所有声称总数的文档同时转红，红字直接点名缺的是哪一道。没有任何一张要人维护的名单
# （那张名单本身就会腐烂）。
#
# **其它类别刻意不做集合覆盖**（ADR / 聚合报告 / 测试文件）：理由见 RUN_TESTS §8，一句话是
# **风险不对称**——一道没被写进文档的门是一条从没跑过的纪律；一份没被列进索引的 ADR 只是少一个链接，
# 而 `docs/adr/` 目录本身就是完整清单。要求「说 28 份就列 28 个文件名」只会制造噪音。

# 门数断言：出现其中任一条，该文档就要点名全部门。
GATE_COUNT_FACTS = frozenset({"gate_total", "gate_python"})

_HTML_COMMENT = re.compile(r"<!--.*?-->", re.S)

Gap = namedtuple("Gap", "file line missing named total text")


def names_gate(text, gate):
    """该文档有没有「点名」这道门。判据见上方长注释：正文里出现它的 stem，HTML 注释不算。"""
    return gate in _HTML_COMMENT.sub("", text)


def scan_roster(text, rel_path, gate_names):
    """集合覆盖：声称了门数的文档必须点名每一个 `tools/check_*.py`。返回 [Gap]（每份文档至多一条）。

    只在**第一处**活的门数断言上报——README 有四处门数断言，报四遍同样的缺失只是噪音。
    """
    for a in iter_assertions(text, GATE_COUNT_FACTS):
        missing = tuple(g for g in gate_names if not names_gate(text, g))
        if not missing:
            return []
        return [Gap(rel_path, a.line, missing,
                    len(gate_names) - len(missing), len(gate_names), a.text.strip())]
    return []


# --------------------------------------------------------------------------------------
# 扫描
# --------------------------------------------------------------------------------------


def _resolve(p, repo):
    """(路径, 相对仓库根的展示名)；不存在返回 (None, None)。"""
    path = Path(p)
    if not path.is_absolute():
        path = repo / path
    if not path.is_file():
        return None, None
    try:
        rel = path.resolve().relative_to(repo).as_posix()
    except ValueError:
        rel = str(path)
    return path, rel


def scan_paths(paths, facts, repo=REPO):
    """paths = 绝对/相对路径列表。返回 (findings, 实际扫过的份数)。"""
    findings = []
    scanned = 0
    for p in paths:
        path, rel = _resolve(p, repo)
        if path is None:
            print(f"  SKIP  {p}（不存在）")
            continue
        scanned += 1
        findings.extend(scan_text(_read(path), rel, facts))
    return findings, scanned


def scan_roster_paths(paths, gate_names, repo=REPO):
    """同 scan_paths，但跑集合覆盖断言。返回 [Gap]（缺失路径静默跳过——scan_paths 已经打过 SKIP）。"""
    gaps = []
    for p in paths:
        path, rel = _resolve(p, repo)
        if path is None:
            continue
        gaps.extend(scan_roster(_read(path), rel, gate_names))
    return gaps


def format_finding(f):
    if f.lower_bound:
        why = f"下界写 {f.claimed}+，实测只有 {f.actual}（下界已不成立）"
    else:
        why = f"文档写 {f.claimed}，实测 {f.actual}"
    return f"  FAIL  [{f.fact}] {f.file}:{f.line}: {why} · 依据 {FACT_SOURCE[f.fact]}\n         > {f.text}"


def format_gap(g):
    """红字必须**点名缺的是哪一道门**——只说「集合不全」等于把门的活推回给读者去数。"""
    missing = "、".join(g.missing)
    return (f"  FAIL  [gate_roster] {g.file}:{g.line}: 这份文档声称了门数，却只点名了 "
            f"{g.named}/{g.total} 道，缺 {len(g.missing)} 道：{missing}"
            f" · 依据 tools/check_*.py 的实测清单\n"
            f"         > {g.text}")


def facts_line(facts):
    bevy_n = facts.get("bevy_python_gates", 0)
    return (f"实测：GUT {facts['test_total']} 条 · Godot 门 {facts['gate_total']} 道"
            f"（{facts['gate_python']} 道 Python + --import + GUT）"
            f" · Bevy/Unified Python 门 {bevy_n} 道"
            f" · 测试文件 {facts['test_files']} 个"
            f"（其中 {facts['refcounted_files']} 个带 refcounted 约定测试）"
            f" · ADR {facts['adr']} 份 · 聚合报告 {facts['reports']} 份")


def roster_line(gate_names):
    return f"Godot Python 门清单（声称了门数的文档必须逐个点名）：{' · '.join(gate_names)}"


def bevy_roster_line(bevy_gate_names):
    listed = " · ".join(bevy_gate_names) if bevy_gate_names else "(none)"
    return (f"Bevy/Unified Python gates (独立于 Godot 九道门基线的 Bevy/统一治理 Python 门清单): "
            f"{listed}")


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    facts = measure()
    gate_names = list_gate_names()
    bevy_gate_names = list_bevy_gate_names()
    if "--facts" in argv:
        print(facts_line(facts))
        print(roster_line(gate_names))
        print(bevy_roster_line(bevy_gate_names))
        return 0
    targets = argv if argv else DOC_TARGETS
    findings, scanned = scan_paths(targets, facts)
    gaps = scan_roster_paths(targets, gate_names)
    for f in findings:
        print(format_finding(f))
    for g in gaps:
        print(format_gap(g))
    print(f"check_docs: 扫描 {scanned} 份文档,{len(findings)} 处数字不一致,{len(gaps)} 处门集合不全")
    print(f"           {facts_line(facts)}")
    if findings:
        print("           修法：改成实测值，或换成不会腐烂的写法"
              "（下界 `1600+` / commit 锚点 `截至 <hash> 为 N` / `<!-- check_docs: ignore -->`）")
    if gaps:
        print(f"           {roster_line(gate_names)}")
        print("           修法：把缺的门写进这份文档（它做什么 / 什么时候跑 / 怎么跑），"
              "或删掉这里的门数断言——声称了总数就要点全成员。")
    return 1 if (findings or gaps) else 0


if __name__ == "__main__":
    sys.exit(main())
