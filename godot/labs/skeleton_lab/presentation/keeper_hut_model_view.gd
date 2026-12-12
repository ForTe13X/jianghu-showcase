class_name KeeperHutModelView
extends Control
## One field-owned building renderer. Input, accepted actors, collision, doors and
## persistent state belong to the parent. The model has no physics/navigation.

const MODEL_PATH := "res://labs/skeleton_lab/assets/keeper_hut_model_v1/keeper_hut.glb"
const SOURCE_TILE := "tile.qinghe.eastern_fields"
const SOURCE_TEXTURE := "res://labs/skeleton_lab/assets/qinghe_town_v3/house_granary.png"
const SOURCE_CENTER := Vector2(480, 1060)
const SOURCE_DRAW_RECT := Rect2(384, 960, 192, 176)
const SOURCE_BASE_RECT := Rect2(402, 1004, 156, 112)
const SOURCE_DEPTH := Vector2(480, 1118.4)
const SOURCE_DOOR := Vector2(480, 1140)
const SOURCE_RETURN := Vector2(468, 1168)
const SOURCE_PX_PER_UNIT := 16.0
const CAMERA_PITCH := 0.6108652382 # 35 degrees, fixed cardinal ordinary view.
const CAMERA_DISTANCE := 28.0
const NORMAL_RENDER_SIZE := Vector2i(640, 640)
const VISUAL_GROUPS := ["Roof", "TimberFrame", "Walls", "Doors", "ExteriorDetails", "SourceAnchors"]
const SOURCE_ANCHORS := {
	"SourcePropOrigin": Vector2(384, 960), "SourceVisualNE": Vector2(576, 960),
	"SourceVisualSE": Vector2(576, 1136), "SourceVisualSW": Vector2(384, 1136),
	"SourceBaseNW": Vector2(402, 1004), "SourceBaseNE": Vector2(558, 1004),
	"SourceBaseSE": Vector2(558, 1116), "SourceBaseSW": Vector2(402, 1116),
	"SourceBaseCenter": Vector2(480, 1060), "SourceDepthAnchor": Vector2(480, 1118.4),
	"SourceDoorHotspot": Vector2(480, 1140), "SourceReturnPlayerOrigin": Vector2(468, 1168),
}

var _viewport: SubViewport
var _stage: Node3D
var _camera: Camera3D
var _picture: Node2D
var _display: TextureRect
var _model: Node3D
var _groups: Dictionary = {}
var _anchors: Dictionary = {}
var _meshes: Array[MeshInstance3D] = []
var _frame: Dictionary = {}
var _requested_enabled := false
var _inspecting := false
var _inspection_yaw := 0.0
var _inspection_zoom := 1.0
var _diagnostic := ""
var _normal_visual_rect := Rect2()
var _normal_registration := Transform2D.IDENTITY
var _projected_anchors: Dictionary = {}
var _triangle_count := 0
var _load_attempted := false


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	focus_mode = Control.FOCUS_NONE
	clip_contents = false
	_build_view()
	visibility_changed.connect(_refresh_viewport_liveness)
	resized.connect(_on_resized)
	hide()


func _exit_tree() -> void:
	clear_projection()


func _build_view() -> void:
	_viewport = SubViewport.new()
	_viewport.name = "KeeperHutViewport"
	_viewport.own_world_3d = true
	_viewport.transparent_bg = true
	_viewport.gui_disable_input = true
	_viewport.handle_input_locally = false
	_viewport.physics_object_picking = false
	_viewport.msaa_3d = Viewport.MSAA_2X
	_viewport.size = NORMAL_RENDER_SIZE
	_viewport.render_target_update_mode = SubViewport.UPDATE_DISABLED
	add_child(_viewport)
	_stage = Node3D.new()
	_stage.name = "KeeperHutStage"
	_viewport.add_child(_stage)
	var environment := WorldEnvironment.new()
	environment.name = "KeeperSoftDaylight"
	environment.environment = Environment.new()
	environment.environment.background_mode = Environment.BG_COLOR
	environment.environment.background_color = Color(0, 0, 0, 0)
	environment.environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.environment.ambient_light_color = Color("d5dedf")
	environment.environment.ambient_light_energy = 0.5
	environment.environment.ambient_light_sky_contribution = 0.0
	_stage.add_child(environment)
	var sun := DirectionalLight3D.new()
	sun.name = "KeeperWarmSun"
	sun.light_color = Color("fff0dd")
	sun.light_energy = 1.0
	sun.rotation_degrees = Vector3(-52, -25, 0)
	sun.shadow_enabled = true
	sun.directional_shadow_max_distance = 48.0
	_stage.add_child(sun)
	_camera = Camera3D.new()
	_camera.name = "KeeperCardinalCamera"
	_camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	_camera.keep_aspect = Camera3D.KEEP_HEIGHT
	_camera.near = 0.1
	_camera.far = 100.0
	_camera.current = true
	_stage.add_child(_camera)
	_picture = Node2D.new()
	_picture.name = "RegisteredPicture"
	add_child(_picture)
	_display = TextureRect.new()
	_display.name = "ModelPicture"
	_display.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_display.focus_mode = Control.FOCUS_NONE
	_display.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_display.stretch_mode = TextureRect.STRETCH_SCALE
	_display.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	_display.texture = _viewport.get_texture()
	_picture.add_child(_display)


## Disabled headers retire the previous image. No Node/resource input is retained.
func present(frame: Dictionary) -> void:
	if not is_inside_tree() or not is_node_ready():
		clear_projection()
		return
	if typeof(frame.get("schema_version")) != TYPE_INT or frame["schema_version"] != 1 \
			or not frame.get("enabled") is bool:
		_reject("invalid keeper projection header")
		return
	if not frame["enabled"]:
		clear_projection()
		return
	if not _valid_frame(frame):
		_reject("keeper source binding differs")
		return
	if _requested_enabled and _frame == frame and is_instance_valid(_model):
		_refresh_viewport_liveness()
		return
	_frame = frame.duplicate(true)
	_requested_enabled = true
	if not _ensure_model():
		_requested_enabled = false
		hide()
		_refresh_viewport_liveness()
		return
	_diagnostic = ""
	_apply_projection()


func _valid_frame(frame: Dictionary) -> bool:
	return frame.get("source_tile_id") == SOURCE_TILE \
		and frame.get("local_area_id") == "exterior" \
		and typeof(frame.get("prop_index")) == TYPE_INT and frame["prop_index"] == 0 \
		and frame.get("source_draw_rect") == SOURCE_DRAW_RECT \
		and frame.get("source_collision_rect") == SOURCE_BASE_RECT \
		and frame.get("source_depth_anchor") == SOURCE_DEPTH \
		and frame.get("source_door_hotspot") == SOURCE_DOOR \
		and frame.get("source_return_player_origin") == SOURCE_RETURN \
		and frame.get("source_anchors") == SOURCE_ANCHORS


func _reject(message: String) -> void:
	clear_projection()
	_diagnostic = message


func _ensure_model() -> bool:
	if is_instance_valid(_model):
		return true
	if _load_attempted:
		return false
	_load_attempted = true
	if not ResourceLoader.exists(MODEL_PATH, "PackedScene"):
		_diagnostic = "keeper model unavailable; source art retained"
		return false
	var packed := load(MODEL_PATH) as PackedScene
	if packed == null:
		_diagnostic = "keeper model is not an imported scene"
		return false
	var instance := packed.instantiate()
	if not instance is Node3D:
		instance.free()
		_diagnostic = "keeper model root is not Node3D"
		return false
	_model = instance as Node3D
	_stage.add_child(_model)
	var nodes: Array[Node] = [_model]
	nodes.append_array(_model.find_children("*", "", true, false))
	for node: Node in nodes:
		if node is CollisionObject3D or node is NavigationRegion3D or node is Camera3D \
				or node is Light3D or node is WorldEnvironment or node is AnimationPlayer:
			return _reject_model("keeper import contains a nonvisual runtime node")
		if node is MeshInstance3D:
			var mesh_node := node as MeshInstance3D
			if mesh_node.mesh == null:
				return _reject_model("keeper mesh is missing")
			_meshes.append(mesh_node)
			for surface in mesh_node.mesh.get_surface_count():
				var arrays := mesh_node.mesh.surface_get_arrays(surface)
				var indices: PackedInt32Array = arrays[Mesh.ARRAY_INDEX]
				var vertices: PackedVector3Array = arrays[Mesh.ARRAY_VERTEX]
				_triangle_count += (indices.size() if not indices.is_empty() else vertices.size()) / 3
		for group_name: String in VISUAL_GROUPS:
			if _semantic(node, "jh_group") == group_name or _named(node, group_name):
				if _groups.has(group_name) or not node is Node3D:
					return _reject_model("ambiguous keeper semantic group " + group_name)
				_groups[group_name] = node
		for anchor_name: String in SOURCE_ANCHORS:
			if _named(node, anchor_name):
				if _anchors.has(anchor_name) or not node is Node3D:
					return _reject_model("ambiguous keeper source anchor " + anchor_name)
				_anchors[anchor_name] = node
	if _meshes.size() != 5 or _groups.size() != VISUAL_GROUPS.size() \
			or _anchors.size() != SOURCE_ANCHORS.size():
		return _reject_model("keeper semantic mesh/group/anchor membership differs")
	for anchor_name: String in SOURCE_ANCHORS:
		var actual := _stage.to_local((_anchors[anchor_name] as Node3D).global_position)
		if actual.distance_to(source_to_model_world(SOURCE_ANCHORS[anchor_name])) > 0.001:
			return _reject_model("keeper imported anchor transform differs: " + anchor_name)
	(_groups["SourceAnchors"] as Node3D).hide()
	_diagnostic = ""
	return true


func _reject_model(message: String) -> bool:
	_diagnostic = message
	if is_instance_valid(_model):
		_model.get_parent().remove_child(_model)
		_model.queue_free()
	_model = null
	_meshes.clear()
	_groups.clear()
	_anchors.clear()
	_triangle_count = 0
	return false


static func _semantic(node: Node, key: String) -> String:
	if node.has_meta(key):
		return String(node.get_meta(key))
	for container: String in ["extras", "gltf_extras"]:
		var metadata: Variant = node.get_meta(container, {})
		if metadata is Dictionary and (metadata as Dictionary).has(key):
			return String((metadata as Dictionary).get(key, ""))
	return ""


static func _named(node: Node, suffix: String) -> bool:
	var actual := String(node.name)
	return actual == suffix or actual.ends_with("::" + suffix) or actual.ends_with("_" + suffix)


static func source_to_model_world(source: Vector2) -> Vector3:
	var ground := (source - SOURCE_CENTER) / SOURCE_PX_PER_UNIT
	return Vector3(ground.x, 0, ground.y)


func _set_camera(yaw: float, target: Vector3) -> void:
	var horizontal := cos(CAMERA_PITCH) * CAMERA_DISTANCE
	_camera.position = target + Vector3(sin(yaw) * horizontal,
		sin(CAMERA_PITCH) * CAMERA_DISTANCE, cos(yaw) * horizontal)
	_camera.look_at(target, Vector3.UP)
	_camera.size = 20.0


func _mesh_world_corners() -> Array[Vector3]:
	var corners: Array[Vector3] = []
	for mesh_node: MeshInstance3D in _meshes:
		var bounds := mesh_node.mesh.get_aabb()
		for index in 8:
			corners.append(mesh_node.global_transform * bounds.get_endpoint(index))
	return corners


func _projected_mesh_bounds() -> Rect2:
	var points := _mesh_world_corners()
	var result := Rect2(_camera.unproject_position(points[0]), Vector2.ZERO)
	for point: Vector3 in points:
		result = result.expand(_camera.unproject_position(point))
	return result


func _apply_projection() -> void:
	if not _requested_enabled or not is_inside_tree() or _camera == null or not is_instance_valid(_model):
		return
	_model.show()
	if _inspecting:
		_apply_inspection()
	else:
		_apply_normal()
	show()
	_refresh_viewport_liveness()
	_viewport.render_target_update_mode = SubViewport.UPDATE_ONCE


func _apply_normal() -> void:
	_viewport.size = NORMAL_RENDER_SIZE
	_display.size = Vector2(NORMAL_RENDER_SIZE)
	_set_camera(0.0, Vector3(0, 2.5, 0))
	var origin := _camera.unproject_position(Vector3.ZERO)
	var east := _camera.unproject_position(Vector3.RIGHT) - origin
	var south := _camera.unproject_position(Vector3.BACK) - origin
	var camera_ground := Transform2D(east, south, origin)
	_normal_registration = Transform2D(Vector2(SOURCE_PX_PER_UNIT, 0),
		Vector2(0, SOURCE_PX_PER_UNIT), SOURCE_CENTER) * camera_ground.affine_inverse()
	var corners := _mesh_world_corners()
	var bounds := Rect2(_normal_registration * _camera.unproject_position(corners[0]), Vector2.ZERO)
	for point: Vector3 in corners:
		bounds = bounds.expand(_normal_registration * _camera.unproject_position(point))
	bounds = bounds.grow(4.0)
	var start := bounds.position.floor()
	_normal_visual_rect = Rect2(start, bounds.end.ceil() - start)
	position = _normal_visual_rect.position
	size = _normal_visual_rect.size
	_picture.transform = _normal_registration
	_picture.position -= position
	_projected_anchors.clear()
	for anchor_name: String in _anchors:
		_projected_anchors[anchor_name] = _normal_registration \
			* _camera.unproject_position((_anchors[anchor_name] as Node3D).global_position)


func _apply_inspection() -> void:
	var parent := get_parent() as Control
	if parent != null:
		position = Vector2(16, 48)
		size = (parent.size - Vector2(32, 96)).max(Vector2(128, 128))
	_viewport.size = Vector2i(size.round()).clamp(Vector2i(128, 128), Vector2i(2048, 2048))
	_display.size = Vector2(_viewport.size)
	_picture.transform = Transform2D.IDENTITY
	_picture.scale = size / Vector2(_viewport.size)
	_set_camera(_inspection_yaw, Vector3(0, 2.5, 0))
	var projected := _projected_mesh_bounds()
	var fit := maxf(projected.size.x / float(_viewport.size.x), projected.size.y / float(_viewport.size.y))
	_camera.size = maxf(1.0, 20.0 * fit * 1.15) / _inspection_zoom


func set_inspecting(inspecting: bool) -> void:
	var next := inspecting and _requested_enabled and is_instance_valid(_model)
	if _inspecting == next:
		return
	_inspecting = next
	if not next:
		_inspection_yaw = 0.0
		_inspection_zoom = 1.0
	_apply_projection()


func adjust_inspection(yaw_delta: float, zoom_delta: float) -> void:
	if not _inspecting or not is_finite(yaw_delta) or not is_finite(zoom_delta):
		return
	_inspection_yaw = wrapf(_inspection_yaw + yaw_delta, -PI, PI)
	_inspection_zoom = clampf(_inspection_zoom + zoom_delta, 0.65, 1.6)
	_apply_projection()


## Ordinary mode returns source-world pixels; inspection returns local view pixels.
func project_source_position(source: Vector2) -> Vector2:
	if not source.is_finite() or _camera == null or not _requested_enabled:
		return Vector2.ZERO
	var projected := _camera.unproject_position(source_to_model_world(source))
	return projected * size / Vector2(_viewport.size) if _inspecting else _normal_registration * projected


func _on_resized() -> void:
	if _inspecting and _requested_enabled and _viewport != null:
		call_deferred("_refresh_inspection_layout")


func _refresh_inspection_layout() -> void:
	if _inspecting and is_inside_tree():
		_apply_projection()


func _refresh_viewport_liveness() -> void:
	if _viewport != null and (not _requested_enabled or not is_inside_tree() \
			or not is_visible_in_tree() or is_queued_for_deletion()):
		_viewport.render_target_update_mode = SubViewport.UPDATE_DISABLED


func clear_projection() -> void:
	_requested_enabled = false
	_frame.clear()
	_inspecting = false
	_inspection_yaw = 0.0
	_inspection_zoom = 1.0
	_projected_anchors.clear()
	if is_instance_valid(_model):
		_model.hide()
	hide()
	_refresh_viewport_liveness()


func inspection_snapshot() -> Dictionary:
	var visible_groups: Array[String] = []
	if _requested_enabled and is_instance_valid(_model):
		for group_name: String in _groups:
			if (_groups[group_name] as Node3D).visible:
				visible_groups.append(group_name)
	visible_groups.sort()
	return {"schema_version": 1, "enabled": _requested_enabled,
		"model_loaded": is_instance_valid(_model), "model_visible": is_instance_valid(_model) and _model.visible,
		"diagnostic": _diagnostic, "mesh_count": _meshes.size(), "triangle_count": _triangle_count,
		"visible_groups": visible_groups, "source_anchor_count": _anchors.size(),
		"normal_visual_rect": _normal_visual_rect, "normal_registration": _normal_registration,
		"projected_anchors": _projected_anchors.duplicate(true),
		"projection_mode": "unwarped_orthographic_inspection" if _inspecting else "registered_cardinal_2_5d",
		"inspecting": _inspecting, "camera_yaw": _inspection_yaw, "camera_zoom": _inspection_zoom,
		"viewport_update_mode": _viewport.render_target_update_mode if _viewport != null else SubViewport.UPDATE_DISABLED,
		"viewport_instance_id": _viewport.get_instance_id() if is_instance_valid(_viewport) else 0,
		"viewport_inside_tree": is_instance_valid(_viewport) and _viewport.is_inside_tree(),
		"viewport_live": _viewport != null and _viewport.render_target_update_mode != SubViewport.UPDATE_DISABLED,
		"occlusion_alpha": modulate.a}.duplicate(true)
