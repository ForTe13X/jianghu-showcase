extends "res://labs/combat_rt_lab/presentation/escort_ledger_board.gd"
## Actual Bamboo model plus the accepted RT grid. Inherited command/picking
## signals stay local; this view never creates source poses or battle outcomes.

const BambooLayout = preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")
const BambooCatalog = preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const BambooField = preload("res://game/world/bamboo_field_source.gd")
const BambooRegion = preload("res://game/battle/bamboo_scene_region.gd")
const BambooProtocol = preload("res://game/battle/bamboo_battle_protocol.gd")
const BattleCues = preload("res://game/battle/bamboo_battle_cues.gd")
const KeeperBinding = preload("res://labs/skeleton_lab/presentation/keeper_hut_model_view.gd")
const BattleArt = preload("res://game/battle/bamboo_battle_art.gd")
const WorldTechniqueIcons = preload("res://labs/combat_rt_lab/presentation/d01_world_technique_icons.gd")
var _bamboo_geometry: Dictionary = {}
var _bamboo_template: Dictionary = {}
var _bamboo_model: BambooRoadModelView
var _bamboo_suspended := false
var _bamboo_frame_actors: Array[Dictionary] = []


## Exploration can suspend an already drawn picture. A battle may begin in
## draft, so its first frozen source frame (and a paused resize) needs one draw.
## This local visual policy never advances the session or a simulation clock.
class BattleModelView extends "res://labs/skeleton_lab/presentation/bamboo_road_model_view.gd":
	func _sync_occlusion() -> void:
		super._sync_occlusion()
		# This battle owns its model instance. Expose the complete fighting floor,
		# even while the player is in front of the roof's source coverage boundary.
		# Retain the existing opaque shadow path; coverage facts remain truthful.
		var roof: Variant = _occluder_nodes.get("pavilion_roof")
		if roof is Node3D: _set_group_alpha(roof as Node3D, 0.32)

	func presentation_snapshot() -> Dictionary:
		var result := super.presentation_snapshot()
		result["battle_roof_policy"] = "pavilion_shadow_only_v1" if _enabled else "inactive"
		return result

	func _refresh_liveness() -> void:
		if _viewport == null: return
		var live := _enabled and is_inside_tree() and is_visible_in_tree() and not is_queued_for_deletion()
		_viewport.render_target_update_mode = SubViewport.UPDATE_DISABLED if not live \
			else SubViewport.UPDATE_ONCE if _frame.get("suspended", false) else SubViewport.UPDATE_ALWAYS


func configure_bamboo_geometry(geometry: Dictionary) -> bool:
	var context := BambooField.compile()
	if context == null or not BambooRegion.validate(context, geometry): return false
	var template := BambooCatalog.template_for(BambooField.TILE_ID)
	if not BambooCatalog.is_valid_template(template) or not BambooLayout.matches_template(template): return false
	_bamboo_geometry = geometry.duplicate(true)
	_bamboo_template = template
	if is_node_ready(): _sync_bamboo_model()
	queue_redraw()
	return true


func _ready() -> void:
	super._ready()
	_bamboo_model = BattleModelView.new()
	_bamboo_model.name = "BambooBattleSourceModel"
	# Keep the source image above the inherited screen background and below this
	# canvas' tactical ink. HUD/draft remain at their own higher scene layers.
	z_index = 2
	_bamboo_model.z_as_relative = false
	_bamboo_model.z_index = 1
	add_child(_bamboo_model)
	resized.connect(_sync_bamboo_model)
	_sync_bamboo_model()


func present_traversal_state(display_state: Dictionary, context: Dictionary) -> void:
	super.present_traversal_state(display_state, context)
	_sync_bamboo_model()


func configure_live_viewport(safe_rect: Rect2, logical_cell_size: float = 44.0,
		canvas_size: Vector2 = Vector2.ZERO) -> void:
	super.configure_live_viewport(safe_rect, logical_cell_size, canvas_size)
	_sync_bamboo_model()


func set_bamboo_suspended(suspended: bool) -> void:
	_bamboo_suspended = suspended
	_sync_bamboo_model()


## The model's admitted source registration is uniformly scaled, zero yaw.
## Grid, source feet, aim and picking all use this same transform, including
## the narrowed frozen board during draft. The real model camera stays at35deg.
func _room_geometry() -> Dictionary:
	var factor := maxf(0.5, minf(_live_canvas_size.x / 640.0, _live_canvas_size.y / 360.0))
	var edge := _live_logical_cell_size * factor
	var pose := depth_actor_pose("player")
	var focus := Vector2(board_width - 1, board_height - 1) * 0.5 if pose.is_empty() else Vector2(pose["cell"])
	var origin := size * Vector2(0.5, 0.60) - (focus + Vector2.ONE * 0.5) * edge
	return {"mode": "orthogonal_depth", "height_projection": "absolute_z", "camera_policy": "bamboo_source_follow_v1",
		"cell_size": edge, "cell_depth": edge, "height_rise": edge * 0.5,
		"half_width": edge * 0.5, "half_height": edge * 0.5, "origin": origin,
		"board_rect": Rect2(origin, Vector2(board_width, board_height) * edge),
		"play_safe_rect": Rect2(Vector2.ZERO, size), "clip_rect": Rect2(Vector2.ZERO, size), "scale": factor}


func board_direction_screen(direction: Vector2) -> Vector2:
	return direction.normalized()


func source_pixel_for_cell(cell: Vector2) -> Vector2:
	if _bamboo_geometry.is_empty(): return Vector2.INF
	var origin: Array = _bamboo_geometry["source_origin_subpx"]
	return Vector2(origin[0], origin[1]) / 1000.0 + (cell + Vector2.ONE * 0.5) * 32.0


func source_to_board_transform() -> Transform2D:
	var geometry := _room_geometry()
	var factor := float(geometry["cell_size"]) / 32.0
	var source_origin := source_pixel_for_cell(Vector2(-0.5, -0.5))
	return Transform2D(Vector2(factor, 0), Vector2(0, factor), Vector2(geometry["origin"]) - source_origin * factor)


func order_cell_at_local_point(point: Vector2) -> Vector2i:
	if not Rect2(Vector2.ZERO, size).has_point(point) or _bamboo_geometry.is_empty(): return Vector2i(-1, -1)
	var geometry := _room_geometry()
	var local := (point - Vector2(geometry["origin"])) / float(geometry["cell_size"])
	var cell := Vector2i(floori(local.x), floori(local.y))
	if cell.x < 0 or cell.y < 0 or cell.x >= board_width or cell.y >= board_height \
			or terrain_rows[cell.y].substr(cell.x, 1) == "#": return Vector2i(-1, -1)
	return cell


func _actor_at_local_point(point: Vector2) -> String:
	if not Rect2(Vector2.ZERO, size).has_point(point): return ""
	var selected := ""
	var depth := -INF
	for id: String in BambooProtocol.ACTOR_IDS:
		var actor: Dictionary = traversal_state.get("actors", {}).get(id, {})
		if actor.is_empty() or actor.get("is_downed", false) or actor.get("is_escaped", false): continue
		var rect := depth_actor_hit_rect(actor)
		if rect.has_point(point) and rect.end.y > depth: selected = id; depth = rect.end.y
	return selected


func depth_actor_hit_rect(actor: Dictionary) -> Rect2:
	var frame := _actor_frame(String(actor.get("unit_id", "")))
	if frame.is_empty(): return Rect2()
	var factor := float(_room_geometry()["cell_size"]) / 32.0
	var foot: Vector2 = source_to_board_transform() * frame["source_feet"]
	return Rect2(foot - Vector2(frame["feet_pivot"]) * factor, Vector2(frame["native_size"]) * factor)


func _actor_frame(id: String) -> Dictionary:
	if id not in BambooProtocol.ACTOR_IDS: return {}
	var actor: Dictionary = traversal_state.get("actors", {}).get(id, {})
	var pose := depth_actor_pose(id)
	if actor.is_empty() or pose.is_empty(): return {}
	var feet := source_pixel_for_cell(pose["cell"])
	# Actions use their locked combat clock; ordinary motion may finish during
	# terminal spatial drain after combat_tick has stopped.
	var clock := "spatial_tick" if actor.get("action_phase", "idle") == "idle" else "combat_tick"
	var selected := BattleArt.select(actor, int(traversal_state.get(clock, 0)), feet)
	if selected.is_empty(): return {}
	var direction: Vector2i = selected["facing"]
	var row := 2 if direction.x > 0 else 1 if direction.x < 0 else 3 if direction.y < 0 else 0
	var facts := selected.duplicate(true)
	facts.erase("texture")
	facts["id"] = id; facts["clock"] = clock
	facts["texture_path"] = (selected["texture"] as Texture2D).resource_path
	var offset := Vector2(12, 33) if id == "player" else Vector2(16, 41)
	return {"id": id, "source_body_origin": feet - offset, "source_feet": feet,
		"texture": selected["texture"], "region": selected["region"],
		"native_size": selected["native_size"], "feet_pivot": selected["feet_pivot"],
		"tint": Color("#a2a493") if actor.get("is_downed", false) else Color.WHITE,
		"facing_row": row, "frame": selected["frame_index"], "frame_kind": selected["kind"], "art_mode": selected["kind"],
		"locomotion": "walk" if actor.get("is_moving", false) else "idle", "player": id == "player",
		"visible": selected["visible"], "art_facts": facts}


func _sync_bamboo_model() -> void:
	if not is_node_ready() or not is_instance_valid(_bamboo_model) or _bamboo_geometry.is_empty() \
			or traversal_state.is_empty() or size.x <= 0 or size.y <= 0: return
	_bamboo_frame_actors.clear()
	for id: String in BambooProtocol.ACTOR_IDS:
		var frame := _actor_frame(id)
		if not frame.is_empty(): _bamboo_frame_actors.append(frame)
	var display_scale := get_viewport().get_stretch_transform().get_scale().abs()
	var render_scale := maxf(1.0, maxf(display_scale.x, display_scale.y))
	_bamboo_model.size = size
	_bamboo_model.present({"schema_version": 1, "enabled": true, "source_tile_id": BambooField.TILE_ID,
		"local_area_id": "exterior", "layout": _bamboo_template["bamboo_road_layout"].duplicate(true),
		"keeper_binding": _keeper_binding(), "source_to_view": source_to_board_transform(),
		"view_rect": Rect2(Vector2.ZERO, size),
		"render_target_size": Vector2i(((size + Vector2(256, 256)) * render_scale).ceil()).clamp(Vector2i(128, 128), Vector2i(4096, 4096)),
		"overview": false, "suspended": _bamboo_suspended, "actors": _bamboo_frame_actors})
	queue_redraw()


func _keeper_binding() -> Dictionary:
	return {"schema_version": 1, "enabled": true, "source_tile_id": BambooField.TILE_ID,
		"local_area_id": "exterior", "prop_index": 0, "source_draw_rect": KeeperBinding.SOURCE_DRAW_RECT,
		"source_collision_rect": KeeperBinding.SOURCE_BASE_RECT, "source_depth_anchor": KeeperBinding.SOURCE_DEPTH,
		"source_door_hotspot": KeeperBinding.SOURCE_DOOR, "source_return_player_origin": KeeperBinding.SOURCE_RETURN,
		"source_anchors": KeeperBinding.SOURCE_ANCHORS.duplicate(true)}


func prepared_card_stack_facts() -> Dictionary:
	var stack := super.prepared_card_stack_facts()
	if not stack.get("visible", false): return stack
	var factor := _live_scale()
	var body := depth_actor_hit_rect(traversal_state["actors"]["player"])
	var front := Rect2(Vector2(body.get_center().x - 9 * factor, body.position.y - 23 * factor), Vector2(18, 18) * factor)
	var bounds := front
	for index in stack["cards"].size():
		var rect := Rect2(front.position - Vector2(0, 13 * index) * factor, front.size)
		stack["cards"][index]["rect"] = rect; bounds = bounds.merge(rect)
	stack["bounds"] = bounds; stack["horizontal_shift"] = 0.0
	return stack


func _draw_prepared_card_stack() -> void:
	var stack := prepared_card_stack_facts()
	if not stack.get("visible", false): return
	var factor: float = stack["scale"]
	for index in range(stack["cards"].size() - 1, -1, -1):
		var card: Dictionary = stack["cards"][index]
		var rect: Rect2 = card["rect"]
		draw_rect(rect.grow(factor), Color("#e1c487") if index == 0 else Color("#68715c"))
		draw_rect(rect, Color("#202c24"))
		var icon := WorldTechniqueIcons.texture_for_skill(card["skill_id"])
		if icon == null: icon = TechniqueIcons.ICONS.get(card["icon"])
		if icon != null: draw_texture_rect(icon, rect.grow(-2 * factor), false)
		else: draw_line(rect.position + Vector2(4, 13) * factor, rect.position + Vector2(13, 4) * factor, Color("#d8c795"), 2 * factor)


## Contact ink shares the accepted source foot. It has no filled occupancy
## slab: this canvas is above the 3D sprites, so a fill would wash out boots.
## Selection brackets sit outside the complete body/action canvas instead.
func bamboo_actor_marker_facts(actor_id: String) -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	var pose := depth_actor_pose(actor_id)
	if actor_id not in BambooProtocol.ACTOR_IDS or actor.is_empty() or pose.is_empty() \
			or actor.get("is_downed", false) or actor.get("is_escaped", false): return {"visible": false}
	var factor := _live_scale()
	var foot := depth_project(pose["cell"], float(pose["z"]))
	var body := depth_actor_hit_rect(actor)
	var radius := Vector2(7, 2.4) * factor
	var contact := PackedVector2Array()
	for index in 25:
		var angle := TAU * index / 24.0
		contact.append(foot + Vector2(cos(angle), sin(angle)) * radius)
	var direction := PackedVector2Array()
	if actor_id == "player":
		var heading := board_direction_screen(Vector2(int(actor.get("facing_x", 0)), int(actor.get("facing_y", 0))))
		if not heading.is_zero_approx():
			var tip := foot + heading * 10 * factor
			var side := heading.orthogonal() * 2 * factor
			direction = PackedVector2Array([tip - heading * 3 * factor + side, tip, tip - heading * 3 * factor - side])
	var brackets: Array[PackedVector2Array] = []
	if actor_id == selected_target_id:
		var outer := body.grow(2.5 * factor)
		var length := 5.0 * factor
		for corner: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(-1, 1), Vector2(1, 1)]:
			var point := outer.get_center() + outer.size * 0.5 * corner
			brackets.append(PackedVector2Array([point - Vector2(corner.x * length, 0), point,
				point - Vector2(0, corner.y * length)]))
	var hp := Rect2(Vector2(foot.x - 10 * factor, maxf(foot.y + 6 * factor, body.end.y + 3 * factor)), Vector2(20, 1.5) * factor)
	return {"visible": true, "actor_id": actor_id, "foot": foot, "body_rect": body,
		"contact_outline": contact, "contact_bounds": Rect2(foot - radius, radius * 2),
		"direction_outline": direction, "selection_brackets": brackets, "hp_rect": hp}


func _draw_room_actor_ground_mark(actor: Dictionary, _foot: Vector2, _width: float) -> void:
	var marker := bamboo_actor_marker_facts(String(actor.get("unit_id", "")))
	if not marker.get("visible", false): return
	var color := Color("#c3d0a6cc") if marker["actor_id"] == "player" else Color("#bba98acc")
	draw_polyline(marker["contact_outline"], color, maxf(0.8, _live_scale() * 0.8), true)
	if not (marker["direction_outline"] as PackedVector2Array).is_empty():
		draw_polyline(marker["direction_outline"], Color("#f0df9b"), _live_scale(), true)
	for bracket: PackedVector2Array in marker["selection_brackets"]:
		draw_polyline(bracket, Color("#e2b96a"), _live_scale(), true)


## Flat Bamboo has no elevation/aim-z fields. Its visible commitments must not
## fall through the inherited height-only queries or projectile renderer.
func _draw_threat_cells() -> void:
	var factor := _live_scale()
	for id: String in BambooProtocol.ACTOR_IDS:
		var actor: Dictionary = traversal_state.get("actors", {}).get(id, {})
		var color := Color("#e6a17d") if actor.get("side", "") == "enemy" else Color("#c6d9af")
		for cell: Vector2i in BattleCues.melee_cells(traversal_state, id):
			var center := depth_project(Vector2(cell), 0.0)
			var half := float(_room_geometry()["cell_size"]) * 0.5 - 3 * factor
			# Open corner marks leave the target's boots and action frame visible.
			for corner: Vector2 in [Vector2(-1, -1), Vector2(1, -1), Vector2(-1, 1), Vector2(1, 1)]:
				var point := center + corner * half
				var length := 5 * factor
				var stroke := PackedVector2Array([point - Vector2(corner.x * length, 0), point,
					point - Vector2(0, corner.y * length)])
				draw_polyline(stroke, Color("#13201c"), 3 * factor, true)
				draw_polyline(stroke, color, maxf(1.0, factor), true)


func _draw_height_windup_ray(actor: Dictionary) -> void:
	var factor := _live_scale()
	var color := Color("#e6a17d") if actor.get("side", "") == "enemy" else Color("#c6d9af")
	for segment: Dictionary in BattleCues.windup_segments(traversal_state, String(actor.get("unit_id", ""))):
		var start := depth_project(segment["from"], 0.0) - Vector2(0, 8 * factor)
		var finish := depth_project(segment["to"], 0.0) - Vector2(0, 8 * factor)
		var length := start.distance_to(finish)
		var direction := (finish - start).normalized()
		var offset := 0.0
		while offset < length:
			var dash_end := minf(length, offset + 4 * factor)
			draw_line(start + direction * offset, start + direction * dash_end, Color("#14201c"), 3 * factor, true)
			draw_line(start + direction * offset, start + direction * dash_end, color, maxf(1.0, factor), true)
			offset += 7 * factor
		if segment["blocked"]:
			var side := direction.orthogonal() * 3 * factor
			draw_line(finish - side, finish + side, Color("#14201c"), 3 * factor, true)
			draw_line(finish - side, finish + side, color, maxf(1.0, factor), true)


func _draw_projectiles() -> void:
	var factor := _live_scale()
	for shot: Dictionary in BattleCues.projectiles(traversal_state):
		var point := depth_project(shot["cell"], 0.0) - Vector2(0, 8 * factor)
		var direction := Vector2(shot["direction"])
		var tail := point - direction * 12 * factor
		draw_line(tail, point, Color("#111d18"), 4 * factor, true)
		draw_line(tail, point, Color("#f0dfaa"), 1.8 * factor, true)
		draw_line(tail - direction * 5 * factor, tail,
			Color("#d99b7b") if shot["side"] == "enemy" else Color("#b9d3b0"), factor, true)


func bamboo_phase_badge_facts() -> Array[Dictionary]:
	var badges: Array[Dictionary] = []
	var obstacles: Array[Rect2] = []
	# Downed actors still have a visible source sprite. A nearby live actor's
	# badge must leave that canvas clear as well as the standing action bodies.
	for id: String in BambooProtocol.ACTOR_IDS:
		var actor: Dictionary = traversal_state.get("actors", {}).get(id, {})
		if not actor.is_empty() and not actor.get("is_escaped", false):
			obstacles.append(depth_actor_hit_rect(actor))
	var stack := prepared_card_stack_facts()
	if stack.get("visible", false): obstacles.append(stack["bounds"])
	var factor := _live_scale()
	for id: String in BambooProtocol.ACTOR_IDS:
		var phase := BattleCues.phase(traversal_state, id)
		if not phase["visible"]: continue
		var body := depth_actor_hit_rect(traversal_state["actors"][id])
		if not Rect2(Vector2.ZERO, size).intersects(body): continue
		var width := ROOM_FONT.get_string_size(phase["text"], HORIZONTAL_ALIGNMENT_LEFT, -1, maxi(8, roundi(9 * factor))).x + 8 * factor
		var preferred := Rect2(Vector2(body.end.x + 4 * factor, body.position.y + 3 * factor), Vector2(width, 16 * factor))
		var offsets: Array[Vector2] = [Vector2.ZERO, Vector2(-width - body.size.x - 8 * factor, 0),
			Vector2(0, -24 * factor), Vector2(-width - body.size.x - 8 * factor, -24 * factor),
			Vector2(0, body.size.y + 7 * factor)]
		var rect := _bamboo_place_badge(preferred, offsets, obstacles)
		phase["actor_id"] = id; phase["rect"] = rect
		phase["color"] = Color("#f1ce83") if phase["counter_window"] else Color("#acb6a9") \
			if phase["phase"] in ["recovery", "hard_cc"] else Color("#e6a17d") \
			if traversal_state["actors"][id]["side"] == "enemy" else Color("#c6d9af")
		badges.append(phase); obstacles.append(rect)
	return badges


func _bamboo_place_badge(preferred: Rect2, offsets: Array[Vector2], obstacles: Array[Rect2]) -> Rect2:
	var safe := Rect2(Vector2.ZERO, size).grow(-3 * _live_scale())
	var best := preferred
	var least := INF
	for offset: Vector2 in offsets:
		var rect := Rect2(preferred.position + offset, preferred.size)
		rect.position.x = clampf(rect.position.x, safe.position.x, maxf(safe.position.x, safe.end.x - rect.size.x))
		rect.position.y = clampf(rect.position.y, safe.position.y, maxf(safe.position.y, safe.end.y - rect.size.y))
		var overlap := 0.0
		for obstacle: Rect2 in obstacles: overlap += rect.grow(_live_scale()).intersection(obstacle).get_area()
		if overlap <= 0.0: return rect
		if overlap < least: best = rect; least = overlap
	return best


func _draw_bamboo_phase_badges() -> void:
	var factor := _live_scale()
	for badge: Dictionary in bamboo_phase_badge_facts():
		var rect: Rect2 = badge["rect"]
		var color: Color = badge["color"]
		draw_rect(rect, Color("#14201bef"))
		draw_rect(rect, Color(color, 0.55), false, maxf(1.0, factor))
		draw_string(ROOM_FONT, rect.position + Vector2(4, 10.5) * factor, badge["text"],
			HORIZONTAL_ALIGNMENT_LEFT, -1, maxi(8, roundi(9 * factor)), color)
		if badge["has_progress"]:
			var ratio: float = 1.0 - badge["progress"] if badge["phase"] == "recovery" else badge["progress"]
			var bar := Rect2(rect.position + Vector2(3 * factor, rect.size.y - 3 * factor), Vector2(rect.size.x - 6 * factor, factor))
			draw_rect(bar, Color("#3d4b3f"))
			draw_rect(Rect2(bar.position, Vector2(bar.size.x * ratio, bar.size.y)), color)


func _draw() -> void:
	if _bamboo_geometry.is_empty() or board_width <= 0 or terrain_rows.size() != board_height: return
	var geometry := _room_geometry()
	var edge: float = geometry["cell_size"]
	var origin: Vector2 = geometry["origin"]
	var first := Vector2i(maxi(0, floori(-origin.x / edge)), maxi(0, floori(-origin.y / edge)))
	var last := Vector2i(mini(board_width - 1, ceili((size.x - origin.x) / edge)), mini(board_height - 1, ceili((size.y - origin.y) / edge)))
	var bodies: Array[Rect2] = []
	for id: String in BambooProtocol.ACTOR_IDS:
		if traversal_state.get("actors", {}).has(id): bodies.append(depth_actor_hit_rect(traversal_state["actors"][id]))
	for y in range(first.y, last.y + 1):
		for x in range(first.x, last.x + 1):
			var rect := Rect2(origin + Vector2(x, y) * edge, Vector2.ONE * edge)
			var crosses_body := false
			for body: Rect2 in bodies:
				if body.intersects(rect): crosses_body = true; break
			if crosses_body: continue # Grid ink must not cross heads, weapons or action frames.
			if terrain_rows[y].substr(x, 1) == "#":
				draw_rect(rect.grow(-1), Color("#101c1838"))
				draw_line(rect.position + Vector2(3, 3), rect.end - Vector2(3, 3), Color("#b9a87b35"), 1.0)
			draw_rect(rect, Color("#d6d0a94d"), false, maxf(1.0, _live_scale() * 0.65), true)
	_draw_walk_cue()
	_draw_threat_cells()
	_draw_projectiles()
	_draw_room_impacts()
	for actor: Dictionary in actor_facts:
		if actor.get("unit_id") not in BambooProtocol.ACTOR_IDS: continue
		var pose := depth_actor_pose(actor["unit_id"])
		if pose.is_empty(): continue
		var foot := depth_project(pose["cell"], float(pose["z"]))
		_draw_room_actor_ground_mark(actor, foot, edge * 0.45)
		var marker := bamboo_actor_marker_facts(actor["unit_id"])
		if not marker.get("visible", false): continue
		var bar: Rect2 = marker["hp_rect"]
		draw_rect(bar, Color("#17201b"))
		draw_rect(Rect2(bar.position, Vector2(bar.size.x * clampf(float(actor.get("hp", 0)) / maxf(1.0, float(actor.get("hp_max", 1))), 0.0, 1.0), bar.size.y)),
			Color("#d2c08a") if actor["unit_id"] == "player" else Color("#b96f59"))
		if actor.get("action_shape", "") == "line_projectile": _draw_height_windup_ray(actor)
	_draw_bamboo_phase_badges()
	_draw_prepared_card_stack()
	_draw_bamboo_bearings()


func _draw_bamboo_bearings() -> void:
	var factor := _live_scale()
	var safe := Rect2(Vector2.ZERO, size).grow(-16 * factor)
	if not safe.has_area(): return
	for id: String in BambooProtocol.ENEMY_IDS:
		var actor: Dictionary = traversal_state.get("actors", {}).get(id, {})
		var pose := depth_actor_pose(id)
		if actor.is_empty() or pose.is_empty() or actor.get("is_downed", false): continue
		var point := depth_project(pose["cell"], float(pose["z"]))
		if safe.has_point(point): continue
		var direction := (point - safe.get_center()).normalized()
		var distance := INF
		if not is_zero_approx(direction.x): distance = minf(distance, safe.size.x * 0.5 / absf(direction.x))
		if not is_zero_approx(direction.y): distance = minf(distance, safe.size.y * 0.5 / absf(direction.y))
		var tip := safe.get_center() + direction * distance
		var side := direction.orthogonal() * 4 * factor
		draw_colored_polygon(PackedVector2Array([tip, tip - direction * 9 * factor + side, tip - direction * 9 * factor - side]), Color("#d09b72"))
		draw_string(ROOM_FONT, tip - direction * 20 * factor + Vector2(-4, 3) * factor,
			"网" if id == "netter" else "刀", HORIZONTAL_ALIGNMENT_LEFT, -1, maxi(8, roundi(9 * factor)), Color("#d9c596"))


func bamboo_presentation_snapshot() -> Dictionary:
	return {"geometry_hash": StateHash.of(_bamboo_geometry), "source_to_board": source_to_board_transform(),
		"actor_ids": _bamboo_frame_actors.map(func(row: Dictionary) -> String: return row["id"]),
		"actor_art": _bamboo_frame_actors.map(func(row: Dictionary) -> Dictionary: return row["art_facts"].duplicate(true)),
		"model": _bamboo_model.presentation_snapshot() if is_instance_valid(_bamboo_model) else {},
		"grid_size": Vector2i(board_width, board_height), "prepared": prepared_card_stack_facts(),
		"phase_badges": bamboo_phase_badge_facts()}
