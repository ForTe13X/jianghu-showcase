extends Control
## Godot viewport capture for one detached B01 draft/action/periodic-draft route.

const OUTPUT_REPORT := "res://reports/next_stage/b01/b01_combined_draft_action_playtest_20261007.json"
const PERIODIC_TICK := 600
const HENGSAO_SKILL := "rt.skill.world_candidate_hengsao_qianjun"
const HASHED_SOURCE_PATHS: Array[String] = [
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/scenarios.json",
	"res://labs/combat_rt_lab/runtime/rt_content_loader.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://tests/unit/test_world_sparring_duel_playtest.gd",
	"res://reports/next_stage/b01/combined_draft_action_capture_probe.gd",
	"res://reports/next_stage/b01/b01_combined_draft_action_capture_probe.tscn",
]

var _errors: Array[String] = []
var _captures: Dictionary = {}


func _ready() -> void:
	call_deferred("_run_probe")


func _run_probe() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	var battle := get_node("Playtest") as RtBattleSession
	if battle == null or battle.state.is_empty():
		_fail("B01 detached playtest session did not initialize")
		return
	battle.set_physics_process(false)
	var state: Dictionary = battle.state.duplicate(true)
	if String(state.get("phase", "")) != "draft":
		_fail("the baseline-hold scenario did not open on its first draft")
		return
	var player: Dictionary = state["actors"]["world_player"]
	var rival: Dictionary = state["actors"]["rival"]
	var player_deck: Dictionary = player["deck_state"]
	var rival_deck: Dictionary = rival["deck_state"]
	var player_offers: Array = player_deck["candidates"].duplicate()
	var rival_offers: Array = rival_deck["candidates"].duplicate()
	var rival_instances: Array = rival_deck["all_instances"].duplicate()
	var player_skill_by_instance: Dictionary = player_deck["skill_by_instance"]
	var rival_skill_by_instance: Dictionary = rival_deck["skill_by_instance"]
	var player_opening_skills := _distinct_skills(player_offers, player_skill_by_instance)
	var rival_source_skills := _distinct_skills(rival_instances, rival_skill_by_instance)
	if player_offers.size() != 5 or rival_instances.size() != 4 \
			or rival_deck["prepared"].size() != 3:
		_fail("the player offers or NPC's source-backed opening draft did not match the expected deck")
		return
	var player_selection := _select_three_distinct(player_offers,
		player_skill_by_instance, HENGSAO_SKILL)
	if player_selection.size() != 3:
		_fail("the opening did not offer Hengsao and two other source skills")
		return
	await _capture_viewport("opening_draft",
		"res://reports/next_stage/b01/b01_combined_opening_draft_20261007.png")

	battle.draft_panel.confirmation_requested.emit(player_selection)
	await get_tree().process_frame
	if String(battle.state.get("phase", "")) != "action":
		_fail("the normal draft confirmation did not complete the NPC rival draft")
		return
	state = battle.state
	var battle_id := String(state["battle_id"])
	player = state["actors"]["world_player"]
	var hengsao_card_id := ""
	for card_id_value in player_selection:
		var card_id := String(card_id_value)
		if String(player_skill_by_instance.get(card_id, "")) == HENGSAO_SKILL:
			hengsao_card_id = card_id
			break
	if hengsao_card_id.is_empty():
		_fail("the committed opening did not retain its Hengsao core card")
		return
	var play_command := {"schema_version": 1, "battle_id": battle_id,
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(player["last_command_seq"]) + 1,
		"request_id": "b01_combined_capture_hengsao", "actor_id": "world_player",
		"source": "manual", "kind": "play_prepared",
		"payload": {"card_instance_id": hengsao_card_id, "target_id": "rival"}}
	var play: Dictionary = battle._run_recorded_step([play_command])
	if not play.get("ok", false):
		_fail("the source core card did not start: " + str(play.get("diagnostics", [])))
		return
	battle.state = play["state"]
	var action_events: Array[Dictionary] = []
	action_events.append_array(play.get("events", []))
	var action_profile := _action_profile(battle.state["actors"]["world_player"])
	var action_ticks := 0
	while String(battle.state["actors"]["world_player"].get("action_phase", "")) != "active" \
			and action_ticks < 30:
		var active_step: Dictionary = battle._run_recorded_step([])
		if not active_step.get("ok", false):
			_fail("the action advance failed: " + str(active_step.get("diagnostics", [])))
			return
		battle.state = active_step["state"]
		action_events.append_array(active_step.get("events", []))
		action_ticks += 1
	if String(battle.state["actors"]["world_player"].get("action_phase", "")) != "active":
		_fail("the selected core action never reached its active phase")
		return
	var active_capture_tick := int(battle.state["combat_tick"])
	battle._refresh()
	await _capture_viewport("hengsao_active",
		"res://reports/next_stage/b01/b01_combined_hengsao_active_20261007.png")
	while String(battle.state["actors"]["world_player"].get("action_phase", "")) != "idle" \
			and action_ticks < 60:
		var finish_step: Dictionary = battle._run_recorded_step([])
		if not finish_step.get("ok", false):
			_fail("the action completion advance failed: " + str(finish_step.get("diagnostics", [])))
			return
		battle.state = finish_step["state"]
		action_events.append_array(finish_step.get("events", []))
		action_ticks += 1
	if String(battle.state["actors"]["world_player"].get("action_phase", "")) != "idle":
		_fail("the source core action did not finish")
		return
	battle._refresh()

	var state_after_action: Dictionary = battle.state.duplicate(true)
	while int(battle.state.get("combat_tick", -1)) < PERIODIC_TICK:
		var idle_step: Dictionary = battle._run_recorded_step([])
		if not idle_step.get("ok", false):
			_fail("the reducer rejected an idle wait step: " + str(idle_step.get("diagnostics", [])))
			return
		battle.state = idle_step["state"]
	var draft_step: Dictionary = battle._run_recorded_step([])
	if not draft_step.get("ok", false):
		_fail("the reducer rejected the periodic draft opening: " + str(draft_step.get("diagnostics", [])))
		return
	battle.state = draft_step["state"]
	battle._refresh()
	if String(battle.state.get("phase", "")) != "draft" \
			or int(battle.state.get("combat_tick", -1)) != PERIODIC_TICK:
		_fail("the second draft did not open at tick 600")
		return
	await _capture_viewport("periodic_draft",
		"res://reports/next_stage/b01/b01_combined_periodic_draft_20261007.png")
	var periodic_state: Dictionary = battle.state.duplicate(true)
	var periodic_player: Dictionary = periodic_state["actors"]["world_player"]
	var periodic_rival: Dictionary = periodic_state["actors"]["rival"]
	var periodic_player_offers: Array = periodic_player["deck_state"]["candidates"].duplicate()
	var periodic_rival_offers: Array = periodic_rival["deck_state"]["candidates"].duplicate()
	var periodic_selection: Array = periodic_player_offers.slice(0, 3)
	battle.draft_panel.confirmation_requested.emit(periodic_selection)
	await get_tree().process_frame
	var final_state: Dictionary = battle.state.duplicate(true)
	var hit_event := _first_event(action_events, "hit")
	var phase_boundaries := _phase_boundaries(action_events)
	var output := {
		"schema_version": 1,
		"status": "detached_source_opening_action_periodic_draft_viewport_probe",
		"capture_engine": String(Engine.get_version_info().get("string", "")),
		"scenario_id": String(state.get("scenario_id", "")),
		"battle_id": battle_id,
		"preview_seed": int(state.get("world_seed", -1)),
		"candidate_content_hash": String(state.get("content_hash", "")),
		"ruleset_id": String(state.get("ruleset_id", "")),
		"temporary_projection": "A centerline; no runtime promotion",
		"opening_draft": {
			"opened_at_tick": 0,
			"player_offer_count": player_offers.size(),
			"player_distinct_skills": player_opening_skills,
			"player_selected_instances": player_selection,
			"rival_source_card_count": rival_instances.size(),
			"rival_source_skills": rival_source_skills,
			"rival_auto_prepared_count": rival_deck["prepared"].size(),
			"rival_visible_candidate_count": rival_offers.size(),
			"phase_after_confirmation": "action",
		},
		"core_action": {
			"skill_id": HENGSAO_SKILL,
			"profile_ticks": action_profile,
			"active_capture_tick": active_capture_tick,
			"phase_boundaries": phase_boundaries,
			"hit_event": hit_event,
			"player_final_phase_tick": int(state_after_action["combat_tick"]),
			"rival_hp_after_action": int(state_after_action["actors"]["rival"]["stats"]["hp"]),
			"rival_poise_after_action": int(state_after_action["actors"]["rival"]["stats"]["poise"]),
		},
		"periodic_draft": {
			"opened_at_tick": int(periodic_state["combat_tick"]),
			"phase": String(periodic_state["phase"]),
			"player_offer_count": periodic_player_offers.size(),
			"player_offers": _offered_skills(periodic_player_offers,
				periodic_player["deck_state"]["skill_by_instance"]),
			"rival_offer_count": periodic_rival_offers.size(),
			"rival_offers": _offered_skills(periodic_rival_offers,
				periodic_rival["deck_state"]["skill_by_instance"]),
			"hp": {"world_player": int(periodic_player["stats"]["hp"]),
				"rival": int(periodic_rival["stats"]["hp"])},
			"action_phases": {"world_player": String(periodic_player["action_phase"]),
				"rival": String(periodic_rival["action_phase"])},
			"player_selection": periodic_selection,
			"phase_after_commit": String(final_state.get("phase", "")),
			"next_draft_tick": int(final_state.get("next_draft_tick", -1)),
		},
		"captures": _captures.duplicate(true),
		"source_hashes": _source_hashes(),
		"limits": [
			"This is a scripted Godot viewport and reducer route; no human playtest was performed.",
			"The reducer advances the 600-tick interval immediately; this is not a 10-second real-time cadence review.",
			"The centerline is an experimental source-zone projection, not a selected or promoted map.",
			"The detached candidate does not test world entry, save, settlement, rewards, or combat balance.",
		],
		"errors": _errors.duplicate(),
		"ok": _errors.is_empty() and not hit_event.is_empty()
			and int(periodic_state.get("combat_tick", -1)) == PERIODIC_TICK
			and String(periodic_state.get("phase", "")) == "draft"
			and int(final_state.get("next_draft_tick", -1)) == PERIODIC_TICK * 2
	}
	_write_report(output)
	battle.set_physics_process(false)
	get_tree().quit(0 if bool(output["ok"]) else 1)


func _capture_viewport(key: String, path: String) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	var image := get_viewport().get_texture().get_image()
	var save_error := image.save_png(path)
	_captures[key] = {"path": "godot/" + path.trim_prefix("res://"),
		"size_px": [image.get_width(), image.get_height()], "save_error": save_error,
		"sha256": _sha256(path)}
	if save_error != OK:
		_errors.append("viewport save failed for %s: %d" % [key, save_error])


func _action_profile(actor: Dictionary) -> Array[int]:
	return [int(actor.get("action_windup_ticks", -1)),
		int(actor.get("action_active_ticks", -1)), int(actor.get("action_recovery_ticks", -1))]


func _distinct_skills(card_ids: Array, skill_by_instance: Dictionary) -> Array[String]:
	var skills: Array[String] = []
	for card_id_value in card_ids:
		var skill_id := String(skill_by_instance.get(String(card_id_value), ""))
		if not skills.has(skill_id):
			skills.append(skill_id)
	return skills


func _select_three_distinct(card_ids: Array, skill_by_instance: Dictionary,
		core_skill_id: String) -> Array[String]:
	var selected: Array[String] = []
	var selected_skills: Array[String] = []
	for card_id_value in card_ids:
		var card_id := String(card_id_value)
		if String(skill_by_instance.get(card_id, "")) == core_skill_id:
			selected.append(card_id)
			selected_skills.append(core_skill_id)
			break
	for card_id_value in card_ids:
		var card_id := String(card_id_value)
		var skill_id := String(skill_by_instance.get(card_id, ""))
		if not selected_skills.has(skill_id):
			selected.append(card_id)
			selected_skills.append(skill_id)
		if selected.size() == 3:
			break
	return selected


func _offered_skills(card_ids: Array, skill_by_instance: Dictionary) -> Array[Dictionary]:
	var offers: Array[Dictionary] = []
	for card_id_value in card_ids:
		var card_id := String(card_id_value)
		offers.append({"instance_id": card_id,
			"skill_id": String(skill_by_instance.get(card_id, ""))})
	return offers


func _first_event(events: Array[Dictionary], kind: String) -> Dictionary:
	for event: Dictionary in events:
		if String(event.get("kind", "")) == kind:
			return event.duplicate(true)
	return {}


func _phase_boundaries(events: Array[Dictionary]) -> Dictionary:
	var boundaries := {}
	for event: Dictionary in events:
		if String(event.get("kind", "")) == "phase_changed" \
				and String(event.get("actor_id", "")) == "world_player":
			boundaries[String(event.get("to", ""))] = int(event.get("tick", -1))
	return boundaries


func _source_hashes() -> Array[Dictionary]:
	var hashes: Array[Dictionary] = []
	for path: String in HASHED_SOURCE_PATHS:
		hashes.append({"path": "godot/" + path.trim_prefix("res://"), "sha256": _sha256(path)})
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
	return context.finish().hex_encode()


func _write_report(result: Dictionary) -> void:
	var file := FileAccess.open(OUTPUT_REPORT, FileAccess.WRITE)
	if file == null:
		push_error("could not write combined B01 playtest report")
		return
	file.store_string(JSON.stringify(result, "\t") + "\n")
	file.close()
	print(JSON.stringify({"ok": result.get("ok", false), "report_path": OUTPUT_REPORT,
		"captures": _captures, "errors": _errors}))


func _fail(message: String) -> void:
	_errors.append(message)
	_write_report({"schema_version": 1, "status": "failed", "ok": false,
		"errors": _errors.duplicate()})
	get_tree().quit(1)
