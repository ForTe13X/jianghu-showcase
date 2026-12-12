extends Node
## Evidence-only recorder for the approved C01 Qinghe art pass.
## It selects three offers through the draft UI, cycles the hero to auto through
## the session input action, then saves sampled Godot viewport frames to user://.

@export_range(1, 3600, 1) var samples_to_capture := 1800
@export_range(1, 30, 1) var frames_between_samples := 6
@export_range(0.05, 1.0, 0.05) var capture_time_scale := 0.15

const SELECTED_OFFERS := 3
const FRAMES_DIRECTORY := "user://c01_qinghe_walkthrough_v2/frames"
const MANIFEST_PATH := "res://reports/next_stage/c01_qinghe_walkthrough_v2_capture.json"
const CAPTURE_WIDTH := 640
const CAPTURE_HEIGHT := 360


func _ready() -> void:
	_record_after_setup.call_deferred()


func _record_after_setup() -> void:
	for _frame in range(24):
		await get_tree().process_frame
	var session := get_tree().current_scene
	var draft_panel := session.get_node_or_null("%DraftPanel") as RtDraftPanel \
		if session != null else null
	if draft_panel == null or draft_panel.candidate_instances.size() < SELECTED_OFFERS:
		push_error("C01 walkthrough could not find three draft offers")
		return
	for card_index in range(SELECTED_OFFERS):
		var instance_id := String(draft_panel.candidate_instances[card_index])
		var toggle := draft_panel.candidate_control(instance_id, "toggle") as CheckButton
		if toggle == null or toggle.button_pressed:
			push_error("C01 walkthrough could not select offer %s" % instance_id)
			return
		# This emits the signal already connected to the draft choice control.
		toggle.set_pressed_no_signal(true)
		toggle.toggled.emit(true)
	var confirm_button := _confirm_button(draft_panel)
	if draft_panel.selected_instances.size() != SELECTED_OFFERS \
			or confirm_button == null or confirm_button.disabled:
		push_error("C01 walkthrough could not confirm its three selected offers")
		return
	confirm_button.pressed.emit()
	for _frame in range(8):
		await get_tree().process_frame
	var state_variant: Variant = session.get("state")
	if typeof(state_variant) != TYPE_DICTIONARY:
		push_error("C01 walkthrough session state is unavailable after draft")
		return
	var state: Dictionary = state_variant
	if String(state.get("phase", "")) != "action":
		push_error("C01 walkthrough did not enter action after draft")
		return
	var focus_owner := get_viewport().gui_get_focus_owner()
	if focus_owner != null:
		focus_owner.release_focus()
	# Use the scene's registered input action so the normal session command path
	# changes the hero's control mode. Two taps cycle manual -> assist -> auto.
	await _tap_action("rt09_mode")
	await _tap_action("rt09_mode")
	state = session.get("state")
	var hero: Dictionary = state.get("actors", {}).get("hero", {})
	if String(hero.get("control_mode", "")) != "auto":
		push_error("C01 walkthrough input route did not switch the hero to auto")
		return
	print("C01_WALKTHROUGH_MODE=auto")
	var frame_directory := ProjectSettings.globalize_path(FRAMES_DIRECTORY)
	var make_dir_error := DirAccess.make_dir_recursive_absolute(frame_directory)
	if make_dir_error != OK and make_dir_error != ERR_ALREADY_EXISTS:
		push_error("C01 walkthrough could not create frame directory: %s" % error_string(make_dir_error))
		return
	Engine.time_scale = capture_time_scale
	print("C01_WALKTHROUGH_FRAMES_DIR=%s" % frame_directory)
	var capture_started_ms := Time.get_ticks_msec()
	var frame_counter := 0
	for sample_index in range(1, samples_to_capture + 1):
		for _frame in range(frames_between_samples):
			await get_tree().process_frame
		var image := get_viewport().get_texture().get_image()
		if image == null or image.is_empty():
			Engine.time_scale = 1.0
			push_error("C01 walkthrough viewport returned an empty image")
			return
		image.resize(CAPTURE_WIDTH, CAPTURE_HEIGHT, Image.INTERPOLATE_NEAREST)
		var frame_path := "%s/frame_%06d.jpg" % [frame_directory, sample_index]
		var save_error := image.save_jpg(frame_path, 0.92)
		if save_error != OK:
			Engine.time_scale = 1.0
			push_error("C01 walkthrough frame save failed: %s" % error_string(save_error))
			return
		frame_counter = sample_index
		if sample_index % 300 == 0:
			print("C01_WALKTHROUGH_FRAMES=%d/%d" % [sample_index, samples_to_capture])
	Engine.time_scale = 1.0
	var elapsed_seconds := float(Time.get_ticks_msec() - capture_started_ms) / 1000.0
	state = session.get("state")
	hero = state.get("actors", {}).get("hero", {})
	var hero_stats: Dictionary = hero.get("stats", {})
	var manifest := {
		"capture_id": "c01_qinghe_walkthrough_v2",
		"scene": "res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn",
		"scenario_id": String(state.get("scenario_id", "rt.scenario.rt10_2v3")),
		"engine": Engine.get_version_info().get("string", "unknown"),
		"viewport_source": [get_viewport().size.x, get_viewport().size.y],
		"sample_resolution": [CAPTURE_WIDTH, CAPTURE_HEIGHT],
		"samples": frame_counter,
		"sample_fps": 10.0,
		"frames_between_samples": frames_between_samples,
		"capture_elapsed_seconds": snappedf(elapsed_seconds, 0.01),
		"capture_time_scale": capture_time_scale,
		"frames_directory": frame_directory,
		"draft_selection": "first three offers selected through wired CheckButton signals; confirm signal emitted",
		"hero_mode_route": "two rt09_mode input-action taps through the battle session",
		"final_state": {
			"combat_tick": int(state.get("combat_tick", -1)),
			"terminal_result": String(state.get("terminal_result", "")),
			"hero_hp": int(hero_stats.get("hp", -1)),
			"hero_hp_max": int(hero_stats.get("hp_max", -1)),
			"hero_control_mode": String(hero.get("control_mode", "")),
		},
		"evidence_class": "synthetic draft/input-action setup plus sampled in-game Godot viewport",
		"not_established": ["human playtest", "balance or winability", "world encounter integration", "full C01 acceptance"],
	}
	var manifest_file := FileAccess.open(MANIFEST_PATH, FileAccess.WRITE)
	if manifest_file == null:
		push_error("C01 walkthrough could not write the capture manifest")
		return
	manifest_file.store_string(JSON.stringify(manifest, "\t") + "\n")
	manifest_file.close()
	print("C01_WALKTHROUGH_CAPTURE_DONE=%d samples, %.2f seconds, tick=%d, result=%s" % [
		frame_counter, elapsed_seconds, int(state.get("combat_tick", -1)),
		String(state.get("terminal_result", ""))])
	get_tree().quit()


func _tap_action(action_name: String) -> void:
	Input.action_press(action_name)
	for _frame in range(3):
		await get_tree().process_frame
	Input.action_release(action_name)
	for _frame in range(3):
		await get_tree().process_frame


func _confirm_button(draft_panel: RtDraftPanel) -> Button:
	for node in draft_panel.find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and button.text.contains("CONFIRM"):
			return button
	return null
