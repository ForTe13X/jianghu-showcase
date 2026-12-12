extends SceneTree
## One-time V89 V2 authoring: save editable paths and static layered meshes.

const LAYOUT := "res://docs/design/art_trials/bamboo_v88_scene/v89_ecology_v2_layout.json"
const OUTPUT := "res://docs/design/art_trials/bamboo_v88_scene/bamboo_v89_ecology_v2_baked_layers.scn"
const FLOOR := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v1/source/bamboo_dense_understory_ground_32.png")
const FOLIAGE := preload("res://labs/skeleton_lab/assets/bamboo_pass_v1/low_forest_edge.png")
var floor_texture: Texture2D = FLOOR


func _initialize() -> void:
	call_deferred("_bake")


func _bake() -> void:
	var layout_path := OS.get_environment("JIANGHU_ECOLOGY_LAYOUT")
	var output_path := OS.get_environment("JIANGHU_ECOLOGY_OUTPUT")
	if layout_path.is_empty():
		layout_path = LAYOUT
	if output_path.is_empty():
		output_path = OUTPUT
	var floor_path := OS.get_environment("JIANGHU_ECOLOGY_FLOOR_TEXTURE")
	if not floor_path.is_empty():
		floor_texture = load(floor_path) as Texture2D
		if floor_texture == null:
			push_error("V89 ecology floor texture invalid: " + floor_path)
			quit(1)
			return
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(layout_path))
	if not (data is Dictionary):
		push_error("V89 V2 layout JSON invalid")
		quit(1)
		return
	var layers := Node2D.new()
	layers.name = String(data.get("root_name", "W1S1ConnectedLayers"))
	root.add_child(layers)
	var floor_group := Node2D.new()
	floor_group.name = "TonalGroundMeshes"
	layers.add_child(floor_group)
	for entry: Dictionary in data["floor_masses"]:
		var mesh := _floor_mesh(entry)
		if mesh == null:
			push_error("V89 V2 floor triangulation failed: " + String(entry["id"]))
			quit(1)
			return
		var layer := MeshInstance2D.new()
		layer.name = String(entry["id"])
		layer.mesh = mesh
		layer.texture = floor_texture
		layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		layer.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
		layer.z_index = -10
		floor_group.add_child(layer)
	var band_group := Node2D.new()
	band_group.name = "ConnectedUnderstoryBands"
	layers.add_child(band_group)
	for entry: Dictionary in data["understory_bands"]:
		var curve := _curve(entry["points"])
		var path := Path2D.new()
		path.name = String(entry["id"])
		path.curve = curve
		band_group.add_child(path)
		var under := MeshInstance2D.new()
		under.name = "FeatheredUndertone"
		under.mesh = _band_mesh(curve, float(entry["width_px"]),
			Color(0.10, 0.20, 0.15, float(entry["undertone_alpha"])), false)
		under.z_index = -9
		path.add_child(under)
		var foliage := MeshInstance2D.new()
		foliage.name = "RepeatedFoliageSilhouette"
		foliage.mesh = _band_mesh(curve, float(entry["width_px"]) * 0.88,
			Color(0.82, 0.97, 0.84, float(entry["foliage_alpha"])), true)
		foliage.texture = FOLIAGE
		foliage.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		foliage.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
		foliage.z_index = -9
		path.add_child(foliage)
	_set_owners(layers, layers)
	var packed := PackedScene.new()
	var error := packed.pack(layers)
	if error == OK:
		error = ResourceSaver.save(packed, output_path)
	print("V89 ecology bake output=", output_path, " floors=", floor_group.get_child_count(),
		" connected_paths=", band_group.get_child_count(), " error=", error)
	quit(0 if error == OK else 1)


func _floor_mesh(entry: Dictionary) -> ArrayMesh:
	var outer := PackedVector2Array()
	for pair in entry["polygon"]:
		outer.append(Vector2(float(pair[0]), float(pair[1])))
	var center := Vector2.ZERO
	var radius := 0.0
	for point in outer:
		center += point
	center /= float(outer.size())
	for point in outer:
		radius = maxf(radius, point.distance_to(center))
	var ratio := clampf(float(entry["feather_px"]) / maxf(radius, 1.0), 0.025, 0.30)
	var inner := PackedVector2Array()
	for point in outer:
		inner.append(point.lerp(center, ratio))
	var triangles := Geometry2D.triangulate_polygon(inner)
	if triangles.is_empty():
		return null
	var tint: Array = entry["tint"]
	var filled := Color(float(tint[0]), float(tint[1]), float(tint[2]), float(tint[3]))
	var transparent := Color(filled.r, filled.g, filled.b, 0.0)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in range(0, triangles.size(), 3):
		_floor_vertex(builder, inner[triangles[index]], filled)
		_floor_vertex(builder, inner[triangles[index + 1]], filled)
		_floor_vertex(builder, inner[triangles[index + 2]], filled)
	for index in outer.size():
		var following := (index + 1) % outer.size()
		_floor_vertex(builder, outer[index], transparent)
		_floor_vertex(builder, inner[index], filled)
		_floor_vertex(builder, inner[following], filled)
		_floor_vertex(builder, outer[index], transparent)
		_floor_vertex(builder, inner[following], filled)
		_floor_vertex(builder, outer[following], transparent)
	return builder.commit()


func _floor_vertex(builder: SurfaceTool, at: Vector2, color: Color) -> void:
	builder.set_color(color)
	builder.set_uv(at / floor_texture.get_size())
	builder.add_vertex(Vector3(at.x, at.y, 0.0))


func _curve(raw_points: Array) -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 8.0
	for index in raw_points.size():
		var point := Vector2(float(raw_points[index][0]), float(raw_points[index][1]))
		var previous := Vector2(float(raw_points[maxi(index - 1, 0)][0]),
			float(raw_points[maxi(index - 1, 0)][1]))
		var following := Vector2(float(raw_points[mini(index + 1, raw_points.size() - 1)][0]),
			float(raw_points[mini(index + 1, raw_points.size() - 1)][1]))
		var tangent := (following - previous) / 6.0
		curve.add_point(point, -tangent if index > 0 else Vector2.ZERO,
			tangent if index < raw_points.size() - 1 else Vector2.ZERO)
	return curve


func _band_mesh(curve: Curve2D, full_width: float, tint: Color, textured: bool) -> ArrayMesh:
	var samples := curve.get_baked_points()
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var distance_on_curve := 0.0
	for index in range(samples.size() - 1):
		var a := samples[index]
		var b := samples[index + 1]
		var direction := (b - a).normalized()
		if direction == Vector2.ZERO:
			continue
		var normal := direction.orthogonal()
		var segment := a.distance_to(b)
		var width_a := full_width * (0.90 + 0.10 * sin(index * 0.39))
		var width_b := full_width * (0.90 + 0.10 * sin((index + 1) * 0.39))
		var u_a := distance_on_curve / FOLIAGE.get_width() if textured else 0.0
		var u_b := (distance_on_curve + segment) / FOLIAGE.get_width() if textured else 1.0
		var a_left := a - normal * width_a * 0.5
		var a_right := a + normal * width_a * 0.5
		var b_left := b - normal * width_b * 0.5
		var b_right := b + normal * width_b * 0.5
		var edge := Color(tint.r, tint.g, tint.b, 0.0)
		_band_vertex(builder, a_left, edge, Vector2(u_a, 0.0))
		_band_vertex(builder, a, tint, Vector2(u_a, 0.5))
		_band_vertex(builder, b, tint, Vector2(u_b, 0.5))
		_band_vertex(builder, a_left, edge, Vector2(u_a, 0.0))
		_band_vertex(builder, b, tint, Vector2(u_b, 0.5))
		_band_vertex(builder, b_left, edge, Vector2(u_b, 0.0))
		_band_vertex(builder, a, tint, Vector2(u_a, 0.5))
		_band_vertex(builder, a_right, edge, Vector2(u_a, 1.0))
		_band_vertex(builder, b_right, edge, Vector2(u_b, 1.0))
		_band_vertex(builder, a, tint, Vector2(u_a, 0.5))
		_band_vertex(builder, b_right, edge, Vector2(u_b, 1.0))
		_band_vertex(builder, b, tint, Vector2(u_b, 0.5))
		distance_on_curve += segment
	return builder.commit()


func _band_vertex(builder: SurfaceTool, at: Vector2, color: Color, uv: Vector2) -> void:
	builder.set_color(color)
	builder.set_uv(uv)
	builder.add_vertex(Vector3(at.x, at.y, 0.0))


func _set_owners(node: Node, owner_root: Node) -> void:
	node.owner = owner_root if node != owner_root else null
	for child in node.get_children():
		_set_owners(child, owner_root)
