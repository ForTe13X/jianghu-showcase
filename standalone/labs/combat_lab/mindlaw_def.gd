class_name MindlawDef
extends RefCounted
## 一门被动心法的静态定义（combat_lab C4）。纯数据 RefCounted + 归一化 loader，不依赖 Node/场景树
## （ADR-0002 #2 / CLAUDE.md #3）。字段草案 docs/design/COMBAT_DESIGN.md §2，权威 combat_lab/CONTRACT.md。
##
## 被动心法 = **1 触发器 + 1 效果 + 反应预算**（COMBAT_DESIGN §2）：
##   - trigger：7 触发器白名单（闭集，扩充红线：不加万能触发器）。其中两个带参：
##       on_hp_below → trigger_param = int 万分比阈值（1..10000，hp/hp_max < 阈值 时触发）；
##       on_status_gained → trigger_param = 非空 status.* ID（获得该状态时触发）；
##       其余 5 个（on_battle_start/on_turn_start/on_hit_taken/on_crit_dealt/on_kill）无参，trigger_param 须缺省/null。
##   - effects：**复用 SkillDef 的 effect 结构**（不新写 effect 类型，COMBAT_DESIGN §2）——经 SkillDef.normalize_effects 归一。
##   - charges_per_battle：反应预算（PP，圣兽之王式），**默认 3、恒为正整数**（被动触发次数硬有界，是确定性收敛的保险，
##       也是 build 旋钮：装备/内功境界可加上限）。与主动招 SkillDef.charges_per_battle 默认 null（不限）不同。
##
## 归一化风格同 core / SkillDef（未知键 / 缺必填 / 坏枚举/范围 / 参数与触发器不匹配 → push_error 返回 null，fail-loud）。
## trigger 是 loader 枚举（同 school/action_type），非独立 registry——它不属「目标规则库/条件库/tag 词库」三分离词库。
## ID 文法、tags 登记、passive_id/effect.status 引用存在归 content linter；本 loader 只做单对象结构 + 数值归一化。
##
## 与 data/schemas/mindlaw_def.schema.json 由 test_mindlaw_def.gd 的 drift 门锁死一致——改字段须同改两处。

const SCHEMA_VERSION: int = 1
const BASIS_POINTS_MAX: int = 10000     # on_hp_below 阈值上限（万分比）
const CHARGES_DEFAULT: int = 3          # 反应预算默认（COMBAT_DESIGN §2）

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const MINDLAW_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name", "tags", "trigger", "trigger_param",
	"effects", "charges_per_battle",
]
## 7 触发器白名单（闭集）。前 5 无参，后 2 带参（见 PARAM_*）。
const TRIGGERS: PackedStringArray = [
	"on_battle_start", "on_turn_start", "on_hit_taken", "on_crit_dealt", "on_kill",
	"on_hp_below", "on_status_gained",
]
const TRIGGER_INT_PARAM: PackedStringArray = ["on_hp_below"]        # trigger_param = int 万分比 1..10000
const TRIGGER_STATUS_PARAM: PackedStringArray = ["on_status_gained"]  # trigger_param = 非空 status.* ID

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var display_name: String = ""
var tags: Array = []
var trigger: String = ""
var trigger_param: Variant = null       # null（无参触发器）/ int（on_hp_below）/ String（on_status_gained）
var effects: Array = []                  # Array[Dictionary]（归一化后，复用 SkillDef effect 结构）
var charges_per_battle: int = CHARGES_DEFAULT


static func from_dict(raw: Dictionary) -> MindlawDef:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错。
	for key in raw:
		if not MINDLAW_KEYS.has(key):
			push_error("MindlawDef.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(MINDLAW_KEYS)])
			return null

	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or (sv as int) != SCHEMA_VERSION:
			push_error("MindlawDef.from_dict: 'schema_version' 必须是 %d，得到 %s" % [SCHEMA_VERSION, raw["schema_version"]])
			return null

	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("MindlawDef.from_dict: 'id' 必填且为非空字符串，得到 %s" % raw_id)
		return null

	var ml := MindlawDef.new()
	ml.id = raw_id

	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("MindlawDef.from_dict: 'display_name' 必须是字符串")
			return null
		ml.display_name = raw["display_name"]

	if raw.has("tags"):
		var tg: Variant = _string_array(raw["tags"], "tags")
		if tg == null:
			return null
		ml.tags = tg

	# trigger（必填枚举）。
	var trg: Variant = raw.get("trigger", null)
	if typeof(trg) != TYPE_STRING or not TRIGGERS.has(trg):
		push_error("MindlawDef.from_dict: 'trigger' 必填且 ∈ %s，得到 %s" % [TRIGGERS, trg])
		return null
	ml.trigger = trg

	# trigger_param：按 trigger 校验存在性与类型（参数与触发器不匹配是内容 bug，fail-loud）。
	# 返回 [ok, value]——「合法无参」(true, null) 与「错误」(false, null) 不可混淆。
	var pr: Array = _normalize_trigger_param(trg, raw)
	if not pr[0]:
		return null       # _normalize_trigger_param 已 push_error
	ml.trigger_param = pr[1]

	# effects：复用 SkillDef 的 effect 结构（不新写 effect 类型）。
	if raw.has("effects"):
		var ef: Variant = SkillDef.normalize_effects(raw["effects"])
		if ef == null:
			return null
		ml.effects = ef

	# charges_per_battle：反应预算，正整数，默认 3（恒有界，见文件头）。
	if raw.has("charges_per_battle"):
		var c: Variant = CoreNum.coerce_int(raw["charges_per_battle"])
		if c == null or (c as int) < 1:
			push_error("MindlawDef.from_dict: 'charges_per_battle' 必须是整数 >= 1，得到 %s" % raw["charges_per_battle"])
			return null
		ml.charges_per_battle = c

	return ml


## canonical 序列化：按 MINDLAW_KEYS 固定顺序输出全字段（含默认）。
func to_dict() -> Dictionary:
	return {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"tags": tags.duplicate(),
		"trigger": trigger,
		"trigger_param": trigger_param,
		"effects": _effects_copy(),
		"charges_per_battle": charges_per_battle,
	}


static func from_json_string(text: String) -> MindlawDef:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("MindlawDef.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


func duplicate_def() -> MindlawDef:
	return MindlawDef.from_dict(to_dict())


func equals(other: MindlawDef) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()


# ---------- 归一化助手（fail-loud） ----------

## 按 trigger 归一化 trigger_param，返回 **[ok: bool, value: Variant]**：
##   - 带参触发器（on_hp_below/on_status_gained）：必须提供合法参数 → [true, 值]；缺或非法 → push_error [false, null]。
##   - 无参触发器：trigger_param 须缺省或显式 null → [true, null]；携带非 null → push_error [false, null]。
## 用 [ok, value] 而非裸返回值：否则「合法无参」与「错误」都是 null，调用方无法区分（本函数首版 bug）。
static func _normalize_trigger_param(trg: String, raw: Dictionary) -> Array:
	var has_param: bool = raw.has("trigger_param") and raw["trigger_param"] != null
	if TRIGGER_INT_PARAM.has(trg):
		if not has_param:
			push_error("MindlawDef.from_dict: 触发器 '%s' 需要 int 万分比 trigger_param" % trg)
			return [false, null]
		var v: Variant = CoreNum.coerce_int(raw["trigger_param"])
		if v == null or (v as int) < 1 or (v as int) > BASIS_POINTS_MAX:
			push_error("MindlawDef.from_dict: '%s' 的 trigger_param 必须是整数万分比 1..%d，得到 %s" % [trg, BASIS_POINTS_MAX, raw["trigger_param"]])
			return [false, null]
		return [true, v]
	if TRIGGER_STATUS_PARAM.has(trg):
		if not has_param:
			push_error("MindlawDef.from_dict: 触发器 '%s' 需要非空 status.* 字符串 trigger_param" % trg)
			return [false, null]
		var s: Variant = raw["trigger_param"]
		if typeof(s) != TYPE_STRING or (s as String).is_empty():
			push_error("MindlawDef.from_dict: '%s' 的 trigger_param 必须是非空字符串（status.* ID），得到 %s" % [trg, s])
			return [false, null]
		return [true, s]
	# 无参触发器：不允许携带非 null trigger_param。
	if has_param:
		push_error("MindlawDef.from_dict: 触发器 '%s' 不接受 trigger_param（得到 %s）" % [trg, raw["trigger_param"]])
		return [false, null]
	return [true, null]


static func _string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("MindlawDef.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("MindlawDef.from_dict: '%s' 元素必须是字符串，得到 %s" % [field, e])
			return null
		out.append(e)
	return out


func _effects_copy() -> Array:
	var out: Array = []
	for e in effects:
		out.append((e as Dictionary).duplicate(true))
	return out
