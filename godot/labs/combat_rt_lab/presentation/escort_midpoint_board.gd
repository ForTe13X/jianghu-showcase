extends "res://labs/combat_rt_lab/presentation/escort_roles_board.gd"
## Canonical cell markers are separate from smooth bodies and committed shot cues.
const TechniqueIcons = preload("res://labs/combat_rt_lab/presentation/escort_technique_icons.gd")


func _init() -> void:
	orthogonal_projection = true


func _commit_display_enabled() -> bool:
	# Both explicit comparison policies get truthful markers in this new skin.
	# The original M4 scene and absent-key consumers retain their original renderer.
	return String(traversal_state.get("board", {}).get("movement_commit_policy", "")) in ["midpoint_v1", "end_step"]


func _draw() -> void:
	super._draw()
	if not _commit_display_enabled():
		return
	# Thin committed rays and their honest caps stay readable over timber and
	# cutaway wall art. They do not change the shared query's stopping point.
	for actor: Dictionary in actor_facts:
		if String(actor.get("action_shape", "")) == "line_projectile":
			_draw_height_windup_ray(actor)
	_draw_prepared_card_stack()


func prepared_card_stack_facts() -> Dictionary:
	# Only the owner's own prepared instances enter this visual projection.
	# Enemy deck state and future offers are never used for an overhead stack.
	var hero: Dictionary = traversal_state.get("actors", {}).get("player", {})
	if not orthogonal_projection or hero.is_empty() or String(traversal_state.get("phase", "")) != "action" \
			or not String(traversal_state.get("terminal_result", "")).is_empty() \
			or bool(hero.get("is_downed", false)) or bool(hero.get("is_escaped", false)):
		return {"visible": false, "actor_id": "player", "cards": []}
	var deck: Dictionary = hero.get("deck_state", {})
	var prepared: Array = deck.get("prepared", [])
	if prepared.is_empty():
		return {"visible": false, "actor_id": "player", "cards": []}
	var scale_factor := maxf(0.5, size.x / 640.0)
	var foot := _midpoint_sprite_point(hero)
	if String(hero.get("lightness_phase", "idle")) != "idle":
		var pose := traversal_actor_pose("player")
		if bool(pose.get("ok", false)):
			foot = traversal_pose_point(pose)
	var front := Rect2(foot + Vector2(-9 * scale_factor, -_room_character_size().y - 30 * scale_factor),
		Vector2(18, 21) * scale_factor)
	var cards: Array[Dictionary] = []
	var bounds := front
	for index: int in range(prepared.size()):
		var instance := String(prepared[index])
		var skill_id := String(deck.get("skill_by_instance", {}).get(instance, ""))
		var skill: Dictionary = traversal_state.get("skills", {}).get(skill_id, {})
		var card := Rect2(front.position + Vector2(5, -3) * scale_factor * index, front.size)
		bounds = bounds.merge(card)
		cards.append({"index": index, "instance_id": instance, "skill_id": skill_id,
			"display_name": String(skill.get("display_name", "招式")), "rect": card,
			"current": index == 0, "icon": _prepared_icon_kind(skill_id)})
	return {"visible": true, "actor_id": "player", "cards": cards, "bounds": bounds,
		"scale": scale_factor, "foot": foot, "source": "own_prepared_order", "multiple_cards": prepared.size() >= 2}


func _prepared_icon_kind(skill_id: String) -> String:
	return TechniqueIcons.kind_for_skill(skill_id)


func _draw_prepared_card_stack() -> void:
	var stack := prepared_card_stack_facts()
	if not bool(stack.get("visible", false)):
		return
	var cards: Array = stack["cards"]
	var scale_factor := float(stack["scale"])
	for index: int in range(cards.size() - 1, -1, -1):
		var card: Dictionary = cards[index]
		var rect: Rect2 = card["rect"]
		var current := bool(card["current"])
		draw_rect(rect.grow(scale_factor), Color("#101814"))
		draw_rect(rect, Color("#c2b080") if current else Color("#746f54"))
		draw_rect(rect.grow(-scale_factor), Color("#2b332a") if current else Color("#20271f"))
		var texture: Texture2D = _orthogonal_textures.get(String(card["icon"]), null)
		if texture != null:
			draw_texture_rect(texture, Rect2(rect.position + Vector2(2, 2) * scale_factor,
				Vector2(14, 14) * scale_factor), false, Color.WHITE if current else Color("#aba890"))
		else:
			draw_line(rect.position + Vector2(5, 13) * scale_factor,
				rect.position + Vector2(13, 5) * scale_factor, Color("#d4c394"), scale_factor * 2)
		if current:
			draw_string(ROOM_FONT, rect.position + Vector2(6, 20) * scale_factor,
				"X" if _roles_controller_hints else "L", HORIZONTAL_ALIGNMENT_LEFT,
				-1, int(8 * scale_factor), Color("#e9d89e"))


func _draw_room_actor(actor: Dictionary) -> void:
	var before := _room_phase_labels.size()
	super._draw_room_actor(actor)
	if not orthogonal_projection or String(actor.get("unit_id", "")) != "player" \
			or _room_phase_labels.size() <= before or not bool(prepared_card_stack_facts().get("visible", false)):
		return
	var marker: Dictionary = _room_phase_labels.back()
	var rect: Rect2 = marker["rect"]
	var foot := _actor_foot(actor)
	var scale_factor := maxf(0.5, size.x / 640.0)
	rect.position = foot + Vector2(22 * scale_factor, -_room_character_size().y - 17 * scale_factor)
	marker["rect"] = rect
	_room_phase_labels[_room_phase_labels.size() - 1] = marker


func _draw_threat_cells() -> void:
	if not _commit_display_enabled():
		super._draw_threat_cells()
		return
	# Grounded melee stays under actors; the new thin ray is drawn once above
	# scene art so its wall/body cap is not buried under a wall sprite.
	for actor: Dictionary in actor_facts:
		if String(actor.get("action_shape", "")) == "line_projectile":
			continue
		var color := Color("#e58a6a") if String(actor.get("side", "")) == "enemy" else Color("#e7cf8a")
		for cell: Vector2i in roles_melee_threat_cells(String(actor.get("unit_id", ""))):
			var polygon := _diamond(_room_center(Vector2(cell)), 2.0)
			draw_colored_polygon(polygon, Color(color, 0.14))
			_outline(polygon, Color(color, 0.8), 1.3)


func midpoint_actor_marker(actor_id: String) -> Dictionary:
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if not _commit_display_enabled() or actor.is_empty() \
			or String(actor.get("lightness_phase", "idle")) == "air" \
			or bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)):
		return {"visible": false, "reserved": false}
	var cell := [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))]
	if HeightGrid.occupant_at(traversal_state.get("occupancy", []), cell) != actor_id:
		return {"visible": false, "reserved": false}
	var to := [int(actor.get("move_to_x", -1)), int(actor.get("move_to_y", -1))]
	var reserved := bool(actor.get("is_moving", false)) and not bool(actor.get("move_committed", false)) \
		and HeightGrid.reservation_at(traversal_state.get("move_reservations", []), to) == actor_id
	return {"visible": true, "current_cell": cell,
		"current_point": _room_center(Vector2(cell[0], cell[1])),
		"sprite_point": _midpoint_sprite_point(actor), "reserved": reserved,
		"reserved_cell": to if reserved else [],
		"reserved_point": _room_center(Vector2(to[0], to[1])) if reserved else Vector2.ZERO,
		"committed": bool(actor.get("is_moving", false)) and bool(actor.get("move_committed", false))}


func _midpoint_sprite_point(actor: Dictionary) -> Vector2:
	var cell := Vector2(int(actor.get("cell_x", 0)), int(actor.get("cell_y", 0)))
	if not bool(actor.get("is_moving", false)):
		# Interrupted steps converge to their committed cell without an old tween.
		return _room_center(cell)
	var start := int(actor.get("move_start_tick", 0))
	var finish := int(actor.get("move_finish_tick", start))
	var tick := int(traversal_state.get("spatial_tick", 0))
	var progress := clampf(float(tick - start) / maxi(1, finish - start), 0.0, 1.0)
	var from := _room_center(Vector2(int(actor.get("move_from_x", 0)), int(actor.get("move_from_y", 0))))
	var to := _room_center(Vector2(int(actor.get("move_to_x", 0)), int(actor.get("move_to_y", 0))))
	return from.lerp(to, progress)


func _actor_foot(actor: Dictionary) -> Vector2:
	var canonical: Dictionary = traversal_state.get("actors", {}).get(String(actor.get("unit_id", "")), {})
	if _commit_display_enabled() and not canonical.is_empty() and String(canonical.get("lightness_phase", "idle")) == "idle":
		return _midpoint_sprite_point(canonical)
	return super._actor_foot(actor)


func _draw_walk_cue() -> void:
	if not _commit_display_enabled():
		super._draw_walk_cue()
		return
	# Keep the inherited lightness arc/shadow, while suppressing its ordinary
	# prospective target outline. Hollow green means an actual walk reservation.
	var prior_context := walk_context
	walk_context = {}
	super._draw_walk_cue()
	walk_context = prior_context
	var display_scale := maxf(0.6, float(_room_geometry()["half_width"]) / 23.0)
	for id_value: Variant in traversal_state.get("actors", {}).keys():
		var actor_id := String(id_value)
		var marker := midpoint_actor_marker(actor_id)
		if not bool(marker["visible"]) or not bool(marker["reserved"]):
			continue
		var color := Color("#b4d6bd") if actor_id == "player" else Color("#b7c1b2")
		var point: Vector2 = marker["reserved_point"]
		var diamond := _diamond(point, 4.0 * display_scale)
		_outline(diamond, Color("#13201c"), 3.8 * display_scale)
		_outline(diamond, color, 1.5 * display_scale)
		var source: Vector2 = marker["current_point"]
		var direction := (point - source).normalized()
		draw_line(source + direction * 7 * display_scale, point - direction * 7 * display_scale,
			Color(color, 0.65), 1.0 * display_scale, true)


func _draw_room_actor_ground_mark(actor: Dictionary, foot: Vector2, width: float) -> void:
	if not _commit_display_enabled():
		super._draw_room_actor_ground_mark(actor, foot, width)
		return
	var display_scale := maxf(0.6, width / 23.0)
	# Soft shadow follows the interpolated body, never a false occupied-cell outline.
	draw_set_transform(foot, 0.0, Vector2(1.0, 0.42))
	draw_circle(Vector2.ZERO, 5.5 * display_scale, Color("#0d151475"))
	draw_set_transform(Vector2.ZERO)
	var actor_id := String(actor.get("unit_id", ""))
	var marker := midpoint_actor_marker(actor_id)
	if not bool(marker["visible"]):
		return
	var center: Vector2 = marker["current_point"]
	var color := Color("#c5e0c6") if actor_id == "player" else Color("#c4b5a0")
	var shape := _diamond(center, width * 0.54)
	draw_colored_polygon(shape, Color("#101b17e0"))
	var solid := _diamond(center, width * 0.67)
	draw_colored_polygon(solid, color)
	if orthogonal_projection and actor_id == "player":
		var heading := board_direction_screen(Vector2(float(actor.get("facing_x", 0)), float(actor.get("facing_y", 0))))
		if not heading.is_zero_approx():
			var tip := center + heading * width * 0.80
			var side := heading.orthogonal() * width * 0.18
			draw_colored_polygon(PackedVector2Array([tip, tip - heading * width * 0.28 + side,
				tip - heading * width * 0.28 - side]), Color("#f0df9b"))
	if actor_id == selected_target_id:
		# Two short selection brackets live on the real cell, not the moving sprite.
		var outline := _diamond(center, width * 0.18)
		for index: int in [0, 2]:
			draw_line(outline[index].lerp(outline[(index + 3) % 4], 0.25), outline[index],
				Color("#e2b96a"), 1.8 * display_scale)
			draw_line(outline[index], outline[index].lerp(outline[(index + 1) % 4], 0.25),
				Color("#e2b96a"), 1.8 * display_scale)


func midpoint_windup_segments(actor_id: String) -> Array[Dictionary]:
	# The shared query pins action facing/height and stops at a current wall/body.
	# These are committed windup projections, not predictions of future target input.
	return roles_windup_segments(actor_id)


func _draw_height_windup_ray(actor: Dictionary) -> void:
	if not _commit_display_enabled():
		super._draw_height_windup_ray(actor)
		return
	var segments := midpoint_windup_segments(String(actor.get("unit_id", "")))
	var display_scale := maxf(0.6, float(_room_geometry()["half_width"]) / 23.0)
	var enemy := String(actor.get("side", "")) == "enemy"
	var color := Color("#ef816d") if enemy else Color("#b4d6bd")
	for index: int in range(segments.size()):
		var segment: Dictionary = segments[index]
		var start := _traversal_ray_point(segment["from_fp"])
		var end := _traversal_ray_point(segment["to_fp"])
		draw_line(start, end, Color("#101814"), 4.5 * display_scale, true)
		draw_line(start, end, color, 2.1 * display_scale, true)
		var distance := start.distance_to(end)
		var direction := (end - start).normalized()
		var offset := 0.0
		while offset < distance:
			draw_line(start + direction * offset,
				start + direction * minf(distance, offset + 5.0 * display_scale),
				Color("#fff0d3"), 0.9 * display_scale, true)
			offset += 9.0 * display_scale
		if index == 0:
			draw_circle(start, 3.2 * display_scale, Color("#101814"))
			draw_circle(start, 1.7 * display_scale, color)
		if bool(segment["blocked"]):
			for diagonal: Vector2 in [Vector2(1, 1), Vector2(-1, 1)]:
				draw_line(end - diagonal * 3.3 * display_scale, end + diagonal * 3.3 * display_scale,
					Color("#101814"), 4.1 * display_scale, true)
				draw_line(end - diagonal * 3.3 * display_scale, end + diagonal * 3.3 * display_scale,
					color, 1.7 * display_scale, true)
		elif not String(segment["target_id"]).is_empty():
			draw_arc(end, 4.3 * display_scale, 0, TAU, 16, Color("#101814"), 3.8 * display_scale, true)
			draw_arc(end, 4.3 * display_scale, 0, TAU, 16, Color("#fff0d3"), 1.4 * display_scale, true)


func _draw_projectiles() -> void:
	if not _commit_display_enabled():
		super._draw_projectiles()
		return
	var display_scale := maxf(0.6, float(_room_geometry()["half_width"]) / 23.0)
	for projectile: Dictionary in projectile_facts:
		if not projectile.has("z0"):
			continue
		var motion := height_projectile_motion(projectile)
		var point: Vector2 = motion["point"]
		var direction: Vector2 = motion["direction"]
		var tail := point - direction * 15.0 * display_scale
		draw_line(tail, point, Color("#101814"), 4.8 * display_scale, true)
		draw_line(tail, point, Color("#fff0d3"), 2.2 * display_scale, true)
		draw_line(point - direction * 22.0 * display_scale, tail,
			Color("#ef816d") if String(projectile.get("side", "")) == "enemy" else Color("#b4d6bd"),
			1.2 * display_scale, true)
