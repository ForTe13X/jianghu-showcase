@tool
extends "res://docs/design/art_trials/escort_v1_macro/escort_wang_ground_v5.gd"
## Candidate-only tighter, irregular material ownership around the approved yard.


func _is_grass(point: Vector2, south: Curve2D, west: Curve2D, east: Curve2D) -> bool:
	var ripple := 6.0 * sin(point.x * 0.041 + point.y * 0.013)
	var road_distance := minf(point.distance_to(south.get_closest_point(point)),
		minf(point.distance_to(west.get_closest_point(point)), point.distance_to(east.get_closest_point(point))))
	if road_distance < 48.0 + ripple:
		return false
	var nearest := Vector2(clampf(point.x, 680.0, 1368.0), clampf(point.y, 384.0, 768.0))
	var outer_distance := point.distance_to(nearest)
	if point.x >= 680.0 and point.x <= 1368.0 and point.y >= 384.0 and point.y <= 768.0:
		return false
	var edge_variation := 19.0 + 9.0 * sin(point.x * 0.024 + point.y * 0.013) \
		+ 5.0 * sin(point.y * 0.041 - point.x * 0.008)
	if outer_distance < edge_variation:
		return false
	# Let the yard's immediate surroundings remain grass; the distant field bands
	# still use the V5 deterministic fallow pattern.
	if outer_distance < 145.0:
		return true
	var fallow := sin(point.x * 0.009 + sin(point.y * 0.006) * 1.2) \
		+ cos(point.y * 0.011 - point.x * 0.003)
	return fallow < 1.12
