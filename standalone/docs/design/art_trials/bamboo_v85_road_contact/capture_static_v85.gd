extends "res://docs/design/art_trials/bamboo_v85_road_contact/macro_preview_v85.gd"

@export_file("*.png") var output_path := "res://docs/design/art_trials/bamboo_v85_road_contact/north_v85.png"


func _ready() -> void:
	super._ready()
	for frame in 5:
		await get_tree().process_frame
	var error := get_viewport().get_texture().get_image().save_png(output_path)
	if error != OK:
		push_error("V85 still capture failed: %d" % error)
		get_tree().quit(1)
		return
	print("V85 captured ", output_path)
	get_tree().quit()
