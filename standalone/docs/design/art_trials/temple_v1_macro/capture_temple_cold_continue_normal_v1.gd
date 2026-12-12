extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_south_route_v1.gd"
## A new Main instance resumes an on-disk Temple save through the visible Continue control.


func _install_candidate() -> void:
	pass


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Temple state is invalid")
		return
	_main.call("_persist")
	var saved_hash := StateHash.of(_main._state)
	var saved_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	remove_child(_main)
	_main.free()
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	add_child(_main)
	_main.set_save_dir(candidate_save_dir)
	await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.MENU:
		_fail("cold Main did not show Menu")
		return
	var button := _main.current_screen().get_node("%Continue") as Button
	if not button.visible:
		_fail("cold Main did not expose Continue for saved Temple state")
		return
	print("Temple cold Continue: saved menu shows Continue")
	for _frame in 40:
		await get_tree().process_frame
	button.pressed.emit()
	await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.WORLD \
			or String(_main._state.get("player_tile", "")) != TILE \
			or StateHash.of(_main._state) != saved_hash \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != saved_rng:
		_fail("cold Continue did not restore exact Temple state/world RNG")
		return
	print("Temple cold Continue: exact state restored to World")
	for _frame in 70:
		await get_tree().process_frame
	_main.current_screen().encounter_enter_requested.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.ENCOUNTER:
		_fail("resumed World did not enter Encounter")
		return
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "temple_wood":
		_fail("resumed World did not mount normal Temple profile")
		return
	var map := _native.get("_map") as Node2D
	if map.scene_file_path != "res://labs/skeleton_lab/screens/encounter/maps/ruined_temple_region_v1.tscn":
		_fail("resumed World mounted wrong Temple scene")
		return
	if StateHash.of(_main._state) != saved_hash:
		_fail("entering resumed Temple changed canonical state")
		return
	print("Temple cold Continue complete: exact saved state; normal scene mounted")
	for _frame in 120:
		await get_tree().process_frame
	get_tree().quit()
