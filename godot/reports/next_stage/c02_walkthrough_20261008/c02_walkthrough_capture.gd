extends Node
## Capture the factory-loaded C02 battle and input-driven control-mode changes.

const OUTPUT_DIR := "res://reports/next_stage/c02_walkthrough_20261008"
const RAW_FRAMES_DIR := "user://c02_walkthrough_20261008/frames"
const SCENE_PATH := "res://labs/combat_rt_lab/demo/rt_c02_initial_auto.tscn"
const SOURCE_REVISION := "1281bebaa07dc2ca0d72f868189d37880086371"
const MOVIE_FPS := 30
const SOURCE_FILES := [
	"res://labs/combat_rt_lab/demo/rt_c02_initial_auto.tscn",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://labs/combat_rt_lab/presentation/battle_lab.tscn",
	"res://labs/combat_rt_lab/data/rt_c01_group_decisions/scenarios.json",
	"res://tests/unit/test_rt_c02_initial_auto_scene.gd",
	"res://reports/next_stage/c02_walkthrough_20261008/c02_walkthrough_capture.gd",
	"res://reports/next_stage/c02_walkthrough_20261008/c02_walkthrough_capture.tscn",
]

@export_range(1, 600, 1) var duration_seconds := 150
@export_range(1, 30, 1) var capture_fps := 12
@export var save_raw_frames := false

var _lab: Control
var _raw_frames_absolute := ""
var _frame_files: Array[String] = []
var _milestones: Array[Dictionary] = []
var _input_events: Array[Dictionary] = []
var _capture_errors: Array[String] = []
var _rounds: Array[Dictionary] = []
var _round_index := 1


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	_lab = get_node_or_null("../BattleLab") as Control
	if _lab == null or not _lab.has_method("_refresh"):
		_fail("C02 walkthrough could not find the factory-loaded battle scene")
		return
	if duration_seconds < 1 or capture_fps < 1 or capture_fps > 30:
		_fail("C02 walkthrough duration or capture rate is invalid")
		return

	if save_raw_frames:
		var raw_frames_path := ProjectSettings.globalize_path(RAW_FRAMES_DIR)
		if DirAccess.make_dir_recursive_absolute(raw_frames_path) != OK:
			_fail("C02 walkthrough could not create its temporary viewport-frame directory")
			return
		_raw_frames_absolute = raw_frames_path
	await _wait_frames(4)
	_capture_milestone("opening_auto")
	_rounds.append({"round": _round_index, "start_video_frame": 0,
		"scenario_id": "rt.scenario.c02_initial_auto", "start_state": _hero_snapshot()})

	var capture_interval: int = maxi(1, int(round(float(MOVIE_FPS) / float(capture_fps))))
	var total_frames: int = duration_seconds * MOVIE_FPS
	var round_frame := 0
	var terminal_frame := -1
	for frame_index in range(total_frames):
		await get_tree().process_frame
		var live_state := _hero_snapshot()
		var terminal_result := String(live_state.get("terminal_result", ""))
		if not terminal_result.is_empty():
			if terminal_frame < 0:
				terminal_frame = frame_index
				var completed_round: Dictionary = _rounds.back()
				completed_round["terminal_result"] = terminal_result
				completed_round["terminal_video_frame"] = frame_index
				completed_round["terminal_state"] = live_state
				_rounds[_rounds.size() - 1] = completed_round
			elif frame_index - terminal_frame >= MOVIE_FPS * 5:
				_round_index += 1
				round_frame = 0
				terminal_frame = -1
				if not await _restart_battle():
					_capture_errors.append("round %d could not restart from the factory scene" % _round_index)
					break
				_rounds.append({"round": _round_index, "start_video_frame": frame_index,
					"scenario_id": "rt.scenario.c02_initial_auto", "start_state": _hero_snapshot()})
				await _capture_milestone("round_%02d_opening_auto" % _round_index)
		else:
			if round_frame == MOVIE_FPS * 2:
				await _send_key(KEY_M, "mode_auto_to_manual")
				await _capture_milestone("round_%02d_manual_control" % _round_index)
			elif round_frame == int(round(float(MOVIE_FPS) * 3.5)):
				await _send_key(KEY_E, "target_cycle")
				await _send_key(KEY_L, "play_prepared_card")
				await _capture_milestone("round_%02d_manual_card_input" % _round_index)
			elif round_frame == MOVIE_FPS * 6:
				await _send_key(KEY_M, "mode_manual_to_assist")
				await _capture_milestone("round_%02d_assist_control" % _round_index)
			elif round_frame == MOVIE_FPS * 8:
				await _send_key(KEY_M, "mode_assist_to_auto")
				await _capture_milestone("round_%02d_auto_restored" % _round_index)
			round_frame += 1

		if save_raw_frames and frame_index % capture_interval == 0:
			var saved := await _save_video_frame(_frame_files.size())
			if not saved:
				_capture_errors.append("frame %d could not be saved" % frame_index)
				break

	var report := _build_report()
	var report_path := ProjectSettings.globalize_path(OUTPUT_DIR.path_join("capture_report.json"))
	var report_file := FileAccess.open(report_path, FileAccess.WRITE)
	if report_file == null:
		_fail("C02 walkthrough could not write its capture report")
		return
	report_file.store_string(JSON.stringify(report, "\t"))
	report_file.close()
	print("C02_WALKTHROUGH_CAPTURE " + JSON.stringify(report))
	get_tree().quit(0)


func _send_key(keycode: Key, event_name: String) -> void:
	var before := _hero_snapshot()
	var press := InputEventKey.new()
	press.keycode = keycode
	press.physical_keycode = keycode
	press.pressed = true
	Input.parse_input_event(press)
	await get_tree().process_frame
	var release := InputEventKey.new()
	release.keycode = keycode
	release.physical_keycode = keycode
	release.pressed = false
	Input.parse_input_event(release)
	await _wait_frames(2)
	var after := _hero_snapshot()
	_input_events.append({
		"round": _round_index,
		"event": event_name,
		"key": OS.get_keycode_string(keycode),
		"before": before,
		"after": after,
				"accepted_by_scene": _input_was_accepted(event_name, before, after),
	})


func _input_was_accepted(event_name: String, before: Dictionary, after: Dictionary) -> bool:
	if event_name.begins_with("mode_"):
		return before.get("control_mode", "") != after.get("control_mode", "")
	if event_name == "target_cycle":
		return before.get("target_id", "") != after.get("target_id", "")
	if event_name == "play_prepared_card":
		return int(before.get("prepared_cards", 0)) > int(after.get("prepared_cards", 0))
	return false


func _capture_milestone(milestone_name: String) -> void:
	await RenderingServer.frame_post_draw
	var image: Image = get_viewport().get_texture().get_image()
	var file_name := "c02_%s.png" % milestone_name
	var absolute_path := ProjectSettings.globalize_path(OUTPUT_DIR.path_join(file_name))
	var save_error := image.save_png(absolute_path)
	if save_error != OK:
		_capture_errors.append("milestone %s failed: %s" % [milestone_name, error_string(save_error)])
		return
	_milestones.append({
		"name": milestone_name,
		"round": _round_index,
		"file": file_name,
		"capture_frame": Engine.get_process_frames(),
		"combat_tick": _combat_tick(),
		"state": _hero_snapshot(),
		"width": image.get_width(),
		"height": image.get_height(),
	})


func _restart_battle() -> bool:
	var battle_parent := _lab.get_parent()
	_lab.queue_free()
	await get_tree().process_frame
	var packed_battle := load(SCENE_PATH) as PackedScene
	if packed_battle == null:
		return false
	_lab = packed_battle.instantiate() as Control
	if _lab == null:
		return false
	_lab.name = "BattleLab"
	_lab.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	battle_parent.add_child(_lab)
	await _wait_frames(4)
	var state := _hero_snapshot()
	return state.get("control_mode", "") == "auto" and state.get("phase", "") == "action"


func _save_video_frame(index: int) -> bool:
	await RenderingServer.frame_post_draw
	var image: Image = get_viewport().get_texture().get_image()
	if image.is_empty():
		return false
	var file_name := "frame_%05d.jpg" % index
	var save_error := image.save_jpg(_raw_frames_absolute.path_join(file_name), 0.9)
	if save_error != OK:
		return false
	_frame_files.append(file_name)
	return true


func _hero_snapshot() -> Dictionary:
	if _lab == null:
		return {}
	var state_value: Variant = _lab.get("state")
	if not (state_value is Dictionary):
		return {}
	var state: Dictionary = state_value
	var actors: Dictionary = state.get("actors", {})
	var actor: Dictionary = actors.get("hero", {})
	var actor_views_value: Variant = _lab.get("_actor_views")
	var actor_views: Dictionary = actor_views_value if actor_views_value is Dictionary else {}
	var player_view: Variant = _lab.get("player_view")
	var mode_label := _lab.get("compact_mode_label") as Label
	return {
		"control_mode": String(actor.get("control_mode", "")),
		"hero_id": String(_lab.get("_hero_id")),
		"player_actor_id": String(_lab.get("player_actor_id")),
		"target_id": String(_lab.get("_target_id")),
		"player_view_bound_to_hero": actor_views.get("hero") == player_view,
		"compact_mode_label": mode_label.text if mode_label != null else "missing",
		"compact_mode_visible": mode_label != null and mode_label.is_visible_in_tree(),
		"phase": String(state.get("phase", "")),
		"combat_tick": int(state.get("combat_tick", -1)),
		"hero_hp": int(actor.get("stats", {}).get("hp", -1)),
		"terminal_result": String(state.get("terminal_result", "")),
		"prepared_cards": actor.get("deck_state", {}).get("prepared", []).size(),
	}


func _combat_tick() -> int:
	return int(_hero_snapshot().get("combat_tick", -1))


func _build_report() -> Dictionary:
	var hashes: Dictionary = {}
	for resource_path: String in SOURCE_FILES:
		var absolute_path := ProjectSettings.globalize_path(resource_path)
		if FileAccess.file_exists(absolute_path):
			hashes[resource_path.trim_prefix("res://")] = FileAccess.get_sha256(absolute_path)
	return {
		"schema_version": 1,
		"evidence_type": "godot_viewport_c02_mode_cycle_walkthrough",
		"source_revision": SOURCE_REVISION,
		"engine_version": Engine.get_version_info().get("string", "unknown"),
		"scene": SCENE_PATH,
		"scenario_id": "rt.scenario.c02_initial_auto",
		"capture_method": "Godot Movie Maker at fixed 30 fps plus in-game ViewportTexture milestone captures; no desktop capture",
		"input_route": "synthetic InputEventKey events parsed by Godot and handled by BattleSession",
		"engine_time_scale": Engine.time_scale,
		"viewport_resolution": [get_viewport().size.x, get_viewport().size.y],
		"duration_seconds": duration_seconds,
		"movie_fps": MOVIE_FPS,
		"movie_frame_target": duration_seconds * MOVIE_FPS,
		"capture_fps": capture_fps,
		"raw_frames_saved": save_raw_frames,
		"raw_frames_directory": _raw_frames_absolute,
		"raw_frame_count": _frame_files.size(),
		"raw_frame_pattern": "frame_%05d.jpg",
		"mode_and_action_inputs": _input_events.duplicate(true),
		"milestones": _milestones.duplicate(true),
		"rounds": _rounds.duplicate(true),
		"source_sha256": hashes,
		"capture_errors": _capture_errors.duplicate(),
		"limits": [
			"Inputs are scripted through Godot's input queue and are not an independent human or controller playtest.",
			"This is an isolated C02 lab scenario, not a production world battle or balance result.",
			"AC-39 through AC-41 retain their separate deterministic regression evidence.",
		],
	}


func _wait_frames(frame_count: int) -> void:
	for _index in range(frame_count):
		await get_tree().process_frame


func _fail(message: String) -> void:
	push_error(message)
	_capture_errors.append(message)
	get_tree().quit(1)
