extends GutTest
## R10-07：主菜单 640×360 no-scroll 信息、fresh/save variant 与确定焦点闭环。

const MENU_SCENE := preload("res://labs/skeleton_lab/screens/menu_screen.tscn")
const VIEW_SIZE := Vector2i(640, 360)


func _mount(has_save: bool, completed: bool = false, dead_end: bool = false) -> SkeletonMenuScreen:
	return _mount_context({"has_save": has_save, "completed": completed, "dead_end": dead_end})


func _mount_context(context: Dictionary) -> SkeletonMenuScreen:
	var viewport := SubViewport.new()
	viewport.size = VIEW_SIZE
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


func _click(control: Control) -> void:
	_push_mouse_button(control, true)
	_push_mouse_button(control, false)


func _push_action(control: Control, action: String, pressed: bool) -> void:
	var event := InputEventAction.new()
	event.action = action
	event.pressed = pressed
	control.get_viewport().push_input(event, true)


func test_fresh_variant_shows_all_four_explanations_without_scroll() -> void:
	var menu := _mount(false)
	assert_eq(_scrolls_below(menu).size(), 0, "R10-07 菜单本体不得出现 ScrollContainer")
	assert_eq((menu.get_node("%Goal") as Label).text,
		"目标｜在清河准备路线、行装与武学，第一次击败常驻强敌。")
	assert_true((menu.get_node("%FirstStepFresh") as Label).visible)
	assert_false((menu.get_node("%FirstStepSave") as Label).visible)
	assert_eq((menu.get_node("%FirstStepFresh") as Label).text,
		"第一步｜按「新游戏」进清河镇，先走近人与地方，再交谈、准备或切磋。")
	assert_eq((menu.get_node("%AutoBattle") as Label).text,
		"战斗｜结果在开战时已经确定；你的决定发生在出行与战前，开战后只看回放。")
	assert_eq((menu.get_node("%Completion") as Label).text,
		"完成｜常驻强敌首胜才算；到达强敌处、普通胜利或挑战失败都不算。")


func test_fresh_variant_focuses_new_game_and_hides_bypass_actions() -> void:
	var menu := _mount(false)
	var new_game := menu.get_node("%NewGame") as Button
	var quit := menu.get_node("%Quit") as Button
	var world := menu.get_node("%World") as Button
	var continue_button := menu.get_node("%Continue") as Button
	assert_eq(new_game.text, "新游戏（开始清河初行）")
	assert_true(new_game.has_focus(), "fresh 默认焦点必须是 NewGame")
	assert_false(world.visible, "fresh 不得让 World 绕过说明卡指定的新游戏入口")
	assert_false(continue_button.visible, "无档不显示 Continue")
	assert_eq(world.focus_mode, Control.FOCUS_NONE)
	assert_eq(continue_button.focus_mode, Control.FOCUS_NONE)
	assert_eq(_next(new_game), quit)
	assert_eq(_next(quit), new_game)
	assert_eq(_previous(new_game), quit)
	assert_eq(_previous(quit), new_game)


func test_save_variant_focuses_town_resume_and_orders_every_visible_action() -> void:
	var menu := _mount(true)
	var world := menu.get_node("%World") as Button
	var continue_button := menu.get_node("%Continue") as Button
	var new_game := menu.get_node("%NewGame") as Button
	var quit := menu.get_node("%Quit") as Button
	assert_false((menu.get_node("%FirstStepFresh") as Label).visible)
	assert_true((menu.get_node("%FirstStepSave") as Label).visible)
	assert_eq((menu.get_node("%FirstStepSave") as Label).text,
		"第一步｜按「继续旅程」回到世界，先看当前位置与可去之处，再选下一步。")
	assert_eq(world.text, "继续旅程（读档 · 不开战）")
	assert_eq(continue_button.text, "继续当前位置（读档 · 不开战）")
	assert_eq(new_game.text, "开启新旅程（需确认覆盖）")
	assert_true(world.has_focus(), "save 默认焦点必须是非战斗的 World 入口")
	assert_eq(_next(world), continue_button)
	assert_eq(_next(continue_button), new_game)
	assert_eq(_next(new_game), quit)
	assert_eq(_next(quit), world)
	assert_eq(_previous(world), quit)
	assert_eq(_previous(quit), new_game)
	assert_eq(_previous(new_game), continue_button)
	assert_eq(_previous(continue_button), world)


func test_save_default_activation_emits_only_world_requested() -> void:
	var menu := _mount(true)
	watch_signals(menu)
	var world := menu.get_node("%World") as Button
	assert_true(world.has_focus(), "前提：save 默认控件是 World")
	world.pressed.emit()
	assert_signal_emit_count(menu, "world_requested", 1)
	assert_signal_emit_count(menu, "continue_requested", 0)
	assert_signal_emit_count(menu, "new_game_requested", 0)
	assert_signal_emit_count(menu, "quit_requested", 0)


func test_save_mouse_click_and_return_keep_the_visible_continue_intent() -> void:
	var menu := _mount(true)
	watch_signals(menu)
	var continue_button := menu.get_node("%Continue") as Button
	_push_mouse_button(continue_button, true)
	assert_true(continue_button.has_focus(),
		"真实 mouse-down 应先把焦点交给指针命中的控件，不能仍留在安全默认 World")
	assert_signal_emit_count(menu, "continue_requested", 0,
		"只有按下、尚未抬起时不得提交 intent")
	_push_mouse_button(continue_button, false)
	assert_signal_emit_count(menu, "continue_requested", 1)
	assert_signal_emit_count(menu, "world_requested", 0)
	assert_signal_emit_count(menu, "new_game_requested", 0)
	assert_signal_emit_count(menu, "quit_requested", 0)
	assert_true(continue_button.has_focus(), "完整点击后焦点必须与刚提交的玩家 intent 一致")
	_push_action(continue_button, "ui_accept", true)
	_push_action(continue_button, "ui_accept", false)
	assert_signal_emit_count(menu, "continue_requested", 2,
		"随后 Return 只能重放当前可见焦点的同一 intent")
	assert_signal_emit_count(menu, "world_requested", 0)


func test_hidden_actions_never_receive_focus() -> void:
	var menu := _mount(false)
	var focusable: Array[Button] = []
	for button in _buttons_below(menu.get_node("%Actions")):
		if button.visible and button.focus_mode == Control.FOCUS_ALL:
			focusable.append(button)
	assert_eq(focusable, [menu.get_node("%NewGame"), menu.get_node("%Quit")])
	assert_false((menu.get_node("%World") as Button).has_focus())
	assert_false((menu.get_node("%Continue") as Button).has_focus())


func test_both_variants_fit_inside_a_640x360_subviewport() -> void:
	for has_save in [false, true]:
		var menu := _mount(has_save)
		var layout := menu.get_node("%MenuLayout") as VBoxContainer
		var header := menu.get_node("SafeArea/MenuLayout/Header") as Label
		var body := menu.get_node("%Body") as HBoxContainer
		var information := menu.get_node("%Information") as VBoxContainer
		var actions := menu.get_node("%Actions") as VBoxContainer
		var layout_rect := layout.get_global_rect()
		assert_eq(layout_rect.position, Vector2(16, 16), "safe area 应从 (16,16) 开始")
		assert_eq(layout_rect.size, Vector2(608, 328), "safe area 内容应精确为 608×328")
		assert_eq(header.get_global_rect().size, Vector2(608, 40), "header 应精确占 608×40")
		assert_eq(body.get_global_rect().position, Vector2(16, 64), "body 应从 y=64 开始")
		assert_eq(body.get_global_rect().size, Vector2(608, 280), "body 应精确占 608×280")
		assert_eq(information.get_global_rect().size, Vector2(392, 280), "信息栏应精确占 392×280")
		assert_eq(actions.get_global_rect().position.x, 416.0, "动作栏应在 392px 信息栏 + 8px gap 之后")
		assert_eq(actions.get_global_rect().size, Vector2(208, 280), "动作栏应精确占 208×280")
		assert_eq(layout.get_combined_minimum_size(), Vector2(608, 328),
			"非零下界：四块 64px 信息 + header 必须真的参与最小尺寸")
		for button in _buttons_below(actions):
			if button.visible:
				assert_true(button.get_global_rect().end.x <= 624.0 and button.get_global_rect().end.y <= 344.0,
					"可见按钮不得越过 16px safe area：%s" % [button.text])


func test_completed_save_defaults_to_non_destructive_free_roam() -> void:
	var menu := _mount(true, true, false)
	watch_signals(menu)
	var world := menu.get_node("%World") as Button
	var continue_button := menu.get_node("%Continue") as Button
	var new_game := menu.get_node("%NewGame") as Button
	var quit := menu.get_node("%Quit") as Button
	assert_eq((menu.get_node("%FirstStepCompleted") as Label).text,
		"下一步｜继续游历会保留完成记录；开启新旅程则从清河起点重来。")
	assert_true((menu.get_node("%FirstStepCompleted") as Label).visible)
	assert_false((menu.get_node("%FirstStepSave") as Label).visible)
	assert_eq(world.text, "继续游历（保留当前存档）")
	assert_eq(new_game.text, "开启新旅程（需确认覆盖）")
	assert_false(continue_button.visible)
	assert_eq(continue_button.focus_mode, Control.FOCUS_NONE)
	assert_true(world.has_focus(), "completed save 的安全默认是继续游历")
	assert_eq(_next(world), new_game)
	assert_eq(_next(new_game), quit)
	assert_eq(_next(quit), world)
	world.pressed.emit()
	assert_signal_emit_count(menu, "world_requested", 1)
	assert_signal_emit_count(menu, "continue_requested", 0)
	assert_signal_emit_count(menu, "new_game_requested", 0)


func test_dead_end_variant_never_offers_battle_continue() -> void:
	for completed in [false, true]:
		var menu := _mount(true, completed, true)
		var new_game := menu.get_node("%NewGame") as Button
		var world := menu.get_node("%World") as Button
		var continue_button := menu.get_node("%Continue") as Button
		assert_true((menu.get_node("%FirstStepDeadEnd") as Label).visible)
		assert_false((menu.get_node("%FirstStepCompleted") as Label).visible,
			"completed && dead_end 必须由死局 variant 优先")
		assert_true((menu.get_node("%FirstStepDeadEnd") as Label).text.contains("此局已成死局"))
		assert_eq(world.text, "查看当前存档（不会恢复行动）")
		assert_false(continue_button.visible)
		assert_eq(continue_button.focus_mode, Control.FOCUS_NONE)
		assert_true(new_game.has_focus(), "真死局默认只能打开 cancel-first 新旅程确认")
		assert_eq(_next(new_game), world)


func test_saved_new_journey_opens_cancel_first_confirmation_without_emitting() -> void:
	for context in [
		{"has_save": true, "completed": false, "dead_end": false},
		{"has_save": true, "completed": true, "dead_end": false},
		{"has_save": true, "completed": true, "dead_end": true},
	]:
		var menu := _mount_context(context)
		watch_signals(menu)
		(menu.get_node("%NewGame") as Button).pressed.emit()
		assert_true((menu.get_node("%NewJourneyConfirm") as VBoxContainer).visible)
		for name in ["%World", "%Continue", "%NewGame", "%Quit"]:
			var underlying := menu.get_node(name) as Button
			assert_false(underlying.visible, "confirm 打开时底层动作必须不可见")
			assert_eq(underlying.focus_mode, Control.FOCUS_NONE)
		var cancel := menu.get_node("%CancelNewJourney") as Button
		var confirm := menu.get_node("%ConfirmNewJourney") as Button
		assert_true(cancel.has_focus(), "确认区的默认必须是保留存档")
		assert_eq(_next(cancel), confirm)
		assert_eq(_next(confirm), cancel)
		assert_signal_emit_count(menu, "new_game_requested", 0)
		assert_signal_emit_count(menu, "world_requested", 0)
		assert_signal_emit_count(menu, "continue_requested", 0)
		assert_signal_emit_count(menu, "quit_requested", 0)


func test_cancel_restores_the_source_variant_and_new_game_focus() -> void:
	for context in [
		{"has_save": true, "completed": false, "dead_end": false},
		{"has_save": true, "completed": true, "dead_end": false},
		{"has_save": true, "completed": true, "dead_end": true},
	]:
		var menu := _mount_context(context)
		watch_signals(menu)
		var information_before := _visible_information(menu)
		var world_before := (menu.get_node("%World") as Button).text
		(menu.get_node("%NewGame") as Button).pressed.emit()
		(menu.get_node("%CancelNewJourney") as Button).pressed.emit()
		assert_false((menu.get_node("%NewJourneyConfirm") as VBoxContainer).visible)
		assert_eq(_visible_information(menu), information_before)
		assert_eq((menu.get_node("%World") as Button).text, world_before)
		assert_true((menu.get_node("%NewGame") as Button).has_focus())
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
	assert_signal_emit_count(menu, "world_requested", 0)
	assert_signal_emit_count(menu, "continue_requested", 0)
	assert_signal_emit_count(menu, "quit_requested", 0)


func test_fresh_new_game_stays_one_step_and_impossible_context_fails_closed() -> void:
	for context in [
		{"has_save": false, "completed": false, "dead_end": false},
		{"has_save": false, "completed": true, "dead_end": true},
	]:
		var menu := _mount_context(context)
		watch_signals(menu)
		assert_true((menu.get_node("%FirstStepFresh") as Label).visible)
		assert_false((menu.get_node("%FirstStepCompleted") as Label).visible)
		assert_false((menu.get_node("%FirstStepDeadEnd") as Label).visible)
		(menu.get_node("%NewGame") as Button).pressed.emit()
		assert_signal_emit_count(menu, "new_game_requested", 1)
		assert_false((menu.get_node("%NewJourneyConfirm") as VBoxContainer).visible)


func test_all_five_variants_keep_the_exact_640x360_budget() -> void:
	var menus: Array[SkeletonMenuScreen] = [
		_mount(false),
		_mount(true),
		_mount(true, true, false),
		_mount(true, true, true),
	]
	var confirm_menu := _mount(true, true, false)
	(confirm_menu.get_node("%NewGame") as Button).pressed.emit()
	menus.append(confirm_menu)
	for menu in menus:
		_force_layout(menu)
		var layout := menu.get_node("%MenuLayout") as VBoxContainer
		var information := menu.get_node("%Information") as VBoxContainer
		var actions := menu.get_node("%Actions") as VBoxContainer
		assert_eq(layout.get_global_rect(), Rect2(16, 16, 608, 328))
		assert_eq(information.get_global_rect().size, Vector2(392, 280))
		assert_eq(actions.get_global_rect(), Rect2(416, 64, 208, 280))
		assert_eq(_scrolls_below(menu).size(), 0)
		assert_eq(_visible_information(menu).split("\n").size(), 4,
			"五态仍只有 Goal + 一条互斥 FirstStep + AutoBattle + Completion")
		for button in _buttons_below(actions):
			if button.visible:
				assert_true(button.get_global_rect().end.x <= 624.0 and button.get_global_rect().end.y <= 344.0,
					"五态任一可见按钮不得越过 safe area：%s" % [button.text])


func test_copy_defines_completion_without_claiming_it_is_already_achieved() -> void:
	for has_save in [false, true]:
		var copy := _visible_information(_mount(has_save))
		assert_true(copy.contains("常驻强敌首胜才算"))
		assert_true(copy.contains("普通胜利或挑战失败都不算"))
		assert_false(copy.contains("已完成"), "菜单只有 has_save，不能猜当前完成态")
		assert_false(copy.contains("清河切片完成"), "R10-10 前不得伪造尚未接入的完成 projection")


func test_copy_names_the_real_town_start_without_promising_interiors() -> void:
	var fresh := _visible_information(_mount(false))
	assert_true(fresh.contains("清河镇"), "新游戏必须点名真实首屏的 living town")
	for action in ["交谈", "准备", "切磋"]:
		assert_true(fresh.contains(action), "只承诺镇内已接入的行动：%s" % [action])
	for forbidden in ["进屋", "室内", "探索场景"]:
		assert_false(fresh.contains(forbidden), "菜单不得越过当前手工镇图承诺室内：%s" % [forbidden])
	var saved := _visible_information(_mount(true))
	assert_true(saved.contains("当前位置与可去之处"), "普通存档的默认 World 入口仍要如实说明")
