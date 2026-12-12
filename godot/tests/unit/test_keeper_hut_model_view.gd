extends GutTest
## Actual imported building checks. Camera math is not a visual-quality,
## performance, world-traversal or physical-controller acceptance claim.

const View := preload("res://labs/skeleton_lab/presentation/keeper_hut_model_view.gd")
var _view: KeeperHutModelView


func before_each() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	_view = View.new()
	viewport.add_child(_view)


func after_each() -> void:
	await get_tree().process_frame


func _frame() -> Dictionary:
	return {"schema_version": 1, "enabled": true, "source_tile_id": "tile.qinghe.eastern_fields",
		"local_area_id": "exterior", "prop_index": 0, "source_draw_rect": Rect2(384, 960, 192, 176),
		"source_collision_rect": Rect2(402, 1004, 156, 112),
		"source_depth_anchor": Vector2(480, 1118.4), "source_door_hotspot": Vector2(480, 1140),
		"source_return_player_origin": Vector2(468, 1168), "source_anchors": View.SOURCE_ANCHORS.duplicate(true)}


func _present() -> bool:
	_view.present(_frame())
	var facts := _view.inspection_snapshot()
	assert_true(bool(facts["model_loaded"]), String(facts["diagnostic"]))
	assert_true(bool(facts["enabled"]), "the actual admitted GLB must load, never a fabricated mesh fixture")
	return bool(facts["model_loaded"]) and bool(facts["enabled"])


func _assert_cleared() -> void:
	var facts := _view.inspection_snapshot()
	assert_false(bool(facts["enabled"]))
	assert_false(bool(facts["model_visible"]))
	assert_false(bool(facts["inspecting"]))
	assert_false(bool(facts["viewport_live"]))
	assert_eq(facts["viewport_update_mode"], SubViewport.UPDATE_DISABLED)
	assert_eq(facts["projected_anchors"], {})
	assert_eq(float(facts["camera_yaw"]), 0.0)
	assert_eq(float(facts["camera_zoom"]), 1.0)


func test_real_import_has_exact_semantic_members_and_registered_twelve_anchors() -> void:
	if not _present():
		return
	var facts := _view.inspection_snapshot()
	assert_eq(int(facts["mesh_count"]), 5)
	assert_eq(int(facts["source_anchor_count"]), 12)
	assert_gt(int(facts["triangle_count"]), 1000, "real authored geometry is loaded")
	assert_eq(facts["visible_groups"], ["Doors", "ExteriorDetails", "Roof", "TimberFrame", "Walls"])
	var anchors: Dictionary = facts["projected_anchors"]
	for name: String in View.SOURCE_ANCHORS:
		assert_true(anchors.has(name), "actual imported anchor " + name)
		if anchors.has(name):
			assert_lt((anchors[name] as Vector2).distance_to(View.SOURCE_ANCHORS[name]), 0.25,
				"actual camera projection registers " + name)
	var bounds: Rect2 = facts["normal_visual_rect"]
	assert_lt(bounds.position.y, 960.0, "new roof extent is not cropped to the old sprite")
	assert_gt(bounds.size.x, 0.0)
	assert_gt(bounds.size.y, 0.0)
	assert_eq(facts["projection_mode"], "registered_cardinal_2_5d")


func test_ground_axes_and_asymmetric_return_preserve_exact_source_pixels() -> void:
	if not _present():
		return
	var center := _view.project_source_position(Vector2(480, 1060))
	var east := _view.project_source_position(Vector2(496, 1060))
	var north := _view.project_source_position(Vector2(480, 1044))
	var returned := _view.project_source_position(Vector2(468, 1168))
	assert_lt(center.distance_to(Vector2(480, 1060)), 0.25)
	assert_lt((east - center).distance_to(Vector2(16, 0)), 0.25)
	assert_lt((north - center).distance_to(Vector2(0, -16)), 0.25)
	assert_lt(returned.distance_to(Vector2(468, 1168)), 0.25,
		"the return origin cannot be mistaken for a centered door or reflected south axis")


func test_inspection_moves_camera_only_and_close_restores_registered_projection() -> void:
	if not _present():
		return
	var model := _view.get("_model") as Node3D
	var before := model.transform
	var normal: Rect2 = _view.inspection_snapshot()["normal_visual_rect"]
	_view.set_inspecting(true)
	_view.adjust_inspection(PI * 0.5, 0.2)
	var inspecting := _view.inspection_snapshot()
	assert_true(bool(inspecting["inspecting"]))
	assert_almost_eq(float(inspecting["camera_yaw"]), PI * 0.5, 0.001)
	assert_almost_eq(float(inspecting["camera_zoom"]), 1.2, 0.001)
	assert_eq(inspecting["projection_mode"], "unwarped_orthographic_inspection")
	assert_eq(model.transform, before, "inspection cannot rotate or resize source geometry")
	_view.set_inspecting(false)
	var restored := _view.inspection_snapshot()
	assert_false(bool(restored["inspecting"]))
	assert_eq(float(restored["camera_yaw"]), 0.0)
	assert_eq(float(restored["camera_zoom"]), 1.0)
	assert_eq(restored["normal_visual_rect"], normal)
	assert_lt(_view.project_source_position(Vector2(468, 1168)).distance_to(Vector2(468, 1168)), 0.25)


func test_invalid_source_header_and_nonfinite_camera_delta_cannot_keep_stale_inspection() -> void:
	if not _present():
		return
	_view.set_inspecting(true)
	_view.adjust_inspection(NAN, INF)
	var before := _view.inspection_snapshot()
	assert_eq(float(before["camera_yaw"]), 0.0)
	assert_eq(float(before["camera_zoom"]), 1.0)
	var invalid := _frame()
	invalid["source_door_hotspot"] = Vector2(480, 1116)
	_view.present(invalid)
	_assert_cleared()
	_view.present({"schema_version": true, "enabled": true})
	_assert_cleared()


func test_disabled_and_hidden_retirement_disable_private_viewport_without_aliases() -> void:
	if not _present():
		return
	var facts := _view.inspection_snapshot()
	var anchors: Dictionary = facts["projected_anchors"]
	anchors["SourceDoorHotspot"] = Vector2.ZERO
	assert_ne(_view.inspection_snapshot()["projected_anchors"]["SourceDoorHotspot"], Vector2.ZERO)
	assert_gt(int(facts["viewport_instance_id"]), 0)
	assert_true(bool(facts["viewport_inside_tree"]))
	_view.present({"schema_version": 1, "enabled": false})
	_assert_cleared()
	_view.present(_frame())
	_view.hide()
	assert_eq(_view.inspection_snapshot()["viewport_update_mode"], SubViewport.UPDATE_DISABLED)
	_view.clear_projection()
	_assert_cleared()
