extends Node2D
## Native Godot moving-camera review of the exact V4 art trial.

const MAP := preload("res://docs/design/art_trials/bamboo_v89_s1_habitat/bamboo_pass_v89_s1_habitat_v4.tscn")
const ROOT := "res://docs/design/art_trials/bamboo_v89_s1_habitat/"
const FRAMES := 180


func _ready() -> void:
	var map := MAP.instantiate() as Node2D
	add_child(map)
	var camera := Camera2D.new()
	camera.name = "WetlandSweepCamera"
	camera.enabled = true
	add_child(camera)
	for index in FRAMES:
		var progress := float(index) / float(FRAMES - 1)
		camera.position = Vector2(300, 810).lerp(Vector2(750, 970), progress)
		await get_tree().process_frame
		if index in [0, 59, 119, 179]:
			await RenderingServer.frame_post_draw
			var path := ROOT + "s1_v4_sweep_%03d.png" % index
			var error := get_viewport().get_texture().get_image().save_png(path)
			print("S1_V4_SWEEP frame=", index, " camera=", camera.position,
				" output=", path, " error=", error)
			if error != OK:
				get_tree().quit(1)
				return
	get_tree().quit(0)
