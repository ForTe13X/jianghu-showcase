extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_south_route_v1.gd"
## Main-host west-wing approach and canonical storyteller conversation.

const CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v17.tscn")
const TALK_ACTION := "talk"


func _ready() -> void:
	super._ready()
	_main.set_encounter_map_override(TILE, CANDIDATE_MAP)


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
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "temple_wood":
		_fail("Main did not mount native Temple")
		return
	var map := _native.get("_map") as Node2D
	if map.get_node_or_null("WestContact") == null or map.get_node_or_null("EastContact") == null:
		_fail("V17 contact layers missing")
		return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var approach := [Vector2(1024, 745), Vector2(904, 735), Vector2(902, 625)]
	for index in approach.size():
		if not await _walk_to(approach[index], "west storyteller approach", index):
			return
	if not await _follow_talk_anchor():
		return
	_release()
	if StateHash.of(_main._state) != before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("west approach changed canonical state or world RNG")
		return
	if not _native.interaction_available(TALK_ACTION):
		_fail("talk unavailable at foot " + str(_foot()))
		return
	print("Temple V17 west talk: reached foot ", _foot(), "; ordinary E follows")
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
	var expected := String(SkeletonEncounterTileCatalog.action_for(TILE, TALK_ACTION).get("detail", ""))
	if expected.is_empty() or _main.current_screen_id() != SkeletonScreen.ENCOUNTER or String(_main.get("_encounter_receipt")) != expected:
		_fail("Main did not show canonical talk receipt")
		return
	if StateHash.of(_main._state) != before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("talk changed canonical state or world RNG")
		return
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	var refreshed_view := refreshed.get("_native_view") as SkeletonBambooMovementPreview
	var refreshed_map := refreshed_view.get("_map") as Node2D
	if refreshed_map.get_node_or_null("WestContact") == null or refreshed_map.get_node_or_null("EastContact") == null or refreshed_map.get_node_or_null("WestWingPro") == null:
		_fail("candidate art missing after talk receipt refresh")
		return
	print("Temple V17 west talk complete: exact catalog receipt, both contacts persisted, state and world RNG unchanged")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()


func _follow_talk_anchor() -> bool:
	var anchor := (_native.get("_map") as Node2D).get_node("ActionAnchors/talk") as SkeletonInteractionAnchor
	var stalled := 0
	var previous := _foot()
	for _frame in 540:
		if _native.interaction_available(TALK_ACTION) and _foot().distance_to(anchor.global_position) < 24.0:
			_release()
			return true
		var player := (_native.get("_map") as Node2D).get_node("Props/PlayerActor") as CharacterBody2D
		if not bool(player.get("_window_focused")) or bool(player.get("_release_gate")):
			_release()
			get_window().grab_focus()
			await get_tree().physics_frame
			stalled = 0
			previous = _foot()
			continue
		_set_direction(anchor.global_position - _foot())
		await get_tree().physics_frame
		var current := _foot()
		stalled = stalled + 1 if current.distance_to(previous) < 0.01 else 0
		previous = current
		if stalled > 36:
			_fail("stalled following talk anchor at " + str(current) + "; anchor " + str(anchor.global_position))
			return false
	_fail("talk anchor not reached; foot " + str(_foot()) + "; anchor " + str(anchor.global_position))
	return false
