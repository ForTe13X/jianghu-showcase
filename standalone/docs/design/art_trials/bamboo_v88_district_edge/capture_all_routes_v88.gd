extends "res://docs/design/art_trials/bamboo_v87_field_contact/capture_all_routes_v87.gd"
## V87 assembled candidate plus two local district blocker contours.

const DISTRICT_EDGE_V88 := preload("res://docs/design/art_trials/bamboo_v88_district_edge/district_edge_v88.tscn")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V88 Bamboo map missing after V87 installation")
		return false
	map.add_child(DISTRICT_EDGE_V88.instantiate())
	for name in ["Base_01", "Base_02"]:
		var body := map.get_node_or_null("DistrictBlockers/" + name) as StaticBody2D
		if body == null or body.get_child_count() != 1:
			_fail("V88 district body did not apply: " + name)
			return false
		var collision := body.get_child(0) as CollisionShape2D
		if collision == null or not (collision.shape is ConvexPolygonShape2D):
			_fail("V88 district contour did not apply: " + name)
			return false
	return true
