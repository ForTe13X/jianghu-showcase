extends Node2D
## Native stills from aligned cameras; verifies the exact serialized candidate.

@export var map_scene: PackedScene
@export var output_prefix := "candidate"

const ROOT := "res://docs/design/art_trials/bamboo_v89_farm_fork/"
const SHOTS := [
	{"name": "macro", "at": Vector2(1024, 576), "zoom": 0.3},
	{"name": "east", "at": Vector2(1780, 450), "zoom": 1.0},
	{"name": "fork", "at": Vector2(1800, 530), "zoom": 1.3},
]


func _ready() -> void:
	if map_scene == null:
		push_error("Farm fork capture missing map scene")
		get_tree().quit(1)
		return
	var map := map_scene.instantiate() as Node2D
	add_child(map)
	if not _verify(map):
		get_tree().quit(1)
		return
	var camera := Camera2D.new()
	camera.name = "FarmForkCaptureCamera"
	camera.enabled = true
	add_child(camera)
	for shot: Dictionary in SHOTS:
		camera.position = shot["at"]
		camera.zoom = Vector2.ONE * float(shot["zoom"])
		for frame in 5:
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		var output := ROOT + output_prefix + "_" + String(shot["name"]) + ".png"
		var error := get_viewport().get_texture().get_image().save_png(output)
		print("FARM_FORK_CAPTURE scene=", map_scene.resource_path, " shot=", shot["name"],
			" output=", output, " result=", error)
		if error != OK:
			get_tree().quit(1)
			return
	get_tree().quit(0)


func _verify(map: Node2D) -> bool:
	var field := map.get_node_or_null("Props/_TextureRect_10") as SkeletonWorldProp
	var anchor := map.get_node_or_null("ActionAnchors/field_forage") as Marker2D
	if field == null or anchor == null or field.position != Vector2(1774, 494.56) \
			or anchor.position != Vector2(1774, 518):
		push_error("Farm field or fixed forage anchor moved")
		return false
	if output_prefix != "baseline":
		var expected_paths := []
		if output_prefix in ["v3", "v4", "v5", "v6", "v7", "v8"]:
			expected_paths.append("FarmRoadUnionV" + output_prefix.trim_prefix("v") + "/OneUnionedEastRoadMesh")
		else:
			expected_paths.append("FarmForkV89/HousewardServiceTrack/TaperedRoadMesh")
			expected_paths.append("FarmForkV89/FieldGateApproach/TaperedRoadMesh")
		if output_prefix == "v2":
			expected_paths.append("FarmForkV89/SharedForkThroat/TaperedRoadMesh")
			expected_paths.append("FarmForkV89/SharedJunctionApron")
		for path: String in expected_paths:
			var mesh := map.get_node_or_null(path) as MeshInstance2D
			if mesh == null or mesh.mesh == null:
				push_error("Farm fork mesh missing: " + path)
				return false
		var superseded_paths := ["BambooV88BakedLayers/FarmsteadAccessV80/FarmsteadServiceLane",
			"BambooV88BakedLayers/FieldContactV87/FieldGateSpur"]
		if output_prefix in ["v3", "v4", "v5", "v6", "v7", "v8"]:
			superseded_paths.append("BambooV88BakedLayers/Bezier_east_exploration_branch")
		for path: String in superseded_paths:
			var legacy := map.get_node_or_null(path) as CanvasItem
			if legacy == null or legacy.visible:
				push_error("Superseded farm road still visible: " + path)
				return false
		if output_prefix == "v7":
			var walk_path := map.get_node_or_null("FarmRoadUnionV7/HousewardWalkableCenterline") as Path2D
			if walk_path == null or walk_path.curve == null or walk_path.curve.point_count != 6 \
					or walk_path.curve.get_point_position(5) != Vector2(1835, 336):
				push_error("V7 walkable house court endpoint missing")
				return false
		if output_prefix == "v8":
			var walk_path := map.get_node_or_null("FarmRoadUnionV8/HousewardWalkableCenterline") as Path2D
			if walk_path == null or walk_path.curve == null or walk_path.curve.point_count != 6 \
					or walk_path.curve.get_point_position(5) != Vector2(1835, 336):
				push_error("V8 walkable house court endpoint missing")
				return false
			if field.footprints != [Rect2(-80, -154.56, 160, 124)]:
				push_error("V8 field fence collider did not trim its hidden top edge")
				return false
	print("FARM_FORK_VERIFY scene=", map_scene.resource_path,
		" field=", field.position, " anchor=", anchor.position)
	return true
