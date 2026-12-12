extends GutTest
## The art-surround trial is detached and must retain the approved D01 cells.

const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const GeometryProjection = preload("res://game/battle/d01_mass_grave_geometry_projection.gd")
const CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/d01_mass_grave_surround_3x6_v1"
const SCENARIO_ID := "rt.scenario.d01_mass_grave_surround_3x6_trial_v1"
const SCENE_PATH := "res://labs/combat_rt_lab/demo/rt_d01_mass_grave_surround_3x6_detached.tscn"


func test_surround_trial_matches_authored_three_by_six_geometry() -> void:
	var content_value: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_true(content_value is Dictionary)
	if not (content_value is Dictionary):
		return
	var content: Dictionary = content_value
	var scenario_value: Variant = (content["scenarios"] as Dictionary).get(SCENARIO_ID)
	assert_true(scenario_value is RtScenarioDef)
	if not (scenario_value is RtScenarioDef):
		return
	var scenario: Dictionary = (scenario_value as RtScenarioDef).to_dict()
	assert_eq([scenario["width"], scenario["height"]], [3, 6])
	assert_eq(scenario["terrain"], GeometryProjection.TERRAIN)
	assert_eq(scenario["tile_metadata"], {"traversal_costs": [], "cover_cells": []})
	var starts := {}
	for unit_value: Variant in scenario["units"]:
		var unit: Dictionary = unit_value
		starts[String(unit["unit_id"])] = unit["cell"]
	assert_eq(starts, GeometryProjection.OPENING_GLOBAL)

	var arena := BattleAssembler.load_arena(GeometryProjection.AUTHORED_TOPOLOGY_ID)
	assert_not_null(arena)
	if arena == null:
		return
	var blocked_cells := []
	for obstacle_value: Variant in arena.obstacles:
		var obstacle: Dictionary = obstacle_value
		if obstacle["traversal"] == "blocked":
			blocked_cells.append(arena.global_cell({"zone": obstacle["zone"],
				"cell": obstacle["cell"]}))
	blocked_cells.sort()
	assert_eq(blocked_cells, [[0, 2], [2, 2]])
	assert_eq(arena.contact_edges[0]["portals"],
		[{"a_cell": [1, 0], "b_cell": [1, 2]}])

	var state_value: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.d01_surround_geometry_test", 2701)
	assert_true(state_value is Dictionary)
	if not (state_value is Dictionary):
		return
	var state: Dictionary = state_value
	assert_eq(state["board"]["terrain"], GeometryProjection.TERRAIN)
	assert_eq([state["actors"]["player"]["cell_x"],
		state["actors"]["player"]["cell_y"]], [1, 1])
	assert_eq([state["actors"]["robber_a"]["cell_x"],
		state["actors"]["robber_a"]["cell_y"]], [0, 4])
	assert_eq([state["actors"]["robber_b"]["cell_x"],
		state["actors"]["robber_b"]["cell_y"]], [2, 4])


func test_surround_wrapper_only_launches_the_detached_bundle() -> void:
	var scene_value: Variant = load(SCENE_PATH)
	assert_true(scene_value is PackedScene)
	if not (scene_value is PackedScene):
		return
	var session := (scene_value as PackedScene).instantiate() as RtBattleSession
	assert_not_null(session)
	if session == null:
		return
	assert_eq(session.scenario_id, SCENARIO_ID)
	assert_eq(session.content_directory, CONTENT_DIR)
	assert_eq(session.player_actor_id, "player")
	assert_eq(session.standalone_exit_scene_path, "")
	session.set_process(false)
	session.set_physics_process(false)
	add_child_autofree(session)
	await get_tree().process_frame
	assert_false(session.state.is_empty())
	assert_eq(session.state.get("board", {}).get("terrain", []),
		GeometryProjection.TERRAIN)
	assert_true(session.board_view.d01_mass_grave_surround_art_preview)
	assert_true(session.board_view.canvas.d01_mass_grave_surround_art_preview)
	assert_false(session.board_view.canvas.d01_mass_grave_wide_art_preview)
