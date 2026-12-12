extends "res://labs/combat_rt_lab/presentation/escort_height_board.gd"
## M3 presentation consumes the same sampled pose/contact geometry as simulation.

const TraversalGeometry = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")
const TRAVERSAL_ASSETS := "res://labs/combat_rt_lab/assets/escort_traversal_v1/"
var traversal_state: Dictionary = {}
var traversal_context: Dictionary = {}
var _traversal_textures: Dictionary = {}


func _ready() -> void:
	super._ready()
	for name: String in ["drain_open", "landing_marker", "air_shadow", "jump_start", "jump_air", "jump_land"]:
		var path := TRAVERSAL_ASSETS + name + ".png"
		if ResourceLoader.exists(path):
			_traversal_textures[name] = load(path)


func present_traversal_state(display_state: Dictionary, context: Dictionary) -> void:
	# Keep drawing and future projection calls unable to change the live ledger.
	traversal_state = display_state.duplicate(true)
	traversal_context = context.duplicate(true)
	queue_redraw()


func traversal_void_cell(cell: Vector2i) -> bool:
	return walk_board.get("elevation", {}).get("void_cells", []).has([cell.x, cell.y])


func _is_wall_cell(cell: Vector2i) -> bool:
	return not traversal_void_cell(cell) and super._is_wall_cell(cell)


func _draw_floor_level(level: int) -> void:
	super._draw_floor_level(level)
	for cell_value: Array in walk_board.get("elevation", {}).get("void_cells", []):
		var cell := Vector2i(int(cell_value[0]), int(cell_value[1]))
		if _visual_height(cell) != level:
			continue
		var center := _room_center(Vector2(cell))
		# A recessed aperture replaces the entire inherited blocked-floor patch.
		# There is no walkable grille, wall plinth, or filled tactical cell here.
		draw_colored_polygon(_diamond(center), Color("#182325"))
		_draw_traversal_piece("drain_open", center, Vector2(48, 36))


func order_cell_at_local_point(point: Vector2) -> Vector2i:
	var cell := super.order_cell_at_local_point(point)
	var best := INF if cell == Vector2i(-1, -1) else point.distance_squared_to(_room_center(Vector2(cell)))
	# Raised diamonds overlap the drain in projection. Include its nonstanding
	# footprint in the same closest-centre choice before accepting a gallery tile.
	for raw: Array in walk_board.get("elevation", {}).get("void_cells", []):
		var center := _room_center(Vector2(raw[0], raw[1]))
		if Geometry2D.is_point_in_polygon(point, _diamond(center)) and point.distance_squared_to(center) <= best:
			return Vector2i(-1, -1)
	return cell


func traversal_actor_pose(actor_id: String) -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if actor.is_empty():
		return {"ok": false}
	return TraversalGeometry.pose_at(traversal_state.get("board", {}), actor,
		int(traversal_state.get("spatial_tick", 0)))


func _actor_foot(actor: Dictionary) -> Vector2:
	var actor_id := String(actor.get("unit_id", ""))
	var canonical: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if String(canonical.get("lightness_phase", "idle")) != "idle":
		var pose := traversal_actor_pose(actor_id)
		if bool(pose.get("ok", false)):
			return traversal_pose_point(pose)
	return super._actor_foot(actor)


func traversal_pose_point(pose: Dictionary) -> Vector2:
	return height_ray_point(Vector2(float(pose["x_fp"]) / 128.0,
		float(pose["y_fp"]) / 128.0), float(pose["z"]))


func traversal_actor_marker(actor_id: String) -> Dictionary:
	var pose := traversal_actor_pose(actor_id)
	if not bool(pose.get("ok", false)):
		return {"visible": false}
	var airborne := bool(pose.get("airborne", false))
	return {"visible": true, "standing_outline": not airborne,
		"airborne": airborne, "foot": traversal_pose_point(pose),
		"shadow": traversal_shadow_point(pose)}


func traversal_shadow_point(pose: Dictionary) -> Vector2:
	var xy := Vector2(float(pose["x_fp"]) / 128.0, float(pose["y_fp"]) / 128.0)
	var floor_height := _visual_height(Vector2i(roundi(xy.x), roundi(xy.y)))
	return height_ray_point(xy, floor_height * 128.0)


func _draw_walk_cue() -> void:
	super._draw_walk_cue()
	for id_value: Variant in traversal_state.get("actors", {}).keys():
		var pose := traversal_actor_pose(String(id_value))
		if bool(pose.get("ok", false)) and bool(pose.get("airborne", false)):
			_draw_traversal_piece("air_shadow", traversal_shadow_point(pose), Vector2(48, 37))
	if not bool(traversal_context.get("visible", false)) or not bool(traversal_context.get("active", false)):
		return
	var from: Array = traversal_context.get("from_cell", [])
	var to: Array = traversal_context.get("to_cell", [])
	if from.size() != 2 or to.size() != 2:
		return
	var accepted := bool(traversal_context.get("busy", false))
	var legal := bool(traversal_context.get("legal", false))
	var landing := _room_center(Vector2(to[0], to[1]))
	if accepted or legal:
		_draw_traversal_piece("landing_marker", landing, Vector2(48, 36))
		var tag := "落点预留" if String(traversal_context.get("phase", "")) in ["startup", "air"] else "落地收势" \
			if accepted else "轻功落点"
		_draw_traversal_label(landing + Vector2(0, 15), tag)
		_draw_traversal_arc(from, to)
	if not accepted:
		var source := _room_center(Vector2(from[0], from[1]))
		_outline(_diamond(source, 3), Color("#cfb57c"), 1.1)
		_draw_traversal_label(source + Vector2(0, 15), "起跳格")


func _draw_traversal_arc(from: Array, to: Array) -> void:
	var duration := maxi(1, int(traversal_context.get("air_ticks", 18)))
	var display_actor := {"lightness_phase": "air", "lightness_from_x": int(from[0]),
		"lightness_from_y": int(from[1]), "lightness_to_x": int(to[0]), "lightness_to_y": int(to[1]),
		"lightness_takeoff_tick": 0, "lightness_landing_tick": duration,
		"lightness_from_z": HeightGrid.height_at(walk_board, from) * 128,
		"lightness_to_z": HeightGrid.height_at(walk_board, to) * 128,
		"lightness_arc_z": int(traversal_context.get("arc_z", 192))}
	var previous := Vector2.ZERO
	for k: int in range(duration + 1):
		var pose := TraversalGeometry.pose_at(walk_board, display_actor, k)
		if not bool(pose.get("ok", false)):
			return
		var point := traversal_pose_point(pose)
		if k > 0 and k % 2 == 0:
			draw_line(previous, point, Color("#d4bd8555"), 1.0, true)
		previous = point


func _draw_room_actor(actor: Dictionary) -> void:
	var actor_id := String(actor.get("unit_id", ""))
	var canonical: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	var phase := String(canonical.get("lightness_phase", "idle"))
	if actor_id != "player" or phase == "idle":
		super._draw_room_actor(actor)
		return
	var marker := traversal_actor_marker(actor_id)
	if not bool(marker.get("visible", false)):
		return
	var foot: Vector2 = marker["foot"]
	var w := float(_room_geometry()["half_width"])
	var sprite_scale := _room_character_size().x / 32.0
	if orthogonal_projection and not orthogonal_depth_projection and bool(marker.get("airborne", false)):
		# Top-down height is a pose/shadow/size cue; it never rotates the grid path.
		sprite_scale *= 1.12
	if bool(marker["standing_outline"]):
		_outline(_diamond(foot, 4), Color("#dec692"), 1.4)
	var texture: Texture2D = _traversal_textures.get("jump_start" if phase == "startup" else
		"jump_air" if phase == "air" else "jump_land", null)
	var direction := Vector2(int(canonical.get("lightness_to_x", 0)) - int(canonical.get("lightness_from_x", 0)),
		int(canonical.get("lightness_to_y", 0)) - int(canonical.get("lightness_from_y", 0)))
	draw_set_transform(foot, 0, Vector2(-1, 1) if board_direction_screen(direction).x < 0 else Vector2.ONE)
	if texture != null:
		draw_texture_rect(texture, Rect2(-Vector2(32, 54) * sprite_scale, texture.get_size() * sprite_scale), false)
	draw_set_transform(Vector2.ZERO)
	var bar := Rect2(foot + Vector2(-w * 0.38, -46 * sprite_scale - 8), Vector2(w * 0.76, 4))
	draw_rect(bar.grow(1), Color("#171917"))
	var hp := clampf(float(actor.get("hp", 0)) / maxf(1, float(actor.get("hp_max", 1))), 0, 1)
	draw_rect(Rect2(bar.position, Vector2(bar.size.x * hp, bar.size.y)), Color("#b76b58"))
	var copy := "起势" if phase == "startup" else "腾空" if phase == "air" else "落地收势"
	var width := 56.0 if phase == "recovery" else 32.0
	_room_phase_labels.append({"rect": Rect2(foot + Vector2(-width * 0.5, -46 * sprite_scale - 27),
		Vector2(width, 14)), "anchor": bar.get_center(), "text": copy, "color": Color("#ead2a0")})


func _draw_traversal_piece(name: String, center: Vector2, anchor: Vector2) -> void:
	if orthogonal_projection:
		var half := float(_room_geometry()["half_width"])
		if name == "drain_open":
			_draw_orthogonal_tile("drain_void", center)
			_outline(_diamond(center, 1.0), Color("#989980"), 1.0)
		elif name == "landing_marker":
			_outline(_diamond(center, half * 0.24), Color("#cfbd80"), 1.6)
		elif name == "air_shadow":
			draw_set_transform(center, 0, Vector2(1, 0.55))
			draw_circle(Vector2.ZERO, half * 0.38, Color("#07110d88"))
			draw_set_transform(Vector2.ZERO)
		return
	var texture: Texture2D = _traversal_textures.get(name, null)
	if texture == null:
		return
	var display_scale := float(_room_geometry()["half_width"]) / 32.0
	draw_texture_rect(texture, Rect2(center - anchor * display_scale,
		texture.get_size() * display_scale), false)


func _draw_traversal_label(center: Vector2, copy: String) -> void:
	var label_width := copy.length() * 10.0 + 8
	draw_rect(Rect2(center - Vector2(label_width * 0.5, 7), Vector2(label_width, 14)), Color("#19201bdf"))
	draw_string(ROOM_FONT, center + Vector2(-label_width * 0.5 + 4, 4), copy,
		HORIZONTAL_ALIGNMENT_LEFT, -1, 10, Color("#d4bd85"))


func height_projectile_motion(projectile: Dictionary) -> Dictionary:
	if not bool(projectile.get("lightness_line", false)):
		return super.height_projectile_motion(projectile)
	var shot := _traversal_shot(projectile)
	var motion := SpatialHit.projectile_motion(shot, int(traversal_state.get("spatial_tick", 0)))
	if not bool(motion.get("ok", false)):
		return {"point": Vector2.ZERO, "direction": Vector2.RIGHT, "progress": 0.0}
	var contact := SpatialHit.projectile_contact(traversal_state, shot)
	var end: Array = contact.get("point_fp", motion["to_fp"])
	var start: Array = motion["from_fp"]
	var point := _traversal_ray_point(end)
	var vector := (point - _traversal_ray_point(start)).normalized()
	if vector.is_zero_approx():
		var following := [int(end[0]) + int(shot["dx"]) * 8, int(end[1]) + int(shot["dy"]) * 8,
			int(end[2]) + float(shot["dz"]) * 8 / maxi(1, int(shot["aim_distance_fp"]))]
		vector = (_traversal_ray_point(following) - point).normalized()
	return {"point": point, "direction": vector, "progress": float(contact.get("num", 1)) \
		/ maxf(1, float(contact.get("den", 1))), "point_fp": end.duplicate()}


func _traversal_shot(projectile: Dictionary) -> Dictionary:
	var cell: Array = projectile.get("cell", [0, 0])
	return {"x": int(cell[0]), "y": int(cell[1]), "dx": int(projectile.get("facing_x", 0)),
		"dy": int(projectile.get("facing_y", 0)), "owner_id": String(projectile.get("owner_id", "")),
		"next_tick": int(projectile.get("next_tick", 0)), "ticks_per_cell": int(projectile.get("ticks_per_cell", 1)),
		"z0": int(projectile.get("z0", 96)), "dz": int(projectile.get("dz", 0)),
		"aim_distance_fp": int(projectile.get("aim_distance_fp", 128)),
		"travelled": int(projectile.get("travelled", 0))}


func _traversal_ray_point(point: Array) -> Vector2:
	return height_ray_point(Vector2(float(point[0]) / 128.0, float(point[1]) / 128.0), float(point[2]))


func _draw_height_windup_ray(actor: Dictionary) -> void:
	if traversal_state.is_empty():
		return
	var id := String(actor.get("unit_id", ""))
	var canonical: Dictionary = traversal_state.get("actors", {}).get(id, {})
	var distance := int(canonical.get("action_aim_distance_fp", 0))
	if distance < 128:
		return
	var pose := traversal_actor_pose(id)
	if not bool(pose.get("ok", false)) or bool(pose.get("airborne", false)):
		return
	var z0 := int(pose["z"]) + SpatialHit.MUZZLE_Z
	var shot := {"x": int(canonical["cell_x"]), "y": int(canonical["cell_y"]),
		"dx": int(canonical.get("action_facing_x", 0)), "dy": int(canonical.get("action_facing_y", 0)),
		"owner_id": id, "z0": z0, "dz": int(canonical.get("action_aim_z", z0)) - z0,
		"aim_distance_fp": distance, "travelled": 0, "ticks_per_cell": 1,
		"next_tick": int(traversal_state.get("spatial_tick", 0))}
	var color := Color("#dfa264") if String(actor.get("side", "")) == "enemy" else Color("#e7cf8a")
	for _step: int in range(int(actor.get("action_range_cells", 1))):
		var motion := SpatialHit.projectile_motion(shot, int(traversal_state.get("spatial_tick", 0)))
		# A windup cue intersects current body poses, not a replay of their prior
		# motion repeated at every future ray cell. Live shots retain swept contact.
		var contact := SpatialHit.projectile_contact(traversal_state, shot, false)
		if not bool(motion.get("ok", false)) or not bool(contact.get("ok", false)):
			break
		var start := _traversal_ray_point(motion["from_fp"])
		var end := _traversal_ray_point(contact["point_fp"])
		draw_line(start, end, Color(color, 0.55), 1.4, true)
		if bool(contact.get("blocked", false)):
			draw_line(end - Vector2(3, 3), end + Vector2(3, 3), color, 1.4)
			draw_line(end + Vector2(-3, 3), end + Vector2(3, -3), color, 1.4)
		if bool(contact.get("blocked", false)) or not String(contact.get("target_id", "")).is_empty():
			break
		shot["x"] = int(shot["x"]) + int(shot["dx"])
		shot["y"] = int(shot["y"]) + int(shot["dy"])
		shot["travelled"] = int(shot["travelled"]) + 1
