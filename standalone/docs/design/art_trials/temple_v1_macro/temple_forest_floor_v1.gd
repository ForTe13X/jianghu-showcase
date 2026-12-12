extends RefCounted
## Candidate-only broad forest material masses, below roads and rooted props.

const WOODLAND := preload("res://docs/design/art_trials/temple_v1_macro/temple_woodland_ground_256.png")


static func install(map: Node2D) -> Dictionary:
	var report := {}
	var regions := [
		{"name": "WestForestMass", "alpha": 0.50, "points": PackedVector2Array([
			Vector2(-80, -80), Vector2(245, -80), Vector2(260, 125), Vector2(210, 330),
			Vector2(250, 525), Vector2(205, 760), Vector2(288, 972), Vector2(220, 1232), Vector2(-80, 1232)])},
		{"name": "EastForestMass", "alpha": 0.48, "points": PackedVector2Array([
			Vector2(1815, -80), Vector2(2128, -80), Vector2(2128, 1232), Vector2(1850, 1232),
			Vector2(1810, 1000), Vector2(1860, 770), Vector2(1775, 560), Vector2(1840, 330)])},
		{"name": "SouthForestMass", "alpha": 0.38, "points": PackedVector2Array([
			Vector2(1090, 1010), Vector2(1240, 890), Vector2(1430, 915), Vector2(1510, 1060),
			Vector2(1490, 1232), Vector2(1020, 1232)])},
		{"name": "NorthForestMass", "alpha": 0.32, "points": PackedVector2Array([
			Vector2(930, -80), Vector2(1420, -80), Vector2(1390, 220), Vector2(1260, 335),
			Vector2(1050, 310), Vector2(910, 210)])},
	]
	for region in regions:
		var outer := _smooth_closed(region["points"] as PackedVector2Array)
		var layer := _mesh_layer(outer, float(region["alpha"]), 54.0)
		layer.name = String(region["name"])
		map.add_child(layer)
		report[layer.name] = {"boundary_samples": outer.size(), "alpha": region["alpha"]}
	return report


static func _smooth_closed(vertices: PackedVector2Array) -> PackedVector2Array:
	var curve := Curve2D.new()
	curve.bake_interval = 12.0
	var count := vertices.size()
	for index in count:
		var previous := vertices[(index - 1 + count) % count]
		var next := vertices[(index + 1) % count]
		var tangent := (next - previous) * 0.16
		curve.add_point(vertices[index], -tangent, tangent)
	var first_tangent := (vertices[1] - vertices[count - 1]) * 0.16
	curve.add_point(vertices[0], -first_tangent, first_tangent)
	var baked := curve.get_baked_points()
	if baked.size() > 1 and baked[0].distance_to(baked[-1]) < 0.1:
		baked.remove_at(baked.size() - 1)
	return baked


static func _mesh_layer(outer: PackedVector2Array, opacity: float, feather: float) -> MeshInstance2D:
	var center := Vector2.ZERO
	for point in outer:
		center += point
	center /= float(outer.size())
	var radius := 0.0
	for point in outer:
		radius = maxf(radius, point.distance_to(center))
	var inset := clampf(feather / radius, 0.025, 0.25)
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point.lerp(center, inset))
	var triangles := Geometry2D.triangulate_polygon(inner)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var color := Color(0.50, 0.62, 0.52, opacity)
	for index in range(0, triangles.size(), 3):
		_emit(builder, inner[triangles[index]], color)
		_emit(builder, inner[triangles[index + 1]], color)
		_emit(builder, inner[triangles[index + 2]], color)
	for index in outer.size():
		var next := (index + 1) % outer.size()
		var clear := Color(color.r, color.g, color.b, 0)
		_emit(builder, outer[index], clear)
		_emit(builder, inner[index], color)
		_emit(builder, inner[next], color)
		_emit(builder, outer[index], clear)
		_emit(builder, inner[next], color)
		_emit(builder, outer[next], clear)
	var layer := MeshInstance2D.new()
	layer.mesh = builder.commit()
	layer.texture = WOODLAND
	layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	layer.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	layer.z_index = -11
	return layer


static func _emit(builder: SurfaceTool, point: Vector2, color: Color) -> void:
	builder.set_color(color)
	builder.set_uv(point / 256.0)
	builder.add_vertex(Vector3(point.x, point.y, 0))
