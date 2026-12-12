extends SceneTree
## One visual road surface for the inherited east route and both F1 branches.
## Curve paths remain in the PackedScene; the mesh is baked, never regenerated at play.

const LAYOUT := "res://docs/design/art_trials/bamboo_v89_farm_fork/v89_farm_union_v3_layout.json"
const ROUTE_DATA := "res://docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json"
const OUTPUT := "res://docs/design/art_trials/bamboo_v89_farm_fork/bamboo_v89_farm_union_v3_baked.scn"
const ROAD_TEXTURE := preload("res://docs/design/art_trials/bamboo_v84_road_material/road_reference_edit_64.png")
var _junction_uv: Dictionary = {}
var _junction_u_alignment: Dictionary = {}


func _initialize() -> void:
	call_deferred("_bake")


func _bake() -> void:
	var layout_path := OS.get_environment("JIANGHU_FARM_UNION_LAYOUT")
	if layout_path.is_empty():
		layout_path = LAYOUT
	var output_path := OS.get_environment("JIANGHU_FARM_UNION_OUTPUT")
	if output_path.is_empty():
		output_path = OUTPUT
	var layout: Variant = JSON.parse_string(FileAccess.get_file_as_string(layout_path))
	var v4: Variant = JSON.parse_string(FileAccess.get_file_as_string(ROUTE_DATA))
	if not layout is Dictionary or not v4 is Dictionary:
		push_error("F1 union route data invalid")
		quit(1)
		return
	_junction_uv = layout.get("junction_uv_blend", {})
	_junction_u_alignment = layout.get("junction_u_alignment", {})
	var main_points: Array = v4["proposed_route_centerlines"]["east_exploration_branch"]
	var fork := Node2D.new()
	var root_name := OS.get_environment("JIANGHU_FARM_UNION_NAME")
	if root_name.is_empty():
		root_name = "FarmRoadUnionV5" if not _junction_u_alignment.is_empty() else ("FarmRoadUnionV4" if not _junction_uv.is_empty() else "FarmRoadUnionV3")
	fork.name = root_name
	root.add_child(fork)
	var routes: Array[Dictionary] = []
	for entry: Dictionary in layout["routes"]:
		var curve := _main_curve(main_points) if entry["source"] == "v4_main" else _explicit_curve(entry["points"])
		var path := Path2D.new()
		path.name = String(entry["id"])
		path.curve = curve
		fork.add_child(path)
		routes.append(_route_samples(curve, float(entry["width_px"]), String(entry["id"])))
	var walkable: Dictionary = layout.get("walkable_houseward", {})
	if not walkable.is_empty():
		var house_points: Array = (layout["routes"][1]["points"] as Array).duplicate(true)
		if walkable.has("penultimate_out"):
			var approach: Dictionary = house_points[house_points.size() - 2]
			approach["out"] = walkable["penultimate_out"]
		var endpoint: Dictionary = house_points[house_points.size() - 1]
		endpoint["at"] = walkable["endpoint"]
		endpoint["in"] = walkable["in"]
		var walk_path := Path2D.new()
		walk_path.name = "HousewardWalkableCenterline"
		walk_path.curve = _explicit_curve(house_points)
		fork.add_child(walk_path)
	if not _junction_u_alignment.is_empty():
		var junction := _vec(_junction_u_alignment["center"])
		var main_u := _closest_along(routes[0], junction)
		for route: Dictionary in routes:
			route["u_offset"] = main_u - _closest_along(route, junction)
	var step := int(layout["grid_step_px"])
	var result := _union_mesh(routes, step)
	if result["mesh"] == null:
		push_error("F1 union mesh generation failed")
		quit(1)
		return
	var road := MeshInstance2D.new()
	road.name = "OneUnionedEastRoadMesh"
	road.mesh = result["mesh"]
	road.texture = ROAD_TEXTURE
	road.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	road.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
	road.z_index = -7
	fork.add_child(road)
	_set_owners(fork, fork)
	var packed := PackedScene.new()
	var error := packed.pack(fork)
	if error == OK:
		error = ResourceSaver.save(packed, output_path)
	print("F1 UNION output=", output_path, " routes=", routes.size(),
		" grid_step=", step, " cells=", result["cells"],
		" triangles=", result["triangles"], " error=", error)
	quit(0 if error == OK else 1)


func _main_curve(raw_points: Array) -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 3.0
	for index in raw_points.size():
		var point := _vec(raw_points[index])
		var previous := _vec(raw_points[maxi(index - 1, 0)])
		var following := _vec(raw_points[mini(index + 1, raw_points.size() - 1)])
		var tangent := (following - previous) / 6.0
		curve.add_point(point, -tangent if index > 0 else Vector2.ZERO,
			tangent if index < raw_points.size() - 1 else Vector2.ZERO)
	return curve


func _explicit_curve(raw_points: Array) -> Curve2D:
	var curve := Curve2D.new()
	curve.bake_interval = 2.0
	for entry: Dictionary in raw_points:
		curve.add_point(_vec(entry["at"]), _vec(entry["in"]), _vec(entry["out"]))
	return curve


func _route_samples(curve: Curve2D, width: float, label: String) -> Dictionary:
	var samples := curve.get_baked_points()
	var segments: Array[Dictionary] = []
	var walked := 0.0
	var low := Vector2(2048, 1152)
	var high := Vector2.ZERO
	for point: Vector2 in samples:
		low = low.min(point)
		high = high.max(point)
	for index in samples.size() - 1:
		var a: Vector2 = samples[index]
		var b: Vector2 = samples[index + 1]
		var length := a.distance_to(b)
		if length < 0.01:
			continue
		segments.append({"a": a, "delta": b - a, "length": length, "walked": walked})
		walked += length
	return {"name": label, "width": width, "segments": segments,
		"bounds": Rect2(low - Vector2.ONE * (width * 0.5 + 10.0),
			high - low + Vector2.ONE * (width + 20.0))}


func _union_mesh(routes: Array[Dictionary], step: int) -> Dictionary:
	var low := Vector2(2048, 1152)
	var high := Vector2.ZERO
	for route: Dictionary in routes:
		var bounds: Rect2 = route["bounds"]
		low = low.min(bounds.position)
		high = high.max(bounds.end)
	low.x = float(maxi(0, floori(low.x / step) * step))
	low.y = float(maxi(0, floori(low.y / step) * step))
	high.x = float(mini(2048, ceili(high.x / step) * step))
	high.y = float(mini(1152, ceili(high.y / step) * step))
	var columns := ceili((high.x - low.x) / step) + 1
	var rows := ceili((high.y - low.y) / step) + 1
	var probes: Array[Dictionary] = []
	probes.resize(columns * rows)
	for y in rows:
		for x in columns:
			probes[y * columns + x] = _probe_at(low + Vector2(x * step, y * step), routes)
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var cells := 0
	for y in rows - 1:
		for x in columns - 1:
			var i := y * columns + x
			var a: Dictionary = probes[i]
			var b: Dictionary = probes[i + 1]
			var c: Dictionary = probes[i + columns]
			var d: Dictionary = probes[i + columns + 1]
			if maxf(maxf(float(a["alpha"]), float(b["alpha"])),
					maxf(float(c["alpha"]), float(d["alpha"]))) <= 0.001:
				continue
			var p := low + Vector2(x * step, y * step)
			_emit(builder, p, a)
			_emit(builder, p + Vector2(step, 0), b)
			_emit(builder, p + Vector2(step, step), d)
			_emit(builder, p, a)
			_emit(builder, p + Vector2(step, step), d)
			_emit(builder, p + Vector2(0, step), c)
			cells += 1
	if cells == 0:
		return {"mesh": null, "cells": 0, "triangles": 0}
	return {"mesh": builder.commit(), "cells": cells, "triangles": cells * 2}


func _closest_along(route: Dictionary, point: Vector2) -> float:
	var closest_d2 := INF
	var along := 0.0
	for segment: Dictionary in route["segments"]:
		var a: Vector2 = segment["a"]
		var delta: Vector2 = segment["delta"]
		var length: float = segment["length"]
		var t := clampf((point - a).dot(delta) / (length * length), 0.0, 1.0)
		var d2 := point.distance_squared_to(a + delta * t)
		if d2 < closest_d2:
			closest_d2 = d2
			along = float(segment["walked"]) + length * t
	return along


func _probe_at(point: Vector2, routes: Array[Dictionary]) -> Dictionary:
	var alpha := 0.0
	var best_norm := INF
	var uv := Vector2.ZERO
	var inside_count := 0
	for route: Dictionary in routes:
		var bounds: Rect2 = route["bounds"]
		if not bounds.has_point(point):
			continue
		var closest_d2 := INF
		var closest_signed := 0.0
		var closest_along := 0.0
		for segment: Dictionary in route["segments"]:
			var a: Vector2 = segment["a"]
			var delta: Vector2 = segment["delta"]
			var length: float = segment["length"]
			var t := clampf((point - a).dot(delta) / (length * length), 0.0, 1.0)
			var offset := point - (a + delta * t)
			var d2 := offset.length_squared()
			if d2 < closest_d2:
				closest_d2 = d2
				closest_signed = signf(delta.cross(offset)) * sqrt(d2)
				closest_along = float(segment["walked"]) + length * t
		var width: float = route["width"]
		var distance := sqrt(closest_d2)
		var radius := width * 0.5
		alpha = maxf(alpha, 1.0 - smoothstep(radius - 4.0, radius + 2.0, distance))
		if distance < radius - 4.0:
			inside_count += 1
		var normalized := distance / radius
		if normalized < best_norm:
			best_norm = normalized
			uv = Vector2((closest_along + float(route.get("u_offset", 0.0))) / 64.0,
				0.5 + closest_signed / width)
	if inside_count > 1:
		uv.y = lerpf(uv.y, 0.5, 0.7)
	if alpha > 0.0 and not _junction_uv.is_empty():
		var center := _vec(_junction_uv["center"])
		var blend := 1.0 - smoothstep(float(_junction_uv["inner_radius"]),
			float(_junction_uv["outer_radius"]), point.distance_to(center))
		if blend > 0.0:
			var target_u := point.x / 64.0
			var wrapped_delta := fposmod(target_u - uv.x + 0.5, 1.0) - 0.5
			uv.x += wrapped_delta * blend
			var target_v := 0.5 + (point.y - center.y) / 256.0
			uv.y = lerpf(uv.y, target_v, blend)
	return {"alpha": alpha, "uv": uv}


func _emit(builder: SurfaceTool, at: Vector2, probe: Dictionary) -> void:
	builder.set_color(Color(1, 1, 1, float(probe["alpha"])))
	builder.set_uv(probe["uv"])
	builder.add_vertex(Vector3(at.x, at.y, 0.0))


func _vec(raw: Array) -> Vector2:
	return Vector2(float(raw[0]), float(raw[1]))


func _set_owners(node: Node, owner_root: Node) -> void:
	node.owner = owner_root if node != owner_root else null
	for child: Node in node.get_children():
		_set_owners(child, owner_root)
