@tool
extends Node2D
## Opt-in macro road layout. Existing catalog anchors, art and collision remain authoritative.

const FLOOR: Texture2D = preload("res://docs/design/art_trials/temple_v1_macro/temple_woodland_ground_256.png")
const SOIL: Texture2D = preload("res://docs/design/art_trials/escort_v1_macro/escort_flat_soil_32.png")
@export var floor_texture: Texture2D = FLOOR


func _ready() -> void:
	if get_child_count() > 0:
		return
	var floor := TextureRect.new()
	floor.name = "FoothillFloorTrial"
	floor.size = Vector2(2048, 1152)
	floor.texture = floor_texture
	floor.stretch_mode = TextureRect.STRETCH_TILE
	floor.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	floor.modulate = Color(0.43, 0.62, 0.64, 1.0)
	floor.mouse_filter = Control.MOUSE_FILTER_IGNORE
	floor.z_index = -11
	add_child(floor)
	for definition in [
		{"name": "SouthSupplyRoad", "curve": south_route(), "width": 45.0},
		{"name": "WestWatchShedSpur", "curve": west_route(), "width": 31.0},
		{"name": "EastGrainRoad", "curve": east_route(), "width": 32.0},
	]:
		var road := _make_road(definition["curve"] as Curve2D, float(definition["width"]))
		road.name = String(definition["name"])
		add_child(road)
		if Engine.is_editor_hint():
			road.owner = self
	if Engine.is_editor_hint():
		floor.owner = self


static func south_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1006, 750), Vector2.ZERO, Vector2(0, 45))
	curve.add_point(Vector2(1022, 851), Vector2(-9, -48), Vector2(12, 54))
	curve.add_point(Vector2(1037, 932), Vector2(-12, -55), Vector2(13, 68))
	curve.add_point(Vector2(1055, 1152), Vector2(-5, -68), Vector2.ZERO)
	return curve


static func west_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1022, 849), Vector2.ZERO, Vector2(-90, -14))
	curve.add_point(Vector2(640, 865), Vector2(120, -15), Vector2(-105, 14))
	curve.add_point(Vector2(370, 874), Vector2(100, -15), Vector2.ZERO)
	return curve


static func east_route() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 7.0
	curve.add_point(Vector2(1037, 855), Vector2.ZERO, Vector2(90, -18))
	curve.add_point(Vector2(1310, 885), Vector2(-90, -15), Vector2(120, 30))
	curve.add_point(Vector2(1531, 694), Vector2(-24, 120), Vector2(29, -106))
	curve.add_point(Vector2(1540, 258), Vector2(-20, 135), Vector2.ZERO)
	return curve


func _make_road(curve: Curve2D, core_width: float) -> MeshInstance2D:
	var points := curve.get_baked_points()
	var outer_width := core_width + 22.0
	var offsets := [-outer_width, -core_width, core_width, outer_width]
	var alphas := [0.0, 0.94, 0.94, 0.0]
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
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
			_emit(builder, a0, alphas[band])
			_emit(builder, b0, alphas[band])
			_emit(builder, b1, alphas[band + 1])
			_emit(builder, a0, alphas[band])
			_emit(builder, b1, alphas[band + 1])
			_emit(builder, a1, alphas[band + 1])
	var result := MeshInstance2D.new()
	result.mesh = builder.commit()
	result.texture = SOIL
	result.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	result.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	result.z_index = -10
	return result


func _emit(builder: SurfaceTool, point: Vector2, alpha: float) -> void:
	builder.set_color(Color(1.0, 0.91, 0.78, alpha))
	builder.set_uv(point / 32.0)
	builder.add_vertex(Vector3(point.x, point.y, 0))
