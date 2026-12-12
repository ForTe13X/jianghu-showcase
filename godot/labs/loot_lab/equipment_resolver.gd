class_name LtEquipmentResolver
extends RefCounted
## Resolves all sixteen worn slots once; never bakes persistent player stats.

const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")


static func resolve(inventory: Dictionary, item_defs: Dictionary, affix_defs: Dictionary,
		set_defs: Dictionary) -> Dictionary:
	var admission: Dictionary = Inventory.validate_source(inventory, item_defs, affix_defs)
	if not admission["ok"]:
		return _failed(String(admission["diagnostic"]))
	var mods: Dictionary = {}
	var skills: Dictionary = {}
	var statuses: Array = []
	var passives: Array = []
	var sources: Array = []
	var parts_by_set: Dictionary = {}
	for slot: String in Inventory.EQUIP_SLOTS:
		var instance_id: String = inventory["equipped"][slot]
		if instance_id.is_empty():
			continue
		var instance: Dictionary = inventory["instances"][instance_id]
		var descriptor: Dictionary = Catalog.describe_item(item_defs[instance["definition_id"]])
		_add_mods(mods, descriptor["stat_mods"])
		statuses.append_array(descriptor["grant_status_ids"])
		sources.append({"source_kind": "equipment", "source_id": instance_id,
			"source_hash": instance["definition_hash"], "definition_id": instance["definition_id"],
			"slot": slot, "stat_mods": descriptor["stat_mods"].duplicate(true),
			"grant_status_ids": descriptor["grant_status_ids"].duplicate(),
			"skill_mods": {}, "passive_reactions": []})
		for snapshot: Dictionary in instance["resolved_affixes"]:
			_add_mods(mods, snapshot["stat_mods"])
			_add_skill_mods(skills, snapshot["skill_mods"])
			sources.append({"source_kind": "affix", "source_id": snapshot["id"],
				"source_hash": snapshot["definition_hash"], "instance_id": instance_id,
				"stat_mods": snapshot["stat_mods"].duplicate(true), "grant_status_ids": [],
				"skill_mods": snapshot["skill_mods"].duplicate(true), "passive_reactions": []})
		var set_id: String = descriptor["set_id"]
		if not set_id.is_empty():
			if not parts_by_set.has(set_id):
				parts_by_set[set_id] = {}
			parts_by_set[set_id][descriptor["set_part_key"]] = true
	var set_ids: Array = parts_by_set.keys()
	set_ids.sort()
	var set_rows: Array = []
	var reaction_ids: Dictionary = {}
	var shield_budget := 0
	for set_id: String in set_ids:
		var definition: Dictionary = Catalog.set_definition(set_id, set_defs)
		if definition.is_empty():
			return _failed("equipped set source is missing or invalid")
		var part_keys: Array = parts_by_set[set_id].keys()
		part_keys.sort()
		for part_key: String in part_keys:
			if not definition["parts"].has(part_key):
				return _failed("equipped piece is not a declared unique set part")
		var thresholds: Array = []
		for threshold: Dictionary in definition["thresholds"]:
			var active: bool = part_keys.size() >= int(threshold["count"])
			var row: Dictionary = threshold.duplicate(true)
			row["active"] = active
			thresholds.append(row)
			if not active:
				continue
			_add_mods(mods, threshold["stat_mods"])
			_add_skill_mods(skills, threshold["skill_mods"])
			for reaction: Dictionary in threshold["passive_reactions"]:
				if reaction_ids.has(reaction["reaction_id"]):
					return _failed("equipment reactions have duplicate stable identities")
				reaction_ids[reaction["reaction_id"]] = true
				shield_budget += int(reaction["amount"]) * int(reaction["charges_per_battle"])
				if shield_budget > 1000000000:
					return _failed("equipment reaction shield budget exceeds its explicit bound")
				passives.append(reaction.duplicate(true))
			sources.append({"source_kind": "set", "source_id": set_id,
				"source_hash": StateHash.of(definition), "threshold": threshold["count"],
				"stat_mods": threshold["stat_mods"].duplicate(true), "grant_status_ids": [],
				"skill_mods": threshold["skill_mods"].duplicate(true),
				"passive_reactions": threshold["passive_reactions"].duplicate(true)})
		set_rows.append({"set_id": set_id, "display_name": definition["display_name"],
			"part_keys": part_keys, "part_count": part_keys.size(), "thresholds": thresholds})
	passives.sort_custom(func(left: Dictionary, right: Dictionary) -> bool:
		return int(left["order"]) < int(right["order"]) if left["order"] != right["order"] \
			else String(left["reaction_id"]) < String(right["reaction_id"]))
	return {"ok": true, "stat_mods": mods, "grant_status_ids": statuses, "skill_mods": skills,
		"passive_reactions": passives, "set_rows": set_rows, "source_rows": sources, "diagnostic": ""}


static func _add_mods(target: Dictionary, contribution: Dictionary) -> void:
	var keys: Array = contribution.keys()
	keys.sort()
	for key: String in keys:
		target[key] = int(target.get(key, 0)) + int(contribution[key])


static func _add_skill_mods(target: Dictionary, contribution: Dictionary) -> void:
	var ids: Array = contribution.keys()
	ids.sort()
	for skill_id: String in ids:
		if not target.has(skill_id):
			target[skill_id] = {}
		_add_mods(target[skill_id], contribution[skill_id])


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "stat_mods": {}, "grant_status_ids": [], "skill_mods": {},
		"passive_reactions": [], "set_rows": [], "source_rows": [], "diagnostic": reason}
