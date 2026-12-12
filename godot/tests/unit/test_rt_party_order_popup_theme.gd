extends GutTest
## Actual Source11 session in the root Window, not a SubViewport-only popup.
## Initial contact/draft setup is a declared fixture; named popup mouse/gamepad
## events below are synthetic GUI coverage, not physical-controller/native art acceptance.

const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const Scene = preload("res://game/battle/lu_qing_companion_world_session.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Tx = preload("res://game/battle/lu_qing_companion_transaction.gd")
const Hash = preload("res://core/state_hash.gd")
const UI = preload("res://assets/themes/jianghu_ui.gd")
const FONT_PATH := "res://assets/fonts/jianghu_body.tres"

var _pending: Dictionary = {}
var _prepared: Dictionary = {}
var _host_world: Dictionary = {}
var _window: Window
var _layer: CanvasLayer
var _session: RtBattleSession
var _prior_embedding := false
var _prior_window: Dictionary = {}


func before_all() -> void:
	var world: Dictionary = Fixture.contact_world()
	assert_false(world.is_empty(), "fixture must use actual public World contact plans")
	if world.is_empty(): return
	var begun: Dictionary = Tx.begin(world, "saber")
	assert_true(begun.get("ok", false), str(begun.get("diagnostic", "")))
	if not begun.get("ok", false): return
	_pending = begun["candidate_state"]
	_prepared = Tx.prepare(_pending)
	assert_true(_prepared.get("ok", false), str(_prepared.get("diagnostic", "")))


func before_each() -> void:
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


func _dispose() -> void:
	# Destroy the signal subscriber before restoring the root Window geometry.
	if is_instance_valid(_session): _session.queue_free()
	await _frames()
	if is_instance_valid(_layer): _layer.queue_free()
	await _frames()
	_window = null
	_layer = null
	_session = null


func _frames() -> void:
	for index in 3: await get_tree().process_frame


func _checkpoint(payload: String, segment: Dictionary) -> bool:
	var planned: Dictionary = Tx.checkpoint(_host_world, payload, segment)
	if not planned.get("ok", false): return false
	_host_world = planned["candidate_state"]
	return true


func _mount(dimensions: Vector2i) -> void:
	_host_world = _pending.duplicate(true)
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
	var active: Dictionary = _pending[World.ACTIVE_BATTLE_KEY]
	var entry := {"schema_version": 1, "content_directory": active["content_directory"],
		"content_hash": active["content_hash"], "scenario_id": active["scenario_id"],
		"battle_id": active["battle_id"], "seed": active["seed"],
		"checkpoint": active["checkpoint_payload"], "player_actor_id": "player"}
	_session = Scene.instantiate()
	_session.configure_materialized_pending_entry(entry, _prepared["content"], _checkpoint)
	host.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	await _frames()
	assert_false(_session.state.is_empty())
	assert_false(_session.get("_checkpoint_failed"), "the owning planner must accept the actual opening checkpoint")


func _enter_action() -> void:
	# Unit initialization through the existing session callback, not a draft-input claim.
	var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
	_session.call("_on_draft_confirmation", deck["candidates"].slice(0, 3))
	_session.set_process(false)
	_session.set_physics_process(false)
	_session.call("_release_unheld_action_blocks")
	await _frames()
	assert_eq(_session.state["phase"], "action")


func _canonical() -> Dictionary:
	return {"state": Hash.of(_session.state), "world": Hash.of(_host_world),
		"record": Hash.of(_session.replay_transcript), "tick": int(_session.state["combat_tick"]),
		"steps": _session.replay_transcript["steps"].size()}


func _click(control: Control) -> void:
	var point: Vector2 = control.get_global_transform_with_canvas() * (control.size * 0.5)
	assert_true(_window.get_visible_rect().has_point(point), "actual mouse point must be inside the owning Window: %s at %s in %s" % [control.name, point, _window.get_visible_rect()])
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


func _pad_popup(popup: PopupMenu, button: JoyButton) -> void:
	assert_true(popup.visible, "ordinary pad input is sent only after the real popup opens")
	for pressed: bool in [true, false]:
		var event := InputEventJoypadButton.new()
		event.button_index = button
		event.pressed = pressed
		# Input updates its real just-pressed state before Window dispatch, as in
		# the native preview. No item selection, focus setter or widget callback.
		Input.parse_input_event(event)
		await get_tree().process_frame
	await _frames()


func test_source_hud_draft_and_paused_copy_follow_actual_phase_for_both_devices() -> void:
	await _mount(Vector2i(640, 360))
	var hud: Control = _session.get("room_hud")
	var before := _canonical()
	for controller: bool in [false, true]:
		hud.call("present_room", _session.state, "saber", false, "", _session.actor_display_names,
			"保存并返回菜单", controller)
		var shown: Dictionary = hud.call("world_hud_facts")
		assert_eq(shown["controls"], "", "frozen draft uses its own selection/reorder hints, never live ACT buttons")
		assert_eq(shown["target_selection_hint"], "", "draft selection owns the controls; Q/E and shoulders do not cycle enemies here")
		assert_eq(shown["companion_qi_max"], 0, "actual Lu has no invented Qi resource")
	assert_eq(_canonical(), before, "context projection is read only")
	await _enter_action()
	before = _canonical()
	for controller: bool in [false, true]:
		hud.call("present_room", _session.state, "saber", false, "", _session.actor_display_names,
			"保存并返回菜单", controller)
		var shown: Dictionary = hud.call("world_hud_facts")
		assert_eq(shown["target_selection_hint"], "LB/RB选敌" if controller else "Q/E选敌")
		assert_true(String(shown["controls"]).contains("X出招") if controller else String(shown["controls"]).contains("L出招"))
	assert_eq(_canonical(), before, "live context projection is read only")
	assert_true(_session.open_compact_party_orders())
	before = _canonical()
	for controller: bool in [false, true]:
		hud.call("present_room", _session.state, "saber", true, "", _session.actor_display_names,
			"保存并返回菜单", controller)
		var shown: Dictionary = hud.call("world_hud_facts")
		var copy: String = shown["controls"]
		assert_eq(shown["target_selection_hint"], "", "paused order selection does not advertise live target cycling")
		assert_true(copy.contains("A确认") if controller else copy.contains("Enter确认"))
		assert_true(copy.contains("B返回") if controller else copy.contains("Esc返回"))
		assert_false(copy.contains("出招"), "paused selection does not advertise live attacks")
	assert_eq(_canonical(), before)


func test_actual_popup_window_has_local_dark_theme_and_fits_both_resolutions() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		await _enter_action()
		assert_true(_session.open_compact_party_orders())
		await _frames()
		var sheet: Control = _session.compact_party_order_sheet
		var option: OptionButton = sheet.call("control_for", "OrderPicker")
		var popup: PopupMenu = option.get_popup()
		var before := _canonical()
		await _click(option)
		assert_true(popup.visible, "mouse press must open the actual PopupMenu Window")
		assert_true(popup.is_embedded(), "the owning test Window must explicitly embed its real child popup")
		var context: Dictionary = sheet.call("popup_context", "OrderPicker")
		var panel: StyleBoxFlat = popup.get_theme_stylebox("panel") as StyleBoxFlat
		var hover: StyleBoxFlat = popup.get_theme_stylebox("hover") as StyleBoxFlat
		assert_not_null(panel)
		assert_not_null(hover)
		if panel != null and hover != null:
			assert_eq(panel.bg_color, UI.SURFACE, "actual Window uses the shared charcoal surface")
			assert_eq(hover.bg_color, UI.RAISED)
			assert_eq(hover.border_color, UI.FOCUS)
			assert_ne(hover.bg_color, panel.bg_color)
			assert_eq(popup.get_theme_color("font_color"), UI.TEXT)
			assert_eq(popup.get_theme_color("font_disabled_color"), UI.DISABLED)
		assert_same(popup.theme, option.theme, "the Window has the actual local control theme, not an inherited guess")
		assert_eq(context["font_path"], FONT_PATH)
		assert_eq(context["font_size"], UI.BODY_SIZE, "PopupMenu itself applies parent scale; do not double-scale its font")
		var bounds := Rect2(Vector2.ZERO, Vector2(dimensions))
		var window_rect := Rect2(Vector2(popup.position), Vector2(popup.size))
		assert_true(bounds.grow(2).encloses(window_rect), "the real expanded popup fits the owning Window")
		assert_eq(_canonical(), before, "opening, layout and theme queries do not run a command")
		popup.hide()
		await _dispose()


func test_mouse_open_then_gamepad_accept_stays_local_until_continue_records_once() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		await _enter_action()
		assert_true(_session.open_compact_party_orders())
		await _frames()
		var sheet: Control = _session.compact_party_order_sheet
		var option: OptionButton = sheet.call("control_for", "OrderPicker")
		var popup: PopupMenu = option.get_popup()
		var before := _canonical()
		await _click(option)
		assert_true(popup.visible)
		# Mouse-open may highlight -1, unlike controller-open. Follow the actual
		# item metadata through at most the finite five ordinary Down presses.
		for attempt in option.item_count:
			var focused: int = popup.get_focused_item()
			if focused >= 0 and String(option.get_item_metadata(focused)) == "focus_target": break
			await _pad_popup(popup, JOY_BUTTON_DPAD_DOWN)
		var focused: int = popup.get_focused_item()
		assert_gte(focused, 0)
		if focused < 0: return
		assert_eq(String(option.get_item_metadata(focused)), "focus_target")
		assert_true(popup.visible, "updating device copy must not rebuild or close the actual popup")
		var hud: Control = _session.get("room_hud")
		var shown: Dictionary = hud.call("world_hud_facts")
		var controls: String = shown["controls"]
		assert_true(controls.contains("A确认") and controls.contains("B返回"),
			"actual PopupMenu Dpad input updates the same controls used by the room HUD draw")
		assert_false(controls.contains("Enter") or controls.contains("Esc"),
			"popup-owned pad input must not leave keyboard-only confirmation hints")
		assert_eq(_canonical(), before, "highlighting and device-copy refresh are still local and frozen")
		await _pad_popup(popup, JOY_BUTTON_A)
		assert_false(popup.visible)
		assert_eq(String(option.get_selected_metadata()), "focus_target")
		assert_eq(sheet.call("view_facts")["order"], "focus_target")
		assert_eq(_canonical(), before, "accepting a popup item only changes local selection")
		var target: String = sheet.call("view_facts")["target_id"]
		await _click(sheet.call("control_for", "ContinueButton"))
		assert_false(_session.paused)
		assert_eq(_session.state["combat_tick"], int(before["tick"]) + 1)
		assert_eq(_session.replay_transcript["steps"].size(), int(before["steps"]) + 1)
		var last: Dictionary = _session.replay_transcript["steps"].back()
		var orders: Array[Dictionary] = []
		for command: Dictionary in last["commands"]:
			if command.get("kind", "") == "set_order": orders.append(command)
		assert_eq(orders.size(), 1)
		if orders.size() == 1:
			assert_eq(orders[0]["actor_id"], "lu_qing")
			assert_eq(orders[0]["payload"], {"order": "focus_target", "target_id": target})
		var accepted := _canonical()
		await _frames()
		assert_eq(_canonical(), accepted, "hidden sheet does not retry the accepted command")
		await _dispose()
