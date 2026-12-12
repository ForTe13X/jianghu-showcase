extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_west_talk_v18.gd"
## Verify V19 forest and ground-cover PackedScenes persist through Main talk refresh.

const FOREST_CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v19.tscn")
var _v19_verified := false


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, FOREST_CANDIDATE_MAP)


func _process(_delta: float) -> void:
	if _v19_verified or _main == null or String(_main.get("_encounter_receipt")).is_empty():
		return
	var view := (_main.current_screen() as SkeletonEncounterTileScreen).get("_native_view") as SkeletonBambooMovementPreview
	if view == null:
		_fail("V19 refresh lost native Temple view")
		return
	var map := view.get("_map") as Node2D
	var forest := map.get_node_or_null("Props/ForestV19")
	var cover := map.get_node_or_null("Props/GroundCoverV19")
	if forest == null or cover == null or forest.get_child_count() != 81 or cover.get_child_count() != 243:
		_fail("V19 forest or ground cover missing after talk refresh")
		return
	_v19_verified = true
	print("Temple V19 scene refresh: 81 rooted trees and 243 foliage clumps persist")
