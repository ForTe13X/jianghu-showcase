extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_east_milestone_v6.gd"
## Main-host west wagon approach, canonical resource E, save and scene persistence.

const WEST_LANDSCAPE = preload("res://docs/design/art_trials/escort_v1_macro/escort_landscape_v4.gd")
const FORAGE_SAVE_DIR := "user://escort_west_forage_v10_saves"
@export var capture_save_dir := FORAGE_SAVE_DIR


func _run() -> void:
	await get_tree().process_frame
	_main.set_save_dir(capture_save_dir)
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Escort state invalid")
		return
	if not SkeletonGameState.has_scavenge_source(_main._state, TILE) or not SkeletonGameState.can_scavenge(_main._state, TILE):
		_fail("Escort forage source is not ready")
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
	if not _wagon_present():
		_fail("candidate wagon or collision not mounted")
		return
	var before_approach := StateHash.of(_main._state)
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
		if not await _walk_to(targets[index], "west wagon", index):
			return
	if not await _walk_to(Vector2(480, 850), "wagon forage anchor", 0):
		return
	_release()
	if StateHash.of(_main._state) != before_approach or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("approach changed canonical state or world RNG")
		return
	if not _native.interaction_available("wild_forage"):
		_fail("west wagon forage unavailable at " + str(_foot()))
		return
	print("Escort west forage: reached ", _foot(), " by ", targets.size(), " Bezier samples; pressing E")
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
	encounter = _main.current_screen() as SkeletonEncounterTileScreen
	if encounter == null:
		_fail("Main did not return to Escort after forage")
		return
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or not _wagon_present():
		_fail("candidate wagon or collision disappeared after forage")
		return
	var receipt := _native.get_node("%Receipt") as Label
	if receipt == null or not receipt.visible or not receipt.text.begins_with("搜得："):
		_fail("forage E did not show a resource receipt")
		return
	if not SkeletonGameState.is_valid(_main._state) or StateHash.of(_main._state) == before_approach:
		_fail("forage E did not commit a valid canonical state change")
		return
	if SkeletonGameState.can_scavenge(_main._state, TILE):
		_fail("forage cooldown did not advance")
		return
	var saved: Variant = SaveManager.load_latest(capture_save_dir, SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
		_fail("saved forage state differs from live state")
		return
	print("Escort west forage complete: resource receipt, valid canonical change, cooldown and matching saved state; wagon persisted")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()


func _wagon_present() -> bool:
	var map := _native.get("_map") as Node2D
	var prop := map.get_node_or_null("Props/WestOverturnedWagon") as SkeletonWorldProp
	return prop != null and prop.texture != null and prop.get_node("Body").get_child_count() > 0
