class_name GameEvent
extends RefCounted
## 一条「发生了什么」的事件记录（core 共享协议）。纯数据 + 归一化 loader，不依赖 Node/场景树（ADR-0002 #2）。
## 事件是记录、不是事实源（ADR-0002 #1）：系统产出 GameEvent 描述已发生之事，reducer(S6) 读事件产出
## WorldDelta 改状态。本类只承载数据与结构不变量，不解释 payload 语义（各发出系统自负 payload 形状）。
##
## 字段：
##   type          事件类型（必填非空字符串；snake_case 枚举名文法校验归 content linter，core 只查非空）。
##   day           发生日（sim 天计数，整数 >= 0，默认 0）。
##   source_system 产出系统标识（economy/law/combat/...，可选字符串默认 ""）。
##   payload       事件负载（不透明 Dictionary，可选默认 {}；深拷贝隔离别名，core 不校验其内部形状）。

const DAY_MIN: int = 0
const DAY_DEFAULT: int = 0

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const EVENT_KEYS: PackedStringArray = [
	"type", "day", "source_system", "payload",
]

var type: String = ""
var day: int = DAY_DEFAULT
var source_system: String = ""
var payload: Dictionary = {}


## 从数据 dict 归一化构造。未知键 / type 缺失空非串 / day 非整数或负 / source_system 非串 / payload 非对象
## → push_error 返回 null（数据源自文件，release 也失败，与其它 core 数据类型同 fail-loud 风格）。
static func from_dict(raw: Dictionary) -> GameEvent:
	for key in raw:
		if not EVENT_KEYS.has(key):
			push_error("GameEvent.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(EVENT_KEYS)])
			return null

	var raw_type: Variant = raw.get("type", null)
	if typeof(raw_type) != TYPE_STRING or (raw_type as String).is_empty():
		push_error("GameEvent.from_dict: 'type' 必填且为非空字符串，得到 %s" % [raw_type])
		return null

	var e := GameEvent.new()
	e.type = raw_type

	if raw.has("day"):
		var d: Variant = CoreNum.coerce_int(raw["day"])
		if d == null:
			push_error("GameEvent.from_dict: 'day' 必须是整数，得到 %s" % [raw["day"]])
			return null
		if d < DAY_MIN:
			push_error("GameEvent.from_dict: 'day' 必须 >= %d，得到 %d" % [DAY_MIN, d])
			return null
		e.day = d

	if raw.has("source_system"):
		if typeof(raw["source_system"]) != TYPE_STRING:
			push_error("GameEvent.from_dict: 'source_system' 必须是字符串，得到 %s" % [raw["source_system"]])
			return null
		e.source_system = raw["source_system"]

	if raw.has("payload"):
		if typeof(raw["payload"]) != TYPE_DICTIONARY:
			push_error("GameEvent.from_dict: 'payload' 必须是对象，得到 %s" % [raw["payload"]])
			return null
		# 深拷贝：切断与源 dict 的别名，防外部后续改动回写进事件（payload 可含嵌套）。
		e.payload = (raw["payload"] as Dictionary).duplicate(true)

	return e


## 从 JSON 文本归一化。顶层非对象 push_error 返回 null。
static func from_json_string(text: String) -> GameEvent:
	var parsed: Variant = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		push_error("GameEvent.from_json_string: 顶层必须是 JSON 对象")
		return null
	return from_dict(parsed)


## canonical 序列化：按 EVENT_KEYS 固定顺序输出全字段（含默认）。payload 深拷贝隔离别名。
func to_dict() -> Dictionary:
	return {
		"type": type,
		"day": day,
		"source_system": source_system,
		"payload": payload.duplicate(true),
	}


func duplicate_event() -> GameEvent:
	return GameEvent.from_dict(to_dict())


func equals(other: GameEvent) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()
