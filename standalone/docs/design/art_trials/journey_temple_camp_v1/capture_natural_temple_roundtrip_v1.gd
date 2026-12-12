extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_world_entry_v1.gd"
## Normal New Game -> Town market scavenge -> Temple -> eat -> Bamboo return.

const FOOD := "item.consumable.qinghe_shaobing"


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main.set_save_dir(candidate_save_dir)
	_main.set_run_seed(5)
	add_child(_main)
	call_deferred("_run")


func _run() -> void:
	await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.MENU:
		_fail("round trip did not start at Menu")
		return
	await _hold(20)
	if not await _activate(_main.current_screen().get_node("%NewGame") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.TOWN:
		_fail("New Game did not enter Town")
		return
	var town := _main.current_screen() as SkeletonQingheTownScreen
	for _step in 120:
		if String(town.get("_near_kind")) == "market":
			break
		await _tap_key(KEY_D)
	if String(town.get("_near_kind")) != "market":
		_fail("market approach blocked at " + str(town.get("_player")))
		return
	await _hold(30)
	await _tap_key(KEY_E)
	if int((_main._state.get("inventory", {}) as Dictionary).get("owned", {}).get(FOOD, 0)) != 1 \
			or _main._peek_save() != _main._state:
		_fail("normal Town market did not persist the expected food")
		return
	print("Natural round trip: ordinary Town market yielded Qinghe shaobing")
	await _hold(36)
	for _step in 120:
		if String(town.get("_near_kind")) == "town_exit":
			break
		await _tap_key(KEY_A)
	if String(town.get("_near_kind")) != "town_exit":
		_fail("Town west gate approach blocked at " + str(town.get("_player")))
		return
	await _tap_key(KEY_E)
	if _main.current_screen_id() == SkeletonScreen.TOWN and bool(town.get("_detail").visible):
		if not await _activate(town.get("_site_action") as Button):
			return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Town west gate did not open Bamboo Journey")
		return
	await _hold(30)
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or String(_main._state.get("player_tile", "")) != BAMBOO_TILE:
		_fail("Bamboo Journey did not arrive at Bamboo World")
		return
	await _hold(30)
	if not await _choose_world_tile(TILE):
		return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Temple World route did not open Journey")
		return
	await _hold(30)
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or String(_main._state.get("player_tile", "")) != TILE \
			or int(_main._state.get("satiety", -1)) != 40:
		_fail("Temple arrival had unexpected travel state")
		return
	print("Natural round trip: Temple arrived with satiety 40 and saved state")
	await _hold(32)
	var world := _main.current_screen()
	world.call("_set_active_tab", 2)
	await get_tree().process_frame
	var food_button: Button = null
	for child in world.get_node("%EquipBox").get_children():
		if child is Button and String(child.get_meta("item_id", "")) == FOOD:
			food_button = child as Button
			break
	if food_button == null or not await _activate(food_button):
		_fail("natural food action unavailable at Temple")
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or int(_main._state.get("satiety", -1)) != 60 \
			or int((_main._state.get("inventory", {}) as Dictionary).get("owned", {}).get(FOOD, 0)) != 0 \
			or _main._peek_save() != _main._state:
		_fail("Temple food consumption did not commit and save exactly")
		return
	print("Natural round trip: ate market shaobing through World inventory, satiety 60")
	await _hold(40)
	if not await _choose_world_tile(BAMBOO_TILE):
		return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Bamboo return World route did not open Journey")
		return
	var journey := _main.current_screen() as SkeletonJourneyScreen
	if SkeletonJourneyScreen.temple_art_direction(journey.journey_context()) != -1:
		_fail("return Journey did not select reverse painted road")
		return
	await _hold(30)
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	journey.get_viewport().gui_release_focus()
	var first_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 15:
		await _tap_key(KEY_RIGHT)
	await _hold(12)
	var middle_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 18:
		await _tap_key(KEY_RIGHT)
	await _hold(12)
	var final_cell := journey.get("_caravan_cell") as Vector2i
	if not (first_cell.x < middle_cell.x and middle_cell.x < final_cell.x) \
			or StateHash.of(_main._state) != before_hash \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("reverse painted Journey observation changed state/RNG or caravan stalled")
		return
	print("Natural round trip: reverse caravan cells ", first_cell, " -> ", middle_cell, " -> ", final_cell)
	if not await _activate(journey.get_node("%Continue") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or String(_main._state.get("player_tile", "")) != BAMBOO_TILE \
			or int(_main._state.get("satiety", -1)) != 20 \
			or not SkeletonGameState.is_valid(_main._state) \
			or _main._peek_save() != _main._state:
		_fail("natural Bamboo return did not persist valid exact state")
		return
	print("Natural round trip complete: normal market food and saved Bamboo return, satiety 20")
	await _hold(65)
	get_tree().quit()


func _choose_world_tile(tile_id: String) -> bool:
	var world := _main.current_screen()
	world.call("_set_active_tab", 0)
	await get_tree().process_frame
	var panel := world.get_node("%WorldMapPanel") as Control
	if not bool(panel.call("focus_tile", tile_id)):
		_fail("World map did not offer " + tile_id)
		return false
	var tile_button: Button = null
	for child in panel.get_node("%Canvas").get_children():
		if child is Button and String(child.get_meta("tile_id", "")) == tile_id:
			tile_button = child as Button
			break
	if tile_button == null or not await _activate(tile_button):
		return false
	if _main.current_screen_id() != SkeletonScreen.WORLD:
		_fail("first World activation should select route")
		return false
	return await _activate(tile_button)
