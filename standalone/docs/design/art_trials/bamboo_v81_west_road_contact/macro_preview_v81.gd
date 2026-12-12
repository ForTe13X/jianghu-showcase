extends "res://docs/design/art_trials/bamboo_v80_farm_access/macro_preview_v80.gd"
## V80 composition plus a west road material/width contact trial.

const WEST_ROAD_V81_SCENE := preload("res://docs/design/art_trials/bamboo_v81_west_road_contact/west_road_contact_v81.tscn")


func _ready() -> void:
	super._ready()
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		push_error("V81 preview could not find BambooPass")
		return
	map.add_child(WEST_ROAD_V81_SCENE.instantiate())
