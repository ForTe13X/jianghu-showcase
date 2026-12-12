class_name RtPartyOrders
extends VBoxContainer
## Emits an explicit party-order command proposal; it never edits battle state.

const UI = preload("res://assets/themes/jianghu_ui.gd")

signal order_requested(companion_id: String, payload: Dictionary)
signal cell_selection_changed
signal target_selection_changed

@onready var companion_picker: OptionButton = %CompanionPicker
@onready var order_picker: OptionButton = %OrderPicker
@onready var target_picker: OptionButton = %TargetPicker
@onready var target_hint: Label = %TargetHint
@onready var cell_row: HBoxContainer = %CellRow
@onready var cell_x: SpinBox = %CellX
@onready var cell_y: SpinBox = %CellY
@onready var cell_hint: Label = %CellHint
@onready var issue_button: Button = %IssueButton

var _actor_ids: Array[String] = []
var _target_ids: Array[String] = []
var _actors_cache: Dictionary = {}
var _applying := false
var _target_cache_key := ""
var _last_order_kind := ""
var board_cell_pick_enabled := false
var board_actor_pick_enabled := false


func _ready() -> void:
	for entry in [["跟随 / Follow", "follow"], ["守格 / Hold cell", "hold_cell"],
		["集火 / Focus", "focus_target"], ["保护 / Protect", "protect_unit"],
		["撤退 / Withdraw", "withdraw"]]:
		order_picker.add_item(entry[0])
		order_picker.set_item_metadata(order_picker.item_count - 1, entry[1])
	order_picker.item_selected.connect(_on_order_changed)
	companion_picker.item_selected.connect(_on_companion_changed)
	target_picker.item_selected.connect(_on_target_changed)
	cell_x.value_changed.connect(_on_cell_value_changed)
	cell_y.value_changed.connect(_on_cell_value_changed)
	issue_button.pressed.connect(_on_issue)
	_on_order_changed(order_picker.selected)


func set_group_context_style() -> void:
	# Called by the C02 owner after this view is ready; no order selection changes.
	for label in [get_node("Title") as Label, target_hint, cell_hint]:
		label.add_theme_font_override("font", UI.BODY_FONT)
		label.add_theme_font_size_override("font_size", UI.CAPTION_SIZE)
		label.add_theme_color_override("font_color", UI.MUTED)
	for button in [companion_picker, order_picker, target_picker, issue_button]:
		button.add_theme_font_override("font", UI.BODY_FONT)
		button.add_theme_font_size_override("font_size", UI.BODY_SIZE)
		button.custom_minimum_size.y = 24.0
		for state_name in ["normal", "hover", "pressed", "disabled", "hover_pressed"]:
			if not button.has_theme_stylebox(state_name):
				continue
			var style := button.get_theme_stylebox(state_name).duplicate() as StyleBox
			style.set_content_margin(SIDE_TOP, 2.0)
			style.set_content_margin(SIDE_BOTTOM, 2.0)
			button.add_theme_stylebox_override(state_name, style)
	for spin in [cell_x, cell_y]:
		spin.custom_minimum_size.y = 24.0
		var edit: LineEdit = spin.get_line_edit()
		edit.add_theme_font_override("font", UI.BODY_FONT)
		edit.add_theme_font_size_override("font_size", UI.BODY_SIZE)
		for state_name in ["normal", "read_only"]:
			if not edit.has_theme_stylebox(state_name):
				continue
			var style := edit.get_theme_stylebox(state_name).duplicate() as StyleBox
			style.set_content_margin(SIDE_TOP, 2.0)
			style.set_content_margin(SIDE_BOTTOM, 2.0)
			edit.add_theme_stylebox_override(state_name, style)


func present_actors(actors: Dictionary, leader_id: String) -> void:
	_applying = true
	var old_companion_id := ""
	if companion_picker.selected >= 0:
		old_companion_id = String(companion_picker.get_item_metadata(companion_picker.selected))
	var next_actor_ids: Array[String] = []
	var next_labels: Dictionary = {}
	_actors_cache = actors
	var actor_ids: Array = actors.keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = actors[actor_id]
		if actor_id != leader_id and actor["side"] == "player" \
				and not bool(actor["is_downed"]) and not bool(actor.get("is_escaped", false)) \
				and String(actor.get("control_mode", "manual")) != "manual":
			next_actor_ids.append(actor_id)
			next_labels[actor_id] = "%s  ·  %s" % [actor_id, String(actor.get("party_order_kind", ""))]
	if next_actor_ids != _actor_ids:
		companion_picker.clear()
		for actor_id in next_actor_ids:
			companion_picker.add_item(String(next_labels[actor_id]))
			companion_picker.set_item_metadata(companion_picker.item_count - 1, actor_id)
		_actor_ids = next_actor_ids
		for option_index in companion_picker.item_count:
			if String(companion_picker.get_item_metadata(option_index)) == old_companion_id:
				companion_picker.select(option_index)
				break
		if companion_picker.selected < 0 and companion_picker.item_count > 0:
			companion_picker.select(0)
	else:
		for option_index in companion_picker.item_count:
			var actor_id := String(companion_picker.get_item_metadata(option_index))
			if String(companion_picker.get_item_text(option_index)) != String(next_labels[actor_id]):
				companion_picker.set_item_text(option_index, String(next_labels[actor_id]))
	visible = not _actor_ids.is_empty()
	issue_button.disabled = _actor_ids.is_empty()
	_applying = false
	var new_companion_id := ""
	if companion_picker.selected >= 0:
		new_companion_id = String(companion_picker.get_item_metadata(companion_picker.selected))
	if new_companion_id != old_companion_id:
		_set_order_cell_to_companion()
	_on_order_changed(order_picker.selected)


func _on_order_changed(_index: int) -> void:
	if not is_node_ready():
		return
	var order := String(order_picker.get_item_metadata(order_picker.selected))
	var target_order := order in ["follow", "focus_target", "protect_unit"]
	var cell_order := order in ["hold_cell", "withdraw"]
	if cell_order and _last_order_kind not in ["hold_cell", "withdraw"]:
		_set_order_cell_to_companion()
	target_picker.visible = target_order
	target_hint.visible = target_order
	cell_row.visible = cell_order
	cell_hint.visible = cell_order
	if order != _last_order_kind and cell_order:
		cell_hint.text = _default_cell_hint()
	var order_changed := order != _last_order_kind
	_last_order_kind = order
	if target_order:
		_rebuild_targets(order)
		if order_changed:
			target_hint.text = _default_target_hint()
	issue_button.disabled = _actor_ids.is_empty() or (target_order and target_picker.item_count == 0)
	cell_selection_changed.emit()
	target_selection_changed.emit()


func _on_companion_changed(_index: int) -> void:
	_set_order_cell_to_companion()
	_on_order_changed(order_picker.selected)


func _rebuild_targets(order: String) -> void:
	var companion_id := "" if companion_picker.selected < 0 else \
		String(companion_picker.get_item_metadata(companion_picker.selected))
	var actor_ids: Array = _actors_cache.keys()
	actor_ids.sort()
	var signature := "%s|%s" % [order, companion_id]
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = _actors_cache[actor_id]
		signature += "|%s:%s:%s:%s" % [actor_id, String(actor["side"]),
			str(bool(actor["is_downed"])), str(bool(actor.get("is_escaped", false)))]
	if signature == _target_cache_key:
		if target_picker.item_count == 0:
			target_hint.text = "无可选目标 / NO TARGET"
		return
	var old_target_id := ""
	if target_picker.selected >= 0:
		old_target_id = String(target_picker.get_item_metadata(target_picker.selected))
	_target_cache_key = signature
	target_picker.clear()
	_target_ids.clear()
	for actor_id_value in _actors_cache.keys():
		var actor_id := String(actor_id_value)
		var actor: Dictionary = _actors_cache[actor_id]
		if actor_id == companion_id \
				or bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)):
			continue
		var valid: bool = (order == "focus_target" and actor["side"] == "enemy") \
			or (order in ["follow", "protect_unit"] and actor["side"] == "player")
		if not valid:
			continue
		target_picker.add_item(("FOE  " if actor["side"] == "enemy" else "ALLY  ") + actor_id)
		target_picker.set_item_metadata(target_picker.item_count - 1, actor_id)
		_target_ids.append(actor_id)
	if target_picker.item_count > 0:
		var selected_index := 0
		for option_index in target_picker.item_count:
			if String(target_picker.get_item_metadata(option_index)) == old_target_id:
				selected_index = option_index
				break
		target_picker.select(selected_index)
	if target_picker.item_count == 0:
		target_hint.text = "无可选目标 / NO TARGET"
	elif old_target_id != selected_target_id():
		target_hint.text = _default_target_hint()
	target_selection_changed.emit()


func _set_order_cell_to_companion() -> void:
	if companion_picker.selected < 0:
		return
	var companion_id := String(companion_picker.get_item_metadata(companion_picker.selected))
	if not _actors_cache.has(companion_id):
		return
	var actor: Dictionary = _actors_cache[companion_id]
	cell_x.value = int(actor["cell_x"])
	cell_y.value = int(actor["cell_y"])
	cell_selection_changed.emit()


func selected_companion_id() -> String:
	return "" if companion_picker.selected < 0 else \
		String(companion_picker.get_item_metadata(companion_picker.selected))


func set_board_cell_pick_enabled(enabled: bool) -> void:
	if board_cell_pick_enabled == enabled:
		return
	board_cell_pick_enabled = enabled
	if cell_order_active():
		cell_hint.text = _default_cell_hint()


func set_board_actor_pick_enabled(enabled: bool) -> void:
	if board_actor_pick_enabled == enabled:
		return
	board_actor_pick_enabled = enabled
	if target_order_active():
		target_hint.text = _default_target_hint()


func _default_target_hint() -> String:
	if target_order_active() and target_picker.item_count == 0:
		return "无可选目标 / NO TARGET"
	return "点角色选目标 / CLICK ACTOR" if board_actor_pick_enabled \
		else "选择目标 / SELECT TARGET"


func _default_cell_hint() -> String:
	return "点战盘选空格 / CLICK A FREE CELL" if board_cell_pick_enabled \
		else "设定格位 X/Y / SET CELL X/Y"


func cell_order_active() -> bool:
	return order_picker.selected >= 0 and String(
		order_picker.get_item_metadata(order_picker.selected)) in ["hold_cell", "withdraw"]


func target_order_active() -> bool:
	return selected_order_kind() in ["follow", "focus_target", "protect_unit"]


func selected_order_kind() -> String:
	return "" if order_picker.selected < 0 else \
		String(order_picker.get_item_metadata(order_picker.selected))


func selected_target_id() -> String:
	return "" if target_picker.selected < 0 else \
		String(target_picker.get_item_metadata(target_picker.selected))


func select_target(actor_id: String) -> bool:
	if not target_order_active():
		return false
	for option_index in target_picker.item_count:
		if String(target_picker.get_item_metadata(option_index)) == actor_id:
			target_picker.select(option_index)
			_on_target_changed(option_index)
			return true
	return false


func show_target_feedback(message: String) -> void:
	if target_order_active():
		target_hint.text = message


func _on_target_changed(_index: int) -> void:
	if target_order_active():
		target_hint.text = "已选 %s · 下达后生效 / ISSUE TO APPLY" % selected_target_id()
	target_selection_changed.emit()


func selected_cell() -> Vector2i:
	return Vector2i(int(cell_x.value), int(cell_y.value))


func select_cell(cell: Vector2i) -> void:
	if not cell_order_active():
		return
	cell_x.value = cell.x
	cell_y.value = cell.y
	cell_hint.text = "已选 %d,%d · 下达后生效 / ISSUE TO APPLY" % [cell.x, cell.y]
	cell_selection_changed.emit()


func show_cell_feedback(message: String) -> void:
	if cell_order_active():
		cell_hint.text = message


func _on_cell_value_changed(_value: float) -> void:
	if cell_order_active():
		cell_hint.text = "已选 %d,%d · 下达后生效 / ISSUE TO APPLY" % [
			int(cell_x.value), int(cell_y.value)]
	cell_selection_changed.emit()


func _on_issue() -> void:
	if _applying or _actor_ids.is_empty() or companion_picker.selected < 0:
		return
	var order := String(order_picker.get_item_metadata(order_picker.selected))
	var payload := {"order": order}
	if order in ["follow", "focus_target", "protect_unit"]:
		if target_picker.selected < 0:
			return
		payload["target_id"] = String(target_picker.get_item_metadata(target_picker.selected))
	else:
		payload["cell"] = [int(cell_x.value), int(cell_y.value)]
	order_requested.emit(String(companion_picker.get_item_metadata(companion_picker.selected)), payload)
