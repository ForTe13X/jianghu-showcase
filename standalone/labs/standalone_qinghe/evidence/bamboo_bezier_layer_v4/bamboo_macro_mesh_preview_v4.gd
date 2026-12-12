extends Node2D
## Development-only V4 macro route preview. Canonical Bamboo PackedScene remains untouched.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v4/bamboo_bezier_macro_layers_v4.gd")


func _ready() -> void:
	var map := MAP_SCENE.instantiate()
	add_child(map)
	var receipt: Dictionary = LAYERS.install(map)
	_add_camera()
	print("Bamboo V4 macro graph preview: ", receipt)


func _add_camera() -> void:
	var camera := Camera2D.new()
	camera.name = "MacroPreviewCameraV4"
	camera.position = Vector2(1024.0, 576.0)
	camera.zoom = Vector2(0.3, 0.3)
	camera.enabled = true
	add_child(camera)
