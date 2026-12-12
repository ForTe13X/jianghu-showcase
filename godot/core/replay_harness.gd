class_name ReplayHarness
extends RefCounted
## Golden replay harness v0（core 共享协议，S8 落地）。纯静态函数，不依赖 Node/场景树（ADR-0002 #2）。
## 把确定性核心的整条链串成一根可重放的 spine：
##   同 world_seed → RngService.new(seed) → 逐步 step 生产 WorldDelta → Reducer.apply → StateHash 逐步冻结。
##
## step = 「意向生产者」Callable(rng: RngService, state: Dictionary) -> Array（元素为 WorldDelta）。
## 无玩法规则：harness 只提供机制（RNG 接入 + delta 施加 + 逐步指纹 + fail-loud 传播），具体 step 由调用方给。
## 供 golden 测试冻结 hash 序列、combat_lab 的 --sim(C7) 批量 resolve、以及断点续跑（中途存档/恢复）复用。
## producer 须把传入的 state 视作**只读**（唯一改状态的通道是返回的 deltas 经 Reducer，ADR-0002 #1）。
##
## ── 确定性模型（ADR-0002 #5）──
## run 的输出只由 (world_seed, initial_state, steps, resume_cursors) 决定：
##   · 同参重跑 → 逐步 hash 序列逐位相同（golden replay）。
##   · 断点续跑：跑前 k 步得 (S_k, C_k = 结果里的 rng_cursors)，再以 initial_state=S_k、resume_cursors=C_k
##     跑 steps[k:]，其 step_hashes 与未中断整段跑的尾部 [k:] 逐位相同——RNG 游标随 state 一并接续。
##   · SaveManager 持久化 state 无损（StateHash 跨 JSON round-trip 稳定，whole-float→int），故 replay 产出
##     可存盘再载、final_hash 不变。**注**：rng_cursors 是 int64 位模式（可 > 2^53），进程内续跑无损；
##     若要连同 cursor 一起写盘（真·中途存档续 RNG），须自选无损编码（JSON number 经 float64 丢精度，
##     gotcha #6）——cursor 的存档序列化格式留 combat_lab 的 save 集成时定，本 v0 只保证进程内断点续跑。
##
## ── 结果 dict ──
##   {
##     "world_seed":  int,
##     "initial_hash": String,            # 跑任何 step 之前 initial_state 的指纹
##     "step_hashes":  Array[String],     # 本次执行的每步 post-apply 指纹（密集：executed 步数个）
##     "final_state":  Dictionary,        # 末态（独立副本，不与 initial_state 共享别名）
##     "final_hash":   String,            # 有步则 == step_hashes[-1]，零步则 == initial_hash
##     "rng_cursors":  Dictionary,        # 跑完各已用流的游标快照（供链式/断点续跑）
##   }
## fail-loud：step 非有效 Callable / 生产非 Array / producer 对只读 state 造成可观察净变化（值、精确类型、
## 容器类型/readonly metadata、Dictionary 键序）/ Reducer.apply 失败（含元素非 WorldDelta）/ 任一态非
## canonical（含小数/非串键，StateHash 返回 ""）→ push_error 返回 null（整段放弃，与 core 各 loader 同风格）。


## 从 initial_state 出发，用 RngService.new(world_seed) 逐步施加 steps，逐步冻结 StateHash。
## resume_cursors 非空则先恢复 RNG 游标（断点续跑）。见文件头确定性模型与结果 dict。
static func run(world_seed: int, initial_state: Dictionary, steps: Array, resume_cursors: Dictionary = {}) -> Variant:
	var rng := RngService.new(world_seed)
	if not resume_cursors.is_empty():
		rng.restore_cursors(resume_cursors)

	# 上前复制，使零步时 final_state 也与 initial_state 独立；≥1 步时 Reducer.apply 每步另产新副本。
	var state: Dictionary = initial_state.duplicate(true)
	var initial_hash := StateHash.of(state)
	if initial_hash == "":
		push_error("ReplayHarness.run: initial_state 非 canonical（含小数/非串键），无法指纹")
		return null

	var step_hashes: Array = []
	for i in steps.size():
		var producer: Variant = steps[i]
		if not (producer is Callable) or not (producer as Callable).is_valid():
			push_error("ReplayHarness.run: 第 %d 步不是有效 Callable" % [i])
			return null
		var before := state.duplicate(true)
		_preserve_read_only_flags(state, before)
		var deltas: Variant = (producer as Callable).call(rng, state)
		if typeof(deltas) != TYPE_ARRAY:
			push_error("ReplayHarness.run: 第 %d 步生产者须返回 Array[WorldDelta]，得到 %s" % [i, type_string(typeof(deltas))])
			return null
		if not _same_state_exact(before, state):
			push_error("ReplayHarness.run: 第 %d 步 producer 修改了只读 state（结构、容器元数据/键序或精确 Variant 类型改变；必须通过 WorldDelta + Reducer）" % [i])
			return null
		var next_state: Variant = Reducer.apply(state, deltas)
		if next_state == null:
			push_error("ReplayHarness.run: 第 %d 步 Reducer.apply 失败（见上）" % [i])
			return null
		state = next_state
		var h := StateHash.of(state)
		if h == "":
			push_error("ReplayHarness.run: 第 %d 步后 state 非 canonical" % [i])
			return null
		step_hashes.append(h)

	return {
		"world_seed": world_seed,
		"initial_hash": initial_hash,
		"step_hashes": step_hashes,
		"final_state": state,
		"final_hash": step_hashes[-1] if not step_hashes.is_empty() else initial_hash,
		"rng_cursors": rng.snapshot_cursors(),
	}


## Godot 的 duplicate(true) 保留 typed metadata，但新容器默认可写；递归补回原容器的 readonly flag，
## 使 snapshot 能作为精确 metadata 基线。只处理 StateHash 支持的 Dictionary/Array 树。
static func _preserve_read_only_flags(source: Variant, snapshot: Variant) -> void:
	match typeof(source):
		TYPE_DICTIONARY:
			var source_dict: Dictionary = source
			var snapshot_dict: Dictionary = snapshot
			for key in source_dict.keys():
				_preserve_read_only_flags(source_dict[key], snapshot_dict[key])
			if source_dict.is_read_only():
				snapshot_dict.make_read_only()
		TYPE_ARRAY:
			var source_array: Array = source
			var snapshot_array: Array = snapshot
			for i in source_array.size():
				_preserve_read_only_flags(source_array[i], snapshot_array[i])
			if source_array.is_read_only():
				snapshot_array.make_read_only()


## 精确比较 producer 前快照与返回后的 live state；不把 StateHash 的类型归一化当只读证明。
## left 已由 initial/上一 post-apply StateHash 证明为有限 canonical 树，递归只沿 left 形状下降；
## 即使 right 被注入环，也会在有限深度遇到类型、尺寸或叶值不一致并返回 false，无需 visited 集合。
static func _same_state_exact(left: Variant, right: Variant) -> bool:
	if typeof(left) != typeof(right):
		return false
	match typeof(left):
		TYPE_DICTIONARY:
			var left_dict: Dictionary = left
			var right_dict: Dictionary = right
			if not left_dict.is_same_typed(right_dict):
				return false
			if left_dict.is_read_only() != right_dict.is_read_only():
				return false
			if left_dict.size() != right_dict.size():
				return false
			var left_keys := left_dict.keys()
			var right_keys := right_dict.keys()
			for i in left_keys.size():
				var left_key: Variant = left_keys[i]
				var right_key: Variant = right_keys[i]
				if typeof(left_key) != TYPE_STRING or typeof(right_key) != TYPE_STRING:
					return false
				if not is_same(left_key, right_key):
					return false
				if not _same_state_exact(left_dict[left_key], right_dict[right_key]):
					return false
			return true
		TYPE_ARRAY:
			var left_array: Array = left
			var right_array: Array = right
			if not left_array.is_same_typed(right_array):
				return false
			if left_array.is_read_only() != right_array.is_read_only():
				return false
			if left_array.size() != right_array.size():
				return false
			for i in left_array.size():
				if not _same_state_exact(left_array[i], right_array[i]):
					return false
			return true
		_:
			return is_same(left, right)
