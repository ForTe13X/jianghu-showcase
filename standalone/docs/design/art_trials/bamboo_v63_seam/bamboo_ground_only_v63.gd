extends Node2D
## Ground-only capture for a bounded PixelLab seam repair. Not a runtime map.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/bamboo_bezier_macro_layers_v7.gd")

@export var camera_center := Vector2(710, 500)
@export var optional_ground_overlay: Texture2D
@export var optional_south_overlay: Texture2D
@export var optional_upper_east_overlay: Texture2D


func _ready() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child(map)
	LAYERS.install(map)
	if not LAYERS.install_candidate_ground(map):
		get_tree().quit(1)
		return
	if optional_ground_overlay != null:
		var seam := Sprite2D.new()
		seam.name = "PriorCandidateTerrainSeam"
		seam.texture = optional_ground_overlay
		seam.centered = false
		seam.position = Vector2(518, 320)
		seam.z_index = -1
		seam.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(seam)
	if optional_south_overlay != null:
		var south := Sprite2D.new()
		south.name = "PriorCandidateSouthTerrainSeam"
		south.texture = optional_south_overlay
		south.centered = false
		south.position = Vector2(530, 570)
		south.z_index = -1
		south.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(south)
	if optional_upper_east_overlay != null:
		var upper_east := Sprite2D.new()
		upper_east.name = "PriorCandidateUpperEastTerrainSeam"
		upper_east.texture = optional_upper_east_overlay
		upper_east.centered = false
		upper_east.position = Vector2(960, 320)
		upper_east.z_index = -1
		upper_east.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(upper_east)
	for name in ["Props", "Nature", "InteractionAnchors", "DistrictBlockers"]:
		var node := map.get_node_or_null(name) as CanvasItem
		if node != null:
			node.visible = false
	var vegetation := map.get_node_or_null("MacroVegetation")
	if vegetation != null:
		for block in vegetation.get_children():
			for child in block.get_children():
				if child is CanvasItem and not child is Polygon2D:
					child.visible = false
	var camera := Camera2D.new()
	camera.position = camera_center
	camera.zoom = Vector2.ONE
	camera.enabled = true
	add_child(camera)
