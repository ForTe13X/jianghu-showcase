extends GutTest
## Actual field, real source Buttons and isolated viewport events. Initial source
## positions are disclosed fixtures; these checks are not native journey evidence.

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const View := preload("res://labs/skeleton_lab/presentation/eastern_fields_model_view.gd")
const Keeper := preload("res://labs/skeleton_lab/presentation/keeper_hut_model_view.gd")
const FIELDS := "tile.qinghe.eastern_fields"


func _mount(tile_id: String = FIELDS, resolution: Vector2i = Vector2i(640, 360),
		position: Vector2 = Vector2(468, 1168)) -> SkeletonEncounterTileScreen:
	var viewport := SubViewport.new(); viewport.size = resolution; add_child_autofree(viewport)
	var context := {"template": SkeletonEncounterTileCatalog.template_for(tile_id),
		"can_act": true, "scavenge_ready": true, "local_area_id": "exterior"}
	if tile_id == FIELDS: context["player_position"] = [position.x, position.y]
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	screen.enter(context); viewport.add_child(screen); screen.set_process(false)
	return screen


func _require_stage(screen: SkeletonEncounterTileScreen) -> bool:
	var facts := screen.eastern_fields_model_snapshot()
	assert_true(bool(facts["enabled"]), String(facts["diagnostic"]))
	assert_true(bool(facts["model_loaded"]), "real field and keeper GLBs must load")
	assert_false(bool(facts["fallback_visible"]))
	return bool(facts["enabled"]) and bool(facts["model_loaded"])


func _door(screen: SkeletonEncounterTileScreen, id: String) -> Button:
	for candidate: Button in screen.get("_door_buttons") as Array:
		if candidate.get_meta("local_door", "") == id: return candidate
	return null


func _assert_location_labels_visible(screen: SkeletonEncounterTileScreen, expected: bool) -> void:
	var labels := screen.get("_location_labels") as Array
	assert_eq(labels.size(), (screen.encounter_template()["local_locations"] as Array).size(),
		"visibility checks cover every source location label")
	assert_gt(labels.size(), 0)
	for label: Label in labels:
		assert_eq(label.visible, expected, "location label: " + label.text)


func _pointer(viewport: Viewport, point: Vector2, kind: String) -> void:
	if kind == "motion":
		var motion := InputEventMouseMotion.new(); motion.position = point; motion.global_position = point
		viewport.push_input(motion, true)
	else:
		var button := InputEventMouseButton.new(); button.position = point; button.global_position = point
		button.button_index = MOUSE_BUTTON_LEFT; button.pressed = kind == "press"
		button.button_mask = MOUSE_BUTTON_MASK_LEFT if button.pressed else 0
		viewport.push_input(button, true)


func _click(viewport: Viewport, point: Vector2) -> void:
	for kind: String in ["motion", "press", "release"]:
		_pointer(viewport, point, kind)
		await get_tree().process_frame


func _key(viewport: Viewport, code: Key) -> void:
	var event := InputEventKey.new(); event.keycode = code; event.physical_keycode = code; event.pressed = true
	viewport.push_input(event, true)
	event = event.duplicate() as InputEventKey; event.pressed = false; viewport.push_input(event, true)
	await get_tree().process_frame


func _assert_no_source_intents(screen: SkeletonEncounterTileScreen) -> void:
	for intent: String in ["encounter_action_requested", "encounter_exit_requested", "rt_readiness_requested",
			"build_workspace_requested", "adjacent_edge_requested", "escort_ledger_enter_requested"]:
		assert_signal_not_emitted(screen, intent)


func test_eastern_public_api_rejects_all18_other_maps_and17_keep_their_existing_camera() -> void:
	var field := _mount()
	if not _require_stage(field): return
	assert_eq(field.keeper_hut_model_snapshot()["renderer_kind"], "eastern_fields_shared_3d")
	assert_eq(field.keeper_hut_model_projection()["source_collision_rect"], Rect2(402, 1004, 156, 112))
	var count := 0
	for id: String in WorldQingheHexRegion.tile_ids():
		if id == FIELDS: continue
		var other := _mount(id)
		assert_false(bool(other.eastern_fields_model_snapshot()["source_eligible"]), id)
		assert_false(bool(other.eastern_fields_model_snapshot()["model_loaded"]), id)
		assert_null(other.get_node("%WorldViewport").get_node_or_null("EasternFieldsSharedModel"), id)
		if id == "tile.qinghe.bamboo_road":
			assert_true(bool(other.outdoor_scene_model_snapshot()["model_loaded"]), "Bamboo has its own admitted adapter")
			assert_eq(other.outdoor_scene_model_snapshot()["source_tile_id"], id)
			assert_eq((other.get_node("%WorldRoot") as Control).scale, Vector2.ONE * 0.75)
			_assert_location_labels_visible(other, false)
		else:
			assert_false(bool(other.outdoor_scene_model_snapshot()["model_loaded"]), id)
			assert_eq((other.get_node("%WorldRoot") as Control).scale, Vector2.ONE, "other map camera remains unchanged: " + id)
			for label: Label in other.get("_location_labels") as Array:
				assert_true(label.visible, "other map labels remain visible: " + id)
		other.get_viewport().queue_free(); await get_tree().process_frame
		count += 1
	assert_eq(count, 18)


func test_collision_accepted_player_and_patrol_art_samples_are_the_exact_stage_inputs() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	var original_template := screen.encounter_template()
	var before := screen.player_position()
	assert_true(screen.try_move(Vector2(0, -160)), "accepted prefix approaches the real keeper base")
	var accepted := screen.player_position() - before
	assert_lt(absf(accepted.y), 160.0, "source base, not model mesh, stops the attempted move")
	assert_gt(absf(accepted.y), 0.0)
	var hero: Dictionary = screen.eastern_fields_model_snapshot()["actors"][0]
	var visual := screen.get("_player_visual") as TextureRect
	assert_eq(hero["source_body_origin"], screen.player_position())
	assert_eq(hero["source_feet"], screen.player_position() + Vector2(12, 33))
	assert_eq(hero["region"], (visual.texture as AtlasTexture).region)
	assert_eq(hero["facing_row"], screen.movement_presentation()["facing_row"])
	var stationary := screen.player_position()
	assert_false(screen.try_move(Vector2(0, -16)), "a fully blocked step cannot animate a requested displacement")
	assert_eq(screen.player_position(), stationary)
	assert_eq(screen.eastern_fields_model_snapshot()["actors"][0]["frame_kind"], "idle")
	screen.advance_actors(0.25)
	for actor: Dictionary in screen.eastern_fields_model_snapshot()["actors"]:
		if actor["id"] == "player": continue
		assert_eq(actor["source_body_origin"], screen.actor_position(actor["id"]))
	assert_eq(screen.encounter_template(), original_template, "rendering/accepted local motion cannot edit detached catalog source")


func test_real_door_hit_rect_matches_actual_camera_transform_at640_1280_and_overview() -> void:
	for resolution: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var screen := _mount(FIELDS, resolution)
		if not _require_stage(screen): return
		_assert_location_labels_visible(screen, false)
		assert_string_contains((screen.get_node("%Subtitle") as Label).text, "守路人小舍",
			"normal exploration retains its location in the header")
		var button := _door(screen, "keeper_hut")
		assert_not_null(button)
		if button == null: return
		var field_to_canvas := screen.get_global_transform_with_canvas()
		var stage := screen.get("_outdoor_scene_view") as EasternFieldsModelView
		var stage_to_canvas := stage.get_global_transform_with_canvas()
		var projected := stage_to_canvas * stage.project_source_position(Vector2(480, 1140))
		var actual_center := button.get_global_transform_with_canvas() * (button.size * 0.5)
		assert_lt(projected.distance_to(actual_center), 0.15)
		var to_field := field_to_canvas.affine_inverse() * button.get_global_transform_with_canvas()
		assert_lt(((to_field * button.size) - (to_field * Vector2.ZERO)).distance_to(Vector2(24, 24)), 0.05)
		assert_true(button.visible, "safe-rect visibility uses the real scaled rect, not a scale1 approximation")
		assert_true(screen.call("_distance_to_button", button) <= 58.0)
		screen.toggle_overview()
		assert_true(screen.overview_open())
		_assert_location_labels_visible(screen, true)
		assert_true(button.disabled)
		assert_false(button.visible)
		var overview_projection := stage_to_canvas * stage.project_source_position(Vector2(480, 1140))
		actual_center = button.get_global_transform_with_canvas() * (button.size * 0.5)
		assert_lt(overview_projection.distance_to(actual_center), 0.15)
		screen.toggle_overview()
		_assert_location_labels_visible(screen, false)
		assert_true(button.visible)
		assert_eq(button.get_meta("world_position"), Vector2(480, 1140), "projection cannot move the source interaction")


func test_near_keeper_framing_contains_actual_roof_and_actor_but_distant_pose_remains_balanced() -> void:
	var near := _mount()
	if not _require_stage(near): return
	var world_root := near.get_node("%WorldRoot") as Control
	var transform := near.get_global_transform_with_canvas().affine_inverse() * world_root.get_global_transform_with_canvas()
	var source_roof: Rect2 = near.keeper_hut_model_snapshot()["normal_visual_rect"]
	var projected_roof := Rect2(transform * source_roof.position, source_roof.size * world_root.scale)
	var safe := Rect2(0, 42, 640, 264)
	assert_true(safe.encloses(projected_roof), "actual imported tall roof stays below header and above footer at source return")
	var feet := near.player_position() + Vector2(12, 33)
	var projected_body := Rect2(transform * (feet - Vector2(24, 45)), Vector2(48, 48) * world_root.scale)
	assert_true(safe.encloses(projected_body), "the complete accepted actor remains visible during roof framing")
	var distant := _mount(FIELDS, Vector2i(640, 360), Vector2(1006, 654))
	if not _require_stage(distant): return
	assert_eq(distant.player_position(), Vector2(1006, 654))
	var distant_root := distant.get_node("%WorldRoot") as Control
	var distant_transform := distant.get_global_transform_with_canvas().affine_inverse() * distant_root.get_global_transform_with_canvas()
	var center := distant_transform * (distant.player_position() + Vector2(12, 18))
	assert_almost_eq(center.y, 42.0 + 264.0 * 0.58, 0.75, "distant source pose uses balanced default framing")
	assert_eq(distant_root.scale, Vector2(0.75, 0.75))


func test_stationary_resize_reframes_actual_source_and_hit_targets_without_a_movement_tick() -> void:
	var screen := _mount(FIELDS, Vector2i(1280, 720))
	if not _require_stage(screen): return
	var pose := screen.player_position()
	var viewport_id := int(screen.eastern_fields_model_snapshot()["viewport_instance_id"])
	(screen.get_viewport() as SubViewport).size = Vector2i(640, 360)
	await get_tree().process_frame
	assert_eq(screen.size, Vector2(640, 360), "full-rect anchors must follow the actual parent resize")
	assert_eq(screen.player_position(), pose)
	assert_eq(int(screen.eastern_fields_model_snapshot()["viewport_instance_id"]), viewport_id)
	var door := _door(screen, "keeper_hut")
	assert_true(door.visible)
	var to_field := screen.get_global_transform_with_canvas().affine_inverse() * door.get_global_transform_with_canvas()
	assert_true(Rect2(0, 42, 640, 264).encloses(Rect2(to_field * Vector2.ZERO, Vector2(24, 24))))
	var stage := screen.get("_outdoor_scene_view") as EasternFieldsModelView
	var projected := stage.get_global_transform_with_canvas() * stage.project_source_position(Vector2(480, 1140))
	assert_lt(projected.distance_to(door.get_global_transform_with_canvas() * (door.size * 0.5)), 0.15)


func test_real_viewport_door_click_enters_original_room_and_keyboard_return_restores_exact_source() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	await get_tree().process_frame
	screen.get_viewport().notify_mouse_entered()
	var button := _door(screen, "keeper_hut")
	assert_true(button.visible)
	var events: Array[String] = []
	button.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseMotion: events.append("motion")
		elif event is InputEventMouseButton: events.append("press" if event.is_pressed() else "release"))
	var point := button.get_global_transform_with_canvas() * (button.size * 0.5)
	await _click(screen.get_viewport(), point)
	assert_eq(events, ["motion", "press", "release"])
	assert_eq(screen.local_area_id(), "keeper_hut")
	assert_false(bool(screen.eastern_fields_model_snapshot()["enabled"]))
	assert_false(bool(screen.eastern_fields_model_snapshot()["last_retired_projection"]["viewport_live"]))
	assert_eq(screen.player_position(), Vector2(308, 344))
	await _key(screen.get_viewport(), KEY_E)
	assert_eq(screen.local_area_id(), "exterior")
	assert_eq(screen.player_position(), Vector2(468, 1168))
	assert_true(bool(screen.eastern_fields_model_snapshot()["enabled"]))
	assert_eq(screen.keeper_hut_model_projection()["source_door_hotspot"], Vector2(480, 1140))


func test_real_inspector_return_has_separate_camera_no_underlay_clickthrough_and_restores_shared_stage() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	await get_tree().process_frame
	screen.get_viewport().notify_mouse_entered()
	var before := screen.player_position()
	var ordinary_id := int(screen.eastern_fields_model_snapshot()["viewport_instance_id"])
	var exit := screen.get_node("%Exit") as Button
	watch_signals(screen); watch_signals(exit)
	await _key(screen.get_viewport(), KEY_Q)
	var inspection := screen.keeper_hut_model_snapshot()
	assert_true(bool(inspection["inspector_visible"]))
	assert_eq(inspection["renderer_kind"], "keeper_private_inspector")
	assert_ne(int(inspection["viewport_instance_id"]), ordinary_id)
	assert_eq(screen.eastern_fields_model_snapshot()["viewport_update_mode"], SubViewport.UPDATE_DISABLED)
	var close := screen.get("_keeper_inspect_close") as Button
	var events: Array[String] = []
	close.gui_input.connect(func(event: InputEvent) -> void:
		if event is InputEventMouseMotion: events.append("motion")
		elif event is InputEventMouseButton: events.append("press" if event.is_pressed() else "release"))
	var door := _door(screen, "keeper_hut")
	watch_signals(door)
	await _click(screen.get_viewport(), door.get_global_transform_with_canvas() * (door.size * 0.5))
	assert_true(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]))
	assert_signal_not_emitted(door, "gui_input")
	_assert_no_source_intents(screen)
	var point := exit.get_global_transform_with_canvas() * (exit.size * 0.5)
	assert_true(close.get_global_rect().has_point(point), "use actual Return/Exit overlap")
	await _click(screen.get_viewport(), point)
	assert_eq(events, ["motion", "press", "release"])
	assert_signal_not_emitted(exit, "gui_input")
	assert_signal_not_emitted(exit, "pressed")
	_assert_no_source_intents(screen)
	assert_eq(screen.player_position(), before)
	assert_false(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]))
	assert_eq(screen.keeper_hut_model_snapshot()["renderer_kind"], "eastern_fields_shared_3d")
	assert_eq(int(screen.eastern_fields_model_snapshot()["viewport_instance_id"]), ordinary_id)


func test_stage_failure_after_overview_restores_legacy_source_hit_rects_camera_and_no_stale_private_render() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	screen.toggle_overview()
	var viewport_id := int(screen.eastern_fields_model_snapshot()["viewport_instance_id"])
	var source := screen.get("_template") as Dictionary
	source["eastern_fields_layout"]["source_tile_id"] = "tile.qinghe.bamboo_road"
	screen.call("_sync_outdoor_scene_model")
	var facts := screen.eastern_fields_model_snapshot()
	assert_false(bool(facts["enabled"]))
	assert_false(bool(facts["viewport_live"]))
	assert_eq(facts["viewport_instance_id"], viewport_id, "failure clears the current viewport rather than inventing a new one")
	assert_true(bool(facts["fallback_visible"]))
	_assert_location_labels_visible(screen, true)
	for button: Button in screen.get("_door_buttons") as Array:
		assert_eq(button.size, Vector2(24, 24).max(button.get_combined_minimum_size()),
			"fallback restores the original requested size with its real theme minimum")
		assert_eq(button.position, (button.get_meta("world_position") as Vector2) - Vector2(12, 12),
			"fallback discards the inverse-sized overview position")
	screen.toggle_overview()
	_assert_location_labels_visible(screen, true)
	assert_eq((screen.get_node("%WorldRoot") as Control).scale, Vector2.ONE)
	assert_true((screen.get_node("%Player") as Control).visible)
	assert_true(bool(screen.keeper_hut_model_snapshot()["enabled"]), "baseline keeper fallback remains a real imported model")


func test_removing_owner_with_inspection_open_retires_both_actual_viewports() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	await _key(screen.get_viewport(), KEY_Q)
	assert_true(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]))
	var ordinary := (screen.get("_outdoor_scene_view") as EasternFieldsModelView).get("_viewport") as SubViewport
	var private_view := screen.get("_keeper_model_view") as KeeperHutModelView
	var inspector := private_view.get("_viewport") as SubViewport
	assert_ne(ordinary.get_instance_id(), inspector.get_instance_id())
	var owner := screen.get_parent()
	owner.remove_child(screen)
	assert_false(screen.is_inside_tree())
	assert_false(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]))
	assert_false(bool(screen.eastern_fields_model_snapshot()["enabled"]))
	assert_true(bool(screen.eastern_fields_model_snapshot()["last_retired_projection"]["retired"]))
	assert_true(bool(screen.keeper_hut_model_snapshot()["last_retired_projection"]["retired"]))
	assert_eq(ordinary.render_target_update_mode, SubViewport.UPDATE_DISABLED)
	assert_eq(inspector.render_target_update_mode, SubViewport.UPDATE_DISABLED)
	screen.free()
	await get_tree().process_frame


func test_hidden_owner_clears_stage_and_rearms_from_current_accepted_source_on_show() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	var before := screen.player_position()
	var id := int(screen.eastern_fields_model_snapshot()["viewport_instance_id"])
	screen.hide()
	assert_false(bool(screen.eastern_fields_model_snapshot()["enabled"]))
	assert_eq(screen.eastern_fields_model_snapshot()["viewport_update_mode"], SubViewport.UPDATE_DISABLED)
	screen.show()
	assert_true(bool(screen.eastern_fields_model_snapshot()["enabled"]))
	assert_eq(int(screen.eastern_fields_model_snapshot()["viewport_instance_id"]), id)
	assert_eq(screen.player_position(), before)
