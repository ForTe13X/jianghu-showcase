class_name RtHitEffectRules
extends RefCounted
## Closed source-backed actor-wide hit effect profiles.

const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const PROFILE_KEYS := ["source_status_id", "qi_steal_bp"]


static func parse_profile(raw: Variant, enabled_effect_kinds: Array, label: String) -> Variant:
	if not Schema.exact_keys(raw, PROFILE_KEYS, PROFILE_KEYS, label):
		return null
	if not enabled_effect_kinds.has("qi_steal"):
		push_error("%s requires ruleset opt-in for qi_steal" % label)
		return null
	var source_status_id: Variant = _status_id(raw["source_status_id"],
		"%s.source_status_id" % label)
	var qi_steal_bp: Variant = Schema.integer(raw["qi_steal_bp"], 1, 10000,
		"%s.qi_steal_bp" % label)
	if source_status_id == null or qi_steal_bp == null:
		return null
	return {"source_status_id": source_status_id, "qi_steal_bp": qi_steal_bp}


static func _status_id(value: Variant, label: String) -> Variant:
	var status_id: Variant = Schema.nonempty_string(value, label)
	if status_id == null:
		return null
	var parts := String(status_id).split(".", true)
	if parts.size() != 2 or parts[0] != "status" \
			or Schema.simple_id(parts[1], label) == null:
		push_error("%s must preserve a valid status.* source identity" % label)
		return null
	return String(status_id)
