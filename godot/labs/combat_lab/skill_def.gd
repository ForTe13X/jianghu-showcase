class_name SkillDef
extends RefCounted
## 一招主动武学的静态定义（combat_lab 产出类型）。纯数据 RefCounted + 归一化 loader，不依赖 Node/场景树
## （ADR-0002 #2 / CLAUDE.md #3）。字段草案 docs/design/COMBAT_DESIGN.md §2，权威 combat_lab/CONTRACT.md。
##
## 数值纪律（CLAUDE.md #3/#4，跨平台位级确定）：全整数/定点。设计草案里的概率/命中修正浮点（0.35 / 0.0）
## 在此落地为**整数万分比**（basis points，0..10000）：effect.chance、accuracy_mod（有符号）。power 为整数基数。
## JSON 数字均解析为 float，故 loader 经 CoreNum.coerce_int 把整数值 float 回收为 int，小数/inf/nan 一律 fail-loud。
##
## 归一化风格与 core 类型一致（Stats/StatusEffect/WorldDelta）：未知键 / 缺必填 / 类型或范围不符一律 push_error
## 返回 null（数据源自文件，release 也失败）。ID 的 category.namespace.name 文法、tags 是否登记、target_rule
## 成员是否属 12 规则库、variant_of 引用是否存在——都归 content linter（tools/check_content.py，C1）/ 执行器（C3），
## 本 loader 只做单对象结构 + 数值归一化，不做跨文件引用与词库成员校验。
##
## 与 data/schemas/skill_def.schema.json 由 test_skill_def.gd 的 drift 门锁死一致——改字段须同改两处。

const LEGACY_SCHEMA_VERSION: int = 1
const SCHEMA_VERSION: int = 2
const BASIC_ATTACK_CUE: String = "basic_attack"
const BASIS_POINTS_MAX: int = 10000     # 万分比上限（chance）
const DURATION_PERMANENT: int = -1      # effect.duration 永久（与 StatusEffect 同义）

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const SKILL_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name", "school", "tags", "action_type",
	"cooldown", "qi_cost", "range", "aoe", "power", "damage_type", "element", "accuracy_mod",
	"crit_chance_mod_bp", "crit_mult_mod_bp", "armor_pen_flat", "lifesteal_bp", "qi_steal_bp",
	"target_rules_allowed", "target_rule_default", "effects", "charges_per_battle",
	"momentum_generate", "momentum_cost", "consume_status", "variant_of", "animation_cue",
]
const SKILL_KEYS_V1: PackedStringArray = [
	"schema_version", "id", "display_name", "school", "tags", "action_type",
	"cooldown", "qi_cost", "range", "aoe", "power", "damage_type", "element", "accuracy_mod",
	"crit_chance_mod_bp", "crit_mult_mod_bp", "armor_pen_flat", "lifesteal_bp", "qi_steal_bp",
	"target_rules_allowed", "target_rule_default", "effects", "charges_per_battle",
	"momentum_generate", "momentum_cost", "consume_status", "variant_of",
]
const SCHOOLS: PackedStringArray = ["external", "internal", "lightness", "arts"]
const ACTION_TYPES: PackedStringArray = ["attack", "buff", "heal", "control", "move"]
const DAMAGE_TYPES: PackedStringArray = ["physical", "internal"]
const AOE_SHAPES: PackedStringArray = ["single", "row", "column", "cross", "adjacent_all"]
const AOE_KEYS: PackedStringArray = ["shape", "size"]
const EFFECT_TYPES: PackedStringArray = ["damage", "apply_status", "remove_status", "shield", "move_self", "move_target"]
const EFFECT_KEYS: PackedStringArray = ["type", "status", "stacks", "duration", "chance", "amount"]

## 「可选、整数、>= min、有默认」的标量字段（成员名 == 键名）：key -> [min, default]。
## range 不在此表（成员名为 attack_range，避开 GDScript 内建 range()），单独处理。
## `crit_chance_mod_bp`/`crit_mult_mod_bp`（S1，DP2 §10.2）：暴击 delta 字段，**identity 0**（运行时才构造
## factor：`f_bp = 10000 + Σdelta`，通用律 §10.1）。**双载体**——同名字段也在 StatusDef（普攻 skill==null 时
## skill 侧取中性、status 侧照常生效 = build 授予的暴击继承普攻，§3「攻击侧字段是双载体」）。crit_mult 可负
## （削弱向量），故 min 为 −10000 非 0——`_opt_int` 的 min_val 参数本就支持负值。
## `armor_pen_flat`（S2，DP2 §10.2）：穿甲 flat delta，**identity 0**，非负（`[0,10000]`）。同属攻击侧双载体
## 字段（同名字段也在 StatusDef），普攻继承同 crit 惯例。管线消费见 DamagePipeline.resolve 的 S5 mitig 公式
## （S0 已就位，本字段只是把恒 0 占位换成内容来源，管线零改动）。
## `lifesteal_bp`/`qi_steal_bp`（S3，DP2 §10.2/§10.3）：回流 delta，**identity 0**，非负（`[0,10000]`）。
## 同属攻击侧双载体字段（同名字段也在 StatusDef），普攻继承同 crit/pen 惯例。S10 消费：lifesteal 基数 =
## hp_loss（§12 实伤口径）；qi_steal 基数 = min(defender.qi, hp_loss)（S3 子决策：drain 复用 hp_loss 同一量，
## 见 DamagePipeline.resolve 注释），两者均非 fold_group 成员（直接对基数取 bp 分成，不折进 raw 尺度乘区）。
const INT_FIELDS := {
	"cooldown": [0, 0], "qi_cost": [0, 0], "power": [0, 0],
	"momentum_generate": [0, 0], "momentum_cost": [0, 0],
	"crit_chance_mod_bp": [0, 0], "crit_mult_mod_bp": [-10000, 0],
	"armor_pen_flat": [0, 0], "lifesteal_bp": [0, 0], "qi_steal_bp": [0, 0],
}

## **schema 上界**（DP2 §2.3，S0 加）：key -> max。`power` 是伤害管线 `raw` 的主项（`raw = power + atk − mitig`），
## 原本无上界 = 单步 `x*f_bp` 的溢出面（`DamagePipeline.mul_bp_floor` 的 checked 守卫是第二道门；两门分工见
## §10.1「clamp-or-reject 之分」：单条内容值超界 → **reject**，聚合因子超界 → clamp）。
## **现有内容全在界内 → 加界 = 行为零变**（最大 power = 雷神印 90）。crit_chance_mod_bp/crit_mult_mod_bp 上界
## 见 DP2 §10.2 字段表（S1）；armor_pen_flat 上界（S2，`[0,10000]`）同表。
const INT_FIELD_MAX := {
	"power": 10000, "crit_chance_mod_bp": 10000, "crit_mult_mod_bp": 100000, "armor_pen_flat": 10000,
	"lifesteal_bp": 10000, "qi_steal_bp": 10000,
}

var schema_version: int = LEGACY_SCHEMA_VERSION
var id: String = ""
var display_name: String = ""
var school: String = ""
var tags: Array = []
var action_type: String = ""
var cooldown: int = 0
var qi_cost: int = 0
var attack_range: int = 1                 # to_dict 键为 "range"
var aoe: Dictionary = {"shape": "single", "size": 1}
var power: int = 0
var damage_type: String = "physical"
var element: String = "neutral"            # S2：攻击属性（单载体，仅 SkillDef），值域 = element_registry 闭集（R5 校验）
var accuracy_mod: int = 0                  # 有符号万分比
var crit_chance_mod_bp: int = 0            # S1：暴击几率 delta（identity 0，非负），DP2 §10.2；双载体普攻继承
var crit_mult_mod_bp: int = 0              # S1：暴击倍率 delta（identity 0，可负），DP2 §10.2；fold_group=crit
var armor_pen_flat: int = 0                # S2：穿甲 flat delta（identity 0，非负），DP2 §10.2；双载体普攻继承
var lifesteal_bp: int = 0                  # S3：吸血 delta（identity 0，非负），DP2 §10.2；双载体普攻继承；基数=hp_loss
var qi_steal_bp: int = 0                   # S3：吸气 delta（identity 0，非负），DP2 §10.2；双载体普攻继承；基数=min(qi,hp_loss)
var target_rules_allowed: Array = []
var target_rule_default: String = ""
var effects: Array = []                    # Array[Dictionary]（归一化后）
var charges_per_battle: Variant = null     # null（主动招式）或 int >= 1
var momentum_generate: int = 0
var momentum_cost: int = 0
var consume_status: Variant = null         # null 或非空 string（status.* ID）
var variant_of: Variant = null             # null 或非空 string（skill.* ID）
var animation_cue: String = ""             # v2 必填；combat-local presentation token


static func from_dict(raw: Dictionary) -> SkillDef:
	var parsed_version := LEGACY_SCHEMA_VERSION
	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or not [LEGACY_SCHEMA_VERSION, SCHEMA_VERSION].has(int(sv)):
			push_error("SkillDef.from_dict: 'schema_version' 必须是 1 或 2，得到 %s" % raw["schema_version"])
			return null
		parsed_version = int(sv)
	var allowed_keys := SKILL_KEYS_V1 if parsed_version == LEGACY_SCHEMA_VERSION else SKILL_KEYS
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错。
	for key in raw:
		if not allowed_keys.has(key):
			push_error("SkillDef.from_dict: 未知键 '%s'（schema v%d）" % [key, parsed_version])
			return null

	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("SkillDef.from_dict: 'id' 必填且为非空字符串，得到 %s" % raw_id)
		return null

	var sk := SkillDef.new()
	sk.schema_version = parsed_version
	sk.id = raw_id

	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("SkillDef.from_dict: 'display_name' 必须是字符串")
			return null
		sk.display_name = raw["display_name"]

	var sch: Variant = _req_enum(raw, "school", SCHOOLS)
	if sch == null:
		return null
	sk.school = sch

	var act: Variant = _req_enum(raw, "action_type", ACTION_TYPES)
	if act == null:
		return null
	sk.action_type = act

	if raw.has("tags"):
		var tg: Variant = _string_array(raw["tags"], "tags")
		if tg == null:
			return null
		sk.tags = tg

	# 一批 optional int >= min 字段（INT_FIELD_MAX 声明了上界的再查上界，§2.3）。
	for key in INT_FIELDS:
		var spec: Array = INT_FIELDS[key]
		var v: Variant = _opt_int(raw, key, spec[0], spec[1])
		if v == null:
			return null
		if INT_FIELD_MAX.has(key) and (v as int) > int(INT_FIELD_MAX[key]):
			push_error("SkillDef.from_dict: '%s' 必须 <= %d（§2.3 schema 上界），得到 %d" % [key, int(INT_FIELD_MAX[key]), v])
			return null
		sk.set(key, v)
	var rng_v: Variant = _opt_int(raw, "range", 0, 1)
	if rng_v == null:
		return null
	sk.attack_range = rng_v

	if raw.has("aoe"):
		var a: Variant = _normalize_aoe(raw["aoe"])
		if a == null:
			return null
		sk.aoe = a

	var dmg: Variant = _opt_enum(raw, "damage_type", DAMAGE_TYPES, "physical")
	if dmg == null:
		return null
	sk.damage_type = dmg

	# element（S2）：loader 只做结构校验（非空字符串，缺省 "neutral"）——registry 成员校验归 content linter
	# R5（loader 读不到外部 JSON 词库，同 target_rule_default 的既定分工）。
	if raw.has("element"):
		if typeof(raw["element"]) != TYPE_STRING or (raw["element"] as String).is_empty():
			push_error("SkillDef.from_dict: 'element' 必须是非空字符串，得到 %s" % raw["element"])
			return null
		sk.element = raw["element"]

	if raw.has("accuracy_mod"):
		var am: Variant = CoreNum.coerce_int(raw["accuracy_mod"])
		if am == null:
			push_error("SkillDef.from_dict: 'accuracy_mod' 必须是整数（万分比），得到 %s" % raw["accuracy_mod"])
			return null
		sk.accuracy_mod = am

	if raw.has("target_rules_allowed"):
		var tra: Variant = _string_array(raw["target_rules_allowed"], "target_rules_allowed")
		if tra == null:
			return null
		sk.target_rules_allowed = tra

	if raw.has("target_rule_default"):
		if typeof(raw["target_rule_default"]) != TYPE_STRING:
			push_error("SkillDef.from_dict: 'target_rule_default' 必须是字符串")
			return null
		sk.target_rule_default = raw["target_rule_default"]
	# 结构一致性：非空默认目标规则必须在允许列表内（词库成员校验归 C3，此处只查内部自洽）。
	if not sk.target_rule_default.is_empty() and not sk.target_rules_allowed.has(sk.target_rule_default):
		push_error("SkillDef.from_dict: 'target_rule_default'（%s）必须 ∈ target_rules_allowed %s" % [sk.target_rule_default, sk.target_rules_allowed])
		return null

	if raw.has("effects"):
		var ef: Variant = _normalize_effects(raw["effects"])
		if ef == null:
			return null
		sk.effects = ef

	if raw.has("charges_per_battle"):
		var c: Variant = raw["charges_per_battle"]
		if c != null:
			var ci: Variant = CoreNum.coerce_int(c)
			if ci == null or (ci as int) < 1:
				push_error("SkillDef.from_dict: 'charges_per_battle' 必须是 null 或整数 >= 1，得到 %s" % c)
				return null
			sk.charges_per_battle = ci

	if not _set_nullable_string(sk, raw, "consume_status"):
		return null
	if not _set_nullable_string(sk, raw, "variant_of"):
		return null

	if parsed_version == SCHEMA_VERSION:
		var cue: Variant = raw.get("animation_cue", null)
		if typeof(cue) != TYPE_STRING or not _valid_animation_cue(String(cue)) or String(cue) == BASIC_ATTACK_CUE:
			push_error("SkillDef.from_dict: schema v2 'animation_cue' 必须是合法且非保留 token")
			return null
		sk.animation_cue = String(cue)

	return sk


## canonical 序列化：按 SKILL_KEYS 固定顺序输出全字段（含默认），供 round-trip / state_hash / 回归门消费。
func to_dict() -> Dictionary:
	var out := {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"school": school,
		"tags": tags.duplicate(),
		"action_type": action_type,
		"cooldown": cooldown,
		"qi_cost": qi_cost,
		"range": attack_range,
		"aoe": aoe.duplicate(true),
		"power": power,
		"damage_type": damage_type,
		"element": element,
		"accuracy_mod": accuracy_mod,
		"crit_chance_mod_bp": crit_chance_mod_bp,
		"crit_mult_mod_bp": crit_mult_mod_bp,
		"armor_pen_flat": armor_pen_flat,
		"lifesteal_bp": lifesteal_bp,
		"qi_steal_bp": qi_steal_bp,
		"target_rules_allowed": target_rules_allowed.duplicate(),
		"target_rule_default": target_rule_default,
		"effects": _effects_copy(),
		"charges_per_battle": charges_per_battle,
		"momentum_generate": momentum_generate,
		"momentum_cost": momentum_cost,
		"consume_status": consume_status,
		"variant_of": variant_of,
	}
	if schema_version == SCHEMA_VERSION:
		out["animation_cue"] = animation_cue
	return out


static func from_json_string(text: String) -> SkillDef:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("SkillDef.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


func duplicate_def() -> SkillDef:
	return SkillDef.from_dict(to_dict())


func equals(other: SkillDef) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null / false） ----------

static func _opt_int(raw: Dictionary, key: String, min_val: int, default_val: int) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = CoreNum.coerce_int(raw[key])
	if v == null:
		push_error("SkillDef.from_dict: '%s' 必须是整数，得到 %s" % [key, raw[key]])
		return null
	if (v as int) < min_val:
		push_error("SkillDef.from_dict: '%s' 必须 >= %d，得到 %d" % [key, min_val, v])
		return null
	return v


static func _req_enum(raw: Dictionary, key: String, allowed: PackedStringArray) -> Variant:
	if not raw.has(key):
		push_error("SkillDef.from_dict: '%s' 必填" % key)
		return null
	var v: Variant = raw[key]
	if typeof(v) != TYPE_STRING or not allowed.has(v):
		push_error("SkillDef.from_dict: '%s' 必须 ∈ %s，得到 %s" % [key, allowed, v])
		return null
	return v


static func _opt_enum(raw: Dictionary, key: String, allowed: PackedStringArray, default_val: String) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = raw[key]
	if typeof(v) != TYPE_STRING or not allowed.has(v):
		push_error("SkillDef.from_dict: '%s' 必须 ∈ %s，得到 %s" % [key, allowed, v])
		return null
	return v


static func _string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("SkillDef.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("SkillDef.from_dict: '%s' 元素必须是字符串，得到 %s" % [field, e])
			return null
		out.append(e)
	return out


static func _set_nullable_string(sk: SkillDef, raw: Dictionary, key: String) -> bool:
	# 缺 → 保留默认 null；null → null；非空字符串 → 存；空串/其它类型 → fail-loud。
	if not raw.has(key):
		return true
	var v: Variant = raw[key]
	if v == null:
		sk.set(key, null)
		return true
	if typeof(v) == TYPE_STRING and not (v as String).is_empty():
		sk.set(key, v)
		return true
	push_error("SkillDef.from_dict: '%s' 必须是 null 或非空字符串，得到 %s" % [key, v])
	return false


static func _normalize_aoe(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("SkillDef.from_dict: 'aoe' 必须是对象")
		return null
	for k in (value as Dictionary):
		if not AOE_KEYS.has(k):
			push_error("SkillDef.from_dict: 'aoe' 未知键 '%s'（允许：%s）" % [k, ", ".join(AOE_KEYS)])
			return null
	var shape := "single"
	if (value as Dictionary).has("shape"):
		var sh: Variant = value["shape"]
		if typeof(sh) != TYPE_STRING or not AOE_SHAPES.has(sh):
			push_error("SkillDef.from_dict: 'aoe.shape' 必须 ∈ %s，得到 %s" % [AOE_SHAPES, sh])
			return null
		shape = sh
	var size := 1
	if (value as Dictionary).has("size"):
		var s: Variant = CoreNum.coerce_int(value["size"])
		if s == null or (s as int) < 1:
			push_error("SkillDef.from_dict: 'aoe.size' 必须是整数 >= 1，得到 %s" % value["size"])
			return null
		size = s
	return {"shape": shape, "size": size}


## 效果数组归一化的公开入口。SkillDef 是「命中效果结构」的单一权威（EFFECT_KEYS/EFFECT_TYPES）；被动心法
## （MindlawDef，C4）复用同一结构而不新写 effect 类型（COMBAT_DESIGN §2「effect 复用招式 effects 结构」）。
## 返回 Array[Dictionary]（canonical）或 null（fail-loud）。错误消息带 SkillDef 前缀——effect 结构本就归 SkillDef。
static func normalize_effects(value: Variant) -> Variant:
	return _normalize_effects(value)


static func _normalize_effects(value: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("SkillDef.from_dict: 'effects' 必须是数组")
		return null
	var out: Array = []
	for raw_e in value:
		var e: Variant = _normalize_effect(raw_e)
		if e == null:
			return null
		out.append(e)
	return out


static func _normalize_effect(raw_e: Variant) -> Variant:
	if typeof(raw_e) != TYPE_DICTIONARY:
		push_error("SkillDef.from_dict: 'effects' 元素必须是对象，得到 %s" % raw_e)
		return null
	for k in (raw_e as Dictionary):
		if not EFFECT_KEYS.has(k):
			push_error("SkillDef.from_dict: effect 未知键 '%s'（允许：%s）" % [k, ", ".join(EFFECT_KEYS)])
			return null
	var t: Variant = (raw_e as Dictionary).get("type", null)
	if typeof(t) != TYPE_STRING or not EFFECT_TYPES.has(t):
		push_error("SkillDef.from_dict: effect 'type' 必填且 ∈ %s，得到 %s" % [EFFECT_TYPES, t])
		return null
	# 按 EFFECT_KEYS 顺序插入存在的键 → 输出确定性（golden 友好）。
	var e := {"type": t}
	if (raw_e as Dictionary).has("status"):
		if typeof(raw_e["status"]) != TYPE_STRING or (raw_e["status"] as String).is_empty():
			push_error("SkillDef.from_dict: effect 'status' 必须是非空字符串，得到 %s" % raw_e["status"])
			return null
		e["status"] = raw_e["status"]
	if (raw_e as Dictionary).has("stacks"):
		var st: Variant = CoreNum.coerce_int(raw_e["stacks"])
		if st == null or (st as int) < 1:
			push_error("SkillDef.from_dict: effect 'stacks' 必须是整数 >= 1，得到 %s" % raw_e["stacks"])
			return null
		e["stacks"] = st
	if (raw_e as Dictionary).has("duration"):
		var du: Variant = CoreNum.coerce_int(raw_e["duration"])
		if du == null or ((du as int) != DURATION_PERMANENT and (du as int) < 1):
			push_error("SkillDef.from_dict: effect 'duration' 必须是整数 >= 1 或 -1(永久)，得到 %s" % raw_e["duration"])
			return null
		e["duration"] = du
	if (raw_e as Dictionary).has("chance"):
		var ch: Variant = CoreNum.coerce_int(raw_e["chance"])
		if ch == null or (ch as int) < 0 or (ch as int) > BASIS_POINTS_MAX:
			push_error("SkillDef.from_dict: effect 'chance' 必须是整数万分比 0..%d，得到 %s" % [BASIS_POINTS_MAX, raw_e["chance"]])
			return null
		e["chance"] = ch
	if (raw_e as Dictionary).has("amount"):
		var am: Variant = CoreNum.coerce_int(raw_e["amount"])
		if am == null or (am as int) < 0:
			push_error("SkillDef.from_dict: effect 'amount' 必须是整数 >= 0，得到 %s" % raw_e["amount"])
			return null
		e["amount"] = am
	return e


func _effects_copy() -> Array:
	var out: Array = []
	for e in effects:
		out.append((e as Dictionary).duplicate(true))
	return out


static func _valid_animation_cue(value: String) -> bool:
	if value.is_empty() or value[0] < "a" or value[0] > "z":
		return false
	for index in range(1, value.length()):
		var c := value[index]
		if not ((c >= "a" and c <= "z") or (c >= "0" and c <= "9") or c == "_"):
			return false
	return true
