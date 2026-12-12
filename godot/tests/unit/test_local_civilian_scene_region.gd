extends GutTest

const Region := preload("res://game/battle/local_civilian_scene_region.gd")
const Whole := preload("res://game/battle/civilian_scene_geometry.gd")
const Catalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Grid := preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Hash := preload("res://core/state_hash.gd")
const TEA := "qinghe.east_teahouse"
const HOME := "qinghe.south_residence"
const FLOOR := "floor_1"
const STREET := "street"
const EXTERIOR := "exterior"


func test_actual_tea_and_residence_keep_complete_planes_without_changing_old_extractor() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	for example: Array in [[TEA, [52, 10], [54, 10], [46, 4, 15, 15]],
			[HOME, [11, 96], [16, 101], [8, 94, 12, 11]]]:
		var result := Region.extract(source, example[0], FLOOR, example[1], example[2])
		assert_true(result["ok"], result["diagnostic"])
		if not result["ok"]:
			continue
		var board: Dictionary = result["geometry"]
		assert_eq(board["selection_policy"], Region.POLICY_ID)
		assert_eq(board["selection_kind"], "whole_plane")
		assert_eq(board["source_bounds"], example[3])
		assert_eq(board["selected_bounds"], example[3])
		assert_eq(board["boundary_neighbors"], [])
		var old := Whole.extract(source, example[0], FLOOR, example[1], example[2])
		assert_true(old["ok"], old["diagnostic"])
		if old["ok"]:
			for field: String in ["terrain", "blocked_cells", "height_rows", "starts", "origin", "source_links"]:
				assert_eq(board[field], old["geometry"][field], field + " retains whole-plane source meaning")
		_assert_actual_cells(board, example[0], FLOOR)
		_assert_h0_and_no_authority(board)
	# The new region policy does not silently change the old helper's promise.
	var old_street := Whole.extract(source, STREET, EXTERIOR, [51, 28], [52, 28])
	assert_false(old_street["ok"])
	assert_true(String(old_street["diagnostic"]).contains("cell limit"))


func test_actual_street_selects_fixed_centered_region_preserving_all_source_cells_and_starts() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var before := Hash.of(source)
	var result := Region.extract(source, STREET, EXTERIOR, [51, 28], [52, 28])
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var board: Dictionary = result["geometry"]
	assert_eq(board["source_geometry_hash"], before)
	assert_eq(board["source_geometry_id"], source["source_id"])
	assert_eq(board["source_bounds"], [0, 0, 160, 112])
	assert_eq(board["selected_bounds"], [36, 16, 32, 24])
	assert_eq(board["origin"], [36, 16])
	assert_eq(board["width"] * board["height"], 768)
	assert_eq(board["selection_kind"], "participant_window")
	assert_eq(board["starts"]["player"], {"source_cell": [51, 28], "cell": [15, 12]})
	assert_eq(board["starts"]["resident"], {"source_cell": [52, 28], "cell": [16, 12]})
	assert_eq(Grid.best_path(board, [15, 12], [[16, 12]]).get("steps", -1), 1)
	_assert_actual_cells(board, STREET, EXTERIOR)
	_assert_h0_and_no_authority(board)
	assert_eq(Hash.of(JSON.parse_string(JSON.stringify(board))), Hash.of(board))
	assert_eq(Hash.of(source), before)


func test_window_boundary_pairs_are_complete_legal_same_plane_source_neighbors_not_exits() -> void:
	var result := Region.extract(QingheTownLayout.life_geometry(), STREET, EXTERIOR, [51, 28], [52, 28])
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var board: Dictionary = result["geometry"]
	var bounds: Array = board["selected_bounds"]
	var expected: Array = []
	for y in range(int(bounds[1]), int(bounds[1]) + int(bounds[3])):
		for x in range(int(bounds[0]), int(bounds[0]) + int(bounds[2])):
			if QingheTownLayout.is_solid(Vector2i(x, y), STREET, EXTERIOR):
				continue
			for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
				var neighbor := Vector2i(x + int(direction[0]), y + int(direction[1]))
				if Rect2i(bounds[0], bounds[1], bounds[2], bounds[3]).has_point(neighbor):
					continue
				if not Rect2i(0, 0, 160, 112).has_point(neighbor) \
						or QingheTownLayout.is_solid(neighbor, STREET, EXTERIOR):
					continue
				expected.append({"cell": [x - int(bounds[0]), y - int(bounds[1])],
					"direction": direction.duplicate(),
					"from": {"site_id": STREET, "floor_id": EXTERIOR, "cell": [x, y]},
					"to": {"site_id": STREET, "floor_id": EXTERIOR, "cell": [neighbor.x, neighbor.y]}})
	assert_gt(expected.size(), 0, "the selected street window has real traversable continuation")
	assert_eq(board["boundary_neighbors"], expected)
	for edge: Dictionary in board["boundary_neighbors"]:
		assert_eq(edge.keys().size(), 4)
		assert_true(Grid.is_walkable(board, edge["cell"]))
		assert_eq(absi(edge["direction"][0]) + absi(edge["direction"][1]), 1)
		assert_false(Grid.is_walkable(board, [edge["cell"][0] + edge["direction"][0],
				 edge["cell"][1] + edge["direction"][1]]), "the outside neighbor remains outside this DTO")
	_assert_h0_and_no_authority(board)


func test_only_actual_incident_door_links_with_local_endpoint_inside_are_preserved() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var result := Region.extract(source, STREET, EXTERIOR, [51, 28], [52, 28])
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var board: Dictionary = result["geometry"]
	var bounds: Array = board["selected_bounds"]
	var expected: Array = []
	for link: Dictionary in source["links"]:
		if link["kind"] != "door":
			continue
		var local: Dictionary = link["from"] if link["from"]["site_id"] == STREET else link["to"]
		var cell: Array = local["cell"]
		if Rect2i(bounds[0], bounds[1], bounds[2], bounds[3]).has_point(Vector2i(cell[0], cell[1])):
			expected.append(link)
	assert_gt(expected.size(), 0)
	assert_lt(expected.size(), source["links"].size(), "remote doors are excluded instead of being moved to the crop edge")
	assert_eq(board["source_links"], expected)
	var tea := Region.extract(source, TEA, FLOOR, [52, 10], [54, 10])
	assert_true(tea["ok"], tea["diagnostic"])
	if tea["ok"]:
		var doors: Array = tea["geometry"]["source_links"]
		assert_eq(doors.size(), 2)
		assert_eq(doors[0]["id"], TEA + ".door_in")
		assert_eq(doors[0]["from"], {"site_id": STREET, "floor_id": EXTERIOR, "cell": [53, 19]})
		assert_eq(doors[0]["to"], {"site_id": TEA, "floor_id": FLOOR, "cell": [53, 18]})
	var upper := Region.extract(source, "qinghe.sihai_inn", "floor_2", [22, 48], [23, 48])
	assert_true(upper["ok"], upper["diagnostic"])
	if upper["ok"]:
		assert_eq(upper["geometry"]["source_links"], [], "stair metadata is not a source door or inferred RT stair")


func test_source_edge_clamping_and_required_margin_are_deterministic_and_never_relocate() -> void:
	# A source-valid open-street variant isolates the region policy from scenery.
	var source: Dictionary = QingheTownLayout.life_geometry()
	_plane(source, STREET, EXTERIOR)["solid_cells"] = []
	assert_true(Catalog.geometry_valid(source))
	for example: Array in [[[0, 0], [1, 0], [0, 0, 32, 24]],
			[[158, 111], [159, 111], [128, 88, 32, 24]],
			[[40, 40], [63, 40], [36, 28, 32, 24]]]:
		var result := Region.extract(source, STREET, EXTERIOR, example[0], example[1])
		assert_true(result["ok"], result["diagnostic"])
		if not result["ok"]:
			continue
		var board: Dictionary = result["geometry"]
		assert_eq(board["selected_bounds"], example[2])
		assert_eq(board["starts"]["player"]["source_cell"], example[0])
		assert_eq(board["starts"]["resident"]["source_cell"], example[1])
		for edge: Dictionary in board["boundary_neighbors"]:
			var next: Array = edge["to"]["cell"]
			assert_true(Rect2i(0, 0, 160, 112).has_point(Vector2i(next[0], next[1])))
	for pair: Array in [[[40, 40], [64, 40]], [[40, 40], [40, 56]], [[0, 0], [32, 0]]]:
		var refused := Region.extract(source, STREET, EXTERIOR, pair[0], pair[1])
		_assert_failed(refused)
		assert_true(String(refused["diagnostic"]).contains("margin"))


func test_source_taller_than_cap_uses_its_smaller_width_with_one_fixed_window() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var tea: Dictionary = _plane(source, TEA, FLOOR)
	tea["bounds"] = [46, 4, 15, 30]
	assert_true(Catalog.geometry_valid(source))
	var result := Region.extract(source, TEA, FLOOR, [52, 10], [54, 10])
	assert_true(result["ok"], result["diagnostic"])
	if result["ok"]:
		assert_eq(result["geometry"]["source_bounds"], [46, 4, 15, 30])
		assert_eq(result["geometry"]["selected_bounds"], [46, 4, 15, 24])
		assert_eq(result["geometry"]["selection_kind"], "participant_window")


func test_owner_valid_disconnection_refuses_instead_of_using_cross_plane_routes() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var tea: Dictionary = _plane(source, TEA, FLOOR)
	for y in range(5, 18):
		if not tea["solid_cells"].has([52, y]):
			tea["solid_cells"].append([52, y])
	tea["solid_cells"].sort_custom(func(a: Array, b: Array) -> bool:
		return int(a[1]) * 160 + int(a[0]) < int(b[1]) * 160 + int(b[0]))
	assert_true(Catalog.geometry_valid(source))
	var result := Region.extract(source, TEA, FLOOR, [51, 10], [54, 10])
	_assert_failed(result)
	assert_true(String(result["diagnostic"]).contains("no cardinal route"))


func test_partial_malformed_wrong_plane_occupied_and_cyclic_sources_fail_without_mutation() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var before := Hash.of(source)
	for value: Variant in [null, [], "geometry"]:
		_assert_failed(Region.extract(value, TEA, FLOOR, [52, 10], [54, 10]))
	for cell: Variant in [null, Vector2i(52, 10), [52.0, 10], [52, 10.0],
			[true, 10], [52], [52, 10, 0], [-1, 10], [52, 30], [53, 10], [46, 4]]:
		_assert_failed(Region.extract(source, TEA, FLOOR, cell, [54, 10]))
		_assert_failed(Region.extract(source, TEA, FLOOR, [52, 10], cell))
	_assert_failed(Region.extract(source, TEA, FLOOR, [52, 10], [52, 10]))
	for plane: Array in [["unknown", FLOOR], [TEA, "floor_2"], [TEA, ""], ["", FLOOR],
			[null, FLOOR], [TEA, 1], [StringName(TEA), FLOOR]]:
		_assert_failed(Region.extract(source, plane[0], plane[1], [52, 10], [54, 10]))
	var bad := source.duplicate(true)
	bad["planes"] = [_plane(source, TEA, FLOOR).duplicate(true)]
	_assert_failed(Region.extract(bad, TEA, FLOOR, [52, 10], [54, 10]))
	bad = source.duplicate(true)
	bad["links"].pop_back()
	_assert_failed(Region.extract(bad, TEA, FLOOR, [52, 10], [54, 10]))
	bad = source.duplicate(true)
	bad["planes"][0]["bounds"][0] = 0.0
	_assert_failed(Region.extract(bad, TEA, FLOOR, [52, 10], [54, 10]))
	var cyclic: Dictionary = {}
	cyclic["self"] = cyclic
	_assert_failed(Region.extract(cyclic, TEA, FLOOR, [52, 10], [54, 10]))
	cyclic.clear()
	var deep: Dictionary = {}
	var cursor := deep
	for index in range(20):
		var child: Dictionary = {}
		cursor["next"] = child
		cursor = child
	_assert_failed(Region.extract(deep, TEA, FLOOR, [52, 10], [54, 10]))
	assert_eq(Hash.of(source), before)


func test_repeated_results_are_hash_stable_and_all_nested_data_are_detached() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var before := Hash.of(source)
	var player: Array = [51, 28]
	var resident: Array = [52, 28]
	var first := Region.extract(source, STREET, EXTERIOR, player, resident)
	var second := Region.extract(source, STREET, EXTERIOR, player, resident)
	assert_true(first["ok"], first["diagnostic"])
	assert_true(second["ok"], second["diagnostic"])
	if not first["ok"] or not second["ok"]:
		return
	var board: Dictionary = first["geometry"]
	var independent: Dictionary = second["geometry"]
	var expected := Hash.of(independent)
	assert_eq(board, independent)
	player[0] = -1
	resident[1] = -1
	assert_eq(board["starts"]["player"]["source_cell"], [51, 28])
	assert_eq(board["starts"]["resident"]["source_cell"], [52, 28])
	board["starts"]["player"]["source_cell"][0] = -10
	assert_eq(board["starts"]["player"]["cell"], [15, 12])
	board["source_bounds"][0] = -20
	assert_eq(board["selected_bounds"], [36, 16, 32, 24])
	board["selected_bounds"][0] = -30
	assert_eq(board["origin"], [36, 16])
	board["height_rows"][0][0] = 1
	assert_eq(board["height_rows"][1][0], 0)
	board["blocked_cells"][0][0] = -40
	assert_false(String(board["terrain"][0]).contains("E"))
	assert_gt(board["boundary_neighbors"].size(), 1)
	if board["boundary_neighbors"].size() > 1:
		var other: Dictionary = board["boundary_neighbors"][1].duplicate(true)
		board["boundary_neighbors"][0]["from"]["cell"][0] = -50
		board["boundary_neighbors"][0]["direction"][0] = -60
		assert_eq(board["boundary_neighbors"][1], other)
	if board["source_links"].size() > 1:
		var reciprocal: Dictionary = board["source_links"][1].duplicate(true)
		board["source_links"][0]["to"]["cell"][0] = -70
		assert_eq(board["source_links"][1], reciprocal)
	assert_eq(Hash.of(source), before)
	assert_eq(Hash.of(independent), expected)
	_plane(source, STREET, EXTERIOR)["solid_cells"].clear()
	source["links"][0]["from"]["cell"][0] = -80
	assert_eq(Hash.of(independent), expected)
	assert_eq(Hash.of(QingheTownLayout.life_geometry()), before)


func _assert_actual_cells(board: Dictionary, site_id: String, floor_id: String) -> void:
	var mismatch: Array = []
	var origin: Array = board["origin"]
	for y in range(int(board["height"])):
		for x in range(int(board["width"])):
			var solid := QingheTownLayout.is_solid(Vector2i(x + int(origin[0]), y + int(origin[1])), site_id, floor_id)
			if Grid.is_walkable(board, [x, y]) == solid or board["blocked_cells"].has([x, y]) != solid:
				mismatch.append([x, y])
	assert_eq(mismatch, [], "every selected cell/blocker agrees with the public physical Town source")


func _assert_h0_and_no_authority(board: Dictionary) -> void:
	assert_eq(board["height_policy"], "flat_h0")
	assert_eq(board["height_rows"].size(), board["height"])
	for row: Array in board["height_rows"]:
		assert_eq(row.size(), board["width"])
		for level: Variant in row:
			assert_eq(typeof(level), TYPE_INT)
			assert_eq(level, 0)
	for row: String in board["terrain"]:
		assert_false(row.contains("E"))
	for forbidden: String in ["escape_cells", "elevation", "stair_links", "cover", "walk_costs_bp", "lightness_links", "physical_boundary_walls"]:
		assert_false(board.has(forbidden))


func _plane(source: Dictionary, site_id: String, floor_id: String) -> Dictionary:
	for plane: Dictionary in source["planes"]:
		if plane["site_id"] == site_id and plane["floor_id"] == floor_id:
			return plane
	return {}


func _assert_failed(result: Dictionary) -> void:
	assert_eq(result.size(), 3)
	assert_false(result["ok"])
	assert_eq(result["geometry"], {})
	assert_false(String(result["diagnostic"]).is_empty())
