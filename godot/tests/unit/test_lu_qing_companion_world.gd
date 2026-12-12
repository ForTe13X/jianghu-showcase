extends GutTest
## Detached public World/source contract cases. Arranged resource/tile rows below
## are explicitly unit inputs, never claimed invitation/travel/native/terminal proof.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Child = preload("res://labs/skeleton_lab/companions/lu_qing_companion_state.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const Protocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const Tx = preload("res://game/battle/lu_qing_companion_transaction.gd")
const LocalTx = preload("res://game/battle/local_civilian_persistent_transaction.gd")
const PENDING := "res://data/saves/fixtures/save_v16_local_civilian_active6.json"
const PENDING_SHA := "70a4702314238f35049e8c531ab122df1aac943fc5f09366e7b112dab9db509f"


func _rng(state: Dictionary) -> RngService:
	var rng := RngService.new(World.run_seed(state))
	rng.restore_cursors(World.decode_rng_cursors(state[World.RNG_CURSORS_KEY]))
	return rng


func _pose(address: Dictionary) -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": World.WORLD_START_TILE,
		"site_id": address["site_id"], "floor_id": address["floor_id"],
		"player_position_milli": [address["cell"][0] * 16000 + 8000, address["cell"][1] * 16000 + 8000],
		"transition": "none", "facing_row": 0}


func _address(state: Dictionary) -> Dictionary:
	for row: Dictionary in state["qinghe_town"]["life"]["residents"]:
		if row["id"] == Child.CHARACTER_ID:
			return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}
	return {}


func _town5() -> Dictionary:
	var state: Dictionary = World.new_hex_game(91)
	var address: Dictionary = _address(state)
	var source: Catalog.SourceContext = Life.compile_source(Layout.life_geometry())
	var adjacent: Dictionary = {}
	for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
		var candidate: Dictionary = address.duplicate(true)
		candidate["cell"] = [address["cell"][0] + direction[0], address["cell"][1] + direction[1]]
		if source.address_valid(candidate):
			adjacent = candidate
			break
	assert_false(adjacent.is_empty())
	var enabled: Dictionary = World.plan_enable_civil_response(state, Layout.life_geometry(), _pose(adjacent))
	assert_true(enabled.get("ok", false), str(enabled.get("diagnostic")))
	if not enabled.get("ok", false): return {}
	var pursuit: Dictionary = World.plan_enable_civil_pursuit(enabled["candidate_state"], Layout.life_geometry())
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic")))
	return pursuit.get("candidate_state", {})


func _enabled() -> Dictionary:
	var plan: Dictionary = World.plan_enable_lu_qing_companion(_town5(), Layout.life_geometry())
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


func _departed() -> Dictionary:
	var state: Dictionary = _enabled()
	var plan: Dictionary = World.plan_start_lu_qing_assignment(state, Layout.life_geometry(), _address(state))
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


func _arrange_lu(state: Dictionary, hp: int, phase: String) -> Dictionary:
	var child: Dictionary = state[World.COMPANIONS_KEY].duplicate(true)
	child["lu_qing"]["hp"] = hp
	child["lu_qing"]["phase"] = phase
	var next: Variant = Reducer.apply_with_dictionary_transitions(state, [], [{"target_path": "", "key": World.COMPANIONS_KEY,
		"expected": state[World.COMPANIONS_KEY], "value": child}])
	assert_true(next is Dictionary and World.is_valid(next), "declared unit resource input must satisfy the owning union")
	return next if next is Dictionary else {}


func _group_entry(hero_hp: int = 120) -> Dictionary:
	var state: Dictionary = _departed()
	state = Reducer.apply(state, [WorldDelta.from_dict({"target_path": "player_tile", "op": "set", "value": Geometry.TILE_ID,
		"source_system": "test", "reason": "unit_group_tile"}), WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set",
		"value": hero_hp, "source_system": "test", "reason": "unit_entry_resource"})])
	var entered: Dictionary = World.plan_enter_mass_grave_companion(state, Geometry.definition())
	assert_true(entered.get("ok", false), str(entered.get("diagnostic")))
	if not entered.get("ok", false): return {}
	state = entered["candidate_state"]
	for direction: Array in [[0, -1], [0, -1], [0, -1]]:
		var plan: Dictionary = World.plan_step_mass_grave_companion(state, direction,
			World.mass_grave_companion_visit(state)["cell"], Geometry.definition())
		assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
		if not plan.get("ok", false): return {}
		state = plan["candidate_state"]
	var started: Dictionary = Tx.begin(state, "saber")
	assert_true(started.get("ok", false), str(started.get("diagnostic")))
	return started.get("candidate_state", {})


func _dto(state: Dictionary, result: String) -> Dictionary:
	var rows: Dictionary = {}
	for unit: Dictionary in state[World.ACTIVE_BATTLE_KEY]["setup_snapshot"]["scenario"]["units"]:
		rows[unit["unit_id"]] = unit
	var units: Array = []
	for id: String in Protocol.ACTOR_IDS:
		var stats: Dictionary = rows[id]["stats"]
		units.append({"id": id, "character_id": Protocol.PARTICIPANT_MAP[id], "side": Protocol.side_for(id),
			"hp": stats["hp"], "hp_max": stats["hp_max"], "qi": stats["qi"], "qi_max": stats["qi_max"],
			"downed_tick": -1, "is_escaped": false})
	return {"schema_version": 1, "battle_id": state[World.ACTIVE_BATTLE_KEY]["battle_id"],
		"result": result, "units": units, "casualties": {"enemy": []}}


func test_save20_identity_preserves_real_old_pending_and_rejects_all_future_claims() -> void:
	assert_eq(FileAccess.get_sha256(PENDING), PENDING_SHA)
	var envelope: Dictionary = SaveManager.read_envelope(PENDING)
	var before: Dictionary = envelope["state"].duplicate(true)
	var migrated: Variant = SaveManager.migrate(before, 20, 21, World.save_state_migrations())
	assert_eq(migrated, before)
	assert_eq(StateHash.of(migrated), StateHash.of(before))
	assert_false(migrated.has(World.COMPANIONS_KEY))
	assert_false(migrated.has(World.MASS_GRAVE_COMPANION_VISIT_KEY))
	var step: Callable = World.save_state_migrations()[20]
	for key: String in [World.COMPANIONS_KEY, World.MASS_GRAVE_COMPANION_VISIT_KEY]:
		var future: Dictionary = before.duplicate(true)
		future[key] = {}
		assert_null(step.call(future), "old writers cannot claim even empty " + key)
	for version: int in [11, 12]:
		var future: Dictionary = before.duplicate(true)
		future[World.ACTIVE_BATTLE_KEY]["schema_version"] = version
		assert_null(step.call(future))
	assert_eq(FileAccess.get_sha256(PENDING), PENDING_SHA)
	assert_eq(SaveManager.migrate({"opaque": {"x": 8}}, 20, 21, SaveManager._migrations()), {"opaque": {"x": 8}})


func test_explicit_adoption_keeps_old_factories_and_resources_detached() -> void:
	var state: Dictionary = _town5()
	var before: Dictionary = state.duplicate(true)
	var plan: Dictionary = World.plan_enable_lu_qing_companion(state, Layout.life_geometry())
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	if not plan.get("ok", false): return
	var next: Dictionary = plan["candidate_state"]
	assert_eq(state, before)
	assert_false(World.new_game().has(World.COMPANIONS_KEY))
	assert_false(World.new_hex_game().has(World.COMPANIONS_KEY))
	assert_eq(next["qinghe_town"]["schema_version"], 6)
	assert_eq(next["qinghe_town"]["life"]["schema_version"], 4)
	assert_eq(next[World.COMPANIONS_KEY]["lu_qing"]["hp"], 96)
	assert_eq(next[World.COMPANIONS_KEY]["lu_qing"]["qi"], 0)
	assert_eq(next[World.RNG_CURSORS_KEY], before[World.RNG_CURSORS_KEY])
	assert_eq(World.plan_enable_lu_qing_companion(next, Layout.life_geometry())["candidate_state"], next)
	var facts: Dictionary = World.lu_qing_companion_facts(next)
	facts["hp"] = 0
	assert_eq(next[World.COMPANIONS_KEY]["lu_qing"]["hp"], 96)
	assert_true(World.lu_qing_companion_facts(state, Layout.life_geometry())["eligible"])


func test_invitation_rechecks_source_address_clean_status_and_cross_child_assignment() -> void:
	var state: Dictionary = _enabled()
	var wrong: Dictionary = _address(state)
	wrong["cell"][0] += 1
	assert_false(World.plan_start_lu_qing_assignment(state, Layout.life_geometry(), wrong).get("ok", false))
	var wanted: Dictionary = state.duplicate(true)
	wanted["wanted"]["wanted_points"] = 30
	wanted["wanted"]["wanted_tier"] = "suspect"
	assert_true(World.is_valid(wanted))
	assert_false(World.plan_start_lu_qing_assignment(wanted, Layout.life_geometry(), _address(wanted)).get("ok", false))
	var departed: Dictionary = _departed()
	assert_false(World.plan_start_lu_qing_assignment(departed, Layout.life_geometry(), _address(departed)).get("ok", false))
	assert_eq(departed[World.COMPANIONS_KEY]["next_assignment_seq"], 2)
	assert_eq(departed[World.COMPANIONS_KEY]["lu_qing"]["assignment_id"], Child.assignment_id(1))
	var mismatched: Dictionary = departed.duplicate(true)
	mismatched["qinghe_town"]["life"]["assignments"][Child.CHARACTER_ID]["assignment_id"] = Child.assignment_id(2)
	assert_false(World.is_valid(mismatched))


func test_away_minutes_freeze_lu_needs_and_actual_return_preserves_full_resources() -> void:
	var state: Dictionary = _departed()
	var before: Dictionary = {}
	for row: Dictionary in state["qinghe_town"]["life"]["residents"]:
		if row["id"] == Child.CHARACTER_ID: before = row.duplicate(true)
	var timed: Dictionary = World.plan_advance_civil_time(state, 3, Layout.life_geometry(), _rng(state))
	assert_true(timed.get("ok", false), str(timed.get("diagnostic")))
	if not timed.get("ok", false): return
	for row: Dictionary in timed["candidate_state"]["qinghe_town"]["life"]["residents"]:
		if row["id"] == Child.CHARACTER_ID:
			assert_eq(row["hunger"], before["hunger"])
			assert_eq(row["fatigue"], before["fatigue"])
	assert_false(Array(World.qinghe_town_present_npc_ids(state)).has(Child.CHARACTER_ID))
	var returned: Dictionary = World.plan_return_lu_qing_assignment(timed["candidate_state"], Layout.life_geometry(),
		state["qinghe_town"]["player_local_pose"], Child.assignment_id(1))
	assert_true(returned.get("ok", false), str(returned.get("diagnostic")))
	if not returned.get("ok", false): return
	assert_eq(returned["candidate_state"][World.COMPANIONS_KEY]["lu_qing"]["hp"], 96)
	assert_eq(returned["candidate_state"][World.COMPANIONS_KEY]["lu_qing"]["phase"], "ready")
	assert_true(Array(World.qinghe_town_present_npc_ids(returned["candidate_state"])).has(Child.CHARACTER_ID))


func test_downed_return_paid_actual_minutes_and_partial_recovery_work_with_full_hero() -> void:
	var state: Dictionary = _arrange_lu(_departed(), 0, "return_required")
	var returned: Dictionary = World.plan_return_lu_qing_assignment(state, Layout.life_geometry(),
		state["qinghe_town"]["player_local_pose"], Child.assignment_id(1))
	assert_true(returned.get("ok", false), str(returned.get("diagnostic")))
	if not returned.get("ok", false): return
	state = returned["candidate_state"]
	assert_eq(state[World.COMPANIONS_KEY]["lu_qing"]["hp"], 0)
	assert_eq(state[World.COMPANIONS_KEY]["lu_qing"]["phase"], "rest_required")
	assert_false(Life.resident_available(state["qinghe_town"]["life"], Child.CHARACTER_ID))
	state = Reducer.apply(state, [WorldDelta.from_dict({"target_path": World.COIN_KEY, "op": "set", "value": 20,
		"source_system": "test", "reason": "unit_paid_service_budget"})])
	var at_inn: Dictionary = World.plan_set_player_local_pose(state, Layout.life_geometry(), _pose(Catalog.anchor("work_liang_sihai")))
	assert_true(at_inn.get("ok", false), str(at_inn.get("diagnostic")))
	if not at_inn.get("ok", false): return
	state = at_inn["candidate_state"]
	var before: Dictionary = state.duplicate(true)
	var rng: RngService = _rng(state)
	var cursors: Dictionary = rng.snapshot_cursors()
	var rested: Dictionary = World.plan_rest_lu_qing(state, Layout.life_geometry(), rng)
	assert_true(rested.get("ok", false), str(rested.get("diagnostic")))
	assert_eq(state, before)
	assert_eq(rng.snapshot_cursors(), cursors)
	if not rested.get("ok", false): return
	var after: Dictionary = rested["candidate_state"]
	assert_eq(rested["minutes"], 480)
	assert_eq(after[World.COMPANIONS_KEY]["lu_qing"]["hp"], 30)
	assert_eq(after[World.COMPANIONS_KEY]["lu_qing"]["phase"], "ready")
	assert_eq(after[World.COIN_KEY], 15)
	assert_eq(World.player_hp(after), World.player_hp_max(after), "companion service does not require or heal the hero")
	assert_true(Life.resident_available(after["qinghe_town"]["life"], Child.CHARACTER_ID))
	assert_true(World.plan_rest_lu_qing(after, Layout.life_geometry(), _rng(after)).get("ok", false), "ready injured Lu may pay again through a temporary real recovery hold")


func test_group_exploration_uses_real_anchors_follow_edges_and_blocks_living_lu() -> void:
	var state: Dictionary = _departed()
	state = Reducer.apply(state, [WorldDelta.from_dict({"target_path": "player_tile", "op": "set", "value": Geometry.TILE_ID,
		"source_system": "test", "reason": "unit_visit_arrival"})])
	var entered: Dictionary = World.plan_enter_mass_grave_companion(state, Geometry.definition())
	assert_true(entered.get("ok", false), str(entered.get("diagnostic")))
	if not entered.get("ok", false): return
	state = entered["candidate_state"]
	assert_false(World.probe_mass_grave_companion_step(state, [1, 0], Geometry.definition()).get("ok", false), "Lu's real living anchor is occupied")
	var probe: Dictionary = World.probe_mass_grave_companion_step(state, [0, -1], Geometry.definition())
	assert_true(probe.get("ok", false), str(probe.get("diagnostic")))
	assert_eq(probe["actors_after"]["lu_qing"]["cell"], [8, 10])
	assert_eq(probe["duration_ticks"], maxi(Geometry.walk_duration_ticks([8, 10], [8, 9]), Geometry.walk_duration_ticks([9, 10], [8, 10])))
	assert_false(World.plan_step_mass_grave_companion(state, [0, -1], [1, 1], Geometry.definition()).get("ok", false))
	assert_eq(World.mass_grave_companion_room_actors(state).size(), 5)
	var left: Dictionary = World.plan_leave_mass_grave_companion(state, [8, 10], Geometry.definition())
	assert_true(left.get("ok", false), str(left.get("diagnostic")))
	assert_eq(left["candidate_state"][World.COMPANIONS_KEY], state[World.COMPANIONS_KEY], "physical repeat never heals/resets friends")


func test_public_five_actor_healing_cost_projection_keeps_actual_terminal_hp_and_lu_resources() -> void:
	var state: Dictionary = _group_entry(80)
	if state.is_empty(): return
	var dto: Dictionary = _dto(state, "win")
	for row: Dictionary in dto["units"]:
		if Protocol.ENEMY_IDS.has(row["id"]):
			row["hp"] = 0
			row["downed_tick"] = 0
		elif row["id"] == "player": row["hp"] = 100
		else: row["hp"] = 70
	dto["casualties"]["enemy"] = Protocol.ENEMY_IDS.duplicate()
	var before: Dictionary = state.duplicate(true)
	var plan: Dictionary = World.ordinary_companion_outcome_plan(state, dto)
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	if not plan.get("ok", false): return
	var projection: Dictionary = Reducer.apply(state, plan["deltas"])
	assert_eq(World.player_hp(projection), 100)
	assert_eq(World.player_hp_max(projection), 120)
	assert_eq(plan["companions_after"]["lu_qing"]["hp"], 70)
	assert_eq(plan["record_after"]["wins"], state[World.RECORD_KEY]["wins"] + 1)
	assert_eq(state, before)
	assert_eq(projection["next_seed"], state["next_seed"])
	assert_eq(projection["battles_fought"], state["battles_fought"], "only owning Tx adds the one battle count")


func test_escape_keeps_real_consumption_zeroes_streak_without_win_loss_or_loot_rng() -> void:
	var state: Dictionary = _group_entry()
	if state.is_empty(): return
	var dto: Dictionary = _dto(state, "escape")
	for row: Dictionary in dto["units"]:
		if row["id"] == "player":
			row["hp"] = 105
			row["qi"] = 31
			row["is_escaped"] = true
		elif row["id"] == "lu_qing":
			row["hp"] = 0
			row["downed_tick"] = 0
	var plan: Dictionary = World.ordinary_companion_outcome_plan(state, dto)
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	if not plan.get("ok", false): return
	var after: Dictionary = Reducer.apply(state, plan["deltas"])
	assert_eq(World.player_hp(after), 105)
	assert_eq(after["player"][World.PLAYER_CURRENT_QI_KEY], 31)
	assert_eq(plan["companions_after"]["lu_qing"]["phase"], "return_required")
	assert_eq(plan["companions_after"]["lu_qing"]["hp"], 0)
	assert_eq(plan["record_after"]["wins"], state[World.RECORD_KEY]["wins"])
	assert_eq(plan["record_after"]["losses"], state[World.RECORD_KEY]["losses"])
	assert_eq(plan["record_after"]["loss_streak"], 0)
	assert_eq(after[World.RNG_CURSORS_KEY], state[World.RNG_CURSORS_KEY])
	assert_eq(after[World.INVENTORY_KEY], state[World.INVENTORY_KEY])


func test_group_resource_boundary_refuses_missing_lu_identity_caps_and_false_living_retreat() -> void:
	var state: Dictionary = _group_entry()
	if state.is_empty(): return
	var before: Dictionary = state.duplicate(true)
	var missing: Dictionary = _dto(state, "timeout")
	missing["units"].remove_at(1)
	assert_false(World.ordinary_companion_outcome_plan(state, missing).get("ok", false))
	var fake: Dictionary = _dto(state, "timeout")
	fake["units"][1]["character_id"] = "training.companion"
	assert_false(World.ordinary_companion_outcome_plan(state, fake).get("ok", false))
	var caps: Dictionary = _dto(state, "timeout")
	caps["units"][1]["hp_max"] = 999
	assert_false(World.ordinary_companion_outcome_plan(state, caps).get("ok", false))
	var retreat: Dictionary = _dto(state, "escape")
	retreat["units"][3]["is_escaped"] = true
	assert_false(World.ordinary_companion_outcome_plan(state, retreat).get("ok", false), "living Lu must genuinely leave")
	assert_false(World.plan_start_lu_qing_assignment(state, Layout.life_geometry(), {}).get("ok", false), "pending freezes ordinary assignment changes")
	assert_eq(state, before)


func _local_pending() -> Dictionary:
	var state: Dictionary = _enabled()
	var bookmark: Dictionary = state["qinghe_town"]["player_local_pose"]
	var player_address: Dictionary = Jobs.pose_address(bookmark)
	var binding := {"schema_version": 2, "target_id": Child.CHARACTER_ID,
		"site_id": player_address["site_id"], "floor_id": player_address["floor_id"],
		"player_source_cell": player_address["cell"].duplicate()}
	var plan: Dictionary = LocalTx.begin(state, Layout.life_geometry(), binding, bookmark, "local")
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


func test_persistent_local_source_preserves_full_child_and_origin_before_any_resource_settlement() -> void:
	var state: Dictionary = _local_pending()
	if state.is_empty(): return
	var prepared: Dictionary = LocalTx.prepare(state, Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	assert_true(World.is_valid(state))
	var origin: Dictionary = World.local_civilian_origin_world(state)
	assert_true(origin.get("ok", false), str(origin.get("diagnostic")))
	assert_eq(origin["origin_world"][World.COMPANIONS_KEY], state[World.COMPANIONS_KEY])
	assert_eq(state[World.ACTIVE_BATTLE_KEY]["setup_snapshot"]["companion_before"], state[World.COMPANIONS_KEY])
	var changed: Dictionary = state.duplicate(true)
	changed[World.COMPANIONS_KEY]["lu_qing"]["hp"] -= 1
	assert_false(World.is_valid(changed), "pending12 may not change the owned opening child")
	assert_null(SaveManager.migrate(state, 20, 21, World.save_state_migrations()), "a future active12 cannot be smuggled through an old20 envelope")
	assert_push_error("SaveManager.migrate: v20→v21 迁移器返回非对象（失败）")


func test_local_declared_resource_boundary_retains_unassigned_injury_and_allocates_only_real_recovery_episode() -> void:
	# These are declared arithmetic DTOs against an actual factory opening, not
	# claimed terminal replays. The game transaction separately verifies a trace.
	var state: Dictionary = _local_pending()
	if state.is_empty(): return
	var prepared: Dictionary = LocalTx.prepare(state, Layout.life_geometry())
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	if not prepared.get("ok", false): return
	var active: Dictionary = state[World.ACTIVE_BATTLE_KEY]
	var dto: Dictionary = LocalTx.local_terminal_export(active, prepared["state"], active["return_context"])
	var returned: Dictionary = World.plan_civilian_local_terminal(state, Layout.life_geometry(), dto)
	assert_true(returned.get("ok", false), str(returned.get("diagnostic")))
	if not returned.get("ok", false): return
	var resources := {"schema_version": 1, "battle_id": active["battle_id"], "setup_hash": active["setup_hash"],
		"checkpoint_state_hash": StateHash.of(prepared["state"]), "lu_actor_id": "resident",
		"hp": 70, "hp_max": 96, "qi": 0, "qi_max": 0, "downed_tick": -1}
	var before: String = StateHash.of(state)
	var injured: Dictionary = World.plan_lu_qing_local_terminal_resources(state, Layout.life_geometry(), resources, returned["town_after"])
	assert_true(injured.get("ok", false), str(injured.get("diagnostic")))
	if not injured.get("ok", false): return
	assert_eq(injured["companions_after"]["next_assignment_seq"], 1)
	assert_eq(injured["companions_after"]["lu_qing"]["assignment_id"], "")
	assert_eq(injured["companions_after"]["lu_qing"]["last_battle_id"], active["battle_id"])
	assert_eq(injured["companions_after"]["lu_qing"]["phase"], "ready")
	assert_eq(injured["town_after"]["life"]["assignments"], {})
	resources["hp"] = 0
	resources["downed_tick"] = 0
	var downed: Dictionary = World.plan_lu_qing_local_terminal_resources(state, Layout.life_geometry(), resources, returned["town_after"])
	assert_true(downed.get("ok", false), str(downed.get("diagnostic")))
	if not downed.get("ok", false): return
	assert_eq(downed["companions_after"]["lu_qing"]["hp"], 0)
	assert_eq(downed["companions_after"]["next_assignment_seq"], 2)
	assert_eq(downed["companions_after"]["lu_qing"]["assignment_id"], Child.assignment_id(1))
	assert_eq(downed["companions_after"]["lu_qing"]["phase"], "rest_required")
	assert_eq(downed["town_after"]["life"]["assignments"][Child.CHARACTER_ID]["presence"], "recovering")
	assert_eq(StateHash.of(state), before)
	resources["hp_max"] = 999
	assert_false(World.plan_lu_qing_local_terminal_resources(state, Layout.life_geometry(), resources, returned["town_after"]).get("ok", false))


func test_first_unassigned_injured_ready_paid_rest_creates_episode_only_in_successful_candidate() -> void:
	var state: Dictionary = _arrange_lu(_enabled(), 70, "ready")
	state = Reducer.apply(state, [WorldDelta.from_dict({"target_path": World.COIN_KEY, "op": "set", "value": 20,
		"source_system": "test", "reason": "unit_unassigned_service_budget"})])
	var at_inn: Dictionary = World.plan_set_player_local_pose(state, Layout.life_geometry(), _pose(Catalog.anchor("work_liang_sihai")))
	assert_true(at_inn.get("ok", false), str(at_inn.get("diagnostic")))
	if not at_inn.get("ok", false): return
	state = at_inn["candidate_state"]
	assert_true(World.lu_qing_companion_facts(state)["rest_eligible"])
	var before: Dictionary = state.duplicate(true)
	var paid: Dictionary = World.plan_rest_lu_qing(state, Layout.life_geometry(), _rng(state))
	assert_true(paid.get("ok", false), str(paid.get("diagnostic")))
	if not paid.get("ok", false): return
	var after: Dictionary = paid["candidate_state"]
	assert_eq(after[World.COMPANIONS_KEY]["lu_qing"]["hp"], 96)
	assert_eq(after[World.COMPANIONS_KEY]["next_assignment_seq"], 2)
	assert_eq(after[World.COMPANIONS_KEY]["lu_qing"]["assignment_id"], Child.assignment_id(1))
	assert_eq(after[World.COMPANIONS_KEY]["lu_qing"]["phase"], "ready")
	assert_eq(after[World.COIN_KEY], 15)
	assert_eq(paid["minutes"], 480)
	assert_true(paid["recovery_episode_created"])
	assert_eq(state, before)
	var poor: Dictionary = Reducer.apply(state, [WorldDelta.from_dict({"target_path": World.COIN_KEY, "op": "set", "value": 4,
		"source_system": "test", "reason": "unit_insufficient_service_budget"})])
	var poor_before: String = StateHash.of(poor)
	assert_false(World.plan_rest_lu_qing(poor, Layout.life_geometry(), _rng(poor)).get("ok", false))
	assert_eq(StateHash.of(poor), poor_before)
	assert_eq(poor[World.COMPANIONS_KEY]["next_assignment_seq"], 1)


func _arranged_wanted_companion_return_input() -> Dictionary:
	# Explicit valid unit input, not evidence of a native crime/travel path.
	var state: Dictionary = _departed()
	state["player_tile"] = "tile.qinghe.south_fields"
	state["wanted"]["wanted_points"] = 10000
	state["wanted"]["wanted_tier"] = ClWantedState.tier_of(10000)
	state["wanted"]["bounty"] = ClWantedState.bounty_for(state["wanted"]["wanted_tier"], 0)
	assert_true(World.is_valid(state))
	assert_false(World.travel_offer(state, World.WORLD_START_TILE).is_empty())
	assert_gt(int(state["world"]["tiles"][World.WORLD_START_TILE]["law_heat"]), 0)
	return state


func test_refused_companion_return_does_not_create_first_crime_stream() -> void:
	var state: Dictionary = _arranged_wanted_companion_return_input()
	var before: Dictionary = state.duplicate(true)
	var rng: RngService = _rng(state)
	rng.stream("world")
	var cursors_before: Dictionary = rng.snapshot_cursors()
	assert_false(cursors_before.has("crime"), "clean prior travel may leave crime uninstantiated")
	# Missing actual return pose is a deliberate refusal, never a request to move Lu.
	var result: Dictionary = World.move_to(state, World.WORLD_START_TILE, rng, Layout.life_geometry(), {})
	assert_push_error("SkeletonGameState.move_to: actual companion Qinghe return failed: Lu return requires actual Qinghe arrival, the same away assignment and a valid source pose")
	assert_eq(result["state"], before)
	assert_eq(result["encounter"], "")
	assert_eq(state, before)
	assert_false(rng.snapshot_cursors().has("crime"),
		"refused return must not create a first crime stream outside the entry snapshot")
	assert_eq(rng.snapshot_cursors(), cursors_before,
		"refused return must restore the complete pre-instantiated cursor snapshot")


func test_successful_companion_return_preserves_one_public_pursuit_draw() -> void:
	var state: Dictionary = _arranged_wanted_companion_return_input()
	var before: Dictionary = state.duplicate(true)
	var offer: Dictionary = World.travel_offer(state, World.WORLD_START_TILE)
	assert_eq(offer["quote"]["path"], ["tile.qinghe.south_fields", World.WORLD_START_TILE])
	assert_true((state["world"]["tiles"][World.WORLD_START_TILE]["encounter_tables"] as Array).is_empty(),
		"this direct arrival has no TravelResolver world draw")
	var cell: Vector2i = Layout.EXTERIOR_SPAWN_CELL
	var arrival: Dictionary = _pose({"site_id": Layout.SITE_STREET, "floor_id": Layout.FLOOR_EXTERIOR,
		"cell": [cell.x, cell.y]})
	var rng: RngService = _rng(state)
	rng.stream("world")
	assert_false(rng.snapshot_cursors().has("crime"))
	var result: Dictionary = World.move_to(state, World.WORLD_START_TILE, rng, Layout.life_geometry(), arrival)
	assert_eq(result["state"]["player_tile"], World.WORLD_START_TILE)
	assert_eq(result["state"][World.COMPANIONS_KEY]["lu_qing"]["phase"], "ready")
	assert_true(World.is_valid(result["state"]))
	assert_true(rng.snapshot_cursors().has("crime"), "wanted arrival still consumes its actual single pursuit roll")
	# Public LawSim on the actual returned tile/wanted facts is the draw oracle;
	# no private consequence/pursuit implementation is copied into the test.
	var expected_rng: RngService = _rng(state)
	expected_rng.stream("world")
	var pursuit: Variant = ClLawSim.roll_pursuit(result["state"], expected_rng)
	assert_true(pursuit is Dictionary)
	if not pursuit is Dictionary: return
	var expected_encounter: String = "" if pursuit.is_empty() else String(pursuit["enc_id"])
	assert_eq(result["encounter"], expected_encounter)
	assert_eq(rng.snapshot_cursors(), expected_rng.snapshot_cursors())
	assert_eq(state, before)
	print("LU_RETURN_SUCCESS_CONTROL_V1 " + JSON.stringify({"state_hash": StateHash.of(result["state"]),
		"encounter": result["encounter"], "rng_cursors": World.encode_rng_cursors(rng.snapshot_cursors())}))
