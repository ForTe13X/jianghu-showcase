extends Node2D
## Whole-region and south-gate views of the existing normal Escort PackedScene.

const MAP := preload("res://labs/skeleton_lab/screens/encounter/maps/escort_yard.tscn")

@export var map_scene: PackedScene = MAP
@export var camera_center := Vector2(1024, 576)
@export var camera_zoom := Vector2(0.58, 0.58)


func _ready() -> void:
	var map := map_scene.instantiate() as Node2D
	add_child(map)
	var camera := Camera2D.new()
	camera.position = camera_center
	camera.zoom = camera_zoom
	add_child(camera)
	camera.make_current()
	print("Escort macro baseline: map ", map.scene_file_path,
		" camera ", camera_center, " zoom ", camera_zoom)
	for _frame in 8:
		await get_tree().process_frame
	get_tree().quit()
