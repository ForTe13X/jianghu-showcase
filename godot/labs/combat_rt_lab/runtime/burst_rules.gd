class_name RtBurstRules
extends RefCounted
## Tongming timing and Momentum are isolated experimental lab rules.

const MOMENTUM_CAP := 100
const COUNTER_MOMENTUM_REWARD := 20
const BURST_COST := 100
const BURST_DURATION_TICKS := 180
const MOMENTUM_LOCK_TICKS := 120
const STARTUP_BASIS_POINTS := 8000
const MINIMUM_STARTUP_TICKS := 6


static func activation_deltas(state: Dictionary, actor_id: String) -> Dictionary:
	if not state["actors"].has(actor_id):
		return {"ok": false, "deltas": [], "diagnostic": "unknown burst actor"}
	var actor: Dictionary = state["actors"][actor_id]
	if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)):
		return {"ok": false, "deltas": [], "diagnostic": "inactive actor cannot burst"}
	if int(actor.get("momentum", 0)) < BURST_COST:
		return {"ok": false, "deltas": [], "diagnostic": "Tongming requires 100 Momentum"}
	if bool(actor.get("burst_active", false)):
		return {"ok": false, "deltas": [], "diagnostic": "Tongming is already active"}
	var tick: int = int(state["combat_tick"])
	return {"ok": true, "deltas": [
		_delta("actors.%s.momentum" % actor_id, "set", int(actor["momentum"]) - BURST_COST),
		_delta("actors.%s.burst_active" % actor_id, "set", true),
		_delta("actors.%s.burst_until_tick" % actor_id, "set", tick + BURST_DURATION_TICKS),
	], "event": {"kind": "burst_started", "actor_id": actor_id, "tick": tick,
		"duration_ticks": BURST_DURATION_TICKS, "momentum_spent": BURST_COST}}


static func advance_deltas(state: Dictionary, tick: int) -> Dictionary:
	var deltas: Array[WorldDelta] = []
	var events: Array[Dictionary] = []
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if bool(actor.get("burst_active", false)) and tick >= int(actor.get("burst_until_tick", 0)):
			deltas.append(_delta("actors.%s.burst_active" % actor_id, "set", false))
			deltas.append(_delta("actors.%s.momentum_lock_until_tick" % actor_id, "set", tick + MOMENTUM_LOCK_TICKS))
			events.append({"kind": "burst_ended", "actor_id": actor_id, "tick": tick,
				"momentum_lock_until_tick": tick + MOMENTUM_LOCK_TICKS})
	return {"deltas": deltas, "events": events}


static func award_counter_delta(state: Dictionary, actor_id: String) -> Dictionary:
	if not state["actors"].has(actor_id):
		return {"deltas": [], "events": []}
	var actor: Dictionary = state["actors"][actor_id]
	var tick: int = int(state["combat_tick"])
	if tick < int(actor.get("momentum_lock_until_tick", 0)):
		return {"deltas": [], "events": [{"kind": "momentum_locked", "actor_id": actor_id,
			"tick": tick, "lock_until_tick": int(actor["momentum_lock_until_tick"]),
			"source": "counter"}]}
	var before: int = int(actor.get("momentum", 0))
	var after: int = mini(MOMENTUM_CAP, before + COUNTER_MOMENTUM_REWARD)
	return {"deltas": [_delta("actors.%s.momentum" % actor_id, "set", after)],
		"events": [{"kind": "momentum_gained", "actor_id": actor_id, "tick": tick,
			"source": "counter", "amount": after - before, "momentum": after}]}


static func effective_startup(actor: Dictionary, base_ticks: int, tick: int) -> int:
	if bool(actor.get("burst_active", false)) and tick < int(actor.get("burst_until_tick", 0)):
		return maxi(MINIMUM_STARTUP_TICKS,
			int(floor(float(base_ticks * STARTUP_BASIS_POINTS) / 10000.0)))
	return base_ticks


static func effective_counter_window(window: Array, base_ticks: int, effective_ticks: int) -> Array:
	if window.size() != 2 or base_ticks <= 0 or effective_ticks >= base_ticks:
		return window.duplicate()
	var start: int = int(floor(float(int(window[0]) * effective_ticks) / base_ticks))
	var end: int = int(ceil(float(int(window[1]) * effective_ticks) / base_ticks))
	start = clampi(start, 0, effective_ticks - 1)
	end = clampi(end, start + 1, effective_ticks)
	return [start, end]


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-13 Tongming burst"})
