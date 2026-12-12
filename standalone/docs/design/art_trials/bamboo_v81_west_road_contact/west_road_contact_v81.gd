extends Node2D
## Candidate-only material/width hierarchy on the existing west route centerline.

const SOURCE_WIDTH := 48.0
const JOIN_WIDTH := 60.0
const REPEAT_LENGTH := 64.0


func _ready() -> void:
	var map := get_parent() as Node2D
	if map == null:
		push_error("V81 west road contact requires a BambooPass parent")
		return
	var source := map.get_node_or_null("Bezier_west_loop_inner") as MeshInstance2D
	if source == null or source.texture == null:
		push_error("V81 west route source missing")
		return
	var path := source.get("curve") as Curve2D
	if path == null:
		push_error("V81 west route curve missing")
		return
	var contact := MeshInstance2D.new()
	contact.name = "WestRoadContactRibbonV81"
	contact.mesh = _build_mesh(path)
	contact.texture = source.texture
	contact.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	contact.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	contact.z_index = source.z_index
	add_child(contact)
	source.visible = false
	print("V81 west contact: original west route centerline, 48-to-60px width trial")


func _build_mesh(path: Curve2D) -> ArrayMesh:
	var samples := path.get_baked_points()
	var vertices := PackedVector2Array()
	var uvs := PackedVector2Array()
	var colors := PackedColorArray()
	var walked := 0.0
	for index in samples.size():
		var point := samples[index]
		if index > 0:
			walked += point.distance_to(samples[index - 1])
		var tangent := (samples[mini(index + 1, samples.size() - 1)] - samples[maxi(index - 1, 0)]).normalized()
		if tangent.is_zero_approx():
			continue
		var join_fraction := smoothstep(540.0, 700.0, point.x)
		var width := lerpf(SOURCE_WIDTH, JOIN_WIDTH, join_fraction)
		var normal := Vector2(-tangent.y, tangent.x) * width * 0.5
		vertices.append(point + normal)
		vertices.append(point - normal)
		var u := walked / REPEAT_LENGTH
		uvs.append(Vector2(u, 0.0))
		uvs.append(Vector2(u, 1.0))
		var tint := Color.WHITE
		colors.append(tint)
		colors.append(tint)
	var arrays: Array = []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = vertices
	arrays[Mesh.ARRAY_TEX_UV] = uvs
	arrays[Mesh.ARRAY_COLOR] = colors
	var result := ArrayMesh.new()
	result.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLE_STRIP, arrays)
	return result
