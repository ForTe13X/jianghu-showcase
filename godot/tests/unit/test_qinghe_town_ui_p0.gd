extends GutTest

const Ui = preload("res://assets/themes/jianghu_ui.gd")
const THEME_PATH := "res://assets/themes/jianghu_theme.tres"
const TOWN_SCENE := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")
const UI_ASSET_PATHS := [
	"res://assets/ui/qinghe_town/frame_panel_24.png",
	"res://assets/ui/qinghe_town/focus_corners_24.png",
	"res://assets/ui/qinghe_town/icon_health_16.png",
	"res://assets/ui/qinghe_town/icon_satiety_16.png",
	"res://assets/ui/qinghe_town/icon_map_16.png",
	"res://assets/ui/qinghe_town/icon_bag_16.png",
	"res://assets/ui/qinghe_town/icon_interact_16.png",
	"res://assets/ui/qinghe_town/icon_save_16.png",
	"res://assets/ui/qinghe_town/icon_warning_16.png",
	"res://assets/ui/qinghe_town/icon_log_16.png",
	"res://assets/ui/qinghe_town/icon_pause_16.png",
]

var _town: SkeletonQingheTownScreen


func before_each() -> void:
	_town = TOWN_SCENE.instantiate()
	add_child_autofree(_town)


func _state(hp := 68, hp_max := 96, satiety := 73, day := 3) -> Dictionary:
	var state := SkeletonGameState.new_game()
	state["player"]["stats"]["hp"] = hp
	state["player"]["hp_max"] = hp_max
	state[SkeletonGameState.SATIETY_KEY] = satiety
	state["current_day"] = day
	return state


func _medicine(usable := true) -> Dictionary:
	return {"id": "item.consumable.a", "display_name": "金创药", "count": 1,
		"heal": 30, "satiety": 0, "waste": 0, "satiety_waste": 0,
		"is_food": false, "hp_before": 42, "hp_after": 72, "hp_cap": 120,
		"satiety_before": 100, "satiety_after": 100, "satiety_cap": 100, "usable": usable}


func _town_context(state: Dictionary, extra := {}) -> Dictionary:
	var context: Dictionary = extra.duplicate(true)
	var town_state := state.duplicate(true)
	town_state["player_tile"] = QingheTownLayout.TILE_ID
	context["state"] = town_state
	context["location_projection"] = QingheTownLayout.location_projection()
	return context


func _stand_with_npc(npc_id: String) -> void:
	for npc in QingheTownLayout.NPCS:
		if String(npc["id"]) != npc_id:
			continue
		_town.call("_enter_building", QingheTownLayout.building(String(npc["site_id"])))
		_town.set("_player", QingheTownLayout.npc_position(npc))
		_town.call("_update_actions")
		return


func _find_button(root: Node, text_part: String) -> Button:
	for node in root.find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and button.text.contains(text_part):
			return button
	return null


func test_shared_theme_uses_current_bundled_type_and_distinct_semantic_states() -> void:
	var theme := load(THEME_PATH) as Theme
	assert_not_null(theme)
	assert_same(theme.default_font, Ui.BODY_FONT)
	var panel := theme.get_stylebox("panel", "TownStatusPanel") as StyleBoxFlat
	var focus := theme.get_stylebox("focus", "TownActionButton") as StyleBoxFlat
	assert_not_null(panel)
	assert_not_null(focus)
	if panel != null:
		assert_true(panel.bg_color.is_equal_approx(Ui.SURFACE))
		assert_eq(panel.content_margin_left, 8.0)
	if focus != null:
		assert_eq(focus.bg_color.a, 0.0, "focus must not cover the action text")
		assert_true(focus.border_color.is_equal_approx(Ui.FOCUS))
		assert_gte(focus.border_width_left, 2)
	assert_same(theme.get_font("font", "TownGoldLabel"), Ui.TITLE_FONT)
	assert_true(theme.get_color("font_color", "TownGoldLabel").is_equal_approx(Ui.TEXT))
	assert_true(theme.get_color("font_color", "TownDangerLabel").is_equal_approx(Ui.DANGER))
	assert_ne(theme.get_color("font_disabled_color", "TownActionButton"),
		theme.get_color("font_color", "TownActionButton"))


func test_all_eleven_ui_candidates_are_exact_integer_pixel_assets() -> void:
	assert_eq(UI_ASSET_PATHS.size(), 11)
	for index in range(UI_ASSET_PATHS.size()):
		var texture := load(UI_ASSET_PATHS[index]) as Texture2D
		assert_not_null(texture, UI_ASSET_PATHS[index])
		if texture == null:
			continue
		var expected := Vector2(24, 24) if index < 2 else Vector2(16, 16)
		assert_eq(texture.get_size(), expected, UI_ASSET_PATHS[index])
	var project_text := FileAccess.get_file_as_string("res://project.godot")
	assert_true(project_text.contains("textures/canvas_textures/default_texture_filter=0"))
	assert_eq(_town.texture_filter, CanvasItem.TEXTURE_FILTER_NEAREST)


## 视觉：气血原本是面板底边一条 2px 红线（读起来像边框），温饱只有文字没有量度。
## 现在是两条 4px 量度条，气血按剩余比例变色（健康/告急/垂危），温饱一条。
## 两行新字体实测各18px；保留两个量度条，以56px面板容纳，不缩字或删事实。
func test_vitals_panel_shows_two_state_coloured_meters_inside_the_pinned_panel() -> void:
	_town.set_context(_town_context(_state()))
	await get_tree().process_frame
	var hp_bar := _town.get("_hp_bar") as ProgressBar
	var satiety_bar := _town.get("_satiety_bar") as ProgressBar
	assert_eq(hp_bar.custom_minimum_size.y, 4.0, "气血条不再是 2px 细线")
	assert_eq(satiety_bar.custom_minimum_size.y, 4.0)
	assert_eq(int(satiety_bar.value), 73, "温饱除了文字也有量度")
	assert_eq(int(satiety_bar.max_value), 100)
	var vitals := (_town.get("_hud_layer") as CanvasLayer).get_node("Vitals") as Control
	assert_eq(vitals.size, Vector2(232, 56), "both real18px text lines and meters need the measured56px panel")
	for bar in [hp_bar, satiety_bar]:
		assert_true(vitals.get_global_rect().encloses((bar as Control).get_global_rect()))
	var healthy := (hp_bar.get_theme_stylebox("fill") as StyleBoxFlat).bg_color
	_town.set_context(_town_context(_state(40, 96)))
	await get_tree().process_frame
	var low := (hp_bar.get_theme_stylebox("fill") as StyleBoxFlat).bg_color
	_town.set_context(_town_context(_state(8, 96)))
	await get_tree().process_frame
	var critical := (hp_bar.get_theme_stylebox("fill") as StyleBoxFlat).bg_color
	assert_ne(healthy, low, "半血换色")
	assert_ne(low, critical, "四分之一血再换色")
	assert_eq((satiety_bar.get_theme_stylebox("fill") as StyleBoxFlat).bg_color,
		(_town.get_script() as GDScript).get_script_constant_map()["SATIETY_TINT"],
		"温饱条颜色与气血无关")


## 视觉：江湖册头像是全游戏唯一一张人物立绘，原本 32x48 塞进 96x116 的框
## （keep-aspect 后 2.41 倍非整数缩放 = 每个像素都糊）。现在是精确 3 倍 96x144，
## 并加一块深色描金衬板把它与羊皮纸背景分开。
func test_journal_portrait_uses_integer_scale_on_a_framed_plate() -> void:
	_town.set_context(_town_context(_state()))
	await get_tree().process_frame
	_town.call("_open_journal")
	var journal := _town.get("_journal") as SkeletonQingheJournal
	assert_not_null(journal)
	for i in 3: await get_tree().process_frame
	var portraits := journal.find_children("*", "TextureRect", true, false)
	var portrait: TextureRect = null
	for node in portraits:
		var candidate := node as TextureRect
		if candidate.texture is AtlasTexture:
			portrait = candidate
			break
	assert_not_null(portrait, "角色页应有立绘")
	if portrait == null:
		return
	var region := (portrait.texture as AtlasTexture).region
	assert_eq(portrait.custom_minimum_size, Vector2(region.size.x * 3.0, region.size.y * 3.0),
		"立绘框必须是源区域的整数倍")
	assert_eq(portrait.texture_filter, CanvasItem.TEXTURE_FILTER_NEAREST)
	var plate := portrait.get_parent() as PanelContainer
	assert_not_null(plate, "立绘应坐在衬板上")
	if plate != null:
		assert_gt((plate.get_theme_stylebox("panel") as StyleBoxFlat).border_color.a, 0.0)


## 视觉：底部提示条原本是一块半透明黑条，与四角的漆框面板不是一套语言，字也偏灰。
## 现在给它同样的金色细边与更实的底色；仍用 StyleBoxFlat 而非框图，否则框边距会把
## 这条 Label 撑出钉死的 352x20。
func test_context_hint_bar_is_framed_like_the_other_chrome() -> void:
	_town.set_context(_town_context(_state()))
	await get_tree().process_frame
	var hint := _town.get("_hint") as Label
	assert_eq(hint.size, Vector2(352, 20), "提示条仍钉在 352x20")
	var backing := hint.get_theme_stylebox("normal") as StyleBoxFlat
	assert_not_null(backing)
	assert_gte(backing.border_width_bottom, 1, "提示条要有描边")
	assert_gt(backing.border_color.a, 0.0)
	assert_gte(backing.bg_color.a, 0.8, "底色要压住街景才读得清")


func test_hud_projects_truth_once_in_separated_native_corner_facts() -> void:
	_town.set_context(_town_context(_state()))
	await get_tree().process_frame
	assert_true(String((_town.get("_location") as Label).text).contains("清河镇"))
	var hud := String((_town.get("_hud") as Label).text)
	assert_true(hud.contains("第 3 天"))
	assert_true(hud.contains("68/96"))
	assert_true(hud.contains("温饱 73"))
	assert_true(hud.contains("旧伤 24"))
	assert_eq(int((_town.get("_hp_bar") as ProgressBar).value), 68)
	assert_eq(int((_town.get("_hp_bar") as ProgressBar).max_value), 96)
	var hp_value := _town.get("_hp_value") as Label
	assert_false(hp_value.visible, "the meter cannot repeat the numeric HP prose")
	assert_true(hp_value.text.is_empty())
	var strip := (_town.get("_hud_layer") as CanvasLayer).get_node("StatusStrip") as Control
	assert_not_null(strip)
	assert_eq(strip.position, Vector2(8, 8))
	assert_eq(strip.size, Vector2(200, 44))
	var vitals := (_town.get("_hud_layer") as CanvasLayer).get_node("Vitals") as Control
	assert_eq(vitals.position, Vector2(400, 8))
	assert_eq(vitals.size, Vector2(232, 56))
	var persistent_area := 0.0
	for node in (_town.get("_hud_layer") as CanvasLayer).find_children("*", "Control", true, false):
		var control := node as Control
		if control != null and bool(control.get_meta("persistent_chrome_surface", false)):
			persistent_area += control.size.x * control.size.y
	assert_lte(persistent_area, 640.0 * 360.0 * 0.15,
		"all persistent chrome together keeps at least 85% of the canvas free")
	assert_eq((_town.get("_hint") as Label).size, Vector2(352, 20))
	var dock := (_town.get("_hud_layer") as CanvasLayer).get_node("PersistentDock") as Control
	assert_not_null(dock)
	if dock != null:
		assert_eq(dock.get_global_rect(), Rect2(496, 320, 136, 32),
			"three authored controls include Atlas without growing the native 32px row")
	var all_text := ""
	for label in _town.find_children("*", "Label", true, false):
		if (label as Label).visible:
			all_text += String((label as Label).text)
	assert_eq(all_text.count("68/96"), 1, "numeric HP prose has one source")
	assert_eq(String((_town.get("_journal_button") as Button).tooltip_text),
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_button"]))


func test_near_sheet_names_actor_role_proximity_and_primary_action_then_clears_when_far() -> void:
	_town.set_context(_town_context(_state(120, 120, 100, 0)))
	_stand_with_npc("npc.qinghe.a_he")
	var sheet := _town.get("_interaction_sheet") as PanelContainer
	var talk := _town.get("_talk") as Button
	assert_true(sheet.visible)
	assert_eq(String((_town.get("_actor_label") as Label).text), "阿禾")
	assert_false(String((_town.get("_role_label") as Label).text).is_empty())
	assert_true(String((_town.get("_proximity_label") as Label).text).contains("靠近"))
	assert_true(talk.visible)
	assert_true(talk.has_focus(), "near context must make the one local primary action unambiguous")
	assert_eq(String(talk.get_meta("context_action_role", "")), "primary")
	assert_eq(talk.theme_type_variation, &"TownPrimaryButton")
	assert_gte(talk.get_global_rect().size.y, 32.0)
	await get_tree().process_frame
	await get_tree().process_frame
	_assert_fitted_context(sheet)
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(59, 17)))
	_town.call("_update_actions")
	assert_false(sheet.visible, "leaving range must remove the whole local interaction sheet")
	assert_false(talk.visible, "far state must not retain a stale local action")
	assert_same(_town.get_viewport().gui_get_focus_owner(), _town.get("_menu"),
		"focus from a removed local action must return to a stable persistent control")


func test_hp0_no_medicine_has_one_world_route_disabled_reason_and_no_town_mutation() -> void:
	var context := _town_context(_state(0, 96, 73, 4), {"consumables": []})
	_town.set_context(context)
	_stand_with_npc("npc.qinghe.lin_wan")
	(_town.get("_talk") as Button).pressed.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var actions := _town.get("_recovery_actions") as VBoxContainer
	var route := _find_button(actions, SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"])
	assert_not_null(route)
	if route == null:
		return
	var enabled := 0
	var reason_rows := 0
	for child in actions.get_children():
		if child is Button and not (child as Button).disabled \
				and (child as Button).focus_mode != Control.FOCUS_NONE:
			enabled += 1
		if child is Label and String((child as Label).text) == String(
				SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_none"]):
			reason_rows += 1
	assert_eq(enabled, 1)
	assert_eq(reason_rows, 1)
	assert_true(route.has_focus())
	assert_eq(route.custom_minimum_size.y, 32.0)
	assert_eq(JSON.stringify(_town.get("_context")), JSON.stringify(context))


func test_medicine_state_focuses_first_enabled_hides_world_route_and_disables_bad_row() -> void:
	var disabled := _medicine(false)
	var enabled := _medicine(true)
	enabled["id"] = "item.consumable.b"
	enabled["display_name"] = "止血散"
	_town.set_context(_town_context(_state(), {"consumables": [disabled, enabled]}))
	_stand_with_npc("npc.qinghe.lin_wan")
	(_town.get("_talk") as Button).pressed.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var actions := _town.get("_recovery_actions") as VBoxContainer
	assert_null(_find_button(actions, SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"]))
	var buttons: Array[Button] = []
	for child in actions.get_children():
		if child is Button:
			buttons.append(child as Button)
	assert_eq(buttons.size(), 2)
	assert_true(buttons[0].disabled)
	assert_eq(buttons[0].focus_mode, Control.FOCUS_NONE)
	assert_true(buttons[1].has_focus())


func test_journal_close_returns_focus_to_the_actual_opener() -> void:
	_town.set_context(_town_context(_state()))
	var menu := _town.get("_menu") as Button
	menu.grab_focus()
	_town.call("_open_journal")
	assert_true((_town.get("_journal") as SkeletonQingheJournal).visible)
	_town.call("_close_journal")
	assert_same(_town.get_viewport().gui_get_focus_owner(), menu)
	var journal_button := _town.get("_journal_button") as Button
	_town.call("_open_journal_from_button")
	_town.call("_close_journal")
	assert_same(_town.get_viewport().gui_get_focus_owner(), journal_button)


func test_context_has_one_primary_at_most_two_secondary_and_danger_stays_two_step() -> void:
	var state := _state(120, 120, 100, 1)
	state["player_tile"] = QingheTownLayout.TILE_ID
	var seed := SkeletonMain.qinghe_resident_violent_target_seeds(state)
	_town.set_context(_town_context(state, {"violent_target_seeds": seed}))
	_stand_with_npc("npc.qinghe.a_he")
	var sheet := _town.get("_interaction_sheet") as PanelContainer
	var visible_actions: Array[Button] = []
	for node in sheet.find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and button.is_visible_in_tree():
			visible_actions.append(button)
	var primary: Array[Button] = visible_actions.filter(func(button: Button) -> bool:
		return String(button.get_meta("context_action_role", "")) == "primary")
	var secondary: Array[Button] = visible_actions.filter(func(button: Button) -> bool:
		return String(button.get_meta("context_action_role", "")) == "secondary")
	assert_eq(primary.size(), 1, "focused context exposes one visibly primary intent")
	assert_lte(secondary.size(), 2, "focused context exposes at most two secondary intents")
	var violent := _town.get("_violent") as Button
	assert_true(violent in secondary)
	assert_eq(violent.theme_type_variation, &"TownDangerButton")
	watch_signals(_town)
	violent.pressed.emit()
	assert_signal_emit_count(_town, "violent_requested", 0, "danger first press arms only")
	assert_eq(String(violent.get_meta("context_action_role", "")), "secondary")
	assert_eq(violent.theme_type_variation, &"TownDangerButton")
	await get_tree().process_frame
	await get_tree().process_frame
	var warning := _town.get("_detail_text") as Label
	assert_true((warning.get_parent() as ScrollContainer).get_global_rect() \
		.encloses(warning.get_global_rect()), "named warning is fully visible before confirmation")
	violent.pressed.emit()
	assert_signal_emit_count(_town, "violent_requested", 1, "danger second press keeps the existing crime route")


func test_nonmodal_prose_has_at_most_three_visual_rows_at_twelve_pixel_multiples() -> void:
	_town.set_context(_town_context(_state()))
	await get_tree().process_frame
	var visual_rows := {}
	for node in _town.find_children("*", "Label", true, false):
		var label := node as Label
		if label == null or not label.is_visible_in_tree() or label.text.is_empty():
			continue
		assert_gte(label.get_theme_font_size("font_size"), Ui.CAPTION_SIZE,
			"visible body text must remain legible at native resolution")
		assert_true(label.get_theme_font("font") in [Ui.BODY_FONT, Ui.TITLE_FONT],
			"visible current UI uses an explicit bundled role, not system fallback")
		visual_rows[int(round(label.global_position.y))] = true
	assert_lte(visual_rows.size(), 3, "two corner fact rows plus a short hint are the full persistent budget")


func test_journal_rail_releases_hidden_page_focus_and_marks_only_active_tab() -> void:
	var medicine := _medicine()
	_town.set_context(_town_context(_state(), {
		"consumables": [medicine],
		"inventory_rows": [{"id": medicine["id"], "display_name": medicine["display_name"],
			"count": medicine["count"]}],
	}))
	_town.call("_open_journal_from_button")
	var journal := _town.get("_journal") as SkeletonQingheJournal
	journal.open_inventory_page()
	var tabs := journal.get("_tab_buttons") as Array[Button]
	assert_eq(tabs.size(), 7)
	var active_count := 0
	for tab in tabs:
		if tab.theme_type_variation == &"TownTabActiveButton":
			active_count += 1
	assert_eq(active_count, 1)
	assert_eq(int(tabs[SkeletonQingheJournal.PAGE_INVENTORY].get_meta("journal_page", -1)),
		SkeletonQingheJournal.PAGE_INVENTORY)
	var consume := _find_button(journal.get("_page_host") as Node, "服用")
	assert_not_null(consume)
	if consume == null:
		return
	consume.grab_focus()
	assert_true(consume.has_focus())
	journal.call("_show_page", SkeletonQingheJournal.PAGE_SETTINGS)
	assert_false(is_instance_valid(consume), "hidden page controls are freed instead of retaining focus")
	var settings_tab: Button = null
	for tab in tabs:
		if int(tab.get_meta("journal_page", -1)) == SkeletonQingheJournal.PAGE_SETTINGS:
			settings_tab = tab
			break
	assert_not_null(settings_tab)
	if settings_tab != null:
		assert_true(settings_tab.has_focus())


func test_recovery_overflow_keeps_three_context_actions_and_routes_all_items_to_journal() -> void:
	var medicines: Array[Dictionary] = []
	for index in range(4):
		var entry := _medicine()
		entry["id"] = "item.consumable.%d" % index
		entry["display_name"] = "药物%d" % index
		medicines.append(entry)
	_town.set_context(_town_context(_state(), {"consumables": medicines}))
	_stand_with_npc("npc.qinghe.lin_wan")
	(_town.get("_talk") as Button).pressed.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var actions := _town.get("_recovery_actions") as VBoxContainer
	var buttons: Array[Button] = []
	for child in actions.get_children():
		if child is Button:
			buttons.append(child as Button)
	assert_eq(buttons.size(), 3, "two inline remedies plus one Journal route bound the context sheet")
	var sheet := _town.get("_interaction_sheet") as PanelContainer
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(sheet.get_global_rect()))
	for button in buttons:
		assert_true(sheet.get_global_rect().encloses(button.get_global_rect()))
	assert_eq(String(buttons[0].get_meta("context_action_role", "")), "primary")
	assert_eq(String(buttons[1].get_meta("context_action_role", "")), "secondary")
	assert_eq(String(buttons[2].get_meta("context_action_role", "")), "secondary")
	buttons[2].pressed.emit()
	var journal := _town.get("_journal") as SkeletonQingheJournal
	assert_true(journal.visible)
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_INVENTORY)
	for index in range(4):
		assert_not_null(_find_button(journal.get("_page_host") as Node, "药物%d" % index),
			"overflow remedy %d remains reachable in Journal" % index)
	_town.call("_close_journal")
	assert_same(_town.get_viewport().gui_get_focus_owner(), buttons[2],
		"closing returns focus to the true overflow opener")


func _key(keycode: Key, echo := false, shift := false) -> InputEventKey:
	var event := InputEventKey.new()
	event.keycode = keycode
	event.pressed = true
	event.echo = echo
	event.shift_pressed = shift
	return event


func test_a18_actual_chrome_bounds_union_and_context_button_rows() -> void:
	_town.set_context(_town_context(_state()))
	await get_tree().process_frame
	await get_tree().process_frame
	var hud := _town.get("_hud_layer") as CanvasLayer
	var surfaces: Array[Rect2] = []
	for name in ["StatusStrip", "Vitals", "PersistentDock", "ContextHint"]:
		var control := hud.get_node(name) as Control
		surfaces.append(control.get_global_rect())
		assert_true(Rect2(8, 8, 624, 344).encloses(control.get_global_rect()), name)
	var covered := 0
	for y in 360:
		for x in 640:
			for rect in surfaces:
				if rect.has_point(Vector2(x + 0.5, y + 0.5)):
					covered += 1
					break
	# Atlas adds 48x32px to the dock; the exact union stays under the 15% budget.
	assert_eq(covered, 33184, "actual measured-font HUD surface union, not duplicated nesting metadata")
	assert_lte(covered, 34560)
	var state := _state(120, 120, 100, 1)
	state["player_tile"] = QingheTownLayout.TILE_ID
	_town.set_context(_town_context(state, {"violent_target_seeds":
		SkeletonMain.qinghe_resident_violent_target_seeds(state)}))
	_stand_with_npc("npc.qinghe.a_he")
	await get_tree().process_frame
	await get_tree().process_frame
	var card := _town.get("_interaction_sheet") as Control
	_assert_fitted_context(card)
	var buttons: Array[Rect2] = []
	for name in SkeletonQingheTownScreen.CONTEXT_ACTIONS:
		var button := _town.get(name) as Button
		if button.is_visible_in_tree():
			buttons.append(button.get_global_rect())
			assert_eq(button.size.x, card.size.x - 16.0)
			assert_gte(button.size.y, 24.0, "controller focus target cannot shrink below24 logical pixels")
			assert_true(card.get_global_rect().encloses(button.get_global_rect()))
	for a in buttons.size():
		for b in range(a + 1, buttons.size()):
			assert_false(buttons[a].intersects(buttons[b]), "full-width rows cannot overlap")


func test_a18_armed_modal_reuses_danger_button_traps_focus_and_blocks_background_intents() -> void:
	var state := _state(120, 120, 100, 1)
	state["player_tile"] = QingheTownLayout.TILE_ID
	_town.set_context(_town_context(state, {"violent_target_seeds":
		SkeletonMain.qinghe_resident_violent_target_seeds(state)}))
	_stand_with_npc("npc.qinghe.a_he")
	var before := JSON.stringify(_town.get("_context"))
	var position := Vector2(_town.get("_player"))
	var violent := _town.get("_violent") as Button
	var talk := _town.get("_talk") as Button
	watch_signals(_town)
	violent.pressed.emit()
	await get_tree().process_frame
	await get_tree().process_frame
	var modal := _town.get("_detail") as Control
	var panel := _town.get("_detail_panel") as Control
	assert_true(modal.visible)
	assert_eq(panel.get_global_rect(), Rect2(64, 40, 512, 280))
	assert_true(modal.is_ancestor_of(violent), "confirmation is the original sole intent button")
	assert_true((_town.get("_detail_text") as Label).text.contains(
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["resident_violent_armed_named"]) % "阿禾"))
	assert_true(panel.get_global_rect().encloses(violent.get_global_rect()))
	assert_eq(talk.focus_mode, Control.FOCUS_NONE)
	assert_eq(talk.mouse_filter, Control.MOUSE_FILTER_IGNORE)
	talk.pressed.emit()
	(_town.get("_menu") as Button).pressed.emit()
	assert_signal_emit_count(_town, "navigate_requested", 0)
	assert_signal_emit_count(_town, "violent_requested", 0)
	assert_true(modal.visible)
	_town.call("_input", _key(KEY_TAB, false, true))
	assert_same(get_viewport().gui_get_focus_owner(), _town.get("_detail_close"))
	_town.call("_input", _key(KEY_TAB))
	assert_same(get_viewport().gui_get_focus_owner(), violent)
	_town.call("_input", _key(KEY_E, true))
	assert_true(modal.visible, "echo neither confirms nor cancels")
	_town.call("_input", _key(KEY_E))
	assert_false(modal.visible, "E only cancels this layer; it never activates the background talk")
	assert_true(String(_town.get("_violent_armed_binding")).is_empty())
	assert_same(get_viewport().gui_get_focus_owner(), violent)
	assert_eq(talk.focus_mode, Control.FOCUS_ALL)
	assert_eq(JSON.stringify(_town.get("_context")), before)
	assert_eq(Vector2(_town.get("_player")), position)
	assert_signal_emit_count(_town, "violent_requested", 0)


func test_a18_full_long_facts_scroll_without_growing_modal_or_losing_footer() -> void:
	_town.set_context(_town_context(_state()))
	_stand_with_npc("npc.qinghe.liang_sihai")
	var full_text := "FULL FACT LINE\n".repeat(80) \
		+ String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"])
	var talk := _town.get("_talk") as Button
	var before_context := JSON.stringify(_town.get("_context"))
	var before_position: Vector2 = _town.get("_player")
	var before_facing: Variant = _town.get("_facing")
	watch_signals(_town)
	_town.call("_open_detail", talk, full_text)
	await get_tree().process_frame
	await get_tree().process_frame
	var panel := _town.get("_detail_panel") as Control
	assert_eq(panel.get_global_rect(), Rect2(64, 40, 512, 280))
	assert_eq((_town.get("_detail_text") as Label).text, full_text)
	var scroll := (_town.get("_detail") as Control).find_child("DetailScroll", true, false) as ScrollContainer
	assert_eq(scroll.horizontal_scroll_mode, ScrollContainer.SCROLL_MODE_DISABLED)
	assert_gt(scroll.get_v_scroll_bar().max_value, scroll.get_v_scroll_bar().page)
	assert_true(panel.get_global_rect().encloses((_town.get("_detail_footer") as Control).get_global_rect()))
	# The real Viewport path must reveal the last fact while footer focus remains
	# actionable, without leaking arrow/controller input into player movement.
	for i in 16:
		for code in [KEY_DOWN, KEY_PAGEDOWN]:
			var press := _key(code)
			get_viewport().push_input(press, true)
			var release := _key(code)
			release.pressed = false
			get_viewport().push_input(release, true)
		await get_tree().process_frame
	assert_gte(float(scroll.scroll_vertical), scroll.get_v_scroll_bar().max_value - scroll.get_v_scroll_bar().page)
	assert_lte((_town.get("_detail_text") as Label).get_global_rect().end.y, scroll.get_global_rect().end.y + 1)
	var controller := InputEventAction.new()
	controller.action = &"ui_up"
	controller.pressed = true
	get_viewport().push_input(controller, true)
	controller = InputEventAction.new()
	controller.action = &"ui_up"
	get_viewport().push_input(controller, true)
	assert_lt(float(scroll.scroll_vertical), scroll.get_v_scroll_bar().max_value - scroll.get_v_scroll_bar().page)
	assert_eq(JSON.stringify(_town.get("_context")), before_context)
	assert_eq(_town.get("_player"), before_position)
	assert_eq(_town.get("_facing"), before_facing)
	assert_signal_emit_count(_town, "navigate_requested", 0)
	assert_signal_emit_count(_town, "qinghe_inn_rest_requested", 0)
	_town.call("_close_detail")
	assert_same(get_viewport().gui_get_focus_owner(), talk)


func test_a188_queued_town_rejects_button_and_direct_scavenge() -> void:
	_town.set_context(_town_context(_state()))
	_town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	_town.call("_update_actions")
	for i in 3: await get_tree().process_frame
	var button := _town.get("_scavenge") as Button
	assert_false(button.disabled)
	assert_true(button.is_visible_in_tree())
	watch_signals(_town)
	_town.queue_free()
	button.pressed.emit()
	_town.call("_on_scavenge")
	assert_signal_emit_count(_town, "town_scavenge_requested", 0)


func _assert_fitted_context(card: Control) -> void:
	assert_true(Rect2(8, 56, 624, 256).encloses(card.get_global_rect()), "context stays above the persistent dock")
	assert_lte(card.size.x, 224.0)
	var content := _town.get("_interaction_box") as VBoxContainer
	assert_true(card.get_global_rect().encloses(content.get_global_rect()))
	assert_lte(card.size.y - content.get_combined_minimum_size().y, 17.0,
		"a small context cannot retain the old empty160px slab")
	for child in card.find_children("*", "Button", true, false):
		var button := child as Button
		if not button.is_visible_in_tree(): continue
		assert_true(card.get_global_rect().encloses(button.get_global_rect()))
		assert_gte(button.size.y, 24.0)
		assert_same(button.get_theme_font("font"), Ui.BODY_FONT)


func test_market_card_shrinks_after_multi_action_context_and_shows_actual_receipt_without_intent() -> void:
	var state := _state(120, 120, 100, 0)
	var context := _town_context(state)
	_town.set_context(context)
	_stand_with_npc("npc.qinghe.a_he")
	await get_tree().process_frame
	await get_tree().process_frame
	var sheet := _town.get("_interaction_sheet") as PanelContainer
	var larger_height := sheet.size.y
	# Restore one complete validated locality; the NPC fixture left door_in.
	assert_true(_town.restore_navigation({
		"tile_id": QingheTownLayout.TILE_ID,
		"site_id": QingheTownLayout.SITE_STREET,
		"floor_id": QingheTownLayout.FLOOR_EXTERIOR,
		"player_position": SkeletonQingheTownScreen.MARKET_POS + Vector2(-30, 0),
		"transition": "none",
		"facing_row": 2,
	}), "the fixture must really leave A He and enter a legal exterior market context")
	assert_true(_town.market_context_allowed(), "measure the actual market card, not a stale NPC context")
	await get_tree().process_frame
	await get_tree().process_frame
	_assert_fitted_context(sheet)
	assert_lt(sheet.size.y, larger_height, "one action reclaims the space used by several real actions")
	var summary := _town.get("_dialogue") as Label
	assert_false(summary.visible, "generic repeated key instructions are not a second prose row")
	assert_false((_town.get("_role_label") as Label).visible)
	assert_eq((_town.get("_actor_label") as Label).text, "市场摊位")
	var before := context.duplicate(true)
	context["scavenge_receipt"] = "搜得：镇雷符"
	watch_signals(_town)
	_town.set_context(context)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_true(summary.visible)
	assert_eq(summary.text, "搜得：镇雷符", "show only the receipt actually supplied by Main")
	assert_gte(summary.size.y, summary.get_theme_font("font").get_height(summary.get_theme_font_size("font_size")))
	assert_signal_emit_count(_town, "town_scavenge_requested", 0, "projection and focus never activate search")
	assert_eq(context["state"], before["state"])
	assert_eq((_town.get("_context") as Dictionary)["state"], before["state"])
