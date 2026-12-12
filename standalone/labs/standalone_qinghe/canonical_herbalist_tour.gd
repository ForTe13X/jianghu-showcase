extends Node
## Live Bamboo herbalist animation and conversation evidence in an isolated save.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://canonical_herbalist_tour_saves"
const CAMERA_STAGE := Vector2(956, 625)

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _before_hash := ""
var _frames_seen: Dictionary = {}
var _rows_seen: Dictionary = {}
var _first_marker := Vector2.ZERO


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
		print("HERBALIST TOUR staged Bamboo tile in isolated save")
	elif _phase == 2 and _elapsed >= 1.3:
		if not (_main._current is SkeletonWorldScreen):
			_fail("expected World before encounter entry")
			return
		var entry := _main._current.get("_encounter_entry_button") as Button
		if entry == null or not entry.visible or entry.disabled:
			_fail("Bamboo entry unavailable")
			return
		entry.pressed.emit()
		var screen := _main._current as SkeletonEncounterTileScreen
		if screen == null or not screen._position_is_walkable(CAMERA_STAGE):
			_fail("encounter or camera staging unavailable")
			return
		screen._player_position = CAMERA_STAGE
		screen._sync_player()
		var marker: Button = screen._action_button("talk")
		_first_marker = marker.get_meta("world_position") as Vector2
		_before_hash = StateHash.of(_main._state)
		_phase = 3
		print("HERBALIST TOUR camera stage ", CAMERA_STAGE,
			"; talk available ", screen.interaction_available("talk"))
	elif _phase == 3:
		var screen := _main._current as SkeletonEncounterTileScreen
		var actor := screen._actors_by_name.get("采药人", null) as TextureRect
		if actor == null or not actor.has_meta("walk_atlas"):
			_fail("herbalist walk atlas missing")
			return
		_frames_seen[int(actor.get_meta("walk_frame"))] = true
		_rows_seen[int(actor.get_meta("walk_row"))] = true
		if _elapsed >= 6.0:
			var marker: Button = screen._action_button("talk")
			var marker_position := marker.get_meta("world_position") as Vector2
			var saved: Variant = SaveManager.load_latest(SAVE_DIR,
				SkeletonGameState.save_state_migrations())
			print("HERBALIST TOUR patrol ", actor.position,
				"; marker moved ", marker_position != _first_marker,
				"; marker follows ", marker_position.distance_to(actor.position + Vector2(16, 34.56)) < 0.01,
				"; frames ", _frames_seen.keys(), "; rows ", _rows_seen.keys(),
				"; state unchanged ", StateHash.of(_main._state) == _before_hash,
				"; valid ", SkeletonGameState.is_valid(_main._state),
				"; save matches ", saved == _main._state,
				"; talk available ", screen.interaction_available("talk"))
			if _frames_seen.size() < 3 or marker_position == _first_marker \
					or not screen.interaction_available("talk") \
					or StateHash.of(_main._state) != _before_hash:
				_fail("walk, bound talk or state verification failed")
				return
			var key := InputEventKey.new()
			key.keycode = KEY_E
			key.pressed = true
			Input.parse_input_event(key)
			_phase = 4
	elif _phase == 4 and _elapsed >= 7.0:
		var screen := _main._current as SkeletonEncounterTileScreen
		if screen == null:
			_fail("talk did not return to Encounter")
			return
		var receipt := String(screen.get("_receipt_text"))
		var saved: Variant = SaveManager.load_latest(SAVE_DIR,
			SkeletonGameState.save_state_migrations())
		print("HERBALIST TOUR receipt ", receipt,
			"; state unchanged ", StateHash.of(_main._state) == _before_hash,
			"; valid ", SkeletonGameState.is_valid(_main._state),
			"; save matches ", saved == _main._state)
		if not receipt.contains("采药人压低声音") or StateHash.of(_main._state) != _before_hash:
			_fail("canonical talk receipt or state failed")
			return
		get_tree().quit()


func _fail(reason: String) -> void:
	push_error("HERBALIST TOUR " + reason)
	get_tree().quit(1)
