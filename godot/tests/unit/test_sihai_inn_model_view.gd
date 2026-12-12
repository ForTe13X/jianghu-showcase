extends GutTest
## Real imported-model presentation checks. Synthetic DTOs do not prove Town
## traversal, physical controller feel, model clearance, or final art quality.

const View := preload("res://labs/skeleton_lab/presentation/sihai_inn_model_view.gd")
const PLAYER: Texture2D = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")

var _view: SihaiInnModelView


func before_each() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	_view = View.new()
	viewport.add_child(_view)


func after_each() -> void:
	# Removed actor nodes are queued for the engine's end-of-frame deletion.
	await get_tree().process_frame


func _actor(id: String, position: Vector2, row := 2) -> Dictionary:
	return {"id": id, "position": position, "texture": PLAYER, "frame": 1,
		"row": row, "name": "陈羽", "focused": false,
		"activity_fraction": 0.25, "player": id == "player"}


func _frame(floor_id := "floor_1") -> Dictionary:
	var position := QingheTownLayout.cell_center(Vector2i(13, 42))
	return {"schema_version": 1, "enabled": true,
		"site_id": QingheTownLayout.SIHAI_INN_ID, "floor_id": floor_id,
		"player_position": position, "actors": [_actor("player", position)]}


func _present(floor_id := "floor_1") -> bool:
	_view.present(_frame(floor_id))
	var snapshot := _view.inspection_snapshot()
	assert_true(bool(snapshot["model_loaded"]), String(snapshot["diagnostic"]))
	assert_true(bool(snapshot["enabled"]), "the real promoted GLB must display")
	return bool(snapshot["model_loaded"]) and bool(snapshot["enabled"])


func _assert_groups(expected: Array, label: String) -> void:
	var actual: Array = _view.inspection_snapshot()["visible_groups"]
	actual.sort()
	var ordered := expected.duplicate()
	ordered.sort()
	assert_eq(actual, ordered, label)


func _assert_cleared(label: String) -> void:
	var snapshot := _view.inspection_snapshot()
	assert_false(bool(snapshot["enabled"]), label)
	assert_false(bool(snapshot["inspecting"]), label)
	assert_eq(snapshot["actor_ids"], [], label + " actors")
	assert_eq(snapshot["actors"], [], label + " pose facts")
	assert_eq(snapshot["visible_groups"], [], label + " groups")
	assert_eq(float(snapshot["camera_yaw"]), 0.0, label + " yaw reset")
	assert_eq(float(snapshot["camera_zoom"]), 1.0, label + " zoom reset")
	var viewport := _view.get_node("SihaiModelViewport") as SubViewport
	assert_eq(viewport.render_target_update_mode, SubViewport.UPDATE_DISABLED,
		label + " must stop render work")


func test_asymmetric_source_anchors_keep_axes_and_upper_floor_height() -> void:
	assert_eq(_view.source_to_model_world(QingheTownLayout.cell_center(Vector2i(17, 36)),
		"floor_1"), Vector3(7.5, 0.0, 0.5), "north source door is never moved or mirrored")
	assert_eq(_view.source_to_model_world(QingheTownLayout.cell_center(Vector2i(23, 48)),
		"floor_2"), Vector3(13.5, 3.4, 12.5), "same-cell upstairs portal stays on its source plane")
	assert_eq(_view.source_to_model_world(QingheTownLayout.cell_center(Vector2i(12, 38)),
		"floor_2"), Vector3(2.5, 3.4, 2.5), "open rest anchor stays distinct from north door")
	if not _present(): return
	var model := _view.get("_model") as Node3D
	for anchor: Dictionary in [
			{"name": "Door_North", "cell": Vector2i(17, 36), "floor": "floor_1"},
			{"name": "Stair_Floor2", "cell": Vector2i(23, 48), "floor": "floor_2"},
			{"name": "Rest_Floor2", "cell": Vector2i(12, 38), "floor": "floor_2"}]:
		var imported := model.find_child(anchor["name"], true, false) as Node3D
		assert_not_null(imported, "actual GLB anchor " + String(anchor["name"]))
		if imported != null:
			var expected := _view.source_to_model_world(QingheTownLayout.cell_center(anchor["cell"]), anchor["floor"])
			assert_lt(imported.global_position.distance_to(expected), 0.001,
				"imported model and actor projection share the actual source anchor")
	var point := QingheTownLayout.cell_center(Vector2i(13, 42))
	var center := _view.project_source_position(point, "floor_1")
	var east := _view.project_source_position(point + Vector2(16, 0), "floor_1")
	var north := _view.project_source_position(point - Vector2(0, 16), "floor_1")
	assert_gt(east.x, center.x, "ordinary source east is screen right")
	assert_almost_eq(east.y, center.y, 0.001, "east does not rotate the board axes")
	assert_lt(north.y, center.y, "ordinary source north is screen up")
	assert_almost_eq(north.x, center.x, 0.001, "north has no horizontal yaw")


func test_each_active_floor_hides_upper_assemblies_roof_and_nearest_wall() -> void:
	if not _present(): return
	_assert_groups(["Floor1", "NorthWalls1", "EastWalls1", "WestWalls1"],
		"floor1 exposes its actual interior without overhead beams")
	_view.present(_frame("floor_2"))
	_assert_groups(["Floor2", "NorthWalls2", "EastWalls2", "WestWalls2"],
		"floor2 cannot leak lower-floor furnishings into the active plane")
	var actors: Array = _view.inspection_snapshot()["actors"]
	assert_eq(actors.size(), 1)
	assert_eq((actors[0] as Dictionary)["world_feet"], Vector3(3.5, 3.4, 6.5))
	_view.present(_frame("exterior"))
	_assert_groups(["Roof", "Floor1", "Floor2", "NorthWalls1", "SouthWalls1",
		"EastWalls1", "WestWalls1", "NorthWalls2", "SouthWalls2", "EastWalls2",
		"WestWalls2", "Ceiling1", "Ceiling2", "ExteriorDetails"], "exterior is a whole building; debug anchors stay hidden")


func test_actual_exterior_detail_meshes_never_float_in_either_interior_cutaway() -> void:
	var exterior := _frame("exterior")
	var source_bytes := var_to_bytes(exterior)
	_view.present(exterior)
	var snapshot := _view.inspection_snapshot()
	assert_true(bool(snapshot["model_loaded"]), String(snapshot["diagnostic"]))
	if not bool(snapshot["model_loaded"]): return
	var model := _view.get("_model") as Node3D
	if String(model.name) != "JH_Sihai_ModelRoot":
		model = model.find_child("JH_Sihai_ModelRoot", true, false) as Node3D
	assert_not_null(model, "resolve the actual authored root inside any Godot import wrapper")
	if model == null: return
	assert_eq(String(model.name), "JH_Sihai_ModelRoot", "group ownership belongs to the exact authored root")
	var details := model.get_node_or_null("ExteriorDetails") as Node3D
	assert_not_null(details, "the real GLB must carry the fifteenth group directly under its model root")
	if details == null: return
	var upper_walls := model.get_node_or_null("NorthWalls2") as Node3D
	assert_not_null(upper_walls)
	var upper_rails := model.find_child("Sihai_Exterior_UpperFacadeSillsAndRails", true, false) as MeshInstance3D
	assert_not_null(upper_rails, "the real upstairs facade rails must be a separately owned mesh")
	if upper_rails != null and upper_walls != null:
		assert_true(upper_walls.is_ancestor_of(upper_rails), "upstairs rails must follow floor2 facade visibility")
	var meshes := details.find_children("*", "MeshInstance3D", true, false)
	assert_gt(meshes.size(), 0, "the imported group must contain actual facade/sign/bracket geometry")
	var transforms: Array[Transform3D] = []
	for mesh in meshes:
		transforms.append((mesh as MeshInstance3D).global_transform)
		assert_true((mesh as MeshInstance3D).is_visible_in_tree(), "exterior inspection keeps its real facade details")
	for floor_id: String in ["floor_1", "floor_2"]:
		_view.present(_frame(floor_id))
		assert_false(details.visible, floor_id + " must hide exterior-only attachments with the canopy")
		if floor_id == "floor_1" and upper_rails != null:
			assert_false(upper_rails.is_visible_in_tree(), "upper facade rails cannot float above the first floor")
		_view.set_inspecting(true)
		for _quarter in 4:
			_view.adjust_inspection(PI / 2.0, 0.0)
			assert_false(details.visible, "interior orbit cannot revive exterior details")
			assert_false((_view.inspection_snapshot()["visible_groups"] as Array).has("ExteriorDetails"))
			for index in meshes.size():
				assert_false((meshes[index] as MeshInstance3D).is_visible_in_tree(), "the actual attachment mesh must disappear")
				assert_eq((meshes[index] as MeshInstance3D).global_transform, transforms[index], "cutaway cannot move asset geometry")
		_view.set_inspecting(false)
	_view.present(exterior)
	_view.set_inspecting(true)
	_view.adjust_inspection(PI / 2.0, 0.0)
	assert_true(details.visible, "returning to exterior restores the same authored attachments")
	for index in meshes.size():
		assert_true((meshes[index] as MeshInstance3D).is_visible_in_tree())
		assert_eq((meshes[index] as MeshInstance3D).global_transform, transforms[index])
	assert_eq(var_to_bytes(exterior), source_bytes, "the group policy cannot change the supplied source DTO")
	_view.clear_projection()
	for mesh in meshes:
		assert_false((mesh as MeshInstance3D).is_visible_in_tree(), "retired exterior detail meshes must not remain rendered")


func test_actor_mesh_places_atlas_feet_on_floor_and_body_above_it() -> void:
	if not _present(): return
	await get_tree().process_frame
	var actors: Dictionary = _view.get("_actor_nodes")
	var sprite := (actors["player"] as Node3D).get_node("Body") as Sprite3D
	var mesh := sprite.generate_triangle_mesh()
	assert_not_null(mesh)
	if mesh == null: return
	var faces := mesh.get_faces()
	assert_eq(faces.size(), 6, "the actual engine-generated billboard has two triangles")
	var lower := INF
	var upper := -INF
	for vertex: Vector3 in faces:
		lower = minf(lower, vertex.y)
		upper = maxf(upper, vertex.y)
	assert_almost_eq(upper, 1.7, 0.001, "the head/top region rises above the source floor")
	assert_almost_eq(lower + 3.0 * sprite.pixel_size, 0.0, 0.001,
		"three transparent atlas rows below the feet do not bury the actor")


func test_inspection_rotates_only_camera_and_render_facing_then_restores_cardinal() -> void:
	if not _present(): return
	var original_frame := _frame()
	var source_bytes := var_to_bytes(original_frame)
	_view.present(original_frame)
	_view.set_inspecting(true)
	_view.adjust_inspection(PI / 2.0, 0.3)
	_assert_groups(["Floor1", "NorthWalls1", "SouthWalls1", "WestWalls1"],
		"east-facing inspection cuts its nearest east wall")
	var orbit := _view.inspection_snapshot()
	assert_true(bool(orbit["inspecting"]))
	assert_almost_eq(float(orbit["camera_yaw"]), PI / 2.0, 0.0001)
	assert_gt(float(orbit["camera_zoom"]), 1.0)
	var actor := (orbit["actors"] as Array)[0] as Dictionary
	assert_eq(actor["source_row"], 2, "source facing is not a camera-relative input mutation")
	assert_eq(actor["render_row"], 0, "billboard faces the inspected camera")
	assert_eq(actor["source_position"], original_frame["player_position"])
	assert_eq(var_to_bytes(original_frame), source_bytes, "view cannot write its input DTO")
	_view.set_inspecting(false)
	var restored := _view.inspection_snapshot()
	assert_false(bool(restored["inspecting"]))
	assert_eq(float(restored["camera_yaw"]), 0.0)
	assert_eq(float(restored["camera_zoom"]), 1.0)
	assert_eq(((restored["actors"] as Array)[0] as Dictionary)["render_row"], 2)
	_assert_groups(["Floor1", "NorthWalls1", "EastWalls1", "WestWalls1"],
		"return restores ordinary south cutaway")


func test_inspection_zoom_and_invalid_deltas_remain_finite_without_source_edits() -> void:
	if not _present("floor_2"): return
	_view.set_inspecting(true)
	_view.adjust_inspection(0.2, 100.0)
	var near := _view.inspection_snapshot()
	assert_gt(float(near["camera_zoom"]), 1.0)
	assert_lt(float(near["camera_zoom"]), 2.0, "zoom remains within the configured range")
	_view.adjust_inspection(NAN, 0.2)
	_view.adjust_inspection(0.2, INF)
	assert_eq(_view.inspection_snapshot()["camera_yaw"], near["camera_yaw"])
	assert_eq(_view.inspection_snapshot()["camera_zoom"], near["camera_zoom"])
	_view.adjust_inspection(0.0, -100.0)
	assert_gt(float(_view.inspection_snapshot()["camera_zoom"]), 0.0)


func test_malformed_headers_positions_and_actor_regions_clear_previous_image() -> void:
	var bad: Array[Dictionary] = []
	var frame := _frame()
	frame["schema_version"] = 1.0
	bad.append(frame)
	frame = _frame()
	frame["enabled"] = 1
	bad.append(frame)
	frame = _frame()
	frame["player_position"] = Vector2(NAN, 0)
	bad.append(frame)
	frame = _frame()
	(frame["actors"] as Array).append((frame["actors"][0] as Dictionary).duplicate(true))
	bad.append(frame)
	frame = _frame()
	frame["actors"][0]["row"] = 4
	bad.append(frame)
	frame = _frame()
	frame["actors"][0]["frame"] = int(PLAYER.get_width() / 48)
	bad.append(frame)
	frame = _frame()
	frame["actors"][0]["position"] = Vector2(0, INF)
	bad.append(frame)
	for index in bad.size():
		if not _present(): return
		_view.set_inspecting(true)
		_view.adjust_inspection(0.4, 0.2)
		_view.present(bad[index])
		_assert_cleared("malformed projection %d" % index)
		assert_false(String(_view.inspection_snapshot()["diagnostic"]).is_empty())


func test_disabled_projection_clears_actors_and_hidden_view_stops_rendering() -> void:
	if not _present(): return
	_view.hide()
	assert_false(bool(_view.inspection_snapshot()["enabled"]))
	assert_eq((_view.get_node("SihaiModelViewport") as SubViewport).render_target_update_mode,
		SubViewport.UPDATE_DISABLED)
	_view.show()
	assert_true(bool(_view.inspection_snapshot()["enabled"]))
	_view.set_inspecting(true)
	_view.present({"schema_version": 1, "enabled": false})
	_assert_cleared("disabled projection")
	_view.set_inspecting(true)
	assert_false(bool(_view.inspection_snapshot()["inspecting"]), "a stale toggle cannot revive a cleared source")


func test_projection_snapshots_do_not_alias_input_or_retained_actor_facts() -> void:
	if not _present(): return
	var supplied := _frame()
	var expected_position: Vector2 = supplied["player_position"]
	_view.present(supplied)
	supplied["actors"][0]["position"] = Vector2(900, 900)
	var first := _view.inspection_snapshot()
	assert_eq(((first["actors"] as Array)[0] as Dictionary)["source_position"], expected_position)
	first["actors"][0]["source_position"] = Vector2(-100, -100)
	(first["visible_groups"] as Array).clear()
	var second := _view.inspection_snapshot()
	assert_eq(((second["actors"] as Array)[0] as Dictionary)["source_position"], expected_position)
	assert_false((second["visible_groups"] as Array).is_empty())
