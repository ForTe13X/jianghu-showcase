extends Node
## Ordinary-input Main-host traversal of the candidate stair-to-spine route.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const MATERIAL := preload("res://docs/design/art_trials/temple_v1_macro/temple_macro_candidate_v1.gd")
const WOODLAND := preload("res://docs/design/art_trials/temple_v1_macro/temple_woodland_ground_256.png")
const TREE_CONTACT := preload("res://docs/design/art_trials/temple_v1_macro/temple_tree_contact_v1.tscn")
const TERRACE_FOUNDATION := preload("res://docs/design/art_trials/temple_v1_macro/temple_terrace_foundation_v1.tscn")
const FOREST_FRINGE := preload("res://docs/design/art_trials/temple_v1_macro/temple_forest_fringe_v17.tscn")
const FOREST_FRINGE_V18 := preload("res://docs/design/art_trials/temple_v1_macro/temple_forest_fringe_v18.tscn")
const UNDERSTORY_V18 := preload("res://docs/design/art_trials/temple_v1_macro/temple_understory_masses_v18.tscn")
const THRESHOLD_LANDING := preload("res://docs/design/art_trials/temple_v1_macro/temple_threshold_landing_v1.tscn")
const TILE := "tile.qinghe.ruined_temple"
const SAVE_DIR := "user://temple_south_route_v1_saves"
const FOOT_OFFSET := Vector2(12, 33)
const ACTIONS := ["move_left", "move_right", "move_up", "move_down"]

@export var foundation_enabled := false
@export var candidate_save_dir := SAVE_DIR
@export var optional_ground_texture: Texture2D
@export var forest_fringe_enabled := false
@export var forest_fringe_v18_enabled := false
@export var understory_v18_enabled := false
@export var threshold_landing_enabled := false

var _main: SkeletonMain
var _native: SkeletonBambooMovementPreview
var _failed := false


func _ready() -> void:
	_main = MAIN_SCENE.instantiate() as SkeletonMain
	add_child(_main)
	_main.set_save_dir(candidate_save_dir)
	_main.set_run_seed(SkeletonGameState.BASE_SEED)
	call_deferred("_run")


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
	print("Temple south route: initial foot ", _foot())
	if not await _walk_to(Vector2(1024, 745), "stair approach", 0):
		return
	var baked := MATERIAL.make_south_curve().get_baked_points()
	var targets: Array[Vector2] = []
	for index in range(0, baked.size(), 5):
		targets.append(baked[index])
	targets.append(baked[-1])
	for index in targets.size():
		if not await _walk_to(targets[index], "southbound", index):
			return
	print("Temple south route reached lower exit: ", targets.size(), " curved samples; foot ", _foot())
	for index in range(targets.size() - 1, -1, -1):
		if not await _walk_to(targets[index], "northbound return", index):
			return
	if not await _walk_to(Vector2(1024, 705), "courtyard return", 0):
		return
	_release()
	if StateHash.of(_main._state) != before_hash:
		_fail("movement changed canonical state")
		return
	if (_main.call("_get_world_rng") as RngService).snapshot_cursors() != before_rng:
		_fail("movement changed world RNG")
		return
	print("Temple south route complete: ordinary input stair-to-exit and return, canonical state and world RNG unchanged; final foot ", _foot())
	for _frame in 45:
		await get_tree().process_frame
	get_tree().quit()


func _install_candidate() -> void:
	var map := _native.get("_map") as Node2D
	var old_ground := map.get_node("Ground") as CanvasItem
	old_ground.visible = false
	var woodland := TextureRect.new()
	woodland.name = "PixelLabWoodlandGroundCandidate"
	woodland.texture = optional_ground_texture if optional_ground_texture != null else WOODLAND
	woodland.size = Vector2(2048, 1152)
	woodland.stretch_mode = TextureRect.STRETCH_TILE
	woodland.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	woodland.mouse_filter = Control.MOUSE_FILTER_IGNORE
	woodland.z_index = -11
	map.add_child(woodland)
	if understory_v18_enabled:
		map.add_child(UNDERSTORY_V18.instantiate())
	var helper := MATERIAL.new()
	map.add_child(helper._make_south_road())
	helper.free()
	if foundation_enabled:
		map.add_child(TERRACE_FOUNDATION.instantiate())
	if threshold_landing_enabled:
		map.add_child(THRESHOLD_LANDING.instantiate())
	(map.get_node("Props") as Node2D).add_child(TREE_CONTACT.instantiate())
	if forest_fringe_enabled:
		(map.get_node("Props") as Node2D).add_child(FOREST_FRINGE.instantiate())
	if forest_fringe_v18_enabled:
		(map.get_node("Props") as Node2D).add_child(FOREST_FRINGE_V18.instantiate())


func _walk_to(target: Vector2, leg: String, index: int) -> bool:
	var stalled := 0
	var previous := _foot()
	for _frame in 360:
		var player := (_native.get("_map") as Node2D).get_node("Props/PlayerActor") as CharacterBody2D
		if not bool(player.get("_window_focused")) or bool(player.get("_release_gate")):
			_release()
			get_window().grab_focus()
			await get_tree().physics_frame
			stalled = 0
			previous = _foot()
			continue
		var delta := target - _foot()
		if delta.length() <= 5.0:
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


func _set_direction(delta: Vector2) -> void:
	Input.action_press("move_left") if delta.x < -1.0 else Input.action_release("move_left")
	Input.action_press("move_right") if delta.x > 1.0 else Input.action_release("move_right")
	Input.action_press("move_up") if delta.y < -1.0 else Input.action_release("move_up")
	Input.action_press("move_down") if delta.y > 1.0 else Input.action_release("move_down")


func _release() -> void:
	for action: String in ACTIONS:
		Input.action_release(action)


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release()
	push_error("Temple south route failed: " + reason)
	get_tree().quit(1)
