extends GutTest
## Exact persisted grammar and World arithmetic fixtures. These constructed
## terminal receipts are NOT replay/host-lineage evidence; Root's Tx suite owns
## actual reducer combat, checkpoint CAS, drain and receipt-first retry.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Protocol = preload("res://game/battle/escort_ledger_battle_protocol.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const Source = preload("res://game/battle/escort_ledger_source_admission.gd")
const Tx = preload("res://game/battle/escort_ledger_transaction.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")


func _delta(path: String, op: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value,
		"source_system": "test", "reason": "explicit_protocol_arithmetic_fixture"})


func _room() -> Dictionary:
	var adopted := World.plan_upgrade_rich_build(World.new_game(91), Catalog.load_v2())
	assert_true(adopted.get("ok", false), str(adopted.get("diagnostic")))
	if not adopted.get("ok", false): return {}
	var at: Dictionary = Reducer.apply(adopted["candidate_state"], [_delta("player_tile", "set", Geometry.TILE_ID)])
	var entered := World.plan_enter_escort_ledger(at, Geometry.definition())
	assert_true(entered.get("ok", false), str(entered.get("diagnostic")))
	return entered.get("candidate_state", {})


func _walk(state: Dictionary, goal: Array) -> Dictionary:
	var start: Array = World.escort_ledger_visit(state)["cell"]
	var queue: Array = [start]
	var paths := {str(start): [start]}
	while not queue.is_empty():
		var at: Array = queue.pop_front()
		if at == goal: break
		for to: Array in Geometry.cardinal_neighbors(at):
			if paths.has(str(to)): continue
			var path: Array = paths[str(at)].duplicate(true)
			path.append(to)
			paths[str(to)] = path
			queue.append(to)
	assert_true(paths.has(str(goal)))
	if not paths.has(str(goal)): return {}
	var current := state
	var path: Array = paths[str(goal)]
	for index in range(1, path.size()):
		var from: Array = path[index - 1]
		var to: Array = path[index]
		var step := World.plan_step_escort_ledger(current, [to[0] - from[0], to[1] - from[1]], from, Geometry.definition())
		assert_true(step.get("ok", false), str(step.get("diagnostic")))
		if not step.get("ok", false): return {}
		current = step["candidate_state"]
	return current


func _fixture(result: String = "player_win", late_player_down: bool = false) -> Dictionary:
	var world := _room()
	if world.is_empty(): return {}
	var endpoints := World.escort_ledger_room_actors(world)
	var before: Dictionary = World.escort_ledger_visit(world)
	var reward: Dictionary = Rewards.describe(Protocol.TRIGGER_ID)["reward_snapshot"]
	var id := Protocol.BATTLE_PREFIX + "000001"
	var loss := World.player_hp(world) if late_player_down or result in ["defeat", "draw"] else 10
	endpoints["player"]["hp"] -= loss
	endpoints["player"]["downed_tick"] = 5 if endpoints["player"]["hp"] == 0 else -1
	endpoints["player"]["qi"] = 9
	endpoints["saber"]["hp"] = 40 if result == "timeout" else 0
	endpoints["saber"]["downed_tick"] = -1 if result == "timeout" else 2
	endpoints["crossbow"]["hp"] = 0 if result not in ["defeat", "timeout"] else 19
	endpoints["crossbow"]["downed_tick"] = (5 if result == "draw" else 3) if endpoints["crossbow"]["hp"] == 0 else -1
	var after := before.duplicate(true)
	after["last_encounter_battle_id"] = id
	after["encounter_cleared"] = endpoints["crossbow"]["hp"] == 0 and endpoints["saber"]["hp"] == 0
	var evidence := {"schema_version": 1, "checkpoint_state_hash": "a".repeat(64), "geometry_id": Geometry.GEOMETRY_ID,
		"geometry_hash": Geometry.geometry_hash(), "player_actor_id": "player", "cell": before["cell"].duplicate(),
		"height": before["height"], "terminal_result": result, "projectiles_drained": true, "airborne_drained": true, "walks_settled": true}
	var enemies: Array = []
	var dead: Array = []
	var units: Array = []
	for actor: String in Protocol.ACTOR_IDS:
		var row: Dictionary = endpoints[actor]
		var initial: int = World.player_hp(world) if actor == "player" else Protocol.ENEMY_HP[actor]
		units.append({"id": actor, "character_id": row["character_id"], "side": row["side"], "hp": row["hp"], "hp_lost": initial - row["hp"]})
		if actor == "player": continue
		enemies.append({"id": actor, "character_id": row["character_id"], "hp": row["hp"], "hp_max": row["hp_max"], "qi": row["qi"], "qi_max": row["qi_max"], "downed_tick": row["downed_tick"]})
		if row["hp"] == 0: dead.append(actor)
	var consequence := {"schema_version": 1, "result": Protocol.RESULT_MAP[result], "units": units, "casualties": {"enemy": dead.duplicate()}}
	var outcome := {"schema_version": 1, "battle_id": id, "attempt_seq": 1, "seed": 91,
		"context_kind": Protocol.CONTEXT_KIND, "trigger_id": Protocol.TRIGGER_ID, "encounter_id": Protocol.ENCOUNTER_ID,
		"source_admission_id": Protocol.SOURCE_ADMISSION_ID, "world_revision_hash": StateHash.of(world), "setup_hash": "b".repeat(64),
		"content_hash": "c".repeat(64), "mapping_version": 1, "ruleset_id": Protocol.RULESET_ID, "ruleset_version": 1,
		"scenario_id": Protocol.SCENARIO_ID, "reward_snapshot": reward, "checkpoint_state_hash": evidence["checkpoint_state_hash"],
		"combat_tick": 8, "combat_tick_limit": 8 if result == "timeout" else 36000, "result": result,
		"world_result": Protocol.RESULT_MAP[result], "player_actor_id": "player", "player_hp": endpoints["player"]["hp"],
		"player_hp_max": endpoints["player"]["hp_max"], "player_qi": 9, "player_qi_max": endpoints["player"]["qi_max"],
		"player_downed_tick": endpoints["player"]["downed_tick"], "enemy_resources": enemies, "downed_enemy_ids": dead,
		"consequence": consequence, "actor_endpoints": endpoints, "visit_before": before, "visit_after": after, "return_evidence": evidence}
	var ordinary: Array = World.ordinary_battle_outcome_deltas(world, consequence)
	var cost: Dictionary = Reducer.apply(world, ordinary)
	var report := {"from_table": reward["table_id"], "items": []}
	var inventory: Dictionary = world[World.INVENTORY_KEY]
	var pins := {}
	for key: String in Protocol.SOURCE_PIN_KEYS:
		pins[key] = Geometry.geometry_hash() if key == "geometry_hash" else (StateHash.of(before) if key == "visit_hash" else outcome[key])
	var proof := {"schema_version": 1, "pre_inventory_hash": StateHash.of(inventory), "post_inventory_hash": StateHash.of(inventory),
		"next_instance_seq_before": inventory["next_instance_seq"], "next_instance_seq_after": inventory["next_instance_seq"],
		"assigned_instance_ids": [], "assigned_instances": {}, "stack_deltas": {}, "item_definition_hashes": reward["item_definition_hashes"].duplicate(true),
		"origin": {"kind": "rt_reward", "source_id": Protocol.TRIGGER_ID, "transaction_id": "rt.reward:" + id}, "loot_report_hash": StateHash.of(report)}
	var payload := {"schema_version": 1, "outcome": outcome, "source_pins": pins,
		"player": {"hp_before": World.player_hp(world), "hp_after": endpoints["player"]["hp"], "hp_max_before": World.player_hp_max(world),
			"hp_max_after": World.player_hp_max(cost), "qi_before": world["player"][World.PLAYER_CURRENT_QI_KEY], "qi_after": 9,
			"qi_max": endpoints["player"]["qi_max"], "downed_tick": endpoints["player"]["downed_tick"]},
		"record_before": world[World.RECORD_KEY].duplicate(true), "record_after": cost[World.RECORD_KEY].duplicate(true),
		"battles_fought_before": world["battles_fought"], "battles_fought_after": world["battles_fought"] + 1,
		"loot_report": report, "loot_cursor_before": "", "loot_cursor_after": "", "inventory_grant": proof,
		"return_context": Source.return_context(after), "visit_before": before, "visit_after": after, "return_evidence": evidence}
	var receipt := {"schema_version": 9, "battle_id": id, "attempt_seq": 1, "outcome_hash": StateHash.of(outcome),
		"settlement_policy_version": Protocol.POLICY_ID, "receipt_payload": payload}
	var deltas: Array = ordinary.duplicate()
	deltas.append(_delta("player.current_qi", "set", 9))
	deltas.append(_delta("battles_fought", "add", 1))
	deltas.append(_delta(World.NEXT_ATTEMPT_SEQ_KEY, "add", 1))
	var settled: Dictionary = Reducer.apply_with_dictionary_transitions(world, deltas, [
		{"target_path": "", "key": World.ESCORT_LEDGER_VISIT_KEY, "expected": before, "value": after},
		{"target_path": World.SETTLEMENT_RECEIPTS_KEY, "key": id, "expected": null, "value": receipt}])
	assert_eq(Protocol.receipt_diagnostic(receipt, id, 2), "")
	assert_true(World.is_valid(settled))
	return {"before": world, "settled": settled, "receipt": receipt, "outcome": outcome}


func test_actual_opening_shape_requires_three_source_identities_and_bound_profile_roles() -> void:
	var source := _walk(_room(), [13, 11])
	var start := Tx.begin(source, "saber")
	assert_true(start.get("ok", false), str(start.get("diagnostic")))
	if not start.get("ok", false): return
	var pending: Dictionary = start["candidate_state"]
	assert_true(World.is_valid(pending))
	var active: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
	assert_eq(active["schema_version"], 10)
	assert_eq(Protocol.setup_diagnostic(active["setup_snapshot"], active["content_hash"]), "")
	var changed: Dictionary = active["setup_snapshot"].duplicate(true)
	changed["enemy_profiles"][0]["loadout_id"] = "npc.qinghe.bailian_crossbow"
	assert_false(Protocol.setup_diagnostic(changed, active["content_hash"]).is_empty())
	changed = active["setup_snapshot"].duplicate(true)
	changed["enemy_profiles"][1]["authored_role_profile"] = {}
	assert_false(Protocol.setup_diagnostic(changed, active["content_hash"]).is_empty())
	assert_null(World.save_state_migrations()[19].call(pending), "Save19 cannot claim active10")


func test_receipt_pointer_retains_actual_resources_and_is_detached() -> void:
	var fixture := _fixture("defeat")
	var state: Dictionary = fixture["settled"]
	var rows := World.escort_ledger_room_actors(state)
	assert_eq(rows["crossbow"]["hp"], 19)
	assert_eq(rows["saber"]["hp"], 0)
	assert_eq(rows["player"]["hp"], 0)
	assert_eq(rows["player"]["qi"], 9)
	assert_false(World.escort_ledger_visit(state)["encounter_cleared"])
	rows["crossbow"]["cell"][0] = 0
	assert_eq(World.escort_ledger_room_actors(state)["crossbow"]["cell"], [20, 6])
	var outside := state.duplicate(true)
	outside.erase(World.ESCORT_LEDGER_VISIT_KEY)
	assert_true(World.is_valid(outside))
	assert_null(World.save_state_migrations()[19].call(outside), "Save19 cannot claim receipt9 even outside the room")


func test_resealed_record_count_cap_and_inventory_proof_tampering_is_refused() -> void:
	var fixture := _fixture()
	var state: Dictionary = fixture["settled"]
	var id: String = fixture["receipt"]["battle_id"]
	for mutation in range(5):
		var bad := state.duplicate(true)
		var payload: Dictionary = bad[World.SETTLEMENT_RECEIPTS_KEY][id]["receipt_payload"]
		match mutation:
			0: payload["record_after"]["wins"] += 1
			1: payload["record_after"]["defeated"][Protocol.PARTICIPANT_MAP["saber"]] += 1
			2: payload["battles_fought_after"] += 1
			3: payload["player"]["hp_max_after"] -= 1
			4: payload["inventory_grant"]["origin"]["source_id"] = World.RT_ORDINARY_TRIGGER_ID
		assert_false(World.is_valid(bad), "owning arithmetic/proof must reject mutation " + str(mutation))


func test_first_win_then_late_player_down_retains_win_and_real_zero_hp() -> void:
	var fixture := _fixture("player_win", true)
	var state: Dictionary = fixture["settled"]
	assert_true(World.is_valid(state))
	assert_eq(World.player_hp(state), 0)
	assert_eq(state[World.RECORD_KEY]["wins"], 1)
	assert_eq(state[World.RECORD_KEY]["losses"], 0)
	assert_true(World.escort_ledger_visit(state)["encounter_cleared"])
	assert_eq(fixture["outcome"]["result"], "player_win")
	assert_eq(World.player_hp_max(state), World.player_hp_max(fixture["before"]))


func test_simultaneous_draw_clears_roster_but_defeat_with_survivor_does_not() -> void:
	var draw := _fixture("draw")
	assert_true(World.escort_ledger_visit(draw["settled"])["encounter_cleared"])
	assert_eq(draw["settled"][World.RECORD_KEY]["wins"], 0)
	assert_eq(draw["settled"][World.RECORD_KEY]["loss_streak"], 0)
	var lost := _fixture("defeat")
	assert_false(World.escort_ledger_visit(lost["settled"])["encounter_cleared"])
	assert_eq(lost["settled"][World.RECORD_KEY]["losses"], 1)

	var timed := _fixture("timeout")
	assert_false(World.escort_ledger_visit(timed["settled"])["encounter_cleared"])
	assert_eq(timed["settled"][World.RECORD_KEY]["wins"], 0)
	assert_eq(timed["settled"][World.RECORD_KEY]["losses"], 0)


func test_pointer_time_flags_and_fully_drained_ground_return_are_not_independent_claims() -> void:
	var fixture := _fixture()
	var state: Dictionary = fixture["settled"]
	for key: String in ["last_encounter_battle_id", "encounter_cleared", "step_ticks"]:
		var bad := state.duplicate(true)
		bad[World.ESCORT_LEDGER_VISIT_KEY][key] = "" if key == "last_encounter_battle_id" else (false if key == "encounter_cleared" else -1)
		assert_false(World.is_valid(bad))
	for key: String in ["projectiles_drained", "airborne_drained", "walks_settled"]:
		var bad: Dictionary = fixture["outcome"].duplicate(true)
		bad["return_evidence"][key] = false
		assert_false(Protocol.outcome_diagnostic(bad).is_empty())
	var wrong: Dictionary = fixture["outcome"].duplicate(true)
	wrong["actor_endpoints"]["saber"]["height"] = 1
	assert_false(Protocol.outcome_diagnostic(wrong).is_empty())


func test_corpse_no_longer_blocks_and_only_physical_leave_reentry_resets_roster() -> void:
	var fixture := _fixture()
	var state := _walk(fixture["settled"], [13, 11])
	var onto := World.plan_step_escort_ledger(state, [0, -1], [13, 11], Geometry.definition())
	assert_true(onto.get("ok", false), str(onto.get("diagnostic")))
	assert_eq(onto["visit_after"]["cell"], [13, 10])
	assert_false(Source.plan_start(onto["candidate_state"], "saber").get("ok", false), "same visit cannot resurrect a fresh encounter")
	var exit := _walk(onto["candidate_state"], [11, 17])
	var leave := World.plan_leave_escort_ledger(exit, [11, 17], Geometry.definition())
	assert_true(leave["ok"])
	var reenter := World.plan_enter_escort_ledger(leave["candidate_state"], Geometry.definition())
	assert_true(reenter["ok"])
	assert_eq(World.escort_ledger_visit(reenter["candidate_state"])["last_encounter_battle_id"], "")
	assert_eq(World.escort_ledger_room_actors(reenter["candidate_state"])["saber"]["hp"], 65)
	assert_eq(World.player_hp(reenter["candidate_state"]), World.player_hp(fixture["settled"]))


func test_manual_requires_cleared_adjacent_room_then_grants_once_and_studies_owned_skill_once() -> void:
	var catalog := Catalog.load_v2()
	var martial := Martial.load_v2()
	assert_false(World.plan_claim_escort_ledger_manual(_room(), catalog)["ok"])
	var fixture := _fixture()
	assert_false(World.plan_claim_escort_ledger_manual(fixture["settled"], catalog)["ok"], "entry is far from the actual desk")
	var at := _walk(fixture["settled"], [10, 3])
	var before := at.duplicate(true)
	var claimed := World.plan_claim_escort_ledger_manual(at, catalog)
	assert_true(claimed.get("ok", false), str(claimed.get("diagnostic")))
	if not claimed.get("ok", false): return
	var owned: Dictionary = claimed["candidate_state"]
	assert_true(World.escort_ledger_manual_claimed(owned))
	assert_eq(at, before)
	assert_eq(owned[World.INVENTORY_KEY]["stack_counts"].get(World.ESCORT_LEDGER_MANUAL_ID), 1)
	assert_false(owned[World.INVENTORY_KEY]["learned_skills"].has(World.ESCORT_LEDGER_SKILL_ID))
	assert_false(World.plan_claim_escort_ledger_manual(owned, catalog)["ok"])
	var learned := World.plan_study_rich_manual(owned, World.ESCORT_LEDGER_MANUAL_ID, catalog, martial)
	assert_true(learned.get("ok", false), str(learned.get("diagnostic")))
	if not learned.get("ok", false): return
	var final: Dictionary = learned["candidate_state"]
	assert_true(final[World.INVENTORY_KEY]["learned_skills"].has(World.ESCORT_LEDGER_SKILL_ID))
	assert_eq(final[World.INVENTORY_KEY]["stack_counts"].get(World.ESCORT_LEDGER_MANUAL_ID, 0), 0)
	assert_eq(final[World.MARTIAL_BUILD_KEY], owned[World.MARTIAL_BUILD_KEY])
	assert_eq(final[World.RNG_CURSORS_KEY], owned[World.RNG_CURSORS_KEY])
	assert_false(World.plan_study_rich_manual(final, World.ESCORT_LEDGER_MANUAL_ID, catalog, martial)["ok"])
	assert_false(World.plan_claim_escort_ledger_manual(final, catalog)["ok"])
