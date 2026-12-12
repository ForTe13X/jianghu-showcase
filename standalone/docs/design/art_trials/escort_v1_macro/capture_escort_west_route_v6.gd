extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_east_milestone_v6.gd"
## Main-host ordinary-input west branch and both west action approaches.

const WEST_LANDSCAPE = preload("res://docs/design/art_trials/escort_v1_macro/escort_landscape_v4.gd")


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Escort state invalid")
		return
	_main.set_encounter_map_override(TILE, candidate_scene)
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "escort_farmland":
		_fail("Main did not mount native Escort")
		return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var gate := [Vector2(1024, 745), Vector2(1024, 780), Vector2(1034, 830)]
	for index in gate.size():
		if not await _walk_to(gate[index], "south gate", index):
			return
	var baked: PackedVector2Array = WEST_LANDSCAPE.west_route().get_baked_points()
	var targets: Array[Vector2] = []
	for index in range(0, baked.size(), 7):
		targets.append(baked[index])
	targets.append(baked[-1])
	for index in targets.size():
		if not await _walk_to(targets[index], "west search", index):
			return
	if not await _walk_to(Vector2(480, 850), "west forage", 0):
		return
	if not _native.interaction_available("wild_forage"):
		_fail("west forage anchor unavailable")
		return
	if not await _follow_live_patrol():
		return
	for index in range(targets.size() - 1, -1, -1):
		if not await _walk_to(targets[index], "return to gate", index):
			return
	_release()
	if StateHash.of(_main._state) != before_hash:
		_fail("movement changed canonical state")
		return
	if (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("movement changed world RNG")
		return
	print("Escort west route complete: ", targets.size(), " Bezier samples out and back, both action approaches, state/RNG unchanged")
	for _frame in 45:
		await get_tree().process_frame
	get_tree().quit()


func _follow_live_patrol() -> bool:
	var anchor := (_native.get("_map") as Node2D).get_node("ActionAnchors/wild_engage") as SkeletonInteractionAnchor
	var stalled := 0
	var previous := _foot()
	for _frame in 540:
		if _native.interaction_available("wild_engage") and _foot().distance_to(anchor.global_position) < 24.0:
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
			_fail("stalled following west patrol at " + str(current) + "; anchor " + str(anchor.global_position))
			return false
	_fail("west patrol anchor not reached; foot " + str(_foot()) + "; anchor " + str(anchor.global_position))
	return false
