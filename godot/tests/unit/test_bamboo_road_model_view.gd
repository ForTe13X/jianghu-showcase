extends GutTest
## Actual Bamboo and approved keeper imports. Native readability/input is a
## separate gate; these fixtures exercise source admission and real view nodes.

const View := preload("res://labs/skeleton_lab/presentation/bamboo_road_model_view.gd")
const Layout := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")
const EastLayout := preload("res://labs/skeleton_lab/presentation/eastern_fields_layout.gd")
const Keeper := preload("res://labs/skeleton_lab/presentation/keeper_hut_model_view.gd")
const WALK: Texture2D = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")
var _view: BambooRoadModelView


class MissingPavilion extends View:
	var created_ids: Array[int] = []

	func _load_visual(path: String) -> Node3D:
		var instance := super._load_visual(path)
		if instance != null:
			created_ids.append(instance.get_instance_id())
			if path == View.MODEL_PATH:
				var pavilion := View._unique_node(instance, "Pavilion")
				if pavilion != null: pavilion.name = "DeliberatelyMissingPavilion"
		return instance


func before_each() -> void:
	var viewport := SubViewport.new(); viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	_view = View.new(); _view.size = Vector2(640, 360); viewport.add_child(_view)


func _frame() -> Dictionary:
	return {"schema_version": 1, "enabled": true, "source_tile_id": View.SOURCE_TILE,
		"local_area_id": "exterior", "layout": Layout.definition(),
		"keeper_binding": {"schema_version": 1, "enabled": true, "source_tile_id": View.SOURCE_TILE,
			"local_area_id": "exterior", "prop_index": 0, "source_draw_rect": Keeper.SOURCE_DRAW_RECT,
			"source_collision_rect": Keeper.SOURCE_BASE_RECT, "source_depth_anchor": Keeper.SOURCE_DEPTH,
			"source_door_hotspot": Keeper.SOURCE_DOOR, "source_return_player_origin": Keeper.SOURCE_RETURN,
			"source_anchors": Keeper.SOURCE_ANCHORS.duplicate(true)},
		"source_to_view": Transform2D(Vector2(0.75, 0), Vector2(0, 0.75), Vector2(-100, -600)),
		"view_rect": Rect2(0, 0, 640, 360), "render_target_size": Vector2i(896, 616),
		"overview": false, "suspended": false, "actors": [{"id": "player",
			"source_body_origin": Vector2(468, 1168), "source_feet": Vector2(480, 1201),
			"texture": WALK, "region": Rect2(48, 144, 48, 48), "native_size": Vector2(48, 48),
			"feet_pivot": Vector2(24, 45), "tint": Color.WHITE, "facing_row": 3, "frame": 1,
			"frame_kind": "walk_1", "art_mode": "walk", "locomotion": "walk", "player": true, "visible": true}]}


func _present() -> bool:
	_view.present(_frame())
	var facts := _view.presentation_snapshot()
	assert_true(bool(facts["enabled"]), String(facts["diagnostic"]))
	assert_true(bool(facts["model_loaded"]), "both real Bamboo and approved keeper must load")
	return bool(facts["enabled"]) and bool(facts["model_loaded"])


func test_actual_bamboo_and_separate_keeper_match_all_source_anchors_in_one_depth_buffer() -> void:
	if not _present(): return
	var facts := _view.presentation_snapshot()
	assert_eq(facts["source_tile_id"], View.SOURCE_TILE)
	assert_eq(facts["renderer_kind"], "bamboo_road_shared_3d")
	assert_gt(int(facts["field_mesh_count"]), 0)
	var anchors: Dictionary = Layout.definition()["source_anchors"]
	assert_eq((facts["projected_anchors"] as Dictionary).size(), anchors.size())
	for name: String in anchors:
		var point: Array = anchors[name]
		assert_lt((facts["projected_anchors"][name] as Vector2).distance_to(
			_frame()["source_to_view"] * Vector2(point[0], point[1])), 0.15, name)
	var keeper := _view.keeper_snapshot()
	assert_eq(keeper["renderer_kind"], "bamboo_road_shared_3d")
	assert_eq(keeper["source_tile_id"], View.SOURCE_TILE, "approved mesh does not forge Eastern identity")
	assert_eq(keeper["viewport_instance_id"], facts["viewport_instance_id"])
	assert_eq(int(keeper["mesh_count"]), 5)
	assert_eq(int(keeper["source_anchor_count"]), 12)
	for name: String in Keeper.SOURCE_ANCHORS:
		assert_lt((keeper["projected_anchors"][name] as Vector2).distance_to(Keeper.SOURCE_ANCHORS[name]), 0.15, name)


func test_bamboo_requires_its_actual_keeper_binding_and_cannot_rebind_an_existing_view_to_eastern() -> void:
	if not _present(): return
	var viewport_id: int = _view.presentation_snapshot()["viewport_instance_id"]
	var original_source := _frame()
	var foreign := _frame()
	foreign["source_tile_id"] = "tile.qinghe.eastern_fields"; foreign["layout"] = EastLayout.definition()
	_view.present(foreign)
	assert_false(bool(_view.presentation_snapshot()["enabled"]))
	assert_eq(_view.source_tile_id(), View.SOURCE_TILE)
	assert_eq(_view.presentation_snapshot()["viewport_instance_id"], viewport_id)
	for key: String in ["source_tile_id", "source_door_hotspot", "source_anchors"]:
		var bad := _frame()
		bad["keeper_binding"].erase(key)
		_view.present(bad)
		assert_false(bool(_view.presentation_snapshot()["enabled"]), "missing " + key)
	assert_eq(_frame(), original_source, "frame rejection cannot mutate source definitions")
	assert_true(_present(), "the same adapter can resume only its own exact source")


func test_missing_real_bamboo_semantic_group_frees_both_import_roots_immediately() -> void:
	var parent := _view.get_parent(); _view.free()
	var rejected := MissingPavilion.new(); parent.add_child(rejected); _view = rejected
	_view.present(_frame())
	assert_false(bool(_view.presentation_snapshot()["enabled"]))
	assert_false(bool(_view.presentation_snapshot()["model_loaded"]))
	assert_string_contains(String(_view.presentation_snapshot()["diagnostic"]), "field semantic group missing/ambiguous: Pavilion")
	assert_eq(rejected.created_ids.size(), 2)
	for id: int in rejected.created_ids: assert_false(is_instance_id_valid(id))


func test_bamboo_accepted_sprite_and_contact_shadow_remain_on_h0_across_camera_sizes() -> void:
	for scale_factor: float in [0.75, 0.15]:
		var frame := _frame()
		frame["source_to_view"] = Transform2D(Vector2(scale_factor, 0), Vector2(0, scale_factor), Vector2(31, 57))
		frame["render_target_size"] = Vector2i(1536, 976)
		_view.present(frame)
		var facts := _view.presentation_snapshot()
		assert_true(bool(facts["enabled"]), String(facts["diagnostic"]))
		if not facts["enabled"]: return
		var actor: Dictionary = facts["actors"][0]
		assert_eq(actor["world_feet"], Vector3(30, 0, 75.0625))
		assert_eq(actor["region"], Rect2(48, 144, 48, 48))
		assert_eq(actor["facing_row"], 3); assert_eq(actor["frame"], 1)
		assert_lt((actor["projected_feet"] as Vector2).distance_to(frame["source_to_view"] * Vector2(480, 1201)), 0.15)
		var body := (_view.get("_actor_nodes") as Dictionary)["player"] as Node3D
		var shadow := body.get_node("ContactShadow") as MeshInstance3D
		assert_eq(shadow.position, Vector3(0, 0.018, 0))
		assert_true(shadow.mesh is PlaneMesh)
		assert_eq(facts["camera_yaw"], 0.0)


func test_bamboo_resolves_every_authored_occluder_and_disables_its_viewport_on_clear() -> void:
	if not _present(): return
	var facts := _view.presentation_snapshot()
	for occluder: Dictionary in Layout.definition()["occluders"]:
		assert_true((facts["resolved_occluder_paths"] as Dictionary).has(occluder["id"]))
	var viewport := _view.get("_viewport") as SubViewport
	_view.clear_projection()
	assert_eq(viewport.render_target_update_mode, SubViewport.UPDATE_DISABLED)
	assert_false(bool(_view.presentation_snapshot()["enabled"]))


func test_pavilion_cutaway_keeps_opaque_materials_shadow_and_restores_actual_mesh_modes() -> void:
	if not _present(): return
	var baseline := _view.presentation_snapshot()
	assert_eq(baseline["source_tile_id"], View.SOURCE_TILE)
	assert_almost_eq(float(baseline["lighting"]["ambient_energy"]), 0.20, 0.0001)
	assert_almost_eq(float(baseline["lighting"]["sun_energy"]), 0.40, 0.0001)
	var original: Dictionary = baseline["pavilion_cutaway"]
	assert_false(bool(original["covered"]))
	assert_gt(int(original["mesh_count"]), 0)
	assert_eq(original["shadows_only_mesh_count"], 0)
	assert_eq(original["restored_mesh_count"], original["mesh_count"])
	assert_eq(original["opaque_surface_count"], original["surface_count"])
	var meshes: Array = _view.call("_pavilion_meshes")
	var original_materials: Array = []
	for mesh: MeshInstance3D in meshes:
		for surface in mesh.mesh.get_surface_count(): original_materials.append(mesh.get_active_material(surface))
	var frame := _frame()
	frame["actors"][0]["source_feet"] = Vector2(1134, 534)
	frame["actors"][0]["source_body_origin"] = Vector2(1122, 501)
	_view.present(frame)
	var covered: Dictionary = _view.presentation_snapshot()["pavilion_cutaway"]
	assert_true(bool(covered["covered"]), "actual source coverage triggers the cutaway")
	assert_eq(covered["shadows_only_mesh_count"], original["mesh_count"])
	assert_eq(covered["visible_mesh_count"], original["mesh_count"], "live opaque owner retains its roof shadow")
	assert_eq(covered["opaque_surface_count"], original["surface_count"])
	assert_eq(covered["surface_override_count"], original["surface_override_count"])
	var index := 0
	for mesh: MeshInstance3D in meshes:
		for surface in mesh.mesh.get_surface_count():
			assert_eq(mesh.get_active_material(surface), original_materials[index], "no alpha clone/shared material edit")
			index += 1
	_view.present(_frame())
	assert_eq(_view.presentation_snapshot()["pavilion_cutaway"], original)
	_view.present(frame); _view.clear_projection(); _view.present(_frame())
	assert_eq(_view.presentation_snapshot()["pavilion_cutaway"], original, "clear/resume restores the exact local mesh modes")
	var detached := _view.presentation_snapshot()
	detached["pavilion_cutaway"]["mesh_count"] = -1
	assert_eq(_view.presentation_snapshot()["pavilion_cutaway"], original)


func test_bamboo_keeper_keeps_existing_alpha_policy() -> void:
	if not _present(): return
	var original := _view.keeper_snapshot()
	var frame := _frame()
	frame["actors"][0]["source_feet"] = Vector2(480, 1100)
	frame["actors"][0]["source_body_origin"] = Vector2(468, 1067)
	_view.present(frame)
	var keeper := _view.keeper_snapshot()
	assert_eq(keeper["source_tile_id"], View.SOURCE_TILE)
	assert_eq(keeper["occlusion_alpha"], 0.45)
	var root := (_view.get("_keeper_groups") as Dictionary)["Roof"] as Node3D
	var nodes: Array[Node] = [root]; nodes.append_array(root.find_children("*", "MeshInstance3D", true, false))
	for node: Node in nodes:
		if not node is MeshInstance3D: continue
		var mesh := node as MeshInstance3D
		assert_ne(mesh.cast_shadow, GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY)
		for surface in mesh.mesh.get_surface_count():
			var material := mesh.get_active_material(surface) as BaseMaterial3D
			assert_not_null(material)
			if material == null: continue
			assert_eq(material.transparency, BaseMaterial3D.TRANSPARENCY_ALPHA)
			assert_almost_eq(material.albedo_color.a, 0.45, 0.0001)
	_view.present(_frame())
	assert_eq(_view.keeper_snapshot()["occlusion_alpha"], original["occlusion_alpha"])
