extends RefCounted
## Candidate layered-mesh upper edge. Texture UVs stay in world space.

const GROUND_TEXTURE := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_moss_ground_tile_64.png")


static func install(map: Node2D) -> void:
	_add_skirt(map, "UpperMossSkirtWest", [
		Vector2(650, 393), Vector2(690, 403), Vector2(738, 409),
		Vector2(784, 417), Vector2(830, 405), Vector2(871, 400),
		Vector2(895, 392),
	])
	_add_skirt(map, "UpperMossSkirtEast", [
		Vector2(965, 393), Vector2(1000, 404), Vector2(1055, 413),
		Vector2(1115, 405), Vector2(1165, 420), Vector2(1225, 407),
		Vector2(1290, 413), Vector2(1340, 399), Vector2(1395, 408),
	])


static func _add_skirt(map: Node2D, name: String, lower_points: Array[Vector2]) -> void:
	var curve := Curve2D.new()
	curve.bake_interval = 4.0
	for index in lower_points.size():
		var before := lower_points[maxi(index - 1, 0)]
		var after := lower_points[mini(index + 1, lower_points.size() - 1)]
		var tangent := (after - before) / 6.0
		curve.add_point(lower_points[index], -tangent if index > 0 else Vector2.ZERO,
				tangent if index < lower_points.size() - 1 else Vector2.ZERO)
	var polygon := PackedVector2Array()
	polygon.append(Vector2(lower_points[0].x, 330))
	polygon.append(Vector2(lower_points[-1].x, 330))
	var baked := curve.get_baked_points()
	for index in range(baked.size() - 1, -1, -1):
		polygon.append(baked[index])
	var skirt := Polygon2D.new()
	skirt.name = name
	skirt.polygon = polygon
	skirt.uv = polygon
	skirt.texture = GROUND_TEXTURE
	skirt.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	skirt.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	skirt.z_index = -1
	map.add_child(skirt)
