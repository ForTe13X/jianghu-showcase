@tool
extends "res://docs/design/art_trials/bandit_v1_macro/bandit_route_network_v1.gd"
## Shared per-vertex miter normals close gaps between curved mesh segments.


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
	result.texture = SOIL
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
