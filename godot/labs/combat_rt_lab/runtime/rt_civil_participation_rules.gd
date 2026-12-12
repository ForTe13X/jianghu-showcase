class_name RtCivilParticipationRules
extends RefCounted
## Opt-in participation and contact evidence only. The host owns cases and law.

const LegacyResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const POLICY := "neutral_retaliation_v1"
const PRECONTACT_POLICY := "wait_for_offense_v1"
const PROFILE := "civil_participation"
const MEMORY_KEYS := ["observer_actor_id", "target_actor_id", "sight_range_cells"]
const STATE_KEYS := ["schema_version", "offense_records", "memory_plan", "last_known_player_cell", "last_sighting_tick"]
const RECORD_KEYS := ["victim_actor_id", "trigger_kind", "trigger"]


static func enabled(rules: Variant) -> bool:
	return rules is Dictionary and typeof(rules.get("schema_version")) == TYPE_INT \
		and rules["schema_version"] >= 19 and rules.get("civil_participation_policy", "none") == POLICY


static func precontact_enabled(rules: Variant) -> bool:
	return enabled(rules) and rules["schema_version"] >= 21 \
		and rules.get("civil_precontact_policy", "none") == PRECONTACT_POLICY


## A newly admitted neutral scene is not a victory before any accepted offense.
## Existing hostile source bodies, even after downing, retain defeat semantics.
static func awaiting_first_offense(state: Dictionary) -> bool:
	if not precontact_enabled(state.get("ruleset")) \
			or not state.get("civil_participation", {}).get("offense_records", []).is_empty(): return false
	var waiting := false
	for actor: Dictionary in state.get("actors", {}).values():
		if actor.get("side") != "enemy": continue
		if actor.get(PROFILE) != "neutral_until_attacked": return false
		if not bool(actor.get("is_downed", false)) and not bool(actor.get("is_escaped", false)) \
				and not bool(actor.get("lightness_pending_downed", false)) \
				and int(actor.get("stats", {}).get("hp", 0)) > 0 \
				and int(actor.get("retaliation_started_tick", -1)) < 0:
			waiting = true
	return waiting


## Participation is separate from side and from explicit attack/hit legality.
static func hostile(state: Dictionary, actor_id: String) -> bool:
	if not enabled(state.get("ruleset")):
		return LegacyResponse.hostile(state, actor_id)
	var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
	if actor.is_empty(): return false
	return actor.get(PROFILE, "hostile") != "neutral_until_attacked" \
		or int(actor.get("retaliation_started_tick", -1)) >= 0


static func parse_memory(value: Variant, units: Array, opted_in: bool) -> Variant:
	if not value is Dictionary: return _invalid("participation memory must be an object")
	if value.is_empty(): return {}
	if not opted_in or not _exact(value, MEMORY_KEYS):
		return _invalid("participation memory keys or opt-in differ")
	var by_id := {}
	for unit: Dictionary in units: by_id[unit["unit_id"]] = unit
	var observer: Variant = value["observer_actor_id"]
	var target: Variant = value["target_actor_id"]
	if typeof(observer) != TYPE_STRING or typeof(target) != TYPE_STRING or observer == target \
			or not by_id.has(observer) or not by_id.has(target) \
			or by_id[observer].get("side") != "enemy" or by_id[observer].get("control_mode") != "npc" \
			or by_id[target].get("side") != "player" \
			or typeof(value["sight_range_cells"]) != TYPE_INT or value["sight_range_cells"] < 1 or value["sight_range_cells"] > 6:
		return _invalid("participation memory requires one source NPC/player and sight range1..6")
	return value.duplicate(true)


static func initial_state(memory_plan: Dictionary) -> Dictionary:
	return {"schema_version": 1, "offense_records": [], "memory_plan": memory_plan.duplicate(true),
		"last_known_player_cell": [], "last_sighting_tick": -1}


static func state_diagnostic(state: Dictionary) -> String:
	var actors: Variant = state.get("actors")
	if not actors is Dictionary:
		return "participation actors must be an object" if enabled(state.get("ruleset")) else ""
	if not enabled(state.get("ruleset")):
		if state.has("civil_participation"): return "participation state lacks ruleset opt-in"
		for actor: Variant in state.get("actors", {}).values():
			if actor is Dictionary and actor.has(PROFILE): return "participation actor lacks ruleset opt-in"
		return ""
	var ledger: Variant = state.get("civil_participation")
	if not _exact(ledger, STATE_KEYS) or typeof(ledger["schema_version"]) != TYPE_INT or ledger["schema_version"] != 1 \
			or not ledger["offense_records"] is Array or not ledger["last_known_player_cell"] is Array \
			or typeof(ledger["last_sighting_tick"]) != TYPE_INT:
		return "participation ledger keys or types differ"
	var units: Array = []
	var eligible := {}
	for id: Variant in state.get("actors", {}):
		var actor: Variant = state["actors"][id]
		if not actor is Dictionary: return "participation actor is invalid"
		var unit: Dictionary = actor.duplicate(true)
		unit["unit_id"] = id
		units.append(unit)
		if actor.get("side") == "player":
			if actor.has(PROFILE): return "player cannot carry NPC participation"
			continue
		if actor.get("side") != "enemy" or actor.get("control_mode") != "npc" \
				or not ["hostile", "neutral_until_attacked"].has(actor.get(PROFILE)):
			return "participation requires explicit enemy NPC profiles"
		eligible[id] = true
		if actor[PROFILE] == "hostile":
			if actor.has("retaliation_trigger_actor_id") or actor.has("retaliation_started_tick"):
				return "initially hostile NPC cannot carry a waiting trigger"
		elif not actor.has("retaliation_trigger_actor_id") or not actor.has("retaliation_started_tick"):
			return "neutral NPC lacks complete retaliation binding"
	var memory: Variant = parse_memory(ledger["memory_plan"], units, true)
	if memory == null: return "participation memory is invalid"
	var known: Array = ledger["last_known_player_cell"]
	var seen_tick: int = ledger["last_sighting_tick"]
	if seen_tick < -1 or seen_tick >= int(state.get("combat_tick", 0)) \
			or ((seen_tick == -1) != known.is_empty()) \
			or (not known.is_empty() and not _cell(known, state["board"])) \
			or (memory.is_empty() and (seen_tick >= 0 or not known.is_empty())):
		return "participation sight memory is inconsistent"
	var seen := {}
	for record: Variant in ledger["offense_records"]:
		if not _exact(record, RECORD_KEYS) or not _trigger_valid(state, record["trigger"], record["trigger_kind"], record["victim_actor_id"]) \
				or seen.has(record["victim_actor_id"]): return "participation victim evidence differs"
		var event: Dictionary = record["trigger"]
		var tick: int = event["start_tick"] if record["trigger_kind"] == "accepted_start" else event["tick"]
		if tick < 0 or tick >= int(state.get("combat_tick", 0)): return "participation offense tick differs"
		seen[record["victim_actor_id"]] = true
	if seen.size() > eligible.size(): return "participation has too many affected people"
	for id: String in eligible:
		var actor: Dictionary = state["actors"][id]
		if actor[PROFILE] != "neutral_until_attacked": continue
		if (int(actor["retaliation_started_tick"]) >= 0) != seen.has(id):
			return "participation retaliation lacks its actual victim record"
		if seen.has(id):
			for record: Dictionary in ledger["offense_records"]:
				if record["victim_actor_id"] != id: continue
				var event: Dictionary = record["trigger"]
				var tick: int = event["start_tick"] if record["trigger_kind"] == "accepted_start" else event["tick"]
				if actor["retaliation_started_tick"] != tick: return "participation retaliation tick differs from first contact"
	return ""


static func content_diagnostic(state: Dictionary, ruleset: Variant, scenario: Variant) -> String:
	# The loaded source owns the new terminal policy; a self-hashed checkpoint
	# cannot inject it into an old source or remove it from an opted-in source.
	var embedded: Variant = state.get("ruleset", {})
	if not embedded is Dictionary: return "civil precontact checkpoint ruleset is invalid"
	if embedded.has("civil_precontact_policy") != (ruleset.schema_version >= 21) \
			or (ruleset.schema_version >= 21 and (embedded.get("schema_version") != ruleset.schema_version \
			or embedded.get("civil_precontact_policy") != ruleset.civil_precontact_policy)):
		return "civil precontact checkpoint differs from loaded policy"
	var diagnostic := state_diagnostic(state)
	if not diagnostic.is_empty() or not enabled(state.get("ruleset")): return diagnostic
	if ruleset.civil_participation_policy != POLICY or scenario.schema_version < 20 \
			or state["civil_participation"]["memory_plan"] != scenario.civil_participation_memory:
		return "participation checkpoint differs from pinned memory/content"
	var units := {}
	for unit: Dictionary in scenario.units: units[unit["unit_id"]] = unit
	if units.size() != state["actors"].size(): return "participation source actor membership differs"
	for id: String in state["actors"]:
		var actor: Dictionary = state["actors"][id]
		var unit: Dictionary = units.get(id, {})
		if unit.is_empty() or actor.get(PROFILE, "") != unit.get(PROFILE, "") \
				or actor.get("side") != unit.get("side") \
				or (unit.get("side") == "enemy" and actor.get("control_mode") != unit.get("control_mode")):
			return "participation checkpoint changed source profile/side/control"
		if actor.get("side") == "enemy" and (not String(actor.get("party_order_kind", "")).is_empty() \
				or not String(actor.get("party_order_target_id", "")).is_empty() \
				or int(actor.get("party_order_cell_x", -1)) != -1 or int(actor.get("party_order_cell_y", -1)) != -1):
			return "participation NPC cannot acquire companion orders"
	return ""


static func offense_deltas(state: Dictionary, source_events: Array, tick: int) -> Dictionary:
	if not enabled(state.get("ruleset")): return _result()
	var before: Dictionary = state["civil_participation"]
	var next: Dictionary = before.duplicate(true)
	var deltas: Array[WorldDelta] = []
	var emitted: Array[Dictionary] = []
	for event: Dictionary in source_events:
		var kind := "accepted_start" if event.get("kind") == "action_started" else "authorized_hit"
		var victim: Variant = event.get("target_id")
		if not _trigger_valid(state, event, kind, victim): continue
		var known := false
		for record: Dictionary in next["offense_records"]:
			if record["victim_actor_id"] == victim: known = true
		if not known:
			var record := {"victim_actor_id": victim, "trigger_kind": kind, "trigger": event.duplicate(true)}
			next["offense_records"].append(record)
			var published: Dictionary = record.duplicate(true)
			published["kind"] = "civil_offense_recorded"
			published["tick"] = tick
			emitted.append(published)
		var actor: Dictionary = state["actors"][victim]
		if actor.get(PROFILE) == "neutral_until_attacked" and int(actor.get("retaliation_started_tick", -1)) < 0:
			deltas.append(_delta("actors.%s.retaliation_started_tick" % victim, tick))
	return _update(before, next, deltas, emitted)


## One observation at an accepted simulation boundary, never a draft/render clock.
static func advance_memory_deltas(state: Dictionary, tick: int) -> Dictionary:
	if not enabled(state.get("ruleset")): return _result()
	var before: Dictionary = state["civil_participation"]
	var plan: Dictionary = before["memory_plan"]
	if plan.is_empty() or not _can_see(state, plan): return _result()
	var target: Dictionary = state["actors"][plan["target_actor_id"]]
	var cell := [int(target["cell_x"]), int(target["cell_y"])]
	var next: Dictionary = before.duplicate(true)
	next["last_known_player_cell"] = cell
	next["last_sighting_tick"] = tick
	return _update(before, next, [], [{"kind": "civil_participation_sighting", "tick": tick,
		"observer_actor_id": plan["observer_actor_id"], "target_actor_id": plan["target_actor_id"], "cell": cell.duplicate()}])


static func _can_see(state: Dictionary, plan: Dictionary) -> bool:
	var observer: Dictionary = state["actors"][plan["observer_actor_id"]]
	var target: Dictionary = state["actors"][plan["target_actor_id"]]
	for actor: Dictionary in [observer, target]:
		if bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)) or int(actor["stats"]["hp"]) <= 0: return false
	var a := [int(observer["cell_x"]), int(observer["cell_y"])]
	var b := [int(target["cell_x"]), int(target["cell_y"])]
	var dx: int = b[0] - a[0]
	var dy: int = b[1] - a[1]
	var distance: int = absi(dx) + absi(dy)
	if distance < 1 or distance > int(plan["sight_range_cells"]) or ((dx == 0) == (dy == 0)): return false
	var previous := a
	for index in range(1, distance + 1):
		var cell := [a[0] + signi(dx) * index, a[1] + signi(dy) * index]
		if not Grid.can_walk_edge(state["board"], previous, cell): return false
		var occupant := Grid.occupant_at(state["occupancy"], cell)
		if not occupant.is_empty() and occupant != plan["target_actor_id"]: return false
		previous = cell
	return true


static func _trigger_valid(state: Dictionary, event: Variant, kind: Variant, victim: Variant) -> bool:
	if not event is Dictionary or typeof(victim) != TYPE_STRING or event.get("target_id") != victim \
			or not state.get("actors", {}).has(victim) or not state["actors"][victim].has(PROFILE): return false
	var attacker: Variant = event.get("actor_id") if kind == "accepted_start" else event.get("attacker_id")
	if typeof(attacker) != TYPE_STRING or not state["actors"].has(attacker) or state["actors"][attacker].get("side") != "player": return false
	if kind == "accepted_start":
		return event.get("kind") == "action_started" and event.get("action_kind", "attack") == "attack" and typeof(event.get("start_tick")) == TYPE_INT
	return kind == "authorized_hit" and event.get("kind") in ["hit", "blocked"] and typeof(event.get("tick")) == TYPE_INT


static func _cell(value: Array, board: Dictionary) -> bool:
	return value.size() == 2 and typeof(value[0]) == TYPE_INT and typeof(value[1]) == TYPE_INT and Grid.is_walkable(board, value)


static func _exact(value: Variant, keys: Array) -> bool:
	return value is Dictionary and value.size() == keys.size() and value.has_all(keys)


static func _invalid(message: String) -> Variant:
	push_error(message)
	return null


static func _delta(path: String, value: int) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": "set", "value": value,
		"source_system": "combat_rt_lab", "reason": "actual contact enables neutral retaliation"})


static func _update(before: Dictionary, after: Dictionary, deltas: Array, events: Array) -> Dictionary:
	var typed_deltas: Array[WorldDelta] = []
	var typed_events: Array[Dictionary] = []
	for delta: WorldDelta in deltas: typed_deltas.append(delta)
	for event: Dictionary in events: typed_events.append(event)
	var transitions: Array[Dictionary] = []
	if before != after: transitions.append({"target_path": "", "key": "civil_participation", "expected": before, "value": after})
	return {"deltas": typed_deltas, "transitions": transitions, "events": typed_events}


static func _result() -> Dictionary:
	var deltas: Array[WorldDelta] = []
	var transitions: Array[Dictionary] = []
	var events: Array[Dictionary] = []
	return {"deltas": deltas, "transitions": transitions, "events": events}
