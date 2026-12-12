extends Node2D
## Seeded grass cover using one MultiMeshInstance2D instead of per-tuft nodes.

@export var tuft_texture: Texture2D
@export var coverage_size := Vector2(320.0, 220.0)
@export_range(1, 4096, 1) var tuft_count := 64
@export var random_seed := 1301
@export_range(0.25, 3.0, 0.05) var minimum_scale := 1.0
@export_range(0.25, 3.0, 0.05) var maximum_scale := 1.7


func _ready() -> void:
	if tuft_texture == null or tuft_count <= 0:
		return
	var quad := QuadMesh.new()
	quad.size = tuft_texture.get_size()
	var instances := MultiMesh.new()
	instances.transform_format = MultiMesh.TRANSFORM_2D
	instances.mesh = quad
	instances.instance_count = tuft_count
	var random := RandomNumberGenerator.new()
	random.seed = random_seed
	for index in range(tuft_count):
		var at := Vector2(
			random.randf_range(-coverage_size.x * 0.5, coverage_size.x * 0.5),
			random.randf_range(-coverage_size.y * 0.5, coverage_size.y * 0.5)
		)
		var size := random.randf_range(minimum_scale, maximum_scale)
		var horizontal_scale := -size if random.randf() > 0.5 else size
		instances.set_instance_transform_2d(index, Transform2D(
			Vector2(horizontal_scale, 0.0), Vector2(0.0, size), at
		))
	var batch := MultiMeshInstance2D.new()
	batch.name = "GrassBatch"
	batch.texture = tuft_texture
	batch.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	batch.multimesh = instances
	add_child(batch)
