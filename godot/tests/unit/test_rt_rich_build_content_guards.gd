extends GutTest
## Self-hashed content cannot authorize support/reaction capabilities or rewrite a source.

const F = preload("res://tests/unit/rich_build/support_fixture.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Rules = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Passive = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Observe = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const Policy = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const Session = preload("res://labs/combat_rt_lab/presentation/battle_session.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Support = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
const ActorFactory = preload("res://labs/combat_rt_lab/runtime/actor_state_factory.gd")


func test_skill8_requires_a_closed_nonattack_profile_and_explicit_gate() -> void:
	var setup := F.setup()
	assert_false(setup.is_empty())
	if setup.is_empty(): return
	var rules: RtRulesetDef = setup["content"]["rulesets"][F.RULESET]
	var raw: Dictionary = setup["content"]["skills"][F.SKILL].to_dict()
	assert_eq(Skill.from_dict(raw, rules).to_dict(), raw)
	for changes: Dictionary in [{"damage": 1}, {"poise_damage": 1}, {"accuracy_mod_bp": 1},
			{"damage_channel": "internal"}, {"can_counter": true}, {"shape": "single_adjacent", "range_cells": 1},
			{"effects": [{"kind": "stun", "duration_ticks": 6}]}, {"action_kind": "attack"}]:
		var bad := raw.duplicate(true)
		bad.merge(changes, true)
		assert_null(Skill.from_dict(bad, rules))
		assert_push_error("support requires")
	var old := raw.duplicate(true)
	old["schema_version"] = 7
	assert_null(Skill.from_dict(old, rules))
	assert_push_error("support_profile")
	var missing := raw.duplicate(true)
	missing.erase("support_profile")
	assert_null(Skill.from_dict(missing, rules))
	assert_push_error("support_profile")
	var disabled_raw := rules.to_dict()
	disabled_raw["support_policy"] = "none"
	var disabled: RtRulesetDef = Rules.from_dict(disabled_raw)
	assert_null(Skill.from_dict(raw, disabled))
	assert_push_error("support requires")
	for amount: Variant in [0, 1000001, true, "8", 1.5]:
		var bad := raw.duplicate(true)
		bad["support_profile"]["amount"] = amount
		assert_null(Skill.from_dict(bad, rules))
		assert_push_error("amount")


func test_old_serializers_observations_and_policy_are_unchanged_by_opt_in() -> void:
	var old: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/rt_c01_group_decisions")
	assert_not_null(old)
	if old == null: return
	var source_rules: RtRulesetDef = old["rulesets"].values()[0]
	var raw := source_rules.to_dict()
	assert_false(raw.has("support_policy"))
	assert_false(raw.has("passive_reaction_policy"))
	assert_eq(Rules.from_dict(raw).to_dict(), raw)
	for definition: RtSkillDef in old["skills"].values():
		assert_false(definition.to_dict().has("support_profile"))
	var state: Dictionary = Factory.begin(old, "rt.scenario.rt10_2v3", "rt.battle.rich_old_guard", 11)
	for actor: Dictionary in state["actors"].values():
		for field: String in ["action_support_kind", "action_support_amount", "action_skill_id", "passive_reactions", "passive_charges_by_reaction"]:
			assert_false(actor.has(field))
	assert_eq(Policy.version_for_state(state), Policy.VERSION)
	assert_lt(int(Observe.observe(state, "hero")["schema_version"]), 15)
	assert_eq(Codec.capture_checkpoint(state)["checkpoint"]["pins"]["policy_version"], Policy.VERSION)


func test_loaded_source_rejects_forged_profile_skill_deck_and_rule_pins() -> void:
	var setup := F.setup(true)
	assert_false(setup.is_empty())
	if setup.is_empty(): return
	var original: Dictionary = setup["state"]
	for kind: String in ["profile", "skill", "deck", "rules", "missing_actor"]:
		var bad := original.duplicate(true)
		match kind:
			"profile":
				bad["actors"]["player"]["passive_reactions"]["entries"][0]["amount"] = 41
			"skill":
				bad["skills"][F.SKILL]["support_profile"]["amount"] = 9
			"deck":
				bad["decks"]["rt.deck.rich_build_support_v1"]["cards"].reverse()
			"rules":
				bad["ruleset"]["action_speed_reference"] = 15
			"missing_actor":
				bad["actors"].erase("rival")
		var captured := Codec.capture_checkpoint(bad)
		assert_true(captured["ok"], "a self-hash is structurally possible for " + kind)
		if not captured["ok"]: return
		var restored := Codec.restore_checkpoint(captured["checkpoint"], setup["content"])
		assert_false(restored["ok"], "actual loaded source must reject " + kind)
	assert_eq(setup["state"], original)


func test_support_commitment_cannot_be_forged_by_only_altering_embedded_skill() -> void:
	var setup := F.setup()
	assert_false(setup.is_empty())
	if setup.is_empty(): return
	var started := F.start(setup["state"])
	assert_false(started.is_empty())
	if started.is_empty(): return
	var bad := started.duplicate(true)
	bad["skills"][F.SKILL]["support_profile"]["amount"] = 900
	bad["actors"]["player"]["action_support_amount"] = 900
	var captured := Codec.capture_checkpoint(bad)
	assert_true(captured["ok"], "embedded forged skill and commitment agree structurally")
	assert_false(Codec.restore_checkpoint(captured["checkpoint"], setup["content"])["ok"])
	for mutation: String in ["missing", "target", "attack", "emitted", "card"]:
		var invalid := started.duplicate(true)
		match mutation:
			"missing":
				invalid["actors"]["player"]["action_support_kind"] = ""
				invalid["actors"]["player"]["action_support_amount"] = 0
				invalid["actors"]["player"]["action_skill_id"] = ""
			"target": invalid["actors"]["player"]["action_target_id"] = "rival"
			"attack": invalid["actors"]["player"]["action_base_damage"] = 1
			"emitted": invalid["actors"]["player"]["action_emitted"] = true
			"card": invalid["actors"]["player"]["deck_state"]["in_flight"] = []
		assert_false(Codec.capture_checkpoint(invalid)["ok"], "closed support commitment refuses " + mutation)


func test_rehashed_attack_occurrence_cannot_masquerade_as_a_genuine_support_card() -> void:
	var setup := F.setup()
	assert_false(setup.is_empty())
	if setup.is_empty(): return
	var started := F.start(setup["state"])
	assert_false(started.is_empty())
	if started.is_empty(): return
	var forged := started.duplicate(true)
	var actor: Dictionary = forged["actors"]["player"]
	var deck: Dictionary = actor["deck_state"]
	var definitions_before := StateHash.of(forged["decks"])
	deck["prepared"][deck["prepared"].find("blade_a")] = "guard_a"
	deck["in_flight"] = ["blade_a"]
	deck["skill_by_instance"]["blade_a"] = F.SKILL
	actor["action_card_instance_id"] = "blade_a"
	assert_true(Deck.instance_locations(deck)["ok"], "the attack/support swap conserves all six card containers")
	assert_eq(Support.state_diagnostic(forged), "", "forged actor map agrees with the genuine embedded Huqi definition")
	assert_eq(StateHash.of(forged["decks"]), definitions_before, "the pinned embedded deck definitions were not edited")
	var captured := Codec.capture_checkpoint(forged)
	assert_true(captured["ok"], "the forged state can still carry a consistent structural self-hash")
	if not captured["ok"]: return
	var encoded := Codec.encode_checkpoint(captured["checkpoint"])
	assert_false(encoded.is_empty())
	var restored := Codec.decode_checkpoint(encoded, setup["content"])
	assert_false(restored["ok"], "loaded scenario deck occurrence mapping must reject the disguised attack")
	assert_string_contains(restored["diagnostic"], "immutable skill_by_instance")
	assert_eq(started["actors"]["player"]["deck_state"]["in_flight"], ["guard_a"])


func test_all_new_policy_actors_bind_immutable_maps_to_their_source_deck() -> void:
	var setup := F.setup()
	assert_false(setup.is_empty())
	if setup.is_empty(): return
	for actor_id: String in ["player", "rival"]:
		for field: String in ["deck_id", "skill_by_instance", "rarity_by_instance", "all_instances",
				"target_policy_by_instance", "target_conditions_by_instance"]:
			var forged: Dictionary = setup["state"].duplicate(true)
			var actor: Dictionary = forged["actors"][actor_id]
			var deck: Dictionary = actor["deck_state"]
			match field:
				"deck_id": actor["deck_id"] = "rt.deck.unowned.source"
				"skill_by_instance": deck[field]["blade_a"] = F.SKILL
				"rarity_by_instance": deck[field]["blade_a"] = "ultimate"
				"all_instances": deck[field].reverse()
				"target_policy_by_instance": deck[field] = {"blade_a": "nearest_enemy"}
				"target_conditions_by_instance": deck[field] = {"blade_a": [{"kind": "target_has_status", "status_id": "status.qinghe.huiyan"}]}
			var captured := Codec.capture_checkpoint(forged)
			assert_true(captured["ok"], "idle actor map tampering is structurally hashable: " + actor_id + "/" + field)
			if not captured["ok"]: return
			assert_false(Codec.restore_checkpoint(captured["checkpoint"], setup["content"])["ok"],
				"every new-policy actor, including idle enemies, binds " + field)


func test_reinforcement_actor_maps_use_the_reinforcement_source_unit() -> void:
	var setup := F.setup()
	assert_false(setup.is_empty())
	if setup.is_empty(): return
	var content: Dictionary = setup["content"]
	var raw: Dictionary = content["scenarios"][F.SCENARIO].to_dict()
	var unit: Dictionary = raw["units"][1].duplicate(true)
	unit["unit_id"] = "reinforcement"
	unit["cell"] = [4, 4]
	raw["reinforcements"] = [{"at_tick": 5, "units": [unit]}]
	var scenario: RtScenarioDef = Scenario.from_dict(raw, content["rulesets"], content["decks"])
	assert_not_null(scenario)
	if scenario == null: return
	var rules: RtRulesetDef = content["rulesets"][F.RULESET]
	var built := ActorFactory.build(scenario.reinforcements[0]["units"][0], content["decks"],
		content["skills"], setup["state"]["battle_id"], 2813, rules)
	assert_true(built["ok"])
	if not built["ok"]: return
	var state: Dictionary = setup["state"].duplicate(true)
	state["actors"]["reinforcement"] = built["actor"]
	assert_eq(Support.content_diagnostic(state, rules, scenario, content["skills"]), "")
	state["actors"]["reinforcement"]["deck_state"]["skill_by_instance"]["blade_a"] = F.SKILL
	assert_string_contains(Support.content_diagnostic(state, rules, scenario, content["skills"]), "immutable skill_by_instance")


func test_self_hashed_future_fields_cannot_opt_a_loaded_old_ruleset_into_support() -> void:
	var old: Variant = Loader.load_directory("res://labs/combat_rt_lab/data/experiments/escort_midpoint_v1")
	var setup := F.setup()
	assert_not_null(old)
	assert_false(setup.is_empty())
	if old == null or setup.is_empty(): return
	var state: Dictionary = Factory.begin(old, "rt.scenario.escort_midpoint_trial_v1", "rt.battle.rich_optin_forgery", 11)
	var rules: RtRulesetDef = old["rulesets"].values()[0]
	var embedded: Dictionary = rules.to_dict()
	embedded["schema_version"] = 14
	embedded["support_policy"] = "self_shield_v1"
	embedded["passive_reaction_policy"] = "single_v1"
	state["ruleset"] = embedded
	for actor: Dictionary in state["actors"].values():
		actor["action_support_kind"] = ""
		actor["action_support_amount"] = 0
		actor["action_skill_id"] = ""
		actor["shield"] = 0
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured["ok"])
	if captured["ok"]:
		var restored := Codec.restore_checkpoint(captured["checkpoint"], old)
		assert_false(restored["ok"])
		assert_string_contains(restored["diagnostic"], "loaded content opt-in")


func test_both_session_release_paths_share_the_self_payload_and_keep_attack_target() -> void:
	var setup := F.setup()
	assert_false(setup.is_empty())
	if setup.is_empty(): return
	var session := Session.new()
	session.state = setup["state"].duplicate(true)
	session.set("_hero_id", "player")
	session.set("_target_id", "rival")
	assert_eq(session.call("_prepared_play_payload", "guard_a"), {"card_instance_id": "guard_a", "target_id": "player"})
	assert_eq(session.call("_prepared_play_payload", "blade_a"), {"card_instance_id": "blade_a", "target_id": "rival"})
	var text := FileAccess.get_file_as_string("res://labs/combat_rt_lab/presentation/battle_session.gd")
	assert_string_contains(text, '_command("play_prepared", _prepared_play_payload(String(prepared[0])))')
	assert_string_contains(text, 'payload = _prepared_play_payload(instance_id)')
	session.free()
