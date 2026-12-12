@tool
extends "res://docs/design/art_trials/bandit_v1_macro/bandit_route_network_v6.gd"
## Opt-in macro contact: the V1 centerlines remain fixed, only road widths vary.

const ROAD_ATLAS: Texture2D = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_foothill_wang64.png")
const ROAD_SHADER: Shader = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_road_atlas_v11.gdshader")


func _ready() -> void:
	if get_child_count() > 0:
		return
	var floor := TextureRect.new()
	floor.name = "FoothillFloorTrial"
	floor.size = Vector2(2048, 1152)
	floor.texture = floor_texture
	floor.stretch_mode = TextureRect.STRETCH_TILE
	floor.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	floor.modulate = Color(0.43, 0.62, 0.64, 1.0)
	floor.mouse_filter = Control.MOUSE_FILTER_IGNORE
	floor.z_index = -11
	add_child(floor)
	var material := ShaderMaterial.new()
	material.shader = ROAD_SHADER
	material.set_shader_parameter("road_atlas", ROAD_ATLAS)
	for definition in [
		{"name": "SouthSupplyRoad", "curve": south_route(), "branch": 0},
		{"name": "WestWatchShedSpur", "curve": west_route(), "branch": 1},
		{"name": "EastGrainRoad", "curve": east_route(), "branch": 2},
	]:
		var road := _make_profiled_road(definition["curve"] as Curve2D, int(definition["branch"]))
		road.name = String(definition["name"])
		road.material = material
		add_child(road)
		if Engine.is_editor_hint():
			road.owner = self
	var contact := _make_junction_contact()
	contact.name = "CompactJunctionContact"
	contact.material = material
	add_child(contact)
	if Engine.is_editor_hint():
		floor.owner = self
		contact.owner = self


func _make_profiled_road(curve: Curve2D, branch: int) -> MeshInstance2D:
	var points := curve.get_baked_points()
	var distances := PackedFloat32Array()
	distances.resize(points.size())
	for index in range(1, points.size()):
		distances[index] = distances[index - 1] + points[index].distance_to(points[index - 1])
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(points.size() - 1):
		var a := points[index]
		var b := points[index + 1]
		var a_normal := _joined_normal(points, index)
		var b_normal := _joined_normal(points, index + 1)
		var a_width := _core_width(branch, distances[index], distances[points.size() - 1])
		var b_width := _core_width(branch, distances[index + 1], distances[points.size() - 1])
		var a_offsets := [-a_width - 24.0, -a_width, a_width, a_width + 24.0]
		var b_offsets := [-b_width - 24.0, -b_width, b_width, b_width + 24.0]
		var a_alpha := _branch_alpha(branch, distances[index])
		var b_alpha := _branch_alpha(branch, distances[index + 1])
		var fades := [0.0, 0.89, 0.89, 0.0]
		for band in range(3):
			var a0: Vector2 = a + a_normal * a_offsets[band]
			var a1: Vector2 = a + a_normal * a_offsets[band + 1]
			var b0: Vector2 = b + b_normal * b_offsets[band]
			var b1: Vector2 = b + b_normal * b_offsets[band + 1]
			_emit(builder, a0, fades[band] * a_alpha)
			_emit(builder, b0, fades[band] * b_alpha)
			_emit(builder, b1, fades[band + 1] * b_alpha)
			_emit(builder, a0, fades[band] * a_alpha)
			_emit(builder, b1, fades[band + 1] * b_alpha)
			_emit(builder, a1, fades[band + 1] * a_alpha)
	var result := MeshInstance2D.new()
	result.mesh = builder.commit()
	result.texture = SOIL
	result.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	result.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	result.z_index = -10
	return result


func _core_width(branch: int, distance: float, total: float) -> float:
	if branch == 0:
		var near_junction := clampf(1.0 - absf(distance - 105.0) / 100.0, 0.0, 1.0)
		return lerpf(30.0, 25.0, near_junction)
	var full_width := 24.0 if branch == 1 else 25.0
	return lerpf(11.0, full_width, smoothstep(8.0, 110.0, distance))


func _branch_alpha(branch: int, distance: float) -> float:
	if branch == 0:
		return 1.0
	return lerpf(0.64, 1.0, smoothstep(0.0, 48.0, distance))


func _make_junction_contact() -> MeshInstance2D:
	var center := Vector2(1029, 852)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(16):
		var a_angle := TAU * float(index) / 16.0
		var b_angle := TAU * float(index + 1) / 16.0
		var a_radius := 1.0 + 0.11 * sin(float(index) * 2.31)
		var b_radius := 1.0 + 0.11 * sin(float(index + 1) * 2.31)
		var a := center + Vector2(cos(a_angle) * 42.0, sin(a_angle) * 32.0) * a_radius
		var b := center + Vector2(cos(b_angle) * 42.0, sin(b_angle) * 32.0) * b_radius
		_emit(builder, center, 0.38)
		_emit(builder, a, 0.0)
		_emit(builder, b, 0.0)
	var result := MeshInstance2D.new()
	result.mesh = builder.commit()
	result.texture = SOIL
	result.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	result.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	result.z_index = -9
	return result
