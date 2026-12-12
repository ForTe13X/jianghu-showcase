class_name SkeletonEncounterTileCatalog
extends RefCounted
## Read-only encounter-site templates for atomic world cells.
##
## These dictionaries are presentation and routing metadata. Persistent terrain,
## resources, encounters, loot tables, and player state remain in world_tile_lab
## and SkeletonGameState. Reusing those authorities keeps a site template cheap to
## author without creating a second copy of gameplay data.

const ACTION_KINDS: PackedStringArray = ["narrative", "scavenge", "battle"]
const BIOME_PROFILES: PackedStringArray = [
	"bamboo_pass", "temple_wood", "bandit_foothill",
	"escort_farmland", "burial_wetland", "cliff_approach",
]
const REGION_SIZE := [2048, 1152]
const DISTRICT_ORIGIN := [680, 384]
const BAMBOO_BRANCHES := [
	[[16, 2], [8, 2], [8, 5], [7, 5], [7, 12], [9, 12], [9, 15], [16, 15]],
	[[16, 2], [24, 2], [24, 5], [25, 5], [25, 12], [23, 12], [23, 15], [16, 15]],
]
const TEMPLE_BRANCHES := [
	[[12, 2], [5, 2], [5, 5], [6, 5], [6, 12], [8, 12], [8, 15], [12, 15]],
	[[12, 2], [23, 2], [23, 5], [24, 5], [24, 15], [12, 15]],
]
const QINGHE_TERRAIN := "res://labs/skeleton_lab/assets/encounter_tiles/qinghe_path_32_atlas.png"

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
			{"name": "巡林劫匪", "role": "hostile", "texture": "res://labs/skeleton_lab/assets/sprites/bailian_thug.png", "space": "region", "position": [1620, 858], "patrol": [[1620, 858], [1690, 898], [1620, 954], [1550, 906]], "speed": 24, "awareness": 104},
		],
		"actions": [
			{"id": "talk", "kind": "narrative", "label": "问路", "detail": "采药人压低声音：前方竹影不随风动，多半有人伏在石栏后。", "actor_name": "采药人", "position": [242, 206]},
			{"id": "explore", "kind": "narrative", "label": "察看石亭", "detail": "亭柱留有新磨出的绳痕，石阶旁还有被靴底压断的嫩竹。", "position": [454, 150]},
			{"id": "forage", "kind": "scavenge", "label": "采集", "detail": "沿湿润背坡采竹笋、寻蛇胆。", "position": [194, 248]},
			{"id": "engage", "kind": "battle", "label": "逼出伏兵", "detail": "主动踏入道口，逼暗处哨探现身。", "encounter_id": "enc.qinghe.bamboo_ambush", "actor_name": "林间哨探", "position": [446, 190]},
		],
		"wilderness_actions": [
			{"id": "trail_clue", "kind": "narrative", "label": "辨认车辙", "detail": "泥路上的独轮车印在竹坡前折向林外，车辙里混着新鲜米糠。", "space": "region", "position": [988, 182]},
			{"id": "wild_forage", "kind": "scavenge", "label": "采湿地野笋", "detail": "在西南水边寻找野笋、菌子与止血草。", "space": "region", "position": [510, 944]},
			{"id": "field_forage", "kind": "scavenge", "label": "查看田埂", "detail": "沿东侧田埂采药，取用此地同一份可搜寻物资。", "space": "region", "position": [1774, 518]},
			{"id": "wild_engage", "kind": "battle", "label": "截住巡林劫匪", "detail": "巡林劫匪沿东南山脚搜寻落单旅人。", "encounter_id": "enc.qinghe.bamboo_ambush", "actor_name": "巡林劫匪", "space": "region", "position": [1620, 858]},
			{"id": "hidden_cache", "kind": "scavenge", "label": "探隐蔽石隙", "detail": "岩后藏着旧行囊；所得仍从此地已有的物资中取用。", "space": "region", "position": [1790, 1000]},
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
			{"id": "wild_forage", "kind": "scavenge", "label": "翻找弃棚", "detail": "荒棚里压着香客遗下的铜钱、麻绳与干燥火绒。", "space": "region", "position": [1722, 978]},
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


static func template_for(tile_id: String) -> Dictionary:
	var raw: Variant = TEMPLATES.get(tile_id, null)
	return (raw as Dictionary).duplicate(true) if raw is Dictionary else {}


static func supports_tile(tile_id: String) -> bool:
	return TEMPLATES.has(tile_id)


static func action_for(tile_id: String, action_id: String) -> Dictionary:
	var template := template_for(tile_id)
	var all_actions: Array = (template.get("actions", []) as Array).duplicate(true)
	all_actions.append_array(template.get("wilderness_actions", []) as Array)
	for action_v in all_actions:
		if action_v is Dictionary and String((action_v as Dictionary).get("id", "")) == action_id:
			return (action_v as Dictionary).duplicate(true)
	return {}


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
			or int(template["terrain_tile_size"]) != 64 \
			or not template["district_origin"] is Array \
			or (template["district_origin"] as Array).size() != 2 \
			or not template["biome_seed"] is int \
			or not BIOME_PROFILES.has(String(template["biome_profile"])) \
			or not template["world_size"] is Array or (template["world_size"] as Array).size() != 2 \
			or not template["player_spawn"] is Array or (template["player_spawn"] as Array).size() != 2 \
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
		if not blocker_v is Array or (blocker_v as Array).size() != 4:
			return false
		var blocker := blocker_v as Array
		var rect := Rect2(district_origin + Vector2(float(blocker[0]), float(blocker[1])),
			Vector2(float(blocker[2]), float(blocker[3])))
		if rect.size.x <= 0.0 or rect.size.y <= 0.0 \
				or not Rect2(Vector2.ZERO, world_size).encloses(rect):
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
				or not actor["position"] is Array or (actor["position"] as Array).size() != 2 \
				or not actor["patrol"] is Array or (actor["patrol"] as Array).is_empty():
			return false
		var position := _space_position(actor, district_origin, _vector(actor["position"] as Array))
		var patrol := actor["patrol"] as Array
		var patrol_points: Dictionary = {}
		if not Rect2(Vector2.ZERO, world_size).has_point(position) \
				or not patrol[0] is Array or (patrol[0] as Array).size() != 2 \
				or _space_position(actor, district_origin, _vector(patrol[0] as Array)) != position:
			return false
		for point_v in patrol:
			if not point_v is Array or (point_v as Array).size() != 2 \
					or not Rect2(Vector2.ZERO, world_size).has_point(
						_space_position(actor, district_origin, _vector(point_v as Array))):
				return false
			var point_key := String.num(_vector(point_v as Array).x) + "," + String.num(_vector(point_v as Array).y)
			if patrol_points.has(point_key):
				return false
			patrol_points[point_key] = true
		var speed := float(actor["speed"])
		var awareness := float(actor["awareness"])
		if not is_finite(speed) or speed < 0.0 or (speed > 0.0 and patrol.size() < 2) \
				or not is_finite(awareness) or awareness < 0.0 \
				or (String(actor["role"]) == "hostile" and awareness <= 0.0) \
				or (String(actor["role"]) == "neutral" and awareness != 0.0):
			return false
		actors_by_name[String(actor["name"])] = actor
	var all_actions: Array = (template["actions"] as Array).duplicate(true)
	all_actions.append_array(template["wilderness_actions"] as Array)
	for action_v in all_actions:
		if not action_v is Dictionary:
			return false
		var action := action_v as Dictionary
		if not action.has_all(["id", "kind", "label", "detail", "position"]) \
				or not ACTION_KINDS.has(String(action["kind"])) \
				or not ["district", "region"].has(String(action.get("space", "district"))) \
				or seen.has(String(action["id"])) \
				or not action["position"] is Array or (action["position"] as Array).size() != 2 \
				or not Rect2(Vector2.ZERO, world_size).has_point(
					_space_position(action, district_origin, _vector(action["position"] as Array))):
			return false
		var bound_actor := String(action.get("actor_name", ""))
		if not bound_actor.is_empty() and not actors_by_name.has(bound_actor):
			return false
		if String(action["kind"]) == "battle":
			var actor_name := String(action.get("actor_name", ""))
			if String(action.get("encounter_id", "")).is_empty() or not actors_by_name.has(actor_name) \
					or String((actors_by_name[actor_name] as Dictionary)["role"]) != "hostile":
				return false
		seen[String(action["id"])] = true
	return not seen.is_empty()


static func _vector(value: Array) -> Vector2:
	return Vector2(float(value[0]), float(value[1]))


static func _space_position(item: Dictionary, district_origin: Vector2, position: Vector2) -> Vector2:
	return position if String(item.get("space", "district")) == "region" else district_origin + position
