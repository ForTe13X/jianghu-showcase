extends GutTest
## Source geometry and compatibility checks, not rendered/model/controller evidence.
const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const Layout := preload("res://labs/skeleton_lab/presentation/continuous_field_layout.gd")
const Fields := preload("res://labs/skeleton_lab/presentation/eastern_fields_layout.gd")
const Bamboo := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")
const Source := preload("res://labs/world_tile_lab/qinghe_hex_region.gd")
## Exact pre-change supervised source export6436d3e1... golden values. These pin
## preservation only; runtime actions still read live source pools/encounters.
const _PROTECTED := {
	"id": "encounter_tile.qinghe.eastern_fields_compound",
	"local_definition_id": "tile.qinghe.eastern_fields",
	"local_profile": "escort_farmland",
	"biome_profile": "escort_farmland",
	"biome_seed": 89023,
	"world_size": [3072, 2048],
	"district_origin": [680, 384],
	"player_spawn": [326, 270],
	"actions": [
		{
			"detail": "镖师说最后一车账册没有出城，乱军来时被人拖进了后院。",
			"id": "talk",
			"kind": "narrative",
			"label": "问镖师",
			"position": [186, 234]
		},
		{
			"detail": "车轴是从内侧砍断的；散落的封签来自镖局地下库。",
			"id": "explore",
			"kind": "narrative",
			"label": "查看翻车",
			"position": [286, 214]
		},
		{
			"detail": "留粮尚存，可取两份清河烧饼；田庄各处共用存粮与搜寻间隔。",
			"id": "loot",
			"kind": "scavenge",
			"label": "翻查粮房",
			"position": [352, 238]
		}
	],
	"actors": [
		{
			"awareness": 0,
			"name": "负伤镖师",
			"patrol": [
				[178, 224]
			],
			"position": [178, 224],
			"role": "neutral",
			"speed": 0,
			"texture": "res://labs/skeleton_lab/assets/sprites/a_he.png"
		}
	],
	"wilderness_actions": [
		{
			"detail": "褪色里程刻痕证明这里曾是镖路驿口，东侧田埂仍留着换马桩。",
			"id": "trail_clue",
			"kind": "narrative",
			"label": "核对里程碑",
			"position": [640, 640],
			"space": "region"
		},
		{
			"detail": "留粮尚存，可取两份清河烧饼；田庄各处共用存粮与搜寻间隔。",
			"id": "wild_forage",
			"kind": "scavenge",
			"label": "检取田间留粮",
			"position": [480, 1248],
			"space": "region"
		},
		{
			"detail": "东郊梯田的道路、旧物与来往脚印，仍能辨认出这片地方的生活痕迹。",
			"id": "local_clue_1",
			"kind": "narrative",
			"label": "察看东郊梯田",
			"position": [640, 512],
			"space": "region"
		},
		{
			"detail": "镖路驿院的道路、旧物与来往脚印，仍能辨认出这片地方的生活痕迹。",
			"id": "local_clue_2",
			"kind": "narrative",
			"label": "察看镖路驿院",
			"position": [1536, 1024],
			"space": "region"
		},
		{
			"detail": "水渠石桥的道路、旧物与来往脚印，仍能辨认出这片地方的生活痕迹。",
			"id": "local_clue_3",
			"kind": "narrative",
			"label": "察看水渠石桥",
			"position": [2432, 1536],
			"space": "region"
		},
		{
			"area_id": "keeper_hut",
			"detail": "纸页记着雨后山路的塌方、渡沟与行人去向；此处屋舍和外面的道路同属这一片地方。",
			"id": "keeper_notes",
			"kind": "narrative",
			"label": "翻看守路札记",
			"position": [320, 160],
			"space": "region"
		}
	],
	"wilderness_actors": [],
	"interiors": {
		"keeper_hut": {
			"blockers": [
				[0, 0, 640, 48],
				[0, 48, 32, 368],
				[608, 48, 32, 368],
				[32, 384, 248, 32],
				[360, 384, 248, 32],
				[80, 112, 96, 64],
				[432, 112, 96, 64],
				[280, 120, 80, 28]
			],
			"display_name": "守路人小舍",
			"entrance": [480, 1140],
			"floor_region": [0, 0, 64, 64],
			"floor_texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_floor_long64_a.png",
			"floor_tile_size": [64, 64],
			"north_wall_texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png",
			"player_spawn": [308, 344],
			"presentation_bounds": [0, -32, 640, 448],
			"props": [
				{
					"feet_anchor": [48, 58],
					"position": [80, 86],
					"size": [96, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_v1/keeper_bed96.png"
				},
				{
					"feet_anchor": [48, 58],
					"position": [432, 86],
					"size": [96, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_v1/keeper_hearth96.png"
				},
				{
					"feet_anchor": [40, 40],
					"position": [280, 92],
					"size": [80, 64],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_v1/keeper_desk80.png"
				},
				{
					"feet_anchor": [64, 80],
					"position": [0, -32],
					"size": [128, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [64, 80],
					"position": [128, -32],
					"size": [128, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [64, 80],
					"position": [256, -32],
					"size": [128, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [64, 80],
					"position": [384, -32],
					"size": [128, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [64, 80],
					"position": [512, -32],
					"size": [128, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [32, 75],
					"position": [0, -27],
					"size": [64, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [32, 75],
					"position": [0, 85],
					"size": [64, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [32, 75],
					"position": [0, 197],
					"size": [64, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [32, 75],
					"position": [0, 309],
					"size": [64, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [32, 75],
					"position": [576, -27],
					"size": [64, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [32, 75],
					"position": [576, 85],
					"size": [64, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [32, 75],
					"position": [576, 197],
					"size": [64, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [32, 75],
					"position": [576, 309],
					"size": [64, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [64, 24],
					"position": [16, 360],
					"size": [128, 32],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_beam128.png"
				},
				{
					"feet_anchor": [64, 24],
					"position": [144, 360],
					"size": [128, 32],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_beam128.png"
				},
				{
					"feet_anchor": [64, 24],
					"position": [368, 360],
					"size": [128, 32],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_beam128.png"
				},
				{
					"feet_anchor": [64, 24],
					"position": [496, 360],
					"size": [128, 32],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_beam128.png"
				},
				{
					"feet_anchor": [48, 75],
					"position": [272, 309],
					"size": [96, 96],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_doorframe96.png"
				}
			],
			"return_position": [468, 1168],
			"world_size": [640, 416]
		}
	},
	"edge_ports": [
		{
			"approach_points": [
				[84, 783],
				[8, 783]
			],
			"destination_port_id": "edge.qinghe.bamboo_road.east_fields",
			"destination_tile_id": "tile.qinghe.bamboo_road",
			"edge": "west",
			"edge_position": [8, 783],
			"entry_facing": "east",
			"entry_position": [84, 783],
			"id": "edge.qinghe.eastern_fields.west_bamboo"
		}
	]
}
const _KEEPER := {
	"blockers": [
		[18, 44, 156, 112]
	],
	"feet_anchor": [96.0, 158.4],
	"position": [384, 960],
	"size": [192, 176],
	"texture": "res://labs/skeleton_lab/assets/qinghe_town_v3/house_granary.png"
}


func test_public_recipe_is_closed_detached_and_cardinal_h0() -> void:
	var data := Fields.definition()
	assert_true(Fields.is_valid_definition(data))
	assert_eq(data["source_tile_id"], Fields.TILE_ID)
	assert_eq(data["world_size"], [3072, 2048])
	assert_eq(data["source_pixels_per_unit"], 16)
	assert_eq(data["legal_actor_height"], 0)
	assert_eq((data["source_anchors"] as Dictionary).size(), 10)
	assert_eq(data["source_anchors"]["IrrigationBridge"], [2432, 1536])
	assert_eq(data["source_anchors"]["KeeperReturn"], [468, 1168], "this imported source marker is the preserved body origin")
	assert_eq((data["render_entities"]["trunks"] as Array).size(), 60)
	assert_eq((data["crop_plots"] as Array).size(), 8)
	assert_eq((data["occluders"] as Array).size(), 64)
	assert_eq(data["source_geometry_binding"]["recipe_signature"],
		"sha256:9ce7ecfe40b8d94e09bf908f711d8a19401e80640c951a6b9efa32723dab4e6c")
	for key: String in ["schema_version", "source_pixels_per_unit", "legal_actor_height"]:
		var changed := data.duplicate(true)
		changed[key] = float(changed[key])
		assert_false(Fields.is_valid_definition(changed), "numeric type is part of the closed source DTO")
	data["occluders"][0]["source_rect"][0] = -999
	assert_true(Fields.is_valid_definition(Fields.definition()), "a consumer cannot mutate source/cache")
	data = Fields.definition()
	data["ignored"] = true
	assert_false(Fields.is_valid_definition(data))


func test_exact_current_source_actions_actors_pantry_room_and_ports_are_preserved() -> void:
	var source := Source.tile_definition(Fields.TILE_ID)
	var before := source.duplicate(true)
	var template := Catalog.template_for(Fields.TILE_ID, source)
	assert_true(Catalog.is_valid_template(template))
	assert_true(Fields.matches_template(template))
	for key: String in _PROTECTED:
		assert_eq(template[key], _PROTECTED[key], "preserved actual source field: " + key)
	assert_eq(template["region_props"], [_KEEPER], "no collage decals or duplicate keeper base")
	assert_eq(source, before, "projection never writes parent pools/identity/clock/RNG")
	assert_eq((template["actions"] as Array).size() + (template["wilderness_actions"] as Array).size(), 9)
	assert_eq((template["actors"] as Array).size(), 1)
	assert_eq(template["wilderness_actors"], [])
	assert_eq(Catalog.edge_ports(template), template["edge_ports"])
	assert_true(Catalog.edge_position_is_walkable(template, Vector2(84, 783)))


func test_live_source_pantry_depletion_changes_existing_detail_without_new_authority() -> void:
	var source := Source.tile_definition(Fields.TILE_ID)
	var stocked := Catalog.action_for(Fields.TILE_ID, "loot", source)
	source["resource_pools"]["grain"] = 0
	var before := source.duplicate(true)
	var template := Catalog.template_for(Fields.TILE_ID, source)
	var depleted := Catalog.action_for(Fields.TILE_ID, "loot", source)
	assert_true(Catalog.is_valid_template(template))
	assert_ne(depleted["detail"], stocked["detail"], "baseline prose cannot override live parent stock")
	for key: String in ["id", "kind", "position", "label"]:
		assert_eq(depleted[key], stocked[key])
	assert_eq(template["eastern_fields_layout"], Fields.definition())
	assert_eq(source, before)
	for key: String in ["actions", "wilderness_actions"]:
		for action_v: Variant in template[key] as Array:
			assert_ne(action_v["kind"], "battle", "empty parent encounters cannot become an invented fight")


func test_water_bridge_and_source_collision_partition_agree_at_the_actual_named_bridge() -> void:
	var template := Catalog.template_for(Fields.TILE_ID)
	var data := template["continuous_landscape"] as Dictionary
	assert_eq(data["schema"], 3)
	assert_eq(data["cell_size"], 32)
	assert_eq((data["water_cells"] as Array).size(), 257)
	assert_eq((data["bridge_cells"] as Array).size(), 24)
	assert_eq((data["water_blockers"] as Array).size(), 58)
	assert_eq((data["solid_features"] as Array).size(), 85)
	assert_eq(data["scenery"], [], "real authored3D vegetation replaces random2D sprite fillers")
	assert_eq(data["landmark_props"], [])
	var water: Dictionary = {}
	var bridges: Dictionary = {}
	var blocked: Dictionary = {}
	for cell_v: Variant in data["water_cells"] as Array:
		water[Vector2i(cell_v[0], cell_v[1])] = true
	for cell_v: Variant in data["bridge_cells"] as Array:
		var cell := Vector2i(cell_v[0], cell_v[1])
		assert_true(water.has(cell))
		assert_false(bridges.has(cell))
		bridges[cell] = true
	for rect_v: Variant in data["water_blockers"] as Array:
		for x in range(int(rect_v[0]) / 32, (int(rect_v[0]) + int(rect_v[2])) / 32):
			var cell := Vector2i(x, int(rect_v[1]) / 32)
			assert_true(water.has(cell))
			assert_false(bridges.has(cell))
			assert_false(blocked.has(cell))
			blocked[cell] = true
	assert_eq(blocked.size() + bridges.size(), water.size())
	var blockers := _blockers(template)
	for point: Vector2 in [Vector2(2432, 1536), Vector2(2528, 864), Vector2(640, 512),
			Vector2(1536, 1024), Vector2(480, 1140), Vector2(480, 1201)]:
		assert_true(_clear(point, blockers), "legal H0 standing point%s" % point)
	for point: Vector2 in [Vector2(2432, 1440), Vector2(2432, 1476), Vector2(2528, 834),
			Vector2(480, 1060), Vector2(1536, 700), Vector2(1376, 272)]:
		assert_false(_clear(point, blockers), "water/rail/closedbase/trunk stays occupied%s" % point)


func test_compound_gates_are_real_holes_and_crop_banks_are_occupied_without_height_rules() -> void:
	var template := Catalog.template_for(Fields.TILE_ID)
	var blockers := _blockers(template)
	for point: Vector2 in [Vector2(1192, 880), Vector2(1976, 1120), Vector2(1536, 1304)]:
		assert_true(_clear(point, blockers), "walkable gate opening%s" % point)
	for point: Vector2 in [Vector2(1192, 700), Vector2(1976, 800), Vector2(1700, 1304)]:
		assert_false(_clear(point, blockers), "source wall outside opening%s" % point)
	var definition := Fields.definition()
	for crop_v: Variant in definition["crop_plots"] as Array:
		var crop := crop_v as Dictionary
		assert_false(_clear(_rect(crop["rect"] as Array).get_center(), blockers), "raised crop volume is not an actor plane")
	for bridge_v: Variant in definition["bridges"] as Array:
		assert_eq(bridge_v["height_subunits"], 0)
	assert_eq(definition["legal_actor_height"], 0)


func test_every_authored_route_real_actor_patrol_and_original_action_approach_is_clear() -> void:
	var template := Catalog.template_for(Fields.TILE_ID)
	var blockers := _blockers(template)
	var failure := ""
	for route_v: Variant in template["route_paths"] as Array:
		var points := route_v["points"] as Array
		for index in points.size() - 1:
			var start := _point(points[index] as Array)
			var finish := _point(points[index + 1] as Array)
			var steps := maxi(1, ceili(start.distance_to(finish) / 4.0))
			for step in steps + 1:
				var foot := start.lerp(finish, float(step) / steps)
				if not _clear(foot, blockers):
					failure = "blocked authored feet route at%s" % foot
	assert_eq(failure, "", failure)
	assert_true(Layout.patrols_clear(template, Catalog.LOCAL_ACTOR_FOOT_OFFSET))
	for key: String in ["actions", "wilderness_actions"]:
		for action_v: Variant in template[key] as Array:
			var action := action_v as Dictionary
			if action.get("area_id", "exterior") != "exterior":
				continue
			var origin := Vector2.ZERO if action.get("space", "district") == "region" \
				else _point(template["district_origin"] as Array)
			var foot := origin + _point(action["position"] as Array) + Vector2(0, 15)
			assert_true(_clear(foot, blockers), "actual body center can reach unchanged action: " + String(action["id"]))
	var spawn := _point(template["district_origin"] as Array) + _point(template["player_spawn"] as Array) + Vector2(12, 33)
	assert_true(_clear(spawn, blockers))


func test_authored_trunks_match_exact_visible_bases_and_leave_route_shoulders_clear() -> void:
	var data := Fields.definition()
	var template := Catalog.template_for(Fields.TILE_ID)
	var solids := template["continuous_landscape"]["solid_features"] as Array
	var seen: Dictionary = {}
	for index in 60:
		var tree := data["render_entities"]["trunks"][index] as Dictionary
		var position := _point(tree["position"] as Array)
		var size := _point(tree["base_size"] as Array)
		var base := Rect2(position - size * 0.5, size)
		assert_false(seen.has(tree["key"]))
		seen[tree["key"]] = true
		assert_eq(tree["semantic_node_name"], "Tree_%03d" % index)
		assert_eq(tree["trunk_node_name"], "Trunk_%03d" % index)
		assert_eq(tree["canopy_node_name"], "Canopy_%03d" % index)
		assert_eq(_rect(tree["source_base"] as Array), base)
		var matching := 0
		for solid_v: Variant in solids:
			if solid_v["id"] == tree["key"]:
				matching += 1
				assert_eq(_rect(solid_v["rect"] as Array), base)
		assert_eq(matching, 1, "each model trunk owns one source base")
		for route_v: Variant in data["routes"] as Array:
			var points := route_v["points"] as Array
			for point_index in points.size() - 1:
				var nearest := Geometry2D.get_closest_point_to_segment(position,
					_point(points[point_index] as Array), _point(points[point_index + 1] as Array))
				assert_gte(position.distance_to(nearest) - float(route_v["half_width"]) - maxf(size.x, size.y) * 0.5,
					12.0, "explicit trunks leave a12px shoulder beyond route paint")


func test_keeper_collision_is_owned_once_and_room_transition_remains_discrete() -> void:
	var template := Catalog.template_for(Fields.TILE_ID)
	var rect := Rect2(402, 1004, 156, 112)
	var matches := 0
	for blocker in _blockers(template):
		if blocker == rect:
			matches += 1
	assert_eq(matches, 1)
	assert_eq(template["interiors"], _PROTECTED["interiors"])
	assert_eq(template["interiors"]["keeper_hut"]["entrance"], [480, 1140])
	assert_eq(template["interiors"]["keeper_hut"]["return_position"], [468, 1168])


func test_altered_recipe_collision_route_identity_and_ignored_fields_fail_closed() -> void:
	var original := Catalog.template_for(Fields.TILE_ID)
	for key: String in ["water_cells", "bridge_cells", "water_blockers", "solid_features", "clearings"]:
		var changed := original.duplicate(true)
		changed["continuous_landscape"][key].pop_back()
		assert_false(Catalog.is_valid_template(changed), key)
		assert_false(Fields.matches_template(changed), "renderer cannot accept wrong collision")
	for key: String in ["eastern_fields_layout", "route_paths", "edge_ports", "region_props"]:
		var changed := original.duplicate(true)
		changed.erase(key)
		assert_eq(Fields.build(changed), {}, "missing input must not enter generic source fallback")
		assert_false(Fields.matches_template(changed))
	var changed := original.duplicate(true)
	changed["eastern_fields_layout"]["render_entities"]["trunks"][0]["position"][0] += 1
	assert_false(Catalog.is_valid_template(changed))
	changed = original.duplicate(true)
	changed["continuous_landscape"]["ignored"] = true
	assert_false(Catalog.is_valid_template(changed))
	changed = original.duplicate(true)
	changed["route_paths"][0]["points"][0][0] += 1
	assert_false(Catalog.is_valid_template(changed))
	changed = original.duplicate(true)
	changed["local_definition_id"] = "tile.qinghe.south_fields"
	assert_false(Fields.matches_template(changed))
	assert_false(Catalog.is_valid_template(changed), "authored geometry cannot be smuggled into another generic map")
	changed = original.duplicate(true)
	changed["local_locations"][2]["anchor"] = [2400, 1536]
	assert_false(Catalog.is_valid_template(changed))
	changed = original.duplicate(true)
	changed["region_props"][0]["blockers"] = []
	assert_false(Catalog.is_valid_template(changed))
	assert_eq(Fields.build({}), {})
	assert_false(Fields.matches_template({}))


func test_authored_and_generic_cache_copies_remain_independent_and_seventeen_keep_schema2() -> void:
	var original := Catalog.template_for(Fields.TILE_ID)
	var changed := original.duplicate(true)
	changed["continuous_landscape"]["solid_features"][0]["rect"][0] = -999
	changed["eastern_fields_layout"]["source_anchors"]["FieldNW"][0] = -999
	assert_eq(Catalog.template_for(Fields.TILE_ID), original)
	var count := 0
	for tile_id: String in Source.tile_ids():
		if tile_id == Fields.TILE_ID:
			continue
		var template := Catalog.template_for(tile_id)
		assert_false(template.has("eastern_fields_layout"))
		if tile_id == Bamboo.TILE_ID:
			assert_true(Bamboo.matches_template(template))
			assert_true(Catalog.is_valid_template(template))
			continue
		count += 1
		assert_eq(template["continuous_landscape"]["schema"], 2)
		assert_true(Catalog.is_valid_template(template))
	assert_eq(count, 17)


func _blockers(template: Dictionary) -> Array[Rect2]:
	var result: Array[Rect2] = []
	var data := template["continuous_landscape"] as Dictionary
	for feature_v: Variant in data["solid_features"] as Array:
		result.append(_rect(feature_v["rect"] as Array))
	for rect_v: Variant in data["water_blockers"] as Array:
		result.append(_rect(rect_v as Array))
	for prop_v: Variant in template["region_props"] as Array:
		var origin := _point(prop_v["position"] as Array)
		for rect_v: Variant in prop_v["blockers"] as Array:
			var rect := _rect(rect_v as Array)
			rect.position += origin
			result.append(rect)
	return result


func _clear(point: Vector2, blockers: Array[Rect2]) -> bool:
	for rect in blockers:
		if rect.has_point(point):
			return false
	return true


func _point(values: Array) -> Vector2:
	return Vector2(float(values[0]), float(values[1]))


func _rect(values: Array) -> Rect2:
	return Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))
