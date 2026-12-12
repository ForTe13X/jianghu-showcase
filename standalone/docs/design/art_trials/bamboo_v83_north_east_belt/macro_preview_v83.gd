extends "res://docs/design/art_trials/bamboo_v82_cache_spur/macro_preview_v82.gd"
## V82 composition with the opt-in north-east forest belt.

const NORTH_EAST_BELT_V83 := preload("res://docs/design/art_trials/bamboo_v83_north_east_belt/north_east_belt_v83.tscn")


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V83 preview could not find BambooPass")
		return
	map.add_child(NORTH_EAST_BELT_V83.instantiate())
