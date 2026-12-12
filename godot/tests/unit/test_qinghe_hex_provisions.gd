extends GutTest
## Actual pantry transactions. Local positioning and depleted-day setup are
## initialized fixtures; no walking, journey or balance claim is made here.
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const MAIN_SCENE = preload("res://labs/skeleton_lab/main.tscn")
const FOOD: String = "item.consumable.qinghe_shaobing"
const TABLE: String = "loot.qinghe.farmland_provisions"
const TMP_DIR: String = "user://test_qinghe_hex_provisions"

func before_each() -> void:
	_wipe()

func after_each() -> void:
	await get_tree().process_frame
	_wipe()

func test_authored_pantries_have_exact_food_recipe_without_initial_grants() -> void:
	var state := World.new_hex_game(43)
	assert_true(Inventory.is_valid(state[World.INVENTORY_KEY]))
	assert_eq(Inventory.count(state[World.INVENTORY_KEY], FOOD), 0)
	var table: LtLootTableDef = World.load_loot_tables()[TABLE]
	assert_eq(table.entries, [])
	assert_eq(table.roll_count, 0)
	assert_eq(table.guaranteed, [FOOD, FOOD])
	for tile_id: String in WorldQingheHexRegion.PROVISION_TILE_IDS:
		assert_eq(World.tile_loot_table_id(state, tile_id), TABLE)
		assert_gt(state["world"]["tiles"][tile_id]["resource_pools"]["grain"], 0)
		assert_eq(state["world"]["tiles"][tile_id]["respawn_day"], 0)
	for tile_id: String in WorldQingheHexRegion.LEGACY_TILE_IDS:
		assert_ne(World.tile_loot_table_id(state, tile_id), TABLE)

func test_actual_main_search_save_and_owned_food_consumption_preserve_time_and_rng() -> void:
	var source := _source("tile.qinghe.south_fields")
	assert_true(SaveManager.save(TMP_DIR, source))
	var main := _boot()
	main.call("_on_resume_current_world_requested")
	main.call("_on_scavenge_requested")
	var found := main.game_state().duplicate(true)
	assert_eq(Inventory.count(found[World.INVENTORY_KEY], FOOD), 2)
	assert_eq(found["world"]["tiles"][source["player_tile"]]["resource_pools"]["grain"],
		source["world"]["tiles"][source["player_tile"]]["resource_pools"]["grain"] - 1)
	assert_eq(found["commodities"], {"cloth": 1, "grain": 1})
	assert_eq(found["scavenged"][source["player_tile"]], source["current_day"])
	assert_eq(found["current_day"], source["current_day"])
	assert_eq(found["satiety"], source["satiety"], "existing scavenge has no invented day or satiety cost")
	var expected_rng := RngService.new(43)
	expected_rng.stream("loot")
	assert_eq(found["world_rng_cursors"], World.encode_rng_cursors(expected_rng.snapshot_cursors()),
		"guaranteed-only food serializes existing loot stream without random draws")
	assert_eq(SaveManager.load_latest(TMP_DIR, World.save_state_migrations()), found)
	var slots := _slots()
	main.call("_on_scavenge_requested")
	assert_eq(main.game_state(), found)
	assert_eq(_slots(), slots)
	# Consumption belongs to the existing atlas/Town inventory surface; local
	# field resume is now a different screen and does not expose that control.
	main.call("_on_world_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(main.game_state(), found, "opening inventory access is presentation only")
	main.call("_on_consume_requested", FOOD)
	var eaten := main.game_state().duplicate(true)
	assert_eq(Inventory.count(eaten[World.INVENTORY_KEY], FOOD), 1)
	assert_eq(eaten["satiety"], found["satiety"] + 20)
	assert_eq(eaten["player"]["stats"]["hp"], found["player"]["stats"]["hp"] + 4)
	assert_eq(eaten["current_day"], found["current_day"])
	assert_eq(eaten["world_rng_cursors"], found["world_rng_cursors"])
	assert_eq(SaveManager.load_latest(TMP_DIR, World.save_state_migrations()), eaten)

func test_parent_pantry_lease_is_shared_across_two_local_pois_and_forged_repeat() -> void:
	var source := _source("tile.qinghe.eastern_fields")
	assert_true(SaveManager.save(TMP_DIR, source))
	var main := _boot()
	main.call("_on_resume_current_world_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER,
		"default resume enters the real local map without a text action page")
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(screen)
	if screen == null:
		return
	_stand_at(screen, "loot")
	assert_true(screen.interaction_available("loot"))
	main.call("_on_encounter_action_requested", "loot")
	var found := main.game_state().duplicate(true)
	assert_eq(Inventory.count(found[World.INVENTORY_KEY], FOOD), 2)
	var slots := _slots()
	var refreshed := main.current_screen() as SkeletonEncounterTileScreen
	_stand_at(refreshed, "wild_forage")
	assert_false(refreshed.interaction_available("wild_forage"), "second POI uses the same parent cooldown")
	main.call("_on_encounter_action_requested", "wild_forage")
	assert_push_error("地点行动未知或已过期")
	assert_eq(main.game_state(), found)
	assert_eq(_slots(), slots)
	main.call("_on_scavenge_requested")
	assert_eq(main.game_state(), found, "direct duplicate source request is also a no-op")
	assert_eq(_slots(), slots)

func test_depleted_grain_refuses_food_recipe_even_when_other_resources_remain() -> void:
	var source := _source("tile.qinghe.south_fields")
	source["world"]["tiles"][source["player_tile"]]["resource_pools"]["grain"] = 0
	assert_eq(World.tile_loot_table_id(source, source["player_tile"]), "")
	var rng := RngService.new(43)
	var before := source.duplicate(true)
	var refused := World.scavenge(source, World.load_loot_tables()[TABLE], rng, Catalog.load())
	assert_false(refused["committed"])
	assert_eq(refused["items"], [])
	assert_eq(source, before)
	assert_eq(rng.snapshot_cursors(), {})
	assert_true(SaveManager.save(TMP_DIR, source))
	var main := _boot()
	main.call("_on_resume_current_world_requested")
	main.call("_on_scavenge_requested")
	assert_eq(Inventory.count(main.game_state()[World.INVENTORY_KEY], FOOD), 0)
	assert_eq(main.game_state()["commodities"], {"cloth": 1})
	assert_eq(main.game_state()["world_rng_cursors"], {})
	var legacy := World.new_game(43)
	assert_false(World.scavenge(legacy, World.load_loot_tables()[TABLE], RngService.new(43))["committed"],
		"the finite recipe cannot be injected at a historical Town grain pool")

func _source(tile_id: String) -> Dictionary:
	var state := World.new_hex_game(43)
	assert_true(Inventory.is_valid(state[World.INVENTORY_KEY]))
	assert_true(state.has(World.MARTIAL_BUILD_KEY))
	state["player_tile"] = tile_id
	state["player"]["stats"]["hp"] = 90
	state["satiety"] = 40
	return state

func _boot() -> SkeletonMain:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TMP_DIR)
	main.set_run_seed(43)
	add_child_autofree(main)
	return main

func _stand_at(screen: SkeletonEncounterTileScreen, action_id: String) -> void:
	var button := screen.call("_action_button", action_id) as Button
	assert_not_null(button, action_id)
	if button == null:
		return
	# Isolate source/action authorization; movement coverage belongs to the
	# local-map tests and native walkthrough, not this initialized positioning.
	screen.set("_player_position", (button.get_meta("world_position") as Vector2) - Vector2(12, 18))
	screen.call("_sync_player")

func _slots() -> Dictionary:
	var slots: Dictionary = {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path := TMP_DIR.path_join(name)
		slots[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else PackedByteArray()
	return slots

func _wipe() -> void:
	var path := ProjectSettings.globalize_path(TMP_DIR)
	if not path.replace("\\", "/").ends_with("/test_qinghe_hex_provisions"):
		return
	var directory := DirAccess.open(path)
	if directory == null:
		return
	for filename: String in directory.get_files():
		directory.remove(filename)
	DirAccess.remove_absolute(path)
