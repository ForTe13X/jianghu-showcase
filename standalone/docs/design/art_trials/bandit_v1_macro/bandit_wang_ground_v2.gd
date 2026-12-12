@tool
extends MeshInstance2D
## Opt-in 64px PixelLab corner terrain. Route topology only; no collision or state.

const ATLAS: Texture2D = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_foothill_wang64.png")
const ROUTES = preload("res://docs/design/art_trials/bandit_v1_macro/bandit_route_network_v1.gd")
const CELL := 64
const COLS := 32
const ROWS := 18


func _ready() -> void:
	texture = ATLAS
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	z_index = -10
	mesh = _build_mesh()


func _build_mesh() -> ArrayMesh:
	var south: Curve2D = ROUTES.south_route()
	var west: Curve2D = ROUTES.west_route()
	var east: Curve2D = ROUTES.east_route()
	var vertices := PackedByteArray()
	vertices.resize((COLS + 1) * (ROWS + 1))
	for row in ROWS + 1:
		for col in COLS + 1:
			vertices[row * (COLS + 1) + col] = int(_is_forest(Vector2(col * CELL, row * CELL), south, west, east))
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for row in ROWS:
		for col in COLS:
			var nw := int(vertices[row * (COLS + 1) + col])
			var ne := int(vertices[row * (COLS + 1) + col + 1])
			var sw := int(vertices[(row + 1) * (COLS + 1) + col])
			var se := int(vertices[(row + 1) * (COLS + 1) + col + 1])
			var mask := nw | (ne << 1) | (sw << 2) | (se << 3)
			var uv_col := mask % 4
			var uv_row := mask / 4
			var left := (uv_col * CELL + 0.5) / 256.0
			var top := (uv_row * CELL + 0.5) / 256.0
			var right := ((uv_col + 1) * CELL - 0.5) / 256.0
			var bottom := ((uv_row + 1) * CELL - 0.5) / 256.0
			var x := float(col * CELL)
			var y := float(row * CELL)
			_emit(builder, Vector2(x, y), Vector2(left, top))
			_emit(builder, Vector2(x + CELL, y), Vector2(right, top))
			_emit(builder, Vector2(x + CELL, y + CELL), Vector2(right, bottom))
			_emit(builder, Vector2(x, y), Vector2(left, top))
			_emit(builder, Vector2(x + CELL, y + CELL), Vector2(right, bottom))
			_emit(builder, Vector2(x, y + CELL), Vector2(left, bottom))
	return builder.commit()


func _is_forest(point: Vector2, south: Curve2D, west: Curve2D, east: Curve2D) -> bool:
	var road_distance := minf(point.distance_to(south.get_closest_point(point)),
		minf(point.distance_to(west.get_closest_point(point)), point.distance_to(east.get_closest_point(point))))
	var width_change := 9.0 * sin(point.x * 0.008 + point.y * 0.013)
	if road_distance < 74.0 + width_change:
		return false
	# A softened apron under the south gate. The camp image still needs its own
	# bounded contextual outpaint; this terrain cannot conceal the north/side cut.
	var apron := Vector2((point.x - 1024.0) / 370.0, (point.y - 670.0) / 160.0)
	if apron.length_squared() < 1.0:
		return false
	return true


func _emit(builder: SurfaceTool, point: Vector2, uv: Vector2) -> void:
	builder.set_color(Color.WHITE)
	builder.set_uv(uv)
	builder.add_vertex(Vector3(point.x, point.y, 0))
