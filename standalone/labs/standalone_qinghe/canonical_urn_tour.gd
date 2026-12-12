extends Node
## Controlled evidence of the real Main -> Town -> A He tea transaction.
## The driver seeds two grain and lower satiety so the existing canonical action
## is available; only Main's normal tea handler spends grain and writes the save.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = "user://canonical_urn_tour_saves"
	add_child(_main)
	print("URN TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_phase = 1
		print("URN TOUR fresh game")
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _phase == 1 and _elapsed >= 1.2:
		_main._state[SkeletonGameState.COMMODITIES_KEY]["grain"] = 2
		_main._state[SkeletonGameState.SATIETY_KEY] = 73
		_main._persist()
		town.set_context(_main._town_context())
		var entry := QingheTownLayout.building(QingheTownLayout.EAST_TEAHOUSE_ID)
		town._player = QingheTownLayout.exterior_door_zone(entry).get_center()
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 2
		print("URN TOUR staged two grain and satiety 73; teahouse door")
	elif _phase == 2 and _elapsed >= 2.1:
		town._enter_building(QingheTownLayout.building(QingheTownLayout.EAST_TEAHOUSE_ID))
		town._player = QingheTownLayout.cell_center(Vector2i(48, 11))
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 3
		print("URN TOUR urn focus ready: ", town._tea_urn_action_ready())
	elif _phase == 3 and _elapsed >= 4.2:
		var before_grain := int(_main._state[SkeletonGameState.COMMODITIES_KEY]["grain"])
		var before_satiety := int(_main._state[SkeletonGameState.SATIETY_KEY])
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		town._input(event)
		_phase = 4
		print("URN TOUR E tea: grain ", before_grain, " -> ",
			_main._state[SkeletonGameState.COMMODITIES_KEY]["grain"],
			", satiety ", before_satiety, " -> ", _main._state[SkeletonGameState.SATIETY_KEY])
	elif _phase == 4 and _elapsed >= 7.2:
		print("URN TOUR final state valid: ", SkeletonGameState.is_valid(_main._state))
		get_tree().quit()
