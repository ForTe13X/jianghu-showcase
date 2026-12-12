extends "res://labs/combat_rt_lab/presentation/escort_depth_board.gd"
## Same source coordinates and production Town art, projected with cardinal X/Y.
const TownArt = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_art.gd")
const TownLayout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Motion = preload("res://labs/skeleton_lab/presentation/resident_actor_motion.gd")
const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
var pursuit_mode := false
var persistent_mode := ""
var reserved_bodies: Dictionary = {}
var source_geometry: Dictionary = {}
var resident_id := ""
var actor_sheets: Dictionary = {}
var admitted_walk_paths: Dictionary = {}
var profession_pack: Dictionary = {}
var response_participant_map: Dictionary = {}
var response_profiles: Dictionary = {}
var response_display_names: Dictionary = {}
# Original vector marks; no concept or generated pixels enter runtime.
const PROFESSION_SKILLS := ["rt.skill.profession_shen_xingmu_v1",
	"rt.skill.profession_lu_qinna_v1", "rt.skill.profession_liang_sweep_v1"]
# This board owns the resources used by deferred canvas draw commands.
var _resident_walk_textures: Dictionary = {}
var _presentation_bounds := Rect2()


## Bounds share this full-canvas coordinate space with actor/ray/HUD facts.
## A parent clip excludes the draft column; no admitted geometry is changed.
func configure_presentation_bounds(bounds: Rect2) -> void:
	_presentation_bounds = bounds
	queue_redraw()


func _resident_walk_texture(path: String) -> Texture2D:
	if not _resident_walk_textures.has(path):
		_resident_walk_textures[path] = load(path) as Texture2D
	return _resident_walk_textures[path]


func _ready() -> void:
	super._ready()
	for key: String in ["icon_sweep", "icon_shield"]:
		_orthogonal_textures[key] = TechniqueIcons.ICONS[key]


func configure_source(geometry: Dictionary, target_id: String, sheets: Dictionary,
		walks: Dictionary = {}, pack: Dictionary = {}) -> void:
	source_geometry = geometry.duplicate(true)
	resident_id = target_id
	actor_sheets = sheets.duplicate()
	admitted_walk_paths = walks.duplicate()
	profession_pack = pack.duplicate(true)
	queue_redraw()


func configure_response_participants(participant_map: Dictionary, profiles: Dictionary) -> void:
	response_participant_map = participant_map.duplicate(true)
	response_profiles = profiles.duplicate(true)
	clip_contents = true
	queue_redraw()


func configure_pursuit_participants(participant_map: Dictionary, profiles: Dictionary) -> void:
	configure_response_participants(participant_map, profiles)
	pursuit_mode = true


func configure_persistent_participants(participant_map: Dictionary, profiles: Dictionary,
		mode: String, bodies: Dictionary = {}) -> void:
	configure_response_participants(participant_map, profiles)
	persistent_mode = mode
	pursuit_mode = mode != "response" # dynamic participation/paging; status still uses the exact mode
	reserved_bodies = bodies.duplicate(true)


func _response_enabled() -> bool:
	return not response_participant_map.is_empty() and (traversal_state.has("civil_response") \
		or (pursuit_mode and traversal_state.has("civil_participation")))


func _actor_source_id(actor_id: String) -> String:
	if _response_enabled():
		return String(response_participant_map.get(actor_id, ""))
	return "player" if actor_id == "player" else resident_id


func _actor_profession_pack(actor_id: String) -> Dictionary:
	return response_profiles.get(actor_id, {}) if _response_enabled() \
		else profession_pack if actor_id == "resident" else {}


func _profession_presentation_enabled() -> bool:
	return _response_enabled() or not profession_pack.is_empty()


func _profession_actor_ids() -> Array[String]:
	var ids: Array[String] = []
	if _response_enabled():
		for actor_id: String in response_profiles:
			ids.append(actor_id)
		ids.sort()
	else:
		ids.append("resident")
	return ids


func _room_geometry() -> Dictionary:
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	var area := _presentation_bounds if _presentation_bounds.has_area() else Rect2(Vector2.ZERO, size)
	if _response_enabled():
		# More room for the actual four bodies, without changing the admitted grid.
		var height := area.size.y - 100 * factor - 5
		var width := maxf(2, floorf(minf((area.size.x - 32 * factor) / maxi(1, board_width),
			height / (maxi(1, board_height) * 0.75 + 1.625))))
		var response_extent := Vector2(board_width * width, board_height * width * 0.75)
		var response_origin := area.position + Vector2((area.size.x - response_extent.x) * 0.5,
			60 * factor + 5 + 1.625 * width + (height - response_extent.y - 1.625 * width) * 0.5)
		return {"mode": "orthogonal_depth", "height_projection": "absolute_z", "cell_size": width,
			"cell_depth": width * 0.75, "height_rise": width * 0.5, "half_width": width * 0.5,
			"half_height": width * 0.375, "origin": response_origin, "board_rect": Rect2(response_origin, response_extent),
			"play_safe_rect": Rect2(area.position + Vector2(12, 60) * factor, area.size - Vector2(24, 100) * factor)}
	# The first-row HP bar rises 1.625 cells plus 5 pixels above the board
	# edge. Reserve that headroom below the plaque, including tall crops.
	var available_height := area.size.y - 125 * factor - 5
	var cell := floorf(minf((area.size.x - 40 * factor) / maxi(1, board_width),
		available_height / (maxi(1, board_height) * 0.75 + 1.625)))
	cell = maxf(2, cell)
	var depth := cell * 0.75
	var extent := Vector2(board_width * cell, board_height * depth)
	var origin := area.position + Vector2((area.size.x - extent.x) * 0.5,
		80 * factor + 5 + 1.625 * cell + (available_height - extent.y - 1.625 * cell) * 0.5)
	return {"mode": "orthogonal_depth", "height_projection": "absolute_z", "cell_size": cell,
		"cell_depth": depth, "height_rise": cell * 0.5, "half_width": cell * 0.5,
		"half_height": depth * 0.5, "origin": origin, "board_rect": Rect2(origin, extent),
		"play_safe_rect": Rect2(area.position + Vector2(12, 80) * factor, area.size - Vector2(24, 125) * factor)}


func _room_character_size() -> Vector2:
	return Vector2.ONE * float(_room_geometry()["cell_size"]) * 2.0


func _source_transform() -> void:
	var g := _room_geometry()
	var source_origin: Array = source_geometry["origin"]
	var scale_xy := Vector2(float(g["cell_size"]), float(g["cell_depth"])) / 16.0
	draw_set_transform(g["origin"] - Vector2(source_origin[0], source_origin[1]) * 16.0 * scale_xy, 0, scale_xy)


## Actual exterior art can continue past the combat window. It supplies no cells,
## occupants, hit tests or legal paths outside the source-admitted rectangle.
func surrounding_source_rect() -> Rect2:
	var origin: Array = source_geometry.get("origin", [0, 0])
	var admitted := Rect2(origin[0] * 16, origin[1] * 16, board_width * 16, board_height * 16)
	if not _response_enabled() or source_geometry.get("site_id", "") != TownLayout.SITE_STREET:
		return admitted
	var geometry := _room_geometry()
	var scale_xy := Vector2(float(geometry["cell_size"]), float(geometry["cell_depth"])) / 16.0
	var offset: Vector2 = geometry["origin"] - Vector2(origin[0], origin[1]) * 16.0 * scale_xy
	return Rect2(-offset / scale_xy, size / scale_xy).intersection(Rect2(Vector2.ZERO, TownLayout.MAP_SIZE))


func _draw() -> void:
	_room_phase_labels.clear()
	draw_rect(Rect2(Vector2.ZERO, size), Color("#111914"))
	if source_geometry.is_empty() or board_width < 1 or terrain_rows.size() != board_height: return
	var g := _room_geometry()
	var origin: Array = source_geometry["origin"]
	var source_rect := Rect2(origin[0] * 16, origin[1] * 16, board_width * 16, board_height * 16)
	var scenery_rect := surrounding_source_rect()
	var visible_scenery_rect := scenery_rect.grow(80) if _response_enabled() else source_rect
	var outdoor: bool = source_geometry["site_id"] == TownLayout.SITE_STREET
	_source_transform()
	if outdoor:
		draw_texture_rect_region(TownArt.ground_texture(), scenery_rect, scenery_rect)
		TownArt.draw_perimeter(self)
	else:
		TownArt.draw_interior(self, TownLayout.building(source_geometry["site_id"]), source_geometry["floor_id"])
	draw_set_transform(Vector2.ZERO)
	# Every admitted cell has a visible cardinal boundary; blocked cells remain real solids.
	for y in range(board_height):
		for x in range(board_width):
			var polygon := board_cell_polygon(Vector2i(x, y))
			var blocked: bool = terrain_rows[y].substr(x, 1) == "#"
			if _response_enabled() and blocked:
				continue # Water and masonry remain blocked without bright checker marks.
			_outline(polygon, Color("#927d5b80") if blocked else Color("#dac48d45") \
				if _response_enabled() else Color("#dac48d75"), 0.8)
			if terrain_rows[y].substr(x, 1) == "E":
				draw_colored_polygon(polygon, Color("#8fcaa036"))
	_draw_walk_cue()
	_draw_threat_cells()
	if _response_enabled():
		_draw_response_move_cues()
	var solids: Array = []
	if outdoor:
		for item: Dictionary in TownArt.scenery_drawables():
			var r: Rect2i = item["scenery"]["solid"]
			if visible_scenery_rect.intersects(Rect2(Vector2(r.position) * 16, Vector2(r.size) * 16)):
				solids.append(item)
		for entry: Dictionary in TownLayout.BUILDINGS:
			if visible_scenery_rect.intersects(TownLayout.building_rect(entry)):
				solids.append({"sort_y": TownLayout.building_rect(entry).end.y, "building": entry})
	else:
		for item: Dictionary in TownLayout.furnishings(source_geometry["site_id"], source_geometry["floor_id"]):
			solids.append({"sort_y": TownLayout.cell_rect(item["cell"]).end.y, "furnishing": item})
	for actor: Dictionary in actor_facts:
		var pose := depth_actor_pose(actor["unit_id"])
		if not pose.is_empty(): solids.append({"sort_y": (float(pose["cell"].y) + origin[1] + 0.5) * 16, "actor": actor})
	for body: Dictionary in reserved_body_facts():
		solids.append({"sort_y": (float(body["cell"].y) + origin[1] + 0.5) * 16, "reserved_body": body})
	solids.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return a["sort_y"] < b["sort_y"])
	for item: Dictionary in solids:
		if item.has("actor"):
			_draw_room_actor(item["actor"])
		elif item.has("reserved_body"):
			_draw_reserved_body(item["reserved_body"])
		else:
			_source_transform()
			if item.has("scenery"): TownArt.draw_scenery(self, item["scenery"])
			elif item.has("building"): TownArt.draw_building_exterior(self, item["building"])
			else: TownArt.draw_furnishing(self, item["furnishing"])
			draw_set_transform(Vector2.ZERO)
	_draw_projectiles()
	_draw_room_impacts()
	_draw_profession_action_mark()
	for actor: Dictionary in actor_facts:
		if actor.get("action_shape", "") == "line_projectile": _draw_height_windup_ray(actor)
	_draw_phase_labels()
	_draw_prepared_card_stack()
	if _response_enabled():
		_draw_response_labels()


func _draw_room_actor(fact: Dictionary) -> void:
	var id: String = fact["unit_id"]
	var actor: Dictionary = traversal_state.get("actors", {}).get(id, {})
	if actor.is_empty(): return
	var pose := depth_actor_pose(id)
	if pose.is_empty(): return
	var foot := depth_project(pose["cell"], pose["z"])
	var width: float = _room_geometry()["cell_size"]
	_draw_room_actor_ground_mark(fact, foot, width * 0.5)
	var source_id := _actor_source_id(id)
	var motion := Motion.act_sample(actor, int(traversal_state.get("spatial_tick", 0)))
	var sheet: Texture2D = actor_sheets.get(source_id)
	var frame := 0
	if id == "player":
		frame = 1 + posmod(int(int(traversal_state.get("spatial_tick", 0)) / 6), 2) if motion["moving"] else 0
	else:
		var art := Motion.art_selection(source_id, motion, admitted_walk_paths)
		if art["uses_walk_art"]:
			sheet = _resident_walk_texture(art["path"])
			frame = int(motion["frame"])
	var sprite_size := _room_character_size()
	var body := _civilian_sprite_rect(foot, sprite_size)
	if sheet != null:
		draw_texture_rect_region(sheet, body, Rect2(frame * 48, int(motion["row"]) * 48, 48, 48),
			Color("#9b9080") if actor.get("is_downed", false) else Color.WHITE)
	if actor.get("is_downed", false): return
	var bar := Rect2(foot + Vector2(-width * 0.5, -sprite_size.y - 5), Vector2(width, 3))
	if not _response_enabled():
		draw_rect(bar.grow(1), Color("#101b15"))
		var hp_color := Color("#9fc07e") if id == "player" else Color("#cf9678")
		draw_rect(Rect2(bar.position, Vector2(width * clampf(float(actor["stats"]["hp"]) / maxi(1, int(actor["stats"]["hp_max"])), 0, 1), 3)), hp_color)
	var phase: String = actor.get("action_phase", "idle")
	if phase in ["windup", "active", "recovery", "hard_cc"]:
		_room_phase_labels.append({"actor_id": id, "rect": Rect2(foot + Vector2(width, -sprite_size.y - 16), Vector2(32, 14)),
			"anchor": bar.get_center(), "text": {"windup": "起手", "active": "出招", "recovery": "收势", "hard_cc": "受制"}[phase], "color": Color("#ecd3a0")})


func profession_action_cue_facts(actor_id: String = "resident") -> Dictionary:
	# Identity is the admitted pack and the currently committed instance, never
	# a guessed occupation/name or a future enemy card.
	var skill_id := String(_actor_profession_pack(actor_id).get("skill_id", ""))
	if not PROFESSION_SKILLS.has(skill_id) or not String(traversal_state.get("terminal_result", "")).is_empty():
		return {}
	for fact: Dictionary in actor_facts:
		if fact.get("unit_id", "") != actor_id or fact.get("action_skill_id", "") != skill_id:
			continue
		var phase := String(fact.get("action_phase", ""))
		if phase not in ["windup", "active", "recovery"]:
			return {}
		var start := int(fact.get("action_start_tick", 0))
		var duration := int(fact.get("action_windup_ticks", 0))
		if phase in ["active", "recovery"]:
			start += duration
			duration = int(fact.get("action_active_ticks", 0))
		if phase == "recovery":
			start += duration
			duration = int(fact.get("action_recovery_ticks", 0))
		var cells: Array[Vector2i] = civilian_melee_threat_cells(actor_id)
		return {"actor_id": actor_id, "skill_id": skill_id,
			"name": String(fact.get("action_skill_name", "")), "phase": phase,
			"text": String(fact.get("action_skill_name", "")) + " · "
				+ {"windup": "起手", "active": "出招", "recovery": "收势"}[phase],
			"progress": clampf(float(combat_tick - start) / maxi(1, duration), 0, 1),
			"facing": Vector2i(int(fact.get("action_facing_x", 0)), int(fact.get("action_facing_y", 0))),
			"cells": cells, "segments": civilian_windup_segments(actor_id),
			"color": Color("#c6bba0") if phase == "recovery" else Color("#efba79")}
	return {}


func civilian_melee_threat_cells(actor_id: String) -> Array[Vector2i]:
	if not _profession_presentation_enabled() or SpatialHit.is_enabled(walk_board):
		return roles_melee_threat_cells(actor_id)
	var cells: Array[Vector2i] = []
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if not String(traversal_state.get("terminal_result", "")).is_empty() \
			or actor.get("action_phase", "") != "windup" \
			or actor.get("action_shape", "") not in ["single_adjacent", "adjacent_all"]:
		return cells
	# H0 hit_rules uses locked cardinal distance (or four adjacent cells),
	# with no height/contact-volume gate. Only actual open source cells show.
	var directions: Array[Vector2i] = [Vector2i(int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0)))]
	if actor.get("action_shape", "") == "adjacent_all":
		directions = [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]
	for direction: Vector2i in directions:
		if absi(direction.x) + absi(direction.y) != 1:
			continue
		for distance: int in range(1, int(actor.get("action_range", 0)) + 1):
			var cell := Vector2i(int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))) + direction * distance
			if HeightGrid.is_walkable(walk_board, [cell.x, cell.y]):
				cells.append(cell)
	return cells


func _h0_projectile_step_facts(cell: Vector2i, direction: Vector2i, side: String) -> Dictionary:
	# Same H0 admission/order as hit_rules._advance_projectiles: next source
	# cell walkability first, then its committed opposing occupant; no H1 data.
	var next := cell + direction
	var blocked := not HeightGrid.is_walkable(walk_board, [next.x, next.y])
	var occupant := HeightGrid.occupant_at(traversal_state.get("occupancy", []), [next.x, next.y])
	var actor: Dictionary = traversal_state.get("actors", {}).get(occupant, {})
	var target := occupant if not blocked and not actor.is_empty() and actor.get("side", "") != side else ""
	return {"cell": next, "blocked": blocked, "target_id": target,
		"cap_progress": 0.5 if blocked else 1.0}


func _h0_projectile_point(cell: Vector2) -> Vector2:
	# Chest-height screen offset is visual only. H0 collision stays cell-based.
	return _room_center(cell) - Vector2(0, _room_character_size().y * 0.45)


func civilian_windup_segments(actor_id: String) -> Array[Dictionary]:
	if not _profession_presentation_enabled() or SpatialHit.is_enabled(walk_board):
		return roles_windup_segments(actor_id)
	var segments: Array[Dictionary] = []
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if not String(traversal_state.get("terminal_result", "")).is_empty() \
			or actor.get("action_phase", "") != "windup" or actor.get("action_shape", "") != "line_projectile":
		return segments
	var cell := Vector2i(int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1)))
	var direction := Vector2i(int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0)))
	if absi(direction.x) + absi(direction.y) != 1:
		return segments
	for _step: int in range(int(actor.get("action_range", 0))):
		var contact := _h0_projectile_step_facts(cell, direction, String(actor.get("side", "")))
		var end := Vector2(cell) + Vector2(direction) * float(contact["cap_progress"])
		segments.append({"from": _h0_projectile_point(Vector2(cell)), "to": _h0_projectile_point(end),
			"blocked": contact["blocked"], "target_id": contact["target_id"],
			"source": "current_h0_cell_step"})
		if contact["blocked"] or not String(contact["target_id"]).is_empty():
			break
		cell = contact["cell"]
	return segments


func civilian_projectile_motion(projectile: Dictionary) -> Dictionary:
	if projectile.has("z0"):
		return height_projectile_motion(projectile)
	var cell: Array = projectile.get("cell", [0, 0])
	var direction := Vector2i(int(projectile.get("facing_x", 0)), int(projectile.get("facing_y", 0)))
	var duration := maxi(1, int(projectile.get("ticks_per_cell", 1)))
	var progress := clampf(1.0 - float(int(projectile.get("next_tick", combat_tick)) - combat_tick) / duration, 0, 1)
	var contact := _h0_projectile_step_facts(Vector2i(cell[0], cell[1]), direction, String(projectile.get("side", "")))
	progress = minf(progress, float(contact["cap_progress"]))
	return {"point": _h0_projectile_point(Vector2(cell[0], cell[1]) + Vector2(direction) * progress),
		"direction": board_direction_screen(Vector2(direction)), "progress": progress,
		"blocked": contact["blocked"], "target_id": contact["target_id"], "source": "current_h0_cell_step"}


func _draw_threat_cells() -> void:
	if not _profession_presentation_enabled() or SpatialHit.is_enabled(walk_board):
		super._draw_threat_cells()
		return
	for actor: Dictionary in actor_facts:
		var color := Color("#e58a6a") if actor.get("side", "") == "enemy" else Color("#e7cf8a")
		for cell: Vector2i in civilian_melee_threat_cells(String(actor.get("unit_id", ""))):
			var polygon := board_cell_polygon(cell, 1.0)
			draw_colored_polygon(polygon, Color(color, 0.14))
			_outline(polygon, Color(color, 0.8), 1.3)


func _draw_height_windup_ray(actor: Dictionary) -> void:
	if not _profession_presentation_enabled() or SpatialHit.is_enabled(walk_board):
		super._draw_height_windup_ray(actor)
		return
	var factor := maxf(0.6, float(_room_geometry()["half_width"]) / 23.0)
	for segment: Dictionary in civilian_windup_segments(String(actor.get("unit_id", ""))):
		draw_line(segment["from"], segment["to"], Color("#171c18"), 4 * factor, true)
		draw_line(segment["from"], segment["to"], Color("#e8b781"), 1.4 * factor, true)
		var point: Vector2 = segment["to"]
		if segment["blocked"]:
			for diagonal: Vector2 in [Vector2(1, 1), Vector2(-1, 1)]:
				draw_line(point - diagonal * 3 * factor, point + diagonal * 3 * factor, Color("#efbb83"), 1.6 * factor, true)
		elif not String(segment["target_id"]).is_empty():
			draw_arc(point, 3.2 * factor, 0, TAU, 12, Color("#fff0d3"), factor, true)


func depth_phase_label_facts() -> Array[Dictionary]:
	if _response_enabled():
		# The session asks for the shared overlay before the next canvas draw.
		# Derive the player's phase from the current accepted state, never the
		# previous draw's _room_phase_labels cache (including paused resizing).
		var player: Dictionary = traversal_state.get("actors", {}).get("player", {})
		var phase := String(player.get("action_phase", ""))
		if bool(player.get("is_downed", false)) or bool(player.get("is_escaped", false)) \
				or phase not in ["windup", "active", "recovery", "hard_cc"]:
			return []
		var pose := depth_actor_pose("player")
		if pose.is_empty(): return []
		var factor := maxf(0.5, size.x / 640.0)
		var foot := depth_project(pose["cell"], pose["z"])
		var obstacles: Array[Rect2] = []
		for body: Dictionary in response_body_rects(): obstacles.append(body["rect"])
		var stack := prepared_card_stack_facts()
		if bool(stack.get("visible", false)): obstacles.append(stack["bounds"])
		var preferred := Rect2(foot + Vector2(-16 * factor, -_room_character_size().y - 27 * factor), Vector2(32, 14) * factor)
		if bool(stack.get("visible", false)):
			preferred.position = foot + Vector2(22 * factor, -_room_character_size().y - 17 * factor)
		var offsets: Array[Vector2] = [Vector2.ZERO]
		for distance: int in range(1, 5):
			offsets.append(Vector2(0, -23 * factor * distance))
			offsets.append(Vector2(40 * factor * distance, 0))
			offsets.append(Vector2(-40 * factor * distance, 0))
		return [{"actor_id": "player", "rect": _depth_place_copy(preferred, offsets, obstacles),
			"anchor": foot - Vector2(0, _room_character_size().y * 0.7),
			"text": {"windup": "起手", "active": "出招", "recovery": "收势", "hard_cc": "受制"}[phase],
			"color": Color("#ecd3a0")}]
	var labels := super.depth_phase_label_facts()
	var cues := {}
	for actor_id: String in _profession_actor_ids():
		var cue := profession_action_cue_facts(actor_id)
		if not cue.is_empty():
			cues[actor_id] = cue
	if cues.is_empty():
		return labels
	var factor := maxf(0.5, size.x / 640.0)
	var obstacles: Array[Rect2] = []
	for body: Dictionary in _depth_live_body_rects():
		obstacles.append(body["rect"])
	var stack := prepared_card_stack_facts()
	if bool(stack.get("visible", false)):
		obstacles.append(stack["bounds"])
	for label: Dictionary in labels:
		if not cues.has(label["actor_id"]):
			obstacles.append(label["rect"])
	for label: Dictionary in labels:
		if not cues.has(label["actor_id"]):
			continue
		var cue: Dictionary = cues[label["actor_id"]]
		label["text"] = cue["text"]
		label["color"] = cue["color"]
		var width := ROOM_FONT.get_string_size(label["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, int(12 * factor)).x + 8 * factor
		var old: Rect2 = label["rect"]
		var preferred := Rect2(Vector2(old.get_center().x - width * 0.5, old.position.y), Vector2(width, 17 * factor))
		var offsets: Array[Vector2] = [Vector2.ZERO]
		for distance: int in range(1, 5):
			offsets.append(Vector2(-(width + 6 * factor) * distance, 0))
			offsets.append(Vector2((width + 6 * factor) * distance, 0))
			offsets.append(Vector2(0, -23 * factor * distance))
		label["rect"] = _depth_place_copy(preferred, offsets, obstacles)
		label["profession_progress"] = cue["progress"]
		obstacles.append(label["rect"])
	return labels


func _draw_phase_labels() -> void:
	super._draw_phase_labels()
	var factor := maxf(0.5, size.x / 640.0)
	for marker: Dictionary in depth_phase_label_facts():
		if not marker.has("profession_progress"):
			continue
		var rect: Rect2 = marker["rect"]
		var line := Rect2(rect.position + Vector2(3 * factor, rect.size.y - 3 * factor), Vector2(rect.size.x - 6 * factor, factor))
		draw_rect(line, Color("#615540"))
		line.size.x *= float(marker["profession_progress"])
		draw_rect(line, marker["color"])


func _draw_profession_action_mark() -> void:
	for actor_id: String in _profession_actor_ids():
		_draw_actor_profession_mark(actor_id)


func _draw_actor_profession_mark(actor_id: String) -> void:
	var cue := profession_action_cue_facts(actor_id)
	if cue.is_empty() or cue["phase"] == "recovery":
		return
	var pose := depth_actor_pose(actor_id)
	if pose.is_empty():
		return
	var foot := depth_project(pose["cell"], pose["z"])
	var width := float(_room_geometry()["cell_size"])
	var direction := board_direction_screen(Vector2(cue["facing"]))
	var point := foot - Vector2(0, width * 0.65) + direction * width * 0.42
	if cue["skill_id"] == "rt.skill.profession_shen_xingmu_v1":
		# The held clapper is tiny and disappears after release; the flying
		# clapper below follows the actual projectile record and contact query.
		if cue["phase"] == "windup":
			_draw_wood_clapper(point, direction, maxf(0.6, width / 24.0))
	elif cue["skill_id"] == "rt.skill.profession_lu_qinna_v1":
		var tangent := direction.orthogonal() * width * 0.13
		for sign_value: int in [-1, 1]:
			var tip := point + tangent * sign_value
			draw_line(tip - direction * width * 0.18, tip, cue["color"], maxf(1, width * 0.06), true)
			draw_line(tip, tip - tangent * sign_value * 0.5, cue["color"], maxf(1, width * 0.06), true)
	else:
		# Four discrete ticks match the four-neighbor sweep, never a broad
		# filled square, a fake hit, or a second/translucent character.
		for cell: Vector2i in cue["cells"]:
			var target := _room_center(Vector2(cell))
			var inward := (_room_center(pose["cell"]) - target).normalized()
			var tangent := inward.orthogonal() * width * 0.2
			draw_line(target - tangent, target + tangent, cue["color"], maxf(1, width * 0.07), true)


func _draw_wood_clapper(point: Vector2, direction: Vector2, factor: float) -> void:
	var axis := direction if not direction.is_zero_approx() else Vector2.RIGHT
	var across := axis.orthogonal()
	# The supplied point is the leading contact cap, not the glyph center.
	# Even the wooden body stays behind a wall/person contact plane.
	var center := point - axis * 5 * factor
	var points := PackedVector2Array([center - axis * 5 * factor - across * 2.5 * factor,
		center + axis * 5 * factor - across * 2.5 * factor,
		center + axis * 5 * factor + across * 2.5 * factor,
		center - axis * 5 * factor + across * 2.5 * factor])
	draw_colored_polygon(points, Color("#b1814f"))
	_outline(points, Color("#31271a"), maxf(1, factor))
	draw_line(center - axis * 3 * factor, center + axis * 3 * factor, Color("#e1be7b"), maxf(1, factor), true)


func profession_contact_facts() -> Array[Dictionary]:
	var marks: Array[Dictionary] = []
	if not _profession_presentation_enabled():
		return marks
	var factor := maxf(0.5, size.x / 640.0)
	var obstacles: Array[Rect2] = []
	var body_obstacles: Array[Dictionary] = response_body_rects() if _response_enabled() else _depth_live_body_rects()
	for body: Dictionary in body_obstacles:
		obstacles.append(body["rect"])
	if _response_enabled():
		obstacles.append(_response_panel_rect())
	for label: Dictionary in depth_phase_label_facts():
		obstacles.append(label["rect"])
	var stack := prepared_card_stack_facts()
	if bool(stack.get("visible", false)):
		obstacles.append(stack["bounds"])
	for event: Dictionary in _room_events:
		if int(event.get("visible_until_tick", 0)) < combat_tick:
			continue
		var id := String(event.get("target_id", event.get("actor_id", "")))
		var pose := depth_actor_pose(id)
		if pose.is_empty():
			continue
		var kind := String(event.get("kind", ""))
		var text := "破招" if kind == "countered" else "格挡" if kind == "blocked" \
			or bool(event.get("guarded", false)) else "-%d" % int(event.get("damage", 0))
		if kind == "hard_cc_started":
			text = "破势" if event.get("sources", []).has("guard_break") else "受制"
		var foot := depth_project(pose["cell"], pose["z"])
		var width := ROOM_FONT.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, int(12 * factor)).x + 8 * factor
		var preferred := Rect2(foot + Vector2(8 * factor, -_room_character_size().y - 17 * factor), Vector2(width, 15 * factor))
		var offsets: Array[Vector2] = [Vector2.ZERO]
		for distance: int in range(1, 5):
			offsets.append(Vector2(-(width + 8 * factor) * distance, 0))
			offsets.append(Vector2((width + 8 * factor) * distance, 0))
			offsets.append(Vector2(0, -22 * factor * distance))
		var placed := _depth_place_copy(preferred, offsets, obstacles)
		obstacles.append(placed)
		marks.append({"target_id": id, "kind": kind, "text": text, "rect": placed,
			"anchor": foot - Vector2(0, _room_character_size().y * 0.45)})
	return marks


func _draw_room_impacts() -> void:
	if not _profession_presentation_enabled():
		super._draw_room_impacts()
		return
	var factor := maxf(0.5, size.x / 640.0)
	for mark: Dictionary in profession_contact_facts():
		var rect: Rect2 = mark["rect"]
		var color := Color("#f1d39b") if mark["kind"] != "countered" else Color("#f0a384")
		draw_line(rect.get_center(), mark["anchor"], Color(color, 0.35), factor, true)
		draw_rect(rect, Color("#171b17ef"))
		draw_string(ROOM_FONT, rect.position + Vector2(4, 11) * factor, mark["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, int(12 * factor), color)
	var retained: Array[Dictionary] = []
	for event: Dictionary in _room_events:
		if int(event.get("visible_until_tick", 0)) >= combat_tick:
			retained.append(event)
	_room_events = retained
	for impact: Dictionary in impact_facts:
		if impact.get("kind", "") != "wall":
			continue
		var cell: Array = impact.get("cell", [0, 0])
		var point := _room_center(Vector2(cell[0], cell[1])) - Vector2(0, 5 * factor)
		for direction: Vector2 in [Vector2(1, 1), Vector2(-1, 1)]:
			draw_line(point - direction * 3 * factor, point + direction * 3 * factor, Color("#e6bb73"), factor, true)


func profession_projectile_facts() -> Array[Dictionary]:
	var marks: Array[Dictionary] = []
	for projectile: Dictionary in projectile_facts:
		var owner := String(projectile.get("owner_id", ""))
		if _actor_profession_pack(owner).get("skill_id", "") == "rt.skill.profession_shen_xingmu_v1":
			marks.append(civilian_projectile_motion(projectile))
	return marks


func _draw_projectiles() -> void:
	if not _profession_presentation_enabled():
		super._draw_projectiles()
		return
	var factor := maxf(0.6, float(_room_geometry()["half_width"]) / 23.0)
	for projectile: Dictionary in projectile_facts:
		var motion := civilian_projectile_motion(projectile)
		var point: Vector2 = motion["point"]
		var direction: Vector2 = motion["direction"]
		if _actor_profession_pack(String(projectile.get("owner_id", ""))).get("skill_id", "") \
				== "rt.skill.profession_shen_xingmu_v1":
			draw_line(point - direction * 15 * factor, point, Color("#e3c18b70"), factor, true)
			_draw_wood_clapper(point, direction, factor)
		else:
			var tail := point - direction * 15 * factor
			draw_line(tail, point, Color("#101814"), 4.8 * factor, true)
			draw_line(tail, point, Color("#fff0d3"), 2.2 * factor, true)
			draw_line(point - direction * 22 * factor, tail, Color("#b4d6bd"), 1.2 * factor, true)


func _response_actor_hostile(actor_id: String) -> bool:
	if pursuit_mode: return Participation.hostile(traversal_state, actor_id)
	# Primary-target eligibility predates the first assault; its visible color
	# changes on the real retaliation marker, not merely its enemy-side slot.
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	return CivilResponse.hostile(traversal_state, actor_id) \
		and int(actor.get("retaliation_started_tick", -1)) >= 0


func response_movement_facts() -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	if not _response_enabled():
		return result
	var ids: Array = response_participant_map.keys() if pursuit_mode else ["reporter", "officer"]
	for actor_id: String in ids:
		if actor_id == "player": continue
		var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
		if not actor.get("is_moving", false) or actor.get("is_downed", false) or actor.get("is_escaped", false):
			continue
		var from := Vector2i(int(actor.get("move_from_x", -1)), int(actor.get("move_from_y", -1)))
		var to := Vector2i(int(actor.get("move_to_x", -1)), int(actor.get("move_to_y", -1)))
		if absi(from.x - to.x) + absi(from.y - to.y) != 1:
			continue
		result.append({"actor_id": actor_id, "from": from, "to": to,
			"from_point": _room_center(Vector2(from)), "to_point": _room_center(Vector2(to)),
			"start_tick": int(actor["move_start_tick"]), "finish_tick": int(actor["move_finish_tick"]),
			"source": "accepted_movement_edge"})
	return result


func _draw_response_move_cues() -> void:
	var factor := maxf(0.5, size.x / 640.0)
	for movement: Dictionary in response_movement_facts():
		var from: Vector2 = movement["from_point"]
		var to: Vector2 = movement["to_point"]
		var direction := (to - from).normalized()
		var tip := to - direction * 3 * factor
		draw_line(from, tip, Color("#d3bb7f99"), factor, true)
		draw_line(tip, tip - direction.rotated(0.6) * 4 * factor, Color("#e5d49d"), factor, true)
		draw_line(tip, tip - direction.rotated(-0.6) * 4 * factor, Color("#e5d49d"), factor, true)


func _draw_room_actor_ground_mark(actor: Dictionary, foot: Vector2, width: float) -> void:
	if not _response_enabled():
		super._draw_room_actor_ground_mark(actor, foot, width)
		return
	var actor_id := String(actor.get("unit_id", ""))
	var color := Color("#eadba7") if actor_id == "player" else Color("#d99b7b") \
		if _response_actor_hostile(actor_id) else Color("#b9c69b")
	var cell: Array = actor.get("cell", [0, 0])
	var committed := _room_center(Vector2(cell[0], cell[1]))
	_outline(_diamond(committed, width * 0.5), Color(color, 0.75), 1.2)
	if actor_id == selected_target_id:
		_outline(_diamond(committed, width * 0.72), Color("#e8c375"), 1.5)
	if actor_id == "player":
		var facing := board_direction_screen(Vector2(float(actor.get("facing_x", 0)), float(actor.get("facing_y", 0))))
		if facing.is_zero_approx():
			return
		var tip := foot + facing * width * 0.82
		var tangent := facing.orthogonal() * width * 0.16
		draw_colored_polygon(PackedVector2Array([tip, tip - facing * width * 0.3 + tangent,
			tip - facing * width * 0.3 - tangent]), color)


func _civilian_sprite_rect(foot: Vector2, sprite_size: Vector2) -> Rect2:
	return Rect2(foot - Vector2(sprite_size.x * 0.5, sprite_size.y * 45.0 / 48.0), sprite_size)


## Conservative full source-frame draw boxes, not hit/pick/collision authority.
func response_body_rects() -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	if not _response_enabled():
		return result
	for fact: Dictionary in actor_facts:
		var id := String(fact.get("unit_id", ""))
		var pose := depth_actor_pose(id)
		if not pose.is_empty():
			result.append({"actor_id": id, "rect": _civilian_sprite_rect(
				depth_project(pose["cell"], pose["z"]), _room_character_size())})
	for body: Dictionary in reserved_body_facts():
		result.append({"actor_id": "reserved:" + String(body["source_id"]), "rect": body["rect"]})
	return result


func prepared_card_stack_facts() -> Dictionary:
	var stack := super.prepared_card_stack_facts()
	if not _response_enabled() or not bool(stack.get("visible", false)):
		return stack
	var obstacles: Array[Rect2] = []
	for body: Dictionary in response_body_rects():
		obstacles.append(body["rect"])
	var original: Rect2 = stack["bounds"]
	var stride := original.size.x + 8.0 * float(stack["scale"])
	var offsets: Array[Vector2] = [Vector2.ZERO]
	for distance: int in range(1, 6):
		offsets.append(Vector2(-stride * distance, 0))
		offsets.append(Vector2(stride * distance, 0))
		offsets.append(Vector2(0, -24.0 * float(stack["scale"]) * distance))
	var placed := _depth_place_copy(original, offsets, obstacles)
	var shift := placed.position - original.position
	for card: Dictionary in stack["cards"]:
		var rect: Rect2 = card["rect"]
		rect.position += shift
		card["rect"] = rect
	stack["bounds"] = placed
	stack["horizontal_shift"] = float(stack.get("horizontal_shift", 0.0)) + shift.x
	return stack


func response_actor_facts(include_inactive: bool = false) -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	if not _response_enabled():
		return result
	var response: Dictionary = traversal_state.get("civil_response", {})
	var phase := String(response.get("phase", ""))
	var ids: Array = response_participant_map.keys() if pursuit_mode else ["resident", "reporter", "officer"]
	if pursuit_mode: ids.sort()
	for actor_id: String in ids:
		if actor_id == "player": continue
		var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
		if actor.is_empty() or not response_participant_map.has(actor_id):
			continue
		var inactive := bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false))
		if inactive and not include_inactive:
			continue
		var pose := depth_actor_pose(actor_id)
		if pose.is_empty():
			continue
		var source_id := _actor_source_id(actor_id)
		var hostile := _response_actor_hostile(actor_id)
		var status := "还击" if hostile else "未交战"
		var progress := -1.0
		if pursuit_mode:
			status = "追缉" if actor_id == "officer" and persistent_mode != "local" else "还击" if hostile else "未介入"
		elif actor_id == "reporter" and not hostile:
			if phase == "messenger": status = "传报中"
			elif phase == "reporting":
				status = "报告中"
				progress = clampf(float(response.get("report_progress_ticks", 0)) \
					/ maxi(1, int(response.get("plan", {}).get("report_ticks", 1))), 0, 1)
			elif int(response.get("report_tick", -1)) >= 0: status = "已报告"
			elif phase == "closed": status = "报告中止"
		elif actor_id == "officer":
			status = "交战" if hostile else "赶来" if phase == "approaching" else "未介入"
		if inactive:
			status = "倒地" if bool(actor.get("is_downed", false)) else "已离开"
		var fallback := not admitted_walk_paths.has(source_id)
		var display_name := String(response_display_names.get(actor_id, source_id))
		var text := display_name + " · " + status
		if fallback:
			text += " · 静帧替代"
		var foot := depth_project(pose["cell"], pose["z"])
		result.append({"actor_id": actor_id, "source_id": source_id,
			"name": display_name, "badge": display_name.right(1),
			"role": String(_actor_profession_pack(actor_id).get("role_label", "")),
			"text": text, "status": status, "hostile": hostile, "idle_fallback": fallback,
			"selected": actor_id == selected_target_id, "inactive": inactive,
			"hp": int(actor.get("stats", {}).get("hp", 0)),
			"hp_max": int(actor.get("stats", {}).get("hp_max", 1)),
			"cell": pose["cell"], "body_rect": _civilian_sprite_rect(foot, _room_character_size()),
			"anchor": foot - Vector2(0, _room_character_size().y * 0.5),
			"color": Color("#e1ac88") if hostile else Color("#c6cba6"), "report_progress": progress})
	return result


func _response_action_readout(actor_id: String) -> Dictionary:
	var cue := profession_action_cue_facts(actor_id)
	if not cue.is_empty():
		return {"text": cue["text"], "phase": cue["phase"], "progress": cue["progress"]}
	for fact: Dictionary in actor_facts:
		if fact.get("unit_id", "") != actor_id:
			continue
		var phase := String(fact.get("action_phase", ""))
		if phase == "hard_cc":
			return {"text": "受制", "phase": phase, "progress": -1.0}
		if phase not in ["windup", "active", "recovery"]:
			return {}
		var start := int(fact.get("action_start_tick", 0))
		var duration := int(fact.get("action_windup_ticks", 0))
		if phase in ["active", "recovery"]:
			start += duration
			duration = int(fact.get("action_active_ticks", 0))
		if phase == "recovery":
			start += duration
			duration = int(fact.get("action_recovery_ticks", 0))
		var name_copy := String(fact.get("action_skill_name", ""))
		if name_copy.is_empty(): name_copy = "行动"
		return {"text": name_copy + " · " + {"windup": "起手", "active": "出招", "recovery": "收势"}[phase],
			"phase": phase, "progress": clampf(float(combat_tick - start) / maxi(1, duration), 0, 1)}
	return {}


func _response_panel_rect() -> Rect2:
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	var extent := Vector2(164, 126) * factor
	var obstacles: Array[Rect2] = []
	for body: Dictionary in response_body_rects(): obstacles.append(body["rect"])
	var stack := prepared_card_stack_facts()
	if bool(stack.get("visible", false)): obstacles.append(stack["bounds"])
	for phase: Dictionary in depth_phase_label_facts(): obstacles.append(phase["rect"])
	var positions: Array[Vector2] = [Vector2(size.x - extent.x - 8 * factor, 66 * factor),
		Vector2(8 * factor, 66 * factor),
		Vector2(size.x - extent.x - 8 * factor, size.y - 43 * factor - extent.y),
		Vector2(8 * factor, size.y - 43 * factor - extent.y)]
	var best := Rect2(positions[0], extent)
	var least := INF
	for position: Vector2 in positions:
		var candidate := Rect2(position, extent)
		var overlap := 0.0
		for obstacle: Rect2 in obstacles:
			overlap += candidate.grow(2 * factor).intersection(obstacle).get_area()
		if overlap <= 0.0: return candidate
		if overlap < least:
			best = candidate
			least = overlap
	return best


func response_label_facts() -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	if not _response_enabled(): return result
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	var obstacles: Array[Rect2] = [_response_panel_rect()]
	for body: Dictionary in response_body_rects(): obstacles.append(body["rect"])
	var stack := prepared_card_stack_facts()
	if bool(stack.get("visible", false)): obstacles.append(stack["bounds"])
	for label: Dictionary in depth_phase_label_facts(): obstacles.append(label["rect"])
	for contact: Dictionary in profession_contact_facts(): obstacles.append(contact["rect"])
	for actor: Dictionary in response_actor_facts():
		var body: Rect2 = actor["body_rect"]
		var preferred := Rect2(Vector2(body.end.x + 3 * factor, body.position.y + body.size.y * 0.35), Vector2(18, 20) * factor)
		var offsets: Array[Vector2] = [Vector2.ZERO, Vector2(-body.size.x - 24 * factor, 0)]
		for distance: int in range(1, 6):
			offsets.append(Vector2(0, -24 * factor * distance))
			offsets.append(Vector2(0, 24 * factor * distance))
			offsets.append(Vector2(26 * factor * distance, 0))
			offsets.append(Vector2(-body.size.x - 24 * factor - 26 * factor * distance, 0))
		var placed := _depth_place_copy(preferred, offsets, obstacles)
		actor["rect"] = placed
		actor["hp_rect"] = Rect2(placed.position + Vector2(3, 15) * factor, Vector2(12, 2) * factor)
		actor["full_text"] = actor["text"]
		actor["text"] = actor["badge"]
		actor["font_size"] = maxi(1, int(10 * factor))
		obstacles.append(placed)
		result.append(actor)
	return result


## Local presentation DTO. It owns no actor, deck, clock or persisted facts.
func response_overlay_facts() -> Dictionary:
	if not _response_enabled(): return {"visible": false, "rows": []}
	var rows: Array[Dictionary] = []
	for actor: Dictionary in response_actor_facts(true):
		var action := {} if bool(actor["inactive"]) else _response_action_readout(String(actor["actor_id"]))
		if action.is_empty() and float(actor["report_progress"]) >= 0:
			action = {"text": "报告中", "phase": "reporting", "progress": actor["report_progress"]}
		rows.append({"actor_id": actor["actor_id"], "source_id": actor["source_id"], "name": actor["name"],
			"badge": actor["badge"], "status": actor["status"], "role": actor["role"],
			"idle_fallback": actor["idle_fallback"], "hp": actor["hp"], "hp_max": actor["hp_max"],
			"hostile": actor["hostile"], "selected": actor["selected"], "inactive": actor["inactive"],
			"report_progress": actor["report_progress"], "action": action})
	return {"visible": true, "scale": maxf(0.5, minf(size.x / 640.0, size.y / 360.0)),
		"panel_rect": _response_panel_rect(), "rows": rows, "labels": response_label_facts(),
		"page": _pursuit_panel_page(rows), "page_count": maxi(1, ceili(float(rows.size()) / 3.0)) if pursuit_mode else 1}


func _pursuit_panel_page(rows: Array) -> int:
	if not pursuit_mode: return 0
	for index in rows.size():
		if rows[index]["actor_id"] == selected_target_id: return int(index / 3)
	return 0


func _draw_response_labels() -> void:
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	for label: Dictionary in response_label_facts():
		var rect: Rect2 = label["rect"]
		var selected := bool(label["selected"])
		draw_line(rect.get_center(), label["anchor"], Color(label["color"], 0.38), factor, true)
		draw_rect(rect, Color("#151b18ef"))
		draw_rect(rect, Color("#e8c375") if selected else Color(label["color"], 0.6), false, factor)
		draw_string(ROOM_FONT, rect.position + Vector2(4, 11) * factor, label["text"],
			HORIZONTAL_ALIGNMENT_LEFT, -1, int(label["font_size"]), label["color"])
		var hp_rect: Rect2 = label["hp_rect"]
		draw_rect(hp_rect, Color("#514938"))
		hp_rect.size.x *= clampf(float(label["hp"]) / maxi(1, int(label["hp_max"])), 0, 1)
		draw_rect(hp_rect, label["color"])


## Presentation-only source bodies: no combat actor, pick target or HP allocation.
func reserved_body_facts() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	for id: String in reserved_bodies:
		var body: Dictionary = reserved_bodies[id]
		var cell := Vector2(int(body["cell"][0]), int(body["cell"][1]))
		var foot := _room_center(cell)
		out.append({"source_id": id, "cell": cell, "foot": foot,
			"rect": _civilian_sprite_rect(foot, _room_character_size()), "targetable": false,
			"status": "休养" if id == "npc.qinghe.lu_qing" else "昏迷", "idle_fallback": true})
	return out


func _draw_reserved_body(body: Dictionary) -> void:
	var sheet: Texture2D = actor_sheets.get(body["source_id"])
	if sheet != null:
		draw_texture_rect_region(sheet, body["rect"], Rect2(0, 48, 48, 48), Color("#b2aaa0"))
	var factor := maxf(0.5, size.x / 640.0)
	var rect: Rect2 = body["rect"]
	draw_string(UI.BODY_FONT, rect.position + Vector2(0, -3 * factor), String(body["status"]) + "·静帧替代", HORIZONTAL_ALIGNMENT_LEFT, -1, maxi(8, int(8 * factor)), UI.MUTED)
