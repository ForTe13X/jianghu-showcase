extends GutTest
## Synthetic DTO + Control geometry/intent tests only, not ordinary market or human input evidence.

const FOCUS_KEY := "journal_focus_key"


func _row(identity: String, label: String) -> Dictionary:
	return {"row_id": identity, "label": label, "detail": "市集定价 · 每次一件",
		"price": 5, "enabled": true, "reason": "", "quote_binding": "quote:" + identity}


func _context(local_market := true) -> Dictionary:
	var rows: Array[Dictionary] = []
	for index in 14:
		rows.append(_row("buy:row%d" % index, "购入 试验货物%d" % index))
	rows.append(_row("sell:owned1", "售出 自有试验物 · 编号1"))
	return {"build_workspace_ready": true, "state": SkeletonGameState.new_game(43),
		"living": {"vitals": {"hp": 120, "hp_max": 120, "satiety": 100, "coin": 16},
			"equipment_count": 2, "consumable_count": 1,
			"tea": {"available": false, "label": "阿禾热茶"},
			"rest": {"available": false, "label": "四海客栈"},
			"locality": {"market": local_market, "tea": false, "rest": false},
			"rich_market": {"schema_version": 1, "session_id": "layout:test:1",
				"base_binding": "base:1", "content_binding": "content:1", "rows": rows}}}


func _journal(context: Dictionary) -> SkeletonQingheJournal:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var journal := SkeletonQingheJournal.new()
	journal.setup(context)
	viewport.add_child(journal)
	journal.open_living_page()
	return journal


func _settle() -> void:
	for index in 20:
		await get_tree().process_frame


func _button(journal: SkeletonQingheJournal, key: String) -> Button:
	for node in journal.find_children("*", "Button", true, false):
		if String(node.get_meta(FOCUS_KEY, "")) == key:
			return node as Button
	return null


func _side(journal: SkeletonQingheJournal, side: String) -> void:
	var tab := _button(journal, "rich_market_side:" + side)
	assert_not_null(tab)
	if tab != null:
		tab.grab_focus()
		tab.pressed.emit()
	await _settle()


func test_goods_scroll_keeps_services_vitals_tabs_and_footer_stationary_and_clipped_rows_cannot_commit() -> void:
	var context := _context()
	var source_hash := StateHash.of(context)
	var journal := _journal(context)
	await _settle()
	var goods := journal.find_child("RichMarketScroll", true, false) as ScrollContainer
	var services := journal.find_child("RichServices", true, false) as Control
	var vitals := journal.find_child("RichLivingVitals", true, false) as Control
	var footer := journal.find_child("RichLivingControls", true, false) as Control
	var buy_tab := _button(journal, "rich_market_side:buy")
	assert_not_null(goods)
	assert_not_null(services)
	assert_not_null(vitals)
	assert_not_null(footer)
	assert_not_null(buy_tab)
	if goods == null or services == null or vitals == null or footer == null or buy_tab == null:
		return
	assert_gt(goods.size.x, services.size.x * 1.6, "goods get usable width instead of the old244px service minimum")
	assert_true(journal.call("_fully_exposed", services), "the128px service column fits the640logical viewport")
	assert_true(journal.call("_fully_exposed", vitals))
	assert_true(journal.call("_fully_exposed", footer))
	assert_true(journal.call("_fully_exposed", buy_tab))
	var stationary := [services.get_global_rect(), vitals.get_global_rect(), footer.get_global_rect(), buy_tab.get_global_rect()]
	goods.scroll_vertical = int(goods.get_v_scroll_bar().max_value)
	await _settle()
	assert_eq([services.get_global_rect(), vitals.get_global_rect(), footer.get_global_rect(), buy_tab.get_global_rect()], stationary)
	var first := _button(journal, "rich_market:buy:row0")
	assert_not_null(first)
	if first == null: return
	assert_false(journal.call("_fully_exposed", first))
	var requests: Array[Dictionary] = []
	journal.rich_market_requested.connect(func(request: Dictionary) -> void: requests.append(request))
	first.pressed.emit()
	assert_true(requests.is_empty(), "a clipped action reveals, but the initial press cannot trade")
	await _settle()
	var reading := first.get_meta("journal_required_reading") as Control
	assert_true(journal.call("_fully_exposed", first))
	assert_true(journal.call("_fully_exposed", reading), "the whole price/detail card must also be exposed")
	first.pressed.emit()
	assert_eq(requests.size(), 1)
	if not requests.is_empty():
		assert_eq(requests[0]["quote_binding"], "quote:buy:row0")
	assert_eq(StateHash.of(context), source_hash)


func test_side_switch_is_deferred_preserves_selected_focus_and_refresh_uses_only_new_bindings() -> void:
	var context := _context()
	var journal := _journal(context)
	await _settle()
	assert_true(_button(journal, "rich_market_side:buy").button_pressed)
	assert_null(_button(journal, "rich_market:sell:owned1"))
	var sell_tab := _button(journal, "rich_market_side:sell")
	sell_tab.grab_focus()
	sell_tab.pressed.emit()
	assert_true(bool(journal.get("_refresh_scheduled")))
	assert_true(is_instance_valid(sell_tab), "the emitting Control survives until the deferred rebuild")
	assert_not_null(_button(journal, "rich_market:buy:row0"))
	await _settle()
	assert_null(_button(journal, "rich_market:buy:row0"))
	assert_not_null(_button(journal, "rich_market:sell:owned1"))
	assert_true(_button(journal, "rich_market_side:sell").button_pressed)
	assert_false(_button(journal, "rich_market_side:buy").button_pressed)
	assert_eq(journal.page_focus_key(), "rich_market_side:sell")
	context["living"]["rich_market"]["session_id"] = "layout:test:2"
	context["living"]["rich_market"]["base_binding"] = "base:2"
	context["living"]["rich_market"]["rows"][14]["quote_binding"] = "quote:new"
	journal.setup(context)
	await _settle()
	assert_true(_button(journal, "rich_market_side:sell").button_pressed)
	assert_eq(journal.page_focus_key(), "rich_market_side:sell")
	var requests: Array[Dictionary] = []
	journal.rich_market_requested.connect(func(request: Dictionary) -> void: requests.append(request))
	var sell := _button(journal, "rich_market:sell:owned1")
	sell.grab_focus()
	await _settle()
	sell.pressed.emit()
	assert_eq(requests.size(), 1)
	if not requests.is_empty():
		assert_eq(requests[0].size(), 7)
		assert_eq(requests[0]["session_id"], "layout:test:2")
		assert_eq(requests[0]["base_binding"], "base:2")
		assert_eq(requests[0]["quote_binding"], "quote:new")


func test_pending_trade_and_queued_context_refresh_both_refuse_tab_reconstruction() -> void:
	var context := _context()
	var journal := _journal(context)
	await _settle()
	var requests: Array[Dictionary] = []
	journal.rich_market_requested.connect(func(request: Dictionary) -> void: requests.append(request))
	var buy := _button(journal, "rich_market:buy:row0")
	buy.grab_focus()
	await _settle()
	buy.pressed.emit()
	assert_eq(requests.size(), 1)
	assert_true(bool(journal.get("_living_pending")))
	var sell_tab := _button(journal, "rich_market_side:sell")
	assert_true(sell_tab.disabled, "side navigation cannot clear a pending transaction latch")
	sell_tab.pressed.emit()
	assert_eq(journal.get("_rich_market_side"), SkeletonMarket.SIDE_BUY)
	assert_false(bool(journal.get("_refresh_scheduled")))
	buy.pressed.emit()
	assert_eq(requests.size(), 1)
	journal.setup(context)
	assert_true(bool(journal.get("_refresh_scheduled")))
	sell_tab.pressed.emit()
	assert_eq(journal.get("_rich_market_side"), SkeletonMarket.SIDE_BUY)
	await _settle()
	assert_false(bool(journal.get("_living_pending")))
	assert_false(_button(journal, "rich_market_side:sell").disabled)
	assert_true(_button(journal, "rich_market_side:buy").button_pressed)


func test_tabs_never_override_locality_ambiguous_rows_or_closed_source_shape() -> void:
	var context := _context(false)
	context["living"]["rich_market"]["rows"].append(_row("buy:row0", "重复报价"))
	var journal := _journal(context)
	await _settle()
	assert_null(_button(journal, "rich_market:buy:row0"), "both ambiguous display identities are omitted")
	assert_true(_button(journal, "rich_market:buy:row1").disabled)
	await _side(journal, SkeletonMarket.SIDE_SELL)
	var sell := _button(journal, "rich_market:sell:owned1")
	assert_not_null(sell)
	if sell != null: assert_true(sell.disabled)
	var requests: Array[Dictionary] = []
	journal.rich_market_requested.connect(func(request: Dictionary) -> void: requests.append(request))
	journal.call("_request_rich_market", "sell:owned1")
	assert_true(requests.is_empty(), "a local side change does not grant stall proximity")
	context["living"]["rich_market"]["canonical_selection"] = {"kind": "stack"}
	journal.setup(context)
	await _settle()
	assert_null(_button(journal, "rich_market:sell:owned1"), "unknown authority fields refuse the source projection")
	journal.call("_request_rich_market", "sell:owned1")
	assert_true(requests.is_empty())



func _owned_frame_listener_count(journal_id: int) -> int:
	var count := 0
	for connection: Dictionary in get_tree().process_frame.get_connections():
		var callback: Callable = connection["callable"]
		if callback.get_object_id() == journal_id:
			count += 1
	return count


func test_copied_old_one_shot_cannot_erase_newer_reveal_and_latest_job_stays_finite_and_free_safe() -> void:
	var journal := _journal(_context())
	await _settle()
	var first := _button(journal, "rich_market:buy:row0")
	var sell_tab := _button(journal, "rich_market_side:sell")
	assert_not_null(first)
	assert_not_null(sell_tab)
	if first == null or sell_tab == null: return
	var journal_id := journal.get_instance_id()
	assert_eq(_owned_frame_listener_count(journal_id), 0)
	var rearmed: Array[bool] = []
	var copied_old_tick_pending: Array[bool] = []
	# Godot snapshots all listeners, then disconnects ONE_SHOT slots before invoking
	# any of them. This earlier slot focuses B after old A is copied but before A
	# runs. B's new listener belongs to the next frame, not the current snapshot.
	var rearm_before_old_tick := func() -> void:
		var copied_tick: Callable = journal.get("_focus_reveal_tick")
		copied_old_tick_pending.append(copied_tick.is_valid() \
			and not get_tree().process_frame.is_connected(copied_tick))
		sell_tab.grab_focus()
		rearmed.append(true)
	get_tree().process_frame.connect(rearm_before_old_tick, CONNECT_ONE_SHOT)
	first.grab_focus()
	var old_generation := int(journal.get("_focus_reveal_generation"))
	assert_eq(_owned_frame_listener_count(journal_id), 1)
	await get_tree().process_frame
	assert_eq(rearmed.size(), 1, "the earlier process_frame slot really ran")
	assert_eq(copied_old_tick_pending, [true], "A was copied and disconnected, but had not run/rearmed before B")
	assert_gt(int(journal.get("_focus_reveal_generation")), old_generation)
	assert_eq(journal.get("_focus_reveal_target"), sell_tab.get_instance_id())
	assert_true(sell_tab.has_focus())
	var newer_tick: Callable = journal.get("_focus_reveal_tick")
	assert_true(newer_tick.is_valid(), "copied stale A must retain B's tracked next-frame listener")
	assert_eq(_owned_frame_listener_count(journal_id), 1)
	if not newer_tick.is_valid(): return
	assert_true(get_tree().process_frame.is_connected(newer_tick))
	# Focus C in the same resumed frame: it must replace B through the owned handle,
	# without a duplicate base-method connection or losing the next reveal tick.
	first.grab_focus()
	assert_eq(journal.get("_focus_reveal_target"), first.get_instance_id())
	assert_eq(_owned_frame_listener_count(journal_id), 1)
	await _settle()
	assert_true(first.has_focus())
	assert_false(bool(journal.get("_focus_reveal_pending")))
	assert_lte(int(journal.get("_focus_reveal_frames")), SkeletonQingheJournal.FOCUS_REFLOW_FRAME_LIMIT)
	assert_eq(_owned_frame_listener_count(journal_id), 0, "finite reveal has no permanent process_frame callback")
	assert_true(journal.call("_fully_exposed", first))
	assert_true(journal.call("_fully_exposed", first.get_meta("journal_required_reading")))
	sell_tab.grab_focus()
	assert_eq(_owned_frame_listener_count(journal_id), 1)
	journal.queue_free()
	await _settle()
	assert_false(is_instance_valid(journal))
	assert_eq(_owned_frame_listener_count(journal_id), 0, "the freed receiver owns no live listener")
