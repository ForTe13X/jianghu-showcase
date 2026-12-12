extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_east_milestone_v6.gd"
## Main-host ordinary-input south gate-to-region-edge return.

const SOUTH_TERRAIN = preload("res://docs/design/art_trials/escort_v1_macro/escort_terrain_v1.gd")


func _run() -> void:
	await get_tree().process_frame
	_main.set_save_dir("user://escort_south_route_v8_saves")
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
	var gate := [Vector2(1024, 745), Vector2(1024, 780)]
	for index in gate.size():
		if not await _walk_to(gate[index], "south gate", index):
			return
	var baked: PackedVector2Array = SOUTH_TERRAIN.south_curve().get_baked_points()
	var targets: Array[Vector2] = []
	for index in range(0, baked.size(), 7):
		if baked[index].y <= 1110.0:
			targets.append(baked[index])
	targets.append(Vector2(1052, 1110))
	for index in targets.size():
		if not await _walk_to(targets[index], "south spine", index):
			return
	print("Escort south route reached region edge: ", targets.size(), " Bezier samples; foot ", _foot())
	for index in range(targets.size() - 1, -1, -1):
		if not await _walk_to(targets[index], "northbound return", index):
			return
	if not await _walk_to(Vector2(1024, 705), "yard return", 0):
		return
	_release()
	if StateHash.of(_main._state) != before_hash:
		_fail("movement changed canonical state")
		return
	if (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("movement changed world RNG")
		return
	print("Escort south route complete: gate-to-edge and return by ordinary input; state/RNG unchanged")
	for _frame in 45:
		await get_tree().process_frame
	get_tree().quit()
