class_name LoadoutDef
extends RefCounted
## 一个角色的战前出手配置（combat_lab 产出类型）。纯数据 RefCounted + 归一化 loader，不依赖 Node/场景树。
## 字段草案 docs/design/COMBAT_DESIGN.md §2，权威 combat_lab/CONTRACT.md。
##
## character_id 既是本 def 的去重键（T1 一角色一份配置），又是对 npc.* 内容的引用——引用存在校验跨 lab
## （combat 域内无 npc 内容），故 content linter 跳过其解析、只查非空/全局去重。slots 槽序 = 出手优先级（槽 1→4
## 扫描，SPEC 决策顺位契约）。conditions 从 T1 起就是数组（上限 1 = CONDITIONS_MAX）以便 T2/T3 零迁移——**T1 恒为
## 空**（条件求值是 T2 的事，SPEC 范围）；**C9a 起元素是条件对象 `{kind, <param>}`**（结构权威 = 出手条件库
## ConditionRules，loader 委托 `normalize_condition` 归一，同 MindlawDef 委托 SkillDef.normalize_effects 的范式）。
## 条件对象形状/kind 白名单不由本 loader 自持，见 ConditionRules；条件求值门在执行器（ActionExecutor._eval_skill_row）。
##
## 与 data/schemas/loadout_def.schema.json 由 test_loadout_def.gd 的 drift 门锁死一致——改字段须同改两处。

const SCHEMA_VERSION: int = 1
const SLOT_MAX: int = 4              # 4 主动招式槽（COMBAT_DESIGN §2）
const CONDITIONS_MAX: int = 1        # T1/T2 每槽至多 1 条件

const LOADOUT_KEYS: PackedStringArray = [
	"schema_version", "character_id", "grade", "stance", "passive_id", "lightness_id", "slots",
]
const STANCES: PackedStringArray = ["kill", "cautious", "snatch", "breakout"]
# 构筑档位（矩阵 grade 轴的 loadout 侧权威，ST4b）：normal = 朴素基线 build（#4/#6 断言载体）；
# master = 备战/精英 build（C9+ 未建，词汇预留）；control = 控制流 build（施加 stun/dot/减速取胜多敌，
# 设计 §5「赢 1v3 = 控制 build 成就」）。SimAnalysis.classify_cell 从玩家 loadout 的 grade 派生格坐标，
# on_matrix 只认 {normal,master}（MATRIX_GRADES）→ control build 落 off-matrix，不污染 #4/#6 normal 基线。
const GRADES: PackedStringArray = ["normal", "master", "control"]
const GRADE_DEFAULT: String = "normal"
const SLOT_KEYS: PackedStringArray = ["skill_id", "target_rule", "conditions"]

var schema_version: int = SCHEMA_VERSION
var character_id: String = ""
var grade: String = GRADE_DEFAULT
var stance: String = "kill"
var passive_id: String = ""
var lightness_id: String = ""
var slots: Array = []               # Array[Dictionary]（归一化后，各含 SLOT_KEYS）


static func from_dict(raw: Dictionary) -> LoadoutDef:
	for key in raw:
		if not LOADOUT_KEYS.has(key):
			push_error("LoadoutDef.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(LOADOUT_KEYS)])
			return null

	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or (sv as int) != SCHEMA_VERSION:
			push_error("LoadoutDef.from_dict: 'schema_version' 必须是 %d，得到 %s" % [SCHEMA_VERSION, raw["schema_version"]])
			return null

	var raw_cid: Variant = raw.get("character_id", null)
	if typeof(raw_cid) != TYPE_STRING or (raw_cid as String).is_empty():
		push_error("LoadoutDef.from_dict: 'character_id' 必填且为非空字符串，得到 %s" % raw_cid)
		return null

	var ld := LoadoutDef.new()
	ld.character_id = raw_cid

	if raw.has("grade"):
		var grd: Variant = raw["grade"]
		if typeof(grd) != TYPE_STRING or not GRADES.has(grd):
			push_error("LoadoutDef.from_dict: 'grade' 必须 ∈ %s，得到 %s" % [GRADES, grd])
			return null
		ld.grade = grd

	if raw.has("stance"):
		var stc: Variant = raw["stance"]
		if typeof(stc) != TYPE_STRING or not STANCES.has(stc):
			push_error("LoadoutDef.from_dict: 'stance' 必须 ∈ %s，得到 %s" % [STANCES, stc])
			return null
		ld.stance = stc

	if not _set_opt_string(ld, raw, "passive_id"):
		return null
	if not _set_opt_string(ld, raw, "lightness_id"):
		return null

	if raw.has("slots"):
		var sl: Variant = _normalize_slots(raw["slots"])
		if sl == null:
			return null
		ld.slots = sl

	return ld


## canonical 序列化：按 LOADOUT_KEYS 固定顺序输出全字段（含默认）。
func to_dict() -> Dictionary:
	return {
		"schema_version": schema_version,
		"character_id": character_id,
		"grade": grade,
		"stance": stance,
		"passive_id": passive_id,
		"lightness_id": lightness_id,
		"slots": _slots_copy(),
	}


static func from_json_string(text: String) -> LoadoutDef:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("LoadoutDef.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


func duplicate_def() -> LoadoutDef:
	return LoadoutDef.from_dict(to_dict())


func equals(other: LoadoutDef) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()


# ---------- 归一化助手 ----------

static func _set_opt_string(ld: LoadoutDef, raw: Dictionary, key: String) -> bool:
	# 可选字符串字段（passive_id/lightness_id），默认空串（= 未装配）；非字符串 fail-loud。
	if not raw.has(key):
		return true
	if typeof(raw[key]) != TYPE_STRING:
		push_error("LoadoutDef.from_dict: '%s' 必须是字符串，得到 %s" % [key, raw[key]])
		return false
	ld.set(key, raw[key])
	return true


static func _normalize_slots(value: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("LoadoutDef.from_dict: 'slots' 必须是数组")
		return null
	if (value as Array).size() > SLOT_MAX:
		push_error("LoadoutDef.from_dict: 'slots' 至多 %d 个，得到 %d" % [SLOT_MAX, (value as Array).size()])
		return null
	var out: Array = []
	for raw_s in value:
		var s: Variant = _normalize_slot(raw_s)
		if s == null:
			return null
		out.append(s)
	return out


static func _normalize_slot(raw_s: Variant) -> Variant:
	if typeof(raw_s) != TYPE_DICTIONARY:
		push_error("LoadoutDef.from_dict: 'slots' 元素必须是对象，得到 %s" % raw_s)
		return null
	for k in (raw_s as Dictionary):
		if not SLOT_KEYS.has(k):
			push_error("LoadoutDef.from_dict: slot 未知键 '%s'（允许：%s）" % [k, ", ".join(SLOT_KEYS)])
			return null

	var sid: Variant = (raw_s as Dictionary).get("skill_id", null)
	if typeof(sid) != TYPE_STRING or (sid as String).is_empty():
		push_error("LoadoutDef.from_dict: slot 'skill_id' 必填且为非空字符串，得到 %s" % sid)
		return null

	var target_rule := ""
	if (raw_s as Dictionary).has("target_rule"):
		if typeof(raw_s["target_rule"]) != TYPE_STRING:
			push_error("LoadoutDef.from_dict: slot 'target_rule' 必须是字符串，得到 %s" % raw_s["target_rule"])
			return null
		target_rule = raw_s["target_rule"]

	var conditions: Array = []
	if (raw_s as Dictionary).has("conditions"):
		var raw_c: Variant = raw_s["conditions"]
		if typeof(raw_c) != TYPE_ARRAY:
			push_error("LoadoutDef.from_dict: slot 'conditions' 必须是数组")
			return null
		if (raw_c as Array).size() > CONDITIONS_MAX:
			push_error("LoadoutDef.from_dict: slot 'conditions' 至多 %d 个，得到 %d" % [CONDITIONS_MAX, (raw_c as Array).size()])
			return null
		# T2 条件门（C9a）：条件元素是**对象** `{kind, <param>}`，结构权威委托给出手条件库 ConditionRules
		# （同 MindlawDef 委托 SkillDef.normalize_effects 归一 effect 的范式；条件对象形状不由 LoadoutDef 自持）。
		# T1 恒空（条件求值是 T2 的事）；空数组 round-trip 与旧 string_array 版逐位相同 → 零迁移。
		for c in raw_c:
			var nc: Variant = ConditionRules.normalize_condition(c)
			if nc == null:
				return null
			conditions.append(nc)

	return {"skill_id": sid, "target_rule": target_rule, "conditions": conditions}


func _slots_copy() -> Array:
	var out: Array = []
	for s in slots:
		out.append((s as Dictionary).duplicate(true))
	return out
