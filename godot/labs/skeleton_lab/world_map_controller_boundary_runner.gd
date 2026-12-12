extends SceneTree
## Deterministic framebuffer evidence for controller camera input at the southeast clamp.
## The runner mounts the real world screen, drives the public controller surface, and writes
## one PNG. Camera input is presentation-only and no save data is written.

const WORLD_SCENE := preload("res://labs/skeleton_lab/screens/world_screen.tscn")
const RUN_SEED: int = 61904
const CAPTURE_FRAME: int = 12

var _frame: int = 0
var _output: String = ""
var _screen: SkeletonWorldScreen = null


func _initialize() -> void:
	_output = _output_arg(OS.get_cmdline_user_args())
	if _output.is_empty():
		push_error("world_map_controller_boundary_runner: --out must be an absolute .png path")
		quit(2)
		return
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED)
	DisplayServer.window_set_size(Vector2i(1280, 720))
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
		var map := _screen.get_node("%WorldMapPanel") as Control
		var zoom := InputEventJoypadButton.new()
		zoom.button_index = JOY_BUTTON_RIGHT_SHOULDER
		zoom.pressed = true
		for unused in 20:
			map.call("handle_controller_input", zoom)
		var pan_x := InputEventJoypadMotion.new()
		pan_x.axis = JOY_AXIS_RIGHT_X
		pan_x.axis_value = 1.0
		var pan_y := InputEventJoypadMotion.new()
		pan_y.axis = JOY_AXIS_RIGHT_Y
		pan_y.axis_value = 1.0
		for unused in 40:
			map.call("handle_controller_input", pan_x)
			map.call("handle_controller_input", pan_y)
		var camera: Dictionary = map.call("camera_state") as Dictionary
		if not is_equal_approx(float(camera["zoom"]), 3.0):
			push_error("world_map_controller_boundary_runner: controller zoom did not reach clamp")
			quit(2)
			return true
	elif _frame == CAPTURE_FRAME:
		var image := root.get_texture().get_image()
		DirAccess.make_dir_recursive_absolute(_output.get_base_dir())
		var error := image.save_png(_output)
		if error != OK:
			push_error("world_map_controller_boundary_runner: save_png failed (%d)" % error)
			quit(2)
			return true
		print("[shot] controller southeast boundary -> %s (%dx%d)" % [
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
