extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_west_forage_v10.gd"
## Exact-scene Main-host west wagon forage using the existing canonical driver.

const EXACT_SCENE := "res://docs/design/art_trials/escort_roof_mask_v3/escort_region_whole_candidate_v3_gate_blend.tscn"


func _wagon_present() -> bool:
	var map := _native.get("_map") as Node2D
	return map.scene_file_path == EXACT_SCENE \
		and map.get_node_or_null("RoadContactV3") != null \
		and super._wagon_present()
