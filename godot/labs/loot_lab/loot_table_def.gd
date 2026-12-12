class_name LtLootTableDef
extends RefCounted
## 一张掉表（loot_lab 产出类型，L2 第二棒）。解析 tile `loot_tables[]` 引用的 `loot.*` 掉落表。纯数据
## RefCounted + 归一化 loader，不依赖 Node/场景树（ADR-0002 #2 / CLAUDE.md #3）。字段级设计权威 =
## loot_lab/CONTRACT.md 的 LtLootTableDef 条目。
##
## 定位：砍价版支柱三「Loot/Buildcraft」的第二个数据原子——一张加权掉落表。`entries` 是加权候选池
## （L5 LtLootSystem.roll 掷 `roll_count` 次 pick_weighted）、`guaranteed` 是保底掉落（掉落三途的「保底兑换」
## 最小子集）。本 loader 只做字段承载 + 结构/数值校验；**掷骰（RNG）是 L5、持有/装备结算是 L3-L4**，本棒零 RNG。
##
## 数值纪律（ADR-0002 #4，跨平台位级确定）：全整数/定点，禁浮点/超越函数。JSON 数字均解析为 float，故
## 整数字段经 CoreNum.coerce_int 把整数值 float 回收为 int，小数/inf/nan 一律 fail-loud。量纲：entry.weight =
## 正整数（>0，与 content linter R4 同口径——loader 侧亦 reject weight≤0 保 fail-loud 一致；上界 WEIGHT_MAX 防溢出）；roll_count =
## 非负整数（0 = 只发保底）。**首版数值全为手工首拍**（provisional，正式平衡归 L8 --lootsim 实测后的调参 session）。
##
## fail-loud 纪律（同 LtItemDef/WorldTileState/CrimeDef，**reject 非 clamp**）：未知顶层键 / 缺 id / id 非串或空 /
## entry 非 dict / entry 未知键 / entry 缺 item_id·weight / item_id 非串或空 / weight 非正整数 / roll_count 负 /
## guaranteed 元素非串或空 → push_error 返回 null（数据源自文件，release 也须失败）。空 `entries` 数组合法。
##
## **不 import 任何 combat/其他 lab class_name**（CLAUDE 硬纪律，保 loot_lab→combat 零 import）：`entries[].item_id`
## →item / `guaranteed[]`→item（R2）、`id` 的 loot.<ns>.<name> 三段文法、weight>0（R4）——全归 content linter
## （tools/check_content.py）；本 loader 只做单对象结构 + 数值归一化，不做跨文件引用与格式校验。
##
## 与 data/schemas/loot_table_def.schema.json 由 test_loot_table_def.gd 的 drift 门锁死一致——改字段须同改两处。

const SCHEMA_VERSION: int = 1
## entry weight 上界（防 RngStream.pick_weighted 的 `total += w` 累加 int64 溢出——两项各 ~2^62 权重求和
## 即溢出为 INT64_MIN，破坏加权抽取；非设计限制）。loot 权重是相对值，百万级已极充裕，数千 entry 求和亦远不溢出。
const WEIGHT_MAX: int = 1_000_000

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const LOOT_KEYS: PackedStringArray = [
	"schema_version", "id", "display_name",
	"entries", "roll_count", "guaranteed",
]

## entry 的键集合（唯一权威；每个 entry 只含 item_id + weight，未知键 reject；决定 canonical 键序）。
const ENTRY_KEYS: PackedStringArray = ["item_id", "weight"]

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var display_name: String = ""                 # 可选，唯一允许中文的字段
var entries: Array = []                       # [{item_id: item.*(R2), weight: int>0(R4)}]，加权候选池（可空）
var roll_count: int = 0                        # 抽几次（>= 0；0 = 只发保底）
var guaranteed: Array = []                     # item.*（保底掉落，R2；元素非空字符串）


static func from_dict(raw: Dictionary) -> LtLootTableDef:
	# 未知键守卫：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错。
	for key in raw:
		if not LOOT_KEYS.has(key):
			push_error("LtLootTableDef.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(LOOT_KEYS)])
			return null

	if raw.has("schema_version"):
		var sv: Variant = CoreNum.coerce_int(raw["schema_version"])
		if sv == null or (sv as int) != SCHEMA_VERSION:
			push_error("LtLootTableDef.from_dict: 'schema_version' 必须是 %d，得到 %s" % [SCHEMA_VERSION, raw["schema_version"]])
			return null

	# id：必填、非空字符串（loot.<ns>.<name> 三段格式校验归 linter）。
	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("LtLootTableDef.from_dict: 'id' 必填且为非空字符串，得到 %s" % [raw_id])
		return null

	var lt := LtLootTableDef.new()
	lt.id = raw_id

	# display_name：可选字符串，默认空串（唯一允许中文的字段）。
	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("LtLootTableDef.from_dict: 'display_name' 必须是字符串")
			return null
		lt.display_name = raw["display_name"]

	# entries：可选加权池，默认空数组（空表合法）；逐 entry 归一化。
	if raw.has("entries"):
		var es: Variant = _normalize_entries(raw["entries"])
		if es == null:
			return null
		lt.entries = es

	# roll_count：可选非负整数（0 = 只发保底），默认 0。
	var rc: Variant = _opt_int(raw, "roll_count", 0, 0)
	if rc == null:
		return null
	lt.roll_count = rc

	# guaranteed：可选 item.* 数组（保底掉落），元素非空字符串、防御性拷贝。
	if raw.has("guaranteed"):
		var g: Variant = _nonempty_string_array(raw["guaranteed"], "guaranteed")
		if g == null:
			return null
		lt.guaranteed = g

	return lt


## canonical 序列化：按 LOOT_KEYS 固定顺序输出全字段（含默认），entries 内按 ENTRY_KEYS 序，供 round-trip /
## state_hash / 回归门消费。
func to_dict() -> Dictionary:
	return {
		"schema_version": schema_version,
		"id": id,
		"display_name": display_name,
		"entries": _entries_copy(),
		"roll_count": roll_count,
		"guaranteed": guaranteed.duplicate(),
	}


static func from_json_string(text: String) -> LtLootTableDef:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("LtLootTableDef.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


# ---------- 归一化助手（fail-loud：错则 push_error 返回 null） ----------

## entries 归一化：数组，每元素为 {item_id: 非空串, weight: 正整数 >0}，仅这两键（未知键 reject）。
## 按 ENTRY_KEYS 固定顺序（item_id 后 weight）重建 → canonical 输出（golden 友好）。
static func _normalize_entries(value: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("LtLootTableDef.from_dict: 'entries' 必须是数组")
		return null
	var out: Array = []
	for e in (value as Array):
		if typeof(e) != TYPE_DICTIONARY:
			push_error("LtLootTableDef.from_dict: 'entries' 元素必须是对象，得到 %s" % [e])
			return null
		var ed: Dictionary = e
		# 未知键守卫（entry 只准 item_id/weight 两键）。
		for k in ed:
			if not ENTRY_KEYS.has(k):
				push_error("LtLootTableDef.from_dict: entry 未知键 '%s'（允许：%s）" % [k, ", ".join(ENTRY_KEYS)])
				return null
		# item_id：必填、非空字符串（item.* 引用存在性归 linter R2）。
		if not ed.has("item_id"):
			push_error("LtLootTableDef.from_dict: entry 缺 'item_id'")
			return null
		var iid: Variant = ed["item_id"]
		if typeof(iid) != TYPE_STRING or (iid as String).is_empty():
			push_error("LtLootTableDef.from_dict: entry 'item_id' 必填且为非空字符串，得到 %s" % [iid])
			return null
		# weight：必填、正整数（>0，与 content linter R4 同口径；loader 侧亦 reject weight<=0 保 fail-loud 一致）。
		if not ed.has("weight"):
			push_error("LtLootTableDef.from_dict: entry 缺 'weight'")
			return null
		var w: Variant = CoreNum.coerce_int(ed["weight"])
		if w == null:
			push_error("LtLootTableDef.from_dict: entry 'weight' 必须是整数，得到 %s" % [ed["weight"]])
			return null
		if (w as int) <= 0:
			push_error("LtLootTableDef.from_dict: entry 'weight' 必须是正整数（>0，R4 一致），得到 %d" % [w])
			return null
		# 上界守卫：防 pick_weighted 的 total 累加 int64 溢出（见 WEIGHT_MAX 注释）。
		if (w as int) > WEIGHT_MAX:
			push_error("LtLootTableDef.from_dict: entry 'weight' 必须 <= %d（防 pick_weighted total 溢出），得到 %d" % [WEIGHT_MAX, w])
			return null
		out.append({"item_id": iid, "weight": w})
	return out


static func _opt_int(raw: Dictionary, key: String, min_val: int, default_val: int) -> Variant:
	if not raw.has(key):
		return default_val
	var v: Variant = CoreNum.coerce_int(raw[key])
	if v == null:
		push_error("LtLootTableDef.from_dict: '%s' 必须是整数，得到 %s" % [key, raw[key]])
		return null
	if (v as int) < min_val:
		push_error("LtLootTableDef.from_dict: '%s' 必须 >= %d，得到 %d" % [key, min_val, v])
		return null
	return v


## 非空字符串数组归一化（guaranteed）：数组，元素须非空字符串，防御性拷贝。
static func _nonempty_string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("LtLootTableDef.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for e in (value as Array):
		if typeof(e) != TYPE_STRING:
			push_error("LtLootTableDef.from_dict: '%s' 元素必须是字符串，得到 %s" % [field, e])
			return null
		if (e as String).is_empty():
			push_error("LtLootTableDef.from_dict: '%s' 元素不得为空字符串" % field)
			return null
		out.append(e)
	return out


## 按 ENTRY_KEYS 固定顺序重建每个 entry（canonical：item_id 后 weight），深拷贝供 to_dict。
func _entries_copy() -> Array:
	var out: Array = []
	for e in entries:
		out.append({"item_id": e["item_id"], "weight": e["weight"]})
	return out
