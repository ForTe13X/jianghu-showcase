extends GutTest
## S6 Reducer 骨架单测。覆盖 WorldDelta op 应用 + target_path 导航 + fail-loud 原子性：
##   1) 五 op 语义：set（建/覆写标量、拒覆写容器）/ add / mul（整数）/ append / remove（数组按值）；
##   2) target_path 导航：单段 / 多段 / 含点 ID 包裹段 / 中间段缺失或非 dict；
##   3) op×目标/value 类型相容：add/mul 须整数目标+整数 value；append/remove 须数组目标；
##   4) 原子性：deep-copy（原件不被动、嵌套不共享别名）、批中任一失败整批返回 null 且原件不变；
##   5) 顺序：多 delta 按序施加。

# 便捷构造：一条 WorldDelta（value 缺省用占位，供 remove/append 显式传）。
func _delta(path: String, op: String, value: Variant) -> WorldDelta:
	var d := WorldDelta.from_dict({"target_path": path, "op": op, "value": value})
	assert_not_null(d, "测试前置：WorldDelta 应构造成功（%s %s）" % [path, op])
	return d


# ---------- set ----------

func test_set_creates_scalar_leaf() -> void:
	var out: Variant = Reducer.apply({"m": {}}, [_delta("m.food", "set", 5)])
	assert_not_null(out)
	assert_eq(out["m"]["food"], 5, "set 应在已存在父容器下新建标量叶子")


func test_set_overwrites_scalar() -> void:
	var out: Variant = Reducer.apply({"m": {"food": 5}}, [_delta("m.food", "set", 9)])
	assert_eq(out["m"]["food"], 9)


func test_set_root_level_field() -> void:
	var out: Variant = Reducer.apply({"gold": 5}, [_delta("gold", "set", 42)])
	assert_eq(out["gold"], 42, "单段路径应作用于根字段")


func test_set_string_and_bool() -> void:
	var out: Variant = Reducer.apply({"c": {"name": ""}}, [
		_delta("c.name", "set", "lin_wan"),
		_delta("c.alive", "set", true),
	])
	assert_eq(out["c"]["name"], "lin_wan")
	assert_eq(out["c"]["alive"], true)


func test_set_rejects_container_overwrite() -> void:
	assert_null(Reducer.apply({"m": {"food": {"x": 1}}}, [_delta("m.food", "set", 5)]), "拒绝用标量覆写 dict 字段")
	assert_push_error("拒绝用标量覆写容器")
	assert_null(Reducer.apply({"m": {"tags": [1]}}, [_delta("m.tags", "set", 5)]), "拒绝用标量覆写 array 字段")
	assert_push_error("拒绝用标量覆写容器")


# ---------- add / mul ----------

func test_add() -> void:
	var out: Variant = Reducer.apply({"m": {"food": 5}}, [_delta("m.food", "add", 3)])
	assert_eq(out["m"]["food"], 8)


func test_add_negative() -> void:
	var out: Variant = Reducer.apply({"m": {"food": 5}}, [_delta("m.food", "add", -2)])
	assert_eq(out["m"]["food"], 3, "add 负数即减")


func test_mul() -> void:
	var out: Variant = Reducer.apply({"m": {"food": 5}}, [_delta("m.food", "mul", 2)])
	assert_eq(out["m"]["food"], 10)


func test_add_requires_int_target() -> void:
	assert_null(Reducer.apply({"m": {"food": "x"}}, [_delta("m.food", "add", 3)]), "add 非整数目标应失败")
	assert_push_error("只作用整数字段")


func test_add_requires_int_value() -> void:
	# WorldDelta 允许 string/bool value，但 add 语义要求整数——reducer 层拒。
	assert_null(Reducer.apply({"m": {"food": 5}}, [_delta("m.food", "add", "3")]), "add 字符串 value 应失败")
	assert_push_error("value 须为整数")
	assert_null(Reducer.apply({"m": {"food": 5}}, [_delta("m.food", "add", true)]), "add bool value 应失败（bool 非 int）")
	assert_push_error("value 须为整数")


func test_add_missing_target() -> void:
	assert_null(Reducer.apply({"m": {}}, [_delta("m.food", "add", 3)]), "add 目标不存在应失败")
	assert_push_error("不存在")


# ---------- append / remove ----------

func test_append() -> void:
	var out: Variant = Reducer.apply({"c": {"tags": []}}, [_delta("c.tags", "append", "contraband")])
	assert_eq(out["c"]["tags"], ["contraband"])


func test_append_requires_array() -> void:
	assert_null(Reducer.apply({"c": {"tags": 5}}, [_delta("c.tags", "append", "x")]), "append 非数组目标应失败")
	assert_push_error("只作用数组字段")


func test_remove() -> void:
	var out: Variant = Reducer.apply({"c": {"tags": ["a", "b", "c"]}}, [_delta("c.tags", "remove", "b")])
	assert_eq(out["c"]["tags"], ["a", "c"], "remove 应删首个等值元素")


func test_remove_value_not_found() -> void:
	assert_null(Reducer.apply({"c": {"tags": ["a"]}}, [_delta("c.tags", "remove", "z")]), "remove 值不存在应失败")
	assert_push_error("未在数组")


func test_remove_requires_array() -> void:
	assert_null(Reducer.apply({"c": {"tags": "a"}}, [_delta("c.tags", "remove", "a")]), "remove 非数组目标应失败")
	assert_push_error("只作用数组字段")


# ---------- target_path 导航 ----------

func test_wrapped_id_navigation() -> void:
	# 含点 ID 段（/market.qinghe_town/）应正确解析为单个 key 导航。
	var state := {"markets": {"market.qinghe_town": {"stock_index": {"food": 100}}}}
	var out: Variant = Reducer.apply(state, [
		_delta("markets./market.qinghe_town/.stock_index.food", "add", -5),
	])
	assert_not_null(out)
	assert_eq(out["markets"]["market.qinghe_town"]["stock_index"]["food"], 95)


func test_missing_intermediate_segment() -> void:
	assert_null(Reducer.apply({"m": {}}, [_delta("m.sub.leaf", "set", 1)]), "中间段缺失应失败")
	assert_push_error("不存在")


func test_intermediate_not_dict() -> void:
	assert_null(Reducer.apply({"m": {"x": 5}}, [_delta("m.x.y", "set", 1)]), "中间段非 dict 应失败")
	assert_push_error("非对象")


# ---------- 原子性 / deep-copy ----------

func test_original_state_untouched() -> void:
	var original := {"m": {"food": 5, "tags": ["a"]}}
	var out: Variant = Reducer.apply(original, [_delta("m.food", "add", 100)])
	assert_eq(out["m"]["food"], 105, "新 state 应含改动")
	assert_eq(original["m"]["food"], 5, "原 state 标量不应被动")
	# 嵌套数组也应是独立副本（deep-copy）：改返回值不回写原件。
	(out["m"]["tags"] as Array).append("b")
	assert_eq(original["m"]["tags"], ["a"], "原 state 嵌套数组不应与返回值共享别名")


func test_batch_atomic_on_failure() -> void:
	var original := {"m": {"food": 5}}
	# 第一条成功、第二条失败（目标不存在）→ 整批返回 null，原件不变。
	var out: Variant = Reducer.apply(original, [
		_delta("m.food", "add", 3),
		_delta("m.nope", "add", 1),
	])
	assert_null(out, "批中任一失败应整批返回 null")
	assert_eq(original["m"]["food"], 5, "失败批不应留下部分改动到原件")
	assert_push_error("不存在")


func test_deltas_applied_in_order() -> void:
	# add 后 mul：(5+5)*2 = 20；顺序敏感。
	var out: Variant = Reducer.apply({"v": 5}, [_delta("v", "add", 5), _delta("v", "mul", 2)])
	assert_eq(out["v"], 20, "多 delta 应按序施加")


func test_empty_deltas_returns_copy() -> void:
	var original := {"a": 1}
	var out: Variant = Reducer.apply(original, [])
	assert_eq(out, original, "空 deltas 应返回等值 state")
	out["a"] = 2
	assert_eq(original["a"], 1, "返回值应是独立副本，非原件引用")


func test_non_worlddelta_element_rejected() -> void:
	assert_null(Reducer.apply({"a": 1}, [123]), "非 WorldDelta 元素应失败")
	assert_push_error("必须是 WorldDelta")


# ---------- dictionary inserts ----------

func test_dictionary_insert_and_deep_copy() -> void:
	var original := {"records": {"pending": {}}}
	var record := {"hp": 7, "meta": {"tags": ["guard"]}}
	var out: Variant = Reducer.apply_with_dictionary_inserts(original, [], [
		{"target_path": "records", "key": "pending", "value": record},
	])
	assert_not_null(out)
	assert_eq(out["records"]["pending"], record, "应填充显式的空记录槽")
	assert_eq(original["records"]["pending"], {}, "原 state 不应被插入操作修改")
	(out["records"]["pending"]["meta"]["tags"] as Array).append("changed")
	assert_eq(record["meta"]["tags"], ["guard"], "插入值应深拷贝，不与调用方共享嵌套容器")


func test_dictionary_insert_composes_with_scalar_delta() -> void:
	var out: Variant = Reducer.apply_with_dictionary_inserts(
		{"coins": 5, "records": {}},
		[_delta("coins", "add", 2)],
		[{"target_path": "records", "key": "new", "value": {"hp": 9}}],
	)
	assert_not_null(out)
	assert_eq(out["coins"], 7, "标量 delta 应先应用")
	assert_eq(out["records"]["new"], {"hp": 9}, "字典记录应与 scalar delta 原子组合")


func test_dictionary_insert_rejects_populated_record_atomically() -> void:
	var original := {"coins": 5, "records": {"occupied": {"hp": 1}}}
	var out: Variant = Reducer.apply_with_dictionary_inserts(
		original,
		[_delta("coins", "add", 2)],
		[{"target_path": "records", "key": "occupied", "value": {"hp": 9}}],
	)
	assert_null(out, "不得覆写已填充记录")
	assert_eq(original["coins"], 5, "插入失败时原 state 不变")
	assert_eq(original["records"]["occupied"], {"hp": 1})
	assert_push_error("already exists")


func test_dictionary_insert_rejects_malformed_entry() -> void:
	assert_null(Reducer.apply_with_dictionary_inserts({}, [], [
		{"target_path": "", "key": "bad", "value": 3},
	]), "记录值必须是 Dictionary")
	assert_push_error("malformed dictionary insert")


func test_dictionary_insert_rejects_missing_parent_atomically() -> void:
	var original := {"coins": 5}
	var out: Variant = Reducer.apply_with_dictionary_inserts(
		original,
		[_delta("coins", "add", 2)],
		[{"target_path": "missing", "key": "new", "value": {"hp": 9}}],
	)
	assert_null(out, "插入目标父路径必须存在")
	assert_eq(original["coins"], 5, "缺少父路径时原 state 不变")
	assert_push_error("parent path 'missing' is missing")


# ---------- dictionary transitions for one-image settlement ----------

func test_dictionary_transitions_clear_pending_insert_receipt_with_scalar_cost() -> void:
	var pending := {"battle_id": "rt.battle.000001", "checkpoint": {"tick": 42}}
	var receipt := {"outcome_hash": "accepted", "detail": {"hp": 7}}
	var original := {"player": {"hp": 10}, "active_battle": pending.duplicate(true),
		"settlement_receipts": {}}
	var next: Variant = Reducer.apply_with_dictionary_transitions(original,
		[_delta("player.hp", "set", 7)], [
			{"target_path": "", "key": "active_battle", "expected": pending, "value": {}},
			{"target_path": "settlement_receipts", "key": "rt.battle.000001",
				"expected": null, "value": receipt},
		])
	assert_not_null(next)
	assert_eq(next["player"]["hp"], 7)
	assert_eq(next["active_battle"], {})
	assert_eq(next["settlement_receipts"]["rt.battle.000001"], receipt)
	assert_eq(original["player"]["hp"], 10, "the source world stays unchanged")
	assert_eq(original["active_battle"], pending, "the source pending record stays unchanged")
	assert_true(original["settlement_receipts"].is_empty(), "the source ledger stays unchanged")
	(next["settlement_receipts"]["rt.battle.000001"]["detail"] as Dictionary)["hp"] = 1
	assert_eq(receipt["detail"]["hp"], 7, "receipt values are deeply copied")


func test_dictionary_transitions_reject_stale_pending_atomically() -> void:
	var original := {"player": {"hp": 10}, "active_battle": {"checkpoint": 43},
		"settlement_receipts": {}}
	var next: Variant = Reducer.apply_with_dictionary_transitions(original,
		[_delta("player.hp", "set", 7)], [
			{"target_path": "", "key": "active_battle", "expected": {"checkpoint": 42},
				"value": {}},
			{"target_path": "settlement_receipts", "key": "battle", "expected": null,
				"value": {"outcome_hash": "accepted"}},
		])
	assert_null(next)
	assert_eq(original["player"]["hp"], 10)
	assert_eq(original["active_battle"], {"checkpoint": 43})
	assert_true(original["settlement_receipts"].is_empty())
	assert_push_error("dictionary slot 'active_battle' changed")


func test_dictionary_transitions_reject_existing_receipt_after_clear_atomically() -> void:
	var original := {"player": {"hp": 10}, "active_battle": {"checkpoint": 42},
		"settlement_receipts": {"battle": {"outcome_hash": "first"}}}
	var next: Variant = Reducer.apply_with_dictionary_transitions(original,
		[_delta("player.hp", "set", 7)], [
			{"target_path": "", "key": "active_battle", "expected": {"checkpoint": 42},
				"value": {}},
			{"target_path": "settlement_receipts", "key": "battle", "expected": null,
				"value": {"outcome_hash": "second"}},
		])
	assert_null(next)
	assert_eq(original["player"]["hp"], 10)
	assert_eq(original["active_battle"], {"checkpoint": 42})
	assert_eq(original["settlement_receipts"]["battle"], {"outcome_hash": "first"})
	assert_push_error("expected absent dictionary slot 'battle'")


func test_dictionary_transitions_reject_duplicate_slot_and_bad_record() -> void:
	var original := {"records": {"battle": {"tick": 1}}}
	var duplicate: Variant = Reducer.apply_with_dictionary_transitions(original, [], [
		{"target_path": "records", "key": "battle", "expected": {"tick": 1},
			"value": {"tick": 2}},
		{"target_path": "records", "key": "battle", "expected": {"tick": 2},
			"value": {"tick": 3}},
	])
	assert_null(duplicate)
	assert_eq(original["records"]["battle"], {"tick": 1})
	assert_push_error("duplicate dictionary slot")
	var malformed: Variant = Reducer.apply_with_dictionary_transitions(original, [], [
		{"target_path": "records", "key": "battle", "expected": {"tick": 1},
			"value": {"tick": 1.5}},
	])
	assert_null(malformed)
	assert_push_error("非整数")
	assert_push_error("replacement record is not canonical")
	assert_eq(original["records"]["battle"], {"tick": 1})


func test_is_refcounted_not_node() -> void:
	assert_true(Reducer.new() is RefCounted)
