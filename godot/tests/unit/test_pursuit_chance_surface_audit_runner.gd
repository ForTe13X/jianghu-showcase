extends GutTest
## Pursuit chance surface audit 的 focused contract：断言只读 public runtime 观测结果，测试本身不复制
## `ClLawSim.roll_pursuit` 的 chance 公式。重点冻结边界/单调、RNG cursor、JSON-safe DTO 与 fail-closed。

const RUNNER := preload("res://labs/crime_law_lab/sim/pursuit_chance_surface_audit_runner.gd")
const SAMPLE_HEATS: Array[int] = [0, 1, 2, 10, 99, 100, 999, 1000, 3333, 5000, 9999, 10000]
const PROBE_SEED := 1
const TMP_DIR := "user://test_pursuit_chance_surface_audit_runner"

var _audit: Variant = null
var _roll_one_seed := 0


func before_all() -> void:
	_roll_one_seed = _find_seed_with_first_crime_roll(1, 100000)
	assert_gt(_roll_one_seed, 0, "有限 1..100000 seed 窗口须找到 first crime roll=1 witness")
	_audit = RUNNER.collect_audit(1, 100000)
	assert_not_null(_audit, "默认有限 seed 窗口须产出完整 audit")
	if _audit != null and _roll_one_seed > 0:
		assert_eq(int((_audit as Dictionary)["seed_search"]["roll_one_seed"]), _roll_one_seed,
			"collect 找到的首个 roll=1 seed 必须与独立 RngService witness search 一致")


func after_each() -> void:
	_remove_tree(ProjectSettings.globalize_path(TMP_DIR))


func _sorted_keys(value: Dictionary) -> Array:
	var keys := value.keys()
	keys.sort()
	return keys


func _assert_decimal_string(value: Variant, message: String) -> void:
	assert_eq(typeof(value), TYPE_STRING, message + "：须用 String 避免 JSON number 精度损失")
	if typeof(value) == TYPE_STRING:
		assert_true((value as String).is_valid_int(), message + "：须是合法十进制整数 String")


func _assert_hash64(value: Variant, message: String) -> void:
	assert_eq(typeof(value), TYPE_STRING, message + "：hash 须为 String")
	if typeof(value) != TYPE_STRING:
		return
	var hash_value: String = value
	assert_eq(hash_value.length(), 64, message + "：须是 64 位十六进制 SHA-256")
	assert_true(hash_value.is_valid_hex_number(false), message + "：只允许十六进制字符")
	assert_eq(hash_value, hash_value.to_lower(), message + "：canonical hash 使用小写")


func _cursor_after_one_crime_draw(seed_value: int) -> String:
	var rng := RngService.new(seed_value)
	rng.stream("crime").next_int(1, ClLawSim.BASIS_POINTS_MAX)
	return str(rng.snapshot_cursors()["crime"])


func _find_seed_with_first_crime_roll(target: int, seed_limit: int) -> int:
	for seed_value in range(1, seed_limit + 1):
		var rng := RngService.new(seed_value)
		if rng.stream("crime").next_int(1, ClLawSim.BASIS_POINTS_MAX) == target:
			return seed_value
	return 0


func _remove_tree(path: String) -> void:
	if not DirAccess.dir_exists_absolute(path):
		return
	var directory := DirAccess.open(path)
	if directory == null:
		return
	directory.list_dir_begin()
	var entry := directory.get_next()
	while not entry.is_empty():
		var child := path.path_join(entry)
		if directory.current_is_dir():
			_remove_tree(child)
		else:
			directory.remove(entry)
		entry = directory.get_next()
	directory.list_dir_end()
	DirAccess.remove_absolute(path)


func test_probe_cell_has_stable_json_safe_shape() -> void:
	var cell: Variant = RUNNER.probe_cell(_roll_one_seed, "kill_on_sight", 5000)
	assert_not_null(cell)
	assert_eq(_sorted_keys(cell as Dictionary), [
		"chance", "cursor_after", "cursor_before", "enc_id", "law_heat", "roll",
		"rolled", "seed", "stream_keys_after", "stream_keys_before", "tier", "triggered",
	])
	_assert_decimal_string((cell as Dictionary)["seed"], "seed")
	assert_eq(typeof((cell as Dictionary)["law_heat"]), TYPE_INT)
	assert_eq(typeof((cell as Dictionary)["chance"]), TYPE_INT)
	assert_eq(typeof((cell as Dictionary)["rolled"]), TYPE_BOOL)
	assert_eq(typeof((cell as Dictionary)["triggered"]), TYPE_BOOL)
	assert_true(JSON.stringify(cell).length() > 0, "public probe DTO 必须可直接 JSON 序列化")


func test_runtime_boundaries_are_monotonic_and_capped_without_recomputing_formula() -> void:
	for tier_value in ClWantedState.TIERS:
		var previous_chance := -1
		for heat in SAMPLE_HEATS:
			var cell: Variant = RUNNER.probe_cell(_roll_one_seed, String(tier_value), heat)
			assert_not_null(cell, "tier=%s heat=%d 应可由 runtime public API 观测" % [tier_value, heat])
			if cell == null:
				continue
			var chance: int = int((cell as Dictionary)["chance"])
			assert_true(chance >= 0 and chance <= ClLawSim.BASIS_POINTS_MAX,
				"tier=%s heat=%d chance=%d 必须位于万分比边界" % [tier_value, heat, chance])
			assert_true(chance >= previous_chance,
				"tier=%s 的 runtime chance 随 law_heat 不得下降" % tier_value)
			previous_chance = chance
	var top: Dictionary = RUNNER.probe_cell(_roll_one_seed, "kill_on_sight", ClLawSim.BASIS_POINTS_MAX)
	assert_eq(top["chance"], ClLawSim.BASIS_POINTS_MAX,
		"最高 authored tier 在 heat 上界须到达 chance 上界；断言读取 runtime 输出而非复制公式")


func test_grace_tiers_and_zero_heat_do_not_roll_or_materialize_cursor() -> void:
	var cells: Array = [
		RUNNER.probe_cell(PROBE_SEED, "clean", ClLawSim.BASIS_POINTS_MAX),
		RUNNER.probe_cell(PROBE_SEED, "suspect", ClLawSim.BASIS_POINTS_MAX),
		RUNNER.probe_cell(PROBE_SEED, "kill_on_sight", 0),
	]
	for cell_v in cells:
		var cell: Dictionary = cell_v
		assert_eq(cell["chance"], 0)
		assert_false(bool(cell["rolled"]), "chance 0 必须在触碰 crime stream 前返回")
		assert_false(bool(cell["triggered"]))
		assert_null(cell["roll"])
		assert_null(cell["cursor_before"], "未实例化 crime stream 时没有 cursor")
		assert_null(cell["cursor_after"], "chance 0 不得凭空物化 crime cursor")
		assert_eq(cell["stream_keys_before"], [], "fresh RngService 不得预先实例化任何 stream")
		assert_eq(cell["stream_keys_after"], [], "zero gate 不得触碰任何 RNG stream")


func test_every_positive_chance_consumes_exactly_one_crime_draw_even_on_miss() -> void:
	var hit: Dictionary = RUNNER.probe_cell(_roll_one_seed, "kill_on_sight", 1)
	assert_gt(int(hit["chance"]), 0, "roll=1 witness 使最小 positive cell 通过 runtime 意向暴露 chance")
	assert_true(bool(hit["rolled"]) and bool(hit["triggered"]))
	assert_null(hit["cursor_before"], "首次 crime draw 前 stream 尚未实例化")
	assert_eq(hit["stream_keys_before"], [])
	assert_eq(hit["stream_keys_after"], ["crime"], "positive hit 只允许实例化 crime stream")
	_assert_decimal_string(hit["cursor_after"], "hit cursor_after")
	assert_eq(String(hit["cursor_after"]), _cursor_after_one_crime_draw(_roll_one_seed),
		"hit cursor 必须等于同 seed crime stream 恰好一次 next_int 后的 lossless cursor")

	var miss: Dictionary = RUNNER.probe_cell(PROBE_SEED, "kill_on_sight", 1)
	assert_true(bool(miss["rolled"]), "positive chance 即使 miss 也必须真掷一次")
	assert_false(bool(miss["triggered"]))
	assert_null(miss["chance"], "runtime miss DTO 不伪造未返回的 chance")
	assert_null(miss["roll"], "runtime miss DTO 不伪造未返回的 roll")
	assert_eq(miss["stream_keys_before"], [])
	assert_eq(miss["stream_keys_after"], ["crime"], "positive miss 也只允许实例化 crime stream")
	_assert_decimal_string(miss["cursor_after"], "miss cursor_after")
	assert_eq(String(miss["cursor_after"]), _cursor_after_one_crime_draw(PROBE_SEED),
		"miss cursor 同样必须只推进一次")


func test_chance_max_still_draws_and_roll_10000_is_inclusive_trigger() -> void:
	if _audit == null:
		return
	var witness: Dictionary = (_audit as Dictionary)["top_threshold_witness"]
	var below: Dictionary = witness["below_top"]
	var at_top: Dictionary = witness["at_top"]
	_assert_decimal_string(witness["seed"], "roll=10000 witness seed")
	assert_eq(witness["roll"], ClLawSim.BASIS_POINTS_MAX)
	assert_true(bool(below["rolled"]) and not bool(below["triggered"]),
		"同一 first roll=10000 在 top heat 前一格必须 miss，但仍消费一次")
	assert_null(below["chance"])
	assert_true(bool(at_top["rolled"]) and bool(at_top["triggered"]),
		"chance 上界仍须真掷；roll == chance == 10000 的闭区间边界必须触发")
	assert_eq(at_top["chance"], ClLawSim.BASIS_POINTS_MAX)
	assert_eq(at_top["roll"], ClLawSim.BASIS_POINTS_MAX)
	_assert_decimal_string(at_top["cursor_after"], "roll=10000 cursor_after")
	assert_eq(below["cursor_after"], at_top["cursor_after"],
		"同 seed 的同一 first draw 在相邻阈值 cell 必须得到同 cursor")
	assert_eq(below["stream_keys_before"], [])
	assert_eq(below["stream_keys_after"], ["crime"])
	assert_eq(at_top["stream_keys_before"], [])
	assert_eq(at_top["stream_keys_after"], ["crime"])
	assert_true(bool(witness["same_first_draw_cursor"]))


func test_same_seed_probe_is_exactly_deterministic() -> void:
	var first: Variant = RUNNER.probe_cell(100, "wanted", 5000)
	var second: Variant = RUNNER.probe_cell(100, "wanted", 5000)
	assert_not_null(first)
	assert_eq(first, second, "同 seed/tier/heat 的 runtime witness DTO 必须 exact 相同")


func test_probe_cell_invalid_tier_and_heat_fail_closed() -> void:
	assert_null(RUNNER.probe_cell(PROBE_SEED, "banana", 5000))
	assert_push_error("tier")
	assert_null(RUNNER.probe_cell(PROBE_SEED, "wanted", -1))
	assert_push_error("law_heat")
	assert_null(RUNNER.probe_cell(PROBE_SEED, "wanted", ClLawSim.BASIS_POINTS_MAX + 1))
	assert_push_error("law_heat")


func test_complete_surface_counts_monotonicity_and_hashes_cover_every_authored_cell() -> void:
	if _audit == null:
		return
	var surface: Dictionary = (_audit as Dictionary)["surface"]
	assert_eq(surface["heat_domain"], {"min": 0, "max": 10000, "cells_per_tier": 10001})
	assert_eq(surface["tier_count"], ClWantedState.TIERS.size())
	assert_eq(surface["total_cells_observed"], ClWantedState.TIERS.size() * 10001,
		"完整域必须逐 runtime cell 覆盖 5×10001，不得抽样冒充 surface")
	_assert_hash64(surface["complete_surface_hash"], "complete_surface_hash")

	var tiers: Array = surface["tiers"]
	assert_eq(tiers.size(), ClWantedState.TIERS.size())
	for i in tiers.size():
		var row: Dictionary = tiers[i]
		assert_eq(row["tier"], ClWantedState.TIERS[i], "tier rows 保持 authoritative tier 顺序")
		assert_eq(row["observed_cell_count"], 10001)
		assert_eq(int(row["zero_chance_cell_count"]) + int(row["positive_chance_cell_count"]), 10001)
		assert_eq(row["rolled_cell_count"], row["positive_chance_cell_count"],
			"roll=1 witness 下每个 positive cell 恰好 roll")
		assert_eq(row["triggered_cell_count"], row["positive_chance_cell_count"],
			"roll=1 witness 下每个 positive cell 必须触发")
		assert_true(bool(row["monotonic_non_decreasing"]))
		assert_true(int(row["max_chance"]) >= 0 and int(row["max_chance"]) <= ClLawSim.BASIS_POINTS_MAX)
		assert_eq(row["window_count"], row["distinct_chance_count"],
			"单调完整向量中每个 distinct chance 只能形成一个 contiguous window")
		_assert_hash64(row["chance_vector_hash"], "%s chance_vector_hash" % row["tier"])
		var cursors: Dictionary = row["cursor_witnesses"]
		assert_null((cursors["zero_gate"] as Dictionary)["cursor_after"])
		if int(row["positive_chance_cell_count"]) == 0:
			assert_null(row["first_positive_law_heat"])
			assert_null(cursors["first_positive"])
			assert_eq(row["max_chance"], 0)
		else:
			assert_eq(typeof(row["first_positive_law_heat"]), TYPE_INT)
			_assert_decimal_string((cursors["first_positive"] as Dictionary)["cursor_after"],
				"%s first-positive cursor" % row["tier"])
	assert_eq((tiers[-1] as Dictionary)["max_chance"], ClLawSim.BASIS_POINTS_MAX,
		"最高 authored tier 的完整 runtime surface 必须到达 cap")


func test_collect_audit_is_json_safe_scope_honest_and_matches_independent_same_seed_surface() -> void:
	if _audit == null:
		return
	var audit: Dictionary = _audit
	assert_eq(_sorted_keys(audit), [
		"audit_id", "authority", "comparison_scope", "determinism", "evidence_scope",
		"exclusions", "schema_version", "seed_search", "surface", "top_threshold_witness",
	])
	assert_eq(audit["authority"]["endpoint"], "ClLawSim.roll_pursuit")
	assert_eq(audit["authority"]["observation_method"],
		"runtime_endpoint_only_no_reimplemented_chance_formula_with_exact_stream_key_snapshots")
	assert_true(bool(audit["determinism"]["same_seed_independent_rerun_exact"]))
	assert_eq(audit["determinism"]["compared"], ["complete_surface", "top_threshold_witness"])

	var search: Dictionary = audit["seed_search"]
	for key in ["seed_start", "seed_end_inclusive", "roll_one_seed", "roll_max_seed"]:
		_assert_decimal_string(search[key], "seed_search.%s" % key)
	assert_eq(int(search["roll_one_seed"]), _roll_one_seed)
	_assert_decimal_string(audit["surface"]["witness_seed"], "surface.witness_seed")
	var independent: Variant = RUNNER.build_surface(_roll_one_seed)
	assert_not_null(independent)
	assert_eq(independent, audit["surface"],
		"collect 内部同-seed rerun公布的 surface 必须与第三次独立 public API 构建 exact 相同")
	assert_true(JSON.stringify(audit).length() > 0, "完整 DTO 必须可直接 JSON 序列化")


func test_write_json_persists_exact_content_and_missing_parent_fails_closed() -> void:
	var root_path := ProjectSettings.globalize_path(TMP_DIR)
	assert_eq(DirAccess.make_dir_recursive_absolute(root_path), OK)
	var output_path := root_path.path_join("audit.json")
	var doc := {
		"schema_version": 1,
		"seed": "9223372036854775807",
		"nested": {"ok": true},
	}
	var expected := (
		"{\n"
		+ "\t\"schema_version\": 1,\n"
		+ "\t\"seed\": \"9223372036854775807\",\n"
		+ "\t\"nested\": {\n"
		+ "\t\t\"ok\": true\n"
		+ "\t}\n"
		+ "}\n"
	)
	assert_true(RUNNER._write_json(output_path, doc))
	assert_eq(FileAccess.get_file_as_string(output_path), expected,
		"成功写入必须逐字节等于稳定 pretty JSON，并保留末尾换行")

	var missing_parent := root_path.path_join("missing")
	var missing_output := missing_parent.path_join("audit.json")
	assert_false(DirAccess.dir_exists_absolute(missing_parent))
	assert_false(RUNNER._write_json(missing_output, doc))
	assert_push_error("cannot open")
	assert_false(FileAccess.file_exists(missing_output), "open 失败不得凭空留下 artifact")


func test_surface_and_collect_invalid_witness_or_ranges_fail_closed() -> void:
	assert_null(RUNNER.build_surface(PROBE_SEED))
	assert_push_error("not a roll==1 witness")
	assert_null(RUNNER.collect_audit(1, 0))
	assert_push_error("seed_count")
	assert_null(RUNNER.collect_audit(1, RUNNER.MAX_SEED_COUNT + 1))
	assert_push_error("seed_count")
	assert_null(RUNNER.collect_audit(RUNNER.INT64_MAX, 2))
	assert_push_error("overflows int64")
	assert_null(RUNNER.collect_audit(PROBE_SEED, 1))
	assert_push_error("did not contain both")
