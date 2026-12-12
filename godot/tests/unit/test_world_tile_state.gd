extends GutTest
## WorldTileState 单测（world_tile_lab WT1）。覆盖：
##   1) 归一化 + 默认填充 + whole-number-float 回收；
##   2) fail-loud 守卫（未知键 / 缺必填 / 类型/范围/枚举不符 / 坐标结构 / 万分比上界）；
##   3) round-trip 稳定 + seed 内容（WT5 前无内容，容忍空）；
##   4) GOLDEN 形状冻结 + schema/代码 drift 门（键集合/枚举/量纲上界/lint 声明单一权威）。

const SCHEMA_PATH := "res://labs/world_tile_lab/data/schemas/world_tile_state.schema.json"
const TERRAIN_REGISTRY_PATH := "res://labs/world_tile_lab/data/registries/terrain_registry.json"
const TILES_DIR := "res://labs/world_tile_lab/data/tiles/"


func _minimal() -> Dictionary:
	# id + terrain 是仅有的两个必填字段。
	return {"id": "tile.qinghe.x", "terrain": "plain"}


func _full() -> Dictionary:
	return {
		"id": "tile.qinghe.bamboo_road", "display_name": "竹林道", "coords": [12, 8], "terrain": "bamboo_forest",
		"tags": ["ambush_prone", "night_danger"], "owner_faction": null,
		"nearby_factions": ["faction.black_wind", "faction.six_doors"],
		"danger_tier": 2, "law_heat": 1500, "bandit_activity": 6200, "market_access": 0,
		"resource_pools": {"herb": 40, "snake_material": 70, "wood": 55},
		"visibility": "rough", "known_pois": ["poi.old_tea_shed"],
		"hidden_pois": ["poi.bandit_cache", "poi.well_path"],
		"encounter_tables": ["enc.road_bandits"], "loot_tables": ["loot.bamboo_common"],
		"travel_cost": 2, "resource_capacity": {"herb": 40, "snake_material": 70, "wood": 55}, "respawn_day": 37,
	}


# ---------- 归一化 + 默认 ----------

func test_minimal_fills_defaults() -> void:
	var t := WorldTileState.from_dict(_minimal())
	assert_not_null(t)
	assert_eq(t.id, "tile.qinghe.x")
	assert_eq(t.terrain, "plain")
	assert_eq(t.display_name, "")
	assert_eq(t.coords, [0, 0])
	assert_eq(t.tags, [])
	assert_eq(t.owner_faction, null)
	assert_eq(t.nearby_factions, [])
	assert_eq(t.danger_tier, 0)
	assert_eq(t.law_heat, 0)
	assert_eq(t.bandit_activity, 0)
	assert_eq(t.market_access, 0)
	assert_eq(t.resource_pools, {})
	assert_eq(t.visibility, "unknown", "可见度默认 unknown")
	assert_eq(t.known_pois, [])
	assert_eq(t.hidden_pois, [])
	assert_eq(t.encounter_tables, [])
	assert_eq(t.loot_tables, [])
	assert_eq(t.travel_cost, 1, "travel_cost 默认 1")
	assert_eq(t.resource_capacity, {})
	assert_eq(t.respawn_day, 0)


func test_full_load() -> void:
	var t := WorldTileState.from_dict(_full())
	assert_not_null(t)
	assert_eq(t.display_name, "竹林道", "中文只进 display_name")
	assert_eq(t.coords, [12, 8])
	assert_eq(t.terrain, "bamboo_forest")
	assert_eq(t.tags, ["ambush_prone", "night_danger"])
	assert_eq(t.nearby_factions, ["faction.black_wind", "faction.six_doors"])
	assert_eq(t.danger_tier, 2)
	assert_eq(t.law_heat, 1500, "万分比 15%")
	assert_eq(t.bandit_activity, 6200, "万分比 62%")
	assert_eq(t.market_access, 0)
	assert_eq(t.resource_pools, {"herb": 40, "snake_material": 70, "wood": 55})
	assert_eq(t.visibility, "rough")
	assert_eq(t.hidden_pois, ["poi.bandit_cache", "poi.well_path"])
	assert_eq(t.travel_cost, 2)
	assert_eq(t.resource_capacity, {"herb": 40, "snake_material": 70, "wood": 55})
	assert_eq(t.respawn_day, 37)


func test_whole_number_float_coerced() -> void:
	# JSON 把整数字面量解析为 float；loader 须回收为 int（含坐标/资源值）。
	var t := WorldTileState.from_dict({
		"id": "tile.qinghe.x", "terrain": "plain",
		"coords": [3.0, 4.0], "law_heat": 1500.0, "travel_cost": 2.0,
		"resource_pools": {"herb": 40.0},
	})
	assert_not_null(t)
	assert_eq(t.coords, [3, 4])
	assert_eq(typeof(t.coords[0]), TYPE_INT, "coords 元素应为 int 而非 float")
	assert_eq(t.law_heat, 1500)
	assert_eq(typeof(t.law_heat), TYPE_INT)
	assert_eq(t.travel_cost, 2)
	assert_eq(t.resource_pools["herb"], 40)
	assert_eq(typeof(t.resource_pools["herb"]), TYPE_INT, "resource 值应为 int 而非 float")


func test_resource_pools_canonical_key_order() -> void:
	# 无序输入 → 按键字母序输出（canonical / golden 友好）。
	var t := WorldTileState.from_dict({
		"id": "tile.x.y", "terrain": "plain",
		"resource_pools": {"wood": 1, "herb": 2, "snake_material": 3},
	})
	assert_not_null(t)
	assert_eq(t.resource_pools.keys(), ["herb", "snake_material", "wood"], "resource_pools 键应字母序")


func test_owner_faction_string() -> void:
	var t := WorldTileState.from_dict({"id": "tile.x.y", "terrain": "town", "owner_faction": "faction.six_doors"})
	assert_not_null(t)
	assert_eq(t.owner_faction, "faction.six_doors")


# ---------- fail-loud 守卫 ----------

func test_unknown_key_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "typo": 1}))
	assert_push_error("未知键")


func test_missing_id_rejected() -> void:
	assert_null(WorldTileState.from_dict({"terrain": "plain"}))
	assert_push_error("'id' 必填")


func test_empty_id_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "", "terrain": "plain"}))
	assert_push_error("'id' 必填")


func test_missing_terrain_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y"}))
	assert_push_error("'terrain' 必填")


func test_empty_terrain_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": ""}))
	assert_push_error("'terrain' 必填")


func test_bad_schema_version_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "schema_version": 1}))
	assert_push_error("'schema_version' 必须是 2")


func test_negative_int_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "danger_tier": -1}))
	assert_push_error("'danger_tier' 必须 >=")


func test_fractional_int_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "law_heat": 1.5}))
	assert_push_error("'law_heat' 必须是整数")


func test_travel_cost_below_one_rejected() -> void:
	assert_not_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "travel_cost": 1}), "下界 1 合法")
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "travel_cost": 0}))
	assert_push_error("'travel_cost' 必须 >=")


func test_bad_visibility_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "visibility": "clear"}))
	assert_push_error("'visibility' 必须 ∈")


func test_owner_faction_empty_string_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "owner_faction": ""}))
	assert_push_error("'owner_faction' 必须是 null 或非空字符串")


# ---------- 万分比上界（clamp-or-reject：超界 reject）----------

func test_law_heat_above_bound_rejected() -> void:
	assert_not_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "law_heat": WorldTileState.BASIS_POINTS_MAX}), "上界本身合法")
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "law_heat": WorldTileState.BASIS_POINTS_MAX + 1}))
	assert_push_error("'law_heat' 必须 <=")


func test_bandit_activity_above_bound_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "bandit_activity": WorldTileState.BASIS_POINTS_MAX + 1}))
	assert_push_error("'bandit_activity' 必须 <=")


func test_market_access_above_bound_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "market_access": WorldTileState.BASIS_POINTS_MAX + 1}))
	assert_push_error("'market_access' 必须 <=")


# ---------- coords 结构 ----------

func test_coords_wrong_length_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "coords": [1, 2, 3]}))
	assert_push_error("'coords' 必须是长度 2")


func test_coords_negative_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "coords": [-1, 0]}))
	assert_push_error("'coords' 元素必须是整数 >= 0")


func test_coords_fractional_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "coords": [1.5, 0]}))
	assert_push_error("'coords' 元素必须是整数 >= 0")


func test_coords_not_array_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "coords": 5}))
	assert_push_error("'coords' 必须是长度 2")


# ---------- resource_pools 结构 ----------

func test_resource_pools_negative_value_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "resource_pools": {"herb": -1}}))
	assert_push_error("必须是整数 >= 0")


func test_resource_pools_empty_key_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "resource_pools": {"": 1}}))
	assert_push_error("'resource_pools' 键必须是非空字符串")

func test_resource_capacity_is_hard_ceiling_and_local_seed_is_retired() -> void:
	assert_not_null(WorldTileState.from_dict({"id":"tile.x.y", "terrain":"plain", "resource_pools":{"herb":2}, "resource_capacity":{"herb":2}}))
	assert_null(WorldTileState.from_dict({"id":"tile.x.y", "terrain":"plain", "resource_pools":{"herb":3}, "resource_capacity":{"herb":2}}))
	assert_push_error("不得超过")
	assert_null(WorldTileState.from_dict({"id":"tile.x.y", "terrain":"plain", "resource_pools":{"herb":2}, "resource_capacity":{"wood":2}}))
	assert_push_error("缺少")
	assert_null(WorldTileState.from_dict({"id":"tile.x.y", "terrain":"plain", "local_seed":0}))
	assert_push_error("未知键 'local_seed'")


func test_string_array_bad_element_rejected() -> void:
	assert_null(WorldTileState.from_dict({"id": "tile.x.y", "terrain": "plain", "tags": ["ok", 3]}))
	assert_push_error("'tags' 元素必须是字符串")


# ---------- round-trip / golden / seed ----------

func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var t := WorldTileState.from_dict(_minimal())
	assert_eq(t.to_dict(), {
		"schema_version": 2, "id": "tile.qinghe.x", "display_name": "", "coords": [0, 0], "terrain": "plain",
		"tags": [], "owner_faction": null, "nearby_factions": [], "danger_tier": 0, "law_heat": 0,
		"bandit_activity": 0, "market_access": 0, "resource_pools": {}, "resource_capacity": {}, "visibility": "unknown",
		"known_pois": [], "hidden_pois": [], "encounter_tables": [], "loot_tables": [],
		"travel_cost": 1, "respawn_day": 0,
	}, "WorldTileState.to_dict 形状/默认漂移")


func test_round_trip_stable() -> void:
	var t := WorldTileState.from_dict(_full())
	var t2 := WorldTileState.from_dict(t.to_dict())
	assert_eq(t2.to_dict(), t.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_from_json_string_bad_top_level() -> void:
	assert_null(WorldTileState.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


func test_seed_content_loads() -> void:
	# WT5 前 data/tiles/ 无内容——容忍空目录；有内容时须全部加载成功且 round-trip 稳定。
	var dir := DirAccess.open(TILES_DIR)
	if dir == null:
		pass_test("data/tiles/ 尚未创建（seed 内容归 WT5）")
		return
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var t := WorldTileState.from_json_string(FileAccess.get_file_as_string(TILES_DIR + fname))
		assert_not_null(t, "seed tile 应加载成功：%s" % fname)
		if t != null:
			assert_eq(WorldTileState.from_dict(t.to_dict()).to_dict(), t.to_dict(), "%s round-trip 稳定" % fname)


func test_ruined_temple_authored_cost_preserves_an_arrival_reserve() -> void:
	var temple := WorldTileState.from_json_string(
		FileAccess.get_file_as_string(TILES_DIR + "ruined_temple.json"))
	assert_not_null(temple)
	if temple != null:
		assert_eq(temple.id, "tile.qinghe.ruined_temple")
		assert_eq(temple.travel_cost, 1,
			"R10 natural-slice correction: entering the boss tile costs one day; "
			+ "the failed Day-5 Bamboo checkpoint must retain 20 satiety on arrival")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(WorldTileState.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	var code_keys: Array = []
	for k in WorldTileState.TILE_KEYS:
		code_keys.append(k)
	assert_eq(schema["keys"], code_keys, "schema keys 必须与 WorldTileState.TILE_KEYS 逐项一致（含顺序）")

	assert_eq(schema["enums"]["visibility"], _to_array(WorldTileState.VISIBILITIES), "visibility 枚举漂移")
	assert_eq(int(schema["schema_version"]), WorldTileState.SCHEMA_VERSION, "schema_version 漂移")
	assert_eq(int(schema["coords"]["length"]), WorldTileState.COORDS_LEN, "coords.length 漂移")

	# 量纲上界（万分比 [0,10000]）——单一权威 = 代码 INT_FIELD_MAX。
	for key in ["law_heat", "bandit_activity", "market_access"]:
		assert_eq(int(schema["fields"][key]["max"]), int(WorldTileState.INT_FIELD_MAX[key]), "%s 万分比上界漂移" % key)
	# travel_cost 下界 1（进 tile 至少 1 成本）。
	assert_eq(int(schema["fields"]["travel_cost"]["min"]), int(WorldTileState.INT_FIELDS["travel_cost"][0]), "travel_cost 下界漂移")

	# lint 字段声明是 schema 驱动的单一权威（check_content 消费）。
	assert_eq(schema["lint"]["tag_fields"], [{"path": "tags", "domain": "world"}], "R3 tag_fields 声明漂移")
	assert_eq(schema["lint"]["registry_fields"], [{"path": "terrain", "registry": "terrain"}], "R5 registry_fields 声明漂移")


func test_terrain_registry_loads() -> void:
	# terrain 闭集词库存在且含清河 seed 所需地貌（R5 校验 terrain 归属；loader 不枚举，故无 loader drift）。
	assert_true(FileAccess.file_exists(TERRAIN_REGISTRY_PATH), "terrain registry 应存在")
	var reg: Variant = JSON.parse_string(FileAccess.get_file_as_string(TERRAIN_REGISTRY_PATH))
	assert_eq(typeof(reg), TYPE_DICTIONARY, "registry 应为 JSON 对象")
	var ids: Array = []
	for r in reg["rules"]:
		ids.append(r["id"])
	for expected in ["town", "bamboo_forest", "ruin", "camp", "mountain"]:
		assert_true(ids.has(expected), "terrain registry 应含 '%s'" % expected)


func _to_array(psa: PackedStringArray) -> Array:
	var out: Array = []
	for s in psa:
		out.append(s)
	return out
