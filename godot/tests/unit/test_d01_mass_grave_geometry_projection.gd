extends GutTest

const D01Geometry = preload("res://game/battle/d01_mass_grave_geometry_projection.gd")
const Readiness = preload("res://game/battle/d01_encounter_readiness.gd")


func test_authored_center_throat_projects_exact_source_opening_and_path() -> void:
	var world := _mass_grave_state()
	var setup := _live_setup(world)
	var source := BattleAssembler.load_arena(Readiness.TOPOLOGY_ID)
	var authored := BattleAssembler.load_arena(D01Geometry.AUTHORED_TOPOLOGY_ID)
	assert_not_null(setup)
	assert_not_null(source)
	assert_not_null(authored)
	if setup == null or source == null or authored == null:
		return
	assert_eq(source.schema_version, TacticalMapSpec.LEGACY_SCHEMA_VERSION,
		"the world encounter retains its schema-1 arena")
	assert_eq(authored.schema_version, TacticalMapSpec.SCHEMA_VERSION)
	var projected: Dictionary = D01Geometry.project(setup, source, authored)
	assert_true(projected.get("ok", false), str(projected.get("reason", "")))
	if not projected.get("ok", false):
		return
	assert_eq(projected["board"]["terrain"], ["...", "...", "#.#", "...", "...", "..."])
	assert_eq(projected["board"]["actor_cells"],
		{"player": [1, 1], "robber_a": [0, 4], "robber_b": [2, 4]})
	assert_eq(projected["board"]["tile_metadata"],
		{"traversal_costs": [], "cover_cells": []})
	assert_ne(String(projected["authored_arena_hash"]), "")
	assert_ne(String(projected["projection_hash"]), "")
	var player_portal := {"zone": "player_line", "cell": [1, 2]}
	var enemy_portal := {"zone": "enemy_line", "cell": [1, 0]}
	assert_true(authored.positions_adjacent(player_portal, enemy_portal))
	assert_eq(authored.movement_cost({"zone": "player_line", "cell": [0, 2]}), -1)
	assert_eq(authored.movement_cost({"zone": "player_line", "cell": [2, 2]}), -1)
	var route: Dictionary = authored.best_path(
		{"zone": "player_line", "cell": [1, 1]},
		[{"zone": "enemy_line", "cell": [0, 1]}])
	assert_false(route.is_empty())
	if not route.is_empty():
		assert_true((route["positions"] as Array).has(player_portal))
		assert_true((route["positions"] as Array).has(enemy_portal))
		assert_eq(authored.path_cost(route["positions"]), route["total_cost"])
	var second: Dictionary = D01Geometry.project(setup, source, authored)
	assert_eq(second.get("projection_hash", ""), projected["projection_hash"])


func test_projection_refuses_authored_portal_marker_and_band_drift() -> void:
	var world := _mass_grave_state()
	var setup := _live_setup(world)
	var source := BattleAssembler.load_arena(Readiness.TOPOLOGY_ID)
	var authored := BattleAssembler.load_arena(D01Geometry.AUTHORED_TOPOLOGY_ID)
	assert_not_null(setup)
	assert_not_null(source)
	assert_not_null(authored)
	if setup == null or source == null or authored == null:
		return
	var marker_data: Dictionary = authored.to_dict().duplicate(true)
	marker_data["obstacles"][0]["cell"] = [0, 1]
	var marker_drift := TacticalMapSpec.from_dict(marker_data)
	assert_not_null(marker_drift)
	if marker_drift != null:
		assert_false(D01Geometry.project(setup, source, marker_drift)["ok"])
	var band_data: Dictionary = authored.to_dict().duplicate(true)
	band_data["deployment_bands"][0]["positions"][0]["cell"] = [0, 0]
	var band_drift := TacticalMapSpec.from_dict(band_data)
	assert_not_null(band_drift)
	if band_drift != null:
		assert_false(D01Geometry.project(setup, source, band_drift)["ok"])
	var portal_data: Dictionary = authored.to_dict().duplicate(true)
	portal_data["contact_edges"][0]["portals"][0]["a_cell"] = [0, 0]
	portal_data["contact_edges"][0]["portals"][0]["b_cell"] = [0, 2]
	portal_data["obstacles"][0]["cell"] = [0, 1]
	var portal_drift := TacticalMapSpec.from_dict(portal_data)
	assert_not_null(portal_drift)
	if portal_drift != null:
		assert_false(D01Geometry.project(setup, source, portal_drift)["ok"])


func test_projection_refuses_source_graph_actor_and_identity_drift() -> void:
	var world := _mass_grave_state()
	var setup := _live_setup(world)
	var source := BattleAssembler.load_arena(Readiness.TOPOLOGY_ID)
	var authored := BattleAssembler.load_arena(D01Geometry.AUTHORED_TOPOLOGY_ID)
	assert_not_null(setup)
	assert_not_null(source)
	assert_not_null(authored)
	if setup == null or source == null or authored == null:
		return
	var source_data: Dictionary = source.to_dict().duplicate(true)
	source_data["enemy_max_onfield"] = 2
	var source_drift := TacticalMapSpec.from_dict(source_data)
	assert_not_null(source_drift)
	if source_drift != null:
		assert_false(D01Geometry.project(setup, source_drift, authored)["ok"])
	var setup_data: Dictionary = setup.to_dict().duplicate(true)
	setup_data["units"][1]["cell"] = [1, 1]
	var actor_drift := EncounterSetup.from_dict(setup_data)
	assert_not_null(actor_drift)
	if actor_drift != null:
		assert_false(D01Geometry.project(actor_drift, source, authored)["ok"])
	assert_false(D01Geometry.project(setup, source, null)["ok"])
	assert_false(D01Geometry.project(setup, authored, authored)["ok"])


func _mass_grave_state() -> Dictionary:
	var state := SkeletonGameState.new_game(27)
	state["player_tile"] = Readiness.TILE_ID
	return state


func _live_setup(world: Dictionary) -> EncounterSetup:
	return SkeletonMain.world_battle_setup(Readiness.TRIGGER_ID, world,
		SkeletonGameState.load_item_defs())
