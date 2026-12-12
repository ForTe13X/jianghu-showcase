extends "res://labs/combat_rt_lab/presentation/escort_traversal_board.gd"
## M4 current commitments: grounded melee footprint and pinned height-aware shot ray.

var _roles_controller_hints := true


func present_roles_context(controller_hints: bool) -> void:
	_roles_controller_hints = controller_hints
	queue_redraw()


func roles_melee_threat_cells(actor_id: String) -> Array[Vector2i]:
	var result: Array[Vector2i] = []
	if not String(traversal_state.get("terminal_result", "")).is_empty():
		return result
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if String(actor.get("action_phase", "")) != "windup" \
			or String(actor.get("action_shape", "")) == "line_projectile":
		return result
	var pose := traversal_actor_pose(actor_id)
	if not bool(pose.get("ok", false)) or bool(pose.get("airborne", false)):
		return result
	var source: Array = [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))]
	var directions: Array[Vector2i] = []
	if String(actor.get("action_shape", "")) == "adjacent_all":
		for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
			directions.append(direction)
	else:
		directions.append(Vector2i(int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0))))
	for direction: Vector2i in directions:
		for distance: int in range(1, int(actor.get("action_range", 0)) + 1):
			var cell := [int(source[0]) + direction.x * distance, int(source[1]) + direction.y * distance]
			if SpatialHit.melee_contact(walk_board, source, cell, int(actor.get("action_range", 0)),
					bool(actor.get("action_step_contact", false))):
				result.append(Vector2i(int(cell[0]), int(cell[1])))
	return result


func roles_windup_segments(actor_id: String) -> Array[Dictionary]:
	var segments: Array[Dictionary] = []
	if not String(traversal_state.get("terminal_result", "")).is_empty():
		return segments
	var actor: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	if String(actor.get("action_phase", "")) != "windup" \
			or String(actor.get("action_shape", "")) != "line_projectile":
		return segments
	var distance := int(actor.get("action_aim_distance_fp", 0))
	var pose := traversal_actor_pose(actor_id)
	if distance < 128 or not bool(pose.get("ok", false)) or bool(pose.get("airborne", false)):
		return segments
	var tick := int(traversal_state.get("spatial_tick", 0))
	var z0 := int(pose["z"]) + SpatialHit.MUZZLE_Z
	var shot := {"x": int(actor["cell_x"]), "y": int(actor["cell_y"]),
		"dx": int(actor.get("action_facing_x", 0)), "dy": int(actor.get("action_facing_y", 0)),
		"owner_id": actor_id, "z0": z0, "dz": int(actor.get("action_aim_z", z0)) - z0,
		"aim_distance_fp": distance, "travelled": 0, "ticks_per_cell": 1, "next_tick": tick}
	for _step: int in range(int(actor.get("action_range", 0))):
		var motion := SpatialHit.projectile_motion(shot, tick)
		var contact := SpatialHit.projectile_contact(traversal_state, shot, false)
		if not bool(motion.get("ok", false)) or not bool(contact.get("ok", false)):
			break
		segments.append({"from_fp": motion["from_fp"].duplicate(), "to_fp": contact["point_fp"].duplicate(),
			"blocked": bool(contact.get("blocked", false)), "target_id": String(contact.get("target_id", ""))})
		if bool(contact.get("blocked", false)) or not String(contact.get("target_id", "")).is_empty():
			break
		shot["x"] = int(shot["x"]) + int(shot["dx"])
		shot["y"] = int(shot["y"]) + int(shot["dy"])
		shot["travelled"] = int(shot["travelled"]) + 1
	return segments


func _draw_threat_cells() -> void:
	for actor: Dictionary in actor_facts:
		var actor_id := String(actor.get("unit_id", ""))
		var color := Color("#e58a6a") if String(actor.get("side", "")) == "enemy" else Color("#e7cf8a")
		if String(actor.get("action_shape", "")) == "line_projectile":
			_draw_height_windup_ray(actor)
			continue
		for cell: Vector2i in roles_melee_threat_cells(actor_id):
			var polygon := _diamond(_room_center(Vector2(cell)), 2.0)
			draw_colored_polygon(polygon, Color(color, 0.14))
			_outline(polygon, Color(color, 0.8), 1.3)


func _draw_height_windup_ray(actor: Dictionary) -> void:
	var segments := roles_windup_segments(String(actor.get("unit_id", "")))
	var color := Color("#dfa264") if String(actor.get("side", "")) == "enemy" else Color("#e7cf8a")
	for index: int in range(segments.size()):
		var segment: Dictionary = segments[index]
		var start := _traversal_ray_point(segment["from_fp"])
		var end := _traversal_ray_point(segment["to_fp"])
		draw_line(start, end, Color(color, 0.82), 1.7, true)
		if index == 0:
			draw_circle(start, 1.7, color)
		if bool(segment["blocked"]):
			draw_line(end - Vector2(3, 3), end + Vector2(3, 3), color, 1.4)
			draw_line(end + Vector2(-3, 3), end + Vector2(3, -3), color, 1.4)
		elif not String(segment["target_id"]).is_empty():
			draw_arc(end, 3, 0, TAU, 12, color, 1.0, true)


func _draw_room_actor(actor: Dictionary) -> void:
	var before := _room_phase_labels.size()
	super._draw_room_actor(actor)
	if _room_phase_labels.size() <= before:
		return
	var actor_id := String(actor.get("unit_id", ""))
	var canonical: Dictionary = traversal_state.get("actors", {}).get(actor_id, {})
	var phase := String(canonical.get("action_phase", ""))
	# Keep the actual M3 traversal pose/phase copy; only ordinary action labels change.
	if String(canonical.get("lightness_phase", "idle")) != "idle":
		return
	var marker: Dictionary = _room_phase_labels.back()
	if phase == "windup":
		marker["text"] = "蓄弩" if String(canonical.get("action_shape", "")) == "line_projectile" else "起手"
		var elapsed := int(traversal_state.get("spatial_tick", 0)) - int(canonical.get("action_start_tick", -1))
		if bool(canonical.get("action_can_counter", false)) \
				and elapsed >= int(canonical.get("action_counter_window_start", -1)) \
				and elapsed < int(canonical.get("action_counter_window_end", -1)):
			# A committed timing cue, never a promise that control will be admitted.
			marker["text"] = "窗口"
			marker["color"] = Color("#f4d08c")
	_room_phase_labels[_room_phase_labels.size() - 1] = marker


func _draw_traversal_label(center: Vector2, copy: String) -> void:
	if copy == "落地收势":
		return
	super._draw_traversal_label(center, "落点" if copy in ["落点预留", "轻功落点"] else "起跳" if copy == "起跳格" else copy)


func _draw_height_badges() -> void:
	# The authored platform fascia and steps convey height; H0/H1 are debug notation.
	pass


func _draw_orientation() -> void:
	if orthogonal_projection:
		_draw_orthogonal_orientation(_roles_controller_hints)
		return
	var origin := Vector2(size.x - 66, size.y - 68)
	for direction: Vector2 in [Vector2(22, 11), Vector2(-22, 11), Vector2(22, -11), Vector2(-22, -11)]:
		var tip := origin + direction
		var unit := direction.normalized()
		draw_line(origin + unit * 8, tip, Color("#ad98616e"), 1.0, true)
		draw_line(tip, tip - unit * 4 + unit.orthogonal() * 2, Color("#c9ba94"), 1.0, true)
		draw_line(tip, tip - unit * 4 - unit.orthogonal() * 2, Color("#c9ba94"), 1.0, true)
	draw_string(ROOM_FONT, origin + Vector2(-6, 3), "LS" if _roles_controller_hints else "WASD",
		HORIZONTAL_ALIGNMENT_LEFT, -1, 10, Color("#c9ba94"))
