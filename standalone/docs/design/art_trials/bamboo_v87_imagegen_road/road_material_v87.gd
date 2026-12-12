extends Node2D
## Opt-in ImageGen road swatch trial; uses existing ribbon meshes and collision.

const V84_ROAD := preload("res://docs/design/art_trials/bamboo_v84_road_material/road_reference_edit_64.png")
const IMAGEGEN_ROAD := preload("res://docs/design/art_trials/bamboo_v87_imagegen_road/imagegen_road_64.png")


func _ready() -> void:
	var map := get_parent() as Node2D
	if map == null:
		push_error("V87 road material requires a BambooPass parent")
		return
	var changed := _replace_road_material(map)
	if changed != 8:
		push_error("V87 expected eight V84 route ribbons; found %d" % changed)
	print("V87 ImageGen road swatch on ", changed, " candidate ribbons")


func _replace_road_material(node: Node) -> int:
	var count := 0
	if node is MeshInstance2D:
		var surface := node as MeshInstance2D
		if surface.texture != null and surface.texture.resource_path == V84_ROAD.resource_path:
			surface.texture = IMAGEGEN_ROAD
			count += 1
	for child: Node in node.get_children():
		if child != self:
			count += _replace_road_material(child)
	return count
