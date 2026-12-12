extends GutTest
## ReplayHarness producer 只读边界：任何可观察的净结构、精确类型、键序、typed 或 readonly metadata 变化
## 都应在 Reducer 前 fail-loud，同时不污染调用方 initial_state；合规 producer 仍可 deep read 且确定性 replay。

const SEED := 20260814


static func _wd(path: String, op: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value})


func test_nested_dictionary_mutation_fails_and_preserves_caller_initial() -> void:
	var initial := {"actor": {"stats": {"hp": 12}}, "log": []}
	var before := initial.duplicate(true)
	var mutate := func(_rng: RngService, state: Dictionary) -> Array:
		var stats: Dictionary = state["actor"]["stats"]
		stats["hp"] = 0
		return []

	assert_null(ReplayHarness.run(SEED, initial, [mutate]))
	assert_push_error("第 0 步 producer 修改了只读 state")
	assert_eq(initial, before, "harness 内部的 nested mutation 不得泄漏到调用方 initial_state")


func test_nested_array_mutation_with_valid_delta_fails_before_reducer() -> void:
	var initial := {"actor": {"tags": ["ready"]}, "score": 10}
	var before := initial.duplicate(true)
	var mutate_and_return_delta := func(_rng: RngService, state: Dictionary) -> Array:
		var tags: Array = state["actor"]["tags"]
		tags.erase("ready")
		# 该 delta 对入口态合法；若 harness 错把检查放在 Reducer 后，remove 会额外 fail-loud。
		return [_wd("actor.tags", "remove", "ready")]

	assert_null(ReplayHarness.run(SEED, initial, [mutate_and_return_delta]))
	assert_push_error("第 0 步 producer 修改了只读 state")
	assert_eq(initial, before, "合法 delta 不得让 producer 的直接数组修改绕过只读门")


func test_mutation_precedes_invalid_delta_validation() -> void:
	var initial := {"nested": {"value": 1}, "score": 10}
	var before := initial.duplicate(true)
	var mutate_then_invalid_delta := func(_rng: RngService, state: Dictionary) -> Array:
		var nested: Dictionary = state["nested"]
		nested["value"] = 99
		# Array 返回类型本身合法，但元素不是 WorldDelta；purity 必须先于 Reducer 校验获胜。
		return [{"target_path": "score", "op": "not_a_world_delta", "value": 1}]

	assert_null(ReplayHarness.run(SEED, initial, [mutate_then_invalid_delta]))
	assert_push_error("第 0 步 producer 修改了只读 state")
	assert_eq(initial, before, "非法 delta 与 mutation 都不得污染调用方 initial_state")


func test_later_step_mutation_names_index_and_discards_whole_run() -> void:
	var steps: Array = [
		func(_rng: RngService, _state: Dictionary) -> Array:
			return [_wd("counter", "add", 1)],
		func(_rng: RngService, state: Dictionary) -> Array:
			var nested: Dictionary = state["nested"]
			nested["value"] = 99
			return [],
	]

	var result: Variant = ReplayHarness.run(SEED, {"counter": 0, "nested": {"value": 1}}, steps)
	assert_null(result, "后续步 mutation 应放弃包含已成功前缀的整段 replay")
	assert_push_error("第 1 步 producer 修改了只读 state")


func test_noncanonical_mutation_reports_producer_boundary() -> void:
	var initial := {"nested": {"value": 1}}
	var make_noncanonical := func(_rng: RngService, state: Dictionary) -> Array:
		var nested: Dictionary = state["nested"]
		nested["value"] = 1.5
		return []

	assert_null(ReplayHarness.run(SEED, initial, [make_noncanonical]))
	assert_push_error("第 0 步 producer 修改了只读 state")
	assert_eq(initial, {"nested": {"value": 1}}, "非 canonical mutation 也不得污染调用方")


func test_hash_equivalent_runtime_type_mutation_still_fails_closed() -> void:
	var initial := {"nested": {"value": 1}}
	var hash_equivalent := {"nested": {"value": 1.0}}
	var before := initial.duplicate(true)
	assert_eq(StateHash.of(initial), StateHash.of(hash_equivalent),
		"fixture 必须证明 whole-float 与 int 落在同一 StateHash 等价类")
	var change_runtime_type := func(_rng: RngService, state: Dictionary) -> Array:
		var nested: Dictionary = state["nested"]
		nested["value"] = 1.0
		return []

	var result: Variant = ReplayHarness.run(SEED, initial, [change_runtime_type])
	assert_null(result, "同 hash 的运行时类型改写也不得产出 final_state")
	assert_push_error("第 0 步 producer 修改了只读 state")
	assert_eq(initial, before, "同 hash mutation 不得泄漏到调用方 initial_state")


func test_dictionary_key_order_mutation_fails_despite_same_state_hash() -> void:
	var initial := {"ordered": {"a": 1, "b": 2}}
	var hash_equivalent := {"ordered": {"b": 2, "a": 1}}
	var before := initial.duplicate(true)
	assert_eq(StateHash.of(initial), StateHash.of(hash_equivalent),
		"fixture 必须证明 StateHash 刻意忽略 Dictionary insertion order")
	var reorder_keys := func(_rng: RngService, state: Dictionary) -> Array:
		var ordered: Dictionary = state["ordered"]
		var value: Variant = ordered["a"]
		ordered.erase("a")
		ordered["a"] = value
		return []

	assert_null(ReplayHarness.run(SEED, initial, [reorder_keys]))
	assert_push_error("第 0 步 producer 修改了只读 state")
	assert_eq(initial, before, "key-order mutation 不得泄漏到调用方 initial_state")
	assert_eq((initial["ordered"] as Dictionary).keys(), ["a", "b"], "调用方 insertion order 必须保持原样")


func test_typed_array_metadata_mutation_fails_despite_same_state_hash() -> void:
	var initial := {"items": [1]}
	var typed_items: Array[int] = [1]
	var hash_equivalent := {"items": typed_items}
	var before := initial.duplicate(true)
	assert_eq(StateHash.of(initial), StateHash.of(hash_equivalent),
		"fixture 必须证明 StateHash 不编码 Array typed metadata")
	var replace_with_typed_array := func(_rng: RngService, state: Dictionary) -> Array:
		var replacement: Array[int] = [1]
		state["items"] = replacement
		return []

	assert_null(ReplayHarness.run(SEED, initial, [replace_with_typed_array]))
	assert_push_error("第 0 步 producer 修改了只读 state")
	assert_eq(initial, before, "typed metadata mutation 不得泄漏到调用方 initial_state")


func test_readonly_array_metadata_mutation_fails_closed() -> void:
	var initial := {"items": [1]}
	var before := initial.duplicate(true)
	var freeze_array := func(_rng: RngService, state: Dictionary) -> Array:
		var items: Array = state["items"]
		items.make_read_only()
		return []

	assert_null(ReplayHarness.run(SEED, initial, [freeze_array]))
	assert_push_error("第 0 步 producer 修改了只读 state")
	assert_eq(initial, before, "readonly metadata mutation 不得泄漏到调用方 initial_state")
	assert_false((initial["items"] as Array).is_read_only(), "调用方数组仍须保持可写 metadata")


func test_self_cycle_injection_fails_without_recursive_escape() -> void:
	var initial := {"nested": {"child": {"value": 1}}}
	var before := initial.duplicate(true)
	var inject_cycle := func(_rng: RngService, state: Dictionary) -> Array:
		var nested: Dictionary = state["nested"]
		nested["child"] = nested
		return []

	assert_null(ReplayHarness.run(SEED, initial, [inject_cycle]),
		"right-side self-cycle 应沿有限入口快照形状快速判 mismatch")
	assert_push_error("第 0 步 producer 修改了只读 state")
	assert_eq(initial, before, "self-cycle injection 不得泄漏到调用方 initial_state")


func test_deep_readonly_access_with_valid_delta_succeeds() -> void:
	var initial := {
		"actors": [{"profile": {"stats": {"hp": 12}, "tags": ["ready"]}}],
		"total": 3,
	}
	var before := initial.duplicate(true)
	var read_only := func(_rng: RngService, state: Dictionary) -> Array:
		var actors: Array = state["actors"]
		var profile: Dictionary = (actors[0] as Dictionary)["profile"]
		var stats: Dictionary = profile["stats"]
		var tags: Array = profile["tags"]
		var contribution: int = stats["hp"] + tags.size()
		return [_wd("total", "add", contribution)]

	var result: Variant = ReplayHarness.run(SEED, initial, [read_only])
	assert_not_null(result)
	assert_eq(result["final_state"]["total"], 16)
	assert_eq(result["final_state"]["actors"], initial["actors"], "deep read 不应改动被观察子树")
	assert_eq(initial, before, "合规 replay 也必须保持调用方 initial_state")


func test_same_compliant_run_is_exactly_deterministic() -> void:
	var initial := {"inputs": {"bonuses": [2, 3]}, "total": 0}
	var steps: Array = [
		func(rng: RngService, state: Dictionary) -> Array:
			var bonuses: Array = state["inputs"]["bonuses"]
			var amount: int = bonuses[0] + bonuses[1] + rng.stream("battle").next_int(1, 20)
			return [_wd("total", "add", amount)],
	]

	var first: Variant = ReplayHarness.run(SEED, initial, steps)
	var second: Variant = ReplayHarness.run(SEED, initial, steps)
	assert_not_null(first)
	assert_not_null(second)
	assert_eq(first, second, "同 seed、同参数的合规 producer 应得到 exact 相同 replay DTO")
