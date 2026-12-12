class_name RtObjectiveRules
extends RefCounted
## Objective progress and terminal outcomes for isolated real-time battles.

const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const ESCAPE_TICKS := 90
const DeckRules = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")


static func resolve_tick(state: Dictionary, tick: int, hit_events: Array[Dictionary]) -> Dictionary:
	if not ["escape", "defeat_or_escape"].has(String(state.get("objective", ""))) \
			or not String(state.get("terminal_result", "")).is_empty():
		return {"ok": true, "state": state, "events": []}
	var damaged: Dictionary = {}
	for event in hit_events:
		if String(event.get("target_id", "")).is_empty() or int(event.get("damage", 0)) <= 0:
			continue
		damaged[String(event["target_id"])] = true
	var deltas: Array[WorldDelta] = []
	var events: Array[Dictionary] = []
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if String(actor.get("side", "")) != "player" or bool(actor.get("is_escaped", false)) \
				or bool(actor.get("is_downed", false)):
			continue
		var at_exit := _contains_cell(state.get("escape_cells", []),
			[int(actor["cell_x"]), int(actor["cell_y"])])
		var controlled := tick < int(actor.get("hard_cc_until_tick", 0))
		var can_progress := at_exit and not bool(actor["is_moving"]) \
			and String(actor.get("lightness_phase", "idle")) == "idle" \
			and not bool(actor.get("lightness_pending_downed", false)) \
			and not bool(actor.get("has_move_intent", false)) and not controlled \
			and not damaged.has(actor_id) and int(actor["stats"]["hp"]) > 0
		if not can_progress:
			if int(actor.get("escape_progress", 0)) > 0:
				deltas.append(_actor_delta(actor_id, "escape_progress", 0))
				events.append({"kind": "escape_progress_reset", "tick": tick,
					"actor_id": actor_id, "reason": _reset_reason(at_exit, controlled, damaged.has(actor_id))})
			continue
		var next_progress: int = int(actor.get("escape_progress", 0)) + 1
		deltas.append(_actor_delta(actor_id, "escape_progress", next_progress))
		if next_progress < ESCAPE_TICKS:
			continue
		deltas.append(_actor_delta(actor_id, "is_escaped", true))
		deltas.append(_delta("occupancy", "remove",
			RtGridRules.occupancy_entry([int(actor["cell_x"]), int(actor["cell_y"])], actor_id)))
		deltas.append_array(DeckRules.finish_action_deltas(state, actor_id, "escaped"))
		events.append({"kind": "actor_escaped", "tick": tick, "actor_id": actor_id,
			"casualties_remaining": _downed_party_ids(state)})
	if not deltas.is_empty():
		state = _apply(state, deltas)
		if state.is_empty():
			return {"ok": false, "state": {}, "events": [], "diagnostic": "escape progress reducer rejected deltas"}
	var terminal := _escape_terminal_result(state, tick)
	if not terminal.is_empty() and String(state["terminal_result"]).is_empty():
		state = _apply(state, [_delta("terminal_result", "set", terminal)])
		if state.is_empty():
			return {"ok": false, "state": {}, "events": [], "diagnostic": "escape terminal reducer rejected result"}
		events.append({"kind": "battle_finished", "tick": tick, "result": terminal})
	return {"ok": true, "state": state, "events": events}


static func _escape_terminal_result(state: Dictionary, tick: int) -> String:
	var escape_actor_id := String(state.get("escape_actor_id", "hero"))
	if not state["actors"].has(escape_actor_id):
		return ""
	var hero: Dictionary = state["actors"][escape_actor_id]
	var living_players := 0
	var living_enemies := 0
	var all_living_players_escaped := true
	for actor_id: String in state["actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		if not Participation.hostile(state, actor_id) or bool(actor.get("is_downed", false)) or int(actor["stats"]["hp"]) <= 0:
			continue
		if String(actor["side"]) == "player":
			living_players += 1
			if not bool(actor.get("is_escaped", false)):
				all_living_players_escaped = false
		else:
			living_enemies += 1
	if bool(hero.get("is_downed", false)) or int(hero["stats"]["hp"]) <= 0:
		var last_enemy_downed_tick := -1
		for enemy_id: String in state["actors"]:
			var actor: Dictionary = state["actors"][enemy_id]
			if (not Participation.enabled(state.get("ruleset")) or Participation.hostile(state, enemy_id)) \
					and String(actor["side"]) == "enemy" and bool(actor.get("is_downed", false)):
				last_enemy_downed_tick = maxi(last_enemy_downed_tick, int(actor.get("downed_tick", -1)))
		return "draw" if living_players == 0 and living_enemies == 0 \
			and int(hero.get("downed_tick", -1)) == tick \
			and last_enemy_downed_tick == int(hero.get("downed_tick", -2)) else "defeat"
	if living_players == 0 and living_enemies == 0:
		return "draw"
	if bool(hero.get("is_escaped", false)) and all_living_players_escaped:
		return "escape"
	return ""


static func _downed_party_ids(state: Dictionary) -> Array[String]:
	var result: Array[String] = []
	for actor_id in state["actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		if String(actor["side"]) == "player" and bool(actor.get("is_downed", false)):
			result.append(String(actor_id))
	result.sort()
	return result


static func _contains_cell(cells: Array, cell: Array) -> bool:
	for candidate in cells:
		if candidate == cell:
			return true
	return false


static func _reset_reason(_at_exit: bool, controlled: bool, took_damage: bool) -> String:
	if took_damage:
		return "positive_hp_damage"
	if controlled:
		return "hard_control"
	return "left_or_unable"


static func _actor_delta(actor_id: String, field: String, value: Variant) -> WorldDelta:
	return _delta("actors.%s.%s" % [actor_id, field], "set", value)


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-12 escape objective"})


static func _apply(state: Dictionary, deltas: Array[WorldDelta]) -> Dictionary:
	var result: Variant = Reducer.apply(state, deltas)
	return result if typeof(result) == TYPE_DICTIONARY else {}
