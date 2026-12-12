@tool
extends Node2D
## Opt-in burial-wetland macro centerlines and layered road ribbons only.
## Canonical catalog anchors, blockers, state and resource pools remain external.

const FLOOR: Texture2D = preload("res://docs/design/art_trials/burial_v1_macro/burial_wet_ground_256_v1.png")
const ROAD: Texture2D = preload("res://docs/design/art_trials/burial_v1_macro/burial_road_sample_64.png")
@export var use_trial_floor := true


func _ready() -> void:
	if get_child_count() > 0:
		return
	var floor: TextureRect = null
	if use_trial_floor:
		floor = TextureRect.new()
		floor.name = "WetSoilFloorTrial"
		floor.size = Vector2(2048, 1152)
		floor.texture = FLOOR
		floor.stretch_mode = TextureRect.STRETCH_TILE
		floor.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		floor.mouse_filter = Control.MOUSE_FILTER_IGNORE
		floor.z_index = -11
		add_child(floor)
	for definition in [
		{"name": "SouthBurialSpine", "curve": south_route(), "width": 42.0},
		{"name": "WestMudBranch", "curve": west_route(), "width": 33.0},
		{"name": "NorthDrainageClue", "curve": drainage_route(), "width": 25.0},
		{"name": "EastLookoutBranch", "curve": east_route(), "width": 33.0},
	]:
		var road := _make_road(definition["curve"] as Curve2D, float(definition["width"]))
		road.name = String(definition["name"])
		add_child(road)
		if Engine.is_editor_hint():
			road.owner = self
	if Engine.is_editor_hint():
		if floor != null:
			floor.owner = self


static func south_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1004, 750), Vector2.ZERO, Vector2(8, 42))
	curve.add_point(Vector2(1020, 850), Vector2(-10, -42), Vector2(12, 58))
	curve.add_point(Vector2(1045, 1152), Vector2(-9, -75), Vector2.ZERO)
	return curve


static func west_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1020, 850), Vector2.ZERO, Vector2(-105, -13))
	curve.add_point(Vector2(740, 875), Vector2(92, -9), Vector2(-114, 16))
	curve.add_point(Vector2(420, 900), Vector2(122, -18), Vector2.ZERO)
	return curve


static func drainage_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(420, 900), Vector2.ZERO, Vector2(-55, -40))
	curve.add_point(Vector2(280, 730), Vector2(59, 72), Vector2(-25, -85))
	curve.add_point(Vector2(260, 510), Vector2(13, 83), Vector2(3, -91))
	curve.add_point(Vector2(280, 220), Vector2(-12, 87), Vector2.ZERO)
	return curve


static func east_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1020, 850), Vector2.ZERO, Vector2(110, -23))
	curve.add_point(Vector2(1250, 835), Vector2(-95, -10), Vector2(106, 19))
	curve.add_point(Vector2(1510, 870), Vector2(-102, -19), Vector2(124, 24))
	curve.add_point(Vector2(1810, 765), Vector2(-104, 70), Vector2.ZERO)
	return curve


func _make_road(curve: Curve2D, core_width: float) -> MeshInstance2D:
	var points := curve.get_baked_points()
	var outer_width := core_width + 18.0
	var offsets := [-outer_width, -core_width, core_width, outer_width]
	var alphas := [0.0, 0.93, 0.93, 0.0]
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(points.size() - 1):
		var a := points[index]
		var b := points[index + 1]
		var a_normal := _joined_normal(points, index)
		var b_normal := _joined_normal(points, index + 1)
		for band in range(3):
			var a0: Vector2 = a + a_normal * offsets[band]
			var a1: Vector2 = a + a_normal * offsets[band + 1]
			var b0: Vector2 = b + b_normal * offsets[band]
			var b1: Vector2 = b + b_normal * offsets[band + 1]
			_emit(builder, a0, alphas[band])
			_emit(builder, b0, alphas[band])
			_emit(builder, b1, alphas[band + 1])
			_emit(builder, a0, alphas[band])
			_emit(builder, b1, alphas[band + 1])
			_emit(builder, a1, alphas[band + 1])
	var result := MeshInstance2D.new()
	result.mesh = builder.commit()
	result.texture = ROAD
	result.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	result.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	result.z_index = -10
	return result


func _joined_normal(points: PackedVector2Array, index: int) -> Vector2:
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


func _emit(builder: SurfaceTool, point: Vector2, alpha: float) -> void:
	builder.set_color(Color(0.94, 0.96, 0.87, alpha))
	builder.set_uv(point / 64.0)
	builder.add_vertex(Vector3(point.x, point.y, 0))
