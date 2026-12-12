extends SceneTree

func _initialize() -> void:
	call_deferred("_run")

func _run() -> void:
	var template := SkeletonEncounterTileCatalog.template_for("tile.qinghe.bamboo_road")
	print("template valid=", SkeletonEncounterTileCatalog.is_valid_template(template))
	var view: Node = load("res://labs/skeleton_lab/screens/encounter/legacy/legacy_encounter_view.tscn").instantiate()
	view.enter({"template": template})
	root.add_child(view)
	await process_frame
	await process_frame
	print("entered=", view.encounter_template())
	var world: Node = view.get_node("%WorldRoot")
	var region: Node = view.get("_layered_region")
	var depth: Node = region.get_node("Depth")
	for old_view in depth.get_children():
		if String(old_view.name).begins_with("Legacy_"):
			var sprite: Sprite2D = old_view.get_child(0)
			print("LEGACY ", old_view.name, " texture=", sprite.texture.resource_path, " original=", view.get_node("%PropLayer").get_node_or_null(NodePath(String(old_view.name).trim_prefix("Legacy_"))))
	quit()

func _print_tree(node: Node, depth: int) -> void:
	print(" ".repeat(depth) + node.name + " | " + node.get_class() + " | " + node.scene_file_path + " | " + str(node.get("position")) + " | " + str(node.get("size")) + " | " + str(node.get("texture")))
	for child in node.get_children():
		_print_tree(child, depth + 1)
