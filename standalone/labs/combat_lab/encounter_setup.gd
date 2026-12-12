class_name EncounterSetup
extends RefCounted
## 一场遭遇的完整战前定义（combat_lab 产出类型，BattleSim.resolve 的输入面）。纯数据 RefCounted +
## 归一化 loader，不依赖 Node/场景树（ADR-0002 #2 / CLAUDE.md #3）。字段草案 docs/design/COMBAT_DESIGN.md
## §6.2，权威 combat_lab/CONTRACT.md。
##
## 推演同构性前提（CONTRACT「不读 world 状态——一切输入必须在 EncounterSetup 内」）：resolve 是纯函数，
## 一场战斗的全部输入（拓扑引用 / 目标 / 单位快照 + 出手配置 / 增援波次 / 情报 / 是否可扫荡）都装在此对象里，
## 故庙算/演武场/扫荡对同一 setup + seed 必得同一 BattleReport。rng_seed 由调用方（resolve）传，不在 setup。
##
## 归一化风格同 core / SkillDef（未知键 / 缺必填 / 坏枚举/范围 / 内部引用不自洽 → push_error 返回 null，
## fail-loud）。**loader 只做单对象结构 + 内部一致性**（单位 id 去重 / 两侧存在 / 增援侧）；**跨文件引用**
## （topology_id → arena、units[].loadout_id → loadout、unit.zone ∈ arena.zones、增援 zone ∈ reinforce_zones）
## 归 content linter / C7 装配器——与 TacticalMapSpec 只查内部自洽、不查跨文件同风格。
##
## 增援波次表 = units 按 `wave` 字段分组（wave 0 = 初始在场；wave≥1 = 增援波次序，被歼灭腾位后按序放行，
## 对齐 MobModifiers.reinforce_slots_open）。增援单位的入场 zone = 其自身 `zone` 字段（须 ∈ arena.reinforce_zones，
## assembler/linter 校验）——故无需独立 unit_ids 交叉引用的波次结构。战前 buff = 单位 character.statuses（起手状态），
## 不设独立备战字段（消耗品的战中规则化使用是 T2+，见 CONTRACT 边界）。
##
## 与 data/schemas/encounter_setup.schema.json 由 test_encounter_setup.gd 的 drift 门锁死一致——改字段须同改两处。

const SCHEMA_VERSION: int = 1
const INTEL_LEVEL_MAX: int = 3            # 情报等级上限（0=一无所知 … 3=完全公开，庙算精度门控，COMBAT_DESIGN §4）
const ESCAPE_THRESHOLD_DEFAULT: int = 3   # 单位脱离阈值默认（对齐 EscapeModel.DEFAULT_ESCAPE_THRESHOLD；C8 调 escape 率的旋钮之一）

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const ENCOUNTER_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name", "topology_id", "objective",
	"doctrine", "sweep_allowed", "intel_level", "units",
]
## 单位键集合（唯一权威）。character = 内嵌 CharacterState 快照（委托 core loader 归一化）。
const UNIT_KEYS: PackedStringArray = [
	"id", "side", "zone", "cell", "character", "loadout_id",
	"roles", "qi_regen", "escape_threshold", "wave",
]
## R10-14：当前真实结算只支持击败/逃脱；已删除的占位目标必须在 loader 边界 fail-loud。
const OBJECTIVES: PackedStringArray = ["defeat", "escape"]
const SIDES: PackedStringArray = ["player", "enemy"]

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var display_name: String = ""
var topology_id: String = ""
var objective: String = "defeat"
var doctrine: String = ""                  # 敌方 GroupTacticsAI 方针（T1 占位，无闭集枚举，默认空）
var sweep_allowed: bool = false            # farm 战可扫荡；boss/剧情战不可（COMBAT_DESIGN §4）
var intel_level: int = 0                   # 庙算精度门控（0..INTEL_LEVEL_MAX）
var units: Array = []                      # Array[Dictionary]（归一化后，各含 UNIT_KEYS）


static func from_dict(raw: Dictionary) -> EncounterSetup:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错。
	for key in raw:
		if not ENCOUNTER_KEYS.has(key):
			push_error("EncounterSetup.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(ENCOUNTER_KEYS)])
			return null

	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or (sv as int) != SCHEMA_VERSION:
			push_error("EncounterSetup.from_dict: 'schema_version' 必须是 %d，得到 %s" % [SCHEMA_VERSION, raw["schema_version"]])
			return null

	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("EncounterSetup.from_dict: 'id' 必填且为非空字符串，得到 %s" % raw_id)
		return null

	var es := EncounterSetup.new()
	es.id = raw_id

	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("EncounterSetup.from_dict: 'display_name' 必须是字符串")
			return null
		es.display_name = raw["display_name"]

	var raw_topo: Variant = raw.get("topology_id", null)
	if typeof(raw_topo) != TYPE_STRING or (raw_topo as String).is_empty():
		push_error("EncounterSetup.from_dict: 'topology_id' 必填且为非空字符串，得到 %s" % raw_topo)
		return null
	es.topology_id = raw_topo

	var obj: Variant = _opt_enum(raw, "objective", OBJECTIVES, "defeat")
	if obj == null:
		return null
	es.objective = obj

	if raw.has("doctrine"):
		if typeof(raw["doctrine"]) != TYPE_STRING:
			push_error("EncounterSetup.from_dict: 'doctrine' 必须是字符串")
			return null
		es.doctrine = raw["doctrine"]

	if raw.has("sweep_allowed"):
		if typeof(raw["sweep_allowed"]) != TYPE_BOOL:
			push_error("EncounterSetup.from_dict: 'sweep_allowed' 必须是布尔，得到 %s" % raw["sweep_allowed"])
			return null
		es.sweep_allowed = raw["sweep_allowed"]

	if raw.has("intel_level"):
		var il: Variant = CoreNum.coerce_int(raw["intel_level"])
		if il == null or (il as int) < 0 or (il as int) > INTEL_LEVEL_MAX:
			push_error("EncounterSetup.from_dict: 'intel_level' 必须是整数 0..%d，得到 %s" % [INTEL_LEVEL_MAX, raw["intel_level"]])
			return null
		es.intel_level = il

	# units：必填非空。
	if not raw.has("units"):
		push_error("EncounterSetup.from_dict: 'units' 必填")
		return null
	if typeof(raw["units"]) != TYPE_ARRAY:
		push_error("EncounterSetup.from_dict: 'units' 必须是数组")
		return null
	if (raw["units"] as Array).is_empty():
		push_error("EncounterSetup.from_dict: 'units' 不能为空")
		return null

	var seen_ids: Dictionary = {}
	var has_player: bool = false
	var has_enemy: bool = false
	for raw_u in (raw["units"] as Array):
		var u: Variant = _normalize_unit(raw_u)
		if u == null:
			return null
		var uid: String = u["id"]
		if seen_ids.has(uid):
			push_error("EncounterSetup.from_dict: 单位 id '%s' 重复" % uid)
			return null
		seen_ids[uid] = true
		if u["side"] == "player":
			has_player = true
		else:
			has_enemy = true
		# 增援波次是敌方压迫机制（COMBAT_DESIGN §1）——玩家侧不排增援波次（T1 约束，schema 未冻结可后放宽）。
		if u["wave"] >= 1 and u["side"] != "enemy":
			push_error("EncounterSetup.from_dict: 单位 '%s' wave>=1（增援）须为 enemy 侧，得到 %s" % [uid, u["side"]])
			return null
		es.units.append(u)

	if not has_player:
		push_error("EncounterSetup.from_dict: 'units' 须至少一个 side=player 单位（战斗玩家侧）")
		return null
	if not has_enemy:
		push_error("EncounterSetup.from_dict: 'units' 须至少一个 side=enemy 单位（战斗敌方侧）")
		return null

	return es


## canonical 序列化：按 ENCOUNTER_KEYS 固定顺序输出全字段（含默认），供 round-trip / 回归门消费。
func to_dict() -> Dictionary:
	return {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"topology_id": topology_id,
		"objective": objective,
		"doctrine": doctrine,
		"sweep_allowed": sweep_allowed,
		"intel_level": intel_level,
		"units": _units_copy(),
	}


static func from_json_string(text: String) -> EncounterSetup:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("EncounterSetup.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


func duplicate_def() -> EncounterSetup:
	return EncounterSetup.from_dict(to_dict())


func equals(other: EncounterSetup) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()


# ---------- 单位归一化 ----------

static func _normalize_unit(raw_u: Variant) -> Variant:
	if typeof(raw_u) != TYPE_DICTIONARY:
		push_error("EncounterSetup.from_dict: 'units' 元素必须是对象，得到 %s" % raw_u)
		return null
	for k in (raw_u as Dictionary):
		if not UNIT_KEYS.has(k):
			push_error("EncounterSetup.from_dict: unit 未知键 '%s'（允许：%s）" % [k, ", ".join(UNIT_KEYS)])
			return null

	# id：本场战斗内唯一的运行时单位 id（局部 snake_case，非全局内容 ID；与 character.id 分离——
	# 同模板可上多个单位）。
	var uid: Variant = (raw_u as Dictionary).get("id", null)
	if typeof(uid) != TYPE_STRING or (uid as String).is_empty():
		push_error("EncounterSetup.from_dict: unit 'id' 必填且为非空字符串，得到 %s" % uid)
		return null

	var side: Variant = (raw_u as Dictionary).get("side", null)
	if typeof(side) != TYPE_STRING or not SIDES.has(side):
		push_error("EncounterSetup.from_dict: unit '%s' 的 'side' 必须 ∈ %s，得到 %s" % [uid, SIDES, side])
		return null

	var zone: Variant = (raw_u as Dictionary).get("zone", null)
	if typeof(zone) != TYPE_STRING or (zone as String).is_empty():
		push_error("EncounterSetup.from_dict: unit '%s' 的 'zone' 必填且为非空字符串（∈ arena 归 linter），得到 %s" % [uid, zone])
		return null

	var cell: Variant = _normalize_cell(raw_u, uid)
	if cell == null:
		return null

	# character：内嵌 CharacterState 快照（委托 core loader 归一化，其内部已 fail-loud）；存 canonical dict。
	if not (raw_u as Dictionary).has("character"):
		push_error("EncounterSetup.from_dict: unit '%s' 缺 'character'（CharacterState 快照必填）" % uid)
		return null
	if typeof(raw_u["character"]) != TYPE_DICTIONARY:
		push_error("EncounterSetup.from_dict: unit '%s' 的 'character' 必须是对象" % uid)
		return null
	var cs := CharacterState.from_dict(raw_u["character"])
	if cs == null:
		return null                                       # CharacterState.from_dict 已 push_error

	var loadout_id: Variant = (raw_u as Dictionary).get("loadout_id", null)
	if typeof(loadout_id) != TYPE_STRING or (loadout_id as String).is_empty():
		push_error("EncounterSetup.from_dict: unit '%s' 的 'loadout_id' 必填且为非空字符串（引用存在归 linter），得到 %s" % [uid, loadout_id])
		return null

	var roles: Array = []
	if (raw_u as Dictionary).has("roles"):
		var r: Variant = _string_array(raw_u["roles"], "unit '%s' 的 roles" % uid)
		if r == null:
			return null
		roles = r

	var qi_regen: Variant = _opt_int(raw_u, "qi_regen", 0, 0, uid)
	if qi_regen == null:
		return null
	var escape_threshold: Variant = _opt_int(raw_u, "escape_threshold", 1, ESCAPE_THRESHOLD_DEFAULT, uid)
	if escape_threshold == null:
		return null
	var wave: Variant = _opt_int(raw_u, "wave", 0, 0, uid)
	if wave == null:
		return null

	return {
		"id": uid,
		"side": side,
		"zone": zone,
		"cell": cell,
		"character": cs.to_dict(),
		"loadout_id": loadout_id,
		"roles": roles,
		"qi_regen": qi_regen,
		"escape_threshold": escape_threshold,
		"wave": wave,
	}


## cell：可选 [int, int]，默认 [0, 0]；JSON 整数值 float 回收为 int（跨平台整数纪律，同 TacticalMapSpec 尺寸）。
static func _normalize_cell(raw_u: Dictionary, uid: String) -> Variant:
	if not raw_u.has("cell"):
		return [0, 0]
	var c: Variant = raw_u["cell"]
	if typeof(c) != TYPE_ARRAY or (c as Array).size() != 2:
		push_error("EncounterSetup.from_dict: unit '%s' 的 'cell' 必须是 [int, int]，得到 %s" % [uid, c])
		return null
	var x: Variant = CoreNum.coerce_int(c[0])
	var y: Variant = CoreNum.coerce_int(c[1])
	if x == null or y == null:
		push_error("EncounterSetup.from_dict: unit '%s' 的 'cell' 元素必须是整数，得到 %s" % [uid, c])
		return null
	return [x, y]


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null） ----------

static func _opt_enum(raw: Dictionary, key: String, allowed: PackedStringArray, default_val: String) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = raw[key]
	if typeof(v) != TYPE_STRING or not allowed.has(v):
		push_error("EncounterSetup.from_dict: '%s' 必须 ∈ %s，得到 %s" % [key, allowed, v])
		return null
	return v


static func _opt_int(raw: Dictionary, key: String, min_val: int, default_val: int, uid: String) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = CoreNum.coerce_int(raw[key])
	if v == null:
		push_error("EncounterSetup.from_dict: unit '%s' 的 '%s' 必须是整数，得到 %s" % [uid, key, raw[key]])
		return null
	if (v as int) < min_val:
		push_error("EncounterSetup.from_dict: unit '%s' 的 '%s' 必须 >= %d，得到 %d" % [uid, key, min_val, v])
		return null
	return v


static func _string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("EncounterSetup.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("EncounterSetup.from_dict: '%s' 元素必须是字符串，得到 %s" % [field, e])
			return null
		out.append(e)
	return out


func _units_copy() -> Array:
	var out: Array = []
	for u in units:
		out.append((u as Dictionary).duplicate(true))
	return out
