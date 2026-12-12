extends Node2D
## Candidate-only PixelLab road material swap; existing geometry and collision stay in place.

const OLD_ROAD := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_bezier_road_texture_64.png")
const DISTRICT_ROAD := preload("res://docs/design/art_trials/bamboo_v84_road_material/road_reference_edit_64.png")


func _ready() -> void:
	var map := get_parent() as Node2D
	if map == null:
		push_error("V84 road material requires a BambooPass parent")
		return
	var changed := _replace_road_material(map)
	if changed < 8:
		push_error("V84 expected at least eight existing route ribbons; found %d" % changed)
	print("V84 PixelLab shared road material on ", changed, " existing ribbons")


func _replace_road_material(node: Node) -> int:
	var count := 0
	if node is MeshInstance2D:
		var surface := node as MeshInstance2D
		if surface.texture != null and surface.texture.resource_path == OLD_ROAD.resource_path:
			surface.texture = DISTRICT_ROAD
			count += 1
	for child: Node in node.get_children():
		if child != self:
			count += _replace_road_material(child)
	return count
