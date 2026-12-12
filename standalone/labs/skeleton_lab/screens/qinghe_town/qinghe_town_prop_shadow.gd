extends Node2D
## Authored contact shadow for a Town scenery component.

var _descriptor: Dictionary = {}

func configure(descriptor: Dictionary, sort_y: float) -> void:
	_descriptor = descriptor.duplicate(true)
	position = Vector2(0.0, -sort_y)
	queue_redraw()


func _draw() -> void:
	if _descriptor.is_empty():
		return
	match String(_descriptor["kind"]):
		"footprint":
			QingheTownArt.draw_footprint_shadow(self, _descriptor["rect"] as Rect2)
		"actor":
			QingheTownArt.draw_actor_shadow(self, Vector2(_descriptor["feet"]),
				float(_descriptor["width"]))

