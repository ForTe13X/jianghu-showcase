class_name RtDraftPanel
extends PanelContainer
## Candidate picker. It only builds an ordered proposal; the session submits the command.

const UI = preload("res://assets/themes/jianghu_ui.gd")
const DraftBoardPreviewScript = preload("res://labs/combat_rt_lab/presentation/draft_board_preview.gd")
const DraftTechniqueMotifScript = preload("res://labs/combat_rt_lab/presentation/draft_technique_motif.gd")

signal confirmation_requested(instance_ids: Array)
signal selection_changed(is_selected: bool)
signal order_changed

var candidate_instances: Array = []
var skill_by_instance: Dictionary = {}
var skills: Dictionary = {}
var selected_instances: Array[String] = []
var qinghe_spar_style := false
var group_draft_style := false
var causeway_style := false
var causeway_authored_motif_preview := false
var causeway_draft_presentation_trial := false
var displayed_qi := -1
var displayed_qi_max := -1

var _layout: VBoxContainer
var _title: Label
var _count: Label
var _rows: VBoxContainer
var _confirm: Button
var _controls_by_instance: Dictionary = {}
var _causeway_body: HBoxContainer
var _causeway_preview_panel: PanelContainer
var _causeway_preview_column: VBoxContainer
var _causeway_focus_row: HBoxContainer
var _causeway_eyebrow: Label
var _causeway_preview_name: Label
var _causeway_preview_kind: Label
var _causeway_preview_motif: Control
var _causeway_preview_stats: Label
var _causeway_queue: Label
var _causeway_board_preview: Control
var _causeway_board_legend: Label
var _causeway_preview_instance := ""
var _causeway_cards_by_instance: Dictionary = {}
var _causeway_columns_by_instance: Dictionary = {}
var _causeway_tall_draft := false
var _focus_request_sequence := 0


func _ready() -> void:
	add_theme_font_override("font", UI.BODY_FONT)
	add_theme_color_override("font_color", UI.TEXT)
	custom_minimum_size = Vector2(320, 220)
	_layout = VBoxContainer.new()
	_layout.add_theme_constant_override("separation", 8)
	add_child(_layout)
	_title = Label.new()
	_title.text = "理招 / PREPARE"
	_title.add_theme_font_override("font", UI.TITLE_FONT)
	_title.add_theme_font_size_override("font_size", UI.HEADING_SIZE)
	_layout.add_child(_title)
	_count = Label.new()
	_count.add_theme_color_override("font_color", UI.MUTED)
	_layout.add_child(_count)
	_rows = VBoxContainer.new()
	_rows.add_theme_constant_override("separation", 4)
	_layout.add_child(_rows)
	var spacer := Control.new()
	spacer.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_layout.add_child(spacer)
	_confirm = Button.new()
	_confirm.text = "确认选择 / CONFIRM"
	_confirm.pressed.connect(_confirm_selection)
	_layout.add_child(_confirm)


func _exit_tree() -> void:
	# A panel may be removed and reattached before deferred calls drain.
	# Focus requested by its previous mount must not affect the new owner.
	_focus_request_sequence += 1


func set_qinghe_style(enabled: bool) -> void:
	qinghe_spar_style = enabled
	if not is_node_ready():
		return
	if enabled:
		size_flags_vertical = Control.SIZE_EXPAND_FILL
		_layout.add_theme_constant_override("separation", 4)
		_rows.add_theme_constant_override("separation", 3)
		_title.text = "清河校场 · 理招"
		_title.add_theme_color_override("font_color", UI.TEXT)
		_count.add_theme_color_override("font_color", UI.MUTED)
		var panel_style := StyleBoxFlat.new()
		panel_style.bg_color = UI.SURFACE
		panel_style.border_color = UI.BRASS
		panel_style.set_border_width_all(1)
		panel_style.set_content_margin_all(6)
		add_theme_stylebox_override("panel", panel_style)
		_confirm.text = "确认三式 · 开始交锋"
	_rebuild()


func set_group_draft_style(enabled: bool) -> void:
	group_draft_style = enabled
	if not is_node_ready():
		return
	if enabled:
		custom_minimum_size = Vector2(312, 270)
		size_flags_vertical = Control.SIZE_EXPAND_FILL
		_layout.add_theme_constant_override("separation", 2)
		_rows.add_theme_constant_override("separation", 2)
		# The count line already carries this compact panel's group/draft heading.
		_title.visible = false
		_title.text = "清河群战 · 理招"
		_title.add_theme_color_override("font_color", UI.TEXT)
		_count.add_theme_color_override("font_color", UI.MUTED)
		add_theme_stylebox_override("panel", _causeway_box(UI.SURFACE, UI.BRASS, 3))
		_confirm.text = "定招序 · 开始交锋"
		_apply_group_button_chrome(_confirm)
	_rebuild()


func set_causeway_style(enabled: bool) -> void:
	causeway_style = enabled
	if not is_node_ready():
		return
	if enabled:
		size_flags_vertical = Control.SIZE_EXPAND_FILL
		_layout.add_theme_constant_override("separation", 4)
		_rows.add_theme_constant_override("separation", 3)
		_title.text = "石桥试炼 · 理招"
		_title.add_theme_color_override("font_color", UI.TEXT)
		_count.add_theme_color_override("font_color", UI.MUTED)
		var panel_style := StyleBoxFlat.new()
		panel_style.bg_color = UI.SURFACE
		panel_style.border_color = UI.BRASS
		panel_style.set_border_width_all(1)
		panel_style.set_content_margin_all(6)
		add_theme_stylebox_override("panel", panel_style)
		_setup_causeway_layout()
		_confirm.text = "确认招序  ▶  开始交锋"
		_confirm.add_theme_stylebox_override("normal", _causeway_box(UI.RAISED, UI.BRASS, 4))
		_confirm.add_theme_stylebox_override("hover", _causeway_box(UI.RAISED, UI.FOCUS, 4))
		_confirm.add_theme_color_override("font_color", UI.TEXT)
	_apply_causeway_authored_motif_preview()
	_rebuild()


func set_causeway_authored_motif_preview(enabled: bool) -> void:
	causeway_authored_motif_preview = enabled
	if is_node_ready():
		_apply_causeway_authored_motif_preview()


func set_causeway_draft_presentation_trial(enabled: bool) -> void:
	causeway_draft_presentation_trial = enabled
	if not is_node_ready() or not causeway_style:
		return
	_title.text = "清河石桥 · 择招" if enabled else "石桥试炼 · 理招"
	_confirm.text = "定招序  ▶  踏桥交锋" if enabled else "确认招序  ▶  开始交锋"
	_causeway_eyebrow.text = "清河 / FOCUSED TECHNIQUE" if enabled else "招式详解  /  TECHNIQUE"
	_causeway_preview_panel.add_theme_stylebox_override("panel",
		_causeway_box(UI.SURFACE, UI.BRASS, 4) if enabled else _causeway_box(UI.RAISED, UI.LINE, 7))
	_causeway_preview_column.add_theme_constant_override("separation", 0 if enabled else 1)
	_causeway_focus_row.add_theme_constant_override("separation", 4 if enabled else 3)
	_causeway_preview_stats.add_theme_font_size_override("font_size", 12 if enabled else 13)
	_causeway_queue.add_theme_font_size_override("font_size", 11 if enabled else 12)
	_causeway_preview_motif.call("set_authored_display_size", 80 if enabled else 64)
	_update_causeway_responsive_layout()
	_rebuild()


func _apply_causeway_authored_motif_preview() -> void:
	if _causeway_preview_motif == null:
		return
	var use_authored := causeway_style and causeway_authored_motif_preview
	_causeway_preview_motif.call("set_authored_art_enabled", use_authored)
	_causeway_preview_column.add_theme_constant_override("separation",
		0 if causeway_draft_presentation_trial else 1 if use_authored else 3)
	_causeway_focus_row.add_theme_constant_override("separation",
		4 if causeway_draft_presentation_trial else 3 if use_authored else 5)
	_layout.add_theme_constant_override("separation", 3 if use_authored else 4)


func _causeway_box(fill: Color, border: Color, margin: int) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	box.bg_color = fill
	box.border_color = border
	box.set_border_width_all(1)
	box.set_content_margin_all(margin)
	return box


func _setup_causeway_layout() -> void:
	if _causeway_body != null:
		return
	_layout.remove_child(_rows)
	_causeway_body = HBoxContainer.new()
	_causeway_body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_causeway_body.add_theme_constant_override("separation", 5)
	_layout.add_child(_causeway_body)
	_layout.move_child(_causeway_body, 2)
	_causeway_preview_panel = PanelContainer.new()
	_causeway_preview_panel.custom_minimum_size.x = 212
	_causeway_preview_panel.add_theme_stylebox_override("panel", _causeway_box(UI.RAISED, UI.LINE, 7))
	_causeway_body.add_child(_causeway_preview_panel)
	_causeway_preview_column = VBoxContainer.new()
	_causeway_preview_column.add_theme_constant_override("separation", 3)
	_causeway_preview_panel.add_child(_causeway_preview_column)
	_causeway_eyebrow = Label.new()
	_causeway_eyebrow.text = "招式详解  /  TECHNIQUE"
	_causeway_eyebrow.add_theme_font_size_override("font_size", UI.CAPTION_SIZE)
	_causeway_eyebrow.add_theme_color_override("font_color", UI.MUTED)
	_causeway_preview_column.add_child(_causeway_eyebrow)
	_causeway_focus_row = HBoxContainer.new()
	_causeway_focus_row.add_theme_constant_override("separation", 5)
	_causeway_preview_column.add_child(_causeway_focus_row)
	_causeway_preview_motif = DraftTechniqueMotifScript.new()
	_causeway_focus_row.add_child(_causeway_preview_motif)
	var focus_text := VBoxContainer.new()
	focus_text.add_theme_constant_override("separation", 1)
	focus_text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	focus_text.alignment = BoxContainer.ALIGNMENT_CENTER
	_causeway_focus_row.add_child(focus_text)
	_causeway_preview_name = Label.new()
	_causeway_preview_name.add_theme_font_override("font", UI.TITLE_FONT)
	_causeway_preview_name.add_theme_font_size_override("font_size", UI.HEADING_SIZE)
	_causeway_preview_name.add_theme_color_override("font_color", UI.TEXT)
	_causeway_preview_name.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	focus_text.add_child(_causeway_preview_name)
	_causeway_preview_kind = Label.new()
	_causeway_preview_kind.add_theme_font_size_override("font_size", UI.CAPTION_SIZE)
	_causeway_preview_kind.add_theme_color_override("font_color", UI.JADE)
	_causeway_preview_kind.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	focus_text.add_child(_causeway_preview_kind)
	var rule := HSeparator.new()
	_causeway_preview_column.add_child(rule)
	_causeway_preview_stats = Label.new()
	_causeway_preview_stats.add_theme_font_size_override("font_size", 13)
	_causeway_preview_stats.add_theme_color_override("font_color", UI.TEXT)
	_causeway_preview_column.add_child(_causeway_preview_stats)
	var position_label := Label.new()
	position_label.text = "桥面身位"
	position_label.add_theme_font_size_override("font_size", UI.CAPTION_SIZE)
	position_label.add_theme_color_override("font_color", UI.MUTED)
	_causeway_preview_column.add_child(position_label)
	_causeway_board_preview = DraftBoardPreviewScript.new()
	_causeway_board_preview.tooltip_text = "桥面身位：青色为少侠，橙色为守桥人；铜色为阻挡"
	_causeway_preview_column.add_child(_causeway_board_preview)
	_causeway_board_legend = Label.new()
	_causeway_board_legend.text = "青 少侠  ·  橙 守桥人  ·  铜 阻挡"
	_causeway_board_legend.add_theme_font_size_override("font_size", UI.CAPTION_SIZE)
	_causeway_board_legend.add_theme_color_override("font_color", UI.MUTED)
	_causeway_board_legend.visible = false
	_causeway_preview_column.add_child(_causeway_board_legend)
	var space := Control.new()
	space.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_causeway_preview_column.add_child(space)
	var queue_label := Label.new()
	queue_label.text = "出招次序  /  COMBO"
	queue_label.add_theme_font_size_override("font_size", UI.CAPTION_SIZE)
	queue_label.add_theme_color_override("font_color", UI.MUTED)
	_causeway_preview_column.add_child(queue_label)
	_causeway_queue = Label.new()
	_causeway_queue.add_theme_font_size_override("font_size", 12)
	_causeway_queue.add_theme_color_override("font_color", UI.TEXT)
	_causeway_preview_column.add_child(_causeway_queue)
	_rows.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_causeway_body.add_child(_rows)
	_layout.get_child(3).visible = false
	resized.connect(_update_causeway_responsive_layout)
	_update_causeway_responsive_layout.call_deferred()


func _update_causeway_responsive_layout() -> void:
	if not causeway_style or _causeway_body == null:
		return
	# The 4:3 draft keeps the full 480px logical viewport. Its five offers
	# otherwise hug the top while the right half of the panel stays empty.
	# Keep the authored 16:9 composition unchanged at its 360px height.
	var viewport_size := get_viewport_rect().size
	var viewport_ratio := viewport_size.x / maxf(1.0, viewport_size.y)
	var tall := causeway_draft_presentation_trial and size.y >= 390.0 \
		and viewport_ratio < 1.5
	if tall == _causeway_tall_draft:
		return
	_causeway_tall_draft = tall
	_rows.size_flags_vertical = Control.SIZE_EXPAND_FILL if tall else Control.SIZE_FILL
	_rows.add_theme_constant_override("separation", 6 if tall else 3)
	_causeway_preview_column.add_theme_constant_override("separation", 3 if tall else 0)
	_causeway_board_preview.call("set_square_cells", tall)
	_causeway_board_legend.visible = tall
	for card in _causeway_cards_by_instance.values():
		(card as PanelContainer).size_flags_vertical = Control.SIZE_EXPAND_FILL \
			if tall else Control.SIZE_FILL
	for column in _causeway_columns_by_instance.values():
		(column as VBoxContainer).alignment = BoxContainer.ALIGNMENT_CENTER \
			if tall else BoxContainer.ALIGNMENT_BEGIN


func present_candidates(instances: Array, instance_skills: Dictionary, skill_definitions: Dictionary,
		current_qi: int = -1, max_qi: int = -1) -> void:
	candidate_instances = instances.duplicate()
	skill_by_instance = instance_skills.duplicate(true)
	skills = skill_definitions.duplicate(true)
	displayed_qi = current_qi
	displayed_qi_max = max_qi
	selected_instances.clear()
	_rebuild()
	if causeway_draft_presentation_trial and not candidate_instances.is_empty() \
			and is_visible_in_tree():
		var first_offer := candidate_control(String(candidate_instances[0]), "toggle")
		if first_offer != null:
			_defer_candidate_focus(first_offer)


func clear_selection() -> void:
	selected_instances.clear()
	_rebuild()


func candidate_control(instance_id: String, action: String) -> Control:
	var controls: Dictionary = _controls_by_instance.get(instance_id, {})
	return controls.get(action, null) as Control


func present_board_snapshot(board: Dictionary, actors: Dictionary) -> void:
	if causeway_style and _causeway_board_preview != null:
		_causeway_board_preview.call("present_snapshot", board, actors)


func _rebuild() -> void:
	if not is_node_ready():
		return
	_focus_request_sequence += 1
	var detailed_style := qinghe_spar_style or causeway_style or group_draft_style
	var focused_instance := ""
	var focused_action := ""
	var focus_owner: Control = get_viewport().gui_get_focus_owner()
	if focus_owner != null and _rows.is_ancestor_of(focus_owner):
		focused_instance = String(focus_owner.get_meta("draft_instance_id", ""))
		focused_action = String(focus_owner.get_meta("draft_action", ""))
	var focus_target: Control = null
	for child in _rows.get_children():
		child.queue_free()
	_controls_by_instance.clear()
	_causeway_cards_by_instance.clear()
	_causeway_columns_by_instance.clear()
	_count.text = "候选 %d 张 · 已选 %d / 3 · ↑↓调整出招顺序" % [
		candidate_instances.size(), selected_instances.size()]
	if detailed_style and displayed_qi >= 0:
		_count.text = "候选 %d 张 · 已选 %d / 3 · 当前内力 %d/%d · ↑↓调整出招顺序" % [
			candidate_instances.size(), selected_instances.size(), displayed_qi, displayed_qi_max]
	if causeway_style:
		_count.text = ("五式择三 · 已选 %d/3 · 内力 %d/%d · ↑↓ 调序" if causeway_draft_presentation_trial
			else "五式择至多三  ·  已选 %d/3  ·  内力 %d/%d  ·  已选招式可用 ↑↓ 调序") % [
			selected_instances.size(), displayed_qi, displayed_qi_max]
	if group_draft_style:
		_count.text = "群战五式择三 · %d/3 · 气 %d/%d · ↑↓ 调序" % [
			selected_instances.size(), displayed_qi, displayed_qi_max]
	for index in range(candidate_instances.size()):
		var instance_id := String(candidate_instances[index])
		var skill_id := String(skill_by_instance.get(instance_id, ""))
		var definition: Dictionary = skills.get(skill_id, {})
		var slot_index: int = selected_instances.find(instance_id)
		var row := HBoxContainer.new()
		if detailed_style:
			row.add_theme_constant_override("separation", 6)
		if causeway_style or group_draft_style:
			var card := PanelContainer.new()
			card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			card.size_flags_vertical = Control.SIZE_EXPAND_FILL \
				if _causeway_tall_draft else Control.SIZE_FILL
			card.add_theme_stylebox_override("panel", _causeway_offer_box(slot_index >= 0, false)
				if causeway_style else _causeway_box(UI.RAISED if slot_index >= 0 else UI.SURFACE,
				UI.FOCUS if slot_index >= 0 else UI.LINE, 1 if group_draft_style else 3))
			if group_draft_style:
				card.custom_minimum_size.y = 35
			_rows.add_child(card)
			card.add_child(row)
			if causeway_style:
				_causeway_cards_by_instance[instance_id] = card
		else:
			_rows.add_child(row)
		var toggle := CheckButton.new()
		toggle.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		var slot_label := ("第%d式" if causeway_draft_presentation_trial or group_draft_style else "槽%d") % (slot_index + 1) \
			if slot_index >= 0 else "待选"
		var reach_kind := "射" if String(definition.get("shape", "")) == "line_projectile" else "近"
		if detailed_style:
			var card_column := VBoxContainer.new()
			card_column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			if causeway_style and _causeway_tall_draft:
				card_column.alignment = BoxContainer.ALIGNMENT_CENTER
			if causeway_style:
				_causeway_columns_by_instance[instance_id] = card_column
			card_column.add_theme_constant_override("separation", 0)
			row.add_child(card_column)
			toggle.text = "%02d   %s  ·  %s%s" % [index + 1,
				String(definition.get("display_name", skill_id)), slot_label,
				"  ·  绝学" if definition.get("rarity", "standard") == "ultimate" else ""]
			card_column.add_child(toggle)
			var detail := Label.new()
			var readable_reach := "射程" if reach_kind == "射" else "近身"
			var insufficient_qi := displayed_qi >= 0 \
				and int(definition.get("qi_cost", 0)) > displayed_qi
			if group_draft_style:
				detail.text = "气%d · %s%d · 起%d · %s" % [
					int(definition.get("qi_cost", 0)), reach_kind, int(definition.get("range_cells", 0)),
					int(definition.get("startup_ticks", 0)), _group_effect_cue(definition)]
			elif causeway_style:
				detail.text = "气 %d  ·  %s %d格  ·  伤 %d" % [
					int(definition.get("qi_cost", 0)), readable_reach, int(definition.get("range_cells", 0)),
					int(definition.get("damage", 0))]
			else:
				detail.text = "耗气 %d    %s %d格    伤害 %d    破势 %d    起手 %d刻" % [
					int(definition.get("qi_cost", 0)), readable_reach, int(definition.get("range_cells", 0)),
					int(definition.get("damage", 0)), int(definition.get("poise_damage", 0)),
					int(definition.get("startup_ticks", 0))]
			if insufficient_qi:
				detail.text += "    当前气不足"
			detail.add_theme_font_size_override("font_size",
				UI.CAPTION_SIZE if group_draft_style else UI.BODY_SIZE)
			detail.add_theme_color_override("font_color",
				UI.DANGER if insufficient_qi else UI.MUTED)
			card_column.add_child(detail)
		else:
			toggle.text = "候选 %d · %s · %s · %s · 气%d %s%d 基伤%d 破势%d 起手%d" % [index + 1,
				slot_label,
				String(definition.get("display_name", skill_id)),
				"绝学" if definition.get("rarity", "standard") == "ultimate" else "普通",
				int(definition.get("qi_cost", 0)), reach_kind, int(definition.get("range_cells", 0)),
				int(definition.get("damage", 0)), int(definition.get("poise_damage", 0)),
				int(definition.get("startup_ticks", 0))]
			row.add_child(toggle)
		toggle.tooltip_text = "牌面基础值；实际伤害受目标防御影响。起手单位为战斗tick。"
		toggle.clip_text = true
		if group_draft_style:
			_apply_group_button_chrome(toggle)
		toggle.set_meta("draft_instance_id", instance_id)
		toggle.set_meta("draft_action", "toggle")
		toggle.button_pressed = selected_instances.has(instance_id)
		toggle.toggled.connect(_toggle_selection.bind(instance_id))
		if causeway_style:
			toggle.mouse_entered.connect(_show_causeway_preview.bind(instance_id))
			toggle.focus_entered.connect(_show_causeway_preview.bind(instance_id))
		var up := Button.new()
		up.text = "↑"
		up.custom_minimum_size.x = 34
		if detailed_style:
			up.custom_minimum_size.y = 32
			up.size_flags_vertical = Control.SIZE_SHRINK_CENTER
			up.tooltip_text = "将已选招式提前"
		up.disabled = slot_index <= 0
		if detailed_style:
			up.visible = slot_index >= 0
		up.set_meta("draft_instance_id", instance_id)
		up.set_meta("draft_action", "up")
		up.pressed.connect(_move_selected.bind(instance_id, -1))
		row.add_child(up)
		var down := Button.new()
		down.text = "↓"
		down.custom_minimum_size.x = 34
		if detailed_style:
			down.custom_minimum_size.y = 32
			down.size_flags_vertical = Control.SIZE_SHRINK_CENTER
			down.tooltip_text = "将已选招式后移"
		down.disabled = slot_index < 0 or slot_index >= selected_instances.size() - 1
		if detailed_style:
			down.visible = slot_index >= 0
		down.set_meta("draft_instance_id", instance_id)
		down.set_meta("draft_action", "down")
		down.pressed.connect(_move_selected.bind(instance_id, 1))
		row.add_child(down)
		_controls_by_instance[instance_id] = {"toggle": toggle, "up": up, "down": down}
		if instance_id == focused_instance:
			if focused_action == "up" and not up.disabled:
				focus_target = up
			elif focused_action == "down" and not down.disabled:
				focus_target = down
			else:
				focus_target = toggle
	if causeway_draft_presentation_trial:
		_wire_causeway_draft_focus()
	_confirm.disabled = candidate_instances.is_empty()
	if causeway_style:
		_update_causeway_preview()
	if focus_target != null:
		_defer_candidate_focus(focus_target)


func _defer_candidate_focus(target: Control) -> void:
	_focus_request_sequence += 1
	_grab_current_candidate_focus.call_deferred(
		String(target.get_meta("draft_instance_id", "")),
		String(target.get_meta("draft_action", "")),
		target.get_instance_id(), _focus_request_sequence)


func _grab_current_candidate_focus(instance_id: String, action: String,
		target_id: int, request_sequence: int) -> void:
	if request_sequence != _focus_request_sequence or is_queued_for_deletion() \
			or not is_inside_tree() or not is_visible_in_tree():
		return
	# Resolve the current control from primitive identity rather than retaining
	# a deferred call on a button that a rebuild/unmount can detach or destroy.
	var controls: Dictionary = _controls_by_instance.get(instance_id, {})
	var target_v: Variant = controls.get(action, null)
	if not is_instance_valid(target_v) or not target_v is Control:
		return
	var target := target_v as Control
	if target.get_instance_id() != target_id or target.is_queued_for_deletion() \
			or not target.is_inside_tree() or not target.is_visible_in_tree() \
			or not is_ancestor_of(target) or target.focus_mode == Control.FOCUS_NONE \
			or (target is BaseButton and (target as BaseButton).disabled):
		return
	target.grab_focus()


func _apply_group_button_chrome(button: Button) -> void:
	# Local C02 chrome: preserve focus, state colors and the original input signals.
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


func _group_effect_cue(definition: Dictionary) -> String:
	for value in definition.get("effects", []):
		var effect: Dictionary = value
		match String(effect.get("kind", "")):
			"stun":
				return "眩晕%d刻" % int(effect.get("duration_ticks", 0))
			"root":
				return "缚足%d刻" % int(effect.get("duration_ticks", 0))
	return "伤%d/势%d" % [int(definition.get("damage", 0)), int(definition.get("poise_damage", 0))]


func _wire_causeway_draft_focus() -> void:
	# Selection rebuilds all five offer controls. Their directional links must
	# point to the newly built controls, independent of geometric focus search.
	var toggles: Array[Control] = []
	for instance_id in candidate_instances:
		var toggle := candidate_control(String(instance_id), "toggle")
		if toggle != null:
			toggles.append(toggle)
	for index in range(toggles.size()):
		var controls: Dictionary = _controls_by_instance.get(String(candidate_instances[index]), {})
		for action in ["toggle", "up", "down"]:
			var control: Control = controls.get(action, null) as Control
			if control == null:
				continue
			if index > 0:
				control.focus_neighbor_top = control.get_path_to(toggles[index - 1])
			if index + 1 < toggles.size():
				control.focus_neighbor_bottom = control.get_path_to(toggles[index + 1])
			else:
				control.focus_neighbor_bottom = control.get_path_to(_confirm)
	if not toggles.is_empty():
		_confirm.focus_neighbor_top = _confirm.get_path_to(toggles[toggles.size() - 1])


func _show_causeway_preview(instance_id: String) -> void:
	_causeway_preview_instance = instance_id
	_update_causeway_preview()


func _causeway_offer_box(selected: bool, focused: bool) -> StyleBoxFlat:
	var box := StyleBoxFlat.new()
	if causeway_draft_presentation_trial:
		box.bg_color = UI.RAISED if selected else UI.SURFACE
		box.border_color = UI.FOCUS if focused else UI.FOCUS if selected else UI.LINE
		box.set_border_width_all(2 if focused else 1)
	else:
		box.bg_color = UI.RAISED if selected else UI.SURFACE
		box.border_color = UI.FOCUS if selected else UI.LINE
		box.set_border_width_all(1)
	box.set_content_margin_all(2)
	return box


func _refresh_causeway_offer_styles() -> void:
	if not causeway_draft_presentation_trial:
		return
	for instance_id in _causeway_cards_by_instance.keys():
		var card: PanelContainer = _causeway_cards_by_instance[instance_id]
		card.add_theme_stylebox_override("panel", _causeway_offer_box(
			selected_instances.has(String(instance_id)), String(instance_id) == _causeway_preview_instance))


func _update_causeway_preview() -> void:
	if _causeway_preview_name == null:
		return
	var instance_id := _causeway_preview_instance
	if not candidate_instances.has(instance_id):
		instance_id = String(candidate_instances[0]) if not candidate_instances.is_empty() else ""
	_causeway_preview_instance = instance_id
	_refresh_causeway_offer_styles()
	var skill_id := String(skill_by_instance.get(instance_id, ""))
	var definition: Dictionary = skills.get(skill_id, {})
	if _causeway_preview_motif != null:
		_causeway_preview_motif.call("present_skill", definition)
	_causeway_preview_name.text = String(definition.get("display_name", "待选招式"))
	var ranged := String(definition.get("shape", "")) == "line_projectile"
	_causeway_preview_kind.text = "远程 · 直线飞击" if ranged else "近身 · 身位交锋"
	if definition.get("rarity", "standard") == "ultimate":
		_causeway_preview_kind.text += "  /  绝学"
	var qi_cost := int(definition.get("qi_cost", 0))
	_causeway_preview_stats.text = "气 %d/%d    伤害 %d    破势 %d\n射程 %d格    起手 %d刻" % [
		qi_cost, displayed_qi, int(definition.get("damage", 0)),
		int(definition.get("poise_damage", 0)), int(definition.get("range_cells", 0)),
		int(definition.get("startup_ticks", 0))]
	_causeway_preview_stats.add_theme_color_override("font_color",
		UI.DANGER if displayed_qi >= 0 and qi_cost > displayed_qi else UI.TEXT)
	var queue_lines: Array[String] = []
	for index in range(3):
		var technique_name := "—"
		if index < selected_instances.size():
			var selected_id := String(selected_instances[index])
			var selected_skill := String(skill_by_instance.get(selected_id, ""))
			technique_name = String((skills.get(selected_skill, {}) as Dictionary).get("display_name", selected_skill))
		queue_lines.append("%d  %s" % [index + 1, technique_name])
	_causeway_queue.text = "\n".join(queue_lines)


func _toggle_selection(is_selected: bool, instance_id: String) -> void:
	if is_selected:
		if selected_instances.size() >= 3:
			_rebuild()
			return
		if not selected_instances.has(instance_id):
			selected_instances.append(instance_id)
			selection_changed.emit(true)
	else:
		if selected_instances.has(instance_id):
			selected_instances.erase(instance_id)
			selection_changed.emit(false)
	_rebuild()


func _move_selected(instance_id: String, offset: int) -> void:
	var old_index: int = selected_instances.find(instance_id)
	var new_index: int = clampi(old_index + offset, 0, selected_instances.size() - 1)
	if old_index < 0 or new_index == old_index:
		return
	selected_instances.remove_at(old_index)
	selected_instances.insert(new_index, instance_id)
	order_changed.emit()
	_rebuild()


func _confirm_selection() -> void:
	_confirm.release_focus()
	confirmation_requested.emit(selected_instances.duplicate())
