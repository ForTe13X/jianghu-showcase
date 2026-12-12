extends Node2D
## Candidate only: common soil and a feathered gate-to-south-spine road.

const SOIL: Texture2D = preload("res://docs/design/art_trials/escort_v1_macro/escort_outside_ground_256.png")
@export var road_texture: Texture2D = SOIL
@export var road_uv_size := 256.0
@export var road_z_index := -10


func _ready() -> void:
	add_child(_make_south_road())


static func south_curve() -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 6.0
	curve.add_point(Vector2(1024, 758), Vector2.ZERO, Vector2(0, 34))
	curve.add_point(Vector2(1027, 842), Vector2(0, -38), Vector2(12, 40))
	curve.add_point(Vector2(1041, 970), Vector2(-10, -52), Vector2(8, 58))
	curve.add_point(Vector2(1056, 1152), Vector2(0, -54), Vector2.ZERO)
	return curve


func _make_south_road() -> MeshInstance2D:
	var points := south_curve().get_baked_points()
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(points.size() - 1):
		var a := points[index]
		var b := points[index + 1]
		var tangent := (b - a).normalized()
		var normal := Vector2(-tangent.y, tangent.x)
		var offsets := [-52.0, -36.0, 36.0, 52.0]
		var alphas := [0.0, 0.83, 0.83, 0.0]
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
	var road := MeshInstance2D.new()
	road.name = "SouthGateRoad"
	road.mesh = builder.commit()
	road.texture = road_texture
	road.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	road.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	road.z_index = road_z_index
	return road


func _emit(builder: SurfaceTool, point: Vector2, alpha: float) -> void:
	builder.set_color(Color(0.91, 0.74, 0.55, alpha))
	builder.set_uv(point / road_uv_size)
	builder.add_vertex(Vector3(point.x, point.y, 0))
