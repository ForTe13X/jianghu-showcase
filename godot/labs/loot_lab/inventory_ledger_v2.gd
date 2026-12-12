class_name LtInventoryLedgerV2
extends RefCounted
## Detached inventory candidates. Caller commits their expected dictionary transition.

const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const RichItem = preload("res://labs/loot_lab/rich_item_def.gd")
const GRANT_KEYS := ["definition_id", "quantity", "fixed_option_id"]


static func plan_adopt(before: Dictionary, item_defs: Dictionary, affix_defs: Dictionary = {}) -> Dictionary:
	if Inventory.is_valid(before):
		if not Inventory.validate_source(before, item_defs, affix_defs)["ok"]:
			return _failed("existing inventory2 needs its full affix source; adoption cannot normalize it")
		return _success(before, before, {"kind": "adopt", "assigned_instance_ids": []})
	if not LtInventory.is_valid(before):
		return _failed("adoption requires the strict historical inventory")
	var ids: Array = before["owned"].keys()
	ids.sort()
	var equipment_count := 0
	var stack_definitions := 0
	var equipment_definitions := 0
	for definition_id: String in ids:
		var item: Variant = item_defs.get(definition_id, null)
		if not item is LtItemDef or item.id != definition_id:
			return _failed("adoption cannot infer a missing or future historical item")
		if Catalog.is_equipment(item):
			equipment_definitions += 1
			var quantity: int = int(before["owned"][definition_id])
			if quantity > Inventory.MAX_INSTANCES - equipment_count:
				return _failed("historical equipment count exceeds the explicit processing bound; original retained")
			equipment_count += quantity
		else:
			stack_definitions += 1
	if stack_definitions > Inventory.MAX_STACK_DEFINITIONS or equipment_definitions > Inventory.MAX_STACK_DEFINITIONS:
		return _failed("historical stack definitions exceed the explicit processing bound")
	var after: Dictionary = Inventory.new_empty()
	after["learned_skills"] = before["learned_skills"].duplicate()
	var assigned: Array = []
	var by_definition: Dictionary = {}
	for definition_id: String in ids:
		var item: Variant = item_defs[definition_id]
		if not Catalog.is_equipment(item):
			after["stack_counts"][definition_id] = before["owned"][definition_id]
			continue
		after["seen_equipment_ids"].append(definition_id)
		by_definition[definition_id] = []
		for _copy_index in int(before["owned"][definition_id]):
			var instance_id: String = Inventory.instance_id(int(after["next_instance_seq"]))
			after["instances"][instance_id] = {"definition_id": definition_id,
				"definition_hash": Catalog.item_hash(item), "resolved_affixes": [],
				"origin": {"kind": "legacy_adoption", "source_id": "legacy.inventory.v1",
					"transaction_id": "adopt:" + StateHash.of(before), "ordinal": assigned.size()}}
			after["next_instance_seq"] = int(after["next_instance_seq"]) + 1
			by_definition[definition_id].append(instance_id)
			assigned.append(instance_id)
	var used: Dictionary = {}
	for slot: String in LtInventory.EQUIP_SLOTS:
		var definition_id: String = before["equipped"][slot]
		if definition_id.is_empty():
			continue
		if not by_definition.has(definition_id) \
				or not Catalog.describe_item(item_defs[definition_id])["compatible_slots"].has(slot):
			return _failed("historical equipped definition is unowned or incompatible")
		var chosen := ""
		for instance_id: String in by_definition[definition_id]:
			if not used.has(instance_id):
				chosen = instance_id
				break
		if chosen.is_empty():
			return _failed("historical equipment references more copies than are owned")
		after["equipped"][slot] = chosen
		used[chosen] = true
	var checked: Dictionary = Inventory.validate_source(after, item_defs, {})
	if not checked["ok"]:
		return _failed("adoption failed source validation: " + String(checked["diagnostic"]))
	return _success(before, after, {"kind": "adopt", "assigned_instance_ids": assigned})


static func plan_grant(before: Dictionary, grants: Variant, origin: Dictionary,
		item_defs: Dictionary, affix_defs: Dictionary) -> Dictionary:
	if not _admitted(before, item_defs, affix_defs):
		return _failed("grant requires source-valid inventory2")
	if not grants is Array or grants.size() > Inventory.MAX_INSTANCES \
			or not RichItem.exact_keys(origin, ["kind", "source_id", "transaction_id"]):
		return _failed("grant rows or origin are malformed")
	var origin_probe: Dictionary = origin.duplicate(true)
	origin_probe["ordinal"] = 0
	if not Inventory.valid_origin(origin_probe):
		return _failed("grant origin is invalid")
	var after: Dictionary = before.duplicate(true)
	var assigned: Array = []
	var stack_deltas: Dictionary = {}
	for grant: Variant in grants:
		if not RichItem.exact_keys(grant, GRANT_KEYS) or not RichItem.identifier(grant["definition_id"], "item.") \
				or typeof(grant["quantity"]) != TYPE_INT or int(grant["quantity"]) < 1 \
				or not RichItem.text(grant["fixed_option_id"], 200, true):
			return _failed("grant row must name an exact positive quantity and authored option")
		var definition_id: String = grant["definition_id"]
		var quantity: int = int(grant["quantity"])
		var item: Variant = item_defs.get(definition_id, null)
		var descriptor: Dictionary = Catalog.describe_item(item)
		if descriptor.is_empty() or descriptor["id"] != definition_id:
			return _failed("grant definition is missing or mismatched")
		var option: String = grant["fixed_option_id"]
		if not Catalog.is_equipment(item):
			if not option.is_empty() or int(after["stack_counts"].get(definition_id, 0)) > Inventory.MAX_INT - quantity:
				return _failed("stack grant has an affix or would overflow")
			after["stack_counts"][definition_id] = int(after["stack_counts"].get(definition_id, 0)) + quantity
			stack_deltas[definition_id] = int(stack_deltas.get(definition_id, 0)) + quantity
			continue
		if quantity > Inventory.MAX_INSTANCES - after["instances"].size() \
				or quantity > Inventory.MAX_INT - int(after["next_instance_seq"]):
			return _failed("equipment grant exceeds processing or sequence bounds")
		var snapshots: Array = []
		if not option.is_empty():
			var snapshot: Dictionary = Catalog.fixed_affix_snapshot(option, affix_defs)
			if snapshot.is_empty() or not descriptor["fixed_affix_option_ids"].has(option):
				return _failed("fixed option is not authorized for this equipment")
			snapshots.append(snapshot)
		if not after["seen_equipment_ids"].has(definition_id):
			after["seen_equipment_ids"].append(definition_id)
		for _copy_index in quantity:
			var instance_id: String = Inventory.instance_id(int(after["next_instance_seq"]))
			if after["instances"].has(instance_id):
				return _failed("instance allocation collides with existing ownership")
			var record_origin: Dictionary = origin.duplicate(true)
			record_origin["ordinal"] = assigned.size()
			after["instances"][instance_id] = {"definition_id": definition_id,
				"definition_hash": descriptor["definition_hash"], "resolved_affixes": snapshots.duplicate(true),
				"origin": record_origin}
			after["next_instance_seq"] = int(after["next_instance_seq"]) + 1
			assigned.append(instance_id)
	after["seen_equipment_ids"].sort()
	if not _admitted(after, item_defs, affix_defs):
		return _failed("complete grant candidate exceeds source or ownership bounds")
	return _success(before, after, {"kind": "grant", "assigned_instance_ids": assigned, "stack_deltas": stack_deltas})


static func plan_equip(before: Dictionary, instance_id: String, slot: String,
		item_defs: Dictionary, affix_defs: Dictionary) -> Dictionary:
	if not _admitted(before, item_defs, affix_defs) or not Inventory.EQUIP_SLOTS.has(slot) \
			or not before["instances"].has(instance_id):
		return _failed("equip requires an owned instance and declared slot")
	var definition_id: String = before["instances"][instance_id]["definition_id"]
	if not Catalog.describe_item(item_defs[definition_id])["compatible_slots"].has(slot):
		return _failed("instance is incompatible with target slot")
	for other_slot: String in Inventory.EQUIP_SLOTS:
		if other_slot != slot and before["equipped"][other_slot] == instance_id:
			return _failed("one instance cannot occupy two slots; use an explicit full assignment to swap")
	var after: Dictionary = before.duplicate(true)
	after["equipped"][slot] = instance_id
	return _success(before, after, {"kind": "equip", "slot": slot, "instance_id": instance_id})


static func plan_unequip(before: Dictionary, slot: String,
		item_defs: Dictionary, affix_defs: Dictionary) -> Dictionary:
	if not _admitted(before, item_defs, affix_defs) or not Inventory.EQUIP_SLOTS.has(slot):
		return _failed("unequip requires source-valid inventory and declared slot")
	var after: Dictionary = before.duplicate(true)
	after["equipped"][slot] = ""
	return _success(before, after, {"kind": "unequip", "slot": slot})


static func plan_replace_equipped(before: Dictionary, selection: Variant,
		item_defs: Dictionary, affix_defs: Dictionary) -> Dictionary:
	if not _admitted(before, item_defs, affix_defs) or not RichItem.exact_keys(selection, Inventory.EQUIP_SLOTS):
		return _failed("equipment assignment must specify the complete sixteen-slot selection")
	var after: Dictionary = before.duplicate(true)
	after["equipped"] = selection.duplicate(true)
	if not _admitted(after, item_defs, affix_defs):
		return _failed("equipment assignment has duplicate, unowned or incompatible instances")
	return _success(before, after, {"kind": "replace_equipped"})


static func plan_take_stack(before: Dictionary, definition_id: String, quantity: Variant,
		item_defs: Dictionary, affix_defs: Dictionary) -> Dictionary:
	if not _admitted(before, item_defs, affix_defs) or typeof(quantity) != TYPE_INT or int(quantity) < 1 \
			or int(before["stack_counts"].get(definition_id, 0)) < int(quantity):
		return _failed("stack removal requires the exact owned positive quantity")
	var after: Dictionary = before.duplicate(true)
	after["stack_counts"][definition_id] = int(after["stack_counts"][definition_id]) - int(quantity)
	return _success(before, after, {"kind": "take_stack", "definition_id": definition_id, "quantity": quantity})


static func plan_transfer_out(before: Dictionary, instance_id: String,
		item_defs: Dictionary, affix_defs: Dictionary) -> Dictionary:
	if not _admitted(before, item_defs, affix_defs) or not before["instances"].has(instance_id):
		return _failed("transfer requires a currently owned equipment instance")
	for slot: String in Inventory.EQUIP_SLOTS:
		if before["equipped"][slot] == instance_id:
			return _failed("equipped instance cannot be sold or transferred")
	var after: Dictionary = before.duplicate(true)
	var transferred: Dictionary = after["instances"][instance_id].duplicate(true)
	after["instances"].erase(instance_id)
	return _success(before, after, {"kind": "transfer_out", "instance_id": instance_id, "instance": transferred})


static func plan_learn_skill(before: Dictionary, manual_id: String,
		item_defs: Dictionary, affix_defs: Dictionary) -> Dictionary:
	if not _admitted(before, item_defs, affix_defs) or Inventory.count(before, manual_id) < 1:
		return _failed("study requires actual manual ownership")
	var descriptor: Dictionary = Catalog.describe_item(item_defs.get(manual_id, null))
	if descriptor.is_empty() or descriptor["item_type"] != "manual" \
			or descriptor["learning"].get("kind", "") != "skill":
		return _failed("manual does not teach a skill; other unlock ledgers belong to martial rules")
	var skill_id: String = descriptor["learning"]["id"]
	var after: Dictionary = before.duplicate(true)
	if not after["learned_skills"].has(skill_id):
		after["learned_skills"].append(skill_id)
	if not _admitted(after, item_defs, affix_defs):
		return _failed("learned-skill ledger exceeds its source bounds")
	return _success(before, after, {"kind": "learn_skill", "manual_id": manual_id, "skill_id": skill_id})


static func _admitted(inventory: Dictionary, item_defs: Dictionary, affix_defs: Dictionary) -> bool:
	return bool(Inventory.validate_source(inventory, item_defs, affix_defs)["ok"])


static func _success(before: Dictionary, after: Dictionary, receipt: Dictionary) -> Dictionary:
	return {"ok": true, "schema_version": 1, "changed": StateHash.of(before) != StateHash.of(after),
		"pre_inventory_hash": StateHash.of(before), "inventory_after": after.duplicate(true),
		"receipt": receipt.duplicate(true), "diagnostic": ""}


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "schema_version": 1, "diagnostic": reason}
