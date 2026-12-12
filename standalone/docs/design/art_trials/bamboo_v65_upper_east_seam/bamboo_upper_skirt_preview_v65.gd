extends Node2D
## Compare the upper material edge with V63/V64 candidate overlays.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/bamboo_bezier_macro_layers_v7.gd")
const UPPER := preload("res://docs/design/art_trials/bamboo_v65_upper_east_seam/upper_ground_skirt_v65.gd")
const WEST_OVERLAY := preload("res://docs/design/art_trials/bamboo_v63_seam/seam_overlay_512x360.png")
const SOUTH_OVERLAY := preload("res://docs/design/art_trials/bamboo_v64_south_seam/south_overlay_512x360.png")
const EAST_ROAD_OVERLAY := preload("res://docs/design/art_trials/bamboo_v65_upper_east_seam/east_road_overlay_512x360.png")
const EAST_BRIDGE := preload("res://docs/design/art_trials/bamboo_v66_east_bridge/east_forest_bridge_v66.gd")

@export var camera_center := Vector2(1280, 500)
@export var camera_zoom := Vector2.ONE
@export var east_bridge_enabled := false


func _ready() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child(map)
	LAYERS.install(map)
	if not LAYERS.install_candidate_ground(map):
		get_tree().quit(1)
		return
	_add_overlay(map, WEST_OVERLAY, Vector2(518, 320))
	_add_overlay(map, SOUTH_OVERLAY, Vector2(530, 570))
	UPPER.install(map)
	if east_bridge_enabled:
		EAST_BRIDGE.install(map)
	_add_overlay(map, EAST_ROAD_OVERLAY, Vector2(960, 320))
	var camera := Camera2D.new()
	camera.position = camera_center
	camera.zoom = camera_zoom
	camera.enabled = true
	add_child(camera)


func _add_overlay(map: Node2D, texture: Texture2D, at: Vector2) -> void:
	var sprite := Sprite2D.new()
	sprite.texture = texture
	sprite.centered = false
	sprite.position = at
	sprite.z_index = -1
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	map.add_child(sprite)
