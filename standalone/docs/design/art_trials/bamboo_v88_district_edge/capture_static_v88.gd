extends "res://docs/design/art_trials/bamboo_v85_road_contact/macro_preview_v85.gd"
## Aligned native/full still capture of the opt-in V88 district edge.

const FIELD_CONTACT_V87 := preload("res://docs/design/art_trials/bamboo_v87_field_contact/field_contact_v87.tscn")
const DISTRICT_EDGE_V88 := preload("res://docs/design/art_trials/bamboo_v88_district_edge/district_edge_v88.tscn")

@export_file("*.png") var output_path := "res://docs/design/art_trials/bamboo_v88_district_edge/district_v88.png"


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V88 still could not find BambooPass")
		get_tree().quit(1)
		return
	map.add_child(FIELD_CONTACT_V87.instantiate())
	map.add_child(DISTRICT_EDGE_V88.instantiate())
	for frame in 5:
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var error := get_viewport().get_texture().get_image().save_png(output_path)
	if error != OK:
		push_error("V88 still capture failed: %d" % error)
		get_tree().quit(1)
		return
	print("V88 captured ", output_path)
	get_tree().quit()
