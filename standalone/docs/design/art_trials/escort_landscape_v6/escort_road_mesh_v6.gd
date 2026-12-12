@tool
extends Node2D
## Visual-only, bounded geometry for the existing V3 alpha-unioned road art.

const UNDERCOAT: Texture2D = preload("res://docs/design/art_trials/escort_roof_mask_v3/escort_road_undercoat_v3.png")
const CORE: Texture2D = preload("res://docs/design/art_trials/escort_roof_mask_v3/escort_road_core_v3.png")
const GEOMETRY_PATH := "res://docs/design/art_trials/escort_landscape_v6/road_mesh_geometry_v6.json"
const WORLD_SIZE := Vector2(2048.0, 1152.0)


func _ready() -> void:
	if get_node_or_null("Undercoat") != null:
		return
	var data: Variant = JSON.parse_string(FileAccess.get_file_as_string(GEOMETRY_PATH))
	if not data is Dictionary or not data.has("polygons"):
		push_error("Escort V6 road geometry is missing or invalid")
		return
	_add_layer("Undercoat", UNDERCOAT, -10, data["polygons"]["undercoat"])
	_add_layer("Core", CORE, -9, data["polygons"]["core"])


func _add_layer(layer_name: String, source: Texture2D, order: int, raw_points: Array) -> void:
	var polygon := PackedVector2Array()
	for point: Array in raw_points:
		polygon.append(Vector2(float(point[0]), float(point[1])))
	var triangles := Geometry2D.triangulate_polygon(polygon)
	if triangles.is_empty():
		push_error("Escort V6 road triangulation failed for " + layer_name)
		return
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for index: int in triangles:
		var vertex: Vector2 = polygon[index]
		builder.set_uv(vertex / WORLD_SIZE)
		builder.add_vertex(Vector3(vertex.x, vertex.y, 0.0))
	var surface := MeshInstance2D.new()
	surface.name = layer_name
	surface.mesh = builder.commit()
	surface.texture = source
	surface.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	surface.z_index = order
	add_child(surface)
	if Engine.is_editor_hint():
		surface.owner = self
