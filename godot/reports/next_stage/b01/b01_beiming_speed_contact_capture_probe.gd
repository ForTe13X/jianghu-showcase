extends Control
## Godot viewport capture of the detached speed-11 Leiyin contact.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const OUTPUT_PREFIX := "res://reports/next_stage/b01/b01_beiming_speed11_leiyin_"
const SCENARIO_ID := "rt.scenario.b01_world_duel_control_hold"
const BATTLE_ID := "rt.battle.b01_core_compare_control"
const PLAYER_ID := "world_player"
const RIVAL_ID := "rival"
const SEED := 71000
const SPEED := 11
const LEIYIN_ID := "rt.skill.world_candidate_leiyin_quan"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")

var _captures: Array[Dictionary] = []


func _ready() -> void:
	call_deferred("_run_capture")


func _run_capture() -> void:
	var session := get_node_or_null("Playtest") as RtBattleSession
	if session == null:
		_finish({"ok": false, "error": "detached B01 session is missing"})
		return
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if content == null:
		_finish({"ok": false, "error": "candidate bundle did not load"})
		return
	var begun: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, SEED)
	if typeof(begun) != TYPE_DICTIONARY:
		_finish({"ok": false, "error": "control-hold candidate did not initialize"})
		return
	var state: Dictionary = begun
	state["actors"][PLAYER_ID]["stats"]["speed"] = SPEED
	session.state = state
	session._refresh()
	var player: Dictionary = state["actors"][PLAYER_ID]
	var rival: Dictionary = state["actors"][RIVAL_ID]
	var leiyin_card_id := ""
	var skill_by_instance: Dictionary = player["deck_state"]["skill_by_instance"]
	for card_value in player["deck_state"]["candidates"]:
		var card_id := String(card_value)
		if String(skill_by_instance.get(card_id, "")) == LEIYIN_ID:
			leiyin_card_id = card_id
			break
	if leiyin_card_id.is_empty():
		_finish({"ok": false, "error": "candidate deck did not offer Leiyin"})
		return
	var draft_result: Dictionary = BattleStep.step(state, [
		_draft_command(PLAYER_ID, [leiyin_card_id], "manual", "beiming_capture_player_draft"),
		_draft_command(RIVAL_ID, rival["deck_state"]["candidates"].slice(0, 3), "npc",
			"beiming_capture_rival_draft"),
	])
	if not bool(draft_result.get("ok", false)):
		_finish({"ok": false, "error": "opening draft failed", "diagnostics": draft_result.get("diagnostics", [])})
		return
	state = draft_result["state"]
	session.state = state
	session._refresh()
	await _capture("draft_ready", {
		"speed": SPEED,
		"phase": String(state["actors"][PLAYER_ID]["action_phase"]),
		"combat_tick": int(state["combat_tick"]),
	})
	var player_after_draft: Dictionary = state["actors"][PLAYER_ID]
	var start_result: Dictionary = BattleStep.step(state, [{
		"schema_version": 1,
		"battle_id": BATTLE_ID,
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(player_after_draft["last_command_seq"]) + 1,
		"request_id": "beiming_capture_leiyin_start",
		"actor_id": PLAYER_ID,
		"source": "manual",
		"kind": "play_prepared",
		"payload": {"card_instance_id": leiyin_card_id, "target_id": RIVAL_ID},
	}])
	if not bool(start_result.get("ok", false)):
		_finish({"ok": false, "error": "Leiyin did not start", "diagnostics": start_result.get("diagnostics", [])})
		return
	state = start_result["state"]
	session.state = state
	session._refresh()
	var start_event := _event_of_kind(start_result.get("events", []), "action_started")
	await _capture("startup", {
		"speed": SPEED,
		"phase": String(state["actors"][PLAYER_ID]["action_phase"]),
		"action_start_tick": int(start_event.get("start_tick", -1)),
		"windup_ticks": int(state["actors"][PLAYER_ID]["action_windup_ticks"]),
		"active_ticks": int(state["actors"][PLAYER_ID]["action_active_ticks"]),
		"recovery_ticks": int(state["actors"][PLAYER_ID]["action_recovery_ticks"]),
	})
	var hit_event: Dictionary = {}
	var effect_event: Dictionary = {}
	var control_event: Dictionary = {}
	for _guard in 30:
		var advanced: Dictionary = BattleStep.step(state, [])
		if not bool(advanced.get("ok", false)):
			_finish({"ok": false, "error": "contact step failed", "diagnostics": advanced.get("diagnostics", [])})
			return
		state = advanced["state"]
		session.state = state
		session._refresh()
		for event: Dictionary in advanced.get("events", []):
			match String(event.get("kind", "")):
				"hit", "miss":
					hit_event = event
				"skill_effect_resolved":
					effect_event = event
				"hard_cc_started":
					control_event = event
		if not hit_event.is_empty():
			break
		await get_tree().physics_frame
	if String(hit_event.get("kind", "")) != "hit":
		_finish({"ok": false, "error": "seeded Leiyin contact did not hit", "contact_event": hit_event})
		return
	await _capture("contact", {
		"speed": SPEED,
		"phase": String(state["actors"][PLAYER_ID]["action_phase"]),
		"contact_tick": int(hit_event.get("tick", -1)),
		"hit_roll": int(hit_event.get("roll", -1)),
		"poise_damage": int(hit_event.get("poise_damage", -1)),
		"stun_duration_ticks": int(control_event.get("duration_ticks", -1)),
		"effect_applied": bool(effect_event.get("applied", false)),
	})
	_finish({
		"ok": not _captures.is_empty(),
		"speed": SPEED,
		"scenario_id": SCENARIO_ID,
		"battle_id": BATTLE_ID,
		"seed": SEED,
		"skill_id": LEIYIN_ID,
		"profile": [18, 3, 21],
		"contact_event": hit_event,
		"effect_event": effect_event,
		"control_event": control_event,
		"rival_hp": int(state["actors"][RIVAL_ID]["stats"]["hp"]),
		"captures": _captures,
	})


func _draft_command(actor_id: String, card_ids: Array, source: String, request_id: String) -> Dictionary:
	return {"schema_version": 1, "battle_id": BATTLE_ID, "delivery_tick": 0, "seq": 0,
		"request_id": request_id, "actor_id": actor_id, "source": source,
		"kind": "draft_commit", "payload": {"card_instance_ids": card_ids}}


func _event_of_kind(events: Array, kind: String) -> Dictionary:
	for event_value in events:
		if typeof(event_value) == TYPE_DICTIONARY and String(event_value.get("kind", "")) == kind:
			return event_value
	return {}


func _capture(label: String, state_summary: Dictionary) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	var image := get_viewport().get_texture().get_image()
	var path := OUTPUT_PREFIX + label + "_20261007.png"
	var save_error := image.save_png(path)
	_captures.append({
		"label": label,
		"path": path,
		"save_error": save_error,
		"size_px": [image.get_width(), image.get_height()],
		"sha256": _sha256(path),
		"state": state_summary,
	})


func _sha256(path: String) -> String:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return ""
	var context := HashingContext.new()
	if context.start(HashingContext.HASH_SHA256) != OK:
		file.close()
		return ""
	var chunk_size := 65536
	while not file.eof_reached():
		var chunk := file.get_buffer(chunk_size)
		if chunk.is_empty():
			break
		if context.update(chunk) != OK:
			file.close()
			return ""
	file.close()
	return context.finish().hex_encode().to_lower()


func _finish(result: Dictionary) -> void:
	print("B01_BEIMING_CAPTURE " + JSON.stringify(result))
	var marker := Node.new()
	marker.name = "CaptureDone"
	add_child(marker)
