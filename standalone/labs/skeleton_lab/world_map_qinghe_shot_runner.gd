extends SceneTree
## Captures the real world-map region view with the player at Bamboo Road.

const WORLD_SCENE := preload("res://labs/skeleton_lab/screens/world_screen.tscn")
const RUN_SEED: int = 1707

var _frame := 0
var _output := ""
var _world_view := false
var _screen: SkeletonWorldScreen


func _initialize() -> void:
	_output = _output_arg(OS.get_cmdline_user_args())
	_world_view = OS.get_cmdline_user_args().has("--world")
	if _output.is_empty():
		push_error("world_map_qinghe_shot_runner: --out must be an absolute .png path")
		quit(2)
		return
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(Vector2i(1280, 720))
	var state := SkeletonGameState.new_game(RUN_SEED)
	state = SkeletonGameState.move_to(state, "tile.qinghe.bamboo_road",
		RngService.new(SkeletonGameState.run_seed(state)))["state"] as Dictionary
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
		if not _world_view:
			(_screen.get_node("%WorldMapPanel") as Control).call("focus_qinghe_region")
	elif _frame == 12:
		var image := root.get_texture().get_image()
		DirAccess.make_dir_recursive_absolute(_output.get_base_dir())
		var error := image.save_png(_output)
		if error != OK:
			push_error("world_map_qinghe_shot_runner: save_png failed (%d)" % error)
			quit(2)
			return true
		print("[shot] Qinghe map at Bamboo Road -> %s (%dx%d)" % [
			_output, image.get_width(), image.get_height()])
		quit(0)
		return true
	return false


static func _output_arg(args: PackedStringArray) -> String:
	for index in args.size() - 1:
		if args[index] == "--out":
			var candidate := String(args[index + 1])
			if candidate.is_absolute_path() and candidate.to_lower().ends_with(".png"):
				return candidate
	return ""
