extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_south_route_v1.gd"
## Main-host ordinary-input stair route to the existing outer Temple battle anchor.

const OUTER_ACTION := "wild_engage"


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Temple state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "temple_wood":
		_fail("Main did not mount native Temple")
		return
	_install_candidate()
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var approach := [
		Vector2(1024, 745), Vector2(1024, 769), Vector2(1018, 833),
		Vector2(930, 870), Vector2(853, 893), Vector2(815, 903), Vector2(790, 911),
	]
	for index in approach.size():
		if not await _walk_to(approach[index], "outer battle approach", index):
			return
	if not await _follow_live_anchor():
		return
	_release()
	if StateHash.of(_main._state) != before_hash:
		_fail("approach changed canonical state")
		return
	if (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("approach changed world RNG")
		return
	if not _native.interaction_available(OUTER_ACTION):
		_fail("outer battle anchor unavailable at foot " + str(_foot()))
		return
	print("Temple outer action: reached foot ", _foot(), "; ordinary E input follows")
	var press := InputEventKey.new()
	press.keycode = KEY_E
	press.physical_keycode = KEY_E
	press.pressed = true
	print("Temple E diagnostic: action mapping ", press.is_action_pressed("interact"),
		" player input ", ((_native.get("_map") as Node2D).get_node("Props/PlayerActor") as SkeletonPlayerActor).call("_world_input_available"))
	Input.parse_input_event(press)
	await get_tree().process_frame
	var release := InputEventKey.new()
	release.keycode = KEY_E
	release.physical_keycode = KEY_E
	release.pressed = false
	Input.parse_input_event(release)
	for _frame in 12:
		await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.BATTLE:
		_fail("E did not enter canonical Battle; screen " + _main.current_screen_id())
		return
	if not SkeletonGameState.is_valid(_main._state):
		_fail("battle-entry state invalid")
		return
	print("Temple outer action complete: Main accepted E at wild_engage and entered Battle; state valid")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()


func _follow_live_anchor() -> bool:
	var anchor := (_native.get("_map") as Node2D).get_node("ActionAnchors/wild_engage") as SkeletonInteractionAnchor
	var stalled := 0
	var previous := _foot()
	for _frame in 540:
		if _native.interaction_available(OUTER_ACTION) and _foot().distance_to(anchor.global_position) < 24.0:
			_release()
			return true
		var player := (_native.get("_map") as Node2D).get_node("Props/PlayerActor") as CharacterBody2D
		if not bool(player.get("_window_focused")) or bool(player.get("_release_gate")):
			_release()
			get_window().grab_focus()
			await get_tree().physics_frame
			stalled = 0
			previous = _foot()
			continue
		_set_direction(anchor.global_position - _foot())
		await get_tree().physics_frame
		var current := _foot()
		stalled = stalled + 1 if current.distance_to(previous) < 0.01 else 0
		previous = current
		if stalled > 36:
			_fail("stalled while following outer anchor at " + str(current) + "; anchor " + str(anchor.global_position))
			return false
	_fail("outer anchor not reached; foot " + str(_foot()) + "; anchor " + str(anchor.global_position))
	return false
