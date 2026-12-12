extends "res://docs/design/art_trials/bamboo_v84_road_material/capture_all_routes_v84.gd"
## V84 shared material plus the bounded V85 north-contact color correction.

const NORTH_CONTACT_SHADER := preload("res://docs/design/art_trials/bamboo_v85_road_contact/north_contact_palette_v85.gdshader")
const WEST_CONTACT_SOURCE := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/west_road_contact_only_512x360.png")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	var contact := _find_west_contact(map)
	if contact == null:
		_fail("V85 north road contact missing after candidate installation")
		return false
	var correction := ShaderMaterial.new()
	correction.shader = NORTH_CONTACT_SHADER
	contact.material = correction
	print("V85 bounded north-contact palette correction mounted in Main host")
	return true


func _find_west_contact(map: Node2D) -> Sprite2D:
	if map == null:
		return null
	for child: Node in map.get_children():
		var sprite := child as Sprite2D
		if sprite != null and sprite.texture != null \
				and sprite.texture.resource_path == WEST_CONTACT_SOURCE.resource_path \
				and sprite.position.is_equal_approx(Vector2(518, 320)):
			return sprite
	return null
