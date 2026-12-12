extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_east_milestone_v6.gd"
## Main-host ordinary-input audit of burial-wetland south, west and drainage routes.

const BURIAL_TILE := "tile.qinghe.mass_grave"
const ROUTES = preload("res://docs/design/art_trials/burial_v1_macro/burial_route_network_v1.gd")
const BURIAL_SAVE_DIR := "user://burial_macro_tour_v1_saves"


func _run() -> void:
	await get_tree().process_frame
	_main.set_save_dir(BURIAL_SAVE_DIR)
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BURIAL_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged burial state invalid")
		return
	_main.set_encounter_map_override(BURIAL_TILE, candidate_scene)
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "burial_wetland":
		_fail("Main did not mount native burial wetland")
		return
	if (_native.get("_map") as Node2D).get_node_or_null("RouteNetworkV1") == null:
		_fail("burial route network not mounted")
		return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	for target: Vector2 in [Vector2(1004, 720), Vector2(1004, 780), Vector2(1020, 850)]:
		if not await _walk_to(target, "grave south gate", 0):
			return
	var south := _samples(ROUTES.south_route(), 7)
	for index in south.size():
		if south[index].y > 1100.0:
			break
		if not await _walk_to(south[index], "burial south exit", index):
			return
	if not await _walk_to(Vector2(1045, 1105), "south exit edge", 0):
		return
	print("Burial macro: reached south edge at ", _foot())
	for index in range(south.size() - 1, -1, -1):
		if south[index].y <= 1100.0 and not await _walk_to(south[index], "south return", index):
			return
	var west := _samples(ROUTES.west_route(), 7)
	for index in west.size():
		if not await _walk_to(west[index], "west mud search", index):
			return
	if not _native.interaction_available("wild_forage"):
		_fail("west mud search unavailable at " + str(_foot()))
		return
	print("Burial macro: reached mud search at ", _foot())
	var drainage := _samples(ROUTES.drainage_route(), 7)
	for index in drainage.size():
		if not await _walk_to(drainage[index], "upstream drainage", index):
			return
	_release()
	if StateHash.of(_main._state) != before_hash or \
		(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("movement changed canonical state or world RNG")
		return
	if not _native.interaction_available("trail_clue"):
		_fail("drainage clue unavailable at " + str(_foot()))
		return
	print("Burial macro: reached drainage clue at ", _foot(), "; pressing E")
	var press := InputEventKey.new()
	press.keycode = KEY_E
	press.physical_keycode = KEY_E
	press.pressed = true
	Input.parse_input_event(press)
	await get_tree().process_frame
	var release := InputEventKey.new()
	release.keycode = KEY_E
	release.physical_keycode = KEY_E
	release.pressed = false
	Input.parse_input_event(release)
	for _frame in 12:
		await get_tree().process_frame
	var expected := String(SkeletonEncounterTileCatalog.action_for(BURIAL_TILE, "trail_clue")["detail"])
	if String(_main.get("_encounter_receipt")) != expected:
		_fail("drainage clue receipt mismatch")
		return
	if StateHash.of(_main._state) != before_hash or \
		(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("narrative changed canonical state or world RNG")
		return
	encounter = _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or (_native.get("_map") as Node2D).get_node_or_null("RouteNetworkV1") == null:
		_fail("candidate disappeared after clue refresh")
		return
	print("Burial macro complete: south/west/drainage routes, exact clue, state/RNG unchanged, scene retained")
	for _frame in 75:
		await get_tree().process_frame
	get_tree().quit()


func _samples(curve: Curve2D, step: int) -> Array[Vector2]:
	var baked := curve.get_baked_points()
	var result: Array[Vector2] = []
	for index in range(0, baked.size(), step):
		result.append(baked[index])
	result.append(baked[-1])
	return result


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release()
	push_error("Burial macro tour failed: " + reason)
	get_tree().quit(1)
