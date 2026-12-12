extends "res://labs/combat_rt_lab/presentation/escort_walk_cost_board.gd"
## M2 isometric view. All heights, stair links and ray contacts are read-only facts.

const HeightGrid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const SpatialHit = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const HEIGHT_ASSETS := "res://labs/combat_rt_lab/assets/escort_height_v1/"
const NATIVE_HEIGHT_RISE := 22.0
var _height_textures: Dictionary = {}
var _height_occupancy: Array = []
var _height_actors: Dictionary = {}


func _ready() -> void:
	super._ready()
	for name: String in ["fascia_east", "fascia_south", "stairs_x_up"]:
		var path := HEIGHT_ASSETS + name + ".png"
		if ResourceLoader.exists(path):
			_height_textures[name] = load(path)
	for pose: String in ["", "_attack", "_hit", "_down"]:
		var path := SPRITE_ROOT + "bailian_crossbow" + pose + ".png"
		if ResourceLoader.exists(path):
			_room_textures["bailian_crossbow" + pose] = load(path)


func present_height_facts(occupancy: Array, actors: Dictionary) -> void:
	_height_occupancy = occupancy.duplicate(true)
	_height_actors = actors.duplicate(true)
	queue_redraw()


func _height_rise() -> float:
	if orthogonal_depth_projection:
		return float(_room_geometry()["height_rise"])
	return NATIVE_HEIGHT_RISE * float(_room_geometry()["half_width"]) / 32.0


func _visual_height(cell: Vector2i) -> int:
	var rows: Array = walk_board.get("elevation", {}).get("height_rows", [])
	if cell.x < 0 or cell.y < 0 or cell.y >= rows.size() or cell.x >= rows[cell.y].size():
		return 0
	return int(rows[cell.y][cell.x])


func _room_center(cell: Vector2) -> Vector2:
	if orthogonal_projection and not orthogonal_depth_projection:
		return _room_flat_center(cell)
	return _room_flat_center(cell) - Vector2(0,
		_visual_height(Vector2i(roundi(cell.x), roundi(cell.y))) * _height_rise())


func height_ray_point(cell: Vector2, logical_z: float) -> Vector2:
	# A shot follows its absolute rational Z, never the floor below its current cell.
	# In top-down mode Z is conveyed by authored surfaces/poses; screen XY stays
	# the exact grid basis even when a shot or a step crosses an elevation seam.
	if orthogonal_projection and not orthogonal_depth_projection:
		return _room_flat_center(cell)
	return _room_flat_center(cell) - Vector2(0, logical_z * _height_rise() / 128.0)


func _draw() -> void:
	_room_phase_labels.clear()
	draw_rect(Rect2(Vector2.ZERO, size), Color("#161b1b"))
	if board_width <= 0 or terrain_rows.size() != board_height:
		return
	var outline := PackedVector2Array([_room_flat_center(Vector2(-1, -1)),
		_room_flat_center(Vector2(board_width, -1)),
		_room_flat_center(Vector2(board_width, board_height)),
		_room_flat_center(Vector2(-1, board_height))])
	draw_colored_polygon(outline, Color("#0b1012"))
	_draw_floor_level(0)
	_draw_gallery_faces()
	_draw_floor_level(1)
	if orthogonal_projection:
		_draw_orthogonal_gallery_edges()
	_draw_stair_links()
	_draw_walk_cue()
	_draw_threat_cells()
	_draw_accounts_decor()
	_draw_wall_connections()
	var items: Array[Dictionary] = []
	for y: int in range(board_height):
		for x: int in range(board_width):
			var cell := Vector2i(x, y)
			if terrain_rows[y].substr(x, 1) == "#" and (PILLARS.has(cell) or CARGO.has(cell)):
				items.append({"kind": "solid", "cell": cell, "depth": _room_center(Vector2(cell)).y})
	for actor: Dictionary in actor_facts:
		items.append({"kind": "actor", "fact": actor, "depth": _actor_foot(actor).y + 0.25})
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
	_draw_height_badges()
	_draw_orientation()


func _draw_floor_level(level: int) -> void:
	var g := _room_geometry()
	var w := float(g["half_width"])
	var h := float(g["half_height"])
	for y: int in range(board_height):
		for x: int in range(board_width):
			var cell := Vector2i(x, y)
			if _visual_height(cell) != level:
				continue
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
			elif level == 1:
				tint = Color("#70583f").lightened(float(shade) * 0.012)
			draw_colored_polygon(polygon, Color("#403a32") if blocked else tint)
			if not blocked:
				if surface == "wood":
					_draw_floor_texture(center, w, h, shade)
				else:
					_draw_surface_detail(center, w, h, surface, shade)
				if orthogonal_projection and level == 1:
					draw_colored_polygon(polygon, Color("#d4b47318"))
				_outline(polygon, Color("#c0b29675"), 0.7)
			else:
				_outline(polygon, Color("#8474577a"), 0.8)


func _draw_gallery_faces() -> void:
	if orthogonal_projection:
		return # Edge bands are drawn above both flat floors, without shifting cells.
	var prop_scale := float(_room_geometry()["half_width"]) / 32.0
	for y: int in range(board_height):
		for x: int in range(board_width):
			var cell := Vector2i(x, y)
			if _visual_height(cell) != 1:
				continue
			for direction: Vector2i in [Vector2i.RIGHT, Vector2i.DOWN]:
				if _visual_height(cell + direction) >= 1:
					continue
				var texture: Texture2D = _height_textures.get(
					"fascia_east" if direction == Vector2i.RIGHT else "fascia_south", null)
				var center := _room_center(Vector2(cell))
				if texture != null:
					draw_texture_rect(texture, Rect2(center - Vector2(40, 24) * prop_scale,
						texture.get_size() * prop_scale), false)


func _draw_stair_links() -> void:
	if orthogonal_projection:
		_draw_orthogonal_stairs()
		return
	var texture: Texture2D = _height_textures.get("stairs_x_up", null)
	if texture == null:
		return
	var prop_scale := float(_room_geometry()["half_width"]) / 32.0
	for link: Dictionary in walk_board.get("elevation", {}).get("stair_links", []):
		var from: Array = link["from"]
		var to: Array = link["to"]
		if HeightGrid.height_at(walk_board, to) <= HeightGrid.height_at(walk_board, from):
			continue
		# This production piece is explicitly the authored x+ orientation.
		if int(to[0]) - int(from[0]) != 1 or int(to[1]) != int(from[1]):
			continue
		var center := _room_center(Vector2(from[0], from[1]))
		draw_texture_rect(texture, Rect2(center - Vector2(24, 48) * prop_scale,
			texture.get_size() * prop_scale), false)


func _draw_wall_connections() -> void:
	# Split runs at authored base-height changes. Walls never inherit a corner's
	# rounded neighbouring floor level or a visual-only inferred stair.
	var visited: Dictionary = {}
	for y: int in range(board_height):
		var x := 0
		while x < board_width:
			if not _is_wall_cell(Vector2i(x, y)):
				x += 1
				continue
			var start := x
			var level := _visual_height(Vector2i(x, y))
			while x < board_width and _is_wall_cell(Vector2i(x, y)) \
					and _visual_height(Vector2i(x, y)) == level:
				x += 1
			if x - start >= 2:
				_draw_wall_segment(Vector2i(start, y), Vector2i(x - 1, y))
				for index: int in range(start, x):
					visited[Vector2i(index, y)] = true
	for x: int in range(board_width):
		var y := 0
		while y < board_height:
			if visited.has(Vector2i(x, y)) or not _is_wall_cell(Vector2i(x, y)):
				y += 1
				continue
			var start := y
			var level := _visual_height(Vector2i(x, y))
			while y < board_height and _is_wall_cell(Vector2i(x, y)) \
					and not visited.has(Vector2i(x, y)) and _visual_height(Vector2i(x, y)) == level:
				y += 1
			_draw_wall_segment(Vector2i(x, start), Vector2i(x, y - 1))


func _draw_wall_segment(first: Vector2i, last: Vector2i) -> void:
	if orthogonal_projection:
		_draw_orthogonal_wall(first, last)
		return
	var h := float(_room_geometry()["half_height"])
	var front := first.y == board_height - 1 or first.x == board_width - 1
	var level := _visual_height(first)
	var top_rows: Array = walk_board.get("elevation", {}).get("blocker_top_rows", [])
	var top_z := int(top_rows[first.y][first.x]) if not top_rows.is_empty() else (level + 2) * 128
	var rise := h * 0.45 if front else maxf(_height_rise(), (float(top_z) / 128.0 - level) * _height_rise())
	var base_offset := Vector2(0, -level * _height_rise())
	var a := _room_flat_center(Vector2(first.x - 0.5, first.y - 0.5)) + base_offset
	var b := _room_flat_center(Vector2(last.x + 0.5, first.y - 0.5)) + base_offset
	var c := _room_flat_center(Vector2(last.x + 0.5, last.y + 0.5)) + base_offset
	var d := _room_flat_center(Vector2(first.x - 0.5, last.y + 0.5)) + base_offset
	var up := Vector2(0, -rise)
	var alpha := 0.65 if front else 1.0
	if not front:
		var bounds := Rect2(Vector2(minf(a.x, d.x), minf(a.y, b.y) - rise),
			Vector2(maxf(b.x, c.x) - minf(a.x, d.x), maxf(c.y, d.y) - minf(a.y, b.y) + rise))
		for actor: Dictionary in actor_facts:
			var foot := _actor_foot(actor)
			if foot.y < c.lerp(d, 0.5).y and bounds.has_point(foot - Vector2(0, 16)):
				alpha = 0.26
	draw_colored_polygon(PackedVector2Array([b, c, c + up, b + up]), Color(0.38, 0.33, 0.27, alpha))
	draw_colored_polygon(PackedVector2Array([c, d, d + up, c + up]), Color(0.49, 0.44, 0.36, alpha))
	draw_colored_polygon(PackedVector2Array([a + up, b + up, c + up, d + up]), Color(0.29, 0.23, 0.17, alpha))
	for ends: Array in [[b, c], [c, d]]:
		draw_line(ends[0], ends[1], Color("#484638"), h * 0.25, true)
		draw_line(ends[0] + up, ends[1] + up, Color("#755237"), h * 0.20, true)
		if not front:
			var steps := maxi(last.x - first.x + 1, last.y - first.y + 1)
			_draw_plaster_detail(ends[0], ends[1], up, steps, alpha)
			for index: int in range(0, steps + 1, 2):
				var point: Vector2 = ends[0].lerp(ends[1], float(index) / maxi(1, steps))
				draw_line(point, point + up, Color(0.30, 0.22, 0.15, alpha), h * 0.20, true)
	if not front:
		var midpoint := b.lerp(c, 0.5) if first.x == last.x else c.lerp(d, 0.5)
		_draw_lantern(midpoint + up * 0.68, float(_room_geometry()["half_width"]))
		if alpha < 0.5:
			# A faded wall still occupies its entire authored footprint. Keep its
			# low, dark base opaque; the pale repeated treads belong only to stairs.
			for y: int in range(first.y, last.y + 1):
				for x: int in range(first.x, last.x + 1):
					var plinth := height_wall_plinth(Vector2i(x, y))
					if plinth.is_empty():
						continue
					draw_colored_polygon(plinth["east_face"], Color("#4d483a"))
					draw_colored_polygon(plinth["south_face"], Color("#5b5240"))
					draw_colored_polygon(plinth["cap"], Color("#292a25"))
					_outline(plinth["cap"], Color("#b29668"), 1.0)


func height_wall_plinth(cell: Vector2i) -> Dictionary:
	# Derive view geometry from the same source wall predicate as the tall wall.
	# Open stair endpoints and blocked pillar/cargo cells never become wall bases.
	if not _is_wall_cell(cell):
		return {}
	var footprint := _diamond(_room_center(Vector2(cell)), 1.0)
	var up := Vector2(0, -float(_room_geometry()["half_height"]) * 0.28)
	var cap := PackedVector2Array()
	for corner: Vector2 in footprint:
		cap.append(corner + up)
	return {"cell": cell, "footprint": footprint, "cap": cap,
		"east_face": PackedVector2Array([footprint[1], footprint[2], cap[2], cap[1]]),
		"south_face": PackedVector2Array([footprint[2], footprint[3], cap[3], cap[2]])}


func _draw_room_actor(actor: Dictionary) -> void:
	if String(actor.get("unit_id", "")) != "gallery_archer":
		super._draw_room_actor(actor)
		return
	# Reuse the complete inherited health/action cue renderer with a scoped texture
	# binding. The canonical actor ID and all projected facts remain unchanged.
	var prior: Dictionary = {}
	for pose: String in ["", "_attack", "_hit", "_down"]:
		prior[pose] = _room_textures.get("escort_looter" + pose, null)
		_room_textures["escort_looter" + pose] = _room_textures.get("bailian_crossbow" + pose, null)
	super._draw_room_actor(actor)
	for pose: String in ["", "_attack", "_hit", "_down"]:
		_room_textures["escort_looter" + pose] = prior[pose]


func _draw_threat_cells() -> void:
	for actor: Dictionary in actor_facts:
		if String(actor.get("action_phase", "")) != "windup":
			continue
		var shape := String(actor.get("action_shape", ""))
		if shape == "line_projectile":
			_draw_height_windup_ray(actor)
			continue
		var source: Array = actor.get("cell", [0, 0])
		var color := Color("#e58a6a") if String(actor.get("side", "")) == "enemy" else Color("#e7cf8a")
		var directions := height_threat_directions(actor)
		for direction: Vector2i in directions:
			for distance: int in range(1, int(actor.get("action_range_cells", 1)) + 1):
				var cell := [int(source[0]) + direction.x * distance, int(source[1]) + direction.y * distance]
				if not SpatialHit.melee_contact(walk_board, source, cell,
						int(actor.get("action_range_cells", 1)), bool(actor.get("action_step_contact", false))):
					continue
				var polygon := _diamond(_room_center(Vector2(cell[0], cell[1])), 2.0)
				var fill := color
				fill.a = 0.17
				draw_colored_polygon(polygon, fill)
				_outline(polygon, color, 1.5)


func height_threat_directions(actor: Dictionary) -> Array[Vector2i]:
	# A conditional Array literal loses its element type at runtime. Append into
	# the declared typed array so live windups take the same safe path as tests.
	var directions: Array[Vector2i] = []
	var shape := String(actor.get("action_shape", ""))
	if shape == "line_projectile":
		return directions
	if shape == "adjacent_all":
		for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
			directions.append(direction)
	else:
		directions.append(Vector2i(int(actor.get("action_facing_x", 0)),
			int(actor.get("action_facing_y", 0))))
	return directions


func _draw_height_windup_ray(actor: Dictionary) -> void:
	var source: Array = actor.get("cell", [0, 0])
	var z0 := SpatialHit.height_z(walk_board, source) + SpatialHit.MUZZLE_Z
	var distance := int(actor.get("action_aim_distance", 0))
	if distance < 1:
		return
	var shot := {"x": int(source[0]), "y": int(source[1]),
		"dx": int(actor.get("action_facing_x", 0)), "dy": int(actor.get("action_facing_y", 0)),
		"owner_id": String(actor.get("unit_id", "")), "owner_side": String(actor.get("side", "")),
		"z0": z0, "dz": int(actor.get("action_aim_z", z0)) - z0,
		"aim_distance": distance, "travelled": 0}
	var color := Color("#dfa264") if shot["owner_side"] == "enemy" else Color("#e7cf8a")
	for _step: int in range(int(actor.get("action_range_cells", 1))):
		var contact := SpatialHit.projectile_step(walk_board, shot, _height_occupancy, _height_actors)
		if not bool(contact.get("ok", false)):
			break
		var end_u := float(contact.get("num", 1)) / maxf(1, float(contact.get("den", 1)))
		var current := Vector2(int(shot["x"]), int(shot["y"]))
		var facing := Vector2(int(shot["dx"]), int(shot["dy"]))
		var z_start := float(z0) + float(shot["dz"]) * float(shot["travelled"]) / distance
		var z_end := float(z0) + float(shot["dz"]) * (float(shot["travelled"]) + end_u) / distance
		var start_point := height_ray_point(current, z_start)
		var end_point := height_ray_point(current + facing * end_u, z_end)
		draw_line(start_point, end_point, Color(color, 0.55), 1.4, true)
		if bool(contact.get("blocked", false)):
			draw_line(end_point - Vector2(3, 3), end_point + Vector2(3, 3), color, 1.4)
			draw_line(end_point + Vector2(-3, 3), end_point + Vector2(3, -3), color, 1.4)
			break
		if not String(contact.get("target_id", "")).is_empty():
			break
		shot["x"] = contact["next_cell"][0]
		shot["y"] = contact["next_cell"][1]
		shot["travelled"] = int(shot["travelled"]) + 1


func _draw_projectiles() -> void:
	for projectile: Dictionary in projectile_facts:
		if not projectile.has("z0"):
			continue
		var motion := height_projectile_motion(projectile)
		var point: Vector2 = motion["point"]
		var vector: Vector2 = motion["direction"]
		# The leading tip is the projected contact point; no forward decoration
		# protrudes through the shared query's early wall/body boundary.
		draw_line(point - vector * 18, point, Color("#e9dec0"), 3.0, true)
		draw_line(point - vector * 26, point - vector * 18, Color("#d9ae7955"), 2.0, true)


func height_projectile_motion(projectile: Dictionary) -> Dictionary:
	var cell: Array = projectile.get("cell", [0, 0])
	var facing := Vector2(float(projectile.get("facing_x", 0)), float(projectile.get("facing_y", 0)))
	var remaining := int(projectile.get("next_tick", combat_tick)) - combat_tick
	var duration := maxi(1, int(projectile.get("ticks_per_cell", 1)))
	var progress := clampf(1.0 - float(remaining) / duration, 0, 1)
	var shot := {"x": int(cell[0]), "y": int(cell[1]), "dx": int(facing.x), "dy": int(facing.y),
		"owner_id": String(projectile.get("owner_id", "")),
		"owner_side": String(projectile.get("side", "")), "z0": int(projectile.get("z0", 96)),
		"dz": int(projectile.get("dz", 0)), "aim_distance": int(projectile.get("aim_distance", 1)),
		"travelled": int(projectile.get("travelled", 0))}
	var contact := SpatialHit.projectile_step(walk_board, shot, _height_occupancy, _height_actors)
	if bool(contact.get("ok", false)) and (bool(contact.get("blocked", false)) \
			or not String(contact.get("target_id", "")).is_empty()):
		var contact_u := float(contact.get("num", 1)) / maxf(1, float(contact.get("den", 1)))
		progress = minf(progress, clampf(contact_u, 0, 1))
	var denominator := maxi(1, int(projectile.get("aim_distance", 1)))
	var z := float(projectile.get("z0", 96)) + float(projectile.get("dz", 0)) \
		* (float(projectile.get("travelled", 0)) + progress) / denominator
	var point := height_ray_point(Vector2(cell[0], cell[1]) + facing * progress, z)
	var next_point := height_ray_point(Vector2(cell[0], cell[1]) + facing * (progress + 0.1),
		z + float(projectile.get("dz", 0)) * 0.1 / denominator)
	return {"point": point, "direction": (next_point - point).normalized(), "progress": progress}


func _draw_height_badges() -> void:
	for entry: Dictionary in [{"cell": Vector2i(7, 8), "text": "H0"},
			{"cell": Vector2i(11, 3), "text": "H1"}]:
		var point := _room_center(Vector2(entry["cell"]))
		draw_rect(Rect2(point - Vector2(11, 8), Vector2(23, 15)), Color("#1b211ce0"))
		draw_string(ROOM_FONT, point + Vector2(-8, 3), String(entry["text"]),
			HORIZONTAL_ALIGNMENT_LEFT, -1, 10, Color("#d7c49a"))


func order_cell_at_local_point(point: Vector2) -> Vector2i:
	# The closest projected top-surface centre resolves overlapping isometric
	# diamonds; no flat inverse can distinguish the two authored elevations.
	var result := Vector2i(-1, -1)
	var best := INF
	for y: int in range(board_height):
		for x: int in range(board_width):
			if terrain_rows[y].substr(x, 1) == "#":
				continue
			var center := _room_center(Vector2(x, y))
			if not Geometry2D.is_point_in_polygon(point, _diamond(center)):
				continue
			var distance := point.distance_squared_to(center)
			if distance < best:
				best = distance
				result = Vector2i(x, y)
	return result


func _draw_orthogonal_gallery_edges() -> void:
	var half := float(_room_geometry()["half_width"])
	for y: int in range(board_height):
		for x: int in range(board_width):
			var cell := Vector2i(x, y)
			if _visual_height(cell) != 1 or terrain_rows[y].substr(x, 1) == "#":
				continue
			var center := _room_flat_center(Vector2(cell))
			for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
				if _visual_height(cell + direction) >= 1:
					continue
				var boundary := center + Vector2(direction) * half
				var tangent := Vector2(-direction.y, direction.x) * half
				draw_line(boundary - tangent, boundary + tangent, Color("#282c27"), half * 0.22)
				draw_line(boundary - tangent - Vector2(direction) * half * 0.10,
					boundary + tangent - Vector2(direction) * half * 0.10, Color("#ba9961"), maxf(1.0, half * 0.055))


func _draw_orthogonal_stairs() -> void:
	var half := float(_room_geometry()["half_width"])
	var texture: Texture2D = _orthogonal_textures.get("stairs_x_up", null)
	for link: Dictionary in walk_board.get("elevation", {}).get("stair_links", []):
		var from: Array = link["from"]
		var to: Array = link["to"]
		if HeightGrid.height_at(walk_board, to) <= HeightGrid.height_at(walk_board, from):
			continue
		if int(to[0]) - int(from[0]) != 1 or int(to[1]) != int(from[1]):
			continue
		var center := _room_flat_center(Vector2(from[0], from[1]))
		var rect := Rect2(center - Vector2.ONE * half, Vector2(half * 4, half * 2))
		if texture != null:
			draw_texture_rect(texture, rect, false)
		else:
			draw_rect(rect, Color("#9d9886"))
			for index: int in range(1, 8):
				var x := rect.position.x + rect.size.x * float(index) / 8.0
				draw_line(Vector2(x, rect.position.y), Vector2(x, rect.end.y), Color("#5a584d"), 1.2)
		# Exact square grid boundaries remain legible across the two-cell tread art.
		_outline(_diamond(center), Color("#d0c2a177"), 0.9)
		_outline(_diamond(_room_flat_center(Vector2(to[0], to[1]))), Color("#d0c2a177"), 0.9)
