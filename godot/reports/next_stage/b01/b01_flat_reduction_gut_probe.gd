extends Node
## Run the focused B01 elemental and flat-damage-reduction regressions.

const GUT_SCRIPT := preload("res://addons/gut/gut.gd")
const TEST_PATHS := [
	"res://tests/unit/test_rt_b01_element_damage.gd",
	"res://tests/unit/test_world_sparring_skill_candidates.gd",
]
const REPORT_PATH := "res://reports/next_stage/b01/b01_flat_reduction_gut_20261008.json"
const SOURCE_PATHS := [
	"res://reports/next_stage/b01/b01_flat_reduction_gut_probe.gd",
	"res://reports/next_stage/b01/b01_flat_reduction_gut_probe.tscn",
	"res://tests/unit/test_rt_b01_element_damage.gd",
	"res://tests/unit/test_world_sparring_skill_candidates.gd",
	"res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd",
	"res://labs/combat_rt_lab/runtime/rt_scenario_def.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
	"res://labs/combat_rt_lab/runtime/observation_rules.gd",
	"res://labs/combat_lab/data/statuses/jingang_bufang.json",
	"res://labs/combat_lab/damage_pipeline.gd",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1/scenarios.json",
	"res://game/battle/data/rt_world_sparring_ruleset_candidate_v1.json",
	"res://game/battle/data/rt_world_sparring_skill_candidates_v1.json",
	"res://game/battle/data/rt_world_sparring_deck_candidates_v1.json",
]

var _gut: GutMain


func _ready() -> void:
	call_deferred("_start_gut")


func _start_gut() -> void:
	_gut = GUT_SCRIPT.new() as GutMain
	_gut.add_children_to = get_tree().root
	for test_path: String in TEST_PATHS:
		_gut.add_script(test_path)
	_gut.end_run.connect(_on_gut_end_run)
	get_tree().root.add_child(_gut)
	GutErrorTracker.register_logger(_gut.error_tracker)
	_gut.run_tests()


func _on_gut_end_run() -> void:
	var failures: Array[Dictionary] = []
	for script_result: Variant in _gut.get_test_collector().scripts:
		for test_result: Variant in script_result.tests:
			if test_result.was_run and not test_result.is_passing():
				failures.append({"test": test_result.name,
					"assertion_failures": test_result.fail_texts.duplicate(),
					"pending": test_result.pending_texts.duplicate()})
	var report := {
		"schema_version": 1,
		"evidence_type": "b01_flat_damage_reduction_gut_run",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"test_paths": TEST_PATHS.map(func(path: String) -> String: return path.trim_prefix("res://")),
		"tests": _gut.get_test_count(),
		"assertions": _gut.get_assert_count(),
		"assertions_passed": _gut.get_pass_count(),
		"assertions_failed": _gut.get_fail_count(),
		"pending": _gut.get_pending_count(),
		"failures": failures,
		"success": _gut.get_test_count() > 0 and _gut.get_fail_count() == 0 \
			and _gut.get_pending_count() == 0,
		"limits": ["This runs two focused B01 GUT files, not the full unit suite."],
		"source_sha256": {},
	}
	for source_path: String in SOURCE_PATHS:
		report["source_sha256"][source_path.trim_prefix("res://")] = _sha256(source_path)
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("B01 flat-reduction GUT report could not be written")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	print("B01_FLAT_REDUCTION_GUT " + JSON.stringify(report))
	get_tree().quit(0 if bool(report["success"]) else 1)


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	return context.finish().hex_encode()
