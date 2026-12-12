extends GutTest
## Detached calendar/source arithmetic. Clock-only phases and ledger balances
## below are explicit test initialization, not a claimed native player journey.
## Migration fixtures are byte-exact images from the genuine old v12 writer.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Registry = preload("res://game/battle/world_encounter_source_registry.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const PENDING := "res://data/saves/fixtures/save_v12_pre_civil_pending_active4.json"
const SETTLED := "res://data/saves/fixtures/save_v12_pre_civil_settled.json"
const FIXTURE_SHA := {
	PENDING: "d4c000a297bbeb59101143098a6ac2e0240d3f41eed24dd005748e3ea44845cc",
	SETTLED: "805b8f12184abc005147e5492f5cb5e894d1738187d0e880bd2f3c14870d423e"}


func _civil(minute: int = 480) -> Dictionary:
	var state: Dictionary = World.new_hex_game(43)
	state[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"] = minute
	return state


func _rng(state: Dictionary) -> RngService:
	var rng := RngService.new(World.run_seed(state))
	rng.restore_cursors(World.decode_rng_cursors(state.get(World.RNG_CURSORS_KEY, {})))
	return rng


func _plan(state: Dictionary, minutes: Variant) -> Dictionary:
	return World.plan_advance_civil_time(state, minutes, Layout.life_geometry(), _rng(state))


func test_factories_keep_root4_and_historical_children_distinct_from_fresh_town3_life2() -> void:
	var legacy: Dictionary = World.new_game(43)
	var fresh: Dictionary = World.new_hex_game(43)
	assert_eq(legacy[World.QINGHE_TOWN_KEY], {"schema_version": 1, "a_he_tea_last_day": -1})
	assert_eq(World.state_defaults()[World.QINGHE_TOWN_KEY], legacy[World.QINGHE_TOWN_KEY])
	assert_eq(legacy["schema_version"], 4)
	assert_eq(fresh["schema_version"], 4)
	assert_eq(fresh[World.QINGHE_TOWN_KEY]["schema_version"], 3)
	var fresh_life: Dictionary = fresh[World.QINGHE_TOWN_KEY]["life"]
	assert_eq(fresh_life["schema_version"], 2)
	assert_eq(fresh_life["minute_of_day"], 480)
	assert_eq((fresh_life["residents"] as Array).size(), 8)
	var fresh_ids: Array = []
	for resident: Dictionary in fresh_life["residents"]:
		fresh_ids.append(resident["id"])
	assert_eq(fresh_ids, Catalog.EXPANDED_NPC_IDS)
	assert_true(World.is_valid(legacy))
	assert_true(World.is_valid(fresh))
	assert_true(Life.validate_source(fresh_life, Layout.life_geometry()))
	assert_eq(Array(World.qinghe_town_present_npc_ids(fresh)), Array(World.QINGHE_SCHEDULED_NPCS))
	# Historical explicit civil upgrade remains Town2/Life1/four residents.
	# Fresh production construction does not silently rewrite this consumer.
	var upgraded := World.plan_upgrade_civil_life(legacy)
	assert_true(upgraded.get("ok", false), str(upgraded.get("diagnostic", "")))
	if not upgraded.get("ok", false): return
	var historical: Dictionary = upgraded["candidate_state"]
	assert_eq(historical["schema_version"], 4)
	assert_eq(historical[World.QINGHE_TOWN_KEY]["schema_version"], 2)
	assert_eq(historical[World.QINGHE_TOWN_KEY]["life"], Life.initial_state())
	assert_eq((historical[World.QINGHE_TOWN_KEY]["life"]["residents"] as Array).size(), 4)
	assert_eq(Life.roster_ids(historical[World.QINGHE_TOWN_KEY]["life"]), Catalog.NPC_IDS)
	assert_true(World.is_valid(historical))
	assert_true(Life.validate_source(historical[World.QINGHE_TOWN_KEY]["life"], Layout.life_geometry()))
	assert_eq(legacy[World.QINGHE_TOWN_KEY], {"schema_version": 1, "a_he_tea_last_day": -1})


func test_child_union_rejects_missing_mixed_extra_and_future_records() -> void:
	var state := _civil()
	for replacement in [
		{"schema_version": 2, "a_he_tea_last_day": -1},
		{"schema_version": 1, "a_he_tea_last_day": -1, "life": Life.initial_state()},
		{"schema_version": 3, "a_he_tea_last_day": -1, "life": Life.initial_state()},
		{"schema_version": 2, "a_he_tea_last_day": -1, "life": Life.initial_state(), "clock": 480}]:
		var bad := state.duplicate(true)
		bad[World.QINGHE_TOWN_KEY] = replacement
		assert_false(World.is_valid(bad))
	var fractional := state.duplicate(true)
	fractional[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"] = 480.5
	assert_false(World.is_valid(fractional))


func test_genuine_v12_images_migrate_without_rebasing_any_saved_fact() -> void:
	for path: String in [PENDING, SETTLED]:
		assert_eq(FileAccess.get_sha256(path), FIXTURE_SHA[path])
		var envelope_v: Variant = SaveManager.read_envelope(path)
		assert_true(envelope_v is Dictionary)
		if not envelope_v is Dictionary:
			return
		var envelope: Dictionary = envelope_v
		assert_eq(envelope["save_version"], 12)
		var before: Dictionary = envelope["state"]
		var migrated_v: Variant = SaveManager.migrate(before, 12, 13, World.save_state_migrations())
		assert_true(migrated_v is Dictionary)
		if not migrated_v is Dictionary:
			return
		var migrated: Dictionary = migrated_v
		assert_eq(migrated, before)
		assert_eq(StateHash.of(migrated), envelope["state_hash"])
		assert_eq(migrated[World.ACTIVE_BATTLE_KEY], before[World.ACTIVE_BATTLE_KEY])
		assert_eq(migrated[World.SETTLEMENT_RECEIPTS_KEY], before[World.SETTLEMENT_RECEIPTS_KEY])
		assert_eq(migrated[World.RNG_CURSORS_KEY], before[World.RNG_CURSORS_KEY])
		assert_true(World.is_valid(migrated))
		migrated[World.QINGHE_TOWN_KEY]["a_he_tea_last_day"] = int(before["current_day"])
		assert_eq(StateHash.of(before), envelope["state_hash"], "migration must deep-copy")
	var pending: Dictionary = SaveManager.read_envelope(PENDING)["state"]
	var pending_hash := StateHash.of(pending)
	var before_revision := World.rt_battle_world_revision_hash(pending)
	var prepared: Dictionary = Registry.describe_pending(pending)
	assert_true(prepared["ok"], prepared.get("diagnostic", ""))
	var migrated_pending: Dictionary = SaveManager.migrate(pending, 12, 13, World.save_state_migrations())
	var cold: Dictionary = Registry.describe_pending(migrated_pending)
	assert_true(cold["ok"], cold.get("diagnostic", ""))
	assert_eq(World.rt_battle_world_revision_hash(migrated_pending), before_revision)
	assert_eq(migrated_pending[World.ACTIVE_BATTLE_KEY]["world_revision_hash"], before_revision)
	if prepared["ok"] and cold["ok"]:
		assert_eq(cold["descriptor"], prepared["descriptor"])
		var restored: Dictionary = Codec.decode_checkpoint(
			migrated_pending[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"], cold["content"])
		assert_true(restored["ok"], restored.get("diagnostic", ""))
		if restored["ok"]:
			assert_eq(restored["state"]["battle_id"], pending[World.ACTIVE_BATTLE_KEY]["battle_id"])
			assert_eq(restored["state"]["content_hash"], pending[World.ACTIVE_BATTLE_KEY]["content_hash"])
	assert_false(World.plan_upgrade_civil_life(pending)["ok"])
	assert_false(World.plan_advance_civil_time(pending, 1, Layout.life_geometry(), _rng(pending))["ok"])
	assert_eq(StateHash.of(pending), pending_hash)


func test_old_envelope_cannot_claim_future_child2() -> void:
	var state := _civil()
	var step: Callable = World.save_state_migrations()[12]
	assert_null(step.call(state))
	assert_push_error("historical state cannot claim civil-life child2")
	assert_true(World.is_valid(state), "the same child is valid only under its actual new writer")


func test_civil_upgrade_is_pure_preserves_all_other_fields_and_is_idempotent() -> void:
	var state: Dictionary = World.new_game(43)
	state["current_day"] = 3
	state[World.QINGHE_TOWN_KEY]["a_he_tea_last_day"] = 2
	var before := state.duplicate(true)
	var planned: Dictionary = World.plan_upgrade_civil_life(state)
	assert_true(planned["ok"])
	assert_false(planned["already_upgraded"])
	assert_eq(planned["pre_state_hash"], StateHash.of(before))
	var after: Dictionary = planned["candidate_state"]
	assert_eq(after[World.QINGHE_TOWN_KEY]["a_he_tea_last_day"], 2)
	var unchanged := after.duplicate(true)
	unchanged[World.QINGHE_TOWN_KEY] = before[World.QINGHE_TOWN_KEY].duplicate(true)
	assert_eq(unchanged, before)
	assert_eq(state, before)
	var repeat: Dictionary = World.plan_upgrade_civil_life(after)
	assert_true(repeat["ok"])
	assert_true(repeat["already_upgraded"])
	assert_eq(repeat["candidate_state"], after)
	assert_true(World.is_valid(after))


func test_clock_rejects_bad_duration_seed_and_geometry_without_touching_inputs() -> void:
	var state := _civil()
	var before := StateHash.of(state)
	var rng := _rng(state)
	var cursor := rng.snapshot_cursors()
	for minutes in [null, false, -1, 1.5, "1", World.MAX_CIVIL_TIME_MINUTES + 1]:
		assert_false(World.plan_advance_civil_time(state, minutes, Layout.life_geometry(), rng)["ok"])
	assert_false(World.plan_advance_civil_time(state, 1, {}, rng)["ok"])
	assert_false(World.plan_advance_civil_time(state, 1, Layout.life_geometry(), RngService.new(44))["ok"])
	assert_eq(StateHash.of(state), before)
	assert_eq(rng.snapshot_cursors(), cursor)
	var zero := World.plan_advance_civil_time(state, 0, Layout.life_geometry(), rng)
	assert_true(zero["ok"])
	assert_eq(zero["candidate_state"], state)
	assert_eq(zero["rng_cursors_after"], {})
	assert_eq(zero["events"], [])
	var overflow := _civil(1439)
	overflow["current_day"] = World.INT64_MAX
	assert_false(_plan(overflow, 1)["ok"], "refuse before the existing day+1 arithmetic")


func test_midnight_reuses_each_real_day_service_exactly_once_in_existing_order() -> void:
	var state := _civil(1439)
	state["current_day"] = 9
	state["wanted"]["wanted_points"] = 100
	state["wanted"]["wanted_tier"] = "wanted"
	state["wanted"]["bounty"] = ClWantedState.bounty_for("wanted", 0)
	state["wanted"]["last_crime_day"] = 0
	state["world"]["tiles"][World.WORLD_START_TILE]["respawn_day"] = 10
	state["world"]["tiles"][World.WORLD_START_TILE]["resource_pools"]["grain"] = 49
	assert_true(World.is_valid(state))
	var oracle := state.duplicate(true)
	var rng := _rng(state)
	oracle = Reducer.apply(oracle, WorldTick.day_tick(oracle, rng))
	oracle = Reducer.apply(oracle, ClLawSim.day_tick(oracle, rng))
	oracle = Reducer.apply(oracle, SkeletonSurvivalTick.day_tick(oracle, rng))
	var result := _plan(state, 1)
	assert_true(result["ok"])
	var after: Dictionary = result["candidate_state"]
	assert_eq(after["current_day"], 10)
	assert_eq(after[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"], 0)
	assert_eq(after["satiety"], oracle["satiety"])
	assert_eq(after["wanted"], oracle["wanted"])
	assert_eq(after["world"], oracle["world"], "old-day resource boundary and law heat must agree")
	assert_eq(result["days_elapsed"], 1)
	assert_eq(result["rng_cursors_after"], state[World.RNG_CURSORS_KEY])


func test_chunked_minutes_and_batched_minutes_have_identical_canonical_result() -> void:
	var state := _civil(1433)
	var batch := _plan(state, 14)
	var first := _plan(state, 7)
	assert_true(batch["ok"])
	assert_true(first["ok"])
	var second := _plan(first["candidate_state"], 7)
	assert_true(second["ok"])
	assert_eq(second["candidate_state"], batch["candidate_state"])
	assert_eq(second["rng_cursors_after"], batch["rng_cursors_after"])


func test_pre_midnight_grain_reservation_precedes_capped_regeneration_and_is_not_repeated() -> void:
	# Explicit cold phase at the authored kitchen, not a native journey claim.
	var state := _civil(1438)
	state["current_day"] = 9
	var town: Dictionary = state["world"]["tiles"][World.WORLD_START_TILE]
	town["respawn_day"] = 10
	town["resource_pools"]["grain"] = 50
	town["resource_capacity"]["grain"] = 50
	var life: Dictionary = state[World.QINGHE_TOWN_KEY]["life"]
	var cook: Dictionary = Catalog.anchor("cook_a_he")
	var actor: Dictionary = life["residents"][0]
	actor["site_id"] = cook["site_id"]
	actor["floor_id"] = cook["floor_id"]
	actor["cell"] = (cook["cell"] as Array).duplicate()
	actor["activity"] = "cook"
	actor["goal_activity"] = "cook"
	actor["goal_anchor"] = cook["id"]
	actor["hunger"] = 60
	actor["fatigue"] = 0
	assert_true(World.is_valid(state))
	assert_true(Life.validate_source(life, Layout.life_geometry()))
	var before := state.duplicate(true)
	var batch := _plan(state, 2)
	assert_true(batch["ok"], batch.get("diagnostic", ""))
	if not batch["ok"]:
		return
	var after: Dictionary = batch["candidate_state"]
	var kitchen: Dictionary = after[World.QINGHE_TOWN_KEY]["life"]["kitchen"]
	assert_eq(after["world"]["tiles"][World.WORLD_START_TILE]["resource_pools"]["grain"], 50,
		"reserve50→49 at23:59, then capped midnight regeneration49→50")
	assert_eq(after["current_day"], 10)
	assert_eq(after[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"], 0)
	assert_eq(kitchen["grain_spent"], 1)
	assert_eq(kitchen["escrow_grain"], 1)
	assert_eq(kitchen["progress"], 2, "the existing escrow continues through minute0")
	assert_eq(kitchen["produced"], 0)
	assert_eq((batch["events"] as Array).size(), 1)
	if (batch["events"] as Array).size() == 1:
		assert_eq(batch["events"][0]["kind"], "grain_reserved")
		assert_eq(batch["events"][0]["day"], 9)
		assert_eq(batch["events"][0]["minute"], 1439)
	var first := _plan(state, 1)
	assert_true(first["ok"], first.get("diagnostic", ""))
	if not first["ok"]:
		return
	assert_eq(first["candidate_state"]["world"]["tiles"][World.WORLD_START_TILE]["resource_pools"]["grain"], 49)
	var second := _plan(first["candidate_state"], 1)
	assert_true(second["ok"], second.get("diagnostic", ""))
	if not second["ok"]:
		return
	assert_eq(second["candidate_state"], after)
	assert_eq(second["events"], [], "midnight and cold-copy continuation do not reserve twice")
	assert_eq(first["events"], batch["events"])
	assert_eq(second["rng_cursors_after"], batch["rng_cursors_after"])
	assert_eq(state, before)


func test_working_rng_snapshot_survives_planning_without_consuming_or_resetting_it() -> void:
	var state := _civil()
	var rng := _rng(state)
	rng.stream("world").next_int(1, 10000)
	rng.stream("crime").next_int(1, 10000)
	var before := rng.snapshot_cursors()
	var plan := World.plan_advance_civil_time(state, 1, Layout.life_geometry(), rng)
	assert_true(plan["ok"])
	assert_eq(rng.snapshot_cursors(), before)
	assert_eq(plan["rng_cursors_after"], World.encode_rng_cursors(before))
	assert_eq(plan["candidate_state"][World.RNG_CURSORS_KEY], World.encode_rng_cursors(before))
	assert_eq(state[World.RNG_CURSORS_KEY], {})


func test_cooking_escrow_debits_actual_grain_and_preserves_finite_serving_conservation() -> void:
	var state := _civil()
	var before := state.duplicate(true)
	var result := _plan(state, 360)
	assert_true(result["ok"])
	var after: Dictionary = result["candidate_state"]
	var kitchen: Dictionary = after[World.QINGHE_TOWN_KEY]["life"]["kitchen"]
	var initial_grain: int = int(before["world"]["tiles"][World.WORLD_START_TILE]["resource_pools"]["grain"])
	var final_grain: int = int(after["world"]["tiles"][World.WORLD_START_TILE]["resource_pools"]["grain"])
	assert_gt(int(kitchen["grain_spent"]), 0, "authored work must actually produce, not just show a timer")
	assert_eq(initial_grain - final_grain, kitchen["grain_spent"])
	assert_eq(int(kitchen["grain_spent"]) * 2, int(kitchen["produced"]) + int(kitchen["escrow_grain"]) * 2)
	assert_eq(kitchen["produced"], int(kitchen["servings"]) + int(kitchen["eaten"]))
	assert_gte(final_grain, 0)
	assert_eq(state, before)


func test_full_hp_sleep_charges_once_and_crosses_midnight_in_one_complete_candidate() -> void:
	var state := _civil(1200)
	state[World.COIN_KEY] = 5
	var before := state.duplicate(true)
	var plan := World.plan_qinghe_civil_sleep(state, Layout.life_geometry(), _rng(state))
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	if not plan["ok"]:
		return
	var after: Dictionary = plan["candidate_state"]
	assert_eq(plan["pre_state_hash"], StateHash.of(before))
	assert_eq(plan["minutes"], 480)
	assert_eq(after[World.COIN_KEY], 0)
	assert_eq(after["player"]["stats"]["hp"], World.player_hp_max(before))
	assert_eq(after["current_day"], int(before["current_day"]) + 1)
	assert_eq(after[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"], 240)
	assert_eq(after["satiety"], 80)
	assert_eq(state, before)
	assert_false(World.plan_qinghe_civil_sleep(after, Layout.life_geometry(), _rng(after))["ok"])
	assert_null(World.plan_qinghe_inn_rest(before), "legacy short rest retains its full-HP refusal")


func test_child2_travel_preserves_phase_one_day_cost_and_real_travel_rng() -> void:
	var state := _civil(491)
	var destination := "tile.qinghe.bamboo_road"
	var rng := _rng(state)
	var grid: WorldGrid = World.assemble_world_grid(state)
	var travel: Dictionary = TravelResolver.travel(grid, String(state["player_tile"]), destination, rng)
	var time_plan := World.plan_advance_civil_time(state,
		int(travel["days_elapsed"]) * 1440, Layout.life_geometry(), rng)
	assert_true(time_plan["ok"])
	var actual_rng := _rng(state)
	var actual: Dictionary = World.move_to(state, destination, actual_rng, Layout.life_geometry())
	var after: Dictionary = actual["state"]
	assert_eq(after["player_tile"], destination)
	assert_eq(after["current_day"], time_plan["candidate_state"]["current_day"])
	assert_eq(after["satiety"], time_plan["candidate_state"]["satiety"])
	assert_eq(after[World.QINGHE_TOWN_KEY], time_plan["candidate_state"][World.QINGHE_TOWN_KEY])
	assert_eq(after[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"], 491)
	assert_eq(actual_rng.snapshot_cursors(), rng.snapshot_cursors(), "clean arrival adds no pursuit roll")
	assert_true(World.is_valid(after))


func test_midnight_starvation_sleep_preserves_terminal_consequence_and_grants_no_heal() -> void:
	var state := _civil(1200)
	state[World.COIN_KEY] = 5
	state["player"]["stats"]["hp"] = 90
	state["satiety"] = 10
	var before := state.duplicate(true)
	var plan := World.plan_qinghe_civil_sleep(state, Layout.life_geometry(), _rng(state))
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	if not plan["ok"]:
		return
	var after: Dictionary = plan["candidate_state"]
	assert_eq(after["satiety"], 0)
	assert_true(World.is_run_terminal(after))
	assert_eq(after[World.COIN_KEY], 0, "actual paid elapsed sleep completes")
	assert_eq(after["player"]["stats"]["hp"], 90, "no healing after starvation")
	assert_eq(after["player"][World.PLAYER_HP_MAX_KEY], before["player"][World.PLAYER_HP_MAX_KEY])
	assert_eq(after[World.RECORD_KEY], before[World.RECORD_KEY])
	assert_eq(plan["hp_before"], 90)
	assert_eq(plan["hp_after"], 90)
	assert_eq(state, before)


func test_child2_travel_requires_geometry_before_touching_any_rng_stream() -> void:
	var state := _civil()
	var rng := _rng(state)
	var before := state.duplicate(true)
	var cursor := rng.snapshot_cursors()
	var result := World.move_to(state, "tile.qinghe.bamboo_road", rng)
	assert_push_error("civil travel requires its actual source geometry")
	assert_eq(result["state"], before)
	assert_eq(result["encounter"], "")
	assert_eq(state, before)
	assert_eq(rng.snapshot_cursors(), cursor)
