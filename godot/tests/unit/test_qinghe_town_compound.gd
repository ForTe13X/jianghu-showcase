extends GutTest

const TOWN_SCENE := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")
const LEGACY_SERVICE_CELLS := [
	["qinghe.yunshang_cloth", Rect2i(8, 5, 13, 14), Vector2i(14, 18)],
	["qinghe.huichun_clinic", Rect2i(27, 5, 13, 14), Vector2i(33, 18)],
	["qinghe.east_teahouse", Rect2i(46, 4, 15, 15), Vector2i(53, 18)],
	["qinghe.sihai_inn", Rect2i(10, 36, 15, 15), Vector2i(17, 36)],
	["qinghe.post_station", Rect2i(34, 36, 15, 14), Vector2i(41, 36)],
	["qinghe.six_doors", Rect2i(68, 36, 16, 15), Vector2i(75, 36)],
]

var _joy_action_events: Dictionary = {}


func before_each() -> void:
	for action: StringName in [&"ui_accept", &"ui_cancel"]:
		_joy_action_events[action] = InputMap.action_get_events(action).duplicate(true)


func after_each() -> void:
	# Only tests alter mappings to exercise both launcher-independent routes.
	# Restore every original event, including unrelated keyboard/device bindings.
	for action: StringName in _joy_action_events:
		InputMap.action_erase_events(action)
		for event: InputEvent in _joy_action_events[action]:
			InputMap.action_add_event(action, event)
	_joy_action_events.clear()
	await get_tree().process_frame


func _flood_without_bridges(removed: Array) -> Dictionary:
	var visited := {}
	var frontier: Array[Vector2i] = [QingheTownLayout.EXTERIOR_SPAWN_CELL]
	var index := 0
	while index < frontier.size():
		var cell := frontier[index]
		index += 1
		if visited.has(cell) or QingheTownLayout.is_exterior_solid(cell):
			continue
		var removed_here := false
		for area in removed:
			if (area as Rect2i).has_point(cell):
				removed_here = true
				break
		if removed_here:
			continue
		visited[cell] = true
		for direction in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
			frontier.append(cell + direction)
	return visited


func test_compound_retains_source_services_floor_and_battle_anchors() -> void:
	assert_eq(QingheTownLayout.BUILDINGS.size(), LEGACY_SERVICE_CELLS.size() + 1,
		"the six original services plus one explicitly admitted residence")
	assert_eq(QingheTownLayout.building(QingheTownLayout.SOUTH_RESIDENCE_ID)["footprint"],
		Rect2i(8, 94, 12, 11))
	for pinned in LEGACY_SERVICE_CELLS:
		var entry := QingheTownLayout.building(pinned[0])
		assert_eq(QingheTownLayout.footprint(entry), pinned[1], pinned[0])
		assert_eq(entry["door_cell"], pinned[2], pinned[0])
	assert_eq(QingheTownLayout.EXTERIOR_SPAWN_CELL, Vector2i(2, 28))
	assert_eq(QingheTownLayout.declared_exit("west_gate")["cell"], Vector2i(0, 28))
	assert_eq(QingheTownLayout.JUNCTION_POSITION, Vector2(840, 456))
	assert_eq(QingheTownLayout.RIVAL_POSITION, Vector2(1064, 472))
	var tea := QingheTownLayout.building(QingheTownLayout.EAST_TEAHOUSE_ID)
	assert_eq(tea["partitions"][QingheTownLayout.FLOOR_1],
		[Rect2i(53, 5, 1, 4), Rect2i(53, 10, 1, 4)])
	assert_eq(QingheTownLayout.npc("npc.qinghe.a_he")["cell"], Vector2i(49, 10))
	assert_eq(QingheTownLayout.npc("npc.qinghe.shen_shuoshu")["cell"], Vector2i(57, 12))
	var arena := QingheTownLayout.east_teahouse_floor_1_arena_projection()
	assert_eq(arena["id"], "topology.arena.qinghe_east_teahouse_floor_1")
	assert_eq(arena["contact_edges"], [{"a": "teahouse_west", "b": "teahouse_east",
		"portals": [{"a_cell": [4, 2], "b_cell": [0, 2]}]}])


func test_two_bridges_are_real_routes_and_either_can_connect_the_south_bank() -> void:
	assert_eq(QingheTownLayout.BRIDGES.size(), 2)
	var destinations := [Vector2i(121, 22), Vector2i(121, 53), Vector2i(145, 60),
		Vector2i(31, 87), Vector2i(73, 93), Vector2i(130, 105)]
	var all_reachable := _flood_without_bridges([])
	for point in destinations:
		assert_true(all_reachable.has(point), "new compound area %s" % point)
	var none_open := _flood_without_bridges(QingheTownLayout.BRIDGES)
	assert_false(none_open.has(Vector2i(31, 87)), "water must cut the two riverbanks")
	assert_false(none_open.has(Vector2i(130, 105)))
	for removed in QingheTownLayout.BRIDGES:
		var one_open := _flood_without_bridges([removed])
		assert_true(one_open.has(Vector2i(31, 87)), "the other bridge remains a legal crossing")
		assert_true(one_open.has(Vector2i(130, 105)))


func test_water_stays_blocked_while_native_bridge_decks_are_walkable() -> void:
	for cell in [Vector2i(17, 74), Vector2i(58, 76), Vector2i(96, 85), Vector2i(143, 90)]:
		assert_true(QingheTownLayout.is_water_cell(cell), "%s" % cell)
		assert_true(QingheTownLayout.is_exterior_solid(cell))
		assert_false(QingheTownLayout.is_road(cell))
	for bridge in QingheTownLayout.BRIDGES:
		for y in range(bridge.position.y, bridge.end.y):
			for x in range(bridge.position.x, bridge.end.x):
				var cell := Vector2i(x, y)
				assert_false(QingheTownLayout.is_water_cell(cell), "%s" % cell)
				assert_false(QingheTownLayout.is_exterior_solid(cell), "%s" % cell)
				assert_true(QingheTownLayout.is_road(cell))


func test_court_walls_use_native_sections_and_leave_authored_gate_gaps() -> void:
	var horizontal_count := 0
	var vertical_count := 0
	for item in QingheTownLayout.EXTERIOR_SCENERY:
		var area := item["solid"] as Rect2i
		match String(item["kind"]):
			"wall_h":
				horizontal_count += 1
				assert_eq(area.size.y, 1)
				assert_eq((area.size.x * QingheTownLayout.CELL_SIZE) % 64, 0,
					"native64 wall sections must not stretch or overdraw the footprint")
			"wall_v":
				vertical_count += 1
				assert_eq(area.size.x, 1)
	assert_eq(horizontal_count, 9)
	assert_eq(vertical_count, 6)
	for gate in [Vector2i(122, 25), Vector2i(122, 34), Vector2i(122, 65)]:
		assert_false(QingheTownLayout.is_exterior_solid(gate))
		assert_true(QingheTownLayout.is_road(gate))
	for wall in [Vector2i(110, 25), Vector2i(130, 34), Vector2i(102, 12)]:
		assert_true(QingheTownLayout.is_exterior_solid(wall))


func test_screen_refuses_water_step_but_accepts_bridge_motion_without_world_mutation() -> void:
	var state := SkeletonGameState.new_game(140014)
	var state_before := StateHash.of(state)
	var town: SkeletonQingheTownScreen = TOWN_SCENE.instantiate()
	town.enter({"state": state,
		"location_projection": SkeletonMain.town_location_projection(state), "consumables": []})
	add_child_autofree(town)
	for cell in [Vector2i(28, 75), Vector2i(104, 85)]:
		var start := QingheTownLayout.cell_center(cell)
		town.set("_player", start)
		assert_false(bool(town.call("_try_move", Vector2(-16, 0))), "water is not a visual-only barrier")
		assert_eq(town.get("_player"), start)
		assert_true(bool(town.call("_try_move", Vector2(0, -16))), "the bridge is an actual walk route")
		assert_eq(town.get("_player"), start + Vector2(0, -16))
	assert_eq(StateHash.of(state), state_before)


func _movement_town() -> SkeletonQingheTownScreen:
	var state := SkeletonGameState.new_game(140015)
	var town: SkeletonQingheTownScreen = TOWN_SCENE.instantiate()
	town.enter({"state": state,
		"location_projection": SkeletonMain.town_location_projection(state), "consumables": []})
	add_child_autofree(town)
	town.set("_player", QingheTownLayout.cell_center(QingheTownLayout.JUNCTION_CELL))
	return town


func _key(town: SkeletonQingheTownScreen, code: Key, pressed: bool) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.pressed = pressed
	town.call("_input", event)


func _trigger(town: SkeletonQingheTownScreen, device_id: int, value: float) -> void:
	var event := InputEventJoypadMotion.new()
	event.device = device_id
	event.axis = JOY_AXIS_TRIGGER_RIGHT
	event.axis_value = value
	town.call("_input", event)


func test_held_shift_changes_real_stride_speed_then_releases_to_walk_and_idle() -> void:
	var town := _movement_town()
	var before_state := StateHash.of((town.get("_context") as Dictionary)["state"])
	Input.action_press("ui_right")
	var start := Vector2(town.get("_player"))
	town.call("_process", 1.0 / 60.0)
	assert_almost_eq(Vector2(town.get("_player")).x - start.x, 3.0, 0.001)
	assert_eq(town.motion_snapshot()["locomotion"], "walk")
	_key(town, KEY_SHIFT, true)
	start = Vector2(town.get("_player"))
	town.call("_process", 1.0 / 60.0)
	assert_almost_eq(Vector2(town.get("_player")).x - start.x, 4.95, 0.001)
	assert_eq(town.motion_snapshot()["locomotion"], "run")
	assert_same(town.call("_player_pose_sheet"), SkeletonQingheTownScreen.PLAYER_RUN_SHEET)
	_key(town, KEY_SHIFT, false)
	start = Vector2(town.get("_player"))
	town.call("_process", 1.0 / 60.0)
	assert_almost_eq(Vector2(town.get("_player")).x - start.x, 3.0, 0.001)
	assert_eq(town.motion_snapshot()["locomotion"], "walk")
	Input.action_release("ui_right")
	town.call("_process", 1.0 / 60.0)
	assert_eq(town.motion_snapshot()["frame_kind"], "idle")
	assert_eq(town.motion_snapshot()["facing_row"], 2)
	assert_eq(StateHash.of((town.get("_context") as Dictionary)["state"]), before_state)


func test_trigger_devices_focus_and_journal_cannot_leave_running_latched() -> void:
	var town := _movement_town()
	Input.action_press("ui_right")
	_trigger(town, 0, 0.8)
	_trigger(town, 1, 0.9)
	_trigger(town, 0, 0.0)
	town.call("_process", 1.0 / 60.0)
	assert_true(town.motion_snapshot()["run_requested"], "the still-held second device remains active")
	assert_eq(town.motion_snapshot()["locomotion"], "run")
	_trigger(town, 1, 0.0)
	town.call("_process", 1.0 / 60.0)
	assert_false(town.motion_snapshot()["run_requested"])
	assert_eq(town.motion_snapshot()["locomotion"], "walk")
	_key(town, KEY_SHIFT, true)
	town.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	var stopped := Vector2(town.get("_player"))
	town.call("_process", 1.0 / 60.0)
	assert_eq(town.get("_player"), stopped)
	assert_eq(town.motion_snapshot()["frame_kind"], "idle")
	town.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	town.call("_process", 1.0 / 60.0)
	assert_false(town.motion_snapshot()["run_requested"], "focus return does not rearm Shift or RT")
	assert_eq(town.motion_snapshot()["locomotion"], "walk")
	_key(town, KEY_SHIFT, true)
	town.call("_open_journal")
	stopped = Vector2(town.get("_player"))
	town.call("_process", 1.0 / 60.0)
	assert_eq(town.get("_player"), stopped)
	assert_false(town.motion_snapshot()["run_requested"])
	town.call("_close_journal")
	Input.action_release("ui_right")
	town.call("_process", 1.0 / 60.0)


func test_six_native_run_poses_follow_accepted_distance_and_water_refusal_idles() -> void:
	var town := _movement_town()
	assert_eq(SkeletonQingheTownScreen.PLAYER_RUN_SHEET.get_size(), Vector2(288, 192))
	assert_eq(SkeletonQingheTownScreen.ACTOR_PIVOT, Vector2(24, 45))
	for arm in [[Vector2.DOWN, 0], [Vector2.LEFT, 1], [Vector2.RIGHT, 2], [Vector2.UP, 3]]:
		town.set("_player", QingheTownLayout.cell_center(QingheTownLayout.JUNCTION_CELL))
		town.call("_settle_movement_presentation")
		var frames := []
		for _step in 6:
			assert_true(bool(town.call("_move_with_presentation", arm[0] * 8.0, 0.0, false, true)))
			var pose := town.motion_snapshot()
			frames.append(pose["frame_kind"])
			assert_eq(pose["facing_row"], arm[1])
			assert_same(town.call("_player_pose_sheet"), SkeletonQingheTownScreen.PLAYER_RUN_SHEET)
		assert_eq(frames, ["run_1", "run_2", "run_3", "run_4", "run_5", "run_0"])
	town.set("_player", QingheTownLayout.cell_center(Vector2i(28, 75)))
	town.call("_settle_movement_presentation")
	assert_true(bool(town.call("_move_with_presentation", Vector2(0, -8), 0.0, false, true)))
	var before := Vector2(town.get("_player"))
	assert_false(bool(town.call("_move_with_presentation", Vector2(-16, 0), 0.0, false, true)))
	assert_eq(town.get("_player"), before)
	assert_eq(town.motion_snapshot()["frame_kind"], "idle")
	assert_eq(town.motion_snapshot()["facing_row"], 3)
	assert_eq(town.motion_snapshot()["stride_distance"], 0.0)
	assert_same(town.call("_player_pose_sheet"), SkeletonQingheTownScreen.PLAYER_SHEET)


func test_atlas_dock_routes_explicitly_without_creating_world_mutation_or_escaping_modal() -> void:
	var town := _movement_town()
	var state_before := StateHash.of((town.get("_context") as Dictionary)["state"])
	watch_signals(town)
	var button := town.get("_atlas_button") as Button
	assert_eq(button.name, &"AtlasButton")
	assert_eq(button.text, "舆图")
	button.grab_focus()
	assert_same(town.get_viewport().gui_get_focus_owner(), button)
	button.pressed.emit()
	assert_signal_emitted_with_parameters(town, "navigate_requested", [SkeletonScreen.WORLD])
	assert_signal_emit_count(town, "navigate_requested", 1)
	_key(town, KEY_M, true)
	assert_signal_emit_count(town, "navigate_requested", 2, "the real keyboard shortcut reaches the same explicit atlas route")
	town.call("_open_journal")
	button.pressed.emit()
	_key(town, KEY_M, true)
	assert_signal_emit_count(town, "navigate_requested", 2, "the top modal owns interaction")
	assert_eq(StateHash.of((town.get("_context") as Dictionary)["state"]), state_before)


func _unmap_town_ab() -> void:
	for action: StringName in [&"ui_accept", &"ui_cancel"]:
		for event: InputEvent in InputMap.action_get_events(action):
			if event is InputEventJoypadButton \
					and (event as InputEventJoypadButton).button_index in [JOY_BUTTON_A, JOY_BUTTON_B]:
				InputMap.action_erase_event(action, event)


func _joy_button(town: SkeletonQingheTownScreen, button: JoyButton,
		pressed: bool, device: int = 0) -> void:
	var event := InputEventJoypadButton.new()
	event.device = device
	event.button_index = button
	event.pressed = pressed
	town.get_viewport().push_input(event, true)


func _tap_joy_button(town: SkeletonQingheTownScreen, button: JoyButton) -> void:
	_joy_button(town, button, true)
	_joy_button(town, button, false)


func test_unmapped_native_a_activates_focused_market_once_and_preserves_disabled_source_guard() -> void:
	_unmap_town_ab()
	var town := _movement_town()
	town.call("_update_actions")
	var action := town.get("_scavenge") as Button
	assert_true(action.is_visible_in_tree())
	assert_false(action.disabled)
	action.grab_focus()
	var before := StateHash.of((town.get("_context") as Dictionary)["state"])
	watch_signals(town)
	_joy_button(town, JOY_BUTTON_A, true)
	_joy_button(town, JOY_BUTTON_A, true)
	assert_signal_emit_count(town, "town_scavenge_requested", 1,
		"native A reaches the actual focused source button, without held repeats")
	assert_true(action.disabled, "the existing exactly-once pending guard remains authoritative")
	_joy_button(town, JOY_BUTTON_A, false)
	_tap_joy_button(town, JOY_BUTTON_A)
	assert_signal_emit_count(town, "town_scavenge_requested", 1)
	assert_eq(StateHash.of((town.get("_context") as Dictionary)["state"]), before,
		"a screen intent alone cannot commit canonical forage or RNG")


func test_unmapped_a_uses_nearby_e_from_nonbutton_focus_but_cannot_escape_top_modal() -> void:
	_unmap_town_ab()
	var town := _movement_town()
	town.call("_update_actions")
	assert_true(town.market_context_allowed())
	var action := town.get("_scavenge") as Button
	assert_true(action.is_visible_in_tree())
	assert_false(action.disabled)
	# An idle market deliberately hides the empty summary. Use its visible
	# actor Label as this test's nonbutton local-focus fixture instead.
	var local_focus := town.get("_actor_label") as Control
	assert_true(local_focus.is_visible_in_tree())
	local_focus.focus_mode = Control.FOCUS_ALL
	local_focus.grab_focus()
	assert_same(town.get_viewport().gui_get_focus_owner(), local_focus)
	var before := StateHash.of((town.get("_context") as Dictionary)["state"])
	watch_signals(town)
	_tap_joy_button(town, JOY_BUTTON_A)
	assert_signal_emit_count(town, "town_scavenge_requested", 1,
		"a nonbutton local focus uses the same nearby source intent as E")
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	assert_true(journal.visible)
	(town.get("_scavenge") as Button).pressed.emit()
	assert_signal_emit_count(town, "town_scavenge_requested", 1)
	_joy_button(town, JOY_BUTTON_B, true)
	assert_false(journal.visible)
	_joy_button(town, JOY_BUTTON_B, true)
	assert_signal_not_emitted(town, "navigate_requested", "holding B cannot close a modal and also leave Town")
	_joy_button(town, JOY_BUTTON_B, false)
	town.call("_open_detail", null, "Only the top detail owns A/B")
	var detail := town.get("_detail") as Control
	assert_true(detail.visible)
	_tap_joy_button(town, JOY_BUTTON_B)
	assert_false(detail.visible)
	assert_signal_not_emitted(town, "navigate_requested")
	_tap_joy_button(town, JOY_BUTTON_B)
	assert_signal_emitted_with_parameters(town, "navigate_requested", [SkeletonScreen.MENU])
	assert_signal_emit_count(town, "navigate_requested", 1)
	assert_eq(StateHash.of((town.get("_context") as Dictionary)["state"]), before,
		"local A/B intents and modal focus cannot commit world or RNG changes")


func test_raw_ab_only_belongs_to_focused_live_town_and_focus_loss_clears_held_press() -> void:
	_unmap_town_ab()
	var owner := _movement_town()
	var idle := _movement_town()
	watch_signals(owner)
	watch_signals(idle)
	(owner.get("_atlas_button") as Button).grab_focus()
	_joy_button(owner, JOY_BUTTON_A, true)
	assert_signal_emitted_with_parameters(owner, "navigate_requested", [SkeletonScreen.WORLD])
	assert_signal_not_emitted(idle, "navigate_requested", "a second idle Town cannot consume another Town's focus")
	assert_true((idle.get("_fallback_joy_held") as Dictionary).is_empty())
	_key(owner, KEY_SHIFT, true)
	owner.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	assert_false(owner.motion_snapshot()["run_requested"])
	_joy_button(owner, JOY_BUTTON_A, true)
	assert_signal_emit_count(owner, "navigate_requested", 1, "inactive window does not accept raw A")
	owner.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	(owner.get("_atlas_button") as Button).grab_focus()
	_joy_button(owner, JOY_BUTTON_A, true)
	assert_signal_emit_count(owner, "navigate_requested", 2, "focus return does not retain the old held latch")
	_joy_button(owner, JOY_BUTTON_A, false)
	owner.hide()
	_tap_joy_button(owner, JOY_BUTTON_B)
	assert_signal_emit_count(owner, "navigate_requested", 2)
	assert_signal_not_emitted(idle, "navigate_requested")


func test_existing_mapped_native_ab_reaches_gui_once_without_fallback_latches() -> void:
	_unmap_town_ab()
	for binding: Array in [[&"ui_accept", JOY_BUTTON_A], [&"ui_cancel", JOY_BUTTON_B]]:
		var event := InputEventJoypadButton.new()
		event.device = -1
		event.button_index = binding[1]
		InputMap.action_add_event(binding[0], event)
	var town := _movement_town()
	var open := town.get("_journal_button") as Button
	watch_signals(open)
	open.grab_focus()
	_tap_joy_button(town, JOY_BUTTON_A)
	assert_signal_emit_count(open, "pressed", 1, "mapped A must remain Godot GUI-owned")
	var journal := town.get("_journal") as SkeletonQingheJournal
	assert_true(journal.visible)
	_tap_joy_button(town, JOY_BUTTON_B)
	assert_false(journal.visible, "mapped cancel retains the existing close route")
	assert_true((town.get("_fallback_joy_held") as Dictionary).is_empty(),
		"both mapped press and release bypass fallback bookkeeping")


func test_unmapped_a_updates_toggle_state_before_pressed_in_top_journal_layer() -> void:
	_unmap_town_ab()
	var town := _movement_town()
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	# Existing Journal buttons are plain. This local fixture checks BaseButton's
	# toggle semantics if a focused Journal setting uses them; no new product UI.
	var toggle := Button.new()
	toggle.toggle_mode = true
	toggle.focus_mode = Control.FOCUS_ALL
	journal.add_child(toggle)
	var observed: Array = []
	toggle.toggled.connect(func(value: bool) -> void: observed.append(["toggled", value]))
	toggle.pressed.connect(func() -> void: observed.append(["pressed", toggle.button_pressed]))
	toggle.grab_focus()
	_tap_joy_button(town, JOY_BUTTON_A)
	assert_true(toggle.button_pressed)
	assert_eq(observed, [["toggled", true], ["pressed", true]])
	observed.clear()
	_tap_joy_button(town, JOY_BUTTON_A)
	assert_false(toggle.button_pressed)
	assert_eq(observed, [["toggled", false], ["pressed", false]])
