extends "res://docs/design/art_trials/bamboo_v79_grove_variant/macro_preview_v79.gd"
## Complete V79 preview with the V80 farmstead access scene.

const FARM_ACCESS := preload("res://docs/design/art_trials/bamboo_v80_farm_access/farmstead_access_v80.tscn")


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V80 preview could not find BambooPass")
		return
	map.add_child(FARM_ACCESS.instantiate())
