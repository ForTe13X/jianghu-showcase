@tool
extends MeshInstance2D
## Candidate-only alpha edge around the unchanged PixelLab Temple painting.

const SOURCE := preload("res://labs/skeleton_lab/assets/encounter_tiles/ruined_temple_wilderness_688x384.png")
const ART_SIZE := Vector2(688, 384)
const CELL := 8
const FEATHER := 14.0

# Native source-image coordinates. The roofline, side buildings, terrace and
# 160px stair opening remain inside the contour; distant sky is discarded.
var _outline := PackedVector2Array([
	Vector2(0, 151), Vector2(27, 129), Vector2(63, 97),
	Vector2(98, 62), Vector2(126, 81), Vector2(153, 105),
	Vector2(181, 100), Vector2(201, 65), Vector2(224, 67),
	Vector2(245, 52), Vector2(252, 12), Vector2(266, 8),
	Vector2(284, 24), Vector2(371, 24), Vector2(410, 9),
	Vector2(427, 14), Vector2(442, 47), Vector2(475, 64),
	Vector2(505, 84), Vector2(530, 100), Vector2(558, 66),
	Vector2(584, 72), Vector2(619, 107), Vector2(658, 138),
	Vector2(688, 158), Vector2(688, 309), Vector2(656, 325),
	Vector2(611, 340), Vector2(565, 353), Vector2(525, 347),
	Vector2(468, 344), Vector2(424, 342), Vector2(400, 375),
	Vector2(295, 375), Vector2(263, 342), Vector2(216, 342),
	Vector2(166, 353), Vector2(126, 348), Vector2(79, 337),
	Vector2(32, 330), Vector2(0, 309),
])


func _ready() -> void:
	texture = SOURCE
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	if mesh == null:
		mesh = _build_mesh()


func _build_mesh() -> ArrayMesh:
	var builder := SurfaceTool.new()
	builder.begin(Mesh.PRIMITIVE_TRIANGLES)
	for y in range(0, int(ART_SIZE.y), CELL):
		for x in range(0, int(ART_SIZE.x), CELL):
			if not _include_cell(Vector2(x + CELL / 2.0, y + CELL / 2.0)):
				continue
			var a := Vector2(x, y)
			var b := Vector2(x + CELL, y)
			var c := Vector2(x + CELL, y + CELL)
			var d := Vector2(x, y + CELL)
			if maxf(maxf(_opacity(a), _opacity(b)), maxf(_opacity(c), _opacity(d))) <= 0.0:
				continue
			_emit(builder, a)
			_emit(builder, b)
			_emit(builder, c)
			_emit(builder, a)
			_emit(builder, c)
			_emit(builder, d)
	return builder.commit() as ArrayMesh


func _include_cell(_center: Vector2) -> bool:
	return true


func _opacity(point: Vector2) -> float:
	if not Geometry2D.is_point_in_polygon(point, _outline):
		return 0.0
	var nearest := INF
	for index in _outline.size():
		var a := _outline[index]
		var b := _outline[(index + 1) % _outline.size()]
		nearest = minf(nearest, point.distance_to(Geometry2D.get_closest_point_to_segment(point, a, b)))
	return smoothstep(0.0, FEATHER, nearest)


func _emit(builder: SurfaceTool, point: Vector2) -> void:
	builder.set_color(Color(1, 1, 1, _opacity(point)))
	builder.set_uv(point / ART_SIZE)
	builder.add_vertex(Vector3(point.x, point.y, 0))
