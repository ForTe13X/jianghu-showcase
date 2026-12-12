extends Node
## Real Main/Encounter presentation evidence. A fresh separate save is staged at
## Bamboo Pass; all movement uses ui_* input and remains transient screen state.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://canonical_encounter_actor_tour_saves"

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _before_hash := ""


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	_main._save_dir = SAVE_DIR
	add_child(_main)


func _process(delta: float) -> void:
	_elapsed += delta
	if _phase == 0 and _elapsed >= 0.4:
		_main._on_new_game_requested()
		_phase = 1
	elif _phase == 1 and _elapsed >= 0.8:
		_main._state["player_tile"] = "tile.qinghe.bamboo_road"
		if not SkeletonGameState.is_valid(_main._state):
			_fail("staged Bamboo state invalid")
			return
		_main._persist()
		_main._goto_world()
		_phase = 2
		print("ACTOR TOUR staged Bamboo tile in isolated save")
	elif _phase == 2 and _elapsed >= 1.3:
		if not (_main._current is SkeletonWorldScreen):
			_fail("expected World before encounter entry")
			return
		var entry := _main._current.get("_encounter_entry_button") as Button
		if entry == null or not entry.visible or entry.disabled:
			_fail("Bamboo entry unavailable")
			return
		entry.pressed.emit()
		if not (_main._current is SkeletonEncounterTileScreen):
			_fail("expected canonical Encounter screen")
			return
		_before_hash = StateHash.of(_main._state)
		_phase = 3
		print("ACTOR TOUR encounter position ", (_main._current as SkeletonEncounterTileScreen).player_position())
	elif _phase == 3 and _elapsed >= 1.8:
		_start(&"ui_up", 4)
	elif _phase == 4 and _elapsed >= 3.2:
		_stop(&"ui_up", 5)
	elif _phase == 5 and _elapsed >= 3.8:
		_start(&"ui_down", 6)
	elif _phase == 6 and _elapsed >= 5.2:
		_stop(&"ui_down", 7)
	elif _phase == 7 and _elapsed >= 5.7:
		_start(&"ui_left", 8)
	elif _phase == 8 and _elapsed >= 6.7:
		_stop(&"ui_left", 9)
	elif _phase == 9 and _elapsed >= 7.2:
		_start(&"ui_right", 10)
	elif _phase == 10 and _elapsed >= 8.2:
		_stop(&"ui_right", 11)
	elif _phase == 11 and _elapsed >= 8.8:
		var screen := _main._current as SkeletonEncounterTileScreen
		var saved: Variant = SaveManager.load_latest(SAVE_DIR,
			SkeletonGameState.save_state_migrations())
		print("ACTOR TOUR final pos ", screen.player_position(),
			"; facing ", screen.legacy_view().get("_player_facing_row"),
			"; frame ", screen.legacy_view().get("_player_walk_frame"),
			"; state unchanged ", StateHash.of(_main._state) == _before_hash,
			"; state valid ", SkeletonGameState.is_valid(_main._state),
			"; save matches ", saved == _main._state)
		get_tree().quit()


func _start(action: StringName, next_phase: int) -> void:
	Input.action_press(action)
	_phase = next_phase
	var screen := _main._current as SkeletonEncounterTileScreen
	print("ACTOR TOUR pressed ", action, " at ", screen.player_position())


func _stop(action: StringName, next_phase: int) -> void:
	Input.action_release(action)
	_phase = next_phase
	var screen := _main._current as SkeletonEncounterTileScreen
	print("ACTOR TOUR released ", action, " at ", screen.player_position(),
		"; facing ", screen.legacy_view().get("_player_facing_row"),
		"; atlas ", (screen.legacy_view().get_node("%Player") as TextureRect).texture.get("region"))


func _fail(reason: String) -> void:
	push_error("ACTOR TOUR " + reason)
	for action in [&"ui_up", &"ui_down", &"ui_left", &"ui_right"]:
		Input.action_release(action)
	get_tree().quit(1)
