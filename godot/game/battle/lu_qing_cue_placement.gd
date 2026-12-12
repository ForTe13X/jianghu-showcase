extends RefCounted
## Board-local cue placement only; no actor, command or simulation authority.

static func place(preferred: Rect2, safe: Rect2, obstacles: Array[Rect2],
		scale_value: float, anchor: Vector2) -> Dictionary:
	var factor := maxf(0.01, scale_value)
	var best := preferred
	var best_overlap := INF
	var best_distance := INF
	# Local choices include vertical space; clamping never moves an actor.
	var offsets: Array[Vector2] = [Vector2.ZERO]
	for row: int in [0, -1, 1, -2, 2, -3]:
		for column: int in [-1, 1, -2, 2, 0]:
			offsets.append(Vector2(column * 32, row * 24) * factor)
	for offset: Vector2 in offsets:
		var rect := Rect2(preferred.position + offset, preferred.size)
		rect.position.x = clampf(rect.position.x, safe.position.x, maxf(safe.position.x, safe.end.x - rect.size.x))
		rect.position.y = clampf(rect.position.y, safe.position.y, maxf(safe.position.y, safe.end.y - rect.size.y))
		var overlap := 0.0
		for obstacle: Rect2 in obstacles:
			overlap += rect.grow(factor).intersection(obstacle).get_area()
		var distance := rect.get_center().distance_squared_to(anchor)
		if overlap < best_overlap - 0.01 or (is_equal_approx(overlap, best_overlap) and distance < best_distance):
			best = rect
			best_overlap = overlap
			best_distance = distance
	return {"rect": best, "overlap_area": best_overlap, "crowded": best_overlap > 0.01,
		"inside_safe_rect": safe.encloses(best)}

static func leader_start(rect: Rect2, anchor: Vector2) -> Vector2:
	return Vector2(clampf(anchor.x, rect.position.x, rect.end.x),
		clampf(anchor.y, rect.position.y, rect.end.y))
