extends "res://labs/combat_rt_lab/presentation/escort_midpoint_board.gd"
## Unrotated orthographic 2.5D skin. Geometry is a projection, never hit authority.

const DEPTH_ROOT := "res://labs/combat_rt_lab/assets/escort_depth_v1/"
var _depth_atlas: Texture2D
var _depth_pick_image: Image
var _depth_regions: Dictionary = {}


func _init() -> void:
	orthogonal_projection = true
	orthogonal_depth_projection = true


func _ready() -> void:
	super._ready()
	if ResourceLoader.exists(DEPTH_ROOT + "production_atlas.png"):
		_depth_atlas = load(DEPTH_ROOT + "production_atlas.png")
		_depth_pick_image = _depth_atlas.get_image()
		if _depth_pick_image != null and _depth_pick_image.is_compressed():
			_depth_pick_image.decompress()
	if FileAccess.file_exists(DEPTH_ROOT + "manifest.json"):
		var manifest: Variant = JSON.parse_string(FileAccess.get_file_as_string(DEPTH_ROOT + "manifest.json"))
		if manifest is Dictionary:
			var regions: Variant = manifest.get("regions", {})
			if regions is Dictionary:
				_depth_regions = regions.duplicate(true)
			elif regions is Array:
				for region: Dictionary in regions:
					_depth_regions[String(region.get("id", region.get("name", "")))] = region.duplicate(true)


func _room_geometry() -> Dictionary:
	var scale_factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	var canvas := size / scale_factor
	var width := floorf(minf((canvas.x - 204.0) / maxi(1, board_width),
		(canvas.y - 135.0) / (maxi(1, board_height) * 0.75))) * scale_factor
	width = maxf(2.0, width)
	var depth := width * 0.75
	var board_size := Vector2(board_width * width, board_height * depth)
	var origin := Vector2((size.x - board_size.x) * 0.5, size.y - 35.0 * scale_factor - board_size.y)
	return {"mode": "orthogonal_depth", "height_projection": "absolute_z", "cell_size": width,
		"cell_depth": depth, "height_rise": width * 0.5, "half_width": width * 0.5,
		"half_height": depth * 0.5, "origin": origin, "board_rect": Rect2(origin, board_size),
		"play_safe_rect": Rect2(Vector2(100, 50) * scale_factor,
			Vector2(size.x - 200 * scale_factor, size.y - 77 * scale_factor))}


func depth_project(cell: Vector2, z_128: float) -> Vector2:
	return height_ray_point(cell, z_128)


func _room_character_size() -> Vector2:
	var width := float(_room_geometry()["cell_size"])
	return Vector2(width * 0.64, width * 0.92)


func _depth_live_body_rects() -> Array[Dictionary]:
	var bodies: Array[Dictionary] = []
	var actors: Dictionary = traversal_state.get("actors", {})
	var ids: Array = actors.keys()
	ids.sort()
	for actor_id: String in ids:
		var actor: Dictionary = actors[actor_id]
		if bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)):
			continue
		bodies.append({"actor_id": actor_id, "rect": depth_actor_hit_rect(actor)})
	return bodies


func _depth_place_copy(preferred: Rect2, offsets: Array[Vector2], obstacles: Array[Rect2]) -> Rect2:
	var safe: Rect2 = _room_geometry()["play_safe_rect"]
	var scale_factor := maxf(0.5, size.x / 640.0)
	var best := preferred
	var best_overlap := INF
	for offset: Vector2 in offsets:
		var candidate := Rect2(preferred.position + offset, preferred.size)
		candidate.position.x = clampf(candidate.position.x, safe.position.x, safe.end.x - candidate.size.x)
		candidate.position.y = clampf(candidate.position.y, safe.position.y, safe.end.y - candidate.size.y)
		var overlap := 0.0
		for obstacle: Rect2 in obstacles:
			var intersection := candidate.grow(2 * scale_factor).intersection(obstacle)
			overlap += intersection.get_area()
		if overlap <= 0.0:
			return candidate
		if overlap < best_overlap:
			best = candidate
			best_overlap = overlap
	# Dense crowds retain every cue. This bounded local fallback chooses the
	# smallest obstruction; it never hides a queue or changes an actor's state.
	return best


func prepared_card_stack_facts() -> Dictionary:
	var stack := super.prepared_card_stack_facts()
	if not bool(stack.get("visible", false)):
		return stack
	var obstacles: Array[Rect2] = []
	for body: Dictionary in _depth_live_body_rects():
		obstacles.append(body["rect"])
	var original: Rect2 = stack["bounds"]
	var stride := original.size.x + 8.0 * float(stack["scale"])
	var offsets: Array[Vector2] = [Vector2.ZERO]
	for distance: int in range(1, 5):
		offsets.append(Vector2(-stride * distance, 0))
		offsets.append(Vector2(stride * distance, 0))
	var placed := _depth_place_copy(original, offsets, obstacles)
	var shift := placed.position - original.position
	for card: Dictionary in stack["cards"]:
		var rect: Rect2 = card["rect"]
		rect.position += shift
		card["rect"] = rect
	stack["bounds"] = placed
	stack["horizontal_shift"] = shift.x
	return stack


func _draw_prepared_card_stack() -> void:
	var stack := prepared_card_stack_facts()
	if bool(stack.get("visible", false)) and absf(float(stack.get("horizontal_shift", 0.0))) > 0.1:
		var bounds: Rect2 = stack["bounds"]
		var foot: Vector2 = stack["foot"]
		var anchor := foot - Vector2(0, _room_character_size().y + 5.0 * float(stack["scale"]))
		draw_line(Vector2(bounds.get_center().x, bounds.end.y), anchor, Color("#c4b28e88"), float(stack["scale"]), true)
	super._draw_prepared_card_stack()


func depth_actor_pose(actor_id: String) -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if actor.is_empty():
		return {}
	if String(actor.get("lightness_phase", "idle")) != "idle":
		var pose := traversal_actor_pose(actor_id)
		if not bool(pose.get("ok", false)):
			return {}
		return {"cell": Vector2(float(pose["x_fp"]) / 128.0, float(pose["y_fp"]) / 128.0),
			"z": float(pose["z"]), "source": "canonical_lightness_pose"}
	var cell := Vector2(int(actor["cell_x"]), int(actor["cell_y"]))
	var height := float(_visual_height(Vector2i(cell))) * 128.0
	if bool(actor.get("is_moving", false)):
		var from := Vector2(int(actor["move_from_x"]), int(actor["move_from_y"]))
		var to := Vector2(int(actor["move_to_x"]), int(actor["move_to_y"]))
		var progress := clampf(float(int(traversal_state.get("spatial_tick", 0)) - int(actor["move_start_tick"]))
			/ maxi(1, int(actor["move_finish_tick"]) - int(actor["move_start_tick"])), 0.0, 1.0)
		cell = from.lerp(to, progress)
		height = lerpf(float(_visual_height(Vector2i(from))), float(_visual_height(Vector2i(to))), progress) * 128.0
	return {"cell": cell, "z": height, "source": "visual_walk_interpolation" if bool(actor.get("is_moving", false))
		else "canonical_standing_cell"}


func _midpoint_sprite_point(actor: Dictionary) -> Vector2:
	var cell := Vector2(int(actor.get("cell_x", 0)), int(actor.get("cell_y", 0)))
	if not bool(actor.get("is_moving", false)):
		return depth_project(cell, float(_visual_height(Vector2i(cell))) * 128.0)
	var from := Vector2(int(actor["move_from_x"]), int(actor["move_from_y"]))
	var to := Vector2(int(actor["move_to_x"]), int(actor["move_to_y"]))
	var progress := clampf(float(int(traversal_state.get("spatial_tick", 0)) - int(actor["move_start_tick"]))
		/ maxi(1, int(actor["move_finish_tick"]) - int(actor["move_start_tick"])), 0.0, 1.0)
	return depth_project(from.lerp(to, progress),
		lerpf(float(_visual_height(Vector2i(from))), float(_visual_height(Vector2i(to))), progress) * 128.0)


func _depth_key(cell: Vector2, z_128: float) -> float:
	# Camera direction is perpendicular to the screen-Y basis (48 Y - 32 Z).
	return cell.y * 32.0 + z_128 / 128.0 * 48.0


func depth_surface_facts() -> Array[Dictionary]:
	var surfaces: Array[Dictionary] = []
	for y: int in range(board_height):
		for x: int in range(board_width):
			var cell := Vector2i(x, y)
			var z := float(_visual_height(cell)) * 128.0
			surfaces.append({"cell": cell, "height": z, "polygon": board_cell_polygon(cell),
				"depth": _depth_key(Vector2(cell), z), "tie": y * board_width + x,
				"walkable": terrain_rows[y].substr(x, 1) != "#" and not traversal_void_cell(cell)})
	surfaces.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return a["depth"] < b["depth"] if not is_equal_approx(float(a["depth"]), float(b["depth"])) else int(a["tie"]) < int(b["tie"]))
	return surfaces


func order_cell_at_local_point(point: Vector2) -> Vector2i:
	# Hit the visible top surface, not the nearest centre of overlapping levels.
	var surfaces := depth_surface_facts()
	for index: int in range(surfaces.size() - 1, -1, -1):
		var surface: Dictionary = surfaces[index]
		if Geometry2D.is_point_in_polygon(point, surface["polygon"]):
			if not bool(surface["walkable"]):
				return Vector2i(-1, -1)
			if _depth_pick_occluded(point, float(surface["depth"])):
				return Vector2i(-1, -1)
			return surface["cell"]
	return Vector2i(-1, -1)


func depth_actor_hit_rect(actor: Dictionary) -> Rect2:
	var foot := _actor_foot(actor)
	var body_size := _room_character_size()
	var actor_id := String(actor.get("unit_id", ""))
	var canonical: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	var lightness := String(canonical.get("lightness_phase", "idle"))
	if actor_id == "player" and lightness != "idle":
		var texture: Texture2D = _traversal_textures.get("jump_start" if lightness == "startup" else
			"jump_air" if lightness == "air" else "jump_land", null)
		if texture != null:
			var factor := body_size.x / 32.0
			return Rect2(foot - Vector2(32, 54) * factor, texture.get_size() * factor)
	var phase := String(actor.get("action_phase", "idle"))
	var facing := Vector2(float(actor.get("action_facing_x", actor.get("facing_x", 0))),
		float(actor.get("action_facing_y", actor.get("facing_y", 0))))
	var half := float(_room_geometry()["half_width"])
	var offset := board_direction_screen(facing) * (-half * 0.07 if phase == "windup" else half * 0.12 if phase == "active" else 0.0)
	return Rect2(foot + offset + Vector2(-body_size.x * 0.5, -body_size.y + 2), body_size)


func _actor_at_local_point(point: Vector2) -> String:
	var candidates: Array[Dictionary] = []
	for actor: Dictionary in actor_facts:
		if bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)):
			continue
		var actor_id := String(actor.get("unit_id", ""))
		var pose := depth_actor_pose(actor_id)
		if not pose.is_empty() and depth_actor_hit_rect(actor).has_point(point):
			candidates.append({"id": actor_id, "depth": _depth_key(pose["cell"], float(pose["z"])) + 0.01})
	candidates.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return a["depth"] > b["depth"] if not is_equal_approx(float(a["depth"]), float(b["depth"])) else String(a["id"]) > String(b["id"]))
	for candidate: Dictionary in candidates:
		if not _depth_pick_occluded(point, float(candidate["depth"]), String(candidate["id"])):
			return String(candidate["id"])
	return ""


func _depth_solid_items() -> Array[Dictionary]:
	var items: Array[Dictionary] = []
	var grouped_walls: Dictionary = {}
	for y: int in range(board_height):
		for x: int in range(board_width):
			var cell := Vector2i(x, y)
			if grouped_walls.has(cell):
				continue
			if terrain_rows[y].substr(x, 1) == "#" and not traversal_void_cell(cell):
				var pair := cell + Vector2i.RIGHT
				var paired := y != board_height - 1 and _is_wall_cell(cell) and _is_wall_cell(pair) \
					and _visual_height(pair) == _visual_height(cell)
				if paired:
					grouped_walls[pair] = true
				items.append({"kind": "wall_run" if paired else "solid", "cell": cell, "last": pair,
					"depth": _depth_key(Vector2(cell), float(_visual_height(cell)) * 128.0), "tie": "s%03d" % (y * board_width + x)})
	return items


func _depth_asset_has_ink(name: String, foot: Vector2, point: Vector2) -> bool:
	var rect := _depth_asset_rect(name, foot)
	if _depth_pick_image == null or not rect.has_area() or not rect.has_point(point):
		return false
	var region: Array = _depth_region(name)["rect"]
	var uv := (point - rect.position) / rect.size
	var pixel := Vector2i(int(region[0]) + mini(int(region[2]) - 1, floori(uv.x * float(region[2]))),
		int(region[1]) + mini(int(region[3]) - 1, floori(uv.y * float(region[3]))))
	return _depth_pick_image.get_pixelv(pixel).a > 8.0 / 255.0


func _depth_pick_occluded(point: Vector2, depth: float, actor_id: String = "") -> bool:
	for item: Dictionary in _depth_solid_items():
		if float(item["depth"]) < depth:
			continue
		var cell: Vector2i = item["cell"]
		var paired := String(item["kind"]) == "wall_run"
		var name := "rear_wall" if paired else "pillar" if PILLARS.has(cell) else "crate" if CARGO.has(cell) else ""
		var foot := _room_center(Vector2(cell).lerp(Vector2(item["last"]), 0.5) if paired else Vector2(cell))
		var bounds := _depth_asset_rect(name, foot)
		if not bounds.has_area():
			var width := float(_room_geometry()["cell_size"])
			bounds = Rect2(foot - Vector2(width * 0.5, width * 1.8), Vector2(width, width * 2.0))
		# A body revealed by the cutaway remains targetable through its faded art.
		# Floor orders still refuse both the source prism and opaque atlas pixels.
		var opaque_front_wall := not paired and _is_wall_cell(cell) and cell.y == board_height - 1
		if not opaque_front_wall and not actor_id.is_empty() \
				and (depth_occlusion_facts(cell, bounds)["actors"] as Array).has(actor_id):
			continue
		if _depth_asset_has_ink(name, foot, point):
			return true
		var cells: Array[Vector2i] = [cell]
		if paired:
			cells.append(item["last"])
		for source_cell: Vector2i in cells:
			var solid := depth_solid_geometry(source_cell)
			if not solid.is_empty() and Geometry2D.is_point_in_polygon(point, solid["pick_polygon"]):
				return true
	return false


func depth_solid_geometry(cell: Vector2i) -> Dictionary:
	if cell.x < 0 or cell.y < 0 or cell.x >= board_width or cell.y >= board_height \
			or terrain_rows[cell.y].substr(cell.x, 1) != "#" or traversal_void_cell(cell):
		return {}
	var level := _visual_height(cell)
	var tops: Array = walk_board.get("elevation", {}).get("blocker_top_rows", [])
	var top := float(tops[cell.y][cell.x]) if not tops.is_empty() else float(level + 2) * 128.0
	if _is_wall_cell(cell) and cell.y == board_height - 1:
		top = level * 128.0 + 32.0
	var base := board_cell_polygon(cell, 1.0)
	var up := Vector2(0, -(top - level * 128.0) * _height_rise() / 128.0)
	var cap := PackedVector2Array()
	for point: Vector2 in base:
		cap.append(point + up)
	return {"base": base, "cap": cap, "top_z": top,
		"front_face": PackedVector2Array([base[2], base[3], cap[3], cap[2]]),
		"pick_polygon": PackedVector2Array([cap[0], cap[1], base[2], base[3]])}


func _depth_region(name: String) -> Dictionary:
	var entry: Variant = _depth_regions.get(name, {})
	return entry if entry is Dictionary else {}


func _depth_asset_rect(name: String, foot: Vector2) -> Rect2:
	var entry := _depth_region(name)
	var region: Array = entry.get("rect", [])
	var anchor: Array = entry.get("ground_anchor", entry.get("anchor", []))
	if region.size() != 4 or anchor.size() != 2:
		return Rect2()
	var scale_factor := float(_room_geometry()["cell_size"]) / maxf(1.0, float(entry.get("source_pixels_per_cell", 160.0)))
	return Rect2(foot - Vector2(anchor[0], anchor[1]) * scale_factor,
		Vector2(region[2], region[3]) * scale_factor)


func _draw_depth_asset(name: String, foot: Vector2, alpha: float = 1.0) -> bool:
	var rect := _depth_asset_rect(name, foot)
	if _depth_atlas == null or not rect.has_area():
		return false
	var region: Array = _depth_region(name)["rect"]
	draw_texture_rect_region(_depth_atlas, rect, Rect2(region[0], region[1], region[2], region[3]), Color(1, 1, 1, alpha))
	return true


func depth_occlusion_facts(cell: Vector2i, bounds: Rect2) -> Dictionary:
	var depth := _depth_key(Vector2(cell), float(_visual_height(cell)) * 128.0)
	var occluded: Array[String] = []
	var protected_cues: Dictionary = {}
	for actor_id: String in traversal_state.get("actors", {}):
		var pose := depth_actor_pose(actor_id)
		if pose.is_empty() or bool(traversal_state["actors"][actor_id].get("is_downed", false)):
			continue
		var foot := depth_project(pose["cell"], float(pose["z"]))
		var body_size := _room_character_size()
		var body := Rect2(foot - Vector2(body_size.x * 0.5, body_size.y), body_size)
		var cues: Array[Rect2] = [body]
		if actor_id == "player":
			var stack := prepared_card_stack_facts()
			if bool(stack.get("visible", false)):
				cues.append(stack["bounds"])
		var phase := String(traversal_state["actors"][actor_id].get("action_phase", "idle"))
		if phase in ["windup", "active", "recovery", "hard_cc"]:
			var factor := size.x / 640.0
			cues.append(Rect2(foot + Vector2(22 * factor, -body_size.y - 17 * factor), Vector2(32, 14) * factor))
		protected_cues[actor_id] = cues
		var intersects := false
		for cue: Rect2 in cues:
			intersects = intersects or bounds.intersects(cue)
		if _depth_key(pose["cell"], float(pose["z"])) < depth and intersects:
			occluded.append(actor_id)
	return {"depth": depth, "alpha": 0.30 if not occluded.is_empty() else 1.0, "actors": occluded,
		"base_opaque": true, "bounds": bounds, "protected_cues": protected_cues}


func _draw() -> void:
	_room_phase_labels.clear()
	draw_rect(Rect2(Vector2.ZERO, size), Color("#141b18"))
	if board_width <= 0 or terrain_rows.size() != board_height:
		return
	var g := _room_geometry()
	var footprint: Rect2 = g["board_rect"]
	draw_rect(footprint.grow(8), Color("#0c1211"))
	for surface: Dictionary in depth_surface_facts():
		_draw_depth_floor(surface["cell"])
	_draw_depth_gallery_faces()
	_draw_stair_links()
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
		if item["kind"] == "wall_run":
			_draw_depth_wall_run(item["cell"], item["last"])
		elif item["kind"] == "solid":
			_draw_depth_solid(item["cell"])
		else:
			_draw_room_actor(item["fact"])
	_draw_projectiles()
	_draw_room_impacts()
	# Thin tactical rays and head cards stay legible above cutaway scenery.
	for actor: Dictionary in actor_facts:
		if String(actor.get("action_shape", "")) == "line_projectile":
			_draw_height_windup_ray(actor)
	_draw_phase_labels()
	_draw_prepared_card_stack()
	_draw_depth_orientation()


func _draw_depth_floor(cell: Vector2i) -> void:
	var center := _room_center(Vector2(cell))
	var polygon := board_cell_polygon(cell)
	var g := _room_geometry()
	var tile := Vector2(float(g["cell_size"]), float(g["cell_depth"]))
	if traversal_void_cell(cell):
		draw_colored_polygon(polygon, Color("#091819"))
		draw_rect(Rect2(center - tile * 0.5 + Vector2(2, 3), tile - Vector2(4, 5)), Color("#153537"))
		draw_line(polygon[0], polygon[1], Color("#080d0e"), tile.y * 0.20)
		_outline(polygon, Color("#8c9280"), 1.0)
		return
	var kind := surface_kind(cell)
	var texture: Texture2D = _orthogonal_textures.get(kind + "_floor", null)
	var shade := posmod(cell.x * 7 + cell.y * 11, 5)
	draw_colored_polygon(polygon, Color("#675744") if kind == "wood" else Color("#72756a"))
	if texture != null:
		# Planar material receives the same X/Y basis as its ground polygon.
		draw_texture_rect(texture, Rect2(center - tile * 0.5, tile), false, Color.WHITE.darkened(shade * 0.013))
	if _visual_height(cell) > 0:
		draw_colored_polygon(polygon, Color("#d0aa6512"))
	_outline(polygon, Color("#b3a38369"), maxf(0.7, tile.x / 40.0))


func _draw_depth_gallery_faces() -> void:
	var decorated: Dictionary = {}
	var aprons: Array[Vector2] = []
	for surface: Dictionary in depth_surface_facts():
		var cell: Vector2i = surface["cell"]
		var level := _visual_height(cell)
		if level <= 0 or _visual_height(cell + Vector2i.DOWN) >= level:
			continue
		var top_left := depth_project(Vector2(cell) + Vector2(-0.5, 0.5), level * 128.0)
		var top_right := depth_project(Vector2(cell) + Vector2(0.5, 0.5), level * 128.0)
		var bottom_left := depth_project(Vector2(cell) + Vector2(-0.5, 0.5), 0.0)
		var bottom_right := depth_project(Vector2(cell) + Vector2(0.5, 0.5), 0.0)
		draw_colored_polygon(PackedVector2Array([top_left, top_right, bottom_right, bottom_left]), Color("#493c2e"))
		draw_line(top_left, top_right, Color("#b99b6b"), 1.4)
		draw_line(bottom_left, bottom_right, Color("#151b16"), 2.0)
		var next := cell + Vector2i.RIGHT
		if not decorated.has(cell) and _visual_height(next) == level \
				and _visual_height(next + Vector2i.DOWN) < level:
			# Atlas apron is authored for two cells and anchored at its upper edge.
			aprons.append(depth_project(Vector2(cell) + Vector2(0.5, 0.5), level * 128.0))
			decorated[next] = true
	for anchor: Vector2 in aprons:
		_draw_depth_asset("support_face", anchor)


func _draw_stair_links() -> void:
	for link: Dictionary in walk_board.get("elevation", {}).get("stair_links", []):
		var from: Array = link["from"]
		var to: Array = link["to"]
		var low := HeightGrid.height_at(walk_board, from)
		var high := HeightGrid.height_at(walk_board, to)
		if high <= low:
			continue
		var a := Vector2(from[0], from[1])
		var b := Vector2(to[0], to[1])
		var tops: Array[PackedVector2Array] = []
		# South side profiles connect each tread to the source floor. X-normal
		# risers are edge-on in this zero-yaw camera, so no fake face width is added.
		for step: int in range(6):
			var t0 := float(step) / 6.0
			var t1 := float(step + 1) / 6.0
			var start := a.lerp(b, t0)
			var end := a.lerp(b, t1)
			var z := lerpf(low * 128.0, high * 128.0, t1)
			var p := depth_project(start + Vector2(0, -0.44), z)
			var q := depth_project(end + Vector2(0, -0.44), z)
			var r := depth_project(end + Vector2(0, 0.44), z)
			var s := depth_project(start + Vector2(0, 0.44), z)
			var base_start := depth_project(start + Vector2(0, 0.44), low * 128.0)
			var base_end := depth_project(end + Vector2(0, 0.44), low * 128.0)
			tops.append(PackedVector2Array([p, q, r, s]))
			draw_colored_polygon(PackedVector2Array([s, r, base_end, base_start]), Color("#605c4c"))
			draw_line(base_start, base_end, Color("#303b31"), 1.0)
			draw_line(s, base_start, Color("#454b3e"), 1.0)
		# Finish every side before the overlapping tread tops.
		for top: PackedVector2Array in tops:
			draw_colored_polygon(top, Color("#96917d"))
			draw_line(top[0], top[3], Color("#c3b999"), 1.0)
			draw_line(top[3], top[2], Color("#464d3f"), 1.2)


func _draw_depth_solid(cell: Vector2i) -> void:
	var foot := _room_center(Vector2(cell))
	var width := float(_room_geometry()["cell_size"])
	var wall := _is_wall_cell(cell)
	var name := "pillar" if PILLARS.has(cell) else "crate" if CARGO.has(cell) else ""
	var solid := depth_solid_geometry(cell)
	var base: PackedVector2Array = solid["base"]
	draw_colored_polygon(base, Color("#242b23"))
	_outline(base, Color("#947d54"), 1.0)
	var foreground := wall and cell.y == board_height - 1
	var bounds := _depth_asset_rect(name, foot)
	if not bounds.has_area():
		bounds = Rect2(foot - Vector2(width * 0.5, width * 1.8), Vector2(width, width * 2.0))
	var occlusion := depth_occlusion_facts(cell, bounds)
	if not name.is_empty() and not foreground and _draw_depth_asset(name, foot, float(occlusion["alpha"])):
		return
	var cap: PackedVector2Array = solid["cap"]
	var up := cap[0] - base[0]
	var alpha := 1.0 if foreground else float(occlusion["alpha"])
	draw_colored_polygon(solid["front_face"], Color(0.30, 0.24, 0.18, alpha))
	draw_colored_polygon(cap, Color(0.40, 0.33, 0.24, alpha))
	var timber: Texture2D = _orthogonal_textures.get("wood_floor", null)
	if timber != null:
		# A planar timber cap uses the same X/Y projection as the floor material.
		draw_texture_rect(timber, Rect2(cap[0], cap[2] - cap[0]), false, Color(0.76, 0.76, 0.72, alpha))
	_outline(cap, Color(0.48, 0.42, 0.31, alpha), 1.0)
	if wall and not foreground:
		var post := base[3].lerp(base[2], 0.12)
		draw_line(post, post + up, Color(0.19, 0.14, 0.10, alpha), width * 0.12)


func _draw_depth_wall_run(first: Vector2i, last: Vector2i) -> void:
	var foot := _room_center(Vector2(first).lerp(Vector2(last), 0.5))
	var bounds := _depth_asset_rect("rear_wall", foot)
	var alpha := float(depth_occlusion_facts(first, bounds)["alpha"])
	if not _draw_depth_asset("rear_wall", foot, alpha):
		_draw_depth_solid(first)
		_draw_depth_solid(last)
	# Cutaway art never erases the two source blocked footprints.
	if alpha < 0.5:
		for cell: Vector2i in [first, last]:
			var base := board_cell_polygon(cell, 1.0)
			draw_colored_polygon(base, Color("#292b23"))
			_outline(base, Color("#aa9162"), 1.0)


func _draw_traversal_piece(name: String, center: Vector2, anchor: Vector2) -> void:
	if name == "air_shadow" and order_cell_at_local_point(center) == Vector2i(-1, -1):
		return # An open drain has no standing surface for a contact shadow.
	super._draw_traversal_piece(name, center, anchor)


func _draw_room_actor(actor: Dictionary) -> void:
	var count := _room_phase_labels.size()
	super._draw_room_actor(actor)
	if _room_phase_labels.size() <= count:
		return
	var label: Dictionary = _room_phase_labels.back()
	label["actor_id"] = String(actor.get("unit_id", ""))
	_room_phase_labels[_room_phase_labels.size() - 1] = label


func depth_phase_label_facts() -> Array[Dictionary]:
	# Re-layout all labels together after the inherited renderers have assigned
	# their truthful phase text. Stable actor IDs settle local placement ties.
	var labels: Array[Dictionary] = _room_phase_labels.duplicate(true)
	labels.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return String(a.get("actor_id", "")) < String(b.get("actor_id", "")))
	var scale_factor := maxf(0.5, size.x / 640.0)
	var obstacles: Array[Rect2] = []
	for body: Dictionary in _depth_live_body_rects():
		obstacles.append(body["rect"])
	var stack := prepared_card_stack_facts()
	if bool(stack.get("visible", false)):
		obstacles.append(stack["bounds"])
	for label: Dictionary in labels:
		var actor_id := String(label.get("actor_id", ""))
		var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
		var foot := _actor_foot(actor)
		var label_size := Vector2(32 if String(label["text"]).length() <= 2 else 56, 14) * scale_factor
		var preferred := Rect2(foot + Vector2(-label_size.x * 0.5,
			-_room_character_size().y - 27 * scale_factor), label_size)
		if actor_id == "player" and bool(stack.get("visible", false)):
			preferred.position = foot + Vector2(22 * scale_factor, -_room_character_size().y - 17 * scale_factor)
		var offsets: Array[Vector2] = [Vector2.ZERO]
		for distance: int in range(1, 5):
			var horizontal := (label_size.x + 6 * scale_factor) * distance
			var vertical := (label_size.y + 6 * scale_factor) * distance
			offsets.append(Vector2(-horizontal, 0))
			offsets.append(Vector2(horizontal, 0))
			offsets.append(Vector2(0, -vertical))
			offsets.append(Vector2(-horizontal, -vertical))
			offsets.append(Vector2(horizontal, -vertical))
		label["rect"] = _depth_place_copy(preferred, offsets, obstacles)
		obstacles.append(label["rect"])
	return labels


func _draw_phase_labels() -> void:
	var scale_factor := maxf(0.5, size.x / 640.0)
	for marker: Dictionary in depth_phase_label_facts():
		var rect: Rect2 = marker["rect"]
		var anchor: Vector2 = marker["anchor"]
		if rect.get_center().distance_to(anchor) > 18 * scale_factor:
			draw_line(rect.get_center(), anchor, Color("#c4b28e66"), 0.7 * scale_factor, true)
		draw_rect(rect, Color("#151916e8"))
		draw_string(ROOM_FONT, rect.position + Vector2(4, 11) * scale_factor, String(marker["text"]),
			HORIZONTAL_ALIGNMENT_LEFT, -1, int(12 * scale_factor), marker["color"])


func _draw_depth_orientation() -> void:
	var scale_factor := size.x / 640.0
	var center := Vector2(47, 309) * scale_factor
	for direction: Vector2 in [Vector2.UP, Vector2.RIGHT, Vector2.DOWN, Vector2.LEFT]:
		draw_line(center + direction * 5 * scale_factor, center + direction * 17 * scale_factor, Color("#b6b296"), scale_factor)
	draw_string(ROOM_FONT, center + Vector2(-6, -21) * scale_factor, "北", HORIZONTAL_ALIGNMENT_LEFT, -1, int(10 * scale_factor), Color("#ccc5aa"))
