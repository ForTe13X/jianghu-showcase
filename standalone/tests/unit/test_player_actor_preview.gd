extends GutTest

const PLAYER_SCENE := preload("res://labs/skeleton_lab/screens/encounter/components/player_actor.tscn")
const PREVIEW_SCENE := preload("res://labs/skeleton_lab/screens/encounter/preview/bamboo_movement_preview.tscn")

func test_player_foot_and_interaction_coordinates_round_trip() -> void:
	var viewport := _new_viewport()
	var player := PLAYER_SCENE.instantiate() as CharacterBody2D
	viewport.add_child(player)
	await get_tree().process_frame
	player.call("set_spawn_or_restore_position", Vector2(978, 691))
	assert_eq(player.global_position, Vector2(978, 691))
	assert_eq(player.call("get_legacy_top_left_position"), Vector2(966, 658))
	assert_eq(player.call("get_interaction_origin"), Vector2(978, 676))
	assert_eq((player.get_node("FeetCollider") as CollisionShape2D).shape.size, Vector2(12, 6))
	assert_eq(player.motion_mode, CharacterBody2D.MOTION_MODE_FLOATING)

func test_directions_are_normalized_and_velocity_uses_speed_not_delta() -> void:
	var viewport := _new_viewport()
	var player := PLAYER_SCENE.instantiate() as CharacterBody2D
	viewport.add_child(player)
	await get_tree().process_frame
	player.global_position = Vector2(100, 100)
	var horizontal_start := player.global_position
	Input.action_press("move_right")
	await _physics_frames(24)
	Input.action_release("move_right")
	var horizontal := player.global_position - horizontal_start
	assert_true(horizontal.x > 40.0)
	assert_almost_eq(horizontal.y, 0.0, 0.1)
	player.velocity = Vector2.ZERO
	player.global_position = Vector2(100, 100)
	var diagonal_start := player.global_position
	Input.action_press("move_right")
	Input.action_press("move_down")
	await _physics_frames(24)
	Input.action_release("move_right")
	Input.action_release("move_down")
	var diagonal := player.global_position - diagonal_start
	assert_almost_eq(diagonal.length(), horizontal.length(), 2.1)
	assert_almost_eq(diagonal.x, diagonal.y, 0.1)
	assert_almost_eq(player.walk_speed, 118.0, 0.001)

func test_input_map_gates_modal_pending_focus_and_interaction() -> void:
	var viewport := _new_viewport()
	var player := PLAYER_SCENE.instantiate() as CharacterBody2D
	viewport.add_child(player)
	await get_tree().process_frame
	assert_true(InputMap.has_action("move_left"))
	assert_true(InputMap.has_action("move_right"))
	assert_true(InputMap.has_action("move_up"))
	assert_true(InputMap.has_action("move_down"))
	assert_true(InputMap.has_action("interact"))
	var has_joy_motion := false
	for event in InputMap.action_get_events("move_left"):
		has_joy_motion = has_joy_motion or event is InputEventJoypadMotion
	assert_true(has_joy_motion, "move actions retain the built-in gamepad axis events")
	var fires := [0]
	player.interaction_requested.connect(func() -> void: fires[0] += 1)
	var interact := InputEventAction.new()
	interact.action = "interact"
	interact.pressed = true
	player.call("set_modal_open", true)
	player._unhandled_input(interact)
	assert_eq(fires[0], 0, "modal E is gated")
	player.call("set_modal_open", false)
	player.call("set_request_pending", true)
	player._unhandled_input(interact)
	assert_eq(fires[0], 0, "pending action E is gated")
	player.call("set_request_pending", false)
	player._unhandled_input(interact)
	assert_eq(fires[0], 1, "interactive request is emitted while enabled")
	player.call("set_window_focused", false)
	player._unhandled_input(interact)
	assert_eq(fires[0], 1, "unfocused interaction is gated")

func test_camera_clamps_bounds_and_preview_mounts_static_map() -> void:
	var viewport := _new_viewport()
	var preview := PREVIEW_SCENE.instantiate() as Node2D
	viewport.add_child(preview)
	await get_tree().process_frame
	var map := preview.get_node("BambooPass") as Node2D
	var player := map.get_node("Props/PlayerActor") as CharacterBody2D
	var rig := preview.get_node("CameraRig") as Node2D
	var camera := rig.get_node("Camera2D") as Camera2D
	assert_eq(player.global_position, Vector2(978, 691))
	assert_true(camera.is_current())
	Input.action_press("move_right")
	await _physics_frames(75)
	Input.action_release("move_right")
	assert_true(player.global_position.x > 978.0)
	assert_true(player.global_position.x <= 1000.5,
		"the native body stops at the former east district blocker")
	assert_almost_eq(player.global_position.y, 691.0, 0.1)
	player.call("set_spawn_or_restore_position", Vector2(978, 691))
	rig.call("sync_now")
	var view_size := Vector2(640, 360)
	var origin := camera.global_position - view_size * 0.5
	assert_eq(origin, Vector2(658, 467))
	player.call("set_spawn_or_restore_position", Vector2(1, 1))
	rig.call("sync_now")
	origin = camera.global_position - view_size * 0.5
	assert_eq(origin, Vector2.ZERO)
	player.call("set_spawn_or_restore_position", Vector2(2047, 1151))
	rig.call("sync_now")
	origin = camera.global_position - view_size * 0.5
	assert_eq(origin, Vector2(1408, 792))
	viewport.size = Vector2i(1280, 720)
	player.call("set_spawn_or_restore_position", Vector2(978, 691))
	await get_tree().process_frame
	rig.call("sync_now")
	var large_view := Vector2(1280, 720)
	origin = camera.global_position - large_view * 0.5
	assert_eq(origin, Vector2(338, 258))
	viewport.size = Vector2i(1920, 720)
	await get_tree().process_frame
	rig.call("sync_now")
	var wide_view := Vector2(1920, 720)
	origin = camera.global_position - wide_view * 0.5
	assert_eq(origin, Vector2(18, 258))

func _new_viewport() -> SubViewport:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	return viewport

func _physics_frames(count: int) -> void:
	for _index in count:
		await get_tree().physics_frame

