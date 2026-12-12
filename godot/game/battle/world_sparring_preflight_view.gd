class_name WorldSparringPreflightView
extends Control
## Read-only B01 build gate. The parent owns inspection and any eventual battle entry.

signal close_requested
signal start_requested

@onready var _build_label: Label = $Center/Panel/Content/BuildLabel
@onready var _resource_label: Label = $Center/Panel/Content/ResourceLabel
@onready var _opponent_label: Label = $Center/Panel/Content/OpponentLabel
@onready var _state_label: Label = $Center/Panel/Content/StateLabel
@onready var _setup_label: Label = $Center/Panel/Content/SetupLabel
@onready var _notice_label: Label = $Center/Panel/Content/NoticeLabel
@onready var _deck_label: Label = $Center/Panel/Content/DeckLabel
@onready var _blocker_list: VBoxContainer = $Center/Panel/Content/BlockerScroll/BlockerList
@onready var _start_button: Button = $Center/Panel/Content/Actions/StartButton
@onready var _close_button: Button = $Center/Panel/Content/Actions/CloseButton

var _inspection: Dictionary = {}
var _route_ready: bool = false


func _ready() -> void:
	_start_button.pressed.connect(_on_start_pressed)
	_close_button.pressed.connect(func() -> void: close_requested.emit())
	visible = false


## `route_ready` is supplied by the host; a completed mapper result alone does
## not imply that B02's durable battle-entry path has been installed.
func present_inspection(inspection: Dictionary, route_ready: bool = false,
		close_label: String = "返回清河镇") -> void:
	_inspection = inspection.duplicate(true)
	_route_ready = route_ready
	_close_button.text = close_label
	_render()
	visible = true
	_close_button.grab_focus()


func _render() -> void:
	var preview_value: Variant = _inspection.get("setup_preview", {})
	var preview: Dictionary = preview_value if preview_value is Dictionary else {}
	var identity_value: Variant = preview.get("world_identity", {})
	var identity: Dictionary = identity_value if identity_value is Dictionary else {}
	var loadout_id := String(identity.get("selected_loadout_id", "unknown"))
	var loadout_value: Variant = preview.get("world_loadout", {})
	var loadout: Dictionary = loadout_value if loadout_value is Dictionary else {}
	var display_name := String(loadout.get("display_name", "")).strip_edges()
	var build_label := loadout_id if display_name.is_empty() or display_name == loadout_id \
		else "%s  ·  %s" % [display_name, loadout_id]
	_build_label.text = "当前构筑：%s" % build_label
	var actor_stats_value: Variant = preview.get("rt_actor_stat_preview", {})
	if actor_stats_value is Dictionary and not (actor_stats_value as Dictionary).is_empty():
		var actor_stats: Dictionary = actor_stats_value
		_resource_label.text = "当前气血 %d/%d  ·  内力 %d/%d" % [
			int(actor_stats.get("hp", 0)), int(actor_stats.get("hp_max", 0)),
			int(actor_stats.get("qi", 0)), int(actor_stats.get("qi_max", 0))]
	else:
		_resource_label.text = "当前资源：不可用"
	var setup_preview_value: Variant = _inspection.get("setup_preview", {})
	var setup_preview: Dictionary = setup_preview_value if setup_preview_value is Dictionary else {}
	var opponent_value: Variant = setup_preview.get("opponent_preview", {})
	var opponent: Dictionary = opponent_value if opponent_value is Dictionary else {}
	var opponent_identity_value: Variant = opponent.get("world_identity", {})
	var opponent_identity: Dictionary = opponent_identity_value \
		if opponent_identity_value is Dictionary else {}
	var opponent_stats_value: Variant = opponent.get("rt_actor_stat_preview", {})
	var opponent_stats: Dictionary = opponent_stats_value \
		if opponent_stats_value is Dictionary else {}
	if opponent_identity.is_empty() or opponent_stats.is_empty():
		_opponent_label.text = "对手：来源检查不可用"
	else:
		var opponent_name := String(opponent_identity.get("display_name",
			opponent_identity.get("world_character_id", "unknown")))
		_opponent_label.text = "对手：%s · 当前气血 %d · 内力 %d/%d" % [opponent_name,
			int(opponent_stats.get("hp", 0)), int(opponent_stats.get("qi", 0)),
			int(opponent_stats.get("qi_max", 0))]
	var player_candidate_count := _candidate_deck_card_count(
		preview.get("rt_deck_candidate_preview", {}))
	var opponent_candidate_count := _candidate_deck_card_count(
		opponent.get("rt_deck_candidate_preview", {}))
	if player_candidate_count >= 0 and opponent_candidate_count >= 0:
		_notice_label.text = "只读；不改档/气血/日期/RNG，不换演示牌。离线候选牌组：你 %d 张/对手 %d 张，未纳入正式内容。" % [
			player_candidate_count, opponent_candidate_count]
		var player_deck_breakdown := _candidate_deck_breakdown(preview)
		var opponent_deck_breakdown := _candidate_deck_breakdown(opponent)
		if not player_deck_breakdown.is_empty() and not opponent_deck_breakdown.is_empty():
			_deck_label.text = "你：%s\n对手：%s" % [player_deck_breakdown,
				opponent_deck_breakdown]
		else:
			_deck_label.text = "候选牌组来源构成不可用。"
	else:
		_notice_label.text = "只读；不改档/气血/日期/RNG，不换演示牌。离线候选牌组未完成来源匹配。"
		_deck_label.text = "候选牌组来源构成不可用。"

	var reasons_value: Variant = _inspection.get("reasons", [])
	var reasons: Array = reasons_value if reasons_value is Array else []
	var mapping_ok := bool(_inspection.get("ok", false))
	var can_start := mapping_ok and _route_ready
	if not mapping_ok:
		_state_label.text = "尚有 %d 项未完成，实时切磋已拒绝" % reasons.size()
		_state_label.add_theme_color_override("font_color", Color(0.94, 0.64, 0.35))
	elif not _route_ready:
		_state_label.text = "构筑映射通过；实时切磋入口尚未接通"
		_state_label.add_theme_color_override("font_color", Color(0.86, 0.82, 0.62))
	else:
		_state_label.text = "构筑映射通过，可以进入实时切磋"
		_state_label.add_theme_color_override("font_color", Color(0.57, 0.82, 0.62))

	var setup_hash := String(_inspection.get("setup_hash", ""))
	var mapping_version := int(_inspection.get("mapping_version", 0))
	_setup_label.text = "映射版本 %d  ·  方案 %s" % [mapping_version,
		setup_hash.left(12) if not setup_hash.is_empty() else "未生成"]
	_clear_blockers()
	for reason_value in reasons:
		if reason_value is Dictionary:
			_blocker_list.add_child(_make_reason_label(reason_value as Dictionary, preview))
	if reasons.is_empty():
		var empty_label := Label.new()
		empty_label.text = "没有未完成映射项。"
		_blocker_list.add_child(empty_label)

	_start_button.disabled = not can_start
	_start_button.tooltip_text = "构筑检查或实时入口尚未通过。" if not can_start else ""


func _candidate_deck_card_count(value: Variant) -> int:
	if typeof(value) != TYPE_DICTIONARY:
		return -1
	var preview: Dictionary = value
	if String(preview.get("status", "")) != "experiment_candidate_only" \
			or not bool(preview.get("not_runtime_content", false)):
		return -1
	var deck_value: Variant = preview.get("candidate_deck", {})
	if typeof(deck_value) != TYPE_DICTIONARY:
		return -1
	var cards_value: Variant = (deck_value as Dictionary).get("cards", null)
	return (cards_value as Array).size() if typeof(cards_value) == TYPE_ARRAY else -1


func _candidate_deck_breakdown(preview: Dictionary) -> String:
	var deck_preview_value: Variant = preview.get("rt_deck_candidate_preview", {})
	if typeof(deck_preview_value) != TYPE_DICTIONARY:
		return ""
	var deck_preview: Dictionary = deck_preview_value
	if String(deck_preview.get("status", "")) != "experiment_candidate_only" \
			or not bool(deck_preview.get("not_runtime_content", false)):
		return ""
	var deck_value: Variant = deck_preview.get("candidate_deck", {})
	var profiles_value: Variant = preview.get("rt_skill_candidate_profile_preview", {})
	if typeof(deck_value) != TYPE_DICTIONARY or typeof(profiles_value) != TYPE_DICTIONARY:
		return ""
	var profiles: Dictionary = profiles_value
	var candidate_labels: Dictionary = {}
	for source_skill_id_value: Variant in profiles:
		var source_skill_id := String(source_skill_id_value)
		var profile_value: Variant = profiles[source_skill_id_value]
		if typeof(profile_value) != TYPE_DICTIONARY \
				or String((profile_value as Dictionary).get("status", "")) \
				!= "experiment_candidate_only":
			return ""
		var candidate_value: Variant = (profile_value as Dictionary).get("candidate_skill", {})
		if typeof(candidate_value) != TYPE_DICTIONARY:
			return ""
		var candidate_skill_id := String((candidate_value as Dictionary).get("id", ""))
		var label := _source_label(source_skill_id, preview)
		if candidate_skill_id.is_empty() or label.is_empty() \
				or candidate_labels.has(candidate_skill_id):
			return ""
		candidate_labels[candidate_skill_id] = label
	var cards_value: Variant = (deck_value as Dictionary).get("cards", null)
	if typeof(cards_value) != TYPE_ARRAY or (cards_value as Array).is_empty():
		return ""
	var order: Array[String] = []
	var counts: Dictionary = {}
	for card_value: Variant in cards_value:
		if typeof(card_value) != TYPE_DICTIONARY:
			return ""
		var candidate_skill_id := String((card_value as Dictionary).get("skill_id", ""))
		if not candidate_labels.has(candidate_skill_id):
			return ""
		if not counts.has(candidate_skill_id):
			order.append(candidate_skill_id)
		counts[candidate_skill_id] = int(counts.get(candidate_skill_id, 0)) + 1
	var entries: Array[String] = []
	for candidate_skill_id in order:
		entries.append("%s ×%d" % [candidate_labels[candidate_skill_id],
			int(counts[candidate_skill_id])])
	return " · ".join(entries)


func _make_reason_label(reason: Dictionary, preview: Dictionary) -> Label:
	var code := String(reason.get("code", "unknown"))
	var source_id := String(reason.get("source_id", ""))
	var source_label := _source_label(source_id, preview)
	var detail := ""
	match code:
		"unmapped_world_skill":
			detail = "武学动作、命中与出招时序尚未完成实时映射"
		"experiment_only_world_skill":
			detail = "招式有离线候选映射，尚未纳入正式实时战斗内容"
		"experiment_only_world_deck":
			detail = "牌组与来源槽位匹配，但只有离线候选，尚未纳入正式实时内容"
		"experiment_only_world_stance":
			detail = "姿态只有离线候选，实时策略未复现来源槽序"
		"unmapped_world_stance":
			detail = "来源姿态没有可用的实时映射候选"
		"unmapped_world_effect":
			detail = "招式效果尚未映射"
		"unmapped_world_target_rule":
			detail = "目标选择与当前地图拓扑尚未完成验证"
		"unmapped_world_topology":
			detail = "狭巷区域和进出路线尚未完成来源地图映射"
		"unmapped_rt_deck":
			detail = "该构筑尚无来源对应的实时牌组"
		"unmapped_world_conditions":
			detail = "出招条件尚未映射"
		"unmapped_world_stat":
			if source_id == "speed":
				detail = "身法影响出手先后，实时节奏规则尚未映射"
			elif source_id == "evasion":
				detail = "闪避影响命中率，实时命中规则尚未映射"
			else:
				detail = "世界属性尚未映射"
		"unmapped_world_poise":
			detail = "世界角色没有可核验的破势值"
		"unmapped_world_passive":
			detail = "被动心法尚未映射"
		"unmapped_world_lightness":
			detail = "轻功尚未映射"
		"locked_world_loadout":
			detail = "该构筑尚未通过世界流程解锁"
		"missing_world_loadout":
			detail = "世界构筑定义缺失，不能替换为其他构筑"
		"missing_world_skill":
			detail = "武学定义缺失，不能替换为演示牌"
		"invalid_world_state":
			detail = "世界角色数据未通过检查"
		_:
			detail = String(reason.get("detail", "此项尚未通过映射检查"))
	var label := Label.new()
	label.text = "%s：%s" % [source_label, detail] if not source_label.is_empty() else detail
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	label.tooltip_text = String(reason.get("detail", ""))
	return label


func _source_label(source_id: String, preview: Dictionary) -> String:
	if source_id.is_empty():
		return ""
	var skills_value: Variant = preview.get("world_skill_defs", {})
	if skills_value is Dictionary:
		var skills: Dictionary = skills_value
		if skills.has(source_id) and skills[source_id] is Dictionary:
			return String((skills[source_id] as Dictionary).get("display_name", source_id))
	return source_id


func _clear_blockers() -> void:
	for child in _blocker_list.get_children():
		_blocker_list.remove_child(child)
		child.queue_free()


func _on_start_pressed() -> void:
	if _start_button.disabled or not bool(_inspection.get("ok", false)) or not _route_ready:
		return
	# The signal carries intent only. The host must inspect live state again before entry.
	start_requested.emit()
