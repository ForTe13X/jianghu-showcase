extends Node
## Native whole-town evidence through Main, without changing the authored map.

const MAIN_SCENE: PackedScene = preload("res://labs/skeleton_lab/main.tscn")
const SAVE_DIR := "user://town_whole_v2_saves"
const SHOT := "res://docs/design/art_trials/town_macro_review_v2/whole_town_main_final.png"


func _ready() -> void:
	_run()


func _run() -> void:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child(main)
	await get_tree().process_frame
	main.call("_on_new_game_requested")
	await get_tree().process_frame
	var town := main.current_screen() as SkeletonQingheTownScreen
	if town == null or town._site_id != QingheTownLayout.SITE_STREET:
		push_error("Whole-town capture did not reach the exterior")
		get_tree().quit(1)
		return
	var before := StateHash.of(main._state)
	var before_rng := (main.call("_get_world_rng") as RngService).snapshot_cursors()
	var camera := town.get_node("Camera2D") as Camera2D
	camera.position = QingheTownLayout.MAP_SIZE * 0.5
	camera.zoom = Vector2(0.36, 0.36)
	town.get_node("HUD").visible = false
	await RenderingServer.frame_post_draw
	if get_viewport().get_texture().get_image().save_png(SHOT) != OK:
		push_error("Whole-town screenshot save failed")
		get_tree().quit(1)
		return
	if StateHash.of(main._state) != before or (main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		push_error("Whole-town observation changed state or RNG")
		get_tree().quit(1)
		return
	print("Town whole view: Main exterior, six frontages, state/RNG unchanged")
	for frame in 90:
		await get_tree().process_frame
	get_tree().quit()
