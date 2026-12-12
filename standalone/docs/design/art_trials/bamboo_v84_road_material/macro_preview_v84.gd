extends "res://docs/design/art_trials/bamboo_v83_north_east_belt/macro_preview_v83.gd"
## V83 complete candidate with one PixelLab road material source across its Bézier ribbons.

const ROAD_MATERIAL := preload("res://docs/design/art_trials/bamboo_v84_road_material/road_material_v84.tscn")


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V84 preview could not find BambooPass")
		return
	map.add_child(ROAD_MATERIAL.instantiate())
