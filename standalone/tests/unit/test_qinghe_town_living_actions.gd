extends GutTest

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const TOWN_SCENE := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")
const TEST_SAVE_DIR := "user://test_qinghe_town_living_actions_saves"
const JOURNAL_FOCUS_KEY_META := "journal_focus_key"
const RECEIPT_RECENT_LIMIT := 3


func before_each() -> void:
	_wipe_test_saves()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_test_saves()


func _wipe_test_saves() -> void:
	var absolute := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	if not DirAccess.dir_exists_absolute(absolute):
		return
	var directory := DirAccess.open(absolute)
	if directory == null:
		return
	for file_name in directory.get_files():
		directory.remove(file_name)
	DirAccess.remove_absolute(absolute)


func _market_row(side: String, item_id: String, name: String, allowed: bool,
		reason: String, unit_price := 6) -> Dictionary:
	return {
		"side": side,
		"item_id": item_id,
		"display_name": name,
		"unit_price": unit_price,
		"allowed": allowed,
		"reason": reason,
		"owned": 1 if side == SkeletonMarket.SIDE_SELL else 0,
		"equipped_count": 0,
		"sellable_count": 1 if side == SkeletonMarket.SIDE_SELL else 0,
	}


func _journal_context(market_local := true) -> Dictionary:
	var state := SkeletonGameState.new_game()
	var hp_max := SkeletonGameState.player_hp_max(state)
	state["player"]["stats"]["hp"] = maxi(1, hp_max - 12)
	state[SkeletonGameState.SATIETY_KEY] = 73
	state[SkeletonGameState.COIN_KEY] = 45
	return {
		"state": state,
		"equipped_rows": [],
		"equippables": [{
			"id": "item.weapon.old_iron_sword",
			"display_name": "旧铁剑",
			"slot": "main_hand",
			"stat_preview": {},
		}],
		"inventory_rows": [{
			"id": "item.consumable.jinchuang_yao",
			"display_name": "金疮药",
			"count": 1,
		}],
		"consumables": [{
			"id": "item.consumable.jinchuang_yao",
			"display_name": "金疮药",
			"count": 1,
			"heal": 30,
			"satiety": 0,
			"waste": 18,
			"satiety_waste": 0,
			"is_food": false, "hp_before": hp_max - 12, "hp_after": hp_max, "hp_cap": hp_max,
			"satiety_before": 73, "satiety_after": 73, "satiety_cap": 100,
			"usable": true,
		}],
		"living": {
			"vitals": {"hp": hp_max - 12, "hp_max": hp_max, "satiety": 73, "coin": 45},
			"equipment_count": 1,
			"consumable_count": 1,
			"tea": {"available": false, "label": "阿禾热茶"},
			"rest": {"available": false, "label": "四海客栈"},
			"exit": {
				"exit_id": QingheTownLayout.EXIT_WEST_GATE,
				"target_id": "tile.bamboo_road",
				"label": "车队出行",
				"offer": {"allowed": true},
			},
			"market": {
				"status": "open",
				"coin": 45,
				"buy_rows": [
					_market_row(SkeletonMarket.SIDE_BUY, "item.consumable.jinchuang_yao",
						"金疮药", true, SkeletonMarket.REASON_OK, 6),
					{"side": SkeletonMarket.SIDE_BUY},
					"malformed",
				],
				"sell_rows": [
					_market_row(SkeletonMarket.SIDE_SELL, "item.weapon.old_iron_sword",
						"旧铁剑", false, SkeletonMarket.REASON_NOT_OWNED, 4),
				],
				"receipt": {
					"side": SkeletonMarket.SIDE_BUY,
					"item_id": "item.consumable.jinchuang_yao",
					"display_name": "金疮药",
					"quantity": 1,
					"unit_price": 6,
					"coin_before": 51,
					"coin_after": 45,
				},
			},
			"receipts": ["热茶落账：温饱恢复"],
			"locality": {"market": market_local, "tea": true, "rest": true, "exit": true},
		},
	}


func _town_context(market_local := true) -> Dictionary:
	var context := _journal_context(market_local)
	(context["state"] as Dictionary)["player_tile"] = QingheTownLayout.TILE_ID
	context["location_projection"] = QingheTownLayout.location_projection()
	context["a_he_tea_available"] = false
	context["qinghe_inn_rest_available"] = false
	context["town_exit_offer"] = (context["living"] as Dictionary)["exit"].duplicate(true)
	return context


func _all_control_text(root: Node) -> String:
	var lines: Array[String] = []
	for node in root.find_children("*", "Label", true, false):
		lines.append(String((node as Label).text))
	for node in root.find_children("*", "Button", true, false):
		lines.append(String((node as Button).text))
	return "\n".join(lines)


func _find_button(root: Node, text_part: String) -> Button:
	for node in root.find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and button.text.contains(text_part):
			return button
	return null


func _find_market_button(root: Node, side: String, item_id: String) -> Button:
	for node in root.find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and String(button.get_meta("market_side", "")) == side \
				and String(button.get_meta("item_id", "")) == item_id:
			return button
	return null


func _save_bytes(dir_path := TEST_SAVE_DIR) -> PackedByteArray:
	return FileAccess.get_file_as_bytes(ProjectSettings.globalize_path(
		dir_path.path_join("save.json")))


func _has_scroll_ancestor(node: Node, stop: Node) -> bool:
	var parent := node.get_parent()
	while parent != null and parent != stop:
		if parent is ScrollContainer:
			return true
		parent = parent.get_parent()
	return false


func _pressed_key(keycode: Key) -> InputEventKey:
	var event := InputEventKey.new()
	event.pressed = true
	event.keycode = keycode
	return event


func _pressed_action(action: StringName) -> InputEventAction:
	var event := InputEventAction.new()
	event.action = action
	event.pressed = true
	return event


func _boot_main() -> SkeletonMain:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child_autofree(main)
	return main


func _first_allowed_buy(context: Dictionary) -> Dictionary:
	var living_v: Variant = context.get("living", null)
	if not living_v is Dictionary:
		return {}
	var market_v: Variant = (living_v as Dictionary).get("market", null)
	if not market_v is Dictionary:
		return {}
	var rows_v: Variant = (market_v as Dictionary).get("buy_rows", null)
	if not rows_v is Array:
		return {}
	for row_v in rows_v as Array:
		if row_v is Dictionary and bool((row_v as Dictionary).get("allowed", false)):
			return (row_v as Dictionary).duplicate(true)
	return {}


func test_living_page_is_sparse_and_ledger_owns_projected_receipts() -> void:
	var journal := SkeletonQingheJournal.new()
	var context := _journal_context()
	var state_hash := StateHash.of(context["state"] as Dictionary)
	journal.setup(context)
	add_child_autofree(journal)
	journal.open_living_page()

	assert_eq((journal.get("_tab_buttons") as Array).size(), 7)
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_LIVING)
	var panel := journal.get_child(1) as PanelContainer
	assert_not_null(panel)
	if panel != null:
		assert_eq(panel.position, Vector2(36, 28))
		assert_eq(panel.size, Vector2(568, 304), "native 640x360 safe hierarchy")
		assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(panel.get_rect()))
	var text := _all_control_text(journal)
	assert_true(text.contains("清河生活"))
	assert_true(text.contains("温饱 73"))
	assert_true(text.contains("钱 45 文"))
	assert_true(text.contains("衣装与行装"))
	assert_true(text.contains("饮食与伤药"))
	assert_true(text.contains("市场买卖"))
	assert_false(text.contains("热茶落账：温饱恢复"), "living controls do not duplicate ledger prose")
	assert_false(text.contains("51→45"), "market receipt stays out of the living controls")
	journal.call("_show_page", SkeletonQingheJournal.PAGE_LEDGER)
	var ledger_text := _all_control_text(journal)
	assert_true(ledger_text.contains("热茶落账：温饱恢复"))
	assert_true(ledger_text.contains("51→45"), "committed market receipt belongs in Ledger")
	journal.open_living_page()
	assert_eq(StateHash.of(context["state"] as Dictionary), state_hash,
		"constructing and rendering projected DTOs is presentation-only")

	var tea := _find_button(journal, "阿禾热茶")
	var rest := _find_button(journal, "四海客栈")
	assert_not_null(tea)
	assert_not_null(rest)
	if tea != null:
		assert_true(tea.disabled)
		assert_eq(tea.focus_mode, Control.FOCUS_NONE)
	if rest != null:
		assert_true(rest.disabled)
		assert_eq(rest.focus_mode, Control.FOCUS_NONE)
	var buy := _find_market_button(journal, SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	var sell := _find_market_button(journal, SkeletonMarket.SIDE_SELL,
		"item.weapon.old_iron_sword")
	assert_not_null(buy)
	assert_not_null(sell)
	if buy != null:
		assert_false(buy.disabled)
	if sell != null:
		assert_true(sell.disabled)
		assert_eq(sell.focus_mode, Control.FOCUS_NONE)
	assert_eq(journal.find_children("*", "Button", true, false).filter(
		func(button: Node) -> bool: return String(button.get_meta("market_side", "")) != ""
	).size(), 2, "malformed market rows are omitted, not guessed")

	var equipment := _find_button(journal, "衣装与行装")
	assert_not_null(equipment)
	if equipment != null:
		equipment.pressed.emit()
		await get_tree().process_frame
		assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_EQUIPMENT)
	journal.open_living_page()
	var food := _find_button(journal, "饮食与伤药")
	assert_not_null(food)
	if food != null:
		food.pressed.emit()
		await get_tree().process_frame
		assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_INVENTORY)


func test_living_intents_are_single_flight_hidden_safe_and_refreshable_once() -> void:
	var journal := SkeletonQingheJournal.new()
	journal.setup(_journal_context())
	add_child_autofree(journal)
	journal.open_living_page()
	var emissions: Array = []
	journal.market_requested.connect(func(side: String, item_id: String) -> void:
		emissions.append([side, item_id]))
	# A valid activation now requires the actual laid-out row, not zero-size controls.
	for i in 3: await get_tree().process_frame

	journal.call("_request_market", SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	journal.call("_request_market", SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	assert_eq(emissions, [[SkeletonMarket.SIDE_BUY, "item.consumable.jinchuang_yao"]],
		"double press before refresh emits exactly once")
	journal.setup(_journal_context())
	journal.call("_request_market", SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	assert_eq(emissions.size(), 1, "deferred visible refresh must not open an early replay window")
	await get_tree().process_frame
	for i in 2: await get_tree().process_frame
	journal.call("_request_market", SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	assert_eq(emissions.size(), 2, "one completed setup refresh arms exactly one new intent")

	journal.call("_show_page", SkeletonQingheJournal.PAGE_ROLE)
	journal.call("_request_market", SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	assert_eq(emissions.size(), 2, "hidden page cannot retain an actionable market control")
	journal.visible = false
	journal.setup(_journal_context())
	journal.open_living_page()
	journal.call("_request_market", SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	assert_eq(emissions.size(), 2, "closed Journal emits nothing even after a fresh setup")
	journal.visible = true
	journal.setup(_journal_context())
	await get_tree().process_frame
	journal.call("_request_market", SkeletonMarket.SIDE_LIQUIDATE, "item.illegal.fake")
	journal.call("_request_market", SkeletonMarket.SIDE_BUY, "")
	assert_eq(emissions.size(), 2, "unsupported side and empty item fail closed")


func test_town_revalidates_market_locality_and_closing_releases_journal_focus() -> void:
	var town := TOWN_SCENE.instantiate() as SkeletonQingheTownScreen
	add_child_autofree(town)
	town.set_context(_town_context())
	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_true(town.market_context_allowed())

	var forwarded: Array = []
	town.market_requested.connect(func(side: String, item_id: String) -> void:
		forwarded.append([side, item_id]))
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	journal.open_living_page()
	for i in 3: await get_tree().process_frame
	var buy := _find_market_button(journal, SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	assert_not_null(buy)
	if buy != null:
		buy.pressed.emit()
		buy.pressed.emit()
	assert_eq(forwarded.size(), 1, "Town receives only one latched button intent")

	town.set("_player", SkeletonQingheTownScreen.MARKET_POS + Vector2(58, 0))
	town.call("_update_actions")
	assert_false(town.market_context_allowed(), "authored radius boundary is exclusive")
	town.call("_forward_market_requested", SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	assert_eq(forwarded.size(), 1, "stale button intent is rejected by live Town locality")
	town.set("_site_id", QingheTownLayout.SIHAI_INN_ID)
	town.set("_floor_id", QingheTownLayout.FLOOR_1)
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_update_actions")
	assert_false(town.market_context_allowed(), "market coordinates on the wrong site/floor are inert")
	town.call("_forward_market_requested", SkeletonMarket.SIDE_SELL,
		"item.weapon.old_iron_sword")
	assert_eq(forwarded.size(), 1)

	# Reopen at the valid market so an enabled child can own focus, then prove close clears it.
	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_sync_location_projection")
	town.call("_update_actions")
	town.call("_close_journal")
	town.call("_open_journal")
	journal.open_living_page()
	buy = _find_market_button(journal, SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	assert_not_null(buy)
	if buy != null:
		buy.grab_focus()
		assert_true(buy.has_focus())
	town.call("_close_journal")
	var owner := town.get_viewport().gui_get_focus_owner()
	assert_true(owner == null or not journal.is_ancestor_of(owner),
		"hidden Journal descendants cannot retain focus")

	var invalid := _town_context()
	(invalid["state"] as Dictionary)["player_tile"] = "tile.bamboo_road"
	town.set_context(invalid)
	assert_false(town.market_context_allowed(), "invalid Town projection fails closed")


func test_main_reprices_live_town_market_preserves_position_and_persists_once() -> void:
	var main := _boot_main()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var town := main.current_screen() as SkeletonQingheTownScreen
	# New Game deliberately starts poor.  Give this integration fixture enough canonical coin,
	# persist it, and refresh the projected DTO before testing the transaction boundary.
	main.game_state()[SkeletonGameState.COIN_KEY] = 100
	main.call("_persist")
	town.set_context(main.call("_town_context"))
	var row := _first_allowed_buy(main.call("_town_context"))
	assert_false(row.is_empty(), "fixture needs one canonically allowed ordinary buy")
	if row.is_empty():
		return
	var item_id := String(row["item_id"])
	var price := int(row["unit_price"])
	var state_before := main.game_state()
	var hash_before := StateHash.of(state_before)
	var save_before := StateHash.of(main._peek_save())
	var seed_before := int(state_before["next_seed"])
	var coin_before := int(state_before[SkeletonGameState.COIN_KEY])
	var owned_before := int((state_before["inventory"]["owned"] as Dictionary).get(item_id, 0))

	main.call("_on_market_requested", SkeletonMarket.SIDE_BUY, item_id)
	assert_push_error("清河镇买卖须在室外市场摊位近处")
	assert_same(main.current_screen(), town, "rejected Town trade must not rebuild its local screen")
	assert_eq(StateHash.of(main.game_state()), hash_before)
	assert_eq(StateHash.of(main._peek_save()), save_before)
	assert_eq(int(main.game_state()["next_seed"]), seed_before, "rejection consumes no RNG")

	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_true(town.market_context_allowed())
	var market_position := Vector2(town.get("_player"))
	main.call("_on_market_requested", SkeletonMarket.SIDE_BUY, item_id)
	var committed := main.game_state()
	assert_same(main.current_screen(), town, "successful Town trade refreshes in place")
	assert_eq(Vector2(town.get("_player")), market_position)
	assert_eq(int(committed[SkeletonGameState.COIN_KEY]), coin_before - price)
	assert_eq(int((committed["inventory"]["owned"] as Dictionary).get(item_id, 0)),
		owned_before + 1)
	assert_eq(int(committed["next_seed"]), seed_before, "ordinary market commit consumes no RNG")
	assert_eq(StateHash.of(main._peek_save()), StateHash.of(committed),
		"both market legs persist as the one canonical state")

	var context: Dictionary = main.call("_town_context")
	var receipt: Dictionary = ((context["living"] as Dictionary)["market"] as Dictionary)["receipt"]
	assert_eq(String(receipt["side"]), SkeletonMarket.SIDE_BUY)
	assert_eq(String(receipt["item_id"]), item_id)
	assert_eq(int(receipt["coin_before"]), coin_before)
	assert_eq(int(receipt["coin_after"]), coin_before - price)
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	journal.call("_show_page", SkeletonQingheJournal.PAGE_LEDGER)
	assert_true(_all_control_text(journal).contains("%d→%d" % [coin_before, coin_before - price]),
		"committed receipt is visible on the Ledger surface")

	var cold := _boot_main()
	(cold.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(StateHash.of(cold.game_state()), StateHash.of(committed),
		"coin and inventory survive cold reload")
	var cold_market: Dictionary = (((cold.call("_town_context") as Dictionary)["living"] \
		as Dictionary)["market"] as Dictionary)
	assert_true((cold_market.get("receipt", {}) as Dictionary).is_empty(),
		"receipt is transient evidence, not a second durable state")


func test_town_market_save_failure_rolls_back_every_surface_and_rearms_retry() -> void:
	var main := _boot_main()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	var town := main.current_screen() as SkeletonQingheTownScreen
	main.game_state()[SkeletonGameState.COIN_KEY] = 100
	main.call("_persist")
	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_sync_location_projection")
	town.call("_update_actions")
	var row := _first_allowed_buy(main.call("_town_context"))
	assert_false(row.is_empty())
	if row.is_empty():
		return
	var item_id := String(row["item_id"])
	var previous_receipt := {
		"side": SkeletonMarket.SIDE_BUY,
		"item_id": item_id,
		"display_name": "既有真实回执",
		"quantity": 1,
		"unit_price": 1,
		"coin_before": 101,
		"coin_after": 100,
	}
	main.set("_qinghe_market_receipt", previous_receipt.duplicate(true))
	town.set_context(main.call("_town_context"))
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_sync_location_projection")
	town.call("_update_actions")
	var local_position := Vector2(town.get("_player"))
	var state_hash := StateHash.of(main.game_state())
	var prior_save := _save_bytes()
	var rng := main.call("_get_world_rng") as RngService
	var rng_cursors := rng.snapshot_cursors()
	var journal_screen := main.current_screen()
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	journal.open_living_page()
	var buy := _find_market_button(journal, SkeletonMarket.SIDE_BUY, item_id)
	assert_not_null(buy)
	if buy == null:
		return
	buy.grab_focus()
	for i in 3: await get_tree().process_frame
	var focus_key := String(buy.get_meta(JOURNAL_FOCUS_KEY_META, ""))

	var blocker := TEST_SAVE_DIR.path_join("market_not_a_directory")
	var file := FileAccess.open(ProjectSettings.globalize_path(blocker), FileAccess.WRITE)
	assert_not_null(file)
	if file == null:
		return
	file.store_string("block nested save directory")
	file.close()
	main.set_save_dir(blocker)
	buy.pressed.emit()
	await get_tree().process_frame
	assert_push_error("无法打开写")
	assert_push_error("存盘失败")
	assert_same(main.current_screen(), journal_screen)
	assert_eq(StateHash.of(main.game_state()), state_hash,
		"failed persistence cannot promote the reducer candidate")
	assert_eq(_save_bytes(), prior_save, "the prior valid save stays byte-identical")
	assert_eq(rng.snapshot_cursors(), rng_cursors, "ordinary trade consumes no RNG on failure")
	assert_eq(main.get("_qinghe_market_receipt"), previous_receipt,
		"failed persistence cannot replace the last truthful receipt")
	assert_eq(Vector2(town.get("_player")), local_position)
	var retry := _find_market_button(journal, SkeletonMarket.SIDE_BUY, item_id)
	assert_not_null(retry)
	if retry == null:
		return
	assert_false(retry.disabled)
	assert_eq(String(retry.get_meta(JOURNAL_FOCUS_KEY_META, "")), focus_key)
	assert_true(retry.has_focus(), "the exact surviving action is rearmed and refocused")

	main.set_save_dir(TEST_SAVE_DIR)
	for i in 2: await get_tree().process_frame
	retry.pressed.emit()
	await get_tree().process_frame
	assert_ne(StateHash.of(main.game_state()), state_hash, "a safe retry commits exactly once")
	assert_eq(StateHash.of(main._peek_save()), StateHash.of(main.game_state()))


func test_visible_refresh_restores_semantic_focus_or_first_enabled_and_hidden_refresh_does_not_steal() -> void:
	var journal := SkeletonQingheJournal.new()
	journal.setup(_journal_context())
	add_child_autofree(journal)
	journal.open_living_page()
	var buy := _find_market_button(journal, SkeletonMarket.SIDE_BUY,
		"item.consumable.jinchuang_yao")
	assert_not_null(buy)
	if buy == null:
		return
	buy.grab_focus()
	var buy_key := String(buy.get_meta(JOURNAL_FOCUS_KEY_META, ""))
	assert_false(buy_key.is_empty())

	journal.setup(_journal_context())
	await get_tree().process_frame
	var owner := journal.get_viewport().gui_get_focus_owner() as Button
	assert_not_null(owner)
	if owner != null:
		assert_eq(String(owner.get_meta(JOURNAL_FOCUS_KEY_META, "")), buy_key,
			"the same surviving enabled action retains semantic focus")

	var disabled_context := _journal_context()
	var market := (disabled_context["living"] as Dictionary)["market"] as Dictionary
	var disabled_row := (market["buy_rows"] as Array)[0] as Dictionary
	disabled_row["allowed"] = false
	disabled_row["reason"] = SkeletonMarket.REASON_INSUFFICIENT_COIN
	journal.setup(disabled_context)
	await get_tree().process_frame
	owner = journal.get_viewport().gui_get_focus_owner() as Button
	assert_not_null(owner)
	if owner != null:
		assert_true(journal.is_ancestor_of(owner))
		assert_false(owner.disabled)
		assert_ne(owner.focus_mode, Control.FOCUS_NONE)
		assert_true(owner.is_visible_in_tree())
		assert_ne(String(owner.get_meta(JOURNAL_FOCUS_KEY_META, "")), buy_key,
			"a disappeared/disabled semantic row falls back to the first enabled action")

	journal.setup(disabled_context)
	journal.setup(disabled_context)
	await get_tree().process_frame
	owner = journal.get_viewport().gui_get_focus_owner() as Button
	assert_not_null(owner, "repeated visible refreshes never leave controller focus null")
	if owner != null:
		assert_false(owner.disabled)
		assert_true(owner.is_visible_in_tree())

	var outside := Button.new()
	outside.text = "outside focus owner"
	add_child_autofree(outside)
	journal.visible = false
	outside.grab_focus()
	assert_true(outside.has_focus())
	journal.setup(_journal_context())
	assert_true(outside.has_focus(), "a hidden Journal refresh must not steal outside focus")


func test_semantic_cancel_and_raw_tab_escape_close_only_the_top_journal() -> void:
	var town := TOWN_SCENE.instantiate() as SkeletonQingheTownScreen
	add_child_autofree(town)
	town.set_context(_town_context())
	var baseline := StateHash.of((town.get("_context") as Dictionary)["state"] as Dictionary)
	var position := Vector2(town.get("_player"))
	var gameplay_intents: Array[String] = []
	town.market_requested.connect(func(_side: String, _item_id: String) -> void:
		gameplay_intents.append("market"))
	town.a_he_tea_requested.connect(func() -> void: gameplay_intents.append("tea"))
	town.qinghe_inn_rest_requested.connect(func() -> void: gameplay_intents.append("rest"))
	town.town_exit_requested.connect(func() -> void: gameplay_intents.append("exit"))

	(town.get("_journal_button") as Button).pressed.emit()
	var journal := town.get("_journal") as SkeletonQingheJournal
	assert_true(journal.visible)
	town.call("_input", _pressed_action(&"ui_cancel"))
	assert_false(journal.visible, "controller/gamepad semantic cancel closes the top Journal")
	town.call("_input", _pressed_action(&"ui_cancel"))
	assert_false(journal.visible, "a duplicate cancel cannot reopen or emit gameplay")
	assert_true((town.get("_journal_button") as Button).has_focus())

	town.call("_input", _pressed_key(KEY_TAB))
	assert_true(journal.visible, "raw Tab retains its open behavior")
	town.call("_input", _pressed_key(KEY_ESCAPE))
	assert_false(journal.visible, "raw Escape retains its close behavior")
	assert_true(gameplay_intents.is_empty())
	assert_eq(StateHash.of((town.get("_context") as Dictionary)["state"] as Dictionary), baseline)
	assert_eq(Vector2(town.get("_player")), position)


func test_hostile_native_layout_is_fixed_scrollable_bounded_and_focus_safe() -> void:
	var context := _journal_context()
	var living := context["living"] as Dictionary
	var market := living["market"] as Dictionary
	var buy_rows: Array = []
	var sell_rows: Array = []
	for i in 60:
		var suffix := "%03d" % i
		buy_rows.append(_market_row(SkeletonMarket.SIDE_BUY, "item.stress.buy." + suffix,
			"超长买入动作名称".repeat(20) + suffix, true, SkeletonMarket.REASON_OK, i + 1))
		sell_rows.append(_market_row(SkeletonMarket.SIDE_SELL, "item.stress.sell." + suffix,
			"超长卖出动作名称".repeat(20) + suffix, true, SkeletonMarket.REASON_OK, i + 1))
	market["buy_rows"] = buy_rows
	market["sell_rows"] = sell_rows
	market["receipt"] = {
		"side": SkeletonMarket.SIDE_BUY,
		"item_id": "item.stress.receipt",
		"display_name": "超长市场回执".repeat(80),
		"quantity": 1,
		"unit_price": 7,
		"coin_before": 45,
		"coin_after": 38,
	}
	var hostile_receipts: Array[String] = []
	for i in 12:
		hostile_receipts.append(("第%d条超长回执\n" % i) + "可核对内容".repeat(100))
	living["receipts"] = hostile_receipts

	var host := Control.new()
	host.size = Vector2(640, 360)
	add_child_autofree(host)
	var journal := SkeletonQingheJournal.new()
	journal.setup(context)
	host.add_child(journal)
	journal.open_living_page()
	await get_tree().process_frame
	await get_tree().process_frame
	var panel := journal.get_child(1) as PanelContainer
	assert_not_null(panel)
	if panel == null:
		return
	assert_eq(panel.position, Vector2(36, 28))
	assert_eq(panel.size, Vector2(568, 304), "hostile content cannot grow the authored panel")
	assert_lte(panel.get_combined_minimum_size().y, 304.0)
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(panel.get_rect()))
	var scrolls := journal.find_children("*", "ScrollContainer", true, false)
	assert_eq(scrolls.size(), 1, "Life owns one bounded vertical scrolling surface")
	if not scrolls.is_empty():
		var scroll := scrolls[0] as ScrollContainer
		assert_eq(scroll.horizontal_scroll_mode, ScrollContainer.SCROLL_MODE_DISABLED)
		assert_gt(scroll.get_v_scroll_bar().max_value, scroll.get_v_scroll_bar().page,
			"hostile rows remain reachable through vertical scrolling")
	var lines: Array = journal.call("_living_receipt_lines", living)
	assert_eq(lines.size(), RECEIPT_RECENT_LIMIT)
	for line_v in lines:
		var line := String(line_v)
		assert_false(line.contains("\n"))
	var expected_tenth := String(hostile_receipts[10]).replace("\n", " ")
	var expected_eleventh := String(hostile_receipts[11]).replace("\n", " ")
	assert_eq(String(lines[0]), expected_tenth,
		"the first reachable recent receipt keeps every projected character")
	assert_eq(String(lines[1]), expected_eleventh,
		"the second reachable recent receipt keeps every projected character")
	assert_true(String(lines[2]).contains(String(market["receipt"]["display_name"])),
		"the latest market receipt is complete instead of clipped")
	var panel_rect := panel.get_global_rect()
	for node in journal.find_children("*", "Button", true, false):
		var button := node as Button
		if button == null or button.disabled or button.focus_mode == Control.FOCUS_NONE:
			continue
		assert_true(panel_rect.intersects(button.get_global_rect()) \
			or _has_scroll_ancestor(button, journal),
			"every focusable control is visible in-panel or owned by the scrolling surface")
	journal.call("_show_page", SkeletonQingheJournal.PAGE_LEDGER)
	await get_tree().process_frame
	await get_tree().process_frame
	var ledger_text := _all_control_text(journal)
	assert_true(ledger_text.contains(expected_tenth))
	assert_true(ledger_text.contains(expected_eleventh))
	assert_true(ledger_text.contains(String(market["receipt"]["display_name"])))
	var ledger_label := journal.get("_log") as Label
	assert_not_null(ledger_label)
	assert_eq(ledger_label.autowrap_mode, TextServer.AUTOWRAP_ARBITRARY,
		"complete 64-bit receipt hashes wrap without display truncation")
	var ledger_scrolls := journal.find_children("*", "ScrollContainer", true, false)
	assert_eq(ledger_scrolls.size(), 1, "Ledger owns one bounded vertical scrolling surface")
	if not ledger_scrolls.is_empty():
		var ledger_scroll := ledger_scrolls[0] as ScrollContainer
		assert_eq(ledger_scroll.horizontal_scroll_mode, ScrollContainer.SCROLL_MODE_DISABLED)
		assert_gt(ledger_scroll.get_v_scroll_bar().max_value,
			ledger_scroll.get_v_scroll_bar().page,
			"multiple complete receipts remain reachable through vertical scrolling")

# Regression cases derived from the independent A181 R0 transaction refutation.
func _prepared_main() -> SkeletonMain:
	var main := _boot_main()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	main.game_state()[SkeletonGameState.COIN_KEY] = 100
	main.game_state()["player"]["stats"]["hp"] = 40
	main.game_state()["inventory"]["owned"]["item.consumable.jinchuang_yao"] = 2
	main.game_state()["inventory"]["owned"]["item.weapon.old_iron_sword"] = 1
	main.call("_persist")
	(main.current_screen() as SkeletonQingheTownScreen).set_context(main.call("_town_context"))
	return main

func test_refute_inventory_save_failure_and_valid_retry() -> void:
	for mode in ["equip", "consume"]:
		var main := _prepared_main()
		var state := main.game_state()
		var defs: Dictionary = main.get("_item_defs")
		var id := "item.weapon.old_iron_sword" if mode == "equip" else "item.consumable.jinchuang_yao"
		var item := defs[id] as LtItemDef
		var delta: Variant = LtLootLedger.equip(state, item, item.equip_slot) if mode == "equip" else SkeletonMain.consume_deltas(state, item)
		assert_true(delta is Array and not (delta as Array).is_empty(), mode + " positive ledger setup")
		var before := StateHash.of(state)
		var saved := _save_bytes()
		var blocker := TEST_SAVE_DIR.path_join("blocked_inventory")
		var file := FileAccess.open(ProjectSettings.globalize_path(blocker), FileAccess.WRITE)
		file.store_string("file is not directory")
		file.close()
		main.set_save_dir(blocker)
		var handler := "_on_equip_requested" if mode == "equip" else "_on_consume_requested"
		main.call(handler, id)
		assert_push_error("无法打开写")
		assert_push_error("存档失败" if mode == "equip" else "存盘失败")
		assert_eq(StateHash.of(main.game_state()), before, mode + " save failure cannot promote live")
		assert_eq(_save_bytes(), saved, mode + " existing save bytes unchanged")
		main.set_save_dir(TEST_SAVE_DIR)
		if mode == "consume":
			main.call(handler, id)
			assert_push_error("服用请求仍在落账")
			assert_eq(StateHash.of(main.game_state()), before, "same-turn retry stays latched")
			assert_eq(_save_bytes(), saved, "same-turn retry cannot write the save")
			await get_tree().process_frame
		main.call(handler, id)
		assert_ne(StateHash.of(main.game_state()), before, mode + " ordinary successful retry changes state")
		assert_eq(StateHash.of(main._peek_save()), StateHash.of(main.game_state()), mode + " retry persists")
		_wipe_test_saves()

func test_refute_living_rest_real_button_commits_and_preserves_modal_guard() -> void:
	var main := _prepared_main()
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set("_site_id", QingheTownLayout.SIHAI_INN_ID)
	town.set("_floor_id", QingheTownLayout.FLOOR_2)
	town.set("_transition", "stairs_up")
	town.set("_player", QingheTownLayout.sihai_inn_rest_zone().get_center())
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_true(town.housing_rest_context_allowed(), "closed journal positive bed setup")
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	journal.open_living_page()
	var action: Button = null
	for child in journal.find_children("*", "Button", true, false):
		if String(child.get_meta("journal_focus_key", "")) == "living:rest":
			action = child as Button
	assert_not_null(action)
	if action == null:
		return
	assert_false(action.disabled, "authored Journal action advertised usable")
	assert_false(town.housing_rest_context_allowed(), "existing generic modal rejection remains")
	await _a188_expose_action(journal, action)
	action.pressed.emit()
	await get_tree().process_frame
	assert_eq(int(main.game_state()[SkeletonGameState.COIN_KEY]), 95, "real living rest button cost5")
	assert_eq(int(main.game_state()["player"]["stats"]["hp"]), 70, "real living rest button heal30")
	assert_false(bool(journal.get("_living_pending")), "completed or rejected request must safely rearm")




func test_market_live_screen_guard_rejects_hidden_and_queued() -> void:
	var main := _prepared_main()
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_update_actions")
	assert_true(town.market_context_allowed(), "positive authored market locality")
	town.hide()
	assert_false(town.market_context_allowed(), "hidden screen cannot authorize a trade")
	town.show()
	assert_true(town.market_context_allowed(), "visible locality remains usable")
	town.queue_free()
	assert_false(town.market_context_allowed(), "queued screen cannot authorize a trade")


func test_journal_rechecks_current_market_rows_before_emitting() -> void:
	var journal := SkeletonQingheJournal.new()
	add_child_autofree(journal)
	journal.setup(_journal_context(false))
	journal.open_living_page()
	watch_signals(journal)
	journal.call("_request_market", SkeletonMarket.SIDE_BUY, "item.consumable.jinchuang_yao")
	assert_signal_not_emitted(journal, "market_requested", "locality rejection is enforced at request time")
	assert_false(bool(journal.get("_living_pending")), "rejected request cannot latch")
	journal.setup(_journal_context(true))
	await get_tree().process_frame
	journal.call("_request_market", SkeletonMarket.SIDE_BUY, "item.missing")
	assert_signal_not_emitted(journal, "market_requested", "item must exist in the current DTO")
	journal.call("_request_market", SkeletonMarket.SIDE_BUY, "item.consumable.jinchuang_yao")
	assert_signal_emit_count(journal, "market_requested", 1, "valid row emits once")
	journal.call("_request_market", SkeletonMarket.SIDE_BUY, "item.consumable.jinchuang_yao")
	assert_signal_emit_count(journal, "market_requested", 1, "pending request cannot replay")


# Regression cases derived from independent A181 R1 refutation.
func _at_market(main: SkeletonMain) -> SkeletonQingheTownScreen:
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	town.call("_sync_location_projection")
	town.call("_update_actions")
	town.call("_open_journal")
	(town.get("_journal") as SkeletonQingheJournal).open_living_page()
	return town

func test_refute_stale_market_rearms_without_commit() -> void:
	var main := _prepared_main()
	var town := _at_market(main)
	var journal := town.get("_journal") as SkeletonQingheJournal
	var row := _first_allowed_buy(main.call("_town_context"))
	var button := _find_market_button(journal, SkeletonMarket.SIDE_BUY, String(row["item_id"]))
	assert_not_null(button)
	assert_false(button.disabled)
	var before := StateHash.of(main.game_state())
	town.set("_player", SkeletonQingheTownScreen.MARKET_POS + Vector2(58,0))
	button.pressed.emit()
	await get_tree().process_frame
	assert_eq(StateHash.of(main.game_state()), before)
	assert_false(bool(journal.get("_living_pending")), "stale locality rejection must release market latch")

func test_refute_market_duplicate_forward_signal_exactly_once() -> void:
	var main := _prepared_main()
	var town := _at_market(main)
	var journal := town.get("_journal") as SkeletonQingheJournal
	var row := _first_allowed_buy(main.call("_town_context"))
	var id := String(row["item_id"])
	var button := _find_market_button(journal, SkeletonMarket.SIDE_BUY, id)
	assert_not_null(button)
	button.pressed.emit()
	var first := StateHash.of(main.game_state())
	journal.market_requested.emit(SkeletonMarket.SIDE_BUY, id)
	assert_eq(StateHash.of(main.game_state()), first, "pending semantic signal must be consumed once")
	await get_tree().process_frame

func test_refute_hidden_inventory_main_sink_rejects() -> void:
	var main := _prepared_main()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var before := StateHash.of(main.game_state())
	town.hide()
	main.call("_on_consume_requested", "item.consumable.jinchuang_yao")
	assert_eq(StateHash.of(main.game_state()), before, "Main inventory sink must reject hidden Town")


func test_teahouse_urn_e_uses_canonical_tea_transaction() -> void:
	var main := _prepared_main()
	main.game_state()[SkeletonGameState.SATIETY_KEY] = 73
	main.game_state()[SkeletonGameState.COMMODITIES_KEY]["grain"] = 5
	main.call("_persist")
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set_context(main.call("_town_context"))
	town.set("_site_id", QingheTownLayout.EAST_TEAHOUSE_ID)
	town.set("_floor_id", QingheTownLayout.FLOOR_1)
	town.set("_transition", "door_in")
	town.set("_player", QingheTownLayout.cell_center(Vector2i(48, 11)))
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_true(town.a_he_tea_context_allowed())
	assert_true(bool(town.call("_tea_urn_action_ready")))
	assert_eq(town.call("_primary_local_action"), town.get("_tea"))
	var before := StateHash.of(main.game_state())
	town.call("_input", _pressed_key(KEY_E))
	await get_tree().process_frame
	var after := main.game_state()
	assert_ne(StateHash.of(after), before, "urn E dispatches the existing canonical tea transaction")
	assert_eq(int(after[SkeletonGameState.COMMODITIES_KEY]["grain"]), 4)
	assert_gt(int(after[SkeletonGameState.SATIETY_KEY]), 73)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()),
		after, "the tea result is saved by Main before becoming live")
	assert_false(bool(town.call("_tea_urn_action_ready")), "daily replay becomes unavailable")


func test_teahouse_urn_does_not_take_e_outside_its_local_zone() -> void:
	var main := _prepared_main()
	main.game_state()[SkeletonGameState.SATIETY_KEY] = 73
	main.game_state()[SkeletonGameState.COMMODITIES_KEY]["grain"] = 5
	main.call("_persist")
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set_context(main.call("_town_context"))
	town.set("_site_id", QingheTownLayout.EAST_TEAHOUSE_ID)
	town.set("_floor_id", QingheTownLayout.FLOOR_1)
	town.set("_transition", "door_in")
	town.set("_player", QingheTownLayout.cell_center(Vector2i(49, 10)))
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_true(town.a_he_tea_context_allowed(), "A He remains in range")
	assert_false(bool(town.call("_tea_urn_action_ready")), "urn is outside the local reach")
	assert_eq(town.call("_primary_local_action"), town.get("_talk"))
	var before := StateHash.of(main.game_state())
	town.call("_input", _pressed_key(KEY_E))
	await get_tree().process_frame
	assert_eq(StateHash.of(main.game_state()), before, "talk E cannot spend grain or request tea")


func test_exterior_tea_cart_e_shares_canonical_tea_transaction_and_daily_limit() -> void:
	var main := _prepared_main()
	main.game_state()[SkeletonGameState.SATIETY_KEY] = 73
	main.game_state()[SkeletonGameState.COMMODITIES_KEY]["grain"] = 5
	main.call("_persist")
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set_context(main.call("_town_context"))
	var cart := QingheTownLayout.east_tea_cart_rect()
	assert_true(QingheTownLayout.is_exterior_solid(QingheTownLayout.EAST_TEA_CART_CELL))
	assert_false(QingheTownLayout.is_exterior_solid(Vector2i(56, 21)),
		"west approach remains walkable")
	town.set("_player", cart.get_center() + Vector2(-cart.size.x, 0))
	town.call("_update_actions")
	assert_eq(town.get("_near_kind"), "tea_cart")
	assert_true(town.a_he_tea_context_allowed())
	assert_eq(town.call("_primary_local_action"), town.get("_tea"))
	assert_true((town.get("_tea") as Button).is_visible_in_tree(),
		"tea=%s sheet=%s hud=%s town=%s" % [
			(town.get("_tea") as Button).visible,
			(town.get("_interaction_sheet") as Control).visible,
			(town.get("_hud_layer") as CanvasLayer).visible, town.visible])
	assert_false((town.get("_tea") as Button).disabled)
	var before := StateHash.of(main.game_state())
	town.call("_input", _pressed_key(KEY_E))
	assert_false((town.get("_detail") as Control).visible, "cart E should act directly")
	await get_tree().process_frame
	var after := main.game_state()
	assert_ne(StateHash.of(after), before, "cart E commits through Main")
	assert_eq(int(after[SkeletonGameState.COMMODITIES_KEY]["grain"]), 4)
	assert_gt(int(after[SkeletonGameState.SATIETY_KEY]), 73)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()),
		after, "cart tea is persisted by Main")
	assert_false(town.a_he_tea_context_allowed(), "same day tea is unavailable at the cart")
	town.set("_site_id", QingheTownLayout.EAST_TEAHOUSE_ID)
	town.set("_floor_id", QingheTownLayout.FLOOR_1)
	town.set("_transition", "door_in")
	town.set("_player", QingheTownLayout.cell_center(Vector2i(48, 11)))
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_false(town.a_he_tea_context_allowed(), "same day tea is unavailable by A He")


func test_exterior_tea_cart_e_cannot_spend_grain_from_outside_reach() -> void:
	var main := _prepared_main()
	main.game_state()[SkeletonGameState.COMMODITIES_KEY]["grain"] = 5
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set_context(main.call("_town_context"))
	town.set("_player", QingheTownLayout.cell_center(Vector2i(56, 27)))
	town.call("_update_actions")
	assert_false(bool(town.call("_tea_cart_near")))
	assert_ne(town.get("_near_kind"), "tea_cart")
	var before := StateHash.of(main.game_state())
	town.call("_input", _pressed_key(KEY_E))
	await get_tree().process_frame
	assert_eq(StateHash.of(main.game_state()), before)


func test_clinic_herb_display_e_opens_recovery_without_consuming() -> void:
	var town := TOWN_SCENE.instantiate() as SkeletonQingheTownScreen
	add_child_autofree(town)
	town.set_context(_town_context())
	town.set("_site_id", "qinghe.huichun_clinic")
	town.set("_floor_id", QingheTownLayout.FLOOR_1)
	town.set("_transition", "door_in")
	town.set("_player", QingheTownLayout.cell_center(Vector2i(30, 10)))
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_false(bool(town.call("_clinic_herb_near")), "Lin Wan's position is not the herb display")
	town.set("_player", QingheTownLayout.cell_center(Vector2i(29, 8)))
	town.call("_update_actions")
	assert_true(bool(town.call("_clinic_herb_near")))
	assert_eq(String(town.get("_notice")),
		SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_clinic_herbs"])
	var before := StateHash.of((town.get("_context") as Dictionary)["state"] as Dictionary)
	var consumed: Array[String] = []
	town.consume_requested.connect(func(item_id: String) -> void: consumed.append(item_id))
	town.call("_input", _pressed_key(KEY_E))
	assert_true((town.get("_recovery_panel") as PanelContainer).visible,
		"herb display E opens Lin Wan's existing recovery panel")
	assert_true(consumed.is_empty(), "asking at the herb display never consumes an item")
	assert_eq(StateHash.of((town.get("_context") as Dictionary)["state"] as Dictionary),
		before, "opening recovery leaves canonical state untouched")


func test_west_notice_board_reads_live_route_without_writing_state() -> void:
	var main := _prepared_main()
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set("_player", QingheTownLayout.west_notice_board_rect().get_center() + Vector2(34, 19))
	town.call("_update_actions")
	assert_eq(String(town.get("_near_kind")), "notice_board")
	var projected: Dictionary = town.call("_town_exit_projection", QingheTownLayout.EXIT_WEST_GATE)
	assert_false(projected.is_empty(), "board uses the valid Main west-gate projection")
	var before := StateHash.of(main.game_state())
	var saved := _save_bytes()
	town.call("_input", _pressed_key(KEY_E))
	var detail := town.get("_detail") as Control
	assert_true(detail.visible, "board E opens the read-only detail")
	assert_true((town.get("_detail_text") as Label).text.contains(String(projected["target_name"])))
	assert_eq(StateHash.of(main.game_state()), before, "reading does not create a clue or change state")
	assert_eq(_save_bytes(), saved, "reading does not write a save")
	town.call("_close_detail")
	town.set("_player", QingheTownLayout.west_notice_board_rect().get_center() + Vector2(0, 56))
	town.call("_update_actions")
	assert_false(bool(town.call("_notice_board_near")))
	town.call("_input", _pressed_key(KEY_E))
	assert_false(detail.visible, "E away from the board does not reopen its detail")


func test_six_doors_docket_reads_live_law_facts_without_writing_state() -> void:
	var main := _prepared_main()
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.call("_enter_building", QingheTownLayout.building("qinghe.six_doors"))
	town.set("_player", QingheTownLayout.cell_center(Vector2i(80, 42)))
	town.call("_update_actions")
	assert_true(bool(town.call("_docket_near")))
	assert_eq(String(town.get("_near_kind")), "docket")
	assert_eq((town.get("_site_action") as Button).text,
		SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_button"])
	var before := StateHash.of(main.game_state())
	var saved := _save_bytes()
	town.call("_input", _pressed_key(KEY_E))
	var detail := town.get("_detail") as Control
	assert_true(detail.visible, "E beside the cabinet opens a read-only law record")
	var rendered := (town.get("_detail_text") as Label).text
	assert_string_contains(rendered, "六扇门案牍")
	assert_string_contains(rendered, "清白")
	var state := main.game_state()
	var grid := SkeletonGameState.assemble_world_grid(state) as WorldGrid
	var tile := SkeletonGameState.find_tile(grid, String(state["player_tile"]))
	assert_not_null(tile)
	assert_string_contains(rendered,
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["docket_heat"]) % tile.law_heat)
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_save_bytes(), saved, "reading the docket cannot write a save")
	town.call("_close_detail")
	town.set("_player", QingheTownLayout.cell_center(Vector2i(77, 43)))
	town.call("_update_actions")
	assert_false(bool(town.call("_docket_near")))
	town.call("_input", _pressed_key(KEY_E))
	assert_false(detail.visible, "E away from the cabinet does not reopen it")


# Independent A181 R3 stale daily and navigation regressions.
func test_refute_stale_daily_actions_release_latches() -> void:
	for kind in ["rest", "tea", "exit"]:
		var main := _prepared_main()
		main.game_state()[SkeletonGameState.SATIETY_KEY] = 73
		main.game_state()[SkeletonGameState.COMMODITIES_KEY]["grain"] = 5
		var town := main.current_screen() as SkeletonQingheTownScreen
		town.set_context(main.call("_town_context"))
		if kind == "rest":
			town.set("_site_id", QingheTownLayout.SIHAI_INN_ID)
			town.set("_floor_id", QingheTownLayout.FLOOR_2)
			town.set("_transition", "stairs_up")
			town.set("_player", QingheTownLayout.sihai_inn_rest_zone().get_center())
		elif kind == "tea":
			town.set("_site_id", QingheTownLayout.EAST_TEAHOUSE_ID)
			town.set("_floor_id", QingheTownLayout.FLOOR_1)
			town.set("_transition", "door_in")
			town.set("_player", Vector2(49*16+8,10*16+8))
		else:
			town.set("_player", Vector2(8,456))
		town.call("_sync_location_projection")
		town.call("_update_actions")
		town.call("_open_journal")
		var journal := town.get("_journal") as SkeletonQingheJournal
		if kind == "exit":
			journal.call("_show_page", SkeletonQingheJournal.PAGE_TRAVEL)
		else:
			journal.open_living_page()
		var action: Button = null
		for child in journal.find_children("*", "Button", true, false):
			var focus_key: String = "travel:exit" if kind == "exit" else "living:" + kind
			if String(child.get_meta("journal_focus_key", "")) == focus_key:
				action = child as Button
		assert_not_null(action, kind)
		if action == null:
			continue
		assert_false(action.disabled, kind + " positive live location setup")
		await _a188_expose_action(journal, action)
		var before := StateHash.of(main.game_state())
		town.set("_player", Vector2(840,456))
		action.pressed.emit()
		await get_tree().process_frame
		assert_eq(StateHash.of(main.game_state()), before, kind + " stale action rejected")
		assert_false(bool(journal.get("_living_pending")), kind + " stale latch released")
		_wipe_test_saves()

func test_refute_repeated_valid_market_after_refresh() -> void:
	var main := _prepared_main()
	var town := _at_market(main)
	var journal := town.get("_journal") as SkeletonQingheJournal
	var row := _first_allowed_buy(main.call("_town_context"))
	var id := String(row["item_id"])
	var price := int(row["unit_price"])
	for n in [1,2]:
		var button := _find_market_button(journal, SkeletonMarket.SIDE_BUY, id)
		assert_false(button.disabled)
		await _a188_expose_action(journal, button)
		button.pressed.emit()
		await get_tree().process_frame
		assert_eq(int(main.game_state()[SkeletonGameState.COIN_KEY]), 100-n*price)
		assert_false(bool(journal.get("_living_pending")))

func test_refute_valid_journal_exit_has_no_deferred_errors() -> void:
	var main := _prepared_main()
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set("_player", Vector2(8,456))
	town.call("_sync_location_projection")
	town.call("_update_actions")
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	journal.call("_show_page", SkeletonQingheJournal.PAGE_TRAVEL)
	var action: Button = null
	for child in journal.find_children("*", "Button", true, false):
		if String(child.get_meta("journal_focus_key", "")) == "travel:exit":
			action = child as Button
	assert_not_null(action)
	assert_false(action.disabled)
	await _a188_expose_action(journal, action)
	action.pressed.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_ne(main.current_screen_id(), SkeletonScreen.TOWN)


# Independent A181 R5 truthful availability and strict DTO regressions.
func test_refute_terminal_arrival_exit_button_is_truthfully_disabled() -> void:
	var main := _prepared_main()
	main.game_state()["current_day"] = 3
	main.game_state()["satiety"] = 40
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set_context(main.call("_town_context"))
	town.set("_player", Vector2(8,456))
	town.call("_sync_location_projection")
	town.call("_update_actions")
	var live := SkeletonMain.town_exit_projection(main.game_state(), QingheTownLayout.EXIT_WEST_GATE)
	assert_true(live["offer"]["allowed"])
	assert_true(live["offer"]["terminal_on_arrival"])
	assert_true((town.get("_site_action") as Button).disabled, "existing exit control truthfully refuses")
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	journal.call("_show_page", SkeletonQingheJournal.PAGE_TRAVEL)
	var action: Button = null
	for child in journal.find_children("*", "Button", true, false):
		if String(child.get_meta("journal_focus_key", "")) == "travel:exit":
			action = child as Button
	assert_not_null(action)
	assert_true(action.disabled, "travel exit must not advertise refused terminal arrival")
	var before := StateHash.of(main.game_state())
	action.pressed.emit()
	await get_tree().process_frame
	assert_eq(StateHash.of(main.game_state()), before, "terminal arrival remains uncommitted")

func test_refute_malformed_boolean_daily_dtos_emit_nothing() -> void:
	for kind in ["tea", "rest", "exit"]:
		for field in ["locality", "available"]:
			for bad in [1, "true", null, {}, []]:
				var ctx := _journal_context()
				ctx["living"]["tea"]["available"] = true
				ctx["living"]["rest"]["available"] = true
				if field == "locality":
					ctx["living"]["locality"][kind] = bad
				elif kind == "exit":
					ctx["living"]["exit"]["offer"]["allowed"] = bad
				else:
					ctx["living"][kind]["available"] = bad
				var journal := SkeletonQingheJournal.new()
				journal.setup(ctx)
				add_child_autofree(journal)
				if kind == "exit":
					journal.call("_show_page", SkeletonQingheJournal.PAGE_TRAVEL)
				else:
					journal.open_living_page()
				var emitted: Array = []
				journal.a_he_tea_requested.connect(func(): emitted.append("tea"))
				journal.qinghe_inn_rest_requested.connect(func(): emitted.append("rest"))
				journal.town_exit_requested.connect(func(): emitted.append("exit"))
				journal.call({"tea":"_request_a_he_tea", "rest":"_request_inn_rest", "exit":"_request_town_exit"}[kind])
				assert_true(emitted.is_empty(), "%s %s malformed %s must not emit" % [kind,field,str(bad)])


func test_travel_page_reuses_strict_exit_intent_gate() -> void:
	var context := _journal_context()
	context["living"]["locality"]["exit"] = true
	context["living"]["exit"] = {
		"label": "离镇前往竹林道",
		"exit_id": QingheTownLayout.EXIT_WEST_GATE,
		"target_id": "tile.qinghe.bamboo_road",
		"offer": {"allowed": true, "terminal_on_arrival": false},
	}
	var journal := SkeletonQingheJournal.new()
	journal.setup(context)
	add_child_autofree(journal)
	journal.call("_show_page", SkeletonQingheJournal.PAGE_TRAVEL)
	var action := (journal.get("_living_buttons") as Array[Button])[0]
	await _a188_expose_action(journal, action)
	watch_signals(journal)
	journal.call("_request_town_exit")
	assert_signal_emit_count(journal, "town_exit_requested", 1)
	assert_true(journal.take_living_intent("exit"),
		"Travel uses the same exact-key single-consume intent as Living")
	assert_false(journal.take_living_intent("exit"), "travel intent is consumed exactly once")
	context["living"]["locality"]["exit"] = 1
	journal.setup(context)
	await get_tree().process_frame
	journal.call("_show_page", SkeletonQingheJournal.PAGE_TRAVEL)
	journal.call("_request_town_exit")
	assert_signal_emit_count(journal, "town_exit_requested", 1,
		"truthy non-boolean locality cannot authorize the Travel action")



func test_a18_paper_pages_keep_native_bounds_pixel_font_full_quotes_and_selected_tab() -> void:
	var context := _journal_context()
	var host := Control.new()
	host.size = Vector2(640, 360)
	add_child_autofree(host)
	var journal := SkeletonQingheJournal.new()
	journal.setup(context)
	host.add_child(journal)
	var baseline := StateHash.of(context["state"])
	for spec in SkeletonQingheJournal.TAB_SPECS:
		journal.call("_show_page", int(spec["page"]))
		await get_tree().process_frame
		await get_tree().process_frame
		var panel := journal.get_child(1) as PanelContainer
		assert_eq(panel.get_global_rect(), Rect2(36, 28, 568, 304), str(spec))
		var rail := journal.find_child("JournalRail", true, false) as Control
		assert_eq(rail.size.x, 96.0)
		var selected := 0
		for tab in journal.get("_tab_buttons") as Array[Button]:
			if tab.theme_type_variation == &"TownTabActiveButton":
				selected += 1
			assert_true(panel.get_global_rect().encloses(tab.get_global_rect()))
		assert_eq(selected, 1)
		for node in journal.find_children("*", "Control", true, false):
			if node is Label or node is Button:
				var control := node as Control
				assert_eq(control.get_theme_font("font").resource_path, SkeletonQingheJournal.FONT.resource_path)
				assert_gte(control.get_theme_font_size("font_size"), 12)
				assert_eq(control.get_theme_font_size("font_size") % 12, 0)
		assert_eq(StateHash.of(context["state"]), baseline)
	journal.open_living_page()
	assert_true(_all_control_text(journal).contains(
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"])),
		"the complete 5wen/up-to30HP/no-day quote is disclosed even while the local service is disabled")
	var paper := (journal.get_child(1) as PanelContainer).get_theme_stylebox("panel") as StyleBoxFlat
	assert_eq(paper.bg_color, Color("ddd1af"))


func test_a18_long_market_action_names_prices_and_reasons_are_wrapped_not_elided() -> void:
	var context := _journal_context(false)
	var name := "完整物品名".repeat(20)
	context["living"]["market"]["buy_rows"] = [
		_market_row(SkeletonMarket.SIDE_BUY, "item.long", name, true, SkeletonMarket.REASON_OK, 123)]
	var host := Control.new()
	host.size = Vector2(640, 360)
	add_child_autofree(host)
	var journal := SkeletonQingheJournal.new()
	journal.setup(context)
	host.add_child(journal)
	journal.open_living_page()
	await get_tree().process_frame
	await get_tree().process_frame
	var button := _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.long")
	assert_not_null(button)
	if button == null:
		return
	assert_true(button.disabled)
	assert_true(button.text.contains(name))
	assert_true(button.text.contains("123"))
	assert_true(button.text.contains(SkeletonWorldScreen._market_disabled_text(SkeletonMarket.REASON_NO_MARKET)))
	assert_false(button.clip_text)
	assert_eq(button.text_overrun_behavior, TextServer.OVERRUN_NO_TRIMMING)
	assert_eq(button.autowrap_mode, TextServer.AUTOWRAP_WORD_SMART)
	assert_gt(button.size.y, 32.0, "complete long action text contributes real scrollable height")


func _a18_visible_clip(control: Control) -> Rect2:
	var clip := Rect2(0, 0, 640, 360)
	var ancestor := control.get_parent()
	while ancestor != null:
		if ancestor is Control and (ancestor as Control).clip_contents:
			clip = clip.intersection((ancestor as Control).get_global_rect())
		ancestor = ancestor.get_parent()
	return clip


func _a18_key(code: Key, shift := false) -> void:
	for pressed in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.pressed = pressed
		event.shift_pressed = shift
		get_viewport().push_input(event, true)
	await get_tree().process_frame
	await get_tree().process_frame


func _a18_journal(context: Dictionary) -> SkeletonQingheJournal:
	var host := Control.new()
	host.size = Vector2(640, 360)
	add_child_autofree(host)
	var journal := SkeletonQingheJournal.new()
	journal.setup(context)
	host.add_child(journal)
	journal.open_living_page()
	return journal


func _a18_market_context() -> Dictionary:
	var context := _journal_context()
	var rows: Array = []
	for i in 64:
		rows.append(_market_row(SkeletonMarket.SIDE_BUY, "item.focus.%03d" % i,
			"货品%03d" % i, true, SkeletonMarket.REASON_OK, i + 1))
	context["living"]["market"]["buy_rows"] = rows
	context["living"]["market"]["sell_rows"] = []
	return context


func test_a18_real_tab_arrow_and_refreshed_focus_reveal_late_market_row_before_accept() -> void:
	var context := _a18_market_context()
	var before := StateHash.of(context["state"])
	var journal := _a18_journal(context)
	await get_tree().process_frame
	await get_tree().process_frame
	var first := _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.000")
	first.grab_focus()
	for i in 63:
		await _a18_key(KEY_TAB)
		var owner := get_viewport().gui_get_focus_owner() as Button
		assert_not_null(owner)
		assert_true(_a18_visible_clip(owner).encloses(owner.get_global_rect()),
			"every actual Tab destination must be visible, not only in a scroll ancestor")
	var last := _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.063")
	assert_same(get_viewport().gui_get_focus_owner(), last)
	await _a18_key(KEY_UP)
	assert_same(get_viewport().gui_get_focus_owner(),
		_find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.062"))
	await _a18_key(KEY_DOWN)
	assert_same(get_viewport().gui_get_focus_owner(), last)
	journal.setup(context)
	for i in 4: await get_tree().process_frame
	last = _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.063")
	assert_same(get_viewport().gui_get_focus_owner(), last)
	assert_true(_a18_visible_clip(last).encloses(last.get_global_rect()),
		"semantic refresh must wait for real layout and reveal the retained row")
	watch_signals(journal)
	await _a18_key(KEY_ENTER)
	assert_signal_emit_count(journal, "market_requested", 1)
	assert_signal_emitted_with_parameters(journal, "market_requested", [SkeletonMarket.SIDE_BUY, "item.focus.063"])
	await _a18_key(KEY_ENTER)
	assert_signal_emit_count(journal, "market_requested", 1, "pending repeat stays single-flight")
	assert_eq(StateHash.of(context["state"]), before)


func test_a18_direct_disabled_nonlocal_stale_and_malformed_journal_callbacks_fail_closed() -> void:
	var context := _journal_context(false)
	context["living"]["tea"]["available"] = true
	context["living"]["rest"]["available"] = true
	context["living"]["locality"] = {"tea": false, "rest": false, "market": false, "exit": false}
	var journal := _a18_journal(context)
	watch_signals(journal)
	await get_tree().process_frame
	await get_tree().process_frame
	for key in ["living:tea", "living:rest"]:
		for button in journal.get("_living_buttons") as Array[Button]:
			if String(button.get_meta(JOURNAL_FOCUS_KEY_META, "")) == key:
				assert_true(button.disabled)
				button.pressed.emit()
	var buy := _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.consumable.jinchuang_yao")
	assert_true(buy.disabled)
	buy.pressed.emit()
	journal.call("_request_market", SkeletonMarket.SIDE_BUY, "item.forged")
	journal.call("_show_page", SkeletonQingheJournal.PAGE_TRAVEL)
	for button in journal.get("_living_buttons") as Array[Button]:
		assert_true(button.disabled)
		button.pressed.emit()
	context["living"]["locality"]["tea"] = "malformed"
	context["living"]["rest"]["available"] = "malformed"
	context["living"]["locality"]["rest"] = true
	journal.setup(context)
	await get_tree().process_frame
	journal.open_living_page()
	await get_tree().process_frame
	for button in journal.get("_living_buttons") as Array[Button]:
		assert_true(button.disabled, "malformed booleans cannot become eligible actions")
		button.pressed.emit()
	var valid := _journal_context()
	journal.setup(valid)
	for i in 3: await get_tree().process_frame
	buy = _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.consumable.jinchuang_yao")
	assert_false(buy.disabled)
	journal.setup(context)
	buy.pressed.emit()
	assert_signal_emit_count(journal, "market_requested", 0, "old visible row cannot act during queued context refresh")
	assert_signal_emit_count(journal, "a_he_tea_requested", 0)
	assert_signal_emit_count(journal, "qinghe_inn_rest_requested", 0)
	assert_signal_emit_count(journal, "town_exit_requested", 0)
	for i in 3: await get_tree().process_frame
	journal.visible = false
	for button in journal.get("_living_buttons") as Array[Button]: button.pressed.emit()
	assert_signal_emit_count(journal, "market_requested", 0)


func test_a18_long_tea_reflow_cannot_commit_rest_before_its_complete_quote_is_exposed() -> void:
	var context := _a18_market_context()
	context["living"]["tea"]["label"] = "阿禾热茶".repeat(30)
	context["living"]["rest"]["available"] = true
	var journal := _a18_journal(context)
	for i in 4: await get_tree().process_frame
	var rest := _find_button(journal, "四海客栈")
	var quote := rest.get_meta("journal_required_reading") as Label
	assert_eq(quote.text, String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"]))
	rest.grab_focus()
	for i in 3: await get_tree().process_frame
	assert_true(_a18_visible_clip(rest).encloses(rest.get_global_rect()))
	assert_true(_a18_visible_clip(quote).encloses(quote.get_global_rect()))
	var scroll := journal.find_children("*", "ScrollContainer", true, false)[0] as ScrollContainer
	# A mouse-wheel-equivalent viewport offset can hide a previously read quote.
	# The callback must reveal it and require another explicit confirmation.
	scroll.scroll_vertical += int(quote.global_position.y - scroll.global_position.y + quote.size.y / 2)
	await get_tree().process_frame
	assert_false(_a18_visible_clip(quote).encloses(quote.get_global_rect()), "negative fixture clips the quote")
	assert_true(_a18_visible_clip(rest).encloses(rest.get_global_rect()), "the action itself remains exposed")
	watch_signals(journal)
	rest.pressed.emit()
	assert_signal_emit_count(journal, "qinghe_inn_rest_requested", 0)
	for i in 3: await get_tree().process_frame
	assert_true(_a18_visible_clip(quote).encloses(quote.get_global_rect()))
	assert_true(_a18_visible_clip(rest).encloses(rest.get_global_rect()))
	await _a18_key(KEY_ENTER)
	assert_signal_emit_count(journal, "qinghe_inn_rest_requested", 1)


func _a18_held_key(code: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = code
	event.pressed = true
	get_viewport().push_input(event, true)
	await get_tree().create_timer(0.1).timeout
	event = InputEventKey.new()
	event.keycode = code
	get_viewport().push_input(event, true)
	await get_tree().create_timer(0.3).timeout


func _a18_wait_reveal(journal: SkeletonQingheJournal) -> void:
	for i in 24:
		await get_tree().process_frame
		if not bool(journal.get("_focus_reveal_pending")) and not bool(journal.get("_refresh_scheduled")):
			return
	assert_false(bool(journal.get("_focus_reveal_pending")), "layout work must terminate within its finite budget")


func test_a18_v3_bidirectional_identical_refresh_keeps_actual_focus_visible_for_36_frames() -> void:
	var context := _a18_market_context()
	var before := JSON.stringify(context)
	var journal := _a18_journal(context)
	for i in 4: await get_tree().process_frame
	var first := _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.000")
	first.grab_focus()
	for i in 63: await _a18_key(KEY_TAB)
	var last := _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.063")
	assert_same(get_viewport().gui_get_focus_owner(), last)
	assert_true(_a18_visible_clip(last).encloses(last.get_global_rect()))
	journal.setup(context)
	await _a18_wait_reveal(journal)
	for i in 36:
		await get_tree().process_frame
		last = _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.063")
		assert_same(get_viewport().gui_get_focus_owner(), last)
		assert_true(_a18_visible_clip(last).encloses(last.get_global_rect()), "last row after layout frame%d" % i)
	for i in 63: await _a18_key(KEY_TAB, true)
	first = _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.000")
	assert_same(get_viewport().gui_get_focus_owner(), first)
	assert_true(_a18_visible_clip(first).encloses(first.get_global_rect()))
	journal.setup(context)
	await _a18_wait_reveal(journal)
	for i in 36:
		await get_tree().process_frame
		first = _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.000")
		assert_same(get_viewport().gui_get_focus_owner(), first)
		assert_true(_a18_visible_clip(first).encloses(first.get_global_rect()), "first row after reverse refresh frame%d" % i)
	watch_signals(journal)
	await _a18_held_key(KEY_ENTER)
	assert_signal_emit_count(journal, "market_requested", 1)
	assert_signal_emitted_with_parameters(journal, "market_requested", [SkeletonMarket.SIDE_BUY, "item.focus.000"])
	await _a18_held_key(KEY_ENTER)
	assert_signal_emit_count(journal, "market_requested", 1)
	assert_eq(JSON.stringify(context), before)


func test_a18_v3_offscreen_held_accept_reveals_then_requires_another_explicit_activation() -> void:
	var context := _a18_market_context()
	var before := JSON.stringify(context)
	var journal := _a18_journal(context)
	for i in 4: await get_tree().process_frame
	var first := _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.000")
	first.grab_focus()
	await _a18_wait_reveal(journal)
	var scroll := journal.find_children("*", "ScrollContainer", true, false)[0] as ScrollContainer
	var finished_generation := int(journal.get("_focus_reveal_generation"))
	var finished_frames := int(journal.get("_focus_reveal_frames"))
	scroll.scroll_vertical = 346
	for i in 36: await get_tree().process_frame
	assert_false(_a18_visible_clip(first).intersects(first.get_global_rect()))
	assert_same(get_viewport().gui_get_focus_owner(), first)
	assert_eq(int(journal.get("_focus_reveal_generation")), finished_generation,
		"user scrolling does not cause a perpetual focus-follow loop")
	assert_eq(int(journal.get("_focus_reveal_frames")), finished_frames)
	watch_signals(journal)
	await _a18_held_key(KEY_ENTER)
	assert_signal_emit_count(journal, "market_requested", 0, "offscreen price cannot be accepted")
	await _a18_wait_reveal(journal)
	assert_true(_a18_visible_clip(first).encloses(first.get_global_rect()))
	assert_false(bool(journal.get("_living_pending")), "a reveal alone does not arm a transaction")
	await _a18_held_key(KEY_ENTER)
	assert_signal_emit_count(journal, "market_requested", 1)
	await _a18_held_key(KEY_ENTER)
	first.pressed.emit()
	assert_signal_emit_count(journal, "market_requested", 1, "held/direct pending repeats stay single-flight")
	assert_eq(JSON.stringify(context), before)


func test_a18_v3_newer_focus_rapid_refresh_hidden_page_change_and_freed_jobs_cancel_safely() -> void:
	var context := _a18_market_context()
	var changed := context.duplicate(true)
	changed["living"]["tea"]["label"] = "阿禾热茶".repeat(30)
	changed["living"]["rest"]["available"] = true
	var before := StateHash.of(context["state"])
	var journal := _a18_journal(context)
	for i in 4: await get_tree().process_frame
	var first := _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.000")
	var last := _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.063")
	last.grab_focus()
	journal.setup(changed)
	journal.setup(context)
	first.grab_focus()
	await _a18_wait_reveal(journal)
	first = _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.000")
	for i in 36:
		await get_tree().process_frame
		assert_same(get_viewport().gui_get_focus_owner(), first, "latest focus wins over the queued old row")
		assert_true(_a18_visible_clip(first).encloses(first.get_global_rect()))
	assert_eq(JSON.stringify(journal.get("_context")), JSON.stringify(context))
	last = _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.063")
	last.grab_focus()
	journal.setup(changed)
	var settings: Button
	for tab in journal.get("_tab_buttons") as Array[Button]:
		if int(tab.get_meta("journal_page")) == SkeletonQingheJournal.PAGE_SETTINGS: settings = tab
	settings.grab_focus()
	for i in 36:
		await get_tree().process_frame
		assert_same(get_viewport().gui_get_focus_owner(), settings, "delayed reveal cannot steal navigation focus")
	journal.setup(context)
	journal.call("_show_page", SkeletonQingheJournal.PAGE_LEDGER)
	var ledger_owner := get_viewport().gui_get_focus_owner()
	for i in 36:
		await get_tree().process_frame
		assert_same(get_viewport().gui_get_focus_owner(), ledger_owner)
		assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_LEDGER)
	journal.open_living_page()
	for i in 4: await get_tree().process_frame
	last = _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.063")
	last.grab_focus()
	var outside := Button.new()
	outside.text = "outside focus"
	add_child_autofree(outside)
	journal.visible = false
	outside.grab_focus()
	journal.setup(changed)
	for i in 36:
		await get_tree().process_frame
		assert_true(outside.has_focus())
		assert_false(bool(journal.get("_focus_reveal_pending")))
	assert_eq(StateHash.of(context["state"]), before)
	journal.visible = true
	journal.open_living_page()
	for i in 4: await get_tree().process_frame
	var rest := _find_button(journal, "四海客栈")
	rest.grab_focus()
	await _a18_wait_reveal(journal)
	var quote := rest.get_meta("journal_required_reading") as Label
	assert_true(_a18_visible_clip(rest).encloses(rest.get_global_rect()))
	assert_true(_a18_visible_clip(quote).encloses(quote.get_global_rect()))
	# Destroy an actively scheduled receiver: no coroutine may resume on a freed class.
	last = _find_market_button(journal, SkeletonMarket.SIDE_BUY, "item.focus.063")
	last.grab_focus()
	assert_true(bool(journal.get("_focus_reveal_pending")))
	journal.queue_free()
	for i in 4: await get_tree().process_frame
	assert_false(is_instance_valid(journal))


func _a188_expose_action(journal: SkeletonQingheJournal, action: Button) -> void:
	for i in 4: await get_tree().process_frame
	action.grab_focus()
	await _a18_wait_reveal(journal)
	assert_true(bool(journal.call("_fully_exposed", action)), "positive or stale-locality fixture uses actually visible action")
	if action.has_meta("journal_required_reading"):
		assert_true(bool(journal.call("_fully_exposed", action.get_meta("journal_required_reading"))), "full cost quote is visible before intent")


func test_a188_queued_journal_or_button_cannot_emit_equipment() -> void:
	for queued in ["none", "journal", "button"]:
		var journal := SkeletonQingheJournal.new()
		journal.setup({"state": SkeletonGameState.new_game(), "equippables": [{
			"id": "item.weapon.old_iron_sword", "display_name": "旧剑", "slot": "main_hand", "stat_preview": {}}]})
		add_child_autofree(journal)
		journal.open_equipment_page()
		for i in 3: await get_tree().process_frame
		var buttons := (journal.get("_page_host") as Control).find_children("*", "Button", true, false)
		assert_false(buttons.is_empty())
		if buttons.is_empty(): continue
		var button := buttons[0] as Button
		watch_signals(journal)
		if queued == "journal": journal.queue_free()
		if queued == "button": button.queue_free()
		button.pressed.emit()
		assert_signal_emit_count(journal, "equip_requested", 1 if queued == "none" else 0)
