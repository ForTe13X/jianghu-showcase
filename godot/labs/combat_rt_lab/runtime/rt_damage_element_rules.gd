class_name RtDamageElementRules
extends RefCounted
## Source-backed elemental damage helpers shared within combat_rt_lab.

const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const ELEMENTS := ["neutral", "cold", "yang", "poison", "blood", "thunder"]
const RESIST_BP_ABS_MAX := 10000
const FACTOR_MIN_BP := 0
const FACTOR_MAX_BP := 30000
const IDENTITY_FACTOR_BP := 10000


static func normalize_resists(value: Variant, label: String) -> Variant:
	if typeof(value) != TYPE_DICTIONARY:
		push_error("%s must be an element-to-signed-basis-point object" % label)
		return null
	var raw: Dictionary = value
	var normalized: Dictionary = {}
	var keys: Array = raw.keys()
	keys.sort()
	for key_value: Variant in keys:
		if typeof(key_value) != TYPE_STRING or not ELEMENTS.has(String(key_value)):
			push_error("%s contains an unregistered element" % label)
			return null
		var key := String(key_value)
		var delta: Variant = Schema.integer(raw[key_value], -RESIST_BP_ABS_MAX,
			RESIST_BP_ABS_MAX, "%s.%s" % [label, key])
		if delta == null:
			return null
		normalized[key] = int(delta)
	return normalized


static func resistance_factor_bp(resist_bp: int) -> int:
	return clampi(IDENTITY_FACTOR_BP - resist_bp, FACTOR_MIN_BP, FACTOR_MAX_BP)


static func multiply_floor(value: int, factor_bp: int) -> int:
	return floori(float(value) * float(factor_bp) / float(IDENTITY_FACTOR_BP))
