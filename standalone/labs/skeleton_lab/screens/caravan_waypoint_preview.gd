extends Control
## Transient route artwork. Its caller supplies only projected colors and an anchor.

var _source_tint := Color.WHITE
var _target_tint := Color.WHITE


func present(anchor: Vector2, source_tint: Color, target_tint: Color) -> void:
	position = (anchor - Vector2(15.0, 10.0)).round()
	_source_tint = source_tint
	_target_tint = target_tint
	visible = true
	queue_redraw()


func clear() -> void:
	visible = false


func _draw() -> void:
	var frame := Rect2(Vector2(-2.0, -2.0), Vector2(30.0, 20.0))
	draw_rect(frame, Color(0.12, 0.09, 0.06, 0.88))
	draw_rect(frame.grow(-1.0), Color(0.76, 0.62, 0.34, 0.92), false, 1.0)
	for y in 3:
		for x in 5:
			var tint := _source_tint.lerp(_target_tint, float(x) / 4.0)
			var cell := Rect2(Vector2(float(x * 5), float(y * 5)), Vector2(5.0, 5.0))
			draw_rect(cell, Color(tint.r, tint.g, tint.b, 0.96))
			if (x + y * 3) % 3 == 0:
				draw_rect(Rect2(cell.position + Vector2(1.0, 1.0), Vector2(1.0, 1.0)),
					Color(0.18, 0.14, 0.09, 0.34))
	var trail := Rect2(Vector2(0.0, 7.0), Vector2(25.0, 2.0))
	draw_rect(trail, Color(0.84, 0.69, 0.39, 0.90))
	draw_line(trail.position + Vector2(0.0, 1.0), trail.end - Vector2(0.0, 1.0),
		Color(0.24, 0.16, 0.09, 0.80), 1.0)
