extends Node2D
## Native Godot screenshot and structural probe of the inherited V88 fixture.

const MAP := preload("res://docs/design/art_trials/bamboo_v88_scene/bamboo_pass_v88_candidate.tscn")
const OUTPUT := "res://docs/design/art_trials/bamboo_v88_scene/fixture_macro_v1.png"


func _ready() -> void:
	var map := MAP.instantiate() as Node2D
	add_child(map)
	var camera := Camera2D.new()
	camera.name = "AlignedMacroCamera"
	camera.position = Vector2(1024, 576)
	camera.zoom = Vector2(0.3, 0.3)
	camera.enabled = true
	add_child(camera)
	var required := ["Spawn", "Props", "ActionAnchors", "DistrictBlockers",
		"BambooV88BakedLayers/PixelLabGroundMesh",
		"BambooV88BakedLayers/MacroVegetation",
		"BambooV88BakedLayers/Bezier_north_to_district",
		"BambooV88BakedLayers/Bezier_district_hub",
		"BambooV88BakedLayers/Bezier_district_to_south",
		"BambooV88BakedLayers/Bezier_west_exploration_branch",
		"BambooV88BakedLayers/Bezier_east_exploration_branch",
		"BambooV88BakedLayers/Bezier_west_loop_inner"]
	for path in required:
		if map.get_node_or_null(path) == null:
			push_error("V88 fixture missing " + path)
			get_tree().quit(1)
			return
	var counts := {"meshes": 0, "multimeshes": 0, "sprites": 0, "textured_sprites": 0, "bodies": 0}
	_count(map.get_node("BambooV88BakedLayers"), counts)
	_multimesh_receipt(map.get_node("BambooV88BakedLayers"), "FIXTURE")
	var anchors := map.get_node("ActionAnchors")
	var expected_anchors := ["talk", "explore", "forage", "engage", "trail_clue",
		"wild_forage", "field_forage", "wild_engage", "hidden_cache"]
	for id in expected_anchors:
		if anchors.get_node_or_null(id) == null:
			push_error("V88 fixture missing action anchor " + id)
			get_tree().quit(1)
			return
	for name in ["Base_01", "Base_02"]:
		var shape := map.get_node("DistrictBlockers/" + name).get_child(0) as CollisionShape2D
		if not shape.shape is ConvexPolygonShape2D:
			push_error("V88 fixture contour missing " + name)
			get_tree().quit(1)
			return
	print("V88 FIXTURE inventory=", counts, " anchors=", expected_anchors.size(),
		" spawn=", map.get_node("Spawn").position,
		" field=", map.get_node("Props/_TextureRect_10").position,
		" crop=", map.get_node("Props/_TextureRect_26").position)
	var contact := map.get_node("BambooV88BakedLayers/WestRoadContact") as Sprite2D
	print("V88 FIXTURE CONTACT at=", contact.global_position, " z=", contact.z_index,
		" visible=", contact.is_visible_in_tree(), " texture=", contact.texture.resource_path,
		" shader=", (contact.material as ShaderMaterial).shader.resource_path if contact.material is ShaderMaterial else "none")
	var route := map.get_node_or_null("BambooV88BakedLayers/Bezier_north_to_district") as MeshInstance2D
	if route != null and route.mesh != null:
		var vertices: PackedVector2Array = route.mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX]
		print("V88 FIXTURE ROUTE vertices=", vertices.size(), " first=", vertices[0],
			" middle=", vertices[vertices.size() / 2], " last=", vertices[-1])
	for rel in ["MacroVegetation/BambooNorthwestForestBlockV2/WestMeadowCover",
		"MacroVegetation/BambooNorthwestForestBlockV2/NorthwestLowerMeadowCover",
		"MacroVegetation/BambooSouthwestWetlandBlockV2/SouthWetlandCover"]:
		var patch := map.get_node_or_null("BambooV88BakedLayers/" + rel) as Node2D
		if patch != null:
			var sample := patch.get_child(0) as Sprite2D
			print("V88 FIXTURE PATCH ", rel, " at=", patch.global_position,
				" sample=", sample.global_position if sample != null else Vector2.ZERO,
				" children=", patch.get_child_count())
	for frame in 5:
		await get_tree().process_frame
	await RenderingServer.frame_post_draw
	var result := get_viewport().get_texture().get_image().save_png(OUTPUT)
	print("V88 FIXTURE capture=", OUTPUT, " result=", result)
	get_tree().quit(0 if result == OK else 1)


func _count(node: Node, counts: Dictionary) -> void:
	if node is MeshInstance2D and (node as MeshInstance2D).mesh != null:
		counts["meshes"] += 1
	if node is MultiMeshInstance2D and (node as MultiMeshInstance2D).multimesh != null:
		counts["multimeshes"] += 1
	if node is Sprite2D:
		counts["sprites"] += 1
		if (node as Sprite2D).texture != null:
			counts["textured_sprites"] += 1
	if node is StaticBody2D:
		counts["bodies"] += 1
	for child in node.get_children():
		_count(child, counts)


func _multimesh_receipt(node: Node, label: String) -> void:
	if node is MultiMeshInstance2D:
		var batch := node as MultiMeshInstance2D
		print("V88 ", label, " BATCH ", str(node.get_path()), " count=",
			batch.multimesh.instance_count if batch.multimesh != null else -1,
			" texture=", batch.texture.resource_path if batch.texture != null else "none",
			" global=", batch.global_position, " z=", batch.z_index,
			" visible=", batch.visible,
			" first=", batch.multimesh.get_instance_transform_2d(0).origin if batch.multimesh != null else Vector2.ZERO)
	for child in node.get_children():
		_multimesh_receipt(child, label)
