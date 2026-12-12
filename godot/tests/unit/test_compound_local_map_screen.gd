extends GutTest
## Authored walking and local-room integration. These are synthetic engine-input
## tests, not human controller or visual-quality acceptance.

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const TEST_SAVE_DIR := "user://test_compound_local_map_saves"
const MASS_GRAVE := "tile.qinghe.mass_grave"


func before_each() -> void:
	_wipe_test_saves()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_test_saves()


func _wipe_test_saves() -> void:
	var directory := DirAccess.open(TEST_SAVE_DIR)
	if directory == null:
		return
	for filename in directory.get_files():
		directory.remove(filename)
	DirAccess.remove_absolute(ProjectSettings.globalize_path(TEST_SAVE_DIR))


func _save_slot_bytes() -> Dictionary:
	var bytes: Dictionary = {}
	var directory := DirAccess.open(TEST_SAVE_DIR)
	if directory == null:
		return bytes
	for filename in directory.get_files():
		bytes[filename] = FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join(filename))
	return bytes


func _state_at(tile_id: String) -> Dictionary:
	# Initialization-only fixture; this does not claim a continuous paid journey.
	var state := SkeletonGameState.new_hex_game(27)
	state["player_tile"] = tile_id
	(state["world"]["tiles"][tile_id] as Dictionary)["visibility"] = "known"
	return state


func _mount(state: Dictionary, template_override: Dictionary = {}) -> SkeletonEncounterTileScreen:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	var context := SkeletonMain.encounter_context(state)
	if not template_override.is_empty():
		context["template"] = template_override
	screen.enter(context)
	viewport.add_child(screen)
	return screen


func _mount_main(state: Dictionary) -> SkeletonMain:
	assert_true(SkeletonGameState.is_valid(state))
	assert_true(SaveManager.save(TEST_SAVE_DIR, state))
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	main.set("_state", state.duplicate(true))
	main.set("_last_saved_state", state.duplicate(true))
	main.call("_goto_encounter")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	return main


func _vector(point: Array) -> Vector2:
	return Vector2(float(point[0]), float(point[1]))


## Walking uses the actual movement API, which samples collision at <=4px.
## Every declared waypoint must be reached; a partial move cannot count as a route.
func _walk_points(screen: SkeletonEncounterTileScreen, points: Array, label: String) -> bool:
	for index in points.size():
		var target := _vector(points[index] as Array)
		var displacement := target - screen.player_position()
		if not displacement.is_zero_approx():
			assert_true(screen.try_move(displacement), "%s step %d starts" % [label, index])
		var reached := screen.player_position().distance_to(target) <= 0.01
		assert_true(reached, "%s step %d must reach %s, actual %s" % [
			label, index, target, screen.player_position()])
		if not reached:
			return false
	return true


func _route_slice(template: Dictionary, path_index: int, first: int, last: int) -> Array:
	var points: Array = template["route_paths"][path_index]["points"]
	var selected: Array = []
	var stride := 1 if last >= first else -1
	var index := first
	while true:
		selected.append((points[index] as Array).duplicate())
		if index == last:
			break
		index += stride
	return selected


func _walk_route(screen: SkeletonEncounterTileScreen, template: Dictionary,
		path_index: int, first: int, last: int, label: String) -> bool:
	return _walk_points(screen, _route_slice(template, path_index, first, last), label)


func _walk_full_route(screen: SkeletonEncounterTileScreen, template: Dictionary,
		path_index: int, reverse: bool = false) -> bool:
	var count := (template["route_paths"][path_index]["points"] as Array).size()
	return _walk_route(screen, template, path_index, count - 1 if reverse else 0,
		0 if reverse else count - 1, "route %d%s" % [path_index, " return" if reverse else ""])


func _at_location(screen: SkeletonEncounterTileScreen, location: Dictionary) -> void:
	var raw: Array = location["bounds"]
	var bounds := Rect2(float(raw[0]), float(raw[1]), float(raw[2]), float(raw[3]))
	assert_true(bounds.has_point(screen.player_position() + SkeletonEncounterTileScreen.PLAYER_SIZE * 0.5),
		String(location["id"]) + " is reached by actual walking")
	assert_string_contains((screen.get_node("%Subtitle") as Label).text, String(location["display_name"]))


func _walk_to_hut(screen: SkeletonEncounterTileScreen) -> bool:
	var template := screen.encounter_template()
	return _walk_full_route(screen, template, 1) \
		and _walk_route(screen, template, 0, 3, 2, "western junction") \
		and _walk_full_route(screen, template, 5)


func _joy(screen: SkeletonEncounterTileScreen, button: JoyButton) -> void:
	var event := InputEventJoypadButton.new()
	event.button_index = button
	event.pressed = true
	screen.call("_input", event)


func _key(screen: SkeletonEncounterTileScreen, key: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = key
	event.pressed = true
	screen.call("_input", event)


func _assert_unchanged(main: SkeletonMain, state_hash: String, rng: RngService,
		cursors: Dictionary, save_bytes: Dictionary) -> void:
	assert_eq(StateHash.of(main.game_state()), state_hash)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(_save_slot_bytes(), save_bytes)


## The authored Eastern and Bamboo recipes use source feet and named routes. Generic field
## route indices below remain the unchanged regression path for the other maps.
func _walk_feet(screen: SkeletonEncounterTileScreen, points: Array, label: String) -> bool:
	var body_points: Array = []
	var start := screen.player_position()
	for point: Array in points:
		var body := _vector(point) - SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
		# Bounded ordinary movement requests avoid accumulated float32 drift from
		# a single 400+px sweep. Every chunk retains the same exact reach check.
		var chunks := maxi(1, int(ceil(start.distance_to(body) / 64.0)))
		for index in range(1, chunks + 1):
			var sample := start.lerp(body, float(index) / float(chunks))
			body_points.append([sample.x, sample.y])
		start = body
	return _walk_points(screen, body_points, label)


func _named_feet_route(screen: SkeletonEncounterTileScreen, template: Dictionary,
		key: String, first: int, last: int) -> bool:
	for index in (template["route_paths"] as Array).size():
		if (template["route_paths"][index] as Dictionary).get("key", "") == key:
			return _walk_feet(screen, _route_slice(template, index, first, last), key)
	assert_true(false, "authored source route missing: " + key)
	return false


func _walk_authored_eastern_locations(screen: SkeletonEncounterTileScreen, template: Dictionary) -> bool:
	if not _walk_feet(screen, [[1032, 622]], "accepted spawn to original pantry") \
			or not _named_feet_route(screen, template, "farm_pantry_approach", 2, 0) \
			or not _walk_feet(screen, [[640, 512]], "terrace anchor"):
		return false
	_at_location(screen, template["local_locations"][0] as Dictionary)
	if not _named_feet_route(screen, template, "north_terrace_route", 3, 4) \
			or not _named_feet_route(screen, template, "north_alternative_crossing", 0, 8) \
			or not _named_feet_route(screen, template, "west_station_stone_bridge", 12, 11) \
			or not _walk_feet(screen, [[2432, 1536]], "stone bridge anchor"):
		return false
	_at_location(screen, template["local_locations"][2] as Dictionary)
	if not _named_feet_route(screen, template, "west_station_stone_bridge", 10, 6) \
			or not _named_feet_route(screen, template, "south_court_farm_loop", 7, 6):
		return false
	_at_location(screen, template["local_locations"][1] as Dictionary)
	if not _named_feet_route(screen, template, "south_court_farm_loop", 6, 0) \
			or not _named_feet_route(screen, template, "keeper_approach", 3, 5):
		return false
	_at_location(screen, template["local_locations"][3] as Dictionary)
	return true


func _walk_authored_bamboo_locations(screen: SkeletonEncounterTileScreen, template: Dictionary) -> bool:
	if not _walk_feet(screen, [[1134, 704]], "Bamboo cold spawn to pavilion south bay") \
			or not _named_feet_route(screen, template, "stone_approach_to_existing_location", 0, 4):
		return false
	_at_location(screen, template["local_locations"][0] as Dictionary)
	if not _named_feet_route(screen, template, "stone_approach_to_existing_location", 4, 0) \
			or not _named_feet_between(screen, template, "main_forest_pavilion_to_east", [1134, 704], [1536, 864]) \
			or not _named_feet_between(screen, template, "herb_slope_central_path", [1536, 864], [1536, 1024]):
		return false
	_at_location(screen, template["local_locations"][1] as Dictionary)
	if not _named_feet_between(screen, template, "herb_slope_central_path", [1536, 1024], [1744, 1248]) \
			or not _named_feet_between(screen, template, "main_forest_pavilion_to_east", [1744, 1248], [2432, 1264]) \
			or not _named_feet_route(screen, template, "shrine_south_loop", 0, 2):
		return false
	_at_location(screen, template["local_locations"][2] as Dictionary)
	if not _named_feet_route(screen, template, "shrine_south_loop", 2, 0) \
			or not _named_feet_between(screen, template, "main_forest_pavilion_to_east", [2432, 1264], [336, 816]) \
			or not _named_feet_route(screen, template, "keeper_approach", 0, 6):
		return false
	_at_location(screen, template["local_locations"][3] as Dictionary)
	return true


func _named_feet_between(screen: SkeletonEncounterTileScreen, template: Dictionary,
		key: String, start: Array, finish: Array) -> bool:
	for index in (template["route_paths"] as Array).size():
		var route := template["route_paths"][index] as Dictionary
		if route.get("key", "") != key: continue
		var points := route["points"] as Array
		var first := points.find(start)
		var last := points.find(finish)
		assert_gte(first, 0, "authored route retains its source start")
		assert_gte(last, 0, "authored route retains its source finish")
		if first < 0 or last < 0: return false
		return _walk_feet(screen, _route_slice(template, index, first, last), key)
	assert_true(false, "authored source route missing: " + key)
	return false


func test_all_18_field_hexes_have_walkable_connected_locations_and_hut_approaches() -> void:
	var initial := SkeletonGameState.new_hex_game(27)
	for tile_id_v in (initial["world"]["tiles"] as Dictionary):
		var tile_id := String(tile_id_v)
		if tile_id == QingheTownLayout.TILE_ID:
			continue
		var state := _state_at(tile_id)
		var state_hash := StateHash.of(state)
		var screen := _mount(state)
		var template := screen.encounter_template()
		assert_eq(template, SkeletonEncounterTileCatalog.template_for(tile_id,
			state["world"]["tiles"][tile_id] as Dictionary), "live parent source determines the raw template")
		assert_eq(screen.local_area_id(), "exterior")
		assert_eq(template["world_size"], [3072, 2048])
		if tile_id in ["tile.qinghe.eastern_fields", "tile.qinghe.bamboo_road"]:
			var reached := _walk_authored_eastern_locations(screen, template) if tile_id == "tile.qinghe.eastern_fields" \
				else _walk_authored_bamboo_locations(screen, template)
			assert_true(reached)
			if not reached: continue
			var source_door: Button = screen.call("_nearest_interaction") as Button
			assert_not_null(source_door)
			if source_door != null:
				assert_eq(source_door.get_meta("local_door", ""), "keeper_hut")
				assert_false(source_door.disabled, tile_id + " authored route reaches the original entrance")
			assert_eq(StateHash.of(state), state_hash)
			continue
		if not _walk_full_route(screen, template, 1) \
				or not _walk_route(screen, template, 0, 3, 2, tile_id + " primary junction") \
				or not _walk_route(screen, template, 2, 0, 1, tile_id + " first location"):
			continue
		_at_location(screen, template["local_locations"][0] as Dictionary)
		if not _walk_route(screen, template, 2, 1, 0, tile_id + " first return") \
				or not _walk_route(screen, template, 0, 2, 5, tile_id + " second junction") \
				or not _walk_full_route(screen, template, 4):
			continue
		_at_location(screen, template["local_locations"][1] as Dictionary)
		if not _walk_full_route(screen, template, 4, true) \
				or not _walk_route(screen, template, 0, 5, 7, tile_id + " third junction") \
				or not _walk_full_route(screen, template, 7):
			continue
		_at_location(screen, template["local_locations"][2] as Dictionary)
		if not _walk_full_route(screen, template, 7, true) \
				or not _walk_route(screen, template, 0, 7, 2, tile_id + " hut junction") \
				or not _walk_full_route(screen, template, 5):
			continue
		_at_location(screen, template["local_locations"][3] as Dictionary)
		var nearest: Button = screen.call("_nearest_interaction") as Button
		assert_not_null(nearest)
		if nearest != null:
			assert_eq(nearest.get_meta("local_door", ""), "keeper_hut")
			assert_false(nearest.disabled, tile_id + " hut has a reachable exterior approach")
		assert_eq(StateHash.of(state), state_hash)


func test_native_keeper_furnishings_keep_notes_corridor_and_clip_partial_floor_row() -> void:
	var main := _mount_main(_state_at(MASS_GRAVE))
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	assert_true(_walk_to_hut(screen))
	_joy(screen, JOY_BUTTON_A)
	assert_eq(screen.local_area_id(), "keeper_hut")
	var terrain := screen.get_node("%TerrainLayer") as Control
	var floor := terrain.get_node("RoomFloor") as TileMapLayer
	assert_true(terrain.clip_contents, "the partial64px floor row cannot draw beyond the416px room")
	assert_eq(floor.tile_set.tile_size, Vector2i(64, 64))
	var floor_texture := (floor.tile_set.get_source(0) as TileSetAtlasSource).texture
	assert_eq(floor_texture.get_size(), Vector2(64, 64), "floor is the native export, not a resized atlas")
	assert_true(_walk_points(screen, [[308, 148]], "real doorway to notes corridor"))
	assert_true(screen.interaction_available("keeper_notes"))
	assert_false(screen.call("_position_is_walkable", Vector2(308, 100)),
		"the writing desk has a declared physical base above the approach")
	assert_true(_walk_points(screen, [[308, 344]], "return through furnished room"))
	_joy(screen, JOY_BUTTON_B)
	assert_eq(screen.local_area_id(), "exterior")
	assert_false(terrain.clip_contents, "room clipping does not persist into the larger landscape")


func test_keeper_camera_keeps_body_visible_and_reveals_north_volume_on_the_notes_approach() -> void:
	var state := _state_at(MASS_GRAVE)
	var before := StateHash.of(state)
	var screen := _mount(state)
	assert_true(_walk_to_hut(screen))
	_joy(screen, JOY_BUTTON_A)
	assert_eq(screen.local_area_id(), "keeper_hut")
	var player := screen.get_node("%Player") as TextureRect
	var world_root := screen.get_node("%WorldRoot") as Control
	assert_eq(world_root.scale, Vector2.ONE, "normal room framing cannot shrink native assets")
	assert_true(_visible_field_rect(screen).encloses(player.get_global_rect()),
		"the complete body remains clear of the HUD when entering the door")
	var bed := _prop_with_texture_suffix(screen, "keeper_bed96.png")
	assert_not_null(bed)
	if bed != null:
		assert_gte(_visible_field_rect(screen).intersection(bed.get_global_rect()).size.y,
			bed.size.y * 0.5, "door framing shows at least half the unchanged bed instead of its cropped base")
	assert_true(_walk_points(screen, [[308, 148]], "north composition approach"))
	assert_true(screen.interaction_available("keeper_notes"))
	assert_true(_visible_field_rect(screen).encloses(player.get_global_rect()))
	var northern_volume := 0
	for prop_v: Variant in screen.get("_depth_props") as Array:
		var prop := prop_v as TextureRect
		if prop.position.y < 0:
			northern_volume += 1
			assert_true(_visible_field_rect(screen).encloses(prop.get_global_rect()),
				"the authored northern overhang must clear the header at the notes")
	assert_gt(northern_volume, 0, "this fixture uses the actual authored tall wall/corner exports")
	assert_true(_walk_points(screen, [[308, 372]], "physical south doorway limit"))
	assert_true(_visible_field_rect(screen).encloses(player.get_global_rect()),
		"the full sprite remains visible at the physical southern limit")
	_joy(screen, JOY_BUTTON_B)
	assert_eq(screen.local_area_id(), "exterior")
	assert_gte(screen.camera_offset().y, 0.0, "negative room presentation framing cannot leak outdoors")
	assert_eq(world_root.scale, Vector2.ONE)
	assert_false((screen.get_node("%TerrainLayer") as Control).clip_contents)
	assert_true(_visible_field_rect(screen).encloses(player.get_global_rect()))
	assert_eq(StateHash.of(state), before)


func test_room_overview_includes_wall_overhang_and_restores_native_notes_framing() -> void:
	var screen := _mount(_state_at(MASS_GRAVE))
	assert_true(_walk_to_hut(screen))
	_joy(screen, JOY_BUTTON_A)
	assert_true(_walk_points(screen, [[308, 148]], "overview notes approach"))
	var position := screen.player_position()
	var camera := screen.camera_offset()
	_joy(screen, JOY_BUTTON_BACK)
	assert_true(screen.overview_open())
	assert_false(screen.try_move(Vector2(20, 0)))
	var northern_volume := 0
	for prop_v: Variant in screen.get("_depth_props") as Array:
		var prop := prop_v as TextureRect
		if prop.position.y < 0:
			northern_volume += 1
			assert_true(_visible_field_rect(screen).encloses(prop.get_global_rect()),
				"overview fits the visible wall volume, not only its physical floor")
	assert_gt(northern_volume, 0)
	_joy(screen, JOY_BUTTON_A)
	assert_false(screen.overview_open())
	assert_eq(screen.player_position(), position)
	assert_eq(screen.camera_offset(), camera)
	assert_eq((screen.get_node("%WorldRoot") as Control).scale, Vector2.ONE)
	assert_true(screen.interaction_available("keeper_notes"))


func test_expanded_native_landmarks_keep_source_pixels_bases_and_ground_tuft_depth() -> void:
	var state := _state_at("tile.qinghe.south_fields")
	var before := StateHash.of(state)
	# Use the real expanded consumer unchanged. Its closed landscape kit cannot
	# become a historical consumer by stripping required identity or payload.
	var screen := _mount(state)
	var template := screen.encounter_template()
	assert_true(SkeletonEncounterTileCatalog.is_valid_template(template))
	assert_true(template.has("local_definition_id"))
	var layout := template["continuous_landscape"] as Dictionary
	assert_eq(layout["schema"], 2)
	var outcrop_path := "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/mossy_outcrop_128x112.png"
	var expected: Array[Dictionary] = []
	for definition: Dictionary in layout["landmark_props"] as Array:
		if String(definition["texture"]) == outcrop_path:
			expected.append(definition)
	assert_gt(expected.size(), 0, "the real field emits independent native outcrop objects")
	var bank_count := 0
	var outcrops: Dictionary = {}
	for child: Node in screen.get_node("%PropLayer").get_children():
		if child.name.begins_with("RegionBank_"):
			bank_count += 1
		var sprite := child as TextureRect
		if sprite == null or sprite.texture == null or sprite.texture.resource_path != outcrop_path:
			continue
		assert_false(outcrops.has(sprite.position), "each native outcrop is emitted once")
		outcrops[sprite.position] = sprite
	assert_eq(bank_count, 0, "expanded fields cannot render retired blanket-bank containers")
	assert_eq(outcrops.size(), expected.size(), "every authored outcrop has exactly one visible sprite")
	var blockers := screen.get("_blockers") as Array[Rect2]
	for definition: Dictionary in expected:
		var origin := _vector(definition["position"] as Array)
		assert_true(outcrops.has(origin), "the native object retains its authored world position")
		if not outcrops.has(origin):
			continue
		var sprite := outcrops[origin] as TextureRect
		assert_true(sprite.visible)
		assert_eq(sprite.size, _vector(definition["size"] as Array))
		assert_eq(sprite.size, Vector2(128, 112))
		assert_eq(sprite.size, sprite.texture.get_size(), "outcrop pixels are not resized to fill a former bank")
		assert_eq(sprite.scale, Vector2.ONE)
		assert_false((definition["blockers"] as Array).is_empty(), "each outcrop owns a physical native base")
		for raw: Array in definition["blockers"] as Array:
			var base := _test_rect(raw)
			base.position += origin
			assert_has(blockers, base, "the actual screen installs the object's base")
			assert_false(bool(screen.call("_position_is_walkable",
				base.get_center() - SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET)),
				"an ordinary walking foot cannot occupy the visible outcrop base")
	var decal: TextureRect = null
	for definition_v: Variant in template["region_props"] as Array:
		var definition := definition_v as Dictionary
		if bool(definition.get("ground_decal", false)):
			decal = _prop_with_texture_suffix(screen, String(definition["texture"]).get_file())
			break
	assert_not_null(decal, "actual farmland content includes a low ground detail")
	if decal != null:
		# Local pose fixture for occlusion only; this is not a claimed player route.
		screen.set("_player_position", decal.position + Vector2(4, -10))
		screen.call("_sync_player")
		var player := screen.get_node("%Player") as TextureRect
		assert_true(decal.get_rect().intersects(player.get_rect()))
		assert_false(decal.z_as_relative)
		assert_lt(decal.z_index, player.z_index, "grass lies below a body on the same ground")
		assert_eq(decal.modulate.a, 1.0, "ground details do not fade like tall covering scenery")
	assert_eq(StateHash.of(state), before)


func test_continuous_river_is_blocked_and_all_visible_decks_match_walkable_water_cells() -> void:
	var state := _state_at("tile.qinghe.south_fields")
	var before := StateHash.of(state)
	var screen := _mount(state)
	var layout := screen.encounter_template()["continuous_landscape"] as Dictionary
	assert_false((screen.get_node("%Backdrop") as TextureRect).visible)
	assert_not_null(screen.get_node("%TerrainLayer/ContinuousFieldGround"))
	var bridges: Dictionary = {}
	for cell_v: Variant in layout["bridge_cells"] as Array:
		var cell := cell_v as Array
		bridges[Vector2i(int(cell[0]), int(cell[1]))] = true
	var water_refusals := 0
	var legal_decks := 0
	for cell_v: Variant in layout["water_cells"] as Array:
		var cell := cell_v as Array
		var point := Vector2(float(cell[0]) * 32 + 16, float(cell[1]) * 32 + 16)
		var walkable := bool(screen.call("_position_is_walkable", point - Vector2(12, 33)))
		if not bridges.has(Vector2i(int(cell[0]), int(cell[1]))):
			assert_false(walkable, "painted open water must refuse ordinary walking")
			water_refusals += 1
		elif walkable:
			legal_decks += 1
	assert_gt(water_refusals, 100)
	assert_gt(legal_decks, 20, "actual bridge decks provide usable crossings")
	assert_eq(StateHash.of(state), before)


func _test_rect(raw: Array) -> Rect2:
	return Rect2(float(raw[0]), float(raw[1]), float(raw[2]), float(raw[3]))


func _prop_with_texture_suffix(screen: SkeletonEncounterTileScreen, suffix: String) -> TextureRect:
	for child: Node in screen.get_node("%PropLayer").get_children():
		var sprite := child as TextureRect
		if sprite != null and sprite.texture != null and sprite.texture.resource_path.ends_with(suffix):
			return sprite
	return null


func test_controller_hut_entry_and_near_exit_return_preserve_state_rng_and_save_slots() -> void:
	var main := _mount_main(_state_at(MASS_GRAVE))
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	var template := screen.encounter_template()
	var before := StateHash.of(main.game_state())
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	var slots := _save_slot_bytes()
	assert_false(slots.is_empty(), "preservation compares actual committed save files")
	assert_true(_walk_to_hut(screen))
	_joy(screen, JOY_BUTTON_A)
	assert_eq(screen.local_area_id(), "keeper_hut")
	var interior: Dictionary = template["interiors"]["keeper_hut"]
	assert_eq(screen.player_position(), _vector(interior["player_spawn"] as Array))
	_assert_unchanged(main, before, rng, cursors, slots)
	assert_true(_walk_points(screen, [[308, 200]], "inside hut"))
	_joy(screen, JOY_BUTTON_B)
	assert_eq(screen.local_area_id(), "keeper_hut", "B cannot use the exit from across the room")
	assert_true(_walk_points(screen, [interior["player_spawn"]], "return to interior door"))
	_joy(screen, JOY_BUTTON_B)
	assert_eq(screen.local_area_id(), "exterior")
	assert_eq(screen.player_position(), _vector(interior["return_position"] as Array))
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	# Former natural bank rectangles are placement zones in schema2. Actual
	# plot-gap and native-base collision are covered by test_field_naturalization.
	_assert_unchanged(main, before, rng, cursors, slots)


func test_tab_and_controller_view_overview_pause_movement_and_interaction_until_closed() -> void:
	var main := _mount_main(_state_at(MASS_GRAVE))
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	assert_true(_walk_to_hut(screen))
	var before := StateHash.of(main.game_state())
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	var slots := _save_slot_bytes()
	var position := screen.player_position()
	_key(screen, KEY_TAB)
	assert_true(screen.overview_open())
	assert_false(screen.try_move(Vector2(32, 0)))
	Input.action_press("ui_right")
	screen.call("_process", 0.1)
	Input.action_release("ui_right")
	assert_eq(screen.player_position(), position)
	screen.call("_use_door", "keeper_hut")
	assert_eq(screen.local_area_id(), "exterior")
	_joy(screen, JOY_BUTTON_A)
	assert_false(screen.overview_open(), "A closes the overview without also entering the nearby hut")
	assert_eq(screen.local_area_id(), "exterior")
	_joy(screen, JOY_BUTTON_BACK)
	assert_true(screen.overview_open())
	_joy(screen, JOY_BUTTON_B)
	assert_false(screen.overview_open(), "B closes the overview without leaving the local scene")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_eq(screen.player_position(), position)
	_assert_unchanged(main, before, rng, cursors, slots)


func test_keeper_notes_from_actual_room_remounts_same_area_and_exact_walked_position() -> void:
	var main := _mount_main(_state_at(MASS_GRAVE))
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	var before := StateHash.of(main.game_state())
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	var slots := _save_slot_bytes()
	assert_true(_walk_to_hut(screen))
	_joy(screen, JOY_BUTTON_A)
	assert_eq(screen.local_area_id(), "keeper_hut")
	assert_true(_walk_points(screen, [[308, 148]], "walk to keeper notes"))
	assert_true(screen.interaction_available("keeper_notes"))
	var position := screen.player_position()
	var old_instance := screen.get_instance_id()
	_joy(screen, JOY_BUTTON_A)
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var restored := main.current_screen() as SkeletonEncounterTileScreen
	assert_ne(restored.get_instance_id(), old_instance, "narrative follows Main's actual remount path")
	assert_eq(restored.local_area_id(), "keeper_hut")
	assert_eq(restored.player_position(), position)
	assert_string_contains((restored.get_node("%Receipt") as Label).text, "纸页记着")
	assert_eq(restored.encounter_template(), SkeletonEncounterTileCatalog.template_for(MASS_GRAVE,
		main.game_state()["world"]["tiles"][MASS_GRAVE] as Dictionary))
	_assert_unchanged(main, before, rng, cursors, slots)


func test_interior_actions_with_default_or_district_space_use_room_local_coordinates() -> void:
	for explicit_space in [false, true]:
		var state := _state_at(MASS_GRAVE)
		var before := StateHash.of(state)
		var template := SkeletonEncounterTileCatalog.template_for(MASS_GRAVE,
			state["world"]["tiles"][MASS_GRAVE] as Dictionary)
		for action_v in template["wilderness_actions"] as Array:
			var action := action_v as Dictionary
			if String(action["id"]) == "keeper_notes":
				if explicit_space:
					action["space"] = "district"
				else:
					action.erase("space")
		assert_true(SkeletonEncounterTileCatalog.is_valid_template(template),
			"room-local coordinates support omitted and explicit district space")
		var screen := _mount(state, template)
		var exterior_forage := _action(screen, "forage")
		assert_not_null(exterior_forage)
		if exterior_forage != null:
			assert_eq(exterior_forage.get_meta("world_position"), Vector2(918, 670),
				"ordinary exterior district positions retain their native [680,384] origin")
		assert_true(_walk_to_hut(screen))
		_joy(screen, JOY_BUTTON_A)
		assert_eq(screen.local_area_id(), "keeper_hut")
		var notes := _action(screen, "keeper_notes")
		assert_not_null(notes)
		if notes != null:
			assert_eq(notes.get_meta("world_position"), Vector2(320, 160),
				"a room action cannot inherit the outdoor district offset")
		assert_true(_walk_points(screen, [[308, 148]], "walk to room-local notes"))
		assert_true(screen.interaction_available("keeper_notes"))
		watch_signals(screen)
		_joy(screen, JOY_BUTTON_A)
		assert_signal_emitted_with_parameters(screen, "encounter_action_requested", ["keeper_notes"])
		assert_eq(StateHash.of(state), before)


func test_forged_indoor_action_from_exterior_is_refused_without_remount_or_mutation() -> void:
	var main := _mount_main(_state_at(MASS_GRAVE))
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	var before := StateHash.of(main.game_state())
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	var slots := _save_slot_bytes()
	var instance := screen.get_instance_id()
	assert_eq(screen.local_area_id(), "exterior")
	assert_false(screen.interaction_available("keeper_notes"))
	screen.encounter_action_requested.emit("keeper_notes")
	assert_push_error("行动未知或已过期")
	assert_eq(main.current_screen().get_instance_id(), instance)
	assert_eq(screen.local_area_id(), "exterior")
	_assert_unchanged(main, before, rng, cursors, slots)


func _action(screen: SkeletonEncounterTileScreen, action_id: String) -> Button:
	for button_v in screen.get("_action_buttons") as Array:
		var button := button_v as Button
		if String(button.get_meta("action_id", "")) == action_id:
			return button
	return null


func _visible_field_rect(screen: SkeletonEncounterTileScreen) -> Rect2:
	var header := screen.get_node("Header") as Control
	var footer := screen.get_node("Footer") as Control
	var viewport := screen.get_node("%WorldViewport") as Control
	var top := header.get_global_position().y + header.size.y
	return Rect2(Vector2(viewport.get_global_position().x, top),
		Vector2(viewport.size.x, footer.get_global_position().y - top))


func _assert_visible_markers_fit_field(screen: SkeletonEncounterTileScreen) -> void:
	var field := _visible_field_rect(screen)
	for button_v in screen.call("_interaction_buttons") as Array:
		var button := button_v as Button
		if button.visible:
			assert_true(field.encloses(button.get_global_rect()),
				"the complete marker remains clear of header/footer: " + button.accessibility_name)


func test_marker_rectangles_crossing_header_or_footer_are_hidden_in_full() -> void:
	var screen := _mount(_state_at(MASS_GRAVE))
	var template := screen.encounter_template()
	assert_true(_walk_full_route(screen, template, 1))
	assert_true(_walk_route(screen, template, 0, 3, 2, "west marker approach"))
	assert_true(_walk_route(screen, template, 2, 0, 1, "first place approach"))
	# From this legal northern approach, the first clue's center is y305 while
	# its24px icon extends beneath the footer beginning at306.
	assert_true(_walk_points(screen, [[640, 384], [800, 384]], "footer clipping case"))
	var clue := _action(screen, "local_clue_1")
	assert_not_null(clue)
	if clue == null:
		return
	var field := _visible_field_rect(screen)
	assert_true(field.has_point(clue.get_global_rect().get_center()), "fixture center lies inside the field")
	assert_false(field.encloses(clue.get_global_rect()), "fixture icon straddles the footer")
	assert_false(clue.visible, "a partially occluded icon cannot be offered as visible")
	_assert_visible_markers_fit_field(screen)
	# On the same authored western road, the center reaches y43 while the icon
	# extends upward under the42px header.
	assert_true(_walk_points(screen, [[640, 384], [640, 647]], "header clipping case"))
	assert_true(field.has_point(clue.get_global_rect().get_center()))
	assert_false(field.encloses(clue.get_global_rect()), "fixture icon straddles the header")
	assert_false(clue.visible)
	_assert_visible_markers_fit_field(screen)


func test_readiness_refocus_accepts_header_action_and_direction_returns_to_walking() -> void:
	var screen := _mount(_state_at(MASS_GRAVE))
	assert_true(_walk_points(screen, [[904, 654], [904, 568]], "actual engage approach"))
	assert_true(screen.interaction_available("engage"))
	var readiness := screen.get_node("%RtReadiness") as Button
	# Reproduce Main's modal close lifecycle with the same public screen APIs.
	screen.set_readiness_overlay_open(true)
	screen.set_readiness_overlay_open(false)
	screen.focus_rt_readiness_button()
	assert_true(readiness.has_focus())
	watch_signals(screen)
	_key(screen, KEY_ENTER)
	assert_signal_emit_count(screen, "rt_readiness_requested", 1,
		"Enter activates the visibly focused inspect button")
	assert_signal_emit_count(screen, "encounter_action_requested", 0,
		"focused inspect cannot silently start the nearby battle")
	_joy(screen, JOY_BUTTON_A)
	assert_signal_emit_count(screen, "rt_readiness_requested", 2,
		"controller accept has the same focus meaning")
	assert_signal_emit_count(screen, "encounter_action_requested", 0)
	_joy(screen, JOY_BUTTON_DPAD_DOWN)
	assert_null(screen.get_viewport().gui_get_focus_owner(),
		"a directional controller event returns focus to ordinary walking")
	# Held-axis movement must do the same even when the input event happened
	# before this screen received focus.
	screen.focus_rt_readiness_button()
	assert_true(readiness.has_focus())
	var before := screen.player_position()
	Input.action_press("ui_down")
	screen.call("_process", 0.05)
	Input.action_release("ui_down")
	assert_gt(screen.player_position().y, before.y, "the ordinary movement path walks")
	assert_null(screen.get_viewport().gui_get_focus_owner(), "walking cannot also navigate header focus")
	_joy(screen, JOY_BUTTON_A)
	assert_signal_emit_count(screen, "encounter_action_requested", 1,
		"after deliberate walking, A uses the nearby field action again")
	assert_signal_emit_count(screen, "rt_readiness_requested", 2)


func test_outdoor_world_edges_keep_the_whole_player_sprite_inside_the_visible_field() -> void:
	var screen := _mount(_state_at(MASS_GRAVE))
	var template := screen.encounter_template()
	assert_true(_walk_full_route(screen, template, 1))
	assert_true(_walk_route(screen, template, 0, 3, 2, "world edge approach"))
	var north_knot := (template["route_paths"][2]["points"] as Array).find([640, 512])
	assert_gte(north_knot, 0, "the source north approach remains an authored knot")
	assert_true(_walk_route(screen, template, 2, 0, north_knot, "north road"))
	assert_true(_walk_points(screen, [[640, 64]], "open north boundary"))
	assert_true(screen.try_move(Vector2(0, -200)))
	assert_eq(screen.player_position().y, SkeletonEncounterTileScreen.EDGE_MARGIN.y,
		"north movement stops with the existing safe world margin")
	var player := screen.get_node("%Player") as TextureRect
	assert_true(_visible_field_rect(screen).encloses(player.get_global_rect()),
		"north-edge sprite stays below the header")
	assert_true(screen.try_move(Vector2(-800, 0)))
	assert_eq(screen.player_position().x, SkeletonEncounterTileScreen.EDGE_MARGIN.x,
		"west movement keeps the whole sprite and safe margin on screen")
	assert_true(_visible_field_rect(screen).encloses(player.get_global_rect()))
	# The new river cuts the north edge. Reach the east bank through real decks;
	# a boundary test must not assume the entire north row is empty land.
	assert_true(_walk_points(screen, [[640, 8], [640, 64], [640, 512], [640, 816]],
		"return from west boundary to actual route"))
	var eastern_knot := (template["route_paths"][0]["points"] as Array).find(
		template["route_paths"][7]["points"][0])
	assert_gte(eastern_knot, 0, "the far-bank branch retains its source junction")
	assert_true(_walk_route(screen, template, 0, 2, eastern_knot, "eastern route junction"))
	assert_true(_walk_route(screen, template, 7, 0, 1, "bridge approach"))
	assert_true(_walk_full_route(screen, template, 8))
	# The forest may now reach the old x3008 approach. Use the actually open
	# margin outside its trunks, retaining real walking and full-body assertions.
	assert_true(_walk_points(screen, [[3028, 720], [3028, 64], [3028, 8]], "open eastern boundary"))
	var world_size := _vector(template["world_size"] as Array)
	assert_true(screen.try_move(Vector2(world_size.x * 2.0, 0)))
	assert_eq(screen.player_position().x + player.size.x,
		world_size.x - SkeletonEncounterTileScreen.EDGE_MARGIN.x)
	assert_false(screen.try_move(Vector2(3, 0)), "feet-only validity cannot move the body past the east edge")
	assert_true(_visible_field_rect(screen).encloses(player.get_global_rect()))
