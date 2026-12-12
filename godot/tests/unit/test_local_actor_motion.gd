extends GutTest
## Collision-accepted local motion and native feet registration. Synthetic
## input checks do not establish physical-controller feel or run-art quality.

const Motion := preload("res://labs/skeleton_lab/presentation/local_actor_motion.gd")
const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")


func after_each() -> void:
	for action in ["ui_left", "ui_right", "ui_up", "ui_down"]:
		Input.action_release(action)
	await get_tree().process_frame


func _mount(blockers: Array = []) -> SkeletonEncounterTileScreen:
	var state := SkeletonGameState.new_game(27)
	state["player_tile"] = "tile.qinghe.bamboo_road"
	(state["world"]["tiles"]["tile.qinghe.bamboo_road"] as Dictionary)["visibility"] = "known"
	var context := SkeletonMain.encounter_context(state)
	# Use the original authored region as an explicit collision fixture. The
	# expanded compound requires its derived continuous geometry and cannot be
	# isolated by erasing that required payload. Keep its production gate strict.
	var template: Dictionary = (SkeletonEncounterTileCatalog.TEMPLATES[
		"tile.qinghe.bamboo_road"] as Dictionary).duplicate(true)
	context["template"] = template
	assert_eq(template["world_size"], [2048, 1152])
	assert_false(template.has("local_definition_id"))
	# Isolate only these movement/feet cases; keep the authored actors, patrols,
	# native art, world bounds and every behavior assertion below unchanged.
	template["blockers"] = []
	template["region_blockers"] = blockers.duplicate(true)
	for district_v in template.get("extra_districts", []) as Array:
		(district_v as Dictionary)["blockers"] = []
	for prop_v in template.get("region_props", []) as Array:
		(prop_v as Dictionary)["blockers"] = []
	context["player_position"] = [100, 200]
	assert_true(SkeletonEncounterTileCatalog.is_valid_template(template))
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	screen.enter(context)
	viewport.add_child(screen)
	screen.set_process(false)
	assert_eq(screen.player_position(), Vector2(100, 200), "the isolated requested spawn must mount exactly")
	return screen


func _shift(screen: SkeletonEncounterTileScreen, pressed: bool) -> void:
	var event := InputEventKey.new()
	event.keycode = KEY_SHIFT
	event.pressed = pressed
	screen.get_viewport().push_input(event, true)


func _trigger(screen: SkeletonEncounterTileScreen, value: float) -> void:
	var event := InputEventJoypadMotion.new()
	event.device = 3
	event.axis = JOY_AXIS_TRIGGER_RIGHT
	event.axis_value = value
	screen.get_viewport().push_input(event, true)


func test_four_directions_idle_in_last_accepted_direction() -> void:
	var motion := Motion.new()
	var directions := [Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT, Vector2.UP]
	for row in directions.size():
		motion.accept_displacement(directions[row] as Vector2)
		assert_eq(int(motion.snapshot()["facing_row"]), row)
		assert_eq(motion.frame_region().size, Vector2(48, 48))
		motion.stop()
		assert_eq(motion.frame_region(), Rect2(0, row * 48, 48, 48))
		assert_eq(String(motion.snapshot()["locomotion"]), "idle")
		assert_eq(int(motion.snapshot()["facing_row"]), row, "releasing input retains direction")


func test_stride_depends_on_accepted_distance_and_not_call_partition() -> void:
	var whole := Motion.new()
	var chunks := Motion.new()
	whole.accept_displacement(Vector2(24, 0))
	for _index in 6:
		chunks.accept_displacement(Vector2(4, 0))
	assert_eq(whole.snapshot(), chunks.snapshot(), "same accepted distance has the same pose")
	assert_eq(whole.frame_region(), Rect2(96, 96, 48, 48))
	chunks.accept_displacement(Vector2.ZERO)
	assert_eq(int(chunks.snapshot()["frame"]), 0)
	assert_eq(float(chunks.snapshot()["stride_distance"]), 0.0)
	chunks.accept_displacement(Vector2(1, 0))
	assert_eq(int(chunks.snapshot()["frame"]), 1, "a blocked period cannot accumulate stride")


func test_invalid_motion_cannot_corrupt_pose_or_change_facing() -> void:
	var motion := Motion.new()
	motion.accept_displacement(Vector2.UP * 3.0)
	motion.accept_displacement(Vector2(INF, 1.0), true)
	assert_eq(motion.frame_region(), Rect2(0, 144, 48, 48))
	assert_false(bool(motion.snapshot()["moving"]))
	assert_true(is_finite(float(motion.snapshot()["stride_distance"])))
	var inspected := motion.snapshot()
	inspected["facing_row"] = 0
	assert_eq(int(motion.snapshot()["facing_row"]), 3, "inspection cannot mutate local motion")


func test_run_state_does_not_mislabel_walk_fallback_as_run_art() -> void:
	var motion := Motion.new()
	motion.accept_displacement(Vector2.RIGHT * 6.0, true)
	assert_eq(String(motion.snapshot()["locomotion"]), "run")
	assert_eq(String(motion.snapshot()["frame_kind"]), "walk_1")
	assert_false(bool(motion.snapshot()["run_art_available"]))
	motion.stop()
	assert_eq(String(motion.snapshot()["locomotion"]), "idle")


func test_admitted_run_uses_all_six_source_poses_and_returns_to_walk_idle() -> void:
	var motion := Motion.new()
	motion.set_run_art_available(true)
	motion.accept_displacement(Vector2.UP, true)
	assert_true(motion.uses_run_art())
	assert_eq(motion.frame_region(), Rect2(0, 144, 48, 48))
	for column in range(1, 6):
		motion.accept_displacement(Vector2.UP * 8.0, true)
		assert_eq(motion.frame_region(), Rect2(column * 48, 144, 48, 48))
		assert_eq(String(motion.snapshot()["frame_kind"]), "run_%d" % column)
	motion.accept_displacement(Vector2.UP * 8.0, true)
	assert_eq(motion.frame_region(), Rect2(0, 144, 48, 48), "source frame5 loops back to0")
	motion.accept_displacement(Vector2.UP, false)
	assert_false(motion.uses_run_art())
	assert_eq(String(motion.snapshot()["locomotion"]), "walk")
	assert_true(String(motion.snapshot()["frame_kind"]).begins_with("walk_"))
	motion.stop()
	assert_eq(motion.frame_region(), Rect2(0, 144, 48, 48))
	assert_eq(String(motion.snapshot()["frame_kind"]), "idle")


func test_player_native_visual_keeps_existing_body_and_foot_coordinates() -> void:
	var input_actions_before := InputMap.get_actions()
	var screen := _mount()
	var body := screen.get_node("%Player") as TextureRect
	var visual := body.get_node("MotionVisual") as TextureRect
	assert_eq(body.position, screen.player_position())
	assert_eq(body.size, Vector2(24, 36), "physical body remains the existing size")
	assert_eq(visual.size, Vector2(48, 48))
	assert_eq(visual.position, Vector2(-12, -12))
	assert_eq(body.position + visual.position + Motion.FEET_PIVOT,
		screen.player_position() + Vector2(12, 33))
	var frame := visual.texture as AtlasTexture
	assert_eq(frame.atlas.get_size(), Vector2(144, 192))
	assert_eq(frame.region, Rect2(0, 0, 48, 48))
	assert_eq(visual.texture_filter, CanvasItem.TEXTURE_FILTER_NEAREST)
	assert_eq(InputMap.get_actions(), input_actions_before, "local run adds no global input action")
	var camera := screen.camera_offset()
	assert_true(screen.try_move(Vector2(0, -8)))
	assert_eq(frame.region, Rect2(48, 144, 48, 48))
	screen.call("_process", 0.01)
	assert_eq(frame.region, Rect2(0, 144, 48, 48), "release becomes north-facing idle")
	assert_eq(body.size, Vector2(24, 36))
	assert_true(camera.is_finite() and screen.camera_offset().is_finite())


func test_partial_and_blocked_moves_animate_only_the_actual_travel() -> void:
	# Initial foot(112,233) can advance8px before the authored wall starts at122.
	var screen := _mount([[122, 224, 24, 24]])
	var start := screen.player_position()
	assert_true(screen.try_move(Vector2(100, 0)), "partial travel retains the existing API result")
	assert_eq(screen.player_position() - start, Vector2(8, 0))
	assert_eq(float(screen.movement_presentation()["stride_distance"]), 8.0)
	assert_eq(int(screen.movement_presentation()["frame"]), 1)
	var stopped := screen.player_position()
	assert_false(screen.try_move(Vector2(100, 0)))
	assert_eq(screen.player_position(), stopped)
	assert_eq(String(screen.movement_presentation()["locomotion"]), "idle")
	assert_eq(int(screen.movement_presentation()["frame"]), 0, "holding into a wall cannot walk in place")
	assert_eq(int(screen.movement_presentation()["facing_row"]), 2)


func test_local_shift_and_trigger_run_change_speed_and_release_to_walk() -> void:
	var screen := _mount()
	var start := screen.player_position()
	Input.action_press("ui_right")
	screen.call("_process", 0.25)
	var walked := screen.player_position().x - start.x
	assert_almost_eq(walked, 29.5, 0.01)
	_shift(screen, true)
	assert_true(bool(screen.movement_presentation()["run_requested"]))
	var run_start := screen.player_position()
	screen.call("_process", 0.25)
	var ran := screen.player_position().x - run_start.x
	assert_almost_eq(ran, walked * 1.65, 0.01, "local run changes travel while collision still samples4px")
	assert_eq(String(screen.movement_presentation()["locomotion"]), "run")
	assert_true(bool(screen.movement_presentation()["run_art_available"]))
	assert_true(String(screen.movement_presentation()["frame_kind"]).begins_with("run_"))
	var visual := (screen.get_node("%Player") as TextureRect).get_node("MotionVisual") as TextureRect
	assert_eq((visual.texture as AtlasTexture).atlas.get_size(), Vector2(288, 192),
		"running selects the separately sourced six-frame atlas")
	_shift(screen, false)
	assert_false(bool(screen.movement_presentation()["run_requested"]))
	_trigger(screen, 0.9)
	assert_true(bool(screen.movement_presentation()["run_requested"]))
	screen.call("_process", 0.05)
	assert_eq(String(screen.movement_presentation()["locomotion"]), "run")
	_trigger(screen, 0.0)
	screen.call("_process", 0.05)
	assert_eq(String(screen.movement_presentation()["locomotion"]), "walk")
	assert_eq((visual.texture as AtlasTexture).atlas.get_size(), Vector2(144, 192))
	Input.action_release("ui_right")
	screen.call("_process", 0.05)
	assert_eq(String(screen.movement_presentation()["locomotion"]), "idle")
	assert_eq(int(screen.movement_presentation()["facing_row"]), 2)


func test_overview_and_focus_loss_clear_run_and_stop_local_motion() -> void:
	var screen := _mount()
	Input.action_press("ui_right")
	_shift(screen, true)
	screen.call("_process", 0.05)
	screen.toggle_overview()
	var paused := screen.player_position()
	screen.call("_process", 1.0)
	assert_eq(screen.player_position(), paused)
	assert_false(bool(screen.movement_presentation()["run_requested"]))
	assert_eq(String(screen.movement_presentation()["locomotion"]), "idle")
	screen.toggle_overview()
	_trigger(screen, 0.9)
	screen.call("_notification", Node.NOTIFICATION_APPLICATION_FOCUS_OUT)
	screen.call("_process", 1.0)
	assert_eq(screen.player_position(), paused)
	assert_false(bool(screen.movement_presentation()["run_requested"]))
	screen.call("_notification", Node.NOTIFICATION_APPLICATION_FOCUS_IN)
	screen.call("_process", 0.05)
	assert_eq(String(screen.movement_presentation()["locomotion"]), "walk", "fresh focus does not retain a run latch")


func test_same_source_patrol_walks_without_changing_its_public_anchor() -> void:
	var screen := _mount()
	var actor := (screen.get("_actors_by_name") as Dictionary)["采药人"] as TextureRect
	var start := screen.actor_position("采药人")
	var visual := actor.get_node("MotionVisual") as TextureRect
	assert_eq(actor.size, Vector2(32, 48))
	assert_eq(visual.size, Vector2(48, 48))
	assert_eq(visual.position + Motion.FEET_PIVOT, Vector2(16, 41))
	assert_true(screen.advance_actors(0.5))
	assert_gt(screen.actor_position("采药人").distance_to(start), 0.0)
	assert_eq(actor.position, screen.actor_position("采药人"))
	assert_true(bool(screen.actor_presentation("采药人")["moving"]))
	assert_true(bool(screen.actor_presentation("采药人")["directional_art"]))
	assert_false(bool(screen.actor_presentation("林间哨探")["directional_art"]),
		"an enemy static sprite is not presented as a sourced directional walk")
	screen.set_readiness_overlay_open(true)
	assert_eq(String(screen.actor_presentation("采药人")["locomotion"]), "idle")
	assert_false(bool(screen.movement_presentation()["run_requested"]))
