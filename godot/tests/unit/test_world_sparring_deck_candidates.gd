extends GutTest
## B01 deck candidates must preserve each real build while remaining outside runtime content.

const SKILL_CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_skill_candidates_v1.json"
const RULESET_CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_ruleset_candidate_v1.json"
const DECK_CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_deck_candidates_v1.json"
const RT_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const RIVAL_BUILD := "npc.qinghe.rival"
const RtRulesetDefScript = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const RtDeckDefScript = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const RtTickClockScript = preload("res://labs/combat_rt_lab/runtime/tick_clock.gd")
const RtDeckRulesScript = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")

var _legacy_libs: Dictionary
var _rt_content: Dictionary
var _skill_catalog: Dictionary
var _ruleset_candidate: Dictionary
var _deck_catalog: Dictionary


func before_all() -> void:
	_legacy_libs = BattleAssembler.load_libs()
	_rt_content = RtContentLoader.load_directory(RT_CONTENT_DIR)
	_skill_catalog = _read_json(SKILL_CANDIDATE_PATH)
	_ruleset_candidate = _read_json(RULESET_CANDIDATE_PATH)
	_deck_catalog = _read_json(DECK_CANDIDATE_PATH)


func test_real_build_decks_parse_and_preserve_exact_source_skill_slots() -> void:
	assert_eq(_deck_catalog.get("status"), "experiment_candidate_only")
	assert_true(bool(_deck_catalog.get("not_runtime_content", false)))
	assert_eq(_deck_catalog.get("ruleset_id"), _ruleset_candidate.get("candidate_ruleset_id"))
	var policy: Dictionary = _deck_catalog.get("deck_size_policy", {})
	assert_eq(int(policy.get("candidate_size", -1)), 8)
	assert_eq(int(policy.get("source_slots_per_build", -1)), 4)
	assert_eq(int(policy.get("instances_per_source_skill", -1)), 2)
	assert_eq(policy.get("status"),
		"owner_selected_starting_policy; two instances per source skill; gameplay value still needs review")
	assert_true(String(_ruleset_candidate.get("field_provenance", {}).get("deck_size", ""))
		.contains("owner-selected B01 starting policy"),
		"ruleset provenance must reflect the owner's selected starting frequency")

	var definition: Dictionary = _ruleset_candidate.get("candidate_definition", {}).duplicate(true)
	definition["id"] = String(_ruleset_candidate.get("candidate_ruleset_id", ""))
	var ruleset: RtRulesetDef = RtRulesetDefScript.from_dict(definition)
	assert_not_null(ruleset, "candidate ruleset must satisfy the real RT schema")
	if ruleset == null:
		return
	assert_eq(ruleset.deck_size, 8)
	assert_eq(ruleset.schema_version, 8,
		"the five-offer world candidate uses the source-turn cadence schema")
	assert_eq(ruleset.legacy_turn_ticks, 30,
		"the owner's selected cadence is explicit in the detached candidate ruleset")
	assert_eq(ruleset.draft_offer_size, 5, "the accepted one-page design offers five cards")
	assert_eq(ruleset.draft_select_count, 3, "the accepted one-page design allows up to three picks")
	assert_eq(ruleset.prepared_limit, 3)
	assert_eq(ruleset.tick_rate_hz, int(1.0 / RtTickClockScript.TICK_SECONDS),
		"authored candidate action values use the runtime's fixed 60 Hz logical clock")

	var skills_by_source: Dictionary = {}
	var skills_by_candidate_id: Dictionary = {}
	for profile_value in _skill_catalog.get("profiles", []):
		var profile: Dictionary = profile_value
		var source_id := String(profile.get("source_skill_id", ""))
		var raw_skill: Dictionary = profile.get("candidate_skill", {})
		var skill: RtSkillDef = RtSkillDefScript.from_dict(raw_skill, ruleset)
		assert_not_null(skill, "each candidate skill must parse before it can appear in a deck")
		if skill == null:
			continue
		skills_by_source[source_id] = skill
		skills_by_candidate_id[skill.id] = skill
	assert_eq(skills_by_source.size(), 7,
		"the candidate catalog covers all selectable Chen Yu builds and the reference rival")

	var runtime_rulesets: Dictionary = {ruleset.id: ruleset}
	var deck_ids: Dictionary = {}
	var build_ids: Dictionary = {}
	for build_value in _deck_catalog.get("builds", []):
		var build: Dictionary = build_value
		var loadout_id := String(build.get("loadout_id", ""))
		assert_false(build_ids.has(loadout_id), "each real build appears once")
		build_ids[loadout_id] = true
		assert_true(_legacy_libs["loadouts"].has(loadout_id))
		var source: LoadoutDef = _legacy_libs["loadouts"][loadout_id]
		var source_skill_ids: Array[String] = []
		var unique_source_skill_ids: Array[String] = []
		var source_target_rules: Array[String] = []
		var source_slot_conditions: Array = []
		for slot_value in source.slots:
			var source_slot: Dictionary = slot_value
			var source_skill_id := String(source_slot["skill_id"])
			source_skill_ids.append(source_skill_id)
			source_target_rules.append(String(source_slot["target_rule"]))
			source_slot_conditions.append(source_slot.get("conditions", []))
			if not unique_source_skill_ids.has(source_skill_id):
				unique_source_skill_ids.append(source_skill_id)
		assert_eq(build.get("source_slot_skill_ids", []), source_skill_ids,
			"candidate deck must retain the exact source slot order for %s" % loadout_id)
		assert_eq(build.get("source_target_rules", []), source_target_rules)
		assert_eq(build.get("source_slot_conditions", []), source_slot_conditions,
			"candidate metadata must retain exact source condition order")
		assert_eq(build.get("source_passive_id"), source.passive_id)
		assert_eq(build.get("source_stance"), source.stance)
		if source.passive_id == "mindlaw.huti_shengong":
			var source_passive: MindlawDef = _legacy_libs["mindlaws"][source.passive_id]
			var source_effect: Dictionary = source_passive.effects[0]
			var candidate_passive: Dictionary = build.get("candidate_passive_reaction", {})
			assert_eq(candidate_passive.get("source_id"), source_passive.id)
			assert_eq(candidate_passive.get("trigger"), source_passive.trigger)
			assert_eq(int(candidate_passive.get("trigger_param", -1)), int(source_passive.trigger_param))
			assert_eq(candidate_passive.get("effect_kind"), source_effect["type"])
			assert_eq(int(candidate_passive.get("amount", -1)), int(source_effect["amount"]))
			assert_eq(int(candidate_passive.get("charges_per_battle", -1)),
				source_passive.charges_per_battle)
			assert_eq(build.get("mapping_blockers", []).size(), 1,
				"the mapped passive no longer appears as a blocker; the source breakout geometry remains")

		var deck_raw: Dictionary = build.get("candidate_deck", {})
		var expected_deck_schema := 3 if loadout_id.ends_with(".oneshot") else 2
		assert_eq(int(deck_raw.get("schema_version", -1)), expected_deck_schema,
			"only the source-condition build opts into the new target-condition card schema")
		assert_false(deck_ids.has(deck_raw.get("id")), "each candidate deck ID must be unique")
		deck_ids[String(deck_raw.get("id", ""))] = true
		var deck: RtDeckDef = RtDeckDefScript.from_dict(deck_raw, runtime_rulesets,
			skills_by_candidate_id)
		assert_not_null(deck, "each candidate deck must satisfy the production deck schema")
		if deck == null:
			continue
		if loadout_id.ends_with(".oneshot"):
			assert_eq(deck.schema_version, RtDeckDefScript.SCHEMA_VERSION)
			assert_eq(deck.cards[0].get("conditions", []), source_slot_conditions[0],
				"the first Benlei instance carries the exact target_has_status gate")
			assert_eq(deck.cards[2].get("conditions", []), [],
				"the repeated unconditional Benlei slot remains available separately")
			var source_passive: MindlawDef = _legacy_libs["mindlaws"][source.passive_id]
			var candidate_passive: Dictionary = build.get("candidate_passive_reaction", {})
			assert_eq(candidate_passive.get("source_id"), source_passive.id)
			assert_eq(candidate_passive.get("trigger"), "on_battle_start")
			assert_eq(candidate_passive.get("effect_kind"), "guaranteed_crit")
			assert_eq(int(candidate_passive.get("crit_chance_bp", -1)), 10000)
			assert_eq(int(candidate_passive.get("crit_mult_delta_bp", -1)), 10000)
			assert_eq(int(candidate_passive.get("charges_per_battle", -1)), 1,
				"Huiyan's one-time 100% critical profile must be pinned to the source passive")
		assert_eq(deck.cards.size(), unique_source_skill_ids.size() * 2,
			"two copies apply per unique source skill, even when a loadout repeats a skill slot")
		assert_eq(deck.opening_core_instance_id, String(deck.cards[0]["instance_id"]))
		var copies_by_skill: Dictionary = {}
		var instance_ids: Dictionary = {}
		for card_value in deck.cards:
			var card: Dictionary = card_value
			var instance_id := String(card["instance_id"])
			var candidate_skill_id := String(card["skill_id"])
			assert_false(instance_ids.has(instance_id), "each stable card instance ID is unique")
			instance_ids[instance_id] = true
			copies_by_skill[candidate_skill_id] = int(copies_by_skill.get(candidate_skill_id, 0)) + 1
			assert_false((_rt_content["skills"] as Dictionary).has(candidate_skill_id),
				"world candidate cards must remain outside the loaded Causeway content")
			var expected_target_policy: Variant = null
			match candidate_skill_id:
				"rt.skill.world_candidate_hantan_zhang":
					expected_target_policy = "priority_controller" if loadout_id.ends_with(".breakout_focus") \
						else "nearest_enemy"
				"rt.skill.world_candidate_liuye_feidao":
					expected_target_policy = "priority_controller"
				"rt.skill.world_candidate_pofeng_dao":
					expected_target_policy = "priority_controller" if loadout_id.ends_with(".breakout_focus") \
						else ("lowest_hp_enemy" if loadout_id.ends_with(".control") else "nearest_enemy")
				"rt.skill.world_candidate_pudao_kan":
					expected_target_policy = "priority_controller" if loadout_id.ends_with(".breakout_focus") \
						else "nearest_enemy"
				"rt.skill.world_candidate_benlei_dao":
					expected_target_policy = "nearest_enemy"
			assert_eq(card.get("target_policy"), expected_target_policy,
				"each supported source target rule is bound to the exact RT card instances")

		for source_skill_id in unique_source_skill_ids:
			var candidate_skill_id := String((skills_by_source[source_skill_id] as RtSkillDef).id)
			assert_eq(int(copies_by_skill.get(candidate_skill_id, 0)), 2,
				"each exact source skill gets two candidate instances: %s" % source_skill_id)
		assert_eq(copies_by_skill.size(), unique_source_skill_ids.size(),
			"candidate deck contains no skills absent from the real source loadout")

	assert_eq(build_ids.size(), SkeletonGameState.BUILD_CHOICES.size(),
		"every selectable Chen Yu build must have a candidate deck")
	for loadout_id_value in SkeletonGameState.BUILD_CHOICES:
		assert_true(build_ids.has(String(loadout_id_value)))
	assert_eq(deck_ids.size(), SkeletonGameState.BUILD_CHOICES.size())
	var rivals: Array = _deck_catalog.get("opponents", [])
	var opponent_loadout_ids: Array[String] = []
	var rival: Dictionary = {}
	for opponent_value in rivals:
		if typeof(opponent_value) != TYPE_DICTIONARY:
			continue
		var opponent: Dictionary = opponent_value
		var opponent_loadout_id := String(opponent.get("loadout_id", ""))
		opponent_loadout_ids.append(opponent_loadout_id)
		if opponent_loadout_id == RIVAL_BUILD:
			rival = opponent
	opponent_loadout_ids.sort()
	assert_eq(opponent_loadout_ids, ["npc.qinghe.boss_jingang", RIVAL_BUILD],
		"the spatial rival and detached Jin'gang source boss each keep a separate candidate deck")
	assert_false(rival.is_empty(), "the reference spatial duel has one separately mapped rival")
	if not rival.is_empty():
		assert_eq(rival.get("loadout_id"), RIVAL_BUILD)
		assert_eq(rival.get("deck_status"),
			"owner_selected_starting_policy_v1; two copies per source skill; gameplay value needs review")
		var rival_source: LoadoutDef = _legacy_libs["loadouts"][RIVAL_BUILD]
		var rival_source_skill_ids: Array[String] = []
		var rival_source_target_rules: Array[String] = []
		var rival_source_slot_conditions: Array = []
		for slot_value in rival_source.slots:
			var slot: Dictionary = slot_value
			rival_source_skill_ids.append(String(slot["skill_id"]))
			rival_source_target_rules.append(String(slot["target_rule"]))
			rival_source_slot_conditions.append(slot.get("conditions", []))
		assert_eq(rival.get("source_slot_skill_ids", []), rival_source_skill_ids,
			"opponent candidate preserves the exact source slot order")
		assert_eq(rival.get("source_target_rules", []), rival_source_target_rules)
		assert_eq(rival.get("source_slot_conditions", []), rival_source_slot_conditions)
		assert_eq(rival_source_skill_ids,
			["skill.blade.pofeng_dao", "skill.blade.pudao_kan"])
		assert_eq(rival_source_target_rules, ["nearest_enemy", "nearest_enemy"])
		assert_eq(rival_source.passive_id, "mindlaw.tiebushan")
		var source_passive: MindlawDef = _legacy_libs["mindlaws"][rival_source.passive_id]
		var source_shield: Dictionary = source_passive.effects[0]
		assert_eq(rival.get("passive_id"), source_passive.id)
		assert_eq(rival.get("source_passive_id"), source_passive.id)
		assert_eq(rival.get("source_stance"), rival_source.stance)
		var candidate_passive: Dictionary = rival.get("candidate_passive_reaction", {})
		assert_eq(candidate_passive.get("source_id"), source_passive.id)
		assert_eq(candidate_passive.get("trigger"), source_passive.trigger)
		assert_eq(candidate_passive.get("effect_kind"), source_shield.get("type"))
		assert_eq(int(candidate_passive.get("amount", -1)), int(source_shield.get("amount", 0)))
		assert_eq(int(candidate_passive.get("charges_per_battle", -1)),
			source_passive.charges_per_battle)
		var route_raw: Dictionary = _ruleset_candidate.get("route_candidate_definition", {}).duplicate(true)
		route_raw["id"] = String(_ruleset_candidate.get("route_candidate_ruleset_id", ""))
		assert_eq(int(route_raw.get("deck_size", -1)), 4)
		assert_eq(int(route_raw.get("draft_offer_size", -1)), 4)
		assert_true((route_raw.get("enabled_effect_kinds", []) as Array).has("shield_on_hit"))
		var route_ruleset: RtRulesetDef = RtRulesetDefScript.from_dict(route_raw)
		assert_not_null(route_ruleset, "source-route ruleset must preserve a 4-card rival deck")
		if route_ruleset != null:
			var route_rulesets: Dictionary = {route_ruleset.id: route_ruleset}
			var rival_deck_raw: Dictionary = rival.get("candidate_deck", {})
			var rival_deck: RtDeckDef = RtDeckDefScript.from_dict(rival_deck_raw,
				route_rulesets, skills_by_candidate_id)
			assert_not_null(rival_deck,
				"the reference rival deck must pass the production RT schema under its test-only ruleset")
			if rival_deck != null:
				assert_eq(rival_deck.cards.size(), route_ruleset.deck_size)
				var rival_copies_by_skill: Dictionary = {}
				for card_value in rival_deck.cards:
					var card: Dictionary = card_value
					var candidate_skill_id := String(card["skill_id"])
					rival_copies_by_skill[candidate_skill_id] = int(
						rival_copies_by_skill.get(candidate_skill_id, 0)) + 1
					assert_eq(card.get("target_policy"), "nearest_enemy")
					assert_false((_rt_content["skills"] as Dictionary).has(candidate_skill_id))
				for source_skill_id in rival_source_skill_ids:
					var candidate_skill_id := String(
						(skills_by_source[source_skill_id] as RtSkillDef).id)
					assert_eq(int(rival_copies_by_skill.get(candidate_skill_id, 0)), 2,
						"each actual rival source skill gets two candidate instances")
				assert_eq(rival_copies_by_skill.size(), rival_source_skill_ids.size(),
					"rival deck contains no replacement skills")
			assert_eq(String(rival_deck_raw.get("ruleset_id", "")), route_ruleset.id)
	assert_eq(deck_ids.size() + 1, SkeletonGameState.BUILD_CHOICES.size() + 1,
		"all four Chen Yu build decks and the separate rival candidate remain inspectable")
	assert_eq(_rt_content["content_hash"],
		RtContentLoader.load_directory(RT_CONTENT_DIR)["content_hash"],
		"candidate decks must not mutate or enter the closed runtime bundle")


func test_unequal_source_decks_share_maximum_and_offer_only_available_instances() -> void:
	var definition: Dictionary = _ruleset_candidate.get("candidate_definition", {}).duplicate(true)
	definition["id"] = String(_ruleset_candidate.get("candidate_ruleset_id", ""))
	var ruleset: RtRulesetDef = RtRulesetDefScript.from_dict(definition)
	assert_not_null(ruleset)
	if ruleset == null:
		return
	assert_eq(ruleset.schema_version, 8)
	assert_eq(ruleset.legacy_turn_ticks, 30)
	var skills_by_id: Dictionary = {}
	for profile_value in _skill_catalog.get("profiles", []):
		var profile: Dictionary = profile_value
		var parsed_skill: RtSkillDef = RtSkillDefScript.from_dict(
			profile.get("candidate_skill", {}), ruleset)
		assert_not_null(parsed_skill)
		if parsed_skill != null:
			skills_by_id[parsed_skill.id] = parsed_skill
	var rulesets: Dictionary = {ruleset.id: ruleset}
	var player_candidate: Dictionary = {}
	for build_value in _deck_catalog.get("builds", []):
		var build: Dictionary = build_value
		if String(build.get("loadout_id", "")) == "npc.qinghe.chen_yu":
			player_candidate = build
			break
	var player_raw: Dictionary = player_candidate.get("candidate_deck", {}).duplicate(true)
	assert_eq(String(player_raw.get("ruleset_id", "")), ruleset.id,
		"the authored player candidate names the general experiment ruleset")
	player_raw["ruleset_id"] = ruleset.id
	var player_deck: RtDeckDef = RtDeckDefScript.from_dict(player_raw, rulesets, skills_by_id)
	assert_not_null(player_deck, "the exact eight-card player candidate fits the ruleset maximum")
	var rivals: Array = _deck_catalog.get("opponents", [])
	if rivals.is_empty():
		assert_false(rivals.is_empty(), "the source duel must retain its exact rival deck")
		return
	var rival_candidate: Dictionary = {}
	for opponent_value in rivals:
		if typeof(opponent_value) == TYPE_DICTIONARY \
				and String((opponent_value as Dictionary).get("loadout_id", "")) == RIVAL_BUILD:
			rival_candidate = opponent_value
			break
	assert_false(rival_candidate.is_empty(), "the source duel must retain its exact rival deck")
	if rival_candidate.is_empty():
		return
	var rival_raw: Dictionary = rival_candidate.get("candidate_deck", {}).duplicate(true)
	assert_eq(String(rival_raw.get("ruleset_id", "")),
		String(_ruleset_candidate.get("route_candidate_ruleset_id", "")),
		"the authored rival still names its separate test-only route ruleset")
	rival_raw["ruleset_id"] = ruleset.id
	var rival_deck: RtDeckDef = RtDeckDefScript.from_dict(rival_raw, rulesets, skills_by_id)
	assert_not_null(rival_deck, "the exact four-card rival candidate may share that maximum")
	if player_deck == null or rival_deck == null:
		return
	assert_eq(player_deck.ruleset_id, ruleset.id,
		"the detached projection uses the shared five-offer ruleset")
	assert_eq(rival_deck.ruleset_id, ruleset.id,
		"the test-only rival can be rebound without padding source skills")
	assert_eq(player_deck.cards.size(), 8)
	assert_eq(rival_deck.cards.size(), 4)
	var player_state: Dictionary = RtDeckRulesScript.initialize_actor(player_deck,
		skills_by_id, "rt.battle.b01_dual_deck_size", "world_player", 71004, ruleset)
	var rival_state: Dictionary = RtDeckRulesScript.initialize_actor(rival_deck,
		skills_by_id, "rt.battle.b01_dual_deck_size", "rival", 71004, ruleset)
	assert_true(player_state.get("ok", false))
	assert_true(rival_state.get("ok", false))
	if not player_state.get("ok", false) or not rival_state.get("ok", false):
		return
	assert_eq(player_state["deck_state"]["candidates"].size(), 5,
		"the full player deck receives the configured five-card opening offer")
	assert_eq(rival_state["deck_state"]["candidates"].size(), 4,
		"the smaller source deck offers all four real instances without replacement cards")
	assert_eq(rival_state["deck_state"]["draw"], [])
	assert_eq(rival_state["deck_state"]["all_instances"].size(), 4)


func _read_json(path: String) -> Dictionary:
	var file := FileAccess.open(path, FileAccess.READ)
	assert_not_null(file, "candidate input must exist: %s" % path)
	if file == null:
		return {}
	var parsed := JSON.new()
	assert_eq(parsed.parse(file.get_as_text()), OK, parsed.get_error_message())
	assert_true(typeof(parsed.data) == TYPE_DICTIONARY)
	return parsed.data if typeof(parsed.data) == TYPE_DICTIONARY else {}
