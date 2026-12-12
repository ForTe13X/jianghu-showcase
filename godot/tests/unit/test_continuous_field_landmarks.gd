extends GutTest
## Independent object/corridor geometry checks. Native visual quality and full
## expanded-map connectivity still require Root's integrated viewport/BFS gates.

const Landmarks := preload("res://labs/skeleton_lab/presentation/continuous_field_landmarks.gd")


func _point(values: Array) -> Vector2:
	return Vector2(float(values[0]), float(values[1]))


func _physical(prop: Dictionary) -> Rect2:
	var local := prop["blockers"][0] as Array
	return Rect2(_point(prop["position"] as Array) + Vector2(local[0], local[1]), Vector2(local[2], local[3]))


func _distance_to_segment(point: Vector2, start: Vector2, finish: Vector2) -> float:
	var delta := finish - start
	if delta.length_squared() == 0.0:
		return point.distance_to(start)
	return point.distance_to(start + delta * clampf((point - start).dot(delta) / delta.length_squared(), 0.0, 1.0))


func test_native_objects_own_small_bases_instead_of_blanket_zones() -> void:
	var zone := Rect2(100, 200, 400, 200)
	var expected := {
		"orchard": {"size": Vector2(64, 80), "base": Vector2(20, 14), "maximum": 14},
		"bamboo": {"size": Vector2(48, 64), "base": Vector2(10, 10), "maximum": 18},
		"grave": {"size": Vector2(48, 48), "base": Vector2(16, 10), "maximum": 15},
		"cliff": {"size": Vector2(128, 112), "base": Vector2(96, 32), "maximum": 3}}
	for kind: String in ["orchard", "bamboo", "grave", "cliff"]:
		var feature := {"kind": kind, "rect": [100, 200, 400, 200]}
		var props := Landmarks.build(feature, [], [])
		assert_gt(props.size(), 0, kind)
		assert_lte(props.size(), int(expected[kind]["maximum"]))
		var blocked_area := 0.0
		for prop_v: Variant in props:
			var prop := prop_v as Dictionary
			var origin := _point(prop["position"] as Array)
			var size := _point(prop["size"] as Array)
			assert_eq(size, expected[kind]["size"], "admitted native pixels are not resized")
			assert_gte(origin.x, 0.0)
			assert_gte(origin.y, 0.0)
			assert_eq((prop["blockers"] as Array).size(), 1)
			var base := _physical(prop)
			assert_eq(base.size, expected[kind]["base"])
			assert_true(zone.encloses(base))
			assert_true(zone.has_point(origin + _point(prop["feet_anchor"] as Array)))
			assert_false(prop.has("solid_footprint"), "no whole-zone fading/collision metadata")
			blocked_area += base.get_area()
			var texture := load(String(prop["texture"])) as Texture2D
			assert_not_null(texture)
			if prop.has("source_rect"):
				var source := prop["source_rect"] as Array
				assert_eq(Vector2(source[2], source[3]), size)
				assert_true(Rect2(Vector2.ZERO, texture.get_size()).encloses(
					Rect2(source[0], source[1], source[2], source[3])))
				if kind == "grave":
					assert_eq(String(prop["texture"]), Landmarks.GRAVE_MARKERS)
					assert_eq(texture.get_size(), Vector2(96, 96), "dedicated original48px steles, never Town lanterns")
					assert_has([0, 48], int(source[0]))
					assert_has([0, 48], int(source[1]))
			else:
				assert_eq(texture.get_size(), size)
		assert_lt(blocked_area, zone.get_area() * 0.16, "most natural-zone ground remains open")


func test_full_native_bases_clear_both_player_route_spaces_and_existing_npc_patrol() -> void:
	var routes: Array = [{"half_width": 24.0,
		"points": [Vector2(480, 0), Vector2(480, 900)]}]
	var patrols: Array = [{"half_width": 0.0,
		"points": [Vector2(180, 350), Vector2(750, 350)]}]
	var route_before := routes.duplicate(true)
	var patrol_before := patrols.duplicate(true)
	for kind: String in ["orchard", "bamboo", "grave", "cliff"]:
		var feature := {"kind": kind, "rect": [100, 100, 800, 600]}
		var props := Landmarks.build(feature, routes, patrols)
		assert_gt(props.size(), 0, "guards retain available placement space")
		for prop_v: Variant in props:
			var base := _physical(prop_v as Dictionary)
			assert_false(base.intersects(Rect2(456, 0, 48, 900)), "actual rendered route remains open")
			assert_false(base.intersects(Rect2(468, 33, 48, 900)), "actual player-foot route remains open")
			var radius := base.size.length() * 0.5
			assert_gt(_distance_to_segment(base.get_center(), Vector2(180, 350), Vector2(750, 350)),
				64.0 + radius, "the complete base clears the NPC's existing patrol, not just a sample point")
	assert_eq(routes, route_before)
	assert_eq(patrols, patrol_before)


func test_stationary_npc_and_guarded_or_narrow_zone_do_not_force_objects() -> void:
	var feature := {"kind": "grave", "rect": [100, 100, 180, 140]}
	var patrols: Array = [{"half_width": 0.0, "points": [Vector2(190, 170)]}]
	for prop_v: Variant in Landmarks.build(feature, [], patrols):
		var base := _physical(prop_v as Dictionary)
		assert_gt(base.get_center().distance_to(Vector2(190, 170)), 64.0 + base.size.length() * 0.5)
	var covered: Array = [{"half_width": 1000.0, "points": [Vector2(190, 0), Vector2(190, 600)]}]
	assert_eq(Landmarks.build(feature, covered, []), [], "no fallback object obstructs a fully guarded zone")
	assert_eq(Landmarks.build({"kind": "cliff", "rect": [100, 100, 42, 84]}, [], []), [],
		"do not shrink a128px outcrop or invent a32px small-rock source")
	assert_eq(Landmarks.build({"kind": "grave", "rect": [100, 100, 8, 8]}, [], []), [])


func test_malformed_input_refuses_without_casting_or_partial_output() -> void:
	for feature: Dictionary in [{}, {"kind": "temple", "rect": [0, 0, 200, 100]},
			{"kind": "grave", "rect": [0]}, {"kind": "grave", "rect": null},
			{"kind": "grave", "rect": [0, "x", 200, 100]},
			{"kind": "grave", "rect": [NAN, 0, 200, 100]},
			{"kind": "grave", "rect": [0, 0, INF, 100]},
			{"kind": "grave", "rect": [0, 0, -200, 100]},
			{"kind": "grave", "rect": [0, 0, 200, 0]}]:
		assert_eq(Landmarks.build(feature, [], []), [])
	var valid := {"kind": "grave", "rect": [100, 100, 400, 200]}
	for bad: Variant in [null, [], {"half_width": -1, "points": [Vector2.ZERO]},
			{"half_width": NAN, "points": [Vector2.ZERO]},
			{"half_width": 0, "points": []}, {"half_width": 0, "points": [[0, 0]]},
			{"half_width": 0, "points": [Vector2(INF, 0)]}]:
		assert_eq(Landmarks.build(valid, [bad], []), [])
		assert_eq(Landmarks.build(valid, [], [bad]), [])


func test_deterministic_outputs_are_independent_and_coordinates_are_not_rows_of_markers() -> void:
	var feature := {"kind": "grave", "rect": [100, 200, 400, 200]}
	var before := feature.duplicate(true)
	var first := Landmarks.build(feature, [], [])
	var retained := first.duplicate(true)
	assert_eq(first, Landmarks.build(feature, [], []))
	assert_gt(first.size(), 4)
	var xs: Dictionary = {}
	var ys: Dictionary = {}
	for prop_v: Variant in first:
		var point := prop_v["position"] as Array
		xs[point[0]] = true
		ys[point[1]] = true
	assert_gt(xs.size(), first.size() / 2)
	assert_gt(ys.size(), first.size() / 2, "independent positions do not reuse a few grave rows")
	first[0]["position"][0] = -999
	first[0]["blockers"][0][2] = 999
	assert_eq(Landmarks.build(feature, [], []), retained)
	assert_eq(feature, before)


func test_original_native_grave_pixels_match_all_four_calibrated_feet_and_base_contacts() -> void:
	assert_eq(FileAccess.get_sha256(Landmarks.GRAVE_MARKERS),
		"d650e79ddfd97d0647cdea288debbf0338127f6edaa506755eb82878331cdb5e",
		"the completed96px original is imported byte-exact, without pixel transforms")
	var image := Image.new()
	assert_eq(image.load_png_from_buffer(FileAccess.get_file_as_bytes(Landmarks.GRAVE_MARKERS)), OK)
	assert_eq(image.get_size(), Vector2i(96, 96))
	var expected_feet: Array[Vector2] = [Vector2(27, 42), Vector2(18, 42), Vector2(27, 30), Vector2(18, 29)]
	var expected_boxes: Array[Rect2i] = [Rect2i(15, 15, 24, 30), Rect2i(5, 16, 25, 29),
		Rect2i(15, 5, 24, 28), Rect2i(4, 8, 27, 24)]
	for variant in 4:
		var cell_origin := Vector2i(variant % 2 * 48, variant / 2 * 48)
		var minimum := Vector2i(48, 48)
		var maximum := Vector2i(-1, -1)
		for y in 48:
			for x in 48:
				if image.get_pixelv(cell_origin + Vector2i(x, y)).a > 0.0:
					minimum = Vector2i(mini(minimum.x, x), mini(minimum.y, y))
					maximum = Vector2i(maxi(maximum.x, x), maxi(maximum.y, y))
		var box := Rect2i(minimum, maximum - minimum + Vector2i.ONE)
		assert_eq(box, expected_boxes[variant], "native alpha bounds remain those of the original source")
		assert_gt(box.position.x, 0)
		assert_gt(box.position.y, 0)
		assert_lt(box.end.x, 48)
		assert_lt(box.end.y, 48)
		var foot := expected_feet[variant]
		assert_eq(box.end.y - int(foot.y), 3, "feet follow each actual stone's bottom, not a uniform empty row")
		var contact_pixels := 0
		for x in range(int(foot.x) - 8, int(foot.x) + 8):
			if image.get_pixelv(cell_origin + Vector2i(x, int(foot.y))).a > 0.0:
				contact_pixels += 1
		assert_gte(contact_pixels, 8, "the base spans visible ground-contact pixels; gaps inside a weathered stone are allowed")
	var seen: Dictionary = {}
	for index in 4:
		var feature := {"kind": "grave", "rect": [100 + index * 20, 200 + index * 20, 800, 400]}
		for prop_v: Variant in Landmarks.build(feature, [], []):
			var prop := prop_v as Dictionary
			var source := prop["source_rect"] as Array
			var variant := int(source[0]) / 48 + int(source[1]) / 48 * 2
			var foot := _point(prop["feet_anchor"] as Array)
			assert_eq(foot, expected_feet[variant])
			var base := prop["blockers"][0] as Array
			assert_eq(Rect2(base[0], base[1], base[2], base[3]), Rect2(foot - Vector2(8, 8), Vector2(16, 10)))
			seen[variant] = true
	assert_eq(seen.size(), 4, "all four original variants use their own calibrated contacts")
