extends Node
## Main/Town evidence. Only the initial street foot is staged in an isolated save.
## Every subsequent step, doorway and detail action uses normal player input.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://canonical_post_station_tour_saves"
const INPUT_ACTIONS := ["ui_left", "ui_right", "ui_up", "ui_down"]
const IN_ROUTE := [Vector2(664, 712), Vector2(712, 712), Vector2(712, 728)]
const OUT_ROUTE := [Vector2(712, 712), Vector2(664, 712), Vector2(664, 584)]
enum Phase {MENU, START, EXTERIOR, APPROACH, DOOR, INSIDE, WALK_IN, FOCUS,
	PUSH, AFTER_PUSH, DETAIL, CLOSE_DETAIL, WALK_OUT, EXIT_DOOR, EXITED, FINISH, FAILED}

var _main: SkeletonMain
var _phase := Phase.MENU
var _elapsed := 0.0
var _phase_started := 0.0
var _before_hash := ""
var _before_rng: Dictionary = {}
var _last_foot := Vector2.ZERO
var _walking := false
var _accepted_distance := 0.0
var _blocked_frames := 0
var _route_index := 0
var _detail_verified := false
var _outside_verified := false
var _door_verified := false
var _push_origin := Vector2.ZERO


func _ready() -> void:
	process_priority = 100
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = SAVE_DIR
	add_child(_main)
	print("POST TOUR menu; isolated save; normal Main/Town presentation")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == Phase.FAILED:
		return
	if _elapsed > 45.0:
		_fail("timeout in phase %s" % Phase.keys()[_phase])
		return
	if _phase == Phase.MENU and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_next(Phase.START)
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _walking:
		var distance := town._player.distance_to(_last_foot)
		_accepted_distance += distance
		if _phase == Phase.PUSH and distance < 0.01:
			_blocked_frames += 1
	_last_foot = town._player
	var age := _elapsed - _phase_started
	match _phase:
		Phase.START:
			if age < 0.6:
				return
			town._player = QingheTownLayout.cell_center(Vector2i(41, 32))
			town._sync_camera()
			town._update_actions()
			town.get_node("World").refresh()
			_last_foot = town._player
			_before_hash = StateHash.of(_main._state)
			_before_rng = _main._get_world_rng().snapshot_cursors().duplicate(true)
			print("POST TOUR initial transient street foot ", town._player,
				"; only presentation staging; no resources or canonical coordinates staged")
			_next(Phase.EXTERIOR)
		Phase.EXTERIOR:
			if age >= 2.0:
				_next(Phase.APPROACH)
		Phase.APPROACH:
			if _walk_to(town, Vector2(664, 568), delta):
				if town._near_kind != "door_in":
					_fail("Post Station exterior door did not focus")
					return
				print("POST TOUR reached exterior door by input; foot ", town._player)
				_next(Phase.DOOR)
		Phase.DOOR:
			if age >= 1.5:
				_press_e()
				_next(Phase.INSIDE)
		Phase.INSIDE:
			if age >= 1.0:
				_door_verified = town._site_id == "qinghe.post_station" \
					and town._floor_id == QingheTownLayout.FLOOR_1
				if not _door_verified:
					_fail("E did not enter the Post Station")
					return
				print("POST TOUR E entered; location ", town.location_projection())
				_route_index = 0
				_next(Phase.WALK_IN)
		Phase.WALK_IN:
			if _walk_route(town, IN_ROUTE, delta):
				if not town._post_dispatch_ledger_near() or town._near_kind != "talk" \
						or town._near_actor_id != "npc.qinghe.zhao_yicheng" \
						or town._proximity_label.text != "E · 向赵驿丞查问驿路":
					_fail("ledger/courier focus is missing")
					return
				print("POST TOUR cabinet focus after input route; foot ", town._player,
					"; prompt ", town._proximity_label.text)
				_next(Phase.FOCUS)
		Phase.FOCUS:
			if age >= 2.0:
				_push_origin = town._player
				_set_movement(Vector2.RIGHT)
				_next(Phase.PUSH)
		Phase.PUSH:
			if age >= 0.7:
				_release_movement()
				if _blocked_frames < 2 or town._player.x >= 720.0 \
						or town._player.x < _push_origin.x:
					_fail("cabinet solid-cell push probe failed")
					return
				print("POST TOUR cabinet blocked input frames ", _blocked_frames,
					"; foot ", town._player, "; solid cell begins x=720")
				_next(Phase.AFTER_PUSH)
		Phase.AFTER_PUSH:
			if age >= 1.2:
				_press_e()
				_next(Phase.DETAIL)
		Phase.DETAIL:
			if age < 0.3:
				return
			if not _detail_verified:
				var route := town._town_exit_projection(QingheTownLayout.EXIT_WEST_GATE)
				var offer: Dictionary = route.get("offer", {})
				var quote: Dictionary = offer.get("quote", {})
				var facts := town._post_dispatch_ledger_facts()
				_detail_verified = not route.is_empty() and not quote.is_empty() \
					and town._detail.visible \
					and town._detail_text.text.contains("赵驿丞：驿路仍由世界行程作准。") \
					and town._detail_text.text.contains("驿路簿 · 西门行程") \
					and town._detail_text.text.contains(String(route.get("target_name", ""))) \
					and town._detail_text.text.contains(facts)
				if not _detail_verified or not _verify_state("E route detail"):
					_fail("projected route detail verification failed")
					return
				print("POST TOUR route projection ", route)
				print("POST TOUR detail text: ", town._detail_text.text)
			if age >= 6.0:
				_press_e()
				_next(Phase.CLOSE_DETAIL)
		Phase.CLOSE_DETAIL:
			if age >= 0.8:
				if town._detail.visible:
					_fail("E did not close the detail")
					return
				_route_index = 0
				_next(Phase.WALK_OUT)
		Phase.WALK_OUT:
			if _walk_route(town, OUT_ROUTE, delta):
				if town._near_kind != "door_out" or town._post_dispatch_ledger_near():
					_fail("return route did not reach the interior exit")
					return
				print("POST TOUR returned through partition gap by input; foot ", town._player)
				_next(Phase.EXIT_DOOR)
		Phase.EXIT_DOOR:
			if age >= 1.0:
				_press_e()
				_next(Phase.EXITED)
		Phase.EXITED:
			if age >= 1.0:
				_outside_verified = town._site_id == QingheTownLayout.SITE_STREET \
					and not town._post_dispatch_ledger_near() and not town._detail.visible
				if not _outside_verified:
					_fail("E did not leave the station or leaked cabinet detail outside")
					return
				print("POST TOUR E exited; location ", town.location_projection())
				_next(Phase.FINISH)
		Phase.FINISH:
			if age >= 2.0:
				_release_movement()
				if not _verify_state("final") or not _detail_verified or not _door_verified \
						or not _outside_verified or _accepted_distance < 360.0:
					_fail("final tour verification failed")
					return
				print("POST TOUR complete; input accepted distance ", _accepted_distance,
					"; blocked input frames ", _blocked_frames,
					"; doorway E, route detail, return E verified; elapsed ", _elapsed)
				get_tree().quit()


func _walk_route(town: SkeletonQingheTownScreen, route: Array, delta: float) -> bool:
	if not _walk_to(town, route[_route_index] as Vector2, delta):
		return false
	_route_index += 1
	return _route_index >= route.size()


func _walk_to(town: SkeletonQingheTownScreen, target: Vector2, delta: float) -> bool:
	if town._player.distance_to(target) <= maxf(3.1, 100.0 * delta):
		_release_movement()
		return true
	_set_movement((target - town._player).normalized())
	return false


func _verify_state(label: String) -> bool:
	var saved: Variant = SaveManager.load_latest(SAVE_DIR, SkeletonGameState.save_state_migrations())
	var valid := SkeletonGameState.is_valid(_main._state)
	var unchanged := StateHash.of(_main._state) == _before_hash
	var save_matches: bool = saved == _main._state
	var rng_same := _main._get_world_rng().snapshot_cursors() == _before_rng
	print("POST TOUR ", label, "; valid ", valid, "; unchanged ", unchanged,
		"; save matches ", save_matches, "; live world RNG unchanged ", rng_same)
	return valid and unchanged and save_matches and rng_same


func _next(next_phase: Phase) -> void:
	_phase = next_phase
	_phase_started = _elapsed


func _press_e() -> void:
	var event := InputEventKey.new()
	event.pressed = true
	event.keycode = KEY_E
	Input.parse_input_event(event)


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
	_walking = true


func _release_movement() -> void:
	for action in INPUT_ACTIONS:
		Input.action_release(action)
	_walking = false


func _fail(reason: String) -> void:
	_release_movement()
	_phase = Phase.FAILED
	push_error("POST TOUR " + reason)
	get_tree().quit(1)


func _exit_tree() -> void:
	_release_movement()
