extends Node
## Movie Maker evidence for the actual Main/Town junction goods and E action.
## Only the transient Town player is positioned; Main owns the scavenge state.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _before_hash := ""


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = "user://canonical_market_goods_tour_saves"
	add_child(_main)
	print("MARKET GOODS TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_phase = 1
		print("MARKET GOODS TOUR fresh game")
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _phase == 1 and _elapsed >= 1.2:
		_before_hash = StateHash.of(_main._state)
		town._player = QingheTownLayout.JUNCTION_POSITION + Vector2(0, 82)
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 2
		print("MARKET GOODS TOUR approach")
	elif _phase == 2:
		town._move_with_presentation(Vector2.UP * 32.0 * delta, delta)
		if _elapsed >= 3.1:
			_phase = 3
			print("MARKET GOODS TOUR near kind: ", town._near_kind,
				"; market context: ", town.market_context_allowed(),
				"; scavenge enabled: ", not town._scavenge.disabled)
	elif _phase == 3 and _elapsed >= 4.8:
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		town._input(event)
		_phase = 4
		print("MARKET GOODS TOUR E action state changed: ",
			StateHash.of(_main._state) != _before_hash)
	elif _phase == 4 and _elapsed >= 8.2:
		var saved: Variant = SaveManager.load_latest(_main._save_dir,
			SkeletonGameState.save_state_migrations())
		print("MARKET GOODS TOUR final valid: ", SkeletonGameState.is_valid(_main._state),
			"; saved matches: ", saved == _main._state)
		get_tree().quit()
