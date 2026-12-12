extends Node
## Opt-in Main-host evidence: discover Escort naturally, then inspect both
## disclosed Journey directions with the existing travel/save authority.

const MAIN: PackedScene = preload("res://labs/skeleton_lab/main.tscn")
const PAINT: PackedScene = preload("res://docs/design/art_trials/journey_bamboo_escort_v1/journey_paint_overlay_v1.tscn")
const PAINT_SCRIPT: Script = preload("res://docs/design/art_trials/journey_bamboo_escort_v1/journey_paint_overlay_v1.gd")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const ESCORT_TILE := "tile.qinghe.abandoned_escort"

@export var evidence_save_dir := "user://journey_bamboo_escort_v1_evidence"

var _main: SkeletonMain
var _failed := false


func _ready() -> void:
	_main = MAIN.instantiate() as SkeletonMain
	_main.set_save_dir(evidence_save_dir + "_" + str(Time.get_ticks_usec()))
	_main.set_run_seed(4)
	add_child(_main)
	call_deferred("_run")


func _run() -> void:
	await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.MENU:
		_fail("fresh Main did not start at Menu")
		return
	if not await _activate(_main.current_screen().get_node("%NewGame") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.TOWN:
		_fail("New Game did not enter Town")
		return
	var town := _main.current_screen() as SkeletonQingheTownScreen
	for _step in 4:
		await _tap_key(KEY_A)
	await _tap_key(KEY_E)
	if _main.current_screen_id() == SkeletonScreen.TOWN and bool(town.get("_detail").visible):
		if not await _activate(town.get("_site_action") as Button):
			return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Town west gate did not open Bamboo Journey")
		return
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or String(_main._state.get("player_tile", "")) != BAMBOO_TILE:
		_fail("Town-to-Bamboo travel did not arrive at Bamboo World")
		return
	print("Bamboo/Escort Main: arrived at Bamboo through ordinary Town travel")
	await _hold(20)
	if not await _choose_world_tile(ESCORT_TILE):
		return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Bamboo-to-Escort route did not open Journey")
		return
	var first_journey := _main.current_screen() as SkeletonJourneyScreen
	var first_context := first_journey.journey_context()
	print("Bamboo/Escort Main: first target_redacted=", first_context.get("target_redacted"))
	if bool(first_context.get("target_redacted", true)):
		var hidden_paint := PAINT.instantiate() as Control
		first_journey.add_child(hidden_paint)
		if hidden_paint.visible:
			_fail("redacted Escort target showed candidate art")
			return
		await _hold(24)
	else:
		if not await _observe_painted_journey(first_journey, 1):
			return
	if not await _activate(first_journey.get_node("%Continue") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or String(_main._state.get("player_tile", "")) != ESCORT_TILE \
			or not SkeletonGameState.is_valid(_main._state) \
			or _main._peek_save() != _main._state:
		_fail("first Escort arrival did not persist valid state")
		return
	print("Bamboo/Escort Main: first Escort arrival saved")
	var return_offer: Dictionary = (_main.current_screen().get("_travel_offers") as Dictionary).get(BAMBOO_TILE, {})
	print("Bamboo/Escort Main: Escort satiety=", _main._state.get("satiety"),
		" return_allowed=", return_offer.get("allowed"),
		" return_terminal=", return_offer.get("terminal_on_arrival"))
	if bool(return_offer.get("terminal_on_arrival", false)):
		# Isolated evidence fixture only: enough supplies to review the valid
		# reverse Journey without driving a terminal arrival.
		_main._state["satiety"] = 100
		if not SkeletonGameState.is_valid(_main._state):
			_fail("isolated return supply fixture invalid")
			return
		_main.call("_persist")
		_main.call("_goto_world")
		await get_tree().process_frame
		print("Bamboo/Escort Main: isolated return supply staged to 100 and saved")
	await _hold(24)
	if not await _choose_world_tile(BAMBOO_TILE):
		return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Escort-to-Bamboo route did not open Journey")
		return
	var reverse_journey := _main.current_screen() as SkeletonJourneyScreen
	if not await _observe_painted_journey(reverse_journey, -1):
		return
	if not await _activate(reverse_journey.get_node("%Continue") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or String(_main._state.get("player_tile", "")) != BAMBOO_TILE \
			or not SkeletonGameState.is_valid(_main._state) \
			or _main._peek_save() != _main._state:
		_fail("reverse Bamboo arrival did not persist valid state")
		return
	print("Bamboo/Escort Main: reverse painted Journey committed saved Bamboo arrival")
	print("Bamboo/Escort Main complete: native Journey pair preview; canonical state/RNG unchanged during each observation")
	await _hold(48)
	get_tree().quit()


func _observe_painted_journey(journey: SkeletonJourneyScreen, expected_direction: int) -> bool:
	var context := journey.journey_context()
	if bool(context.get("target_redacted", true)) \
			or int(PAINT_SCRIPT.art_direction(context)) != expected_direction:
		_fail("disclosed route did not match expected art direction")
		return false
	var paint := PAINT.instantiate() as Control
	journey.add_child(paint)
	if not paint.visible:
		_fail("disclosed Journey did not show candidate art")
		return false
	var before_hash := StateHash.of(_main._state)
	var before_save := _main._peek_save() as Dictionary
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	await _hold(30)
	journey.get_viewport().gui_release_focus()
	var start_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 15:
		await _tap_key(KEY_RIGHT)
	await _hold(24)
	var mid_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 17:
		await _tap_key(KEY_RIGHT)
	await _hold(24)
	var end_cell := journey.get("_caravan_cell") as Vector2i
	if not (start_cell.x < mid_cell.x and mid_cell.x < end_cell.x) \
			or not (start_cell.y >= 5 and start_cell.y <= 7) \
			or not (mid_cell.y >= 5 and mid_cell.y <= 7) \
			or not (end_cell.y >= 5 and end_cell.y <= 7):
		_fail("caravan failed to traverse painted road rows")
		return false
	if StateHash.of(_main._state) != before_hash \
			or _main._peek_save() != before_save \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("Journey observation changed state, save or world RNG")
		return false
	print("Bamboo/Escort Main: direction=", expected_direction,
		" caravan=", start_cell, " -> ", mid_cell, " -> ", end_cell,
		"; state/save/RNG unchanged")
	return true


func _choose_world_tile(tile_id: String) -> bool:
	var world := _main.current_screen()
	world.call("_set_active_tab", 0)
	await get_tree().process_frame
	var panel := world.get_node("%WorldMapPanel") as Control
	if not bool(panel.call("focus_tile", tile_id)):
		_fail("World map did not offer " + tile_id)
		return false
	var button: Button = null
	for child in panel.get_node("%Canvas").get_children():
		if child is Button and String(child.get_meta("tile_id", "")) == tile_id:
			button = child as Button
			break
	if button == null or not await _activate(button):
		return false
	if _main.current_screen_id() != SkeletonScreen.WORLD:
		_fail("first World activation did not just select " + tile_id)
		return false
	return await _activate(button)


func _activate(button: Button) -> bool:
	if button == null or not button.is_visible_in_tree() or button.disabled:
		_fail("requested UI button is unavailable")
		return false
	button.grab_focus()
	await get_tree().process_frame
	await _tap_key(KEY_ENTER)
	return true


func _tap_key(key: Key) -> void:
	var press := InputEventKey.new()
	press.keycode = key
	press.physical_keycode = key
	press.pressed = true
	Input.parse_input_event(press)
	await get_tree().process_frame
	var release := InputEventKey.new()
	release.keycode = key
	release.physical_keycode = key
	release.pressed = false
	Input.parse_input_event(release)
	await get_tree().process_frame


func _hold(frames: int) -> void:
	for _frame in frames:
		await get_tree().process_frame


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	push_error("Bamboo/Escort Main: " + reason)
	get_tree().quit(1)
