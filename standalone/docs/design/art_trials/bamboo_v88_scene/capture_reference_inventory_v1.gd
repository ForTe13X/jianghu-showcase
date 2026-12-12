extends "res://docs/design/art_trials/bamboo_v88_district_edge/capture_static_v88.gd"
## Reuse the V88 static installer and add a read-only generated-node receipt.


func _ready() -> void:
	super._ready()
	await get_tree().process_frame
	var map := get_node_or_null("BambooPass") as Node2D
	if map == null:
		return
	var contact := map.get_node("PixelLabWestRoadContactV67") as Sprite2D
	print("V88 REF CONTACT at=", contact.global_position, " z=", contact.z_index,
		" visible=", contact.is_visible_in_tree(), " texture=", contact.texture.resource_path,
		" shader=", (contact.material as ShaderMaterial).shader.resource_path if contact.material is ShaderMaterial else "none")
	_multimesh_receipt(map, "REF")
	for child in map.get_children():
		if child.name in ["MacroVegetation", "SouthEcologyV78", "NorthForestExtensionV79",
			"NorthEastBeltV83", "EastForestPatchV76"]:
			print("V88 REF INVENTORY ", child.name, " ", _inventory(child))
	var route := map.get_node_or_null("Bezier_north_to_district") as MeshInstance2D
	if route != null and route.mesh != null:
		var vertices: PackedVector2Array = route.mesh.surface_get_arrays(0)[Mesh.ARRAY_VERTEX]
		print("V88 REF ROUTE vertices=", vertices.size(), " first=", vertices[0],
			" middle=", vertices[vertices.size() / 2], " last=", vertices[-1])
	for rel in ["MacroVegetation/BambooNorthwestForestBlockV2/WestMeadowCover",
		"MacroVegetation/BambooNorthwestForestBlockV2/NorthwestLowerMeadowCover",
		"MacroVegetation/BambooSouthwestWetlandBlockV2/SouthWetlandCover"]:
		var patch := map.get_node_or_null(rel) as Node2D
		if patch != null:
			var sample := patch.get_child(0) as Sprite2D
			print("V88 REF PATCH ", rel, " at=", patch.global_position,
				" sample=", sample.global_position if sample != null else Vector2.ZERO,
				" children=", patch.get_child_count())


func _inventory(node: Node) -> Dictionary:
	var report := {"nodes": 1, "sprites": int(node is Sprite2D),
		"textured_sprites": int(node is Sprite2D and (node as Sprite2D).texture != null),
		"meshes": int(node is MeshInstance2D), "multimeshes": int(node is MultiMeshInstance2D)}
	for child in node.get_children():
		var nested := _inventory(child)
		for key in report:
			report[key] += nested[key]
	return report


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
