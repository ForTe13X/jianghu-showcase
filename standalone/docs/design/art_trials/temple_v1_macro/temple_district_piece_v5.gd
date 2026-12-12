@tool
extends "res://docs/design/art_trials/temple_v1_macro/temple_district_silhouette_v3.gd"
## Cell-exact partition of the V4 silhouette; each piece can be replaced alone.

@export_enum("MainHall", "WestWing", "EastWing", "Courtyard") var piece := 0


func _include_cell(center: Vector2) -> bool:
	return _piece_for(center) == piece


func _piece_for(center: Vector2) -> int:
	var west_boundary := 170.0 + 0.12 * (center.y - 100.0)
	var east_boundary := 518.0 - 0.10 * (center.y - 100.0)
	if center.x < west_boundary:
		return 1
	if center.x >= east_boundary:
		return 2
	if center.y < 184.0:
		return 0
	return 3
