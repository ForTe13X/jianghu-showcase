extends GutTest

const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")

func test_bamboo_layout_is_editor_visible_and_composed_from_instances() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child_autofree(map)
	await get_tree().process_frame
	var terrain := map.get_node("Terrain") as TileMapLayer
	assert_not_null(terrain.tile_set)
	assert_eq(terrain.tile_set.tile_size, Vector2i(32, 32))
	assert_eq(terrain.get_used_cells().size(), 64 * 36)
	assert_not_null((map.get_node("CurvedRoadDetail") as Sprite2D).texture)
	assert_not_null(map.get_node("BambooDistrictLandmark"))
	var spawn := map.get_node("Spawn") as Marker2D
	assert_eq(spawn.position, Vector2(978, 691))
	assert_eq(spawn.get_meta("legacy_top_left_position"), Vector2(966, 658))
	assert_eq(map.get_node("DistrictBlockers").get_child_count(), 5)
	var props := map.get_node("Props")
	assert_eq(props.get_child_count(), 60)
	var northwest_culms := props.get_node("northwest_culms_variant") as SkeletonWorldProp
	assert_eq(northwest_culms.position, Vector2(160, 288))
	assert_eq(northwest_culms.texture.resource_path,
		"res://labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_culms_nw_v38.png")
	assert_eq(northwest_culms.texture.get_size(), Vector2(160, 192),
		"PixelLab foliage stays at its authored native dimensions")
	assert_eq(northwest_culms.footprints, [Rect2(-34, -10, 68, 20)],
		"collision follows only the visible rooted base")
	var northwest_understory := props.get_node("northwest_understory_v40") as SkeletonWorldProp
	assert_eq(northwest_understory.position, Vector2(300, 220))
	assert_eq(northwest_understory.texture.resource_path,
		"res://labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_understory_nw_v40.png")
	assert_eq(northwest_understory.texture.get_size(), Vector2(64, 48),
		"PixelLab V40 remains a low native-size ground layer")
	assert_eq(northwest_understory.sprite_offset, Vector2(-32, -48))
	assert_eq(northwest_understory.footprints, [Rect2(-12, -4, 24, 8)],
		"V40 collision is limited to the narrow rooted base")
	assert_eq(northwest_understory.interaction_label, "",
		"scenic undergrowth adds no new gameplay action")
	var collision_count := 0
	for prop in props.get_children():
		if prop is SkeletonWorldProp:
			collision_count += (prop.get_node("Body") as StaticBody2D).get_child_count()
	assert_eq(collision_count, 37)
	assert_eq((props.get_node("Actor_采药人") as SkeletonPatrolActor).linked_action_id, "talk")
	assert_eq((props.get_node("Actor_林间哨探") as SkeletonPatrolActor).patrol_points.size(), 3)
	assert_eq((props.get_node("Actor_巡林劫匪") as SkeletonPatrolActor).linked_action_id, "wild_engage")
	var pavilion := props.get_node("stone_pavilion") as Node2D
	assert_eq(pavilion.get("interaction_label"), "察看石亭")
	var footprints := pavilion.get("footprints") as Array
	assert_eq(footprints.size(), 5)
	assert_eq((pavilion.get_node("Body") as StaticBody2D).get_child_count(), 5)
	assert_eq(map.get_node("ActionAnchors").get_child_count(), 9)
	var hidden_cache := map.get_node("ActionAnchors/hidden_cache") as SkeletonInteractionAnchor
	assert_eq(hidden_cache.action_id, "hidden_cache")
	assert_eq(hidden_cache.interaction_radius, 58.0)
	assert_eq(hidden_cache.get_node("InteractionArea").monitoring, false,
		"overlap areas remain a visual/editor aid; exact distance is the controller's authority")
	assert_eq((map.get_node("ActionAnchors/engage") as SkeletonInteractionAnchor).actor_name, "林间哨探")
	assert_eq(map.get_node("ActionAnchors").get_child_count(), 9,
		"the scenic prop does not invent a gameplay action or a second authority")
	var template := SkeletonEncounterTileCatalog.template_for("tile.qinghe.bamboo_road")
	var catalog_actions: Array = (template["actions"] as Array).duplicate(true)
	catalog_actions.append_array(template["wilderness_actions"] as Array)
	for anchor_node in map.get_node("ActionAnchors").get_children():
		var anchor := anchor_node as SkeletonInteractionAnchor
		var catalog_action: Dictionary
		for action_v in catalog_actions:
			var candidate := action_v as Dictionary
			if String(candidate.get("id", "")) == anchor.action_id:
				catalog_action = candidate
				break
		assert_false(catalog_action.is_empty(), "every placed action ID must exist in the Bamboo catalog")
		assert_eq(anchor.action_label, String(catalog_action.get("label", "")))
		assert_eq(anchor.action_kind, String(catalog_action.get("kind", "")))
		assert_eq(anchor.actor_name, String(catalog_action.get("actor_name", "")))
		var data_position := Vector2(float(catalog_action["position"][0]), float(catalog_action["position"][1]))
		if String(catalog_action.get("space", "district")) != "region":
			data_position += Vector2(680, 384)
		assert_eq(anchor.position, data_position)
	var catalog_actors: Array = (template["actors"] as Array).duplicate(true)
	catalog_actors.append_array(template["wilderness_actors"] as Array)
	for actor_node in props.get_children():
		if actor_node is not SkeletonPatrolActor:
			continue
		var actor := actor_node as SkeletonPatrolActor
		var catalog_actor: Dictionary
		for actor_v in catalog_actors:
			var candidate := actor_v as Dictionary
			if String(candidate.get("name", "")) == actor.actor_name:
				catalog_actor = candidate
				break
		assert_false(catalog_actor.is_empty(), "every patrol instance must bind to a catalog actor")
		assert_eq(actor.role, String(catalog_actor.get("role", "")))
		assert_eq(actor.patrol_speed, float(catalog_actor.get("speed", -1)))
		assert_eq(actor.awareness_radius, float(catalog_actor.get("awareness", -1)))
		var catalog_route: Array = catalog_actor.get("patrol", [])
		assert_eq(actor.patrol_points.size(), catalog_route.size())
		for index in catalog_route.size():
			var point_data: Array = catalog_route[index]
			var expected := Vector2(float(point_data[0]) + 16.0, float(point_data[1]) + 35.0)
			if String(catalog_actor.get("space", "district")) != "region":
				expected += Vector2(680, 384)
			assert_eq(actor.patrol_points[index], expected)


func test_northwest_culms_block_only_their_rooted_base_from_each_side() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child_autofree(map)
	for child in map.get_node("Props").get_children():
		if child is SkeletonPatrolActor:
			child.process_mode = Node.PROCESS_MODE_DISABLED
	var player := preload("res://labs/skeleton_lab/screens/encounter/components/player_actor.tscn").instantiate() as CharacterBody2D
	map.get_node("Props").add_child(player)
	await get_tree().physics_frame
	for fixture in [
		{"origin": Vector2(160, 242), "motion": Vector2(0, 60), "approach": "north"},
		{"origin": Vector2(160, 334), "motion": Vector2(0, -60), "approach": "south"},
		{"origin": Vector2(112, 288), "motion": Vector2(100, 0), "approach": "west"},
		{"origin": Vector2(208, 288), "motion": Vector2(-100, 0), "approach": "east"},
	]:
		player.set_spawn_or_restore_position(fixture["origin"])
		var collision := player.move_and_collide(fixture["motion"], true)
		assert_not_null(collision, "the rooted bamboo base blocks approach from " + fixture["approach"])


func test_v40_understory_blocks_only_its_rooted_base_from_each_side() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child_autofree(map)
	for child in map.get_node("Props").get_children():
		if child is SkeletonPatrolActor:
			child.process_mode = Node.PROCESS_MODE_DISABLED
	var player := preload("res://labs/skeleton_lab/screens/encounter/components/player_actor.tscn").instantiate() as CharacterBody2D
	map.get_node("Props").add_child(player)
	await get_tree().physics_frame
	for fixture in [
		{"origin": Vector2(300, 160), "motion": Vector2(0, 100), "approach": "north"},
		{"origin": Vector2(300, 280), "motion": Vector2(0, -100), "approach": "south"},
		{"origin": Vector2(270, 220), "motion": Vector2(80, 0), "approach": "west"},
		{"origin": Vector2(370, 220), "motion": Vector2(-80, 0), "approach": "east"},
	]:
		player.set_spawn_or_restore_position(fixture["origin"])
		var collision := player.move_and_collide(fixture["motion"], true)
		assert_not_null(collision,
			"V40 collision follows only its rooted base from the " + fixture["approach"] + " side")


func test_v47_southwest_bamboo_leaves_native_west_route_clear() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	add_child_autofree(map)
	for child in map.get_node("Props").get_children():
		if child is SkeletonPatrolActor:
			child.process_mode = Node.PROCESS_MODE_DISABLED
	var clump := map.get_node("Props/southwest_bamboo") as SkeletonWorldProp
	assert_eq(clump.texture.resource_path,
		"res://labs/skeleton_lab/assets/bamboo_pass_v1/bamboo_lateral_corridor_v47.png")
	assert_eq(clump.texture.get_size(), Vector2(160, 160))
	assert_eq(clump.position, Vector2(438, 641), "V47 retains the authored prop placement")
	assert_eq(clump.sprite_offset, Vector2(-88, -145))
	assert_eq(clump.footprints, [Rect2(-20, -21, 40, 28)],
		"the new texture does not change the rooted collision base")
	var corridor := clump.texture.get_image().get_region(Rect2i(122, 0, 22, 160))
	var corridor_clear := true
	for y in corridor.get_height():
		for x in corridor.get_width():
			if corridor.get_pixel(x, y).a > 0.0:
				corridor_clear = false
	assert_true(corridor_clear, "PixelLab V47 leaves the routed road band transparent")
	assert_eq(map.get_node("ActionAnchors").get_child_count(), 9,
		"the scenery revision preserves all existing action anchors")
	var player := preload("res://labs/skeleton_lab/screens/encounter/components/player_actor.tscn").instantiate() as CharacterBody2D
	map.get_node("Props").add_child(player)
	player.set_spawn_or_restore_position(Vector2(468, 527))
	await get_tree().physics_frame
	var collision := player.move_and_collide(Vector2(0, 120), true)
	assert_null(collision, "the existing x=480 branch stays walkable beside the clump")

