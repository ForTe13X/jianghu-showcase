extends "res://docs/design/art_trials/temple_v1_macro/capture_temple_south_route_v1.gd"
## Ordinary-input east-courtyard battle interaction on the complete V12 map.

const CANDIDATE_MAP := preload("res://docs/design/art_trials/temple_v1_macro/temple_runtime_candidate_v12.tscn")
const EAST_ACTION := "engage"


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
	if map.get_node_or_null("EastWingPro") == null:
		_fail("V12 east wing missing")
		return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var approach := [Vector2(1024, 705), Vector2(1124, 695), Vector2(1150, 650)]
	for index in approach.size():
		if not await _walk_to(approach[index], "east battle approach", index):
			return
	if not await _follow_east_anchor():
		return
	_release()
	if StateHash.of(_main._state) != before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("east approach changed canonical state or world RNG")
		return
	if not _native.interaction_available(EAST_ACTION):
		_fail("east battle anchor unavailable at foot " + str(_foot()))
		return
	print("Temple V12 east engage: reached foot ", _foot(), "; ordinary E follows")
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
	if _main.current_screen_id() != SkeletonScreen.BATTLE or not SkeletonGameState.is_valid(_main._state):
		_fail("E did not enter valid canonical Battle")
		return
	print("Temple V12 east engage complete: Main entered canonical Battle from new east-wing courtyard")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()


func _follow_east_anchor() -> bool:
	var anchor := (_native.get("_map") as Node2D).get_node("ActionAnchors/engage") as SkeletonInteractionAnchor
	var stalled := 0
	var previous := _foot()
	for _frame in 540:
		if _native.interaction_available(EAST_ACTION) and _foot().distance_to(anchor.global_position) < 24.0:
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
			_fail("stalled following east anchor at " + str(current) + "; anchor " + str(anchor.global_position))
			return false
	_fail("east anchor not reached; foot " + str(_foot()) + "; anchor " + str(anchor.global_position))
	return false
