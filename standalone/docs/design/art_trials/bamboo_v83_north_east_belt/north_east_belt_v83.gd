extends Node2D
## Opt-in macro forest block; reusable bamboo masses retain trunk collision.

const FEATHER := preload("res://docs/design/art_trials/bamboo_v77_feathered_floors/feathered_biome_floors_v77.gd")


func _ready() -> void:
	var floor_layer := get_node_or_null("NorthEastFloor") as Polygon2D
	if floor_layer == null or floor_layer.texture == null:
		push_error("V83 north-east floor missing")
		return
	var terrain_mesh := FEATHER._build_mesh(floor_layer, 0.24, 50.0)
	if terrain_mesh == null:
		push_error("V83 north-east floor mesh failed")
		return
	var layer := MeshInstance2D.new()
	layer.name = "NorthEastFloorFeathered"
	layer.mesh = terrain_mesh
	layer.texture = floor_layer.texture
	layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	layer.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	layer.z_index = floor_layer.z_index
	add_child(layer)
	floor_layer.visible = false
	print("V83 north-east belt: ", floor_layer.polygon.size(), " floor anchors")
