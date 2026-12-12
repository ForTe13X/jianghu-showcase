#!/usr/bin/env python3
r"""跨 lab 边界门（CLAUDE.md 硬约束 #5 的门：「跨 lab 只准通过 contract 类型交互，
禁止 import 其他 lab 内部」）。五条硬约束里 #1 靠 review、#2 有 check_rng.py、#3 有
class_name/目录纪律、#4 有 check_content.py——本门补上 #5 这最后一块。

用法（与 check_gd.py/check_rng.py 一致）：
    python tools/check_lab_boundary.py                # 全量扫描 godot/core + godot/labs
    python tools/check_lab_boundary.py <file ...>     # 只扫指定文件（hook 用；绝对或仓库相对路径）

exit 0 = 无违规；exit 1 = 存在违规（打印 文件:行: 类名（owner: 对方 lab, 原因））。

判据（手写白名单，非机械推导）：
- "这个类在不在对方 CONTRACT 里" 不是判据——combat_lab 的 CONTRACT 几乎列了它全部的类，
  那条判据不区分任何东西（skeleton_lab CONTRACT §输入 W0-b 修订原话）。真正的判据是
  各 lab 自己在 ADR/CONTRACT/CLAUDE.md 里手写划定的边界（如 skeleton 的 ADR-0005 #9：
  渲染=播放 BattleReport，不是现场模拟）。本门只是把那份已经写在文档里的人工判据抄成
  WHITELIST 常量，变成机器可查——新增/收紧边界时改 WHITELIST + 对应文档，两处同步。
- 每个 lab 目录下 `class_name X` 声明，X 归该 lab 所有；`godot/core/` 视为特殊的
  「lab id = core」——它是所有 lab 之下的共享内核，被哪个 lab 引用都合法（WHITELIST 不
  需要声明 core，本门对"引用 core 的类"永远放行），但 **core 自己不准反过来引用任何
  lab 的类**（core 在所有 lab 之下，若引用了某个 lab = 依赖倒置，同样落在本门覆盖内、
  WHITELIST 无 "core" 条目 = 默认拒绝，天然生效不需特殊代码）。
- lab 引用**自己**的类——放行（同 lab 内部协作不是"跨 lab"）。
- lab 引用**另一个 lab** 的类：
  - 该类定义在对方的 `prototype/` 目录下——**恒定违规**，任何白名单都不能豁免
    （CLAUDE.md：「prototype 代码不得被 core 或其他 lab 引用」）。
  - 否则查 WHITELIST[本 lab][对方 lab]，类名在集合内——放行；不在——违规。
  - 本 lab 在 WHITELIST 里没有对方 lab 的条目——默认拒绝全部（fail-loud 默认值，同
    check_content R2/R3「未登记即拒绝」纪律，不是「没写=随便用」）。
- 只扫 `godot/core/**.gd` + `godot/labs/<lab>/**.gd`（不含 `godot/tests/`——测试目录
  不为单个 lab 所有，且实测里跨 lab 构造测试替身/真实对象是正当用法，归属边界对共享
  测试目录不适用；也不含以 `_` 开头的目录如 `_TEMPLATE`，那是脚手架非真实 lab）。
- 剥离字符串/注释后再匹配（状态机照搬 check_rng.py 的 strip_text，保持双胞胎实现同步）
  ——否则本仓库大量"同 combat XXX 分工"式类比注释会自我误报（实测 skeleton_lab 源码
  里对 combat_lab 禁用类的字面出现，绝大多数是解释性注释而非真实调用，逐条人工核对过）。

已知边界（对抗审查确认，静态正则够不到，靠 code review 兜底）：
- **别名/反射**：`var C = BattleView; C.new()`、`load("res://labs/combat_lab/battle_view.gd")`
  不报——本门只抓裸露的类名 token，不追踪变量别名或字符串路径 load。
- **鸭子类型/duck typing**：传一个满足相同接口但类名不同的对象绕过本门——静态扫描抓不到
  运行时类型，这是 code review 的职责，本门只保证「没有直接敲对方类名」。
"""

import re
import sys
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO = Path(__file__).resolve().parent.parent
GODOT_PROJ = REPO / "godot"
CORE_ROOT = GODOT_PROJ / "core"
LABS_ROOT = GODOT_PROJ / "labs"
SKIP_DIR_NAMES = {".godot", "addons"}

# 手写白名单：{本 lab: {对方 lab: {允许引用的类名, ...}}}。
# 未列出的 lab（含 "core"）默认对任何对方 lab 都是空集合 = 拒绝全部跨 lab 引用。
# skeleton_lab 条目抄自 godot/labs/skeleton_lab/CONTRACT.md §输入 与 CLAUDE.md：
#   - combat_lab（W0-b 修订判据：ADR-0005 #9，渲染=播放 BattleReport 不是现场模拟）；
#   - world_tile_lab（WT7a，2026-07-19）：类比判据，但 world_tile_lab 首版没有 combat 那种
#     「resolve 单入口 + 一串禁入结算内核」两层结构——WorldTileState/WorldTileDisplayFacts/
#     WorldGrid/TravelResolver/WorldTick 本身就是它对外的全部「读/投影/算一步」原语（CONTRACT
#     §输出类型逐项列出的公共面，没有
#     更深一层 ActionExecutor 式内部机制需要挡在外面），故四个全放行。TravelResolver 的
#     events（出行遭遇掷骰）在 skeleton 侧 WT7a 刻意不消费（出行→战斗竖切归 WT7b）。ADR-0007
#     已退役未实现的 local-map 幽灵接口；sim/world_sim_runner.gd 是一次性 headless 编排器，非契约类型，
#     不是消费入口，也无 class_name 可扫到。
#   - WorldEncounterTrigger（WT7b，2026-07-24）追加放行：判据同上——它是 world_tile_lab 的
#     `enc.*` 世界遭遇触发器**内容 def loader**（三字段 id/display_name/encounter_id，纯数据、无结算
#     内核），与 WorldTileState 同类（「读一个 world 内容 def」入口，不是「跑一步 world 模拟」引擎）。
#     WT7b 的出行→战斗竖切需要把 `enc.*` 解析成它指向的 `encounter.*` 战斗模板（SkeletonWorldEncounter
#     消费其 encounter_id 钩子）——WT7-design 时它没有 GDScript 消费者（TravelResolver 只当不透明字符串
#     抽取），WT7b 起有了，故补 loader（world_tile_lab/CONTRACT.md 已回填）+ 本条放行。
#   - crime_law_lab（CL7a，2026-07-25）：`ClWantedState` 放行——skeleton 集成 crime_law_lab 的地基阶段，
#     GameState 顶层 `wanted` 子树由 `ClWantedState.new_empty()` 播种、`SkeletonGameState.is_valid` 委托
#     `ClWantedState.is_valid` 深校验（其类注释明写「CL7 skeleton 集成时由 SkeletonGameState.is_valid
#     传 state["wanted"] 调用本函数」的对接落点）。它是 crime_law_lab 的玩家通缉聚合**数据/形状类型**（纯
#     RefCounted + 归一化 loader + shape gate，无结算内核），与 WorldTileState/EncounterSetup 同类「读/校验
#     一个内容/状态 def」入口。注：crime 追捕触发器复用 world_tile_lab 的 `WorldEncounterTrigger` schema，
#     故 SkeletonWorldEncounter 读 crime_law_lab 的 data/encounter_triggers/*.json 不引入 crime 侧 class_name。
#   - crime_law_lab（CL7b，2026-07-25）追加 `ClLawSim`：犯罪接入的**动态阶段**——`SkeletonGameState.move_to`
#     现消费 `ClLawSim.day_tick`（逐日循环内 wanted.* 衰减）+ `ClLawSim.roll_pursuit`（到达后掷 crime 流判追捕，
#     产 enc.* seam 信号交 Main 路由到战斗屏）。它是 crime_law_lab 的执法日 tick / 追捕掷骰**求值原语**（返回
#     WorldDelta 数组或 seam dict，不 mutate、无结算内核），与 world_tile_lab 的 `WorldTick`/`TravelResolver`
#     同类「跑一步 world/law 求值」入口，无更深一层需挡在外面的机制，故放行（skeleton CONTRACT 已回填）。
#     白名单反映实际消费不预支——CL7a 只放行 ClWantedState，CL7b 真消费 ClLawSim 才追加。
#   - crime_law_lab（玩家犯案入口，2026-07-25）追加 `ClCrimeLedger`/`ClCrimeEvent`/`ClCrimeDef`：skeleton 补上
#     「玩家在游戏内犯罪」的 UI 触发点——世界屏「作恶」按钮 → Main `_on_crime_requested` 构造 `ClCrimeEvent`
#     → `ClCrimeLedger.commit` 产 WorldDelta → `Reducer.apply` 抬 wanted/law_heat（硬约束 #1，不直接写 state）；
#     `ClCrimeDef` 是罪行目录 def（`SkeletonGameState.load_crime_defs` 读 crime_law_lab data/crimes/*.json）。三者
#     与 CL7a/CL7b 的 ClWantedState/ClLawSim 同类：CrimeDef=纯数据内容 def loader、CrimeEvent=纯数据运行时记录
#     loader、CrimeLedger=只产 WorldDelta 不 mutate 的作恶求值原语，均无结算内核，与 WorldTileState/WorldTick
#     同类「读/校验/跑一步」入口（skeleton CONTRACT 已回填）。白名单反映实际消费不预支。
#   - loot_lab（L9a 搜刮闭环，2026-07-25）：`LtInventory`/`LtItemDef`/`LtLootTableDef`/`LtLootSystem`/
#     `LtLootLedger` 放行——skeleton 把 loot_lab 的 L1–L5 内核接到玩家面前的那条线：GameState 顶层
#     `inventory` 子树由 `LtInventory.new_empty()` 播种、`SkeletonGameState.is_valid` 委托
#     `LtInventory.is_valid` 深校验（同 CL7a 接 ClWantedState 的先例，其类注释明写「L9 skeleton 集成」落点）；
#     `SkeletonGameState.load_item_defs/load_loot_tables` 走两个 def 的 `from_json_string` 读 loot_lab 的
#     data/items、data/loot（同 `_seed_world_tiles` 读 world_tile_lab data/tiles、`load_crime_defs` 读
#     crime_law_lab data/crimes 的「读对方 data/ 是公共面消费」惯例，**只读不写**）；
#     `SkeletonGameState.scavenge` 消费 `LtLootSystem.roll`（掷 loot 流）+ `LtLootLedger.grant`（产 WorldDelta）。
#     五者与既有放行项同类：ItemDef/LootTableDef=纯数据内容 def loader、Inventory=状态形状类（shape gate，
#     无结算内核）、LootSystem=一次掷骰求值原语、LootLedger=只产 WorldDelta 不 mutate 的结算求值原语，
#     均无更深一层需挡在外面的机制（对齐 loot_lab/CONTRACT.md「④ check_lab_boundary 预案」列出的同一份清单）。
#   - loot_lab（L9b 装备面板 + augment 接入，2026-07-25）追加 `LtBuildAssembler`：L9a 刻意没放行它（「白名单
#     反映实际消费不预支」），L9b 真消费了才追加——`SkeletonWorldEncounter.assemble` 现在对**玩家侧单位的
#     character** 调 `LtBuildAssembler.augment`（把已装备物品的 stat_mods 叠进 `character.stats`、grant_status
#     按 status_id merge 进 `character.statuses`），使装备价值经两条既有 combat 通道下沉进战斗。判据同上：
#     它是纯静态**每战投影求值原语**（只造 raw Dictionary、不 mutate 入参、零 RNG、不引任何 combat class_name、
#     无结算内核），与 `LtLootLedger`（只产 WorldDelta）/ `LtLootSystem`（一次掷骰）同类。
#     （对齐 loot_lab/CONTRACT.md「④ check_lab_boundary 预案」预列的四类清单，至此全部兑现。）
# 改边界先改对应 lab 的 CONTRACT/CLAUDE.md 再改这里。
WHITELIST = {
    "skeleton_lab": {
        "combat_rt_lab": {"RtBattleSession", "RtGridRules"},
		"combat_lab": {
			"BattleSim", "BattleAssembler", "EncounterSetup",
			"SkillDef", "StatusDef", "MindlawDef", "TacticalMapSpec",
			"CbtBuildPreview", "CbtDefeatAnalysis",
		},
        "world_tile_lab": {
            "WorldTileState", "WorldGrid", "TravelResolver", "WorldTick",
            "WorldEncounterTrigger", "WorldTileDisplayFacts", "WorldQingheHexRegion",
        },
        "crime_law_lab": {
            "ClWantedState",
            "ClLawSim",
            "ClCrimeLedger",
            "ClCrimeEvent",
            "ClCrimeDef",
        },
        "loot_lab": {
            "LtInventory",
            "LtItemDef",
            "LtLootTableDef",
            "LtLootSystem",
            "LtLootLedger",
            "LtBuildAssembler",
            # ADR-0043: source-checked public rich ownership/planning APIs.
            "LtInventoryV2", "LtInventoryLedgerV2",
            "LtRichBuildCatalog", "LtRichBuildCatalogV2", "LtInventoryStudyV2", "LtEquipmentResolver",
        },
    },
}

_CLASS_NAME_DECL = re.compile(r"^class_name\s+(\w+)", re.MULTILINE)


def strip_text(text: str) -> str:
    """把字符串字面量（单/双/三引号，跨行）与 # 注释的内容抹成空白，保留换行以对齐行号。
    与 check_rng.py 的同名函数保持一致实现（双胞胎，改一处需同步另一处）。"""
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


def rel(f: Path) -> str:
    return f.relative_to(GODOT_PROJ).as_posix()


def _scan_units() -> list[tuple[str, Path]]:
    """返回 [(lab_id, 根目录)]——"core" 一个 + labs/ 下每个非 "_" 前缀目录一个。"""
    units = [("core", CORE_ROOT)]
    if LABS_ROOT.exists():
        for d in sorted(LABS_ROOT.iterdir()):
            if d.is_dir() and not d.name.startswith("_"):
                units.append((d.name, d))
    return units


def _discover_gd(root: Path) -> list[Path]:
    found: list[Path] = []
    if not root.exists():
        return found
    pending = [root]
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


def lab_id_of(f: Path) -> str | None:
    """给定 godot/ 下的文件路径，返回其所属 lab id（"core" 或 labs/<lab> 的 <lab>），
    不在这两个受管子树内（如 godot/tests、godot/data）返回 None。"""
    try:
        f.relative_to(CORE_ROOT)
        return "core"
    except ValueError:
        pass
    try:
        r = f.relative_to(LABS_ROOT)
    except ValueError:
        return None
    if not r.parts or r.parts[0].startswith("_"):
        return None
    return r.parts[0]


def is_prototype_path(f: Path, lab: str) -> bool:
    if lab == "core":
        return False
    try:
        return "prototype" in f.relative_to(LABS_ROOT / lab).parts
    except ValueError:
        return False


def build_class_registry() -> tuple[dict[str, str], dict[str, bool]]:
    """全仓库扫一遍 `class_name` 声明，建 类名->owner lab id / 类名->是否 prototype 内。"""
    owner: dict[str, str] = {}
    proto: dict[str, bool] = {}
    for lab, root in _scan_units():
        for f in _discover_gd(root):
            text = f.read_text(encoding="utf-8", errors="replace")
            for m in _CLASS_NAME_DECL.finditer(strip_text(text)):
                cname = m.group(1)
                owner[cname] = lab
                proto[cname] = is_prototype_path(f, lab)
    return owner, proto


def violations_in(f: Path, lab: str, owner: dict[str, str], proto: dict[str, bool],
                   pattern: re.Pattern) -> list[tuple[int, str, str]]:
    """扫单个文件，返回 [(行号, 类名, 原因)]。"""
    text = f.read_text(encoding="utf-8", errors="replace")
    stripped_lines = strip_text(text).split("\n")
    hits: list[tuple[int, str, str]] = []
    for i, line in enumerate(stripped_lines):
        for m in pattern.finditer(line):
            cname = m.group(1)
            owner_lab = owner.get(cname)
            if owner_lab is None or owner_lab == lab or owner_lab == "core":
                continue  # 未知类（不应发生）/ 同 lab 自引用 / 引用 core：均放行
            if proto.get(cname):
                hits.append((i + 1, cname, f"owner={owner_lab}/prototype，禁止跨 lab 引用"))
                continue
            allowed = WHITELIST.get(lab, {}).get(owner_lab, set())
            if cname not in allowed:
                hits.append((i + 1, cname, f"owner={owner_lab}，未在 {lab} 白名单声明"))
    return hits


def ignore_reason(f: Path) -> str | None:
    parts = f.relative_to(GODOT_PROJ).parts
    d = GODOT_PROJ
    for part in parts[:-1]:
        if part in SKIP_DIR_NAMES:
            return f"{part}/ 下，门禁不覆盖"
        d = d / part
        if (d / ".gdignore").exists():
            return ".gdignore 目录，门禁不覆盖"
    return None


def main() -> int:
    argv = sys.argv[1:]
    owner, proto = build_class_registry()
    # 只需要对"其他 lab 拥有的类"建一次全局匹配 pattern，逐文件复用。
    non_core_classes = [c for c, o in owner.items() if o != "core"]
    if non_core_classes:
        pattern = re.compile(r"\b(" + "|".join(re.escape(c) for c in
                              sorted(non_core_classes, key=len, reverse=True)) + r")\b")
    else:
        pattern = re.compile(r"(?!)")  # 空注册表：永不匹配

    checks: list[tuple[Path, str]] = []  # (file, lab_id)
    if argv:
        for a in argv:
            f = (Path(a) if Path(a).is_absolute() else REPO / a).resolve()
            try:
                r = rel(f)
            except ValueError:
                continue  # 不在 godot/ 内——本门不管，静默跳过
            if f.suffix != ".gd":
                continue  # hook 只喂 .gd，其余静默跳过
            lab = lab_id_of(f)
            if lab is None:
                pass  # godot/ 内但不在 core/labs 子树（如 tests/、data/）——静默跳过
            elif not f.is_file():
                print(f"  SKIP  res://{r}（文件不存在）")
            elif reason := ignore_reason(f):
                print(f"  SKIP  res://{r}（{reason}）")
            else:
                checks.append((f, lab))
    else:
        for lab, root in _scan_units():
            for f in _discover_gd(root):
                checks.append((f, lab))

    total_viol = 0
    for f, lab in checks:
        for lineno, cname, why in violations_in(f, lab, owner, proto, pattern):
            total_viol += 1
            print(f"  FAIL  res://{rel(f)}:{lineno}: {cname}（{why}）")
    print(f"check_lab_boundary: 扫描 {len(checks)} 个文件,{total_viol} 处违规")
    if total_viol:
        print("        跨 lab 只准通过 contract 类型交互——改 WHITELIST 常量前先改对应 lab 的 CONTRACT/CLAUDE.md")
    return 1 if total_viol else 0


if __name__ == "__main__":
    sys.exit(main())
