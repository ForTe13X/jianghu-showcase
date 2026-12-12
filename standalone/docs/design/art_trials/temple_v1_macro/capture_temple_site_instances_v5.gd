extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_site_instances_v4.gd"
## Main-host proof for the four-piece V5 architecture/courtyard composition.

const HALL := preload("res://docs/design/art_trials/temple_v1_macro/temple_hall_piece_v5.tscn")
const WEST := preload("res://docs/design/art_trials/temple_v1_macro/temple_west_wing_piece_v5.tscn")
const EAST := preload("res://docs/design/art_trials/temple_v1_macro/temple_east_wing_piece_v5.tscn")
const COURT := preload("res://docs/design/art_trials/temple_v1_macro/temple_courtyard_piece_v5.tscn")


func _install_candidate() -> void:
	super._install_candidate()
	var map := _native.get("_map") as Node2D
	(map.get_node("TempleDistrictSilhouetteV3") as CanvasItem).visible = false
	for piece_scene in [HALL, WEST, EAST, COURT]:
		map.add_child(piece_scene.instantiate())
