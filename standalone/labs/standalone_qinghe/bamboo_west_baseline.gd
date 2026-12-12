extends Node
## Development-only normal-renderer comparison at the V34 camera.
## The tile and local actor position are staged in a separate evidence save.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://bamboo_west_baseline_saves"
const ORIGIN := Vector2(390, 320)
const FOOT := Vector2(90.90335, 170.8917)
var _main: SkeletonMain
var _elapsed := 0.0
var _phase := 0
var _before_hash := ""


func _ready() -> void:
	process_priority = 100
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
		assert(SkeletonGameState.is_valid(_main._state))
		_main._persist()
		_main._goto_world()
		_phase = 2
	elif _phase == 2 and _elapsed >= 1.3:
		var entry := _main._current.get("_encounter_entry_button") as Button
		assert(entry != null and entry.visible and not entry.disabled)
		entry.pressed.emit()
		var screen := _main._current as SkeletonEncounterTileScreen
		assert(screen != null)
		var position := ORIGIN + FOOT - Vector2(12, 33)
		assert(screen._position_is_walkable(position))
		screen._player_position = position
		screen._sync_player()
		_before_hash = StateHash.of(_main._state)
		_phase = 3
		print("BAMBOO BASELINE normal renderer; staged foot ", FOOT, "; fixed camera ", ORIGIN)
	if _phase == 3:
		var screen := _main._current as SkeletonEncounterTileScreen
		screen._world_root.position = -ORIGIN
		assert(StateHash.of(_main._state) == _before_hash)

