extends GutTest

const RUNNER := preload("res://labs/skeleton_lab/sim/loot_sim_runner.gd")

func _output_dir(name: String) -> String:
	var parent := ProjectSettings.globalize_path("user://lootsim_runner_output_tests")
	DirAccess.make_dir_recursive_absolute(parent)
	return parent.path_join(name)

func _fresh_output_dir(name: String) -> String:
	var path := _output_dir(name)
	if DirAccess.dir_exists_absolute(path):
		var prior := DirAccess.open(path)
		for filename in prior.get_files(): DirAccess.remove_absolute(path.path_join(filename))
		for dirname in prior.get_directories(): DirAccess.remove_absolute(path.path_join(dirname))
		DirAccess.remove_absolute(path)
	DirAccess.make_dir_absolute(path)
	return path

func _write_sentinel(path: String, text: String) -> void:
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_string(text)

func test_cli_requires_mode_and_fresh_absolute_bundle() -> void:
	assert_string_contains(String(RUNNER._parse_args(["--out-bundle-dir", "C:/x/a"])["error"]), "--lootsim")
	assert_string_contains(String(RUNNER._parse_args(["--lootsim", "--out-bundle-dir", "relative"])["error"]), "existing empty absolute")
func test_cli_parses_required_surface() -> void:
	var out := _fresh_output_dir("required_surface")
	var args := RUNNER._parse_args(["--lootsim", "--matrix", "--seed", "9", "--runs", "2", "--table", "loot.qinghe.bamboo_common", "--out-bundle-dir", out])
	assert_eq(String(args["error"]), ""); assert_eq(int(args["seed"]), 9); assert_eq(int(args["runs"]), 2); assert_true(bool(args["matrix"]))

func test_nonempty_or_missing_bundle_refuses_without_overwrite() -> void:
	var out := _fresh_output_dir("nonempty"); _write_sentinel(out.path_join("matrix.json"), "json-sentinel")
	var args := RUNNER._parse_args(["--lootsim", "--out-bundle-dir", out])
	assert_string_contains(String(args["error"]), "existing empty absolute"); assert_eq(FileAccess.get_file_as_string(out.path_join("matrix.json")), "json-sentinel")
	var missing := ProjectSettings.globalize_path("user://lootsim_runner_missing_parent/fresh")
	assert_string_contains(String(RUNNER._parse_args(["--lootsim", "--out-bundle-dir", missing])["error"]), "existing empty absolute")

func test_fresh_reserved_bundle_writes_fixed_receipts_once() -> void:
	var out := _fresh_output_dir("fresh_destination")
	assert_true(RUNNER._write_receipt_pair(out, "{\"fresh\":true}\n", "# Fresh\n")); assert_eq(FileAccess.get_file_as_string(out.path_join("matrix.json")), "{\"fresh\":true}\n"); assert_eq(FileAccess.get_file_as_string(out.path_join("matrix.md")), "# Fresh\n")
	assert_false(RUNNER._write_receipt_pair(out, "overwrite", "overwrite"))
func test_same_sweep_comparison_catches_material_drift() -> void:
	var a := {"rows": [{"cells": [{"runs": [{"loot_report": {"items": ["item.a"]}, "battle": {"rng_cursor": "1"}}]}]}], "table_id": "loot.x", "seed_start": 1, "runs": 1}; var b := a.duplicate(true)
	assert_true(RUNNER._sweeps_equal(a, b)); b["rows"][0]["cells"][0]["runs"][0]["battle"]["rng_cursor"] = "2"; assert_false(RUNNER._sweeps_equal(a, b))
func test_cursor_serialization_rejects_non_int_and_keeps_decimal_int64() -> void:
	assert_null(RUNNER._cursor_string(1.0)); assert_eq(RUNNER._cursor_string(-9223372036854775807), "-9223372036854775807")
func test_neutral_zero_rng_table_keeps_loot_stream_uninstantiated() -> void:
	var rng := RngService.new(1); var table := LtLootTableDef.from_dict({"id":"loot.test.neutral","roll_count":0,"entries":[],"guaranteed":[]})
	assert_not_null(LtLootSystem.roll(table, rng)); assert_false(rng.snapshot_cursors().has("loot"))
func test_duplicate_drops_conserve_multiplicity_through_reducer() -> void:
	var state: Dictionary = {"inventory": LtInventory.new_empty()}; var reduced: Variant = Reducer.apply(state, LtLootLedger.grant(state, {"items":["item.test.a", "item.test.a"]}))
	assert_eq(int(reduced["inventory"]["owned"]["item.test.a"]), 2)
func test_diversity_gate_is_separate_from_frozen_cell_results() -> void:
	var result := RUNNER._diversity_result([{"row_id":"x","cells":[{"success_bp":5000},{"success_bp":3001}]}]); assert_false(bool(result["pass"])); assert_eq(int(result["rows"][0]["spread_bp"]), 1999)
func test_fixture_cardinality_and_unknown_manifest_fail_closed() -> void:
	assert_false(RUNNER._fixture_is_frozen({"manifest_id":"L8-LOOTSIM-AUTHORIZED-MANIFEST-1", "rows":[]})); assert_false(RUNNER._fixture_is_frozen({"manifest_id":"bad", "rows":[]}))
func test_runner_has_only_authorized_combat_scope() -> void:
	var source := FileAccess.get_file_as_string("res://labs/skeleton_lab/sim/loot_sim_runner.gd")
	assert_false(source.contains("BattleSim.resolve(")); assert_false(source.contains("ActionExecutor")); assert_false(source.contains("DamagePipeline")); assert_true(source.contains("BattleSim.resolve_probe"))
