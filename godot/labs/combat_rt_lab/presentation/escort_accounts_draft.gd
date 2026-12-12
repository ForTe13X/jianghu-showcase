extends RtDraftPanel
## Compact focus/offer/queue UI; the inherited proposal and confirmation paths stay intact.

@export var draft_context_title := "理招 · 独立试招"
@export var compact_chip_layout := false

const Motif = preload("res://labs/combat_rt_lab/presentation/draft_technique_motif.gd")
const TechniqueIcons = preload("res://labs/combat_rt_lab/presentation/escort_technique_icons.gd")
var _technique_icons_enabled := false
var _focus_icon: TextureRect
var _offer_row: Container
var _preview_name: Label
var _preview_detail: Label
var _purpose: Label
var _focus_motif: Control
var _queue_row: BoxContainer
var _focused_instance := ""
var _offer_buttons: Dictionary = {}
var _queue_labels: Array[Label] = []
var _input_note: Label
var _queue_controls: Array[HBoxContainer] = []
var _queue_icons: Array[TextureRect] = []
var _preview_stack: VBoxContainer


func _ready() -> void:
	super._ready()
	remove_child(_layout)
	_layout.queue_free()
	custom_minimum_size = Vector2.ZERO
	if compact_chip_layout:
		_build_chip_layout()
		return
	add_theme_stylebox_override("panel", _box(UI.SURFACE, UI.BRASS, 6))
	_layout = VBoxContainer.new()
	_layout.add_theme_constant_override("separation", 4)
	add_child(_layout)
	var header := HBoxContainer.new()
	_layout.add_child(header)
	_title = _label(draft_context_title, 16, UI.TEXT)
	header.add_child(_title)
	_count = _label("", 12, UI.MUTED)
	_count.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_count.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	header.add_child(_count)
	_offer_row = HBoxContainer.new()
	_offer_row.add_theme_constant_override("separation", 5)
	_layout.add_child(_offer_row)
	var focus_panel := PanelContainer.new()
	focus_panel.add_theme_stylebox_override("panel", _box(UI.RAISED, UI.LINE, 4))
	_layout.add_child(focus_panel)
	var focus_row := HBoxContainer.new()
	focus_row.add_theme_constant_override("separation", 10)
	focus_panel.add_child(focus_row)
	_focus_motif = Motif.new()
	_focus_motif.custom_minimum_size = Vector2(40, 40)
	_focus_motif.call("set_authored_display_size", 40)
	focus_row.add_child(_focus_motif)
	_focus_icon = TextureRect.new()
	_focus_icon.custom_minimum_size = Vector2(40, 40)
	_focus_icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_focus_icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_focus_icon.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_focus_icon.visible = false
	focus_row.add_child(_focus_icon)
	var focus_copy := VBoxContainer.new()
	focus_copy.add_theme_constant_override("separation", 2)
	focus_copy.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	focus_row.add_child(focus_copy)
	_preview_name = _label("待选招式", UI.HEADING_SIZE, UI.TEXT)
	focus_copy.add_child(_preview_name)
	_purpose = _label("", 12, UI.TEXT)
	_purpose.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	focus_copy.add_child(_purpose)
	_preview_detail = _label("", 12, UI.MUTED)
	_preview_detail.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	focus_copy.add_child(_preview_detail)
	_queue_row = HBoxContainer.new()
	_queue_row.add_theme_constant_override("separation", 5)
	_layout.add_child(_queue_row)
	for index: int in range(3):
		var panel := PanelContainer.new()
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		panel.add_theme_stylebox_override("panel", _box(UI.INK, UI.LINE, 3))
		_queue_row.add_child(panel)
		var column := VBoxContainer.new()
		column.add_theme_constant_override("separation", 2)
		panel.add_child(column)
		var title := _label("%d  —" % (index + 1), 12, UI.TEXT)
		title.clip_text = true
		column.add_child(title)
		_queue_labels.append(title)
		var controls := HBoxContainer.new()
		_queue_controls.append(controls)
		controls.alignment = BoxContainer.ALIGNMENT_CENTER
		controls.add_theme_constant_override("separation", 6)
		column.add_child(controls)
		for offset: int in [-1, 1]:
			var button := Button.new()
			button.text = "←" if offset < 0 else "→"
			button.custom_minimum_size = Vector2(34, 18)
			_style_button(button)
			button.pressed.connect(_shift_slot.bind(index, offset))
			controls.add_child(button)
	var footer_row := HBoxContainer.new()
	footer_row.add_theme_constant_override("separation", 8)
	_layout.add_child(footer_row)
	_input_note = _label("A 选取 · 箭头调序 · 确认后继续", 12, UI.MUTED)
	_input_note.clip_text = true
	_input_note.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	footer_row.add_child(_input_note)
	_confirm = Button.new()
	_confirm.text = "确认招序  ▶"
	_confirm.custom_minimum_size = Vector2(126, 24)
	_style_button(_confirm)
	_confirm.add_theme_stylebox_override("normal", _box(UI.RAISED, UI.FOCUS, 6))
	_confirm.pressed.connect(_confirm_selection)
	footer_row.add_child(_confirm)


func set_controller_hints(gamepad: bool) -> void:
	_input_note.text = ("A选取 · B撤回" if gamepad else "Enter选取 · Esc撤回") if compact_chip_layout else \
		("A" if gamepad else "Enter") + " 选取 · 箭头调序 · 确认后继续"


## Compact-world selection order is automatic; undo only edits this proposal.
func undo_last_selection() -> bool:
	if not compact_chip_layout or selected_instances.is_empty():
		return false
	selected_instances.pop_back()
	selection_changed.emit(false)
	_rebuild()
	return true


func set_technique_icons_enabled(enabled: bool) -> void:
	_technique_icons_enabled = enabled
	_update_room_preview()


func _build_chip_layout() -> void:
	# A compact world-only skin. The inherited proposal remains the sole local
	# selection and the session still submits its unchanged ordered instance IDs.
	add_theme_stylebox_override("panel", _box(UI.SURFACE, UI.BRASS, 4))
	_layout = VBoxContainer.new()
	_layout.add_theme_constant_override("separation", 2)
	add_child(_layout)
	var header := HBoxContainer.new()
	_layout.add_child(header)
	_title = _label("理招", UI.HEADING_SIZE, UI.TEXT)
	header.add_child(_title)
	_count = _label("", UI.CAPTION_SIZE, UI.MUTED)
	_count.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_count.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	header.add_child(_count)
	var body := HBoxContainer.new()
	body.add_theme_constant_override("separation", 4)
	_layout.add_child(body)
	var offer_column := VBoxContainer.new()
	offer_column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	offer_column.add_theme_constant_override("separation", 3)
	body.add_child(offer_column)
	var preview := PanelContainer.new()
	preview.custom_minimum_size.y = 89
	preview.add_theme_stylebox_override("panel", _box(UI.RAISED, UI.LINE, 4))
	offer_column.add_child(preview)
	_preview_stack = VBoxContainer.new()
	_preview_stack.add_theme_constant_override("separation", 2)
	preview.add_child(_preview_stack)
	var focus_row := HBoxContainer.new()
	focus_row.add_theme_constant_override("separation", 5)
	_preview_stack.add_child(focus_row)
	_focus_motif = Motif.new()
	_focus_motif.custom_minimum_size = Vector2(34, 34)
	_focus_motif.call("set_authored_display_size", 34)
	focus_row.add_child(_focus_motif)
	_focus_icon = _chip_icon(34)
	focus_row.add_child(_focus_icon)
	var copy := VBoxContainer.new()
	copy.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	copy.add_theme_constant_override("separation", 1)
	focus_row.add_child(copy)
	_preview_name = _label("待选招式", UI.HEADING_SIZE, UI.TEXT)
	_preview_name.clip_text = true
	copy.add_child(_preview_name)
	_purpose = _label("", UI.CAPTION_SIZE, UI.TEXT)
	_purpose.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	copy.add_child(_purpose)
	_preview_detail = _label("", UI.CAPTION_SIZE, UI.MUTED)
	_preview_detail.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_preview_stack.add_child(_preview_detail)
	_offer_row = GridContainer.new()
	(_offer_row as GridContainer).columns = 3
	_offer_row.add_theme_constant_override("h_separation", 4)
	_offer_row.add_theme_constant_override("v_separation", 4)
	offer_column.add_child(_offer_row)
	_queue_row = VBoxContainer.new()
	_queue_row.custom_minimum_size.x = 32
	_queue_row.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	_queue_row.add_theme_constant_override("separation", 4)
	body.add_child(_queue_row)
	for index: int in range(3):
		var panel := PanelContainer.new()
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		panel.add_theme_stylebox_override("panel", _box(UI.INK, UI.LINE, 2))
		_queue_row.add_child(panel)
		var column := VBoxContainer.new()
		column.add_theme_constant_override("separation", 1)
		panel.add_child(column)
		var title := _label("%d —" % (index + 1), UI.CAPTION_SIZE, UI.MUTED)
		title.clip_text = true
		title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		column.add_child(title)
		_queue_labels.append(title)
		var icon := _chip_icon(20)
		column.add_child(icon)
		_queue_icons.append(icon)
	var footer := HBoxContainer.new()
	footer.add_theme_constant_override("separation", 4)
	_layout.add_child(footer)
	_confirm = Button.new()
	_confirm.text = "确认 ▶"
	_confirm.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_confirm.custom_minimum_size = Vector2(104, 24)
	_style_button(_confirm)
	_confirm.add_theme_stylebox_override("normal", _box(UI.RAISED, UI.FOCUS, 3))
	_confirm.pressed.connect(_confirm_selection)
	footer.add_child(_confirm)
	_input_note = _label("A选取 · B撤回", UI.CAPTION_SIZE, UI.MUTED)
	_input_note.clip_text = true
	_layout.add_child(_input_note)
	_technique_icons_enabled = true


func _chip_icon(edge: int) -> TextureRect:
	var icon := TextureRect.new()
	icon.custom_minimum_size = Vector2(edge, edge)
	icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	icon.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return icon


func _build_chip_face(button: Button, skill_id: String, slot_index: int) -> void:
	var icon := _chip_icon(24)
	icon.texture = _technique_icon_for_skill(skill_id)
	button.add_child(icon)
	icon.set_anchors_preset(Control.PRESET_CENTER)
	icon.offset_left = -12
	icon.offset_top = -12
	icon.offset_right = 12
	icon.offset_bottom = 12
	if slot_index >= 0:
		var order := _label(str(slot_index + 1), UI.CAPTION_SIZE, UI.FOCUS)
		order.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT)
		order.offset_left = -13
		order.offset_right = -2
		order.mouse_filter = Control.MOUSE_FILTER_IGNORE
		button.add_child(order)


## Each source skin supplies one vocabulary for offers, details and queue.
func _technique_icon_for_skill(skill_id: String) -> Texture2D:
	return TechniqueIcons.texture_for_skill(skill_id)


func _box(fill: Color, edge: Color, padding: int) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = fill
	box.border_color = edge
	box.set_border_width_all(1)
	box.set_content_margin_all(padding)
	return box


func _label(copy: String, font_size: int, color: Color) -> Label:
	var label := Label.new()
	label.text = copy
	label.add_theme_font_override("font", UI.TITLE_FONT if font_size >= UI.HEADING_SIZE else UI.BODY_FONT)
	label.add_theme_font_size_override("font_size", font_size)
	label.add_theme_color_override("font_color", color)
	return label


func _style_button(button: Button) -> void:
	button.add_theme_font_override("font", UI.BODY_FONT)
	button.add_theme_color_override("font_disabled_color", UI.DISABLED)
	button.add_theme_stylebox_override("disabled", _box(UI.DISABLED_SURFACE, UI.LINE, 3))
	button.add_theme_font_size_override("font_size", 12)
	button.add_theme_color_override("font_color", UI.TEXT)
	button.add_theme_stylebox_override("normal", _box(UI.INK, UI.LINE, 3))
	button.add_theme_stylebox_override("hover", _box(UI.RAISED, UI.FOCUS, 3))
	button.add_theme_stylebox_override("pressed", _box(UI.RAISED, UI.FOCUS, 3))
	button.add_theme_stylebox_override("focus", _box(Color(0, 0, 0, 0), UI.FOCUS, 1))


func _rebuild() -> void:
	if _offer_row == null:
		return
	_focus_request_sequence += 1
	var focus := get_viewport().gui_get_focus_owner()
	var old_focus := String(focus.get_meta("draft_instance_id", "")) if focus != null else ""
	var old_action := String(focus.get_meta("draft_action", "toggle")) if focus != null else "toggle"
	for child: Node in _offer_row.get_children():
		_offer_row.remove_child(child)
		child.queue_free()
	_controls_by_instance.clear()
	_offer_buttons.clear()
	_count.text = "%d/3 · 气%d/%d" % [selected_instances.size(), displayed_qi, displayed_qi_max] if compact_chip_layout else \
		"候选 %d · 已选 %d/3 · 气 %d/%d" % [candidate_instances.size(), selected_instances.size(), displayed_qi, displayed_qi_max]
	if not candidate_instances.has(_focused_instance):
		_focused_instance = String(candidate_instances[0]) if not candidate_instances.is_empty() else ""
	for index: int in range(candidate_instances.size()):
		var instance_id := String(candidate_instances[index])
		var skill_id := String(skill_by_instance.get(instance_id, ""))
		var definition: Dictionary = skills.get(skill_id, {})
		var slot_index := selected_instances.find(instance_id)
		var button := Button.new()
		button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		button.custom_minimum_size = Vector2(0, 42 if compact_chip_layout else 40)
		button.toggle_mode = true
		button.button_pressed = slot_index >= 0
		button.text = "%s\n%s" % [String(definition.get("display_name", "—")).replace("（试招）", ""),
			"✓ %d" % (slot_index + 1) if slot_index >= 0 else "气 %d" % int(definition.get("qi_cost", 0))]
		button.clip_text = true
		button.tooltip_text = "%s · 耗气%d · 距离%d格 · 基伤%d · 破势%d · 起手%d刻" % [
			String(definition.get("display_name", "—")), int(definition.get("qi_cost", 0)),
			int(definition.get("range_cells", 0)), int(definition.get("damage", 0)),
			int(definition.get("poise_damage", 0)), int(definition.get("startup_ticks", 0))]
		if compact_chip_layout: button.tooltip_text = ""
		button.set_meta("draft_instance_id", instance_id)
		button.set_meta("draft_action", "toggle")
		_style_button(button)
		button.toggled.connect(_toggle_selection.bind(instance_id))
		button.mouse_entered.connect(_set_room_focus.bind(instance_id))
		button.focus_entered.connect(_set_room_focus.bind(instance_id))
		_offer_row.add_child(button)
		_controls_by_instance[instance_id] = {"toggle": button}
		_offer_buttons[instance_id] = button
		if compact_chip_layout:
			button.text = ""
			_build_chip_face(button, skill_id, slot_index)
		if slot_index >= 0:
			button.add_theme_stylebox_override("normal", _box(UI.RAISED, UI.FOCUS, 3))
	var buttons: Array = _offer_buttons.values()
	for index: int in range(buttons.size()):
		var button: Button = buttons[index]
		button.focus_neighbor_left = button.get_path_to(buttons[maxi(index - index % 3, index - 1)] if compact_chip_layout else buttons[maxi(0, index - 1)])
		button.focus_neighbor_right = button.get_path_to(buttons[mini(mini(buttons.size() - 1, index - index % 3 + 2), index + 1)] if compact_chip_layout else buttons[mini(buttons.size() - 1, index + 1)])
		if compact_chip_layout and index >= 3:
			button.focus_neighbor_top = button.get_path_to(buttons[index - 3])
		elif compact_chip_layout:
			button.focus_neighbor_top = button.get_path_to(button)
	for index: int in range(3):
		var name := "—"
		if index < selected_instances.size():
			var selected_id := selected_instances[index]
			name = String((skills.get(String(skill_by_instance.get(selected_id, "")), {}) as Dictionary).get("display_name", "—")).replace("（试招）", "")
		_queue_labels[index].text = str(index + 1) if compact_chip_layout else "%d  %s" % [index + 1, name]
		if compact_chip_layout:
			_queue_icons[index].texture = _technique_icon_for_skill(String(skill_by_instance.get(selected_instances[index], ""))) \
				if index < selected_instances.size() else null
		else:
			var controls: HBoxContainer = _queue_controls[index]
			(controls.get_child(0) as Button).disabled = index <= 0 or index >= selected_instances.size()
			(controls.get_child(1) as Button).disabled = index >= selected_instances.size() - 1
			if index < selected_instances.size():
				var selected_controls: Dictionary = _controls_by_instance.get(selected_instances[index], {})
				selected_controls["up"] = controls.get_child(0)
				selected_controls["down"] = controls.get_child(1)
				_controls_by_instance[selected_instances[index]] = selected_controls
				for action_index: int in range(2):
					controls.get_child(action_index).set_meta("draft_instance_id", selected_instances[index])
					controls.get_child(action_index).set_meta("draft_action", "up" if action_index == 0 else "down")
	var bottom_target: Control = _confirm
	if not compact_chip_layout:
		var first_reorder: Button = _queue_controls[0].get_child(1)
		if not first_reorder.disabled: bottom_target = first_reorder
	for index: int in range(buttons.size()):
		var offer_button: Button = buttons[index]
		var below: Control = buttons[index + 3] if compact_chip_layout and index + 3 < buttons.size() else bottom_target
		offer_button.focus_neighbor_bottom = offer_button.get_path_to(below)
	for index: int in range(_queue_controls.size()):
		var controls: HBoxContainer = _queue_controls[index]
		for child: Node in controls.get_children():
			var order_button := child as Button
			order_button.focus_neighbor_bottom = order_button.get_path_to(_confirm)
			if not buttons.is_empty():
				order_button.focus_neighbor_top = order_button.get_path_to(buttons[0])
	if not buttons.is_empty():
		var above_confirm: Control = buttons[0]
		if compact_chip_layout:
			above_confirm = buttons[mini(3, buttons.size() - 1)]
		elif bottom_target != _confirm:
			above_confirm = bottom_target
		_confirm.focus_neighbor_top = _confirm.get_path_to(above_confirm)
	else:
		_confirm.focus_neighbor_top = NodePath()
	_update_room_preview()
	if _offer_buttons.has(old_focus):
		var target := candidate_control(old_focus, old_action)
		if target == null or (target is BaseButton and (target as BaseButton).disabled):
			target = candidate_control(old_focus, "toggle")
		_defer_candidate_focus(target)


func _set_room_focus(instance_id: String) -> void:
	_focused_instance = instance_id
	_update_room_preview()


func _update_room_preview() -> void:
	var definition: Dictionary = skills.get(String(skill_by_instance.get(_focused_instance, "")), {})
	_preview_name.text = String(definition.get("display_name", "待选招式"))
	_focus_motif.call("present_skill", definition)
	_focus_motif.visible = not _technique_icons_enabled
	_focus_icon.visible = _technique_icons_enabled
	_focus_icon.texture = _technique_icon_for_skill(String(definition.get("id", ""))) \
		if _technique_icons_enabled else null
	var shape := String(definition.get("shape", ""))
	_purpose.text = "直线飞击 · 墙柱阻挡弹道" if shape == "line_projectile" else \
		"环身横扫 · 覆盖相邻四向" if shape == "adjacent_all" else "近身交锋 · 对准相邻目标"
	_preview_detail.text = "气 %d · 距离 %d格 · 基伤 %d · 破势 %d · 起手 %d刻" % [
		int(definition.get("qi_cost", 0)), int(definition.get("range_cells", 0)),
		int(definition.get("damage", 0)), int(definition.get("poise_damage", 0)),
		int(definition.get("startup_ticks", 0))]
	if compact_chip_layout:
		_purpose.text = "飞击 · 墙柱阻挡" if shape == "line_projectile" else \
			"横扫相邻四向" if shape == "adjacent_all" else "近身单体"
		_preview_detail.text = "气%d · 距%d格" % [int(definition.get("qi_cost", 0)), int(definition.get("range_cells", 0))]


func _shift_slot(index: int, offset: int) -> void:
	if index >= 0 and index < selected_instances.size():
		_move_selected(selected_instances[index], offset)
