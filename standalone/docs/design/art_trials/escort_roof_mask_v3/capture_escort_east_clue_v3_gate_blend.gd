extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_east_milestone_v6.gd"
## Exact-scene Main-host east route and canonical trail-clue E.

const EXACT_SCENE := "res://docs/design/art_trials/escort_roof_mask_v3/escort_region_whole_candidate_v3_gate_blend.tscn"


func _ready() -> void:
	super._ready()
	_main.set_save_dir("user://escort_v3_gate_blend_east_clue_saves")


func _milestone_present() -> bool:
	var map := _native.get("_map") as Node2D
	return map.scene_file_path == EXACT_SCENE \
		and map.get_node_or_null("RoadContactV3") != null \
		and super._milestone_present()
