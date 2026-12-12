extends GutTest

const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")


func _owned_boots(option: String = "affix.qinghe.thick_lining") -> Dictionary:
	var catalog: Dictionary = Catalog.load()
	var plan: Dictionary = Ledger.plan_grant(Inventory.new_empty(), [
		{"definition_id": "item.rich.tieyi_feet", "quantity": 2, "fixed_option_id": option}],
		{"kind": "test_fixture", "source_id": "test.inventory", "transaction_id": "grant.boots"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(plan["ok"], plan["diagnostic"])
	return plan["inventory_after"]


func test_empty_inventory_has_one_quantity_authority_and_preserves_five_slot_meanings() -> void:
	var inv: Dictionary = Inventory.new_empty()
	assert_true(Inventory.is_valid(inv))
	assert_eq(inv.size(), 7)
	assert_eq(inv["equipped"].size(), 16)
	assert_eq(Inventory.EQUIP_SLOTS.slice(0, 5), Array(LtInventory.EQUIP_SLOTS))
	assert_false(inv.has("owned"))
	assert_eq(Inventory.counts_projection(inv), {})
	var catalog: Dictionary = Catalog.load()
	assert_true(Inventory.validate_source(inv, catalog["item_defs"], catalog["affix_defs"])["ok"])


func test_strict_shape_rejects_extra_authorities_float_counters_and_duplicate_worn_instances() -> void:
	assert_false(Inventory.is_valid(null))
	assert_false(Inventory.is_valid([]))
	var cases: Array = []
	var inv: Dictionary = Inventory.new_empty()
	inv["owned"] = {}
	cases.append(inv)
	inv = Inventory.new_empty()
	inv.erase("stack_counts")
	cases.append(inv)
	inv = Inventory.new_empty()
	inv["next_instance_seq"] = 1.0
	cases.append(inv)
	inv = Inventory.new_empty()
	inv["schema_version"] = 2.0
	cases.append(inv)
	inv = Inventory.new_empty()
	inv["stack_counts"] = {"item.consumable.jinchuang_yao": 1.0}
	cases.append(inv)
	inv = Inventory.new_empty()
	inv["seen_equipment_ids"] = ["item.rich.tieyi_feet", "item.rich.basic_headwrap"]
	cases.append(inv)
	inv = _owned_boots()
	inv["equipped"]["feet"] = Inventory.instance_id(1)
	inv["equipped"]["head"] = Inventory.instance_id(1)
	cases.append(inv)
	inv = _owned_boots()
	inv["next_instance_seq"] = 2
	cases.append(inv)
	inv = _owned_boots()
	inv["stack_counts"]["item.rich.tieyi_feet"] = 0
	cases.append(inv)
	for malformed: Variant in cases:
		assert_false(Inventory.is_valid(malformed))


func test_source_gate_rejects_hash_and_resolved_affix_forgery() -> void:
	var catalog: Dictionary = Catalog.load()
	var inv: Dictionary = _owned_boots()
	var instance_id: String = Inventory.instance_id(1)
	assert_true(Inventory.validate_source(inv, catalog["item_defs"], catalog["affix_defs"])["ok"])
	assert_eq(Inventory.instance_value(inv["instances"][instance_id], catalog["item_defs"], catalog["affix_defs"]), 4)
	var bad: Dictionary = inv.duplicate(true)
	bad["instances"][instance_id]["definition_hash"] = "0".repeat(64)
	assert_true(Inventory.is_valid(bad), "shape cannot authenticate a source hash")
	assert_false(Inventory.validate_source(bad, catalog["item_defs"], catalog["affix_defs"])["ok"])
	bad = inv.duplicate(true)
	bad["instances"][instance_id]["resolved_affixes"][0]["stat_mods"]["defense"] = 999
	assert_true(Inventory.is_valid(bad))
	assert_false(Inventory.validate_source(bad, catalog["item_defs"], catalog["affix_defs"])["ok"])
	assert_null(Inventory.instance_value(bad["instances"][instance_id], catalog["item_defs"], catalog["affix_defs"]))
	bad = inv.duplicate(true)
	bad["instances"][instance_id]["resolved_affixes"].append(bad["instances"][instance_id]["resolved_affixes"][0].duplicate(true))
	assert_false(Inventory.is_valid(bad), "one affix cannot be counted twice on one instance")
	bad = inv.duplicate(true)
	bad["instances"][instance_id]["resolved_affixes"][0]["value_delta"] = 1.0
	assert_false(Inventory.is_valid(bad))


func test_read_projections_preserve_zero_history_and_return_copies() -> void:
	var inv: Dictionary = _owned_boots()
	inv["seen_equipment_ids"].append("item.rich.basic_headwrap")
	inv["seen_equipment_ids"].sort()
	inv["stack_counts"]["item.consumable.jinchuang_yao"] = 0
	assert_eq(Inventory.count(inv, "item.rich.tieyi_feet"), 2)
	assert_eq(Inventory.counts_projection(inv), {"item.rich.basic_headwrap": 0,
		"item.rich.tieyi_feet": 2, "item.consumable.jinchuang_yao": 0})
	var copy: Dictionary = Inventory.instance(inv, Inventory.instance_id(1))
	copy["resolved_affixes"][0]["stat_mods"]["defense"] = 500
	assert_eq(inv["instances"][Inventory.instance_id(1)]["resolved_affixes"][0]["stat_mods"]["defense"], 5)
	var catalog: Dictionary = Catalog.load()
	inv["equipped"]["feet"] = Inventory.instance_id(1)
	var rows: Array = Inventory.equipped_rows(inv, catalog["item_defs"])
	assert_eq(rows.size(), 16)
	rows[9]["resolved_affixes"][0]["stat_mods"]["defense"] = 700
	assert_eq(inv["instances"][Inventory.instance_id(1)]["resolved_affixes"][0]["stat_mods"]["defense"], 5)


func test_instance_serial_parser_rejects_aliases_and_overflow() -> void:
	assert_eq(Inventory.instance_id(1), "equip.player.i0000000000000000001")
	assert_eq(Inventory.instance_sequence(Inventory.instance_id(Inventory.MAX_INT)), Inventory.MAX_INT)
	for invalid: Variant in ["equip.player.i1", "equip.player.i00000000000000000+1",
		"equip.player.i9223372036854775808", "equip.player.i000000000000000000x", 1]:
		assert_eq(Inventory.instance_sequence(invalid), -1)
