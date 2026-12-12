extends "res://docs/design/art_trials/bamboo_v80_farm_access/capture_east_cache_v80.gd"
## Repeat the canonical hidden-cache action with the opt-in V82 visual spur.

const CACHE_SPUR_V82 := preload("res://docs/design/art_trials/bamboo_v82_cache_spur/cache_spur_v82.tscn")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V82 Bamboo map missing after V80 installation")
		return false
	map.add_child(CACHE_SPUR_V82.instantiate())
	return true
