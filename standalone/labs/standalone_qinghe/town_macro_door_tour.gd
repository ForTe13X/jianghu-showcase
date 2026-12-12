extends Node
## Main/Town macro street audit. Starts at the real west-gate spawn and follows
## ordinary player input through all six existing building door approaches.

const MAIN_SCENE: PackedScene = preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://town_macro_door_tour_saves"
const MOVE_ACTIONS: PackedStringArray = ["ui_left", "ui_right", "ui_up", "ui_down"]
const ROUTE: Array[Dictionary] = [
	{"cell": Vector2i(14, 28)}, {"cell": Vector2i(14, 19), "door": "qinghe.yunshang_cloth"},
	{"cell": Vector2i(14, 28)}, {"cell": Vector2i(30, 28)}, {"cell": Vector2i(32, 28)},
	{"cell": Vector2i(33, 28)}, {"cell": Vector2i(33, 19), "door": "qinghe.huichun_clinic"},
	{"cell": Vector2i(33, 28)}, {"cell": Vector2i(52, 28)}, {"cell": Vector2i(52, 20)},
	{"cell": Vector2i(53, 19), "door": "qinghe.east_teahouse"},
	{"cell": Vector2i(53, 28)}, {"cell": Vector2i(41, 28)},
	{"cell": Vector2i(41, 35), "door": "qinghe.post_station"},
	{"cell": Vector2i(41, 28)}, {"cell": Vector2i(17, 28)},
	{"cell": Vector2i(17, 35), "door": "qinghe.sihai_inn"},
	{"cell": Vector2i(17, 28)}, {"cell": Vector2i(75, 28)},
	{"cell": Vector2i(75, 35), "door": "qinghe.six_doors"},
	{"cell": Vector2i(75, 28)}, {"cell": Vector2i(52, 28)},
]
enum Phase { MENU, WAIT_TOWN, WALK, DONE, FAILED }

var _main: SkeletonMain
var _phase := Phase.MENU
var _elapsed := 0.0
var _cursor := 0
var _before_hash := ""
var _before_rng: Dictionary = {}
var _previous_foot := Vector2.ZERO
var _accepted_distance := 0.0


func _ready() -> void:
	process_priority = 100
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main.set_save_dir(SAVE_DIR)
	_main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child(_main)
	print("TOWN MACRO TOUR starting normal Main flow with an isolated save")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == Phase.FAILED:
		return
	if _elapsed > 100.0:
		_fail("tour timeout")
		return
	if _phase == Phase.MENU and _elapsed >= 0.5:
		_main.call("_on_new_game_requested")
		_phase = Phase.WAIT_TOWN
	if _phase == Phase.WAIT_TOWN:
		var current := _main.current_screen()
		if current is SkeletonQingheTownScreen:
			var town := current as SkeletonQingheTownScreen
			var expected_spawn := QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
			if town._player.distance_to(expected_spawn) > 2.0:
				_fail("new game did not place the player at the authored west-gate spawn")
				return
			_before_hash = StateHash.of(_main._state)
			_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
			_previous_foot = town._player
			print("TOWN MACRO tour start at west gate ", town._player,
				"; world/state/RNG remain Main-owned")
			_phase = Phase.WALK
		return
	if _phase != Phase.WALK:
		return
	var active_town := _main.current_screen() as SkeletonQingheTownScreen
	if active_town == null or active_town._site_id != QingheTownLayout.SITE_STREET:
		_fail("exterior view changed: screen=%s site=%s player=%s cursor=%d" % [str(_main.current_screen()), str(active_town._site_id) if active_town != null else "<no town>", str(active_town._player) if active_town != null else "<no player>", _cursor])
		return
	_accepted_distance += active_town._player.distance_to(_previous_foot)
	_previous_foot = active_town._player
	var record: Dictionary = ROUTE[_cursor]
	var target: Vector2 = QingheTownLayout.cell_center(record["cell"] as Vector2i)
	if not _walk_to(active_town, target, delta):
		return
	if record.has("door"):
		active_town.call("_update_actions")
		if active_town._near_kind != "door_in":
			_fail("normal movement reached %s but did not focus its entrance; focus=%s" % [record["door"], active_town._near_kind])
			return
		print("TOWN MACRO focused ", record["door"], " at ", active_town._player,
			"; door input prompt=", active_town._site_action_text())
		var capture_name := String(record["door"]).replace("qinghe.", "")
		var image := get_viewport().get_texture().get_image()
		var capture_path := "res://labs/standalone_qinghe/evidence/town_macro_door_tour/" + capture_name + "_entrance.png"
		if image.save_png(capture_path) != OK:
			_fail("could not save the " + capture_name + " entrance screenshot")
			return
	else:
		print("TOWN MACRO route corner ", record["cell"], " at ", active_town._player)
	_cursor += 1
	if _cursor >= ROUTE.size():
		_release_movement()
		var rng_after: Dictionary = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
		if StateHash.of(_main._state) != _before_hash or rng_after != _before_rng:
			_fail("exterior traversal changed canonical state or world RNG")
			return
		if _accepted_distance < 1000.0:
			_fail("the tour did not accumulate the expected ordinary movement distance")
			return
		print("TOWN MACRO complete; all six doors focused through ordinary input; distance ",
			_accepted_distance, "; canonical state and world RNG unchanged")
		_phase = Phase.DONE
		get_tree().quit()


func _walk_to(town: SkeletonQingheTownScreen, target: Vector2, delta: float) -> bool:
	if town._player.distance_to(target) <= maxf(2.5, 100.0 * delta):
		_release_movement()
		return true
	_set_movement((target - town._player).normalized())
	return false


func _set_movement(direction: Vector2) -> void:
	_release_movement()
	if direction.x < -0.01:
		Input.action_press("ui_left", -direction.x)
	elif direction.x > 0.01:
		Input.action_press("ui_right", direction.x)
	if direction.y < -0.01:
		Input.action_press("ui_up", -direction.y)
	elif direction.y > 0.01:
		Input.action_press("ui_down", direction.y)


func _release_movement() -> void:
	for action: String in MOVE_ACTIONS:
		Input.action_release(action)


func _fail(reason: String) -> void:
	if _phase == Phase.FAILED:
		return
	_phase = Phase.FAILED
	_release_movement()
	push_error("TOWN MACRO TOUR failed: " + reason)
	get_tree().quit(1)


func _exit_tree() -> void:
	_release_movement()
