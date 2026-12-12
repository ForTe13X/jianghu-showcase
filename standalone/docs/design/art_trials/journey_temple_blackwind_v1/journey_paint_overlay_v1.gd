extends Control
## Opt-in Journey presentation for the disclosed Temple/Blackwind pair.
## The parent Journey screen and Main retain all travel and save authority.

const CANDIDATE: Texture2D = preload("res://docs/design/art_trials/journey_temple_blackwind_v1/journey_temple_blackwind_nearest_608x208_v2.png")
const CARAVAN: Texture2D = preload("res://labs/skeleton_lab/assets/world_map/qinghe_caravan_32.png")
const TEMPLE_TILE := "tile.qinghe.ruined_temple"
const BLACKWIND_TILE := "tile.qinghe.blackwind_foothill"
const MAP_RECT := Rect2(16, 72, 608, 208)
const CELL := 16

var _screen: SkeletonJourneyScreen
var _last_cell := Vector2i(-1, -1)
var _last_direction := 0


static func art_direction(context: Dictionary) -> int:
	if context.is_empty() or bool(context.get("target_redacted", true)):
		return 0
	var source := String(context.get("source_id", ""))
	var target := String(context.get("target_id", ""))
	if source == TEMPLE_TILE and target == BLACKWIND_TILE:
		return 1
	if source == BLACKWIND_TILE and target == TEMPLE_TILE:
		return -1
	return 0


func _ready() -> void:
	_screen = get_parent() as SkeletonJourneyScreen
	position = MAP_RECT.position
	size = MAP_RECT.size
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	if _screen == null:
		visible = false
		return
	_last_direction = art_direction(_screen.journey_context())
	visible = _last_direction != 0
	queue_redraw()


func _process(_delta: float) -> void:
	if _screen == null:
		return
	var direction := art_direction(_screen.journey_context())
	if direction != _last_direction:
		_last_direction = direction
		visible = direction != 0
		queue_redraw()
	var cell: Vector2i = _screen.get("_caravan_cell")
	if cell != _last_cell:
		_last_cell = cell
		queue_redraw()


func _draw() -> void:
	if _screen == null or _last_direction == 0:
		return
	if _last_direction == 1:
		draw_texture_rect(CANDIDATE, Rect2(Vector2.ZERO, MAP_RECT.size), false)
	else:
		draw_set_transform(Vector2(MAP_RECT.size.x, 0), 0.0, Vector2(-1, 1))
		draw_texture_rect(CANDIDATE, Rect2(Vector2.ZERO, MAP_RECT.size), false)
		draw_set_transform(Vector2.ZERO)
	var cell: Vector2i = _screen.get("_caravan_cell")
	var canvas_x := float(cell.x * CELL)
	var source_x := canvas_x if _last_direction == 1 else MAP_RECT.size.x - canvas_x
	var road_y := _road_center_y(source_x)
	var lane_y := float(cell.y - 6) * 4.0
	var caravan_pos := Vector2(canvas_x - 8.0, road_y - 16.0 + lane_y)
	draw_circle(Vector2(canvas_x + 8.0, road_y + 13.0 + lane_y), 8.0,
		Color(0.08, 0.06, 0.03, 0.30))
	draw_texture_rect(CARAVAN, Rect2(caravan_pos, Vector2(32, 32)), false)


## Three cubic Bézier road segments follow the image's broad S curve.
static func _road_center_y(x: float) -> float:
	if x <= 140.0:
		return _cubic(100.0, 100.0, 116.0, 116.0, clampf((x - 64.0) / 76.0, 0.0, 1.0))
	if x <= 390.0:
		return _cubic(116.0, 135.0, 86.0, 92.0, clampf((x - 140.0) / 250.0, 0.0, 1.0))
	return _cubic(92.0, 88.0, 120.0, 102.0, clampf((x - 390.0) / 186.0, 0.0, 1.0))


static func _cubic(a: float, b: float, c: float, d: float, t: float) -> float:
	var inverse := 1.0 - t
	return inverse * inverse * inverse * a + 3.0 * inverse * inverse * t * b \
		+ 3.0 * inverse * t * t * c + t * t * t * d
