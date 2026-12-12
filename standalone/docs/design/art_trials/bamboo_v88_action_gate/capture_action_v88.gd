extends "res://docs/design/art_trials/bamboo_v88_district_edge/capture_all_routes_v88.gd"
## One fresh Main save and one ordinary E action per Movie Maker run.
## The same complete V88 installer is used for every action, including remounts.

@export_enum("talk", "explore", "forage", "engage", "trail_clue", "wild_forage", "field_forage", "wild_engage", "hidden_cache") var action_id := "explore"

const OUT_DIR := "res://docs/design/art_trials/bamboo_v88_action_gate/"
const ACTION_IDS := ["engage", "explore", "field_forage", "forage", "hidden_cache", "talk", "trail_clue", "wild_engage", "wild_forage"]


func _run() -> void:
	await get_tree().process_frame
	var action := SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, action_id)
	if action.is_empty() or not action_id in ACTION_IDS:
		_fail("V88 action is missing from the Bamboo catalog: " + action_id)
		return
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BAMBOO_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("V88 staged Bamboo state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	var world := _main.current_screen() as SkeletonWorldScreen
	if world == null:
		_fail("V88 Main did not open World")
		return
	world.encounter_enter_requested.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	if not _mount_and_check():
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var battles_before := SkeletonGameState.battles_fought(_main._state)
	var seed_before := SkeletonGameState.next_seed(_main._state)
	if not await _approach_action():
		return
	if not await _follow_live_anchor():
		return
	_release()
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("V88 " + action_id + " approach changed canonical state or world RNG")
		return
	if not _native.interaction_available(action_id):
		_fail("V88 " + action_id + " unavailable at foot " + str(_foot()))
		return
	if String(action["kind"]) == "scavenge" and (not SkeletonGameState.has_scavenge_source(_main._state, BAMBOO_TILE) or not SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE)):
		_fail("V88 " + action_id + " shared Bamboo source is unavailable")
		return
	if not await _save_frame("approach"):
		return
	print("V88 ACTION REACHED ", action_id, " kind=", action["kind"], " foot=", _foot(), " anchor=", _anchor().global_position)
	await _press_key(KEY_E)
	if String(action["kind"]) == "battle":
		if not await _check_battle(action, battles_before, seed_before):
			return
	else:
		if not await _check_encounter_result(action):
			return
	print("V88 ACTION PASS ", action_id, " kind=", action["kind"], " catalog authority, ordinary E, remount/save checked")
	await _frames(45)
	get_tree().quit()


func _mount_and_check() -> bool:
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview if encounter != null else null
	if _native == null or _native.biome_profile() != "bamboo_pass" or not _install_candidate():
		_fail("V88 Main did not mount the complete Bamboo candidate")
		return false
	var map := _native.get_node("BambooPass") as Node2D
	var ids: Array[String] = []
	for anchor_node: Node in map.get_node("ActionAnchors").get_children():
		var anchor := anchor_node as SkeletonInteractionAnchor
		if anchor == null:
			_fail("V88 has a non-anchor child under ActionAnchors")
			return false
		ids.append(String(anchor.name))
		var catalog_action := SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, String(anchor.name))
		if catalog_action.is_empty() or anchor.action_id != String(anchor.name) or anchor.action_label != String(catalog_action["label"]) or anchor.action_kind != String(catalog_action["kind"]) or anchor.actor_name != String(catalog_action.get("actor_name", "")):
			_fail("V88 anchor differs from catalog: " + String(anchor.name))
			return false
	ids.sort()
	if ids != ACTION_IDS:
		_fail("V88 live action inventory differs from all nine catalog IDs: " + str(ids))
		return false
	return true


func _approach_action() -> bool:
	var routes := _load_routes()
	if routes.is_empty():
		_fail("V88 centerline data missing")
		return false
	match action_id:
		"talk":
			return await _walk_waypoints([Vector2(978, 608)], "talk")
		"explore":
			return await _walk_waypoints([Vector2(978, 608), Vector2(978, 570), Vector2(1010, 570), Vector2(1050, 570), Vector2(1112, 568), Vector2(1112, 530)], "explore")
		"forage":
			return await _walk_waypoints([Vector2(978, 608), Vector2(928, 608), Vector2(892, 632)], "forage")
		"engage":
			return await _walk_waypoints([Vector2(978, 608), Vector2(978, 570), Vector2(1010, 570), Vector2(1050, 570), Vector2(1134, 570)], "engage")
		"trail_clue":
			if not await _walk_curve(_make_curve(routes["district_hub"]), false, "clue_hub"):
				return false
			if not await _walk_curve(_make_curve(routes["north_to_district"]), false, "clue_north"):
				return false
			return await _walk_to(Vector2(988, 182), "clue_gate", 0)
		"wild_forage":
			return await _walk_curve(_make_curve(routes["west_exploration_branch"]), true, "wild_forage_west")
		"field_forage":
			if not await _walk_to(Vector2(1134, 570), "field_hub", 0):
				return false
			if not await _walk_curve(_make_curve((routes["east_exploration_branch"] as Array).slice(0, 6)), true, "field_east"):
				return false
			return await _walk_to(Vector2(1774, 518), "field_gate", 0)
		"wild_engage":
			if not await _walk_to(Vector2(1134, 570), "wild_engage_hub", 0):
				return false
			return await _walk_curve(_make_curve((routes["east_exploration_branch"] as Array).slice(0, 9)), true, "wild_engage_east")
		"hidden_cache":
			if not await _walk_to(Vector2(1134, 570), "cache_hub", 0):
				return false
			if not await _walk_curve(_make_curve(routes["east_exploration_branch"]), true, "cache_east"):
				return false
			return await _walk_waypoints([Vector2(1750, 970), Vector2(1790, 1000)], "cache_gate")
	_fail("V88 action route missing: " + action_id)
	return false


func _walk_waypoints(points: Array, route_name: String) -> bool:
	for index in points.size():
		if not await _walk_to(points[index], route_name, index):
			return false
	return true


func _anchor() -> SkeletonInteractionAnchor:
	return _native.get_node("BambooPass/ActionAnchors/" + action_id) as SkeletonInteractionAnchor


func _follow_live_anchor() -> bool:
	var anchor := _anchor()
	var stalled := 0
	var previous := _foot()
	for _frame in 540:
		if _native.interaction_available(action_id) and _foot().distance_to(anchor.global_position) < 24.0:
			_release()
			return true
		var body := _native.get_node("BambooPass/Props/PlayerActor") as CharacterBody2D
		if not bool(body.get("_window_focused")) or bool(body.get("_release_gate")):
			_release()
			get_window().grab_focus()
			await get_tree().physics_frame
			stalled = 0
			previous = _foot()
			continue
		_set_directional_input(anchor.global_position - _foot())
		await get_tree().physics_frame
		var current := _foot()
		stalled = stalled + 1 if current.distance_to(previous) < 0.01 else 0
		previous = current
		if stalled > 36:
			_release()
			_fail("V88 " + action_id + " stalled at " + str(current) + "; anchor " + str(anchor.global_position))
			return false
	_release()
	_fail("V88 " + action_id + " live anchor not reached; foot " + str(_foot()) + "; anchor " + str(anchor.global_position))
	return false


func _check_encounter_result(action: Dictionary) -> bool:
	if not _mount_and_check():
		return false
	var receipt := _native.get_node("%Receipt") as Label
	if receipt == null or not receipt.visible:
		_fail("V88 " + action_id + " receipt is absent")
		return false
	var saved: Variant = SaveManager.load_latest(candidate_save_dir, SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
		_fail("V88 " + action_id + " live/save states disagree")
		return false
	if String(action["kind"]) == "narrative":
		if receipt.text != String(action["detail"]) or StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
			_fail("V88 " + action_id + " narrative receipt or state/RNG differs")
			return false
	else:
		if not receipt.text.begins_with("搜得：") or not SkeletonGameState.is_valid(_main._state) or StateHash.of(_main._state) == _before_hash or SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE):
			_fail("V88 " + action_id + " resource receipt/cooldown/state differs")
			return false
	return await _save_frame("result")


func _check_battle(action: Dictionary, battles_before: int, seed_before: int) -> bool:
	for _frame in 12:
		await get_tree().process_frame
	if _main.current_screen_id() != SkeletonScreen.BATTLE:
		_fail("V88 " + action_id + " E did not enter canonical Battle")
		return false
	var battle := _main.current_screen() as SkeletonBattleScreen
	if battle == null or String(battle.get("_world_encounter_id")) != String(action["encounter_id"]) or String(battle.get("_return_screen")) != SkeletonScreen.ENCOUNTER or (battle.get("_report") as Dictionary).is_empty():
		_fail("V88 " + action_id + " Battle context does not match catalog/Encounter return")
		return false
	if not SkeletonGameState.is_valid(_main._state) or SkeletonGameState.battles_fought(_main._state) != battles_before + 1 or SkeletonGameState.next_seed(_main._state) != seed_before + 1:
		_fail("V88 " + action_id + " battle authority did not commit valid progress")
		return false
	var saved: Variant = SaveManager.load_latest(candidate_save_dir, SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
		_fail("V88 " + action_id + " Battle live/save states disagree")
		return false
	if not await _save_frame("result"):
		return false
	await _press_key(KEY_ENTER)
	for _frame in 8:
		await get_tree().process_frame
	if not _mount_and_check():
		_fail("V88 " + action_id + " could not remount Bamboo after Battle Back")
		return false
	return StateHash.of(_main._state) == StateHash.of(saved)


func _press_key(key: Key) -> void:
	var press := InputEventKey.new()
	press.keycode = key
	press.physical_keycode = key
	press.pressed = true
	Input.parse_input_event(press)
	await get_tree().process_frame
	var release := InputEventKey.new()
	release.keycode = key
	release.physical_keycode = key
	release.pressed = false
	Input.parse_input_event(release)
	await get_tree().process_frame


func _save_frame(stage: String) -> bool:
	_release()
	await RenderingServer.frame_post_draw
	var path := OUT_DIR + stage + "_" + action_id + "_v88.png"
	if get_viewport().get_texture().get_image().save_png(path) != OK:
		_fail("V88 action frame could not be saved: " + path)
		return false
	return true
