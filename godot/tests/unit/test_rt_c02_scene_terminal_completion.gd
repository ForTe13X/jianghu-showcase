extends GutTest
## C02: the actual BattleSession completes after the same opening takeover route.

const INITIAL_AUTO_SCENE := preload("res://labs/combat_rt_lab/demo/rt_c02_initial_auto.tscn")
const MAX_ACTIVE_TICKS := 2400


func test_scene_input_mode_cycle_and_manual_move_reach_player_win() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(viewport)
	var session: Node = INITIAL_AUTO_SCENE.instantiate()
	# Disable callbacks before attachment so only explicit _advance_tick calls move the battle.
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame

	var state: Dictionary = session.get("state")
	var battle_id := String(state.get("battle_id", ""))
	assert_eq(int(state.get("world_seed", -1)), 1701)
	assert_eq(int(state.get("combat_tick", -1)), 0,
		"fresh factory scene should not advance before the explicit test route")
	assert_eq(String(state.get("phase", "")), "action")
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "auto")
	await _press_action_for_one_tick(session, "rt09_mode")
	state = session.get("state")
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "manual")

	await _press_action_for_one_tick(session, "rt08_right")
	state = session.get("state")
	assert_true(bool(state["actors"]["hero"].get("is_moving", false)),
		"the actual scene input path starts the manual move")

	for expected_mode in ["assist", "auto"]:
		await _press_action_for_one_tick(session, "rt09_mode")
		state = session.get("state")
		assert_eq(String(state["actors"]["hero"]["control_mode"]), expected_mode)
		assert_true(bool(state["actors"]["hero"].get("is_moving", false)),
			"the live session preserves its movement through mode takeover")
		assert_eq(String(state["battle_id"]), battle_id)
	assert_eq(int(state.get("combat_tick", -1)), 4,
		"the input route should advance the scene exactly once per tested action")

	var stepped := 0
	while String(state.get("terminal_result", "")).is_empty() and stepped < MAX_ACTIVE_TICKS:
		session.call("_advance_tick")
		state = session.get("state")
		stepped += 1
	assert_eq(String(state.get("terminal_result", "")), "player_win",
		"the factory-loaded live session should resolve the same C02 encounter; tick=%d phase=%s"
		% [int(state.get("combat_tick", -1)), String(state.get("phase", ""))])
	assert_eq(String(state.get("battle_id", "")), battle_id)
	assert_eq(String(state.get("scenario_id", "")), "rt.scenario.c02_initial_auto")
	assert_eq(session.get("_hero_id"), "hero")
	assert_eq(session.get("player_actor_id"), "hero")
	while not bool(session.call("_is_terminal_drained", state)) and stepped < MAX_ACTIVE_TICKS:
		session.call("_advance_tick")
		state = session.get("state")
		stepped += 1
	assert_true(bool(session.call("_is_terminal_drained", state)),
		"the visible result is checked after the final projectile has resolved")
	var status_label: Label = session.get("status_label")
	assert_eq(status_label.text, "本局结果 · 少侠胜出",
		"the C02 scene shows the localized result after its actual player win")
	assert_false(status_label.text.contains("PLAYER_WIN"),
		"the visible result must not expose the reducer's terminal enum")
	print("C02 BattleSession completion: result=%s tick=%d stepped=%d" % [
		String(state.get("terminal_result", "")), int(state.get("combat_tick", -1)), stepped])

	viewport.queue_free()
	await get_tree().process_frame


func _press_action_for_one_tick(session: Node, action: String) -> void:
	Input.action_press(action)
	session.call("_advance_tick")
	Input.action_release(action)
	await get_tree().process_frame
