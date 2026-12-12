extends "res://labs/standalone_qinghe/town_macro_door_tour.gd"
## Main-host eight-floor tour with ordinary-input Post ledger and Six Doors docket E.

enum Survey { MENU, WAIT_TOWN, WALK, ENTER_RELEASE, WAIT_INTERIOR, WALK_INSIDE, PAUSE_INTERIOR, WALK_ACTION, ACTION_E_RELEASE, WAIT_ACTION_DETAIL, CLOSE_ACTION_RELEASE, WAIT_ACTION_CLOSED, WALK_STAIR, STAIRS_UP_RELEASE, WAIT_UPSTAIRS, WALK_UPSTAIRS, PAUSE_UPSTAIRS, RETURN_STAIR, STAIRS_DOWN_RELEASE, WAIT_DOWNSTAIRS, RETURN_DOOR, EXIT_RELEASE, WAIT_EXTERIOR, DONE, FAILED }

const SHOT_DIR := "res://docs/design/art_trials/town_macro_review_v2/"

var _survey := Survey.MENU
var _door_id := ""
var _hold_frames := 0
var _rooms_seen := 0
var _upper_seen := 0
var _civic_actions_seen := 0
var _room_target := Vector2.ZERO
var _door_spawn := Vector2.ZERO
var _room_path: Array[Vector2] = []
var _path_index := 0


func _process(delta: float) -> void:
	_elapsed += delta
	if _survey == Survey.FAILED or _survey == Survey.DONE:
		return
	if _elapsed > 120.0:
		_abort("survey timeout")
		return
	if _survey == Survey.MENU and _elapsed >= 0.5:
		_main.call("_on_new_game_requested")
		_survey = Survey.WAIT_TOWN
		return
	var town := _main.current_screen() as SkeletonQingheTownScreen
	if town == null:
		return
	if _survey == Survey.WAIT_TOWN:
		var expected_spawn := QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
		if town._player.distance_to(expected_spawn) > 2.0:
			_abort("new game did not use the west-gate spawn")
			return
		_before_hash = StateHash.of(_main._state)
		_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
		_previous_foot = town._player
		_survey = Survey.WALK
		print("Town floor survey: normal Main new game at ", town._player)
		return
	match _survey:
		Survey.WALK:
			_walk_step(town, delta)
		Survey.ENTER_RELEASE:
			_send_e(false)
			_hold_frames = 0
			_survey = Survey.WAIT_INTERIOR
		Survey.WAIT_INTERIOR:
			_prepare_interior(town)
		Survey.WALK_INSIDE:
			if _walk_interior_path(town, delta):
				_hold_frames = 0
				_survey = Survey.PAUSE_INTERIOR
		Survey.PAUSE_INTERIOR:
			_inspect_interior(town)
		Survey.WALK_ACTION:
			if _walk_interior_path(town, delta):
				_inspect_civic_focus(town)
		Survey.ACTION_E_RELEASE:
			_send_e(false)
			_hold_frames = 0
			_survey = Survey.WAIT_ACTION_DETAIL
		Survey.WAIT_ACTION_DETAIL:
			_inspect_civic_detail(town)
		Survey.CLOSE_ACTION_RELEASE:
			_send_e(false)
			_hold_frames = 0
			_survey = Survey.WAIT_ACTION_CLOSED
		Survey.WAIT_ACTION_CLOSED:
			_prepare_after_civic(town)
		Survey.WALK_STAIR:
			if _walk_interior_path(town, delta):
				town.call("_update_actions")
				if town._near_kind != "stairs_up":
					_abort("floor 1 stair focus missing: " + _door_id)
					return
				_send_e(true)
				_survey = Survey.STAIRS_UP_RELEASE
		Survey.STAIRS_UP_RELEASE:
			_send_e(false)
			_hold_frames = 0
			_survey = Survey.WAIT_UPSTAIRS
		Survey.WAIT_UPSTAIRS:
			_prepare_upstairs(town)
		Survey.WALK_UPSTAIRS:
			if _walk_interior_path(town, delta):
				_hold_frames = 0
				_survey = Survey.PAUSE_UPSTAIRS
		Survey.PAUSE_UPSTAIRS:
			_inspect_upstairs(town)
		Survey.RETURN_STAIR:
			if _walk_interior_path(town, delta):
				town.call("_update_actions")
				if town._near_kind != "stairs_down":
					_abort("floor 2 stair focus missing: " + _door_id)
					return
				_send_e(true)
				_survey = Survey.STAIRS_DOWN_RELEASE
		Survey.STAIRS_DOWN_RELEASE:
			_send_e(false)
			_hold_frames = 0
			_survey = Survey.WAIT_DOWNSTAIRS
		Survey.WAIT_DOWNSTAIRS:
			_prepare_downstairs(town)
		Survey.RETURN_DOOR:
			if _walk_interior_path(town, delta):
				town.call("_update_actions")
				if town._near_kind != "door_out":
					_abort("return did not focus exit: " + _door_id)
					return
				_send_e(true)
				_survey = Survey.EXIT_RELEASE
		Survey.EXIT_RELEASE:
			_send_e(false)
			_survey = Survey.WAIT_EXTERIOR
		Survey.WAIT_EXTERIOR:
			if town._site_id != QingheTownLayout.SITE_STREET:
				return
			if town._floor_id != QingheTownLayout.FLOOR_EXTERIOR:
				_abort("door E returned to wrong floor: " + _door_id)
				return
			print("Town floor survey exited ", _door_id, " at ", town._player)
			_previous_foot = town._player
			_cursor += 1
			_survey = Survey.WALK


func _walk_step(town: SkeletonQingheTownScreen, delta: float) -> void:
	if town._site_id != QingheTownLayout.SITE_STREET:
		_abort("exterior route changed before door: " + str(_cursor))
		return
	_accepted_distance += town._player.distance_to(_previous_foot)
	_previous_foot = town._player
	var record: Dictionary = ROUTE[_cursor]
	var target := QingheTownLayout.cell_center(record["cell"] as Vector2i)
	if not _walk_to(town, target, delta):
		return
	if not record.has("door"):
		_cursor += 1
		_finish_if_done()
		return
	town.call("_update_actions")
	if town._near_kind != "door_in":
		_abort("door focus missing at " + String(record["door"]))
		return
	_door_id = String(record["door"])
	print("Town floor survey entering ", _door_id, " at ", town._player)
	_send_e(true)
	_survey = Survey.ENTER_RELEASE


func _prepare_interior(town: SkeletonQingheTownScreen) -> void:
	if town._site_id != _door_id:
		if _hold_frames > 12:
			_abort("E did not enter " + _door_id)
		else:
			_hold_frames += 1
		return
	if town._floor_id != QingheTownLayout.FLOOR_1:
		_abort("entry did not open floor 1: " + _door_id)
		return
	_door_spawn = town._player
	_room_path = _interior_route(_door_id, _door_spawn)
	if _room_path.is_empty():
		_abort("no walkable interior survey route: " + _door_id)
		return
	_path_index = 1
	_room_target = _room_path.back()
	_hold_frames = 0
	_survey = Survey.WALK_INSIDE
	print("Town floor survey walking into ", _door_id, " toward ", _room_target)


func _inspect_interior(town: SkeletonQingheTownScreen) -> void:
	if town._site_id != _door_id or town._floor_id != QingheTownLayout.FLOOR_1:
		_abort("room changed before interior capture: " + _door_id)
		return
	_hold_frames += 1
	if _hold_frames < 8:
		return
	var projection := town._world_depth_items()
	var furnishings := 0
	for record: Dictionary in projection:
		if String(record.get("kind", "")) == "furnishing":
			furnishings += 1
	if furnishings < 2:
		_abort("furnished floor has fewer than two instances: " + _door_id)
		return
	var shot := SHOT_DIR + "v4_" + _door_id.replace("qinghe.", "") + "_floor1.png"
	if get_viewport().get_texture().get_image().save_png(shot) != OK:
		_abort("screenshot failed for " + _door_id)
		return
	_rooms_seen += 1
	print("Town floor survey captured ", _door_id, " floor 1 at ", town._player,
		"; furnishing instances=", furnishings, "; focus=", town._near_kind)
	if _door_id in ["qinghe.post_station", "qinghe.six_doors"]:
		var target := Vector2i(44, 45) if _door_id == "qinghe.post_station" else Vector2i(80, 42)
		var action_cells := _walkable_cell_route(_door_id,
			QingheTownLayout.pixel_cell(town._player), target)
		if action_cells.is_empty():
			_abort("no walkable route to civic action: " + _door_id)
			return
		_room_path = _cell_route_points(action_cells)
		_path_index = 1
		_survey = Survey.WALK_ACTION
	elif _door_id in ["qinghe.yunshang_cloth", "qinghe.sihai_inn"]:
		var entry := QingheTownLayout.building(_door_id)
		var stair := entry.get("stair_cell", Vector2i(-1, -1)) as Vector2i
		var cells := _walkable_cell_route(_door_id, QingheTownLayout.pixel_cell(town._player), stair)
		if cells.is_empty():
			_abort("no walkable route to floor 1 stair: " + _door_id)
			return
		_room_path = _cell_route_points(cells)
		_path_index = 1
		_survey = Survey.WALK_STAIR
	else:
		_room_path.reverse()
		_path_index = 1
		_survey = Survey.RETURN_DOOR


func _inspect_civic_focus(town: SkeletonQingheTownScreen) -> void:
	town.call("_update_actions")
	var focused := town._post_dispatch_ledger_near() and town._near_kind == "talk" \
		if _door_id == "qinghe.post_station" else town._docket_near() and town._near_kind == "docket"
	if not focused:
		_abort("civic prop focus missing after ordinary walk: " + _door_id)
		return
	var shot := SHOT_DIR + "v4_" + _door_id.replace("qinghe.", "") + "_focus.png"
	if get_viewport().get_texture().get_image().save_png(shot) != OK:
		_abort("civic focus screenshot failed: " + _door_id)
		return
	print("Town civic focus ", _door_id, " at ", town._player, "; kind=", town._near_kind)
	_send_e(true)
	_survey = Survey.ACTION_E_RELEASE


func _inspect_civic_detail(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if _hold_frames < 8:
		return
	var expected := "驿路簿 · 西门行程" if _door_id == "qinghe.post_station" else "六扇门案牍"
	if not town._detail.visible or not town._detail_text.text.contains(expected):
		_abort("civic E detail missing: " + _door_id)
		return
	if StateHash.of(_main._state) != _before_hash or \
			(_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_abort("read-only civic detail changed canonical state or world RNG: " + _door_id)
		return
	var shot := SHOT_DIR + "v4_" + _door_id.replace("qinghe.", "") + "_detail.png"
	if get_viewport().get_texture().get_image().save_png(shot) != OK:
		_abort("civic detail screenshot failed: " + _door_id)
		return
	_civic_actions_seen += 1
	print("Town civic E detail ", _door_id, "; state/RNG unchanged")
	_send_e(true)
	_survey = Survey.CLOSE_ACTION_RELEASE


func _prepare_after_civic(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if town._detail.visible:
		if _hold_frames > 12:
			_abort("civic E did not close detail: " + _door_id)
		return
	var entry := QingheTownLayout.building(_door_id)
	var door := entry.get("door_cell", Vector2i(-1, -1)) as Vector2i
	var cells := _walkable_cell_route(_door_id, QingheTownLayout.pixel_cell(town._player), door)
	if cells.is_empty():
		_abort("no walkable route from civic prop to exit: " + _door_id)
		return
	_room_path = _cell_route_points(cells)
	_path_index = 1
	_survey = Survey.RETURN_DOOR


func _prepare_upstairs(town: SkeletonQingheTownScreen) -> void:
	if town._floor_id != QingheTownLayout.FLOOR_2:
		_hold_frames += 1
		if _hold_frames > 12:
			_abort("E did not ascend: " + _door_id)
		return
	if town._site_id != _door_id:
		_abort("upstairs site changed: " + _door_id)
		return
	var target := Vector2i(12, 12) if _door_id == "qinghe.yunshang_cloth" else Vector2i(16, 42)
	var cells := _walkable_cell_route(_door_id, QingheTownLayout.pixel_cell(town._player),
		target, QingheTownLayout.FLOOR_2)
	if cells.is_empty():
		_abort("no walkable upstairs route: " + _door_id)
		return
	_room_path = _cell_route_points(cells)
	_path_index = 1
	_survey = Survey.WALK_UPSTAIRS
	print("Town floor survey ascended ", _door_id, " toward ", _room_path.back())


func _inspect_upstairs(town: SkeletonQingheTownScreen) -> void:
	if town._site_id != _door_id or town._floor_id != QingheTownLayout.FLOOR_2:
		_abort("room changed before upper-floor capture: " + _door_id)
		return
	_hold_frames += 1
	if _hold_frames < 8:
		return
	var furnishings := 0
	for record: Dictionary in town._world_depth_items():
		if String(record.get("kind", "")) == "furnishing":
			furnishings += 1
	if furnishings < 2:
		_abort("upper floor has fewer than two furnishing instances: " + _door_id)
		return
	var shot := SHOT_DIR + "v4_" + _door_id.replace("qinghe.", "") + "_floor2.png"
	if get_viewport().get_texture().get_image().save_png(shot) != OK:
		_abort("upper floor screenshot failed: " + _door_id)
		return
	_upper_seen += 1
	print("Town floor survey captured ", _door_id, " floor 2 at ", town._player,
		"; furnishing instances=", furnishings, "; focus=", town._near_kind)
	_room_path.reverse()
	_path_index = 1
	_survey = Survey.RETURN_STAIR


func _prepare_downstairs(town: SkeletonQingheTownScreen) -> void:
	if town._floor_id != QingheTownLayout.FLOOR_1:
		_hold_frames += 1
		if _hold_frames > 12:
			_abort("E did not descend: " + _door_id)
		return
	if town._site_id != _door_id:
		_abort("downstairs site changed: " + _door_id)
		return
	var entry := QingheTownLayout.building(_door_id)
	var door := entry.get("door_cell", Vector2i(-1, -1)) as Vector2i
	var cells := _walkable_cell_route(_door_id, QingheTownLayout.pixel_cell(town._player), door)
	if cells.is_empty():
		_abort("no walkable route from stair to exit: " + _door_id)
		return
	_room_path = _cell_route_points(cells)
	_path_index = 1
	_survey = Survey.RETURN_DOOR
	print("Town floor survey descended ", _door_id, " toward exterior exit")


func _cell_route_points(cells: Array[Vector2i]) -> Array[Vector2]:
	var points: Array[Vector2] = []
	for cell: Vector2i in cells:
		points.append(QingheTownLayout.cell_center(cell))
	return points


func _walk_interior_path(town: SkeletonQingheTownScreen, delta: float) -> bool:
	if _path_index >= _room_path.size():
		return true
	if _walk_to(town, _room_path[_path_index], delta):
		_path_index += 1
	return _path_index >= _room_path.size()


func _interior_route(site_id: String, spawn: Vector2) -> Array[Vector2]:
	var entry := QingheTownLayout.building(site_id)
	var door := entry.get("door_cell", Vector2i(-1, -1)) as Vector2i
	var inward := -1 if door.y < 27 else 1
	var offsets: Array[int] = [0, -1, 1, -2, 2, -3, 3]
	for depth: int in [3, 4, 5, 2]:
		for lateral: int in offsets:
			var target := door + Vector2i(lateral, inward * depth)
			var cells := _walkable_cell_route(site_id, door, target)
			if cells.is_empty():
				continue
			var points: Array[Vector2] = []
			for cell: Vector2i in cells:
				points.append(QingheTownLayout.cell_center(cell))
			return points
	return []


func _walkable_cell_route(site_id: String, start: Vector2i, target: Vector2i,
		floor_id: String = QingheTownLayout.FLOOR_1) -> Array[Vector2i]:
	if QingheTownLayout.is_solid(target, site_id, floor_id):
		return []
	var frontier: Array[Vector2i] = [start]
	var previous := {start: start}
	var cursor := 0
	while cursor < frontier.size():
		var here := frontier[cursor]
		cursor += 1
		if here == target:
			var result: Array[Vector2i] = []
			var cell := target
			while cell != start:
				result.push_front(cell)
				cell = previous[cell]
			result.push_front(start)
			return result
		for step: Vector2i in [Vector2i.UP, Vector2i.LEFT, Vector2i.RIGHT, Vector2i.DOWN]:
			var next := here + step
			if previous.has(next) or QingheTownLayout.is_solid(next, site_id, floor_id):
				continue
			previous[next] = here
			frontier.append(next)
	return []


func _send_e(pressed: bool) -> void:
	var event := InputEventKey.new()
	event.keycode = KEY_E
	event.physical_keycode = KEY_E
	event.pressed = pressed
	Input.parse_input_event(event)


func _finish_if_done() -> void:
	if _cursor < ROUTE.size():
		return
	_release_movement()
	if _rooms_seen != 6 or _upper_seen != 2 or _civic_actions_seen != 2 \
			or _accepted_distance < 1000.0:
		_abort("floor, civic action, or travel count incomplete: %d ground, %d upper, %d actions, %.1f" % [
			_rooms_seen, _upper_seen, _civic_actions_seen, _accepted_distance])
		return
	var rng_after := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	if StateHash.of(_main._state) != _before_hash or rng_after != _before_rng:
		_abort("door survey changed canonical state or world RNG")
		return
	print("Town civic survey complete: 8 furnished floors, 2 read-only civic E details, ordinary-input doors/stairs, %.1fpx exterior walking, state/RNG unchanged" % _accepted_distance)
	_survey = Survey.DONE
	get_tree().quit()


func _abort(reason: String) -> void:
	_survey = Survey.FAILED
	_fail("floor survey: " + reason)
