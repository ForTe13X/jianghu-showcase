class_name SihaiInnModelView
extends Control
## Town-owned renderer. The parent supplies accepted poses, art and local mode;
## this node never moves a source actor or handles gameplay input.

const MODEL_PATH := "res://labs/skeleton_lab/assets/sihai_inn_model_v1/sihai_inn_live_v1.glb"
const Ui = preload("res://assets/themes/jianghu_ui.gd")
const FONT: Font = Ui.BODY_FONT
const SOURCE_CELL_PX := 16.0
const SOURCE_ORIGIN := Vector2(10.0, 36.0)
const UPPER_FLOOR_HEIGHT := 3.4
const ATLAS_CELL := 48
const ACTOR_PIXEL_SIZE := 1.7 / 45.0
const NORMAL_CAMERA_SIZE := 17.8
const CAMERA_PITCH := 1.0122909662 # 58 degrees, north remains screen-up.
const EXTERIOR_CAMERA_PITCH := 0.6981317008 # Inspect the actual north entrance at 40 degrees.
const CAMERA_DISTANCE := 28.0
const VISUAL_GROUPS := ["Roof", "Floor1", "Floor2", "NorthWalls1", "NorthWalls2",
	"SouthWalls1", "SouthWalls2", "EastWalls1", "EastWalls2", "WestWalls1",
	"WestWalls2", "Ceiling1", "Ceiling2", "SourceAnchors", "ExteriorDetails"]

var _viewport: SubViewport
var _display: TextureRect
var _stage: Node3D
var _camera: Camera3D
var _model: Node3D
var _groups: Dictionary = {}
var _actor_nodes: Dictionary = {}
var _frame: Dictionary = {}
var _actor_facts: Array[Dictionary] = []
var _focus_label: Label
var _focus_anchor: MeshInstance3D
var _requested_enabled := false
var _inspecting := false
var _inspection_yaw := 0.0
var _inspection_zoom := 1.0
var _diagnostic := ""
var _render_size := Vector2i.ZERO


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	focus_mode = Control.FOCUS_NONE
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_build_view()
	resized.connect(_layout_view)
	visibility_changed.connect(_refresh_viewport_liveness)
	if get_window() != null:
		get_window().size_changed.connect(_layout_view)
	_layout_view()
	if _requested_enabled:
		_apply_projection()
	else:
		hide()


func _exit_tree() -> void:
	var window := get_window()
	if window != null and window.size_changed.is_connected(_layout_view):
		window.size_changed.disconnect(_layout_view)
	clear_projection()


func _build_view() -> void:
	_viewport = SubViewport.new()
	_viewport.name = "SihaiModelViewport"
	_viewport.own_world_3d = true
	_viewport.gui_disable_input = true
	_viewport.handle_input_locally = false
	_viewport.physics_object_picking = false
	_viewport.msaa_3d = Viewport.MSAA_2X
	_viewport.render_target_update_mode = SubViewport.UPDATE_DISABLED
	add_child(_viewport)
	_stage = Node3D.new()
	_stage.name = "SihaiModelStage"
	_viewport.add_child(_stage)
	var world_environment := WorldEnvironment.new()
	world_environment.name = "SihaiSoftDaylight"
	var environment := Environment.new()
	environment.background_mode = Environment.BG_COLOR
	environment.background_color = Color("243029")
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	environment.ambient_light_color = Color("d5dedf")
	environment.ambient_light_energy = 0.5
	environment.ambient_light_sky_contribution = 0.0
	world_environment.environment = environment
	_stage.add_child(world_environment)
	var sun := DirectionalLight3D.new()
	sun.name = "SihaiWarmSun"
	sun.light_color = Color("fff0dd")
	sun.light_energy = 1.0
	sun.rotation_degrees = Vector3(-52.0, -25.0, 0.0)
	sun.shadow_enabled = true
	sun.directional_shadow_max_distance = 48.0
	_stage.add_child(sun)
	var ground := MeshInstance3D.new()
	ground.name = "InspectionGround"
	var ground_mesh := PlaneMesh.new()
	ground_mesh.size = Vector2(40.0, 40.0)
	ground.mesh = ground_mesh
	ground.position = Vector3(7.5, -0.15, 7.5)
	var ground_material := StandardMaterial3D.new()
	ground_material.albedo_color = Color("353d32")
	ground_material.roughness = 1.0
	ground.material_override = ground_material
	_stage.add_child(ground)
	_camera = Camera3D.new()
	_camera.name = "SihaiCardinalCamera"
	_camera.projection = Camera3D.PROJECTION_ORTHOGONAL
	_camera.near = 0.1
	_camera.far = 100.0
	_camera.current = true
	_stage.add_child(_camera)
	_focus_anchor = _make_focus_ring("SourceFocus")
	_stage.add_child(_focus_anchor)
	_focus_anchor.hide()
	_display = TextureRect.new()
	_display.name = "SihaiModelPicture"
	_display.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_display.focus_mode = Control.FOCUS_NONE
	_display.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	_display.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_display.stretch_mode = TextureRect.STRETCH_SCALE
	_display.texture = _viewport.get_texture()
	add_child(_display)
	_display.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_focus_label = Label.new()
	_focus_label.name = "SihaiCurrentFocus"
	_focus_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_focus_label.focus_mode = Control.FOCUS_NONE
	_focus_label.add_theme_font_override("font", FONT)
	_focus_label.add_theme_font_size_override("font_size", 12)
	_focus_label.add_theme_color_override("font_color", Ui.TEXT)
	_focus_label.add_theme_color_override("font_shadow_color", Ui.INK)
	_focus_label.add_theme_constant_override("shadow_offset_x", 1)
	_focus_label.add_theme_constant_override("shadow_offset_y", 1)
	_focus_label.hide()
	add_child(_focus_label)


## Schema1 is a detached presentation DTO. Invalid input clears the old image.
func present(frame: Dictionary) -> void:
	if not is_inside_tree() or not is_node_ready():
		clear_projection()
		return
	if typeof(frame.get("schema_version")) != TYPE_INT or frame["schema_version"] != 1 \
			or not frame.get("enabled") is bool:
		clear_projection()
		_diagnostic = "invalid Sihai visual projection header"
		return
	if not frame["enabled"]:
		clear_projection()
		return
	if not _valid_frame(frame):
		clear_projection()
		_diagnostic = "invalid Sihai visual projection body"
		return
	_frame = frame.duplicate(true)
	_requested_enabled = true
	if is_node_ready():
		_apply_projection()


func _valid_frame(frame: Dictionary) -> bool:
	if not frame.get("site_id") is String or not frame.get("floor_id") is String \
			or frame["floor_id"] not in ["floor_1", "floor_2", "exterior"] \
			or not frame.get("player_position") is Vector2 \
			or not (frame["player_position"] as Vector2).is_finite() \
			or not frame.get("actors") is Array:
		return false
	if frame.has("focus_position") and (not frame["focus_position"] is Vector2 \
			or not (frame["focus_position"] as Vector2).is_finite()):
		return false
	var seen: Dictionary = {}
	for value: Variant in frame["actors"]:
		if not value is Dictionary:
			return false
		var actor: Dictionary = value
		if not actor.get("id") is String or String(actor["id"]).is_empty() \
				or seen.has(actor["id"]) or not actor.get("position") is Vector2 \
				or not (actor["position"] as Vector2).is_finite() \
				or not actor.get("texture") is Texture2D or not actor.get("frame") is int \
				or not actor.get("row") is int or int(actor["frame"]) < 0 \
				or int(actor["row"]) < 0 or int(actor["row"]) > 3:
			return false
		var texture := actor["texture"] as Texture2D
		if texture.get_width() < (int(actor["frame"]) + 1) * ATLAS_CELL \
				or texture.get_height() < (int(actor["row"]) + 1) * ATLAS_CELL:
			return false
		seen[actor["id"]] = true
	return true


func _ensure_model() -> bool:
	if is_instance_valid(_model):
		return true
	if not ResourceLoader.exists(MODEL_PATH):
		_diagnostic = "Sihai runtime model is unavailable"
		return false
	var packed := load(MODEL_PATH) as PackedScene
	if packed == null:
		_diagnostic = "Sihai runtime model is not a scene"
		return false
	var instance := packed.instantiate()
	if not instance is Node3D:
		instance.free()
		_diagnostic = "Sihai runtime model root is not Node3D"
		return false
	_model = instance as Node3D
	_stage.add_child(_model)
	if _model.name != "JH_Sihai_ModelRoot" \
			and _model.find_child("JH_Sihai_ModelRoot", true, false) == null:
		_diagnostic = "Sihai runtime model lacks its source-bound root"
		_stage.remove_child(_model)
		_model.queue_free()
		_model = null
		return false
	for group_name: String in VISUAL_GROUPS:
		var group := _model.find_child(group_name, true, false) as Node3D
		if group == null:
			_diagnostic = "Sihai runtime model lacks group " + group_name
			_stage.remove_child(_model)
			_model.queue_free()
			_model = null
			_groups.clear()
			return false
		_groups[group_name] = group
	_diagnostic = ""
	return true


func _apply_projection() -> void:
	if not is_inside_tree() or _camera == null or not _camera.is_inside_tree():
		_refresh_viewport_liveness()
		return
	if not _ensure_model():
		hide()
		_refresh_viewport_liveness()
		return
	_model.show()
	_apply_cutaway()
	_sync_actors()
	_focus_anchor.visible = _frame.has("focus_position")
	if _focus_anchor.visible:
		_focus_anchor.position = source_to_model_world(_frame["focus_position"] as Vector2,
			String(_frame["floor_id"])) + Vector3(0.0, 0.045, 0.0)
	_update_camera()
	show()
	_refresh_viewport_liveness()
	_update_focus_label()


func _apply_cutaway() -> void:
	var floor_id := String(_frame["floor_id"])
	var exterior := floor_id == "exterior"
	var near_walls: Array[String] = ["SouthWalls"]
	if _inspecting:
		near_walls.clear()
		var horizontal := sin(_inspection_yaw)
		var vertical := cos(_inspection_yaw)
		if absf(horizontal) >= absf(vertical) * 0.65:
			near_walls.append("EastWalls" if horizontal > 0.0 else "WestWalls")
		if absf(vertical) >= absf(horizontal) * 0.65:
			near_walls.append("SouthWalls" if vertical > 0.0 else "NorthWalls")
	for group_name: String in VISUAL_GROUPS:
		var group := _groups[group_name] as Node3D
		if group_name == "SourceAnchors":
			group.visible = false
		elif group_name == "ExteriorDetails":
			group.visible = exterior
		elif exterior:
			group.visible = true
		elif group_name == "Roof" or group_name.begins_with("Ceiling"):
			group.visible = false
		else:
			var active_floor := group_name.ends_with("1") if floor_id == "floor_1" \
				else group_name.ends_with("2")
			var cutaway := false
			for wall_prefix: String in near_walls:
				if group_name.begins_with(wall_prefix):
					cutaway = true
			group.visible = active_floor and not cutaway


func _sync_actors() -> void:
	var retained: Dictionary = {}
	_actor_facts.clear()
	for actor: Dictionary in _frame["actors"]:
		var actor_id := String(actor["id"])
		retained[actor_id] = true
		if not _actor_nodes.has(actor_id):
			_actor_nodes[actor_id] = _make_actor(actor_id)
		var body := _actor_nodes[actor_id] as Node3D
		var sprite := body.get_node("Body") as Sprite3D
		var ring := body.get_node("Focus") as MeshInstance3D
		var source_position := actor["position"] as Vector2
		var world_feet := source_to_model_world(source_position, String(_frame["floor_id"]))
		body.position = world_feet
		var render_row := _render_row(int(actor["row"]))
		sprite.texture = actor["texture"] as Texture2D
		sprite.region_rect = Rect2(int(actor["frame"]) * ATLAS_CELL, render_row * ATLAS_CELL,
			ATLAS_CELL, ATLAS_CELL)
		ring.visible = bool(actor.get("focused", false)) or bool(actor.get("player", false))
		_actor_facts.append({"id": actor_id, "source_position": source_position,
			"world_feet": world_feet, "source_row": int(actor["row"]), "render_row": render_row,
			"frame": int(actor["frame"]), "texture_path": sprite.texture.resource_path,
			"focused": bool(actor.get("focused", false)), "player": bool(actor.get("player", false)),
			"activity_fraction": float(actor.get("activity_fraction", 0.0))})
	for actor_id: String in _actor_nodes.keys():
		if not retained.has(actor_id):
			var body := _actor_nodes[actor_id] as Node3D
			_stage.remove_child(body)
			body.queue_free()
			_actor_nodes.erase(actor_id)


func _make_actor(actor_id: String) -> Node3D:
	var body := Node3D.new()
	body.name = "Actor_" + actor_id.validate_node_name()
	_stage.add_child(body)
	var sprite := Sprite3D.new()
	sprite.name = "Body"
	sprite.centered = false
	# Sprite3D uses y-up: atlas pixel45 is the foot, three pixels above its
	# bottom edge. The 2D draw offset(-24,-45) would bury the body below the floor.
	sprite.offset = Vector2(-24.0, -3.0)
	sprite.pixel_size = ACTOR_PIXEL_SIZE
	sprite.region_enabled = true
	sprite.billboard = BaseMaterial3D.BILLBOARD_ENABLED
	sprite.texture_filter = BaseMaterial3D.TEXTURE_FILTER_NEAREST
	sprite.shaded = false
	sprite.alpha_cut = SpriteBase3D.ALPHA_CUT_DISCARD
	sprite.alpha_scissor_threshold = 0.25
	sprite.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	body.add_child(sprite)
	var shadow := MeshInstance3D.new()
	shadow.name = "Contact"
	var shadow_mesh := CylinderMesh.new()
	shadow_mesh.top_radius = 0.26
	shadow_mesh.bottom_radius = 0.26
	shadow_mesh.height = 0.006
	shadow_mesh.radial_segments = 24
	shadow.mesh = shadow_mesh
	shadow.position.y = 0.018
	shadow.scale.z = 0.64
	var shadow_material := StandardMaterial3D.new()
	shadow_material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	shadow_material.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	shadow_material.albedo_color = Color(0.10, 0.12, 0.10, 0.27)
	shadow.material_override = shadow_material
	shadow.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	body.add_child(shadow)
	var ring := _make_focus_ring("Focus")
	ring.position.y = 0.045
	body.add_child(ring)
	return body


func _make_focus_ring(node_name: String) -> MeshInstance3D:
	var ring := MeshInstance3D.new()
	ring.name = node_name
	var ring_mesh := TorusMesh.new()
	ring_mesh.inner_radius = 0.28
	ring_mesh.outer_radius = 0.31
	ring_mesh.rings = 32
	ring_mesh.ring_segments = 8
	ring.mesh = ring_mesh
	var ring_material := StandardMaterial3D.new()
	ring_material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	ring_material.albedo_color = Color("d8c089")
	ring.material_override = ring_material
	ring.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	return ring


## Only inspector yaw changes display-facing. The supplied source row is retained.
func _render_row(source_row: int) -> int:
	if not _inspecting:
		return source_row
	var directions := [Vector2.DOWN, Vector2.LEFT, Vector2.RIGHT, Vector2.UP]
	var rotated: Vector2 = (directions[source_row] as Vector2).rotated(_camera_yaw())
	if absf(rotated.x) > absf(rotated.y):
		return 2 if rotated.x > 0.0 else 1
	return 0 if rotated.y > 0.0 else 3


func _camera_yaw() -> float:
	var yaw := _inspection_yaw if _inspecting else 0.0
	# Exterior is a paused inspection of the real entrance, on the north facade.
	# Ordinary interior movement retains the south camera and cardinal axes.
	return yaw + PI if _frame.get("floor_id", "") == "exterior" else yaw


func _update_camera() -> void:
	if _camera == null or not _camera.is_inside_tree() or _frame.is_empty():
		return
	var floor_height := UPPER_FLOOR_HEIGHT if _frame["floor_id"] == "floor_2" else 0.0
	var target := Vector3(7.5, floor_height + 0.7, 7.5)
	var exterior: bool = _frame["floor_id"] == "exterior"
	if exterior:
		target.y = 4.6
	var pitch := EXTERIOR_CAMERA_PITCH if exterior else CAMERA_PITCH
	var yaw := _camera_yaw()
	var horizontal := cos(pitch) * CAMERA_DISTANCE
	_camera.position = target + Vector3(sin(yaw) * horizontal,
		sin(pitch) * CAMERA_DISTANCE, cos(yaw) * horizontal)
	_camera.look_at(target, Vector3.UP)
	_camera.size = (30.0 if exterior else NORMAL_CAMERA_SIZE) \
		/ (_inspection_zoom if _inspecting else 1.0)


func set_inspecting(inspecting: bool) -> void:
	var next := inspecting and _requested_enabled
	if next == _inspecting:
		return
	_inspecting = next
	if not _inspecting:
		_inspection_yaw = 0.0
		_inspection_zoom = 1.0
	if is_inside_tree() and is_node_ready() and not _frame.is_empty():
		_apply_cutaway()
		_sync_actors()
		_update_camera()
		_update_focus_label()


func adjust_inspection(yaw_delta: float, zoom_delta: float) -> void:
	if not _inspecting or not is_finite(yaw_delta) or not is_finite(zoom_delta):
		return
	_inspection_yaw = wrapf(_inspection_yaw + yaw_delta, -PI, PI)
	_inspection_zoom = clampf(_inspection_zoom + zoom_delta, 0.65, 1.6)
	if is_inside_tree() and is_node_ready():
		_apply_cutaway()
		_sync_actors()
		_update_camera()
		_update_focus_label()


func source_to_model_world(position_source: Vector2, floor_id: String) -> Vector3:
	if not position_source.is_finite():
		return Vector3.ZERO
	var local := position_source / SOURCE_CELL_PX - SOURCE_ORIGIN
	return Vector3(local.x, UPPER_FLOOR_HEIGHT if floor_id == "floor_2" else 0.0, local.y)


## Coordinates are local to this full-screen Control, never source movement input.
func project_source_position(position_source: Vector2, floor_id: String) -> Vector2:
	return _project_world(source_to_model_world(position_source, floor_id))


func _project_world(point: Vector3) -> Vector2:
	if _camera == null or not _camera.is_inside_tree() or _viewport == null \
			or _render_size.x <= 0 or _render_size.y <= 0:
		return Vector2.ZERO
	var pixel := _camera.unproject_position(point)
	return pixel * size / Vector2(_render_size)


func _update_focus_label() -> void:
	if _focus_label == null:
		return
	_focus_label.hide()
	if not _requested_enabled or _frame.is_empty():
		return
	if _camera == null or not _camera.is_inside_tree():
		return
	for actor: Dictionary in _frame["actors"]:
		if not bool(actor.get("focused", false)) or String(actor.get("name", "")).is_empty():
			continue
		var head := source_to_model_world(actor["position"] as Vector2, String(_frame["floor_id"])) \
			+ _camera.global_basis.y.normalized() * 1.9
		if _camera.is_position_behind(head):
			return
		_focus_label.text = String(actor["name"])
		_focus_label.reset_size()
		var projected := _project_world(head)
		_focus_label.position = projected - Vector2(_focus_label.size.x * 0.5, _focus_label.size.y)
		_focus_label.visible = Rect2(Vector2.ZERO, size).has_point(projected)
		return


func _layout_view() -> void:
	if not is_inside_tree() or _viewport == null or not _viewport.is_inside_tree():
		return
	var window := get_window()
	_render_size = window.size if window != null else Vector2i(size)
	_render_size = Vector2i(maxi(1, _render_size.x), maxi(1, _render_size.y))
	_viewport.size = _render_size
	_update_focus_label()
	_refresh_viewport_liveness()


func _refresh_viewport_liveness() -> void:
	if _viewport != null:
		_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS \
			if _requested_enabled and is_inside_tree() and _viewport.is_inside_tree() \
			and is_visible_in_tree() and not is_queued_for_deletion() else SubViewport.UPDATE_DISABLED


func clear_projection() -> void:
	_requested_enabled = false
	_frame.clear()
	_actor_facts.clear()
	_inspecting = false
	_inspection_yaw = 0.0
	_inspection_zoom = 1.0
	_diagnostic = ""
	for body: Node3D in _actor_nodes.values():
		if body.get_parent() != null:
			body.get_parent().remove_child(body)
		if is_inside_tree() and _stage != null and _stage.is_inside_tree():
			body.queue_free()
		else:
			# Detached private actors have no live input callbacks; free them with
			# their retiring owner instead of leaving new queue-only orphans.
			body.free()
	_actor_nodes.clear()
	if _focus_label != null:
		_focus_label.hide()
	if _focus_anchor != null:
		_focus_anchor.hide()
	if is_instance_valid(_model):
		_model.hide()
	hide()
	_refresh_viewport_liveness()


func inspection_snapshot() -> Dictionary:
	var visible_groups: Array[String] = []
	for group_name: String in VISUAL_GROUPS:
		if _requested_enabled and _groups.has(group_name) and (_groups[group_name] as Node3D).visible:
			visible_groups.append(group_name)
	return {"schema_version": 1, "enabled": _requested_enabled and is_visible_in_tree(),
		"model_loaded": is_instance_valid(_model), "diagnostic": _diagnostic,
		"site_id": String(_frame.get("site_id", "")), "floor_id": String(_frame.get("floor_id", "")),
		"inspecting": _inspecting, "camera_yaw": _inspection_yaw if _inspecting else 0.0,
		"camera_zoom": _inspection_zoom if _inspecting else 1.0, "render_size": _render_size,
		"model_path": MODEL_PATH, "camera_position": _camera.position if _camera != null else Vector3.ZERO,
		"camera_size": _camera.size if _camera != null else 0.0,
		"visible_groups": visible_groups, "actor_ids": _actor_nodes.keys().duplicate(),
		"actors": _actor_facts.duplicate(true)}
