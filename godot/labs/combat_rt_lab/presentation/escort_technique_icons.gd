extends RefCounted
## Shared authored icon vocabulary for the current indoor draft and head stack.
const ICONS := {
	"icon_sweep": preload("res://assets/build_workspace_v1/icons/technique.hengsao_qianjun.png"),
	"icon_shield": preload("res://assets/build_workspace_v1/icons/technique.huqishi.png"),
	"icon_blade": preload("res://labs/combat_rt_lab/assets/escort_orthogonal_v1/icon_blade.png"),
	"icon_palm": preload("res://labs/combat_rt_lab/assets/escort_orthogonal_v1/icon_palm.png"),
	"icon_needle": preload("res://labs/combat_rt_lab/assets/escort_orthogonal_v1/icon_needle.png"),
	"icon_lightness": preload("res://labs/combat_rt_lab/assets/escort_orthogonal_v1/icon_lightness.png"),
}


static func kind_for_skill(skill_id: String) -> String:
	match skill_id:
		"rt.skill.world_candidate_pofeng_dao", "rt.skill.local_civilian_pofeng_dao", "rt.skill.d01_pofeng_dao": return "icon_blade"
		"rt.skill.world_candidate_hantan_zhang", "rt.skill.local_civilian_hantan_zhang", "rt.skill.d01_hantan_zhang": return "icon_palm"
		"rt.skill.world_candidate_liuye_feidao", "rt.skill.local_civilian_liuye_feidao", "rt.skill.d01_liuye_feidao": return "icon_needle"
		"rt.skill.local_civilian_hengsao_qianjun", "rt.skill.d01_hengsao_qianjun": return "icon_sweep"
		"rt.skill.huqishi": return "icon_shield"
		"rt.skill.escort_zhuifeng_trial_v1", "rt.skill.escort_zhuifeng_v1": return "icon_lightness"
	return ""


static func texture_for_skill(skill_id: String) -> Texture2D:
	return ICONS.get(kind_for_skill(skill_id), null)
