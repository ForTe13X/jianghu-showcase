class_name WorldTileState
extends RefCounted
## 一个 world tile 的宏观状态（world_tile_lab 产出类型，WT1）。纯数据 RefCounted + 归一化 loader，不依赖
## Node/场景树（ADR-0002 #2 / CLAUDE.md #3）。字段草案 docs/phase0/…§04，权威 world_tile_lab/CONTRACT.md。
##
## 数值纪律（ADR-0002 #4，跨平台位级确定）：全整数/定点。JSON 数字均解析为 float，故 loader 经
## CoreNum.coerce_int 把整数值 float 回收为 int，小数/inf/nan 一律 fail-loud。**量纲定案（WT1）**：
## law_heat/bandit_activity/market_access = 万分比 [0,10000]（0-100% gauge，WT4 tick 衰减/恢复，超界 reject）；
## danger_tier/travel_cost/respawn_day = 离散整数（档位/成本/天数，非万分比，无上界）。resource_pools
## 是当前库存；resource_capacity 是持久化的硬上限。非空 capacity 必须与库存同键且库存不超上限；显式
## 空 capacity 是 v5 迁移留下的保守 legacy 状态，不生成资源。
##
## 归一化风格与 core（CharacterState/Stats）/combat（SkillDef）一致：未知键 / 缺必填 / 类型或范围不符一律
## push_error 返回 null（数据源自文件，release 也失败）。ID 的 tile.<namespace>.<name> 文法、tags 是否登记于
## world 域、terrain 是否属 terrain_registry 闭集、faction/poi/enc/loot 引用是否存在——都归 content linter
## （tools/check_content.py）。本 loader 只做单对象结构 + 数值归一化，不做跨文件引用与词库成员校验。
##
## 与 data/schemas/world_tile_state.schema.json 由 test_world_tile_state.gd 的 drift 门锁死一致——改字段须同改两处。
## **不含** persistent_deltas（首版；delta 策略归二期）。

const SCHEMA_VERSION: int = 2
const BASIS_POINTS_MAX: int = 10000     # 万分比上限（law_heat/bandit_activity/market_access）
const COORDS_LEN: int = 2               # 坐标恒 [x, y]

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const TILE_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name", "coords", "terrain", "tags",
	"owner_faction", "nearby_factions", "danger_tier", "law_heat", "bandit_activity",
	"market_access", "resource_pools", "resource_capacity", "visibility", "known_pois", "hidden_pois",
	"encounter_tables", "loot_tables", "travel_cost", "respawn_day",
]
const VISIBILITIES: PackedStringArray = ["unknown", "rough", "known", "insight"]

## 元素须为字符串的数组字段（tags 及各内容 ID 列表）。
const STRING_ARRAY_FIELDS: PackedStringArray = [
	"tags", "nearby_factions", "known_pois", "hidden_pois", "encounter_tables", "loot_tables",
]

## 「可选、整数、>= min、有默认」的标量字段（成员名 == 键名）：key -> [min, default]。
## 万分比字段（law_heat/bandit_activity/market_access）另有上界见 INT_FIELD_MAX。travel_cost min=1（进 tile 至少 1 成本）。
const INT_FIELDS := {
	"danger_tier": [0, 0],
	"law_heat": [0, 0], "bandit_activity": [0, 0], "market_access": [0, 0],
	"travel_cost": [1, 1], "respawn_day": [0, 0],
}
## 万分比上界（clamp-or-reject 之分：单条内容值超界 → reject，同 combat SkillDef.INT_FIELD_MAX 惯例）。
const INT_FIELD_MAX := {
	"law_heat": BASIS_POINTS_MAX, "bandit_activity": BASIS_POINTS_MAX, "market_access": BASIS_POINTS_MAX,
}

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var display_name: String = ""
var coords: Array = [0, 0]
var terrain: String = ""
var tags: Array = []
var owner_faction: Variant = null          # null 或非空 string（faction.* ID）
var nearby_factions: Array = []
var danger_tier: int = 0                    # 离散危险档位（无上界）
var law_heat: int = 0                       # 万分比 [0,10000]，执法热度
var bandit_activity: int = 0               # 万分比 [0,10000]，山贼活跃度
var market_access: int = 0                 # 万分比 [0,10000]，市场连通度
var resource_pools: Dictionary = {}        # {commodity: int>=0}，canonical 按键字母序
var resource_capacity: Dictionary = {}     # {commodity: int>=0}，非空时为库存的硬上限
var visibility: String = "unknown"
var known_pois: Array = []
var hidden_pois: Array = []
var encounter_tables: Array = []
var loot_tables: Array = []
var travel_cost: int = 1                    # 出行成本（>= 1）
var respawn_day: int = 0                    # 资源重生目标天


static func from_dict(raw: Dictionary) -> WorldTileState:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错。
	for key in raw:
		if not TILE_KEYS.has(key):
			push_error("WorldTileState.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(TILE_KEYS)])
			return null

	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or (sv as int) != SCHEMA_VERSION:
			push_error("WorldTileState.from_dict: 'schema_version' 必须是 %d，得到 %s" % [SCHEMA_VERSION, raw["schema_version"]])
			return null

	# id：必填、非空字符串（格式校验归 linter）。
	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("WorldTileState.from_dict: 'id' 必填且为非空字符串，得到 %s" % [raw_id])
		return null

	var t := WorldTileState.new()
	t.id = raw_id

	# display_name：可选字符串，默认空串（唯一允许中文的字段）。
	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("WorldTileState.from_dict: 'display_name' 必须是字符串")
			return null
		t.display_name = raw["display_name"]

	# coords：可选、默认 [0,0]、须长度 2 的非负整数数组。
	if raw.has("coords"):
		var co: Variant = _normalize_coords(raw["coords"])
		if co == null:
			return null
		t.coords = co

	# terrain：必填、非空字符串（registry 成员校验归 content linter R5，同 combat element 分工）。
	var raw_terrain: Variant = raw.get("terrain", null)
	if typeof(raw_terrain) != TYPE_STRING or (raw_terrain as String).is_empty():
		push_error("WorldTileState.from_dict: 'terrain' 必填且为非空字符串，得到 %s" % [raw_terrain])
		return null
	t.terrain = raw_terrain

	# owner_faction：可选、默认 null；null 或非空字符串。
	if not _set_nullable_string(t, raw, "owner_faction"):
		return null

	# 一批 optional int >= min 字段（INT_FIELD_MAX 声明了万分比上界的再查上界）。
	for key in INT_FIELDS:
		var spec: Array = INT_FIELDS[key]
		var v: Variant = _opt_int(raw, key, spec[0], spec[1])
		if v == null:
			return null
		if INT_FIELD_MAX.has(key) and (v as int) > int(INT_FIELD_MAX[key]):
			push_error("WorldTileState.from_dict: '%s' 必须 <= %d（万分比上界），得到 %d" % [key, int(INT_FIELD_MAX[key]), v])
			return null
		t.set(key, v)

	# resource_pools/capacity：开放词库 dict，值非负整数，canonical 按键字母序。缺 capacity
	# 是旧状态 reader 的兼容入口，规范化为显式 {}；非空时须同键且 stock <= capacity。
	if raw.has("resource_pools"):
		var rp: Variant = _normalize_resource_pools(raw["resource_pools"])
		if rp == null:
			return null
		t.resource_pools = rp
	if raw.has("resource_capacity"):
		var rc: Variant = _normalize_resource_pools(raw["resource_capacity"])
		if rc == null:
			return null
		t.resource_capacity = rc
	if not _resource_capacity_is_valid(t.resource_pools, t.resource_capacity):
		return null

	# visibility：可选枚举，默认 "unknown"。
	var vis: Variant = _opt_enum(raw, "visibility", VISIBILITIES, "unknown")
	if vis == null:
		return null
	t.visibility = vis

	# 字符串数组字段（tags + 各内容 ID 列表）：可选、默认空、元素须字符串、防御性拷贝。
	for field in STRING_ARRAY_FIELDS:
		if not raw.has(field):
			continue
		var arr: Variant = _string_array(raw[field], field)
		if arr == null:
			return null
		t.set(field, arr)

	return t


## canonical 序列化：按 TILE_KEYS 固定顺序输出全字段（含默认），供 round-trip / state_hash / 回归门消费。
func to_dict() -> Dictionary:
	return {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"coords": coords.duplicate(),
		"terrain": terrain,
		"tags": tags.duplicate(),
		"owner_faction": owner_faction,
		"nearby_factions": nearby_factions.duplicate(),
		"danger_tier": danger_tier,
		"law_heat": law_heat,
		"bandit_activity": bandit_activity,
		"market_access": market_access,
		"resource_pools": resource_pools.duplicate(),
		"resource_capacity": resource_capacity.duplicate(),
		"visibility": visibility,
		"known_pois": known_pois.duplicate(),
		"hidden_pois": hidden_pois.duplicate(),
		"encounter_tables": encounter_tables.duplicate(),
		"loot_tables": loot_tables.duplicate(),
		"travel_cost": travel_cost,
		"respawn_day": respawn_day,
	}


static func from_json_string(text: String) -> WorldTileState:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("WorldTileState.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null / false） ----------

static func _opt_int(raw: Dictionary, key: String, min_val: int, default_val: int) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = CoreNum.coerce_int(raw[key])
	if v == null:
		push_error("WorldTileState.from_dict: '%s' 必须是整数，得到 %s" % [key, raw[key]])
		return null
	if (v as int) < min_val:
		push_error("WorldTileState.from_dict: '%s' 必须 >= %d，得到 %d" % [key, min_val, v])
		return null
	return v


static func _opt_enum(raw: Dictionary, key: String, allowed: PackedStringArray, default_val: String) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = raw[key]
	if typeof(v) != TYPE_STRING or not allowed.has(v):
		push_error("WorldTileState.from_dict: '%s' 必须 ∈ %s，得到 %s" % [key, allowed, v])
		return null
	return v


static func _string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("WorldTileState.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("WorldTileState.from_dict: '%s' 元素必须是字符串，得到 %s" % [field, e])
			return null
		out.append(e)
	return out


static func _set_nullable_string(t: WorldTileState, raw: Dictionary, key: String) -> bool:
	# 缺 → 保留默认 null；null → null；非空字符串 → 存；空串/其它类型 → fail-loud。
	if not raw.has(key):
		return true
	var v: Variant = raw[key]
	if v == null:
		t.set(key, null)
		return true
	if typeof(v) == TYPE_STRING and not (v as String).is_empty():
		t.set(key, v)
		return true
	push_error("WorldTileState.from_dict: '%s' 必须是 null 或非空字符串，得到 %s" % [key, v])
	return false


## coords 归一化：长度恒 2 的 [x, y]，每元素整数 >= 0（whole-float 回收）。网格唯一/越界归 WorldGrid（WT2）。
static func _normalize_coords(value: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY or (value as Array).size() != COORDS_LEN:
		push_error("WorldTileState.from_dict: 'coords' 必须是长度 %d 的数组 [x, y]，得到 %s" % [COORDS_LEN, [value]])
		return null
	var out: Array = []
	for c in (value as Array):
		var ci: Variant = CoreNum.coerce_int(c)
		if ci == null or (ci as int) < 0:
			push_error("WorldTileState.from_dict: 'coords' 元素必须是整数 >= 0，得到 %s" % [c])
			return null
		out.append(ci)
	return out


## resource_pools 归一化：开放词库 dict，键非空字符串，值非负整数（whole-float 回收）。
## 按键字母序插入 → 输出确定性（canonical / golden 友好，同 combat StatusDef.resists 惯例）。
static func _normalize_resource_pools(value: Variant) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("WorldTileState.from_dict: 'resource_pools' 必须是对象")
		return null
	var dict := value as Dictionary
	for k in dict:
		if typeof(k) != TYPE_STRING or (k as String).is_empty():
			push_error("WorldTileState.from_dict: 'resource_pools' 键必须是非空字符串，得到 %s" % [k])
			return null
	var keys: Array = dict.keys()
	keys.sort()
	var out: Dictionary = {}
	for key in keys:
		var v: Variant = CoreNum.coerce_int(dict[key])
		if v == null or (v as int) < 0:
			push_error("WorldTileState.from_dict: 'resource_pools.%s' 必须是整数 >= 0，得到 %s" % [key, dict[key]])
			return null
		out[key] = v
	return out


static func _resource_capacity_is_valid(pools: Dictionary, capacity: Dictionary) -> bool:
	if capacity.is_empty():
		return true
	if pools.keys().size() != capacity.keys().size():
		push_error("WorldTileState.from_dict: 非空 resource_capacity 必须与 resource_pools 键完全一致")
		return false
	for commodity in pools:
		if not capacity.has(commodity):
			push_error("WorldTileState.from_dict: resource_capacity 缺少 '%s'" % [commodity])
			return false
		if int(pools[commodity]) > int(capacity[commodity]):
			push_error("WorldTileState.from_dict: resource_pools.%s 不得超过 resource_capacity.%s" % [commodity, commodity])
			return false
	return true
