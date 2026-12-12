extends RefCounted
## Candidate-only textured edge rings for the old northwest and wetland floors.

const NORTHWEST_PATH := "MacroVegetation/BambooNorthwestForestBlockV2/ForestFloor"
const WETLAND_PATH := "MacroVegetation/BambooSouthwestWetlandBlockV2/WetlandUnderstory"


static func install(map: Node2D) -> Dictionary:
	var report := {}
	for entry in [
		{"path": NORTHWEST_PATH, "name": "NorthwestFeatheredFloorV77", "alpha": 0.32, "width": 52.0},
		{"path": WETLAND_PATH, "name": "WetlandFeatheredFloorV77", "alpha": 0.36, "width": 42.0},
	]:
		var floor := map.get_node_or_null(entry["path"]) as Polygon2D
		if floor == null or floor.texture == null or floor.polygon.size() < 4:
			push_error("V77 floor source missing: " + String(entry["path"]))
			continue
		var mesh := _build_mesh(floor, float(entry["alpha"]), float(entry["width"]))
		if mesh == null:
			push_error("V77 could not build edge ring: " + String(entry["path"]))
			continue
		var layer := MeshInstance2D.new()
		layer.name = String(entry["name"])
		layer.mesh = mesh
		layer.texture = floor.texture
		layer.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		layer.texture_repeat = CanvasItem.TEXTURE_REPEAT_ENABLED
		layer.z_index = floor.z_index
		floor.get_parent().add_child(layer)
		floor.visible = false
		report[layer.name] = {"source_vertices": floor.polygon.size(), "feather_px": entry["width"],
			"center_alpha": entry["alpha"], "triangle_count": mesh.surface_get_array_len(0) / 3}
	return report


static func _build_mesh(floor: Polygon2D, opacity: float, feather_width: float) -> ArrayMesh:
	var outer := floor.polygon
	var count := outer.size()
	var center := Vector2.ZERO
	for index in count:
		center += outer[index]
	center /= float(count)
	var radius := 0.0
	for point in outer:
		radius = maxf(radius, point.distance_to(center))
	var inset_ratio := clampf(feather_width / maxf(radius, 1.0), 0.02, 0.35)
	var inner := PackedVector2Array()
	for index in count:
		inner.append(outer[index].lerp(center, inset_ratio))
	var triangles := Geometry2D.triangulate_polygon(inner)
	if triangles.is_empty():
		print("V77 triangulation diagnostic: ", floor.name, " outer=", Geometry2D.triangulate_polygon(outer).size(),
			" inner=", triangles.size(), " vertices=", count, " inset_ratio=", inset_ratio)
		return null
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	var texture_size := floor.texture.get_size()
	var world_origin: Vector2 = (floor.get_parent() as Node2D).global_position + floor.position
	var tint := Color(0.82, 1.0, 0.76, opacity)
	for index in range(0, triangles.size(), 3):
		_emit(builder, inner[triangles[index]], tint, world_origin, texture_size)
		_emit(builder, inner[triangles[index + 1]], tint, world_origin, texture_size)
		_emit(builder, inner[triangles[index + 2]], tint, world_origin, texture_size)
	for index in count:
		var following := (index + 1) % count
		_emit(builder, outer[index], Color(0.82, 1.0, 0.76, 0.0), world_origin, texture_size)
		_emit(builder, inner[index], tint, world_origin, texture_size)
		_emit(builder, inner[following], tint, world_origin, texture_size)
		_emit(builder, outer[index], Color(0.82, 1.0, 0.76, 0.0), world_origin, texture_size)
		_emit(builder, inner[following], tint, world_origin, texture_size)
		_emit(builder, outer[following], Color(0.82, 1.0, 0.76, 0.0), world_origin, texture_size)
	return builder.commit()


static func _emit(builder: SurfaceTool, at: Vector2, tint: Color, world_origin: Vector2, texture_size: Vector2) -> void:
	builder.set_color(tint)
	builder.set_uv((world_origin + at) / texture_size)
	builder.add_vertex(Vector3(at.x, at.y, 0.0))
