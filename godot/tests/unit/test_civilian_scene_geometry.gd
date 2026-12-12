extends GutTest

const Geometry := preload("res://game/battle/civilian_scene_geometry.gd")
const Catalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Grid := preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Hash := preload("res://core/state_hash.gd")
const TEA := "qinghe.east_teahouse"
const FLOOR := "floor_1"


func test_full_tea_plane_preserves_live_walls_furniture_and_reachable_partition_gap() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var source_hash := Hash.of(source)
	var result: Dictionary = Geometry.extract(source, TEA, FLOOR, [52, 10], [54, 10])
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var board: Dictionary = result["geometry"]
	assert_eq(result["diagnostic"], "")
	assert_eq(board["schema_version"], 1)
	assert_eq(board["source_geometry_id"], source["source_id"])
	assert_eq(board["source_geometry_hash"], source_hash)
	assert_eq(board["source_bounds"], [46, 4, 15, 15])
	assert_eq(board["origin"], [46, 4])
	assert_eq(board["width"], 15)
	assert_eq(board["height"], 15)
	assert_eq(board["blocked_cells"].size(), 80)
	assert_eq(board["starts"]["player"], {"source_cell": [52, 10], "cell": [6, 6]})
	assert_eq(board["starts"]["resident"], {"source_cell": [54, 10], "cell": [8, 6]})
	var mismatches: Array = []
	var reachable := 0
	for y in range(15):
		for x in range(15):
			var cell: Array = [x, y]
			var source_solid := QingheTownLayout.is_solid(Vector2i(x + 46, y + 4), TEA, FLOOR)
			if Grid.is_walkable(board, cell) == source_solid \
					or board["blocked_cells"].has(cell) != source_solid:
				mismatches.append(cell)
			if Grid.is_walkable(board, cell) \
					and not Grid.best_path(board, [6, 6], [cell]).is_empty():
				reachable += 1
	assert_eq(mismatches, [], "all225 cells agree with the live source, including furniture")
	assert_eq(reachable, 145, "the complete walkable tea floor is reachable under flat cardinal rules")
	assert_false(Grid.is_walkable(board, [0, 0]), "the outer wall remains blocked")
	assert_false(Grid.is_walkable(board, [9, 2]), "the actual tea table at55,6 remains blocked")
	assert_false(Grid.is_walkable(board, [7, 6]), "the partition blocks the direct crossing")
	assert_true(Grid.is_walkable(board, [7, 5]), "the authored partition gap remains open")
	assert_true(Grid.is_walkable(board, [7, 14]), "the actual door cell remains open")
	var path: Dictionary = Grid.best_path(board, [6, 6], [[8, 6]])
	assert_eq(path.get("steps", -1), 4)
	assert_true(path.get("positions", []).has([7, 5]), "walking must use the real partition gap")
	_assert_h0(board)
	assert_eq(Hash.of(JSON.parse_string(JSON.stringify(board))), Hash.of(board),
		"the detached DTO survives plain JSON serialization")
	assert_eq(Hash.of(source), source_hash, "extraction and public grid queries do not edit the source")


func test_real_door_links_keep_both_source_addresses_without_authorizing_an_escape() -> void:
	var result := _tea([52, 10], [54, 10])
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var board: Dictionary = result["geometry"]
	var inside := {"site_id": TEA, "floor_id": FLOOR, "cell": [53, 18]}
	var outside := {"site_id": "street", "floor_id": "exterior", "cell": [53, 19]}
	assert_eq(board["source_links"], [
		{"id": TEA + ".door_in", "kind": "door", "from": outside, "to": inside},
		{"id": TEA + ".door_out", "kind": "door", "from": inside, "to": outside}])
	for row: String in board["terrain"]:
		assert_false(row.contains("E"), "source doors are metadata, not admitted combat exits")
	assert_false(board.has("escape_cells"))
	assert_false(board.has("elevation"), "source solids do not author projectile blocker heights")
	assert_false(board.has("stair_links"))


func test_alternative_live_poses_translate_without_relocating_to_fixed_encounter_starts() -> void:
	var cook: Dictionary = Catalog.anchor("cook_a_he")
	var work: Dictionary = Catalog.anchor("work_a_he")
	var at_cook := _tea([49, 7], cook["cell"])
	var at_work := _tea([50, 10], work["cell"])
	assert_true(at_cook["ok"], at_cook["diagnostic"])
	assert_true(at_work["ok"], at_work["diagnostic"])
	if not at_cook["ok"] or not at_work["ok"]:
		return
	var first: Dictionary = at_cook["geometry"]
	var second: Dictionary = at_work["geometry"]
	assert_eq(first["starts"]["player"], {"source_cell": [49, 7], "cell": [3, 3]})
	assert_eq(first["starts"]["resident"], {"source_cell": [48, 7], "cell": [2, 3]})
	assert_eq(second["starts"]["player"], {"source_cell": [50, 10], "cell": [4, 6]})
	assert_eq(second["starts"]["resident"], {"source_cell": [49, 10], "cell": [3, 6]})
	for field: String in ["terrain", "blocked_cells", "source_bounds", "source_links", "source_geometry_hash"]:
		assert_eq(first[field], second[field], field + " is independent of the selected live poses")


func test_upstairs_source_links_remain_cross_floor_metadata_with_no_inferred_rt_stairs() -> void:
	var inn := "qinghe.sihai_inn"
	var result: Dictionary = Geometry.extract(QingheTownLayout.life_geometry(), inn,
		"floor_2", [22, 48], [23, 48])
	assert_true(result["ok"], result["diagnostic"])
	if not result["ok"]:
		return
	var board: Dictionary = result["geometry"]
	var lower := {"site_id": inn, "floor_id": FLOOR, "cell": [23, 48]}
	var upper := {"site_id": inn, "floor_id": "floor_2", "cell": [23, 48]}
	assert_eq(board["source_links"], [
		{"id": inn + ".stairs_up", "kind": "stairs", "from": lower, "to": upper},
		{"id": inn + ".stairs_down", "kind": "stairs", "from": upper, "to": lower}])
	_assert_h0(board)
	assert_false(board.has("elevation"))
	assert_false(board.has("stair_links"), "sameXY source floors are not cardinal RT height transitions")


func test_invalid_occupied_overlapping_and_out_of_plane_starts_fail_without_relocation() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var before := Hash.of(source)
	var bad_cells: Array = [null, Vector2i(52, 10), [52.0, 10], [52, 10.0],
		[true, 10], [52], [52, 10, 0], [-1, 10], [52, 30], [47, 7], [53, 10], [46, 4]]
	for cell: Variant in bad_cells:
		_assert_failed(Geometry.extract(source, TEA, FLOOR, cell, [54, 10]))
		_assert_failed(Geometry.extract(source, TEA, FLOOR, [52, 10], cell))
	_assert_failed(Geometry.extract(source, TEA, FLOOR, [52, 10], [52, 10]))
	for plane: Array in [["unknown", FLOOR], [TEA, "floor_2"], [TEA, ""], ["", FLOOR],
		[null, FLOOR], [TEA, 1], [StringName(TEA), FLOOR]]:
		_assert_failed(Geometry.extract(source, plane[0], plane[1], [52, 10], [54, 10]))
	assert_eq(Hash.of(source), before)


func test_whole_source_validation_and_full_plane_size_gate_refuse_partial_or_unsupported_inputs() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	for value: Variant in [null, [], "geometry"]:
		_assert_failed(Geometry.extract(value, TEA, FLOOR, [52, 10], [54, 10]))
	var bad: Dictionary = source.duplicate(true)
	bad["source_id"] = "invented"
	_assert_failed(Geometry.extract(bad, TEA, FLOOR, [52, 10], [54, 10]))
	bad = source.duplicate(true)
	bad["links"].pop_back()
	_assert_failed(Geometry.extract(bad, TEA, FLOOR, [52, 10], [54, 10]))
	bad = source.duplicate(true)
	bad["planes"].append(bad["planes"][0].duplicate(true))
	_assert_failed(Geometry.extract(bad, TEA, FLOOR, [52, 10], [54, 10]))
	bad = source.duplicate(true)
	bad["planes"][0]["bounds"][0] = 0.0
	_assert_failed(Geometry.extract(bad, TEA, FLOOR, [52, 10], [54, 10]),
		"invalid data in the unselected street still invalidates the whole source")
	bad = source.duplicate(true)
	bad["planes"] = [_plane(source, TEA, FLOOR).duplicate(true)]
	_assert_failed(Geometry.extract(bad, TEA, FLOOR, [52, 10], [54, 10]))
	assert_true(Catalog.geometry_valid(source))
	var oversized: Dictionary = Geometry.extract(source, "street", "exterior", [51, 28], [52, 28])
	_assert_failed(oversized)
	assert_true(String(oversized["diagnostic"]).contains("cell limit"),
		"the real17920-cell street cannot silently crop or exceed the helper ceiling")


func test_owner_valid_but_disconnected_plane_cannot_use_other_planes_as_a_route_shortcut() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var selected: Dictionary = _plane(source, TEA, FLOOR)
	for y in range(5, 18):
		var cell: Array = [52, y]
		if not selected["solid_cells"].has(cell):
			selected["solid_cells"].append(cell)
	selected["solid_cells"].sort_custom(func(a: Array, b: Array) -> bool:
		return int(a[1]) * 160 + int(a[0]) < int(b[1]) * 160 + int(b[0]))
	assert_true(Catalog.geometry_valid(source), "the owning DTO contract permits disconnected free floor")
	var compiled: Catalog.SourceContext = Catalog.compile_geometry(source)
	assert_not_null(compiled)
	if compiled == null:
		return
	assert_true(compiled.address_valid({"site_id": TEA, "floor_id": FLOOR, "cell": [51, 10]}))
	assert_true(compiled.address_valid({"site_id": TEA, "floor_id": FLOOR, "cell": [54, 10]}))
	var result: Dictionary = Geometry.extract(source, TEA, FLOOR, [51, 10], [54, 10])
	_assert_failed(result)
	assert_true(String(result["diagnostic"]).contains("no cardinal route"))


func test_cyclic_and_excessively_nested_inputs_fail_before_copying_or_compiling() -> void:
	var cyclic: Dictionary = {}
	cyclic["self"] = cyclic
	_assert_failed(Geometry.extract(cyclic, TEA, FLOOR, [52, 10], [54, 10]))
	cyclic.clear()
	var deep: Dictionary = {}
	var cursor: Dictionary = deep
	for index in range(20):
		var child: Dictionary = {}
		cursor["next"] = child
		cursor = child
	_assert_failed(Geometry.extract(deep, TEA, FLOOR, [52, 10], [54, 10]))


func test_equal_extractions_are_deterministic_and_nested_outputs_never_alias_inputs_or_each_other() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var before := Hash.of(source)
	var player: Array = [52, 10]
	var resident: Array = [54, 10]
	var result: Dictionary = Geometry.extract(source, TEA, FLOOR, player, resident)
	var repeated: Dictionary = Geometry.extract(source, TEA, FLOOR, player, resident)
	assert_true(result["ok"], result["diagnostic"])
	assert_true(repeated["ok"], repeated["diagnostic"])
	if not result["ok"] or not repeated["ok"]:
		return
	var board: Dictionary = result["geometry"]
	var independent: Dictionary = repeated["geometry"]
	var expected := Hash.of(independent)
	assert_eq(board, independent)
	player[0] = 0
	resident[1] = 0
	assert_eq(board["starts"]["player"]["source_cell"], [52, 10])
	assert_eq(board["starts"]["resident"]["source_cell"], [54, 10])
	board["starts"]["player"]["source_cell"][0] = -10
	assert_eq(board["starts"]["player"]["cell"], [6, 6])
	assert_eq(board["starts"]["resident"]["source_cell"], [54, 10])
	board["source_bounds"][0] = -20
	assert_eq(board["origin"], [46, 4])
	board["height_rows"][0][0] = 1
	assert_eq(board["height_rows"][1][0], 0)
	board["blocked_cells"][0][0] = -30
	assert_eq(String(board["terrain"][0]).substr(0, 1), "#")
	board["source_links"][0]["to"]["cell"][0] = -40
	assert_eq(board["source_links"][1]["from"]["cell"], [53, 18],
		"the reciprocal directed links do not share mutable address cells")
	assert_eq(board["source_links"][0]["from"]["cell"], [53, 19])
	assert_eq(Hash.of(source), before, "nested output edits leave the supplied source untouched")
	assert_eq(Hash.of(independent), expected, "nested output edits leave the second extraction untouched")
	var source_tea: Dictionary = _plane(source, TEA, FLOOR)
	source_tea["solid_cells"].clear()
	source["links"][0]["from"]["cell"][0] = -50
	assert_eq(Hash.of(independent), expected, "later source mutation cannot edit an extracted board")
	assert_eq(Hash.of(QingheTownLayout.life_geometry()), before, "the parent source cache stays intact")


func _tea(player: Array, resident: Array) -> Dictionary:
	return Geometry.extract(QingheTownLayout.life_geometry(), TEA, FLOOR, player, resident)


func _plane(source: Dictionary, site_id: String, floor_id: String) -> Dictionary:
	for plane: Dictionary in source["planes"]:
		if plane["site_id"] == site_id and plane["floor_id"] == floor_id:
			return plane
	return {}


func _assert_failed(result: Dictionary, message: String = "") -> void:
	assert_eq(result.size(), 3, message)
	assert_false(result["ok"], message)
	assert_eq(result["geometry"], {}, message)
	assert_false(String(result["diagnostic"]).is_empty(), message)


func _assert_h0(board: Dictionary) -> void:
	assert_eq(board["height_rows"].size(), board["height"])
	for row: Array in board["height_rows"]:
		assert_eq(row.size(), board["width"])
		for height: Variant in row:
			assert_eq(typeof(height), TYPE_INT)
			assert_eq(height, 0, "H0 is the extraction policy, not an inferred source elevation")
