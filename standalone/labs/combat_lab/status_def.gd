class_name StatusDef
extends RefCounted
## 一个状态特效的静态定义（combat_lab T1.5 / ST1）。纯数据 RefCounted + 归一化 loader，不依赖 Node/场景树
## （ADR-0002 #2 / CLAUDE.md #3）。设计权威 docs/design/STATUS_EFFECTS_DESIGN.md §2，契约权威 combat_lab/CONTRACT.md。
##
## 把「状态特效当前是 inert 标签」升格为「数据驱动的运行时语义」：眩晕跳回合 / 致残·减速改属性 / 中毒 dot /
## 叠层。**本文件只做定义（status_id 到底做什么）+ 单对象结构/数值归一化，不做任何运行时**——运行时读取
## （状态实例化 / tick·duration·expiry / 眩晕门 / stat_mods 叠加 / dot 结算）归 ST2/ST3。
##
## 与 S4 `StatusEffect{status_id, stacks, duration, source}` 的关系：那是**实例**（挂在单位上的一次附着），
## 本类是**定义**。故本类**无 duration 字段**（duration 是附着时由施加招 effect.duration 决定的实例属性）。
##
## §8 拍板（2026-07-11）落地的机制口径：
##   - stat_mods = **定值加性**（`{"speed": -2}`，signed int 直接加减，运行时结果夹取非负）——非万分比乘性
##     （小整数属性被取整吃掉）。bp 纪律保留给比率量（命中/伤害系数）。
##   - stack_scaling linear = stat_mods/dot 随 stacks **×stacks**；封顶靠各 status 的 max_stacks（不设全局封顶）。
##   - dot = **定值整数免 RNG**（不掷 variance）——少一个掷骰点、golden/扫荡等价更稳、毒 = 可靠时钟。
##
## 数值纪律（CLAUDE.md #3，跨平台位级确定）：全整数/定点。JSON 数字均解析为 float，故整数字段经
## CoreNum.coerce_int 把整数值 float 回收为 int，小数/inf/nan 一律 fail-loud。
##
## 归一化风格同 core / SkillDef / MindlawDef（未知键 / 缺必填 / 坏枚举/范围 / stat_mods 未知属性键 → push_error
## 返回 null，fail-loud）。ID 的 category.namespace.name 文法、tags 是否登记、consume_tag 引用——归 content
## linter（tools/check_content.py）；本 loader 只做单对象结构 + 数值归一化，不做跨文件引用与词库成员校验。
##
## 与 data/schemas/status_def.schema.json 由 test_status_def.gd 的 drift 门锁死一致——改字段须同改两处。

const SCHEMA_VERSION: int = 1

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const STATUS_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name", "tags",
	"action_gate", "stat_mods", "low_hp_attack_ramp", "crit_chance_mod_bp", "crit_mult_mod_bp", "armor_pen_flat",
	"lifesteal_bp", "qi_steal_bp", "resists",
	"damage_taken_mod_bp", "reflect_bp", "immune", "flat_reduction", "control_toughness",
	"dot", "immobilize", "max_stacks", "stack_rule", "stack_scaling", "consume_tag",
]
## 行动门：none = 无门；skip = 跳过该单位本回合行动（眩晕）。
const ACTION_GATES: PackedStringArray = ["none", "skip"]
## stat_mods 可修正的属性键白名单（= 运行时 `_ustat` 读取的战斗属性，STATUS_EFFECTS_DESIGN §3）。
## 闭集：hp/qi 是资源不是属性（hp 掉血走 dot），stamina/inner 不由状态改。扩充红线：不加万能属性键。
const STAT_MOD_KEYS: PackedStringArray = ["attack", "defense", "speed", "evasion"]
## dot 子对象键 + 伤害类型（本类自持权威，与 SkillDef.DAMAGE_TYPES 同值但各自声明，drift 门各自锁）。
const DOT_KEYS: PackedStringArray = ["amount", "damage_type"]
const DAMAGE_TYPES: PackedStringArray = ["physical", "internal"]
## 叠层规则：重复施加时行为。refresh_duration = 只刷新 duration（不加层）；add_stacks = 加层（不刷时长）；
## both = 两者都做。stack_scaling：none = 效果不随层放大；linear = stat_mods/dot ×stacks（封顶靠 max_stacks）。
const STACK_RULES: PackedStringArray = ["refresh_duration", "add_stacks", "both"]
const STACK_SCALINGS: PackedStringArray = ["none", "linear"]

## **schema 上界**（DP2 §2.3，S0 加）：与 `DamagePipeline.mul_bp_floor` 的 checked 守卫是**两道独立的门**——
## 本门挡「单条内容值越界」（loader **reject**，fail-loud），mul_bp_floor 挡「运算中途越界」（**clamp**）。
## 分工见 §10.1「clamp-or-reject 之分」：单条内容值超界 = 内容错，该 reject；聚合后的 group 因子超界 =
## 玩家搭配自由，该 clamp（不该因搭配而崩）。
## **为什么需要**：逐项除法只避免「总乘积溢出」，不避免单步 `x*f` 溢出，而 stat_mods/max_stacks 原本**无上界**
## （评审 Blocker4 后半段）——`stack_scaling==linear` 时 stat_mods ×stacks 是溢出面。
## **现有内容全在界内 → 加界 = 行为零变**。
const MAX_STACKS_MAX: int = 100           # 叠层上限的上限
const STAT_MOD_ABS_MAX: int = 10000       # stat_mods 单值 |v| 上界

## `low_hp_attack_ramp`（L-背水，DP2 §9-3「血少攻高连续 hp-派生版」）：血越少 attack 越高（武侠垂死反扑）的
## **上限**——本状态激活时，攻击方 `_eff_stat("attack")` 额外叠加一个随缺血**线性增长**的整数加成，满血=0、
## 濒死(hp<=0)=本上限（公式 `cap*missing_hp/hp_max`，单次整除 floor，见 `BattleSim.low_hp_attack_ramp_bonus`）。
## **identity 0**（=未激活，同 dot.amount/control_toughness.threshold 惯例）、**非负**、**单载体**（仅 StatusDef，
## 无 SkillDef 对应项——这是「攻击方自身 build 的固有特质，与所持招式无关」，故普攻/任意招都吃这份加成，同
## resists/防御侧包的单载体分工）。**§8.1 定值加性纪律**：加成是**加到 attack 属性上的定值整数**（非对最终
## attack 施 bp 乘性——那会被小整数属性取整吃掉，§8.1 拒绝的病灶），曲线线性、全整数、无超越函数（硬约束 #3）。
## 同 status 内叠层随 `stack_scaling`（linear=cap×stacks，封顶靠 max_stacks，同 stat_mods/crit 惯例）。
## **定价通道（§0.5 律 1）= 前置条件（满血不触发）**：加成只在低血（危险区）生效 → 天然把玩家推向高风险打法，
## 且只增伤不增存活（低血=脆），失效格见 DP2 §0.5 收口问答。schema 上界仅防溢出、非平衡旋钮。
const LOW_HP_ATTACK_RAMP_MAX: int = 10000

## `crit_chance_mod_bp`/`crit_mult_mod_bp`（S1，DP2 §10.2）：暴击 delta 字段，**identity 0**（通用律 §10.1）。
## **双载体**——同名字段也在 SkillDef（普攻 skill==null 时 skill 侧取中性、status 侧照常生效 = build 授予的
## 暴击继承普攻，§3）。同 status 内叠层随 `stack_scaling`（linear=×stacks，封顶靠 max_stacks，同 stat_mods 惯例）。
const CRIT_CHANCE_MOD_MAX_BP: int = 10000     # 非负字段（概率），上界
const CRIT_MULT_MOD_MIN_BP: int = -10000      # 可负（削弱向量）
const CRIT_MULT_MOD_MAX_BP: int = 100000

## `armor_pen_flat`（S2，DP2 §10.2）：穿甲 flat delta，identity 0，非负 `[0,10000]`——双载体字段之一（同名
## 字段也在 SkillDef）。`resists{element:bp}`（S2，DP2 §10.2/§10.3）：防御方元素抗性/弱点，**单载体**（仅
## StatusDef，无 SkillDef 对应项——resists 是「这个单位/build 有多抗某元素」，与攻击方持有的招式无关）。
## 键 = element registry 闭集词（loader 只做字符串结构校验，不查 registry 成员——见 armor_pen_flat 同款分工，
## 及本文件顶部说明）；值 = signed int（delta，identity 0，`[-10000,10000]`）。`resist_bp=10000`（因子 0）
## 仍被 `DamagePipeline` 的 `MIN_DAMAGE` 顶回 1——**100% 抗性 ≠ 免疫**（immune 门归 S4b）。fold_group=resist。
const ARMOR_PEN_FLAT_MAX_BP: int = 10000
const RESIST_BP_ABS_MAX: int = 10000

## `lifesteal_bp`/`qi_steal_bp`（S3，DP2 §10.2/§10.3）：回流 delta，identity 0，非负 `[0,10000]`——双载体
## 字段之一（同名字段也在 SkillDef）。S10 消费：lifesteal 基数 = hp_loss；qi_steal 基数 =
## min(defender.qi, hp_loss)（S3 子决策：drain 复用 hp_loss，见 DamagePipeline.resolve 注释）。两者均非
## fold_group 成员，不经 mitig/floor 折算，直接对基数取 bp 分成。
const LIFESTEAL_BP_MAX: int = 10000
const QI_STEAL_BP_MAX: int = 10000

## `damage_taken_mod_bp`/`reflect_bp`/`immune`/`flat_reduction`/`control_toughness`（S4b，DP2 §3/§10.2/§16⑫）：
## StatusDef 防御侧语义包，**全部单载体**（无 SkillDef 对应项——都是承伤方自身的固有特质，与攻击方所持
## 招式无关，同 `resists` 的单载体分工）。
## - `damage_taken_mod_bp`：承伤乘数 delta，identity 0，可负（易伤/减伤两用），fold_group=vulnerability
##   （factor = 10000+Σdelta，clamp[0,30000]，`DamagePipeline` 骨架 S0 起已就位）。
## - `reflect_bp`：反弹，identity 0，非负 `[0,10000]`。基数 = 本击 `hp_loss`（§12 实伤口径）；反弹伤害是
##   **定值直伤**（不再走 fold/variance/scale），走 attacker 侧 immune 门与护盾（否则免疫对反弹形同虚设），
##   不递归触发、不发 on_kill（沿用 dot 无凶手归因先例，防反弹流白嫖 on_kill 雪球心法）。
## - `immune`：floor **之后**独立布尔门（不能用 ×0——会被 `MIN_DAMAGE` 顶回 1，§6-3），挡主伤害与副伤害
##   （lifesteal/qi_steal/reflect 基数皆用 hp_loss，immune 时 hp_loss 恒 0 → 天然级联归零，无需额外分支）。
##   **范围裁决：只挡伤害，不挡命中判定、不挡 status 施加**——挡控制是 `control_toughness` 的职责，两者不
##   合并（否则一个布尔字段兼任「无敌」与「免控」= 万能字段，违反闭集纪律）。
## - `flat_reduction`：flat 减免，identity 0，非负 `[0,FLAT_REDUCTION_MAX]`。**落点 = S5 raw，顺位 = mitig
##   （含穿甲/内伤÷2）之后、floor 之前**——与 `armor_pen_flat` 分工不同：armor_pen_flat 削的是 `eff_defense`
##   本身（能被内伤÷2 折半、能被穿甲吃穿），flat_reduction 是不受穿甲/内伤折扣影响的独立减伤层（boss「罡气
##   护体」纯削韧，见 DP2 §4「boss 侧三件套 = resists+大HP+flat 减免」；本字段即评审 Medium2 指出 §3 缺失的
##   那个字段的落地）。
## - `control_toughness`：控制韧性（DP2 §9-5，S4a boss probe 数据支持后本 session 定案**韧性条**形态——积攒-
##   触发式：每次硬控施加**尝试**（无论最终是否命中/生效）令承受方的「破韧值」计 `+gain_per_attempt`，每回合
##   起始衰减 `-decay_per_turn`（floor 0）；累计 `>= threshold` 时才真正放行本次施加（满时长）并清零，未达阈值
##   的尝试全部被拦下（`status_resisted` 事件，不进 statuses）。`threshold<=0` = 未激活（identity，同 `dot.amount`
##   惯例）。**只对硬控生效**（`action_gate=="skip"` 或 `immobilize`），软控（纯 stat_mods 减益）不受影响——
##   `immune` 同款范围裁决的镜像（挡控制≠挡伤害）。**破韧值物理编码 = 复用本状态自身的 `status_stacks[id]`**
##   （运行时槽位，非 schema 字段——见 `battle_sim.gd::_apply_status_instance`/`_tick_statuses`）。**起手值**：
##   经 `character.statuses` 战前 buff 通道附着时，`stacks` 走 core `StatusEffect` 的强制下限 `>=1`（本 lab
##   不改 core），故起手实际是 1 而非概念上的「空条 0」——**这在数值上无关紧要**：本回合起始衰减
##   （`_tick_statuses`）先于任何行动发生，第一次 tick 就把这 1 点吃掉（`decay_per_turn` 通常远大于 1），
##   实际效果与「空条起手」等效，内容作者无需刻意传 `stacks:0`（且 core 会拒绝该值）。**不与
##   `stack_scaling`/`max_stacks` 的常规叠层语义共用**（后者用于
##   stat_mods/dot 的层数放大，本字段激活时 `stacks` 被重新解释为「当前破韧值」，两者互斥——同一状态不应
##   同时依赖两套语义，内容作者自律）。三个子字段（`threshold`/`gain_per_attempt`/`decay_per_turn`）延用
##   S4a 探针参数 100/40/15 作首轮定标（非平衡定案，同 `DAMAGE_SCALE_BP` 惯例）。
const DAMAGE_TAKEN_MOD_MIN_BP: int = -10000
const DAMAGE_TAKEN_MOD_MAX_BP: int = 100000
const REFLECT_BP_MAX: int = 10000
const FLAT_REDUCTION_MAX: int = 10000
const CONTROL_TOUGHNESS_KEYS: PackedStringArray = ["threshold", "gain_per_attempt", "decay_per_turn"]
const CONTROL_TOUGHNESS_VALUE_MAX: int = 100000

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var display_name: String = ""
var tags: Array = []
var action_gate: String = "none"
var stat_mods: Dictionary = {}            # {stat_key: signed int}（定值加性）；键 ∈ STAT_MOD_KEYS
var low_hp_attack_ramp: int = 0           # L-背水：血少攻高连续 hp-派生 attack 上限（identity 0，非负，单载体），DP2 §9-3
var crit_chance_mod_bp: int = 0           # S1：暴击几率 delta（identity 0，非负），DP2 §10.2
var crit_mult_mod_bp: int = 0             # S1：暴击倍率 delta（identity 0，可负），DP2 §10.2；fold_group=crit
var armor_pen_flat: int = 0               # S2：穿甲 flat delta（identity 0，非负），DP2 §10.2；双载体普攻继承
var lifesteal_bp: int = 0                 # S3：吸血 delta（identity 0，非负），DP2 §10.2；双载体普攻继承；基数=hp_loss
var qi_steal_bp: int = 0                  # S3：吸气 delta（identity 0，非负），DP2 §10.2；双载体普攻继承；基数=min(qi,hp_loss)
var resists: Dictionary = {}              # S2：{element: signed bp}（identity 空），DP2 §10.2；fold_group=resist
var damage_taken_mod_bp: int = 0          # S4b：承伤乘数 delta（identity 0，可负），单载体；fold_group=vulnerability
var reflect_bp: int = 0                   # S4b：反弹 delta（identity 0，非负），单载体；基数=hp_loss，S11
var immune: bool = false                  # S4b：floor 后独立免伤门（不挡命中/status），单载体
var flat_reduction: int = 0               # S4b：flat 减免（identity 0，非负），单载体；落点 S5（mitig 之后、floor 之前）
var control_toughness: Dictionary = {"threshold": 0, "gain_per_attempt": 0, "decay_per_turn": 0}  # S4b：控制韧性（韧性条形态），threshold<=0=未激活
var dot: Dictionary = {"amount": 0, "damage_type": "physical"}  # amount>0 才 tick
var immobilize: bool = false              # 禁轻功/位移（ST3 收编现 immobilize registry）
var max_stacks: int = 1                   # 叠层上限（>=1）
var stack_rule: String = "refresh_duration"
var stack_scaling: String = "none"
var consume_tag: Variant = null           # T3 状态承接链钩子占位（null 或非空 string）


static func from_dict(raw: Dictionary) -> StatusDef:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错。
	for key in raw:
		if not STATUS_KEYS.has(key):
			push_error("StatusDef.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(STATUS_KEYS)])
			return null

	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or (sv as int) != SCHEMA_VERSION:
			push_error("StatusDef.from_dict: 'schema_version' 必须是 %d，得到 %s" % [SCHEMA_VERSION, raw["schema_version"]])
			return null

	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("StatusDef.from_dict: 'id' 必填且为非空字符串，得到 %s" % raw_id)
		return null

	var sd := StatusDef.new()
	sd.id = raw_id

	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("StatusDef.from_dict: 'display_name' 必须是字符串")
			return null
		sd.display_name = raw["display_name"]

	if raw.has("tags"):
		var tg: Variant = _string_array(raw["tags"], "tags")
		if tg == null:
			return null
		sd.tags = tg

	var ag: Variant = _opt_enum(raw, "action_gate", ACTION_GATES, "none")
	if ag == null:
		return null
	sd.action_gate = ag

	if raw.has("stat_mods"):
		var sm: Variant = _normalize_stat_mods(raw["stat_mods"])
		if sm == null:
			return null
		sd.stat_mods = sm

	# L-背水（DP2 §9-3）：血少攻高连续 hp-派生 attack 上限（identity 0，非负，单载体）。
	var lhr: Variant = _opt_int(raw, "low_hp_attack_ramp", 0, 0)
	if lhr == null:
		return null
	if (lhr as int) > LOW_HP_ATTACK_RAMP_MAX:
		push_error("StatusDef.from_dict: 'low_hp_attack_ramp' 必须 <= %d（schema 上界），得到 %d" % [LOW_HP_ATTACK_RAMP_MAX, lhr])
		return null
	sd.low_hp_attack_ramp = lhr

	var ccb: Variant = _opt_int(raw, "crit_chance_mod_bp", 0, 0)
	if ccb == null:
		return null
	if (ccb as int) > CRIT_CHANCE_MOD_MAX_BP:
		push_error("StatusDef.from_dict: 'crit_chance_mod_bp' 必须 <= %d（DP2 §10.2 schema 上界），得到 %d" % [CRIT_CHANCE_MOD_MAX_BP, ccb])
		return null
	sd.crit_chance_mod_bp = ccb

	var cmb: Variant = _opt_int(raw, "crit_mult_mod_bp", CRIT_MULT_MOD_MIN_BP, 0)
	if cmb == null:
		return null
	if (cmb as int) > CRIT_MULT_MOD_MAX_BP:
		push_error("StatusDef.from_dict: 'crit_mult_mod_bp' 必须 <= %d（DP2 §10.2 schema 上界），得到 %d" % [CRIT_MULT_MOD_MAX_BP, cmb])
		return null
	sd.crit_mult_mod_bp = cmb

	var apf: Variant = _opt_int(raw, "armor_pen_flat", 0, 0)
	if apf == null:
		return null
	if (apf as int) > ARMOR_PEN_FLAT_MAX_BP:
		push_error("StatusDef.from_dict: 'armor_pen_flat' 必须 <= %d（DP2 §10.2 schema 上界），得到 %d" % [ARMOR_PEN_FLAT_MAX_BP, apf])
		return null
	sd.armor_pen_flat = apf

	var lsb: Variant = _opt_int(raw, "lifesteal_bp", 0, 0)
	if lsb == null:
		return null
	if (lsb as int) > LIFESTEAL_BP_MAX:
		push_error("StatusDef.from_dict: 'lifesteal_bp' 必须 <= %d（DP2 §10.2 schema 上界），得到 %d" % [LIFESTEAL_BP_MAX, lsb])
		return null
	sd.lifesteal_bp = lsb

	var qsb: Variant = _opt_int(raw, "qi_steal_bp", 0, 0)
	if qsb == null:
		return null
	if (qsb as int) > QI_STEAL_BP_MAX:
		push_error("StatusDef.from_dict: 'qi_steal_bp' 必须 <= %d（DP2 §10.2 schema 上界），得到 %d" % [QI_STEAL_BP_MAX, qsb])
		return null
	sd.qi_steal_bp = qsb

	if raw.has("resists"):
		var rs: Variant = _normalize_resists(raw["resists"])
		if rs == null:
			return null
		sd.resists = rs

	var dtb: Variant = _opt_int(raw, "damage_taken_mod_bp", DAMAGE_TAKEN_MOD_MIN_BP, 0)
	if dtb == null:
		return null
	if (dtb as int) > DAMAGE_TAKEN_MOD_MAX_BP:
		push_error("StatusDef.from_dict: 'damage_taken_mod_bp' 必须 <= %d（DP2 §10.2 schema 上界），得到 %d" % [DAMAGE_TAKEN_MOD_MAX_BP, dtb])
		return null
	sd.damage_taken_mod_bp = dtb

	var rfb: Variant = _opt_int(raw, "reflect_bp", 0, 0)
	if rfb == null:
		return null
	if (rfb as int) > REFLECT_BP_MAX:
		push_error("StatusDef.from_dict: 'reflect_bp' 必须 <= %d（DP2 §10.2 schema 上界），得到 %d" % [REFLECT_BP_MAX, rfb])
		return null
	sd.reflect_bp = rfb

	if raw.has("immune"):
		if typeof(raw["immune"]) != TYPE_BOOL:
			push_error("StatusDef.from_dict: 'immune' 必须是布尔，得到 %s" % raw["immune"])
			return null
		sd.immune = raw["immune"]

	var flr: Variant = _opt_int(raw, "flat_reduction", 0, 0)
	if flr == null:
		return null
	if (flr as int) > FLAT_REDUCTION_MAX:
		push_error("StatusDef.from_dict: 'flat_reduction' 必须 <= %d（DP2 §10.2 schema 上界），得到 %d" % [FLAT_REDUCTION_MAX, flr])
		return null
	sd.flat_reduction = flr

	if raw.has("control_toughness"):
		var ct: Variant = _normalize_control_toughness(raw["control_toughness"])
		if ct == null:
			return null
		sd.control_toughness = ct

	if raw.has("dot"):
		var dt: Variant = _normalize_dot(raw["dot"])
		if dt == null:
			return null
		sd.dot = dt

	if raw.has("immobilize"):
		if typeof(raw["immobilize"]) != TYPE_BOOL:
			push_error("StatusDef.from_dict: 'immobilize' 必须是布尔，得到 %s" % raw["immobilize"])
			return null
		sd.immobilize = raw["immobilize"]

	var ms: Variant = _opt_int(raw, "max_stacks", 1, 1)
	if ms == null:
		return null
	if (ms as int) > MAX_STACKS_MAX:
		push_error("StatusDef.from_dict: 'max_stacks' 必须 <= %d（§2.3 schema 上界），得到 %d" % [MAX_STACKS_MAX, ms])
		return null
	sd.max_stacks = ms

	var sr: Variant = _opt_enum(raw, "stack_rule", STACK_RULES, "refresh_duration")
	if sr == null:
		return null
	sd.stack_rule = sr

	var ss: Variant = _opt_enum(raw, "stack_scaling", STACK_SCALINGS, "none")
	if ss == null:
		return null
	sd.stack_scaling = ss

	if not _set_nullable_string(sd, raw, "consume_tag"):
		return null

	return sd


## canonical 序列化：按 STATUS_KEYS 固定顺序输出全字段（含默认），供 round-trip / 回归门消费。
func to_dict() -> Dictionary:
	return {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"tags": tags.duplicate(),
		"action_gate": action_gate,
		"stat_mods": _stat_mods_copy(),
		"low_hp_attack_ramp": low_hp_attack_ramp,
		"crit_chance_mod_bp": crit_chance_mod_bp,
		"crit_mult_mod_bp": crit_mult_mod_bp,
		"armor_pen_flat": armor_pen_flat,
		"lifesteal_bp": lifesteal_bp,
		"qi_steal_bp": qi_steal_bp,
		"resists": _resists_copy(),
		"damage_taken_mod_bp": damage_taken_mod_bp,
		"reflect_bp": reflect_bp,
		"immune": immune,
		"flat_reduction": flat_reduction,
		"control_toughness": control_toughness.duplicate(),
		"dot": dot.duplicate(true),
		"immobilize": immobilize,
		"max_stacks": max_stacks,
		"stack_rule": stack_rule,
		"stack_scaling": stack_scaling,
		"consume_tag": consume_tag,
	}


static func from_json_string(text: String) -> StatusDef:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("StatusDef.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


func duplicate_def() -> StatusDef:
	return StatusDef.from_dict(to_dict())


func equals(other: StatusDef) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null / false） ----------

static func _opt_int(raw: Dictionary, key: String, min_val: int, default_val: int) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = CoreNum.coerce_int(raw[key])
	if v == null:
		push_error("StatusDef.from_dict: '%s' 必须是整数，得到 %s" % [key, raw[key]])
		return null
	if (v as int) < min_val:
		push_error("StatusDef.from_dict: '%s' 必须 >= %d，得到 %d" % [key, min_val, v])
		return null
	return v


static func _opt_enum(raw: Dictionary, key: String, allowed: PackedStringArray, default_val: String) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = raw[key]
	if typeof(v) != TYPE_STRING or not allowed.has(v):
		push_error("StatusDef.from_dict: '%s' 必须 ∈ %s，得到 %s" % [key, allowed, v])
		return null
	return v


static func _string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("StatusDef.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("StatusDef.from_dict: '%s' 元素必须是字符串，得到 %s" % [field, e])
			return null
		out.append(e)
	return out


## stat_mods 归一化：dict，键 ∈ STAT_MOD_KEYS 白名单，值 = signed int（定值加性，可负，|v| ≤ STAT_MOD_ABS_MAX）。
## 按 STAT_MOD_KEYS 固定顺序插入存在的键 → 输出确定性（canonical / golden 友好）。
static func _normalize_stat_mods(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("StatusDef.from_dict: 'stat_mods' 必须是对象")
		return null
	for k in (value as Dictionary):
		if not STAT_MOD_KEYS.has(k):
			push_error("StatusDef.from_dict: 'stat_mods' 未知属性键 '%s'（允许：%s）" % [k, ", ".join(STAT_MOD_KEYS)])
			return null
	var out: Dictionary = {}
	for key in STAT_MOD_KEYS:
		if not (value as Dictionary).has(key):
			continue
		var v: Variant = CoreNum.coerce_int(value[key])
		if v == null:
			push_error("StatusDef.from_dict: 'stat_mods.%s' 必须是整数（定值加性，可负），得到 %s" % [key, value[key]])
			return null
		if absi(v as int) > STAT_MOD_ABS_MAX:
			push_error("StatusDef.from_dict: 'stat_mods.%s' 绝对值必须 <= %d（§2.3 schema 上界），得到 %d" % [key, STAT_MOD_ABS_MAX, v])
			return null
		out[key] = v
	return out


## resists 归一化：dict，键 = element registry 闭集词（S2）——**与 stat_mods 不同**，键不是本文件可枚举的
## 固定白名单（registry 是外部 JSON，loader 读不到），故只做结构校验（非空字符串），registry 成员校验归
## content linter R5（见 armor_pen_flat 同款分工）。值 = signed int（delta，identity 0，|v| ≤ RESIST_BP_ABS_MAX）。
## 输出按**键的字母序**排序（键是开放集合，无法像 STAT_MOD_KEYS 那样按固定白名单序——字母序仍保证
## canonical round-trip 确定性）。
static func _normalize_resists(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("StatusDef.from_dict: 'resists' 必须是对象")
		return null
	var dict := value as Dictionary
	for k in dict:
		if typeof(k) != TYPE_STRING or (k as String).is_empty():
			push_error("StatusDef.from_dict: 'resists' 键必须是非空字符串，得到 %s" % k)
			return null
	var keys: Array = dict.keys()
	keys.sort()
	var out: Dictionary = {}
	for key in keys:
		var v: Variant = CoreNum.coerce_int(dict[key])
		if v == null:
			push_error("StatusDef.from_dict: 'resists.%s' 必须是整数（signed delta），得到 %s" % [key, dict[key]])
			return null
		if absi(v as int) > RESIST_BP_ABS_MAX:
			push_error("StatusDef.from_dict: 'resists.%s' 绝对值必须 <= %d（DP2 §10.2 schema 上界），得到 %d" % [key, RESIST_BP_ABS_MAX, v])
			return null
		out[key] = v
	return out


## control_toughness 归一化：{threshold(int>=0，默认 0), gain_per_attempt(int>=0，默认 0), decay_per_turn(int>=0，
## 默认 0)}，三键均 <= CONTROL_TOUGHNESS_VALUE_MAX。同 dot 惯例——`threshold<=0` 即未激活（identity），缺整段
## 填全 0。未知键 fail-loud（同 dot/DOT_KEYS 范式）。
static func _normalize_control_toughness(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("StatusDef.from_dict: 'control_toughness' 必须是对象")
		return null
	for k in (value as Dictionary):
		if not CONTROL_TOUGHNESS_KEYS.has(k):
			push_error("StatusDef.from_dict: 'control_toughness' 未知键 '%s'（允许：%s）" % [k, ", ".join(CONTROL_TOUGHNESS_KEYS)])
			return null
	var out: Dictionary = {}
	for key in CONTROL_TOUGHNESS_KEYS:
		var v: int = 0
		if (value as Dictionary).has(key):
			var cv: Variant = CoreNum.coerce_int((value as Dictionary)[key])
			if cv == null or (cv as int) < 0:
				push_error("StatusDef.from_dict: 'control_toughness.%s' 必须是整数 >= 0，得到 %s" % [key, (value as Dictionary)[key]])
				return null
			if (cv as int) > CONTROL_TOUGHNESS_VALUE_MAX:
				push_error("StatusDef.from_dict: 'control_toughness.%s' 必须 <= %d，得到 %d" % [key, CONTROL_TOUGHNESS_VALUE_MAX, cv])
				return null
			v = cv
		out[key] = v
	return out


## dot 归一化：{amount(int>=0，默认 0), damage_type(∈ DAMAGE_TYPES，默认 physical)}。amount>0 才 tick。
static func _normalize_dot(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("StatusDef.from_dict: 'dot' 必须是对象")
		return null
	for k in (value as Dictionary):
		if not DOT_KEYS.has(k):
			push_error("StatusDef.from_dict: 'dot' 未知键 '%s'（允许：%s）" % [k, ", ".join(DOT_KEYS)])
			return null
	var amount := 0
	if (value as Dictionary).has("amount"):
		var a: Variant = CoreNum.coerce_int(value["amount"])
		if a == null or (a as int) < 0:
			push_error("StatusDef.from_dict: 'dot.amount' 必须是整数 >= 0，得到 %s" % value["amount"])
			return null
		amount = a
	var dtype := "physical"
	if (value as Dictionary).has("damage_type"):
		var dt: Variant = value["damage_type"]
		if typeof(dt) != TYPE_STRING or not DAMAGE_TYPES.has(dt):
			push_error("StatusDef.from_dict: 'dot.damage_type' 必须 ∈ %s，得到 %s" % [DAMAGE_TYPES, dt])
			return null
		dtype = dt
	return {"amount": amount, "damage_type": dtype}


static func _set_nullable_string(sd: StatusDef, raw: Dictionary, key: String) -> bool:
	# 缺 → 保留默认 null；null → null；非空字符串 → 存；空串/其它类型 → fail-loud。
	if not raw.has(key):
		return true
	var v: Variant = raw[key]
	if v == null:
		sd.set(key, null)
		return true
	if typeof(v) == TYPE_STRING and not (v as String).is_empty():
		sd.set(key, v)
		return true
	push_error("StatusDef.from_dict: '%s' 必须是 null 或非空字符串，得到 %s" % [key, v])
	return false


func _stat_mods_copy() -> Dictionary:
	# 按 STAT_MOD_KEYS 固定顺序输出存在的键（canonical）。
	var out: Dictionary = {}
	for key in STAT_MOD_KEYS:
		if stat_mods.has(key):
			out[key] = stat_mods[key]
	return out


func _resists_copy() -> Dictionary:
	# 按键字母序输出（键是开放词库，见 _normalize_resists）。
	var keys: Array = resists.keys()
	keys.sort()
	var out: Dictionary = {}
	for key in keys:
		out[key] = resists[key]
	return out
