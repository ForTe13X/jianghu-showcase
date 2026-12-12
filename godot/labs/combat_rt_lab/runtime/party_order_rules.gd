class_name RtPartyOrderRules
extends RefCounted
## Finite companion orders. Commands identify a living visible ally/enemy or a walkable cell.

const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const BattleReducer = preload("res://labs/combat_rt_lab/runtime/rt_battle_reducer.gd")

const ORDERS := ["follow", "hold_cell", "focus_target", "protect_unit", "withdraw"]


static func set_order_deltas(state: Dictionary, actor_id: String, payload: Dictionary) -> Dictionary:
	if not state["actors"].has(actor_id):
		return _rejected("unknown companion")
	var actor: Dictionary = state["actors"][actor_id]
	if String(actor["side"]) != "player" or bool(actor.get("is_escaped", false)) \
			or String(actor.get("control_mode", "manual")) == "manual":
		return _rejected("only an AI-controlled ally can receive a party order")
	var order := String(payload.get("order", ""))
	if not ORDERS.has(order):
		return _rejected("unsupported party order")
	var target_id := String(payload.get("target_id", ""))
	var cell: Array = payload.get("cell", [])
	if order in ["follow", "focus_target", "protect_unit"]:
		if not state["actors"].has(target_id):
			return _rejected("party-order target is not in this battle")
		var target: Dictionary = state["actors"][target_id]
		if bool(target["is_downed"]) or bool(target.get("is_escaped", false)):
			return _rejected("party-order target is downed or escaped")
		var wants_enemy := order == "focus_target"
		if (String(target["side"]) != String(actor["side"])) != wants_enemy:
			return _rejected("party-order target has the wrong side")
	elif cell.size() != 2 or not GridRules.is_walkable(state["board"], cell):
		return _rejected("party-order cell is outside walkable terrain")
	if order in ["hold_cell", "withdraw"]:
		var occupant := GridRules.occupant_at(state["occupancy"], cell)
		var reservation := GridRules.reservation_at(state["move_reservations"], cell)
		if (not occupant.is_empty() and occupant != actor_id) \
				or (not reservation.is_empty() and reservation != actor_id):
			return _rejected("party-order cell is occupied or reserved")
	var deltas: Array[WorldDelta] = BattleReducer.clear_intent_deltas(actor_id)
	deltas.append(_delta("actors.%s.party_order_kind" % actor_id, "set", order))
	deltas.append(_delta("actors.%s.party_order_target_id" % actor_id, "set", target_id))
	deltas.append(_delta("actors.%s.party_order_cell_x" % actor_id, "set",
		int(cell[0]) if cell.size() == 2 else -1))
	deltas.append(_delta("actors.%s.party_order_cell_y" % actor_id, "set",
		int(cell[1]) if cell.size() == 2 else -1))
	deltas.append(_delta("actors.%s.policy_pending_kind" % actor_id, "set", ""))
	deltas.append(_delta("actors.%s.policy_pending_target_id" % actor_id, "set", ""))
	deltas.append(_delta("actors.%s.policy_pending_cell_x" % actor_id, "set", -1))
	deltas.append(_delta("actors.%s.policy_pending_cell_y" % actor_id, "set", -1))
	deltas.append(_delta("actors.%s.policy_pending_delivery_tick" % actor_id, "set", -1))
	deltas.append(_delta("actors.%s.policy_next_evaluate_tick" % actor_id, "set",
		int(state["combat_tick"]) + 1))
	return {"ok": true, "deltas": deltas, "event": {"kind": "party_order_changed",
		"actor_id": actor_id, "order": order, "target_id": target_id,
		"cell": cell.duplicate(), "tick": int(state["combat_tick"])}}


static func _rejected(diagnostic: String) -> Dictionary:
	return {"ok": false, "deltas": [], "diagnostic": diagnostic}


static func _delta(path: String, operation: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": operation, "value": value,
		"source_system": "combat_rt_lab", "reason": "RT-10 companion party order"})
