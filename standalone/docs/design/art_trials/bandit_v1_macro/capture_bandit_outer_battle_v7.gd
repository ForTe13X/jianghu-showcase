extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_west_route_v6.gd"
## Main-host pursuit of Blackwind's moving outer patrol and same-tile Battle E.

const BANDIT_TILE := "tile.qinghe.blackwind_foothill"
const ROUTES = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_route_network_v1.gd")
const BANDIT_BATTLE_SAVE_DIR := "user://bandit_outer_battle_v7_saves"


func _run() -> void:
	await get_tree().process_frame
	_main.set_save_dir(BANDIT_BATTLE_SAVE_DIR)
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BANDIT_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Bandit state invalid")
		return
	_main.set_encounter_map_override(BANDIT_TILE, candidate_scene)
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bandit_foothill":
		_fail("Main did not mount native Bandit")
		return
	var map := _native.get("_map") as Node2D
	if map.get_node_or_null("GateContactV7") == null or map.get_node_or_null("Props/ForestV4") == null:
		_fail("V7 art did not mount")
		return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	for target: Vector2 in [Vector2(1006, 720), Vector2(1006, 780), Vector2(1037, 855)]:
		if not await _walk_to(target, "south gate", 0):
			return
	var baked := ROUTES.east_route().get_baked_points()
	var index := 0
	while index < baked.size() and baked[index].x <= 1250.0:
		if index % 6 == 0 and not await _walk_to(baked[index], "outer patrol road", index):
			return
		index += 1
	if not await _walk_to(Vector2(1250, 885), "patrol approach", 0):
		return
	if not await _follow_live_patrol():
		return
	_release()
	if StateHash.of(_main._state) != before_hash or \
		(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("approach changed canonical state or world RNG")
		return
	if not _native.interaction_available("wild_engage"):
		_fail("moving Bandit patrol battle unavailable")
		return
	print("Bandit outer battle: caught moving patrol at ", _foot(), "; pressing E")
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
	if _main.current_screen_id() != SkeletonScreen.BATTLE or not SkeletonGameState.is_valid(_main._state):
		_fail("E did not enter valid canonical Battle")
		return
	print("Bandit outer battle complete: ordinary-input live patrol pursuit entered valid same-tile Battle")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release()
	push_error("Bandit outer battle failed: " + reason)
	get_tree().quit(1)
