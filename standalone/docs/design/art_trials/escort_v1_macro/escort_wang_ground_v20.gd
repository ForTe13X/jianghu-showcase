@tool
extends "res://docs/design/art_trials/escort_v1_macro/escort_wang_ground_v19.gd"
## Candidate yard contact: grass continues under the backdrop's feathered margins.


func _is_grass(point: Vector2, south: Curve2D, west: Curve2D, east: Curve2D) -> bool:
	# Wang transitions sample only 32 px grid corners. Keeping the first row of
	# corners within the painting grassy prevents a brown strip from showing
	# through the image's top alpha feather.
	if point.x >= 648.0 and point.x <= 1400.0:
		if point.y >= 352.0 and point.y <= 420.0:
			return true
	if point.y >= 384.0 and point.y <= 768.0:
		if point.x >= 648.0 and point.x <= 712.0:
			return true
		if point.x >= 1336.0 and point.x <= 1400.0:
			return true
	return super._is_grass(point, south, west, east)
