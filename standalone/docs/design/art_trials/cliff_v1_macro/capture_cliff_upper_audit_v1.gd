extends "res://docs/design/art_trials/escort_v1_macro/capture_escort_east_milestone_v6.gd"
## Real Main-host ordinary-input audit of the normal Cliff painted stair and upper approach.

const CLIFF_TILE := "tile.qinghe.stone_buddha_cliff"
const CLIFF_SAVE_DIR := "user://cliff_upper_audit_v1_saves"
@export var use_candidate := false
@export var corrected_ascent := false
@export var audit_void_gate := false
@export var audit_roof_gate := false
@export var press_upper_action := ""
@export var required_extra_node_path := ""
@export var press_district_action := ""
@export var trigger_upper_battle := false
@export var required_north_art := false
@export var required_north_art_node_name := "CliffNorthPixelLabV13"
@export var required_west_wall_after_refresh := false
@export var required_west_wall_on_mount := false


func _run() -> void:
	await get_tree().process_frame
	_main.set_save_dir(CLIFF_SAVE_DIR)
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = CLIFF_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Cliff state invalid")
		return
	if use_candidate and candidate_scene != null:
		_main.set_encounter_map_override(CLIFF_TILE, candidate_scene)
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "cliff_approach":
		_fail("Main did not mount native Cliff")
		return
	if required_west_wall_on_mount:
		var mounted_wall := (_native.get("_map") as Node2D).get_node_or_null(
			"CliffWestWallPixelLabV19/WestWall") as Sprite2D
		if mounted_wall == null or mounted_wall.texture == null:
			_fail("V19 west wall texture not loaded on Encounter mount")
			return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var ascent := [Vector2(1102, 687), Vector2(1110, 640), Vector2(1142, 574),
		Vector2(1222, 528), Vector2(1276, 474), Vector2(1380, 414),
		Vector2(1450, 346), Vector2(1510, 250)]
	if corrected_ascent:
		ascent = [Vector2(1102, 687), Vector2(1110, 640), Vector2(1142, 574),
			Vector2(1222, 528), Vector2(1300, 564), Vector2(1360, 550),
			Vector2(1400, 535), Vector2(1450, 430), Vector2(1510, 295)]
	for index in ascent.size():
		if not await _walk_to(ascent[index], "Cliff upper ascent", index):
			return
		if index == 1 and press_district_action == "talk":
			await _press_and_verify_upper_action("talk", before_hash, before_rng)
			return
		if index == 2 and press_district_action == "explore":
			await _press_and_verify_upper_action("explore", before_hash, before_rng)
			return
		if index == 3 and trigger_upper_battle:
			await _press_and_verify_upper_battle(before_hash, before_rng)
			return
		if corrected_ascent and index == 4 and not _native.interaction_available("forage"):
			_fail("relocated incense unavailable at " + str(_foot()))
			return
		if corrected_ascent and index == 4 and press_upper_action == "forage":
			await _press_and_verify_upper_action("forage", before_hash, before_rng)
			return
		if corrected_ascent and index == 4 and audit_roof_gate:
			var before_roof := _foot()
			Input.action_press("move_up")
			for _frame in 90:
				await get_tree().physics_frame
			_release()
			var upward := before_roof.y - _foot().y
			if upward > 75.0:
				_fail("shrine roof still traversable: upward displacement " + str(upward))
				return
			print("Cliff shrine roof gate stopped upward movement after ", upward, " px")
			if not await _walk_to(ascent[index], "return from roof gate", index):
				return
	_release()
	if not _native.interaction_available("trail_clue"):
		_fail("upper inscription unavailable at " + str(_foot()))
		return
	if StateHash.of(_main._state) != before_hash or \
			(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("upper movement changed canonical state or world RNG")
		return
	if press_upper_action == "trail_clue":
		await _press_and_verify_upper_action("trail_clue", before_hash, before_rng)
		return
	print("Cliff upper ascent complete at ", _foot(), " with clue available and state/RNG unchanged")
	if audit_void_gate:
		var before_gate := _foot()
		Input.action_press("move_left")
		for _frame in 90:
			await get_tree().physics_frame
		_release()
		var after_gate := _foot()
		var leftward := before_gate.x - after_gate.x
		if leftward > 65.0:
			_fail("upper ravine still traversable: leftward displacement " + str(leftward))
			return
		print("Cliff upper ravine gate stopped leftward movement after ", leftward, " px")
	for _frame in 60:
		await get_tree().process_frame
	get_tree().quit()


func _press_and_verify_upper_action(action_id: String, before_hash: String,
		before_rng: Dictionary) -> void:
	_release()
	if not _native.interaction_available(action_id) or \
			StateHash.of(_main._state) != before_hash or \
			(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail(action_id + " approach or prompt changed before E")
		return
	var action := SkeletonEncounterTileCatalog.action_for(CLIFF_TILE, action_id)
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
	if _main.current_screen_id() != SkeletonScreen.ENCOUNTER:
		_fail(action_id + " did not return to Cliff Encounter")
		return
	var receipt := String(_main.get("_encounter_receipt"))
	if String(action.get("kind", "")) == "narrative":
		if receipt != String(action.get("detail", "")) or \
				StateHash.of(_main._state) != before_hash or \
				(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
			_fail(action_id + " narrative receipt/state/RNG mismatch")
			return
	elif String(action.get("kind", "")) == "scavenge":
		if not receipt.begins_with("搜得：") or \
				StateHash.of(_main._state) == before_hash or \
				not SkeletonGameState.is_valid(_main._state) or \
				SkeletonGameState.can_scavenge(_main._state, CLIFF_TILE):
			_fail(action_id + " canonical scavenge/cooldown mismatch: " + receipt)
			return
		var saved: Variant = SaveManager.load_latest(CLIFF_SAVE_DIR,
			SkeletonGameState.save_state_migrations())
		if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
			_fail(action_id + " saved state differs from live state")
			return
	else:
		_fail(action_id + " unexpected catalog kind")
		return
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	_native = refreshed.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or (_native.get("_map") as Node2D).get_node_or_null("CliffBridgeArtV8") == null:
		_fail(action_id + " did not preserve V8 scene after refresh")
		return
	if not required_extra_node_path.is_empty():
		var component := (_native.get("_map") as Node2D).get_node_or_null(required_extra_node_path)
		if component == null or \
				(component.get_node_or_null("UpperRockFace") as Sprite2D) == null or \
				(component.get_node("UpperRockFace") as Sprite2D).texture == null:
			_fail(action_id + " lost required scene art " + required_extra_node_path)
			return
	if required_north_art:
		var north := (_native.get("_map") as Node2D).get_node_or_null(
			required_north_art_node_name + "/NorthRockAndRearShrine") as Sprite2D
		if north == null or north.texture == null:
			_fail(action_id + " lost loaded " + required_north_art_node_name + " rock after refresh")
			return
	if required_west_wall_after_refresh:
		var west_wall := (_native.get("_map") as Node2D).get_node_or_null(
			"CliffWestWallPixelLabV19/WestWall") as Sprite2D
		if west_wall == null or west_wall.texture == null:
			_fail(action_id + " lost loaded V19 west wall after refresh")
			return
	print("Cliff upper ", action_id, " E complete: ", receipt,
		"; valid state, canonical authority and scene persistence")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()


func _press_and_verify_upper_battle(before_hash: String,
		before_rng: Dictionary) -> void:
	_release()
	for attempt in 4:
		if _native.interaction_available("engage"):
			break
		var anchor := (_native.get("_map") as Node2D).get_node("ActionAnchors/engage") as SkeletonInteractionAnchor
		if not await _walk_to(anchor.global_position, "moving upper arhat", attempt):
			return
	if not _native.interaction_available("engage") or \
			StateHash.of(_main._state) != before_hash or \
			(_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("upper arhat approach/prompt changed before E")
		return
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
	if _main.current_screen_id() != SkeletonScreen.BATTLE or \
			String(_main._state.get("player_tile", "")) != CLIFF_TILE or \
			not SkeletonGameState.is_valid(_main._state):
		_fail("upper arhat E did not enter valid same-tile Battle")
		return
	var battle := _main.current_screen() as SkeletonBattleScreen
	if battle == null or \
			String((battle.get("_setup_dict") as Dictionary).get("id", "")) != "encounter.qinghe.stone_arhat" or \
			String((battle.get("_report") as Dictionary).get("encounter_id", "")) != "encounter.qinghe.stone_arhat" or \
			String(battle.get("_world_encounter_id")) != "enc.qinghe.stone_arhat":
		_fail("upper arhat Battle binding mismatch")
		return
	print("Cliff upper arhat engage E entered valid declared same-tile Battle")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()
