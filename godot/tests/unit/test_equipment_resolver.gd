extends GutTest

const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Resolver = preload("res://labs/loot_lab/equipment_resolver.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const RichItem = preload("res://labs/loot_lab/rich_item_def.gd")
const ORIGIN := {"kind": "test_fixture", "source_id": "test.resolver", "transaction_id": "grant.set"}


func _wear(catalog: Dictionary, ids: Array, option: String = "") -> Dictionary:
	var rows: Array = []
	for id: String in ids:
		rows.append({"definition_id": id, "quantity": 1,
			"fixed_option_id": option if id == "item.rich.tieyi_feet" else ""})
	var plan: Dictionary = Ledger.plan_grant(Inventory.new_empty(), rows, ORIGIN, catalog["item_defs"], catalog["affix_defs"])
	assert_true(plan["ok"], plan["diagnostic"])
	var inv: Dictionary = plan["inventory_after"]
	for index in ids.size():
		var slot: String = Catalog.describe_item(catalog["item_defs"][ids[index]])["compatible_slots"][0]
		inv = Ledger.plan_equip(inv, Inventory.instance_id(index + 1), slot,
			catalog["item_defs"], catalog["affix_defs"])["inventory_after"]
	return inv


func _resolve(inv: Dictionary, catalog: Dictionary) -> Dictionary:
	return Resolver.resolve(inv, catalog["item_defs"], catalog["affix_defs"], catalog["set_defs"])


func test_real_tieyi_thresholds_and_reaction_are_single_projection_with_provenance() -> void:
	var catalog: Dictionary = Catalog.load()
	var two: Dictionary = _wear(catalog, ["item.rich.tieyi_head", "item.rich.tieyi_wrist"])
	var result: Dictionary = _resolve(two, catalog)
	assert_true(result["ok"])
	assert_eq(result["stat_mods"], {"defense": 7, "speed": -1})
	assert_eq(result["skill_mods"], {})
	assert_eq(result["passive_reactions"], [])
	assert_eq(result["set_rows"][0]["part_count"], 2)
	assert_true(result["set_rows"][0]["thresholds"][0]["active"])
	assert_false(result["set_rows"][0]["thresholds"][1]["active"])
	var four: Dictionary = _wear(catalog, ["item.rich.tieyi_head", "item.rich.tieyi_wrist",
		"item.rich.tieyi_belt", "item.rich.tieyi_feet"])
	var original := StateHash.of(four)
	result = _resolve(four, catalog)
	assert_eq(result["stat_mods"], {"defense": 9, "speed": -1})
	assert_eq(result["skill_mods"], {"skill.support.huqishi": {"shield_amount": 2, "recovery_ticks": 3}})
	assert_eq(result["passive_reactions"], [{"reaction_id": "set.qinghe.tieyi.four_guard",
		"source_kind": "set", "source_id": "set.qinghe.tieyi", "order": 10,
		"trigger": "on_hit_taken", "effect_kind": "shield", "amount": 2, "charges_per_battle": 1}])
	assert_eq(result["source_rows"].size(), 6, "four worn sources and two active set thresholds")
	assert_eq(_resolve(four, catalog), result)
	assert_eq(StateHash.of(four), original, "repeated setup projection never bakes persistent stats")
	result["set_rows"][0]["thresholds"][0]["stat_mods"]["defense"] = 999
	assert_eq(_resolve(four, catalog)["stat_mods"]["defense"], 9)


func test_qingzhu_is_a_distinct_tradeoff_and_fixed_boots_resolve_actual_snapshots() -> void:
	var catalog: Dictionary = Catalog.load()
	var inv: Dictionary = _wear(catalog, ["item.rich.qingzhu_head", "item.rich.qingzhu_gloves",
		"item.rich.qingzhu_feet", "item.rich.qingzhu_cloak"])
	var result: Dictionary = _resolve(inv, catalog)
	assert_true(result["ok"])
	assert_eq(result["stat_mods"], {"speed": 3, "attack": 1, "defense": -4})
	assert_eq(result["skill_mods"], {"skill.support.huqishi": {"startup_ticks": -2, "shield_amount": -1}})
	assert_eq(result["passive_reactions"], [])
	var thick: Dictionary = _resolve(_wear(catalog, ["item.rich.tieyi_feet"], "affix.qinghe.thick_lining"), catalog)
	var quick: Dictionary = _resolve(_wear(catalog, ["item.rich.tieyi_feet"], "affix.qinghe.quick_stitching"), catalog)
	assert_eq(thick["stat_mods"], {"defense": 6, "speed": -1})
	assert_eq(quick["stat_mods"], {"defense": -4, "speed": 1})
	assert_eq(thick["source_rows"][1]["source_kind"], "affix")
	assert_eq(thick["source_rows"][1]["instance_id"], Inventory.instance_id(1))
	assert_eq(thick["source_rows"][1]["source_hash"], Catalog.fixed_affix_snapshot("affix.qinghe.thick_lining", catalog["affix_defs"])["definition_hash"])


func test_two_copies_of_same_authored_part_do_not_unlock_two_part_set() -> void:
	var catalog: Dictionary = Catalog.load()
	# Explicit synthetic descriptor tests duplicate-part accounting, never production content.
	var raw: Dictionary = catalog["item_defs"]["item.rich.basic_ring"].to_dict()
	raw["id"] = "item.test.shared_part_ring"
	raw["set_id"] = "set.qinghe.tieyi"
	raw["set_part_key"] = "head"
	catalog["item_defs"][raw["id"]] = RichItem.from_dict(raw)
	var plan: Dictionary = Ledger.plan_grant(Inventory.new_empty(), [
		{"definition_id": raw["id"], "quantity": 2, "fixed_option_id": ""}], ORIGIN,
		catalog["item_defs"], catalog["affix_defs"])
	var inv: Dictionary = plan["inventory_after"]
	inv["equipped"]["ring_left"] = Inventory.instance_id(1)
	inv["equipped"]["ring_right"] = Inventory.instance_id(2)
	var result: Dictionary = _resolve(inv, catalog)
	assert_true(result["ok"])
	assert_eq(result["set_rows"][0]["part_count"], 1)
	assert_false(result["set_rows"][0]["thresholds"][0]["active"])
	assert_eq(result["stat_mods"], {"attack": 2})
	assert_eq(result["passive_reactions"], [])


func test_status_contributions_retain_multiplicity_for_the_owning_status_merge() -> void:
	var catalog: Dictionary = Catalog.load()
	var raw: Dictionary = catalog["item_defs"]["item.rich.basic_ring"].to_dict()
	raw["id"] = "item.test.status_ring"
	raw["grant_status_ids"] = ["status.thunder_ward"]
	catalog["item_defs"][raw["id"]] = RichItem.from_dict(raw)
	var plan: Dictionary = Ledger.plan_grant(Inventory.new_empty(), [
		{"definition_id": raw["id"], "quantity": 2, "fixed_option_id": ""}], ORIGIN,
		catalog["item_defs"], catalog["affix_defs"])
	var inv: Dictionary = plan["inventory_after"]
	inv["equipped"]["ring_left"] = Inventory.instance_id(1)
	inv["equipped"]["ring_right"] = Inventory.instance_id(2)
	assert_eq(_resolve(inv, catalog)["grant_status_ids"], ["status.thunder_ward", "status.thunder_ward"])


func test_changed_set_or_forged_inventory_refuses_all_partial_contributions() -> void:
	var catalog: Dictionary = Catalog.load()
	var inv: Dictionary = _wear(catalog, ["item.rich.tieyi_head", "item.rich.tieyi_wrist",
		"item.rich.tieyi_belt", "item.rich.tieyi_feet"])
	catalog["set_defs"]["set.qinghe.tieyi"]["thresholds"][1]["passive_reactions"][0]["source_kind"] = "mindlaw"
	var result: Dictionary = _resolve(inv, catalog)
	assert_false(result["ok"])
	assert_eq(result["stat_mods"], {})
	assert_eq(result["source_rows"], [])
	assert_eq(result["passive_reactions"], [])
	catalog = Catalog.load()
	inv["instances"][Inventory.instance_id(1)]["definition_hash"] = "0".repeat(64)
	assert_false(_resolve(inv, catalog)["ok"])
