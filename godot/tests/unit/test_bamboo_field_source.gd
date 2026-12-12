extends GutTest

const Source := preload("res://game/world/bamboo_field_source.gd")
const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const Layout := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")
const Hash := preload("res://core/state_hash.gd")


func test_canonical_source_has_integer_physical_identity_and_no_combat_or_cosmetic_authority() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	assert_true(context.is_valid())
	assert_eq(context.source_id(), "qinghe.bamboo_road.field_source.v1")
	assert_eq(context.geometry_id(), Layout.GEOMETRY_ID)
	assert_eq(context.world_size_subpx(), Vector2i(3072000, 2048000))
	assert_eq(context.player_foot_offset_subpx(), Vector2i(12000, 33000))
	assert_eq(context.player_body_bounds_subpx(), [8000, 8000, 3040000, 2004000])
	var snapshot := context.snapshot()
	assert_eq(snapshot["source_hash"], context.source_hash())
	snapshot.erase("source_hash")
	assert_eq(Hash.of(snapshot), context.source_hash())
	assert_eq(snapshot["legal_actor_height"], 0)
	assert_eq(snapshot["subpixels_per_pixel"], 1000)
	assert_eq(snapshot["player_size_subpx"], [24000, 36000])
	assert_eq(snapshot["actor_size_subpx"], [32000, 48000])
	for key: String in ["texture", "hp", "damage", "deck", "loot", "seed", "rng", "height_rows", "terrain"]:
		assert_false(snapshot.has(key), "physical source does not grant " + key)
	var again := Source.compile()
	assert_not_null(again)
	if again != null:
		assert_eq(again.snapshot(), context.snapshot(), "independent canonical compilation is deterministic")


func test_source_actor_roles_offsets_speeds_and_closed_patrols_are_actual_source_values() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var expected := {
		"herbalist": {"source_name": "采药人", "role": "neutral", "speed_subpx_per_second": 10000,
			"patrol_body_subpx": [[914000, 580000], [948000, 594000]], "foot_offset_subpx": [16000, 41000]},
		"scout": {"source_name": "林间哨探", "role": "hostile", "speed_subpx_per_second": 22000,
			"patrol_body_subpx": [[1110000, 560000], [1150000, 588000], [1094000, 608000]],
			"foot_offset_subpx": [16000, 41000]},
		"raider": {"source_name": "巡林劫匪", "role": "hostile", "speed_subpx_per_second": 24000,
			"patrol_body_subpx": [[1912000, 1230000], [2024000, 1230000], [2024000, 1150000], [1912000, 1150000]],
			"foot_offset_subpx": [16000, 41000]}}
	assert_eq(context.actor_definitions(), expected)
	for actor_id: String in expected:
		var patrol: Array = expected[actor_id]["patrol_body_subpx"]
		for index in patrol.size():
			assert_true(context.segment_is_clear(patrol[index], patrol[(index + 1) % patrol.size()], actor_id),
				actor_id + " complete patrol, including return edge")


func test_entries_and_body_bounds_preserve_source_edge_and_keeper_return_origins() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	assert_eq(context.entry_body_subpx("spawn"), [966000, 658000])
	assert_eq(context.entry_body_subpx("east"), [2964000, 687000])
	assert_eq(context.entry_body_subpx("keeper_return"), [468000, 1168000])
	assert_eq(context.entry_body_subpx("west"), [])
	for entry: String in ["spawn", "east", "keeper_return"]:
		assert_true(context.body_is_walkable(context.entry_body_subpx(entry)))
	for pair: Array in [
		[[8000, 687000], [7999, 687000]], [[3040000, 687000], [3040001, 687000]],
		[[966000, 8000], [966000, 7999]], [[966000, 2004000], [966000, 2004001]]]:
		assert_true(context.body_is_walkable(pair[0]), "inclusive source body bound")
		assert_false(context.body_is_walkable(pair[1]), "one millipixel outside source body bound")
	assert_true(context.segment_is_clear(context.entry_body_subpx("east"), [3040000, 687000]))


func test_active_blocker_set_matches_continuous_source_and_never_revives_legacy_district_walls() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var template := Catalog.template_for(Source.TILE_ID)
	var raw := _active_rectangles(template)
	assert_eq(raw.size(), 355, "303 solids, 51 water runs and one source keeper base")
	assert_eq(context.collision_rectangles_subpx().size(), raw.size())
	var expected: Array = []
	var keeper_count := 0
	for rect: Rect2 in raw:
		var x := floori(rect.position.x * 1000)
		var y := floori(rect.position.y * 1000)
		var right := ceili(rect.end.x * 1000)
		var bottom := ceili(rect.end.y * 1000)
		expected.append([x, y, right - x, bottom - y])
		if rect == Rect2(402, 1004, 156, 112):
			keeper_count += 1
	assert_eq(context.collision_rectangles_subpx(), expected)
	assert_eq(keeper_count, 1, "region_props alone owns keeper collision")
	# These five accepted feet are inside the retained legacy district walls.
	# Continuous exteriors intentionally do not install those stale rectangles.
	for feet: Array in [[684, 388], [684, 640], [1116, 400], [1184, 626], [1010, 612]]:
		assert_true(context.body_is_walkable(_player_body(feet)), "no resurrected legacy wall")
	# Independent Rect2.has_point oracle over representative exact source edges.
	var mismatches: Array = []
	for rect: Rect2 in raw:
		for feet: Vector2 in [rect.position, rect.end, rect.position + rect.size * 0.5]:
			var body := [(roundi(feet.x * 1000)) - 12000, (roundi(feet.y * 1000)) - 33000]
			if context.body_is_walkable(body) != _source_player_walkable(body, raw):
				mismatches.append(body)
	assert_eq(mismatches, [], "compiled half-open point collision matches actual active source rectangles")


func test_continuous_sweep_cannot_tunnel_through_actual_posts_or_eight_pixel_rails() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	for feet_pair: Array in [
		[[1300, 390], [1340, 390]], [[948, 376], [948, 408]],
		[[2276, 668], [2276, 684]], [[2276, 788], [2276, 804]],
		[[1956, 1148], [1956, 1164]], [[2112, 1332], [2112, 1348]],
		[[1476, 1724], [1476, 1740]], [[1476, 1844], [1476, 1860]]]:
		var first := _player_body(feet_pair[0])
		var last := _player_body(feet_pair[1])
		assert_true(context.body_is_walkable(first), "clear source start")
		assert_true(context.body_is_walkable(last), "clear source finish")
		assert_false(context.segment_is_clear(first, last), "continuous sweep catches thin physical blocker")
		assert_false(context.segment_is_clear(last, first), "same blocker in reverse")
	assert_true(context.segment_is_clear(_player_body([1134, 344]), _player_body([1134, 704])),
		"pavilion's authored open axis stays walkable")
	assert_true(context.segment_is_clear(_player_body([2270, 736]), _player_body([2658, 736])),
		"north bridge's actual opening is traversable")


func test_half_open_boundary_and_fractional_outward_rounding_are_explicit() -> void:
	# Small mathematical fixtures isolate inclusivity from unrelated world trees.
	var rect := [10000, 20000, 16000, 8000]
	assert_true(Source._segment_hits_rectangle([0, 24000], [30000, 24000], rect))
	assert_true(Source._segment_hits_rectangle([10000, 19000], [10000, 29000], rect), "included left edge")
	assert_false(Source._segment_hits_rectangle([26000, 19000], [26000, 29000], rect), "excluded right edge")
	assert_false(Source._segment_hits_rectangle([0, 28000], [30000, 28000], rect), "excluded bottom edge")
	assert_true(Source._segment_hits_rectangle([0, 20000], [30000, 20000], rect), "included top edge")
	assert_false(Source._segment_hits_rectangle([27000, 19000], [26000, 20000], rect), "touch excluded corner")
	assert_true(Source._segment_hits_rectangle([9000, 19000], [10000, 20000], rect), "touch included corner")
	assert_false(Source._segment_hits_rectangle([30000, 30000], [30000, 30000], rect))
	assert_true(Source._segment_hits_rectangle([15000, 24000], [15000, 24000], rect))
	assert_eq(Source._rectangle_subpx([0.0004, 0.0006, 0.0012, 0.0012], [10, 20]),
		[10000, 20000, 2, 2], "global endpoints expand outwards to one millipixel")


func test_query_grammar_offsets_and_detached_values_cannot_rewrite_source() -> void:
	var context := Source.compile()
	assert_not_null(context)
	if context == null:
		return
	var before := context.snapshot()
	for invalid: Array in [[], [966000], [966000, 658000, 0], [966000.0, 658000], [true, 658000], [-1, 658000]]:
		assert_false(context.body_is_walkable(invalid))
		assert_false(context.segment_is_clear(invalid, [966000, 658000]))
	assert_false(context.body_is_walkable([966000, 658000], "unadmitted_actor"))
	assert_false(context.segment_is_clear([966000, 658000], [966000, 658000], "unadmitted_actor"))
	# Same body origin means different accepted feet for the actual actor sizes.
	assert_true(context.body_is_walkable([1296000, 349000], "player"))
	assert_false(context.body_is_walkable([1296000, 349000], "scout"))
	var actors := context.actor_definitions()
	actors["scout"]["patrol_body_subpx"][0][0] = 0
	actors.erase("herbalist")
	var rectangles := context.collision_rectangles_subpx()
	rectangles[0][0] = 0
	rectangles.clear()
	var entry := context.entry_body_subpx("spawn")
	entry[0] = 0
	var bounds := context.player_body_bounds_subpx()
	bounds[0] = 0
	var snapshot := context.snapshot()
	snapshot["actors"]["raider"]["speed_subpx_per_second"] = 0
	assert_eq(context.snapshot(), before, "all public mutable containers are detached copies")
	assert_eq(Source.Context.new().snapshot(), {})
	assert_false(Source.Context.new().body_is_walkable([966000, 658000]))


func _player_body(feet: Array) -> Array:
	return [int(feet[0]) * 1000 - 12000, int(feet[1]) * 1000 - 33000]


func _active_rectangles(template: Dictionary) -> Array[Rect2]:
	var landscape: Dictionary = template["continuous_landscape"]
	var result: Array[Rect2] = []
	for feature: Dictionary in landscape["solid_features"]:
		var rect: Array = feature["rect"]
		result.append(Rect2(rect[0], rect[1], rect[2], rect[3]))
	for rect: Array in landscape["water_blockers"]:
		result.append(Rect2(rect[0], rect[1], rect[2], rect[3]))
	for collection: Array in [template["region_props"], landscape["scenery"], landscape["landmark_props"]]:
		for prop: Dictionary in collection:
			for rect: Array in prop["blockers"]:
				result.append(Rect2(prop["position"][0] + rect[0], prop["position"][1] + rect[1], rect[2], rect[3]))
	return result


func _source_player_walkable(body_subpx: Array, rectangles: Array[Rect2]) -> bool:
	var body := Vector2(body_subpx[0], body_subpx[1]) / 1000.0
	if body.x < 8 or body.y < 8 or body.x > 3040 or body.y > 2004:
		return false
	var feet := body + Catalog.LOCAL_PLAYER_FOOT_OFFSET
	for rect: Rect2 in rectangles:
		if rect.has_point(feet):
			return false
	return true
