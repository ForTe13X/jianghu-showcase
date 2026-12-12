extends GutTest
## Deferred focus belongs to the currently mounted draft and its current offers.
## These native lifecycle checks do not certify physical-controller feel.

const DRAFT_SCENE := preload("res://labs/combat_rt_lab/presentation/draft_panel.tscn")
const WORLD_DRAFT := preload("res://game/battle/escort_ledger_world_draft.gd")
const INSTANCE_SKILLS := {"one": "skill.one", "two": "skill.two"}
const SKILLS := {
	"skill.one": {"display_name": "试招一", "shape": "melee"},
	"skill.two": {"display_name": "试招二", "shape": "melee"},
}


func _viewport() -> SubViewport:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	return viewport


func _panel(viewport: SubViewport) -> RtDraftPanel:
	var panel := DRAFT_SCENE.instantiate() as RtDraftPanel
	# Exercise the shared first-offer focus policy without unrelated responsive
	# layout callbacks; full room/depth suites retain their production styling.
	panel.causeway_draft_presentation_trial = true
	viewport.add_child(panel)
	return panel


func _return_button(viewport: SubViewport) -> Button:
	var button := Button.new()
	button.text = "返回"
	viewport.add_child(button)
	return button


func test_first_offer_focus_is_cancelled_by_same_frame_unmount_and_reentry() -> void:
	var viewport := _viewport()
	var return_button := _return_button(viewport)
	var panel := _panel(viewport)
	panel.present_candidates(["one", "two"], INSTANCE_SKILLS, SKILLS)
	viewport.remove_child(panel)
	return_button.grab_focus()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_engine_error_count(0, "detached draft cannot call grab_focus on off-tree offers")
	assert_eq(viewport.gui_get_focus_owner(), return_button)

	viewport.add_child(panel)
	panel.present_candidates(["one", "two"], INSTANCE_SKILLS, SKILLS)
	viewport.remove_child(panel)
	viewport.add_child(panel)
	return_button.grab_focus()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), return_button,
		"a request from the previous mount cannot steal focus after same-frame reentry")
	assert_engine_error_count(0)

	panel.present_candidates(["one", "two"], INSTANCE_SKILLS, SKILLS)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), panel.candidate_control("one", "toggle"),
		"a fresh mounted request still focuses the first current offer")
	assert_engine_error_count(0)


func test_same_frame_rebuild_skips_obsolete_controls_and_preserves_current_focus_restore() -> void:
	var viewport := _viewport()
	var panel := _panel(viewport)
	panel.present_candidates(["one", "two"], INSTANCE_SKILLS, SKILLS)
	await get_tree().process_frame
	await get_tree().process_frame
	var original := panel.candidate_control("one", "toggle") as CheckButton
	assert_true(original.has_focus())
	original.button_pressed = true
	var obsolete := panel.candidate_control("one", "toggle")
	var obsolete_focuses: Array[int] = [0]
	obsolete.focus_entered.connect(func() -> void: obsolete_focuses[0] += 1)
	panel.present_candidates(["two", "one"], INSTANCE_SKILLS, SKILLS)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(obsolete_focuses[0], 0, "a superseded but not yet freed row cannot receive deferred focus")
	assert_eq(viewport.gui_get_focus_owner(), panel.candidate_control("two", "toggle"))
	assert_eq(panel.selected_instances, [], "presenting a new offer retains its normal local reset")
	assert_engine_error_count(0)

	var current := panel.candidate_control("two", "toggle") as CheckButton
	current.button_pressed = true
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(panel.selected_instances, ["two"])
	assert_eq(viewport.gui_get_focus_owner(), panel.candidate_control("two", "toggle"),
		"ordinary selection rebuild restores the same current offer")
	assert_engine_error_count(0)


func test_pending_offer_focus_respects_hidden_panel_and_removed_target() -> void:
	var viewport := _viewport()
	var return_button := _return_button(viewport)
	var panel := _panel(viewport)
	panel.present_candidates(["one", "two"], INSTANCE_SKILLS, SKILLS)
	panel.hide()
	return_button.grab_focus()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), return_button, "hidden draft leaves visible return focus alone")
	assert_engine_error_count(0)

	panel.show()
	panel.present_candidates(["one", "two"], INSTANCE_SKILLS, SKILLS)
	var removed := panel.candidate_control("one", "toggle")
	removed.get_parent().remove_child(removed)
	return_button.grab_focus()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), return_button, "a detached offer cannot own focus")
	assert_engine_error_count(0)
	removed.free()


func test_world_icon_grid_selection_order_undo_and_same_frame_unmount_keep_current_owner() -> void:
	var viewport := _viewport()
	var return_button := _return_button(viewport)
	var panel := WORLD_DRAFT.new()
	viewport.add_child(panel)
	panel.size = Vector2(188, 0)
	panel.present_candidates(["one", "two"], INSTANCE_SKILLS, SKILLS)
	await get_tree().process_frame
	var first := panel.candidate_control("one", "toggle") as Button
	first.grab_focus()
	first.button_pressed = true
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), panel.candidate_control("one", "toggle"))
	var second := panel.candidate_control("two", "toggle") as Button
	second.grab_focus()
	second.button_pressed = true
	await get_tree().process_frame
	assert_eq(panel.selected_instances, ["one", "two"], "default queue follows selection order")
	assert_null(panel.candidate_control("two", "up"))
	assert_null(panel.candidate_control("one", "down"))
	var first_again := panel.candidate_control("one", "toggle") as Button
	first_again.grab_focus()
	first_again.button_pressed = false
	await get_tree().process_frame
	assert_eq(panel.selected_instances, ["two"])
	(panel.candidate_control("one", "toggle") as Button).button_pressed = true
	await get_tree().process_frame
	assert_eq(panel.selected_instances, ["two", "one"])
	assert_eq(viewport.gui_get_focus_owner(), panel.candidate_control("one", "toggle"))
	assert_true(panel.undo_last_selection())
	await get_tree().process_frame
	assert_eq(panel.selected_instances, ["two"], "undo removes only the last local selection")
	var current := panel.candidate_control("two", "toggle") as Button
	current.button_pressed = false
	viewport.remove_child(panel)
	viewport.add_child(panel)
	return_button.grab_focus()
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(viewport.gui_get_focus_owner(), return_button,
		"deferred icon-grid rebuild cannot steal focus after unmount/reentry")
	assert_eq(panel.selected_instances, [])
	assert_false(panel.undo_last_selection(), "empty local queue is an ordinary no-op")
	assert_engine_error_count(0)
