extends Node
## Reviews the PixelLab-atlas south route scene through ordinary Main movement.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const SAVE_DIR := "user://bamboo_south_approach_art_v2_saves"
const FOOT_OFFSET := Vector2(12, 33)
const MOVEMENT := ["move_left", "move_right", "move_up", "move_down"]
const ROUTE := [
	Vector2(978, 608), Vector2(480, 608), Vector2(480, 800), Vector2(608, 800),
	Vector2(672, 822), Vector2(736, 842), Vector2(800, 850), Vector2(856, 832),
	Vector2(904, 800), Vector2(930, 768),
	Vector2(900, 738), Vector2(890, 708), Vector2(884, 676), Vector2(900, 650),
	Vector2(914, 628), Vector2(956, 612), Vector2(978, 608),
	Vector2(956, 612), Vector2(914, 628), Vector2(900, 650), Vector2(884, 676),
	Vector2(890, 708), Vector2(900, 738), Vector2(930, 768), Vector2(904, 800),
	Vector2(856, 832), Vector2(800, 850), Vector2(736, 842), Vector2(672, 822), Vector2(608, 800), Vector2(608, 992),
	Vector2(608, 800), Vector2(672, 822), Vector2(736, 842), Vector2(800, 850),
	Vector2(856, 832), Vector2(904, 800), Vector2(930, 768),
	Vector2(900, 738), Vector2(890, 708), Vector2(884, 676), Vector2(900, 650),
	Vector2(914, 628), Vector2(956, 612), Vector2(978, 608),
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
		_fail("normal Main did not mount the Bamboo PackedScene")
		return
	_before_hash = StateHash.of(_main._state)
	_before_rng = (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	print("Bamboo south approach approach art V2: Main-mounted scene; isolated tile-stage; initial foot ", _foot())
	for waypoint in ROUTE:
		if not await _walk_to(waypoint):
			return
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("transient route changed canonical state or world RNG")
		return
	if not _native.interaction_available("talk"):
		_fail("normal interaction controller did not offer herbalist talk at route endpoint")
		return
	var final_foot := _foot()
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
		_fail("Main did not return to Bamboo after E interaction")
		return
	var updated_native := updated_encounter.get("_native_view") as SkeletonBambooMovementPreview
	var receipt := updated_native.get_node("%Receipt") as Label if updated_native != null else null
	var expected_detail := String(SkeletonEncounterTileCatalog.action_for(BAMBOO_TILE, "talk")["detail"])
	if receipt == null or not receipt.visible or receipt.text != expected_detail:
		_fail("E did not show the herbalist catalog narrative")
		return
	if StateHash.of(_main._state) != _before_hash or (_main.call("_get_world_rng") as RngService).snapshot_cursors() != _before_rng:
		_fail("route and narrative changed canonical state or world RNG")
		return
	print("Bamboo south approach approach art V2 complete: all ", ROUTE.size(), " targets reached; herbalist E narrative matched catalog; canonical state and world RNG unchanged; final foot before E ", final_foot)
	await _frames(90)
	get_tree().quit()


func _walk_to(target: Vector2) -> bool:
	var stalled_frames := 0
	var previous := _foot()
	for _frame in 600:
		var delta := target - _foot()
		if delta.length() <= 6.0:
			_release_movement()
			print("Bamboo south approach approach art V2 waypoint reached ", target, " at ", _foot())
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
			_fail("collision stopped ordinary movement at " + str(now) + " before " + str(target))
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
	push_error("Bamboo south approach approach art V2 failed: " + reason)
	get_tree().quit(1)
