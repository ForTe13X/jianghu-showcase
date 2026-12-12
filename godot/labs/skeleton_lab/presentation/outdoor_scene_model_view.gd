class_name OutdoorSceneModelView
extends Control
## One scene-owned visual depth buffer. The host supplies accepted actors and
## source camera facts; this renderer owns no movement, collision or world writer.

const Keeper := preload("res://labs/skeleton_lab/presentation/keeper_hut_model_view.gd")
const SOURCE_SIZE := Vector2(3072, 2048)
const SOURCE_PX_PER_UNIT := 16.0
const CAMERA_PITCH := deg_to_rad(35.0)
const KEEPER_OFFSET := Vector3(30, 0, 66.25)
const ACTOR_SHADOW_SIZE := Vector2(20, 8) / SOURCE_PX_PER_UNIT
const ACTOR_SHADOW_HEIGHT := 0.018
const ACTOR_SHADOW_SHADER := """shader_type spatial;
render_mode unshaded, blend_mix, depth_draw_never, cull_disabled;
uniform vec4 shadow_color : source_color;
void fragment() {
	vec2 radius = UV * 2.0 - 1.0;
	float falloff = max(0.0, 1.0 - dot(radius, radius));
	ALBEDO = shadow_color.rgb;
	ALPHA = shadow_color.a * falloff * falloff;
}
"""
## One concrete adapter supplies this immutable import/source profile. It is not
## selected by a frame, and an instance cannot change its admitted source tile.
var _profile: Dictionary = {}

var _viewport: SubViewport
var _stage: Node3D
var _camera: Camera3D
var _picture: Node2D
var _display: TextureRect
var _model: Node3D
var _keeper: Node3D
var _field_nodes: Dictionary = {}
var _keeper_groups: Dictionary = {}
var _keeper_anchors: Dictionary = {}
var _field_anchors: Dictionary = {}
var _meshes: Array[MeshInstance3D] = []
var _keeper_meshes: Array[MeshInstance3D] = []
var _actor_nodes: Dictionary = {}
var _actor_facts: Array[Dictionary] = []
var _actor_shadow_mesh: PlaneMesh
var _actor_shadow_material: ShaderMaterial
var _fade_materials: Dictionary = {}
var _faded_owners: Array[String] = []
var _frame: Dictionary = {}
var _ground_pixels := Transform2D.IDENTITY
var _registration := Transform2D.IDENTITY
var _source_to_view := Transform2D.IDENTITY
var _enabled := false
var _load_attempted := false
var _diagnostic := ""
var _generation := 0
var _keeper_alpha := 1.0
var _keeper_triangle_count := 0
var _occluder_nodes: Dictionary = {}
var _source_bounds_cache: Dictionary = {}
var _resolved_occluder_paths: Dictionary = {}


func _profile_definition() -> Dictionary:
	return {}


func _valid_source_frame(_candidate: Dictionary) -> bool:
	return false


func _configure_scene_lighting(_environment: Environment, _sun: DirectionalLight3D) -> void:
	pass


func source_tile_id() -> String:
	return String(_profile.get("source_tile_id", "")) if not _profile.is_empty() else String(_profile_definition().get("source_tile_id", ""))


func _ready() -> void:
	_profile = _profile_definition().duplicate(true)
	(_profile["groups"] as Array).make_read_only()
	(_profile["occluder_aliases"] as Dictionary).make_read_only()
	_profile.make_read_only()
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	focus_mode = Control.FOCUS_NONE
	_viewport = SubViewport.new()
	_viewport.name = String(_profile["node_prefix"]) + "Viewport"
	_viewport.own_world_3d = true
	_viewport.transparent_bg = true
	_viewport.gui_disable_input = true
	_viewport.handle_input_locally = false
	_viewport.physics_object_picking = false
	_viewport.msaa_3d = Viewport.MSAA_2X
	_viewport.size = Vector2i(896, 616)
	_viewport.render_target_update_mode = SubViewport.UPDATE_DISABLED
	add_child(_viewport)
	_stage = Node3D.new(); _stage.name = String(_profile["node_prefix"]) + "Stage"; _viewport.add_child(_stage)
	var environment := WorldEnvironment.new()
	environment.environment = Environment.new()
	environment.environment.background_mode = Environment.BG_COLOR
	environment.environment.background_color = Color(0, 0, 0, 0)
	environment.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.environment.ambient_light_color = Color("d5dedf")
	environment.environment.ambient_light_energy = 0.5
	environment.environment.ambient_light_sky_contribution = 0.0
	_stage.add_child(environment)
	var sun := DirectionalLight3D.new()
	sun.name = "FieldDaylight"; sun.light_color = Color("fff0dd"); sun.light_energy = 1.0
	sun.rotation_degrees = Vector3(-52, -25, 0)
	sun.shadow_enabled = true; sun.directional_shadow_max_distance = 400.0
	_configure_scene_lighting(environment.environment, sun)
	_stage.add_child(sun)
	_camera = Camera3D.new()
	_camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	_camera.keep_aspect = Camera3D.KEEP_HEIGHT
	_camera.near = 0.1; _camera.far = 1200.0; _camera.current = true
	_stage.add_child(_camera)
	_picture = Node2D.new(); _picture.name = "RegisteredFieldPicture"; add_child(_picture)
	_display = TextureRect.new(); _display.name = "SharedFieldImage"
	_display.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_display.focus_mode = Control.FOCUS_NONE
	_display.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_display.stretch_mode = TextureRect.STRETCH_SCALE
	_display.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	_display.texture = _viewport.get_texture(); _picture.add_child(_display)
	visibility_changed.connect(_refresh_liveness)
	hide()


func present(frame: Dictionary) -> void:
	if not is_inside_tree() or not is_node_ready(): clear_projection(); return
	if typeof(frame.get("schema_version")) != TYPE_INT or frame["schema_version"] != 1 or not frame.get("enabled") is bool:
		_reject("invalid outdoor scene projection header"); return
	if not frame["enabled"]: clear_projection(); return
	if not _valid_frame(frame): _reject("outdoor scene source/camera/actor frame differs"); return
	if not _ensure_models(frame["layout"]):
		clear_projection(); return
	_frame = frame.duplicate(true)
	_source_to_view = frame["source_to_view"]
	_enabled = true; _diagnostic = ""
	_model.show(); _keeper.show()
	_configure_camera()
	_sync_actors()
	_sync_occlusion()
	show(); _refresh_liveness()


func _valid_frame(frame: Dictionary) -> bool:
	if frame.get("source_tile_id") != source_tile_id() or frame.get("local_area_id") != "exterior" \
			or not frame.get("layout") is Dictionary or not frame.get("source_to_view") is Transform2D \
			or not frame.get("view_rect") is Rect2 or not frame.get("render_target_size") is Vector2i \
			or not frame.get("actors") is Array or not frame.get("suspended") is bool:
		return false
	var layout: Dictionary = frame["layout"]
	if not _valid_source_frame(frame): return false
	if layout.get("schema_version") != 1 or layout.get("source_tile_id") != source_tile_id() \
			or layout.get("world_size") != [3072, 2048] or layout.get("source_pixels_per_unit") != 16 \
			or layout.get("legal_actor_height") != 0 or not layout.get("source_anchors") is Dictionary \
			or not layout.get("occluders") is Array:
		return false
	var transform: Transform2D = frame["source_to_view"]
	var view_rect: Rect2 = frame["view_rect"]
	var render_size: Vector2i = frame["render_target_size"]
	if not transform.is_finite() or transform.x.x <= 0 or transform.y.y <= 0 \
			or absf(transform.x.y) > 0.0001 or absf(transform.y.x) > 0.0001 \
			or absf(transform.x.x - transform.y.y) > 0.0001 \
			or not view_rect.position.is_finite() or not view_rect.size.is_finite() or view_rect.size.x <= 0 or view_rect.size.y <= 0 \
			or render_size.x < 128 or render_size.y < 128 or render_size.x > 4096 or render_size.y > 4096:
		return false
	var ids: Dictionary = {}
	for actor_v: Variant in frame["actors"]:
		if not actor_v is Dictionary: return false
		var actor := actor_v as Dictionary
		if not actor.get("id") is String or String(actor["id"]).is_empty() or ids.has(actor["id"]) \
				or not actor.get("source_body_origin") is Vector2 or not actor.get("source_feet") is Vector2 \
				or not actor.get("texture") is Texture2D or not actor.get("region") is Rect2 \
				or not actor.get("native_size") is Vector2 or not actor.get("feet_pivot") is Vector2 \
				or not actor.get("tint") is Color or not actor.get("player") is bool \
				or typeof(actor.get("facing_row")) != TYPE_INT or typeof(actor.get("frame")) != TYPE_INT:
			return false
		var region: Rect2 = actor["region"]
		var texture := actor["texture"] as Texture2D
		if not (actor["source_feet"] as Vector2).is_finite() or not (actor["source_body_origin"] as Vector2).is_finite() \
				or not region.position.is_finite() or not region.size.is_finite() or region.size.x <= 0 or region.size.y <= 0 \
				or not Rect2(Vector2.ZERO, texture.get_size()).encloses(region) \
				or not (actor["native_size"] as Vector2).is_finite() or (actor["native_size"] as Vector2).x <= 0 or (actor["native_size"] as Vector2).y <= 0 \
				or not (actor["feet_pivot"] as Vector2).is_finite():
			return false
		ids[actor["id"]] = true
	return ids.has("player")


func _ensure_models(layout: Dictionary) -> bool:
	if is_instance_valid(_model) and is_instance_valid(_keeper):
		# _valid_frame already requires the exact detached authored definition.
		# Its visual heights include fractions, so canonical StateHash is inapplicable.
		return true
	if _load_attempted: return false
	_load_attempted = true
	_model = _load_visual(String(_profile["model_path"]))
	_keeper = _load_visual(Keeper.MODEL_PATH)
	if _model == null or _keeper == null: return _model_error("complete field or keeper model unavailable; current source drawing retained")
	_stage.add_child(_model); _stage.add_child(_keeper)
	_keeper.position = KEEPER_OFFSET
	for name: String in _profile["groups"]:
		var node := _unique_node(_model, name)
		if node == null: return _model_error("field semantic group missing/ambiguous: " + name)
		_field_nodes[name] = node
	for name: String in Keeper.VISUAL_GROUPS:
		var node := _unique_node(_keeper, name)
		if node == null: return _model_error("keeper semantic group missing/ambiguous: " + name)
		_keeper_groups[name] = node
	for name: String in Keeper.SOURCE_ANCHORS:
		var node := _unique_node(_keeper, name)
		if node == null: return _model_error("keeper source anchor missing/ambiguous: " + name)
		_keeper_anchors[name] = node
	for mesh_v: Node in _model.find_children("*", "MeshInstance3D", true, false): _meshes.append(mesh_v as MeshInstance3D)
	for mesh_v: Node in _keeper.find_children("*", "MeshInstance3D", true, false): _keeper_meshes.append(mesh_v as MeshInstance3D)
	if _model is MeshInstance3D: _meshes.append(_model as MeshInstance3D)
	if _keeper_meshes.size() != 5 or _meshes.is_empty(): return _model_error("field/keeper actual mesh membership differs")
	_keeper_triangle_count = 0
	for mesh: MeshInstance3D in _keeper_meshes:
		for surface in mesh.mesh.get_surface_count():
			var arrays := mesh.mesh.surface_get_arrays(surface)
			var indices: PackedInt32Array = arrays[Mesh.ARRAY_INDEX]
			var vertices: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
			_keeper_triangle_count += (indices.size() if not indices.is_empty() else vertices.size()) / 3
	(_field_nodes["SourceAnchors"] as Node3D).hide()
	(_keeper_groups["SourceAnchors"] as Node3D).hide()
	return _validate_anchors(layout)


func _load_visual(path: String) -> Node3D:
	if not ResourceLoader.exists(path, "PackedScene"): return null
	var packed := load(path) as PackedScene
	if packed == null: return null
	var instance := packed.instantiate()
	if not instance is Node3D: instance.free(); return null
	var nodes: Array[Node] = [instance]; nodes.append_array(instance.find_children("*", "", true, false))
	for node: Node in nodes:
		if node.get_script() != null or node is CollisionObject3D or node is NavigationRegion3D \
				or node is Camera3D or node is Light3D or node is WorldEnvironment or node is AnimationPlayer:
			instance.free(); return null
		if node is MeshInstance3D and (node as MeshInstance3D).mesh == null:
			instance.free(); return null
	return instance as Node3D


func _validate_anchors(layout: Dictionary) -> bool:
	_field_anchors.clear()
	var anchors: Dictionary = layout["source_anchors"]
	if anchors.size() < 4: return _model_error("field source anchors absent")
	for name: String in anchors:
		var node := _unique_node(_model, name)
		var source := _point(anchors[name])
		if node == null or not source.is_finite() or node.global_position.distance_to(source_to_model_world(source)) > 0.001:
			return _model_error("field imported source anchor differs: " + name)
		_field_anchors[name] = node
	for name: String in Keeper.SOURCE_ANCHORS:
		if (_keeper_anchors[name] as Node3D).global_position.distance_to(source_to_model_world(Keeper.SOURCE_ANCHORS[name])) > 0.001:
			return _model_error("keeper global source anchor differs: " + name)
	_occluder_nodes.clear(); _resolved_occluder_paths.clear()
	for occluder_v: Variant in layout["occluders"]:
		if not occluder_v is Dictionary: return _model_error("invalid field occluder source")
		var occluder := occluder_v as Dictionary
		if not occluder.get("id") is String or not occluder.get("semantic_node_name") is String \
				or not (occluder.get("source_depth_y") is int or occluder.get("source_depth_y") is float) \
				or _resolve_occluder(String(occluder["semantic_node_name"])) == null:
			return _model_error("field occluder semantic owner differs")
		var actual := _resolve_occluder(String(occluder["semantic_node_name"]))
		_occluder_nodes[occluder["id"]] = actual
		_resolved_occluder_paths[occluder["id"]] = String(_model.get_path_to(actual))
	_source_bounds_cache.clear()
	return true


func _model_error(message: String) -> bool:
	_diagnostic = message
	for instance: Node3D in [_model, _keeper]:
		if is_instance_valid(instance):
			if instance.get_parent() != null: instance.get_parent().remove_child(instance)
			# Rejected imports are owned, script-free visuals. Release them now;
			# a detached deferred delete can outlive the failing admission frame.
			instance.free()
	_model = null; _keeper = null
	_field_nodes.clear(); _keeper_groups.clear(); _field_anchors.clear(); _keeper_anchors.clear()
	_meshes.clear(); _keeper_meshes.clear(); _fade_materials.clear(); _keeper_triangle_count = 0
	_occluder_nodes.clear(); _source_bounds_cache.clear(); _resolved_occluder_paths.clear()
	return false


func _resolve_occluder(source_role: String) -> Node3D:
	return _unique_node(_model, String((_profile["occluder_aliases"] as Dictionary).get(source_role, source_role)))


static func _unique_node(root_node: Node3D, suffix: String) -> Node3D:
	var found: Node3D
	var nodes: Array[Node] = [root_node]; nodes.append_array(root_node.find_children("*", "", true, false))
	for node: Node in nodes:
		if not node is Node3D: continue
		var path := String(root_node.get_path_to(node))
		var name := String(node.name)
		# Godot sanitizes glTF's ':' prefixes to '_', as in the original keeper loader.
		if name == suffix or name.ends_with("::" + suffix) or name.ends_with("_" + suffix) \
				or path == suffix or path.ends_with("/" + suffix):
			if found != null: return null
			found = node as Node3D
	return found


static func source_to_model_world(source: Vector2) -> Vector3:
	return Vector3(source.x / SOURCE_PX_PER_UNIT, 0.0, source.y / SOURCE_PX_PER_UNIT)


func _configure_camera() -> void:
	_viewport.size = _frame["render_target_size"]
	_display.size = Vector2(_viewport.size) # B=identity: picture units are raw viewport pixels.
	var view_rect: Rect2 = _frame["view_rect"]
	var inverse := _source_to_view.affine_inverse()
	var source_rect := Rect2(inverse * view_rect.position, Vector2.ZERO)
	for corner: Vector2 in [view_rect.end, Vector2(view_rect.end.x, view_rect.position.y), Vector2(view_rect.position.x, view_rect.end.y)]:
		source_rect = source_rect.expand(inverse * corner)
	var target := source_to_model_world(source_rect.get_center())
	_camera.position = target + Vector3(0, sin(CAMERA_PITCH), cos(CAMERA_PITCH)) * 512.0
	_camera.look_at(target, Vector3.UP)
	var aspect := float(_viewport.size.x) / float(_viewport.size.y)
	# Eight model units of overscan retain tall roofs/canopies before registration.
	_camera.size = maxf(source_rect.size.y / SOURCE_PX_PER_UNIT * sin(CAMERA_PITCH) + 16.0,
		source_rect.size.x / SOURCE_PX_PER_UNIT / aspect + 16.0)
	var origin := _camera.unproject_position(Vector3.ZERO)
	var east := (_camera.unproject_position(Vector3.RIGHT) - origin) / SOURCE_PX_PER_UNIT
	var south := (_camera.unproject_position(Vector3.BACK) - origin) / SOURCE_PX_PER_UNIT
	_ground_pixels = Transform2D(east, south, origin)
	_registration = _source_to_view * _ground_pixels.affine_inverse()
	_picture.transform = _registration


func _sync_actors() -> void:
	var retained: Dictionary = {}; _actor_facts.clear()
	for actor: Dictionary in _frame["actors"]:
		var id := String(actor["id"]); retained[id] = true
		if not _actor_nodes.has(id):
			var body := Node3D.new(); body.name = "Accepted_" + id.validate_node_name()
			var sprite := Sprite3D.new(); sprite.name = "Body"; sprite.centered = false
			sprite.pixel_size = 1.0 / SOURCE_PX_PER_UNIT
			sprite.region_enabled = true; sprite.billboard = BaseMaterial3D.BILLBOARD_ENABLED
			sprite.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
			sprite.shaded = false; sprite.alpha_cut = SpriteBase3D.ALPHA_CUT_DISCARD
			sprite.alpha_scissor_threshold = 0.25
			sprite.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
			body.add_child(sprite)
			body.add_child(_make_actor_shadow())
			_stage.add_child(body); _actor_nodes[id] = body
		var body := _actor_nodes[id] as Node3D
		var sprite := body.get_node("Body") as Sprite3D
		body.position = source_to_model_world(actor["source_feet"])
		body.visible = bool(actor.get("visible", true))
		sprite.texture = actor["texture"]; sprite.region_rect = actor["region"]
		var native: Vector2 = actor["native_size"]; var region: Rect2 = actor["region"]
		var pivot: Vector2 = actor["feet_pivot"]
		# Native top-down canvas has y-down; Sprite3D's quad is y-up.
		sprite.offset = Vector2(-pivot.x, -(native.y - pivot.y)) * region.size / native
		sprite.scale = Vector3(native.x / region.size.x, sin(CAMERA_PITCH) * native.y / region.size.y, 1.0)
		sprite.modulate = actor["tint"]
		_actor_facts.append({"id": id, "source_body_origin": actor["source_body_origin"],
			"source_feet": actor["source_feet"], "world_feet": body.position,
			"projected_feet": _registration * _camera.unproject_position(body.global_position),
			"texture_path": sprite.texture.resource_path, "region": sprite.region_rect,
			"native_size": native, "feet_pivot": pivot, "offset": sprite.offset, "sprite_scale": sprite.scale,
			"facing_row": actor["facing_row"], "frame": actor["frame"], "frame_kind": actor.get("frame_kind", "static"),
			"art_mode": actor.get("art_mode", "static"), "locomotion": actor.get("locomotion", "idle")})
	for id: String in _actor_nodes.keys():
		if not retained.has(id):
			var body := _actor_nodes[id] as Node3D
			_stage.remove_child(body); body.queue_free(); _actor_nodes.erase(id)


func _make_actor_shadow() -> MeshInstance3D:
	# Local visual contact only: the accepted actor body remains on source H0.
	# Share generated geometry/material within this view; no bitmap or world node.
	if _actor_shadow_mesh == null:
		_actor_shadow_mesh = PlaneMesh.new()
		_actor_shadow_mesh.size = ACTOR_SHADOW_SIZE
	if _actor_shadow_material == null:
		var shader := Shader.new()
		shader.code = ACTOR_SHADOW_SHADER
		_actor_shadow_material = ShaderMaterial.new()
		_actor_shadow_material.shader = shader
		_actor_shadow_material.set_shader_parameter("shadow_color", Color(0.10, 0.12, 0.10, 0.24))
	var shadow := MeshInstance3D.new()
	shadow.name = "ContactShadow"
	shadow.mesh = _actor_shadow_mesh
	shadow.material_override = _actor_shadow_material
	shadow.position.y = ACTOR_SHADOW_HEIGHT
	shadow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	return shadow


func _sync_occlusion() -> void:
	_faded_owners.clear(); _keeper_alpha = 1.0
	var feet: Vector2 = Vector2.INF
	for actor: Dictionary in _frame["actors"]:
		if actor["player"]: feet = actor["source_feet"]
	var actor_rect := Rect2(feet - Vector2(24, 45), Vector2(48, 48))
	for occluder: Dictionary in _frame["layout"]["occluders"]:
		var node := _occluder_nodes[occluder["id"]] as Node3D
		var covered := feet.y < float(occluder["source_depth_y"]) and _source_mesh_bounds(node).intersects(actor_rect)
		_set_group_alpha(node, 0.32 if covered else 1.0)
		if covered: _faded_owners.append(String(occluder["id"]))
	var keeper_roof := _keeper_groups["Roof"] as Node3D
	var keeper_covered := feet.y < Keeper.SOURCE_DEPTH.y and _source_mesh_bounds(_keeper).intersects(actor_rect)
	_keeper_alpha = 0.45 if keeper_covered else 1.0
	_set_group_alpha(keeper_roof, _keeper_alpha)
	if keeper_covered: _faded_owners.append("keeper_hut.Roof")


func _set_group_alpha(group: Node3D, alpha: float) -> void:
	var nodes: Array[Node] = [group]; nodes.append_array(group.find_children("*", "MeshInstance3D", true, false))
	for node: Node in nodes:
		if not node is MeshInstance3D: continue
		var mesh := node as MeshInstance3D
		for surface in mesh.mesh.get_surface_count():
			var key := "%d:%d" % [mesh.get_instance_id(), surface]
			if not _fade_materials.has(key):
				if alpha >= 1.0: continue
				var original := mesh.get_active_material(surface)
				if not original is StandardMaterial3D: continue
				var faded := original.duplicate(true) as StandardMaterial3D
				faded.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
				_fade_materials[key] = {"original": original, "faded": faded}
			var pair: Dictionary = _fade_materials[key]
			if alpha >= 1.0: mesh.set_surface_override_material(surface, pair["original"])
			else:
				var faded := pair["faded"] as StandardMaterial3D
				var color := (pair["original"] as StandardMaterial3D).albedo_color
				color.a *= alpha; faded.albedo_color = color
				mesh.set_surface_override_material(surface, faded)


func _source_mesh_bounds(owner_node: Node3D) -> Rect2:
	if _source_bounds_cache.has(owner_node.get_instance_id()): return _source_bounds_cache[owner_node.get_instance_id()]
	var started := false; var result := Rect2()
	var nodes: Array[Node] = [owner_node]; nodes.append_array(owner_node.find_children("*", "MeshInstance3D", true, false))
	for node: Node in nodes:
		if not node is MeshInstance3D or (node as MeshInstance3D).mesh == null: continue
		var mesh := node as MeshInstance3D
		for corner in 8:
			var world := mesh.global_transform * mesh.mesh.get_aabb().get_endpoint(corner)
			var point := _ground_pixels.affine_inverse() * _camera.unproject_position(world)
			if not started: result = Rect2(point, Vector2.ZERO); started = true
			else: result = result.expand(point)
	_source_bounds_cache[owner_node.get_instance_id()] = result
	return result


func project_source_position(source: Vector2) -> Vector2:
	if not _enabled or not source.is_finite(): return Vector2.INF
	return _registration * _camera.unproject_position(source_to_model_world(source))


func project_source_polygon(points: PackedVector2Array) -> PackedVector2Array:
	var result := PackedVector2Array()
	for point: Vector2 in points: result.append(project_source_position(point))
	return result


func _refresh_liveness() -> void:
	if _viewport != null:
		_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS if _enabled and is_inside_tree() \
			and is_visible_in_tree() and not is_queued_for_deletion() and not _frame.get("suspended", false) else SubViewport.UPDATE_DISABLED


func clear_projection() -> void:
	_generation += 1; _enabled = false; _frame.clear(); _actor_facts.clear(); _faded_owners.clear()
	if is_instance_valid(_model): _model.hide()
	if is_instance_valid(_keeper): _keeper.hide()
	for body: Node3D in _actor_nodes.values(): body.hide()
	hide(); _refresh_liveness()


func _reject(message: String) -> void:
	clear_projection(); _diagnostic = message


func _exit_tree() -> void:
	clear_projection()


func presentation_snapshot() -> Dictionary:
	var profile := _profile if not _profile.is_empty() else _profile_definition()
	var projected: Dictionary = {}
	if _enabled:
		for name: String in _field_anchors:
			projected[name] = _registration * _camera.unproject_position((_field_anchors[name] as Node3D).global_position)
	return {"schema_version": 1, "enabled": _enabled, "model_loaded": is_instance_valid(_model) and is_instance_valid(_keeper),
		"model_visible": _enabled and is_visible_in_tree(), "renderer_kind": profile.get("renderer_kind", "outdoor_scene_shared_3d"), "source_tile_id": source_tile_id(),
		"diagnostic": _diagnostic, "viewport_instance_id": _viewport.get_instance_id() if is_instance_valid(_viewport) else 0,
		"viewport_inside_tree": is_instance_valid(_viewport) and _viewport.is_inside_tree(),
		"viewport_update_mode": _viewport.render_target_update_mode if is_instance_valid(_viewport) else SubViewport.UPDATE_DISABLED,
		"viewport_live": is_instance_valid(_viewport) and _viewport.render_target_update_mode != SubViewport.UPDATE_DISABLED,
		"render_target_size": _viewport.size if is_instance_valid(_viewport) else Vector2i.ZERO,
		"source_to_view": _source_to_view, "ground_pixels": _ground_pixels, "display_registration": _registration,
		"camera_pitch": CAMERA_PITCH, "camera_yaw": 0.0, "projection_mode": "registered_cardinal_2_5d",
		"projected_anchors": projected, "field_mesh_count": _meshes.size(), "actors": _actor_facts.duplicate(true),
		"faded_owners": _faded_owners.duplicate(), "resolved_occluder_paths": _resolved_occluder_paths.duplicate(true), "generation": _generation}.duplicate(true)


func keeper_snapshot() -> Dictionary:
	var anchors: Dictionary = {}; var visible: Array[String] = []
	if _enabled:
		for name: String in _keeper_anchors:
			anchors[name] = _ground_pixels.affine_inverse() * _camera.unproject_position((_keeper_anchors[name] as Node3D).global_position)
		for name: String in _keeper_groups:
			if (_keeper_groups[name] as Node3D).visible: visible.append(name)
	visible.sort()
	var result := presentation_snapshot()
	result.merge({"model_loaded": is_instance_valid(_keeper), "mesh_count": _keeper_meshes.size(), "triangle_count": _keeper_triangle_count,
		"source_anchor_count": _keeper_anchors.size(), "visible_groups": visible,
		"normal_visual_rect": _source_mesh_bounds(_keeper) if _enabled else Rect2(),
		"normal_registration": _ground_pixels.affine_inverse(), "projected_anchors": anchors,
		"inspecting": false, "camera_zoom": 1.0, "occlusion_alpha": _keeper_alpha}, true)
	return result.duplicate(true)


static func _point(value: Variant) -> Vector2:
	if value is Vector2: return value
	if value is Array and value.size() == 2: return Vector2(float(value[0]), float(value[1]))
	return Vector2.INF
