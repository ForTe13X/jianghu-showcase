extends GutTest
## `world_resource_audit_runner.gd` 的公开纯逻辑 API focused tests。
##
## 本文件刻意只调用 `collect_audit`、`run_ticks` 与
## `audit_synthetic_deadline_matrix`。CLI、写盘和私有 helper 不属于测试契约。
## 当前 capacity v2：非空容量且库存未满时，仅在严格 deadline 前恢复 +1 到上限；
## authored 初始满容量、explicit empty capacity 以及 deadline 后均不恢复。

const RUNNER := preload("res://labs/world_tile_lab/sim/world_resource_audit_runner.gd")

const TILE_REGEN: String = "tile.audit.regen"
const TILE_FROZEN: String = "tile.audit.frozen"
const COMMODITY: String = "audit_commodity"


# -------------------------------------------------------------------------------------------------
# Public run_ticks: input/output shape, determinism, deadline semantics, and zero RNG consumption.
# -------------------------------------------------------------------------------------------------


func test_run_ticks_is_deterministic_has_exact_shape_and_does_not_mutate_input() -> void:
	var initial := _state(0, 5, 2)
	var before := initial.duplicate(true)
	var result_v: Variant = RUNNER.run_ticks(initial, 2)
	var rerun_v: Variant = RUNNER.run_ticks(_state(0, 5, 2), 2)
	assert_not_null(result_v, "canonical input must run")
	assert_not_null(rerun_v, "an independently built equal input must run")
	if result_v == null or rerun_v == null:
		return
	var result: Dictionary = result_v

	assert_eq(result, rerun_v, "equal canonical inputs must produce byte-for-byte equal audit results")
	_assert_exact_keys(result, ["final_state", "rng_cursors", "state_hash"], "run_ticks result")
	assert_eq(initial, before, "run_ticks must deep-copy rather than mutate its canonical input")
	assert_eq(result["rng_cursors"], {}, "resource audit ticks must not instantiate or consume an RNG stream")
	assert_eq(String(result["state_hash"]).length(), 64, "state_hash must be a canonical SHA-256 hex digest")

	var final_state: Dictionary = result["final_state"]
	_assert_exact_keys(final_state, ["current_day", "world"], "run_ticks final_state")
	_assert_exact_keys(final_state["world"], ["tiles"], "run_ticks final_state.world")
	var tiles: Dictionary = (final_state["world"] as Dictionary)["tiles"]
	_assert_exact_keys(tiles, [TILE_REGEN], "run_ticks final_state.world.tiles")
	var tile: Dictionary = tiles[TILE_REGEN]
	_assert_exact_keys(tile, ["law_heat", "resource_capacity", "resource_pools", "respawn_day"], "run_ticks final tile")
	_assert_exact_keys(tile["resource_pools"], [COMMODITY], "run_ticks final resource_pools")
	assert_eq(int(final_state["current_day"]), 2)
	assert_eq(_stock_from_result(result), 7, "day 0 and day 1 each regenerate exactly one unit")

func test_run_ticks_uses_strict_deadline_then_freezes_resources_forever() -> void:
	var before_v: Variant = RUNNER.run_ticks(_state(2, 6, 3), 1)
	var at_v: Variant = RUNNER.run_ticks(_state(3, 6, 3), 1)
	var later_v: Variant = RUNNER.run_ticks(_state(3, 6, 3), 120)
	assert_not_null(before_v)
	assert_not_null(at_v)
	assert_not_null(later_v)
	if before_v == null or at_v == null or later_v == null:
		return
	assert_eq(_stock_from_result(before_v as Dictionary), 7,
		"current_day=2 < respawn_day=3 must regenerate +1 before advancing to day 3")
	assert_eq(_stock_from_result(at_v as Dictionary), 6,
		"current_day=3 == respawn_day must already be frozen")
	assert_eq((before_v as Dictionary)["rng_cursors"], {})
	assert_eq((at_v as Dictionary)["rng_cursors"], {})
	var later: Dictionary = later_v
	assert_eq(int((later["final_state"] as Dictionary)["current_day"]), 123,
		"the audit must still advance time while resources are frozen")
	assert_eq(_stock_from_result(later), 6,
		"deadline is not a reset trigger: stock remains frozen on every later day")
	assert_eq(later["rng_cursors"], {}, "long horizons must still consume zero RNG")


func test_run_ticks_rejects_invalid_input_shape_and_negative_horizon() -> void:
	assert_null(RUNNER.run_ticks({"world": {"tiles": {}}}, 1), "current_day is required by WorldTick")
	assert_push_error("current_day")
	assert_push_error("第 0 tick 返回非 Array")
	assert_null(RUNNER.run_ticks(_state(0, 5, 2), -1), "negative horizon is not a valid audit")
	assert_push_error("days")


# -------------------------------------------------------------------------------------------------
# Public collect_audit: deterministic fixed horizons and exact stable projection shape.
# -------------------------------------------------------------------------------------------------


func test_collect_audit_is_deterministic_and_reports_exact_horizon_shape_and_results() -> void:
	var audit_v: Variant = RUNNER.collect_audit(_audit_tiles())
	var rerun_v: Variant = RUNNER.collect_audit(_audit_tiles())
	assert_not_null(audit_v)
	assert_not_null(rerun_v)
	if audit_v == null or rerun_v == null:
		return
	var audit: Dictionary = audit_v
	assert_eq(audit, rerun_v,
		"the complete authored-plus-synthetic payload must be identical across independent reruns")
	_assert_exact_keys(audit, ["authored", "synthetic_deadline_matrix"], "collect_audit result")

	var authored: Dictionary = audit["authored"]
	_assert_exact_keys(authored, [
		"initial_total_resource_units", "no_regen_window_tile_count",
		"regen_window_tile_count", "samples", "tile_count", "tile_ids",
	], "collect_audit authored")
	assert_eq(int(authored["tile_count"]), 2)
	assert_eq(authored["tile_ids"], [TILE_FROZEN, TILE_REGEN], "tile ids must be stable and sorted")
	assert_eq(int(authored["regen_window_tile_count"]), 1)
	assert_eq(int(authored["no_regen_window_tile_count"]), 1)
	assert_eq(int(authored["initial_total_resource_units"]), 15)

	var samples: Array = authored["samples"]
	assert_eq(samples.size(), 4)
	var expected_horizons: Array = [0, 30, 60, 120]
	var expected_totals: Array = [15, 15, 15, 15]
	var expected_deltas: Array = [0, 0, 0, 0]
	for i in samples.size():
		var sample: Dictionary = samples[i]
		_assert_exact_keys(sample, [
			"by_tile", "current_day", "delta_from_day_0", "horizon_days", "rng_cursors",
			"state_hash", "total_resource_units",
		], "authored sample %d" % i)
		assert_eq(int(sample["horizon_days"]), expected_horizons[i])
		assert_eq(int(sample["current_day"]), expected_horizons[i])
		assert_eq(int(sample["total_resource_units"]), expected_totals[i])
		assert_eq(int(sample["delta_from_day_0"]), expected_deltas[i])
		assert_eq(sample["rng_cursors"], {}, "authored horizon %d must consume zero RNG" % i)
		assert_eq(String(sample["state_hash"]).length(), 64)
		_assert_authored_by_tile_shape(sample["by_tile"], expected_horizons[i] == 0)

	var day_30: Dictionary = samples[1]
	var regen_row := _tile_row(day_30["by_tile"], TILE_REGEN)
	var frozen_row := _tile_row(day_30["by_tile"], TILE_FROZEN)
	assert_false(regen_row.is_empty(), "day-30 projection must contain the regen tile")
	assert_false(frozen_row.is_empty(), "day-30 projection must contain the frozen tile")
	if regen_row.is_empty() or frozen_row.is_empty():
		return
	assert_eq(int(regen_row["resource_total"]), 10,
		"authored stock starts at capacity and cannot regenerate above it")
	assert_eq(int(regen_row["delta_from_day_0"]), 0)
	assert_eq(int(frozen_row["resource_total"]), 5,
		"respawn_day=0 is outside the regen window from day 0 onward")
	assert_eq(int(frozen_row["delta_from_day_0"]), 0)


func test_collect_audit_rejects_non_world_tile_state_elements() -> void:
	assert_null(RUNNER.collect_audit([{"id": "tile.not.normalized"}]),
		"collect_audit accepts normalized WorldTileState values, not arbitrary dictionaries")
	assert_push_error("非 WorldTileState 元素")


# -------------------------------------------------------------------------------------------------
# Public synthetic matrix: drain timing, deadline boundary, timeline/output exact shape, zero RNG.
# -------------------------------------------------------------------------------------------------


func test_synthetic_deadline_matrix_has_exact_shape_and_expected_case_results() -> void:
	var matrix_v: Variant = RUNNER.audit_synthetic_deadline_matrix()
	assert_not_null(matrix_v)
	if matrix_v == null:
		return
	var matrix: Dictionary = matrix_v
	_assert_exact_keys(matrix, [
		"authored_stock", "cases", "commodity_id", "observation_end_day", "respawn_day",
		"standard_drain_units", "tile_id",
	], "synthetic matrix")
	assert_eq(int(matrix["authored_stock"]), 10)
	assert_eq(int(matrix["standard_drain_units"]), 4)
	assert_eq(int(matrix["respawn_day"]), 3)
	assert_eq(int(matrix["observation_end_day"]), 5)

	var expected := {
		"control_no_drain_from_day_0": [0, "before", 0, 10, 0, 10, 0, 5],
		"drain_at_day_0_before_deadline": [0, "before", 4, 6, 3, 9, -1, 5],
		"drain_at_day_2_last_tick_before_deadline": [2, "before", 4, 6, 1, 7, -3, 3],
		"drain_at_day_3_deadline": [3, "at", 4, 6, 0, 6, -4, 2],
		"drain_at_day_4_after_deadline": [4, "after", 4, 6, 0, 6, -4, 1],
	}
	var cases: Array = matrix["cases"]
	assert_eq(cases.size(), expected.size())
	for case_v in cases:
		var row: Dictionary = case_v
		_assert_exact_keys(row, [
			"case_id", "deadline_relation", "delta_from_authored_stock", "drain_units",
			"final_state_hash", "final_stock", "rng_cursors", "start_day", "stock_after_drain",
			"timeline", "total_regenerated_units",
		], "synthetic case")
		var case_id: String = row["case_id"]
		assert_true(expected.has(case_id), "unexpected synthetic case '%s'" % case_id)
		if not expected.has(case_id):
			continue
		var want: Array = expected[case_id]
		assert_eq(int(row["start_day"]), want[0], case_id)
		assert_eq(String(row["deadline_relation"]), want[1], case_id)
		assert_eq(int(row["drain_units"]), want[2], case_id)
		assert_eq(int(row["stock_after_drain"]), want[3], case_id)
		assert_eq(int(row["total_regenerated_units"]), want[4], case_id)
		assert_eq(int(row["final_stock"]), want[5], case_id)
		assert_eq(int(row["delta_from_authored_stock"]), want[6], case_id)
		assert_eq((row["timeline"] as Array).size(), want[7], case_id)
		assert_eq(String(row["final_state_hash"]).length(), 64, case_id)
		assert_eq(row["rng_cursors"], {}, "%s must consume zero RNG" % case_id)
		_assert_timeline_shape_and_current_rule(row["timeline"], int(matrix["respawn_day"]), case_id)

# -------------------------------------------------------------------------------------------------
# Test data and shape helpers.
# -------------------------------------------------------------------------------------------------


static func _audit_tiles() -> Array:
	return [
		_tile(TILE_REGEN, 10, 3),
		_tile(TILE_FROZEN, 5, 0),
	]


static func _tile(tile_id: String, stock: int, respawn_day: int) -> WorldTileState:
	return WorldTileState.from_dict({
		"id": tile_id,
		"terrain": "plain",
		"law_heat": 0,
		"resource_pools": {COMMODITY: stock},
		"resource_capacity": {COMMODITY: stock},
		"respawn_day": respawn_day,
	})


static func _state(current_day: int, stock: int, respawn_day: int) -> Dictionary:
	return {
		"current_day": current_day,
		"world": {"tiles": {
			TILE_REGEN: {
				"law_heat": 0,
				"resource_pools": {COMMODITY: stock},
				"resource_capacity": {COMMODITY: 10},
				"respawn_day": respawn_day,
			},
		}},
	}


static func _stock_from_result(result: Dictionary) -> int:
	var state: Dictionary = result["final_state"]
	var world: Dictionary = state["world"]
	var tiles: Dictionary = world["tiles"]
	var tile: Dictionary = tiles[TILE_REGEN]
	var pools: Dictionary = tile["resource_pools"]
	return int(pools[COMMODITY])


func _assert_authored_by_tile_shape(value: Variant, is_day_zero: bool) -> void:
	assert_typeof(value, TYPE_ARRAY, "authored by_tile must be an Array")
	if typeof(value) != TYPE_ARRAY:
		return
	var rows: Array = value
	assert_eq(rows.size(), 2)
	assert_eq([String((rows[0] as Dictionary)["tile_id"]), String((rows[1] as Dictionary)["tile_id"])],
		[TILE_FROZEN, TILE_REGEN], "by_tile must be a sorted stable array")
	for row_v in rows:
		var row: Dictionary = row_v
		_assert_exact_keys(row, [
			"delta_from_day_0", "resource_pools", "resource_total", "respawn_day", "tile_id",
		], "authored by_tile row")
		_assert_exact_keys(row["resource_pools"], [COMMODITY], "authored resource_pools")
		if is_day_zero:
			assert_eq(int(row["delta_from_day_0"]), 0)


func _assert_timeline_shape_and_current_rule(value: Variant, respawn_day: int, context: String) -> void:
	assert_typeof(value, TYPE_ARRAY, "%s timeline must be an Array" % context)
	if typeof(value) != TYPE_ARRAY:
		return
	for tick_v in value as Array:
		var tick: Dictionary = tick_v
		_assert_exact_keys(tick, [
			"day_after_tick", "day_before_tick", "regenerated_units", "stock_after_tick",
			"stock_before_tick",
		], "%s timeline row" % context)
		var day_before: int = tick["day_before_tick"]
		var expected_regen: int = 1 if day_before < respawn_day and int(tick["stock_before_tick"]) < 10 else 0
		assert_eq(int(tick["day_after_tick"]), day_before + 1, context)
		assert_eq(int(tick["regenerated_units"]), expected_regen,
			"%s day %d: current rule requires room below capacity and current_day < respawn_day" % [context, day_before])
		assert_eq(int(tick["stock_after_tick"]), int(tick["stock_before_tick"]) + expected_regen,
			"%s day %d stock transition" % [context, day_before])
		if day_before >= respawn_day:
			assert_eq(int(tick["stock_after_tick"]), int(tick["stock_before_tick"]),
				"%s: deadline and every later tick are permanently frozen" % context)


static func _tile_row(value: Variant, tile_id: String) -> Dictionary:
	for row_v in value as Array:
		var row: Dictionary = row_v
		if String(row.get("tile_id", "")) == tile_id:
			return row
	return {}


func _assert_exact_keys(value: Variant, expected: Array, context: String) -> void:
	assert_typeof(value, TYPE_DICTIONARY, "%s must be a Dictionary" % context)
	if typeof(value) != TYPE_DICTIONARY:
		return
	var actual: Array = (value as Dictionary).keys()
	actual.sort()
	var want := expected.duplicate()
	want.sort()
	assert_eq(actual, want, "%s exact keys" % context)


func test_run_ticks_recovers_to_capacity_without_exceeding_it() -> void:
	for stock in [9, 10]:
		var initial := _state(0, stock, 3)
		var before := initial.duplicate(true)
		var result: Variant = RUNNER.run_ticks(initial, 5)
		assert_not_null(result)
		if result != null:
			assert_eq(_stock_from_result(result), 10)
			assert_eq(result["rng_cursors"], {})
		assert_eq(initial, before)


func test_run_ticks_explicit_empty_capacity_disables_regeneration() -> void:
	var initial := _state(0, 5, 3)
	initial["world"]["tiles"][TILE_REGEN]["resource_capacity"] = {}
	var before := initial.duplicate(true)
	var result: Variant = RUNNER.run_ticks(initial, 5)
	assert_not_null(result)
	if result != null:
		assert_eq(_stock_from_result(result), 5)
		assert_eq(result["rng_cursors"], {})
	assert_eq(initial, before)


func test_run_ticks_rejects_over_capacity_without_mutating_any_tile() -> void:
	var initial := _state(0, 5, 3)
	var bad: Dictionary = initial["world"]["tiles"][TILE_REGEN].duplicate(true)
	bad["resource_pools"][COMMODITY] = 11
	initial["world"]["tiles"]["tile.zzz.invalid"] = bad
	var before := initial.duplicate(true)
	assert_null(RUNNER.run_ticks(initial, 1))
	assert_push_error("resource_capacity")
	assert_push_error("第 0 tick 返回非 Array")
	assert_eq(initial, before, "valid earlier tile must not leak a partially applied batch")


func test_run_ticks_rejects_missing_or_mismatched_capacity() -> void:
	for capacity in [null, {"other_commodity": 10}]:
		var initial := _state(0, 5, 3)
		initial["world"]["tiles"][TILE_REGEN]["resource_capacity"] = capacity
		var before := initial.duplicate(true)
		assert_null(RUNNER.run_ticks(initial, 1))
		assert_push_error("resource_capacity")
		assert_push_error("第 0 tick 返回非 Array")
		assert_eq(initial, before)
