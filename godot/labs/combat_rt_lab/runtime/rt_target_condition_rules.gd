class_name RtTargetConditionRules
extends RefCounted
## Closed candidate-card condition vocabulary. Conditions inspect source status
## identities pinned on the selected target; they do not select or filter targets.

const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const MAX_CONDITIONS := 1


static func parse_conditions(raw: Variant, label: String) -> Variant:
	if typeof(raw) != TYPE_ARRAY or (raw as Array).size() > MAX_CONDITIONS:
		push_error("%s must be an array with at most %d condition" % [label, MAX_CONDITIONS])
		return null
	var parsed: Array[Dictionary] = []
	for index in (raw as Array).size():
		var condition: Variant = (raw as Array)[index]
		if not Schema.exact_keys(condition, ["kind", "status"], ["kind", "status"],
				"%s[%d]" % [label, index]):
			return null
		var kind: Variant = Schema.enum_string(condition["kind"],
			PackedStringArray(["target_has_status"]), "%s[%d].kind" % [label, index])
		var status_id: Variant = Schema.namespaced_id(condition["status"], "status.",
			"%s[%d].status" % [label, index])
		if kind == null or status_id == null:
			return null
		parsed.append({"kind": String(kind), "status": String(status_id)})
	return parsed


static func matches(conditions: Variant, target: Variant) -> bool:
	if typeof(conditions) != TYPE_ARRAY or typeof(target) != TYPE_DICTIONARY:
		return false
	var statuses: Variant = (target as Dictionary).get("source_status_ids", [])
	if typeof(statuses) != TYPE_ARRAY:
		return false
	for condition_value: Variant in conditions:
		if typeof(condition_value) != TYPE_DICTIONARY:
			return false
		var condition: Dictionary = condition_value
		if String(condition.get("kind", "")) != "target_has_status" \
				or not (statuses as Array).has(String(condition.get("status", ""))):
			return false
	return true
