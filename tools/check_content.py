#!/usr/bin/env python3
r"""内容 linter（BACKLOG C1；前 4 条规则）。静态校验 combat 内容数据文件（SkillDef / LoadoutDef …），
落地 CLAUDE.md #4「引用必须可被 linter 检查」+ combat_lab CONTRACT 的词库分离纪律。与 GDScript loader
互补：loader 做**单对象**结构 + 数值归一化（运行时路径）；本 linter 做**跨文件/跨内容集**的静态门。

十条规则（rule code）：
    R1 ID 重复     每个内容集声明一个 id 字段（skill_def=id / loadout_def=character_id）；
                   全体内容 ID 全局唯一（ID 永不复用，ids_and_tags §1）。
    R2 引用存在     schema `lint.ref_fields` 声明的引用字段，非空值必须解析到一个**同类别**的已存在 ID。
                   引用类别在当前扫描集里无任何内容时（如 light/npc/status 尚未成型）→ 记 SKIP，不误报。
                   C4 起 loadout.passive_id → mindlaw 可解析（mindlaw 内容成型）。
    R3 tag 注册     schema `lint.tag_fields` 声明的 tag 数组字段，每个 tag 必须登记于 tag_registry.json 的指定域。
    R4 权重>0      schema `lint.weight_fields` 声明的字段必须是正整数（对齐 RngStream.pick_weighted 前提；
                   loot/增援权重等，C1 内容暂无 weight 字段，规则引擎就位、由单测 fixture 覆盖）。
    R5 词库成员     schema `lint.registry_fields` 声明的字段，非空值必须属于指定**固定 registry**（闭集词库）。
                   与 R2 不同：registry 是恒存在的词库权威（如 target_rule 12 规则库），不因内容缺失而 SKIP。
                   C3 覆盖 target_rules_allowed / target_rule_default / slots[].target_rule → target_rule registry。
    R6 概率端点     schema `lint.bp_endpoint_fields` 声明的万分比概率字段，若显式给出必须 ∈ [1, 10000]。
                   （DP2 §10.3，S0 加）**为什么禁 0**：概率端点的全域约定是「0 → 不掷骰、false；1..9999 → 恰掷
                   一次；10000 → 不掷骰、true」。上端点已是**既成事实**（`_apply_one_effect` 的 `if chance <
                   BP_MAX` 对 10000 就不掷，seed 内容 8 处全走该路径）；**下端点缺口** = 现 `chance: 0` 会掷一次
                   且必失败 = **白耗一格 battle 流** → 之后所有掷骰全体偏移（RNG 流扰动，铁则 2 的断言杀手）。
                   补法是**加 linter 规则**而非改代码特判：现内容无一处为 0 → **加规则 = 行为零变**。
                   要「永不触发」请删除该 effect，不要写 0。
    R7 配对同构     schema `lint.pairing` 声明的 case 配对规则（manifest v0，DP2 §15.3；⚠️ 设计文档原编号
                   R6，因本文件的 R6 概率端点先落地占号，按落地序改判 R7，见 combat_lab CONTRACT）。同
                   `pair_id`（`lint.pairing.group_by`）的多个 case，其 `base_scenario`（`ref_path`）引用的
                   同类别（`ref_category`）内容，除 `ignore_fields` 声明的允许差异（如 `units[].loadout_id`）
                   外必须逐字段相同（拓扑/敌方 roster/玩家基础 stats/objective/escape_threshold 等）；另外
                   case 自身的 `same_fields`（如 `seed_start`/`runs`，seed window）也须逐 pair 一致。
                   堵「A/B 其实不是同一盘」——静态可判，取代人工保证同构。
    R8 反向覆盖     schema `lint.coverage.required_referrers` 声明的内容集，其**每个 ID 必须至少被声明的
                   引用方类别之一引用一次**（any-of）。R1–R7 全是**正向**问「引用指得到吗」；R8 是唯一
                   一条**反向**问「存在的东西够得着吗」——**门全绿、内容全合法，那件东西却不在游戏里**
                   （EXEC_PLAN 第二轮复盘 G6：30 件装备只有 28 件被掉表引用，2 件孤儿玩家永远拿不到）。
                   **保守纪律（宁可漏报不要误报）**：只对「获取通道唯一且已成型」的类别声明——
                   `item.*`←`loot.*`、`loot.*`←`tile.*`（两条合起来才闭合，见下）；**不**对 skill/status/
                   mindlaw/encounter/arena/crime 等声明——那些链路更长（skill←loadout←encounter）或有
                   代码侧调用者（sim_runner/shot_runner 按名字点 encounter），「暂时没被用到」在开发期正常，
                   纳入 = 训练所有人忽略这道门。
                   SKIP 面同 R2：required_referrers 声明的类别在当前扫描集里**无任何内容**（如 tile 尚未
                   成型）→ 整集跳过，不误报。另有**配置自检**：引用方类别有内容、却没有任何该类别的内容集
                   声明指向本类别的 `ref_fields` → 报一条 R8（覆盖率无从校验 ≠ 覆盖率通过，防「门恒绿」）。
    R9 禁止引用方   schema `lint.forbidden_referrers` 声明：本内容集里**带某字段**（`when_field` 非空）的
                   内容，**不得**被指定类别（`category`）在指定路径（`path`）上引用。R8 是「够得着吗」，
                   R9 是它的**反面**——「这东西不该出现在那个位置」。
                   落地用例（D-4a，唯一一条）：`item.*` 里带 `consume_effects` 的**恢复品**，不得进
                   `loot.*` 的 `guaranteed[]` **保底掉落**。理由（写在 item schema 那条声明的 doc 里）：
                   保底是**确定性速率下界**（每搜一次必得），恢复品价值随数量**线性叠加**，两者相乘 =
                   玩家每天必得 N 点血 = 「磨时间」重新变成最优解，而那正是 D-2 刚修掉的头号结构问题。
                   `entries[]` 掷骰池不受限（恢复品可以掉，只是不保证掉）。一般形式：**保底只放价值
                   饱和的东西**（装备一个槽只能装一件、功法只能参悟一次）。
                   **为什么必须是 linter 而不是 loader**：loader 只看单个对象，而这条规则是
                   「item 的字段 × loot 表的引用位置」——跨内容集，结构上只有本门看得见（同 R8）。
                   SKIP 面同 R2/R8：引用方类别在当前扫描集里无任何内容 → 无从校验，静默跳过。

R10 是 ADR-0016 专用空间内容门：全部 SkillDef v2 的 cue 合法且互异，
所有 arena v2 encounter 的全部 wave/loadout/skill 闭包只接受 v2 skill。
既有 R1–R9 规则是 schema 驱动的：每个 schema 的 `lint` 段声明该类型的 id/ref/tag/weight/registry/coverage 字段（含路径语法
`slots[].skill_id`）——单一权威，新增内容类型 = 加 schema + 注解，linter 自动接管（R8 同理：类别名只出现在 schema，
R1–R9 零硬编码类别）。内容文件按**目录**归型（skills/→skill_def…），故内容文件是纯 def 对象（无 type 判别字段），
GDScript loader 可直接加载。

用法（与 check_rng.py 一致）：
    python tools/check_content.py            # 全量扫描（无参）
    python tools/check_content.py --verbose  # 额外逐条打印 SKIP 面（哪个引用方的哪个字段指向哪个空类别）
exit 0 = 无违规（SKIP 不算）；exit 1 = 存在违规（打印 文件 · 规则 · 说明）。
汇总行恒打 SKIP 构成（按目标类别），G6 加：「44 处 SKIP」长期不变却没人知道里面装的是什么 = 又一处哑巴门。

不做（C1 范围外，留后续 linter 规则）：ID 的 category.namespace.name 文法与 namespace 白名单校验；
target_rule/条件是否属 12 词库；effect.status 引用（status 内容成型后接入 ref_fields）。
R8 不做**单个 ID 的豁免开关**（`"coverage_exempt": true` 之类）：那等于把门的判据交给被门管的内容，
一旦开口就会被用来消音。新增获取通道（战后掉落/市场/送礼）时把**通道类别** append 进 required_referrers。
"""

import copy
import json
import re
import sys
from collections import Counter, namedtuple
from pathlib import Path

sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO = Path(__file__).resolve().parent.parent
GODOT_PROJ = REPO / "godot"

# 内容集：目录（含纯 def 的 *.json）→ 描述该类型的 schema（含 lint 段）。相对 godot/。
CONTENT_SETS = [
    ("labs/combat_lab/data/skills", "labs/combat_lab/data/schemas/skill_def.schema.json"),
    ("labs/combat_lab/data/loadouts", "labs/combat_lab/data/schemas/loadout_def.schema.json"),
    ("labs/combat_lab/data/arenas", "labs/combat_lab/data/schemas/tactical_map_spec.schema.json"),
    ("labs/combat_lab/data/mindlaws", "labs/combat_lab/data/schemas/mindlaw_def.schema.json"),
    ("labs/combat_lab/data/statuses", "labs/combat_lab/data/schemas/status_def.schema.json"),
    ("labs/combat_lab/data/encounters", "labs/combat_lab/data/schemas/encounter_setup.schema.json"),
    ("labs/combat_lab/data/validation", "labs/combat_lab/data/schemas/validation_case.schema.json"),
    ("labs/world_tile_lab/data/tiles", "labs/world_tile_lab/data/schemas/world_tile_state.schema.json"),
    # Explicit new-profile source definitions, excluded from historical seven-tile initialization.
    ("labs/world_tile_lab/data/hex_tiles", "labs/world_tile_lab/data/schemas/world_tile_state.schema.json"),
    ("labs/world_tile_lab/data/encounter_triggers", "labs/world_tile_lab/data/schemas/world_encounter_trigger.schema.json"),
    ("labs/crime_law_lab/data/crimes", "labs/crime_law_lab/data/schemas/crime_def.schema.json"),
    # 六扇门追捕触发器（CL5）：复用 world_tile_lab 的 WorldEncounterTrigger schema（同一物，不新建），
    # R2 encounter_id → encounter 跨 lab 解析到 combat_lab/data/encounters（同 world_tile 触发器惯例）。
    ("labs/crime_law_lab/data/encounter_triggers", "labs/world_tile_lab/data/schemas/world_encounter_trigger.schema.json"),
    # loot_lab 物品目录（L1）：R2 grant_status_ids→status、grant_skill_ids/learn_skill_id→skill 跨 lab 解析到
    # combat_lab/data/{statuses,skills}（同 crime enc→combat 先例）；R3 tags→economy 域；R5 item_type/equip_slot/
    # rarity→loot_registry 三闭集（L2 翻开，equip_slot 对 consumable/manual 缺省/null → R5 空值跳过）。
    ("labs/loot_lab/data/items", "labs/loot_lab/data/schemas/item_def.schema.json"),
    # loot_lab 掉表（L2）：R1 loot.* ID 重复 / R2 entries[].item_id·guaranteed[]→item 跨 lab 解析到 loot_lab/data/items
    # (L1 seed) / R4 entries[].weight>0。loot 类别成型 → tile 的 loot_tables[]→loot（world_tile_state schema）
    # 从 SKIP 翻真校验（5 处 tile 悬空引用由本棒 5 张 farm 掉表解析，闭合 tile→loot R2 回环）。
    ("labs/loot_lab/data/loot", "labs/loot_lab/data/schemas/loot_table_def.schema.json"),
]
TAG_REGISTRY = "data/tags/tag_registry.json"
# 固定 registry（闭集词库）：name → JSON 路径（相对 godot/）。R5 校验成员归属。
# 值有两形：
#   · str 路径                → 读该 JSON 的 rules[].id 为词库项（单闭集，terrain/target_rule/… 惯例）。
#   · (相对路径, section) 元组 → 读该 JSON 顶层 <section> 数组的 [].id（多闭集单文件，loot_registry 惯例：
#                               一个 loot_registry.json 承载 item_type/equip_slot/rarity 三个独立闭集 section，
#                               各为 [{id, doc}] 数组，仅顶层键名从 rules 换成 section 名）。
REGISTRIES = {
    "target_rule": "labs/combat_lab/data/registries/target_rule_registry.json",
    "condition": "labs/combat_lab/data/registries/condition_registry.json",
    "archetype": "labs/combat_lab/data/registries/archetype_registry.json",
    "element": "labs/combat_lab/data/registries/element_registry.json",
    "terrain": "labs/world_tile_lab/data/registries/terrain_registry.json",
    # loot_lab 物品/掉落三闭集（L2）：同一 loot_registry.json 的三个 section。item schema lint.registry_fields
    # 声明 item_type→item_type / equip_slot→equip_slot / rarity→rarity。与 LtItemDef 常量由 GUT drift 门锁死。
    "item_type": ("labs/loot_lab/data/registries/loot_registry.json", "item_type"),
    "equip_slot": ("labs/loot_lab/data/registries/loot_registry.json", "equip_slot"),
    "rarity": ("labs/loot_lab/data/registries/loot_registry.json", "rarity"),
}

BP_MAX = 10000  # 万分比满值（对齐 SkillDef.BASIS_POINTS_MAX / BattleSim.BP_MAX）

Finding = namedtuple("Finding", ["file", "rule", "message"])


class SkipTally(int):
    """SKIP 计数：**整数值 = R2 因类别无内容跳过的引用处数**（保持既有 `skips` 契约：调用方/单测的
    `skips == 0`、`if skips` 一字不改），另挂两份明细供汇总行拆解（G6：让「44 处 SKIP」说得出构成）：

      · `by_ref`      Counter[(目标类别, 引用方类别, 引用字段路径)] → 处数   （R2 跳过面）
      · `by_coverage` Counter[(本类别, 声明的引用方类别元组)] → 内容个数     （R8 跳过面，不计入整数值）

    用 int 子类而非 namedtuple/dict，是为了让「跳过总数」这个既有语义**原地**保持可比较、可真值判断——
    新增明细是纯附加信息，不改任何调用点的形状。
    （注：int 是变长内建类型，子类**不能**声明非空 `__slots__`——只能走默认 `__dict__`。）"""

    def __new__(cls, by_ref=None, by_coverage=None):
        by_ref = Counter(by_ref or {})
        obj = super().__new__(cls, sum(by_ref.values()))
        obj.by_ref = by_ref
        obj.by_coverage = Counter(by_coverage or {})
        return obj


def resolve_path(obj, path):
    """迷你路径解析：段以 `.` 分隔，段可带 `[]` 后缀表示「遍历该数组再继续」。
    返回 [(value, location_str), ...]；路径中途缺键/类型不符则该分支静默丢弃（结构校验归 loader）。
    例：'slots[].skill_id' → 每个 slot 的 skill_id；'tags' → tags 数组本身。"""
    results = [(obj, "")]
    for seg in path.split("."):
        is_array = seg.endswith("[]")
        key = seg[:-2] if is_array else seg
        nxt = []
        for cur, loc in results:
            if not isinstance(cur, dict) or key not in cur:
                continue
            val = cur[key]
            newloc = f"{loc}.{key}" if loc else key
            if is_array:
                if not isinstance(val, list):
                    continue
                for i, elem in enumerate(val):
                    nxt.append((elem, f"{newloc}[{i}]"))
            else:
                nxt.append((val, newloc))
        results = nxt
    return results


def _delete_path(obj, path):
    """按 resolve_path 同款路径 DSL，原地删除匹配到的叶键（用于 R7 剥离『允许差异』字段后再比较）。
    中途缺键/类型不符 → 静默跳过该分支（与 resolve_path 一致，宽松失败）。"""
    segs = path.split(".")
    cur_list = [obj]
    for i, seg in enumerate(segs):
        is_array = seg.endswith("[]")
        key = seg[:-2] if is_array else seg
        is_last = i == len(segs) - 1
        nxt = []
        for cur in cur_list:
            if not isinstance(cur, dict) or key not in cur:
                continue
            if is_last:
                del cur[key]
                continue
            val = cur[key]
            if is_array:
                if isinstance(val, list):
                    nxt.extend(val)
            else:
                nxt.append(val)
        cur_list = nxt


def _strip_ignored(obj, ignore_fields):
    """深拷贝 obj 后删除 ignore_fields 声明的路径，供 R7 做『除允许差异外逐字段相同』比较。"""
    stripped = copy.deepcopy(obj)
    for path in ignore_fields:
        _delete_path(stripped, path)
    return stripped


def _category_of(content_id):
    """内容 ID 的类别 = 第一段（skill.palm.x → skill）。"""
    return content_id.split(".", 1)[0] if isinstance(content_id, str) else ""


def _is_positive_int(val):
    """JSON 数值：int（非 bool）或整数值 float，且 > 0。"""
    if isinstance(val, bool):
        return False
    if isinstance(val, int):
        return val > 0
    if isinstance(val, float) and val.is_integer():
        return int(val) > 0
    return False


def _short_doc(doc, limit=80):
    """schema 的 `doc` 往往是整段设计理由（R8 的 coverage.doc 有好几百字）。违规行只取**第一小节**
    （首个 `——`/`。` 之前）并截断——门的输出要能一眼扫完，理由全文留在 schema 里。"""
    if not isinstance(doc, str) or not doc.strip():
        return ""
    head = doc.strip()
    for sep in ("——", "。"):
        if sep in head:
            head = head.split(sep, 1)[0].strip()
    return head[:limit] + "…" if len(head) > limit else head


def _as_int(val):
    """JSON 数值 → int（非 bool 的 int，或整数值 float）；否则 None。JSON 把整数解析为 float，故须回收。"""
    if isinstance(val, bool):
        return None
    if isinstance(val, int):
        return val
    if isinstance(val, float) and val.is_integer():
        return int(val)
    return None


def _spatial_findings(loaded_sets, objs_by_id, id_files):
    """R10: ADR-0016 global cues and every spatial encounter's full skill closure.

    This bounded combat rule is independent of the product menu and renderer.
    R1-R9 remain schema-driven and keep their existing meanings.
    """
    out = []
    cue_owner = {}
    for content in loaded_sets:
        if content["lint"].get("id_field") != "id":
            continue
        for definition in content["defs"]:
            obj, file = definition["obj"], definition["file"]
            identity = obj.get("id")
            if _category_of(identity) != "skill" or _as_int(obj.get("schema_version")) != 2:
                continue
            cue = obj.get("animation_cue")
            if not isinstance(cue, str) or not re.fullmatch(r"[a-z][a-z0-9_]*", cue) or cue == "basic_attack":
                out.append(Finding(file, "R10", "SkillDef v2 requires a nonreserved animation_cue token"))
            elif cue in cue_owner:
                out.append(Finding(file, "R10", f"animation_cue '{cue}' duplicates {cue_owner[cue]}"))
            else:
                cue_owner[cue] = identity
    for identity, encounter in objs_by_id.items():
        if _category_of(identity) != "encounter":
            continue
        topology = encounter.get("topology_id")
        arena = objs_by_id.get(topology, {}) if isinstance(topology, str) else {}
        if _as_int(arena.get("schema_version")) != 2:
            continue
        file = id_files[identity][0]
        units = encounter.get("units")
        if not isinstance(units, list) or not units:
            out.append(Finding(file, "R10", "spatial encounter requires a nonempty units closure"))
            continue
        for index, unit in enumerate(units):
            loadout_id = unit.get("loadout_id") if isinstance(unit, dict) else None
            loadout = objs_by_id.get(loadout_id) if isinstance(loadout_id, str) else None
            if not isinstance(loadout, dict) or loadout.get("character_id") != loadout_id or not isinstance(loadout.get("slots"), list):
                out.append(Finding(file, "R10", f"units[{index}] requires a resolved loadout and slots"))
                continue
            for slot_index, slot in enumerate(loadout["slots"]):
                skill_id = slot.get("skill_id") if isinstance(slot, dict) else None
                skill = objs_by_id.get(skill_id) if isinstance(skill_id, str) else None
                if not isinstance(skill, dict) or _category_of(skill_id) != "skill" or _as_int(skill.get("schema_version")) != 2:
                    out.append(Finding(file, "R10", f"units[{index}].slots[{slot_index}] requires a resolved SkillDef v2"))
    return out


def run_rules(loaded_sets, tag_domains, registries=None):
    """纯规则引擎（无文件系统依赖，便于单测）。
    loaded_sets = [{"lint": <lintspec>, "defs": [{"file": str, "obj": dict}, ...]}, ...]
    tag_domains = {domain: set(tags)}；registries = {name: set(ids)}（固定词库，R5 用）。
    返回 (findings, skips) —— skips = SkipTally（int = 因类别无内容而未校验的引用数，另带明细）。"""
    findings = []
    skip_by_ref = Counter()       # (目标类别, 引用方类别, 字段路径) → 处数（R2 跳过面）
    skip_by_coverage = Counter()  # (本类别, 声明的引用方类别元组) → 内容个数（R8 跳过面）
    registries = registries or {}

    # ---- 先建全局 ID 索引（供 R1 去重 + R2 引用解析 + R7 配对同构取referenced obj）----
    ids_by_category = {}          # category -> set(id)
    id_files = {}                 # id -> [file, ...]
    objs_by_id = {}                # id -> obj（首个登记者；R1 已对重复报错，R7 只需任意一份代表）
    for s in loaded_sets:
        id_field = s["lint"].get("id_field")
        for d in s["defs"]:
            idv = d["obj"].get(id_field)
            if not isinstance(idv, str) or idv == "":
                findings.append(Finding(d["file"], "R1", f"缺少 id 字段 '{id_field}' 或非非空字符串"))
                continue
            id_files.setdefault(idv, []).append(d["file"])
            ids_by_category.setdefault(_category_of(idv), set()).add(idv)
            objs_by_id.setdefault(idv, d["obj"])

    # ---- R1 ID 重复 ----
    for idv, files in sorted(id_files.items()):
        if len(files) > 1:
            findings.append(Finding(files[0], "R1", f"ID '{idv}' 重复出现于 {', '.join(files)}"))

    # ---- R2 引用存在（顺手收集反向索引，供 R8 反向覆盖用）----
    referrers_by_id = {}  # 被引用的 ID -> set(引用方类别)
    ref_edges = set()     # (引用方类别, 目标类别)：**声明过且引用方确有内容**的引用边（R8 配置自检用）
    for s in loaded_sets:
        id_field = s["lint"].get("id_field")
        for ref in s["lint"].get("ref_fields", []):
            path, category = ref["path"], ref["category"]
            for d in s["defs"]:
                src_cat = _category_of(d["obj"].get(id_field))
                if src_cat:
                    ref_edges.add((src_cat, category))
                for val, loc in resolve_path(d["obj"], path):
                    if val is None or val == "":
                        continue  # 未装配/占位
                    if not isinstance(val, str):
                        findings.append(Finding(d["file"], "R2", f"{loc} 引用必须是字符串，得到 {val!r}"))
                        continue
                    referrers_by_id.setdefault(val, set()).add(src_cat)
                    if category not in ids_by_category:
                        # 该类别当前无内容，无法校验存在性
                        skip_by_ref[(category, src_cat, path)] += 1
                        continue
                    if val not in ids_by_category[category]:
                        findings.append(Finding(d["file"], "R2", f"{loc} 引用不存在的 {category} ID '{val}'"))

    # ---- R3 tag 注册 ----
    for s in loaded_sets:
        for tf in s["lint"].get("tag_fields", []):
            path, domain = tf["path"], tf["domain"]
            domain_set = tag_domains.get(domain, set())
            for d in s["defs"]:
                for val, loc in resolve_path(d["obj"], path):
                    if val is None:
                        continue
                    if not isinstance(val, list):
                        findings.append(Finding(d["file"], "R3", f"{loc} 必须是数组"))
                        continue
                    for tag in val:
                        if not isinstance(tag, str):
                            findings.append(Finding(d["file"], "R3", f"{loc} tag 必须是字符串，得到 {tag!r}"))
                        elif tag not in domain_set:
                            findings.append(Finding(d["file"], "R3", f"{loc} tag '{tag}' 未在 tag_registry '{domain}' 域登记"))

    # ---- R4 权重>0 ----
    for s in loaded_sets:
        for wf in s["lint"].get("weight_fields", []):
            path = wf["path"]
            for d in s["defs"]:
                for val, loc in resolve_path(d["obj"], path):
                    if val is None:
                        continue
                    if not _is_positive_int(val):
                        findings.append(Finding(d["file"], "R4", f"{loc} 权重必须是正整数，得到 {val!r}"))

    # ---- R5 词库成员（固定 registry；不因内容缺失 SKIP）----
    for s in loaded_sets:
        for rf in s["lint"].get("registry_fields", []):
            path, reg_name = rf["path"], rf["registry"]
            members = registries.get(reg_name)
            for d in s["defs"]:
                for val, loc in resolve_path(d["obj"], path):
                    # 字段可为标量（target_rule_default）或数组（target_rules_allowed）；统一成元素序列。
                    items = val if isinstance(val, list) else [val]
                    for item in items:
                        if item is None or item == "":
                            continue  # 空 = 未指定（用默认）
                        if not isinstance(item, str):
                            findings.append(Finding(d["file"], "R5", f"{loc} 词库项必须是字符串，得到 {item!r}"))
                            continue
                        if members is None:
                            findings.append(Finding(d["file"], "R5", f"{loc} 引用未加载的 registry '{reg_name}'"))
                        elif item not in members:
                            findings.append(Finding(d["file"], "R5", f"{loc} '{item}' 不在 '{reg_name}' 词库（闭集）"))

    # ---- R6 概率端点（DP2 §10.3；显式给出的万分比概率必须 ∈ [1, BP_MAX]）----
    for s in loaded_sets:
        for bf in s["lint"].get("bp_endpoint_fields", []):
            path = bf["path"]
            for d in s["defs"]:
                for val, loc in resolve_path(d["obj"], path):
                    if val is None:
                        continue  # 缺省 = 必定触发（loader 默认 BP_MAX），不是 0
                    iv = _as_int(val)
                    if iv is None:
                        findings.append(Finding(d["file"], "R6", f"{loc} 概率必须是整数万分比，得到 {val!r}"))
                    elif iv == 0:
                        findings.append(Finding(d["file"], "R6", f"{loc} 概率不得为 0——端点约定 0 = 不掷骰/false，"
                                                                 f"但现实现会掷一次且必失败 = 白耗一格 battle 流（RNG 流扰动）；"
                                                                 f"要「永不触发」请删除该 effect"))
                    elif iv < 0 or iv > BP_MAX:
                        findings.append(Finding(d["file"], "R6", f"{loc} 概率万分比必须 ∈ [1, {BP_MAX}]，得到 {iv}"))

    # ---- R7 配对同构（manifest v0，DP2 §15.3；同 pair_id 的 case 除允许差异外须逐字段相同）----
    for s in loaded_sets:
        pairing = s["lint"].get("pairing")
        if not pairing:
            continue
        group_by, ref_path, ref_category = pairing["group_by"], pairing["ref_path"], pairing["ref_category"]
        ignore_fields = pairing.get("ignore_fields", [])
        same_fields = pairing.get("same_fields", [])
        groups = {}  # pair_id -> [(file, case_obj, ref_obj), ...]
        for d in s["defs"]:
            pair_vals = resolve_path(d["obj"], group_by)
            ref_vals = resolve_path(d["obj"], ref_path)
            if not pair_vals or not ref_vals:
                continue
            pair_id, ref_id = pair_vals[0][0], ref_vals[0][0]
            if not isinstance(pair_id, str) or pair_id == "":
                continue
            if not isinstance(ref_id, str) or ref_id == "":
                continue  # R2 已对空/非法引用报过错，R7 不重复报
            ref_obj = objs_by_id.get(ref_id)
            if ref_obj is None:
                continue  # R2 已对悬空引用报过错（或该类别当前无内容/SKIP），R7 无从对比
            groups.setdefault(pair_id, []).append((d["file"], d["obj"], ref_obj))

        for pair_id, members in sorted(groups.items()):
            if len(members) < 2:
                continue
            base_file, base_case, base_ref = members[0]
            base_stripped = _strip_ignored(base_ref, ignore_fields)
            for file, case_obj, ref_obj in members[1:]:
                if _strip_ignored(ref_obj, ignore_fields) != base_stripped:
                    findings.append(Finding(file, "R7",
                        f"pair_id '{pair_id}'：{ref_path} 引用的 {ref_category} 与 '{base_file}' 的不同构"
                        f"（除 {ignore_fields} 外须逐字段相同）"))
                for cmp_path in same_fields:
                    base_val = resolve_path(base_case, cmp_path)
                    this_val = resolve_path(case_obj, cmp_path)
                    if base_val != this_val:
                        findings.append(Finding(file, "R7",
                            f"pair_id '{pair_id}'：{cmp_path} 与 '{base_file}' 不同（seed window 须逐 pair 一致）"))

    # ---- R8 反向覆盖（孤儿内容；G6）：声明了 coverage 的内容集，每个 ID 须至少被声明的引用方之一引用 ----
    for s in loaded_sets:
        cov = s["lint"].get("coverage") or {}
        required = [r["category"] for r in cov.get("required_referrers", [])
                    if isinstance(r, dict) and isinstance(r.get("category"), str) and r["category"]]
        if not required:
            continue  # 未声明反向覆盖要求的类别 → 本规则完全不看（默认不检查，避免开发期误报）
        doc = _short_doc(cov.get("doc"))
        id_field = s["lint"].get("id_field")
        # 本类别 -> (live, wired)：live = 声明的引用方里**当前有内容**的；wired = live 里**确有指向本类别
        # ref_fields** 的（linter 真看得见这条边）。按类别缓存，逐 ID 只做集合查。
        cache = {}
        misconfigured = set()
        for d in s["defs"]:
            idv = d["obj"].get(id_field)
            if not isinstance(idv, str) or idv == "":
                continue  # R1 已报缺 ID，不重复报
            own = _category_of(idv)
            if own not in cache:
                live = [c for c in required if c in ids_by_category]
                cache[own] = (live, [c for c in live if (c, own) in ref_edges])
            live, wired = cache[own]
            if not wired:
                if not live:
                    # 引用方类别整体尚未成型（如 tile 内容还没写）→ 跳过，不误报（同 R2 的 SKIP 纪律）
                    skip_by_coverage[(own, tuple(required))] += 1
                    continue
                if own not in misconfigured:  # 每类别只报一次，不逐 ID 刷屏
                    misconfigured.add(own)
                    findings.append(Finding(d["file"], "R8",
                        f"coverage 配置无效：声明「{own}.* 须被 {'/'.join(required)} 引用」，但 {'/'.join(live)} "
                        f"没有任何内容集声明指向 {own} 的 lint.ref_fields —— 覆盖率**无从校验**"
                        f"（无从校验 ≠ 通过，见 R8 配置自检）；请修正 schema 的 coverage.required_referrers"))
                continue
            if not (referrers_by_id.get(idv) or set()) & set(wired):
                findings.append(Finding(d["file"], "R8",
                    f"孤儿内容：{own} ID '{idv}' 未被任何 {'/'.join(wired)} 引用"
                    + (f"（{doc}）" if doc else "")
                    + " —— 内容存在且合法，但游戏里够不着"))

    # ---- R9 禁止引用方（D-4a）：带 when_field 的内容不得被声明类别在声明路径上引用 ----
    # 与 R8 同源但方向相反：R8 = 「这东西够得着吗」（缺引用 → 违规）；R9 = 「这东西出现在了不该出现的
    # 位置吗」（有引用 → 违规）。两者都只有跨内容集才判得了，故都在 linter 而非 loader。
    for s in loaded_sets:
        for fr in s["lint"].get("forbidden_referrers", []):
            category, path, when_field = fr.get("category"), fr.get("path"), fr.get("when_field")
            if not (isinstance(category, str) and category and isinstance(path, str) and path
                    and isinstance(when_field, str) and when_field):
                continue  # 声明不完整 → 本条不生效（同 R8 对空 required 的处理）
            doc = _short_doc(fr.get("doc"))
            # Explicit source exceptions remain exact referrer/target pairs.
            # The finite Qinghe pantry is checked by its stock-gated runtime
            # consumer; no other restorative or loot table inherits permission.
            allowed_refs = fr.get("allowed_refs", [])
            own_id_field = s["lint"].get("id_field")
            # 本集里「带 when_field 且值非空」的 ID —— 被禁止出现在引用方那个位置的东西。
            banned = set()
            for d in s["defs"]:
                idv = d["obj"].get(own_id_field)
                if not isinstance(idv, str) or idv == "":
                    continue  # R1 已报缺 ID
                for val, _loc in resolve_path(d["obj"], when_field):
                    # 「非空」= 非 None / 非空 dict / 非空 list / 非空串 / 非 0（`if val` 一律覆盖）。
                    if val:
                        banned.add(idv)
                        break
            if not banned:
                continue  # 本集没有任何「带该字段」的内容 → 无从违规
            if category not in ids_by_category:
                # 引用方类别整体尚无内容 → 无从校验，静默跳过（同 R2/R8 的 SKIP 纪律）。
                continue
            for s2 in loaded_sets:
                id_field2 = s2["lint"].get("id_field")
                for d2 in s2["defs"]:
                    if _category_of(d2["obj"].get(id_field2)) != category:
                        continue
                    for val, loc in resolve_path(d2["obj"], path):
                        allowed = any(_finite_stock_ref_allowed(entry, d2["obj"], id_field2,
                                      val, path, objs_by_id) for entry in allowed_refs) \
                            if isinstance(allowed_refs, list) else False
                        if isinstance(val, str) and val in banned and not allowed:
                            findings.append(Finding(d2["file"], "R9",
                                f"{loc} 不得引用带 '{when_field}' 的 {_category_of(val)} ID '{val}'"
                                + (f"（{doc}）" if doc else "")))

    findings.extend(_spatial_findings(loaded_sets, objs_by_id, id_files))
    return findings, SkipTally(skip_by_ref, skip_by_coverage)


def _finite_stock_ref_allowed(rule, referrer, id_field, target_id, target_path, objs_by_id):
    """A declared restorative guarantee needs real, finite source records.

    Exact identity pairs alone do not authorize it: all actual source referrers
    must be declared, stock/capacity must be positive bounded integers, and the
    source must not regenerate. Runtime still enforces saved stock and cooldown.
    """
    if not isinstance(rule, dict) or rule.get("referrer_id") != referrer.get(id_field) \
            or rule.get("target_id") != target_id:
        return False
    sources = rule.get("source_ids")
    paths = [rule.get(key) for key in ("source_ref_path", "stock_field", "capacity_field", "renewal_field")]
    maximum = rule.get("max_refs")
    if not isinstance(sources, list) or not sources \
            or not all(isinstance(value, str) and value for value in sources) \
            or len(set(sources)) != len(sources) \
            or not all(isinstance(value, str) and value for value in paths) \
            or type(maximum) is not int or maximum < 1:
        return False
    source_ref, stock_field, capacity_field, renewal_field = paths
    actual_sources = {identity for identity, obj in objs_by_id.items()
                      if any(value == rule["referrer_id"] for value, _ in resolve_path(obj, source_ref))}
    if actual_sources != set(sources):
        return False
    if sum(value == target_id for value, _ in resolve_path(referrer, target_path)) > maximum:
        return False
    for identity in sources:
        obj = objs_by_id.get(identity, {})
        values = [[value for value, _ in resolve_path(obj, field)]
                  for field in (stock_field, capacity_field, renewal_field)]
        if any(len(value) != 1 for value in values):
            return False
        stock, capacity, renewal = [value[0] for value in values]
        if any(type(value) is not int for value in (stock, capacity, renewal)) \
                or stock <= 0 or capacity < stock or renewal != 0:
            return False
    return True


def load_tag_domains(tag_registry_path):
    """读 tag_registry.json → {domain: set(tags)}。缺文件/坏结构 → 抛异常（由调用方兜）。"""
    raw = json.loads(Path(tag_registry_path).read_text(encoding="utf-8"))
    out = {}
    for domain, tags in (raw.get("domains") or {}).items():
        out[domain] = set(tags)
    return out


def load_registries(registry_paths):
    """{name: spec} → {name: set(ids)}。spec 两形：
        · path（str/Path）        → 词库项 = 该 JSON 的 rules[].id（单闭集，terrain/target_rule/… 惯例）。
        · (path, section) 元组     → 词库项 = 该 JSON 顶层 <section> 数组的 [].id（多闭集单文件，loot_registry：
                                     item_type/equip_slot/rarity 三 section 共用一文件）。
    缺文件/坏结构 → 抛异常（调用方兜）。"""
    out = {}
    for name, spec in (registry_paths or {}).items():
        if isinstance(spec, tuple):
            path, section = spec
        else:
            path, section = spec, "rules"
        raw = json.loads(Path(path).read_text(encoding="utf-8"))
        ids = set()
        for r in (raw.get(section) or []):
            rid = r.get("id")
            if isinstance(rid, str) and rid:
                ids.add(rid)
        out[name] = ids
    return out


def _load_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def lint_paths(content_sets, tag_registry_path, registry_paths=None):
    """发现 + 加载 + 跑规则。content_sets = [(dir_path, schema_path), ...]（Path/str，绝对）；
    registry_paths = {name: path}（固定词库，R5 用；缺省无 R5）。
    返回 (findings, skips)（skips = SkipTally，见该类）。加载错误（坏 JSON / 缺 schema / 缺词库）作为 findings 返回。"""
    findings = []
    try:
        tag_domains = load_tag_domains(tag_registry_path)
    except Exception as e:  # noqa: BLE001 —— 缺 tag 权威是硬错误
        return [Finding(str(tag_registry_path), "LOAD", f"读取 tag_registry 失败：{e}")], SkipTally()

    registries = {}
    if registry_paths:
        try:
            registries = load_registries(registry_paths)
        except Exception as e:  # noqa: BLE001 —— 缺固定词库权威是硬错误
            return [Finding("registries", "LOAD", f"读取 registry 失败：{e}")], SkipTally()

    loaded_sets = []
    for dir_path, schema_path in content_sets:
        dir_path, schema_path = Path(dir_path), Path(schema_path)
        try:
            schema = _load_json(schema_path)
        except Exception as e:  # noqa: BLE001
            findings.append(Finding(str(schema_path), "LOAD", f"读取 schema 失败：{e}"))
            continue
        lint_spec = schema.get("lint")
        if not lint_spec:
            findings.append(Finding(str(schema_path), "LOAD", "schema 缺 'lint' 段"))
            continue
        defs = []
        if dir_path.is_dir():
            for f in sorted(dir_path.glob("*.json")):
                try:
                    obj = _load_json(f)
                except Exception as e:  # noqa: BLE001
                    findings.append(Finding(str(f), "LOAD", f"坏 JSON：{e}"))
                    continue
                if not isinstance(obj, dict):
                    findings.append(Finding(str(f), "LOAD", "内容文件顶层必须是 JSON 对象"))
                    continue
                defs.append({"file": str(f), "obj": obj})
        loaded_sets.append({"lint": lint_spec, "defs": defs})

    rule_findings, skips = run_rules(loaded_sets, tag_domains, registries)
    return findings + rule_findings, skips


def _rel(path_str):
    """把绝对路径尽量转成 res:// 或仓库相对，便于阅读。"""
    p = Path(path_str)
    try:
        return "res://" + p.resolve().relative_to(GODOT_PROJ).as_posix()
    except ValueError:
        try:
            return p.resolve().relative_to(REPO).as_posix()
        except ValueError:
            return path_str


def _abs_registry(spec):
    """REGISTRIES 值 → 绝对化 spec：str 路径 → GODOT_PROJ/路径；(相对路径, section) → (GODOT_PROJ/路径, section)。"""
    if isinstance(spec, tuple):
        rel, section = spec
        return (GODOT_PROJ / rel, section)
    return GODOT_PROJ / spec


def format_skip_summary(skips):
    """SKIP 面构成 → 一行紧凑摘要（按目标类别聚合，附引用方.字段）。无跳过 → ""。
    G6：光报「44 处引用跳过」这个数字长期不变、没人知道里面装的是什么 —— 打出构成，缺口才有名字。"""
    by_cat = {}  # 目标类别 -> [总数, [「引用方.路径」…]]
    for (target, src, path), n in skips.by_ref.items():
        slot = by_cat.setdefault(target, [0, []])
        slot[0] += n
        slot[1].append(f"{src or '?'}.{path}")
    parts = []
    for target, (n, srcs) in sorted(by_cat.items(), key=lambda kv: (-kv[1][0], kv[0])):
        parts.append(f"{target}×{n}（{'、'.join(sorted(set(srcs)))}）")
    return " · ".join(parts)


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    verbose = "--verbose" in argv or "-v" in argv

    content_sets = [(GODOT_PROJ / d, GODOT_PROJ / s) for d, s in CONTENT_SETS]
    registry_paths = {name: _abs_registry(p) for name, p in REGISTRIES.items()}
    findings, skips = lint_paths(content_sets, GODOT_PROJ / TAG_REGISTRY, registry_paths)

    n_files = sum(
        len(list((GODOT_PROJ / d).glob("*.json"))) for d, _ in CONTENT_SETS if (GODOT_PROJ / d).is_dir()
    )
    for fnd in findings:
        print(f"  FAIL  [{fnd.rule}] {_rel(fnd.file)}: {fnd.message}")
    print(f"check_content: 扫描 {n_files} 个内容文件,{len(findings)} 处违规" + (f",{skips} 处引用因类别无内容跳过" if skips else ""))
    if skips:
        print(f"        SKIP 面（R2 目标类别尚无内容）：{format_skip_summary(skips)}")
    for (own, required), n in sorted(skips.by_coverage.items()):
        print(f"        SKIP 面（R8 反向覆盖）：{n} 个 {own}.* 未校验覆盖——声明的引用方 {'/'.join(required)} 尚无内容")
    if verbose:
        for (target, src, path), n in sorted(skips.by_ref.items(), key=lambda kv: (-kv[1], kv[0])):
            print(f"        SKIP  [R2] {src or '?'}.{path} → {target}（{n} 处；{target} 类别当前无内容）")
    if findings:
        print("        规则：R1 ID重复 / R2 引用存在 / R3 tag注册 / R4 权重>0 / R5 词库成员 / R6 概率端点 / R7 配对同构 / R8 反向覆盖 / R9 禁止引用方（词库分离，见 combat_lab/CONTRACT）")
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
