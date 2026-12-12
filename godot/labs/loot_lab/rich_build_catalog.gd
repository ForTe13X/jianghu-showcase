class_name LtRichBuildCatalog
extends RefCounted
## Code-owned rich content plus unchanged historical item definitions.

const RichItem = preload("res://labs/loot_lab/rich_item_def.gd")
const CONTENT_PATH := "res://labs/loot_lab/data/rich_build_v1/catalog.json"
const LEGACY_ITEM_DIR := "res://labs/loot_lab/data/items"
const CATALOG_KEYS := ["schema_version", "items", "affixes", "sets", "offers"]
const AFFIX_KEYS := ["schema_version", "id", "display_name", "stat_mods", "skill_mods", "value_delta"]
const SET_KEYS := ["schema_version", "id", "display_name", "parts", "thresholds"]
const THRESHOLD_KEYS := ["count", "stat_mods", "skill_mods", "passive_reactions"]
const OFFER_KEYS := ["schema_version", "id", "definition_id", "fixed_option_id"]
const REACTION_KEYS := ["reaction_id", "source_kind", "source_id", "order", "trigger", "effect_kind", "amount", "charges_per_battle"]


static func load() -> Dictionary:
	var directory := DirAccess.open(LEGACY_ITEM_DIR)
	if directory == null:
		return _failed("historical item directory is unavailable")
	var names: PackedStringArray = directory.get_files()
	names.sort()
	var legacy: Dictionary = {}
	for filename: String in names:
		if not filename.ends_with(".json"):
			continue
		var item: LtItemDef = LtItemDef.from_json_string(FileAccess.get_file_as_string(LEGACY_ITEM_DIR.path_join(filename)))
		if item == null or legacy.has(item.id):
			return _failed("historical item definition is invalid or duplicated")
		legacy[item.id] = item
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(CONTENT_PATH))
	return load_from_dict(parsed, legacy)


## Explicit source dependency for detached diagnostics/tests; production uses load.
static func load_from_dict(raw: Variant, legacy: Dictionary) -> Dictionary:
	if not RichItem.exact_keys(raw, CATALOG_KEYS) or RichItem.integer(raw["schema_version"], 1, 1) == null:
		return _failed("rich catalog root is invalid")
	for field: String in ["items", "affixes", "sets", "offers"]:
		if not raw[field] is Array or raw[field].size() > 4096:
			return _failed("rich catalog arrays exceed the source grammar")
	var items: Dictionary = {}
	for item_id: Variant in legacy:
		if typeof(item_id) != TYPE_STRING or not legacy[item_id] is LtItemDef \
				or legacy[item_id].id != item_id or item_hash(legacy[item_id]).is_empty():
			return _failed("historical item dependency is invalid")
		items[item_id] = legacy[item_id]
	for item_value: Variant in raw["items"]:
		if not item_value is Dictionary:
			return _failed("rich item must be an object")
		var item: LtRichItemDef = RichItem.from_dict(item_value)
		if item == null or items.has(item.id):
			return _failed("rich item is invalid or redefines a historical identity")
		items[item.id] = item
	var affixes: Dictionary = {}
	for affix_value: Variant in raw["affixes"]:
		var affix: Dictionary = _parse_affix(affix_value)
		if affix.is_empty() or affixes.has(affix["id"]):
			return _failed("fixed affix is invalid or duplicated")
		affixes[affix["id"]] = affix
	var sets: Dictionary = {}
	for set_value: Variant in raw["sets"]:
		var authored_set: Dictionary = _parse_set(set_value)
		if authored_set.is_empty() or sets.has(authored_set["id"]):
			return _failed("equipment set is invalid or duplicated")
		sets[authored_set["id"]] = authored_set
	for item_value: Variant in items.values():
		var descriptor: Dictionary = describe_item(item_value)
		for option_id: String in descriptor["fixed_affix_option_ids"]:
			if not affixes.has(option_id):
				return _failed("equipment references a missing fixed affix")
		var set_id: String = descriptor["set_id"]
		if not set_id.is_empty() and (not sets.has(set_id) \
				or not sets[set_id]["parts"].has(descriptor["set_part_key"])):
			return _failed("equipment references a missing set part")
	var offers: Dictionary = {}
	for offer_value: Variant in raw["offers"]:
		if not RichItem.exact_keys(offer_value, OFFER_KEYS) \
				or RichItem.integer(offer_value["schema_version"], 1, 1) == null \
				or not RichItem.identifier(offer_value["id"], "market.") \
				or not items.has(offer_value["definition_id"]) or offers.has(offer_value["id"]):
			return _failed("market offer is invalid or duplicated")
		var descriptor: Dictionary = describe_item(items[offer_value["definition_id"]])
		var option: Variant = offer_value["fixed_option_id"]
		if not RichItem.text(option, 200, true) or (not String(option).is_empty() \
				and not descriptor["fixed_affix_option_ids"].has(option)):
			return _failed("market fixed option is not authorized for its item")
		var offer: Dictionary = offer_value.duplicate(true)
		offer["schema_version"] = 1
		offers[offer["id"]] = offer
	var serialized: Dictionary = {}
	for item_id: String in items:
		serialized[item_id] = items[item_id].to_dict()
	var content_hash := StateHash.of({"schema_version": 1, "items": serialized,
		"affixes": affixes, "sets": sets, "offers": offers})
	if content_hash.is_empty():
		return _failed("rich catalog is not canonical")
	return {"ok": true, "item_defs": items, "affix_defs": affixes, "set_defs": sets,
		"offers": offers, "content_hash": content_hash, "diagnostic": ""}


static func describe_item(value: Variant) -> Dictionary:
	if not value is LtItemDef and not value is LtRichItemDef:
		return {}
	var legacy: bool = value is LtItemDef
	var slots: Array = [value.equip_slot] if legacy and not value.equip_slot.is_empty() \
		else [] if legacy else value.compatible_slots.duplicate()
	var learned: Dictionary = {"kind": "skill", "id": value.learn_skill_id} \
		if legacy and not value.learn_skill_id.is_empty() else {} if legacy else value.learning.duplicate(true)
	return {"schema_version": int(value.schema_version), "id": String(value.id),
		"display_name": String(value.display_name), "item_type": String(value.item_type),
		"equip_slot": String(slots[0]) if not slots.is_empty() else "", "compatible_slots": slots,
		"rarity": String(value.rarity), "stat_mods": value.stat_mods.duplicate(true),
		"consume_effects": value.consume_effects.duplicate(true),
		"grant_status_ids": value.grant_status_ids.duplicate(), "grant_skill_ids": value.grant_skill_ids.duplicate(),
		"learn_skill_id": String(learned.get("id", "")) if learned.get("kind", "") == "skill" else "",
		"base_value": int(value.base_value), "tags": value.tags.duplicate(),
		"set_id": "" if legacy else String(value.set_id),
		"set_part_key": "" if legacy else String(value.set_part_key),
		"fixed_affix_option_ids": [] if legacy else value.fixed_affix_option_ids.duplicate(),
		"learning": learned, "definition_hash": item_hash(value)}


static func item_hash(value: Variant) -> String:
	return StateHash.of(value.to_dict()) if value is LtItemDef or value is LtRichItemDef else ""


static func is_equipment(value: Variant) -> bool:
	var descriptor := describe_item(value)
	return not descriptor.is_empty() and not (descriptor["compatible_slots"] as Array).is_empty()


static func item_options(value: Variant) -> Array:
	return describe_item(value).get("fixed_affix_option_ids", []).duplicate()


static func learning(value: Variant) -> Dictionary:
	return describe_item(value).get("learning", {}).duplicate(true)


static func fixed_affix_snapshot(affix_id: String, affix_defs: Dictionary) -> Dictionary:
	var parsed := _parse_affix(affix_defs.get(affix_id, null))
	if parsed.is_empty() or parsed["id"] != affix_id:
		return {}
	return {"id": affix_id, "definition_hash": StateHash.of(parsed),
		"stat_mods": parsed["stat_mods"].duplicate(true), "skill_mods": parsed["skill_mods"].duplicate(true),
		"value_delta": parsed["value_delta"]}


static func set_definition(set_id: String, set_defs: Dictionary) -> Dictionary:
	var parsed: Dictionary = _parse_set(set_defs.get(set_id, null))
	return parsed if not parsed.is_empty() and parsed["id"] == set_id else {}


static func _parse_affix(value: Variant) -> Dictionary:
	if not RichItem.exact_keys(value, AFFIX_KEYS) or RichItem.integer(value["schema_version"], 1, 1) == null \
			or not RichItem.identifier(value["id"], "affix.") or not RichItem.text(value["display_name"], 80):
		return {}
	var mods: Variant = RichItem.normalize_mods(value["stat_mods"])
	var skills: Variant = RichItem.normalize_skill_mods(value["skill_mods"])
	var price: Variant = RichItem.integer(value["value_delta"], 0, RichItem.MAX_VALUE)
	if mods == null or skills == null or price == null:
		return {}
	return {"schema_version": 1, "id": value["id"], "display_name": value["display_name"],
		"stat_mods": mods, "skill_mods": skills, "value_delta": price}


static func _parse_set(value: Variant) -> Dictionary:
	if not RichItem.exact_keys(value, SET_KEYS) or RichItem.integer(value["schema_version"], 1, 1) == null \
			or not RichItem.identifier(value["id"], "set.") or not RichItem.text(value["display_name"], 80):
		return {}
	var parts: Variant = RichItem.string_array(value["parts"], 16)
	if parts == null or parts.is_empty() or not value["thresholds"] is Array \
			or value["thresholds"].is_empty() or value["thresholds"].size() > 16:
		return {}
	var thresholds: Array = []
	var previous := 0
	var reaction_ids: Dictionary = {}
	for threshold: Variant in value["thresholds"]:
		if not RichItem.exact_keys(threshold, THRESHOLD_KEYS):
			return {}
		var count: Variant = RichItem.integer(threshold["count"], previous + 1, parts.size())
		var mods: Variant = RichItem.normalize_mods(threshold["stat_mods"])
		var skills: Variant = RichItem.normalize_skill_mods(threshold["skill_mods"])
		if count == null or mods == null or skills == null or not threshold["passive_reactions"] is Array \
				or threshold["passive_reactions"].size() > 16:
			return {}
		var reactions: Array = []
		for raw: Variant in threshold["passive_reactions"]:
			var reaction: Dictionary = parse_set_reaction(raw, value["id"])
			if reaction.is_empty() or reaction_ids.has(reaction["reaction_id"]):
				return {}
			reaction_ids[reaction["reaction_id"]] = true
			reactions.append(reaction)
		thresholds.append({"count": count, "stat_mods": mods, "skill_mods": skills,
			"passive_reactions": reactions})
		previous = count
	return {"schema_version": 1, "id": value["id"], "display_name": value["display_name"],
		"parts": parts, "thresholds": thresholds}


static func parse_set_reaction(value: Variant, set_id: String) -> Dictionary:
	var keys: Array = REACTION_KEYS.duplicate()
	if value is Dictionary and value.get("trigger", "") == "on_hp_below":
		keys.append("trigger_param")
	if not RichItem.exact_keys(value, keys) or value["source_kind"] != "set" \
			or value["source_id"] != set_id or not RichItem.identifier(value["reaction_id"], set_id + ".") \
			or not value["trigger"] in ["on_hit_taken", "on_hp_below"] or value["effect_kind"] != "shield":
		return {}
	var order: Variant = RichItem.integer(value["order"], 0, 1000000)
	var amount: Variant = RichItem.integer(value["amount"], 1, 1000000)
	var charges: Variant = RichItem.integer(value["charges_per_battle"], 1, 1000000)
	if order == null or amount == null or charges == null or int(amount) * int(charges) > 1000000000:
		return {}
	var result: Dictionary = value.duplicate(true)
	result["order"] = order
	result["amount"] = amount
	result["charges_per_battle"] = charges
	if value["trigger"] == "on_hp_below":
		var parameter: Variant = RichItem.integer(value["trigger_param"], 1, 10000)
		if parameter == null:
			return {}
		result["trigger_param"] = parameter
	return result


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "item_defs": {}, "affix_defs": {}, "set_defs": {},
		"offers": {}, "content_hash": "", "diagnostic": reason}
