extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_site_instances_v2.gd"
## Main-host action proof with the V3 architecture silhouette.

const DISTRICT := preload("res://docs/design/art_trials/temple_v1_macro/temple_district_silhouette_v3.tscn")


func _install_candidate() -> void:
	super._install_candidate()
	var map := _native.get("_map") as Node2D
	(map.get_node("RuinedTempleBackdrop") as CanvasItem).visible = false
	map.add_child(DISTRICT.instantiate())
