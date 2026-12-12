extends "res://labs/standalone_qinghe/town_macro_door_tour.gd"
## Normal west-gate movement -> cloth rack E -> Main equip/save -> exit.
## One owned armor item is staged and disclosed in this isolated evidence save.

enum Tour { MENU, WAIT_TOWN, WALK_STREET, ENTER_RELEASE, WAIT_ROOM, WALK_RACK, RACK_E_RELEASE, WAIT_JOURNAL, WAIT_EQUIP, CLOSE_JOURNAL_RELEASE, WAIT_CLOSED, RETURN_DOOR, EXIT_RELEASE, WAIT_STREET, DONE, FAILED }

const SHOT_DIR := "res://docs/design/art_trials/town_macro_review_v2/"
const ARMOR_ID := "item.armor.qingzhu_jia"
const CLOTH_ID := "qinghe.yunshang_cloth"
const STREET_ROUTE: Array[Vector2i] = [Vector2i(14, 28), Vector2i(14, 19)]
const RACK_APPROACH := Vector2i(10, 11)

var _tour := Tour.MENU
var _street_index := 0
var _path: Array[Vector2] = []
var _path_index := 0
var _hold_frames := 0
var _staged_hash := ""
var _staged_rng: Dictionary = {}


func _ready() -> void:
	super._ready()
	_main.set_save_dir("user://town_cloth_v5_saves")
	print("TOWN CLOTH V5 isolated save; one owned armor item will be staged before movement")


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
		Tour.WALK_RACK:
			if _walk_path(town, delta):
				_focus_rack(town)
		Tour.RACK_E_RELEASE:
			_send_key(KEY_E, false)
			_hold_frames = 0
			_tour = Tour.WAIT_JOURNAL
		Tour.WAIT_JOURNAL:
			_inspect_journal(town)
		Tour.WAIT_EQUIP:
			_inspect_equip(town)
		Tour.CLOSE_JOURNAL_RELEASE:
			_send_key(KEY_ESCAPE, false)
			_hold_frames = 0
			_tour = Tour.WAIT_CLOSED
		Tour.WAIT_CLOSED:
			_prepare_return(town)
		Tour.RETURN_DOOR:
			if _walk_path(town, delta):
				town.call("_update_actions")
				if town._near_kind != "door_out":
					_abort("cloth exit focus missing")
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
	_main._state["inventory"]["owned"][ARMOR_ID] = 1
	_main._persist()
	town.set_context(_main._town_context())
	_staged_hash = StateHash.of(_main._state)
	_staged_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	_tour = Tour.WALK_STREET
	print("TOWN CLOTH V5 staged owned ", ARMOR_ID, "; west-gate foot=", town._player)


func _walk_street(town: SkeletonQingheTownScreen, delta: float) -> void:
	if town._site_id != QingheTownLayout.SITE_STREET:
		_abort("left exterior before cloth door")
		return
	var target := QingheTownLayout.cell_center(STREET_ROUTE[_street_index])
	if not _walk_to(town, target, delta):
		return
	_street_index += 1
	if _street_index < STREET_ROUTE.size():
		return
	town.call("_update_actions")
	if town._near_kind != "door_in":
		_abort("cloth door focus missing")
		return
	print("TOWN CLOTH V5 reached cloth entrance by ordinary input at ", town._player)
	_send_key(KEY_E, true)
	_tour = Tour.ENTER_RELEASE


func _prepare_room(town: SkeletonQingheTownScreen) -> void:
	if town._site_id != CLOTH_ID or town._floor_id != QingheTownLayout.FLOOR_1:
		_hold_frames += 1
		if _hold_frames > 12:
			_abort("E did not enter cloth shop")
		return
	var door := QingheTownLayout.building(CLOTH_ID).get("door_cell", Vector2i(-1, -1)) as Vector2i
	_set_cell_path(_cell_route(CLOTH_ID, door, RACK_APPROACH))
	if _path.is_empty():
		_abort("cloth rack has no walkable path")
		return
	_tour = Tour.WALK_RACK


func _focus_rack(town: SkeletonQingheTownScreen) -> void:
	town.call("_update_actions")
	if not town._cloth_rack_near() or town._near_kind != "talk":
		_abort("cloth rack focus missing after ordinary walk")
		return
	_save_shot("town_cloth_v5_rack_focus.png")
	print("TOWN CLOTH V5 rack focused at ", town._player, "; prompt=", town._proximity_label.text)
	_send_key(KEY_E, true)
	_tour = Tour.RACK_E_RELEASE


func _inspect_journal(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if _hold_frames < 8:
		return
	if not town._journal.visible or StateHash.of(_main._state) != _staged_hash:
		_abort("rack E did not open read-only journal")
		return
	_save_shot("town_cloth_v5_journal.png")
	var choice: Button = null
	for node in town._journal.find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and button.text.begins_with("配上") \
				and button.is_visible_in_tree() and not button.disabled:
			choice = button
			break
	if choice == null:
		_abort("owned armor has no available equip action")
		return
	choice.pressed.emit()
	_hold_frames = 0
	_tour = Tour.WAIT_EQUIP
	print("TOWN CLOTH V5 selected normal journal equip button")


func _inspect_equip(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if _hold_frames < 8:
		return
	var equipped := String(_main._state["inventory"]["equipped"]["armor"])
	var saved: Variant = SaveManager.load_latest(_main._save_dir,
		SkeletonGameState.save_state_migrations())
	if equipped != ARMOR_ID or StateHash.of(_main._state) == _staged_hash \
			or saved != _main._state or not SkeletonGameState.is_valid(_main._state):
		_abort("Main equip/save result invalid: " + equipped)
		return
	_save_shot("town_cloth_v5_equipped.png")
	print("TOWN CLOTH V5 Main-owned equipped=", equipped, "; saved matches=true")
	_send_key(KEY_ESCAPE, true)
	_tour = Tour.CLOSE_JOURNAL_RELEASE


func _prepare_return(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if town._journal.visible:
		if _hold_frames > 12:
			_abort("Escape did not close cloth journal")
		return
	var door := QingheTownLayout.building(CLOTH_ID).get("door_cell", Vector2i(-1, -1)) as Vector2i
	_set_cell_path(_cell_route(CLOTH_ID, QingheTownLayout.pixel_cell(town._player), door))
	if _path.is_empty():
		_abort("cloth rack return path unavailable")
		return
	_tour = Tour.RETURN_DOOR


func _finish(town: SkeletonQingheTownScreen) -> void:
	_hold_frames += 1
	if town._site_id != QingheTownLayout.SITE_STREET:
		if _hold_frames > 12:
			_abort("E did not exit cloth shop")
		return
	if String(_main._state["inventory"]["equipped"]["armor"]) != ARMOR_ID \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _staged_rng:
		_abort("equipped armor or world RNG changed on exit")
		return
	_save_shot("town_cloth_v5_exited.png")
	print("TOWN CLOTH V5 complete: ordinary west gate -> rack E -> Main equip/save -> exit; world RNG unchanged")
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
			if previous.has(next) or QingheTownLayout.is_solid(next, site_id, QingheTownLayout.FLOOR_1):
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
	push_error("TOWN CLOTH V5 failed: " + reason)
	get_tree().quit(1)
