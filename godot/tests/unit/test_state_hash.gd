extends GutTest
## S6 StateHash canonical 指纹单测。覆盖 SPEC 机制验收「等价 state → 同 hash；JSON round-trip 后 hash 不变」：
##   1) 等价性：dict 键插入顺序无关 / int==whole-float / 嵌套同理 / JSON round-trip 稳定；
##   2) 区分性：值不同 / 数组顺序不同 / 结构不同 → 不同 hash（无平凡碰撞）；
##   3) 整数纪律边界：小数 float / 非字符串键 → fail-loud 返回 ""（assert_push_error 消费）；
##   4) 编码形状：null/bool/int/string/array/dict 各专属编码互不混淆；
##   5) GOLDEN 冻结（gotcha #5：frozen 层须钉字面量，自比较测试挡不住整体派生漂移）——canonical 串 + sha256 双钉；
##   6) 与 core 数据类型集成：CharacterState.to_dict() 经等价构造/JSON round-trip 同 hash。

# 与 state_hash.gd 文法手算一致的 golden（键排序后 a_str/b_num/c_arr/d_flag）。
const GOLDEN_STATE := {"d_flag": true, "b_num": 2, "a_str": "hi", "c_arr": [1, 2]}
const GOLDEN_CANON := "d4{s5:a_str;s2:hi;s5:b_num;i2;s5:c_arr;a2[i1;i2;]s6:d_flag;T;}"
# GOLDEN_CANON 是纯 ASCII，其 UTF-8 字节 SHA-256 == Godot String.sha256_text()（外部 sha256sum 校验过）。
const GOLDEN_HASH := "bd992f05a9f68ba8ce98bd55759877fd61526ef4e66acd7b0289de04ac2f7ba2"


# ---------- 等价性：等价 state → 同 hash ----------

func test_key_order_irrelevant() -> void:
	var a := {"hp": 10, "mp": 5, "name": "lin"}
	var b := {"name": "lin", "mp": 5, "hp": 10}
	assert_eq(StateHash.of(a), StateHash.of(b), "dict 键插入顺序不应影响 hash")


func test_int_equals_whole_float() -> void:
	# JSON 把整数也解析为 float（gotcha #6）——canonical 化须把 10.0 回收为 10。
	assert_eq(StateHash.of({"hp": 10}), StateHash.of({"hp": 10.0}), "int 10 与 whole-float 10.0 应同 hash")


func test_nested_key_order_irrelevant() -> void:
	var a := {"outer": {"x": 1, "y": 2}, "z": 3}
	var b := {"z": 3, "outer": {"y": 2, "x": 1}}
	assert_eq(StateHash.of(a), StateHash.of(b), "嵌套 dict 键顺序不应影响 hash")


func test_json_round_trip_stable() -> void:
	var state := {"day": 3, "gold": 100, "flag": true, "who": "npc.a", "items": [1, 2, 3]}
	var json_text := JSON.stringify(state)
	var reparsed: Variant = JSON.parse_string(json_text)  # 整数全变 float
	assert_eq(StateHash.of(state), StateHash.of(reparsed), "JSON round-trip（int→float）后 hash 应不变")


# ---------- 区分性：不同 state → 不同 hash ----------

func test_different_value_differs() -> void:
	assert_ne(StateHash.of({"hp": 10}), StateHash.of({"hp": 11}), "值不同应不同 hash")


func test_array_order_matters() -> void:
	# 数组是有序列表，顺序有语义，不排序。
	assert_ne(StateHash.of({"a": [1, 2]}), StateHash.of({"a": [2, 1]}), "数组顺序不同应不同 hash")


func test_no_scalar_concat_collision() -> void:
	# 长度前缀/终止符防止 [1,2] 与 [12]、"ab" 与 "a"+"b" 之类平凡碰撞。
	assert_ne(StateHash.of([1, 2]), StateHash.of([12]), "[1,2] 与 [12] 不应碰撞")
	assert_ne(StateHash.of({"a": "b"}), StateHash.of({"ab": ""}), "键值拼接不应碰撞")


func test_structure_vs_flat_differs() -> void:
	assert_ne(StateHash.of({"a": {"b": 1}}), StateHash.of({"a": 1, "b": 1}), "嵌套与扁平结构应不同 hash")


func test_bool_int_string_distinct() -> void:
	# true / 1 / "1" 三者编码互不混淆（T; vs i1; vs s1:1;）。
	assert_ne(StateHash.of({"x": true}), StateHash.of({"x": 1}), "bool true 与 int 1 应不同")
	assert_ne(StateHash.of({"x": 1}), StateHash.of({"x": "1"}), "int 1 与 string \"1\" 应不同")
	assert_ne(StateHash.of({"x": null}), StateHash.of({"x": 0}), "null 与 int 0 应不同")


# ---------- 整数纪律边界：fail-loud ----------

func test_fractional_float_fails() -> void:
	assert_eq(StateHash.of({"x": 1.5}), "", "小数 float 应 canonical 失败返回 \"\"")
	assert_push_error("非整数")


func test_fractional_float_nested_fails() -> void:
	assert_eq(StateHash.of({"a": {"b": [1, 2.5]}}), "", "嵌套小数 float 应失败返回 \"\"")
	assert_push_error("非整数")


func test_nonstring_key_fails() -> void:
	assert_eq(StateHash.of({1: "a"}), "", "非字符串 dict 键应失败返回 \"\"")
	assert_push_error("键必须是 String")


func test_inf_nan_fail() -> void:
	assert_eq(StateHash.of({"x": INF}), "", "inf 应失败")
	assert_push_error("非整数")
	assert_eq(StateHash.of({"x": NAN}), "", "nan 应失败")
	assert_push_error("非整数")


# ---------- canonical_string 直读 ----------

func test_canonical_string_shape() -> void:
	assert_eq(StateHash.canonical_string(5), "i5;")
	assert_eq(StateHash.canonical_string("hi"), "s2:hi;")
	assert_eq(StateHash.canonical_string(true), "T;")
	assert_eq(StateHash.canonical_string(false), "F;")
	assert_eq(StateHash.canonical_string(null), "N;")
	assert_eq(StateHash.canonical_string([]), "a0[]")
	assert_eq(StateHash.canonical_string({}), "d0{}")
	assert_eq(StateHash.canonical_string(10.0), "i10;", "whole-float 应编码为整数形")


# ---------- GOLDEN 冻结（frozen 层，钉字面量）----------

func test_golden_canonical_string() -> void:
	assert_eq(StateHash.canonical_string(GOLDEN_STATE), GOLDEN_CANON, "canonical 编码派生漂移（frozen 层）")


func test_golden_hash() -> void:
	assert_eq(StateHash.of(GOLDEN_STATE), GOLDEN_HASH, "state_hash 派生漂移（frozen 层）")
	# 一致性：of == canonical_string 的 sha256（防两路各自漂移）。
	assert_eq(StateHash.of(GOLDEN_STATE), StateHash.canonical_string(GOLDEN_STATE).sha256_text())


func test_hash_is_hex64() -> void:
	var h := StateHash.of({"hp": 1})
	assert_eq(h.length(), 64, "SHA-256 十六进制应 64 字符")
	assert_true(h.is_valid_hex_number(false), "应为十六进制串")


func test_golden_json_round_trip_same_hash() -> void:
	var reparsed: Variant = JSON.parse_string(JSON.stringify(GOLDEN_STATE))
	assert_eq(StateHash.of(reparsed), GOLDEN_HASH, "GOLDEN_STATE 经 JSON round-trip 应仍得 GOLDEN_HASH")


# ---------- 与 core 数据类型集成 ----------

func test_character_state_equivalent_hash() -> void:
	# 同一角色两种构造（stats 键顺序不同）→ to_dict 后应同 hash。
	var a := CharacterState.from_dict({"id": "npc.a", "stats": {"hp": 30, "attack": 5}})
	var b := CharacterState.from_dict({"id": "npc.a", "stats": {"attack": 5, "hp": 30}})
	assert_not_null(a)
	assert_not_null(b)
	assert_eq(StateHash.of(a.to_dict()), StateHash.of(b.to_dict()), "等价 CharacterState 应同 hash")


func test_character_state_json_round_trip_hash() -> void:
	# statuses 含数值（stacks/duration），经 StatusEffect 类型化后 round-trip 稳定——hash 不应因 JSON int→float 分裂。
	var c := CharacterState.from_dict({
		"id": "npc.a", "stats": {"hp": 30},
		"statuses": [{"status_id": "status.poison", "stacks": 2, "duration": 3}],
	})
	assert_not_null(c)
	var direct := StateHash.of(c.to_dict())
	var round_tripped := StateHash.of(JSON.parse_string(JSON.stringify(c.to_dict())))
	assert_eq(direct, round_tripped, "CharacterState hash 应经 JSON round-trip 稳定（含数值 statuses）")


func test_is_refcounted_not_node() -> void:
	assert_true(StateHash.new() is RefCounted)
