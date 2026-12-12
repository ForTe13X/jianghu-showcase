extends GutTest
## Source-only checks. The RT parser comparison uses retained trial definitions
## solely as a test carrier; it does not create a world character/build/reward.

const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const CanonicalHash = preload("res://core/state_hash.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Ruleset = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")


func test_closed_source_has_substantial_floor_and_independent_identity() -> void:
	var loaded := Geometry.load_geometry()
	assert_true(loaded["ok"])
	var source: Dictionary = loaded["geometry"]
	assert_true(Geometry.validate_geometry(source))
	assert_eq([source["width"], source["height"]], [24, 18])
	assert_eq(loaded["geometry_id"], "geometry.qinghe.escort_ledger_v1")
	assert_eq(loaded["geometry_hash"], CanonicalHash.of(source))
	assert_eq(loaded["geometry_hash"], Geometry.geometry_hash())
	assert_eq(source["tile_id"], "tile.qinghe.abandoned_escort")
	assert_false(source.has("units"), "geometry never initializes actors or build entitlements")
	assert_false(source.has("objective"), "geometry never authorizes an outcome")
	assert_false(source.has("rewards"), "a desk is not a loot transaction")
	for cell: Array in source["actor_anchors"].values():
		assert_true(Geometry.is_passable(cell), "authored source slots need real standing floor")
	assert_eq(Geometry.standing_height(source["actor_anchors"]["saber"]), 0)
	assert_eq(Geometry.standing_height(source["actor_anchors"]["crossbow"]), 1)


func test_entry_reaches_every_ordinary_floor_without_lightness() -> void:
	var reached := _distances([11, 16])
	var walkable_count := 0
	for y in range(18):
		for x in range(24):
			var cell := [x, y]
			if Geometry.is_passable(cell):
				walkable_count += 1
				assert_true(reached.has(_key(cell)), "ordinary access to %s" % [cell])
	assert_eq(walkable_count, 322)
	assert_eq(reached.size(), walkable_count)
	for x in range(24):
		assert_false(Geometry.is_passable([x, 0]))
		assert_eq(Geometry.is_passable([x, 17]), x in [11, 12], "only authored south exits open")
	for cell: Array in Geometry.entry_cells() + Geometry.exit_cells():
		assert_true(reached.has(_key(cell)))
		assert_eq(Geometry.standing_height(cell), 0)
	assert_eq(Geometry.cardinal_neighbors([12, 16]), [[12, 15], [13, 16], [12, 17], [11, 16]],
		"stable cardinal order supports deterministic path tie breaking")


func test_both_stair_approaches_are_double_width_and_bidirectional() -> void:
	for y in [4, 5, 12, 13]:
		for x in [15, 16, 17, 18, 19]:
			assert_true(Geometry.is_passable([x, y]), "clear two-row landing lane")
		var up := Geometry.cardinal_connection([17, y], [18, y])
		var down := Geometry.cardinal_connection([18, y], [17, y])
		assert_true(up["ok"])
		assert_eq([up["kind"], up["height_from"], up["height_to"], up["extra_ticks"]], ["stair", 0, 1, 8])
		assert_true(down["ok"])
		assert_eq([down["kind"], down["height_from"], down["height_to"], down["extra_ticks"]], ["stair", 1, 0, 4])
	for y in [2, 3, 6, 7, 8, 10, 11, 14, 15]:
		assert_false(Geometry.cardinal_connection([17, y], [18, y])["ok"],
			"a height face is not an invented staircase")


func test_gap_is_nonstanding_nonsolid_and_one_useful_directed_link() -> void:
	var source := Geometry.definition()
	assert_true(Geometry.is_void([17, 9]))
	assert_false(Geometry.is_passable([17, 9]))
	assert_eq(source["elevation"]["blocker_top_rows"][9][17], 0,
		"the open gap does not acquire a wall volume")
	assert_false(Geometry.cardinal_connection([16, 9], [17, 9])["ok"])
	var link := Geometry.lightness_link_by_id(Geometry.LINK_ID)
	assert_eq([link["from"], link["to"]], [[16, 9], [19, 9]])
	assert_eq([Geometry.standing_height(link["from"]), Geometry.standing_height(link["to"])], [0, 1])
	assert_eq(_distances(link["from"])[_key(link["to"])], 9,
		"ordinary stairs remain available but do not erase the shortcut")
	assert_eq(source["lightness_links"].size(), 1, "no implicit reverse ability")
	assert_eq(Geometry.lightness_link_by_id("reverse"), {})
	assert_false(source.has("lightness_tags"), "a location grants no learned technique")


func test_slow_court_lane_has_ordinary_avoidable_route_and_raw_cost_only() -> void:
	for y in [12, 13]:
		for x in range(13, 17):
			assert_eq(Geometry.surface_at([x, y]), "mud")
			assert_eq(Geometry.walk_cost_bp([x, y]), 18000)
	assert_eq(Geometry.surface_at([8, 8]), "wood")
	assert_eq(Geometry.surface_at([8, 15]), "stone")
	assert_eq(Geometry.walk_cost_bp([8, 15]), 10000)
	var reached := _distances([11, 16], true)
	assert_true(reached.has("21,9"), "the gallery remains accessible while avoiding mud")
	for cell: Array in Geometry.definition()["features"]["pillars"]:
		assert_false(Geometry.is_passable(cell))
		assert_gt(Geometry.definition()["elevation"]["blocker_top_rows"][cell[1]][cell[0]], 0)


func test_queries_fail_closed_and_returned_data_cannot_modify_source() -> void:
	for cell: Variant in [null, {}, [], [1], [1, 2, 3], [1.0, 2], [true, 2], [-1, 2], [24, 2], [2, 18]]:
		assert_false(Geometry.is_passable(cell))
		assert_eq(Geometry.standing_height(cell), -1)
		assert_eq(Geometry.surface_at(cell), "")
		assert_eq(Geometry.walk_cost_bp(cell), -1)
		assert_false(Geometry.cardinal_connection(cell, [11, 16])["ok"])
		assert_eq(Geometry.cardinal_neighbors(cell), [])
	assert_false(Geometry.cardinal_connection([11, 16], [12, 15])["ok"])
	var expected := Geometry.definition()
	var changed := Geometry.definition()
	changed["elevation"]["stair_links"][0]["extra_ticks"] = 0
	assert_false(Geometry.validate_geometry(changed))
	changed = Geometry.definition()
	changed["terrain"][5] = "........................"
	assert_false(Geometry.validate_geometry(changed))
	changed = Geometry.definition()
	changed["geometry_id"] = "foreign"
	assert_false(Geometry.validate_geometry(changed))
	changed = Geometry.definition()
	changed["extra"] = true
	assert_false(Geometry.validate_geometry(changed))
	var exits := Geometry.exit_cells()
	exits[0][0] = 0
	var link := Geometry.lightness_link_by_id(Geometry.LINK_ID)
	link["to"][0] = 0
	var edge := Geometry.cardinal_connection([17, 4], [18, 4])
	edge["to"][0] = 0
	assert_eq(Geometry.definition(), expected, "every nested returned object is detached")
	assert_eq(Geometry.geometry_hash(), CanonicalHash.of(expected))


func test_real_rt_parser_and_grid_consume_same_authored_geometry() -> void:
	var loaded: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_midpoint_v1")
	assert_typeof(loaded, TYPE_DICTIONARY)
	if not loaded is Dictionary: return
	var original: RtScenarioDef = loaded["scenarios"]["rt.scenario.escort_midpoint_trial_v1"]
	var rule_raw: Dictionary = loaded["rulesets"][original.ruleset_id].to_dict()
	rule_raw["id"] = "rt.ruleset.escort_ledger_geometry_test"
	rule_raw["board_cell_limit"] = 432
	var rule: RtRulesetDef = Ruleset.from_dict(rule_raw)
	assert_not_null(rule)
	if rule == null: return
	var rulesets := {}
	rulesets[rule.id] = rule
	var decks := {}
	var deck_ids := {}
	for original_id: String in loaded["decks"]:
		var original_deck: RtDeckDef = loaded["decks"][original_id]
		var deck_before := original_deck.to_dict()
		var deck_raw := original_deck.to_dict()
		deck_raw["id"] = "rt.deck.escort_ledger_geometry_test_" + original_id.trim_prefix("rt.deck.")
		deck_raw["ruleset_id"] = rule.id
		var parsed_deck: RtDeckDef = Deck.from_dict(deck_raw, rulesets, loaded["skills"])
		assert_not_null(parsed_deck, "fixture decks must parse against the new rule and actual skills")
		if parsed_deck == null: return
		assert_eq(parsed_deck.cards, original_deck.cards, "geometry cannot change the skill/card carrier")
		assert_eq(original_deck.to_dict(), deck_before, "the retained content remains unchanged")
		decks[parsed_deck.id] = parsed_deck
		deck_ids[original_id] = parsed_deck.id
	var raw := original.to_dict()
	var geometry := Geometry.definition()
	raw["id"] = "rt.scenario.escort_ledger_geometry_test"
	raw["ruleset_id"] = rule.id
	for key: String in ["width", "height", "terrain", "tile_metadata", "elevation", "lightness_links"]:
		raw[key] = geometry[key].duplicate(true) if geometry[key] is Array or geometry[key] is Dictionary else geometry[key]
	raw["units"][0]["cell"] = [11, 16]
	raw["units"][1]["cell"] = [12, 10]
	raw["units"][2]["cell"] = [21, 9]
	assert_eq(raw["units"].size(), 3)
	assert_eq(raw["reinforcements"], [], "no extra spawn enters this geometry-only parser carrier")
	for unit: Dictionary in raw["units"]:
		unit["deck_id"] = deck_ids[unit["deck_id"]]
		assert_true(Geometry.is_passable(unit["cell"]), "each carrier has an actual clear source start")
	for index in [1, 2]:
		var region: Array = []
		for y in range(18):
			for x in range(24):
				if Geometry.is_passable([x, y]) and Geometry.standing_height([x, y]) == index - 1:
					region.append([x, y])
		raw["units"][index]["npc_role_profile"]["allowed_cells"] = region
		raw["units"][index]["npc_role_profile"]["home_cell"] = raw["units"][index]["cell"].duplicate()
	var parsed: RtScenarioDef = Scenario.from_dict(raw, rulesets, decks)
	assert_not_null(parsed, "source dimensions/solids/height/stairs/gap/link pass the public RT parser")
	if parsed == null: return
	var board := geometry.duplicate(true)
	board["elevation"]["policy"] = "h0_h1_stairs_v1"
	assert_eq(board["movement_timing"], {"policy": "terrain_stairs_v1", "base_ticks": 20, "minimum_ticks": 4})
	for y in range(18):
		for x in range(24):
			var cell := [x, y]
			assert_eq(Grid.is_walkable(board, cell), Geometry.is_passable(cell))
			assert_eq(Grid.height_at(board, cell), Geometry.standing_height(cell))
			for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
				var other := [x + int(direction[0]), y + int(direction[1])]
				assert_eq(Grid.can_walk_edge(board, cell, other), Geometry.cardinal_connection(cell, other)["ok"])
	assert_gt(Grid.walk_ticks(board, [13, 12], [14, 12]), Grid.walk_ticks(board, [8, 8], [9, 8]),
		"only the public RT helper performs actual duration arithmetic")


func test_world_duration_adapter_matches_public_rt_query_without_mutating_inputs() -> void:
	var board := Geometry.definition()
	board["elevation"]["policy"] = "h0_h1_stairs_v1"
	var original := Geometry.definition()
	var pairs := [[[8, 8], [9, 8]], [[13, 12], [14, 12]], [[12, 12], [13, 12]]]
	for y in [4, 5, 12, 13]:
		pairs.append([[17, y], [18, y]])
		pairs.append([[18, y], [17, y]])
	var before := pairs.duplicate(true)
	for pair: Array in pairs:
		for rate in [7500, 10000, 15000]:
			assert_eq(Geometry.walk_duration_ticks(pair[0], pair[1], rate),
				Grid.walk_ticks(board, pair[0], pair[1], rate), "same source/edge/rate means same duration")
	assert_eq(pairs, before)
	assert_eq(Geometry.definition(), original)
	assert_eq(Geometry.walk_duration_ticks([16, 9], [17, 9]), -1)
	assert_eq(Geometry.walk_duration_ticks([8, 8], [9, 8], 0), -1)
	assert_eq(Geometry.walk_duration_ticks([8, 8], [9, 8], 1000001), -1)


func _distances(start: Array, avoid_mud: bool = false) -> Dictionary:
	var result := {_key(start): 0}
	var queue: Array = [start.duplicate()]
	var cursor := 0
	while cursor < queue.size():
		var cell: Array = queue[cursor]
		cursor += 1
		for other: Array in Geometry.cardinal_neighbors(cell):
			if avoid_mud and Geometry.surface_at(other) == "mud": continue
			if result.has(_key(other)): continue
			result[_key(other)] = int(result[_key(cell)]) + 1
			queue.append(other)
	return result


func _key(cell: Array) -> String:
	return "%d,%d" % [cell[0], cell[1]]
