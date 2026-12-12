extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_action_normal_v1.gd"
## Main-host E validation on the complete opt-in east-prop composition.

const CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_east_prop_candidate_v1.tscn")


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, CANDIDATE_MAP)
