extends Node
## Run only the candidate catalog policy regression in the connected Godot process.

const GUT_SCRIPT := preload("res://addons/gut/gut.gd")
const TEST_PATH := "res://tests/unit/test_world_sparring_skill_candidates.gd"
const TEST_NAME := "test_candidate_profiles_are_complete_unit_annotated_and_parse_as_rt_skills"
const SOURCE_PATHS := [
	"res://reports/next_stage/b01/accepted_policy_gut_probe_20261008.gd",
	"res://reports/next_stage/b01/accepted_policy_gut_probe_20261008.tscn",
	TEST_PATH,
	"res://game/battle/data/rt_world_sparring_skill_candidates_v1.json",
]
const REPORT_PATH := "res://reports/next_stage/b01/accepted_policy_gut_20261008.json"
const RUN_TIMEOUT_SECONDS := 60.0

var _gut: GutMain
var _timeout: Timer


func _ready() -> void:
	_timeout = Timer.new()
	_timeout.one_shot = true
	_timeout.wait_time = RUN_TIMEOUT_SECONDS
	_timeout.timeout.connect(_on_timeout)
	add_child(_timeout)
	_timeout.start()
	call_deferred("_start_gut")


func _start_gut() -> void:
	_gut = GUT_SCRIPT.new() as GutMain
	_gut.add_children_to = get_tree().root
	_gut.unit_test_name = TEST_NAME
	_gut.end_run.connect(_on_gut_end_run)
	_gut.add_script(TEST_PATH)
	get_tree().root.add_child(_gut)
	_gut.run_tests()


func _on_gut_end_run() -> void:
	_timeout.stop()
	_write_report({
		"schema_version": 1,
		"evidence_type": "b01_accepted_policy_catalog_gut_run",
		"execution_mode": "Godot MCP connected runtime scene",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"test_path": TEST_PATH,
		"test_name_filter": TEST_NAME,
		"tests": _gut.get_test_count(),
		"assertions": _gut.get_assert_count(),
		"assertions_passed": _gut.get_pass_count(),
		"assertions_failed": _gut.get_fail_count(),
		"pending": _gut.get_pending_count(),
		"success": _gut.get_test_count() > 0 and _gut.get_fail_count() == 0 \
			and _gut.get_pending_count() == 0,
		"source_sha256": _source_hashes(),
		"limits": ["One focused catalog test only; not the full skill-candidate file or full GUT suite."],
	})


func _on_timeout() -> void:
	_write_report({
		"schema_version": 1,
		"evidence_type": "b01_accepted_policy_catalog_gut_run",
		"execution_mode": "Godot MCP connected runtime scene",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"test_path": TEST_PATH,
		"test_name_filter": TEST_NAME,
		"success": false,
		"errors": ["GUT did not finish within %.0f seconds" % RUN_TIMEOUT_SECONDS],
		"source_sha256": _source_hashes(),
		"limits": ["One focused catalog test only; not the full skill-candidate file or full GUT suite."],
	})


func _source_hashes() -> Dictionary:
	var hashes: Dictionary = {}
	for source_path: String in SOURCE_PATHS:
		hashes[source_path.trim_prefix("res://")] = _sha256(source_path)
	return hashes


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		file.close()
		return ""
	while not file.eof_reached():
		var chunk := file.get_buffer(65536)
		if chunk.is_empty():
			break
		if context.update(chunk) != OK:
			file.close()
			return ""
	file.close()
	return context.finish().hex_encode()


func _write_report(report: Dictionary) -> void:
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("B01 accepted policy GUT report could not be written")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t") + "\n")
	print("B01_ACCEPTED_POLICY_GUT " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
