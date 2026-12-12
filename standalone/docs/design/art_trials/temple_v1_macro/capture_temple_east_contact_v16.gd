extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_east_engage_v12.gd"
## Main-host battle approach with the opt-in PixelLab east ground contact.

const CONTACT_CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v16.tscn")


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, CONTACT_CANDIDATE_MAP)
