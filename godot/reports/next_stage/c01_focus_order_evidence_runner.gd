extends Node
## Evidence-only capture of a party focus order and its later live-board state.

const OUTPUT_RELATIVE_DIR := "res://../reports/next_stage/c01_focus_order_evidence_2026-10-06"
const SELECTED_OFFERS := 3
const ORDER_INDEX_FOCUS_TARGET := 2
const ORDERED_COMPANION_ID := "companion"
const ORDER_TARGET_ID := "netter"
const MAX_WAIT_FRAMES := 720


func _ready() -> void:
	_capture_after_setup.call_deferred()


func _capture_after_setup() -> void:
	for _frame in range(24):
		await get_tree().process_frame
	var session := get_tree().current_scene
	var draft_panel := session.get_node_or_null("%DraftPanel") as RtDraftPanel \
		if session != null else null
	var party_orders := session.get_node_or_null("%PartyOrders") as RtPartyOrders \
		if session != null else null
	if draft_panel == null or draft_panel.candidate_instances.size() < SELECTED_OFFERS \
			or party_orders == null:
		_fail("C01 focus capture could not find the draft and party-order controls")
		return
	for card_index in range(SELECTED_OFFERS):
		var instance_id := String(draft_panel.candidate_instances[card_index])
		var toggle := draft_panel.candidate_control(instance_id, "toggle") as CheckButton
		if toggle == null or toggle.button_pressed:
			_fail("C01 focus capture could not select draft offer %s" % instance_id)
			return
		toggle.set_pressed_no_signal(true)
		toggle.toggled.emit(true)
	var confirm_button := _confirm_button(draft_panel)
	if draft_panel.selected_instances.size() != SELECTED_OFFERS \
			or confirm_button == null or confirm_button.disabled:
		_fail("C01 focus capture could not confirm three drafted cards")
		return
	confirm_button.pressed.emit()
	for _frame in range(8):
		await get_tree().process_frame
	var state: Dictionary = session.get("state")
	if String(state.get("phase", "")) != "action":
		_fail("C01 focus capture did not enter the action phase")
		return
	var focus_owner := get_viewport().gui_get_focus_owner()
	if focus_owner != null:
		focus_owner.release_focus()
	await _tap_action("rt09_mode")
	await _tap_action("rt09_mode")
	state = session.get("state")
	if String(state.get("actors", {}).get("hero", {}).get("control_mode", "")) != "auto":
		_fail("C01 focus capture could not route the hero to auto through rt09_mode")
		return
	party_orders.present_actors(state["actors"], "hero")
	var companion_index := _find_option(party_orders.companion_picker, ORDERED_COMPANION_ID)
	if companion_index < 0:
		_fail("C01 focus capture could not find the companion in party orders")
		return
	party_orders.companion_picker.select(companion_index)
	party_orders.companion_picker.item_selected.emit(companion_index)
	party_orders.order_picker.select(ORDER_INDEX_FOCUS_TARGET)
	party_orders.order_picker.item_selected.emit(ORDER_INDEX_FOCUS_TARGET)
	var target_index := _find_option(party_orders.target_picker, ORDER_TARGET_ID)
	if target_index < 0:
		_fail("C01 focus capture could not find the netter focus target")
		return
	party_orders.target_picker.select(target_index)
	party_orders.issue_button.pressed.emit()
	for _frame in range(4):
		await get_tree().process_frame
	state = session.get("state")
	var companion: Dictionary = state.get("actors", {}).get(ORDERED_COMPANION_ID, {})
	if String(companion.get("party_order_kind", "")) != "focus_target" \
			or String(companion.get("party_order_target_id", "")) != ORDER_TARGET_ID:
		_fail("C01 focus order was not committed through the session command route")
		return
	var output_dir := ProjectSettings.globalize_path(OUTPUT_RELATIVE_DIR)
	var mkdir_error := DirAccess.make_dir_recursive_absolute(output_dir)
	if mkdir_error != OK and mkdir_error != ERR_ALREADY_EXISTS:
		_fail("C01 focus capture could not create output directory: %s" % error_string(mkdir_error))
		return
	session.compact_orders.pressed.emit()
	for _frame in range(2):
		await get_tree().process_frame
	if not party_orders.visible:
		_fail("C01 focus capture could not show the submitted order in the compact Party Orders panel")
		return
	var order_panel_image := _viewport_image()
	if order_panel_image == null or order_panel_image.save_png(output_dir.path_join("focus_order_submitted.png")) != OK:
		_fail("C01 focus capture could not save the submitted-order viewport")
		return
	session.compact_board.pressed.emit()
	for _frame in range(2):
		await get_tree().process_frame
	var consequence_observed := false
	var observed_at_tick := -1
	for frame_index in range(1, MAX_WAIT_FRAMES + 1):
		await get_tree().process_frame
		state = session.get("state")
		companion = state.get("actors", {}).get(ORDERED_COMPANION_ID, {})
		if String(companion.get("action_target_id", "")) == ORDER_TARGET_ID \
				and String(companion.get("action_phase", "idle")) in ["windup", "active"]:
			consequence_observed = true
			observed_at_tick = int(state.get("combat_tick", -1))
			break
		if not String(state.get("terminal_result", "")).is_empty():
			break
	var board_image := _viewport_image()
	if board_image == null or board_image.save_png(output_dir.path_join("focus_order_live_board.png")) != OK:
		_fail("C01 focus capture could not save the live-board viewport")
		return
	var final_actors: Dictionary = state.get("actors", {})
	var actor_summary: Dictionary = {}
	for actor_id in ["hero", "companion", "blade", "archer", "netter"]:
		var actor: Dictionary = final_actors.get(actor_id, {})
		actor_summary[actor_id] = {
			"cell": [int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1))],
			"hp": int(actor.get("stats", {}).get("hp", -1)),
			"downed": bool(actor.get("is_downed", false)),
			"action_phase": String(actor.get("action_phase", "")),
			"action_target_id": String(actor.get("action_target_id", "")),
		}
	var manifest := {
		"capture_id": "c01_focus_order_evidence_2026-10-06",
		"scene": "res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn",
		"scenario_id": String(state.get("scenario_id", "")),
		"engine": Engine.get_version_info().get("string", "unknown"),
		"viewport": [get_viewport().size.x, get_viewport().size.y],
		"capture_method": "in-game Godot Viewport.get_texture()",
		"draft_setup": "first three offers selected through wired CheckButton toggled signals; confirm pressed signal",
		"hero_mode_setup": "two rt09_mode input-action taps through the battle session",
		"party_order_setup": "PartyOrders OptionButton signals selected companion=companion, order=focus_target, target=netter; IssueButton pressed signal",
		"canonical_order_committed": {
			"actor_id": ORDERED_COMPANION_ID,
			"order": String(state.get("actors", {}).get(ORDERED_COMPANION_ID, {}).get("party_order_kind", "")),
			"target_id": String(state.get("actors", {}).get(ORDERED_COMPANION_ID, {}).get("party_order_target_id", "")),
		},
		"focus_action_observed": consequence_observed,
		"focus_action_tick": observed_at_tick,
		"final_tick": int(state.get("combat_tick", -1)),
		"terminal_result": String(state.get("terminal_result", "")),
		"actors": actor_summary,
		"evidence_limits": ["synthetic UI signal setup", "automated isolated lab trace", "not an ordinary-input human playtest", "not a world encounter"],
	}
	var manifest_file := FileAccess.open(output_dir.path_join("capture_manifest.json"), FileAccess.WRITE)
	if manifest_file == null:
		_fail("C01 focus capture could not write its manifest")
		return
	manifest_file.store_string(JSON.stringify(manifest, "\t") + "\n")
	manifest_file.close()
	print("C01_FOCUS_CAPTURE_DONE order=focus_target:%s focus_action=%s tick=%d output=%s" % [
		ORDER_TARGET_ID, str(consequence_observed), int(state.get("combat_tick", -1)), output_dir])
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


func _viewport_image() -> Image:
	var viewport_image := get_viewport().get_texture().get_image()
	if viewport_image == null or viewport_image.is_empty():
		return null
	return viewport_image


func _fail(message: String) -> void:
	push_error(message)
	get_tree().quit(1)
