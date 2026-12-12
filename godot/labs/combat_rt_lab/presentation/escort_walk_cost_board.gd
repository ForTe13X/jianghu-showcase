extends "res://labs/combat_rt_lab/presentation/escort_accounts_board.gd"
## M1 surfaces and one adjacent-step cue, over the existing room projection/art.

var walk_board: Dictionary = {}
var walk_context: Dictionary = {}
var walk_duration_label_visible := true


func present_walk_context(board: Dictionary, context: Dictionary) -> void:
	walk_board = board
	walk_context = context.duplicate(true)
	queue_redraw()


func surface_kind(cell: Vector2i) -> String:
	for entry: Dictionary in walk_board.get("tile_metadata", {}).get("walk_costs_bp", []):
		if entry.get("cell", []) == [cell.x, cell.y]:
			return "stone" if int(entry.get("cost_bp", 10000)) == 8000 else "mud" \
				if int(entry.get("cost_bp", 10000)) == 18000 else "wood"
	return "wood"


func _draw() -> void:
	_room_phase_labels.clear()
	draw_rect(Rect2(Vector2.ZERO, size), Color("#161b1b"))
	if board_width <= 0 or terrain_rows.size() != board_height:
		return
	var g := _room_geometry()
	var w := float(g["half_width"])
	var h := float(g["half_height"])
	var floor_outline := PackedVector2Array([_room_center(Vector2(-1, -1)),
		_room_center(Vector2(board_width, -1)), _room_center(Vector2(board_width, board_height)),
		_room_center(Vector2(-1, board_height))])
	draw_colored_polygon(floor_outline, Color("#0b1012"))
	for y: int in range(board_height):
		for x: int in range(board_width):
			var cell := Vector2i(x, y)
			var center := _room_center(Vector2(cell))
			var polygon := _diamond(center)
			var blocked := terrain_rows[y].substr(x, 1) == "#"
			var shade := posmod(x * 7 + y * 11, 5)
			var surface := surface_kind(cell)
			var tint := Color("#625044").lightened(float(shade) * 0.018)
			if surface == "stone":
				tint = Color("#858173").lightened(float(shade) * 0.008)
			elif surface == "mud":
				tint = Color("#504132").lightened(float(shade) * 0.012)
			elif x >= 10:
				tint = Color("#594b40").lightened(float(shade) * 0.012)
			draw_colored_polygon(polygon, Color("#403a32") if blocked else tint)
			if not blocked:
				if surface == "wood":
					_draw_floor_texture(center, w, h, shade)
				else:
					_draw_surface_detail(center, w, h, surface, shade)
				_outline(polygon, Color("#c0b29675"), 0.7)
			else:
				_outline(polygon, Color("#8474577a"), 0.8)
	_draw_walk_cue()
	_draw_threat_cells()
	_draw_accounts_decor()
	_draw_wall_connections()
	var items: Array[Dictionary] = []
	for y: int in range(board_height):
		for x: int in range(board_width):
			if terrain_rows[y].substr(x, 1) == "#" \
					and (PILLARS.has(Vector2i(x, y)) or CARGO.has(Vector2i(x, y))):
				items.append({"kind": "solid", "cell": Vector2i(x, y), "depth": x + y})
	for actor: Dictionary in actor_facts:
		var cell: Array = actor.get("cell", [0, 0])
		items.append({"kind": "actor", "fact": actor,
			"depth": float(cell[0]) + float(cell[1]) + 0.25})
	items.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return float(a["depth"]) < float(b["depth"]))
	for item: Dictionary in items:
		if item["kind"] == "solid":
			_draw_solid(item["cell"])
		else:
			_draw_room_actor(item["fact"])
	_draw_projectiles()
	_draw_room_impacts()
	_draw_phase_labels()
	_draw_orientation()


func _draw_surface_detail(center: Vector2, w: float, h: float, surface: String, shade: int) -> void:
	if orthogonal_projection:
		_draw_orthogonal_tile("stone_floor" if surface == "stone" else "mud_floor", center, shade)
		return
	if surface == "stone":
		# Worn stone seams, entirely flat; no height or route promise is inferred.
		draw_line(center + Vector2(-w * 0.60, -h * 0.20),
			center + Vector2(w * 0.50, h * 0.30), Color("#c2bba33d"), 1)
		draw_line(center + Vector2(w * 0.10, -h * 0.65),
			center + Vector2(w * 0.24, h * 0.12), Color("#4c4b414f"), 0.8)
		return
	# Small umber puddles and short reflections read as wet earth, not deep water.
	var offset := float(shade - 2) * w * 0.035
	var puddle := PackedVector2Array([center + Vector2(-w * 0.42 + offset, -h * 0.03),
		center + Vector2(-w * 0.18 + offset, -h * 0.25),
		center + Vector2(w * 0.31 + offset, h * 0.02),
		center + Vector2(w * 0.18 + offset, h * 0.25),
		center + Vector2(-w * 0.16 + offset, h * 0.18)])
	draw_colored_polygon(puddle, Color("#292e2cb0"))
	draw_line(center + Vector2(-w * 0.22 + offset, -h * 0.02),
		center + Vector2(w * 0.07 + offset, h * 0.03), Color("#c6bfa160"), 1)
	for index: int in range(3):
		var point := center + Vector2(w * (float(index) * 0.19 - 0.12), h * 0.45)
		draw_line(point, point + Vector2(w * 0.08, h * 0.04), Color("#32291f99"), 1.5)


func _draw_walk_cue() -> void:
	if not bool(walk_context.get("visible", false)):
		return
	var from: Array = walk_context.get("from_cell", [])
	var to: Array = walk_context.get("to_cell", [])
	if from.size() != 2 or to.size() != 2 or int(to[0]) < 0 or int(to[1]) < 0 \
			or int(to[0]) >= board_width or int(to[1]) >= board_height:
		return
	var source := _room_center(Vector2(from[0], from[1]))
	var target := _room_center(Vector2(to[0], to[1]))
	var legal := bool(walk_context.get("legal", false))
	var tint := Color("#dfb764") if legal else Color("#b77b62")
	var target_shape := _diamond(target, 3.0)
	if legal:
		_outline(target_shape, tint, 1.6)
		var heading := (target - source).normalized()
		var tip := target - heading * 7.0
		draw_line(source + heading * 7.0, tip, tint, 1.3, true)
		var side := Vector2(-heading.y, heading.x)
		draw_line(tip, tip - heading * 5 + side * 3, tint, 1.3, true)
		draw_line(tip, tip - heading * 5 - side * 3, tint, 1.3, true)
	else:
		_outline(target_shape, tint.darkened(0.25), 1.0)
		draw_line(target + Vector2(-3, -3), target + Vector2(3, 3), tint, 1)
		draw_line(target + Vector2(-3, 3), target + Vector2(3, -3), tint, 1)
	if not legal or not walk_duration_label_visible:
		return
	var label := "%d刻" % int(walk_context.get("duration", 0))
	if bool(walk_context.get("accepted", false)):
		label = "余%d刻" % int(walk_context.get("remaining", 0))
	var point := target + Vector2(-18, 17)
	draw_rect(Rect2(point + Vector2(-3, -11), Vector2(50, 15)), Color("#1b211ce6"))
	draw_string(ROOM_FONT, point, label, HORIZONTAL_ALIGNMENT_LEFT, -1, 10, tint)
