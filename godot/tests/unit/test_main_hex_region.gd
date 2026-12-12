extends GutTest
## Production Main routes and actual storage CAS. Direct legacy preplacement in
## the race/pending fixtures is initialization, not a claimed player journey.

const MAIN_SCENE = preload("res://labs/skeleton_lab/main.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const BambooField = preload("res://game/world/bamboo_field_source.gd")
const BambooVisit = preload("res://game/world/bamboo_field_visit.gd")
const TEST_DIR: String = "user://test_main_hex_region"
const OLD_HEX_FIXTURE := "res://data/saves/fixtures/save_v13_rich_build_pre_adoption_settled.json"
const OLD_HEX_FIXTURE_SHA := "0f46284f3f81d4312ca385af391ea3f9c6c85016bae7984bb92e144d96fca19d"
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const BAMBOO_TRIGGER := "enc.qinghe.bamboo_ambush"


func before_each() -> void:
	_wipe_slots()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_slots()


func test_production_new_game_saves_19_cells_and_world_context_has_42_source_edges() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	var state: Dictionary = main.game_state().duplicate(true)
	assert_eq(state, _expected_current_rich_town(World.new_hex_game(43)))
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_true(World.is_valid(state))
	assert_eq(state["world"]["tiles"].size(), 19)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), state)
	var context := SkeletonMain.world_context(state, {}, World.load_item_defs())
	var graph: Dictionary = context["map_graph"]
	assert_eq(graph["region_id"], WorldQingheHexRegion.REGION_ID)
	assert_eq(graph["topology_id"], WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	assert_eq(graph["edges"].size(), 42)
	var edge_ids: Dictionary = {}
	for edge: Array in graph["edges"]:
		assert_lt(String(edge[0]), String(edge[1]), "one lexical representation per connection")
		edge_ids["%s|%s" % [edge[0], edge[1]]] = true
	assert_eq(edge_ids.size(), 42)
	main.call("_on_resume_current_world_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN,
		"menu resume enters the current local map")
	main.call("_on_navigate_requested", SkeletonScreen.WORLD)
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(main.game_state(), state, "opening the map does not reinitialize world facts")


func test_legacy_continue_compare_saves_three_exact_adoptions_and_preserves_ledgers() -> void:
	var legacy := _progressed_legacy()
	var original := legacy.duplicate(true)
	assert_true(World.is_valid(legacy))
	assert_true(SaveManager.save(TEST_DIR, legacy, 11))
	var original_envelope: Dictionary = SaveManager.read_envelope(TEST_DIR.path_join("save.json"))
	assert_eq(original_envelope["save_version"], 11)
	assert_eq(original_envelope["state"], original, "genuine legacy source precedes all adoptions")
	var plan_v: Variant = World.plan_qinghe_hex_expansion(legacy)
	assert_not_null(plan_v)
	if not plan_v is Dictionary:
		return
	var expanded: Dictionary = plan_v["candidate_state"]
	var civil := World.plan_upgrade_civil_life(expanded)
	assert_true(bool(civil.get("ok", false)))
	if not bool(civil.get("ok", false)):
		return
	var four_life: Dictionary = civil["candidate_state"]
	var four_life_before := four_life.duplicate(true)
	var roster := World.plan_expand_civil_roster(four_life, QingheTownLayout.life_geometry())
	assert_true(bool(roster.get("ok", false)), str(roster.get("diagnostic", "")))
	if not bool(roster.get("ok", false)):
		return
	assert_eq(roster["pre_state_hash"], StateHash.of(four_life))
	assert_eq(four_life, four_life_before, "roster planning preserves its exact four-life input")
	assert_eq(legacy, original, "all detached adoption plans preserve the original source")
	var expected: Dictionary = roster["candidate_state"]
	var main := _boot()
	main.call("_on_continue_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(main.game_state(), expected)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), expected)
	var four_life_slot: Dictionary = SaveManager.read_envelope(TEST_DIR.path_join("save.1.json"))
	assert_eq(four_life_slot["state"], four_life, "four-life adoption remains its own committed image")
	assert_eq(four_life_slot["save_version"], SaveManager.CURRENT_SAVE_VERSION)
	var expanded_slot: Dictionary = SaveManager.read_envelope(TEST_DIR.path_join("save.2.json"))
	assert_eq(expanded_slot["state"], expanded, "hex expansion is the third retained generation")
	assert_eq(expanded_slot["save_version"], SaveManager.CURRENT_SAVE_VERSION)
	assert_eq(expected[World.QINGHE_TOWN_KEY]["schema_version"], 3)
	assert_eq((expected[World.QINGHE_TOWN_KEY]["life"]["residents"] as Array).size(), 8)
	# Three new commits fill three generations. The original v11 envelope
	# rotates out normally; it is not falsely claimed to remain in a slot.
	for key: String in ["player", "world_rng_cursors", "settlement_receipts", "next_attempt_seq",
			"inventory", "coin", "satiety", "morale", "current_day", "next_seed", "battles_fought"]:
		assert_eq(main.game_state()[key], legacy[key], key)
	var slots := _slots()
	main.call("_on_continue_requested")
	assert_eq(main.game_state(), expected)
	assert_eq(_slots(), slots, "repeated Continue cannot allocate or save any of the three adoptions again")


func test_real_losing_expansion_cas_preserves_stale_live_image_rng_and_durable_winner() -> void:
	var legacy := _progressed_legacy()
	assert_true(SaveManager.save(TEST_DIR, legacy, 11))
	var stale := _boot()
	# Install the same genuine saved base before the expansion commit. This is
	# the deterministic interleave that Continue's synchronous route cannot yield.
	stale.set("_state", legacy.duplicate(true))
	stale.set("_last_saved_state", legacy.duplicate(true))
	var live_rng: RngService = stale.call("_get_world_rng")
	var cursors_before := live_rng.snapshot_cursors()
	var winning := legacy.duplicate(true)
	winning["coin"] += 1
	assert_true(SaveManager.save_if_latest_matches(TEST_DIR, StateHash.of(legacy), winning,
		World.save_state_migrations()), "a cooperating writer commits after the stale observation")
	var winning_slots := _slots()
	assert_false(stale.call("_expand_qinghe_world_if_safe"))
	assert_push_error("latest committed state changed")
	assert_eq(stale.game_state(), legacy, "losing host cannot promote the expansion candidate")
	assert_eq(live_rng.snapshot_cursors(), cursors_before)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), winning)
	assert_eq(_slots(), winning_slots, "losing CAS cannot rotate or replace any winning slot")


func test_pending_continue_retains_source_world_and_refuses_expansion() -> void:
	var source := World.new_game(43)
	source["player_tile"] = "tile.qinghe.mass_grave"
	assert_true(SaveManager.save(TEST_DIR, source, 11))
	var host := _boot()
	host.set("_state", source.duplicate(true))
	host.set("_last_saved_state", source.duplicate(true))
	var begun: Dictionary = host.call("_begin_rt_ordinary_pending", World.RT_ORDINARY_TRIGGER_ID)
	assert_true(begun.get("ok", false), begun.get("diagnostic", ""))
	if not bool(begun.get("ok", false)):
		return
	var pending: Dictionary = host.game_state().duplicate(true)
	assert_eq(pending["active_battle"]["schema_version"], 4)
	assert_eq(pending["world"]["tiles"].size(), 7)
	var slots := _slots()
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_push_error("实时切磋尚有待结算战斗")
	assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(cold.game_state(), pending)
	assert_eq(_slots(), slots)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), pending)
	assert_eq(cold.game_state()["active_battle"]["world_revision_hash"],
		World.rt_battle_world_revision_hash(pending))
	assert_null(World.plan_qinghe_hex_expansion(pending))


func test_paid_hex_mass_grave_arrival_starts_realtime_source_once_and_preserves_travel_save() -> void:
	var target := "tile.qinghe.mass_grave"
	var initialized_v: Variant = Reducer.apply(World.new_hex_game(43), [
		WorldDelta.from_dict({"target_path": "player_tile", "op": "set",
			"value": "tile.qinghe.abandoned_escort", "source_system": "fixture.initialization",
			"reason": "neighbor preplacement; subsequent travel uses the actual host"}),
		WorldDelta.from_dict({"target_path": WorldDelta.join_segments(["world", "tiles", target, "bandit_activity"]),
			"op": "set", "value": 10000, "source_system": "fixture.initialization",
			"reason": "guaranteed arrival encounter fixture, not authored balance"})])
	assert_true(initialized_v is Dictionary)
	if not initialized_v is Dictionary:
		return
	var source: Dictionary = initialized_v
	assert_true(World.is_valid(source))
	assert_true(SaveManager.save(TEST_DIR, source))
	var offer := World.travel_offer(source, target)
	assert_eq(offer["quote"]["path"], ["tile.qinghe.abandoned_escort", target])
	var expected_rng := RngService.new(World.run_seed(source))
	expected_rng.restore_cursors(World.decode_rng_cursors(source["world_rng_cursors"]))
	var expected_move := World.move_to(source, target, expected_rng, QingheTownLayout.life_geometry())
	assert_eq(expected_move["encounter"], World.RT_ORDINARY_TRIGGER_ID)
	var expected_arrival: Dictionary = expected_move["state"].duplicate(true)
	expected_arrival["world_rng_cursors"] = World.encode_rng_cursors(expected_rng.snapshot_cursors())
	var expected_seed := expected_rng.stream("battle").next_int(0, 2147483647)
	var main := _boot()
	main.call("_on_world_requested")
	assert_eq(main.game_state(), source)
	main.call("_on_move_requested", target)
	assert_eq(main.current_screen_id(), "rt_pending", "hex arrival enters the realtime session")
	var session := main.mounted_rt_session()
	assert_not_null(session)
	if session == null:
		return
	session.set_process(false)
	session.set_physics_process(false)
	var pending: Dictionary = main.game_state().duplicate(true)
	assert_true(World.is_valid(pending))
	assert_eq(pending["player_tile"], target)
	assert_eq(pending["current_day"], source["current_day"] + offer["quote"]["days_elapsed"])
	assert_eq(pending["satiety"], offer["satiety_after"])
	assert_eq(pending["world"]["topology_id"], WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	assert_eq(pending["world"]["tiles"].size(), 19)
	assert_eq(pending["battles_fought"], source["battles_fought"], "arrival does not resolve a legacy automatic battle")
	assert_eq(pending["next_seed"], source["next_seed"])
	assert_eq(pending["next_attempt_seq"], source["next_attempt_seq"] + 1)
	assert_eq(pending["world_rng_cursors"], World.encode_rng_cursors(expected_rng.snapshot_cursors()))
	var active: Dictionary = pending["active_battle"]
	assert_eq(active["schema_version"], 4)
	assert_eq(active["source_admission_id"], World.RT_ORDINARY_SOURCE_ADMISSION_V3_ID)
	assert_eq(active["mapping_version"], 3)
	assert_eq(active["setup_snapshot"]["schema_version"], 2)
	assert_eq(active["content_hash"], active["setup_snapshot"]["materialized_content_hash"])
	assert_eq(active["trigger_id"], World.RT_ORDINARY_TRIGGER_ID)
	assert_eq(active["seed"], expected_seed)
	assert_eq(active["world_revision_hash"], World.rt_battle_world_revision_hash(pending))
	assert_eq(session.state["battle_id"], active["battle_id"])
	assert_eq(session.state["combat_tick"], 0)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), pending)
	var arrival_saved := false
	for name: String in ["save.1.json", "save.2.json"]:
		var path := TEST_DIR.path_join(name)
		if FileAccess.file_exists(path):
			var envelope_v: Variant = SaveManager.read_envelope(path)
			if envelope_v is Dictionary and StateHash.of(envelope_v["state"]) == StateHash.of(expected_arrival):
				arrival_saved = true
	assert_true(arrival_saved, "paid arrival was saved before realtime attempt allocation")
	var slots := _slots()
	var live_rng: RngService = main.call("_get_world_rng")
	var cursors := live_rng.snapshot_cursors()
	main.call("_on_move_requested", target)
	assert_push_error("实时切磋尚有待结算战斗")
	assert_eq(main.current_screen_id(), "rt_pending")
	assert_eq(main.game_state(), pending)
	assert_eq(_slots(), slots, "stale arrival intent cannot save, allocate or draw another seed")
	assert_eq(live_rng.snapshot_cursors(), cursors)


func test_explicit_historical_square_mass_grave_arrival_keeps_legacy_consumer() -> void:
	var target := "tile.qinghe.mass_grave"
	var source_v: Variant = Reducer.apply(World.new_game(43), [
		WorldDelta.from_dict({"target_path": "player_tile", "op": "set",
			"value": "tile.qinghe.abandoned_escort", "source_system": "fixture.initialization",
			"reason": "historical consumer fixture; no upgrade requested"}),
		WorldDelta.from_dict({"target_path": WorldDelta.join_segments(["world", "tiles", target, "bandit_activity"]),
			"op": "set", "value": 10000, "source_system": "fixture.initialization",
			"reason": "guaranteed historical arrival encounter fixture"})])
	assert_true(source_v is Dictionary)
	if not source_v is Dictionary:
		return
	var source: Dictionary = source_v
	assert_true(SaveManager.save(TEST_DIR, source))
	var main := _boot()
	main.set("_state", source.duplicate(true))
	main.set("_last_saved_state", source.duplicate(true))
	main.call("_goto_world")
	main.call("_on_move_requested", target)
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	assert_null(main.mounted_rt_session())
	assert_true(main.game_state()["active_battle"].is_empty())
	assert_eq(main.game_state()["player_tile"], target)
	assert_eq(main.game_state()["battles_fought"], source["battles_fought"] + 1)
	assert_eq(main.game_state()["world"]["tiles"].size(), 7)
	assert_false(main.game_state()["world"].has("topology_id"))
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), main.game_state())


func test_genuine_v13_hex_local_bamboo_engage_and_wild_engage_keep_the_legacy_writer() -> void:
	# The actual old writer's inventory/loadout is retained. Only initial locality
	# and a source-valid nearby body are fixtures; neither is a claimed journey.
	for action_id: String in ["engage", "wild_engage"]:
		_wipe_slots()
		var initial := _genuine_old_hex_source(BAMBOO_TILE, false)
		if initial.is_empty(): return
		var context := BambooField.compile()
		assert_not_null(context)
		if context == null: return
		var visit := BambooVisit.create(context, "spawn")
		var actor_id := "scout" if action_id == "engage" else "raider"
		var actor_body: Array = BambooVisit.project(context, visit)["actors"][actor_id]["body_subpx"]
		# Stand beside the real elapsed-zero patrol body, with clear point-feet.
		visit["player_body_subpx"] = [actor_body[0] + 4000, actor_body[1] + 30000]
		assert_true(BambooVisit.validate_snapshot(context, visit))
		var located := World.plan_set_bamboo_field_visit(initial, context, visit)
		assert_true(located.get("ok", false), str(located.get("diagnostic", "")))
		if not located.get("ok", false): return
		assert_true(SaveManager.save(TEST_DIR, located["candidate_state"]))
		var main := _boot()
		main.set_physics_process(false)
		main.call("_on_continue_requested")
		assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
		var field := main.current_screen() as SkeletonEncounterTileScreen
		assert_not_null(field)
		if field == null: return
		field.set_process(false)
		assert_true(field.bamboo_owned_exterior(), "V1 keeps the real source walking/reach owner")
		assert_true(field.interaction_available(action_id), "actual source patrol contact is available")
		assert_true(main.call("_bamboo_action_reachable", SkeletonEncounterTileCatalog.action_for(
			BAMBOO_TILE, action_id, SkeletonMain._encounter_source_tile(main.game_state()))))
		var before := main.game_state().duplicate(true)
		assert_true(LtInventory.is_valid(before[World.INVENTORY_KEY]))
		assert_false(before.has(World.MARTIAL_BUILD_KEY))
		assert_eq(before[World.INVENTORY_KEY], initial[World.INVENTORY_KEY], "Continue never adopts or replaces the old owned inventory")
		var expected := _old_bamboo_resolution(before)
		if expected.is_empty(): return
		main.call("_on_encounter_action_requested", action_id)
		_assert_old_bamboo_resolution(main, before, expected)
		var committed := main.game_state().duplicate(true)
		var slots := _slots()
		main.call("_on_encounter_action_requested", action_id)
		assert_push_error("encounter context 不成立")
		assert_eq(main.game_state(), committed, "replayed contact cannot settle a second report")
		assert_eq(_slots(), slots)
		main.free()


func test_genuine_v13_hex_paid_bamboo_ambush_keeps_the_legacy_report_and_exact_travel_save() -> void:
	var initial := _genuine_old_hex_source(World.WORLD_START_TILE, true)
	if initial.is_empty(): return
	# The genuine settled source has only20 satiety. This routing case explicitly
	# initializes a full travel budget; production cost/terminal guards stay live.
	var budgeted: Variant = Reducer.apply(initial, [WorldDelta.from_dict({
		"target_path": World.SATIETY_KEY, "op": "set", "value": SkeletonSurvivalTick.SATIETY_MAX,
		"source_system": "fixture.old_hex_bamboo", "reason": "initial travel budget, not a live recovery or waived cost"})])
	assert_true(budgeted is Dictionary and World.is_valid(budgeted))
	if not budgeted is Dictionary: return
	initial = budgeted
	assert_true(SaveManager.save(TEST_DIR, initial))
	var main := _boot()
	main.set_physics_process(false)
	main.call("_on_continue_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var before := main.game_state().duplicate(true)
	assert_true(LtInventory.is_valid(before[World.INVENTORY_KEY]))
	assert_false(before.has(World.MARTIAL_BUILD_KEY))
	assert_eq(before[World.INVENTORY_KEY], initial[World.INVENTORY_KEY])
	var offer := World.travel_offer(before, BAMBOO_TILE)
	assert_true(offer["allowed"])
	assert_false(offer["terminal_on_arrival"], "this encounter case must remain able after paying the real trip")
	assert_gt(offer["satiety_cost"], 0, "the initialized budget never bypasses actual travel consumption")
	assert_gt(offer["satiety_after"], 0)
	var rng := RngService.new(World.run_seed(before))
	rng.restore_cursors(World.decode_rng_cursors(before[World.RNG_CURSORS_KEY]))
	var move := World.move_to(before, BAMBOO_TILE, rng, QingheTownLayout.life_geometry())
	assert_eq(move["encounter"], BAMBOO_TRIGGER, "actual guaranteed hazard rolls the genuine table")
	assert_eq(move["state"]["player_tile"], BAMBOO_TILE)
	var arrival: Dictionary = move["state"].duplicate(true)
	arrival[World.RNG_CURSORS_KEY] = World.encode_rng_cursors(rng.snapshot_cursors())
	assert_eq(arrival[World.SATIETY_KEY], offer["satiety_after"])
	assert_true(World.can_act(arrival), "positive HP alone does not authorize an exhausted arrival to battle")
	var expected := _old_bamboo_resolution(arrival)
	if expected.is_empty(): return
	main.call("_on_move_requested", BAMBOO_TILE)
	_assert_old_bamboo_resolution(main, arrival, expected)
	assert_eq(main.game_state()["battles_fought"], before["battles_fought"] + 1)
	assert_eq(SaveManager.read_envelope(TEST_DIR.path_join("save.1.json"))["state"], arrival,
		"the complete paid arrival remains durable before legacy battle settlement")
	assert_false(main.game_state().has(World.BAMBOO_FIELD_VISIT_KEY),
		"a rolled V1 report needs no fabricated realtime field origin")
	assert_eq(main.game_state()[World.INVENTORY_KEY].get("equipped"), before[World.INVENTORY_KEY].get("equipped"))
	assert_eq(main.game_state()["player"]["loadout_id"], before["player"]["loadout_id"])


func test_downed_hex_field_forged_entry_preserves_world_save_and_rng() -> void:
	var state := World.new_hex_game(43)
	state["player_tile"] = "tile.qinghe.south_fields"
	state["player"]["stats"]["hp"] = 0
	assert_true(World.is_valid(state))
	assert_true(SaveManager.save(TEST_DIR, state))
	var main := _boot()
	main.call("_on_world_requested")
	var live := main.game_state().duplicate(true)
	var rng: RngService = main.call("_get_world_rng")
	var cursors := rng.snapshot_cursors()
	var slots := _slots()
	main.call("_on_encounter_enter_requested")
	assert_push_error("field entry is unavailable")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(main.game_state(), live)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(_slots(), slots)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), live)


func test_hex_cliff_forged_town_navigation_preserves_screen_world_save_and_rng() -> void:
	var source := World.new_hex_game(43)
	source["player_tile"] = QingheTownLayout.LIUXI_TEMPLATE_TILE_ID
	assert_true(World.is_valid(source))
	assert_true(SaveManager.save(TEST_DIR, source))
	var main := _boot()
	main.call("_on_world_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	var screen: Variant = main.get("_current")
	var rng: RngService = main.call("_get_world_rng")
	var cursors := rng.snapshot_cursors()
	var slots := _slots()
	main.call("_on_navigate_requested", SkeletonScreen.TOWN)
	assert_push_error("Town is not the current tile")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_same(main.get("_current"), screen, "refused navigation cannot replace the live field screen")
	assert_eq(main.game_state(), source)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(_slots(), slots)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), source)


func test_historical_square_cliff_town_adapter_navigation_remains_available() -> void:
	var source := World.new_game(43)
	source["player_tile"] = QingheTownLayout.LIUXI_TEMPLATE_TILE_ID
	assert_true(World.is_valid(source))
	assert_true(SaveManager.save(TEST_DIR, source))
	var main := _boot()
	# Deliberately retain the historical square consumer. This fixture tests its
	# navigation adapter, not the separate safe-load hex expansion transaction.
	main.set("_state", source.duplicate(true))
	main.set("_last_saved_state", source.duplicate(true))
	main.call("_goto_world")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	var rng: RngService = main.call("_get_world_rng")
	var cursors := rng.snapshot_cursors()
	var slots := _slots()
	main.call("_on_navigate_requested", SkeletonScreen.TOWN)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(main.game_state(), source)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(_slots(), slots)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), source)


func test_hex_continue_and_current_resume_mount_live_field_without_world_or_save_mutation() -> void:
	var state := World.new_hex_game(43)
	state["player_tile"] = "tile.qinghe.south_fields"
	assert_true(SaveManager.save(TEST_DIR, state))
	var slots := _slots()
	var main := _boot()
	main.call("_on_continue_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_true(main.current_screen() is SkeletonEncounterTileScreen)
	assert_eq(main.game_state(), state)
	assert_eq(_slots(), slots, "local entry does not rotate the authentic save")
	var rng: RngService = main.call("_get_world_rng")
	var cursors := rng.snapshot_cursors()
	main.call("_on_navigate_requested", SkeletonScreen.MENU)
	(main.current_screen().get_node("%World") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_eq(main.game_state(), state)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(_slots(), slots)


func test_normal_paid_hex_arrival_mounts_real_field_after_exact_source_travel() -> void:
	var source := World.new_hex_game(43)
	var target := "tile.qinghe.bamboo_road"
	# Initialization removes only this test's danger roll threshold. The move,
	# cost, discovery, reducer result and save below use the production route.
	source["world"]["tiles"][target]["bandit_activity"] = 0
	assert_true(World.is_valid(source))
	assert_true(SaveManager.save(TEST_DIR, source))
	var adopted := _expected_current_rich_town(source)
	if adopted.is_empty(): return
	var expected_rng := RngService.new(World.run_seed(adopted))
	expected_rng.restore_cursors(World.decode_rng_cursors(adopted["world_rng_cursors"]))
	var moved := World.move_to(adopted, target, expected_rng, QingheTownLayout.life_geometry())
	assert_eq(moved["encounter"], "")
	var arrival: Dictionary = moved["state"].duplicate(true)
	arrival["world_rng_cursors"] = World.encode_rng_cursors(expected_rng.snapshot_cursors())
	var context := BambooField.compile()
	assert_not_null(context)
	if context == null: return
	var visit := BambooVisit.create(context, "spawn")
	var entry := World.plan_set_bamboo_field_visit(arrival, context, visit)
	assert_true(entry.get("ok", false), str(entry.get("diagnostic")))
	if not entry.get("ok", false): return
	var expected: Dictionary = entry["candidate_state"]
	var main := _boot()
	main.call("_on_resume_current_world_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(main.game_state(), adopted, "supported-rich Town entry publishes only its public adoption before paid travel")
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), adopted)
	var slots_before_travel := _slots()
	main.call("_on_move_requested", target)
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_eq(main.game_state(), expected)
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), expected)
	assert_eq(SaveManager.read_envelope(TEST_DIR.path_join("save.1.json"))["state"], arrival,
		"the exact paid arrival is saved before adopting the owned field Visit")
	assert_eq(_slots()["save.2.json"], slots_before_travel["save.json"],
		"the Visit entry is one explicit second barrier, preserving the committed Town source")
	assert_eq(World.bamboo_field_visit(main.game_state()), visit)
	assert_eq(main.game_state()["battles_fought"], source["battles_fought"])
	assert_eq(main.game_state()["next_attempt_seq"], source["next_attempt_seq"])


func test_hex_atlas_forged_environment_actions_preserve_world_disk_rng_and_live_screen() -> void:
	var source := World.new_hex_game(43)
	source["player_tile"] = "tile.qinghe.ruined_temple"
	assert_true(SaveManager.save(TEST_DIR, source))
	var main := _boot()
	main.call("_on_world_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "explicit atlas API remains available")
	var screen := main.current_screen()
	var slots := _slots()
	var rng: RngService = main.call("_get_world_rng")
	var cursors := rng.snapshot_cursors()
	main.call("_on_scavenge_requested")
	assert_push_error("世界地图不执行环境行动")
	main.call("_on_boss_requested")
	assert_push_error("世界地图不执行环境行动")
	main.call("_on_crime_requested", "crime.test")
	assert_push_error("世界地图不执行环境行动")
	assert_same(main.current_screen(), screen)
	assert_eq(main.game_state(), source)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(_slots(), slots)


func test_explicit_field_atlas_round_trip_preserves_local_pose_without_persistence() -> void:
	var source := World.new_hex_game(43)
	source["player_tile"] = "tile.qinghe.south_fields"
	assert_true(SaveManager.save(TEST_DIR, source))
	var main := _boot()
	main.call("_on_resume_current_world_requested")
	var field := main.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(field)
	if field == null:
		return
	var initial := field.player_position()
	for direction: Vector2 in [Vector2.RIGHT, Vector2.DOWN, Vector2.LEFT, Vector2.UP]:
		if field.try_move(direction * 16.0):
			break
	var position := field.player_position()
	assert_ne(position, initial, "synthetic displacement uses the actual local movement/collision API")
	var area := field.local_area_id()
	var slots := _slots()
	var rng: RngService = main.call("_get_world_rng")
	var cursors := rng.snapshot_cursors()
	main.call("_on_encounter_exit_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	main.call("_on_encounter_enter_requested")
	var returned := main.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(returned)
	if returned != null:
		assert_eq(returned.player_position(), position)
		assert_eq(returned.local_area_id(), area)
	assert_eq(main.game_state(), source)
	assert_eq(_slots(), slots)
	assert_eq(rng.snapshot_cursors(), cursors)


func _press_current_town_hex(main: SkeletonMain) -> void:
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	var panel := main.current_screen().get_node("%WorldMapPanel") as Control
	var current: Button = null
	for child in panel.get_node("%Canvas").get_children():
		if child is Button and String(child.get_meta("hex_role", "")) == "current" \
				and String(child.get_meta("tile_id", "")) == QingheTownLayout.TILE_ID:
			current = child as Button
			break
	assert_not_null(current, "actual current-Town hex must remain enterable")
	if current != null:
		current.pressed.emit()


func test_town_atlas_current_hex_restores_valid_exterior_and_second_floor_without_writes() -> void:
	for current_rich: bool in [true, false]:
		_wipe_slots()
		if not current_rich:
			# Explicit historical InventoryV1 source; ordinary Continue still owns
			# its three legacy adoptions, never the new rich injury writer.
			assert_true(SaveManager.save(TEST_DIR, _progressed_legacy(), 11))
		var main := _boot()
		if current_rich:
			main.call("_on_new_game_requested")
		else:
			main.call("_on_continue_requested")
		var cloth := QingheTownLayout.building("qinghe.yunshang_cloth")
		# Initialized locality fixtures, not a claimed walk across the expanded Town.
		# Both are admitted only through the actual Town collision/projection seam.
		for fixture: Dictionary in [
			{"site_id": QingheTownLayout.SITE_STREET, "floor_id": QingheTownLayout.FLOOR_EXTERIOR,
				"player_position": Vector2(1944, 360), "transition": "none", "facing_row": 2},
			{"site_id": String(cloth["id"]), "floor_id": QingheTownLayout.FLOOR_2,
				"player_position": QingheTownLayout.stair_zone(cloth).get_center(),
				"transition": "stairs_up", "facing_row": 3},
		]:
			var town := main.current_screen() as SkeletonQingheTownScreen
			assert_not_null(town)
			if town == null:
				return
			var initialized := town.navigation_snapshot()
			initialized.merge(fixture, true)
			assert_true(town.restore_navigation(initialized), "fixture must be legal on its actual plane")
			assert_ne(initialized["player_position"],
				QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL))
			var shift := InputEventKey.new()
			shift.keycode = KEY_SHIFT
			shift.pressed = true
			town.call("_input", shift)
			assert_true(bool(town.motion_snapshot()["run_requested"]), "precondition: real local run latch is held")
			var before := main.game_state().duplicate(true)
			var committed: Dictionary = (main.get("_last_saved_state") as Dictionary).duplicate(true)
			assert_eq(committed, before)
			var expected_world := before.duplicate(true)
			if current_rich:
				var pose_plan := World.plan_set_player_local_pose(before, QingheTownLayout.life_geometry(), town.current_civilian_act_bookmark())
				assert_true(pose_plan.get("ok", false), str(pose_plan.get("diagnostic", "")))
				if not pose_plan.get("ok", false): return
				expected_world = pose_plan["candidate_state"]
				assert_ne(expected_world, before, "fixture moved the canonical Town7 bookmark")
			else:
				assert_eq(before["qinghe_town"]["schema_version"], 3)
				assert_false(before.has(World.RESIDENT_RESOURCES_KEY))
			var slots := _slots()
			var rng := main.call("_get_world_rng") as RngService
			var cursors := rng.snapshot_cursors()
			var expected := town.navigation_snapshot()
			var dock := (town.get("_hud_layer") as CanvasLayer).get_node("PersistentDock") as Control
			(dock.get_node("AtlasButton") as Button).pressed.emit()
			assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
			assert_eq(main.get("_town_navigation"), expected)
			assert_false(bool(town.get("_run_keyboard_held")), "leaving settles held run before detach")
			assert_eq(main.game_state(), expected_world, "Atlas exit commits exactly the public current-source pose, or nothing for legacyV1")
			assert_eq(main.get("_last_saved_state"), expected_world)
			assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), expected_world)
			var slots_after_exit := _slots()
			if current_rich:
				assert_eq(slots_after_exit["save.1.json"], slots["save.json"], "actual moved pose rotates exactly once")
				assert_eq(slots_after_exit["save.2.json"], slots["save.1.json"], "there is no second exit commit")
			else:
				assert_eq(slots_after_exit, slots, "historicalV1 local movement remains presentation-only with zero writes")
			assert_eq(rng.snapshot_cursors(), cursors)
			_press_current_town_hex(main)
			assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
			var restored := main.current_screen() as SkeletonQingheTownScreen
			assert_not_null(restored)
			if restored == null:
				return
			assert_eq(restored.navigation_snapshot(), expected, "exact position/site/floor/transition/facing return")
			assert_eq(restored.location_projection()["site_id"], fixture["site_id"])
			assert_eq(restored.location_projection()["floor_id"], fixture["floor_id"])
			assert_false(bool(restored.motion_snapshot()["run_requested"]))
			assert_false(bool(restored.motion_snapshot()["moving"]))
			assert_eq(int(restored.motion_snapshot()["frame"]), 0)
			assert_null(restored.call("_top_modal"), "no detail, danger or journal layer is restored")
			assert_same(restored.get_viewport().gui_get_focus_owner(), restored.get("_menu"))
			assert_true((main.get("_town_navigation") as Dictionary).is_empty(), "atlas return cache is consumed")
			assert_eq(main.game_state(), expected_world)
			assert_eq(main.get("_last_saved_state"), expected_world)
			assert_eq(rng.snapshot_cursors(), cursors)
			assert_eq(_slots(), slots_after_exit, "current-hex return cannot write or rotate the saved pose again")
		main.free()


func test_town_navigation_refuses_foreign_invalid_or_blocked_pose_without_touching_live_context() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	var town := main.current_screen() as SkeletonQingheTownScreen
	var valid := town.navigation_snapshot()
	var context := town.location_projection()
	var before := main.game_state().duplicate(true)
	var slots := _slots()
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	for change: Dictionary in [
		{"tile_id": QingheTownLayout.LIUXI_TEMPLATE_TILE_ID},
		{"site_id": "unknown_site"}, {"floor_id": QingheTownLayout.FLOOR_2},
		{"player_position": Vector2(INF, 0)}, {"player_position": Vector2(1e30, 1e30)},
		{"player_position": QingheTownLayout.cell_center(Vector2i.ZERO)},
		{"player_position": [40, 456]}, {"transition": "stairs_up"},
		{"facing_row": 4}, {"facing_row": 1.0}, {"restore_modal": true},
	]:
		var invalid := valid.duplicate(true)
		invalid.merge(change, true)
		assert_false(town.restore_navigation(invalid), str(change))
		assert_eq(town.navigation_snapshot(), valid)
		assert_eq(town.location_projection(), context)
		assert_eq(main.game_state(), before)
		assert_eq(rng.snapshot_cursors(), cursors)
		assert_eq(_slots(), slots)
	var incomplete := valid.duplicate(true)
	incomplete.erase("player_position")
	assert_false(town.restore_navigation(incomplete))
	town.call("_open_journal_from_button")
	assert_true(town.navigation_snapshot().is_empty(), "a modal cannot be exported as atlas navigation")
	assert_false(town.restore_navigation(valid), "restoration cannot dismiss a live modal")
	assert_true((town.get("_journal") as SkeletonQingheJournal).visible)
	((town.get("_hud_layer") as CanvasLayer).get_node("PersistentDock/AtlasButton") as Button).pressed.emit()
	assert_same(main.current_screen(), town, "modal blocks the actual atlas button")
	town.call("_close_journal")
	assert_eq(town.navigation_snapshot(), valid)
	assert_eq(main.game_state(), before)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(_slots(), slots)


func test_town_atlas_cache_clears_on_cold_continue_new_game_and_paid_departure() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	for reset: String in ["continue", "new_game", "paid_departure"]:
		var town := main.current_screen() as SkeletonQingheTownScreen
		assert_not_null(town)
		if town == null:
			return
		var far := town.navigation_snapshot()
		far["player_position"] = Vector2(1944, 360)
		assert_true(town.restore_navigation(far))
		((town.get("_hud_layer") as CanvasLayer).get_node("PersistentDock/AtlasButton") as Button).pressed.emit()
		assert_false((main.get("_town_navigation") as Dictionary).is_empty())
		if reset == "continue":
			var before := main.game_state().duplicate(true)
			var slots := _slots()
			main.call("_on_continue_requested")
			assert_eq(main.game_state(), before)
			assert_eq(_slots(), slots, "ordinary cold Continue remains a read-only adoption")
		elif reset == "new_game":
			main.call("_on_new_game_requested")
		else:
			main.call("_on_move_requested", "tile.qinghe.south_fields")
			assert_eq(String(main.game_state()["player_tile"]), "tile.qinghe.south_fields")
			assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
		assert_true((main.get("_town_navigation") as Dictionary).is_empty(), reset)
		if reset != "paid_departure":
			assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
			var reset_town := main.current_screen() as SkeletonQingheTownScreen
			if reset == "continue":
				var saved: Dictionary = main.game_state()["qinghe_town"]["player_local_pose"]
				assert_eq(reset_town.current_civilian_act_bookmark(), saved, "cold Continue restores the actual canonical bookmark after transient cache clears")
				assert_eq(reset_town.navigation_snapshot()["player_position"],
					Vector2(float(saved["player_position_milli"][0]) / 1000.0, float(saved["player_position_milli"][1]) / 1000.0))
			else:
				assert_eq(reset_town.navigation_snapshot()["player_position"],
					QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL))


## Preserve the genuine old envelope on read, then explicitly initialize only
## this component test's locality/hazard before Main owns the resulting source.
func _genuine_old_hex_source(tile_id: String, guaranteed_ambush: bool) -> Dictionary:
	assert_eq(FileAccess.get_sha256(OLD_HEX_FIXTURE), OLD_HEX_FIXTURE_SHA)
	var bytes := FileAccess.get_file_as_bytes(OLD_HEX_FIXTURE)
	assert_eq(DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(TEST_DIR)), OK)
	var file := FileAccess.open(TEST_DIR.path_join("save.json"), FileAccess.WRITE)
	assert_not_null(file)
	if file == null: return {}
	file.store_buffer(bytes)
	file.close()
	var original: Dictionary = SaveManager.read_envelope(OLD_HEX_FIXTURE)
	assert_eq(original["save_version"], 13)
	var loaded: Variant = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_true(loaded is Dictionary)
	if not loaded is Dictionary: return {}
	assert_eq(loaded, original["state"], "historical migration preserves its admitted source exactly")
	assert_eq(FileAccess.get_file_as_bytes(TEST_DIR.path_join("save.json")), bytes,
		"loading does not replace the genuine v13 envelope")
	assert_eq(loaded["world"]["topology_id"], WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	assert_true(LtInventory.is_valid(loaded[World.INVENTORY_KEY]))
	assert_false(loaded.has(World.MARTIAL_BUILD_KEY))
	var placed: Variant = Reducer.apply(loaded, [
		WorldDelta.from_dict({"target_path": "player_tile", "op": "set", "value": tile_id,
			"source_system": "fixture.old_hex_bamboo", "reason": "explicit initial locality, not a claimed walk"}),
		WorldDelta.from_dict({"target_path": WorldDelta.join_segments(["world", "tiles", BAMBOO_TILE, "bandit_activity"]),
			"op": "set", "value": 10000 if guaranteed_ambush else 0,
			"source_system": "fixture.old_hex_bamboo", "reason": "isolate actual arrival table routing"})])
	assert_true(placed is Dictionary and World.is_valid(placed))
	assert_eq(FileAccess.get_sha256(OLD_HEX_FIXTURE), OLD_HEX_FIXTURE_SHA)
	return placed if placed is Dictionary else {}


## Independent real legacy simulation/loot/reducer oracle, without Main routing
## or a proposed report/result. RNG begins from the source's actual saved cursors.
func _old_bamboo_resolution(before: Dictionary) -> Dictionary:
	var setup := SkeletonMain.world_battle_setup(BAMBOO_TRIGGER, before, World.load_item_defs())
	assert_not_null(setup)
	if setup == null: return {}
	var report := BattleSim.resolve(setup, World.next_seed(before))
	assert_true(report.get("result", "") in ["win", "lose"])
	assert_false((report.get("outcome", {}) as Dictionary).is_empty())
	var tables := World.load_loot_tables()
	var table_id := World.battle_spoils_table_id(BAMBOO_TRIGGER)
	assert_true(tables.has(table_id))
	if not tables.has(table_id): return {}
	var rng := RngService.new(World.run_seed(before))
	rng.restore_cursors(World.decode_rng_cursors(before[World.RNG_CURSORS_KEY]))
	var spoils := World.battle_spoils(before, BAMBOO_TRIGGER, report["result"], tables[table_id], rng)
	var after := World.advance_after_battle(spoils["state"], report["outcome"])
	after[World.RNG_CURSORS_KEY] = World.encode_rng_cursors(rng.snapshot_cursors())
	assert_true(World.is_valid(after))
	return {"state": after, "report": report}


func _assert_old_bamboo_resolution(main: SkeletonMain, before: Dictionary, expected: Dictionary) -> void:
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	assert_null(main.mounted_rt_session(), "V1 compatibility never creates a realtime attempt")
	var screen := main.current_screen() as SkeletonBattleScreen
	assert_not_null(screen)
	if screen == null: return
	assert_eq(screen.get("_report"), expected["report"], "the screen plays the genuine independently resolved report")
	assert_eq(main.game_state(), expected["state"], "exact report, legacy loot and RNG consequences commit together")
	assert_true(main.game_state()[World.ACTIVE_BATTLE_KEY].is_empty())
	assert_eq(main.game_state()[World.NEXT_ATTEMPT_SEQ_KEY], before[World.NEXT_ATTEMPT_SEQ_KEY])
	assert_eq(main.game_state()[World.SETTLEMENT_RECEIPTS_KEY], before[World.SETTLEMENT_RECEIPTS_KEY])
	assert_eq(main.game_state()["battles_fought"], before["battles_fought"] + 1)
	assert_eq(main.game_state()["next_seed"], before["next_seed"] + 1)
	assert_true(LtInventory.is_valid(main.game_state()[World.INVENTORY_KEY]))
	assert_false(main.game_state().has(World.MARTIAL_BUILD_KEY), "a historical preset is never involuntarily remapped")
	assert_eq(SaveManager.load_latest(TEST_DIR, World.save_state_migrations()), expected["state"])
	var slots := _slots()
	screen.call("_render")
	screen.call("_render")
	assert_eq(main.game_state(), expected["state"], "report rendering cannot repeat settlement")
	assert_eq(_slots(), slots)


func _progressed_legacy() -> Dictionary:
	var state := World.new_game(43)
	state["current_day"] = 17
	state["player"]["stats"]["hp"] = 93
	state["player"]["current_qi"] = 37
	state["coin"] = 211
	state["satiety"] = 77
	state["world_rng_cursors"] = {"world": "9223372036854775807", "loot": "-1948403"}
	state["world"]["tiles"]["tile.qinghe.town"]["resource_pools"]["grain"] = 41
	state["next_attempt_seq"] = 2
	state["settlement_receipts"]["rt.battle.synthetic.000001"] = {
		"schema_version": 1, "battle_id": "rt.battle.synthetic.000001", "attempt_seq": 1,
		"outcome_hash": "a".repeat(64), "settlement_policy_version": World.RT_SPARRING_POLICY_ID,
		"receipt_payload": {"fixture": "structural historical receipt; no outcome claim"}}
	return state


func _boot() -> SkeletonMain:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_DIR)
	main.set_run_seed(43)
	add_child_autofree(main)
	return main


func _slots() -> Dictionary:
	var bytes: Dictionary = {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path := TEST_DIR.path_join(name)
		bytes[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else PackedByteArray()
	return bytes


func _wipe_slots() -> void:
	var path := ProjectSettings.globalize_path(TEST_DIR)
	if not path.replace("\\", "/").ends_with("/test_main_hex_region"):
		return
	var directory := DirAccess.open(path)
	if directory == null:
		return
	for filename: String in directory.get_files():
		directory.remove(filename)
	DirAccess.remove_absolute(path)


func _expected_current_rich_town(world: Dictionary) -> Dictionary:
	# Derive the ordinary supported-rich Town entry through public owner plans.
	# This is detached setup; it does not alter old pending/source fixtures.
	var cell := QingheTownLayout.EXTERIOR_SPAWN_CELL
	var pose: Dictionary = world.get("qinghe_town", {}).get("player_local_pose", {
		"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
		"site_id": QingheTownLayout.SITE_STREET, "floor_id": QingheTownLayout.FLOOR_EXTERIOR,
		"player_position_milli": [(cell.x * 16 + 8) * 1000, (cell.y * 16 + 8) * 1000],
		"transition": "none", "facing_row": 3}).duplicate(true)
	var response: Dictionary = World.plan_enable_civil_response(world, QingheTownLayout.life_geometry(), pose)
	assert_true(response.get("ok", false), str(response.get("diagnostic", "")))
	if not response.get("ok", false): return {}
	var located: Dictionary = World.plan_set_player_local_pose(response["candidate_state"], QingheTownLayout.life_geometry(), pose)
	assert_true(located.get("ok", false), str(located.get("diagnostic", "")))
	if not located.get("ok", false): return {}
	var pursuit: Dictionary = World.plan_enable_civil_pursuit(located["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic", "")))
	if not pursuit.get("ok", false): return {}
	var lu: Dictionary = World.plan_enable_lu_qing_companion(pursuit["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(lu.get("ok", false), str(lu.get("diagnostic", "")))
	if not lu.get("ok", false): return {}
	var injury: Dictionary = World.plan_enable_resident_injury(lu["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(injury.get("ok", false), str(injury.get("diagnostic", "")))
	return injury.get("candidate_state", {})
