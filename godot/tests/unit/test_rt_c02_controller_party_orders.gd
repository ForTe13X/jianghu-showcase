extends GutTest
## The launcher C02 scene exposes Party Orders through its generic controller path.
## Explicit legacy live-Orders coverage; the paused-sheet default has its own suite.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const MAX_TERMINAL_TICK := 2600
const CONTROLLER_ACTIONS := [
	"ui_accept", "ui_cancel", "rt08_up", "rt08_down", "rt09_mode", "rt08_pause",
]


func test_compact_orders_hands_controller_focus_to_companion_picker() -> void:
	var incoming_events := _controller_events()
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = GROUP_SCENE.instantiate() as RtBattleSession
	session.set("compact_paused_party_orders", false)
	# Leave viewport GUI input live while the scene clock is driven explicitly below.
	viewport.add_child(session)
	# Mount first: Godot enables overridden frame callbacks before _ready.
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_false(session.is_physics_processing(), "focus checks hold the scene clock")

	assert_true(bool(session.get("gamepad_input_enabled")),
		"the launcher group route opts into the shared controller bindings")
	assert_false(bool(session.get("causeway_gamepad_input_preview")),
		"the generic input path does not select Causeway-only presentation")
	assert_eq(String((session.get("state") as Dictionary).get("phase", "")), "action")
	assert_true(_has_button("ui_accept", JOY_BUTTON_A))
	assert_true(_has_button("rt08_down", JOY_BUTTON_DPAD_DOWN))

	var orders_button := session.get_node("%CompactOrders") as Button
	var party_orders := session.get_node("%PartyOrders") as Control
	var companion_picker := party_orders.get_node("%CompanionPicker") as OptionButton
	var order_picker := party_orders.get_node("%OrderPicker") as OptionButton
	var issue_button := party_orders.get_node("%IssueButton") as Button
	var board := session.board_view
	var scroll := session.get_node("Margin/Layout/MainRow/ActorScroll") as ScrollContainer
	var opening_hash := StateHash.of(session.state)
	assert_true(session.group_orders_spatial_preview, "C02 opts into the compact Orders board")
	assert_true(orders_button.is_visible_in_tree(),
		"the compact command row is present at the 640x360 layout")
	assert_false(party_orders.visible, "the board is the opening compact panel")
	orders_button.grab_focus()
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), orders_button)
	orders_button.pressed.emit()
	await get_tree().process_frame
	assert_true(party_orders.is_visible_in_tree(), "pressing Orders opens the live panel")
	assert_true(board.is_visible_in_tree(), "the live board remains beside the Orders form")
	assert_eq(board.canvas.board_width, 8)
	assert_eq(board.canvas.board_height, 7)
	assert_eq(board.canvas.actor_facts.size(), 5)
	assert_eq(board.canvas.terrain_rows[0], ".......E", "the exit remains visible")
	assert_true(board.size.x >= 270.0, "the grid retains a readable column")
	assert_true(board.get_global_rect().end.x <= scroll.get_global_rect().position.x + 1.0,
		"board and Orders occupy separate columns")
	assert_true(_inside(scroll, issue_button), "Issue fits beside the board without scrolling")
	assert_false(scroll.get_h_scroll_bar().visible)
	assert_false(scroll.get_v_scroll_bar().visible)
	assert_eq(StateHash.of(session.state), opening_hash,
		"opening Orders does not mutate canonical battle state")
	assert_gt(companion_picker.item_count, 0, "the real scenario exposes a companion")
	assert_eq(viewport.gui_get_focus_owner(), companion_picker,
		"the open panel receives focus without a mouse click")

	var down := InputEventJoypadButton.new()
	down.device = 0
	down.button_index = JOY_BUTTON_DPAD_DOWN
	down.pressed = true
	viewport.push_input(down, true)
	await get_tree().process_frame
	down.pressed = false
	viewport.push_input(down, true)
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), order_picker,
		"the D-pad can continue from companion to the order choice")
	var before_tick := int(session.state["combat_tick"])
	session.call("_advance_tick")
	await get_tree().process_frame
	assert_eq(int(session.state["combat_tick"]), before_tick + 1,
		"the battle continues while Orders is open")
	assert_eq(board.canvas.combat_tick, int(session.state["combat_tick"]),
		"the board projects the newly committed tick")
	assert_true(party_orders.is_visible_in_tree())
	assert_true(board.is_visible_in_tree())
	var state: Dictionary = session.state
	while String(state.get("terminal_result", "")).is_empty() \
			and int(state.get("combat_tick", 0)) < MAX_TERMINAL_TICK:
		session.call("_advance_tick")
		state = session.state
	assert_false(String(state.get("terminal_result", "")).is_empty(),
		"the actual C02 battle reaches a terminal result with Orders selected")
	if not String(state.get("terminal_result", "")).is_empty():
		while not bool(session.call("_is_terminal_drained", state)) \
				and int(state.get("combat_tick", 0)) < MAX_TERMINAL_TICK + 50:
			session.call("_advance_tick")
			state = session.state
		await get_tree().process_frame
		assert_true(bool(session.call("_is_terminal_drained", state)))
		assert_eq(String(state.get("phase", "")), "action",
			"terminal_result can be set while the canonical phase remains action")
		assert_true(board.is_visible_in_tree(),
			"the terminal result restores the board even when Orders was selected")
		assert_false(party_orders.is_visible_in_tree(),
			"the live order form closes after the result")
		assert_false(board.canvas.order_actor_selection_enabled,
			"terminal fallback disables actor picking and its proposal cue")
		assert_eq(board.canvas.order_actor_preview_id, "")
		assert_false(scroll.is_visible_in_tree(),
			"the empty compact side column does not replace the terminal board")
		assert_eq(board.canvas.combat_tick, int(state.get("combat_tick", -1)))

	viewport.queue_free()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(_controller_events(), incoming_events,
		"removing the group scene restores the incoming controller action map")


func test_c02_orders_board_click_only_proposes_free_cell_until_issue() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = GROUP_SCENE.instantiate() as RtBattleSession
	session.set("compact_paused_party_orders", false)
	viewport.add_child(session)
	# Freeze after ready and before yielding; the authored auto hero must stay put.
	session.set_process(false)
	session.set_physics_process(false)
	var opening_hash := StateHash.of(session.state)
	assert_eq(Vector2i(int(session.state["actors"]["hero"]["cell_x"]),
		int(session.state["actors"]["hero"]["cell_y"])), Vector2i(1, 3),
		"the source C02 hero starts at the occupied-cell test location")
	assert_eq(RtGridRules.occupant_at(session.state["occupancy"], [1, 3]), "hero")
	for frame_index in range(2):
		await get_tree().process_frame
		assert_false(session.is_processing(), "layout frame %d stays frozen" % (frame_index + 1))
		assert_false(session.is_physics_processing(),
			"layout frame %d cannot advance combat" % (frame_index + 1))
		assert_eq(StateHash.of(session.state), opening_hash,
			"layout frame %d preserves the entire opening state" % (frame_index + 1))
		assert_eq(Vector2i(int(session.state["actors"]["hero"]["cell_x"]),
			int(session.state["actors"]["hero"]["cell_y"])), Vector2i(1, 3))
		assert_eq(RtGridRules.occupant_at(session.state["occupancy"], [1, 3]), "hero",
			"layout frame %d preserves the hero's opening occupancy" % (frame_index + 1))
	var orders_button := session.get_node("%CompactOrders") as Button
	var orders := session.get_node("%PartyOrders") as RtPartyOrders
	var order_picker := orders.get_node("%OrderPicker") as OptionButton
	var issue_button := orders.get_node("%IssueButton") as Button
	var cell_x := orders.get_node("%CellX") as SpinBox
	var cell_y := orders.get_node("%CellY") as SpinBox
	var hint := orders.get_node("%CellHint") as Label
	var canvas := session.board_view.canvas
	var scroll := session.get_node("Margin/Layout/MainRow/ActorScroll") as ScrollContainer
	orders_button.pressed.emit()
	await get_tree().process_frame
	assert_false(canvas.order_cell_selection_enabled,
		"Follow does not enable cell picking")
	assert_true(canvas.order_actor_selection_enabled,
		"Follow enables actor picking in the C02 Orders panel")
	order_picker.select(4)
	order_picker.item_selected.emit(4)
	await get_tree().process_frame
	assert_true(canvas.order_cell_selection_enabled,
		"Withdraw enables local cell picking only while Orders is open")
	assert_true(_inside(scroll, issue_button), "Withdraw and its cell hint fit without scrolling")
	assert_false(scroll.get_v_scroll_bar().visible)
	assert_false(scroll.get_h_scroll_bar().visible)
	assert_eq(canvas.order_cell_at_local_point(Vector2(0, 0)), Vector2i(-1, -1),
		"the decorative border does not become a playable cell")
	_click_order_cell(viewport, canvas, Vector2i(0, 5))
	await get_tree().process_frame
	assert_eq(Vector2i(int(cell_x.value), int(cell_y.value)), Vector2i(0, 5))
	assert_eq(canvas.order_cell_preview, Vector2i(0, 5))
	assert_true(hint.text.contains("ISSUE TO APPLY"))
	assert_eq(StateHash.of(session.state), opening_hash,
		"clicking the live board changes only the order proposal")
	_click_order_cell(viewport, canvas, Vector2i(2, 1))
	await get_tree().process_frame
	assert_eq(Vector2i(int(cell_x.value), int(cell_y.value)), Vector2i(0, 5),
		"wall clicks cannot replace the proposed destination")
	assert_true(hint.text.contains("CHOOSE OPEN GROUND"))
	_click_order_cell(viewport, canvas, Vector2i(1, 3))
	await get_tree().process_frame
	assert_eq(Vector2i(int(cell_x.value), int(cell_y.value)), Vector2i(0, 5),
		"a different actor's occupied cell cannot be proposed")
	assert_true(hint.text.contains("CELL OCCUPIED"))
	assert_eq(StateHash.of(session.state), opening_hash)
	issue_button.pressed.emit()
	await get_tree().process_frame
	var companion: Dictionary = session.state["actors"]["companion"]
	assert_eq(String(companion["party_order_kind"]), "withdraw")
	assert_eq(int(companion["party_order_cell_x"]), 0)
	assert_eq(int(companion["party_order_cell_y"]), 5)
	assert_true(hint.text.contains("ORDER ISSUED"),
		"accepted reducer event replaces the proposal cue")
	assert_ne(StateHash.of(session.state), opening_hash,
		"only Issue sends the proposal through the battle reducer")
	session.group_orders_spatial_preview = false
	session.call("_refresh")
	await get_tree().process_frame
	assert_false(canvas.order_cell_selection_enabled)
	assert_false(canvas.order_actor_selection_enabled)
	assert_true(hint.text.contains("SET CELL X/Y"),
		"shared Orders form does not promise board picking in scenes without the opt-in")
	session.group_orders_spatial_preview = true
	session.call("_refresh")
	(session.get_node("%CompactBoard") as Button).pressed.emit()
	await get_tree().process_frame
	assert_false(canvas.order_cell_selection_enabled,
		"closing Orders disables board picking and its local highlight")
	assert_false(canvas.order_actor_selection_enabled)
	assert_true(canvas.combat_target_selection_enabled,
		"the C02 action board restores the separate hero target picker")
	assert_eq(canvas.mouse_filter, Control.MOUSE_FILTER_STOP)
	# A detached projection of an ineligible companion must not leave a stale
	# picker active. The canonical battle state stays under reducer ownership.
	orders_button.pressed.emit()
	var before_projection_hash := StateHash.of(session.state)
	var presented_actors: Dictionary = session.state["actors"].duplicate(true)
	presented_actors["companion"]["is_downed"] = true
	orders.present_actors(presented_actors, "hero")
	var hero: Dictionary = session.state["actors"]["hero"]
	session.call("_apply_compact_layout", hero, hero["deck_state"], "action")
	await get_tree().process_frame
	assert_false(orders.is_visible_in_tree())
	assert_true(session.board_view.is_visible_in_tree())
	assert_false(canvas.order_cell_selection_enabled)
	assert_false(canvas.order_actor_selection_enabled)
	assert_eq(StateHash.of(session.state), before_projection_hash)
	viewport.queue_free()
	await get_tree().process_frame
	await get_tree().process_frame


func test_c02_orders_actor_click_proposes_target_until_issue() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var session: RtBattleSession = GROUP_SCENE.instantiate() as RtBattleSession
	session.set("compact_paused_party_orders", false)
	viewport.add_child(session)
	# Mount first so ready cannot re-enable the scene clock after this freeze.
	session.set_process(false)
	session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame
	var orders_button := session.get_node("%CompactOrders") as Button
	var orders := session.get_node("%PartyOrders") as RtPartyOrders
	var order_picker := orders.get_node("%OrderPicker") as OptionButton
	var target_picker := orders.get_node("%TargetPicker") as OptionButton
	var target_hint := orders.get_node("%TargetHint") as Label
	var issue_button := orders.get_node("%IssueButton") as Button
	var canvas := session.board_view.canvas
	var scroll := session.get_node("Margin/Layout/MainRow/ActorScroll") as ScrollContainer
	var opening_hash := StateHash.of(session.state)
	orders_button.pressed.emit()
	order_picker.select(2)
	order_picker.item_selected.emit(2)
	await get_tree().process_frame
	assert_true(orders.is_visible_in_tree())
	assert_true(session.board_view.is_visible_in_tree())
	assert_false(canvas.order_cell_selection_enabled)
	assert_true(canvas.order_actor_selection_enabled)
	assert_true(_inside(scroll, issue_button),
		"Focus, target hint and Issue fit beside the live board")
	assert_false(scroll.get_v_scroll_bar().visible)
	assert_false(scroll.get_h_scroll_bar().visible)
	assert_true(target_picker.item_count >= 2, "Focus has multiple visible enemies")
	var default_target := orders.selected_target_id()
	var alternate_index := 1 if target_picker.selected == 0 else 0
	var alternate_target := String(target_picker.get_item_metadata(alternate_index))
	assert_ne(alternate_target, default_target)
	assert_eq(canvas.order_actor_preview_id, default_target,
		"the violet proposal cue follows the form's current target")
	assert_eq(canvas.order_actor_at_local_point(canvas.order_actor_center_local(alternate_target)),
		alternate_target, "the actor hit map follows the rendered token")
	assert_eq(canvas.order_actor_at_local_point(Vector2(0, 0)), "",
		"decorative board gutters are not actor targets")
	_click_order_actor(viewport, canvas, alternate_target)
	await get_tree().process_frame
	assert_eq(orders.selected_target_id(), alternate_target)
	assert_eq(canvas.order_actor_preview_id, alternate_target)
	assert_true(target_hint.text.contains("ISSUE TO APPLY"))
	assert_eq(StateHash.of(session.state), opening_hash,
		"board actor selection changes only the local proposal")
	_click_order_actor(viewport, canvas, "hero")
	await get_tree().process_frame
	assert_eq(orders.selected_target_id(), alternate_target,
		"an ally click cannot replace Focus's enemy target")
	assert_true(target_hint.text.contains("WRONG SIDE"))
	assert_eq(StateHash.of(session.state), opening_hash)
	target_picker.select(1 if target_picker.selected == 0 else 0)
	target_picker.item_selected.emit(target_picker.selected)
	await get_tree().process_frame
	assert_eq(canvas.order_actor_preview_id, orders.selected_target_id(),
		"the existing dropdown path updates the same board cue")
	_click_order_actor(viewport, canvas, alternate_target)
	await get_tree().process_frame
	issue_button.pressed.emit()
	await get_tree().process_frame
	var companion: Dictionary = session.state["actors"]["companion"]
	assert_eq(String(companion["party_order_kind"]), "focus_target")
	assert_eq(String(companion["party_order_target_id"]), alternate_target)
	assert_true(target_hint.text.contains("ORDER ISSUED"),
		"a matching reducer event replaces the pending target cue")
	assert_ne(StateHash.of(session.state), opening_hash,
		"Issue alone submits the target order to the reducer")
	for order_index in [3, 0]:
		var before_proposal_hash := StateHash.of(session.state)
		order_picker.select(order_index)
		order_picker.item_selected.emit(order_index)
		await get_tree().process_frame
		assert_true(canvas.order_actor_selection_enabled)
		assert_eq(canvas.order_actor_at_local_point(canvas.order_actor_center_local("hero")),
			"hero", "the player actor is a visible ally target")
		_click_order_actor(viewport, canvas, "hero")
		await get_tree().process_frame
		assert_eq(orders.selected_target_id(), "hero")
		assert_eq(canvas.order_actor_preview_id, "hero")
		assert_eq(StateHash.of(session.state), before_proposal_hash)
		issue_button.pressed.emit()
		await get_tree().process_frame
		companion = session.state["actors"]["companion"]
		assert_eq(String(companion["party_order_kind"]),
			"protect_unit" if order_index == 3 else "follow")
		assert_eq(String(companion["party_order_target_id"]), "hero")
		assert_true(target_hint.text.contains("ORDER ISSUED"))
	# A detached presentation projection removes the only Follow ally. It must
	# clear the selected target and cue without changing the reducer-owned state.
	var before_projection_hash := StateHash.of(session.state)
	var hero_point := canvas.order_actor_center_local("hero")
	var projected_state: Dictionary = session.state.duplicate(true)
	projected_state["actors"]["hero"]["is_downed"] = true
	session.board_view.present_battle(projected_state)
	orders.present_actors(projected_state["actors"], "hero")
	await get_tree().process_frame
	assert_eq(target_picker.item_count, 0)
	assert_eq(orders.selected_target_id(), "")
	assert_eq(canvas.order_actor_preview_id, "")
	assert_eq(canvas.order_actor_at_local_point(hero_point), "",
		"downed actor art is not a clickable target")
	assert_true(target_hint.text.contains("NO TARGET"))
	assert_true(issue_button.disabled)
	assert_eq(StateHash.of(session.state), before_projection_hash)
	order_picker.select(1)
	order_picker.item_selected.emit(1)
	order_picker.select(0)
	order_picker.item_selected.emit(0)
	await get_tree().process_frame
	assert_true(target_hint.text.contains("NO TARGET"),
		"returning to a target order cannot revive a stale proposal cue")
	assert_true(issue_button.disabled)
	assert_eq(canvas.order_actor_preview_id, "")
	session.call("_refresh")
	await get_tree().process_frame
	assert_false(issue_button.disabled)
	assert_eq(orders.selected_target_id(), "hero")
	session.group_orders_spatial_preview = false
	session.call("_refresh")
	await get_tree().process_frame
	assert_false(canvas.order_actor_selection_enabled,
		"scenes without the C02 opt-in do not accept board actor clicks")
	assert_true(target_hint.text.contains("SELECT TARGET"))
	session.group_orders_spatial_preview = true
	session.call("_refresh")
	(session.get_node("%CompactBoard") as Button).pressed.emit()
	await get_tree().process_frame
	assert_false(canvas.order_actor_selection_enabled,
		"closing Orders clears the local actor proposal cue")
	assert_eq(canvas.order_actor_preview_id, "")
	assert_true(canvas.combat_target_selection_enabled,
		"the C02 action board restores the separate hero target picker")
	assert_eq(canvas.mouse_filter, Control.MOUSE_FILTER_STOP)
	viewport.queue_free()
	await get_tree().process_frame
	await get_tree().process_frame


func _click_order_cell(viewport: SubViewport, canvas: RtBoardCanvas, cell: Vector2i) -> void:
	var position := canvas.get_global_rect().position + canvas.order_cell_center_local(cell)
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


func _click_order_actor(viewport: SubViewport, canvas: RtBoardCanvas, actor_id: String) -> void:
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


func _has_button(action_name: String, button_index: int) -> bool:
	if not InputMap.has_action(action_name):
		return false
	var event := InputEventJoypadButton.new()
	event.device = -1
	event.button_index = button_index as JoyButton
	return InputMap.action_has_event(action_name, event)


func _inside(container: Control, item: Control) -> bool:
	var bounds := container.get_global_rect()
	var item_bounds := item.get_global_rect()
	return item_bounds.position.x >= bounds.position.x - 0.5 \
		and item_bounds.position.y >= bounds.position.y - 0.5 \
		and item_bounds.end.x <= bounds.end.x + 0.5 \
		and item_bounds.end.y <= bounds.end.y + 0.5


func _controller_events() -> Dictionary:
	var snapshot := {}
	for action_name in CONTROLLER_ACTIONS:
		var events: Array[String] = []
		if InputMap.has_action(action_name):
			for event in InputMap.action_get_events(action_name):
				if event is InputEventJoypadButton:
					var button := event as InputEventJoypadButton
					events.append("button:%d:%d" % [button.device, button.button_index])
				elif event is InputEventJoypadMotion:
					var motion := event as InputEventJoypadMotion
					events.append("axis:%d:%d:%s" % [motion.device, motion.axis,
						str(motion.axis_value)])
		events.sort()
		snapshot[action_name] = events
	return snapshot
