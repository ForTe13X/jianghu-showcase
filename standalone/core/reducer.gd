class_name Reducer
extends RefCounted
## deterministic reducer 骨架（core 共享协议，S6 落地）。纯静态函数，不依赖 Node/场景树（ADR-0002 #2）。
## 唯一改 canonical GameState 的地方（ADR-0002 #1：一切变化经 reducer，任何代码不得绕过写状态）。
##
## S6 范围 = **WorldDelta op 应用骨架**：把一串结构合法的 WorldDelta 逐条施加到 canonical state 树上。
##   state = 嵌套 Dictionary（各组件的 to_dict 序列化形，非 live 对象）；target_path 段导航到 String 键嵌套 dict。
##   op 语义（本类定案，WorldDelta 只保证结构）：
##     set     置/建标量叶子。父路径须存在；叶子可新建或覆写标量，但**拒绝用标量覆写容器**（dict/array，防结构损毁）。
##     add     整数相加。叶子须存在且为 int，value 须为 int（bool 非 int，拒）。
##     mul     整数相乘。同 add 约束（整数乘，无除法/浮点，守 ADR-0002 #4）。
##     append  数组尾插。叶子须存在且为 Array，追加 value（标量）。
##     remove  数组删值。叶子须存在且为 Array，删首个等于 value 的元素；不存在则报错（对称于 append）。
##   dict 键删除不在骨架内（需要时再加）；数组按值删已覆盖清 status 等用途。
##
## fail-loud 原子性：先 deep-copy 整个 state（原件绝不被动），逐条施加；**任一 delta 失败即整批放弃返回 null**
## （路径不存在 / 中间段非 dict / 叶子类型不容 op / value 类型不容 op）。全绿才返回新 state。数据源自
## 系统/文件，release 也须大声失败（与其它 core loader 同风格，gotcha #2）。
##
## 未做（留后续 reducer session，非本骨架）：StatusEffect 叠层/到期 tick（每回合递减 duration、到期清除、
## 同 status_id 合并）——那是读全量 statuses 的 tick pass，非单条 delta 施加；GameEvent→WorldDelta 翻译
## （含玩法规则，归各玩法 lab，core 不做）。见 core_lab/STATUS「下次建议」。


## 施加 deltas 到 state，返回**新** state（deep-copy，原件不变）。任一 delta 非法 → push_error 返回 null。
## deltas 元素须为 WorldDelta。空 deltas 合法（返回 state 的深拷贝）。
static func apply(state: Dictionary, deltas: Array) -> Variant:
	var working: Dictionary = state.duplicate(true)
	for delta in deltas:
		if not (delta is WorldDelta):
			push_error("Reducer.apply: deltas 元素必须是 WorldDelta，得到 %s" % [delta])
			return null
		if not _apply_one(working, delta):
			return null  # _apply_one 已 push_error 具体原因；整批放弃（working 弃用，原 state 未动）
	return working


## 施加单条 delta 到 working（就地改深拷贝）。成功 true，失败 push_error 返回 false。
static func _apply_one(working: Dictionary, delta: WorldDelta) -> bool:
	var segs: Variant = delta.path_segments()  # 构造时已校验；此处重解析取 key 列表
	if segs == null:
		push_error("Reducer: target_path '%s' 解析失败（构造后被改坏？）" % [delta.target_path])
		return false

	# 逐段导航到叶子的父容器（segs[0..n-2] 须为存在且为 dict 的中间段）。
	var parent: Dictionary = working
	for i in range(segs.size() - 1):
		var key: String = segs[i]
		if not parent.has(key):
			push_error("Reducer: target_path 段 '%s' 不存在（路径 '%s'）" % [key, delta.target_path])
			return false
		var nxt: Variant = parent[key]
		if typeof(nxt) != TYPE_DICTIONARY:
			push_error("Reducer: target_path 中间段 '%s' 非对象（是 %s），无法继续导航（路径 '%s'）" % [key, _tname(nxt), delta.target_path])
			return false
		parent = nxt

	return _apply_op(parent, segs[-1], delta.op, delta.value, delta.target_path)


## 在 parent 容器上对 leaf_key 施加 op（就地）。成功 true，失败 push_error 返回 false。
static func _apply_op(parent: Dictionary, leaf_key: String, op: String, value: Variant, path: String) -> bool:
	match op:
		"set":
			if parent.has(leaf_key):
				var cur: Variant = parent[leaf_key]
				if typeof(cur) == TYPE_DICTIONARY or typeof(cur) == TYPE_ARRAY:
					push_error("Reducer: op 'set' 拒绝用标量覆写容器字段 '%s'（路径 '%s'）" % [leaf_key, path])
					return false
			parent[leaf_key] = value
			return true

		"add", "mul":
			if not parent.has(leaf_key):
				push_error("Reducer: op '%s' 目标 '%s' 不存在（路径 '%s'）" % [op, leaf_key, path])
				return false
			if typeof(parent[leaf_key]) != TYPE_INT:
				push_error("Reducer: op '%s' 只作用整数字段，'%s' 是 %s（路径 '%s'）" % [op, leaf_key, _tname(parent[leaf_key]), path])
				return false
			if typeof(value) != TYPE_INT:
				push_error("Reducer: op '%s' 的 value 须为整数，得到 %s（路径 '%s'）" % [op, _tname(value), path])
				return false
			var cur_i: int = parent[leaf_key]
			parent[leaf_key] = (cur_i + int(value)) if op == "add" else (cur_i * int(value))
			return true

		"append":
			if not parent.has(leaf_key):
				push_error("Reducer: op 'append' 目标 '%s' 不存在（路径 '%s'）" % [leaf_key, path])
				return false
			if typeof(parent[leaf_key]) != TYPE_ARRAY:
				push_error("Reducer: op 'append' 只作用数组字段，'%s' 是 %s（路径 '%s'）" % [leaf_key, _tname(parent[leaf_key]), path])
				return false
			var arr_a: Array = parent[leaf_key]
			arr_a.append(value)
			return true

		"remove":
			if not parent.has(leaf_key):
				push_error("Reducer: op 'remove' 目标 '%s' 不存在（路径 '%s'）" % [leaf_key, path])
				return false
			if typeof(parent[leaf_key]) != TYPE_ARRAY:
				push_error("Reducer: op 'remove' 只作用数组字段，'%s' 是 %s（路径 '%s'）" % [leaf_key, _tname(parent[leaf_key]), path])
				return false
			var arr_r: Array = parent[leaf_key]
			var idx: int = arr_r.find(value)
			if idx == -1:
				# value 由 WorldDelta 保证为标量（int/string/bool），直接内插不触发数组格式化陷阱。
				push_error("Reducer: op 'remove' 未在数组 '%s' 中找到值 %s（路径 '%s'）" % [leaf_key, value, path])
				return false
			arr_r.remove_at(idx)
			return true

		_:
			# WorldDelta 构造已挡越界 op；到此仍越界 = op 被构造后改坏，防御性兜底。
			push_error("Reducer: 未知 op '%s'（路径 '%s'）" % [op, path])
			return false


## 类型名（用于错误消息可读性）。
static func _tname(v: Variant) -> String:
	return type_string(typeof(v))
