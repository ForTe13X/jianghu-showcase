extends "res://docs/design/art_trials/bamboo_v80_farm_access/capture_all_routes_v80.gd"
## Full Main-host itinerary with both the V82 cache spur and V83 forest belt.

const CACHE_SPUR_V82 := preload("res://docs/design/art_trials/bamboo_v82_cache_spur/cache_spur_v82.tscn")
const NORTH_EAST_BELT_V83 := preload("res://docs/design/art_trials/bamboo_v83_north_east_belt/north_east_belt_v83.tscn")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V83 Bamboo map missing after V80 installation")
		return false
	map.add_child(CACHE_SPUR_V82.instantiate())
	map.add_child(NORTH_EAST_BELT_V83.instantiate())
	return true
