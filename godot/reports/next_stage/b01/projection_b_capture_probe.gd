extends Control

@export_enum("a", "b") var topology_candidate_id := "b"
var _captures: Array[Dictionary] = []
var _action_trace: Array[Dictionary] = []


func _ready() -> void:
	call_deferred("_capture_after_render", "opening")


func _capture_after_render(label: String) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	_save_capture(label)
	if label == "opening":
		await _commit_ui_draft()


func _commit_ui_draft() -> void:
	var battle := get_node("Playtest") as RtBattleSession
	if battle == null or battle.state.is_empty():
		get_tree().quit()
		return
	var actor_id := String(battle.player_actor_id)
	var actor: Dictionary = battle.state.get("actors", {}).get(actor_id, {})
	var candidates: Array = actor.get("deck_state", {}).get("candidates", [])
	if candidates.is_empty():
		_action_trace.append({"kind": "draft_missing_candidates"})
		_save_capture("draft_missing_candidates")
		get_tree().quit()
		return
	battle.set_physics_process(false)
	battle.draft_panel.confirmation_requested.emit(candidates.slice(0, mini(3, candidates.size())))
	await get_tree().process_frame
	await get_tree().process_frame
	_save_capture("action_board")
	_move_to_center_contact(battle)
	await get_tree().process_frame
	await get_tree().process_frame
	_save_capture("single_center_contact")
	await _capture_hengsao_timing(battle)
	battle.set_physics_process(false)
	get_tree().quit()


func _move_to_center_contact(battle: RtBattleSession) -> void:
	var start_tick := int(battle.state.get("combat_tick", -1))
	var command := battle._move_command(1, 0)
	var started: Dictionary = battle._run_recorded_step([command])
	if not started.get("ok", false):
		_action_trace.append({"kind": "move_start_failed", "tick": start_tick,
			"diagnostics": started.get("diagnostics", [])})
		return
	battle.state = started["state"]
	battle._refresh()
	var movement_steps := 0
	while bool(battle.state["actors"]["world_player"].get("is_moving", false)) \
			and movement_steps < int(battle.state.get("move_ticks_per_cell", 8)) + 2:
		var advanced: Dictionary = battle._run_recorded_step([])
		if not advanced.get("ok", false):
			_action_trace.append({"kind": "move_step_failed", "tick": int(battle.state["combat_tick"]),
				"diagnostics": advanced.get("diagnostics", [])})
			return
		battle.state = advanced["state"]
		movement_steps += 1
		battle._refresh()
	var player: Dictionary = battle.state["actors"]["world_player"]
	_action_trace.append({"kind": "move_completed", "start_tick": start_tick,
		"completion_tick": int(battle.state["combat_tick"]), "steps": movement_steps,
		"player_cell": [int(player["cell_x"]), int(player["cell_y"])],
		"rival_cell": [int(battle.state["actors"]["rival"]["cell_x"]),
			int(battle.state["actors"]["rival"]["cell_y"])]})


func _capture_hengsao_timing(battle: RtBattleSession) -> void:
	var actor_id := String(battle.player_actor_id)
	var actor: Dictionary = battle.state.get("actors", {}).get(actor_id, {})
	var deck_state: Dictionary = actor.get("deck_state", {})
	var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
	var prepared: Array = deck_state.get("prepared", [])
	var card_id := ""
	for card_value in prepared:
		var candidate_id := String(card_value)
		if String(skill_by_instance.get(candidate_id, "")) == \
				"rt.skill.world_candidate_hengsao_qianjun":
			card_id = candidate_id
			break
	if card_id.is_empty():
		_action_trace.append({"kind": "hengsao_not_prepared", "prepared": prepared.duplicate()})
		_save_capture("hengsao_not_prepared")
		return

	battle._target_id = "rival"
	var issued_tick := int(battle.state.get("combat_tick", -1))
	battle._on_play_requested(card_id)
	actor = battle.state.get("actors", {}).get(actor_id, {})
	var skill_id := String(skill_by_instance.get(card_id, ""))
	var start_sample := _timing_sample("hengsao_windup", battle, actor_id, card_id, skill_id, [])
	start_sample["issued_tick"] = issued_tick
	_action_trace.append(start_sample)
	await get_tree().process_frame
	await get_tree().process_frame
	_save_capture("hengsao_windup")
	if String(actor.get("action_phase", "")) != "windup":
		_action_trace.append({"kind": "hengsao_start_rejected",
			"tick": int(battle.state.get("combat_tick", -1)),
			"action_phase": String(actor.get("action_phase", "")),
			"diagnostics": battle._last_diagnostic})
		return

	var boundaries: Array[Dictionary] = [
		{"phase": "active", "label": "hengsao_active_start"},
		{"phase": "recovery", "label": "hengsao_recovery"},
		{"phase": "idle", "label": "hengsao_idle"},
	]
	for boundary: Dictionary in boundaries:
		var phase := String(boundary["phase"])
		var label := String(boundary["label"])
		var latest_events: Array = []
		var advanced_ticks := 0
		while String(battle.state.get("actors", {}).get(actor_id, {}).get("action_phase", "")) != phase \
				and advanced_ticks < 50:
			var before: Dictionary = battle.state
			var advanced: Dictionary = battle._run_recorded_step([])
			if not advanced.get("ok", false):
				_action_trace.append({"kind": "timing_step_failed", "target_phase": phase,
					"tick": int(before.get("combat_tick", -1)),
					"diagnostics": advanced.get("diagnostics", [])})
				return
			latest_events = advanced.get("events", []).duplicate(true)
			battle._record_projectile_impacts(before, latest_events)
			battle._record_causeway_melee_contacts(advanced["state"], latest_events)
			battle.state = advanced["state"]
			battle._refresh()
			advanced_ticks += 1
			await get_tree().process_frame
		actor = battle.state.get("actors", {}).get(actor_id, {})
		if String(actor.get("action_phase", "")) != phase:
			_action_trace.append({"kind": "timing_phase_timeout", "target_phase": phase,
				"tick": int(battle.state.get("combat_tick", -1)),
				"action_phase": String(actor.get("action_phase", ""))})
			return
		var sample := _timing_sample(label, battle, actor_id, card_id, skill_id, latest_events)
		sample["steps_from_previous_boundary"] = advanced_ticks
		_action_trace.append(sample)
		await get_tree().process_frame
		_save_capture(label)


func _timing_sample(label: String, battle: RtBattleSession, actor_id: String,
		card_id: String, skill_id: String, events: Array) -> Dictionary:
	var actor: Dictionary = battle.state.get("actors", {}).get(actor_id, {})
	var rival: Dictionary = battle.state.get("actors", {}).get("rival", {})
	var stats: Dictionary = actor.get("stats", {})
	var rival_stats: Dictionary = rival.get("stats", {})
	var hit_events: Array[Dictionary] = []
	for event_value in events:
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == "hit" \
				and String(event.get("attacker_id", "")) == actor_id:
			hit_events.append(event.duplicate(true))
	return {
		"kind": "action_phase_capture",
		"label": label,
		"combat_tick": int(battle.state.get("combat_tick", -1)),
		"action_phase": String(actor.get("action_phase", "")),
		"action_id": String(actor.get("action_id", "")),
		"action_start_tick": int(actor.get("action_start_tick", -1)),
		"startup_active_recovery_ticks": [int(actor.get("action_windup_ticks", 0)),
			int(actor.get("action_active_ticks", 0)), int(actor.get("action_recovery_ticks", 0))],
		"action_skill_id": skill_id,
		"card_instance_id": card_id,
		"target_id": String(actor.get("action_target_id", "")),
		"action_emitted": bool(actor.get("action_emitted", false)),
		"player_hp": int(stats.get("hp", 0)),
		"player_poise": int(stats.get("poise", 0)),
		"rival_hp": int(rival_stats.get("hp", 0)),
		"rival_poise": int(rival_stats.get("poise", 0)),
		"melee_hit_events": hit_events,
		"events": events,
	}


func _save_capture(label: String) -> void:
	var image := get_viewport().get_texture().get_image()
	var path := "res://reports/next_stage/b01/b01_timing_candidate_%s_%s_20261007.png" % [
		topology_candidate_id, label]
	var error := image.save_png(path)
	var battle := get_node_or_null("Playtest") as RtBattleSession
	var state: Dictionary = battle.state if battle != null else {}
	var actors: Dictionary = state.get("actors", {})
	var player: Dictionary = actors.get("world_player", {})
	var rival: Dictionary = actors.get("rival", {})
	var player_stats: Dictionary = player.get("stats", {})
	var rival_stats: Dictionary = rival.get("stats", {})
	_captures.append({
		"label": label,
		"path": path,
		"render_frame": Engine.get_process_frames(),
		"viewport_size": [image.get_width(), image.get_height()],
		"phase": String(state.get("phase", "")),
		"combat_tick": int(state.get("combat_tick", -1)),
		"terrain": state.get("board", {}).get("terrain", []),
		"player_cell": [int(player.get("cell_x", -1)), int(player.get("cell_y", -1))],
		"rival_cell": [int(rival.get("cell_x", -1)), int(rival.get("cell_y", -1))],
		"player_action_phase": String(player.get("action_phase", "")),
		"player_action_start_tick": int(player.get("action_start_tick", -1)),
		"player_action_emitted": bool(player.get("action_emitted", false)),
		"player_hp": int(player_stats.get("hp", 0)),
		"player_poise": int(player_stats.get("poise", 0)),
		"rival_control_mode": String(rival.get("control_mode", "")),
		"rival_hp": int(rival_stats.get("hp", 0)),
		"rival_poise": int(rival_stats.get("poise", 0)),
		"save_error": error,
		"captured": error == OK,
	})
	var result_path := "res://reports/next_stage/b01/b01_timing_candidate_%s_capture_20261007.json" % \
		topology_candidate_id
	var file := FileAccess.open(result_path, FileAccess.WRITE)
	if file == null:
		return
	file.store_string(JSON.stringify({
		"scene": get_tree().current_scene.scene_file_path,
		"topology_candidate_id": topology_candidate_id,
		"scenario_id": String(battle.scenario_id) if battle != null else "",
		"battle_id": String(state.get("battle_id", "")),
		"preview_seed": int(battle.preview_seed) if battle != null else -1,
		"captures": _captures,
		"action_trace": _action_trace,
	}, "\t"))
	file.close()
