extends RefCounted
## Candidate macro ground ownership linking the district and northeast field.

const FOREST_TEXTURE := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_dense_understory_ground_32.png")


static func install(map: Node2D) -> Dictionary:
	var points: Array[Vector2] = [
		Vector2(1265, 391), Vector2(1345, 385), Vector2(1415, 386),
		Vector2(1490, 402), Vector2(1570, 431), Vector2(1640, 466),
		Vector2(1670, 492), Vector2(1650, 517), Vector2(1590, 531),
		Vector2(1510, 535), Vector2(1430, 528), Vector2(1360, 533),
		Vector2(1280, 528),
	]
	var curve := Curve2D.new()
	curve.bake_interval = 4.0
	for index in points.size():
		var before := points[(index - 1 + points.size()) % points.size()]
		var after := points[(index + 1) % points.size()]
		var tangent := (after - before) / 6.0
		curve.add_point(points[index], -tangent, tangent)
	curve.add_point(points[0], Vector2.ZERO, Vector2.ZERO)
	var polygon := curve.get_baked_points()
	var floor := Polygon2D.new()
	floor.name = "ConnectedEastForestFloorV66"
	floor.polygon = polygon
	floor.uv = polygon
	floor.texture = FOREST_TEXTURE
	floor.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	floor.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	floor.modulate = Color(0.78, 0.94, 0.78, 0.55)
	floor.z_index = -1
	map.add_child(floor)
	return {"name": floor.name, "control_points": points.size(), "polygon_points": polygon.size()}
