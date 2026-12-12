extends Node
## Deterministic Movie Maker harness; the player acts through Main's real Bamboo route.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"

var _main: SkeletonMain

func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	add_child(_main)
	_main.set_save_dir("user://scene_migration_sf05_capture_saves")
	_main.set_run_seed(SkeletonGameState.BASE_SEED)
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var run_rng := RngService.new(SkeletonGameState.run_seed(state))
	var moved := SkeletonGameState.move_to(state, BAMBOO_TILE, run_rng)
	_main.set("_state", moved["state"])
	_main.call("_goto_world")
	(_main.current_screen() as SkeletonWorldScreen).encounter_enter_requested.emit()
	if OS.has_feature("movie"):
		call_deferred("_run_bamboo_interaction")
	else:
		push_warning("Load this capture scene with Godot Movie Maker enabled.")

func _run_bamboo_interaction() -> void:
	await _wait(0.45)
	Input.action_press("move_up")
	await _wait(0.45)
	Input.action_release("move_up")
	Input.action_press("move_left")
	await _wait(0.45)
	Input.action_release("move_left")
	await _wait(0.2)
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	var native := encounter.get("_native_view") as SkeletonBambooMovementPreview
	var player := native.get_node("BambooPass/Props/PlayerActor") as SkeletonPlayerActor
	var interact := InputEventAction.new()
	interact.action = "interact"
	interact.pressed = true
	player.call("_unhandled_input", interact)
	await _wait(1.4)
	get_tree().quit()

func _wait(seconds: float) -> void:
	await get_tree().create_timer(seconds).timeout
