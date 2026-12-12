@tool
extends Node2D
## Opt-in, nonblocking forest-floor patches. Geometry follows the existing
## layered-mesh woodland language while keeping the painted site unobscured.

const MEADOW := preload("res://docs/design/art_trials/temple_v1_macro/temple_forest_meadow_imagegen_v21.png")

var _masses := [
	{"name": "WestWoodlandMeadow", "alpha": 0.64, "points": PackedVector2Array([
		Vector2(-80, 180), Vector2(300, 155), Vector2(445, 230),
		Vector2(595, 330), Vector2(672, 470), Vector2(746, 574),
		Vector2(825, 695), Vector2(805, 830), Vector2(737, 965),
		Vector2(680, 1230), Vector2(-80, 1230)])},
	{"name": "EastWoodlandMeadow", "alpha": 0.59, "points": PackedVector2Array([
		Vector2(1530, 140), Vector2(2128, 150), Vector2(2128, 1230),
		Vector2(1450, 1230), Vector2(1390, 1050), Vector2(1300, 875),
		Vector2(1320, 715), Vector2(1350, 520), Vector2(1425, 310)])},
	{"name": "NorthWoodlandMeadow", "alpha": 0.37, "points": PackedVector2Array([
		Vector2(470, -80), Vector2(1620, -80), Vector2(1525, 185),
		Vector2(1375, 280), Vector2(1040, 305), Vector2(720, 280),
		Vector2(570, 170)])},
	{"name": "SouthWestShoulder", "alpha": 0.43, "points": PackedVector2Array([
		Vector2(445, 820), Vector2(675, 765), Vector2(817, 850),
		Vector2(860, 990), Vector2(830, 1230), Vector2(375, 1230)])},
	{"name": "SouthEastShoulder", "alpha": 0.43, "points": PackedVector2Array([
		Vector2(1165, 845), Vector2(1390, 780), Vector2(1625, 875),
		Vector2(1685, 1230), Vector2(1200, 1230), Vector2(1130, 1010)])},
]


func _ready() -> void:
	if get_child_count() > 0:
		return
	for mass in _masses:
		var outline := _smooth_closed(mass["points"] as PackedVector2Array)
		var layer := _make_layer(outline, float(mass["alpha"]))
		layer.name = String(mass["name"])
		add_child(layer)
		if Engine.is_editor_hint():
			layer.owner = self


func _smooth_closed(vertices: PackedVector2Array) -> PackedVector2Array:
	var curve := Curve2D.new()
	curve.bake_interval = 12.0
	var count := vertices.size()
	for index in count:
		var previous := vertices[(index - 1 + count) % count]
		var next := vertices[(index + 1) % count]
		var tangent := (next - previous) * 0.14
		curve.add_point(vertices[index], -tangent, tangent)
	var first_tangent := (vertices[1] - vertices[count - 1]) * 0.14
	curve.add_point(vertices[0], -first_tangent, first_tangent)
	var baked := curve.get_baked_points()
	if baked.size() > 1 and baked[0].distance_to(baked[-1]) < 0.1:
		baked.remove_at(baked.size() - 1)
	return baked


func _make_layer(outer: PackedVector2Array, opacity: float) -> MeshInstance2D:
	var center := Vector2.ZERO
	for point in outer:
		center += point
	center /= float(outer.size())
	var radius := 0.0
	for point in outer:
		radius = maxf(radius, point.distance_to(center))
	var inset := clampf(80.0 / radius, 0.025, 0.22)
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point.lerp(center, inset))
	var triangles := Geometry2D.triangulate_polygon(inner)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var opaque := Color(0.79, 0.77, 0.71, opacity)
	var clear := Color(0.79, 0.77, 0.71, 0.0)
	for index in range(0, triangles.size(), 3):
		_emit(builder, inner[triangles[index]], opaque)
		_emit(builder, inner[triangles[index + 1]], opaque)
		_emit(builder, inner[triangles[index + 2]], opaque)
	for index in outer.size():
		var next := (index + 1) % outer.size()
		_emit(builder, outer[index], clear)
		_emit(builder, inner[index], opaque)
		_emit(builder, inner[next], opaque)
		_emit(builder, outer[index], clear)
		_emit(builder, inner[next], opaque)
		_emit(builder, outer[next], clear)
	var layer := MeshInstance2D.new()
	layer.mesh = builder.commit()
	layer.texture = MEADOW
	layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	layer.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	return layer


func _emit(builder: SurfaceTool, point: Vector2, color: Color) -> void:
	builder.set_color(color)
	builder.set_uv(point / 1254.0)
	builder.add_vertex(Vector3(point.x, point.y, 0))
