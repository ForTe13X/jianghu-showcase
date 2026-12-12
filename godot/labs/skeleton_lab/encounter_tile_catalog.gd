class_name SkeletonEncounterTileCatalog
extends RefCounted
## Read-only encounter-site templates for atomic world cells.
##
## These dictionaries are presentation and routing metadata. Persistent terrain,
## resources, encounters, loot tables, and player state remain in world_tile_lab
## and SkeletonGameState. Reusing those authorities keeps a site template cheap to
## author without creating a second copy of gameplay data.

const ACTION_KINDS: PackedStringArray = ["narrative", "scavenge", "battle", "boss"]
const BIOME_PROFILES: PackedStringArray = [
	"bamboo_pass", "temple_wood", "bandit_foothill",
	"escort_farmland", "burial_wetland", "cliff_approach",
]
const REGION_SIZE := [2048, 1152]
const DISTRICT_ORIGIN := [680, 384]
const QINGHE_TERRAIN := "res://labs/skeleton_lab/assets/encounter_tiles/qinghe_forest_road_64.png"
const LOCAL_PLAYER_SIZE := Vector2(24.0, 36.0)
const LOCAL_PLAYER_FOOT_OFFSET := Vector2(LOCAL_PLAYER_SIZE.x * 0.5, LOCAL_PLAYER_SIZE.y - 3.0)
const LOCAL_ACTOR_FOOT_OFFSET := Vector2(16.0, 41.0)
const LOCAL_EDGE_MARGIN := Vector2(8.0, 8.0)
const EDGE_PORT_LANE_HALF_WIDTH := 32.0
const EDGE_PORT_POSITION_EPSILON := 0.01

const TEMPLATES: Dictionary = {
	"tile.qinghe.bamboo_road": {
		"id": "encounter_tile.qinghe.bamboo_pass",
		"display_name": "竹林古道",
		"subtitle": "石亭、药坡与伏击道口",
		"backdrop": "res://labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png",
		"terrain_tileset": QINGHE_TERRAIN,
		"terrain_tile_size": 64,
		"district_origin": DISTRICT_ORIGIN,
		"biome_seed": 1707,
		"biome_profile": "bamboo_pass",
		"accent": "#8fa66a",
		"world_size": REGION_SIZE,
		"player_spawn": [286, 274],
		"blockers": [[0, 0, 174, 196], [0, 252, 184, 132], [432, 12, 218, 132], [500, 238, 188, 146], [326, 224, 104, 108]],
		"actors": [
			{"name": "采药人", "role": "neutral", "texture": "res://labs/skeleton_lab/assets/sprites/a_he.png", "position": [234, 196], "patrol": [[234, 196], [268, 210]], "speed": 10, "awareness": 0},
			{"name": "林间哨探", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/bailian_netter.png", "position": [430, 176], "patrol": [[430, 176], [470, 204], [414, 224]], "speed": 22, "awareness": 92},
		],
		"wilderness_actors": [
			{"name": "巡林劫匪", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/bailian_thug.png", "space": "region", "position": [1754, 815], "patrol": [[1754, 815], [1720, 880], [1660, 920], [1590, 915], [1620, 860], [1700, 810]], "speed": 24, "awareness": 104},
		],
		"actions": [
			{"id": "talk", "kind": "narrative", "label": "问路", "detail": "采药人压低声音：前方竹影不随风动，多半有人伏在石栏后。", "position": [242, 206]},
			{"id": "explore", "kind": "narrative", "label": "察看石亭", "detail": "亭柱留有新磨出的绳痕，石阶旁还有被靴底压断的嫩竹。", "position": [454, 150]},
			{"id": "forage", "kind": "scavenge", "label": "采集", "detail": "沿湿润背坡采竹笋、寻蛇胆。", "position": [194, 248]},
			{"id": "engage", "kind": "battle", "label": "逼出伏兵", "detail": "主动踏入道口，逼暗处哨探现身。", "encounter_id": "enc.qinghe.bamboo_ambush", "actor_name": "林间哨探", "position": [446, 190]},
		],
		"wilderness_actions": [
			{"id": "trail_clue", "kind": "narrative", "label": "辨认车辙", "detail": "泥路上的独轮车印在竹坡前折向林外，车辙里混着新鲜米糠。", "space": "region", "position": [970, 320]},
			{"id": "wild_forage", "kind": "scavenge", "label": "采野笋", "detail": "在南坡湿土间寻找野笋、菌子与止血草。", "space": "region", "position": [430, 912]},
			{"id": "wild_engage", "kind": "battle", "label": "截住巡林劫匪", "detail": "巡林劫匪沿南坡搜寻落单旅人。", "encounter_id": "enc.qinghe.bamboo_ambush", "actor_name": "巡林劫匪", "space": "region", "position": [1770, 850]},
		],
	},
	"tile.qinghe.ruined_temple": {
		"id": "encounter_tile.qinghe.ruined_temple",
		"display_name": "破庙残殿",
		"subtitle": "坍顶佛殿、旧供台与井道",
		"backdrop": "res://labs/skeleton_lab/assets/encounter_tiles/ruined_temple_wilderness_688x384.png",
		"terrain_tileset": QINGHE_TERRAIN,
		"terrain_tile_size": 64,
		"district_origin": DISTRICT_ORIGIN,
		"biome_seed": 2718,
		"biome_profile": "temple_wood",
		"accent": "#a98562",
		"world_size": REGION_SIZE,
		"player_spawn": [322, 278],
		"blockers": [[156, 0, 398, 148], [0, 24, 142, 272], [560, 24, 128, 274], [54, 266, 148, 118], [490, 270, 148, 114]],
		"actors": [
			{"name": "拾荒客", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/grave_robber.png", "position": [470, 196], "patrol": [[470, 196], [512, 224], [448, 244]], "speed": 20, "awareness": 90},
			{"name": "游方说书人", "role": "neutral", "texture": "res://labs/skeleton_lab/assets/sprites/shen_shuoshu.png", "position": [190, 216], "patrol": [[190, 216], [222, 230]], "speed": 9, "awareness": 0},
		],
		"wilderness_actors": [
			{"name": "荒坡盗徒", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/grave_robber.png", "space": "region", "position": [770, 910], "patrol": [[770, 910], [690, 954], [820, 994]], "speed": 20, "awareness": 96},
		],
		"actions": [
			{"id": "talk", "kind": "narrative", "label": "询问", "detail": "说书人指向残像：雷纹并非彩绘，石座下曾藏过一册拳谱。", "position": [198, 226]},
			{"id": "explore", "kind": "narrative", "label": "勘察佛座", "detail": "佛座后的砖缝有反复撬动的痕迹，碎瓦下透出一股潮湿井风。", "position": [336, 168]},
			{"id": "forage", "kind": "scavenge", "label": "搜供台", "detail": "翻检香炉、旧钱与未朽的供物。", "position": [372, 220]},
			{"id": "engage", "kind": "battle", "label": "驱离拾荒客", "detail": "拾荒客扣住供台，不肯让出通往佛座的路。", "encounter_id": "enc.qinghe.temple_scavenger", "actor_name": "拾荒客", "position": [486, 210]},
		],
		"wilderness_actions": [
			{"id": "trail_clue", "kind": "narrative", "label": "看石灯残座", "detail": "断裂石灯仍沿旧香道排开，最外一座刻着被刮去的寺田界记。", "space": "region", "position": [370, 250]},
			{"id": "wild_forage", "kind": "scavenge", "label": "翻找弃棚", "detail": "荒棚里压着香客遗下的铜钱、麻绳与干燥火绒。", "space": "region", "position": [1540, 902]},
			{"id": "wild_engage", "kind": "battle", "label": "驱离荒坡盗徒", "detail": "盗徒绕着寺田荒坡巡查藏物。", "encounter_id": "enc.qinghe.temple_scavenger", "actor_name": "荒坡盗徒", "space": "region", "position": [770, 910]},
		],
	},
	"tile.qinghe.blackwind_foothill": {
		"id": "encounter_tile.qinghe.bandit_gate",
		"display_name": "黑风寨外营",
		"subtitle": "木栅、瞭望台与赃物堆",
		"backdrop": "res://labs/skeleton_lab/assets/encounter_tiles/bandit_camp_wilderness_688x384.png",
		"terrain_tileset": QINGHE_TERRAIN,
		"terrain_tile_size": 64,
		"district_origin": DISTRICT_ORIGIN,
		"biome_seed": 3141,
		"biome_profile": "bandit_foothill",
		"accent": "#b16d4f",
		"world_size": REGION_SIZE,
		"player_spawn": [326, 270],
		"blockers": [[86, 66, 240, 162], [418, 70, 202, 170], [0, 0, 88, 384], [620, 0, 68, 384], [0, 300, 250, 84], [448, 292, 240, 92]],
		"actors": [
			{"name": "寨门哨探", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/bailian_crossbow.png", "position": [266, 222], "patrol": [[266, 222], [304, 238], [254, 250]], "speed": 18, "awareness": 88},
			{"name": "巡寨教众", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/bailian_thug.png", "position": [430, 212], "patrol": [[430, 212], [476, 242], [398, 252]], "speed": 24, "awareness": 96},
		],
		"wilderness_actors": [
			{"name": "外围游哨", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/bailian_crossbow.png", "space": "region", "position": [1290, 874], "patrol": [[1290, 874], [1390, 912], [1320, 994]], "speed": 26, "awareness": 112},
		],
		"actions": [
			{"id": "explore", "kind": "narrative", "label": "观察寨门", "detail": "木栅西侧有运粮车压出的浅沟，绕过火堆便能贴近外墙。", "position": [296, 276]},
			{"id": "loot", "kind": "scavenge", "label": "翻检赃堆", "detail": "从外营货堆里挑出铁料与尚可辨认的失物。", "position": [358, 214]},
			{"id": "engage", "kind": "battle", "label": "闯寨", "detail": "惊动巡逻队，夺取外营控制权。", "encounter_id": "enc.qinghe.blackwind_patrol", "actor_name": "巡寨教众", "position": [446, 226]},
		],
		"wilderness_actions": [
			{"id": "trail_clue", "kind": "narrative", "label": "查运粮道", "detail": "两道车辙绕过寨门通向东南农舍，沿途散着染黑的谷壳。", "space": "region", "position": [1540, 258]},
			{"id": "wild_forage", "kind": "scavenge", "label": "搜废哨棚", "detail": "哨棚夹层藏着箭杆、粗盐与被截商队的零碎货物。", "space": "region", "position": [370, 874]},
			{"id": "wild_engage", "kind": "battle", "label": "伏击外围游哨", "detail": "游哨正沿营地外缘搜索可疑足迹。", "encounter_id": "enc.qinghe.blackwind_patrol", "actor_name": "外围游哨", "space": "region", "position": [1290, 874]},
		],
	},
	"tile.qinghe.abandoned_escort": {
		"id": "encounter_tile.qinghe.escort_yard",
		"display_name": "废镖局前院",
		"subtitle": "翻车、账房与封死的地下库",
		"backdrop": "res://labs/skeleton_lab/assets/encounter_tiles/escort_yard_wilderness_688x384.png",
		"terrain_tileset": QINGHE_TERRAIN,
		"terrain_tile_size": 64,
		"district_origin": DISTRICT_ORIGIN,
		"biome_seed": 4096,
		"biome_profile": "escort_farmland",
		"accent": "#a87a55",
		"world_size": REGION_SIZE,
		"player_spawn": [326, 270],
		"blockers": [[154, 0, 382, 148], [0, 18, 146, 272], [544, 18, 144, 272], [0, 304, 250, 80], [450, 304, 238, 80]],
		"actors": [
			{"name": "盗宝贼", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/escort_looter.png", "position": [458, 200], "patrol": [[458, 200], [504, 226], [426, 242]], "speed": 21, "awareness": 92},
			{"name": "负伤镖师", "role": "neutral", "texture": "res://labs/skeleton_lab/assets/sprites/a_he.png", "position": [178, 224], "patrol": [[178, 224]], "speed": 0, "awareness": 0},
		],
		"wilderness_actors": [
			{"name": "截道探子", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/escort_looter.png", "space": "region", "position": [580, 850], "patrol": [[580, 850], [490, 906], [620, 982]], "speed": 22, "awareness": 102},
		],
		"actions": [
			{"id": "talk", "kind": "narrative", "label": "问镖师", "detail": "镖师说最后一车账册没有出城，乱军来时被人拖进了后院。", "position": [186, 234]},
			{"id": "explore", "kind": "narrative", "label": "查看翻车", "detail": "车轴是从内侧砍断的；散落的封签来自镖局地下库。", "position": [286, 214]},
			{"id": "loot", "kind": "scavenge", "label": "清点残货", "detail": "整理废铁、旧账与车底遗漏的货物。", "position": [352, 238]},
			{"id": "engage", "kind": "battle", "label": "夺回前院", "detail": "盗宝贼守着后院门，击退他才能继续搜索。", "encounter_id": "enc.qinghe.escort_looter", "actor_name": "盗宝贼", "position": [470, 212]},
		],
		"wilderness_actions": [
			{"id": "trail_clue", "kind": "narrative", "label": "核对里程碑", "detail": "褪色里程刻痕证明这里曾是镖路驿口，东侧田埂仍留着换马桩。", "space": "region", "position": [1530, 258]},
			{"id": "wild_forage", "kind": "scavenge", "label": "搜翻覆货车", "detail": "车板下还卡着铜扣、药布与一只未开封的小货匣。", "space": "region", "position": [480, 850]},
			{"id": "wild_engage", "kind": "battle", "label": "截住探子", "detail": "探子沿旧镖路查看是否还有幸存者。", "encounter_id": "enc.qinghe.escort_looter", "actor_name": "截道探子", "space": "region", "position": [580, 850]},
		],
	},
	"tile.qinghe.mass_grave": {
		"id": "encounter_tile.qinghe.mass_grave",
		"display_name": "乱葬岗",
		"subtitle": "荒冢、残门与盗掘土坑",
		"backdrop": "res://labs/skeleton_lab/assets/encounter_tiles/mass_grave_wilderness_688x384.png",
		"terrain_tileset": QINGHE_TERRAIN,
		"terrain_tile_size": 64,
		"district_origin": DISTRICT_ORIGIN,
		"biome_seed": 5099,
		"biome_profile": "burial_wetland",
		"accent": "#8d765e",
		"world_size": REGION_SIZE,
		"player_spawn": [324, 270],
		"blockers": [[72, 42, 150, 112], [252, 76, 186, 142], [20, 194, 174, 170], [482, 18, 174, 112], [456, 242, 202, 134]],
		"actors": [
			{"name": "守坟人", "role": "neutral", "texture": "res://labs/skeleton_lab/assets/sprites/a_he.png", "position": [450, 138], "patrol": [[450, 138], [486, 154]], "speed": 8, "awareness": 0},
			{"name": "盗尸贼", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/grave_robber.png", "position": [224, 168], "patrol": [[224, 168], [190, 184], [248, 214]], "speed": 20, "awareness": 94},
		],
		"wilderness_actors": [
			{"name": "望风盗墓贼", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/grave_robber.png", "space": "region", "position": [1510, 870], "patrol": [[1510, 870], [1600, 916], [1480, 984]], "speed": 21, "awareness": 100},
		],
		"actions": [
			{"id": "talk", "kind": "narrative", "label": "问守坟人", "detail": "守坟人认出新翻的湿土：那伙人不取陪葬，只割走死者衣甲上的旧镖记。", "position": [458, 152]},
			{"id": "explore", "kind": "narrative", "label": "查残门", "detail": "残门木榫上缠着废镖局的断绳，泥脚印一路绕向西坡土坑。", "position": [344, 232]},
			{"id": "forage", "kind": "scavenge", "label": "拣旧钱", "detail": "从雨水冲开的土层里收取旧钱与可辨认的坟土。", "position": [238, 286]},
			{"id": "engage", "kind": "battle", "label": "截住盗尸贼", "detail": "盗尸贼拖着一包旧甲沿西坡撤退，逼近即可截住。", "encounter_id": "enc.qinghe.grave_robbers", "actor_name": "盗尸贼", "position": [236, 186]},
		],
		"wilderness_actions": [
			{"id": "trail_clue", "kind": "narrative", "label": "查看引水沟", "detail": "积水沟被人刻意改道，雨后会冲开西坡最浅的一排旧坟。", "space": "region", "position": [280, 220]},
			{"id": "wild_forage", "kind": "scavenge", "label": "探淤泥坑", "detail": "淤泥里露出旧钱、锈扣与半截刻有镖号的铜牌。", "space": "region", "position": [420, 900]},
			{"id": "wild_engage", "kind": "battle", "label": "拿下望风者", "detail": "望风盗墓贼守着通往湿地土坑的小径。", "encounter_id": "enc.qinghe.grave_robbers", "actor_name": "望风盗墓贼", "space": "region", "position": [1510, 870]},
		],
	},
	"tile.qinghe.stone_buddha_cliff": {
		"id": "encounter_tile.qinghe.stone_buddha_cliff",
		"display_name": "石佛崖",
		"subtitle": "悬阶、香亭与断崖佛龛",
		"backdrop": "res://labs/skeleton_lab/assets/encounter_tiles/stone_cliff_wilderness_688x384.png",
		"terrain_tileset": QINGHE_TERRAIN,
		"terrain_tile_size": 64,
		"district_origin": DISTRICT_ORIGIN,
		"biome_seed": 6257,
		"biome_profile": "cliff_approach",
		"accent": "#78909a",
		"world_size": REGION_SIZE,
		"player_spawn": [410, 270],
		"blockers": [[0, 0, 270, 384], [270, 0, 106, 138], [278, 146, 42, 84], [490, 196, 198, 64], [548, 260, 140, 124]],
		"actors": [
			{"name": "行脚僧", "role": "neutral", "texture": "res://labs/skeleton_lab/assets/sprites/guardian_jinzhong.png", "position": [440, 250], "patrol": [[440, 250], [472, 268]], "speed": 8, "awareness": 0},
			{"name": "断臂罗汉", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/stone_arhat.png", "position": [526, 124], "patrol": [[526, 124], [582, 142], [532, 174]], "speed": 18, "awareness": 98},
		],
		"wilderness_actors": [
			{"name": "守阶信徒", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/guardian_jinzhong.png", "space": "region", "position": [470, 870], "patrol": [[470, 870], [390, 920], [520, 996]], "speed": 18, "awareness": 106},
		],
		"actions": [
			{"id": "talk", "kind": "narrative", "label": "问行脚僧", "detail": "行脚僧说佛龛后的石屑每天少一层，像有人在夜里拓印残存的掌谱。", "position": [448, 260]},
			{"id": "explore", "kind": "narrative", "label": "察佛龛", "detail": "断裂掌印与破庙雷纹同出一脉，香灰里还压着新换的麻布绑带。", "position": [462, 190]},
			{"id": "forage", "kind": "scavenge", "label": "收残香", "detail": "在避风石隙间收起未燃尽的香与剥落石片。", "position": [596, 90]},
			{"id": "engage", "kind": "battle", "label": "叩问罗汉", "detail": "断臂罗汉守住上层悬阶，只有正面逼近才能继续登崖。", "encounter_id": "enc.qinghe.stone_arhat", "actor_name": "断臂罗汉", "position": [542, 144]},
		],
		"wilderness_actions": [
			{"id": "trail_clue", "kind": "narrative", "label": "读摩崖残字", "detail": "外崖旧题记提到三段失修石阶，其中一段正通往佛龛背后的避风洞。", "space": "region", "position": [1510, 250]},
			{"id": "wild_forage", "kind": "scavenge", "label": "搜避风石隙", "detail": "岩隙中留有残香、麻布与攀崖人藏下的干粮。", "space": "region", "position": [1280, 920]},
			{"id": "wild_engage", "kind": "battle", "label": "突破外阶", "detail": "守阶信徒在碎石坡间来回巡看。", "encounter_id": "enc.qinghe.stone_arhat", "actor_name": "守阶信徒", "space": "region", "position": [470, 870]},
		],
	},
}


static func template_for(tile_id: String, source_tile: Dictionary = {}) -> Dictionary:
	if WorldQingheHexRegion.supports_tile(tile_id):
		var source := source_tile if not source_tile.is_empty() else WorldQingheHexRegion.tile_definition(tile_id)
		if String(source.get("id", "")) != tile_id:
			return {}
		return SkeletonQingheCompoundLocalMaps.compose(tile_id,
			WorldQingheHexRegion.local_map_definition(tile_id), source, TEMPLATES)
	var raw: Variant = TEMPLATES.get(tile_id, null)
	return (raw as Dictionary).duplicate(true) if raw is Dictionary else {}


static func supports_tile(tile_id: String) -> bool:
	return WorldQingheHexRegion.supports_tile(tile_id) or TEMPLATES.has(tile_id)


static func action_for(tile_id: String, action_id: String, source_tile: Dictionary = {}) -> Dictionary:
	var template := template_for(tile_id, source_tile)
	var all_actions: Array = (template.get("actions", []) as Array).duplicate(true)
	all_actions.append_array(template.get("wilderness_actions", []) as Array)
	for action_v in all_actions:
		if action_v is Dictionary and String((action_v as Dictionary).get("id", "")) == action_id:
			return (action_v as Dictionary).duplicate(true)
	return {}


## Edge APIs accept only fully validated, source-pinned continuous exteriors.
## Ordinary legacy collision includes screen-generated props, so these helpers
## deliberately do not replace the legacy screen's walking predicate.
static func edge_ports(template: Dictionary) -> Array[Dictionary]:
	if not _source_ports_match(template) or not is_valid_template(template):
		return []
	var result: Array[Dictionary] = []
	for port_v: Variant in template["edge_ports"] as Array:
		result.append((port_v as Dictionary).duplicate(true))
	return result


static func edge_port_for(template: Dictionary, port_id: String) -> Dictionary:
	if port_id.is_empty() or not _source_ports_match(template) or not is_valid_template(template):
		return {}
	for port_v: Variant in template.get("edge_ports", []) as Array:
		if String(port_v["id"]) == port_id:
			return (port_v as Dictionary).duplicate(true)
	return {}


static func edge_port_at_position(template: Dictionary, position: Vector2,
		outward_axis: Vector2) -> Dictionary:
	if not position.is_finite() or not outward_axis.is_finite() \
			or not _source_ports_match(template):
		return {}
	# Reject the ordinary interior fast, before validating the larger landscape.
	for port_v: Variant in template["edge_ports"] as Array:
		var port := port_v as Dictionary
		var normal := Vector2.RIGHT if port["edge"] == "east" else Vector2.LEFT
		var edge := _vector(port["edge_position"] as Array)
		if outward_axis.dot(normal) <= 0.0 \
				or absf(position.x - edge.x) > EDGE_PORT_POSITION_EPSILON \
				or absf(position.y - edge.y) > EDGE_PORT_LANE_HALF_WIDTH:
			continue
		if is_valid_template(template) and _edge_position_clear(template, position):
			return port.duplicate(true)
	return {}


static func edge_position_is_walkable(template: Dictionary, position: Vector2) -> bool:
	return position.is_finite() and _source_ports_match(template) \
		and is_valid_template(template) and _edge_position_clear(template, position)


static func reciprocal_edge_port(template: Dictionary, port_id: String) -> Dictionary:
	var port := edge_port_for(template, port_id)
	if port.is_empty():
		return {}
	var destination := template_for(String(port["destination_tile_id"]))
	return edge_port_for(destination, String(port["destination_port_id"]))


static func is_valid_template(template: Dictionary) -> bool:
	for key in ["id", "display_name", "subtitle", "backdrop", "terrain_tileset",
			"terrain_tile_size", "district_origin", "biome_seed", "biome_profile", "accent",
			"world_size", "player_spawn", "blockers", "actors", "wilderness_actors",
			"actions", "wilderness_actions"]:
		if not template.has(key):
			return false
	if not template["id"] is String or String(template["id"]).is_empty() \
			or not template["display_name"] is String or String(template["display_name"]).is_empty() \
			or not template["subtitle"] is String or not template["backdrop"] is String \
			or not template["terrain_tileset"] is String \
			or not template["terrain_tile_size"] is int or template["terrain_tile_size"] != 64 \
			or not _valid_point(template["district_origin"]) \
			or not template["biome_seed"] is int \
			or not BIOME_PROFILES.has(String(template["biome_profile"])) \
			or not _valid_point(template["world_size"]) \
			or not _valid_point(template["player_spawn"]) \
			or not template["blockers"] is Array \
			or not template["actors"] is Array or not template["wilderness_actors"] is Array \
			or not template["actions"] is Array or not template["wilderness_actions"] is Array:
		return false
	var world_size := _vector(template["world_size"] as Array)
	var district_origin := _vector(template["district_origin"] as Array)
	var player_spawn := district_origin + _vector(template["player_spawn"] as Array)
	if world_size.x < 640.0 or world_size.y < 360.0 \
			or not Rect2(Vector2.ZERO, world_size).has_point(player_spawn) \
			or not Rect2(Vector2.ZERO, world_size).encloses(Rect2(district_origin, Vector2(688, 384))):
		return false
	for blocker_v in template["blockers"] as Array:
		if not _valid_rect(blocker_v):
			return false
		var blocker := blocker_v as Array
		var rect := Rect2(district_origin + Vector2(float(blocker[0]), float(blocker[1])),
			Vector2(float(blocker[2]), float(blocker[3])))
		if rect.size.x <= 0.0 or rect.size.y <= 0.0 \
				or not Rect2(Vector2.ZERO, world_size).encloses(rect):
			return false
	# Derived continuous geometry reads these source rectangles. Refuse malformed
	# primary blockers before rebuilding any dependent landscape data.
	if not _valid_compound_geometry(template, world_size):
		return false
	var seen: Dictionary = {}
	var actors_by_name: Dictionary = {}
	var all_actors: Array = (template["actors"] as Array).duplicate(true)
	all_actors.append_array(template["wilderness_actors"] as Array)
	for actor_v in all_actors:
		if not actor_v is Dictionary:
			return false
		var actor := actor_v as Dictionary
		if not actor.has_all(
				["name", "role", "texture", "position", "patrol", "speed", "awareness"]) \
				or (actor.keys().size() != 7 and actor.keys().size() != 8) \
				or not ["district", "region"].has(String(actor.get("space", "district"))) \
				or not ["neutral", "hostile"].has(String(actor["role"])) \
				or String(actor["name"]).is_empty() or actors_by_name.has(String(actor["name"])) \
				or not _valid_point(actor["position"]) \
				or not actor["patrol"] is Array or (actor["patrol"] as Array).is_empty():
			return false
		var position := _space_position(actor, district_origin, _vector(actor["position"] as Array))
		var patrol := actor["patrol"] as Array
		var patrol_points: Dictionary = {}
		if not Rect2(Vector2.ZERO, world_size).has_point(position) \
				or not _valid_point(patrol[0]) \
				or _space_position(actor, district_origin, _vector(patrol[0] as Array)) != position:
			return false
		for point_v in patrol:
			if not _valid_point(point_v) \
					or not Rect2(Vector2.ZERO, world_size).has_point(
						_space_position(actor, district_origin, _vector(point_v as Array))):
				return false
			var point_key := String.num(_vector(point_v as Array).x) + "," + String.num(_vector(point_v as Array).y)
			if patrol_points.has(point_key):
				return false
			patrol_points[point_key] = true
		if not _valid_number(actor["speed"]) or not _valid_number(actor["awareness"]):
			return false
		var speed := float(actor["speed"])
		var awareness := float(actor["awareness"])
		if not is_finite(speed) or speed < 0.0 or (speed > 0.0 and patrol.size() < 2) \
				or not is_finite(awareness) or awareness < 0.0 \
				or (String(actor["role"]) == "hostile" and awareness <= 0.0) \
				or (String(actor["role"]) == "neutral" and awareness != 0.0):
			return false
		actors_by_name[String(actor["name"])] = actor
	# Continuous scenery now reserves actual patrols. Rebuild only after their
	# input shape and finite points have been checked above.
	if template.has("continuous_landscape") \
			and not SkeletonContinuousFieldLayout.is_valid(template["continuous_landscape"], template):
		return false
	if template.has("continuous_landscape") \
			and not SkeletonContinuousFieldLayout.patrols_clear(template, LOCAL_ACTOR_FOOT_OFFSET):
		return false
	var all_actions: Array = (template["actions"] as Array).duplicate(true)
	all_actions.append_array(template["wilderness_actions"] as Array)
	for action_v in all_actions:
		if not action_v is Dictionary:
			return false
		var action := action_v as Dictionary
		var area_id := String(action.get("area_id", "exterior"))
		var interiors := template.get("interiors", {}) as Dictionary
		if area_id != "exterior" and not interiors.has(area_id):
			return false
		var action_bounds := Rect2(Vector2.ZERO, world_size) if area_id == "exterior" else \
			Rect2(Vector2.ZERO, _vector((interiors[area_id] as Dictionary)["world_size"] as Array))
		var action_origin := district_origin if area_id == "exterior" else Vector2.ZERO
		if not action.has_all(["id", "kind", "label", "detail", "position"]) \
				or not action["id"] is String or String(action["id"]).is_empty() \
				or not action["label"] is String or String(action["label"]).is_empty() \
				or not action["detail"] is String \
				or (action.has("area_id") and not action["area_id"] is String) \
				or not ACTION_KINDS.has(String(action["kind"])) \
				or not ["district", "region"].has(String(action.get("space", "district"))) \
				or seen.has(String(action["id"])) \
				or not _valid_point(action["position"]) \
				or not action_bounds.has_point(
					_space_position(action, action_origin, _vector(action["position"] as Array))):
			return false
		if String(action["kind"]) in ["battle", "boss"]:
			var actor_name := String(action.get("actor_name", ""))
			if area_id != "exterior" or String(action.get("encounter_id", "")).is_empty() or not actors_by_name.has(actor_name) \
					or String((actors_by_name[actor_name] as Dictionary)["role"]) != "hostile":
				return false
			if String(action["kind"]) == "boss" and (String(action["id"]) != "challenge_boss" \
					or String(action["encounter_id"]) != SkeletonGameState.BOSS_ENC \
					or String(template.get("local_definition_id", "")) != SkeletonGameState.BOSS_TILE):
				return false
		seen[String(action["id"])] = true
	return not seen.is_empty() and _valid_edge_ports(template)


static func _source_ports_match(template: Dictionary) -> bool:
	var tile_id: Variant = template.get("local_definition_id")
	if not tile_id is String or not WorldQingheHexRegion.supports_tile(tile_id) \
			or template.get("world_size") != WorldQingheHexRegion.LOCAL_WORLD_SIZE \
			or not template.get("continuous_landscape") is Dictionary:
		return false
	var expected: Array = WorldQingheHexRegion.local_map_definition(tile_id).get("edge_ports", [])
	return not expected.is_empty() and template.get("edge_ports") is Array \
		and template["edge_ports"] == expected


static func _valid_edge_ports(template: Dictionary) -> bool:
	var expected: Array = WorldQingheHexRegion.local_map_definition(
		String(template.get("local_definition_id", ""))).get("edge_ports", [])
	var tagged: Array = []
	var ordinary: Array = []
	for route_v: Variant in template.get("route_paths", []) as Array:
		if (route_v as Dictionary).has("edge_port_id"):
			tagged.append(route_v)
		else:
			ordinary.append(route_v)
	if expected.is_empty():
		return tagged.is_empty() and (not template.has("edge_ports") \
			or (template["edge_ports"] is Array and (template["edge_ports"] as Array).is_empty()))
	if not _source_ports_match(template) or tagged.size() != expected.size():
		return false
	var tile_id := String(template["local_definition_id"])
	var blockers := _edge_walk_blockers(template)
	for port_v: Variant in expected:
		var port := port_v as Dictionary
		if not _valid_source_port(tile_id, port):
			return false
		var road_points: Array = []
		for point_v: Variant in port["approach_points"] as Array:
			var foot := _vector(point_v as Array) + LOCAL_PLAYER_FOOT_OFFSET
			road_points.append([foot.x, foot.y])
		var wanted := {"half_width": 42.0, "points": road_points, "edge_port_id": port["id"]}
		if tagged.count(wanted) != 1:
			return false
		var entry := _vector(port["entry_position"] as Array)
		var edge := _vector(port["edge_position"] as Array)
		if not _edge_position_clear(template, entry) or not _edge_position_clear(template, edge):
			return false
		# Ports form straight horizontal lanes. Exact rectangle intersection
		# checks the complete finite lane, including subpixel-thin blockers.
		var first := entry + LOCAL_PLAYER_FOOT_OFFSET
		var last := edge + LOCAL_PLAYER_FOOT_OFFSET
		var lane := Rect2(Vector2(minf(first.x, last.x), first.y - EDGE_PORT_LANE_HALF_WIDTH),
			Vector2(absf(last.x - first.x) + 0.001, EDGE_PORT_LANE_HALF_WIDTH * 2.0 + 0.001))
		for blocker: Rect2 in blockers:
			if lane.intersects(blocker, true):
				return false
		if not SkeletonEncounterRoutePainter.point_on_route(first,
				SkeletonContinuousFieldLayout.normalized_routes(ordinary)):
			return false
	return true


static func _valid_source_port(tile_id: String, port: Dictionary) -> bool:
	if port.size() != 8 or not port.has_all(["id", "edge", "destination_tile_id",
			"destination_port_id", "edge_position", "entry_position", "entry_facing", "approach_points"]) \
			or not port["id"] is String or String(port["id"]).is_empty() \
			or not ["east", "west"].has(port["edge"]) \
			or not port["destination_tile_id"] is String or not port["destination_port_id"] is String \
			or not _valid_point(port["edge_position"]) or not _valid_point(port["entry_position"]) \
			or not port["approach_points"] is Array or (port["approach_points"] as Array).size() != 2:
		return false
	var destination := String(port["destination_tile_id"])
	if not WorldQingheHexRegion.supports_tile(destination):
		return false
	var from := WorldQingheHexRegion.source_coords(tile_id)
	var to := WorldQingheHexRegion.source_coords(destination)
	if not WorldGrid.HEX_NEIGHBOR_OFFSETS.has([int(to[0]) - int(from[0]), int(to[1]) - int(from[1])]):
		return false
	var edge := _vector(port["edge_position"] as Array)
	var entry := _vector(port["entry_position"] as Array)
	var east: bool = port["edge"] == "east"
	var edge_x := float(WorldQingheHexRegion.LOCAL_WORLD_SIZE[0]) - LOCAL_PLAYER_SIZE.x - LOCAL_EDGE_MARGIN.x \
		if east else LOCAL_EDGE_MARGIN.x
	if edge.x != edge_x or entry.y != edge.y \
			or port["entry_facing"] != ("west" if east else "east") \
			or (edge.x - entry.x) * (1.0 if east else -1.0) < 64.0 \
			or port["approach_points"] != [port["entry_position"], port["edge_position"]]:
		return false
	var reciprocal: Array = WorldQingheHexRegion.local_map_definition(destination).get("edge_ports", [])
	for other_v: Variant in reciprocal:
		var other := other_v as Dictionary
		if other.get("id") == port["destination_port_id"]:
			return other.get("destination_tile_id") == tile_id \
				and other.get("destination_port_id") == port["id"] \
				and other.get("edge") == ("west" if east else "east")
	return false


static func _edge_position_clear(template: Dictionary, position: Vector2) -> bool:
	var world_size := _vector(template["world_size"] as Array)
	if not Rect2(LOCAL_EDGE_MARGIN, world_size - LOCAL_EDGE_MARGIN * 2.0).encloses(
			Rect2(position, LOCAL_PLAYER_SIZE)):
		return false
	var foot := position + LOCAL_PLAYER_FOOT_OFFSET
	for blocker: Rect2 in _edge_walk_blockers(template):
		if blocker.has_point(foot):
			return false
	return true


static func _edge_walk_blockers(template: Dictionary) -> Array[Rect2]:
	var result: Array[Rect2] = []
	var landscape := template["continuous_landscape"] as Dictionary
	for feature_v: Variant in landscape["solid_features"] as Array:
		result.append(_rect(feature_v["rect"] as Array))
	for rect_v: Variant in landscape["water_blockers"] as Array:
		result.append(_rect(rect_v as Array))
	for collection: Array in [template["region_props"], landscape["scenery"], landscape["landmark_props"]]:
		for prop_v: Variant in collection:
			var origin := _vector(prop_v["position"] as Array)
			for rect_v: Variant in prop_v["blockers"] as Array:
				var blocker := _rect(rect_v as Array)
				blocker.position += origin
				result.append(blocker)
	return result


static func _valid_compound_geometry(template: Dictionary, world_size: Vector2) -> bool:
	var bounds := Rect2(Vector2.ZERO, world_size)
	if template.has("local_definition_id"):
		if not template["local_definition_id"] is String or String(template["local_definition_id"]).is_empty() \
				or not template.has_all(["local_profile", "route_paths", "region_blockers", "extra_districts", "local_locations", "region_props", "interiors", "continuous_landscape"]) \
				or not SkeletonQingheCompoundLocalMaps.PROFILE_SOURCE.has(template["local_profile"]):
			return false
	for array_key: String in ["route_paths", "region_blockers", "extra_districts", "local_locations", "region_props"]:
		if template.has(array_key) and not template[array_key] is Array:
			return false
	for route_v: Variant in template.get("route_paths", []) as Array:
		if not route_v is Dictionary:
			return false
		var route := route_v as Dictionary
		if not route.has_all(["half_width", "points"]) or not _valid_number(route["half_width"]) \
				or float(route["half_width"]) <= 0.0 or not route["points"] is Array \
				or (route["points"] as Array).size() < 2:
			return false
		var previous := Vector2.INF
		for point_v: Variant in route["points"] as Array:
			if not _valid_point(point_v) or not bounds.has_point(_vector(point_v as Array)):
				return false
			var point := _vector(point_v as Array)
			if point == previous:
				return false
			previous = point
	for blocker_v: Variant in template.get("region_blockers", []) as Array:
		if not _valid_rect(blocker_v) or not bounds.encloses(_rect(blocker_v as Array)):
			return false
	var district_ids: Dictionary = {}
	for district_v: Variant in template.get("extra_districts", []) as Array:
		if not district_v is Dictionary:
			return false
		var district := district_v as Dictionary
		if not district.has_all(["id", "backdrop", "origin", "size", "blockers"]) \
				or not district["id"] is String or String(district["id"]).is_empty() \
				or district_ids.has(String(district["id"])) or not district["backdrop"] is String \
				or String(district["backdrop"]).is_empty() or not _valid_point(district["origin"]) \
				or district["size"] != [688, 384] or not district["blockers"] is Array:
			return false
		var district_bounds := Rect2(_vector(district["origin"] as Array), Vector2(688, 384))
		if not bounds.encloses(district_bounds):
			return false
		for blocker_v: Variant in district["blockers"] as Array:
			if not _valid_rect(blocker_v) or not Rect2(Vector2.ZERO, Vector2(688, 384)).encloses(_rect(blocker_v as Array)):
				return false
		district_ids[String(district["id"])] = true
	var location_ids: Dictionary = {}
	for location_v: Variant in template.get("local_locations", []) as Array:
		if not location_v is Dictionary:
			return false
		var location := location_v as Dictionary
		if not location.has_all(["id", "display_name", "bounds", "anchor"]) \
				or not location["id"] is String or String(location["id"]).is_empty() \
				or location_ids.has(String(location["id"])) or not location["display_name"] is String \
				or String(location["display_name"]).is_empty() or not _valid_rect(location["bounds"]) \
				or not _valid_point(location["anchor"]) \
				or not bounds.encloses(_rect(location["bounds"] as Array)) \
				or not _rect(location["bounds"] as Array).has_point(_vector(location["anchor"] as Array)):
			return false
		location_ids[String(location["id"])] = true
	for prop_v: Variant in template.get("region_props", []) as Array:
		if not _valid_prop(prop_v, bounds, true):
			return false
	if not _valid_landscape_kit(template, bounds):
		return false
	if template.has("interiors") and not template["interiors"] is Dictionary:
		return false
	for area_id_v: Variant in (template.get("interiors", {}) as Dictionary):
		if not area_id_v is String or String(area_id_v).is_empty() or area_id_v == "exterior":
			return false
		var interior_v: Variant = template["interiors"][area_id_v]
		if not interior_v is Dictionary:
			return false
		var interior := interior_v as Dictionary
		if not interior.has_all(["display_name", "entrance", "return_position", "world_size", "player_spawn", "floor_texture", "blockers", "props"]) \
				or not interior["display_name"] is String or String(interior["display_name"]).is_empty() \
				or not _valid_point(interior["entrance"]) or not bounds.has_point(_vector(interior["entrance"] as Array)) \
				or not _valid_point(interior["return_position"]) or not bounds.has_point(_vector(interior["return_position"] as Array)) \
				or not _valid_point(interior["world_size"]) or not _valid_point(interior["player_spawn"]) \
				or not interior["floor_texture"] is String or String(interior["floor_texture"]).is_empty() \
				or not interior["blockers"] is Array or not interior["props"] is Array:
			return false
		var interior_size := _vector(interior["world_size"] as Array)
		var interior_bounds := Rect2(Vector2.ZERO, interior_size)
		var spawn := _vector(interior["player_spawn"] as Array)
		var spawn_foot := spawn + LOCAL_PLAYER_FOOT_OFFSET
		var standing_bounds := Rect2(LOCAL_EDGE_MARGIN, interior_size - LOCAL_EDGE_MARGIN * 2.0)
		if interior_size.x < 320 or interior_size.y < 240 \
				or not standing_bounds.encloses(Rect2(spawn, LOCAL_PLAYER_SIZE)):
			return false
		var presentation_bounds := interior_bounds
		if interior.has("presentation_bounds"):
			if not _valid_rect(interior["presentation_bounds"]):
				return false
			presentation_bounds = _rect(interior["presentation_bounds"] as Array)
			# A tall north wall may overhang the physical floor by at most32px.
			# This bounds only prop pixels, never standing or collision space.
			if presentation_bounds.position.x != 0.0 or presentation_bounds.position.y > 0.0 \
					or presentation_bounds.position.y < -32.0 \
					or presentation_bounds.position.y != floorf(presentation_bounds.position.y) \
					or presentation_bounds.end != interior_size:
				return false
		var floor_tile: Variant = interior.get("floor_tile_size", [16, 16])
		if not _valid_point(floor_tile):
			return false
		for component_v: Variant in floor_tile as Array:
			var component := float(component_v)
			if component < 1.0 or component > 64.0 or component != floorf(component):
				return false
		var floor_region: Variant = interior.get("floor_region", [0, 0, floor_tile[0], floor_tile[1]])
		if not _valid_rect(floor_region):
			return false
		for component_v: Variant in floor_region as Array:
			if float(component_v) < 0.0 or float(component_v) != floorf(float(component_v)):
				return false
		if float(floor_region[2]) != float(floor_tile[0]) or float(floor_region[3]) != float(floor_tile[1]) \
				or int(floor_region[0]) % int(floor_tile[0]) != 0 \
				or int(floor_region[1]) % int(floor_tile[1]) != 0:
			return false
		for blocker_v: Variant in interior["blockers"] as Array:
			if not _valid_rect(blocker_v) or not interior_bounds.encloses(_rect(blocker_v as Array)) \
					or _rect(blocker_v as Array).has_point(spawn_foot):
				return false
		for prop_v: Variant in interior["props"] as Array:
			if not _valid_prop(prop_v, presentation_bounds, false):
				return false
			var prop := prop_v as Dictionary
			for blocker_v: Variant in prop.get("blockers", []) as Array:
				var blocker := _rect(blocker_v as Array)
				blocker.position += _vector(prop["position"] as Array)
				if not interior_bounds.encloses(blocker) \
						or blocker.has_point(spawn_foot):
					return false
	return true


static func _valid_landscape_kit(template: Dictionary, bounds: Rect2) -> bool:
	if not template.has("landscape_kit"):
		return true
	if not template.has("local_definition_id") or not template["landscape_kit"] is Dictionary:
		return false
	var kit := template["landscape_kit"] as Dictionary
	var art := SkeletonQingheCompoundLocalMaps.LANDSCAPE_ART
	var required_keys := ["id", "cell_size", "dirt_atlas", "field_atlas", "field_patches", "crop_overlay", "crop_positions"]
	if not kit.has_all(required_keys) \
			or kit["id"] != SkeletonQingheCompoundLocalMaps.LANDSCAPE_KIT_ID \
			or not kit["cell_size"] is int or kit["cell_size"] != 32 \
			or kit["dirt_atlas"] != art + "dirt_grass_wang32.png" \
			or kit["field_atlas"] != art + "field_grass_wang32.png" \
			or kit["crop_overlay"] != art + "short_crops64.png" \
			or not kit["field_patches"] is Array or not kit["crop_positions"] is Array:
		return false
	if not ["escort_farmland", "town"].has(template.get("local_profile", "")) \
			and (not (kit["field_patches"] as Array).is_empty() or not (kit["crop_positions"] as Array).is_empty()):
		return false
	for key: Variant in kit:
		if not required_keys.has(key) and key != "bank_patches":
			return false
	if kit.has("bank_patches"):
		if not ["escort_farmland", "town"].has(template.get("local_profile", "")) \
				or not kit["bank_patches"] is Array or (kit["bank_patches"] as Array).size() != 3 \
				or (template.get("region_blockers", []) as Array).size() != 3:
			return false
		for index in 3:
			var path: Variant = kit["bank_patches"][index]
			if not path is String or path != SkeletonQingheCompoundLocalMaps.FARMLAND_BANK_TEXTURES[index] \
					or _rect(template["region_blockers"][index]).size \
						!= _vector(SkeletonQingheCompoundLocalMaps.FARMLAND_BANK_SIZES[index]):
				return false
	var districts: Array[Rect2] = [Rect2(_vector(template["district_origin"] as Array), Vector2(688, 384))]
	for district_v: Variant in template.get("extra_districts", []) as Array:
		var district := district_v as Dictionary
		districts.append(Rect2(_vector(district["origin"] as Array), Vector2(688, 384)))
	for patch_v: Variant in kit["field_patches"] as Array:
		if not patch_v is Dictionary:
			return false
		var patch := patch_v as Dictionary
		if not patch.has_all(["rect", "corner_radius"]) or not _valid_rect(patch["rect"]) \
				or not _valid_number(patch["corner_radius"]):
			return false
		var rect := _rect(patch["rect"] as Array)
		var radius := float(patch["corner_radius"])
		if not bounds.encloses(rect) or radius < 16.0 or radius > minf(rect.size.x, rect.size.y) * 0.5:
			return false
		for district in districts:
			if rect.intersects(district):
				return false
	var seen_crops: Dictionary = {}
	for point_v: Variant in kit["crop_positions"] as Array:
		if not _valid_point(point_v):
			return false
		var point := _vector(point_v as Array)
		if seen_crops.has(point) or not bounds.encloses(Rect2(point, Vector2(64, 64))):
			return false
		var valid_placement := false
		for patch_v: Variant in kit["field_patches"] as Array:
			if SkeletonQingheCompoundLocalMaps.crop_placement_is_clear(point, patch_v as Dictionary, template):
				valid_placement = true
				break
		if not valid_placement:
			return false
		seen_crops[point] = true
	return true


static func _valid_prop(value: Variant, bounds: Rect2, require_blockers: bool) -> bool:
	if not value is Dictionary:
		return false
	var prop := value as Dictionary
	if not prop.has_all(["texture", "position", "size"]) or not prop["texture"] is String \
			or String(prop["texture"]).is_empty() or not _valid_point(prop["position"]) \
			or not _valid_point(prop["size"]):
		return false
	var prop_size := _vector(prop["size"] as Array)
	if prop_size.x <= 0.0 or prop_size.y <= 0.0 \
			or not bounds.encloses(Rect2(_vector(prop["position"] as Array), prop_size)):
		return false
	if prop.has("source_rect") and not _valid_rect(prop["source_rect"]):
		return false
	if prop.has("feet_anchor") and (not _valid_point(prop["feet_anchor"]) \
			or not Rect2(Vector2.ZERO, prop_size).has_point(_vector(prop["feet_anchor"] as Array))):
		return false
	if (require_blockers or prop.has("blockers")) and not prop.get("blockers") is Array:
		return false
	if prop.has("ground_decal") and (not prop["ground_decal"] is bool \
			or (prop["ground_decal"] and not (prop.get("blockers", []) as Array).is_empty())):
		return false
	for blocker_v: Variant in prop.get("blockers", []) as Array:
		if not _valid_rect(blocker_v) or not Rect2(Vector2.ZERO, prop_size).encloses(_rect(blocker_v as Array)):
			return false
	return true


static func _valid_number(value: Variant) -> bool:
	return (value is int or value is float) and is_finite(float(value))


static func _valid_point(value: Variant) -> bool:
	return value is Array and (value as Array).size() == 2 \
		and _valid_number(value[0]) and _valid_number(value[1])


static func _valid_rect(value: Variant) -> bool:
	return value is Array and (value as Array).size() == 4 \
		and _valid_number(value[0]) and _valid_number(value[1]) \
		and _valid_number(value[2]) and _valid_number(value[3]) \
		and float(value[2]) > 0.0 and float(value[3]) > 0.0


static func _rect(value: Array) -> Rect2:
	return Rect2(float(value[0]), float(value[1]), float(value[2]), float(value[3]))


static func _vector(value: Array) -> Vector2:
	return Vector2(float(value[0]), float(value[1]))


static func _space_position(item: Dictionary, district_origin: Vector2, position: Vector2) -> Vector2:
	return position if String(item.get("space", "district")) == "region" else district_origin + position
