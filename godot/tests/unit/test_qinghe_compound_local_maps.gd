extends GutTest

const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const Source := preload("res://labs/world_tile_lab/qinghe_hex_region.gd")
const Compound := preload("res://labs/skeleton_lab/qinghe_compound_local_maps.gd")
const MASS_GRAVE := "tile.qinghe.mass_grave"
const Fields := preload("res://labs/skeleton_lab/presentation/eastern_fields_layout.gd")
const Bamboo := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")


func test_every_source_hex_projects_a_substantial_compound_map_without_changing_source() -> void:
	assert_eq(Source.tile_ids().size(), 19)
	var route_shapes: Dictionary = {}
	var location_ids: Dictionary = {}
	for tile_id: String in Source.tile_ids():
		var source := Source.tile_definition(tile_id)
		var before := source.duplicate(true)
		var template := Catalog.template_for(tile_id, source)
		assert_true(Catalog.supports_tile(tile_id), tile_id)
		assert_true(Catalog.is_valid_template(template), tile_id)
		assert_eq(template["world_size"], [3072, 2048], tile_id)
		assert_gte((template["local_locations"] as Array).size(), 4, tile_id)
		assert_eq((template["extra_districts"] as Array).size(), 2, tile_id)
		assert_gte((template["route_paths"] as Array).size(), 8, tile_id)
		if tile_id == Fields.TILE_ID:
			assert_true(Fields.matches_template(template))
			assert_eq((template["region_props"] as Array).size(), 1, "only the preserved keeper remains a2D source prop")
			assert_eq((template["eastern_fields_layout"]["render_entities"]["trunks"] as Array).size(), 60)
		elif tile_id == Bamboo.TILE_ID:
			assert_true(Bamboo.matches_template(template))
			assert_eq((template["region_props"] as Array).size(), 1)
			assert_gt((template["bamboo_road_layout"]["render_entities"]["trunks"] as Array).size(), 200)
		else:
			assert_gte((template["region_props"] as Array).size()
				+ (template["continuous_landscape"]["scenery"] as Array).size(), 80, tile_id)
		assert_eq(source, before, "projection does not change initialization content")
		for district_v: Variant in template["extra_districts"] as Array:
			var district := district_v as Dictionary
			assert_true(ResourceLoader.exists(district["backdrop"], "Texture2D"))
			assert_eq((load(district["backdrop"]) as Texture2D).get_size(), Vector2(688, 384))
		for prop_v: Variant in template["region_props"] as Array:
			var prop := prop_v as Dictionary
			assert_false(String(prop["texture"]).contains("/candidates/"), "review-only candidates stay outside runtime")
			assert_true(ResourceLoader.exists(prop["texture"], "Texture2D"))
			assert_eq((load(prop["texture"]) as Texture2D).get_size(), _vector(prop["size"] as Array),
				"approved exterior objects retain native scale")
		route_shapes[JSON.stringify(template["route_paths"])] = true
		for location_v: Variant in template["local_locations"] as Array:
			var location := location_v as Dictionary
			assert_false(location_ids.has(location["id"]), "each map owns its own local place ids")
			location_ids[location["id"]] = true
		for key: String in ["actions", "wilderness_actions"]:
			for action_v: Variant in template[key] as Array:
				var action := action_v as Dictionary
				if action["kind"] == "battle":
					assert_has(source["encounter_tables"], action["encounter_id"], tile_id)
	assert_gte(route_shapes.size(), 12, "route bends and approaches vary beyond scenery tint")
	assert_eq(location_ids.size(), 19 * 4)


func test_mass_grave_keeps_its_real_engage_and_adds_explorable_hut_context() -> void:
	var template := Catalog.template_for(MASS_GRAVE)
	assert_eq(template["district_origin"], [680, 384])
	assert_eq(template["player_spawn"], [324, 270])
	var engage := Catalog.action_for(MASS_GRAVE, "engage")
	assert_eq(engage["encounter_id"], "enc.qinghe.grave_robbers")
	assert_eq(engage["actor_name"], "盗尸贼")
	assert_eq(engage.get("area_id", "exterior"), "exterior")
	var notes := Catalog.action_for(MASS_GRAVE, "keeper_notes")
	assert_eq(notes["kind"], "narrative")
	assert_eq(notes["area_id"], "keeper_hut")
	var hut := (template["interiors"] as Dictionary)["keeper_hut"] as Dictionary
	assert_eq(hut["display_name"], "守坟人小舍")
	assert_eq(hut["entrance"], [480, 1140])
	assert_eq(hut["return_position"], [468, 1168])
	assert_eq(hut["world_size"], [640, 416])
	assert_true(ResourceLoader.exists(hut["floor_texture"], "Texture2D"))
	for prop_v: Variant in hut["props"] as Array:
		assert_true(ResourceLoader.exists((prop_v as Dictionary)["texture"], "Texture2D"))


func test_live_source_filter_removes_foreign_or_retired_battles_without_making_new_authority() -> void:
	var source := Source.tile_definition(MASS_GRAVE)
	source["encounter_tables"] = []
	var template := Catalog.template_for(MASS_GRAVE, source)
	assert_true(Catalog.is_valid_template(template))
	assert_eq(Catalog.action_for(MASS_GRAVE, "engage", source), {})
	for key: String in ["actions", "wilderness_actions"]:
		for action_v: Variant in template[key] as Array:
			assert_ne((action_v as Dictionary)["kind"], "battle")
	var other_source := Source.tile_definition("tile.qinghe.bamboo_road")
	assert_eq(Catalog.template_for(MASS_GRAVE, other_source), {}, "a different parent tile is rejected")
	for tile_id: String in ["tile.qinghe.lower_river", "tile.qinghe.south_marsh"]:
		var wetland := Catalog.template_for(tile_id)
		assert_eq(wetland["biome_profile"], "burial_wetland")
		assert_eq(Catalog.action_for(tile_id, "engage"), {}, "new exploration cannot imply an unimplemented RT encounter")
	for tile_id: String in Source.tile_ids():
		if Source.LEGACY_TILE_IDS.has(tile_id):
			continue
		var exploratory := Catalog.template_for(tile_id)
		for key: String in ["actors", "wilderness_actors"]:
			for actor_v: Variant in exploratory[key] as Array:
				assert_ne((actor_v as Dictionary)["role"], "hostile", "new ring has no fake combat patrols")


func test_catalog_returns_independent_deep_copies() -> void:
	var first := Catalog.template_for(MASS_GRAVE)
	var expected := Catalog.template_for(MASS_GRAVE)
	first["route_paths"][0]["points"][0][0] = -999
	first["interiors"]["keeper_hut"]["player_spawn"][0] = -999
	first["extra_districts"][0]["blockers"][0][0] = -999
	first["landscape_kit"]["dirt_atlas"] = "res://not_the_authored_landscape.png"
	assert_eq(Catalog.template_for(MASS_GRAVE), expected)


func test_compound_landscape_is_native_scoped_scenery_and_fields_stay_outside_districts() -> void:
	for tile_id: String in Source.tile_ids():
		var source := Source.tile_definition(tile_id)
		var before := source.duplicate(true)
		var template := Catalog.template_for(tile_id, source)
		var kit := template["landscape_kit"] as Dictionary
		assert_eq(kit["id"], Compound.LANDSCAPE_KIT_ID)
		assert_eq(kit["cell_size"], 32)
		assert_eq((load(kit["dirt_atlas"]) as Texture2D).get_size(), Vector2(128, 128))
		assert_eq((load(kit["field_atlas"]) as Texture2D).get_size(), Vector2(128, 128))
		assert_eq((load(kit["crop_overlay"]) as Texture2D).get_size(), Vector2(64, 64))
		var patches := kit["field_patches"] as Array
		var crops := kit["crop_positions"] as Array
		if tile_id == Fields.TILE_ID:
			assert_eq(patches, [], "actual raised crop geometry is owned by the authored scene DTO")
			assert_eq(crops, [])
			assert_eq((template["eastern_fields_layout"]["crop_plots"] as Array).size(), 8)
		elif template["local_profile"] in ["escort_farmland", "town"]:
			assert_eq(patches.size(), 6)
			assert_gt(crops.size(), 0, "farm clearings visibly contain sparse native crops")
			assert_eq((kit["bank_patches"] as Array).size(), 3)
			for index in 3:
				var path := String(kit["bank_patches"][index])
				assert_true(ResourceLoader.exists(path, "Texture2D"))
				var bank := load(path) as Texture2D
				assert_not_null(bank)
				if bank != null:
					var footprint := template["region_blockers"][index] as Array
					assert_eq(bank.get_size(), Vector2(float(footprint[2]), float(footprint[3])),
						"every field landform is drawn once at its actual native size")
		else:
			assert_eq(patches, [], "cultivation does not leak into grave/cliff/woodland profiles")
			assert_eq(crops, [])
			assert_false(kit.has("bank_patches"), "farmland landforms do not replace the other biome scenery")
		var districts: Array[Rect2] = [Rect2(_vector(template["district_origin"] as Array), Vector2(688, 384))]
		for district_v: Variant in template["extra_districts"] as Array:
			var district := district_v as Dictionary
			districts.append(Rect2(_vector(district["origin"] as Array), Vector2(688, 384)))
		for patch_v: Variant in patches:
			var values := (patch_v as Dictionary)["rect"] as Array
			var rect := Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))
			for district in districts:
				assert_false(rect.intersects(district), "new soil cannot overwrite retained district composition")
		for position_v: Variant in crops:
			var position := _vector(position_v as Array)
			var in_clear_field := false
			for patch_v: Variant in patches:
				in_clear_field = in_clear_field or Compound.crop_placement_is_clear(position, patch_v as Dictionary, template)
			assert_true(in_clear_field, "crop raster fits inside soil with boundary/route/prop clearance")
		assert_eq(source, before, "landscape composition never changes parent source resources or encounters")


func test_validator_rejects_non_native_landscape_and_crops_over_routes_or_districts() -> void:
	var valid := Catalog.template_for("tile.qinghe.south_fields")
	for cell_size: Variant in [0, 16, 32.0, 64]:
		var bad := valid.duplicate(true)
		bad["landscape_kit"]["cell_size"] = cell_size
		assert_false(Catalog.is_valid_template(bad), "compound kit has an exact native32 contract")
	for key: String in ["dirt_atlas", "field_atlas", "crop_overlay"]:
		var bad := valid.duplicate(true)
		bad["landscape_kit"][key] = "res://candidates/not_runtime.png"
		assert_false(Catalog.is_valid_template(bad), "only the authored concrete runtime kit is supported")
	var bad := valid.duplicate(true)
	bad["landscape_kit"]["field_patches"][0]["rect"] = [704, 400, 128, 128]
	assert_false(Catalog.is_valid_template(bad), "fields cannot overlap native districts")
	bad = valid.duplicate(true)
	bad["landscape_kit"]["field_patches"][0]["corner_radius"] = 500
	assert_false(Catalog.is_valid_template(bad), "rounded radius must fit the patch")
	for position: Array in [[640, 816], [1004, 816], [384, 960], [3040, 2016]]:
		bad = valid.duplicate(true)
		bad["landscape_kit"]["crop_positions"] = [position]
		assert_false(Catalog.is_valid_template(bad), "decorations cannot cover routes/house/region edge")
	bad = valid.duplicate(true)
	bad["landscape_kit"]["crop_positions"].append(bad["landscape_kit"]["crop_positions"][0].duplicate())
	assert_false(Catalog.is_valid_template(bad), "duplicate crop draw positions are rejected")
	bad = Catalog.template_for(MASS_GRAVE)
	bad["landscape_kit"]["field_patches"] = valid["landscape_kit"]["field_patches"].duplicate(true)
	assert_false(Catalog.is_valid_template(bad), "grave profile does not silently become cultivated farmland")
	var legacy := (Catalog.TEMPLATES["tile.qinghe.bamboo_road"] as Dictionary).duplicate(true)
	assert_true(Catalog.is_valid_template(legacy), "old templates do not require the new optional kit")


func test_room_visual_overhang_does_not_expand_standing_or_collision_bounds() -> void:
	var valid := Catalog.template_for(MASS_GRAVE)
	var room := valid["interiors"]["keeper_hut"] as Dictionary
	room["presentation_bounds"] = [0, -32, 640, 448]
	room["props"].append({"texture": Compound.LANDSCAPE_ART + "keeper_bed96.png",
		"position": [192, -32], "size": [96, 96], "feet_anchor": [48, 58]})
	assert_true(Catalog.is_valid_template(valid), "north wall pixels may rise above the unchanged floor")
	var legacy := valid.duplicate(true)
	legacy["interiors"]["keeper_hut"].erase("presentation_bounds")
	assert_false(Catalog.is_valid_template(legacy), "legacy rooms still enclose prop pixels in physical bounds")
	for bounds: Array in [[0, -33, 640, 449], [0, -31.5, 640, 447.5],
			[-1, -32, 641, 448], [0, -32, 641, 448], [0, -32, 640, 449], [0, 1, 640, 415]]:
		var bad := valid.duplicate(true)
		bad["interiors"]["keeper_hut"]["presentation_bounds"] = bounds
		assert_false(Catalog.is_valid_template(bad), "visual overhang cannot move the other room edges")
	var bad := valid.duplicate(true)
	bad["interiors"]["keeper_hut"]["player_spawn"] = [320, -1]
	assert_false(Catalog.is_valid_template(bad), "visual wall space is not standing space")
	bad = valid.duplicate(true)
	bad["interiors"]["keeper_hut"]["blockers"].append([192, -32, 96, 32])
	assert_false(Catalog.is_valid_template(bad), "visual wall space cannot author an off-floor collider")
	bad = valid.duplicate(true)
	bad["interiors"]["keeper_hut"]["props"][-1]["blockers"] = [[0, 0, 32, 32]]
	assert_false(Catalog.is_valid_template(bad), "prop-local blockers cannot escape through visual bounds")
	bad = valid.duplicate(true)
	bad["interiors"]["keeper_hut"]["props"].append({
		"texture": Compound.LANDSCAPE_ART + "keeper_bed96.png", "position": [288, 320],
		"size": [96, 96], "blockers": [[0, 0, 64, 64]]})
	assert_false(Catalog.is_valid_template(bad), "a prop collider cannot enclose the physical spawn")
	bad = valid.duplicate(true)
	bad["interiors"]["keeper_hut"]["props"].append({
		"texture": Compound.LANDSCAPE_ART + "keeper_desk80.png", "position": [308, 360],
		"size": [80, 56], "blockers": [[4, 8, 32, 24]]})
	assert_false(Catalog.is_valid_template(bad), "prop collision checks the actual spawn foot, not its image corner")
	bad = valid.duplicate(true)
	bad["interiors"]["keeper_hut"]["blockers"].append([312, 368, 32, 24])
	assert_false(Catalog.is_valid_template(bad), "room and prop colliders share the same spawn foot")
	bad = valid.duplicate(true)
	bad["interiors"]["keeper_hut"]["player_spawn"] = [308, 390]
	assert_false(Catalog.is_valid_template(bad), "the whole body starts inside the physical walking margin")


func test_optional_bank_patches_have_complete_native_physical_footprints() -> void:
	var valid := Catalog.template_for("tile.qinghe.south_fields")
	assert_true(Catalog.is_valid_template(valid))
	var legacy := valid.duplicate(true)
	legacy["landscape_kit"].erase("bank_patches")
	assert_true(Catalog.is_valid_template(legacy), "existing landscape kits retain their fallback rock fill")
	for wrong: Variant in [[], [Compound.FARMLAND_BANK_TEXTURES[0]], "bank", {}, null]:
		var bad := valid.duplicate(true)
		bad["landscape_kit"]["bank_patches"] = wrong
		assert_false(Catalog.is_valid_template(bad), "one patch is required for each physical solid")
	for wrong_size: Array in [[0, 160], [-288, 160], [288.5, 160], [160, 288]]:
		var bad := valid.duplicate(true)
		bad["region_blockers"][0][2] = wrong_size[0]
		bad["region_blockers"][0][3] = wrong_size[1]
		assert_false(Catalog.is_valid_template(bad), "native patches cannot silently stretch or rotate")
	var bad := valid.duplicate(true)
	bad["landscape_kit"]["bank_patches"][0] = Compound.DEPTH_ART + "farmland_bank128.png"
	assert_false(Catalog.is_valid_template(bad), "rejected repeating art cannot substitute for an authored landform")
	bad = valid.duplicate(true)
	bad["landscape_kit"]["bank_patches"].append(Compound.FARMLAND_BANK_TEXTURES[0])
	assert_false(Catalog.is_valid_template(bad), "extra patches cannot invent another physical solid")
	bad = valid.duplicate(true)
	bad["landscape_kit"]["bank_stride"] = [0, 32]
	assert_false(Catalog.is_valid_template(bad), "unknown or obsolete kit fields are not ignored")
	bad = Catalog.template_for(MASS_GRAVE)
	bad["landscape_kit"]["bank_patches"] = Compound.FARMLAND_BANK_TEXTURES.duplicate()
	assert_false(Catalog.is_valid_template(bad), "the field bank material stays in farmland profiles")


func test_ground_decals_are_visual_only_and_cannot_hide_new_blockers() -> void:
	var valid := Catalog.template_for("tile.qinghe.south_fields")
	var decal := {"texture": Compound.LANDSCAPE_ART + "grass_tufts32.png",
		"position": [736, 320], "size": [32, 32], "feet_anchor": [16, 16],
		"blockers": [], "ground_decal": true}
	valid["region_props"].append(decal)
	assert_true(Catalog.is_valid_template(valid))
	var bad := valid.duplicate(true)
	bad["region_props"][-1]["blockers"] = [[8, 8, 16, 16]]
	assert_false(Catalog.is_valid_template(bad), "a ground-level decorative image cannot add hidden collision")
	for wrong: Variant in [1, "true", null]:
		bad = valid.duplicate(true)
		bad["region_props"][-1]["ground_decal"] = wrong
		assert_false(Catalog.is_valid_template(bad), "decal classification is a boolean")


func test_authored_edge_vegetation_keeps_route_ink_and_districts_clear() -> void:
	for tile_id: String in Source.tile_ids():
		var source := Source.tile_definition(tile_id)
		var before := source.duplicate(true)
		var template := Catalog.template_for(tile_id, source)
		var decals := 0
		var seen: Dictionary = {}
		var districts: Array[Rect2] = [Rect2(_vector(template["district_origin"]), Vector2(688, 384))]
		for district_v: Variant in template["extra_districts"] as Array:
			districts.append(Rect2(_vector((district_v as Dictionary)["origin"]), Vector2(688, 384)))
		for prop_v: Variant in template["region_props"] as Array:
			var prop := prop_v as Dictionary
			if not prop.get("ground_decal", false):
				continue
			decals += 1
			var bounds := Rect2(_vector(prop["position"]), _vector(prop["size"]))
			assert_eq(prop["blockers"], [], "low vegetation cannot block free exploration")
			assert_false(seen.has(bounds.position), "one native overlay per position")
			seen[bounds.position] = true
			for district in districts:
				assert_false(bounds.intersects(district), "district walls and their ground remain visible")
			for route_v: Variant in template["route_paths"] as Array:
				var route := route_v as Dictionary
				var points := route["points"] as Array
				for index in points.size() - 1:
					var nearest := Geometry2D.get_closest_point_to_segment(bounds.get_center(),
						_vector(points[index]), _vector(points[index + 1]))
					assert_gt(bounds.get_center().distance_to(nearest),
						float(route["half_width"]) + 16.0 + Vector2(16, 16).length(),
						"the full decal square leaves at least16px beyond route ink")
		if tile_id == Fields.TILE_ID:
			assert_eq(decals, 0, "whole-scene vegetation replaces old pasted ground decals")
			assert_true(Fields.matches_template(template))
		elif template["local_profile"] in ["escort_farmland", "town"]:
			assert_gt(decals, 0, "farmland has visible low edge transitions")
		else:
			assert_eq(decals, 0, "this authored farm skirt does not become every biome's layout")
		assert_eq(source, before)


func test_authored_route_corridors_clear_all_declared_scenery_footprints() -> void:
	for tile_id: String in Source.tile_ids():
		var template := Catalog.template_for(tile_id)
		var world_size := _vector(template["world_size"] as Array)
		var safe_bounds := Rect2(Vector2(8, 8), world_size - Vector2(16, 16))
		var blockers: Array[Rect2] = []
		var continuous := template["continuous_landscape"] as Dictionary
		if tile_id == Fields.TILE_ID:
			assert_eq(continuous["schema"], 3)
			assert_true(Fields.matches_template(template))
			_assert_authored_route_feet_clear(template)
			continue
		if tile_id == Bamboo.TILE_ID:
			assert_eq(continuous["schema"], 3)
			assert_true(Bamboo.matches_template(template))
			_assert_authored_route_feet_clear(template)
			continue
		assert_eq(continuous["schema"], 2)
		# Retained source rectangles are natural-object placement zones. Only
		# schema2 architecture, actual object bases and water are live solids.
		for feature_v: Variant in continuous["solid_features"] as Array:
			var feature := feature_v as Dictionary
			_append_blockers(blockers, [feature["rect"]], Vector2.ZERO)
		_append_blockers(blockers, continuous["water_blockers"] as Array, Vector2.ZERO)
		for collection: Array in [template["region_props"], continuous["landmark_props"], continuous["scenery"]]:
			for prop_v: Variant in collection:
				var prop := prop_v as Dictionary
				_append_blockers(blockers, prop["blockers"] as Array, _vector(prop["position"] as Array))
		var collision := ""
		for route_v: Variant in template["route_paths"] as Array:
			var route := route_v as Dictionary
			var corridor_radius := float(route["half_width"]) + 4.0
			var edge_port := Catalog.edge_port_for(template, String(route.get("edge_port_id", "")))
			var points := route["points"] as Array
			for index in points.size() - 1:
				var start := _vector(points[index] as Array)
				var finish := _vector(points[index + 1] as Array)
				var steps := maxi(1, ceili(start.distance_to(finish) / 4.0))
				for step in steps + 1:
					# Encounter walking uses its 24x36 sprite's feet, not image center.
					var foot := start.lerp(finish, float(step) / float(steps))
					if edge_port.is_empty():
						foot += Vector2(12, 33)
					var corridor := Rect2(foot - Vector2.ONE * corridor_radius,
						Vector2.ONE * corridor_radius * 2.0)
					var within_bounds := safe_bounds.encloses(corridor)
					if not edge_port.is_empty():
						# Only source-pinned edge stubs may paint beyond their one
						# matching boundary. All blockers and other bounds stay strict.
						within_bounds = safe_bounds.has_point(foot) \
							and corridor.position.y >= safe_bounds.position.y \
							and corridor.end.y <= safe_bounds.end.y \
							and (corridor.position.x >= safe_bounds.position.x if edge_port["edge"] == "east" \
								else corridor.end.x <= safe_bounds.end.x)
					if not within_bounds:
						collision = "%s corridor exceeds local world margin at%s" % [tile_id, foot]
					for blocker in blockers:
						var nearest := foot.clamp(blocker.position, blocker.end)
						if foot.distance_to(nearest) < corridor_radius:
							collision = "%s corridor radius%s at %s near %s" % [tile_id, corridor_radius, foot, blocker]
		assert_eq(collision, "", "full route width plus4px margin must clear collision: " + collision)


## Eastern and Bamboo authored paths are already accepted feet. Painted road
## width is not a standing radius: it may meet closed bases or an approved edge.
## Test every complete foot segment against the source's half-open live solids.
func _assert_authored_route_feet_clear(template: Dictionary) -> void:
	var layout := template["continuous_landscape"] as Dictionary
	var blockers: Array[Rect2] = []
	for feature_v: Variant in layout["solid_features"] as Array:
		_append_blockers(blockers, [feature_v["rect"]], Vector2.ZERO)
	_append_blockers(blockers, layout["water_blockers"] as Array, Vector2.ZERO)
	for collection: Array in [template["region_props"], layout["landmark_props"], layout["scenery"]]:
		for prop_v: Variant in collection:
			_append_blockers(blockers, prop_v["blockers"] as Array, _vector(prop_v["position"] as Array))
	var bounds := Rect2(Vector2(8, 8), _vector(template["world_size"] as Array) - Vector2(16, 16))
	var collision := ""
	for route_v: Variant in template["route_paths"] as Array:
		var points := route_v["points"] as Array
		assert_gte(points.size(), 2, "every authored source route has a complete foot segment")
		for index in points.size() - 1:
			var start := _vector(points[index] as Array)
			var finish := _vector(points[index + 1] as Array)
			# Rectangular bounds are convex, so both endpoints enclose the whole segment.
			if not bounds.has_point(start) or not bounds.has_point(finish):
				collision = "%s authored source segment exceeds bounds: %s -> %s" % [template["local_definition_id"], start, finish]
			for blocker in blockers:
				if _segment_hits_rect(start, finish, blocker):
					collision = "%s authored source segment intersects %s: %s -> %s" % [template["local_definition_id"], blocker, start, finish]
	assert_eq(collision, "", collision)


## Continuous half-open Rect2 collision; short corner clips cannot alias between samples.
func _segment_hits_rect(start: Vector2, finish: Vector2, rect: Rect2) -> bool:
	var first := 0.0
	var last := 1.0
	var delta := finish - start
	for axis in 2:
		if delta[axis] == 0.0:
			if start[axis] < rect.position[axis] or start[axis] >= rect.end[axis]: return false
			continue
		var entry := (rect.position[axis] - start[axis]) / delta[axis]
		var exit := (rect.end[axis] - start[axis]) / delta[axis]
		first = maxf(first, minf(entry, exit))
		last = minf(last, maxf(entry, exit))
		if first > last: return false
	for fraction: float in [(first + last) * 0.5, first, last]:
		if rect.has_point(start.lerp(finish, fraction)): return true
	return false


func _append_blockers(result: Array[Rect2], rectangles: Array, origin: Vector2) -> void:
	for rect_v: Variant in rectangles:
		var rect := rect_v as Array
		result.append(Rect2(origin + Vector2(float(rect[0]), float(rect[1])),
			Vector2(float(rect[2]), float(rect[3]))))


func _vector(point: Array) -> Vector2:
	return Vector2(float(point[0]), float(point[1]))


func test_validator_rejects_malformed_compound_geometry_and_unknown_areas() -> void:
	var valid := Catalog.template_for(MASS_GRAVE)
	var bad := valid.duplicate(true)
	bad["route_paths"][0]["points"][0] = [INF, 64]
	assert_false(Catalog.is_valid_template(bad), "nonfinite route points")
	bad = valid.duplicate(true)
	bad["route_paths"][0]["half_width"] = 0
	assert_false(Catalog.is_valid_template(bad), "zero-width route")
	bad = valid.duplicate(true)
	bad["region_blockers"].append([3060, 2000, 128, 128])
	assert_false(Catalog.is_valid_template(bad), "outside region blocker")
	bad = valid.duplicate(true)
	bad["extra_districts"][0]["size"] = [1376, 768]
	assert_false(Catalog.is_valid_template(bad), "native district art cannot be enlarged")
	bad = valid.duplicate(true)
	bad["local_locations"][1]["id"] = bad["local_locations"][0]["id"]
	assert_false(Catalog.is_valid_template(bad), "duplicate local location")
	bad = valid.duplicate(true)
	bad["local_locations"][0]["anchor"] = [3000, 1900]
	assert_false(Catalog.is_valid_template(bad), "anchor outside its place bounds")
	bad = valid.duplicate(true)
	bad["region_props"][0]["blockers"] = [[0, 0, 900, 900]]
	assert_false(Catalog.is_valid_template(bad), "prop footprint exceeds its native extent")
	bad = valid.duplicate(true)
	bad["interiors"]["keeper_hut"]["player_spawn"] = [16, 16]
	assert_false(Catalog.is_valid_template(bad), "interior spawn inside wall")
	bad = valid.duplicate(true)
	bad["wilderness_actions"][-1]["area_id"] = "unknown_room"
	assert_false(Catalog.is_valid_template(bad), "unknown local action area")
	bad = valid.duplicate(true)
	bad["actions"][0]["position"] = ["west", 32]
	assert_false(Catalog.is_valid_template(bad), "nonnumeric action coordinates")
	bad = valid.duplicate(true)
	bad["interiors"]["keeper_hut"]["entrance"] = [4000, 2000]
	assert_false(Catalog.is_valid_template(bad), "door outside parent region")
	for invalid_size: Array in [[0, 16], [0.5, 16], [16.5, 16], [16, 128]]:
		bad = valid.duplicate(true)
		bad["interiors"]["keeper_hut"]["floor_tile_size"] = invalid_size
		assert_false(Catalog.is_valid_template(bad), "native floor cells require positive whole pixel dimensions")
	for invalid_region: Array in [[33, 0, 16, 16], [32, 0, 32, 16], [32.5, 0, 16, 16]]:
		bad = valid.duplicate(true)
		bad["interiors"]["keeper_hut"]["floor_region"] = invalid_region
		assert_false(Catalog.is_valid_template(bad), "native floor region must identify one aligned atlas cell")
