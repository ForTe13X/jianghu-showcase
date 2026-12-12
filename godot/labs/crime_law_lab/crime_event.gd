class_name ClCrimeEvent
extends RefCounted
## 一条运行时罪案记录（crime_law_lab 产出类型，CL3 第三棒）。纯数据 RefCounted + fail-loud 归一化 loader，
## 不依赖 Node/场景树（ADR-0002 #2 / CLAUDE.md #3）。字段级设计权威 = crime_law_lab/CONTRACT.md 的
## CrimeEvent 条目。
##
## 定位：「发生了什么」的记录，**非事实源**（ADR-0002 #1，同 core GameEvent 定位）——`ClCrimeLedger.commit`
## 读之产 WorldDelta，由调用方经 `Reducer.apply` 落账。CrimeEvent 只承载一次罪案的固定字段，不解释后续
## 结算语义（结算算术在 CrimeLedger）。
##
## **独立类型 vs 复用 core GameEvent（CL3 复核拍板 = 独立类型 ClCrimeEvent）**：CONTRACT 标注「CrimeEvent
## 也可建模为 GameEvent（type:"crime_committed"+payload），CL3 落地复核；若无独立字段刚需退回复用」。复核
## 结论 = **独立类型**，理由（同 WT7-design `enc.*` vs `encounter.*` 的结构不匹配论证）：
##   1) 6 个域专有 typed 字段（instance_id/crime_id/tile_id/witnessed/victim_faction/wanted_delta），仅 `day`
##      与 GameEvent 重叠——GameEvent 是「小 typed 信封（type+day+source_system）裹**不透明** payload」的设计，
##      而 CrimeEvent 是**通体 typed**、无不透明扩展位：把整条记录塞进 opaque payload 恰好架空 GameEvent
##      type+payload 的设计意图（payload 本为容纳「各系统各异的不透明负载」，非「整条同构 typed 记录」）。
##   2) commit 消费 crime_id/tile_id/instance_id/day/victim_faction 作 typed 已校验输入产 delta。独立 loader
##      在此**一次**归一化（fail-loud + coerce_int）→ commit 信任其入参；若走 opaque payload，则 core 明言
##      「不校验 payload 内部形状」，commit 须在**每个调用点**自行 coerce_int/typecheck 每字段 = 更多代码、
##      重复散落——正是 CONTRACT「独立 loader 比 opaque payload 的 int 归一化更省事」的落地反证。
##   3) instance_id（crime#NNNNNN）是进 `wanted.crimes` 台账的**一等身份**，非 opaque 负载数据。
## 故设独立类型 + schema + drift 门（同 CrimeDef/WorldTileState 惯例）。**无 content 集**（运行时记录非
## data/ 下内容 def，不进 check_content CONTENT_SETS；schema 仅作 drift 门权威 + fixture 参照）。
##
## **数值/格式纪律（ADR-0002 #4）**：全整数（day/wanted_delta 经 CoreNum.coerce_int 回收 whole-float，
## 小数/inf/nan fail-loud）；零 RNG。**ID 格式门（codex cycle#3 Finding 3 加固）**：运行时记录无 content
## linter，故格式校验只能落本 loader（同 CrimeDef.id 格式归 linter 的分工——但运行时实例无 linter）。本
## loader 经 `ClIdFormat` 强制 **instance_id ~ `crime#NNNNNN`** · **crime_id ∈ `crime.*` 类别** · **tile_id ∈
## `tile.*` 类别** · **victim_faction（非 null 时）∈ `faction.*` 类别**——不合格即 push_error 返回 null。存在性
## 仍归 CrimeLedger 做**引用校验**（∈ crime_defs / ∈ state.world.tiles，比格式更强）——格式在边界 loader、
## 存在性在结算层，二者分工。

const SCHEMA_VERSION: int = 1
const DAY_MIN: int = 0

## 默认受害势力（step 3 heat_by_faction 落点）——victim_faction 缺省/为 null 时的记仇势力。砍价版仅六扇门
## （CONTRACT「势力记仇 = wanted.heat_by_faction map（砍价版仅 faction.six_doors）」）。CrimeLedger 消费。
const DEFAULT_VICTIM_FACTION: String = "faction.six_doors"

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫 + schema drift 门）。
const EVENT_KEYS: PackedStringArray = [
	"instance_id", "crime_id", "tile_id",
	"day", "witnessed", "victim_faction", "wanted_delta",
]

## 必填非空字符串字段（结构校验，格式/引用归产出方与 CrimeLedger）。
const REQUIRED_STRING_FIELDS: PackedStringArray = ["instance_id", "crime_id", "tile_id"]

## 「可选、整数、>= min、有默认」标量字段（成员名 == 键名）：key -> [min, default]。
const INT_FIELDS := {
	"day": [DAY_MIN, 0],
	"wanted_delta": [0, 0],
}

var instance_id: String = ""                  # 运行时实例 ID（crime#NNNNNN，ids_and_tags §1；loader 只查非空）
var crime_id: String = ""                     # crime.* → CrimeDef（存在性由 CrimeLedger R2 校验）
var tile_id: String = ""                      # tile.* → WorldTileState（存在性由 CrimeLedger R2 校验）
var day: int = 0                              # 发生日（sim 天计数，>= 0）
var witnessed: bool = false                   # proof/witness 最小占位（完整 proof_strength 归二期）
var victim_faction: Variant = null            # 受害势力（faction.* 非空串 或 null；null → CrimeLedger 用 DEFAULT_VICTIM_FACTION）
var wanted_delta: int = 0                     # 本次实际加点快照（供台账/回放核对；commit 不消费，见下）


static func from_dict(raw: Dictionary) -> ClCrimeEvent:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典 bug），必须报错。
	for key in raw:
		if not EVENT_KEYS.has(key):
			push_error("ClCrimeEvent.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(EVENT_KEYS)])
			return null

	# 注：schema_version 不进 EVENT_KEYS（运行时记录，版本轴归 schema 文件本身）——若误传则上面未知键守卫已挡。

	var e := ClCrimeEvent.new()

	# 必填非空字符串（instance_id / crime_id / tile_id）。
	for key in REQUIRED_STRING_FIELDS:
		var v: Variant = raw.get(key, null)
		if typeof(v) != TYPE_STRING or (v as String).is_empty():
			push_error("ClCrimeEvent.from_dict: '%s' 必填且为非空字符串，得到 %s" % [key, v])
			return null
		e.set(key, v)

	# ID 格式门（Finding 3）：运行时记录无 content linter，格式校验只能落 loader（存在性归 CrimeLedger 查表）。
	if not ClIdFormat.is_crime_instance_id(e.instance_id):
		push_error("ClCrimeEvent.from_dict: 'instance_id' 必须匹配 crime#NNNNNN（crime# + 6 位数字），得到 %s" % [e.instance_id])
		return null
	if not ClIdFormat.is_in_category(e.crime_id, "crime"):
		push_error("ClCrimeEvent.from_dict: 'crime_id' 必须是 crime.* 类别，得到 %s" % [e.crime_id])
		return null
	if not ClIdFormat.is_in_category(e.tile_id, "tile"):
		push_error("ClCrimeEvent.from_dict: 'tile_id' 必须是 tile.* 类别，得到 %s" % [e.tile_id])
		return null

	# 一批 optional int >= min 字段（day / wanted_delta）。
	for key in INT_FIELDS:
		var spec: Array = INT_FIELDS[key]
		var iv: Variant = _opt_int(raw, key, spec[0], spec[1])
		if iv == null:
			return null
		e.set(key, iv)

	# witnessed：可选布尔默认 false（strict TYPE_BOOL——coerce_int 拒 bool，避 true 被静默当 1）。
	if raw.has("witnessed"):
		if typeof(raw["witnessed"]) != TYPE_BOOL:
			push_error("ClCrimeEvent.from_dict: 'witnessed' 必须是布尔，得到 %s" % [raw["witnessed"]])
			return null
		e.witnessed = raw["witnessed"]

	# victim_faction：可选，null 或非空 faction.* 字符串，默认 null（缺省 → CrimeLedger 用 DEFAULT_VICTIM_FACTION）。
	if raw.has("victim_faction"):
		var vf: Variant = raw["victim_faction"]
		if vf != null:
			if typeof(vf) != TYPE_STRING or (vf as String).is_empty():
				push_error("ClCrimeEvent.from_dict: 'victim_faction' 必须是非空字符串或 null，得到 %s" % [vf])
				return null
			# 格式门（Finding 3）：非 null 时须 faction.* 类别。
			if not ClIdFormat.is_in_category(vf, "faction"):
				push_error("ClCrimeEvent.from_dict: 'victim_faction' 必须是 faction.* 类别或 null，得到 %s" % [vf])
				return null
			e.victim_faction = vf

	return e


## canonical 序列化：按 EVENT_KEYS 固定顺序输出全字段（含默认）。供 round-trip / fixture / 回放消费。
func to_dict() -> Dictionary:
	return {
		"instance_id": instance_id,
		"crime_id": crime_id,
		"tile_id": tile_id,
		"day": day,
		"witnessed": witnessed,
		"victim_faction": victim_faction,
		"wanted_delta": wanted_delta,
	}


static func from_json_string(text: String) -> ClCrimeEvent:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("ClCrimeEvent.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


func duplicate_event() -> ClCrimeEvent:
	return ClCrimeEvent.from_dict(to_dict())


func equals(other: ClCrimeEvent) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()


## victim_faction 缺省/null → DEFAULT_VICTIM_FACTION，否则取其值。CrimeLedger step 3 记仇势力键的唯一取法。
func effective_victim_faction() -> String:
	if victim_faction == null:
		return DEFAULT_VICTIM_FACTION
	return String(victim_faction)


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null） ----------

static func _opt_int(raw: Dictionary, key: String, min_val: int, default_val: int) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = CoreNum.coerce_int(raw[key])
	if v == null:
		push_error("ClCrimeEvent.from_dict: '%s' 必须是整数，得到 %s" % [key, raw[key]])
		return null
	if (v as int) < min_val:
		push_error("ClCrimeEvent.from_dict: '%s' 必须 >= %d，得到 %d" % [key, min_val, v])
		return null
	return v
