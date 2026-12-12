@tool
extends MeshInstance2D
## Candidate layered-mesh soil transition around the approved yard painting.

const SOIL: Texture2D = preload("res://docs/design/art_trials/escort_v1_macro/escort_flat_soil_32.png")
var _outline := PackedVector2Array([
	Vector2(600, 418), Vector2(635, 372), Vector2(737, 348),
	Vector2(846, 359), Vector2(947, 335), Vector2(1068, 350),
	Vector2(1192, 340), Vector2(1322, 352), Vector2(1415, 391),
	Vector2(1440, 480), Vector2(1422, 590), Vector2(1440, 672),
	Vector2(1405, 758), Vector2(1320, 806), Vector2(1180, 811),
	Vector2(1080, 828), Vector2(939, 812), Vector2(800, 825),
	Vector2(667, 795), Vector2(616, 724), Vector2(628, 620),
	Vector2(601, 528),
])


func _ready() -> void:
	texture = SOIL
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	z_index = -10
	mesh = _build_mesh()


func _build_mesh() -> ArrayMesh:
	var curve := Curve2D.new()
	curve.bake_interval = 9.0
	for index in _outline.size():
		var tangent := (_outline[(index + 1) % _outline.size()] -
			_outline[(index - 1 + _outline.size()) % _outline.size()]) * 0.11
		curve.add_point(_outline[index], -tangent, tangent)
	var first_tangent := (_outline[1] - _outline[_outline.size() - 1]) * 0.11
	curve.add_point(_outline[0], -first_tangent, first_tangent)
	var outer := curve.get_baked_points()
	if outer.size() > 1 and outer[0].distance_to(outer[-1]) < 0.1:
		outer.remove_at(outer.size() - 1)
	var center := Vector2.ZERO
	for point in outer:
		center += point
	center /= float(outer.size())
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point.lerp(center, 0.065))
	var indices := Geometry2D.triangulate_polygon(inner)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var opaque := Color(0.95, 0.91, 0.82, 0.96)
	var clear := Color(opaque.r, opaque.g, opaque.b, 0.0)
	for index in range(0, indices.size(), 3):
		_emit(builder, inner[indices[index]], opaque)
		_emit(builder, inner[indices[index + 1]], opaque)
		_emit(builder, inner[indices[index + 2]], opaque)
	for index in outer.size():
		var next := (index + 1) % outer.size()
		_emit(builder, outer[index], clear)
		_emit(builder, inner[index], opaque)
		_emit(builder, inner[next], opaque)
		_emit(builder, outer[index], clear)
		_emit(builder, inner[next], opaque)
		_emit(builder, outer[next], clear)
	return builder.commit()


func _emit(builder: SurfaceTool, point: Vector2, color: Color) -> void:
	builder.set_color(color)
	builder.set_uv(point / 32.0)
	builder.add_vertex(Vector3(point.x, point.y, 0))
