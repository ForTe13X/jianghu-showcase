extends Node2D
## Draws interaction affordances and interior cutaway dimming after sorted objects.

func _draw() -> void:
	var world := get_parent()
	var town := world.get_parent() if world != null else null
	if town != null:
		town.call("draw_world_overlay", self)
