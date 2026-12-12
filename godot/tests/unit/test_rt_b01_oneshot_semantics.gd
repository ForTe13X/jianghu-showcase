extends GutTest
## B01 one-shot candidate: target_has_status card gating and Huiyan guaranteed criticals.

const RULESET_PATH := "res://game/battle/data/rt_world_sparring_ruleset_candidate_v1.json"
const SKILL_CATALOG_PATH := "res://game/battle/data/rt_world_sparring_skill_candidates_v1.json"
const DECK_CATALOG_PATH := "res://game/battle/data/rt_world_sparring_deck_candidates_v1.json"
const ONESHOT_BUILD := "npc.qinghe.chen_yu.oneshot"
const JINGANG_STATUS := "status.qinghe.jingang_bufang"
const DETACHED_CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const DETACHED_UNARMORED_SCENARIO := "rt.scenario.b01_oneshot_target_unarmored"
const DETACHED_ARMORED_SCENARIO := "rt.scenario.b01_oneshot_target_jingang_status"
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const SkillDef = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const DeckRules = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const PolicyRules = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")


func test_conditional_benlei_card_is_rejected_or_used_from_the_selected_targets_source_status() -> void:
	var without_status := _candidate_battle(false)
	var with_status := _candidate_battle(true)
	assert_true(bool(without_status.get("ok", false)), String(without_status.get("diagnostic", "")))
	assert_true(bool(with_status.get("ok", false)), String(with_status.get("diagnostic", "")))
	if not bool(without_status.get("ok", false)) or not bool(with_status.get("ok", false)):
		return
	var prepared_without := _prepare_conditional_card(without_status["state"])
	var prepared_with := _prepare_conditional_card(with_status["state"])
	assert_true(bool(prepared_without.get("ok", false)), String(prepared_without.get("diagnostic", "")))
	assert_true(bool(prepared_with.get("ok", false)), String(prepared_with.get("diagnostic", "")))
	if not bool(prepared_without.get("ok", false)) or not bool(prepared_with.get("ok", false)):
		return
	var state_without: Dictionary = prepared_without["state"]
	var state_with: Dictionary = prepared_with["state"]
	assert_false((state_without["actors"]["target"].get("source_status_ids", []) as Array).has(JINGANG_STATUS))
	assert_true((state_with["actors"]["target"]["source_status_ids"] as Array).has(JINGANG_STATUS))
	var conditions_by_instance: Dictionary = state_without["actors"]["player"]["deck_state"][
		"target_conditions_by_instance"]
	assert_eq(conditions_by_instance["world_benlei_dao_01"], [
		{"kind": "target_has_status", "status": JINGANG_STATUS}])
	var observation_without := ObservationRules.observe(state_without, "player")
	var observation_with := ObservationRules.observe(state_with, "player")
	assert_eq(int(observation_without["schema_version"]), 6)
	assert_eq(observation_without["self_cards"]["target_conditions_by_instance"], conditions_by_instance)
	assert_false(_policy_uses_conditional_card(observation_without),
		"auto policy must skip a target-policy card when its selected target lacks the source status")
	assert_true(_policy_uses_conditional_card(observation_with),
		"the same prepared card becomes usable when the selected target has the exact status")
	var rejected: Dictionary = DeckRules.start_prepared_deltas(state_without, "player",
		"world_benlei_dao_01", "target", "condition_false")
	assert_true((rejected.get("deltas", []) as Array).is_empty())
	assert_true(String(rejected.get("diagnostic", "")).contains("source conditions"))
	var allowed: Dictionary = DeckRules.start_prepared_deltas(state_with, "player",
		"world_benlei_dao_01", "target", "condition_true")
	assert_false((allowed.get("deltas", []) as Array).is_empty(),
		"a source condition gates this card after target policy selection; it does not retarget")


func test_huiyan_guaranteed_crit_uses_source_multiplier_without_random_draws() -> void:
	var built := _candidate_battle(false)
	assert_true(bool(built.get("ok", false)), String(built.get("diagnostic", "")))
	if not bool(built.get("ok", false)):
		return
	var prepared := _prepare_conditional_card(built["state"])
	assert_true(bool(prepared.get("ok", false)), String(prepared.get("diagnostic", "")))
	if not bool(prepared.get("ok", false)):
		return
	var state: Dictionary = prepared["state"]
	var attacker: Dictionary = state["actors"]["player"]
	var target: Dictionary = state["actors"]["target"]
	assert_eq(int(attacker["passive_charges_remaining"]), 0,
		"the one battle-start Huiyan charge is consumed during factory initialization")
	var rng_before := {"deck": attacker["deck_rng_cursor"], "effect": attacker["effect_rng_cursor"],
		"hit": attacker["hit_rng_cursor"]}
	state["ruleset"]["hit_chance_policy"] = "none"
	attacker["stats"]["attack"] = 0
	target["stats"]["defense"] = 0
	target["stats"]["hp"] = 500
	target["stats"]["hp_max"] = 500
	target["shield"] = 0
	state["projectiles"] = [_projectile_into("player", "player", 40)]
	var hit := HitRules.resolve_tick(state, 1, false)
	assert_true(bool(hit.get("ok", false)), String(hit.get("diagnostic", "")))
	if not bool(hit.get("ok", false)):
		return
	var hit_state: Dictionary = hit["state"]
	var after_attacker: Dictionary = hit_state["actors"]["player"]
	assert_eq(int(hit_state["actors"]["target"]["stats"]["hp"]), 400,
		"a 40-point candidate hit becomes 100 damage under the source 2.5x critical multiplier")
	assert_eq(after_attacker["deck_rng_cursor"], rng_before["deck"])
	assert_eq(after_attacker["effect_rng_cursor"], rng_before["effect"])
	assert_eq(after_attacker["hit_rng_cursor"], rng_before["hit"],
		"guaranteed crit consumes no extra RNG stream or hit-chance roll")
	var critical_event: Dictionary = {}
	for event_value: Variant in hit["events"]:
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == "hit":
			critical_event = event
			break
	assert_true(bool(critical_event.get("critical", false)))
	assert_eq(int(critical_event.get("critical_multiplier_bp", -1)), 25000)
	assert_eq(String(critical_event.get("critical_passive_id", "")), "mindlaw.huiyan_jue")


func test_detached_playtest_bundle_loads_both_source_status_cases() -> void:
	var content: Variant = ContentLoader.load_directory(DETACHED_CONTENT_DIRECTORY)
	assert_true(typeof(content) == TYPE_DICTIONARY, "the detached one-shot bundle must load through RT-01")
	if typeof(content) != TYPE_DICTIONARY:
		return
	assert_eq(content["rulesets"].size(), 1)
	assert_true(content["scenarios"].has(DETACHED_UNARMORED_SCENARIO))
	assert_true(content["scenarios"].has(DETACHED_ARMORED_SCENARIO))
	var unarmored: Variant = BattleFactory.begin(content, DETACHED_UNARMORED_SCENARIO,
		"rt.battle.b01_oneshot_test_unarmored", 71081)
	var armored: Variant = BattleFactory.begin(content, DETACHED_ARMORED_SCENARIO,
		"rt.battle.b01_oneshot_test_armored", 71082)
	assert_true(typeof(unarmored) == TYPE_DICTIONARY, "the unarmored target case must initialize")
	assert_true(typeof(armored) == TYPE_DICTIONARY, "the Jin'gang status target case must initialize")
	if typeof(unarmored) != TYPE_DICTIONARY or typeof(armored) != TYPE_DICTIONARY:
		return
	assert_false((unarmored["actors"]["rival"].get("source_status_ids", []) as Array).has(JINGANG_STATUS))
	assert_true((armored["actors"]["rival"]["source_status_ids"] as Array).has(JINGANG_STATUS))
	assert_eq(armored["actors"]["rival"].get("element_resists_bp", {}), {"thunder": -10000})
	assert_eq(String(armored["actors"]["world_player"]["passive_reaction"]["source_id"]),
		"mindlaw.huiyan_jue")
	assert_eq(int(armored["actors"]["world_player"]["passive_charges_remaining"]), 0)
	var source_conditions: Dictionary = armored["actors"]["world_player"]["deck_state"][
		"target_conditions_by_instance"]
	assert_eq(source_conditions["world_benlei_dao_01"], [
		{"kind": "target_has_status", "status": JINGANG_STATUS}])
	assert_eq(source_conditions.get("world_benlei_dao_02", []), [])


func _candidate_battle(target_has_jingang: bool) -> Dictionary:
	var ruleset_catalog := _read_json(RULESET_PATH)
	var ruleset_raw: Dictionary = ruleset_catalog.get("candidate_definition", {}).duplicate(true)
	ruleset_raw["id"] = String(ruleset_catalog.get("candidate_ruleset_id", ""))
	var ruleset: RtRulesetDef = RulesetDef.from_dict(ruleset_raw)
	if ruleset == null:
		return {"ok": false, "diagnostic": "candidate ruleset did not parse"}
	var skill_catalog := _read_json(SKILL_CATALOG_PATH)
	var skills: Dictionary = {}
	for profile_value: Variant in skill_catalog.get("profiles", []):
		var profile: Dictionary = profile_value
		if not ["skill.blade.benlei_dao", "skill.palm.hantan_zhang"].has(
				String(profile.get("source_skill_id", ""))):
			continue
		var raw_skill: Dictionary = profile.get("candidate_skill", {})
		var skill: RtSkillDef = SkillDef.from_dict(raw_skill, ruleset)
		if skill == null:
			return {"ok": false, "diagnostic": "one-shot candidate skill did not parse"}
		skills[skill.id] = skill
	var deck_catalog := _read_json(DECK_CATALOG_PATH)
	var deck_raw: Dictionary = {}
	for build_value: Variant in deck_catalog.get("builds", []):
		var build: Dictionary = build_value
		if String(build.get("loadout_id", "")) == ONESHOT_BUILD:
			deck_raw = build.get("candidate_deck", {}).duplicate(true)
			break
	var deck: RtDeckDef = DeckDef.from_dict(deck_raw, {ruleset.id: ruleset}, skills)
	if deck == null:
		return {"ok": false, "diagnostic": "one-shot candidate deck did not parse"}
	var passive_profile: Dictionary = {}
	for build_value: Variant in deck_catalog.get("builds", []):
		var build: Dictionary = build_value
		if String(build.get("loadout_id", "")) == ONESHOT_BUILD:
			passive_profile = build.get("candidate_passive_reaction", {}).duplicate(true)
			break
	var units: Array[Dictionary] = [
		{"unit_id": "player", "side": "player", "cell": [0, 0], "deck_id": deck.id,
			"control_mode": "manual", "stats": _stats(1000, 14),
			"passive_reaction": passive_profile, "source_status_ids": []},
		{"unit_id": "target", "side": "enemy", "cell": [1, 0], "deck_id": deck.id,
			"control_mode": "npc", "stats": _stats(1000, 13),
			"source_status_ids": [JINGANG_STATUS] if target_has_jingang else []},
	]
	var scenario_raw := {"schema_version": 6, "id": "rt.scenario.b01_oneshot_semantics",
		"ruleset_id": ruleset.id, "width": 2, "height": 1, "objective": "defeat",
		"terrain": [".."], "tile_metadata": {"traversal_costs": [], "cover_cells": []},
		"units": units, "reinforcements": []}
	var scenario: RtScenarioDef = ScenarioDef.from_dict(scenario_raw,
		{ruleset.id: ruleset}, {deck.id: deck})
	if scenario == null:
		return {"ok": false, "diagnostic": "one-shot candidate scenario did not parse"}
	var content := {"content_hash": "a".repeat(64), "rulesets": {ruleset.id: ruleset},
		"skills": skills, "decks": {deck.id: deck}, "scenarios": {scenario.id: scenario}}
	var state: Variant = BattleFactory.begin(content, scenario.id,
		"rt.battle.b01_oneshot_semantics", 107)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "one-shot candidate battle factory failed"}
	return {"ok": true, "state": state}


func _prepare_conditional_card(state_value: Dictionary) -> Dictionary:
	var state: Dictionary = state_value
	var player_draft := DeckRules.commit_draft_deltas(state, "player", ["world_benlei_dao_01"])
	if (player_draft.get("deltas", []) as Array).is_empty():
		return {"ok": false, "diagnostic": "player draft did not offer the conditional Benlei instance"}
	var after_player_draft: Variant = Reducer.apply(state, player_draft["deltas"])
	if typeof(after_player_draft) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "player draft reducer rejected the conditional card"}
	state = after_player_draft
	var target_draft := DeckRules.commit_draft_deltas(state, "target", [])
	if (target_draft.get("deltas", []) as Array).is_empty():
		return {"ok": false, "diagnostic": "target draft did not close"}
	var after_target_draft: Variant = Reducer.apply(state, target_draft["deltas"])
	if typeof(after_target_draft) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "target draft reducer did not close the opening phase"}
	return {"ok": true, "state": after_target_draft}


func _policy_uses_conditional_card(observation: Dictionary) -> bool:
	var choice: Dictionary = PolicyRules._choose_action(observation, "player", "auto")
	return String(choice.get("kind", "")) == "play_prepared" \
		and String(choice.get("card_instance_id", "")) == "world_benlei_dao_01"


func _stats(hp: int, speed: int) -> Dictionary:
	return {"hp": hp, "hp_max": hp, "qi": 60, "qi_max": 60, "poise": 40,
		"poise_max": 40, "attack": 0, "defense": 0, "evasion": 0, "speed": speed}


func _projectile_into(owner_id: String, owner_side: String, base_damage: int) -> String:
	return "|".join(["oneshot_crit", owner_id, owner_side, "1", "0", "0", "0", "1",
		"1", str(base_damage), "1", "0", "0", "none", "0", "10000", "physical"])


func _read_json(path: String) -> Dictionary:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return {}
	var parsed := JSON.new()
	if parsed.parse(file.get_as_text()) != OK or typeof(parsed.data) != TYPE_DICTIONARY:
		return {}
	return parsed.data
