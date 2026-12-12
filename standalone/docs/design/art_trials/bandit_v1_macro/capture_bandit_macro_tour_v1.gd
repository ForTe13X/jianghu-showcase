extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_east_milestone_v6.gd"
## Main-host ordinary-input audit of the Bandit foothill macro route skeleton.

const BANDIT_TILE := "tile.qinghe.blackwind_foothill"
const BANDIT_ROUTES = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_route_network_v1.gd")
@export var route_node_name := "RouteNetworkV1"
@export var minimum_forest_props := 0
@export var capture_save_dir := "user://bandit_macro_tour_v1_saves"
@export var required_extra_node_path := ""


func _run() -> void:
	await get_tree().process_frame
	_main.set_save_dir(capture_save_dir)
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BANDIT_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Bandit state invalid")
		return
	_main.set_encounter_map_override(BANDIT_TILE, get("candidate_scene") as PackedScene)
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bandit_foothill":
		_fail("Main did not mount native Bandit foothill")
		return
	if not _candidate_present(_native.get("_map") as Node2D):
		_fail("candidate routes or forest not mounted")
		return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	for index in 2:
		var gate := [Vector2(1006, 720), Vector2(1006, 780)]
		if not await _walk_to(gate[index], "camp gate", index):
			return
	var south := _samples(BANDIT_ROUTES.south_route(), 6)
	for index in south.size():
		if south[index].y > 1110.0:
			break
		if not await _walk_to(south[index], "south exit", index):
			return
	if not await _walk_to(Vector2(1055, 1105), "south exit edge", 0):
		return
	print("Bandit macro: reached south edge at ", _foot())
	for index in range(south.size() - 1, -1, -1):
		if south[index].y <= 1110.0 and not await _walk_to(south[index], "south return", index):
			return
	var west := _samples(BANDIT_ROUTES.west_route(), 6)
	for index in west.size():
		if not await _walk_to(west[index], "west watch shed", index):
			return
	print("Bandit macro: reached west watch shed at ", _foot())
	for index in range(west.size() - 1, -1, -1):
		if not await _walk_to(west[index], "west return", index):
			return
	var east := _samples(BANDIT_ROUTES.east_route(), 6)
	for index in east.size():
		if not await _walk_to(east[index], "east grain road", index):
			return
	_release()
	if StateHash.of(_main._state) != before_hash or \
		(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("movement changed canonical state or world RNG")
		return
	if not _native.interaction_available("trail_clue"):
		_fail("grain-road clue unavailable at " + str(_foot()))
		return
	print("Bandit macro: reached grain-road clue at ", _foot(), "; pressing E")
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
	var expected := String(SkeletonEncounterTileCatalog.action_for(BANDIT_TILE, "trail_clue")["detail"])
	if String(_main.get("_encounter_receipt")) != expected:
		_fail("grain-road narrative receipt mismatch")
		return
	if StateHash.of(_main._state) != before_hash or \
		(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("narrative changed canonical state or world RNG")
		return
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	_native = refreshed.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or not _candidate_present(_native.get("_map") as Node2D):
		_fail("candidate route disappeared after clue refresh")
		return
	print("Bandit macro complete: south/west/east routes, exact clue, state/RNG unchanged, scene retained")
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


func _candidate_present(map: Node2D) -> bool:
	if map == null or map.get_node_or_null(route_node_name) == null:
		return false
	if required_extra_node_path != "" and map.get_node_or_null(required_extra_node_path) == null:
		return false
	if minimum_forest_props <= 0:
		return true
	var forest := map.get_node_or_null("Props/ForestV4")
	return forest != null and forest.get_child_count() >= minimum_forest_props


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release()
	push_error("Bandit macro tour failed: " + reason)
	get_tree().quit(1)
