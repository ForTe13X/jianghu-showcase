extends "res://labs/combat_rt_lab/presentation/escort_depth_board.gd"
## Zero-yaw grave compound. Only the approved source cells accept gameplay picks.

const D01_ROOT := "res://labs/combat_rt_lab/assets/d01_world_depth_v1/"
const D01Icons = preload("res://labs/combat_rt_lab/presentation/d01_world_technique_icons.gd")
const GRAVE_BACKDROP := "res://labs/skeleton_lab/assets/encounter_tiles/mass_grave_wilderness_688x384.png"
var _grave_backdrop: Texture2D
var _d01_canvas_size := Vector2.ZERO


## Full display scale is independent of the smaller draft clipping rectangle.
## All projections and picks remain local to this same source-backed canvas.
func configure_live_viewport(safe_rect: Rect2, canvas_size: Vector2) -> void:
	if not safe_rect.has_area() or canvas_size.x <= 0 or canvas_size.y <= 0: return
	_d01_canvas_size = canvas_size
	set_anchors_preset(Control.PRESET_TOP_LEFT)
	position = safe_rect.position
	size = safe_rect.size
	clip_contents = true
	queue_redraw()


func _d01_display_scale() -> float:
	var display := _d01_canvas_size if not _d01_canvas_size.is_zero_approx() else size
	return maxf(0.5, minf(display.x / 640.0, display.y / 360.0))


func order_cell_at_local_point(point: Vector2) -> Vector2i:
	if not _d01_canvas_size.is_zero_approx() and not Rect2(Vector2.ZERO, size).has_point(point):
		return Vector2i(-1, -1)
	return super.order_cell_at_local_point(point)


func _actor_at_local_point(point: Vector2) -> String:
	if not _d01_canvas_size.is_zero_approx() and not Rect2(Vector2.ZERO, size).has_point(point):
		return ""
	return super._actor_at_local_point(point)


func _ready() -> void:
	super._ready()
	_depth_atlas = null
	_depth_pick_image = null
	_depth_regions.clear()
	if ResourceLoader.exists(D01_ROOT + "production_atlas.png"):
		_depth_atlas = load(D01_ROOT + "production_atlas.png") as Texture2D
		_depth_pick_image = _depth_atlas.get_image()
		if _depth_pick_image != null and _depth_pick_image.is_compressed():
			_depth_pick_image.decompress()
	if FileAccess.file_exists(D01_ROOT + "manifest.json"):
		var manifest: Variant = JSON.parse_string(FileAccess.get_file_as_string(D01_ROOT + "manifest.json"))
		if manifest is Dictionary:
			_depth_regions = (manifest.get("regions", {}) as Dictionary).duplicate(true)
	if ResourceLoader.exists(GRAVE_BACKDROP):
		_grave_backdrop = load(GRAVE_BACKDROP) as Texture2D
	for pose: String in ["", "_attack", "_hit", "_down"]:
		var path := SPRITE_ROOT + "grave_robber" + pose + ".png"
		if ResourceLoader.exists(path):
			_room_textures["escort_looter" + pose] = load(path)
	queue_redraw()


func _room_geometry() -> Dictionary:
	var factor := _d01_display_scale()
	var canvas := (_d01_canvas_size if not _d01_canvas_size.is_zero_approx() else size) / factor
	var width := minf(72.0, minf((canvas.x - 216.0) / maxi(1, board_width),
		(canvas.y - 120.0) / (maxi(1, board_height) * 5.0 / 9.0))) * factor
	width = maxf(2.0, width)
	width = minf(width, maxf(2.0, (size.x - 24 * factor) / maxi(1, board_width)))
	var depth := width * 5.0 / 9.0
	var board_size := Vector2(board_width * width, board_height * depth)
	var origin := Vector2((size.x - board_size.x) * 0.5, size.y - 44 * factor - board_size.y)
	return {"mode": "orthogonal_depth", "height_projection": "flat_source_with_scenic_volume",
		"cell_size": width, "cell_depth": depth, "height_rise": width * 0.45,
		"half_width": width * 0.5, "half_height": depth * 0.5,
		"origin": origin, "board_rect": Rect2(origin, board_size),
		"play_safe_rect": Rect2(Vector2(12, 58) * factor,
			Vector2(size.x - 24 * factor, size.y - 88 * factor))}


func _room_character_size() -> Vector2:
	var width := float(_room_geometry()["cell_size"])
	return Vector2(width * 0.52, width * 0.75)


func d01_display_tick() -> int:
	return int(traversal_state.get("spatial_tick", traversal_state.get("combat_tick", combat_tick)))


func _d01_actor_cell(actor: Dictionary) -> Vector2:
	var cell := Vector2(int(actor.get("cell_x", 0)), int(actor.get("cell_y", 0)))
	if not bool(actor.get("is_moving", false)):
		return cell
	var start := int(actor.get("move_start_tick", 0))
	var finish := int(actor.get("move_finish_tick", start))
	var progress := clampf(float(d01_display_tick() - start) / maxi(1, finish - start), 0, 1)
	return Vector2(int(actor.get("move_from_x", cell.x)), int(actor.get("move_from_y", cell.y))).lerp(
		Vector2(int(actor.get("move_to_x", cell.x)), int(actor.get("move_to_y", cell.y))), progress)


func depth_actor_pose(actor_id: String) -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if actor.is_empty():
		return {}
	return {"cell": _d01_actor_cell(actor), "z": 0.0,
		"source": "visual_walk_interpolation" if bool(actor.get("is_moving", false)) else "canonical_standing_cell"}


func _midpoint_sprite_point(actor: Dictionary) -> Vector2:
	return _room_center(_d01_actor_cell(actor))


func d01_action_label(actor_id: String) -> String:
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	var phase := String(actor.get("action_phase", "idle"))
	if actor.get("action_support_kind", "") == "self_shield":
		return "凝气护体" if phase == "windup" else "护体生效" if phase == "active" else "护体收势"
	if phase == "windup":
		var elapsed := d01_display_tick() - int(actor.get("action_start_tick", -1))
		var live := not bool(actor.get("is_downed", false)) and not bool(actor.get("is_escaped", false)) \
			and String(traversal_state.get("terminal_result", "")).is_empty() \
			and String(traversal_state.get("pending_terminal_result", "")).is_empty()
		if live and bool(actor.get("action_can_counter", false)) \
				and elapsed >= int(actor.get("action_counter_window_start", -1)) \
				and elapsed < int(actor.get("action_counter_window_end", -1)):
			return "破招窗"
		return "起手"
	return "出招" if phase == "active" else "收势" if phase == "recovery" else "受制" if phase == "hard_cc" else ""


func _is_wall_cell(_cell: Vector2i) -> bool:
	return false # The source's two blocked grave markers are short standalone tombs.


func _prepared_icon_kind(skill_id: String) -> String:
	return D01Icons.kind_for_skill(skill_id)


func _draw_prepared_card_stack() -> void:
	var stack := prepared_card_stack_facts()
	if not bool(stack.get("visible", false)):
		return
	var scale_factor := float(stack["scale"])
	var bounds: Rect2 = stack["bounds"]
	if absf(float(stack.get("horizontal_shift", 0))) > 0.1:
		var anchor: Vector2 = stack["foot"] - Vector2(0, _room_character_size().y + 5 * scale_factor)
		draw_line(Vector2(bounds.get_center().x, bounds.end.y), anchor, Color("#c4b28e88"), scale_factor, true)
	var cards: Array = stack["cards"]
	for index: int in range(cards.size() - 1, -1, -1):
		var card: Dictionary = cards[index]
		var rect: Rect2 = card["rect"]
		var current := bool(card["current"])
		draw_rect(rect.grow(scale_factor), Color("#0d1715"))
		draw_rect(rect, Color("#e5b362") if current else Color("#7e8c83"))
		draw_rect(rect.grow(-scale_factor), Color("#152624"))
		var texture := D01Icons.texture_for_skill(String(card["skill_id"]))
		if texture != null:
			draw_texture_rect(texture, Rect2(rect.position + Vector2(2, 2) * scale_factor,
				Vector2(14, 14) * scale_factor), false, Color.WHITE if current else Color("#a3b0a4"))
		elif traversal_state.get("skills", {}).get(String(card["skill_id"]), {}).get("support_profile", {}).get("kind", "") == "self_shield":
			# Original line motif, drawn independently from any concept pixels.
			var center := rect.position + Vector2(9, 9) * scale_factor
			var points := PackedVector2Array([center + Vector2(-5, -5) * scale_factor,
				center + Vector2(5, -5) * scale_factor, center + Vector2(4, 2) * scale_factor,
				center + Vector2(0, 6) * scale_factor, center + Vector2(-4, 2) * scale_factor])
			_outline(points, Color("#b6d5ce"), scale_factor)
			draw_line(center - Vector2(0, 3) * scale_factor, center + Vector2(0, 3) * scale_factor, Color("#d9d8a0"), scale_factor)
		if current:
			draw_string(ROOM_FONT, rect.position + Vector2(6, 20) * scale_factor,
				"X" if _roles_controller_hints else "L", HORIZONTAL_ALIGNMENT_LEFT, -1, int(8 * scale_factor), Color("#e9d89e"))


func _depth_solid_items() -> Array[Dictionary]:
	var items: Array[Dictionary] = []
	for y: int in range(board_height):
		for x: int in range(board_width):
			if terrain_rows[y].substr(x, 1) == "#":
				items.append({"kind": "tomb", "cell": Vector2i(x, y), "last": Vector2i(x, y),
					"asset": "tomb_a" if x == 0 else "tomb_b", "depth": _depth_key(Vector2(x, y), 0),
					"tie": "s%03d" % (y * board_width + x)})
	return items


func depth_solid_geometry(cell: Vector2i) -> Dictionary:
	if cell.x < 0 or cell.y < 0 or cell.x >= board_width or cell.y >= board_height \
			or terrain_rows[cell.y].substr(cell.x, 1) != "#":
		return {}
	var base := board_cell_polygon(cell, 2.0)
	var cap := PackedVector2Array()
	var up := Vector2(0, -float(_room_geometry()["cell_size"]) * 0.50)
	for point: Vector2 in base:
		cap.append(point + up)
	return {"base": base, "cap": cap, "visual_volume_only": true,
		"front_face": PackedVector2Array([base[2], base[3], cap[3], cap[2]]),
		"pick_polygon": PackedVector2Array([cap[0], cap[1], base[2], base[3]])}


func _depth_pick_occluded(point: Vector2, depth: float, actor_id: String = "") -> bool:
	for item: Dictionary in _depth_solid_items():
		if float(item["depth"]) < depth:
			continue
		var cell: Vector2i = item["cell"]
		var foot := _room_center(Vector2(cell))
		var bounds := _depth_asset_rect(String(item["asset"]), foot)
		if not actor_id.is_empty() and (depth_occlusion_facts(cell, bounds)["actors"] as Array).has(actor_id):
			continue
		if _depth_asset_has_ink(String(item["asset"]), foot, point):
			return true
		if _depth_atlas == null and Geometry2D.is_point_in_polygon(point, depth_solid_geometry(cell)["pick_polygon"]):
			return true
	return false


func d01_windup_segments(actor_id: String) -> Array[Dictionary]:
	# The flat ruleset stops a released blade on the next nonwalkable cell or
	# opposing occupant. This projection reads the pinned facing, never future input.
	var segments: Array[Dictionary] = []
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if actor.is_empty() or String(actor.get("action_phase", "")) != "windup" \
			or String(actor.get("action_shape", "")) != "line_projectile" \
			or not String(traversal_state.get("terminal_result", "")).is_empty():
		return segments
	var facing := Vector2i(int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0)))
	if absi(facing.x) + absi(facing.y) != 1:
		return segments
	var cell := Vector2i(int(actor["cell_x"]), int(actor["cell_y"]))
	for _step: int in range(int(actor.get("action_range", 0))):
		var next := cell + facing
		var blocked := not HeightGrid.is_walkable(walk_board, [next.x, next.y])
		var occupant := HeightGrid.occupant_at(traversal_state.get("occupancy", []), [next.x, next.y])
		var target: Dictionary = traversal_state.get("actors", {}).get(occupant, {})
		var contact := not target.is_empty() and String(target.get("side", "")) != String(actor.get("side", "")) \
			and not bool(target.get("is_downed", false)) and not bool(target.get("is_escaped", false))
		segments.append({"from": Vector2(cell), "to": Vector2(cell).lerp(Vector2(next), 0.5) if blocked else Vector2(next),
			"blocked": blocked, "target_id": occupant if contact else "", "source": "flat_pinned_cardinal"})
		if blocked or contact:
			break
		cell = next
	return segments


func d01_projectile_motion(projectile: Dictionary) -> Dictionary:
	var cell: Array = projectile.get("cell", [0, 0])
	var facing := Vector2(float(projectile.get("facing_x", 0)), float(projectile.get("facing_y", 0)))
	var period := maxi(1, int(projectile.get("ticks_per_cell", 1)))
	var progress := clampf(1.0 - float(int(projectile.get("next_tick", combat_tick)) - combat_tick) / period, 0, 1)
	var next := Vector2i(int(cell[0]) + int(facing.x), int(cell[1]) + int(facing.y))
	var blocked := not HeightGrid.is_walkable(walk_board, [next.x, next.y])
	if blocked:
		progress = minf(progress, 0.5)
	var factor := float(_room_geometry()["cell_size"]) / 72.0
	return {"point": _room_center(Vector2(cell[0], cell[1]) + facing * progress) - Vector2(0, 16 * factor),
		"direction": board_direction_screen(facing), "progress": progress, "blocked": blocked,
		"source": "flat_projectile_ledger"}


func _draw_height_windup_ray(actor: Dictionary) -> void:
	var factor := float(_room_geometry()["cell_size"]) / 72.0
	var color := Color("#ed957a") if String(actor.get("side", "")) == "enemy" else Color("#b5d8c3")
	for segment: Dictionary in d01_windup_segments(String(actor.get("unit_id", ""))):
		var start := _room_center(segment["from"]) - Vector2(0, 16 * factor)
		var end := _room_center(segment["to"]) - Vector2(0, 16 * factor)
		draw_line(start, end, Color("#0b1815"), 3.5 * factor, true)
		draw_line(start, end, color, 1.3 * factor, true)
		if bool(segment["blocked"]):
			for diagonal: Vector2 in [Vector2(1, 1), Vector2(-1, 1)]:
				draw_line(end - diagonal * 3 * factor, end + diagonal * 3 * factor, color, 1.3 * factor, true)


func _draw_projectiles() -> void:
	var factor := float(_room_geometry()["cell_size"]) / 72.0
	for projectile: Dictionary in projectile_facts:
		var motion := d01_projectile_motion(projectile)
		var point: Vector2 = motion["point"]
		var direction: Vector2 = motion["direction"]
		draw_line(point - direction * 13 * factor, point, Color("#0c1916"), 4 * factor, true)
		draw_line(point - direction * 13 * factor, point, Color("#e8e1be"), 1.8 * factor, true)


func _draw_threat_cells() -> void:
	for actor_id: String in traversal_state.get("actors", {}):
		var actor: Dictionary = traversal_state["actors"][actor_id]
		if String(actor.get("action_phase", "")) != "windup" \
				or String(actor.get("action_shape", "")) == "line_projectile" \
				or not String(traversal_state.get("terminal_result", "")).is_empty():
			continue
		var source := Vector2i(int(actor["cell_x"]), int(actor["cell_y"]))
		var facing := Vector2i(int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0)))
		var cells: Array[Vector2i] = []
		if String(actor.get("action_shape", "")) == "adjacent_all":
			for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
				cells.append(source + direction)
		else:
			for distance: int in range(1, int(actor.get("action_range", 0)) + 1):
				cells.append(source + facing * distance)
		var color := Color("#e89775") if String(actor.get("side", "")) == "enemy" else Color("#e7cd8a")
		for cell: Vector2i in cells:
			if not HeightGrid.is_walkable(walk_board, [cell.x, cell.y]):
				continue
			var polygon := board_cell_polygon(cell, 3.0)
			draw_colored_polygon(polygon, Color(color, 0.15))
			_outline(polygon, Color(color, 0.8), 1.3)


func _draw_room_actor(actor: Dictionary) -> void:
	var before := _room_phase_labels.size()
	super._draw_room_actor(actor)
	if actor.has("action_support_kind"):
		var foot := _actor_foot(actor)
		var factor := float(_room_geometry()["cell_size"]) / 72.0
		var charging: bool = actor.get("action_support_kind", "") == "self_shield" \
			and actor.get("action_phase", "") == "windup"
		if charging or int(actor.get("shield", 0)) > 0:
			draw_arc(foot - Vector2(0, 20 * factor), 21 * factor,
				-PI * 0.85, PI * 0.85, 20, Color("#d9d8a0") if charging else Color("#9bbdb8"), 1.4 * factor, true)
		if int(actor.get("shield", 0)) > 0:
			draw_string(ROOM_FONT, foot + Vector2(10, -5) * factor, "盾%d" % int(actor["shield"]),
				HORIZONTAL_ALIGNMENT_LEFT, -1, maxi(8, int(10 * factor)), Color("#b6d5ce"))
	if _room_phase_labels.size() > before:
		var label: Dictionary = _room_phase_labels.back()
		label["text"] = d01_action_label(String(actor.get("unit_id", "")))
		if String(label["text"]) == "破招窗":
			label["color"] = Color("#f4d08c")


func _draw_room_actor_ground_mark(actor: Dictionary, foot: Vector2, width: float) -> void:
	var factor := width / 36.0
	draw_set_transform(foot, 0, Vector2(1, 0.35))
	draw_circle(Vector2.ZERO, 10 * factor, Color("#0d151482"))
	draw_set_transform(Vector2.ZERO)
	var actor_id := String(actor.get("unit_id", ""))
	var marker := midpoint_actor_marker(actor_id)
	if not bool(marker.get("visible", false)):
		return
	var center: Vector2 = marker["current_point"]
	if actor_id == "player":
		_outline(_diamond(center, 5 * factor), Color("#9cc9cf"), 1.2 * factor)
		var heading := board_direction_screen(Vector2(float(actor.get("facing_x", 0)), float(actor.get("facing_y", 0))))
		var tip := center + heading * 12 * factor
		var side := heading.orthogonal() * 3 * factor
		draw_colored_polygon(PackedVector2Array([tip, tip - heading * 5 * factor + side, tip - heading * 5 * factor - side]), Color("#e7d599"))
	if actor_id == selected_target_id:
		var polygon := _diamond(center, 7 * factor)
		for index: int in [0, 2]:
			draw_line(polygon[index].lerp(polygon[(index + 3) % 4], 0.22), polygon[index], Color("#e2b96a"), 1.6 * factor)
			draw_line(polygon[index], polygon[index].lerp(polygon[(index + 1) % 4], 0.22), Color("#e2b96a"), 1.6 * factor)


func _draw() -> void:
	_room_phase_labels.clear()
	draw_rect(Rect2(Vector2.ZERO, size), Color("#19231f"))
	if _grave_backdrop != null:
		draw_texture_rect(_grave_backdrop, Rect2(Vector2.ZERO, size), false, Color("#6c716b"))
	draw_rect(Rect2(Vector2.ZERO, size), Color("#12221b77"))
	if board_width <= 0 or terrain_rows.size() != board_height:
		return
	var g := _room_geometry()
	var footprint: Rect2 = g["board_rect"]
	draw_rect(footprint.grow(5), Color("#1c2018"))
	_draw_grave_surround()
	for surface: Dictionary in depth_surface_facts():
		var cell: Vector2i = surface["cell"]
		var polygon := board_cell_polygon(cell)
		var center := _room_center(Vector2(cell))
		var region := _depth_region("stone_floor" if cell.y in [0, 5] else "earth_floor")
		draw_colored_polygon(polygon, Color("#76694d") if cell.y in [0, 5] else Color("#665b43"))
		if _depth_atlas != null and not region.is_empty():
			var rect: Array = region["rect"]
			draw_texture_rect_region(_depth_atlas, Rect2(center - Vector2(g["half_width"], g["half_height"]),
				Vector2(g["cell_size"], g["cell_depth"])), Rect2(rect[0], rect[1], rect[2], rect[3]), Color.WHITE)
		_outline(polygon, Color("#262b23dc"), maxf(1.0, float(g["cell_size"]) / 72.0))
	_draw_walk_cue()
	_draw_threat_cells()
	var items := _depth_solid_items()
	for actor: Dictionary in actor_facts:
		var pose := depth_actor_pose(String(actor.get("unit_id", "")))
		if not pose.is_empty():
			items.append({"kind": "actor", "fact": actor,
				"depth": _depth_key(pose["cell"], float(pose["z"])) + 0.01,
				"tie": "a" + String(actor.get("unit_id", ""))})
	items.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return a["depth"] < b["depth"] if not is_equal_approx(float(a["depth"]), float(b["depth"])) else String(a["tie"]) < String(b["tie"]))
	for item: Dictionary in items:
		if item["kind"] == "actor":
			_draw_room_actor(item["fact"])
		else:
			var cell: Vector2i = item["cell"]
			var foot := _room_center(Vector2(cell))
			var bounds := _depth_asset_rect(String(item["asset"]), foot)
			var alpha := float(depth_occlusion_facts(cell, bounds)["alpha"])
			draw_colored_polygon(board_cell_polygon(cell, 2), Color("#363b2d"))
			_outline(board_cell_polygon(cell, 2), Color("#a29873"), 1.0)
			_draw_depth_asset(String(item["asset"]), foot, alpha)
	_draw_projectiles()
	_draw_room_impacts()
	for actor: Dictionary in actor_facts:
		if String(actor.get("action_shape", "")) == "line_projectile":
			_draw_height_windup_ray(actor)
	_draw_phase_labels()
	_draw_prepared_card_stack()
	_draw_depth_orientation()


func _draw_grave_surround() -> void:
	var g := _room_geometry()
	var board: Rect2 = g["board_rect"]
	var width := float(g["cell_size"])
	# Decorations are deliberately outside the source footprint, without grid
	# lines, landing markers or paths that promise additional traversable cells.
	# The generated grass region retains a red matte defect and is not placed.
	for row: int in [1, 3, 5]:
		var y := board.position.y + (row + 0.55) * float(g["cell_depth"])
		_draw_depth_asset("tomb_b", Vector2(board.position.x - width * 0.82, y))
		_draw_depth_asset("tomb_a", Vector2(board.end.x + width * 0.86, y + width * 0.10))
	_draw_depth_asset("broken_fence", Vector2(board.position.x - width * 0.55, board.end.y - width * 0.30))
	_draw_depth_asset("broken_fence", Vector2(board.end.x + width * 0.58, board.end.y - width * 0.72))
	_draw_depth_asset("shrine", Vector2(board.end.x + width * 1.02, board.position.y + width * 0.75))
	for foot: Vector2 in [Vector2(board.position.x - width * 0.70, board.position.y + width * 1.68),
		Vector2(board.end.x + width * 0.71, board.position.y + width * 2.62)]:
		draw_set_transform(foot, 0, Vector2(1, 0.45))
		draw_circle(Vector2.ZERO, width * 0.49, Color("#d2a34815"))
		draw_set_transform(Vector2.ZERO)
		_draw_depth_asset("stone_lantern", foot)
