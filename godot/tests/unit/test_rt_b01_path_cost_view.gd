extends GutTest
## The authored B01 route costs must stay legible on the actual RT board.

const BOARD_VIEW_SCENE := preload("res://labs/combat_rt_lab/presentation/board_view.tscn")
const CandidateFactory = preload("res://game/battle/world_sparring_candidate_factory.gd")
const Geometry = preload("res://game/battle/world_sparring_geometry_projection.gd")
const SCENARIO_ID := "rt.scenario.b01_world_duel_baseline_timing"


func test_authored_path_costs_follow_scenario_and_live_state_without_mutation() -> void:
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
	var begun := CandidateFactory.begin_with_geometry(inspection, SCENARIO_ID,
		"rt.battle.b01_path_cost_view", setup, legacy, authored, 71000)
	assert_true(bool(begun.get("ok", false)), String(begun.get("reason", "")))
	if not bool(begun.get("ok", false)):
		return
	var state: Dictionary = begun["state"]
	var state_hash := StateHash.of(state)
	var expected := [{"cell": [1, 0], "cost": 2}, {"cell": [1, 2], "cost": 2}]
	assert_eq(state["board"]["tile_metadata"]["traversal_costs"], expected)

	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var view: RtBoardView = BOARD_VIEW_SCENE.instantiate() as RtBoardView
	viewport.add_child(view)
	await get_tree().process_frame
	view.canvas.compact = true
	view.canvas.qinghe_spar_art = true
	view.present_scenario(begun["setup_snapshot"]["scenario"])
	assert_eq(view.canvas.path_cost_facts, expected)
	assert_true(view.board_subtitle.text.contains("AMBER C2 = PATH COST"))
	view.present_battle(state)
	assert_eq(view.canvas.path_cost_facts, expected,
		"live board metadata keeps the same two source-authored cells")
	assert_true(view.board_subtitle.text.contains("AMBER C2 = PATH COST"))
	assert_eq(StateHash.of(state), state_hash, "presentation cannot edit RT facts")
	assert_eq(StateHash.of(world), world_hash, "presentation cannot edit world facts")

	var old_board := state.duplicate(true)
	old_board["board"]["tile_metadata"]["traversal_costs"].clear()
	view.present_battle(old_board)
	assert_true(view.canvas.path_cost_facts.is_empty(),
		"a later board without costs must not retain stale amber cues")
	assert_false(view.board_subtitle.text.contains("PATH COST"))
	assert_eq(view.board_subtitle.text,
		"%s     3 × 3 CELLS     OBJECTIVE: DEFEAT" % SCENARIO_ID,
		"a cost-free board keeps the original subtitle format")
	assert_eq(StateHash.of(state), state_hash)
	viewport.queue_free()
	await get_tree().process_frame
