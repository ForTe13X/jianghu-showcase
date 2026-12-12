@tool
extends Node2D
## Candidate-only macro land use and approach corridors for Escort Yard.

const SOIL: Texture2D = preload("res://docs/design/art_trials/escort_v1_macro/escort_outside_ground_256.png")
@export var zone_texture: Texture2D = SOIL
@export var road_texture: Texture2D = SOIL
@export var zone_uv_size := 256.0
@export var road_uv_size := 256.0
var _uv_size := 256.0

var _zones := [
	{"name": "NorthwestShelterbelt", "color": Color(0.42, 0.58, 0.37, 0.86), "points": PackedVector2Array([
		Vector2(-64, -64), Vector2(710, -64), Vector2(716, 154), Vector2(624, 295),
		Vector2(698, 391), Vector2(638, 550), Vector2(520, 626), Vector2(307, 601),
		Vector2(184, 682), Vector2(-64, 645)])},
	{"name": "NortheastCrops", "color": Color(0.77, 0.76, 0.50, 0.82), "points": PackedVector2Array([
		Vector2(1325, -64), Vector2(2112, -64), Vector2(2112, 716), Vector2(1870, 665),
		Vector2(1714, 715), Vector2(1560, 650), Vector2(1400, 701), Vector2(1340, 522),
		Vector2(1390, 310), Vector2(1315, 185)])},
	{"name": "SouthwestScrub", "color": Color(0.50, 0.62, 0.40, 0.76), "points": PackedVector2Array([
		Vector2(-64, 625), Vector2(225, 585), Vector2(385, 684), Vector2(562, 658),
		Vector2(686, 785), Vector2(665, 930), Vector2(768, 1216), Vector2(-64, 1216)])},
	{"name": "SoutheastFields", "color": Color(0.70, 0.69, 0.43, 0.78), "points": PackedVector2Array([
		Vector2(1480, 675), Vector2(1652, 738), Vector2(1840, 677), Vector2(2112, 708),
		Vector2(2112, 1216), Vector2(1430, 1216), Vector2(1350, 1042), Vector2(1420, 871)])},
]


func _ready() -> void:
	if get_child_count() > 0:
		return
	for definition in _zones:
		var outline := _smoothed(definition["points"] as PackedVector2Array)
		var zone := _make_zone(outline, definition["color"] as Color)
		zone.name = String(definition["name"])
		add_child(zone)
		if Engine.is_editor_hint():
			zone.owner = self
	var west := _make_road(west_route(), 35.0, 55.0)
	west.name = "WestSearchCorridor"
	add_child(west)
	var east := _make_road(east_route(), 31.0, 52.0)
	east.name = "EastMilestoneCorridor"
	add_child(east)
	if Engine.is_editor_hint():
		west.owner = self
		east.owner = self


static func west_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1034, 830), Vector2.ZERO, Vector2(-65, 22))
	curve.add_point(Vector2(790, 855), Vector2(88, -8), Vector2(-102, 0))
	curve.add_point(Vector2(505, 850), Vector2(100, 0), Vector2.ZERO)
	return curve


static func east_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1065, 874), Vector2.ZERO, Vector2(92, 18))
	curve.add_point(Vector2(1400, 840), Vector2(-106, 26), Vector2(104, -53))
	curve.add_point(Vector2(1510, 548), Vector2(-35, 116), Vector2(18, -105))
	curve.add_point(Vector2(1530, 258), Vector2(-12, 94), Vector2.ZERO)
	return curve


func _smoothed(vertices: PackedVector2Array) -> PackedVector2Array:
	var curve := Curve2D.new()
	curve.bake_interval = 12.0
	var count := vertices.size()
	for index in count:
		var tangent := (vertices[(index + 1) % count] - vertices[(index - 1 + count) % count]) * 0.12
		curve.add_point(vertices[index], -tangent, tangent)
	var first_tangent := (vertices[1] - vertices[count - 1]) * 0.12
	curve.add_point(vertices[0], -first_tangent, first_tangent)
	var baked := curve.get_baked_points()
	if baked.size() > 1 and baked[0].distance_to(baked[-1]) < 0.1:
		baked.remove_at(baked.size() - 1)
	return baked


func _make_zone(outer: PackedVector2Array, tint: Color) -> MeshInstance2D:
	_uv_size = zone_uv_size
	var center := Vector2.ZERO
	for point in outer:
		center += point
	center /= float(outer.size())
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point.lerp(center, 0.11))
	var indices := Geometry2D.triangulate_polygon(inner)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(0, indices.size(), 3):
		_emit(builder, inner[indices[index]], tint)
		_emit(builder, inner[indices[index + 1]], tint)
		_emit(builder, inner[indices[index + 2]], tint)
	var clear := Color(tint.r, tint.g, tint.b, 0.0)
	for index in outer.size():
		var next := (index + 1) % outer.size()
		_emit(builder, outer[index], clear)
		_emit(builder, inner[index], tint)
		_emit(builder, inner[next], tint)
		_emit(builder, outer[index], clear)
		_emit(builder, inner[next], tint)
		_emit(builder, outer[next], clear)
	var zone := MeshInstance2D.new()
	zone.mesh = builder.commit()
	zone.texture = zone_texture
	zone.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	zone.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	zone.z_index = -10
	return zone


func _make_road(curve: Curve2D, core_width: float, outer_width: float) -> MeshInstance2D:
	_uv_size = road_uv_size
	var points := curve.get_baked_points()
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var offsets := [-outer_width, -core_width, core_width, outer_width]
	var alphas := [0.0, 0.95, 0.95, 0.0]
	for index in range(points.size() - 1):
		var a := points[index]
		var b := points[index + 1]
		var tangent := (b - a).normalized()
		var normal := Vector2(-tangent.y, tangent.x)
		for band in range(3):
			var a0: Vector2 = a + normal * offsets[band]
			var a1: Vector2 = a + normal * offsets[band + 1]
			var b0: Vector2 = b + normal * offsets[band]
			var b1: Vector2 = b + normal * offsets[band + 1]
			_emit(builder, a0, Color(0.93, 0.75, 0.57, alphas[band]))
			_emit(builder, b0, Color(0.93, 0.75, 0.57, alphas[band]))
			_emit(builder, b1, Color(0.93, 0.75, 0.57, alphas[band + 1]))
			_emit(builder, a0, Color(0.93, 0.75, 0.57, alphas[band]))
			_emit(builder, b1, Color(0.93, 0.75, 0.57, alphas[band + 1]))
			_emit(builder, a1, Color(0.93, 0.75, 0.57, alphas[band + 1]))
	var road := MeshInstance2D.new()
	road.mesh = builder.commit()
	road.texture = road_texture
	road.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	road.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	road.z_index = -9
	return road


func _emit(builder: SurfaceTool, point: Vector2, color: Color) -> void:
	builder.set_color(color)
	builder.set_uv(point / _uv_size)
	builder.add_vertex(Vector3(point.x, point.y, 0))
