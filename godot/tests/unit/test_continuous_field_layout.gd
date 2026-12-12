extends GutTest

const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const Layout := preload("res://labs/skeleton_lab/presentation/continuous_field_layout.gd")
const Fields := preload("res://labs/skeleton_lab/presentation/eastern_fields_layout.gd")
const Bamboo := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")


func test_each_compound_has_shared_water_ground_and_native_scenery_without_source_changes() -> void:
	for tile_id: String in WorldQingheHexRegion.tile_ids():
		var source := WorldQingheHexRegion.tile_definition(tile_id)
		var before := source.duplicate(true)
		var template := Catalog.template_for(tile_id, source)
		var data := template["continuous_landscape"] as Dictionary
		assert_true(Catalog.is_valid_template(template), tile_id)
		assert_gt((data["water_cells"] as Array).size(), 200)
		assert_gt((data["bridge_cells"] as Array).size(), 20)
		if tile_id == Fields.TILE_ID:
			assert_true(Fields.matches_template(template))
			assert_eq(data["scenery"], [], "authored3D source owns60actualtrunks instead of random sprite filler")
			assert_eq((template["eastern_fields_layout"]["render_entities"]["trunks"] as Array).size(), 60)
		elif tile_id == Bamboo.TILE_ID:
			assert_true(Bamboo.matches_template(template))
			assert_eq(data["scenery"], [], "authored Bamboo replaces generic collage scenery")
			assert_gt((template["bamboo_road_layout"]["render_entities"]["trunks"] as Array).size(), 200)
		else:
			assert_gt((data["scenery"] as Array).size(), 80)
		assert_eq((data["clearings"] as Array).size(), 3)
		assert_eq(source, before)
		for prop_v: Variant in data["scenery"] as Array:
			var prop := prop_v as Dictionary
			assert_eq(prop["size"], [64, 80], "admitted atlas cells retain native pixels")
			assert_eq(prop["source_rect"][2], 64)
			assert_eq(prop["source_rect"][3], 80)
			assert_true(ResourceLoader.exists(prop["texture"], "Texture2D"))


func test_water_bridge_and_collision_partition_is_exact() -> void:
	var data := Catalog.template_for("tile.qinghe.south_fields")["continuous_landscape"] as Dictionary
	var water: Dictionary = {}
	var bridges: Dictionary = {}
	var blocked: Dictionary = {}
	for point_v: Variant in data["water_cells"] as Array:
		water[Vector2i(int(point_v[0]), int(point_v[1]))] = true
	for point_v: Variant in data["bridge_cells"] as Array:
		var cell := Vector2i(int(point_v[0]), int(point_v[1]))
		assert_true(water.has(cell), "a deck always crosses real water")
		assert_false(bridges.has(cell))
		bridges[cell] = true
	for rect_v: Variant in data["water_blockers"] as Array:
		var rect := rect_v as Array
		for x in range(int(rect[0]) / 32, (int(rect[0]) + int(rect[2])) / 32):
			var cell := Vector2i(x, int(rect[1]) / 32)
			assert_true(water.has(cell))
			assert_false(bridges.has(cell), "visible wood has no hidden water collider")
			assert_false(blocked.has(cell))
			blocked[cell] = true
	assert_eq(blocked.size() + bridges.size(), water.size(), "no phantom land or unblocked painted water")


func test_named_local_places_choose_their_own_environment_instead_of_foreign_backdrop_identity() -> void:
	var data := Catalog.template_for("tile.qinghe.south_fields")["continuous_landscape"] as Dictionary
	assert_eq(data["clearings"][0]["kind"], "orchard", "桑田小径 is a cultivated grove")
	assert_eq(data["clearings"][1]["kind"], "temple", "村塾旧院 uses admitted Chinese hall architecture")
	assert_eq(data["clearings"][2]["kind"], "stockade", "烧窑土场 uses a workyard, not another copied temple scene")


func test_tampered_decks_solids_or_ignored_fields_fail_closed_and_cached_copies_are_independent() -> void:
	var original := Catalog.template_for("tile.qinghe.south_fields")
	for key: String in ["water_cells", "bridge_cells", "water_blockers", "solid_features", "landmark_props", "scenery"]:
		var changed := original.duplicate(true)
		changed["continuous_landscape"][key].pop_back()
		assert_false(Catalog.is_valid_template(changed), key)
	var changed := original.duplicate(true)
	changed["continuous_landscape"]["ignored_field"] = true
	assert_false(Catalog.is_valid_template(changed))
	changed = original.duplicate(true)
	changed["continuous_landscape"]["schema"] = 1.0
	assert_false(Catalog.is_valid_template(changed))
	changed = original.duplicate(true)
	changed["continuous_landscape"]["bridge_cells"][0][0] = -999
	assert_eq(Catalog.template_for("tile.qinghe.south_fields"), original, "cached output cannot be mutated by a consumer")
	changed = original.duplicate(true)
	changed.erase("landscape_kit")
	assert_false(Catalog.is_valid_template(changed), "missing derived-layout dependency is a refusal, not an invalid dictionary access")
	assert_eq(Layout.build({}), {})


func test_malformed_primary_blockers_are_refused_before_derived_geometry_reads_them() -> void:
	var original := Catalog.template_for("tile.qinghe.south_fields")
	assert_true(Catalog.is_valid_template(original))
	for bad: Variant in [[0], {}, null, [0, 0, 64], [0, "x", 64, 64],
			[NAN, 0, 64, 64], [0, INF, 64, 64], [0, 0, 0, 64], [0, 0, -1, 64]]:
		var changed := original.duplicate(true)
		changed["blockers"] = [bad]
		assert_false(Catalog.is_valid_template(changed), "invalid source rectangle must return false without indexing its elements")
	assert_eq(Catalog.template_for("tile.qinghe.south_fields"), original)


func test_expanded_map_requires_derived_landscape_while_original_seven_templates_still_validate() -> void:
	var expanded := Catalog.template_for("tile.qinghe.south_fields")
	assert_true(Catalog.is_valid_template(expanded))
	expanded.erase("continuous_landscape")
	assert_false(Catalog.is_valid_template(expanded), "missing expanded geometry must not fall back to old paintings and blanket colliders")
	for source_id: String in Catalog.TEMPLATES:
		var original := (Catalog.TEMPLATES[source_id] as Dictionary).duplicate(true)
		assert_false(original.has("local_definition_id"))
		assert_false(original.has("continuous_landscape"))
		assert_true(Catalog.is_valid_template(original), source_id)


func test_all_real_actor_feet_clear_complete_patrol_segments_and_solid_crossings_are_refused() -> void:
	for tile_id: String in WorldQingheHexRegion.tile_ids():
		var template := Catalog.template_for(tile_id)
		assert_true(Layout.patrols_clear(template, Catalog.LOCAL_ACTOR_FOOT_OFFSET), tile_id)
	var changed := Catalog.template_for("tile.qinghe.ruined_temple")
	for actor_v: Variant in changed["actors"] as Array:
		var actor := actor_v as Dictionary
		if String(actor["name"]) == "拾荒客":
			actor["patrol"] = [[470, 196], [512, 224], [448, 244]]
	assert_false(Catalog.is_valid_template(changed), "the old diagonal crosses the actual south-east foundation")


func test_malformed_patrol_inputs_refuse_before_scenery_rebuild_and_cache_includes_patrols() -> void:
	var original := Catalog.template_for("tile.qinghe.south_fields")
	for bad: Variant in [null, [], {}, {"patrol": null}, {"patrol": [[0]]},
			{"patrol": [[NAN, 0]]}, {"patrol": [[0, "x"]]}]:
		var changed := original.duplicate(true)
		changed["wilderness_actors"] = [bad]
		assert_false(Catalog.is_valid_template(changed), "bad patrol data cannot reach scenery generation")
		assert_eq(Layout.build(changed), {})
	var changed := original.duplicate(true)
	# Move a detached stationary patrol into an existing tree. The generator
	# must reserve that actual new position rather than return its old cache.
	var tree := original["continuous_landscape"]["scenery"][0] as Dictionary
	var position := Vector2(float(tree["position"][0]), float(tree["position"][1])) + Vector2(32, 70)
	changed["wilderness_actors"] = [{"space": "region", "patrol": [[position.x, position.y]]}]
	assert_ne(Layout.build(changed)["scenery"], original["continuous_landscape"]["scenery"])
	assert_eq(Catalog.template_for("tile.qinghe.south_fields"), original)
