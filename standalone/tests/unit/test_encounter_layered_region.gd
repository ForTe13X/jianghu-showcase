extends GutTest
## Normal-screen integration and authority checks. Renderer captures separately
## establish pixel appearance, depth readability and terrain-join acceptance.

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const TEST_SAVE_DIR := "user://test_encounter_layered_region_saves"
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const PRODUCTION_DIR := "res://labs/skeleton_lab/assets/bamboo_pass_v1/"
const FOOT_OFFSET := Vector2(12, 33)
const PAVILION_FOOT := Vector2(1166, 508)


func before_each() -> void:
	_wipe_test_saves()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_test_saves()


func _wipe_test_saves() -> void:
	var absolute_dir := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	if not DirAccess.dir_exists_absolute(absolute_dir):
		return
	var directory := DirAccess.open(absolute_dir)
	if directory == null:
		return
	for file_name in directory.get_files():
		directory.remove(file_name)
	DirAccess.remove_absolute(absolute_dir)


func _state_at(tile_id: String) -> Dictionary:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	if tile_id == SkeletonGameState.WORLD_START_TILE:
		return state
	return SkeletonGameState.move_to(
		state, tile_id, RngService.new(SkeletonGameState.run_seed(state)))["state"]


func _mount(tile_id: String) -> SkeletonEncounterTileScreen:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	screen.enter(SkeletonMain.encounter_context(_state_at(tile_id)))
	viewport.add_child(screen)
	return screen


func _view(screen: SkeletonEncounterTileScreen) -> SkeletonLegacyEncounterView:
	return screen.legacy_view()


func _region(screen: SkeletonEncounterTileScreen) -> Node2D:
	return _view(screen).get_node("%WorldRoot").get_node_or_null("LayeredBambooRegion") as Node2D


func _sprite(carrier: Node) -> Sprite2D:
	for child in carrier.get_children():
		if child is Sprite2D:
			return child as Sprite2D
	return null


func _prop_at(screen: SkeletonEncounterTileScreen, position: Vector2) -> TextureRect:
	for child in _view(screen).get_node("%PropLayer").get_children():
		var prop := child as TextureRect
		if prop != null and prop.position.is_equal_approx(position):
			return prop
	return null


func _proxy_at(depth: Node2D, foot: Vector2, texture: Texture2D) -> Sprite2D:
	for child in depth.get_children():
		var carrier := child as Node2D
		if carrier == null or not carrier.position.is_equal_approx(foot):
			continue
		var view := _sprite(carrier)
		if view != null and view.texture == texture:
			return view
	return null

func _walk_native_to(screen: SkeletonEncounterTileScreen, target_foot: Vector2) -> bool:
	var native := screen.get("_native_view") as SkeletonBambooMovementPreview
	var player := native.get_node("BambooPass/Props/PlayerActor") as SkeletonPlayerActor
	var step_size := 8
	var offset := Vector2(2, 3)
	var world := Vector2(2048, 1152)
	var start_cell := Vector2i(roundi((player.global_position.x - offset.x) / step_size),
		roundi((player.global_position.y - offset.y) / step_size))
	var queue: Array[Vector2i] = [start_cell]
	var previous: Dictionary = {start_cell: start_cell}
	var query := PhysicsShapeQueryParameters2D.new()
	var shape := RectangleShape2D.new()
	shape.size = Vector2(12, 6)
	query.shape = shape
	query.collision_mask = 1
	query.exclude = [player.get_rid()]
	var space := native.get_world_2d().direct_space_state
	var directions: Array[Vector2i] = [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]
	var goal := Vector2i.ZERO
	var found := false
	var cursor := 0
	while cursor < queue.size():
		var cell := queue[cursor]
		cursor += 1
		var candidate := Vector2(cell.x * step_size + offset.x, cell.y * step_size + offset.y)
		if candidate.distance_to(target_foot) <= 5.0:
			goal = cell
			found = true
			break
		for direction in directions:
			var next := cell + direction
			if previous.has(next):
				continue
			var point := Vector2(next.x * step_size + offset.x, next.y * step_size + offset.y)
			if not Rect2(Vector2(8, 8), world - Vector2.ONE * 16).has_point(point):
				continue
			query.transform = Transform2D(0.0, point + Vector2(0, -3))
			if not space.intersect_shape(query, 1).is_empty():
				continue
			previous[next] = cell
			queue.append(next)
	if not found:
		return false
	var reverse_path: Array[Vector2i] = []
	var path_cell := goal
	while path_cell != start_cell:
		reverse_path.append(path_cell)
		path_cell = previous[path_cell] as Vector2i
	reverse_path.reverse()
	for cell in reverse_path:
		var point := Vector2(cell.x * step_size + offset.x, cell.y * step_size + offset.y)
		if not screen.try_move(point - player.global_position):
			print("NATIVE_ROUTE_BLOCKED target=", target_foot, " waypoint=", point,
				" player=", player.global_position)
			return false
	return screen.try_move(target_foot - player.global_position) \
		or player.global_position.is_equal_approx(target_foot)


func test_normal_bamboo_mounts_imported_ground_and_fourteen_native_objects() -> void:
	var screen := _mount(BAMBOO_TILE)
	var region := _region(screen)
	assert_not_null(region, "normal Bamboo entry attaches the layered presentation")
	if region == null:
		return
	var ground := region.get_node("Ground") as Sprite2D
	assert_same(ground.texture, load(PRODUCTION_DIR + "ground.png") as Texture2D,
		"normal runtime uses the imported production ground resource")
	assert_false(ground.texture is ImageTexture, "runtime does not decode a trial PNG")
	assert_eq(ground.texture.get_size(), Vector2(1042, 512))
	assert_eq(ground.position, Vector2(358, 288))
	assert_eq(ground.scale, Vector2.ONE)
	assert_false((_view(screen).get_node("%Backdrop") as TextureRect).visible)
	assert_gt(region.get_index(), _view(screen).get_node("%Shade").get_index())
	assert_lt(region.get_index(), _view(screen).get_node("%ActionLayer").get_index())
	var depth := region.get_node("Depth") as Node2D
	assert_true(depth.y_sort_enabled)
	var native_objects := 0
	for carrier in depth.get_children():
		var view := _sprite(carrier)
		if view == null or not view.texture.resource_path.begins_with(PRODUCTION_DIR):
			continue
		native_objects += 1
		assert_true(view.is_visible_in_tree(), "native object participates in the live canvas tree")
		assert_eq(view.scale, Vector2.ONE, "native objects retain their source dimensions")
	assert_eq(native_objects, 14, "fourteen native object views mount in the common depth layer")
	assert_eq(int(screen.layered_region_report().get("objects", -1)), 14)


func test_boundary_props_keep_complete_views_and_matching_collision_bases() -> void:
	var screen := _mount(BAMBOO_TILE)
	var region := _region(screen)
	assert_not_null(region)
	if region == null:
		return
	var depth := region.get_node("Depth") as Node2D
	# These canopies cross the replacement rectangle, but their contacts do not.
	# Explicit fixtures detect the old image-rectangle ownership regression.
	for fixture in [
		{"position": Vector2(631, 162), "foot": Vector2(711, 310.8),
			"base": Rect2(663, 270.8, 96, 40)},
		{"position": Vector2(272, 430), "foot": Vector2(352, 578.8),
			"base": Rect2(304, 538.8, 96, 40)},
	]:
		var source := _prop_at(screen, fixture["position"] as Vector2)
		assert_not_null(source, "expected boundary prop exists at " + str(fixture["position"]))
		if source == null:
			continue
		var view := _proxy_at(depth, fixture["foot"] as Vector2, source.texture)
		assert_not_null(view, "the whole outside-contact prop remains in the shared depth layer")
		if view != null:
			assert_true(view.is_visible_in_tree())
			assert_eq(view.scale, Vector2.ONE)
			assert_true(((view.get_parent() as Node2D).position + view.position)
				.is_equal_approx(source.position), "retained view keeps its whole native rectangle")
		var expected: Rect2 = fixture["base"]
		var matching_bases := 0
		for base_v in _view(screen).get("_blockers") as Array:
			var base := base_v as Rect2
			if base.position.is_equal_approx(expected.position) and base.size.is_equal_approx(expected.size):
				matching_bases += 1
		assert_eq(matching_bases, 1, "the retained view owns exactly one matching legacy base")
		assert_false(bool(_view(screen).call("_position_is_walkable", expected.get_center() - FOOT_OFFSET)))
	assert_true(bool(_view(screen).call("_position_is_walkable", PAVILION_FOOT - FOOT_OFFSET)),
		"the pavilion interior replaces the old solid backdrop footprint")
	assert_false(bool(_view(screen).call("_position_is_walkable", Vector2(1146, 509) - FOOT_OFFSET)),
		"the new pavilion front-left post remains solid")


func test_pavilion_e_returns_through_main_with_position_state_save_and_rng_preserved() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child_autofree(main)
	main.set("_state", _state_at(BAMBOO_TILE))
	var rng := main.call("_get_world_rng") as RngService
	main.call("_persist")
	var before_hash := StateHash.of(main.game_state())
	var before_rng := rng.snapshot_cursors()
	main.call("_goto_world")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	(main.current_screen() as SkeletonWorldScreen).encounter_enter_requested.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	# Move only the native view's transient player; Main still validates the catalog action.
	var native := screen.get("_native_view") as SkeletonBambooMovementPreview
	var explore_anchor := native.get_node("BambooPass/ActionAnchors/explore") as SkeletonInteractionAnchor
	var explore_foot := explore_anchor.global_position + Vector2(0, 15)
	assert_true(_walk_native_to(screen, explore_foot), "the real foot collider takes an open route to the pavilion anchor")
	var player := native.get_node("BambooPass/Props/PlayerActor") as SkeletonPlayerActor
	var requested := screen.player_position()
	assert_true(requested.is_finite())
	assert_true(screen.interaction_available("explore"))
	assert_eq(StateHash.of(main.game_state()), before_hash)
	var original_screen_id := screen.get_instance_id()
	var before_report := screen.layered_region_report()
	var interact := InputEventAction.new()
	interact.action = "interact"
	interact.pressed = true
	player.call("_unhandled_input", interact)
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var returned := main.current_screen() as SkeletonEncounterTileScreen
	assert_ne(returned.get_instance_id(), original_screen_id, "Main rebuilds the encounter on narrative return")
	assert_eq(returned.player_position(), requested,
		"the new foot coordinate round-trips through Main's legacy public-position contract")
	var narrative := SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, "explore")
	var returned_native := returned.get("_native_view") as SkeletonBambooMovementPreview
	assert_eq((returned_native.get_node("%Receipt") as Label).text, String(narrative["detail"]))
	assert_true((returned_native.get_node("%Receipt") as Label).visible)
	assert_null(returned.get("_legacy_view"), "the native Bamboo host has no second renderer instance")
	assert_eq(returned.layered_region_report(), before_report)
	assert_eq(int(returned.layered_region_report().get("objects", -1)), 14)
	assert_true(SkeletonGameState.is_valid(main.game_state()))
	assert_eq(StateHash.of(main.game_state()), before_hash, "narrative and presentation do not change state")
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), before_rng,
		"narrative and presentation consume no gameplay RNG")
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()),
		main.game_state(), "saved canonical state still matches the live state")


func test_other_biome_keeps_its_existing_presentation() -> void:
	var tile_id := "tile.qinghe.ruined_temple"
	var screen := _mount(tile_id)
	assert_null(_region(screen), "the Bamboo helper does not attach to another biome")
	assert_true(screen.layered_region_report().is_empty())
	assert_eq(screen.encounter_template(), SkeletonEncounterTileCatalog.template_for(tile_id))
	for node_name in ["%Backdrop", "%PropLayer", "%NatureLayer", "%ActorLayer", "%Player"]:
		assert_true((_view(screen).get_node(node_name) as CanvasItem).visible,
			"the original temple view remains visible: " + node_name)
	assert_eq((_view(screen).get_node("%Backdrop") as TextureRect).texture.resource_path,
		String(SkeletonEncounterTileCatalog.template_for(tile_id)["backdrop"]))
	assert_false(bool(_view(screen).call("_position_is_walkable", Vector2(900, 434) - FOOT_OFFSET)),
		"the original temple structure base remains solid")
