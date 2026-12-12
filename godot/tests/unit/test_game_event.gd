extends GutTest
## S5 GameEvent 归一化 loader 单测。覆盖：
##   1) 归一化：缺字段填默认（day=0 / source_system="" / payload={}）、day 的 whole-number float→int 回收、payload 深拷贝隔离；
##   2) 校验守卫（数据源 → release 也须 push_error，用 assert_push_error 消费，否则 GUT 判 Unexpected Error）：
##      未知键 / type 缺失空非串 / day 负或小数 / source_system 非串 / payload 非对象；
##   3) GOLDEN 形状冻结 + schema/代码 drift 门（键集合/默认/约束单一权威）。

const SCHEMA_PATH := "res://data/schemas/game_event.schema.json"


# ---------- 归一化 ----------

func test_minimal_fills_defaults() -> void:
	var e := GameEvent.from_dict({"type": "caravan_robbed"})
	assert_not_null(e)
	assert_eq(e.type, "caravan_robbed")
	assert_eq(e.day, 0, "day 默认 0")
	assert_eq(e.source_system, "", "source_system 默认空串")
	assert_eq(e.payload, {}, "payload 默认空对象")


func test_full_load() -> void:
	var e := GameEvent.from_dict({
		"type": "caravan_robbed", "day": 35, "source_system": "economy",
		"payload": {"loot_value": 120, "witnessed": true},
	})
	assert_eq(e.day, 35)
	assert_eq(e.source_system, "economy")
	assert_eq(e.payload, {"loot_value": 120, "witnessed": true})


func test_day_whole_number_float_coerced() -> void:
	# JSON 数字均解析为 float；整数值的 day 应回收为 int。
	var e := GameEvent.from_dict({"type": "t", "day": 12.0})
	assert_eq(e.day, 12, "整数值 float day 应回收为 int")
	assert_eq(typeof(e.day), TYPE_INT)


func test_payload_defensive_copy_on_load() -> void:
	var src := {"n": 1}
	var e := GameEvent.from_dict({"type": "t", "payload": src})
	src["n"] = 999
	assert_eq(e.payload["n"], 1, "payload 应深拷贝隔离，改源 dict 不应影响已构造事件")


func test_payload_defensive_copy_on_to_dict() -> void:
	var e := GameEvent.from_dict({"type": "t", "payload": {"n": 1}})
	var out := e.to_dict()
	out["payload"]["n"] = 777
	assert_eq(e.payload["n"], 1, "改 to_dict().payload 不应回写事件内部")


func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var e := GameEvent.from_dict({"type": "caravan_robbed", "day": 3})
	assert_eq(e.to_dict(), {
		"type": "caravan_robbed", "day": 3, "source_system": "", "payload": {},
	}, "GameEvent.to_dict 形状/顺序/默认漂移")


func test_round_trip_stable() -> void:
	var e := GameEvent.from_dict({"type": "x", "day": 2, "source_system": "law", "payload": {"a": 1}})
	var e2 := GameEvent.from_dict(e.to_dict())
	assert_eq(e2.to_dict(), e.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_json_round_trip_day_coerced_payload_opaque() -> void:
	# 结构字段 day 经 CoreNum 回收为 int；但 payload 是不透明内容，core 不归一化其数值——
	# JSON 数字在 payload 内保持 float（整数纪律由发出系统自守，见 CONTRACT）。此边界须显式钉住。
	var e := GameEvent.from_json_string('{"type":"x","day":5,"payload":{"k":2}}')
	assert_not_null(e)
	assert_eq(e.day, 5, "结构字段 day 应回收为 int")
	assert_eq(typeof(e.day), TYPE_INT)
	assert_eq(typeof(e.payload["k"]), TYPE_FLOAT, "payload 数值不被 core 归一化（不透明），JSON 整数保持 float")


func test_duplicate_and_equals() -> void:
	var a := GameEvent.from_dict({"type": "x", "day": 1, "payload": {"k": 1}})
	var b := a.duplicate_event()
	assert_true(a.equals(b), "duplicate 后应相等")
	b.payload["k"] = 9
	assert_false(a.equals(b), "改副本 payload 不应影响原件（深拷贝 + 值相等判定）")


# ---------- 校验守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(GameEvent.from_dict({"type": "x", "typ": 1}), "未知键应返回 null")
	assert_push_error("未知键")


func test_missing_type_rejected() -> void:
	assert_null(GameEvent.from_dict({"day": 1}), "缺 type 应返回 null")
	assert_push_error("'type' 必填")


func test_empty_type_rejected() -> void:
	assert_null(GameEvent.from_dict({"type": ""}), "空 type 应返回 null")
	assert_push_error("'type' 必填")


func test_nonstring_type_rejected() -> void:
	assert_null(GameEvent.from_dict({"type": 5}), "非字符串 type 应返回 null")
	assert_push_error("'type' 必填")


func test_day_negative_rejected() -> void:
	assert_null(GameEvent.from_dict({"type": "x", "day": -1}), "负 day 应返回 null")
	assert_push_error("'day' 必须 >=")


func test_day_fractional_rejected() -> void:
	assert_null(GameEvent.from_dict({"type": "x", "day": 1.5}), "小数 day 应返回 null")
	assert_push_error("'day' 必须是整数")


func test_source_system_nonstring_rejected() -> void:
	assert_null(GameEvent.from_dict({"type": "x", "source_system": 3}), "非字符串 source_system 应返回 null")
	assert_push_error("'source_system' 必须是字符串")


func test_payload_nonobject_rejected() -> void:
	assert_null(GameEvent.from_dict({"type": "x", "payload": [1, 2]}), "非对象 payload 应返回 null")
	assert_push_error("'payload' 必须是对象")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	# ADR-0002 #2：core 不依赖场景树。
	assert_true(GameEvent.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	var code_keys: Array = []
	for k in GameEvent.EVENT_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 GameEvent.EVENT_KEYS 逐项一致（含顺序）")

	assert_eq(int(schema["fields"]["day"]["default"]), GameEvent.DAY_DEFAULT, "day default 漂移")
	assert_eq(int(schema["fields"]["day"]["min"]), GameEvent.DAY_MIN, "day min 漂移")
