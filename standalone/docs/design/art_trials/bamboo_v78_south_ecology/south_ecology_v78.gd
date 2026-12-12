extends Node2D
## Candidate-only southern biome block; collision is owned by the instanced bamboo masses.

const FEATHER := preload("res://docs/design/art_trials/bamboo_v77_feathered_floors/feathered_biome_floors_v77.gd")


func _ready() -> void:
	for floor_name in ["WetlandGroveFloor", "SouthRidgeFloor"]:
		var floor := get_node_or_null(floor_name) as Polygon2D
		if floor == null or floor.texture == null:
			push_error("V78 floor missing: " + floor_name)
			continue
		var mesh := FEATHER._build_mesh(floor, 0.28, 50.0)
		if mesh == null:
			push_error("V78 floor triangulation failed: " + floor_name)
			continue
		var layer := MeshInstance2D.new()
		layer.name = floor_name + "Feathered"
		layer.mesh = mesh
		layer.texture = floor.texture
		layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		layer.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
		layer.z_index = floor.z_index
		add_child(layer)
		floor.visible = false
		print("V78 ", layer.name, ": ", floor.polygon.size(), " boundary vertices")
