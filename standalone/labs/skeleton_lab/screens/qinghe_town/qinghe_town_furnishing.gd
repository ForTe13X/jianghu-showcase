class_name SkeletonQingheTownFurnishing
extends Node2D
## Reusable furnishing scene: authored layout record drives sprite, shadow and feet sort.

@onready var _sprite := $Sprite as Sprite2D

var _record: Dictionary = {}
var _sort_y := 0.0

func configure(_town: Node, record: Dictionary) -> void:
	_record = (record["data"] as Dictionary).duplicate(true)
	_sort_y = float(record["sort_y"])
	position = Vector2(0.0, _sort_y)
	var art := QingheTownArt.furnishing_sprite_data(_record)
	_sprite.texture = art["texture"] as Texture2D
	_sprite.region_enabled = bool(art["region"])
	if _sprite.region_enabled:
		_sprite.region_rect = art["source"] as Rect2
	var source_size := Vector2((art["source"] as Rect2).size)
	_sprite.scale = Vector2(art["size"]) / source_size
	_sprite.position = Vector2(art["offset"]) - Vector2(0.0, _sort_y)
	queue_redraw()


func _draw() -> void:
	if _record.is_empty():
		return
	var cell := _record["cell"] as Vector2i
	var size := Vector2i(_record.get("size", Vector2i.ONE))
	var foot_x := (cell.x + size.x * 0.5) * QingheTownLayout.CELL_SIZE
	var foot_y := (cell.y + size.y) * QingheTownLayout.CELL_SIZE
	QingheTownArt.draw_actor_shadow(self, Vector2(foot_x, foot_y - 2.0 - _sort_y),
		6.0 + 8.0 * (size.x - 1))
