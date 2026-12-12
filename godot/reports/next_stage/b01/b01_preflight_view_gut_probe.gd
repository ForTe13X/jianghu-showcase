extends Node
## Run the focused real-build preflight view test in the connected Godot game process.

const GUT_SCRIPT := preload("res://addons/gut/gut.gd")
const TEST_PATH := "res://tests/unit/test_world_sparring_preflight_view.gd"
const REPORT_PATH := "res://reports/next_stage/b01/b01_preflight_view_gut_20261007.json"
const SOURCE_PATHS := [
	"res://reports/next_stage/b01/b01_preflight_view_gut_probe.gd",
	"res://reports/next_stage/b01/b01_preflight_view_gut_probe.tscn",
	TEST_PATH,
	"res://game/battle/world_sparring_preflight_view.gd",
	"res://game/battle/world_sparring_preflight_service.gd",
	"res://game/battle/world_sparring_mapper.gd",
	"res://game/battle/data/rt_world_sparring_deck_candidates_v1.json",
]

var _gut: GutMain


func _ready() -> void:
	call_deferred("_start_gut")


func _start_gut() -> void:
	_gut = GUT_SCRIPT.new() as GutMain
	_gut.add_children_to = get_tree().root
	_gut.add_script(TEST_PATH)
	_gut.end_run.connect(_on_gut_end_run)
	get_tree().root.add_child(_gut)
	_gut.run_tests()


func _on_gut_end_run() -> void:
	var report := {
		"schema_version": 1,
		"evidence_type": "b01_focused_preflight_gut_run",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"test_path": TEST_PATH.trim_prefix("res://"),
		"test_selection": "all tests in the focused preflight view file",
		"tests": _gut.get_test_count(),
		"assertions": _gut.get_assert_count(),
		"assertions_passed": _gut.get_pass_count(),
		"assertions_failed": _gut.get_fail_count(),
		"pending": _gut.get_pending_count(),
		"success": _gut.get_test_count() == 3 and _gut.get_fail_count() == 0 \
			and _gut.get_pending_count() == 0,
		"limits": ["This runs all three tests in one focused file, not the full unit suite."],
		"source_sha256": {},
	}
	for source_path: String in SOURCE_PATHS:
		report["source_sha256"][source_path.trim_prefix("res://")] = _sha256(source_path)
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("B01 focused GUT report could not be written")
		get_tree().quit(1)
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	print("B01_PREFLIGHT_VIEW_GUT " + JSON.stringify(report))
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
