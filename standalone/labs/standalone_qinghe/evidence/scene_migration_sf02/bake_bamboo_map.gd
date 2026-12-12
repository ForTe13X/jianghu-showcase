extends SceneTree

const MAP_PATH := "res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn"
const TILESET_PATH := "res://labs/skeleton_lab/screens/encounter/resources/qinghe_terrain.tres"
const ROAD_PATH := "res://labs/skeleton_lab/screens/encounter/maps/bamboo_road_detail.png"
const COMPONENT_PATH := "res://labs/skeleton_lab/screens/encounter/components/world_prop.tscn"
const ROAD_SCRIPT := preload("res://labs/skeleton_lab/screens/encounter/components/road_detail.gd")
const BAMBOO_LAYERED_LAYOUT := preload("res://labs/skeleton_lab/assets/bamboo_pass_v1/layout.gd")
const CELL := 32
const WORLD := Vector2i(2048, 1152)
const TINT := Color(0.91, 1.0, 0.88)

func _initialize() -> void:
	call_deferred("_run")

func _run() -> void:
	var template := SkeletonEncounterTileCatalog.template_for("tile.qinghe.bamboo_road")
	var view: Node = load("res://labs/skeleton_lab/screens/encounter/legacy/legacy_encounter_view.tscn").instantiate()
	view.enter({"template": template})
	root.add_child(view)
	await process_frame
	await process_frame
	var atlas_texture := load(String(template["terrain_tileset"])) as Texture2D
	var atlas := atlas_texture.get_image()
	var columns := WORLD.x / CELL
	var rows := WORLD.y / CELL
	var base_image := Image.create_empty(WORLD.x, WORLD.y, false, Image.FORMAT_RGBA8)
	var map_root := Node2D.new()
	map_root.name = "BambooPass"
	map_root.set_meta("preview_only", true)
	map_root.set_meta("coordinate_space", "region")
	map_root.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	var tileset := TileSet.new()
	tileset.tile_size = Vector2i(CELL, CELL)
	var source := TileSetAtlasSource.new()
	source.texture = atlas_texture
	source.texture_region_size = Vector2i(CELL, CELL)
	for ay in 3:
		for ax in 6:
			source.create_tile(Vector2i(ax, ay))
	tileset.add_source(source, 0)
	for y in rows:
		for x in columns:
			var tile_index := 0 if posmod(x * x * 17 + y * y * 31 + x * y * 13 + int(template["biome_seed"]), 11) == 0 else 1
			var atlas_cell := Vector2i(tile_index % 6, tile_index / 6)
			base_image.blit_rect(atlas, Rect2i(atlas_cell * CELL, Vector2i(CELL, CELL)), Vector2i(x * CELL, y * CELL))
	var painted := base_image.duplicate()
	SkeletonLegacyEncounterView._paint_curved_bamboo_road(painted, atlas, rows, int(template["biome_seed"]))
	var route_mask := Image.create_empty(WORLD.x, WORLD.y, true, Image.FORMAT_RGBA8)
	var painted_cells := 0
	for y in WORLD.y:
		for x in WORLD.x:
			var original := base_image.get_pixel(x, y)
			var road: Color = painted.get_pixel(x, y)
			if original != road:
				route_mask.set_pixel(x, y, road)
				painted_cells += 1
	var save_err := route_mask.save_png(ProjectSettings.globalize_path(ROAD_PATH))
	if save_err != OK:
		push_error("Could not save road texture: %s" % save_err)
		quit(1)
		return
	var tileset_err := ResourceSaver.save(tileset, TILESET_PATH)
	if tileset_err != OK:
		push_error("Could not save TileSet: %s" % tileset_err)
		quit(1)
		return
	var terrain := TileMapLayer.new()
	terrain.name = "Terrain"
	terrain.tile_set = tileset
	terrain.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	terrain.modulate = TINT
	terrain.z_index = -10
	for y in rows:
		for x in columns:
			var tile_index := 0 if posmod(x * x * 17 + y * y * 31 + x * y * 13 + int(template["biome_seed"]), 11) == 0 else 1
			terrain.set_cell(Vector2i(x, y), 0, Vector2i(tile_index, 0))
	map_root.add_child(terrain)
	terrain.owner = map_root
	var road := Sprite2D.new()
	road.name = "CurvedRoadDetail"
	road.set_script(ROAD_SCRIPT)
	road.set("source_image_path", ROAD_PATH)
	road.centered = false
	road.modulate = TINT
	road.z_index = -9
	map_root.add_child(road)
	road.owner = map_root
	var landmark := Sprite2D.new()
	landmark.name = "BambooDistrictLandmark"
	landmark.texture = load(String(template["backdrop"])) as Texture2D
	landmark.centered = false
	landmark.position = Vector2(template["district_origin"][0], template["district_origin"][1])
	landmark.material = view.get_node("%Backdrop").material
	landmark.z_index = -2
	map_root.add_child(landmark)
	landmark.owner = map_root
	var district_blockers := Node2D.new()
	district_blockers.name = "DistrictBlockers"
	map_root.add_child(district_blockers)
	district_blockers.owner = map_root
	var district_origin := Vector2(template["district_origin"][0], template["district_origin"][1])
	for index in (template["blockers"] as Array).size():
		var raw_rect := template["blockers"][index] as Array
		var base_rect := Rect2(district_origin + Vector2(raw_rect[0], raw_rect[1]), Vector2(raw_rect[2], raw_rect[3]))
		var body := StaticBody2D.new()
		body.name = "Base_%02d" % index
		body.position = base_rect.position + base_rect.size * 0.5
		body.collision_layer = 1
		body.collision_mask = 0
		var shape_node := CollisionShape2D.new()
		var shape := RectangleShape2D.new()
		shape.size = base_rect.size
		shape_node.shape = shape
		body.add_child(shape_node)
		district_blockers.add_child(body)
		body.owner = map_root
		shape_node.owner = map_root
	var props := Node2D.new()
	props.name = "Props"
	props.y_sort_enabled = true
	map_root.add_child(props)
	props.owner = map_root
	var view_props := view.get_node("%PropLayer")
	var blockers: Array[Rect2] = []
	var legacy_matched := 0
	var detail: Node = view.get("_layered_region").get_node("Depth")
	var descriptor: Dictionary = BAMBOO_LAYERED_LAYOUT.descriptor()
	var static_names := {}
	for object_v in descriptor["objects"]:
		var object := object_v as Dictionary
		var instance: Node2D = (load(COMPONENT_PATH) as PackedScene).instantiate()
		instance.name = String(object["name"])
		instance.set("texture", object["texture"] as Texture2D)
		instance.position = object["world_foot"] as Vector2
		instance.set("sprite_offset", (object["world_top_left"] as Vector2) - instance.position)
		var local_bases: Array[Rect2] = []
		for base_v in object["world_footprints"] as Array:
			var world_base := base_v as Rect2
			local_bases.append(Rect2(world_base.position - instance.position, world_base.size))
		instance.set("footprints", local_bases)
		if String(object["name"]) == "stone_pavilion":
			instance.set("interaction_label", "察看石亭")
		static_names[instance.name] = true
		props.add_child(instance)
		instance.owner = map_root
		blockers.append_array(object["world_footprints"] as Array)
	for old_view in detail.get_children():
		var node_name := String(old_view.name)
		if not node_name.begins_with("Legacy_"):
			continue
		var foot := old_view as Node2D
		if foot.get_child_count() == 0 or not foot.get_child(0) is Sprite2D:
			continue
		var sprite := foot.get_child(0) as Sprite2D
		var prop: Node2D = (load(COMPONENT_PATH) as PackedScene).instantiate()
		prop.name = node_name.trim_prefix("Legacy_")
		prop.set("texture", sprite.texture)
		prop.position = foot.position
		prop.set("sprite_offset", sprite.position)
		prop.scale = foot.scale
		prop.z_index = foot.z_index
		prop.modulate = sprite.modulate
		prop.self_modulate = sprite.self_modulate
		prop.material = sprite.material
		var original: Control
		for candidate in view_props.get_children():
			if not candidate is TextureRect:
				continue
			var source_control := candidate as TextureRect
			var source_foot := source_control.position + source_control.size * SkeletonEncounterLayeredRegion.LEGACY_CONTACT
			if source_control.texture == sprite.texture and source_foot.is_equal_approx(foot.position):
				original = source_control
				break
		if original != null:
			legacy_matched += 1
			var kind := SkeletonEncounterLayeredRegion._legacy_kind(sprite.texture.resource_path)
			if not kind.is_empty():
				var before := (view.get("_blockers") as Array).size()
				view._add_prop_blocker(kind, original.position, original.size)
				var all_blockers := view.get("_blockers") as Array
				for index in range(before, all_blockers.size()):
					var world_rect := all_blockers[index] as Rect2
					var local_footprints := prop.get("footprints") as Array[Rect2]
					local_footprints.append(Rect2(world_rect.position - prop.position, world_rect.size))
					prop.set("footprints", local_footprints)
					blockers.append(world_rect)
		props.add_child(prop)
		prop.owner = map_root
		static_names[prop.name] = true
	var spawn := Marker2D.new()
	spawn.name = "Spawn"
	var legacy_spawn := Vector2(template["district_origin"][0] + template["player_spawn"][0], template["district_origin"][1] + template["player_spawn"][1])
	spawn.position = legacy_spawn + Vector2(12, 33)
	spawn.gizmo_extents = 18.0
	spawn.set_meta("anchor_kind", "player_spawn")
	spawn.set_meta("coordinate_system", "player_foot")
	spawn.set_meta("legacy_top_left_position", legacy_spawn)
	map_root.add_child(spawn)
	spawn.owner = map_root
	var anchors := Node2D.new()
	anchors.name = "ActionAnchors"
	map_root.add_child(anchors)
	anchors.owner = map_root
	var actions: Array = (template["actions"] as Array).duplicate(true)
	actions.append_array(template["wilderness_actions"] as Array)
	for action_v in actions:
		var action := action_v as Dictionary
		var marker := Marker2D.new()
		marker.name = String(action["id"])
		var position := Vector2(action["position"][0], action["position"][1])
		if String(action.get("space", "district")) != "region":
			position += Vector2(template["district_origin"][0], template["district_origin"][1])
		marker.position = position
		marker.gizmo_extents = 9.0
		marker.set_meta("action_id", String(action["id"]))
		marker.set_meta("label", String(action["label"]))
		anchors.add_child(marker)
		marker.owner = map_root
	var packed := PackedScene.new()
	var pack_err := packed.pack(map_root)
	if pack_err != OK:
		push_error("Could not pack map: %s" % pack_err)
		quit(1)
		return
	var map_err := ResourceSaver.save(packed, MAP_PATH)
	print("MAP_SAVE ", map_err, " props=", props.get_child_count(), " v1_objects=", descriptor["objects"].size(), " retained_legacy_visuals=", legacy_matched, " road_changed_pixels=", painted_cells, " spawn=", spawn.position, " anchors=", anchors.get_child_count(), " blocker_bases=", blockers.size())
	if map_err != OK:
		quit(1)
	else:
		map_root.free()
		view.queue_free()
		await process_frame
		quit()
