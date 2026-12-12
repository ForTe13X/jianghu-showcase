extends "res://labs/combat_rt_lab/presentation/escort_accounts_draft.gd"
## Source skill definitions supply both icons and tactical descriptions.

func _ready() -> void:
	compact_chip_layout = true
	super._ready()
	set_technique_icons_enabled(true)


func _update_room_preview() -> void:
	super._update_room_preview()
	var skill: Dictionary = skills.get(String(skill_by_instance.get(_focused_instance, "")), {})
	var support: Dictionary = skill.get("support_profile", {})
	if support.get("kind", "") == "self_shield":
		_purpose.text = "护持自身 · 吸收%d点伤害" % int(support.get("amount", 0))
