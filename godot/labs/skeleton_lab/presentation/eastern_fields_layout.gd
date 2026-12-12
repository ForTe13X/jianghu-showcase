class_name SkeletonEasternFieldsLayout
extends RefCounted
## Authored Eastern Fields source geometry. This module owns local H0 walking
## geometry and its render recipe only; actions, stocks, actors, clock, RNG and
## persistence remain in their existing owning source/reducer paths.
## Recipe: external LAYOUT_PROPOSAL_H0_V2.json sha256
## be8b3887db12eb1a1d4f25092d2d3aeb90f4f40a277c940aa308756fb5b83ba0.

const TILE_ID := "tile.qinghe.eastern_fields"
const TEMPLATE_ID := "encounter_tile.qinghe.eastern_fields_compound"
const GEOMETRY_ID := "scene_geometry.qinghe.eastern_fields.authored_v1"
const SCHEMA := 3
const CELL := 32
const WORLD_SIZE := [3072, 2048]
const RECIPE_SHA256 := "be8b3887db12eb1a1d4f25092d2d3aeb90f4f40a277c940aa308756fb5b83ba0"
const _DEFINITION := {
	"schema_version": 1,
	"source_tile_id": "tile.qinghe.eastern_fields",
	"world_size": [3072, 2048],
	"source_pixels_per_unit": 16,
	"legal_actor_height": 0,
	"geometry_id": "scene_geometry.qinghe.eastern_fields.authored_v1",
	"source_geometry_binding": {
		"geometry_id": "scene_geometry.qinghe.eastern_fields.authored_v1",
		"source_tile_id": "tile.qinghe.eastern_fields",
		"source_export_sha256": "6436d3e1ad3ffe7e85f7813b9fcc221062ebb84356fbeb3ab05c10003dcb7dff",
		"recipe_signature": "sha256:9ce7ecfe40b8d94e09bf908f711d8a19401e80640c951a6b9efa32723dab4e6c",
		"signature_policy": "SHA256 of listed source recipe keys encoded UTF8 JSON with sorted keys, compact separators, ensure_ascii=false",
		"signature_keys": ["source_tile_id", "world_size", "source_pixels_per_unit", "legal_actor_height", "geometry_id", "terrain_surfaces", "river", "bridges", "solid_rects", "routes", "crop_plots", "station_gates", "render_entities", "source_anchors", "occluders"]
	},
	"terrain_surfaces": [
		{
			"key": "lowland",
			"shape": "rect",
			"rect": [0, 0, 3072, 2048],
			"height_subunits": 0,
			"role": "all traversable source ground, courts, field paths and bridge decks are H0"
		}
	],
	"river": {
		"key": "eastern_irrigation_river",
		"centerline": [
			[2704, 0],
			[2672, 256],
			[2592, 576],
			[2528, 864],
			[2496, 1152],
			[2432, 1536],
			[2368, 1792],
			[2304, 2048]
		],
		"half_width": 64,
		"water_height_subunits": -64,
		"crossing_policy": "water is nonwalkable except explicit bridge walk surfaces; bridges do not make adjacent bank cells passable",
		"render_bank_fringe_pixels": 24,
		"render_bank_fringe_is_not_occupied_water": true,
		"bank_profile": "walkable bank tops stay H0; eroded side faces begin inside blocked water cells",
		"source_mask": "32px cell centers within64px of centerline, excluding explicit bridge cells; merge only equal contiguous cell runs",
		"water_height_role": "render-only water recession; not an actor standing plane or RT elevation"
	},
	"bridges": [
		{
			"key": "irrigation_stone_bridge",
			"name": "水渠石桥",
			"center": [2432, 1536],
			"visual_deck": [2272, 1472, 320, 128],
			"walk_surface": [2272, 1472, 320, 128],
			"height_subunits": 0,
			"rail_solids": [
				[2272, 1472, 320, 12],
				[2272, 1588, 320, 12]
			],
			"material": "weathered grey stone arch, coherent banks; no under-bridge standing plane",
			"source_location_id": "location.qinghe.eastern_fields.irrigation_bridge",
			"mask_policy": "32px water cells with center inside this aligned H0 deck are bridge cells; rail strips remain source solids"
		},
		{
			"key": "north_farm_footbridge",
			"center": [2528, 864],
			"visual_deck": [2400, 832, 256, 64],
			"walk_surface": [2400, 832, 256, 64],
			"height_subunits": 0,
			"rail_solids": [
				[2400, 832, 256, 6],
				[2400, 890, 256, 6]
			],
			"material": "timber farm crossing; no new location/service/action identity",
			"mask_policy": "32px water cells with center inside this aligned H0 deck are bridge cells; rail strips remain source solids"
		}
	],
	"solid_rects": [
		{
			"key": "keeper_base",
			"rect": [402, 1004, 156, 112],
			"kind": "existing_building_base",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_north_wall",
			"rect": [1184, 608, 800, 16],
			"kind": "compound_wall",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_west_wall_n",
			"rect": [1184, 608, 16, 208],
			"kind": "compound_wall",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_west_wall_s",
			"rect": [1184, 944, 16, 368],
			"kind": "compound_wall",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_east_wall_n",
			"rect": [1968, 608, 16, 448],
			"kind": "compound_wall",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_east_wall_s",
			"rect": [1968, 1184, 16, 128],
			"kind": "compound_wall",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_south_wall_w",
			"rect": [1184, 1296, 304, 16],
			"kind": "compound_wall",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_south_wall_e",
			"rect": [1616, 1296, 368, 16],
			"kind": "compound_wall",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_north_hall",
			"rect": [1376, 656, 432, 176],
			"kind": "closed_building_base",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_west_barn",
			"rect": [1232, 1008, 176, 224],
			"kind": "closed_building_base",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_east_stable",
			"rect": [1808, 656, 128, 368],
			"kind": "closed_building_base",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "station_south_shed",
			"rect": [1648, 1168, 288, 112],
			"kind": "closed_building_base",
			"render_height_policy": "raised volume is nonwalkable; it grants no standing surface or movement rule"
		},
		{
			"key": "northwest_plot_a_bed",
			"rect": [224, 176, 352, 176],
			"kind": "raised_cultivated_bed",
			"render_height_model_units": 0.65,
			"role": "solid bank/bed only; adjacent paths remain H0; no crop resource pool"
		},
		{
			"key": "northwest_plot_b_bed",
			"rect": [672, 176, 384, 176],
			"kind": "raised_cultivated_bed",
			"render_height_model_units": 0.65,
			"role": "solid bank/bed only; adjacent paths remain H0; no crop resource pool"
		},
		{
			"key": "northwest_plot_c_bed",
			"rect": [224, 416, 352, 176],
			"kind": "raised_cultivated_bed",
			"render_height_model_units": 0.65,
			"role": "solid bank/bed only; adjacent paths remain H0; no crop resource pool"
		},
		{
			"key": "northwest_plot_d_bed",
			"rect": [736, 416, 320, 128],
			"kind": "raised_cultivated_bed",
			"render_height_model_units": 0.65,
			"role": "solid bank/bed only; adjacent paths remain H0; no crop resource pool"
		},
		{
			"key": "southwest_plot_bed",
			"rect": [736, 1568, 512, 224],
			"kind": "raised_cultivated_bed",
			"render_height_model_units": 0.35,
			"role": "solid bank/bed only; adjacent paths remain H0; no crop resource pool"
		},
		{
			"key": "eastbank_plot_bed",
			"rect": [2688, 1184, 160, 192],
			"kind": "raised_cultivated_bed",
			"render_height_model_units": 0.35,
			"role": "solid bank/bed only; adjacent paths remain H0; no crop resource pool"
		},
		{
			"key": "northeast_low_field_bed",
			"rect": [2752, 192, 224, 352],
			"kind": "raised_cultivated_bed",
			"render_height_model_units": 0.35,
			"role": "solid bank/bed only; adjacent paths remain H0; no crop resource pool"
		},
		{
			"key": "southeast_low_field_bed",
			"rect": [2656, 1760, 320, 192],
			"kind": "raised_cultivated_bed",
			"render_height_model_units": 0.35,
			"role": "solid bank/bed only; adjacent paths remain H0; no crop resource pool"
		},
		{
			"key": "existing_cart_base",
			"rect": [928, 560, 80, 24],
			"kind": "existing_narrative_prop",
			"role": "visible overturned cart supports unchanged explore action; no new loot identity"
		},
		{
			"key": "pantry_lean_to_base",
			"rect": [1064, 560, 64, 64],
			"kind": "closed_storage_base",
			"role": "supports unchanged pantry hotspot1032/622; parent stocks/cooldown remain sole authority"
		}
	],
	"routes": [
		{
			"key": "west_station_stone_bridge",
			"half_width": 40,
			"points": [
				[20, 816],
				[96, 816],
				[336, 816],
				[608, 816],
				[960, 864],
				[1184, 880],
				[1536, 960],
				[1744, 1088],
				[1984, 1120],
				[2144, 1248],
				[2272, 1536],
				[2592, 1536],
				[2944, 1568]
			],
			"role": "main source-ground route; endpoint on east bank is not a macro exit"
		},
		{
			"key": "north_terrace_route",
			"half_width": 32,
			"points": [
				[608, 816],
				[640, 800],
				[640, 656],
				[640, 512],
				[640, 384],
				[640, 192]
			]
		},
		{
			"key": "north_alternative_crossing",
			"half_width": 24,
			"points": [
				[640, 384],
				[1056, 384],
				[1264, 400],
				[1600, 400],
				[2080, 512],
				[2400, 864],
				[2656, 864],
				[2880, 960],
				[2944, 1568]
			],
			"role": "longer northern crossing forms a genuine exploration loop"
		},
		{
			"key": "keeper_approach",
			"half_width": 32,
			"points": [
				[336, 816],
				[336, 880],
				[336, 1248],
				[480, 1248],
				[480, 1201],
				[480, 1140]
			]
		},
		{
			"key": "south_court_farm_loop",
			"half_width": 32,
			"points": [
				[480, 1248],
				[608, 1408],
				[960, 1472],
				[1248, 1456],
				[1536, 1408],
				[1536, 1296],
				[1536, 1024],
				[1536, 960]
			]
		},
		{
			"key": "south_bridge_link",
			"half_width": 32,
			"points": [
				[1536, 1408],
				[1904, 1408],
				[2144, 1344],
				[2272, 1536]
			]
		},
		{
			"key": "farm_pantry_approach",
			"half_width": 24,
			"points": [
				[640, 608],
				[896, 608],
				[1032, 622]
			]
		}
	],
	"crop_plots": [
		{
			"key": "northwest_plot_a",
			"rect": [224, 176, 352, 176],
			"surface": "occupied_raised_bed_nonwalkable",
			"render_height_model_units": 0.65
		},
		{
			"key": "northwest_plot_b",
			"rect": [672, 176, 384, 176],
			"surface": "occupied_raised_bed_nonwalkable",
			"render_height_model_units": 0.65
		},
		{
			"key": "northwest_plot_c",
			"rect": [224, 416, 352, 176],
			"surface": "occupied_raised_bed_nonwalkable",
			"render_height_model_units": 0.65
		},
		{
			"key": "northwest_plot_d",
			"rect": [736, 416, 320, 128],
			"surface": "occupied_raised_bed_nonwalkable",
			"render_height_model_units": 0.65
		},
		{
			"key": "southwest_plot",
			"rect": [736, 1568, 512, 224],
			"surface": "occupied_raised_bed_nonwalkable",
			"render_height_model_units": 0.35
		},
		{
			"key": "eastbank_plot",
			"rect": [2688, 1184, 160, 192],
			"surface": "occupied_raised_bed_nonwalkable",
			"render_height_model_units": 0.35
		},
		{
			"key": "northeast_low_field",
			"rect": [2752, 192, 224, 352],
			"surface": "occupied_raised_bed_nonwalkable",
			"render_height_model_units": 0.35
		},
		{
			"key": "southeast_low_field",
			"rect": [2656, 1760, 320, 192],
			"surface": "occupied_raised_bed_nonwalkable",
			"render_height_model_units": 0.35
		}
	],
	"station_gates": [
		{
			"key": "west_gate",
			"opening": [1184, 816, 16, 128]
		},
		{
			"key": "east_gate",
			"opening": [1968, 1056, 16, 128]
		},
		{
			"key": "south_gate",
			"opening": [1488, 1296, 128, 16]
		}
	],
	"render_entities": {
		"trunks": [
			{
				"key": "orchard_00",
				"position": [1376, 272],
				"kind": "orchard",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_000",
				"trunk_node_name": "Trunk_000",
				"canopy_node_name": "Canopy_000",
				"source_base": [1370.0, 266.0, 12, 12]
			},
			{
				"key": "orchard_01",
				"position": [1536, 272],
				"kind": "orchard",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_001",
				"trunk_node_name": "Trunk_001",
				"canopy_node_name": "Canopy_001",
				"source_base": [1530.0, 266.0, 12, 12]
			},
			{
				"key": "orchard_02",
				"position": [1696, 272],
				"kind": "orchard",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_002",
				"trunk_node_name": "Trunk_002",
				"canopy_node_name": "Canopy_002",
				"source_base": [1690.0, 266.0, 12, 12]
			},
			{
				"key": "orchard_03",
				"position": [1856, 272],
				"kind": "orchard",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_003",
				"trunk_node_name": "Trunk_003",
				"canopy_node_name": "Canopy_003",
				"source_base": [1850.0, 266.0, 12, 12]
			},
			{
				"key": "orchard_04",
				"position": [1376, 512],
				"kind": "orchard",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_004",
				"trunk_node_name": "Trunk_004",
				"canopy_node_name": "Canopy_004",
				"source_base": [1370.0, 506.0, 12, 12]
			},
			{
				"key": "orchard_05",
				"position": [1536, 512],
				"kind": "orchard",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_005",
				"trunk_node_name": "Trunk_005",
				"canopy_node_name": "Canopy_005",
				"source_base": [1530.0, 506.0, 12, 12]
			},
			{
				"key": "orchard_06",
				"position": [1696, 512],
				"kind": "orchard",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_006",
				"trunk_node_name": "Trunk_006",
				"canopy_node_name": "Canopy_006",
				"source_base": [1690.0, 506.0, 12, 12]
			},
			{
				"key": "orchard_07",
				"position": [1856, 512],
				"kind": "orchard",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_007",
				"trunk_node_name": "Trunk_007",
				"canopy_node_name": "Canopy_007",
				"source_base": [1850.0, 506.0, 12, 12]
			},
			{
				"key": "willow_00",
				"position": [2704, 1120],
				"kind": "willow",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_008",
				"trunk_node_name": "Trunk_008",
				"canopy_node_name": "Canopy_008",
				"source_base": [2698.0, 1114.0, 12, 12]
			},
			{
				"key": "willow_01",
				"position": [2688, 1312],
				"kind": "willow",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_009",
				"trunk_node_name": "Trunk_009",
				"canopy_node_name": "Canopy_009",
				"source_base": [2682.0, 1306.0, 12, 12]
			},
			{
				"key": "willow_02",
				"position": [2624, 1696],
				"kind": "willow",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_010",
				"trunk_node_name": "Trunk_010",
				"canopy_node_name": "Canopy_010",
				"source_base": [2618.0, 1690.0, 12, 12]
			},
			{
				"key": "willow_03",
				"position": [2592, 1888],
				"kind": "willow",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_011",
				"trunk_node_name": "Trunk_011",
				"canopy_node_name": "Canopy_011",
				"source_base": [2586.0, 1882.0, 12, 12]
			},
			{
				"key": "willow_04",
				"position": [2080, 1824],
				"kind": "willow",
				"base_size": [12, 12],
				"focal": true,
				"height_model_units": 5.0,
				"canopy_radius_pixels": 64,
				"semantic_node_name": "Tree_012",
				"trunk_node_name": "Trunk_012",
				"canopy_node_name": "Canopy_012",
				"source_base": [2074.0, 1818.0, 12, 12]
			},
			{
				"key": "north_windbreak_00",
				"position": [1136, 128],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_013",
				"trunk_node_name": "Trunk_013",
				"canopy_node_name": "Canopy_013",
				"source_base": [1128.0, 120.0, 16, 16]
			},
			{
				"key": "north_windbreak_01",
				"position": [1264, 96],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_014",
				"trunk_node_name": "Trunk_014",
				"canopy_node_name": "Canopy_014",
				"source_base": [1256.0, 88.0, 16, 16]
			},
			{
				"key": "north_windbreak_02",
				"position": [1408, 104],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_015",
				"trunk_node_name": "Trunk_015",
				"canopy_node_name": "Canopy_015",
				"source_base": [1400.0, 96.0, 16, 16]
			},
			{
				"key": "north_windbreak_03",
				"position": [1552, 112],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_016",
				"trunk_node_name": "Trunk_016",
				"canopy_node_name": "Canopy_016",
				"source_base": [1544.0, 104.0, 16, 16]
			},
			{
				"key": "north_windbreak_04",
				"position": [1696, 96],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_017",
				"trunk_node_name": "Trunk_017",
				"canopy_node_name": "Canopy_017",
				"source_base": [1688.0, 88.0, 16, 16]
			},
			{
				"key": "north_windbreak_05",
				"position": [1840, 112],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_018",
				"trunk_node_name": "Trunk_018",
				"canopy_node_name": "Canopy_018",
				"source_base": [1832.0, 104.0, 16, 16]
			},
			{
				"key": "north_windbreak_06",
				"position": [1984, 160],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_019",
				"trunk_node_name": "Trunk_019",
				"canopy_node_name": "Canopy_019",
				"source_base": [1976.0, 152.0, 16, 16]
			},
			{
				"key": "north_windbreak_07",
				"position": [2112, 224],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_020",
				"trunk_node_name": "Trunk_020",
				"canopy_node_name": "Canopy_020",
				"source_base": [2104.0, 216.0, 16, 16]
			},
			{
				"key": "north_windbreak_08",
				"position": [2224, 304],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_021",
				"trunk_node_name": "Trunk_021",
				"canopy_node_name": "Canopy_021",
				"source_base": [2216.0, 296.0, 16, 16]
			},
			{
				"key": "north_windbreak_09",
				"position": [2336, 416],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_022",
				"trunk_node_name": "Trunk_022",
				"canopy_node_name": "Canopy_022",
				"source_base": [2328.0, 408.0, 16, 16]
			},
			{
				"key": "north_windbreak_10",
				"position": [2448, 512],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_023",
				"trunk_node_name": "Trunk_023",
				"canopy_node_name": "Canopy_023",
				"source_base": [2440.0, 504.0, 16, 16]
			},
			{
				"key": "west_bamboo_00",
				"position": [80, 144],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_024",
				"trunk_node_name": "Trunk_024",
				"canopy_node_name": "Canopy_024",
				"source_base": [74.0, 138.0, 12, 12]
			},
			{
				"key": "west_bamboo_01",
				"position": [144, 208],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_025",
				"trunk_node_name": "Trunk_025",
				"canopy_node_name": "Canopy_025",
				"source_base": [138.0, 202.0, 12, 12]
			},
			{
				"key": "west_bamboo_02",
				"position": [72, 288],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_026",
				"trunk_node_name": "Trunk_026",
				"canopy_node_name": "Canopy_026",
				"source_base": [66.0, 282.0, 12, 12]
			},
			{
				"key": "west_bamboo_03",
				"position": [152, 368],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_027",
				"trunk_node_name": "Trunk_027",
				"canopy_node_name": "Canopy_027",
				"source_base": [146.0, 362.0, 12, 12]
			},
			{
				"key": "west_bamboo_04",
				"position": [64, 464],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_028",
				"trunk_node_name": "Trunk_028",
				"canopy_node_name": "Canopy_028",
				"source_base": [58.0, 458.0, 12, 12]
			},
			{
				"key": "west_bamboo_05",
				"position": [144, 544],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_029",
				"trunk_node_name": "Trunk_029",
				"canopy_node_name": "Canopy_029",
				"source_base": [138.0, 538.0, 12, 12]
			},
			{
				"key": "west_bamboo_06",
				"position": [80, 624],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_030",
				"trunk_node_name": "Trunk_030",
				"canopy_node_name": "Canopy_030",
				"source_base": [74.0, 618.0, 12, 12]
			},
			{
				"key": "west_bamboo_07",
				"position": [176, 672],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_031",
				"trunk_node_name": "Trunk_031",
				"canopy_node_name": "Canopy_031",
				"source_base": [170.0, 666.0, 12, 12]
			},
			{
				"key": "west_bamboo_08",
				"position": [64, 992],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_032",
				"trunk_node_name": "Trunk_032",
				"canopy_node_name": "Canopy_032",
				"source_base": [58.0, 986.0, 12, 12]
			},
			{
				"key": "west_bamboo_09",
				"position": [128, 1072],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_033",
				"trunk_node_name": "Trunk_033",
				"canopy_node_name": "Canopy_033",
				"source_base": [122.0, 1066.0, 12, 12]
			},
			{
				"key": "west_bamboo_10",
				"position": [176, 1168],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_034",
				"trunk_node_name": "Trunk_034",
				"canopy_node_name": "Canopy_034",
				"source_base": [170.0, 1162.0, 12, 12]
			},
			{
				"key": "west_bamboo_11",
				"position": [96, 1264],
				"kind": "bamboo",
				"base_size": [12, 12],
				"focal": false,
				"height_model_units": 3.6,
				"canopy_radius_pixels": 48,
				"semantic_node_name": "Tree_035",
				"trunk_node_name": "Trunk_035",
				"canopy_node_name": "Canopy_035",
				"source_base": [90.0, 1258.0, 12, 12]
			},
			{
				"key": "keeper_margin_00",
				"position": [224, 1040],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_036",
				"trunk_node_name": "Trunk_036",
				"canopy_node_name": "Canopy_036",
				"source_base": [216.0, 1032.0, 16, 16]
			},
			{
				"key": "keeper_margin_01",
				"position": [224, 1312],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_037",
				"trunk_node_name": "Trunk_037",
				"canopy_node_name": "Canopy_037",
				"source_base": [216.0, 1304.0, 16, 16]
			},
			{
				"key": "southwest_grove_00",
				"position": [80, 1504],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_038",
				"trunk_node_name": "Trunk_038",
				"canopy_node_name": "Canopy_038",
				"source_base": [72.0, 1496.0, 16, 16]
			},
			{
				"key": "southwest_grove_01",
				"position": [176, 1536],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_039",
				"trunk_node_name": "Trunk_039",
				"canopy_node_name": "Canopy_039",
				"source_base": [168.0, 1528.0, 16, 16]
			},
			{
				"key": "southwest_grove_02",
				"position": [272, 1568],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_040",
				"trunk_node_name": "Trunk_040",
				"canopy_node_name": "Canopy_040",
				"source_base": [264.0, 1560.0, 16, 16]
			},
			{
				"key": "southwest_grove_03",
				"position": [368, 1664],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_041",
				"trunk_node_name": "Trunk_041",
				"canopy_node_name": "Canopy_041",
				"source_base": [360.0, 1656.0, 16, 16]
			},
			{
				"key": "southwest_grove_04",
				"position": [464, 1760],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_042",
				"trunk_node_name": "Trunk_042",
				"canopy_node_name": "Canopy_042",
				"source_base": [456.0, 1752.0, 16, 16]
			},
			{
				"key": "southwest_grove_05",
				"position": [176, 1792],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_043",
				"trunk_node_name": "Trunk_043",
				"canopy_node_name": "Canopy_043",
				"source_base": [168.0, 1784.0, 16, 16]
			},
			{
				"key": "southwest_grove_06",
				"position": [304, 1888],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_044",
				"trunk_node_name": "Trunk_044",
				"canopy_node_name": "Canopy_044",
				"source_base": [296.0, 1880.0, 16, 16]
			},
			{
				"key": "southwest_grove_07",
				"position": [480, 1952],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_045",
				"trunk_node_name": "Trunk_045",
				"canopy_node_name": "Canopy_045",
				"source_base": [472.0, 1944.0, 16, 16]
			},
			{
				"key": "southwest_grove_08",
				"position": [624, 1888],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_046",
				"trunk_node_name": "Trunk_046",
				"canopy_node_name": "Canopy_046",
				"source_base": [616.0, 1880.0, 16, 16]
			},
			{
				"key": "southwest_grove_09",
				"position": [672, 2000],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_047",
				"trunk_node_name": "Trunk_047",
				"canopy_node_name": "Canopy_047",
				"source_base": [664.0, 1992.0, 16, 16]
			},
			{
				"key": "southwest_grove_10",
				"position": [1328, 1856],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_048",
				"trunk_node_name": "Trunk_048",
				"canopy_node_name": "Canopy_048",
				"source_base": [1320.0, 1848.0, 16, 16]
			},
			{
				"key": "southwest_grove_11",
				"position": [1504, 1904],
				"kind": "ordinary",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_049",
				"trunk_node_name": "Trunk_049",
				"canopy_node_name": "Canopy_049",
				"source_base": [1496.0, 1896.0, 16, 16]
			},
			{
				"key": "eastbank_grove_00",
				"position": [2832, 64],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_050",
				"trunk_node_name": "Trunk_050",
				"canopy_node_name": "Canopy_050",
				"source_base": [2824.0, 56.0, 16, 16]
			},
			{
				"key": "eastbank_grove_01",
				"position": [2976, 112],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_051",
				"trunk_node_name": "Trunk_051",
				"canopy_node_name": "Canopy_051",
				"source_base": [2968.0, 104.0, 16, 16]
			},
			{
				"key": "eastbank_grove_02",
				"position": [3040, 608],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_052",
				"trunk_node_name": "Trunk_052",
				"canopy_node_name": "Canopy_052",
				"source_base": [3032.0, 600.0, 16, 16]
			},
			{
				"key": "eastbank_grove_03",
				"position": [2896, 672],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_053",
				"trunk_node_name": "Trunk_053",
				"canopy_node_name": "Canopy_053",
				"source_base": [2888.0, 664.0, 16, 16]
			},
			{
				"key": "eastbank_grove_04",
				"position": [2784, 736],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_054",
				"trunk_node_name": "Trunk_054",
				"canopy_node_name": "Canopy_054",
				"source_base": [2776.0, 728.0, 16, 16]
			},
			{
				"key": "eastbank_grove_05",
				"position": [3024, 832],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_055",
				"trunk_node_name": "Trunk_055",
				"canopy_node_name": "Canopy_055",
				"source_base": [3016.0, 824.0, 16, 16]
			},
			{
				"key": "eastbank_grove_06",
				"position": [2800, 1040],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_056",
				"trunk_node_name": "Trunk_056",
				"canopy_node_name": "Canopy_056",
				"source_base": [2792.0, 1032.0, 16, 16]
			},
			{
				"key": "eastbank_grove_07",
				"position": [3024, 1120],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_057",
				"trunk_node_name": "Trunk_057",
				"canopy_node_name": "Canopy_057",
				"source_base": [3016.0, 1112.0, 16, 16]
			},
			{
				"key": "eastbank_grove_08",
				"position": [3008, 1328],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_058",
				"trunk_node_name": "Trunk_058",
				"canopy_node_name": "Canopy_058",
				"source_base": [3000.0, 1320.0, 16, 16]
			},
			{
				"key": "eastbank_grove_09",
				"position": [3008, 1744],
				"kind": "willow",
				"base_size": [16, 16],
				"focal": false,
				"height_model_units": 4.2,
				"canopy_radius_pixels": 60,
				"semantic_node_name": "Tree_059",
				"trunk_node_name": "Trunk_059",
				"canopy_node_name": "Canopy_059",
				"source_base": [3000.0, 1736.0, 16, 16]
			}
		],
		"buildings": [
			{
				"key": "station_north_hall",
				"semantic_node_name": "NorthHall",
				"rect": [1376, 656, 432, 176],
				"source_solid_rect": [1376, 656, 432, 176],
				"interior_admission": "none; keeper separate original room only"
			},
			{
				"key": "station_west_barn",
				"semantic_node_name": "WestBarn",
				"rect": [1232, 1008, 176, 224],
				"source_solid_rect": [1232, 1008, 176, 224],
				"interior_admission": "none; keeper separate original room only"
			},
			{
				"key": "station_east_stable",
				"semantic_node_name": "EastStable",
				"rect": [1808, 656, 128, 368],
				"source_solid_rect": [1808, 656, 128, 368],
				"interior_admission": "none; keeper separate original room only"
			},
			{
				"key": "station_south_shed",
				"semantic_node_name": "SouthShed",
				"rect": [1648, 1168, 288, 112],
				"source_solid_rect": [1648, 1168, 288, 112],
				"interior_admission": "none; keeper separate original room only"
			},
			{
				"key": "existing_cart_base",
				"semantic_node_name": "ExistingCart",
				"rect": [928, 560, 80, 24],
				"source_solid_rect": [928, 560, 80, 24],
				"interior_admission": "none; keeper separate original room only"
			},
			{
				"key": "pantry_lean_to_base",
				"semantic_node_name": "PantryLeanTo",
				"rect": [1064, 560, 64, 64],
				"source_solid_rect": [1064, 560, 64, 64],
				"interior_admission": "none; keeper separate original room only"
			}
		],
		"semantic_roots": ["Ground", "Water", "Cultivation", "Waystation", "StoneBridge", "FarmBridge", "Vegetation", "Details", "SourceAnchors"]
	},
	"source_anchors": {
		"FieldNW": [0, 0],
		"FieldNE": [3072, 0],
		"FieldSE": [3072, 2048],
		"FieldSW": [0, 2048],
		"TerracedFarms": [640, 512],
		"EscortWaystation": [1536, 1024],
		"IrrigationBridge": [2432, 1536],
		"KeeperCenter": [480, 1060],
		"KeeperDoor": [480, 1140],
		"KeeperReturn": [468, 1168]
	},
	"occluders": [
		{
			"id": "station_north_hall_roof",
			"semantic_node_name": "NorthHall/Roof",
			"source_depth_y": 832,
			"source_rect": [1376, 656, 432, 176],
			"kind": "roof"
		},
		{
			"id": "station_west_barn_roof",
			"semantic_node_name": "WestBarn/Roof",
			"source_depth_y": 1232,
			"source_rect": [1232, 1008, 176, 224],
			"kind": "roof"
		},
		{
			"id": "station_east_stable_roof",
			"semantic_node_name": "EastStable/Roof",
			"source_depth_y": 1024,
			"source_rect": [1808, 656, 128, 368],
			"kind": "roof"
		},
		{
			"id": "station_south_shed_roof",
			"semantic_node_name": "SouthShed/Roof",
			"source_depth_y": 1280,
			"source_rect": [1648, 1168, 288, 112],
			"kind": "roof"
		},
		{
			"id": "orchard_00_canopy",
			"semantic_node_name": "Tree_000/Canopy_000",
			"source_depth_y": 272,
			"source_rect": [1312, 208, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "orchard_01_canopy",
			"semantic_node_name": "Tree_001/Canopy_001",
			"source_depth_y": 272,
			"source_rect": [1472, 208, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "orchard_02_canopy",
			"semantic_node_name": "Tree_002/Canopy_002",
			"source_depth_y": 272,
			"source_rect": [1632, 208, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "orchard_03_canopy",
			"semantic_node_name": "Tree_003/Canopy_003",
			"source_depth_y": 272,
			"source_rect": [1792, 208, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "orchard_04_canopy",
			"semantic_node_name": "Tree_004/Canopy_004",
			"source_depth_y": 512,
			"source_rect": [1312, 448, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "orchard_05_canopy",
			"semantic_node_name": "Tree_005/Canopy_005",
			"source_depth_y": 512,
			"source_rect": [1472, 448, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "orchard_06_canopy",
			"semantic_node_name": "Tree_006/Canopy_006",
			"source_depth_y": 512,
			"source_rect": [1632, 448, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "orchard_07_canopy",
			"semantic_node_name": "Tree_007/Canopy_007",
			"source_depth_y": 512,
			"source_rect": [1792, 448, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "willow_00_canopy",
			"semantic_node_name": "Tree_008/Canopy_008",
			"source_depth_y": 1120,
			"source_rect": [2640, 1056, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "willow_01_canopy",
			"semantic_node_name": "Tree_009/Canopy_009",
			"source_depth_y": 1312,
			"source_rect": [2624, 1248, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "willow_02_canopy",
			"semantic_node_name": "Tree_010/Canopy_010",
			"source_depth_y": 1696,
			"source_rect": [2560, 1632, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "willow_03_canopy",
			"semantic_node_name": "Tree_011/Canopy_011",
			"source_depth_y": 1888,
			"source_rect": [2528, 1824, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "willow_04_canopy",
			"semantic_node_name": "Tree_012/Canopy_012",
			"source_depth_y": 1824,
			"source_rect": [2016, 1760, 128, 128],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_00_canopy",
			"semantic_node_name": "Tree_013/Canopy_013",
			"source_depth_y": 128,
			"source_rect": [1076, 68, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_01_canopy",
			"semantic_node_name": "Tree_014/Canopy_014",
			"source_depth_y": 96,
			"source_rect": [1204, 36, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_02_canopy",
			"semantic_node_name": "Tree_015/Canopy_015",
			"source_depth_y": 104,
			"source_rect": [1348, 44, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_03_canopy",
			"semantic_node_name": "Tree_016/Canopy_016",
			"source_depth_y": 112,
			"source_rect": [1492, 52, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_04_canopy",
			"semantic_node_name": "Tree_017/Canopy_017",
			"source_depth_y": 96,
			"source_rect": [1636, 36, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_05_canopy",
			"semantic_node_name": "Tree_018/Canopy_018",
			"source_depth_y": 112,
			"source_rect": [1780, 52, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_06_canopy",
			"semantic_node_name": "Tree_019/Canopy_019",
			"source_depth_y": 160,
			"source_rect": [1924, 100, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_07_canopy",
			"semantic_node_name": "Tree_020/Canopy_020",
			"source_depth_y": 224,
			"source_rect": [2052, 164, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_08_canopy",
			"semantic_node_name": "Tree_021/Canopy_021",
			"source_depth_y": 304,
			"source_rect": [2164, 244, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_09_canopy",
			"semantic_node_name": "Tree_022/Canopy_022",
			"source_depth_y": 416,
			"source_rect": [2276, 356, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "north_windbreak_10_canopy",
			"semantic_node_name": "Tree_023/Canopy_023",
			"source_depth_y": 512,
			"source_rect": [2388, 452, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_00_canopy",
			"semantic_node_name": "Tree_024/Canopy_024",
			"source_depth_y": 144,
			"source_rect": [32, 96, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_01_canopy",
			"semantic_node_name": "Tree_025/Canopy_025",
			"source_depth_y": 208,
			"source_rect": [96, 160, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_02_canopy",
			"semantic_node_name": "Tree_026/Canopy_026",
			"source_depth_y": 288,
			"source_rect": [24, 240, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_03_canopy",
			"semantic_node_name": "Tree_027/Canopy_027",
			"source_depth_y": 368,
			"source_rect": [104, 320, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_04_canopy",
			"semantic_node_name": "Tree_028/Canopy_028",
			"source_depth_y": 464,
			"source_rect": [16, 416, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_05_canopy",
			"semantic_node_name": "Tree_029/Canopy_029",
			"source_depth_y": 544,
			"source_rect": [96, 496, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_06_canopy",
			"semantic_node_name": "Tree_030/Canopy_030",
			"source_depth_y": 624,
			"source_rect": [32, 576, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_07_canopy",
			"semantic_node_name": "Tree_031/Canopy_031",
			"source_depth_y": 672,
			"source_rect": [128, 624, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_08_canopy",
			"semantic_node_name": "Tree_032/Canopy_032",
			"source_depth_y": 992,
			"source_rect": [16, 944, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_09_canopy",
			"semantic_node_name": "Tree_033/Canopy_033",
			"source_depth_y": 1072,
			"source_rect": [80, 1024, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_10_canopy",
			"semantic_node_name": "Tree_034/Canopy_034",
			"source_depth_y": 1168,
			"source_rect": [128, 1120, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "west_bamboo_11_canopy",
			"semantic_node_name": "Tree_035/Canopy_035",
			"source_depth_y": 1264,
			"source_rect": [48, 1216, 96, 96],
			"kind": "canopy"
		},
		{
			"id": "keeper_margin_00_canopy",
			"semantic_node_name": "Tree_036/Canopy_036",
			"source_depth_y": 1040,
			"source_rect": [164, 980, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "keeper_margin_01_canopy",
			"semantic_node_name": "Tree_037/Canopy_037",
			"source_depth_y": 1312,
			"source_rect": [164, 1252, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_00_canopy",
			"semantic_node_name": "Tree_038/Canopy_038",
			"source_depth_y": 1504,
			"source_rect": [20, 1444, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_01_canopy",
			"semantic_node_name": "Tree_039/Canopy_039",
			"source_depth_y": 1536,
			"source_rect": [116, 1476, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_02_canopy",
			"semantic_node_name": "Tree_040/Canopy_040",
			"source_depth_y": 1568,
			"source_rect": [212, 1508, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_03_canopy",
			"semantic_node_name": "Tree_041/Canopy_041",
			"source_depth_y": 1664,
			"source_rect": [308, 1604, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_04_canopy",
			"semantic_node_name": "Tree_042/Canopy_042",
			"source_depth_y": 1760,
			"source_rect": [404, 1700, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_05_canopy",
			"semantic_node_name": "Tree_043/Canopy_043",
			"source_depth_y": 1792,
			"source_rect": [116, 1732, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_06_canopy",
			"semantic_node_name": "Tree_044/Canopy_044",
			"source_depth_y": 1888,
			"source_rect": [244, 1828, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_07_canopy",
			"semantic_node_name": "Tree_045/Canopy_045",
			"source_depth_y": 1952,
			"source_rect": [420, 1892, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_08_canopy",
			"semantic_node_name": "Tree_046/Canopy_046",
			"source_depth_y": 1888,
			"source_rect": [564, 1828, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_09_canopy",
			"semantic_node_name": "Tree_047/Canopy_047",
			"source_depth_y": 2000,
			"source_rect": [612, 1940, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_10_canopy",
			"semantic_node_name": "Tree_048/Canopy_048",
			"source_depth_y": 1856,
			"source_rect": [1268, 1796, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "southwest_grove_11_canopy",
			"semantic_node_name": "Tree_049/Canopy_049",
			"source_depth_y": 1904,
			"source_rect": [1444, 1844, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_00_canopy",
			"semantic_node_name": "Tree_050/Canopy_050",
			"source_depth_y": 64,
			"source_rect": [2772, 4, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_01_canopy",
			"semantic_node_name": "Tree_051/Canopy_051",
			"source_depth_y": 112,
			"source_rect": [2916, 52, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_02_canopy",
			"semantic_node_name": "Tree_052/Canopy_052",
			"source_depth_y": 608,
			"source_rect": [2980, 548, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_03_canopy",
			"semantic_node_name": "Tree_053/Canopy_053",
			"source_depth_y": 672,
			"source_rect": [2836, 612, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_04_canopy",
			"semantic_node_name": "Tree_054/Canopy_054",
			"source_depth_y": 736,
			"source_rect": [2724, 676, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_05_canopy",
			"semantic_node_name": "Tree_055/Canopy_055",
			"source_depth_y": 832,
			"source_rect": [2964, 772, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_06_canopy",
			"semantic_node_name": "Tree_056/Canopy_056",
			"source_depth_y": 1040,
			"source_rect": [2740, 980, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_07_canopy",
			"semantic_node_name": "Tree_057/Canopy_057",
			"source_depth_y": 1120,
			"source_rect": [2964, 1060, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_08_canopy",
			"semantic_node_name": "Tree_058/Canopy_058",
			"source_depth_y": 1328,
			"source_rect": [2948, 1268, 120, 120],
			"kind": "canopy"
		},
		{
			"id": "eastbank_grove_09_canopy",
			"semantic_node_name": "Tree_059/Canopy_059",
			"source_depth_y": 1744,
			"source_rect": [2948, 1684, 120, 120],
			"kind": "canopy"
		}
	],
	"proposed_location_bounds": [
		{
			"id": "location.qinghe.eastern_fields.terraced_farms",
			"bounds": [160, 128, 992, 544]
		},
		{
			"id": "location.qinghe.eastern_fields.escort_waystation",
			"bounds": [1184, 608, 800, 704]
		},
		{
			"id": "location.qinghe.eastern_fields.irrigation_bridge",
			"bounds": [2224, 1408, 416, 256]
		}
	],
	"render_policy": {
		"keeper": "separate admitted original asset; exact original region_props[0] source collision once; no duplicated keeper mesh in field GLB",
		"closed_buildings": "visible base footprint exactly source solid rect; roof eaves are visual only",
		"trunks": "source_base exactly occupied visible trunk/bamboo base; crowns are render-only occluders",
		"ground": "all accepted feet H0; no accessible elevated crop bed or bridge slope",
		"tree_count": 60,
		"source_owned_collision": "explicit solid_rects, bridge rails,60trunk source_bases and nonbridge water runs; source keeper prop owns keeper collision exactly once"
	}
}
const _KEEPER_PROP := {
	"blockers": [
		[18, 44, 156, 112]
	],
	"feet_anchor": [96.0, 158.4],
	"position": [384, 960],
	"size": [192, 176],
	"texture": "res://labs/skeleton_lab/assets/qinghe_town_v3/house_granary.png"
}
const _EDGE_PORTS := [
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
const _LOCATIONS := [
	{
		"id": "location.qinghe.eastern_fields.terraced_farms",
		"anchor": [640, 512],
		"bounds": [160, 128, 992, 544]
	},
	{
		"id": "location.qinghe.eastern_fields.escort_waystation",
		"anchor": [1536, 1024],
		"bounds": [1184, 608, 800, 704]
	},
	{
		"id": "location.qinghe.eastern_fields.irrigation_bridge",
		"anchor": [2432, 1536],
		"bounds": [2224, 1408, 416, 256]
	},
	{
		"id": "location.qinghe.eastern_fields.keeper_hut",
		"anchor": [480, 1140],
		"bounds": [336, 912, 320, 320]
	}
]
static var _geometry_cache: Dictionary = {}


## Detached plain source DTO. No scene/resource/physics objects or mutable cache
## references escape. Imported model anchors and occluders are checked against it.
static func definition() -> Dictionary:
	return _DEFINITION.duplicate(true)


static func is_valid_definition(data: Variant) -> bool:
	return _same_value_types(data, _DEFINITION)


## The routes already use accepted feet. The public port stub is appended by
## compose, with the same source body-origin -> foot conversion as other maps.
static func route_paths() -> Array:
	var result: Array = []
	for route_v: Variant in _DEFINITION["routes"] as Array:
		var route := route_v as Dictionary
		result.append({"key": route["key"], "half_width": route["half_width"],
			"points": (route["points"] as Array).duplicate(true)})
	return result


static func location_bounds() -> Array:
	return (_DEFINITION["proposed_location_bounds"] as Array).duplicate(true)


## Full source admission, including its derived collision. The source compiler
## uses only _has_authored_inputs to avoid a cyclic validation dependency.
static func matches_template(template: Dictionary) -> bool:
	return _has_authored_inputs(template) \
		and is_valid(template.get("continuous_landscape"), template)


static func build(template: Dictionary) -> Dictionary:
	if not _has_authored_inputs(template):
		return {}
	return _geometry().duplicate(true)


static func is_valid(data: Variant, template: Dictionary) -> bool:
	return _has_authored_inputs(template) and _same_value_types(data, _geometry())


static func _has_authored_inputs(template: Dictionary) -> bool:
	if template.get("id") != TEMPLATE_ID or template.get("local_definition_id") != TILE_ID \
			or template.get("local_profile") != "escort_farmland" \
			or not _same_value_types(template.get("world_size"), WORLD_SIZE) \
			or not is_valid_definition(template.get("eastern_fields_layout")) \
			or not _same_value_types(template.get("edge_ports"), _EDGE_PORTS) \
			or not _same_value_types(template.get("region_props"), [_KEEPER_PROP]):
		return false
	var expected_routes := route_paths()
	expected_routes.append({"half_width": 42.0, "points": [[96.0, 816.0], [20.0, 816.0]],
		"edge_port_id": "edge.qinghe.eastern_fields.west_bamboo"})
	# Array numeric values from the existing compose port adder are floats.
	if not _same_value_types(template.get("route_paths"), expected_routes):
		return false
	var locations_v: Variant = template.get("local_locations")
	if not locations_v is Array or (locations_v as Array).size() != _LOCATIONS.size():
		return false
	for index in _LOCATIONS.size():
		if not locations_v[index] is Dictionary:
			return false
		var actual := locations_v[index] as Dictionary
		for key: String in ["id", "anchor", "bounds"]:
			if not _same_value_types(actual.get(key), _LOCATIONS[index][key]):
				return false
	var kit_v: Variant = template.get("landscape_kit")
	if not kit_v is Dictionary or kit_v.get("field_patches") != [] or kit_v.get("crop_positions") != []:
		return false
	# Canonical actors/actions are deliberately not copied from a baseline. The
	# owning catalog validates live source projections and complete actor patrols.
	return true


static func _geometry() -> Dictionary:
	if not _geometry_cache.is_empty():
		return _geometry_cache
	var river := _DEFINITION["river"] as Dictionary
	var line := river["centerline"] as Array
	var water: Array = []
	var bridges: Array = []
	var water_set: Dictionary = {}
	var bridge_set: Dictionary = {}
	for y in int(WORLD_SIZE[1]) / CELL:
		for x in int(WORLD_SIZE[0]) / CELL:
			var cell := Vector2i(x, y)
			var center := Vector2(cell * CELL) + Vector2.ONE * CELL * 0.5
			if _distance_to_polyline(center, line) > float(river["half_width"]):
				continue
			water.append([x, y])
			water_set[cell] = true
			for bridge_v: Variant in _DEFINITION["bridges"] as Array:
				var bridge := bridge_v as Dictionary
				if _rect(bridge["walk_surface"] as Array).has_point(center):
					bridges.append([x, y])
					bridge_set[cell] = true
					break
	var solids: Array = []
	for row_v: Variant in _DEFINITION["solid_rects"] as Array:
		var row := row_v as Dictionary
		# The unchanged keeper region_prop owns this exact blocker once.
		if row["key"] == "keeper_base":
			continue
		solids.append({"id": row["key"], "kind": row["kind"], "rect": (row["rect"] as Array).duplicate()})
	for bridge_v: Variant in _DEFINITION["bridges"] as Array:
		var bridge := bridge_v as Dictionary
		var rails := bridge["rail_solids"] as Array
		for index in rails.size():
			solids.append({"id": String(bridge["key"]) + "_rail_%d" % index,
				"kind": "bridge_rail", "rect": (rails[index] as Array).duplicate()})
	for tree_v: Variant in _DEFINITION["render_entities"]["trunks"] as Array:
		var tree := tree_v as Dictionary
		solids.append({"id": tree["key"], "kind": "tree_trunk",
			"rect": (tree["source_base"] as Array).duplicate()})
	var clearings: Array = []
	for index in 3:
		clearings.append({"rect": (_LOCATIONS[index]["bounds"] as Array).duplicate(),
			"kind": ["orchard", "compound", "bridge"][index]})
	_geometry_cache = {"schema": SCHEMA, "cell_size": CELL,
		"river": line.duplicate(true), "water_cells": water, "bridge_cells": bridges,
		"water_blockers": _water_runs(water_set, bridge_set), "solid_features": solids,
		"landmark_props": [], "clearings": clearings, "scenery": []}
	return _geometry_cache


static func _water_runs(water: Dictionary, bridges: Dictionary) -> Array:
	var result: Array = []
	for y in int(WORLD_SIZE[1]) / CELL:
		var start := -1
		for x in int(WORLD_SIZE[0]) / CELL + 1:
			var blocked := water.has(Vector2i(x, y)) and not bridges.has(Vector2i(x, y))
			if blocked and start < 0:
				start = x
			elif not blocked and start >= 0:
				result.append([start * CELL, y * CELL, (x - start) * CELL, CELL])
				start = -1
	return result


static func _distance_to_polyline(point: Vector2, line: Array) -> float:
	var best := INF
	for index in line.size() - 1:
		var start := _point(line[index] as Array)
		var delta := _point(line[index + 1] as Array) - start
		var fraction := clampf((point - start).dot(delta) / delta.length_squared(), 0.0, 1.0)
		best = minf(best, point.distance_to(start + fraction * delta))
	return best


static func _same_value_types(actual: Variant, expected: Variant) -> bool:
	if typeof(actual) != typeof(expected):
		return false
	if expected is Dictionary:
		var actual_map := actual as Dictionary
		var expected_map := expected as Dictionary
		if actual_map.size() != expected_map.size():
			return false
		for key: Variant in expected_map:
			if not actual_map.has(key) or not _same_value_types(actual_map[key], expected_map[key]):
				return false
		return true
	if expected is Array:
		var actual_array := actual as Array
		var expected_array := expected as Array
		if actual_array.size() != expected_array.size():
			return false
		for index in expected_array.size():
			if not _same_value_types(actual_array[index], expected_array[index]):
				return false
		return true
	return actual == expected


static func _point(values: Array) -> Vector2:
	return Vector2(float(values[0]), float(values[1]))


static func _rect(values: Array) -> Rect2:
	return Rect2(float(values[0]), float(values[1]), float(values[2]), float(values[3]))
