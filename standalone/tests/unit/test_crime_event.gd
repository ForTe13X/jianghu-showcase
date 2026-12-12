extends GutTest
## ClCrimeEvent 单测（crime_law_lab CL3）。覆盖：
##   1) 归一化 + 默认填充 + whole-number-float 回收（day/wanted_delta）+ victim_faction null/字符串;
##   2) fail-loud 守卫（未知键 / 缺必填 instance_id·crime_id·tile_id / 非串或空 / 负 int / 小数 / witnessed 非 bool / victim_faction 空串或非串非 null）;
##   3) round-trip 稳定 + GOLDEN 形状冻结 + effective_victim_faction 缺省回退;
##   4) schema/代码 drift 门（键集合/schema_version/字段 required·default·min 单一权威）。

const SCHEMA_PATH := "res://labs/crime_law_lab/data/schemas/crime_event.schema.json"


func _minimal() -> Dictionary:
	# 三个必填非空字符串（instance_id / crime_id / tile_id）。
	return {"instance_id": "crime#000001", "crime_id": "crime.theft", "tile_id": "tile.qinghe.town"}


func _full() -> Dictionary:
	return {
		"instance_id": "crime#000042", "crime_id": "crime.murder", "tile_id": "tile.qinghe.town",
		"day": 7, "witnessed": true, "victim_faction": "faction.six_doors", "wanted_delta": 100,
	}


# ---------- 归一化 + 默认 ----------

func test_minimal_fills_defaults() -> void:
	var e := ClCrimeEvent.from_dict(_minimal())
	assert_not_null(e)
	assert_eq(e.instance_id, "crime#000001")
	assert_eq(e.crime_id, "crime.theft")
	assert_eq(e.tile_id, "tile.qinghe.town")
	assert_eq(e.day, 0)
	assert_eq(e.witnessed, false)
	assert_eq(e.victim_faction, null, "victim_faction 缺省为 null")
	assert_eq(e.wanted_delta, 0)


func test_full_load() -> void:
	var e := ClCrimeEvent.from_dict(_full())
	assert_not_null(e)
	assert_eq(e.instance_id, "crime#000042")
	assert_eq(e.crime_id, "crime.murder")
	assert_eq(e.tile_id, "tile.qinghe.town")
	assert_eq(e.day, 7)
	assert_eq(e.witnessed, true)
	assert_eq(e.victim_faction, "faction.six_doors")
	assert_eq(e.wanted_delta, 100)


func test_whole_number_float_coerced() -> void:
	# JSON 把整数字面量解析为 float；loader 须回收为 int（day/wanted_delta）。
	var e := ClCrimeEvent.from_dict({
		"instance_id": "crime#000001", "crime_id": "crime.theft", "tile_id": "tile.qinghe.town",
		"day": 7.0, "wanted_delta": 100.0,
	})
	assert_not_null(e)
	assert_eq(typeof(e.day), TYPE_INT)
	assert_eq(e.day, 7)
	assert_eq(typeof(e.wanted_delta), TYPE_INT)
	assert_eq(e.wanted_delta, 100)


func test_victim_faction_explicit_null() -> void:
	var e := ClCrimeEvent.from_dict({
		"instance_id": "crime#000001", "crime_id": "crime.theft", "tile_id": "tile.qinghe.town",
		"victim_faction": null,
	})
	assert_not_null(e)
	assert_eq(e.victim_faction, null, "显式 null 合法")


# ---------- fail-loud 守卫 ----------

func test_unknown_key_rejected() -> void:
	var d := _minimal()
	d["typo"] = 1
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("未知键")


func test_schema_version_key_rejected() -> void:
	# schema_version 不在 EVENT_KEYS（运行时记录），误传应被未知键守卫挡下。
	var d := _minimal()
	d["schema_version"] = 1
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("未知键")


func test_missing_instance_id_rejected() -> void:
	assert_null(ClCrimeEvent.from_dict({"crime_id": "crime.theft", "tile_id": "tile.qinghe.town"}))
	assert_push_error("'instance_id' 必填")


func test_missing_crime_id_rejected() -> void:
	assert_null(ClCrimeEvent.from_dict({"instance_id": "crime#000001", "tile_id": "tile.qinghe.town"}))
	assert_push_error("'crime_id' 必填")


func test_missing_tile_id_rejected() -> void:
	assert_null(ClCrimeEvent.from_dict({"instance_id": "crime#000001", "crime_id": "crime.theft"}))
	assert_push_error("'tile_id' 必填")


func test_empty_instance_id_rejected() -> void:
	var d := _minimal()
	d["instance_id"] = ""
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'instance_id' 必填")


func test_non_string_crime_id_rejected() -> void:
	var d := _minimal()
	d["crime_id"] = 42
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'crime_id' 必填")


func test_negative_day_rejected() -> void:
	var d := _minimal()
	d["day"] = -1
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'day' 必须 >=")


func test_fractional_day_rejected() -> void:
	var d := _minimal()
	d["day"] = 1.5
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'day' 必须是整数")


func test_negative_wanted_delta_rejected() -> void:
	var d := _minimal()
	d["wanted_delta"] = -1
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'wanted_delta' 必须 >=")


func test_witnessed_non_bool_rejected() -> void:
	var d := _minimal()
	d["witnessed"] = 1   # int 非 bool（strict TYPE_BOOL，避 1 被静默当 true）
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'witnessed' 必须是布尔")


func test_victim_faction_empty_string_rejected() -> void:
	var d := _minimal()
	d["victim_faction"] = ""
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'victim_faction' 必须是非空字符串或 null")


func test_victim_faction_non_string_non_null_rejected() -> void:
	var d := _minimal()
	d["victim_faction"] = 42
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'victim_faction' 必须是非空字符串或 null")


func test_from_json_string_bad_top_level() -> void:
	assert_null(ClCrimeEvent.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- codex cycle#3 Finding 3：ID 格式门（运行时记录无 content linter，格式校验落 loader） ----------
# 变异钉：去掉 from_dict 里的 ClIdFormat 格式门 → 下列全部转失败（坏格式 ID 被静默接受）。

func test_instance_id_no_prefix_rejected() -> void:
	var d := _minimal()
	d["instance_id"] = "x"
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("必须匹配 crime#NNNNNN")


func test_instance_id_non_digit_rejected() -> void:
	var d := _minimal()
	d["instance_id"] = "crime#abc"
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("必须匹配 crime#NNNNNN")


func test_instance_id_five_digits_rejected() -> void:
	var d := _minimal()
	d["instance_id"] = "crime#12345"   # 5 位（须恰好 6 位）
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("必须匹配 crime#NNNNNN")


func test_instance_id_seven_digits_rejected() -> void:
	var d := _minimal()
	d["instance_id"] = "crime#1234567"   # 7 位
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("必须匹配 crime#NNNNNN")


func test_instance_id_chinese_rejected() -> void:
	var d := _minimal()
	d["instance_id"] = "罪案#000001"
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("必须匹配 crime#NNNNNN")


func test_crime_id_wrong_category_rejected() -> void:
	var d := _minimal()
	d["crime_id"] = "skill.palm.hantan_zhang"   # skill.* 非 crime.*
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'crime_id' 必须是 crime.* 类别")


func test_crime_id_no_category_rejected() -> void:
	var d := _minimal()
	d["crime_id"] = "theft"   # 无 category 前缀
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'crime_id' 必须是 crime.* 类别")


func test_tile_id_wrong_category_rejected() -> void:
	var d := _minimal()
	d["tile_id"] = "crime.theft"   # crime.* 非 tile.*
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'tile_id' 必须是 tile.* 类别")


func test_victim_faction_wrong_category_rejected() -> void:
	var d := _minimal()
	d["victim_faction"] = "npc.qinghe.lin_wan"   # npc.* 非 faction.*
	assert_null(ClCrimeEvent.from_dict(d))
	assert_push_error("'victim_faction' 必须是 faction.* 类别")


func test_valid_ids_still_accepted() -> void:
	# 正常路径不动：合法 crime#NNNNNN / crime.* / tile.* / faction.* 仍全部接受。
	var e := ClCrimeEvent.from_dict(_full())
	assert_not_null(e, "合法 ID 格式仍被接受（正常路径逐位不变）")


# ---------- effective_victim_faction ----------

func test_effective_victim_faction_defaults() -> void:
	var e := ClCrimeEvent.from_dict(_minimal())
	assert_eq(e.effective_victim_faction(), ClCrimeEvent.DEFAULT_VICTIM_FACTION,
		"缺省 victim_faction → DEFAULT_VICTIM_FACTION（faction.six_doors）")
	assert_eq(e.effective_victim_faction(), "faction.six_doors")


func test_effective_victim_faction_explicit() -> void:
	var d := _minimal()
	d["victim_faction"] = "faction.black_wind"
	var e := ClCrimeEvent.from_dict(d)
	assert_eq(e.effective_victim_faction(), "faction.black_wind")


# ---------- round-trip / golden ----------

func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var e := ClCrimeEvent.from_dict(_minimal())
	assert_eq(e.to_dict(), {
		"instance_id": "crime#000001", "crime_id": "crime.theft", "tile_id": "tile.qinghe.town",
		"day": 0, "witnessed": false, "victim_faction": null, "wanted_delta": 0,
	}, "ClCrimeEvent.to_dict 形状/默认漂移")


func test_round_trip_stable() -> void:
	var e := ClCrimeEvent.from_dict(_full())
	var e2 := ClCrimeEvent.from_dict(e.to_dict())
	assert_eq(e2.to_dict(), e.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_round_trip_null_victim_faction() -> void:
	# null victim_faction 经 round-trip 保持 null（非退化为空串/缺省）。
	var e := ClCrimeEvent.from_dict(_minimal())
	var e2 := ClCrimeEvent.from_dict(e.to_dict())
	assert_eq(e2.victim_faction, null)


func test_duplicate_and_equals() -> void:
	var e := ClCrimeEvent.from_dict(_full())
	var e2 := e.duplicate_event()
	assert_true(e.equals(e2))
	e2.day = 999
	assert_false(e.equals(e2), "改字段后不再相等")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(ClCrimeEvent.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	# keys ↔ EVENT_KEYS（含顺序）。
	var code_keys: Array = []
	for k in ClCrimeEvent.EVENT_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 ClCrimeEvent.EVENT_KEYS 逐项一致（含顺序）")

	assert_eq(int(schema["schema_version"]), ClCrimeEvent.SCHEMA_VERSION, "schema_version 漂移")

	# 必填字符串字段声明。
	for key in ClCrimeEvent.REQUIRED_STRING_FIELDS:
		assert_true(schema["fields"][key]["required"], "%s 应声明 required" % key)

	# int 字段 min/default 单一权威 = 代码 INT_FIELDS。
	for key in ClCrimeEvent.INT_FIELDS:
		var spec: Array = ClCrimeEvent.INT_FIELDS[key]
		assert_eq(int(schema["fields"][key]["min"]), int(spec[0]), "%s 下界漂移" % key)
		assert_eq(int(schema["fields"][key]["default"]), int(spec[1]), "%s 默认漂移" % key)
		assert_false(schema["fields"][key]["required"], "%s 应为可选" % key)

	# witnessed / victim_faction 默认漂移。
	assert_eq(schema["fields"]["witnessed"]["default"], false, "witnessed 默认应 false")
	assert_eq(schema["fields"]["victim_faction"]["default"], null, "victim_faction 默认应 null")
