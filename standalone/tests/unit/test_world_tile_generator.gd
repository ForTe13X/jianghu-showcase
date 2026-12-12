extends GutTest

const GENERATOR := preload("res://labs/skeleton_lab/screens/world_tile_generator.gd")
const DIVE_SCENE := preload("res://labs/skeleton_lab/screens/world_tile_dive_panel.tscn")


func test_every_atomic_world_cell_has_one_stable_unique_profile() -> void:
	var signatures: Dictionary = {}
	for y in GENERATOR.WORLD_SIZE.y:
		for x in GENERATOR.WORLD_SIZE.x:
			var world_cell := Vector2i(x, y)
			var first: Dictionary = GENERATOR.profile(world_cell)
			assert_eq(first.keys(), Array(GENERATOR.PROFILE_KEYS))
			assert_eq(first, GENERATOR.profile(world_cell))
			assert_eq(first["cell"], world_cell)
			signatures[int(first["signature"])] = true
	assert_eq(signatures.size(), GENERATOR.WORLD_SIZE.x * GENERATOR.WORLD_SIZE.y,
		"every atomic tile needs its own deterministic signature")


func test_local_submaps_are_dense_deterministic_and_carry_requested_layers() -> void:
	var world_cell := Vector2i(52, 18)
	var tile_profile: Dictionary = GENERATOR.profile(world_cell)
	var terrain_seen: Dictionary = {}
	var objects_seen: Dictionary = {}
	var npc_count := 0
	for y in GENERATOR.LOCAL_SIZE.y:
		for x in GENERATOR.LOCAL_SIZE.x:
			var local := Vector2i(x, y)
			var first: Dictionary = GENERATOR.local_cell(world_cell, local, tile_profile)
			assert_eq(first.keys(), Array(GENERATOR.CELL_KEYS))
			assert_eq(first, GENERATOR.local_cell(world_cell, local, tile_profile))
			terrain_seen[String(first["terrain"])] = true
			objects_seen[String(first["object"])] = true
			npc_count += int(String(first["npc_role"]) != "none")
	assert_gt(terrain_seen.size(), 1, "the local map must layer roads or water over its biome")
	assert_true(objects_seen.has("building"))
	assert_gt(npc_count, 0)


func test_global_coordinate_split_is_seamless_across_atomic_boundaries() -> void:
	var left: Dictionary = GENERATOR.global_to_parts(Vector2i(75, 12))
	var right: Dictionary = GENERATOR.global_to_parts(Vector2i(76, 12))
	assert_eq(left, {"world": Vector2i(0, 0), "local": Vector2i(75, 12)})
	assert_eq(right, {"world": Vector2i(1, 0), "local": Vector2i(0, 12)})
	var above: Dictionary = GENERATOR.global_to_parts(Vector2i(8, 25))
	var below: Dictionary = GENERATOR.global_to_parts(Vector2i(8, 26))
	assert_eq(above["world"], Vector2i(0, 0))
	assert_eq(below["world"], Vector2i(0, 1))


func test_dive_panel_enters_pans_across_tiles_zooms_and_closes() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var dive := DIVE_SCENE.instantiate() as SkeletonWorldTileDivePanel
	viewport.add_child(dive)
	assert_true(dive.present(Vector2i(52, 18)))
	assert_true(dive.visible)
	assert_eq(dive.current_world_cell(), Vector2i(52, 18))
	dive.pan_local(Vector2i(GENERATOR.LOCAL_SIZE.x, 0))
	assert_eq(dive.current_world_cell(), Vector2i(53, 18))
	watch_signals(dive)
	dive.close()
	assert_false(dive.visible)
	assert_signal_emitted(dive, "closed")


func test_bamboo_dive_uses_its_authored_forest_cue_and_route_overview() -> void:
	var cell := GENERATOR.BAMBOO_WORLD_CELL
	var profile: Dictionary = GENERATOR.profile(cell)
	assert_eq(profile["biome"], "forest")
	assert_eq(profile["building_style"], "timber")
	assert_eq(profile["signature"], GENERATOR.profile(cell)["signature"])
	var dive := DIVE_SCENE.instantiate() as SkeletonWorldTileDivePanel
	add_child_autofree(dive)
	assert_true(dive.present(cell))
	assert_true((dive.get_node("%TrailMap") as Control).visible)
	assert_eq((dive.get_node("%MetaLabel") as Label).text, "竹林古道 · 竹林双环")
	dive.pan_local(Vector2i(GENERATOR.LOCAL_SIZE.x, 0))
	assert_false((dive.get_node("%TrailMap") as Control).visible)


func test_generator_has_no_rng_state_save_or_scene_tree_dependency() -> void:
	var source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/screens/world_tile_generator.gd")
	for forbidden in ["RngService", "randi(", "randf(", "GameState", "Reducer", "SceneTree", "Node"]:
		assert_false(source.contains(forbidden), forbidden)


func test_outdoor_toolbox_is_authored_complete_and_profile_selected() -> void:
	var dive := DIVE_SCENE.instantiate() as SkeletonWorldTileDivePanel
	add_child_autofree(dive)
	assert_eq(dive.OUTDOOR_TOOLBOX.size(), 16)
	for texture in dive.OUTDOOR_TOOLBOX:
		assert_not_null(texture)
		assert_eq(texture.get_size(), Vector2(64, 64))
	var selections: Dictionary = {}
	for cell in [Vector2i(0, 0), Vector2i(11, 8), Vector2i(31, 17), Vector2i(52, 18)]:
		var profile: Dictionary = GENERATOR.profile(cell)
		var first := dive.toolbox_index_for_profile(profile)
		assert_eq(first, dive.toolbox_index_for_profile(profile))
		assert_between(first, 0, 15)
		selections[first] = true
	assert_gt(selections.size(), 1, "different geography should use more than one authored vignette")
