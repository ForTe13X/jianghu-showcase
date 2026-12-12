class_name WorldQingheHexRegion
extends RefCounted
## Authored source for the expanded Qinghe region. Each macro cell owns one
## compound local map; the location metadata below does not own resources,
## encounters, discovery or a second persistent world identity.

const REGION_ID: String = "region.qinghe.hex19_v1"
const TOPOLOGY_ID: String = WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1
const AXIAL_ORIGIN: Array = [8, 8]
const LOCAL_WORLD_SIZE: Array = [3072, 2048]
const PROVISIONS_TABLE_ID: String = "loot.qinghe.farmland_provisions"
const PROVISION_TILE_IDS: PackedStringArray = ["tile.qinghe.eastern_fields", "tile.qinghe.south_fields"]
const LEGACY_TILE_IDS: PackedStringArray = [
	"tile.qinghe.town", "tile.qinghe.bamboo_road", "tile.qinghe.ruined_temple",
	"tile.qinghe.blackwind_foothill", "tile.qinghe.abandoned_escort",
	"tile.qinghe.mass_grave", "tile.qinghe.stone_buddha_cliff",
]
const LOCAL_ANCHORS: Array = [[640, 512], [1536, 1024], [2432, 1536]]
## Explicit local scene ports. Every point is player top-left, not a collision
## foot or a macro coordinate. This transient geometry owns no travel policy.
const LOCAL_EDGE_PORTS: Dictionary = {
	"tile.qinghe.bamboo_road": [{
		"id": "edge.qinghe.bamboo_road.east_fields", "edge": "east",
		"destination_tile_id": "tile.qinghe.eastern_fields",
		"destination_port_id": "edge.qinghe.eastern_fields.west_bamboo",
		"edge_position": [3040, 687], "entry_position": [2964, 687],
		"entry_facing": "west", "approach_points": [[2964, 687], [3040, 687]],
	}],
	"tile.qinghe.eastern_fields": [{
		"id": "edge.qinghe.eastern_fields.west_bamboo", "edge": "west",
		"destination_tile_id": "tile.qinghe.bamboo_road",
		"destination_port_id": "edge.qinghe.bamboo_road.east_fields",
		"edge_position": [8, 783], "entry_position": [84, 783],
		"entry_facing": "east", "approach_points": [[84, 783], [8, 783]],
	}],
}
## Existing IDs are retained as geographic containers for compatibility. A name
## inherited from an old landmark never limits a map to that single location.
const CELLS: Dictionary = {
	"town": {"axial": [-1, 0], "name": "清河镇", "profile": "town", "seed": "town",
		"locations": [["west_market", "西市渡街"], ["east_teahouse", "东街茶楼"], ["riverside_inn", "临河客栈"]]},
	"bamboo_road": {"axial": [0, 0], "name": "竹林道", "profile": "bamboo_pass", "seed": "bamboo_road",
		"locations": [["bamboo_causeway", "竹道石亭"], ["herb_slope", "背阴药坡"], ["roadside_shrine", "路旁山祠"]]},
	"ruined_temple": {"axial": [1, -1], "name": "破庙", "profile": "temple_wood", "seed": "ruined_temple",
		"locations": [["ruined_hall", "残殿佛座"], ["temple_fields", "荒废寺田"], ["old_well", "后院古井"]]},
	"blackwind_foothill": {"axial": [2, -1], "name": "黑风山麓", "profile": "bandit_foothill", "seed": "blackwind_foothill",
		"locations": [["blackwind_gate", "寨前栅门"], ["cedar_terrace", "杉林台地"], ["cart_track", "山麓车道"]]},
	"abandoned_escort": {"axial": [0, 1], "name": "废弃镖局", "profile": "escort_farmland", "seed": "abandoned_escort",
		"locations": [["escort_yard", "旧镖局院"], ["terraced_fields", "南坡梯田"], ["riverside_store", "河岸货栈"]]},
	"mass_grave": {"axial": [1, 1], "name": "乱葬岗", "profile": "burial_wetland", "seed": "mass_grave",
		"locations": [["mass_grave", "乱葬墓岗"], ["hillside_shrine", "山祠残院"], ["abandoned_watch", "废弃守望院"]]},
	"stone_buddha_cliff": {"axial": [1, -2], "name": "石佛崖", "profile": "cliff_approach", "seed": "stone_buddha_cliff",
		"locations": [["buddha_cliff", "石佛崖龛"], ["stone_steps", "盘山石阶"], ["cliff_shelter", "崖下避雨亭"]]},
	"north_woodland": {"axial": [0, -2], "name": "北岭林地", "profile": "temple_wood", "seed": "ruined_temple",
		"locations": [["pine_ridge", "松岭古道"], ["pilgrim_shelter", "香客歇脚棚"], ["fallen_stupa", "倒塌经塔"]],
		"stock": {"incense": 3, "wood": 12}, "danger": 1, "cost": 2},
	"eastern_ridge": {"axial": [2, -2], "name": "东脊石梁", "profile": "cliff_approach", "seed": "stone_buddha_cliff",
		"locations": [["cliff_bridge", "断崖石梁"], ["scripture_overhang", "经文石檐"], ["eagle_ledge", "鹰栖高台"]],
		"stock": {"incense": 2, "stone_chip": 10}, "danger": 2, "cost": 2},
	"upper_west_hills": {"axial": [-1, -1], "name": "西上丘陵", "profile": "temple_wood", "seed": "ruined_temple",
		"locations": [["tea_terraces", "荒茶梯田"], ["abandoned_chapel", "小庙残院"], ["stone_pass", "丘陵石隘"]],
		"stock": {"incense": 2, "wood": 9}, "danger": 1, "cost": 2},
	"north_bamboo": {"axial": [0, -1], "name": "北坡竹海", "profile": "bamboo_pass", "seed": "bamboo_road",
		"locations": [["bamboo_ridge", "竹海山脊"], ["hunter_camp", "猎户旧营"], ["dry_channel", "干涸浅渠"]],
		"stock": {"bamboo_shoot": 15, "snake_gall": 5}, "danger": 1, "cost": 2},
	"western_riverbank": {"axial": [-2, 0], "name": "西河平岸", "profile": "escort_farmland", "seed": "abandoned_escort",
		"locations": [["ferry_landing", "西河渡口"], ["willow_bank", "垂柳河滩"], ["grain_sheds", "旧粮棚院"]],
		"stock": {"cloth": 8, "grain": 16}, "danger": 0, "cost": 1},
	"eastern_fields": {"axial": [1, 0], "name": "东郊田畴", "profile": "escort_farmland", "seed": "abandoned_escort",
		"locations": [["terraced_farms", "东郊梯田"], ["escort_waystation", "镖路驿院"], ["irrigation_bridge", "水渠石桥"]]},
	"east_hills": {"axial": [2, 0], "name": "东麓荒丘", "profile": "bandit_foothill", "seed": "blackwind_foothill",
		"locations": [["quarry_pass", "采石隘口"], ["hill_cemetery", "丘陵旧墓"], ["ridge_watch", "山脊哨台"]],
		"stock": {"grain": 8, "wood": 12}, "danger": 2, "cost": 2},
	"lower_river": {"axial": [-2, 1], "name": "下河芦荡", "profile": "burial_wetland", "seed": "bamboo_road",
		"locations": [["reed_ford", "芦荡浅渡"], ["flood_shrine", "河神小祠"], ["fishers_huts", "渔户草庐"]],
		"stock": {"bamboo_shoot": 10, "snake_gall": 4}, "danger": 1, "cost": 2},
	"south_fields": {"axial": [-1, 1], "name": "南乡桑田", "profile": "escort_farmland", "seed": "abandoned_escort",
		"locations": [["mulberry_rows", "桑田小径"], ["village_school", "村塾旧院"], ["kiln_yard", "烧窑土场"]]},
	"southwest_wood": {"axial": [-2, 2], "name": "西南竹溪", "profile": "bamboo_pass", "seed": "bamboo_road",
		"locations": [["bamboo_creek", "竹溪石滩"], ["timber_camp", "伐木旧营"], ["moss_steps", "青苔石阶"]],
		"stock": {"bamboo_shoot": 12, "snake_gall": 4}, "danger": 1, "cost": 2},
	"south_marsh": {"axial": [-1, 2], "name": "南泽湿地", "profile": "burial_wetland", "seed": "bamboo_road",
		"locations": [["sunken_tombs", "沉水旧冢"], ["reed_island", "芦苇孤洲"], ["plank_path", "泽上栈道"]],
		"stock": {"bamboo_shoot": 8, "snake_gall": 6}, "danger": 2, "cost": 2},
	"southeast_terrace": {"axial": [0, 2], "name": "东南山台", "profile": "cliff_approach", "seed": "stone_buddha_cliff",
		"locations": [["hillside_temple", "山腰小寺"], ["dry_cistern", "废蓄水池"], ["caravan_ledge", "商旅歇脚台"]],
		"stock": {"incense": 3, "stone_chip": 8}, "danger": 2, "cost": 2},
}


static func tile_ids() -> PackedStringArray:
	var ids := PackedStringArray()
	for suffix: String in CELLS:
		ids.append("tile.qinghe." + suffix)
	ids.sort()
	return ids


static func supports_tile(tile_id: String) -> bool:
	return tile_id.begins_with("tile.qinghe.") and CELLS.has(tile_id.trim_prefix("tile.qinghe."))


static func source_coords(tile_id: String) -> Array:
	if not supports_tile(tile_id):
		return []
	var axial: Array = CELLS[tile_id.trim_prefix("tile.qinghe.")]["axial"]
	return [int(axial[0]) + int(AXIAL_ORIGIN[0]), int(axial[1]) + int(AXIAL_ORIGIN[1])]


## A fresh definition is initialization content. Existing saved values are never
## merged with this definition during load or ordinary map entry.
static func tile_definition(tile_id: String) -> Dictionary:
	if not supports_tile(tile_id):
		return {}
	var suffix := tile_id.trim_prefix("tile.qinghe.")
	if PROVISION_TILE_IDS.has(tile_id):
		var path := "res://labs/world_tile_lab/data/hex_tiles/" + suffix + ".json"
		var authored := WorldTileState.from_json_string(FileAccess.get_file_as_string(path))
		if authored == null or authored.id != tile_id or authored.coords != source_coords(tile_id):
			return {}
		return authored.to_dict()
	var cell: Dictionary = CELLS[suffix]
	var seed_path := "res://labs/world_tile_lab/data/tiles/" + String(cell["seed"]) + ".json"
	var seed_tile := WorldTileState.from_json_string(FileAccess.get_file_as_string(seed_path))
	if seed_tile == null:
		return {}
	var raw := seed_tile.to_dict()
	raw["id"] = tile_id
	raw["display_name"] = String(cell["name"])
	raw["coords"] = source_coords(tile_id)
	if not LEGACY_TILE_IDS.has(tile_id):
		raw["visibility"] = "unknown"
		raw["known_pois"] = []
		raw["hidden_pois"] = []
		raw["owner_faction"] = null
		raw["nearby_factions"] = []
		raw["resource_pools"] = (cell["stock"] as Dictionary).duplicate(true)
		raw["resource_capacity"] = (cell["stock"] as Dictionary).duplicate(true)
		raw["danger_tier"] = int(cell["danger"])
		# New geography currently offers exploration and shared resource actions.
		# New realtime encounter sources must be authored before combat is wired;
		# borrowing a legacy seed must never create new automatic-only battles.
		raw["encounter_tables"] = []
		raw["bandit_activity"] = 0
		raw["law_heat"] = 500
		raw["market_access"] = 1200
		raw["travel_cost"] = int(cell["cost"])
		if String(cell["profile"]) == "burial_wetland":
			raw["terrain"] = "hill"
			raw["tags"] = ["forest", "ambush_prone"]
	if suffix == "blackwind_foothill":
		# The hex world gives this cell four connections. Fresh content therefore
		# removes the historical mandatory dead-end encounter. Upgrades preserve
		# a player's existing 10000 value rather than rewrite a saved hazard.
		raw["bandit_activity"] = 6500
	var checked := WorldTileState.from_dict(raw)
	return checked.to_dict() if checked != null else {}


static func local_map_definition(tile_id: String) -> Dictionary:
	if not supports_tile(tile_id):
		return {}
	var suffix := tile_id.trim_prefix("tile.qinghe.")
	var cell: Dictionary = CELLS[suffix]
	var locations: Array = []
	for index in (cell["locations"] as Array).size():
		var location: Array = cell["locations"][index]
		locations.append({
			"id": "location.qinghe." + suffix + "." + String(location[0]),
			"display_name": String(location[1]),
			"anchor": (LOCAL_ANCHORS[index] as Array).duplicate(),
		})
	var definition := {"schema_version": 1, "tile_id": tile_id, "region_id": REGION_ID,
		"local_profile": String(cell["profile"]), "display_name": String(cell["name"]),
		"world_size": LOCAL_WORLD_SIZE.duplicate(), "locations": locations}
	if LOCAL_EDGE_PORTS.has(tile_id):
		definition["edge_ports"] = (LOCAL_EDGE_PORTS[tile_id] as Array).duplicate(true)
	return definition


## Checks the topology/identity portion, not mutable gameplay values. Resources,
## visibility, danger and other world facts must continue to evolve through their
## existing reducers after initialization.
static func matches_world(world: Dictionary) -> bool:
	if world.size() != 3 or not world.has_all(["tiles", "topology_id", "region_id"]) \
			or world.get("topology_id") != TOPOLOGY_ID or world.get("region_id") != REGION_ID \
			or not world.get("tiles") is Dictionary:
		return false
	var tiles: Dictionary = world["tiles"]
	if tiles.size() != CELLS.size():
		return false
	for tile_id: String in tile_ids():
		if not tiles.get(tile_id) is Dictionary:
			return false
		var raw: Dictionary = tiles[tile_id]
		if raw.get("id") != tile_id or raw.get("coords") != source_coords(tile_id):
			return false
	return true
