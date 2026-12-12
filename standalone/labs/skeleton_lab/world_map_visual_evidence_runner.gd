extends SceneTree
## Deterministic continuous-capture driver for the V9 world-map visual evidence.
## Run only with Godot Movie Maker; it mounts the real world screen and invokes
## the same public camera/dive methods as its controls. It writes no save data.

const WORLD_SCENE := preload("res://labs/skeleton_lab/screens/world_screen.tscn")
const RUN_SEED: int = 61904
const END_FRAME: int = 600

var _frame: int = 0
var _screen: SkeletonWorldScreen = null
var _map: Control = null
var _dive: SkeletonWorldTileDivePanel = null


func _initialize() -> void:
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(Vector2i(640, 360))
	var state := SkeletonGameState.new_game(RUN_SEED)
	var context := SkeletonMain.world_context(
		state,
		SkeletonGameState.load_crime_defs(),
		SkeletonGameState.load_item_defs(),
		SkeletonGameState.load_status_names(),
		[], false,
		SkeletonGameState.load_status_resists(),
		SkeletonGameState.load_loot_tables(),
		BattleAssembler.load_libs())
	_screen = WORLD_SCENE.instantiate() as SkeletonWorldScreen
	_screen.enter(context)
	root.add_child(_screen)


func _process(_delta: float) -> bool:
	_frame += 1
	if _frame == 3:
		_map = _screen.get_node("%WorldMapPanel") as Control
		_dive = _map.get_node("%TileDive") as SkeletonWorldTileDivePanel
	elif _frame == 75:
		_map.call("focus_qinghe_region")
	elif _frame == 145:
		_map.call("zoom_in")
	elif _frame == 190:
		_map.call("pan_camera", Vector2(-72, 28))
	elif _frame == 245:
		_map.call("enter_atomic_tile", Vector2i(52, 18))
	elif _frame == 340:
		_dive.pan_local(Vector2i(14, 0))
	elif _frame == 395:
		_dive.pan_local(Vector2i(0, 7))
	elif _frame == 465:
		_dive.close()
	elif _frame == 525:
		_map.call("reset_camera")
	elif _frame >= END_FRAME:
		print("[visual-evidence] continuous world-map capture complete: %d frames" % _frame)
		quit(0)
	return false
