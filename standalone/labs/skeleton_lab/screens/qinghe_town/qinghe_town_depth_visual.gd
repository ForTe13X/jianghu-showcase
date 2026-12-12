extends Node2D
## Reusable per-object paint scene, sorted by its ground-contact Y position.

var _town: Node
var _record: Dictionary = {}

func configure(town: Node, record: Dictionary) -> void:
	if _town == town and _record == record:
		return
	_town = town
	_record = record.duplicate(true)
	position = Vector2(0.0, float(_record.get("sort_y", 0.0)))
	queue_redraw()


func _draw() -> void:
	if _town == null or not is_instance_valid(_town):
		return
	# YSort uses this node's world-space foot Y. Cancel that node translation for
	# the existing painter's authored world-space coordinates.
	draw_set_transform(Vector2(0.0, -float(_record.get("sort_y", 0.0))))
	_town.call("draw_depth_visual", self, _record)
