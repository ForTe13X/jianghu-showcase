extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_outer_action_v1.gd"
## Main-host evidence for the same PackedScene layers used by TempleSiteInstancesV2.

const GROUND := preload("res://docs/design/art_trials/temple_v1_macro/temple_woodland_fine_256.png")
const UNDERSTORY := preload("res://docs/design/art_trials/temple_v1_macro/temple_understory_masses_v18.tscn")
const ROAD := preload("res://docs/design/art_trials/temple_v1_macro/temple_south_road_v2.tscn")
const TERRACE := preload("res://docs/design/art_trials/temple_v1_macro/temple_terrace_foundation_v1.tscn")
const FOREST := preload("res://docs/design/art_trials/temple_v1_macro/temple_forest_fringe_v18.tscn")


func _install_candidate() -> void:
	var map := _native.get("_map") as Node2D
	(map.get_node("Ground") as CanvasItem).visible = false
	var woodland := TextureRect.new()
	woodland.name = "WoodlandGround"
	woodland.texture = GROUND
	woodland.size = Vector2(2048, 1152)
	woodland.stretch_mode = TextureRect.STRETCH_TILE
	woodland.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	woodland.mouse_filter = Control.MOUSE_FILTER_IGNORE
	woodland.z_index = -11
	map.add_child(woodland)
	map.add_child(UNDERSTORY.instantiate())
	map.add_child(ROAD.instantiate())
	map.add_child(TERRACE.instantiate())
	(map.get_node("Props") as Node2D).add_child(FOREST.instantiate())
