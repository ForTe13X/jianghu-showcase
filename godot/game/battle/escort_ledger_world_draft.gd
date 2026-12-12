extends "res://labs/combat_rt_lab/presentation/escort_traversal_draft.gd"
## Local disclosure only. Ordered offers and the submitted proposal remain owned
## by the inherited panel/session; this view does not calculate battle outcomes.

var _parameter_copy: Label
var _parameter_button: Button


func _ready() -> void:
	compact_chip_layout = true
	super._ready()
	_parameter_copy = _label("", 10, Color("#aeb3a1"))
	_parameter_copy.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_parameter_copy.visible = false
	# Expanded numbers use the full module width below its icon/text row.
	# Keeping them beside the icon wrapped a narrow three-line column beyond
	# the world rails at640; the actual facts and font size remain unchanged.
	_preview_stack.add_child(_parameter_copy)
	_parameter_button = Button.new()
	_parameter_button.text = "详情"
	_parameter_button.toggle_mode = true
	_parameter_button.custom_minimum_size = Vector2(42, 24)
	_style_button(_parameter_button)
	_parameter_button.toggled.connect(_set_parameters_visible)
	_title.get_parent().add_child(_parameter_button)
	_update_room_preview()
	set_controller_hints(true)


func _rebuild() -> void:
	super._rebuild()
	if _count != null:
		_count.text = "已选 %d/3" % selected_instances.size()
	if _parameter_button != null and not candidate_instances.is_empty():
		var first := candidate_control(String(candidate_instances[0]), "toggle")
		_parameter_button.focus_neighbor_bottom = _parameter_button.get_path_to(first)
		for index: int in range(mini(3, candidate_instances.size())):
			var offer := candidate_control(String(candidate_instances[index]), "toggle")
			offer.focus_neighbor_top = offer.get_path_to(_parameter_button)


func _update_room_preview() -> void:
	super._update_room_preview()
	if _parameter_copy == null:
		return
	var definition: Dictionary = skills.get(String(skill_by_instance.get(_focused_instance, "")), {})
	if definition.is_empty():
		_parameter_copy.text = ""
		return
	var shape := String(definition.get("shape", ""))
	var kind := String(definition.get("action_kind", "attack"))
	var reach := int(definition.get("range_cells", 0))
	_purpose.text = "直线投射 · 墙柱可挡" if shape == "line_projectile" else \
		"横扫相邻四向" if shape == "adjacent_all" else "跨障 · 按指定落点收势" if shape == "lightness_link" \
		else "自身护盾" if kind == "support" else "近身单体"
	_preview_detail.text = "耗气%d" % int(definition.get("qi_cost", 0))
	if kind != "support":
		_preview_detail.text += " · " + ("跨" if shape == "lightness_link" else "距") + "%d格" % reach
	var specifics := ""
	if shape == "lightness_link":
		var profile: Dictionary = definition.get("lightness_profile", {})
		specifics = "上升 %d层 · 下降 %d层" % [int(profile.get("max_rise", 0)), int(profile.get("max_drop", 0))]
	elif kind == "support":
		specifics = "护盾 %d" % int(definition.get("support_profile", {}).get("amount", 0))
	else:
		specifics = "基础伤害 %d · 破势 %d" % [int(definition.get("damage", 0)), int(definition.get("poise_damage", 0))]
	_parameter_copy.text = specifics + "\n配置相位%d/%d/%d刻" % [
		int(definition.get("startup_ticks", 0)), int(definition.get("active_ticks", 0)),
		int(definition.get("recovery_ticks", 0))]


func _set_parameters_visible(expanded: bool) -> void:
	_parameter_copy.visible = expanded
	_parameter_button.text = "收起" if expanded else "详情"
