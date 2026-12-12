@tool
extends Sprite2D
## Loads the deterministic, atlas-derived road mask without duplicating source pixels.

@export_file("*.png") var source_image_path := ""

func _ready() -> void:
	if not source_image_path.is_empty():
		_load_source_image()

func _load_source_image() -> void:
	# Imported textures remain available through ResourceLoader inside an exported PCK.
	var imported := load(source_image_path) as Texture2D
	if imported != null:
		texture = imported
		return
	# The raw source path is useful only while authoring an unimported image.
	var image := Image.new()
	var error := image.load(ProjectSettings.globalize_path(source_image_path))
	if error != OK:
		push_warning("Could not read road detail image: " + source_image_path)
		return
	texture = ImageTexture.create_from_image(image)
