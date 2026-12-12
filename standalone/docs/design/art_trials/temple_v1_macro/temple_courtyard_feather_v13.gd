@tool
extends "res://docs/design/art_trials/temple_v1_macro/temple_district_piece_v5.gd"
## Fade the painted courtyard into woodland at the two architecture joins.

const SIDE_FEATHER := 36.0


func _opacity(point: Vector2) -> float:
	var source_alpha := super._opacity(point)
	if source_alpha <= 0.0:
		return 0.0
	var west_boundary := 170.0 + 0.12 * (point.y - 100.0)
	var east_boundary := 518.0 - 0.10 * (point.y - 100.0)
	var side_distance := minf(point.x - west_boundary, east_boundary - point.x)
	return source_alpha * smoothstep(0.0, SIDE_FEATHER, side_distance)
