extends GutTest
## Real field/model owner with synthetic component input. A factory source pose
## initializes each case; native traversal and human input are separate evidence.

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const View := preload("res://labs/skeleton_lab/presentation/keeper_hut_model_view.gd")
const FIELDS := "tile.qinghe.eastern_fields"


func after_each() -> void:
	Input.action_release("ui_right")
	await get_tree().process_frame


func _mount(tile_id: String = FIELDS, area_id: String = "exterior") -> SkeletonEncounterTileScreen:
	var state := SkeletonGameState.new_hex_game(91)
	state["player_tile"] = tile_id # Explicit initial fixture, not a journey from Town.
	var context := SkeletonMain.encounter_context(state)
	context["local_area_id"] = area_id
	context["player_position"] = [468, 1168] if area_id == "exterior" else [308, 344]
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	screen.enter(context)
	viewport.add_child(screen)
	screen.set_process(false)
	return screen


func _key(screen: SkeletonEncounterTileScreen, key: Key, pressed: bool = true) -> void:
	var event := InputEventKey.new()
	event.keycode = key
	event.pressed = pressed
	screen.call("_input", event)


func _joy(screen: SkeletonEncounterTileScreen, button: JoyButton) -> void:
	var event := InputEventJoypadButton.new()
	event.button_index = button
	event.pressed = true
	screen.call("_input", event)


func _require_model(screen: SkeletonEncounterTileScreen) -> bool:
	var facts := screen.keeper_hut_model_snapshot()
	assert_true(bool(facts["model_loaded"]), String(facts.get("diagnostic", "actual keeper model unavailable")))
	assert_true(bool(facts["enabled"]))
	assert_false(bool(facts["fallback_visible"]), "only one complete building visual is shown")
	return bool(facts["enabled"]) and bool(facts["model_loaded"])


func _assert_active_inspection(screen: SkeletonEncounterTileScreen, ordinary_viewport_id: int) -> int:
	var facts := screen.keeper_hut_model_snapshot()
	assert_true(bool(facts["inspector_visible"]))
	assert_true(bool(facts["enabled"]), "inspection must bind the actual source frame")
	assert_true(bool(facts["model_visible"]), "the actual private model is displayed")
	assert_true(bool(facts["inspecting"]))
	assert_eq(facts["projection_mode"], "unwarped_orthographic_inspection")
	var private_view := screen.get("_keeper_model_view") as KeeperHutModelView
	var actual_private_id := int(private_view.inspection_snapshot()["viewport_instance_id"])
	assert_eq(int(facts["viewport_instance_id"]), actual_private_id, "snapshot identifies the actual inspector viewport")
	assert_ne(actual_private_id, ordinary_viewport_id, "ordinary field and local orbit have distinct depth buffers")
	return actual_private_id


func test_only_actual_eastern_fields_instance_binds_shared_source_art() -> void:
	var screen := _mount()
	if not _require_model(screen):
		return
	var frame := screen.keeper_hut_model_projection()
	assert_eq(frame["source_collision_rect"], Rect2(402, 1004, 156, 112))
	assert_eq(frame["source_door_hotspot"], Vector2(480, 1140))
	assert_eq(frame["source_return_player_origin"], Vector2(468, 1168))
	assert_eq((frame["source_anchors"] as Dictionary).size(), 12)
	(frame["source_anchors"] as Dictionary)["SourceDoorHotspot"] = Vector2.ZERO
	assert_eq(screen.keeper_hut_model_projection()["source_anchors"]["SourceDoorHotspot"], Vector2(480, 1140))
	var bamboo := _mount("tile.qinghe.bamboo_road")
	assert_false(bool(bamboo.keeper_hut_model_projection()["enabled"]))
	assert_false(bool(bamboo.keeper_hut_model_snapshot()["model_loaded"]))
	var found_source := false
	for child: Node in bamboo.get_node("WorldViewport/WorldRoot/PropLayer").get_children():
		if child is TextureRect and (child as TextureRect).texture != null \
				and (child as TextureRect).texture.resource_path == View.SOURCE_TEXTURE:
			found_source = (child as TextureRect).visible
	assert_true(found_source, "shared PNG in the other actual field is retained")


func test_model_visual_envelope_cannot_change_source_blocker_or_door_gap() -> void:
	var screen := _mount()
	if not _require_model(screen):
		return
	var blockers := screen.get("_blockers") as Array
	assert_eq(blockers.count(Rect2(402, 1004, 156, 112)), 1, "source blocker is registered exactly once")
	assert_false(bool(screen.call("_position_is_walkable", Vector2(468, 1027))),
		"actual body foot at480/1060 remains inside the filled source solid")
	assert_true(bool(screen.call("_position_is_walkable", Vector2(468, 1122))),
		"actual door approach remains south of the unchanged solid")
	var facts := screen.keeper_hut_model_snapshot()
	assert_lt((facts["normal_visual_rect"] as Rect2).position.y, 960.0)
	assert_eq(screen.encounter_template()["interiors"]["keeper_hut"]["player_spawn"], [308, 344])
	assert_eq(screen.encounter_template()["interiors"]["keeper_hut"]["world_size"], [640, 416])


func test_unavailable_visual_cannot_remove_its_authored_occupied_ground() -> void:
	var screen := _mount("tile.qinghe.bamboo_road")
	var blockers := screen.get("_blockers") as Array
	var count_before := blockers.size()
	screen.call("_add_authored_prop", {"texture": "res://missing_keeper_visual_for_failure_test.png",
		"position": [32, 48], "size": [24, 24], "blockers": [[2, 3, 8, 9]]})
	assert_eq(blockers.size(), count_before + 1)
	assert_eq(blockers.back(), Rect2(34, 51, 8, 9),
		"failure injection covers collider authority, not a fake successful model")


func test_accepted_walk_behind_actual_model_fades_at_the_source_depth() -> void:
	var screen := _mount()
	if not _require_model(screen):
		return
	for target: Vector2 in [Vector2(364, 1168), Vector2(364, 965), Vector2(468, 965)]:
		assert_true(screen.try_move(target - screen.player_position()))
		assert_lt(screen.player_position().distance_to(target), 0.01,
			"the collision-accepted waypoint must be fully reached")
	assert_almost_eq(float(screen.keeper_hut_model_snapshot()["occlusion_alpha"]), 0.45, 0.001)
	for target: Vector2 in [Vector2(364, 965), Vector2(364, 1168), Vector2(468, 1168)]:
		assert_true(screen.try_move(target - screen.player_position()))
		assert_lt(screen.player_position().distance_to(target), 0.01)
	assert_almost_eq(float(screen.keeper_hut_model_snapshot()["occlusion_alpha"]), 1.0, 0.001)


func test_q_r3_inspection_pauses_actions_and_releases_direction_before_walking() -> void:
	var screen := _mount()
	if not _require_model(screen):
		return
	var initial_position := screen.player_position()
	var viewport_id := int(screen.keeper_hut_model_snapshot()["viewport_instance_id"])
	_key(screen, KEY_Q)
	var inspector_id := _assert_active_inspection(screen, viewport_id)
	assert_true(screen.civil_time_paused())
	assert_false(screen.adjacent_edge_context_allowed())
	assert_false(screen.try_move(Vector2(24, 0)))
	screen.call("_use_door", "keeper_hut")
	assert_eq(screen.local_area_id(), "exterior", "inspection cannot implicitly enter the room")
	screen.toggle_overview()
	assert_false(screen.overview_open())
	_joy(screen, JOY_BUTTON_DPAD_RIGHT)
	assert_gt(absf(float(screen.keeper_hut_model_snapshot()["camera_yaw"])), 0.0)
	assert_eq(int(screen.keeper_hut_model_snapshot()["viewport_instance_id"]), inspector_id, "orbit retains its actual private viewport")
	Input.action_press("ui_right")
	_joy(screen, JOY_BUTTON_B)
	var closed := screen.keeper_hut_model_snapshot()
	assert_false(bool(closed["inspector_visible"]))
	assert_true(bool(closed["enabled"]))
	assert_true(bool(closed["model_visible"]))
	assert_eq(closed["projection_mode"], "registered_cardinal_2_5d")
	assert_eq(int(closed["viewport_instance_id"]), viewport_id)
	assert_lt((closed["projected_anchors"]["SourceReturnPlayerOrigin"] as Vector2).distance_to(Vector2(468, 1168)), 0.25)
	assert_eq(float(closed["camera_yaw"]), 0.0)
	assert_eq(float(closed["camera_zoom"]), 1.0)
	assert_true(bool(closed["movement_rearm"]))
	assert_false(screen.try_move(Vector2(4, 0)), "held direction cannot move on the close frame")
	assert_eq(screen.player_position(), initial_position)
	Input.action_release("ui_right")
	screen.call("_process", 0.01)
	assert_false(bool(screen.keeper_hut_model_snapshot()["movement_rearm"]))
	assert_true(screen.try_move(Vector2(4, 0)))
	_joy(screen, JOY_BUTTON_RIGHT_STICK)
	assert_eq(_assert_active_inspection(screen, viewport_id), inspector_id, "reopening retains the inspector owner")
	_joy(screen, JOY_BUTTON_DPAD_LEFT)
	assert_gt(absf(float(screen.keeper_hut_model_snapshot()["camera_yaw"])), 0.0)
	_joy(screen, JOY_BUTTON_A)
	assert_false(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]))
	assert_true(bool(screen.keeper_hut_model_snapshot()["enabled"]))
	assert_eq(float(screen.keeper_hut_model_snapshot()["camera_yaw"]), 0.0)


func test_lost_private_inspector_admission_closes_modal_and_restores_actual_shared_world() -> void:
	var screen := _mount()
	if not _require_model(screen):
		return
	var viewport_id := int(screen.keeper_hut_model_snapshot()["viewport_instance_id"])
	_key(screen, KEY_Q)
	_assert_active_inspection(screen, viewport_id)
	# Explicit failure injection through the real admission-rejection path. This
	# cannot establish a successful import or substitute a fabricated model.
	var view := screen.get("_keeper_model_view") as KeeperHutModelView
	view.call("_reject_model", "injected model admission loss")
	screen.call("_sync_keeper_model")
	var failed := screen.keeper_hut_model_snapshot()
	assert_false(bool(failed["inspector_visible"]))
	assert_true(bool(failed["enabled"]), "private orbit failure cannot discard the separately admitted ordinary scene")
	assert_true(bool(failed["model_loaded"]))
	assert_eq(int(failed["viewport_instance_id"]), viewport_id)
	assert_false(bool(failed["fallback_visible"]))
	var private_failed := view.inspection_snapshot()
	assert_false(bool(private_failed["enabled"]))
	assert_false(bool(private_failed["model_loaded"]))
	assert_false(bool(private_failed["viewport_live"]))
	assert_false(screen.civil_time_paused())
	assert_eq((screen.get("_blockers") as Array).count(Rect2(402, 1004, 156, 112)), 1)


func test_real_door_retires_view_and_return_rebuilds_same_source_without_new_room_rules() -> void:
	var screen := _mount()
	if not _require_model(screen):
		return
	var before_template := screen.encounter_template()
	var old_viewport := int(screen.keeper_hut_model_snapshot()["viewport_instance_id"])
	var private_view := screen.get("_keeper_model_view") as KeeperHutModelView
	var old_private_viewport := int(private_view.inspection_snapshot()["viewport_instance_id"])
	_joy(screen, JOY_BUTTON_A)
	assert_eq(screen.local_area_id(), "keeper_hut")
	assert_eq(screen.player_position(), Vector2(308, 344))
	var retired: Dictionary = screen.keeper_hut_model_snapshot()["last_retired_projection"]
	assert_true(bool(retired.get("retired", false)))
	assert_eq(int(retired.get("viewport_instance_id", 0)), old_private_viewport)
	assert_eq(retired.get("viewport_update_mode"), SubViewport.UPDATE_DISABLED)
	assert_false(bool(retired.get("enabled", true)))
	assert_false(bool(retired.get("model_visible", true)))
	var shared_retired: Dictionary = screen.eastern_fields_model_snapshot()["last_retired_projection"]
	assert_eq(int(shared_retired["viewport_instance_id"]), old_viewport)
	assert_false(bool(shared_retired["enabled"]))
	assert_false(bool(shared_retired["viewport_live"]))
	assert_false(bool(screen.keeper_hut_model_projection()["enabled"]))
	_joy(screen, JOY_BUTTON_B)
	assert_eq(screen.local_area_id(), "exterior")
	assert_eq(screen.player_position(), Vector2(468, 1168))
	assert_eq(screen.encounter_template(), before_template)
	assert_true(_require_model(screen))
	assert_ne(int(screen.keeper_hut_model_snapshot()["viewport_instance_id"]), old_viewport)


func test_focus_modal_and_hidden_lifecycle_close_inspection_and_disable_retired_projection() -> void:
	var screen := _mount()
	if not _require_model(screen):
		return
	for hold: String in ["civil", "build", "readiness"]:
		_key(screen, KEY_Q)
		assert_true(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]), hold)
		match hold:
			"civil": screen.set_civil_time_hold(true)
			"build": screen.set_build_workspace_open(true)
			"readiness": screen.set_readiness_overlay_open(true)
		assert_false(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]), hold)
		match hold:
			"civil": screen.set_civil_time_hold(false)
			"build": screen.set_build_workspace_open(false)
			"readiness": screen.set_readiness_overlay_open(false)
		screen.set_process(false)
	_key(screen, KEY_Q)
	screen.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	assert_false(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]))
	screen.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	_key(screen, KEY_Q)
	screen.hide()
	var hidden := screen.keeper_hut_model_snapshot()
	assert_false(bool(hidden["inspector_visible"]))
	assert_false(bool(hidden["enabled"]))
	assert_eq(hidden["viewport_update_mode"], SubViewport.UPDATE_DISABLED)
	screen.show()
	assert_true(bool(screen.keeper_hut_model_snapshot()["enabled"]))

func _viewport_pointer_motion(viewport: Viewport, point: Vector2) -> void:
	var motion := InputEventMouseMotion.new()
	motion.position = point
	motion.global_position = point
	viewport.push_input(motion, true)


func _viewport_left_button(viewport: Viewport, point: Vector2, pressed: bool) -> void:
	var button := InputEventMouseButton.new()
	button.position = point
	button.global_position = point
	button.button_index = MOUSE_BUTTON_LEFT
	button.button_mask = MOUSE_BUTTON_MASK_LEFT if pressed else 0
	button.pressed = pressed
	viewport.push_input(button, true)


func _viewport_pointer_click(viewport: Viewport, point: Vector2) -> void:
	_viewport_pointer_motion(viewport, point)
	await get_tree().process_frame
	_viewport_left_button(viewport, point, true)
	await get_tree().process_frame
	_viewport_left_button(viewport, point, false)
	await get_tree().process_frame


func _viewport_inspection_toggle(screen: SkeletonEncounterTileScreen) -> void:
	var key := InputEventKey.new()
	key.keycode = KEY_Q
	key.physical_keycode = KEY_Q
	key.pressed = true
	screen.get_viewport().push_input(key, true)
	key = key.duplicate() as InputEventKey
	key.pressed = false
	screen.get_viewport().push_input(key, true)
	await get_tree().process_frame


func _assert_no_pointer_source_intents(screen: SkeletonEncounterTileScreen) -> void:
	for intent: String in ["encounter_action_requested", "encounter_exit_requested",
			"rt_readiness_requested", "build_workspace_requested", "adjacent_edge_requested",
			"escort_ledger_enter_requested", "navigate_requested", "world_requested",
			"crime_requested", "scavenge_requested"]:
		assert_signal_not_emitted(screen, intent, "pointer inspection must not propose a source action: " + intent)


func test_real_viewport_pointer_close_reaches_button_without_clicking_through_to_exit() -> void:
	var screen := _mount()
	if not _require_model(screen):
		return
	await get_tree().process_frame
	screen.get_viewport().notify_mouse_entered()
	var before := screen.player_position()
	var viewport_id := int(screen.keeper_hut_model_snapshot()["viewport_instance_id"])
	var exit_button := screen.get_node("%Exit") as Button
	watch_signals(screen)
	watch_signals(exit_button)
	await _viewport_inspection_toggle(screen)
	_assert_active_inspection(screen, viewport_id)
	var close_button := screen.get("_keeper_inspect_close") as Button
	watch_signals(close_button)
	var received: Array[String] = []
	close_button.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseMotion:
			received.append("motion")
		elif event is InputEventMouseButton and (event as InputEventMouseButton).button_index == MOUSE_BUTTON_LEFT:
			received.append("press" if event.is_pressed() else "release"))
	# This actual Exit button lies under the right part of the visible Return
	# button. No synthetic underlay or direct signal emission is used.
	var point := exit_button.get_global_transform_with_canvas() * (exit_button.size * 0.5)
	assert_true(close_button.is_visible_in_tree())
	assert_true(exit_button.is_visible_in_tree())
	assert_true(close_button.get_global_rect().has_point(point), "use a real Return/Exit overlap")
	_viewport_pointer_motion(screen.get_viewport(), point)
	await get_tree().process_frame
	_viewport_left_button(screen.get_viewport(), point, true)
	await get_tree().process_frame
	assert_true(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]), "ordinary Button action waits for release")
	_viewport_left_button(screen.get_viewport(), point, false)
	await get_tree().process_frame
	assert_eq(received, ["motion", "press", "release"], "the real GUI receives all three viewport events")
	assert_signal_emit_count(close_button, "pressed", 1)
	assert_signal_not_emitted(exit_button, "gui_input", "closing release must not be redispatched to the underlay")
	assert_signal_not_emitted(exit_button, "pressed")
	_assert_no_pointer_source_intents(screen)
	var closed := screen.keeper_hut_model_snapshot()
	assert_false(bool(closed["inspector_visible"]))
	assert_true(bool(closed["enabled"]))
	assert_true(bool(closed["model_visible"]))
	assert_eq(closed["projection_mode"], "registered_cardinal_2_5d")
	assert_eq(int(closed["viewport_instance_id"]), viewport_id)
	assert_eq(screen.player_position(), before)
	assert_eq(screen.local_area_id(), "exterior")
	assert_false(screen.overview_open())
	assert_false(screen.civil_time_paused())


func test_real_viewport_inspector_background_blocks_actual_map_build_exit_and_door() -> void:
	var screen := _mount()
	if not _require_model(screen):
		return
	await get_tree().process_frame
	screen.get_viewport().notify_mouse_entered()
	var before := screen.player_position()
	var viewport_id := int(screen.keeper_hut_model_snapshot()["viewport_instance_id"])
	var exit_button := screen.get_node("%Exit") as Button
	var map_button := screen.get_node("%MapToggle") as Button
	var build_button := screen.get("_build_workspace_button") as Button
	var door: Button
	for candidate: Button in screen.get("_door_buttons") as Array:
		if candidate.get_meta("local_door", "") == "keeper_hut":
			door = candidate
	assert_not_null(door, "use the real existing keeper entrance")
	if door == null:
		return
	watch_signals(screen)
	await _viewport_inspection_toggle(screen)
	var inspector_id := _assert_active_inspection(screen, viewport_id)
	var close_button := screen.get("_keeper_inspect_close") as Button
	# The Exit center is covered by Return; use its actual exposed right edge
	# as a background point, so this test does not intentionally press Return.
	var targets := [
		{"control": map_button, "point": map_button.get_global_transform_with_canvas() * (map_button.size * 0.5)},
		{"control": build_button, "point": build_button.get_global_transform_with_canvas() * (build_button.size * 0.5)},
		{"control": exit_button, "point": exit_button.get_global_rect().end - Vector2.ONE},
		{"control": door, "point": door.get_global_transform_with_canvas() * (door.size * 0.5)},
	]
	for target: Dictionary in targets:
		var underlay := target["control"] as Button
		var point: Vector2 = target["point"]
		assert_true(underlay.is_visible_in_tree(), "exercise a visible actual underlay")
		assert_true(screen.get_viewport().get_visible_rect().has_point(point))
		assert_false(close_button.get_global_rect().has_point(point), "this is inspector background")
		watch_signals(underlay)
		await _viewport_pointer_click(screen.get_viewport(), point)
		assert_eq(_assert_active_inspection(screen, viewport_id), inspector_id, "blocked pointer input cannot replace the modal viewport")
		assert_signal_not_emitted(underlay, "gui_input", "inspector background stops pointer dispatch")
		assert_signal_not_emitted(underlay, "pressed")
		_assert_no_pointer_source_intents(screen)
		assert_eq(screen.player_position(), before)
		assert_eq(screen.local_area_id(), "exterior")
		assert_false(screen.overview_open())
		assert_true(screen.civil_time_paused())
