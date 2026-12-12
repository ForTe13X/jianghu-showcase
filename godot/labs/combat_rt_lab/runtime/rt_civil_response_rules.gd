class_name RtCivilResponseRules
extends RefCounted
## Pure opt-in observation, physical reporting and participation. The host owns law.

const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const POLICY := "physical_report_v1"
const PLAN_KEYS := ["schema_version", "player_actor_id", "primary_target_actor_id", "reporter_actor_id",
	"officer_actor_id", "sight_range_cells", "report_ticks", "engage_range_cells"]
const KEYS := ["schema_version", "plan", "phase", "report_progress_ticks", "primary_offense",
	"observed_offense", "last_known_player_cell", "report_tick", "officer_engage_tick",
	"officer_capture_tick", "offensive_start_targets", "offense_records", "close_reason"]
const PHASES := ["waiting_offense", "messenger", "reporting", "approaching", "engaged", "closed"]


static func enabled(rules: Variant) -> bool:
	return rules is Dictionary and int(rules.get("schema_version", 0)) >= 18 \
		and rules.get("civil_response_policy", "none") == POLICY


static func parse_plan(value: Variant, units: Array, opted_in: bool) -> Variant:
	if not opted_in:
		return {} if value is Dictionary and value.is_empty() else _invalid("response plan lacks ruleset opt-in")
	if not _exact(value, PLAN_KEYS) or typeof(value["schema_version"]) != TYPE_INT or value["schema_version"] != 1:
		return _invalid("response plan keys/version differ")
	var ids: Array = []
	for key: String in ["player_actor_id", "primary_target_actor_id", "reporter_actor_id", "officer_actor_id"]:
		if typeof(value[key]) != TYPE_STRING or String(value[key]).is_empty() or ids.has(value[key]):
			return _invalid("response plan requires four distinct actor IDs")
		ids.append(value[key])
	for key: String in ["sight_range_cells", "report_ticks", "engage_range_cells"]:
		if typeof(value[key]) != TYPE_INT or value[key] < 1 or value[key] > 3600:
			return _invalid("response plan timing/range is invalid")
	if int(value["sight_range_cells"]) > 64 or int(value["engage_range_cells"]) > 8 or units.size() != 4:
		return _invalid("response plan is outside the bounded four-actor scope")
	var found: Dictionary = {}
	for unit: Dictionary in units:
		var id := String(unit.get("unit_id", ""))
		if not ids.has(id):
			return _invalid("response plan actor differs from source units")
		if id == value["player_actor_id"]:
			if unit.get("side") != "player":
				return _invalid("response aggressor must be player-side")
		elif unit.get("side") != "enemy" or unit.get("control_mode") != "npc" \
				or unit.get("retaliation_trigger_actor_id") != value["player_actor_id"]:
			return _invalid("response residents require source-pinned NPC retaliation")
		found[id] = true
	return value.duplicate(true) if found.size() == 4 else _invalid("response actor set is incomplete")


static func initial_state(plan: Dictionary) -> Dictionary:
	return {"schema_version": 1, "plan": plan.duplicate(true), "phase": "waiting_offense",
		"report_progress_ticks": 0, "primary_offense": {}, "observed_offense": {},
		"last_known_player_cell": [], "report_tick": -1, "officer_engage_tick": -1,
		"officer_capture_tick": -1, "offensive_start_targets": [], "offense_records": [], "close_reason": ""}


static func state_diagnostic(state: Dictionary) -> String:
	if not enabled(state.get("ruleset")):
		return "response state lacks ruleset opt-in" if state.has("civil_response") else ""
	var response: Variant = state.get("civil_response")
	if not _exact(response, KEYS) or typeof(response["schema_version"]) != TYPE_INT or response["schema_version"] != 1 \
			or not PHASES.has(response["phase"]) or not _exact(response["plan"], PLAN_KEYS):
		return "response state keys/version/phase differ"
	var plan: Dictionary = response["plan"]
	var units: Array = []
	for id: Variant in state.get("actors", {}):
		var actor: Variant = state["actors"][id]
		if not actor is Dictionary:
			return "response actor is invalid"
		var unit: Dictionary = actor.duplicate(true)
		unit["unit_id"] = id
		units.append(unit)
	if parse_plan(plan, units, true) == null:
		return "response actor plan is invalid"
	for key: String in ["report_progress_ticks", "report_tick", "officer_engage_tick", "officer_capture_tick"]:
		if typeof(response[key]) != TYPE_INT:
			return "response counter type differs"
	if response["report_progress_ticks"] < 0 or response["report_progress_ticks"] > plan["report_ticks"]:
		return "response report progress is invalid"
	for key: String in ["report_tick", "officer_engage_tick", "officer_capture_tick"]:
		if response[key] < -1 or response[key] >= int(state.get("combat_tick", 0)):
			return "response event tick is invalid"
	if not response["primary_offense"] is Dictionary or not response["observed_offense"] is Dictionary \
			or not response["offense_records"] is Array or not response["offensive_start_targets"] is Array \
			or not response["last_known_player_cell"] is Array or typeof(response["close_reason"]) != TYPE_STRING:
		return "response evidence ledger is invalid"
	var seen: Array = []
	for record: Variant in response["offense_records"]:
		if not _exact(record, ["victim_actor_id", "trigger_kind", "trigger"]) \
				or not _victim_id(plan, record["victim_actor_id"]) or seen.has(record["victim_actor_id"]) \
				or not _trigger_valid(record["trigger"], record["trigger_kind"], plan, record["victim_actor_id"]):
			return "response distinct victim evidence differs"
		seen.append(record["victim_actor_id"])
		var event_tick: int = record["trigger"]["start_tick"] if record["trigger_kind"] == "accepted_start" else record["trigger"]["tick"]
		if event_tick < 0 or event_tick >= int(state.get("combat_tick", 0)):
			return "response victim event tick differs"
	if response["offense_records"].size() > 3 or (seen.is_empty() != response["primary_offense"].is_empty()) \
			or (not seen.is_empty() and response["primary_offense"] != response["offense_records"][0]["trigger"]):
		return "response primary offense differs"
	var starts: Array = []
	for id: Variant in response["offensive_start_targets"]:
		if not _victim_id(plan, id) or starts.has(id) or not seen.has(id):
			return "response targeted offense ledger differs"
		starts.append(id)
	if not response["observed_offense"].is_empty():
		var observed: Dictionary = response["observed_offense"]
		var observed_kind := "accepted_start" if observed.get("kind") == "action_started" else "authorized_hit"
		if not _trigger_valid(observed, observed_kind, plan, observed.get("target_id")) \
				or observed.get("target_id") == plan["reporter_actor_id"] \
				or not _cell(response["last_known_player_cell"], state["board"]):
			return "response witness memory differs"
		var observed_tick: int = observed["start_tick"] if observed_kind == "accepted_start" else observed["tick"]
		if observed_tick < 0 or observed_tick >= int(state.get("combat_tick", 0)):
			return "response witness event tick differs"
	elif not (response["last_known_player_cell"] as Array).is_empty() \
			and response["officer_engage_tick"] < 0:
		return "response last known location lacks observation"
	if response["phase"] in ["messenger", "reporting", "approaching"] and response["observed_offense"].is_empty():
		return "response physical report lacks witnessed offense"
	if response["phase"] in ["approaching", "engaged"] and response["report_tick"] < 0 \
			and int(state["actors"][plan["officer_actor_id"]].get("retaliation_started_tick", -1)) < 0:
		return "response officer lacks report or self-defense"
	if response["report_tick"] >= 0 and (response["observed_offense"].is_empty() \
			or response["report_progress_ticks"] != plan["report_ticks"] \
			or not response["phase"] in ["approaching", "engaged", "closed"]):
		return "response report commitment differs"
	if response["phase"] == "engaged" and (response["officer_engage_tick"] < 0 \
			or int(state["actors"][plan["officer_actor_id"]].get("retaliation_started_tick", -1)) < 0):
		return "response engagement lacks actual actor activation"
	if response["officer_engage_tick"] >= 0 and not response["phase"] in ["engaged", "closed"]:
		return "response engagement phase differs"
	if response["phase"] == "closed" and not response["close_reason"] in ["reporter_incapacitated", "officer_incapacitated"]:
		return "response closure lacks an explicit reason"
	if response["phase"] != "closed" and not String(response["close_reason"]).is_empty():
		return "open response carries a close reason"
	if response["officer_capture_tick"] >= 0 and (response["officer_engage_tick"] < 0 \
			or not bool(state["actors"][plan["player_actor_id"]].get("is_downed", false)) \
			or not _alive(state["actors"][plan["officer_actor_id"]]) or not state.get("projectiles", []).is_empty()):
		return "response capture lacks actual officer/player bodies"
	return ""


static func content_diagnostic(state: Dictionary, ruleset: Variant, scenario: Variant) -> String:
	var diagnostic := state_diagnostic(state)
	if not diagnostic.is_empty():
		return diagnostic
	if not enabled(state.get("ruleset")):
		return ""
	if ruleset.civil_response_policy != POLICY or scenario.schema_version < 19 \
			or state["civil_response"]["plan"] != scenario.civil_response_plan:
		return "response checkpoint differs from pinned scenario"
	return ""


## Accepted target intent records immediately, even on a later miss. Collateral
## records require an actual authorized hit/blocked contact, never proximity.
static func offense_deltas(state: Dictionary, source_events: Array, tick: int) -> Dictionary:
	if not enabled(state.get("ruleset")):
		return _result()
	var before: Dictionary = state["civil_response"]
	var next: Dictionary = before.duplicate(true)
	var plan: Dictionary = next["plan"]
	var deltas: Array[WorldDelta] = []
	var emitted: Array[Dictionary] = []
	for event: Dictionary in source_events:
		var kind := "accepted_start" if event.get("kind") == "action_started" else "authorized_hit"
		var victim: Variant = event.get("target_id")
		if not _trigger_valid(event, kind, plan, victim):
			continue
		if kind == "accepted_start" and not next["offensive_start_targets"].has(victim):
			next["offensive_start_targets"].append(victim)
		var known := false
		for record: Dictionary in next["offense_records"]:
			if record["victim_actor_id"] == victim:
				known = true
		if not known:
			var record := {"victim_actor_id": victim, "trigger_kind": kind, "trigger": event.duplicate(true)}
			next["offense_records"].append(record)
			if next["primary_offense"].is_empty():
				next["primary_offense"] = event.duplicate(true)
			var published: Dictionary = record.duplicate(true)
			published["kind"] = "civil_offense_recorded"
			published["tick"] = tick
			emitted.append(published)
		if int(state["actors"][victim].get("retaliation_started_tick", -1)) < 0:
			deltas.append(_delta("actors.%s.retaliation_started_tick" % victim, tick))
		if victim == plan["reporter_actor_id"] and next["report_tick"] < 0 \
				and next["phase"] in ["messenger", "reporting"]:
			# A checkpoint/escape at this very boundary must not export an
			# uninterrupted partial report after its messenger was attacked.
			next["phase"] = "messenger"
			next["report_progress_ticks"] = 0
		if next["observed_offense"].is_empty() \
				and victim != plan["reporter_actor_id"] and _witness_can_see(state, plan):
			next["observed_offense"] = event.duplicate(true)
			next["last_known_player_cell"] = _actor_cell(state["actors"][plan["player_actor_id"]])
			if next["phase"] == "waiting_offense":
				next["phase"] = "messenger"
			emitted.append({"kind": "civil_offense_observed", "tick": tick,
				"reporter_actor_id": plan["reporter_actor_id"], "trigger": event.duplicate(true)})
		if victim == plan["officer_actor_id"] and next["officer_engage_tick"] < 0:
			next["phase"] = "engaged"
			next["close_reason"] = ""
			next["officer_engage_tick"] = tick
			next["last_known_player_cell"] = _actor_cell(state["actors"][plan["player_actor_id"]])
			emitted.append({"kind": "civil_officer_engaged", "tick": tick,
				"officer_actor_id": plan["officer_actor_id"], "reason": "own_retaliation"})
	var transitions: Array[Dictionary] = []
	if next != before:
		transitions.append({"target_path": "", "key": "civil_response", "expected": before, "value": next})
	return {"deltas": deltas, "transitions": transitions, "events": emitted}


static func advance_deltas(state: Dictionary, tick: int, advance_timer: bool = true) -> Dictionary:
	if not enabled(state.get("ruleset")):
		return _result()
	var before: Dictionary = state["civil_response"]
	var next: Dictionary = before.duplicate(true)
	var plan: Dictionary = next["plan"]
	var reporter: Dictionary = state["actors"][plan["reporter_actor_id"]]
	var officer: Dictionary = state["actors"][plan["officer_actor_id"]]
	var player: Dictionary = state["actors"][plan["player_actor_id"]]
	var deltas: Array[WorldDelta] = []
	var emitted: Array[Dictionary] = []
	if next["report_tick"] < 0 and not _alive(reporter) and next["phase"] in ["messenger", "reporting"]:
		next["phase"] = "closed"
		next["close_reason"] = "reporter_incapacitated"
		next["report_progress_ticks"] = 0
	elif not _alive(officer) and next["phase"] in ["approaching", "engaged"]:
		next["phase"] = "closed"
		next["close_reason"] = "officer_incapacitated"
	elif advance_timer and next["phase"] in ["messenger", "reporting"]:
		var can_report := _stationary(reporter, tick) and _stationary(officer, tick) \
			and _distance(reporter, officer) == 1 \
			and int(reporter.get("retaliation_started_tick", -1)) < 0
		if not can_report:
			next["phase"] = "messenger"
			next["report_progress_ticks"] = 0
		elif next["phase"] == "messenger":
			next["phase"] = "reporting"
			next["report_progress_ticks"] = 0
		else:
			next["report_progress_ticks"] += 1
			if next["report_progress_ticks"] >= int(plan["report_ticks"]):
				next["report_tick"] = tick
				next["phase"] = "approaching"
				emitted.append({"kind": "civil_report_committed", "tick": tick,
					"reporter_actor_id": plan["reporter_actor_id"], "officer_actor_id": plan["officer_actor_id"],
					"observed_offense": next["observed_offense"].duplicate(true)})
	if advance_timer and next["phase"] == "approaching" and _alive(player) and _stationary(officer, tick) \
			and _distance(officer, player) <= int(plan["engage_range_cells"]):
		next["phase"] = "engaged"
		next["officer_engage_tick"] = tick
		deltas.append(_delta("actors.%s.retaliation_started_tick" % plan["officer_actor_id"], tick))
		emitted.append({"kind": "civil_officer_engaged", "tick": tick,
			"officer_actor_id": plan["officer_actor_id"], "reason": "physical_arrival"})
	if next["officer_engage_tick"] >= 0 and next["officer_capture_tick"] < 0 \
			and bool(player.get("is_downed", false)) and _alive(officer) and state.get("projectiles", []).is_empty():
		next["officer_capture_tick"] = tick
		emitted.append({"kind": "civil_officer_capture", "tick": tick,
			"officer_actor_id": plan["officer_actor_id"], "player_actor_id": plan["player_actor_id"]})
	if next["phase"] != before["phase"]:
		emitted.append({"kind": "civil_response_phase_changed", "tick": tick,
			"from": before["phase"], "to": next["phase"]})
		for id: String in [plan["reporter_actor_id"], plan["officer_actor_id"]]:
			deltas.append(_delta("actors.%s.policy_pending_kind" % id, ""))
			deltas.append(_delta("actors.%s.policy_pending_delivery_tick" % id, -1))
			deltas.append(_delta("actors.%s.has_move_intent" % id, false))
	var transitions: Array[Dictionary] = []
	if next != before:
		transitions.append({"target_path": "", "key": "civil_response", "expected": before, "value": next})
	return {"deltas": deltas, "transitions": transitions, "events": emitted}


static func policy_choice(state: Dictionary, actor_id: String) -> Dictionary:
	if not enabled(state.get("ruleset")):
		return {"handled": false, "choice": {}}
	var response: Dictionary = state["civil_response"]
	var plan: Dictionary = response["plan"]
	if not [plan["reporter_actor_id"], plan["officer_actor_id"]].has(actor_id):
		return {"handled": false, "choice": {}}
	var actor: Dictionary = state["actors"][actor_id]
	if int(actor.get("retaliation_started_tick", -1)) >= 0:
		return {"handled": false, "choice": {}}
	var destination: Dictionary = {}
	if actor_id == plan["reporter_actor_id"] and response["phase"] == "messenger":
		destination = state["actors"][plan["officer_actor_id"]]
	elif actor_id == plan["officer_actor_id"] and response["phase"] == "approaching":
		destination = state["actors"][plan["player_actor_id"]]
	if destination.is_empty() or not _stationary(actor, int(state["combat_tick"])):
		return {"handled": true, "choice": {}}
	var goals: Array = []
	var goal_cell := _actor_cell(destination)
	for offset: Array in [[-1, 0], [0, -1], [0, 1], [1, 0]]:
		var cell := [int(goal_cell[0]) + int(offset[0]), int(goal_cell[1]) + int(offset[1])]
		if Grid.is_walkable(state["board"], cell):
			goals.append(cell)
	var path := Grid.best_path(state["board"], _actor_cell(actor), goals,
		state["occupancy"], state["move_reservations"], int(actor.get("move_rate_bp", 10000)))
	var positions: Array = path.get("positions", [])
	var choice: Dictionary = {}
	if positions.size() >= 2:
		choice = {"kind": "move", "x": positions[1][0], "y": positions[1][1]}
	return {"handled": true, "choice": choice}


static func movement_task_active(state: Dictionary, actor_id: String) -> bool:
	if not enabled(state.get("ruleset")):
		return false
	var response: Dictionary = state["civil_response"]
	return (actor_id == response["plan"]["reporter_actor_id"] and response["phase"] == "messenger") \
		or (actor_id == response["plan"]["officer_actor_id"] and response["phase"] == "approaching")


static func hostile(state: Dictionary, actor_id: String) -> bool:
	if not enabled(state.get("ruleset")):
		return true
	var response: Dictionary = state["civil_response"]
	if not [response["plan"]["reporter_actor_id"], response["plan"]["officer_actor_id"]].has(actor_id):
		return true
	return int(state["actors"][actor_id].get("retaliation_started_tick", -1)) >= 0 \
		or (actor_id == response["plan"]["officer_actor_id"] and response["officer_engage_tick"] >= 0)


static func prospective_threat(state: Dictionary) -> bool:
	return enabled(state.get("ruleset")) and state["civil_response"]["phase"] in ["messenger", "reporting", "approaching"]


static func export_progress(state: Dictionary) -> Dictionary:
	var diagnostic := state_diagnostic(state)
	if not enabled(state.get("ruleset")) or not diagnostic.is_empty():
		return {"ok": false, "progress": {}, "diagnostic": diagnostic}
	var progress: Dictionary = state["civil_response"].duplicate(true)
	progress["actor_cells"] = {}
	for key: String in ["primary_target_actor_id", "reporter_actor_id", "officer_actor_id"]:
		var id: String = progress["plan"][key]
		progress["actor_cells"][id] = _actor_cell(state["actors"][id])
	progress["player_cell"] = _actor_cell(state["actors"][progress["plan"]["player_actor_id"]])
	progress["terminal_result"] = String(state.get("terminal_result", ""))
	return {"ok": true, "progress": progress, "diagnostic": ""}


static func _witness_can_see(state: Dictionary, plan: Dictionary) -> bool:
	var witness: Dictionary = state["actors"][plan["reporter_actor_id"]]
	var player: Dictionary = state["actors"][plan["player_actor_id"]]
	if not _alive(witness) or not _alive(player):
		return false
	var a := _actor_cell(witness)
	var b := _actor_cell(player)
	var dx := int(b[0]) - int(a[0])
	var dy := int(b[1]) - int(a[1])
	var distance := absi(dx) + absi(dy)
	if distance < 1 or distance > int(plan["sight_range_cells"]) or ((dx == 0) == (dy == 0)):
		return false
	for index in range(1, distance):
		if not Grid.is_walkable(state["board"], [int(a[0]) + signi(dx) * index, int(a[1]) + signi(dy) * index]):
			return false
	return true


static func _trigger_valid(event: Variant, kind: Variant, plan: Dictionary, victim: Variant) -> bool:
	if not event is Dictionary or not _victim_id(plan, victim) or event.get("target_id") != victim:
		return false
	if kind == "accepted_start":
		return event.get("kind") == "action_started" and event.get("actor_id") == plan["player_actor_id"] \
			and event.get("action_kind", "attack") == "attack" and typeof(event.get("start_tick")) == TYPE_INT
	return kind == "authorized_hit" and event.get("kind") in ["hit", "blocked"] \
		and event.get("attacker_id") == plan["player_actor_id"] and typeof(event.get("tick")) == TYPE_INT


static func _victim_id(plan: Dictionary, id: Variant) -> bool:
	return typeof(id) == TYPE_STRING and [plan["primary_target_actor_id"], plan["reporter_actor_id"], plan["officer_actor_id"]].has(id)


static func _actor_cell(actor: Dictionary) -> Array:
	return [int(actor["cell_x"]), int(actor["cell_y"])]


static func _cell(value: Variant, board: Dictionary) -> bool:
	return value is Array and value.size() == 2 and typeof(value[0]) == TYPE_INT \
		and typeof(value[1]) == TYPE_INT and Grid.is_walkable(board, value)


static func _distance(a: Dictionary, b: Dictionary) -> int:
	return absi(int(a["cell_x"]) - int(b["cell_x"])) + absi(int(a["cell_y"]) - int(b["cell_y"]))


static func _alive(actor: Dictionary) -> bool:
	return not bool(actor.get("is_downed", false)) and not bool(actor.get("is_escaped", false)) \
		and int(actor.get("stats", {}).get("hp", 0)) > 0


static func _stationary(actor: Dictionary, tick: int) -> bool:
	return _alive(actor) and not bool(actor.get("is_moving", false)) \
		and actor.get("action_phase", "idle") == "idle" and tick >= int(actor.get("hard_cc_until_tick", 0)) \
		and tick >= int(actor.get("root_until_tick", 0))


static func _exact(value: Variant, keys: Array) -> bool:
	if not value is Dictionary or value.size() != keys.size():
		return false
	for key: String in keys:
		if not value.has(key):
			return false
	return true


static func _invalid(message: String) -> Variant:
	push_error(message)
	return null


static func _delta(path: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": "set", "value": value,
		"source_system": "combat_rt_lab", "reason": "source-pinned physical civilian response"})


static func _result() -> Dictionary:
	return {"deltas": [], "transitions": [], "events": []}
