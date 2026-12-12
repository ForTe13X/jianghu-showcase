extends GutTest
## Public source catalog, ordinary prices and InventoryV2 reducer candidates.
## These detached domain inputs are synthetic checks, not ordinary input evidence.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const Market = preload("res://labs/skeleton_lab/market.gd")
const RichMarket = preload("res://labs/skeleton_lab/build/rich_market.gd")
const FOOD := "item.consumable.qinghe_shaobing"
const CONSUMABLES := ["item.consumable.huipo_dan", "item.consumable.jinchuang_yao", FOOD]


func _state(coin: int = 100) -> Dictionary:
	var state := World.new_hex_game(260904)
	state[World.COIN_KEY] = coin
	assert_true(World.is_valid(state))
	assert_true(Inventory.is_valid(state[World.INVENTORY_KEY]))
	return state


func test_offer_ids_preserve_authored_offers_and_exact_ordinary_consumable_gate() -> void:
	var catalog := Catalog.load()
	assert_true(catalog["ok"], catalog.get("diagnostic", ""))
	var before: Dictionary = catalog["offers"].duplicate(true)
	var expected: Array[String] = []
	for id: String in catalog["offers"]:
		expected.append(id)
	var consumables: Array[String] = []
	for id: String in catalog["item_defs"]:
		var item: Variant = catalog["item_defs"][id]
		if item is LtItemDef and Market.is_buy_catalog_item(item):
			expected.append(id)
			consumables.append(id)
	expected.sort()
	consumables.sort()
	assert_eq(consumables, CONSUMABLES)
	assert_eq(RichMarket.buy_offer_ids(catalog), expected)
	assert_eq(RichMarket.buy_offer_ids(catalog), expected)
	assert_eq(catalog["offers"], before)
	assert_eq(RichMarket.buy_offer_ids({"ok": false}), [])


func test_each_actual_consumable_uses_existing_quote_and_one_lossless_stack_grant() -> void:
	var catalog := Catalog.load()
	for id: String in CONSUMABLES:
		var state := _state()
		var before := state.duplicate(true)
		var item: LtItemDef = catalog["item_defs"][id]
		var prices := Market.quote(item.base_value, Market.current_market_access(state))
		var quote := RichMarket.buy_offer(state, id, catalog)
		assert_true(quote["ok"], quote.get("diagnostic", ""))
		if not quote["ok"]: continue
		assert_eq(quote["definition_id"], id)
		assert_eq(quote["fixed_option_id"], "")
		assert_eq(quote["unit_price"], prices["ask"])
		assert_true(Inventory.valid_origin({"kind": "market_buy", "source_id": id,
			"transaction_id": "market." + StateHash.of([StateHash.of(state), id]), "ordinal": 0}),
			"the real item ID is admitted by the actual ledger provenance parser")
		var plan := RichMarket.plan_buy_v2(state, id, catalog)
		assert_true(plan["ok"], plan.get("diagnostic", ""))
		if not plan["ok"]: continue
		assert_eq(plan, RichMarket.plan_buy_v2(state, id, catalog))
		assert_eq(plan["pre_state_hash"], StateHash.of(before))
		assert_eq(plan["receipt"]["offer_id"], id)
		assert_eq(plan["receipt"]["source_content_hash"], catalog["content_hash"])
		assert_eq(plan["receipt"]["inventory_receipt"]["stack_deltas"], {id: 1})
		assert_eq(plan["receipt"]["inventory_receipt"]["assigned_instance_ids"], [])
		var after: Dictionary = plan["candidate_state"]
		assert_true(World.is_valid(after))
		assert_true(Inventory.validate_source(after[World.INVENTORY_KEY], catalog["item_defs"], catalog["affix_defs"])["ok"])
		assert_eq(Inventory.count(after[World.INVENTORY_KEY], id), Inventory.count(before[World.INVENTORY_KEY], id) + 1)
		assert_eq(after[World.COIN_KEY], 100 - int(prices["ask"]))
		assert_eq(after[World.INVENTORY_KEY]["next_instance_seq"], before[World.INVENTORY_KEY]["next_instance_seq"])
		var restored := after.duplicate(true)
		restored[World.COIN_KEY] = before[World.COIN_KEY]
		restored[World.INVENTORY_KEY]["stack_counts"] = before[World.INVENTORY_KEY]["stack_counts"].duplicate(true)
		assert_eq(restored, before, "no source pin, equipment, RNG or world fact changes")
		assert_eq(state, before)


func test_bought_food_uses_the_existing_complete_v2_consumption_candidate() -> void:
	var state := _state(30)
	state["player"]["hp_max"] = 100
	state["player"]["stats"]["hp"] = 90
	state[World.SATIETY_KEY] = 70
	var catalog := Catalog.load()
	var bought := RichMarket.plan_buy_v2(state, FOOD, catalog)
	assert_true(bought["ok"], bought.get("diagnostic", ""))
	if not bought["ok"]: return
	assert_eq(bought["receipt"]["unit_price"], 17)
	var before: Dictionary = bought["candidate_state"]
	var consumed := World.plan_consume_rich_item(before, FOOD, catalog)
	assert_true(consumed["ok"], consumed.get("diagnostic", ""))
	if not consumed["ok"]: return
	var after: Dictionary = consumed["candidate_state"]
	assert_eq(Inventory.count(after[World.INVENTORY_KEY], FOOD), 0)
	assert_eq(after[World.COIN_KEY], 13)
	assert_eq(World.player_hp(after), 94)
	assert_eq(World.satiety(after), 90)
	var restored := after.duplicate(true)
	restored[World.INVENTORY_KEY]["stack_counts"][FOOD] = 1
	restored["player"]["stats"]["hp"] = 90
	restored[World.SATIETY_KEY] = 70
	assert_eq(restored, before)
	assert_false(World.plan_consume_rich_item(after, FOOD, catalog)["ok"])


func test_unfunded_unknown_and_terminal_requests_refuse_without_candidate_or_mutation() -> void:
	var catalog := Catalog.load()
	var state := _state(16)
	var before := state.duplicate(true)
	var quote := RichMarket.buy_offer(state, FOOD, catalog)
	assert_true(quote["ok"])
	assert_false(quote["affordable"])
	for id: String in [FOOD, "item.weapon.old_iron_sword", "item.consumable.not_authored"]:
		var refused := RichMarket.plan_buy_v2(state, id, catalog)
		assert_false(refused["ok"])
		assert_false(refused.has("candidate_state"))
	assert_eq(state, before)
	var terminal := _state()
	terminal[World.SATIETY_KEY] = 0
	var terminal_before := terminal.duplicate(true)
	assert_true(World.is_run_terminal(terminal))
	assert_false(RichMarket.plan_buy_v2(terminal, FOOD, catalog)["ok"])
	assert_eq(terminal, terminal_before)
