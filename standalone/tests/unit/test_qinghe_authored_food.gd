extends GutTest
## A26 authored Qinghe food vertical slice. This suite owns no schema or test-only
## gameplay implementation: it drives the production loaders, projections, reducer
## transaction, save boundary, Town locality and cold-load path.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const ITEM_ID := "item.consumable.qinghe_shaobing"
const TEST_SAVE_DIR := "user://test_qinghe_authored_food_a26"
const ITEM_PATH := "res://labs/loot_lab/data/items/qinghe_shaobing.json"
const LOOT_DIR := "res://labs/loot_lab/data/loot/"


func before_each() -> void:
	_wipe_test_dir()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_test_dir()


func _wipe_test_dir() -> void:
	var abs_dir := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	if not DirAccess.dir_exists_absolute(abs_dir):
		return
	var dir := DirAccess.open(abs_dir)
	if dir == null:
		return
	for name in dir.get_files():
		dir.remove(name)
	DirAccess.remove_absolute(abs_dir)


func _boot() -> SkeletonMain:
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(260904)
	add_child_autofree(main)
	return main


func _food() -> LtItemDef:
	return SkeletonGameState.load_item_defs().get(ITEM_ID, null) as LtItemDef


func _food_state(hp: int = 90, satiety: int = 70, owned: int = 1,
		coin: int = 30) -> Dictionary:
	var state := SkeletonGameState.new_game(260904)
	state[SkeletonGameState.COIN_KEY] = coin
	state[SkeletonGameState.SATIETY_KEY] = satiety
	(state["player"] as Dictionary)["hp_max"] = 100
	((state["player"] as Dictionary)["stats"] as Dictionary)["hp"] = hp
	var holdings: Dictionary = (state["inventory"] as Dictionary)["owned"]
	if owned < 0:
		holdings.erase(ITEM_ID)
	else:
		holdings[ITEM_ID] = owned
	assert_true(SkeletonGameState.is_valid(state), "A26 fixture must remain canonical")
	return state


func _food_row(state: Dictionary, defs: Dictionary = {}) -> Dictionary:
	var catalog := defs if not defs.is_empty() else SkeletonGameState.load_item_defs()
	for raw in SkeletonMain._consume_choices(state, catalog):
		var row := raw as Dictionary
		if String(row.get("id", "")) == ITEM_ID:
			return row
	return {}


func _delta_dicts(plan: Dictionary) -> Array:
	var out: Array = []
	for raw in (plan["deltas"] as Array):
		out.append((raw as WorldDelta).to_dict())
	return out


func _save_bytes() -> PackedByteArray:
	return FileAccess.get_file_as_bytes(ProjectSettings.globalize_path(
		TEST_SAVE_DIR.path_join("save.json")))


func _start_town_with(main: SkeletonMain, state: Dictionary) -> SkeletonQingheTownScreen:
	main.call("_on_new_game_requested")
	main.set("_state", state)
	assert_true(SaveManager.save(TEST_SAVE_DIR, state))
	main.call("_refresh_town_after_inventory")
	return main.current_screen() as SkeletonQingheTownScreen


func _stand_at_market(town: SkeletonQingheTownScreen) -> void:
	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_true(town.market_context_allowed())


func test_exact_item_and_loot_reference_are_loaded_without_hidden_behavior() -> void:
	var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string(ITEM_PATH))
	assert_eq(raw, {
		"schema_version": 1.0, "id": ITEM_ID, "display_name": "清河烧饼",
		"item_type": "consumable", "rarity": "common",
		"consume_effects": {"hp": 4.0, "satiety": 20.0}, "base_value": 15.0,
		"tags": ["food", "local_product", "perishable"],
	})
	var food := _food()
	assert_not_null(food)
	if food == null:
		return
	assert_eq(food.consume_effects, {"hp": 4, "satiety": 20})
	assert_eq(food.stat_mods, {})
	assert_eq(food.grant_status_ids, [])
	assert_eq(food.grant_skill_ids, [])
	assert_eq(food.learn_skill_id, "")
	assert_eq(food.equip_slot, "")

	var references := 0
	var market_weight := -1
	for file_name in DirAccess.get_files_at(LOOT_DIR):
		if not file_name.ends_with(".json"):
			continue
		var table_v: Variant = JSON.parse_string(FileAccess.get_file_as_string(LOOT_DIR + file_name))
		assert_eq(typeof(table_v), TYPE_DICTIONARY)
		if not table_v is Dictionary:
			continue
		var table := table_v as Dictionary
		for entry_v in (table.get("entries", []) as Array):
			var entry := entry_v as Dictionary
			if String(entry.get("item_id", "")) == ITEM_ID:
				references += 1
				if file_name == "market_common.json":
					market_weight = int(entry.get("weight", -1))
		assert_false((table.get("guaranteed", []) as Array).has(ITEM_ID),
			"recovery food may never move into a guaranteed drop")
	assert_eq(references, 1)
	assert_eq(market_weight, 60)


func test_market_quote_projection_and_buy_plan_use_the_production_item() -> void:
	var state := _food_state(90, 70, -1, 30)
	var before := state.duplicate(true)
	var defs := SkeletonGameState.load_item_defs()
	var food: LtItemDef = defs[ITEM_ID]
	assert_eq(SkeletonMarket.current_market_access(state), 9000)
	assert_eq(SkeletonMarket.quote(food.base_value, 9000), {"bid": 13, "ask": 17})
	var market := SkeletonMain._market_projection(state, defs)
	var ids: Array = []
	var food_row: Dictionary = {}
	for raw in (market["buy_rows"] as Array):
		var row := raw as Dictionary
		ids.append(String(row["item_id"]))
		if String(row["item_id"]) == ITEM_ID:
			food_row = row
	assert_eq(ids, [
		"item.consumable.huipo_dan", "item.consumable.jinchuang_yao", ITEM_ID,
	])
	assert_eq(food_row, {
		"side": "buy", "item_id": ITEM_ID, "display_name": "清河烧饼",
		"unit_price": 17, "allowed": true, "reason": "ok", "owned": 0,
		"equipped_count": 0, "sellable_count": 0,
	})
	var planned: Dictionary = SkeletonMarket.plan(state, ITEM_ID, SkeletonMarket.SIDE_BUY)
	assert_eq(_delta_dicts(planned), [
		{"target_path": SkeletonGameState.COIN_KEY, "op": "add", "value": -17,
			"source_system": SkeletonMarket.SOURCE_SYSTEM, "reason": "market_buy"},
		{"target_path": WorldDelta.join_segments(["inventory", "owned", ITEM_ID]),
			"op": "set", "value": 1, "source_system": SkeletonMarket.SOURCE_SYSTEM,
			"reason": "market_buy"},
	])
	assert_eq((planned["settlement"] as Dictionary)["coin_after"], 13)
	var committed: Dictionary = SkeletonMain._commit_market_plan(state, planned)
	var after := committed["state"] as Dictionary
	assert_eq(int(after[SkeletonGameState.COIN_KEY]), 13)
	assert_eq(int(after["inventory"]["owned"][ITEM_ID]), 1)
	var restored := after.duplicate(true)
	restored[SkeletonGameState.COIN_KEY] = 30
	restored["inventory"]["owned"].erase(ITEM_ID)
	assert_eq(restored, before, "buy may change only coin and this item's owned path")
	assert_eq(state, before, "market planning/commit must leave its live input untouched")


func test_food_projection_is_exact_fifteen_keys_and_copy_uses_only_the_dto() -> void:
	var state := _food_state(98, 90)
	var before := StateHash.of(state)
	var row := _food_row(state)
	var keys: Array = row.keys()
	keys.sort()
	assert_eq(keys, [
		"count", "display_name", "heal", "hp_after", "hp_before", "hp_cap", "id",
		"is_food", "satiety", "satiety_after", "satiety_before", "satiety_cap",
		"satiety_waste", "usable", "waste",
	])
	assert_eq(row, {
		"id": ITEM_ID, "display_name": "清河烧饼", "heal": 4, "satiety": 20,
		"usable": true, "count": 1, "waste": 2, "satiety_waste": 10,
		"is_food": true, "hp_before": 98, "hp_after": 100, "hp_cap": 100,
		"satiety_before": 90, "satiety_after": 100, "satiety_cap": 100,
	})
	assert_eq(SkeletonWorldScreen._consume_text(row),
		"食用 清河烧饼 ×1（气血 98→100/100 · 浪费 2；温饱 90→100/100 · 浪费 10）")
	assert_eq(StateHash.of(state), before, "projection and copy are read-only")


func test_consume_plan_commit_is_one_exact_ordered_batch_with_closed_receipt() -> void:
	var state := _food_state()
	var snapshot := state.duplicate(true)
	var food := _food()
	var plan_a: Dictionary = SkeletonMain._plan_consume_transaction(state, ITEM_ID, food)
	var plan_b: Dictionary = SkeletonMain._plan_consume_transaction(state, ITEM_ID, food)
	assert_eq(_delta_dicts(plan_a), _delta_dicts(plan_b))
	assert_eq(plan_a["receipt"], plan_b["receipt"])
	assert_eq(_delta_dicts(plan_a), [
		{"target_path": WorldDelta.join_segments(["inventory", "owned", ITEM_ID]),
			"op": "add", "value": -1, "source_system": LtLootLedger.SOURCE_SYSTEM,
			"reason": "consume"},
		{"target_path": "player.stats.hp", "op": "set", "value": 94,
			"source_system": SkeletonGameState.SOURCE, "reason": "consume_heal"},
		{"target_path": SkeletonGameState.SATIETY_KEY, "op": "set", "value": 90,
			"source_system": SkeletonGameState.SOURCE, "reason": "consume_satiety"},
	])
	var draft := plan_a["receipt"] as Dictionary
	assert_eq(draft.size(), 19)
	assert_eq(draft["pre_state_hash"], StateHash.of(state))
	var committed: Dictionary = SkeletonMain._commit_consume_transaction(
		state, ITEM_ID, food, plan_a)
	assert_eq((committed["receipt"] as Dictionary).size(), 19)
	var after := committed["state"] as Dictionary
	assert_eq(int(after["inventory"]["owned"][ITEM_ID]), 0)
	assert_eq(SkeletonGameState.player_hp(after), 94)
	assert_eq(SkeletonGameState.satiety(after), 90)
	var restored := after.duplicate(true)
	restored["inventory"]["owned"][ITEM_ID] = 1
	restored["player"]["stats"]["hp"] = 90
	restored[SkeletonGameState.SATIETY_KEY] = 70
	assert_eq(restored, snapshot, "no path outside inventory/hp/satiety may change")
	assert_eq(state, snapshot, "planning and reducing must not mutate the live input")


func test_one_full_dimension_commits_the_other_and_both_full_rejects() -> void:
	var food := _food()
	var hp_full := _food_state(100, 80)
	var hp_plan: Dictionary = SkeletonMain._plan_consume_transaction(hp_full, ITEM_ID, food)
	assert_eq(_delta_dicts(hp_plan).size(), 2)
	var hp_commit: Dictionary = SkeletonMain._commit_consume_transaction(
		hp_full, ITEM_ID, food, hp_plan)
	assert_eq(SkeletonGameState.player_hp(hp_commit["state"]), 100)
	assert_eq(SkeletonGameState.satiety(hp_commit["state"]), 100)
	assert_eq(int(hp_commit["receipt"]["hp_waste"]), 4)
	assert_eq(int(hp_commit["receipt"]["satiety_waste"]), 0)

	var satiety_full := _food_state(96, 100)
	var satiety_plan: Dictionary = SkeletonMain._plan_consume_transaction(
		satiety_full, ITEM_ID, food)
	assert_eq(_delta_dicts(satiety_plan).size(), 2)
	var satiety_commit: Dictionary = SkeletonMain._commit_consume_transaction(
		satiety_full, ITEM_ID, food, satiety_plan)
	assert_eq(SkeletonGameState.player_hp(satiety_commit["state"]), 100)
	assert_eq(SkeletonGameState.satiety(satiety_commit["state"]), 100)
	assert_eq(int(satiety_commit["receipt"]["hp_waste"]), 0)
	assert_eq(int(satiety_commit["receipt"]["satiety_waste"]), 20)

	var both_full := _food_state(100, 100)
	var row := _food_row(both_full)
	assert_false(bool(row["usable"]))
	assert_eq(int(row["waste"]), 4)
	assert_eq(int(row["satiety_waste"]), 20)
	assert_null(SkeletonMain._plan_consume_transaction(both_full, ITEM_ID, food))
	assert_push_error("气血已满且温饱已满")
	assert_eq(int(both_full["inventory"]["owned"][ITEM_ID]), 1)


func test_tampered_delta_and_receipt_are_rejected_before_state_escape() -> void:
	var state := _food_state()
	var food := _food()
	var plan: Dictionary = SkeletonMain._plan_consume_transaction(state, ITEM_ID, food)
	var wrong_delta := plan.duplicate(true)
	(wrong_delta["deltas"] as Array)[0] = WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments(["inventory", "owned", ITEM_ID]),
		"op": "add", "value": -2, "source_system": LtLootLedger.SOURCE_SYSTEM,
		"reason": "consume",
	})
	assert_null(SkeletonMain._commit_consume_transaction(state, ITEM_ID, food, wrong_delta))
	assert_push_error("delta 0 stale/tampered")
	var wrong_receipt := plan.duplicate(true)
	(wrong_receipt["receipt"] as Dictionary)["hp_after"] = 99
	assert_null(SkeletonMain._commit_consume_transaction(state, ITEM_ID, food, wrong_receipt))
	assert_push_error("receipt draft stale/tampered")
	var wrong_order := plan.duplicate(true)
	var ordered := (wrong_order["deltas"] as Array)
	var first: Variant = ordered[0]
	ordered[0] = ordered[1]
	ordered[1] = first
	assert_null(SkeletonMain._commit_consume_transaction(state, ITEM_ID, food, wrong_order))
	assert_push_error("delta 0 stale/tampered")
	var extra := plan.duplicate(true)
	(extra["deltas"] as Array).append((plan["deltas"] as Array)[0])
	assert_null(SkeletonMain._commit_consume_transaction(state, ITEM_ID, food, extra))
	assert_push_error("delta count/order")
	assert_eq(SkeletonGameState.player_hp(state), 90)
	assert_eq(int(state["inventory"]["owned"][ITEM_ID]), 1)


func test_absent_catalog_stale_coin_zero_ownership_terminal_and_bad_defs_fail_closed() -> void:
	var state := _food_state(90, 70, -1, 30)
	var defs := SkeletonGameState.load_item_defs()
	var absent_defs := defs.duplicate()
	absent_defs.erase(ITEM_ID)
	assert_true(_food_row(state, absent_defs).is_empty())
	var absent_market := SkeletonMain._market_projection(state, absent_defs)
	for raw in (absent_market["buy_rows"] as Array):
		assert_ne(String((raw as Dictionary)["item_id"]), ITEM_ID)

	var poor := state.duplicate(true)
	poor[SkeletonGameState.COIN_KEY] = 16
	var poor_offer := SkeletonMarket.offer(poor, defs[ITEM_ID], SkeletonMarket.SIDE_BUY)
	assert_false(bool(poor_offer["allowed"]))
	assert_eq(String(poor_offer["reason"]), SkeletonMarket.REASON_INSUFFICIENT_COIN)
	assert_null(SkeletonMarket.plan(poor, ITEM_ID, SkeletonMarket.SIDE_BUY))
	assert_push_error("insufficient_coin")

	var zero_owned := _food_state(90, 70, 0)
	assert_true(_food_row(zero_owned).is_empty())
	assert_null(SkeletonMain._plan_consume_transaction(zero_owned, ITEM_ID, defs[ITEM_ID]))
	assert_push_error("持有数 0 < 1")

	var terminal := _food_state(90, 0, 1)
	assert_eq(String(SkeletonMain._market_projection(terminal, defs)["status"]), "terminal")
	assert_null(SkeletonMain._plan_consume_transaction(terminal, ITEM_ID, defs[ITEM_ID]))
	assert_push_error("本局已终止")

	var mismatch := _raw_food_def("item.consumable.not_shaobing", "consumable", {"hp": 4})
	assert_false(SkeletonMain._valid_consume_item(ITEM_ID, mismatch))
	assert_push_error("key/id 不匹配")
	var wrong_type := _raw_food_def(ITEM_ID, "weapon", {"hp": 4})
	assert_false(SkeletonMain._valid_consume_item(ITEM_ID, wrong_type))
	assert_push_error("不可服用")
	for effects in [{}, {"qi": 4}, {"hp": 1.5}, {"hp": 0}, {"hp": 41}]:
		var malformed := _raw_food_def(ITEM_ID, "consumable", effects)
		assert_false(SkeletonMain._valid_consume_item(ITEM_ID, malformed))
		assert_push_error("没有可服用效果" if effects.is_empty() else "效果")


func _raw_food_def(item_id: String, item_type: String, effects: Dictionary) -> LtItemDef:
	var item := LtItemDef.new()
	item.id = item_id
	item.display_name = "A26 malformed fixture"
	item.item_type = item_type
	item.consume_effects = effects.duplicate(true)
	return item


func test_save_failure_keeps_live_save_rng_receipt_town_and_coordinate_exact() -> void:
	var main := _boot()
	var state := _food_state()
	var rng := RngService.new(260904)
	(rng.stream("world") as RngStream).next_int(1, 9)
	var cursors := rng.snapshot_cursors()
	state[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(cursors)
	var town := _start_town_with(main, state)
	_stand_at_market(town)
	var position := Vector2(town.get("_player"))
	main.set("_world_rng", rng)
	var old_receipt := SkeletonMain._consume_receipt_draft(state, _food())
	old_receipt["post_state_hash"] = "old-committed-receipt"
	main.set("_qinghe_consume_receipt", old_receipt.duplicate(true))
	main.call("_refresh_town_after_inventory")
	var live_before := main.game_state().duplicate(true)
	var hash_before := StateHash.of(live_before)
	var bytes_before := _save_bytes()

	var blocker := TEST_SAVE_DIR.path_join("not_a_directory")
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	assert_not_null(file)
	file.store_string("block SaveManager directory creation")
	file.close()
	main.set_save_dir(blocker)
	main.call("_on_consume_requested", ITEM_ID)
	assert_push_error("无法打开写")
	assert_push_error("存盘失败")
	assert_true(bool(main.get("_consume_pending")), "latch stays closed through refresh")
	main.call("_on_consume_requested", ITEM_ID)
	assert_push_error("服用请求仍在落账")
	assert_eq(StateHash.of(main.game_state()), hash_before)
	assert_eq(main.game_state(), live_before)
	assert_eq(_save_bytes(), bytes_before)
	assert_eq(main.get("_world_rng"), rng)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(main.get("_qinghe_consume_receipt"), old_receipt)
	assert_eq(main.current_screen(), town)
	assert_eq(Vector2(town.get("_player")), position)
	await get_tree().process_frame
	assert_false(bool(main.get("_consume_pending")))
	assert_true(bool(_food_row(main.game_state())["usable"]), "failed intent is re-enabled")


func test_real_town_buy_eat_save_and_cold_reload_are_exact_and_non_replaying() -> void:
	var main := _boot()
	var state := _food_state(90, 70, -1, 30)
	var rng := RngService.new(260904)
	(rng.stream("world") as RngStream).next_int(1, 9)
	var cursors := rng.snapshot_cursors()
	state[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(cursors)
	var town := _start_town_with(main, state)
	main.set("_world_rng", rng)
	_stand_at_market(town)
	var position := Vector2(town.get("_player"))
	var buy_before := main.game_state().duplicate(true)

	main.call("_on_market_requested", SkeletonMarket.SIDE_BUY, ITEM_ID)
	assert_eq(int(main.game_state()[SkeletonGameState.COIN_KEY]), 13)
	assert_eq(int(main.game_state()["inventory"]["owned"][ITEM_ID]), 1)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations()), main.game_state())
	assert_eq(main.current_screen(), town)
	assert_eq(Vector2(town.get("_player")), position)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(main.get("_qinghe_market_receipt"), {
		"side": SkeletonMarket.SIDE_BUY, "item_id": ITEM_ID, "quantity": 1,
		"unit_price": 17, "coin_before": 30, "coin_after": 13,
		"external_coin_sink": 17, "external_coin_source": 0,
		"external_item_sink": 0, "external_item_source": 1,
		"display_name": "清河烧饼",
	})
	var buy_restored := main.game_state().duplicate(true)
	buy_restored[SkeletonGameState.COIN_KEY] = 30
	buy_restored["inventory"]["owned"].erase(ITEM_ID)
	assert_eq(buy_restored, buy_before,
		"the real buy handler changes only coin and the purchased owned path")

	main.call("_on_consume_requested", ITEM_ID)
	assert_eq(int(main.game_state()[SkeletonGameState.COIN_KEY]), 13)
	assert_eq(int(main.game_state()["inventory"]["owned"][ITEM_ID]), 0)
	assert_eq(SkeletonGameState.player_hp(main.game_state()), 94)
	assert_eq(SkeletonGameState.satiety(main.game_state()), 90)
	var receipt := main.get("_qinghe_consume_receipt") as Dictionary
	assert_eq(receipt.size(), 20)
	assert_eq(receipt["post_state_hash"], StateHash.of(main.game_state()))
	var expected_copy := "食用 清河烧饼 ×1 · 行囊 1→0 · 气血 90→94/100 · 浪费 0 · 温饱 70→90/100 · 浪费 0"
	assert_eq(SkeletonMain._consume_receipt_text(receipt), expected_copy)
	assert_true(((town.get("_context") as Dictionary)["living"]["receipts"] as Array).has(
		expected_copy))
	assert_eq(main.current_screen(), town)
	assert_eq(Vector2(town.get("_player")), position)
	assert_eq(rng.snapshot_cursors(), cursors)
	var committed := main.game_state().duplicate(true)
	var committed_hash := StateHash.of(committed)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR,
		SkeletonGameState.save_state_migrations()), committed)

	main.call("_on_consume_requested", ITEM_ID)
	assert_push_error("服用请求仍在落账")
	assert_eq(StateHash.of(main.game_state()), committed_hash)
	await get_tree().process_frame
	main.call("_on_consume_requested", ITEM_ID)
	assert_push_error("持有数 0 < 1")
	assert_push_error("规划失败")
	assert_eq(StateHash.of(main.game_state()), committed_hash)
	await get_tree().process_frame

	remove_child(main)
	main.free()
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(StateHash.of(cold.game_state()), committed_hash)
	assert_eq(cold.game_state(), committed)
	assert_eq(int(cold.game_state()[SkeletonGameState.COIN_KEY]), 13)
	assert_eq(int(cold.game_state()["inventory"]["owned"][ITEM_ID]), 0)
	assert_eq(SkeletonGameState.player_hp(cold.game_state()), 94)
	assert_eq(SkeletonGameState.satiety(cold.game_state()), 90)
	assert_eq(cold.get("_qinghe_consume_receipt"), {})
	assert_eq(cold.get("_qinghe_market_receipt"), {})
	assert_false(bool(cold.get("_consume_pending")))
	assert_false((((cold.current_screen().get("_context") as Dictionary)["living"]
		as Dictionary)["receipts"] as Array).has(expected_copy),
		"transient receipt must not be reconstructed from durable state")
	for _i in 3:
		var cold_before := StateHash.of(cold.game_state())
		cold.call("_refresh_town_after_inventory")
		assert_eq(StateHash.of(cold.game_state()), cold_before)
		assert_eq(cold.get("_qinghe_consume_receipt"), {})


func test_handler_and_commit_source_pin_one_apply_and_save_before_promotion() -> void:
	var source := FileAccess.get_file_as_string("res://labs/skeleton_lab/main.gd")
	var handler_start := source.find("func _on_consume_requested")
	var handler_end := source.find("\n\nstatic func _valid_consume_item", handler_start)
	var handler := source.substr(handler_start, handler_end - handler_start)
	assert_lt(handler.find("SaveManager.save(_save_dir, candidate)"),
		handler.find("_state = candidate"))
	assert_lt(handler.find("_state = candidate"), handler.find("receipt[\"post_state_hash\"]"))
	assert_eq(handler.count("_commit_inventory"), 0)
	assert_eq(handler.count("_persist("), 0)
	assert_eq(handler.count(".stream("), 0)
	assert_eq(handler.count("next_int("), 0)
	assert_eq(handler.count("next_float("), 0)
	var commit_start := source.find("static func _commit_consume_transaction")
	var commit_end := source.find("\n\nstatic func _consume_receipt_text", commit_start)
	var commit := source.substr(commit_start, commit_end - commit_start)
	assert_eq(commit.count("Reducer.apply("), 1,
		"inventory and every effective vital leg remain one reducer batch")
	var leased_paths: PackedStringArray = [
		"res://labs/loot_lab/data/items/qinghe_shaobing.json",
		"res://labs/loot_lab/data/loot/market_common.json",
		"res://labs/skeleton_lab/main.gd",
		"res://labs/skeleton_lab/battle_log.gd",
		"res://labs/skeleton_lab/screens/world_screen.gd",
		"res://labs/skeleton_lab/sim/loop_sim_runner.gd",
		"res://tests/unit/test_item_def.gd",
		"res://tests/unit/test_skeleton_main.gd",
		"res://tests/unit/test_loop_sim.gd",
		"res://tests/unit/test_qinghe_authored_food.gd",
		"res://tests/unit/test_qinghe_authored_food.gd.uid",
	]
	assert_eq(leased_paths.size(), 11)
	for path in leased_paths:
		assert_true(FileAccess.file_exists(path), "sealed A26 lease path missing: %s" % path)


func test_world_market_keeps_all_three_real_buttons_reachable_in_the_scroll_ledger() -> void:
	var main := _boot()
	main.call("_on_new_game_requested")
	main.set("_state", _food_state(90, 70, -1, 30))
	main.call("_goto_world")
	await get_tree().process_frame
	var world := main.current_screen() as SkeletonWorldScreen
	var equip_box := world.get_node("%EquipBox") as VBoxContainer
	var scroll := world.get_node("%Scroll") as ScrollContainer
	assert_true(scroll.follow_focus,
		"the existing scroll ledger, not a smaller font or fixed total height, owns reachability")
	assert_gte(scroll.get_v_scroll_bar().max_value, scroll.get_v_scroll_bar().page,
		"the paged world ledger must remain reachable without clipping")
	var buy_buttons: Array[Button] = []
	for child in equip_box.get_children():
		if child is Button and String((child as Button).get_meta("market_side", "")) \
				== SkeletonMarket.SIDE_BUY:
			buy_buttons.append(child as Button)
	assert_eq(buy_buttons.size(), 3)
	var food_button: Button = null
	for button in buy_buttons:
		assert_true(button.visible)
		assert_false(button.has_theme_font_size_override("font_size"),
			"A26 must not shrink every generic market action to fit a magic total height")
		if String(button.get_meta("item_id", "")) == ITEM_ID:
			food_button = button
	assert_not_null(food_button)
	if food_button != null:
		assert_false(food_button.disabled)
		assert_eq(food_button.text, String(SkeletonBattleLog.UI["market_buy"]) % ["清河烧饼", 17])
		food_button.grab_focus()
		await get_tree().process_frame
		await get_tree().process_frame
		var scroll_rect := scroll.get_global_rect()
		var food_rect := food_button.get_global_rect()
		assert_true(food_rect.position.y < scroll_rect.end.y \
				and food_rect.end.y > scroll_rect.position.y,
			"follow_focus must bring the authored food action into the visible viewport")


func test_inactive_screen_or_queued_main_rejects_without_transaction_side_effects() -> void:
	for origin in ["town", "world"]:
		for mode in ["hidden", "detached", "queued", "main_detached", "main_queued"]:
			var main := _boot()
			var town := _start_town_with(main, _food_state(80, 40, 5))
			var position := Vector2(town.get("_player"))
			if origin == "world":
				main.call("_goto_world")
			var screen := main.current_screen()
			var parent := screen.get_parent()
			var before := main.game_state().duplicate(true)
			var saved := _save_bytes()
			var rng := RngService.new(260904)
			main.set("_world_rng", rng)
			var cursors := rng.snapshot_cursors()
			var receipt: Dictionary = (main.get("_qinghe_consume_receipt") as Dictionary).duplicate(true)
			match mode:
				"hidden": screen.hide()
				"detached": parent.remove_child(screen)
				"queued": screen.queue_free()
				"main_detached": remove_child(main)
				"main_queued": main.queue_free()
			main.call("_on_consume_requested", ITEM_ID)
			assert_eq(main.game_state(), before, origin + "/" + mode)
			assert_eq(_save_bytes(), saved)
			assert_eq(rng.snapshot_cursors(), cursors)
			assert_eq(main.get("_qinghe_consume_receipt"), receipt)
			assert_false(bool(main.get("_consume_pending")))
			assert_eq(main.current_screen(), screen)
			if origin == "town":
				assert_eq(Vector2(screen.get("_player")), position)
			if mode == "detached":
				parent.add_child(screen)
			if mode == "main_detached":
				add_child(main)
			main.queue_free()
			await get_tree().process_frame


func test_malformed_catalog_and_effect_keys_fail_closed_before_projection_or_transaction() -> void:
	var state := _food_state()
	assert_eq(SkeletonMain._consume_choices(state, {ITEM_ID: {"id": ITEM_ID}}), [])
	for key in [7, true, null, &"hp"]:
		var effects := {}
		effects[key] = 4
		var malformed := _raw_food_def(ITEM_ID, "consumable", effects)
		assert_false(SkeletonMain._valid_consume_item(ITEM_ID, malformed))
		assert_push_error("effect key must be a String")
		assert_eq(SkeletonMain._consume_choices(state, {ITEM_ID: malformed}), [])
		assert_push_error("effect key must be a String")
		assert_null(SkeletonMain._plan_consume_transaction(state, ITEM_ID, malformed))
		assert_push_error("effect key must be a String")


func test_malformed_live_catalog_preserves_screen_and_all_transaction_outputs() -> void:
	var main := _boot()
	var town := _start_town_with(main, _food_state())
	var before := main.game_state().duplicate(true)
	var saved := _save_bytes()
	var rng := RngService.new(260904)
	main.set("_world_rng", rng)
	var cursors := rng.snapshot_cursors()
	var context: Dictionary = (town.get("_context") as Dictionary).duplicate(true)
	var receipt: Dictionary = (main.get("_qinghe_consume_receipt") as Dictionary).duplicate(true)
	var catalog: Dictionary = (main.get("_item_defs") as Dictionary).duplicate()
	for malformed in [{"fake": true}, _raw_food_def(ITEM_ID, "consumable", {7: 4})]:
		catalog[ITEM_ID] = malformed
		main.set("_item_defs", catalog)
		main.call("_on_consume_requested", ITEM_ID)
		assert_push_error("不是 LtItemDef" if malformed is Dictionary else "effect key must be a String")
		assert_eq(main.game_state(), before)
		assert_eq(_save_bytes(), saved)
		assert_eq(rng.snapshot_cursors(), cursors)
		assert_eq(main.get("_qinghe_consume_receipt"), receipt)
		assert_false(bool(main.get("_consume_pending")))
		assert_eq(main.current_screen(), town)
		assert_eq(town.get("_context"), context)
