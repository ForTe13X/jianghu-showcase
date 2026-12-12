extends "res://docs/design/art_trials/bamboo_v80_farm_access/capture_all_routes_v80.gd"
## Main-host east-loop approach and canonical hidden-cache scavenge on V80.

@export var cache_receipt_path := ""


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
		_fail("Main did not mount V80 Bamboo")
		return
	var before_route := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var routes := _load_routes()
	if routes.is_empty():
		_fail("V80 east route missing")
		return
	var hub := _make_curve(routes["district_hub"])
	if not await _walk_curve(hub, false, "cache_hub_north"):
		return
	if not await _walk_curve(hub, true, "cache_hub_east"):
		return
	if not await _walk_curve(_make_curve(routes["east_exploration_branch"]), true, "cache_east_route"):
		return
	for index in 2:
		var target := Vector2(1750, 970) if index == 0 else Vector2(1790, 1000)
		if not await _walk_to(target, "cache_rock_approach", index):
			return
	_release()
	if StateHash.of(_main._state) != before_route or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("ordinary cache approach changed canonical state or RNG")
		return
	if not _native.interaction_available("hidden_cache"):
		_fail("hidden cache unavailable at foot " + str(_foot()))
		return
	if not SkeletonGameState.has_scavenge_source(_main._state, BAMBOO_TILE) or not SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE):
		_fail("Bamboo resource source is not ready")
		return
	print("V80 east cache reached by ordinary input at foot ", _foot())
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
	await get_tree().process_frame
	encounter = _main.current_screen() as SkeletonEncounterTileScreen
	if encounter == null:
		_fail("Main did not return to Bamboo after cache E")
		return
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or not _install_candidate():
		_fail("V80 did not remount after cache E")
		return
	var receipt := _native.get_node("%Receipt") as Label
	if receipt == null or not receipt.visible or not receipt.text.begins_with("搜得："):
		_fail("cache E did not display a resource receipt")
		return
	if not SkeletonGameState.is_valid(_main._state) or StateHash.of(_main._state) == before_route:
		_fail("cache E did not commit a valid state change")
		return
	if SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE):
		_fail("cache E did not advance the tile cooldown")
		return
	var saved: Variant = SaveManager.load_latest(candidate_save_dir, SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
		_fail("cache save and live state disagree")
		return
	await RenderingServer.frame_post_draw
	if not cache_receipt_path.is_empty() and get_viewport().get_texture().get_image().save_png(cache_receipt_path) != OK:
		_fail("cache receipt screenshot failed")
		return
	print("V80 hidden cache E: resource receipt, valid cooldown/save commit, candidate remounted")
	await _frames(75)
	get_tree().quit()
