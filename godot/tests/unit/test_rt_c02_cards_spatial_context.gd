extends GutTest
## C02 can read the live board, choose a target and play its prepared head together.
## Explicit legacy live-Orders coverage; the paused-sheet default has its own suite.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const MAX_TERMINAL_STEPS := 3200


func test_compact_cards_keep_board_and_play_button_visible_with_local_aim() -> void:
	var mounted: Dictionary = await _mount_group(Vector2i(640, 360))
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var board: RtBoardView = session.board_view
	var canvas: RtBoardCanvas = board.canvas
	var queue: RtPreparedQueue = session.prepared_queue
	var scroll := session.get_node("Margin/Layout/MainRow/ActorScroll") as ScrollContainer
	assert_true(session.group_cards_spatial_preview)
	assert_true(session.group_board_target_pick_preview)
	assert_eq(String(session.state["actors"]["hero"]["control_mode"]), "auto")
	await _tap_action(session, "rt09_mode")
	assert_eq(String(session.state["actors"]["hero"]["control_mode"]), "manual")
	(session.get_node("%CompactCards") as Button).pressed.emit()
	await get_tree().process_frame
	assert_true(board.is_visible_in_tree(), "Cards keeps the arena in view")
	assert_true(queue.is_visible_in_tree(), "the prepared queue stays beside the arena")
	assert_true(canvas.combat_target_selection_enabled,
		"the visible Cards board accepts the same local hero aim")
	assert_eq(canvas.board_width, 8)
	assert_eq(canvas.board_height, 7)
	assert_eq(canvas.terrain_rows[0], ".......E")
	assert_true(board.size.x >= 270.0, "board tokens retain a readable column")
	assert_true(board.get_global_rect().end.x <= scroll.get_global_rect().position.x + 1.0,
		"board and queue occupy separate columns")
	assert_true(_inside(scroll, queue), "prepared queue fits its viewport")
	assert_false(scroll.get_h_scroll_bar().visible, "Cards needs no horizontal scroll")
	assert_false(scroll.get_v_scroll_bar().visible, "Cards needs no vertical scroll")
	var exit_point := canvas.get_global_rect().position \
		+ canvas.order_cell_center_local(Vector2i(7, 0))
	assert_true(board.get_global_rect().has_point(exit_point),
		"the authored exit remains on the visible board")
	assert_true(Rect2(Vector2.ZERO, Vector2(viewport.size)).has_point(exit_point),
		"the exit remains inside the compact viewport")

	var prepared: Array = session.state["actors"]["hero"]["deck_state"]["prepared"]
	assert_gt(prepared.size(), 0)
	if prepared.is_empty():
		await _dispose(viewport)
		return
	var card_id := String(prepared[0])
	var play := _queue_play_button(queue)
	assert_not_null(play)
	if play == null:
		await _dispose(viewport)
		return
	assert_true(play.is_visible_in_tree())
	assert_true(_inside(scroll, play), "Play remains visible without scrolling")

	var before_hash := StateHash.of(session.state)
	var before_tick := int(session.state["combat_tick"])
	_click_actor(viewport, canvas, "netter")
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), "netter")
	assert_eq(canvas.selected_target_id, "netter")
	assert_eq(StateHash.of(session.state), before_hash,
		"panel navigation and aiming remain presentation state")
	assert_eq(int(session.state["combat_tick"]), before_tick)

	_click_control(viewport, play)
	await get_tree().process_frame
	var steps: Array = session.replay_transcript["steps"]
	assert_gt(steps.size(), 0)
	var commands: Array = steps.back()["commands"]
	assert_eq(commands.size(), 1, "one ordinary Play click reaches the reducer")
	if commands.size() == 1:
		var command: Dictionary = commands[0]
		assert_eq(String(command["actor_id"]), "hero")
		assert_eq(String(command["kind"]), "play_prepared")
		assert_eq(String(command["payload"]["card_instance_id"]), card_id)
		assert_eq(String(command["payload"]["target_id"]), "netter")
	assert_eq(String(session.replay_transcript["final_state_hash"]),
		StateHash.of(session.state), "the result remains reducer-backed")
	await _dispose(viewport)


func test_large_cards_board_aim_and_scene_opt_out() -> void:
	var large: Dictionary = await _mount_group(Vector2i(1280, 720))
	var large_viewport: SubViewport = large["viewport"]
	var session: RtBattleSession = large["session"]
	var board: RtBoardView = session.board_view
	var canvas: RtBoardCanvas = board.canvas
	var orders: RtPartyOrders = session.party_orders
	assert_false(bool(session.get("_compact")))
	assert_true(board.is_visible_in_tree())
	assert_true(session.prepared_queue.is_visible_in_tree())
	assert_true(orders.is_visible_in_tree())
	assert_true(board.get_global_rect().end.x <= orders.get_global_rect().position.x + 1.0,
		"the full-layout Orders form occupies a separate input column")
	assert_false(canvas.order_actor_selection_enabled,
		"full-layout Orders uses its dropdown rather than board actor clicks")
	assert_true(canvas.combat_target_selection_enabled,
		"the C02 action board is aimable beside Cards at 1280")
	var before_hash := StateHash.of(session.state)
	var before_tick := int(session.state["combat_tick"])
	_click_actor(large_viewport, canvas, "netter")
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), "netter")
	assert_eq(StateHash.of(session.state), before_hash)
	assert_eq(int(session.state["combat_tick"]), before_tick)
	var order_picker := orders.get_node("%OrderPicker") as OptionButton
	order_picker.select(2)
	order_picker.item_selected.emit(2)
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), "netter",
		"choosing a companion order in its own form does not replace hero aim")
	assert_eq(StateHash.of(session.state), before_hash)
	await _dispose(large_viewport)

	var opt_out: Dictionary = await _mount_group(Vector2i(640, 360), false)
	var small_viewport: SubViewport = opt_out["viewport"]
	var old_scene: RtBattleSession = opt_out["session"]
	(old_scene.get_node("%CompactCards") as Button).pressed.emit()
	await get_tree().process_frame
	assert_false(old_scene.board_view.is_visible_in_tree(),
		"scenes without the C02 Cards opt-in keep their old panel layout")
	assert_true(old_scene.prepared_queue.is_visible_in_tree())
	assert_false(old_scene.board_view.canvas.combat_target_selection_enabled)
	old_scene.group_cards_spatial_preview = true
	old_scene.group_board_target_pick_preview = false
	old_scene.call("_refresh")
	assert_true(old_scene.board_view.is_visible_in_tree())
	assert_false(old_scene.board_view.canvas.combat_target_selection_enabled,
		"a visible board remains read-only without the combat picker opt-in")
	await _dispose(small_viewport)


func test_cards_picker_closes_for_pause_draft_and_terminal() -> void:
	var paused_mount: Dictionary = await _mount_group(Vector2i(640, 360))
	var paused_viewport: SubViewport = paused_mount["viewport"]
	var paused_session: RtBattleSession = paused_mount["session"]
	(paused_session.get_node("%CompactCards") as Button).pressed.emit()
	await get_tree().process_frame
	assert_true(paused_session.board_view.canvas.combat_target_selection_enabled)
	paused_session.call("_toggle_pause")
	assert_true(paused_session.paused)
	assert_false(paused_session.board_view.canvas.combat_target_selection_enabled)
	assert_false(paused_session.prepared_queue.is_visible_in_tree())
	await _dispose(paused_viewport)

	var draft_mount: Dictionary = await _mount_group(Vector2i(640, 360))
	var draft_viewport: SubViewport = draft_mount["viewport"]
	var draft_session: RtBattleSession = draft_mount["session"]
	await _tap_action(draft_session, "rt09_mode")
	await _tap_action(draft_session, "rt09_mode")
	(draft_session.get_node("%CompactCards") as Button).pressed.emit()
	while String(draft_session.state.get("phase", "")) == "action" \
			and int(draft_session.state.get("combat_tick", 0)) < 620 \
			and String(draft_session.state.get("terminal_result", "")).is_empty():
		draft_session.call("_advance_tick")
	assert_eq(String(draft_session.state.get("phase", "")), "draft")
	assert_true(draft_session.board_view.is_visible_in_tree())
	assert_true(draft_session.draft_panel.is_visible_in_tree())
	assert_false(draft_session.prepared_queue.is_visible_in_tree())
	assert_false((draft_session.get_node("%GroupDecisionContext") as Control).is_visible_in_tree(),
		"periodic draft owns the compact side column")
	assert_false(draft_session.board_view.canvas.combat_target_selection_enabled,
		"draft selections own input, even after Cards was open")
	await _dispose(draft_viewport)

	var terminal_mount: Dictionary = await _mount_group(Vector2i(640, 360))
	var terminal_viewport: SubViewport = terminal_mount["viewport"]
	var terminal_session: RtBattleSession = terminal_mount["session"]
	(terminal_session.get_node("%CompactCards") as Button).pressed.emit()
	for _step in range(MAX_TERMINAL_STEPS):
		if bool(terminal_session.call("_is_terminal_drained", terminal_session.state)):
			break
		terminal_session.call("_advance_tick")
	assert_true(bool(terminal_session.call("_is_terminal_drained", terminal_session.state)))
	assert_true(terminal_session.board_view.is_visible_in_tree())
	assert_false(terminal_session.prepared_queue.is_visible_in_tree())
	assert_false((terminal_session.get_node("%GroupDecisionContext") as Control).is_visible_in_tree(),
		"a drained result restores the full board without stale decision context")
	assert_false(terminal_session.board_view.canvas.combat_target_selection_enabled)
	await _dispose(terminal_viewport)


func test_mixed_objective_progress_uses_only_view_state() -> void:
	# Project the upcoming schema-11 objective into the existing C02 view. The
	# kernel/content test owns proof that live ticks actually produce this value.
	var compact: Dictionary = await _mount_group(Vector2i(640, 360))
	var compact_viewport: SubViewport = compact["viewport"]
	var session: RtBattleSession = compact["session"]
	(session.get_node("%CompactCards") as Button).pressed.emit()
	var projected: Dictionary = session.state.duplicate(true)
	projected["objective"] = "defeat_or_escape"
	projected["actors"]["hero"]["escape_progress"] = 37
	projected["actors"]["companion"]["escape_progress"] = 12
	session.state = projected
	session.call("_refresh")
	await get_tree().process_frame
	var context := session.get_node("%GroupDecisionContext") as VBoxContainer
	var exit_label := session.get_node("%GroupExit") as Label
	assert_true(context.is_visible_in_tree())
	assert_true(exit_label.text.contains("主37/90"))
	assert_true(exit_label.text.contains("伴12/90"))
	assert_true(session.compact_info.text.begins_with("▶ "),
		"the next-card cue remains visible while the exit hold advances")
	assert_true(_inside(session.get_node("Margin/Layout/MainRow/ActorScroll"), exit_label),
		"both exit counters fit beside the board without scrolling")
	assert_true(session.board_view.is_visible_in_tree())
	assert_true(session.prepared_queue.is_visible_in_tree())
	assert_false(session.board_view.canvas.group_next_card_text.is_empty(),
		"the action-board NEXT plaque still names the prepared card")
	projected["actors"]["hero"]["escape_progress"] = 0
	session.call("_refresh")
	assert_true(exit_label.text.contains("主0/90") and exit_label.text.contains("伴12/90"),
		"an ally still holding the exit keeps party progress visible")
	await _dispose(compact_viewport)

	var large: Dictionary = await _mount_group(Vector2i(1280, 720))
	var large_viewport: SubViewport = large["viewport"]
	var large_session: RtBattleSession = large["session"]
	var large_projection: Dictionary = large_session.state.duplicate(true)
	large_projection["objective"] = "defeat_or_escape"
	large_projection["actors"]["hero"]["escape_progress"] = 37
	large_projection["actors"]["companion"]["escape_progress"] = 12
	large_session.state = large_projection
	large_session.call("_refresh")
	assert_true(large_session.objective_label.text.contains("DEFEAT OR PARTY ESCAPE"))
	assert_true(large_session.objective_label.text.contains("HERO 37/90"))
	assert_true(large_session.objective_label.text.contains("ALLY 12/90"))
	await _dispose(large_viewport)


func _mount_group(size: Vector2i, cards_opt_in := true) -> Dictionary:
	var viewport := SubViewport.new()
	viewport.size = size
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = GROUP_SCENE.instantiate() as RtBattleSession
	session.set("compact_paused_party_orders", false)
	session.group_cards_spatial_preview = cards_opt_in
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	await get_tree().process_frame
	session.set_physics_process(false)
	return {"viewport": viewport, "session": session}


func _queue_play_button(queue: RtPreparedQueue) -> Button:
	var cards := queue.get("_cards") as VBoxContainer
	if cards == null or cards.get_child_count() == 0:
		return null
	var row := cards.get_child(0) as HBoxContainer
	if row == null or row.get_child_count() < 2:
		return null
	return row.get_child(1) as Button


func _click_actor(viewport: SubViewport, canvas: RtBoardCanvas, actor_id: String) -> void:
	_click_point(viewport, canvas.get_global_rect().position \
		+ canvas.order_actor_center_local(actor_id))


func _click_control(viewport: SubViewport, control: Control) -> void:
	_click_point(viewport, control.get_global_rect().get_center())


func _click_point(viewport: SubViewport, position: Vector2) -> void:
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


func _tap_action(session: RtBattleSession, action: String) -> void:
	Input.action_press(action)
	session.call("_advance_tick")
	Input.action_release(action)
	await get_tree().process_frame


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
