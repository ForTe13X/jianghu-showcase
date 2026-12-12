class_name StateHash
extends RefCounted
## canonical GameState 指纹（core 共享协议，S6 落地）。纯静态函数，不依赖 Node/场景树（ADR-0002 #2）。
## 用途：等价 state（不同构造路径 / dict 键插入顺序不同 / JSON round-trip 后）→ 相同 hash；
## golden replay、庙算前后对比、save 完整性校验全靠它（ADR-0002 #5：golden 序列化必须 canonical）。
##
## canonical 化两条规则（ADR-0002 #5「key 排序 + 定点数值字符串」）：
##   1) Dictionary 的键**排序后**遍历——消除插入顺序不确定性（键须同为字符串，canonical state 恒成立）。
##   2) 数值**整数化后字符串化**——int 直出；whole-number float（JSON 把整数也解析为 float，见 gotcha #6）
##      回收为 int；**小数/inf/nan 一律 fail-loud**（返回 ""），因它们破坏跨平台位级确定（ADR-0002 #4），
##      在 canonical state 里出现即 bug。故本类同时是整数纪律在 hash 边界的强制点。
##
## 数组保序（数组是有序列表，顺序有语义）；bool/null 各有专属编码，与 int/string 不混淆。
##
## 边界：GameEvent.payload 刻意不透明、可含 float（S5，core 不绑内容文法）。若要把含 payload 的结构
## 纳入 hash，**调用方须先自行 canonical 化 payload 数值**——本类遇小数 float 即 fail-loud，不替调用方猜测定点标度。

## 失败哨兵：合法 canonical 编码恒非空（首字符必为 N/T/F/i/s/a/d 之一），故 "" 唯一表示失败。
const _FAIL: String = ""


## 计算 state 的 canonical hash（64 位十六进制 SHA-256）。失败（非法数值/非字符串键）返回 ""（调用方须判空）。
static func of(state: Variant) -> String:
	var canon := canonical_string(state)
	if canon == _FAIL:
		return _FAIL  # canonical_string 已 push_error
	return canon.sha256_text()


## 产出 state 的 canonical 字符串编码（hash 前的规范形）。暴露供 golden 测试/调试直读。
## 编码文法（每个产生式自定界、可注入——等价 state 必得同串，不同结构不会平凡碰撞）：
##   null   → "N;"           bool → "T;"/"F;"        int/whole-float → "i"<十进制>";"
##   string → "s"<长度>":"<原文>";"                  （长度前缀，故内含 ':'/';' 无歧义）
##   array  → "a"<n>"["<各元素编码拼接>"]"           （保序）
##   dict   → "d"<n>"{"<按键排序: 键编码+值编码拼接>"}"（键排序）
## 任一子项失败（返回 ""）则整体失败返回 ""。
static func canonical_string(state: Variant) -> String:
	var t := typeof(state)
	match t:
		TYPE_NIL:
			return "N;"
		TYPE_BOOL:
			return "T;" if state else "F;"
		TYPE_INT:
			return "i%d;" % [state]
		TYPE_FLOAT:
			var iv: Variant = CoreNum.coerce_int(state)
			if iv == null:
				push_error("StateHash: 数值 %s 非整数，无法 canonical 化（canonical state 须整数/定点，见 ADR-0002 #4）" % [state])
				return _FAIL
			return "i%d;" % [iv]
		TYPE_STRING, TYPE_STRING_NAME:
			return _encode_string(String(state))
		TYPE_ARRAY:
			var arr: Array = state
			var parts: PackedStringArray = ["a%d[" % arr.size()]
			for e in arr:
				var enc := canonical_string(e)
				if enc == _FAIL:
					return _FAIL
				parts.append(enc)
			parts.append("]")
			return "".join(parts)
		TYPE_DICTIONARY:
			return _encode_dict(state)
		_:
			push_error("StateHash: 不支持的类型 %d（canonical state 只含 null/bool/int/string/array/dict）" % [t])
			return _FAIL


## 字符串编码：长度前缀使内含分隔符无歧义。
static func _encode_string(s: String) -> String:
	return "s%d:%s;" % [s.length(), s]


## Dictionary 编码：键须全为 String（canonical state 恒成立——JSON 键、各 to_dict 均产 String），
## 排序后遍历以消除插入顺序。刻意不收 StringName 键：与 String 键混用会使 dict[k] 查找二义，canonical
## state 也无此用法，遇到即 fail-loud。
static func _encode_dict(dict: Dictionary) -> String:
	var keys: Array = dict.keys()
	for k in keys:
		if typeof(k) != TYPE_STRING:
			push_error("StateHash: dict 键必须是 String，得到 %s（canonical state 键须为 snake_case 字符串）" % [k])
			return _FAIL
	keys.sort()  # String 升序，逐码点比较，跨平台确定
	var parts: PackedStringArray = ["d%d{" % keys.size()]
	for k in keys:
		parts.append(_encode_string(k))
		var enc := canonical_string(dict[k])
		if enc == _FAIL:
			return _FAIL
		parts.append(enc)
	parts.append("}")
	return "".join(parts)
