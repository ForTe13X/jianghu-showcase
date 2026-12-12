extends Node2D
## Native visual verification of exact serialized S1 V4 + F1 V8 composition.

const MAP := preload("res://docs/design/art_trials/bamboo_v89_combined/bamboo_pass_v89_combined_v1.tscn")
const ROOT := "res://docs/design/art_trials/bamboo_v89_combined/"
const SHOTS := [
	{"name": "macro", "at": Vector2(1024, 576), "zoom": 0.3},
	{"name": "s1", "at": Vector2(300, 810), "zoom": 1.0},
	{"name": "east", "at": Vector2(1720, 420), "zoom": 1.0},
]


func _ready() -> void:
	var map := MAP.instantiate() as Node2D
	add_child(map)
	var ground := map.get_node_or_null("S1HabitatV4/TonalGroundMeshes/S1ContinuousWetlandGround") as MeshInstance2D
	var walking := map.get_node_or_null("FarmRoadUnionV8/HousewardWalkableCenterline") as Path2D
	if ground == null or ground.mesh == null or walking == null or walking.curve == null:
		push_error("Combined V1 missing S1 ground or F1 houseward path")
		get_tree().quit(1)
		return
	if map.get_node("ActionAnchors").get_child_count() != 9 \
			or (map.get_node("Spawn") as Marker2D).position != Vector2(978, 691):
		push_error("Combined V1 changed anchors or spawn")
		get_tree().quit(1)
		return
	print("COMBINED_V1_VERIFY scene=", MAP.resource_path, " anchors=9 spawn=", map.get_node("Spawn").position,
		" S1_ground=", ground.texture.resource_path, " F1_curve_points=", walking.curve.point_count)
	var camera := Camera2D.new()
	camera.name = "CombinedReviewCamera"
	camera.enabled = true
	add_child(camera)
	for shot: Dictionary in SHOTS:
		camera.position = shot["at"]
		camera.zoom = Vector2.ONE * float(shot["zoom"])
		for frame in 5:
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		var output := ROOT + "combined_v1_" + String(shot["name"]) + ".png"
		var error := get_viewport().get_texture().get_image().save_png(output)
		print("COMBINED_V1_CAPTURE shot=", shot["name"], " output=", output, " error=", error)
		if error != OK:
			get_tree().quit(1)
			return
	get_tree().quit(0)
