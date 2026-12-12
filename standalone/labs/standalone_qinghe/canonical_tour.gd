extends Node
## Evidence driver: the copied Main owns state and routes the real Qinghe screen.
## The driver only positions the transient local actor between short presentation
## segments; it never writes game state, resources, battle data, or RNG cursors.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = "user://canonical_tour_saves"
	add_child(_main)
	print("TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.7:
		_main._on_new_game_requested()
		_phase = 1
		print("TOUR town")
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _phase == 1:
		town._move_with_presentation(Vector2.RIGHT * 48.0 * delta, delta)
		if _elapsed >= 2.5:
			_position_near_door(town, "qinghe.huichun_clinic")
			_phase = 2
			print("TOUR clinic door")
	elif _phase == 2 and _elapsed >= 3.4:
		town._enter_building(QingheTownLayout.building("qinghe.huichun_clinic"))
		town._player = QingheTownLayout.cell_center(Vector2i(30, 11))
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 3
		print("TOUR clinic interior")
	elif _phase == 3 and _elapsed >= 4.8:
		town._on_talk()
		_phase = 4
		print("TOUR Lin Wan talk")
	elif _phase == 4 and _elapsed >= 6.3:
		town._dismiss_detail(true, false)
		town._exit_building(QingheTownLayout.building("qinghe.huichun_clinic"))
		_position_near_door(town, "qinghe.east_teahouse")
		_phase = 5
		print("TOUR teahouse door")
	elif _phase == 5 and _elapsed >= 7.2:
		town._enter_building(QingheTownLayout.building("qinghe.east_teahouse"))
		town._player = QingheTownLayout.cell_center(Vector2i(49, 11))
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 6
		print("TOUR teahouse interior")
	elif _phase == 6 and _elapsed >= 8.7:
		town._on_talk()
		_phase = 7
		print("TOUR A He talk")
	elif _phase == 7 and _elapsed >= 10.4:
		town._dismiss_detail(true, false)
		town._player = QingheTownLayout.cell_center(Vector2i(57, 13))
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 8
		print("TOUR storyteller")
	elif _phase == 8 and _elapsed >= 11.5:
		town._on_talk()
		_phase = 9
	elif _elapsed >= 13.5:
		print("TOUR complete; state valid: ", SkeletonGameState.is_valid(_main._state))
		get_tree().quit()


func _position_near_door(town: SkeletonQingheTownScreen, site_id: String) -> void:
	var entry := QingheTownLayout.building(site_id)
	town._player = QingheTownLayout.exterior_door_zone(entry).get_center()
	town._update_actions()
	town.get_node("World").refresh()
