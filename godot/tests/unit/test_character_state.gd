extends GutTest
## S3 Stats / CharacterState 归一化 loader 单测。覆盖：
##   1) 归一化：缺字段填默认、类型强制、防御性拷贝；
##   2) 校验守卫（数据源 → release 也须 push_error，用 assert_push_error 消费——GUT 否则判 Unexpected Error）；
##   3) JSON round-trip（含 int 经 JSON 解析为 float 的强制回收路径）；
##   4) GOLDEN 形状冻结 + schema/代码 drift 门（键集合/默认/约束单一权威，防三处漂移）。

const SCHEMA_PATH := "res://data/schemas/character_state.schema.json"


# ---------- Stats：归一化 ----------

func test_stats_defaults_all_zero() -> void:
	assert_eq(Stats.from_dict({}).to_dict(),
		{"hp": 0, "stamina": 0, "inner": 0, "attack": 0, "defense": 0, "speed": 0, "evasion": 0},
		"空 dict 应得到七维全默认 0")


func test_stats_partial_fill() -> void:
	var s := Stats.from_dict({"hp": 100, "attack": 12})
	assert_eq(s.hp, 100)
	assert_eq(s.attack, 12)
	assert_eq(s.defense, 0, "未给的字段应为默认 0")


func test_stats_get_stat_accessor() -> void:
	var s := Stats.from_dict({"speed": 7})
	assert_eq(s.get_stat("speed"), 7)


func test_stats_keys_are_real_properties() -> void:
	# 守卫：STAT_KEYS 里的每个名字都必须是 Stats 的真实属性（from_dict 用 set(key,..) 依赖此不变量）。
	var s := Stats.new()
	for k in Stats.STAT_KEYS:
		assert_ne(s.get(k), null, "STAT_KEYS 中的 '%s' 必须是 Stats 的真实属性" % k)


func test_stats_whole_number_float_coerced() -> void:
	# JSON 数字可能被解析为 float；整数值的 float 应被回收为 int。
	assert_eq(Stats.from_dict({"hp": 50.0}).hp, 50, "整数值 float 应强制为 int")


func test_stats_duplicate_and_equals() -> void:
	var a := Stats.from_dict({"hp": 10, "speed": 3})
	var b := a.duplicate_stats()
	assert_true(a.equals(b), "duplicate 后应相等")
	b.hp = 11
	assert_false(a.equals(b), "改副本不应影响原件（值相等判定）")


# ---------- Stats：校验守卫 ----------

func test_stats_unknown_key_rejected() -> void:
	assert_null(Stats.from_dict({"attak": 5}), "未知属性键应返回 null")
	assert_push_error("未知属性键", "拼错的属性键应 push_error（防静默退化为默认）")


func test_stats_fractional_float_rejected() -> void:
	assert_null(Stats.from_dict({"hp": 5.5}), "小数应返回 null")
	assert_push_error("必须是整数", "小数属性应 push_error")


func test_stats_negative_rejected() -> void:
	assert_null(Stats.from_dict({"attack": -1}), "负值应返回 null")
	assert_push_error("必须 >=", "负值属性应 push_error")


func test_stats_string_value_rejected() -> void:
	assert_null(Stats.from_dict({"hp": "100"}), "字符串数值应返回 null")
	assert_push_error("必须是整数", "字符串属性应 push_error")


# ---------- CharacterState：归一化 ----------

func _full_raw() -> Dictionary:
	return {
		"id": "npc.qinghe.lin_wan",
		"display_name": "林晚",
		"stats": {"hp": 120, "stamina": 30, "inner": 40, "attack": 15, "defense": 8, "speed": 11, "evasion": 6},
		"skills": ["skill.palm.hantan_zhang"],
		"equipped_items": ["item.weapon.old_iron_sword"],
		"traits": ["compassionate"],
		"statuses": [{"status_id": "status.chill", "stacks": 1}],
		"tags": ["palm", "cold"],
	}


func test_character_full_load() -> void:
	var c := CharacterState.from_dict(_full_raw())
	assert_not_null(c)
	assert_eq(c.id, "npc.qinghe.lin_wan")
	assert_eq(c.display_name, "林晚")
	assert_eq(c.stats.hp, 120)
	assert_eq(c.skills, ["skill.palm.hantan_zhang"])
	assert_eq(c.tags, ["palm", "cold"])


func test_character_minimal_defaults() -> void:
	var c := CharacterState.from_dict({"id": "npc.qinghe.chen_yu"})
	assert_not_null(c)
	assert_eq(c.display_name, "", "display_name 默认空串")
	assert_eq(c.skills, [], "skills 默认空数组")
	assert_eq(c.statuses, [], "statuses 默认空数组")
	assert_eq(c.stats.to_dict(), Stats.new().to_dict(), "stats 缺失应为全默认")


func test_character_defensive_copy_of_arrays() -> void:
	var skills := ["skill.palm.hantan_zhang"]
	var c := CharacterState.from_dict({"id": "npc.x.y", "skills": skills})
	skills.append("skill.palm.injected")
	assert_eq(c.skills, ["skill.palm.hantan_zhang"], "loader 应防御性拷贝，源数组变动不应影响已加载状态")


func test_character_to_dict_arrays_are_copies() -> void:
	var c := CharacterState.from_dict(_full_raw())
	var d := c.to_dict()
	d["skills"].append("mutated")
	assert_eq(c.skills.size(), 1, "to_dict 返回的数组应是副本，外部改动不回灌内部状态")


# ---------- CharacterState：校验守卫 ----------

func test_character_missing_id_rejected() -> void:
	assert_null(CharacterState.from_dict({"display_name": "无名"}), "缺 id 应返回 null")
	assert_push_error("'id' 必填", "缺 id 应 push_error")


func test_character_empty_id_rejected() -> void:
	assert_null(CharacterState.from_dict({"id": ""}), "空 id 应返回 null")
	assert_push_error("'id' 必填", "空 id 应 push_error")


func test_character_nonstring_id_rejected() -> void:
	assert_null(CharacterState.from_dict({"id": 123}), "非字符串 id 应返回 null")
	assert_push_error("'id' 必填", "非字符串 id 应 push_error")


func test_character_nonstring_skill_element_rejected() -> void:
	assert_null(CharacterState.from_dict({"id": "npc.x.y", "skills": ["ok", 42]}), "非字符串元素应返回 null")
	assert_push_error("元素必须是字符串", "string-array 非字符串元素应 push_error")


func test_character_bad_stats_propagates_null() -> void:
	# 委托 Stats.from_dict，其内部 push_error 一次；CharacterState 不再重复报错。
	assert_null(CharacterState.from_dict({"id": "npc.x.y", "stats": {"hp": -5}}), "坏 stats 应使整体返回 null")
	assert_push_error("必须 >=", "坏 stats 由 Stats 层 push_error")


func test_character_stats_wrong_type_rejected() -> void:
	assert_null(CharacterState.from_dict({"id": "npc.x.y", "stats": [1, 2]}), "stats 非对象应返回 null")
	assert_push_error("'stats' 必须是对象", "stats 类型错误应 push_error")


# ---------- JSON round-trip ----------

func test_json_round_trip_stable() -> void:
	# S4 起 statuses 类型化（经 CoreNum.coerce_int 回收 float→int），含数值的 statuses 现在也 round-trip 稳定
	# ——这正是 S4 消除的 S3 遗留漂移：JSON 把数字解析为 float，但重载时被强制回收为 int。
	var raw := _full_raw()
	raw["statuses"] = [{"status_id": "status.chill", "stacks": 2, "duration": 3}]
	var c := CharacterState.from_dict(raw)
	var text := JSON.stringify(c.to_dict())
	var c2 := CharacterState.from_json_string(text)
	assert_not_null(c2, "JSON 文本应能重新加载")
	assert_eq(c2.to_dict(), c.to_dict(), "JSON round-trip 后 to_dict 应等价（stats + statuses 均经 float→int 回收）")


func test_statuses_typed_and_normalized() -> void:
	# statuses 元素类型化为 StatusEffect，缺字段填默认（duration=-1 永久 / source=""）。
	var c := CharacterState.from_dict(_full_raw())
	assert_eq(c.statuses.size(), 1)
	assert_true(c.statuses[0] is StatusEffect, "statuses 元素应类型化为 StatusEffect")
	assert_eq(c.statuses[0].status_id, "status.chill")
	assert_eq(c.statuses[0].stacks, 1)
	assert_eq(c.to_dict()["statuses"], [{"status_id": "status.chill", "stacks": 1, "duration": -1, "source": ""}],
		"to_dict 应输出 StatusEffect 的 canonical dict（含默认填充）")


func test_bad_status_propagates_null() -> void:
	# 委托 StatusEffect.from_dict，其内部 push_error 一次；CharacterState 不再重复报错。
	assert_null(CharacterState.from_dict({"id": "npc.x.y", "statuses": [{"stacks": 1}]}), "坏 status（缺 status_id）应使整体返回 null")
	assert_push_error("'status_id' 必填", "坏 status 由 StatusEffect 层 push_error")


func test_nonobject_status_element_rejected() -> void:
	assert_null(CharacterState.from_dict({"id": "npc.x.y", "statuses": ["not_an_object"]}), "statuses 非对象元素应返回 null")
	assert_push_error("'statuses' 元素必须是对象", "statuses 非对象元素应 push_error")


func test_from_json_string_non_object_rejected() -> void:
	assert_null(CharacterState.from_json_string("[1,2,3]"), "顶层非对象应返回 null")
	assert_push_error("顶层必须是 JSON 对象", "非对象 JSON 应 push_error")


# ---------- 结构约束 ----------

func test_types_are_refcounted_not_node() -> void:
	# ADR-0002 #2：core 不依赖场景树。静态类型即 RefCounted。
	assert_true(Stats.new() is RefCounted)
	assert_true(CharacterState.new() is RefCounted)


# ---------- GOLDEN 形状 + schema/代码 drift 门 ----------

func test_golden_to_dict_shape() -> void:
	# 钉死 to_dict 的字段名/顺序/默认值。字段重命名、默认漂移、stats 顺序变动都会在此变红。
	var c := CharacterState.from_dict({
		"id": "npc.qinghe.lin_wan",
		"display_name": "林晚",
		"stats": {"hp": 100, "attack": 12},
		"skills": ["skill.palm.hantan_zhang"],
		"tags": ["palm", "cold"],
	})
	assert_eq(c.to_dict(), {
		"id": "npc.qinghe.lin_wan",
		"display_name": "林晚",
		"stats": {"hp": 100, "stamina": 0, "inner": 0, "attack": 12, "defense": 0, "speed": 0, "evasion": 0},
		"skills": ["skill.palm.hantan_zhang"],
		"equipped_items": [],
		"traits": [],
		"statuses": [],
		"tags": ["palm", "cold"],
	}, "CharacterState.to_dict 形状/默认漂移")


func test_schema_matches_code() -> void:
	# 单一权威门：schema JSON 与 core 代码常量必须一致，防「改代码忘改 schema」或反之。
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	# stats 键集合与顺序
	var code_keys: Array = []
	for k in Stats.STAT_KEYS:
		code_keys.append(k)
	assert_eq(schema["stats"]["keys"], code_keys, "schema stats.keys 必须与 Stats.STAT_KEYS 逐项一致（含顺序）")
	assert_eq(int(schema["stats"]["min"]), Stats.STAT_MIN, "schema stats.min 与 Stats.STAT_MIN 漂移")
	assert_eq(int(schema["stats"]["default"]), Stats.STAT_DEFAULT, "schema stats.default 与 Stats.STAT_DEFAULT 漂移")

	# CharacterState 字段集合
	var schema_fields: Array = schema["fields"].keys()
	schema_fields.sort()
	var code_fields := ["id", "display_name", "stats", "skills", "equipped_items", "traits", "statuses", "tags"]
	code_fields.sort()
	assert_eq(schema_fields, code_fields, "schema fields 必须与 CharacterState 字段集合一致")
	assert_eq(int(schema["schema_version"]), 1, "schema_version 应与 CONTRACT 当前版本 1 一致")
