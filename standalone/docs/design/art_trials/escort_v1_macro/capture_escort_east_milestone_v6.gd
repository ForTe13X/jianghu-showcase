extends Node
## Main-host candidate movement and canonical E at the east milestone.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const CANDIDATE := preload("res://docs/design/art_trials/escort_v1_macro/escort_region_candidate_v6.tscn")
const LANDSCAPE = preload("res://docs/design/art_trials/escort_v1_macro/escort_landscape_v4.gd")
const TILE := "tile.qinghe.abandoned_escort"
const ACTION := "trail_clue"
const SAVE_DIR := "user://escort_east_milestone_v6_saves"
const FOOT_OFFSET := Vector2(12, 33)
const MOVEMENT := ["move_left", "move_right", "move_up", "move_down"]

@export var candidate_scene: PackedScene = CANDIDATE
@export var require_milestone := false

var _main: SkeletonMain
var _native: SkeletonBambooMovementPreview
var _failed := false


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	add_child(_main)
	_main.set_save_dir(SAVE_DIR)
	_main.set_run_seed(SkeletonGameState.BASE_SEED)
	call_deferred("_run")


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("staged Escort state invalid")
		return
	_main.set_encounter_map_override(TILE, candidate_scene)
	_main.call("_persist")
	_main.call("_goto_encounter")
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "escort_farmland":
		_fail("Main did not mount native Escort")
		return
	if (_native.get("_map") as Node2D).get_node_or_null("WangGroundV5") == null:
		_fail("candidate ground not mounted")
		return
	if require_milestone and not _milestone_present():
		_fail("candidate milestone or its footprint not mounted")
		return
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var gate := [Vector2(1024, 745), Vector2(1024, 780), Vector2(1050, 850)]
	for index in gate.size():
		if not await _walk_to(gate[index], "south gate", index):
			return
	var baked: PackedVector2Array = LANDSCAPE.east_route().get_baked_points()
	var targets: Array[Vector2] = []
	for index in range(0, baked.size(), 7):
		targets.append(baked[index])
	targets.append(baked[-1])
	for index in targets.size():
		if not await _walk_to(targets[index], "east milestone", index):
			return
	_release()
	if StateHash.of(_main._state) != before_hash:
		_fail("approach changed canonical state")
		return
	if (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("approach changed world RNG")
		return
	if not _native.interaction_available(ACTION):
		_fail("milestone action unavailable at " + str(_foot()))
		return
	print("Escort milestone: reached ", _foot(), " in ", targets.size(), " Bezier samples, pressing E")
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
	var expected := String(SkeletonEncounterTileCatalog.action_for(TILE, ACTION)["detail"])
	if String(_main.get("_encounter_receipt")) != expected:
		_fail("canonical milestone receipt mismatch")
		return
	if StateHash.of(_main._state) != before_hash:
		_fail("narrative changed canonical state")
		return
	if (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("narrative changed world RNG")
		return
	var refreshed := _main.current_screen() as SkeletonEncounterTileScreen
	_native = refreshed.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or (_native.get("_map") as Node2D).get_node_or_null("WangGroundV5") == null:
		_fail("candidate ground disappeared after E")
		return
	if require_milestone and not _milestone_present():
		_fail("candidate milestone disappeared after E")
		return
	print("Escort milestone complete: normal Main-host input, exact catalog receipt, state/RNG unchanged, candidate persisted")
	for _frame in 90:
		await get_tree().process_frame
	get_tree().quit()


func _walk_to(target: Vector2, leg: String, index: int) -> bool:
	var stalled := 0
	var previous := _foot()
	for _frame in 450:
		var player := (_native.get("_map") as Node2D).get_node("Props/PlayerActor") as CharacterBody2D
		if not bool(player.get("_window_focused")) or bool(player.get("_release_gate")):
			_release()
			get_window().grab_focus()
			await get_tree().physics_frame
			stalled = 0
			previous = _foot()
			continue
		var delta := target - _foot()
		if delta.length() <= 7.0:
			_release()
			return true
		_set_direction(delta)
		await get_tree().physics_frame
		var current := _foot()
		stalled = stalled + 1 if current.distance_to(previous) < 0.01 else 0
		previous = current
		if stalled > 36:
			_fail("stalled on " + leg + " sample " + str(index) + " at " + str(current) + " before " + str(target))
			return false
	_fail("deadline on " + leg + " sample " + str(index) + " at " + str(_foot()) + " before " + str(target))
	return false


func _foot() -> Vector2:
	return _native.player_position() + FOOT_OFFSET


func _milestone_present() -> bool:
	var map := _native.get("_map") as Node2D
	var prop := map.get_node_or_null("Props/EastMilestone") as SkeletonWorldProp
	return prop != null and prop.texture != null and prop.get_node("Body").get_child_count() > 0


func _set_direction(delta: Vector2) -> void:
	Input.action_press("move_left") if delta.x < -1.0 else Input.action_release("move_left")
	Input.action_press("move_right") if delta.x > 1.0 else Input.action_release("move_right")
	Input.action_press("move_up") if delta.y < -1.0 else Input.action_release("move_up")
	Input.action_press("move_down") if delta.y > 1.0 else Input.action_release("move_down")


func _release() -> void:
	for action: String in MOVEMENT:
		Input.action_release(action)


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release()
	push_error("Escort milestone failed: " + reason)
	get_tree().quit(1)
