extends GutTest
## The C02 compact draft keeps the actual 8x7 battle position beside five offers.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const DRAFT_DEADLINE_TICK := 620


func test_periodic_group_draft_keeps_board_and_five_offers_visible() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = GROUP_SCENE.instantiate() as RtBattleSession
	# Explicit steps make the first periodic draft reproducible without a frame clock.
	session.process_mode = Node.PROCESS_MODE_DISABLED
	session.set_process(false)
	session.set_physics_process(false)
	viewport.add_child(session)
	await get_tree().process_frame
	await get_tree().process_frame

	assert_true(bool(session.get("group_draft_spatial_preview")),
		"only the C02 launcher route opts into the compact spatial draft")
	var state: Dictionary = session.state
	assert_eq(String(state.get("phase", "")), "action")
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "auto")
	# C02 starts on auto. Assist lets the same actor act while leaving its next
	# offer for player choice; no fixture state or deck order is substituted.
	await _tap_action(session, "rt09_mode")
	await _tap_action(session, "rt09_mode")
	state = session.state
	assert_eq(String(state["actors"]["hero"]["control_mode"]), "assist")
	while String(state.get("phase", "")) == "action" \
			and String(state.get("terminal_result", "")).is_empty() \
			and int(state.get("combat_tick", 0)) < DRAFT_DEADLINE_TICK:
		session.call("_advance_tick")
		state = session.state
	assert_eq(String(state.get("phase", "")), "draft",
		"the real 2v3 session should reach its periodic offer before terminal; tick=%d result=%s"
		% [int(state.get("combat_tick", -1)), String(state.get("terminal_result", ""))])
	if String(state.get("phase", "")) != "draft":
		await _dispose(viewport)
		return
	assert_eq(int(state["combat_tick"]), 600)
	assert_true(state["draft_pending_actors"].has("hero"))
	await get_tree().process_frame
	await get_tree().process_frame

	var board: RtBoardView = session.board_view
	var draft: RtDraftPanel = session.draft_panel
	var scroll := session.get_node("Margin/Layout/MainRow/ActorScroll") as ScrollContainer
	var confirm := draft.get("_confirm") as Button
	assert_true(board.is_visible_in_tree(), "the 8x7 board remains visible while choosing")
	assert_true(draft.is_visible_in_tree(), "the five offers are open beside the board")
	assert_eq(board.canvas.board_width, 8)
	assert_eq(board.canvas.board_height, 7)
	assert_eq(board.canvas.actor_facts.size(), 5)
	assert_eq(board.canvas.terrain_rows[0], ".......E", "the exit stays on the board")
	assert_true(board.size.x >= 270.0, "actor cells need a readable board column")
	assert_true(board.get_global_rect().end.x <= scroll.get_global_rect().position.x + 1.0,
		"board and offers occupy separate columns")
	assert_eq(draft.candidate_instances.size(), 5,
		"the live periodic draw retains all five authored offers")
	assert_not_null(confirm)
	if confirm == null:
		await _dispose(viewport)
		return
	assert_false(confirm.disabled)
	assert_true(_inside(scroll, confirm), "Confirm fits without scrolling")
	assert_false(scroll.get_h_scroll_bar().visible, "offers must not need horizontal scrolling")
	assert_false(scroll.get_v_scroll_bar().visible, "the fifth offer and Confirm must fit")
	for offer_value in draft.candidate_instances:
		var offer := String(offer_value)
		var toggle := draft.candidate_control(offer, "toggle") as CheckButton
		assert_not_null(toggle, "each drawn card has a selectable control")
		if toggle != null:
			assert_true(toggle.is_visible_in_tree())
			assert_true(_inside(scroll, toggle), "offer %s is fully visible" % offer)

	var frozen := state.duplicate(true)
	var frozen_hash := StateHash.of(state)
	var already_prepared: Array = state["actors"]["hero"]["deck_state"]["prepared"].duplicate()
	var selection_count := mini(3 - already_prepared.size(), draft.candidate_instances.size())
	assert_true(selection_count >= 2,
		"the live draft needs two open preparation slots to exercise ordering")
	if selection_count < 2:
		await _dispose(viewport)
		return
	var selected: Array[String] = []
	for index in range(selection_count):
		var offer := String(draft.candidate_instances[index])
		var toggle := draft.candidate_control(offer, "toggle") as CheckButton
		assert_not_null(toggle)
		if toggle == null:
			await _dispose(viewport)
			return
		toggle.set_pressed_no_signal(true)
		toggle.toggled.emit(true)
		selected.append(offer)
		await get_tree().process_frame
	assert_eq(draft.selected_instances, selected)
	assert_eq(StateHash.of(session.state), frozen_hash,
		"selecting offers is a local proposal until Confirm")
	assert_eq(session.state, frozen, "the view cannot alter uncommitted battle facts")

	var up := draft.candidate_control(selected[1], "up") as Button
	assert_not_null(up)
	if up == null:
		await _dispose(viewport)
		return
	assert_false(up.disabled)
	var first_offer := selected[0]
	var second_offer := selected[1]
	up.pressed.emit()
	await get_tree().process_frame
	selected[0] = second_offer
	selected[1] = first_offer
	assert_eq(draft.selected_instances, selected)
	assert_eq(StateHash.of(session.state), frozen_hash,
		"reordering remains local until Confirm")

	confirm.pressed.emit()
	state = session.state
	assert_eq(String(state.get("phase", "")), "action")
	assert_false(state["draft_pending_actors"].has("hero"))
	assert_ne(StateHash.of(state), frozen_hash,
		"Confirm submits the ordered draft to the owning reducer")
	var expected_prepared := already_prepared.duplicate()
	expected_prepared.append_array(selected)
	assert_eq(state["actors"]["hero"]["deck_state"]["prepared"], expected_prepared,
		"the committed queue preserves the player's revised card order")
	await _dispose(viewport)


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
