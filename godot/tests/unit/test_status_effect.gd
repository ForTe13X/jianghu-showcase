extends GutTest
## S4 StatusEffect 归一化 loader 单测。覆盖：
##   1) 归一化：缺字段填默认（stacks=1 / duration=-1永久 / source=""）、whole-number float→int 回收；
##   2) 校验守卫（数据源 → release 也须 push_error，用 assert_push_error 消费，否则 GUT 判 Unexpected Error）：
##      未知键 / status_id 缺失空非串 / stacks<1 / duration 非法（0、<-1、小数、字符串）；
##   3) GOLDEN 形状冻结 + schema/代码 drift 门（键集合/默认/约束单一权威，防 status_effect 段与代码常量漂移）。

const SCHEMA_PATH := "res://data/schemas/character_state.schema.json"


# ---------- 归一化 ----------

func test_minimal_fills_defaults() -> void:
	var e := StatusEffect.from_dict({"status_id": "status.chill"})
	assert_not_null(e)
	assert_eq(e.status_id, "status.chill")
	assert_eq(e.stacks, 1, "stacks 默认 1")
	assert_eq(e.duration, StatusEffect.DURATION_PERMANENT, "duration 默认永久(-1)")
	assert_eq(e.source, "", "source 默认空串")


func test_full_load() -> void:
	var e := StatusEffect.from_dict({
		"status_id": "status.bleed", "stacks": 3, "duration": 5, "source": "skill.blade.split_wind",
	})
	assert_eq(e.stacks, 3)
	assert_eq(e.duration, 5)
	assert_eq(e.source, "skill.blade.split_wind")


func test_whole_number_float_coerced() -> void:
	# JSON 数字均解析为 float；整数值的 float 应回收为 int（这正是消除 S3 round-trip 漂移的关键）。
	var e := StatusEffect.from_dict({"status_id": "status.chill", "stacks": 2.0, "duration": 4.0})
	assert_eq(e.stacks, 2, "整数值 float stacks 应强制为 int")
	assert_eq(e.duration, 4, "整数值 float duration 应强制为 int")


func test_permanent_duration_accepted() -> void:
	var e := StatusEffect.from_dict({"status_id": "status.mark", "duration": -1})
	assert_eq(e.duration, -1)
	assert_true(e.is_permanent(), "duration == -1 应判为永久")


func test_timed_duration_not_permanent() -> void:
	var e := StatusEffect.from_dict({"status_id": "status.mark", "duration": 1})
	assert_false(e.is_permanent(), "duration >= 1 非永久")


func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var e := StatusEffect.from_dict({"status_id": "status.chill", "stacks": 2})
	assert_eq(e.to_dict(), {
		"status_id": "status.chill", "stacks": 2, "duration": -1, "source": "",
	}, "StatusEffect.to_dict 形状/默认漂移")


func test_duplicate_and_equals() -> void:
	var a := StatusEffect.from_dict({"status_id": "status.chill", "stacks": 2, "duration": 3})
	var b := a.duplicate_effect()
	assert_true(a.equals(b), "duplicate 后应相等")
	b.stacks = 9
	assert_false(a.equals(b), "改副本不应影响原件（值相等判定）")


func test_round_trip_stable() -> void:
	var e := StatusEffect.from_dict({"status_id": "status.bleed", "stacks": 2, "duration": 4, "source": "npc.x.y"})
	var e2 := StatusEffect.from_dict(e.to_dict())
	assert_eq(e2.to_dict(), e.to_dict(), "to_dict → from_dict → to_dict 应稳定")


# ---------- 校验守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": "status.chill", "stak": 1}), "未知键应返回 null")
	assert_push_error("未知键", "拼错的键应 push_error（防静默退化为默认）")


func test_missing_status_id_rejected() -> void:
	assert_null(StatusEffect.from_dict({"stacks": 1}), "缺 status_id 应返回 null")
	assert_push_error("'status_id' 必填", "缺 status_id 应 push_error")


func test_empty_status_id_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": ""}), "空 status_id 应返回 null")
	assert_push_error("'status_id' 必填", "空 status_id 应 push_error")


func test_nonstring_status_id_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": 42}), "非字符串 status_id 应返回 null")
	assert_push_error("'status_id' 必填", "非字符串 status_id 应 push_error")


func test_stacks_below_min_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": "status.chill", "stacks": 0}), "stacks 0 应返回 null")
	assert_push_error("'stacks' 必须 >=", "stacks < 1 应 push_error")


func test_stacks_fractional_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": "status.chill", "stacks": 1.5}), "小数 stacks 应返回 null")
	assert_push_error("'stacks' 必须是整数", "小数 stacks 应 push_error")


func test_stacks_string_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": "status.chill", "stacks": "2"}), "字符串 stacks 应返回 null")
	assert_push_error("'stacks' 必须是整数", "字符串 stacks 应 push_error")


func test_duration_zero_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": "status.chill", "duration": 0}), "duration 0 应返回 null")
	assert_push_error("'duration' 必须 >= 1", "duration 0 应 push_error（存活态必 >=1 或永久）")


func test_duration_below_permanent_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": "status.chill", "duration": -2}), "duration < -1 应返回 null")
	assert_push_error("'duration' 必须 >= 1", "duration -2 应 push_error")


func test_duration_fractional_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": "status.chill", "duration": 2.5}), "小数 duration 应返回 null")
	assert_push_error("'duration' 必须是整数", "小数 duration 应 push_error")


func test_source_nonstring_rejected() -> void:
	assert_null(StatusEffect.from_dict({"status_id": "status.chill", "source": 7}), "非字符串 source 应返回 null")
	assert_push_error("'source' 必须是字符串", "非字符串 source 应 push_error")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	# ADR-0002 #2：core 不依赖场景树。静态类型即 RefCounted。
	assert_true(StatusEffect.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	# 单一权威门：character_state.schema.json 的 status_effect 段与 StatusEffect 常量必须一致。
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")
	var sec: Dictionary = schema["status_effect"]

	var code_keys: Array = []
	for k in StatusEffect.STATUS_KEYS:
		code_keys.append(k)
	assert_eq(sec["keys"], code_keys, "schema status_effect.keys 必须与 StatusEffect.STATUS_KEYS 逐项一致（含顺序）")

	assert_eq(int(sec["fields"]["stacks"]["default"]), StatusEffect.STACKS_DEFAULT, "stacks default 漂移")
	assert_eq(int(sec["fields"]["stacks"]["min"]), StatusEffect.STACKS_MIN, "stacks min 漂移")
	assert_eq(int(sec["fields"]["duration"]["default"]), StatusEffect.DURATION_DEFAULT, "duration default 漂移")
	assert_eq(int(sec["duration_permanent"]), StatusEffect.DURATION_PERMANENT, "duration_permanent 漂移")
