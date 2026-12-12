extends Node
## Runs the real legacy Main -> WorldScreen B01 inspection path and captures
## its blocked, read-only result through the Godot game viewport.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://b01_world_preflight_capture_20261007"
const SCREENSHOT_PATH := \
	"res://reports/next_stage/b01/b01_world_preflight_integration_20261007.png"
const REPORT_PATH := \
	"res://reports/next_stage/b01/b01_world_preflight_integration_20261007.json"
const SOURCE_PATHS := [
	"res://game/battle/world_sparring_preflight_service.gd",
	"res://game/battle/world_sparring_preflight_view.gd",
	"res://game/battle/world_sparring_preflight_view.tscn",
	"res://game/battle/world_sparring_mapper.gd",
	"res://game/battle/data/rt_world_sparring_skill_candidates_v1.json",
	"res://labs/skeleton_lab/main.gd",
	"res://labs/skeleton_lab/main.tscn",
	"res://labs/skeleton_lab/screens/world_screen.gd",
	"res://labs/skeleton_lab/screens/world_screen.tscn",
	"res://labs/skeleton_lab/CONTRACT.md",
	"res://tests/unit/test_skeleton_main.gd",
	"res://tests/unit/test_world_screen.gd",
]

var _start_intent_count := 0


func _ready() -> void:
	call_deferred("_capture_world_preflight")


func _capture_world_preflight() -> void:
	_wipe_save_dir()
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child(main)
	main.call("_on_new_game_requested")
	main.call("_goto_world")
	await get_tree().process_frame

	var world := main.current_screen() as SkeletonWorldScreen
	if world == null:
		push_error("B01 world preflight capture could not reach the live WorldScreen")
		_wipe_save_dir()
		return
	var state_hash_before := StateHash.of(main.game_state())
	var saved_hash_before := StateHash.of(main._peek_save())
	var rng := main.call("_get_world_rng") as RngService
	var rng_before: Dictionary = rng.snapshot_cursors()
	var rival_button := world.get_node("%RivalFight") as Button
	rival_button.pressed.emit()
	var view := main._world_sparring_preflight_view
	if view == null:
		push_error("B01 world preflight capture did not create its overlay")
		_wipe_save_dir()
		return
	view.start_requested.connect(_on_start_requested)
	await get_tree().process_frame
	await RenderingServer.frame_post_draw

	var start_button := view.get_node("Center/Panel/Content/Actions/StartButton") as Button
	var close_button := view.get_node("Center/Panel/Content/Actions/CloseButton") as Button
	var blocker_list := view.get_node(
		"Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer
	var blocker_text: Array[String] = []
	for child: Node in blocker_list.get_children():
		if child is Label:
			blocker_text.append((child as Label).text)
	var setup_hash := String(view.get("_inspection").get("setup_hash", ""))
	var inspection_ok := bool(view.get("_inspection").get("ok", false))
	var route_ready: bool = bool(view.get("_route_ready"))
	var reasons_value: Variant = view.get("_inspection").get("reasons", [])
	var expected_blocker_count := (reasons_value as Array).size() \
		if reasons_value is Array else -1
	var close_label_returns_to_world := close_button.text == "返回世界地图"
	var close_has_focus := close_button.has_focus()
	var screenshot_error := get_viewport().get_texture().get_image().save_png(SCREENSHOT_PATH)
	start_button.pressed.emit()
	await get_tree().process_frame
	var state_hash_after := StateHash.of(main.game_state())
	var saved_hash_after := StateHash.of(main._peek_save())
	var rng_after: Dictionary = rng.snapshot_cursors()
	var start_disabled := start_button.disabled
	var state_unchanged := state_hash_before == state_hash_after
	var save_unchanged := saved_hash_before == saved_hash_after
	var rng_unchanged := rng_before == rng_after
	close_button.pressed.emit()
	await get_tree().process_frame
	var close_returns_to_world := main._world_sparring_preflight_view == null \
		and main.current_screen() == world and rival_button.has_focus()
	var capture_passed := rival_button.visible and start_disabled and not route_ready \
		and not inspection_ok and _start_intent_count == 0 and state_unchanged \
		and save_unchanged and rng_unchanged and close_returns_to_world \
		and close_label_returns_to_world and close_has_focus \
		and blocker_text.size() == expected_blocker_count \
		and screenshot_error == OK
	var source_hashes: Dictionary = {}
	for source_path: String in SOURCE_PATHS:
		source_hashes[source_path.trim_prefix("res://")] = _sha256(source_path)
	var report := {
		"schema_version": 1,
		"evidence_type": "b01_world_preflight_integration",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"project_root": ProjectSettings.globalize_path("res://"),
		"scene": "res://labs/skeleton_lab/main.tscn",
		"pass": capture_passed,
		"source_setup_hash": setup_hash,
		"mapping_ok": inspection_ok,
		"route_ready": route_ready,
		"checks": {
			"live_world_screen": main.current_screen_id() == SkeletonScreen.WORLD,
			"rival_inspection_button_visible": rival_button.visible,
			"start_button_disabled": start_disabled,
			"start_intents_after_disabled_press": _start_intent_count,
			"close_button_labels_world_map": close_label_returns_to_world,
			"modal_initial_focus_on_close": close_has_focus,
			"close_returns_to_world_map": close_returns_to_world,
			"close_returns_focus_to_world_button": rival_button.has_focus(),
			"all_mapping_blockers_rendered": blocker_text.size() == expected_blocker_count,
			"source_state_unchanged": state_unchanged,
			"save_image_unchanged": save_unchanged,
			"world_rng_unchanged": rng_unchanged,
			"world_screen_retained": main.current_screen() == world,
			"viewport_png_saved": screenshot_error == OK,
		},
		"blockers": blocker_text,
		"before": {"state_hash": state_hash_before, "save_hash": saved_hash_before,
			"rng_cursors": rng_before},
		"after": {"state_hash": state_hash_after, "save_hash": saved_hash_after,
			"rng_cursors": rng_after},
		"capture": {
			"path": "godot/reports/next_stage/b01/b01_world_preflight_integration_20261007.png",
			"method": "Godot in-game ViewportTexture saved by the scene-owned probe",
			"error": screenshot_error,
			"sha256": _sha256(SCREENSHOT_PATH),
			"resolution": [get_viewport().get_texture().get_width(),
				get_viewport().get_texture().get_height()],
		},
		"source_sha256": source_hashes,
		"limits": [
			"Automated synthetic button press through the real Main and WorldScreen route; no independent human input was performed.",
			"The check stops at preflight; it does not enter, resolve or settle an RT battle.",
		],
	}
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		push_error("B01 world preflight capture report could not be written")
	else:
		report_file.store_string(JSON.stringify(report, "\t"))
	print("B01_WORLD_PREFLIGHT_INTEGRATION " + JSON.stringify(report))
	remove_child(main)
	main.queue_free()
	_wipe_save_dir()


func _on_start_requested() -> void:
	_start_intent_count += 1


func _wipe_save_dir() -> void:
	var absolute_dir := ProjectSettings.globalize_path(SAVE_DIR)
	if not DirAccess.dir_exists_absolute(absolute_dir):
		return
	var directory := DirAccess.open(absolute_dir)
	if directory == null:
		return
	for file_name: String in directory.get_files():
		directory.remove(file_name)
	for child_name: String in directory.get_directories():
		_wipe_child_dir(absolute_dir.path_join(child_name))
	DirAccess.remove_absolute(absolute_dir)


func _wipe_child_dir(absolute_dir: String) -> void:
	var directory := DirAccess.open(absolute_dir)
	if directory == null:
		return
	for file_name: String in directory.get_files():
		directory.remove(file_name)
	for child_name: String in directory.get_directories():
		_wipe_child_dir(absolute_dir.path_join(child_name))
	DirAccess.remove_absolute(absolute_dir)


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	return context.finish().hex_encode()
