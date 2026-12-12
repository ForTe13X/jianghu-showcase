extends Control
## Paused, local order selection. Only the owning session may submit a command.

signal proposal_staged(proposal: Dictionary)
signal resume_requested
signal cancel_requested
signal selection_changed
signal input_device_changed(gamepad: bool)

const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const UI = preload("res://assets/themes/jianghu_ui.gd")
const PartyTheme = preload("res://labs/combat_rt_lab/presentation/compact_party_order_theme.gd")
const ORDERS := ["follow", "hold_cell", "focus_target", "protect_unit", "withdraw"]
const LABELS := ["跟随", "守位", "集火", "保护", "撤离"]
var _battle: Dictionary = {}
var _names: Dictionary = {}
var _leader := ""
var _companion := ""
var _order := "follow"
var _target := ""
var _cell := Vector2i(-1, -1)
var _dirty := false
var _picking := false
var _proposal: Dictionary = {}
var _feedback := "选择指令与目标"
var _applying := false
var _axis_latched := false
var _controls: Dictionary = {}
var _panel: PanelContainer
var _actor_line: Label
var _feedback_label: Label
var _content: VBoxContainer
var _layout_pending := false
var _local_theme: Theme


func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_local_theme = PartyTheme.make()
	theme = _local_theme
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	z_index = 8
	_panel = PanelContainer.new()
	_panel.name = "OrderSheet"
	add_child(_panel)
	var skin := StyleBoxFlat.new()
	skin.bg_color = UI.SURFACE
	skin.border_color = UI.BRASS
	skin.set_border_width_all(1)
	skin.set_corner_radius_all(3)
	_panel.add_theme_stylebox_override("panel", skin)
	var margin := MarginContainer.new()
	for edge: String in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + edge, 8)
	_panel.add_child(margin)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 4)
	margin.add_child(column)
	_content = column
	var title := Label.new()
	title.text = "同行指令"
	title.add_theme_font_override("font", UI.TITLE_FONT)
	title.add_theme_color_override("font_color", UI.TEXT)
	title.add_theme_font_size_override("font_size", UI.HEADING_SIZE)
	column.add_child(title)
	_actor_line = Label.new()
	column.add_child(_actor_line)
	var companion_picker := _option(column, "CompanionPicker")
	companion_picker.item_selected.connect(_choose_companion)
	var order_picker := _option(column, "OrderPicker")
	for index: int in ORDERS.size():
		order_picker.add_item(LABELS[index])
		order_picker.set_item_metadata(index, ORDERS[index])
	order_picker.item_selected.connect(func(index: int) -> void:
		if not _applying: select_order(ORDERS[index]))
	var target_picker := _option(column, "TargetPicker")
	target_picker.item_selected.connect(func(index: int) -> void:
		if not _applying: select_target(String(target_picker.get_item_metadata(index))))
	var cell_picker := _button(column, "CellPicker", "在棋盘选格")
	cell_picker.pressed.connect(func() -> void:
		_picking = not _picking
		_feedback = "方向键移选格，确认返回" if _picking else "所选格尚未下达"
		_refresh()
		selection_changed.emit())
	_feedback_label = Label.new()
	_feedback_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_feedback_label.custom_minimum_size.y = 18
	_feedback_label.add_theme_color_override("font_color", UI.MUTED)
	column.add_child(_feedback_label)
	var buttons := HBoxContainer.new()
	buttons.add_theme_constant_override("separation", 6)
	column.add_child(buttons)
	_button(buttons, "ContinueButton", "继续").pressed.connect(func() -> void:
		if prepare_resume(): resume_requested.emit())
	_button(buttons, "CancelButton", "取消指令").pressed.connect(cancel_selection)
	resized.connect(_layout_sheet)
	_layout_sheet()
	hide()


func _option(parent: Control, key: String) -> OptionButton:
	var option := OptionButton.new()
	option.name = key
	option.custom_minimum_size = Vector2(0, 24)
	option.add_theme_font_size_override("font_size", 12)
	parent.add_child(option)
	PartyTheme.apply_option(option, _local_theme)
	option.get_popup().window_input.connect(_observe_popup_input)
	_controls[key] = option
	return option


## Observe the PopupMenu Window's device without consuming or replaying input.
func _observe_popup_input(event: InputEvent) -> void:
	if event is InputEventJoypadButton and event.is_pressed():
		input_device_changed.emit(true)
	elif event is InputEventJoypadMotion and absf((event as InputEventJoypadMotion).axis_value) >= 0.55:
		input_device_changed.emit(true)
	elif event is InputEventKey and event.is_pressed() and not event.is_echo():
		input_device_changed.emit(false)
	elif event is InputEventMouseButton and event.is_pressed():
		input_device_changed.emit(false)


func _button(parent: Control, key: String, text: String) -> Button:
	var button := Button.new()
	button.name = key
	button.text = text
	button.custom_minimum_size = Vector2(0, 24)
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.add_theme_font_size_override("font_size", 12)
	if key == "ContinueButton": button.theme_type_variation = "PartyOrderConfirm"
	parent.add_child(button)
	_controls[key] = button
	return button


func _layout_sheet() -> void:
	if not is_instance_valid(_panel): return
	var factor := minf(size.x / 640.0, size.y / 360.0)
	_panel.scale = Vector2.ONE * factor
	_panel.size = Vector2(200, _panel.get_combined_minimum_size().y)
	_panel.position = Vector2(size.x - 212 * factor, 42 * factor)
	_queue_content_fit()


func _queue_content_fit() -> void:
	if _layout_pending or not is_inside_tree(): return
	_layout_pending = true
	_fit_settled_content.call_deferred()


func _fit_settled_content() -> void:
	# Container minimum sizes settle after visibility/text changes. Always shrink
	# from content again; a previously taller order must not become a fixed blank rail.
	await get_tree().process_frame
	if not is_inside_tree(): return
	_layout_pending = false
	if is_instance_valid(_panel):
		_panel.size = Vector2(200, _panel.get_combined_minimum_size().y)


func configure_context(battle: Dictionary, leader_id: String, names: Dictionary) -> void:
	_battle = battle.duplicate(true)
	_names = names.duplicate(true)
	_leader = leader_id
	_companion = ""
	_order = "follow"
	_target = ""
	_dirty = false
	_picking = false
	_proposal.clear()
	_feedback = "选择指令与目标"
	var picker: OptionButton = _controls["CompanionPicker"]
	picker.clear()
	var ids: Array = _battle.get("actors", {}).keys()
	ids.sort()
	for id_value: Variant in ids:
		var id := String(id_value)
		var actor: Dictionary = _battle["actors"][id]
		if id == _leader or String(actor.get("side", "")) != "player" \
				or String(actor.get("control_mode", "manual")) == "manual" or not _living(actor): continue
		picker.add_item(_name(id))
		picker.set_item_metadata(picker.item_count - 1, id)
	if picker.item_count > 0:
		_companion = String(picker.get_item_metadata(0))
	picker.visible = picker.item_count > 1
	_reset_destination()
	_refresh()
	show()
	(_controls["OrderPicker"] as Control).call_deferred("grab_focus")


func control_for(key: String) -> Control:
	return _controls.get(key, null) as Control


func view_facts() -> Dictionary:
	return {"visible": visible, "battle_id": String(_battle.get("battle_id", "")),
		"companion_id": _companion, "order": _order, "target_id": _target,
		"cell": [_cell.x, _cell.y], "cell_picking": _picking, "dirty": _dirty,
		"proposal": _proposal.duplicate(true), "feedback": _feedback,
		"panel_rect": _panel.get_global_rect(), "content_rect": _content.get_global_rect(),
		"content_minimum_size": _content.get_combined_minimum_size(),
		"popup_contexts": {"OrderPicker": popup_context("OrderPicker"),
			"TargetPicker": popup_context("TargetPicker"), "CompanionPicker": popup_context("CompanionPicker")}}


## Actual popup-window/theme facts for presentation checks; never a proposal writer.
func popup_context(key: String) -> Dictionary:
	var option: OptionButton = _controls.get(key) as OptionButton
	if option == null: return {}
	var popup: PopupMenu = option.get_popup()
	var panel: StyleBoxFlat = popup.get_theme_stylebox("panel") as StyleBoxFlat
	var hover: StyleBoxFlat = popup.get_theme_stylebox("hover") as StyleBoxFlat
	var focused: int = popup.get_focused_item()
	return {"visible": popup.visible, "selected_index": option.selected,
		"focused_index": focused,
		"focused_metadata": option.get_item_metadata(focused) if focused >= 0 and focused < option.item_count else "",
		"window_position": popup.position, "window_size": popup.size,
		"content_scale_factor": popup.content_scale_factor,
		"font_path": popup.get_theme_font("font").resource_path,
		"font_size": popup.get_theme_font_size("font_size"),
		"panel_color": panel.bg_color if panel != null else Color.TRANSPARENT,
		"hover_color": hover.bg_color if hover != null else Color.TRANSPARENT,
		"focus_border": hover.border_color if hover != null else Color.TRANSPARENT}


func select_order(kind: String) -> void:
	if not ORDERS.has(kind): return
	_order = kind
	_dirty = true
	_proposal.clear()
	_picking = false
	_feedback = "继续后下达"
	_reset_destination()
	_refresh()
	selection_changed.emit()


func select_target(actor_id: String) -> void:
	if not _target_ids().has(actor_id): return
	_target = actor_id
	_dirty = true
	_proposal.clear()
	_refresh()
	selection_changed.emit()


func select_cell(cell: Vector2i) -> void:
	if _order not in ["hold_cell", "withdraw"]: return
	_cell = cell
	_dirty = true
	_proposal.clear()
	_feedback = "所选格待下达" if _cell_valid() else "此格不可用 · 请另选空地"
	_refresh()
	selection_changed.emit()


func stage_proposal() -> bool:
	if _companion.is_empty() or not _living(_battle.get("actors", {}).get(_companion, {})):
		show_feedback("同行无法行动")
		return false
	var payload := {"order": _order}
	if _order in ["follow", "focus_target", "protect_unit"]:
		if not _target_ids().has(_target):
			show_feedback("目标已不可用")
			return false
		payload["target_id"] = _target
	else:
		if not _cell_valid():
			show_feedback("此格被占或不可通行")
			return false
		payload["cell"] = [_cell.x, _cell.y]
	_proposal = {"battle_id": String(_battle.get("battle_id", "")),
		"companion_id": _companion, "payload": payload}
	_dirty = true
	_picking = false
	_feedback = "继续后下达"
	_refresh()
	proposal_staged.emit(_proposal.duplicate(true))
	selection_changed.emit()
	return true


func prepare_resume() -> bool:
	return not _dirty or stage_proposal()


func cancel_selection() -> void:
	_proposal.clear()
	_dirty = false
	_picking = false
	_feedback = "指令已取消"
	cancel_requested.emit()


func show_feedback(text: String) -> void:
	_feedback = text
	_refresh()


func clear_proposal(text: String) -> void:
	_proposal.clear()
	_dirty = false
	_picking = false
	show_feedback(text)
	selection_changed.emit()


func handle_selection_input(event: InputEvent) -> bool:
	if not visible or not _picking: return false
	if event is InputEventJoypadMotion:
		var motion := event as InputEventJoypadMotion
		if motion.axis not in [JOY_AXIS_LEFT_X, JOY_AXIS_LEFT_Y]: return false
		if absf(motion.axis_value) < 0.45:
			_axis_latched = false
			return true
		if _axis_latched or absf(motion.axis_value) < 0.6: return true
		_axis_latched = true
		select_cell(_cell + (Vector2i.RIGHT if motion.axis_value > 0 else Vector2i.LEFT)
			if motion.axis == JOY_AXIS_LEFT_X else _cell + (Vector2i.DOWN if motion.axis_value > 0 else Vector2i.UP))
		return true
	for pair: Array in [["ui_up", Vector2i.UP], ["ui_right", Vector2i.RIGHT],
		["ui_down", Vector2i.DOWN], ["ui_left", Vector2i.LEFT]]:
		if event.is_action_pressed(String(pair[0])) and not event.is_echo():
			select_cell(_cell + pair[1])
			return true
	if event.is_action_pressed("ui_accept"):
		_picking = false
		_refresh()
		selection_changed.emit()
		(_controls["CellPicker"] as Control).grab_focus()
		return true
	return false


func _choose_companion(index: int) -> void:
	if _applying: return
	_companion = String((_controls["CompanionPicker"] as OptionButton).get_item_metadata(index))
	_dirty = true
	_proposal.clear()
	_reset_destination()
	_refresh()
	selection_changed.emit()


func _reset_destination() -> void:
	var actor: Dictionary = _battle.get("actors", {}).get(_companion, {})
	_cell = Vector2i(int(actor.get("cell_x", -1)), int(actor.get("cell_y", -1)))
	if _order == "withdraw":
		var terrain: Array = _battle.get("board", {}).get("terrain", [])
		for y: int in terrain.size():
			var row := String(terrain[y])
			for x: int in row.length():
				if row.substr(x, 1) == "E":
					_cell = Vector2i(x, y)
					break
	var targets := _target_ids()
	_target = _leader if targets.has(_leader) else String(targets.front()) if not targets.is_empty() else ""


func _target_ids() -> Array[String]:
	var ids: Array[String] = []
	var side := "enemy" if _order == "focus_target" else "player"
	for value: Variant in _battle.get("actors", {}):
		var id := String(value)
		var actor: Dictionary = _battle["actors"][id]
		if id != _companion and String(actor.get("side", "")) == side and _living(actor): ids.append(id)
	ids.sort()
	return ids


func _cell_valid() -> bool:
	var cell := [_cell.x, _cell.y]
	if not Grid.is_walkable(_battle.get("board", {}), cell): return false
	var occupant := Grid.occupant_at(_battle.get("occupancy", []), cell)
	var reserved := Grid.reservation_at(_battle.get("move_reservations", []), cell)
	return (occupant.is_empty() or occupant == _companion) and (reserved.is_empty() or reserved == _companion)


func _living(actor: Dictionary) -> bool:
	return not actor.is_empty() and not bool(actor.get("is_downed", false)) \
		and not bool(actor.get("is_escaped", false)) and int(actor.get("stats", {}).get("hp", 0)) > 0


func _name(id: String) -> String:
	var named := String(_names.get(id, "")).strip_edges()
	return named if not named.is_empty() else "同行" if String(_battle.get("actors", {}).get(id, {}).get("side", "")) == "player" else "对手"


func _refresh() -> void:
	if not is_instance_valid(_actor_line): return
	_applying = true
	var actor: Dictionary = _battle.get("actors", {}).get(_companion, {})
	_actor_line.text = "%s · 血 %d/%d" % [_name(_companion), int(actor.get("stats", {}).get("hp", 0)), int(actor.get("stats", {}).get("hp_max", 0))]
	_actor_line.add_theme_font_size_override("font_size", 12)
	(_controls["OrderPicker"] as OptionButton).select(ORDERS.find(_order))
	var targets: OptionButton = _controls["TargetPicker"]
	targets.clear()
	for id: String in _target_ids():
		targets.add_item(_name(id))
		targets.set_item_metadata(targets.item_count - 1, id)
		if id == _target: targets.select(targets.item_count - 1)
	targets.visible = _order in ["follow", "focus_target", "protect_unit"]
	var cells: Button = _controls["CellPicker"]
	cells.visible = not targets.visible
	cells.text = "确认所选格" if _picking else "棋盘选格" if _dirty else "出口 · 可另选" if _order == "withdraw" else "同行脚下 · 可另选"
	_feedback_label.text = _feedback
	_feedback_label.add_theme_font_size_override("font_size", 11)
	(_controls["ContinueButton"] as Button).text = "继续并下达" if _dirty else "继续"
	_applying = false
	_queue_content_fit()
