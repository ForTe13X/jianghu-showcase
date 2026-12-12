extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_outer_action_v19.gd"
## Run the live outer hostile route without a development map override.


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	add_child(_main)
	_main.set_save_dir(candidate_save_dir)
	_main.set_run_seed(SkeletonGameState.BASE_SEED)
	call_deferred("_run")
