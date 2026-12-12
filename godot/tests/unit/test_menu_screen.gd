extends GutTest
## Unified title: real save intents, bounded modals and controller focus.

const MENU_SCENE := preload("res://labs/skeleton_lab/screens/menu_screen.tscn")
const VIEW_SIZE := Vector2i(640, 360)


func _mount(has_save: bool, completed: bool = false, dead_end: bool = false) -> SkeletonMenuScreen:
	return _mount_context({"has_save": has_save, "completed": completed, "dead_end": dead_end})


func _mount_context(context: Dictionary, size: Vector2i = VIEW_SIZE) -> SkeletonMenuScreen:
	var viewport := SubViewport.new()
	viewport.size = size
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var menu := MENU_SCENE.instantiate() as SkeletonMenuScreen
	menu.enter(context)
	viewport.add_child(menu)
	_force_layout(menu)
	return menu


func _force_layout(node: Node) -> void:
	_sort_pass(node)
	_sort_pass(node)


func _sort_pass(node: Node) -> void:
	if node is Container:
		node.notification(Container.NOTIFICATION_SORT_CHILDREN)
	for child in node.get_children():
		_sort_pass(child)


func _buttons_below(node: Node) -> Array[Button]:
	var out: Array[Button] = []
	if node is Button:
		out.append(node as Button)
	for child in node.get_children():
		out.append_array(_buttons_below(child))
	return out


func _scrolls_below(node: Node) -> Array[ScrollContainer]:
	var out: Array[ScrollContainer] = []
	if node is ScrollContainer:
		out.append(node as ScrollContainer)
	for child in node.get_children():
		out.append_array(_scrolls_below(child))
	return out


func _next(button: Button) -> Button:
	return button.get_node(button.focus_next) as Button


func _previous(button: Button) -> Button:
	return button.get_node(button.focus_previous) as Button


func _visible_information(menu: SkeletonMenuScreen) -> String:
	var lines: PackedStringArray = []
	for child in menu.get_node("%Information").get_children():
		if child is Label and (child as Label).visible:
			lines.append((child as Label).text)
	return "\n".join(lines)


func _push_mouse_button(control: Control, pressed: bool) -> void:
	var event := InputEventMouseButton.new()
	var center := control.get_global_rect().get_center()
	event.position = center
	event.global_position = center
	event.button_index = MOUSE_BUTTON_LEFT
	event.pressed = pressed
	event.button_mask = MOUSE_BUTTON_MASK_LEFT if pressed else 0
	control.get_viewport().push_input(event, true)


func _push_action(control: Control, action: String, pressed: bool) -> void:
	var event := InputEventAction.new()
	event.action = action
	event.pressed = pressed
	control.get_viewport().push_input(event, true)


func _assert_focus_cycle(menu: SkeletonMenuScreen, names: Array[String]) -> void:
	for index in range(names.size()):
		var button := menu.get_node(names[index]) as Button
		assert_eq(_next(button), menu.get_node(names[(index + 1) % names.size()]))
		assert_eq(_previous(button), menu.get_node(names[(index - 1 + names.size()) % names.size()]))
		assert_eq(button.get_node(button.focus_neighbor_bottom), _next(button))
		assert_eq(button.get_node(button.focus_neighbor_top), _previous(button))


func _assert_layout(menu: SkeletonMenuScreen) -> void:
	# Control anchors and SubViewport resize notifications settle on frames;
	# forcing only Container sort cannot replace that engine lifecycle.
	await get_tree().process_frame
	await get_tree().process_frame
	_force_layout(menu)
	var safe := menu.get_node("%SafeArea") as Control
	assert_true(menu.get_global_rect().encloses(safe.get_global_rect()),
		"root=%s safe=%s" % [menu.get_global_rect(), safe.get_global_rect()])
	assert_true(safe.get_global_rect().encloses((menu.get_node("%ActionFrame") as Control).get_global_rect()),
		"safe=%s frame=%s" % [safe.get_global_rect(), (menu.get_node("%ActionFrame") as Control).get_global_rect()])
	assert_eq(_scrolls_below(menu).size(), 0, "the title and its main actions never scroll")
	for button in _buttons_below(menu):
		if button.is_visible_in_tree():
			assert_true(menu.get_global_rect().encloses(button.get_global_rect()),
				"%s root=%s button=%s" % [button.text, menu.get_global_rect(), button.get_global_rect()])
			assert_true(button.size.y >= 30.0, "visible action has a usable height: %s" % button.text)


func test_fresh_variant_shows_concise_journey_copy_without_scroll() -> void:
	var menu := _mount(false)
	assert_eq(_scrolls_below(menu).size(), 0)
	assert_true((menu.get_node("%FirstStepFresh") as Label).visible)
	assert_true(_visible_information(menu).contains("清河"))
	assert_false((menu.get_node("%FirstStepSave") as Label).visible)
	assert_null(menu.get_node_or_null("%Goal"), "retired milestone paragraphs are not title UI")
	assert_null(menu.get_node_or_null("%Completion"))
	assert_false((menu.get_node("%SaveSummary") as Label).visible)


func test_fresh_variant_focuses_new_game_and_hides_bypass_actions() -> void:
	var menu := _mount(false)
	assert_eq((menu.get_node("%NewGame") as Button).text, "初入江湖")
	assert_true((menu.get_node("%NewGame") as Button).has_focus())
	for name in ["%World", "%Continue", "%ResumeRt"]:
		var button := menu.get_node(name) as Button
		assert_false(button.visible)
		assert_eq(button.focus_mode, Control.FOCUS_NONE)
	_assert_focus_cycle(menu, ["%NewGame", "%Training", "%HelpButton", "%Quit"])


func test_save_variant_focuses_continue_and_orders_every_visible_action() -> void:
	var menu := _mount_context({"has_save": true, "save_summary": "清河镇 · 第8天 · 辰时"})
	assert_true((menu.get_node("%Continue") as Button).has_focus())
	assert_eq((menu.get_node("%Continue") as Button).text, "继续旅程")
	assert_false((menu.get_node("%World") as Button).visible, "ordinary title has only one Continue")
	assert_true((menu.get_node("%SaveSummary") as Label).visible)
	assert_eq((menu.get_node("%SaveSummary") as Label).text, "清河镇 · 第8天 · 辰时")
	assert_eq((menu.get_node("%NewGame") as Button).text, "另启新旅程")
	_assert_focus_cycle(menu, ["%Continue", "%NewGame", "%Training", "%HelpButton", "%Quit"])


func test_save_default_activation_emits_only_continue_requested() -> void:
	var menu := _mount(true)
	watch_signals(menu)
	(menu.get_node("%Continue") as Button).pressed.emit()
	assert_signal_emit_count(menu, "continue_requested", 1)
	assert_signal_emit_count(menu, "world_requested", 0)
	assert_signal_emit_count(menu, "new_game_requested", 0)
	assert_signal_emit_count(menu, "training_requested", 0)


func test_save_mouse_click_and_return_keep_the_visible_continue_intent() -> void:
	var menu := _mount(true)
	watch_signals(menu)
	var button := menu.get_node("%Continue") as Button
	_push_mouse_button(button, true)
	assert_true(button.has_focus())
	assert_signal_emit_count(menu, "continue_requested", 0, "mouse-down is not activation")
	_push_mouse_button(button, false)
	assert_signal_emit_count(menu, "continue_requested", 1)
	_push_action(button, "ui_accept", true)
	_push_action(button, "ui_accept", false)
	assert_signal_emit_count(menu, "continue_requested", 2)
	assert_signal_emit_count(menu, "world_requested", 0)
	assert_signal_emit_count(menu, "new_game_requested", 0)


func test_hidden_actions_never_receive_focus() -> void:
	var menu := _mount(false)
	for button in _buttons_below(menu):
		if not button.is_visible_in_tree():
			assert_eq(button.focus_mode, Control.FOCUS_NONE, button.name)
	assert_false((menu.get_node("%World") as Button).has_focus())
	assert_false((menu.get_node("%Continue") as Button).has_focus())


func test_both_variants_fit_inside_640_and_1280_subviewports() -> void:
	for size in [VIEW_SIZE, Vector2i(1280, 720)]:
		for has_save in [false, true]:
			await _assert_layout(_mount_context({"has_save": has_save}, size))


func test_completed_save_defaults_to_non_destructive_free_roam() -> void:
	var menu := _mount(true, true, false)
	watch_signals(menu)
	var world := menu.get_node("%World") as Button
	assert_true((menu.get_node("%FirstStepCompleted") as Label).visible)
	assert_false((menu.get_node("%FirstStepSave") as Label).visible)
	assert_eq(world.text, "继续游历")
	assert_true(world.has_focus())
	assert_false((menu.get_node("%Continue") as Button).visible)
	_assert_focus_cycle(menu, ["%World", "%NewGame", "%Training", "%HelpButton", "%Quit"])
	world.pressed.emit()
	assert_signal_emit_count(menu, "world_requested", 1)
	assert_signal_emit_count(menu, "continue_requested", 0)
	assert_signal_emit_count(menu, "new_game_requested", 0)


func test_dead_end_variant_never_offers_battle_continue() -> void:
	for completed in [false, true]:
		var menu := _mount(true, completed, true)
		assert_true((menu.get_node("%FirstStepDeadEnd") as Label).visible)
		assert_false((menu.get_node("%FirstStepCompleted") as Label).visible)
		assert_true(_visible_information(menu).contains("无法继续行动"))
		assert_eq((menu.get_node("%World") as Button).text, "查看当前存档")
		assert_false((menu.get_node("%Continue") as Button).visible)
		assert_true((menu.get_node("%NewGame") as Button).has_focus())
		_assert_focus_cycle(menu, ["%NewGame", "%World", "%Training", "%HelpButton", "%Quit"])


func test_pending_rt_attempt_holds_menu_with_only_quit_focus() -> void:
	var menu := _mount_context({"has_save": true, "completed": true,
		"dead_end": true, "pending_rt_attempt": true})
	watch_signals(menu)
	assert_true((menu.get_node("%FirstStepPending") as Label).visible)
	assert_true(_visible_information(menu).contains("尚未结算"))
	for name in ["%World", "%Continue", "%ResumeRt", "%NewGame", "%Training", "%HelpButton"]:
		var button := menu.get_node(name) as Button
		assert_false(button.visible)
		assert_eq(button.focus_mode, Control.FOCUS_NONE)
		button.pressed.emit()
	assert_false(menu.request_training("causeway"))
	assert_false((menu.get_node("%ModalOverlay") as Control).visible)
	assert_true((menu.get_node("%Quit") as Button).has_focus())
	_assert_focus_cycle(menu, ["%Quit"])
	for name in ["new_game_requested", "continue_requested", "world_requested", "resume_rt_requested", "training_requested"]:
		assert_signal_emit_count(menu, name, 0)
	(menu.get_node("%Quit") as Button).pressed.emit()
	assert_signal_emit_count(menu, "quit_requested", 1)


func test_pending_rt_resume_projection_emits_intent_without_battle_data() -> void:
	var menu := _mount_context({"has_save": true, "pending_rt_attempt": true,
		"pending_rt_resume_available": true})
	watch_signals(menu)
	var resume := menu.get_node("%ResumeRt") as Button
	assert_true(resume.visible)
	assert_true(resume.has_focus())
	assert_true(_visible_information(menu).contains("已保存的战斗"))
	_assert_focus_cycle(menu, ["%ResumeRt", "%Quit"])
	resume.pressed.emit()
	assert_signal_emit_count(menu, "resume_rt_requested", 1)
	for name in ["continue_requested", "new_game_requested", "world_requested", "training_requested"]:
		assert_signal_emit_count(menu, name, 0)


func test_saved_new_journey_opens_cancel_first_confirmation_without_emitting() -> void:
	for context in [{"has_save": true}, {"has_save": true, "completed": true},
		{"has_save": true, "dead_end": true}]:
		var menu := _mount_context(context)
		watch_signals(menu)
		(menu.get_node("%NewGame") as Button).pressed.emit()
		assert_true((menu.get_node("%NewJourneyConfirm") as Control).is_visible_in_tree())
		for name in ["%World", "%Continue", "%NewGame", "%Training", "%HelpButton", "%Quit"]:
			var underlying := menu.get_node(name) as Button
			assert_true(underlying.disabled)
			assert_eq(underlying.focus_mode, Control.FOCUS_NONE)
			underlying.pressed.emit()
		assert_true((menu.get_node("%CancelNewJourney") as Button).has_focus())
		_assert_focus_cycle(menu, ["%CancelNewJourney", "%ConfirmNewJourney"])
		for name in ["new_game_requested", "world_requested", "continue_requested", "quit_requested", "training_requested"]:
			assert_signal_emit_count(menu, name, 0)


func test_cancel_restores_the_source_variant_and_new_game_focus() -> void:
	for context in [{"has_save": true}, {"has_save": true, "completed": true},
		{"has_save": true, "dead_end": true}]:
		var menu := _mount_context(context)
		watch_signals(menu)
		var information_before := _visible_information(menu)
		(menu.get_node("%NewGame") as Button).pressed.emit()
		(menu.get_node("%CancelNewJourney") as Button).pressed.emit()
		assert_false((menu.get_node("%ModalOverlay") as Control).visible)
		assert_eq(_visible_information(menu), information_before)
		assert_true((menu.get_node("%NewGame") as Button).has_focus())
		assert_false((menu.get_node("%NewGame") as Button).disabled)
		assert_signal_emit_count(menu, "new_game_requested", 0)
		assert_signal_emit_count(menu, "world_requested", 0)


func test_confirm_emits_only_the_existing_new_game_request_once() -> void:
	var menu := _mount(true, true, false)
	watch_signals(menu)
	(menu.get_node("%NewGame") as Button).pressed.emit()
	var confirm := menu.get_node("%ConfirmNewJourney") as Button
	confirm.pressed.emit()
	confirm.pressed.emit()
	assert_signal_emit_count(menu, "new_game_requested", 1)
	for name in ["world_requested", "continue_requested", "quit_requested", "training_requested"]:
		assert_signal_emit_count(menu, name, 0)


func test_fresh_new_game_stays_one_step_and_impossible_context_fails_closed() -> void:
	for context in [{"has_save": false}, {"has_save": false, "completed": true, "dead_end": true}]:
		var menu := _mount_context(context)
		watch_signals(menu)
		assert_true((menu.get_node("%FirstStepFresh") as Label).visible)
		assert_false((menu.get_node("%FirstStepCompleted") as Label).visible)
		assert_false((menu.get_node("%FirstStepDeadEnd") as Label).visible)
		(menu.get_node("%NewGame") as Button).pressed.emit()
		assert_signal_emit_count(menu, "new_game_requested", 1)
		assert_false((menu.get_node("%NewJourneyConfirm") as Control).visible)


func test_all_variants_and_modals_keep_the_viewport_budget() -> void:
	for size in [VIEW_SIZE, Vector2i(1280, 720)]:
		for context in [{"has_save": false}, {"has_save": true},
			{"has_save": true, "completed": true}, {"has_save": true, "dead_end": true},
			{"has_save": true, "pending_rt_attempt": true},
			{"has_save": true, "pending_rt_attempt": true, "pending_rt_resume_available": true},
			{"unsupported_save_version": 99},
			{"save_files_present": true, "save_unreadable": true}]:
			await _assert_layout(_mount_context(context, size))
		for modal in ["new", "training", "help"]:
			var menu := _mount_context({"has_save": true}, size)
			if modal == "new":
				(menu.get_node("%NewGame") as Button).pressed.emit()
			elif modal == "training":
				menu.show_training()
			else:
				menu.show_help()
			await _assert_layout(menu)


func test_future_save_refuses_every_world_and_training_intent() -> void:
	var menu := _mount_context({"unsupported_save_version": 99, "save_files_present": true})
	watch_signals(menu)
	assert_true((menu.get_node("%UnsupportedSave") as Label).visible)
	assert_true(_visible_information(menu).contains("v99"))
	assert_true((menu.get_node("%Quit") as Button).has_focus())
	for name in ["%NewGame", "%Continue", "%World", "%Training", "%HelpButton"]:
		var button := menu.get_node(name) as Button
		assert_false(button.visible)
		button.pressed.emit()
	assert_false(menu.request_training("indoor"))
	assert_false((menu.get_node("%ModalOverlay") as Control).visible)
	for name in ["new_game_requested", "continue_requested", "world_requested", "training_requested"]:
		assert_signal_emit_count(menu, name, 0)


func test_unreadable_existing_files_hold_new_journey_and_keep_readonly_options() -> void:
	var menu := _mount_context({"save_files_present": true, "save_unreadable": true})
	watch_signals(menu)
	assert_true((menu.get_node("%UnreadableSave") as Label).visible)
	assert_false((menu.get_node("%NewGame") as Button).visible)
	assert_eq((menu.get_node("%NewGame") as Button).focus_mode, Control.FOCUS_NONE)
	(menu.get_node("%NewGame") as Button).pressed.emit()
	assert_signal_not_emitted(menu, "new_game_requested")
	assert_false((menu.get_node("%NewJourneyConfirm") as Control).visible)
	assert_true((menu.get_node("%Training") as Button).has_focus())
	menu.show_help()
	assert_true((menu.get_node("%HelpPanel") as Control).visible)


func test_training_is_a_secondary_closed_id_intent_without_world_data() -> void:
	var menu := _mount(false)
	watch_signals(menu)
	assert_false(menu.request_training("causeway"), "no training intent before its submenu")
	menu.show_training()
	assert_true((menu.get_node("%RealtimeButton") as Button).has_focus())
	_assert_focus_cycle(menu, ["%RealtimeButton", "%GroupTrialButton", "%IndoorTrialButton", "%CloseTraining"])
	assert_false(menu.request_training("arbitrary_scene"))
	for training_id in ["causeway", "group", "indoor"]:
		assert_true(menu.request_training(training_id))
	assert_signal_emit_count(menu, "training_requested", 3)
	assert_signal_emitted_with_parameters(menu, "training_requested", ["indoor"], 2)
	for name in ["new_game_requested", "continue_requested", "world_requested"]:
		assert_signal_emit_count(menu, name, 0)
	(menu.get_node("%CloseTraining") as Button).pressed.emit()
	assert_true((menu.get_node("%Training") as Button).has_focus())
	assert_false(menu.request_training("causeway"))


func test_help_focus_and_cancel_restore_only_the_help_button() -> void:
	var menu := _mount(true)
	watch_signals(menu)
	menu.show_help()
	assert_true((menu.get_node("%CloseHelpButton") as Button).has_focus())
	_assert_focus_cycle(menu, ["%CloseHelpButton"])
	assert_false(menu.request_training("causeway"))
	var cancel := InputEventAction.new()
	cancel.action = "ui_cancel"
	cancel.pressed = true
	menu._unhandled_input(cancel)
	assert_false((menu.get_node("%ModalOverlay") as Control).visible)
	assert_true((menu.get_node("%HelpButton") as Button).has_focus())
	for name in ["new_game_requested", "continue_requested", "world_requested", "training_requested"]:
		assert_signal_emit_count(menu, name, 0)


func test_start_activates_current_focus_and_cannot_bypass_a_modal() -> void:
	var menu := _mount(true)
	watch_signals(menu)
	var start := InputEventJoypadButton.new()
	start.button_index = JOY_BUTTON_START
	start.pressed = true
	menu._unhandled_input(start)
	assert_signal_emit_count(menu, "continue_requested", 1)
	(menu.get_node("%Training") as Button).grab_focus()
	menu._unhandled_input(start)
	assert_true((menu.get_node("%TrainingPanel") as Control).is_visible_in_tree())
	menu._unhandled_input(start)
	assert_signal_emit_count(menu, "training_requested", 0, "Start must not bypass the chosen modal action")
	assert_signal_emit_count(menu, "new_game_requested", 0)


func test_owned_controller_bindings_are_restored_when_menu_leaves() -> void:
	var before := _input_map_snapshot()
	var menu := _mount(false)
	menu.free()
	assert_eq(_input_map_snapshot(), before)


func _input_map_snapshot() -> Dictionary:
	var result := {}
	for action_name: StringName in InputMap.get_actions():
		var events: Array[String] = []
		for event: InputEvent in InputMap.action_get_events(action_name):
			events.append("%s|%d|%s" % [event.get_class(), event.device, event.as_text()])
		result[String(action_name)] = {"events": events, "deadzone": InputMap.action_get_deadzone(action_name)}
	return result
