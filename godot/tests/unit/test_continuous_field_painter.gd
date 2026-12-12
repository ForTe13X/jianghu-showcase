extends GutTest
## Geometry/native-pixel checks for local ground presentation. These do not
## establish finished art or controller feel; Root owns fresh viewport review.

const Painter := preload("res://labs/skeleton_lab/presentation/continuous_field_painter.gd")
const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")


func _temple_fixture() -> Dictionary:
	var features: Array = []
	for rect: Array in [[156, 0, 398, 148], [0, 24, 142, 272], [560, 24, 128, 274],
			[54, 266, 148, 118], [490, 270, 148, 114]]:
		features.append({"kind": "temple", "rect": rect})
	# An unrelated natural solid inside free court space must still mask paving.
	features.append({"kind": "orchard", "rect": [320, 180, 32, 32]})
	return {"schema": 1, "cell_size": 32, "river": [], "water_cells": [[12, 6]],
		"bridge_cells": [], "water_blockers": [[384, 192, 32, 32]],
		"solid_features": features,
		"clearings": [{"kind": "temple", "rect": [-32, -32, 752, 448]},
			{"kind": "orchard", "rect": [768, -32, 752, 448]}], "scenery": []}


func test_paving_uses_real_clear_court_and_small_aprons_without_covering_solids_water_or_natural_place() -> void:
	var layout := _temple_fixture()
	var before := layout.duplicate(true)
	var painter := Painter.new()
	add_child_autofree(painter)
	painter.configure(layout, [])
	var paving := painter.get("_paving") as Array
	assert_gt(paving.size(), 0, "the real enclosed court still has visible paving")
	var area := 0.0
	var court_seen := false
	for piece_v: Variant in paving:
		var piece := piece_v as Dictionary
		var rect := piece["rect"] as Rect2
		area += rect.get_area()
		court_seen = court_seen or rect.intersects(Rect2(240, 168, 60, 84))
		assert_false(rect.intersects(Rect2(384, 192, 32, 32)), "exact water cells remain water")
		assert_false(rect.intersects(Rect2(800, 0, 688, 384)), "natural clearing gets no architectural rug")
		assert_false(rect.intersects(Rect2(0, 0, 140, 24)), "unused source corner remains original ground")
		for feature_v: Variant in layout["solid_features"] as Array:
			var values := feature_v["rect"] as Array
			assert_false(rect.intersects(Rect2(values[0], values[1], values[2], values[3])),
				"paving cannot erase any source solid, including another environment kind")
	assert_true(court_seen)
	assert_lt(area, 688.0 * 384.0 * 0.30, "a compact court is substantially smaller than the former full rug")
	assert_eq(layout, before, "presentation queries do not mutate source geometry")


func test_reconfigure_replaces_local_caches_and_native_ground_decals_do_not_paint_water() -> void:
	var template := Catalog.template_for("tile.qinghe.south_fields")
	var layout := template["continuous_landscape"] as Dictionary
	var before := template.duplicate(true)
	var painter := Painter.new()
	add_child_autofree(painter)
	painter.configure(layout, template["landscape_kit"]["field_patches"] as Array)
	var details := painter.get("_ground_details") as Array
	assert_gt(details.size(), 0, "actual countryside receives sparse admitted ground details")
	var atlas_size := Painter.GROUND_DETAILS.get_size()
	for detail_v: Variant in details:
		var detail := detail_v as Dictionary
		var destination := detail["destination"] as Rect2
		var source := detail["source"] as Rect2
		assert_eq(destination.size, Vector2(32, 32), "no rescaling of native32 detail cells")
		assert_eq(source.size, destination.size)
		assert_true(Rect2(Vector2.ZERO, atlas_size).encloses(source))
		for cell_v: Variant in layout["water_cells"] as Array:
			assert_false(destination.intersects(Rect2(Vector2(cell_v[0], cell_v[1]) * 32, Vector2(32, 32))))
	assert_eq(template, before)
	var blank := {"schema": 1, "cell_size": 32, "river": [], "water_cells": [],
		"bridge_cells": [], "water_blockers": [], "solid_features": [], "clearings": [], "scenery": []}
	painter.configure(blank, [])
	assert_eq(painter.get("_water"), {})
	assert_eq(painter.get("_bridges"), {})
	assert_eq(painter.get("_paving"), [])
	assert_eq(painter.get("_ground_details"), [])


func test_furrow_endpoints_follow_the_authored_rounded_patch_instead_of_its_rectangular_box() -> void:
	var patch := {"rect": [0, 0, 352, 224], "corner_radius": 48}
	var native_cells := Painter._field_ground_cells(patch)
	assert_gt(native_cells.size(), 0)
	var transition_seen := false
	for tile_v: Variant in native_cells:
		var tile := tile_v as Dictionary
		var destination := tile["destination"] as Rect2
		var source := tile["source"] as Rect2
		assert_eq(destination.size, Vector2(16, 16), "soil uses native Town16, not rescaled Blender32")
		assert_eq(source.size, destination.size)
		assert_true(Rect2(0, 0, 352, 224).encloses(destination), "no field growth beyond original patch")
		transition_seen = transition_seen or source.position != Vector2.ZERO
	assert_true(transition_seen, "rounded edges use grass/soil transitions")
	var rows := Painter._field_rows(patch)
	assert_gt(rows.size(), 5)
	var first := rows[0] as Rect2
	var middle := rows[rows.size() / 2] as Rect2
	assert_gt(first.position.x, middle.position.x, "rounded corner shortens the first furrow")
	assert_lt(first.end.x, middle.end.x)
	for row_v: Variant in rows:
		var row := row_v as Rect2
		# Whole4px furrows and their highlights sit within the original soil.
		for point: Vector2 in [row.position, row.end,
				row.position + Vector2(-2, -2), row.end + Vector2(2, -2)]:
			assert_true(SkeletonEncounterRoutePainter.point_in_field_patch(point, patch))
	assert_eq(patch, {"rect": [0, 0, 352, 224], "corner_radius": 48})


func test_irregular_native_natural_cover_keeps_source_footprint_and_does_not_add_walk_blockers() -> void:
	for kind: String in ["orchard", "bamboo", "grave", "cliff"]:
		var feature := {"kind": kind, "rect": [100, 200, 398, 174]}
		var before := feature.duplicate(true)
		var instances := Painter.natural_instances(feature)
		assert_eq(instances, Painter.natural_instances(feature), "local placement is deterministic")
		assert_gt(instances.size(), 4)
		var quadrants: Dictionary = {}
		var sprite_rects: Array[Rect2] = []
		for prop_v: Variant in instances:
			var prop := prop_v as Dictionary
			var size := Vector2(prop["size"][0], prop["size"][1])
			var origin := Vector2(prop["position"][0], prop["position"][1])
			var foot := origin + Vector2(prop["feet_anchor"][0], prop["feet_anchor"][1])
			assert_true(Rect2(100, 200, 398, 174).has_point(foot))
			quadrants[Vector2i(1 if foot.x >= 299 else 0, 1 if foot.y >= 287 else 0)] = true
			assert_eq(prop["blockers"], [])
			assert_eq(prop["solid_footprint"], Rect2(100, 200, 398, 174))
			if prop.has("source_rect"):
				assert_eq(size, Vector2(prop["source_rect"][2], prop["source_rect"][3]))
			else:
				assert_eq(size, (load(prop["texture"]) as Texture2D).get_size())
			sprite_rects.append(Rect2(origin, size))
		assert_eq(quadrants.size(), 4, "variation must not delete a whole part of the blocked grove")
		for y in range(208, 368, 16):
			for x in range(108, 492, 16):
				var covered := false
				for sprite_rect: Rect2 in sprite_rects:
					covered = covered or sprite_rect.has_point(Vector2(x, y))
				assert_true(covered, "native sprite envelopes cover the entire retained solid; alpha quality needs native review")
		assert_eq(feature, before)

func test_a_real_route_through_rounded_soil_stays_unplowed_with_fields_visible_on_both_sides() -> void:
	var patch := {"rect": [0, 0, 352, 224], "corner_radius": 48}
	var routes: Array = [{"half_width": 24.0, "points": [Vector2(176, -64), Vector2(176, 288)]}]
	var before := routes.duplicate(true)
	var corridor := Rect2(152, -64, 48, 352)
	var left_seen := false
	var right_seen := false
	for tile_v: Variant in Painter._field_ground_cells(patch, routes):
		var destination := tile_v["destination"] as Rect2
		assert_false(destination.intersects(corridor), "no soil cell may erase the native path below")
		left_seen = left_seen or destination.end.x < corridor.position.x
		right_seen = right_seen or destination.position.x > corridor.end.x
	assert_true(left_seen and right_seen, "route priority must not remove the entire field")
	var split_seen := false
	for row_v: Variant in Painter._field_rows(patch, routes):
		var row := row_v as Rect2
		assert_true(row.end.x < 152 or row.position.x > 200,
			"both furrows and their highlights stop before the actual road")
		split_seen = split_seen or (row.position.y > 80 and row.position.y < 160)
	assert_true(split_seen)
	assert_false(Painter._crop_is_clear(Vector2(176, 120), patch, routes))
	assert_true(Painter._crop_is_clear(Vector2(110, 120), patch, routes))
	assert_true(Painter._crop_is_clear(Vector2(240, 120), patch, routes))
	assert_eq(Painter._field_rows(patch), Painter._field_rows(patch, []), "existing two-argument consumers remain compatible")
	assert_eq(routes, before)
	# These are emission-geometry checks; fresh native render is still required.

func test_authored_fallbacks_show_every_occupied_source_base_without_an_opaque_district_rug() -> void:
	for kind: String in ["compound_wall", "closed_building_base", "raised_cultivated_bed",
			"existing_narrative_prop", "closed_storage_base", "bridge_rail", "tree_trunk"]:
		var dimensions := Vector2i(12, 12) if kind == "tree_trunk" else Vector2i(96, 24)
		if kind == "bridge_rail":
			dimensions.y = 6
		var feature := {"kind": kind, "rect": [100, 200, dimensions.x, dimensions.y]}
		var before := feature.duplicate(true)
		var texture := Painter.feature_texture(feature)
		assert_not_null(texture, "missing stage retains a visible semantic source-base cue")
		var image := texture.get_image()
		assert_eq(image.get_size(), dimensions + Vector2i(0, 32), "fallback registration retains the actual source footprint")
		assert_eq(image.get_pixel(0, 0).a, 0.0, "no opaque image rectangle covers unrelated ground")
		var invisible := 0
		for y in range(32, dimensions.y + 32):
			for x in dimensions.x:
				if image.get_pixel(x, y).a < 0.99:
					invisible += 1
		assert_eq(invisible, 0, "the whole occupied base remains visible, including thin rail and trunk colliders")
		assert_eq(feature, before, "fallback pixels cannot mutate source geometry or generate new blockers")


func test_crop_and_trunk_fallbacks_keep_their_semantics_instead_of_reusing_a_house_atlas() -> void:
	var crop := Painter.feature_texture({"kind": "raised_cultivated_bed", "rect": [0, 0, 96, 48]}).get_image()
	var upper_crop_pixels := 0
	for y in 32:
		for x in crop.get_width():
			if crop.get_pixel(x, y).a > 0.0:
				upper_crop_pixels += 1
	assert_eq(upper_crop_pixels, 0, "a crop bank has no invented roof or tall building silhouette")
	var tree := Painter.feature_texture({"kind": "tree_trunk", "rect": [0, 0, 16, 16]}).get_image()
	var upper_tree_pixels := 0
	for y in 32:
		for x in tree.get_width():
			if tree.get_pixel(x, y).a > 0.0:
				upper_tree_pixels += 1
	assert_gt(upper_tree_pixels, 0, "the exact small trunk base still carries a readable standing-tree cue")
