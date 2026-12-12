class_name RtDeckDef
extends RefCounted

const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const TargetConditionRules = preload("res://labs/combat_rt_lab/runtime/rt_target_condition_rules.gd")
const SCHEMA_VERSION: int = 3
const LEGACY_SCHEMA_VERSION: int = 1
const KEYS := ["schema_version", "id", "ruleset_id", "cards"]
const CARD_KEYS_V1 := ["instance_id", "skill_id"]
const CARD_KEYS_V2 := ["instance_id", "skill_id", "target_policy"]
const CARD_KEYS_V3 := ["instance_id", "skill_id", "target_policy", "conditions"]
const TARGET_POLICIES := ["nearest_enemy", "lowest_hp_enemy", "priority_controller"]

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var ruleset_id: String = ""
var cards: Array[Dictionary] = []
var opening_core_instance_id: String = ""


static func from_dict(raw: Variant, rulesets: Dictionary, skills: Dictionary) -> RtDeckDef:
	if not Schema.exact_keys(raw, KEYS, KEYS, "RtDeckDef"):
		return null
	var d: Dictionary = raw
	var sv: Variant = Schema.integer(d["schema_version"], LEGACY_SCHEMA_VERSION,
		SCHEMA_VERSION, "deck.schema_version")
	var parsed_id: Variant = Schema.namespaced_id(d["id"], "rt.deck.", "deck.id")
	var ruleset_id_value: Variant = Schema.namespaced_id(d["ruleset_id"], "rt.ruleset.", "deck.ruleset_id")
	for value in [sv, parsed_id, ruleset_id_value]:
		if value == null:
			return null
	if not rulesets.has(ruleset_id_value):
		push_error("RtDeckDef: 未知 ruleset_id '%s'" % ruleset_id_value)
		return null
	if typeof(d["cards"]) != TYPE_ARRAY:
		push_error("deck.cards 必须是数组")
		return null
	var ruleset: RtRulesetDef = rulesets[ruleset_id_value]
	if d["cards"].is_empty() or d["cards"].size() > ruleset.deck_size:
		push_error("deck.cards 数量必须在 1..ruleset.deck_size=%d 内" % ruleset.deck_size)
		return null
	var cards_out: Array[Dictionary] = []
	var seen_instances: Dictionary = {}
	var skill_counts: Dictionary = {}
	var ultimate_count := 0
	for index in d["cards"].size():
		var card: Variant = d["cards"][index]
		var allowed_card_keys: Array = CARD_KEYS_V1 if int(sv) == LEGACY_SCHEMA_VERSION else (
			CARD_KEYS_V2 if int(sv) == 2 else CARD_KEYS_V3)
		if not Schema.exact_keys(card, allowed_card_keys, CARD_KEYS_V1, "deck.cards[%d]" % index):
			return null
		var instance_id: Variant = Schema.simple_id(card["instance_id"], "deck.cards[%d].instance_id" % index)
		var skill_id: Variant = Schema.namespaced_id(card["skill_id"], "rt.skill.", "deck.cards[%d].skill_id" % index)
		if instance_id == null or skill_id == null:
			return null
		if seen_instances.has(instance_id):
			push_error("deck.cards instance_id 重复 '%s'" % instance_id)
			return null
		if not skills.has(skill_id):
			push_error("deck.cards 引用未知 skill_id '%s'" % skill_id)
			return null
		seen_instances[instance_id] = true
		var skill: RtSkillDef = skills[skill_id]
		var target_policy := ""
		if card.has("target_policy"):
			var parsed_target_policy: Variant = Schema.enum_string(card["target_policy"],
				PackedStringArray(TARGET_POLICIES), "deck.cards[%d].target_policy" % index)
			if parsed_target_policy == null:
				return null
			if skill.action_kind != "attack" or skill.range_cells < 1 \
					or not ["single_adjacent", "adjacent_all", "line_projectile"].has(skill.shape):
				push_error("RtDeckDef: target_policy requires a supported ranged attack skill")
				return null
			target_policy = String(parsed_target_policy)
		var conditions: Array[Dictionary] = []
		if card.has("conditions"):
			if int(sv) < 3:
				push_error("RtDeckDef: card conditions require deck schema_version 3")
				return null
			var parsed_conditions: Variant = TargetConditionRules.parse_conditions(
				card["conditions"], "deck.cards[%d].conditions" % index)
			if parsed_conditions == null:
				return null
			conditions = parsed_conditions
		if not conditions.is_empty() and target_policy.is_empty():
			push_error("RtDeckDef: conditional cards require a target_policy")
			return null
		skill_counts[skill_id] = int(skill_counts.get(skill_id, 0)) + 1
		var per_skill_limit := 1 if skill.rarity == "ultimate" else 2
		if int(skill_counts[skill_id]) > per_skill_limit:
			push_error("RtDeckDef: 招式 '%s' 超出同牌组实例上限 %d" % [skill_id, per_skill_limit])
			return null
		if skill.rarity == "ultimate":
			ultimate_count += 1
			if ultimate_count > 1:
				push_error("RtDeckDef: 每副牌组最多包含一张绝学")
				return null
		var parsed_card := {"instance_id": instance_id, "skill_id": skill_id}
		if not target_policy.is_empty():
			parsed_card["target_policy"] = target_policy
		if int(sv) >= 3:
			parsed_card["conditions"] = conditions.duplicate(true)
		cards_out.append(parsed_card)
	if cards_out.is_empty() or String(skills[cards_out[0]["skill_id"]].rarity) == "ultimate":
		push_error("RtDeckDef: 第一张牌必须是普通招式，作为开场常备核心")
		return null
	var result := RtDeckDef.new()
	result.schema_version = int(sv)
	result.id = parsed_id
	result.ruleset_id = ruleset_id_value
	result.cards = cards_out
	result.opening_core_instance_id = String(cards_out[0]["instance_id"])
	return result


func to_dict() -> Dictionary:
	return {"schema_version": schema_version, "id": id, "ruleset_id": ruleset_id, "cards": cards.duplicate(true)}
