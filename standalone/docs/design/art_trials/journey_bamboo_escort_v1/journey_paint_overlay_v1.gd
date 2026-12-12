extends Control
## Opt-in, presentation-only Journey map overlay. The normal Journey scene,
## travel offer, signals and Main-owned transaction are untouched.

const CANDIDATE: Texture2D = preload("res://docs/design/art_trials/journey_bamboo_escort_v1/journey_bamboo_escort_608x208_v1.png")
const CARAVAN: Texture2D = preload("res://labs/skeleton_lab/assets/world_map/qinghe_caravan_32.png")
const BAMBOO_TILE := "tile.qinghe.bamboo_road"
const ESCORT_TILE := "tile.qinghe.abandoned_escort"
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
	if source == BAMBOO_TILE and target == ESCORT_TILE:
		return 1
	if source == ESCORT_TILE and target == BAMBOO_TILE:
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
	if direction != 0:
		var road_cell := Vector2i(cell.x, clampi(cell.y, 5, 7))
		if road_cell != cell:
			_screen.set("_caravan_cell", road_cell)
			_screen.queue_redraw()
			cell = road_cell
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
	# The road trends about 16 native pixels downward from Bamboo to Escort;
	# place the separate caravan on its painted center without changing input.
	var progress := clampf((float(cell.x) - 4.0) / 32.0, 0.0, 1.0)
	var bend := progress * progress * (3.0 - 2.0 * progress)
	var rise := 16.0 * (bend if _last_direction == 1 else 1.0 - bend)
	var road_offset := Vector2(0, rise)
	var caravan_pos := Vector2(cell * CELL) - Vector2(8, 14) + road_offset
	draw_circle(Vector2(cell * CELL) + Vector2(8, 13) + road_offset, 8.0,
		Color(0.08, 0.06, 0.03, 0.30))
	draw_texture_rect(CARAVAN, Rect2(caravan_pos, Vector2(32, 32)), false)
