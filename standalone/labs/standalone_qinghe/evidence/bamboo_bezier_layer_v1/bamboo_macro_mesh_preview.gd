extends Node2D
## Development-only composition preview; the canonical Bamboo scene is instantiated, not edited.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/bamboo_bezier_macro_layers.gd")


func _ready() -> void:
	var map := MAP_SCENE.instantiate()
	add_child(map)
	var result: Dictionary = LAYERS.install(map)
	_add_camera()
	print("Bamboo Bézier layered mesh preview: ", result.get("route_meshes", []).size(), " curves; original map scene was not modified")


func _add_camera() -> void:
	var camera := Camera2D.new()
	camera.name = "MacroPreviewCamera"
	camera.position = Vector2(1024.0, 576.0)
	camera.zoom = Vector2(0.3, 0.3)
	camera.enabled = true
	add_child(camera)
