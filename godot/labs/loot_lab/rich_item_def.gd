class_name LtRichItemDef
extends RefCounted
## Explicit schema2 authored items. Historical LtItemDef serialization is untouched.

const SCHEMA_VERSION := 2
const EQUIP_SLOTS := ["main_hand", "off_hand", "armor", "accessory", "trinket",
	"head", "wrist", "gloves", "belt", "feet", "cloak", "neck", "ring_left", "ring_right",
	"talisman_left", "talisman_right"]
const STAT_KEYS := ["attack", "defense", "speed", "evasion"]
const SKILL_MOD_KEYS := ["shield_amount", "startup_ticks", "recovery_ticks"]
const KEYS := ["schema_version", "id", "display_name", "item_type", "compatible_slots", "rarity",
	"stat_mods", "consume_effects", "grant_status_ids", "grant_skill_ids", "base_value", "tags",
	"set_id", "set_part_key", "fixed_affix_option_ids", "learning"]
const MAX_MOD := 10000
const MAX_VALUE := 1000000000
const MAX_ARRAY := 4096

var schema_version := SCHEMA_VERSION
var id := ""
var display_name := ""
var item_type := ""
var compatible_slots: Array = []
var rarity := "common"
var stat_mods: Dictionary = {}
var consume_effects: Dictionary = {}
var grant_status_ids: Array = []
var grant_skill_ids: Array = []
var base_value := 0
var tags: Array = []
var set_id := ""
var set_part_key := ""
var fixed_affix_option_ids: Array = []
var learning: Dictionary = {}


static func from_dict(raw: Dictionary) -> LtRichItemDef:
	if not exact_keys(raw, KEYS) or integer(raw["schema_version"], 2, 2) == null \
			or not identifier(raw["id"], "item.") or not text(raw["display_name"], 80) \
			or not raw["item_type"] in ["weapon", "armor", "accessory", "hidden_weapon", "curio", "manual", "consumable"] \
			or not raw["rarity"] in ["common", "uncommon", "rare", "epic"]:
		return null
	var slots: Variant = string_array(raw["compatible_slots"], 16)
	var statuses: Variant = string_array(raw["grant_status_ids"], 64)
	var skills: Variant = string_array(raw["grant_skill_ids"], 64)
	var parsed_tags: Variant = string_array(raw["tags"], 64)
	var options: Variant = string_array(raw["fixed_affix_option_ids"], 16)
	var mods: Variant = normalize_mods(raw["stat_mods"])
	var value: Variant = integer(raw["base_value"], 0, MAX_VALUE)
	if slots == null or statuses == null or skills == null or parsed_tags == null \
			or options == null or mods == null or value == null:
		return null
	for slot: String in slots:
		if not EQUIP_SLOTS.has(slot):
			return null
	for status_id: String in statuses:
		if not identifier(status_id, "status."):
			return null
	for skill_id: String in skills:
		if not identifier(skill_id, "skill."):
			return null
	for option_id: String in options:
		if not identifier(option_id, "affix."):
			return null
	var equipment: bool = raw["item_type"] in ["weapon", "armor", "accessory", "hidden_weapon", "curio"]
	if equipment == slots.is_empty() or not raw["consume_effects"] is Dictionary \
			or not raw["consume_effects"].is_empty():
		# Initial rich content adds gear/books, never a second healing vocabulary.
		return null
	if not text(raw["set_id"], 160, true) or not text(raw["set_part_key"], 80, true) \
			or String(raw["set_id"]).is_empty() != String(raw["set_part_key"]).is_empty():
		return null
	if not String(raw["set_id"]).is_empty() and (not equipment or not identifier(raw["set_id"], "set.")):
		return null
	if not equipment and (not options.is_empty() or not mods.is_empty()):
		return null
	var learned: Variant = parse_learning(raw["learning"])
	if learned == null or (String(raw["item_type"]) == "manual") != (not learned.is_empty()):
		return null
	var out := LtRichItemDef.new()
	out.id = raw["id"]
	out.display_name = raw["display_name"]
	out.item_type = raw["item_type"]
	out.compatible_slots = slots
	out.rarity = raw["rarity"]
	out.stat_mods = mods
	out.consume_effects = {}
	out.grant_status_ids = statuses
	out.grant_skill_ids = skills
	out.base_value = value
	out.tags = parsed_tags
	out.set_id = raw["set_id"]
	out.set_part_key = raw["set_part_key"]
	out.fixed_affix_option_ids = options
	out.learning = learned
	return out


func to_dict() -> Dictionary:
	return {"schema_version": schema_version, "id": id, "display_name": display_name,
		"item_type": item_type, "compatible_slots": compatible_slots.duplicate(), "rarity": rarity,
		"stat_mods": stat_mods.duplicate(true), "consume_effects": consume_effects.duplicate(true),
		"grant_status_ids": grant_status_ids.duplicate(), "grant_skill_ids": grant_skill_ids.duplicate(),
		"base_value": base_value, "tags": tags.duplicate(), "set_id": set_id,
		"set_part_key": set_part_key, "fixed_affix_option_ids": fixed_affix_option_ids.duplicate(),
		"learning": learning.duplicate(true)}


static func parse_learning(value: Variant) -> Variant:
	if not value is Dictionary:
		return null
	if value.is_empty():
		return {}
	if not exact_keys(value, ["kind", "id"]) \
			or not value["kind"] in ["skill", "mindlaw", "meridian_graph"]:
		return null
	var prefix: String = "meridian." if value["kind"] == "meridian_graph" else String(value["kind"]) + "."
	return value.duplicate(true) if identifier(value["id"], prefix) else null


static func normalize_mods(value: Variant) -> Variant:
	if not value is Dictionary or value.size() > STAT_KEYS.size():
		return null
	var out: Dictionary = {}
	for key: Variant in value:
		if typeof(key) != TYPE_STRING or not STAT_KEYS.has(key):
			return null
		var amount: Variant = integer(value[key], -MAX_MOD, MAX_MOD)
		if amount == null:
			return null
		out[key] = amount
	return out


static func normalize_skill_mods(value: Variant) -> Variant:
	if not value is Dictionary or value.size() > 64:
		return null
	var out: Dictionary = {}
	for skill_id: Variant in value:
		if not identifier(skill_id, "skill.") or not value[skill_id] is Dictionary \
				or value[skill_id].is_empty() or value[skill_id].size() > SKILL_MOD_KEYS.size():
			return null
		var row: Dictionary = {}
		for key: Variant in value[skill_id]:
			if typeof(key) != TYPE_STRING or not SKILL_MOD_KEYS.has(key):
				return null
			var amount: Variant = integer(value[skill_id][key], -MAX_MOD, MAX_MOD)
			if amount == null:
				return null
			row[key] = amount
		out[skill_id] = row
	return out


static func exact_keys(value: Variant, keys: Array) -> bool:
	if not value is Dictionary or value.size() != keys.size():
		return false
	for key: Variant in value:
		if typeof(key) != TYPE_STRING or not keys.has(key):
			return false
	return true


static func text(value: Variant, maximum: int = 256, allow_empty: bool = false) -> bool:
	if typeof(value) != TYPE_STRING or value.length() > maximum or (not allow_empty and value.is_empty()):
		return false
	for index in value.length():
		var code: int = value.unicode_at(index)
		if code < 32 or code == 127:
			return false
	return true


static func identifier(value: Variant, prefix: String = "") -> bool:
	if not text(value, 200) or (not prefix.is_empty() and not value.begins_with(prefix)):
		return false
	for part: String in value.split(".", true):
		if part.is_empty() or not part.is_valid_identifier() or part.to_lower() != part:
			return false
	return true


static func integer(value: Variant, minimum: int, maximum: int) -> Variant:
	var parsed: Variant = CoreNum.coerce_int(value)
	return parsed if parsed != null and int(parsed) >= minimum and int(parsed) <= maximum else null


static func string_array(value: Variant, maximum: int = MAX_ARRAY) -> Variant:
	if not value is Array or value.size() > maximum:
		return null
	var out: Array = []
	for entry: Variant in value:
		if not text(entry, 200) or out.has(entry):
			return null
		out.append(entry)
	return out
