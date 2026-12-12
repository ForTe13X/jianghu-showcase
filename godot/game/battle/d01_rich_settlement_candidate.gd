class_name D01RichSettlementCandidate
extends RefCounted
## Detached complete ordinary settlement transaction. No saver, scene, global
## RNG or live stream is touched. Main re-plans against its committed world and
## performs the sole compare-and-save before adopting this candidate/cursor.

const OwnershipCatalogs = preload("res://game/build/ownership_catalog_compatibility.gd")
const PLAN_SCHEMA_VERSION: int = 1
const SOURCE_SYSTEM: String = "d01_rich_settlement_candidate"
const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const Outcome = preload("res://game/battle/world_encounter_outcome.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")


## The host accepts replay against the saved base and CAS-persists its checkpoint
## before invoking this plan. A self-hash is not proof of that durable lineage.
static func plan(world_state: Dictionary) -> Dictionary:
	if not WorldState.is_valid(world_state):
		return _failed("ordinary settlement base is invalid")
	var active: Dictionary = world_state[WorldState.ACTIVE_BATTLE_KEY]
	if active.is_empty() or int(active["schema_version"]) != WorldState.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION:
		return _failed("no ordinary source attempt is pending")
	if active["source_admission_id"] != WorldState.RT_ORDINARY_SOURCE_ADMISSION_V3_ID \
			or not Inventory.is_valid(world_state[WorldState.INVENTORY_KEY]):
		return _failed("rich settlement requires the explicit source3/inventory2 variant")
	var battle_id: String = String(active["battle_id"])
	if (world_state[WorldState.SETTLEMENT_RECEIPTS_KEY] as Dictionary).has(battle_id):
		return _failed("ordinary attempt already has a durable receipt")
	if int(world_state["battles_fought"]) == WorldState.INT64_MAX:
		return _failed("ordinary battle count cannot advance")
	var projected: Dictionary = Outcome.project(world_state)
	if not bool(projected.get("ok", false)):
		return _failed("ordinary terminal projection failed: %s" % projected.get("diagnostic", ""))
	var outcome: Dictionary = projected["outcome"]
	var outcome_hash: String = String(projected["outcome_hash"])
	if StateHash.of(outcome) != outcome_hash:
		return _failed("ordinary terminal projection identity changed")
	var player: Dictionary = world_state["player"]
	var player_stats: Dictionary = player["stats"]
	if int(outcome["player_hp_max"]) != int(player[WorldState.PLAYER_HP_MAX_KEY]) \
			or int(outcome["player_qi_max"]) != int(player_stats["inner"]):
		return _failed("ordinary terminal caps differ from durable source caps")
	var ordinary_v: Variant = WorldState.ordinary_battle_outcome_deltas(world_state, projected["consequence"])
	if typeof(ordinary_v) != TYPE_ARRAY:
		return _failed("ordinary consequence DTO or record arithmetic is invalid")
	var ordinary_deltas: Array = ordinary_v
	# Only inspect the reducer-computed consequence fields. This partial image
	# intentionally still carries the old frozen active pin; never validate or
	# publish it as a world. The complete reducer candidate below clears active.
	var consequence_v: Variant = Reducer.apply(world_state, ordinary_deltas)
	if typeof(consequence_v) != TYPE_DICTIONARY:
		return _failed("ordinary consequence reducer failed")
	var consequences: Dictionary = consequence_v
	var reward: Dictionary = Rewards.matches_snapshot(String(active["trigger_id"]), active["reward_snapshot"])
	if not bool(reward.get("ok", false)):
		return _failed(String(reward.get("diagnostic", "ordinary reward source is invalid")))
	var catalog: Dictionary = OwnershipCatalogs.load_for_inventory(world_state[WorldState.INVENTORY_KEY])
	if not bool(catalog.get("ok", false)) or not bool(Inventory.validate_source(
			world_state[WorldState.INVENTORY_KEY], catalog["item_defs"], catalog["affix_defs"]).get("ok", false)):
		return _failed("rich settlement inventory source is unavailable")
	for item_id: String in active["reward_snapshot"]["item_definition_hashes"]:
		if not catalog["item_defs"].has(item_id) or Catalog.item_hash(catalog["item_defs"][item_id]) \
				!= active["reward_snapshot"]["item_definition_hashes"][item_id]:
			return _failed("rich reward ownership catalog differs from the preserved old recipe")
	var table_id: String = String(active["reward_snapshot"]["table_id"])
	var loot_report: Dictionary = {"from_table": table_id, "items": []}
	var encoded_before: Dictionary = world_state.get(WorldState.RNG_CURSORS_KEY, {}).duplicate(true)
	var encoded_after: Dictionary = encoded_before.duplicate(true)
	var deltas: Array = ordinary_deltas.duplicate()
	if String(outcome["world_result"]) == "win" and not table_id.is_empty():
		for stream_name: String in encoded_before:
			if not RngService.STREAM_NAMES.has(stream_name):
				return _failed("ordinary loot cannot restore an unsupported saved RNG stream")
		var working_rng: RngService = RngService.new(WorldState.run_seed(world_state))
		working_rng.restore_cursors(WorldState.decode_rng_cursors(encoded_before))
		var table: LtLootTableDef = reward["table"]
		var rolled_v: Variant = LtLootSystem.roll(table, working_rng)
		if typeof(rolled_v) != TYPE_DICTIONARY:
			return _failed("ordinary loot roll failed; working cursor discarded")
		loot_report = rolled_v
		encoded_after = WorldState.encode_rng_cursors(working_rng.snapshot_cursors())
		for stream_name: String in encoded_before:
			if stream_name != LtLootSystem.STREAM_NAME \
					and encoded_after.get(stream_name, null) != encoded_before[stream_name]:
				return _failed("ordinary loot changed another named RNG stream")
		for stream_name: String in encoded_after:
			if stream_name != LtLootSystem.STREAM_NAME and not encoded_before.has(stream_name):
				return _failed("ordinary loot instantiated another named RNG stream")
	var grants: Array[Dictionary] = []
	for item_id: String in loot_report["items"]:
		grants.append({"definition_id": item_id, "quantity": 1, "fixed_option_id": ""})
	var origin := {"kind": "rt_reward", "source_id": String(active["trigger_id"]),
		"transaction_id": "rt.reward:" + battle_id}
	var grant_plan: Dictionary = Ledger.plan_grant(world_state[WorldState.INVENTORY_KEY], grants, origin,
		catalog["item_defs"], catalog["affix_defs"])
	if not bool(grant_plan.get("ok", false)):
		return _failed("rich reward grant refused; working cursor and instance IDs discarded: " + String(grant_plan.get("diagnostic", "")))
	var inventory_after: Dictionary = grant_plan["inventory_after"]
	var assigned: Array = grant_plan["receipt"]["assigned_instance_ids"].duplicate()
	var assigned_records: Dictionary = {}
	for instance_id: String in assigned:
		assigned_records[instance_id] = inventory_after["instances"][instance_id].duplicate(true)
	var grant_proof := {"schema_version": 1, "pre_inventory_hash": grant_plan["pre_inventory_hash"],
		"post_inventory_hash": StateHash.of(inventory_after),
		"next_instance_seq_before": world_state[WorldState.INVENTORY_KEY]["next_instance_seq"],
		"next_instance_seq_after": inventory_after["next_instance_seq"], "assigned_instance_ids": assigned,
		"assigned_instances": assigned_records, "stack_deltas": grant_plan["receipt"]["stack_deltas"].duplicate(true),
		"item_definition_hashes": active["reward_snapshot"]["item_definition_hashes"].duplicate(true),
		"origin": origin, "loot_report_hash": StateHash.of(loot_report)}
	deltas.append(_delta("player.current_qi", "set", int(outcome["player_qi"]), "rt_ordinary_terminal_qi"))
	deltas.append(_delta("battles_fought", "add", 1, "rt_ordinary_completed"))
	for delta: Variant in deltas:
		if delta == null:
			return _failed("ordinary settlement delta construction failed")
	var source_pins: Dictionary = {}
	for key: String in ["world_revision_hash", "setup_hash", "content_hash", "mapping_version",
			"ruleset_id", "ruleset_version", "scenario_id", "seed", "reward_snapshot"]:
		source_pins[key] = active[key].duplicate(true) if typeof(active[key]) == TYPE_DICTIONARY else active[key]
	var receipt_payload: Dictionary = {"schema_version": 2, "context_kind": WorldState.RT_ORDINARY_CONTEXT_KIND,
		"trigger_id": String(active["trigger_id"]), "encounter_id": String(active["encounter_id"]),
		"source_admission_id": String(active["source_admission_id"]), "result": String(outcome["result"]),
		"world_result": String(outcome["world_result"]), "combat_tick": int(outcome["combat_tick"]),
		"combat_tick_limit": int(outcome["combat_tick_limit"]),
		"checkpoint_state_hash": String(outcome["checkpoint_state_hash"]), "source_pins": source_pins,
		"player": {"hp_before": int(player_stats["hp"]), "hp_after": int(outcome["player_hp"]),
			"hp_max_before": int(player[WorldState.PLAYER_HP_MAX_KEY]),
			"hp_max_after": int(consequences["player"][WorldState.PLAYER_HP_MAX_KEY]),
			"qi_before": int(player[WorldState.PLAYER_CURRENT_QI_KEY]), "qi_after": int(outcome["player_qi"]),
			"qi_max": int(player_stats["inner"]), "downed_tick": int(outcome["player_downed_tick"])},
		"record_before": world_state[WorldState.RECORD_KEY].duplicate(true),
		"record_after": consequences[WorldState.RECORD_KEY].duplicate(true),
		"enemy_resources": outcome["enemy_resources"].duplicate(true),
		"downed_enemy_ids": outcome["downed_enemy_ids"].duplicate(), "loot_report": loot_report.duplicate(true),
		"loot_cursor_before": String(encoded_before.get(LtLootSystem.STREAM_NAME, "")),
		"loot_cursor_after": String(encoded_after.get(LtLootSystem.STREAM_NAME, "")), "inventory_grant": grant_proof}
	var receipt: Dictionary = {"schema_version": WorldState.RT_ORDINARY_RICH_SETTLEMENT_RECEIPT_SCHEMA_VERSION,
		"battle_id": battle_id, "attempt_seq": int(active["attempt_seq"]), "outcome_hash": outcome_hash,
		"settlement_policy_version": WorldState.RT_ORDINARY_RICH_POLICY_ID, "receipt_payload": receipt_payload}
	var transitions: Array[Dictionary] = [
		{"target_path": "", "key": WorldState.INVENTORY_KEY, "expected": world_state[WorldState.INVENTORY_KEY], "value": inventory_after},
		{"target_path": "", "key": WorldState.ACTIVE_BATTLE_KEY, "expected": active, "value": {}},
		{"target_path": WorldState.SETTLEMENT_RECEIPTS_KEY, "key": battle_id, "expected": null, "value": receipt}]
	if encoded_after != encoded_before:
		transitions.append({"target_path": "", "key": WorldState.RNG_CURSORS_KEY,
			"expected": world_state.get(WorldState.RNG_CURSORS_KEY, null), "value": encoded_after})
	var candidate_v: Variant = Reducer.apply_with_dictionary_transitions(world_state, deltas, transitions)
	if typeof(candidate_v) != TYPE_DICTIONARY or not WorldState.is_valid(candidate_v):
		return _failed("ordinary complete reducer candidate is invalid")
	var candidate: Dictionary = candidate_v
	if int(candidate["next_seed"]) != int(world_state["next_seed"]) \
			or int(candidate["current_day"]) != int(world_state["current_day"]) \
			or int(candidate["battles_fought"]) != int(world_state["battles_fought"]) + 1:
		return _failed("ordinary settlement changed a legacy clock, seed or battle count unexpectedly")
	var planned: Dictionary = {"ok": true, "schema_version": PLAN_SCHEMA_VERSION,
		"candidate_only": true, "world_settlement_allowed": false, "already_settled": false,
		"pre_state_hash": StateHash.of(world_state), "outcome_hash": outcome_hash,
		"receipt": receipt, "candidate_state": candidate, "diagnostic": ""}
	_freeze_tree(planned)
	return planned


static func _delta(path: String, op: String, value: int, reason: String) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value,
		"source_system": SOURCE_SYSTEM, "reason": reason})


static func _freeze_tree(value: Variant) -> void:
	if typeof(value) == TYPE_DICTIONARY:
		for item: Variant in value.values():
			_freeze_tree(item)
		value.make_read_only()
	elif typeof(value) == TYPE_ARRAY:
		for item: Variant in value:
			_freeze_tree(item)
		value.make_read_only()


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "candidate_only": true, "world_settlement_allowed": false,
		"already_settled": false, "found": false, "candidate_state": {}, "receipt": {}, "diagnostic": reason}
