extends Node2D
## Seeded MultiMesh grass inside a closed, authored cubic Bezier outline.

@export var tuft_texture: Texture2D
@export var coverage_size := Vector2(320.0, 220.0)
@export var outline_anchors := PackedVector2Array()
@export_range(1, 4096, 1) var tuft_count := 64
@export var random_seed := 1301
@export_range(0.25, 3.0, 0.05) var minimum_scale := 1.0
@export_range(0.25, 3.0, 0.05) var maximum_scale := 1.7
@export_range(0.0, 64.0, 1.0) var edge_fade_width := 24.0


func _ready() -> void:
	if tuft_texture == null or tuft_count <= 0 or outline_anchors.size() < 4:
		return
	var boundary := _baked_outline()
	var random := RandomNumberGenerator.new()
	random.seed = random_seed
	var transforms: Array[Transform2D] = []
	var attempts := 0
	while transforms.size() < tuft_count and attempts < tuft_count * 80:
		attempts += 1
		var at := Vector2(
			random.randf_range(-coverage_size.x * 0.5, coverage_size.x * 0.5),
			random.randf_range(-coverage_size.y * 0.5, coverage_size.y * 0.5)
		)
		if not Geometry2D.is_point_in_polygon(at, boundary):
			continue
		var edge_distance := _edge_distance(at, boundary)
		if edge_fade_width > 0.0 and random.randf() > minf(1.0, edge_distance / edge_fade_width):
			continue
		var size := random.randf_range(minimum_scale, maximum_scale)
		var horizontal_scale := -size if random.randf() > 0.5 else size
		transforms.append(Transform2D(
			Vector2(horizontal_scale, 0.0), Vector2(0.0, size), at
		))
	if transforms.size() < tuft_count:
		push_error("Curved grass cover could only place %d of %d tufts" % [transforms.size(), tuft_count])
	var quad := QuadMesh.new()
	quad.size = tuft_texture.get_size()
	var instances := MultiMesh.new()
	instances.transform_format = MultiMesh.TRANSFORM_2D
	instances.mesh = quad
	instances.instance_count = transforms.size()
	for index in transforms.size():
		instances.set_instance_transform_2d(index, transforms[index])
	var batch := MultiMeshInstance2D.new()
	batch.name = "CurvedGrassBatch"
	batch.texture = tuft_texture
	batch.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	batch.multimesh = instances
	add_child(batch)
	print("Curved grass %s: %d tufts in %d attempts" % [name, transforms.size(), attempts])


func _baked_outline() -> PackedVector2Array:
	var curve := Curve2D.new()
	curve.bake_interval = 4.0
	var count := outline_anchors.size()
	for index in count:
		var previous := outline_anchors[(index - 1 + count) % count]
		var following := outline_anchors[(index + 1) % count]
		var tangent := (following - previous) / 6.0
		curve.add_point(outline_anchors[index], -tangent, tangent)
	var closing_tangent := (outline_anchors[1] - outline_anchors[count - 1]) / 6.0
	curve.add_point(outline_anchors[0], -closing_tangent, closing_tangent)
	return curve.get_baked_points()


func _edge_distance(point: Vector2, boundary: PackedVector2Array) -> float:
	var closest := INF
	for index in boundary.size() - 1:
		var on_edge := Geometry2D.get_closest_point_to_segment(point, boundary[index], boundary[index + 1])
		closest = minf(closest, point.distance_to(on_edge))
	return closest
