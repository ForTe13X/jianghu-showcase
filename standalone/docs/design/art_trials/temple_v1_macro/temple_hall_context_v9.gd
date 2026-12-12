@tool
extends "res://docs/design/art_trials/temple_v1_macro/temple_district_piece_v5.gd"
## Show original connector context only outside the new hall's row silhouette.

const NEW_HALL := preload("res://docs/design/art_trials/temple_v1_macro/temple_main_hall_pro_v6_340x192.png")
const HALL_START_X := 174.0
const HALL_WIDTH := 340
const HALL_HEIGHT := 192

var _left_edge := PackedInt32Array()
var _right_edge := PackedInt32Array()


func _ready() -> void:
	var hall_image := NEW_HALL.get_image()
	_left_edge.resize(HALL_HEIGHT)
	_right_edge.resize(HALL_HEIGHT)
	for y in HALL_HEIGHT:
		_left_edge[y] = HALL_WIDTH
		_right_edge[y] = -1
		for x in HALL_WIDTH:
			if hall_image.get_pixel(x, y).a < 0.5:
				continue
			_left_edge[y] = mini(_left_edge[y], x)
			_right_edge[y] = maxi(_right_edge[y], x)
	super._ready()


func _include_cell(center: Vector2) -> bool:
	if _piece_for(center) != 0:
		return false
	if _left_edge.is_empty() or center.y < 0.0 or center.y >= HALL_HEIGHT:
		return true
	var row := clampi(int(center.y), 0, HALL_HEIGHT - 1)
	var x_in_hall := center.x - HALL_START_X
	return x_in_hall < _left_edge[row] or x_in_hall > _right_edge[row]
