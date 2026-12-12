extends GutTest
## Real imported scene/keeper and generated sprite geometry. No fabricated model
## replaces missing assets; native render readability is a separate Root gate.

const View := preload("res://labs/skeleton_lab/presentation/eastern_fields_model_view.gd")
const Layout := preload("res://labs/skeleton_lab/presentation/eastern_fields_layout.gd")
const Keeper := preload("res://labs/skeleton_lab/presentation/keeper_hut_model_view.gd")
const WALK: Texture2D = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")
const RUN: Texture2D = preload("res://labs/skeleton_lab/assets/local_actor_motion/chen_yu_run6.png")
var _view: EasternFieldsModelView


class MissingKeeperRoof extends View:
	var created_ids: Array[int] = []

	func _load_visual(path: String) -> Node3D:
		var instance := super._load_visual(path)
		if instance != null:
			created_ids.append(instance.get_instance_id())
			if path == Keeper.MODEL_PATH:
				var roof := View._unique_node(instance, "Roof")
				if roof != null: roof.name = "DeliberatelyMissingRoof"
		return instance


func before_each() -> void:
	var viewport := SubViewport.new(); viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	_view = View.new(); _view.size = Vector2(640, 360); viewport.add_child(_view)


func _frame() -> Dictionary:
	return {"schema_version": 1, "enabled": true, "source_tile_id": View.SOURCE_TILE,
		"local_area_id": "exterior", "layout": Layout.definition(),
		"source_to_view": Transform2D(Vector2(0.8, 0), Vector2(0, 0.8), Vector2(-100, -600)),
		"view_rect": Rect2(0, 0, 640, 360), "render_target_size": Vector2i(896, 616),
		"overview": false, "suspended": false, "actors": [{"id": "player",
			"source_body_origin": Vector2(468, 1168), "source_feet": Vector2(480, 1201),
			"texture": WALK, "region": Rect2(48, 144, 48, 48), "native_size": Vector2(48, 48),
			"feet_pivot": Vector2(24, 45), "tint": Color.WHITE, "facing_row": 3, "frame": 1,
			"frame_kind": "walk_1", "art_mode": "walk", "locomotion": "walk", "player": true, "visible": true}]}


func _present(frame: Dictionary = {}) -> bool:
	_view.present(_frame() if frame.is_empty() else frame)
	var facts := _view.presentation_snapshot()
	assert_true(bool(facts["model_loaded"]), String(facts["diagnostic"]))
	assert_true(bool(facts["enabled"]), "actual complete field and actual keeper must be admitted")
	return bool(facts["enabled"]) and bool(facts["model_loaded"])


func test_actual_field_and_separate_keeper_import_register_all_asymmetric_source_anchors() -> void:
	if not _present(): return
	var facts := _view.presentation_snapshot()
	var source := Layout.definition()
	var transform: Transform2D = _frame()["source_to_view"]
	assert_gt(int(facts["field_mesh_count"]), 0)
	assert_eq((facts["projected_anchors"] as Dictionary).size(), (source["source_anchors"] as Dictionary).size())
	for name: String in source["source_anchors"]:
		var raw: Array = source["source_anchors"][name]
		assert_lt((facts["projected_anchors"][name] as Vector2).distance_to(transform * Vector2(raw[0], raw[1])), 0.15,
			"actual imported global source anchor " + name)
	var keeper := _view.keeper_snapshot()
	assert_eq(keeper["renderer_kind"], "eastern_fields_shared_3d")
	assert_eq(int(keeper["mesh_count"]), 5)
	assert_eq(int(keeper["source_anchor_count"]), 12)
	for name: String in Keeper.SOURCE_ANCHORS:
		assert_lt((keeper["projected_anchors"][name] as Vector2).distance_to(Keeper.SOURCE_ANCHORS[name]), 0.15)
	assert_eq(keeper["viewport_instance_id"], facts["viewport_instance_id"], "one ordinary depth buffer owns both imports")


func test_rejected_actual_imports_are_freed_in_the_admission_frame() -> void:
	var parent := _view.get_parent()
	_view.free()
	var rejected := MissingKeeperRoof.new()
	parent.add_child(rejected)
	_view = rejected
	_view.present(_frame())
	var facts := _view.presentation_snapshot()
	assert_false(bool(facts["enabled"]))
	assert_false(bool(facts["model_loaded"]))
	assert_string_contains(String(facts["diagnostic"]), "keeper semantic group missing/ambiguous: Roof")
	assert_eq(rejected.created_ids.size(), 2, "both actual imported roots were created before rejection")
	for id: int in rejected.created_ids:
		assert_false(is_instance_id_valid(id), "rejected script-free import cannot remain a detached orphan")


func test_actual_camera_registration_preserves_cardinal_axes_across_normal_overview_and_resize() -> void:
	var frame := _frame()
	for scale_factor: float in [0.8, 0.75, 0.15]:
		for resolution: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
			frame["source_to_view"] = Transform2D(Vector2(scale_factor, 0), Vector2(0, scale_factor), Vector2(31, 57))
			frame["view_rect"] = Rect2(Vector2.ZERO, Vector2(resolution))
			frame["render_target_size"] = resolution + Vector2i(256, 256)
			frame["overview"] = scale_factor < 0.2
			if not _present(frame): return
			var transform: Transform2D = frame["source_to_view"]
			for source: Vector2 in [Vector2.ZERO, Vector2(3072, 2048), Vector2(480, 1140), Vector2(468, 1168)]:
				assert_lt(_view.project_source_position(source).distance_to(transform * source), 0.15)
			var center := _view.project_source_position(Vector2(480, 1060))
			assert_lt((_view.project_source_position(Vector2(496, 1060)) - center).distance_to(Vector2(16 * scale_factor, 0)), 0.15)
			assert_lt((_view.project_source_position(Vector2(480, 1044)) - center).distance_to(Vector2(0, -16 * scale_factor)), 0.15)


func test_actual_billboard_triangle_mesh_keeps_source_feet_native_atlas_bounds_and_selected_frame() -> void:
	var frame := _frame()
	if not _present(frame): return
	var body := (_view.get("_actor_nodes") as Dictionary)["player"] as Node3D
	var sprite := body.get_node("Body") as Sprite3D
	var triangle_mesh := sprite.generate_triangle_mesh()
	assert_not_null(triangle_mesh)
	if triangle_mesh == null: return
	var faces := triangle_mesh.get_faces()
	assert_eq(faces.size(), 6)
	var lower := INF; var upper := -INF
	for vertex: Vector3 in faces:
		lower = minf(lower, vertex.y); upper = maxf(upper, vertex.y)
	assert_almost_eq(lower + 3.0 * sprite.pixel_size, 0.0, 0.0001, "actual quad's atlas foot stays on its node origin")
	assert_almost_eq(upper - lower, 48.0 / 16.0, 0.0001)
	assert_eq(body.position, Vector3(30, 0, 75.0625), "body origin468/1168 is distinct from accepted feet480/1201")
	assert_eq(sprite.region_rect, Rect2(48, 144, 48, 48))
	assert_eq(sprite.offset, Vector2(-24, -3))
	assert_almost_eq(sprite.scale.y, sin(deg_to_rad(35.0)), 0.00001)
	# Project the actual generated vertices in BILLBOARD_ENABLED's camera plane,
	# through the actual camera and display registration, not just D*G algebra.
	for scale_factor: float in [0.8, 0.15]:
		frame["source_to_view"] = Transform2D(Vector2(scale_factor, 0), Vector2(0, scale_factor), Vector2(-100, -600))
		frame["overview"] = scale_factor < 0.2
		if not _present(frame): return
		var camera := _view.get("_camera") as Camera3D
		var registration: Transform2D = _view.get("_registration")
		var bounds := Rect2(); var first := true
		for vertex: Vector3 in faces:
			var world := body.global_position + camera.global_basis.x * vertex.x * sprite.scale.x \
				+ camera.global_basis.y * vertex.y * sprite.scale.y
			var point := registration * camera.unproject_position(world)
			if first: bounds = Rect2(point, Vector2.ZERO); first = false
			else: bounds = bounds.expand(point)
		var transform: Transform2D = frame["source_to_view"]
		var expected := Rect2(transform * Vector2(456, 1156), Vector2(48, 48) * scale_factor)
		assert_lt(bounds.position.distance_to(expected.position), 0.15)
		assert_lt(bounds.size.distance_to(expected.size), 0.15)


func test_six_run_frames_are_selected_by_owner_without_mutating_shared_texture_or_pose() -> void:
	var frame := _frame()
	var actor: Dictionary = frame["actors"][0]
	var original_data := RUN.get_image().get_data()
	for row in 4:
		for column in 6:
			actor["texture"] = RUN; actor["region"] = Rect2(column * 48, row * 48, 48, 48)
			actor["frame"] = column; actor["facing_row"] = row; actor["art_mode"] = "run"
			actor["locomotion"] = "run"; actor["frame_kind"] = "run_%d" % column
			if not _present(frame): return
			var actual: Dictionary = _view.presentation_snapshot()["actors"][0]
			assert_eq(actual["region"], actor["region"])
			assert_eq(actual["facing_row"], row)
			assert_eq(actual["frame"], column)
			assert_eq(actual["source_feet"], Vector2(480, 1201))
	assert_eq(RUN.get_image().get_data(), original_data, "renderer never edits owner texture pixels")
	var detached := _view.presentation_snapshot()
	detached["actors"][0]["source_feet"] = Vector2.ZERO
	assert_eq(_view.presentation_snapshot()["actors"][0]["source_feet"], Vector2(480, 1201))


func test_generated_contact_shadow_follows_accepted_ground_feet_and_actor_visibility_lifecycle() -> void:
	var frame := _frame()
	var npc: Dictionary = frame["actors"][0].duplicate(true)
	npc["id"] = "field_npc"; npc["player"] = false
	npc["source_feet"] = Vector2(1536, 1024); npc["source_body_origin"] = Vector2(1520, 983)
	frame["actors"].append(npc)
	if not _present(frame): return
	var bodies := _view.get("_actor_nodes") as Dictionary
	var hero := bodies["player"] as Node3D
	var other := bodies["field_npc"] as Node3D
	var shadow := hero.get_node("ContactShadow") as MeshInstance3D
	var other_shadow := other.get_node("ContactShadow") as MeshInstance3D
	assert_true(shadow.mesh is PlaneMesh, "contact is actual generated horizontal geometry, not another atlas")
	assert_true(shadow.material_override is ShaderMaterial)
	assert_eq(shadow.mesh, other_shadow.mesh, "one view reuses its procedural plane")
	assert_eq(shadow.material_override, other_shadow.material_override, "one view reuses its local falloff material")
	assert_eq(shadow.cast_shadow, GeometryInstance3D.SHADOW_CASTING_SETTING_OFF)
	var camera := _view.get("_camera") as Camera3D
	var registration: Transform2D = _view.get("_registration")
	for actor: Dictionary in frame["actors"]:
		var body := bodies[actor["id"]] as Node3D
		var contact := body.get_node("ContactShadow") as MeshInstance3D
		var faces := contact.mesh.get_faces()
		assert_eq(faces.size(), 6, "one actual two-triangle plane")
		var center := Vector3.ZERO
		var bounds := Rect2(); var first := true
		for vertex: Vector3 in faces:
			assert_almost_eq(vertex.y, 0.0, 0.0001, "generated shadow plane lies on local XZ")
			center += vertex
			var projected := registration * camera.unproject_position(contact.global_transform * vertex)
			if first: bounds = Rect2(projected, Vector2.ZERO); first = false
			else: bounds = bounds.expand(projected)
		center = contact.global_transform * (center / float(faces.size()))
		var feet: Vector2 = actor["source_feet"]
		assert_almost_eq(body.global_position.y, 0.0, 0.0001, "accepted body still stands on source H0")
		assert_almost_eq(center.x, feet.x / 16.0, 0.0001)
		assert_almost_eq(center.z, feet.y / 16.0, 0.0001)
		assert_gt(center.y, 0.0, "small local bias avoids ground coplanarity")
		assert_lt(center.y, 0.025, "shadow does not create a raised actor standing plane")
		var source_projection := _view.project_source_position(feet)
		var bias := registration * camera.unproject_position(center) - source_projection
		assert_lt(absf(bias.x), 0.05)
		assert_lt(bias.y, 0.0)
		assert_lt(absf(bias.y), 0.5, "actual height-biased shadow center remains subpixel near accepted feet")
		assert_true(bounds.has_point(source_projection))
		assert_lt(bounds.size.distance_to(Vector2(16, 6.4)), 0.1, "actual projected plane spans20x8 source pixels at0.8 scale")
		assert_true(contact.is_visible_in_tree())
	var shadow_id := shadow.get_instance_id()
	frame["actors"][0]["source_feet"] = Vector2(640, 512)
	frame["actors"][0]["source_body_origin"] = Vector2(628, 479)
	frame["actors"][0]["facing_row"] = 1; frame["actors"][0]["frame"] = 2
	frame["actors"][0]["region"] = Rect2(96, 48, 48, 48)
	if not _present(frame): return
	assert_eq(shadow.get_instance_id(), shadow_id)
	assert_almost_eq(shadow.global_position.x, 40.0, 0.0001)
	assert_almost_eq(shadow.global_position.z, 32.0, 0.0001)
	assert_eq((hero.get_node("Body") as Sprite3D).region_rect, Rect2(96, 48, 48, 48))
	frame["actors"][0]["visible"] = false
	if not _present(frame): return
	assert_false(shadow.is_visible_in_tree())
	assert_true(other_shadow.is_visible_in_tree())
	frame["actors"][0]["visible"] = true
	if not _present(frame): return
	assert_true(shadow.is_visible_in_tree())
	_view.clear_projection()
	assert_false(shadow.is_visible_in_tree())
	assert_false(other_shadow.is_visible_in_tree())
	if not _present(frame): return
	assert_eq((hero.get_node("ContactShadow") as MeshInstance3D).get_instance_id(), shadow_id)
	var retired_shadow_id := other_shadow.get_instance_id()
	frame["actors"] = [frame["actors"][0]]
	if not _present(frame): return
	assert_false(other_shadow.is_inside_tree(), "retired actor's shadow leaves the actual stage immediately")
	await get_tree().process_frame
	assert_false(is_instance_id_valid(retired_shadow_id))


func test_canopy_fade_changes_only_named_canopy_not_trunk_or_imported_transforms() -> void:
	var frame := _frame()
	var selected: Dictionary = {}
	for row: Dictionary in frame["layout"]["occluders"]:
		if row["kind"] == "canopy": selected = row; break
	assert_false(selected.is_empty())
	if selected.is_empty(): return
	if not _present(frame): return
	var model := _view.get("_model") as Node3D
	var trunk := model.find_child("Trunk_000", true, false) as Node3D
	assert_not_null(trunk)
	if trunk == null: return
	var original_transform := trunk.global_transform
	var trunk_mesh := trunk as MeshInstance3D
	if trunk_mesh == null: trunk_mesh = trunk.find_child("*", true, false) as MeshInstance3D
	assert_not_null(trunk_mesh)
	if trunk_mesh == null: return
	var original_material := trunk_mesh.get_surface_override_material(0)
	var source_rect: Array = selected["source_rect"]
	var feet := Vector2(float(source_rect[0]) + float(source_rect[2]) * 0.5, float(selected["source_depth_y"]) - 8)
	frame["actors"][0]["source_feet"] = feet
	frame["actors"][0]["source_body_origin"] = feet - Vector2(12, 33)
	if not _present(frame): return
	assert_true((_view.presentation_snapshot()["faded_owners"] as Array).has(selected["id"]))
	var owner := (_view.get("_occluder_nodes") as Dictionary)[selected["id"]] as Node3D
	var canopy_nodes: Array[Node] = [owner]; canopy_nodes.append_array(owner.find_children("*", "MeshInstance3D", true, false))
	for node: Node in canopy_nodes:
		if not node is MeshInstance3D: continue
		var mesh := node as MeshInstance3D
		assert_ne(mesh.cast_shadow, GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY)
		for surface in mesh.mesh.get_surface_count():
			var material := mesh.get_active_material(surface) as BaseMaterial3D
			assert_not_null(material)
			if material == null: continue
			assert_eq(material.transparency, BaseMaterial3D.TRANSPARENCY_ALPHA)
			assert_almost_eq(material.albedo_color.a, 0.32, 0.0001)
	assert_eq(trunk_mesh.get_surface_override_material(0), original_material, "canopy fade must not change trunk material ownership")
	frame["actors"][0]["source_feet"] = feet + Vector2(0, 256)
	if not _present(frame): return
	assert_false((_view.presentation_snapshot()["faded_owners"] as Array).has(selected["id"]))
	assert_eq(trunk.global_transform, original_transform)


func test_malformed_disabled_hidden_and_removed_views_retire_actual_actor_and_viewport_state() -> void:
	if not _present(): return
	var original := _frame()
	var malformed := original.duplicate(true); malformed["source_tile_id"] = "tile.qinghe.bamboo_road"
	_view.present(malformed)
	var facts := _view.presentation_snapshot()
	assert_false(bool(facts["enabled"]))
	assert_false(bool(facts["viewport_live"]))
	assert_eq(facts["actors"], [])
	if not _present(original): return
	_view.hide()
	assert_eq(_view.presentation_snapshot()["viewport_update_mode"], SubViewport.UPDATE_DISABLED)
	_view.show()
	assert_true(bool(_view.presentation_snapshot()["viewport_live"]))
	_view.present({"schema_version": 1, "enabled": false})
	assert_false(bool(_view.presentation_snapshot()["enabled"]))
	if not _present(original): return
	_view.get_parent().remove_child(_view)
	assert_false(bool(_view.presentation_snapshot()["enabled"]))
	assert_false(bool(_view.presentation_snapshot()["viewport_inside_tree"]))
	_view.free()


func test_eastern_lighting_stays_at_existing_defaults_with_bamboo_only_calibration_hook() -> void:
	if not _present(): return
	assert_eq(_view.presentation_snapshot()["source_tile_id"], View.SOURCE_TILE)
	var stage := _view.get("_stage") as Node3D
	var found_environment := false; var found_sun := false
	for node: Node in stage.get_children():
		if node is WorldEnvironment:
			found_environment = true
			assert_eq((node as WorldEnvironment).environment.ambient_light_energy, 0.5)
		elif node is DirectionalLight3D:
			found_sun = true
			assert_eq((node as DirectionalLight3D).light_energy, 1.0)
	assert_true(found_environment); assert_true(found_sun)
