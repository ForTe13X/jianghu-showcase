extends GutTest

const Catalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const EXPECTED_NPCS := ["npc.qinghe.a_he", "npc.qinghe.lin_wan",
	"npc.qinghe.lu_qing", "npc.qinghe.shen_shuoshu"]
const HOMES := [[11, 96], [16, 96], [11, 101], [16, 101]]
const BEDS := [[10, 96], [17, 96], [10, 101], [17, 101]]
const WORK := [[49, 10], [30, 10], [78, 43], [57, 12]]


func test_exported_geometry_matches_every_live_collision_cell_and_is_plain_data() -> void:
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	assert_true(Catalog.geometry_valid(geometry))
	assert_true(_plain(geometry), "the detached kernel receives no vectors, Nodes or resources")
	assert_eq(geometry["planes"].size(), 10)
	assert_eq(geometry["links"].size(), 18)
	var mismatches: Array = []
	for plane: Dictionary in geometry["planes"]:
		var blocked: Dictionary = {}
		for cell: Array in plane["solid_cells"]:
			blocked[Vector2i(int(cell[0]), int(cell[1]))] = true
		var bounds: Array = plane["bounds"]
		for y in range(int(bounds[1]), int(bounds[1]) + int(bounds[3])):
			for x in range(int(bounds[0]), int(bounds[0]) + int(bounds[2])):
				var cell := Vector2i(x, y)
				if blocked.has(cell) != QingheTownLayout.is_solid(cell, String(plane["site_id"]), String(plane["floor_id"])):
					mismatches.append([plane["site_id"], plane["floor_id"], x, y])
	assert_eq(mismatches, [], "all live walls, furniture, river and bridge cells must be exported exactly")
	geometry["planes"][0]["solid_cells"].clear()
	assert_true(Catalog.geometry_valid(QingheTownLayout.life_geometry()), "a consumer cannot corrupt the source cache")


func test_assigned_beds_have_real_free_approaches_and_do_not_reuse_player_rest() -> void:
	var residence: Dictionary = QingheTownLayout.building("qinghe.south_residence")
	assert_eq(residence["footprint"], Rect2i(8, 94, 12, 11))
	assert_eq(residence["door_cell"], Vector2i(14, 94))
	assert_false(QingheTownLayout.is_exterior_solid(Vector2i(14, 94)), "the original scenery collider must not reclose the new door")
	assert_false(QingheTownLayout.is_exterior_solid(Vector2i(14, 93)))
	assert_true(QingheTownLayout.is_exterior_solid(Vector2i(13, 94)), "the adjacent footprint remains a real wall")
	var profiles: Array = Catalog.profiles()
	for index in EXPECTED_NPCS.size():
		assert_eq(profiles[index]["id"], EXPECTED_NPCS[index])
		var home: Dictionary = Catalog.anchor(profiles[index]["home_anchor"])
		assert_eq(home["cell"], HOMES[index])
		assert_eq(home["site_id"], "qinghe.south_residence")
		assert_eq(home["floor_id"], "floor_1")
		assert_eq(home["capacity"], 1)
		var bed := Vector2i(int(BEDS[index][0]), int(BEDS[index][1]))
		var approach := Vector2i(int(HOMES[index][0]), int(HOMES[index][1]))
		assert_true(QingheTownLayout.is_solid(bed, home["site_id"], home["floor_id"]))
		assert_false(QingheTownLayout.is_solid(approach, home["site_id"], home["floor_id"]))
		assert_true(QingheTownLayout.is_reachable(Vector2i(14, 94), approach, home["site_id"], home["floor_id"]))
	assert_eq(QingheTownLayout.SIHAI_INN_ID, "qinghe.sihai_inn")
	assert_eq(QingheTownLayout.sihai_inn_rest_zone(), Rect2(164, 591, 64, 64),
		"new NPC beds do not move or reuse the existing player's paid rest service")


func test_all_four_commutes_follow_actual_doors_and_bridge_cells_without_teleporting() -> void:
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var before: String = StateHash.of(geometry)
	var profiles: Array = Catalog.profiles()
	for index in profiles.size():
		var profile: Dictionary = profiles[index]
		var home: Dictionary = _address(Catalog.anchor(profile["home_anchor"]))
		var work: Dictionary = _address(Catalog.anchor(profile["work_anchor"]))
		assert_eq(work["cell"], WORK[index], "the original service location remains authored")
		var path: Array = Catalog.route(home, work, geometry)
		assert_false(path.is_empty(), String(profile["id"]))
		if path.is_empty():
			continue
		assert_eq(path.back(), work)
		assert_ne(path.front(), home, "a route excludes its starting pose")
		var previous: Dictionary = home
		var bridge_seen := false
		var crossings := 0
		for step: Dictionary in path:
			_assert_physical_edge(previous, step)
			if previous["site_id"] != step["site_id"]:
				crossings += 1
			if step["floor_id"] == "exterior" and QingheTownLayout.is_bridge(_cell(step)):
				bridge_seen = true
			previous = step
		assert_true(bridge_seen, "the residence is across real nonwalkable water")
		assert_eq(crossings, 2, "leave home and enter work once each")
		assert_eq(Catalog.route(home, work, geometry), path, "same source produces the same route")
	assert_eq(StateHash.of(geometry), before)


func test_floor_changes_require_the_actual_reciprocal_stairs() -> void:
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var lower := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_1", "cell": [23, 48]}
	var upper := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [23, 48]}
	assert_eq(Catalog.route(lower, upper, geometry), [upper])
	assert_eq(Catalog.route(upper, lower, geometry), [lower])
	assert_eq(Catalog.edge_descriptor(lower, upper, geometry)["kind"], "stairs")
	var elsewhere := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [22, 48]}
	assert_false(Catalog.edge_valid(lower, elsewhere, geometry))
	var street := {"site_id": "street", "floor_id": "exterior", "cell": [23, 48]}
	assert_false(Catalog.edge_valid(upper, street, geometry), "the same coordinate in another plane is not a portal")
	assert_false(Catalog.edge_valid(lower, lower, geometry), "idling consumes no route edge")
	var adjacent := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_1", "cell": [22, 48]}
	var expected := {"from": lower, "to": adjacent, "kind": "cardinal", "link_id": ""}
	assert_eq(Catalog.edge_descriptor(lower, adjacent, geometry), expected,
		"Rules and renderer share the exact accepted cardinal edge tag")
	var compiled: Catalog.SourceContext = Catalog.compile_geometry(geometry)
	assert_eq(compiled.edge_descriptor(lower, adjacent), expected)


func test_source_validation_refuses_unsupported_geometry_and_occupied_anchors() -> void:
	var source: Dictionary = QingheTownLayout.life_geometry()
	var bad: Dictionary = source.duplicate(true)
	bad["source_id"] = "invented"
	assert_false(Catalog.geometry_valid(bad))
	bad = source.duplicate(true)
	bad["links"].pop_back()
	assert_false(Catalog.geometry_valid(bad), "one-way invented stairs are refused")
	bad = source.duplicate(true)
	bad["planes"][0]["solid_cells"].append(bad["planes"][0]["solid_cells"][0])
	assert_false(Catalog.geometry_valid(bad), "out-of-order/duplicate solids are malformed")
	bad = source.duplicate(true)
	bad["planes"].append(bad["planes"][0].duplicate(true))
	assert_false(Catalog.geometry_valid(bad), "ambiguous planes are refused")
	bad = source.duplicate(true)
	for plane: Dictionary in bad["planes"]:
		if plane["site_id"] == "qinghe.south_residence":
			plane["solid_cells"].append([11, 96])
			plane["solid_cells"].sort_custom(func(a: Array, b: Array) -> bool:
				return int(a[1]) * 160 + int(a[0]) < int(b[1]) * 160 + int(b[0]))
	assert_false(Catalog.geometry_valid(bad), "a source can't strand the initial canonical resident inside a blocker")
	assert_eq(Catalog.route(_address(Catalog.anchor("home_a_he")),
		_address(Catalog.anchor("work_a_he")), bad), [])
	assert_false(Catalog.address_valid({"site_id": "street", "floor_id": "exterior", "cell": [1.0, 28]}, source))
	assert_false(Catalog.address_valid({"site_id": "unknown", "floor_id": "floor_1", "cell": [11, 96]}, source))


func test_compiled_source_is_plan_local_and_cannot_be_changed_through_inputs_or_outputs() -> void:
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var context: Catalog.SourceContext = Catalog.compile_geometry(geometry)
	assert_not_null(context)
	if context == null:
		return
	assert_true(context.is_valid())
	var empty_context := Catalog.SourceContext.new()
	assert_false(empty_context.is_valid(), "constructing an empty context grants no source")
	var home: Dictionary = _address(Catalog.anchor("home_a_he"))
	var work: Dictionary = _address(Catalog.anchor("work_a_he"))
	assert_false(empty_context.address_valid(home))
	assert_eq(empty_context.route(home, work), [])
	var path: Array = context.route(home, work)
	assert_false(path.is_empty())
	if path.is_empty():
		return
	var expected: Array = path.duplicate(true)
	geometry["planes"].clear()
	geometry["links"].clear()
	home["cell"][0] = 0
	path[0]["cell"][0] = 159
	assert_eq(context.route(_address(Catalog.anchor("home_a_he")), work), expected,
		"a plan retains its validated source without retaining mutable caller data")
	var blocked := {"site_id": "qinghe.south_residence", "floor_id": "floor_1", "cell": [10, 96]}
	assert_false(context.address_valid(blocked), "the actual bed remains blocked after source DTO mutation")
	assert_null(Catalog.compile_geometry(geometry))


func test_schedules_cover_the_day_and_all_authored_activity_destinations_exist() -> void:
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var signatures: Dictionary = {}
	var durations: Dictionary = Catalog.activities()
	for profile: Dictionary in Catalog.profiles():
		var until := 0
		for period: Dictionary in profile["schedule"]:
			assert_eq(period["start"], until, "no gap or overlap in the authored day")
			assert_gt(int(period["end"]), until)
			until = int(period["end"])
			assert_true(durations.has(period["activity"]))
			assert_true(Catalog.address_valid(Catalog.anchor(period["anchor_id"]), geometry))
		assert_eq(until, 1440)
		signatures[JSON.stringify(profile["schedule"])] = true
	assert_eq(signatures.size(), 4, "the four people don't share one patrol schedule")
	var recipe: Dictionary = Catalog.recipe()
	assert_eq(recipe["grain_cost"], 1)
	assert_eq(recipe["servings"], 2)
	assert_eq(recipe["worker_id"], "npc.qinghe.a_he")
	assert_eq(recipe["anchor_id"], "cook_a_he")
	assert_eq(recipe["capacity"], 8, "pantry capacity is separate from single-worker capacity")
	assert_eq(Catalog.anchor(recipe["anchor_id"])["capacity"], 1)
	assert_eq(recipe.keys().size(), 7, "no invented water, fuel, coin or wage pool")


func test_authored_returns_are_isolated_and_ambient_people_do_not_duplicate_residents() -> void:
	var home: Dictionary = Catalog.anchor("home_a_he")
	home["cell"][0] = 0
	assert_eq(Catalog.anchor("home_a_he")["cell"], [11, 96])
	var profile: Dictionary = Catalog.profile("npc.qinghe.a_he")
	profile["schedule"][0]["anchor_id"] = "invented"
	assert_eq(Catalog.profile("npc.qinghe.a_he")["schedule"][0]["anchor_id"], "home_a_he")
	var recipe: Dictionary = Catalog.recipe()
	recipe["servings"] = 999
	assert_eq(Catalog.recipe()["servings"], 2)
	assert_eq(Catalog.profile("npc.unknown"), {})
	assert_eq(Catalog.anchor("unknown"), {})
	for actor: Dictionary in QingheTownLayout.EXTERIOR_AMBIENT:
		assert_false(String(actor["art_kind"]) in ["a_he", "lin_wan", "lu_qing", "storyteller"],
			"an anonymous backdrop must not place a second copy of a living resident")


func test_scalar_activity_durations_preserve_authored_values_and_unknown_fallback() -> void:
	var expected := {"rest": 30, "sleep": 60, "eat": 8, "social": 20,
		"work": 30, "patrol": 10, "cook": 12}
	for activity: String in expected:
		assert_eq(Catalog.activity_duration(activity), expected[activity])
	assert_eq(Catalog.activity_duration(""), 1)
	assert_eq(Catalog.activity_duration("unknown"), 1)
	var mutable: Dictionary = Catalog.activities()
	mutable["work"]["duration"] = 999
	assert_eq(Catalog.activity_duration("work"), 30)
	assert_eq(Catalog.activities()["work"]["duration"], 30)


func test_cached_routes_preserve_cardinal_before_portal_ties_and_source_isolation() -> void:
	# Explicit diagnostic open inn floors plus a reciprocal second staircase.
	# The expected two-edge path is independent of the routing implementation.
	var geometry := _routing_fixture(true)
	assert_true(Catalog.geometry_valid(geometry))
	var context: Catalog.SourceContext = Catalog.compile_geometry(geometry)
	assert_not_null(context)
	if context == null:
		return
	var start := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_1", "cell": [23, 48]}
	var west := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_1", "cell": [22, 48]}
	var upstairs := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [23, 48]}
	var target := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [22, 48]}
	var expected: Array = [west, target]
	assert_eq(context.route(start, target), expected, "west is enqueued before the equally short original stairs")
	var hit: Array = context.route(start, target)
	assert_eq(hit, expected)
	hit[0]["cell"][0] = 0
	assert_eq(context.route(start, target), expected, "cached records never escape through a returned path")
	var original: Catalog.SourceContext = Catalog.compile_geometry(_routing_fixture(false))
	assert_not_null(original)
	if original == null:
		return
	assert_eq(original.route(start, target), [upstairs, target], "a different compiled source has no shared cache")
	var north_west := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [21, 46]}
	assert_eq(context.route(upstairs, north_west), [
		{"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [22, 48]},
		{"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [21, 48]},
		{"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [21, 47]}, north_west],
		"equal shortest paths retain west before north")


func test_cached_unreachable_result_stays_detached_and_never_admits_invalid_endpoints() -> void:
	var geometry := _routing_fixture(false)
	# Isolate the diagnostic upper plane, then surround a valid target cell.
	for index in range((geometry["links"] as Array).size() - 1, -1, -1):
		var link: Dictionary = geometry["links"][index]
		if link["kind"] == "stairs" and link["from"]["site_id"] == "qinghe.sihai_inn":
			(geometry["links"] as Array).remove_at(index)
	for plane: Dictionary in geometry["planes"]:
		if plane["site_id"] == "qinghe.sihai_inn" and plane["floor_id"] == "floor_2":
			plane["solid_cells"] = [[15, 41], [14, 42], [16, 42], [15, 43]]
	assert_true(Catalog.geometry_valid(geometry))
	var context: Catalog.SourceContext = Catalog.compile_geometry(geometry)
	assert_not_null(context)
	if context == null:
		return
	var start := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [23, 48]}
	var target := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [15, 42]}
	assert_true(context.address_valid(target))
	assert_eq(context.route(start, target), [])
	var empty_hit: Array = context.route(start, target)
	empty_hit.append(target)
	assert_eq(context.route(start, target), [])
	# Private storage is inspected only to assert resource/admission boundaries.
	var order: Array = context._route_cache_order.duplicate()
	assert_eq(context._route_cache.size(), 1, "an unreachable result is retained once")
	var fractional := target.duplicate(true)
	fractional["cell"][0] = 15.0
	assert_eq(context.route(start, fractional), [], "the integer-form cache key cannot authorize a float endpoint")
	var blocked := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [14, 42]}
	assert_eq(context.route(start, blocked), [])
	assert_eq(context.route(blocked, target), [])
	assert_eq(context._route_cache_order, order, "invalid requests neither hit nor populate cache storage")
	assert_eq(context._route_cache.size(), 1)


func test_plan_local_route_cache_is_bounded_fifo_even_when_oldest_is_reused() -> void:
	var geometry := _routing_fixture(false)
	var context: Catalog.SourceContext = Catalog.compile_geometry(geometry)
	assert_not_null(context)
	if context == null:
		return
	var addresses: Array = []
	for plane: Dictionary in geometry["planes"]:
		if plane["site_id"] == "qinghe.sihai_inn" and plane["floor_id"] == "floor_2":
			var bounds: Array = plane["bounds"]
			for y in range(int(bounds[1]), int(bounds[1]) + int(bounds[3])):
				for x in range(int(bounds[0]), int(bounds[0]) + int(bounds[2])):
					addresses.append({"site_id": plane["site_id"], "floor_id": plane["floor_id"], "cell": [x, y]})
	assert_eq(Catalog.ROUTE_CACHE_LIMIT, 64)
	assert_gt(addresses.size(), Catalog.ROUTE_CACHE_LIMIT)
	if addresses.size() <= Catalog.ROUTE_CACHE_LIMIT:
		return
	for index in Catalog.ROUTE_CACHE_LIMIT:
		assert_eq(context.route(addresses[index], addresses[index]), [])
	var oldest: String = context._route_cache_order[0]
	assert_eq(context._route_cache.size(), Catalog.ROUTE_CACHE_LIMIT)
	assert_eq(context.route(addresses[0], addresses[0]), [])
	assert_eq(context._route_cache_order[0], oldest, "a cache hit does not promote a FIFO entry")
	assert_eq(context.route(addresses[Catalog.ROUTE_CACHE_LIMIT], addresses[Catalog.ROUTE_CACHE_LIMIT]), [])
	assert_eq(context._route_cache.size(), Catalog.ROUTE_CACHE_LIMIT)
	assert_eq(context._route_cache_order.size(), Catalog.ROUTE_CACHE_LIMIT)
	assert_false(context._route_cache.has(oldest), "the next valid request evicts the oldest retained path")
	assert_eq(context.route(addresses[0], addresses[0]), [])
	assert_eq(context._route_cache_order.back(), oldest, "an evicted request recomputes the same result")
	assert_eq(context._route_cache.size(), Catalog.ROUTE_CACHE_LIMIT)


## Synthetic routing cases keep the real source roster/planes/anchors; only
## inn obstacle/portal arrangements are explicit diagnostic initialization.
func _routing_fixture(extra_stairs: bool) -> Dictionary:
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	for plane: Dictionary in geometry["planes"]:
		if plane["site_id"] == "qinghe.sihai_inn":
			plane["solid_cells"] = []
	if extra_stairs:
		var lower := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_1", "cell": [22, 48]}
		var upper := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_2", "cell": [22, 48]}
		geometry["links"].append({"id": "diagnostic.inn.stairs_up", "kind": "stairs", "from": lower, "to": upper})
		geometry["links"].append({"id": "diagnostic.inn.stairs_down", "kind": "stairs", "from": upper, "to": lower})
	return geometry


func _assert_physical_edge(previous: Dictionary, step: Dictionary) -> void:
	assert_false(QingheTownLayout.is_solid(_cell(step), step["site_id"], step["floor_id"]))
	if previous["site_id"] == step["site_id"] and previous["floor_id"] == step["floor_id"]:
		var delta: Vector2i = _cell(step) - _cell(previous)
		assert_eq(absi(delta.x) + absi(delta.y), 1, "ordinary route steps are cardinal16px edges")
	elif previous["site_id"] == step["site_id"]:
		var entry: Dictionary = QingheTownLayout.building(step["site_id"])
		assert_true(entry.has("stair_cell"))
		assert_eq(_cell(previous), entry["stair_cell"])
		assert_eq(_cell(step), entry["stair_cell"])
	else:
		var entering: bool = previous["site_id"] == "street"
		var site_id: String = String(step["site_id"] if entering else previous["site_id"])
		var entry: Dictionary = QingheTownLayout.building(site_id)
		assert_false(entry.is_empty())
		if entry.is_empty():
			return
		var inside: Dictionary = step if entering else previous
		var outside: Dictionary = previous if entering else step
		assert_eq(inside["floor_id"], "floor_1")
		assert_eq(outside["floor_id"], "exterior")
		assert_eq(_cell(inside), entry["door_cell"])
		assert_eq(_cell(outside), QingheTownLayout.pixel_cell(QingheTownLayout.exterior_spawn(entry)))


func _address(anchor: Dictionary) -> Dictionary:
	return {"site_id": anchor["site_id"], "floor_id": anchor["floor_id"], "cell": anchor["cell"].duplicate()}


func _cell(address: Dictionary) -> Vector2i:
	return Vector2i(int(address["cell"][0]), int(address["cell"][1]))


func _plain(value: Variant) -> bool:
	if value is Dictionary:
		for key: Variant in value:
			if not key is String or not _plain(value[key]):
				return false
		return true
	if value is Array:
		for item: Variant in value:
			if not _plain(item):
				return false
		return true
	return typeof(value) in [TYPE_INT, TYPE_STRING]

func test_compiled_index_matches_dictionary_source_for_real_planes_bounds_and_edges() -> void:
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var context: Catalog.SourceContext = Catalog.compile_geometry(geometry)
	assert_not_null(context)
	if context == null:
		return
	for plane: Dictionary in geometry["planes"]:
		var bounds: Array = plane["bounds"]
		var x := int(bounds[0])
		var y := int(bounds[1])
		var end_x := x + int(bounds[2])
		var end_y := y + int(bounds[3])
		var samples: Array = [[x - 1, y], [end_x, y], [x, y - 1], [x, end_y]]
		for row: int in [y, y + 1, y + (int(bounds[3]) >> 1), end_y - 1]:
			for column: int in [x, x + 1, x + (int(bounds[2]) >> 1), end_x - 1]:
				samples.append([column, row])
		var solids: Array = plane["solid_cells"]
		if not solids.is_empty():
			for index: int in [0, solids.size() >> 1, solids.size() - 1]:
				var blocked := _index_sample_address(plane, solids[index])
				assert_false(context.address_valid(blocked), "real declared blockers remain blocked")
				samples.append(solids[index])
		for cell: Array in samples:
			var from := _index_sample_address(plane, cell)
			assert_eq(context.address_valid(from), Catalog.address_valid(from, geometry),
				"compiled lookup agrees with raw DTO scanning/binary blockers")
			for offset: Array in [[-1, 0], [1, 0], [0, -1], [0, 1], [0, 0], [1, 1], [2, 0]]:
				var to := _index_sample_address(plane, [int(cell[0]) + int(offset[0]), int(cell[1]) + int(offset[1])])
				assert_eq(context.edge_valid(from, to), Catalog.edge_valid(from, to, geometry))
				assert_eq(context.edge_descriptor(from, to), Catalog.edge_descriptor(from, to, geometry))
				if offset == [0, 0] or offset == [1, 1] or offset == [2, 0]:
					assert_false(context.edge_valid(from, to), "noop, diagonal and long jumps never become cardinal edges")
	for link: Dictionary in geometry["links"]:
		var expected := {"from": link["from"], "to": link["to"], "kind": link["kind"], "link_id": link["id"]}
		assert_true(context.edge_valid(link["from"], link["to"]), "each real reciprocal door/stair survives indexing")
		assert_eq(context.edge_descriptor(link["from"], link["to"]), expected)
		assert_eq(context.edge_descriptor(link["from"], link["to"]),
			Catalog.edge_descriptor(link["from"], link["to"], geometry))
	var malformed: Array = [null, false, [], {},
		{"site_id": "street", "floor_id": "exterior"},
		{"site_id": "", "floor_id": "exterior", "cell": [2, 28]},
		{"site_id": "street", "floor_id": "", "cell": [2, 28]},
		{"site_id": "street", "floor_id": "exterior", "cell": [2.0, 28]},
		{"site_id": "street", "floor_id": "exterior", "cell": [true, 28]},
		{"site_id": "street", "floor_id": "exterior", "cell": [2, 28, 0]},
		{"site_id": "street", "floor_id": "exterior", "cell": Vector2i(2, 28)}]
	for address: Variant in malformed:
		assert_false(context.address_valid(address))
		assert_eq(context.address_valid(address), Catalog.address_valid(address, geometry))
	var anchor: Dictionary = Catalog.anchor("home_a_he")
	assert_true(context.address_valid(anchor), "the address API still accepts an authored anchor with extra metadata")


func test_validated_cardinal_fast_descriptor_and_portal_records_are_detached() -> void:
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var context: Catalog.SourceContext = Catalog.compile_geometry(geometry)
	assert_not_null(context)
	if context == null:
		return
	var before := StateHash.of(geometry)
	var from := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_1", "cell": [23, 48]}
	var to := {"site_id": "qinghe.sihai_inn", "floor_id": "floor_1", "cell": [22, 48]}
	var expected := {"from": from, "to": to, "kind": "cardinal", "link_id": ""}
	var edge: Dictionary = context.edge_descriptor(from, to)
	assert_eq(edge, expected)
	edge["from"]["cell"][0] = 0
	edge["to"]["site_id"] = "forged"
	assert_eq(context.edge_descriptor(from, to), expected)
	var link: Dictionary = geometry["links"][0]
	var portal_expected: Dictionary = Catalog.edge_descriptor(link["from"], link["to"], geometry)
	var portal: Dictionary = context.edge_descriptor(link["from"], link["to"])
	assert_eq(portal, portal_expected)
	portal["from"]["cell"][0] = 159
	portal["to"]["floor_id"] = "forged"
	assert_eq(context.edge_descriptor(link["from"], link["to"]), portal_expected)
	assert_eq(StateHash.of(geometry), before)


func test_declared_slash_plane_is_valid_but_flattened_alias_cannot_borrow_source_or_cache() -> void:
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	_rename_unused_upper_plane(geometry, "qinghe.sihai_inn", "diagnostic/a", "b")
	assert_true(Catalog.geometry_valid(geometry), "the DTO grammar still permits nonempty slash-bearing components")
	var context: Catalog.SourceContext = Catalog.compile_geometry(geometry)
	assert_not_null(context)
	if context == null:
		return
	var declared := {"site_id": "diagnostic/a", "floor_id": "b", "cell": [23, 48]}
	var target := {"site_id": "diagnostic/a", "floor_id": "b", "cell": [22, 48]}
	var alias := {"site_id": "diagnostic", "floor_id": "a/b", "cell": [23, 48]}
	var alias_target := {"site_id": "diagnostic", "floor_id": "a/b", "cell": [22, 48]}
	assert_true(Catalog.address_valid(declared, geometry))
	assert_true(context.address_valid(declared))
	assert_eq(context.route(declared, target), [target])
	assert_eq(context.edge_descriptor(declared, target),
		{"from": declared, "to": target, "kind": "cardinal", "link_id": ""})
	var cache_order: Array = context._route_cache_order.duplicate()
	for address: Dictionary in [alias, alias_target]:
		assert_false(Catalog.address_valid(address, geometry), "this raw site/floor pair was never declared")
		assert_false(context.address_valid(address))
		assert_false(context.edge_valid(declared, address))
		assert_false(context.edge_valid(address, target))
		assert_eq(context.edge_descriptor(declared, address), {})
		assert_eq(context.edge_descriptor(address, target), {})
		assert_eq(context.route(declared, address), [])
		assert_eq(context.route(address, target), [])
	assert_false(context.edge_valid(alias, alias_target))
	assert_eq(context.edge_descriptor(alias, alias_target), {})
	assert_eq(context.route(alias, alias_target), [])
	assert_eq(context._route_cache_order, cache_order, "a key that flattens identically still cannot hit/populate the cache")
	# The existing geometry validator rejects two distinct pairs that flatten to
	# one legacy BFS key. Do not loosen that source-admission safety boundary.
	_rename_unused_upper_plane(geometry, "qinghe.yunshang_cloth", "diagnostic", "a/b")
	assert_false(Catalog.geometry_valid(geometry))
	assert_null(Catalog.compile_geometry(geometry))


func _index_sample_address(plane: Dictionary, cell: Array) -> Dictionary:
	return {"site_id": plane["site_id"], "floor_id": plane["floor_id"], "cell": cell.duplicate()}


## Test-only rename of an anchor-free upper floor, retaining its real bounds and
## blockers. The old reciprocal stair pair is removed rather than fabricated.
func _rename_unused_upper_plane(geometry: Dictionary, old_site: String,
		new_site: String, new_floor: String) -> void:
	var renamed := 0
	for plane: Dictionary in geometry["planes"]:
		if plane["site_id"] == old_site and plane["floor_id"] == "floor_2":
			plane["site_id"] = new_site
			plane["floor_id"] = new_floor
			renamed += 1
	assert_eq(renamed, 1)
	for index in range((geometry["links"] as Array).size() - 1, -1, -1):
		var link: Dictionary = geometry["links"][index]
		var touches_old := false
		for endpoint: String in ["from", "to"]:
			if link[endpoint]["site_id"] == old_site and link[endpoint]["floor_id"] == "floor_2":
				touches_old = true
		if touches_old:
			geometry["links"].remove_at(index)
