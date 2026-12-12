extends Node2D
## Draws the same footprint polygon used by the Town art painter. The local
## offset cancels the parent facade's Y-sort origin without changing pixels.

var _points := PackedVector2Array()

func configure(rect: Rect2, sort_y: float) -> void:
	position = Vector2(0.0, -sort_y)
	_points = QingheTownArt.building_shadow_points(rect)
	queue_redraw()


func _draw() -> void:
	if not _points.is_empty():
		draw_colored_polygon(_points, QingheTownArt.building_shadow_color())

