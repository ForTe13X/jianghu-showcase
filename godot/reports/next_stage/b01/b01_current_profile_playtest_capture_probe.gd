extends Control
## One detached B01 route for offers, selected action profiles, movement, and tick-600 draft.

const OUTPUT_REPORT := "res://reports/next_stage/b01/b01_current_profile_playtest_evidence_20261007.json"
const OUTPUT_TRANSCRIPT := "res://reports/next_stage/b01/b01_current_profile_playtest_transcript_20261007.json"
const OUTPUT_DIRECTORY := "res://reports/next_stage/b01/"
const SECOND_DRAFT_TICK := 600
const PLAYER_ID := "world_player"
const RIVAL_ID := "rival"
const SCENARIO_ID := "rt.scenario.b01_world_duel_baseline_hold_timing"
const BATTLE_ID := "rt.battle.b01_world_duel_baseline_hold_timing"
const WORLD_SEED := 71000
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const SKILL_IDS := {
	"hengsao": "rt.skill.world_candidate_hengsao_qianjun",
	"liuye": "rt.skill.world_candidate_liuye_feidao",
	"hantan": "rt.skill.world_candidate_hantan_zhang",
	"pofeng": "rt.skill.world_candidate_pofeng_dao",
	"pudao": "rt.skill.world_candidate_pudao_kan",
}
const HASHED_SOURCE_PATHS: Array[String] = [
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/rulesets.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/skills.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/decks.json",
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1/scenarios.json",
	"res://labs/combat_rt_lab/runtime/rt_content_loader.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_factory.gd",
	"res://labs/combat_rt_lab/runtime/rt_battle_step.gd",
	"res://labs/combat_rt_lab/runtime/action_rules.gd",
	"res://labs/combat_rt_lab/runtime/hit_rules.gd",
	"res://labs/combat_rt_lab/runtime/deck_rules.gd",
	"res://labs/combat_rt_lab/runtime/snapshot_codec.gd",
	"res://labs/combat_rt_lab/presentation/battle_session.gd",
	"res://game/battle/b01_world_sparring_duel_baseline_hold_playtest.tscn",
	"res://reports/next_stage/b01/b01_current_profile_playtest_capture_probe.gd",
	"res://reports/next_stage/b01/b01_current_profile_playtest_capture_probe.tscn",
	"res://tests/unit/test_world_sparring_duel_playtest.gd",
]

var _battle: RtBattleSession
var _transcript: Dictionary = {}
var _errors: Array[String] = []
var _events: Array[Dictionary] = []
var _eventful_steps: Array[Dictionary] = []
var _action_runs: Array[Dictionary] = []
var _captures: Array[Dictionary] = []
var _movement_runs: Array[Dictionary] = []
var _idle_step_count := 0
var _request_counter := 0
var _step_count := 0


func _ready() -> void:
	call_deferred("_run_probe")


func _run_probe() -> void:
	var started_msec := Time.get_ticks_msec()
	_battle = get_node_or_null("Playtest") as RtBattleSession
	if _battle == null:
		_errors.append("detached B01 playtest session did not initialize")
		_finish(started_msec, {}, {})
		return
	# Stop the presentation's automatic non-player draft confirmation before its first process tick.
	_battle.set_process(false)
	_battle.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	if _battle.state.is_empty():
		_errors.append("detached B01 playtest session did not initialize")
		_finish(started_msec, {}, {})
		return
	# The presentation auto-confirms every non-hero opening draft during _ready. Rebuild
	# through the public fixture loader/factory so this detached test begins with both
	# actors' canonical four/five offers, then keep the session paused for scripted steps.
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if content == null:
		_errors.append("could not reload the B01 fixture for detached initial-state construction")
		_finish(started_msec, {}, {})
		return
	var factory_state: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, WORLD_SEED)
	if typeof(factory_state) != TYPE_DICTIONARY or factory_state.is_empty():
		_errors.append("the B01 fixture factory could not reconstruct its detached opening state")
		_finish(started_msec, {}, {})
		return
	_battle.state = factory_state
	_battle._refresh()
	var initial_state: Dictionary = _battle.state.duplicate(true)
	if String(initial_state.get("scenario_id", "")) != SCENARIO_ID:
		_errors.append("the baseline two-cell scenario did not load")
		_finish(started_msec, initial_state, {})
		return
	var initial_summary := _state_summary(initial_state)
	var transcript_start: Dictionary = SnapshotCodec.begin(initial_state)
	if not transcript_start.get("ok", false):
		_errors.append("could not begin replay transcript: " + str(transcript_start.get("diagnostic", "")))
		_finish(started_msec, initial_state, initial_summary)
		return
	_transcript = transcript_start["transcript"]
	var opening_player_offers := _offer_summary(PLAYER_ID)
	var opening_rival_offers := _offer_summary(RIVAL_ID)
	if opening_player_offers.size() != 5 or opening_rival_offers.size() != 4:
		_errors.append("manual target-hold scene did not expose the expected 5/4 opening offers")
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
		})
		return
	await _capture("opening_offers", "b01_current_profile_opening_offers_20261007.png")
	var player_selection: Array[String] = [
		_find_offer(PLAYER_ID, SKILL_IDS["hengsao"]),
		_find_offer(PLAYER_ID, SKILL_IDS["liuye"]),
		_find_offer(PLAYER_ID, SKILL_IDS["pofeng"]),
	]
	var rival_pofeng := _instances_for_skill(RIVAL_ID, SKILL_IDS["pofeng"])
	var rival_pudao := _instances_for_skill(RIVAL_ID, SKILL_IDS["pudao"])
	if player_selection.has("") or rival_pofeng.size() != 2 or rival_pudao.size() != 2:
		_errors.append("the offers did not contain the exact selected source skills and two-copy rival deck: player=" \
			+ str(opening_player_offers) + " rival=" + str(opening_rival_offers))
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
		})
		return
	var rival_selection: Array[String] = [rival_pofeng[0], rival_pudao[0], rival_pofeng[1]]
	var first_draft_commands: Array[Dictionary] = [
		_draft_command(PLAYER_ID, player_selection, "manual", "combined_player_draft_1"),
		_draft_command(RIVAL_ID, rival_selection, "npc", "combined_rival_draft_1"),
	]
	var first_draft_result := await _step(first_draft_commands)
	if not first_draft_result.get("ok", false) or String(_battle.state.get("phase", "")) != "action":
		_errors.append("opening draft commit failed: " + str(first_draft_result.get("diagnostics", [])))
		_finish(started_msec, initial_state, initial_summary)
		return
	await _capture("opening_action", "b01_current_profile_opening_action_20261007.png")
	var deck_selection := {
		"player_order": player_selection,
		"player_skill_order": [SKILL_IDS["hengsao"], SKILL_IDS["liuye"], SKILL_IDS["pofeng"]],
		"rival_order": rival_selection,
		"rival_skill_order": [SKILL_IDS["pofeng"], SKILL_IDS["pudao"], SKILL_IDS["pofeng"]],
		"policy_note": "This is a deliberate candidate test order, not a production deck-order recommendation.",
	}
	if not await _play_card(PLAYER_ID, player_selection[0], RIVAL_ID,
			"hengsao", "b01_current_profile_hengsao_core"):
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
			"deck_selection": deck_selection,
			"movement": _movement_runs,
		})
		return
	var retreat := await _move_player_to_cell([0, 1], "retreat_to_projectile_lane")
	if not retreat.get("ok", false):
		_errors.append("the player could not create two-cell projectile spacing")
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
			"deck_selection": deck_selection,
			"movement": _movement_runs,
		})
		return
	if not await _play_card(PLAYER_ID, player_selection[1], RIVAL_ID,
			"liuye", "b01_current_profile_liuye"):
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
			"deck_selection": deck_selection,
			"movement": _movement_runs,
		})
		return
	var move_result := await _move_player_to_cell([1, 1], "reapproach_for_melee")
	if not move_result.get("ok", false):
		_errors.append("the candidate route could not move to the adjacent contact cell")
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
			"deck_selection": deck_selection,
			"movement": _movement_runs,
		})
		return
	for rival_index in range(3):
		if not await _play_card(RIVAL_ID, rival_selection[rival_index], PLAYER_ID,
				"rival_%s_%d" % ["pofeng" if rival_index != 1 else "pudao", rival_index + 1],
				"b01_current_profile_rival_%d" % (rival_index + 1)):
			_finish(started_msec, initial_state, initial_summary, {
				"opening_player_offers": opening_player_offers,
				"opening_rival_offers": opening_rival_offers,
				"deck_selection": deck_selection,
				"movement": _movement_runs,
			})
			return
	if not await _play_card(PLAYER_ID, player_selection[2], RIVAL_ID,
			"pofeng", "b01_current_profile_player_pofeng"):
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
			"deck_selection": deck_selection,
			"movement": _movement_runs,
		})
		return
	var tick_before_period := int(_battle.state.get("combat_tick", -1))
	if tick_before_period < 0 or tick_before_period >= SECOND_DRAFT_TICK:
		_errors.append("action route did not finish before the inherited periodic draft")
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
			"deck_selection": deck_selection,
			"movement": _movement_runs,
		})
		return
	while int(_battle.state.get("combat_tick", -1)) < SECOND_DRAFT_TICK:
		var idle_result := await _step([])
		if not idle_result.get("ok", false):
			_errors.append("the 60 Hz reducer route failed before tick 600: " + str(idle_result.get("diagnostics", [])))
			_finish(started_msec, initial_state, initial_summary, {
				"opening_player_offers": opening_player_offers,
				"opening_rival_offers": opening_rival_offers,
				"deck_selection": deck_selection,
				"movement": _movement_runs,
			})
			return
	var periodic_open := await _step([])
	if not periodic_open.get("ok", false) or String(_battle.state.get("phase", "")) != "draft":
		_errors.append("the inherited second draft did not open at tick 600")
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
			"deck_selection": deck_selection,
			"movement": _movement_runs,
		})
		return
	var periodic_player_offers := _offer_summary(PLAYER_ID)
	var periodic_rival_offers := _offer_summary(RIVAL_ID)
	await _capture("periodic_draft_tick600", "b01_current_profile_periodic_draft_tick600_20261007.png")
	var second_player_selection: Array[String] = _candidate_ids(PLAYER_ID).slice(0, 3)
	var second_rival_selection: Array[String] = _candidate_ids(RIVAL_ID).slice(0, 3)
	var second_draft := await _step([
		_draft_command(PLAYER_ID, second_player_selection, "manual", "combined_player_draft_2"),
		_draft_command(RIVAL_ID, second_rival_selection, "npc", "combined_rival_draft_2"),
	])
	if not second_draft.get("ok", false) or String(_battle.state.get("phase", "")) != "action":
		_errors.append("second draft commit failed: " + str(second_draft.get("diagnostics", [])))
		_finish(started_msec, initial_state, initial_summary, {
			"opening_player_offers": opening_player_offers,
			"opening_rival_offers": opening_rival_offers,
			"deck_selection": deck_selection,
			"movement": _movement_runs,
			"periodic_player_offers": periodic_player_offers,
			"periodic_rival_offers": periodic_rival_offers,
		})
		return
	await _capture("post_periodic_draft_action", "b01_current_profile_post_periodic_action_20261007.png")
	var periodic_result := {
		"opened_at_tick": int(_battle.state.get("combat_tick", -1)),
		"pending_actors": periodic_open.get("state", {}).get("draft_pending_actors", []),
		"player_offers": periodic_player_offers,
		"rival_offers": periodic_rival_offers,
		"player_hp_poise_before_second_commit": _actor_summary(PLAYER_ID),
		"rival_hp_poise_before_second_commit": _actor_summary(RIVAL_ID),
		"second_player_selection": second_player_selection,
		"second_rival_selection": second_rival_selection,
		"phase_after_commit": String(_battle.state.get("phase", "")),
		"next_draft_tick_after_commit": int(_battle.state.get("next_draft_tick", -1)),
	}
	_finish(started_msec, initial_state, initial_summary, {
		"opening_player_offers": opening_player_offers,
		"opening_rival_offers": opening_rival_offers,
		"deck_selection": deck_selection,
		"movement": _movement_runs,
		"periodic_draft": periodic_result,
	})


func _play_card(actor_id: String, card_id: String, target_id: String,
		label: String, capture_prefix: String) -> bool:
	var actor_before: Dictionary = _battle.state["actors"].get(actor_id, {})
	if actor_before.is_empty() or String(actor_before.get("action_phase", "")) != "idle":
		_errors.append("%s cannot start while %s is unavailable" % [actor_id, label])
		return false
	var event_start := _events.size()
	var start_tick := int(_battle.state.get("combat_tick", -1))
	var start_result := await _step([_command(actor_id, "play_prepared",
		{"card_instance_id": card_id, "target_id": target_id},
		"manual" if actor_id == PLAYER_ID else "npc", "combined_%s" % label)])
	var started := false
	for event: Dictionary in start_result.get("events", []):
		if String(event.get("kind", "")) == "action_started" \
				and String(event.get("actor_id", "")) == actor_id:
			started = true
			break
	if not start_result.get("ok", false) or not started:
		_errors.append("%s did not start at tick %d: %s" % [label, start_tick,
			str(start_result.get("diagnostics", []))])
		return false
	await _capture(label + "_windup", capture_prefix + "_windup_20261007.png")
	if not await _advance_to_phase(actor_id, "active"):
		_errors.append("%s did not enter its active phase" % label)
		return false
	await _capture(label + "_active", capture_prefix + "_active_20261007.png")
	if not await _advance_to_phase(actor_id, "recovery"):
		_errors.append("%s did not enter recovery" % label)
		return false
	if not await _advance_to_phase(actor_id, "idle"):
		_errors.append("%s did not complete recovery" % label)
		return false
	var action_events: Array = _events.slice(event_start)
	var phase_ticks := {"active": -1, "recovery": -1, "idle": -1}
	for event_value in action_events:
		if typeof(event_value) != TYPE_DICTIONARY:
			continue
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == "phase_changed" \
				and String(event.get("actor_id", "")) == actor_id:
			var phase_name := String(event.get("to", ""))
			if phase_ticks.has(phase_name):
				phase_ticks[phase_name] = int(event.get("tick", -1))
	var active_tick := int(phase_ticks["active"])
	var recovery_tick := int(phase_ticks["recovery"])
	var idle_tick := int(phase_ticks["idle"])
	_action_runs.append({
		"label": label,
		"actor_id": actor_id,
		"card_instance_id": card_id,
		"skill_id": String(actor_before.get("deck_state", {}).get("skill_by_instance", {}).get(card_id, "")),
		"speed": int(actor_before.get("stats", {}).get("speed", 0)),
		"start_tick": start_tick,
		"end_tick": int(_battle.state.get("combat_tick", -1)),
		"observed_phase_ticks": {
			"startup": active_tick - start_tick,
			"active": recovery_tick - active_tick,
			"recovery": idle_tick - recovery_tick,
			"cycle": idle_tick - start_tick,
		},
		"events": action_events,
		"actor_end_state": _actor_summary(actor_id),
	})
	return true


func _advance_to_phase(actor_id: String, target_phase: String) -> bool:
	for _guard in 180:
		if String(_battle.state.get("actors", {}).get(actor_id, {}).get("action_phase", "")) == target_phase:
			return true
		var result := await _step([])
		if not result.get("ok", false):
			return false
		for event: Dictionary in result.get("events", []):
			if String(event.get("kind", "")) == "phase_changed" \
					and String(event.get("actor_id", "")) == actor_id \
					and String(event.get("to", "")) == target_phase:
				return true
	return false


func _move_player_to_cell(destination: Array[int], label: String) -> Dictionary:
	var actor: Dictionary = _battle.state.get("actors", {}).get(PLAYER_ID, {})
	var origin := [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))]
	if destination.size() != 2 or abs(destination[0] - origin[0]) + abs(destination[1] - origin[1]) != 1:
		return {"ok": false, "diagnostic": "movement destination is not one cardinal cell away"}
	var result := await _step([_command(PLAYER_ID, "move", {"cell": destination}, "manual",
		"combined_%s" % label)])
	if not result.get("ok", false) or not bool(_battle.state["actors"][PLAYER_ID].get("is_moving", false)):
		return {"ok": false, "diagnostic": "player movement did not start"}
	await _capture(label + "_started", "b01_current_profile_%s_started_20261007.png" % label)
	for _guard in 24:
		if not bool(_battle.state["actors"][PLAYER_ID].get("is_moving", false)):
			break
		result = await _step([])
		if not result.get("ok", false):
			return {"ok": false, "diagnostic": str(result.get("diagnostics", []))}
	var end_actor: Dictionary = _battle.state["actors"][PLAYER_ID]
	if bool(end_actor.get("is_moving", false)) or [int(end_actor.get("cell_x", -1)),
			int(end_actor.get("cell_y", -1))] != destination:
		return {"ok": false, "diagnostic": "player did not arrive at the requested cell"}
	await _capture(label + "_complete", "b01_current_profile_%s_complete_20261007.png" % label)
	var movement := {"label": label, "from": origin, "to": destination.duplicate(),
		"arrival_tick": int(_battle.state.get("combat_tick", -1)),
		"move_ticks_per_cell": int(_battle.state.get("move_ticks_per_cell", -1))}
	_movement_runs.append(movement)
	return {"ok": true, "movement": movement}


func _step(commands: Array) -> Dictionary:
	await get_tree().physics_frame
	var before: Dictionary = _battle.state
	var tick_before := int(before.get("combat_tick", -1))
	var result: Dictionary = BattleStep.step(before, commands)
	_step_count += 1
	if not result.get("ok", false):
		return result
	var recorded: Dictionary = SnapshotCodec.append_step(_transcript, before, commands, result)
	if not recorded.get("ok", false):
		_errors.append("replay transcript rejected step %d: %s" % [_step_count,
			str(recorded.get("diagnostic", "unknown"))])
		return {"ok": false, "state": {}, "events": [], "diagnostics": [str(recorded.get("diagnostic", "transcript failure"))]}
	_transcript = recorded["transcript"]
	_battle.state = result["state"]
	_battle._refresh()
	var step_events: Array = result.get("events", [])
	for event_value in step_events:
		if typeof(event_value) == TYPE_DICTIONARY:
			_events.append(event_value.duplicate(true))
	if not commands.is_empty() or not step_events.is_empty():
		_eventful_steps.append({
			"step_index": _step_count - 1,
			"tick_before": tick_before,
			"commands": commands.duplicate(true),
			"events": step_events.duplicate(true),
			"phase_after": String(_battle.state.get("phase", "")),
			"tick_after": int(_battle.state.get("combat_tick", -1)),
		})
	else:
		_idle_step_count += 1
	return result


func _command(actor_id: String, kind: String, payload: Dictionary, source: String,
		request_suffix: String) -> Dictionary:
	var actor: Dictionary = _battle.state.get("actors", {}).get(actor_id, {})
	_request_counter += 1
	return {
		"schema_version": 1,
		"battle_id": String(_battle.state.get("battle_id", "")),
		"delivery_tick": int(_battle.state.get("combat_tick", 0)),
		"seq": int(actor.get("last_command_seq", -1)) + 1,
		"request_id": "%s_%d" % [request_suffix, _request_counter],
		"actor_id": actor_id,
		"source": source,
		"kind": kind,
		"payload": payload.duplicate(true),
	}


func _draft_command(actor_id: String, card_ids: Array[String], source: String,
		request_id: String) -> Dictionary:
	return _command(actor_id, "draft_commit", {"card_instance_ids": card_ids}, source, request_id)


func _candidate_ids(actor_id: String) -> Array[String]:
	var actor: Dictionary = _battle.state.get("actors", {}).get(actor_id, {})
	var cards: Array[String] = []
	for value in actor.get("deck_state", {}).get("candidates", []):
		cards.append(String(value))
	return cards


func _find_offer(actor_id: String, skill_id: String) -> String:
	for card_id: String in _candidate_ids(actor_id):
		var actor: Dictionary = _battle.state["actors"][actor_id]
		if String(actor["deck_state"]["skill_by_instance"].get(card_id, "")) == skill_id:
			return card_id
	return ""


func _instances_for_skill(actor_id: String, skill_id: String) -> Array[String]:
	var instances: Array[String] = []
	for card_id: String in _candidate_ids(actor_id):
		var actor: Dictionary = _battle.state["actors"][actor_id]
		if String(actor["deck_state"]["skill_by_instance"].get(card_id, "")) == skill_id:
			instances.append(card_id)
	return instances


func _offer_summary(actor_id: String) -> Array[Dictionary]:
	var actor: Dictionary = _battle.state.get("actors", {}).get(actor_id, {})
	var skill_by_instance: Dictionary = actor.get("deck_state", {}).get("skill_by_instance", {})
	var result: Array[Dictionary] = []
	for card_id: String in _candidate_ids(actor_id):
		result.append({"instance_id": card_id,
			"skill_id": String(skill_by_instance.get(card_id, ""))})
	return result


func _actor_summary(actor_id: String) -> Dictionary:
	var actor: Dictionary = _battle.state.get("actors", {}).get(actor_id, {})
	var stats: Dictionary = actor.get("stats", {})
	return {
		"cell": [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))],
		"hp": int(stats.get("hp", -1)),
		"hp_max": int(stats.get("hp_max", -1)),
		"poise": int(stats.get("poise", -1)),
		"poise_max": int(stats.get("poise_max", -1)),
		"qi": int(stats.get("qi", -1)),
		"speed": int(stats.get("speed", 0)),
		"action_phase": String(actor.get("action_phase", "")),
		"prepared": actor.get("deck_state", {}).get("prepared", []).duplicate(),
		"discard": actor.get("deck_state", {}).get("discard", []).duplicate(),
		"draw": actor.get("deck_state", {}).get("draw", []).duplicate(),
		"cooldown_windows": actor.get("deck_state", {}).get("skill_cooldown_windows", []).duplicate(true),
		"action_delay_until_tick": int(actor.get("action_delay_until_tick", 0)),
	}


func _state_summary(state: Dictionary) -> Dictionary:
	var actors: Dictionary = {}
	for actor_id: String in [PLAYER_ID, RIVAL_ID]:
		var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
		var stats: Dictionary = actor.get("stats", {})
		actors[actor_id] = {
			"cell": [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))],
			"hp": int(stats.get("hp", -1)), "hp_max": int(stats.get("hp_max", -1)),
			"poise": int(stats.get("poise", -1)), "poise_max": int(stats.get("poise_max", -1)),
			"qi": int(stats.get("qi", -1)), "speed": int(stats.get("speed", 0)),
			"deck_id": String(actor.get("deck_id", "")),
			"offer_count": (actor.get("deck_state", {}).get("candidates", []) as Array).size(),
			"control_mode": String(actor.get("control_mode", "")),
		}
	return {
		"battle_id": String(state.get("battle_id", "")),
		"scenario_id": String(state.get("scenario_id", "")),
		"content_hash": String(state.get("content_hash", "")),
		"ruleset_id": String(state.get("ruleset_id", "")),
		"world_seed": int(state.get("world_seed", -1)),
		"tick_rate_hz": int(state.get("ruleset", {}).get("tick_rate_hz", 0)),
		"draft_period_ticks": int(state.get("ruleset", {}).get("draft_period_ticks", 0)),
		"next_draft_tick": int(state.get("next_draft_tick", -1)),
		"board": state.get("board", {}).duplicate(true),
		"combat_tick": int(state.get("combat_tick", -1)),
		"phase": String(state.get("phase", "")),
		"actors": actors,
	}


func _capture(label: String, filename: String) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	var image := get_viewport().get_texture().get_image()
	var path := OUTPUT_DIRECTORY + filename
	var save_error := image.save_png(path)
	if save_error != OK:
		_errors.append("viewport capture failed for %s with error %d" % [filename, save_error])
	_captures.append({
		"label": label,
		"path": "godot/reports/next_stage/b01/" + filename,
		"save_error": save_error,
		"size_px": [image.get_width(), image.get_height()],
		"sha256": _sha256(path),
		"combat_tick": int(_battle.state.get("combat_tick", -1)) if _battle != null else -1,
		"phase": String(_battle.state.get("phase", "")) if _battle != null else "",
	})


func _finish(started_msec: int, initial_state: Dictionary, initial_summary: Dictionary,
		extra: Dictionary = {}) -> void:
	var transcript_validation: Dictionary = SnapshotCodec.validate(_transcript) \
		if not _transcript.is_empty() else {"ok": false, "diagnostic": "transcript unavailable"}
	if not transcript_validation.get("ok", false) and _errors.is_empty():
		_errors.append("RtSnapshotCodec rejected the detached route transcript")
	var transcript_text := JSON.stringify(_transcript, "\t") + "\n" if not _transcript.is_empty() else ""
	var transcript_file := FileAccess.open(OUTPUT_TRANSCRIPT, FileAccess.WRITE) \
		if not transcript_text.is_empty() else null
	var transcript_sha := ""
	if transcript_file != null:
		transcript_file.store_string(transcript_text)
		transcript_file.close()
		transcript_sha = _sha256(OUTPUT_TRANSCRIPT)
	var report := {
		"schema_version": 1,
		"evidence_type": "detached_b01_current_profile_duel_candidate_preview",
		"capture_method": "Godot in-game ViewportTexture images; scripted commands through RtBattleStep at physics-frame cadence; no direct computer-use capture",
		"engine_version": String(Engine.get_version_info().get("string", "")),
		"git_head": _git_head(),
		"working_tree_note": "git_head records the base revision at capture; source hashes below pin the exact candidate and test bytes, including uncommitted edits.",
		"initial_state": initial_summary,
		"initial_state_hash": String(_transcript.get("initial_state_hash", "")),
		"scenario_id": String(initial_state.get("scenario_id", "")),
		"battle_id": String(initial_state.get("battle_id", "")),
		"world_seed": int(initial_state.get("world_seed", -1)),
		"candidate_content_hash": String(initial_state.get("content_hash", "")),
		"candidate_ruleset_id": String(initial_state.get("ruleset_id", "")),
		"opening_player_offers": extra.get("opening_player_offers", []),
		"opening_rival_offers": extra.get("opening_rival_offers", []),
		"deck_selection": extra.get("deck_selection", {}),
		"movement": extra.get("movement", {}),
		"actions": _action_runs,
		"periodic_draft": extra.get("periodic_draft", {}),
		"eventful_steps": _eventful_steps,
		"event_count": _events.size(),
		"reducer_step_count": _step_count,
		"command_free_steps": _idle_step_count,
		"wall_elapsed_ms": maxi(0, Time.get_ticks_msec() - started_msec),
		"transcript": {
			"path": "godot/reports/next_stage/b01/b01_current_profile_playtest_transcript_20261007.json",
			"sha256": transcript_sha,
			"validation": transcript_validation,
			"step_count": (_transcript.get("steps", []) as Array).size(),
			"final_state_hash": String(_transcript.get("final_state_hash", "")),
		},
		"captures": _captures,
		"source_hashes": _source_hashes(),
		"limits": [
			"Detached candidate scenario only; no canonical world build, save, settlement, or reward path was used.",
			"Card and movement commands are scripted; this is not an independent human playtest or a balance result.",
			"The logical route advances at Godot physics-frame cadence, but there is no continuous video recording in this slice.",
			"The alley cell projection and decorative exit marker remain provisional; the route does not prove source portal geometry or escape behavior.",
		],
		"errors": _errors.duplicate(),
		"ok": _errors.is_empty() and transcript_validation.get("ok", false) \
			and int(_battle.state.get("combat_tick", -1)) == SECOND_DRAFT_TICK \
			and int(_battle.state.get("next_draft_tick", -1)) == SECOND_DRAFT_TICK * 2 \
			and _captures.size() >= 10,
	}
	var report_file := FileAccess.open(OUTPUT_REPORT, FileAccess.WRITE)
	if report_file != null:
		report_file.store_string(JSON.stringify(report, "\t") + "\n")
		report_file.close()
	else:
		push_error("could not write current-profile B01 evidence report")
	print(JSON.stringify({
		"ok": report["ok"], "errors": report["errors"],
		"tick": _battle.state.get("combat_tick", -1) if _battle != null else -1,
		"steps": _step_count, "captures": _captures.size(),
		"report_path": OUTPUT_REPORT, "transcript_path": OUTPUT_TRANSCRIPT,
	}))
	if _battle != null:
		_battle.set_physics_process(false)
	get_tree().quit(0 if bool(report["ok"]) else 1)


func _source_hashes() -> Array[Dictionary]:
	var hashes: Array[Dictionary] = []
	for path: String in HASHED_SOURCE_PATHS:
		hashes.append({"path": "godot/" + path.trim_prefix("res://"), "sha256": _sha256(path)})
	return hashes


func _git_head() -> String:
	var output: Array = []
	var project_root := ProjectSettings.globalize_path("res://").trim_suffix("/").get_base_dir()
	var exit_code := OS.execute("git", ["-C", project_root, "rev-parse", "--short", "HEAD"], output, true)
	if exit_code != 0 or output.is_empty():
		return "unavailable"
	return String(output[0]).strip_edges()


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
