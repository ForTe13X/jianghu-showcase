class_name WorldSparringSettlementCandidate
extends RefCounted

## Builds a detached B05 world image from the saved, drained RT checkpoint.
## The result is inspection data. Only SkeletonMain may authorize and
## compare-and-save a freshly recomputed schema-3 pending transaction.

const PLAN_SCHEMA_VERSION := 1
const SOURCE_SYSTEM := "world_sparring_settlement_candidate"
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const OutcomeProjector = preload("res://game/battle/world_sparring_outcome.gd")


static func plan(world_state: Dictionary) -> Dictionary:
	var projected := OutcomeProjector.project(world_state)
	if not bool(projected.get("ok", false)):
		return _failed("terminal checkpoint projection failed: %s" % String(
			projected.get("diagnostic", "unknown projection failure")))
	var outcome_value: Variant = projected.get("outcome", null)
	if typeof(outcome_value) != TYPE_DICTIONARY:
		return _failed("terminal projection has no outcome")
	var outcome: Dictionary = outcome_value
	var outcome_hash := String(projected.get("outcome_hash", ""))
	if int(outcome.get("schema_version", 0)) != OutcomeProjector.OUTCOME_SCHEMA_VERSION \
			or not bool(outcome.get("candidate_only", false)) \
			or bool(outcome.get("world_settlement_allowed", true)) \
			or outcome_hash.is_empty() or StateHash.of(outcome) != outcome_hash:
		return _failed("terminal projection candidate identity changed")
	var active: Dictionary = world_state[WorldState.ACTIVE_BATTLE_KEY]
	var battle_id := String(active["battle_id"])
	if (world_state[WorldState.SETTLEMENT_RECEIPTS_KEY] as Dictionary).has(battle_id):
		return _failed("a settlement receipt already exists for this battle")
	if not _source_start_matches_world(world_state, active):
		return _failed("pinned RT player starting resources differ from the frozen world")
	var player: Dictionary = world_state["player"]
	var stats: Dictionary = player["stats"]
	var hp_before_value: Variant = stats.get("hp", null)
	var hp_cap_value: Variant = player.get(WorldState.PLAYER_HP_MAX_KEY, null)
	var qi_before_value: Variant = player.get(WorldState.PLAYER_CURRENT_QI_KEY, null)
	var qi_cap_value: Variant = stats.get("inner", null)
	if typeof(hp_before_value) != TYPE_INT or typeof(hp_cap_value) != TYPE_INT \
			or typeof(qi_before_value) != TYPE_INT or typeof(qi_cap_value) != TYPE_INT:
		return _failed("durable player resources are not integers")
	var hp_before := int(hp_before_value)
	var hp_cap := int(hp_cap_value)
	var qi_before := int(qi_before_value)
	var qi_cap := int(qi_cap_value)
	if hp_before < 0 or hp_before > hp_cap or qi_before < 0 or qi_before > qi_cap:
		return _failed("durable player resources exceed their caps")
	if typeof(outcome.get("player_hp_max", null)) != TYPE_INT \
			or typeof(outcome.get("player_qi_max", null)) != TYPE_INT \
			or int(outcome["player_hp_max"]) != hp_cap \
			or int(outcome["player_qi_max"]) != qi_cap:
		return _failed("terminal RT resource caps differ from durable player caps")
	if int(world_state["battles_fought"]) >= WorldState.INT64_MAX:
		return _failed("battle counter cannot advance")
	if active["frozen_cost_policy"] != WorldState.rt_sparring_frozen_cost_policy():
		return _failed("pending sparring cost policy is not supported")

	var receipt_payload := {
		"result": String(outcome["result"]),
		"combat_tick": int(outcome["combat_tick"]),
		"checkpoint_state_hash": String(outcome["checkpoint_state_hash"]),
		"player_hp_before": hp_before,
		"player_hp_after": int(outcome["player_hp"]),
		"player_qi_before": qi_before,
		"player_qi_after": int(outcome["player_qi"]),
		"rival_hp_after": int(outcome["rival_hp"]),
		"rival_qi_after": int(outcome["rival_qi"]),
	}
	var receipt := {
		"schema_version": WorldState.RT_SETTLEMENT_RECEIPT_SCHEMA_VERSION,
		"battle_id": battle_id,
		"attempt_seq": int(active["attempt_seq"]),
		"outcome_hash": outcome_hash,
		"settlement_policy_version": WorldState.RT_SPARRING_POLICY_ID,
		"receipt_payload": receipt_payload,
	}
	var deltas: Array = [
		WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set",
			"value": int(outcome["player_hp"]), "source_system": SOURCE_SYSTEM,
			"reason": "rt_sparring_terminal_hp"}),
		WorldDelta.from_dict({"target_path": "player.current_qi", "op": "set",
			"value": int(outcome["player_qi"]), "source_system": SOURCE_SYSTEM,
			"reason": "rt_sparring_terminal_qi"}),
		WorldDelta.from_dict({"target_path": "battles_fought", "op": "add",
			"value": 1, "source_system": SOURCE_SYSTEM,
			"reason": "rt_sparring_completed"}),
	]
	for delta in deltas:
		if delta == null:
			return _failed("settlement delta could not be constructed")
	var transitions: Array[Dictionary] = [
		{"target_path": "", "key": WorldState.ACTIVE_BATTLE_KEY,
			"expected": active, "value": {}},
		{"target_path": WorldState.SETTLEMENT_RECEIPTS_KEY, "key": battle_id,
			"expected": null, "value": receipt},
	]
	var candidate_value: Variant = Reducer.apply_with_dictionary_transitions(
		world_state, deltas, transitions)
	if typeof(candidate_value) != TYPE_DICTIONARY \
			or not WorldState.is_valid(candidate_value):
		return _failed("settlement reducer rejected the detached world candidate")
	var candidate: Dictionary = candidate_value
	if int(candidate["next_seed"]) != int(world_state["next_seed"]) \
			or int(candidate["battles_fought"]) != int(world_state["battles_fought"]) + 1:
		return _failed("settlement changed the legacy seed or battle count unexpectedly")
	var planned := {
		"ok": true,
		"schema_version": PLAN_SCHEMA_VERSION,
		"candidate_only": true,
		"world_settlement_allowed": false,
		"pre_state_hash": StateHash.of(world_state),
		"outcome_hash": outcome_hash,
		"receipt": receipt,
		"candidate_state": candidate,
		"diagnostic": "",
	}
	_freeze_tree(planned)
	return planned


static func _source_start_matches_world(world_state: Dictionary, active: Dictionary) -> bool:
	var setup: Dictionary = active["setup_snapshot"]
	var scenario_value: Variant = setup.get("scenario", null)
	if typeof(scenario_value) != TYPE_DICTIONARY:
		return false
	var units_value: Variant = (scenario_value as Dictionary).get("units", null)
	if typeof(units_value) != TYPE_ARRAY:
		return false
	var player: Dictionary = world_state["player"]
	var world_stats: Dictionary = player["stats"]
	var found := 0
	for unit_value: Variant in units_value:
		if typeof(unit_value) != TYPE_DICTIONARY:
			return false
		var unit: Dictionary = unit_value
		if String(unit.get("unit_id", "")) != String(active["player_actor_id"]):
			continue
		found += 1
		if String(unit.get("side", "")) != "player":
			return false
		var rt_stats_value: Variant = unit.get("stats", null)
		if typeof(rt_stats_value) != TYPE_DICTIONARY:
			return false
		var rt_stats: Dictionary = rt_stats_value
		for pair: Array in [["hp", world_stats.get("hp", null)],
				["hp_max", player.get(WorldState.PLAYER_HP_MAX_KEY, null)],
				["qi", player.get(WorldState.PLAYER_CURRENT_QI_KEY, null)],
				["qi_max", world_stats.get("inner", null)]]:
			if typeof(pair[1]) != TYPE_INT \
					or typeof(rt_stats.get(pair[0], null)) != TYPE_INT \
					or int(rt_stats[pair[0]]) != int(pair[1]):
				return false
	return found == 1


static func _freeze_tree(value: Variant) -> void:
	if typeof(value) == TYPE_DICTIONARY:
		var d: Dictionary = value
		for key in d:
			_freeze_tree(d[key])
		d.make_read_only()
	elif typeof(value) == TYPE_ARRAY:
		var a: Array = value
		for item in a:
			_freeze_tree(item)
		a.make_read_only()


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "candidate_only": true,
		"world_settlement_allowed": false, "candidate_state": {},
		"receipt": {}, "diagnostic": reason}
