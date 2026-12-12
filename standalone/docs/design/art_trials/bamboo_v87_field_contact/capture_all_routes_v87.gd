extends "res://docs/design/art_trials/bamboo_v85_road_contact/capture_all_routes_v85.gd"
## V85 assembled candidate plus one east-field layout correction.

const FIELD_CONTACT_V87 := preload("res://docs/design/art_trials/bamboo_v87_field_contact/field_contact_v87.tscn")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V87 Bamboo map missing after V85 installation")
		return false
	map.add_child(FIELD_CONTACT_V87.instantiate())
	var field := map.get_node_or_null("Props/_TextureRect_10") as Node2D
	if field == null or field.position.distance_to(Vector2(1774, 494.56)) > 0.1:
		_fail("V87 field correction did not apply")
		return false
	return true
