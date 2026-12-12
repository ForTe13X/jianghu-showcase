extends Node2D
## Whole-region diagnostic of the existing Temple PackedScene at true coordinates.

const TEMPLE := preload("res://labs/skeleton_lab/screens/encounter/maps/ruined_temple.tscn")

@export var camera_center := Vector2(1024, 576)
@export var camera_zoom := Vector2(0.58, 0.58)


func _ready() -> void:
	var map := TEMPLE.instantiate() as Node2D
	add_child(map)
	var camera := Camera2D.new()
	camera.position = camera_center
	camera.zoom = camera_zoom
	add_child(camera)
	camera.make_current()
	print("Temple macro diagnostic: world 2048x1152, district [680,384]..[1368,768], camera ", camera_center, " zoom ", camera_zoom)
	for _frame in 6:
		await get_tree().process_frame
	get_tree().quit()
