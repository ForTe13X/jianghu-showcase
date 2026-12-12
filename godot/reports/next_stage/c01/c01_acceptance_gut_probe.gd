extends Node
## Fresh focused GUT run for the five C01 acceptance cases in the current checkout.

const GUT_SCRIPT := preload("res://addons/gut/gut.gd")
const GUT_ERROR_TRACKER := preload("res://addons/gut/error_tracker.gd")
const REPORT_PATH := "res://reports/next_stage/c01/c01_acceptance_gut_20261008.json"
const TEST_PATHS := [
	"res://tests/unit/test_rt_c01_stun_effect.gd",
	"res://tests/unit/test_rt_c01_bow_projectile_interrupt.gd",
	"res://tests/unit/test_rt_c01_party_order_pressure.gd",
	"res://tests/unit/test_rt_c01_cell_reservations.gd",
	"res://tests/unit/test_rt_c01_control_pressure.gd",
]
const ACCEPTANCE_CASES := {
	"AC-34": "res://tests/unit/test_rt_c01_stun_effect.gd",
	"AC-35": "res://tests/unit/test_rt_c01_bow_projectile_interrupt.gd",
	"AC-36": "res://tests/unit/test_rt_c01_party_order_pressure.gd",
	"AC-37": "res://tests/unit/test_rt_c01_cell_reservations.gd",
	"AC-38": "res://tests/unit/test_rt_c01_control_pressure.gd",
}
const SOURCE_PATHS := [
	"res://reports/next_stage/c01/c01_acceptance_gut_probe.gd",
	"res://reports/next_stage/c01/c01_acceptance_gut_probe.tscn",
	"res://tests/unit/test_rt_c01_stun_effect.gd",
	"res://tests/unit/test_rt_c01_bow_projectile_interrupt.gd",
	"res://tests/unit/test_rt_c01_party_order_pressure.gd",
	"res://tests/unit/test_rt_c01_cell_reservations.gd",
	"res://tests/unit/test_rt_c01_control_pressure.gd",
	"res://labs/combat_rt_lab/data/rt_c01_group_decisions/rulesets.json",
	"res://labs/combat_rt_lab/data/rt_c01_group_decisions/skills.json",
	"res://labs/combat_rt_lab/data/rt_c01_group_decisions/decks.json",
	"res://labs/combat_rt_lab/data/rt_c01_group_decisions/scenarios.json",
	"res://labs/combat_rt_lab/runtime/action_rules.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
	"res://labs/combat_rt_lab/runtime/party_order_rules.gd",
	"res://labs/combat_rt_lab/runtime/policy_rules.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/runtime/rt_grid_rules.gd",
	"res://labs/combat_rt_lab/runtime/snapshot_codec.gd",
	"res://core/reducer.gd",
]

var _gut: GutMain


func _ready() -> void:
	call_deferred("_start_gut")


func _start_gut() -> void:
	_gut = GUT_SCRIPT.new() as GutMain
	_gut.log_level = GutMain.LOG_LEVEL_FAIL_ONLY
	GUT_ERROR_TRACKER.register_logger(_gut.error_tracker)
	_gut.add_children_to = get_tree().root
	_gut.end_run.connect(_on_gut_end_run)
	for test_path in TEST_PATHS:
		_gut.add_script(test_path)
	get_tree().root.add_child(_gut)
	_gut.run_tests()


func _on_gut_end_run() -> void:
	var hashes := {}
	var missing_sources: Array[String] = []
	for source_path in SOURCE_PATHS:
		var hash := _sha256(source_path)
		hashes[source_path.trim_prefix("res://")] = hash
		if hash.is_empty():
			missing_sources.append(source_path)
	var report := {
		"schema_version": 1,
		"evidence_type": "focused_c01_acceptance_gut_run_current_checkout",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"base_git_revision": _current_git_head(),
		"test_paths": TEST_PATHS.duplicate(),
		"acceptance_cases": ACCEPTANCE_CASES.duplicate(true),
		"tests": _gut.get_test_count(),
		"assertions": _gut.get_assert_count(),
		"assertions_passed": _gut.get_pass_count(),
		"assertions_failed": _gut.get_fail_count(),
		"pending": _gut.get_pending_count(),
		"failed_tests": _failed_tests(),
		"source_sha256": hashes,
		"missing_sources": missing_sources,
		"success": _gut.get_test_count() > 0 and _gut.get_fail_count() == 0 \
			and _gut.get_pending_count() == 0 and missing_sources.is_empty(),
		"limits": [
			"Focused GUT coverage for AC-34 through AC-38; not the full GUT suite.",
			"These rules tests do not establish independent human input, usability or balance.",
			"This isolated C01 lab result does not open B01 world battle entry or B02."
		]
	}
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("C01 acceptance GUT report could not be written")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	print("C01_ACCEPTANCE_GUT " + JSON.stringify(report))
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


func _sha256(resource_path: String) -> String:
	var file := FileAccess.open(resource_path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	file.close()
	return context.finish().hex_encode()


func _current_git_head() -> String:
	var output: Array = []
	var project_path := ProjectSettings.globalize_path("res://")
	var exit_code := OS.execute("git", ["-C", project_path, "rev-parse", "HEAD"], output, true)
	return String(output.front()).strip_edges() if exit_code == 0 and not output.is_empty() else "unavailable"
