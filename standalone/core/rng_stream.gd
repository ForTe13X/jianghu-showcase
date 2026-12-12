class_name RngStream
extends RefCounted
## 单条确定性随机流：包一个 PCG32（RandomNumberGenerator），只暴露整数消费接口。
##
## 设计权威 docs/adr/0002：随机只走命名流；sim 数值整数/定点，不用超越函数浮点。
## 因此本类**只提供整数消费**（next_int / pick_weighted / shuffle_sorted_keys），
## 不暴露 next_float——把浮点挡在 sim 数值路径外，同时保证 x86-64 ↔ ARM 位级一致
## （PCG32 与整数取模都是纯整数运算；引擎已钉死 4.6.2，见 ADR-0001，RNG 序列即冻结层）。
##
## 由 RngService 构造并持有；调用方不直接 new，通过 RngService.stream(name) 取。
## 同一 RngStream 实例内消耗顺序累积；不同流互不影响（各持独立 RandomNumberGenerator）。

var _rng: RandomNumberGenerator


func _init(stream_seed: int) -> void:
	_rng = RandomNumberGenerator.new()
	_rng.seed = stream_seed


## 闭区间 [lo, hi] 内的整数。lo == hi 合法（退化为常量）。
func next_int(lo: int, hi: int) -> int:
	assert(lo <= hi, "RngStream.next_int: 需要 lo <= hi，得到 lo=%d hi=%d" % [lo, hi])
	return _rng.randi_range(lo, hi)


## 加权抽取。items = [{"value": <任意>, "weight": <int > 0>}, ...]，返回选中的 value。
## 权重为整数（禁浮点）。items 为 Array 保证遍历顺序确定。
## 非法输入（空 / 权重非正）返回 null 并 push_error——用 if 而非 assert：assert 在导出/release 构建
## 会被剥离，而 items 源自数据文件（运行期可达），必须在 release 也大声失败（与 stream() 守卫同风格）。
## 熵消耗与数据无关：单项（size==1）结果恒定，直接返回、不 roll；≥2 项恒消耗一次 next_int。
## 若单项也 roll，则把某项权重 1→2（randi_range(1,1) 不推进状态、(1,2) 推进）会静默移位整条流，破坏 golden replay。
func pick_weighted(items: Array) -> Variant:
	if items.is_empty():
		push_error("RngStream.pick_weighted: items 不可为空")
		return null
	var total: int = 0
	for it in items:
		var w: int = it["weight"]
		if w <= 0:
			push_error("RngStream.pick_weighted: weight 必须 > 0，得到 %d" % w)
			return null
		total += w
	if items.size() == 1:
		return items[0]["value"]
	var roll: int = next_int(1, total)
	var acc: int = 0
	for it in items:
		acc += it["weight"]
		if roll <= acc:
			return it["value"]
	# items 非空且 roll ∈ [1, total]，逻辑上不可达；防御性兜底。
	return items[-1]["value"]


## 取当前流游标（PCG32 内部状态），用于中途存档/恢复的确定性续跑（golden replay 断点续传）。
## 语义：cursor 完整刻画该流「已消耗到哪」——RngService.new(seed) 得起点，此后每次 next_int 推进 cursor。
## 保存 cursor + 稍后 set_cursor 回去 → 从同一点继续得完全相同的后续序列（PCG 状态可完美恢复）。
## 注：cursor 是 int64 位模式（PCG 状态占满 64 位，可 > 2^53），进程内传递无损；若要写盘须自行选无损编码
## （JSON number 经 float64 会丢 > 2^53 的精度，见 gotcha #6）——存档层的 cursor 序列化格式留 combat_lab 定。
func cursor() -> int:
	return _rng.state


## 恢复流游标到 set_cursor 的值（配合 cursor() 做断点续跑）。须传 cursor() 取回的原值，勿手构造。
func set_cursor(c: int) -> void:
	_rng.state = c


## 对 Dictionary 的键做确定性洗牌，返回打乱后的键 Array。
## 关键：**先排序键再洗牌**——消除 Dictionary 插入顺序带来的不确定性
## （ADR-0002 §3：遍历 Dictionary 产生随机消耗时按排序后的 key）。
## 因此结果只依赖「键集合 + 流状态」，与 dict 构造/插入顺序无关。
## 前提：键同类型可排序（本项目用途为 snake_case 字符串 ID）。
func shuffle_sorted_keys(dict: Dictionary) -> Array:
	var keys: Array = dict.keys()
	keys.sort()
	# 就地 Fisher–Yates（自高向低），每步消耗一次 next_int。
	for i in range(keys.size() - 1, 0, -1):
		var j: int = next_int(0, i)
		var tmp: Variant = keys[i]
		keys[i] = keys[j]
		keys[j] = tmp
	return keys
