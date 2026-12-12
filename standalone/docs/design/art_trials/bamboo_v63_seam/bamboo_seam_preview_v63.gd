extends Node2D
## Candidate-only V7 composition plus masked terrain seam overlay.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/bamboo_bezier_macro_layers_v7.gd")
const SEAM_OVERLAY := preload("res://docs/design/art_trials/bamboo_v63_seam/seam_overlay_512x360.png")

@export var optional_south_overlay: Texture2D
@export var optional_upper_east_overlay: Texture2D
@export var camera_center := Vector2(710, 500)


func _ready() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child(map)
	LAYERS.install(map)
	if not LAYERS.install_candidate_ground(map):
		get_tree().quit(1)
		return
	var seam := Sprite2D.new()
	seam.name = "PixelLabTerrainSeamV63Candidate"
	seam.texture = SEAM_OVERLAY
	seam.centered = false
	seam.position = Vector2(518, 320)
	seam.z_index = -1
	seam.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	map.add_child(seam)
	if optional_south_overlay != null:
		var south := Sprite2D.new()
		south.name = "PixelLabTerrainSouthSeamV64Candidate"
		south.texture = optional_south_overlay
		south.centered = false
		south.position = Vector2(530, 570)
		south.z_index = -1
		south.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(south)
	if optional_upper_east_overlay != null:
		var upper_east := Sprite2D.new()
		upper_east.name = "PixelLabTerrainUpperEastSeamV65Candidate"
		upper_east.texture = optional_upper_east_overlay
		upper_east.centered = false
		upper_east.position = Vector2(960, 320)
		upper_east.z_index = -1
		upper_east.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(upper_east)
	var camera := Camera2D.new()
	camera.position = camera_center
	camera.zoom = Vector2.ONE
	camera.enabled = true
	add_child(camera)
