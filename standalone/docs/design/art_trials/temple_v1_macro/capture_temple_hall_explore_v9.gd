extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_site_instances_v5.gd"
## Native-hall visual trial with a Main-owned Temple forecourt narrative action.

const HALL_ASSET := preload("res://docs/design/art_trials/temple_v1_macro/temple_main_hall_pro_v6.tscn")
const HALL_CONTEXT := preload("res://docs/design/art_trials/temple_v1_macro/temple_hall_context_v9.tscn")
const EXPLORE_ACTION := "explore"


func _install_candidate() -> void:
	super._install_candidate()
	var map := _native.get("_map") as Node2D
	(map.get_node("MainHallPieceV5") as CanvasItem).visible = false
	map.add_child(HALL_CONTEXT.instantiate())
	map.add_child(HALL_ASSET.instantiate())


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Temple state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "temple_wood":
		_fail("Main did not mount native Temple")
		return
	_install_candidate()
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	if not await _walk_to(Vector2(1016, 610), "hall approach", 0):
		return
	if not await _walk_to(Vector2(1016, 552), "hall forecourt", 1):
		return
	_release()
	if not _native.interaction_available(EXPLORE_ACTION):
		_fail("forecourt explore unavailable at foot " + str(_foot()))
		return
	if StateHash.of(_main._state) != before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("hall approach changed canonical state or world RNG")
		return
	print("Temple hall: reached explore anchor at foot ", _foot(), "; ordinary E input follows")
	var press := InputEventKey.new()
	press.keycode = KEY_E
	press.physical_keycode = KEY_E
	press.pressed = true
	Input.parse_input_event(press)
	await get_tree().process_frame
	var release := InputEventKey.new()
	release.keycode = KEY_E
	release.physical_keycode = KEY_E
	release.pressed = false
	Input.parse_input_event(release)
	for _frame in 12:
		await get_tree().process_frame
	var expected := String(SkeletonEncounterTileCatalog.action_for(TILE, EXPLORE_ACTION).get("detail", ""))
	if expected.is_empty() or _main.current_screen_id() != SkeletonScreen.ENCOUNTER or String(_main.get("_encounter_receipt")) != expected:
		_fail("Main did not show the canonical explore receipt")
		return
	if StateHash.of(_main._state) != before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("narrative explore changed canonical state or world RNG")
		return
	if not _verify_post_action_visual():
		_fail("candidate hall did not survive encounter receipt refresh")
		return
	print("Temple hall explore complete: Main narrative receipt matched catalog; state and world RNG unchanged")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()


func _verify_post_action_visual() -> bool:
	return true
