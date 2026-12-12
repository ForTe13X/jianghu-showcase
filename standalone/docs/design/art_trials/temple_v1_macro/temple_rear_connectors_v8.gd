@tool
extends "res://docs/design/art_trials/temple_v1_macro/temple_district_piece_v5.gd"
## Retain only wall/foliage contacts beyond the new hall's opaque x bounds.


func _include_cell(center: Vector2) -> bool:
	return _piece_for(center) == 0 and (center.x < 190.0 or center.x >= 496.0)
