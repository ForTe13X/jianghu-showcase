extends "res://docs/design/art_trials/bamboo_v80_farm_access/macro_preview_v80.gd"
## V80 composition with the opt-in cache-rock route connection.

const CACHE_SPUR_V82 := preload("res://docs/design/art_trials/bamboo_v82_cache_spur/cache_spur_v82.tscn")


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V82 preview could not find BambooPass")
		return
	map.add_child(CACHE_SPUR_V82.instantiate())
