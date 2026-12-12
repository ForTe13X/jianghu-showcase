extends Control
## Godot viewport probe for the detached B01 second draft at the inherited 600-tick deadline.

const OUTPUT_IMAGE := "res://reports/next_stage/b01/b01_periodic_draft_tick600_20261007.png"
const OUTPUT_REPORT := "res://reports/next_stage/b01/b01_periodic_draft_probe_20261007.json"
const PERIOD_TICKS := 600
const HASHED_SOURCE_PATHS: Array[String] = [
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/scenarios.json",
	"res://labs/combat_rt_lab/runtime/rt_content_loader.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/runtime/deck_rules.gd",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://reports/next_stage/b01/periodic_draft_capture_probe.gd",
	"res://reports/next_stage/b01/b01_periodic_draft_capture_probe.tscn",
]

var _errors: Array[String] = []


func _ready() -> void:
	call_deferred("_run_probe")


func _run_probe() -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	var battle := get_node("Playtest") as RtBattleSession
	if battle == null or battle.state.is_empty():
		_fail("B01 playtest session did not initialize")
		return
	battle.set_physics_process(false)
	var opening_state: Dictionary = battle.state.duplicate(true)
	var opening_tick := int(opening_state.get("combat_tick", -1))
	var opening_draft := _actor_profiles(opening_state, ["rival", "world_player"])
	var player: Dictionary = opening_state.get("actors", {}).get("world_player", {})
	var player_offers: Array = player.get("deck_state", {}).get("candidates", [])
	if player_offers.size() != 5:
		_fail("player opening draft did not contain five candidate cards")
		return
	var selected_player: Array = player_offers.slice(0, mini(3, player_offers.size()))
	battle.draft_panel.confirmation_requested.emit(selected_player)
	await get_tree().process_frame
	if String(battle.state.get("phase", "")) != "action":
		_fail("normal player draft confirmation did not close both initial drafts")
		return
	var after_first := _actor_profiles(battle.state, ["rival", "world_player"])
	var tick_after_first := int(battle.state.get("combat_tick", -1))
	var next_draft_tick := int(battle.state.get("next_draft_tick", -1))
	if tick_after_first != opening_tick or next_draft_tick - tick_after_first != PERIOD_TICKS:
		_fail("initial draft did not schedule the selected 600-tick interval")
		return
	var steps_to_deadline := 0
	while int(battle.state.get("combat_tick", -1)) < next_draft_tick \
			and steps_to_deadline <= PERIOD_TICKS:
		var advanced: Dictionary = battle._run_recorded_step([])
		if not advanced.get("ok", false):
			_fail("reducer rejected an idle candidate tick: " + str(advanced.get("diagnostics", [])))
			return
		battle.state = advanced["state"]
		steps_to_deadline += 1
	if int(battle.state.get("combat_tick", -1)) != next_draft_tick:
		_fail("candidate tick sequence did not reach the next draft deadline")
		return
	var opened: Dictionary = battle._run_recorded_step([])
	if not opened.get("ok", false):
		_fail("reducer rejected the periodic draft opening")
		return
	battle.state = opened["state"]
	battle._refresh()
	if String(battle.state.get("phase", "")) != "draft":
		_fail("periodic draft did not open at its scheduled tick")
		return
	await get_tree().process_frame
	await get_tree().process_frame
	var image := get_viewport().get_texture().get_image()
	var save_error := image.save_png(OUTPUT_IMAGE)
	if save_error != OK:
		_fail("could not save the Godot viewport image")
		return
	var second_state: Dictionary = battle.state.duplicate(true)
	var second_draft := _actor_profiles(second_state, ["rival", "world_player"])
	var hp_after_idle := {
		"world_player": int(second_state["actors"]["world_player"]["stats"]["hp"]),
		"rival": int(second_state["actors"]["rival"]["stats"]["hp"]),
	}
	var action_phases := {
		"world_player": String(second_state["actors"]["world_player"].get("action_phase", "")),
		"rival": String(second_state["actors"]["rival"].get("action_phase", "")),
	}
	var selected_second: Array = second_state["actors"]["world_player"]["deck_state"]["candidates"].slice(0, 3)
	battle.draft_panel.confirmation_requested.emit(selected_second)
	await get_tree().process_frame
	var next_tick_after_second := int(battle.state.get("next_draft_tick", -1))
	var source_hashes := _source_hashes()
	var result := {
		"schema_version": 1,
		"status": "detached_periodic_draft_viewport_probe",
		"capture_engine": String(Engine.get_version_info().get("string", "")),
		"scenario_id": String(second_state.get("scenario_id", "")),
		"battle_id": String(second_state.get("battle_id", "")),
		"preview_seed": int(second_state.get("world_seed", -1)),
		"candidate_content_hash": String(second_state.get("content_hash", "")),
		"ruleset_id": String(second_state.get("ruleset_id", "")),
		"configured_period_ticks": PERIOD_TICKS,
		"tick_rate_hz": int(second_state.get("ruleset", {}).get("tick_rate_hz", 0)),
		"first_draft": {
			"opened_at_tick": opening_tick,
			"actor_profiles": opening_draft,
			"player_selection": selected_player,
			"actor_profiles_after_commit": after_first,
		},
		"periodic_draft": {
			"ticks_advanced_without_commands": steps_to_deadline,
			"open_call_at_tick": int(second_state.get("combat_tick", -1)),
			"phase": String(second_state.get("phase", "")),
			"pending_actors": second_state.get("draft_pending_actors", []),
			"actor_profiles": second_draft,
			"actor_hp_after_idle": hp_after_idle,
			"actor_action_phase_after_idle": action_phases,
			"events": opened.get("events", []),
		},
		"second_draft_commit": {
			"player_selected": selected_second,
			"phase_after_commit": String(battle.state.get("phase", "")),
			"next_draft_tick": next_tick_after_second,
		},
		"capture": {
			"path": "godot/reports/next_stage/b01/b01_periodic_draft_tick600_20261007.png",
			"size_px": [image.get_width(), image.get_height()],
			"save_error": save_error,
			"sha256": _sha256(OUTPUT_IMAGE),
		},
		"source_hashes": source_hashes,
		"limits": [
			"This is a scripted Godot viewport and reducer route; no human playtest was performed.",
			"The reducer advances 600 logical ticks immediately for evidence capture; it is not a 10-second wall-clock recording.",
			"The candidate keeps its inherited 600-tick value; this probe does not validate its gameplay balance.",
		],
		"errors": _errors.duplicate(),
		"ok": _errors.is_empty() and next_tick_after_second == PERIOD_TICKS * 2 \
			and int(battle.state.get("combat_tick", -1)) == PERIOD_TICKS,
	}
	_write_report(result)
	battle.set_physics_process(false)
	get_tree().quit(0 if bool(result["ok"]) else 1)


func _actor_profiles(state: Dictionary, actor_ids: Array[String]) -> Dictionary:
	var profiles: Dictionary = {}
	for actor_id: String in actor_ids:
		var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
		var deck_state: Dictionary = actor.get("deck_state", {})
		var skill_by_instance: Dictionary = deck_state.get("skill_by_instance", {})
		var profiles_for_cards: Array[Dictionary] = []
		for instance_value in deck_state.get("candidates", []):
			var instance_id := String(instance_value)
			profiles_for_cards.append({"instance_id": instance_id,
				"skill_id": String(skill_by_instance.get(instance_id, ""))})
		profiles[actor_id] = {
			"deck_id": String(actor.get("deck_id", "")),
			"offer_count": profiles_for_cards.size(),
			"offers": profiles_for_cards,
			"prepared": deck_state.get("prepared", []).duplicate(),
			"draw_count": (deck_state.get("draw", []) as Array).size(),
			"discard_count": (deck_state.get("discard", []) as Array).size(),
		}
	return profiles


func _source_hashes() -> Array[Dictionary]:
	var hashes: Array[Dictionary] = []
	for path: String in HASHED_SOURCE_PATHS:
		hashes.append({"path": "godot/" + path.trim_prefix("res://"),
			"sha256": _sha256(path)})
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
		push_error("could not write periodic draft probe report")
		return
	file.store_string(JSON.stringify(result, "\t") + "\n")
	file.close()
	print(JSON.stringify({"ok": result.get("ok", false), "report_path": OUTPUT_REPORT,
		"capture_path": OUTPUT_IMAGE, "tick": result.get("periodic_draft", {}).get("open_call_at_tick", -1),
		"errors": result.get("errors", [])}))


func _fail(message: String) -> void:
	_errors.append(message)
	_write_report({"schema_version": 1, "status": "failed", "ok": false,
		"errors": _errors.duplicate()})
	get_tree().quit(1)
