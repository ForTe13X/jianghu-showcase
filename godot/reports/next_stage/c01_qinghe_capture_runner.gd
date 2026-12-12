extends Node

@export var capture_path := "res://reports/next_stage/c01_qinghe_arena_v2_action_godot.png"
@export_range(1, 300, 1) var draft_ready_frames := 24
@export_range(0, 5, 1) var cards_to_select := 3
@export_range(1, 600, 1) var battle_wait_frames := 90


func _ready() -> void:
	_capture_after_frames.call_deferred()


func _capture_after_frames() -> void:
	for _frame in range(draft_ready_frames):
		await get_tree().process_frame
	var scene := get_tree().current_scene
	var draft_panel := scene.get_node_or_null("%DraftPanel") as RtDraftPanel if scene != null else null
	if draft_panel == null or draft_panel.candidate_instances.size() < cards_to_select:
		push_error("C01 capture could not find the requested draft offers")
		return
	# Evidence-only automation: emit the same CheckButton signal wired by the
	# draft UI. This sets up a real three-card battle but is not live-input proof.
	for card_index in range(cards_to_select):
		var instance_id := String(draft_panel.candidate_instances[card_index])
		var toggle := draft_panel.candidate_control(instance_id, "toggle") as CheckButton
		if toggle == null or toggle.button_pressed:
			push_error("C01 capture could not select draft offer %s" % instance_id)
			return
		toggle.set_pressed_no_signal(true)
		toggle.toggled.emit(true)
	var selected_count := draft_panel.selected_instances.size()
	print("C01_DRAFT_SELECTED=%d" % selected_count)
	var confirm_button := _confirm_button(draft_panel)
	if selected_count != cards_to_select or confirm_button == null or confirm_button.disabled:
		push_error("C01 capture could not confirm the selected draft cards")
		return
	confirm_button.pressed.emit()
	for _frame in range(battle_wait_frames):
		await get_tree().process_frame
	var viewport_image := get_viewport().get_texture().get_image()
	if viewport_image == null or viewport_image.is_empty():
		push_error("C01 Godot viewport capture returned an empty image")
		return
	var absolute_path := ProjectSettings.globalize_path(capture_path)
	var error := viewport_image.save_png(absolute_path)
	if error != OK:
		push_error("C01 Godot viewport capture failed: %s" % error_string(error))
		return
	print("C01_CAPTURE_SAVED=%s (%dx%d)" % [capture_path,
		viewport_image.get_width(), viewport_image.get_height()])


func _confirm_button(draft_panel: RtDraftPanel) -> Button:
	for node in draft_panel.find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and button.text.contains("CONFIRM"):
			return button
	return null
