extends MeshInstance2D
class_name SkeletonBezierRoadRibbon2D

## Builds a repeated-texture ribbon from an inspector-editable cubic Curve2D.
## The texture carries its own path verge; this node owns only visual geometry.

@export var curve: Curve2D
@export_range(8.0, 128.0, 1.0) var ribbon_width := 64.0
@export_range(8.0, 256.0, 1.0) var texture_repeat_length := 64.0


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	_rebuild_mesh()


func _rebuild_mesh() -> void:
	if curve == null:
		mesh = null
		return
	var sampled: PackedVector2Array = curve.get_baked_points()
	if sampled.size() < 2:
		mesh = null
		return

	var vertices := PackedVector2Array()
	var uvs := PackedVector2Array()
	var walked_distance := 0.0
	var previous := sampled[0]
	for index in range(sampled.size()):
		var point := sampled[index]
		if index > 0:
			walked_distance += point.distance_to(previous)
		var before := sampled[maxi(0, index - 1)]
		var after := sampled[mini(sampled.size() - 1, index + 1)]
		var tangent := (after - before).normalized()
		if tangent.is_zero_approx():
			previous = point
			continue
		var normal := Vector2(-tangent.y, tangent.x) * ribbon_width * 0.5
		vertices.append(point + normal)
		vertices.append(point - normal)
		var u := walked_distance / maxf(texture_repeat_length, 1.0)
		uvs.append(Vector2(u, 0.0))
		uvs.append(Vector2(u, 1.0))
		previous = point

	if vertices.size() < 4:
		mesh = null
		return
	var arrays: Array = []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_TEX_UV] = uvs
	var ribbon_mesh := ArrayMesh.new()
	ribbon_mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLE_STRIP, arrays)
	mesh = ribbon_mesh
