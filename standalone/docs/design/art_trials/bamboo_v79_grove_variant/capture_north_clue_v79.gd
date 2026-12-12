extends "res://docs/design/art_trials/bamboo_v79_grove_variant/capture_all_routes_v79.gd"
## Focused north-road visual and canonical clue audit after tree relocation.

@export var clue_receipt_path := ""


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BAMBOO_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Bamboo state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	var world := _main.current_screen() as SkeletonWorldScreen
	if world == null:
		_fail("Main did not open World")
		return
	world.encounter_enter_requested.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bamboo_pass":
		_fail("normal Main did not mount native Bamboo")
		return
	if not _install_candidate():
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var route_data := _load_routes()
	if route_data.is_empty():
		_fail("candidate route graph missing")
		return
	if not await _walk_curve(_make_curve(route_data["district_hub"]), false, "v79_north_hub"):
		return
	if not await _walk_curve(_make_curve(route_data["north_to_district"]), false, "v79_north_spine"):
		return
	if not await _walk_to(Vector2(988, 182), "v79_clue_approach", 0):
		return
	if not _native.interaction_available("trail_clue"):
		_fail("north clue unavailable at ordinary-input endpoint")
		return
	var press := InputEventKey.new()
	press.physical_keycode = KEY_E
	press.pressed = true
	Input.parse_input_event(press)
	await get_tree().process_frame
	var release := InputEventKey.new()
	release.physical_keycode = KEY_E
	release.pressed = false
	Input.parse_input_event(release)
	await get_tree().process_frame
	encounter = _main.current_screen() as SkeletonEncounterTileScreen
	if encounter == null:
		_fail("Main did not return to Bamboo after clue E")
		return
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or not _install_candidate():
		_fail("V79 did not remount after clue E")
		return
	var receipt := _native.get_node("%Receipt") as Label
	var expected := String(SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, "trail_clue")["detail"])
	if receipt == null or not receipt.visible or receipt.text != expected:
		_fail("north clue receipt does not match catalog")
		return
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("north clue changed canonical state or world RNG")
		return
	await RenderingServer.frame_post_draw
	if not clue_receipt_path.is_empty():
		if get_viewport().get_texture().get_image().save_png(clue_receipt_path) != OK:
			_fail("north clue screenshot failed")
			return
	print("V79 north clue E: catalog receipt visible; candidate remounted; canonical state and world RNG unchanged")
	await _frames(90)
	get_tree().quit()
