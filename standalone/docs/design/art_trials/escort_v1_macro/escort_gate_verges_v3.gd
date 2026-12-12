extends Node2D
## Candidate-only broad roadside ownership beneath the gate extension.

const SOIL := preload("res://docs/design/art_trials/escort_v1_macro/escort_outside_ground_256.png")
var _outlines := [
	PackedVector2Array([Vector2(680, 726), Vector2(920, 742), Vector2(948, 842),
		Vector2(1000, 1130), Vector2(702, 1230), Vector2(610, 996)]),
	PackedVector2Array([Vector2(1120, 746), Vector2(1396, 722), Vector2(1490, 942),
		Vector2(1450, 1230), Vector2(1076, 1230), Vector2(1080, 916)]),
]


func _ready() -> void:
	for index in _outlines.size():
		var outline := _smooth_closed(_outlines[index])
		var layer := _make_layer(outline)
		layer.name = "GateVerge%s" % index
		add_child(layer)


func _smooth_closed(vertices: PackedVector2Array) -> PackedVector2Array:
	var curve := Curve2D.new()
	curve.bake_interval = 12.0
	for index in vertices.size():
		var tangent := (vertices[(index + 1) % vertices.size()]
			- vertices[(index - 1 + vertices.size()) % vertices.size()]) * 0.14
		curve.add_point(vertices[index], -tangent, tangent)
	var tangent := (vertices[1] - vertices[-1]) * 0.14
	curve.add_point(vertices[0], -tangent, tangent)
	var baked := curve.get_baked_points()
	if baked.size() > 1 and baked[0].distance_to(baked[-1]) < 0.1:
		baked.remove_at(baked.size() - 1)
	return baked


func _make_layer(outer: PackedVector2Array) -> MeshInstance2D:
	var center := Vector2.ZERO
	for point in outer:
		center += point
	center /= float(outer.size())
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point.lerp(center, 0.16))
	var triangles := Geometry2D.triangulate_polygon(inner)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var solid := Color(0.62, 0.69, 0.55, 0.82)
	var clear := Color(solid.r, solid.g, solid.b, 0.0)
	for index in range(0, triangles.size(), 3):
		_emit(builder, inner[triangles[index]], solid)
		_emit(builder, inner[triangles[index + 1]], solid)
		_emit(builder, inner[triangles[index + 2]], solid)
	for index in outer.size():
		var next := (index + 1) % outer.size()
		_emit(builder, outer[index], clear)
		_emit(builder, inner[index], solid)
		_emit(builder, inner[next], solid)
		_emit(builder, outer[index], clear)
		_emit(builder, inner[next], solid)
		_emit(builder, outer[next], clear)
	var layer := MeshInstance2D.new()
	layer.mesh = builder.commit()
	layer.texture = SOIL
	layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	layer.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	layer.z_index = -10
	return layer


func _emit(builder: SurfaceTool, point: Vector2, color: Color) -> void:
	builder.set_color(color)
	builder.set_uv(point / 256.0)
	builder.add_vertex(Vector3(point.x, point.y, 0))
