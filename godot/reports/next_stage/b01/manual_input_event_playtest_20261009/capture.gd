extends Control
## Injects UI/key events inside Godot and captures the detached BattleLab viewport.

const CAPTURE_DIR := "res://reports/next_stage/b01/manual_input_event_playtest_20261009"
const REPORT_PATH := CAPTURE_DIR + "/capture_report.json"
const PLAYER_ID := "world_player"
const BOSS_ID := "world_boss_jingang"
const SCENARIO_ID := "rt.scenario.b01_jingang_leiyin_candidate_v1"
const BATTLE_ID := "rt.battle.b01_jingang_leiyin_manual_playtest"
const LEIYIN_SKILL_ID := "rt.skill.world_candidate_leiyin_quan"
const SOURCE_PATHS: Array[String] = [
	"res://reports/next_stage/b01/manual_input_event_playtest_20261009/capture.gd",
	"res://reports/next_stage/b01/manual_input_event_playtest_20261009/capture.tscn",
	"res://labs/combat_rt_lab/demo/rt_b01_jingang_leiyin_manual_playtest.tscn",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://labs/combat_rt_lab/presentation/draft_panel.gd",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_jingang_leiyin_candidate_v1/scenarios.json",
]

@onready var session := $Playtest as RtBattleSession

var _inputs: Array[Dictionary] = []
var _frames: Array[Dictionary] = []


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(CAPTURE_DIR))
	await get_tree().process_frame
	await get_tree().process_frame
	if session == null or session.state.is_empty():
		_finish({"success": false, "errors": ["detached manual BattleLab did not initialize"]})
		return
	if String(session.state.get("scenario_id", "")) != SCENARIO_ID \
			or String(session.state.get("battle_id", "")) != BATTLE_ID \
			or String(session.state.get("phase", "")) != "draft":
		_finish({"success": false, "errors": ["fixed-seed candidate did not open in the player draft phase"]})
		return
	if not await _capture_frame("01_opening_draft"):
		return

	var player: Dictionary = session.state["actors"][PLAYER_ID]
	var deck_state: Dictionary = player["deck_state"]
	var skill_by_instance: Dictionary = deck_state["skill_by_instance"]
	var leiyin_card_id := ""
	for candidate_value in deck_state["candidates"]:
		var instance_id := String(candidate_value)
		if String(skill_by_instance.get(instance_id, "")) == LEIYIN_SKILL_ID:
			leiyin_card_id = instance_id
			break
	if leiyin_card_id.is_empty():
		_finish({"success": false, "errors": ["seed 71905 did not offer a Leiyin card"]})
		return
	var toggle := session.draft_panel.candidate_control(leiyin_card_id, "toggle")
	if toggle == null:
		_finish({"success": false, "errors": ["offered Leiyin card has no visible selection control"]})
		return
	await _click_control(toggle, "select Leiyin card")
	if not session.draft_panel.selected_instances.has(leiyin_card_id):
		_finish({"success": false, "errors": ["Godot UI did not select the Leiyin offer after mouse input"]})
		return
	if not await _capture_frame("02_leiyin_selected"):
		return

	var confirm: Button = session.draft_panel._confirm
	await _click_control(confirm, "confirm draft")
	if String(session.state.get("phase", "")) != "action":
		_finish({"success": false, "errors": ["draft confirmation did not enter the action phase"]})
		return
	if not await _capture_frame("03_action_ready"):
		return

	if session.compact_play.disabled or not session.compact_play.is_visible_in_tree():
		_finish({"success": false, "errors": ["prepared-card play button is not enabled in the action phase"]})
		return
	_inputs.append({"kind": "play_button_state_before",
		"compact_mode": session._compact,
		"disabled": session.compact_play.disabled,
		"prepared": session.state["actors"][PLAYER_ID]["deck_state"]["prepared"].duplicate(),
		"play_signal_connected": session.compact_play.pressed.is_connected(
			Callable(session, "_on_compact_play"))})
	await _click_control(session.compact_play, "play prepared Leiyin")
	var player_after_play: Dictionary = session.state["actors"][PLAYER_ID]
	_inputs.append({"kind": "play_button_state_after",
		"combat_tick": int(session.state.get("combat_tick", -1)),
		"compact_mode": session._compact,
		"prepared": player_after_play["deck_state"]["prepared"].duplicate(),
		"action_phase": String(player_after_play.get("action_phase", "")),
		"action_start_tick": int(player_after_play.get("action_start_tick", -1)),
		"action_windup_ticks": int(player_after_play.get("action_windup_ticks", 0)),
		"qi": int(player_after_play["stats"].get("qi", -1))})
	var leiyin_started := false
	for _frame_index in 180:
		await get_tree().process_frame
		player = session.state["actors"][PLAYER_ID]
		if String(player.get("action_phase", "idle")) != "idle" \
				and int(player.get("action_start_tick", -1)) >= 0 \
				and int(player.get("action_windup_ticks", 0)) == 14 \
				and int(player["stats"].get("qi", -1)) == 50 \
				and not player["deck_state"]["prepared"].has(leiyin_card_id):
			leiyin_started = true
			break
		if not String(session.state.get("terminal_result", "")).is_empty():
			break
	if not leiyin_started:
		_finish({"success": false, "errors": ["play button click did not start the prepared Leiyin card"]})
		return
	if not await _capture_frame("04_leiyin_windup"):
		return

	player = session.state["actors"][PLAYER_ID]
	var expected_release_tick := int(player.get("action_start_tick", 0)) \
		+ int(player.get("action_windup_ticks", 0))
	for _frame_index in 240:
		await get_tree().process_frame
		if int(session.state.get("combat_tick", 0)) >= expected_release_tick + 1:
			break
	if int(session.state.get("combat_tick", 0)) < expected_release_tick + 1:
		_finish({"success": false, "errors": ["live session did not reach Leiyin's contact tick"]})
		return
	if not await _capture_frame("05_leiyin_contact"):
		return

	for _frame_index in 360:
		await get_tree().process_frame
		if int(session.state.get("combat_tick", 0)) >= 30 \
				or not String(session.state.get("terminal_result", "")).is_empty():
			break
	if int(session.state.get("combat_tick", 0)) < 30:
		_finish({"success": false, "errors": ["live session did not reach tick 30"]})
		return
	var state_at_tick_30: Dictionary = _actor_snapshot(session.state["actors"][PLAYER_ID],
		session.state["actors"][BOSS_ID], session.state)
	for _frame_index in 120:
		await get_tree().process_frame
		if int(session.state.get("combat_tick", 0)) >= 31 \
				or not String(session.state.get("terminal_result", "")).is_empty():
			break
	if int(session.state.get("combat_tick", 0)) < 31:
		_finish({"success": false, "errors": ["live session did not apply the tick-30 source-turn effects"]})
		return
	var state_at_tick_31: Dictionary = _actor_snapshot(session.state["actors"][PLAYER_ID],
		session.state["actors"][BOSS_ID], session.state)
	if int(state_at_tick_30["player"]["qi"]) != 50 \
			or int(state_at_tick_31["player"]["qi"]) != 56 \
			or int(state_at_tick_30["jingang"]["qi"]) != 16 \
			or int(state_at_tick_31["jingang"]["qi"]) != 20 \
			or int(state_at_tick_30["jingang"]["control_toughness_meter"]) != 40 \
			or int(state_at_tick_31["jingang"]["control_toughness_meter"]) != 25:
		_finish({"success": false, "errors": ["live tick-30 boundary effects differ from the selected source-turn candidate"],
			"state_at_tick_30": state_at_tick_30, "state_at_tick_31": state_at_tick_31})
		return
	if not await _capture_frame("06_post_source_turn_boundary"):
		return
	var final_player: Dictionary = session.state["actors"][PLAYER_ID]
	var final_boss: Dictionary = session.state["actors"][BOSS_ID]
	_finish({
		"success": true,
		"candidate_only": true,
		"capture_method": "Godot live viewport Image saved from ViewportTexture",
		"input_method": "Input.parse_input_event injected inside the Godot scene tree",
		"human_input": false,
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"seed": 71905,
		"godot_version": Engine.get_version_info().get("string", "unknown"),
		"source_turn_ticks": 30,
		"source_turn_boundary": {
			"effect_tick": 30,
			"state_before_step": state_at_tick_30,
			"state_after_step": state_at_tick_31,
		},
		"leiyin_card_instance_id": leiyin_card_id,
		"inputs": _inputs,
		"frames": _frames,
		"final_state": _actor_snapshot(final_player, final_boss, session.state),
		"source_sha256": _source_hashes(),
		"limitations": [
			"The route is scripted Godot input, not ordinary human keyboard or controller input.",
			"The detached arena is an open 3x3 board; authoritative portal endpoints and inner-wall geometry remain unresolved.",
			"This is a short input-path trial, not a balance verdict or world battle/save/settlement test.",
		]
	})


func _click_control(control: Control, label: String) -> void:
	var viewport := get_viewport()
	var screen_position: Vector2 = viewport.get_final_transform() * control.get_global_rect().get_center()
	var event := InputEventMouseButton.new()
	event.button_index = MOUSE_BUTTON_LEFT
	event.position = screen_position
	event.global_position = screen_position
	event.pressed = true
	Input.parse_input_event(event)
	_inputs.append({"kind": "mouse_press", "target": label,
		"viewport_position": [screen_position.x, screen_position.y],
		"combat_tick": int(session.state.get("combat_tick", -1))})
	await get_tree().process_frame
	event.pressed = false
	Input.parse_input_event(event)
	_inputs.append({"kind": "mouse_release", "target": label,
		"combat_tick": int(session.state.get("combat_tick", -1))})
	await get_tree().process_frame


func _capture_frame(slug: String) -> bool:
	await RenderingServer.frame_post_draw
	var image := get_viewport().get_texture().get_image()
	if image == null or image.is_empty():
		_finish({"success": false, "errors": ["Godot viewport did not return a rendered image for " + slug]})
		return false
	var relative_path := "%s/%s.png" % [CAPTURE_DIR, slug]
	var absolute_path := ProjectSettings.globalize_path(relative_path)
	var error := image.save_png(absolute_path)
	if error != OK:
		_finish({"success": false, "errors": ["could not save Godot viewport image " + slug]})
		return false
	_frames.append({"path": relative_path.trim_prefix("res://"),
		"sha256": _sha256(relative_path),
		"resolution": [image.get_width(), image.get_height()],
		"observation": _actor_snapshot(session.state["actors"][PLAYER_ID],
			session.state["actors"][BOSS_ID], session.state)})
	return true


func _actor_snapshot(player: Dictionary, boss: Dictionary, state: Dictionary) -> Dictionary:
	return {
		"combat_tick": int(state.get("combat_tick", -1)),
		"phase": String(state.get("phase", "")),
		"terminal_result": String(state.get("terminal_result", "")),
		"player": {
			"hp": int(player["stats"].get("hp", -1)),
			"qi": int(player["stats"].get("qi", -1)),
			"poise": int(player["stats"].get("poise", -1)),
			"control_mode": String(player.get("control_mode", "")),
			"action_phase": String(player.get("action_phase", "")),
			"action_start_tick": int(player.get("action_start_tick", -1)),
			"action_windup_ticks": int(player.get("action_windup_ticks", 0)),
			"action_active_ticks": int(player.get("action_active_ticks", 0)),
			"action_recovery_ticks": int(player.get("action_recovery_ticks", 0)),
			"prepared": player["deck_state"]["prepared"].duplicate(),
		},
		"jingang": {
			"hp": int(boss["stats"].get("hp", -1)),
			"qi": int(boss["stats"].get("qi", -1)),
			"poise": int(boss["stats"].get("poise", -1)),
			"control_toughness_meter": int(boss.get("control_toughness_meter", -1)),
			"action_phase": String(boss.get("action_phase", "")),
		},
	}


func _source_hashes() -> Dictionary:
	var hashes: Dictionary = {}
	for path: String in SOURCE_PATHS:
		hashes[path.trim_prefix("res://")] = _sha256(path)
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
	return context.finish().hex_encode().to_lower()


func _finish(report: Dictionary) -> void:
	if not bool(report.get("success", false)):
		report["inputs"] = _inputs.duplicate(true)
		report["frames"] = _frames.duplicate(true)
		if session != null and not session.state.is_empty():
			report["last_state"] = _actor_snapshot(session.state["actors"][PLAYER_ID],
				session.state["actors"][BOSS_ID], session.state)
			report["session_paused"] = session.paused
			report["compact_mode"] = session._compact
			report["compact_play_disabled"] = session.compact_play.disabled
			report["compact_play_signal_connected"] = session.compact_play.pressed.is_connected(
				Callable(session, "_on_compact_play"))
			var focus := get_viewport().gui_get_focus_owner()
			report["focus_owner"] = "" if focus == null else str(focus.get_path())
			report["gameplay_ui_has_focus"] = session._gameplay_ui_has_focus()
	var report_file := FileAccess.open(ProjectSettings.globalize_path(REPORT_PATH), FileAccess.WRITE)
	if report_file != null:
		report_file.store_string(JSON.stringify(report, "\t") + "\n")
	print("B01_MANUAL_INPUT_EVENT_PLAYTEST " + JSON.stringify(report))
	get_tree().quit(0 if bool(report.get("success", false)) else 1)
