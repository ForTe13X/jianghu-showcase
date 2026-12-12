extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_site_instances_v3.gd"
## V4 removes the detached wall underlay while retaining the V3 silhouette.


func _install_candidate() -> void:
	super._install_candidate()
	var map := _native.get("_map") as Node2D
	(map.get_node("TempleTerraceFoundationV1") as CanvasItem).visible = false
