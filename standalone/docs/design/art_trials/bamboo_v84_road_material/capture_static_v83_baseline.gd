extends "res://docs/design/art_trials/bamboo_v83_north_east_belt/macro_preview_v83.gd"
## Aligned pre-swap still using the same V83 stack and camera as V84.

@export_file("*.png") var output_path := "res://docs/design/art_trials/bamboo_v84_road_material/west_v83_baseline.png"


func _ready() -> void:
	super._ready()
	for frame in 5:
		await get_tree().process_frame
	var error := get_viewport().get_texture().get_image().save_png(output_path)
	if error != OK:
		push_error("V83 baseline still capture failed: %d" % error)
		get_tree().quit(1)
		return
	print("V83 baseline captured ", output_path)
	get_tree().quit()
