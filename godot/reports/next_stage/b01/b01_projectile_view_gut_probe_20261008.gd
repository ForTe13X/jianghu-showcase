extends Node
## Run the board projectile projection regression in the connected Godot process.

const GUT_SCRIPT := preload("res://addons/gut/gut.gd")
const TEST_PATH := "res://tests/unit/test_rt_c01_root_status_view.gd"
const SOURCE_PATHS := [
	"res://reports/next_stage/b01/b01_projectile_view_gut_probe_20261008.gd",
	"res://reports/next_stage/b01/b01_projectile_view_gut_probe_20261008.tscn",
	"res://labs/combat_rt_lab/presentation/board_view.gd",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	TEST_PATH,
]
const REPORT_PATH := "res://reports/next_stage/b01/range_projectile_candidate_20261008/gut_report.json"
const RUN_TIMEOUT_SECONDS := 45.0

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
	_gut.end_run.connect(_on_gut_end_run)
	_gut.add_script(TEST_PATH)
	get_tree().root.add_child(_gut)
	_gut.run_tests()


func _on_gut_end_run() -> void:
	_timeout.stop()
	var report := {
		"schema_version": 1,
		"evidence_type": "b01_projectile_view_regression",
		"execution_mode": "Godot MCP connected runtime scene",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"test_path": TEST_PATH,
		"tests": _gut.get_test_count(),
		"assertions": _gut.get_assert_count(),
		"assertions_passed": _gut.get_pass_count(),
		"assertions_failed": _gut.get_fail_count(),
		"pending": _gut.get_pending_count(),
		"success": _gut.get_test_count() > 0 and _gut.get_fail_count() == 0 \
			and _gut.get_pending_count() == 0,
		"errors": [],
		"source_sha256": _source_hashes(),
		"limits": ["This is one focused view test file, not the full GUT suite."],
	}
	if not bool(report["success"]):
		(report["errors"] as Array).append("GUT reported failures, pending tests, or no executed tests")
	_write_report(report)


func _on_timeout() -> void:
	_write_report({
		"schema_version": 1,
		"evidence_type": "b01_projectile_view_regression",
		"execution_mode": "Godot MCP connected runtime scene",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"test_path": TEST_PATH,
		"success": false,
		"errors": ["GUT did not finish within %.0f seconds" % RUN_TIMEOUT_SECONDS],
		"source_sha256": _source_hashes(),
		"limits": ["This is one focused view test file, not the full GUT suite."],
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
		push_error("B01 projectile view GUT report could not be written")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t") + "\n")
	print("B01_PROJECTILE_VIEW_GUT " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
