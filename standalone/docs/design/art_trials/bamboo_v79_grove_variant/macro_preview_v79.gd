extends "res://docs/design/art_trials/bamboo_v78_south_ecology/macro_preview_v78.gd"
## Complete V78 preview with the V79 north forest extension instanced.

const NORTH_FOREST := preload("res://docs/design/art_trials/bamboo_v79_grove_variant/north_forest_extension_v79.tscn")


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V79 preview could not find BambooPass")
		return
	map.add_child(NORTH_FOREST.instantiate())
