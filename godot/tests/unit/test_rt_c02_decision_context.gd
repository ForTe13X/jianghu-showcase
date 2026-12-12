extends GutTest
## C02's compact readout projects decisions without becoming a battle writer.
## Explicit legacy live-Orders coverage; the paused-sheet default has its own suite.

const UI = preload("res://assets/themes/jianghu_ui.gd")
const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")


func test_cards_keep_next_aim_order_and_exit_visible_at_native_size() -> void:
	var mounted: Dictionary = await _mount_group(Vector2i(640, 360))
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var context := session.get_node("%GroupDecisionContext") as VBoxContainer
	var next_card := session.get_node("%GroupNextCard") as Label
	var threat := session.get_node("%GroupThreat") as Label
	var aim := session.get_node("%GroupAim") as Label
	var order := session.get_node("%GroupOrder") as Label
	var exit := session.get_node("%GroupExit") as Label
	var scroll := session.get_node("Margin/Layout/MainRow/ActorScroll") as ScrollContainer
	var canvas := session.board_view.canvas
	(session.get_node("%CompactCards") as Button).pressed.emit()
	await get_tree().process_frame
	assert_true(session.group_decision_context_preview)
	assert_true(context.is_visible_in_tree())
	for label in [next_card, threat, aim, order, exit]:
		assert_true(_inside(scroll, label), "the complete compact decision line fits")
		var role_size: int = UI.BODY_SIZE if label == threat else UI.CAPTION_SIZE
		assert_eq(label.get_theme_font("font"), UI.BODY_FONT)
		assert_eq(label.get_theme_font_size("font_size"), role_size)
		assert_gte(label.get_theme_font("font").get_height(role_size), 17.0,
			"native active-font decision facts retain a readable actual line height")
	assert_false(scroll.get_h_scroll_bar().visible)
	assert_false(scroll.get_v_scroll_bar().visible)
	assert_true(session.prepared_queue.is_visible_in_tree())
	assert_true(_inside(scroll, session.prepared_queue),
		"the complete real queue fits beside the current decision readout")
	assert_true(session.board_view.is_visible_in_tree())
	var exit_point := canvas.get_global_rect().position \
		+ canvas.order_cell_center_local(Vector2i(7, 0))
	assert_true(Rect2(Vector2.ZERO, Vector2(viewport.size)).has_point(exit_point),
		"EXIT remains on the board at 640x360")
	var hero: Dictionary = session.state["actors"]["hero"]
	var deck: Dictionary = hero["deck_state"]
	var first_id := String(deck["prepared"][0])
	var skill_id := String(deck["skill_by_instance"][first_id])
	var first_name := String(session.state["skills"][skill_id]["display_name"])
	assert_true(next_card.text.contains(first_name))
	assert_true(session.compact_info.text.contains(first_name.left(8)),
		"the command bar does not trade the prepared cue for retreat progress")
	assert_true(order.text.contains("未下达"))
	assert_true(threat.text.contains("未见起手或弹道"),
		"the opening has no committed enemy windup or released shot")
	assert_true(exit.text.contains("主0/90") and exit.text.contains("伴0/90"))
	var before_hash := StateHash.of(session.state)
	var before_tick := int(session.state["combat_tick"])
	_click_actor(viewport, canvas, "netter")
	await get_tree().process_frame
	assert_true(aim.text.contains(String(session.actor_display_names["netter"])))
	assert_eq(StateHash.of(session.state), before_hash,
		"a local hero aim changes presentation only")
	assert_eq(int(session.state["combat_tick"]), before_tick)
	await _dispose(viewport)


func test_orders_show_only_committed_companion_order_and_live_exit_facts() -> void:
	var mounted: Dictionary = await _mount_group(Vector2i(640, 360))
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var context := session.get_node("%GroupDecisionContext") as VBoxContainer
	var order := session.get_node("%GroupOrder") as Label
	var exit := session.get_node("%GroupExit") as Label
	var threat := session.get_node("%GroupThreat") as Label
	var next_card := session.get_node("%GroupNextCard") as Label
	var scroll := session.get_node("Margin/Layout/MainRow/ActorScroll") as ScrollContainer
	var orders := session.get_node("%PartyOrders") as RtPartyOrders
	(session.get_node("%CompactOrders") as Button).pressed.emit()
	await get_tree().process_frame
	assert_true(context.is_visible_in_tree())
	assert_true(orders.is_visible_in_tree())
	assert_true(_inside(scroll, orders.get_node("%IssueButton")))
	assert_true(_inside(scroll, exit), "the live Orders form and exit readout both fit")
	assert_true(_inside(scroll, threat), "the committed-threat line fits above Orders")
	assert_eq(threat.get_theme_font("font"), UI.BODY_FONT)
	assert_eq(threat.get_theme_font_size("font_size"), UI.BODY_SIZE)
	assert_gte(threat.get_theme_font("font").get_height(UI.BODY_SIZE), 17.0)
	var before_hash := StateHash.of(session.state)
	var picker := orders.get_node("%OrderPicker") as OptionButton
	picker.select(2) # Focus target.
	picker.item_selected.emit(2)
	_click_actor(viewport, session.board_view.canvas, "blade")
	await get_tree().process_frame
	assert_eq(orders.selected_target_id(), "blade")
	session.call("_refresh")
	assert_true(order.text.contains("未下达"),
		"refreshing a companion proposal cannot label it as an issued order")
	assert_eq(StateHash.of(session.state), before_hash)
	(orders.get_node("%IssueButton") as Button).pressed.emit()
	await get_tree().process_frame
	assert_eq(String(session.state["actors"]["companion"]["party_order_kind"]),
		"focus_target")
	assert_true(order.text.contains(String(session.actor_display_names["blade"])))
	assert_ne(StateHash.of(session.state), before_hash,
		"Issue sends the order through the reducer")
	assert_true(_inside(scroll, exit),
		"accepted-order feedback does not push the exit readout below the viewport")
	assert_true(_inside(scroll, threat))
	(session.get_node("%CompactCards") as Button).pressed.emit()
	await get_tree().process_frame
	var projected: Dictionary = session.state.duplicate(true)
	projected["actors"]["hero"]["escape_progress"] = 37
	projected["actors"]["companion"]["escape_progress"] = 12
	session.state = projected
	session.call("_refresh")
	assert_true(exit.text.contains("主37/90") and exit.text.contains("伴12/90"))
	assert_true(next_card.text.contains("NEXT"), "the next card survives an exit hold")
	assert_true(_inside(scroll, exit), "the Cards exit readout fits during a hold")
	projected["actors"]["companion"]["is_escaped"] = true
	session.call("_refresh")
	assert_true(exit.text.contains("已撤离"))
	projected["actors"]["hero"]["is_downed"] = true
	session.call("_refresh")
	assert_true(exit.text.contains("倒地"))
	await _dispose(viewport)


func test_context_hides_outside_live_compact_decisions_and_help_distinguishes_exit() -> void:
	var mounted: Dictionary = await _mount_group(Vector2i(640, 360))
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var context := session.get_node("%GroupDecisionContext") as VBoxContainer
	var help := session.get_node("HelpOverlay/HelpMargin/HelpColumn/HelpText") as Label
	assert_true(help.text.contains("90") and help.text.contains("受伤"))
	assert_true(help.text.contains("退出") and help.text.contains("菜单"))
	assert_false(context.is_visible_in_tree(), "the board-only opening needs no side strip")
	(session.get_node("%CompactCards") as Button).pressed.emit()
	await get_tree().process_frame
	assert_true(context.is_visible_in_tree())
	session.call("_toggle_pause")
	assert_false(context.is_visible_in_tree())
	session.call("_toggle_pause")
	assert_true(context.is_visible_in_tree())
	session.group_decision_context_preview = false
	session.call("_refresh")
	assert_false(context.is_visible_in_tree(), "other scenes can retain their prior layout")
	assert_eq(session.prepared_queue.custom_minimum_size.y, 180.0,
		"disabling C02 context restores the ordinary queue minimum")
	await _dispose(viewport)

	var large: Dictionary = await _mount_group(Vector2i(1280, 720))
	var large_viewport: SubViewport = large["viewport"]
	var large_session: RtBattleSession = large["session"]
	assert_false((large_session.get_node("%GroupDecisionContext") as Control).visible)
	assert_true(large_session.objective_label.is_visible_in_tree())
	assert_true(large_session.board_view.canvas.group_readout_active,
		"the existing full-size tactical plaques remain available")
	await _dispose(large_viewport)


func _mount_group(size: Vector2i) -> Dictionary:
	var viewport := SubViewport.new()
	viewport.size = size
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = GROUP_SCENE.instantiate() as RtBattleSession
	session.set("compact_paused_party_orders", false)
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	await get_tree().process_frame
	session.set_physics_process(false)
	return {"viewport": viewport, "session": session}


func _click_actor(viewport: SubViewport, canvas: RtBoardCanvas, actor_id: String) -> void:
	var position := canvas.get_global_rect().position + canvas.order_actor_center_local(actor_id)
	var down := InputEventMouseButton.new()
	down.button_index = MOUSE_BUTTON_LEFT
	down.position = position
	down.global_position = position
	down.pressed = true
	viewport.push_input(down, true)
	var up := InputEventMouseButton.new()
	up.button_index = MOUSE_BUTTON_LEFT
	up.position = position
	up.global_position = position
	up.pressed = false
	viewport.push_input(up, true)


func _inside(container: Control, item: Control) -> bool:
	var bounds := container.get_global_rect()
	var item_bounds := item.get_global_rect()
	return item_bounds.position.x >= bounds.position.x - 0.5 \
		and item_bounds.position.y >= bounds.position.y - 0.5 \
		and item_bounds.end.x <= bounds.end.x + 0.5 \
		and item_bounds.end.y <= bounds.end.y + 0.5


func _dispose(viewport: SubViewport) -> void:
	viewport.queue_free()
	await get_tree().process_frame
