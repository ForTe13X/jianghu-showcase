extends Node2D
## Native-scale east-shed art comparison with the same camera for both maps.

@export var region: PackedScene


func _ready() -> void:
	var map := region.instantiate() as Node2D
	add_child(map)
	var camera := Camera2D.new()
	camera.position = Vector2(1700, 900)
	camera.zoom = Vector2.ONE
	add_child(camera)
	camera.make_current()
	for _frame in 8:
		await get_tree().process_frame
	get_tree().quit()
