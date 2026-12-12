class_name QingheTownLayout
extends RefCounted


static func exit_projection_binding(projected: Dictionary) -> String:
	var offer: Dictionary = {}
	var offer_v: Variant = projected.get("offer", null)
	if offer_v is Dictionary:
		offer = (offer_v as Dictionary).duplicate(true)
	return StateHash.of({
		"exit_id": String(projected.get("exit_id", "")),
		"target_id": String(projected.get("target_id", "")),
		"target_name": String(projected.get("target_name", "")),
		"offer": offer,
	})

## Closed, handcrafted geometry for the Qinghe town template. A second regional
## town may reuse this visual layout, while canonical world ids and services stay
## owned by Main/GameState rather than this renderer vocabulary.

const TILE_ID := "tile.qinghe.town"
const LIUXI_TEMPLATE_TILE_ID := "tile.qinghe.stone_buddha_cliff"
const TEMPLATE_TILE_IDS: PackedStringArray = [TILE_ID, LIUXI_TEMPLATE_TILE_ID]
const SITE_STREET := "street"
const FLOOR_EXTERIOR := "exterior"
const FLOOR_1 := "floor_1"
const FLOOR_2 := "floor_2"
const SIHAI_INN_ID := "qinghe.sihai_inn"
const EAST_TEAHOUSE_ID := "qinghe.east_teahouse"
const SOUTH_RESIDENCE_ID := "qinghe.south_residence"
const EAST_TEAHOUSE_FLOOR_1_ENVIRONMENT := "east_teahouse_floor_1"
const EXIT_WEST_GATE := "west_gate"
const VIOLENT_TARGET_SEED_KEYS: PackedStringArray = [
	"target_id", "display_name", "environment_key", "encounter_id", "protected",
	"state_allowed", "state_reason", "pre_state_hash",
]
const VIOLENT_LOCALITY_KEYS: PackedStringArray = [
	"target_id", "site", "floor", "visible", "same_floor", "focused", "in_range",
	"reachable", "player_position", "target_position", "player_cell", "target_cell",
]
const VIOLENT_TARGET_DTO_KEYS: PackedStringArray = [
	"target_id", "display_name", "environment_key", "encounter_id", "visible",
	"same_floor", "reachable", "protected", "allowed", "reason", "binding",
]

const CELL_SIZE := 16
const GRID_SIZE := Vector2i(160, 112)
const MAP_SIZE := Vector2(2560, 1792)
const VIEWPORT_SIZE := Vector2(640, 360)
const EXTERIOR_SPAWN_CELL := Vector2i(2, 28)
const CAMERA_ROUTE_START := Vector2i(2, 28)
const CAMERA_ROUTE_END := Vector2i(75, 36)
const JUNCTION_CELL := Vector2i(52, 28)
const RIVAL_CELL := Vector2i(66, 29)
const JUNCTION_POSITION := Vector2(840, 456)
const RIVAL_POSITION := Vector2(1064, 472)
const DECLARED_EXITS := [
	{
		"id": EXIT_WEST_GATE,
		"cell": Vector2i(0, 28),
		"target_id": "tile.qinghe.bamboo_road",
		"name_key": "town_exit_west_gate",
	},
]


static func supports_tile(tile_id: String) -> bool:
	return TEMPLATE_TILE_IDS.has(tile_id)
const ROAD_RECTS := [
	Rect2i(0, 27, 95, 4),
	Rect2i(42, 23, 20, 12),
	Rect2i(50, 19, 6, 18),
	Rect2i(13, 19, 3, 8),
	Rect2i(32, 19, 3, 8),
	Rect2i(52, 19, 3, 8),
	Rect2i(16, 31, 3, 5),
	Rect2i(40, 31, 3, 5),
	Rect2i(74, 31, 3, 5),
	Rect2i(95, 27, 53, 4),
	Rect2i(8, 21, 53, 2),
	Rect2i(28, 33, 4, 35),
	Rect2i(54, 31, 4, 41),
	Rect2i(96, 27, 4, 49),
	Rect2i(120, 18, 6, 10),
	Rect2i(108, 22, 30, 3),
	Rect2i(120, 31, 4, 48),
	Rect2i(107, 56, 31, 3),
	Rect2i(144, 4, 3, 78),
	Rect2i(8, 66, 26, 3),
	Rect2i(34, 67, 29, 3),
	Rect2i(64, 70, 25, 3),
	Rect2i(90, 74, 20, 3),
	Rect2i(114, 77, 23, 3),
	Rect2i(138, 80, 18, 3),
	Rect2i(31, 66, 4, 4),
	Rect2i(61, 67, 4, 5),
	Rect2i(88, 70, 4, 5),
	Rect2i(108, 74, 6, 5),
	Rect2i(134, 77, 6, 5),
	Rect2i(8, 86, 26, 3),
	Rect2i(34, 88, 28, 3),
	Rect2i(64, 91, 24, 3),
	Rect2i(88, 96, 24, 3),
	Rect2i(112, 99, 42, 3),
	Rect2i(30, 86, 5, 5),
	Rect2i(60, 88, 5, 6),
	Rect2i(86, 91, 5, 7),
	Rect2i(110, 96, 5, 6),
	Rect2i(28, 84, 4, 24),
]

const BUILDINGS := [
	{
		"id": "qinghe.yunshang_cloth", "name_key": "building_yunshang_cloth",
		"footprint": Rect2i(8, 5, 13, 14), "door_cell": Vector2i(14, 18),
		"art_column": 0, "sign_column": 0, "floors": [FLOOR_1, FLOOR_2],
		"stair_cell": Vector2i(19, 7),
		"partitions": {
			FLOOR_1: [Rect2i(15, 6, 1, 4), Rect2i(15, 11, 1, 5)],
			FLOOR_2: [Rect2i(13, 10, 2, 1), Rect2i(16, 10, 2, 1)],
		},
		"expected_reachable": {FLOOR_1: 108, FLOOR_2: 117},
	},
	{
		"id": "qinghe.huichun_clinic", "name_key": "building_huichun_clinic",
		"footprint": Rect2i(27, 5, 13, 14), "door_cell": Vector2i(33, 18),
		"art_column": 1, "sign_column": 1, "floors": [FLOOR_1],
		"partitions": {FLOOR_1: [Rect2i(34, 11, 2, 1), Rect2i(37, 11, 2, 1)]},
		"expected_reachable": {FLOOR_1: 113},
	},
	{
		"id": "qinghe.east_teahouse", "name_key": "building_east_teahouse",
		"footprint": Rect2i(46, 4, 15, 15), "door_cell": Vector2i(53, 18),
		"art_column": 4, "sign_column": 5, "floors": [FLOOR_1],
		"partitions": {FLOOR_1: [Rect2i(53, 5, 1, 4), Rect2i(53, 10, 1, 4)]},
		"expected_reachable": {FLOOR_1: 145},
	},
	{
		"id": "qinghe.sihai_inn", "name_key": "building_sihai_inn",
		"footprint": Rect2i(10, 36, 15, 15), "door_cell": Vector2i(17, 36),
		"art_column": 2, "sign_column": 2, "floors": [FLOOR_1, FLOOR_2],
		"stair_cell": Vector2i(23, 48),
		"partitions": {
			FLOOR_1: [Rect2i(17, 39, 1, 4), Rect2i(17, 44, 1, 6)],
			FLOOR_2: [Rect2i(18, 39, 1, 4), Rect2i(18, 44, 1, 3)],
		},
		"expected_reachable": {FLOOR_1: 145, FLOOR_2: 152},
	},
	{
		"id": "qinghe.post_station", "name_key": "building_post_station",
		"footprint": Rect2i(34, 36, 15, 14), "door_cell": Vector2i(41, 36),
		"art_column": 3, "sign_column": 3, "floors": [FLOOR_1],
		"partitions": {FLOOR_1: [Rect2i(35, 42, 6, 1), Rect2i(42, 42, 2, 1)]},
		"expected_reachable": {FLOOR_1: 135},
	},
	{
		"id": "qinghe.six_doors", "name_key": "building_six_doors",
		"footprint": Rect2i(68, 36, 16, 15), "door_cell": Vector2i(75, 36),
		"art_column": 5, "sign_column": 4, "floors": [FLOOR_1],
		"partitions": {FLOOR_1: [Rect2i(75, 40, 1, 4), Rect2i(75, 45, 1, 5)]},
		"expected_reachable": {FLOOR_1: 159},
	},
	{
		"id": SOUTH_RESIDENCE_ID, "name_key": "building_south_residence",
		"footprint": Rect2i(8, 94, 12, 11), "door_cell": Vector2i(14, 94),
		"art_column": 0, "sign_column": 0, "floors": [FLOOR_1],
		"partitions": {FLOOR_1: []},
		"expected_reachable": {FLOOR_1: 87},
		"residential": true, "house_art": "residence",
	},
]

## Exactly eight named projections admitted by the sealed density contract.
## art_kind/art_column select existing silhouettes; the cell is authored in the
## same world-space grid as its building, never generated from presentation art.
const NPCS := [
	{"id": "npc.qinghe.liu_yunniang", "name_key": "npc_liu_yunniang_name",
		"talk_key": "talk_liu_yunniang", "role_key": "role_clothing", "site_id": "qinghe.yunshang_cloth",
		"floor_id": FLOOR_1, "cell": Vector2i(11, 10), "art_kind": "ambient", "art_column": 3},
	{"id": "npc.qinghe.lin_wan", "name_key": "npc_lin_wan_name",
		"talk_key": "talk_lin_wan", "role_key": "town_recovery_title", "site_id": "qinghe.huichun_clinic",
		"floor_id": FLOOR_1, "cell": Vector2i(30, 10), "art_kind": "lin_wan", "art_column": 0},
	{"id": "npc.qinghe.a_he", "name_key": "npc_a_he_name",
		"talk_key": "talk_a_he", "role_key": "role_teahouse", "site_id": "qinghe.east_teahouse",
		"floor_id": FLOOR_1, "cell": Vector2i(49, 10), "art_kind": "a_he", "art_column": 0},
	{"id": "npc.qinghe.shen_shuoshu", "name_key": "npc_shen_shuoshu_name",
		"talk_key": "talk_shen_shuoshu", "role_key": "role_storyteller", "site_id": "qinghe.east_teahouse",
		"floor_id": FLOOR_1, "cell": Vector2i(57, 12), "art_kind": "storyteller", "art_column": 0},
	{"id": "npc.qinghe.liang_sihai", "name_key": "npc_liang_sihai_name",
		"talk_key": "talk_liang_sihai", "role_key": "role_innkeeper", "site_id": "qinghe.sihai_inn",
		"floor_id": FLOOR_1, "cell": Vector2i(13, 42), "art_kind": "ambient", "art_column": 0},
	{"id": "npc.qinghe.song_sao", "name_key": "npc_song_sao_name",
		"talk_key": "talk_song_sao", "role_key": "role_kitchen", "site_id": "qinghe.sihai_inn",
		"floor_id": FLOOR_1, "cell": Vector2i(20, 46), "art_kind": "ambient", "art_column": 1},
	{"id": "npc.qinghe.zhao_yicheng", "name_key": "npc_zhao_yicheng_name",
		"talk_key": "talk_zhao_yicheng", "role_key": "role_post_station", "site_id": "qinghe.post_station",
		"floor_id": FLOOR_1, "cell": Vector2i(44, 42), "art_kind": "ambient", "art_column": 2},
	{"id": "npc.qinghe.lu_qing", "name_key": "npc_lu_qing_name",
		"talk_key": "talk_lu_qing", "role_key": "role_six_doors", "site_id": "qinghe.six_doors",
		"floor_id": FLOOR_1, "cell": Vector2i(78, 43), "art_kind": "lu_qing", "art_column": 0},
]

## Exterior population is presentation-only and deliberately has no gameplay
## focus anchor. These positions are adapted onto admitted walkable road cells.
const EXTERIOR_AMBIENT := [
	{"cell": Vector2i(7, 28), "art_kind": "ambient", "art_column": 0},
	{"cell": Vector2i(12, 29), "art_kind": "ambient", "art_column": 1},
	{"cell": Vector2i(28, 28), "art_kind": "ambient", "art_column": 4},
	{"cell": Vector2i(36, 29), "art_kind": "ambient", "art_column": 5},
	{"cell": Vector2i(63, 28), "art_kind": "ambient", "art_column": 6},
	{"cell": Vector2i(82, 29), "art_kind": "ambient", "art_column": 2},
	{"cell": Vector2i(17, 28), "art_kind": "ambient", "art_column": 4},
	{"cell": Vector2i(22, 30), "art_kind": "ambient", "art_column": 7},
	{"cell": Vector2i(33, 29), "art_kind": "ambient", "art_column": 5},
	{"cell": Vector2i(45, 28), "art_kind": "ambient", "art_column": 6},
	{"cell": Vector2i(53, 22), "art_kind": "ambient", "art_column": 7},
	{"cell": Vector2i(51, 25), "art_kind": "ambient", "art_column": 4},
	{"cell": Vector2i(57, 30), "art_kind": "ambient", "art_column": 5},
	{"cell": Vector2i(71, 29), "art_kind": "ambient", "art_column": 6},
	{"cell": Vector2i(79, 28), "art_kind": "ambient", "art_column": 7},
	{"cell": Vector2i(88, 30), "art_kind": "ambient", "art_column": 4},
	{"cell": Vector2i(41, 33), "art_kind": "ambient", "art_column": 5},
	{"cell": Vector2i(75, 33), "art_kind": "ambient", "art_column": 6},
	{"cell": Vector2i(14, 21), "art_kind": "ambient", "art_column": 7},
	{"cell": Vector2i(33, 24), "art_kind": "ambient", "art_column": 4},
	{"cell": Vector2i(56, 35), "art_kind": "ambient", "art_column": 0},
	{"cell": Vector2i(29, 56), "art_kind": "ambient", "art_column": 1},
	{"cell": Vector2i(30, 65), "art_kind": "ambient", "art_column": 2},
	{"cell": Vector2i(55, 61), "art_kind": "ambient", "art_column": 3},
	{"cell": Vector2i(97, 49), "art_kind": "ambient", "art_column": 4},
	{"cell": Vector2i(98, 68), "art_kind": "ambient", "art_column": 5},
	{"cell": Vector2i(121, 22), "art_kind": "ambient", "art_column": 6},
	{"cell": Vector2i(124, 23), "art_kind": "ambient", "art_column": 7},
	{"cell": Vector2i(122, 39), "art_kind": "ambient", "art_column": 0},
	{"cell": Vector2i(121, 53), "art_kind": "ambient", "art_column": 1},
	{"cell": Vector2i(114, 57), "art_kind": "ambient", "art_column": 2},
	{"cell": Vector2i(130, 57), "art_kind": "ambient", "art_column": 3},
	{"cell": Vector2i(122, 69), "art_kind": "ambient", "art_column": 4},
	{"cell": Vector2i(145, 16), "art_kind": "ambient", "art_column": 5},
	{"cell": Vector2i(145, 39), "art_kind": "ambient", "art_column": 6},
	{"cell": Vector2i(145, 61), "art_kind": "ambient", "art_column": 7},
	{"cell": Vector2i(146, 78), "art_kind": "ambient", "art_column": 0},
	{"cell": Vector2i(39, 69), "art_kind": "ambient", "art_column": 1},
	{"cell": Vector2i(75, 72), "art_kind": "ambient", "art_column": 2},
	{"cell": Vector2i(93, 76), "art_kind": "ambient", "art_column": 3},
	{"cell": Vector2i(31, 75), "art_kind": "ambient", "art_column": 4},
	{"cell": Vector2i(106, 85), "art_kind": "ambient", "art_column": 5},
	{"cell": Vector2i(31, 87), "art_kind": "ambient", "art_column": 6},
	{"cell": Vector2i(55, 89), "art_kind": "ambient", "art_column": 7},
	{"cell": Vector2i(77, 92), "art_kind": "ambient", "art_column": 0},
	{"cell": Vector2i(96, 97), "art_kind": "ambient", "art_column": 1},
	{"cell": Vector2i(120, 100), "art_kind": "ambient", "art_column": 2},
	{"cell": Vector2i(145, 100), "art_kind": "ambient", "art_column": 3},
]


## The continuous compound keeps the source west gate and service core.
## New streets, walled work courts, river quays and south-bank yards extend its
## local footprint; none of these scenery areas is a new canonical site.
const PERIMETER_SOLIDS := [
	Rect2i(0, 0, 160, 3), Rect2i(0, 110, 160, 2),
]
const CANAL_TOP_ROW := 70
## Connected authored river bands; bridge decks are the only walkable crossings.
## These are local scenery/collision, never world edges, costs or source sites.
const RIVER_RECTS := [
	Rect2i(0, 70, 36, 10),
	Rect2i(32, 72, 32, 10),
	Rect2i(60, 75, 30, 11),
	Rect2i(86, 79, 28, 11),
	Rect2i(110, 82, 28, 11),
	Rect2i(134, 84, 26, 12),
]
const BRIDGES := [
	Rect2i(28, 67, 6, 18),
	Rect2i(104, 76, 6, 20),
]
## Material patches connect street work areas to the same native grass/dirt kit.
## A field/garden appearance creates no harvest action, resource or persistent fact.
const EXTERIOR_SURFACES := [
	{"kind": "packed_earth", "rect": Rect2i(104, 18, 36, 7)},
	{"kind": "packed_earth", "rect": Rect2i(104, 48, 36, 16)},
	{"kind": "packed_earth", "rect": Rect2i(84, 38, 16, 15)},
	{"kind": "packed_earth", "rect": Rect2i(14, 55, 10, 9)},
	{"kind": "packed_earth", "rect": Rect2i(8, 63, 36, 7)},
	{"kind": "packed_earth", "rect": Rect2i(64, 67, 33, 5)},
	{"kind": "garden", "rect": Rect2i(147, 18, 10, 7)},
	{"kind": "garden", "rect": Rect2i(146, 50, 12, 5)},
	{"kind": "field", "rect": Rect2i(4, 82, 20, 4)},
	{"kind": "field", "rect": Rect2i(21, 96, 6, 13)},
	{"kind": "field", "rect": Rect2i(36, 106, 21, 4)},
	{"kind": "field", "rect": Rect2i(114, 103, 41, 7)},
]

## Non-interactive exterior scenery for the continuous compound. `solid` cells join exterior
## collision so a prop never reads as walk-through; `kind`/`art` are renderer
## vocabulary only, never content IDs, save fields or interaction anchors.
## Sprites anchor bottom-centre on the bottom edge of `solid` unless `house`.
const EXTERIOR_SCENERY := [
	{"kind": "house", "art": "residence", "solid": Rect2i(64, 5, 12, 11)},
	{"kind": "house", "art": "school", "solid": Rect2i(80, 5, 12, 11)},
	{"kind": "house", "art": "granary", "solid": Rect2i(106, 6, 12, 11)},
	{"kind": "house", "art": "shops_row", "solid": Rect2i(62, 16, 12, 11)},
	{"kind": "house", "art": "wineshop", "solid": Rect2i(78, 16, 12, 11)},
	{"kind": "house", "art": "shop_narrow", "solid": Rect2i(21, 5, 6, 11)},
	{"kind": "house", "art": "shop_narrow_mirror", "solid": Rect2i(40, 5, 6, 11)},
	{"kind": "house", "art": "dwelling", "solid": Rect2i(1, 5, 7, 11)},
	{"kind": "house", "art": "dwelling_mirror", "solid": Rect2i(1, 38, 7, 11)},
	{"kind": "house", "art": "smithy", "solid": Rect2i(106, 36, 8, 11)},
	{"kind": "house", "art": "compound", "solid": Rect2i(126, 6, 11, 11)},
	{"kind": "stall", "art": 0, "solid": Rect2i(36, 23, 3, 2)},
	{"kind": "stall", "art": 1, "solid": Rect2i(21, 23, 3, 2)},
	{"kind": "stall", "art": 2, "solid": Rect2i(63, 31, 3, 2)},
	{"kind": "stall", "art": 3, "solid": Rect2i(26, 31, 3, 2)},
	{"kind": "stall", "art": 1, "solid": Rect2i(28, 23, 3, 2)},
	{"kind": "stall", "art": 3, "solid": Rect2i(18, 23, 3, 2)},
	{"kind": "stall", "art": 0, "solid": Rect2i(36, 31, 3, 2)},
	{"kind": "stall", "art": 2, "solid": Rect2i(70, 31, 3, 2)},
	{"kind": "decor", "art": 4, "solid": Rect2i(6, 26, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(25, 26, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(40, 26, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(59, 20, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(92, 26, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(8, 31, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(31, 31, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(68, 31, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(84, 31, 1, 1)},
	{"kind": "decor", "art": 6, "solid": Rect2i(43, 20, 2, 1)},
	{"kind": "decor", "art": 0, "solid": Rect2i(34, 51, 2, 2)},
	{"kind": "decor", "art": 2, "solid": Rect2i(49, 44, 2, 1)},
	{"kind": "decor", "art": 3, "solid": Rect2i(88, 33, 2, 1)},
	{"kind": "decor", "art": 10, "solid": Rect2i(64, 44, 2, 1)},
	{"kind": "decor", "art": 12, "solid": Rect2i(38, 51, 2, 1)},
	{"kind": "decor", "art": 13, "solid": Rect2i(66, 47, 1, 1)},
	{"kind": "yard", "art": 0, "solid": Rect2i(62, 34, 1, 1)},
	{"kind": "yard", "art": 1, "solid": Rect2i(65, 34, 1, 1)},
	{"kind": "yard", "art": 2, "solid": Rect2i(68, 34, 1, 1)},
	{"kind": "yard", "art": 3, "solid": Rect2i(71, 34, 1, 1)},
	{"kind": "yard", "art": 4, "solid": Rect2i(73, 34, 1, 1)},
	{"kind": "prop", "art": 16, "solid": Rect2i(9, 19, 1, 1)},
	{"kind": "prop", "art": 8, "solid": Rect2i(19, 19, 1, 1)},
	{"kind": "prop", "art": 0, "solid": Rect2i(20, 19, 1, 1)},
	{"kind": "prop", "art": 24, "solid": Rect2i(28, 19, 1, 1)},
	{"kind": "prop", "art": 40, "solid": Rect2i(29, 19, 1, 1)},
	{"kind": "prop", "art": 26, "solid": Rect2i(38, 19, 1, 1)},
	{"kind": "prop", "art": 18, "solid": Rect2i(47, 19, 1, 1)},
	{"kind": "prop", "art": 17, "solid": Rect2i(59, 19, 1, 1)},
	{"kind": "prop", "art": 43, "solid": Rect2i(60, 19, 1, 1)},
	{"kind": "prop", "art": 20, "solid": Rect2i(11, 35, 1, 1)},
	{"kind": "prop", "art": 22, "solid": Rect2i(12, 35, 1, 1)},
	{"kind": "prop", "art": 2, "solid": Rect2i(23, 35, 1, 1)},
	{"kind": "prop", "art": 32, "solid": Rect2i(35, 35, 1, 1)},
	{"kind": "prop", "art": 33, "solid": Rect2i(47, 35, 1, 1)},
	{"kind": "prop", "art": 48, "solid": Rect2i(69, 35, 1, 1)},
	{"kind": "prop", "art": 49, "solid": Rect2i(82, 35, 1, 1)},
	{"kind": "prop", "art": 56, "solid": Rect2i(59, 52, 2, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(2, 17, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(5, 20, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(24, 17, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(44, 17, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(41, 17, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(62, 12, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(91, 22, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(92, 19, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(3, 33, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(9, 51, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(27, 51, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(81, 41, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(79, 52, 1, 1)},
	{"kind": "decor", "art": 8, "solid": Rect2i(2, 52, 1, 1)},
	{"kind": "boat", "art": 0, "solid": Rect2i(17, 77, 5, 1)},
	{"kind": "boat", "art": 1, "solid": Rect2i(74, 82, 5, 1)},
	{"kind": "decor", "art": 9, "solid": Rect2i(46, 51, 1, 1)},
	{"kind": "decor", "art": 14, "solid": Rect2i(82, 45, 1, 1)},
	{"kind": "decor", "art": 15, "solid": Rect2i(92, 34, 1, 1)},
	{"kind": "decor", "art": 14, "solid": Rect2i(22, 17, 1, 1)},
	{"kind": "decor", "art": 8, "solid": Rect2i(93, 11, 1, 1)},
	{"kind": "house", "art": "granary", "solid": Rect2i(125, 36, 12, 11)},
	{"kind": "house", "art": "dwelling", "solid": Rect2i(149, 6, 7, 11)},
	{"kind": "house", "art": "dwelling_mirror", "solid": Rect2i(149, 38, 7, 11)},
	{"kind": "house", "art": "shop_narrow", "solid": Rect2i(148, 56, 6, 11)},
	{"kind": "house", "art": "dwelling", "solid": Rect2i(149, 69, 7, 11)},
	{"kind": "house", "art": "dwelling", "solid": Rect2i(4, 54, 7, 11)},
	{"kind": "house", "art": "smithy", "solid": Rect2i(35, 54, 8, 11)},
	{"kind": "house", "art": "shop_narrow", "solid": Rect2i(64, 55, 6, 11)},
	{"kind": "house", "art": "dwelling_mirror", "solid": Rect2i(77, 55, 7, 11)},
	{"kind": "house", "art": "shops_row", "solid": Rect2i(84, 55, 12, 11)},
	{"kind": "house", "art": "residence", "solid": Rect2i(36, 94, 12, 11)},
	{"kind": "house", "art": "dwelling", "solid": Rect2i(51, 95, 7, 11)},
	{"kind": "house", "art": "school", "solid": Rect2i(68, 97, 12, 11)},
	{"kind": "house", "art": "shop_narrow_mirror", "solid": Rect2i(82, 98, 6, 11)},
	{"kind": "wall_h", "art": 0, "solid": Rect2i(102, 4, 40, 1)},
	{"kind": "wall_h", "art": 0, "solid": Rect2i(102, 25, 16, 1)},
	{"kind": "wall_h", "art": 0, "solid": Rect2i(126, 25, 16, 1)},
	{"kind": "wall_h", "art": 0, "solid": Rect2i(102, 34, 16, 1)},
	{"kind": "wall_h", "art": 0, "solid": Rect2i(126, 34, 16, 1)},
	{"kind": "wall_h", "art": 0, "solid": Rect2i(102, 65, 16, 1)},
	{"kind": "wall_h", "art": 0, "solid": Rect2i(126, 65, 16, 1)},
	{"kind": "wall_h", "art": 0, "solid": Rect2i(12, 53, 12, 1)},
	{"kind": "wall_h", "art": 0, "solid": Rect2i(38, 93, 8, 1)},
	{"kind": "wall_v", "art": 0, "solid": Rect2i(102, 5, 1, 20)},
	{"kind": "wall_v", "art": 0, "solid": Rect2i(141, 5, 1, 20)},
	{"kind": "wall_v", "art": 0, "solid": Rect2i(102, 35, 1, 30)},
	{"kind": "wall_v", "art": 0, "solid": Rect2i(141, 35, 1, 30)},
	{"kind": "wall_v", "art": 0, "solid": Rect2i(12, 54, 1, 10)},
	{"kind": "wall_v", "art": 0, "solid": Rect2i(24, 54, 1, 10)},
	{"kind": "yard", "art": 0, "solid": Rect2i(107, 20, 1, 1)},
	{"kind": "yard", "art": 1, "solid": Rect2i(112, 20, 1, 1)},
	{"kind": "yard", "art": 2, "solid": Rect2i(132, 20, 1, 1)},
	{"kind": "yard", "art": 3, "solid": Rect2i(137, 20, 1, 1)},
	{"kind": "prop", "art": 0, "solid": Rect2i(109, 50, 1, 1)},
	{"kind": "prop", "art": 2, "solid": Rect2i(111, 51, 1, 1)},
	{"kind": "prop", "art": 8, "solid": Rect2i(135, 51, 1, 1)},
	{"kind": "prop", "art": 16, "solid": Rect2i(136, 53, 1, 1)},
	{"kind": "prop", "art": 20, "solid": Rect2i(108, 59, 1, 1)},
	{"kind": "prop", "art": 24, "solid": Rect2i(133, 60, 1, 1)},
	{"kind": "prop", "art": 32, "solid": Rect2i(134, 60, 1, 1)},
	{"kind": "prop", "art": 40, "solid": Rect2i(138, 59, 1, 1)},
	{"kind": "prop", "art": 48, "solid": Rect2i(90, 51, 1, 1)},
	{"kind": "prop", "art": 56, "solid": Rect2i(92, 51, 1, 1)},
	{"kind": "prop", "art": 0, "solid": Rect2i(20, 61, 1, 1)},
	{"kind": "prop", "art": 2, "solid": Rect2i(21, 62, 1, 1)},
	{"kind": "prop", "art": 8, "solid": Rect2i(41, 66, 1, 1)},
	{"kind": "prop", "art": 16, "solid": Rect2i(45, 70, 1, 1)},
	{"kind": "prop", "art": 20, "solid": Rect2i(66, 69, 1, 1)},
	{"kind": "prop", "art": 24, "solid": Rect2i(68, 69, 1, 1)},
	{"kind": "prop", "art": 32, "solid": Rect2i(83, 68, 1, 1)},
	{"kind": "prop", "art": 40, "solid": Rect2i(117, 72, 1, 1)},
	{"kind": "prop", "art": 48, "solid": Rect2i(133, 74, 1, 1)},
	{"kind": "prop", "art": 56, "solid": Rect2i(137, 74, 1, 1)},
	{"kind": "prop", "art": 0, "solid": Rect2i(11, 89, 1, 1)},
	{"kind": "prop", "art": 2, "solid": Rect2i(13, 90, 1, 1)},
	{"kind": "prop", "art": 8, "solid": Rect2i(44, 91, 1, 1)},
	{"kind": "prop", "art": 16, "solid": Rect2i(56, 93, 1, 1)},
	{"kind": "prop", "art": 20, "solid": Rect2i(74, 94, 1, 1)},
	{"kind": "prop", "art": 24, "solid": Rect2i(125, 98, 1, 1)},
	{"kind": "prop", "art": 32, "solid": Rect2i(143, 102, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(110, 21, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(134, 21, 1, 1)},
	{"kind": "decor", "art": 12, "solid": Rect2i(114, 62, 1, 1)},
	{"kind": "decor", "art": 10, "solid": Rect2i(136, 62, 1, 1)},
	{"kind": "decor", "art": 6, "solid": Rect2i(47, 63, 1, 1)},
	{"kind": "decor", "art": 0, "solid": Rect2i(58, 64, 1, 1)},
	{"kind": "decor", "art": 3, "solid": Rect2i(94, 68, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(143, 74, 1, 1)},
	{"kind": "decor", "art": 14, "solid": Rect2i(23, 91, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(33, 92, 1, 1)},
	{"kind": "decor", "art": 8, "solid": Rect2i(61, 97, 1, 1)},
	{"kind": "decor", "art": 4, "solid": Rect2i(92, 103, 1, 1)},
	{"kind": "stall", "art": 0, "solid": Rect2i(14, 63, 3, 2)},
	{"kind": "stall", "art": 1, "solid": Rect2i(18, 63, 3, 2)},
	{"kind": "stall", "art": 2, "solid": Rect2i(38, 65, 3, 2)},
	{"kind": "stall", "art": 3, "solid": Rect2i(44, 65, 3, 2)},
	{"kind": "stall", "art": 0, "solid": Rect2i(68, 67, 3, 2)},
	{"kind": "stall", "art": 1, "solid": Rect2i(82, 68, 3, 2)},
	{"kind": "stall", "art": 2, "solid": Rect2i(130, 75, 3, 2)},
	{"kind": "stall", "art": 3, "solid": Rect2i(151, 77, 3, 2)},
	{"kind": "stall", "art": 0, "solid": Rect2i(14, 90, 3, 2)},
	{"kind": "stall", "art": 1, "solid": Rect2i(45, 91, 3, 2)},
	{"kind": "tree", "art": 0, "solid": Rect2i(97, 6, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(99, 13, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(97, 20, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(147, 7, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(147, 20, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(155, 21, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(154, 34, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(147, 53, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(155, 51, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(147, 68, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(157, 72, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(100, 47, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(100, 57, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(100, 64, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(104, 70, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(107, 73, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(114, 74, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(139, 70, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(3, 62, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(6, 66, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(26, 62, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(33, 63, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(46, 58, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(49, 63, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(61, 62, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(71, 62, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(74, 66, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(88, 68, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(4, 84, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(7, 88, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(23, 85, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(25, 90, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(34, 94, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(48, 108, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(59, 103, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(64, 105, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(90, 105, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(95, 94, 1, 1)},
	{"kind": "tree", "art": 3, "solid": Rect2i(116, 102, 1, 1)},
	{"kind": "tree", "art": 4, "solid": Rect2i(126, 102, 1, 1)},
	{"kind": "tree", "art": 0, "solid": Rect2i(137, 102, 1, 1)},
	{"kind": "tree", "art": 1, "solid": Rect2i(150, 104, 1, 1)},
	{"kind": "tree", "art": 2, "solid": Rect2i(156, 106, 1, 1)},
	{"kind": "boat", "art": 0, "solid": Rect2i(42, 80, 5, 1)},
	{"kind": "boat", "art": 1, "solid": Rect2i(119, 89, 5, 1)},
]


## Interior furnishings (v3 art pass): solid 1-cell pieces placed against walls
## so every door, stair, rest bed approach and NPC stays reachable. `art` indexes
## furniture_32.png (8 columns) or yard_32x48.png when `atlas` is "yard".
const INTERIOR_FURNISHINGS := {
	"qinghe.yunshang_cloth": {
		FLOOR_1: [
			{"cell": Vector2i(9, 6), "art": 48}, {"cell": Vector2i(10, 6), "art": 53},
			{"cell": Vector2i(12, 6), "art": 55}, {"cell": Vector2i(13, 6), "art": 54},
			{"cell": Vector2i(18, 6), "art": 57}, {"cell": Vector2i(19, 15), "art": 23},
			{"cell": Vector2i(9, 16), "art": 52}, {"cell": Vector2i(16, 16), "art": 36},
			# Shop floor: a serving counter across the south and bolt racks down the
			# west wall, so the west room reads as the place you buy cloth.
			{"cell": Vector2i(10, 15), "art": 39}, {"cell": Vector2i(11, 15), "art": 38},
			{"cell": Vector2i(9, 8), "art": 55}, {"cell": Vector2i(9, 11), "art": 54},
			{"cell": Vector2i(9, 13), "art": 53},
			# Back room: a screen, a ledger shelf and a lamp by the stair.
			{"cell": Vector2i(17, 9), "art": 45}, {"cell": Vector2i(18, 12), "art": 31},
			{"cell": Vector2i(17, 16), "art": 49},
		],
		FLOOR_2: [
			{"cell": Vector2i(9, 6), "art": 24}, {"cell": Vector2i(11, 6), "art": 27},
			{"cell": Vector2i(17, 13), "art": 28}, {"cell": Vector2i(19, 16), "art": 44},
			{"cell": Vector2i(9, 16), "art": 58},
			# Upstairs is where the family lives: chests and a bed against each wall,
			# a screen dividing the sleeping half, a candelabra by the landing.
			{"cell": Vector2i(12, 6), "art": 22}, {"cell": Vector2i(9, 8), "art": 30},
			{"cell": Vector2i(18, 6), "art": 21}, {"cell": Vector2i(11, 12), "art": 46},
			{"cell": Vector2i(9, 13), "art": 50}, {"cell": Vector2i(18, 8), "art": 29},
		],
	},
	"qinghe.huichun_clinic": {
		FLOOR_1: [
			{"cell": Vector2i(28, 6), "art": 33}, {"cell": Vector2i(29, 6), "art": 33},
			{"cell": Vector2i(31, 6), "art": 13}, {"cell": Vector2i(36, 6), "art": 14},
			{"cell": Vector2i(37, 6), "art": 15}, {"cell": Vector2i(38, 16), "art": 60},
			{"cell": Vector2i(36, 14), "art": 26}, {"cell": Vector2i(28, 15), "art": 5},
			# North of the partition is the dispensary: herb shelves and jar racks.
			{"cell": Vector2i(32, 6), "art": 25}, {"cell": Vector2i(28, 8), "art": 24},
			{"cell": Vector2i(38, 8), "art": 31}, {"cell": Vector2i(38, 9), "art": 13},
			# South of it is where patients are seen: a bed, stools, a screen.
			{"cell": Vector2i(28, 13), "art": 19}, {"cell": Vector2i(30, 16), "art": 18},
			{"cell": Vector2i(33, 16), "art": 12}, {"cell": Vector2i(37, 13), "art": 45},
		],
	},
	"qinghe.east_teahouse": {
		FLOOR_1: [
			{"cell": Vector2i(47, 5), "art": 62}, {"cell": Vector2i(48, 5), "art": 14},
			{"cell": Vector2i(48, 12), "art": 39}, {"cell": Vector2i(48, 15), "art": 1},
			{"cell": Vector2i(51, 15), "art": 4}, {"cell": Vector2i(56, 15), "art": 6},
			{"cell": Vector2i(59, 8), "art": 2}, {"cell": Vector2i(57, 5), "art": 45},
			# East of the partition is the tea floor: tables with stools beside them,
			# laid out in aisles so customers and the storyteller both have room.
			{"cell": Vector2i(55, 6), "art": 0}, {"cell": Vector2i(56, 7), "art": 10},
			{"cell": Vector2i(58, 6), "art": 3}, {"cell": Vector2i(55, 10), "art": 5},
			{"cell": Vector2i(58, 11), "art": 11}, {"cell": Vector2i(55, 13), "art": 7},
			# West of it is the back kitchen: stoves and a water jar rack.
			{"cell": Vector2i(47, 7), "art": 56}, {"cell": Vector2i(47, 11), "art": 58},
			{"cell": Vector2i(49, 13), "art": 24},
		],
	},
	"qinghe.sihai_inn": {
		FLOOR_1: [
			{"cell": Vector2i(11, 37), "art": 38}, {"cell": Vector2i(12, 46), "art": 3},
			{"cell": Vector2i(14, 48), "art": 7}, {"cell": Vector2i(22, 38), "art": 61},
			{"cell": Vector2i(23, 38), "art": 60}, {"cell": Vector2i(19, 41), "art": 8},
			{"cell": Vector2i(23, 44), "art": 10},
			# West of the partition is the common room: tables to eat at, benches by the wall.
			{"cell": Vector2i(12, 39), "art": 63}, {"cell": Vector2i(11, 41), "art": 8},
			{"cell": Vector2i(12, 44), "art": 0}, {"cell": Vector2i(15, 45), "art": 9},
			# East of it is the kitchen the cook works in: stoves, a steamer, a store chest.
			{"cell": Vector2i(19, 44), "art": 56}, {"cell": Vector2i(22, 46), "art": 59},
			{"cell": Vector2i(19, 48), "art": 22}, {"cell": Vector2i(23, 41), "art": 45},
		],
		FLOOR_2: [
			{"cell": Vector2i(20, 38), "art": 29}, {"cell": Vector2i(22, 38), "art": 30},
			{"cell": Vector2i(11, 48), "art": 41}, {"cell": Vector2i(20, 45), "art": 31},
			# Guest rooms: one bed per bay, each with something to put a bundle on.
			# (12,38) is deliberately left open: it is the centre of `sihai_inn_rest_zone()`,
			# the cell the player actually lies down on. A bed drawn there would be a solid
			# obstacle standing exactly where resting happens.
			{"cell": Vector2i(14, 38), "art": 20}, {"cell": Vector2i(12, 41), "art": 21},
			{"cell": Vector2i(12, 45), "art": 19}, {"cell": Vector2i(21, 41), "art": 16},
			{"cell": Vector2i(21, 48), "art": 23}, {"cell": Vector2i(15, 38), "art": 17},
		],
	},
	"qinghe.post_station": {
		FLOOR_1: [
			{"cell": Vector2i(36, 37), "art": 17}, {"cell": Vector2i(37, 37), "art": 23},
			{"cell": Vector2i(45, 39), "art": 34}, {"cell": Vector2i(47, 47), "art": 32},
			{"cell": Vector2i(35, 47), "art": 12},
			# North of the partition is the counter hall where couriers are received.
			{"cell": Vector2i(38, 38), "art": 39}, {"cell": Vector2i(39, 38), "art": 38},
			{"cell": Vector2i(42, 38), "art": 45}, {"cell": Vector2i(35, 40), "art": 31},
			{"cell": Vector2i(43, 40), "art": 37},
			# South of it is the store room: chests, drawers and a screened corner.
			{"cell": Vector2i(36, 44), "art": 22}, {"cell": Vector2i(37, 44), "art": 30},
			{"cell": Vector2i(40, 46), "art": 45}, {"cell": Vector2i(45, 45), "art": 34},
		],
	},
	"qinghe.six_doors": {
		FLOOR_1: [
			{"cell": Vector2i(70, 37), "art": 1, "atlas": "yard"},
			{"cell": Vector2i(71, 37), "art": 1, "atlas": "yard"},
			{"cell": Vector2i(80, 39), "art": 34}, {"cell": Vector2i(82, 38), "art": 37},
			{"cell": Vector2i(72, 48), "art": 40}, {"cell": Vector2i(82, 48), "art": 5, "atlas": "yard"},
			# West of the partition is the drill side: racks, a dummy, a screened corner.
			{"cell": Vector2i(69, 40), "art": 1, "atlas": "yard"},
			{"cell": Vector2i(73, 41), "art": 0, "atlas": "yard"},
			{"cell": Vector2i(69, 46), "art": 40}, {"cell": Vector2i(73, 45), "art": 32},
			# East of it is the office where the constable works: desk, screen, shelves.
			{"cell": Vector2i(77, 38), "art": 39}, {"cell": Vector2i(79, 41), "art": 45},
			{"cell": Vector2i(81, 42), "art": 31}, {"cell": Vector2i(77, 47), "art": 12},
			{"cell": Vector2i(80, 46), "art": 29},
		],
	},
	SOUTH_RESIDENCE_ID: {
		FLOOR_1: [
			# Four assigned bed bays share a clear central aisle and entry hall.
			# The adjacent sleep approaches remain walkable, never inside a bed.
			{"cell": Vector2i(10, 96), "art": 20},
			{"cell": Vector2i(17, 96), "art": 20},
			{"cell": Vector2i(10, 101), "art": 19},
			{"cell": Vector2i(17, 101), "art": 19},
		],
	},
}


## Derived only from the immutable source below; callers receive isolated DTOs.
## The life kernel consumes this data explicitly and never imports this screen module.
static var _life_geometry_cache: Dictionary = {}


static func life_geometry() -> Dictionary:
	if not _life_geometry_cache.is_empty():
		return _life_geometry_cache.duplicate(true)
	var planes: Array = [_life_plane(SITE_STREET, FLOOR_EXTERIOR,
		Rect2i(Vector2i.ZERO, GRID_SIZE))]
	var links: Array = []
	for entry: Dictionary in BUILDINGS:
		var site_id: String = String(entry["id"])
		for floor_id: String in entry["floors"]:
			planes.append(_life_plane(site_id, floor_id, footprint(entry)))
		var inside: Dictionary = _life_address(site_id, FLOOR_1, entry["door_cell"])
		var outside: Dictionary = _life_address(SITE_STREET, FLOOR_EXTERIOR,
			pixel_cell(exterior_spawn(entry)))
		links.append({"id": site_id + ".door_in", "kind": "door", "from": outside, "to": inside})
		links.append({"id": site_id + ".door_out", "kind": "door", "from": inside, "to": outside})
		if entry.has("stair_cell") and FLOOR_2 in entry["floors"]:
			var lower: Dictionary = _life_address(site_id, FLOOR_1, entry["stair_cell"])
			var upper: Dictionary = _life_address(site_id, FLOOR_2, entry["stair_cell"])
			links.append({"id": site_id + ".stairs_up", "kind": "stairs", "from": lower, "to": upper})
			links.append({"id": site_id + ".stairs_down", "kind": "stairs", "from": upper, "to": lower})
	_life_geometry_cache = {"schema_version": 1, "source_id": "qinghe.town.life_geometry.v1",
		"planes": planes, "links": links}
	return _life_geometry_cache.duplicate(true)


static func _life_plane(site_id: String, floor_id: String, bounds: Rect2i) -> Dictionary:
	var solids: Array = []
	for y in range(bounds.position.y, bounds.end.y):
		for x in range(bounds.position.x, bounds.end.x):
			if is_solid(Vector2i(x, y), site_id, floor_id):
				solids.append([x, y])
	return {"site_id": site_id, "floor_id": floor_id,
		"bounds": [bounds.position.x, bounds.position.y, bounds.size.x, bounds.size.y],
		"solid_cells": solids}


static func _life_address(site_id: String, floor_id: String, cell: Vector2i) -> Dictionary:
	return {"site_id": site_id, "floor_id": floor_id, "cell": [cell.x, cell.y]}


static func furnishings(site_id: String, floor_id: String) -> Array:
	var by_floor: Dictionary = INTERIOR_FURNISHINGS.get(site_id, {})
	return by_floor.get(floor_id, [])


static func is_scenery_solid(cell: Vector2i) -> bool:
	if is_water_cell(cell):
		return true
	for area in PERIMETER_SOLIDS:
		if (area as Rect2i).has_point(cell):
			return true
	for item in EXTERIOR_SCENERY:
		if (item["solid"] as Rect2i).has_point(cell):
			return true
	return false


static func building(site_id: String) -> Dictionary:
	for entry in BUILDINGS:
		if String(entry["id"]) == site_id:
			return entry
	return {}


## Closed validation for the one handcrafted Town presentation. Invalid pairs
## collapse to the exterior street; callers must never infer a floor from art.
static func validated_site_floor(site_id: String, floor_id: String) -> Dictionary:
	if site_id == SITE_STREET and floor_id == FLOOR_EXTERIOR:
		return {"site_id": SITE_STREET, "floor_id": FLOOR_EXTERIOR, "valid": true}
	var entry := building(site_id)
	if not entry.is_empty() and floor_id in entry.get("floors", []):
		return {"site_id": site_id, "floor_id": floor_id, "valid": true}
	return {"site_id": SITE_STREET, "floor_id": FLOOR_EXTERIOR, "valid": false}


## Transition is a target-plane receipt, not a saved state or an exact landing
## proof. The closed set prevents forged UI metadata while allowing the player
## to move away from a legitimate door/stair landing without losing the receipt.
static func validated_transition(site_id: String, floor_id: String,
		transition: String) -> Dictionary:
	var fallback := {
		"site_id": SITE_STREET,
		"floor_id": FLOOR_EXTERIOR,
		"transition": "none",
		"valid": false,
	}
	var pair := validated_site_floor(site_id, floor_id)
	if not bool(pair["valid"]):
		return fallback
	var transition_valid := transition == "none"
	if site_id == SITE_STREET and floor_id == FLOOR_EXTERIOR:
		transition_valid = transition in ["none", "door_out"]
	else:
		var entry := building(site_id)
		if floor_id == FLOOR_1:
			transition_valid = transition in ["none", "door_in"] \
				or (transition == "stairs_down" and FLOOR_2 in entry.get("floors", []))
		elif floor_id == FLOOR_2:
			transition_valid = transition in ["none", "stairs_up"]
	if not transition_valid:
		return fallback
	return {
		"site_id": site_id,
		"floor_id": floor_id,
		"transition": transition,
		"valid": true,
	}


## The sole closed validity decision for transient Town locality. A declared
## site/floor/transition receipt is not enough: its coordinate must be finite
## and walkable on that exact collision plane. Invalid locality always
## normalizes to the one exterior spawn; callers must not recover locality from
## UI or sprite pixels.
static func validated_local_context(site_id: String, floor_id: String,
		player_position: Vector2, transition: String = "none") -> Dictionary:
	var fallback := {
		"site_id": SITE_STREET,
		"floor_id": FLOOR_EXTERIOR,
		"player_position": cell_center(EXTERIOR_SPAWN_CELL),
		"transition": "none",
		"valid": false,
	}
	var receipt := validated_transition(site_id, floor_id, transition)
	if not bool(receipt["valid"]) or not is_finite(player_position.x) \
			or not is_finite(player_position.y):
		return fallback
	if player_position.x < 0.0 or player_position.y < 0.0 \
			or player_position.x >= MAP_SIZE.x or player_position.y >= MAP_SIZE.y:
		return fallback
	if is_solid(pixel_cell(player_position), site_id, floor_id):
		return fallback
	return {
		"site_id": site_id,
		"floor_id": floor_id,
		"player_position": player_position,
		"transition": transition,
		"valid": true,
	}


static func declared_exit(exit_id: String) -> Dictionary:
	for entry in DECLARED_EXITS:
		if String(entry["id"]) == exit_id:
			return entry
	return {}


static func declared_exit_near(point: Vector2) -> Dictionary:
	for entry in DECLARED_EXITS:
		if exit_zone(entry).grow(12.0).has_point(point):
			return entry
	return {}


static func cell_rect(cell: Vector2i) -> Rect2:
	return Rect2(Vector2(cell * CELL_SIZE), Vector2.ONE * CELL_SIZE)


static func cell_center(cell: Vector2i) -> Vector2:
	return Vector2(cell * CELL_SIZE) + Vector2.ONE * (CELL_SIZE / 2.0)


static func exit_zone(entry: Dictionary) -> Rect2:
	return cell_rect(entry.get("cell", Vector2i(-1, -1)) as Vector2i)


static func pixel_cell(point: Vector2) -> Vector2i:
	return Vector2i(floori(point.x / CELL_SIZE), floori(point.y / CELL_SIZE))


static func footprint(entry: Dictionary) -> Rect2i:
	return entry.get("footprint", Rect2i()) as Rect2i


static func building_rect(entry: Dictionary) -> Rect2:
	var area := footprint(entry)
	return Rect2(Vector2(area.position * CELL_SIZE), Vector2(area.size * CELL_SIZE))


static func walk_rect(entry: Dictionary) -> Rect2:
	return building_rect(entry)


static func exterior_door_zone(entry: Dictionary) -> Rect2:
	return cell_rect(entry.get("door_cell", Vector2i(-1, -1)) as Vector2i)


static func interior_exit_zone(entry: Dictionary) -> Rect2:
	return exterior_door_zone(entry)


static func stair_zone(entry: Dictionary) -> Rect2:
	return cell_rect(entry.get("stair_cell", Vector2i(-1, -1)) as Vector2i)


## Exact interaction zone around the already-rendered second-floor bed furnishing.
## This is deliberately one authored seam, not a reusable housing/room framework.
static func sihai_inn_rest_zone() -> Rect2:
	var entry := building(SIHAI_INN_ID)
	if entry.is_empty():
		return Rect2()
	return Rect2(building_rect(entry).position + Vector2(20, 31), Vector2(32, 32)).grow(16.0)


static func interior_spawn(entry: Dictionary) -> Vector2:
	return cell_center(entry.get("door_cell", Vector2i(-1, -1)) as Vector2i)


static func exterior_spawn(entry: Dictionary) -> Vector2:
	var door := entry.get("door_cell", Vector2i(-1, -1)) as Vector2i
	var outward := Vector2i(0, 1) if door.y < 27 else Vector2i(0, -1)
	return cell_center(door + outward)


static func interior_walls(entry: Dictionary, floor_id: String = FLOOR_1) -> Array:
	var result := []
	var partitions_v: Variant = (entry.get("partitions", {}) as Dictionary).get(floor_id, [])
	if not partitions_v is Array:
		return result
	for area_v in partitions_v as Array:
		if area_v is Rect2i:
			var area := area_v as Rect2i
			result.append(Rect2(Vector2(area.position * CELL_SIZE), Vector2(area.size * CELL_SIZE)))
	return result


static func npc_position(npc: Dictionary) -> Vector2:
	return cell_center(npc.get("cell", Vector2i(-1, -1)) as Vector2i)


static func visible_npcs(site_id: String, floor_id: String) -> Array:
	var result := []
	for npc in NPCS:
		if String(npc["site_id"]) == site_id and String(npc["floor_id"]) == floor_id:
			result.append(npc)
	return result


static func npc(npc_id: String) -> Dictionary:
	for entry in NPCS:
		if String(entry["id"]) == npc_id:
			return entry
	return {}


## Skeleton-local environment token for the sole admitted resident-violence
## mapping.  It is derived from the already-authored site/floor pair and never
## promoted into world/save identity.
static func environment_key(site_id: String, floor_id: String) -> String:
	if site_id == EAST_TEAHOUSE_ID and floor_id == FLOOR_1:
		return EAST_TEAHOUSE_FLOOR_1_ENVIRONMENT
	return ""


## Exact binding vocabulary frozen by the resident-violence contract.  This is
## a stale guard, not a credential; Main still revalidates every live fact.
static func violent_target_binding(target_id: String, environment: String,
		encounter_id: String, player_tile: String, site_id: String, floor_id: String,
		day: int, allowed: bool, reason: String, pre_state_hash: String) -> String:
	return StateHash.of({
		"target_id": target_id,
		"environment_key": environment,
		"encounter_id": encounter_id,
		"player_tile": player_tile,
		"site": site_id,
		"floor": floor_id,
		"current_day": day,
		"allowed": allowed,
		"reason": reason,
		"pre_state_hash": pre_state_hash,
	})


## Builds the exact public DTO from a Main-authored mapping seed plus the live
## Town locality probe. Unknown/extra/mistyped fields fail closed to `{}`.
static func violent_target_projection(seed: Dictionary, state: Dictionary,
		locality: Dictionary) -> Dictionary:
	if seed.size() != VIOLENT_TARGET_SEED_KEYS.size() \
			or locality.size() != VIOLENT_LOCALITY_KEYS.size():
		return {}
	for key in VIOLENT_TARGET_SEED_KEYS:
		if not seed.has(key):
			return {}
	for key in VIOLENT_LOCALITY_KEYS:
		if not locality.has(key):
			return {}
	if typeof(seed["target_id"]) != TYPE_STRING or String(seed["target_id"]).is_empty() \
			or typeof(seed["display_name"]) != TYPE_STRING or String(seed["display_name"]).is_empty() \
			or typeof(seed["environment_key"]) != TYPE_STRING \
			or typeof(seed["encounter_id"]) != TYPE_STRING \
			or typeof(seed["protected"]) != TYPE_BOOL \
			or typeof(seed["state_allowed"]) != TYPE_BOOL \
			or typeof(seed["state_reason"]) != TYPE_STRING \
			or typeof(seed["pre_state_hash"]) != TYPE_STRING \
			or typeof(locality["target_id"]) != TYPE_STRING \
			or typeof(locality["site"]) != TYPE_STRING \
			or typeof(locality["floor"]) != TYPE_STRING \
			or typeof(locality["visible"]) != TYPE_BOOL \
			or typeof(locality["same_floor"]) != TYPE_BOOL \
			or typeof(locality["focused"]) != TYPE_BOOL \
			or typeof(locality["in_range"]) != TYPE_BOOL \
			or typeof(locality["reachable"]) != TYPE_BOOL \
			or not locality["player_position"] is Vector2 \
			or not locality["target_position"] is Vector2 \
			or not locality["player_cell"] is Vector2i \
			or not locality["target_cell"] is Vector2i:
		return {}
	var fingerprint: String = seed["pre_state_hash"]
	if fingerprint.length() != 64:
		return {}
	for character in fingerprint:
		if not "0123456789abcdef".contains(character):
			return {}
	if not SkeletonGameState.is_valid(state) or StateHash.of(state) != fingerprint:
		return {}
	var admitted := {
		"npc.qinghe.a_he": ["npc_a_he_name", "encounter.qinghe.a_he_teahouse_assault"],
		"npc.qinghe.shen_shuoshu": ["npc_shen_shuoshu_name", "encounter.qinghe.shen_shuoshu_teahouse_assault"],
	}
	if not admitted.has(seed["target_id"]):
		return {}
	var identity: Array = admitted[seed["target_id"]]
	if seed["display_name"] != SkeletonBattleLog.QINGHE_TOWN_TEXT[identity[0]] \
			or seed["encounter_id"] != identity[1] \
			or seed["environment_key"] != EAST_TEAHOUSE_FLOOR_1_ENVIRONMENT \
			or not ["available", "wrong_tile", "cannot_act", "absent", "defeated"].has(seed["state_reason"]) \
			or bool(seed["state_allowed"]) != (seed["state_reason"] == "available"):
		return {}
	if String(seed["target_id"]) != String(locality["target_id"]):
		return {}
	var environment := environment_key(String(locality["site"]), String(locality["floor"]))
	var reason := "available"
	if not bool(seed["state_allowed"]):
		reason = String(seed["state_reason"])
	elif bool(seed["protected"]):
		reason = "protected"
	elif environment.is_empty() or environment != String(seed["environment_key"]):
		reason = "wrong_environment"
	elif not bool(locality["same_floor"]):
		reason = "wrong_floor"
	elif not bool(locality["visible"]):
		reason = "absent"
	elif not bool(locality["focused"]):
		reason = "not_focused"
	elif not bool(locality["in_range"]):
		reason = "out_of_range"
	elif not bool(locality["reachable"]):
		reason = "unreachable"
	var allowed := reason == "available" and not String(seed["encounter_id"]).is_empty()
	var player_tile := String(state.get("player_tile", ""))
	var day_v: Variant = state.get("current_day", null)
	if typeof(day_v) != TYPE_INT:
		return {}
	return {
		"target_id": String(seed["target_id"]),
		"display_name": String(seed["display_name"]),
		"environment_key": String(seed["environment_key"]),
		"encounter_id": String(seed["encounter_id"]),
		"visible": bool(locality["visible"]),
		"same_floor": bool(locality["same_floor"]),
		"reachable": bool(locality["reachable"]),
		"protected": bool(seed["protected"]),
		"allowed": allowed,
		"reason": reason,
		"binding": violent_target_binding(String(seed["target_id"]),
			String(seed["environment_key"]), String(seed["encounter_id"]), player_tile,
			String(locality["site"]), String(locality["floor"]), int(day_v), allowed, reason, fingerprint),
	}


## Validate the complete production pair before any focused row is selected.
## The individual pure projector deliberately retains its protected-target oracle.
static func violent_target_seeds_valid(seeds: Variant, state: Dictionary) -> bool:
	if not seeds is Array or (seeds as Array).size() != 2:
		return false
	var targets := ["npc.qinghe.a_he", "npc.qinghe.shen_shuoshu"]
	for index in range(2):
		var seed_v: Variant = (seeds as Array)[index]
		if not seed_v is Dictionary:
			return false
		var seed: Dictionary = seed_v
		if typeof(seed.get("target_id")) != TYPE_STRING or seed["target_id"] != targets[index] \
				or typeof(seed.get("protected")) != TYPE_BOOL or seed["protected"] != false:
			return false
		var actor := npc(targets[index])
		var cell: Vector2i = actor["cell"]
		var position := npc_position(actor)
		var locality := {"target_id": targets[index], "site": EAST_TEAHOUSE_ID,
			"floor": FLOOR_1, "visible": true, "same_floor": true, "focused": true,
			"in_range": true, "reachable": true, "player_position": position,
			"target_position": position, "player_cell": cell, "target_cell": cell}
		if violent_target_projection(seed, state, locality).is_empty():
			return false
	return true


## Closed-grid reachability for Town locality validation.  It consumes the
## same authored solid-cell authority as movement and never scans sprites.
static func is_reachable(from_cell: Vector2i, to_cell: Vector2i,
		site_id: String, floor_id: String) -> bool:
	if is_solid(from_cell, site_id, floor_id) or is_solid(to_cell, site_id, floor_id):
		return false
	var frontier: Array[Vector2i] = [from_cell]
	var visited := {from_cell: true}
	var index := 0
	var steps: Array[Vector2i] = [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]
	while index < frontier.size():
		var cell := frontier[index]
		index += 1
		if cell == to_cell:
			return true
		for step in steps:
			var next := cell + step
			if visited.has(next) or is_solid(next, site_id, floor_id):
				continue
			visited[next] = true
			frontier.append(next)
	return false


## Layout-owned combat projection of the same tea-house partition: two rooms,
## one portal through the partition, a costly counter that pathing must route
## around, and the authored portal chokepoint/cover obstacles.
static func east_teahouse_floor_1_arena_projection() -> Dictionary:
	return {
		"schema_version": 2,
		"id": "topology.arena.qinghe_east_teahouse_floor_1",
		"display_name": String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"a_he_assault_arena_name"]),
		"zones": [
			{"id": "teahouse_west", "owner": "player", "width": 5, "height": 5,
				"tags": ["indoor", "teahouse"], "origin": [0, 0]},
			{"id": "teahouse_east", "owner": "enemy", "width": 5, "height": 5,
				"tags": ["indoor", "teahouse"], "origin": [5, 0]},
		],
		"contact_edges": [{"a": "teahouse_west", "b": "teahouse_east",
			"portals": [{"a_cell": [4, 2], "b_cell": [0, 2]}]}],
		"exit_zone": "teahouse_west",
		"enemy_max_onfield": 1,
		"reinforce_zones": ["teahouse_east"],
		"deployment_bands": [
			{"side": "player", "boundary": "west", "positions": [
				{"zone": "teahouse_west", "cell": [0, 0]},
				{"zone": "teahouse_west", "cell": [0, 2]},
				{"zone": "teahouse_west", "cell": [0, 4]}], "min_opponent_distance": 6},
			{"side": "enemy", "boundary": "east", "positions": [
				{"zone": "teahouse_east", "cell": [4, 0]},
				{"zone": "teahouse_east", "cell": [4, 2]},
				{"zone": "teahouse_east", "cell": [4, 4]}], "min_opponent_distance": 6},
		],
		"obstacles": [
			{"key": "tea_counter", "zone": "teahouse_west", "cell": [2, 2],
				"traversal": "costly", "move_cost": 5, "use_kind": "none", "use_cells": [],
				"modifiers": {}},
			{"key": "teahouse_partition_upper", "zone": "teahouse_west", "cell": [4, 1],
				"traversal": "blocked", "move_cost": 0, "use_kind": "chokepoint",
				"use_cells": [[4, 2]], "modifiers": {"attack_flat": 1}},
			{"key": "teahouse_partition_lower", "zone": "teahouse_west", "cell": [4, 3],
				"traversal": "blocked", "move_cost": 0, "use_kind": "none", "use_cells": [],
				"modifiers": {}},
			{"key": "east_tea_table", "zone": "teahouse_east", "cell": [2, 1],
				"traversal": "blocked", "move_cost": 0, "use_kind": "cover",
				"use_cells": [[2, 2]], "modifiers": {"defense_flat": 1, "evasion_bp": 200}},
		],
	}


static func is_exterior_solid(cell: Vector2i) -> bool:
	if cell.x < 0 or cell.y < 0 or cell.x >= GRID_SIZE.x or cell.y >= GRID_SIZE.y:
		return true
	if cell.y == 0 or cell.y == GRID_SIZE.y - 1 or cell.x == GRID_SIZE.x - 1:
		return true
	if cell.x == 0 and not cell.y in [27, 28, 29, 30]:
		return true
	for entry in BUILDINGS:
		if footprint(entry).has_point(cell) and cell != entry.get("door_cell", Vector2i(-1, -1)):
			return true
	return is_scenery_solid(cell)


## A column's contiguous river interval in cells, or (-1, -1) off the river.
static func river_span(column: int) -> Vector2i:
	var top := GRID_SIZE.y
	var bottom := -1
	for area in RIVER_RECTS:
		if column >= area.position.x and column < area.end.x:
			top = mini(top, area.position.y)
			bottom = maxi(bottom, area.end.y)
	return Vector2i(top, bottom) if bottom >= 0 else Vector2i(-1, -1)


static func is_bridge(cell: Vector2i) -> bool:
	for area in BRIDGES:
		if area.has_point(cell):
			return true
	return false


static func is_water_cell(cell: Vector2i) -> bool:
	if is_bridge(cell):
		return false
	for area in RIVER_RECTS:
		if area.has_point(cell):
			return true
	return false


static func exterior_surface(cell: Vector2i) -> String:
	for surface in EXTERIOR_SURFACES:
		if (surface["rect"] as Rect2i).has_point(cell):
			return String(surface["kind"])
	return ""


static func is_road(cell: Vector2i) -> bool:
	if is_bridge(cell):
		return true
	for area in ROAD_RECTS:
		if area.has_point(cell):
			return true
	for entry in BUILDINGS:
		if cell == entry.get("door_cell", Vector2i(-1, -1)):
			return true
	return false


static func is_interior_solid(entry: Dictionary, floor_id: String, cell: Vector2i) -> bool:
	if entry.is_empty() or not floor_id in entry.get("floors", []):
		return true
	var area := footprint(entry)
	if not area.has_point(cell):
		return true
	var on_ring := cell.x == area.position.x or cell.x == area.end.x - 1 \
		or cell.y == area.position.y or cell.y == area.end.y - 1
	if on_ring:
		if floor_id == FLOOR_1 and cell == entry.get("door_cell", Vector2i(-1, -1)):
			return false
		return true
	var partitions_v: Variant = (entry.get("partitions", {}) as Dictionary).get(floor_id, [])
	if partitions_v is Array:
		for partition_v in partitions_v as Array:
			if partition_v is Rect2i and (partition_v as Rect2i).has_point(cell):
				return true
	for furnishing in furnishings(String(entry.get("id", "")), floor_id):
		if furnishing["cell"] == cell:
			return true
	return false


static func is_solid(cell: Vector2i, site_id: String, floor_id: String) -> bool:
	if floor_id == FLOOR_EXTERIOR:
		return is_exterior_solid(cell)
	return is_interior_solid(building(site_id), floor_id, cell)


static func location_projection(tile_name: String = "") -> Dictionary:
	return {
		"tile_id": TILE_ID,
		"tile_name": tile_name,
		"site_id": SITE_STREET,
		"site_name": "",
		"floor_id": FLOOR_EXTERIOR,
		"floor_name": "",
		"transition": "none",
	}
