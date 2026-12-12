extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_hall_explore_v9.gd"
## Use one complete opt-in Temple PackedScene before and after Main receipt refresh.

const CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v9.tscn")


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, CANDIDATE_MAP)


func _install_candidate() -> void:
	pass


func _verify_post_action_visual() -> bool:
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	var refreshed_view := refreshed.get("_native_view") as SkeletonBambooMovementPreview
	if refreshed_view == null:
		return false
	var map := refreshed_view.get("_map") as Node2D
	var hall := map.get_node_or_null("MainHallPro")
	var backdrop := map.get_node_or_null("RuinedTempleBackdrop") as CanvasItem
	var valid := hall != null and backdrop != null and not backdrop.visible
	if valid:
		print("Temple hall candidate PackedScene persisted after Main receipt refresh")
	return valid
