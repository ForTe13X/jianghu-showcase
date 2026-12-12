class_name RtCommandRules
extends RefCounted
## Session-level mode changes; existing actions and in-flight movement are preserved.

const MODES := ["manual", "assist", "auto"]
const BattleReducer = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")


static func set_mode_deltas(state: Dictionary, actor_id: String, mode: String) -> Dictionary:
	if not state["actors"].has(actor_id):
		return {"ok": false, "deltas": [], "diagnostic": "unknown mode actor"}
	if not MODES.has(mode):
		return {"ok": false, "deltas": [], "diagnostic": "unsupported control mode"}
	var actor: Dictionary = state["actors"][actor_id]
	var old_mode := String(actor.get("control_mode", "npc"))
	if old_mode == "npc":
		return {"ok": false, "deltas": [], "diagnostic": "NPC control mode is not player-switchable"}
	if old_mode == mode:
		return {"ok": true, "deltas": [], "event": {"kind": "control_mode_unchanged",
			"actor_id": actor_id, "mode": mode, "tick": int(state["combat_tick"])}}
	var deltas: Array[WorldDelta] = BattleReducer.clear_intent_deltas(actor_id)
	deltas.append(_delta("actors.%s.control_mode" % actor_id, "set", mode))
	deltas.append(_delta("actors.%s.policy_pending_kind" % actor_id, "set", ""))
	deltas.append(_delta("actors.%s.policy_pending_target_id" % actor_id, "set", ""))
	deltas.append(_delta("actors.%s.policy_pending_cell_x" % actor_id, "set", -1))
	deltas.append(_delta("actors.%s.policy_pending_cell_y" % actor_id, "set", -1))
	deltas.append(_delta("actors.%s.policy_pending_delivery_tick" % actor_id, "set", -1))
	deltas.append(_delta("actors.%s.policy_next_evaluate_tick" % actor_id, "set",
		int(state["combat_tick"]) + 1))
	return {"ok": true, "deltas": deltas, "event": {"kind": "control_mode_changed",
		"actor_id": actor_id, "from": old_mode, "to": mode, "tick": int(state["combat_tick"]),
		"cleared_pending_intent": true}}


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-09 control source change"})
