extends Control
## Quiet scene-only framing for the extra height around the 640x360 causeway.
## The center stage is left untouched; this draws no combat information.

const STAGE_HEIGHT := 360.0
const FOUR_THIRDS := 4.0 / 3.0
const STONE := Color("#796d5840")
const STONE_FAINT := Color("#796d5826")
const WATER := Color("#4d827b3d")
const WATER_FAINT := Color("#4d827b24")
const EDGE := Color("#987c4b38")


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	focus_mode = Control.FOCUS_NONE
	# An inherited scene is still assembling siblings during child _ready().
	call_deferred("_place_behind_stage")
	resized.connect(queue_redraw)


func _place_behind_stage() -> void:
	var parent := get_parent()
	if parent == null:
		return
	var backdrop := parent.get_node_or_null("Backdrop")
	if backdrop != null:
		# Keep Help and the entire battle stage above this decorative layer.
		parent.move_child(self, backdrop.get_index() + 1)


func _draw() -> void:
	if size.y <= 0.0 or size.x <= 0.0:
		return
	var band_height := floorf((size.y - STAGE_HEIGHT) * 0.5)
	# Keep the presentation local to a genuine 4:3 stage surround.
	if band_height < 56.0 or absf(size.x / size.y - FOUR_THIRDS) > 0.025:
		return
	_draw_band(0.0, band_height, true)
	_draw_band(size.y - band_height, band_height, false)


func _draw_band(top: float, height: float, above_stage: bool) -> void:
	var inner_y := top + height - 2.0 if above_stage else top + 1.0
	var seam_y := inner_y - 15.0 if above_stage else inner_y + 15.0
	var inset := maxf(90.0, size.x * 0.15)
	var span := size.x - inset * 2.0

	# A faint bridge course repeats at both edges of the playable stage.
	draw_line(Vector2(0.0, inner_y), Vector2(size.x, inner_y), EDGE, 1.0)
	draw_line(Vector2(inset, seam_y), Vector2(size.x - inset, seam_y), STONE, 1.0)
	draw_line(Vector2(inset + 18.0, seam_y + (3.0 if above_stage else -3.0)),
		Vector2(size.x - inset - 18.0, seam_y + (3.0 if above_stage else -3.0)),
		STONE_FAINT, 1.0)
	for i in range(1, 6):
		var x := floorf(inset + span * float(i) / 6.0)
		draw_line(Vector2(x, seam_y - 5.0), Vector2(x, seam_y + 5.0), STONE, 1.0)

	# Short water traces echo the two existing river gutters without entering
	# the board, labels, command row, or result card.
	var wave_base := inner_y - 28.0 if above_stage else inner_y + 28.0
	for i in range(3):
		var y := wave_base + float(i) * (6.0 if above_stage else -6.0)
		var length := 21.0 + float(i % 2) * 12.0
		draw_line(Vector2(20.0 + float(i) * 8.0, y),
			Vector2(20.0 + float(i) * 8.0 + length, y), WATER, 1.0)
		draw_line(Vector2(size.x - 20.0 - float(i) * 8.0 - length, y),
			Vector2(size.x - 20.0 - float(i) * 8.0, y), WATER, 1.0)
		draw_line(Vector2(32.0 + float(i) * 6.0, y + 2.0),
			Vector2(44.0 + float(i) * 6.0, y + 2.0), WATER_FAINT, 1.0)
		draw_line(Vector2(size.x - 44.0 - float(i) * 6.0, y + 2.0),
			Vector2(size.x - 32.0 - float(i) * 6.0, y + 2.0), WATER_FAINT, 1.0)
