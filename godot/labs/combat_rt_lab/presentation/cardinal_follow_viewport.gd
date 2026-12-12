extends RefCounted
## Pure, zero-yaw presentation. Coordinates and Z are accepted display facts;
## this helper never authorizes a cell, a movement or a hit.


static func frame(canvas_size: Vector2, clip_rect: Rect2, board_size: Vector2i,
		focus_cell: Vector2, focus_z_128: float, height_rows: Array = [],
		logical_cell_size: float = 44.0) -> Dictionary:
	if canvas_size.x <= 0.0 or canvas_size.y <= 0.0 or not clip_rect.has_area() \
			or board_size.x <= 0 or board_size.y <= 0 or logical_cell_size <= 0.0 \
			or not focus_cell.is_finite() or not is_finite(focus_z_128):
		return {}
	var display_scale := minf(canvas_size.x / 640.0, canvas_size.y / 360.0)
	var width := logical_cell_size * display_scale
	var depth := width * 0.75
	var rise := width * 0.5
	var min_y := 0.0
	var max_y := float(board_size.y) * depth
	for y: int in range(mini(board_size.y, height_rows.size())):
		var row: Variant = height_rows[y]
		if not row is Array:
			continue
		for x: int in range(mini(board_size.x, row.size())):
			var lift := float(row[x]) * rise
			min_y = minf(min_y, float(y) * depth - lift)
			max_y = maxf(max_y, float(y + 1) * depth - lift)
	var focus_offset := (focus_cell + Vector2.ONE * 0.5) * Vector2(width, depth) \
		- Vector2(0, focus_z_128 * rise / 128.0)
	# Leave room for existing sprite heads and the owner's small card stack at
	# source boundaries. In-flight focus is part of the visual bounds as well.
	min_y = minf(min_y, focus_offset.y)
	max_y = maxf(max_y, focus_offset.y)
	var world_bounds := Rect2(Vector2(-width * 0.5, min_y - width * 2.0),
		Vector2(float(board_size.x + 1) * width, max_y - min_y + width * 2.5))
	var anchor := clip_rect.position + clip_rect.size * Vector2(0.5, 0.62)
	var desired := anchor - focus_offset
	var origin := Vector2(_clamp_axis(desired.x, clip_rect.position.x, clip_rect.end.x,
		world_bounds.position.x, world_bounds.end.x),
		_clamp_axis(desired.y, clip_rect.position.y, clip_rect.end.y,
			world_bounds.position.y, world_bounds.end.y))
	return {"mode": "orthogonal_depth", "height_projection": "absolute_z",
		"camera_policy": "cardinal_follow_v1", "cell_size": width, "cell_depth": depth,
		"height_rise": rise, "half_width": width * 0.5, "half_height": depth * 0.5,
		"origin": origin, "board_rect": Rect2(origin, Vector2(board_size) * Vector2(width, depth)),
		"play_safe_rect": clip_rect, "clip_rect": clip_rect, "scale": display_scale,
		"world_bounds": world_bounds, "focus_cell": focus_cell, "focus_z": focus_z_128,
		"focus_point": origin + focus_offset, "desired_focus_point": anchor}


static func _clamp_axis(desired: float, clip_start: float, clip_end: float,
		world_start: float, world_end: float) -> float:
	if world_end - world_start <= clip_end - clip_start:
		return (clip_start + clip_end - world_start - world_end) * 0.5
	return clampf(desired, clip_end - world_end, clip_start - world_start)


static func project(geometry: Dictionary, cell: Vector2, z_128: float = 0.0) -> Vector2:
	return geometry["origin"] + (cell + Vector2.ONE * 0.5) \
		* Vector2(float(geometry["cell_size"]), float(geometry["cell_depth"])) \
		- Vector2(0, z_128 * float(geometry["height_rise"]) / 128.0)


static func unproject(geometry: Dictionary, point: Vector2, z_128: float = 0.0) -> Vector2:
	return (point - Vector2(geometry["origin"]) \
		+ Vector2(0, z_128 * float(geometry["height_rise"]) / 128.0)) \
		/ Vector2(float(geometry["cell_size"]), float(geometry["cell_depth"])) - Vector2.ONE * 0.5


static func accepts_point(geometry: Dictionary, point: Vector2) -> bool:
	return not geometry.is_empty() and point.is_finite() \
		and (geometry["clip_rect"] as Rect2).has_point(point)


static func cell_mark(geometry: Dictionary, cell: Vector2, z_128: float,
		fraction: float = 0.72) -> PackedVector2Array:
	var center := project(geometry, cell, z_128)
	var half := Vector2(float(geometry["cell_size"]), float(geometry["cell_depth"])) \
		* clampf(fraction, 0.0, 1.0) * 0.5
	return PackedVector2Array([center - half, center + Vector2(half.x, -half.y),
		center + half, center + Vector2(-half.x, half.y)])


static func bearing(geometry: Dictionary, target: Vector2, inset: float) -> Dictionary:
	var safe: Rect2 = geometry["clip_rect"]
	if safe.has_point(target):
		return {"visible": false}
	var inner := safe.grow(-maxf(0.0, inset))
	if not inner.has_area():
		return {"visible": false}
	var center := inner.get_center()
	var direction := target - center
	if direction.is_zero_approx():
		return {"visible": false}
	var distance := INF
	if not is_zero_approx(direction.x):
		distance = minf(distance, inner.size.x * 0.5 / absf(direction.x))
	if not is_zero_approx(direction.y):
		distance = minf(distance, inner.size.y * 0.5 / absf(direction.y))
	return {"visible": true, "point": center + direction * distance,
		"direction": direction.normalized(), "target_point": target}
