extends GutTest
## Real source screen / buttons / renderer nodes with synthetic viewport input.
## This is not native controller or visual acceptance evidence.

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const Keeper := preload("res://labs/skeleton_lab/presentation/keeper_hut_model_view.gd")
const BAMBOO := "tile.qinghe.bamboo_road"
const EASTERN := "tile.qinghe.eastern_fields"


func _mount(resolution: Vector2i = Vector2i(640, 360)) -> SkeletonEncounterTileScreen:
	var viewport := SubViewport.new(); viewport.size = resolution; add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	screen.enter({"template": SkeletonEncounterTileCatalog.template_for(BAMBOO),
		"can_act": true, "scavenge_ready": true, "local_area_id": "exterior", "player_position": [468, 1168]})
	viewport.add_child(screen); screen.set_process(false)
	return screen


func _require_stage(screen: SkeletonEncounterTileScreen) -> bool:
	var facts := screen.outdoor_scene_model_snapshot()
	assert_true(bool(facts["enabled"]), String(facts["diagnostic"]))
	assert_true(bool(facts["model_loaded"]), "real Bamboo and separate keeper must load")
	assert_false(bool(facts["fallback_visible"]))
	return bool(facts["enabled"]) and bool(facts["model_loaded"])


func _door(screen: SkeletonEncounterTileScreen) -> Button:
	for button: Button in screen.get("_door_buttons") as Array:
		if button.get_meta("local_door", "") == "keeper_hut": return button
	return null


func _press(screen: SkeletonEncounterTileScreen, event: InputEvent) -> void:
	screen.get_viewport().push_input(event, true)
	await get_tree().process_frame
	event = event.duplicate() as InputEvent
	event.set("pressed", false)
	screen.get_viewport().push_input(event, true)
	await get_tree().process_frame


func test_bamboo_uses_its_own_binding_and_never_enables_eastern_private_inspection() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	var facts := screen.outdoor_scene_model_snapshot()
	assert_eq(facts["renderer_kind"], "bamboo_road_shared_3d")
	assert_eq(facts["source_tile_id"], BAMBOO)
	var binding: Dictionary = screen.outdoor_scene_model_projection()["keeper_binding"]
	assert_eq(binding["source_tile_id"], BAMBOO)
	assert_eq(binding["source_collision_rect"], Keeper.SOURCE_BASE_RECT)
	assert_eq(binding["source_anchors"], Keeper.SOURCE_ANCHORS)
	assert_false(bool(screen.keeper_hut_model_projection()["enabled"]))
	assert_false(bool(screen.keeper_hut_model_snapshot()["source_eligible"]))
	assert_false(bool(screen.keeper_hut_model_snapshot()["inspection_available"]))
	assert_false(bool(screen.eastern_fields_model_projection()["enabled"]))
	assert_false(bool(screen.eastern_fields_model_snapshot()["model_loaded"]))
	assert_null(screen.get("_keeper_model_view"), "normal approved keeper mesh creates no Eastern private inspector")
	var before := screen.player_position()
	var key := InputEventKey.new(); key.keycode = KEY_Q; key.physical_keycode = KEY_Q; key.pressed = true
	await _press(screen, key)
	var pad := InputEventJoypadButton.new(); pad.button_index = JOY_BUTTON_RIGHT_STICK; pad.pressed = true
	await _press(screen, pad)
	assert_false(bool(screen.keeper_hut_model_snapshot()["inspector_visible"]))
	assert_eq(screen.outdoor_scene_model_snapshot()["viewport_instance_id"], facts["viewport_instance_id"])
	assert_true(bool(screen.outdoor_scene_model_snapshot()["viewport_live"]))
	assert_eq(screen.player_position(), before)


func test_bamboo_real_door_keeps_its24px_hit_region_at640_1280_and_overview() -> void:
	for resolution: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var screen := _mount(resolution)
		if not _require_stage(screen): return
		var button := _door(screen)
		assert_not_null(button)
		if button == null: return
		for overview: bool in [false, true]:
			if overview: screen.toggle_overview()
			var actual := button.get_global_transform_with_canvas() * (button.size * 0.5)
			var expected := (screen.get_node("%WorldRoot") as Control).get_global_transform_with_canvas() * Keeper.SOURCE_DOOR
			assert_lt(actual.distance_to(expected), 0.15)
			var canvas_size := button.get_global_transform_with_canvas().get_scale().abs() * button.size
			assert_lt(canvas_size.distance_to(Vector2(24, 24)), 0.15)
			assert_true(bool(screen.outdoor_scene_model_snapshot()["enabled"]))


func test_bamboo_source_blocker_and_accepted_atlas_remain_the_only_movement_authority() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	var source := screen.encounter_template()
	var before := screen.player_position()
	assert_true(screen.try_move(Vector2(0, -160)))
	var accepted := screen.player_position() - before
	assert_gt(absf(accepted.y), 0.0)
	assert_lt(absf(accepted.y), 160.0, "actual keeper base stops accepted travel, not the imported mesh")
	assert_false(screen.try_move(Vector2(0, -16)))
	var hero: Dictionary = screen.outdoor_scene_model_snapshot()["actors"][0]
	assert_eq(hero["source_body_origin"], screen.player_position())
	assert_eq(hero["source_feet"], screen.player_position() + Vector2(12, 33))
	assert_eq(hero["frame_kind"], "idle")
	assert_eq(screen.encounter_template(), source)


func test_bamboo_binding_drift_restores_fallback_without_reusing_an_eastern_identity() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	var id: int = screen.outdoor_scene_model_snapshot()["viewport_instance_id"]
	var template := screen.get("_template") as Dictionary
	template["region_props"][0]["blockers"] = [[18, 44, 155, 112]]
	screen.call("_sync_outdoor_scene_model")
	var facts := screen.outdoor_scene_model_snapshot()
	assert_false(bool(facts["enabled"]))
	assert_false(bool(facts["viewport_live"]))
	assert_true(bool(facts["fallback_visible"]))
	assert_eq(facts["viewport_instance_id"], id)
	assert_eq(facts["source_tile_id"], BAMBOO)
	assert_eq((screen.get_node("%WorldRoot") as Control).scale, Vector2.ONE)
	assert_false(bool(screen.keeper_hut_model_projection()["enabled"]))
	assert_false(bool(screen.keeper_hut_model_snapshot()["inspection_available"]))


func test_bamboo_hide_reuses_current_view_but_source_change_retires_and_recreates() -> void:
	var screen := _mount()
	if not _require_stage(screen): return
	var before := screen.player_position()
	var ordinary := screen.get("_outdoor_scene_view") as OutdoorSceneModelView
	var viewport := ordinary.get("_viewport") as SubViewport
	var id := viewport.get_instance_id()
	screen.hide()
	assert_eq(viewport.render_target_update_mode, SubViewport.UPDATE_DISABLED)
	screen.show()
	assert_eq(screen.outdoor_scene_model_snapshot()["viewport_instance_id"], id)
	assert_eq(screen.player_position(), before)
	screen.enter({"template": SkeletonEncounterTileCatalog.template_for(EASTERN),
		"can_act": true, "scavenge_ready": true, "local_area_id": "exterior", "player_position": [468, 1168]})
	screen.call("_apply_template")
	assert_eq(viewport.render_target_update_mode, SubViewport.UPDATE_DISABLED)
	assert_true(ordinary.is_queued_for_deletion())
	assert_true(bool(screen.eastern_fields_model_snapshot()["enabled"]))
	assert_eq(screen.outdoor_scene_model_snapshot()["source_tile_id"], EASTERN)
	assert_ne(screen.outdoor_scene_model_snapshot()["viewport_instance_id"], id)
	assert_true(bool(screen.outdoor_scene_model_snapshot()["last_retired_projection"]["retired"]))
	assert_eq(screen.outdoor_scene_model_snapshot()["last_retired_projection"]["source_tile_id"], BAMBOO)
