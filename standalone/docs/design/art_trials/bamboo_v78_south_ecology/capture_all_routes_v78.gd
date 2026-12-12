extends "res://docs/design/art_trials/bamboo_v68_east_forest/capture_bamboo_all_routes_v68.gd"
## Repeat the V77 Main-host itinerary with the V78 ecology block mounted.

const SOUTH_ECOLOGY := preload("res://docs/design/art_trials/bamboo_v78_south_ecology/south_ecology_v78.tscn")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V78 Bamboo map missing after base installation")
		return false
	map.add_child(SOUTH_ECOLOGY.instantiate())
	return true
