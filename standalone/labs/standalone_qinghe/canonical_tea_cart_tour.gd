extends Node
## Controlled Main/Town evidence. Positions the player on the authored exterior
## approach; only the real E action and Main's handler change game state.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = "user://canonical_tea_cart_tour_saves"
	add_child(_main)
	print("CART TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_phase = 1
		print("CART TOUR fresh game")
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _phase == 1 and _elapsed >= 1.2:
		_main._state[SkeletonGameState.COMMODITIES_KEY]["grain"] = 2
		_main._state[SkeletonGameState.SATIETY_KEY] = 73
		_main._persist()
		town.set_context(_main._town_context())
		town._player = QingheTownLayout.cell_center(Vector2i(56, 27))
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 2
		print("CART TOUR staged grain 2, satiety 73; approach")
	elif _phase == 2:
		town._move_with_presentation(Vector2.UP * 32.0 * delta, delta)
		if _elapsed >= 3.1:
			_phase = 3
			print("CART TOUR near kind ", town._near_kind,
				"; tea allowed ", town.a_he_tea_context_allowed())
	elif _phase == 3 and _elapsed >= 5.0:
		var before_grain := int(_main._state[SkeletonGameState.COMMODITIES_KEY]["grain"])
		var before_satiety := int(_main._state[SkeletonGameState.SATIETY_KEY])
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		town._input(event)
		_phase = 4
		print("CART TOUR E tea: grain ", before_grain, " -> ",
			_main._state[SkeletonGameState.COMMODITIES_KEY]["grain"],
			", satiety ", before_satiety, " -> ",
			_main._state[SkeletonGameState.SATIETY_KEY])
	elif _phase == 4 and _elapsed >= 7.7:
		town._enter_building(QingheTownLayout.building(QingheTownLayout.EAST_TEAHOUSE_ID))
		town._player = QingheTownLayout.cell_center(Vector2i(48, 11))
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 5
		print("CART TOUR interior tea allowed after cart: ", town.a_he_tea_context_allowed())
	elif _phase == 5 and _elapsed >= 10.2:
		var saved: Variant = SaveManager.load_latest(_main._save_dir,
			SkeletonGameState.save_state_migrations())
		print("CART TOUR final valid: ", SkeletonGameState.is_valid(_main._state),
			"; saved matches: ", saved == _main._state)
		get_tree().quit()
