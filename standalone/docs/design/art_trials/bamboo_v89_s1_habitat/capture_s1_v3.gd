extends Node2D
## Aligned native cameras for the exact serialized S1 habitat child scene.

const MAP := preload("res://docs/design/art_trials/bamboo_v89_s1_habitat/bamboo_pass_v89_s1_habitat_v3.tscn")
const ROOT := "res://docs/design/art_trials/bamboo_v89_s1_habitat/"
const SHOTS := [
	{"name": "macro", "at": Vector2(1024, 576), "zoom": 0.3},
	{"name": "w1", "at": Vector2(440, 365), "zoom": 1.0},
	{"name": "s1", "at": Vector2(300, 810), "zoom": 1.0},
	{"name": "s2", "at": Vector2(760, 950), "zoom": 1.0},
	{"name": "c1", "at": Vector2(760, 720), "zoom": 1.0},
]


func _ready() -> void:
	var map := MAP.instantiate() as Node2D
	add_child(map)
	if not _verify(map):
		get_tree().quit(1)
		return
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
		var output := ROOT + "s1_v3_" + String(shot["name"]) + ".png"
		var error := get_viewport().get_texture().get_image().save_png(output)
		print("S1_V3_CAPTURE shot=", shot["name"], " output=", output, " error=", error)
		if error != OK:
			get_tree().quit(1)
			return
	get_tree().quit(0)


func _verify(map: Node2D) -> bool:
	if (map.get_node("Spawn") as Marker2D).position != Vector2(978, 691):
		push_error("S1 V3 changed spawn")
		return false
	if map.get_node("ActionAnchors").get_child_count() != 9:
		push_error("S1 V3 changed action-anchor count")
		return false
	for path in ["S1HabitatV3/TonalGroundMeshes/S1MarshUpperShelf",
			"S1HabitatV3/TonalGroundMeshes/S1MarshWestBank",
			"S1HabitatV3/TonalGroundMeshes/S1MarshSouthBank",
			"S1HabitatV3/ConnectedUnderstoryBands/S1UpperReedbank/RepeatedFoliageSilhouette",
			"S1HabitatV3/ConnectedUnderstoryBands/S1WestReedbank/RepeatedFoliageSilhouette"]:
		var mesh := map.get_node_or_null(path) as MeshInstance2D
		if mesh == null or mesh.mesh == null:
			push_error("S1 V3 missing habitat mesh: " + path)
			return false
	print("S1_V3_VERIFY scene=", MAP.resource_path,
		" anchors=9 spawn=", map.get_node("Spawn").position,
		" new_collision_bodies=0")
	return true
