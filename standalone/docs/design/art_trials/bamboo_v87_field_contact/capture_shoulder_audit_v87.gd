extends "res://docs/design/art_trials/bamboo_v87_field_contact/capture_all_routes_v87.gd"
## Live physics sampling of V87, using the same placements as the V86 baseline.

const OUT_JSON := "res://docs/design/art_trials/bamboo_v87_field_contact/shoulder_audit_v87.json"
const OUT_EAST := "res://docs/design/art_trials/bamboo_v87_field_contact/east_shoulder_pose_v87.png"
const ROUTE_NAMES := ["north_to_district", "district_hub", "district_to_south", "west_exploration_branch", "east_exploration_branch"]
const OFFSETS := [-36, -24, -12, 0, 12, 24, 36]
const ACTION_IDS := ["engage", "explore", "field_forage", "forage", "hidden_cache", "talk", "trail_clue", "wild_engage", "wild_forage"]


func _run() -> void:
	await get_tree().process_frame
	_main.call("_on_new_game_requested")
	_main._state["player_tile"] = BAMBOO_TILE
	if not SkeletonGameState.is_valid(_main._state):
		_fail("V87 staged Bamboo state is invalid")
		return
	_main.call("_persist")
	_main.call("_goto_world")
	await get_tree().process_frame
	var world := _main.current_screen() as SkeletonWorldScreen
	if world == null:
		_fail("V87 Main did not open World")
		return
	world.encounter_enter_requested.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var encounter := _main.current_screen() as SkeletonEncounterTileScreen
	_native = encounter.get("_native_view") as SkeletonBambooMovementPreview
	if _native == null or _native.biome_profile() != "bamboo_pass" or not _install_candidate():
		_fail("V87 did not mount the complete candidate")
		return
	await get_tree().physics_frame
	await get_tree().physics_frame
	var before_hash := StateHash.of(_main._state)
	var before_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var map := _native.get_node("BambooPass") as Node2D
	var field := map.get_node("Props/_TextureRect_10") as SkeletonWorldProp
	if field == null or field.position.distance_to(Vector2(1774, 494.56)) > 0.1:
		_fail("V87 field is not at the approved trial position")
		return
	var anchor_ids: Array[String] = []
	for anchor: Node in map.get_node("ActionAnchors").get_children():
		anchor_ids.append(String(anchor.name))
	anchor_ids.sort()
	if anchor_ids != ACTION_IDS:
		_fail("V87 action-anchor inventory differs from all nine live Bamboo actions: %s" % anchor_ids)
		return
	var player := map.get_node("Props/PlayerActor") as CharacterBody2D
	var player_shape := player.get_node("FeetCollider") as CollisionShape2D
	if not (player_shape.shape is RectangleShape2D) or (player_shape.shape as RectangleShape2D).size != Vector2(12, 6):
		_fail("V87 player feet shape differs from expected 12x6 rectangle")
		return
	var routes := _load_routes()
	if routes.is_empty():
		_fail("V87 route data is empty")
		return
	var rows: Array[Dictionary] = []
	var summaries: Array[Dictionary] = []
	var space := player.get_world_2d().direct_space_state
	for route_name: String in ROUTE_NAMES:
		var baked := _make_curve(routes[route_name]).get_baked_points()
		var counts := {}
		for offset: int in OFFSETS:
			counts[str(offset)] = {"tested": 0, "blocked": 0, "colliders": {}}
		for index in range(0, baked.size(), SAMPLE_STRIDE):
			var center := baked[index]
			var tangent := baked[mini(index + 3, baked.size() - 1)] - baked[maxi(index - 3, 0)]
			if tangent.length_squared() < 0.0001:
				continue
			var normal := tangent.orthogonal().normalized()
			for offset: int in OFFSETS:
				var point := center + normal * float(offset)
				if point.x < 7 or point.x > 2041 or point.y < 7 or point.y > 1145:
					continue
				var query := PhysicsShapeQueryParameters2D.new()
				query.shape = player_shape.shape
				query.transform = Transform2D(0.0, point + player_shape.position)
				query.collision_mask = player.collision_mask
				query.collide_with_bodies = true
				query.collide_with_areas = false
				query.exclude = [player.get_rid()]
				var hits := space.intersect_shape(query, 16)
				var names: Array[String] = []
				for hit: Dictionary in hits:
					var collider := hit["collider"] as Node
					var collider_path := str(collider.get_path()) if collider != null else "<unknown>"
					names.append(collider_path)
					var by_collider: Dictionary = counts[str(offset)]["colliders"]
					by_collider[collider_path] = int(by_collider.get(collider_path, 0)) + 1
				counts[str(offset)]["tested"] += 1
				if not names.is_empty():
					counts[str(offset)]["blocked"] += 1
				rows.append({"route": route_name, "curve_index": index, "offset_px": offset,
					"center": [snappedf(center.x, 0.01), snappedf(center.y, 0.01)],
					"foot": [snappedf(point.x, 0.01), snappedf(point.y, 0.01)],
					"blocked": not names.is_empty(), "colliders": names})
		summaries.append({"route": route_name, "samples": baked.size(), "offsets": counts})
	var forest := _forest_inventory(map)
	var after_hash := StateHash.of(_main._state)
	var after_rng := (_main.call("_get_world_rng") as RngService).snapshot_cursors()
	var east_hits := 0
	var other_hits := 0
	var center_hits := 0
	for row: Dictionary in rows:
		if not bool(row["blocked"]):
			continue
		if int(row["offset_px"]) == 0:
			center_hits += 1
		if String(row["route"]) == "east_exploration_branch":
			east_hits += 1
		else:
			other_hits += 1
	var result := {"candidate": "V87 assembled through Main", "sample_stride_baked_points": SAMPLE_STRIDE,
		"curve_bake_interval_px": 3, "offsets_px": OFFSETS, "player_shape_px": [12, 6],
		"collision_mask": player.collision_mask, "summaries": summaries, "rows": rows,
		"field_position": [field.position.x, field.position.y], "action_anchor_ids": anchor_ids,
		"east_hits": east_hits, "other_hits": other_hits, "center_hits": center_hits,
		"forest_inventory": forest, "canonical_state_unchanged": before_hash == after_hash,
		"world_rng_unchanged": before_rng == after_rng}
	var output := FileAccess.open(OUT_JSON, FileAccess.WRITE)
	if output == null:
		_fail("V87 could not write JSON evidence")
		return
	output.store_string(JSON.stringify(result, "  "))
	output.close()
	print("V87 shoulder physics audit: ", rows.size(), " foot-placement queries; state unchanged=", before_hash == after_hash, "; RNG unchanged=", before_rng == after_rng)
	for summary: Dictionary in summaries:
		print("V87 ", summary["route"], " blocked by offset: ", _count_line(summary["offsets"]))
	print("V87 forest inventory: ", forest)
	if before_hash != after_hash or before_rng != after_rng:
		_fail("V87 diagnostic changed canonical state or world RNG")
		return
	if east_hits != 0 or center_hits != 0 or other_hits > 3:
		_fail("V87 road clearance regressed: east=%d, center=%d, other=%d" % [east_hits, center_hits, other_hits])
		return
	player.set_spawn_or_restore_position(Vector2(1732.92, 498.61))
	await get_tree().process_frame
	await get_tree().process_frame
	await RenderingServer.frame_post_draw
	if get_viewport().get_texture().get_image().save_png(OUT_EAST) != OK:
		_fail("V87 east shoulder pose screenshot failed")
		return
	print("V87 presentation-only east shoulder pose: ", player.global_position)
	get_tree().quit()


func _count_line(offsets: Dictionary) -> String:
	var parts: Array[String] = []
	for offset: int in OFFSETS:
		var item: Dictionary = offsets[str(offset)]
		parts.append("%d=%d/%d" % [offset, item["blocked"], item["tested"]])
	return ", ".join(parts)


func _forest_inventory(node: Node) -> Dictionary:
	var result := {"trunk_bodies": 0, "canopy_sprites": 0, "canopy_z_indices": {}, "trunk_paths": []}
	_walk_forest(node, result)
	return result


func _walk_forest(node: Node, result: Dictionary) -> void:
	if node is StaticBody2D and node.name == "TrunkFootprint":
		result["trunk_bodies"] += 1
		result["trunk_paths"].append(str(node.get_path()))
	if node is Sprite2D and node.name == "CanopyMass":
		result["canopy_sprites"] += 1
		var key := str((node as Sprite2D).z_index)
		result["canopy_z_indices"][key] = int(result["canopy_z_indices"].get(key, 0)) + 1
	for child: Node in node.get_children():
		_walk_forest(child, result)


