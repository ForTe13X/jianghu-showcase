extends Node2D
## Full-map visual preview of V7 route and ground candidate.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/bamboo_bezier_macro_layers_v7.gd")

@export var optional_west_overlay: Texture2D
@export var optional_south_overlay: Texture2D
@export var optional_upper_east_overlay: Texture2D


func _ready() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child(map)
	var receipt: Dictionary = LAYERS.install(map)
	if not LAYERS.install_candidate_ground(map):
		get_tree().quit(1)
		return
	if optional_west_overlay != null:
		var west := Sprite2D.new()
		west.texture = optional_west_overlay
		west.centered = false
		west.position = Vector2(518, 320)
		west.z_index = -1
		west.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(west)
	if optional_south_overlay != null:
		var south := Sprite2D.new()
		south.texture = optional_south_overlay
		south.centered = false
		south.position = Vector2(530, 570)
		south.z_index = -1
		south.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(south)
	if optional_upper_east_overlay != null:
		var upper_east := Sprite2D.new()
		upper_east.texture = optional_upper_east_overlay
		upper_east.centered = false
		upper_east.position = Vector2(960, 320)
		upper_east.z_index = -1
		upper_east.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(upper_east)
	var camera := Camera2D.new()
	camera.position = Vector2(1024, 576)
	camera.zoom = Vector2(0.3, 0.3)
	camera.enabled = true
	add_child(camera)
	print("V7 west loop and district ground candidate: ", receipt)
