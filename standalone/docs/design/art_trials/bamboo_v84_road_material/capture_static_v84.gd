extends "res://docs/design/art_trials/bamboo_v84_road_material/macro_preview_v84.gd"
## Native Godot still of the complete opt-in composition.

@export_file("*.png") var output_path := "res://docs/design/art_trials/bamboo_v84_road_material/macro_v84.png"


func _ready() -> void:
	super._ready()
	for frame in 5:
		await get_tree().process_frame
	var error := get_viewport().get_texture().get_image().save_png(output_path)
	if error != OK:
		push_error("V84 still capture failed: %d" % error)
		get_tree().quit(1)
		return
	print("V84 captured ", output_path)
	get_tree().quit()
