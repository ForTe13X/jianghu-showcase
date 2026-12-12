extends Node2D
## Candidate-only V6 full-map ecology preview; the normal Bamboo scene is untouched.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v6/bamboo_bezier_macro_layers_v6.gd")


func _ready() -> void:
	var map := MAP_SCENE.instantiate()
	add_child(map)
	var receipt: Dictionary = LAYERS.install(map)
	var camera := Camera2D.new()
	camera.position = Vector2(1024.0, 576.0)
	camera.zoom = Vector2(0.3, 0.3)
	camera.enabled = true
	add_child(camera)
	print("Bamboo V6 west forest extension: ", receipt)
