extends Node2D
## Candidate-only forest block. The grove masses own their trunk collision.

const FEATHER := preload("res://docs/design/art_trials/bamboo_v77_feathered_floors/feathered_biome_floors_v77.gd")


func _ready() -> void:
	for old_name in ["district_tree", "east_bamboo"]:
		var old_prop := get_parent().get_node_or_null("Props/" + old_name) as Node2D
		if old_prop == null:
			continue
		old_prop.visible = false
		var old_body := old_prop.get_node_or_null("Body") as StaticBody2D
		if old_body != null:
			old_body.collision_layer = 0
	var floor := get_node_or_null("NorthForestFloor") as Polygon2D
	if floor == null or floor.texture == null:
		push_error("V79 north forest floor missing")
		return
	var mesh := FEATHER._build_mesh(floor, 0.24, 48.0)
	if mesh == null:
		push_error("V79 north forest floor triangulation failed")
		return
	var layer := MeshInstance2D.new()
	layer.name = "NorthForestFloorFeathered"
	layer.mesh = mesh
	layer.texture = floor.texture
	layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	layer.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	layer.z_index = floor.z_index
	add_child(layer)
	floor.visible = false
	print("V79 north forest floor: ", floor.polygon.size(), " boundary vertices")
