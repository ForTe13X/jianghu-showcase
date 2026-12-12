extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_east_contact_v16.gd"
## Exercise the east wing's existing Battle action with the complete V19 composition.

const FOREST_CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v19.tscn")


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, FOREST_CANDIDATE_MAP)
