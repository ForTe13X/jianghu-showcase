@tool
extends Node2D
## Opt-in whole-region wetland surface. This scene owns presentation only:
## no blockers, action anchors, state, save or canonical RNG.

const GROUND_TEXTURE: Texture2D = preload("res://docs/design/art_trials/burial_v1_macro/burial_imagegen_ground_v8.png")
const GROUND_SHADER: Shader = preload("res://docs/design/art_trials/burial_v1_macro/burial_ground_v8.gdshader")
const MAP_SIZE := Vector2(2048.0, 1152.0)
const PATCH_STEPS := 72


func _ready() -> void:
	if get_child_count() > 0:
		return
	var ground := ColorRect.new()
	ground.name = "ContinuousWetSoil"
	ground.size = MAP_SIZE
	ground.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ground.z_index = -11
	var material := ShaderMaterial.new()
	material.shader = GROUND_SHADER
	material.set_shader_parameter("ground_texture", GROUND_TEXTURE)
	ground.material = material
	add_child(ground)
	_register_editor_child(ground)

	# Broad, low-contrast saturated margins give the forest blocks ground
	# ownership without repeating a stamp or intruding on the grave painting.
	for definition in [
		{"name": "NorthwestSedgeGround", "center": Vector2(270, 270),
		 "radii": Vector2(430, 295), "color": Color(0.22, 0.32, 0.25, 0.20), "phase": 0.5},
		{"name": "NortheastSedgeGround", "center": Vector2(1735, 250),
		 "radii": Vector2(455, 345), "color": Color(0.22, 0.31, 0.26, 0.21), "phase": 1.8},
		{"name": "SouthwestWetMeadow", "center": Vector2(275, 1030),
		 "radii": Vector2(430, 240), "color": Color(0.29, 0.37, 0.27, 0.14), "phase": 3.0},
		{"name": "SoutheastWetMeadow", "center": Vector2(1770, 1025),
		 "radii": Vector2(360, 240), "color": Color(0.24, 0.34, 0.27, 0.17), "phase": 4.1},
	]:
		var patch := MeshInstance2D.new()
		patch.name = String(definition["name"])
		patch.mesh = _patch_mesh(definition)
		patch.z_index = -11
		add_child(patch)
		_register_editor_child(patch)

	# The northern clue concerns an old drainage channel. These narrow wet
	# ribbons sit behind the approved artwork and below the playable roads.
	var north := Curve2D.new()
	north.bake_interval = 5.0
	north.add_point(Vector2(0, 138), Vector2.ZERO, Vector2(102, 8))
	north.add_point(Vector2(198, 161), Vector2(-83, -16), Vector2(42, 36))
	north.add_point(Vector2(262, 250), Vector2(-28, -57), Vector2(49, 15))
	north.add_point(Vector2(455, 283), Vector2(-72, -1), Vector2(65, 16))
	north.add_point(Vector2(680, 364), Vector2(-85, -15), Vector2.ZERO)
	_add_drain("NorthDrainage", north, 11.0)

	var east := Curve2D.new()
	east.bake_interval = 5.0
	east.add_point(Vector2(1450, 640), Vector2.ZERO, Vector2(48, 46))
	east.add_point(Vector2(1620, 790), Vector2(-52, -57), Vector2(75, 15))
	east.add_point(Vector2(1770, 960), Vector2(-56, -68), Vector2(77, 12))
	east.add_point(Vector2(2048, 991), Vector2(-89, 6), Vector2.ZERO)
	_add_drain("EastLowlandDrainage", east, 8.0)


func _add_drain(node_name: String, curve: Curve2D, water_half_width: float) -> void:
	var drain := MeshInstance2D.new()
	drain.name = node_name
	drain.mesh = _drain_mesh(curve, water_half_width)
	drain.z_index = -11
	add_child(drain)
	_register_editor_child(drain)


func _patch_mesh(definition: Dictionary) -> ArrayMesh:
	var center: Vector2 = definition["center"]
	var radii: Vector2 = definition["radii"]
	var phase: float = definition["phase"]
	var inside: Color = definition["color"]
	var feather := inside
	feather.a = 0.0
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in PATCH_STEPS:
		var theta_a := TAU * float(index) / float(PATCH_STEPS)
		var theta_b := TAU * float(index + 1) / float(PATCH_STEPS)
		var inner_a := _irregular_ring(center, radii, theta_a, phase, 0.68)
		var inner_b := _irregular_ring(center, radii, theta_b, phase, 0.68)
		var outer_a := _irregular_ring(center, radii, theta_a, phase, 1.0)
		var outer_b := _irregular_ring(center, radii, theta_b, phase, 1.0)
		_emit(builder, center, inside)
		_emit(builder, inner_a, inside)
		_emit(builder, inner_b, inside)
		_emit(builder, inner_a, inside)
		_emit(builder, outer_a, feather)
		_emit(builder, outer_b, feather)
		_emit(builder, inner_a, inside)
		_emit(builder, outer_b, feather)
		_emit(builder, inner_b, inside)
	return builder.commit()


func _irregular_ring(center: Vector2, radii: Vector2, theta: float,
		phase: float, scale_factor: float) -> Vector2:
	var shape := 1.0 + 0.085 * sin(5.0 * theta + phase) + 0.055 * sin(9.0 * theta - 2.0 * phase)
	return center + Vector2(cos(theta) * radii.x, sin(theta) * radii.y) * shape * scale_factor


func _drain_mesh(curve: Curve2D, water_half_width: float) -> ArrayMesh:
	var points := curve.get_baked_points()
	var edges := [-(water_half_width + 20.0), -(water_half_width + 9.0),
		-water_half_width, water_half_width, water_half_width + 9.0,
		water_half_width + 20.0]
	var clear := Color(0.25, 0.35, 0.29, 0.0)
	var bank := Color(0.30, 0.35, 0.27, 0.22)
	var water := Color(0.20, 0.32, 0.31, 0.46)
	var colors := [clear, bank, water, water, bank, clear]
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(points.size() - 1):
		var direction := (points[index + 1] - points[index]).normalized()
		var normal := Vector2(-direction.y, direction.x)
		for band in range(edges.size() - 1):
			var left_start: Vector2 = points[index] + normal * edges[band]
			var right_start: Vector2 = points[index] + normal * edges[band + 1]
			var left_end: Vector2 = points[index + 1] + normal * edges[band]
			var right_end: Vector2 = points[index + 1] + normal * edges[band + 1]
			_emit(builder, left_start, colors[band])
			_emit(builder, left_end, colors[band])
			_emit(builder, right_end, colors[band + 1])
			_emit(builder, left_start, colors[band])
			_emit(builder, right_end, colors[band + 1])
			_emit(builder, right_start, colors[band + 1])
	return builder.commit()


func _emit(builder: SurfaceTool, point: Vector2, color: Color) -> void:
	builder.set_color(color)
	builder.add_vertex(Vector3(point.x, point.y, 0.0))


func _register_editor_child(child: Node) -> void:
	if Engine.is_editor_hint():
		child.owner = self
