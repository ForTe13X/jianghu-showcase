extends "res://labs/standalone_qinghe/town_macro_door_tour.gd"
## Normal west-gate movement -> Inn stairs -> rest E/confirmation -> Main save -> exit.
## HP 40 and coin 100 are staged and disclosed in this isolated save.

enum Tour { MENU, WAIT_TOWN, WALK_STREET, ENTER_RELEASE, WAIT_ROOM, WALK_STAIR, STAIR_UP_RELEASE, WAIT_UPSTAIRS, WALK_BED, BED_E_RELEASE, WAIT_CONFIRM, WAIT_REST, RETURN_STAIR, STAIR_DOWN_RELEASE, WAIT_DOWNSTAIRS, RETURN_DOOR, EXIT_RELEASE, WAIT_STREET, DONE, FAILED }

const SHOT_DIR := "res://docs/design/art_trials/town_macro_review_v2/"
const INN_ID := "qinghe.sihai_inn"
const STREET_ROUTE: Array[Vector2i] = [Vector2i(14, 28), Vector2i(17, 28),
	Vector2i(17, 35)]
const BED_APPROACH := Vector2i(12, 38)

var _tour := Tour.MENU
var _street_index := 0
var _path: Array[Vector2] = []
var _path_index := 0
var _hold_frames := 0
var _staged_hash := ""
var _staged_rng: Dictionary = {}


func _ready() -> void:
	super._ready()
	_main.set_save_dir("user://town_inn_v8_saves")
	print("TOWN INN V8 isolated save; HP 40 and coin 100 will be staged before movement")


func _process(delta: float) -> void:
	_elapsed += delta
	if _tour in [Tour.DONE, Tour.FAILED]:
		return
	if _elapsed > 90.0:
		_abort("tour timeout")
		return
	if _tour == Tour.MENU and _elapsed >= 0.5:
		_main.call("_on_new_game_requested")
		_tour = Tour.WAIT_TOWN
		return
	var town := _main.current_screen() as SkeletonQingheTownScreen
	if town == null:
		return
	match _tour:
		Tour.WAIT_TOWN:
			_prepare_town(town)
		Tour.WALK_STREET:
			_walk_street(town, delta)
		Tour.ENTER_RELEASE:
			_send_key(KEY_E, false)
			_hold_frames = 0
			_tour = Tour.WAIT_ROOM
		Tour.WAIT_ROOM:
			_prepare_room(town)
		Tour.WALK_STAIR:
			if _walk_path(town, delta):
				_focus_stair_up(town)
		Tour.STAIR_UP_RELEASE:
			_send_key(KEY_E, false)
			_hold_frames = 0
			_tour = Tour.WAIT_UPSTAIRS
		Tour.WAIT_UPSTAIRS:
			_prepare_upstairs(town)
		Tour.WALK_BED:
			if _walk_path(town, delta):
				_focus_bed(town)
		Tour.BED_E_RELEASE:
			_send_key(KEY_E, false)
			_hold_frames = 0
			_tour = Tour.WAIT_CONFIRM
		Tour.WAIT_CONFIRM:
			_inspect_confirm(town)
		Tour.WAIT_REST:
			_inspect_rest(town)
		Tour.RETURN_STAIR:
			if _walk_path(town, delta):
				_focus_stair_down(town)
		Tour.STAIR_DOWN_RELEASE:
			_send_key(KEY_E, false)
			_hold_frames = 0
			_tour = Tour.WAIT_DOWNSTAIRS
		Tour.WAIT_DOWNSTAIRS:
			_prepare_downstairs(town)
		Tour.RETURN_DOOR:
			if _walk_path(town, delta):
				town.call("_update_actions")
				if town._near_kind != "door_out":
					_abort("inn exit focus missing")
					return
				_send_key(KEY_E, true)
				_tour = Tour.EXIT_RELEASE
		Tour.EXIT_RELEASE:
			_send_key(KEY_E, false)
			_hold_frames = 0
			_tour = Tour.WAIT_STREET
		Tour.WAIT_STREET:
			_finish(town)


func _prepare_town(town: SkeletonQingheTownScreen) -> void:
	if town._player.distance_to(QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)) > 2.0:
		_abort("new game did not begin at west gate")
		return
	_main._state["player"]["stats"]["hp"] = 40
	_main._state[SkeletonGameState.COIN_KEY] = 100
	_main._persist()
	town.set_context(_main._town_context())
	_staged_hash = StateHash.of(_main._state)
	_staged_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	_tour = Tour.WALK_STREET
	print("TOWN INN V8 staged HP 40 and coin 100; west-gate foot=", town._player)


func _walk_street(town: SkeletonQingheTownScreen, delta: float) -> void:
	if town._site_id != QingheTownLayout.SITE_STREET:
		_abort("left exterior before inn door")
		return
	var target := QingheTownLayout.cell_center(STREET_ROUTE[_street_index])
	if not _walk_to(town, target, delta):
		return
	_street_index += 1
	if _street_index < STREET_ROUTE.size():
		return
	town.call("_update_actions")
	if town._near_kind != "door_in":
		_abort("inn door focus missing")
		return
	print("TOWN INN V8 reached inn entrance by ordinary input at ", town._player)
	_send_key(KEY_E, true)
	_tour = Tour.ENTER_RELEASE


func _prepare_room(town: SkeletonQingheTownScreen) -> void:
	if town._site_id != INN_ID or town._floor_id != QingheTownLayout.FLOOR_1:
		_hold_frames += 1
		if _hold_frames > 12:
			_abort("E did not enter inn")
		return
	var entry := QingheTownLayout.building(INN_ID)
	var door := entry.get("door_cell", Vector2i(-1, -1)) as Vector2i
	var stair := entry.get("stair_cell", Vector2i(-1, -1)) as Vector2i
	_set_cell_path(_cell_route(INN_ID, door, stair))
	if _path.is_empty():
		_abort("inn stair has no walkable ground-floor path")
		return
	_tour = Tour.WALK_STAIR


func _focus_stair_up(town: SkeletonQingheTownScreen) -> void:
	town.call("_update_actions")
	if town._near_kind != "stairs_up":
		_abort("inn ground-floor stair focus missing after ordinary walk")
		return
	_save_shot("town_inn_v8_stair_up.png")
	print("TOWN INN V8 floor-1 stair focused at ", town._player,
		"; button visible=", town._site_action.visible,
		"; in tree=", town._site_action.is_visible_in_tree(),
		"; disabled=", town._site_action.disabled,
		"; projection allowed=", town._projection_allowed())
	_send_key(KEY_E, true)
	_tour = Tour.STAIR_UP_RELEASE


func _prepare_upstairs(town: SkeletonQingheTownScreen) -> void:
	if town._floor_id != QingheTownLayout.FLOOR_2:
		_hold_frames += 1
		if _hold_frames > 12:
			_abort("E did not ascend inn stair")
		return
	if town._site_id != INN_ID:
		_abort("inn site changed on ascent")
		return
	var stair := QingheTownLayout.building(INN_ID).get("stair_cell", Vector2i(-1, -1)) as Vector2i
	_set_cell_path(_cell_route(INN_ID, stair, BED_APPROACH, QingheTownLayout.FLOOR_2))
	if _path.is_empty():
		_abort("inn upper-floor bed/rest zone has no walkable path")
		return
	_tour = Tour.WALK_BED
	print("TOWN INN V8 ascended and walking toward rest zone ", _path.back())


func _focus_bed(town: SkeletonQingheTownScreen) -> void:
	town.call("_update_actions")
	if town._near_kind != "housing_rest" or not town.housing_rest_context_allowed():
		_abort("inn bed/rest focus missing after ordinary walk")
		return
	_save_shot("town_inn_v8_bed_focus.png")
	print("TOWN INN V8 rest zone focused at ", town._player,
		"; prompt=", town._proximity_label.text)
	_send_key(KEY_E, true)
	_tour = Tour.BED_E_RELEASE


func _inspect_confirm(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if _hold_frames < 8:
		return
	if not town._detail.visible or town._detail_action != town._housing_rest \
			or StateHash.of(_main._state) != _staged_hash:
		_abort("inn E did not open read-only rest confirmation")
		return
	_save_shot("town_inn_v8_confirmation.png")
	town._housing_rest.pressed.emit()
	_hold_frames = 0
	_tour = Tour.WAIT_REST
	print("TOWN INN V8 confirmed rest through the normal detail footer action")


func _inspect_rest(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if _hold_frames < 8:
		return
	var coin := int(_main._state[SkeletonGameState.COIN_KEY])
	var hp := SkeletonGameState.player_hp(_main._state)
	var saved: Variant = SaveManager.load_latest(_main._save_dir,
		SkeletonGameState.save_state_migrations())
	if coin != 95 or hp <= 40 or StateHash.of(_main._state) == _staged_hash \
			or saved != _main._state \
			or not SkeletonGameState.is_valid(_main._state):
		_abort("Main rest/save result invalid: coin %d, HP %d" % [coin, hp])
		return
	_save_shot("town_inn_v8_rest_result.png")
	print("TOWN INN V8 Main-owned rest: coin 100 -> ", coin,
		"; HP 40 -> ", hp, "; saved matches=true")
	var stair := QingheTownLayout.building(INN_ID).get("stair_cell", Vector2i(-1, -1)) as Vector2i
	_set_cell_path(_cell_route(INN_ID, QingheTownLayout.pixel_cell(town._player),
		stair, QingheTownLayout.FLOOR_2))
	if _path.is_empty():
		_abort("inn bed return path to stair unavailable")
		return
	_tour = Tour.RETURN_STAIR


func _focus_stair_down(town: SkeletonQingheTownScreen) -> void:
	town.call("_update_actions")
	if town._near_kind != "stairs_down":
		_abort("inn upper-floor stair focus missing on return")
		return
	_send_key(KEY_E, true)
	_tour = Tour.STAIR_DOWN_RELEASE


func _prepare_downstairs(town: SkeletonQingheTownScreen) -> void:
	if town._floor_id != QingheTownLayout.FLOOR_1:
		_hold_frames += 1
		if _hold_frames > 12:
			_abort("E did not descend inn stair")
		return
	if town._site_id != INN_ID:
		_abort("inn site changed on descent")
		return
	var entry := QingheTownLayout.building(INN_ID)
	var stair := entry.get("stair_cell", Vector2i(-1, -1)) as Vector2i
	var door := entry.get("door_cell", Vector2i(-1, -1)) as Vector2i
	_set_cell_path(_cell_route(INN_ID, stair, door))
	if _path.is_empty():
		_abort("inn ground-floor return to door unavailable")
		return
	_tour = Tour.RETURN_DOOR


func _finish(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if town._site_id != QingheTownLayout.SITE_STREET:
		if _hold_frames > 12:
			_abort("E did not exit inn")
		return
	if int(_main._state[SkeletonGameState.COIN_KEY]) != 95 \
			or SkeletonGameState.player_hp(_main._state) <= 40 \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _staged_rng:
		_abort("rest result or world RNG changed on exit")
		return
	_save_shot("town_inn_v8_exited.png")
	print("TOWN INN V8 complete: ordinary west gate -> stairs -> bed E/confirm -> Main rest/save -> stairs -> exit; world RNG unchanged")
	_tour = Tour.DONE
	get_tree().quit()


func _set_cell_path(cells: Array[Vector2i]) -> void:
	_path.clear()
	for cell: Vector2i in cells:
		_path.append(QingheTownLayout.cell_center(cell))
	_path_index = 1


func _walk_path(town: SkeletonQingheTownScreen, delta: float) -> bool:
	if _path_index >= _path.size():
		return true
	if _walk_to(town, _path[_path_index], delta):
		_path_index += 1
	return _path_index >= _path.size()


func _cell_route(site_id: String, start: Vector2i, target: Vector2i,
		floor_id: String = QingheTownLayout.FLOOR_1) -> Array[Vector2i]:
	if QingheTownLayout.is_solid(target, site_id, floor_id):
		return []
	var queue: Array[Vector2i] = [start]
	var previous := {start: start}
	var cursor := 0
	while cursor < queue.size():
		var here := queue[cursor]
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
			queue.append(next)
	return []


func _send_key(code: Key, pressed: bool) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.physical_keycode = code
	event.pressed = pressed
	Input.parse_input_event(event)


func _save_shot(name: String) -> void:
	if get_viewport().get_texture().get_image().save_png(SHOT_DIR + name) != OK:
		_abort("screenshot failed: " + name)


func _abort(reason: String) -> void:
	_tour = Tour.FAILED
	_release_movement()
	push_error("TOWN INN V8 failed: " + reason)
	get_tree().quit(1)
