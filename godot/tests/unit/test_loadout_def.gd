extends GutTest
## C1 LoadoutDef 归一化 loader 单测。覆盖归一化 / fail-loud 守卫 / seed round-trip / golden + schema drift 门。

const SCHEMA_PATH := "res://labs/combat_lab/data/schemas/loadout_def.schema.json"
const SEED_DIR := "res://labs/combat_lab/data/loadouts/"


# ---------- 归一化 ----------

func test_minimal_fills_defaults() -> void:
	var ld := LoadoutDef.from_dict({"character_id": "npc.qinghe.x"})
	assert_not_null(ld)
	assert_eq(ld.character_id, "npc.qinghe.x")
	assert_eq(ld.grade, "normal", "grade 默认 normal")
	assert_eq(ld.stance, "kill", "stance 默认 kill")
	assert_eq(ld.passive_id, "")
	assert_eq(ld.lightness_id, "")
	assert_eq(ld.slots, [])


# ---------- grade（构筑档位，ST4b 矩阵 grade 轴 loadout 侧权威）----------

func test_grade_control_loads() -> void:
	var ld := LoadoutDef.from_dict({"character_id": "npc.qinghe.chen_yu.control", "grade": "control"})
	assert_not_null(ld)
	assert_eq(ld.grade, "control", "控制流 build 档位")


func test_grade_master_loads() -> void:
	var ld := LoadoutDef.from_dict({"character_id": "npc.x.y", "grade": "master"})
	assert_not_null(ld)
	assert_eq(ld.grade, "master")


func test_bad_grade_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "grade": "elite"}))
	assert_push_error("'grade' 必须 ∈")


func test_grade_nonstring_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "grade": 2}))
	assert_push_error("'grade' 必须 ∈")


func test_full_load() -> void:
	var ld := LoadoutDef.from_dict({
		"schema_version": 1, "character_id": "npc.qinghe.chen_yu", "stance": "breakout",
		"passive_id": "mindlaw.tiebushan", "lightness_id": "light.tiyunzong",
		"slots": [
			{"skill_id": "skill.palm.hantan_zhang", "target_rule": "nearest_enemy", "conditions": []},
			{"skill_id": "skill.blade.pofeng_dao"},
		],
	})
	assert_not_null(ld)
	assert_eq(ld.stance, "breakout")
	assert_eq(ld.passive_id, "mindlaw.tiebushan")
	assert_eq(ld.slots.size(), 2)
	assert_eq(ld.slots[0], {"skill_id": "skill.palm.hantan_zhang", "target_rule": "nearest_enemy", "conditions": []})
	assert_eq(ld.slots[1], {"skill_id": "skill.blade.pofeng_dao", "target_rule": "", "conditions": []}, "slot 缺省填默认")


func test_schema_version_whole_float_coerced() -> void:
	var ld := LoadoutDef.from_dict({"character_id": "npc.x.y", "schema_version": 1.0})
	assert_not_null(ld)
	assert_eq(ld.schema_version, 1)


# ---------- 校验守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "typo": 1}))
	assert_push_error("未知键")


func test_missing_character_id_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"stance": "kill"}))
	assert_push_error("'character_id' 必填")


func test_empty_character_id_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": ""}))
	assert_push_error("'character_id' 必填")


func test_bad_stance_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "stance": "berserk"}))
	assert_push_error("'stance' 必须 ∈")


func test_too_many_slots_rejected() -> void:
	var five: Array = []
	for i in range(5):
		five.append({"skill_id": "skill.x.s%d" % i})
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "slots": five}))
	assert_push_error("'slots' 至多 4 个")


func test_slot_unknown_key_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "slots": [{"skill_id": "skill.x.y", "enabled": true}]}))
	assert_push_error("slot 未知键")


func test_slot_missing_skill_id_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "slots": [{"target_rule": "nearest_enemy"}]}))
	assert_push_error("slot 'skill_id' 必填")


func test_slot_empty_skill_id_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "slots": [{"skill_id": ""}]}))
	assert_push_error("slot 'skill_id' 必填")


func test_conditions_over_cap_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "slots": [{"skill_id": "skill.x.y", "conditions": ["a", "b"]}]}))
	assert_push_error("slot 'conditions' 至多 1 个")


func test_conditions_nonobject_rejected() -> void:
	# C9a：条件元素升格为对象，委托 ConditionRules.normalize_condition（非字符串/非对象 fail-loud）。
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "slots": [{"skill_id": "skill.x.y", "conditions": [7]}]}))
	assert_push_error("条件必须是对象")


func test_condition_object_normalized() -> void:
	# C9a：合法条件对象经 ConditionRules 归一为 canonical {kind, status}。
	var ld := LoadoutDef.from_dict({"character_id": "npc.x.y", "slots": [{"skill_id": "skill.x.y",
		"conditions": [{"kind": "target_has_status", "status": "status.chill"}]}]})
	assert_not_null(ld)
	assert_eq(ld.slots[0]["conditions"], [{"kind": "target_has_status", "status": "status.chill"}])


func test_condition_bad_kind_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "slots": [{"skill_id": "skill.x.y",
		"conditions": [{"kind": "self_hp_below"}]}]}))
	assert_push_error("'kind' 必填且 ∈")


func test_passive_id_nonstring_rejected() -> void:
	assert_null(LoadoutDef.from_dict({"character_id": "npc.x.y", "passive_id": 7}))
	assert_push_error("'passive_id' 必须是字符串")


# ---------- round-trip / seed 内容 ----------

func test_to_dict_golden_shape() -> void:
	var ld := LoadoutDef.from_dict({"character_id": "npc.x.y"})
	assert_eq(ld.to_dict(), {
		"schema_version": 1, "character_id": "npc.x.y", "grade": "normal", "stance": "kill",
		"passive_id": "", "lightness_id": "", "slots": [],
	}, "LoadoutDef.to_dict 形状/默认漂移")


func test_round_trip_stable() -> void:
	var ld := LoadoutDef.from_dict({
		"character_id": "npc.x.y", "stance": "breakout",
		"slots": [{"skill_id": "skill.a.b", "target_rule": "nearest_enemy",
			"conditions": [{"kind": "target_has_status", "status": "status.chill"}]}],
	})
	var ld2 := LoadoutDef.from_dict(ld.to_dict())
	assert_eq(ld2.to_dict(), ld.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_seed_content_loads() -> void:
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录应存在：%s" % SEED_DIR)
	var count := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var ld := LoadoutDef.from_json_string(FileAccess.get_file_as_string(SEED_DIR + fname))
		assert_not_null(ld, "seed loadout 应加载成功：%s" % fname)
		if ld != null:
			assert_eq(LoadoutDef.from_dict(ld.to_dict()).to_dict(), ld.to_dict(), "%s round-trip 稳定" % fname)
			count += 1
	assert_gt(count, 0, "应至少加载到一个 seed loadout")


func test_from_json_string_bad_top_level() -> void:
	assert_null(LoadoutDef.from_json_string("42"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(LoadoutDef.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	var code_keys: Array = []
	for k in LoadoutDef.LOADOUT_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 LoadoutDef.LOADOUT_KEYS 逐项一致（含顺序）")

	assert_eq(schema["enums"]["stance"], _to_array(LoadoutDef.STANCES), "stance 枚举漂移")
	assert_eq(schema["enums"]["grade"], _to_array(LoadoutDef.GRADES), "grade 枚举漂移")
	assert_eq(schema["slot"]["keys"], _to_array(LoadoutDef.SLOT_KEYS), "slot.keys 漂移")
	assert_eq(int(schema["slot"]["max_slots"]), LoadoutDef.SLOT_MAX, "slot.max_slots 漂移")
	assert_eq(int(schema["slot"]["conditions_max"]), LoadoutDef.CONDITIONS_MAX, "conditions_max 漂移")
	assert_eq(int(schema["schema_version"]), LoadoutDef.SCHEMA_VERSION, "schema_version 漂移")

	# ---- lint 段逐键 drift 钉（D-23 W1-B #6）----
	# check_content 的每条规则都只看 schema 的 `lint` 段声明；声明被删 = 那条规则**静默失效**，
	# 删完当天全绿。故每个 lint 键各钉一条字面量（**逐键**，不整 dict 比一次——整比加新键即红 = 噪音）。
	# 取值走 `lint.get(k)` 而非 `lint[k]`：键被整删时 `lint[k]` 抛引擎级「Invalid access」并中断本函数
	# （虽也红，但 message 打不出来、其余钉不再执行）；`.get()` → null，红得干净且其余钉照跑。
	var lint: Dictionary = schema["lint"]
	# 变异钉：删掉 lint 里任一键 → 对应那条断言转红。
	# loadout 是本仓引用面最宽的内容集（技能 / 心法 / 条件里的状态三类引用全在这里），
	# 删掉 ref_fields = 出招表里所有 skill_id / passive_id 打错全部不再被任何门发现。
	assert_eq(lint.get("id_field"), "character_id", "lint.id_field 声明漂移（loadout 的 ID 字段不是 'id'）")
	assert_eq(lint.get("ref_fields"), [
		{"path": "slots[].skill_id", "category": "skill"},
		{"path": "passive_id", "category": "mindlaw"},
		{"path": "slots[].conditions[].status", "category": "status"},
	], "R2 ref_fields 声明漂移")
	assert_eq(lint.get("tag_fields"), [], "R3 tag_fields 声明漂移（loadout 自身不带 tag）")
	assert_eq(lint.get("weight_fields"), [], "R4 weight_fields 声明漂移（loadout 无权重字段）")
	# 变异钉：删掉 registry_fields 里 slots[].conditions[].kind 那条 → 条件库闭集不再被 R5 校验，本条转红。
	assert_eq(lint.get("registry_fields"), [
		{"path": "slots[].target_rule", "registry": "target_rule"},
		{"path": "slots[].conditions[].kind", "registry": "condition"},
	], "R5 registry_fields 声明漂移（目标规则库 / 条件库两分离词库）")


func _to_array(psa: PackedStringArray) -> Array:
	var out: Array = []
	for s in psa:
		out.append(s)
	return out
