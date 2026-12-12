extends GutTest
## Concrete World visit authority only. Arranged tile selection is a unit fixture,
## not proof of courtyard input, Main pacing, room ACT or an owned lightness skill.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const PENDING_FIXTURE := "res://data/saves/fixtures/save_v16_local_civilian_active6.json"
const PENDING_SHA := "70a4702314238f35049e8c531ab122df1aac943fc5f09366e7b112dab9db509f"
const TEST_DIR := "user://test_escort_ledger_visit"


func after_each() -> void:
	for name: String in ["save.json", "save.1.json", "save.2.json", "save.tmp.json"]:
		var path := TEST_DIR.path_join(name)
		if FileAccess.file_exists(path): DirAccess.remove_absolute(path)
	if DirAccess.dir_exists_absolute(TEST_DIR): DirAccess.remove_absolute(TEST_DIR)


func _at_ledger() -> Dictionary:
	var state := World.new_game(91)
	var delta := WorldDelta.from_dict({"target_path": "player_tile", "op": "set",
		"value": Geometry.TILE_ID, "source_system": "test", "reason": "arranged_visit_tile"})
	var next: Dictionary = Reducer.apply(state, [delta])
	assert_true(World.is_valid(next))
	return next


func _entered() -> Dictionary:
	var plan := World.plan_enter_escort_ledger(_at_ledger(), Geometry.definition())
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


## Real public plan sequence over the fixed authored floor. No pose setters.
func _walk_to(state: Dictionary, goal: Array) -> Dictionary:
	var start: Array = World.escort_ledger_visit(state)["cell"]
	var frontier: Array = [start]
	var paths: Dictionary = {str(start): [start]}
	while not frontier.is_empty():
		var at: Array = frontier.pop_front()
		if at == goal: break
		for cell: Array in Geometry.cardinal_neighbors(at):
			if paths.has(str(cell)): continue
			var path: Array = paths[str(at)].duplicate(true)
			path.append(cell)
			paths[str(cell)] = path
			frontier.append(cell)
	assert_true(paths.has(str(goal)), "authored standing goal must be reachable")
	if not paths.has(str(goal)): return {}
	var candidate := state
	var route: Array = paths[str(goal)]
	for index in range(1, route.size()):
		var from: Array = route[index - 1]
		var to: Array = route[index]
		var plan := World.plan_step_escort_ledger(candidate,
			[int(to[0]) - int(from[0]), int(to[1]) - int(from[1])], from, Geometry.definition())
		assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
		if not plan.get("ok", false): return {}
		candidate = plan["candidate_state"]
	return candidate


func test_save19_to20_preserves_genuine_old_pending_facts_without_visit_or_alias() -> void:
	assert_eq(FileAccess.get_sha256(PENDING_FIXTURE), PENDING_SHA)
	var envelope: Dictionary = SaveManager.read_envelope(PENDING_FIXTURE)
	var old: Dictionary = envelope["state"]
	assert_true(World.is_valid(old))
	assert_false(old["active_battle"].is_empty())
	var before := old.duplicate(true)
	var migrated: Dictionary = SaveManager.migrate(old, 19, 20, World.save_state_migrations())
	assert_eq(migrated, before)
	assert_eq(StateHash.of(migrated), StateHash.of(before))
	assert_false(migrated.has(World.ESCORT_LEDGER_VISIT_KEY))
	migrated["active_battle"]["checkpoint_seq"] += 1
	assert_eq(old, before)
	assert_eq(FileAccess.get_sha256(PENDING_FIXTURE), PENDING_SHA)
	var opaque := {"unknown_consumer": {"position": [8, 9], "cursor": "9223372036854775807"}}
	assert_eq(SaveManager.migrate(opaque, 19, 20, SaveManager._migrations()), opaque,
		"core remains envelope-only; it cannot fabricate a location or geometry")


func test_old_envelope_cannot_claim_even_empty_future_visit_key() -> void:
	var old := _at_ledger()
	var step: Callable = World.save_state_migrations()[19]
	assert_eq(step.call(old), old)
	var empty := old.duplicate(true)
	empty[World.ESCORT_LEDGER_VISIT_KEY] = {}
	assert_true(World.is_valid(empty), "empty is legal only in the new envelope")
	assert_null(step.call(empty))
	var entered := _entered()
	assert_true(World.is_valid(entered))
	assert_null(step.call(entered), "a historical writer cannot authenticate a new room visit")
	assert_false(World.state_defaults().has(World.ESCORT_LEDGER_VISIT_KEY))
	var progress := old.duplicate(true)
	progress[World.ESCORT_LEDGER_PROGRESS_KEY] = {"schema_version": 1, "manual_claimed": false}
	assert_true(World.is_valid(progress))
	assert_null(step.call(progress), "Save19 cannot claim even an unclaimed future discovery child")
	assert_false(World.state_defaults().has(World.ESCORT_LEDGER_PROGRESS_KEY))


func test_entry_uses_exact_authored_source_and_returns_detached_candidate() -> void:
	var state := _at_ledger()
	var before := state.duplicate(true)
	var source := Geometry.definition()
	var plan := World.plan_enter_escort_ledger(state, source)
	assert_true(plan["ok"])
	assert_eq(plan["pre_state_hash"], StateHash.of(before))
	assert_eq(plan["duration_ticks"], 0)
	assert_eq(plan["visit_after"], {"schema_version": 1, "tile_id": Geometry.TILE_ID,
		"location_id": Geometry.LOCATION_ID, "geometry_id": Geometry.GEOMETRY_ID,
		"geometry_hash": Geometry.geometry_hash(), "cell": [11, 16], "height": 0,
		"step_ticks": 0, "encounter_cleared": false, "last_encounter_battle_id": ""})
	assert_eq(state, before)
	assert_eq(source, Geometry.definition())
	plan["visit_after"]["cell"][0] = 999
	assert_eq(plan["candidate_state"][World.ESCORT_LEDGER_VISIT_KEY]["cell"], [11, 16])
	var detached := World.escort_ledger_visit(plan["candidate_state"])
	detached["cell"][0] = 0
	assert_eq(World.escort_ledger_visit(plan["candidate_state"])["cell"], [11, 16])
	assert_false(World.plan_enter_escort_ledger(plan["candidate_state"], source)["ok"])
	assert_false(World.plan_enter_escort_ledger(state, source, [5, 5])["ok"])
	source["terrain"][1] = "########################"
	assert_false(World.plan_enter_escort_ledger(state, source)["ok"])
	assert_false(World.plan_enter_escort_ledger(World.new_game(91), Geometry.definition())["ok"])


func test_step_probe_is_pure_and_completion_changes_only_visit_with_exact_cost() -> void:
	var state := _entered()
	var before := state.duplicate(true)
	var probe := World.probe_escort_ledger_step(state, [0, -1], Geometry.definition())
	assert_true(probe["ok"])
	assert_eq(probe["duration_ticks"], 20)
	assert_eq(probe["from_cell"], [11, 16])
	assert_eq(probe["to_cell"], [11, 15])
	assert_eq(state, before)
	var plan := World.plan_step_escort_ledger(state, [0, -1], [11, 16], Geometry.definition())
	assert_true(plan["ok"])
	var next: Dictionary = plan["candidate_state"]
	assert_eq(next[World.ESCORT_LEDGER_VISIT_KEY]["step_ticks"], 20)
	var unchanged := next.duplicate(true)
	unchanged[World.ESCORT_LEDGER_VISIT_KEY] = before[World.ESCORT_LEDGER_VISIT_KEY].duplicate(true)
	assert_eq(unchanged, before, "no HP/Qi/time/RNG/build/reward mutation")
	assert_false(World.plan_step_escort_ledger(next, [0, -1], [11, 16], Geometry.definition())["ok"],
		"an old cell completion cannot replay onto a different anchor")
	assert_eq(state, before)


func test_cardinal_floor_wall_and_authored_exit_gate_prevent_view_teleport() -> void:
	var state := _entered()
	assert_false(World.probe_escort_ledger_step(state, [1, -1], Geometry.definition())["ok"])
	assert_false(World.probe_escort_ledger_step(state, [0, -2], Geometry.definition())["ok"])
	assert_false(World.probe_escort_ledger_step(state, [0.0, -1], Geometry.definition())["ok"])
	assert_false(World.plan_leave_escort_ledger(state, [11, 16], Geometry.definition())["ok"])
	var exit_plan := World.plan_step_escort_ledger(state, [0, 1], [11, 16], Geometry.definition())
	assert_true(exit_plan["ok"])
	var at_exit: Dictionary = exit_plan["candidate_state"]
	assert_false(World.probe_escort_ledger_step(at_exit, [-1, 0], Geometry.definition())["ok"], "actual exterior wall")
	assert_false(World.plan_leave_escort_ledger(at_exit, [12, 17], Geometry.definition())["ok"])
	var leave := World.plan_leave_escort_ledger(at_exit, [11, 17], Geometry.definition())
	assert_true(leave["ok"])
	assert_eq(leave["candidate_state"][World.ESCORT_LEDGER_VISIT_KEY], {})
	assert_true(World.plan_enter_escort_ledger(leave["candidate_state"], Geometry.definition())["ok"])


func test_surface_mean_and_directed_stairs_use_public_rt_query_without_free_height_crossing() -> void:
	var state := _walk_to(_entered(), [12, 12])
	if state.is_empty(): return
	var probe := World.probe_escort_ledger_step(state, [1, 0], Geometry.definition())
	assert_eq(probe["duration_ticks"], 28, "stone/wood to authored mud endpoint mean")
	var mud: Dictionary = World.plan_step_escort_ledger(state, [1, 0], [12, 12], Geometry.definition())["candidate_state"]
	assert_eq(World.probe_escort_ledger_step(mud, [1, 0], Geometry.definition())["duration_ticks"], 36)
	var at_stair := _walk_to(mud, [17, 12])
	if at_stair.is_empty(): return
	var up := World.plan_step_escort_ledger(at_stair, [1, 0], [17, 12], Geometry.definition())
	assert_true(up["ok"])
	assert_eq(up["duration_ticks"], 28)
	assert_eq(up["visit_after"]["height"], 1)
	var upper: Dictionary = up["candidate_state"]
	assert_eq(World.probe_escort_ledger_step(upper, [-1, 0], Geometry.definition())["duration_ticks"], 24)
	var board := Geometry.definition()
	board["elevation"]["policy"] = "h0_h1_stairs_v1"
	assert_eq(up["duration_ticks"], Grid.walk_ticks(board, [17, 12], [18, 12], 10000))
	assert_false(Geometry.cardinal_connection([18, 11], [17, 11])["ok"], "no invented stair through gallery wall")


func test_posted_guard_occupancy_cannot_be_cleared_without_an_actual_receipt_pointer() -> void:
	var state := _walk_to(_entered(), [13, 11])
	if state.is_empty(): return
	assert_false(World.probe_escort_ledger_step(state, [0, -1], Geometry.definition())["ok"])
	var forged := state.duplicate(true)
	forged[World.ESCORT_LEDGER_VISIT_KEY]["encounter_cleared"] = true
	assert_false(World.is_valid(forged), "a flag without its receipt cannot erase a guard body")
	forged[World.ESCORT_LEDGER_VISIT_KEY]["last_encounter_battle_id"] = "rt.battle.escort_ledger_000001"
	assert_false(World.is_valid(forged), "a missing receipt cannot authenticate its endpoint rows")
	var geometric: Dictionary = World.escort_ledger_visit(state)
	geometric["cell"] = Geometry.definition()["actor_anchors"]["saber"].duplicate()
	assert_true(World.is_valid_escort_ledger_visit(geometric, Geometry.TILE_ID),
		"pose shape remains geometric; owning movement separately enforces actual living occupancy")


func test_completed_upper_anchor_cold_save_and_next_edge_are_exact() -> void:
	var state := _walk_to(_entered(), [18, 12])
	if state.is_empty(): return
	var before := state.duplicate(true)
	assert_true(SaveManager.save(TEST_DIR, state))
	assert_eq(SaveManager.read_envelope(TEST_DIR.path_join("save.json"))["save_version"], 23)
	var cold: Dictionary = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_eq(cold, before)
	assert_eq(World.escort_ledger_visit(cold)["height"], 1)
	assert_eq(World.probe_escort_ledger_step(cold, [-1, 0], Geometry.definition()),
		World.probe_escort_ledger_step(state, [-1, 0], Geometry.definition()))
	assert_eq(state, before)


func test_nonpending_living_and_intrinsic_tick_overflow_barriers_are_fail_closed() -> void:
	var envelope: Dictionary = SaveManager.read_envelope(PENDING_FIXTURE)
	var pending: Dictionary = envelope["state"]
	assert_true(World.is_valid(pending))
	var held := World.plan_enter_escort_ledger(pending, Geometry.definition())
	assert_false(held["ok"])
	assert_true(String(held["diagnostic"]).contains("nonpending"))
	var state := _entered()
	var dead := state.duplicate(true)
	dead["player"]["stats"]["hp"] = 0
	assert_true(World.is_valid(dead))
	assert_false(World.probe_escort_ledger_step(dead, [0, -1], Geometry.definition())["ok"])
	var limit := state.duplicate(true)
	limit[World.ESCORT_LEDGER_VISIT_KEY]["step_ticks"] = World.INT64_MAX
	assert_true(World.is_valid(limit))
	assert_false(World.probe_escort_ledger_step(limit, [0, -1], Geometry.definition())["ok"])
	assert_eq(limit[World.ESCORT_LEDGER_VISIT_KEY]["step_ticks"], World.INT64_MAX)


func test_visit_validator_refuses_stale_pin_forged_height_unknown_keys_and_wrong_tile() -> void:
	var state := _entered()
	var visit: Dictionary = state[World.ESCORT_LEDGER_VISIT_KEY]
	for field: String in ["geometry_id", "geometry_hash", "location_id"]:
		var forged := visit.duplicate(true)
		forged[field] = "stale"
		assert_false(World.is_valid_escort_ledger_visit(forged, Geometry.TILE_ID))
	var bad_height := visit.duplicate(true)
	bad_height["height"] = 1
	assert_false(World.is_valid_escort_ledger_visit(bad_height, Geometry.TILE_ID))
	var fractional := visit.duplicate(true)
	fractional["cell"] = [11.0, 16]
	assert_false(World.is_valid_escort_ledger_visit(fractional, Geometry.TILE_ID))
	var extra := visit.duplicate(true)
	extra["view_elapsed"] = 20
	assert_false(World.is_valid_escort_ledger_visit(extra, Geometry.TILE_ID))
	assert_false(World.is_valid_escort_ledger_visit(visit, World.WORLD_START_TILE))
	assert_false(World.is_valid_escort_ledger_visit({"schema_version": 1}, Geometry.TILE_ID))
	assert_true(World.is_valid_escort_ledger_visit({}, World.WORLD_START_TILE))


func test_actual_world_travel_clears_visit_in_same_reducer_result() -> void:
	var state := _entered()
	var before := state.duplicate(true)
	var rng := RngService.new(91)
	var moved := World.move_to(state, "tile.qinghe.bamboo_road", rng)
	assert_eq(moved["state"]["player_tile"], "tile.qinghe.bamboo_road")
	assert_eq(moved["state"][World.ESCORT_LEDGER_VISIT_KEY], {})
	assert_true(World.is_valid(moved["state"]))
	assert_eq(state, before)
	assert_eq(World.escort_ledger_visit(state)["cell"], [11, 16])
