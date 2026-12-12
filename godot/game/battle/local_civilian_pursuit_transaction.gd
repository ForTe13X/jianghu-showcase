class_name JianghuLocalCivilianPursuitTransaction
extends RefCounted
## Source/replay/law planners. Main alone saves and adopts the whole candidate.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol_v4.gd")
const Source = preload("res://game/battle/local_civilian_source_v4.gd")
const Law = preload("res://labs/crime_law_lab/law_sim.gd")


const Shared = preload("res://game/battle/local_civilian_transaction_support.gd")


static func begin(world: Dictionary, geometry: Dictionary, binding: Dictionary, return_context: Dictionary) -> Dictionary:
	return Shared.begin(4, world, geometry, binding, return_context)


static func prepare(world: Dictionary, geometry: Dictionary) -> Dictionary:
	return Shared.prepare(4, world, geometry)


static func checkpoint(world: Dictionary, geometry: Dictionary, payload: String, segment: Variant) -> Dictionary:
	return Shared.checkpoint(4, world, geometry, payload, segment)


static func settle(world: Dictionary, geometry: Dictionary, withdrawal := false) -> Dictionary:
	var prepared := prepare(world, geometry)
	if not prepared.get("ok", false): return prepared
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var state: Dictionary = prepared["state"]
	var result: String = state["terminal_result"]
	if withdrawal: return _failed("a pursuit cannot be withdrawn; save the pending encounter instead")
	if result.is_empty() or not state["projectiles"].is_empty(): return _failed("pursuit terminal must be saved and drained")
	var hero: Dictionary = state["actors"]["player"]
	var officer: Dictionary = state["actors"]["officer"]
	var player: Dictionary = world["player"]
	var terminal_hp: int = hero["stats"]["hp"]
	var captured: bool = terminal_hp == 0 and int(hero["downed_tick"]) >= 0 and int(officer["stats"]["hp"]) > 0 and int(officer["downed_tick"]) == -1
	var hp: int = 1 if captured and terminal_hp == 0 else terminal_hp
	var qi: int = hero["stats"]["qi"]
	var hp_cap: int = player[World.PLAYER_HP_MAX_KEY]
	if hero["stats"]["hp_max"] != hp_cap or hero["stats"]["qi_max"] != player["stats"]["inner"]: return _failed("response terminal caps differ from actual source")
	if int(hero["downed_tick"]) >= 0: hp_cap -= World.collapse_bruise(maxi(int(player["stats"]["hp"]) - terminal_hp, 0), hp_cap)
	if hp < 0 or hp > hp_cap or qi < 0 or qi > int(hero["stats"]["qi_max"]): return _failed("response terminal resources exceed actual caps")
	var count := 1
	if count == 1 and world["battles_fought"] == World.INT64_MAX: return _failed("response battle count cannot advance")
	var returned := Shared.terminal_return(active, hero, result)
	if not returned.get("ok", false): return returned
	var disposition := "captured" if captured else ("officer_incapacitated" if int(officer["stats"]["hp"]) == 0 else "escaped")
	var dto := _terminal_dto(active, state, returned["return_context"], disposition)
	var town_plan := World.plan_civil_pursuit_terminal(world, geometry, dto)
	if not town_plan.get("ok", false): return town_plan
	var law_deltas: Array = []
	if captured:
		var consequence: Variant = Law.resolve_pursuit(world, "lose", world["player_tile"])
		if not consequence is Array: return _failed("captured response law consequence refused")
		law_deltas = consequence
	var law_world: Variant = Reducer.apply(world, law_deltas)
	if not law_world is Dictionary: return _failed("captured response reducer refused")
	var pins := {}
	for key: String in Protocol.SOURCE_PIN_KEYS: pins[key] = active[key]
	var residents := {}
	for role: String in active["participant_map"]:
		if role == "player": continue
		var actor: Dictionary = state["actors"][role]
		residents[role] = {"id": role, "character_id": active["participant_map"][role], "hp": actor["stats"]["hp"],
			"hp_max": actor["stats"]["hp_max"], "qi": actor["stats"]["qi"], "qi_max": actor["stats"]["qi_max"], "downed_tick": actor["downed_tick"]}
	var payload := {"schema_version": 1, "context_kind": Protocol.CONTEXT_KIND,
		"source_admission_id": Source.SOURCE_ADMISSION_ID, "participant_map": active["participant_map"].duplicate(true),
		"result": result, "combat_tick": state["combat_tick"], "combat_tick_limit": state["combat_tick_limit"],
		"checkpoint_state_hash": StateHash.of(state), "source_pins": pins,
		"player": {"hp_before": player["stats"]["hp"], "hp_after": hp, "hp_max_before": player[World.PLAYER_HP_MAX_KEY],
			"hp_max_after": hp_cap, "qi_before": player[World.PLAYER_CURRENT_QI_KEY], "qi_after": qi,
			"qi_max": hero["stats"]["qi_max"], "downed_tick": hero["downed_tick"], "terminal_hp": terminal_hp},
		"residents": residents,
		"first_assault_commit": active["first_assault_commit"].duplicate(true),
		"additional_assault_commits": active["additional_assault_commits"].duplicate(true),
		"battles_fought_before": world["battles_fought"], "battles_fought_after": world["battles_fought"] + count,
		"record_before": world[World.RECORD_KEY].duplicate(true), "record_after": world[World.RECORD_KEY].duplicate(true),
		"npc_persistence": Protocol.NPC_PERSISTENCE, "return_context": returned["return_context"],
		"scene_binding": active["setup_snapshot"]["scene_binding"].duplicate(true), "return_evidence": returned["return_evidence"],
		"response_settlement": dto, "law_resolution": {"captured": captured,
			"wanted_before_hash": StateHash.of(world["wanted"]), "wanted_after_hash": StateHash.of(law_world["wanted"]),
			"law_heat_before": world["world"]["tiles"][world["player_tile"]]["law_heat"],
			"law_heat_after": law_world["world"]["tiles"][world["player_tile"]]["law_heat"]}}
	var receipt := {"schema_version": 8, "battle_id": active["battle_id"], "attempt_seq": active["attempt_seq"],
		"outcome_hash": StateHash.of(payload), "settlement_policy_version": Protocol.POLICY_ID, "receipt_payload": payload}
	var deltas := [_delta("player.stats.hp", "set", hp), _delta("player.hp_max", "set", hp_cap),
		_delta("player.current_qi", "set", qi), _delta("battles_fought", "add", count)]
	deltas.append_array(law_deltas)
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(world, deltas, [
		_transition(World.ACTIVE_BATTLE_KEY, active, {}), _transition(World.QINGHE_TOWN_KEY, town_plan["town_before"], town_plan["town_after"]),
		{"target_path": World.SETTLEMENT_RECEIPTS_KEY, "key": active["battle_id"], "expected": null, "value": receipt}])
	var planned := _candidate(world, candidate)
	if planned.get("ok", false):
		planned["receipt"] = receipt
		planned["outcome_hash"] = receipt["outcome_hash"]
	return planned


static func lookup_receipt(world: Dictionary, battle_id: String, seq: int, outcome_hash: String) -> Dictionary:
	if not World.is_valid(world): return _failed("response receipt world is invalid")
	if not world[World.SETTLEMENT_RECEIPTS_KEY].has(battle_id): return {"ok": true, "found": false}
	var receipt: Dictionary = world[World.SETTLEMENT_RECEIPTS_KEY][battle_id]
	var diagnostic := Protocol.receipt_diagnostic(receipt, battle_id, world[World.NEXT_ATTEMPT_SEQ_KEY])
	if not diagnostic.is_empty() or receipt["attempt_seq"] != seq or receipt["outcome_hash"] != outcome_hash:
		return _failed("response receipt retry identity conflicts: " + diagnostic)
	return {"ok": true, "found": true, "receipt": receipt.duplicate(true)}


static func _terminal_dto(active: Dictionary, state: Dictionary, bookmark: Dictionary, disposition: String) -> Dictionary:
	var memory: Dictionary = state["civil_participation"]
	var origin: Array = active["setup_snapshot"]["geometry_projection"]["origin"]
	var binding: Dictionary = active["setup_snapshot"]["scene_binding"]
	var poses := {}
	for role: String in active["participant_map"]:
		if role == "player": continue
		var actor: Dictionary = state["actors"][role]
		poses[role] = {"site_id": binding["site_id"], "floor_id": binding["floor_id"],
			"cell": [int(origin[0]) + int(actor["cell_x"]), int(origin[1]) + int(actor["cell_y"])]}
	var cell: Array = memory["last_known_player_cell"]
	var last_known := {}
	if not cell.is_empty():
		last_known = {"site_id": binding["site_id"], "floor_id": binding["floor_id"],
			"cell": [int(origin[0]) + int(cell[0]), int(origin[1]) + int(cell[1])]}
	var contact: Dictionary = active["setup_snapshot"]["pursuit_contact"]
	return {"schema_version": 1, "battle_id": active["battle_id"], "setup_hash": active["setup_hash"],
		"origin_job_id": contact["job_id"], "origin_job_hash": contact["job_hash"],
		"actor_map": active["participant_map"].duplicate(true), "actor_poses": poses,
		"player_pose": bookmark.duplicate(true), "disposition": disposition,
		"last_known_player": last_known, "last_sighting_tick": memory["last_sighting_tick"]}


static func _delta(path: String, op: String, value: int) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value,
		"source_system": "local_civilian_battle_transaction", "reason": "local_civilian_act_commit"})


static func _transition(key: String, expected: Variant, value: Dictionary) -> Dictionary:
	return {"target_path": "", "key": key, "expected": expected, "value": value}


static func _candidate(world: Dictionary, candidate: Variant) -> Dictionary:
	if not candidate is Dictionary or not World.is_valid(candidate): return _failed("civilian complete reducer candidate is invalid")
	return {"ok": true, "already_committed": false, "pre_state_hash": StateHash.of(world),
		"candidate_state": candidate, "diagnostic": ""}


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "diagnostic": diagnostic}


## Public pure terminal export; caller independently authorizes replay/source.
static func terminal_export(active: Dictionary, state: Dictionary, bookmark: Dictionary, disposition: String) -> Dictionary:
	return _terminal_dto(active, state, bookmark, disposition)
