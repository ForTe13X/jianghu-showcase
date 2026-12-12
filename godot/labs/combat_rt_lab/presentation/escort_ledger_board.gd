extends "res://labs/combat_rt_lab/presentation/escort_depth_board.gd"
## Following presentation for the live ledger room. All public points are
## BOARD-LOCAL, including floor/height rays, aim, actor bounds and picking.
## Mount below a clipping Control at the supplied HUD-safe rectangle so the
## board's own draw commands, as well as descendants, share a true viewport.

const FollowViewport = preload("res://labs/combat_rt_lab/presentation/cardinal_follow_viewport.gd")
var _live_viewport_enabled := false
var _live_canvas_size := Vector2(640, 360)
var _live_logical_cell_size := 44.0
var _live_room_props: Dictionary = {}
var _live_surface_rows: Array = []
var _ledger_desk_image: Image
var _live_frame_key: Array = []
var _live_frame: Dictionary = {}


func _ready() -> void:
	# The live room keeps the cardinal destination/arrow without the inherited
	# lab's tick badge crossing the hero's body. Detailed timings stay in draft.
	walk_duration_label_visible = false
	super._ready()
	var texture: Texture2D = _orthogonal_textures.get("ledger_desk", null)
	if texture != null:
		_ledger_desk_image = texture.get_image()
		if _ledger_desk_image != null and _ledger_desk_image.is_compressed():
			_ledger_desk_image.decompress()


## safe_rect is physical parent-local pixels, canvas_size is the FULL canvas
## (640x360 / 1280x720), not this smaller clipped board. A clipping parent may
## occupy the safe rectangle; pass Rect2(Vector2.ZERO, parent.size) in that case.
func configure_live_viewport(safe_rect: Rect2, logical_cell_size: float = 44.0,
		canvas_size: Vector2 = Vector2.ZERO) -> void:
	if not safe_rect.has_area() or logical_cell_size <= 0.0:
		return
	if canvas_size.x <= 0.0 or canvas_size.y <= 0.0:
		var parent := get_parent_control()
		canvas_size = parent.size if parent != null else size
	if canvas_size.x <= 0.0 or canvas_size.y <= 0.0:
		return
	_live_viewport_enabled = true
	_live_canvas_size = canvas_size
	_live_logical_cell_size = logical_cell_size
	_live_frame_key.clear()
	set_anchors_preset(Control.PRESET_TOP_LEFT)
	position = safe_rect.position
	size = safe_rect.size
	clip_contents = true
	queue_redraw()


## Actual source art metadata: geometry.surface_rows and geometry.features
## (pillars/storage_cells/ledger_desks), or explicit props cell/kind records.
## A prop must already be a real blocked source cell to receive solid art.
## No old room's hardcoded prop coordinates are inferred for this new room.
func configure_room_presentation(model: Dictionary) -> void:
	_live_room_props.clear()
	_live_surface_rows = model.get("surface_rows", []).duplicate(true)
	var props: Array = model.get("props", []).duplicate(true)
	var features: Dictionary = model.get("features", {})
	for feature: String in ["pillars", "storage_cells", "ledger_desks"]:
		for cell: Array in features.get(feature, []):
			props.append({"cell": cell, "kind": "pillar" if feature == "pillars" else "crate" \
				if feature == "storage_cells" else "ledger_desk"})
	for value: Variant in props:
		if not value is Dictionary:
			continue
		var cell: Variant = value.get("cell", [])
		var kind := String(value.get("kind", ""))
		if cell is Array and cell.size() == 2 and kind in ["pillar", "crate", "ledger_desk"]:
			_live_room_props[Vector2i(int(cell[0]), int(cell[1]))] = kind
	queue_redraw()


func surface_kind(cell: Vector2i) -> String:
	if cell.y >= 0 and cell.y < _live_surface_rows.size():
		var row: Array = _live_surface_rows[cell.y]
		if cell.x >= 0 and cell.x < row.size() and String(row[cell.x]) in ["wood", "stone", "mud"]:
			return String(row[cell.x])
	return super.surface_kind(cell)


func present_walk_context(board: Dictionary, context: Dictionary) -> void:
	# The inherited base retains its caller's board reference. This live view
	# keeps a detached presentation copy, just like present_traversal_state.
	super.present_walk_context(board.duplicate(true), context)
	_live_frame_key.clear()


func _room_geometry() -> Dictionary:
	if not _live_viewport_enabled or board_width <= 0 or board_height <= 0:
		return super._room_geometry()
	var pose := depth_actor_pose("player")
	var focus := Vector2(float(board_width - 1), float(board_height - 1)) * 0.5
	var z := 0.0
	if not pose.is_empty():
		focus = pose["cell"]
		z = float(pose["z"])
	var key := [size, _live_canvas_size, board_width, board_height, focus, z, _live_logical_cell_size]
	if key == _live_frame_key:
		return _live_frame
	_live_frame_key = key
	_live_frame = FollowViewport.frame(_live_canvas_size, Rect2(Vector2.ZERO, size),
		Vector2i(board_width, board_height), focus, z,
		walk_board.get("elevation", {}).get("height_rows", []), _live_logical_cell_size)
	return _live_frame


func _live_scale() -> float:
	return minf(_live_canvas_size.x / 640.0, _live_canvas_size.y / 360.0)


func _draw_depth_floor(cell: Vector2i) -> void:
	if not _live_viewport_enabled or traversal_void_cell(cell):
		super._draw_depth_floor(cell)
		return
	var center := _room_center(Vector2(cell))
	var polygon := board_cell_polygon(cell)
	var geometry := _room_geometry()
	var tile := Vector2(float(geometry["cell_size"]), float(geometry["cell_depth"]))
	var kind := surface_kind(cell)
	var texture: Texture2D = _orthogonal_textures.get(kind + "_floor", null)
	var shade := posmod(cell.x * 7 + cell.y * 11, 5)
	var base := Color("#514739") if kind == "wood" else Color("#62665b")
	draw_colored_polygon(polygon, base)
	if texture != null:
		draw_texture_rect(texture, Rect2(center - tile * 0.5, tile), false,
			Color.WHITE.darkened(shade * 0.013))
	# A flat material glaze reduces the source plank's internal contrast. Grid
	# edges remain a separate layer; neither texture nor tint authors terrain.
	draw_colored_polygon(polygon, Color(base, 0.38 if kind == "wood" else 0.22))
	if _visual_height(cell) > 0:
		draw_colored_polygon(polygon, Color("#d0aa6512"))
	_outline(polygon, Color("#b3a38369"), maxf(0.7, tile.x / 40.0))


func order_cell_at_local_point(point: Vector2) -> Vector2i:
	if _live_viewport_enabled and not FollowViewport.accepts_point(_room_geometry(), point):
		return Vector2i(-1, -1)
	return super.order_cell_at_local_point(point)


func _actor_at_local_point(point: Vector2) -> String:
	if _live_viewport_enabled and not FollowViewport.accepts_point(_room_geometry(), point):
		return ""
	return super._actor_at_local_point(point)


func _is_wall_cell(cell: Vector2i) -> bool:
	return cell.x >= 0 and cell.y >= 0 and cell.x < board_width and cell.y < board_height \
		and terrain_rows[cell.y].substr(cell.x, 1) == "#" and not traversal_void_cell(cell) \
		and not _live_room_props.has(cell)


func _depth_asset_rect(name: String, foot: Vector2) -> Rect2:
	if name != "ledger_desk":
		return super._depth_asset_rect(name, foot)
	# Retained orthogonal prop art has a documented cell-centre anchor(32,32),
	# not a character-foot anchor. Its footprint shares the floor's X/Y basis.
	var g := _room_geometry()
	var tile := Vector2(float(g["cell_size"]), float(g["cell_depth"]))
	return Rect2(foot - tile * 0.5, tile)


func _draw_depth_asset(name: String, foot: Vector2, alpha: float = 1.0) -> bool:
	if name != "ledger_desk":
		return super._draw_depth_asset(name, foot, alpha)
	var texture: Texture2D = _orthogonal_textures.get("ledger_desk", null)
	if texture == null:
		return false
	draw_texture_rect(texture, _depth_asset_rect(name, foot), false, Color(1, 1, 1, alpha))
	return true


func _depth_asset_has_ink(name: String, foot: Vector2, point: Vector2) -> bool:
	if name != "ledger_desk":
		return super._depth_asset_has_ink(name, foot, point)
	var rect := _depth_asset_rect(name, foot)
	if _ledger_desk_image == null or not rect.has_point(point):
		return false
	var uv := (point - rect.position) / rect.size
	var dimensions := _ledger_desk_image.get_size()
	var pixel := Vector2i(clampi(floori(uv.x * dimensions.x), 0, dimensions.x - 1),
		clampi(floori(uv.y * dimensions.y), 0, dimensions.y - 1))
	return _ledger_desk_image.get_pixelv(pixel).a > 8.0 / 255.0


func _draw_depth_solid(cell: Vector2i) -> void:
	# Base geometry/occlusion still owns each source blocker. Only the actual
	# room's optional art tags select a retained production sprite.
	var kind := String(_live_room_props.get(cell, ""))
	var foot := _room_center(Vector2(cell))
	if not kind.is_empty():
		var bounds := _depth_asset_rect(kind, foot)
		var occlusion := depth_occlusion_facts(cell, bounds)
		if _draw_depth_asset(kind, foot, float(occlusion["alpha"])):
			var base := board_cell_polygon(cell, 1.0)
			_outline(base, Color("#947d54"), _live_scale())
			return
	# The generic source prism avoids copying old fixed pillar/cargo positions.
	var solid := depth_solid_geometry(cell)
	if solid.is_empty():
		return
	var bounds: Rect2 = Rect2(solid["cap"][0], Vector2.ZERO)
	for point: Vector2 in solid["pick_polygon"]:
		bounds = bounds.expand(point)
	var alpha := float(depth_occlusion_facts(cell, bounds)["alpha"])
	draw_colored_polygon(solid["base"], Color("#292b23"))
	draw_colored_polygon(solid["front_face"], Color(0.30, 0.24, 0.18, alpha))
	draw_colored_polygon(solid["cap"], Color(0.40, 0.33, 0.24, alpha))
	var timber: Texture2D = _orthogonal_textures.get("wood_floor", null)
	if timber != null:
		var cap: PackedVector2Array = solid["cap"]
		draw_texture_rect(timber, Rect2(cap[0], cap[2] - cap[0]), false, Color(0.76, 0.76, 0.72, alpha))
	_outline(solid["base"], Color("#947d54"), _live_scale())
	_outline(solid["cap"], Color(0.65, 0.54, 0.36, alpha), _live_scale())


func depth_occlusion_facts(cell: Vector2i, bounds: Rect2) -> Dictionary:
	var facts := super.depth_occlusion_facts(cell, bounds)
	if not _live_viewport_enabled:
		return facts
	# The live hero may use a square directional atlas or a padded action
	# canvas. Protect that actual draw quad instead of the old side-view ratio.
	var occluded: Array[String] = []
	for actor_id: String in facts["protected_cues"]:
		var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
		var pose := depth_actor_pose(actor_id)
		if actor.is_empty() or pose.is_empty():
			continue
		var cues: Array = facts["protected_cues"][actor_id]
		if not cues.is_empty():
			cues[0] = depth_actor_hit_rect(actor)
		if _depth_key(pose["cell"], float(pose["z"])) >= float(facts["depth"]):
			continue
		for cue: Rect2 in cues:
			if bounds.intersects(cue):
				occluded.append(actor_id)
				break
	facts["actors"] = occluded
	facts["alpha"] = 0.30 if not occluded.is_empty() else 1.0
	return facts


func _depth_pick_occluded(point: Vector2, depth: float, actor_id: String = "") -> bool:
	for item: Dictionary in _depth_solid_items():
		if float(item["depth"]) < depth:
			continue
		var cell: Vector2i = item["cell"]
		var paired := String(item["kind"]) == "wall_run"
		var name := "rear_wall" if paired else String(_live_room_props.get(cell, ""))
		var foot := _room_center(Vector2(cell).lerp(Vector2(item["last"]), 0.5) if paired else Vector2(cell))
		var bounds := _depth_asset_rect(name, foot)
		if not bounds.has_area():
			var solid := depth_solid_geometry(cell)
			bounds = Rect2(foot, Vector2.ZERO)
			for vertex: Vector2 in solid.get("pick_polygon", PackedVector2Array()):
				bounds = bounds.expand(vertex)
		var front_wall := not paired and _is_wall_cell(cell) and cell.y == board_height - 1
		if not front_wall and not actor_id.is_empty() \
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


func prepared_card_stack_facts() -> Dictionary:
	if not _live_viewport_enabled:
		return super.prepared_card_stack_facts()
	var hero: Dictionary = traversal_state.get("actors", {}).get("player", {})
	var pose := depth_actor_pose("player")
	if hero.is_empty() or pose.is_empty() or String(traversal_state.get("phase", "")) != "action" \
			or not String(traversal_state.get("terminal_result", "")).is_empty() \
			or bool(hero.get("is_downed", false)) or bool(hero.get("is_escaped", false)):
		return {"visible": false, "actor_id": "player", "cards": []}
	var deck: Dictionary = hero.get("deck_state", {})
	var prepared: Array = deck.get("prepared", [])
	if prepared.is_empty():
		return {"visible": false, "actor_id": "player", "cards": []}
	var factor := _live_scale()
	var foot := depth_project(pose["cell"], float(pose["z"]))
	var head_y := minf(foot.y - _room_character_size().y, depth_actor_hit_rect(hero).position.y)
	var front := Rect2(Vector2(foot.x - 9 * factor, head_y - 30 * factor),
		Vector2(18, 21) * factor)
	var cards: Array[Dictionary] = []
	var original := front
	for index: int in range(prepared.size()):
		var instance := String(prepared[index])
		var skill_id := String(deck.get("skill_by_instance", {}).get(instance, ""))
		var skill: Dictionary = traversal_state.get("skills", {}).get(skill_id, {})
		var rect := Rect2(front.position + Vector2(5, -3) * factor * index, front.size)
		original = original.merge(rect)
		cards.append({"index": index, "instance_id": instance, "skill_id": skill_id,
			"display_name": String(skill.get("display_name", "招式")), "rect": rect,
			"current": index == 0, "icon": _prepared_icon_kind(skill_id)})
	var obstacles: Array[Rect2] = []
	for body: Dictionary in _depth_live_body_rects():
		# The own head cue already clears the rendered sprite. Its picking
		# quad includes transparent jump-art padding, not another actor.
		if body["actor_id"] == "player":
			continue
		obstacles.append(body["rect"])
	var offsets: Array[Vector2] = [Vector2.ZERO, Vector2(-36, 0) * factor,
		Vector2(36, 0) * factor, Vector2(-72, 0) * factor, Vector2(72, 0) * factor]
	var placed := _depth_place_copy(original, offsets, obstacles)
	var shift := placed.position - original.position
	for card: Dictionary in cards:
		var rect: Rect2 = card["rect"]
		card["rect"] = Rect2(rect.position + shift, rect.size)
	return {"visible": true, "actor_id": "player", "cards": cards, "bounds": placed,
		"scale": factor, "foot": foot, "source": "own_prepared_order",
		"multiple_cards": prepared.size() >= 2, "horizontal_shift": shift.x}


func _depth_place_copy(preferred: Rect2, offsets: Array[Vector2], obstacles: Array[Rect2]) -> Rect2:
	if not _live_viewport_enabled:
		return super._depth_place_copy(preferred, offsets, obstacles)
	var safe: Rect2 = Rect2(Vector2.ZERO, size).grow(-4.0 * _live_scale())
	var protected := obstacles.duplicate()
	var overview := overview_facts()
	if bool(overview.get("visible", false)):
		protected.append(overview["rect"])
	var best := preferred
	var least := INF
	for offset: Vector2 in offsets:
		var rect := Rect2(preferred.position + offset, preferred.size)
		rect.position.x = clampf(rect.position.x, safe.position.x, maxf(safe.position.x, safe.end.x - rect.size.x))
		rect.position.y = clampf(rect.position.y, safe.position.y, maxf(safe.position.y, safe.end.y - rect.size.y))
		var overlap := 0.0
		for obstacle: Rect2 in protected:
			overlap += rect.grow(2 * _live_scale()).intersection(obstacle).get_area()
		if overlap <= 0.0:
			return rect
		if overlap < least:
			best = rect
			least = overlap
	return best


func depth_phase_label_facts() -> Array[Dictionary]:
	if not _live_viewport_enabled:
		return super.depth_phase_label_facts()
	# Accepted state, not _room_phase_labels from the previous draw. Pause,
	# checkpoint recreation, targeting and resize may query this before redraw.
	var labels: Array[Dictionary] = []
	if String(traversal_state.get("phase", "")) != "action" \
			or not String(traversal_state.get("terminal_result", "")).is_empty():
		return labels
	var obstacles: Array[Rect2] = []
	for body: Dictionary in _depth_live_body_rects():
		obstacles.append(body["rect"])
	var stack := prepared_card_stack_facts()
	if bool(stack.get("visible", false)):
		obstacles.append(stack["bounds"])
	var ids: Array = traversal_state.get("actors", {}).keys()
	ids.sort()
	var factor := _live_scale()
	for actor_id: String in ids:
		var actor: Dictionary = traversal_state["actors"][actor_id]
		var pose := depth_actor_pose(actor_id)
		if pose.is_empty() or bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)):
			continue
		var phase := String(actor.get("action_phase", "idle"))
		var text := ""
		var color := Color("#9cb6b2")
		var lightness := String(actor.get("lightness_phase", "idle"))
		if lightness != "idle":
			text = "起跳" if lightness == "startup" else "腾空" if lightness == "air" else "落地收势"
		elif phase in ["windup", "active", "recovery", "hard_cc"]:
			text = "起手" if phase == "windup" else "出招" if phase == "active" else "收势" if phase == "recovery" else "受制"
			if phase == "windup":
				text = "蓄弩" if String(actor.get("action_shape", "")) == "line_projectile" else "起手"
				color = Color("#efbc81")
				var elapsed := int(traversal_state.get("spatial_tick", 0)) - int(actor.get("action_start_tick", -1))
				if bool(actor.get("action_can_counter", false)) \
						and elapsed >= int(actor.get("action_counter_window_start", -1)) \
						and elapsed < int(actor.get("action_counter_window_end", -1)):
					text = "窗口"
					color = Color("#f4d08c")
			elif phase == "active":
				color = Color("#ead9a8")
		if text.is_empty():
			continue
		if actor_id == "player":
			text = "我·" + text
		var foot := depth_project(pose["cell"], float(pose["z"]))
		var width := ROOM_FONT.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, int(12 * factor)).x + 8 * factor
		var preferred := Rect2(foot + Vector2(22 * factor, -_room_character_size().y - 19 * factor),
			Vector2(width, 16 * factor))
		var offsets: Array[Vector2] = [Vector2.ZERO, Vector2(-width - 44 * factor, 0),
			Vector2(0, -24 * factor), Vector2(-width - 44 * factor, -24 * factor), Vector2(0, 24 * factor)]
		var rect := _depth_place_copy(preferred, offsets, obstacles)
		labels.append({"actor_id": actor_id, "phase": phase, "text": text, "color": color,
			"anchor": foot - Vector2(0, _room_character_size().y + 6 * factor), "rect": rect,
			"source": "current_accepted_state"})
		obstacles.append(rect)
	return labels


func _draw_phase_labels() -> void:
	if not _live_viewport_enabled:
		super._draw_phase_labels()
		return
	var factor := _live_scale()
	for label: Dictionary in depth_phase_label_facts():
		var rect: Rect2 = label["rect"]
		draw_line(rect.get_center(), label["anchor"], Color("#c4b28e66"), factor, true)
		draw_rect(rect, Color("#151916eb"))
		draw_string(ROOM_FONT, rect.position + Vector2(4, 12) * factor, String(label["text"]),
			HORIZONTAL_ALIGNMENT_LEFT, -1, int(12 * factor), label["color"])


func _draw_room_actor_ground_mark(actor: Dictionary, foot: Vector2, width: float) -> void:
	if not _live_viewport_enabled or not _commit_display_enabled():
		super._draw_room_actor_ground_mark(actor, foot, width)
		return
	var actor_id := String(actor.get("unit_id", ""))
	var marker := midpoint_actor_marker(actor_id)
	if not bool(marker.get("visible", false)):
		return
	var g := _room_geometry()
	var cell := Vector2(float(actor.get("cell_x", 0)), float(actor.get("cell_y", 0)))
	var canonical: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if not canonical.is_empty():
		cell = Vector2(int(canonical["cell_x"]), int(canonical["cell_y"]))
	var z := float(_visual_height(Vector2i(cell))) * 128.0
	var color := Color("#d7e7ca") if actor_id == "player" else Color("#c4b5a0")
	draw_set_transform(foot, 0.0, Vector2(1, 0.42))
	draw_circle(Vector2.ZERO, 5.5 * _live_scale(), Color("#0d151475"))
	draw_set_transform(Vector2.ZERO)
	# Independent X/Y fractions preserve the real .75 cell instead of using
	# an equal inset that collapses a depth rectangle into a thin sliver.
	var shape := FollowViewport.cell_mark(g, cell, z, 0.42)
	draw_colored_polygon(shape, Color(color, 0.50))
	_outline(shape, color, _live_scale())
	if actor_id == "player":
		var center: Vector2 = marker["current_point"]
		var heading := board_direction_screen(Vector2(float(actor.get("facing_x", 0)), float(actor.get("facing_y", 0))))
		if not heading.is_zero_approx():
			var tip := center + heading * width * 0.85
			var side := heading.orthogonal() * width * 0.14
			draw_colored_polygon(PackedVector2Array([tip, tip - heading * width * 0.25 + side,
				tip - heading * width * 0.25 - side]), Color("#f0df9b"))
	if actor_id == selected_target_id:
		_outline(FollowViewport.cell_mark(g, cell, z, 0.80), Color("#e2b96a"), 1.5 * _live_scale())


func overview_facts() -> Dictionary:
	if not _live_viewport_enabled or board_width <= 0 or board_height <= 0:
		return {"visible": false}
	var factor := _live_scale()
	var map_size := Vector2(84, 63) * factor
	if size.x < map_size.x + 16 * factor or size.y < map_size.y + 16 * factor:
		return {"visible": false}
	# This optional inset must yield to real bodies/HP, never cover a fighter.
	# Body queries do not ask for stack/phase layout, avoiding the inverse
	# overview -> cue -> overview cycle. Existing cues avoid the chosen inset.
	var protected: Array[Rect2] = []
	for body: Dictionary in _depth_live_body_rects():
		var bounds: Rect2 = body["rect"]
		protected.append(bounds.grow_individual(3 * factor, 12 * factor, 3 * factor, 3 * factor))
	var corners: Array[Vector2] = [Vector2(size.x - map_size.x - 6 * factor, 6 * factor),
		Vector2(6, 6) * factor,
		Vector2(size.x - map_size.x - 6 * factor, size.y - map_size.y - 6 * factor),
		Vector2(6 * factor, size.y - map_size.y - 6 * factor)]
	var rect := Rect2()
	for corner: Vector2 in corners:
		var candidate := Rect2(corner, map_size)
		var clear := true
		for bounds: Rect2 in protected:
			if candidate.intersects(bounds):
				clear = false
				break
		if clear:
			rect = candidate
			break
	if not rect.has_area():
		return {"visible": false}
	var inner := Rect2(rect.position + Vector2(5, 14) * factor,
		rect.size - Vector2(10, 19) * factor)
	var scale_xy := inner.size / Vector2(board_width, board_height)
	var actors: Array[Dictionary] = []
	for fact: Dictionary in actor_facts:
		var actor_id := String(fact.get("unit_id", ""))
		var pose := depth_actor_pose(actor_id)
		if pose.is_empty() or bool(fact.get("is_escaped", false)):
			continue
		actors.append({"actor_id": actor_id, "point": inner.position + (Vector2(pose["cell"]) + Vector2.ONE * 0.5) * scale_xy,
			"selected": actor_id == selected_target_id, "player": actor_id == "player"})
	var g := _room_geometry()
	# A ground-footprint overview; lifted H1 is explicitly tinted, not flattened
	# into a new movement board. No hidden actor or enemy deck is queried.
	var a := FollowViewport.unproject(g, Vector2.ZERO) + Vector2.ONE * 0.5
	var b := FollowViewport.unproject(g, size) + Vector2.ONE * 0.5
	var view := Rect2(inner.position + a * scale_xy, (b - a) * scale_xy).intersection(inner)
	return {"visible": true, "rect": rect, "inner_rect": inner, "cell_scale": scale_xy,
		"actors": actors, "ground_view_rect": view, "source": "presented_board_and_known_actors"}


func target_bearing_facts() -> Dictionary:
	if not _live_viewport_enabled or selected_target_id.is_empty():
		return {"visible": false}
	var known := false
	for fact: Dictionary in actor_facts:
		if String(fact.get("unit_id", "")) == selected_target_id \
				and not bool(fact.get("is_downed", false)) and not bool(fact.get("is_escaped", false)):
			known = true
	if not known:
		return {"visible": false}
	var pose := depth_actor_pose(selected_target_id)
	if pose.is_empty():
		return {"visible": false}
	var result := FollowViewport.bearing(_room_geometry(), depth_project(pose["cell"], float(pose["z"])), 14 * _live_scale())
	result["actor_id"] = selected_target_id
	return result


func _draw_depth_orientation() -> void:
	if not _live_viewport_enabled:
		super._draw_depth_orientation()
		return
	var factor := _live_scale()
	var overview := overview_facts()
	if bool(overview.get("visible", false)):
		var rect: Rect2 = overview["rect"]
		var inner: Rect2 = overview["inner_rect"]
		var cell_scale: Vector2 = overview["cell_scale"]
		draw_rect(rect, Color("#111a17eb"))
		draw_rect(rect, Color("#a08d5b"), false, factor)
		for y: int in range(board_height):
			for x: int in range(board_width):
				var color := Color("#292f28") if terrain_rows[y].substr(x, 1) == "#" else \
					Color("#806e48") if _visual_height(Vector2i(x, y)) > 0 else Color("#586052")
				draw_rect(Rect2(inner.position + Vector2(x, y) * cell_scale, cell_scale), color)
		draw_rect(overview["ground_view_rect"], Color("#b7cda3"), false, factor)
		for actor: Dictionary in overview["actors"]:
			draw_circle(actor["point"], (2.0 if actor["player"] else 1.6) * factor,
				Color("#dce8bf") if actor["player"] else Color("#e8b36a") if actor["selected"] else Color("#ad7962"))
		draw_string(ROOM_FONT, rect.position + Vector2(3, 10) * factor, "北↑",
			HORIZONTAL_ALIGNMENT_LEFT, -1, int(9 * factor), Color("#d4cba9"))
	var bearing := target_bearing_facts()
	if bool(bearing.get("visible", false)):
		var point: Vector2 = bearing["point"]
		var direction: Vector2 = bearing["direction"]
		var side := direction.orthogonal() * 4 * factor
		draw_colored_polygon(PackedVector2Array([point + direction * 5 * factor,
			point - direction * 4 * factor + side, point - direction * 4 * factor - side]), Color("#e8b36a"))
