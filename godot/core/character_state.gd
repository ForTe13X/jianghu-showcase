class_name CharacterState
extends RefCounted
## 一个角色的完整可序列化状态（core 共享协议）。纯数据 + 归一化 loader，不依赖 Node/场景树（ADR-0002 #2）。
## 字段见 core_lab/CONTRACT.md。ID/tag/枚举 = 英文 snake_case，中文只进 display_name（CLAUDE.md #4）。
##
## from_dict 归一化：id 必填非空字符串；其余缺字段填默认（空串 / 空数组 / 全默认 Stats）；类型不符一律
## push_error 返回 null（数据源自文件，release 可达，与 Stats 同风格）。ID 的 category.namespace.name
## 格式校验归 content linter（tools/），不在此——core 不绑 ID 文法。
## statuses[] 自 S4 起类型化为 StatusEffect（委托其 from_dict int 归一化）——消除 S3 的 JSON round-trip
## int→float 漂移；叠层/到期规则仍由 reducer 处理，本类只承载类型化后的数据。

## 元素必须为字符串的数组字段（skills/equipped_items/traits/tags 都是内容 ID 列表）。
const STRING_ARRAY_FIELDS: PackedStringArray = [
	"skills", "equipped_items", "traits", "tags",
]

var id: String = ""
var display_name: String = ""
var stats: Stats = null
var skills: Array = []
var equipped_items: Array = []
var traits: Array = []
var statuses: Array = []
var tags: Array = []


static func from_dict(raw: Dictionary) -> CharacterState:
	var c := CharacterState.new()

	# id：必填、非空字符串（格式校验归 linter）。
	var raw_id: Variant = raw.get("id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("CharacterState.from_dict: 'id' 必填且为非空字符串，得到 %s" % raw_id)
		return null
	c.id = raw_id

	# display_name：可选字符串，默认空串（唯一允许中文的字段）。
	if raw.has("display_name"):
		if typeof(raw["display_name"]) != TYPE_STRING:
			push_error("CharacterState.from_dict: 'display_name' 必须是字符串")
			return null
		c.display_name = raw["display_name"]

	# stats：可选，缺则全默认；委托 Stats 归一化（其内部已 push_error）。
	var raw_stats: Variant = raw.get("stats", {})
	if typeof(raw_stats) != TYPE_DICTIONARY:
		push_error("CharacterState.from_dict: 'stats' 必须是对象")
		return null
	var st := Stats.from_dict(raw_stats)
	if st == null:
		return null
	c.stats = st

	# 四个 string-array 字段：可选、默认空、元素须字符串、做防御性拷贝（切断与源 dict 的别名）。
	for field in STRING_ARRAY_FIELDS:
		if not raw.has(field):
			continue
		var arr: Variant = _normalize_string_array(raw[field], field)
		if arr == null:
			return null
		c.set(field, arr)

	# statuses：可选、默认空。S4 起类型化——每个元素委托 StatusEffect.from_dict 归一化（其内部已 push_error）。
	if raw.has("statuses"):
		if typeof(raw["statuses"]) != TYPE_ARRAY:
			push_error("CharacterState.from_dict: 'statuses' 必须是数组")
			return null
		var norm_statuses: Array = []
		for s in (raw["statuses"] as Array):
			if typeof(s) != TYPE_DICTIONARY:
				push_error("CharacterState.from_dict: 'statuses' 元素必须是对象，得到 %s" % s)
				return null
			var eff := StatusEffect.from_dict(s)
			if eff == null:
				return null
			norm_statuses.append(eff)
		c.statuses = norm_statuses

	return c


## canonical 序列化：字段全出（含默认），供 round-trip 与 state_hash（S6）消费。
func to_dict() -> Dictionary:
	return {
		"id": id,
		"display_name": display_name,
		"stats": stats.to_dict() if stats != null else Stats.new().to_dict(),
		"skills": skills.duplicate(),
		"equipped_items": equipped_items.duplicate(),
		"traits": traits.duplicate(),
		"statuses": _statuses_to_dicts(),
		"tags": tags.duplicate(),
	}


## statuses 是 StatusEffect 列表；序列化为其 canonical dict 列表（S6 state_hash 消费）。
func _statuses_to_dicts() -> Array:
	var out: Array = []
	for s in statuses:
		out.append((s as StatusEffect).to_dict())
	return out


## 从 JSON 文本归一化。顶层非对象 push_error 返回 null。
static func from_json_string(text: String) -> CharacterState:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("CharacterState.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


static func _normalize_string_array(value: Variant, field: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("CharacterState.from_dict: '%s' 必须是数组" % field)
		return null
	var out: Array = []
	for e in value:
		if typeof(e) != TYPE_STRING:
			push_error("CharacterState.from_dict: '%s' 元素必须是字符串，得到 %s" % [field, e])
			return null
		out.append(e)
	return out
