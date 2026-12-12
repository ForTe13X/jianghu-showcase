extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_west_talk_v19.gd"
## Run inherited Main-host talk checks against the product's default Temple route.
var _normal_map_verified := false


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	add_child(_main)
	_main.set_save_dir(candidate_save_dir)
	_main.set_run_seed(SkeletonGameState.BASE_SEED)
	call_deferred("_run")


func _process(delta: float) -> void:
	super._process(delta)
	if _normal_map_verified or _main == null or _main.current_screen_id() != SkeletonScreen.ENCOUNTER:
		return
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	var view := encounter.get("_native_view") as SkeletonBambooMovementPreview
	if view == null:
		return
	var map := view.get("_map") as Node2D
	if map == null:
		return
	var expected := "res://labs/skeleton_lab/screens/encounter/maps/ruined_temple_region_v1.tscn"
	if map.scene_file_path != expected:
		_fail("normal Temple route mounted " + map.scene_file_path)
		return
	_normal_map_verified = true
	print("Temple normal route mounted ", map.scene_file_path)
