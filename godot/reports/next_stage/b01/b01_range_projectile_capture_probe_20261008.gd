extends Control

@export_enum("a", "b") var projection_id := "a"

const OUTPUT_DIRECTORY := "res://reports/next_stage/b01/range_projectile_candidate_20261008"
const PLAYER_ID := "world_player"
const RIVAL_ID := "rival"
const LIUYE_SKILL_ID := "rt.skill.world_candidate_liuye_feidao"

var _errors: Array[String] = []
var _captures: Array[Dictionary] = []
var _event_trace: Array[Dictionary] = []


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	var battle := get_node_or_null("Playtest") as RtBattleSession
	if battle == null:
		_errors.append("B01 detached playtest session is missing")
		_finish(battle)
		return
	battle.set_process(false)
	battle.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	if battle.state.is_empty() or String(battle.state.get("phase", "")) != "draft":
		_errors.append("the candidate scene did not begin at its opening draft")
		_finish(battle)
		return
	var opening: Dictionary = battle.state
	var initial_player: Dictionary = opening.get("actors", {}).get(PLAYER_ID, {})
	var initial_rival: Dictionary = opening.get("actors", {}).get(RIVAL_ID, {})
	if initial_player.is_empty() or initial_rival.is_empty():
		_errors.append("the candidate scene is missing a duel actor")
		_finish(battle)
		return
	await _capture(battle, "opening_draft")

	var offer_ids: Array = initial_player.get("deck_state", {}).get("candidates", [])
	var skill_by_instance: Dictionary = initial_player.get("deck_state", {}).get("skill_by_instance", {})
	var liuye_card_id := ""
	var selected: Array[String] = []
	for card_value in offer_ids:
		var card_id := String(card_value)
		if String(skill_by_instance.get(card_id, "")) == LIUYE_SKILL_ID:
			liuye_card_id = card_id
		elif selected.size() < 2:
			selected.append(card_id)
	if liuye_card_id.is_empty() or selected.size() != 2:
		_errors.append("seeded opening offers do not include Liuye plus two other cards")
		_finish(battle)
		return
	selected.push_front(liuye_card_id)
	battle.draft_panel.confirmation_requested.emit(selected)
	await get_tree().process_frame
	await get_tree().process_frame
	if String(battle.state.get("phase", "")) != "action":
		_errors.append("the opening candidate draft did not commit")
		_finish(battle)
		return

	var player: Dictionary = battle.state.get("actors", {}).get(PLAYER_ID, {})
	var rival: Dictionary = battle.state.get("actors", {}).get(RIVAL_ID, {})
	var player_cell := [int(player.get("cell_x", -1)), int(player.get("cell_y", -1))]
	var rival_cell := [int(rival.get("cell_x", -1)), int(rival.get("cell_y", -1))]
	if projection_id == "a" and player_cell == [1, 1] and rival_cell == [2, 1]:
		var move_result: Dictionary = await _step(battle, [battle._move_command(-1, 0)])
		if not move_result.get("ok", false):
			_errors.append("projection A could not begin the selected lane reposition")
			_finish(battle)
			return
		for _guard in 12:
			player = battle.state.get("actors", {}).get(PLAYER_ID, {})
			if not bool(player.get("is_moving", false)):
				break
			move_result = await _step(battle, [])
			if not move_result.get("ok", false):
				_errors.append("projection A lane movement failed: %s" % str(move_result.get("diagnostics", [])))
				_finish(battle)
				return
	player = battle.state.get("actors", {}).get(PLAYER_ID, {})
	rival = battle.state.get("actors", {}).get(RIVAL_ID, {})
	player_cell = [int(player.get("cell_x", -1)), int(player.get("cell_y", -1))]
	rival_cell = [int(rival.get("cell_x", -1)), int(rival.get("cell_y", -1))]
	if player_cell != [0, 1] or rival_cell != [2, 1]:
		_errors.append("candidate did not reach the shared two-cell line: %s vs %s" % [str(player_cell), str(rival_cell)])
		_finish(battle)
		return
	var start_distance := absi(player_cell[0] - rival_cell[0]) + absi(player_cell[1] - rival_cell[1])
	await _capture(battle, "two_cell_lane_ready")

	var deck_state: Dictionary = player.get("deck_state", {})
	var prepared: Array = deck_state.get("prepared", [])
	var prepared_liuye := ""
	for card_value in prepared:
		var card_id := String(card_value)
		if String(deck_state.get("skill_by_instance", {}).get(card_id, "")) == LIUYE_SKILL_ID:
			prepared_liuye = card_id
			break
	if prepared_liuye.is_empty():
		_errors.append("the source-matched Liuye card did not enter the prepared queue")
		_finish(battle)
		return
	battle._target_id = RIVAL_ID
	var play_command := {
		"schema_version": 1,
		"battle_id": String(battle.state.get("battle_id", "")),
		"delivery_tick": int(battle.state.get("combat_tick", 0)),
		"seq": int(player.get("last_command_seq", -1)) + 1,
		"request_id": "b01_range_projectile_%s" % projection_id,
		"actor_id": PLAYER_ID,
		"source": "manual",
		"kind": "play_prepared",
		"payload": {"card_instance_id": prepared_liuye, "target_id": RIVAL_ID},
	}
	var play_result: Dictionary = await _step(battle, [play_command])
	player = battle.state.get("actors", {}).get(PLAYER_ID, {})
	if String(player.get("action_phase", "")) != "windup" \
			or String(player.get("action_shape", "")) != "line_projectile" \
			or int(player.get("action_range", 0)) != 3:
		_errors.append("the selected range-3 projectile did not enter windup: %s %s" % [
			str(play_result.get("diagnostics", [])), battle._last_diagnostic])
		_finish(battle)
		return
	await _capture(battle, "projectile_windup")

	var projectile_spawn: Dictionary = {}
	var projectile_contact: Dictionary = {}
	var resolution: Dictionary = {}
	for _guard in 48:
		var step_result: Dictionary = await _step(battle, [])
		if not step_result.get("ok", false):
			_errors.append("the candidate projectile step failed: %s" % str(step_result.get("diagnostics", [])))
			break
		for event_value in step_result.get("events", []):
			var event: Dictionary = event_value
			match String(event.get("kind", "")):
				"projectile_spawned":
					projectile_spawn = event.duplicate(true)
				"projectile_contact":
					projectile_contact = event.duplicate(true)
				"hit", "miss":
					if String(event.get("source", "")) == "projectile":
						resolution = event.duplicate(true)
		if not projectile_spawn.is_empty() and not _has_capture("projectile_in_flight"):
			await _capture(battle, "projectile_in_flight")
		if not projectile_contact.is_empty():
			await _capture(battle, "projectile_contact")
			break
	if projectile_spawn.is_empty():
		_errors.append("the source-matched Liuye action did not release a projectile")
	if projectile_contact.is_empty():
		_errors.append("the candidate projectile did not contact its two-cell target")
	if resolution.is_empty():
		_errors.append("projectile contact did not resolve through the hit/miss rules")
	if not projectile_contact.is_empty() and String(projectile_contact.get("target_id", "")) != RIVAL_ID:
		_errors.append("the candidate projectile contacted a different actor")
	_finish(battle, {
		"projection_id": projection_id,
		"start_distance_cells": start_distance,
		"player_card_instance_id": prepared_liuye,
		"projectile_spawn": projectile_spawn,
		"projectile_contact": projectile_contact,
		"hit_or_miss": resolution,
	})


func _step(battle: RtBattleSession, commands: Array) -> Dictionary:
	var before: Dictionary = battle.state
	var result: Dictionary = battle._run_recorded_step(commands)
	if not result.get("ok", false):
		return result
	var events: Array = result.get("events", [])
	battle._record_projectile_impacts(before, events)
	battle._record_causeway_melee_contacts(result["state"], events)
	battle.state = result["state"]
	battle._refresh()
	for event_value in events:
		if typeof(event_value) == TYPE_DICTIONARY:
			_event_trace.append((event_value as Dictionary).duplicate(true))
	await get_tree().process_frame
	return result


func _capture(battle: RtBattleSession, label: String) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	var image := get_viewport().get_texture().get_image()
	var filename := "projection_%s_%s.png" % [projection_id, label]
	var path := OUTPUT_DIRECTORY.path_join(filename)
	var save_error := image.save_png(path)
	var state: Dictionary = battle.state
	var actors: Dictionary = state.get("actors", {})
	var player: Dictionary = actors.get(PLAYER_ID, {})
	var rival: Dictionary = actors.get(RIVAL_ID, {})
	var displayed_projectiles: Array[Dictionary] = battle.board_view.canvas.projectile_facts
	if label == "projectile_in_flight" and displayed_projectiles.size() != 1:
		_errors.append("the in-flight projectile was not projected onto the board")
	_captures.append({
		"label": label,
		"path": "godot/reports/next_stage/b01/range_projectile_candidate_20261008/" + filename,
		"sha256": _sha256(path) if save_error == OK else "",
		"resolution": [image.get_width(), image.get_height()],
		"save_error": save_error,
		"phase": String(state.get("phase", "")),
		"tick": int(state.get("combat_tick", -1)),
		"terrain": state.get("board", {}).get("terrain", []),
		"player_cell": [int(player.get("cell_x", -1)), int(player.get("cell_y", -1))],
		"rival_cell": [int(rival.get("cell_x", -1)), int(rival.get("cell_y", -1))],
		"player_action_phase": String(player.get("action_phase", "")),
		"projectile_count": (state.get("projectiles", []) as Array).size(),
		"projectile_view_fact_count": displayed_projectiles.size(),
	})
	if save_error != OK:
		_errors.append("viewport save failed for %s: %d" % [filename, save_error])


func _has_capture(label: String) -> bool:
	for capture in _captures:
		if String(capture.get("label", "")) == label:
			return true
	return false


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


func _finish(battle: RtBattleSession, result: Dictionary = {}) -> void:
	var state: Dictionary = battle.state if battle != null else {}
	var report := {
		"schema": "jianghu.b01.range_projectile_candidate_capture.v1",
		"candidate_only": true,
		"capture_method": "Godot game-side ViewportTexture",
		"projection_id": projection_id,
		"scene": get_tree().current_scene.scene_file_path,
		"scenario_id": String(state.get("scenario_id", "")),
		"battle_id": String(state.get("battle_id", "")),
		"world_seed": int(state.get("world_seed", -1)),
		"content_hash": String(state.get("content_hash", "")),
		"engine": Engine.get_version_info(),
		"captures": _captures,
		"events": _event_trace,
		"result": result,
		"errors": _errors,
		"limitations": [
			"The A/B boards are detached topology candidates, not authoritative alley geometry.",
			"This is a scripted candidate trace, not human timing or balance evidence.",
			"The projectile result is a deterministic hit-or-miss observation, not a damage-equivalence claim.",
			"No world state, production runtime content, save, settlement, or reward path ran.",
		],
	}
	var report_path := OUTPUT_DIRECTORY.path_join("projection_%s_capture_report.json" % projection_id)
	var file := FileAccess.open(report_path, FileAccess.WRITE)
	if file == null:
		_errors.append("could not write %s" % report_path)
	else:
		file.store_string(JSON.stringify(report, "\t") + "\n")
		file.close()
	print("B01_RANGE_CAPTURE " + JSON.stringify({
		"projection_id": projection_id,
		"captures": _captures.size(),
		"events": _event_trace.size(),
		"errors": _errors,
	}))
	get_tree().quit(1 if not _errors.is_empty() else 0)
