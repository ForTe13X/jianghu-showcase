extends Node2D
## Native aligned cameras for the ImageGen ground trial.

const MAP := preload("res://docs/design/art_trials/bamboo_v89_s1_habitat/bamboo_pass_v89_s1_habitat_v4.tscn")
const ROOT := "res://docs/design/art_trials/bamboo_v89_s1_habitat/"
const SHOTS := [
	{"name": "macro", "at": Vector2(1024, 576), "zoom": 0.3},
	{"name": "w1", "at": Vector2(440, 365), "zoom": 1.0},
	{"name": "s1", "at": Vector2(300, 810), "zoom": 1.0},
	{"name": "s1_south", "at": Vector2(300, 1030), "zoom": 1.0},
	{"name": "s2", "at": Vector2(760, 950), "zoom": 1.0},
	{"name": "c1", "at": Vector2(760, 720), "zoom": 1.0},
]


func _ready() -> void:
	var map := MAP.instantiate() as Node2D
	add_child(map)
	if (map.get_node("Spawn") as Marker2D).position != Vector2(978, 691):
		push_error("S1 V4 changed spawn")
		get_tree().quit(1)
		return
	if map.get_node("ActionAnchors").get_child_count() != 9:
		push_error("S1 V4 changed action anchors")
		get_tree().quit(1)
		return
	var material := map.get_node_or_null("S1HabitatV4/TonalGroundMeshes/S1ContinuousWetlandGround") as MeshInstance2D
	if material == null or material.mesh == null or material.texture == null:
		push_error("S1 V4 ground missing")
		get_tree().quit(1)
		return
	print("S1_V4_VERIFY scene=", MAP.resource_path, " anchors=9 spawn=", map.get_node("Spawn").position,
		" ground_texture=", material.texture.resource_path, " new_collision_bodies=0")
	var camera := Camera2D.new()
	camera.name = "S1HabitatCaptureCamera"
	camera.enabled = true
	add_child(camera)
	for shot: Dictionary in SHOTS:
		camera.position = shot["at"]
		camera.zoom = Vector2.ONE * float(shot["zoom"])
		for frame in 5:
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		var output := ROOT + "s1_v4_" + String(shot["name"]) + ".png"
		var error := get_viewport().get_texture().get_image().save_png(output)
		print("S1_V4_CAPTURE shot=", shot["name"], " output=", output, " error=", error)
		if error != OK:
			get_tree().quit(1)
			return
	get_tree().quit(0)
