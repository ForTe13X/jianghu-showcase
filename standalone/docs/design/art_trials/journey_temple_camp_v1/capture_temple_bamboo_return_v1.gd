extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_world_entry_v1.gd"
## Fresh Godot process: Continue saved Temple, inspect reverse Journey, travel to Bamboo.


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main.set_save_dir(candidate_save_dir)
	add_child(_main)
	call_deferred("_run")


func _run() -> void:
	await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.MENU:
		_fail("fresh process did not start at Menu")
		return
	var saved := _main._peek_save() as Dictionary
	if saved.is_empty() or String(saved.get("player_tile", "")) != TILE:
		_fail("separate-process Temple save unavailable")
		return
	var saved_hash := StateHash.of(saved)
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or String(_main._state.get("player_tile", "")) != TILE \
			or StateHash.of(_main._state) != saved_hash:
		_fail("separate-process Continue did not restore exact Temple state")
		return
	print("Temple return: separate-process Continue restored exact Temple save")
	await _hold(30)
	# The natural arrival has satiety 40; the two-day return costs 40 and is
	# intentionally terminal. Stage only this presentation fixture's supply.
	_main._state["satiety"] = 80
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged return satiety invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	print("Temple return: isolated fixture staged satiety 80 after exact cold restore")
	var world := _main.current_screen()
	world.call("_set_active_tab", 0)
	await get_tree().process_frame
	var panel := world.get_node("%WorldMapPanel") as Control
	if not bool(panel.call("focus_tile", BAMBOO_TILE)):
		_fail("Bamboo neighbor unavailable from Temple")
		return
	print("Temple return: Bamboo offer=", (world.get("_travel_offers") as Dictionary).get(BAMBOO_TILE))
	var bamboo_button: Button = null
	for child in panel.get_node("%Canvas").get_children():
		if child is Button and String(child.get_meta("tile_id", "")) == BAMBOO_TILE:
			bamboo_button = child as Button
			break
	if bamboo_button == null or not await _activate(bamboo_button):
		_fail("Bamboo World button unavailable")
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD:
		_fail("first Bamboo activation should select route")
		return
	print("Temple return: after first route press pending=", world.get("_pending_route_id"),
		" selected=", panel.call("focused_tile_id"))
	if not await _activate(bamboo_button):
		return
	print("Temple return: after second route press screen=", _main.current_screen_id())
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Bamboo World route did not open Journey")
		return
	var journey := _main.current_screen() as SkeletonJourneyScreen
	var context := journey.journey_context()
	if SkeletonJourneyScreen.temple_art_direction(context) != -1:
		_fail("reverse Bamboo Journey did not select the disclosed painted scene")
		return
	print("Temple return: reverse painted Journey selected")
	await _hold(30)
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	journey.get_viewport().gui_release_focus()
	var initial_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 15:
		await _tap_key(KEY_RIGHT)
	await _hold(24)
	var middle_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 18:
		await _tap_key(KEY_RIGHT)
	await _hold(24)
	var final_cell := journey.get("_caravan_cell") as Vector2i
	if middle_cell.x <= initial_cell.x or final_cell.x <= middle_cell.x:
		_fail("caravan did not cross reverse painted road")
		return
	if StateHash.of(_main._state) != before_hash \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("midpoint observation changed canonical state or world RNG")
		return
	print("Temple return: caravan cells ", initial_cell, " -> ", middle_cell, " -> ", final_cell,
		"; observation state/RNG unchanged")
	if not await _activate(journey.get_node("%Continue") as Button):
		return
	await _hold(20)
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or String(_main._state.get("player_tile", "")) != BAMBOO_TILE \
			or not SkeletonGameState.is_valid(_main._state) \
			or _main._peek_save() != _main._state:
		_fail("return Journey did not arrive at saved Bamboo World tile")
		return
	print("Temple return complete: saved Bamboo arrival through normal Main travel")
	await _hold(60)
	get_tree().quit()
