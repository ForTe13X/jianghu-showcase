extends Node
## Automated normal Main route receipt across the Bamboo region loops and spine.
## Bamboo tile access is staged in an isolated save; all travel inside the map
## uses the player's ordinary input and collision path.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const LAYERS := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/bamboo_bezier_macro_layers.gd")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const SAVE_DIR := "user://bamboo_bezier_layer_v1_saves"
const FOOT_OFFSET := Vector2(12, 33)
const MOVEMENT := ["move_left", "move_right", "move_up", "move_down"]
const WAYPOINTS := [
	# Preserve V49's proven loop and exit order; only append the tested V54 north entry.
	Vector2(978, 608), Vector2(480, 608), Vector2(480, 800),
	Vector2(608, 800), Vector2(608, 992), Vector2(1056, 992),
	Vector2(1056, 1120), Vector2(1056, 992), Vector2(1504, 992),
	Vector2(1504, 800), Vector2(1632, 800), Vector2(1632, 352),
	Vector2(1600, 352), Vector2(1600, 160), Vector2(1056, 160),
	Vector2(1056, 32), Vector2(1056, 160), Vector2(544, 160),
	Vector2(544, 352), Vector2(480, 352), Vector2(480, 608),
	Vector2(978, 608), Vector2(1056, 608), Vector2(1056, 384),
	Vector2(978, 384), Vector2(978, 608),
]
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
		_fail("normal Main did not mount native Bamboo")
		return
	var layer_receipt: Dictionary = LAYERS.install(_native.get_node("BambooPass"))
	print("Bamboo Bezier Layer V1 attached to normal Main PackedScene: ", layer_receipt)
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var prop := _native.get_node("BambooPass/Props/northwest_understory_v40") as SkeletonWorldProp
	if prop == null or prop.texture.resource_path != "res://labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_understory_nw_v40.png":
		_fail("the normal map is missing the existing V40 scenic route marker")
		return
	var corridor_clump := _native.get_node("BambooPass/Props/southwest_bamboo") as SkeletonWorldProp
	if corridor_clump == null or corridor_clump.texture.resource_path != "res://labs/skeleton_lab/assets/bamboo_pass_v1/bamboo_lateral_corridor_v47.png":
		_fail("the normal map is missing the V56 southwest corridor art")
		return
	print("Bamboo Bezier Layer V1 full-region tour: southwest corridor instance at ", corridor_clump.position,
		"; rooted footprint ", corridor_clump.footprints,
		"; ordinary Main movement will traverse west branch x=480")
	print("Bamboo Bezier Layer V1 capture: Main-mounted PackedScene; tile staged in isolated save; initial foot ", _foot())
	for waypoint in WAYPOINTS:
		if not await _walk_to(waypoint):
			return
	var blocker := prop.position + Vector2(0, 0)
	var foot_before := _foot()
	if foot_before.distance_to(blocker) < 15.0:
		_fail("player stood inside the tree base instead of at its side")
		return
	if StateHash.of(_main._state) != _before_hash:
		_fail("transient traversal changed canonical state")
		return
	var rng_after: Dictionary = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	if rng_after != _before_rng:
		_fail("transient traversal changed world RNG")
		return
	print("Bamboo Bezier Layer V1 capture complete: all ", WAYPOINTS.size(), " region targets reached; foot ", foot_before,
		"; canonical state and world RNG unchanged")
	if not _native.interaction_available("talk"):
		_fail("normal interaction controller did not offer herbalist talk at route endpoint")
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
		_fail("Main did not return to Bamboo after the E narrative interaction")
		return
	var updated_native := updated_encounter.get("_native_view") as SkeletonBambooMovementPreview
	if updated_native == null:
		_fail("Main did not restore the native Bamboo view after E")
		return
	var receipt := updated_native.get_node("%Receipt") as Label
	var expected_detail := String(SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, "talk")["detail"])
	if receipt == null or not receipt.visible or receipt.text != expected_detail:
		_fail("E did not display the herbalist's canonical narrative receipt")
		return
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("narrative interaction changed canonical state or world RNG")
		return
	await RenderingServer.frame_post_draw
	var receipt_image := get_viewport().get_texture().get_image()
	var receipt_path := "res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/herbalist_talk_receipt.png"
	if receipt_image.save_png(receipt_path) != OK:
		_fail("could not save the herbalist receipt screenshot")
		return
	print("Bamboo Bezier Layer V1 E interaction showed the catalog narrative; state and world RNG unchanged")
	await _frames(120)
	get_tree().quit()


func _walk_to(target: Vector2) -> bool:
	var stalled_frames := 0
	var previous := _foot()
	for _frame in 600:
		var delta := target - _foot()
		if delta.length() <= 6.0:
			_release_movement()
			print("Bamboo Bezier Layer V1 waypoint reached ", target, " at ", _foot())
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
			_fail("collision stopped the ordinary route at " + str(now) + " before " + str(target))
			return false
	_release_movement()
	_fail("waypoint deadline reached at " + str(_foot()) + " before " + str(target))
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
	push_error("Bamboo Bezier Layer V1 capture failed: " + reason)
	get_tree().quit(1)










