extends "res://docs/design/art_trials/bamboo_v85_road_contact/macro_preview_v85.gd"
## Aligned native/full still capture of the opt-in V87 field contact.

const FIELD_CONTACT_V87 := preload("res://docs/design/art_trials/bamboo_v87_field_contact/field_contact_v87.tscn")

@export_file("*.png") var output_path := "res://docs/design/art_trials/bamboo_v87_field_contact/east_v87.png"


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V87 still could not find BambooPass")
		get_tree().quit(1)
		return
	map.add_child(FIELD_CONTACT_V87.instantiate())
	for frame in 5:
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var error := get_viewport().get_texture().get_image().save_png(output_path)
	if error != OK:
		push_error("V87 still capture failed: %d" % error)
		get_tree().quit(1)
		return
	print("V87 captured ", output_path)
	get_tree().quit()
