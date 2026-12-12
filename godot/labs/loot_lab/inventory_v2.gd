class_name LtInventoryV2
extends RefCounted
## Closed instance ownership. Equipment aggregates are read-only projections.

const RichItem = preload("res://labs/loot_lab/rich_item_def.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const SCHEMA_VERSION := 2
const KEYS := ["schema_version", "stack_counts", "seen_equipment_ids", "instances", "equipped", "learned_skills", "next_instance_seq"]
const INSTANCE_KEYS := ["definition_id", "definition_hash", "resolved_affixes", "origin"]
const AFFIX_KEYS := ["id", "definition_hash", "stat_mods", "skill_mods", "value_delta"]
const ORIGIN_KEYS := ["kind", "source_id", "transaction_id", "ordinal"]
const ORIGIN_KINDS := ["legacy_adoption", "scavenge", "legacy_battle_spoils", "rt_reward", "market_buy", "test_fixture"]
const EQUIP_SLOTS := RichItem.EQUIP_SLOTS
const MAX_INSTANCES := 4096
const MAX_STACK_DEFINITIONS := 4096
const MAX_AFFIXES := 16
const MAX_INT := 9223372036854775807
const INSTANCE_PREFIX := "equip.player.i"


static func new_empty() -> Dictionary:
	var equipped: Dictionary = {}
	for slot: String in EQUIP_SLOTS:
		equipped[slot] = ""
	return {"schema_version": SCHEMA_VERSION, "stack_counts": {}, "seen_equipment_ids": [],
		"instances": {}, "equipped": equipped, "learned_skills": [], "next_instance_seq": 1}


static func is_valid(value: Variant) -> bool:
	if not RichItem.exact_keys(value, KEYS) or typeof(value["schema_version"]) != TYPE_INT \
			or value["schema_version"] != SCHEMA_VERSION or not value["stack_counts"] is Dictionary \
			or value["stack_counts"].size() > MAX_STACK_DEFINITIONS or not value["instances"] is Dictionary \
			or value["instances"].size() > MAX_INSTANCES or typeof(value["next_instance_seq"]) != TYPE_INT \
			or int(value["next_instance_seq"]) < 1:
		return false
	var seen: Variant = RichItem.string_array(value["seen_equipment_ids"], MAX_STACK_DEFINITIONS)
	var learned: Variant = RichItem.string_array(value["learned_skills"], RichItem.MAX_ARRAY)
	if seen == null or learned == null:
		return false
	var sorted_seen: Array = seen.duplicate()
	sorted_seen.sort()
	if sorted_seen != seen:
		return false
	for definition_id: String in seen:
		if not RichItem.identifier(definition_id, "item.") or value["stack_counts"].has(definition_id):
			return false
	for skill_id: String in learned:
		if not RichItem.identifier(skill_id, "skill."):
			return false
	for definition_id: Variant in value["stack_counts"]:
		if not RichItem.identifier(definition_id, "item.") \
				or typeof(value["stack_counts"][definition_id]) != TYPE_INT \
				or int(value["stack_counts"][definition_id]) < 0:
			return false
	for instance_id: Variant in value["instances"]:
		var sequence: int = instance_sequence(instance_id)
		if sequence < 1 or sequence >= int(value["next_instance_seq"]) \
				or not _valid_instance(value["instances"][instance_id]) \
				or not seen.has(value["instances"][instance_id]["definition_id"]):
			return false
	if not RichItem.exact_keys(value["equipped"], EQUIP_SLOTS):
		return false
	var worn: Dictionary = {}
	for slot: String in EQUIP_SLOTS:
		var instance_id: Variant = value["equipped"][slot]
		if typeof(instance_id) != TYPE_STRING:
			return false
		if instance_id.is_empty():
			continue
		if not value["instances"].has(instance_id) or worn.has(instance_id):
			return false
		worn[instance_id] = true
	return true


static func validate_source(inventory: Variant, item_defs: Dictionary, affix_defs: Dictionary) -> Dictionary:
	if not is_valid(inventory):
		return _invalid("inventory2 shape or internal ownership is invalid")
	for definition_id: String in inventory["stack_counts"]:
		var descriptor: Dictionary = Catalog.describe_item(item_defs.get(definition_id, null))
		if descriptor.is_empty() or descriptor["id"] != definition_id or Catalog.is_equipment(item_defs[definition_id]):
			return _invalid("stack definition is missing, mismatched or equipment")
	for definition_id: String in inventory["seen_equipment_ids"]:
		var descriptor: Dictionary = Catalog.describe_item(item_defs.get(definition_id, null))
		if descriptor.is_empty() or descriptor["id"] != definition_id or not Catalog.is_equipment(item_defs[definition_id]):
			return _invalid("seen equipment definition is missing or not equipment")
	for instance_id: String in inventory["instances"]:
		var record: Dictionary = inventory["instances"][instance_id]
		var definition_id: String = record["definition_id"]
		var descriptor: Dictionary = Catalog.describe_item(item_defs.get(definition_id, null))
		if descriptor.is_empty() or descriptor["id"] != definition_id \
				or record["definition_hash"] != descriptor["definition_hash"] \
				or not Catalog.is_equipment(item_defs[definition_id]):
			return _invalid("instance definition is missing, changed or not equipment")
		for snapshot: Dictionary in record["resolved_affixes"]:
			var authored: Dictionary = Catalog.fixed_affix_snapshot(snapshot["id"], affix_defs)
			if authored.is_empty() or not descriptor["fixed_affix_option_ids"].has(snapshot["id"]) \
					or StateHash.of(snapshot) != StateHash.of(authored):
				return _invalid("instance fixed affix is changed or unauthorized")
		if instance_value(record, item_defs, affix_defs) == null:
			return _invalid("instance value overflows the supported integer range")
	for slot: String in EQUIP_SLOTS:
		var instance_id: String = inventory["equipped"][slot]
		if instance_id.is_empty():
			continue
		var definition_id: String = inventory["instances"][instance_id]["definition_id"]
		var descriptor: Dictionary = Catalog.describe_item(item_defs[definition_id])
		if not descriptor["compatible_slots"].has(slot):
			return _invalid("equipped instance is incompatible with its slot")
	return {"ok": true, "diagnostic": ""}


static func count(inventory: Dictionary, definition_id: String) -> int:
	if not is_valid(inventory):
		return 0
	if inventory["stack_counts"].has(definition_id):
		return int(inventory["stack_counts"][definition_id])
	var total := 0
	for record: Dictionary in inventory["instances"].values():
		if record["definition_id"] == definition_id:
			total += 1
	return total


static func instance(inventory: Dictionary, instance_id: String) -> Dictionary:
	if not is_valid(inventory):
		return {}
	return (inventory["instances"].get(instance_id, {}) as Dictionary).duplicate(true)


static func counts_projection(inventory: Dictionary) -> Dictionary:
	if not is_valid(inventory):
		return {}
	var counts: Dictionary = inventory["stack_counts"].duplicate(true)
	for definition_id: String in inventory["seen_equipment_ids"]:
		counts[definition_id] = 0
	for record: Dictionary in inventory["instances"].values():
		counts[record["definition_id"]] = int(counts.get(record["definition_id"], 0)) + 1
	var keys: Array = counts.keys()
	keys.sort()
	var out: Dictionary = {}
	for definition_id: String in keys:
		out[definition_id] = counts[definition_id]
	return out


static func equipped_rows(inventory: Dictionary, item_defs: Dictionary) -> Array:
	if not is_valid(inventory):
		return []
	var rows: Array = []
	for slot: String in EQUIP_SLOTS:
		var instance_id: String = inventory["equipped"][slot]
		var row := {"slot": slot, "instance_id": instance_id, "definition_id": "", "display_name": "",
			"definition_hash": "", "resolved_affixes": [], "set_id": "", "set_part_key": "", "origin": {}}
		if not instance_id.is_empty():
			var record: Dictionary = inventory["instances"][instance_id]
			var descriptor: Dictionary = Catalog.describe_item(item_defs.get(record["definition_id"], null))
			if descriptor.is_empty():
				return []
			for field: String in ["definition_id", "definition_hash", "resolved_affixes", "origin"]:
				row[field] = record[field].duplicate(true) if record[field] is Array or record[field] is Dictionary else record[field]
			for field: String in ["display_name", "set_id", "set_part_key"]:
				row[field] = descriptor[field]
		rows.append(row)
	return rows


static func instance_value(record: Dictionary, item_defs: Dictionary, affix_defs: Dictionary = {}) -> Variant:
	if not _valid_instance(record):
		return null
	var descriptor: Dictionary = Catalog.describe_item(item_defs.get(record["definition_id"], null))
	if descriptor.is_empty() or descriptor["definition_hash"] != record["definition_hash"]:
		return null
	var value: int = int(descriptor["base_value"])
	for snapshot: Dictionary in record["resolved_affixes"]:
		var authored: Dictionary = Catalog.fixed_affix_snapshot(snapshot["id"], affix_defs)
		if authored.is_empty() or not descriptor["fixed_affix_option_ids"].has(snapshot["id"]) \
				or StateHash.of(snapshot) != StateHash.of(authored):
			return null
		var extra: int = int(snapshot["value_delta"])
		if value > MAX_INT - extra:
			return null
		value += extra
	return value


static func instance_id(sequence: int) -> String:
	return INSTANCE_PREFIX + ("%019d" % sequence) if sequence >= 1 else ""


static func instance_sequence(value: Variant) -> int:
	if typeof(value) != TYPE_STRING or not value.begins_with(INSTANCE_PREFIX) \
			or value.length() != INSTANCE_PREFIX.length() + 19:
		return -1
	var digits: String = value.substr(INSTANCE_PREFIX.length())
	for index in digits.length():
		var code: int = digits.unicode_at(index)
		if code < 48 or code > 57:
			return -1
	if digits > "9223372036854775807":
		return -1
	return digits.to_int()


static func hash_string(value: Variant) -> bool:
	if typeof(value) != TYPE_STRING or value.length() != 64:
		return false
	for index in value.length():
		if not "0123456789abcdef".contains(value[index]):
			return false
	return true


static func _valid_instance(record: Variant) -> bool:
	if not RichItem.exact_keys(record, INSTANCE_KEYS) or not RichItem.identifier(record["definition_id"], "item.") \
			or not hash_string(record["definition_hash"]) or not record["resolved_affixes"] is Array \
			or record["resolved_affixes"].size() > MAX_AFFIXES or not valid_origin(record["origin"]):
		return false
	var seen: Dictionary = {}
	for snapshot: Variant in record["resolved_affixes"]:
		if not RichItem.exact_keys(snapshot, AFFIX_KEYS) or not RichItem.identifier(snapshot["id"], "affix.") \
				or not hash_string(snapshot["definition_hash"]) or seen.has(snapshot["id"]) \
				or not strict_mods(snapshot["stat_mods"], RichItem.STAT_KEYS) \
				or not strict_skill_mods(snapshot["skill_mods"]) or typeof(snapshot["value_delta"]) != TYPE_INT \
				or int(snapshot["value_delta"]) < 0 or int(snapshot["value_delta"]) > RichItem.MAX_VALUE:
			return false
		seen[snapshot["id"]] = true
	return true


static func valid_origin(value: Variant) -> bool:
	return RichItem.exact_keys(value, ORIGIN_KEYS) and ORIGIN_KINDS.has(value["kind"]) \
		and RichItem.text(value["source_id"], 256) and RichItem.text(value["transaction_id"], 256) \
		and typeof(value["ordinal"]) == TYPE_INT and int(value["ordinal"]) >= 0 \
		and int(value["ordinal"]) < MAX_INSTANCES


static func strict_mods(value: Variant, keys: Array) -> bool:
	if not value is Dictionary or value.size() > keys.size():
		return false
	for key: Variant in value:
		if typeof(key) != TYPE_STRING or not keys.has(key) or typeof(value[key]) != TYPE_INT \
				or int(value[key]) < -RichItem.MAX_MOD or int(value[key]) > RichItem.MAX_MOD:
			return false
	return true


static func strict_skill_mods(value: Variant) -> bool:
	if not value is Dictionary or value.size() > 64:
		return false
	for skill_id: Variant in value:
		if not RichItem.identifier(skill_id, "skill.") or not strict_mods(value[skill_id], RichItem.SKILL_MOD_KEYS) \
				or value[skill_id].is_empty():
			return false
	return true


static func _invalid(reason: String) -> Dictionary:
	return {"ok": false, "diagnostic": reason}
