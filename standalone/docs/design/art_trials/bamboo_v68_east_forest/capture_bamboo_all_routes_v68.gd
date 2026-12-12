extends Node
## Main-host, ordinary-input test that follows the candidate Bézier centerlines.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/bamboo_bezier_macro_layers_v7.gd")
const WATER := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/district_water_only_688x384.png")
const ROAD := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/district_road_only_688x384.png")
const WEST_CONTACT := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/west_road_contact_only_512x360.png")
const SOUTH_CONTACT := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/south_road_contact_only_512x360.png")
const EAST_CONTACT := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/east_road_contact_only_512x360.png")
const EAST_FOREST := preload("res://docs/design/art_trials/bamboo_v68_east_forest/east_forest_patch_v68.tscn")
const BATCH_MACRO_GRASS := preload("res://docs/design/art_trials/bamboo_v70_macro_grass/batched_macro_grass_v70.gd")
const FEATHERED_BIOME_FLOORS := preload("res://docs/design/art_trials/bamboo_v77_feathered_floors/feathered_biome_floors_v77.gd")

@export var optional_east_forest_scene: PackedScene
@export var candidate_save_dir := SAVE_DIR
@export var batch_macro_grass_enabled := false
@export var optional_water_repair_texture: Texture2D
@export var optional_east_road_repair_texture: Texture2D
@export var optional_pavilion_ground_texture: Texture2D
@export var feathered_biome_floors_enabled := false
@export var run_herbalist_audit := false
@export var herbalist_receipt_path := ""
@export var run_forage_audit := false
@export var forage_receipt_path := ""
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const SAVE_DIR := "user://bamboo_bezier_curve_route_v68_saves"
const FOOT_OFFSET := Vector2(12, 33)
const ACTIONS := ["move_left", "move_right", "move_up", "move_down"]
const SAMPLE_STRIDE := 8 # Curve2D is baked at 3 px; targets are about 24 px apart.

var _main: SkeletonMain
var _native: SkeletonBambooMovementPreview
var _before_hash := ""
var _before_rng: Dictionary = {}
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
	if not _install_candidate():
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	print("Bezier route audit: Main-host actor follows 5 candidate curves via normalized ordinary movement. Initial foot: ", _foot())
	var route_data := _load_routes()
	if route_data.is_empty():
		_fail("could not load candidate centerlines")
		return
	var route_curves: Dictionary = {}
	for route_name: String in ["north_to_district", "district_hub", "district_to_south", "west_exploration_branch", "east_exploration_branch"]:
		route_curves[route_name] = _make_curve(route_data[route_name])
	# Explore the west branch and return to the shared junction.
	if not await _walk_curve(route_curves["west_exploration_branch"], true, "west_exploration_branch"):
		return
	if not await _walk_curve(route_curves["west_exploration_branch"], false, "west_exploration_return"):
		return
	# Follow the connected south spine and return to its junction.
	if not await _walk_curve(route_curves["district_to_south"], true, "district_to_south"):
		return
	if not await _walk_curve(route_curves["district_to_south"], false, "district_to_south_return"):
		return
	# Traverse the district hub and north spine in both directions.
	if not await _walk_curve(route_curves["district_hub"], false, "district_hub_to_north"):
		return
	if not await _walk_curve(route_curves["north_to_district"], false, "north_to_district"):
		return
	if not await _walk_curve(route_curves["north_to_district"], true, "north_to_district_return"):
		return
	if not await _walk_curve(route_curves["district_hub"], true, "district_hub_return"):
		return
	# Reach the eastern cache branch and follow it back to the hub.
	if not await _walk_curve(route_curves["east_exploration_branch"], true, "east_exploration_branch"):
		return
	if not await _walk_curve(route_curves["east_exploration_branch"], false, "east_exploration_return"):
		return
	_release()
	if StateHash.of(_main._state) != _before_hash:
		_fail("ordinary-input curve traversal changed canonical state")
		return
	if (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("ordinary-input curve traversal changed world RNG")
		return
	print("Bezier route audit complete: all 5 centerlines traversed in both route-connected directions used by this itinerary; final foot ", _foot(), "; canonical state and world RNG unchanged")
	if run_herbalist_audit:
		if not await _audit_herbalist():
			return
	if run_forage_audit:
		if not await _audit_forage():
			return
	await _frames(45)
	get_tree().quit()


func _install_candidate() -> bool:
	var map := _native.get_node("BambooPass") as Node2D
	if map == null:
		_fail("native Bamboo map is missing")
		return false
	LAYERS.install(map)
	if feathered_biome_floors_enabled:
		print("V77 feathered floors: ", FEATHERED_BIOME_FLOORS.install(map))
	var master := map.get_node_or_null("BambooDistrictLandmark") as Sprite2D
	if master == null:
		_fail("V68 district landmark missing")
		return false
	master.visible = false
	_add_overlay(map, WATER, Vector2(680, 384), -3)
	if optional_water_repair_texture != null:
		_add_overlay(map, optional_water_repair_texture, Vector2(1152, 580), -3)
	_add_overlay(map, ROAD, Vector2(680, 384), -2)
	_add_overlay(map, WEST_CONTACT, Vector2(518, 320))
	_add_overlay(map, SOUTH_CONTACT, Vector2(530, 570))
	_add_overlay(map, EAST_CONTACT, Vector2(960, 320))
	if optional_east_road_repair_texture != null:
		_add_overlay(map, optional_east_road_repair_texture, Vector2(1280, 480))
	if optional_pavilion_ground_texture != null:
		_add_overlay(map, optional_pavilion_ground_texture, Vector2(1088, 400))
	var forest_scene: PackedScene = optional_east_forest_scene if optional_east_forest_scene != null else EAST_FOREST
	map.add_child(forest_scene.instantiate())
	if batch_macro_grass_enabled:
		print("V70 grass batches: ", BATCH_MACRO_GRASS.install(map))
	return true


func _audit_herbalist() -> bool:
	if not await _walk_to(Vector2(1056, 608), "herbalist_approach", 0):
		return false
	if not await _walk_to(Vector2(978, 608), "herbalist_approach", 1):
		return false
	if not _native.interaction_available("talk"):
		_fail("herbalist talk is unavailable at the ordinary-input endpoint")
		return false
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
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	if encounter == null:
		_fail("Main did not return to Bamboo after herbalist E")
		return false
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null:
		_fail("Main did not restore the native Bamboo view after herbalist E")
		return false
	if not _install_candidate():
		return false
	var receipt := _native.get_node("%Receipt") as Label
	var expected := String(SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, "talk")["detail"])
	if receipt == null or not receipt.visible or receipt.text != expected:
		_fail("herbalist E did not show the canonical narrative receipt")
		return false
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("herbalist narrative changed canonical state or world RNG")
		return false
	await RenderingServer.frame_post_draw
	if not herbalist_receipt_path.is_empty():
		if get_viewport().get_texture().get_image().save_png(herbalist_receipt_path) != OK:
			_fail("could not save herbalist receipt screenshot")
			return false
	print("Bezier candidate herbalist E: catalog receipt visible; canonical state and world RNG unchanged")
	return true


func _audit_forage() -> bool:
	if not SkeletonGameState.has_scavenge_source(_main._state, BAMBOO_TILE) or not SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE):
		_fail("staged Bamboo tile has no ready forage source")
		return false
	var first_approach := Vector2(978, 608) if _foot().y > 650.0 else Vector2(1056, 608)
	if not await _walk_to(first_approach, "forage_approach", 0):
		return false
	if not await _walk_to(Vector2(928, 608), "forage_approach", 1):
		return false
	if not await _walk_to(Vector2(892, 632), "forage_approach", 2):
		return false
	if not _native.interaction_available("forage"):
		_fail("forage is unavailable at the ordinary-input endpoint")
		return false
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
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	if encounter == null:
		_fail("Main did not return to Bamboo after forage E")
		return false
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or not _install_candidate():
		_fail("Main did not restore the candidate Bamboo view after forage E")
		return false
	var receipt := _native.get_node("%Receipt") as Label
	if receipt == null or not receipt.visible or not receipt.text.begins_with("搜得："):
		_fail("forage E did not show a committed resource receipt")
		return false
	if not SkeletonGameState.is_valid(_main._state) or StateHash.of(_main._state) == before_action:
		_fail("forage E did not commit a valid canonical state change")
		return false
	if SkeletonGameState.can_scavenge(_main._state, BAMBOO_TILE):
		_fail("forage cooldown did not advance")
		return false
	var saved: Variant = SaveManager.load_latest(candidate_save_dir, SkeletonGameState.save_state_migrations())
	if not (saved is Dictionary) or StateHash.of(saved) != StateHash.of(_main._state):
		_fail("forage commit and persisted save disagree")
		return false
	await RenderingServer.frame_post_draw
	if not forage_receipt_path.is_empty():
		if get_viewport().get_texture().get_image().save_png(forage_receipt_path) != OK:
			_fail("could not save forage receipt screenshot")
			return false
	print("Bezier candidate forage E: resource receipt visible; valid canonical state committed; cooldown active; saved state matches live state")
	return true


func _add_overlay(map: Node2D, texture: Texture2D, at: Vector2, depth: int = -1) -> void:
	var sprite := Sprite2D.new()
	sprite.texture = texture
	sprite.centered = false
	sprite.position = at
	sprite.z_index = depth
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	map.add_child(sprite)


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
	var unfocused_frames := 0
	var previous := _foot()
	for _frame in 360:
		var body := _native.get_node("BambooPass/Props/PlayerActor") as CharacterBody2D
		if not bool(body.get("_window_focused")):
			unfocused_frames += 1
			_release()
			if unfocused_frames == 1 or unfocused_frames % 60 == 0:
				get_window().grab_focus()
			if unfocused_frames > 180:
				_fail("capture window lost focus during " + route_name + " at sample " + str(sample_index))
				return false
			await get_tree().physics_frame
			stalled_frames = 0
			previous = _foot()
			continue
		unfocused_frames = 0
		if bool(body.get("_release_gate")):
			_release()
			await get_tree().physics_frame
			stalled_frames = 0
			previous = _foot()
			continue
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
			print("Route stall diagnostic: ", {"input_available": body.call("_world_input_available"),
				"window_focused": body.get("_window_focused"), "release_gate": body.get("_release_gate"),
				"input_enabled": body.input_enabled, "input_axis": Input.get_vector("move_left", "move_right", "move_up", "move_down"),
				"slide_count": body.get_slide_collision_count(), "velocity": body.velocity})
			_release()
			_fail("movement stalled " + route_name + " at sample " + str(sample_index) + ", foot " + str(current) + ", target " + str(target))
			return false
	_release()
	var body := _native.get_node("BambooPass/Props/PlayerActor") as CharacterBody2D
	print("Route deadline diagnostic: ", {"window_focused": body.get("_window_focused"),
		"release_gate": body.get("_release_gate"), "input_available": body.call("_world_input_available"),
		"velocity": body.velocity, "slide_count": body.get_slide_collision_count()})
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

