extends GutTest
## Domain source/topology checks. Local metadata is an authored composition
## dependency; these tests do not claim that a scene is mounted or human-tested.


func test_region_is_exact_radius_two_with_six_neighbors_and_42_edges() -> void:
	var tiles: Array = []
	var occupied: Dictionary = {}
	for tile_id: String in WorldQingheHexRegion.tile_ids():
		var tile := WorldTileState.from_dict(WorldQingheHexRegion.tile_definition(tile_id))
		assert_not_null(tile, tile_id)
		if tile == null:
			return
		tiles.append(tile)
		var q := int(tile.coords[0]) - 8
		var r := int(tile.coords[1]) - 8
		assert_true(maxi(maxi(absi(q), absi(r)), absi(q + r)) <= 2)
		occupied["%d,%d" % [q, r]] = true
	assert_eq(tiles.size(), 19)
	assert_eq(occupied.size(), 19)
	var grid := WorldGrid.from_tiles(tiles, WorldQingheHexRegion.TOPOLOGY_ID)
	assert_not_null(grid)
	assert_eq(grid.topology_id(), WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	assert_eq(grid.neighbors(8, 8).size(), 6)
	var directed_edges := 0
	for tile: WorldTileState in grid.all_tiles():
		var neighbors := grid.neighbors(int(tile.coords[0]), int(tile.coords[1]))
		directed_edges += neighbors.size()
		for neighbor: WorldTileState in neighbors:
			assert_true(grid.neighbors(int(neighbor.coords[0]), int(neighbor.coords[1])).has(tile),
				"every hex connection is reciprocal")
	assert_eq(directed_edges, 84, "19-cell radius-two region has 42 undirected connections")
	assert_eq((TravelResolver.quotes_from(grid, "tile.qinghe.town") as Dictionary).size(), 19)


func test_hex_neighbor_order_and_diagonal_are_explicit_without_changing_square_default() -> void:
	var tiles: Array = []
	for offset: Array in [[0, 0], [1, 0], [1, -1], [0, -1], [-1, 0], [-1, 1], [0, 1]]:
		tiles.append(WorldTileState.from_dict({"id": "tile.test.%d_%d" % [offset[0], offset[1]],
			"terrain": "plain", "coords": [8 + int(offset[0]), 8 + int(offset[1])]}))
	var hex := WorldGrid.from_tiles(tiles, WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1)
	var square := WorldGrid.from_tiles(tiles)
	var hex_ids: Array = []
	for tile: WorldTileState in hex.neighbors(8, 8):
		hex_ids.append(tile.id)
	assert_eq(hex_ids, ["tile.test.1_0", "tile.test.1_-1", "tile.test.0_-1",
		"tile.test.-1_0", "tile.test.-1_1", "tile.test.0_1"])
	assert_eq(square.topology_id(), WorldGrid.TOPOLOGY_SQUARE_4_V1)
	assert_eq(square.neighbors(8, 8).size(), 4)
	assert_eq(TravelResolver.quote(hex, "tile.test.0_0", "tile.test.1_-1")["path"],
		["tile.test.0_0", "tile.test.1_-1"])
	assert_eq(TravelResolver.quote(square, "tile.test.0_0", "tile.test.1_-1")["path"].size(), 3)
	assert_null(WorldGrid.from_tiles(tiles, "hex_unversioned"))
	assert_push_error("unknown topology")


func test_every_cell_has_three_scoped_locations_and_defensive_metadata() -> void:
	var location_ids: Dictionary = {}
	for tile_id: String in WorldQingheHexRegion.tile_ids():
		var map := WorldQingheHexRegion.local_map_definition(tile_id)
		assert_eq(map["tile_id"], tile_id)
		assert_eq(map["region_id"], WorldQingheHexRegion.REGION_ID)
		assert_eq(map["world_size"], [3072, 2048])
		assert_eq(map["locations"].size(), 3)
		for location: Dictionary in map["locations"]:
			assert_false(location_ids.has(location["id"]))
			location_ids[location["id"]] = true
			assert_false(String(location["display_name"]).is_empty())
			assert_true(Rect2i(0, 0, 3072, 2048).has_point(
				Vector2i(location["anchor"][0], location["anchor"][1])))
		map["locations"][0]["anchor"][0] = -100
		assert_eq(WorldQingheHexRegion.local_map_definition(tile_id)["locations"][0]["anchor"][0], 640)
	assert_eq(location_ids.size(), 57)
	assert_eq(WorldQingheHexRegion.local_map_definition("tile.qinghe.unknown"), {})
	assert_eq(WorldQingheHexRegion.tile_definition("tile.qinghe.unknown"), {})


func test_existing_encounters_remain_source_backed_and_new_cells_do_not_clone_legacy_battles() -> void:
	for tile_id: String in WorldQingheHexRegion.tile_ids():
		var raw := WorldQingheHexRegion.tile_definition(tile_id)
		assert_not_null(WorldTileState.from_dict(raw), tile_id)
		for trigger_id: String in raw["encounter_tables"]:
			var path := "res://labs/world_tile_lab/data/encounter_triggers/" + trigger_id.get_slice(".", 2) + ".json"
			var trigger := WorldEncounterTrigger.from_json_string(FileAccess.get_file_as_string(path))
			assert_not_null(trigger, trigger_id)
			if trigger != null:
				assert_true(trigger.is_wired())
		for loot_id: String in raw["loot_tables"]:
			var path := "res://labs/loot_lab/data/loot/" + loot_id.get_slice(".", 2) + ".json"
			assert_true(FileAccess.file_exists(path), loot_id)
		if tile_id != "tile.qinghe.mass_grave":
			assert_false((raw["encounter_tables"] as Array).has("enc.qinghe.grave_robbers"),
				"D01 ordinary source remains location pinned")
		if not WorldQingheHexRegion.LEGACY_TILE_IDS.has(tile_id):
			assert_eq(raw["encounter_tables"], [], "new cells await actual realtime sources")
			assert_eq(raw["bandit_activity"], 0, "no fabricated new automatic combat threat")
	assert_eq(WorldQingheHexRegion.tile_definition("tile.qinghe.blackwind_foothill")["bandit_activity"], 6500,
		"fresh hex profile explicitly removes mandatory combat from the now-connected cell")
