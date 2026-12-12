extends Node
## Opt-in art evidence on actual Main travel. Only isolated Escort satiety is staged.

const MAIN: PackedScene = preload("res://labs/skeleton_lab/main.tscn")
const PAINT: PackedScene = preload("res://docs/design/art_trials/journey_escort_grave_v1/journey_paint_overlay_v1.tscn")
const PAINT_SCRIPT: Script = preload("res://docs/design/art_trials/journey_escort_grave_v1/journey_paint_overlay_v1.gd")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const ESCORT_TILE := "tile.qinghe.abandoned_escort"
const GRAVE_TILE := "tile.qinghe.mass_grave"
const SHOT_ROOT := "res://docs/design/art_trials/journey_escort_grave_v1/"

@export var evidence_save_dir := "user://journey_escort_grave_v1_evidence"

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
		_fail("New Game did not open Town")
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
	if not _saved_at(BAMBOO_TILE):
		_fail("Town-to-Bamboo arrival/save mismatch")
		return
	print("Escort/Grave Main: Town west gate reached saved Bamboo")
	await _hold(18)
	if not await _choose_world_tile(ESCORT_TILE):
		return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Bamboo-to-Escort did not open Journey")
		return
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	if not _saved_at(ESCORT_TILE):
		_fail("Escort arrival/save mismatch")
		return
	print("Escort/Grave Main: arrived at Escort day=", _main._state.get("current_day"),
		" satiety=", _main._state.get("satiety"))
	# The ordinary approach reaches Escort with insufficient round-trip supply.
	# This isolated evidence save changes only satiety, then persists it.
	_main._state["satiety"] = 100
	if not SkeletonGameState.is_valid(_main._state):
		_fail("Escort supply fixture invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	if not _saved_at(ESCORT_TILE):
		_fail("Escort supply fixture did not persist")
		return
	print("Escort/Grave Main: isolated Escort satiety staged to 100")
	await _hold(24)
	if not await _choose_world_tile(GRAVE_TILE):
		return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Escort-to-Grave did not open Journey")
		return
	if not await _observe_painted_journey(_main.current_screen() as SkeletonJourneyScreen, 1):
		return
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	if not _saved_at(GRAVE_TILE):
		_fail("Grave travel did not save arrival")
		return
	print("Escort/Grave Main: Grave arrival screen=", _main.current_screen_id(),
		" day=", _main._state.get("current_day"),
		" satiety=", _main._state.get("satiety"),
		" battles=", _main._state.get("battles_fought"))
	if not await _return_to_world(GRAVE_TILE, "grave"):
		return
	await _hold(24)
	if not await _choose_world_tile(ESCORT_TILE):
		return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("Grave-to-Escort did not open Journey")
		return
	if not await _observe_painted_journey(_main.current_screen() as SkeletonJourneyScreen, -1):
		return
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	if not _saved_at(ESCORT_TILE):
		_fail("reverse Escort travel did not save arrival")
		return
	if not await _return_to_world(ESCORT_TILE, "return"):
		return
	print("Escort/Grave Main complete: saved Escort return, day=",
		_main._state.get("current_day"), " satiety=", _main._state.get("satiety"),
		" battles=", _main._state.get("battles_fought"))
	await _shot("return_world")
	await _hold(36)
	get_tree().quit()


func _return_to_world(tile_id: String, label: String) -> bool:
	if _main.current_screen_id() == SkeletonScreen.BATTLE:
		await _hold(24)
		await _shot(label + "_battle")
		if not await _activate(_main.current_screen().get_node("%Back") as Button):
			return false
	if _main.current_screen_id() == SkeletonScreen.TOWN:
		await _hold(24)
		await _shot(label + "_town")
		var site_town := _main.current_screen() as SkeletonQingheTownScreen
		if not await _activate(site_town.get("_menu") as Button):
			return false
		if _main.current_screen_id() != SkeletonScreen.MENU \
				or not await _activate(_main.current_screen().get_node("%World") as Button):
			_fail(label + " town menu did not open World map")
			return false
	if _main.current_screen_id() != SkeletonScreen.WORLD or not _saved_at(tile_id):
		_fail(label + " arrival did not reach saved World map")
		return false
	if SkeletonGameState.player_hp(_main._state) == 0:
		var rally := _main.current_screen().get_node("%Rally") as Button
		if not await _activate(rally):
			_fail("post-battle Rally unavailable")
			return false
		if not _saved_at(tile_id) or not SkeletonGameState.can_act(_main._state):
			_fail("canonical Rally did not restore a saved actionable state")
			return false
		print("Escort/Grave Main: canonical Rally after ", label, " battle; hp=",
			SkeletonGameState.player_hp(_main._state), "/",
			SkeletonGameState.player_hp_max(_main._state))
	return true


func _observe_painted_journey(journey: SkeletonJourneyScreen, expected_direction: int) -> bool:
	var context := journey.journey_context()
	if bool(context.get("target_redacted", true)) \
			or int(PAINT_SCRIPT.art_direction(context)) != expected_direction:
		_fail("Main route was not disclosed for expected art direction")
		return false
	var paint := PAINT.instantiate() as Control
	journey.add_child(paint)
	if not paint.visible:
		_fail("disclosed Main Journey did not mount opt-in art")
		return false
	var before_hash := StateHash.of(_main._state)
	var before_save := _main._peek_save() as Dictionary
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	await _hold(20)
	var label := "forward" if expected_direction == 1 else "reverse"
	await _shot(label + "_start")
	journey.get_viewport().gui_release_focus()
	var start_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 15:
		await _tap_key(KEY_RIGHT)
	await _hold(12)
	await _shot(label + "_mid")
	var mid_cell := journey.get("_caravan_cell") as Vector2i
	for _step in 17:
		await _tap_key(KEY_RIGHT)
	await _hold(12)
	await _shot(label + "_end")
	var end_cell := journey.get("_caravan_cell") as Vector2i
	if not (start_cell.x < mid_cell.x and mid_cell.x < end_cell.x) \
			or not (start_cell.y >= 5 and start_cell.y <= 7) \
			or not (mid_cell.y >= 5 and mid_cell.y <= 7) \
			or not (end_cell.y >= 5 and end_cell.y <= 7):
		_fail("caravan did not traverse painted road rows")
		return false
	if StateHash.of(_main._state) != before_hash \
			or _main._peek_save() != before_save \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("Journey observation changed canonical state, save or world RNG")
		return false
	print("Escort/Grave Main: ", label, " caravan=", start_cell, " -> ",
		mid_cell, " -> ", end_cell, "; state/save/RNG unchanged")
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
		_fail("first World activation did not only select " + tile_id)
		return false
	return await _activate(button)


func _saved_at(tile_id: String) -> bool:
	return String(_main._state.get("player_tile", "")) == tile_id \
		and SkeletonGameState.is_valid(_main._state) \
		and _main._peek_save() == _main._state


func _shot(name: String) -> void:
	await RenderingServer.frame_post_draw
	var path := ProjectSettings.globalize_path(SHOT_ROOT + "main_" + name + "_v1.png")
	var result := get_viewport().get_texture().get_image().save_png(path)
	if result != OK:
		_fail("native screenshot failed: " + path)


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
	push_error("Escort/Grave Main: " + reason)
	get_tree().quit(1)
