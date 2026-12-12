@tool
extends MeshInstance2D
## Deterministic PixelLab Wang ground for the opt-in burial macro trial.
## One corner field owns the map; route ribbons and canonical interactions are separate.

const ATLAS: Texture2D = preload("res://docs/design/art_trials/burial_v1_macro/burial_soil_grass_wang32.png")
const META_PATH := "res://docs/design/art_trials/burial_v1_macro/burial_soil_grass_wang32.json"
const ROUTES = preload("res://docs/design/art_trials/burial_v1_macro/burial_route_network_v1.gd")
const CELL := 32
const WIDTH := 64
const HEIGHT := 36
@export var west_extension_ownership := false


func _ready() -> void:
	texture = ATLAS
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	z_index = -11
	mesh = _build_mesh()


func _build_mesh() -> ArrayMesh:
	var metadata: Variant = JSON.parse_string(FileAccess.get_file_as_string(META_PATH))
	if not metadata is Dictionary:
		push_error("Burial Wang metadata could not be parsed")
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
		push_error("Burial Wang metadata lacks a complete 16-corner lookup")
		return ArrayMesh.new()
	var routes: Array[Curve2D] = [ROUTES.south_route(), ROUTES.west_route(),
		ROUTES.drainage_route(), ROUTES.east_route()]
	var noise := FastNoiseLite.new()
	noise.seed = 240929
	noise.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	noise.frequency = 0.0038
	noise.fractal_type = FastNoiseLite.FRACTAL_FBM
	noise.fractal_octaves = 3
	var corner_grid := PackedByteArray()
	corner_grid.resize((WIDTH + 1) * (HEIGHT + 1))
	for row in HEIGHT + 1:
		for col in WIDTH + 1:
			corner_grid[row * (WIDTH + 1) + col] = int(_is_grass(
				Vector2(col * CELL, row * CELL), routes, noise))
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


func _is_grass(point: Vector2, routes: Array[Curve2D], noise: FastNoiseLite) -> bool:
	var route_distance := INF
	for route in routes:
		route_distance = minf(route_distance, point.distance_to(route.get_closest_point(point)))
	if route_distance < 54.0 + 12.0 * noise.get_noise_2d(point.x + 519.0, point.y):
		return false
	var grave_edge := point.distance_to(point.clamp(Vector2(680, 384), Vector2(1368, 768)))
	if grave_edge < 42.0 + 23.0 * noise.get_noise_2d(point.x, point.y + 871.0):
		return false
	if west_extension_ownership:
		var west_edge := point.distance_to(point.clamp(Vector2(408, 384), Vector2(920, 1088)))
		if west_edge < 64.0 + 28.0 * noise.get_noise_2d(point.x + 461.0, point.y + 199.0):
			return false
	var broad := noise.get_noise_2d(point.x, point.y)
	var detail := noise.get_noise_2d(point.x * 2.1 + 183.0, point.y * 2.1 - 475.0)
	return broad + detail * 0.28 > -0.28


func _emit(builder: SurfaceTool, point: Vector2, uv: Vector2) -> void:
	builder.set_color(Color.WHITE)
	builder.set_uv(uv)
	builder.add_vertex(Vector3(point.x, point.y, 0))
