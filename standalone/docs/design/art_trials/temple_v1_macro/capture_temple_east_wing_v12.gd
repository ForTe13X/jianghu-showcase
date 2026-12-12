extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_west_wing_v11.gd"
## Main-host visual persistence proof for the two-wing V12 Temple candidate.

const TWO_WING_CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v12.tscn")


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, TWO_WING_CANDIDATE_MAP)


func _verify_post_action_visual() -> bool:
	if not super._verify_post_action_visual():
		return false
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	var refreshed_view := refreshed.get("_native_view") as SkeletonBambooMovementPreview
	var map := refreshed_view.get("_map") as Node2D
	var wing := map.get_node_or_null("EastWingPro") as Sprite2D
	var old_wing := map.get_node_or_null("EastWingPiece") as CanvasItem
	var valid := wing != null and wing.texture != null and old_wing != null and not old_wing.visible
	if valid:
		print("Temple V12 east wing persisted after Main receipt refresh")
	return valid
