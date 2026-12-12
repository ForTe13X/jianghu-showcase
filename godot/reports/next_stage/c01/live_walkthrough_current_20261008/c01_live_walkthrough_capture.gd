extends Control
## Records a continuous current-source C01 viewport route from the isolated lab scene.
## UI choices use the scene's real controls and callbacks; gameplay inputs enter via InputMap.

const C01_SCENE: PackedScene = preload("res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn")
const MOVIE_USER_DIR := "user://c01_live_walkthrough_current_20261008"
const MOVIE_FILENAME := "c01_live_walkthrough_current_20261008_v2.avi"
const RUN_REPORT_PATH := "res://reports/next_stage/c01/live_walkthrough_current_20261008/capture_run.json"
const MILESTONE_DIR := "res://reports/next_stage/c01/live_walkthrough_current_20261008/milestones"
const CAPTURE_SECONDS := 135.0
const CAPTURE_FPS := 30
const CONTROL_INTERVAL_SECONDS := 1.4

var battle_lab: Control
var _capture_active := false
var _capture_started_frame := 0
var _frame_count := 0
var _round_index := 0
var _terminal_count := 0
var _order_issued_this_round := false
var _next_control_frame := 0
var _next_target_frame := 0
var _next_timeline_frame := 0
var _errors: Array[String] = []
var _events: Array[Dictionary] = []
var _milestones: Array[Dictionary] = []
var _round_summaries: Array[Dictionary] = []


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	Engine.time_scale = 1.0
	var movie_absolute := ProjectSettings.globalize_path(MOVIE_USER_DIR)
	var mkdir_error := DirAccess.make_dir_recursive_absolute(movie_absolute)
	if mkdir_error != OK:
		_fail("could not create Godot Movie Maker output directory: %s (%d)" % [movie_absolute, mkdir_error])
	var milestone_absolute := ProjectSettings.globalize_path(MILESTONE_DIR)
	mkdir_error = DirAccess.make_dir_recursive_absolute(milestone_absolute)
	if mkdir_error != OK:
		_fail("could not create milestone directory: %s (%d)" % [milestone_absolute, mkdir_error])
	await get_tree().process_frame
	await get_tree().process_frame
	await _spawn_battle("initial isolated C01 lab fixture")
	await get_tree().create_timer(0.6).timeout
	if not _has_state() or String(_state().get("phase", "")) != "draft":
		_fail("initial C01 fixture did not enter the expected draft phase")
		_finish_capture()
		return
	_capture_started_frame = Engine.get_process_frames()
	_next_timeline_frame = _capture_started_frame + CAPTURE_FPS * 5
	_next_control_frame = _capture_started_frame + CAPTURE_FPS * 4
	_next_target_frame = _capture_started_frame + CAPTURE_FPS * 9
	_capture_active = true
	_record_event("capture_started", "Normal-speed continuous capture began at the opening draft.")
	_save_milestone("01_opening_draft.png", "Opening C01 draft before scripted selection")
	await get_tree().create_timer(2.0).timeout
	if not await _select_and_confirm_draft("opening"):
		_finish_capture()
		return
	while _elapsed_seconds() < CAPTURE_SECONDS and _capture_active and _errors.is_empty():
		if not _has_state():
			_fail("live C01 session disappeared during capture")
			break
		var current_state := _state()
		if not String(current_state.get("terminal_result", "")).is_empty():
			await _handle_terminal()
			continue
		if String(current_state.get("phase", "")) == "draft":
			if not await _select_and_confirm_draft("periodic"):
				break
			continue
		var now_frame := Engine.get_process_frames()
		if not _order_issued_this_round and _elapsed_seconds() >= 3.5:
			await _issue_focus_order()
		elif now_frame >= _next_target_frame:
			await _cycle_target_once()
			_next_target_frame = Engine.get_process_frames() + CAPTURE_FPS * 9
		elif now_frame >= _next_control_frame:
			await _drive_hero_once()
			_next_control_frame = Engine.get_process_frames() + int(CONTROL_INTERVAL_SECONDS * float(CAPTURE_FPS))
		if Engine.get_process_frames() >= _next_timeline_frame:
			_record_event("live_state_sample", "Periodic current battle readback.")
			_next_timeline_frame = Engine.get_process_frames() + CAPTURE_FPS * 5
		await get_tree().create_timer(0.12).timeout
	_record_event("capture_stopped", "Capture window ended; engine time scale remained 1.0.")
	_save_milestone("99_final_state.png", "Final captured C01 state")
	_finish_capture()


func _process(_delta: float) -> void:
	if not _capture_active:
		return
	_frame_count = maxi(0, Engine.get_process_frames() - _capture_started_frame)


func _spawn_battle(reason: String) -> void:
	if is_instance_valid(battle_lab):
		battle_lab.queue_free()
		await get_tree().process_frame
	battle_lab = C01_SCENE.instantiate() as Control
	battle_lab.name = "BattleLab"
	add_child(battle_lab)
	battle_lab.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	await get_tree().process_frame
	await get_tree().process_frame
	_round_index += 1
	_order_issued_this_round = false
	_record_event("fresh_fixture_started", reason)
	if not _has_state():
		_fail("fresh C01 fixture has no battle state")


func _select_and_confirm_draft(kind: String) -> bool:
	if not _has_state() or String(_state().get("phase", "")) != "draft":
		return false
	var pending: Array = _state().get("draft_pending_actors", [])
	if not pending.has("hero"):
		_fail("draft opened without a pending player draft")
		return false
	var panel := battle_lab.get("draft_panel") as Control
	if panel == null:
		_fail("C01 session has no live draft panel")
		return false
	var candidates: Array = panel.get("candidate_instances")
	if candidates.size() < 3:
		_fail("draft offered fewer than three cards: %d" % candidates.size())
		return false
	for index in range(3):
		var instance_id := String(candidates[index])
		var toggle := panel.call("candidate_control", instance_id, "toggle") as BaseButton
		if toggle == null:
			_fail("draft candidate control missing for %s" % instance_id)
			return false
		var selected_now: Array = panel.get("selected_instances")
		if not selected_now.has(instance_id):
			toggle.button_pressed = true
			selected_now = panel.get("selected_instances")
			if not selected_now.has(instance_id):
				toggle.toggled.emit(true)
			await get_tree().process_frame
		selected_now = panel.get("selected_instances")
		if not selected_now.has(instance_id):
			_fail("draft UI did not retain selection for %s" % instance_id)
			return false
	var selected: Array = panel.get("selected_instances")
	if selected.size() != 3:
		_fail("draft UI retained %d cards instead of three" % selected.size())
		return false
	_save_milestone("%02d_%s_draft_selected.png" % [_round_index, kind],
		"Three C01 offers selected through live draft controls")
	var confirm_button := panel.get("_confirm") as Button
	if confirm_button == null or confirm_button.disabled:
		_fail("live draft confirm control is missing or disabled")
		return false
	confirm_button.pressed.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	if String(_state().get("phase", "")) != "action":
		_fail("draft confirmation did not transition the canonical C01 session to action")
		return false
	_record_event("draft_confirmed", "%s draft committed three cards through RtDraftPanel and BattleSession." % kind)
	if kind == "opening":
		_save_milestone("01_action_start.png", "Action phase after the opening three-card draft")
	return true


func _issue_focus_order() -> void:
	var orders_button := battle_lab.get_node_or_null("%CompactOrders") as Button
	var board_button := battle_lab.get_node_or_null("%CompactBoard") as Button
	var orders := battle_lab.get("party_orders") as Control
	if orders_button == null or board_button == null or orders == null:
		_fail("C01 live party-order controls are unavailable")
		return
	orders_button.pressed.emit()
	await get_tree().process_frame
	_save_milestone("%02d_party_orders_open.png" % _round_index,
		"Live companion-order panel opened")
	var order_picker := orders.get("order_picker") as OptionButton
	var target_picker := orders.get("target_picker") as OptionButton
	var issue_button := orders.get("issue_button") as Button
	if order_picker == null or target_picker == null or issue_button == null:
		_fail("C01 party-order widgets are incomplete")
		return
	var focus_index := -1
	for index in range(order_picker.item_count):
		if String(order_picker.get_item_metadata(index)) == "focus_target":
			focus_index = index
			break
	if focus_index < 0:
		_fail("Focus order is not present in the current C01 controls")
		return
	order_picker.select(focus_index)
	order_picker.item_selected.emit(focus_index)
	await get_tree().process_frame
	var netter_index := -1
	for index in range(target_picker.item_count):
		if String(target_picker.get_item_metadata(index)) == "netter":
			netter_index = index
			break
	if netter_index < 0:
		_fail("netter is absent from the live Focus target options")
		return
	target_picker.select(netter_index)
	_save_milestone("%02d_focus_netter_ready.png" % _round_index,
		"Focus order is aimed at the netter")
	issue_button.pressed.emit()
	await get_tree().process_frame
	var actors: Dictionary = _state().get("actors", {})
	var companion: Dictionary = actors.get("companion", {})
	var order := String(companion.get("party_order_kind", ""))
	var target := String(companion.get("party_order_target_id", companion.get("party_order_target", "")))
	if order != "focus_target" or target != "netter":
		_fail("issued Focus order readback mismatch: %s -> %s" % [order, target])
		return
	_order_issued_this_round = true
	_record_event("focus_order_committed", "Live order controls committed companion Focus on netter.")
	_save_milestone("%02d_focus_netter_issued.png" % _round_index,
		"Canonical companion order is Focus on netter")
	board_button.pressed.emit()
	await get_tree().process_frame
	get_viewport().gui_release_focus()


func _drive_hero_once() -> void:
	if not _has_state() or String(_state().get("phase", "")) != "action":
		return
	get_viewport().gui_release_focus()
	var actors: Dictionary = _state().get("actors", {})
	var hero: Dictionary = actors.get("hero", {})
	if hero.is_empty() or bool(hero.get("is_moving", false)) or bool(hero.get("is_downed", false)):
		return
	var action_name := ""
	var x := int(hero.get("cell_x", -1))
	var y := int(hero.get("cell_y", -1))
	if y < 4:
		action_name = "rt08_down"
	elif x < 6:
		action_name = "rt08_right"
	elif y < 5:
		action_name = "rt08_down"
	else:
		var prepared: Array = hero.get("deck_state", {}).get("prepared", [])
		action_name = "rt08_play" if not prepared.is_empty() else "rt08_attack"
	var old_sequence := int(hero.get("last_command_seq", 0))
	await _tap_action(action_name)
	var updated_hero: Dictionary = _state().get("actors", {}).get("hero", {})
	var new_sequence := int(updated_hero.get("last_command_seq", old_sequence))
	var accepted := new_sequence > old_sequence
	_record_event("gameplay_input", "%s input %s; reducer command sequence %s." % [
		"accepted" if accepted else "not observed as a new command", action_name, str(new_sequence)])
	if accepted and action_name in ["rt08_play", "rt08_attack"]:
		_save_milestone("%02d_combat_action_%04d.png" % [_round_index,
			int(_state().get("combat_tick", 0))], "C01 combat after a recorded player attack input")


func _cycle_target_once() -> void:
	if not _has_state() or String(_state().get("phase", "")) != "action":
		return
	get_viewport().gui_release_focus()
	var old_target := String(battle_lab.get("_target_id"))
	await _tap_action("rt08_target_next")
	var new_target := String(battle_lab.get("_target_id"))
	_record_event("target_cycle_input", "Target-next input changed local target from %s to %s." % [old_target, new_target])


func _tap_action(action_name: String) -> void:
	Input.action_press(action_name)
	await get_tree().create_timer(0.06).timeout
	Input.action_release(action_name)
	await get_tree().create_timer(0.08).timeout


func _handle_terminal() -> void:
	var terminal := String(_state().get("terminal_result", ""))
	_terminal_count += 1
	_round_summaries.append(_state_summary())
	_record_event("isolated_fixture_terminal", "C01 lab fixture ended with %s; no world settlement is invoked." % terminal)
	_save_milestone("%02d_terminal_%s.png" % [_round_index, terminal],
		"Terminal result in the isolated C01 fixture")
	await get_tree().create_timer(2.4).timeout
	await _spawn_battle("capture-only reset after terminal; fresh isolated C01 fixture")
	await get_tree().create_timer(0.7).timeout
	if String(_state().get("phase", "")) == "draft":
		if not await _select_and_confirm_draft("fresh_fixture"):
			_capture_active = false
	else:
		_fail("fresh isolated C01 fixture did not enter draft after capture-only reset")


func _save_milestone(filename: String, caption: String) -> void:
	var image := get_viewport().get_texture().get_image()
	var path := "%s/%s" % [MILESTONE_DIR, filename]
	var save_error := image.save_png(path)
	if save_error != OK:
		_fail("failed to save milestone %s: %d" % [filename, save_error])
		return
	_milestones.append({"file": path, "caption": caption,
		"width": image.get_width(), "height": image.get_height(),
		"elapsed_seconds": _elapsed_seconds()})


func _record_event(kind: String, description: String) -> void:
	_events.append({"elapsed_seconds": _elapsed_seconds(), "kind": kind,
		"description": description, "state": _state_summary()})


func _state_summary() -> Dictionary:
	if not _has_state():
		return {}
	var state := _state()
	var actors: Dictionary = state.get("actors", {})
	var summary_actors: Dictionary = {}
	for actor_id_value in ["hero", "companion", "blade", "archer", "netter"]:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = actors.get(actor_id, {})
		if actor.is_empty():
			continue
		var deck_state: Dictionary = actor.get("deck_state", {})
		var prepared_cards: Array = deck_state.get("prepared", [])
		var stats: Dictionary = actor.get("stats", {})
		summary_actors[actor_id] = {
			"hp": int(stats.get("hp", 0)),
			"hp_max": int(stats.get("hp_max", 0)),
			"cell": [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))],
			"downed": bool(actor.get("is_downed", false)),
			"moving": bool(actor.get("is_moving", false)),
			"action_phase": String(actor.get("action_phase", "")),
			"prepared_count": prepared_cards.size(),
			"party_order": String(actor.get("party_order_kind", "")),
			"party_order_target": String(actor.get("party_order_target_id",
				actor.get("party_order_target", "")))
		}
	return {"round": _round_index, "battle_id": String(state.get("battle_id", "")),
		"combat_tick": int(state.get("combat_tick", 0)), "phase": String(state.get("phase", "")),
		"terminal_result": String(state.get("terminal_result", "")), "actors": summary_actors}


func _state() -> Dictionary:
	if not is_instance_valid(battle_lab):
		return {}
	var value: Variant = battle_lab.get("state")
	return value if typeof(value) == TYPE_DICTIONARY else {}


func _has_state() -> bool:
	return not _state().is_empty()


func _elapsed_seconds() -> float:
	if _capture_started_frame <= 0:
		return 0.0
	return maxf(0.0, float(_frame_count) / float(CAPTURE_FPS))


func _fail(message: String) -> void:
	_errors.append(message)
	push_error("C01 walkthrough capture: " + message)


func _finish_capture() -> void:
	_capture_active = false
	Engine.time_scale = 1.0
	if _capture_started_frame > 0:
		_round_summaries.append(_state_summary())
	var report := {
		"schema_version": 1,
		"evidence_type": "godot_viewport_continuous_current_source_c01_interactive_capture",
		"capture_target_seconds": CAPTURE_SECONDS,
		"capture_elapsed_seconds": _elapsed_seconds(),
		"capture_fps_target": CAPTURE_FPS,
		"frame_count": _frame_count,
		"movie_writer": {"method": "Godot Movie Maker --write-movie", "fixed_fps": CAPTURE_FPS,
			"startup_frames_before_opening_draft": _capture_started_frame,
			"temporary_output": MOVIE_USER_DIR + "/" + MOVIE_FILENAME},
		"logical_viewport_resolution": [get_viewport_rect().size.x, get_viewport_rect().size.y],
		"requested_movie_resolution": [1280, 720],
		"scene": "res://reports/next_stage/c01/live_walkthrough_current_20261008/c01_live_walkthrough_capture.tscn",
		"battle_scene": "res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn",
		"scenario_id": "rt.scenario.rt10_2v3",
		"input": {"method": "scene-owned scripted controls; live RtDraftPanel/party-order signals and InputMap actions",
			"synthetic": true, "ordinary_os_input": false, "engine_time_scale": Engine.time_scale,
			"canonical_world_state_touched": false, "settlement_or_rewards": false},
		"round_count": _round_index,
		"terminal_count": _terminal_count,
		"milestones": _milestones,
		"events": _events,
		"round_summaries": _round_summaries,
		"errors": _errors,
		"limitations": [
			"Automated synthetic interaction is not ordinary-input or independent human-playtest evidence.",
			"The route uses the isolated C01 2v3 lab fixture and does not enter a world battle or settle rewards.",
			"Repeated rounds after terminal are capture-only fresh lab fixtures, not retries of a canonical battle.",
			"This capture does not establish balance or clear the held B01 source-geometry gate."
		]
	}
	var file := FileAccess.open(RUN_REPORT_PATH, FileAccess.WRITE)
	if file == null:
		push_error("C01 walkthrough capture: unable to write run report: " + RUN_REPORT_PATH)
		return
	file.store_string(JSON.stringify(report, "\t") + "\n")
	file.close()
	print("C01_WALKTHROUGH_CAPTURE_RUN " + JSON.stringify({
		"report": RUN_REPORT_PATH,
		"frame_count": _frame_count,
		"elapsed_seconds": _elapsed_seconds(),
		"round_count": _round_index,
		"terminal_count": _terminal_count,
		"errors": _errors
	}))
	await get_tree().process_frame
	get_tree().quit(0)
