extends GutTest

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const D01Readiness := preload("res://game/battle/d01_encounter_readiness.gd")
const TEST_SAVE_DIR := "user://test_encounter_tile_saves"
const WALK_GRID_STEP := 16.0
const WALK_EPSILON := 0.001

var _last_walk_diagnostic := ""


func before_each() -> void:
	_wipe_test_saves()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_test_saves()


func _wipe_test_saves() -> void:
	var abs_dir := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	if not DirAccess.dir_exists_absolute(abs_dir):
		return
	var da := DirAccess.open(abs_dir)
	if da == null:
		return
	for file_name in da.get_files():
		da.remove(file_name)
	DirAccess.remove_absolute(abs_dir)


func _state_at(tile_id: String) -> Dictionary:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	# Initialized screen fixture, not a paid journey. Several retained landmarks
	# are not immediate neighbors in the expanded six-direction source topology.
	state["player_tile"] = tile_id
	return state


func _mass_grave_state() -> Dictionary:
	# A valid site-state fixture isolates the inspect intent; the separate E:
	# route evidence covers actual provisioned travel to this tile.
	var state := SkeletonGameState.new_game(27)
	state["player_tile"] = D01Readiness.TILE_ID
	return state


func _save_slot_bytes() -> Dictionary:
	var out := {}
	var abs_dir := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	var dir := DirAccess.open(abs_dir)
	if dir == null:
		return out
	for file_name in dir.get_files():
		out[file_name] = FileAccess.get_file_as_bytes(abs_dir.path_join(file_name))
	return out


func _mount(tile_id: String, receipt: String = "") -> SkeletonEncounterTileScreen:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	screen.enter(SkeletonMain.encounter_context(_state_at(tile_id), receipt))
	viewport.add_child(screen)
	return screen


func _action_button(screen: SkeletonEncounterTileScreen, action_id: String) -> Button:
	for child in screen.get_node("%ActionLayer").get_children():
		if child is Button and String((child as Button).get_meta("action_id", "")) == action_id:
			return child as Button
	return null


func _move_to_action(screen: SkeletonEncounterTileScreen, action_id: String) -> void:
	var button := _action_button(screen, action_id)
	assert_not_null(button, action_id)
	var action_position := button.get_meta("world_position", Vector2.ZERO) as Vector2
	var approaches := [Vector2.ZERO, Vector2(0, 44), Vector2(0, -44), Vector2(44, 0), Vector2(-44, 0)]
	for offset_v in approaches:
		var offset := offset_v as Vector2
		var target: Vector2 = action_position + offset - Vector2(12.0, 18.0)
		var delta: Vector2 = target - screen.player_position()
		screen.try_move(Vector2(delta.x, 0.0))
		delta = target - screen.player_position()
		screen.try_move(Vector2(0.0, delta.y))
		var nearest: Button = screen._nearest_action()
		if screen.interaction_available(action_id) and nearest != null \
				and String(nearest.get_meta("action_id", "")) == action_id:
			return
	for offset_v in approaches:
		var target := action_position + (offset_v as Vector2) - Vector2(12, 18)
		if _walk_to_position(screen, target) and screen.interaction_available(action_id):
			return


func _walk_to_position(screen: SkeletonEncounterTileScreen, target: Vector2) -> bool:
	_last_walk_diagnostic = ""
	var world_size := screen.get("_world_size") as Vector2
	var template := screen.encounter_template()
	if not template.has("continuous_landscape"):
		_last_walk_diagnostic = "this source-geometry helper requires an expanded exterior"
		return false
	var blockers := _source_colliders(template)
	var foot := SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
	var actual_start := screen.player_position()
	if not _source_origin_clear(target, world_size, blockers):
		_last_walk_diagnostic = "target origin is blocked: %s" % target
		return false
	var grid := AStarGrid2D.new()
	grid.region = Rect2i(Vector2i.ZERO, Vector2i(ceili(world_size.x / WALK_GRID_STEP), ceili(world_size.y / WALK_GRID_STEP)))
	grid.cell_size = Vector2.ONE * WALK_GRID_STEP
	grid.diagonal_mode = AStarGrid2D.DIAGONAL_MODE_NEVER
	grid.update()
	for y in grid.region.size.y:
		for x in grid.region.size.x:
			grid.set_point_solid(Vector2i(x, y), not _origin_inside_world(Vector2(x, y) * WALK_GRID_STEP, world_size))
	# Whole16px foot cells are conservative: a10px bamboo base cannot fall
	# between two legal node centers and become an invisible graph edge.
	for blocker: Rect2 in blockers:
		var guarded := blocker.grow(WALK_GRID_STEP * 0.5 + WALK_EPSILON)
		var first := Vector2i(maxi(0, ceili((guarded.position.x - foot.x) / WALK_GRID_STEP)),
			maxi(0, ceili((guarded.position.y - foot.y) / WALK_GRID_STEP)))
		var last := Vector2i(mini(grid.region.size.x - 1, floori((guarded.end.x - foot.x) / WALK_GRID_STEP)),
			mini(grid.region.size.y - 1, floori((guarded.end.y - foot.y) / WALK_GRID_STEP)))
		for y in range(first.y, last.y + 1):
			for x in range(first.x, last.x + 1):
				grid.set_point_solid(Vector2i(x, y))
	# Exact legal poses need not be grid centers. Both short attachment edges
	# must be clear; neither entry nor final approach is a teleport/snap.
	var starts := _walk_grid_entries(grid, actual_start, blockers)
	var finishes := _walk_grid_entries(grid, target, blockers)
	var path := PackedVector2Array()
	for candidate in starts:
		for finish in finishes:
			var candidate_path := grid.get_point_path(candidate, finish)
			if not candidate_path.is_empty():
				path = candidate_path
				break
		if not path.is_empty():
			break
	if path.is_empty():
		_last_walk_diagnostic = "no conservative cardinal path: %s -> %s (entries %d/%d)" % [actual_start, target, starts.size(), finishes.size()]
		return false
	path.append(target)
	for point in path:
		var previous := screen.player_position()
		if not _source_segment_clear(previous, point, blockers):
			_last_walk_diagnostic = "source collider intersects path edge: %s -> %s" % [previous, point]
			return false
		if previous.distance_to(point) > 0.01:
			screen.try_move(point - previous)
		if screen.player_position().distance_to(point) > 0.05:
			_last_walk_diagnostic = "actual movement stalled: %s -> %s, stopped %s" % [previous, point, screen.player_position()]
			return false
	return true


func _walk_grid_entries(grid: AStarGrid2D, origin: Vector2, blockers: Array[Rect2]) -> Array[Vector2i]:
	var center := Vector2i(roundi(origin.x / WALK_GRID_STEP), roundi(origin.y / WALK_GRID_STEP))
	var entries: Array[Vector2i] = []
	for y in range(center.y - 2, center.y + 3):
		for x in range(center.x - 2, center.x + 3):
			var cell := Vector2i(x, y)
			if grid.region.has_point(cell) and not grid.is_point_solid(cell) \
					and _source_segment_clear(origin, Vector2(cell) * WALK_GRID_STEP, blockers):
				entries.append(cell)
	entries.sort_custom(func(a: Vector2i, b: Vector2i) -> bool:
		return (Vector2(a) * WALK_GRID_STEP).distance_squared_to(origin) \
			< (Vector2(b) * WALK_GRID_STEP).distance_squared_to(origin))
	return entries


func _origin_inside_world(origin: Vector2, size: Vector2) -> bool:
	var margin := SkeletonEncounterTileCatalog.LOCAL_EDGE_MARGIN
	var body := SkeletonEncounterTileCatalog.LOCAL_PLAYER_SIZE
	return origin.x >= margin.x and origin.y >= margin.y \
		and origin.x + body.x <= size.x - margin.x and origin.y + body.y <= size.y - margin.y


func _source_origin_clear(origin: Vector2, size: Vector2, blockers: Array[Rect2]) -> bool:
	if not _origin_inside_world(origin, size):
		return false
	var foot := origin + SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
	for blocker: Rect2 in blockers:
		if blocker.has_point(foot):
			return false
	return true


func _source_segment_clear(start: Vector2, finish: Vector2, blockers: Array[Rect2]) -> bool:
	var foot := SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
	var a := start + foot
	var b := finish + foot
	# Slab intersection over actual source rectangles is independent of the
	# screen's<=4px movement sampling and catches narrow bases between samples.
	for blocker: Rect2 in blockers:
		var rect := blocker.grow(WALK_EPSILON)
		var lower := 0.0
		var upper := 1.0
		var intersects := true
		for axis in 2:
			var delta := b[axis] - a[axis]
			if absf(delta) <= WALK_EPSILON:
				if a[axis] < rect.position[axis] or a[axis] > rect.end[axis]:
					intersects = false
					break
			else:
				var first := (rect.position[axis] - a[axis]) / delta
				var last := (rect.end[axis] - a[axis]) / delta
				lower = maxf(lower, minf(first, last))
				upper = minf(upper, maxf(first, last))
				if lower > upper:
					intersects = false
					break
		if intersects:
			return false
	return true


func _source_colliders(template: Dictionary) -> Array[Rect2]:
	var result: Array[Rect2] = []
	if template.has("continuous_landscape"):
		var layout := template["continuous_landscape"] as Dictionary
		for raw: Array in layout["water_blockers"] as Array:
			result.append(_source_rect(raw))
		for feature: Dictionary in layout["solid_features"] as Array:
			result.append(_source_rect(feature["rect"] as Array))
		for collection: Array in [layout["landmark_props"], layout["scenery"], template["region_props"]]:
			for prop: Dictionary in collection:
				var position := _source_point(prop["position"] as Array)
				for raw: Array in prop.get("blockers", []) as Array:
					var rect := _source_rect(raw)
					rect.position += position
					result.append(rect)
	return result


func _source_point(raw: Array) -> Vector2:
	return Vector2(float(raw[0]), float(raw[1]))


func _source_rect(raw: Array) -> Rect2:
	return Rect2(float(raw[0]), float(raw[1]), float(raw[2]), float(raw[3]))


func _collider_keys(blockers: Array[Rect2]) -> Array[String]:
	var keys: Array[String] = []
	for rect: Rect2 in blockers:
		keys.append("%s,%s,%s,%s" % [rect.position.x, rect.position.y, rect.size.x, rect.size.y])
	keys.sort()
	return keys


func _native_sprite_matches(sprite: TextureRect, definition: Dictionary) -> bool:
	if sprite.position != _source_point(definition["position"] as Array) \
			or sprite.size != _source_point(definition["size"] as Array) or sprite.texture == null:
		return false
	if definition.has("source_rect"):
		var atlas := sprite.texture as AtlasTexture
		return atlas != null and atlas.atlas != null \
			and atlas.atlas.resource_path == String(definition["texture"]) \
			and atlas.region == _source_rect(definition["source_rect"] as Array)
	return sprite.texture.resource_path == String(definition["texture"])


func _visible_action_marker_count(screen: SkeletonEncounterTileScreen) -> int:
	var count := 0
	for button_v in screen.get("_action_buttons") as Array:
		if (button_v as Button).visible:
			count += 1
	return count


func _walk_points(screen: SkeletonEncounterTileScreen, points: Array, route_name: String) -> void:
	for index in points.size():
		var target := points[index] as Vector2
		var before := screen.player_position()
		var moved := before.distance_to(target) <= 1.0 or screen.try_move(target - before)
		var reached := screen.player_position().distance_to(target) <= 4.0
		assert_true(moved and reached, "%s waypoint %d must be reachable: %s, from %s, stopped %s" % [route_name, index, target, before, screen.player_position()])
		assert_lte(_visible_action_marker_count(screen),
			SkeletonEncounterTileScreen.MAX_VISIBLE_ACTION_MARKERS,
			"%s keeps the camera frame to two action markers" % route_name)


func test_templates_are_complete_reusable_and_bound_to_real_tile_encounters() -> void:
	assert_eq(SkeletonEncounterTileCatalog.TEMPLATES.size(), 6)
	var state := SkeletonGameState.new_game()
	var grid := SkeletonGameState.assemble_world_grid(state) as WorldGrid
	var profiles: Dictionary = {}
	for tile_id_v in SkeletonEncounterTileCatalog.TEMPLATES:
		var tile_id := String(tile_id_v)
		var template := SkeletonEncounterTileCatalog.template_for(tile_id)
		assert_true(SkeletonEncounterTileCatalog.is_valid_template(template), tile_id)
		assert_true(ResourceLoader.exists(String(template["backdrop"]), "Texture2D"), tile_id)
		var backdrop := load(String(template["backdrop"])) as Texture2D
		assert_eq(backdrop.get_size(), Vector2(688, 384), tile_id + " must use a high-detail native master")
		assert_eq(template["world_size"], [3072, 2048], tile_id + " must provide compound wilderness")
		assert_eq(template["district_origin"], [680, 384], tile_id + " keeps the landmark inside the region")
		assert_eq(int(template["terrain_tile_size"]), 64, tile_id + " uses native high-detail terrain cells")
		profiles[String(template["biome_profile"])] = true
		assert_true(ResourceLoader.exists(String(template["terrain_tileset"]), "Texture2D"), tile_id)
		var terrain := load(String(template["terrain_tileset"])) as Texture2D
		assert_eq(terrain.get_size(), Vector2(256, 512), tile_id + " must use the native PixelLab atlas")
		assert_true(not (template["blockers"] as Array).is_empty(), tile_id + " needs authored structure collision")
		assert_true((template["actors"] as Array).size() >= 2, tile_id + " needs an inhabited district")
		assert_true((template["wilderness_actors"] as Array).size() >= 1, tile_id + " needs a roaming outer threat")
		assert_true((template["actions"] as Array).size() >= 3, tile_id + " needs district interactions")
		assert_true((template["wilderness_actions"] as Array).size() >= 3, tile_id + " needs outer-biome activities")
		var actor_names: Dictionary = {}
		var all_actors: Array = (template["actors"] as Array).duplicate(true)
		all_actors.append_array(template["wilderness_actors"] as Array)
		for actor_v in all_actors:
			var actor := actor_v as Dictionary
			actor_names[String(actor["name"])] = String(actor["role"])
			assert_eq((actor["patrol"] as Array)[0], actor["position"],
				tile_id + " patrol must begin at the authored placement")
			assert_true(float(actor["speed"]) >= 0.0, tile_id)
		var tile := SkeletonGameState.find_tile(grid, tile_id)
		assert_not_null(tile, tile_id)
		var kinds: Array = []
		var all_actions: Array = (template["actions"] as Array).duplicate(true)
		all_actions.append_array(template["wilderness_actions"] as Array)
		for action_v in all_actions:
			var action := action_v as Dictionary
			kinds.append(String(action["kind"]))
			if String(action["kind"]) == "battle":
				assert_has(tile.encounter_tables, String(action["encounter_id"]),
					"battle hotspot must use an encounter authored on the same atomic tile")
				assert_eq(String(actor_names.get(String(action["actor_name"]), "")), "hostile",
					"battle hotspot must follow one hostile actor")
		assert_has(kinds, "narrative", tile_id)
		assert_has(kinds, "scavenge", tile_id)
		assert_has(kinds, "battle", tile_id)
	assert_eq(profiles.size(), 6, "each encounter site must have a distinct outer-biome composition")


func test_screen_draws_spatial_actors_actions_and_a_concise_receipt() -> void:
	var screen := _mount("tile.qinghe.bamboo_road", "搜得：竹笋")
	assert_eq((screen.get_node("%ActorLayer") as Control).get_child_count(), 3,
		"district residents and a roaming wilderness threat share the field")
	assert_eq((screen.get("_action_buttons") as Array).size(), 10,
		"seven source actions plus three exterior location clues; indoor note stays indoors")
	assert_eq((screen.get_node("%Title") as Label).text, "竹林道")
	assert_eq((screen.get_node("%Receipt") as Label).text, "搜得：竹笋")
	assert_true((screen.get_node("%Receipt") as Label).visible)
	assert_eq((screen.get_node("%Player") as TextureRect).position, screen.player_position())
	assert_true((screen.get_node("%WorldViewport") as Control).clip_contents)
	assert_eq((screen.get_node("%TerrainLayer") as Control).get_child_count(), 2,
		"shared routes and continuous landscape use two static painters, not per-tile nodes")
	assert_gte((screen.get_node("%PropLayer") as Control).get_child_count(), 12,
		"woodland, rocks, water and farmsteads form reusable biome landmarks")
	assert_false((screen.get_node("%Backdrop") as TextureRect).visible,
		"default fields assemble scenery on shared ground without a scene painting")
	var viewport_rect := (screen.get_node("%WorldViewport") as Control).get_global_rect()
	var header_rect := (screen.get_node("Header") as Control).get_global_rect()
	var footer_rect := (screen.get_node("Footer") as Control).get_global_rect()
	var field_rect := Rect2(Vector2(viewport_rect.position.x, header_rect.end.y),
		Vector2(viewport_rect.size.x, footer_rect.position.y - header_rect.end.y))
	assert_true(field_rect.has_area(), "the actual header and footer leave a visible field")
	for action_id in ["talk", "explore", "forage", "engage"]:
		var button := _action_button(screen, action_id)
		assert_not_null(button, action_id)
		if button.visible:
			assert_true(button.is_visible_in_tree(), action_id + " remains visible in the mounted canvas")
			var button_rect := button.get_global_rect()
			assert_true(button_rect.has_area() and field_rect.encloses(button_rect),
				"visible hotspots stay between the actual header and footer in the same canvas")
	assert_eq(screen.biome_profile(), "bamboo_pass")
	assert_gt((_action_button(screen, "wild_forage").get_meta("world_position") as Vector2).y, 900.0,
		"wilderness activities must live outside the embedded landmark district")


func test_visible_action_keeps_gui_capture_across_live_actor_refresh_until_pointer_release() -> void:
	var screen := _mount("tile.qinghe.bamboo_road")
	screen.set_process(false)
	_move_to_action(screen, "explore")
	var button := _action_button(screen, "explore")
	assert_not_null(button)
	assert_true(button.is_visible_in_tree(), "the real nearby source marker is selected")
	assert_false(button.disabled)
	assert_true(screen.interaction_available("explore"))
	watch_signals(button)
	watch_signals(screen)
	var viewport := screen.get_viewport()
	var point := button.get_global_transform_with_canvas() * (button.size * 0.5)
	var motion := InputEventMouseMotion.new()
	motion.position = point
	motion.global_position = point
	viewport.push_input(motion, true)
	assert_eq(viewport.gui_get_hovered_control(), button, "ordinary viewport motion finds the actual source Button")
	var press := InputEventMouseButton.new()
	press.position = point
	press.global_position = point
	press.button_index = MOUSE_BUTTON_LEFT
	press.button_mask = MOUSE_BUTTON_MASK_LEFT
	press.pressed = true
	viewport.push_input(press, true)
	assert_signal_emit_count(button, "button_down", 1, "ordinary GUI input starts the press")
	assert_signal_emit_count(button, "pressed", 0, "the source action waits for release")
	for _tick in 3:
		assert_true(screen.advance_actors(1.0 / 60.0), "real NPC patrol motion refreshes nearby source markers")
		assert_true(button.visible, "unchanged selection remains visible throughout NPC updates")
		assert_signal_emit_count(button, "visibility_changed", 0,
			"an unchanged marker never hides and re-shows between press and release")
	var release := press.duplicate() as InputEventMouseButton
	release.pressed = false
	release.button_mask = 0
	viewport.push_input(release, true)
	assert_signal_emit_count(button, "pressed", 1, "ordinary release completes the retained GUI capture")
	assert_signal_emitted_with_parameters(screen, "encounter_action_requested", ["explore"])
	assert_signal_emit_count(screen, "encounter_action_requested", 1,
		"the source action is emitted once without direct signal or action invocation")


func test_generic_compound_fields_remove_scene_paintings_and_render_physical_scenery() -> void:
	var field := _mount("tile.qinghe.south_fields")
	var template := field.encounter_template()
	var before_template := template.duplicate(true)
	var layout := template["continuous_landscape"] as Dictionary
	var field_backdrop := field.get_node("%Backdrop") as TextureRect
	assert_false(field_backdrop.visible)
	assert_not_null(field.get_node("%TerrainLayer/ContinuousFieldGround"))
	var sprites: Array[TextureRect] = []
	var architecture: Array[TextureRect] = []
	for child: Node in field.get_node("%PropLayer").get_children():
		if child is TextureRect:
			var child_sprite := child as TextureRect
			sprites.append(child_sprite)
			assert_false(child_sprite.texture != null and child_sprite.texture.get_size() == Vector2(688, 384),
				"a secondary scene painting cannot remain as a hidden collage layer")
			if child_sprite.has_meta("solid_footprint"):
				architecture.append(child_sprite)
	assert_eq(architecture.size(), (layout["solid_features"] as Array).size(),
		"every architectural solid owns one visible material, without a forced scenery quota")
	for feature: Dictionary in layout["solid_features"] as Array:
		var rect := _source_rect(feature["rect"] as Array)
		var architecture_matches: Array[TextureRect] = []
		for architectural_sprite: TextureRect in architecture:
			if architectural_sprite.get_meta("solid_footprint") == rect:
				architecture_matches.append(architectural_sprite)
		assert_eq(architecture_matches.size(), 1, "each actual architectural footprint has exactly one rendered owner: %s" % rect)
		if architecture_matches.size() != 1:
			continue
		var rendered_architecture := architecture_matches[0]
		assert_not_null(rendered_architecture.texture)
		if rendered_architecture.texture == null:
			continue
		assert_eq(rendered_architecture.position, rect.position - Vector2(0, 32))
		assert_eq(rendered_architecture.texture.get_size(), rect.size + Vector2(0, 32),
			"wall material covers the whole authored base and its raised silhouette")
		assert_eq(rendered_architecture.size, rendered_architecture.texture.get_size())
		assert_eq(rendered_architecture.texture_filter, CanvasItem.TEXTURE_FILTER_NEAREST)
		assert_gt(rendered_architecture.texture.get_image().get_pixel(int(rect.size.x * 0.5), int(rect.size.y)).a, 0.0,
			"the visible base cannot be an empty transparent material")
	var matched_native: Dictionary = {}
	for collection: Array in [layout["landmark_props"], layout["scenery"], template["region_props"]]:
		for prop: Dictionary in collection:
			var native_matches: Array[TextureRect] = []
			for candidate_sprite: TextureRect in sprites:
				if not matched_native.has(candidate_sprite.get_instance_id()) and _native_sprite_matches(candidate_sprite, prop):
					native_matches.append(candidate_sprite)
			assert_eq(native_matches.size(), 1, "each source native object retains its texture, atlas cell, position and size: %s" % [prop["position"]])
			if native_matches.size() != 1:
				continue
			var rendered_native := native_matches[0]
			matched_native[rendered_native.get_instance_id()] = true
			assert_eq(rendered_native.texture_filter, CanvasItem.TEXTURE_FILTER_NEAREST)
			if prop.has("feet_anchor"):
				assert_eq(rendered_native.get_meta("feet_anchor"), _source_point(prop["feet_anchor"] as Array))
			for raw_base: Array in prop.get("blockers", []) as Array:
				var base := _source_rect(raw_base)
				assert_true(Rect2(Vector2.ZERO, rendered_native.size).encloses(base),
					"a native object's actual base stays within its unscaled source cell")
	assert_eq(sprites.size(), architecture.size() + matched_native.size(),
		"every rendered scenery sprite has an architectural or native source owner")
	assert_eq(_collider_keys(field.get("_blockers") as Array[Rect2]),
		_collider_keys(_source_colliders(template)),
		"rendered architecture, native bases and water consume exactly the source colliders")
	assert_eq(template, before_template, "inspection cannot rewrite source geometry")


func test_outer_leaf_sites_mount_with_their_real_battle_and_resource_authorities() -> void:
	var expectations := {
		"tile.qinghe.mass_grave": ["乱葬岗", "enc.qinghe.grave_robbers", "grave_soil"],
		"tile.qinghe.stone_buddha_cliff": ["石佛崖", "enc.qinghe.stone_arhat", "incense"],
	}
	var grid := SkeletonGameState.assemble_world_grid(SkeletonGameState.new_game()) as WorldGrid
	for tile_id_v in expectations:
		var tile_id := String(tile_id_v)
		var expected := expectations[tile_id] as Array
		var screen := _mount(tile_id)
		assert_eq((screen.get_node("%Title") as Label).text, String(expected[0]))
		assert_eq((screen.get_node("%ActorLayer") as Control).get_child_count(), 3)
		assert_eq((screen.get("_action_buttons") as Array).size(), 10)
		var battle := SkeletonEncounterTileCatalog.action_for(tile_id, "engage")
		assert_eq(String(battle["encounter_id"]), String(expected[1]))
		var tile := SkeletonGameState.find_tile(grid, tile_id)
		assert_not_null(tile)
		assert_true(tile.resource_pools.has(String(expected[2])),
			"scavenge action must consume the existing tile resource authority")


func test_screen_emits_closed_action_ids_and_disables_spent_scavenge() -> void:
	var screen := _mount("tile.qinghe.ruined_temple")
	watch_signals(screen)
	assert_false(screen.interaction_available("explore"), "distant actions start unavailable")
	_move_to_action(screen, "explore")
	assert_true(screen.interaction_available("explore"))
	_action_button(screen, "explore").pressed.emit()
	assert_signal_emitted_with_parameters(screen, "encounter_action_requested", ["explore"])
	var context := SkeletonMain.encounter_context(_state_at("tile.qinghe.ruined_temple"))
	context["scavenge_ready"] = false
	var spent := SCENE.instantiate() as SkeletonEncounterTileScreen
	spent.enter(context)
	add_child_autofree(spent)
	assert_true(_action_button(spent, "forage").disabled)
	_move_to_action(spent, "engage")
	assert_true(spent.interaction_available("engage"))


func test_wilderness_activities_are_walkable_and_reuse_existing_authorities() -> void:
	var screen := _mount("tile.qinghe.bamboo_road")
	watch_signals(screen)
	_move_to_action(screen, "wild_forage")
	assert_true(screen.interaction_available("wild_forage"),
		"the generated southern biome must expose a reachable forage site")
	_action_button(screen, "wild_forage").pressed.emit()
	assert_signal_emitted_with_parameters(screen, "encounter_action_requested", ["wild_forage"])
	var battle := SkeletonEncounterTileCatalog.action_for("tile.qinghe.bamboo_road", "wild_engage")
	assert_eq(String(battle["encounter_id"]), "enc.qinghe.bamboo_ambush",
		"the roaming threat reuses the atomic tile's canonical encounter")


func test_bamboo_authored_routes_keep_fallback_material_and_reach_every_outer_activity() -> void:
	var screen := _mount("tile.qinghe.bamboo_road")
	var terrain := screen.get_node("%TerrainLayer") as Control
	assert_eq(terrain.get_child_count(), 2)
	var painter := terrain.get_child(0) as SkeletonEncounterRoutePainter
	assert_not_null(painter)
	assert_eq(painter.atlas_path(), SkeletonEncounterRoutePainter.ATLAS_PATH)
	assert_eq(painter.cell_size(), 16, "continuous fields share Town's admitted native16 material scale")
	assert_eq(painter.painted_cell_count(), 192 * 128,
		"the painter covers the complete 3072x2048 region")
	assert_eq(painter.atlas_mask_at_cell(Vector2i(0, 0)), 15,
		"wilderness corners remain upper Qinghe grass")
	assert_eq(painter.atlas_mask_at_cell(Vector2i(70, 44)), 0,
		"the authored pavilion south approach has a continuous fallback dirt surface")
	var masks: Dictionary = {}
	for y in 128:
		for x in 192:
			masks[painter.atlas_mask_at_cell(Vector2i(x, y))] = true
	assert_gte(masks.size(), 8,
		"route turns exercise varied flat Wang transitions rather than cliff-cell fallbacks")

	var profile := SkeletonEncounterTileScreen.BIOME_PROFILES["bamboo_pass"] as Dictionary
	var route_paths := screen.call("_route_paths", profile) as Array
	for action_id in ["trail_clue", "wild_forage", "wild_engage"]:
		var button := _action_button(screen, action_id)
		var position := button.get_meta("world_position") as Vector2
		assert_true(screen.call("_near_biome_route", position, route_paths, 0.0),
			action_id + " stays next to an authored path")
		_move_to_action(screen, action_id)
		assert_true(screen.interaction_available(action_id),
			action_id + " remains reachable with the authored scenery blockers")


func test_bamboo_pass_all_route_loops_and_exits_are_walkable_with_sparse_markers() -> void:
	var screen := _mount("tile.qinghe.bamboo_road")
	var profile := SkeletonEncounterTileScreen.BIOME_PROFILES["bamboo_pass"] as Dictionary
	var template := screen.encounter_template()
	var raw_routes := template["route_paths"] as Array
	var route_paths := screen.call("_route_paths", profile) as Array
	assert_eq(route_paths.size(), 11, "ten authored H0 routes plus the exact public source east stub")
	assert_eq(raw_routes.size(), route_paths.size(), "render normalization preserves source route order")
	if raw_routes.size() != route_paths.size(): return
	var ordinary_routes := 0
	var edge_routes := 0
	var denied_edge_requests := 0
	for index in route_paths.size():
		var raw_route := raw_routes[index] as Dictionary
		var points := (route_paths[index] as Dictionary)["points"] as Array
		if raw_route.has("edge_port_id"):
			edge_routes += 1
			assert_eq(raw_route["edge_port_id"], "edge.qinghe.bamboo_road.east_fields")
			var port := SkeletonEncounterTileCatalog.edge_port_for(template, String(raw_route["edge_port_id"]))
			assert_false(port.is_empty(), "only the exact public source port authorizes foot-center conversion")
			if port.is_empty(): continue
			var approach := port["approach_points"] as Array
			assert_eq(points.size(), approach.size())
			if points.size() != approach.size(): continue
			var origins: Array = []
			for point_index in points.size():
				var origin := (points[point_index] as Vector2) - SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
				origins.append(origin)
				assert_true(origin.is_equal_approx(_source_point(approach[point_index] as Array)))
			assert_eq(origins[0], _source_point(port["entry_position"] as Array))
			assert_eq(origins[-1], _source_point(port["edge_position"] as Array))
			points = origins
		else:
			ordinary_routes += 1
			# Every authored Bamboo route is expressed at accepted feet.
			var origins: Array = []
			for point_v: Variant in points:
				origins.append((point_v as Vector2) - SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET)
			points = origins
		assert_true(_walk_to_position(screen, points[0] as Vector2),
			"reach route %d through collision: %s" % [index, _last_walk_diagnostic])
		_walk_points(screen, points, "authored Bamboo route %d" % index)
		var edge_snapshot := screen.edge_transition_snapshot()
		if bool(edge_snapshot["pending"]):
			denied_edge_requests += 1
			# This standalone screen has no Main to accept the neighbor handoff.
			# Acknowledge its valid source request as denied before the next route.
			assert_eq(String(edge_snapshot["requested_port_id"]), "edge.qinghe.bamboo_road.east_fields",
				"route %d may request only the actual Bamboo east port" % index)
			assert_true(screen.adjacent_edge_request_available(String(edge_snapshot["requested_port_id"])),
				"route %d reaches the source port before requesting its neighbor" % index)
			var pending_position := screen.player_position()
			assert_false(screen.try_move(Vector2.LEFT * WALK_GRID_STEP), "pending handoff holds local movement")
			assert_eq(screen.player_position(), pending_position, "pending request preserves the exact source pose")
			screen.release_edge_transition()
			var denied_snapshot := screen.edge_transition_snapshot()
			assert_false(bool(denied_snapshot["pending"]), "public denial clears the pending request")
			assert_eq(String(denied_snapshot["requested_port_id"]), "", "public denial clears the requested source ID")
			assert_true(bool(denied_snapshot["movement_rearm"]), "denial waits for an ordinary input release")
			assert_eq(screen.player_position(), pending_position, "denial preserves the exact source pose")
			for action in ["ui_left", "ui_right", "ui_up", "ui_down"]:
				Input.action_release(action)
			screen.call("_process", 1.0 / 60.0)
			var rearmed_snapshot := screen.edge_transition_snapshot()
			assert_false(bool(rearmed_snapshot["pending"]), "released input does not submit another edge request")
			assert_false(bool(rearmed_snapshot["movement_rearm"]), "ordinary zero-input processing rearms route movement")
			assert_eq(screen.player_position(), pending_position, "input release rearms without moving the source pose")
	assert_eq(ordinary_routes, 10, "every new authored route retains complete waypoint walking assertions")
	assert_eq(edge_routes, 1, "the added source edge stub is walked, not skipped")
	assert_gte(denied_edge_requests, 1, "walking the real east boundary exercises public denial and input rearm")


func test_bamboo_route_movement_does_not_mutate_world_state_or_rng() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	main.set("_state", _state_at("tile.qinghe.bamboo_road"))
	main.call("_goto_encounter")
	var before_state := StateHash.of(main.game_state())
	var world_rng := main.call("_get_world_rng") as RngService
	var before_rng := world_rng.snapshot_cursors()
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	_move_to_action(screen, "wild_forage")
	assert_true(screen.interaction_available("wild_forage"),
		"the player can leave the village edge and reach the wetland loop")
	assert_true(screen.advance_actors(1.0), "the authored outer patrol advances locally")
	assert_eq(StateHash.of(main.game_state()), before_state,
		"map movement and patrol animation remain presentation-only")
	assert_eq(world_rng.snapshot_cursors(), before_rng,
		"map movement and patrol animation do not consume world RNG")


func test_walk_camera_collision_and_proximity_are_local_presentation_state() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	main.set("_state", _state_at("tile.qinghe.bamboo_road"))
	main.call("_goto_encounter")
	var before_state := StateHash.of(main.game_state())
	var world_rng := main.call("_get_world_rng") as RngService
	var before_rng := world_rng.snapshot_cursors()
	var before_saves := _save_slot_bytes()
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	var initial := screen.player_position()
	var feet_offset := SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
	_walk_points(screen, [Vector2(1008, 704) - feet_offset, Vector2(1134, 704) - feet_offset,
		Vector2(1344, 800) - feet_offset, Vector2(1472, 800) - feet_offset,
		Vector2(1536, 864) - feet_offset, Vector2(1536, 1120) - feet_offset], "actual authored south approach")
	assert_gt(screen.player_position().y - initial.y, 350.0, "the field extends well beyond one landmark screen")
	assert_gt(screen.camera_offset().y, 500.0, "camera follows the player across the town-scale region")
	assert_false(screen.interaction_available("talk"), "walking away cannot activate a remote hotspot")

	# The retired grave plot is now walkable between independent objects. Probe
	# the real authored hut base instead, reaching it through actual movement.
	var template := screen.encounter_template()
	var hut: Dictionary = template["region_props"][0]
	assert_true(String(hut["texture"]).ends_with("house_granary.png"))
	var base := _source_rect(hut["blockers"][0] as Array)
	base.position += _source_point(hut["position"] as Array)
	assert_has(screen.get("_blockers") as Array[Rect2], base)
	var foot := SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
	var outside := Vector2(base.position.x - 12.0, base.get_center().y) - foot
	var inside := Vector2(base.position.x + 8.0, base.get_center().y) - foot
	assert_true(_walk_to_position(screen, outside), "reach the real hut base: " + _last_walk_diagnostic)
	var before_wall := screen.player_position()
	assert_lt(before_wall.distance_to(outside), 0.05, "the collision probe starts at its actual legal approach")
	assert_true(screen.try_move(inside - before_wall), "the free prefix advances before the actual base")
	var stopped := screen.player_position()
	assert_gt(stopped.distance_to(before_wall), 0.0)
	assert_lt(stopped.distance_to(before_wall), outside.distance_to(inside), "the actual hut base blocks the finish")
	assert_false(base.has_point(stopped + foot), "accepted feet remain outside the solid")
	assert_false(screen.try_move(inside - stopped), "holding into the same base cannot advance")
	assert_eq(screen.player_position(), stopped)
	assert_true(screen.player_position().is_finite())
	assert_ne(screen.player_position(), initial)
	assert_eq(StateHash.of(main.game_state()), before_state, "walking and collision do not write canonical facts")
	assert_eq(world_rng.snapshot_cursors(), before_rng, "walking and collision do not consume world RNG")
	assert_eq(_save_slot_bytes(), before_saves, "local movement cannot write a save")


func test_authored_patrol_is_deterministic_and_engagement_marker_follows_actor() -> void:
	var first := _mount("tile.qinghe.bamboo_road")
	var starting_actor := first.actor_position("林间哨探")
	var starting_marker := _action_button(first, "engage").get_meta("world_position") as Vector2
	assert_true(first.advance_actors(1.0))
	var moved_actor := first.actor_position("林间哨探")
	var moved_marker := _action_button(first, "engage").get_meta("world_position") as Vector2
	assert_ne(moved_actor, starting_actor)
	assert_ne(moved_marker, starting_marker)
	assert_lt(moved_marker.distance_to(moved_actor + Vector2(16.0, 34.56)), 0.01,
		"battle marker follows the moving actor's lower body")

	var replay := _mount("tile.qinghe.bamboo_road")
	assert_true(replay.advance_actors(1.0))
	assert_lt(replay.actor_position("林间哨探").distance_to(moved_actor), 0.01,
		"authored patrol motion has no RNG or frame-history dependency")


func test_hostile_awareness_warns_without_automatically_starting_battle() -> void:
	var screen := _mount("tile.qinghe.bamboo_road")
	watch_signals(screen)
	assert_eq(screen.hostile_warning(), "")
	var target := screen.actor_position("林间哨探") - Vector2(45.0, 0.0)
	_walk_points(screen, [Vector2(1114, 671), Vector2(1114, 627)],
		"approach the scout from the clear pavilion south bay")
	assert_true(screen.try_move(target - screen.player_position()))
	assert_string_contains(screen.hostile_warning(), "林间哨探")
	assert_signal_not_emitted(screen, "encounter_action_requested",
		"awareness is feedback only; battle still requires explicit engagement")


func test_main_routes_narrative_scavenge_and_battle_through_existing_authorities() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child_autofree(main)
	main.set("_state", _state_at("tile.qinghe.bamboo_road"))
	main.call("_goto_world")
	(main.current_screen() as SkeletonWorldScreen).encounter_enter_requested.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)

	var encounter := main.current_screen() as SkeletonEncounterTileScreen
	_move_to_action(encounter, "explore")
	var explored_from := encounter.player_position()
	encounter.encounter_action_requested.emit("explore")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_string_contains((main.current_screen().get_node("%Receipt") as Label).text, "绳痕")
	assert_eq((main.current_screen() as SkeletonEncounterTileScreen).player_position(), explored_from,
		"narrative refresh keeps local exploration position")

	encounter = main.current_screen() as SkeletonEncounterTileScreen
	_move_to_action(encounter, "forage")
	encounter.encounter_action_requested.emit("forage")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_true((main.game_state()[SkeletonGameState.SCAVENGED_KEY] as Dictionary).has(
		"tile.qinghe.bamboo_road"), "foraging must use the canonical scavenge ledger")

	encounter = main.current_screen() as SkeletonEncounterTileScreen
	_move_to_action(encounter, "engage")
	var battle_from := encounter.player_position()
	encounter.encounter_action_requested.emit("engage")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	var battle := main.current_screen() as SkeletonBattleScreen
	assert_eq(String(battle.get("_return_screen")), SkeletonScreen.ENCOUNTER)
	battle.navigate_requested.emit(SkeletonScreen.ENCOUNTER)
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_eq((main.current_screen() as SkeletonEncounterTileScreen).player_position(), battle_from,
		"battle return keeps local exploration position")
	(main.current_screen() as SkeletonEncounterTileScreen).encounter_exit_requested.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(main.get("_encounter_position") as Vector2, battle_from,
		"explicit atlas visits retain local position only in Main's transient cache")


func test_existing_standing_boss_requires_real_nearby_map_action_after_remote_panel_removal() -> void:
	var state := SkeletonGameState.new_hex_game(27)
	state["player_tile"] = SkeletonGameState.BOSS_TILE
	state["world"]["tiles"][SkeletonGameState.BOSS_TILE]["visibility"] = "known"
	assert_true(SkeletonGameState.is_valid(state))
	assert_true(SaveManager.save(TEST_SAVE_DIR, state))
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	main.set("_state", state.duplicate(true))
	main.set("_last_saved_state", state.duplicate(true))
	main.call("_goto_encounter")
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	var before := StateHash.of(main.game_state())
	var slots := _save_slot_bytes()
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	assert_false(screen.interaction_available("challenge_boss"))
	screen.encounter_action_requested.emit("challenge_boss")
	assert_push_error("行动未知或已过期")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_save_slot_bytes(), slots)
	assert_eq(rng.snapshot_cursors(), cursors)
	_move_to_action(screen, "challenge_boss")
	assert_true(screen.interaction_available("challenge_boss"))
	_action_button(screen, "challenge_boss").pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	assert_eq(main.current_screen().get("_presentation_role"), SkeletonMain.BATTLE_ROLE_MAIN,
		"standing boss retains its existing completion/reward transaction role")
	assert_eq(main.current_screen().get("_world_encounter_id"), SkeletonGameState.BOSS_ENC)


func test_main_rejects_forged_action_without_state_or_rng_changes() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	main.set("_state", _state_at("tile.qinghe.bamboo_road"))
	main.call("_goto_encounter")
	var before_state := StateHash.of(main.game_state())
	var before_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	(main.current_screen() as SkeletonEncounterTileScreen).encounter_action_requested.emit("engage")
	assert_push_error("行动未知或已过期")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER,
		"a real but remote hotspot cannot be invoked by forging its known id")
	(main.current_screen() as SkeletonEncounterTileScreen).encounter_action_requested.emit("forged")
	assert_push_error("行动未知或已过期")
	assert_eq(StateHash.of(main.game_state()), before_state)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), before_rng)
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)


func test_mass_grave_readiness_uses_live_source_without_writing_or_opening_rt() -> void:
	var state := _mass_grave_state()
	assert_true(SkeletonGameState.is_valid(state))
	assert_true(SaveManager.save(TEST_SAVE_DIR, state))
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	main.set("_state", state.duplicate(true))
	main.set("_last_saved_state", state.duplicate(true))
	main.call("_goto_encounter")
	var encounter := main.current_screen() as SkeletonEncounterTileScreen
	var readiness := encounter.get_node("%RtReadiness") as Button
	assert_true(readiness.visible)
	assert_true(readiness.disabled, "the inspection must require the actual engage hotspot")
	var before_hash := StateHash.of(main.game_state())
	var before_slots := _save_slot_bytes()
	var rng := main.call("_get_world_rng") as RngService
	var before_rng := rng.snapshot_cursors()
	encounter.rt_readiness_requested.emit("engage")
	assert_push_error("encounter hotspot is stale or unavailable")
	assert_null(main.get("_d01_readiness_view"))
	assert_eq(_save_slot_bytes(), before_slots)

	_move_to_action(encounter, "engage")
	assert_true(encounter.interaction_available("engage"))
	assert_false(readiness.disabled)
	readiness.pressed.emit()
	var view := main.get("_d01_readiness_view") as D01EncounterReadinessView
	assert_not_null(view)
	if view == null:
		return
	var facts := (view.get_node("%Facts") as Label).text
	assert_string_contains((view.get_node("%Status") as Label).text, "迎战来源可用")
	assert_string_contains(facts, "陈羽当前气血")
	assert_string_contains(facts, "内力")
	assert_string_contains(facts, "已装备")
	assert_string_contains(facts, "对阵")
	assert_string_contains(facts, "盗尸贼")
	assert_string_contains(facts, "战场：18×12 · 中央墓门、西侧石阶、东侧浅渠石桥")
	assert_string_contains(facts, "实时移动与出招")
	assert_false(facts.contains(D01Readiness.TRIGGER_ID))
	assert_false(facts.contains("实时阻碍"))
	assert_false(facts.contains("柳叶飞刀需控制者"))
	assert_false(view.has_signal("start_requested"))
	assert_true((encounter.get_node("%Exit") as Button).disabled)
	assert_eq((encounter.get_node("%Exit") as Button).focus_mode, Control.FOCUS_NONE)
	encounter.encounter_exit_requested.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER,
		"the overlay blocks the underlying Exit intent")
	encounter.encounter_action_requested.emit("engage")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER,
		"the underlying battle hotspot cannot fire through the modal")
	assert_eq(StateHash.of(main.game_state()), before_hash)
	assert_eq(rng.snapshot_cursors(), before_rng)
	assert_eq(_save_slot_bytes(), before_slots)
	(view.get_node("%Close") as Button).pressed.emit()
	await get_tree().process_frame
	assert_null(main.get("_d01_readiness_view"))
	assert_true(readiness.has_focus())
	assert_eq(_save_slot_bytes(), before_slots)

	var engage_key := InputEventKey.new()
	engage_key.keycode = KEY_E
	engage_key.pressed = true
	encounter._unhandled_key_input(engage_key)
	assert_eq(main.current_screen_id(), SkeletonMain.RT_PENDING_SCREEN_ID,
		"after inspection closes, the E callback enters the saved route without using a detached viewport")
	var session := main.mounted_rt_session()
	assert_not_null(session)
	if session != null:
		assert_eq(session.scene_file_path, "res://game/battle/d01_large_world_encounter_session.tscn")
		assert_eq(session.state["board"]["width"], 18)
		assert_eq(session.state["board"]["height"], 12)
	var active: Dictionary = main.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]
	assert_eq(active["schema_version"], SkeletonGameState.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION)
	assert_eq(active["trigger_id"], D01Readiness.TRIGGER_ID)
	assert_eq(active["participant_map"], {"player": "player",
		"robber_a": "npc.qinghe.grave_robber_a", "robber_b": "npc.qinghe.grave_robber_b"})
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()),
		main.game_state(), "hotspot allocation and opening policy are saved before the view advances")


func test_readiness_cancel_survives_synchronous_host_detach_and_held_preview_is_truthful() -> void:
	var view := preload("res://game/battle/d01_encounter_readiness_view.tscn").instantiate() \
		as D01EncounterReadinessView
	add_child_autofree(view)
	view.present_ordinary_preview({"hp": 7, "hp_max": 120, "qi": 2, "qi_cap": 60},
		[{"display_name": "盗尸贼", "hp": 65}], ["旧铁剑"], false)
	assert_string_contains((view.get_node("%Status") as Label).text, "尚未开放")
	assert_string_contains((view.get_node("%Facts") as Label).text, "7/120")
	assert_string_contains((view.get_node("%Facts") as Label).text, "旧铁剑")
	view.close_requested.connect(func() -> void: remove_child(view))
	var cancel := InputEventAction.new()
	cancel.action = "ui_cancel"
	cancel.pressed = true
	view._unhandled_key_input(cancel)
	assert_null(view.get_parent(), "cancel handles its viewport before the host synchronously detaches it")
	view.queue_free()


func test_mass_grave_inspection_keeps_current_qi_outside_legacy_setup_hash() -> void:
	var state := _mass_grave_state()
	assert_true(SkeletonGameState.is_valid(state))
	var setup := SkeletonMain.world_battle_setup(D01Readiness.TRIGGER_ID, state, {})
	var first: Dictionary = D01Readiness.inspect(state, D01Readiness.TRIGGER_ID, setup)
	assert_true(first["ok"])
	assert_false(first["route_ready"])
	assert_eq((first["roster"] as Array).size(), 3)
	assert_eq((first["source_profiles"] as Array).size(), 3)
	assert_ne(String(first["source_definitions_hash"]), "")
	assert_ne(String(first["source_profiles_hash"]), "")
	assert_eq((first["blockers"] as Array).size(), 2)
	assert_eq(first["authored_topology_id"], D01Readiness.AUTHORED_TOPOLOGY_ID)
	assert_ne(String(first["authored_arena_hash"]), "")
	assert_ne(String(first["geometry_projection_hash"]), "")
	assert_eq(first["geometry"]["board"]["terrain"],
		["...", "...", "#.#", "...", "...", "..."])
	assert_eq((first["blockers"] as Array).map(func(row: Dictionary) -> String:
		return String(row["code"])), ["group_mapping", "world_route"])
	assert_eq(int(first["player_resources"]["qi"]), 60)
	var lower_qi := state.duplicate(true)
	(lower_qi["player"] as Dictionary)[SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 19
	assert_true(SkeletonGameState.is_valid(lower_qi))
	var second_setup := SkeletonMain.world_battle_setup(D01Readiness.TRIGGER_ID, lower_qi, {})
	var second: Dictionary = D01Readiness.inspect(lower_qi, D01Readiness.TRIGGER_ID,
		second_setup)
	assert_true(second["ok"])
	assert_eq(first["template_hash"], second["template_hash"])
	assert_eq(first["setup_hash"], second["setup_hash"],
		"legacy encounter setup has no durable current-Qi field")
	assert_eq(first["source_definitions_hash"], second["source_definitions_hash"])
	assert_eq(first["source_profiles_hash"], second["source_profiles_hash"])
	assert_eq(first["arena_hash"], second["arena_hash"])
	assert_eq(int(second["player_resources"]["qi"]), 19)
	var wounded := state.duplicate(true)
	((wounded["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 95
	assert_true(SkeletonGameState.is_valid(wounded))
	var wounded_setup := SkeletonMain.world_battle_setup(D01Readiness.TRIGGER_ID, wounded, {})
	var third: Dictionary = D01Readiness.inspect(wounded, D01Readiness.TRIGGER_ID,
		wounded_setup)
	assert_true(third["ok"])
	assert_eq(first["template_hash"], third["template_hash"])
	assert_eq(first["arena_hash"], third["arena_hash"])
	assert_ne(first["setup_hash"], third["setup_hash"],
		"current world HP is injected into the assembled encounter")
	assert_eq(first["source_definitions_hash"], third["source_definitions_hash"])
	assert_ne(first["source_profiles_hash"], third["source_profiles_hash"],
		"the live participant projection changes with current HP")
	assert_eq(int(third["player_resources"]["hp"]), 95)
	var item_defs := SkeletonGameState.load_item_defs()
	var equipped := state.duplicate(true)
	(equipped["inventory"]["owned"] as Dictionary)["item.weapon.old_iron_sword"] = 1
	var sword: LtItemDef = item_defs["item.weapon.old_iron_sword"]
	var equip_deltas: Variant = LtLootLedger.equip(equipped, sword, "main_hand")
	assert_not_null(equip_deltas)
	equipped = Reducer.apply(equipped, equip_deltas) as Dictionary
	assert_true(SkeletonGameState.is_valid(equipped))
	var equipped_setup := SkeletonMain.world_battle_setup(D01Readiness.TRIGGER_ID,
		equipped, item_defs)
	var fourth: Dictionary = D01Readiness.inspect(equipped, D01Readiness.TRIGGER_ID,
		equipped_setup)
	assert_true(fourth["ok"])
	assert_eq(first["template_hash"], fourth["template_hash"])
	assert_eq(first["arena_hash"], fourth["arena_hash"])
	assert_ne(first["source_definitions_hash"], fourth["source_definitions_hash"],
		"the equipped Beishui status definition joins the selected source dependency closure")
	assert_ne(first["source_profiles_hash"], fourth["source_profiles_hash"])
	var equipped_player: Dictionary = (fourth["source_profiles"] as Array)[0]
	assert_eq(int(equipped_player["stats"]["attack"]),
		int(state["player"]["stats"]["attack"]) + 8,
		"the live source setup projects the real sword bonus once")
	assert_eq(int(equipped_player["stats"]["speed"]),
		int(state["player"]["stats"]["speed"]) - 1)
	assert_eq((equipped_player["statuses"] as Array).size(), 1,
		"the live source profile retains the sword's granted status")
	assert_eq(String((equipped_player["statuses"] as Array)[0]["status_id"]),
		"status.beishui")
	var equipped_libs := BattleAssembler.load_libs()
	var missing_equipped_status_libs := equipped_libs.duplicate()
	var without_beishui: Dictionary = (equipped_libs["statuses"] as Dictionary).duplicate()
	without_beishui.erase("status.beishui")
	missing_equipped_status_libs["statuses"] = without_beishui
	var missing_equipped_status: Dictionary = D01Readiness.project_source_profiles(
		equipped_setup.to_dict(), missing_equipped_status_libs)
	assert_false(missing_equipped_status["ok"],
		"an equipped current status needs its source definition")
	assert_string_contains(String(missing_equipped_status["diagnostic"]), "status.beishui")
	var changed_equipped_status_libs := equipped_libs.duplicate()
	var changed_equipped_statuses: Dictionary = (equipped_libs["statuses"] as Dictionary).duplicate()
	var changed_beishui: StatusDef = (changed_equipped_statuses["status.beishui"]
		as StatusDef).duplicate_def()
	changed_beishui.low_hp_attack_ramp = 61
	changed_equipped_statuses["status.beishui"] = changed_beishui
	changed_equipped_status_libs["statuses"] = changed_equipped_statuses
	var wrong_equipped_status: Dictionary = D01Readiness.project_source_profiles(
		equipped_setup.to_dict(), changed_equipped_status_libs)
	assert_false(wrong_equipped_status["ok"])
	assert_string_contains(String(wrong_equipped_status["diagnostic"]), "status.beishui")
	assert_eq(int(equipped["player"]["stats"]["attack"]),
		int(state["player"]["stats"]["attack"]),
		"inspection does not rewrite durable base stats")


func test_mass_grave_source_profiles_pin_two_distinct_robbers_and_exact_skill_rule() -> void:
	var state := _mass_grave_state()
	var setup := SkeletonMain.world_battle_setup(D01Readiness.TRIGGER_ID, state, {})
	assert_not_null(setup)
	var before := StateHash.of(state)
	var libs := BattleAssembler.load_libs()
	var projected: Dictionary = D01Readiness.project_source_profiles(setup.to_dict(), libs)
	assert_true(projected["ok"])
	var profiles: Array = projected["source_profiles"]
	assert_eq(profiles.size(), 3)
	assert_eq(profiles[0]["unit_id"], "player")
	assert_eq(profiles[0]["slots"].size(), 4,
		"the player keeps the actual selected world build")
	assert_eq(profiles[0]["passive_id"], "mindlaw.tiebushan")
	assert_ne(String(profiles[0]["passive_hash"]), "")
	assert_eq(profiles[1]["unit_id"], "robber_a")
	assert_eq(profiles[2]["unit_id"], "robber_b")
	assert_eq(profiles[1]["character_id"], "npc.qinghe.grave_robber_a")
	assert_eq(profiles[2]["character_id"], "npc.qinghe.grave_robber_b")
	assert_eq(profiles[1]["loadout_id"], D01Readiness.ENEMY_LOADOUT)
	assert_eq(profiles[2]["loadout_id"], D01Readiness.ENEMY_LOADOUT)
	assert_eq(profiles[1]["stance"], "kill")
	assert_eq(profiles[2]["stance"], "kill")
	assert_eq(profiles[1]["passive_id"], "")
	assert_eq(profiles[2]["passive_id"], "")
	assert_eq(profiles[1]["stats"]["hp"], 120)
	assert_eq(profiles[2]["stats"]["hp"], 120)
	assert_eq(profiles[1]["stats"]["speed"], 8)
	assert_eq(profiles[2]["stats"]["speed"], 7)
	assert_eq(profiles[1]["qi_regen"], 1)
	assert_eq(profiles[2]["qi_regen"], 1)
	assert_eq(profiles[1]["roles"], [])
	assert_eq(profiles[2]["roles"], [])
	for index in [1, 2]:
		var slots: Array = profiles[index]["slots"]
		assert_eq(slots.size(), 1)
		assert_eq(slots[0]["skill_id"], D01Readiness.ENEMY_SKILL)
		assert_eq(slots[0]["display_name"], "柳叶飞刀")
		assert_eq(slots[0]["target_rule"], "nearest_enemy",
			"the robber source must not inherit the B01 player card's priority_controller")
		assert_eq(slots[0]["action_type"], "attack")
		assert_eq(slots[0]["range"], 3)
		assert_eq(slots[0]["power"], 60)
		assert_eq(slots[0]["qi_cost"], 0)
		assert_eq(slots[0]["cooldown"], 0)
		assert_ne(String(slots[0]["skill_hash"]), "")
	assert_eq(profiles[1]["slots"][0]["skill_hash"],
		profiles[2]["slots"][0]["skill_hash"],
		"one static skill definition can back two distinct battle actors")
	var expected_skills: Dictionary = {}
	for slot_value: Variant in profiles[0]["slots"]:
		var skill_id := String((slot_value as Dictionary)["skill_id"])
		expected_skills[skill_id] = (libs["skills"][skill_id] as SkillDef).to_dict()
	expected_skills[D01Readiness.ENEMY_SKILL] = (
		libs["skills"][D01Readiness.ENEMY_SKILL] as SkillDef).to_dict()
	var expected_loadouts := {}
	expected_loadouts[String(profiles[0]["loadout_id"])] = (
		libs["loadouts"][profiles[0]["loadout_id"]] as LoadoutDef).to_dict()
	expected_loadouts[D01Readiness.ENEMY_LOADOUT] = (
		libs["loadouts"][D01Readiness.ENEMY_LOADOUT] as LoadoutDef).to_dict()
	var expected_definitions_hash := StateHash.of({
		"loadouts": expected_loadouts,
		"skills": expected_skills,
		"mindlaws": {"mindlaw.tiebushan": (libs["mindlaws"]["mindlaw.tiebushan"]
			as MindlawDef).to_dict()},
		"statuses": {"status.chill": (libs["statuses"]["status.chill"]
			as StatusDef).to_dict()},
	})
	assert_eq(projected["source_definitions_hash"], expected_definitions_hash,
		"the baseline source fingerprint includes its selected passive and Hantan status")
	assert_eq(StateHash.of(state), before)
	var inspected: Dictionary = D01Readiness.inspect(state, D01Readiness.TRIGGER_ID, setup)
	assert_true(inspected["ok"])
	assert_false(inspected["route_ready"])
	assert_eq(inspected["source_profiles"], profiles)
	assert_eq(inspected["source_definitions_hash"], projected["source_definitions_hash"])
	assert_eq(inspected["source_profiles_hash"], projected["source_profiles_hash"])
	var target_gaps: Array = inspected["source_target_gaps"]
	assert_eq(target_gaps.size(), 1,
		"the current robber roster has no controller for Chen Yu's source Liuye slot")
	assert_eq(target_gaps[0]["unit_id"], "player")
	assert_eq(target_gaps[0]["skill_id"], D01Readiness.ENEMY_SKILL)
	assert_eq(target_gaps[0]["target_rule"], "priority_controller")
	assert_eq(target_gaps[0]["required_role"], TargetRules.ROLE_CONTROLLER)
	var hypothetical_controller: Array = profiles.duplicate(true)
	(hypothetical_controller[1]["roles"] as Array).append(TargetRules.ROLE_CONTROLLER)
	assert_eq(D01Readiness.source_role_target_gaps(hypothetical_controller), [],
		"the role gap is computed from the source roster rather than hardcoded by encounter")
	assert_eq(StateHash.of(state), before)


func test_mass_grave_source_profiles_fail_closed_on_loadout_skill_and_roster_drift() -> void:
	var state := _mass_grave_state()
	var before := StateHash.of(state)
	var setup := SkeletonMain.world_battle_setup(D01Readiness.TRIGGER_ID, state, {})
	assert_not_null(setup)
	var setup_data := setup.to_dict()
	var libs := BattleAssembler.load_libs()
	var loadouts: Dictionary = (libs["loadouts"] as Dictionary).duplicate()
	var missing_loadout_libs := libs.duplicate()
	loadouts.erase(D01Readiness.ENEMY_LOADOUT)
	missing_loadout_libs["loadouts"] = loadouts
	var missing_loadout: Dictionary = D01Readiness.project_source_profiles(
		setup_data, missing_loadout_libs)
	assert_false(missing_loadout["ok"])
	assert_string_contains(String(missing_loadout["diagnostic"]), "loadout")
	assert_eq(missing_loadout["source_profiles"], [])

	var changed_loadout_libs := libs.duplicate()
	var changed_loadouts: Dictionary = (libs["loadouts"] as Dictionary).duplicate()
	var changed_loadout: LoadoutDef = (changed_loadouts[D01Readiness.ENEMY_LOADOUT]
		as LoadoutDef).duplicate_def()
	(changed_loadout.slots[0] as Dictionary)["target_rule"] = "priority_controller"
	changed_loadouts[D01Readiness.ENEMY_LOADOUT] = changed_loadout
	changed_loadout_libs["loadouts"] = changed_loadouts
	var wrong_target: Dictionary = D01Readiness.project_source_profiles(
		setup_data, changed_loadout_libs)
	assert_false(wrong_target["ok"])
	assert_string_contains(String(wrong_target["diagnostic"]), "Liuye")
	var changed_lightness_libs := libs.duplicate()
	var lightness_loadouts: Dictionary = (libs["loadouts"] as Dictionary).duplicate()
	var unsupported_lightness: LoadoutDef = (lightness_loadouts[D01Readiness.ENEMY_LOADOUT]
		as LoadoutDef).duplicate_def()
	unsupported_lightness.lightness_id = "skill.lightness.unknown"
	lightness_loadouts[D01Readiness.ENEMY_LOADOUT] = unsupported_lightness
	changed_lightness_libs["loadouts"] = lightness_loadouts
	var wrong_lightness: Dictionary = D01Readiness.project_source_profiles(
		setup_data, changed_lightness_libs)
	assert_false(wrong_lightness["ok"])
	assert_string_contains(String(wrong_lightness["diagnostic"]), "lightness")

	var missing_skill_libs := libs.duplicate()
	var missing_skills: Dictionary = (libs["skills"] as Dictionary).duplicate()
	missing_skills.erase(D01Readiness.ENEMY_SKILL)
	missing_skill_libs["skills"] = missing_skills
	var missing_skill: Dictionary = D01Readiness.project_source_profiles(
		setup_data, missing_skill_libs)
	assert_false(missing_skill["ok"])
	assert_string_contains(String(missing_skill["diagnostic"]), "skill")

	var changed_skill_libs := libs.duplicate()
	var changed_skills: Dictionary = (libs["skills"] as Dictionary).duplicate()
	var changed_skill: SkillDef = (changed_skills[D01Readiness.ENEMY_SKILL]
		as SkillDef).duplicate_def()
	changed_skill.power = 59
	changed_skills[D01Readiness.ENEMY_SKILL] = changed_skill
	changed_skill_libs["skills"] = changed_skills
	var wrong_power: Dictionary = D01Readiness.project_source_profiles(
		setup_data, changed_skill_libs)
	assert_false(wrong_power["ok"])
	assert_string_contains(String(wrong_power["diagnostic"]), "Liuye")

	var missing_passive_libs := libs.duplicate()
	var missing_mindlaws: Dictionary = (libs["mindlaws"] as Dictionary).duplicate()
	missing_mindlaws.erase("mindlaw.tiebushan")
	missing_passive_libs["mindlaws"] = missing_mindlaws
	var missing_passive: Dictionary = D01Readiness.project_source_profiles(
		setup_data, missing_passive_libs)
	assert_false(missing_passive["ok"])
	assert_string_contains(String(missing_passive["diagnostic"]), "mindlaw")
	assert_eq(missing_passive["source_profiles"], [])

	var changed_passive_libs := libs.duplicate()
	var changed_mindlaws: Dictionary = (libs["mindlaws"] as Dictionary).duplicate()
	var changed_passive: MindlawDef = (changed_mindlaws["mindlaw.tiebushan"]
		as MindlawDef).duplicate_def()
	changed_passive.charges_per_battle = 2
	changed_mindlaws["mindlaw.tiebushan"] = changed_passive
	changed_passive_libs["mindlaws"] = changed_mindlaws
	var wrong_passive: Dictionary = D01Readiness.project_source_profiles(
		setup_data, changed_passive_libs)
	assert_false(wrong_passive["ok"])
	assert_string_contains(String(wrong_passive["diagnostic"]), "mindlaw")

	var missing_status_libs := libs.duplicate()
	var missing_statuses: Dictionary = (libs["statuses"] as Dictionary).duplicate()
	missing_statuses.erase("status.chill")
	missing_status_libs["statuses"] = missing_statuses
	var missing_status: Dictionary = D01Readiness.project_source_profiles(
		setup_data, missing_status_libs)
	assert_false(missing_status["ok"])
	assert_string_contains(String(missing_status["diagnostic"]), "status.chill")
	assert_eq(missing_status["source_profiles"], [])

	var changed_status_libs := libs.duplicate()
	var changed_statuses: Dictionary = (libs["statuses"] as Dictionary).duplicate()
	var changed_chill: StatusDef = (changed_statuses["status.chill"]
		as StatusDef).duplicate_def()
	changed_chill.stat_mods["speed"] = -3
	changed_statuses["status.chill"] = changed_chill
	changed_status_libs["statuses"] = changed_statuses
	var wrong_chill: Dictionary = D01Readiness.project_source_profiles(
		setup_data, changed_status_libs)
	assert_false(wrong_chill["ok"])
	assert_string_contains(String(wrong_chill["diagnostic"]), "status.chill")

	var stale_setup := setup_data.duplicate(true)
	(stale_setup["units"][2] as Dictionary)["id"] = "robber_unknown"
	var stale_roster: Dictionary = D01Readiness.project_source_profiles(stale_setup, libs)
	assert_false(stale_roster["ok"])
	assert_string_contains(String(stale_roster["diagnostic"]), "identity")
	assert_eq(StateHash.of(state), before,
		"all failed source projections leave the world untouched")


func test_mass_grave_selected_passive_effect_and_slot_condition_statuses_are_required() -> void:
	var state := _mass_grave_state()
	var before := StateHash.of(state)
	var setup := SkeletonMain.world_battle_setup(D01Readiness.TRIGGER_ID, state, {})
	var alternate := setup.to_dict().duplicate(true)
	(alternate["units"][0] as Dictionary)["loadout_id"] = "npc.qinghe.chen_yu.oneshot"
	var libs := BattleAssembler.load_libs()
	var projected: Dictionary = D01Readiness.project_source_profiles(alternate, libs)
	assert_true(projected["ok"])
	assert_eq(projected["source_profiles"][0]["passive_id"], "mindlaw.huiyan_jue")
	for required_status in ["status.qinghe.huiyan", "status.qinghe.jingang_bufang"]:
		var missing_libs := libs.duplicate()
		var missing_statuses: Dictionary = (libs["statuses"] as Dictionary).duplicate()
		missing_statuses.erase(required_status)
		missing_libs["statuses"] = missing_statuses
		var missing: Dictionary = D01Readiness.project_source_profiles(alternate, missing_libs)
		assert_false(missing["ok"], required_status)
		assert_string_contains(String(missing["diagnostic"]), required_status)
	assert_eq(StateHash.of(state), before)


func test_mass_grave_readiness_retirement_disconnects_old_view_and_screen() -> void:
	var state := _mass_grave_state()
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	main.set("_state", state)
	main.call("_goto_encounter")
	var retired_screen := main.current_screen() as SkeletonEncounterTileScreen
	_move_to_action(retired_screen, "engage")
	(retired_screen.get_node("%RtReadiness") as Button).pressed.emit()
	var retired_view := main.get("_d01_readiness_view") as D01EncounterReadinessView
	assert_not_null(retired_view)
	if retired_view == null:
		return
	var before := StateHash.of(main.game_state())
	main.call("_goto_world")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_null(main.get("_d01_readiness_view"))
	retired_view.close_requested.emit()
	retired_screen.rt_readiness_requested.emit("engage")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD,
		"retired callbacks cannot reopen the inspection or navigate")
	assert_eq(StateHash.of(main.game_state()), before)
	await get_tree().process_frame
	assert_false(is_instance_valid(retired_view), "old overlay is freed with its screen")
