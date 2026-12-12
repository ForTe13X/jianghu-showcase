extends GutTest

const TOWN_SCENE := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")
const EXPECTED_BUILDINGS := [
	"qinghe.yunshang_cloth", "qinghe.huichun_clinic", "qinghe.east_teahouse",
	"qinghe.sihai_inn", "qinghe.post_station", "qinghe.six_doors",
	"qinghe.south_residence",
]
const EXPECTED_NPCS := [
	"npc.qinghe.liu_yunniang", "npc.qinghe.lin_wan", "npc.qinghe.a_he",
	"npc.qinghe.shen_shuoshu", "npc.qinghe.liang_sihai", "npc.qinghe.song_sao",
	"npc.qinghe.zhao_yicheng", "npc.qinghe.lu_qing",
]
const ASSET_HASHES := {
	"a_he_idle_walk_32x48.png": "9d60e1e5a343c5ab1b759c56d4792b2252ba16f65c44d1e2758152a82f3e111d",
	"ambient_roles_32x48.png": "dac300bd3fc452274d2e300ae6490703d4493ffac97bda94b2b471a1f65721a1",
	"chen_yu_idle_walk_32x48.png": "a3663b726bf88bbe2269b11200d00c443e84609465b8cdea39ed1e15bb367a60",
	"current_site_marker_16.png": "4eb1d045bdd52c23d0aeb6a950f683a7bf227410e51482d9033cd91671b838a0",
	"lin_wan_idle_walk_32x48.png": "b9fe74e9a4fffb1612c53ba429a65c2b6ce90438f2a63f7afd349291d7647d78",
	"lu_qing_idle_walk_32x48.png": "4623abed443342bfa832ca34f48f70fea5d0158a51eeeaaa5d37f85364340ed9",
	"qinghe_architecture_16.png": "70d82247c8f5a93bed9945ff7456bbf82ba0f18324b21a6097231f5b219c11e9",
	"qinghe_building_states.png": "dc589feee13f29a6517f652cf0bfa8daaecee7051f6f0fe3a99df0cdc35334b1",
	"qinghe_props_signage_32.png": "275d8dc7da6b308021f99f1a8ea43831702d4ee815aa1c9db6ee6238dfaea0ff",
	"qinghe_scene_collision_640x360.png": "54826de8107f0a08122503854e97812b576142637a909b6e0d8d520deed7d3da",
	"qinghe_scene_occlusion_640x360.png": "065afd354ef7d177a9eb1ee3c125aabbbacc397efd1174a19ad9c7b49948622c",
	"qinghe_terrain_16.png": "7e4dd7f22906e68bdad778306076fdd621203fcbf0d343bc03315f7e119d8725",
	"sparring_rival_idle_walk_32x48.png": "fec2aa3887c32e8b8e410301ea31690175ae7ab9eb57ae97d69fc5ad0b09be6c",
}

var _town: SkeletonQingheTownScreen


func before_each() -> void:
	_town = TOWN_SCENE.instantiate()
	var state := SkeletonGameState.new_game(8080)
	# Geometry coverage needs all eight authored anchors; the canonical day is explicitly odd.
	state["current_day"] = 1
	_town.enter({
		"state": state,
		"location_projection": SkeletonMain.town_location_projection(state),
		"consumables": [],
	})
	add_child_autofree(_town)


func _reset_exterior() -> void:
	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.set("_transition", "none")
	_town.call("_sync_location_projection")


func _activate_site_action() -> void:
	(_town.get("_site_action") as Button).pressed.emit()


func _flood(site_id: String, floor_id: String, start: Vector2i) -> Dictionary:
	var visited := {}
	var pending: Array[Vector2i] = [start]
	while not pending.is_empty():
		var cell: Vector2i = pending.pop_front()
		if visited.has(cell) or QingheTownLayout.is_solid(cell, site_id, floor_id):
			continue
		visited[cell] = true
		for direction in [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]:
			pending.append(cell + direction)
	return visited


func test_closed_authored_counts_and_two_floor_set_are_exact() -> void:
	assert_eq(QingheTownLayout.BUILDINGS.size(), 7)
	assert_eq(QingheTownLayout.NPCS.size(), 8)
	var building_ids := []
	var two_floor_ids := []
	for entry in QingheTownLayout.BUILDINGS:
		building_ids.append(String(entry["id"]))
		if entry["floors"].size() == 2:
			two_floor_ids.append(String(entry["id"]))
	assert_eq(building_ids, EXPECTED_BUILDINGS)
	assert_eq(two_floor_ids, ["qinghe.yunshang_cloth", "qinghe.sihai_inn"])
	var npc_ids := []
	for npc in QingheTownLayout.NPCS:
		npc_ids.append(String(npc["id"]))
	assert_eq(npc_ids, EXPECTED_NPCS)


## 视觉/密度：六家可进的铺子之间原本是大片空草地。现在空地上建满了不可进入的街区
## （两排铺面、铁匠铺、酒肆、学塾、带门楼的大宅、挤在大铺之间的窄面店、背巷民居），
## **每一张房屋美术的像素尺寸就是它的格子占地**（渲染按 16px/格 画进 `solid`），
## 所以尺寸不是 16 的倍数会被悄悄拉伸——这一条守着那个等式。
func test_street_fabric_is_built_out_and_every_house_art_matches_its_footprint() -> void:
	var houses: Array[Dictionary] = []
	for item in QingheTownLayout.EXTERIOR_SCENERY:
		if String(item["kind"]) == "house":
			houses.append(item)
	assert_gte(houses.size(), 11, "空地上应有成片街区，而不是三两栋点缀")
	var arts := {}
	for item in houses:
		var art := String(item["art"])
		arts[art] = true
		var texture: Texture2D = QingheTownArt.HOUSE_ART[art.trim_suffix("_mirror")]
		var solid := item["solid"] as Rect2i
		assert_eq(texture.get_size(),
			Vector2(solid.size.x * QingheTownLayout.CELL_SIZE, solid.size.y * QingheTownLayout.CELL_SIZE),
			"%s 的美术尺寸必须等于占地 x16，否则会被拉伸" % art)
	assert_gte(arts.size(), 9, "同一张房子反复贴会读成复制粘贴的镇子")
	# 街上的人也要多到不像四张脸循环：行人只有表现，没有交互锚点。
	assert_gte(QingheTownLayout.EXTERIOR_AMBIENT.size(), 18)
	for item in QingheTownLayout.EXTERIOR_AMBIENT:
		var cell := item["cell"] as Vector2i
		assert_true(QingheTownLayout.is_road(cell), "行人必须站在真正的路面上 %s" % cell)
		assert_false(QingheTownLayout.is_exterior_solid(cell), "行人不得站进墙里 %s" % cell)


func test_admitted_exterior_grid_counts_overlap_and_reachability_are_exact() -> void:
	assert_eq(QingheTownLayout.GRID_SIZE, Vector2i(160, 112))
	assert_eq(QingheTownLayout.CELL_SIZE, 16)
	assert_eq(QingheTownLayout.MAP_SIZE, Vector2(2560, 1792))
	assert_ne(QingheTownLayout.MAP_SIZE, Vector2(640, 360),
		"the former whole-town native viewport is a negative control")
	var solid := 0
	var footprint_area := 0
	for y in QingheTownLayout.GRID_SIZE.y:
		for x in QingheTownLayout.GRID_SIZE.x:
			if QingheTownLayout.is_exterior_solid(Vector2i(x, y)):
				solid += 1
	for i in QingheTownLayout.BUILDINGS.size():
		var left := QingheTownLayout.footprint(QingheTownLayout.BUILDINGS[i])
		footprint_area += left.size.x * left.size.y
		for j in range(i + 1, QingheTownLayout.BUILDINGS.size()):
			var right := QingheTownLayout.footprint(QingheTownLayout.BUILDINGS[j])
			assert_false(left.intersects(right), "%s overlaps %s" % [
				QingheTownLayout.BUILDINGS[i]["id"], QingheTownLayout.BUILDINGS[j]["id"]])
	assert_eq(footprint_area, 1396)
	assert_eq(solid, 6987)
	assert_eq(QingheTownLayout.GRID_SIZE.x * QingheTownLayout.GRID_SIZE.y - solid, 10933)
	var reachable := _flood(QingheTownLayout.SITE_STREET, QingheTownLayout.FLOOR_EXTERIOR,
		QingheTownLayout.EXTERIOR_SPAWN_CELL)
	assert_eq(reachable.size(), 10933)
	for entry in QingheTownLayout.BUILDINGS:
		assert_true(reachable.has(entry["door_cell"]), String(entry["id"]))
	assert_true(reachable.has(QingheTownLayout.JUNCTION_CELL))
	assert_true(reachable.has(QingheTownLayout.RIVAL_CELL))
	for y in QingheTownLayout.GRID_SIZE.y:
		for x in QingheTownLayout.GRID_SIZE.x:
			var cell := Vector2i(x, y)
			if QingheTownLayout.is_road(cell):
				assert_false(QingheTownLayout.is_exterior_solid(cell), "road conflict at %s" % cell)


func test_all_nine_admitted_interior_planes_have_exact_flood_counts_and_anchors() -> void:
	var actual_counts := []
	var second_floor_sites := []
	for entry in QingheTownLayout.BUILDINGS:
		for floor_id in entry["floors"]:
			var origin: Vector2i = entry["door_cell"] if floor_id == QingheTownLayout.FLOOR_1 \
				else entry["stair_cell"]
			var reachable := _flood(String(entry["id"]), String(floor_id), origin)
			actual_counts.append(reachable.size())
			assert_eq(reachable.size(), int(entry["expected_reachable"][floor_id]),
				"%s %s" % [entry["id"], floor_id])
			assert_false(QingheTownLayout.is_interior_solid(entry, floor_id, origin))
			if floor_id == QingheTownLayout.FLOOR_2:
				second_floor_sites.append(String(entry["id"]))
				assert_eq(origin, entry["stair_cell"], "paired stairs use the same cell")
			if entry.has("stair_cell"):
				assert_false(QingheTownLayout.is_interior_solid(entry, floor_id, entry["stair_cell"]))
				assert_true(reachable.has(entry["stair_cell"]))
			for npc in QingheTownLayout.visible_npcs(String(entry["id"]), String(floor_id)):
				assert_false(QingheTownLayout.is_interior_solid(entry, floor_id, npc["cell"]), npc["id"])
				assert_true(reachable.has(npc["cell"]), npc["id"])
	assert_eq(actual_counts, [108, 117, 113, 145, 145, 152, 135, 159, 87])
	assert_eq(second_floor_sites, ["qinghe.yunshang_cloth", "qinghe.sihai_inn"])
	assert_eq(QingheTownLayout.building("qinghe.yunshang_cloth")["stair_cell"], Vector2i(19, 7))
	assert_eq(QingheTownLayout.building("qinghe.sihai_inn")["stair_cell"], Vector2i(23, 48))


func test_all_six_legacy_service_doors_named_anchors_and_exits_are_reachable() -> void:
	var visited := 0
	for entry in QingheTownLayout.BUILDINGS:
		if entry["id"] == QingheTownLayout.SOUTH_RESIDENCE_ID:
			continue
		visited += 1
		_reset_exterior()
		_town.set("_player", QingheTownLayout.exterior_door_zone(entry).get_center())
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "door_in", String(entry["id"]))
		_activate_site_action()
		assert_eq(String(_town.get("_site_id")), String(entry["id"]))
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_1)
		var projection := _town.location_projection()
		assert_eq(String(projection["transition"]), "door_in")
		assert_eq(String(projection["site_id"]), String(entry["id"]))
		assert_true(String((_town.get("_location") as Label).text).contains(
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT[entry["name_key"]])))
		var residents := QingheTownLayout.visible_npcs(String(entry["id"]), QingheTownLayout.FLOOR_1)
		assert_gt(residents.size(), 0, String(entry["id"]))
		_town.set("_player", QingheTownLayout.npc_position(residents[0]))
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "talk", String(entry["id"]))
		assert_eq(String(_town.get("_near_actor_id")), String(residents[0]["id"]))
		_town.set("_player", QingheTownLayout.interior_exit_zone(entry).get_center())
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "door_out", String(entry["id"]))
		_activate_site_action()
		assert_eq(String(_town.get("_site_id")), QingheTownLayout.SITE_STREET)
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR)

	assert_eq(visited, 6, "all historical service interiors retain their named anchors")


func test_new_residence_door_all_four_committed_home_poses_and_exit_are_reachable() -> void:
	var fresh := SkeletonGameState.new_hex_game(8080)
	_town.set_context({"state": fresh,
		"location_projection": SkeletonMain.town_location_projection(fresh), "consumables": []})
	var residence := QingheTownLayout.building(QingheTownLayout.SOUTH_RESIDENCE_ID)
	assert_eq(QingheTownLayout.visible_npcs(residence["id"], QingheTownLayout.FLOOR_1), [],
		"canonical homes do not create duplicate static legacy residents")
	_reset_exterior()
	_town.set("_player", QingheTownLayout.exterior_door_zone(residence).get_center())
	_town.call("_update_actions")
	assert_eq(String(_town.get("_near_kind")), "door_in")
	_activate_site_action()
	assert_eq(String(_town.get("_site_id")), QingheTownLayout.SOUTH_RESIDENCE_ID)
	assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_1)
	var residents: Array = _town.call("_visible_npcs")
	assert_eq(residents.size(), 4)
	var ids: Array = []
	var reachable := _flood(residence["id"], QingheTownLayout.FLOOR_1, residence["door_cell"])
	for resident: Dictionary in residents:
		ids.append(resident["id"])
		assert_true(reachable.has(resident["cell"]), resident["id"])
		_town.set("_player", QingheTownLayout.npc_position(resident))
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "talk")
		assert_eq(String(_town.get("_near_actor_id")), String(resident["id"]))
	ids.sort()
	assert_eq(ids, ["npc.qinghe.a_he", "npc.qinghe.lin_wan", "npc.qinghe.lu_qing", "npc.qinghe.shen_shuoshu"],
		"all four source identities appear once at their canonical homes")
	_town.set("_player", QingheTownLayout.interior_exit_zone(residence).get_center())
	_town.call("_update_actions")
	assert_eq(String(_town.get("_near_kind")), "door_out")
	_activate_site_action()
	assert_eq(String(_town.get("_site_id")), QingheTownLayout.SITE_STREET)
	assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR)


func test_both_stairs_round_trip_on_same_footprint_and_change_header_cutaway() -> void:
	for site_id in ["qinghe.yunshang_cloth", "qinghe.sihai_inn"]:
		var entry := QingheTownLayout.building(site_id)
		_town.call("_enter_building", entry)
		var stair := QingheTownLayout.stair_zone(entry)
		_town.set("_player", stair.get_center())
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "stairs_up")
		_activate_site_action()
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_2)
		assert_eq(String(_town.location_projection()["transition"]), "stairs_up")
		assert_true(String((_town.get("_location") as Label).text).contains(
			SkeletonBattleLog.QINGHE_TOWN_TEXT["floor_two"]))
		assert_eq(QingheTownLayout.visible_npcs(site_id, QingheTownLayout.FLOOR_2).size(), 0)
		_town.set("_player", stair.get_center())
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "stairs_down")
		_activate_site_action()
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_1)
		assert_eq(String(_town.location_projection()["transition"]), "stairs_down")


func test_each_of_the_exact_eight_named_projections_can_be_the_nearest_focus() -> void:
	for npc in QingheTownLayout.NPCS:
		_town.call("_enter_building", QingheTownLayout.building(npc["site_id"]))
		_town.set("_player", QingheTownLayout.npc_position(npc))
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "talk", String(npc["id"]))
		assert_eq(String(_town.get("_near_actor_id")), String(npc["id"]))


func test_collision_and_focus_use_the_same_current_floor() -> void:
	var entry := QingheTownLayout.building("qinghe.sihai_inn")
	_town.call("_enter_building", entry)
	var wall: Rect2 = QingheTownLayout.interior_walls(entry)[0]
	assert_true(bool(_town.call("_hits_wall", wall.get_center())))
	var before := Vector2(_town.get("_player"))
	assert_false(bool(_town.call("_try_move", wall.get_center() - before)))
	assert_eq(Vector2(_town.get("_player")), before)
	_town.call("_change_floor", QingheTownLayout.FLOOR_2)
	var floor_one_npc: Dictionary = QingheTownLayout.visible_npcs(entry["id"], QingheTownLayout.FLOOR_1)[0]
	_town.set("_player", QingheTownLayout.npc_position(floor_one_npc))
	_town.call("_update_actions")
	assert_ne(String(_town.get("_near_kind")), "talk", "off-floor NPC focus must be impossible")
	assert_true(String(_town.get("_near_actor_id")).is_empty())
	var yun := QingheTownLayout.building("qinghe.yunshang_cloth")
	_town.call("_enter_building", yun)
	var floor_one_partition := QingheTownLayout.cell_center(Vector2i(15, 6))
	var floor_two_partition := QingheTownLayout.cell_center(Vector2i(13, 10))
	assert_true(bool(_town.call("_hits_wall", floor_one_partition)))
	assert_false(bool(_town.call("_hits_wall", floor_two_partition)))
	_town.call("_change_floor", QingheTownLayout.FLOOR_2)
	assert_false(bool(_town.call("_hits_wall", floor_one_partition)))
	assert_true(bool(_town.call("_hits_wall", floor_two_partition)))
	assert_eq(QingheTownLayout.visible_npcs("qinghe.yunshang_cloth", QingheTownLayout.FLOOR_2), [])


func test_exterior_walls_block_but_authored_door_gap_is_open() -> void:
	for entry in QingheTownLayout.BUILDINGS:
		_reset_exterior()
		assert_true(bool(_town.call("_hits_wall", QingheTownLayout.building_rect(entry).position + Vector2(8, 8))))
		assert_false(bool(_town.call("_hits_wall", QingheTownLayout.exterior_door_zone(entry).get_center())))


func test_header_always_carries_tile_site_floor_and_bad_tile_disables_transitions() -> void:
	var header := String((_town.get("_location") as Label).text)
	assert_true(header.contains(SkeletonBattleLog.QINGHE_TOWN_TEXT["tile_qinghe_name"]))
	assert_true(header.contains(SkeletonBattleLog.QINGHE_TOWN_TEXT["site_street"]))
	assert_true(header.contains(SkeletonBattleLog.QINGHE_TOWN_TEXT["floor_exterior"]))
	var bad_state := SkeletonGameState.new_game(8080)
	bad_state["player_tile"] = "tile.qinghe.bamboo_road"
	_town.set_context({"state": bad_state, "consumables": []})
	var entry := QingheTownLayout.BUILDINGS[0]
	_town.set("_player", QingheTownLayout.exterior_door_zone(entry).get_center())
	_town.call("_update_actions")
	assert_false(bool(_town.call("_projection_allowed")))
	assert_ne(String(_town.get("_near_kind")), "door_in")


func test_cold_reload_resets_only_transient_projection() -> void:
	var state: Dictionary = (_town.get("_context") as Dictionary)["state"]
	var before := StateHash.of(state)
	_town.call("_enter_building", QingheTownLayout.building("qinghe.sihai_inn"))
	_town.call("_change_floor", QingheTownLayout.FLOOR_2)
	assert_eq(StateHash.of((_town.get("_context") as Dictionary)["state"]), before)
	var cold: SkeletonQingheTownScreen = TOWN_SCENE.instantiate()
	cold.enter({"state": state.duplicate(true),
		"location_projection": SkeletonMain.town_location_projection(state), "consumables": []})
	add_child_autofree(cold)
	assert_eq(String(cold.get("_site_id")), QingheTownLayout.SITE_STREET)
	assert_eq(String(cold.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR)
	assert_eq(StateHash.of((cold.get("_context") as Dictionary)["state"]), before)


func test_runtime_assets_are_exact_sealed_allowlist_and_lossless_imports() -> void:
	var base := "res://labs/skeleton_lab/assets/qinghe_town/dense/"
	for filename in ASSET_HASHES:
		var path := base + String(filename)
		assert_true(FileAccess.file_exists(path), path)
		assert_eq(FileAccess.get_sha256(path), String(ASSET_HASHES[filename]), path)
		var texture := load(path) as Texture2D
		assert_not_null(texture, "Godot import must load at original size: %s" % path)
		if texture != null:
			assert_true(texture.get_width() in [16, 128, 192, 512, 640, 672], path)
			assert_true(texture.get_height() in [16, 192, 216, 256, 360], path)
		var import_text := FileAccess.get_file_as_string(path + ".import")
		assert_true(import_text.contains("compress/mode=0"), path)
		assert_true(import_text.contains("mipmaps/generate=false"), path)
	assert_eq(ASSET_HASHES.size(), 13)


func test_v3_ground_detail_atlas_is_transparent_complete_and_admitted() -> void:
	var path := "res://labs/skeleton_lab/assets/qinghe_town_v3/ground_details_64.png"
	assert_eq(FileAccess.get_sha256(path),
		"90942b01ed94befcc74d8bcaad6e44daee8e21f3e4f3b951cea8eb8c2bfbe13b")
	assert_eq(QingheTownArt.GROUND_DETAILS.get_size(), Vector2(64, 64))
	var image := QingheTownArt.GROUND_DETAILS.get_image()
	for quadrant_y in 2:
		for quadrant_x in 2:
			var opaque_pixels := 0
			for y in range(quadrant_y * 32, quadrant_y * 32 + 32):
				for x in range(quadrant_x * 32, quadrant_x * 32 + 32):
					if image.get_pixel(x, y).a > 0.05:
						opaque_pixels += 1
			assert_gt(opaque_pixels, 24, "each admitted decal quadrant must contain visible art")
	assert_eq(QingheTownArt.ground_texture().get_size(), QingheTownLayout.MAP_SIZE)


func test_layout_has_no_generator_rng_or_living_town_dependency() -> void:
	var source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd").to_lower()
	for forbidden in ["randf(", "randi(", "shuffle(", "generator", "_generate_", "living-town",
			"living_town", "localmapspec", "astar", "caravan", "extraction"]:
		assert_false(source.contains(forbidden), forbidden)


func test_sihai_second_floor_rest_zone_is_the_existing_reachable_furnishing() -> void:
	var inn := QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID)
	var zone := QingheTownLayout.sihai_inn_rest_zone()
	assert_eq(zone, Rect2(QingheTownLayout.building_rect(inn).position + Vector2(4, 15), Vector2(64, 64)))
	var center_cell := Vector2i(zone.get_center() / QingheTownLayout.CELL_SIZE)
	assert_false(QingheTownLayout.is_solid(center_cell, inn["id"], QingheTownLayout.FLOOR_2))
	assert_true(_flood(inn["id"], QingheTownLayout.FLOOR_2, inn["stair_cell"]).has(center_cell))
