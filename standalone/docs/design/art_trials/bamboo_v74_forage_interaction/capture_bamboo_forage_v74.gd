extends "res://docs/design/art_trials/bamboo_v68_east_forest/capture_bamboo_all_routes_v68.gd"
## Focused Main-host resource audit. The full V73 tour already proves the route.


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BAMBOO_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Bamboo state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	var world := _main.current_screen() as SkeletonWorldScreen
	if world == null:
		_fail("Main did not open World")
		return
	world.encounter_enter_requested.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bamboo_pass":
		_fail("normal Main did not mount the native Bamboo map")
		return
	if not _install_candidate():
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	print("Bamboo forage V74: Main-host isolated save; candidate layers mounted; spawn foot ", _foot())
	if not await _audit_forage():
		return
	await _frames(90)
	get_tree().quit()
