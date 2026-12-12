extends Node2D
## One authored drawing layer inside the reusable Qinghe site PackedScene.

enum Layer { FLOOR, ARCHITECTURE }

@export var layer := Layer.FLOOR

var _entry: Dictionary = {}
var _floor_id := ""

func configure(entry: Dictionary, floor_id: String) -> void:
	_entry = entry.duplicate(true)
	_floor_id = floor_id
	queue_redraw()


func _draw() -> void:
	if _entry.is_empty():
		return
	if layer == Layer.FLOOR:
		QingheTownArt.draw_interior_floor(self, _entry, _floor_id)
	else:
		QingheTownArt.draw_interior_architecture(self, _entry, _floor_id)

