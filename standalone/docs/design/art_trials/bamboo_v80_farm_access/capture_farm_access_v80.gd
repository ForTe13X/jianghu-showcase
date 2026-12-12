extends "res://docs/design/art_trials/bamboo_v79_grove_variant/capture_all_routes_v79.gd"
## Main-host service-lane traversal, entered through the normal eastern route.

const FARM_ACCESS := preload("res://docs/design/art_trials/bamboo_v80_farm_access/farmstead_access_v80.tscn")

@export var field_receipt_path := ""
@export var yard_arrival_path := ""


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
		_fail("normal Main did not mount native Bamboo")
		return
	if not _install_candidate():
		return
	var route_data := _load_routes()
	if route_data.is_empty():
		_fail("candidate route graph missing")
		return
	var hub := _make_curve(route_data["district_hub"])
	if not await _walk_curve(hub, false, "v80_hub_north"):
		return
	if not await _walk_curve(hub, true, "v80_hub_east"):
		return
	var east_points: Array = route_data["east_exploration_branch"].slice(0, 6)
	if not await _walk_curve(_make_curve(east_points), true, "v80_field_gate"):
		return
	if not _native.interaction_available("field_forage"):
		_fail("field forage unavailable at road entrance")
		return
	if not SkeletonGameState.has_scavenge_source(_main._state, BAMBOO_TILE) or not SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE):
		_fail("fresh Bamboo save has no ready field forage")
		return
	var before_action := StateHash.of(_main._state)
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
		_fail("Main did not return to Bamboo after field forage E")
		return
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or not _install_candidate():
		_fail("V80 did not remount after field forage E")
		return
	var receipt := _native.get_node("%Receipt") as Label
	if receipt == null or not receipt.visible or not receipt.text.begins_with("搜得："):
		_fail("field forage E did not show a resource receipt")
		return
	if not SkeletonGameState.is_valid(_main._state) or StateHash.of(_main._state) == before_action:
		_fail("field forage did not commit a valid state change")
		return
	if SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE):
		_fail("field forage cooldown did not advance")
		return
	var saved: Variant = SaveManager.load_latest(candidate_save_dir, SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
		_fail("field forage save and live state disagree")
		return
	await RenderingServer.frame_post_draw
	if not field_receipt_path.is_empty() and get_viewport().get_texture().get_image().save_png(field_receipt_path) != OK:
		_fail("field forage receipt screenshot failed")
		return
	print("V80 field forage E: receipt visible; valid resource/cooldown/save commit; access scene remounted")
	var committed_hash := StateHash.of(_main._state)
	var committed_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var lane_points := [Vector2(1800, 520), Vector2(1855, 525), Vector2(1880, 490), Vector2(1880, 420), Vector2(1880, 360), Vector2(1835, 336)]
	for index in lane_points.size():
		if not await _walk_to(lane_points[index], "v80_farm_lane_out", index):
			return
	await RenderingServer.frame_post_draw
	if not yard_arrival_path.is_empty() and get_viewport().get_texture().get_image().save_png(yard_arrival_path) != OK:
		_fail("farmstead yard screenshot failed")
		return
	print("V80 farmstead yard reached by ordinary input at foot ", _foot())
	await _frames(45)
	for index in lane_points.size():
		var target: Vector2 = lane_points[lane_points.size() - 1 - index]
		if not await _walk_to(target, "v80_farm_lane_return", index):
			return
	if StateHash.of(_main._state) != committed_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != committed_rng:
		_fail("lane movement changed canonical state or world RNG")
		return
	print("V80 farm lane return complete; canonical state and world RNG unchanged after forage")
	await _frames(45)
	get_tree().quit()


func _install_candidate() -> bool:
	if not super._install_candidate():
		return false
	var map := _native.get_node_or_null("BambooPass") as Node2D
	if map == null:
		_fail("V80 Bamboo map missing after base installation")
		return false
	map.add_child(FARM_ACCESS.instantiate())
	return true
