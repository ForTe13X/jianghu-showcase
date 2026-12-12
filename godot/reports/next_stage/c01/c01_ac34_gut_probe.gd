extends Node
## Run C01 scenario-content and target-local stun regressions in connected Godot.

const GUT_SCRIPT := preload("res://addons/gut/gut.gd")
const GUT_ERROR_TRACKER := preload("res://addons/gut/error_tracker.gd")
const TEST_PATHS := [
	"res://tests/unit/test_rt_c01_scenario.gd",
	"res://tests/unit/test_rt_c01_stun_effect.gd",
]
const SOURCE_PATHS := [
	"res://reports/next_stage/c01/c01_ac34_gut_probe.gd",
	"res://reports/next_stage/c01/c01_ac34_gut_probe.tscn",
	"res://labs/combat_rt_lab/demo/rt_c01_ac34_target_local.tscn",
	"res://labs/combat_rt_lab/data/rt_c01_group_decisions/rulesets.json",
	"res://labs/combat_rt_lab/data/rt_c01_group_decisions/skills.json",
	"res://labs/combat_rt_lab/data/rt_c01_group_decisions/decks.json",
	"res://labs/combat_rt_lab/data/rt_c01_group_decisions/scenarios.json",
	"res://labs/combat_rt_lab/runtime/rt_content_loader.gd",
	"res://labs/combat_rt_lab/runtime/rt_scenario_def.gd",
	"res://labs/combat_rt_lab/runtime/rt_deck_def.gd",
	"res://labs/combat_rt_lab/runtime/rt_skill_def.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/action_rules.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
	"res://core/reducer.gd",
	"res://tests/unit/test_rt_c01_scenario.gd",
	"res://tests/unit/test_rt_c01_stun_effect.gd",
]
const REPORT_PATH := "res://reports/next_stage/c01/c01_ac34_gut_20261007.json"

var _gut: GutMain


func _ready() -> void:
	call_deferred("_start_gut")


func _start_gut() -> void:
	_gut = GUT_SCRIPT.new() as GutMain
	GUT_ERROR_TRACKER.register_logger(_gut.error_tracker)
	_gut.add_children_to = get_tree().root
	_gut.end_run.connect(_on_gut_end_run)
	for test_path: String in TEST_PATHS:
		_gut.add_script(test_path)
	get_tree().root.add_child(_gut)
	_gut.run_tests()


func _on_gut_end_run() -> void:
	var report := {
		"schema_version": 1,
		"evidence_type": "c01_ac34_focused_gut_run",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"test_paths": TEST_PATHS.duplicate(),
		"tests": _gut.get_test_count(),
		"assertions": _gut.get_assert_count(),
		"assertions_passed": _gut.get_pass_count(),
		"assertions_failed": _gut.get_fail_count(),
		"pending": _gut.get_pending_count(),
		"failed_tests": _failed_tests(),
		"success": _gut.get_test_count() > 0 and _gut.get_fail_count() == 0 \
			and _gut.get_pending_count() == 0,
		"limits": ["Focused C01 scenario and target-local stun tests; not full GUT or human playtest."],
		"source_sha256": {},
	}
	for source_path: String in SOURCE_PATHS:
		report["source_sha256"][source_path.trim_prefix("res://")] = _sha256(source_path)
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("C01 AC-34 GUT report could not be written")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	print("C01_AC34_GUT " + JSON.stringify(report))
	GUT_ERROR_TRACKER.deregister_logger(_gut.error_tracker)
	get_tree().quit(0 if bool(report["success"]) else 1)


func _failed_tests() -> Array[Dictionary]:
	var failures: Array[Dictionary] = []
	var collector: Variant = _gut.get_test_collector()
	for script: Variant in collector.scripts:
		for test: Variant in script.tests:
			if test.fail_texts.is_empty():
				continue
			failures.append({
				"script": String(script.path),
				"test": String(test.name),
				"assertions": test.fail_texts.duplicate(),
			})
	return failures


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	return context.finish().hex_encode()
