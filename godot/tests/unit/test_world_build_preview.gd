extends GutTest
## R10-08: Main composes combat's read-only build DTO; WorldScreen only compares
## those facts. Viewing and applying are deliberately separate actions.

const WORLD_SCENE := preload("res://labs/skeleton_lab/screens/world_screen.tscn")
const VIEW_SIZE := Vector2i(640, 360)


func _context(state: Dictionary) -> Dictionary:
	return SkeletonMain.world_context(
		state, SkeletonGameState.load_crime_defs(), SkeletonGameState.load_item_defs(),
		SkeletonGameState.load_status_names(), [], false,
		SkeletonGameState.load_status_resists(), SkeletonGameState.load_loot_tables(),
		BattleAssembler.load_libs())


func _mount_context(context: Dictionary) -> SkeletonWorldScreen:
	var viewport := SubViewport.new()
	viewport.size = VIEW_SIZE
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := WORLD_SCENE.instantiate() as SkeletonWorldScreen
	screen.enter(context)
	viewport.add_child(screen)
	_force_layout(screen)
	return screen


func _mount(state: Dictionary = SkeletonGameState.new_game()) -> SkeletonWorldScreen:
	return _mount_context(_context(state))


func _force_layout(root: Control) -> void:
	root.notification(Control.NOTIFICATION_RESIZED)
	_force_container_layout(root)


func _force_container_layout(node: Node) -> void:
	if node is Container:
		(node as Container).notification(Container.NOTIFICATION_SORT_CHILDREN)
	for child in node.get_children():
		_force_container_layout(child)


func _build_button(screen: SkeletonWorldScreen, loadout_id: String) -> Button:
	var name: String = String(SkeletonBattleLog.BUILD_NAME[loadout_id])
	for child in (screen.get_node("%BuildBox") as Container).get_children():
		if child is Button and (child as Button).text.contains(name):
			return child
	return null


func _build_row(context: Dictionary, loadout_id: String) -> Dictionary:
	for raw in context["builds"]:
		var row := raw as Dictionary
		if String(row["id"]) == loadout_id:
			return row
	return {}


func _unlocked_state(loadout_id: String) -> Dictionary:
	var state := SkeletonGameState.new_game()
	var requirement: String = String(SkeletonGameState.BUILD_UNLOCK_SKILL[loadout_id])
	if not requirement.is_empty():
		(state[SkeletonGameState.INVENTORY_KEY]["learned_skills"] as Array).append(requirement)
	return state


func _next(control: Control) -> Control:
	return control.get_node(control.focus_next) as Control


func _previous(control: Control) -> Control:
	return control.get_node(control.focus_previous) as Control


func _assert_slot_element_lines(copy: Dictionary, expected: Array[String], message: String) -> void:
	var text_value: String = String(copy["elements"])
	assert_eq(text_value.split("\n").size(), expected.size() + 4,
		"%s: category has exactly one line per declared slot" % [message])
	var previous_position: int = -1
	for i in range(expected.size()):
		var line: String = String(SkeletonBattleLog.UI["build_preview_element_slot"]) % [
			i + 1, String(SkeletonBattleLog.ELEMENT_TEXT[expected[i]]),
		]
		assert_eq(text_value.count(line), 1, "%s: exact slot %d evidence line" % [message, i + 1])
		var position: int = text_value.find(line)
		assert_gt(position, previous_position, "%s: projector slot order is preserved" % [message])
		previous_position = position


func test_main_projects_all_four_curated_builds_without_exposing_combat_libraries() -> void:
	var libs := BattleAssembler.load_libs()
	var context := _context(SkeletonGameState.new_game())
	assert_eq((context["builds"] as Array).size(), SkeletonGameState.BUILD_CHOICES.size())
	for i in range(SkeletonGameState.BUILD_CHOICES.size()):
		var id: String = SkeletonGameState.BUILD_CHOICES[i]
		var row: Dictionary = context["builds"][i]
		assert_eq(String(row["id"]), id, "Main keeps curated build order")
		assert_true(row["preview"] is Dictionary, "each build gets a projected DTO")
		assert_eq(row["preview"], CbtBuildPreview.project(id, libs),
			"Main pushes the projector value unchanged")
	assert_false(context.has("combat_libs"))
	assert_false(context.has("loadouts"))
	assert_false(context.has("skills"))
	assert_false(context.has("mindlaws"))


func test_four_fixed_view_buttons_open_comparer_without_emitting_an_intent() -> void:
	var context := _context(SkeletonGameState.new_game())
	var before: Array = (context["builds"] as Array).duplicate(true)
	var screen := _mount_context(context)
	watch_signals(screen)
	var buttons := (screen.get_node("%BuildBox") as Container).get_children()
	assert_eq(buttons.size(), 4)
	for raw in buttons:
		assert_false((raw as Button).disabled, "current and locked builds remain viewable")
	var locked := _build_button(screen, "npc.qinghe.chen_yu.oneshot")
	assert_not_null(locked)
	locked.pressed.emit()
	assert_true((screen.get_node("%BuildPreviewOverlay") as Control).visible)
	assert_signal_emit_count(screen, "build_requested", 0,
		"opening a preview is not a build-change intent")
	var apply := screen.get_node("%BuildPreviewApply") as Button
	assert_true(apply.disabled, "locked preview is readable but cannot be applied")
	var locked_row: Dictionary = _build_row(context, "npc.qinghe.chen_yu.oneshot")
	assert_true(apply.text.contains(String(locked_row["requirement"])))
	var tabs := screen.get_node("%BuildPreviewTabs") as Container
	assert_eq(tabs.get_child_count(), 4)
	for tab in tabs.get_children():
		(tab as Button).pressed.emit()
	assert_signal_emit_count(screen, "build_requested", 0,
		"viewing and switching every preview tab emits no build-change intent")
	assert_eq(context["builds"], before,
		"rendering and tab switching leave every nested projector DTO byte-for-byte equal")


func test_only_valid_unlocked_noncurrent_apply_emits_the_existing_signal() -> void:
	var target := "npc.qinghe.chen_yu.control"
	var screen := _mount(_unlocked_state(target))
	watch_signals(screen)
	_build_button(screen, target).pressed.emit()
	var apply := screen.get_node("%BuildPreviewApply") as Button
	assert_false(apply.disabled)
	apply.pressed.emit()
	assert_signal_emit_count(screen, "build_requested", 1)
	assert_signal_emitted_with_parameters(screen, "build_requested", [target])


func test_current_and_malformed_previews_refuse_apply_fail_loud() -> void:
	var screen := _mount()
	_build_button(screen, SkeletonGameState.PLAYER_LOADOUT).pressed.emit()
	assert_true((screen.get_node("%BuildPreviewApply") as Button).disabled,
		"current build has no redundant Apply action")

	var context := _context(SkeletonGameState.new_game())
	var bad: Dictionary = _build_row(context, "npc.qinghe.chen_yu.control")
	(bad["preview"] as Dictionary)["unexpected"] = true
	var broken := _mount_context(context)
	_build_button(broken, SkeletonGameState.PLAYER_LOADOUT).pressed.emit()
	var invalid: String = String(SkeletonBattleLog.UI["build_preview_invalid"])
	for node_name in [
		"%BuildPreviewStrengths", "%BuildPreviewCosts", "%BuildPreviewElements", "%BuildPreviewQi",
	]:
		assert_ne(String((broken.get_node(node_name) as Label).text), invalid,
			"valid selection first fills every category")
	var bad_index: int = (context["builds"] as Array).find(bad)
	((broken.get_node("%BuildPreviewTabs") as Container).get_child(bad_index) as Button).pressed.emit()
	assert_push_error("unexpected top-level keys")
	assert_true((broken.get_node("%BuildPreviewApply") as Button).disabled)
	for node_name in [
		"%BuildPreviewStrengths", "%BuildPreviewCosts", "%BuildPreviewElements", "%BuildPreviewQi",
	]:
		assert_eq(String((broken.get_node(node_name) as Label).text), invalid,
			"malformed tab clears stale text from all four categories")


func test_unknown_enum_is_visible_while_neutral_leiyin_stays_neutral() -> void:
	var context := _context(SkeletonGameState.new_game())
	var control: Dictionary = (context["builds"] as Array)[1]
	var copy := SkeletonWorldScreen.build_preview_copy(control)
	assert_true(copy["valid"])
	assert_true(String(copy["elements"]).contains(String(SkeletonBattleLog.ELEMENT_TEXT["neutral"])))
	assert_false(String(copy["elements"]).contains(String(SkeletonBattleLog.ELEMENT_TEXT["thunder"])),
		"Leiyin display name is not element evidence")
	var all_text := "%s\n%s\n%s\n%s" % [
		copy["strengths"], copy["costs"], copy["elements"], copy["qi"]]
	assert_false(all_text.contains("status."), "status ids are not a presentation name table")
	assert_false(all_text.contains("skill."), "evidence ids are not copied into UI text")

	var future: Dictionary = control.duplicate(true)
	(future["preview"]["strengths"][0]["values"] as Dictionary)["stance"] = "future_stance"
	var future_copy := SkeletonWorldScreen.build_preview_copy(future)
	assert_true(future_copy["valid"], "a well-shaped future enum remains inspectable")
	assert_true(String(future_copy["strengths"]).contains(
		String(SkeletonBattleLog.UI["build_preview_unknown"]) % ["future_stance"]))


func test_element_page_preserves_exact_oneshot_and_control_slot_evidence() -> void:
	var context := _context(SkeletonGameState.new_game())
	var oneshot: Dictionary = _build_row(context, "npc.qinghe.chen_yu.oneshot")
	var oneshot_copy := SkeletonWorldScreen.build_preview_copy(oneshot)
	assert_true(oneshot_copy["valid"])
	_assert_slot_element_lines(oneshot_copy, ["thunder", "neutral", "thunder"], "oneshot")

	var control: Dictionary = _build_row(context, "npc.qinghe.chen_yu.control")
	var control_copy := SkeletonWorldScreen.build_preview_copy(control)
	assert_true(control_copy["valid"])
	_assert_slot_element_lines(control_copy,
		["neutral", "neutral", "neutral", "neutral"], "control")
	assert_false(String(control_copy["elements"]).contains(
		String(SkeletonBattleLog.ELEMENT_TEXT["thunder"])),
		"the control build's Leiyin name is still not element evidence")


func test_synthetic_numeric_and_order_mutations_rewrite_each_projected_page() -> void:
	var row: Dictionary = _build_row(
		_context(SkeletonGameState.new_game()), "npc.qinghe.chen_yu.control").duplicate(true)
	var original := SkeletonWorldScreen.build_preview_copy(row)
	row["id"] = "test.synthetic.reordered"
	var preview := row["preview"] as Dictionary
	preview["loadout_id"] = row["id"]

	var strengths := preview["strengths"] as Array
	((strengths[1] as Dictionary)["values"] as Dictionary)["power"] = 9876
	((strengths[2] as Dictionary)["values"] as Dictionary)["power"] = 8765
	var first_strength: Variant = strengths[1]
	strengths[1] = strengths[2]
	strengths[2] = first_strength

	var costs := preview["costs"] as Array
	((costs[0] as Dictionary)["values"] as Dictionary)["cooldown"] = 5432
	((costs[1] as Dictionary)["values"] as Dictionary)["cooldown"] = 4321
	var first_cost: Variant = costs[0]
	costs[0] = costs[1]
	costs[1] = first_cost

	var element_evidence := (preview["element"] as Dictionary)["evidence"] as Array
	element_evidence.reverse()
	var qi_evidence := (preview["qi"] as Dictionary)["evidence"] as Array
	((qi_evidence[0] as Dictionary)["values"] as Dictionary)["qi_cost"] = 7654
	((qi_evidence[1] as Dictionary)["values"] as Dictionary)["qi_cost"] = 6543
	qi_evidence.reverse()

	var rendered := SkeletonWorldScreen.build_preview_copy(row)
	assert_true(rendered["valid"], "a synthetic id with the same DTO schema is accepted")
	assert_ne(rendered["strengths"], original["strengths"])
	assert_ne(rendered["costs"], original["costs"])
	assert_ne(rendered["elements"], original["elements"])
	assert_ne(rendered["qi"], original["qi"])
	assert_lt(String(rendered["strengths"]).find("8765"),
		String(rendered["strengths"]).find("9876"), "strength fact order comes from the DTO")
	assert_lt(String(rendered["costs"]).find("4321"),
		String(rendered["costs"]).find("5432"), "cost fact order comes from the DTO")
	assert_lt(String(rendered["qi"]).find("6543"),
		String(rendered["qi"]).find("7654"), "qi evidence order comes from the DTO")


func test_modal_is_640x360_with_12px_safe_margin_and_trapped_focus() -> void:
	var target := "npc.qinghe.chen_yu.control"
	var screen := _mount(_unlocked_state(target))
	var opener := _build_button(screen, target)
	opener.grab_focus()
	opener.pressed.emit()
	_force_layout(screen)
	var overlay := screen.get_node("%BuildPreviewOverlay") as Control
	var panel := screen.get_node("BuildPreviewOverlay/BuildPreviewMargin/BuildPreviewPanel") as Control
	assert_eq(overlay.get_global_rect(), Rect2(Vector2.ZERO, Vector2(VIEW_SIZE)))
	assert_eq(panel.get_global_rect(), Rect2(Vector2(12, 12), Vector2(616, 336)))

	var tabs := (screen.get_node("%BuildPreviewTabs") as Container).get_children()
	var detail := screen.get_node("%BuildPreviewScroll") as Control
	var apply := screen.get_node("%BuildPreviewApply") as Control
	var close := screen.get_node("%BuildPreviewClose") as Control
	var details := screen.get_node(
		"BuildPreviewOverlay/BuildPreviewMargin/BuildPreviewPanel/BuildPreviewLayout/BuildPreviewScroll/BuildPreviewDetails") as Control
	var footer := screen.get_node(
		"BuildPreviewOverlay/BuildPreviewMargin/BuildPreviewPanel/BuildPreviewLayout/BuildPreviewFooter") as Control
	var scroll := detail as ScrollContainer
	var scroll_rect := scroll.get_global_rect()
	var footer_rect := footer.get_global_rect()
	assert_gt(scroll_rect.size.y, 0.0, "detail viewport receives positive height at 640x360")
	assert_true(scroll_rect.end.y <= footer_rect.position.y,
		"scrolling detail ends before the fixed Apply/Close footer")
	assert_true(panel.get_global_rect().encloses(footer_rect), "footer stays inside the 12px panel")
	assert_lte(details.size.x, scroll.size.x, "wrapped details do not create horizontal overflow")
	assert_eq(int(scroll.horizontal_scroll_mode), 0, "horizontal scrolling is disabled")
	assert_false(scroll.get_h_scroll_bar().visible, "no horizontal scrollbar steals modal height")
	assert_eq(_next(tabs[3]), detail)
	assert_eq(_next(detail), apply)
	assert_eq(_next(apply), close)
	assert_eq(_next(close), tabs[0], "Tab wraps inside the modal")
	assert_eq(_previous(tabs[0]), close, "Shift-Tab wraps inside the modal")
	for control in [tabs[0], detail, apply, close]:
		for property in [
			"focus_neighbor_left", "focus_neighbor_top",
			"focus_neighbor_right", "focus_neighbor_bottom",
		]:
			var neighbor := (control as Control).get_node((control as Control).get(property)) as Control
			assert_true(overlay.is_ancestor_of(neighbor),
				"directional focus from every modal control remains in the overlay")
	(screen.get_node("%BuildPreviewClose") as Button).pressed.emit()
	assert_false(overlay.visible)
	assert_true(opener.has_focus(), "close restores the build button that opened the modal")

	for disabled_id in [SkeletonGameState.PLAYER_LOADOUT, "npc.qinghe.chen_yu.oneshot"]:
		var disabled_opener := _build_button(screen, disabled_id)
		disabled_opener.pressed.emit()
		assert_true((screen.get_node("%BuildPreviewApply") as Button).disabled)
		var disabled_tabs := (screen.get_node("%BuildPreviewTabs") as Container).get_children()
		assert_eq(_next(disabled_tabs[3]), detail)
		assert_eq(_next(detail), close, "disabled Apply is skipped by forward focus")
		assert_eq(_previous(close), detail, "disabled Apply is skipped by reverse focus")
		assert_eq(detail.get_node(detail.focus_neighbor_right), close,
			"disabled Apply is skipped by directional focus")
		(screen.get_node("%BuildPreviewClose") as Button).pressed.emit()


func test_escape_closes_and_missing_opener_falls_back_to_current_local_action() -> void:
	var state := SkeletonGameState.new_game()
	var hash_before := StateHash.of(state)
	var screen := _mount(state)
	(screen.get_node("%BuildTab") as Button).pressed.emit()
	var opener := _build_button(screen, "npc.qinghe.chen_yu.oneshot")
	opener.grab_focus()
	assert_true(opener.has_focus() and opener.is_visible_in_tree(), "preview opens from its usable Build tab action")
	var underlying: Array[Control] = [
		screen.get_node("%Back") as Control,
		(screen.get_node("%NeighborsBox") as Container).get_child(0) as Control,
		_build_button(screen, SkeletonGameState.PLAYER_LOADOUT),
	]
	var original_modes: Array[int] = []
	for control in underlying:
		original_modes.append(control.focus_mode)
	opener.pressed.emit()
	var overlay := screen.get_node("%BuildPreviewOverlay") as Control
	for control in underlying:
		assert_eq(control.focus_mode, Control.FOCUS_NONE,
			"Back, route, and build controls leave the focus scope while modal is open")
	underlying[0].grab_focus()
	assert_engine_error("can't grab focus")
	assert_false(underlying[0].has_focus(), "an underlying control cannot grab focus directly")
	assert_true(overlay.is_ancestor_of(screen.get_viewport().gui_get_focus_owner()),
		"failed direct grab leaves focus inside the modal")
	var event := InputEventAction.new()
	event.action = "ui_cancel"
	event.pressed = true
	screen._unhandled_key_input(event)
	assert_false(overlay.visible)
	assert_true(opener.has_focus())
	for i in range(underlying.size()):
		assert_eq(underlying[i].focus_mode, original_modes[i],
			"Escape restores each underlying control's exact focus mode")

	opener.pressed.emit()
	opener.free()
	(screen.get_node("%BuildPreviewClose") as Button).pressed.emit()
	var fallback := screen.get_viewport().gui_get_focus_owner() as Control
	assert_not_null(fallback)
	var panel := screen.get_node("%WorldMapPanel") as Control
	var entry := panel.get_node("%RegionEntry") as Button
	assert_eq(fallback, entry, "missing opener restores the macro map's explicit Qinghe entry")
	assert_true((screen.get_node("%MapTab") as Button).button_pressed,
		"fallback reveals Map rather than focusing an atlas control below the hidden Build page")
	assert_true(entry.has_focus() and entry.is_visible_in_tree() and not entry.disabled,
		"the restored region entry is visible and usable")
	_force_layout(screen)
	var map_rect := (screen.get_node("%MapViewport") as Control).get_global_rect()
	assert_true(map_rect.encloses(entry.get_global_rect()), "fallback entry is fully inside the map viewport")
	entry.pressed.emit()
	assert_true(bool((panel.call("camera_transition_state") as Dictionary)["active"]))
	panel.call("_advance_camera_transition", 0.60)
	assert_eq(panel.call("view_lod"), "region")
	assert_eq(panel.call("focused_tile_id"), "tile.qinghe.bamboo_road",
		"activating the fallback region entry reaches the authoritative first route")
	var route := screen.get_viewport().gui_get_focus_owner() as Button
	assert_not_null(route)
	if route != null:
		assert_true(route.has_focus() and route.is_visible_in_tree() and not route.disabled)
		assert_true(map_rect.encloses(route.get_global_rect()), "the reachable route focus is fully visible")
	assert_eq(StateHash.of(state), hash_before, "modal focus recovery and camera entry do not change the world")
