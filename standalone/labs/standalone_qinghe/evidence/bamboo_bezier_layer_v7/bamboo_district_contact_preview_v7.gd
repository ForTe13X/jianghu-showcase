extends Node2D
## Candidate-only 640x360 world camera centered on the Bamboo west district contact.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/bamboo_bezier_macro_layers_v7.gd")


func _ready() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child(map)
	LAYERS.install(map)
	if not LAYERS.install_candidate_ground(map):
		get_tree().quit(1)
		return
	var camera := Camera2D.new()
	camera.position = Vector2(710, 500)
	camera.zoom = Vector2.ONE
	camera.enabled = true
	add_child(camera)
