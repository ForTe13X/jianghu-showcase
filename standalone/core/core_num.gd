class_name CoreNum
extends RefCounted
## core 共享数值助手（纯静态函数，不依赖 Node/场景树）。收敛原先 Stats 与 StatusEffect 各自复制的
## `_coerce_int`——core_lab/STATUS(S4) 定的触发点：「若第 3 个 core 数据类型再需要它，则应抽 util」。
## S5 的 WorldDelta 正是第 3 个消费者，遂在此收敛为单一权威（两份可容忍，三份该收敛）。
## 整数纪律（ADR-0002 #4）：sim 数值全整数/定点，禁浮点数值路径。JSON 把所有数字解析为 float，
## 故 loader 必须把「整数值的 float」回收为 int，小数/inf/nan 一律拒绝。

## int 直接接受；whole-number float（如 JSON 的 50.0）回收为 int；其余（bool/字符串/小数/inf/nan/null）→ null。
## 返回 Variant：成功为 int，失败为 null——调用方据此 push_error（数据源自文件，release 也须失败）。
## 注意 bool 在 GDScript 是独立 TYPE_BOOL（非 int），此处不接受，避免 true 被静默当作 1。
static func coerce_int(value: Variant) -> Variant:
	var t := typeof(value)
	if t == TYPE_INT:
		return value
	if t == TYPE_FLOAT:
		var f: float = value
		if not is_inf(f) and not is_nan(f) and f == floorf(f):
			return int(f)
	return null
