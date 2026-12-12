extends "res://labs/combat_rt_lab/presentation/escort_accounts_draft.gd"
## Compact source icons and fixed details; selection order is the proposal.

const D01Icons = preload("res://labs/combat_rt_lab/presentation/d01_world_technique_icons.gd")


func _ready() -> void:
	compact_chip_layout = true
	super._ready()
	_title.text = "理招 · 乱葬岗"
	set_technique_icons_enabled(true)


func _technique_icon_for_skill(skill_id: String) -> Texture2D:
	return D01Icons.texture_for_skill(skill_id)


func _update_room_preview() -> void:
	if _preview_name == null:
		return
	super._update_room_preview()
	var definition: Dictionary = skills.get(String(skill_by_instance.get(_focused_instance, "")), {})
	if definition.is_empty():
		_purpose.text = ""
		_preview_detail.text = ""
		return
	if definition.get("support_profile", {}).get("kind", "") == "self_shield":
		_purpose.text = "凝气护体 · 刷新自身护盾"
		_preview_detail.text = "耗气%d · 护盾%d" % [int(definition.get("qi_cost", 0)),
			int(definition["support_profile"]["amount"])]
		return
	# No source card gains movement, elevation or terrain effects through copy.
	match String(definition.get("shape", "")):
		"line_projectile":
			_purpose.text = "直线飞刀 · 墓碑可挡"
		"adjacent_all":
			_purpose.text = "横扫相邻四向"
		_:
			_purpose.text = "近身单体"
	_preview_detail.text = "耗气%d · 距%d格" % [int(definition.get("qi_cost", 0)),
		int(definition.get("range_cells", 0))]
