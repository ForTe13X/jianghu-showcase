class_name WorldDelta
extends RefCounted
## 一条「如何改变状态」的意向（core 共享协议）。纯数据 + 归一化 loader，不依赖 Node/场景树（ADR-0002 #2）。
## reducer(S6) 是唯一执行 delta 改 canonical GameState 的地方（ADR-0002 #1）；本类只承载数据、校验
## target_path 的结构合法性、校验 op 枚举与 value 的 determinism-safe 类型。op×value 的语义相容
## （如 add 仅作用于数值字段、append 仅作用于数组字段、target_path 指向的字段是否存在）由 reducer 校验。
##
## 字段：
##   target_path   目标路径（见下「target_path 分隔符定案」；必填、结构合法）。
##   op            操作枚举，取自 OPS（set/add/mul/append/remove）；越界报错。
##   value         操作值，determinism-safe 标量：int（whole-number float 回收）/ string / bool；
##                 小数/inf/nan/数组/对象/null 非法（ADR-0002 #4：数值路径不许浮点）。
##   source_system 产出系统标识（可选字符串默认 ""）。
##   reason        人读注释/审计（可选字符串默认 ""）。
##
## ── target_path 分隔符定案（S5；唯一权威见 core_lab/CONTRACT + data/schemas/world_delta.schema.json）──
##   路径 = 以 '.' 分隔的「段（key）」序列，逐段导航嵌套状态。难点：内容 ID 形如 category.namespace.name
##   自身含 '.'，与段分隔符歧义。定案：
##     · 普通段：字段/键名，**不含 '.' 也不含 '/'**。          例：markets  stock_index  food
##     · 含点段：内容 ID（含 '.'）**整段用 '/' 包裹**：/market.qinghe_town/，包裹内 '.' 为字面量。
##       包裹体须非空、不含 '/'、且**必须含 '.'**（无点 token 一律用普通段，杜绝 food 与 /food/ 两写歧义）。
##   于是每个逻辑路径有**唯一拼写**（canonical 双射：key 含点⇔包裹）——护 state_hash(S6)/golden replay。
##   例：markets./market.qinghe_town/.stock_index.food  →  ["markets","market.qinghe_town","stock_index","food"]
##   备选「反斜杠转义 \.」经权衡舍弃：转义与包裹并存会产生同物两写，破坏 canonical 双射。
##   core 不绑 ID 内部文法：包裹体只查「非空 + 无 '/' + 含 '.'」，ID 的 snake_case/三段式文法归 content linter。

const OPS: PackedStringArray = ["set", "add", "mul", "append", "remove"]

const SEP: String = "."
const WRAP: String = "/"

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const DELTA_KEYS: PackedStringArray = [
	"target_path", "op", "value", "source_system", "reason",
]

var target_path: String = ""
var op: String = ""
var value: Variant = null
var source_system: String = ""
var reason: String = ""


## 从数据 dict 归一化构造。未知键 / target_path 缺失空非串或结构非法 / op 越界 / value 缺失或非 determinism-safe
## 标量 / source_system|reason 非串 → push_error 返回 null（fail-loud，数据源自文件）。
static func from_dict(raw: Dictionary) -> WorldDelta:
	for key in raw:
		if not DELTA_KEYS.has(key):
			push_error("WorldDelta.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(DELTA_KEYS)])
			return null

	var raw_path: Variant = raw.get("target_path", null)
	if typeof(raw_path) != TYPE_STRING or (raw_path as String).is_empty():
		push_error("WorldDelta.from_dict: 'target_path' 必填且为非空字符串，得到 %s" % [raw_path])
		return null
	# 结构校验（parse 内部已 push_error 具体畸形原因）。
	if parse_target_path(raw_path) == null:
		return null

	var raw_op: Variant = raw.get("op", null)
	if typeof(raw_op) != TYPE_STRING or not OPS.has(raw_op):
		push_error("WorldDelta.from_dict: 'op' 必须是 %s 之一，得到 %s" % [", ".join(OPS), raw_op])
		return null

	if not raw.has("value"):
		push_error("WorldDelta.from_dict: 'value' 必填")
		return null
	var norm_val: Variant = _normalize_value(raw["value"])
	if typeof(norm_val) == TYPE_NIL:  # 合法值恒非 null（int/string/bool），故 null 作非法哨兵无歧义
		return null

	var d := WorldDelta.new()
	d.target_path = raw_path
	d.op = raw_op
	d.value = norm_val

	if raw.has("source_system"):
		if typeof(raw["source_system"]) != TYPE_STRING:
			push_error("WorldDelta.from_dict: 'source_system' 必须是字符串，得到 %s" % [raw["source_system"]])
			return null
		d.source_system = raw["source_system"]

	if raw.has("reason"):
		if typeof(raw["reason"]) != TYPE_STRING:
			push_error("WorldDelta.from_dict: 'reason' 必须是字符串，得到 %s" % [raw["reason"]])
			return null
		d.reason = raw["reason"]

	return d


## value 归一化：string/bool 原样接受；int 或 whole-number float → int；其余（小数/inf/nan/数组/对象/null）
## push_error 返回 null(非法)。合法值恒为 int/string/bool（永不 null），故调用方以 null 作非法哨兵无歧义。
static func _normalize_value(v: Variant) -> Variant:
	var t := typeof(v)
	if t == TYPE_STRING or t == TYPE_BOOL:
		return v
	var iv: Variant = CoreNum.coerce_int(v)
	if typeof(iv) != TYPE_NIL:
		return iv
	push_error("WorldDelta.from_dict: 'value' 必须是 int/string/bool（小数/inf/nan/数组/对象/null 非法），得到 %s" % [v])
	return null


## 从 JSON 文本归一化。顶层非对象 push_error 返回 null。
static func from_json_string(text: String) -> WorldDelta:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("WorldDelta.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


## canonical 序列化：按 DELTA_KEYS 固定顺序输出全字段（含默认）。value 为标量（int/string/bool），无需拷贝。
func to_dict() -> Dictionary:
	return {
		"target_path": target_path,
		"op": op,
		"value": value,
		"source_system": source_system,
		"reason": reason,
	}


## 返回本 delta 的 target_path 解析出的 key 列表（Array[String]）。target_path 已在构造时校验，此处重解析。
func path_segments() -> Variant:
	return parse_target_path(target_path)


func duplicate_delta() -> WorldDelta:
	return WorldDelta.from_dict(to_dict())


func equals(other: WorldDelta) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()


## 解析并校验 target_path 结构，返回 key 列表 Array[String]（含点段的 '.' 保留为 key 内字面量），
## 非法则 push_error 返回 null。见文件头「target_path 分隔符定案」。纯结构校验，不校验 ID 内部文法。
static func parse_target_path(path: String) -> Variant:
	if typeof(path) != TYPE_STRING or (path as String).is_empty():
		push_error("WorldDelta.parse_target_path: 路径须为非空字符串，得到 %s" % [path])
		return null
	var keys: Array = []
	var i := 0
	var n := path.length()
	while true:
		var res: Variant = _parse_one_key(path, i)  # [key_string, next_i] 或 null
		if res == null:
			return null
		keys.append(res[0])
		i = res[1]
		if i == n:
			break
		if path[i] != SEP:
			push_error("WorldDelta.parse_target_path: 段间须以 '%s' 分隔，位置 %d 得 '%s'（'%s'）" % [SEP, i, path[i], path])
			return null
		i += 1
		if i == n:
			push_error("WorldDelta.parse_target_path: 路径不得以 '%s' 结尾（'%s'）" % [SEP, path])
			return null
	return keys


## 从下标 i 解析一个段，返回 [key_string, next_i] 或 null（push_error 具体原因）。
static func _parse_one_key(path: String, i: int) -> Variant:
	var n := path.length()
	if path[i] == WRAP:
		# 含点段：/body/。find 停在首个 '/'，故 body 天然不含 '/'。
		var j := path.find(WRAP, i + 1)
		if j == -1:
			push_error("WorldDelta.parse_target_path: '%s' 包裹未闭合（'%s'）" % [WRAP, path])
			return null
		var body := path.substr(i + 1, j - i - 1)
		if body.is_empty():
			push_error("WorldDelta.parse_target_path: 空 ID 包裹（'%s'）" % path)
			return null
		if body.find(SEP) == -1:
			push_error("WorldDelta.parse_target_path: 无 '%s' 的段 '%s' 不应包裹，改用普通段（'%s'）" % [SEP, body, path])
			return null
		return [body, j + 1]
	# 普通段：读到 '.' 或 '/' 或串尾。
	var start := i
	while i < n and path[i] != SEP and path[i] != WRAP:
		i += 1
	var key := path.substr(start, i - start)
	if key.is_empty():
		push_error("WorldDelta.parse_target_path: 空路径段（前导/连续 '%s'）（'%s'）" % [SEP, path])
		return null
	if i < n and path[i] == WRAP:
		push_error("WorldDelta.parse_target_path: 普通段 '%s' 含 '%s'（含点 ID 须整段包裹）（'%s'）" % [key, WRAP, path])
		return null
	return [key, i]


## 由 key 列表构造 canonical target_path（与 parse_target_path 互逆）：含 '.' 的 key 自动包裹，无点的用普通段。
## reducer/系统应经此构造路径，勿手工拼接（避免产出非 canonical 拼写）。非法 key（非串/空/含 '/'）→
## push_error 返回 ""（空串非合法路径，作失败标记）。
static func join_segments(keys: Array) -> String:
	var parts: PackedStringArray = []
	for key in keys:
		if typeof(key) != TYPE_STRING or (key as String).is_empty():
			push_error("WorldDelta.join_segments: key 须为非空字符串，得到 %s" % [key])
			return ""
		var k: String = key
		if k.find(WRAP) != -1:
			push_error("WorldDelta.join_segments: key '%s' 不得含 '%s'" % [k, WRAP])
			return ""
		if k.find(SEP) != -1:
			parts.append(WRAP + k + WRAP)  # 含点 → 包裹
		else:
			parts.append(k)  # 无点 → 普通段（不包裹，确保与 parse 严格互逆）
	return SEP.join(parts)
