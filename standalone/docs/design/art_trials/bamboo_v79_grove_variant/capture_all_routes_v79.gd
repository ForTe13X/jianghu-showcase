extends "res://docs/design/art_trials/bamboo_v78_south_ecology/capture_all_routes_v78.gd"
## Repeat the Main-host route with both V78 and V79 ecology blocks.

const NORTH_FOREST := preload("res://docs/design/art_trials/bamboo_v79_grove_variant/north_forest_extension_v79.tscn")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V79 Bamboo map missing after base installation")
		return false
	map.add_child(NORTH_FOREST.instantiate())
	return true
