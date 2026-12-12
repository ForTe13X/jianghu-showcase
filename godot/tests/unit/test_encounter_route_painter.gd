extends GutTest

const Painter := preload("res://labs/skeleton_lab/screens/encounter_route_painter.gd")


func _texture(size: int) -> Texture2D:
	var image := Image.create(size, size, false, Image.FORMAT_RGBA8)
	image.fill(Color.WHITE)
	return ImageTexture.create_from_image(image)


func _painter() -> SkeletonEncounterRoutePainter:
	var painter := Painter.new() as SkeletonEncounterRoutePainter
	add_child_autofree(painter)
	return painter


func test_legacy_16_keeps_quarter_samples_native_scale_and_existing_tint() -> void:
	var painter := _painter()
	var paths := [{"half_width": 1.0, "points": [Vector2(4, 0), Vector2(4, 32)]}]
	var tint := Color(0.8, 0.7, 0.6)
	painter.configure(_texture(64), Vector2(32, 32), paths, tint, 7)
	assert_eq(painter.cell_size(), 16)
	assert_eq(painter.painted_cell_count(), 4)
	assert_eq(painter.atlas_path(), Painter.ATLAS_PATH)
	assert_eq(painter.atlas_mask_at_cell(Vector2i.ZERO), 10,
		"legacy NW/SW samples remain4px inside the cell")
	assert_eq(painter.atlas_mask_at_cell(Vector2i(1, 0)), 15)
	var plan := painter.cell_plan_at(Vector2i.ZERO)
	assert_eq(plan["source"], Rect2(32, 32, 16, 16))
	assert_eq((plan["source"] as Rect2).size, (plan["destination"] as Rect2).size)
	assert_eq(plan["tint"], tint, "seed7 retains the old cell0 shade step0")
	assert_eq(painter.atlas_mask_at_cell(Vector2i(-1, 0)), -1)
	assert_eq(painter.cell_plan_at(Vector2i(2, 0)), {})


func test_continuous_native_ground_can_remove_per_cell_checker_shading_without_changing_masks() -> void:
	var painter := _painter()
	var paths := [{"half_width": 16.0, "points": [Vector2(0, 48), Vector2(128, 48)]}]
	painter.configure(_texture(64), Vector2(128, 128), paths, Color.WHITE, 17, false)
	for y in 8:
		for x in 8:
			assert_eq(painter.cell_plan_at(Vector2i(x, y))["tint"], Color.WHITE)
	assert_eq(painter.atlas_mask_at_cell(Vector2i(3, 2)), 0)


func test_continuous_native16_diagonal_and_curved_paths_share_every_visible_edge() -> void:
	var painter := _painter()
	var fixtures: Array = [
		[{"half_width": 7.5, "points": [Vector2(0, 8), Vector2(120, 120)]}],
		[{"half_width": 9.0, "points": [Vector2(0, 96), Vector2(24, 96),
			Vector2(48, 80), Vector2(64, 48), Vector2(96, 24), Vector2(128, 24)]}],
	]
	for paths: Array in fixtures:
		var before := paths.duplicate(true)
		painter.configure_continuous(_texture(64), Vector2(128, 128), paths, 17)
		assert_eq(painter.cell_size(), 16)
		assert_eq(painter.atlas_path(), Painter.ATLAS_PATH)
		var transition_seen := false
		var grass_seen := false
		for y in 8:
			for x in 8:
				var cell := Vector2i(x, y)
				var plan := painter.cell_plan_at(cell)
				var mask := int(plan["mask"])
				transition_seen = transition_seen or (mask > 0 and mask < 15)
				grass_seen = grass_seen or mask == 15
				assert_false(plan["field"])
				assert_eq(plan["tint"], Color.WHITE)
				assert_eq((plan["source"] as Rect2).size, Vector2(16, 16))
				assert_eq((plan["destination"] as Rect2).size, Vector2(16, 16))
				if x < 7:
					var east := painter.atlas_mask_at_cell(cell + Vector2i.RIGHT)
					assert_eq((mask >> 1) & 1, east & 1,
						"native16 adjoining north edge corners agree")
					assert_eq((mask >> 3) & 1, (east >> 2) & 1,
						"native16 adjoining south edge corners agree")
				if y < 7:
					var south := painter.atlas_mask_at_cell(cell + Vector2i.DOWN)
					assert_eq((mask >> 2) & 1, south & 1)
					assert_eq((mask >> 3) & 1, (south >> 1) & 1)
		assert_true(transition_seen, "each fixture contains actual road-to-grass boundaries")
		assert_true(grass_seen, "an all-path implementation cannot satisfy the fixture")
		assert_eq(paths, before, "native terrain composition never changes parent routes")


func test_continuous_mode_reuse_resets_masks_tint_and_compound_materials() -> void:
	var painter := _painter()
	var paths := [{"half_width": 1.0, "points": [Vector2(16, 0), Vector2(16, 64)]}]
	painter.configure_continuous(_texture(64), Vector2(64, 64), paths, 7)
	assert_eq(painter.atlas_mask_at_cell(Vector2i.ZERO), 5)
	assert_eq(painter.atlas_mask_at_cell(Vector2i(1, 0)), 10,
		"one edge-crossing fixture exercises both sides of the same world vertices")
	var tint := Color(0.8, 0.7, 0.6)
	painter.configure(_texture(64), Vector2(32, 32), paths, tint, 7)
	assert_eq(painter.atlas_mask_at_cell(Vector2i.ZERO), 15,
		"legacy quarter samples replace the previous continuous edge cache")
	assert_eq(painter.cell_plan_at(Vector2i.ZERO)["tint"], tint)
	painter.configure_compound(_texture(128), _texture(128), Vector2(64, 64), [],
		[{"rect": [0, 0, 64, 64], "corner_radius": 16}], _texture(64), [[16, 16]])
	assert_eq(painter.cell_size(), 32)
	assert_true(painter.cell_plan_at(Vector2i.ZERO)["field"])
	assert_eq(painter.crop_positions(), [[16, 16]])
	painter.configure_continuous(_texture(64), Vector2(16, 16), [], 999)
	assert_eq(painter.painted_cell_count(), 1)
	assert_eq(painter.atlas_mask_at_cell(Vector2i.ZERO), 15)
	assert_eq(painter.cell_plan_at(Vector2i.ZERO)["tint"], Color.WHITE)
	assert_false(painter.cell_plan_at(Vector2i.ZERO)["field"])
	assert_eq(painter.atlas_path(), Painter.ATLAS_PATH)
	assert_eq(painter.crop_positions(), [])
	assert_eq(painter.cell_plan_at(Vector2i(1, 0)), {}, "old larger mask cache cannot leak")
	painter.configure_continuous(_texture(64), Vector2(64, 64), paths, 7)
	assert_eq(painter.atlas_mask_at_cell(Vector2i.ZERO), 5,
		"another continuous configuration rebuilds from its own routes")


func test_compound_shared_vertices_keep_all_adjacent_wang_edge_bits_consistent() -> void:
	var painter := _painter()
	var paths := [{"half_width": 16.0, "points": [Vector2(128, 0), Vector2(128, 256)]}]
	var patches := [{"rect": [16, 16, 64, 224], "corner_radius": 16}]
	var before_paths := paths.duplicate(true)
	var before_patches := patches.duplicate(true)
	painter.configure_compound(_texture(128), _texture(128), Vector2(256, 256), paths, patches)
	assert_eq(painter.cell_size(), 32)
	assert_eq(painter.painted_cell_count(), 64)
	var field_seen := false
	var path_seen := false
	for y in 8:
		for x in 8:
			var cell := Vector2i(x, y)
			var plan := painter.cell_plan_at(cell)
			var mask := int(plan["mask"])
			field_seen = field_seen or bool(plan["field"])
			path_seen = path_seen or (not bool(plan["field"]) and mask != 15)
			assert_eq(plan["tint"], Color.WHITE, "compound uses continuous authored texture detail")
			assert_eq((plan["source"] as Rect2).size, Vector2(32, 32))
			assert_eq((plan["destination"] as Rect2).size, Vector2(32, 32))
			if x < 7:
				var east := painter.atlas_mask_at_cell(cell + Vector2i.RIGHT)
				assert_eq((mask >> 1) & 1, east & 1)
				assert_eq((mask >> 3) & 1, (east >> 2) & 1)
			if y < 7:
				var south := painter.atlas_mask_at_cell(cell + Vector2i.DOWN)
				assert_eq((mask >> 2) & 1, south & 1)
				assert_eq((mask >> 3) & 1, (south >> 1) & 1)
	assert_true(field_seen, "the fixture exercises cultivated soil")
	assert_true(path_seen, "the fixture exercises the unchanged route footprint")
	assert_eq(paths, before_paths)
	assert_eq(patches, before_patches)


func test_route_priority_cuts_a_grass_shoulder_through_an_overlapping_visual_patch() -> void:
	var painter := _painter()
	var paths := [{"half_width": 16.0, "points": [Vector2(128, 0), Vector2(128, 256)]}]
	var patches := [{"rect": [0, 0, 256, 256], "corner_radius": 32}]
	painter.configure_compound(_texture(128), _texture(128), Vector2(256, 256), paths, patches)
	var west := painter.cell_plan_at(Vector2i(3, 3))
	var east := painter.cell_plan_at(Vector2i(4, 3))
	assert_false(west["field"])
	assert_false(east["field"])
	assert_eq(west["atlas_path"], Painter.COMPOUND_DIRT_ATLAS)
	assert_eq(west["mask"], 5, "west grass and east route retain their shared vertex values")
	assert_eq(east["mask"], 10)
	assert_true(painter.cell_plan_at(Vector2i(0, 3))["field"],
		"cultivation remains visible well beyond the route shoulder")


func test_field_edges_round_the_authored_rectangle_without_mutating_it() -> void:
	var patch := {"rect": [32, 32, 192, 192], "corner_radius": 48}
	var before := patch.duplicate(true)
	assert_false(Painter.point_in_field_patch(Vector2(32, 32), patch))
	assert_true(Painter.point_in_field_patch(Vector2(80, 32), patch))
	assert_true(Painter.point_in_field_patch(Vector2(128, 128), patch))
	assert_false(Painter.point_in_field_patch(Vector2(224, 128), patch))
	var painter := _painter()
	painter.configure_compound(_texture(128), _texture(128), Vector2(256, 256), [], [patch])
	assert_eq(painter.cell_plan_at(Vector2i(1, 1))["mask"], 7,
		"only the lower-right corner enters the rounded clearing")
	assert_eq(patch, before)


func test_reconfigure_restores_legacy_mode_and_replaces_cached_compound_cells() -> void:
	var painter := _painter()
	painter.configure_compound(_texture(128), _texture(128), Vector2(64, 64), [],
		[{"rect": [0, 0, 64, 64], "corner_radius": 16}])
	assert_eq(painter.painted_cell_count(), 4)
	painter.configure_compound(_texture(128), _texture(128), Vector2(32, 32), [], [])
	assert_eq(painter.painted_cell_count(), 1)
	assert_eq(painter.atlas_mask_at_cell(Vector2i.ZERO), 15)
	painter.configure(_texture(64), Vector2(16, 16), [], Color(0.5, 0.5, 0.5), 2)
	assert_eq(painter.cell_size(), 16)
	assert_eq(painter.atlas_path(), Painter.ATLAS_PATH)
	assert_false(painter.cell_plan_at(Vector2i.ZERO)["field"])
	assert_eq(painter.cell_plan_at(Vector2i.ZERO)["tint"], Color(0.5, 0.5, 0.5))


func test_runtime_compound_atlases_are_native_opaque_and_share_the_same_grass_tile() -> void:
	var images: Array[Image] = []
	for path: String in [Painter.COMPOUND_DIRT_ATLAS, Painter.COMPOUND_FIELD_ATLAS]:
		assert_true(ResourceLoader.exists(path, "Texture2D"), path)
		var texture := load(path) as Texture2D
		assert_not_null(texture, path)
		if texture == null:
			return
		assert_eq(texture.get_size(), Vector2(128, 128), "sixteen native32 cells")
		var image := texture.get_image()
		var opaque := true
		for y in image.get_height():
			for x in image.get_width():
				opaque = opaque and image.get_pixel(x, y).a == 1.0
		assert_true(opaque, "ground never reveals a transparent checker backdrop")
		images.append(image)
	var equal_grass := true
	for y in 32:
		for x in 32:
			equal_grass = equal_grass and images[0].get_pixel(x + 96, y + 96) \
				== images[1].get_pixel(x + 96, y + 96)
	assert_true(equal_grass, "both material kits share one grass-only mask15 raster")
	var mismatch := ""
	for image_index in images.size():
		var image := images[image_index]
		for first in 16:
			for second in 16:
				if (first & 2) == ((second & 1) << 1) and (first & 8) == ((second & 4) << 1):
					for pixel in 32:
						if _atlas_pixel(image, first, Vector2i(31, pixel)) != _atlas_pixel(image, second, Vector2i(0, pixel)):
							mismatch = "atlas%d masks%d/%d horizontal edge%d" % [image_index, first, second, pixel]
				if ((first >> 2) & 3) == (second & 3):
					for pixel in 32:
						if _atlas_pixel(image, first, Vector2i(pixel, 31)) != _atlas_pixel(image, second, Vector2i(pixel, 0)):
							mismatch = "atlas%d masks%d/%d vertical edge%d" % [image_index, first, second, pixel]
	assert_eq(mismatch, "", "all256 compatible native edge pairs match exactly: " + mismatch)


func _atlas_pixel(image: Image, mask: int, pixel: Vector2i) -> Color:
	return image.get_pixel((mask % 4) * 32 + pixel.x, (mask / 4) * 32 + pixel.y)
