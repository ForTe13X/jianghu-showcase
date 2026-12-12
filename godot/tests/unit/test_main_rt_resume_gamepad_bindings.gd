extends GutTest
## Synthetic Main Resume regression. Source11 contact/draft is initialization,
## not travel or physical-controller proof. No InputMap binding is added, removed
## or reset by this test: the mounted owners must hand off and clean up naturally.
const MainScene = preload("res://labs/skeleton_lab/main.tscn")
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Tx = preload("res://game/battle/lu_qing_companion_transaction.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Hash = preload("res://core/state_hash.gd")
const DIR := "user://test_main_rt_resume_gamepad_bindings"
var _window: Window
var _layer: CanvasLayer
var _main: SkeletonMain
var _session: RtBattleSession
var _pending: Dictionary = {}
var _input_before: Dictionary = {}
var _prior_embedding := false
var _prior_window: Dictionary = {}


func before_all() -> void:
	var begun: Dictionary = Tx.begin(Fixture.contact_world(), "saber")
	assert_true(begun.get("ok", false), str(begun.get("diagnostic", "")))
	if not begun.get("ok", false): return
	var world: Dictionary = begun["candidate_state"]
	var prepared: Dictionary = Tx.prepare(world)
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic", "")))
	if not prepared.get("ok", false): return
	var state: Dictionary = prepared["state"]
	var begun_record: Dictionary = Codec.begin(state)
	assert_true(begun_record.get("ok", false))
	if not begun_record.get("ok", false): return
	var commands: Array[Dictionary] = []
	for id: String in state["draft_pending_actors"]:
		var cards: Array = state["actors"][id]["deck_state"]["candidates"]
		commands.append({"schema_version": 3, "battle_id": state["battle_id"],
			"delivery_tick": state["combat_tick"], "seq": int(state["actors"][id]["last_command_seq"]) + 1,
			"request_id": "resume_binding_fixture_" + id, "actor_id": id,
			"source": "manual" if id == "player" else "npc", "kind": "draft_commit",
			"payload": {"card_instance_ids": cards.slice(0, mini(3, cards.size()))}})
	var stepped: Dictionary = Step.step(state, commands)
	assert_true(stepped.get("ok", false), str(stepped.get("diagnostics", [])))
	if not stepped.get("ok", false): return
	assert_eq(stepped["state"]["phase"], "action")
	var recorded: Dictionary = Codec.append_step(begun_record["transcript"], state, commands, stepped)
	assert_true(recorded.get("ok", false), str(recorded.get("diagnostic", "")))
	if not recorded.get("ok", false): return
	var captured: Dictionary = Codec.capture_checkpoint(stepped["state"])
	assert_true(captured.get("ok", false), str(captured.get("diagnostic", "")))
	if not captured.get("ok", false): return
	var checkpoint: Dictionary = Tx.checkpoint(world, Codec.encode_checkpoint(captured["checkpoint"]), recorded["transcript"])
	assert_true(checkpoint.get("ok", false), str(checkpoint.get("diagnostic", "")))
	if checkpoint.get("ok", false): _pending = checkpoint["candidate_state"]


func before_each() -> void:
	_clean()
	_input_before = _input_map_snapshot()
	_prior_embedding = get_tree().root.gui_embed_subwindows
	_prior_window = {"size": get_tree().root.size, "content_scale_size": get_tree().root.content_scale_size,
		"content_scale_factor": get_tree().root.content_scale_factor}
	get_tree().root.gui_embed_subwindows = true


func after_each() -> void:
	await _dispose()
	get_tree().root.gui_embed_subwindows = _prior_embedding
	get_tree().root.content_scale_size = _prior_window["content_scale_size"]
	get_tree().root.content_scale_factor = _prior_window["content_scale_factor"]
	get_tree().root.size = _prior_window["size"]
	assert_eq(_input_map_snapshot(), _input_before, "Main/session disposal must restore every original action/event/deadzone without test-side repairs")
	_clean()


func _clean() -> void:
	var directory := DirAccess.open(DIR)
	if directory == null: return
	for name: String in directory.get_files(): directory.remove(name)
	DirAccess.remove_absolute(DIR)


func _frames() -> void:
	for index in 3: await get_tree().process_frame


func _dispose() -> void:
	if is_instance_valid(_main): _main.queue_free()
	await _frames()
	if is_instance_valid(_layer): _layer.queue_free()
	await _frames()
	_main = null
	_session = null
	_window = null
	_layer = null


func _watch_child(node: Node) -> void:
	if node is RtBattleSession: node.ready.connect(_freeze_mounted_clock.bind(node))


func _freeze_mounted_clock(node: Node) -> void:
	_session = node as RtBattleSession
	_session.set_process(false)
	_session.set_physics_process(false)


func _mount(dimensions: Vector2i) -> void:
	assert_false(_pending.is_empty(), "actual public source/checkpoint fixture must exist")
	if _pending.is_empty(): return
	assert_true(SaveManager.save(DIR, _pending))
	_window = get_tree().root
	_window.content_scale_size = Vector2i.ZERO
	_window.content_scale_factor = 1.0
	_window.size = dimensions
	_window.gui_embed_subwindows = true
	_window.grab_focus()
	_layer = CanvasLayer.new()
	_layer.layer = 200 # Bundled GUT's visible runner is on layer 128.
	_window.add_child(_layer)
	var host := Control.new()
	host.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_layer.add_child(host)
	host.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_main = MainScene.instantiate() as SkeletonMain
	_main.set_save_dir(DIR)
	_main.child_entered_tree.connect(_watch_child)
	host.add_child(_main)
	_main.set_physics_process(false)
	await _frames()


func _click(control: Control) -> void:
	assert_not_null(control)
	if control == null: return
	assert_true(control.is_visible_in_tree(), "real Main GUI control must be visible")
	assert_false((control as BaseButton).disabled if control is BaseButton else false)
	var point: Vector2 = control.get_global_transform_with_canvas() * (control.size * 0.5)
	assert_true(_window.get_visible_rect().has_point(point), "actual mouse point must fit its owning Window")
	var motion := InputEventMouseMotion.new()
	motion.position = point
	motion.global_position = point
	_window.push_input(motion, true)
	await get_tree().process_frame
	var hovered: Control = _window.gui_get_hovered_control()
	assert_true(hovered == control or (hovered != null and control.is_ancestor_of(hovered)),
		"real root Window mouse recipient must be %s, got %s" % [control.get_path(), hovered.get_path() if hovered != null else "none"])
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.position = point
		event.global_position = point
		event.button_index = MOUSE_BUTTON_LEFT
		event.pressed = pressed
		_window.push_input(event, true)
		await get_tree().process_frame
	await _frames()


func _pad(button: JoyButton) -> void:
	for pressed: bool in [true, false]:
		var event := InputEventJoypadButton.new()
		event.device = 0
		event.button_index = button
		event.pressed = pressed
		Input.parse_input_event(event)
		await get_tree().process_frame
	await _frames()


func _button_count(action: String, button: JoyButton) -> int:
	var count := 0
	for event: InputEvent in InputMap.action_get_events(action):
		if event is InputEventJoypadButton and (event as InputEventJoypadButton).button_index == button:
			count += 1
	return count


func _input_map_snapshot() -> Dictionary:
	var result := {}
	for action: StringName in InputMap.get_actions():
		var events: Array[String] = []
		for event: InputEvent in InputMap.action_get_events(action):
			events.append("%s|%d|%s" % [event.get_class(), event.device, event.as_text()])
		result[String(action)] = {"events": events, "deadzone": InputMap.action_get_deadzone(action)}
	return result


func _canonical() -> Dictionary:
	return {"state": Hash.of(_session.state), "world": Hash.of(_main.game_state()),
		"record": Hash.of(_session.replay_transcript), "tick": _session.state["combat_tick"]}


func test_main_resume_transfers_a_b_to_session_and_actual_popup_accept_without_binding_edits() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		var before_map := _input_map_snapshot()
		var expected_a := maxi(1, _button_count("ui_accept", JOY_BUTTON_A))
		var expected_b := maxi(1, _button_count("ui_cancel", JOY_BUTTON_B))
		await _mount(dimensions)
		if _main == null: return
		var menu: SkeletonScreen = _main.current_screen()
		var menu_ref: WeakRef = weakref(menu)
		await _click(menu.get_node("%ResumeRt") as Control)
		assert_not_null(_session, "normal Resume must mount the actual pending Source11 session")
		if _session == null: return
		assert_null(menu_ref.get_ref(), "old Menu must have exited and completed its binding cleanup")
		assert_eq(_session.state["battle_id"], _pending[World.ACTIVE_BATTLE_KEY]["battle_id"])
		assert_eq(_session.state["phase"], "action")
		var count_a := _button_count("ui_accept", JOY_BUTTON_A)
		var count_b := _button_count("ui_cancel", JOY_BUTTON_B)
		assert_eq(count_a, expected_a, "Menu exit must not erase A borrowed by the new session or add duplicates")
		assert_eq(count_b, expected_b, "Menu exit must not erase B borrowed by the new session or add duplicates")
		if count_a != expected_a or count_b != expected_b: return
		await _pad(JOY_BUTTON_START)
		assert_true(_session.paused, "actual Start must pause the resumed session")
		var sheet: Control = _session.compact_party_order_sheet
		assert_true(sheet.visible)
		var before := _canonical()
		var picker: OptionButton = sheet.call("control_for", "OrderPicker")
		var popup: PopupMenu = picker.get_popup()
		await _click(picker)
		assert_true(popup.visible, "mouse-open uses the real OptionButton, not popup() or emitted selection")
		assert_true(popup.is_embedded())
		for attempt in picker.item_count:
			var index: int = popup.get_focused_item()
			if index >= 0 and String(picker.get_item_metadata(index)) == "focus_target": break
			await _pad(JOY_BUTTON_DPAD_DOWN)
		var focused: int = popup.get_focused_item()
		assert_gte(focused, 0)
		if focused < 0: return
		assert_eq(String(picker.get_item_metadata(focused)), "focus_target")
		await _pad(JOY_BUTTON_A)
		assert_false(popup.visible, "ordinary A confirms the focused native PopupMenu item after cold Resume")
		assert_eq(String(picker.get_selected_metadata()), "focus_target")
		assert_eq(sheet.call("view_facts")["order"], "focus_target")
		assert_eq(_canonical(), before, "actual popup navigation/accept changes only the local proposal")
		await _dispose()
		assert_eq(_input_map_snapshot(), before_map, "all original bindings survive repeated Main lifecycle exactly")
		_clean()
