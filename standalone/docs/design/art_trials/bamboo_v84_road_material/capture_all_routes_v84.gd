extends "res://docs/design/art_trials/bamboo_v83_north_east_belt/capture_all_routes_v83.gd"
## Same Main-host ordinary-input itinerary with the opt-in V84 road material.

const ROAD_MATERIAL := preload("res://docs/design/art_trials/bamboo_v84_road_material/road_material_v84.tscn")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V84 Bamboo map missing after V83 installation")
		return false
	map.add_child(ROAD_MATERIAL.instantiate())
	return true
