@tool
extends MeshInstance2D
## Single native PixelLab stone apron with a curved, transparent perimeter.

const APRON := preload("res://docs/design/art_trials/temple_v1_macro/temple_courtyard_apron_256x128.png")
const SIZE := Vector2(256, 128)

var _control_points := PackedVector2Array([
	Vector2(0, 39), Vector2(16, 13), Vector2(64, 3),
	Vector2(142, 0), Vector2(208, 11), Vector2(256, 35),
	Vector2(252, 98), Vector2(216, 121), Vector2(146, 128),
	Vector2(73, 125), Vector2(17, 108), Vector2(0, 85),
])


func _ready() -> void:
	texture = APRON
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	if mesh == null:
		mesh = _build_mesh()


func _build_mesh() -> ArrayMesh:
	var curve := Curve2D.new()
	curve.bake_interval = 8.0
	for index in _control_points.size():
		var previous := _control_points[(index - 1 + _control_points.size()) % _control_points.size()]
		var next := _control_points[(index + 1) % _control_points.size()]
		var tangent := (next - previous) * 0.12
		curve.add_point(_control_points[index], -tangent, tangent)
	var first_tangent := (_control_points[1] - _control_points[-1]) * 0.12
	curve.add_point(_control_points[0], -first_tangent, first_tangent)
	var outer := curve.get_baked_points()
	if outer.size() > 1 and outer[0].distance_to(outer[-1]) < 0.1:
		outer.remove_at(outer.size() - 1)
	var center := Vector2.ZERO
	for point in outer:
		center += point
	center /= float(outer.size())
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point.lerp(center, 0.16))
	var indices := Geometry2D.triangulate_polygon(inner)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(0, indices.size(), 3):
		_emit(builder, inner[indices[index]], 1.0)
		_emit(builder, inner[indices[index + 1]], 1.0)
		_emit(builder, inner[indices[index + 2]], 1.0)
	for index in outer.size():
		var next := (index + 1) % outer.size()
		_emit(builder, outer[index], 0.0)
		_emit(builder, inner[index], 1.0)
		_emit(builder, inner[next], 1.0)
		_emit(builder, outer[index], 0.0)
		_emit(builder, inner[next], 1.0)
		_emit(builder, outer[next], 0.0)
	return builder.commit() as ArrayMesh


func _emit(builder: SurfaceTool, point: Vector2, opacity: float) -> void:
	builder.set_color(Color(1, 1, 1, opacity))
	builder.set_uv(point / SIZE)
	builder.add_vertex(Vector3(point.x, point.y, 0))
