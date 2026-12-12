class_name RtSchema
extends RefCounted
## Small fail-closed helpers shared only inside combat_rt_lab.

const MAX_INT: int = 2147483647


static func exact_keys(value: Variant, allowed: Array, required: Array,
		label: String) -> bool:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("%s 必须是对象" % label)
		return false
	var object: Dictionary = value
	for key in object.keys():
		if typeof(key) != TYPE_STRING or not allowed.has(String(key)):
			push_error("%s 未知键 '%s'" % [label, key])
			return false
	for key in required:
		if not object.has(key):
			push_error("%s 缺少必填键 '%s'" % [label, key])
			return false
	return true


static func integer(value: Variant, minimum: int, maximum: int, label: String) -> Variant:
	var normalized: int
	if typeof(value) == TYPE_INT:
		normalized = int(value)
	elif typeof(value) == TYPE_FLOAT and is_finite(float(value)) \
			and float(value) == floor(float(value)) \
			and float(value) >= minimum and float(value) <= maximum:
		# Godot's JSON parser represents JSON numbers as floats. Accept only exact
		# integral values inside the gameplay bounds, then normalize immediately.
		normalized = int(value)
	else:
		push_error("%s 必须是整数且在 [%d,%d] 内" % [label, minimum, maximum])
		return null
	if normalized < minimum or normalized > maximum:
		push_error("%s 必须是整数且在 [%d,%d] 内" % [label, minimum, maximum])
		return null
	return normalized


static func nonempty_string(value: Variant, label: String, max_length: int = 96) -> Variant:
	if typeof(value) != TYPE_STRING or String(value).is_empty() \
			or String(value).length() > max_length or String(value).strip_edges() != String(value):
		push_error("%s 必须是非空、无首尾空白字符串" % label)
		return null
	return String(value)


static func enum_string(value: Variant, choices: Array, label: String) -> Variant:
	if typeof(value) != TYPE_STRING or not choices.has(String(value)):
		push_error("%s 不在允许集合内" % label)
		return null
	return String(value)


static func namespaced_id(value: Variant, prefix: String, label: String) -> Variant:
	if typeof(value) != TYPE_STRING:
		push_error("%s 必须是字符串" % label)
		return null
	var text := String(value)
	if not text.begins_with(prefix) or text.length() <= prefix.length():
		push_error("%s 必须使用命名空间前缀 '%s'" % [label, prefix])
		return null
	if not _valid_segments(text):
		push_error("%s ID 文法非法" % label)
		return null
	return text


static func simple_id(value: Variant, label: String) -> Variant:
	if typeof(value) != TYPE_STRING:
		push_error("%s 必须是字符串" % label)
		return null
	var text := String(value)
	if text.is_empty() or text.length() > 48 or not _valid_token(text):
		push_error("%s ID 文法非法" % label)
		return null
	return text


static func string_array(value: Variant, allowed: Array, label: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("%s 必须是数组" % label)
		return null
	var result: Array[String] = []
	var seen: Dictionary = {}
	for index in value.size():
		var item: Variant = value[index]
		if typeof(item) != TYPE_STRING or not allowed.has(String(item)):
			push_error("%s[%d] 不在允许集合内" % [label, index])
			return null
		if seen.has(String(item)):
			push_error("%s 有重复项 '%s'" % [label, item])
			return null
		seen[String(item)] = true
		result.append(String(item))
	return result


static func coordinate(value: Variant, width: int, height: int, label: String) -> Variant:
	if typeof(value) != TYPE_ARRAY or value.size() != 2:
		push_error("%s 必须是 [x,y]" % label)
		return null
	var x: Variant = integer(value[0], 0, width - 1, "%s.x" % label)
	var y: Variant = integer(value[1], 0, height - 1, "%s.y" % label)
	if x == null or y == null:
		return null
	return [int(x), int(y)]


static func _valid_segments(value: String) -> bool:
	var parts := value.split(".", false)
	if parts.size() < 3 or value.split(".", true).size() != parts.size():
		return false
	for part in parts:
		if part.is_empty() or not _valid_token(part) or not _is_lower_alpha(part.substr(0, 1)):
			return false
	return true


static func _valid_token(value: String) -> bool:
	if value.is_empty():
		return false
	for index in value.length():
		var code := value.unicode_at(index)
		if not ((code >= 97 and code <= 122) or (code >= 48 and code <= 57) or code == 95):
			return false
	return true


static func _is_lower_alpha(value: String) -> bool:
	if value.length() != 1:
		return false
	var code := value.unicode_at(0)
	return code >= 97 and code <= 122
