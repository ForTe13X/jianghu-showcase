extends Node
## Seeded Movie Maker harness for the real Main Mass Grave route.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
var _main: SkeletonMain

func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	add_child(_main)
	_main.set_save_dir("user://scene_migration_sf11_capture_saves")
	_main.set_run_seed(SkeletonGameState.BASE_SEED)
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player_tile"] = "tile.qinghe.mass_grave"
	_main.set("_state", state)
	_main.set("_encounter_position", Vector2(INF, INF))
	_main.call("_goto_encounter")
	if OS.has_feature("movie"):
		call_deferred("_run_interaction")
	else:
		push_warning("Load this capture scene with Godot Movie Maker enabled.")

func _run_interaction() -> void:
	await _wait(0.4)
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	var native := encounter.get("_native_view") as SkeletonBambooMovementPreview
	var player := (native.get("_map") as Node2D).get_node("Props/PlayerActor") as SkeletonPlayerActor
	Input.action_press("move_right")
	await _wait(1.0)
	Input.action_release("move_right")
	Input.action_press("move_up")
	await _wait(1.0)
	Input.action_release("move_up")
	await _wait(0.2)
	var interact := InputEventAction.new()
	interact.action = "interact"
	interact.pressed = true
	player.call("_unhandled_input", interact)
	await _wait(1.5)
	get_tree().quit()

func _wait(seconds: float) -> void:
	await get_tree().create_timer(seconds).timeout
