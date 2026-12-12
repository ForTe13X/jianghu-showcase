@tool
extends Node2D
## Candidate-only PixelLab understory on four irregular, feathered terrain meshes.

const UNDERSTORY := preload("res://docs/design/art_trials/temple_v1_macro/temple_understory_256.png")

var _masses := [
	{"name": "WestForestGround", "alpha": 0.78, "points": PackedVector2Array([
		Vector2(-80, -80), Vector2(250, -80), Vector2(280, 170),
		Vector2(355, 280), Vector2(480, 262), Vector2(610, 300),
		Vector2(680, 440), Vector2(656, 735), Vector2(710, 844),
		Vector2(690, 1110), Vector2(584, 1230), Vector2(-80, 1230)])},
	{"name": "EastForestGround", "alpha": 0.82, "points": PackedVector2Array([
		Vector2(1320, -80), Vector2(2128, -80), Vector2(2128, 1230),
		Vector2(1460, 1230), Vector2(1415, 1080), Vector2(1382, 892),
		Vector2(1328, 764), Vector2(1380, 500), Vector2(1368, 300)])},
	{"name": "NorthForestGround", "alpha": 0.55, "points": PackedVector2Array([
		Vector2(800, -80), Vector2(1470, -80), Vector2(1400, 145),
		Vector2(1330, 260), Vector2(1150, 316), Vector2(920, 285),
		Vector2(842, 148)])},
	{"name": "SouthForestGround", "alpha": 0.70, "points": PackedVector2Array([
		Vector2(1060, 850), Vector2(1190, 790), Vector2(1420, 820),
		Vector2(1550, 1005), Vector2(1510, 1230), Vector2(1030, 1230),
		Vector2(990, 1060)])},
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
	var inset := clampf(56.0 / radius, 0.025, 0.22)
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point.lerp(center, inset))
	var triangles := Geometry2D.triangulate_polygon(inner)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var opaque := Color(1, 1, 1, opacity)
	var clear := Color(1, 1, 1, 0)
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
	layer.texture = UNDERSTORY
	layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	layer.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	layer.z_index = -11
	return layer


func _emit(builder: SurfaceTool, point: Vector2, color: Color) -> void:
	builder.set_color(color)
	builder.set_uv(point / 256.0)
	builder.add_vertex(Vector3(point.x, point.y, 0))
