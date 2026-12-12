class_name Stats
extends RefCounted
## 角色七维属性，全整数、非负。ADR-0002 #4：sim 数值整数/定点，跨平台位级确定，禁浮点超越函数。
## 这七维都是 magnitude（hp/stamina/inner 是资源池，attack/defense/speed/evasion 是非负属性），
## 故「整数 + 非负 + 键集合固定」是**结构不变量**，不是玩法数值——具体数值范围/成长曲线归各玩法 lab，
## core 只保证结构。有符号的临时增减用 StatusEffect（S4）/WorldDelta（S5）表达，不改基础属性符号。
##
## 归一化 loader（from_dict）：缺字段填默认 0；非整数或负数或未知键一律 push_error 返回 null。
## 错误用 if+push_error（非 assert）——数据源自 JSON 文件，release 也可达，必须大声失败（与 RngStream 同风格）。
## 键集合唯一权威 = STAT_KEYS，与 res://data/schemas/character_state.schema.json 由 drift 测试锁死一致。

## 七维属性键（唯一权威，顺序固定；决定 to_dict 的 canonical 顺序）。
const STAT_KEYS: PackedStringArray = [
	"hp", "stamina", "inner", "attack", "defense", "speed", "evasion",
]
const STAT_MIN: int = 0
const STAT_DEFAULT: int = 0

var hp: int = STAT_DEFAULT
var stamina: int = STAT_DEFAULT
var inner: int = STAT_DEFAULT
var attack: int = STAT_DEFAULT
var defense: int = STAT_DEFAULT
var speed: int = STAT_DEFAULT
var evasion: int = STAT_DEFAULT


## 从数据 dict 归一化构造。缺字段填默认；未知键 / 非整数 / 负值一律 push_error 返回 null。
static func from_dict(raw: Dictionary) -> Stats:
	# 先扫未知键：拼错的 "attak" 若被静默忽略会退化成默认 0（经典内容 bug），必须报错。
	for key in raw:
		if not STAT_KEYS.has(key):
			push_error("Stats.from_dict: 未知属性键 '%s'（允许：%s）" % [key, ", ".join(STAT_KEYS)])
			return null
	var s := Stats.new()
	for key in STAT_KEYS:
		if not raw.has(key):
			continue  # 缺字段保留属性初值 STAT_DEFAULT
		var v: Variant = CoreNum.coerce_int(raw[key])
		if v == null:
			push_error("Stats.from_dict: 属性 '%s' 必须是整数，得到 %s" % [key, raw[key]])
			return null
		if v < STAT_MIN:
			push_error("Stats.from_dict: 属性 '%s' 必须 >= %d，得到 %d" % [key, STAT_MIN, v])
			return null
		s.set(key, v)
	return s


## canonical 序列化：按 STAT_KEYS 固定顺序输出全部七维（含默认 0）。
func to_dict() -> Dictionary:
	var d := {}
	for key in STAT_KEYS:
		d[key] = get(key)
	return d


func get_stat(key: String) -> int:
	assert(STAT_KEYS.has(key), "Stats.get_stat: 未知属性键 '%s'" % key)
	return int(get(key))


func duplicate_stats() -> Stats:
	return Stats.from_dict(to_dict())


func equals(other: Stats) -> bool:
	if other == null:
		return false
	return to_dict() == other.to_dict()
