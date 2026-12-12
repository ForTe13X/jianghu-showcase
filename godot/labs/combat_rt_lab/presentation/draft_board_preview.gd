class_name RtDraftBoardPreview
extends Control
## Read-only positional inset for the opt-in causeway draft presentation.

var _width := 0
var _height := 0
var _terrain: Array = []
var _markers: Array[Dictionary] = []
var _square_cells := false


func _ready() -> void:
	custom_minimum_size.y = 92 if _square_cells else 27
	mouse_filter = Control.MOUSE_FILTER_PASS


func set_square_cells(enabled: bool) -> void:
	if _square_cells == enabled:
		return
	_square_cells = enabled
	custom_minimum_size.y = 92 if enabled else 27
	queue_redraw()


func present_snapshot(board: Dictionary, actors: Dictionary) -> void:
	_width = int(board.get("width", 0))
	_height = int(board.get("height", 0))
	_terrain = (board.get("terrain", []) as Array).duplicate()
	_markers.clear()
	for actor_id in actors.keys():
		var actor: Dictionary = actors[actor_id]
		if bool(actor.get("is_escaped", false)):
			continue
		_markers.append({
			"x": int(actor.get("cell_x", -1)), "y": int(actor.get("cell_y", -1)),
			"side": String(actor.get("side", "")),
			"down": bool(actor.get("is_downed", false)),
		})
	queue_redraw()


func _draw() -> void:
	if _width <= 0 or _height <= 0 or _terrain.size() < _height:
		return
	const TILE_W := 18.0
	var tile_h := 18.0 if _square_cells else 5.0
	var origin_y := (size.y - float(_height) * tile_h) * 0.5 if _square_cells else 1.0
	var origin := Vector2((size.x - float(_width) * TILE_W) * 0.5, origin_y)
	draw_rect(Rect2(origin - Vector2.ONE, Vector2(_width * TILE_W + 2.0,
		_height * tile_h + 2.0)), Color("#927b52"), false, 1.0)
	for y in range(_height):
		var row := String(_terrain[y])
		for x in range(mini(_width, row.length())):
			var blocked := row[x] == "#"
			var tile_color := Color("#866d4f") if blocked else Color("#334b46")
			if not blocked and (x + y) % 2 == 0:
				tile_color = Color("#3d5750")
			var tile_position := origin + Vector2(float(x) * TILE_W, float(y) * tile_h)
			draw_rect(Rect2(tile_position, Vector2(TILE_W - 1.0, tile_h - 1.0)), tile_color)
	for marker in _markers:
		var x := int(marker["x"])
		var y := int(marker["y"])
		if x < 0 or y < 0 or x >= _width or y >= _height:
			continue
		var center := origin + Vector2((float(x) + 0.5) * TILE_W,
			(float(y) + 0.5) * tile_h)
		var color := Color("#8be2cc") if marker["side"] == "player" else Color("#e9a476")
		if bool(marker["down"]):
			color = Color("#77736c")
		var marker_size := Vector2(8.0, 8.0) if _square_cells else Vector2(6.0, 2.0)
		var marker_position := center - marker_size * 0.5
		draw_rect(Rect2(marker_position - Vector2.ONE, marker_size + Vector2.ONE * 2.0),
			Color("#13211e"))
		draw_rect(Rect2(marker_position, marker_size), color)
