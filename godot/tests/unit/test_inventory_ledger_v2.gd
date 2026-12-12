extends GutTest
## Pure candidates, conservation and the actual owning Reducer dictionary CAS seam.

const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const ORIGIN := {"kind": "test_fixture", "source_id": "test.ledger", "transaction_id": "transaction.1"}
const SWORD := "item.weapon.old_iron_sword"
const ARMOR := "item.armor.qingzhu_jia"
const POTION := "item.consumable.jinchuang_yao"
const RING := "item.rich.basic_ring"


func _catalog() -> Dictionary:
	return Catalog.load()


func _grant(before: Dictionary, rows: Array) -> Dictionary:
	var catalog: Dictionary = _catalog()
	return Ledger.plan_grant(before, rows, ORIGIN, catalog["item_defs"], catalog["affix_defs"])


func _row(id: String, quantity: Variant = 1, option: String = "") -> Dictionary:
	return {"definition_id": id, "quantity": quantity, "fixed_option_id": option}


func _historical() -> Dictionary:
	var before: Dictionary = LtInventory.new_empty()
	before["owned"] = {SWORD: 3, ARMOR: 2, "item.manual.leiyin_quan_pu": 1,
		POTION: 0, "item.curio.zhenlei_fu": 0}
	before["equipped"]["main_hand"] = SWORD
	before["equipped"]["armor"] = ARMOR
	before["learned_skills"] = ["skill.z", "skill.a"]
	return before


func test_adoption_conserves_copies_zeros_learning_order_and_legacy_slot_meanings() -> void:
	var catalog: Dictionary = _catalog()
	var before: Dictionary = _historical()
	var original := StateHash.of(before)
	var result: Dictionary = Ledger.plan_adopt(before, catalog["item_defs"], catalog["affix_defs"])
	assert_true(result["ok"], result["diagnostic"])
	var after: Dictionary = result["inventory_after"]
	assert_eq(StateHash.of(before), original)
	assert_eq(result["pre_inventory_hash"], original)
	assert_eq(Inventory.counts_projection(after), before["owned"])
	assert_eq(after["learned_skills"], ["skill.z", "skill.a"])
	assert_eq(after["next_instance_seq"], 6)
	assert_eq(after["equipped"]["armor"], Inventory.instance_id(1))
	assert_eq(after["equipped"]["main_hand"], Inventory.instance_id(3))
	assert_true(after["seen_equipment_ids"].has("item.curio.zhenlei_fu"))
	assert_eq(after["instances"].size(), 5)
	assert_true(Inventory.validate_source(after, catalog["item_defs"], catalog["affix_defs"])["ok"])
	assert_eq(Ledger.plan_adopt(before, catalog["item_defs"], catalog["affix_defs"]), result)
	var idempotent: Dictionary = Ledger.plan_adopt(after, catalog["item_defs"], catalog["affix_defs"])
	assert_true(idempotent["ok"])
	assert_false(idempotent["changed"])
	assert_eq(idempotent["inventory_after"], after)


func test_adoption_refuses_large_or_unowned_legacy_without_expanding_or_truncating() -> void:
	var catalog: Dictionary = _catalog()
	var before: Dictionary = LtInventory.new_empty()
	before["owned"][SWORD] = Inventory.MAX_INT
	var original := StateHash.of(before)
	var result: Dictionary = Ledger.plan_adopt(before, catalog["item_defs"])
	assert_false(result["ok"])
	assert_false(result.has("inventory_after"))
	assert_eq(StateHash.of(before), original)
	before = LtInventory.new_empty()
	before["equipped"]["main_hand"] = SWORD
	assert_false(Ledger.plan_adopt(before, catalog["item_defs"])["ok"])
	before = LtInventory.new_empty()
	before["owned"]["item.rich.basic_headwrap"] = 1
	assert_false(Ledger.plan_adopt(before, catalog["item_defs"])["ok"], "a new definition cannot be inferred as historical ownership")
	before = LtInventory.new_empty()
	before["owned"]["item.weapon.missing"] = 1
	assert_false(Ledger.plan_adopt(before, catalog["item_defs"])["ok"])
	before = _historical()
	before["equipped"]["off_hand"] = SWORD
	assert_false(Ledger.plan_adopt(before, catalog["item_defs"])["ok"], "old main-hand gear gains no implicit off-hand permission")


func test_duplicate_grants_conserve_quantities_and_fixed_options_allocate_once_in_source_order() -> void:
	var before: Dictionary = Inventory.new_empty()
	var result: Dictionary = _grant(before, [_row(RING), _row(POTION, 2), _row(RING, 2), _row(POTION, 4),
		_row("item.rich.tieyi_feet", 1, "affix.qinghe.thick_lining"),
		_row("item.rich.tieyi_feet", 1, "affix.qinghe.quick_stitching")])
	assert_true(result["ok"], result["diagnostic"])
	var after: Dictionary = result["inventory_after"]
	assert_eq(Inventory.count(after, RING), 3)
	assert_eq(Inventory.count(after, POTION), 6)
	assert_eq(Inventory.count(after, "item.rich.tieyi_feet"), 2)
	assert_eq(after["next_instance_seq"], 6)
	assert_eq(result["receipt"]["stack_deltas"], {POTION: 6})
	assert_eq(result["receipt"]["assigned_instance_ids"], [Inventory.instance_id(1), Inventory.instance_id(2),
		Inventory.instance_id(3), Inventory.instance_id(4), Inventory.instance_id(5)])
	assert_eq(after["instances"][Inventory.instance_id(4)]["resolved_affixes"][0]["id"], "affix.qinghe.thick_lining")
	assert_eq(after["instances"][Inventory.instance_id(5)]["resolved_affixes"][0]["id"], "affix.qinghe.quick_stitching")
	for index in 5:
		assert_eq(after["instances"][Inventory.instance_id(index + 1)]["origin"]["ordinal"], index)
	assert_eq(before, Inventory.new_empty())
	assert_eq(_grant(before, [_row(RING)]), _grant(before, [_row(RING)]))
	var catalog: Dictionary = _catalog()
	assert_true(Ledger.plan_adopt(after, catalog["item_defs"], catalog["affix_defs"])["ok"])
	assert_false(Ledger.plan_adopt(after, catalog["item_defs"])["ok"], "affixed V2 cannot be normalized without its real affix source")


func test_grant_failure_has_no_candidate_and_never_advances_the_allocator() -> void:
	var before: Dictionary = Inventory.new_empty()
	var cases: Array = [[_row(RING, 1.0)], [_row(RING, true)], [_row(RING, 4097)],
		[_row(POTION, 1, "affix.qinghe.thick_lining")], [_row(RING, 1, "affix.qinghe.thick_lining")]]
	for rows: Array in cases:
		var failed: Dictionary = _grant(before, rows)
		assert_eq(failed.keys().size(), 3)
		assert_false(failed["ok"])
		assert_false(failed.has("inventory_after"))
		assert_eq(before["next_instance_seq"], 1)
	before["stack_counts"][POTION] = Inventory.MAX_INT
	assert_false(_grant(before, [_row(RING), _row(POTION)])["ok"], "a preceding detached allocation is discarded on a later overflow")
	assert_eq(before["instances"], {})
	before = Inventory.new_empty()
	before["next_instance_seq"] = Inventory.MAX_INT
	assert_false(_grant(before, [_row(RING)])["ok"])
	var catalog: Dictionary = _catalog()
	var wrong_origin: Dictionary = ORIGIN.duplicate()
	wrong_origin["ordinal"] = 1
	assert_false(Ledger.plan_grant(Inventory.new_empty(), [_row(RING)], wrong_origin,
		catalog["item_defs"], catalog["affix_defs"])["ok"])


func test_two_ring_slots_require_distinct_instances_and_explicit_assignment_can_swap() -> void:
	var catalog: Dictionary = _catalog()
	var before: Dictionary = _grant(Inventory.new_empty(), [_row(RING, 2)])["inventory_after"]
	var first: String = Inventory.instance_id(1)
	var second: String = Inventory.instance_id(2)
	var equipped: Dictionary = Ledger.plan_equip(before, first, "ring_left", catalog["item_defs"], catalog["affix_defs"])
	assert_true(equipped["ok"])
	before = equipped["inventory_after"]
	assert_false(Ledger.plan_equip(before, first, "ring_right", catalog["item_defs"], catalog["affix_defs"])["ok"])
	before = Ledger.plan_equip(before, second, "ring_right", catalog["item_defs"], catalog["affix_defs"])["inventory_after"]
	var selection: Dictionary = before["equipped"].duplicate()
	selection["ring_left"] = second
	selection["ring_right"] = first
	var swapped: Dictionary = Ledger.plan_replace_equipped(before, selection, catalog["item_defs"], catalog["affix_defs"])
	assert_true(swapped["ok"])
	assert_eq(swapped["inventory_after"]["equipped"]["ring_left"], second)
	selection["ring_right"] = second
	assert_false(Ledger.plan_replace_equipped(before, selection, catalog["item_defs"], catalog["affix_defs"])["ok"])
	assert_false(Ledger.plan_transfer_out(before, first, catalog["item_defs"], catalog["affix_defs"])["ok"])


func test_transfer_out_preserves_seen_history_and_never_reuses_instance_ids() -> void:
	var catalog: Dictionary = _catalog()
	var before: Dictionary = _grant(Inventory.new_empty(), [_row(RING)])["inventory_after"]
	var result: Dictionary = Ledger.plan_transfer_out(before, Inventory.instance_id(1), catalog["item_defs"], catalog["affix_defs"])
	assert_true(result["ok"])
	assert_eq(result["receipt"]["instance"], before["instances"][Inventory.instance_id(1)])
	var after: Dictionary = result["inventory_after"]
	assert_eq(Inventory.counts_projection(after), {RING: 0})
	assert_eq(after["next_instance_seq"], 2)
	var next: Dictionary = _grant(after, [_row(RING)])
	assert_eq(next["receipt"]["assigned_instance_ids"], [Inventory.instance_id(2)])
	assert_false(next["inventory_after"]["instances"].has(Inventory.instance_id(1)))
	assert_true(before["instances"].has(Inventory.instance_id(1)))


func test_skill_study_is_owned_nonconsuming_and_other_unlocks_are_not_fabricated_skills() -> void:
	var catalog: Dictionary = _catalog()
	var before: Dictionary = _grant(Inventory.new_empty(), [_row("item.manual.huqishi"),
		_row("item.manual.shouxi_jue"), _row(POTION)])["inventory_after"]
	var studied: Dictionary = Ledger.plan_learn_skill(before, "item.manual.huqishi", catalog["item_defs"], catalog["affix_defs"])
	assert_true(studied["ok"])
	assert_eq(Inventory.count(studied["inventory_after"], "item.manual.huqishi"), 1)
	assert_eq(studied["inventory_after"]["learned_skills"], ["skill.support.huqishi"])
	assert_false(Ledger.plan_learn_skill(studied["inventory_after"], "item.manual.huqishi", catalog["item_defs"], catalog["affix_defs"])["changed"])
	assert_false(Ledger.plan_learn_skill(before, "item.manual.shouxi_jue", catalog["item_defs"], catalog["affix_defs"])["ok"])
	assert_false(Ledger.plan_learn_skill(Inventory.new_empty(), "item.manual.huqishi", catalog["item_defs"], catalog["affix_defs"])["ok"])
	var taken: Dictionary = Ledger.plan_take_stack(before, POTION, 1, catalog["item_defs"], catalog["affix_defs"])
	assert_true(taken["ok"])
	assert_eq(taken["inventory_after"]["stack_counts"][POTION], 0)
	assert_false(Ledger.plan_take_stack(before, POTION, 1.0, catalog["item_defs"], catalog["affix_defs"])["ok"])
	assert_false(Ledger.plan_take_stack(before, RING, 1, catalog["item_defs"], catalog["affix_defs"])["ok"])


func test_owner_can_atomically_commit_inventory_and_coin_and_reject_stale_expected_child() -> void:
	var before: Dictionary = Inventory.new_empty()
	var plan: Dictionary = _grant(before, [_row(RING)])
	var world := {"inventory": before, "coins": 7}
	var debit: WorldDelta = WorldDelta.from_dict({"target_path": "coins", "op": "add", "value": -2})
	var transitions: Array[Dictionary] = [{"target_path": "", "key": "inventory", "expected": before,
		"value": plan["inventory_after"]}]
	var committed: Variant = Reducer.apply_with_dictionary_transitions(world, [debit], transitions)
	assert_not_null(committed)
	assert_eq(committed["coins"], 5)
	assert_eq(Inventory.count(committed["inventory"], RING), 1)
	assert_eq(world, {"inventory": Inventory.new_empty(), "coins": 7})
	var stale: Dictionary = world.duplicate(true)
	stale["inventory"]["next_instance_seq"] = 2
	assert_null(Reducer.apply_with_dictionary_transitions(stale, [debit], transitions))
	assert_push_error("dictionary slot 'inventory' changed")
	assert_eq(stale["coins"], 7, "a rejected CAS never commits an earlier scalar debit")
	assert_eq(stale["inventory"]["instances"], {})
