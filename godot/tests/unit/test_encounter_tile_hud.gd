extends GutTest
## Component fixtures measure the actual mounted controls/font and local UI
## lifecycle. Ordinary Main input and real receipts are separate native evidence.

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const FIELDS := "tile.qinghe.eastern_fields"
const WEST := "edge.qinghe.eastern_fields.west_bamboo"
const D01 := preload("res://game/battle/d01_encounter_readiness.gd")
const READINESS_VIEW := preload("res://game/battle/d01_encounter_readiness_view.tscn")


func _mount(tile_id: String = FIELDS, receipt: String = "", extra: Dictionary = {}) -> SkeletonEncounterTileScreen:
	var state := SkeletonGameState.new_hex_game(91)
	state["player_tile"] = tile_id # Explicit initial fixture, not a journey.
	var context := SkeletonMain.encounter_context(state, receipt)
	context["build_workspace_ready"] = true
	context["civil_clock"] = "08:33"
	if tile_id == FIELDS:
		var port := SkeletonEncounterTileCatalog.edge_port_for(context["template"], WEST)
		context["player_position"] = port["entry_position"].duplicate()
	for key: String in extra:
		context[key] = extra[key]
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	screen.enter(context)
	viewport.add_child(screen)
	screen.set_process(false)
	return screen


func _assert_header_zones(screen: SkeletonEncounterTileScreen) -> void:
	for name: String in ["Title", "Subtitle"]:
		var label := screen.get_node("%" + name) as Label
		assert_true(label.clip_text, name + " must bound unusually long future names")
		assert_eq(label.text_overrun_behavior, TextServer.OVERRUN_TRIM_ELLIPSIS)
		assert_gte(label.get_theme_font_size("font_size"), 9, "fit cannot come from shrinking the font")
		for child: Node in screen.get_node("Header").get_children():
			if child is Button and (child as Button).visible:
				assert_false(label.get_global_rect().intersects((child as Button).get_global_rect()),
					name + " is separate from actual visible " + child.name)
		var font := label.get_theme_font("font")
		assert_lte(font.get_height(label.get_theme_font_size("font_size")), label.size.y,
			"actual bundled role ascent/descent fits the visible header row")
		assert_lte(font.get_string_size(label.text, HORIZONTAL_ALIGNMENT_LEFT, -1,
			label.get_theme_font_size("font_size")).x, label.size.x,
			"the authored short heading fits at its real font size")


func test_real_battle_and_boss_markers_use_supported_mounted_body_glyphs() -> void:
	var seen: Dictionary = {}
	for tile_id: String in [D01.TILE_ID, SkeletonGameState.BOSS_TILE]:
		var screen := _mount(tile_id)
		await get_tree().process_frame
		for button_v in screen.get("_action_buttons") as Array:
			var button := button_v as Button
			var kind := String(button.get_meta("kind", ""))
			if kind not in ["battle", "boss"]:
				continue
			seen[kind] = true
			assert_true(button.is_inside_tree(), "inspect the real mounted source marker")
			var font := button.get_theme_font("font")
			assert_eq(font, preload("res://assets/themes/jianghu_ui.gd").BODY_FONT,
				"action markers keep the active body role rather than a legacy fallback")
			assert_false(button.text.is_empty(), "a source encounter needs a visible marker glyph")
			for index: int in button.text.length():
				var codepoint := button.text.unicode_at(index)
				assert_true(font.has_char(codepoint), "%s/%s marker lacks U+%04X in its actual font" % [
					tile_id, button.get_meta("action_id", ""), codepoint])
	assert_true(seen.has("battle"), "the real D01 template supplies an ordinary battle marker")
	assert_true(seen.has("boss"), "the real standing-boss tile supplies a boss marker")


func test_header_shows_actual_clock_and_short_exterior_in_its_own_zone() -> void:
	var screen := _mount()
	await get_tree().process_frame
	assert_eq((screen.get_node("%Subtitle") as Label).text, "08:33 · 野外")
	_assert_header_zones(screen)
	var label := screen.get_node("%Subtitle") as Label
	var before := label.get_global_rect()
	label.text = "未来较长地点名称".repeat(40) # Synthetic text stress only.
	await get_tree().process_frame
	assert_eq(label.get_global_rect(), before, "text cannot expand into toolbar space")
	assert_lte(label.get_combined_minimum_size().x, label.size.x)


func test_actual_d01_readiness_and_build_toolbar_still_have_separate_heading_space() -> void:
	var screen := _mount(D01.TILE_ID)
	await get_tree().process_frame
	assert_true((screen.get_node("%RtReadiness") as Button).visible,
		"use the real D01 source context, not a fake readiness action")
	assert_true((screen.get_node("Header/BuildWorkspaceOpen") as Button).visible)
	_assert_header_zones(screen)


func test_control_keycaps_fit_the_secondary_slot_with_the_actual_font() -> void:
	var screen := _mount()
	await get_tree().process_frame
	await get_tree().process_frame # Container layout is deferred.
	var hint := screen.get_node("%ControlsHint") as HBoxContainer
	var receipt := screen.get_node("%Receipt") as Label
	var footer := hint.get_parent() as Control
	assert_true(hint.visible)
	assert_false(receipt.visible)
	assert_true(footer.get_global_rect().encloses(hint.get_global_rect()))
	assert_lte(hint.get_combined_minimum_size().x, hint.size.x)
	for group: Control in hint.get_children():
		assert_true(hint.get_global_rect().encloses(group.get_global_rect()))
		for path: String in ["Key/Text", "Action"]:
			var label := group.get_node(path) as Label
			assert_gte(label.get_theme_font_size("font_size"), 9)
			assert_lte(label.get_combined_minimum_size().x, label.size.x)
	assert_false(hint.get_global_rect().intersects((screen.get_node("%Detail") as Label).get_global_rect()))


func test_receipt_slot_is_exclusive_and_survives_overview_without_text_loss() -> void:
	var screen := _mount(FIELDS, "搜得：竹笋")
	var receipt := screen.get_node("%Receipt") as Label
	var hint := screen.get_node("%ControlsHint") as Control
	assert_true(receipt.visible)
	assert_false(hint.visible)
	assert_eq(receipt.text, "搜得：竹笋")
	screen.toggle_overview()
	assert_false(receipt.visible)
	assert_false(hint.visible)
	assert_string_contains((screen.get_node("%Subtitle") as Label).text, "已暂停")
	assert_string_contains((screen.get_node("%Detail") as Label).text, "收起地图")
	screen.toggle_overview()
	assert_true(receipt.visible)
	assert_false(hint.visible)
	assert_eq(receipt.text, "搜得：竹笋")


func test_compound_holds_do_not_restore_help_until_every_real_modal_is_closed() -> void:
	var screen := _mount()
	var hint := screen.get_node("%ControlsHint") as Control
	assert_true(hint.visible)
	screen.set_build_workspace_open(true)
	assert_false(hint.visible)
	screen.set_civil_time_hold(true)
	screen.set_build_workspace_open(false)
	assert_false(hint.visible, "closing the build panel does not cancel Main's hold")
	screen.set_civil_time_hold(false)
	assert_true(hint.visible)
	screen.set_readiness_overlay_open(true)
	assert_false(hint.visible)
	screen.set_readiness_overlay_open(false)
	assert_true(hint.visible)


func test_focus_and_visibility_hide_unavailable_help_then_restore_the_same_slot() -> void:
	var screen := _mount()
	var hint := screen.get_node("%ControlsHint") as Control
	screen.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	assert_false(hint.visible)
	screen.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	assert_true(hint.visible)
	screen.hide()
	assert_false(hint.visible)
	screen.show()
	assert_true(hint.visible)


func test_source_derived_arrival_fade_hides_help_and_receipt_without_erasing_it() -> void:
	var screen := _mount(FIELDS, "已经抵达", {"edge_arrival_port_id": WEST})
	var receipt := screen.get_node("%Receipt") as Label
	assert_gt(float(screen.edge_transition_snapshot()["fade_alpha"]), 0.0)
	assert_false((screen.get_node("%ControlsHint") as Control).visible)
	assert_false(receipt.visible)
	assert_eq(receipt.text, "已经抵达")
	screen.release_edge_transition()
	assert_true(receipt.visible)
	assert_false((screen.get_node("%ControlsHint") as Control).visible)


func test_incapacity_does_not_advertise_actions_or_hide_an_existing_result() -> void:
	var screen := _mount(FIELDS, "需要休整", {"can_act": false})
	assert_false((screen.get_node("%ControlsHint") as Control).visible)
	assert_true((screen.get_node("%Receipt") as Label).visible)
	assert_eq((screen.get_node("%Receipt") as Label).text, "需要休整")


func _mount_readiness_view() -> D01EncounterReadinessView:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	var view := READINESS_VIEW.instantiate() as D01EncounterReadinessView
	viewport.add_child(view)
	view.present_ordinary_preview({"hp": 7, "hp_max": 120, "qi": 2, "qi_cap": 60},
		[{"display_name": "盗尸贼", "hp": 65}], ["旧铁剑"], false)
	return view


func test_readiness_B_routes_through_the_viewport_and_consumes_before_host_detach() -> void:
	var view := _mount_readiness_view()
	var viewport := view.get_viewport()
	var requests: Array[bool] = []
	var handled: Array[bool] = []
	view.close_requested.connect(func() -> void:
		requests.append(true)
		handled.append(viewport.is_input_handled())
		viewport.remove_child(view))
	var cancel := InputEventJoypadButton.new()
	cancel.button_index = JOY_BUTTON_B
	cancel.pressed = true
	viewport.push_input(cancel, true)
	assert_eq(requests, [true], "actual joypad dispatch reaches the close-only view")
	assert_eq(handled, [true], "consume cancel before Main may synchronously unmount it")
	assert_null(view.get_parent())
	view.queue_free()


func test_readiness_ignores_hidden_released_and_unrelated_pad_input_but_keeps_Escape() -> void:
	var view := _mount_readiness_view()
	var viewport := view.get_viewport()
	var requests: Array[bool] = []
	view.close_requested.connect(func() -> void: requests.append(true))
	view.hide()
	var pad := InputEventJoypadButton.new()
	pad.button_index = JOY_BUTTON_B
	pad.pressed = true
	viewport.push_input(pad, true)
	view.show()
	pad.pressed = false
	viewport.push_input(pad, true)
	pad.button_index = JOY_BUTTON_Y
	pad.pressed = true
	viewport.push_input(pad, true)
	pad.pressed = false
	viewport.push_input(pad, true)
	assert_true(requests.is_empty())
	var escape := InputEventKey.new()
	escape.keycode = KEY_ESCAPE
	escape.pressed = true
	viewport.push_input(escape, true)
	escape.pressed = false
	viewport.push_input(escape, true)
	assert_eq(requests, [true], "the keyboard hook still closes exactly once per press")
