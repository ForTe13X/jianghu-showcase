@tool
extends MeshInstance2D
## PixelLab 32px Wang terrain drawn by exact metadata corner bits.

const ATLAS: Texture2D = preload("res://docs/design/art_trials/escort_v1_macro/escort_flat_soil_grass_wang32.png")
const LANDSCAPE = preload("res://docs/design/art_trials/escort_v1_macro/escort_landscape_v4.gd")
const TERRAIN = preload("res://docs/design/art_trials/escort_v1_macro/escort_terrain_v1.gd")
const META_PATH := "res://docs/design/art_trials/escort_v1_macro/escort_flat_soil_grass_wang32.json"
const CELL := 32
const WIDTH := 64
const HEIGHT := 36


func _ready() -> void:
	texture = ATLAS
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	z_index = -11
	mesh = _build_mesh()


func _build_mesh() -> ArrayMesh:
	var metadata: Variant = JSON.parse_string(FileAccess.get_file_as_string(META_PATH))
	if not metadata is Dictionary:
		push_error("Escort Wang metadata could not be parsed")
		return ArrayMesh.new()
	var rectangles := {}
	for entry: Dictionary in metadata["tileset_data"]["tiles"]:
		var corners: Dictionary = entry["corners"]
		var mask := int(corners["NW"] == "upper")
		mask |= int(corners["NE"] == "upper") << 1
		mask |= int(corners["SW"] == "upper") << 2
		mask |= int(corners["SE"] == "upper") << 3
		var box: Dictionary = entry["bounding_box"]
		rectangles[mask] = Rect2(float(box["x"]), float(box["y"]), CELL, CELL)
	if rectangles.size() != 16:
		push_error("Escort Wang metadata lacks a 16-corner lookup")
		return ArrayMesh.new()
	var south: Curve2D = TERRAIN.south_curve()
	var west: Curve2D = LANDSCAPE.west_route()
	var east: Curve2D = LANDSCAPE.east_route()
	var corner_grid := PackedByteArray()
	corner_grid.resize((WIDTH + 1) * (HEIGHT + 1))
	for row in HEIGHT + 1:
		for col in WIDTH + 1:
			corner_grid[row * (WIDTH + 1) + col] = int(_is_grass(Vector2(col * CELL, row * CELL), south, west, east))
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for row in HEIGHT:
		for col in WIDTH:
			var nw := int(corner_grid[row * (WIDTH + 1) + col])
			var ne := int(corner_grid[row * (WIDTH + 1) + col + 1])
			var sw := int(corner_grid[(row + 1) * (WIDTH + 1) + col])
			var se := int(corner_grid[(row + 1) * (WIDTH + 1) + col + 1])
			var mask := nw | (ne << 1) | (sw << 2) | (se << 3)
			var box: Rect2 = rectangles[mask]
			var x := float(col * CELL)
			var y := float(row * CELL)
			var left := (box.position.x + 0.5) / 128.0
			var top := (box.position.y + 0.5) / 128.0
			var right := (box.end.x - 0.5) / 128.0
			var bottom := (box.end.y - 0.5) / 128.0
			_emit(builder, Vector2(x, y), Vector2(left, top))
			_emit(builder, Vector2(x + CELL, y), Vector2(right, top))
			_emit(builder, Vector2(x + CELL, y + CELL), Vector2(right, bottom))
			_emit(builder, Vector2(x, y), Vector2(left, top))
			_emit(builder, Vector2(x + CELL, y + CELL), Vector2(right, bottom))
			_emit(builder, Vector2(x, y + CELL), Vector2(left, bottom))
	return builder.commit()


func _is_grass(point: Vector2, south: Curve2D, west: Curve2D, east: Curve2D) -> bool:
	var ripple := 6.0 * sin(point.x * 0.041 + point.y * 0.013)
	var road_distance := minf(point.distance_to(south.get_closest_point(point)),
		minf(point.distance_to(west.get_closest_point(point)), point.distance_to(east.get_closest_point(point))))
	if road_distance < 48.0 + ripple:
		return false
	# Packed yard is a separate approved painting. Soil under it avoids a green edge
	# showing through its candidate-only feather shader.
	if point.x >= 654 and point.x <= 1394 and point.y >= 352 and point.y <= 786:
		return false
	# Break the grass cover into field edges without adding colliders or props.
	var fallow := sin(point.x * 0.009 + sin(point.y * 0.006) * 1.2) \
		+ cos(point.y * 0.011 - point.x * 0.003)
	return fallow < 1.12


func _emit(builder: SurfaceTool, point: Vector2, uv: Vector2) -> void:
	builder.set_color(Color.WHITE)
	builder.set_uv(uv)
	builder.add_vertex(Vector3(point.x, point.y, 0))
