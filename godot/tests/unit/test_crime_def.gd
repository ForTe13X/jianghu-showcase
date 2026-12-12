extends GutTest
## ClCrimeDef 单测（crime_law_lab CL1）。覆盖：
##   1) 归一化 + 默认填充 + whole-number-float 回收；
##   2) fail-loud 守卫（未知键 / 缺必填 id / 类型/范围不符 / law_heat_delta 万分比上界 / 非串 tag）；
##   3) round-trip 稳定 + GOLDEN 形状冻结 + seed 内容全加载；
##   4) schema/代码 drift 门（键集合/量纲上界/下界/lint 声明单一权威）。

const SCHEMA_PATH := "res://labs/crime_law_lab/data/schemas/crime_def.schema.json"
const CRIMES_DIR := "res://labs/crime_law_lab/data/crimes/"


func _minimal() -> Dictionary:
	# id 是唯一必填字段。
	return {"id": "crime.theft"}


func _full() -> Dictionary:
	return {
		"id": "crime.murder", "display_name": "杀人",
		"wanted_delta": 100, "law_heat_delta": 3000, "bounty_delta": 500,
		"tags": ["murder"],
	}


# ---------- 归一化 + 默认 ----------

func test_minimal_fills_defaults() -> void:
	var c := ClCrimeDef.from_dict(_minimal())
	assert_not_null(c)
	assert_eq(c.id, "crime.theft")
	assert_eq(c.display_name, "")
	assert_eq(c.wanted_delta, 0)
	assert_eq(c.law_heat_delta, 0)
	assert_eq(c.bounty_delta, 0)
	assert_eq(c.tags, [])
	assert_eq(c.schema_version, 1)


func test_full_load() -> void:
	var c := ClCrimeDef.from_dict(_full())
	assert_not_null(c)
	assert_eq(c.display_name, "杀人", "中文只进 display_name")
	assert_eq(c.wanted_delta, 100)
	assert_eq(c.law_heat_delta, 3000, "万分比 30%")
	assert_eq(c.bounty_delta, 500)
	assert_eq(c.tags, ["murder"])


func test_whole_number_float_coerced() -> void:
	# JSON 把整数字面量解析为 float；loader 须回收为 int。
	var c := ClCrimeDef.from_dict({
		"id": "crime.theft",
		"wanted_delta": 10.0, "law_heat_delta": 300.0, "bounty_delta": 20.0,
	})
	assert_not_null(c)
	assert_eq(c.wanted_delta, 10)
	assert_eq(typeof(c.wanted_delta), TYPE_INT)
	assert_eq(c.law_heat_delta, 300)
	assert_eq(typeof(c.law_heat_delta), TYPE_INT)
	assert_eq(c.bounty_delta, 20)
	assert_eq(typeof(c.bounty_delta), TYPE_INT)


func test_tags_defensive_copy() -> void:
	# 输入数组后续被改动不应回灌到已构造对象。
	var raw_tags: Array = ["theft"]
	var c := ClCrimeDef.from_dict({"id": "crime.theft", "tags": raw_tags})
	assert_not_null(c)
	raw_tags.append("murder")
	assert_eq(c.tags, ["theft"], "tags 应为防御性拷贝，不受源数组后续改动影响")


# ---------- fail-loud 守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "typo": 1}))
	assert_push_error("未知键")


func test_missing_id_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"wanted_delta": 10}))
	assert_push_error("'id' 必填")


func test_empty_id_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": ""}))
	assert_push_error("'id' 必填")


func test_non_string_id_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": 42}))
	assert_push_error("'id' 必填")


func test_bad_schema_version_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "schema_version": 2}))
	assert_push_error("'schema_version' 必须是 1")


func test_negative_wanted_delta_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "wanted_delta": -1}))
	assert_push_error("'wanted_delta' 必须 >=")


func test_negative_bounty_delta_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "bounty_delta": -5}))
	assert_push_error("'bounty_delta' 必须 >=")


func test_negative_law_heat_delta_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "law_heat_delta": -1}))
	assert_push_error("'law_heat_delta' 必须 >=")


func test_fractional_int_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "wanted_delta": 1.5}))
	assert_push_error("'wanted_delta' 必须是整数")


func test_display_name_non_string_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "display_name": 7}))
	assert_push_error("'display_name' 必须是字符串")


func test_non_string_tag_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "tags": ["theft", 3]}))
	assert_push_error("'tags' 元素必须是字符串")


func test_tags_not_array_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "tags": "theft"}))
	assert_push_error("'tags' 必须是数组")


# ---------- 万分比上界（clamp-or-reject：超界 reject 非 clamp）----------

func test_law_heat_delta_at_bound_ok() -> void:
	assert_not_null(ClCrimeDef.from_dict({"id": "crime.theft", "law_heat_delta": ClCrimeDef.BASIS_POINTS_MAX}), "上界本身合法")


func test_law_heat_delta_above_bound_rejected() -> void:
	assert_null(ClCrimeDef.from_dict({"id": "crime.theft", "law_heat_delta": ClCrimeDef.BASIS_POINTS_MAX + 1}))
	assert_push_error("'law_heat_delta' 必须 <=")


# ---------- round-trip / golden / seed ----------

func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var c := ClCrimeDef.from_dict(_minimal())
	assert_eq(c.to_dict(), {
		"schema_version": 1, "id": "crime.theft", "display_name": "",
		"wanted_delta": 0, "law_heat_delta": 0, "bounty_delta": 0, "tags": [],
	}, "ClCrimeDef.to_dict 形状/默认漂移")


func test_round_trip_stable() -> void:
	var c := ClCrimeDef.from_dict(_full())
	var c2 := ClCrimeDef.from_dict(c.to_dict())
	assert_eq(c2.to_dict(), c.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_from_json_string_bad_top_level() -> void:
	assert_null(ClCrimeDef.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


func test_seed_content_loads() -> void:
	# CL1 seed catalog：6 条罪案须全部加载成功且 round-trip 稳定。
	var dir := DirAccess.open(CRIMES_DIR)
	assert_not_null(dir, "data/crimes/ 应存在（CL1 seed catalog）")
	if dir == null:
		return
	var count := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		count += 1
		var c := ClCrimeDef.from_json_string(FileAccess.get_file_as_string(CRIMES_DIR + fname))
		assert_not_null(c, "seed crime 应加载成功：%s" % fname)
		if c != null:
			assert_eq(ClCrimeDef.from_dict(c.to_dict()).to_dict(), c.to_dict(), "%s round-trip 稳定" % fname)
	assert_eq(count, 6, "CL1 应有 6 条 seed 罪案")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(ClCrimeDef.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	var code_keys: Array = []
	for k in ClCrimeDef.CRIME_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 ClCrimeDef.CRIME_KEYS 逐项一致（含顺序）")

	assert_eq(int(schema["schema_version"]), ClCrimeDef.SCHEMA_VERSION, "schema_version 漂移")

	# 量纲上界（law_heat_delta 万分比 [0,10000]）——单一权威 = 代码 INT_FIELD_MAX。
	assert_eq(int(schema["fields"]["law_heat_delta"]["max"]), int(ClCrimeDef.INT_FIELD_MAX["law_heat_delta"]), "law_heat_delta 万分比上界漂移")

	# 非负下界（三个 int 字段 min 均 0）——单一权威 = 代码 INT_FIELDS。
	for key in ["wanted_delta", "law_heat_delta", "bounty_delta"]:
		assert_eq(int(schema["fields"][key]["min"]), int(ClCrimeDef.INT_FIELDS[key][0]), "%s 下界漂移" % key)

	# lint 字段声明是 schema 驱动的单一权威（check_content 消费）——tags → law 域。
	assert_eq(schema["lint"]["tag_fields"], [{"path": "tags", "domain": "law"}], "R3 tag_fields 声明漂移")
	assert_eq(schema["lint"]["id_field"], "id", "id_field 声明漂移")
