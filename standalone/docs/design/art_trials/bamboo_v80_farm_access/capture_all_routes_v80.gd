extends "res://docs/design/art_trials/bamboo_v79_grove_variant/capture_all_routes_v79.gd"
## Full ordinary-input itinerary on the final V79 north forest and V80 farm access.

const FARM_ACCESS_V80 := preload("res://docs/design/art_trials/bamboo_v80_farm_access/farmstead_access_v80.tscn")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V80 Bamboo map missing after base installation")
		return false
	map.add_child(FARM_ACCESS_V80.instantiate())
	return true
