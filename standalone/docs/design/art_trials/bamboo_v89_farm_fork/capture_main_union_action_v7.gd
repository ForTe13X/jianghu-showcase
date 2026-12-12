extends "res://docs/design/art_trials/bamboo_v89_farm_fork/capture_main_union_v7.gd"
## One isolated natural Town -> Bamboo visit and one catalog E action on the
## exact serialized V88 PackedScene. The older action driver's route walker,
## receipt checks, and Battle return checks remain the shared authority.


func _run() -> void:
	await get_tree().process_frame
	var action := SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, action_id)
	if action.is_empty() or not action_id in ACTION_IDS:
		_fail("Packed V88 catalog action missing: " + action_id)
		return
	if not await _natural_bamboo_arrival():
		return
	var before_mount_hash := StateHash.of(_main._state)
	var before_mount_save := _main._peek_save() as Dictionary
	var before_mount_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	_main.set_encounter_map_override(BAMBOO_TILE, CANDIDATE)
	var world := _main.current_screen() as SkeletonWorldScreen
	world.encounter_enter_requested.emit()
	await _frames(3)
	if not _mount_and_check():
		return
	if StateHash.of(_main._state) != before_mount_hash or _main._peek_save() != before_mount_save \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_mount_rng:
		_fail(action_id + " PackedScene mount changed state, save, or world RNG")
		return
	print("V89 UNION V7 ACTION MOUNT ", action_id, " scene=", CANDIDATE.resource_path,
		" state=", before_mount_hash, " world_rng=", before_mount_rng)
	await _frames(15)
	if not await _save_frame("entry"):
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var before_approach_save := _main._peek_save() as Dictionary
	var battles_before := SkeletonGameState.battles_fought(_main._state)
	var seed_before := SkeletonGameState.next_seed(_main._state)
	if not await _approach_action():
		return
	if not await _follow_live_anchor():
		return
	_release()
	if StateHash.of(_main._state) != _before_hash or _main._peek_save() != before_approach_save \
			or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail(action_id + " ordinary approach changed state, save, or world RNG")
		return
	if not _native.interaction_available(action_id):
		_fail(action_id + " unavailable at reached anchor")
		return
	if String(action["kind"]) == "scavenge" and (not SkeletonGameState.has_scavenge_source(_main._state, BAMBOO_TILE) \
			or not SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE)):
		_fail(action_id + " shared Bamboo source is unavailable")
		return
	if not await _save_frame("approach"):
		return
	print("V89 UNION V7 ACTION REACHED ", action_id, " kind=", action["kind"],
		" foot=", _foot(), " anchor=", _anchor().global_position,
		" state/save/world RNG unchanged")
	await _press_key(KEY_E)
	if String(action["kind"]) == "battle":
		if not await _check_battle(action, battles_before, seed_before):
			return
	else:
		if not await _check_encounter_result(action):
			return
	var now_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var saved_state := _main._peek_save() as Dictionary
	if saved_state != _main._state or not SkeletonGameState.is_valid(_main._state):
		_fail(action_id + " final live/save state differs or is invalid")
		return
	if SkeletonGameState.encode_rng_cursors(now_rng) != _main._state.get(SkeletonGameState.RNG_CURSORS_KEY, {}):
		_fail(action_id + " final world RNG cursors differ from saved state")
		return
	print("V89 UNION V7 ACTION PASS ", action_id, " kind=", action["kind"],
		" state=", StateHash.of(_main._state), " world_rng_before=", _before_rng,
		" world_rng_after=", now_rng, " save matches; exact scene remount checked")
	await _frames(35)
	get_tree().quit()


func _natural_bamboo_arrival() -> bool:
	if _main.current_screen_id() != SkeletonScreen.MENU:
		_fail("fresh Main did not start at Menu")
		return false
	if not await _activate(_main.current_screen().get_node("%NewGame") as Button):
		return false
	if _main.current_screen_id() != SkeletonScreen.TOWN:
		_fail("New Game did not open Town")
		return false
	var town := _main.current_screen() as SkeletonQingheTownScreen
	for _step in 4:
		await _press_key(KEY_A)
	await _press_key(KEY_E)
	if _main.current_screen_id() == SkeletonScreen.TOWN and bool(town.get("_detail").visible):
		if not await _activate(town.get("_site_action") as Button):
			return false
	if _main.current_screen_id() != SkeletonScreen.JOURNEY:
		_fail("ordinary Town west gate did not open Bamboo Journey")
		return false
	if not await _activate(_main.current_screen().get_node("%Continue") as Button):
		return false
	if not _saved_at(BAMBOO_TILE) or _main.current_screen_id() != SkeletonScreen.WORLD:
		_fail("ordinary Town-to-Bamboo travel did not save a World arrival")
		return false
	print("V89 UNION V7 ACTION ARRIVAL ", action_id, " tile=", _main._state.get("player_tile"),
		" satiety=", _main._state.get("satiety"), " state/save=", StateHash.of(_main._state))
	return await _save_frame("world_arrival")
