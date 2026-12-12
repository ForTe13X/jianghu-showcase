extends SceneTree
## Bake two editor-visible Path2D ribbons for the opt-in east farm fork.

const LAYOUT := "res://docs/design/art_trials/bamboo_v89_farm_fork/v89_farm_fork_layout.json"
const OUTPUT := "res://docs/design/art_trials/bamboo_v89_farm_fork/bamboo_v89_farm_fork_baked.scn"
const LANE_SCRIPT := preload("res://docs/design/art_trials/bamboo_v80_farm_access/farm_service_lane_v80.gd")
const ROAD_TEXTURE := preload("res://docs/design/art_trials/bamboo_v84_road_material/road_reference_edit_64.png")


func _initialize() -> void:
	call_deferred("_bake")


func _bake() -> void:
	var layout_path := OS.get_environment("JIANGHU_FORK_LAYOUT")
	var output_path := OS.get_environment("JIANGHU_FORK_OUTPUT")
	if layout_path.is_empty():
		layout_path = LAYOUT
	if output_path.is_empty():
		output_path = OUTPUT
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(layout_path))
	if not data is Dictionary or not data.has("routes"):
		push_error("V89 farm fork layout JSON invalid")
		quit(1)
		return
	var fork := Node2D.new()
	fork.name = "FarmForkV89"
	root.add_child(fork)
	for entry: Dictionary in data["routes"]:
		var curve := Curve2D.new()
		curve.bake_interval = 2.0
		for point: Dictionary in entry["points"]:
			curve.add_point(_vec(point["at"]), _vec(point["in"]), _vec(point["out"]))
		var path := Path2D.new()
		path.name = String(entry["id"])
		path.curve = curve
		fork.add_child(path)
		var lane := MeshInstance2D.new()
		lane.name = "TaperedRoadMesh"
		lane.set_script(LANE_SCRIPT)
		lane.texture = ROAD_TEXTURE
		lane.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		lane.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
		lane.z_index = -7
		path.add_child(lane)
		lane.set("start_width", float(entry["start_width"]))
		lane.set("finish_width", float(entry["finish_width"]))
		lane.set("curve", curve)
	if data.has("apron"):
		var apron := MeshInstance2D.new()
		apron.name = "SharedJunctionApron"
		apron.mesh = _apron_mesh(data["apron"])
		apron.texture = ROAD_TEXTURE
		apron.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		apron.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
		apron.z_index = -6
		fork.add_child(apron)
	_set_owners(fork, fork)
	var packed := PackedScene.new()
	var error := packed.pack(fork)
	if error == OK:
		error = ResourceSaver.save(packed, output_path)
	print("V89 farm fork output=", output_path, " children=", fork.get_child_count(), " error=", error)
	quit(0 if error == OK else 1)


func _vec(raw: Array) -> Vector2:
	return Vector2(float(raw[0]), float(raw[1]))


func _apron_mesh(spec: Dictionary) -> ArrayMesh:
	var center := _vec(spec["center"])
	var radius := _vec(spec["radius"])
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index in 24:
		var angle_a := TAU * float(index) / 24.0
		var angle_b := TAU * float(index + 1) / 24.0
		var shape_a := 1.0 + 0.06 * sin(float(index) * 2.3)
		var shape_b := 1.0 + 0.06 * sin(float(index + 1) * 2.3)
		var point_a := center + Vector2(cos(angle_a) * radius.x, sin(angle_a) * radius.y) * shape_a
		var point_b := center + Vector2(cos(angle_b) * radius.x, sin(angle_b) * radius.y) * shape_b
		_apron_vertex(builder, center, 1.0, center)
		_apron_vertex(builder, point_a, 0.0, center)
		_apron_vertex(builder, point_b, 0.0, center)
	return builder.commit()


func _apron_vertex(builder: SurfaceTool, at: Vector2, alpha: float, center: Vector2) -> void:
	builder.set_color(Color(1, 1, 1, alpha))
	builder.set_uv(Vector2(at.x / 64.0, 0.5 + (at.y - center.y) / 256.0))
	builder.add_vertex(Vector3(at.x, at.y, 0.0))


func _set_owners(node: Node, owner_root: Node) -> void:
	node.owner = owner_root if node != owner_root else null
	for child: Node in node.get_children():
		_set_owners(child, owner_root)
