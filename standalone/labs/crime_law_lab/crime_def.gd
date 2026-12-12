class_name ClCrimeDef
extends RefCounted
## 一种罪行的目录条目（crime_law_lab 产出类型，CL1 首棒）。纯数据 RefCounted + 归一化 loader，不依赖
## Node/场景树（ADR-0002 #2 / CLAUDE.md #3）。字段级设计权威 = crime_law_lab/CONTRACT.md 的 CrimeDef 条目。
##
## 定位：砍价版支柱二「简化犯罪追捕」的第一个 core 数据原子——让 world_tile_lab 的 law_heat「有入口」。
## 每种罪行携带三条即时贡献量 + law 域 tags：犯此罪给玩家 wanted_points 加 wanted_delta、对所在 tile
## law_heat 加 law_heat_delta、给基础悬赏加 bounty_delta（消费方 = CL3 CrimeLedger.commit，本类只是定义）。
##
## 数值纪律（ADR-0002 #4，跨平台位级确定）：全整数/定点，禁浮点/超越函数。JSON 数字均解析为 float，故
## 整数字段经 CoreNum.coerce_int 把整数值 float 回收为 int，小数/inf/nan 一律 fail-loud。**量纲定案（CL1，
## 同 WorldTileState WT1）**：law_heat_delta = 万分比 [0,10000]（与 WT law_heat 同量纲，超界 **reject** 非
## clamp）；wanted_delta/bounty_delta = 非负整数（档位贡献 / 绝对悬赏量，无上界）。**首版数值全为手工首拍**
## （按严重度递增，provisional——同 WT law_heat 500→100 的 WT6b 调参先例，正式平衡归 CL6 --crimesim 实测后）。
##
## 归一化风格同 WorldTileState/StatusDef（未知键 / 缺必填 / 类型或范围不符 / law_heat_delta 超界一律 push_error
## 返回 null，数据源自文件、release 也失败）。ID 的 crime.<name> 两段文法（crime 属 namespace 可省白名单，
## ids_and_tags §1）、tags 是否登记于 **law 域**——都归 content linter（tools/check_content.py，R1/R3）。本 loader
## 只做单对象结构 + 数值归一化，不做跨文件引用与词库成员校验。
##
## 与 data/schemas/crime_def.schema.json 由 test_crime_def.gd 的 drift 门锁死一致——改字段须同改两处。

const SCHEMA_VERSION: int = 1
const BASIS_POINTS_MAX: int = 10000     # 万分比上限（law_heat_delta，与 WT law_heat 同量纲）

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const CRIME_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name",
	"wanted_delta", "law_heat_delta", "bounty_delta", "tags",
]

## 「可选、整数、>= min、有默认」的标量字段（成员名 == 键名）：key -> [min, default]。
## law_heat_delta 另有万分比上界见 INT_FIELD_MAX；wanted_delta/bounty_delta 非负无上界（档位/绝对量）。
const INT_FIELDS := {
	"wanted_delta": [0, 0],
	"law_heat_delta": [0, 0],
	"bounty_delta": [0, 0],
}
## 万分比上界（clamp-or-reject 之分：单条内容值超界 → reject，同 WorldTileState.INT_FIELD_MAX / combat SkillDef 惯例）。
const INT_FIELD_MAX := {
	"law_heat_delta": BASIS_POINTS_MAX,
}
## 元素须为字符串的数组字段。
const STRING_ARRAY_FIELDS: PackedStringArray = ["tags"]

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var display_name: String = ""                # 可选，唯一允许中文的字段
var wanted_delta: int = 0                     # 罪行维度贡献：加到玩家 wanted.wanted_points 的点数（>= 0，无上界）
var law_heat_delta: int = 0                   # 热度维度贡献：加到所在 tile law_heat 的即时量（万分比 [0,10000]）
var bounty_delta: int = 0                     # 基础悬赏贡献额（绝对量，非万分比，>= 0，无上界）
var tags: Array = []                          # law 域 tag（theft/assault/…；R3 校验，防御性拷贝）


static func from_dict(raw: Dictionary) -> ClCrimeDef:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错。
	for key in raw:
		if not CRIME_KEYS.has(key):
			push_error("ClCrimeDef.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(CRIME_KEYS)])
			return null

	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or (sv as int) != SCHEMA_VERSION:
			push_error("ClCrimeDef.from_dict: 'schema_version' 必须是 %d，得到 %s" % [SCHEMA_VERSION, raw["schema_version"]])
			return null

	# id：必填、非空字符串（crime.<name> 格式校验归 linter）。
	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("ClCrimeDef.from_dict: 'id' 必填且为非空字符串，得到 %s" % [raw_id])
		return null

	var c := ClCrimeDef.new()
	c.id = raw_id

	# display_name：可选字符串，默认空串（唯一允许中文的字段）。
	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("ClCrimeDef.from_dict: 'display_name' 必须是字符串")
			return null
		c.display_name = raw["display_name"]

	# 一批 optional int >= min 字段（INT_FIELD_MAX 声明了万分比上界的再查上界）。
	for key in INT_FIELDS:
		var spec: Array = INT_FIELDS[key]
		var v: Variant = _opt_int(raw, key, spec[0], spec[1])
		if v == null:
			return null
		if INT_FIELD_MAX.has(key) and (v as int) > int(INT_FIELD_MAX[key]):
			push_error("ClCrimeDef.from_dict: '%s' 必须 <= %d（万分比上界，超界 reject 非 clamp），得到 %d" % [key, int(INT_FIELD_MAX[key]), v])
			return null
		c.set(key, v)

	# 字符串数组字段（tags）：可选、默认空、元素须字符串、防御性拷贝。
	for field in STRING_ARRAY_FIELDS:
		if not raw.has(field):
			continue
		var arr: Variant = _string_array(raw[field], field)
		if arr == null:
			return null
		c.set(field, arr)

	return c


## canonical 序列化：按 CRIME_KEYS 固定顺序输出全字段（含默认），供 round-trip / state_hash / 回归门消费。
func to_dict() -> Dictionary:
	return {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"wanted_delta": wanted_delta,
		"law_heat_delta": law_heat_delta,
		"bounty_delta": bounty_delta,
		"tags": tags.duplicate(),
	}


static func from_json_string(text: String) -> ClCrimeDef:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("ClCrimeDef.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null） ----------

static func _opt_int(raw: Dictionary, key: String, min_val: int, default_val: int) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = CoreNum.coerce_int(raw[key])
	if v == null:
		push_error("ClCrimeDef.from_dict: '%s' 必须是整数，得到 %s" % [key, raw[key]])
		return null
	if (v as int) < min_val:
		push_error("ClCrimeDef.from_dict: '%s' 必须 >= %d，得到 %d" % [key, min_val, v])
		return null
	return v


static func _string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("ClCrimeDef.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("ClCrimeDef.from_dict: '%s' 元素必须是字符串，得到 %s" % [field, e])
			return null
		out.append(e)
	return out
