extends SceneTree
## Opt-in visual capture for one generated atomic-cell sub-map.

const DIVE_SCENE := preload("res://labs/skeleton_lab/screens/world_tile_dive_panel.tscn")


func _init() -> void:
	call_deferred("_capture")


func _capture() -> void:
	var spec := _parse_args(OS.get_cmdline_user_args())
	if spec.is_empty():
		quit(2)
		return
	var root_control := Control.new()
	root_control.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	get_root().add_child(root_control)
	var backdrop := ColorRect.new()
	backdrop.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	backdrop.color = Color("09100f")
	root_control.add_child(backdrop)
	var title := Label.new()
	title.position = Vector2(12, 12)
	title.text = "WORLD-TILE-DIVE-V1  ·  atomic sub-map"
	title.add_theme_font_size_override("font_size", 14)
	root_control.add_child(title)
	var dive := DIVE_SCENE.instantiate() as SkeletonWorldTileDivePanel
	dive.position = Vector2(10, 55)
	root_control.add_child(dive)
	if not dive.present(spec["cell"] as Vector2i):
		quit(2)
		return
	await process_frame
	await process_frame
	await process_frame
	var image := get_root().get_texture().get_image()
	var output := String(spec["output"])
	DirAccess.make_dir_recursive_absolute(output.get_base_dir())
	var error := image.save_png(output)
	if error != OK:
		quit(2)
		return
	print("[shot] world tile %s -> %s (%dx%d)" % [
		spec["cell"], output, image.get_width(), image.get_height()])
	quit()


static func _parse_args(args: PackedStringArray) -> Dictionary:
	var output := ""
	var cell := Vector2i(-1, -1)
	var index := 0
	while index < args.size():
		match args[index]:
			"--out":
				index += 1
				if index < args.size(): output = args[index]
			"--cell":
				index += 1
				if index < args.size():
					var parts := args[index].split(",")
					if parts.size() == 2 and parts[0].is_valid_int() and parts[1].is_valid_int():
						cell = Vector2i(int(parts[0]), int(parts[1]))
		index += 1
	if output.is_empty() or not output.is_absolute_path() \
			or SkeletonWorldTileGenerator.profile(cell).is_empty():
		push_error("world_tile_dive_shot_runner: --out absolute path and --cell x,y are required")
		return {}
	return {"cell": cell, "output": output}
