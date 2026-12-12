extends "res://docs/design/art_trials/bamboo_v87_field_contact/capture_all_routes_v87.gd"
## Short Main-host route: ordinary movement to the field, shoulder check, then E.

const OUT_SHOULDER := "res://docs/design/art_trials/bamboo_v87_field_contact/east_route_shoulder_v87.png"
const OUT_RECEIPT := "res://docs/design/art_trials/bamboo_v87_field_contact/field_receipt_v87.png"


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BAMBOO_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("V87 staged Bamboo state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	var world := _main.current_screen() as SkeletonWorldScreen
	if world == null:
		_fail("V87 Main did not open World")
		return
	world.encounter_enter_requested.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bamboo_pass" or not _install_candidate():
		_fail("V87 Main did not mount the corrected Bamboo candidate")
		return
	var map := _native.get_node("BambooPass") as Node2D
	var anchors := map.get_node("ActionAnchors")
	var ids: Array[String] = []
	for anchor: Node in anchors.get_children():
		ids.append(String(anchor.name))
	ids.sort()
	if ids != ["engage", "explore", "field_forage", "forage", "hidden_cache", "talk", "trail_clue", "wild_engage", "wild_forage"]:
		_fail("V87 did not retain all nine Bamboo anchors")
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	if not await _walk_to(Vector2(1134, 570), "east_hub_approach", 0):
		return
	var routes := _load_routes()
	if routes.is_empty():
		_fail("V87 centerline data missing")
		return
	var east_points := (routes["east_exploration_branch"] as Array).slice(0, 6)
	if not await _walk_curve(_make_curve(east_points), true, "east_field_approach"):
		return
	if not await _walk_to(Vector2(1732.92, 498.61), "east_field_shoulder", 0):
		return
	_release()
	await RenderingServer.frame_post_draw
	if get_viewport().get_texture().get_image().save_png(OUT_SHOULDER) != OK:
		_fail("V87 moving shoulder frame could not be saved")
		return
	print("V87 ordinary-input east shoulder foot: ", _foot())
	if not await _walk_to(Vector2(1774, 518), "field_gate_return", 0):
		return
	_release()
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("V87 movement changed canonical state or world RNG")
		return
	if not _native.interaction_available("field_forage"):
		_fail("V87 field_forage action is not available at its existing gate")
		return
	var press := InputEventKey.new()
	press.physical_keycode = KEY_E
	press.pressed = true
	Input.parse_input_event(press)
	await get_tree().process_frame
	var release := InputEventKey.new()
	release.physical_keycode = KEY_E
	release.pressed = false
	Input.parse_input_event(release)
	await get_tree().process_frame
	encounter = _main.current_screen() as SkeletonEncounterTileScreen
	if encounter == null:
		_fail("V87 Main did not return to Bamboo after field forage")
		return
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or not _install_candidate():
		_fail("V87 candidate did not remount after field forage")
		return
	var receipt := _native.get_node("%Receipt") as Label
	if receipt == null or not receipt.visible or not receipt.text.begins_with("搜得："):
		_fail("V87 field forage did not show the canonical resource receipt")
		return
	if not SkeletonGameState.is_valid(_main._state) or StateHash.of(_main._state) == _before_hash:
		_fail("V87 field forage did not commit a valid canonical state change")
		return
	if SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE):
		_fail("V87 field forage did not advance the shared cooldown")
		return
	var saved: Variant = SaveManager.load_latest(candidate_save_dir, SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
		_fail("V87 field forage save and live state disagree")
		return
	await RenderingServer.frame_post_draw
	if get_viewport().get_texture().get_image().save_png(OUT_RECEIPT) != OK:
		_fail("V87 field receipt frame could not be saved")
		return
	print("V87 east route PASS: ordinary shoulder and field gate; nine anchors retained; E resource/cooldown/save committed through Main; candidate remounted")
	await _frames(45)
	get_tree().quit()
