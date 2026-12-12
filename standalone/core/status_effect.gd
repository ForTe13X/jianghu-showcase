class_name StatusEffect
extends RefCounted
## 一个施加在角色身上的状态效果（core 共享协议）。纯数据 + 归一化 loader，不依赖 Node/场景树（ADR-0002 #2）。
## 叠层/到期规则由 reducer 统一处理（S6）——本类型只承载数据与结构不变量，不实现 tick/expire 逻辑。
## 数值全整数（ADR-0002 #4，跨平台位级确定）：stacks/duration 为 int；whole-number float（JSON 数字均解析为
## float）强制回收为 int，小数/inf/nan/字符串一律 push_error 返回 null（与 Stats 同 fail-loud 风格，数据源自文件）。
##
## 字段：
##   status_id 必填非空字符串（status.* 内容 ID；category.namespace.name 文法校验归 content linter，core 只查非空）。
##   stacks    叠层数，整数 >= 1，默认 1。
##   duration  剩余持续（回合/天，语义由 reducer 定），整数 >= 1；或 DURATION_PERMANENT(-1) 表示永久不到期。
##             0 及其它负数非法——存活中的状态必然 >=1 或永久；到期即清除是 reducer 的事，不作为静止合法态。
##   source    施加来源（skill.* / npc.* / 系统标识），可选字符串默认 ""。

const DURATION_PERMANENT: int = -1
const STACKS_MIN: int = 1
const STACKS_DEFAULT: int = 1
const DURATION_DEFAULT: int = DURATION_PERMANENT

## 字段键集合（唯一权威，顺序固定；决定 to_dict canonical 顺序 + 未知键守卫）。
const STATUS_KEYS: PackedStringArray = [
	"status_id", "stacks", "duration", "source",
]

var status_id: String = ""
var stacks: int = STACKS_DEFAULT
var duration: int = DURATION_DEFAULT
var source: String = ""


## 从数据 dict 归一化构造。未知键 / status_id 缺失或非非空字符串 / stacks|duration 非整数或越界 → push_error 返回 null。
static func from_dict(raw: Dictionary) -> StatusEffect:
	# 先扫未知键：拼错的键若被静默忽略会退化为默认值（经典内容 bug），必须报错（与 Stats 同）。
	for key in raw:
		if not STATUS_KEYS.has(key):
			push_error("StatusEffect.from_dict: 未知键 '%s'（允许：%s）" % [key, ", ".join(STATUS_KEYS)])
			return null

	var raw_id: Variant = raw.get("status_id", null)
	if typeof(raw_id) != TYPE_STRING or (raw_id as String).is_empty():
		push_error("StatusEffect.from_dict: 'status_id' 必填且为非空字符串，得到 %s" % raw_id)
		return null

	var e := StatusEffect.new()
	e.status_id = raw_id

	if raw.has("stacks"):
		var st: Variant = CoreNum.coerce_int(raw["stacks"])
		if st == null:
			push_error("StatusEffect.from_dict: 'stacks' 必须是整数，得到 %s" % raw["stacks"])
			return null
		if st < STACKS_MIN:
			push_error("StatusEffect.from_dict: 'stacks' 必须 >= %d，得到 %d" % [STACKS_MIN, st])
			return null
		e.stacks = st

	if raw.has("duration"):
		var du: Variant = CoreNum.coerce_int(raw["duration"])
		if du == null:
			push_error("StatusEffect.from_dict: 'duration' 必须是整数，得到 %s" % raw["duration"])
			return null
		if du != DURATION_PERMANENT and du < 1:
			push_error("StatusEffect.from_dict: 'duration' 必须 >= 1 或 == %d(永久)，得到 %d" % [DURATION_PERMANENT, du])
			return null
		e.duration = du

	if raw.has("source"):
		if typeof(raw["source"]) != TYPE_STRING:
			push_error("StatusEffect.from_dict: 'source' 必须是字符串，得到 %s" % raw["source"])
			return null
		e.source = raw["source"]

	return e


## canonical 序列化：按 STATUS_KEYS 固定顺序输出全字段（含默认），供 round-trip 与 state_hash（S6）消费。
func to_dict() -> Dictionary:
	return {
		"status_id": status_id,
		"stacks": stacks,
		"duration": duration,
		"source": source,
	}


func is_permanent() -> bool:
	return duration == DURATION_PERMANENT


func duplicate_effect() -> StatusEffect:
	return StatusEffect.from_dict(to_dict())


func equals(other: StatusEffect) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()
