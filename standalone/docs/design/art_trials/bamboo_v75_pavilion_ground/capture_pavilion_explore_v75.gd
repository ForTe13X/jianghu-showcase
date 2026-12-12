extends "res://docs/design/art_trials/bamboo_v68_east_forest/capture_bamboo_all_routes_v68.gd"
## Focused Main-host pavilion approach and catalog narrative action.

@export var pavilion_receipt_path := ""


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
	if _native == null or _native.biome_profile() != "bamboo_pass" or not _install_candidate():
		_fail("normal Main did not mount candidate Bamboo")
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	print("Pavilion V75: Main-host candidate scene, initial foot ", _foot())
	var waypoints: Array[Vector2] = [
		Vector2(978, 608), Vector2(978, 570), Vector2(1010, 570),
		Vector2(1050, 570), Vector2(1112, 568), Vector2(1112, 530),
	]
	for index in waypoints.size():
		var target: Vector2 = waypoints[index]
		if not await _walk_to(target, "pavilion_approach", index):
			return
	if not _native.interaction_available("explore"):
		_fail("pavilion explore is unavailable at the ordinary-input endpoint")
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
		_fail("Main did not restore Bamboo after pavilion E")
		return
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or not _install_candidate():
		_fail("Main did not restore the candidate pavilion scene")
		return
	var receipt := _native.get_node("%Receipt") as Label
	var expected := String(SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, "explore")["detail"])
	if receipt == null or not receipt.visible or receipt.text != expected:
		_fail("pavilion E did not show the canonical narrative receipt")
		return
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("pavilion narrative changed canonical state or world RNG")
		return
	var saved: Variant = SaveManager.load_latest(candidate_save_dir, SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != _before_hash:
		_fail("pavilion narrative and persisted save disagree")
		return
	await RenderingServer.frame_post_draw
	if not pavilion_receipt_path.is_empty():
		if get_viewport().get_texture().get_image().save_png(pavilion_receipt_path) != OK:
			_fail("could not save pavilion receipt screenshot")
			return
	print("Pavilion V75: ordinary-input approach and E receipt passed; state, RNG, save unchanged; final foot ", _foot())
	await _frames(120)
	get_tree().quit()
