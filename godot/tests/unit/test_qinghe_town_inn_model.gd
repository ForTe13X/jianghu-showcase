extends GutTest
## Actual Town plus real imported model. Source-local placements below are
## explicit fixture setup, never evidence of Main travel/save or human input.

const SCENE := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")
const CivilProjection := preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")

var _town: SkeletonQingheTownScreen
var _state: Dictionary


func before_each() -> void:
	_release_actions()
	var fresh := SkeletonGameState.new_hex_game(191019)
	assert_true(SkeletonGameState.is_valid(fresh), "actual production factory source")
	var rng := RngService.new(SkeletonGameState.run_seed(fresh))
	rng.restore_cursors(SkeletonGameState.decode_rng_cursors(fresh[SkeletonGameState.RNG_CURSORS_KEY]))
	var minute := SkeletonGameState.plan_advance_civil_time(fresh, 1,
		QingheTownLayout.life_geometry(), rng)
	assert_true(bool(minute.get("ok", false)), String(minute.get("diagnostic", "")))
	_state = minute.get("candidate_state", fresh)
	assert_true(CivilProjection.source_valid(_state), "real committed roster, not posed fixture NPCs")
	_town = SCENE.instantiate() as SkeletonQingheTownScreen
	_town.enter(_context(_state))
	add_child_autofree(_town)
	_town.set_process(false)
	_town.set("_window_focused", true)


func after_each() -> void:
	_release_actions()
	await get_tree().process_frame


func _release_actions() -> void:
	for action in ["ui_left", "ui_right", "ui_up", "ui_down"]:
		Input.action_release(action)


func _context(state: Dictionary) -> Dictionary:
	return {"state": state, "location_projection": SkeletonMain.town_location_projection(state),
		"consumables": []}


func _place(cell: Vector2i, site := QingheTownLayout.SIHAI_INN_ID,
		floor_id := QingheTownLayout.FLOOR_1) -> void:
	# Deliberate source-local fixture pose. Movement assertions use the normal
	# swept movement owner and ordinary input after this setup.
	_town.set("_site_id", site)
	_town.set("_floor_id", floor_id)
	_town.set("_transition", "none")
	_town.set("_player", QingheTownLayout.cell_center(cell))
	_town.call("_sync_location_projection")
	_town.call("_sync_camera")
	_town.call("_update_actions")


func _key(keycode: Key, pressed := true) -> void:
	var event := InputEventKey.new()
	event.keycode = keycode
	event.pressed = pressed
	_town.call("_input", event)


func _joy(button: JoyButton, pressed := true) -> void:
	var event := InputEventJoypadButton.new()
	event.device = 4
	event.button_index = button
	event.pressed = pressed
	_town.call("_input", event)


func _position() -> Vector2:
	return _town.get("_player") as Vector2


func _canonical_bytes() -> PackedByteArray:
	return var_to_bytes((_town.get("_context") as Dictionary)["state"])


func _assert_live() -> bool:
	var snapshot := _town.inn_model_snapshot()
	assert_true(bool(snapshot["model_loaded"]), String(snapshot.get("diagnostic", "")))
	assert_true(bool(snapshot["enabled"]), "actual source inn must use its live model")
	return bool(snapshot["model_loaded"]) and bool(snapshot["enabled"])


func _assert_inactive(label: String) -> void:
	var snapshot := _town.inn_model_snapshot()
	assert_false(bool(snapshot["enabled"]), label)
	assert_false(bool(snapshot["inspector_visible"]), label + " inspector")
	assert_false(bool(snapshot["inspecting"]), label + " orbit")
	assert_eq(snapshot["actor_ids"], [], label + " must clear stale residents")
	var view := _town.get("_sihai_model_view") as SihaiInnModelView
	var viewport := view.get_node("SihaiModelViewport") as SubViewport
	assert_eq(viewport.render_target_update_mode, SubViewport.UPDATE_DISABLED,
		label + " must stop the independent viewport")


func _actor_poses(snapshot: Dictionary) -> Dictionary:
	var poses: Dictionary = {}
	for actor: Dictionary in snapshot["actors"]:
		poses[actor["id"]] = {"source_position": actor["source_position"],
			"world_feet": actor["world_feet"], "frame": actor["frame"],
			"source_row": actor["source_row"], "activity_fraction": actor["activity_fraction"]}
	return poses


func _assert_inn_card_above_dock(label: String) -> void:
	var sheet := _town.get("_interaction_sheet") as PanelContainer
	var card := sheet.get_global_rect()
	assert_true(sheet.is_visible_in_tree(), label)
	assert_true(Rect2(8, 56, 624, 256).encloses(card), label + " must stay inside the scene above the 320px dock")
	assert_lte(card.size.x, 208.0, label + " must retain compact width")
	for child in (_town.get("_local_actions") as Control).get_children():
		if child is Button and (child as Button).is_visible_in_tree():
			assert_true(card.encloses((child as Button).get_global_rect()), label + " must enclose every visible source action")


func _assert_visible_dock_bounds(expected_count: int, label: String) -> void:
	var dock := _town.get("_status_actions") as HBoxContainer
	var buttons: Array[Button] = []
	for child in dock.get_children():
		if child is Button and (child as Button).is_visible_in_tree():
			buttons.append(child as Button)
	assert_eq(buttons.size(), expected_count, label + " visible controls")
	var rect := dock.get_global_rect()
	assert_true(Rect2(0, 0, 640, 360).encloses(rect), label + " dock must fit the actual logical viewport")
	assert_almost_eq(rect.end.x, 632.0, 0.01, label + " right margin")
	assert_almost_eq(rect.end.y, 352.0, 0.01, label + " bottom margin")
	var minimum_width := float(dock.get_theme_constant("separation") * maxi(0, buttons.size() - 1))
	for button in buttons:
		minimum_width += button.get_combined_minimum_size().x
		assert_true(rect.encloses(button.get_global_rect()), label + " " + String(button.name))
		assert_true(Rect2(0, 0, 640, 360).encloses(button.get_global_rect()), label + " button cannot be clipped off screen")
	assert_almost_eq(rect.size.x, minimum_width, 0.01, label + " fits actual minimum widths and gaps")
	for index in buttons.size() - 1:
		assert_false(buttons[index].get_global_rect().intersects(buttons[index + 1].get_global_rect()), label + " controls must not overlap")


func test_real_north_door_and_swept_partition_gap_keep_source_authority() -> void:
	var canonical := _canonical_bytes()
	var entry := QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID)
	var outside := QingheTownLayout.exterior_spawn(entry)
	_place(QingheTownLayout.pixel_cell(outside), QingheTownLayout.SITE_STREET,
		QingheTownLayout.FLOOR_EXTERIOR)
	assert_false(bool(_town.inn_model_snapshot()["enabled"]), "ordinary street keeps the Town scene")
	var displacement := QingheTownLayout.interior_spawn(entry) - outside
	assert_true(bool(_town.call("_move_with_presentation", displacement, 0.0, true)),
		"the actual north door enters through the existing swept source path")
	assert_eq(_town.location_projection()["site_id"], QingheTownLayout.SIHAI_INN_ID)
	assert_eq(_town.location_projection()["transition"], "door_in")
	assert_eq(_position(), QingheTownLayout.interior_spawn(entry))
	if not _assert_live(): return
	_place(Vector2i(16, 40))
	var before := _position()
	assert_false(bool(_town.call("_move_with_presentation", Vector2.RIGHT * 16, 0.1, false)),
		"hiding geometry must not remove the actual source partition")
	assert_eq(_position(), before)
	_place(Vector2i(16, 43))
	assert_true(bool(_town.call("_move_with_presentation", Vector2.RIGHT * 16, 0.1, false)),
		"the authored source gap remains a real walk route")
	assert_eq(_position(), QingheTownLayout.cell_center(Vector2i(17, 43)))
	assert_eq(_canonical_bytes(), canonical, "rendering/local travel cannot write persistent facts")


func test_existing_stair_action_switches_source_plane_without_invented_physical_route() -> void:
	_place(Vector2i(23, 48))
	if not _assert_live(): return
	var canonical := _canonical_bytes()
	assert_eq(String(_town.get("_near_kind")), "stairs_up")
	_key(KEY_E)
	assert_eq(_town.location_projection()["floor_id"], QingheTownLayout.FLOOR_2)
	assert_eq(_position(), QingheTownLayout.stair_zone(
		QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID)).get_center())
	assert_eq(_town.inn_model_snapshot()["floor_id"], QingheTownLayout.FLOOR_2)
	assert_true((_town.inn_model_snapshot()["visible_groups"] as Array).has("Floor2"))
	assert_false((_town.inn_model_snapshot()["visible_groups"] as Array).has("Floor1"))
	_key(KEY_E, false)
	_key(KEY_E)
	assert_eq(_town.location_projection()["floor_id"], QingheTownLayout.FLOOR_1)
	assert_eq(_canonical_bytes(), canonical)


func test_inspector_freezes_real_player_residents_and_context_and_consumes_actions() -> void:
	_place(Vector2i(12, 38), QingheTownLayout.SIHAI_INN_ID, QingheTownLayout.FLOOR_2)
	if not _assert_live(): return
	_town.set("_civil_visual_phase", 0.25)
	assert_true(bool(_town.call("_move_with_presentation", Vector2.RIGHT * 4, 0.04, false, true)))
	assert_true(bool(_town.motion_snapshot()["moving"]), "fixture starts with actual accepted movement")
	var canonical := _canonical_bytes()
	var position := _position()
	_key(KEY_Q)
	var opened := _town.inn_model_snapshot()
	assert_true(bool(opened["inspector_visible"]))
	assert_true(_town.civil_time_paused(), "existing modal is the canonical clock pause gate")
	assert_eq(int(_town.motion_snapshot()["frame"]), 0)
	assert_false(bool(_town.motion_snapshot()["moving"]))
	var poses := _actor_poses(opened)
	assert_gt(poses.size(), 1, "the real source floor includes its actual resident roster")
	var phase := float(_town.get("_civil_visual_phase"))
	_key(KEY_RIGHT)
	_key(KEY_UP)
	_key(KEY_E)
	_key(KEY_TAB)
	_town.call("_process", 10.0)
	var inspected := _town.inn_model_snapshot()
	assert_ne(float(inspected["camera_yaw"]), 0.0)
	assert_ne(float(inspected["camera_zoom"]), 1.0)
	assert_eq(_position(), position, "directional input controls orbit, never the source player")
	assert_eq(float(_town.get("_civil_visual_phase")), phase, "NPC interpolation also remains held")
	assert_eq(_actor_poses(inspected), poses, "orbit cannot invent progress or move real resident feet")
	assert_eq(_canonical_bytes(), canonical)
	assert_false((_town.get("_journal") as Control).visible, "Tab is consumed by the inspector")
	assert_false(_town.housing_rest_context_allowed(), "a stale service cannot execute beneath the modal")
	_joy(JOY_BUTTON_B)
	assert_false(bool(_town.inn_model_snapshot()["inspector_visible"]))
	assert_false(_town.civil_time_paused())
	assert_eq(float(_town.inn_model_snapshot()["camera_yaw"]), 0.0)
	assert_eq(float(_town.inn_model_snapshot()["camera_zoom"]), 1.0)
	assert_eq(_canonical_bytes(), canonical)


func test_held_inspect_controls_need_release_before_source_movement_rearms() -> void:
	_place(Vector2i(12, 38), QingheTownLayout.SIHAI_INN_ID, QingheTownLayout.FLOOR_2)
	if not _assert_live(): return
	_key(KEY_Q)
	assert_true(bool(_town.inn_model_snapshot()["inspector_visible"]))
	Input.action_press("ui_right")
	_joy(JOY_BUTTON_DPAD_RIGHT)
	var position := _position()
	_joy(JOY_BUTTON_B)
	assert_false(bool(_town.inn_model_snapshot()["inspector_visible"]))
	_town.call("_process", 0.2)
	assert_eq(_position(), position, "holding the orbit direction cannot produce a movement burst on close")
	_joy(JOY_BUTTON_DPAD_RIGHT, false)
	_joy(JOY_BUTTON_B, false)
	Input.action_release("ui_right")
	_town.call("_process", 0.01)
	Input.action_press("ui_right")
	_town.call("_process", 0.02)
	assert_gt(_position().x, position.x, "fresh movement works after the held axis is actually released")
	assert_eq(_position().y, position.y, "default source movement stays cardinal after inspection")


func test_right_stick_repeat_cannot_close_or_reopen_until_release() -> void:
	_place(Vector2i(12, 38), QingheTownLayout.SIHAI_INN_ID, QingheTownLayout.FLOOR_2)
	if not _assert_live(): return
	_joy(JOY_BUTTON_RIGHT_STICK)
	assert_true(bool(_town.inn_model_snapshot()["inspector_visible"]))
	_joy(JOY_BUTTON_RIGHT_STICK)
	assert_true(bool(_town.inn_model_snapshot()["inspector_visible"]), "held opening press is consumed once")
	_joy(JOY_BUTTON_RIGHT_STICK, false)
	_joy(JOY_BUTTON_RIGHT_STICK)
	assert_false(bool(_town.inn_model_snapshot()["inspector_visible"]))
	_joy(JOY_BUTTON_RIGHT_STICK)
	assert_false(bool(_town.inn_model_snapshot()["inspector_visible"]), "held closing press cannot reopen")
	_joy(JOY_BUTTON_RIGHT_STICK, false)
	_joy(JOY_BUTTON_RIGHT_STICK)
	assert_true(bool(_town.inn_model_snapshot()["inspector_visible"]), "fresh physical press remains available")


func test_hidden_town_and_battle_hide_independent_view_and_reset_inspector() -> void:
	_place(Vector2i(13, 42))
	if not _assert_live(): return
	_key(KEY_Q)
	_key(KEY_RIGHT)
	_town.hide()
	_assert_inactive("hidden Town")
	_town.show()
	assert_true(bool(_town.inn_model_snapshot()["enabled"]))
	assert_eq(float(_town.inn_model_snapshot()["camera_yaw"]), 0.0)
	_key(KEY_Q)
	_town.set_local_battle_presentation(true)
	_assert_inactive("battle display handoff")
	_town.set_local_battle_presentation(false)
	assert_true(bool(_town.inn_model_snapshot()["enabled"]))
	assert_false(bool(_town.inn_model_snapshot()["inspector_visible"]))


func test_wrong_tile_and_malformed_local_projection_clear_stale_inn() -> void:
	_place(Vector2i(13, 42))
	if not _assert_live(): return
	_key(KEY_Q)
	var away := _state.duplicate(true)
	away["player_tile"] = "tile.qinghe.bamboo_road"
	_town.refresh_civil_context(_context(away))
	_assert_inactive("wrong active world tile")
	assert_false(bool(_town.inn_model_snapshot()["source_eligible"]))
	_key(KEY_Q)
	assert_false(bool(_town.inn_model_snapshot()["inspector_visible"]))
	_town.set_context(_context(_state))
	_place(Vector2i(13, 42))
	if not _assert_live(): return
	_key(KEY_Q)
	_town.set("_location_projection", {"tile_id": QingheTownLayout.TILE_ID,
		"site_id": QingheTownLayout.SIHAI_INN_ID, "floor_id": QingheTownLayout.FLOOR_2,
		"transition": "none"})
	_town.call("_sync_sihai_model_view")
	_assert_inactive("public and local source planes disagree")
	assert_eq(_canonical_bytes(), var_to_bytes(_state), "rejected projection cannot repair canonical facts")


func test_invalid_set_context_immediately_retires_idle_view_without_processing() -> void:
	_place(Vector2i(13, 42))
	if not _assert_live(): return
	assert_false(_town.is_processing(), "regression cannot rely on a future frame to clear stale 3D")
	assert_false(bool(_town.motion_snapshot()["moving"]), "idle gait settlement is a no-op")
	var canonical := var_to_bytes(_state)
	var incomplete := {"state": _state.duplicate(true)}
	for inspecting: bool in [false, true]:
		if inspecting:
			_key(KEY_Q)
			assert_true(bool(_town.inn_model_snapshot()["inspector_visible"]))
		_town.set_context(incomplete)
		# No process_frame, explicit sync or other presentation callback intervenes.
		_assert_inactive("invalid public context must retire the old inn immediately")
		assert_false(bool(_town.inn_model_snapshot()["source_eligible"]))
		assert_false((_town.get("_sihai_model_layer") as CanvasLayer).visible)
		assert_false((_town.get("_interaction_sheet") as Control).visible)
		assert_false((_town.get("_sihai_inspect_button") as Control).visible)
		assert_eq(var_to_bytes(_state), canonical, "context rejection cannot mutate the caller's canonical state")
		assert_eq(var_to_bytes(incomplete["state"]), canonical, "the rejected receipt also remains unchanged")
		_town.set_context(_context(_state))
		_place(Vector2i(13, 42))
		assert_true(bool(_town.inn_model_snapshot()["enabled"]), "a later valid source can mount its real view again")


func test_inn_context_card_fits_current_actions_and_stays_hidden_through_inspection() -> void:
	var entry := QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID)
	_place(QingheTownLayout.pixel_cell(QingheTownLayout.interior_spawn(entry)))
	if not _assert_live(): return
	assert_eq(String(_town.get("_near_kind")), "door_out")
	var canonical := _canonical_bytes()
	var sheet := _town.get("_interaction_sheet") as PanelContainer
	var action := _town.get("_site_action") as Button
	await get_tree().process_frame
	await get_tree().process_frame
	assert_true(sheet.is_visible_in_tree())
	assert_lte(sheet.size.x, 208.0, "live inn keeps a narrow action card")
	assert_lt(sheet.size.y, 100.0, "one actual transition action has no empty prose block")
	assert_true(action.is_visible_in_tree())
	assert_false((_town.get("_role_label") as Label).visible, "detailed role prose remains in detail/journal facts")
	assert_false((_town.get("_dialogue") as Label).visible)
	_key(KEY_Q)
	assert_true(bool(_town.inn_model_snapshot()["inspector_visible"]))
	assert_false(sheet.visible, "inspector must expose the building instead of its old context card")
	assert_false((_town.get("_hint") as Label).visible, "the ordinary context hint is also suppressed")
	assert_false((_town.get("_status_actions") as Control).visible, "ordinary dock cannot overlap the inspector return bar")
	_town.refresh_civil_context(_context(_state))
	assert_false(sheet.visible, "a real context refresh must not resurrect the card beneath inspection")
	assert_false(action.is_visible_in_tree(), "hidden source actions cannot obstruct the inspector")
	assert_false((_town.get("_status_actions") as Control).visible)
	_joy(JOY_BUTTON_B)
	assert_false(bool(_town.inn_model_snapshot()["inspector_visible"]))
	assert_true(sheet.is_visible_in_tree(), "close recomputes the current actual source interaction")
	assert_true((_town.get("_status_actions") as Control).is_visible_in_tree())
	assert_eq(String(_town.get("_near_kind")), "door_out")
	assert_true(action.is_visible_in_tree())
	assert_false(action.disabled)
	assert_eq(_canonical_bytes(), canonical)


func test_inspect_dock_fits_four_buttons_and_restores_three_after_context_changes() -> void:
	_place(Vector2i(59, 17), QingheTownLayout.SITE_STREET, QingheTownLayout.FLOOR_EXTERIOR)
	for _frame in 3:
		await get_tree().process_frame
	_assert_visible_dock_bounds(3, "ordinary Town dock")
	assert_eq((_town.get("_status_actions") as Control).get_global_rect(), Rect2(496, 320, 136, 32))
	var canonical := _canonical_bytes()
	_place(Vector2i(13, 42))
	if not _assert_live(): return
	assert_lte((_town.get("_status_actions") as Control).get_global_rect().end.x, 632.0,
		"right anchoring must already be safe before deferred child layout")
	for _frame in 3:
		await get_tree().process_frame
	_assert_visible_dock_bounds(4, "source-eligible inn dock")
	var inspect_button := _town.get("_sihai_inspect_button") as Button
	inspect_button.grab_focus()
	assert_true(inspect_button.has_focus(), "the fourth action must be a real visible focus target")
	_key(KEY_Q)
	assert_false((_town.get("_status_actions") as Control).is_visible_in_tree())
	_joy(JOY_BUTTON_B)
	for _frame in 3:
		await get_tree().process_frame
	_assert_visible_dock_bounds(4, "dock restored after inspection")
	_place(Vector2i(59, 17), QingheTownLayout.SITE_STREET, QingheTownLayout.FLOOR_EXTERIOR)
	for _frame in 3:
		await get_tree().process_frame
	_assert_visible_dock_bounds(3, "dock after source eligibility is removed")
	assert_eq((_town.get("_status_actions") as Control).get_global_rect(), Rect2(496, 320, 136, 32),
		"the original three-control footprint must return after deferred minimum changes")
	assert_eq(_canonical_bytes(), canonical)


func test_cold_upstairs_rest_card_refits_after_deferred_layout_and_inspector_close() -> void:
	# Build actual World-derived companion facts so the wrapped rest diagnostic
	# is present. These are detached fixture adoptions, not cold Main save proof.
	var geometry := QingheTownLayout.life_geometry()
	var pose := _town.current_civilian_act_bookmark()
	var plan := SkeletonGameState.plan_enable_civil_response(_state, geometry, pose)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)): return
	plan = SkeletonGameState.plan_set_player_local_pose(plan["candidate_state"], geometry, pose)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)): return
	plan = SkeletonGameState.plan_enable_civil_pursuit(plan["candidate_state"], geometry)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)): return
	plan = SkeletonGameState.plan_enable_lu_qing_companion(plan["candidate_state"], geometry)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)): return
	_state = plan["candidate_state"]
	var context := _context(_state)
	context["lu_qing_companion"] = SkeletonGameState.lu_qing_companion_facts(_state)
	assert_false((context["lu_qing_companion"] as Dictionary).is_empty(), "real rest service copy must exercise initial wrapping")
	_town.free()
	_town = SCENE.instantiate() as SkeletonQingheTownScreen
	_town.enter(context)
	add_child_autofree(_town)
	_town.set_process(false)
	_town.set("_window_focused", true)
	var point := QingheTownLayout.cell_center(Vector2i(12, 38))
	var upstairs := {"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
		"site_id": QingheTownLayout.SIHAI_INN_ID, "floor_id": QingheTownLayout.FLOOR_2,
		"player_position_milli": [roundi(point.x * 1000.0), roundi(point.y * 1000.0)],
		"transition": "stairs_up", "facing_row": 3}
	assert_true(_town.restore_civilian_act_bookmark(upstairs), "same public post-ready restore used by cold Main")
	if not _assert_live(): return
	assert_eq(String(_town.get("_near_kind")), "housing_rest")
	assert_true((_town.get("_lu_service_hint") as Label).is_visible_in_tree())
	assert_false(String((_town.get("_lu_service_hint") as Label).text).is_empty())
	var canonical := _canonical_bytes()
	for frame in 6:
		await get_tree().process_frame
		if frame in [2, 5]:
			_assert_inn_card_above_dock("cold ready/restore after deferred content layout")
	_key(KEY_Q)
	assert_false((_town.get("_interaction_sheet") as Control).visible)
	_town.refresh_civil_context(context)
	await get_tree().process_frame
	_joy(JOY_BUTTON_B)
	for frame in 6:
		await get_tree().process_frame
		if frame in [2, 5]:
			_assert_inn_card_above_dock("rest card after inspector/context refresh")
	assert_eq(_canonical_bytes(), canonical, "layout convergence cannot mutate the World or service source")
	assert_eq(_town.current_civilian_act_bookmark(), upstairs)


func test_moving_town_removal_retires_view_without_camera_restart_or_source_write() -> void:
	_place(Vector2i(12, 38), QingheTownLayout.SIHAI_INN_ID, QingheTownLayout.FLOOR_2)
	if not _assert_live(): return
	assert_true(bool(_town.call("_move_with_presentation", Vector2.RIGHT * 4, 0.04, false, true)))
	assert_true(bool(_town.motion_snapshot()["moving"]), "exit must settle an actual accepted moving actor")
	var canonical := _canonical_bytes()
	var pose := _town.current_civilian_act_bookmark()
	var previous_frame := _town.sihai_model_projection()
	var view := _town.get("_sihai_model_view") as SihaiInnModelView
	var viewport := view.get_node("SihaiModelViewport") as SubViewport
	var camera_position: Vector3 = view.inspection_snapshot()["camera_position"]
	assert_eq(viewport.render_target_update_mode, SubViewport.UPDATE_ALWAYS)
	_town.get_parent().remove_child(_town)
	assert_false(_town.is_inside_tree())
	assert_false(view.is_inside_tree(), "the 3D children exit before Town's gait settlement callback")
	_assert_inactive("removed moving Town")
	assert_false(bool(_town.motion_snapshot()["moving"]), "retired gait is idle")
	assert_eq(_town.current_civilian_act_bookmark(), pose, "teardown cannot move the accepted source feet")
	assert_eq(_canonical_bytes(), canonical)
	# Exercise the concrete late parent/layout/projection callbacks after exit.
	# None may call a detached Camera3D or resume the independent renderer.
	_town.call("_sync_sihai_model_view")
	view.present(previous_frame)
	view.set_inspecting(true)
	view.adjust_inspection(PI / 2.0, 0.2)
	view.call("_update_camera")
	view.call("_layout_view")
	view.call("_update_focus_label")
	assert_eq(view.project_source_position(Vector2(280, 584), "floor_1"), Vector2.ZERO)
	_assert_inactive("late callbacks after Town removal")
	assert_eq(view.inspection_snapshot()["camera_position"], camera_position, "late callbacks cannot retarget the retired camera")
	assert_eq(_canonical_bytes(), canonical, "the detached renderer has no state writer")
	_town.free()
	_town = null
	await get_tree().process_frame
