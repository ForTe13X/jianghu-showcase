extends "res://docs/design/art_trials/bamboo_v67_shared_ground/shared_ground_preview_v67.gd"
## V77 composition with one extra instanced, southern ecology block.

const SOUTH_ECOLOGY := preload("res://docs/design/art_trials/bamboo_v78_south_ecology/south_ecology_v78.tscn")


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V78 preview could not find BambooPass")
		return
	map.add_child(SOUTH_ECOLOGY.instantiate())
