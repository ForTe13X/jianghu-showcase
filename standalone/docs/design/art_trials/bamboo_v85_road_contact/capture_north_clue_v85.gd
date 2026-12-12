extends "res://docs/design/art_trials/bamboo_v83_north_east_belt/capture_north_clue_v83.gd"
## Exact north-clue E receipt and V85 art remount in the normal Main host.

const ROAD_MATERIAL := preload("res://docs/design/art_trials/bamboo_v84_road_material/road_material_v84.tscn")
const NORTH_CONTACT_SHADER := preload("res://docs/design/art_trials/bamboo_v85_road_contact/north_contact_palette_v85.gdshader")
const WEST_CONTACT_SOURCE := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/west_road_contact_only_512x360.png")


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V85 Bamboo map missing after V83 clue stack")
		return false
	map.add_child(ROAD_MATERIAL.instantiate())
	var contact := _find_west_contact(map)
	if contact == null:
		_fail("V85 north road contact missing in clue stack")
		return false
	var correction := ShaderMaterial.new()
	correction.shader = NORTH_CONTACT_SHADER
	contact.material = correction
	print("V85 material and north contact mounted in focused clue route")
	return true


func _find_west_contact(map: Node2D) -> Sprite2D:
	for child: Node in map.get_children():
		var sprite := child as Sprite2D
		if sprite != null and sprite.texture != null \
				and sprite.texture.resource_path == WEST_CONTACT_SOURCE.resource_path \
				and sprite.position.is_equal_approx(Vector2(518, 320)):
			return sprite
	return null
