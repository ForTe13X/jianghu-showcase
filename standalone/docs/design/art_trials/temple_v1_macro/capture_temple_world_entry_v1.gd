extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_action_normal_v1.gd"
## New Game -> Town west gate -> Bamboo Journey -> World -> Temple Journey -> native Temple.
## Buttons are focused by the evidence driver, then activated through keyboard input.

const BAMBOO_TILE := "tile.qinghe.bamboo_road"
@export var temple_midpoint_candidate: Texture2D


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main.set_save_dir(candidate_save_dir)
	_main.set_run_seed(4)
	add_child(_main)
	call_deferred("_run")


func _run() -> void:
	await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.MENU:
		_fail("new instance did not start at Menu")
		return
	await _hold(30)
	if not await _activate(_main.current_screen().get_node("%NewGame") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.TOWN:
		_fail("New Game did not open Town")
		return
	print("Temple world entry: New Game opened Town")
	await _hold(36)
	for _step in 4:
		await _tap_key(KEY_A)
	if _main.current_screen_id() != SkeletonScreen.TOWN:
		_fail("left-key approach left Town unexpectedly")
		return
	var town := _main.current_screen() as SkeletonQingheTownScreen
	print("Temple world entry: Town foot ", town.get("_player"), " near ", town.get("_near_kind"))
	await _tap_key(KEY_E)
	if _main.current_screen_id() == SkeletonScreen.TOWN and bool(town.get("_detail").visible):
		if not await _activate(town.get("_site_action") as Button):
			return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("ordinary E at Town west gate did not open Journey")
		return
	print("Temple world entry: Town gate opened Bamboo Journey")
	await _hold(36)
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD or String(_main._state.get("player_tile", "")) != BAMBOO_TILE:
		_fail("Bamboo Journey did not arrive at Bamboo World tile")
		return
	if _main._peek_save() != _main._state:
		_fail("Bamboo arrival did not persist exact state")
		return
	print("Temple world entry: arrived at saved Bamboo tile")
	await _hold(42)
	var panel := _main.current_screen().get_node("%WorldMapPanel") as Control
	if not bool(panel.call("focus_tile", TILE)):
		_fail("Temple neighbor unavailable on World map")
		return
	var temple_button: Button = null
	for child in panel.get_node("%Canvas").get_children():
		if child is Button and String(child.get_meta("tile_id", "")) == TILE:
			temple_button = child as Button
			break
	if temple_button == null:
		_fail("Temple World map button missing")
		return
	if not await _activate(temple_button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD:
		_fail("first Temple map activation should only select route")
		return
	if not await _activate(temple_button):
		return
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("second Temple map activation did not open Journey")
		return
	print("Temple world entry: World map opened Temple Journey")
	if temple_midpoint_candidate != null:
		var temple_journey := _main.current_screen() as SkeletonJourneyScreen
		temple_journey.temple_midpoint_candidate = temple_midpoint_candidate
		temple_journey.queue_redraw()
	await _hold(36)
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return
	if _main.current_screen_id() != SkeletonScreen.WORLD or String(_main._state.get("player_tile", "")) != TILE:
		_fail("Temple Journey did not arrive at Temple World tile")
		return
	if not SkeletonGameState.is_valid(_main._state) or _main._peek_save() != _main._state:
		_fail("Temple arrival did not persist valid exact state")
		return
	print("Temple world entry: arrived at saved Temple tile")
	await _hold(42)
	var world := _main.current_screen()
	world.call("_set_active_tab", 3)
	await get_tree().process_frame
	var entry := world.get_node("%EncounterEntry") as Button
	if not entry.is_visible_in_tree() or entry.disabled:
		_fail("Temple local entry button unavailable")
		return
	if not await _activate(entry):
		return
	if _main.current_screen_id() != SkeletonScreen.ENCOUNTER:
		_fail("World entry button did not mount Encounter")
		return
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "temple_wood":
		_fail("entered Encounter did not mount Temple profile")
		return
	var map := _native.get("_map") as Node2D
	if map.scene_file_path != expected_scene_path:
		_fail("entered Encounter did not mount production Temple scene")
		return
	print("Temple world entry: real travel, saved Temple tile, normal scene")
	await _hold(36)
	var action := SkeletonEncounterTileCatalog.action_for(TILE, "explore")
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	if not await _walk_to(Vector2(1016, 610), "world-entry explore approach", 0):
		return
	if not await _walk_to(Vector2(1016, 552), "world-entry explore approach", 1):
		return
	_release()
	if not _native.interaction_available("explore"):
		_fail("explore unavailable after world-entry walk at " + str(_foot()))
		return
	if StateHash.of(_main._state) != before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("Temple local walk changed canonical state or world RNG")
		return
	await _tap_key(KEY_E)
	await _hold(12)
	if _main.current_screen_id() != SkeletonScreen.ENCOUNTER or String(_main.get("_encounter_receipt")) != String(action["detail"]):
		_fail("world-entry explore did not show exact catalog receipt")
		return
	if StateHash.of(_main._state) != before_hash or (_main._peek_save() != _main._state) \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("world-entry explore changed narrative state, save or world RNG")
		return
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	var refreshed_view := refreshed.get("_native_view") as SkeletonBambooMovementPreview
	if (refreshed_view.get("_map") as Node2D).scene_file_path != expected_scene_path:
		_fail("production Temple scene was lost after world-entry explore")
		return
	print("Temple world entry complete: New Game to Temple explore E, exact receipt, saved state and normal scene")
	await _hold(90)
	get_tree().quit()


func _activate(button: Button) -> bool:
	if button == null or not button.is_visible_in_tree() or button.disabled:
		_fail("requested UI button is unavailable")
		return false
	button.grab_focus()
	await get_tree().process_frame
	print("Temple world entry: focus ", button.text, " = ", button.has_focus(),
		" accept events ", InputMap.action_get_events("ui_accept").size())
	await _tap_key(KEY_ENTER)
	print("Temple world entry: after activation screen ", _main.current_screen_id())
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
