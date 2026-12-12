extends Node
## Controlled visual evidence of the real Town -> Journey -> Battle -> World
## -> Encounter chain. Teleports only the transient Town presentation actor between
## distant evidence segments. Every game-state transition uses the connected UI.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://canonical_world_tour_saves"

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _before_board_hash := ""
var _committed_state: Dictionary = {}
var _caravan_steps := 0


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = SAVE_DIR
	add_child(_main)
	print("WORLD TOUR menu")


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.5:
		_main._on_new_game_requested()
		_phase = 1
		print("WORLD TOUR new game: ", _main.current_screen_id())
	if _phase == 1 and _elapsed >= 1.2:
		var town := _expect_town()
		if town == null: return
		_main._state["next_seed"] = 7 # Fixed survived-ambush seed for repeatable visual evidence.
		_main._persist()
		_before_board_hash = StateHash.of(_main._state)
		town._player = QingheTownLayout.west_notice_board_rect().get_center() + Vector2(34, 64)
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 2
		print("WORLD TOUR board approach")
	elif _phase == 2:
		var town := _expect_town()
		if town == null: return
		town._move_with_presentation(Vector2.UP * 32.0 * delta, delta)
		if _elapsed >= 2.8:
			town._player = QingheTownLayout.west_notice_board_rect().get_center() + Vector2(34, 13)
			town._update_actions()
			town.get_node("World").refresh()
			if town._near_kind != "notice_board":
				_fail("board focus unavailable at the authored side position")
				return
			_phase = 3
			print("WORLD TOUR board focus: ", town._near_kind)
	elif _phase == 3 and _elapsed >= 4.0:
		var town := _expect_town()
		if town == null: return
		var event := InputEventKey.new()
		event.pressed = true
		event.keycode = KEY_E
		town._input(event)
		_phase = 4
		print("WORLD TOUR board detail: ", town._detail.visible,
			"; state unchanged: ", StateHash.of(_main._state) == _before_board_hash)
	elif _phase == 4 and _elapsed >= 5.8:
		var town := _expect_town()
		if town == null: return
		town._close_detail()
		town._player = QingheTownLayout.cell_center(Vector2i(1, 28))
		town._update_actions()
		town.get_node("World").refresh()
		_phase = 5
		print("WORLD TOUR west gate: ", town._near_kind,
			"; allowed: ", town.town_exit_context_allowed(),
			"; button: ", town._site_action.is_visible_in_tree(),
			"/", town._site_action.disabled)
	elif _phase == 5 and _elapsed >= 7.1:
		var town := _expect_town()
		if town == null: return
		town._site_action.pressed.emit()
		if not town._detail.visible:
			_fail("travel confirmation did not open")
			return
		_phase = 6
		print("WORLD TOUR travel detail: ", town._detail.visible,
			"; tile still: ", _main._state["player_tile"])
	elif _phase == 6 and _elapsed >= 9.3:
		var town := _expect_town()
		if town == null: return
		town._site_action.pressed.emit()
		_phase = 7
		print("WORLD TOUR midpoint: ", _main.current_screen_id(),
			"; tile still: ", _main._state["player_tile"])
	elif _phase == 7 and _elapsed >= 10.8 + float(_caravan_steps) * 0.35:
		if not (_main._current is SkeletonJourneyScreen):
			_fail("expected Journey before travel")
			return
		var journey := _main._current as SkeletonJourneyScreen
		var step := InputEventAction.new()
		step.action = &"ui_right"
		step.pressed = true
		journey._unhandled_key_input(step)
		_caravan_steps += 1
		if _caravan_steps == 3:
			_phase = 8
			print("WORLD TOUR caravan observation via input: ", journey._caravan_cell)
	elif _phase == 8 and _elapsed >= 12.7:
		if not (_main._current is SkeletonJourneyScreen):
			_fail("expected Journey confirmation")
			return
		(_main._current.get_node("%Continue") as Button).pressed.emit()
		_phase = 9
		print("WORLD TOUR travel committed: ", _main._state["player_tile"],
			"; day: ", _main._state["current_day"],
			"; screen: ", _main.current_screen_id())
	elif _phase == 9 and _elapsed >= 15.8:
		if _main.current_screen_id() == SkeletonScreen.BATTLE:
			(_main._current.get_node("%Back") as Button).pressed.emit()
		elif _main.current_screen_id() != SkeletonScreen.WORLD:
			_fail("travel reached neither Battle nor World")
			return
		_phase = 10
		print("WORLD TOUR after encounter: ", _main.current_screen_id())
	elif _phase == 10 and _elapsed >= 17.8:
		if not (_main._current is SkeletonWorldScreen):
			_fail("expected World before location dive")
			return
		var entry := _main._current.get("_encounter_entry_button") as Button
		if entry == null or not entry.visible or entry.disabled:
			_fail("Bamboo Pass location entry unavailable")
			return
		entry.pressed.emit()
		_phase = 11
		print("WORLD TOUR location: ", _main.current_screen_id(),
			"; tile: ", _main._state["player_tile"])
	elif _phase == 11 and _elapsed >= 22.2:
		_committed_state = _main._state.duplicate(true)
		remove_child(_main)
		_main.free()
		_main = MAIN_SCENE.instantiate() as SkeletonMain
		_main._save_dir = SAVE_DIR
		add_child(_main)
		_phase = 12
		print("WORLD TOUR cold menu: ", _main.current_screen_id())
	elif _phase == 12 and _elapsed >= 23.7:
		var continue_button := _main._current.get_node("%Continue") as Button
		if continue_button == null or not continue_button.visible or continue_button.disabled:
			_fail("cold Continue unavailable")
			return
		continue_button.pressed.emit()
		_phase = 13
		print("WORLD TOUR cold Continue: ", _main.current_screen_id(),
			"; tile: ", _main._state["player_tile"],
			"; exact state: ", _main._state == _committed_state)
	elif _phase == 13 and _elapsed >= 26.0:
		var saved: Variant = SaveManager.load_latest(SAVE_DIR,
			SkeletonGameState.save_state_migrations())
		print("WORLD TOUR final valid: ", SkeletonGameState.is_valid(_main._state),
			"; saved matches: ", saved == _main._state,
			"; cold exact: ", _main._state == _committed_state)
		get_tree().quit()


func _expect_town() -> SkeletonQingheTownScreen:
	if _main._current is SkeletonQingheTownScreen:
		return _main._current as SkeletonQingheTownScreen
	_fail("expected Town at phase %d" % _phase)
	return null


func _fail(reason: String) -> void:
	push_error("WORLD TOUR " + reason)
	get_tree().quit(1)
