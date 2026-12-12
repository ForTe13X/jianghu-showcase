extends GutTest
## C02: the demo scene keeps the hero view bound when the hero starts in auto mode.

const INITIAL_AUTO_SCENE := preload("res://labs/combat_rt_lab/demo/rt_c02_initial_auto.tscn")


func test_initial_auto_scene_and_mode_cycle_preserve_player_identity() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: Node = INITIAL_AUTO_SCENE.instantiate()
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame

	var state: Dictionary = session.get("state")
	var actors: Dictionary = state.get("actors", {})
	assert_eq(session.get("_hero_id"), "hero",
		"the auto-controlled actor remains the scene's player identity")
	assert_eq(String(actors.get("hero", {}).get("control_mode", "")), "auto")
	assert_eq(String(state.get("phase", "")), "action",
		"the auto player's opening draft is confirmed through the normal scene policy")
	assert_false(state.get("draft_pending_actors", []).has("hero"))

	var player_view: Control = session.get("player_view")
	assert_true(player_view.visible, "the player view stays visible in auto mode")
	var name_label := player_view.get_node("Padding/Facts/NameLabel") as Label
	assert_eq(name_label.text, "PLAYER / 主角")
	var role_label := player_view.get_node("Padding/Facts/RoleLabel") as Label
	assert_eq(role_label.text, "PLAYER CHARACTER",
		"player identity is independent of manual input mode")
	var identity_label := player_view.get_node("Padding/Facts/IdentityLabel") as Label
	assert_true(identity_label.text.contains("少侠"),
		"the player panel shows the configured actor display name")
	var status_label: Label = session.get("status_label")
	assert_false(status_label.text.contains("FAILED"), "the scene initialized without a session error")
	var compact_mode_label: Label = session.get("compact_mode_label")
	assert_eq(compact_mode_label.text, "MODE AUTO [M]",
		"the compact HUD identifies the factory-loaded hero's initial control mode")

	var actor_views: Dictionary = session.get("_actor_views")
	var expected_modes: Array[String] = ["manual", "assist", "auto"]
	for expected_mode: String in expected_modes:
		Input.action_release("rt09_mode")
		Input.action_press("rt09_mode")
		session.call("_advance_tick")
		Input.action_release("rt09_mode")
		state = session.get("state")
		actors = state.get("actors", {})
		assert_eq(String(actors.get("hero", {}).get("control_mode", "")), expected_mode,
			"the registered M action advances through the three control modes")
		assert_eq(session.get("_hero_id"), "hero")
		assert_eq(session.get("player_actor_id"), "hero")
		assert_eq(actor_views.get("hero"), player_view,
			"the player view remains attached to the same actor after each mode change")
		assert_true(identity_label.text.contains("少侠"))
		assert_eq(compact_mode_label.text, "MODE %s [M]" % expected_mode.to_upper(),
			"the compact HUD follows the hero's mode through the registered input cycle")
		assert_eq(String(state.get("phase", "")), "action")
		assert_eq(String(state.get("terminal_result", "")), "")

	viewport.size = Vector2i(640, 360)
	session.call("_refresh")
	assert_true(session.get("compact_bar").visible,
		"the command strip is visible at the 640x360 logical layout")
	assert_true(compact_mode_label.visible,
		"the current mode stays visible in the compact command strip")
	await get_tree().process_frame

	viewport.queue_free()
	await get_tree().process_frame
