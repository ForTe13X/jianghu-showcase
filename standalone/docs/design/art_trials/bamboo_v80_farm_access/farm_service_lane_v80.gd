extends MeshInstance2D
## Tapered visual-only Bézier path. UV cropping keeps cross-path pixel density stable.

@export var curve: Curve2D:
	set(value):
		curve = value
		_rebuild_mesh()

@export_range(16.0, 64.0, 1.0) var start_width := 48.0
@export_range(12.0, 48.0, 1.0) var finish_width := 24.0

const SOURCE_RIBBON_WIDTH := 48.0
const TEXTURE_REPEAT_LENGTH := 64.0


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	_rebuild_mesh()


func _rebuild_mesh() -> void:
	if curve == null:
		mesh = null
		return
	var samples := curve.get_baked_points()
	if samples.size() < 2:
		mesh = null
		return
	var total_length := curve.get_baked_length()
	if total_length <= 0.0:
		mesh = null
		return
	var vertices := PackedVector2Array()
	var uvs := PackedVector2Array()
	var colors := PackedColorArray()
	var walked := 0.0
	for index in samples.size():
		var point := samples[index]
		if index > 0:
			walked += point.distance_to(samples[index - 1])
		var before := samples[maxi(index - 1, 0)]
		var after := samples[mini(index + 1, samples.size() - 1)]
		var tangent := (after - before).normalized()
		if tangent.is_zero_approx():
			continue
		var fraction := clampf(walked / total_length, 0.0, 1.0)
		var approach := smoothstep(0.0, 0.43, fraction)
		var width := lerpf(start_width, finish_width, approach)
		var end_fade := 1.0 - smoothstep(0.96, 1.0, fraction)
		width *= end_fade
		var normal := Vector2(-tangent.y, tangent.x) * width * 0.5
		vertices.append(point + normal)
		vertices.append(point - normal)
		var u := walked / TEXTURE_REPEAT_LENGTH
		var half_v := 0.5 * width / SOURCE_RIBBON_WIDTH
		uvs.append(Vector2(u, 0.5 + half_v))
		uvs.append(Vector2(u, 0.5 - half_v))
		var tint := Color(1, 1, 1, end_fade)
		colors.append(tint)
		colors.append(tint)
	if vertices.size() < 4:
		mesh = null
		return
	var arrays: Array = []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_TEX_UV] = uvs
	arrays[Mesh.ARRAY_COLOR] = colors
	var lane_mesh := ArrayMesh.new()
	lane_mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLE_STRIP, arrays)
	mesh = lane_mesh
