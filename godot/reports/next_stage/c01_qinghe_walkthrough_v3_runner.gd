extends Node
## Evidence-only recorder for the C01 Qinghe group-decision walkthrough.

@export_range(10, 3600, 1) var samples_to_capture := 2100
@export_range(1, 30, 1) var frames_between_samples := 6
@export_range(0.05, 1.0, 0.05) var capture_time_scale := 0.15

const SELECTED_OFFERS := 3
const ORDERED_COMPANION_ID := "companion"
const ORDER_TARGET_ID := "netter"
const ORDER_INDEX_FOCUS_TARGET := 2
const ORDER_PANEL_SAMPLES := 105
const FRAMES_DIRECTORY := "user://c01_qinghe_walkthrough_v3/frames"
const EVIDENCE_DIRECTORY := "res://../reports/next_stage/walkthrough_v3"
const MANIFEST_PATH := "res://reports/next_stage/c01_qinghe_walkthrough_v3_capture.json"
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
	var party_orders := session.get_node_or_null("%PartyOrders") as RtPartyOrders \
		if session != null else null
	if draft_panel == null or draft_panel.candidate_instances.size() < SELECTED_OFFERS \
			or party_orders == null:
		_fail("C01 walkthrough could not find draft and Party Orders controls")
		return
	for card_index in range(SELECTED_OFFERS):
		var instance_id := String(draft_panel.candidate_instances[card_index])
		var toggle := draft_panel.candidate_control(instance_id, "toggle") as CheckButton
		if toggle == null or toggle.button_pressed:
			_fail("C01 walkthrough could not select offer %s" % instance_id)
			return
		toggle.set_pressed_no_signal(true)
		toggle.toggled.emit(true)
	var confirm_button := _confirm_button(draft_panel)
	if draft_panel.selected_instances.size() != SELECTED_OFFERS \
			or confirm_button == null or confirm_button.disabled:
		_fail("C01 walkthrough could not confirm three drafted offers")
		return
	confirm_button.pressed.emit()
	for _frame in range(8):
		await get_tree().process_frame
	var state: Dictionary = session.get("state")
	if String(state.get("phase", "")) != "action":
		_fail("C01 walkthrough did not enter action after draft")
		return
	var focus_owner := get_viewport().gui_get_focus_owner()
	if focus_owner != null:
		focus_owner.release_focus()
	await _tap_action("rt09_mode")
	await _tap_action("rt09_mode")
	state = session.get("state")
	var hero: Dictionary = state.get("actors", {}).get("hero", {})
	if String(hero.get("control_mode", "")) != "auto":
		_fail("C01 walkthrough could not switch the hero to auto")
		return

	party_orders.present_actors(state["actors"], "hero")
	var companion_index := _find_option(party_orders.companion_picker, ORDERED_COMPANION_ID)
	if companion_index < 0:
		_fail("C01 walkthrough could not find the companion in Party Orders")
		return
	party_orders.companion_picker.select(companion_index)
	party_orders.companion_picker.item_selected.emit(companion_index)
	party_orders.order_picker.select(ORDER_INDEX_FOCUS_TARGET)
	party_orders.order_picker.item_selected.emit(ORDER_INDEX_FOCUS_TARGET)
	var target_index := _find_option(party_orders.target_picker, ORDER_TARGET_ID)
	if target_index < 0:
		_fail("C01 walkthrough could not find the netter as a focus target")
		return
	party_orders.target_picker.select(target_index)
	party_orders.issue_button.pressed.emit()
	for _frame in range(4):
		await get_tree().process_frame
	state = session.get("state")
	var companion: Dictionary = state.get("actors", {}).get(ORDERED_COMPANION_ID, {})
	if String(companion.get("party_order_kind", "")) != "focus_target" \
			or String(companion.get("party_order_target_id", "")) != ORDER_TARGET_ID:
		_fail("C01 walkthrough focus order was not committed")
		return

	session.compact_orders.pressed.emit()
	for _frame in range(2):
		await get_tree().process_frame
	if not party_orders.visible:
		_fail("C01 walkthrough could not show the committed order panel")
		return
	var evidence_dir := ProjectSettings.globalize_path(EVIDENCE_DIRECTORY)
	var evidence_dir_error := DirAccess.make_dir_recursive_absolute(evidence_dir)
	if evidence_dir_error != OK and evidence_dir_error != ERR_ALREADY_EXISTS:
		_fail("C01 walkthrough could not create evidence directory: %s" % error_string(evidence_dir_error))
		return
	if not _save_viewport_png(evidence_dir.path_join("order_panel.png")):
		_fail("C01 walkthrough could not save the committed-order screenshot")
		return

	var frame_directory := ProjectSettings.globalize_path(FRAMES_DIRECTORY)
	var make_dir_error := DirAccess.make_dir_recursive_absolute(frame_directory)
	if make_dir_error != OK and make_dir_error != ERR_ALREADY_EXISTS:
		_fail("C01 walkthrough could not create frame directory: %s" % error_string(make_dir_error))
		return
	Engine.time_scale = 0.0
	print("C01_WALKTHROUGH_V3_FRAMES_DIR=%s" % frame_directory)
	var capture_started_ms := Time.get_ticks_msec()
	var frame_counter := 0
	var focus_action_observed := false
	var focus_action_tick := -1
	var focus_action_screenshot_saved := false
	# Keep the submitted order visible through its 10.3-second opening narration cue.
	for _sample in range(ORDER_PANEL_SAMPLES):
		for _frame in range(frames_between_samples):
			await get_tree().process_frame
		frame_counter += 1
		if not _save_viewport_frame(frame_directory, frame_counter):
			Engine.time_scale = 1.0
			_fail("C01 walkthrough failed saving submitted-order frame %d" % frame_counter)
			return
	session.compact_board.pressed.emit()
	for _frame in range(2):
		await get_tree().process_frame
	if party_orders.visible:
		Engine.time_scale = 1.0
		_fail("C01 walkthrough could not return to the live board")
		return
	Engine.time_scale = capture_time_scale
	for _sample in range(ORDER_PANEL_SAMPLES + 1, samples_to_capture + 1):
		for _frame in range(frames_between_samples):
			await get_tree().process_frame
		state = session.get("state")
		companion = state.get("actors", {}).get(ORDERED_COMPANION_ID, {})
		if not focus_action_observed \
				and String(companion.get("action_target_id", "")) == ORDER_TARGET_ID \
				and String(companion.get("action_phase", "idle")) in ["windup", "active"]:
			focus_action_observed = true
			focus_action_tick = int(state.get("combat_tick", -1))
			if not focus_action_screenshot_saved:
				focus_action_screenshot_saved = _save_viewport_png(
					evidence_dir.path_join("live_focus_action.png"))
		if not _save_viewport_frame(frame_directory, _sample):
			Engine.time_scale = 1.0
			_fail("C01 walkthrough failed saving live frame %d" % _sample)
			return
		frame_counter = _sample
		if _sample % 300 == 0:
			print("C01_WALKTHROUGH_V3_FRAMES=%d/%d" % [_sample, samples_to_capture])
	Engine.time_scale = 1.0
	var elapsed_seconds := float(Time.get_ticks_msec() - capture_started_ms) / 1000.0
	state = session.get("state")
	hero = state.get("actors", {}).get("hero", {})
	var hero_stats: Dictionary = hero.get("stats", {})
	companion = state.get("actors", {}).get(ORDERED_COMPANION_ID, {})
	var manifest := {
		"capture_id": "c01_qinghe_walkthrough_v3",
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
		"order_panel_video_samples": ORDER_PANEL_SAMPLES,
		"order_panel_paused": true,
		"draft_selection": "first three offers selected through wired CheckButton signals; confirm signal emitted",
		"hero_mode_route": "two rt09_mode input-action taps through the battle session",
		"party_order_route": "PartyOrders OptionButton signals select companion/focus_target/netter; IssueButton signal enters the session command route",
		"canonical_order_committed": {
			"actor_id": ORDERED_COMPANION_ID,
			"order": String(companion.get("party_order_kind", "")),
			"target_id": String(companion.get("party_order_target_id", "")),
		},
		"focus_action_observed": focus_action_observed,
		"focus_action_tick": focus_action_tick,
		"focus_action_screenshot_saved": focus_action_screenshot_saved,
		"final_state": {
			"combat_tick": int(state.get("combat_tick", -1)),
			"terminal_result": String(state.get("terminal_result", "")),
			"hero_hp": int(hero_stats.get("hp", -1)),
			"hero_hp_max": int(hero_stats.get("hp_max", -1)),
			"hero_control_mode": String(hero.get("control_mode", "")),
			"companion_action_phase": String(companion.get("action_phase", "")),
			"companion_action_target_id": String(companion.get("action_target_id", "")),
		},
		"evidence_class": "synthetic UI signal/input-action setup followed by sampled in-game Godot viewport",
		"not_established": ["ordinary-input usability", "human playtest", "balance or winability", "world encounter integration", "full C01 acceptance"],
	}
	var manifest_file := FileAccess.open(MANIFEST_PATH, FileAccess.WRITE)
	if manifest_file == null:
		_fail("C01 walkthrough could not write its capture manifest")
		return
	manifest_file.store_string(JSON.stringify(manifest, "\t") + "\n")
	manifest_file.close()
	print("C01_WALKTHROUGH_V3_CAPTURE_DONE=%d samples %.2f seconds tick=%d result=%s focus=%s@%d" % [
		frame_counter, elapsed_seconds, int(state.get("combat_tick", -1)),
		String(state.get("terminal_result", "")), str(focus_action_observed), focus_action_tick])
	get_tree().quit()


func _tap_action(action_name: String) -> void:
	Input.action_press(action_name)
	for _frame in range(3):
		await get_tree().process_frame
	Input.action_release(action_name)
	for _frame in range(3):
		await get_tree().process_frame


func _find_option(option: OptionButton, value: String) -> int:
	for index in range(option.item_count):
		if String(option.get_item_metadata(index)) == value:
			return index
	return -1


func _confirm_button(draft_panel: RtDraftPanel) -> Button:
	for node in draft_panel.find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and button.text.contains("CONFIRM"):
			return button
	return null


func _save_viewport_frame(frame_directory: String, sample_index: int) -> bool:
	var image := _viewport_image()
	if image == null:
		return false
	image.resize(CAPTURE_WIDTH, CAPTURE_HEIGHT, Image.INTERPOLATE_NEAREST)
	return image.save_jpg("%s/frame_%06d.jpg" % [frame_directory, sample_index], 0.92) == OK


func _save_viewport_png(path: String) -> bool:
	var image := _viewport_image()
	return image != null and image.save_png(path) == OK


func _viewport_image() -> Image:
	var image := get_viewport().get_texture().get_image()
	if image == null or image.is_empty():
		return null
	return image


func _fail(message: String) -> void:
	push_error(message)
	get_tree().quit(1)
