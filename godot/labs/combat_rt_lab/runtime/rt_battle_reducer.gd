class_name RtBattleReducer
extends RefCounted
const SupportRules = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
## Game-specific movement deltas; core Reducer remains the only canonical-state writer.

const DeltaDef = preload("res://core/world_delta.gd")
const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
const WalkCommit = preload("res://labs/combat_rt_lab/runtime/rt_walk_commit_rules.gd")


static func complete_movement_deltas(state: Dictionary, actor_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	var from_cell: Array[int] = [int(actor["move_from_x"]), int(actor["move_from_y"])]
	var to_cell: Array[int] = [int(actor["move_to_x"]), int(actor["move_to_y"])]
	var from_entry := RtGridRules.occupancy_entry(from_cell, actor_id)
	var to_entry := RtGridRules.occupancy_entry(to_cell, actor_id)
	if WalkCommit.is_enabled(state.get("board", {})):
		if not bool(actor.get("move_committed", false)) \
				or not state["occupancy"].has(to_entry) or state["move_reservations"].has(to_entry):
			push_error("RtBattleReducer: midpoint finish precondition failed for '%s'" % actor_id)
			return {}
		return {"deltas": [_actor_delta(actor_id, "is_moving", false),
			_actor_delta(actor_id, "has_move_intent", false), _actor_delta(actor_id, "move_wait_age", 0),
			_actor_delta(actor_id, "move_commit_tick", 0), _actor_delta(actor_id, "move_committed", false)],
			"event": {"kind": "move_completed", "actor_id": actor_id, "from": from_cell, "to": to_cell}}
	if not state["occupancy"].has(from_entry) \
			or not state["move_reservations"].has(to_entry) \
			or RtGridRules.occupant_at(state["occupancy"], to_cell) != "":
		push_error("RtBattleReducer: movement completion precondition failed for '%s'" % actor_id)
		return {}
	var deltas: Array[WorldDelta] = [
		_delta("occupancy", "remove", from_entry),
		_delta("occupancy", "append", to_entry),
		_delta("move_reservations", "remove", to_entry),
		_actor_delta(actor_id, "cell_x", to_cell[0]),
		_actor_delta(actor_id, "cell_y", to_cell[1]),
		_actor_delta(actor_id, "is_moving", false),
		_actor_delta(actor_id, "has_move_intent", false),
		_actor_delta(actor_id, "move_wait_age", 0),
	]
	return {"deltas": deltas, "event": {"kind": "move_completed", "actor_id": actor_id,
		"from": from_cell, "to": to_cell}}


static func commit_movement_deltas(state: Dictionary, actor_id: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	var from_cell := [int(actor["move_from_x"]), int(actor["move_from_y"])]
	var to_cell := [int(actor["move_to_x"]), int(actor["move_to_y"])]
	var from_entry := RtGridRules.occupancy_entry(from_cell, actor_id)
	var to_entry := RtGridRules.occupancy_entry(to_cell, actor_id)
	if not WalkCommit.is_enabled(state["board"]) or not bool(actor["is_moving"]) \
			or bool(actor["move_committed"]) or not state["occupancy"].has(from_entry) \
			or not state["move_reservations"].has(to_entry) \
			or not RtGridRules.occupant_at(state["occupancy"], to_cell).is_empty():
		return {}
	return {"deltas": [_delta("occupancy", "remove", from_entry),
		_delta("occupancy", "append", to_entry), _delta("move_reservations", "remove", to_entry),
		_actor_delta(actor_id, "cell_x", to_cell[0]), _actor_delta(actor_id, "cell_y", to_cell[1]),
		_actor_delta(actor_id, "move_committed", true)],
		"event": {"kind": "move_committed", "actor_id": actor_id, "from": from_cell,
			"to": to_cell, "commit_tick": int(actor["move_commit_tick"])}}


static func start_movement_deltas(state: Dictionary, actor_id: String, target: Array) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	var origin: Array[int] = [int(actor["cell_x"]), int(actor["cell_y"])]
	var to_cell: Array[int] = [int(target[0]), int(target[1])]
	var origin_entry := RtGridRules.occupancy_entry(origin, actor_id)
	var target_entry := RtGridRules.occupancy_entry(to_cell, actor_id)
	if bool(actor["is_downed"]) or bool(actor["is_moving"]) or Traversal.is_busy(actor) or not state["occupancy"].has(origin_entry) \
			or RtGridRules.occupant_at(state["occupancy"], to_cell) != "" \
			or RtGridRules.reservation_at(state["move_reservations"], to_cell) != "" \
			or not RtGridRules.can_walk_edge(state["board"], origin, to_cell):
		return {}
	var start_tick: int = int(state["combat_tick"])
	var duration: int = int(state["move_ticks_per_cell"])
	if state["board"].has("movement_timing"):
		duration = RtGridRules.walk_ticks(state["board"], origin, to_cell,
			int(actor.get("move_rate_bp", 0)))
		if duration < 1:
			return {}
	# The accepted segment stores its end once. Terrain/rate changes can affect a
	# later segment, never a movement already committed to this reservation.
	var finish_tick: int = start_tick + duration
	if WalkCommit.is_enabled(state["board"]) and (start_tick < 0 or finish_tick > WalkCommit.MAX_TICK):
		return {}
	var deltas: Array[WorldDelta] = [
		_delta("move_reservations", "append", target_entry),
		_actor_delta(actor_id, "is_moving", true),
		_actor_delta(actor_id, "move_from_x", origin[0]),
		_actor_delta(actor_id, "move_from_y", origin[1]),
		_actor_delta(actor_id, "move_to_x", to_cell[0]),
		_actor_delta(actor_id, "move_to_y", to_cell[1]),
		_actor_delta(actor_id, "move_start_tick", start_tick),
		_actor_delta(actor_id, "move_finish_tick", finish_tick),
		_actor_delta(actor_id, "has_move_intent", false),
		_actor_delta(actor_id, "move_wait_age", 0),
	]
	var event := {"kind": "move_started", "actor_id": actor_id,
		"from": origin, "to": to_cell, "start_tick": start_tick, "finish_tick": finish_tick}
	if WalkCommit.is_enabled(state["board"]):
		var commit := WalkCommit.commit_tick(start_tick, duration)
		deltas.append(_actor_delta(actor_id, "move_commit_tick", commit))
		deltas.append(_actor_delta(actor_id, "move_committed", false))
		event["commit_tick"] = commit
	return {"deltas": deltas, "event": event}


static func intent_deltas(actor_id: String, target: Array, wait_age: int) -> Array[WorldDelta]:
	return [
		_actor_delta(actor_id, "has_move_intent", true),
		_actor_delta(actor_id, "intent_x", int(target[0])),
		_actor_delta(actor_id, "intent_y", int(target[1])),
		_actor_delta(actor_id, "move_wait_age", wait_age),
	]


static func clear_intent_deltas(actor_id: String) -> Array[WorldDelta]:
	return [
		_actor_delta(actor_id, "has_move_intent", false),
		_actor_delta(actor_id, "move_wait_age", 0),
	]


static func increment_wait_delta(actor_id: String, age: int) -> WorldDelta:
	return _actor_delta(actor_id, "move_wait_age", age + 1)


static func cancel_movement(state: Dictionary, actor_id: String, reason: String) -> Dictionary:
	if not state["actors"].has(actor_id):
		return {"state": null, "event": {}}
	var actor: Dictionary = state["actors"][actor_id]
	var deltas: Array[WorldDelta] = clear_intent_deltas(actor_id)
	var event: Dictionary = {}
	if bool(actor["is_moving"]):
		var from_cell: Array[int] = [int(actor["move_from_x"]), int(actor["move_from_y"])]
		var to_cell: Array[int] = [int(actor["move_to_x"]), int(actor["move_to_y"])]
		var reservation := RtGridRules.occupancy_entry(to_cell, actor_id)
		if state["move_reservations"].has(reservation):
			deltas.append(_delta("move_reservations", "remove", reservation))
		deltas.append(_actor_delta(actor_id, "is_moving", false))
		deltas.append(_actor_delta(actor_id, "move_finish_tick", 0))
		if WalkCommit.is_enabled(state.get("board", {})):
			deltas.append(_actor_delta(actor_id, "move_commit_tick", 0))
			deltas.append(_actor_delta(actor_id, "move_committed", false))
		event = {"kind": "movement_cancelled", "actor_id": actor_id,
			"from": from_cell, "to": to_cell, "reason": reason}
	var next_state: Variant = Reducer.apply(state, deltas)
	return {"state": next_state, "event": event}


static func down_actor(state: Dictionary, actor_id: String, tick: int = -1) -> Dictionary:
	if not state["actors"].has(actor_id):
		return {"state": null, "events": []}
	var actor: Dictionary = state["actors"][actor_id]
	if Traversal.is_airborne(actor):
		var deferred := defer_air_downing(state, actor_id, tick)
		return {"state": deferred.get("state"), "events": [deferred["event"]] if not deferred.get("event", {}).is_empty() else []}
	var startup_event: Dictionary = {}
	if String(actor.get("lightness_phase", "")) == "startup":
		var cancelled := cancel_lightness_startup(state, actor_id, "downed")
		if not bool(cancelled.get("ok", false)):
			return {"state": null, "events": []}
		state = cancelled["state"]
		actor = state["actors"][actor_id]
		startup_event = cancelled["event"]
	if bool(actor["is_downed"]):
		return {"state": state.duplicate(true), "events": []}
	var deltas: Array[WorldDelta] = clear_intent_deltas(actor_id)
	var events: Array[Dictionary] = []
	if not startup_event.is_empty():
		events.append(startup_event)
	if actor.has("lightness_phase"):
		deltas.append(_actor_delta(actor_id, "lightness_phase", "idle"))
		deltas.append(_actor_delta(actor_id, "lightness_pending_downed", false))
	if bool(actor["is_moving"]):
		var from_cell: Array[int] = [int(actor["move_from_x"]), int(actor["move_from_y"])]
		var to_cell: Array[int] = [int(actor["move_to_x"]), int(actor["move_to_y"])]
		var reservation := RtGridRules.occupancy_entry(to_cell, actor_id)
		if state["move_reservations"].has(reservation):
			deltas.append(_delta("move_reservations", "remove", reservation))
		deltas.append(_actor_delta(actor_id, "is_moving", false))
		deltas.append(_actor_delta(actor_id, "move_finish_tick", 0))
		if WalkCommit.is_enabled(state.get("board", {})):
			deltas.append(_actor_delta(actor_id, "move_commit_tick", 0))
			deltas.append(_actor_delta(actor_id, "move_committed", false))
		events.append({"kind": "movement_cancelled", "actor_id": actor_id,
			"from": from_cell, "to": to_cell, "reason": "downed"})
	deltas.append(_actor_delta(actor_id, "is_downed", true))
	deltas.append(_actor_delta(actor_id, "downed_tick", tick))
	deltas.append(_actor_delta(actor_id, "action_phase", "downed"))
	deltas.append_array(SupportRules.clear_deltas(actor_id, actor))
	deltas.append(_actor_delta(actor_id, "action_id", ""))
	deltas.append(_delta("actors.%s.stats.hp" % actor_id, "set", 0))
	events.append({"kind": "actor_downed", "actor_id": actor_id})
	var next_state: Variant = Reducer.apply(state, deltas)
	return {"state": next_state, "events": events}


static func cancel_lightness_startup(state: Dictionary, actor_id: String, reason: String) -> Dictionary:
	var cancelled := Traversal.interrupt_startup_deltas(state, actor_id, reason)
	if not bool(cancelled.get("ok", false)):
		return {"ok": false, "state": null, "event": {}, "diagnostic": cancelled.get("diagnostic", "")}
	var next_state: Variant = Reducer.apply(state, cancelled["deltas"])
	return {"ok": next_state != null, "state": next_state, "event": cancelled["event"], "diagnostic": ""}


static func defer_air_downing(state: Dictionary, actor_id: String, tick: int) -> Dictionary:
	if not state.get("actors", {}).has(actor_id) or not Traversal.is_airborne(state["actors"][actor_id]):
		return {"ok": false, "state": null, "event": {}, "diagnostic": "actor is not airborne"}
	if Traversal.is_incapacitated(state["actors"][actor_id]):
		return {"ok": true, "state": state.duplicate(true), "event": {}, "diagnostic": ""}
	var deltas: Array[WorldDelta] = clear_intent_deltas(actor_id)
	deltas.append(_actor_delta(actor_id, "lightness_pending_downed", true))
	deltas.append(_actor_delta(actor_id, "is_guarding", false))
	deltas.append(_delta("actors.%s.stats.hp" % actor_id, "set", 0))
	var next_state: Variant = Reducer.apply(state, deltas)
	return {"ok": next_state != null, "state": next_state, "event": {"kind": "air_downing_deferred",
		"actor_id": actor_id, "tick": tick}, "diagnostic": ""}


static func _actor_delta(actor_id: String, field: String, value: Variant) -> WorldDelta:
	return _delta("actors.%s.%s" % [actor_id, field], "set", value)


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return DeltaDef.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-03 movement"})
