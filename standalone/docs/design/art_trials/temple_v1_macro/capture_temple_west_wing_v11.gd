extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_hall_explore_v10.gd"
## Main-host visual persistence proof for the complete V11 Temple candidate.

const WEST_CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v11.tscn")


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, WEST_CANDIDATE_MAP)


func _verify_post_action_visual() -> bool:
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	var refreshed_view := refreshed.get("_native_view") as SkeletonBambooMovementPreview
	if refreshed_view == null:
		return false
	var map := refreshed_view.get("_map") as Node2D
	var wing := map.get_node_or_null("WestWingPro") as Sprite2D
	var old_wing := map.get_node_or_null("WestWingPiece") as CanvasItem
	var hall := map.get_node_or_null("MainHallPro") as CanvasItem
	var valid := wing != null and wing.texture != null and old_wing != null and not old_wing.visible and hall != null
	if valid:
		print("Temple V11 west wing and hall persisted after Main receipt refresh")
	return valid
