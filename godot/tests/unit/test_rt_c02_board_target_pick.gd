extends GutTest
## C02 board clicks select the hero's local attack target without issuing a command.
## Explicit legacy live-Orders coverage; the paused-sheet default has its own suite.

const GROUP_SCENE := preload("res://game/battle/group_trial_c02.tscn")
const MAX_TERMINAL_STEPS := 3200


func test_action_board_mouse_target_is_local_until_a_manual_attack() -> void:
	var mounted: Dictionary = await _mount_group()
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var canvas: RtBoardCanvas = session.board_view.canvas
	assert_true(session.group_board_target_pick_preview)
	assert_eq(String(session.state.get("phase", "")), "action")
	assert_true(session.board_view.is_visible_in_tree())
	assert_true(canvas.combat_target_selection_enabled)
	assert_eq(canvas.mouse_filter, Control.MOUSE_FILTER_STOP)
	assert_true(canvas.group_readout_active)
	var first_target := String(session.get("_target_id"))
	var clicked_target := "netter" if first_target != "netter" else "archer"
	var before_click_hash := StateHash.of(session.state)
	var before_click_tick := int(session.state["combat_tick"])
	assert_true(canvas.order_actor_center_local(clicked_target).x >= 0.0,
		"the target's rendered token has a valid local hit point")
	_click_actor(viewport, canvas, clicked_target)
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), clicked_target)
	assert_eq(canvas.selected_target_id, clicked_target,
		"the gold attack-target cue follows the clicked enemy")
	var target: Dictionary = session.state["actors"][clicked_target]
	var target_name := String(session.actor_display_names.get(clicked_target, clicked_target))
	assert_eq(canvas.group_target_text, "%s  %d HP" % [
		target_name, int(target["stats"]["hp"])],
		"the tactical readout names the same target")
	assert_eq(StateHash.of(session.state), before_click_hash,
		"choosing an attack target is local presentation state")
	assert_eq(int(session.state["combat_tick"]), before_click_tick)

	_click_actor(viewport, canvas, "companion")
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), clicked_target,
		"an ally cannot replace the hero's enemy target")
	_click_local(viewport, canvas, Vector2(0, 0))
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), clicked_target,
		"decorative board gutters are not attack targets")
	assert_eq(StateHash.of(session.state), before_click_hash)

	var downed_id := "archer" if clicked_target != "archer" else "blade"
	var downed_point := canvas.order_actor_center_local(downed_id)
	var projected_state: Dictionary = session.state.duplicate(true)
	projected_state["actors"][downed_id]["is_downed"] = true
	session.board_view.present_battle(projected_state, clicked_target, {}, [],
		session.actor_display_names, "hero")
	_click_local(viewport, canvas, downed_point)
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), clicked_target,
		"a downed token cannot replace the selected enemy")
	assert_eq(StateHash.of(session.state), before_click_hash,
		"the downed view projection must not mutate canonical battle state")
	session.call("_refresh")
	await _tap_action(session, "rt08_target_next")
	assert_ne(String(session.get("_target_id")), clicked_target,
		"the existing keyboard and controller target action still cycles enemies")
	assert_eq(canvas.selected_target_id, String(session.get("_target_id")))
	_click_actor(viewport, canvas, clicked_target)
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), clicked_target,
		"board click and action cycling update the same local aim")

	await _tap_action(session, "rt09_mode")
	assert_eq(String(session.state["actors"]["hero"]["control_mode"]), "manual")
	var before_attack_tick := int(session.state["combat_tick"])
	await _tap_action(session, "rt08_attack")
	var steps: Array = session.replay_transcript["steps"]
	assert_gt(steps.size(), 0)
	var last_step: Dictionary = steps.back()
	var commands: Array = last_step["commands"]
	assert_eq(commands.size(), 1,
		"registered manual attack input reaches one recorded reducer step")
	if commands.size() == 1:
		var command: Dictionary = commands[0]
		assert_eq(String(command["actor_id"]), "hero")
		assert_eq(String(command["kind"]), "basic_attack")
		assert_eq(String(command["payload"]["target_id"]), clicked_target)
	assert_eq(int(session.state["combat_tick"]), before_attack_tick + 1)
	assert_eq(String(session.replay_transcript["final_state_hash"]),
		StateHash.of(session.state),
		"the target-bearing input is included in the reducer-backed replay")
	await _dispose(viewport)


func test_orders_opt_out_and_pause_do_not_change_hero_target() -> void:
	var mounted: Dictionary = await _mount_group()
	var viewport: SubViewport = mounted["viewport"]
	var session: RtBattleSession = mounted["session"]
	var canvas: RtBoardCanvas = session.board_view.canvas
	_click_actor(viewport, canvas, "netter")
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), "netter")
	var before_orders_hash := StateHash.of(session.state)
	(session.get_node("%CompactOrders") as Button).pressed.emit()
	var orders := session.get_node("%PartyOrders") as RtPartyOrders
	var order_picker := orders.get_node("%OrderPicker") as OptionButton
	order_picker.select(2)
	order_picker.item_selected.emit(2)
	await get_tree().process_frame
	assert_true(orders.is_visible_in_tree())
	assert_false(canvas.combat_target_selection_enabled,
		"Orders owns board actor clicks while its form is open")
	assert_true(canvas.order_actor_selection_enabled)
	var order_target := "archer" if orders.selected_target_id() != "archer" else "blade"
	_click_actor(viewport, canvas, order_target)
	await get_tree().process_frame
	assert_eq(orders.selected_target_id(), order_target)
	assert_eq(String(session.get("_target_id")), "netter",
		"a companion Focus proposal cannot retarget the hero")
	assert_eq(StateHash.of(session.state), before_orders_hash)

	(session.get_node("%CompactBoard") as Button).pressed.emit()
	await get_tree().process_frame
	assert_false(orders.is_visible_in_tree())
	assert_true(canvas.combat_target_selection_enabled)
	var other_enemy_point := canvas.order_actor_center_local("archer")
	session.group_board_target_pick_preview = false
	session.call("_refresh")
	assert_false(canvas.combat_target_selection_enabled)
	assert_eq(canvas.mouse_filter, Control.MOUSE_FILTER_IGNORE)
	_click_local(viewport, canvas, other_enemy_point)
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), "netter",
		"a scene without the C02 opt-in keeps its action board read-only")
	assert_eq(StateHash.of(session.state), before_orders_hash)

	session.group_board_target_pick_preview = true
	session.call("_refresh")
	session.call("_toggle_pause")
	assert_true(session.paused)
	assert_false(canvas.combat_target_selection_enabled)
	_click_local(viewport, canvas, other_enemy_point)
	await get_tree().process_frame
	assert_eq(String(session.get("_target_id")), "netter",
		"paused combat cannot accept a new hero target")
	assert_eq(StateHash.of(session.state), before_orders_hash)
	await _dispose(viewport)


func test_periodic_draft_and_drained_terminal_disable_board_target_picking() -> void:
	var draft_mount: Dictionary = await _mount_group()
	var draft_viewport: SubViewport = draft_mount["viewport"]
	var draft_session: RtBattleSession = draft_mount["session"]
	await _tap_action(draft_session, "rt09_mode")
	await _tap_action(draft_session, "rt09_mode")
	assert_eq(String(draft_session.state["actors"]["hero"]["control_mode"]), "assist")
	while String(draft_session.state.get("phase", "")) == "action" \
			and int(draft_session.state.get("combat_tick", 0)) < 620 \
			and String(draft_session.state.get("terminal_result", "")).is_empty():
		draft_session.call("_advance_tick")
	assert_eq(String(draft_session.state.get("phase", "")), "draft")
	assert_eq(int(draft_session.state.get("combat_tick", -1)), 600)
	assert_true(draft_session.board_view.is_visible_in_tree(),
		"the board remains visible beside C02's periodic offers")
	assert_false(draft_session.board_view.canvas.combat_target_selection_enabled,
		"draft input owns the pointer while offers are open")
	await _dispose(draft_viewport)

	var terminal_mount: Dictionary = await _mount_group()
	var terminal_viewport: SubViewport = terminal_mount["viewport"]
	var terminal_session: RtBattleSession = terminal_mount["session"]
	for _step in range(MAX_TERMINAL_STEPS):
		if bool(terminal_session.call("_is_terminal_drained", terminal_session.state)):
			break
		terminal_session.call("_advance_tick")
	assert_true(bool(terminal_session.call("_is_terminal_drained", terminal_session.state)),
		"the fixed-seed auto 2v3 should reach a drained terminal result")
	assert_false(terminal_session.board_view.canvas.combat_target_selection_enabled,
		"the result board is no longer a hero target picker")
	await _dispose(terminal_viewport)


func _mount_group() -> Dictionary:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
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
	_click_local(viewport, canvas, canvas.order_actor_center_local(actor_id))


func _click_local(viewport: SubViewport, canvas: RtBoardCanvas, local_point: Vector2) -> void:
	var position := canvas.get_global_rect().position + local_point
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


func _dispose(viewport: SubViewport) -> void:
	viewport.queue_free()
	await get_tree().process_frame
