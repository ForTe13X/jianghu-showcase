extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_west_talk_v17.gd"
## Compare the feathered two-contact composition during the west talk action.

const FEATHERED_CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v18.tscn")


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, FEATHERED_CANDIDATE_MAP)
