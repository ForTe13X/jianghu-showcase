extends RtBoardCanvas
## Detached room projection. Geometry, contacts and actor facts come from the session.

const ASSET_ROOT := "res://labs/combat_rt_lab/assets/escort_accounts_hall_v1/"
const SPRITE_ROOT := "res://labs/skeleton_lab/assets/sprites/"
const ROOM_FONT = UI.BODY_FONT
const PILLARS := [Vector2i(3, 3), Vector2i(6, 5)]
const CARGO := [Vector2i(5, 1), Vector2i(6, 1)]
const ORTHOGONAL_ASSET_ROOT := "res://labs/combat_rt_lab/assets/escort_orthogonal_v1/"
@export var orthogonal_projection := false
@export var orthogonal_depth_projection := false
var _room_textures: Dictionary = {}
var _orthogonal_textures: Dictionary = {}
var _room_events: Array[Dictionary] = []
var _room_phase_labels: Array[Dictionary] = []


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	resized.connect(queue_redraw)
	for name: String in ["wood_floor", "stone_floor", "mud_floor", "pillar", "cargo", "ledger_desk",
			"drain_void", "stairs_x_up", "icon_blade", "icon_palm", "icon_needle", "icon_lightness"]:
		var path := ORTHOGONAL_ASSET_ROOT + name + ".png"
		if ResourceLoader.exists(path):
			_orthogonal_textures[name] = load(path)
	for name: String in ["wood_floor", "wall_block", "pillar", "cargo", "ledger_desk", "lantern"]:
		var path := ASSET_ROOT + name + ".png"
		if ResourceLoader.exists(path):
			_room_textures[name] = load(path)
	for identity: String in ["chen_yu", "escort_looter", "escort_chain"]:
		for pose: String in ["", "_attack", "_hit", "_down"]:
			var key := identity + pose
			var path := SPRITE_ROOT + key + ".png"
			if ResourceLoader.exists(path):
				_room_textures[key] = load(path)


func present_room_events(events: Array) -> void:
	for value: Variant in events:
		var fact: Dictionary = value
		if String(fact.get("kind", "")) in ["hit", "blocked", "countered", "hard_cc_started"]:
			var mark := fact.duplicate(true)
			mark["visible_until_tick"] = combat_tick + 24
			_room_events.append(mark)
	queue_redraw()


func _room_geometry() -> Dictionary:
	if orthogonal_projection:
		var display_scale := maxf(0.5, size.x / 640.0)
		# The square room lives between the compact side plaques and footer.
		# Floors at different heights share this same cardinal ground basis.
		var safe := Rect2(Vector2(152, 84) * display_scale,
			Vector2(maxf(14, size.x - 304 * display_scale), maxf(10, size.y - 120 * display_scale)))
		var cell_size := floorf(minf(safe.size.x / maxi(1, board_width), safe.size.y / maxi(1, board_height)))
		cell_size = maxf(2, cell_size)
		var board_size := Vector2(board_width, board_height) * cell_size
		var top_left := safe.position + (safe.size - board_size) * 0.5
		return {"half_width": cell_size * 0.5, "half_height": cell_size * 0.5,
			"origin": top_left, "cell_size": cell_size, "board_rect": Rect2(top_left, board_size),
			"play_safe_rect": safe, "mode": "orthogonal", "height_projection": "top_down"}
	var display_scale := maxf(0.5, size.x / 1280.0)
	var half_width := minf(size.x / 25.4, (size.y - 122.0 * display_scale) / 13.0)
	half_width = maxf(8.0, half_width)
	var half_height := half_width * 0.5
	var board_size := Vector2((board_width + board_height) * half_width,
		(board_width + board_height) * half_height)
	var top_left := Vector2((size.x - board_size.x) * 0.5,
		maxf(72.0 * display_scale, (size.y - board_size.y) * 0.5 + 25.0 * display_scale))
	return {"half_width": half_width, "half_height": half_height,
		"origin": top_left + Vector2(board_height * half_width, 0)}


func _room_center(cell: Vector2) -> Vector2:
	return _room_flat_center(cell)


func _room_flat_center(cell: Vector2) -> Vector2:
	var g := _room_geometry()
	if orthogonal_projection:
		return g["origin"] + (cell + Vector2.ONE * 0.5) * Vector2(
			float(g["cell_size"]), float(g.get("cell_depth", g["cell_size"])))
	return g["origin"] + Vector2((cell.x - cell.y) * float(g["half_width"]),
		(cell.x + cell.y + 1.0) * float(g["half_height"]))


func board_projection_geometry() -> Dictionary:
	var geometry := _room_geometry().duplicate(true)
	if not orthogonal_projection:
		geometry["mode"] = "isometric"
		geometry["height_projection"] = "absolute_z"
		geometry["cell_size"] = float(geometry["half_width"]) * 2.0
	return geometry


func board_cell_polygon(cell: Vector2i, inset: float = 0.0) -> PackedVector2Array:
	return _diamond(_room_center(Vector2(cell)), inset)


func board_direction_screen(direction: Vector2) -> Vector2:
	if orthogonal_depth_projection:
		return (direction * Vector2(1.0, 0.75)).normalized()
	return direction.normalized() if orthogonal_projection else \
		Vector2(direction.x - direction.y, (direction.x + direction.y) * 0.5).normalized()


func _diamond(center: Vector2, inset: float = 0.0) -> PackedVector2Array:
	var g := _room_geometry()
	var w := float(g["half_width"]) - inset
	if orthogonal_projection:
		var depth := float(g["half_height"]) - inset if orthogonal_depth_projection else w
		return PackedVector2Array([center + Vector2(-w, -depth), center + Vector2(w, -depth),
			center + Vector2(w, depth), center + Vector2(-w, depth)])
	var h := float(g["half_height"]) - inset * 0.5
	return PackedVector2Array([center + Vector2(0, -h), center + Vector2(w, 0),
		center + Vector2(0, h), center + Vector2(-w, 0)])


func _outline(points: PackedVector2Array, color: Color, width: float = 1.0) -> void:
	for edge: int in range(points.size()):
		draw_line(points[edge], points[(edge + 1) % points.size()], color, width, true)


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
	# Static ground first; the grid remains readable on every authored open surface.
	for y: int in range(board_height):
		for x: int in range(board_width):
			var cell := Vector2i(x, y)
			var center := _room_center(Vector2(cell))
			var blocked := terrain_rows[y].substr(x, 1) == "#"
			var polygon := _diamond(center)
			var shade := posmod(x * 7 + y * 11, 5)
			var wood := Color("#625044").lightened(float(shade) * 0.018)
			if x <= 1 and y in [6, 7]:
				wood = Color("#48453a")
			elif x <= 3 and y in [6, 7]:
				wood = Color("#817c6e")
			elif x >= 10:
				wood = Color("#594b40").lightened(float(shade) * 0.012)
			draw_colored_polygon(polygon, Color("#403a32") if blocked else wood)
			if not blocked:
				if x > 3 or y not in [6, 7]:
					_draw_floor_texture(center, w, h, shade)
				else:
					draw_line(center + Vector2(-w * 0.45, -h * 0.45),
						center + Vector2(w * 0.45, h * 0.45), Color("#3f40385e"), 1.0)
				_outline(polygon, Color("#b5a78c52"), 0.7)
			else:
				_outline(polygon, Color("#8474577a"), 0.8)
	_draw_threat_cells()
	_draw_accounts_decor()
	_draw_wall_connections()
	# Sort solid objects and actors together by their actual ground anchor.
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


func _draw_floor_texture(center: Vector2, w: float, h: float, shade: int) -> void:
	if orthogonal_projection:
		_draw_orthogonal_tile("wood_floor", center, shade)
		return
	var texture: Texture2D = _room_textures.get("wood_floor", null)
	if texture != null:
		# Exact workbench source: 64x32 diamond centered in a 64x64 image.
		draw_texture_rect_region(texture, Rect2(center - Vector2(w, h), Vector2(w * 2, h * 2)),
			Rect2(0, 16, 64, 32), Color(0.86, 0.82, 0.74, 1).lightened(shade * 0.015))
	else:
		for offset: float in [-0.5, 0.0, 0.5]:
			var left := center + Vector2(-w * (1.0 - absf(offset)), h * offset)
			var right := center + Vector2(w * (1.0 - absf(offset)), h * offset)
			draw_line(left, right, Color("#352b2668"), 1.0)


func _draw_solid(cell: Vector2i) -> void:
	if orthogonal_projection:
		_draw_orthogonal_solid(cell)
		return
	var center := _room_center(Vector2(cell))
	var g := _room_geometry()
	var w := float(g["half_width"])
	var h := float(g["half_height"])
	var foreground := cell.y == board_height - 1 or cell.x == board_width - 1
	var alpha := 0.28 if foreground else 1.0
	var kind := "pillar" if PILLARS.has(cell) else "cargo" if CARGO.has(cell) else "wall_block"
	var tall := h * (3.4 if kind == "pillar" else 2.5 if kind == "cargo" else 2.3)
	if foreground:
		tall = h * 0.55
	else:
		var occlusion_rect := Rect2(center - Vector2(w, tall + h), Vector2(w * 2, tall + h * 2))
		for actor: Dictionary in actor_facts:
			var actor_foot := _actor_foot(actor)
			if actor_foot.y < center.y and occlusion_rect.has_point(actor_foot - Vector2(0, 16)):
				alpha = 0.26
	var top := _diamond(center - Vector2(0, tall), 1.0)
	var base := _diamond(center, 1.0)
	draw_colored_polygon(base, Color("#252824a8"))
	var texture: Texture2D = _room_textures.get(kind, null)
	if texture != null and not foreground:
		var anchor := Vector2(32, 77) if kind == "pillar" else Vector2(49, 67) \
			if kind == "cargo" else Vector2(32, 75)
		var prop_scale := w / 32.0
		var rect := Rect2(center - anchor * prop_scale, texture.get_size() * prop_scale)
		var art_alpha := alpha
		for actor: Dictionary in actor_facts:
			var actor_foot := _actor_foot(actor)
			if actor_foot.y < center.y and rect.grow(8).has_point(actor_foot - Vector2(0, 16)):
				art_alpha = 0.26
		# Authored anchors keep every object on its exact solid cell. Occlusion is local only.
		draw_texture_rect(texture, rect, false, Color(1, 1, 1, art_alpha))
	elif texture == null:
		draw_colored_polygon(PackedVector2Array([top[1], top[2], base[2], base[1]]),
			Color(0.23, 0.19, 0.16, alpha))
		draw_colored_polygon(top, Color(0.43, 0.36, 0.27, alpha))
	_outline(base, Color("#b39b6d83"), 0.8)
	if not foreground and (cell.x + cell.y) % 4 == 0 and kind == "wall_block":
		_draw_lantern(center - Vector2(0, tall * 0.8), w)
	# Front cutaway stays grounded. No image implies a traversable wall.
	if foreground:
		draw_line(base[3], base[2], Color("#a28a60"), 1.0)


func _draw_wall_connections() -> void:
	# Maximal solid wall runs become connected architecture. Individual cells remain
	# the rule footprint, while near walls use the same low cutaway at every cell.
	var visited: Dictionary = {}
	for y: int in range(board_height):
		var x := 0
		while x < board_width:
			var start := x
			while x < board_width and _is_wall_cell(Vector2i(x, y)):
				x += 1
			if x - start >= 2:
				_draw_wall_segment(Vector2i(start, y), Vector2i(x - 1, y))
				for index: int in range(start, x):
					visited[Vector2i(index, y)] = true
			elif x == start:
				x += 1
	for x: int in range(board_width):
		var y := 0
		while y < board_height:
			if visited.has(Vector2i(x, y)) or not _is_wall_cell(Vector2i(x, y)):
				y += 1
				continue
			var start := y
			while y < board_height and _is_wall_cell(Vector2i(x, y)) \
					and not visited.has(Vector2i(x, y)):
				y += 1
			_draw_wall_segment(Vector2i(x, start), Vector2i(x, y - 1))


func _draw_wall_segment(first: Vector2i, last: Vector2i) -> void:
	if orthogonal_projection:
		_draw_orthogonal_wall(first, last)
		return
	var h := float(_room_geometry()["half_height"])
	var front := first.y == board_height - 1 or first.x == board_width - 1
	var rise := h * (0.45 if front else 2.3)
	var a := _room_center(Vector2(first.x - 0.5, first.y - 0.5))
	var b := _room_center(Vector2(last.x + 0.5, first.y - 0.5))
	var c := _room_center(Vector2(last.x + 0.5, last.y + 0.5))
	var d := _room_center(Vector2(first.x - 0.5, last.y + 0.5))
	var up := Vector2(0, -rise)
	var alpha := 0.65 if front else 1.0
	if not front:
		var screen_bounds := Rect2(Vector2(minf(a.x, d.x), minf(a.y, b.y) - rise),
			Vector2(maxf(b.x, c.x) - minf(a.x, d.x), maxf(c.y, d.y) - minf(a.y, b.y) + rise))
		for actor: Dictionary in actor_facts:
			var foot := _actor_foot(actor)
			if foot.y < c.lerp(d, 0.5).y and screen_bounds.has_point(foot - Vector2(0, 16)):
				alpha = 0.26
	draw_colored_polygon(PackedVector2Array([b, c, c + up, b + up]),
		Color(0.38, 0.33, 0.27, alpha))
	draw_colored_polygon(PackedVector2Array([c, d, d + up, c + up]),
		Color(0.49, 0.44, 0.36, alpha))
	draw_colored_polygon(PackedVector2Array([a + up, b + up, c + up, d + up]),
		Color(0.29, 0.23, 0.17, alpha))
	for ends: Array in [[b, c], [c, d]]:
		draw_line(ends[0], ends[1], Color("#484638"), h * 0.25, true)
		draw_line(ends[0] + up, ends[1] + up, Color("#755237"), h * 0.20, true)
		if not front:
			var steps := maxi(last.x - first.x + 1, last.y - first.y + 1)
			_draw_plaster_detail(ends[0], ends[1], up, steps, alpha)
			for index: int in range(0, steps + 1, 2):
				var point: Vector2 = ends[0].lerp(ends[1], float(index) / maxi(1, steps))
				draw_line(point, point + up, Color(0.30, 0.22, 0.15, alpha), h * 0.20, true)
				draw_line(point + Vector2(h * 0.05, 0), point + up + Vector2(h * 0.05, 0),
					Color(0.53, 0.39, 0.25, alpha * 0.5), 0.6, true)
	if not front:
		var midpoint := b.lerp(c, 0.5) if first.x == last.x else c.lerp(d, 0.5)
		_draw_lantern(midpoint + up * 0.68, float(_room_geometry()["half_width"]))
		var wall_texture: Texture2D = _room_textures.get("wall_block", null)
		if wall_texture != null and maxi(last.x - first.x, last.y - first.y) >= 3:
			var prop_scale := rise / 74.0
			var endpoint := _room_center(Vector2(first))
			draw_texture_rect(wall_texture, Rect2(endpoint - Vector2(32, 75) * prop_scale,
				wall_texture.get_size() * prop_scale), false, Color(0.78, 0.74, 0.64, alpha))


func _draw_plaster_detail(a: Vector2, b: Vector2, up: Vector2, steps: int, alpha: float) -> void:
	var direction := (b - a).normalized()
	var h := float(_room_geometry()["half_height"])
	for index: int in range(maxi(3, steps * 4)):
		var fraction := (float(index) + 0.37) / maxi(3, steps * 4)
		var vertical := 0.16 + float(posmod(index * 13 + steps * 7, 8)) * 0.085
		var point := a.lerp(b, fraction) + up * vertical
		var width := h * (0.10 + float(posmod(index * 7, 4)) * 0.035)
		draw_line(point - direction * width, point + direction * width,
			Color(0.67, 0.59, 0.47, alpha * 0.25), 0.7, true)
		if index % 5 == 0:
			var crack := PackedVector2Array([point + Vector2(0, -h * 0.20),
				point + direction * h * 0.09, point + Vector2(-h * 0.06, h * 0.26)])
			draw_polyline(crack, Color(0.24, 0.22, 0.18, alpha * 0.42), 0.7, true)
	for index: int in range(1, steps):
		var point := a.lerp(b, float(index) / steps)
		draw_line(point - Vector2(0, h * 0.1), point + Vector2(0, h * 0.1),
			Color(0.19, 0.20, 0.17, alpha * 0.7), 0.6, true)
	draw_line(a + up + Vector2(0, h * 0.05), b + up + Vector2(0, h * 0.05),
		Color(0.65, 0.47, 0.29, alpha * 0.3), 0.7, true)


func _is_wall_cell(cell: Vector2i) -> bool:
	return cell.x >= 0 and cell.y >= 0 and cell.x < board_width and cell.y < board_height \
		and terrain_rows[cell.y].substr(cell.x, 1) == "#" \
		and not PILLARS.has(cell) and not CARGO.has(cell)


func _draw_lantern(point: Vector2, w: float) -> void:
	for index: int in range(5, 0, -1):
		draw_circle(point, w * float(index) * 0.13, Color(0.87, 0.57, 0.22, 0.025))
	var texture: Texture2D = _room_textures.get("lantern", null)
	if texture != null:
		draw_texture_rect(texture, Rect2(point - Vector2(w * 0.23, w * 0.4),
			Vector2(w * 0.46, w * 0.62)), false)
	else:
		draw_rect(Rect2(point - Vector2(3, 6), Vector2(6, 11)), Color("#e9b16b"))


func _draw_accounts_decor() -> void:
	if orthogonal_projection:
		return # The room fills its exact square footprint; the old desk belongs to the isometric scenery.
	# A ledger desk beyond the solid north wall is nonplayable scenery.
	var texture: Texture2D = _room_textures.get("ledger_desk", null)
	if texture == null:
		return
	var point := _room_center(Vector2(2, -0.8))
	var prop_scale := float(_room_geometry()["half_width"]) / 32.0
	# This darker ungridded service platform is outside the solid room boundary.
	for x: int in range(1, 4):
		draw_colored_polygon(_diamond(_room_center(Vector2(x, -1))), Color("#332e25"))
	draw_texture_rect(texture, Rect2(point - Vector2(45, 70) * prop_scale,
		texture.get_size() * prop_scale), false, Color(0.75, 0.72, 0.63, 1))


func _draw_threat_cells() -> void:
	for actor: Dictionary in actor_facts:
		if String(actor.get("action_phase", "idle")) != "windup":
			continue
		var source: Array = actor.get("cell", [0, 0])
		var facing := Vector2i(int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0)))
		var origin := Vector2i(int(source[0]), int(source[1]))
		var color := Color("#e58a6a") if String(actor.get("side", "")) == "enemy" else Color("#e7cf8a")
		var cells: Array[Vector2i] = []
		if String(actor.get("action_shape", "")) == "adjacent_all":
			for delta: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
				cells.append(origin + delta)
		else:
			for distance: int in range(1, int(actor.get("action_range_cells", 1)) + 1):
				var cell := origin + facing * distance
				if cell.x < 0 or cell.y < 0 or cell.x >= board_width or cell.y >= board_height:
					break
				if terrain_rows[cell.y].substr(cell.x, 1) == "#":
					break
				cells.append(cell)
		for cell: Vector2i in cells:
			if cell.x < 0 or cell.y < 0 or cell.x >= board_width or cell.y >= board_height \
					or terrain_rows[cell.y].substr(cell.x, 1) == "#":
				continue
			var polygon := _diamond(_room_center(Vector2(cell)), 2.0)
			var fill := color
			fill.a = 0.17
			draw_colored_polygon(polygon, fill)
			_outline(polygon, color, 1.5)


func _actor_foot(actor: Dictionary) -> Vector2:
	var cell: Array = actor.get("cell", [0, 0])
	var foot := _room_center(Vector2(float(cell[0]), float(cell[1])))
	if bool(actor.get("is_moving", false)):
		var start := int(actor.get("move_start_tick", 0))
		var end := int(actor.get("move_finish_tick", 1))
		var from: Array = actor.get("move_from", cell)
		var to: Array = actor.get("move_to", cell)
		var progress := clampf(float(combat_tick - start) / maxf(1, end - start), 0, 1)
		foot = _room_center(Vector2(from[0], from[1])).lerp(_room_center(Vector2(to[0], to[1])), progress)
	return foot


func _draw_room_actor_ground_mark(actor: Dictionary, foot: Vector2, _width: float) -> void:
	# Scene skins may distinguish an interpolated shadow from canonical occupancy.
	# The original room keeps its existing presentation unchanged.
	var actor_id := String(actor.get("unit_id", ""))
	var is_player := actor_id == "player"
	var polygon := _diamond(foot, 4.0)
	_outline(polygon, Color("#e9dcba") if is_player else Color("#ba806355"), 1.5 if is_player else 1.0)
	if actor_id == selected_target_id:
		for index: int in [0, 2]:
			draw_line(polygon[index].lerp(polygon[(index + 3) % 4], 0.28), polygon[index],
				Color("#e2b96a"), 2.0)
			draw_line(polygon[index], polygon[index].lerp(polygon[(index + 1) % 4], 0.28),
				Color("#e2b96a"), 2.0)


func _draw_room_actor(actor: Dictionary) -> void:
	var foot := _actor_foot(actor)
	var w := float(_room_geometry()["half_width"])
	var actor_id := String(actor.get("unit_id", ""))
	var is_player := actor_id == "player"
	var down := bool(actor.get("is_downed", false))
	var phase := String(actor.get("action_phase", "idle"))
	var tint := Color("#e9dcba") if is_player else Color("#cd8a6b")
	if not down:
		_draw_room_actor_ground_mark(actor, foot, w)
	var identity := "chen_yu" if is_player else "escort_chain" if actor_id == "chain_guard" else "escort_looter"
	var self_support: bool = actor.get("action_support_kind", "") == "self_shield"
	var pose := "_down" if down else "_attack" if phase == "active" and not self_support else ""
	for event: Dictionary in _room_events:
		if int(event.get("visible_until_tick", 0)) >= combat_tick \
				and String(event.get("target_id", "")) == actor_id and not down:
			pose = "_hit" if not bool(event.get("guarded", false)) else pose
	var texture: Texture2D = _room_textures.get(identity + pose, null)
	var character_size := _room_character_size()
	var facing := Vector2(float(actor.get("action_facing_x", actor.get("facing_x", 0))),
		float(actor.get("action_facing_y", actor.get("facing_y", 0))))
	var facing_screen := board_direction_screen(facing)
	var offset := Vector2.ZERO if self_support else facing_screen * (-w * 0.07 if phase == "windup" else w * 0.12 if phase == "active" else 0.0)
	draw_set_transform(foot + offset, 0, Vector2(-1, 1) if facing_screen.x < -0.1 else Vector2.ONE)
	if texture != null:
		draw_texture_rect(texture, Rect2(Vector2(-character_size.x * 0.5, -character_size.y + 2), character_size), false)
	else:
		draw_circle(Vector2(0, -character_size.y * 0.5), w * 0.2, tint)
	draw_set_transform(Vector2.ZERO)
	if down:
		return
	var bar_width := w * (1.30 if orthogonal_projection else 0.76)
	var bar := Rect2(foot + Vector2(-bar_width * 0.5, -character_size.y - 8), Vector2(bar_width, 4))
	draw_rect(bar.grow(1), Color("#171917"))
	var hp_fraction := clampf(float(actor.get("hp", 0)) / maxf(1, float(actor.get("hp_max", 1))), 0, 1)
	draw_rect(Rect2(bar.position, Vector2(bar.size.x * hp_fraction, bar.size.y)), Color("#b76b58"))
	if phase in ["windup", "active", "recovery", "hard_cc"]:
		var label := "起手" if phase == "windup" else "出招" if phase == "active" else "收势" if phase == "recovery" else "受制"
		var color := Color("#efbc81") if phase == "windup" else Color("#ead9a8") if phase == "active" else Color("#9cb6b2")
		# Keep phase text above the HP bar instead of covering an adjacent fighter.
		var label_rect := Rect2(foot + Vector2(-16, -character_size.y - 27), Vector2(32, 14))
		var anchor := bar.get_center()
		for attempt: int in range(12):
			var overlaps := false
			for prior: Dictionary in _room_phase_labels:
				if label_rect.grow(2).intersects(prior["rect"]):
					overlaps = true
			for other: Dictionary in actor_facts:
				if bool(other.get("is_downed", false)):
					continue
				var body := Rect2(_actor_foot(other) + Vector2(-w * 0.47, -character_size.y - 10),
					Vector2(w * 0.94, character_size.y + 12))
				if label_rect.grow(2).intersects(body):
					overlaps = true
			if not overlaps:
				break
			label_rect.position.x -= 38
		_room_phase_labels.append({"rect": label_rect, "anchor": anchor,
			"text": label, "color": color})
	if phase == "windup":
		var start := int(actor.get("action_start_tick", 0))
		var duration := maxi(1, int(actor.get("action_windup_ticks", 1)))
		var progress := clampf(float(combat_tick - start) / duration, 0, 1)
		draw_line(foot + Vector2(-w * 0.35, 6), foot + Vector2(w * (-0.35 + progress * 0.7), 6),
			Color("#e9ad73"), 2.0)


func _draw_phase_labels() -> void:
	for marker: Dictionary in _room_phase_labels:
		var rect: Rect2 = marker["rect"]
		var anchor: Vector2 = marker["anchor"]
		if absf(rect.get_center().x - anchor.x) > 10:
			draw_line(rect.get_center(), anchor, Color("#c4b28e66"), 0.7, true)
		draw_rect(rect, Color("#151916e8"))
		draw_string(ROOM_FONT, rect.position + Vector2(4, 11), String(marker["text"]),
			HORIZONTAL_ALIGNMENT_LEFT, -1, 12, marker["color"])


func _room_character_size() -> Vector2:
	var half := float(_room_geometry()["half_width"])
	return Vector2(half * 1.35, half * 2.0) if orthogonal_projection else Vector2(half * 0.93, half * 1.4)


func _draw_projectiles() -> void:
	for projectile: Dictionary in projectile_facts:
		var cell: Array = projectile.get("cell", [0, 0])
		var facing := Vector2(float(projectile.get("facing_x", 0)), float(projectile.get("facing_y", 0)))
		var current := Vector2(cell[0], cell[1])
		var remaining := int(projectile.get("next_tick", combat_tick)) - combat_tick
		var duration := maxi(1, int(projectile.get("ticks_per_cell", 1)))
		var progress := clampf(1.0 - float(remaining) / duration, 0, 1)
		var point := _room_center(current + facing * progress) - Vector2(0, 15)
		var vector := board_direction_screen(facing)
		draw_line(point - vector * 11, point + vector * 7, Color("#e9dec0"), 3.0, true)
		draw_line(point - vector * 19, point - vector * 10, Color("#d9ae7955"), 2.0, true)


func _draw_room_impacts() -> void:
	var retained: Array[Dictionary] = []
	for event: Dictionary in _room_events:
		if int(event.get("visible_until_tick", 0)) < combat_tick:
			continue
		retained.append(event)
		var target_id := String(event.get("target_id", event.get("actor_id", "")))
		for actor: Dictionary in actor_facts:
			if String(actor.get("unit_id", "")) != target_id:
				continue
			var point := _actor_foot(actor) - Vector2(0, 68)
			var kind := String(event.get("kind", ""))
			var label := "破招" if kind == "countered" else "格挡" if kind == "blocked" \
				or bool(event.get("guarded", false)) else "-%d" % int(event.get("damage", 0))
			if kind == "hard_cc_started":
				label = "破势" if event.get("sources", []).has("guard_break") else "受制"
			draw_string(ROOM_FONT, point - Vector2(12, 0), label, HORIZONTAL_ALIGNMENT_LEFT,
				-1, 12, Color("#ffe1ad"))
	_room_events = retained
	for impact: Dictionary in impact_facts:
		if String(impact.get("kind", "")) == "wall":
			var cell: Array = impact.get("cell", [0, 0])
			var point := _room_center(Vector2(cell[0], cell[1])) - Vector2(0, 10)
			draw_line(point + Vector2(-4, -4), point + Vector2(4, 4), Color("#e6bb73"), 2)
			draw_line(point + Vector2(4, -4), point + Vector2(-4, 4), Color("#e6bb73"), 2)


func _draw_orientation() -> void:
	if orthogonal_projection:
		_draw_orthogonal_orientation(false)
		return
	var origin := Vector2(size.x - 66, size.y - 68)
	var tint := Color("#c9ba94")
	for delta: Vector2 in [Vector2(22, 11), Vector2(-22, 11), Vector2(22, -11), Vector2(-22, -11)]:
		draw_line(origin, origin + delta, Color("#ad98616e"), 1.0, true)
	draw_string(ROOM_FONT, origin + Vector2(21, 13), "D", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, tint)
	draw_string(ROOM_FONT, origin + Vector2(-32, 13), "S", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, tint)
	draw_string(ROOM_FONT, origin + Vector2(21, -10), "W", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, tint)
	draw_string(ROOM_FONT, origin + Vector2(-32, -10), "A", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, tint)


func order_cell_center_local(cell: Vector2i) -> Vector2:
	return _room_center(Vector2(cell))


func order_cell_at_local_point(point: Vector2) -> Vector2i:
	var g := _room_geometry()
	if orthogonal_projection:
		var local: Vector2 = (point - g["origin"]) / float(g["cell_size"])
		var square := Vector2i(floori(local.x), floori(local.y))
		return square if square.x >= 0 and square.y >= 0 and square.x < board_width \
			and square.y < board_height else Vector2i(-1, -1)
	var relative: Vector2 = point - g["origin"]
	var a := relative.x / float(g["half_width"])
	var b := relative.y / float(g["half_height"]) - 1.0
	var cell := Vector2i(roundi((a + b) * 0.5), roundi((b - a) * 0.5))
	if cell.x < 0 or cell.y < 0 or cell.x >= board_width or cell.y >= board_height:
		return Vector2i(-1, -1)
	return cell


func _actor_at_local_point(point: Vector2) -> String:
	for actor: Dictionary in actor_facts:
		if not bool(actor.get("is_downed", false)) \
				and point.distance_to(_actor_foot(actor) - Vector2(0, 18)) < 27:
			return String(actor.get("unit_id", ""))
	return ""


func _draw_orthogonal_tile(name: String, center: Vector2, shade: int = 0) -> void:
	var half := float(_room_geometry()["half_width"])
	var rect := Rect2(center - Vector2.ONE * half, Vector2.ONE * half * 2.0)
	var texture: Texture2D = _orthogonal_textures.get(name, null)
	if texture != null:
		draw_texture_rect(texture, rect, false, Color.WHITE.darkened(float(shade) * 0.012))
		return
	# A square-only material fallback stays honest if an asset cannot load.
	var tint := Color("#65503b") if name == "wood_floor" else Color("#777669") \
		if name == "stone_floor" else Color("#514432") if name == "mud_floor" else Color("#162324")
	draw_rect(rect, tint.lightened(float(shade) * 0.01))
	for index: int in range(1, 4):
		var x := rect.position.x + rect.size.x * float(index) / 4.0
		draw_line(Vector2(x, rect.position.y), Vector2(x, rect.end.y), Color("#211d1a77"), 0.7)


func _draw_orthogonal_solid(cell: Vector2i) -> void:
	var center := _room_center(Vector2(cell))
	var half := float(_room_geometry()["half_width"])
	var base := _diamond(center, 1.0)
	draw_colored_polygon(base, Color("#302e27"))
	var kind := "pillar" if PILLARS.has(cell) else "cargo"
	var texture: Texture2D = _orthogonal_textures.get(kind, null)
	if texture != null:
		draw_texture_rect(texture, Rect2(center - Vector2.ONE * half, Vector2.ONE * half * 2), false)
	else:
		var face := Rect2(center - Vector2.ONE * half * 0.65, Vector2.ONE * half * 1.3)
		draw_rect(face, Color("#866746"))
		draw_rect(face.grow(-half * 0.16), Color("#564331"))
	_outline(base, Color("#b89b69"), 1.1)


func _draw_orthogonal_wall(first: Vector2i, last: Vector2i) -> void:
	var g := _room_geometry()
	var half := float(g["half_width"])
	var a := _room_flat_center(Vector2(first)) - Vector2.ONE * half
	var b := _room_flat_center(Vector2(last)) + Vector2.ONE * half
	var rect := Rect2(a, b - a)
	draw_rect(rect, Color("#292d28"))
	draw_rect(rect.grow(-half * 0.16), Color("#786c54"))
	draw_rect(rect.grow(-half * 0.34), Color("#b5a17a"))
	# Wall caps and beams occupy the blocked footprint, never a neighbouring route.
	for y: int in range(first.y, last.y + 1):
		for x: int in range(first.x, last.x + 1):
			var center := _room_flat_center(Vector2(x, y))
			var band := Rect2(center - Vector2(half * 0.10, half * 0.84), Vector2(half * 0.20, half * 1.68))
			if first.x == last.x:
				band = Rect2(center - Vector2(half * 0.84, half * 0.10), Vector2(half * 1.68, half * 0.20))
			draw_rect(band, Color("#58412d"))
	draw_rect(rect.grow(-half * 0.16), Color("#b49d6f"), false, 1.0)


func _draw_orthogonal_orientation(controller: bool) -> void:
	var display_scale := maxf(0.5, size.x / 640.0)
	var origin := Vector2(size.x - 56 * display_scale, size.y - 72 * display_scale)
	for direction: Vector2 in [Vector2.UP, Vector2.RIGHT, Vector2.DOWN, Vector2.LEFT]:
		var tip := origin + direction * 17 * display_scale
		draw_line(origin + direction * 8 * display_scale, tip, Color("#c9ba94"), display_scale, true)
		draw_line(tip, tip - direction * 4 * display_scale + direction.orthogonal() * 2 * display_scale,
			Color("#c9ba94"), display_scale, true)
		draw_line(tip, tip - direction * 4 * display_scale - direction.orthogonal() * 2 * display_scale,
			Color("#c9ba94"), display_scale, true)
	draw_string(ROOM_FONT, origin + Vector2(-8, 4) * display_scale, "十字" if controller else "方向",
		HORIZONTAL_ALIGNMENT_LEFT, -1, int(8 * display_scale), Color("#c9ba94"))
