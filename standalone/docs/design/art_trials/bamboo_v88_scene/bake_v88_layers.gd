extends SceneTree
## Rebuild the opt-in V88 composition, then save its generated visual/collision
## children as an editor-visible PackedScene. Never touches Main or the base map.

const BASE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")
const V7 := preload("res://labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/bamboo_bezier_macro_layers_v7.gd")
const V77 := preload("res://docs/design/art_trials/bamboo_v77_feathered_floors/feathered_biome_floors_v77.gd")
const V78 := preload("res://docs/design/art_trials/bamboo_v78_south_ecology/south_ecology_v78.tscn")
const V79 := preload("res://docs/design/art_trials/bamboo_v79_grove_variant/north_forest_extension_v79.tscn")
const V80 := preload("res://docs/design/art_trials/bamboo_v80_farm_access/farmstead_access_v80.tscn")
const V82 := preload("res://docs/design/art_trials/bamboo_v82_cache_spur/cache_spur_v82.tscn")
const V83 := preload("res://docs/design/art_trials/bamboo_v83_north_east_belt/north_east_belt_v83.tscn")
const V84 := preload("res://docs/design/art_trials/bamboo_v84_road_material/road_material_v84.tscn")
const V87 := preload("res://docs/design/art_trials/bamboo_v87_field_contact/field_contact_v87.tscn")
const V88 := preload("res://docs/design/art_trials/bamboo_v88_district_edge/district_edge_v88.tscn")
const FOREST := preload("res://docs/design/art_trials/bamboo_v76_curved_grass/east_forest_patch_v76.tscn")
const WATER := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/district_water_only_688x384.png")
const ROAD := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/district_road_only_688x384.png")
const WEST := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/west_road_contact_only_512x360.png")
const SOUTH := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/south_road_contact_only_512x360.png")
const EAST := preload("res://docs/design/art_trials/bamboo_v67_shared_ground/east_road_contact_only_512x360.png")
const WATER_REPAIR := preload("res://docs/design/art_trials/bamboo_v71_east_water_contact/water_repair_overlay_final_256.png")
const ROAD_REPAIR := preload("res://docs/design/art_trials/bamboo_v72_east_road_contact/road_join_overlay_final_256x128.png")
const PAVILION := preload("res://docs/design/art_trials/bamboo_v75_pavilion_ground/pavilion_ground_overlay_256x160.png")
const NORTH_SHADER := preload("res://docs/design/art_trials/bamboo_v85_road_contact/north_contact_palette_v85.gdshader")
const OUTPUT := "res://docs/design/art_trials/bamboo_v88_scene/bamboo_v88_baked_layers.scn"


func _initialize() -> void:
	call_deferred("_bake")


func _bake() -> void:
	# Godot's headless display zeros generated MultiMesh transform buffers.
	# This bake must use a real renderer to preserve all six seeded grass beds.
	if DisplayServer.get_name() == "headless":
		push_error("V88 bake requires a renderer; run Godot without --headless")
		quit(1)
		return
	var map := BASE.instantiate() as Node2D
	root.add_child(map)
	await process_frame
	var original_names := {}
	for child in map.get_children():
		original_names[child.name] = true
	V7.install(map)
	var feather_report: Dictionary = V77.install(map)
	map.get_node("BambooDistrictLandmark").visible = false
	_add_overlay(map, "DistrictWater", WATER, Vector2(680, 384), -3)
	_add_overlay(map, "EastWaterRepair", WATER_REPAIR, Vector2(1152, 580), -3)
	_add_overlay(map, "DistrictRoad", ROAD, Vector2(680, 384), -2)
	_add_overlay(map, "WestRoadContact", WEST, Vector2(518, 320), -1)
	_add_overlay(map, "SouthRoadContact", SOUTH, Vector2(530, 570), -1)
	_add_overlay(map, "EastRoadContact", EAST, Vector2(960, 320), -1)
	_add_overlay(map, "EastRoadRepair", ROAD_REPAIR, Vector2(1280, 480), -1)
	_add_overlay(map, "PavilionGround", PAVILION, Vector2(1088, 400), -1)
	map.add_child(FOREST.instantiate())
	# Match the nine action fixtures: batch_macro_grass_enabled remains false.
	for scene in [V78, V79, V80, V82, V83, V84]:
		map.add_child(scene.instantiate())
	var west_contact := map.get_node("WestRoadContact") as Sprite2D
	var correction := ShaderMaterial.new()
	correction.shader = NORTH_SHADER
	west_contact.material = correction
	map.add_child(V87.instantiate())
	map.add_child(V88.instantiate())
	for frame in 3:
		await process_frame
	var expected := ["PixelLabGroundMesh", "MacroVegetation", "Bezier_north_to_district",
		"Bezier_district_hub", "Bezier_district_to_south", "Bezier_west_exploration_branch",
		"Bezier_east_exploration_branch", "Bezier_west_loop_inner", "EastForestPatchV76",
		"SouthEcologyV78", "NorthForestExtensionV79", "FarmsteadAccessV80",
		"CacheSpurV82", "NorthEastBeltV83", "FieldContactV87"]
	for name in expected:
		if map.get_node_or_null(name) == null:
			push_error("V88 bake missing required layer: " + name)
			quit(1)
			return
	for name in ["Base_01", "Base_02"]:
		var shape := map.get_node("DistrictBlockers/" + name).get_child(0) as CollisionShape2D
		if not shape.shape is ConvexPolygonShape2D:
			push_error("V88 bake missing contour: " + name)
			quit(1)
			return
	var layers := Node2D.new()
	layers.name = "BambooV88BakedLayers"
	root.add_child(layers)
	var moved := 0
	for child in map.get_children():
		if original_names.has(child.name):
			continue
		# DUPLICATE_USE_INSTANTIATION would retain helper PackedScene scripts and
		# run their _ready() mutations a second time when the candidate is opened.
		# Flag 0 creates plain native nodes with the generated children/resources.
		var grass_snapshots := {}
		_snapshot_multimeshes(child, child, grass_snapshots)
		var baked_child := child.duplicate(0)
		baked_child.name = child.name
		_restore_multimesh_buffers(baked_child, baked_child, grass_snapshots)
		var before_counts := _inventory(child)
		var after_counts := _inventory(baked_child)
		if before_counts != after_counts:
			print("V88 FLATTEN DIFF ", child.name, " original=", before_counts,
				" baked=", after_counts)
		layers.add_child(baked_child)
		_freeze_and_own(baked_child, layers)
		moved += 1
	var packed := PackedScene.new()
	var error := packed.pack(layers)
	if error == OK:
		error = ResourceSaver.save(packed, OUTPUT)
	print("V88 BAKE layers=", moved, " feather=", feather_report.keys(),
		" field=", map.get_node("Props/_TextureRect_10").position,
		" crop_x=", map.get_node("Props/_TextureRect_26").position.x,
		" error=", error)
	quit(0 if error == OK else 1)


func _add_overlay(map: Node2D, name: String, texture: Texture2D, at: Vector2, depth: int) -> void:
	var sprite := Sprite2D.new()
	sprite.name = name
	sprite.texture = texture
	sprite.centered = false
	sprite.position = at
	sprite.z_index = depth
	sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	map.add_child(sprite)


func _freeze_and_own(node: Node, scene_root: Node) -> void:
	# Runtime-only generators have already populated their mesh, batch and sprite
	# children. Save the result rather than asking the editor to run _ready().
	if not node.scene_file_path.is_empty():
		node.scene_file_path = ""
	if node.get_script() != null:
		node.set_script(null)
	node.owner = scene_root
	for child in node.get_children():
		_freeze_and_own(child, scene_root)


func _inventory(node: Node) -> Dictionary:
	var report := {"nodes": 1, "sprites": int(node is Sprite2D),
		"meshes": int(node is MeshInstance2D), "multimeshes": int(node is MultiMeshInstance2D)}
	for child in node.get_children():
		var nested := _inventory(child)
		for key in report:
			report[key] += nested[key]
	return report


func _snapshot_multimeshes(tree_root: Node, node: Node, snapshots: Dictionary) -> void:
	if node is MultiMeshInstance2D:
		var multimesh := (node as MultiMeshInstance2D).multimesh
		var transforms: Array[Transform2D] = []
		for index in multimesh.instance_count:
			transforms.append(multimesh.get_instance_transform_2d(index))
		snapshots[str(tree_root.get_path_to(node))] = {
			"transforms": transforms,
			"mesh": multimesh.mesh,
		}
	for child in node.get_children():
		_snapshot_multimeshes(tree_root, child, snapshots)


func _restore_multimesh_buffers(tree_root: Node, node: Node, snapshots: Dictionary) -> void:
	# Node.duplicate(0) resets the generated MultiMesh resource's transform
	# buffer, including the source reference. Copy it before duplication, then
	# rebuild a distinct resource so all seeded tufts survive scene packing.
	if node is MultiMeshInstance2D:
		var key := str(tree_root.get_path_to(node))
		var saved: Dictionary = snapshots.get(key, {})
		if saved.is_empty():
			push_error("V88 grass snapshot missing: " + key)
			return
		var transforms: Array[Transform2D] = saved["transforms"]
		var rebuilt := MultiMesh.new()
		rebuilt.transform_format = MultiMesh.TRANSFORM_2D
		rebuilt.mesh = saved["mesh"]
		rebuilt.instance_count = transforms.size()
		for index in transforms.size():
			rebuilt.set_instance_transform_2d(index, transforms[index])
		var resource_path := "res://docs/design/art_trials/bamboo_v88_scene/grass_%s_%s.res" % [
			node.get_parent().get_parent().name, node.get_parent().name]
		var error := ResourceSaver.save(rebuilt, resource_path)
		var loaded := ResourceLoader.load(resource_path, "MultiMesh", ResourceLoader.CACHE_MODE_IGNORE) as MultiMesh
		print("V88 GRASS RESOURCE ", resource_path, " save=", error,
			" source=", transforms[0].origin,
			" reload=", loaded.get_instance_transform_2d(0).origin if loaded != null else Vector2.INF)
		(node as MultiMeshInstance2D).multimesh = loaded
	for child in node.get_children():
		_restore_multimesh_buffers(tree_root, child, snapshots)
