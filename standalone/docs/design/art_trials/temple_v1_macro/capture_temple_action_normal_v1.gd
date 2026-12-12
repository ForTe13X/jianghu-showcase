extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_south_route_v1.gd"
## Main-host normal-map action coverage with real directional and E input.

@export var action_id := "explore"
@export var approach := PackedVector2Array()
@export var expected_scene_path := "res://labs/skeleton_lab/screens/encounter/maps/ruined_temple_region_v1.tscn"


func _install_candidate() -> void:
	pass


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
		_fail("Main did not mount normal native Temple")
		return
	var map := _native.get("_map") as Node2D
	var scene_path := map.scene_file_path
	if scene_path != expected_scene_path:
		_fail("normal Temple scene path is wrong: " + map.scene_file_path)
		return
	var action := SkeletonEncounterTileCatalog.action_for(TILE, action_id)
	if action.is_empty():
		_fail("missing catalog action " + action_id)
		return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	for index in approach.size():
		if not await _walk_to(approach[index], action_id + " approach", index):
			return
	_release()
	if StateHash.of(_main._state) != before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("approach changed canonical state or world RNG")
		return
	if not _native.interaction_available(action_id):
		_fail(action_id + " unavailable at foot " + str(_foot()))
		return
	print("Temple normal ", action_id, ": reached foot ", _foot(), "; ordinary E follows")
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
		_fail(action_id + " did not return to Encounter")
		return
	var receipt := String(_main.get("_encounter_receipt"))
	if String(action["kind"]) == "narrative":
		if receipt != String(action["detail"]) or StateHash.of(_main._state) != before_hash \
				or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
			_fail(action_id + " narrative receipt or state/RNG mismatch")
			return
	elif String(action["kind"]) == "scavenge":
		if not receipt.begins_with("搜得：") or StateHash.of(_main._state) == before_hash \
				or not SkeletonGameState.is_valid(_main._state):
			_fail(action_id + " did not commit valid canonical scavenge: " + receipt)
			return
	else:
		_fail("unsupported action kind " + String(action["kind"]))
		return
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	var refreshed_view := refreshed.get("_native_view") as SkeletonBambooMovementPreview
	var refreshed_map := refreshed_view.get("_map") as Node2D
	if refreshed_map.scene_file_path != scene_path:
		_fail("normal Temple composition did not persist after " + action_id)
		return
	print("Temple normal ", action_id, " complete: ", receipt,
		"; state valid; scene persisted")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()
