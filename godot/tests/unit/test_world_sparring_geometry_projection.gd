extends GutTest
## The approved B01 cells are a separate RT source; the legacy duel stays v1.

const Geometry = preload("res://game/battle/world_sparring_geometry_projection.gd")
const CandidateFactory = preload("res://game/battle/world_sparring_candidate_factory.gd")
const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const BASELINE_SCENARIO := "rt.scenario.b01_world_duel_baseline_timing"


func test_authored_three_portal_projection_preserves_legacy_source_and_world() -> void:
	var world := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var before := StateHash.of(world)
	var item_defs := SkeletonGameState.load_item_defs()
	var setup := SkeletonMain.menu_battle_setup(world, item_defs)
	var legacy := BattleAssembler.load_arena(Geometry.SOURCE_TOPOLOGY_ID)
	var authored := BattleAssembler.load_arena(Geometry.AUTHORED_TOPOLOGY_ID)
	assert_not_null(setup)
	assert_not_null(legacy)
	assert_not_null(authored)
	if setup == null or legacy == null or authored == null:
		return
	assert_eq(legacy.schema_version, 1)
	assert_eq(authored.schema_version, 2)
	var geometry := Geometry.project(setup, legacy, authored)
	assert_true(bool(geometry.get("ok", false)), String(geometry.get("reason", "")))
	if not bool(geometry.get("ok", false)):
		return
	assert_eq(geometry["source_encounter_hash"], StateHash.of(setup.to_dict()))
	assert_eq(geometry["source_arena_hash"], StateHash.of(legacy.to_dict()))
	assert_eq(geometry["authored_arena_hash"], StateHash.of(authored.to_dict()))
	var board: Dictionary = geometry["board"]
	assert_eq(board["terrain"], ["#..", "E..", "#.."])
	assert_eq(board["tile_metadata"]["traversal_costs"], [
		{"cell": [1, 0], "cost": 2}, {"cell": [1, 2], "cost": 2}])
	assert_eq(board["actor_cells"], {"player": [0, 1], "rival": [2, 1]})
	assert_eq(StateHash.of(world), before)

	var drifted_data := authored.to_dict()
	drifted_data["obstacles"][0]["move_cost"] = 3
	var drifted := TacticalMapSpec.from_dict(drifted_data)
	assert_not_null(drifted)
	if drifted != null:
		assert_false(bool(Geometry.project(setup, legacy, drifted).get("ok", false)),
			"an unreviewed cost change must not inherit this geometry policy")


func test_detached_duel_consumes_source_pinned_costs_without_opening_world_entry() -> void:
	var world := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var world_hash := StateHash.of(world)
	var item_defs := SkeletonGameState.load_item_defs()
	var setup := SkeletonMain.menu_battle_setup(world, item_defs)
	var legacy := BattleAssembler.load_arena(Geometry.SOURCE_TOPOLOGY_ID)
	var authored := BattleAssembler.load_arena(Geometry.AUTHORED_TOPOLOGY_ID)
	assert_not_null(setup)
	assert_not_null(legacy)
	assert_not_null(authored)
	if setup == null or legacy == null or authored == null:
		return
	var inspection := WorldSparringPreflightService.inspect_duel(world, setup,
		BattleAssembler.load_libs(), item_defs)
	assert_false(bool(inspection.get("ok", true)), "production mapping remains held")
	var preview: Dictionary = inspection.get("setup_preview", {})
	assert_eq(String(preview.get("geometry_projection", {}).get("authored_arena_hash", "")),
		StateHash.of(authored.to_dict()))
	for reason_value: Variant in inspection.get("reasons", []):
		if typeof(reason_value) == TYPE_DICTIONARY:
			assert_ne(String((reason_value as Dictionary).get("code", "")),
				"unmapped_world_topology", "the authored B01 geometry passes live preflight")
	var unbound := CandidateFactory.begin(inspection, BASELINE_SCENARIO,
		"rt.battle.b01_authored_geometry_unbound", 71000)
	assert_false(bool(unbound.get("ok", true)),
		"the old detached path cannot silently omit a preflight geometry pin")
	var begun := CandidateFactory.begin_with_geometry(inspection, BASELINE_SCENARIO,
		"rt.battle.b01_authored_geometry_detached", setup, legacy, authored, 71000)
	assert_true(bool(begun.get("ok", false)), String(begun.get("reason", "")))
	if not bool(begun.get("ok", false)):
		return
	assert_true(bool(begun["candidate_only"]))
	assert_false(bool(begun["world_entry_allowed"]))
	var board: Dictionary = begun["state"]["board"]
	assert_eq(board["terrain"], ["#..", "E..", "#.."])
	assert_eq(GridRules.movement_cost(board, [1, 0]), 2)
	assert_eq(GridRules.movement_cost(board, [1, 1]), 1)
	assert_eq(GridRules.movement_cost(board, [1, 2]), 2)
	assert_eq([begun["state"]["actors"]["world_player"]["cell_x"],
		begun["state"]["actors"]["world_player"]["cell_y"]], [0, 1])
	assert_eq([begun["state"]["actors"]["rival"]["cell_x"],
		begun["state"]["actors"]["rival"]["cell_y"]], [2, 1])
	assert_eq(begun["setup_snapshot"]["geometry_projection"]["authored_arena_hash"],
		StateHash.of(authored.to_dict()))
	assert_eq(StateHash.of(world), world_hash)

	var altered := inspection.duplicate(true)
	altered["setup_preview"]["source_encounter_hash"] = "0".repeat(64)
	altered["setup_hash"] = StateHash.of(altered["setup_preview"])
	var refused := CandidateFactory.begin_with_geometry(altered, BASELINE_SCENARIO,
		"rt.battle.b01_authored_geometry_refused", setup, legacy, authored, 71000)
	assert_false(bool(refused.get("ok", true)), "a mismatched live source pin cannot start the detached duel")
	var unpinned := inspection.duplicate(true)
	unpinned["setup_preview"].erase("geometry_projection")
	unpinned["setup_hash"] = StateHash.of(unpinned["setup_preview"])
	var missing_pin := CandidateFactory.begin_with_geometry(unpinned, BASELINE_SCENARIO,
		"rt.battle.b01_authored_geometry_unpinned", setup, legacy, authored, 71000)
	assert_false(bool(missing_pin.get("ok", true)),
		"an inspection that never pinned either arena cannot attach geometry later")
