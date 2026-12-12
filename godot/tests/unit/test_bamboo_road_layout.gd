extends GutTest
## Actual source compatibility and authored H0 collision checks only.
## Not imported-model, manual-input, visual acceptance or realtime combat evidence.
const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const Layout := preload("res://labs/skeleton_lab/presentation/continuous_field_layout.gd")
const Bamboo := preload("res://labs/skeleton_lab/presentation/bamboo_road_layout.gd")
const Eastern := preload("res://labs/skeleton_lab/presentation/eastern_fields_layout.gd")
const Source := preload("res://labs/world_tile_lab/qinghe_hex_region.gd")
## Preserved fields from the actual closed default-source export b0ec04a4...ee4a.
## These are compatibility expectations; live actions never read this fixture.
const _PROTECTED := {
	"id": "encounter_tile.qinghe.bamboo_road_compound",
	"local_definition_id": "tile.qinghe.bamboo_road",
	"local_profile": "bamboo_pass",
	"biome_profile": "bamboo_pass",
	"biome_seed": 11368,
	"world_size": [
		3072,
		2048
	],
	"district_origin": [
		680,
		384
	],
	"player_spawn": [
		286,
		274
	],
	"actions": [
		{
			"detail": "采药人压低声音：前方竹影不随风动，多半有人伏在石栏后。",
			"id": "talk",
			"kind": "narrative",
			"label": "问路",
			"position": [
				242,
				206
			]
		},
		{
			"detail": "亭柱留有新磨出的绳痕，石阶旁还有被靴底压断的嫩竹。",
			"id": "explore",
			"kind": "narrative",
			"label": "察看石亭",
			"position": [
				454,
				150
			]
		},
		{
			"detail": "沿湿润背坡采竹笋、寻蛇胆。",
			"id": "forage",
			"kind": "scavenge",
			"label": "采集",
			"position": [
				194,
				248
			]
		},
		{
			"actor_name": "林间哨探",
			"detail": "主动踏入道口，逼暗处哨探现身。",
			"encounter_id": "enc.qinghe.bamboo_ambush",
			"id": "engage",
			"kind": "battle",
			"label": "逼出伏兵",
			"position": [
				446,
				190
			]
		}
	],
	"actors": [
		{
			"awareness": 0,
			"name": "采药人",
			"patrol": [
				[
					234,
					196
				],
				[
					268,
					210
				]
			],
			"position": [
				234,
				196
			],
			"role": "neutral",
			"speed": 10,
			"texture": "res://labs/skeleton_lab/assets/sprites/a_he.png"
		},
		{
			"awareness": 92,
			"name": "林间哨探",
			"patrol": [
				[
					430,
					176
				],
				[
					470,
					204
				],
				[
					414,
					224
				]
			],
			"position": [
				430,
				176
			],
			"role": "hostile",
			"speed": 22,
			"texture": "res://labs/skeleton_lab/assets/sprites/bailian_netter.png"
		}
	],
	"wilderness_actions": [
		{
			"detail": "泥路上的独轮车印在竹坡前折向林外，车辙里混着新鲜米糠。",
			"id": "trail_clue",
			"kind": "narrative",
			"label": "辨认车辙",
			"position": [
				640,
				640
			],
			"space": "region"
		},
		{
			"detail": "在南坡湿土间寻找野笋、菌子与止血草。",
			"id": "wild_forage",
			"kind": "scavenge",
			"label": "采野笋",
			"position": [
				480,
				1248
			],
			"space": "region"
		},
		{
			"actor_name": "巡林劫匪",
			"detail": "巡林劫匪沿南坡搜寻落单旅人。",
			"encounter_id": "enc.qinghe.bamboo_ambush",
			"id": "wild_engage",
			"kind": "battle",
			"label": "截住巡林劫匪",
			"position": [
				1928,
				1264
			],
			"space": "region"
		},
		{
			"detail": "竹道石亭的道路、旧物与来往脚印，仍能辨认出这片地方的生活痕迹。",
			"id": "local_clue_1",
			"kind": "narrative",
			"label": "察看竹道石亭",
			"position": [
				640,
				512
			],
			"space": "region"
		},
		{
			"detail": "背阴药坡的道路、旧物与来往脚印，仍能辨认出这片地方的生活痕迹。",
			"id": "local_clue_2",
			"kind": "narrative",
			"label": "察看背阴药坡",
			"position": [
				1536,
				1024
			],
			"space": "region"
		},
		{
			"detail": "路旁山祠的道路、旧物与来往脚印，仍能辨认出这片地方的生活痕迹。",
			"id": "local_clue_3",
			"kind": "narrative",
			"label": "察看路旁山祠",
			"position": [
				2432,
				1536
			],
			"space": "region"
		},
		{
			"area_id": "keeper_hut",
			"detail": "纸页记着雨后山路的塌方、渡沟与行人去向；此处屋舍和外面的道路同属这一片地方。",
			"id": "keeper_notes",
			"kind": "narrative",
			"label": "翻看守路札记",
			"position": [
				320,
				160
			],
			"space": "region"
		}
	],
	"wilderness_actors": [
		{
			"awareness": 104,
			"name": "巡林劫匪",
			"patrol": [
				[
					1912,
					1230
				],
				[
					2024,
					1230
				],
				[
					2024,
					1150
				],
				[
					1912,
					1150
				]
			],
			"position": [
				1912,
				1230
			],
			"role": "hostile",
			"space": "region",
			"speed": 24,
			"texture": "res://labs/skeleton_lab/assets/sprites/bailian_thug.png"
		}
	],
	"interiors": {
		"keeper_hut": {
			"blockers": [
				[
					0,
					0,
					640,
					48
				],
				[
					0,
					48,
					32,
					368
				],
				[
					608,
					48,
					32,
					368
				],
				[
					32,
					384,
					248,
					32
				],
				[
					360,
					384,
					248,
					32
				],
				[
					80,
					112,
					96,
					64
				],
				[
					432,
					112,
					96,
					64
				],
				[
					280,
					120,
					80,
					28
				]
			],
			"display_name": "守路人小舍",
			"entrance": [
				480,
				1140
			],
			"floor_region": [
				0,
				0,
				64,
				64
			],
			"floor_texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_floor_long64_a.png",
			"floor_tile_size": [
				64,
				64
			],
			"north_wall_texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png",
			"player_spawn": [
				308,
				344
			],
			"presentation_bounds": [
				0,
				-32,
				640,
				448
			],
			"props": [
				{
					"feet_anchor": [
						48,
						58
					],
					"position": [
						80,
						86
					],
					"size": [
						96,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_v1/keeper_bed96.png"
				},
				{
					"feet_anchor": [
						48,
						58
					],
					"position": [
						432,
						86
					],
					"size": [
						96,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_v1/keeper_hearth96.png"
				},
				{
					"feet_anchor": [
						40,
						40
					],
					"position": [
						280,
						92
					],
					"size": [
						80,
						64
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_v1/keeper_desk80.png"
				},
				{
					"feet_anchor": [
						64,
						80
					],
					"position": [
						0,
						-32
					],
					"size": [
						128,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [
						64,
						80
					],
					"position": [
						128,
						-32
					],
					"size": [
						128,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [
						64,
						80
					],
					"position": [
						256,
						-32
					],
					"size": [
						128,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [
						64,
						80
					],
					"position": [
						384,
						-32
					],
					"size": [
						128,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [
						64,
						80
					],
					"position": [
						512,
						-32
					],
					"size": [
						128,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_north_wall128.png"
				},
				{
					"feet_anchor": [
						32,
						75
					],
					"position": [
						0,
						-27
					],
					"size": [
						64,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [
						32,
						75
					],
					"position": [
						0,
						85
					],
					"size": [
						64,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [
						32,
						75
					],
					"position": [
						0,
						197
					],
					"size": [
						64,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [
						32,
						75
					],
					"position": [
						0,
						309
					],
					"size": [
						64,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [
						32,
						75
					],
					"position": [
						576,
						-27
					],
					"size": [
						64,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [
						32,
						75
					],
					"position": [
						576,
						85
					],
					"size": [
						64,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [
						32,
						75
					],
					"position": [
						576,
						197
					],
					"size": [
						64,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [
						32,
						75
					],
					"position": [
						576,
						309
					],
					"size": [
						64,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_corner64.png"
				},
				{
					"feet_anchor": [
						64,
						24
					],
					"position": [
						16,
						360
					],
					"size": [
						128,
						32
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_beam128.png"
				},
				{
					"feet_anchor": [
						64,
						24
					],
					"position": [
						144,
						360
					],
					"size": [
						128,
						32
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_beam128.png"
				},
				{
					"feet_anchor": [
						64,
						24
					],
					"position": [
						368,
						360
					],
					"size": [
						128,
						32
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_beam128.png"
				},
				{
					"feet_anchor": [
						64,
						24
					],
					"position": [
						496,
						360
					],
					"size": [
						128,
						32
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_beam128.png"
				},
				{
					"feet_anchor": [
						48,
						75
					],
					"position": [
						272,
						309
					],
					"size": [
						96,
						96
					],
					"texture": "res://labs/skeleton_lab/assets/compound_landscape_depth_v1/keeper_doorframe96.png"
				}
			],
			"return_position": [
				468,
				1168
			],
			"world_size": [
				640,
				416
			]
		}
	},
	"edge_ports": [
		{
			"approach_points": [
				[
					2964,
					687
				],
				[
					3040,
					687
				]
			],
			"destination_port_id": "edge.qinghe.eastern_fields.west_bamboo",
			"destination_tile_id": "tile.qinghe.eastern_fields",
			"edge": "east",
			"edge_position": [
				3040,
				687
			],
			"entry_facing": "west",
			"entry_position": [
				2964,
				687
			],
			"id": "edge.qinghe.bamboo_road.east_fields"
		}
	]
}
const _KEEPER := {"blockers": [[18, 44, 156, 112]], "feet_anchor": [96.0, 158.4], "position": [384, 960], "size": [192, 176], "texture": "res://labs/skeleton_lab/assets/qinghe_town_v3/house_granary.png"}


func test_recipe_is_detached_closed_cardinal_h0_and_binds_the_reviewed_source() -> void:
	var data := Bamboo.definition()
	assert_true(Bamboo.is_valid_definition(data))
	assert_eq(data["source_tile_id"], Bamboo.TILE_ID)
	assert_eq(data["world_size"], [3072, 2048])
	assert_eq(data["source_pixels_per_unit"], 16)
	assert_eq(data["legal_actor_height"], 0)
	assert_eq(data["pavilion"]["floor_rect"], [932, 392, 404, 192])
	assert_eq(data["pavilion"]["roof_eave_height_model_units"], 5.10)
	assert_eq(data["pavilion"]["roof_ridge_height_model_units"], 7.12)
	assert_eq(data["source_anchors"]["SourcePavilionInspect"], [1134, 534])
	assert_eq(data["source_anchors"]["SourcePavilionLocationClue"], [640, 512])
	assert_eq(data["source_anchors"]["SourcePlayerSpawnFeet"], [978, 691])
	assert_eq(data["source_geometry_binding"]["source_export_sha256"],
		"b0ec04a4ae059448f7fd1f66375263d3df443be2f61dd691263970ae3ed4ee4a")
	assert_eq(data["source_geometry_binding"]["recipe_signature"],
		"sha256:a3448fb75b8f6316ee5eddf895158aac83dee27304c804d992c599dd0457c56e")
	assert_false(data.has("source_contract"), "full baseline actors/actions/room are audit expectations, not runtime recipe authority")
	assert_eq(data["keeper_supplement"]["group_content"], "EMPTY_MARKER_NO_DUPLICATED_HUT_MESH")
	assert_eq((data["keeper_supplement"]["source_anchors_global"] as Dictionary).size(), 12)
	for key: String in ["schema_version", "source_pixels_per_unit", "legal_actor_height"]:
		var changed := data.duplicate(true)
		changed[key] = float(changed[key])
		assert_false(Bamboo.is_valid_definition(changed), "numeric types belong to the closed source DTO")
	data["occluders"][0]["source_rect"][0] = -999
	assert_true(Bamboo.is_valid_definition(Bamboo.definition()), "detached source dictionaries cannot alter source/cache")
	data = Bamboo.definition()
	data["ignored"] = true
	assert_false(Bamboo.is_valid_definition(data))


func test_actual_source_spawn_three_actors_eleven_actions_room_and_port_are_preserved() -> void:
	var source := Source.tile_definition(Bamboo.TILE_ID)
	var before := source.duplicate(true)
	var template := Catalog.template_for(Bamboo.TILE_ID, source)
	assert_true(Catalog.is_valid_template(template))
	assert_true(Bamboo.matches_template(template))
	for key: String in _PROTECTED:
		assert_eq(template[key], _PROTECTED[key], "actual source compatibility: " + key)
	assert_eq(template["region_props"], [_KEEPER])
	assert_eq(source, before, "the compiler never writes parent identity, stock, clock or RNG")
	assert_eq((template["actions"] as Array).size() + (template["wilderness_actions"] as Array).size(), 11)
	assert_eq((template["actors"] as Array).size() + (template["wilderness_actors"] as Array).size(), 3)
	assert_eq(Catalog.action_for(Bamboo.TILE_ID, "engage", source)["actor_name"], "林间哨探")
	assert_eq(Catalog.action_for(Bamboo.TILE_ID, "wild_engage", source)["actor_name"], "巡林劫匪")
	assert_true(Catalog.edge_position_is_walkable(template, Vector2(2964, 687)))
	assert_true(Catalog.edge_position_is_walkable(template, Vector2(3040, 687)))


func test_live_source_encounter_removal_is_respected_instead_of_replaying_baseline_actors() -> void:
	var source := Source.tile_definition(Bamboo.TILE_ID)
	source["encounter_tables"] = []
	source["resource_pools"]["bamboo_shoot"] = 0
	source["resource_pools"]["snake_gall"] = 0
	var before := source.duplicate(true)
	var template := Catalog.template_for(Bamboo.TILE_ID, source)
	assert_true(Catalog.is_valid_template(template))
	assert_true(Bamboo.matches_template(template))
	assert_eq(source, before)
	assert_eq((template["actors"] as Array).size(), 1)
	assert_eq(template["wilderness_actors"], [])
	for key: String in ["actions", "wilderness_actions"]:
		for action_v: Variant in template[key] as Array:
			assert_ne(action_v["kind"], "battle", "the source compiler cannot recreate a removed parent encounter")
	assert_eq(template["bamboo_road_layout"], Bamboo.definition())


func test_pavilion_has_a_real_h0_walkthrough_and_herb_slope_is_no_longer_a_temple() -> void:
	var template := Catalog.template_for(Bamboo.TILE_ID)
	var blockers := _blockers(template)
	for foot: Vector2 in [Vector2(1134, 344), Vector2(1134, 392), Vector2(1134, 488),
			Vector2(1134, 534), Vector2(1134, 584), Vector2(1134, 704), Vector2(640, 512),
			Vector2(1536, 1024), Vector2(2432, 1536), Vector2(978, 691)]:
		assert_true(_clear(foot, blockers), "legal source H0 point%s" % foot)
	var recipe := Bamboo.definition()
	for rect_v: Variant in recipe["pavilion"]["posts"] as Array:
		assert_false(_clear(_rect(rect_v as Array).get_center(), blockers), "each visible pillar base is occupied")
	for rect_v: Variant in recipe["pavilion"]["benches"] as Array:
		assert_false(_clear(_rect(rect_v as Array).get_center(), blockers), "stone benches cannot be walked through")
	assert_false(_clear(Vector2(2432, 1480), blockers), "small altar is occupied but its approach is open")
	assert_false(_clear(Vector2(1352, 900), blockers), "herb bed occupies its visible base")
	for feature_v: Variant in template["continuous_landscape"]["solid_features"] as Array:
		assert_ne(feature_v["kind"], "temple", "borrowed temple solids were explicitly replaced")
	assert_eq(template["continuous_landscape"]["scenery"], [])
	assert_eq(template["continuous_landscape"]["landmark_props"], [])


func test_explicit_water_and_bridge_cells_partition_collision_without_implicit_route_carving() -> void:
	var template := Catalog.template_for(Bamboo.TILE_ID)
	var data := template["continuous_landscape"] as Dictionary
	assert_eq(data["schema"], 3)
	assert_eq((data["water_cells"] as Array).size(), 339, "preserved source river centreline and width")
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
	for bridge_v: Variant in Bamboo.definition()["bridges"] as Array:
		assert_eq(bridge_v["height_subunits"], 0)
		assert_true(_clear(_rect(bridge_v["walk_surface"] as Array).get_center(), blockers))
		for rail_v: Variant in bridge_v["rail_solids"] as Array:
			assert_false(_clear(_rect(rail_v as Array).get_center(), blockers))


func test_every_authored_route_full_patrol_and_existing_action_approach_is_clear() -> void:
	var template := Catalog.template_for(Bamboo.TILE_ID)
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
				if not _clear(foot, blockers): failure = "blocked source-foot route%s" % foot
	assert_eq(failure, "", failure)
	assert_true(Layout.patrols_clear(template, Catalog.LOCAL_ACTOR_FOOT_OFFSET))
	for key: String in ["actions", "wilderness_actions"]:
		for action_v: Variant in template[key] as Array:
			var action := action_v as Dictionary
			if action.get("area_id", "exterior") != "exterior": continue
			var origin := Vector2.ZERO if action.get("space", "district") == "region" else _point(template["district_origin"] as Array)
			assert_true(_clear(origin + _point(action["position"] as Array) + Vector2(0, 15), blockers),
				"player centre can approach existing action " + String(action["id"]))
	var room := template["interiors"]["keeper_hut"] as Dictionary
	var room_blockers: Array[Rect2] = []
	for rect_v: Variant in room["blockers"]: room_blockers.append(_rect(rect_v as Array))
	for y in range(160, 378, 4):
		assert_true(_clear(Vector2(320, y), room_blockers), "unchanged keeper notes approach")


func test_continuous_route_segments_cannot_alias_past_thin_solid_corners() -> void:
	var template := Catalog.template_for(Bamboo.TILE_ID)
	var blockers := _blockers(template)
	assert_true(_segment_hits_rect(Vector2(1536, 1120), Vector2(1744, 1248), Rect2(1664, 1120, 112, 80)),
		"the superseded V5 diagonal really clips the herb bed;4px samples can miss its short occupied interval")
	var failure := ""
	for route_v: Variant in template["route_paths"] as Array:
		var points := route_v["points"] as Array
		for index in points.size() - 1:
			for rect: Rect2 in blockers:
				if _segment_hits_rect(_point(points[index] as Array), _point(points[index + 1] as Array), rect):
					failure = "continuous segment intersects%s on%s" % [rect, route_v.get("key", "public port")]
	assert_eq(failure, "", failure)
	for actors_key: String in ["actors", "wilderness_actors"]:
		for actor_v: Variant in template[actors_key] as Array:
			var origin := Vector2.ZERO if actor_v.get("space", "district") == "region" else _point(template["district_origin"] as Array)
			var patrol := actor_v["patrol"] as Array
			for index in patrol.size():
				var start := origin + _point(patrol[index] as Array) + Catalog.LOCAL_ACTOR_FOOT_OFFSET
				var finish := origin + _point(patrol[(index + 1) % patrol.size()] as Array) + Catalog.LOCAL_ACTOR_FOOT_OFFSET
				for rect: Rect2 in blockers:
					if _segment_hits_rect(start, finish, rect): failure = "continuous patrol intersects%s for%s" % [rect, actor_v["name"]]
	assert_eq(failure, "", failure)


func test_trunk_bases_and_occluders_are_unique_and_keeper_collision_is_owned_once() -> void:
	var recipe := Bamboo.definition()
	var template := Catalog.template_for(Bamboo.TILE_ID)
	var solids := template["continuous_landscape"]["solid_features"] as Array
	var names: Dictionary = {}
	for name: String in recipe["semantic_groups"]: names[name] = true
	for name: String in recipe["source_anchors"]:
		assert_false(names.has(name))
		names[name] = true
	for tree_v: Variant in recipe["render_entities"]["trunks"] as Array:
		var tree := tree_v as Dictionary
		var matches := 0
		for solid_v: Variant in solids:
			if solid_v["id"] == tree["key"]:
				matches += 1
				assert_eq(solid_v["rect"], tree["source_base"])
		assert_eq(matches, 1)
		for key: String in ["semantic_node_name", "trunk_node_name", "canopy_node_name"]:
			assert_false(names.has(tree[key]), "unique imported semantic owner")
			names[tree[key]] = true
	var occluder_ids: Dictionary = {}
	for row_v: Variant in recipe["occluders"] as Array:
		assert_false(occluder_ids.has(row_v["id"]))
		occluder_ids[row_v["id"]] = true
	assert_eq((recipe["render_entities"]["forest_boulders"] as Array).size(), 12)
	for boulder_v: Variant in recipe["render_entities"]["forest_boulders"] as Array:
		assert_false(_clear(_rect(boulder_v["rect"] as Array).get_center(), _blockers(template)), "new mossy boulder has a real occupied visible base")
	var keeper_count := 0
	for rect: Rect2 in _blockers(template):
		if rect == Rect2(402, 1004, 156, 112): keeper_count += 1
	assert_eq(keeper_count, 1)
	assert_eq(template["interiors"], _PROTECTED["interiors"])


func test_changed_recipe_geometry_route_identity_and_types_fail_closed() -> void:
	var original := Catalog.template_for(Bamboo.TILE_ID)
	for key: String in ["water_cells", "bridge_cells", "water_blockers", "solid_features", "clearings"]:
		var changed := original.duplicate(true)
		changed["continuous_landscape"][key].pop_back()
		assert_false(Catalog.is_valid_template(changed), key)
		assert_false(Bamboo.matches_template(changed))
	for key: String in ["bamboo_road_layout", "route_paths", "edge_ports", "region_props"]:
		var changed := original.duplicate(true)
		changed.erase(key)
		assert_eq(Bamboo.build(changed), {})
		assert_false(Bamboo.matches_template(changed))
	var changed := original.duplicate(true)
	changed["bamboo_road_layout"]["pavilion"]["posts"][0][0] += 1
	assert_false(Catalog.is_valid_template(changed))
	changed = original.duplicate(true)
	changed["route_paths"][0]["points"][0][0] += 1
	assert_false(Catalog.is_valid_template(changed))
	changed = original.duplicate(true)
	changed["player_spawn"][0] += 1
	assert_false(Catalog.is_valid_template(changed))
	changed = original.duplicate(true)
	changed["local_definition_id"] = "tile.qinghe.south_fields"
	assert_false(Bamboo.matches_template(changed))
	assert_false(Catalog.is_valid_template(changed), "schema3 Bamboo cannot be smuggled into a generic cell")
	changed = original.duplicate(true)
	changed["continuous_landscape"]["ignored"] = true
	assert_false(Catalog.is_valid_template(changed))
	assert_eq(Bamboo.build({}), {})
	assert_false(Bamboo.matches_template({}))


func test_exact_tile_dispatch_leaves_seventeen_generic_cells_and_eastern_independent() -> void:
	var original := Catalog.template_for(Bamboo.TILE_ID)
	var changed := original.duplicate(true)
	changed["continuous_landscape"]["solid_features"][0]["rect"][0] = -999
	changed["bamboo_road_layout"]["source_anchors"]["SourceWorldNW"][0] = -999
	assert_eq(Catalog.template_for(Bamboo.TILE_ID), original)
	var count := 0
	for tile_id: String in Source.tile_ids():
		var template := Catalog.template_for(tile_id)
		assert_true(Catalog.is_valid_template(template), tile_id)
		if tile_id == Bamboo.TILE_ID: continue
		assert_false(template.has("bamboo_road_layout"))
		if tile_id == Eastern.TILE_ID:
			assert_true(Eastern.matches_template(template))
			continue
		count += 1
		assert_eq(template["continuous_landscape"]["schema"], 2)
	assert_eq(count, 17)


func _blockers(template: Dictionary) -> Array[Rect2]:
	var result: Array[Rect2] = []
	var data := template["continuous_landscape"] as Dictionary
	for feature_v: Variant in data["solid_features"] as Array: result.append(_rect(feature_v["rect"] as Array))
	for rect_v: Variant in data["water_blockers"] as Array: result.append(_rect(rect_v as Array))
	for prop_v: Variant in template["region_props"] as Array:
		var origin := _point(prop_v["position"] as Array)
		for rect_v: Variant in prop_v["blockers"] as Array:
			var rect := _rect(rect_v as Array); rect.position += origin
			result.append(rect)
	return result


func _clear(point: Vector2, blockers: Array[Rect2]) -> bool:
	for rect: Rect2 in blockers:
		if rect.has_point(point): return false
	return true


func _point(values: Array) -> Vector2:
	return Vector2(float(values[0]), float(values[1]))


func _rect(values: Array) -> Rect2:
	return Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))


## Half-open Rect2 collision checked over the full segment, independent of move step.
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
