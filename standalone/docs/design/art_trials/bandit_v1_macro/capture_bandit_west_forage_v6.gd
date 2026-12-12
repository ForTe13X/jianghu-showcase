extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_east_milestone_v6.gd"
## Candidate Main-host ordinary-input scavenge and save check on Blackwind west spur.

const BANDIT_TILE := "tile.qinghe.blackwind_foothill"
const ROUTES = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_route_network_v1.gd")
@export var capture_save_dir := "user://bandit_west_forage_v6_saves"
@export var required_extra_node_path := ""
@export var required_prop_path := ""


func _run() -> void:
	await get_tree().process_frame
	_main.set_save_dir(capture_save_dir)
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BANDIT_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Bandit state invalid")
		return
	if not SkeletonGameState.has_scavenge_source(_main._state, BANDIT_TILE) or \
		not SkeletonGameState.can_scavenge(_main._state, BANDIT_TILE):
		_fail("Bandit scavenge source is not ready")
		return
	_main.set_encounter_map_override(BANDIT_TILE, candidate_scene)
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bandit_foothill" or not _forest_present():
		_fail("candidate forest did not mount")
		return
	var before_approach := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	for target: Vector2 in [Vector2(1006, 720), Vector2(1006, 780), Vector2(1022, 849)]:
		if not await _walk_to(target, "camp gate", 0):
			return
	var baked := ROUTES.west_route().get_baked_points()
	var targets: Array[Vector2] = []
	for index in range(0, baked.size(), 6):
		targets.append(baked[index])
	targets.append(baked[-1])
	for index in targets.size():
		if not await _walk_to(targets[index], "west watch-shed spur", index):
			return
	if not await _walk_to(Vector2(370, 874), "watch-shed scavenge anchor", 0):
		return
	_release()
	if StateHash.of(_main._state) != before_approach or \
		(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("approach changed canonical state or world RNG")
		return
	if not _native.interaction_available("wild_forage"):
		_fail("watch-shed scavenge unavailable at " + str(_foot()))
		return
	print("Bandit west forage: reached ", _foot(), " by ", targets.size(), " Bezier samples; pressing E")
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
		_fail("Main did not return to Bandit after scavenge")
		return
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or not _forest_present():
		_fail("forest disappeared after scavenge refresh")
		return
	var receipt := _native.get_node("%Receipt") as Label
	if receipt == null or not receipt.visible or not receipt.text.begins_with("搜得："):
		_fail("scavenge E did not show a resource receipt")
		return
	if not SkeletonGameState.is_valid(_main._state) or StateHash.of(_main._state) == before_approach:
		_fail("scavenge E did not commit a valid canonical state change")
		return
	if SkeletonGameState.can_scavenge(_main._state, BANDIT_TILE):
		_fail("scavenge cooldown did not advance")
		return
	var saved: Variant = SaveManager.load_latest(capture_save_dir, SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
		_fail("saved scavenge state differs from live state")
		return
	print("Bandit west forage complete: receipt, valid resource/cooldown/save commit; candidate forest persisted")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()


func _forest_present() -> bool:
	var map := _native.get("_map") as Node2D
	var forest := map.get_node_or_null("Props/ForestV4")
	if forest == null or forest.get_child_count() < 35:
		return false
	if required_extra_node_path != "" and map.get_node_or_null(required_extra_node_path) == null:
		return false
	if required_prop_path != "":
		var prop := map.get_node_or_null(required_prop_path) as SkeletonWorldProp
		if prop == null or prop.texture == null or prop.get_node("Body").get_child_count() == 0:
			return false
	return true


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release()
	push_error("Bandit west forage failed: " + reason)
	get_tree().quit(1)
