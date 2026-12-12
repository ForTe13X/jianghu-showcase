extends "res://labs/combat_rt_lab/presentation/d01_world_board.gd"
## Versioned 18x12 presentation. The world source owns the exact terrain,
## height, costs, actors and hit queries. Camera, materials and props are local.

const BASE_CELL_WIDTH := 44.0
const STONE_COST_BP := 8000
const MUD_COST_BP := 18000


func _room_geometry() -> Dictionary:
	var factor := _d01_display_scale()
	var width := BASE_CELL_WIDTH * factor
	var depth := width * 5.0 / 9.0
	var board_size := Vector2(board_width * width, board_height * depth)
	var player: Dictionary = traversal_state.get("actors", {}).get("player", {})
	var focus := Vector2(float(player.get("cell_x", board_width / 2)),
		float(player.get("cell_y", board_height / 2)))
	if bool(player.get("is_moving", false)):
		focus = _d01_actor_cell(player)
	var desired := size * 0.5 - (focus + Vector2.ONE * 0.5) * Vector2(width, depth)
	var min_x := minf(20.0 * factor, size.x - board_size.x - 20.0 * factor)
	var max_x := maxf(20.0 * factor, size.x - board_size.x - 20.0 * factor)
	var min_y := minf(26.0 * factor, size.y - board_size.y - 12.0 * factor)
	var max_y := maxf(26.0 * factor, size.y - board_size.y - 12.0 * factor)
	var origin := Vector2(clampf(desired.x, min_x, max_x), clampf(desired.y, min_y, max_y))
	return {"mode": "orthogonal_depth", "height_projection": "absolute_z",
		"cell_size": width, "cell_depth": depth, "height_rise": width * 0.48,
		"half_width": width * 0.5, "half_height": depth * 0.5,
		"origin": origin, "board_rect": Rect2(origin, board_size),
		"play_safe_rect": Rect2(Vector2(12, 36) * factor,
			Vector2(size.x - 24 * factor, size.y - 50 * factor))}


func _room_character_size() -> Vector2:
	var width := float(_room_geometry()["cell_size"])
	return Vector2(width * 0.72, width * 1.02)


func depth_actor_pose(actor_id: String) -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if actor.is_empty():
		return {}
	var cell := Vector2(int(actor.get("cell_x", 0)), int(actor.get("cell_y", 0)))
	var z := float(_visual_height(Vector2i(cell))) * 128.0
	if bool(actor.get("is_moving", false)):
		var from := Vector2(int(actor.get("move_from_x", cell.x)), int(actor.get("move_from_y", cell.y)))
		var to := Vector2(int(actor.get("move_to_x", cell.x)), int(actor.get("move_to_y", cell.y)))
		var start := int(actor.get("move_start_tick", 0))
		var finish := int(actor.get("move_finish_tick", start))
		var progress := clampf(float(d01_display_tick() - start) / maxi(1, finish - start), 0.0, 1.0)
		cell = from.lerp(to, progress)
		z = lerpf(float(_visual_height(Vector2i(from))),
			float(_visual_height(Vector2i(to))), progress) * 128.0
	return {"cell": cell, "z": z,
		"source": "visual_walk_interpolation" if bool(actor.get("is_moving", false)) else "canonical_standing_cell"}


func _midpoint_sprite_point(actor: Dictionary) -> Vector2:
	var pose := depth_actor_pose(String(actor.get("unit_id", "")))
	return depth_project(pose["cell"], float(pose["z"])) if not pose.is_empty() else Vector2.ZERO


func _cost_bp(cell: Vector2i) -> int:
	for entry: Dictionary in walk_board.get("tile_metadata", {}).get("walk_costs_bp", []):
		if entry.get("cell", []) == [cell.x, cell.y]:
			return int(entry.get("cost_bp", 10000))
	return 10000


func _surface_kind(cell: Vector2i) -> String:
	var cost := _cost_bp(cell)
	if cost >= MUD_COST_BP:
		return "mud"
	if cost <= STONE_COST_BP:
		return "stone"
	return "earth"


func _blocked_at(cell: Vector2i) -> bool:
	return cell.x >= 0 and cell.y >= 0 and cell.x < board_width \
		and cell.y < board_height and terrain_rows[cell.y].substr(cell.x, 1) == "#"


func _bridge_at(cell: Vector2i) -> bool:
	# A low-cost stone throat between two blocked banks is the source bridge.
	# This is a visual classification of the pinned board, never a walk rule.
	return _surface_kind(cell) == "stone" and not _blocked_at(cell) \
		and _blocked_at(cell + Vector2i.LEFT) and _blocked_at(cell + Vector2i.RIGHT) \
		and not _blocked_at(cell + Vector2i.UP) and not _blocked_at(cell + Vector2i.DOWN)


func _draw_mud_surface(cell: Vector2i, polygon: PackedVector2Array) -> void:
	var g := _room_geometry()
	var center := _room_center(Vector2(cell))
	var w := float(g["half_width"])
	var h := float(g["half_height"])
	draw_colored_polygon(polygon, Color("#4d594a66"))
	var ripple := float(g["cell_size"]) * 0.19
	var drift := float(posmod(cell.x * 7 + cell.y * 3, 5) - 2) * h * 0.14
	draw_line(center + Vector2(-ripple, drift), center + Vector2(ripple * 0.44, drift),
		Color("#c4c8a096"), maxf(0.8, float(g["cell_size"]) / 74.0))
	draw_line(center + Vector2(-ripple * 0.28, drift + h * 0.24),
		center + Vector2(ripple * 0.79, drift + h * 0.24), Color("#849982a8"),
		maxf(0.7, float(g["cell_size"]) / 110.0))
	for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
		if _surface_kind(cell + direction) == "mud":
			continue
		var start := Vector2.ZERO
		var end := Vector2.ZERO
		if direction == Vector2i.UP:
			start = center + Vector2(-w, -h)
			end = center + Vector2(w, -h)
		elif direction == Vector2i.RIGHT:
			start = center + Vector2(w, -h)
			end = center + Vector2(w, h)
		elif direction == Vector2i.DOWN:
			start = center + Vector2(-w, h)
			end = center + Vector2(w, h)
		else:
			start = center + Vector2(-w, -h)
			end = center + Vector2(-w, h)
		draw_line(start, end, Color("#a39974c0"), maxf(1.0, float(g["cell_size"]) / 65.0))


func _draw_bridge_surface(cell: Vector2i, polygon: PackedVector2Array) -> void:
	var g := _room_geometry()
	var center := _room_center(Vector2(cell))
	var w := float(g["half_width"])
	var h := float(g["half_height"])
	draw_colored_polygon(polygon, Color("#b2a88b50"))
	for index: int in range(1, 4):
		var y := center.y - h + (2.0 * h * float(index) / 4.0)
		draw_line(Vector2(center.x - w * 0.78, y), Vector2(center.x + w * 0.78, y),
			Color("#413e32c0"), maxf(0.8, float(g["cell_size"]) / 90.0))
	for side: float in [-1.0, 1.0]:
		var x := center.x + side * w * 0.90
		draw_line(Vector2(x, center.y - h * 0.82), Vector2(x, center.y + h * 0.82),
			Color("#d0c4a1"), maxf(1.3, float(g["cell_size"]) / 48.0))
		draw_circle(Vector2(x, center.y - h * 0.82), maxf(1.0, float(g["cell_size"]) / 46.0),
			Color("#e0d0aa"))


func _draw_large_floor(cell: Vector2i) -> void:
	var g := _room_geometry()
	var polygon := board_cell_polygon(cell)
	var center := _room_center(Vector2(cell))
	var kind := _surface_kind(cell)
	var color := Color("#606a55") if _visual_height(cell) > 0 else \
		Color("#625743") if kind == "earth" else \
		Color("#777269") if kind == "stone" else Color("#59634e")
	draw_colored_polygon(polygon, color)
	var material := _depth_region("stone_floor" if kind == "stone" else "earth_floor")
	if _depth_atlas != null and not material.is_empty():
		var rect: Array = material["rect"]
		draw_texture_rect_region(_depth_atlas,
			Rect2(center - Vector2(g["half_width"], g["half_height"]),
				Vector2(g["cell_size"], g["cell_depth"])),
			Rect2(rect[0], rect[1], rect[2], rect[3]),
			Color("#aeb59f") if kind == "mud" else Color("#f2f1e8") if _visual_height(cell) > 0 else Color.WHITE)
	if kind == "mud":
		_draw_mud_surface(cell, polygon)
	elif _bridge_at(cell):
		_draw_bridge_surface(cell, polygon)
	if terrain_rows[cell.y].substr(cell.x, 1) == "#":
		draw_colored_polygon(polygon, Color("#252c278a"))
	_outline(polygon, Color("#364038a8"), maxf(0.85, float(g["cell_size"]) / 72.0))


func large_melee_threat_cells(actor_id: String) -> Array[Vector2i]:
	var result: Array[Vector2i] = []
	if not String(traversal_state.get("terminal_result", "")).is_empty():
		return result
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if String(actor.get("action_phase", "")) != "windup" \
			or String(actor.get("action_shape", "")) == "line_projectile":
		return result
	var source := [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))]
	var facing := [int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0))]
	var directions: Array[Vector2i] = []
	var all_adjacent := String(actor.get("action_shape", "")) == "adjacent_all"
	if all_adjacent:
		directions.assign([Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT])
	else:
		directions.append(Vector2i(facing[0], facing[1]))
	var range_cells := int(actor.get("action_range", 0))
	for direction: Vector2i in directions:
		for distance: int in range(1, range_cells + 1):
			var cell := [source[0] + direction.x * distance,
				source[1] + direction.y * distance]
			if SpatialHit.melee_contact(walk_board, source, cell, range_cells,
					bool(actor.get("action_step_contact", false)), [] if all_adjacent else facing):
				result.append(Vector2i(cell[0], cell[1]))
	return result


func _draw_threat_cells() -> void:
	for actor_id: String in traversal_state.get("actors", {}):
		var actor: Dictionary = traversal_state["actors"][actor_id]
		var color := Color("#e89775") if String(actor.get("side", "")) == "enemy" else Color("#e7cd8a")
		for cell: Vector2i in large_melee_threat_cells(actor_id):
			var polygon := board_cell_polygon(cell, 3.0)
			draw_colored_polygon(polygon, Color(color, 0.15))
			_outline(polygon, Color(color, 0.8), 1.3)


func _draw_terrace_faces() -> void:
	for y: int in range(board_height):
		for x: int in range(board_width):
			var cell := Vector2i(x, y)
			var level := _visual_height(cell)
			if level <= 0 or _visual_height(cell + Vector2i.DOWN) >= level:
				continue
			var left := depth_project(Vector2(x - 0.5, y + 0.5), 128.0 * level)
			var right := depth_project(Vector2(x + 0.5, y + 0.5), 128.0 * level)
			var base_left := depth_project(Vector2(x - 0.5, y + 0.5), 0)
			var base_right := depth_project(Vector2(x + 0.5, y + 0.5), 0)
			draw_colored_polygon(PackedVector2Array([left, right, base_right, base_left]), Color("#554636"))
			draw_line(left, right, Color("#c1a978"), 1.5)
			draw_line(base_left, base_right, Color("#222621"), 2.0)


func _draw_large_solid(cell: Vector2i) -> void:
	var foot := _room_center(Vector2(cell))
	var solid := depth_solid_geometry(cell)
	var outline: PackedVector2Array = solid["base"]
	var cap: PackedVector2Array = solid["cap"]
	var alpha := float(depth_occlusion_facts(cell, _large_solid_bounds(cell))["alpha"])
	var south_open := not _blocked_at(cell + Vector2i.DOWN)
	var west_open := not _blocked_at(cell + Vector2i.LEFT)
	var east_open := not _blocked_at(cell + Vector2i.RIGHT)
	if south_open:
		var face := PackedVector2Array([outline[3], outline[2], cap[2], cap[3]])
		draw_colored_polygon(face, Color(0.27, 0.27, 0.23, alpha))
		var mortar_left := outline[3].lerp(cap[3], 0.47)
		var mortar_right := outline[2].lerp(cap[2], 0.47)
		draw_line(mortar_left, mortar_right, Color(0.64, 0.60, 0.49, alpha * 0.67), 1.0)
		var joint := lerpf(0.28, 0.72, float(posmod(cell.x + cell.y, 3)) / 2.0)
		draw_line(mortar_left.lerp(mortar_right, joint), cap[3].lerp(cap[2], joint),
			Color(0.17, 0.20, 0.17, alpha * 0.80), 1.0)
	if west_open:
		draw_colored_polygon(PackedVector2Array([outline[0], outline[3], cap[3], cap[0]]),
			Color(0.32, 0.32, 0.27, alpha))
	if east_open:
		draw_colored_polygon(PackedVector2Array([outline[1], outline[2], cap[2], cap[1]]),
			Color(0.24, 0.26, 0.23, alpha))
	draw_colored_polygon(cap, Color(0.39, 0.41, 0.35, alpha))
	var material := _depth_region("stone_floor")
	if _depth_atlas != null and not material.is_empty():
		var rect: Array = material["rect"]
		draw_texture_rect_region(_depth_atlas, Rect2(cap[0], cap[2] - cap[0]),
			Rect2(rect[0], rect[1], rect[2], rect[3]), Color(0.78, 0.77, 0.68, alpha))
	_outline(cap, Color(0.22, 0.26, 0.22, alpha * 0.53),
		maxf(0.7, float(_room_geometry()["cell_size"]) / 90.0))
	if south_open:
		draw_line(cap[3], cap[2], Color(0.81, 0.75, 0.59, alpha), 1.4)
	if west_open:
		draw_line(cap[0], cap[3], Color(0.74, 0.73, 0.62, alpha), 1.2)
	if east_open:
		draw_line(cap[1], cap[2], Color(0.19, 0.25, 0.20, alpha), 1.1)
	var asset := _large_prop_name(cell)
	if not asset.is_empty():
		_draw_depth_asset(asset, foot, alpha)


func _large_prop_name(cell: Vector2i) -> String:
	if cell in [Vector2i(7, 2), Vector2i(10, 2), Vector2i(5, 4),
			Vector2i(10, 7), Vector2i(4, 9), Vector2i(15, 8), Vector2i(12, 5)]:
		return "tomb_a" if posmod(cell.x + cell.y, 2) == 0 else "tomb_b"
	if cell in [Vector2i(7, 5), Vector2i(10, 5)]:
		return "stone_lantern"
	if cell in [Vector2i(12, 3), Vector2i(5, 8)]:
		return "broken_fence"
	if cell == Vector2i(11, 2):
		return "shrine"
	return ""


func _large_solid_bounds(cell: Vector2i) -> Rect2:
	var width := float(_room_geometry()["cell_size"])
	var foot := _room_center(Vector2(cell))
	var bounds := Rect2(foot - Vector2(width * 0.5, width), Vector2(width, width * 1.2))
	var asset := _large_prop_name(cell)
	if not asset.is_empty():
		var asset_bounds := _depth_asset_rect(asset, foot)
		if asset_bounds.has_area():
			bounds = bounds.merge(asset_bounds)
	return bounds


func _depth_solid_items() -> Array[Dictionary]:
	var items: Array[Dictionary] = []
	for y: int in range(board_height):
		for x: int in range(board_width):
			if terrain_rows[y].substr(x, 1) != "#":
				continue
			var cell := Vector2i(x, y)
			items.append({"kind": "large_solid", "cell": cell, "last": cell,
				"asset": _large_prop_name(cell),
				"depth": _depth_key(Vector2(cell), float(_visual_height(cell)) * 128.0),
				"tie": "s%03d" % (y * board_width + x)})
	return items


func depth_solid_geometry(cell: Vector2i) -> Dictionary:
	if cell.x < 0 or cell.y < 0 or cell.x >= board_width or cell.y >= board_height \
			or terrain_rows[cell.y].substr(cell.x, 1) != "#":
		return {}
	var base := board_cell_polygon(cell, 2.0)
	var cap := PackedVector2Array()
	var rise := Vector2(0, -float(_room_geometry()["cell_size"]) * 0.30)
	for point: Vector2 in base:
		cap.append(point + rise)
	return {"base": base, "cap": cap, "visual_volume_only": true,
		"front_face": PackedVector2Array([base[3], base[2], cap[2], cap[3]]),
		"pick_polygon": PackedVector2Array([cap[0], cap[1], base[2], base[3]])}


func _depth_pick_occluded(point: Vector2, depth: float, actor_id: String = "") -> bool:
	for item: Dictionary in _depth_solid_items():
		if float(item["depth"]) < depth:
			continue
		var cell: Vector2i = item["cell"]
		var solid := depth_solid_geometry(cell)
		var foot := _room_center(Vector2(cell))
		var asset := String(item["asset"])
		var bounds := _large_solid_bounds(cell)
		if not actor_id.is_empty() and (depth_occlusion_facts(cell, bounds)["actors"] as Array).has(actor_id):
			continue
		if Geometry2D.is_point_in_polygon(point, solid["pick_polygon"]):
			return true
		if not asset.is_empty() and _depth_asset_has_ink(asset, foot, point):
			return true
	return false


func _draw() -> void:
	_room_phase_labels.clear()
	draw_rect(Rect2(Vector2.ZERO, size), Color("#14201c"))
	if _grave_backdrop != null:
		draw_texture_rect(_grave_backdrop, Rect2(Vector2.ZERO, size), false, Color("#656f69"))
	draw_rect(Rect2(Vector2.ZERO, size), Color("#18221caa"))
	if board_width != 18 or board_height != 12 or terrain_rows.size() != 12:
		return
	_height_occupancy = traversal_state.get("occupancy", [])
	_height_actors = traversal_state.get("actors", {})
	var surfaces := depth_surface_facts()
	for surface: Dictionary in surfaces:
		var cell: Vector2i = surface["cell"]
		if _visual_height(cell) == 0:
			_draw_large_floor(cell)
	_draw_terrace_faces()
	for surface: Dictionary in surfaces:
		var cell: Vector2i = surface["cell"]
		if _visual_height(cell) > 0:
			_draw_large_floor(cell)
	_draw_stair_links()
	_draw_walk_cue()
	_draw_threat_cells()
	var items: Array[Dictionary] = []
	for y: int in range(board_height):
		for x: int in range(board_width):
			if terrain_rows[y].substr(x, 1) == "#":
				var cell := Vector2i(x, y)
				items.append({"kind": "solid", "cell": cell,
					"depth": _depth_key(Vector2(cell), float(_visual_height(cell)) * 128.0),
					"tie": "s%03d" % (y * board_width + x)})
	for actor: Dictionary in actor_facts:
		var pose := depth_actor_pose(String(actor.get("unit_id", "")))
		if not pose.is_empty():
			items.append({"kind": "actor", "fact": actor,
				"depth": _depth_key(pose["cell"], float(pose["z"])) + 0.01,
				"tie": "a" + String(actor.get("unit_id", ""))})
	items.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		if not is_equal_approx(float(a["depth"]), float(b["depth"])):
			return a["depth"] < b["depth"]
		return String(a["tie"]) < String(b["tie"]))
	for item: Dictionary in items:
		if item["kind"] == "actor":
			_draw_room_actor(item["fact"])
		else:
			_draw_large_solid(item["cell"])
	_draw_projectiles()
	_draw_room_impacts()
	for actor: Dictionary in actor_facts:
		if String(actor.get("action_shape", "")) == "line_projectile":
			_draw_height_windup_ray(actor)
	_draw_phase_labels()
	_draw_prepared_card_stack()
	_draw_depth_orientation()


func _draw_height_windup_ray(actor: Dictionary) -> void:
	var id := String(actor.get("unit_id", ""))
	var canonical: Dictionary = traversal_state.get("actors", {}).get(id, {})
	if canonical.is_empty() or String(canonical.get("action_phase", "")) != "windup":
		return
	var source := [int(canonical.get("cell_x", 0)), int(canonical.get("cell_y", 0))]
	var direction := Vector2i(int(canonical.get("action_facing_x", 0)),
		int(canonical.get("action_facing_y", 0)))
	if absi(direction.x) + absi(direction.y) != 1:
		return
	var range_cells := int(canonical.get("action_range", 0))
	var z0 := SpatialHit.height_z(walk_board, source) + SpatialHit.MUZZLE_Z
	var shot := {"x": source[0], "y": source[1], "dx": direction.x, "dy": direction.y,
		"owner_id": id, "owner_side": String(canonical.get("side", "")),
		"z0": z0, "dz": int(canonical.get("action_aim_z", z0)) - z0,
		"aim_distance": maxi(1, int(canonical.get("action_aim_distance", range_cells))),
		"travelled": 0}
	var ink := Color("#f0aa82") if shot["owner_side"] == "enemy" else Color("#badccc")
	for _step: int in range_cells:
		var contact := SpatialHit.projectile_step(walk_board, shot, _height_occupancy, _height_actors)
		if not bool(contact.get("ok", false)):
			break
		var u := float(contact.get("num", 1)) / maxf(1, float(contact.get("den", 1)))
		var current := Vector2(int(shot["x"]), int(shot["y"]))
		var aim := float(shot["aim_distance"])
		var z_start := float(z0) + float(shot["dz"]) * float(shot["travelled"]) / aim
		var z_end := float(z0) + float(shot["dz"]) * (float(shot["travelled"]) + u) / aim
		var start_point := height_ray_point(current, z_start)
		var end_point := height_ray_point(current + Vector2(direction) * u, z_end)
		draw_line(start_point, end_point, Color("#131b16"), 3.0, true)
		draw_line(start_point, end_point, ink, 1.4, true)
		if bool(contact.get("blocked", false)) or not String(contact.get("target_id", "")).is_empty():
			break
		shot["x"] = contact["next_cell"][0]
		shot["y"] = contact["next_cell"][1]
		shot["travelled"] = int(shot["travelled"]) + 1


func d01_projectile_motion(projectile: Dictionary) -> Dictionary:
	var motion := height_projectile_motion(projectile)
	motion["blocked"] = false
	motion["source"] = "height_ray_query"
	return motion
