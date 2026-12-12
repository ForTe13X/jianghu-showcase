extends Node2D
## Development-only Godot placement audit of the terrain-role drawing.

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const MACRO := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v6/bamboo_bezier_macro_layers_v6.gd")
const PLAN := preload("res://docs/design/art_trials/bamboo_v62_district_plane/district_material_plan.png")


func _ready() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child(map)
	var receipt: Dictionary = MACRO.install(map)
	var master := map.get_node_or_null("BambooDistrictLandmark") as Sprite2D
	if master == null:
		push_error("District master missing from placement audit")
		get_tree().quit(1)
		return
	master.visible = false
	var plane := Sprite2D.new()
	plane.name = "DistrictMaterialPlanOnly"
	plane.texture = PLAN
	plane.centered = false
	plane.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	plane.position = Vector2(680, 384)
	plane.z_index = -2
	map.add_child(plane)
	var camera := Camera2D.new()
	camera.position = Vector2(1024, 576)
	camera.zoom = Vector2(0.3, 0.3)
	camera.enabled = true
	add_child(camera)
	print("V62 material placement audit: ", receipt)
