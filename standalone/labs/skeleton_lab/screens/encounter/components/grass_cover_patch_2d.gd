class_name SkeletonGrassCoverPatch2D
extends Node2D
## Seeded meadow layer made from individually placed low grass sprites.

@export var tuft_texture: Texture2D
@export var coverage_size := Vector2(320.0, 220.0)
@export_range(1, 256, 1) var tuft_count := 64
@export var random_seed := 1301
@export_range(0.25, 3.0, 0.05) var minimum_scale := 1.0
@export_range(0.25, 3.0, 0.05) var maximum_scale := 1.7


func _ready() -> void:
	var random := RandomNumberGenerator.new()
	random.seed = random_seed
	for index in range(tuft_count):
		var tuft := Sprite2D.new()
		tuft.name = "Grass_%03d" % index
		tuft.texture = tuft_texture
		tuft.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		tuft.position = Vector2(random.randf_range(-coverage_size.x * 0.5, coverage_size.x * 0.5), random.randf_range(-coverage_size.y * 0.5, coverage_size.y * 0.5))
		tuft.scale = Vector2.ONE * random.randf_range(minimum_scale, maximum_scale)
		tuft.flip_h = random.randf() > 0.5
		add_child(tuft)
