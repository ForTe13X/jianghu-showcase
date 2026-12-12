extends Node
## Main-host, ordinary-input test that follows the candidate Bézier centerlines.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/bamboo_bezier_macro_layers_v7.gd")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const SAVE_DIR := "user://bamboo_bezier_curve_route_v7_saves"
const FOOT_OFFSET := Vector2(12, 33)
const ACTIONS := ["move_left", "move_right", "move_up", "move_down"]
const SAMPLE_STRIDE := 8 # Curve2D is baked at 3 px; targets are about 24 px apart.

@export var optional_ground_overlay: Texture2D
@export var optional_south_overlay: Texture2D
@export var optional_upper_east_overlay: Texture2D

var _main: SkeletonMain
var _native: SkeletonBambooMovementPreview
var _before_hash := ""
var _before_rng: Dictionary = {}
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
		_fail("normal Main did not mount the native Bamboo map")
		return
	var map := _native.get_node("BambooPass") as Node2D
	LAYERS.install(map)
	if not LAYERS.install_candidate_ground(map):
		_fail("V7 candidate district ground did not mount")
		return
	if optional_ground_overlay != null:
		var seam := Sprite2D.new()
		seam.name = "OptionalCandidateTerrainSeam"
		seam.texture = optional_ground_overlay
		seam.centered = false
		seam.position = Vector2(518, 320)
		seam.z_index = -1
		seam.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(seam)
	if optional_south_overlay != null:
		var south_seam := Sprite2D.new()
		south_seam.name = "OptionalCandidateSouthTerrainSeam"
		south_seam.texture = optional_south_overlay
		south_seam.centered = false
		south_seam.position = Vector2(530, 570)
		south_seam.z_index = -1
		south_seam.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(south_seam)
	if optional_upper_east_overlay != null:
		var upper_east := Sprite2D.new()
		upper_east.name = "OptionalCandidateUpperEastTerrainSeam"
		upper_east.texture = optional_upper_east_overlay
		upper_east.centered = false
		upper_east.position = Vector2(960, 320)
		upper_east.z_index = -1
		upper_east.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		map.add_child(upper_east)
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	print("V7 west loop audit: Main-host actor follows the district connector and southwest return via ordinary movement. Initial foot: ", _foot())
	var route_data := _load_routes()
	if route_data.is_empty():
		_fail("could not load candidate centerlines")
		return
	var route_curves: Dictionary = {}
	for route_name: String in ["north_to_district", "district_hub", "district_to_south", "west_exploration_branch", "east_exploration_branch"]:
		route_curves[route_name] = _make_curve(route_data[route_name])
	var loop_file := FileAccess.open("res://docs/design/QINGHE_BAMBOO_MACRO_ROUTE_V7.json", FileAccess.READ)
	if loop_file == null:
		_fail("V7 loop plan could not be loaded")
		return
	var loop_plan: Variant = JSON.parse_string(loop_file.get_as_text())
	if not loop_plan is Dictionary:
		_fail("V7 loop plan is malformed")
		return
	var inner := _make_curve(loop_plan["west_loop_inner_centerline"])
	if not await _walk_curve(inner, true, "west_loop_inner"):
		return
	if not await _walk_curve(route_curves["west_exploration_branch"], false, "west_loop_return"):
		return
	_release()
	if StateHash.of(_main._state) != _before_hash:
		_fail("ordinary-input curve traversal changed canonical state")
		return
	if (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("ordinary-input curve traversal changed world RNG")
		return
	print("V7 west loop audit complete: inner district entrance and outer return reached; final foot ", _foot(), "; canonical state and world RNG unchanged")
	await _frames(45)
	get_tree().quit()


func _walk_curve(curve: Curve2D, forward: bool, route_name: String) -> bool:
	var baked: PackedVector2Array = curve.get_baked_points()
	if baked.size() < 2:
		_fail(route_name + " has too few baked samples")
		return false
	var start_index := 0 if forward else baked.size() - 1
	var end_index := baked.size() - 1 if forward else 0
	var targets := _sample_targets(baked, start_index, end_index)
	for target_index in targets.size():
		if not await _walk_to(targets[target_index], route_name, target_index):
			return false
	print("Bezier route reached: ", route_name, " (", targets.size(), " ordinary-input samples), foot ", _foot())
	return true


func _sample_targets(points: PackedVector2Array, start_index: int, end_index: int) -> Array[Vector2]:
	var targets: Array[Vector2] = []
	var direction := 1 if end_index > start_index else -1
	var index := start_index
	while index != end_index:
		targets.append(points[index])
		index += direction * SAMPLE_STRIDE
		if direction > 0:
			index = mini(index, end_index)
		else:
			index = maxi(index, end_index)
	targets.append(points[end_index])
	return targets


func _walk_to(target: Vector2, route_name: String, sample_index: int) -> bool:
	var stalled_frames := 0
	var previous := _foot()
	for _frame in 360:
		var delta := target - _foot()
		if delta.length() <= 5.0:
			_release()
			return true
		_set_directional_input(delta)
		await get_tree().physics_frame
		var current := _foot()
		if current.distance_to(previous) < 0.01:
			stalled_frames += 1
		else:
			stalled_frames = 0
		previous = current
		if stalled_frames > 36:
			_release()
			_fail("collision stalled " + route_name + " at sample " + str(sample_index) + ", foot " + str(current) + ", target " + str(target))
			return false
	_release()
	_fail("sample deadline on " + route_name + " at " + str(_foot()) + " before " + str(target))
	return false


func _set_directional_input(delta: Vector2) -> void:
	Input.action_press("move_left") if delta.x < -1.0 else Input.action_release("move_left")
	Input.action_press("move_right") if delta.x > 1.0 else Input.action_release("move_right")
	Input.action_press("move_up") if delta.y < -1.0 else Input.action_release("move_up")
	Input.action_press("move_down") if delta.y > 1.0 else Input.action_release("move_down")


func _make_curve(raw_points: Array) -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 3.0
	for index in raw_points.size():
		var point := Vector2(float(raw_points[index][0]), float(raw_points[index][1]))
		var previous := Vector2(float(raw_points[maxi(index - 1, 0)][0]), float(raw_points[maxi(index - 1, 0)][1]))
		var following := Vector2(float(raw_points[mini(index + 1, raw_points.size() - 1)][0]), float(raw_points[mini(index + 1, raw_points.size() - 1)][1]))
		var tangent := (following - previous) / 6.0
		curve.add_point(point, -tangent if index > 0 else Vector2.ZERO, tangent if index < raw_points.size() - 1 else Vector2.ZERO)
	return curve


func _load_routes() -> Dictionary:
	var file := FileAccess.open("res://docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json", FileAccess.READ)
	if file == null:
		return {}
	var data: Variant = JSON.parse_string(file.get_as_text())
	return data.get("proposed_route_centerlines", {}) if data is Dictionary else {}


func _foot() -> Vector2:
	return _native.player_position() + FOOT_OFFSET


func _release() -> void:
	for action: String in ACTIONS:
		Input.action_release(action)


func _frames(count: int) -> void:
	for _index in count:
		await get_tree().process_frame


func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release()
	push_error("Bezier route audit failed: " + reason)
	get_tree().quit(1)

