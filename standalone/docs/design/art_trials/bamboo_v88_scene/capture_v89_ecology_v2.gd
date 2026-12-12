extends Node2D
## Native, opt-in visual capture of the exact serialized V89 ecology scene.

const MAP := preload("res://docs/design/art_trials/bamboo_v88_scene/bamboo_pass_v89_ecology_v2.tscn")
const ROOT := "res://docs/design/art_trials/bamboo_v88_scene/"
const ANCHORS := {
	"talk": Vector2(922, 590), "explore": Vector2(1134, 534),
	"forage": Vector2(874, 632), "engage": Vector2(1126, 574),
	"trail_clue": Vector2(988, 182), "wild_forage": Vector2(510, 944),
	"field_forage": Vector2(1774, 518), "wild_engage": Vector2(1620, 858),
	"hidden_cache": Vector2(1790, 1000),
}
const SHOTS := [
	{"name": "macro", "at": Vector2(1024, 576), "zoom": 0.3},
	{"name": "w1_west", "at": Vector2(440, 365), "zoom": 1.0},
	{"name": "s1_wetland", "at": Vector2(300, 810), "zoom": 1.0},
	{"name": "s2_south", "at": Vector2(760, 950), "zoom": 1.0},
	{"name": "c1_clearing", "at": Vector2(760, 720), "zoom": 1.0},
]


func _ready() -> void:
	var map := MAP.instantiate() as Node2D
	add_child(map)
	if not _verify(map):
		get_tree().quit(1)
		return
	var camera := Camera2D.new()
	camera.name = "V89EcologyCaptureCamera"
	camera.enabled = true
	add_child(camera)
	for shot in SHOTS:
		camera.position = shot["at"]
		camera.zoom = Vector2.ONE * float(shot["zoom"])
		for frame in 5:
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		var output: String = ROOT + "ecology_v2_" + shot["name"] + "_v1.png"
		var result := get_viewport().get_texture().get_image().save_png(output)
		print("V89 V2 ECOLOGY shot=", shot["name"], " at=", camera.position,
			" zoom=", camera.zoom, " output=", output, " result=", result)
		if result != OK:
			get_tree().quit(1)
			return
	get_tree().quit(0)


func _verify(map: Node2D) -> bool:
	for path in ["BambooV88BakedLayers/MacroVegetation",
			"BambooV89EcologyV2/W1WestForest/ForestFloorInner",
			"BambooV89EcologyV2/S1WetlandEdge/ForestFloorInner",
			"BambooV89EcologyV2/S2SouthGrove/ForestFloorInner"]:
		if map.get_node_or_null(path) == null:
			push_error("V89 ecology missing " + path)
			return false
	if (map.get_node("Spawn") as Marker2D).position != Vector2(978, 691):
		push_error("V89 ecology changed player spawn")
		return false
	var actions := map.get_node("ActionAnchors")
	if actions.get_child_count() != ANCHORS.size():
		push_error("V89 ecology changed action-anchor count")
		return false
	for id in ANCHORS:
		var anchor := actions.get_node_or_null(id) as Marker2D
		if anchor == null or anchor.position != ANCHORS[id]:
			push_error("V89 ecology changed action anchor " + id)
			return false
	for zone in ["W1WestForest", "S1WetlandEdge", "S2SouthGrove"]:
		var parent := map.get_node("BambooV89EcologyV2/" + zone)
		var root := parent.get_node("RootedMass")
		var body := root.get_node_or_null("TrunkFootprint") as StaticBody2D
		if body == null or body.get_node_or_null("CollisionShape2D") == null:
			push_error("V89 ecology missing rooted footprint: " + zone)
			return false
		print("V89 V2 ECOLOGY zone=", zone,
			" grass=", parent.get_node("Grass").get_child_count(),
			" low_cover=", parent.get_node("LowCover").get_child_count(),
			" foot=", body.global_position)
	print("V89 V2 ECOLOGY exact_scene=", MAP.resource_path,
		" anchors=", ANCHORS.size(), " spawn=", map.get_node("Spawn").position)
	return true
