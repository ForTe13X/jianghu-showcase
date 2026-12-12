class_name RtSupportRules
extends RefCounted
## ADR-0043 self support: closed nonattack state/content validation and scalar cleanup.

const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const FIELDS := ["action_support_kind", "action_support_amount", "action_skill_id"]
const MAX_SHIELD := 1000000000
const MAX_AMOUNT := 1000000


static func is_enabled(ruleset: Dictionary) -> bool:
	return typeof(ruleset.get("schema_version", null)) == TYPE_INT \
		and int(ruleset["schema_version"]) >= 14 and ruleset.get("support_policy", "") == "self_shield_v1"


static func initialize_actor_state(actor: Dictionary, ruleset: RtRulesetDef) -> void:
	if ruleset.schema_version < 14 or ruleset.support_policy != "self_shield_v1":
		return
	actor["action_support_kind"] = ""
	actor["action_support_amount"] = 0
	actor["action_skill_id"] = ""
	if not actor.has("shield"):
		actor["shield"] = 0


static func clear_deltas(actor_id: String, actor: Dictionary) -> Array[WorldDelta]:
	var deltas: Array[WorldDelta] = []
	if actor.has("action_support_kind"):
		deltas.append(_delta("actors.%s.action_support_kind" % actor_id, ""))
		deltas.append(_delta("actors.%s.action_support_amount" % actor_id, 0))
		deltas.append(_delta("actors.%s.action_skill_id" % actor_id, ""))
	return deltas


static func state_diagnostic(state: Dictionary) -> String:
	var rules: Variant = state.get("ruleset", null)
	var actors: Variant = state.get("actors", null)
	if typeof(rules) != TYPE_DICTIONARY or typeof(actors) != TYPE_DICTIONARY:
		return "support state rules/actors are invalid"
	var enabled := is_enabled(rules)
	var typed_rules: RtRulesetDef = null
	if enabled:
		typed_rules = RulesetDef.from_dict(rules)
		if typed_rules == null:
			return "support state ruleset is invalid"
	for actor_id: Variant in actors:
		var actor: Variant = actors[actor_id]
		if typeof(actor) != TYPE_DICTIONARY:
			return "support actor is invalid"
		if not enabled:
			for field: String in FIELDS:
				if actor.has(field):
					return "support action fields lack ruleset opt-in"
			continue
		if typeof(actor.get("stats", null)) != TYPE_DICTIONARY \
				or typeof(actor.get("deck_state", null)) != TYPE_DICTIONARY \
				or typeof(actor["deck_state"].get("skill_by_instance", null)) != TYPE_DICTIONARY \
				or typeof(state.get("skills", null)) != TYPE_DICTIONARY \
				or typeof(actor.get("action_card_instance_id", null)) != TYPE_STRING:
			return "support actor stats/card/skill ledgers are invalid"
		if typeof(actor.get("action_support_kind", null)) != TYPE_STRING \
				or actor["action_support_kind"] not in ["", "self_shield"] \
				or typeof(actor.get("action_support_amount", null)) != TYPE_INT \
				or typeof(actor.get("action_skill_id", null)) != TYPE_STRING \
				or typeof(actor.get("shield", null)) != TYPE_INT \
				or actor["shield"] < 0 or actor["shield"] > MAX_SHIELD:
			return "support action or shield ledger has invalid types/bounds"
		if actor["action_support_kind"] == "":
			if actor["action_support_amount"] != 0 or actor["action_skill_id"] != "":
				return "inactive support pins must be empty"
			var active_card := String(actor.get("action_card_instance_id", ""))
			var active_skill_id := String(actor.get("deck_state", {}).get("skill_by_instance", {}).get(active_card, ""))
			var active_definition: Variant = state["skills"].get(active_skill_id, {})
			if typeof(active_definition) != TYPE_DICTIONARY:
				return "support actor card definition is invalid"
			if not active_card.is_empty() and active_definition.get("action_kind", "") == "support":
				return "in-flight support card is missing its commitment pins"
			continue
		if actor["action_support_amount"] < 1 or actor["action_support_amount"] > MAX_AMOUNT \
				or actor.get("action_phase", "") not in ["windup", "active", "recovery"] \
				or actor.get("action_shape", "") != "self" \
				or actor.get("action_target_id", "") != actor_id \
				or typeof(actor.get("action_emitted", null)) != TYPE_BOOL \
				or (actor["action_phase"] == "windup" and actor["action_emitted"]) \
				or (actor["action_phase"] != "windup" and not actor["action_emitted"]):
			return "support commitment phase/target/emission pins are invalid"
		for field: String in ["action_range", "action_base_damage", "action_poise_damage", "action_root_ticks", "action_control_ticks"]:
			if typeof(actor.get(field, null)) != TYPE_INT or actor[field] != 0:
				return "support commitment cannot carry attack payload"
		if actor.get("action_can_counter", true) != false or actor.get("action_control_kind", "invalid") != "":
			return "support commitment cannot carry counter/control payload"
		if actor.get("action_counter_window_start", null) != -1 or actor.get("action_counter_window_end", null) != -1 \
				or actor.get("action_accuracy_mod_bp", 0) != 0 or actor.get("action_damage_channel", "") != "physical" \
				or actor.get("action_damage_element", "neutral") != "neutral" or actor.get("action_step_contact", false) != false:
			return "support commitment cannot carry attack gates"
		var skills: Variant = state.get("skills", null)
		if typeof(skills) != TYPE_DICTIONARY or not skills.has(actor["action_skill_id"]):
			return "support commitment skill is missing"
		var skill: RtSkillDef = RtSkillDefScript.from_dict(skills[actor["action_skill_id"]], typed_rules)
		if skill == null or skill.action_kind != "support" \
				or skill.support_profile.get("kind", "") != "self_shield" \
				or int(skill.support_profile.get("amount", -1)) != actor["action_support_amount"]:
			return "support commitment differs from its authored skill"
		var deck: Variant = actor.get("deck_state", null)
		var instance: Variant = actor.get("action_card_instance_id", null)
		if typeof(deck) != TYPE_DICTIONARY or typeof(instance) != TYPE_STRING or instance.is_empty() \
				or typeof(deck.get("in_flight", null)) != TYPE_ARRAY \
				or deck["in_flight"] != [instance] \
				or typeof(deck.get("skill_by_instance", null)) != TYPE_DICTIONARY \
				or deck["skill_by_instance"].get(instance, "") != actor["action_skill_id"]:
			return "support commitment has no matching in-flight card"
	return ""


static func content_diagnostic(state: Dictionary, ruleset: RtRulesetDef,
		scenario: RtScenarioDef, skills: Dictionary) -> String:
	var enabled := ruleset.schema_version >= 14 and ruleset.support_policy == "self_shield_v1"
	var rich_policy := enabled or (ruleset.schema_version >= 14 \
		and ruleset.passive_reaction_policy == "ordered_sources_v1")
	var expected: Dictionary = {}
	for unit: Dictionary in scenario.units:
		expected[unit["unit_id"]] = unit
		if rich_policy and not state.get("actors", {}).has(unit["unit_id"]):
			return "support checkpoint is missing an initial source actor"
	for wave: Dictionary in scenario.reinforcements:
		for unit: Dictionary in wave["units"]:
			expected[unit["unit_id"]] = unit
	for actor_id: Variant in state.get("actors", {}):
		var actor: Variant = state["actors"][actor_id]
		if typeof(actor) != TYPE_DICTIONARY:
			return "support checkpoint actor is invalid"
		if not enabled:
			for field: String in FIELDS:
				if actor.has(field):
					return "support fields lack loaded content opt-in"
		if rich_policy:
			if not expected.has(actor_id):
				return "support checkpoint actor has no source unit"
			var deck_diagnostic := _actor_deck_content_diagnostic(actor, expected[actor_id],
				state.get("decks", null), skills)
			if not deck_diagnostic.is_empty():
				return deck_diagnostic
		if enabled and actor.get("action_support_kind", "") == "self_shield":
			var skill_id := String(actor.get("action_skill_id", ""))
			if not skills.has(skill_id) or not (skills[skill_id] is RtSkillDef):
				return "support checkpoint skill lacks pinned content"
			var skill: RtSkillDef = skills[skill_id]
			if skill.action_kind != "support" or int(skill.support_profile.get("amount", -1)) != actor.get("action_support_amount", null):
				return "support checkpoint amount differs from pinned content"
	return state_diagnostic(state)


static func _actor_deck_content_diagnostic(actor: Dictionary, unit: Dictionary,
		definitions: Variant, skills: Dictionary) -> String:
	# SnapshotCodec additionally compares all embedded deck definitions to the
	# independently loaded typed decks before restore succeeds. The scenario's
	# source unit selects the deck; checkpoint actor maps never select its content.
	var deck_id := String(unit["deck_id"])
	if actor.get("deck_id", null) != deck_id or typeof(definitions) != TYPE_DICTIONARY \
			or typeof(definitions.get(deck_id, null)) != TYPE_DICTIONARY:
		return "rich build actor deck differs from its pinned source unit"
	var cards: Variant = definitions[deck_id].get("cards", null)
	var deck: Variant = actor.get("deck_state", null)
	if typeof(cards) != TYPE_ARRAY or cards.is_empty() or cards.size() > 64 \
			or typeof(deck) != TYPE_DICTIONARY:
		return "rich build actor source deck structure is invalid"
	var instances: Array[String] = []
	var expected_maps := {"skill_by_instance": {}, "rarity_by_instance": {},
		"target_policy_by_instance": {}, "target_conditions_by_instance": {}}
	for card: Variant in cards:
		if typeof(card) != TYPE_DICTIONARY or typeof(card.get("instance_id", null)) != TYPE_STRING \
				or typeof(card.get("skill_id", null)) != TYPE_STRING:
			return "rich build source deck occurrence is invalid"
		var instance_id := String(card["instance_id"])
		var skill_id := String(card["skill_id"])
		if instances.has(instance_id) or not skills.has(skill_id) or not (skills[skill_id] is RtSkillDef):
			return "rich build source deck skill/occurrence is invalid"
		instances.append(instance_id)
		expected_maps["skill_by_instance"][instance_id] = skill_id
		expected_maps["rarity_by_instance"][instance_id] = String((skills[skill_id] as RtSkillDef).rarity)
		if card.has("target_policy"):
			expected_maps["target_policy_by_instance"][instance_id] = card["target_policy"]
		var conditions: Variant = card.get("conditions", [])
		if typeof(conditions) != TYPE_ARRAY:
			return "rich build source deck conditions are invalid"
		if not conditions.is_empty():
			expected_maps["target_conditions_by_instance"][instance_id] = conditions.duplicate(true)
	if StateHash.of(deck.get("all_instances", null)) != StateHash.of(instances):
		return "rich build actor occurrence identities differ from pinned deck"
	for field: String in expected_maps:
		var required := field in ["skill_by_instance", "rarity_by_instance"] \
			or not (expected_maps[field] as Dictionary).is_empty()
		if deck.has(field) != required:
			return "rich build actor immutable %s presence differs from pinned deck" % field
		if required and StateHash.of(deck[field]) != StateHash.of(expected_maps[field]):
			return "rich build actor immutable %s differs from pinned deck" % field
	if actor.get("action_support_kind", "") == "self_shield" \
			and expected_maps["skill_by_instance"].get(actor.get("action_card_instance_id", ""), "") \
				!= actor.get("action_skill_id", null):
		return "support in-flight occurrence differs from pinned source deck skill"
	return ""


static func _delta(path: String, value: Variant) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": "set", "value": value,
		"source_system": "combat_rt_lab", "reason": "ADR-0043 support lifecycle"})
