extends "res://labs/combat_rt_lab/presentation/escort_accounts_draft.gd"
## One traversal purpose preview; offers, ordered proposal and commit stay inherited.


func _update_room_preview() -> void:
	super._update_room_preview()
	var definition: Dictionary = skills.get(String(skill_by_instance.get(_focused_instance, "")), {})
	var lightness := String(definition.get("shape", "")) == "lightness_link"
	if not lightness:
		return
	_focus_motif.visible = false
	_preview_name.text = String(definition.get("display_name", "追风纵"))
	_purpose.text = "跨渠登廊 · 首位出招 · 起势后承诺落点"
	_preview_detail.text = "气 %d · 起势 %d / 腾空 %d / 落地收势 %d刻 · 跨距 %d格" % [
		int(definition.get("qi_cost", 0)), int(definition.get("startup_ticks", 0)),
		int(definition.get("active_ticks", 0)), int(definition.get("recovery_ticks", 0)),
		int(definition.get("lightness_profile", {}).get("max_span", 0))]
