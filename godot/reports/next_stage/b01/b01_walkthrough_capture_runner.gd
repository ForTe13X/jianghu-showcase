extends Node

const DUEL_SCENE_PATH := "res://game/battle/b01_world_sparring_duel_control_playtest.tscn"
const OUTPUT_DIR := "user://b01_walkthrough_rounds_final_20261007"
const PLAYER_ID := "world_player"
const CAPTURE_FPS := 10
const DURATION_SECONDS := 135
const RESULT_HOLD_FRAMES := 20

var _game: Control
var _output_path := ""
var _frames_path := ""
var _events: Array[Dictionary] = []
var _failures: Array[String] = []
var _handling_input := false
var _next_play_tick := 0
var _round_index := 0
var _result_hold_frames := -1


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	get_tree().paused = false
	Engine.max_fps = 60
	Engine.time_scale = 1.0
	call_deferred("_run_walkthrough")


func _run_walkthrough() -> void:
	_output_path = ProjectSettings.globalize_path(OUTPUT_DIR)
	_frames_path = _output_path.path_join("frames")
	var error := DirAccess.make_dir_recursive_absolute(_frames_path)
	if error != OK:
		_failures.append("Could not create frame directory: %s (error %d)" % [_frames_path, error])
		_finish(0)
		return

	var frame_total := DURATION_SECONDS * CAPTURE_FPS
	for frame_index: int in range(frame_total):
		if frame_index > 0:
			await get_tree().create_timer(1.0 / float(CAPTURE_FPS)).timeout
		await get_tree().process_frame
		if _game == null:
			if not await _start_duel():
				break
		var state: Dictionary = _game.get("state")
		if String(state.get("terminal_result", "")) != "":
			if _result_hold_frames < 0:
				_result_hold_frames = RESULT_HOLD_FRAMES
				_events.append({
					"kind": "round_result",
					"round": _round_index + 1,
					"tick": int(state.get("combat_tick", 0)),
					"result": String(state.get("terminal_result", "")),
					"player_hp": int(state.get("actors", {}).get(PLAYER_ID, {}).get("stats", {}).get("hp", 0)),
					"rival_hp": int(state.get("actors", {}).get("rival", {}).get("stats", {}).get("hp", 0)),
				})
			_result_hold_frames -= 1
			if _result_hold_frames <= 0:
				_game.queue_free()
				_game = null
				_round_index += 1
				_result_hold_frames = -1
				_next_play_tick = 0
		else:
			await _drive_regular_ui()
		var frame := get_viewport().get_texture().get_image()
		var frame_path := _frames_path.path_join("frame_%05d.png" % frame_index)
		error = frame.save_png(frame_path)
		if error != OK:
			_failures.append("Failed to save frame %d (error %d)" % [frame_index, error])
			break
		if frame_index % CAPTURE_FPS == 0:
			_write_progress(frame_index + 1, frame_total)

	_write_progress(frame_total, frame_total)
	_finish(frame_total)


func _start_duel() -> bool:
	var packed_scene := load(DUEL_SCENE_PATH) as PackedScene
	if packed_scene == null:
		_failures.append("Could not load detached B01 scene: %s" % DUEL_SCENE_PATH)
		return false
	_game = packed_scene.instantiate() as Control
	if _game == null:
		_failures.append("Detached B01 scene root is not a Control node.")
		return false
	add_child(_game)
	await get_tree().process_frame
	await get_tree().process_frame
	_game.call("_set_pause_reason", "focus_lost", false)
	_events.append({"kind": "round_start", "round": _round_index + 1})
	return true


func _drive_regular_ui() -> void:
	if _handling_input or _game == null:
		return
	# The editor launches the game on a virtual display. Clear only the
	# presentation focus-pause reason so this detached capture can run off-screen.
	_game.call("_set_pause_reason", "focus_lost", false)
	var state: Dictionary = _game.get("state")
	if state.is_empty():
		return
	if String(state.get("phase", "")) == "draft" \
			and state.get("draft_pending_actors", []).has(PLAYER_ID):
		_handling_input = true
		await _select_draft_through_ui(state)
		_handling_input = false
		return
	if String(state.get("phase", "")) != "action":
		return
	var actors: Dictionary = state.get("actors", {})
	var player: Dictionary = actors.get(PLAYER_ID, {})
	var tick := int(state.get("combat_tick", 0))
	var deck: Dictionary = player.get("deck_state", {})
	var prepared: Array = deck.get("prepared", [])
	if prepared.is_empty() or tick < _next_play_tick:
		return
	if String(player.get("action_phase", "idle")) != "idle":
		return
	if int(player.get("action_delay_until_tick", 0)) > tick \
			or int(player.get("hard_cc_until_tick", 0)) > tick:
		return
	var compact_play := _game.get_node_or_null("Margin/Layout/CompactBar/CompactPlay") as Button
	if compact_play == null or compact_play.disabled or not compact_play.is_visible_in_tree():
		return
	_handling_input = true
	var card_id := String(prepared[0])
	compact_play.pressed.emit()
	await get_tree().process_frame
	_next_play_tick = tick + 6
	var after_state: Dictionary = _game.get("state")
	var after_player: Dictionary = after_state.get("actors", {}).get(PLAYER_ID, {})
	if String(after_player.get("action_phase", "idle")) != "idle":
		_events.append({"kind": "play_prepared", "round": _round_index + 1, "tick": tick, "card_instance_id": card_id})
	_handling_input = false


func _select_draft_through_ui(state: Dictionary) -> void:
	var player: Dictionary = state.get("actors", {}).get(PLAYER_ID, {})
	var deck: Dictionary = player.get("deck_state", {})
	var candidates: Array = deck.get("candidates", [])
	var skill_by_instance: Dictionary = deck.get("skill_by_instance", {})
	var selected: Array[String] = []
	var priority_pool := [
		"rt.skill.world_candidate_hantan_zhang",
		"rt.skill.world_candidate_leiyin_quan",
		"rt.skill.world_candidate_pofeng_dao",
		"rt.skill.world_candidate_hengsao_qianjun",
		"rt.skill.world_candidate_liuye_feidao",
	]
	var priority: Array[String] = []
	var rotation := (_round_index * 2) % priority_pool.size()
	for offset: int in range(priority_pool.size()):
		priority.append(String(priority_pool[(offset + rotation) % priority_pool.size()]))
	for skill_id: String in priority:
		for candidate_value: Variant in candidates:
			var candidate_id := String(candidate_value)
			if String(skill_by_instance.get(candidate_id, "")) == skill_id \
					and not selected.has(candidate_id):
				selected.append(candidate_id)
				break
		if selected.size() >= mini(3, candidates.size()):
			break
	for candidate_value: Variant in candidates:
		if selected.size() >= mini(3, candidates.size()):
			break
		var candidate_id := String(candidate_value)
		if not selected.has(candidate_id):
			selected.append(candidate_id)

	var draft_panel := _game.get_node_or_null(
		"Margin/Layout/MainRow/ActorScroll/ActorColumn/DraftPanel") as Control
	if draft_panel == null:
		_failures.append("Draft panel was not available for the regular UI input.")
		return
	for candidate_id: String in selected:
		var toggle := draft_panel.call("candidate_control", candidate_id, "toggle") as CheckButton
		if toggle == null:
			_failures.append("Draft offer control missing for %s." % candidate_id)
			continue
		toggle.set_pressed_no_signal(true)
		draft_panel.call("_toggle_selection", true, candidate_id)
		await get_tree().process_frame
	var before_tick := int(state.get("combat_tick", 0))
	draft_panel.call("_confirm_selection")
	await get_tree().process_frame
	var after_state: Dictionary = _game.get("state")
	if String(after_state.get("phase", "")) == "action":
		_events.append({"kind": "draft_commit", "round": _round_index + 1, "tick": before_tick, "card_instance_ids": selected})
	else:
		_failures.append("Draft confirmation did not reach the action phase at tick %d." % before_tick)


func _write_progress(done: int, total: int) -> void:
	var state: Dictionary = _game.get("state") if _game != null else {}
	var payload := {
		"frames_written": done,
		"frame_total": total,
		"combat_tick": int(state.get("combat_tick", 0)),
		"phase": String(state.get("phase", "")),
		"events": _events.size(),
		"failures": _failures,
	}
	var file := FileAccess.open(_output_path.path_join("progress.json"), FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify(payload, "\t") + "\n")


func _finish(frame_count: int) -> void:
	var state: Dictionary = _game.get("state") if _game != null else {}
	var actors: Dictionary = state.get("actors", {})
	var player: Dictionary = actors.get(PLAYER_ID, {})
	var rival: Dictionary = actors.get("rival", {})
	var payload := {
		"scene": DUEL_SCENE_PATH,
		"duration_seconds": float(frame_count) / float(CAPTURE_FPS),
		"capture_fps": CAPTURE_FPS,
		"frame_count": frame_count,
		"resolution": [1280, 720],
		"rounds_started": _round_index + (1 if _game != null else 0),
		"events": _events,
		"failures": _failures,
		"final_state": {
			"combat_tick": int(state.get("combat_tick", 0)),
			"phase": String(state.get("phase", "")),
			"terminal_result": String(state.get("terminal_result", "")),
			"world_player_hp": int(player.get("stats", {}).get("hp", 0)),
			"rival_hp": int(rival.get("stats", {}).get("hp", 0)),
		},
	}
	var file := FileAccess.open(_output_path.path_join("runtime_trace.json"), FileAccess.WRITE)
	if file != null:
		file.store_string(JSON.stringify(payload, "\t") + "\n")
	get_tree().quit(0 if _failures.is_empty() else 1)
