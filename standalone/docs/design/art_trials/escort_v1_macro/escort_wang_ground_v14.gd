@tool
extends "res://docs/design/art_trials/escort_v1_macro/escort_wang_ground_v8.gd"
## The soft perimeter mesh owns soil immediately around the yard; keep grass below it.


func _is_grass(point: Vector2, south: Curve2D, west: Curve2D, east: Curve2D) -> bool:
	if point.x >= 608.0 and point.x <= 1440.0 and point.y >= 304.0 and point.y <= 824.0:
		var distance := minf(point.distance_to(south.get_closest_point(point)),
			minf(point.distance_to(west.get_closest_point(point)),
				point.distance_to(east.get_closest_point(point))))
		if distance < 48.0:
			return false
		return true
	return super._is_grass(point, south, west, east)
