extends GutTest
## S5 WorldDelta 归一化 loader + target_path 解析器单测。覆盖：
##   1) 归一化：缺字段填默认、op 枚举、value 标量校验（int/string/bool，whole-number float 回收）；
##   2) target_path 结构：普通段 / 含点 ID 包裹 / 各类畸形（前导·连续·尾随 '.'、未闭合/空/无点包裹、普通段含 '/'）；
##   3) 段↔串 canonical 双射（parse ↔ join_segments）；
##   4) 校验守卫（数据源 → push_error，assert_push_error 消费）；
##   5) GOLDEN 形状冻结 + schema/代码 drift 门（含 keys/ops/分隔符常量）。

const SCHEMA_PATH := "res://data/schemas/world_delta.schema.json"


# ---------- 基础归一化 ----------

func test_minimal_load() -> void:
	var d := WorldDelta.from_dict({"target_path": "a.b", "op": "set", "value": 5})
	assert_not_null(d)
	assert_eq(d.target_path, "a.b")
	assert_eq(d.op, "set")
	assert_eq(d.value, 5)
	assert_eq(d.source_system, "", "source_system 默认空串")
	assert_eq(d.reason, "", "reason 默认空串")


func test_full_load() -> void:
	var d := WorldDelta.from_dict({
		"target_path": "markets./market.qinghe_town/.stock_index.food",
		"op": "add", "value": -5, "source_system": "economy", "reason": "caravan_robbed",
	})
	assert_not_null(d)
	assert_eq(d.value, -5, "JSON -5.0 应回收为 int -5")
	assert_eq(d.source_system, "economy")
	assert_eq(d.reason, "caravan_robbed")


func test_value_whole_number_float_coerced() -> void:
	var d := WorldDelta.from_dict({"target_path": "a", "op": "add", "value": 9500.0})
	assert_eq(d.value, 9500)
	assert_eq(typeof(d.value), TYPE_INT)


func test_value_string_ok() -> void:
	var d := WorldDelta.from_dict({"target_path": "tags", "op": "append", "value": "contraband"})
	assert_not_null(d)
	assert_eq(d.value, "contraband")


func test_value_bool_ok() -> void:
	var d := WorldDelta.from_dict({"target_path": "flags.witnessed", "op": "set", "value": true})
	assert_not_null(d)
	assert_eq(d.value, true)


func test_to_dict_golden_shape() -> void:
	var d := WorldDelta.from_dict({"target_path": "a.b", "op": "mul", "value": 2})
	assert_eq(d.to_dict(), {
		"target_path": "a.b", "op": "mul", "value": 2, "source_system": "", "reason": "",
	}, "WorldDelta.to_dict 形状/顺序/默认漂移")


func test_round_trip_stable() -> void:
	var d := WorldDelta.from_dict({"target_path": "x./id.a/.y", "op": "append", "value": "z", "reason": "r"})
	var d2 := WorldDelta.from_dict(d.to_dict())
	assert_eq(d2.to_dict(), d.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_json_round_trip() -> void:
	var d := WorldDelta.from_json_string('{"target_path":"a.b","op":"add","value":-5}')
	assert_not_null(d)
	assert_eq(d.value, -5, "JSON 整数 value 应回收为 int")


func test_duplicate_and_equals() -> void:
	var a := WorldDelta.from_dict({"target_path": "a", "op": "set", "value": 1})
	var b := a.duplicate_delta()
	assert_true(a.equals(b), "duplicate 后应相等")
	b.value = 2
	assert_false(a.equals(b), "改副本不应影响原件（值相等判定）")


func test_path_segments_helper() -> void:
	var d := WorldDelta.from_dict({"target_path": "markets./market.qinghe_town/.food", "op": "set", "value": 1})
	assert_eq(d.path_segments(), ["markets", "market.qinghe_town", "food"])


# ---------- op 枚举 ----------

func test_all_ops_accepted() -> void:
	for op in WorldDelta.OPS:
		var d := WorldDelta.from_dict({"target_path": "a", "op": op, "value": 1})
		assert_not_null(d, "op '%s' 应被接受" % op)


func test_unknown_op_rejected() -> void:
	assert_null(WorldDelta.from_dict({"target_path": "a", "op": "increment", "value": 1}), "未知 op 应返回 null")
	assert_push_error("'op' 必须是")


func test_nonstring_op_rejected() -> void:
	assert_null(WorldDelta.from_dict({"target_path": "a", "op": 3, "value": 1}), "非字符串 op 应返回 null")
	assert_push_error("'op' 必须是")


# ---------- value 守卫 ----------

func test_value_required() -> void:
	assert_null(WorldDelta.from_dict({"target_path": "a", "op": "set"}), "缺 value 应返回 null")
	assert_push_error("'value' 必填")


func test_value_fractional_rejected() -> void:
	assert_null(WorldDelta.from_dict({"target_path": "a", "op": "add", "value": 1.5}), "小数 value 应返回 null")
	assert_push_error("'value' 必须是 int/string/bool")


func test_value_null_rejected() -> void:
	assert_null(WorldDelta.from_dict({"target_path": "a", "op": "set", "value": null}), "null value 应返回 null")
	assert_push_error("'value' 必须是 int/string/bool")


func test_value_array_rejected() -> void:
	assert_null(WorldDelta.from_dict({"target_path": "a", "op": "set", "value": [1]}), "数组 value 应返回 null")
	assert_push_error("'value' 必须是 int/string/bool")


func test_value_object_rejected() -> void:
	assert_null(WorldDelta.from_dict({"target_path": "a", "op": "set", "value": {"k": 1}}), "对象 value 应返回 null")
	assert_push_error("'value' 必须是 int/string/bool")


# ---------- top-level 守卫 ----------

func test_missing_target_path_rejected() -> void:
	assert_null(WorldDelta.from_dict({"op": "set", "value": 1}), "缺 target_path 应返回 null")
	assert_push_error("'target_path' 必填")


func test_empty_target_path_rejected() -> void:
	assert_null(WorldDelta.from_dict({"target_path": "", "op": "set", "value": 1}), "空 target_path 应返回 null")
	assert_push_error("'target_path' 必填")


func test_unknown_key_rejected() -> void:
	assert_null(WorldDelta.from_dict({"target_path": "a", "op": "set", "value": 1, "reasn": "x"}), "未知键应返回 null")
	assert_push_error("未知键")


func test_is_refcounted_not_node() -> void:
	assert_true(WorldDelta.new() is RefCounted)


# ---------- target_path 解析器：合法 ----------

func test_parse_plain_path() -> void:
	assert_eq(WorldDelta.parse_target_path("markets.stock_index.food"), ["markets", "stock_index", "food"])


func test_parse_wrapped_id() -> void:
	assert_eq(
		WorldDelta.parse_target_path("markets./market.qinghe_town/.stock_index.food"),
		["markets", "market.qinghe_town", "stock_index", "food"])


func test_parse_single_field() -> void:
	assert_eq(WorldDelta.parse_target_path("food"), ["food"])


func test_parse_single_wrapped_id() -> void:
	assert_eq(WorldDelta.parse_target_path("/npc.qinghe.lin_wan/"), ["npc.qinghe.lin_wan"])


func test_parse_dotless_instance_id_is_plain() -> void:
	# 运行时实例 ID 形如 crime#000123 无 '.'，故按普通段处理（含点⇔包裹的双射规则）。
	assert_eq(WorldDelta.parse_target_path("crimes.crime#000123.status"), ["crimes", "crime#000123", "status"])


# ---------- target_path 解析器：畸形 ----------

func test_parse_leading_dot_rejected() -> void:
	assert_null(WorldDelta.parse_target_path(".a"))
	assert_push_error("空路径段")


func test_parse_trailing_dot_rejected() -> void:
	assert_null(WorldDelta.parse_target_path("a."))
	assert_push_error("不得以")


func test_parse_double_dot_rejected() -> void:
	assert_null(WorldDelta.parse_target_path("a..b"))
	assert_push_error("空路径段")


func test_parse_unclosed_wrap_rejected() -> void:
	assert_null(WorldDelta.parse_target_path("a./b.c"))
	assert_push_error("包裹未闭合")


func test_parse_empty_wrap_rejected() -> void:
	assert_null(WorldDelta.parse_target_path("a.//.b"))
	assert_push_error("空 ID 包裹")


func test_parse_dotless_wrap_rejected() -> void:
	# 无点 token 不应包裹（否则 food 与 /food/ 两写歧义）。
	assert_null(WorldDelta.parse_target_path("/food/"))
	assert_push_error("不应包裹")


func test_parse_plain_with_slash_rejected() -> void:
	assert_null(WorldDelta.parse_target_path("foo/bar"))
	assert_push_error("含 '/'")


func test_parse_missing_separator_after_wrap_rejected() -> void:
	assert_null(WorldDelta.parse_target_path("/a.b/c"))
	assert_push_error("须以 '.' 分隔")


# ---------- join_segments：canonical 双射 ----------

func test_join_segments_roundtrip() -> void:
	var keys := ["markets", "market.qinghe_town", "stock_index", "food"]
	var path := WorldDelta.join_segments(keys)
	assert_eq(path, "markets./market.qinghe_town/.stock_index.food", "含点 key 自动包裹")
	assert_eq(WorldDelta.parse_target_path(path), keys, "join → parse 应还原 keys（双射）")


func test_join_plain_only() -> void:
	assert_eq(WorldDelta.join_segments(["a", "b", "c"]), "a.b.c")


func test_join_rejects_empty_key() -> void:
	assert_eq(WorldDelta.join_segments(["a", ""]), "", "空 key 应返回空串（失败标记）")
	assert_push_error("非空字符串")


func test_join_rejects_slash_key() -> void:
	assert_eq(WorldDelta.join_segments(["a/b"]), "", "含 '/' 的 key 应返回空串")
	assert_push_error("不得含")


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	var code_keys: Array = []
	for k in WorldDelta.DELTA_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 WorldDelta.DELTA_KEYS 逐项一致（含顺序）")

	var code_ops: Array = []
	for o in WorldDelta.OPS:
		code_ops.append(o)
	assert_eq(schema["ops"], code_ops, "schema ops 必须与 WorldDelta.OPS 逐项一致（含顺序）")

	assert_eq(schema["target_path_spec"]["separator"], WorldDelta.SEP, "separator 常量漂移")
	assert_eq(schema["target_path_spec"]["wrap"], WorldDelta.WRAP, "wrap 常量漂移")
