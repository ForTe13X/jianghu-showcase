class_name SkeletonEncounterTrailMap
extends Control
## Presentation-only route overview for authored encounter regions.

const MAP_RECT := Rect2(13, 2, 56, 32)
const REGION := Vector2(2048, 1152)
const ROAD := Color("b89a65")
const PLAYER := Color("f5e4bb")

@export var show_player := true
@export var route_profile := "bamboo_pass"
@export var spine_column := 16
var _player_position := Vector2(1024, 576)


func set_player_position(position: Vector2) -> void:
	_player_position = position.clamp(Vector2.ZERO, REGION)
	queue_redraw()


func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.025, 0.027, 0.022, 0.9))
	draw_rect(Rect2(Vector2.ZERO, size).grow(-0.5), Color("947346"), false, 1.0)
	var district := Rect2(_point(Vector2(680, 384)),
		Vector2(688.0 / REGION.x * MAP_RECT.size.x, 384.0 / REGION.y * MAP_RECT.size.y))
	draw_rect(district, Color("5d513c"))
	var spine_x := (float(spine_column) + 0.5) * 64.0
	if route_profile == "temple_wood":
		draw_line(_point(Vector2(spine_x, 0)), _point(Vector2(spine_x, 384)), ROAD, 1.5)
		draw_line(_point(Vector2(spine_x, 768)), _point(Vector2(spine_x, 1152)), ROAD, 1.5)
	else:
		draw_line(_point(Vector2(spine_x, 0)), _point(Vector2(spine_x, 1152)), ROAD, 1.5)
	var branches := SkeletonEncounterTileCatalog.TEMPLE_BRANCHES if route_profile == "temple_wood" \
		else SkeletonEncounterTileCatalog.BAMBOO_BRANCHES
	for branch_v in branches:
		var points := PackedVector2Array()
		for cell_v in branch_v as Array:
			var cell := cell_v as Array
			points.append(_point(Vector2((int(cell[0]) + 0.5) * 64,
				(int(cell[1]) + 0.5) * 64)))
		draw_polyline(points, ROAD, 1.5, false)
	if route_profile == "temple_wood":
		draw_circle(_point(Vector2(370, 250)), 1.5, Color("79a18f"))
		draw_circle(_point(Vector2(770, 910)), 1.5, Color("b36a56"))
		draw_circle(_point(Vector2(1722, 978)), 1.5, Color("c7a56c"))
	else:
		draw_circle(_point(Vector2(350, 910)), 1.5, Color("79a18f"))
		draw_circle(_point(Vector2(1774, 518)), 1.5, Color("c7a56c"))
		draw_circle(_point(Vector2(1790, 950)), 1.5, Color("b36a56"))
	for y in [0.0, REGION.y]:
		draw_circle(_point(Vector2(spine_x, y)), 1.5, Color("e5c682"))
	if show_player:
		var marker := _point(_player_position)
		draw_circle(marker, 2.7, Color("1a241e"))
		draw_circle(marker, 1.6, PLAYER)


func _point(world: Vector2) -> Vector2:
	return MAP_RECT.position + world / REGION * MAP_RECT.size
