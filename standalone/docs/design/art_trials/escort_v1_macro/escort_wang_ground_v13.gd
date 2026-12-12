@tool
extends "res://docs/design/art_trials/escort_v1_macro/escort_wang_ground_v8.gd"
## Trial grass ownership at the north and side painting joins.


func _is_grass(point: Vector2, south: Curve2D, west: Curve2D, east: Curve2D) -> bool:
	if point.y < 384.0 and point.y > 300.0 and point.x > 664.0 and point.x < 1384.0:
		return true
	if point.y >= 384.0 and point.y < 710.0:
		if point.x >= 628.0 and point.x < 680.0:
			return true
		if point.x > 1368.0 and point.x <= 1420.0:
			return true
	return super._is_grass(point, south, west, east)
