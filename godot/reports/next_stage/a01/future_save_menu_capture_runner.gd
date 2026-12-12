extends Node
## Isolated rendered-menu capture for the current v9 save refusal path.

const SAVE_DIR := "user://a01_future_version_continue_capture_20261007"
const OUTPUT_REPORT := "res://reports/next_stage/a01/a01_v9_future_save_menu_capture_20261007.json"
const OPENING_IMAGE := "res://reports/next_stage/a01/a01_v9_future_save_menu_opening_20261007.png"
const LEGACY_MAIN_SCENE := "res://labs/skeleton_lab/main.tscn"
const HASHED_SOURCE_PATHS: Array[String] = [
	"res://core/save_manager.gd",
	"res://core/state_hash.gd",
	"res://labs/skeleton_lab/game_state.gd",
	"res://labs/skeleton_lab/main.gd",
	"res://labs/skeleton_lab/screens/menu_screen.gd",
	"res://labs/skeleton_lab/screens/menu_screen.tscn",
	"res://reports/next_stage/a01/future_save_menu_capture_runner.gd",
	"res://reports/next_stage/a01/a01_future_save_menu_capture.tscn",
]

var _main: Node
var _initial: Dictionary = {}


func _ready() -> void:
	if not _write_future_fixture():
		get_tree().quit(1)
		return
	var main_scene: PackedScene = load(LEGACY_MAIN_SCENE)
	if main_scene == null:
		push_error("Could not load the legacy world menu scene")
		get_tree().quit(1)
		return
	_main = main_scene.instantiate()
	_main.call("set_save_dir", SAVE_DIR)
	add_child(_main)
	await get_tree().process_frame
	await get_tree().process_frame
	_initial = _snapshot("refusal_state")
	_initial["capture"] = _capture(OPENING_IMAGE)
	_write_report()
	print(JSON.stringify({"status": "visual_capture_complete", "report": OUTPUT_REPORT,
		"opening_capture": OPENING_IMAGE, "screen": _initial}))


func _write_future_fixture() -> bool:
	var absolute_dir := ProjectSettings.globalize_path(SAVE_DIR)
	if not DirAccess.dir_exists_absolute(absolute_dir) \
			and DirAccess.make_dir_recursive_absolute(absolute_dir) != OK:
		push_error("Could not create the isolated A01 fixture directory")
		return false
	var state: Dictionary = SkeletonGameState.new_game(20261007)
	var state_hash := StateHash.of(state)
	if state_hash.is_empty():
		push_error("The current canonical GameState did not hash")
		return false
	var envelope := {"save_version": SaveManager.CURRENT_SAVE_VERSION + 2,
		"state_hash": state_hash, "state": state}
	var file := FileAccess.open(SAVE_DIR.path_join("save.json"), FileAccess.WRITE)
	if file == null:
		push_error("Could not write the isolated future-version fixture")
		return false
	file.store_string(JSON.stringify(envelope, "\t"))
	file.close()
	return true


func _snapshot(label: String) -> Dictionary:
	var menu := _main.call("current_screen") as Control
	if menu == null:
		return {"label": label, "error": "legacy menu screen is missing"}
	var continue_button := menu.get_node_or_null("%Continue") as Button
	var world_button := menu.get_node_or_null("%World") as Button
	var new_game_button := menu.get_node_or_null("%NewGame") as Button
	var quit_button := menu.get_node_or_null("%Quit") as Button
	var unsupported_label := menu.get_node_or_null("%UnsupportedSave") as Label
	var focus := get_viewport().gui_get_focus_owner()
	var save_path := ProjectSettings.globalize_path(SAVE_DIR.path_join("save.json"))
	var continue_visible: Variant = null
	var world_visible: Variant = null
	var new_game_visible: Variant = null
	var quit_visible: Variant = null
	var unsupported_message_visible: Variant = null
	if continue_button != null:
		continue_visible = continue_button.visible
	if world_button != null:
		world_visible = world_button.visible
	if new_game_button != null:
		new_game_visible = new_game_button.visible
	if quit_button != null:
		quit_visible = quit_button.visible
	if unsupported_label != null:
		unsupported_message_visible = unsupported_label.visible
	return {
		"label": label,
		"screen_id": String(_main.call("current_screen_id")),
		"game_state_empty": (_main.call("game_state") as Dictionary).is_empty(),
		"latest_save_version": SaveManager.latest_readable_version(SAVE_DIR),
		"expected_current_save_version": SaveManager.CURRENT_SAVE_VERSION,
		"continue_visible": continue_visible,
		"world_visible": world_visible,
		"new_game_visible": new_game_visible,
		"quit_visible": quit_visible,
		"unsupported_message_visible": unsupported_message_visible,
		"unsupported_message": unsupported_label.text if unsupported_label != null else "",
		"focused_control": String(focus.name) if focus != null else "",
		"save_fixture_sha256": FileAccess.get_sha256(save_path),
		"save_fixture_bytes": FileAccess.get_file_as_bytes(save_path).size(),
	}


func _capture(path: String) -> Dictionary:
	var image := get_viewport().get_texture().get_image()
	var save_error := image.save_png(path)
	return {"path": "godot/" + path.trim_prefix("res://"),
		"size_px": [image.get_width(), image.get_height()], "save_error": save_error,
		"sha256": _sha256(path)}


func _write_report() -> void:
	var report := {
		"schema_version": 1,
		"status": "a01_future_save_menu_visual_capture",
		"capture_engine": String(Engine.get_version_info().get("string", "")),
		"project_path": ProjectSettings.globalize_path("res://"),
		"fixture_save_dir": SAVE_DIR,
		"fixture_save_version": SaveManager.CURRENT_SAVE_VERSION + 2,
		"source_hashes": _source_hashes(),
		"screen": _initial.duplicate(true),
		"input_check": "NOT_RUN: this capture documents the rendered refusal state only; ordinary-window Continue input remains unverified.",
		"limits": [
			"The save is a synthetic current-schema state wrapped in a future-version envelope in an isolated user:// subfolder.",
			"No ordinary-window or independent human input was exercised in this visual capture.",
			"The normal user://saves directory, supported v7 save path, and world state are not used or changed.",
		],
		"ok": not _initial.is_empty() and _initial.get("latest_save_version", 0) == 9
			and _initial.get("continue_visible", true) == false
			and _initial.get("world_visible", true) == false
			and _initial.get("new_game_visible", true) == false
			and _initial.get("unsupported_message_visible", false) == true
			and _initial.get("game_state_empty", false) == true
			and _initial.get("capture", {}).get("save_error", ERR_FILE_CANT_WRITE) == OK,
	}
	var file := FileAccess.open(OUTPUT_REPORT, FileAccess.WRITE)
	if file == null:
		push_error("Could not write the A01 future-version capture report")
		return
	file.store_string(JSON.stringify(report, "\t") + "\n")
	file.close()


func _source_hashes() -> Array[Dictionary]:
	var hashes: Array[Dictionary] = []
	for path: String in HASHED_SOURCE_PATHS:
		hashes.append({"path": "godot/" + path.trim_prefix("res://"),
			"sha256": _sha256(path)})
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
