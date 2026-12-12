extends GutTest
## Synthetic native UI checks, distinct from human controller feel and world entry.

const ROOM_SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_accounts_hall_detached.tscn")
const CanonicalHash = preload("res://core/state_hash.gd")


func test_room_initial_and_reentered_draft_bounds_survive_deferred_container_layout() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var viewport := SubViewport.new()
		viewport.size = viewport_size
		viewport.disable_3d = true
		add_child(viewport)
		for entry: int in range(2):
			var session: RtBattleSession = ROOM_SCENE.instantiate()
			session.set_process(false)
			session.set_physics_process(false)
			viewport.add_child(session)
			for frame: int in range(4):
				await get_tree().process_frame
			var before := CanonicalHash.of(session.state)
			var panel := session.draft_panel
			var bounds := Rect2(Vector2.ZERO, viewport_size)
			assert_true(bounds.encloses(panel.get_global_rect()),
				"initial draft backdrop fits %s entry %d" % [viewport_size, entry])
			assert_lte(panel.get_global_rect().end.y, viewport_size.y - 27.0,
				"initial draft leaves the room footer visible")
			assert_true(panel.get_global_rect().encloses((panel.get("_confirm") as Control).get_global_rect()),
				"confirm remains inside the fitted panel")
			session._toggle_pause()
			session._toggle_pause()
			for frame: int in range(4):
				await get_tree().process_frame
			assert_true(bounds.encloses(panel.get_global_rect()), "resumed draft backdrop fits")
			assert_eq(CanonicalHash.of(session.state), before, "layout never advances battle state")
			session.queue_free()
			await get_tree().process_frame
		viewport.queue_free()
		await get_tree().process_frame


func test_room_draft_select_reorder_and_confirm_uses_offered_instances() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = ROOM_SCENE.instantiate()
	session.process_mode = Node.PROCESS_MODE_DISABLED
	viewport.add_child(session)
	await get_tree().process_frame
	assert_eq(session.state.get("phase", ""), "draft")
	assert_true(session.board_view.is_visible_in_tree())
	assert_true(session.draft_panel.is_visible_in_tree())
	assert_false(session.margin.visible)
	assert_true(session.gamepad_input_enabled)
	var initial_hash := CanonicalHash.of(session.state)
	var offered: Array = session.state["actors"]["player"]["deck_state"]["candidates"]
	assert_eq(offered.size(), 5)
	var panel := session.draft_panel
	var first_offer := panel.candidate_control(String(offered[0]), "toggle") as Button
	var descent := first_offer.get_node(first_offer.focus_neighbor_bottom) as Button
	assert_not_null(descent)
	assert_false(descent.disabled, "empty queue descends to enabled Confirm")
	for index: int in range(3):
		var toggle := panel.candidate_control(String(offered[index]), "toggle") as Button
		assert_not_null(toggle)
		if toggle != null:
			toggle.button_pressed = true
	panel._move_selected(String(offered[2]), -1)
	var ordered: Array = [String(offered[0]), String(offered[2]), String(offered[1])]
	assert_eq(panel.selected_instances, ordered)
	first_offer = panel.candidate_control(String(offered[0]), "toggle") as Button
	descent = first_offer.get_node(first_offer.focus_neighbor_bottom) as Button
	assert_false(descent.disabled, "chosen queue descends to enabled reorder control")
	assert_eq(descent, panel.candidate_control(String(offered[0]), "down"))
	assert_eq(CanonicalHash.of(session.state), initial_hash, "focus/selection/reorder are local proposals")
	panel._confirm_selection()
	assert_eq(session.state["phase"], "action")
	assert_eq(session.state["actors"]["player"]["deck_state"]["prepared"], ordered)
	assert_false(panel.visible)
	assert_true(session.board_view.is_visible_in_tree())
	assert_false(session.pause_button.visible, "the replaced hidden pause button cannot steal controller focus")
	viewport.queue_free()
	await get_tree().process_frame


func test_room_controller_pause_keeps_draft_and_terminal_focuses_return() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = ROOM_SCENE.instantiate()
	session.set("standalone_exit_button_text", "返回菜单")
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	var offered: Array = session.state["actors"]["player"]["deck_state"]["candidates"]
	var selected := session.draft_panel.candidate_control(String(offered[0]), "toggle") as Button
	selected.button_pressed = true
	var proposal: Array = session.draft_panel.selected_instances.duplicate()
	var before := CanonicalHash.of(session.state)
	var room_pause := session.get("_room_pause") as Button
	var room_exit := session.get("_room_exit") as Button
	assert_eq(room_exit.text, "返回菜单")
	await _tap_room_pad(viewport, JOY_BUTTON_START)
	assert_true(session.paused, "controller Start opens pause from a draft")
	assert_eq(CanonicalHash.of(session.state), before, "pause does not deal or commit a draft")
	assert_false(session.draft_panel.visible)
	assert_eq(viewport.gui_get_focus_owner(), room_pause, "visible room pause owns focus")
	assert_true(bool(session.get("room_hud").get("facts").get("controller_hints", false)))
	assert_true(room_pause.text.begins_with("Start"))
	assert_true((session.draft_panel.get("_input_note") as Label).text.begins_with("A"))
	await _tap_room_pad(viewport, JOY_BUTTON_DPAD_DOWN)
	assert_eq(viewport.gui_get_focus_owner(), room_exit, "D-pad reaches the visible return action")
	await _tap_room_pad(viewport, JOY_BUTTON_B)
	assert_true(session.paused, "B changes focus without resuming combat")
	assert_eq(viewport.gui_get_focus_owner(), room_pause)
	await _tap_room_pad(viewport, JOY_BUTTON_START)
	assert_false(session.paused)
	assert_true(session.draft_panel.visible)
	assert_eq(session.draft_panel.selected_instances, proposal, "resume preserves the local ordered proposal")
	assert_eq(CanonicalHash.of(session.state), before)
	session._process(0.0)
	assert_eq(viewport.gui_get_focus_owner(), session.draft_panel.candidate_control(String(offered[0]), "toggle"),
		"resumed draft regains an offered-card focus")
	var keyboard := InputEventKey.new()
	keyboard.physical_keycode = KEY_Q
	keyboard.pressed = true
	viewport.push_input(keyboard)
	assert_false(bool(session.get("room_hud").get("facts").get("controller_hints", true)))
	assert_true(room_pause.text.begins_with("Space"))
	assert_true((session.draft_panel.get("_input_note") as Label).text.begins_with("Enter"))
	keyboard.pressed = false
	viewport.push_input(keyboard)
	session._on_draft_confirmation(offered.slice(0, 3))
	# A projected terminal tests presentation focus only, not a combat outcome.
	session.state["terminal_result"] = "player_win"
	session.state["projectiles"] = ["late_looter_bolt|looter|enemy|4|7|-1|0|99|3|1|1|0|0"]
	session._refresh()
	assert_true(room_pause.visible, "released attacks retain an accessible pause/resume control")
	assert_true(room_exit.disabled, "return waits for the released ledger to drain")
	var inflight_before := CanonicalHash.of(session.state)
	await _tap_room_pad(viewport, JOY_BUTTON_START)
	assert_true(session.paused)
	assert_eq(viewport.gui_get_focus_owner(), room_pause)
	session._physics_process(1.0)
	assert_eq(CanonicalHash.of(session.state), inflight_before)
	await _tap_room_pad(viewport, JOY_BUTTON_START)
	assert_false(session.paused, "the visible control permits terminal drain to resume")
	session.state["projectiles"] = []
	session._refresh()
	await get_tree().process_frame
	assert_false(room_pause.visible, "terminal view offers return rather than resume")
	assert_true(room_exit.visible)
	assert_false(room_exit.disabled)
	assert_eq(viewport.gui_get_focus_owner(), room_exit)
	var terminal_before := CanonicalHash.of(session.state)
	await _tap_room_pad(viewport, JOY_BUTTON_START)
	assert_eq(CanonicalHash.of(session.state), terminal_before)
	assert_false(session.paused, "Start at a drained result keeps return focused")
	assert_eq(viewport.gui_get_focus_owner(), room_exit)
	viewport.queue_free()
	await get_tree().process_frame


func test_room_terminal_and_pause_focus_requests_cannot_outlive_same_frame_unmount() -> void:
	for terminal_focus: bool in [true, false]:
		var viewport := SubViewport.new()
		viewport.size = Vector2i(640, 360)
		viewport.disable_3d = true
		add_child(viewport)
		var return_button := Button.new()
		return_button.text = "返回世界"
		viewport.add_child(return_button)
		var session: RtBattleSession = ROOM_SCENE.instantiate()
		viewport.add_child(session)
		session.set_process(false)
		session.set_physics_process(false)
		await get_tree().process_frame
		await get_tree().process_frame
		var offered: Array = session.state["actors"]["player"]["deck_state"]["candidates"]
		session._on_draft_confirmation(offered.slice(0, 3))
		await get_tree().process_frame
		await get_tree().process_frame
		if terminal_focus:
			# Projection only: reproduce the host's immediate terminal removal,
			# without claiming a real combat outcome or settlement in this UI test.
			session.state["terminal_result"] = "player_win"
			session.state["projectiles"] = []
			session._refresh()
		else:
			session._toggle_pause()
			assert_true(session.paused)
		var before := CanonicalHash.of(session.state)
		viewport.remove_child(session)
		return_button.grab_focus()
		await get_tree().process_frame
		await get_tree().process_frame
		assert_engine_error_count(0, "removed room cannot focus an off-tree terminal/pause button")
		assert_eq(viewport.gui_get_focus_owner(), return_button,
			"the new visible owner retains focus after the old room callback drains")
		assert_eq(CanonicalHash.of(session.state), before, "deferred focus cannot mutate the detached battle")
		session.free()
		viewport.queue_free()
		await get_tree().process_frame


func test_room_pending_pause_focus_is_cancelled_when_resumed_before_deferred_flush() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var return_button := Button.new()
	return_button.text = "返回"
	viewport.add_child(return_button)
	var session: RtBattleSession = ROOM_SCENE.instantiate()
	viewport.add_child(session)
	# Disable the automatically enabled script callbacks after the node mounts;
	# this test drains deferred UI work without advancing the battle clock.
	session.set_process(false)
	session.set_physics_process(false)
	assert_false(session.is_processing())
	assert_false(session.is_physics_processing())
	await get_tree().process_frame
	await get_tree().process_frame
	var offered: Array = session.state["actors"]["player"]["deck_state"]["candidates"]
	session._on_draft_confirmation(offered.slice(0, 3))
	await get_tree().process_frame
	var before := CanonicalHash.of(session.state)
	var before_tick := int(session.state["combat_tick"])
	session._toggle_pause()
	session._toggle_pause()
	assert_false(session.paused)
	assert_eq(CanonicalHash.of(session.state), before, "pause/resume preserves canonical battle state")
	return_button.grab_focus()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), return_button,
		"a stale pause request cannot focus the still-visible active-battle pause control")
	assert_eq(int(session.state["combat_tick"]), before_tick, "deferred UI waits cannot advance the frozen test clock")
	assert_eq(CanonicalHash.of(session.state), before, "deferred focus cannot mutate canonical battle state")
	assert_engine_error_count(0)
	viewport.queue_free()
	await get_tree().process_frame


func test_room_held_movement_repeats_legal_steps_and_pause_requires_release() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = ROOM_SCENE.instantiate()
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	var offered: Array = session.state["actors"]["player"]["deck_state"]["candidates"]
	session._on_draft_confirmation(offered.slice(0, 3))
	var focused := viewport.gui_get_focus_owner()
	if focused != null:
		focused.release_focus()
	session._release_unheld_action_blocks()
	var held := InputEventJoypadButton.new()
	held.device = 0
	held.button_index = JOY_BUTTON_DPAD_LEFT
	held.pressed = true
	Input.parse_input_event(held)
	Input.flush_buffered_events()
	assert_true(Input.is_action_pressed("rt08_left"))
	var visited: Array[Vector2i] = []
	for index: int in range(35):
		session._advance_tick()
		var hero: Dictionary = session.state["actors"]["player"]
		var cell := Vector2i(int(hero["cell_x"]), int(hero["cell_y"]))
		if visited.is_empty() or visited.back() != cell:
			visited.append(cell)
	assert_eq(visited, [Vector2i(2, 7), Vector2i(1, 7), Vector2i(0, 7)],
		"one held input moves multiple legal cells, then stops at the board boundary")
	var before_pause := CanonicalHash.of(session.state)
	session._toggle_pause()
	session._physics_process(1.0)
	assert_eq(CanonicalHash.of(session.state), before_pause)
	session._toggle_pause()
	session._release_unheld_action_blocks()
	assert_true(session.get("_input_blocked_until_release").has("rt08_left"),
		"a held direction cannot leak through pause resume")
	for index: int in range(8):
		var proposals: Array[Dictionary] = session._read_player_commands()
		assert_true(proposals.is_empty())
	var released := held.duplicate() as InputEventJoypadButton
	released.pressed = false
	Input.parse_input_event(released)
	Input.flush_buffered_events()
	session._release_unheld_action_blocks()
	assert_false(session.get("_input_blocked_until_release").has("rt08_left"))
	held = held.duplicate() as InputEventJoypadButton
	held.button_index = JOY_BUTTON_DPAD_RIGHT
	Input.parse_input_event(held)
	Input.flush_buffered_events()
	var redirected: Array[Dictionary] = session._read_player_commands()
	assert_eq(redirected.size(), 1)
	if redirected.size() == 1:
		assert_eq(redirected[0]["kind"], "move")
		assert_eq(redirected[0]["payload"]["cell"], [1, 7], "new direction proposes one adjacent cell")
	released = released.duplicate() as InputEventJoypadButton
	released.button_index = JOY_BUTTON_DPAD_RIGHT
	Input.parse_input_event(released)
	Input.flush_buffered_events()
	viewport.queue_free()
	await get_tree().process_frame


func _tap_room_pad(viewport: SubViewport, button_index: int) -> void:
	var event := InputEventJoypadButton.new()
	event.device = 0
	event.button_index = button_index as JoyButton
	event.pressed = true
	viewport.push_input(event)
	await get_tree().process_frame
	event = InputEventJoypadButton.new()
	event.device = 0
	event.button_index = button_index as JoyButton
	event.pressed = false
	viewport.push_input(event)
	await get_tree().process_frame


func test_room_iso_picking_and_pause_preserve_canonical_state() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = ROOM_SCENE.instantiate()
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	var canvas := session.board_view.canvas
	for cell: Vector2i in [Vector2i(2, 7), Vector2i(9, 2), Vector2i(9, 7), Vector2i(12, 1)]:
		var point := canvas.order_cell_center_local(cell)
		assert_eq(canvas.order_cell_at_local_point(point), cell, "one render/pick projection")
	var offered: Array = session.state["actors"]["player"]["deck_state"]["candidates"]
	session._on_draft_confirmation(offered.slice(0, 3))
	var focused := viewport.gui_get_focus_owner()
	if focused != null:
		focused.release_focus()
	session._release_unheld_action_blocks()
	var previous_seq := int(session.state["actors"]["player"]["last_command_seq"])
	var move_event := InputEventKey.new()
	move_event.physical_keycode = KEY_D
	move_event.pressed = true
	Input.parse_input_event(move_event)
	Input.flush_buffered_events()
	assert_true(Input.is_action_pressed("rt08_right"), "physical D resolves through the session's action binding")
	assert_false(session._gameplay_ui_has_focus(), "hidden draft focus cannot suppress active movement")
	session._advance_tick()
	assert_eq(int(session.state["actors"]["player"]["last_command_seq"]), previous_seq + 1)
	assert_true(session.state["actors"]["player"]["is_moving"])
	assert_eq(session.state["actors"]["player"]["move_to_x"], 3,
		"one native D input proposes the adjacent cell and the reducer commits movement")
	var move_release := move_event.duplicate() as InputEventKey
	move_release.pressed = false
	Input.parse_input_event(move_release)
	Input.flush_buffered_events()
	var before := CanonicalHash.of(session.state)
	var pause_event := InputEventKey.new()
	pause_event.physical_keycode = KEY_SPACE
	pause_event.pressed = true
	session._input(pause_event)
	assert_true(session.paused)
	session._physics_process(1.0)
	assert_eq(CanonicalHash.of(session.state), before, "pause freezes ticks and deck/RNG")
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), session.get("_room_pause"))
	session._input(pause_event)
	assert_false(session.paused)
	assert_eq(CanonicalHash.of(session.state), before)
	viewport.queue_free()
	await get_tree().process_frame
