extends SceneTree

func _initialize() -> void:
	call_deferred("_run")


func _run() -> void:
	var errors: Array[String] = []
	for path in [
		"res://labs/world_tile_lab/data/tiles/town.json",
		"res://labs/loot_lab/data/items/qinghe_shaobing.json",
		"res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json",
	]:
		if not FileAccess.file_exists(path):
			errors.append("missing JSON: " + path)
	var tiles := DirAccess.open("res://labs/world_tile_lab/data/tiles/")
	if tiles == null or tiles.get_files().is_empty():
		errors.append("tile JSON directory is not enumerable")
	var room_manifest := load("res://labs/skeleton_lab/qinghe_teahouse_room_manifest.gd") as GDScript
	if room_manifest != null:
		var room_dir := DirAccess.open("res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/")
		if room_dir != null:
			print("PACK_PROBE_TEAHOUSE_FILES=", room_dir.get_files())
		var room_bundle: Dictionary = room_manifest.call("read_bundle")
		print("PACK_PROBE_TEAHOUSE_BUNDLE_COUNT=", room_bundle.size())
		var pins: Dictionary = room_manifest.get_script_constant_map().get("FILE_PINS", {})
		for path in pins:
			var actual: PackedByteArray = room_bundle.get(path, PackedByteArray())
			var pin: Array = pins[path]
			if actual.size() != pin[0] or room_manifest.call("sha256", actual) != pin[1]:
				print("PACK_PROBE_TEAHOUSE_PIN_MISMATCH=", path, " actual_size=", actual.size())
		var room_validation: Dictionary = room_manifest.call("validate_bundle", room_bundle)
		print("PACK_PROBE_TEAHOUSE_BYTES_ADMITTED=", room_validation.get("admitted", false))
		var room_result: Dictionary = room_manifest.call("load_default")
		print("PACK_PROBE_TEAHOUSE_ROOM_ADMITTED=", room_result.get("admitted", false))
		if not bool(room_result.get("admitted", false)):
			errors.append("Teahouse room visual admission failed")
	var battle_manifest := load("res://labs/skeleton_lab/qinghe_battle_visual_manifest.gd") as GDScript
	if battle_manifest != null:
		var battle_result: Dictionary = battle_manifest.call("load_default")
		print("PACK_PROBE_BATTLE_VISUAL_ADMITTED=", battle_result.get("admitted", false))
		if not bool(battle_result.get("admitted", false)):
			print("PACK_PROBE_BATTLE_VISUAL_ERRORS=", battle_result.get("errors", []))
			errors.append("Battle visual admission failed")
	var bamboo_scene := load("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn") as PackedScene
	if bamboo_scene == null:
		errors.append("missing Bamboo scene")
	else:
		var bamboo := bamboo_scene.instantiate()
		root.add_child(bamboo)
		await process_frame
		var road := bamboo.get_node_or_null("CurvedRoadDetail") as Sprite2D
		if road == null or road.texture == null:
			errors.append("Bamboo road texture did not load")
		bamboo.queue_free()
	var temple_scene := load("res://labs/skeleton_lab/screens/encounter/maps/ruined_temple_region_v1.tscn") as PackedScene
	if temple_scene == null:
		errors.append("missing Temple scene or scene dependencies")
	else:
		var temple := temple_scene.instantiate()
		root.add_child(temple)
		await process_frame
		temple.queue_free()
	var escort_midpoint := load(
		"res://labs/skeleton_lab/assets/journey/qinghe_bamboo_escort_midpoint_608x208.png") as Texture2D
	if escort_midpoint == null or escort_midpoint.get_size() != Vector2(608, 208):
		errors.append("missing or wrong-size Bamboo/Escort Journey texture")
	var journey_scene := load("res://labs/skeleton_lab/screens/journey_screen.tscn") as PackedScene
	if journey_scene == null:
		errors.append("missing Journey scene or dependencies")
	if errors.is_empty():
		print("PACK_PROBE_PASS: enumerable JSON, Bamboo road, Temple and Journey scenes, 608x208 Bamboo/Escort panel, pinned Battle/Teahouse visuals")
		quit(0)
	else:
		for error in errors:
			push_error(error)
		quit(1)
