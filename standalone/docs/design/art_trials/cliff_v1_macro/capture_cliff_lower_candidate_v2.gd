extends "res://docs/design/art_trials/cliff_v1_macro/capture_cliff_upper_audit_v1.gd"
## Main-host ordinary-input audit of the candidate lower shelf branches.

const LOWER_SAVE_DIR := "user://cliff_lower_candidate_v2_saves"
@export var bridge_route := false
@export var audit_bridge_gates := false
@export var trigger_guard_battle := false
@export var press_crevice_forage := false
@export var audit_west_rim := false
@export var required_west_wall_art := false


func _run() -> void:
	await get_tree().process_frame
	_main.set_save_dir(LOWER_SAVE_DIR)
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = CLIFF_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Cliff state invalid")
		return
	_main.set_encounter_map_override(CLIFF_TILE, candidate_scene)
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "cliff_approach":
		_fail("Main did not mount candidate Cliff")
		return
	if (_native.get("_map") as Node2D).get_node_or_null("CliffMacroTopologyV2") == null:
		_fail("Cliff macro topology not mounted")
		return
	if required_west_wall_art:
		var wall := (_native.get("_map") as Node2D).get_node_or_null(
			"CliffWestWallPixelLabV19/WestWall") as Sprite2D
		if wall == null or wall.texture == null:
			_fail("V19 west canyon wall texture not loaded")
			return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var west := [Vector2(1102, 687), Vector2(1070, 820),
		Vector2(770, 842), Vector2(470, 870)]
	if bridge_route:
		west = [Vector2(1102, 687), Vector2(1070, 820),
			Vector2(985, 925), Vector2(900, 919), Vector2(825, 914),
			Vector2(770, 900), Vector2(470, 870)]
	for index in west.size():
		if not await _walk_to(west[index], "Cliff west lower shelf", index):
			return
		if audit_bridge_gates and index == 2:
			if not await _probe_bridge_void("move_up", west[index], 65.0, "upper"):
				return
		if audit_bridge_gates and index == 3:
			if not await _probe_bridge_void("move_down", west[index], 60.0, "lower"):
				return
	var guard := (_native.get("_map") as Node2D).get_node("ActionAnchors/wild_engage") as SkeletonInteractionAnchor
	for attempt in 4:
		if _native.interaction_available("wild_engage"):
			break
		var guard_target := guard.global_position
		if bridge_route:
			guard_target.y = minf(guard_target.y, 925.0)
		if not await _walk_to(guard_target, "moving west stair guard", attempt):
			return
	if not _native.interaction_available("wild_engage"):
		_fail("moving west stair guard unavailable at " + str(_foot()) +
			" anchor " + str(guard.global_position))
		return
	print("Cliff lower west guard reached at ", _foot())
	if audit_west_rim:
		var before_rim := _foot()
		Input.action_press("move_up")
		for _frame in 90:
			await get_tree().physics_frame
		_release()
		var rim_displacement := before_rim.y - _foot().y
		if rim_displacement > 100.0:
			_fail("west shelf rim still traversable: upward displacement " + str(rim_displacement))
			return
		print("Cliff west shelf rim stopped upward movement after ", rim_displacement, " px")
		if not await _walk_to(before_rim, "return from west rim probe", 0):
			return
		for attempt in 4:
			if _native.interaction_available("wild_engage"):
				break
			if not await _walk_to(guard.global_position, "reacquire west guard", attempt):
				return
		if not _native.interaction_available("wild_engage"):
			_fail("west guard unavailable after rim probe")
			return
	if trigger_guard_battle:
		_release()
		if StateHash.of(_main._state) != before_hash or \
				(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
			_fail("guard approach changed canonical state or world RNG")
			return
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
		if _main.current_screen_id() != SkeletonScreen.BATTLE or \
				String(_main._state.get("player_tile", "")) != CLIFF_TILE or \
				not SkeletonGameState.is_valid(_main._state):
			_fail("guard E did not enter valid same-tile Battle")
			return
		var battle := _main.current_screen() as SkeletonBattleScreen
		var expected_world_encounter := "enc.qinghe.stone_arhat"
		var expected_battle_setup := "encounter.qinghe.stone_arhat"
		if battle == null or \
				String((battle.get("_setup_dict") as Dictionary).get("id", "")) != expected_battle_setup or \
				String((battle.get("_report") as Dictionary).get("encounter_id", "")) != expected_battle_setup or \
				String(battle.get("_world_encounter_id")) != expected_world_encounter:
			_fail("guard Battle binding mismatch: setup=" +
				str((battle.get("_setup_dict") as Dictionary).get("id", "")) +
				" report=" + str((battle.get("_report") as Dictionary).get("encounter_id", "")) +
				" world=" + str(battle.get("_world_encounter_id")))
			return
		print("Cliff west guard E entered valid same-tile declared Battle after bridge crossing")
		for _frame in 90:
			await get_tree().process_frame
		get_tree().quit()
		return
	for index in range(west.size() - 2, 0, -1):
		if not await _walk_to(west[index], "Cliff west return", index):
			return
	var crevice := [Vector2(1200, 852), Vector2(1280, 920)]
	for index in crevice.size():
		if not await _walk_to(crevice[index], "Cliff crevice shelf", index):
			return
	if not _native.interaction_available("wild_forage"):
		_fail("sheltered crevice unavailable at " + str(_foot()))
		return
	print("Cliff sheltered crevice reached at ", _foot())
	if press_crevice_forage:
		await _press_and_verify_crevice_forage(before_hash, before_rng)
		return
	var south_targets := [Vector2(1200, 852), Vector2(1070, 820),
		Vector2(1055, 950), Vector2(1040, 1100)]
	if bridge_route:
		south_targets = [Vector2(1200, 852), Vector2(1070, 820),
			Vector2(985, 925), Vector2(1040, 1100)]
	for target in south_targets:
		if not await _walk_to(target, "Cliff south exit", 0):
			return
	_release()
	if StateHash.of(_main._state) != before_hash or \
			(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("lower movement changed canonical state or world RNG")
		return
	print("Cliff lower shelf complete at ", _foot(), "; state/RNG unchanged")
	for _frame in 60:
		await get_tree().process_frame
	get_tree().quit()


func _probe_bridge_void(action: String, return_to: Vector2,
		maximum: float, label: String) -> bool:
	var before := _foot()
	Input.action_press(action)
	for _frame in 90:
		await get_tree().physics_frame
	_release()
	var distance := absf(_foot().y - before.y)
	if distance > maximum:
		_fail("bridge " + label + " ravine traversable: " + str(distance))
		return false
	print("Cliff bridge ", label, " ravine gate stopped after ", distance, " px")
	return await _walk_to(return_to, "return from bridge " + label + " probe", 0)


func _press_and_verify_crevice_forage(before_hash: String,
		before_rng: Dictionary) -> void:
	_release()
	if StateHash.of(_main._state) != before_hash or \
			(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("crevice approach changed state or RNG before E")
		return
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
	if _main.current_screen_id() != SkeletonScreen.ENCOUNTER:
		_fail("crevice E did not return to Cliff Encounter")
		return
	var receipt := String(_main.get("_encounter_receipt"))
	if not receipt.begins_with("搜得：") or \
			StateHash.of(_main._state) == before_hash or \
			not SkeletonGameState.is_valid(_main._state) or \
			SkeletonGameState.can_scavenge(_main._state, CLIFF_TILE):
		_fail("crevice E did not commit valid resource/cooldown: " + receipt)
		return
	var saved: Variant = SaveManager.load_latest(LOWER_SAVE_DIR,
		SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
		_fail("crevice saved state differs from live state")
		return
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	_native = refreshed.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or (_native.get("_map") as Node2D).get_node_or_null("CliffBridgeArtV8") == null:
		_fail("crevice E lost V8 scene after refresh")
		return
	if required_west_wall_art:
		var wall := (_native.get("_map") as Node2D).get_node_or_null(
			"CliffWestWallPixelLabV19/WestWall") as Sprite2D
		if wall == null or wall.texture == null:
			_fail("crevice E lost loaded V19 west wall after refresh")
			return
	print("Cliff crevice wild_forage E complete: ", receipt,
		"; canonical state, cooldown, save and V8 scene verified")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()
