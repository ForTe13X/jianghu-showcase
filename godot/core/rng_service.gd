class_name RngService
extends RefCounted
## 确定性命名随机流的工厂。由 world_seed 派生八条互相隔离的流。
##
## 设计权威 docs/adr/0002 §3 + CLAUDE.md 硬约束 #2：
##   随机只走命名流 world/tile/encounter/battle/loot/agent_variation/crime/survival；
##   禁用全局 randi()/randf()/shuffle()；per-system 隔离——接入新系统不得改变既有流的消耗顺序。
##
## 用法（golden replay 模型）：从同一 world_seed 重新 RngService.new(seed) 即得到完全相同的多流序列。
##   var rng := RngService.new(world_seed)
##   var n := rng.stream("battle").next_int(1, 6)
##
## 不是全局单例：由 reducer/harness 按 world_seed 显式构造，保证确定性可复现。RefCounted，不碰场景树。

## 命名流白名单（唯一权威，与 core_lab/CONTRACT.md 一致）。顺序固定；新增流追加到末尾，
## 不改动既有名字/派生方式，即不扰动既有流的种子（每条流种子只由自己的名字 + world_seed 决定）。
const STREAM_NAMES: PackedStringArray = [
	"world", "tile", "encounter", "battle", "loot", "agent_variation", "crime", "survival",
]

# FNV-1a 64-bit 常量（有符号二进制补码写法——GDScript 拒绝 > INT64_MAX 的十六进制字面量）。
# 已对标准测试向量校验："" → offset basis，"a" → 0xaf63dc4c8601ec8c，"foobar" → 0x85944171f73967e8。
const _FNV_OFFSET: int = -3750763034362895579  # 0xcbf29ce484222325
const _FNV_PRIME: int = 1099511628211           # 0x100000001b3

var _world_seed: int
# name -> RngStream；惰性创建并缓存，使同一服务实例内对某流的消耗顺序累积。
var _streams: Dictionary = {}


func _init(seed_value: int) -> void:
	_world_seed = seed_value


func world_seed() -> int:
	return _world_seed


## 取命名流。白名单外的名字返回 null 并 push_error（调用方应只传白名单常量）。
## 同名多次调用返回同一 RngStream 实例（消耗累积，不重置）。
func stream(name: String) -> RngStream:
	if _streams.has(name):
		return _streams[name]
	if not STREAM_NAMES.has(name):
		push_error("RngService.stream: 未登记的命名流 '%s'（白名单：%s）" % [name, ", ".join(STREAM_NAMES)])
		return null
	var s := RngStream.new(_derive_seed(_world_seed, name))
	_streams[name] = s
	return s


## 快照所有**已实例化**流的游标（name -> cursor）。未被取用过的流不在快照里（尚在派生起点，
## 恢复时自然重建）。用途：golden replay 中途 checkpoint——存下快照，稍后 restore_cursors 精确续跑。
## 只含 int，进程内传递无损；写盘的 cursor 序列化格式（防 float64 精度丢失）留调用方定，见 RngStream.cursor。
func snapshot_cursors() -> Dictionary:
	var out: Dictionary = {}
	for name in _streams:
		out[name] = (_streams[name] as RngStream).cursor()
	return out


## 恢复游标快照（配合 snapshot_cursors 做断点续跑）。对快照内每个流名 get-or-create 后 set_cursor。
## 快照外的白名单流不受影响（首次取用时从派生种子起，与未中断的整段跑一致）。
## 非白名单键 / 非整数值 → push_error 跳过该项（fail-loud，快照源自可疑数据时不静默吞）。
func restore_cursors(cursors: Dictionary) -> void:
	for name in cursors:
		if typeof(name) != TYPE_STRING or not STREAM_NAMES.has(name):
			push_error("RngService.restore_cursors: 未登记的流名 '%s'（白名单：%s）" % [name, ", ".join(STREAM_NAMES)])
			continue
		if typeof(cursors[name]) != TYPE_INT:
			push_error("RngService.restore_cursors: 流 '%s' 的游标须为整数，得到 %s" % [name, type_string(typeof(cursors[name]))])
			continue
		var s := stream(name)
		if s != null:
			s.set_cursor(cursors[name])


## world_seed + 流名 → 该流的种子。FNV-1a 64（先折叠 world_seed 的 8 字节，再折叠流名字节）。
## 整数环绕（两补），跨平台位级一致；每条流的种子只依赖自身名字，满足 per-system 隔离。
static func _derive_seed(seed_value: int, stream_name: String) -> int:
	var h: int = _FNV_OFFSET
	var ws: int = seed_value
	for i in 8:
		h = (h ^ (ws & 0xff)) * _FNV_PRIME
		ws = ws >> 8  # 算术右移；每步 & 0xff 只取低字节，高位符号扩展不影响取字节
	for b in stream_name.to_utf8_buffer():
		h = (h ^ b) * _FNV_PRIME
	return h
