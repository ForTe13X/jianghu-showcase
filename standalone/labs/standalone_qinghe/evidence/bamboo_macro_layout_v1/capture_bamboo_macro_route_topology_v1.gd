extends Node
## Main-host ordinary-input validation for the macro route topology proposal.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const SAVE_DIR := "user://bamboo_macro_route_topology_v1_saves"
const PLAN_PATH := "res://docs/design/QINGHE_BAMBOO_MACRO_ROUTE_TOPOLOGY_PROPOSAL_V1.json"
const FOOT_OFFSET := Vector2(12, 33)
const MOVEMENT := ["move_left", "move_right", "move_up", "move_down"]
const ACTION_POSITIONS := {
	"talk": Vector2(922, 590),
	"explore": Vector2(1134, 534),
	"forage": Vector2(874, 632),
	"engage": Vector2(1126, 574),
	"trail_clue": Vector2(988, 182),
	"wild_forage": Vector2(510, 944),
	"field_forage": Vector2(1774, 518),
	"wild_engage": Vector2(1620, 858),
	"hidden_cache": Vector2(1790, 1000),
}

var _main: SkeletonMain
var _native: SkeletonBambooMovementPreview
var _before_hash := ""
var _before_rng: Dictionary = {}
var _failed := false
var _reached_waypoints := 0
var _action_approaches: Array[String] = []


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	add_child(_main)
	_main.set_save_dir(SAVE_DIR)
	_main.set_run_seed(SkeletonGameState.BASE_SEED)
	call_deferred("_run")


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BAMBOO_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	var world := _main.current_screen() as SkeletonWorldScreen
	if world == null:
		_fail("Main did not open World")
		return
	world.encounter_enter_requested.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bamboo_pass":
		_fail("normal Main did not mount Bamboo PackedScene")
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	print("Bamboo macro route V1: normal Main host; proposed wide corridors; start foot ", _foot())

	# Verify the compact district interaction cluster before exploring outward.
	for action_id: String in ["talk", "explore"]:
		if not await _walk_and_check_action(action_id):
			return
	# The district tree and stone base split these approaches. Use the open
	# northern corridor instead of walking directly through their footprints.
	if not await _walk_to(Vector2(980, 590)):
		return
	if not await _walk_and_check_action("forage"):
		return
	if not await _walk_to(Vector2(980, 590)):
		return
	if not await _walk_and_check_action("engage"):
		return

	var plan_file := FileAccess.open(PLAN_PATH, FileAccess.READ)
	if plan_file == null:
		_fail("could not open macro route proposal JSON")
		return
	var plan: Dictionary = JSON.parse_string(plan_file.get_as_text())
	plan_file.close()
	var routes: Dictionary = plan.get("routes", {})
	var spine: Array = routes.get("primary_spine", [])
	var west: Array = routes.get("west_loop", [])
	var east: Array = routes.get("east_loop", [])
	if spine.size() < 2 or west.size() < 2 or east.size() < 2:
		_fail("macro route proposal is missing a corridor")
		return

	# Reach the hub and walk the whole spine from the clue to both exits.
	if not await _walk_to(Vector2(1056, 560)):
		return
	for index in range(5, 0, -1):
		if not await _walk_polyline(spine, index, index - 1):
			return
		if index - 1 == 2 and not _action_approaches.has("trail_clue"):
			if not _check_action_approach("trail_clue"):
				return
	for index in range(0, spine.size() - 1):
		if not await _walk_polyline(spine, index, index + 1):
			return
		if index + 1 == 2 and not _action_approaches.has("trail_clue"):
			if not _check_action_approach("trail_clue"):
				return

	# Return from the southern exit to the shared southern junction, walk the west
	# loop out to its forage approach and back along the loop to the spine.
	if not await _walk_to(Vector2(1056, 1000)):
		return
	for index in range(west.size() - 1, 0, -1):
		if not await _walk_polyline(west, index, index - 1):
			return
		if index - 1 == 7 and not _action_approaches.has("wild_forage"):
			if not _check_action_approach("wild_forage"):
				return
	for index in range(0, west.size() - 1):
		if not await _walk_polyline(west, index, index + 1):
			return

	# Walk the east loop in both directions, sampling each catalog approach.
	var reached_index := -1
	var action_id := ""
	for index in range(east.size() - 1, 0, -1):
		if not await _walk_polyline(east, index, index - 1):
			return
		reached_index = index - 1
		action_id = "field_forage" if reached_index == 4 else "wild_engage" if reached_index == 7 else "hidden_cache" if reached_index == 9 else ""
		if not action_id.is_empty() and not _action_approaches.has(action_id):
			if action_id == "wild_engage":
				if not await _walk_until_action_available(action_id):
					return
			elif not _check_action_approach(action_id):
				return
	for index in range(0, east.size() - 1):
		if not await _walk_polyline(east, index, index + 1):
			return
		reached_index = index + 1
		action_id = "field_forage" if reached_index == 4 else "wild_engage" if reached_index == 7 else "hidden_cache" if reached_index == 9 else ""
		if not action_id.is_empty() and not _action_approaches.has(action_id):
			if action_id == "wild_engage":
				if not await _walk_until_action_available(action_id):
					return
			elif not _check_action_approach(action_id):
				return

	if _action_approaches.size() != ACTION_POSITIONS.size():
		_fail("not all nine canonical action approaches were checked: " + str(_action_approaches))
		return
	if StateHash.of(_main._state) != _before_hash:
		_fail("movement tour changed canonical state")
		return
	if (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("movement tour changed world RNG")
		return
	print("Bamboo macro route V1 complete: ", _reached_waypoints, " movement waypoints; all nine action approaches available; state and world RNG unchanged; final foot ", _foot())
	await _frames(90)
	get_tree().quit()


func _walk_polyline(points: Array, start_index: int, end_index: int) -> bool:
	var start_point := Vector2(points[start_index][0], points[start_index][1])
	var end_point := Vector2(points[end_index][0], points[end_index][1])
	var length := start_point.distance_to(end_point)
	var steps := maxi(1, ceili(length / 16.0))
	for step in range(1, steps + 1):
		var target := start_point.lerp(end_point, float(step) / float(steps))
		if not await _walk_to(target):
			return false
	return true


func _walk_and_check_action(action_id: String) -> bool:
	if action_id == "engage" or action_id == "wild_engage":
		return await _walk_until_action_available(action_id)
	if not await _walk_to(ACTION_POSITIONS[action_id]):
		return false
	return _check_action_approach(action_id)


func _walk_until_action_available(action_id: String) -> bool:
	var map_root := _native.get("_map") as Node2D
	var anchor := map_root.get_node_or_null("ActionAnchors/" + action_id) as SkeletonInteractionAnchor
	if anchor == null:
		_fail("could not find moving action anchor: " + action_id)
		return false
	var stalled_frames := 0
	var previous := _foot()
	for _frame in 900:
		if _native.interaction_available(action_id):
			_release_movement()
			return _check_action_approach(action_id)
		var delta := anchor.global_position - _foot()
		var action := "move_right" if delta.x >= 0.0 else "move_left"
		if absf(delta.x) < 2.5 or absf(delta.y) > absf(delta.x):
			action = "move_down" if delta.y >= 0.0 else "move_up"
		_hold_only(action)
		await get_tree().physics_frame
		var now := _foot()
		if now.distance_to(previous) < 0.01:
			stalled_frames += 1
		else:
			stalled_frames = 0
		previous = now
		if stalled_frames > 45:
			_release_movement()
			_fail("collision blocked approach to moving action " + action_id + " at " + str(now))
			return false
	_release_movement()
	_fail("timed out approaching moving action " + action_id + " at " + str(_foot()))
	return false


func _check_action_approach(action_id: String) -> bool:
	if not _native.interaction_available(action_id):
		_fail("canonical action not available at approach: " + action_id + " foot=" + str(_foot()))
		return false
	if not _action_approaches.has(action_id):
		_action_approaches.append(action_id)
	print("Bamboo macro route V1 action approach available: ", action_id, " at ", _foot())
	return true


func _walk_to(target: Vector2) -> bool:
	var stalled_frames := 0
	var previous := _foot()
	for _frame in 600:
		var delta := target - _foot()
		if delta.length() <= 5.0:
			_release_movement()
			_reached_waypoints += 1
			return true
		var action := "move_right" if delta.x >= 0.0 else "move_left"
		if absf(delta.x) < 2.5 or absf(delta.y) > absf(delta.x):
			action = "move_down" if delta.y >= 0.0 else "move_up"
		_hold_only(action)
		await get_tree().physics_frame
		var now := _foot()
		if now.distance_to(previous) < 0.01:
			stalled_frames += 1
		else:
			stalled_frames = 0
		previous = now
		if stalled_frames > 45:
			_release_movement()
			_fail("ordinary movement blocked at " + str(now) + " before " + str(target))
			return false
	_release_movement()
	_fail("waypoint deadline reached at " + str(_foot()) + " before " + str(target))
	return false


func _foot() -> Vector2:
	return _native.player_position() + FOOT_OFFSET


func _hold_only(action: String) -> void:
	for key: String in MOVEMENT:
		if key == action:
			Input.action_press(key)
		else:
			Input.action_release(key)


func _release_movement() -> void:
	for key: String in MOVEMENT:
		Input.action_release(key)


func _frames(count: int) -> void:
	for _index in count:
		await get_tree().process_frame


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release_movement()
	push_error("Bamboo macro route V1 failed: " + reason)
	get_tree().quit(1)
