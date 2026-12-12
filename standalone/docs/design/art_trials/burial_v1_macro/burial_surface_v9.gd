@tool
extends Node2D
## Candidate-only Burial V9 terrain, basins and connected drainage.
## Presentation meshes only: no physics, actors, action anchors, state, save,
## or canonical RNG. The protected 688x384 grave painting stays untouched.

const GROUND_TEXTURE: Texture2D = preload("res://docs/design/art_trials/burial_v1_macro/burial_imagegen_wet_soil_v9.png")
const GROUND_SHADER: Shader = preload("res://docs/design/art_trials/burial_v1_macro/burial_ground_v9.gdshader")
const MAP_SIZE := Vector2(2048.0, 1152.0)
const PATCH_STEPS := 72


func _ready() -> void:
	if get_child_count() > 0:
		return
	var ground := ColorRect.new()
	ground.name = "ContinuousFineWetSoil"
	ground.size = MAP_SIZE
	ground.mouse_filter = Control.MOUSE_FILTER_IGNORE
	ground.z_index = -11
	var ground_material := ShaderMaterial.new()
	ground_material.shader = GROUND_SHADER
	ground_material.set_shader_parameter("ground_texture", GROUND_TEXTURE)
	ground.material = ground_material
	_add(ground)

	# Soil ownership is authored as irregular, feathered large-scale masses.
	# The basins carry the detached wetland props onto the same terrain family.
	for definition in [
		{"name": "NorthwestForestLoam", "center": Vector2(285, 238),
		 "radii": Vector2(440, 325), "color": Color(0.20, 0.27, 0.21, 0.24), "phase": 0.6},
		{"name": "NortheastForestLoam", "center": Vector2(1735, 230),
		 "radii": Vector2(420, 345), "color": Color(0.20, 0.27, 0.22, 0.23), "phase": 1.8},
		{"name": "WestMarshMeadow", "center": Vector2(270, 970),
		 "radii": Vector2(440, 255), "color": Color(0.24, 0.32, 0.24, 0.22), "phase": 3.0},
		{"name": "EastMarshMeadow", "center": Vector2(1770, 1015),
		 "radii": Vector2(420, 250), "color": Color(0.22, 0.31, 0.25, 0.21), "phase": 4.1},
		{"name": "BoardwalkWetlandBasin", "center": Vector2(1660, 755),
		 "radii": Vector2(185, 115), "color": Color(0.14, 0.31, 0.30, 0.36), "phase": 2.4},
		{"name": "PondWetlandBasin", "center": Vector2(1740, 982),
		 "radii": Vector2(170, 120), "color": Color(0.13, 0.30, 0.30, 0.38), "phase": 0.9},
		{"name": "OutcropRootedSoil", "center": Vector2(1450, 935),
		 "radii": Vector2(130, 90), "color": Color(0.26, 0.32, 0.23, 0.22), "phase": 5.2},
	]:
		var patch := MeshInstance2D.new()
		patch.name = String(definition["name"])
		patch.mesh = _patch_mesh(definition)
		patch.z_index = -11
		_add(patch)

	# The clue's old drainage belongs to the northwest marsh. The east water
	# line passes beneath the boardwalk and follows the lowland to the pond.
	var north := Curve2D.new()
	north.bake_interval = 4.0
	north.add_point(Vector2(0, 148), Vector2.ZERO, Vector2(88, 0))
	north.add_point(Vector2(192, 173), Vector2(-70, -8), Vector2(36, 29))
	north.add_point(Vector2(280, 220), Vector2(-34, -39), Vector2(50, 17))
	north.add_point(Vector2(475, 295), Vector2(-73, -5), Vector2(75, 12))
	north.add_point(Vector2(680, 382), Vector2(-83, -15), Vector2.ZERO)
	_add_drain("NorthClueDrainage", north, 15.0)

	var east := Curve2D.new()
	east.bake_interval = 4.0
	east.add_point(Vector2(1370, 620), Vector2.ZERO, Vector2(50, 16))
	east.add_point(Vector2(1520, 680), Vector2(-45, -19), Vector2(49, 20))
	east.add_point(Vector2(1660, 756), Vector2(-39, -27), Vector2(34, 34))
	east.add_point(Vector2(1755, 865), Vector2(-34, -38), Vector2(19, 37))
	east.add_point(Vector2(1740, 982), Vector2(13, -31), Vector2(66, 29))
	east.add_point(Vector2(2048, 1042), Vector2(-83, 1), Vector2.ZERO)
	_add_drain("EastBasinDrainage", east, 12.0)

func _add(child: Node) -> void:
	add_child(child)
	if Engine.is_editor_hint():
		child.owner = self


func _add_drain(node_name: String, curve: Curve2D, water_half_width: float) -> void:
	var drain := MeshInstance2D.new()
	drain.name = node_name
	drain.mesh = _drain_mesh(curve, water_half_width)
	drain.z_index = -11
	_add(drain)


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
		var inner_a := _irregular_ring(center, radii, theta_a, phase, 0.65)
		var inner_b := _irregular_ring(center, radii, theta_b, phase, 0.65)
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
	var shape := 1.0 + 0.09 * sin(5.0 * theta + phase) + 0.06 * sin(9.0 * theta - 2.0 * phase)
	return center + Vector2(cos(theta) * radii.x, sin(theta) * radii.y) * shape * scale_factor


func _drain_mesh(curve: Curve2D, water_half_width: float) -> ArrayMesh:
	var points := curve.get_baked_points()
	var edges := [-(water_half_width + 23.0), -(water_half_width + 12.0),
		-water_half_width, -water_half_width * 0.55,
		water_half_width * 0.55, water_half_width,
		water_half_width + 12.0, water_half_width + 23.0]
	var clear := Color(0.18, 0.28, 0.25, 0.0)
	var bank := Color(0.22, 0.30, 0.25, 0.25)
	var mud := Color(0.13, 0.25, 0.25, 0.52)
	var water := Color(0.15, 0.31, 0.32, 0.64)
	var colors := [clear, bank, mud, water, water, mud, bank, clear]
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
