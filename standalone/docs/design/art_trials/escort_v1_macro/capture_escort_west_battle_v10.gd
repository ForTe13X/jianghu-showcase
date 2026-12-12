extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_west_route_v6.gd"
## Main-host ordinary-input west patrol pursuit and canonical Battle E.

const CANDIDATE_V10 := preload("res://docs/design/art_trials/escort_v1_macro/escort_region_candidate_v10.tscn")
const BATTLE_LANDSCAPE = preload("res://docs/design/art_trials/escort_v1_macro/escort_landscape_v4.gd")
@export var capture_save_dir := "user://escort_west_battle_v10_saves"


func _run() -> void:
	await get_tree().process_frame
	_main.set_save_dir(capture_save_dir)
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Escort state invalid")
		return
	_main.set_encounter_map_override(TILE, get("candidate_scene") as PackedScene)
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
	var baked: PackedVector2Array = BATTLE_LANDSCAPE.west_route().get_baked_points()
	var targets: Array[Vector2] = []
	for index in range(0, baked.size(), 7):
		targets.append(baked[index])
	targets.append(baked[-1])
	for index in targets.size():
		if not await _walk_to(targets[index], "west patrol", index):
			return
	if not await _follow_live_patrol():
		return
	_release()
	if StateHash.of(_main._state) != before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("approach changed canonical state or world RNG")
		return
	if not _native.interaction_available("wild_engage"):
		_fail("moving patrol battle unavailable")
		return
	print("Escort west battle: caught moving patrol at ", _foot(), "; pressing E")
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
	print("Escort west battle complete: ordinary-input live patrol pursuit entered valid same-tile Battle")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()
