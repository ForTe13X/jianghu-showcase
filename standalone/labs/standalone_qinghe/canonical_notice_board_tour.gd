extends Node
## Controlled evidence: read the west-road board in the real Main/Town scene.
## This is a presentation-only route hint from the live west-gate projection.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _before_hash := ""


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = "user://canonical_notice_board_tour_saves"
	add_child(_main)
	print("BOARD TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_phase = 1
		print("BOARD TOUR fresh game")
	if not (_main._current is SkeletonQingheTownScreen):
		return
	var town := _main._current as SkeletonQingheTownScreen
	if _phase == 1 and _elapsed >= 1.2:
		_before_hash = StateHash.of(_main._state)
		town._player = QingheTownLayout.west_notice_board_rect().get_center() + Vector2(34, 64)
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 2
		print("BOARD TOUR approach, initial board near: ", town._notice_board_near())
	elif _phase == 2:
		town._move_with_presentation(Vector2.UP * 32.0 * delta, delta)
		if _elapsed >= 2.6:
			_phase = 3
			print("BOARD TOUR focus: ", town._near_kind,
				"; player ", town._player,
				"; board near ", town._notice_board_near())
	elif _phase == 3 and _elapsed >= 4.4:
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		town._input(event)
		_phase = 4
		print("BOARD TOUR E opened: ", town._detail.visible,
			"; route text: ", town._detail_text.text,
			"; state unchanged: ", StateHash.of(_main._state) == _before_hash)
	elif _phase == 4 and _elapsed >= 7.0:
		town._close_detail()
		_phase = 5
	elif _phase == 5 and _elapsed >= 8.2:
		print("BOARD TOUR final state unchanged: ", StateHash.of(_main._state) == _before_hash,
			"; state valid: ", SkeletonGameState.is_valid(_main._state))
		get_tree().quit()
