extends GutTest

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const TEST_SAVE_DIR := "user://test_encounter_tile_saves"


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
	if tile_id == SkeletonGameState.WORLD_START_TILE:
		return state
	return SkeletonGameState.move_to(
		state, tile_id, RngService.new(SkeletonGameState.run_seed(state)))["state"]


func _mount(
	tile_id: String,
	receipt: String = "",
	viewport_size: Vector2i = Vector2i(640, 360),
) -> SkeletonEncounterTileScreen:
	var viewport := SubViewport.new()
	viewport.size = viewport_size
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	screen.enter(SkeletonMain.encounter_context(_state_at(tile_id), receipt))
	viewport.add_child(screen)
	return screen


func _view(screen: SkeletonEncounterTileScreen) -> SkeletonLegacyEncounterView:
	return screen.legacy_view()


func _action_button(screen: SkeletonEncounterTileScreen, action_id: String) -> Button:
	for child in _view(screen).get_node("%ActionLayer").get_children():
		if child is Button and String((child as Button).get_meta("action_id", "")) == action_id:
			return child as Button
	return null


func _move_to_action(screen: SkeletonEncounterTileScreen, action_id: String) -> void:
	var native := screen.get("_native_view") as SkeletonBambooMovementPreview
	if is_instance_valid(native):
		var map := native.get("_map") as Node2D
		var anchor := map.get_node("ActionAnchors/" + action_id) as SkeletonInteractionAnchor
		var player := map.get_node("Props/PlayerActor") as SkeletonPlayerActor
		player.call("set_spawn_or_restore_position", anchor.global_position + Vector2(0, 15))
		native.get_node("CameraRig").call("sync_now")
		assert_true(screen.interaction_available(action_id), action_id + " resolves at its local anchor")
		return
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
		if screen.interaction_available(action_id):
			return


func _mount_main_encounter(main: SkeletonMain, use_native_view: bool) -> void:
	main.call("_goto_world")
	if use_native_view:
		(main.current_screen() as SkeletonWorldScreen).encounter_enter_requested.emit()
		return
	var context := SkeletonMain.encounter_context(main.game_state())
	context["native_encounter_view"] = false
	assert_true(main.goto(SkeletonScreen.ENCOUNTER, context),
		"legacy renderer is mounted by the standard Main screen host")


func _remount_main_legacy_encounter(main: SkeletonMain) -> void:
	var previous := main.current_screen() as SkeletonEncounterTileScreen
	var context := SkeletonMain.encounter_context(
		main.game_state(), String(main.get("_encounter_receipt")))
	context["native_encounter_view"] = false
	var position := previous.player_position()
	context["player_position"] = [position.x, position.y]
	assert_true(main.goto(SkeletonScreen.ENCOUNTER, context),
		"Main refresh can remount the same encounter with its legacy renderer")


func _main_action_sequence(use_native_view: bool) -> Array[Dictionary]:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	main.set("_state", _state_at("tile.qinghe.bamboo_road"))
	add_child_autofree(main)
	_mount_main_encounter(main, use_native_view)
	var trace: Array[Dictionary] = []
	for action_id in ["explore", "forage", "engage"]:
		var encounter := main.current_screen() as SkeletonEncounterTileScreen
		assert_not_null(encounter)
		assert_eq(is_instance_valid(encounter.get("_native_view")), use_native_view,
			"the selected renderer is mounted before %s" % action_id)
		_move_to_action(encounter, action_id)
		assert_true(encounter.interaction_available(action_id),
			"both renderers resolve %s before Main handles it" % action_id)
		var step := {
			"action": action_id,
			"state_before": StateHash.of(main.game_state()),
			"rng_before": (main.call("_get_world_rng") as RngService).snapshot_cursors(),
		}
		encounter.encounter_action_requested.emit(action_id)
		step["screen_after"] = main.current_screen_id()
		step["state_after"] = StateHash.of(main.game_state())
		step["rng_after"] = (main.call("_get_world_rng") as RngService).snapshot_cursors()
		if action_id == "engage":
			assert_true(main.current_screen() is SkeletonBattleScreen)
			var battle := main.current_screen() as SkeletonBattleScreen
			step["battle_report"] = (battle.get("_report") as Dictionary).duplicate(true)
			battle.navigate_requested.emit(SkeletonScreen.ENCOUNTER)
			step["screen_after_return"] = main.current_screen_id()
			step["state_after_return"] = StateHash.of(main.game_state())
			step["rng_after_return"] = (main.call("_get_world_rng") as RngService).snapshot_cursors()
		else:
			assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
			if not use_native_view:
				_remount_main_legacy_encounter(main)
		trace.append(step)
	return trace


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
		assert_eq(template["world_size"], [2048, 1152], tile_id + " must provide town-scale wilderness")
		assert_eq(template["district_origin"], [680, 384], tile_id + " keeps the landmark inside the region")
		assert_eq(int(template["terrain_tile_size"]), 64, tile_id + " keeps the 64px route-planning grid")
		profiles[String(template["biome_profile"])] = true
		assert_true(ResourceLoader.exists(String(template["terrain_tileset"]), "Texture2D"), tile_id)
		var terrain := load(String(template["terrain_tileset"])) as Texture2D
		assert_eq(terrain.get_size(), Vector2(192, 96), tile_id + " uses 18 native PixelLab 32px path tiles")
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
	assert_eq(screen.get_child_count(), 1, "the host owns exactly one replaceable view")
	assert_true(_view(screen) is SkeletonLegacyEncounterView)
	assert_eq(_view(screen).encounter_action_requested.get_connections().size(), 1,
		"the host relays the legacy view action intent")
	assert_eq(_view(screen).encounter_exit_requested.get_connections().size(), 1,
		"the host relays the legacy view exit intent")
	assert_eq((_view(screen).get_node("%ActorLayer") as Control).get_child_count(), 3,
		"district residents and a roaming wilderness threat share the field")
	assert_eq((_view(screen).get_node("%ActionLayer") as Control).get_child_count(), 9)
	assert_eq((_view(screen).get_node("%Title") as Label).text, "竹林古道")
	assert_eq((_view(screen).get_node("%Receipt") as Label).text, "搜得：竹笋")
	assert_true((_view(screen).get_node("%Receipt") as Label).visible)
	assert_eq((_view(screen).get_node("%Player") as TextureRect).position, screen.player_position())
	var trail_map := _view(screen).get_node("%TrailMap") as SkeletonEncounterTrailMap
	assert_true(trail_map.visible)
	assert_eq(trail_map.get("_player_position"), screen.player_position() + Vector2(12, 18))
	assert_true((_view(screen).get_node("%WorldViewport") as Control).clip_contents)
	assert_eq((_view(screen).get_node("%TerrainLayer") as Control).get_child_count(), 1,
		"native 32px terrain tiles are assembled into one field texture")
	var field := (_view(screen).get_node("%TerrainLayer") as Control).get_child(0) as TextureRect
	assert_eq(field.texture.get_size(), Vector2(2048, 1152))
	assert_eq(field.get_meta("terrain_kind"), "native_path_atlas")
	assert_eq(field.get_meta("route_paint"), "curved_native_dirt")
	var road_pixels := field.texture.get_image()
	var road_atlas := (load("res://labs/skeleton_lab/assets/encounter_tiles/qinghe_path_32_atlas.png") \
		as Texture2D).get_image()
	for point in [Vector2i(1056, 160), Vector2i(480, 800), Vector2i(1632, 800)]:
		assert_eq(road_pixels.get_pixelv(point), road_atlas.get_pixel(
			5 * 32 + posmod(point.x, 32), 2 * 32 + posmod(point.y, 32)),
			"curved spine and both loops use native PixelLab dirt pixels at " + str(point))
	assert_ne(road_pixels.get_pixel(544, 175), road_pixels.get_pixel(544, 160),
		"the main road has a narrow shoulder")
	var nature := _view(screen).get_node("%NatureLayer") as Control
	var nature_kinds := {}
	for child in nature.get_children():
		var detail := child as TextureRect
		assert_eq(detail.size, (detail.texture as Texture2D).get_size(),
			"nature art keeps its native PixelLab dimensions")
		nature_kinds[String(detail.get_meta("nature_kind"))] = true
	assert_gte(nature.get_child_count(), 12, "vegetation breaks up long, empty path shoulders")
	for kind in ["grass", "flowers", "vegetables", "hare"]:
		assert_true(nature_kinds.has(kind), "bamboo pass has native nature detail: " + kind)
	var paths := _view(screen).call("_path_cells", 36, {"road_column": 16}) as Dictionary
	assert_true(paths.has(Vector2i(15, 11)), "west loop reaches its first turn on the 32px path grid")
	assert_eq(int(_view(screen).call("_path_tile_index", Vector2i(33, 5), paths)), 13,
		"the west split is a three-way path tile")
	assert_eq(int(_view(screen).call("_path_tile_index", Vector2i(33, 7), paths)), 15,
		"the east split is a second, staggered three-way path tile")
	for spur_end in [Vector2i(15, 29), Vector2i(55, 15), Vector2i(55, 31)]:
		assert_true(paths.has(spur_end), "the slim footpath reaches a bamboo activity: " + str(spur_end))
	var reachable := {Vector2i(33, 0): true}
	var frontier: Array[Vector2i] = [Vector2i(33, 0)]
	while not frontier.is_empty():
		var current: Vector2i = frontier.pop_back()
		for direction in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
			var neighbor: Vector2i = current + (direction as Vector2i)
			if paths.has(neighbor) and not reachable.has(neighbor):
				reachable[neighbor] = true
				frontier.append(neighbor)
	for destination in [Vector2i(33, 35), Vector2i(15, 29), Vector2i(55, 17), Vector2i(55, 31)]:
		assert_true(reachable.has(destination), "winding paths keep the destination connected: " + str(destination))
	assert_gte((_view(screen).get_node("%PropLayer") as Control).get_child_count(), 10,
		"woodland, rocks, water and farmsteads form reusable biome landmarks")
	assert_eq((_view(screen).get_node("%Backdrop") as TextureRect).size, Vector2(688, 384),
		"the landmark district remains at native resolution")
	for action_id in ["talk", "explore", "forage", "engage"]:
		var button := _action_button(screen, action_id)
		assert_not_null(button, action_id)
		var screen_position := button.position + (_view(screen).get_node("%WorldRoot") as Control).position
		assert_true(screen_position.y >= 42.0 and screen_position.y + button.size.y <= 306.0,
			"hotspots must stay between the clean header and footer")
	assert_eq(screen.biome_profile(), "bamboo_pass")
	assert_gt((_action_button(screen, "wild_forage").get_meta("world_position") as Vector2).y, 900.0,
		"wilderness activities must live outside the embedded landmark district")
	for action_id in ["trail_clue", "wild_forage", "field_forage", "hidden_cache", "wild_engage"]:
		var button := _action_button(screen, action_id)
		assert_not_null(button.icon, action_id)
		assert_eq(button.size, Vector2(32, 32), action_id)
	assert_eq(_action_button(screen, "trail_clue").get_meta("marker_icon"), "clue")
	assert_eq(_action_button(screen, "wild_forage").get_meta("marker_icon"), "forage")
	assert_eq(_action_button(screen, "field_forage").get_meta("marker_icon"), "forage")
	assert_eq(_action_button(screen, "hidden_cache").get_meta("marker_icon"), "cache")
	assert_eq(_action_button(screen, "wild_engage").get_meta("marker_icon"), "danger")
	assert_null(_action_button(screen, "explore").icon,
		"district actions retain their original glyphs")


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
		assert_eq((_view(screen).get_node("%Title") as Label).text, String(expected[0]))
		assert_eq((_view(screen).get_node("%ActorLayer") as Control).get_child_count(), 3)
		assert_eq((_view(screen).get_node("%ActionLayer") as Control).get_child_count(), 7)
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
	assert_lt(_action_button(spent, "wild_forage").modulate.a,
		_action_button(spent, "trail_clue").modulate.a,
		"spent outer-region supplies are visibly dimmer than distant available clues")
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
	for action_id in ["wild_forage", "field_forage", "hidden_cache"]:
		assert_eq(String(SkeletonEncounterTileCatalog.action_for("tile.qinghe.bamboo_road", action_id)["kind"]),
			"scavenge", "every outer collection point uses the same tile scavenge authority")


func test_bamboo_branches_rejoin_the_spine_and_keep_exits_walkable() -> void:
	for route in [
		[Vector2(1056, 160), Vector2(544, 160), Vector2(544, 352), Vector2(480, 352),
			Vector2(480, 800), Vector2(608, 800), Vector2(608, 992), Vector2(1056, 992)],
		[Vector2(1056, 160), Vector2(1568, 160), Vector2(1568, 352), Vector2(1632, 352),
			Vector2(1632, 800), Vector2(1504, 800), Vector2(1504, 992), Vector2(1056, 992)],
	]:
		var viewport := SubViewport.new()
		viewport.size = Vector2i(640, 360)
		add_child_autofree(viewport)
		var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
		var context := SkeletonMain.encounter_context(_state_at("tile.qinghe.bamboo_road"))
		context["player_position"] = [(route[0] as Vector2).x, (route[0] as Vector2).y]
		screen.enter(context)
		viewport.add_child(screen)
		assert_lt(screen.player_position().distance_to(route[0]), 1.0, "north exit stays open")
		for waypoint_v in route.slice(1):
			var waypoint := waypoint_v as Vector2
			var delta := waypoint - screen.player_position()
			screen.try_move(Vector2(delta.x, 0))
			delta = waypoint - screen.player_position()
			screen.try_move(Vector2(0, delta.y))
			assert_lt(screen.player_position().distance_to(waypoint), 45.0,
				"branch waypoint %s must be reachable with collision enabled; stopped at %s" % [waypoint, screen.player_position()])
		assert_true(screen.try_move(Vector2(0, 100)), "south exit stays open")
	var outer := SkeletonEncounterTileCatalog.template_for("tile.qinghe.bamboo_road")["wilderness_actions"] as Array
	for action_v in outer:
		var center := Vector2((action_v as Dictionary)["position"][0], (action_v as Dictionary)["position"][1])
		var visible := 0
		for other_v in outer:
			var other := Vector2((other_v as Dictionary)["position"][0], (other_v as Dictionary)["position"][1])
			if abs(other.x - center.x) <= 320.0 and abs(other.y - center.y) <= 180.0:
				visible += 1
		assert_lte(visible, 2, "outer activity views keep markers sparse")


func test_temple_wood_branches_rejoin_and_keep_the_outer_sites_reachable() -> void:
	for route in [
		[Vector2(800, 160), Vector2(352, 160), Vector2(352, 352), Vector2(416, 352),
			Vector2(416, 800), Vector2(544, 800), Vector2(544, 992), Vector2(800, 992)],
		[Vector2(800, 160), Vector2(1504, 160), Vector2(1504, 352),
			Vector2(1568, 352), Vector2(1568, 992), Vector2(800, 992)],
	]:
		var viewport := SubViewport.new()
		viewport.size = Vector2i(640, 360)
		add_child_autofree(viewport)
		var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
		var context := SkeletonMain.encounter_context(_state_at("tile.qinghe.ruined_temple"))
		context["player_position"] = [(route[0] as Vector2).x, (route[0] as Vector2).y]
		screen.enter(context)
		viewport.add_child(screen)
		var trail_map := _view(screen).get_node("%TrailMap") as SkeletonEncounterTrailMap
		assert_true(trail_map.visible)
		assert_eq(trail_map.route_profile, "temple_wood")
		assert_lt(screen.player_position().distance_to(route[0]), 1.0)
		for waypoint_v in route.slice(1):
			var waypoint := waypoint_v as Vector2
			var delta := waypoint - screen.player_position()
			screen.try_move(Vector2(delta.x, 0))
			delta = waypoint - screen.player_position()
			screen.try_move(Vector2(0, delta.y))
			assert_lt(screen.player_position().distance_to(waypoint), 45.0,
				"temple waypoint %s must remain walkable; stopped at %s" % [waypoint, screen.player_position()])
		assert_eq(trail_map.get("_player_position"), screen.player_position() + Vector2(12, 18))
		assert_true(screen.try_move(Vector2(0, 100)), "temple south exit remains open")
	for site in [["trail_clue", Vector2(370, 250)], ["wild_forage", Vector2(1722, 978)]]:
		var viewport := SubViewport.new()
		viewport.size = Vector2i(640, 360)
		add_child_autofree(viewport)
		var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
		var position := site[1] as Vector2
		var context := SkeletonMain.encounter_context(_state_at("tile.qinghe.ruined_temple"))
		context["player_position"] = [position.x, position.y]
		screen.enter(context)
		viewport.add_child(screen)
		assert_true(bool(_view(screen).call("_position_is_walkable", screen.player_position())),
			"temple outer site has an open approach: " + String(site[0]))
		assert_true(screen.interaction_available(String(site[0])), String(site[0]))
	var shed_screen := _mount("tile.qinghe.ruined_temple")
	assert_false((_view(shed_screen).call("_authored_route_cells") as Dictionary).has(Vector2i(12, 8)),
		"the sealed temple wall interrupts the old center road")
	assert_false(bool(_view(shed_screen).call("_position_is_walkable", Vector2(780, 500))))
	assert_false(bool(_view(shed_screen).call("_position_is_walkable", Vector2(1660, 920))),
		"shed post blocks the west wall")
	assert_true(bool(_view(shed_screen).call("_position_is_walkable", Vector2(1710, 920))),
		"PixelLab shed doorway stays open")
	var approach_context := SkeletonMain.encounter_context(_state_at("tile.qinghe.ruined_temple"))
	approach_context["player_position"] = [1568, 992]
	var approach := SCENE.instantiate() as SkeletonEncounterTileScreen
	var approach_viewport := SubViewport.new()
	approach_viewport.size = Vector2i(640, 360)
	add_child_autofree(approach_viewport)
	approach.enter(approach_context)
	approach_viewport.add_child(approach)
	assert_true(approach.try_move(Vector2(142, 0)))
	assert_true(approach.try_move(Vector2(0, -72)))
	assert_lt(approach.player_position().distance_to(Vector2(1710, 920)), 4.0,
		"the path reaches the shed doorway without crossing its posts")
	var found_shed := false
	var found_lantern := false
	for child in (_view(shed_screen).get_node("%PropLayer") as Control).get_children():
		var texture := (child as TextureRect).texture
		if texture != null:
			found_shed = found_shed or texture.resource_path.ends_with("temple_incense_shed_192.png")
			found_lantern = found_lantern or texture.resource_path.ends_with("temple_stone_lantern_128.png")
	assert_true(found_shed)
	assert_true(found_lantern)
	var outer := SkeletonEncounterTileCatalog.template_for("tile.qinghe.ruined_temple")["wilderness_actions"] as Array
	for action_v in outer:
		var center := Vector2((action_v as Dictionary)["position"][0], (action_v as Dictionary)["position"][1])
		var visible := 0
		for other_v in outer:
			var other := Vector2((other_v as Dictionary)["position"][0], (other_v as Dictionary)["position"][1])
			if abs(other.x - center.x) <= 320.0 and abs(other.y - center.y) <= 180.0:
				visible += 1
		assert_lte(visible, 2)


func test_bamboo_blueprint_habitats_use_native_art() -> void:
	var screen := _mount("tile.qinghe.bamboo_road")
	var kinds := {}
	for child in (_view(screen).get_node("%NatureLayer") as Control).get_children():
		var detail := child as TextureRect
		kinds[String(detail.get_meta("nature_kind"))] = true
		assert_eq(detail.size, (detail.texture as Texture2D).get_size(),
			"blueprint habitat art uses source pixels at native size")
	for kind in ["reeds", "hedge", "scrub", "egret", "vegetables", "hare"]:
		assert_true(kinds.has(kind), "bamboo blueprint includes " + kind)
	var found_pine := false
	var found_leafless_bamboo := false
	var found_leafless_boundary := false
	var found_palm_crown := false
	for child in (_view(screen).get_node("%PropLayer") as Control).get_children():
		var texture := (child as TextureRect).texture
		found_pine = found_pine or (texture != null \
			and texture.resource_path.ends_with("cliff_pine_128.png"))
		found_leafless_bamboo = found_leafless_bamboo or (texture != null \
			and texture.resource_path.ends_with("bamboo_culms_bare_160.png"))
		found_leafless_boundary = found_leafless_boundary or (texture != null \
			and texture.resource_path.ends_with("bamboo_boundary_bare_160.png"))
		found_palm_crown = found_palm_crown or (texture != null \
			and texture.resource_path.ends_with("bamboo_grove_160.png"))
	assert_true(found_pine, "southeast rocky pocket includes wind-bent pine")
	assert_true(found_leafless_bamboo, "bamboo pass uses bare culms")
	assert_true(found_leafless_boundary, "bamboo boundary keeps the entrance without a leaf crown")
	assert_false(found_palm_crown, "palm-like grove crown stays out of bamboo pass")


func test_authored_route_traversal_does_not_mutate_world_state_or_rng() -> void:
	for tile_id in ["tile.qinghe.bamboo_road", "tile.qinghe.ruined_temple"]:
		var main := MAIN_SCENE.instantiate() as SkeletonMain
		main.set_save_dir(TEST_SAVE_DIR)
		add_child_autofree(main)
		var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
		state["player_tile"] = tile_id
		main.set("_state", state)
		main.call("_goto_encounter")
		var before_state := StateHash.of(main.game_state())
		var before_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
		var screen := main.current_screen() as SkeletonEncounterTileScreen
		if tile_id == "tile.qinghe.bamboo_road":
			assert_true(screen.try_move(Vector2(0, 300)), tile_id)
			assert_true(screen.try_move(Vector2(-250, 0)), tile_id)
		screen.advance_actors(4.0)
		assert_eq(StateHash.of(main.game_state()), before_state, tile_id)
		assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), before_rng, tile_id)


func test_bamboo_art_kit_keeps_its_approaches_open_and_hazards_solid() -> void:
	var screen := _mount("tile.qinghe.bamboo_road")
	var props := _view(screen).get_node("%PropLayer") as Control
	for child in props.get_children():
		assert_false((child as TextureRect).flip_h,
			"authored prop doors, light, and contact shadows keep their source orientation")
	for name in ["bamboo_boundary_bare_160.png", "wetland_boardwalk_192x144.png",
			"eastern_field_192.png", "rocky_cache_192x160.png"]:
		var found := false
		for child in props.get_children():
			var texture := (child as TextureRect).texture
			if texture != null and texture.resource_path.ends_with(name):
				found = true
		assert_true(found, "the reviewed native PixelLab kit must mount: " + name)
	assert_false(bool(_view(screen).call("_position_is_walkable", Vector2(280, 900))), "wetland water blocks travel")
	assert_true(bool(_view(screen).call("_position_is_walkable", Vector2(348, 900))), "raised footboards stay walkable")
	assert_false(bool(_view(screen).call("_position_is_walkable", Vector2(1762, 390))), "field rows are solid")
	assert_true(bool(_view(screen).call("_position_is_walkable", Vector2(1762, 500))), "field south gate stays open")
	assert_false(bool(_view(screen).call("_position_is_walkable", Vector2(1780, 850))), "cache cliff face is solid")
	assert_true(bool(_view(screen).call("_position_is_walkable", Vector2(1780, 920))), "cache stairs stay open")
	for site in [["wild_forage", Vector2(498, 926)], ["field_forage", Vector2(1762, 500)],
			["hidden_cache", Vector2(1778, 982)]]:
		var viewport := SubViewport.new()
		viewport.size = Vector2i(640, 360)
		add_child_autofree(viewport)
		var approach := SCENE.instantiate() as SkeletonEncounterTileScreen
		var position := site[1] as Vector2
		var context := SkeletonMain.encounter_context(_state_at("tile.qinghe.bamboo_road"))
		context["player_position"] = [position.x, position.y]
		approach.enter(context)
		viewport.add_child(approach)
		assert_true(bool(_view(approach).call("_position_is_walkable", approach.player_position())),
			"collection approach is walkable: " + String(site[0]))
		assert_true(approach.interaction_available(String(site[0])),
			"collection marker can be reached without crossing an art blocker: " + String(site[0]))


func test_walk_camera_collision_and_proximity_are_local_presentation_state() -> void:
	var screen := _mount("tile.qinghe.bamboo_road")
	var initial := screen.player_position()
	assert_true(screen.try_move(Vector2(0.0, 420.0)), "the road opens into the southern wilderness")
	assert_gt(screen.player_position().y - initial.y, 350.0, "the field extends well beyond one landmark screen")
	assert_eq((_view(screen).get_node("%TrailMap") as SkeletonEncounterTrailMap).get("_player_position"),
		screen.player_position() + Vector2(12, 18))
	assert_gt(screen.camera_offset().y, 500.0, "camera follows the player across the town-scale region")
	assert_false(screen.interaction_available("talk"), "walking away cannot activate a remote hotspot")

	# Return to the district and approach the west face of the road-side grave cluster.
	assert_true(screen.try_move(Vector2(980.0, 628.0) - screen.player_position()))
	var before_wall := screen.player_position()
	assert_true(screen.try_move(Vector2(90.0, 0.0)), "movement advances until the collision frontier")
	assert_lt(screen.player_position().x, before_wall.x + 90.0, "authored structure footprint blocks traversal")
	assert_true(screen.player_position().is_finite())
	assert_ne(screen.player_position(), initial)


func test_authored_patrol_is_deterministic_and_engagement_marker_follows_actor() -> void:
	var first := _mount("tile.qinghe.bamboo_road")
	var starting_actor := first.actor_position("林间哨探")
	var starting_marker := _action_button(first, "engage").get_meta("world_position") as Vector2
	var herbalist := _view(first).get("_actors_by_name")["采药人"] as TextureRect
	assert_true(herbalist.texture is AtlasTexture,
		"the Bamboo herbalist uses the existing PixelLab walking sheet")
	var starting_talk := _action_button(first, "talk").get_meta("world_position") as Vector2
	assert_true(first.advance_actors(1.0))
	var moved_actor := first.actor_position("林间哨探")
	var moved_marker := _action_button(first, "engage").get_meta("world_position") as Vector2
	var moved_talk := _action_button(first, "talk").get_meta("world_position") as Vector2
	assert_ne(moved_actor, starting_actor)
	assert_ne(moved_marker, starting_marker)
	assert_ne(moved_talk, starting_talk,
		"the question marker follows the herbalist's patrol")
	assert_lt(moved_talk.distance_to(first.actor_position("采药人") + Vector2(16.0, 34.56)), 0.01)
	assert_true(int(herbalist.get_meta("walk_frame")) > 0,
		"the herbalist advances a walk pose with patrol motion")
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
	assert_true(screen.try_move(Vector2(0.0, -110.0)),
		"the authored route first climbs around the road-side grave cluster")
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
	assert_not_null(encounter.get("_native_view"), "the normal Bamboo route selects its instanced native view")
	assert_null(encounter.get("_legacy_view"), "the Bamboo host creates only its selected renderer")
	_move_to_action(encounter, "explore")
	var explored_from := encounter.player_position()
	encounter.encounter_action_requested.emit("explore")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var explored_native := (main.current_screen() as SkeletonEncounterTileScreen).get("_native_view") as SkeletonBambooMovementPreview
	assert_string_contains((explored_native.get_node("%Receipt") as Label).text, "绳痕")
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
	var stale_view := encounter.get("_native_view") as SkeletonBambooMovementPreview
	encounter.encounter_action_requested.emit("engage")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	var battle_state := StateHash.of(main.game_state())
	var battle_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	stale_view.encounter_action_requested.emit("forged")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE,
		"a detached legacy view cannot route an action through the current host")
	assert_eq(StateHash.of(main.game_state()), battle_state,
		"a stale child signal cannot change the battle state")
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), battle_rng,
		"a stale child signal cannot consume gameplay RNG")
	var battle := main.current_screen() as SkeletonBattleScreen
	assert_eq(String(battle.get("_return_screen")), SkeletonScreen.ENCOUNTER)
	battle.navigate_requested.emit(SkeletonScreen.ENCOUNTER)
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_eq((main.current_screen() as SkeletonEncounterTileScreen).player_position(), battle_from,
		"battle return keeps local exploration position")
	(main.current_screen() as SkeletonEncounterTileScreen).encounter_exit_requested.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_false((main.get("_encounter_position") as Vector2).is_finite(),
		"leaving the site clears local position instead of writing it into world state")


func test_native_and_legacy_bamboo_full_action_trace_has_matching_state_rng_and_report() -> void:
	var legacy_trace := _main_action_sequence(false)
	var native_trace := _main_action_sequence(true)
	assert_eq(legacy_trace.size(), 3, "trace covers explore, forage, engage, and battle return")
	assert_eq(native_trace.size(), legacy_trace.size())
	for index in range(legacy_trace.size()):
		var legacy_step := legacy_trace[index] as Dictionary
		var native_step := native_trace[index] as Dictionary
		assert_eq(native_step["action"], legacy_step["action"])
		assert_eq(native_step["state_before"], legacy_step["state_before"],
			"%s begins from the same canonical state" % native_step["action"])
		assert_eq(native_step["rng_before"], legacy_step["rng_before"],
			"%s begins from the same named RNG cursors" % native_step["action"])
		assert_eq(native_step["state_after"], legacy_step["state_after"],
			"%s produces the same canonical state through Main" % native_step["action"])
		assert_eq(native_step["rng_after"], legacy_step["rng_after"],
			"%s produces the same named RNG cursors through Main" % native_step["action"])
		assert_eq(native_step["screen_after"], legacy_step["screen_after"],
			"%s routes to the same host screen" % native_step["action"])
		if native_step["action"] == "engage":
			assert_eq(native_step["battle_report"], legacy_step["battle_report"],
				"BattleReport matches field-for-field")
			assert_eq(native_step["screen_after_return"], legacy_step["screen_after_return"])
			assert_eq(native_step["state_after_return"], legacy_step["state_after_return"])
			assert_eq(native_step["rng_after_return"], legacy_step["rng_after_return"])


func test_native_encounter_hud_tracks_standard_and_wide_viewports() -> void:
	for viewport_size in [Vector2i(640, 360), Vector2i(1280, 720), Vector2i(1600, 900)]:
		var viewport := SubViewport.new()
		viewport.size = viewport_size
		add_child_autofree(viewport)
		var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
		var context := SkeletonMain.encounter_context(_state_at("tile.qinghe.bamboo_road"))
		context["native_encounter_view"] = true
		screen.enter(context)
		viewport.add_child(screen)
		await get_tree().process_frame
		var native := screen.get("_native_view") as SkeletonBambooMovementPreview
		assert_not_null(native, "native Bamboo view is active at %s" % viewport_size)
		assert_eq(viewport.get_visible_rect().size, Vector2(viewport_size),
			"the test exercises the requested viewport size")
		var header := native.get_node("HUD/Header") as Control
		assert_almost_eq(header.size.x, float(viewport_size.x), 0.01,
			"HUD header spans the viewport at %s" % viewport_size)
		var exit_button := native.get_node("HUD/Header/Exit") as Button
		assert_true(header.get_global_rect().encloses(exit_button.get_global_rect()),
			"exit control remains within the fixed HUD at %s" % viewport_size)
		assert_true(exit_button.get_global_rect().end.x <= viewport_size.x,
			"exit control remains on-screen at %s" % viewport_size)


func test_main_repeated_native_encounter_enter_exit_releases_each_view() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	main.set("_state", _state_at("tile.qinghe.bamboo_road"))
	main.call("_goto_world")
	var retired_screens: Array[SkeletonScreen] = []
	for cycle in range(30):
		var world := main.current_screen() as SkeletonWorldScreen
		assert_not_null(world, "cycle %d begins on World" % cycle)
		assert_eq(world.encounter_enter_requested.get_connections().size(), 1,
			"one host connection enters encounter on cycle %d" % cycle)
		world.encounter_enter_requested.emit()
		var encounter := main.current_screen() as SkeletonEncounterTileScreen
		assert_not_null(encounter.get("_native_view"),
			"cycle %d selects the native Bamboo PackedScene" % cycle)
		assert_eq(encounter.encounter_exit_requested.get_connections().size(), 1,
			"one host connection exits encounter on cycle %d" % cycle)
		retired_screens.append(world)
		retired_screens.append(encounter)
		encounter.encounter_exit_requested.emit()
		assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
		var active_count := 0
		for child in main.get_children():
			if child is SkeletonScreen:
				active_count += 1
		assert_eq(active_count, 1, "exactly one active screen after cycle %d" % cycle)
		await get_tree().process_frame
		assert_false(is_instance_valid(world), "retired World frees after cycle %d" % cycle)
		assert_false(is_instance_valid(encounter), "retired Encounter frees after cycle %d" % cycle)
	assert_eq(retired_screens.size(), 60)
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)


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

func test_main_selects_a_native_map_for_every_encounter_template() -> void:
	var native_tiles := {
		"tile.qinghe.bamboo_road": "bamboo_pass",
		"tile.qinghe.stone_buddha_cliff": "cliff_approach",
		"tile.qinghe.ruined_temple": "temple_wood",
		"tile.qinghe.abandoned_escort": "escort_farmland",
		"tile.qinghe.blackwind_foothill": "bandit_foothill",
		"tile.qinghe.mass_grave": "burial_wetland",
	}
	for tile_id_v in native_tiles:
		var tile_id := String(tile_id_v)
		var main := MAIN_SCENE.instantiate() as SkeletonMain
		main.set_save_dir(TEST_SAVE_DIR)
		add_child_autofree(main)
		var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
		state["player_tile"] = tile_id
		main.set("_state", state)
		main.call("_goto_encounter")
		var encounter := main.current_screen() as SkeletonEncounterTileScreen
		assert_not_null(encounter.get("_native_view"), tile_id + " selects its authored native map")
		assert_null(encounter.get("_legacy_view"), tile_id + " mounts only one renderer")
		assert_eq(encounter.biome_profile(), String(native_tiles[tile_id]), tile_id + " keeps its biome")


func test_main_bamboo_scene_override_is_opt_in_and_restores_authored_scene() -> void:
	var candidate_root := Node2D.new()
	candidate_root.name = "BambooCandidate"
	for node_name in ["Props", "ActionAnchors", "ReviewMarker"]:
		var child := Node2D.new()
		child.name = node_name
		candidate_root.add_child(child)
		child.owner = candidate_root
	var spawn := Marker2D.new()
	spawn.name = "Spawn"
	candidate_root.add_child(spawn)
	spawn.owner = candidate_root
	var candidate := PackedScene.new()
	assert_eq(candidate.pack(candidate_root), OK, "candidate map packs as a reusable scene")
	candidate_root.free()

	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player_tile"] = "tile.qinghe.bamboo_road"
	main.set("_state", state)
	var before_state := StateHash.of(main.game_state())
	var before_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	main.set_encounter_map_override("tile.qinghe.bamboo_road", candidate)
	main.call("_goto_encounter")
	var encounter := main.current_screen() as SkeletonEncounterTileScreen
	var native := encounter.get("_native_view") as SkeletonBambooMovementPreview
	var map := native.get("_map") as Node2D
	assert_eq(map.name, "BambooPass")
	assert_not_null(map.get_node_or_null("ReviewMarker"),
		"Main's Bamboo scene override reaches the native preview")
	assert_eq(StateHash.of(main.game_state()), before_state)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), before_rng)

	main.set_encounter_map_override("tile.qinghe.bamboo_road", null)
	encounter.encounter_exit_requested.emit()
	main.call("_goto_encounter")
	encounter = main.current_screen() as SkeletonEncounterTileScreen
	native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	map = native.get("_map") as Node2D
	assert_null(map.get_node_or_null("ReviewMarker"), "clearing the override restores the default")
	assert_not_null(map.get_node_or_null("Terrain"), "authored Bamboo terrain is mounted again")
	assert_eq(StateHash.of(main.game_state()), before_state)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), before_rng)


func test_main_selects_authored_native_temple_and_preserves_canonical_talk() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player_tile"] = "tile.qinghe.ruined_temple"
	main.set("_state", state)
	main.call("_goto_encounter")
	var encounter := main.current_screen() as SkeletonEncounterTileScreen
	var native := encounter.get("_native_view") as SkeletonBambooMovementPreview
	assert_not_null(native, "the third encounter mounts a native location scene")
	assert_null(encounter.get("_legacy_view"), "temple host has one renderer")
	assert_eq(encounter.biome_profile(), "temple_wood")
	var map := native.get("_map") as Node2D
	assert_eq(map.name, "RuinedTemple")
	assert_eq(map.get_node("ActionAnchors").get_child_count(), 7)
	assert_eq(map.get_node("Blockers").get_child_count(), 5)
	assert_eq(map.get_node("Blockers").scene_file_path,
		"res://labs/skeleton_lab/screens/encounter/maps/components/ruined_temple_blockers.tscn",
		"the Temple map instances its reusable ruin collision layout")
	var forest := map.get_node("Props/ForestV19") as Node2D
	var cover := map.get_node("Props/GroundCoverV19") as Node2D
	assert_not_null(forest, "the normal Temple map owns its rooted forest scene")
	assert_not_null(cover, "the normal Temple map owns its nonblocking foliage scene")
	assert_null(map.get_node_or_null("Props/ForestFringe"),
		"the production scene must not retain a hidden duplicate forest collider set")
	assert_eq(forest.get_child_count(), 81, "the authored forest retains its rooted tree instances")
	assert_eq(cover.get_child_count(), 243, "the understory clusters remain separate from solid props")
	var template := SkeletonEncounterTileCatalog.template_for("tile.qinghe.ruined_temple")
	for action_v in (template["actions"] as Array) + (template["wilderness_actions"] as Array):
		var action := action_v as Dictionary
		var anchor := map.get_node("ActionAnchors/" + String(action["id"])) as SkeletonInteractionAnchor
		var point: Array = action["position"]
		var expected := Vector2(float(point[0]), float(point[1]))
		if String(action.get("space", "")).is_empty():
			expected += Vector2(680, 384)
		assert_eq(anchor.position, expected, String(action["id"]) + " matches the catalog coordinate space")
		assert_eq(anchor.action_kind, String(action["kind"]))
	_move_to_action(encounter, "talk")
	assert_true(encounter.interaction_available("talk"))
	var before := StateHash.of(main.game_state())
	var rng_before := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	encounter.encounter_action_requested.emit("talk")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var refreshed := main.current_screen() as SkeletonEncounterTileScreen
	var refreshed_native := refreshed.get("_native_view") as SkeletonBambooMovementPreview
	assert_string_contains((refreshed_native.get_node("%Receipt") as Label).text, "拳谱")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), rng_before)


func test_main_selects_authored_native_escort_yard_and_preserves_canonical_talk() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player_tile"] = "tile.qinghe.abandoned_escort"
	main.set("_state", state)
	main.call("_goto_encounter")
	var encounter := main.current_screen() as SkeletonEncounterTileScreen
	var native := encounter.get("_native_view") as SkeletonBambooMovementPreview
	assert_not_null(native, "the Escort Yard mounts a native location scene")
	assert_null(encounter.get("_legacy_view"), "the Escort Yard host has one renderer")
	assert_eq(encounter.biome_profile(), "escort_farmland")
	var map := native.get("_map") as Node2D
	assert_eq(map.name, "EscortYard")
	assert_eq(map.get_node("ActionAnchors").get_child_count(), 7)
	assert_eq(map.get_node("Blockers").get_child_count(), 5)
	assert_eq(map.get_node("Blockers").scene_file_path,
		"res://labs/skeleton_lab/screens/encounter/maps/components/escort_yard_blockers.tscn")
	assert_eq(map.get_node("Props").get_child_count(), 8,
		"the authored map has three patrols, one player and four farmland props")
	var template := SkeletonEncounterTileCatalog.template_for("tile.qinghe.abandoned_escort")
	for action_v in (template["actions"] as Array) + (template["wilderness_actions"] as Array):
		var action := action_v as Dictionary
		var anchor := map.get_node("ActionAnchors/" + String(action["id"])) as SkeletonInteractionAnchor
		var point: Array = action["position"]
		var expected := Vector2(float(point[0]), float(point[1]))
		if String(action.get("space", "")).is_empty():
			expected += Vector2(680, 384)
		assert_eq(anchor.position, expected, String(action["id"]) + " matches its catalog coordinate space")
		assert_eq(anchor.action_kind, String(action["kind"]))
		assert_true(anchor.scene_file_path.ends_with("interaction_anchor.tscn"))
	for index in 5:
		var blocker := map.get_node("Blockers").get_child(index) as StaticBody2D
		var rect: Array = template["blockers"][index]
		assert_eq(blocker.position, Vector2(680 + float(rect[0]) + float(rect[2]) * 0.5,
			384 + float(rect[1]) + float(rect[3]) * 0.5), "blocker %d matches its catalog footprint" % index)
	_move_to_action(encounter, "talk")
	assert_true(encounter.interaction_available("talk"), "the catalog escort anchor resolves")
	var before := StateHash.of(main.game_state())
	var rng_before := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	encounter.encounter_action_requested.emit("talk")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var refreshed := main.current_screen() as SkeletonEncounterTileScreen
	var refreshed_native := refreshed.get("_native_view") as SkeletonBambooMovementPreview
	assert_string_contains((refreshed_native.get_node("%Receipt") as Label).text, "账册")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), rng_before)


func test_main_selects_authored_native_bandit_camp_and_preserves_canonical_explore() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player_tile"] = "tile.qinghe.blackwind_foothill"
	main.set("_state", state)
	main.call("_goto_encounter")
	var encounter := main.current_screen() as SkeletonEncounterTileScreen
	var native := encounter.get("_native_view") as SkeletonBambooMovementPreview
	assert_not_null(native, "Blackwind Foothill mounts a native location scene")
	assert_null(encounter.get("_legacy_view"), "the bandit-camp host has one renderer")
	assert_eq(encounter.biome_profile(), "bandit_foothill")
	var map := native.get("_map") as Node2D
	assert_eq(map.name, "BanditCamp")
	assert_eq(map.get_node("ActionAnchors").get_child_count(), 6)
	assert_eq(map.get_node("Blockers").get_child_count(), 6)
	assert_eq(map.get_node("Blockers").scene_file_path,
		"res://labs/skeleton_lab/screens/encounter/maps/components/bandit_camp_blockers.tscn")
	assert_eq(map.get_node("Props").get_child_count(), 8,
		"the authored map has three patrols, one player and four camp props")
	var template := SkeletonEncounterTileCatalog.template_for("tile.qinghe.blackwind_foothill")
	for action_v in (template["actions"] as Array) + (template["wilderness_actions"] as Array):
		var action := action_v as Dictionary
		var anchor := map.get_node("ActionAnchors/" + String(action["id"])) as SkeletonInteractionAnchor
		var point: Array = action["position"]
		var expected := Vector2(float(point[0]), float(point[1]))
		if String(action.get("space", "")).is_empty():
			expected += Vector2(680, 384)
		assert_eq(anchor.position, expected, String(action["id"]) + " matches its catalog coordinate space")
		assert_eq(anchor.action_kind, String(action["kind"]))
		assert_true(anchor.scene_file_path.ends_with("interaction_anchor.tscn"))
	for index in 6:
		var blocker := map.get_node("Blockers").get_child(index) as StaticBody2D
		var rect: Array = template["blockers"][index]
		assert_eq(blocker.position, Vector2(680 + float(rect[0]) + float(rect[2]) * 0.5,
			384 + float(rect[1]) + float(rect[3]) * 0.5), "blocker %d matches its catalog footprint" % index)
		var shape := (blocker.get_node("CollisionShape2D") as CollisionShape2D).shape as RectangleShape2D
		assert_eq(shape.size, Vector2(float(rect[2]), float(rect[3])))
	_move_to_action(encounter, "explore")
	assert_true(encounter.interaction_available("explore"), "the catalog gate action resolves")
	var before := StateHash.of(main.game_state())
	var rng_before := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	encounter.encounter_action_requested.emit("explore")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), rng_before)


func test_main_selects_authored_native_mass_grave_and_preserves_canonical_talk() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player_tile"] = "tile.qinghe.mass_grave"
	main.set("_state", state)
	main.call("_goto_encounter")
	var encounter := main.current_screen() as SkeletonEncounterTileScreen
	var native := encounter.get("_native_view") as SkeletonBambooMovementPreview
	assert_not_null(native, "Mass Grave mounts a native location scene")
	assert_null(encounter.get("_legacy_view"), "Mass Grave host has one renderer")
	assert_eq(encounter.biome_profile(), "burial_wetland")
	var map := native.get("_map") as Node2D
	assert_eq(map.name, "MassGrave")
	assert_eq(map.get_node("ActionAnchors").get_child_count(), 7)
	assert_eq(map.get_node("Blockers").get_child_count(), 5)
	assert_eq(map.get_node("Blockers").scene_file_path,
		"res://labs/skeleton_lab/screens/encounter/maps/components/mass_grave_blockers.tscn")
	assert_eq(map.get_node("Props").get_child_count(), 9,
		"the authored map has three patrols, one player and five wetland props")
	var template := SkeletonEncounterTileCatalog.template_for("tile.qinghe.mass_grave")
	for action_v in (template["actions"] as Array) + (template["wilderness_actions"] as Array):
		var action := action_v as Dictionary
		var anchor := map.get_node("ActionAnchors/" + String(action["id"])) as SkeletonInteractionAnchor
		var point: Array = action["position"]
		var expected := Vector2(float(point[0]), float(point[1]))
		if String(action.get("space", "")).is_empty():
			expected += Vector2(680, 384)
		assert_eq(anchor.position, expected, String(action["id"]) + " matches its catalog coordinate space")
		assert_eq(anchor.action_kind, String(action["kind"]))
		assert_true(anchor.scene_file_path.ends_with("interaction_anchor.tscn"))
	for index in 5:
		var blocker := map.get_node("Blockers").get_child(index) as StaticBody2D
		var rect: Array = template["blockers"][index]
		assert_eq(blocker.position, Vector2(680 + float(rect[0]) + float(rect[2]) * 0.5,
			384 + float(rect[1]) + float(rect[3]) * 0.5), "blocker %d matches its catalog footprint" % index)
		var shape := (blocker.get_node("CollisionShape2D") as CollisionShape2D).shape as RectangleShape2D
		assert_eq(shape.size, Vector2(float(rect[2]), float(rect[3])))
	_move_to_action(encounter, "talk")
	assert_true(encounter.interaction_available("talk"), "the catalog gravekeeper anchor resolves")
	var before := StateHash.of(main.game_state())
	var rng_before := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	encounter.encounter_action_requested.emit("talk")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var refreshed := main.current_screen() as SkeletonEncounterTileScreen
	var refreshed_native := refreshed.get("_native_view") as SkeletonBambooMovementPreview
	assert_string_contains((refreshed_native.get_node("%Receipt") as Label).text, "镖记")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), rng_before)


func test_main_reuses_the_native_component_scenes_at_stone_buddha_cliff() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	add_child_autofree(main)
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player_tile"] = "tile.qinghe.stone_buddha_cliff"
	main.set("_state", state)
	main.call("_goto_encounter")
	var encounter := main.current_screen() as SkeletonEncounterTileScreen
	var native := encounter.get("_native_view") as SkeletonBambooMovementPreview
	assert_not_null(native, "the cliff uses the same reusable native encounter host")
	assert_null(encounter.get("_legacy_view"), "the cliff mounts one renderer")
	assert_eq(encounter.biome_profile(), "cliff_approach")
	var map := native.get("_map") as Node2D
	assert_eq(map.name, "CliffApproach")
	assert_eq(map.get_node("ActionAnchors").get_child_count(), 7,
		"all existing local and wilderness actions are placed instances in the scene file")
	assert_eq(map.get_node("Blockers").get_child_count(), 5,
		"the five catalog blockers are editor-visible physics bodies")
	var props := map.get_node("Props")
	assert_eq(props.get_child_count(), 8,
		"the authored scene has three patrols, one player, and four scenery instances")
	var template := SkeletonEncounterTileCatalog.template_for("tile.qinghe.stone_buddha_cliff")
	for action_v in (template["actions"] as Array) + (template["wilderness_actions"] as Array):
		var action := action_v as Dictionary
		var anchor := map.get_node("ActionAnchors/" + String(action["id"])) as SkeletonInteractionAnchor
		var action_point: Array = action["position"]
		var expected_position := Vector2(float(action_point[0]), float(action_point[1]))
		if String(action.get("space", "")).is_empty():
			expected_position += Vector2(680, 384)
		assert_eq(anchor.position, expected_position, String(action["id"]) + " keeps its catalog coordinate space")
		assert_eq(anchor.action_kind, String(action["kind"]), String(action["id"]) + " keeps its canonical action kind")
		assert_true(anchor.scene_file_path.ends_with("interaction_anchor.tscn"),
			String(action["id"]) + " is a PackedScene instance placed in the map")
	for index in 5:
		var blocker := map.get_node("Blockers").get_child(index) as StaticBody2D
		var rect: Array = template["blockers"][index]
		assert_eq(blocker.position, Vector2(680 + float(rect[0]) + float(rect[2]) * 0.5,
			384 + float(rect[1]) + float(rect[3]) * 0.5), "blocker %d keeps the catalog footprint" % index)
	_move_to_action(encounter, "talk")
	assert_true(encounter.interaction_available("talk"), "catalog monk anchor resolves on the cliff map")
	var before := StateHash.of(main.game_state())
	var rng_before := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	encounter.encounter_action_requested.emit("talk")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	assert_string_contains(((main.current_screen() as SkeletonEncounterTileScreen).get("_native_view") as SkeletonBambooMovementPreview).get_node("%Receipt").text, "石屑")
	assert_eq(StateHash.of(main.game_state()), before, "narrative remains a canonical read-only outcome")
	assert_eq((main.call("_get_world_rng") as RngService).snapshot_cursors(), rng_before,
		"narrative traversal and scene refresh do not advance gameplay RNG")
