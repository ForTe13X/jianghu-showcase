extends "res://labs/standalone_qinghe/town_macro_door_tour.gd"
## Staged Main-host evidence route: west gate -> market goods E -> teahouse urn E -> exit.
## Only satiety is staged, to make tea useful. Grain is acquired by the live market action.
## Main remains the sole owner of scavenge, tea, save, world RNG and canonical state.

enum Tour {
	MENU, WAIT_TOWN, WALK_MARKET, MARKET_E_RELEASE, WAIT_SCAVENGE,
	WALK_TEAAHOUSE, ENTER_RELEASE, WAIT_ROOM, WALK_URN, URN_E_RELEASE,
	WAIT_TEA, RETURN_DOOR, EXIT_RELEASE, WAIT_STREET, DONE, FAILED,
}

const SHOT_DIR := "res://docs/design/art_trials/town_market_to_urn_v9/"
const SAVE_DIR_V9 := "user://town_market_to_urn_v9_saves"
const TEA_ID := "qinghe.east_teahouse"
const MARKET_ROUTE: Array[Vector2i] = [
	Vector2i(14, 28), Vector2i(33, 28), Vector2i(52, 31),
]
const TEAHOUSE_ROUTE: Array[Vector2i] = [
	Vector2i(52, 28), Vector2i(52, 20), Vector2i(53, 19),
]
const URN_APPROACH := Vector2i(48, 11)
const FIXTURE_SATIETY := 73

var _tour := Tour.MENU
var _street_index := 0
var _path: Array[Vector2] = []
var _path_index := 0
var _hold_frames := 0
var _fixture_hash := ""
var _scavenge_rng: Dictionary = {}


func _ready() -> void:
	super._ready()
	_main.set_save_dir(SAVE_DIR_V9)
	print("TOWN MARKET->URN V9: isolated save; satiety 73 fixture, no grain fixture")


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
		Tour.WALK_MARKET:
			_walk_street(town, delta, MARKET_ROUTE, Tour.WALK_MARKET)
		Tour.MARKET_E_RELEASE:
			_send_key(KEY_E, false)
			_hold_frames = 0
			_tour = Tour.WAIT_SCAVENGE
		Tour.WAIT_SCAVENGE:
			_inspect_scavenge(town)
		Tour.WALK_TEAAHOUSE:
			_walk_street(town, delta, TEAHOUSE_ROUTE, Tour.WALK_TEAAHOUSE)
		Tour.ENTER_RELEASE:
			_send_key(KEY_E, false)
			_hold_frames = 0
			_tour = Tour.WAIT_ROOM
		Tour.WAIT_ROOM:
			_prepare_room(town)
		Tour.WALK_URN:
			if _walk_path(town, delta):
				_focus_urn(town)
		Tour.URN_E_RELEASE:
			_send_key(KEY_E, false)
			_hold_frames = 0
			_tour = Tour.WAIT_TEA
		Tour.WAIT_TEA:
			_inspect_tea(town)
		Tour.RETURN_DOOR:
			if _walk_path(town, delta):
				town.call("_update_actions")
				if town._near_kind != "door_out":
					_abort("teahouse exit focus missing")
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
	var spawn := QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
	if town._player.distance_to(spawn) > 2.0:
		_abort("New Game did not begin at the west gate")
		return
	if _grain() != 0 or _town_grain_pool() != 50:
		_abort("fresh Town grain contract changed")
		return
	_main._state[SkeletonGameState.SATIETY_KEY] = FIXTURE_SATIETY
	_main._persist()
	town.set_context(_main._town_context())
	if not SkeletonGameState.is_valid(_main._state) or not _save_matches():
		_abort("isolated satiety fixture did not save a valid state")
		return
	_fixture_hash = StateHash.of(_main._state)
	_tour = Tour.WALK_MARKET
	print("TOWN MARKET->URN V9 west gate at ", town._player,
		"; grain=0, pool=50, satiety fixture=", FIXTURE_SATIETY)


func _walk_street(town: SkeletonQingheTownScreen, delta: float,
		route: Array[Vector2i], expected_tour: Tour) -> void:
	if town._site_id != QingheTownLayout.SITE_STREET:
		_abort("left exterior before target")
		return
	var target := QingheTownLayout.cell_center(route[_street_index])
	if not _walk_to(town, target, delta):
		return
	_street_index += 1
	if _street_index < route.size():
		return
	town.call("_update_actions")
	if expected_tour == Tour.WALK_MARKET:
		if town._near_kind != "market" or town._scavenge.disabled:
			_abort("market goods E action missing after ordinary walk")
			return
		_save_shot("market_goods_focus_v9.png")
		print("TOWN MARKET->URN V9 focused outdoor goods at ", town._player)
		_send_key(KEY_E, true)
		_tour = Tour.MARKET_E_RELEASE
	else:
		if town._near_kind != "door_in":
			_abort("teahouse door focus missing after market")
			return
		_save_shot("teahouse_door_focus_v9.png")
		print("TOWN MARKET->URN V9 reached teahouse door at ", town._player)
		_send_key(KEY_E, true)
		_tour = Tour.ENTER_RELEASE


func _inspect_scavenge(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if _hold_frames < 8:
		return
	if _grain() != 1 or _town_grain_pool() != 49 \
			or StateHash.of(_main._state) == _fixture_hash \
			or not _save_matches() or not SkeletonGameState.is_valid(_main._state):
		_abort("Main market scavenge did not deposit/save one authored grain")
		return
	_scavenge_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	_save_shot("market_grain_receipt_v9.png")
	print("TOWN MARKET->URN V9 Main market: grain 0->1, pool 50->49; receipt=",
		town._scavenge_receipt, "; save matches=true")
	_street_index = 0
	_tour = Tour.WALK_TEAAHOUSE


func _prepare_room(town: SkeletonQingheTownScreen) -> void:
	if town._site_id != TEA_ID or town._floor_id != QingheTownLayout.FLOOR_1:
		_hold_frames += 1
		if _hold_frames > 12:
			_abort("E did not enter the teahouse")
		return
	var door := QingheTownLayout.building(TEA_ID).get("door_cell", Vector2i(-1, -1)) as Vector2i
	_set_cell_path(_cell_route(TEA_ID, door, URN_APPROACH))
	if _path.is_empty():
		_abort("no furniture-clear walkable path to teahouse urn")
		return
	_tour = Tour.WALK_URN


func _focus_urn(town: SkeletonQingheTownScreen) -> void:
	town.call("_update_actions")
	if not town._tea_urn_action_ready() or town._near_kind != "talk" or _grain() != 1:
		_abort("urn focus/action missing with market-acquired grain")
		return
	_save_shot("urn_market_grain_focus_v9.png")
	print("TOWN MARKET->URN V9 focused urn at ", town._player,
		"; grain acquired from outdoor market")
	_send_key(KEY_E, true)
	_tour = Tour.URN_E_RELEASE


func _inspect_tea(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if _hold_frames < 8:
		return
	var satiety := int(_main._state[SkeletonGameState.SATIETY_KEY])
	if _grain() != 0 or satiety != 93 or _town_grain_pool() != 49 \
			or town._tea_urn_action_ready() or not _save_matches() \
			or not SkeletonGameState.is_valid(_main._state) \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _scavenge_rng:
		_abort("Main tea/save result invalid after market-sourced grain")
		return
	_save_shot("urn_tea_result_v9.png")
	print("TOWN MARKET->URN V9 Main tea: market grain 1->0; satiety 73->93;",
		" save matches=true; post-scavenge world RNG unchanged")
	var door := QingheTownLayout.building(TEA_ID).get("door_cell", Vector2i(-1, -1)) as Vector2i
	_set_cell_path(_cell_route(TEA_ID, QingheTownLayout.pixel_cell(town._player), door))
	if _path.is_empty():
		_abort("no return path from urn to door")
		return
	_tour = Tour.RETURN_DOOR


func _finish(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if town._site_id != QingheTownLayout.SITE_STREET:
		if _hold_frames > 12:
			_abort("E did not exit teahouse")
		return
	if _grain() != 0 or int(_main._state[SkeletonGameState.SATIETY_KEY]) != 93 \
			or not _save_matches() \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _scavenge_rng:
		_abort("tea result/save/RNG changed on exit")
		return
	_save_shot("teahouse_exit_v9.png")
	print("TOWN MARKET->URN V9 complete: west gate -> market E -> urn E -> exit;",
		" one genuine grain acquired and consumed; only satiety was staged")
	_tour = Tour.DONE
	_release_movement()
	get_tree().quit()


func _grain() -> int:
	return int((_main._state[SkeletonGameState.COMMODITIES_KEY] as Dictionary).get("grain", 0))


func _town_grain_pool() -> int:
	var tiles := (_main._state["world"] as Dictionary)["tiles"] as Dictionary
	var tile := tiles[SkeletonGameState.WORLD_START_TILE] as Dictionary
	return int((tile["resource_pools"] as Dictionary).get("grain", -1))


func _save_matches() -> bool:
	var saved: Variant = SaveManager.load_latest(_main._save_dir,
		SkeletonGameState.save_state_migrations())
	return saved == _main._state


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


func _cell_route(site_id: String, start: Vector2i, target: Vector2i) -> Array[Vector2i]:
	if QingheTownLayout.is_solid(target, site_id, QingheTownLayout.FLOOR_1):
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
			if previous.has(next) or QingheTownLayout.is_solid(next, site_id,
					QingheTownLayout.FLOOR_1):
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
	push_error("TOWN MARKET->URN V9 failed: " + reason)
	get_tree().quit(1)


func _exit_tree() -> void:
	_release_movement()
