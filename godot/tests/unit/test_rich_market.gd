extends GutTest
## Public source-backed acquisition arithmetic; no native/controller claim.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const RichMarket = preload("res://labs/skeleton_lab/build/rich_market.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const TEST_DIR := "user://test_rich_market_cas"


func after_each() -> void:
	if DirAccess.dir_exists_absolute(TEST_DIR):
		for name: String in DirAccess.get_files_at(TEST_DIR):
			DirAccess.remove_absolute(TEST_DIR.path_join(name))
		DirAccess.remove_absolute(TEST_DIR)


func _scavenged() -> Dictionary:
	var state := World.new_game(43)
	var table_id := World.tile_loot_table_id(state, state["player_tile"])
	var table: LtLootTableDef = World.load_loot_tables()[table_id]
	var rng := RngService.new(43)
	var obtained := World.scavenge(state, table, rng)
	assert_true(obtained["committed"])
	var adopted := World.plan_upgrade_rich_build(obtained["state"], Catalog.load())
	assert_true(adopted["ok"], adopted.get("diagnostic", ""))
	return adopted.get("candidate_state", {})


func _sale_funded() -> Dictionary:
	var state := _scavenged()
	var id := ""
	for instance_id: String in state[World.INVENTORY_KEY]["instances"]:
		if state[World.INVENTORY_KEY]["instances"][instance_id]["definition_id"] == "item.curio.zhenlei_fu":
			id = instance_id
	assert_ne(id, "", "actual Town guaranteed recipe supplies the sale source")
	var sold := RichMarket.plan_sell_v2(state, {"kind": "instance", "instance_id": id}, Catalog.load())
	assert_true(sold["ok"], sold.get("diagnostic", ""))
	return sold.get("candidate_state", {})


func test_one_actual_guaranteed_sale_funds_huqi_study_and_two_new_slots() -> void:
	var state := _sale_funded()
	assert_eq(state[World.COIN_KEY], 12)
	var spent := 0
	for offer: String in ["market.qinghe.huqishi", "market.qinghe.basic_headwrap", "market.qinghe.basic_bracers"]:
		var plan := RichMarket.plan_buy_v2(state, offer, Catalog.load())
		assert_true(plan["ok"], plan.get("diagnostic", ""))
		if not plan["ok"]:
			return
		spent += int(plan["receipt"]["unit_price"])
		state = plan["candidate_state"]
	assert_eq(spent, 9)
	assert_eq(state[World.COIN_KEY], 3)
	assert_eq(Inventory.count(state[World.INVENTORY_KEY], "item.manual.huqishi"), 1)
	assert_eq(Inventory.count(state[World.INVENTORY_KEY], "item.rich.basic_headwrap"), 1)
	assert_eq(Inventory.count(state[World.INVENTORY_KEY], "item.rich.basic_bracers"), 1)
	var studied := World.plan_study_rich_manual(state, "item.manual.huqishi", Catalog.load(), MartialCatalog.load_catalog())
	assert_true(studied["ok"], studied.get("diagnostic", ""))
	assert_eq(studied["candidate_state"][World.INVENTORY_KEY]["learned_skills"], ["skill.support.huqishi"])
	assert_eq(Inventory.count(studied["candidate_state"][World.INVENTORY_KEY], "item.manual.huqishi"), 1)


func test_quote_and_replanning_never_allocate_or_spend_and_same_base_is_exact() -> void:
	var state := _sale_funded()
	var before := StateHash.of(state)
	var quote := RichMarket.buy_offer(state, "market.qinghe.basic_headwrap", Catalog.load())
	assert_true(quote["ok"])
	assert_eq(StateHash.of(state), before)
	var first := RichMarket.plan_buy_v2(state, "market.qinghe.basic_headwrap", Catalog.load())
	var retry := RichMarket.plan_buy_v2(state, "market.qinghe.basic_headwrap", Catalog.load())
	assert_true(first["ok"])
	assert_eq(first, retry, "a staged retry reuses the same instance/receipt identity")
	assert_eq(StateHash.of(state), before)
	assert_eq(first["candidate_state"][World.INVENTORY_KEY]["next_instance_seq"], state[World.INVENTORY_KEY]["next_instance_seq"] + 1)


func test_unfunded_unknown_and_wrong_locality_offers_refuse_before_changes() -> void:
	var state := _scavenged()
	var before := StateHash.of(state)
	assert_false(RichMarket.plan_buy_v2(state, "market.qinghe.huqishi", Catalog.load())["ok"])
	assert_false(RichMarket.plan_buy_v2(state, "market.qinghe.fake_free_gear", Catalog.load())["ok"])
	assert_eq(StateHash.of(state), before)
	# Explicit synthetic locality mutation probes the gate; it is not travel evidence.
	for tile_id: String in state["world"]["tiles"]:
		if tile_id != World.WORLD_START_TILE:
			state["player_tile"] = tile_id
			break
	assert_true(World.is_valid(state))
	assert_false(RichMarket.buy_offer(state, "market.qinghe.huqishi", Catalog.load())["ok"])


func test_instance_sale_does_not_guess_a_copy_from_definition_or_sell_worn_gear() -> void:
	var state := _scavenged()
	assert_false(RichMarket.plan_sell_v2(state, {"kind": "stack", "definition_id": "item.curio.zhenlei_fu", "quantity": 1}, Catalog.load())["ok"])
	assert_false(RichMarket.plan_sell_v2(state, {"kind": "instance", "instance_id": "item.curio.zhenlei_fu"}, Catalog.load())["ok"])
	var id := ""
	for instance_id: String in state[World.INVENTORY_KEY]["instances"]:
		if state[World.INVENTORY_KEY]["instances"][instance_id]["definition_id"] == "item.curio.zhenlei_fu":
			id = instance_id
	var selection: Dictionary = state[World.MARTIAL_BUILD_KEY]["current"].duplicate(true)
	selection["equipment_by_slot"] = state[World.INVENTORY_KEY]["equipped"].duplicate(true)
	selection["equipment_by_slot"]["trinket"] = id
	var worn := World.plan_apply_rich_build(state, selection, "", Catalog.load(), MartialCatalog.load_catalog())
	assert_true(worn["ok"], worn.get("diagnostic", ""))
	if worn["ok"]:
		assert_false(RichMarket.plan_sell_v2(worn["candidate_state"], {"kind": "instance", "instance_id": id}, Catalog.load())["ok"])


func test_stale_disk_compare_cannot_publish_staged_coin_or_instance_sequence() -> void:
	var state := _sale_funded()
	assert_true(SaveManager.save(TEST_DIR, state))
	var plan := RichMarket.plan_buy_v2(state, "market.qinghe.basic_headwrap", Catalog.load())
	assert_true(plan["ok"])
	var other: Variant = Reducer.apply(state, [WorldDelta.from_dict({"target_path": World.COIN_KEY,
		"op": "add", "value": 1, "source_system": "test_fixture", "reason": "synthetic_other_writer"})])
	assert_true(SaveManager.save(TEST_DIR, other))
	assert_false(SaveManager.save_if_latest_matches(TEST_DIR, plan["pre_state_hash"], plan["candidate_state"], World.save_state_migrations()))
	assert_push_error("latest committed state changed")
	var actual: Dictionary = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_eq(actual, other)
	assert_eq(actual[World.INVENTORY_KEY]["next_instance_seq"], state[World.INVENTORY_KEY]["next_instance_seq"])
	assert_eq(Inventory.count(actual[World.INVENTORY_KEY], "item.rich.basic_headwrap"), 0)


func test_v2_scavenge_preserves_report_draws_resource_costs_and_cooldown() -> void:
	var old := World.new_game(43)
	var rich: Dictionary = World.plan_upgrade_rich_build(old, Catalog.load())["candidate_state"]
	var table: LtLootTableDef = World.load_loot_tables()[World.tile_loot_table_id(old, old["player_tile"])]
	var old_rng := RngService.new(43)
	var rich_rng := RngService.new(43)
	var a := World.scavenge(old, table, old_rng)
	var b := World.scavenge(rich, table, rich_rng, Catalog.load())
	assert_true(a["committed"])
	assert_true(b["committed"])
	assert_eq(a["items"], b["items"])
	assert_eq(a["commodities"], b["commodities"])
	assert_eq(old_rng.snapshot_cursors(), rich_rng.snapshot_cursors())
	assert_eq(Inventory.counts_projection(b["state"][World.INVENTORY_KEY]), a["state"][World.INVENTORY_KEY]["owned"])
	assert_eq(b["state"]["world"], a["state"]["world"])
	assert_eq(b["state"][World.SCAVENGED_KEY], a["state"][World.SCAVENGED_KEY])
	assert_false(World.scavenge(b["state"], table, rich_rng, Catalog.load())["committed"])


func test_missing_explicit_v2_catalog_and_old_market_do_not_touch_rng_or_crash() -> void:
	var state: Dictionary = World.plan_upgrade_rich_build(World.new_game(43), Catalog.load())["candidate_state"]
	var rng := RngService.new(43)
	var table: LtLootTableDef = World.load_loot_tables()[World.tile_loot_table_id(state, state["player_tile"])]
	var before := StateHash.of(state)
	var cursors := rng.snapshot_cursors()
	assert_false(World.scavenge(state, table, rng)["committed"])
	assert_eq(StateHash.of(state), before)
	assert_eq(rng.snapshot_cursors(), cursors)
	var old_offer := SkeletonMarket.offer(state, World.load_item_defs()["item.consumable.jinchuang_yao"], "buy")
	assert_false(old_offer["allowed"])
