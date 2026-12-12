extends Control
## In-game evidence for the B01 source-slot deck classification.
## Uses a fixed-seed in-memory state and an isolated save directory.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const CAPTURE_SAVE_DIR := "user://codex_b01_deck_reason_capture_20261009"
const SCREENSHOT_PATH := "res://reports/next_stage/b01/deck_mapping_reason_preflight_20261009.png"
const REPORT_PATH := "res://reports/next_stage/b01/deck_mapping_reason_preflight_20261009.json"
const SOURCE_PATHS: Array[String] = [
	"res://labs/skeleton_lab/main.tscn",
	"res://labs/skeleton_lab/main.gd",
	"res://labs/skeleton_lab/screens/world_screen.gd",
	"res://labs/skeleton_lab/screens/world_screen.tscn",
	"res://game/battle/world_sparring_preflight_service.gd",
	"res://game/battle/world_sparring_preflight_view.gd",
	"res://game/battle/world_sparring_preflight_view.tscn",
	"res://game/battle/world_sparring_mapper.gd",
	"res://tests/unit/test_world_sparring_preflight_view.gd",
	"res://reports/next_stage/b01/deck_mapping_reason_capture_20261009.gd",
	"res://reports/next_stage/b01/deck_mapping_reason_capture_20261009.tscn",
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
		_fail("Main did not route the fixed-seed state to its live world screen")
		return
	var rival_button := world.get_node("%RivalFight") as Button
	if rival_button == null or not rival_button.visible or rival_button.disabled:
		_fail("The live Qinghe world screen did not expose the rival preflight")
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
	var start_button := preflight.get_node(
		"Center/Panel/Content/Actions/StartButton") as Button
	var blocker_list := preflight.get_node(
		"Center/Panel/Content/BlockerScroll/BlockerList") as VBoxContainer
	var blocker_text := ""
	for child: Node in blocker_list.get_children():
		if child is Label:
			blocker_text += (child as Label).text + "\n"
	var start_was_disabled := start_button.disabled
	var inspection: Dictionary = preflight._inspection
	var mapping_ok := bool(inspection.get("ok", false))
	var source_hash_while_open := StateHash.of(main.game_state())
	start_button.pressed.emit()
	var start_intents_after_press := _start_intents
	await RenderingServer.frame_post_draw
	var screenshot_error := get_viewport().get_texture().get_image().save_png(SCREENSHOT_PATH)
	var close_button := preflight.get_node(
		"Center/Panel/Content/Actions/CloseButton") as Button
	close_button.pressed.emit()
	await get_tree().process_frame
	var source_hash_after_close := StateHash.of(main.game_state()) if is_instance_valid(main) else ""
	var save_files_after := _save_files()
	var checks := {
		"live_world_rival_action_opened_preflight": live_route_opened_preflight,
		"experiment_only_deck_reason_visible": blocker_text.contains(
			"牌组与来源槽位匹配，但只有离线候选，尚未纳入正式实时内容"),
		"missing_deck_reason_not_shown_for_candidate": not blocker_text.contains(
			"该构筑尚无来源对应的实时牌组"),
		"candidate_deck_summary_visible": notice.contains("你 8 张/对手 4 张") \
			and notice.contains("未纳入正式内容"),
		"source_topology_blocker_still_visible": blocker_text.contains("尚未完成来源地图映射"),
		"battle_start_disabled": start_was_disabled,
		"disabled_start_emitted_no_intent": start_intents_after_press == 0,
		"canonical_state_unchanged": source_hash_before == source_hash_while_open \
			and source_hash_before == source_hash_after_close,
		"isolated_save_files_unchanged": save_files_before == save_files_after,
		"screenshot_saved": screenshot_error == OK,
	}
	var report := {
		"schema": "jianghu.b01.deck_mapping_reason_capture.v1",
		"captured_date": "2026-10-09",
		"head_commit": "c318f617e5fe7cb5ab2c802292ec106800d7d7f0",
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"mapping_version": WorldSparringMapper.MAPPING_VERSION,
		"mapping_ok": mapping_ok,
		"route_ready": false,
		"visible_notice": notice,
		"visible_blockers": blocker_text,
		"checks": checks,
		"isolated_save_dir": CAPTURE_SAVE_DIR,
		"save_files_before": save_files_before,
		"save_files_after": save_files_after,
		"read_only": {
			"source_state_hash_before": source_hash_before,
			"source_state_hash_while_open": source_hash_while_open,
			"source_state_hash_after_close": source_hash_after_close,
			"unchanged": source_hash_before == source_hash_after_close,
		},
		"capture": {
			"path": "godot/reports/next_stage/b01/deck_mapping_reason_preflight_20261009.png",
			"method": "Godot game ViewportTexture after the live Main world-screen rival action opened preflight",
			"error": screenshot_error,
			"resolution": [get_viewport().get_texture().get_width(),
				get_viewport().get_texture().get_height()],
			"sha256": _sha256(SCREENSHOT_PATH),
		},
		"source_sha256": {},
		"limits": [
			"This fixed-seed automated route displays the real preflight and does not start or settle a battle.",
			"The isolated save directory is not changed; no human-input or balance claim is made.",
			"B01 world entry and B02 remain blocked pending authoritative arena geometry.",
		],
	}
	for source_path: String in SOURCE_PATHS:
		report["source_sha256"][source_path.trim_prefix("res://")] = _sha256(source_path)
	var report_file := FileAccess.open(REPORT_PATH, FileAccess.WRITE)
	if report_file == null:
		_fail("Could not write the in-game evidence report")
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	print("B01_DECK_MAPPING_REASON_CAPTURE " + JSON.stringify(report))
	if not checks.values().all(func(value: Variant) -> bool: return bool(value)):
		push_error("B01 deck mapping reason capture reported a failed check")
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
	push_error("B01 deck mapping reason capture: " + message)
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
