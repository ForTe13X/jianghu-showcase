class_name LuQingCompanionTransaction
extends RefCounted
## Detached source/replay/ordinary settlement plans. Main owns the one disk CAS,
## adopts saved cursors, and restores the actual returned room only afterwards.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Source = preload("res://game/battle/lu_qing_companion_source.gd")
const Protocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Replay = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Rewards = preload("res://game/battle/world_encounter_reward_policy.gd")
const GearCatalog = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const GearBase = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")


static func begin(world: Dictionary, requested_actor_id: String) -> Dictionary:
	var admitted := Source.plan_start(world, requested_actor_id)
	if not admitted.get("ok", false): return admitted
	var seq: int = world[World.NEXT_ATTEMPT_SEQ_KEY]
	if seq >= World.INT64_MAX: return _failed("companion attempt sequence cannot advance")
	var request: Dictionary = admitted["request"]
	if request["source_world_hash"] != StateHash.of(world): return _failed("companion start precondition changed")
	var rng := RngService.new(World.run_seed(world))
	rng.restore_cursors(World.decode_rng_cursors(world.get(World.RNG_CURSORS_KEY, {})))
	var seed: int = rng.stream("battle").next_int(0, 2147483647)
	var cursors := World.encode_rng_cursors(rng.snapshot_cursors())
	var id := Protocol.BATTLE_PREFIX + "%06d" % seq
	var opening := Source.build_opening(world, request, id, seed)
	if not opening.get("ok", false): return opening
	var active: Dictionary = request.duplicate(true)
	active.erase("source_world_hash")
	active["schema_version"] = Protocol.ACTIVE_SCHEMA_VERSION
	active["battle_id"] = id
	active["attempt_seq"] = seq
	active["seed"] = seed
	active["setup_hash"] = admitted["setup_hash"]
	active["checkpoint_payload"] = opening["checkpoint_payload"]
	active["checkpoint_seq"] = 0
	active["last_checkpoint_commit"] = {}
	var allocated := world.duplicate(true)
	allocated[World.RNG_CURSORS_KEY] = cursors.duplicate(true)
	active["world_revision_hash"] = World.rt_battle_world_revision_hash(allocated)
	return _candidate(world, Reducer.apply_with_dictionary_transitions(world,
		[_delta(World.NEXT_ATTEMPT_SEQ_KEY, "add", 1)], [
			_transition(World.ACTIVE_BATTLE_KEY, {}, active),
			_transition(World.RNG_CURSORS_KEY, world.get(World.RNG_CURSORS_KEY), cursors)]))


static func prepare(world: Dictionary) -> Dictionary:
	if not World.is_valid(world): return _failed("companion pending world is invalid")
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	if active.get("schema_version") != Protocol.ACTIVE_SCHEMA_VERSION: return _failed("no companion attempt is pending")
	var diagnostic := Protocol.active_diagnostic(active, world[World.NEXT_ATTEMPT_SEQ_KEY], World.rt_battle_world_revision_hash(world))
	if not diagnostic.is_empty(): return _failed(diagnostic)
	var materialized := Source.content_for_setup(world, active["setup_snapshot"])
	if not materialized.get("ok", false): return materialized
	var content: Dictionary = materialized["content"]
	if content["content_hash"] != active["content_hash"]: return _failed("companion actual content identity changed")
	var reward := Rewards.matches_snapshot(Source.TRIGGER_ID, active["reward_snapshot"])
	if not reward["ok"]: return reward
	var decoded := Codec.decode_checkpoint(active["checkpoint_payload"], content)
	if not decoded.get("ok", false) or not _pins(decoded.get("state", {}), active):
		return _failed("companion saved checkpoint differs from the materialized source")
	var state: Dictionary = decoded["state"]
	if active["checkpoint_seq"] == 0:
		var opening: Variant = Factory.begin(content, Source.SCENARIO_ID, active["battle_id"], active["seed"])
		if not opening is Dictionary or opening != state: return _failed("companion checkpoint zero is not the source factory opening")
		var captured := Codec.capture_checkpoint(opening)
		if not captured["ok"] or Codec.encode_checkpoint(captured["checkpoint"]) != active["checkpoint_payload"]:
			return _failed("companion opening encoding differs")
	elif active["last_checkpoint_commit"].get("verified_state_hash") != StateHash.of(state):
		return _failed("companion checkpoint differs from its saved replay commit")
	return {"ok": true, "content": content, "state": state, "descriptor": active.duplicate(true), "diagnostic": ""}


static func checkpoint(world: Dictionary, payload: String, segment: Variant) -> Dictionary:
	var prepared := prepare(world)
	if not prepared.get("ok", false): return prepared
	if not segment is Dictionary or StateHash.of(segment).is_empty(): return _failed("companion replay segment must be canonical data")
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var last: Dictionary = active["last_checkpoint_commit"]
	if payload == active["checkpoint_payload"] and not last.is_empty() \
			and last["proposed_checkpoint_hash"] == payload.sha256_text() and last["segment_hash"] == StateHash.of(segment):
		return {"ok": true, "already_committed": true, "pre_state_hash": StateHash.of(world),
			"candidate_state": world.duplicate(true), "diagnostic": ""}
	var verified := Replay.verify(active["checkpoint_payload"], prepared["content"], segment)
	if not verified.get("ok", false): return _failed("companion checkpoint segment failed independent replay: " + String(verified.get("diagnostic", "")))
	var proposed := Codec.decode_checkpoint(payload, prepared["content"])
	if not proposed.get("ok", false) or proposed["state"] != verified["state"] or not _pins(verified["state"], active):
		return _failed("companion proposed checkpoint is not the exact replayed result")
	if active["checkpoint_seq"] == World.INT64_MAX: return _failed("companion checkpoint sequence cannot advance")
	var next := active.duplicate(true)
	next["checkpoint_payload"] = payload
	next["checkpoint_seq"] += 1
	next["last_checkpoint_commit"] = {"schema_version": 1,
		"base_checkpoint_hash": String(active["checkpoint_payload"]).sha256_text(),
		"proposed_checkpoint_hash": payload.sha256_text(), "segment_hash": StateHash.of(segment),
		"verified_state_hash": StateHash.of(verified["state"])}
	return _candidate(world, Reducer.apply_with_dictionary_transitions(world, [], [
		_transition(World.ACTIVE_BATTLE_KEY, active, next)]))


## The saved checkpoint is only projected after content-backed preparation.
## A result label, empty projectile array or render callback is insufficient.
static func project_terminal(world: Dictionary) -> Dictionary:
	var prepared := prepare(world)
	if not prepared.get("ok", false): return prepared
	var state: Dictionary = prepared["state"]
	var drain := terminal_drain_diagnostic(state)
	if not drain.is_empty(): return _failed(drain)
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var result: String = state["terminal_result"]
	var units: Array = []
	var endpoints := {}
	var entries := {}
	var dead: Array = []
	for row: Dictionary in active["setup_snapshot"]["scenario"]["units"]:
		var opening: Dictionary = row["stats"]
		entries[row["unit_id"]] = {"hp": opening["hp"], "hp_max": opening["hp_max"], "qi": opening["qi"], "qi_max": opening["qi_max"]}
	for id: String in Protocol.ACTOR_IDS:
		var actor: Dictionary = state["actors"][id]
		var stats: Dictionary = actor["stats"]
		var cell := [int(actor["cell_x"]), int(actor["cell_y"])]
		var endpoint := {"actor_id": id, "character_id": Protocol.PARTICIPANT_MAP[id], "side": actor["side"],
			"cell": cell, "height": Geometry.standing_height(cell), "hp": stats["hp"], "hp_max": stats["hp_max"],
			"qi": stats["qi"], "qi_max": stats["qi_max"], "poise": stats["poise"], "poise_max": stats["poise_max"],
			"downed_tick": actor["downed_tick"], "is_escaped": actor["is_escaped"]}
		endpoints[id] = endpoint
		units.append({"id": id, "character_id": Protocol.PARTICIPANT_MAP[id], "side": actor["side"], "hp": stats["hp"],
			"hp_max": stats["hp_max"], "qi": stats["qi"], "qi_max": stats["qi_max"], "downed_tick": actor["downed_tick"], "is_escaped": actor["is_escaped"]})
		if Protocol.ENEMY_IDS.has(id) and stats["hp"] == 0: dead.append(id)
	var state_hash := StateHash.of(state)
	var returned := World.plan_mass_grave_companion_terminal_visit(world, {"schema_version": 1,
		"battle_id": active["battle_id"], "setup_hash": active["setup_hash"], "checkpoint_state_hash": state_hash,
		"combat_tick": state["combat_tick"], "result": result, "actor_endpoints": endpoints})
	if not returned.get("ok", false): return returned
	var hero: Dictionary = endpoints["player"]
	var evidence := {"schema_version": 1, "checkpoint_state_hash": state_hash, "geometry_id": Geometry.GEOMETRY_ID,
		"geometry_hash": Geometry.geometry_hash(), "player_actor_id": "player", "cell": hero["cell"].duplicate(),
		"height": hero["height"], "terminal_result": result, "projectiles_drained": true, "airborne_drained": true, "walks_settled": true}
	var outcome: Dictionary = {"schema_version": 1}
	for key: String in ["battle_id", "attempt_seq", "seed", "context_kind", "trigger_id", "encounter_id", "source_admission_id",
			"world_revision_hash", "setup_hash", "content_hash", "mapping_version", "ruleset_id", "ruleset_version", "scenario_id", "reward_snapshot"]:
		outcome[key] = active[key].duplicate(true) if active[key] is Dictionary else active[key]
	outcome.merge({"checkpoint_state_hash": state_hash, "combat_tick": state["combat_tick"], "combat_tick_limit": state["combat_tick_limit"],
		"result": result, "world_result": Protocol.RESULT_MAP[result], "actor_endpoints": endpoints, "entry_resources": entries,
		"downed_enemy_ids": dead, "consequence": {"schema_version": 1, "battle_id": active["battle_id"], "result": Protocol.RESULT_MAP[result],
			"units": units, "casualties": {"enemy": dead.duplicate()}}, "visit_before": returned["visit_before"], "visit_after": returned["visit_after"],
		"return_evidence": evidence, "assignment_id": active["setup_snapshot"]["companion_before"]["assignment_id"],
		"assignment_hash": active["setup_snapshot"]["assignment_hash"]})
	var diagnostic := Protocol.outcome_diagnostic(outcome)
	if not diagnostic.is_empty(): return _failed(diagnostic)
	return {"ok": true, "outcome": outcome, "outcome_hash": StateHash.of(outcome), "diagnostic": ""}


static func terminal_drain_diagnostic(state: Dictionary) -> String:
	if not Protocol.RESULT_MAP.has(state.get("terminal_result", "")): return "companion has no supported terminal"
	if not String(state.get("pending_terminal_result", "")).is_empty() or not state.get("projectiles", []).is_empty() \
			or Traversal.has_airborne(state): return "companion released flight/projectiles have not drained"
	if not state.get("move_reservations", []).is_empty(): return "companion terminal retains movement reservations"
	for id: String in Protocol.ACTOR_IDS:
		var actor: Dictionary = state.get("actors", {}).get(id, {})
		if actor.is_empty() or actor.get("is_moving", true) or actor.get("lightness_phase", "") != "idle":
			return "companion terminal retains an ordinary or lightness commitment"
		if actor.get("is_downed") != (int(actor["stats"]["hp"]) == 0):
			return "companion terminal has an invalid downing fact"
		var cell := [int(actor["cell_x"]), int(actor["cell_y"])]
		if not Geometry.is_passable(cell) or Grid.height_at(state["board"], cell) != Geometry.standing_height(cell):
			return "companion terminal has no actual grounded source cell"
	return ""


static func settle(world: Dictionary) -> Dictionary:
	var projected := project_terminal(world)
	if not projected.get("ok", false): return projected
	if world["battles_fought"] == World.INT64_MAX: return _failed("companion battle count cannot advance")
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var outcome: Dictionary = projected["outcome"]
	var resource_plan := World.ordinary_companion_outcome_plan(world, outcome["consequence"])
	if not resource_plan.get("ok", false): return resource_plan
	var ordinary: Array = resource_plan["deltas"]
	var consequences: Variant = Reducer.apply(world, ordinary)
	if not consequences is Dictionary: return _failed("companion ordinary reducer refused")
	var reward := Rewards.matches_snapshot(Source.TRIGGER_ID, active["reward_snapshot"])
	if not reward["ok"]: return reward
	var catalog := GearCatalog.load()
	if not catalog.get("ok", false) or not Inventory.validate_source(world[World.INVENTORY_KEY], catalog["item_defs"], catalog["affix_defs"]).get("ok", false):
		return _failed("companion settlement requires actual source-valid owned inventory")
	for id: String in active["reward_snapshot"]["item_definition_hashes"]:
		if not catalog["item_defs"].has(id) or GearBase.item_hash(catalog["item_defs"][id]) != active["reward_snapshot"]["item_definition_hashes"][id]:
			return _failed("companion reward recipe differs from ownership definitions")
	var before: Dictionary = world.get(World.RNG_CURSORS_KEY, {}).duplicate(true)
	var after := before.duplicate(true)
	var loot := {"from_table": active["reward_snapshot"]["table_id"], "items": []}
	if outcome["world_result"] == "win":
		var rng := RngService.new(World.run_seed(world))
		rng.restore_cursors(World.decode_rng_cursors(before))
		var rolled: Variant = LtLootSystem.roll(reward["table"], rng)
		if not rolled is Dictionary: return _failed("companion loot roll refused; working stream discarded")
		loot = rolled
		after = World.encode_rng_cursors(rng.snapshot_cursors())
	var grants: Array = []
	for id: String in loot["items"]: grants.append({"definition_id": id, "quantity": 1, "fixed_option_id": ""})
	var origin := {"kind": "rt_reward", "source_id": Source.TRIGGER_ID, "transaction_id": "rt.reward:" + String(active["battle_id"])}
	var grant := Ledger.plan_grant(world[World.INVENTORY_KEY], grants, origin, catalog["item_defs"], catalog["affix_defs"])
	if not grant.get("ok", false): return _failed("companion loot grant refused; working cursor/instance IDs discarded")
	var inventory: Dictionary = grant["inventory_after"]
	var assigned: Array = grant["receipt"]["assigned_instance_ids"].duplicate()
	var records := {}
	for id: String in assigned: records[id] = inventory["instances"][id].duplicate(true)
	var grant_proof := {"schema_version": 1, "pre_inventory_hash": grant["pre_inventory_hash"], "post_inventory_hash": StateHash.of(inventory),
		"next_instance_seq_before": world[World.INVENTORY_KEY]["next_instance_seq"], "next_instance_seq_after": inventory["next_instance_seq"],
		"assigned_instance_ids": assigned, "assigned_instances": records, "stack_deltas": grant["receipt"]["stack_deltas"].duplicate(true),
		"item_definition_hashes": active["reward_snapshot"]["item_definition_hashes"].duplicate(true), "origin": origin, "loot_report_hash": StateHash.of(loot)}
	var pins := {}
	for key: String in Protocol.SOURCE_PIN_KEYS:
		if key == "geometry_hash": pins[key] = Geometry.geometry_hash()
		elif key == "visit_hash": pins[key] = StateHash.of(outcome["visit_before"])
		elif key == "assignment_hash": pins[key] = outcome["assignment_hash"]
		else: pins[key] = active[key].duplicate(true) if active[key] is Dictionary else active[key]
	var payload := {"schema_version": 1, "outcome": outcome, "source_pins": pins,
		"player": {"hp_before": World.player_hp(world), "hp_after": outcome["actor_endpoints"]["player"]["hp"], "hp_max_before": World.player_hp_max(world),
			"hp_max_after": World.player_hp_max(consequences), "qi_before": world["player"][World.PLAYER_CURRENT_QI_KEY],
			"qi_after": outcome["actor_endpoints"]["player"]["qi"], "qi_max": outcome["actor_endpoints"]["player"]["qi_max"], "downed_tick": outcome["actor_endpoints"]["player"]["downed_tick"]},
		"companion_before": resource_plan["companions_before"]["lu_qing"].duplicate(true),
		"companion_after": resource_plan["companions_after"]["lu_qing"].duplicate(true),
		"record_before": world[World.RECORD_KEY].duplicate(true), "record_after": consequences[World.RECORD_KEY].duplicate(true),
		"battles_fought_before": world["battles_fought"], "battles_fought_after": world["battles_fought"] + 1,
		"loot_report": loot, "loot_cursor_before": String(before.get("loot", "")), "loot_cursor_after": String(after.get("loot", "")),
		"inventory_grant": grant_proof, "return_context": Source.return_context(outcome["visit_after"]),
		"visit_before": outcome["visit_before"], "visit_after": outcome["visit_after"], "return_evidence": outcome["return_evidence"]}
	var receipt := {"schema_version": Protocol.RECEIPT_SCHEMA_VERSION, "battle_id": active["battle_id"], "attempt_seq": active["attempt_seq"],
		"outcome_hash": projected["outcome_hash"], "settlement_policy_version": Protocol.POLICY_ID, "receipt_payload": payload}
	var deltas: Array = ordinary.duplicate()
	deltas.append(_delta("battles_fought", "add", 1))
	var transitions: Array[Dictionary] = [_transition(World.ACTIVE_BATTLE_KEY, active, {}),
		_transition(World.INVENTORY_KEY, world[World.INVENTORY_KEY], inventory),
		_transition(World.COMPANIONS_KEY, resource_plan["companions_before"], resource_plan["companions_after"]),
		# Actual escape removes local occupancy. Extract in this SAME reducer/CAS,
		# retaining exact grounded endpoints in the receipt rather than leaving a
		# crash gap between settlement and a second scene-extraction save.
		_transition(World.MASS_GRAVE_COMPANION_VISIT_KEY, outcome["visit_before"], {} if outcome["world_result"] == "escape" else outcome["visit_after"]),
		{"target_path": World.SETTLEMENT_RECEIPTS_KEY, "key": active["battle_id"], "expected": null, "value": receipt}]
	if before != after: transitions.append(_transition(World.RNG_CURSORS_KEY, world.get(World.RNG_CURSORS_KEY), after))
	var planned := _candidate(world, Reducer.apply_with_dictionary_transitions(world, deltas, transitions))
	if planned.get("ok", false):
		planned["receipt"] = receipt
		planned["outcome_hash"] = projected["outcome_hash"]
	return planned


## Every host retry calls this before source/catalog loading or random work.
static func lookup_receipt(world: Dictionary, battle_id: String, attempt_seq: int, outcome_hash: String) -> Dictionary:
	if not World.is_valid(world) or not Protocol.battle_id_valid(battle_id, attempt_seq) or outcome_hash.length() != 64:
		return _failed("companion receipt lookup identity/world is invalid")
	if not world[World.SETTLEMENT_RECEIPTS_KEY].has(battle_id): return {"ok": true, "found": false, "diagnostic": ""}
	var receipt: Dictionary = world[World.SETTLEMENT_RECEIPTS_KEY][battle_id]
	var d := Protocol.receipt_diagnostic(receipt, battle_id, world[World.NEXT_ATTEMPT_SEQ_KEY])
	if not d.is_empty() or receipt["attempt_seq"] != attempt_seq or receipt["outcome_hash"] != outcome_hash:
		return _failed("companion receipt retry conflicts: " + d)
	return {"ok": true, "found": true, "already_settled": true, "receipt": receipt.duplicate(true), "diagnostic": ""}


static func _pins(state: Dictionary, active: Dictionary) -> bool:
	for pair: Array in [["battle_id", "battle_id"], ["world_seed", "seed"], ["content_hash", "content_hash"],
			["ruleset_id", "ruleset_id"], ["ruleset_version", "ruleset_version"], ["scenario_id", "scenario_id"]]:
		if state.get(pair[0]) != active.get(pair[1]): return false
	if not state.get("actors") is Dictionary or state["actors"].size() != 5 \
			or not state["actors"].has_all(Protocol.ACTOR_IDS) or state.get("objective") != "defeat_or_escape": return false
	for unit: Dictionary in active["setup_snapshot"]["scenario"]["units"]:
		var actor: Dictionary = state["actors"][unit["unit_id"]]
		if actor.get("unit_id") != unit["unit_id"] or actor.get("side") != unit["side"]: return false
		for cap: String in ["hp_max", "qi_max", "poise_max"]:
			if actor["stats"][cap] != unit["stats"][cap]: return false
	return true


static func _delta(path: String, op: String, value: int) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value,
		"source_system": "lu_qing_companion_transaction", "reason": "ordinary_scene_encounter"})


static func _transition(key: String, expected: Variant, value: Dictionary) -> Dictionary:
	return {"target_path": "", "key": key, "expected": expected, "value": value}


static func _candidate(world: Dictionary, value: Variant) -> Dictionary:
	if not value is Dictionary or not World.is_valid(value): return _failed("companion complete reducer candidate is invalid")
	return {"ok": true, "already_committed": false, "pre_state_hash": StateHash.of(world), "candidate_state": value, "diagnostic": ""}


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "candidate_state": {}, "diagnostic": diagnostic}
