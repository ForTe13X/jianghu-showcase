extends Node
## Live Main/World/Encounter evidence with an isolated Bamboo save. The player
## camera is staged beside the lookout for visual inspection; E uses the live
## encounter input path and battle authority.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://canonical_netter_walk_tour_saves"
const CAMERA_STAGE := Vector2(1118, 598)

var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _before_hash := ""
var _frames_seen: Dictionary = {}
var _rows_seen: Dictionary = {}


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
		print("NETTER TOUR staged Bamboo tile in isolated save")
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
		if screen == null:
			_fail("expected canonical Encounter screen")
			return
		if not screen._position_is_walkable(CAMERA_STAGE):
			_fail("camera staging position is blocked")
			return
		screen._player_position = CAMERA_STAGE
		screen._sync_player()
		_before_hash = StateHash.of(_main._state)
		_phase = 3
		print("NETTER TOUR camera stage ", CAMERA_STAGE,
			"; engage available ", screen.interaction_available("engage"))
	elif _phase == 3:
		var screen := _main._current as SkeletonEncounterTileScreen
		var actor := screen._actors_by_name.get("林间哨探", null) as TextureRect
		if actor == null or not actor.has_meta("walk_atlas"):
			_fail("lookout walk atlas missing")
			return
		_frames_seen[int(actor.get_meta("walk_frame"))] = true
		_rows_seen[int(actor.get_meta("walk_row"))] = true
		if _elapsed >= 8.0:
			var saved: Variant = SaveManager.load_latest(SAVE_DIR,
				SkeletonGameState.save_state_migrations())
			print("NETTER TOUR patrol position ", actor.position,
				"; frames ", _frames_seen.keys(), "; rows ", _rows_seen.keys(),
				"; state unchanged ", StateHash.of(_main._state) == _before_hash,
				"; state valid ", SkeletonGameState.is_valid(_main._state),
				"; save matches ", saved == _main._state,
				"; engage available ", screen.interaction_available("engage"))
			if _frames_seen.size() < 3 or StateHash.of(_main._state) != _before_hash:
				_fail("lookout did not animate or patrol mutated state")
				return
			if not screen.interaction_available("engage"):
				_fail("engage unavailable at staged camera")
				return
			var key := InputEventKey.new()
			key.keycode = KEY_E
			key.pressed = true
			Input.parse_input_event(key)
			_phase = 4
			print("NETTER TOUR E interaction current screen ", _main._current.name)
	elif _phase == 4 and _elapsed >= 9.5:
		print("NETTER TOUR battle screen ", _main._current.name,
			"; state valid ", SkeletonGameState.is_valid(_main._state))
		get_tree().quit()


func _fail(reason: String) -> void:
	push_error("NETTER TOUR " + reason)
	get_tree().quit(1)
