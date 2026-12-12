@tool
extends Node2D
## Candidate-only lower/upper shelf contract. Catalog actions and canonical RNG stay in Main.

const LOWER_ROCK := Color("#435560")
const UPPER_ROCK := Color("#3a6378")
const CELL := 32

var _lower_walkable: PackedVector2Array
var _upper_walkable: PackedVector2Array


func _ready() -> void:
	if get_child_count() > 0:
		return
	_add_shelf("LowerShelfShadow", PackedVector2Array([
		Vector2(320, 780), Vector2(540, 748), Vector2(800, 764), Vector2(1000, 770),
		Vector2(1190, 730), Vector2(1400, 785), Vector2(1530, 926),
		Vector2(1550, 1152), Vector2(930, 1152), Vector2(910, 1030),
		Vector2(690, 977), Vector2(400, 953), Vector2(300, 900)]),
		Color("#1a2c39"), -12)
	_lower_walkable = lower_shelf_polygon()
	_add_shelf("LowerShelfFace", _lower_walkable, LOWER_ROCK, -11)
	_add_shelf("UpperLedgeShadow", PackedVector2Array([
		Vector2(1280, 559), Vector2(1350, 536), Vector2(1400, 491),
		Vector2(1455, 340), Vector2(1490, 190), Vector2(1590, 152),
		Vector2(1700, 265), Vector2(1680, 400), Vector2(1530, 535),
		Vector2(1390, 610)]), Color("#142d3b"), -12)
	_upper_walkable = upper_ledge_polygon()
	_add_shelf("UpperLedgeFace", _upper_walkable, UPPER_ROCK, -11)
	for definition in [
		{"name": "SouthLowerRoute", "curve": south_route(), "width": 37.0, "color": Color("#8499a0")},
		{"name": "WestOuterSteps", "curve": west_route(), "width": 35.0, "color": Color("#899ba0")},
		{"name": "EastCreviceRoute", "curve": crevice_route(), "width": 33.0, "color": Color("#869ba2")},
		{"name": "EastUpperLedge", "curve": upper_route(), "width": 36.0, "color": Color("#78b7c5")},
	]:
		var ribbon := _make_ribbon(definition["curve"] as Curve2D,
			float(definition["width"]), definition["color"] as Color)
		ribbon.name = String(definition["name"])
		ribbon.z_index = -10
		add_child(ribbon)
		if Engine.is_editor_hint():
			ribbon.owner = self
	_add_void_collision()


static func lower_shelf_polygon() -> PackedVector2Array:
	return PackedVector2Array([
		Vector2(342, 786), Vector2(548, 764), Vector2(810, 780), Vector2(1005, 784),
		Vector2(1190, 749), Vector2(1380, 801), Vector2(1500, 930),
		Vector2(1500, 1152), Vector2(973, 1152), Vector2(955, 1020),
		Vector2(704, 954), Vector2(430, 933), Vector2(322, 888)])


static func upper_ledge_polygon() -> PackedVector2Array:
	return PackedVector2Array([
		Vector2(1300, 551), Vector2(1370, 535), Vector2(1420, 474),
		Vector2(1472, 328), Vector2(1515, 207), Vector2(1590, 181),
		Vector2(1660, 275), Vector2(1630, 382), Vector2(1510, 511),
		Vector2(1390, 584)])


static func south_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1102, 687), Vector2.ZERO, Vector2(-15, 42))
	curve.add_point(Vector2(1070, 820), Vector2(12, -62), Vector2(-8, 75))
	curve.add_point(Vector2(1040, 1152), Vector2(6, -90), Vector2.ZERO)
	return curve


static func west_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1070, 820), Vector2.ZERO, Vector2(-115, 20))
	curve.add_point(Vector2(770, 842), Vector2(100, -8), Vector2(-115, 10))
	curve.add_point(Vector2(470, 870), Vector2(105, -10), Vector2.ZERO)
	return curve


static func crevice_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1070, 820), Vector2.ZERO, Vector2(86, 6))
	curve.add_point(Vector2(1200, 852), Vector2(-68, -10), Vector2(70, 27))
	curve.add_point(Vector2(1280, 920), Vector2(-45, -35), Vector2.ZERO)
	return curve


static func upper_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1102, 687), Vector2.ZERO, Vector2(10, -45))
	curve.add_point(Vector2(1142, 574), Vector2(-14, 46), Vector2(42, -31))
	curve.add_point(Vector2(1222, 528), Vector2(-36, -9), Vector2(35, 2))
	curve.add_point(Vector2(1300, 564), Vector2(-35, -12), Vector2(56, 6))
	curve.add_point(Vector2(1390, 550), Vector2(-38, 25), Vector2(55, -58))
	curve.add_point(Vector2(1470, 385), Vector2(-40, 70), Vector2(28, -63))
	curve.add_point(Vector2(1510, 250), Vector2(-18, 66), Vector2.ZERO)
	return curve


func _add_shelf(label: String, points: PackedVector2Array,
		shade: Color, layer: int) -> void:
	var shelf := Polygon2D.new()
	shelf.name = label
	shelf.polygon = points
	shelf.color = shade
	shelf.z_index = layer
	add_child(shelf)
	if Engine.is_editor_hint():
		shelf.owner = self


func _make_ribbon(curve: Curve2D, width: float, shade: Color) -> MeshInstance2D:
	var points := curve.get_baked_points()
	var offsets := [-width - 17.0, -width, width, width + 17.0]
	var alphas := [0.0, 0.94, 0.94, 0.0]
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(points.size() - 1):
		var a := points[index]
		var b := points[index + 1]
		var an := _normal(points, index)
		var bn := _normal(points, index + 1)
		for band in 3:
			var a0: Vector2 = a + an * offsets[band]
			var a1: Vector2 = a + an * offsets[band + 1]
			var b0: Vector2 = b + bn * offsets[band]
			var b1: Vector2 = b + bn * offsets[band + 1]
			_emit(builder, a0, shade, alphas[band])
			_emit(builder, b0, shade, alphas[band])
			_emit(builder, b1, shade, alphas[band + 1])
			_emit(builder, a0, shade, alphas[band])
			_emit(builder, b1, shade, alphas[band + 1])
			_emit(builder, a1, shade, alphas[band + 1])
	var result := MeshInstance2D.new()
	result.mesh = builder.commit()
	return result


func _normal(points: PackedVector2Array, index: int) -> Vector2:
	var previous := (points[index] - points[maxi(0, index - 1)]).normalized()
	var following := (points[mini(index + 1, points.size() - 1)] - points[index]).normalized()
	var direction: Vector2
	if previous == Vector2.ZERO:
		direction = following
	elif following == Vector2.ZERO:
		direction = previous
	else:
		direction = (previous + following).normalized()
	return Vector2(-direction.y, direction.x)


func _emit(builder: SurfaceTool, point: Vector2, shade: Color, alpha: float) -> void:
	builder.set_color(Color(shade.r, shade.g, shade.b, alpha))
	builder.add_vertex(Vector3(point.x, point.y, 0.0))


func _add_void_collision() -> void:
	var body := StaticBody2D.new()
	body.name = "HeightContractBlockers"
	body.collision_layer = 1
	body.collision_mask = 0
	add_child(body)
	if Engine.is_editor_hint():
		body.owner = self
	# The approved painting keeps its authored blockers. Elsewhere a coarse
	# no-go raster makes the visible shelf polygons the only traversable ground.
	var blocked_runs := 0
	for row in 36:
		var start := -1
		for col in 65:
			var blocked := false
			if col < 64:
				blocked = not _walkable_outside_painting(Vector2(
					(float(col) + 0.5) * CELL, (float(row) + 0.5) * CELL))
			if blocked and start < 0:
				start = col
			elif not blocked and start >= 0:
				var width := (col - start) * CELL
				var shape_node := CollisionShape2D.new()
				shape_node.name = "VoidRow%02dRun%02d" % [row, blocked_runs]
				var rectangle := RectangleShape2D.new()
				rectangle.size = Vector2(width, CELL)
				shape_node.shape = rectangle
				shape_node.position = Vector2(start * CELL + width * 0.5,
					row * CELL + CELL * 0.5)
				body.add_child(shape_node)
				if Engine.is_editor_hint():
					shape_node.owner = self
				blocked_runs += 1
				start = -1
	var roof := CollisionShape2D.new()
	roof.name = "ShrineRoofSolid"
	var roof_rectangle := RectangleShape2D.new()
	roof_rectangle.size = Vector2(130, 100)
	roof.shape = roof_rectangle
	roof.position = Vector2(1305, 470)
	body.add_child(roof)
	if Engine.is_editor_hint():
		roof.owner = self
	set_meta("void_collision_runs", blocked_runs)


func _walkable_outside_painting(point: Vector2) -> bool:
	if Rect2(680, 384, 688, 384).has_point(point):
		return true
	return Geometry2D.is_point_in_polygon(point, _lower_walkable) or \
		Geometry2D.is_point_in_polygon(point, _upper_walkable)
