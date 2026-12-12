extends GutTest
## Synthetic input events prove navigation routing, not physical controller feel.

const UI = preload("res://assets/themes/jianghu_ui.gd")
const SCENE := preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace.tscn")
const FIXTURE := preload("res://tests/unit/test_build_workspace_view.gd")

func _mount(context: Dictionary = FIXTURE.fixture()) -> BuildWorkspaceView:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640,360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var view := SCENE.instantiate() as BuildWorkspaceView
	view.configure(context)
	viewport.add_child(view)
	return view

func _settle() -> void:
	for index: int in 3: await get_tree().process_frame

func _button(view: BuildWorkspaceView, key: String) -> Button:
	for node: Node in view.find_children("*","Button",true,false):
		if node.get_meta("build_focus_key","") == key: return node as Button
	return null

func _pad(button: JoyButton, pressed: bool = true) -> InputEventJoypadButton:
	var event := InputEventJoypadButton.new()
	event.device = 0
	event.button_index = button
	event.pressed = pressed
	return event

func _action(name: String) -> InputEventAction:
	var event := InputEventAction.new()
	event.action = name
	event.pressed = true
	return event

func test_native_equipment_shell_and_all_slots_fit_without_resizing_32px_glyphs() -> void:
	var view := _mount()
	await _settle()
	var shell := view.get("_shell") as Control
	assert_lte(shell.get_global_rect().end.x,640.0)
	assert_lte(shell.get_global_rect().end.y,360.0)
	var heading: Label = null
	for node: Node in shell.find_children("*","Label",true,false):
		if (node as Label).text == "行者江湖":
			heading = node as Label
			break
	assert_not_null(heading)
	if heading != null:
		assert_same(heading.get_theme_font("font"),UI.TITLE_FONT)
		assert_eq(heading.get_theme_font_size("font_size"),UI.HEADING_SIZE)
		assert_lte(UI.TITLE_FONT.get_string_size(heading.text,HORIZONTAL_ALIGNMENT_LEFT,-1,UI.HEADING_SIZE).x,heading.size.x)
	var close_button: Button = _button(view,"close")
	assert_same(close_button.get_theme_font("font"),UI.BODY_FONT)
	assert_eq(close_button.get_theme_color("font_color"),UI.TEXT)
	assert_eq(close_button.get_theme_color("font_disabled_color"),UI.DISABLED)
	for slot_id: String in FIXTURE.GRAMMAR.SLOT_IDS:
		var slot: Button = _button(view,"slot:"+slot_id)
		assert_not_null(slot)
		assert_not_null(slot.icon)
		assert_eq(slot.icon.get_size(),Vector2(32,32))
		assert_eq(slot.get_theme_constant("icon_max_width"),32)
		assert_lte(slot.get_global_rect().end.y,360.0)
		assert_eq(slot.texture_filter,CanvasItem.TEXTURE_FILTER_NEAREST)

func test_directions_pick_spatial_grid_neighbor_and_keep_it_visible() -> void:
	var view := _mount()
	await _settle()
	var first: Button = _button(view,"instance:"+FIXTURE.FIRST)
	first.grab_focus()
	view.handle_modal_input(_action("ui_right"))
	assert_eq(view.focus_key(),"instance:"+FIXTURE.SECOND)
	view.handle_modal_input(_action("ui_left"))
	assert_eq(view.focus_key(),"instance:"+FIXTURE.FIRST)

func test_empty_inventory_is_one_readable_line_without_item_controls_or_intents() -> void:
	var source: Dictionary = FIXTURE.fixture()
	source["instance_rows"] = []
	source["stack_rows"] = []
	for slot: Dictionary in source["slot_rows"]: slot["compatible_instance_ids"] = []
	assert_eq(FIXTURE.GRAMMAR.validate(source),"")
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var intents: Array = _watch_inventory_intents(view)
	await _settle()
	_assert_inventory_absence(view)
	await _activate_inventory_filter(view,"本部位")
	_assert_inventory_absence(view)
	assert_eq(view.get_draft_selection(),before["applied_selection"])
	assert_eq(view.get("_projection"),before)
	assert_eq(source,before,"empty presentation cannot fill or rewrite owned inventory")
	assert_eq(intents.size(),0)

func test_empty_filter_roundtrip_preserves_readability_icon_geometry_and_item_focus() -> void:
	var source: Dictionary = FIXTURE.fixture()
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var intents: Array = _watch_inventory_intents(view)
	await _settle()
	_assert_inventory_cells(view,["instance:"+FIXTURE.FIRST,"instance:"+FIXTURE.SECOND])
	await _activate_inventory_filter(view,"佩饰")
	_assert_inventory_absence(view)
	await _activate_inventory_filter(view,"全部")
	_assert_inventory_cells(view,["instance:"+FIXTURE.FIRST,"instance:"+FIXTURE.SECOND])
	var first: Button = _button(view,"instance:"+FIXTURE.FIRST)
	assert_not_null(first)
	if first != null:
		first.grab_focus()
		view.handle_modal_input(_action("ui_right"))
		assert_eq(view.focus_key(),"instance:"+FIXTURE.SECOND)
		view.handle_modal_input(_action("ui_left"))
		assert_eq(view.focus_key(),"instance:"+FIXTURE.FIRST)
	assert_eq(view.get_draft_selection(),before["applied_selection"])
	assert_eq(view.get("_projection"),before)
	assert_eq(source,before)
	assert_eq(intents.size(),0,"filtering and refocusing cannot equip, learn or persist")

func test_empty_manual_filter_uses_same_readable_absence_then_renders_supplied_stack() -> void:
	var source: Dictionary = FIXTURE.fixture()
	source["stack_rows"] = []
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var intents: Array = _watch_inventory_intents(view)
	await _settle()
	await _activate_inventory_filter(view,"典籍")
	_assert_inventory_absence(view)
	assert_eq(view.get("_projection"),before)
	var supplied: Dictionary = FIXTURE.fixture()
	var supplied_before: Dictionary = supplied.duplicate(true)
	view.update_projection(supplied)
	await _settle()
	assert_eq(view.focus_key(),"filter:典籍")
	_assert_inventory_cells(view,["stack:"+String(supplied["stack_rows"][0]["definition_id"])])
	await _activate_inventory_filter(view,"全部")
	_assert_inventory_cells(view,["instance:"+FIXTURE.FIRST,"instance:"+FIXTURE.SECOND])
	assert_eq(view.get_draft_selection(),before["applied_selection"])
	assert_eq(view.get("_projection"),supplied_before)
	assert_eq(source,before)
	assert_eq(supplied,supplied_before)
	assert_eq(intents.size(),0,"a supplied stack is displayed without a learning or item intent")

func _watch_inventory_intents(view: BuildWorkspaceView) -> Array:
	var intents: Array = []
	for signal_name: String in ["preview_requested","profile_save_requested","profile_apply_requested","profile_delete_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: intents.append(request.duplicate(true)))
	return intents

func _activate_inventory_filter(view: BuildWorkspaceView, filter_id: String) -> void:
	var filter: Button = _button(view,"filter:"+filter_id)
	assert_not_null(filter)
	if filter == null: return
	filter.grab_focus()
	assert_true(view.handle_modal_input(_pad(JOY_BUTTON_A)))
	view.handle_modal_input(_pad(JOY_BUTTON_A,false))
	await _settle()
	assert_eq(view.focus_key(),"filter:"+filter_id,"the filter retains focus across its content rebuild")

func _inventory_scroll(view: BuildWorkspaceView) -> ScrollContainer:
	for node: Node in view.find_children("*","ScrollContainer",true,false):
		if node.get_meta("build_scroll_key","") == "inventory": return node as ScrollContainer
	return null

func _assert_inventory_absence(view: BuildWorkspaceView) -> void:
	var scroll: ScrollContainer = _inventory_scroll(view)
	assert_not_null(scroll)
	if scroll == null: return
	var labels: Array[Label] = []
	for node: Node in scroll.find_children("*","Label",true,false):
		if (node as Label).text == "暂无该类物品": labels.append(node as Label)
	assert_eq(labels.size(),1,"absence needs one honest visible message")
	assert_eq(scroll.find_children("*","Button",true,false).size(),0,"absence cannot create a selectable item")
	if labels.is_empty(): return
	var label: Label = labels[0]
	var font: Font = label.get_theme_font("font")
	var font_size: int = label.get_theme_font_size("font_size")
	assert_eq(font_size,UI.BODY_SIZE,"absence copy uses the admitted body size")
	assert_same(font,UI.BODY_FONT,"measure the actual bundled body, not system fallback")
	assert_eq(label.get_line_count(),1,"the short absence message cannot stack one glyph per line")
	assert_gte(label.size.x,font.get_string_size(label.text,HORIZONTAL_ALIGNMENT_LEFT,-1,font_size).x)
	assert_almost_eq(label.size.x,scroll.size.x,1.0,"empty text uses the inventory width rather than an icon cell")
	assert_lte(label.size.y,font.get_height(font_size)+2.0,"the one-line message stays compact")
	assert_true(scroll.get_global_rect().encloses(label.get_global_rect()))
	assert_true(view.get_viewport().get_visible_rect().encloses(label.get_global_rect()))
	assert_eq(label.focus_mode,Control.FOCUS_NONE,"absence cannot become an item action target")

func _assert_inventory_cells(view: BuildWorkspaceView, keys: Array) -> void:
	var scroll: ScrollContainer = _inventory_scroll(view)
	assert_not_null(scroll)
	if scroll == null: return
	assert_eq(scroll.find_children("*","Label",true,false).size(),0,"populated cells do not retain an absence overlay")
	assert_eq(scroll.find_children("*","Button",true,false).size(),keys.size())
	for key: String in keys:
		var cell: Button = _button(view,key)
		assert_not_null(cell)
		if cell == null: continue
		assert_eq(cell.size,Vector2(36,36),"populated icon cells keep their existing native dimensions")
		assert_not_null(cell.icon)
		if cell.icon != null: assert_eq(cell.icon.get_size(),Vector2(32,32))
		assert_eq(cell.get_theme_constant("icon_max_width"),32)
		assert_eq(cell.texture_filter,CanvasItem.TEXTURE_FILTER_NEAREST)
		assert_true(scroll.get_global_rect().encloses(cell.get_global_rect()))

func test_raw_accept_press_is_consumed_once_until_release() -> void:
	var view := _mount()
	await _settle()
	var header: Button = _button(view,"page:0")
	var presses: Array = []
	header.pressed.connect(func() -> void: presses.append(true))
	header.grab_focus()
	assert_true(view.handle_modal_input(_pad(JOY_BUTTON_A)))
	assert_true(view.handle_modal_input(_pad(JOY_BUTTON_A)))
	assert_eq(presses.size(),1,"one physical edge cannot also execute mapped accept")
	view.handle_modal_input(_pad(JOY_BUTTON_A,false))
	view.handle_modal_input(_pad(JOY_BUTTON_A))
	assert_eq(presses.size(),2)

func test_shoulders_and_trigger_edges_change_local_pages_without_commands() -> void:
	var view := _mount()
	var commands: Array = []
	view.profile_apply_requested.connect(func(value: Dictionary) -> void: commands.append(value))
	view.profile_save_requested.connect(func(value: Dictionary) -> void: commands.append(value))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_RIGHT_SHOULDER))
	assert_eq(view.get("_page"),1)
	view.handle_modal_input(_pad(JOY_BUTTON_RIGHT_SHOULDER))
	assert_eq(view.get("_page"),1)
	var trigger := InputEventJoypadMotion.new()
	trigger.axis = JOY_AXIS_TRIGGER_RIGHT
	trigger.axis_value = 1.0
	view.handle_modal_input(trigger)
	assert_eq(view.get("_subpage"),1)
	view.handle_modal_input(trigger)
	assert_eq(view.get("_subpage"),1)
	trigger.axis_value = 0.0
	view.handle_modal_input(trigger)
	trigger.axis_value = 1.0
	view.handle_modal_input(trigger)
	assert_eq(view.get("_subpage"),2)
	assert_eq(commands.size(),0)

func test_order_move_cancel_restores_ids_and_accept_emits_a_preview_only() -> void:
	var view := _mount()
	var previews: Array = []
	var applies: Array = []
	view.preview_requested.connect(func(value: Dictionary) -> void: previews.append(value.duplicate(true)))
	view.profile_apply_requested.connect(func(value: Dictionary) -> void: applies.append(value))
	view.call("_switch_page",1)
	view.call("_switch_subpage",4)
	await _settle()
	_button(view,"card:card_0001").grab_focus()
	var before: Dictionary = view.get_draft_selection()
	view.handle_modal_input(_pad(JOY_BUTTON_Y))
	view.handle_modal_input(_action("ui_right"))
	assert_eq(view.get_draft_selection()["cards"][1]["occurrence_id"],"card_0001")
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	assert_eq(view.get_draft_selection(),before)
	assert_eq(previews.size(),0)
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_Y,false))
	_button(view,"card:card_0001").grab_focus()
	view.handle_modal_input(_pad(JOY_BUTTON_Y))
	view.handle_modal_input(_action("ui_right"))
	view.handle_modal_input(_pad(JOY_BUTTON_A))
	assert_eq(previews.size(),1)
	assert_eq(previews[0]["selection"]["cards"][0]["occurrence_id"],"card_0002")
	assert_eq(previews[0]["selection"]["cards"][1]["occurrence_id"],"card_0001")
	assert_eq(applies.size(),0)

func test_dirty_back_dialog_traps_focus_and_does_not_apply() -> void:
	var view := _mount()
	var previews: Array = []
	var closes: Array = []
	var applies: Array = []
	view.preview_requested.connect(func(value: Dictionary) -> void: previews.append(value))
	view.closed.connect(func() -> void: closes.append(true))
	view.profile_apply_requested.connect(func(value: Dictionary) -> void: applies.append(value))
	await _settle()
	_button(view,"instance:"+FIXTURE.FIRST).grab_focus()
	view.call("_choose_instance",FIXTURE.FIRST)
	view.receive_preview(FIXTURE.preview_for(previews[0]))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	await _settle()
	assert_eq(view.focus_key(),"discard:no")
	view.handle_modal_input(_action("ui_down"))
	assert_eq(view.focus_key(),"discard:yes")
	view.handle_modal_input(_pad(JOY_BUTTON_B,false))
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	await _settle()
	assert_eq(view.focus_key(),"instance:"+FIXTURE.FIRST)
	assert_true(view.is_dirty())
	assert_eq(closes.size(),0)
	assert_eq(applies.size(),0)

func test_detail_actions_stay_inside_scroll_and_cannot_activate_underlying_apply() -> void:
	var view := _mount()
	var source: Dictionary = FIXTURE.fixture()
	for index: int in 16:
		source["technique_rows"][0]["condition_options"].append({"option_id":"c"+str(index),"label":"条件 "+str(index),"enabled":true,"reason":""})
	view.configure(source)
	await _settle()
	view.call("_card_detail",source["applied_selection"]["cards"][0])
	await _settle()
	var content := view.get("_detail_content") as Control
	assert_true(content.get_parent() is ScrollContainer)
	assert_true(content.is_ancestor_of(_button(view,"condition:c15")))
	for control: Control in view.call("_focus_candidates"):
		assert_true((view.get("_dialog") as Control).is_ancestor_of(control))
	_button(view,"condition:c15").grab_focus()
	view.handle_modal_input(_action("ui_up"))
	assert_true(view.focus_key().begins_with("condition:"))

func test_capture_restore_recovers_scrolled_instance_focus_without_action() -> void:
	var source: Dictionary = FIXTURE.fixture()
	for index: int in range(3,51):
		var row: Dictionary = source["instance_rows"][0].duplicate(true)
		row["instance_id"] = "equip.player.i%019d" % index
		row["distinguishing_label"] = str(index)
		source["instance_rows"].append(row)
	var view := _mount(source)
	await _settle()
	var last: String = "instance:equip.player.i%019d" % 50
	view.call("_focus",last)
	await _settle()
	var session: Dictionary = view.capture_session()
	assert_gt(session["scroll_anchors"]["inventory"],0)
	var restored := _mount(source)
	var presses: Array = []
	restored.profile_apply_requested.connect(func(value: Dictionary) -> void: presses.append(value))
	restored.restore_session(session)
	await _settle()
	assert_eq(restored.focus_key(),last)
	assert_gt(restored.capture_session()["scroll_anchors"]["inventory"],0)
	assert_eq(presses.size(),0)

func test_coalesced_public_restores_keep_latest_anchors_until_the_correct_tree_is_ready() -> void:
	var source: Dictionary = FIXTURE.fixture()
	for index: int in range(3,51):
		var row: Dictionary = source["instance_rows"][0].duplicate(true)
		row["instance_id"] = "equip.player.i%019d" % index
		source["instance_rows"].append(row)
	var view := _mount(source)
	var intents: Array = []
	for signal_name: String in ["preview_requested","profile_save_requested","profile_apply_requested","profile_delete_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: intents.append(request))
	var first: Dictionary = view.capture_session()
	first["focus_key"] = "instance:equip.player.i%019d" % 50
	first["scroll_anchors"] = {"inventory":73}
	view.restore_session(first)
	var latest: Dictionary = first.duplicate(true)
	latest["focus_key"] = "instance:equip.player.i%019d" % 49
	latest["scroll_anchors"] = {"inventory":51}
	view.restore_session(latest)
	assert_eq(view.capture_session()["scroll_anchors"],latest["scroll_anchors"],
		"capture before layout must not replace explicitly restored anchors with the old tree's zero")
	await _settle()
	assert_eq(view.focus_key(),latest["focus_key"],
		"the superseded ready-tree callback cannot consume the latest focus request")
	assert_gt(view.capture_session()["scroll_anchors"]["inventory"],0)
	assert_eq(view.get_draft_selection(),latest["selection"])
	assert_eq(intents.size(),0,"restoration is local and does not activate a focused control")

func _dialog_text(view: BuildWorkspaceView) -> String:
	var dialogue := view.get("_dialog") as Control
	var lines := PackedStringArray()
	for node: Node in dialogue.find_children("*","Label",true,false):
		lines.append((node as Label).text)
	return "\n".join(lines)

func test_y_inspects_focused_mindlaw_technique_and_manual_without_stale_equipment_or_mutation() -> void:
	var source: Dictionary = FIXTURE.capture_fixture()
	var before_source: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var before_draft: Dictionary = view.get_draft_selection()
	var intents: Array = []
	for signal_name: String in ["preview_requested","profile_save_requested","profile_apply_requested","profile_delete_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: intents.append(request))
	await _settle()
	for sample: Array in [[1,1,"mindlaw:mindlaw.shouxi","守息诀","护气式护盾+2"],[1,3,"technique:skill.support.huqishi","护气式","自身刷新护盾"],[0,0,"stack:item.manual.huqishi","护气式诀","持有 1"]]:
		var session: Dictionary = view.capture_session()
		session["page"] = sample[0]
		session["subpage"] = sample[1]
		session["filter_id"] = "典籍" if sample[0] == 0 else "全部"
		session["selected_instance_id"] = FIXTURE.FIRST
		session["focus_key"] = sample[2]
		view.restore_session(session)
		await _settle()
		view.handle_modal_input(_pad(JOY_BUTTON_Y))
		await _settle()
		assert_eq(view.focus_key(),"detail:read")
		var text: String = _dialog_text(view)
		assert_true(text.contains(sample[3]),"Y must inspect the focused source label")
		assert_true(text.contains(sample[4]),"Y must expose source effects or the manual quantity")
		assert_false(text.contains("旧铁剑"),"stale equipment cannot replace another page's detail")
		assert_false(text.contains("[supported]"),"schema capability tokens are not player-facing copy")
		view.handle_modal_input(_pad(JOY_BUTTON_Y,false))
		if sample[2] == "mindlaw:mindlaw.shouxi":
			view.handle_modal_input(_pad(JOY_BUTTON_A))
			assert_eq(view.focus_key(),"dialog:back","a learned mindlaw has no learning action to execute")
			view.handle_modal_input(_pad(JOY_BUTTON_A,false))
		view.handle_modal_input(_pad(JOY_BUTTON_B))
		await _settle()
		view.handle_modal_input(_pad(JOY_BUTTON_B,false))
	assert_eq(view.get_draft_selection(),before_draft)
	assert_eq(source,before_source)
	assert_eq(intents.size(),0,"reading does not stage or commit a build or learning action")

func test_controller_reads_long_manual_with_bounded_scroll_and_focuses_action_without_executing_it() -> void:
	var source: Dictionary = FIXTURE.fixture()
	var lines := PackedStringArray()
	for index: int in 48:
		lines.append("合成正文 %02d：只用于验证手柄滚动，不代表学习条件。" % index)
	source["stack_rows"][0]["learn"]["reason"] = "\n".join(lines)
	var view := _mount(source)
	var learned: Array = []
	view.learning_requested.connect(func(request: Dictionary) -> void: learned.append(request))
	var before_draft: Dictionary = view.get_draft_selection()
	var session: Dictionary = view.capture_session()
	session["filter_id"] = "典籍"
	session["focus_key"] = "stack:item.manual.huqishi"
	view.restore_session(session)
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_Y))
	await _settle()
	assert_eq(view.focus_key(),"detail:read")
	assert_eq(view.capture_session()["scroll_anchors"]["detail"],0)
	view.handle_modal_input(_action("ui_up"))
	assert_eq(view.capture_session()["scroll_anchors"]["detail"],0,"up at the top stays bounded")
	for index: int in 4: view.handle_modal_input(_action("ui_down"))
	var scrolled: int = view.capture_session()["scroll_anchors"]["detail"]
	assert_gt(scrolled,0,"direction input must read beyond the initial text viewport")
	assert_eq(view.focus_key(),"detail:read")
	var scroll := view.get("_detail_scroll") as ScrollContainer
	var extent: float = scroll.get_v_scroll_bar().max_value-scroll.get_v_scroll_bar().page
	assert_lte(float(scrolled),extent)
	for index: int in 80: view.handle_modal_input(_action("ui_down"))
	assert_lte(float(view.capture_session()["scroll_anchors"]["detail"]),extent,"down cannot escape the content extent")
	view.handle_modal_input(_pad(JOY_BUTTON_A))
	assert_eq(view.focus_key(),"learn:item.manual.huqishi")
	assert_eq(learned.size(),0,"A from reading focuses an action, without executing it")
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	await _settle()
	assert_eq(view.focus_key(),"stack:item.manual.huqishi")
	assert_eq(view.get_draft_selection(),before_draft)
	assert_eq(view.capture_session()["name"],session["name"])
	assert_eq(learned.size(),0)

func test_focus_inspection_is_local_and_cannot_replace_the_picked_reorder_identity() -> void:
	var source: Dictionary = FIXTURE.capture_fixture()
	var before_source: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var before_draft: Dictionary = view.get_draft_selection()
	var intents: Array = []
	for signal_name: String in ["preview_requested","profile_save_requested","profile_apply_requested","profile_delete_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: intents.append(request))
	await _settle()
	for sample: Array in [[1,"mindlaw:mindlaw.shouxi","护气式护盾+2"],[3,"technique:skill.support.huqishi","自身刷新护盾"]]:
		var session: Dictionary = view.capture_session()
		session["page"] = 1
		session["subpage"] = sample[0]
		session["focus_key"] = sample[1]
		view.restore_session(session)
		await _settle()
		var context := view.get("_context_body") as Control
		var lines := PackedStringArray()
		for node: Node in context.find_children("*","Label",true,false): lines.append((node as Label).text)
		assert_true("\n".join(lines).contains(sample[2]),"focused source effects must be visible without a dialog")
		assert_null(view.get("_dialog"))
	assert_eq(view.get_draft_selection(),before_draft)
	assert_eq(source,before_source)
	assert_eq(intents.size(),0,"inspection cannot stage, preview, learn or apply")
	var deck_session: Dictionary = view.capture_session()
	deck_session["subpage"] = 4
	deck_session["focus_key"] = "card:card_0001"
	view.restore_session(deck_session)
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_Y))
	await _settle()
	_button(view,"card:card_0002").grab_focus()
	assert_eq(view.get("_selected_card"),"card_0001","inspection cannot replace the picked identity")
	assert_eq(view.get("_inspected_card"),"card_0002")
	view.handle_modal_input(_action("ui_right"))
	assert_eq(view.get_draft_selection()["cards"][1]["occurrence_id"],"card_0001")
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	await _settle()
	assert_eq(view.get_draft_selection(),before_draft)
	assert_eq(intents.size(),0,"cancel restores only the local order")

func test_valid_technique_preview_is_visible_in_context_detail_and_card_without_replacing_applied_facts() -> void:
	var source: Dictionary = FIXTURE.capture_fixture()
	var before_source: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = []
	var commands: Array = []
	view.preview_requested.connect(func(request: Dictionary) -> void: previews.append(request))
	for signal_name: String in ["profile_save_requested","profile_apply_requested","profile_delete_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: commands.append(request))
	await _settle()
	var session: Dictionary = view.capture_session()
	session["profile_id"] = source["profile_rows"][1]["profile_id"]
	session["selection"] = source["profile_rows"][1]["selection"].duplicate(true)
	session["page"] = 1
	session["subpage"] = 0
	session["focus_key"] = "profile:"+session["profile_id"]
	view.restore_session(session)
	await _settle()
	_assert_fact_column_width(view,"profile_context")
	session = view.capture_session()
	session["page"] = 2
	session["focus_key"] = "page:2"
	view.restore_session(session)
	await _settle()
	_assert_fact_column_width(view,"character")
	_assert_fact_column_width(view,"character_sources")
	session = view.capture_session()
	session["page"] = 1
	session["subpage"] = 3
	session["focus_key"] = "technique:skill.support.huqishi"
	view.restore_session(session)
	await _settle()
	view.request_preview()
	var change := {"technique_id":"skill.support.huqishi","stat_changes":[{"key":"startup_ticks","label":"起手","unit":"刻","before":12,"after":14,"delta":2},{"key":"shield_amount","label":"护盾","unit":"","before":8,"after":12,"delta":4}],"effect_sources":[{"effect_id":"synthetic.preview.huqi","label":"合成预览来源","description":"草稿护气来源说明","source_id":"mindlaw.shouxi","condition_label":"主修时","budget_label":"静态修正","source_kind":"mindlaw","support_status":"supported"}]}
	var response: Dictionary = FIXTURE.preview_for(previews.back())
	response["technique_changes"] = [change]
	view.receive_preview(response)
	await _settle()
	var comparison := "起手  12 → 14  +2刻"
	assert_true(_persistent_context_text(view).contains(comparison))
	assert_true(_persistent_context_text(view).contains("护盾  8 → 12  +4"))
	assert_true(_persistent_context_text(view).contains("草稿护气来源说明"))
	view.handle_modal_input(_pad(JOY_BUTTON_Y))
	await _settle()
	assert_true(_dialog_text(view).contains(comparison),"Y detail must use the same accepted comparison")
	assert_true(_dialog_text(view).contains("草稿护气来源说明"))
	view.handle_modal_input(_pad(JOY_BUTTON_Y,false))
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_B,false))
	session = view.capture_session()
	session["subpage"] = 4
	session["focus_key"] = "card:card_0003"
	view.restore_session(session)
	await _settle()
	assert_false(_persistent_context_text(view).contains(comparison),"local restoration invalidates the old preview")
	view.request_preview()
	response = FIXTURE.preview_for(previews.back())
	response["technique_changes"] = [change]
	view.receive_preview(response)
	await _settle()
	assert_true(_persistent_context_text(view).contains(comparison),"the matching occurrence must show its technique comparison")
	assert_true(_persistent_context_text(view).contains("草稿护气来源说明"))
	view.request_preview()
	await _settle()
	assert_false(_persistent_context_text(view).contains(comparison),"a pending replacement cannot display the previous comparison")
	response = FIXTURE.preview_for(previews.back())
	response["technique_changes"] = [change]
	response["base_binding"] = "wrong-base"
	view.receive_preview(response)
	await _settle()
	assert_false(_persistent_context_text(view).contains(comparison),"wrong binding cannot admit comparison rows")
	for status: String in ["invalid","stale"]:
		view.request_preview()
		response = FIXTURE.preview_for(previews.back())
		response["technique_changes"] = [change]
		response["status"] = status
		view.receive_preview(response)
		await _settle()
		assert_false(_persistent_context_text(view).contains(comparison),status+" comparisons must be hidden")
		assert_false(_persistent_context_text(view).contains("草稿护气来源说明"))
	assert_eq(view.get("_projection"),before_source,"preview rendering cannot replace applied workspace facts")
	assert_eq(source,before_source)
	assert_eq(view.get_draft_selection(),source["profile_rows"][1]["selection"])
	assert_eq(commands.size(),0,"reading comparisons cannot learn, save, apply, delete or unlock")

func _persistent_context_text(view: BuildWorkspaceView) -> String:
	var context := view.get("_context_body") as Control
	var lines := PackedStringArray()
	for node: Node in context.find_children("*","Label",true,false): lines.append((node as Label).text)
	return "\n".join(lines)

func _assert_fact_column_width(view: BuildWorkspaceView, key: String) -> void:
	var found := false
	for node: Node in view.find_children("*","ScrollContainer",true,false):
		if node.get_meta("build_scroll_key","") != key: continue
		found = true
		var facts := node.get_child(0) as Control
		assert_gte(facts.size.x,180.0,key+" must use its available fact column")
		for label: Node in facts.find_children("*","Label",true,false):
			assert_gte((label as Label).size.x,96.0,key+" cannot wrap a source fact one character per line")
	assert_true(found,"expected fact viewport "+key)

func test_source_minus_glyph_is_normalized_only_in_rendered_context_buttons_and_details() -> void:
	var source: Dictionary = FIXTURE.capture_fixture()
	var negative: Dictionary = {}
	for row: Dictionary in source["instance_rows"]:
		for effect: Dictionary in row["affix_rows"]:
			if effect["description"].contains("防御−5"): negative = effect.duplicate(true)
	assert_false(negative.is_empty(),"use the actual retained synthetic boot-affix DTO text")
	source["profile_rows"][1]["name"] = "轻缝 · "+negative["description"]
	var before_source: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = []
	var commands: Array = []
	view.preview_requested.connect(func(request: Dictionary) -> void: previews.append(request))
	for signal_name: String in ["profile_save_requested","profile_apply_requested","profile_delete_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: commands.append(request))
	await _settle()
	var session: Dictionary = view.capture_session()
	session["page"] = 1
	session["subpage"] = 0
	session["profile_id"] = source["profile_rows"][1]["profile_id"]
	session["name"] = source["profile_rows"][1]["name"]
	session["selection"] = source["profile_rows"][1]["selection"].duplicate(true)
	session["selection"]["equipment_by_slot"]["feet"] = negative["source_id"]
	session["focus_key"] = "profile:"+session["profile_id"]
	view.restore_session(session)
	await _settle()
	assert_true(_button(view,session["focus_key"]).text.contains("防御-5"))
	assert_false(_button(view,session["focus_key"]).text.contains("−"))
	assert_eq(view.capture_session()["name"],source["profile_rows"][1]["name"],"display adaptation must not rewrite the editable name")
	session = view.capture_session()
	session["page"] = 2
	session["focus_key"] = "page:2"
	view.restore_session(session)
	await _settle()
	view.request_preview()
	var response: Dictionary = FIXTURE.preview_for(previews.back())
	response["effect_sources"] = [negative]
	var before_response: Dictionary = response.duplicate(true)
	view.receive_preview(response)
	await _settle()
	assert_true(_rendered_labels_text(view).contains("防御-5"),"the actual source effect must be readable in persistent context")
	assert_false(_rendered_labels_text(view).contains("−"))
	view.handle_modal_input(_pad(JOY_BUTTON_Y))
	await _settle()
	assert_true(_dialog_text(view).contains("防御-5"))
	assert_false(_dialog_text(view).contains("−"))
	assert_eq(source,before_source)
	assert_eq(response,before_response)
	assert_true(source["profile_rows"][1]["name"].contains("−"))
	assert_true(response["effect_sources"][0]["description"].contains("防御−5"))
	assert_eq(view.get("_projection"),before_source)
	assert_eq(commands.size(),0)

func test_card_a_detail_reads_complete_current_draft_and_option_facts_without_editing_the_occurrence() -> void:
	var source: Dictionary = FIXTURE.capture_fixture()
	var before_source: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = []
	var commands: Array = []
	view.preview_requested.connect(func(request: Dictionary) -> void: previews.append(request))
	for signal_name: String in ["profile_save_requested","profile_apply_requested","profile_delete_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: commands.append(request))
	await _settle()
	var session: Dictionary = view.capture_session()
	session["page"] = 1
	session["subpage"] = 4
	session["selection"] = source["profile_rows"][1]["selection"].duplicate(true)
	session["focus_key"] = "card:card_0003"
	view.restore_session(session)
	await _settle()
	view.request_preview()
	var response: Dictionary = FIXTURE.preview_for(previews.back())
	response["technique_changes"] = [{"technique_id":"skill.support.huqishi","stat_changes":[{"key":"startup_ticks","label":"起手","unit":"刻","before":12,"after":14,"delta":2},{"key":"shield_amount","label":"护盾","unit":"","before":8,"after":10,"delta":2}],"effect_sources":source["mindlaw_rows"][1]["effect_rows"].duplicate(true)}]
	view.receive_preview(response)
	await _settle()
	var before_draft: Dictionary = view.get_draft_selection()
	view.handle_modal_input(_pad(JOY_BUTTON_A))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_A,false))
	assert_eq(view.focus_key(),"detail:read")
	var text: String = _dialog_text(view)
	for fact: String in ["当前 → 草稿","起手  12 → 14  +2刻","护盾  8 → 10  +2","草稿出手","气耗 6","起手后为自身刷新护盾","出手条件","无额外条件"]:
		assert_true(text.contains(fact),"card-local detail must expose "+fact)
	assert_false(text.contains("目标选择"),"self-support without target options needs no empty target section")
	for index: int in 6: view.handle_modal_input(_action("ui_down"))
	assert_gt(view.capture_session()["scroll_anchors"]["detail"],0,"controller reading must reach the full card-local facts")
	view.handle_modal_input(_pad(JOY_BUTTON_A))
	assert_eq(view.focus_key(),"card:remove","reading A focuses the first action without executing it")
	view.handle_modal_input(_pad(JOY_BUTTON_A,false))
	assert_eq(view.get_draft_selection(),before_draft)
	assert_eq(view.get("_selected_card"),"card_0003")
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_B,false))
	assert_eq(view.focus_key(),"card:card_0003")
	view.handle_modal_input(_pad(JOY_BUTTON_Y))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_Y,false))
	assert_eq(view.get("_selected_card"),"card_0003","Y still picks the inspected occurrence for reorder")
	assert_eq(view.get("_reorder_backup"),before_draft["cards"])
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	await _settle()
	assert_eq(view.get_draft_selection(),before_draft)
	assert_eq(previews.size(),1,"reading and cancelling pickup do not request a new draft")
	assert_eq(commands.size(),0)
	assert_eq(source,before_source)
	assert_eq(view.get("_projection"),before_source)

func _rendered_labels_text(scope: Node) -> String:
	var lines := PackedStringArray()
	for node: Node in scope.find_children("*","Label",true,false): lines.append((node as Label).text)
	return "\n".join(lines)

func _press_control(view: BuildWorkspaceView, key: String) -> void:
	var button: Button = _button(view,key)
	assert_not_null(button,"expected actual control "+key)
	if button == null: return
	view.call("_focus",key)
	await _settle()
	assert_eq(view.focus_key(),key)
	view.handle_modal_input(_pad(JOY_BUTTON_A))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_A,false))

func test_controller_clears_either_mindlaw_and_swaps_roles_in_one_preview_without_applying() -> void:
	var source: Dictionary = FIXTURE.progression_fixture()
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = []
	var commits: Array = []
	view.preview_requested.connect(func(request: Dictionary) -> void:
		previews.append(request.duplicate(true))
		view.receive_preview(FIXTURE.preview_for(request)))
	for signal_name: String in ["profile_save_requested","profile_apply_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: commits.append(request))
	await _settle()
	var session: Dictionary = view.capture_session()
	session["page"] = 1
	session["subpage"] = 1
	session["focus_key"] = "mindlaw:sub"
	view.restore_session(session)
	await _settle()
	for key: String in ["mindlaw:main","mindlaw:sub","mindlaw:swap","mindlaw:clear"]:
		var button: Button = _button(view,key)
		assert_not_null(button)
		assert_lte(button.get_global_rect().end.x,640.0)
		assert_lte(button.get_global_rect().end.y,360.0)
	await _press_control(view,"mindlaw:sub")
	await _press_control(view,"mindlaw:clear")
	assert_eq(view.get_draft_selection()["sub_mindlaw_id"],"")
	assert_eq(previews.size(),1)
	assert_true(_button(view,"mindlaw:clear").disabled)
	await _press_control(view,"mindlaw:main")
	await _press_control(view,"mindlaw:clear")
	assert_eq(view.get_draft_selection()["main_mindlaw_id"],"","empty main is an admitted selection, not a new rule")
	assert_eq(previews.size(),2)
	await _press_control(view,"mindlaw:mindlaw.tiebushan")
	await _press_control(view,"mindlaw:swap")
	assert_eq(view.get_draft_selection()["main_mindlaw_id"],"")
	assert_eq(view.get_draft_selection()["sub_mindlaw_id"],"mindlaw.tiebushan")
	assert_eq(previews.size(),4,"explicit swap with an empty role emits one preview")
	await _press_control(view,"mindlaw:mindlaw.tiebushan")
	assert_eq(view.get_draft_selection()["main_mindlaw_id"],"mindlaw.tiebushan")
	assert_eq(view.get_draft_selection()["sub_mindlaw_id"],"")
	assert_eq(previews.size(),5,"choosing the opposite law moves it atomically")
	await _press_control(view,"mindlaw:mindlaw.tiebushan")
	assert_eq(previews.size(),5,"choosing the assigned law is a no-op")
	await _press_control(view,"mindlaw:sub")
	await _press_control(view,"mindlaw:mindlaw.shouxi")
	await _press_control(view,"mindlaw:main")
	await _press_control(view,"mindlaw:mindlaw.shouxi")
	assert_eq(view.get_draft_selection()["main_mindlaw_id"],"mindlaw.shouxi")
	assert_eq(view.get_draft_selection()["sub_mindlaw_id"],"mindlaw.tiebushan")
	assert_eq(previews.size(),7,"a populated role exchange never emits a duplicate-role intermediate")
	for request: Dictionary in previews:
		var chosen: Dictionary = request["selection"]
		assert_true(chosen["main_mindlaw_id"].is_empty() or chosen["main_mindlaw_id"] != chosen["sub_mindlaw_id"])
	assert_eq(commits.size(),0)
	assert_eq(source,before)
	assert_eq(view.get("_projection"),before)

func test_controller_changes_exclusive_branch_and_deselects_without_unlocking_or_applying() -> void:
	var source: Dictionary = FIXTURE.progression_fixture()
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = []
	var mutations: Array = []
	view.preview_requested.connect(func(request: Dictionary) -> void:
		previews.append(request.duplicate(true))
		view.receive_preview(FIXTURE.preview_for(request)))
	for signal_name: String in ["profile_apply_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: mutations.append(request))
	await _settle()
	var session: Dictionary = view.capture_session()
	session["page"] = 1
	session["subpage"] = 2
	session["focus_key"] = "node:meridian.qinghe.xingqi"
	view.restore_session(session)
	await _settle()
	await _press_control(view,"node:meridian.qinghe.xingqi")
	assert_eq(previews.size(),0,"graph root is never a selected branch")
	await _press_control(view,"node:meridian.qinghe.tongxing")
	assert_eq(view.get_draft_selection()["meridian_node_ids"],["meridian.qinghe.tongxing"])
	await _press_control(view,"node:meridian.qinghe.guizang")
	assert_eq(view.get_draft_selection()["meridian_node_ids"],["meridian.qinghe.guizang"])
	await _press_control(view,"node:meridian.qinghe.guizang")
	assert_eq(view.get_draft_selection()["meridian_node_ids"],[])
	assert_eq(previews.size(),3)
	assert_eq(mutations.size(),0)
	assert_eq(source,before)
	assert_eq(view.get("_projection"),before)

func test_equipment_summary_shows_gain_cost_and_overflow_without_unchanged_rows_or_stale_values() -> void:
	var source: Dictionary = FIXTURE.fixture()
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = []
	view.preview_requested.connect(func(request: Dictionary) -> void: previews.append(request))
	await _settle()
	await _press_control(view,"instance:"+FIXTURE.SECOND)
	var response: Dictionary = FIXTURE.preview_for(previews.back())
	response["stat_changes"] = [{"key":"attack","label":"攻击","unit":"","before":12,"after":12,"delta":0},{"key":"defense","label":"防御","unit":"","before":20,"after":15,"delta":-5},{"key":"evasion","label":"闪避","unit":"","before":4,"after":6,"delta":2},{"key":"speed","label":"身法","unit":"","before":14,"after":15,"delta":1}]
	view.receive_preview(response)
	await _settle()
	var text: String = (view.get("_instance_summary") as Label).text
	assert_true(text.contains("闪避  4 → 6  +2"))
	assert_true(text.contains("防御  20 → 15  -5"),"a positive change cannot hide the cost")
	assert_true(text.contains("另 1 项，Y 详情"),"bounded summary explicitly discloses omitted changes")
	assert_false(text.contains("攻击"),"unchanged alphabetic rows do not consume the summary")
	view.handle_modal_input(_pad(JOY_BUTTON_Y))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_Y,false))
	assert_true(_dialog_text(view).contains("身法  14 → 15  +1"),"Y reveals the change omitted from the bounded equipment summary")
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_B,false))
	# Exactly the ordinary two-sign boot tradeoff must fit without an overflow claim.
	view.request_preview()
	response = FIXTURE.preview_for(previews.back())
	response["stat_changes"] = [{"key":"attack","label":"攻击","unit":"","before":12,"after":12,"delta":0},{"key":"defense","label":"防御","unit":"","before":20,"after":15,"delta":-5},{"key":"speed","label":"身法","unit":"","before":14,"after":15,"delta":1}]
	view.receive_preview(response)
	await _settle()
	text = (view.get("_instance_summary") as Label).text
	assert_true(text.contains("身法  14 → 15  +1"))
	assert_true(text.contains("防御  20 → 15  -5"))
	assert_false(text.contains("另 "))
	view.request_preview()
	await _settle()
	assert_false((view.get("_instance_summary") as Label).text.contains("20 → 15"),"pending comparison cannot display the previous cost")
	response["request_id"] = "retired"
	view.receive_preview(response)
	await _settle()
	assert_false((view.get("_instance_summary") as Label).text.contains("20 → 15"))
	assert_eq(source,before)
	assert_eq(view.get("_projection"),before)

func test_compact_timing_uses_admitted_rate_and_secondary_details_keep_raw_source_and_card_options() -> void:
	var source: Dictionary = FIXTURE.progression_fixture()
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var commands: Array = []
	var previews: Array = []
	view.preview_requested.connect(func(request: Dictionary) -> void: previews.append(request))
	for signal_name: String in ["profile_save_requested","profile_apply_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: commands.append(request))
	await _settle()
	var session: Dictionary = view.capture_session()
	session["page"] = 1
	session["subpage"] = 3
	session["focus_key"] = "technique:skill.support.huqishi"
	view.restore_session(session)
	await _settle()
	var text: String = _persistent_context_text(view)
	for fact: String in ["气耗 6","自身护盾 10","起手 约0.20秒","生效 约0.02秒","收势 约0.30秒","当前身法，不含爆发"]: assert_true(text.contains(fact),fact)
	for debug_fact: String in ["来源模拟步频","速度缩放前","合成完整来源预算标识"]: assert_false(text.contains(debug_fact),debug_fact+" belongs in complete details")
	view.request_preview()
	var response: Dictionary = FIXTURE.preview_for(previews.back())
	response["technique_changes"] = [{"technique_id":"skill.support.huqishi","stat_changes":[{"key":"source_tick_rate_hz","label":"来源模拟步频","unit":"刻/秒","before":60,"after":60,"delta":0},{"key":"source_startup_ticks","label":"来源速度起手（不含爆发）","unit":"刻","before":12,"after":15,"delta":3},{"key":"shield_amount","label":"护盾","unit":"","before":10,"after":14,"delta":4}],"effect_sources":[]}]
	view.receive_preview(response)
	await _settle()
	text = _persistent_context_text(view)
	assert_true(text.contains("起手  约0.20 → 0.25秒"),"draft seconds use both admitted source rates")
	assert_true(text.contains("护盾  10 → 14  +4"))
	assert_false(text.contains("来源模拟步频"))
	view.handle_modal_input(_pad(JOY_BUTTON_Y))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_Y,false))
	text = _dialog_text(view)
	for fact: String in ["气耗 6","自身护盾 14","起手 约0.25秒","当前 → 草稿"]: assert_true(text.contains(fact),fact)
	for debug_fact: String in ["来源模拟步频","速度缩放前","合成完整来源预算标识"]: assert_false(text.contains(debug_fact),debug_fact+" is secondary, not the default detail")
	assert_false(text.contains("60 → 60"),"unchanged frequency is not a comparison")
	await _press_control(view,"detail:sources")
	text = _dialog_text(view)
	for fact: String in ["来源模拟步频  60刻/秒","来源配置起手（速度缩放前）  12刻","来源速度起手（不含爆发）  12刻","合成完整来源预算标识"]: assert_true(text.contains(fact),fact)
	assert_true(text.contains("来源速度起手（不含爆发）  12 → 15  +3刻"),"secondary details retain the exact supplied comparison ticks and delta")
	assert_false(text.contains("60 → 60"))
	view.handle_modal_input(_pad(JOY_BUTTON_B))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_B,false))
	session = view.capture_session()
	session["subpage"] = 4
	session["focus_key"] = "card:card_0003"
	view.restore_session(session)
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_A))
	await _settle()
	view.handle_modal_input(_pad(JOY_BUTTON_A,false))
	text = _dialog_text(view)
	for fact: String in ["气耗 6","无额外条件"]: assert_true(text.contains(fact),fact)
	assert_false(text.contains("目标选择"))
	assert_false(text.contains("来源模拟步频"))
	await _press_control(view,"detail:sources")
	text = _dialog_text(view)
	for fact: String in ["来源模拟步频  60刻/秒","来源速度收势（不含爆发）  18刻","合成完整来源预算标识"]: assert_true(text.contains(fact),fact)
	assert_eq(commands.size(),0,"reading summaries and full details never stages or commits a build")
	assert_eq(previews.size(),1,"only the explicitly requested preview was emitted")
	assert_eq(source,before)
	assert_eq(view.get("_projection"),before)
	var no_rate: Dictionary = FIXTURE.progression_fixture()
	no_rate["technique_rows"][2]["stat_rows"].remove_at(0)
	var fallback := _mount(no_rate)
	await _settle()
	session = fallback.capture_session()
	session["page"] = 1
	session["subpage"] = 3
	session["focus_key"] = "technique:skill.support.huqishi"
	fallback.restore_session(session)
	await _settle()
	text = _persistent_context_text(fallback)
	assert_true(text.contains("起手 12刻"))
	assert_false(text.contains("秒"),"missing source rate never invents a 60 Hz conversion")

func test_unchanged_move_card_detail_is_compact_and_raw_rows_remain_controller_accessible() -> void:
	# Explicit presentation-only input; no real skill grant, resolver or save.
	var source: Dictionary = FIXTURE.progression_fixture()
	var move: Dictionary = source["technique_rows"][2]
	move["technique_id"] = "skill.lightness.synthetic"
	move["source_skill_id"] = move["technique_id"]
	move["label"] = "合成跨障牌"
	move["category_id"] = "move"
	# Real QG adapter shape: the schema retains one empty default option.
	move["target_options"] = [{"option_id":"","label":"","enabled":true,"reason":""}]
	move["condition_options"] = []
	move["effect_rows"] = [{"effect_id":"synthetic:link","label":"跨障","description":"沿已知连接跨越","source_id":move["technique_id"],"source_kind":"technique","support_status":"supported","condition_label":"合成条件","budget_label":"合成来源预算"}]
	for index: int in range(move["stat_rows"].size()-1,-1,-1):
		if move["stat_rows"][index]["key"] == "shield_amount": move["stat_rows"].remove_at(index)
	move["stat_rows"].append({"key":"range_cells","label":"距离","unit":"格","value":3})
	move["stat_rows"].append({"key":"poise_damage","label":"削韧","unit":"","value":0})
	source["applied_selection"]["cards"][2]["technique_id"] = move["technique_id"]
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = []
	var commands: Array = []
	view.preview_requested.connect(func(request: Dictionary) -> void: previews.append(request))
	for signal_name: String in ["profile_save_requested","profile_apply_requested","learning_requested","meridian_unlock_requested"]:
		view.connect(signal_name,func(request: Dictionary) -> void: commands.append(request))
	await _settle()
	var session: Dictionary = view.capture_session()
	session["page"] = 1; session["subpage"] = 4; session["focus_key"] = "card:card_0003"
	view.restore_session(session)
	await _settle()
	view.request_preview()
	var response: Dictionary = FIXTURE.preview_for(previews.back())
	var unchanged: Array = []
	for stat: Dictionary in move["stat_rows"]:
		unchanged.append({"key":stat["key"],"label":stat["label"],"unit":stat["unit"],"before":stat["value"],"after":stat["value"],"delta":0})
	response["technique_changes"] = [{"technique_id":move["technique_id"],"stat_changes":unchanged,"effect_sources":move["effect_rows"].duplicate(true)}]
	view.receive_preview(response)
	await _settle()
	var context_text: String = _persistent_context_text(view)
	for clutter: String in ["目标选择","出手条件","无额外条件"]: assert_false(context_text.contains(clutter),clutter+" is inapplicable in the card sidebar")
	await _press_control(view,"card:card_0003")
	var text: String = _dialog_text(view)
	for fact: String in ["气耗 6","距离 3格","起手 约0.20秒","沿已知连接跨越"]: assert_true(text.contains(fact),fact)
	assert_eq(text.count("沿已知连接跨越"),1,"the same authored and preview effect is not repeated")
	assert_null(_button(view,"policy:"),"an empty-ID-only target row must not create a blank policy button")
	for clutter: String in ["来源模拟步频","速度缩放前","当前 → 草稿","削韧","当前身法，不含爆发","目标选择","无需选择目标","出手条件","无额外条件","按本牌"]: assert_false(text.contains(clutter),clutter)
	await _press_control(view,"detail:sources")
	text = _dialog_text(view)
	assert_true(text.contains("来源模拟步频  60刻/秒"))
	assert_true(text.contains("削韧  0"),"secondary details preserve supplied zero-valued facts")
	assert_true(text.contains("合成来源预算"))
	assert_false(text.contains("60 → 60"))
	assert_eq(commands.size(),0)
	assert_eq(previews.size(),1)
	assert_eq(view.get_draft_selection(),source["applied_selection"])
	assert_eq(view.get("_projection"),before)
	assert_eq(source,before)
	# An empty default is still an actual choice when another policy exists.
	var mixed: Dictionary = source.duplicate(true)
	mixed["technique_rows"][2]["target_options"].append({"option_id":"nearest","label":"最近敌人","enabled":true,"reason":""})
	mixed["technique_rows"][2]["condition_options"] = [{"option_id":"wounded","label":"受伤时","enabled":true,"reason":""}]
	mixed["applied_selection"]["cards"][2]["target_option_id"] = "nearest"
	mixed["applied_selection"]["cards"][2]["condition_option_ids"] = ["wounded"]
	var mixed_before: Dictionary = mixed.duplicate(true)
	var choices := _mount(mixed)
	await _settle()
	var mixed_session: Dictionary = choices.capture_session()
	mixed_session["page"] = 1; mixed_session["subpage"] = 4; mixed_session["focus_key"] = "card:card_0003"
	choices.restore_session(mixed_session)
	await _settle()
	var chosen_text: String = _persistent_context_text(choices)
	for fact: String in ["目标选择","最近敌人","出手条件","受伤时"]: assert_true(chosen_text.contains(fact),fact)
	await _press_control(choices,"card:card_0003")
	assert_not_null(_button(choices,"policy:"),"the admitted default remains beside a named target policy")
	assert_eq(_button(choices,"policy:").text,"目标 · 默认")
	assert_not_null(_button(choices,"policy:nearest"))
	assert_not_null(_button(choices,"condition:wounded"))
	for fact: String in ["目标选择","最近敌人","出手条件","受伤时"]: assert_true(_dialog_text(choices).contains(fact),fact)
	assert_eq(choices.get_draft_selection(),mixed["applied_selection"])
	assert_eq(choices.get("_projection"),mixed_before)
	assert_eq(mixed,mixed_before)
