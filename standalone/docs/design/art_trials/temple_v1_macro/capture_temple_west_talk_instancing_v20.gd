extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_west_talk_normal_v1.gd"
## The existing Main-host ordinary-E talk route, checking V20 scene persistence.

const FOREST_SCENE_PATH := "res://docs/design/art_trials/temple_v1_macro/temple_forest_fringe_v20.tscn"

var _forest_before_receipt := false
var _forest_after_receipt := false


func _process(delta: float) -> void:
	super._process(delta)
	if _main == null or _main.current_screen_id() != SkeletonScreen.ENCOUNTER:
		return
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	var view := encounter.get("_native_view") as SkeletonBambooMovementPreview
	if view == null:
		return
	var map := view.get("_map") as Node2D
	if map == null:
		return
	var forest := map.get_node_or_null("Props/ForestV19") as Node2D
	if forest == null or forest.scene_file_path != FOREST_SCENE_PATH:
		_fail("normal Temple did not mount V20 instanced forest")
		return
	if not _forest_before_receipt:
		_forest_before_receipt = true
		print("Temple V20 forest mounted in normal Main scene: ", forest.get_child_count(), " trees")
	if not _forest_after_receipt and not String(_main.get("_encounter_receipt")).is_empty():
		_forest_after_receipt = true
		print("Temple V20 forest persisted after ordinary-E talk receipt: ", forest.get_child_count(), " trees")
