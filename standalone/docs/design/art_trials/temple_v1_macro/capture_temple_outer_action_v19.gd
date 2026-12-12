extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_outer_action_v1.gd"
## Reach the moving outer hostile against the complete opt-in V19 map.

const FOREST_CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v19.tscn")


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, FOREST_CANDIDATE_MAP)


func _install_candidate() -> void:
	pass
