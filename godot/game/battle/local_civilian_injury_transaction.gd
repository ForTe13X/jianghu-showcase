class_name JianghuLocalCivilianInjuryTransaction
extends RefCounted
## Opt-in seven-resident injury transaction. Replay authenticates all terminal
## facts; Main alone CAS-commits this complete World/Town/resource image.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol_v6.gd")
const Source = preload("res://game/battle/local_civilian_source_v6.gd")
const Shared = preload("res://game/battle/local_civilian_transaction_support.gd")
const Response = preload("res://game/battle/local_civilian_response_transaction.gd")
const Pursuit = preload("res://game/battle/local_civilian_pursuit_transaction.gd")
const Law = preload("res://labs/crime_law_lab/law_sim.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")


static func begin(world: Dictionary, geometry: Dictionary, binding: Dictionary,
		bookmark: Dictionary, mode: String = "local") -> Dictionary:
	return Shared.begin(6, world, geometry, binding, bookmark, mode)


static func begin_response(world: Dictionary, geometry: Dictionary, binding: Dictionary, bookmark: Dictionary) -> Dictionary:
	return begin(world, geometry, binding, bookmark, "response")


static func begin_pursuit(world: Dictionary, geometry: Dictionary, contact: Dictionary, bookmark: Dictionary) -> Dictionary:
	return begin(world, geometry, contact, bookmark, "pursuit")


static func prepare(world: Dictionary, geometry: Dictionary) -> Dictionary:
	return Shared.prepare(6, world, geometry)


static func checkpoint(world: Dictionary, geometry: Dictionary, payload: String, segment: Variant) -> Dictionary:
	return Shared.checkpoint(6, world, geometry, payload, segment)


static func terminal_drain_diagnostic(state: Dictionary) -> String:
	if String(state.get("terminal_result", "")).is_empty(): return "persistent civilian battle has no terminal"
	if not String(state.get("pending_terminal_result", "")).is_empty() or not state.get("projectiles", []).is_empty() \
			or not state.get("move_reservations", []).is_empty(): return "persistent terminal retains released commitments"
	for actor: Dictionary in state.get("actors", {}).values():
		if actor.get("is_moving", true) or actor.get("lightness_phase", "idle") != "idle": return "persistent terminal retains actual movement"
		if actor.get("is_escaped", false): continue
		if not Grid.is_walkable(state["board"], [actor["cell_x"], actor["cell_y"]]): return "persistent terminal body has no source ground"
	return ""


static func settle(world: Dictionary, geometry: Dictionary, withdrawal := false) -> Dictionary:
	var prepared := prepare(world, geometry)
	if not prepared.get("ok", false): return prepared
	var active: Dictionary = world[World.ACTIVE_BATTLE_KEY]
	var state: Dictionary = prepared["state"]
	var mode: String = active["setup_snapshot"]["civilian_mode"]
	var result: String = state["terminal_result"]
	if withdrawal:
		if mode == "pursuit" or not result.is_empty() or not active["first_assault_commit"].is_empty(): return _failed("persistent withdrawal follows a committed conflict")
		result = "withdrawal"
	else:
		var drain: String = terminal_drain_diagnostic(state)
		if not drain.is_empty(): return _failed(drain)
	var hero: Dictionary = state["actors"]["player"]
	var player: Dictionary = world["player"]
	var terminal_hp: int = hero["stats"]["hp"]
	var captured := false
	if mode == "response": captured = int(state["civil_response"]["officer_capture_tick"]) >= 0
	elif mode == "pursuit":
		var officer: Dictionary = state["actors"]["officer"]
		captured = terminal_hp == 0 and int(hero["downed_tick"]) >= 0 and int(officer["stats"]["hp"]) > 0 and int(officer["downed_tick"]) == -1
	var hp: int = 1 if captured and terminal_hp == 0 else terminal_hp
	var qi: int = hero["stats"]["qi"]
	var hp_cap: int = player[World.PLAYER_HP_MAX_KEY]
	if hero["stats"]["hp_max"] != hp_cap or hero["stats"]["qi_max"] != player["stats"]["inner"]: return _failed("persistent terminal caps differ from actual player")
	if int(hero["downed_tick"]) >= 0: hp_cap -= World.collapse_bruise(maxi(int(player["stats"]["hp"]) - terminal_hp, 0), hp_cap)
	if hp < 0 or hp > hp_cap or qi < 0 or qi > int(hero["stats"]["qi_max"]): return _failed("persistent terminal resources exceed caps")
	var count := 1 if mode == "pursuit" or not active["first_assault_commit"].is_empty() else 0
	if count == 1 and world["battles_fought"] == World.INT64_MAX: return _failed("persistent battle count cannot advance")
	var returned := Shared.terminal_return(active, hero, result)
	if not returned.get("ok", false): return returned
	var dto: Dictionary
	var town_plan: Dictionary
	if mode == "response":
		dto = Response.terminal_export(active, state, returned["return_context"], result)
		town_plan = World.plan_civil_response_terminal(world, geometry, dto)
	elif mode == "pursuit":
		var disposition := "captured" if captured else ("officer_incapacitated" if int(state["actors"]["officer"]["stats"]["hp"]) == 0 else "escaped")
		dto = Pursuit.terminal_export(active, state, returned["return_context"], disposition)
		town_plan = World.plan_civil_pursuit_terminal(world, geometry, dto)
	else:
		dto = local_terminal_export(active, state, returned["return_context"])
		town_plan = World.plan_civilian_local_terminal(world, geometry, dto)
	if not town_plan.get("ok", false): return town_plan
	var residents := {}
	var lu_actor := ""
	for role: String in active["participant_map"]:
		if role == "player": continue
		var actor: Dictionary = state["actors"][role]
		residents[role] = {"id": role, "character_id": active["participant_map"][role], "hp": actor["stats"]["hp"],
			"hp_max": actor["stats"]["hp_max"], "qi": actor["stats"]["qi"], "qi_max": actor["stats"]["qi_max"], "downed_tick": actor["downed_tick"]}
		if active["participant_map"][role] == Source.OFFICER_ID: lu_actor = role
	var child_after: Dictionary = world["companions"].duplicate(true)
	var resource_transition_kind := "none"
	var town_after: Dictionary = town_plan["town_after"].duplicate(true)
	if not lu_actor.is_empty():
		var lu: Dictionary = residents[lu_actor]
		var resource_dto := {"schema_version": 1, "battle_id": active["battle_id"], "setup_hash": active["setup_hash"],
			"checkpoint_state_hash": StateHash.of(state), "lu_actor_id": lu_actor,
			"hp": lu["hp"], "hp_max": lu["hp_max"], "qi": lu["qi"], "qi_max": lu["qi_max"], "downed_tick": lu["downed_tick"]}
		var resources: Dictionary = World.plan_lu_qing_local_terminal_resources(world, geometry, resource_dto, town_after)
		if not resources.get("ok", false): return resources
		child_after = resources["companions_after"].duplicate(true)
		resource_transition_kind = resources["resource_transition_kind"]
		town_after = resources["town_after"].duplicate(true)
	# Physical mode-specific rebase and the existing sole Lu owner have already
	# returned candidates. The seven-resident plan installs recovery on that
	# same physical image; it does not publish an intermediate World.
	var local_export: Dictionary = local_terminal_export(active, state, returned["return_context"])
	var injury_dto := {"schema_version": 1, "battle_id": active["battle_id"], "setup_hash": active["setup_hash"],
		"checkpoint_state_hash": StateHash.of(state), "residents": residents.duplicate(true)}
	var injury_plan: Dictionary = World.plan_civilian_injury_terminal_resources(world, geometry,
		injury_dto, town_after, local_export)
	if not injury_plan.get("ok", false): return injury_plan
	town_after = injury_plan["town_after"].duplicate(true)
	var law_deltas: Array = []
	if captured:
		var consequence: Variant = Law.resolve_pursuit(world, "lose", world["player_tile"])
		if not consequence is Array: return _failed("persistent capture law consequence refused")
		law_deltas = consequence
	var law_world: Variant = Reducer.apply(world, law_deltas)
	if not law_world is Dictionary: return _failed("persistent capture law reducer refused")
	var pins := {}
	for key: String in Protocol.SOURCE_PIN_KEYS: pins[key] = active[key]
	var payload := {"schema_version": 1, "context_kind": Protocol.CONTEXT_KIND,
		"source_admission_id": Source.SOURCE_ADMISSION_ID, "participant_map": active["participant_map"].duplicate(true),
		"civilian_mode": mode, "lu_resource_transition": resource_transition_kind, "companions_before": world["companions"].duplicate(true), "companions_after": child_after.duplicate(true),
		"resident_resources_before": injury_plan["resident_resources_before"].duplicate(true),
		"resident_resources_after": injury_plan["resident_resources_after"].duplicate(true),
		"recoveries_before": injury_plan["recoveries_before"].duplicate(true),
		"recoveries_after": injury_plan["recoveries_after"].duplicate(true),
		"resident_resource_transition": injury_plan["resource_transition_kind"],
		"result": result, "combat_tick": state["combat_tick"], "combat_tick_limit": state["combat_tick_limit"],
		"checkpoint_state_hash": StateHash.of(state), "source_pins": pins,
		"player": {"hp_before": player["stats"]["hp"], "hp_after": hp, "hp_max_before": player[World.PLAYER_HP_MAX_KEY],
			"hp_max_after": hp_cap, "qi_before": player[World.PLAYER_CURRENT_QI_KEY], "qi_after": qi,
			"qi_max": hero["stats"]["qi_max"], "downed_tick": hero["downed_tick"], "terminal_hp": terminal_hp},
		"residents": residents, "first_assault_commit": active["first_assault_commit"].duplicate(true),
		"additional_assault_commits": active["additional_assault_commits"].duplicate(true),
		"battles_fought_before": world["battles_fought"], "battles_fought_after": world["battles_fought"] + count,
		"record_before": world[World.RECORD_KEY].duplicate(true), "record_after": world[World.RECORD_KEY].duplicate(true),
		"npc_persistence": Protocol.NPC_PERSISTENCE, "return_context": returned["return_context"],
		"scene_binding": active["setup_snapshot"]["scene_binding"].duplicate(true), "return_evidence": returned["return_evidence"],
		"response_settlement": dto, "law_resolution": {"captured": captured,
			"wanted_before_hash": StateHash.of(world["wanted"]), "wanted_after_hash": StateHash.of(law_world["wanted"]),
			"law_heat_before": world["world"]["tiles"][world["player_tile"]]["law_heat"],
			"law_heat_after": law_world["world"]["tiles"][world["player_tile"]]["law_heat"]}}
	var receipt := {"schema_version": Protocol.RECEIPT_SCHEMA_VERSION, "battle_id": active["battle_id"], "attempt_seq": active["attempt_seq"],
		"outcome_hash": StateHash.of(payload), "settlement_policy_version": Protocol.POLICY_ID, "receipt_payload": payload}
	var diagnostic: String = Protocol.receipt_diagnostic(receipt, active["battle_id"], world[World.NEXT_ATTEMPT_SEQ_KEY])
	if not diagnostic.is_empty(): return _failed(diagnostic)
	var deltas := [_delta("player.stats.hp", "set", hp), _delta("player.hp_max", "set", hp_cap),
		_delta("player.current_qi", "set", qi), _delta("battles_fought", "add", count)]
	deltas.append_array(law_deltas)
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(world, deltas, [
		_transition(World.ACTIVE_BATTLE_KEY, active, {}), _transition(World.QINGHE_TOWN_KEY, world[World.QINGHE_TOWN_KEY], town_after),
		_transition("companions", world["companions"], child_after),
		_transition(World.RESIDENT_RESOURCES_KEY, world[World.RESIDENT_RESOURCES_KEY], injury_plan["resident_resources_after"]),
		{"target_path": World.SETTLEMENT_RECEIPTS_KEY, "key": active["battle_id"], "expected": null, "value": receipt}])
	if not candidate is Dictionary or not World.is_valid(candidate): return _failed("persistent complete reducer image is invalid")
	return {"ok": true, "already_committed": false, "pre_state_hash": StateHash.of(world), "candidate_state": candidate,
		"receipt": receipt, "outcome_hash": receipt["outcome_hash"], "diagnostic": ""}


static func local_terminal_export(active: Dictionary, state: Dictionary, bookmark: Dictionary) -> Dictionary:
	var poses := {}
	var origin: Array = active["setup_snapshot"]["geometry_projection"]["origin"]
	var binding: Dictionary = active["setup_snapshot"]["scene_binding"]
	for role: String in active["participant_map"]:
		if role == "player": continue
		var actor: Dictionary = state["actors"][role]
		poses[role] = {"site_id": binding["site_id"], "floor_id": binding["floor_id"],
			"cell": [int(origin[0]) + int(actor["cell_x"]), int(origin[1]) + int(actor["cell_y"])]}
	return {"schema_version": 1, "battle_id": active["battle_id"], "setup_hash": active["setup_hash"],
		"actor_map": active["participant_map"].duplicate(true), "actor_poses": poses, "player_pose": bookmark.duplicate(true)}


static func lookup_receipt(world: Dictionary, battle_id: String, sequence: int, outcome_hash: String) -> Dictionary:
	if not World.is_valid(world): return _failed("persistent receipt world is invalid")
	var receipt: Dictionary = world[World.SETTLEMENT_RECEIPTS_KEY].get(battle_id, {})
	if receipt.is_empty(): return {"ok": true, "found": false}
	var diagnostic: String = Protocol.receipt_diagnostic(receipt, battle_id, world[World.NEXT_ATTEMPT_SEQ_KEY])
	if not diagnostic.is_empty() or receipt["attempt_seq"] != sequence or receipt["outcome_hash"] != outcome_hash:
		return _failed("persistent receipt retry conflicts: " + diagnostic)
	return {"ok": true, "found": true, "receipt": receipt.duplicate(true)}


static func _transition(key: String, expected: Variant, value: Dictionary) -> Dictionary:
	return {"target_path": "", "key": key, "expected": expected, "value": value}


static func _delta(path: String, op: String, value: int) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value,
		"source_system": "local_civilian_battle_transaction", "reason": "local_civilian_act_commit"})


static func _failed(message: String) -> Dictionary:
	return {"ok": false, "diagnostic": message}
