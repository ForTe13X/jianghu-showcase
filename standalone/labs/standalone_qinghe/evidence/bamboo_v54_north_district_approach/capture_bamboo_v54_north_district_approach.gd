extends Node
## Normal Main-host movement test for the north-spine to district-edge approach.
## The local start is staged in isolation; all route motion uses the real player controls/collision.
const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const SAVE_DIR := "user://bamboo_v54_north_district_trial_saves"
const FOOT_OFFSET := Vector2(12, 33)
const MOVEMENT := ["move_left", "move_right", "move_up", "move_down"]
const WAYPOINTS := [Vector2(1056, 384), Vector2(978, 384), Vector2(978, 608)]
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
		_fail("staged state is invalid")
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
		_fail("Main did not mount the native Bamboo scene")
		return
	var actor := _native.get_node("BambooPass/Props/PlayerActor") as SkeletonPlayerActor
	if actor == null:
		_fail("native PlayerActor missing")
		return
	actor.position = Vector2(1056, 160) # stage the feet at the north-spine road center
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	print("Bamboo V54 approach test: staged foot ", _foot(), "; north spine -> district top edge -> existing clearing")
	for waypoint in WAYPOINTS:
		if not await _walk_to(waypoint):
			return
	if StateHash.of(_main._state) != _before_hash:
		_fail("movement changed canonical state")
		return
	var rng_after: Dictionary = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	if rng_after != _before_rng:
		_fail("movement changed world RNG")
		return
	print("Bamboo V54 approach reached all targets; final foot ", _foot(), "; canonical state and world RNG unchanged")
	await RenderingServer.frame_post_draw
	var arrival_image := get_viewport().get_texture().get_image()
	var arrival_path := "res://labs/standalone_qinghe/evidence/bamboo_v54_north_district_approach/north_district_arrival.png"
	var save_result := arrival_image.save_png(arrival_path)
	if save_result != OK:
		_fail("could not save arrival screenshot: " + error_string(save_result))
		return
	print("Bamboo V54 arrival screenshot saved: ", arrival_path, " size=", arrival_image.get_size())
	if not _native.interaction_available("talk"):
		_fail("the normal interaction controller did not offer the herbalist talk action")
		return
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
	var updated_encounter := _main.current_screen() as SkeletonEncounterTileScreen
	if updated_encounter == null:
		_fail("Main did not return to the encounter after the narrative interaction")
		return
	var updated_native := updated_encounter.get("_native_view") as SkeletonBambooMovementPreview
	if updated_native == null:
		_fail("Main did not restore the native encounter view after E")
		return
	var receipt := updated_native.get_node("%Receipt") as Label
	var expected_detail := String(SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, "talk")["detail"])
	if receipt == null or not receipt.visible or receipt.text != expected_detail:
		_fail("E did not display the canonical herbalist narrative receipt")
		return
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("narrative interaction changed canonical state or world RNG")
		return
	await RenderingServer.frame_post_draw
	var receipt_image := get_viewport().get_texture().get_image()
	var receipt_path := "res://labs/standalone_qinghe/evidence/bamboo_v54_north_district_approach/herbalist_talk_receipt.png"
	var receipt_save_result := receipt_image.save_png(receipt_path)
	if receipt_save_result != OK:
		_fail("could not save narrative screenshot: " + error_string(receipt_save_result))
		return
	print("Bamboo V54 E interaction displayed the catalog narrative; state and world RNG unchanged; receipt screenshot saved: ", receipt_path)
	await _frames(90)
	get_tree().quit()

func _walk_to(target: Vector2) -> bool:
	var stalled_frames := 0
	var previous := _foot()
	for _frame in 600:
		var delta := target - _foot()
		if delta.length() <= 6.0:
			_release_movement()
			print("Bamboo V54 waypoint reached ", target, " at ", _foot())
			return true
		var action := "move_right" if delta.x >= 0.0 else "move_left"
		if absf(delta.x) < 2.5 or absf(delta.y) > absf(delta.x):
			action = "move_down" if delta.y >= 0.0 else "move_up"
		_hold_only(action)
		await get_tree().physics_frame
		var now := _foot()
		if now.distance_to(previous) < 0.01:
			stalled_frames += 1
		else:
			stalled_frames = 0
		previous = now
		if stalled_frames > 45:
			_release_movement()
			_fail("collision stopped movement at " + str(now) + " before " + str(target))
			return false
	_release_movement()
	_fail("waypoint deadline at " + str(_foot()) + " before " + str(target))
	return false

func _foot() -> Vector2:
	return _native.player_position() + FOOT_OFFSET

func _hold_only(action: String) -> void:
	for key in MOVEMENT:
		if key == action:
			Input.action_press(key)
		else:
			Input.action_release(key)

func _release_movement() -> void:
	for key in MOVEMENT:
		Input.action_release(key)

func _frames(count: int) -> void:
	for _index in count:
		await get_tree().process_frame

func _fail(reason: String) -> void:
	if _failed:
		return
	_failed = true
	_release_movement()
	push_error("Bamboo V54 approach failed: " + reason)
	get_tree().quit(1)
