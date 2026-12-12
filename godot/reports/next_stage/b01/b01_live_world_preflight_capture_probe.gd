extends Control
## Exercise the real Main -> world map -> Qinghe preflight route without writing a player save.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const CAPTURE_SAVE_DIR := "user://codex_b01_live_preflight_capture_20261007"
const SCREENSHOT_PATH := \
	"res://reports/next_stage/b01/b01_live_world_preflight_20261007.png"
const REPORT_PATH := \
	"res://reports/next_stage/b01/b01_live_world_preflight_20261007.json"
const SOURCE_PATHS := [
	"res://labs/skeleton_lab/main.gd",
	"res://labs/skeleton_lab/screens/world_screen.gd",
	"res://labs/skeleton_lab/screens/world_screen.tscn",
	"res://tests/unit/test_skeleton_main.gd",
	"res://game/battle/world_sparring_preflight_view.gd",
	"res://game/battle/world_sparring_preflight_view.tscn",
	"res://game/battle/world_sparring_preflight_service.gd",
	"res://game/battle/world_sparring_mapper.gd",
	"res://game/battle/data/rt_world_sparring_skill_candidates_v1.json",
	"res://game/battle/data/rt_world_sparring_deck_candidates_v1.json",
	"res://labs/combat_lab/data/encounters/duel_rival.json",
	"res://labs/combat_lab/data/arenas/narrow_alley.json",
	"res://reports/next_stage/b01/b01_live_world_preflight_capture_probe.gd",
	"res://reports/next_stage/b01/b01_live_world_preflight_capture_probe.tscn",
]

var _start_intents := 0


func _ready() -> void:
	call_deferred("_capture_live_route")


func _capture_live_route() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	if main == null:
		_fail("Could not instantiate SkeletonMain")
		return
	main.set_save_dir(CAPTURE_SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child(main)
	await get_tree().process_frame
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	main.set("_state", state)
	var source_hash_before := StateHash.of(main.game_state())
	main.call("_goto_world")
	await get_tree().process_frame
	var world := main.current_screen() as SkeletonWorldScreen
	if world == null or main.current_screen_id() != SkeletonScreen.WORLD:
		_fail("Main did not route the canonical start state to its live world screen")
		return
	var rival_button := world.get_node("%RivalFight") as Button
	if rival_button == null or not rival_button.visible or rival_button.disabled:
		_fail("Live Qinghe world screen did not expose the read-only rival preflight")
		return
	var save_files_before := _save_files()
	rival_button.pressed.emit()
	await get_tree().process_frame
	var preflight := main._world_sparring_preflight_view as WorldSparringPreflightView
	if preflight == null:
		_fail("The live rival button did not open the Main-owned B01 preflight")
		return
	var live_route_opened_preflight := main.current_screen() == world
	preflight.start_requested.connect(_on_start_requested)
	var notice := String((preflight.get_node(
		"Center/Panel/Content/NoticeLabel") as Label).text)
	var start_button := preflight.get_node("Center/Panel/Content/Actions/StartButton") as Button
	var blocker_list := preflight.get_node(
		"Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer
	var blocker_text := ""
	for child: Node in blocker_list.get_children():
		if child is Label:
			blocker_text += (child as Label).text + "\n"
	var start_was_disabled := start_button.disabled
	var source_hash_while_open := StateHash.of(main.game_state())
	start_button.pressed.emit()
	var start_intents_after_press := _start_intents
	var screenshot_error := get_viewport().get_texture().get_image().save_png(SCREENSHOT_PATH)
	var source_hash_after_close := ""
	var close_button := preflight.get_node("Center/Panel/Content/Actions/CloseButton") as Button
	close_button.pressed.emit()
	await get_tree().process_frame
	if is_instance_valid(main):
		source_hash_after_close = StateHash.of(main.game_state())
	var save_files_after := _save_files()
	var checks := {
		"live_world_rival_action_reached_main": live_route_opened_preflight,
		"source_matched_candidate_counts_visible": notice.contains("你 8 张/对手 4 张"),
		"experiment_only_label_visible": notice.contains("未纳入正式内容"),
		"narrow_alley_topology_blocker_visible": blocker_text.contains("topology.arena.narrow_alley"),
		"source_geometry_hold_visible": blocker_text.contains("尚未完成来源地图映射"),
		"battle_start_disabled": start_was_disabled,
		"disabled_start_emitted_no_intent": start_intents_after_press == 0,
		"canonical_state_unchanged": source_hash_before == source_hash_while_open \
			and source_hash_before == source_hash_after_close,
		"isolated_save_files_unchanged": save_files_before == save_files_after,
		"focus_returns_to_real_world_button": rival_button.has_focus(),
		"screenshot_saved": screenshot_error == OK,
	}
	var report := {
		"schema_version": 1,
		"evidence_type": "b01_live_world_preflight_route_capture",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"base_commit": "48a6dbf",
		"working_tree_changes": [
			"world preflight displays candidate deck sizes",
			"skeleton main AC-09 integration assertion",
			"this capture probe",
		],
		"source_hash_before": source_hash_before,
		"source_hash_while_open": source_hash_while_open,
		"source_hash_after_close": source_hash_after_close,
		"visible_deck_summary": notice,
		"visible_blockers": blocker_text,
		"route_ready": false,
		"topology_decision": "keep_blocked_until_source_cell_geometry_is_authoritative",
		"checks": checks,
		"isolated_save_dir": CAPTURE_SAVE_DIR,
		"save_files_before": save_files_before,
		"save_files_after": save_files_after,
		"capture": {
			"path": "godot/reports/next_stage/b01/b01_live_world_preflight_20261007.png",
			"method": "Godot game ViewportTexture after the real Main world-screen rival button opened the overlay",
			"error": screenshot_error,
			"resolution": [get_viewport().get_texture().get_width(),
				get_viewport().get_texture().get_height()],
			"sha256": _sha256(SCREENSHOT_PATH),
		},
		"source_sha256": {},
		"limits": [
			"The source GameState is a canonical fixed-seed in-memory new-game value; this probe does not start, save, or settle a battle.",
			"The capture uses an automated button signal and does not establish human usability or combat balance.",
		],
	}
	for source_path: String in SOURCE_PATHS:
		report["source_sha256"][source_path.trim_prefix("res://")] = _sha256(source_path)
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		_fail("Could not write the live-route capture report")
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	print("B01_LIVE_WORLD_PREFLIGHT_CAPTURE " + JSON.stringify(report))
	if not checks.values().all(func(value: Variant) -> bool: return bool(value)):
		push_error("B01 live world preflight probe reported a failed check")
	get_tree().quit()


func _on_start_requested() -> void:
	_start_intents += 1


func _save_files() -> PackedStringArray:
	var absolute_dir := ProjectSettings.globalize_path(CAPTURE_SAVE_DIR)
	if not DirAccess.dir_exists_absolute(absolute_dir):
		return PackedStringArray()
	var directory := DirAccess.open(absolute_dir)
	if directory == null:
		return PackedStringArray(["<unreadable>"])
	var files := directory.get_files()
	files.sort()
	return files


func _fail(message: String) -> void:
	push_error("B01 live world preflight capture: " + message)
	get_tree().quit(1)


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	context.start(HashingContext.HASH_SHA256)
	while not file.eof_reached():
		context.update(file.get_buffer(65536))
	return context.finish().hex_encode()
