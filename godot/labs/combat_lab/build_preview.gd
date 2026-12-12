class_name CbtBuildPreview
extends RefCounted
## LoadoutDef -> 战前 build 事实 DTO（R10-05）。
##
## 本投影只整理已经加载、已经归一化的 combat 内容事实：不读显示名猜语义，不跑 BattleSim，
## 不读/写 canonical state，也不消费 RNG。调用方负责用 BattleAssembler.load_libs()（或等形注入库）
## 提供 loadouts / skills / mindlaws；坏 ID、坏库形状、悬空引用一律 push_error + null。
##
## 数组顺序是契约：slot 事实 / cost / element / qi 均按 LoadoutDef.slots 声明序；被动事实放在槽事实之后。
## 所有嵌套 Dictionary/Array 都做深拷贝，消费方可以安全地为 UI 整理数据而不污染内容库。

const DTO_KEYS: PackedStringArray = ["loadout_id", "strengths", "costs", "element", "qi"]

const CODE_STANCE := "stance_mode"
const CODE_SLOT := "slot_fact"
const CODE_PASSIVE := "passive_fact"
const CODE_SLOT_COST := "slot_cost"
const CODE_PASSIVE_BUDGET := "passive_budget"
const CODE_ELEMENTS := "declared_skill_elements"
const CODE_QI := "per_slot_qi_cost"


## 把 loadout_id 指向的 LoadoutDef 投影成稳定 DTO。成功返回 Dictionary，失败返回 null。
##
## DTO 顶层严格为 DTO_KEYS：
##   loadout_id: String
##   strengths: [{code, evidence_id, values}, ...]
##   costs: [{code, evidence_id, values}, ...]
##   element: {code, values:{declared, non_neutral}, evidence:[{evidence_id, values}, ...]}
##   qi: {code, evidence:[{evidence_id, values:{slot_index, qi_cost}}, ...]}
##
## `element` 的唯一来源是 SkillDef.element。display_name / tags 即使含 "thunder" 也不参与元素判定。
static func project(loadout_id: Variant, libs: Dictionary) -> Variant:
	if typeof(loadout_id) != TYPE_STRING or (loadout_id as String).is_empty():
		push_error("CbtBuildPreview.project: loadout_id 必须是非空字符串，得到 %s" % loadout_id)
		return null
	if typeof(libs.get("loadouts", null)) != TYPE_DICTIONARY:
		push_error("CbtBuildPreview.project: libs.loadouts 必须是 Dictionary")
		return null
	if typeof(libs.get("skills", null)) != TYPE_DICTIONARY:
		push_error("CbtBuildPreview.project: libs.skills 必须是 Dictionary")
		return null

	var loadouts: Dictionary = libs["loadouts"]
	var skills_lib: Dictionary = libs["skills"]
	var id: String = loadout_id
	if not loadouts.has(id):
		push_error("CbtBuildPreview.project: 未知 loadout_id '%s'" % id)
		return null
	var loadout_raw: Variant = loadouts[id]
	if not (loadout_raw is LoadoutDef):
		push_error("CbtBuildPreview.project: loadout '%s' 不是 LoadoutDef" % id)
		return null
	var loadout: LoadoutDef = loadout_raw

	var resolved_skills: Array = []
	for slot_index in range(loadout.slots.size()):
		var slot: Dictionary = loadout.slots[slot_index]
		var skill_id: String = slot["skill_id"]
		if not skills_lib.has(skill_id):
			push_error("CbtBuildPreview.project: loadout '%s' 槽 %d 引用缺失 skill '%s'" % [id, slot_index, skill_id])
			return null
		var skill_raw: Variant = skills_lib[skill_id]
		if not (skill_raw is SkillDef):
			push_error("CbtBuildPreview.project: skill '%s' 不是 SkillDef" % skill_id)
			return null
		resolved_skills.append(skill_raw)

	var passive: MindlawDef = null
	if not loadout.passive_id.is_empty():
		if typeof(libs.get("mindlaws", null)) != TYPE_DICTIONARY:
			push_error("CbtBuildPreview.project: loadout '%s' 有 passive_id，但 libs.mindlaws 不是 Dictionary" % id)
			return null
		var mindlaws: Dictionary = libs["mindlaws"]
		if not mindlaws.has(loadout.passive_id):
			push_error("CbtBuildPreview.project: loadout '%s' 引用缺失 mindlaw '%s'" % [id, loadout.passive_id])
			return null
		var passive_raw: Variant = mindlaws[loadout.passive_id]
		if not (passive_raw is MindlawDef):
			push_error("CbtBuildPreview.project: mindlaw '%s' 不是 MindlawDef" % loadout.passive_id)
			return null
		passive = passive_raw

	var strengths: Array = [{
		"code": CODE_STANCE,
		"evidence_id": id,
		"values": {"stance": loadout.stance},
	}]
	var costs: Array = []
	var element_evidence: Array = []
	var declared_elements: Array = []
	var non_neutral_elements: Array = []
	var qi_evidence: Array = []

	for slot_index in range(loadout.slots.size()):
		var slot: Dictionary = loadout.slots[slot_index]
		var skill: SkillDef = resolved_skills[slot_index]
		strengths.append({
			"code": CODE_SLOT,
			"evidence_id": skill.id,
			"values": {
				"slot_index": slot_index,
				"damage_type": skill.damage_type,
				"element": skill.element,
				"range": skill.attack_range,
				"power": skill.power,
				"target_rule": slot["target_rule"],
				"conditions": (slot["conditions"] as Array).duplicate(true),
				"effects": _implemented_effects(skill.effects),
			},
		})
		costs.append({
			"code": CODE_SLOT_COST,
			"evidence_id": skill.id,
			"values": {
				"slot_index": slot_index,
				"qi_cost": skill.qi_cost,
				"cooldown": skill.cooldown,
			},
		})
		element_evidence.append({
			"evidence_id": skill.id,
			"values": {"slot_index": slot_index, "element": skill.element},
		})
		if not declared_elements.has(skill.element):
			declared_elements.append(skill.element)
		if skill.element != "neutral" and not non_neutral_elements.has(skill.element):
			non_neutral_elements.append(skill.element)
		qi_evidence.append({
			"evidence_id": skill.id,
			"values": {"slot_index": slot_index, "qi_cost": skill.qi_cost},
		})

	if passive != null:
		strengths.append({
			"code": CODE_PASSIVE,
			"evidence_id": passive.id,
			"values": {
				"trigger": passive.trigger,
				"trigger_param": passive.trigger_param,
				"effects": _implemented_effects(passive.effects),
			},
		})
		costs.append({
			"code": CODE_PASSIVE_BUDGET,
			"evidence_id": passive.id,
			"values": {"charges_per_battle": passive.charges_per_battle},
		})

	return {
		"loadout_id": id,
		"strengths": strengths,
		"costs": costs,
		"element": {
			"code": CODE_ELEMENTS,
			"values": {
				"declared": declared_elements,
				"non_neutral": non_neutral_elements,
			},
			"evidence": element_evidence,
		},
		"qi": {
			"code": CODE_QI,
			"evidence": qi_evidence,
		},
	}


static func _implemented_effects(source: Array) -> Array:
	var out: Array = []
	for value in source:
		if typeof(value) == TYPE_DICTIONARY:
			var effect_type: String = String((value as Dictionary).get("type", ""))
			if effect_type in ["damage", "move_self", "move_target"]:
				continue
			out.append((value as Dictionary).duplicate(true))
		elif typeof(value) == TYPE_ARRAY:
			out.append((value as Array).duplicate(true))
		else:
			out.append(value)
	return out
