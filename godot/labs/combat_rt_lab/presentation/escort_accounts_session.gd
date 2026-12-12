extends RtBattleSession
## Scene-owned room skin. All commands, ticks, draft recycling and replay stay inherited.

const RoomHud = preload("res://labs/combat_rt_lab/presentation/escort_accounts_hud.gd")
const UI = preload("res://assets/themes/jianghu_ui.gd")
const ROOM_FONT = UI.BODY_FONT
const ROOM_MOVE_OFFSETS := {"rt08_up": Vector2i.UP, "rt08_down": Vector2i.DOWN,
	"rt08_left": Vector2i.LEFT, "rt08_right": Vector2i.RIGHT}
@export var standalone_exit_button_text := "退出试验"
var room_hud: Control
var _room_pause: Button
var _room_exit: Button
var _room_built := false
var _room_terminal_focus_shown := false
var _room_next_move_input_tick := 0
var _room_move_input_action := ""
var _room_draft_layout_pending := false
var _room_focus_request_sequence := 0
var _room_draft_cancel_pressed := false
var _chip_draft_backdrop: ColorRect


func _ready() -> void:
	super._ready()
	var room_theme := Theme.new()
	room_theme.default_font = ROOM_FONT
	room_theme.default_font_size = 12
	theme = room_theme
	board_view.reparent(self)
	board_view.custom_minimum_size = Vector2.ZERO
	board_view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	board_view.add_theme_stylebox_override("panel", StyleBoxEmpty.new())
	board_view.board_title.hide()
	board_view.board_subtitle.hide()
	var padding: MarginContainer = board_view.get_node("Padding")
	for key: String in ["margin_left", "margin_right", "margin_top", "margin_bottom"]:
		padding.add_theme_constant_override(key, 0)
	(board_view.get_node("Padding/Layout") as VBoxContainer).add_theme_constant_override("separation", 0)
	board_view.canvas.custom_minimum_size = Vector2.ZERO
	board_view.canvas.mouse_filter = Control.MOUSE_FILTER_IGNORE
	room_hud = RoomHud.new()
	room_hud.name = "RoomHud"
	add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	room_hud.z_index = 5
	draft_panel.reparent(self)
	draft_panel.set_anchors_and_offsets_preset(Control.PRESET_TOP_LEFT)
	draft_panel.z_index = 20
	draft_panel.minimum_size_changed.connect(_queue_room_draft_layout)
	draft_panel.visibility_changed.connect(_sync_chip_draft_backdrop)
	resized.connect(_queue_room_draft_layout)
	_room_pause = _room_button("Start · 暂停", _on_pause_button)
	_room_exit = _room_button(standalone_exit_button_text, _request_exit)
	_room_pause.focus_neighbor_bottom = _room_pause.get_path_to(_room_exit)
	_room_exit.focus_neighbor_top = _room_exit.get_path_to(_room_pause)
	_room_built = true
	_room_draft_cancel_pressed = _action_is_held("ui_cancel")
	_refresh()
	_queue_room_draft_layout()


func _exit_tree() -> void:
	_room_focus_request_sequence += 1
	super._exit_tree()


func _room_button(copy: String, callback: Callable) -> Button:
	var button := Button.new()
	button.text = copy
	button.add_theme_font_size_override("font_size", 12)
	button.add_theme_color_override("font_color", UI.TEXT)
	var style := StyleBoxFlat.new()
	style.bg_color = UI.SURFACE
	style.border_color = UI.LINE
	style.set_border_width_all(1)
	style.set_content_margin_all(3)
	button.add_theme_stylebox_override("normal", style)
	button.add_theme_stylebox_override("hover", UI.box(UI.RAISED, UI.FOCUS, 1, 3))
	button.add_theme_stylebox_override("focus", UI.focus_box())
	button.add_theme_stylebox_override("disabled", UI.box(UI.DISABLED_SURFACE, UI.LINE, 1, 3))
	button.add_theme_color_override("font_disabled_color", UI.DISABLED)
	button.pressed.connect(callback)
	add_child(button)
	button.z_index = 25
	return button


func _apply_compact_layout(_hero: Dictionary, _actor_deck: Dictionary, _phase: String) -> void:
	# This subclass supplies its own full-screen layout at every viewport size.
	_compact = false


func _refresh() -> void:
	super._refresh()
	if not _room_built:
		return
	margin.hide()
	pause_button.hide()
	board_view.show()
	prepared_queue.hide()
	board_view.set_combat_target_selection(false)
	room_hud.call("present_room", state, _target_id, paused, _last_diagnostic,
		actor_display_names, standalone_exit_button_text, _causeway_gamepad_hints)
	draft_panel.call("set_controller_hints", _causeway_gamepad_hints)
	var display_scale := clampf(size.x / 640.0, 1.0, 2.0)
	var terminal := not String(state.get("terminal_result", "")).is_empty()
	_room_pause.position = Vector2(size.x - 104 * display_scale, 81 * display_scale)
	_room_pause.size = Vector2(95 * display_scale, 23 * display_scale)
	_room_pause.text = ("Start" if _causeway_gamepad_hints else "Space") \
		+ (" · 继续" if paused else " · 暂停")
	_room_exit.position = Vector2(size.x - 104 * display_scale,
		(81 if _is_terminal_drained(state) else 108) * display_scale)
	_room_exit.size = Vector2(95 * display_scale, 23 * display_scale)
	_room_exit.disabled = terminal and not _is_terminal_drained(state)
	_room_pause.visible = not draft_panel.visible and not _is_terminal_drained(state)
	_room_exit.visible = not draft_panel.visible
	if _is_terminal_drained(state) and not _room_terminal_focus_shown:
		_room_terminal_focus_shown = true
		_defer_room_focus(true)
	_layout_room_draft()


func _defer_room_focus(terminal_focus: bool) -> void:
	_room_focus_request_sequence += 1
	var target := _room_exit if terminal_focus else _room_pause
	_grab_current_room_focus.call_deferred(
		terminal_focus, target.get_instance_id(), _room_focus_request_sequence)


func _grab_current_room_focus(terminal_focus: bool, target_id: int,
		request_sequence: int) -> void:
	if request_sequence != _room_focus_request_sequence or is_queued_for_deletion() \
			or not is_inside_tree() or not is_visible_in_tree():
		return
	if terminal_focus and not _is_terminal_drained(state):
		return
	if not terminal_focus and (not paused or _is_terminal_drained(state)):
		return
	var target := _room_exit if terminal_focus else _room_pause
	if not is_instance_valid(target) or target.get_instance_id() != target_id \
			or target.is_queued_for_deletion() or not target.is_inside_tree() \
			or not target.is_visible_in_tree() or not is_ancestor_of(target) \
			or target.disabled or target.focus_mode == Control.FOCUS_NONE:
		return
	target.grab_focus()


func _queue_room_draft_layout() -> void:
	if not _room_built or _room_draft_layout_pending:
		return
	_room_draft_layout_pending = true
	_layout_room_draft.call_deferred()


func _layout_room_draft() -> void:
	_room_draft_layout_pending = false
	if not _room_built:
		return
	# Reparenting briefly measures wrapped text at the old narrow width. Fit
	# again when that computed minimum settles, including a frozen fresh draft.
	draft_panel.custom_minimum_size = Vector2.ZERO
	var draft_width := minf(size.x - 24, 760)
	draft_panel.position = Vector2((size.x - draft_width) * 0.5, maxf(58, (size.y - 218) * 0.5))
	draft_panel.size = Vector2(draft_width, 218)


## Shared world ACT presentation partition, expressed in physical pixels.
## The board renderer uses board_rect as real content bounds, not an overlay.
static func chip_draft_layout(canvas_size: Vector2, content_rect: Rect2) -> Dictionary:
	var factor := maxf(0.5, minf(canvas_size.x / 640.0, canvas_size.y / 360.0))
	var sidebar := Rect2(content_rect.position + Vector2(6, 4) * factor,
		Vector2(188 * factor, maxf(1, content_rect.size.y - 8 * factor)))
	var board := Rect2(content_rect.position + Vector2(200 * factor, 0),
		Vector2(maxf(1, content_rect.size.x - 200 * factor), content_rect.size.y))
	return {"scale": factor, "sidebar_rect": sidebar, "board_rect": board}


func _fit_chip_draft(content_rect: Rect2) -> void:
	var layout := chip_draft_layout(size, content_rect)
	var factor: float = layout["scale"]
	var sidebar: Rect2 = layout["sidebar_rect"]
	draft_panel.custom_minimum_size = Vector2.ZERO
	draft_panel.scale = Vector2.ONE * factor
	draft_panel.size = Vector2(sidebar.size.x / factor, 0)
	draft_panel.size.y = draft_panel.get_combined_minimum_size().y
	draft_panel.position = sidebar.position
	_sync_chip_draft_backdrop()


func _sync_chip_draft_backdrop() -> void:
	if not _room_built or draft_panel.get("compact_chip_layout") != true: return
	if not draft_panel.is_visible_in_tree():
		if is_instance_valid(_chip_draft_backdrop): _chip_draft_backdrop.hide()
		return
	if not is_inside_tree() or is_queued_for_deletion(): return
	if not is_instance_valid(_chip_draft_backdrop):
		_chip_draft_backdrop = ColorRect.new()
		_chip_draft_backdrop.name = "ChipDraftBackdrop"
		_chip_draft_backdrop.color = UI.SURFACE
		_chip_draft_backdrop.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_chip_draft_backdrop.focus_mode = Control.FOCUS_NONE
		_chip_draft_backdrop.z_index = -2
		draft_panel.get_parent().add_child(_chip_draft_backdrop)
	elif _chip_draft_backdrop.get_parent() != draft_panel.get_parent():
		_chip_draft_backdrop.reparent(draft_panel.get_parent(), false)
	# Civilian UI uses a CanvasLayer while its session remains in the Town's
	# camera canvas. A real sibling follows the draft's actual screen space.
	var layout := chip_draft_layout(size, Rect2(Vector2.ZERO, size))
	var board_rect: Rect2 = layout["board_rect"]
	_chip_draft_backdrop.position = Vector2.ZERO
	_chip_draft_backdrop.size = Vector2(board_rect.position.x, size.y)
	_chip_draft_backdrop.show()


func _run_recorded_step(commands: Array) -> Dictionary:
	var result := super._run_recorded_step(commands)
	if bool(result.get("ok", false)) and board_view != null \
			and board_view.canvas.has_method("present_room_events"):
		board_view.canvas.call("present_room_events", result.get("events", []))
	return result


func _toggle_pause() -> void:
	if _room_built and _is_terminal_drained(state) and not _checkpoint_failed:
		_room_exit.grab_focus()
		return
	super._toggle_pause()
	if _room_pause != null:
		if paused:
			_defer_room_focus(false)
		else:
			_room_pause.release_focus()
			if draft_panel.visible:
				_controller_draft_focus_pending = true


func _toggle_causeway_ui_focus() -> void:
	if not _room_built or state.is_empty():
		return
	if _is_terminal_drained(state):
		_room_exit.grab_focus()
		return
	if String(state.get("phase", "")) != "action":
		return
	var focused := get_viewport().gui_get_focus_owner()
	if focused != null and is_ancestor_of(focused):
		focused.release_focus()
	else:
		_room_pause.grab_focus()


func _input(event: InputEvent) -> void:
	var compact_world: bool = _room_built and draft_panel.get("compact_chip_layout") == true
	if compact_world:
		var fresh_cancel := event.is_action_pressed("ui_cancel") \
			and not _room_draft_cancel_pressed and not event.is_echo()
		if event.is_action_released("ui_cancel"):
			_room_draft_cancel_pressed = false
		elif event.is_action_pressed("ui_cancel"):
			# Track the whole session, so a press held through help/pause/action
			# cannot become a fresh undo when the picker appears again.
			_room_draft_cancel_pressed = true
		if help_overlay.visible and event.is_action_pressed("ui_cancel"):
			super._input(event)
			return
		if not paused and draft_panel.is_visible_in_tree() and event.is_action_pressed("ui_cancel"):
			_set_causeway_command_hints(event is InputEventJoypadButton)
			if fresh_cancel:
				draft_panel.call("undo_last_selection")
			# B/Esc belongs to the visible local picker, including an empty queue.
			get_viewport().set_input_as_handled()
			return
	if _room_built and paused and event.is_action_pressed("ui_cancel"):
		_set_causeway_command_hints(event is InputEventJoypadButton)
		_room_pause.grab_focus()
		get_viewport().set_input_as_handled()
		return
	super._input(event)


func _set_pause_reason(reason: String, active: bool) -> void:
	if reason == "focus_lost" and _room_built and draft_panel.get("compact_chip_layout") == true:
		_room_draft_cancel_pressed = (_room_draft_cancel_pressed or _action_is_held("ui_cancel")) \
			if active else _action_is_held("ui_cancel")
	super._set_pause_reason(reason, active)


func _set_causeway_command_hints(gamepad: bool) -> void:
	var changed := _causeway_gamepad_hints != gamepad
	super._set_causeway_command_hints(gamepad)
	if changed and _room_built:
		_refresh()


func _action_just_pressed(action_name: String) -> bool:
	if not ROOM_MOVE_OFFSETS.has(action_name):
		return super._action_just_pressed(action_name)
	# A held direction proposes further cardinal steps. The reducer still owns
	# walkability, reservations, movement duration and control restrictions.
	if not _action_pressed(action_name) or state.is_empty() or _hero_id.is_empty():
		return false
	var hero: Dictionary = state.get("actors", {}).get(_hero_id, {})
	var tick := int(state.get("combat_tick", 0))
	if hero.is_empty() or bool(hero.get("is_moving", false)) \
			or bool(hero.get("is_downed", false)) or bool(hero.get("is_escaped", false)) \
			or tick < int(hero.get("hard_cc_until_tick", 0)) \
			or tick < int(hero.get("root_until_tick", 0)):
		return false
	var destination := Vector2i(int(hero["cell_x"]), int(hero["cell_y"])) \
		+ (ROOM_MOVE_OFFSETS[action_name] as Vector2i)
	var board: Dictionary = state.get("board", {})
	if destination.x < 0 or destination.y < 0 or destination.x >= int(board.get("width", 0)) \
			or destination.y >= int(board.get("height", 0)):
		return false
	if action_name == _room_move_input_action and tick < _room_next_move_input_tick:
		return false
	_room_move_input_action = action_name
	_room_next_move_input_tick = tick + _room_move_input_interval(hero, destination)
	return true


func _room_move_input_interval(_hero: Dictionary, _destination: Vector2i) -> int:
	return maxi(1, int(state.get("move_ticks_per_cell", 1)))
