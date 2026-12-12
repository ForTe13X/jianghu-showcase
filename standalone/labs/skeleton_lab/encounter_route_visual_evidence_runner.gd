extends SceneTree
## Continuous Movie Maker capture of the bamboo and ruined-temple route slices.
## Each cut mounts the real encounter screen from canonical travel context.
## Local movement uses the screen's collision seam and writes no save data.

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const RUN_SEED := 1707
const STEP_PX := 16.0
const ROUTES := [
	{
		"tile": "tile.qinghe.bamboo_road", "start": Vector2(1056, 160),
		"points": [
			[Vector2(544, 160), 8], [Vector2(544, 352), 8],
			[Vector2(480, 352), 8], [Vector2(480, 800), 22],
			[Vector2(608, 800), 8], [Vector2(608, 992), 8],
			[Vector2(1056, 992), 18], [Vector2(1504, 992), 8],
			[Vector2(1504, 800), 8], [Vector2(1632, 800), 22],
			[Vector2(1632, 352), 8], [Vector2(1568, 352), 8],
			[Vector2(1568, 160), 8], [Vector2(1056, 160), 30],
		],
	},
	{
		"tile": "tile.qinghe.ruined_temple", "start": Vector2(800, 160),
		"points": [
			[Vector2(352, 160), 8], [Vector2(352, 352), 18],
			[Vector2(416, 352), 8], [Vector2(416, 800), 8],
			[Vector2(544, 800), 8], [Vector2(544, 992), 8],
			[Vector2(800, 992), 20], [Vector2(1568, 992), 20],
			[Vector2(1568, 352), 8], [Vector2(1504, 352), 8],
			[Vector2(1504, 160), 8], [Vector2(800, 160), 30],
		],
	},
]

var _frame := 0
var _site_index := 0
var _point_index := 0
var _hold := 36
var _screen: SkeletonEncounterTileScreen
var _bamboo_only := false


func _initialize() -> void:
	_bamboo_only = OS.get_cmdline_user_args().has("--bamboo-only")
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(Vector2i(1280, 720))
	_mount_site()


func _process(_delta: float) -> bool:
	_frame += 1
	if _hold > 0:
		_hold -= 1
		return false
	var points := ROUTES[_site_index]["points"] as Array
	if _point_index >= points.size():
		_site_index += 1
		if _site_index >= (1 if _bamboo_only else ROUTES.size()):
			print("[visual-evidence] bamboo blueprint route: %d frames" % _frame)
			quit(0)
			return true
		_mount_site()
		_hold = 36
		return false
	var stage := points[_point_index] as Array
	var target := stage[0] as Vector2
	var delta := target - _screen.player_position()
	if delta.length() > 0.1:
		if not _screen.try_move(delta.limit_length(STEP_PX)):
			push_error("route capture blocked at %s toward %s" % [_screen.player_position(), target])
			quit(2)
			return true
	if _screen.player_position().distance_to(target) <= 0.1:
		_point_index += 1
		_hold = int(stage[1])
	return false


func _mount_site() -> void:
	if _screen != null:
		root.remove_child(_screen)
		_screen.queue_free()
	var state := SkeletonGameState.new_game(RUN_SEED)
	var rng := RngService.new(SkeletonGameState.run_seed(state))
	state = SkeletonGameState.move_to(state, "tile.qinghe.bamboo_road", rng)["state"] as Dictionary
	if _site_index == 1:
		state = SkeletonGameState.move_to(state, "tile.qinghe.ruined_temple", rng)["state"] as Dictionary
	var site := ROUTES[_site_index] as Dictionary
	var context := SkeletonMain.encounter_context(state)
	var start := site["start"] as Vector2
	context["player_position"] = [start.x, start.y]
	_screen = SCENE.instantiate() as SkeletonEncounterTileScreen
	_screen.enter(context)
	root.add_child(_screen)
	_point_index = 0
