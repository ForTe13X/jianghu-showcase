extends "res://docs/design/art_trials/bamboo_v85_road_contact/macro_preview_v85.gd"
## Replaces only the repeated road swatch after V85 has mounted the candidate.

const IMAGEGEN_ROAD_MATERIAL := preload("res://docs/design/art_trials/bamboo_v87_imagegen_road/road_material_v87.tscn")


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V87 preview could not find BambooPass")
		return
	map.add_child(IMAGEGEN_ROAD_MATERIAL.instantiate())
