extends GutTest
## Experimental world-skill profiles are source-audited, schema-valid and kept
## outside the playable RT content bundle until their blockers are resolved.

const CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_skill_candidates_v1.json"
const DECK_CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_deck_candidates_v1.json"
const RULESET_CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_ruleset_candidate_v1.json"
const TOPOLOGY_CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_topology_candidate_v1.json"
const TOPOLOGY_CANDIDATE_B_PATH := "res://game/battle/data/rt_world_sparring_topology_candidate_b_v1.json"
const RT_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const SPATIAL_DUEL_PATH := "res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json"
const TEAHOUSE_ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/a_he_teahouse_assault.json"
const DUEL_RIVAL_ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/duel_rival.json"
const GENERAL_BUILD := "npc.qinghe.chen_yu"
const CONTROL_BUILD := "npc.qinghe.chen_yu.control"
const ONESHOT_BUILD := "npc.qinghe.chen_yu.oneshot"
const BREAKOUT_FOCUS_BUILD := "npc.qinghe.chen_yu.breakout_focus"
const RIVAL_BUILD := "npc.qinghe.rival"
const TILED_CANDIDATE_TERRAIN := ["....#....", "#...#..#.", ".........", "....#....", "....#...."]
const CONTROL_MANUAL := "item.manual.fugu_zhang_pu"
const CONTROLLER_ENCOUNTER_PATH := "res://labs/combat_lab/data/encounters/escort_chain_grab.json"
const CandidateRuleset = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const CandidateSkill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const CandidateDeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const CandidateScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const CandidateBattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const CandidateBattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const CandidateActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const CandidateHitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const CandidateSnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const CandidateRngService = preload("res://core/rng_service.gd")
const CandidateObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const CandidateGridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const PolicyRules = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const CandidateReducer = preload("res://core/reducer.gd")

var _legacy_libs: Dictionary
var _item_defs: Dictionary
var _rt_content: Dictionary
var _catalog: Dictionary
var _deck_catalog: Dictionary
var _ruleset_catalog: Dictionary


func before_all() -> void:
	_legacy_libs = BattleAssembler.load_libs()
	_item_defs = SkeletonGameState.load_item_defs()
	_rt_content = RtContentLoader.load_directory(RT_CONTENT_DIR)
	var file := FileAccess.open(CANDIDATE_PATH, FileAccess.READ)
	assert_not_null(file, "candidate catalog must be available to its source audit")
	if file == null:
		return
	var parsed := JSON.new()
	assert_eq(parsed.parse(file.get_as_text()), OK, parsed.get_error_message())
	assert_true(typeof(parsed.data) == TYPE_DICTIONARY)
	if typeof(parsed.data) == TYPE_DICTIONARY:
		_catalog = parsed.data
	var deck_file := FileAccess.open(DECK_CANDIDATE_PATH, FileAccess.READ)
	assert_not_null(deck_file, "deck candidate catalog must be available to its source audit")
	if deck_file == null:
		return
	var deck_parsed := JSON.new()
	assert_eq(deck_parsed.parse(deck_file.get_as_text()), OK, deck_parsed.get_error_message())
	assert_true(typeof(deck_parsed.data) == TYPE_DICTIONARY)
	if typeof(deck_parsed.data) == TYPE_DICTIONARY:
		_deck_catalog = deck_parsed.data
	var ruleset_file := FileAccess.open(RULESET_CANDIDATE_PATH, FileAccess.READ)
	assert_not_null(ruleset_file, "ruleset candidate must be available to its source audit")
	if ruleset_file == null:
		return
	var ruleset_parsed := JSON.new()
	assert_eq(ruleset_parsed.parse(ruleset_file.get_as_text()), OK, ruleset_parsed.get_error_message())
	assert_true(typeof(ruleset_parsed.data) == TYPE_DICTIONARY)
	if typeof(ruleset_parsed.data) == TYPE_DICTIONARY:
		_ruleset_catalog = ruleset_parsed.data


func test_candidate_profiles_are_complete_unit_annotated_and_parse_as_rt_skills() -> void:
	assert_eq(_catalog.get("status"), "experiment_candidate_only")
	assert_true(bool(_catalog.get("not_runtime_content", false)))
	assert_false((_catalog.get("global_blockers", []) as Array).is_empty())
	assert_eq(_catalog["conversion_hypotheses"]["power"]["conversion"],
		"floor(source_power / 5)")
	assert_true(String(_catalog["conversion_hypotheses"]["power"]["status"])
		.contains("accepted_fixed_median_mapping"))
	assert_eq(_catalog["conversion_hypotheses"]["world_actor_stats"]["conversion"],
		"floor(source_value / 5)")
	var range_policy: Dictionary = _catalog["conversion_hypotheses"]["range"]
	assert_eq(range_policy.get("status"), "owner_selected_rt_cell_range_v1")
	assert_eq(range_policy.get("target_unit"), "RT board-cell Manhattan distance")
	assert_true(String(range_policy.get("conversion", "")).contains(
		"do not retain the source zone-edge action restriction"))
	assert_true(String(range_policy.get("opening_example", "")).contains(
		"range 3 reaches the two-cell B01 opening"))
	assert_true(String(range_policy.get("remaining_review", "")).contains(
		"Scripted A/B Godot captures confirm Liuye reaches the two-cell opening"))
	assert_true(String(range_policy.get("remaining_review", "")).contains(
		"human timing and balance review remain open"))
	assert_false(JSON.stringify(_catalog["global_blockers"]).contains(
		"zone hops are not proven equivalent to board cells"),
		"the selected range policy must not remain mislabeled as unresolved")
	assert_eq(_catalog["conversion_hypotheses"]["variance"]["status"],
		"accepted_policy_discarded")
	var accepted_limitations := JSON.stringify(_catalog.get("accepted_limitations", []))
	assert_true(accepted_limitations.contains(
		"fixed-median /5 mapping matches the sampled 20-pair median matrix"))
	assert_true(accepted_limitations.contains(
		"intentionally discards legacy per-hit variance"))
	assert_true(accepted_limitations.contains("does not establish full-battle equivalence"))
	assert_false(JSON.stringify(_catalog["global_blockers"]).contains("fixed-median"),
		"the owner-selected variance loss is an accepted limitation, not an unresolved mapping blocker")
	assert_eq(_catalog["conversion_hypotheses"]["qi"]["conversion"], "identity")
	assert_eq(_catalog["conversion_hypotheses"]["qi"]["source_field"],
		"CharacterState.stats.inner")
	assert_eq(_catalog["conversion_hypotheses"]["qi"]["status"],
		"identity_source_verified; future world ruleset capacity remains pending")
	var timing_policy: Dictionary = _catalog["conversion_hypotheses"]["timing"]
	assert_eq(timing_policy.get("status"), "owner_selected_detached_starting_tuning")
	assert_false(bool(timing_policy.get("legacy_timing_equivalence", true)))
	assert_false(bool(timing_policy.get("runtime_ready", true)))
	assert_eq((timing_policy.get("detached_playtest_evidence", []) as Array).size(), 2)
	assert_true((_catalog["global_blockers"] as Array).has(
		"candidate ruleset qi_cap is 60 for the pinned Chen Yu baseline (inner 60) and reference rival (inner 50); recompute qi_cap_min for every actual setup. Beiming qi_steal is already source-mapped and opt-in in the detached candidate, which is not runtime content"))
	assert_false(JSON.stringify(_catalog["global_blockers"]).contains(
		"enable qi_steal when Beiming is mapped"),
		"the candidate's existing Beiming effect gate must not remain mislabeled as unmapped")
	assert_false(JSON.stringify(_catalog["global_blockers"]).contains("Qi maximum remain unresolved"),
		"source-backed inner to qi_max mapping must not remain mislabeled as unknown")
	assert_true(JSON.stringify(_catalog["global_blockers"]).contains(
		"inventory.learned_skills is only a build-unlock gate and does not compose extra cards"),
		"the candidate catalog must state the source-backed active-build skill selection rule")
	assert_false(JSON.stringify(_catalog["global_blockers"]).contains(
		"learned-skill selection remain unresolved"),
		"active-build selection is now pinned from player.loadout_id and LoadoutDef slots")
	assert_eq(_catalog["conversion_hypotheses"]["cooldown"]["target_unit"],
		"future action windows opened by the same actor")
	assert_eq(_catalog["conversion_hypotheses"]["cooldown"]["status"],
		"selected_action_window_policy_kernel_supported")
	assert_eq(_catalog["conversion_hypotheses"]["item_granted_skills"]["status"],
		"legacy_ledger_only_v1",
		"item grant_skill_ids stay out of battle cards under the current loot contract")
	assert_eq(_catalog["conversion_hypotheses"]["legacy_turn_duration"]["conversion"],
		"30 RT ticks per legacy battle turn; owner-selected candidate cadence for stun/chill duration, source-turn Qi regeneration, and Jin'gang control-toughness decay")
	assert_eq(_catalog["conversion_hypotheses"]["legacy_turn_duration"]["status"],
		"owner_selected_candidate_cadence_for_stun_chill_qi_and_control_toughness")
	for field_value in _catalog.get("generated_field_contracts", []):
		var generated_field: Dictionary = field_value
		assert_false(String(generated_field.get("source_unit", "")).is_empty())
		assert_false(String(generated_field.get("target_unit", "")).is_empty())
		assert_false(String(generated_field.get("conversion", "")).is_empty())
		assert_false(String(generated_field.get("missing_handling", "")).is_empty())
	var context: Dictionary = _catalog["ruleset_context"]
	assert_eq(int(context["tick_rate_hz"]), 60, "candidate timing values are RT ticks at 60 Hz")
	var ruleset := CandidateRuleset.new()
	ruleset.qi_cap = int(context["qi_cap_for_schema_check"])
	ruleset.schema_version = 6
	ruleset.hit_chance_policy = String(context.get("hit_chance_policy", "none"))
	for effect_kind in context["enabled_effect_kinds_for_schema_check"]:
		ruleset.enabled_effect_kinds.append(String(effect_kind))
	var profiles_by_source: Dictionary = {}
	var profiles_by_rt_id: Dictionary = {}
	for profile_value in _catalog.get("profiles", []):
		var profile: Dictionary = profile_value
		var source_id := String(profile.get("source_skill_id", ""))
		var candidate_raw: Dictionary = profile.get("candidate_skill", {})
		assert_false(source_id.is_empty())
		assert_false(profiles_by_source.has(source_id), "one candidate must describe each source skill")
		assert_true(profile.has("runtime_blockers") and not profile["runtime_blockers"].is_empty(),
			"a numeric profile does not imply runtime readiness")
		var profile_blockers := JSON.stringify(profile["runtime_blockers"])
		assert_false(profile_blockers.contains("per-hit variance"),
			"the accepted median policy limitation is not a per-skill mapping blocker")
		assert_false(profile_blockers.contains("legacy physical damage pipeline differs from RT flat damage"),
			"the accepted fixed-median policy must not be mislabeled as an unconverted damage field")
		profiles_by_source[source_id] = profile
		var candidate_id := String(candidate_raw.get("id", ""))
		assert_true(candidate_id.begins_with("rt.skill.world_candidate_"))
		assert_eq(candidate_id, "rt.skill.world_candidate_" + source_id.get_slice(".", source_id.get_slice_count(".") - 1),
			"candidate IDs retain the source skill's terminal token")
		assert_false(profiles_by_rt_id.has(candidate_id), "candidate skill IDs must be unique")
		profiles_by_rt_id[candidate_id] = true
		var candidate: RtSkillDef = CandidateSkill.from_dict(candidate_raw, ruleset)
		assert_not_null(candidate, "candidate must satisfy the RT skill schema even while blocked")
		if candidate != null:
			assert_eq(candidate.to_dict(), _normalize_json_numbers(candidate_raw))
			assert_eq(candidate.damage_channel, String(candidate_raw.get("damage_channel", "physical")),
				"optional candidate channels round-trip through the current RT kernel contract")
			assert_eq(candidate.cooldown_action_windows,
				int(profile["source_snapshot"]["cooldown_rounds"]),
				"candidate cooldowns preserve the selected actor-window count")
		var source: SkillDef = _legacy_libs["skills"].get(source_id)
		assert_not_null(source, "candidate must pin a real validated source SkillDef")
		if source != null:
			var source_dict := source.to_dict()
			var snapshot: Dictionary = _normalize_json_numbers(profile.get("source_snapshot", {}))
			assert_eq(snapshot.get("action_type"), source_dict["action_type"])
			assert_eq(snapshot.get("cooldown_rounds"), source_dict["cooldown"])
			assert_eq(snapshot.get("qi_cost"), source_dict["qi_cost"])
			assert_eq(snapshot.get("range_zone_hops"), source_dict["range"])
			assert_eq(_normalize_json_numbers(snapshot.get("aoe")), source_dict["aoe"])
			assert_eq(snapshot.get("power"), source_dict["power"])
			assert_eq(snapshot.get("damage_type"), source_dict["damage_type"])
			assert_eq(candidate_raw.get("damage_channel", "physical"), snapshot["damage_type"],
				"candidate damage channel preserves the validated source category")
			assert_true(_has_audit(profile, "SkillDef.damage_type", "candidate_kernel_supported"))
			assert_eq(snapshot.get("accuracy_mod_bp"), source_dict["accuracy_mod"])
			assert_eq(_normalize_json_numbers(snapshot.get("effects")), source_dict["effects"])
			assert_eq(candidate_raw.get("display_name"), source.display_name + "（试招）")
			assert_eq(int(candidate_raw["qi_cost"]), int(snapshot["qi_cost"]),
				"candidate Qi cost must keep the declared identity mapping")
			assert_eq(int(candidate_raw["damage"]), floori(int(snapshot["power"]) / 5),
				"candidate damage must follow the accepted fixed-median scale")
			assert_true(_has_audit(profile, "SkillDef.power", "accepted_fixed_median_mapping"),
				"the numeric scale is accepted while unrelated runtime blockers remain")
			assert_eq(int(candidate_raw["range_cells"]), int(snapshot["range_zone_hops"]),
				"candidate cell range keeps the source SkillDef numeric value")
			var range_audit := _audit_for_source_field(profile, "SkillDef.range")
			assert_eq(range_audit.get("status"), "owner_selected_rt_cell_range_v1")
			assert_eq(range_audit.get("rt_unit"), "RT board-cell Manhattan distance")
			assert_true(String(range_audit.get("conversion", "")).contains(
				"source zone-edge action restrictions are intentionally not retained"))
		var field_audit: Array = profile.get("field_audit", [])
		assert_true(field_audit.size() >= 8, "the conversion needs a row for each important source dimension")
		for field_value in field_audit:
			var field: Dictionary = field_value
			assert_false(String(field.get("source_unit", "")).is_empty(), "each row states source units or their absence")
			assert_false(String(field.get("conversion", "")).is_empty(), "each row states a conversion or explicitly none")
			assert_false(String(field.get("status", "")).is_empty())
			assert_false(String(field.get("missing_handling", "")).is_empty(),
				"missing-field behavior must be explicit")
			if field.get("rt_field") != null:
				assert_false(String(field.get("rt_unit", "")).is_empty(), "mapped candidate field states target units")
		var cooldown_audit := _audit_for_source_field(profile, "SkillDef.cooldown")
		assert_eq(cooldown_audit.get("rt_field"), "cooldown_action_windows")
		assert_eq(int(cooldown_audit.get("candidate_value", -1)),
			int(profile["source_snapshot"]["cooldown_rounds"]),
			"legacy cooldown count maps to the same number of future actor action windows")
		assert_eq(cooldown_audit.get("status"), "candidate_kernel_supported")
		assert_true(String(cooldown_audit.get("conversion", ""))
			.contains("decrement before skill checks"),
			"cooldown expires before availability is evaluated in the next actor window")
		for blocker_value in profile.get("runtime_blockers", []):
			assert_false(String(blocker_value).contains("cooldown"),
				"implemented action-window cooldown is no longer a profile blocker")
		var timing_status := "owner_selected_detached_starting_tuning"
		assert_true(_has_target_audit(profile, "counter_window/can_counter", timing_status),
			"counterability must be labeled as selected detached tuning")
		assert_true(_has_target_audit(profile,
			"startup_ticks/active_ticks/recovery_ticks", timing_status),
			"legacy SkillDef has no authored phases; candidate timing remains non-runtime")
	assert_eq(profiles_by_source.size(), 7,
		"all four selectable Chen Yu builds and the reference rival contain seven unique source skills")
	assert_true(profiles_by_source.has("skill.fist.hengsao_qianjun"))
	assert_true(profiles_by_source.has("skill.palm.hantan_zhang"))
	assert_true(profiles_by_source.has("skill.hidden_weapon.liuye_feidao"))
	assert_true(profiles_by_source.has("skill.blade.pofeng_dao"))
	assert_true(profiles_by_source.has("skill.fist.leiyin_quan"))
	assert_true(profiles_by_source.has("skill.blade.benlei_dao"),
		"the learned one-shot build's unique source skill requires an explicit candidate profile")
	assert_true(profiles_by_source.has("skill.blade.pudao_kan"),
		"the reference spatial-duel rival's second actual loadout slot needs its own source profile")
	var benlei: Dictionary = profiles_by_source["skill.blade.benlei_dao"]
	assert_eq(benlei["source_snapshot"]["element"], "thunder")
	assert_eq(benlei["candidate_skill"].get("damage_element"), "thunder",
		"the source thunder element maps through the opt-in elemental damage candidate")
	assert_true(_has_audit(benlei, "SkillDef.element", "kernel_supported_candidate_mapping"),
		"the source thunder element has an explicit RT elemental rule mapping")
	assert_true(_has_audit(benlei, "StatusDef.flat_reduction", "kernel_supported_candidate_mapping"),
		"Jin'gang's source static flat reduction has an explicit detached kernel mapping")
	assert_true(_has_target_audit(benlei, "poise_damage", "owner_selected_detached_starting_tuning"),
		"Benlei's per-hit poise value is a selected detached tuning, not a source stat")
	assert_false((benlei["runtime_blockers"] as Array).any(
		func(blocker: String) -> bool: return blocker.contains("flat_reduction remains unmapped")),
		"the B01 one-shot candidate should not retain the resolved flat-reduction blocker")
	assert_false((benlei["runtime_blockers"] as Array).any(
		func(blocker: String) -> bool:
			return blocker.contains("dynamic control_toughness") and blocker.contains("unmapped")),
		"the B01 source-turn candidate now covers the mapped control-toughness profile")
	assert_true((benlei["runtime_blockers"] as Array).any(
		func(blocker: String) -> bool: return blocker.contains("authoritative arena geometry")),
		"the catalog must keep production entry blocked on the unresolved source geometry")
	assert_false((benlei["runtime_blockers"] as Array).any(
		func(blocker: String) -> bool: return blocker.contains("elemental damage")),
		"elemental resistance support removes only that blocker; other source status layers remain unresolved")
	assert_eq(profiles_by_source["skill.palm.hantan_zhang"]["candidate_skill"].get("damage_channel"),
		"internal", "the real internal skill explicitly selects internal mitigation")
	assert_false(profiles_by_source["skill.fist.hengsao_qianjun"]["candidate_skill"].has("damage_channel"),
		"physical keeps the default field omitted from canonical RT skill data")
	assert_true(_has_audit(profiles_by_source["skill.fist.leiyin_quan"],
		"SkillDef.effects.status.stun.duration", "accepted_starting_tuning_value"),
		"the owner-selected 30-tick rate maps two legacy turns to 60 RT ticks")
	assert_true((profiles_by_source["skill.fist.leiyin_quan"]["runtime_blockers"] as Array)
		.all(func(blocker: String) -> bool: return not blocker.contains("stun duration")),
		"the selected stun duration no longer appears as an unresolved profile blocker")
	assert_true(_has_audit(profiles_by_source["skill.palm.hantan_zhang"],
		"SkillDef.effects.status.chill", "owner_selected_candidate_kernel_supported"),
		"the chosen chill interpretation maps to the action-delay effect")
	assert_eq(_rt_content["content_hash"], RtContentLoader.load_directory(RT_CONTENT_DIR)["content_hash"],
		"candidate data stays outside the closed RT bundle and its content hash")
	for candidate_id in profiles_by_rt_id:
		assert_false(_rt_content["skills"].has(candidate_id), "candidate IDs are not silently loaded as runtime content")


func test_all_selectable_builds_have_exact_slot_coverage_but_mapper_stays_closed() -> void:
	var profiles_by_source: Dictionary = {}
	for profile_value in _catalog["profiles"]:
		var profile: Dictionary = profile_value
		profiles_by_source[String(profile["source_skill_id"])] = profile
	var catalog_builds: Dictionary = {}
	for build_value in _catalog.get("builds", []):
		var build: Dictionary = build_value
		catalog_builds[String(build["loadout_id"])] = build
	assert_eq(catalog_builds.size(), SkeletonGameState.BUILD_CHOICES.size())
	for loadout_id_value in SkeletonGameState.BUILD_CHOICES:
		var loadout_id := String(loadout_id_value)
		assert_true(catalog_builds.has(loadout_id), "each selectable loadout needs a source-backed candidate")
		var source_loadout: LoadoutDef = _legacy_libs["loadouts"][loadout_id]
		var candidate_build: Dictionary = catalog_builds[loadout_id]
		var candidate_slots: Array = candidate_build["slots"]
		assert_eq(candidate_slots.size(), source_loadout.slots.size())
		assert_eq(candidate_build.get("source_passive_id"), source_loadout.passive_id)
		assert_eq(candidate_build.get("source_stance"), source_loadout.stance)
		for index in source_loadout.slots.size():
			var source_slot: Dictionary = source_loadout.slots[index]
			var candidate_slot: Dictionary = candidate_slots[index]
			var source_skill_id := String(source_slot["skill_id"])
			assert_eq(candidate_slot.get("skill_id"), source_skill_id)
			assert_eq(candidate_slot.get("target_rule"), source_slot["target_rule"])
			assert_eq(candidate_slot.get("conditions", []), source_slot.get("conditions", []),
				"source slot conditions must be retained even when RT cards cannot execute them")
			var expected_target_policy: Variant = null
			var expected_target_status := "experiment_candidate_policy"
			if String(source_slot["target_rule"]) == "all_adjacent_enemies":
				expected_target_policy = "all_cardinal_adjacent_opponents_at_contact"
			elif String(source_slot["target_rule"]) == "nearest_enemy":
				expected_target_policy = "nearest_opponent_by_manhattan_then_actor_id"
			elif String(source_slot["target_rule"]) == "priority_controller":
				expected_target_policy = "priority_controller_by_manhattan_then_actor_id"
			elif String(source_slot["target_rule"]) == "lowest_hp_enemy":
				expected_target_policy = "lowest_hp_then_manhattan_then_actor_id"
			assert_true(profiles_by_source.has(source_skill_id))
			if not profiles_by_source.has(source_skill_id):
				continue
			var candidate_shape := String(profiles_by_source[source_skill_id]["candidate_skill"]["shape"])
			match source_skill_id:
				"skill.fist.hengsao_qianjun", "skill.fist.leiyin_quan":
					assert_eq(candidate_shape, "adjacent_all")
				"skill.hidden_weapon.liuye_feidao":
					assert_eq(candidate_shape, "line_projectile")
				_:
					assert_eq(candidate_shape, "single_adjacent")
			assert_eq(candidate_slot.get("rt_target_policy"), expected_target_policy)
			assert_eq(candidate_slot.get("status"), expected_target_status)
			assert_eq(candidate_slot.get("candidate_skill_id"),
				profiles_by_source[source_skill_id]["candidate_skill"]["id"])
	var content_hash := String(_rt_content["content_hash"])
	var general := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var general_result := WorldSparringMapper.inspect(general, _legacy_libs, _item_defs, content_hash)
	assert_false(general_result["ok"])
	assert_true(_reason_codes(general_result).has("unmapped_world_skill"))
	assert_true(_reason_codes(general_result).has("unmapped_rt_deck"))
	assert_eq(general_result["setup_preview"]["rt_actor_stat_preview"]["qi_max"],
		general["player"]["stats"]["inner"])
	assert_false(JSON.stringify(general_result["setup_preview"]).contains("world_candidate"),
		"candidate profiles must never leak into the detached runtime preview")
	var control := _unlock_control_build()
	var control_result := WorldSparringMapper.inspect(control, _legacy_libs, _item_defs, content_hash)
	assert_false(control_result["ok"])
	assert_true(_reason_codes(control_result).has("unmapped_world_skill"))
	assert_true(_reason_codes(control_result).has("unmapped_rt_deck"))
	assert_eq(control_result["setup_preview"]["rt_actor_stat_preview"]["qi_max"],
		control["player"]["stats"]["inner"])
	assert_false(JSON.stringify(control_result["setup_preview"]).contains("world_candidate"))


func test_b01_legacy_accuracy_formula_has_versioned_rt_card_actor_and_policy_fields() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SPATIAL_DUEL_PATH))
	assert_not_null(setup, "accuracy audit must load the authored Qinghe duel")
	if setup == null:
		return
	var arena := BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	if arena == null:
		return
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	assert_true(typeof(assembled) == TYPE_DICTIONARY)
	if typeof(assembled) != TYPE_DICTIONARY:
		return
	var units: Dictionary = assembled["state"]["units"]
	var chen_yu: Dictionary = units["player"]
	var rival: Dictionary = units["rival"]
	assert_eq(int(chen_yu["evasion"]), 8)
	assert_eq(int(rival["evasion"]), 7)
	var leiyin: SkillDef = _legacy_libs["skills"]["skill.fist.leiyin_quan"]
	assert_not_null(leiyin)
	if leiyin == null:
		return
	assert_eq(leiyin.accuracy_mod, 2000,
		"Leiyin adds 20 percentage points to the legacy hit chance")
	var leiyin_profile: Dictionary = _profiles_by_source()["skill.fist.leiyin_quan"]
	var accuracy_audit: Dictionary = _audit_for_source_field(leiyin_profile, "SkillDef.accuracy_mod")
	assert_eq(int(accuracy_audit.get("source_value", 0)), 2000)
	assert_eq(accuracy_audit.get("rt_field"), "accuracy_mod_bp")
	assert_eq(accuracy_audit.get("status"), "owner_selected_candidate_kernel_supported")
	assert_eq(int(leiyin_profile["candidate_skill"].get("accuracy_mod_bp", -1)), 2000)
	assert_true(CandidateSkill.KEYS_V3.has("accuracy_mod_bp"),
		"RT skill schema v3 carries the source accuracy modifier")
	assert_true(CandidateScenarioDef.STAT_KEYS_V4.has("evasion"),
		"RT scenario schema v4 carries the source evasion stat")
	assert_true(CandidateScenarioDef.STAT_KEYS_V5.has("speed"),
		"RT scenario schema v5 carries effective source speed")
	var hit_policy: Dictionary = _catalog["conversion_hypotheses"]["hit_chance"]
	assert_eq(hit_policy.get("status"),
		"owner_selected_and_kernel_supported; checkpoint pins include the separate seed and cursor")
	var ordinary_player_hit := clampi(BattleSim.BASE_HIT_BP
		- int(rival["evasion"]) * BattleSim.EVASION_TO_BP,
		BattleSim.HIT_FLOOR_BP, BattleSim.HIT_CEIL_BP)
	var leiyin_hit := clampi(BattleSim.BASE_HIT_BP + leiyin.accuracy_mod
		- int(rival["evasion"]) * BattleSim.EVASION_TO_BP,
		BattleSim.HIT_FLOOR_BP, BattleSim.HIT_CEIL_BP)
	var rival_hit := clampi(BattleSim.BASE_HIT_BP
		- int(chen_yu["evasion"]) * BattleSim.EVASION_TO_BP,
		BattleSim.HIT_FLOOR_BP, BattleSim.HIT_CEIL_BP)
	assert_eq(ordinary_player_hit, 7800)
	assert_eq(leiyin_hit, 9800)
	assert_eq(rival_hit, 7700)
	var cart_cover := arena.obstacle_use_at({"zone": "qinghe_east", "cell": [3, 2]}, "cover")
	assert_eq(int(cart_cover.get("modifiers", {}).get("evasion_bp", 0)), 800)
	assert_eq(BattleSim._cover_hit_bp(ordinary_player_hit, 800), 7000,
		"the source cart cover lowers the ordinary hit chance by eight percentage points")


func test_b01_rt_hit_chance_uses_separate_checkpointed_actor_rng() -> void:
	var content := _tiled_candidate_runtime_content()
	assert_false(content.is_empty(), "the hit test must use schema-validated candidate content")
	if content.is_empty():
		return
	var first_state_value: Variant = CandidateBattleFactory.begin(content,
		"rt.scenario.b01_qinghe_portal_route", "rt.battle.b01_hit_rng", 71031)
	var second_state_value: Variant = CandidateBattleFactory.begin(content,
		"rt.scenario.b01_qinghe_portal_route", "rt.battle.b01_hit_rng", 71031)
	assert_typeof(first_state_value, TYPE_DICTIONARY)
	assert_typeof(second_state_value, TYPE_DICTIONARY)
	if typeof(first_state_value) != TYPE_DICTIONARY or typeof(second_state_value) != TYPE_DICTIONARY:
		return
	var first_state: Dictionary = first_state_value
	var second_state: Dictionary = second_state_value
	var accuracy_profile: Dictionary = _profiles_by_source()["skill.fist.leiyin_quan"]
	var accuracy_skill_id := String(accuracy_profile["candidate_skill"]["id"])
	var accuracy_skill: RtSkillDef = content["skills"][accuracy_skill_id]
	var first_actor_before: Dictionary = _prepare_b01_contact(first_state,
		int(accuracy_skill.accuracy_mod_bp), "", 0, 10000)
	var second_actor_before: Dictionary = _prepare_b01_contact(second_state,
		int(accuracy_skill.accuracy_mod_bp), "", 0, 10000)
	assert_eq(first_actor_before["hit_rng_seed"], second_actor_before["hit_rng_seed"])
	var expected_stream: RngStream = CandidateRngService.new(
		int(first_actor_before["hit_rng_seed"])).stream("battle")
	var expected_roll := expected_stream.next_int(1, 10000)
	var first_result := CandidateHitRules.resolve_tick(first_state, 8)
	var second_result := CandidateHitRules.resolve_tick(second_state, 8)
	assert_true(first_result.get("ok", false), "the canonical reducer must accept the RNG cursor delta")
	assert_true(second_result.get("ok", false), "same-seed replay must accept the same hit")
	if not first_result.get("ok", false) or not second_result.get("ok", false):
		return
	var first_event: Dictionary = {}
	var second_event: Dictionary = {}
	for event_value in first_result["events"]:
		var event: Dictionary = event_value
		if String(event.get("kind", "")) in ["hit", "miss"]:
			first_event = event
			break
	for event_value in second_result["events"]:
		var event: Dictionary = event_value
		if String(event.get("kind", "")) in ["hit", "miss"]:
			second_event = event
			break
	assert_false(first_event.is_empty(), "each attack contact reports its deterministic outcome")
	assert_eq(first_event, second_event, "same content, seed and action state reproduce the hit event")
	assert_eq(int(first_event.get("hit_chance_bp", -1)), 9800,
		"source Leiyin accuracy and rival evasion reproduce the legacy formula")
	assert_eq(int(first_event.get("roll", -1)), expected_roll)
	assert_eq(String(first_result["state"]["actors"]["world_player"]["hit_rng_cursor"]),
		str(expected_stream.cursor()), "the actor-local hit stream advances exactly once")
	assert_eq(first_result["state"]["actors"]["world_player"]["deck_rng_cursor"],
		first_actor_before["deck_rng_cursor"], "hit rolls do not shift deck draws")
	assert_eq(first_result["state"]["actors"]["world_player"]["effect_rng_cursor"],
		first_actor_before["effect_rng_cursor"], "hit rolls do not shift status effect rolls")
	var checkpoint_result := CandidateSnapshotCodec.capture_checkpoint(first_result["state"])
	assert_true(checkpoint_result.get("ok", false), "the separate hit stream must be checkpointable")
	if checkpoint_result.get("ok", false):
		var checkpoint: Dictionary = checkpoint_result["checkpoint"]
		assert_true(String(checkpoint["pins"]["rng_protocol"]).ends_with("+actor_effects_v1+actor_hit_chance_v1"))
		assert_eq(checkpoint["pins"]["actor_rng_streams"]["world_player"]["hit_chance"], {
			"seed": first_result["state"]["actors"]["world_player"]["hit_rng_seed"],
			"cursor": first_result["state"]["actors"]["world_player"]["hit_rng_cursor"]})
		var restored := CandidateSnapshotCodec.restore_checkpoint(checkpoint, content)
		assert_true(restored.get("ok", false), "restoring must preserve the actor-local hit seed and cursor")
		if restored.get("ok", false):
			assert_eq(restored["state"], first_result["state"])
			var live_continuation: Dictionary = first_result["state"].duplicate(true)
			var resumed_continuation: Dictionary = restored["state"].duplicate(true)
			_prepare_b01_contact(live_continuation,
				int(accuracy_skill.accuracy_mod_bp), "", 0, 10000, 9)
			_prepare_b01_contact(resumed_continuation,
				int(accuracy_skill.accuracy_mod_bp), "", 0, 10000, 9)
			var live_next := CandidateHitRules.resolve_tick(live_continuation, 9)
			var resumed_next := CandidateHitRules.resolve_tick(resumed_continuation, 9)
			assert_true(live_next.get("ok", false), "the live actor must continue after the checkpoint")
			assert_true(resumed_next.get("ok", false), "the restored actor must continue after the checkpoint")
			if live_next.get("ok", false) and resumed_next.get("ok", false):
				assert_eq(resumed_next["events"], live_next["events"],
					"checkpoint restore must preserve the next source hit roll")
				assert_eq(resumed_next["state"], live_next["state"],
					"live and restored continuation must reach the same canonical state")


func test_b01_chill_action_delay_starts_after_an_existing_commitment() -> void:
	var content := _tiled_candidate_runtime_content()
	assert_false(content.is_empty())
	if content.is_empty():
		return
	var state_value: Variant = CandidateBattleFactory.begin(content,
		"rt.scenario.b01_qinghe_portal_route", "rt.battle.b01_chill_delay", 71032)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	# Isolate the chosen chill timing rule from the separately tested accuracy policy.
	state["ruleset"]["hit_chance_policy"] = "none"
	var target: Dictionary = state["actors"]["rival"]
	_prepare_b01_contact(state, 0, "action_delay", 60, 10000)
	target["action_phase"] = "windup"
	target["action_start_tick"] = 0
	target["action_windup_ticks"] = 20
	target["action_active_ticks"] = 1
	target["action_recovery_ticks"] = 7
	state["combat_tick"] = 8
	var result := CandidateHitRules.resolve_tick(state, 8)
	assert_true(result.get("ok", false), "the mapped effect must pass through the reducer")
	if not result.get("ok", false):
		return
	var delayed_target: Dictionary = result["state"]["actors"]["rival"]
	assert_eq(String(delayed_target["action_phase"]), "windup",
		"chill does not interrupt the target's current commitment")
	assert_eq(int(delayed_target["action_delay_until_tick"]), 88,
		"the 60 tick delay begins after the 28 tick commitment ends")
	var target_state: Dictionary = result["state"].duplicate(true)
	target_state["actors"]["rival"]["action_phase"] = "idle"
	target_state["combat_tick"] = 87
	var early_start := CandidateActionRules.start_basic_attack_deltas(target_state,
		"rival", "world_player", "before_delay")
	assert_true(early_start.get("deltas", []).is_empty(),
		"the target cannot begin another foreground action before its delayed window")
	target_state["combat_tick"] = 88
	var ready_start := CandidateActionRules.start_basic_attack_deltas(target_state,
		"rival", "world_player", "after_delay")
	assert_false(ready_start.get("deltas", []).is_empty(),
		"the next foreground action opens when the mapped delay expires")


func test_b01_hit_miss_consumes_hit_rng_without_damage_or_effects() -> void:
	var content := _tiled_candidate_runtime_content()
	assert_false(content.is_empty())
	if content.is_empty():
		return
	var state_value: Variant = CandidateBattleFactory.begin(content,
		"rt.scenario.b01_qinghe_portal_route", "rt.battle.b01_hit_miss", 71033)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	var actor_before := _prepare_b01_contact(state, 0, "action_delay", 60, 10000)
	state["actors"]["rival"]["stats"]["evasion"] = 1000
	var hp_before := int(state["actors"]["rival"]["stats"]["hp"])
	var result := CandidateHitRules.resolve_tick(state, 8)
	assert_true(result.get("ok", false), "a deterministic miss is a valid completed contact")
	if not result.get("ok", false):
		return
	var miss: Dictionary = {}
	for event_value in result["events"]:
		var event: Dictionary = event_value
		if String(event.get("kind", "")) in ["hit", "miss"]:
			miss = event
			break
	assert_eq(miss.get("kind"), "miss")
	assert_eq(int(miss.get("hit_chance_bp", -1)), 500, "the source floor remains in force")
	assert_true(int(miss.get("roll", 0)) > 500, "the selected seed reaches the miss branch")
	assert_eq(int(result["state"]["actors"]["rival"]["stats"]["hp"]), hp_before)
	assert_eq(int(result["state"]["actors"]["rival"]["action_delay_until_tick"]), 0,
		"a miss exits before the mapped skill effect")
	assert_true(result["state"]["hit_ledger"].is_empty(), "a miss is not recorded as a landed hit")
	assert_ne(result["state"]["actors"]["world_player"]["hit_rng_cursor"],
		actor_before["hit_rng_cursor"], "misses still advance the versioned hit stream")


func test_b01_source_chill_changes_legacy_initiative() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SPATIAL_DUEL_PATH))
	assert_not_null(setup)
	if setup == null:
		return
	var arena := BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	if arena == null:
		return
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	assert_true(typeof(assembled) == TYPE_DICTIONARY)
	if typeof(assembled) != TYPE_DICTIONARY:
		return
	var state: Dictionary = assembled["state"]
	var ctx := {"order": assembled["order"], "status_defs": _legacy_libs["statuses"]}
	assert_eq(BattleSim._eff_stat(state, ctx, "player", "speed"), 14)
	assert_eq(BattleSim._eff_stat(state, ctx, "rival", "speed"), 13)
	assert_eq(BattleSim._act_order(state, ctx), ["player", "rival"])
	var chill: StatusDef = _legacy_libs["statuses"]["status.chill"]
	assert_not_null(chill)
	if chill == null:
		return
	assert_eq(chill.stat_mods.get("speed"), -2)
	assert_eq(chill.max_stacks, 3)
	assert_eq(chill.stack_scaling, "linear")
	var chilled_rival_state: Dictionary = state.duplicate(true)
	var chilled_rival: Dictionary = chilled_rival_state["units"]["rival"]
	chilled_rival["statuses"].append("status.chill")
	chilled_rival["status_durations"]["status.chill"] = 2
	chilled_rival["status_stacks"]["status.chill"] = 1
	assert_eq(BattleSim._eff_stat(chilled_rival_state, ctx, "rival", "speed"), 11)
	assert_eq(BattleSim._act_order(chilled_rival_state, ctx), ["player", "rival"],
		"the source chill status modifies effective speed used by initiative ordering")
	var chilled_player_state: Dictionary = state.duplicate(true)
	var chilled_player: Dictionary = chilled_player_state["units"]["player"]
	chilled_player["statuses"].append("status.chill")
	chilled_player["status_durations"]["status.chill"] = 2
	chilled_player["status_stacks"]["status.chill"] = 1
	assert_eq(BattleSim._eff_stat(chilled_player_state, ctx, "player", "speed"), 12)
	assert_eq(BattleSim._act_order(chilled_player_state, ctx), ["rival", "player"],
		"a two-point speed loss can change which actor receives the earlier legacy turn")


func test_b01_source_speed_ratio_scales_candidate_action_cycles_and_checkpoints() -> void:
	var content := _tiled_candidate_runtime_content()
	assert_false(content.is_empty())
	if content.is_empty():
		return
	var ruleset: RtRulesetDef = content["rulesets"].values()[0]
	assert_eq(ruleset.schema_version, 6)
	assert_eq(ruleset.action_speed_policy, "source_ratio_v1")
	assert_eq(ruleset.action_speed_reference, 14)
	var source_scenario: RtScenarioDef = content["scenarios"]["rt.scenario.b01_qinghe_portal_route"]
	assert_eq(int(source_scenario.units[0]["stats"]["speed"]), 14,
		"the reference duel player uses Chen Yu's assembled source speed")
	assert_eq(int(source_scenario.units[1]["stats"]["speed"]), 13,
		"the reference duel rival retains its assembled source speed")
	ruleset.action_speed_policy = "none"
	ruleset.action_speed_reference = 0
	var no_ratio := _start_speed_candidate_action(content, 11, "rt.battle.b01_speed_policy_none")
	assert_false(no_ratio.is_empty())
	if not no_ratio.is_empty():
		assert_eq([no_ratio["actors"]["world_player"]["action_windup_ticks"],
			no_ratio["actors"]["world_player"]["action_active_ticks"],
			no_ratio["actors"]["world_player"]["action_recovery_ticks"]], [14, 2, 17],
			"the explicit none policy keeps the profile's existing timing even when a speed stat is present")
	ruleset.action_speed_policy = "source_ratio_v1"
	ruleset.action_speed_reference = 14

	var speed_14 := _start_speed_candidate_action(content, 14, "rt.battle.b01_speed_14")
	var speed_13 := _start_speed_candidate_action(content, 13, "rt.battle.b01_speed_13")
	var speed_11 := _start_speed_candidate_action(content, 11, "rt.battle.b01_speed_11")
	for state_value in [speed_14, speed_13, speed_11]:
		assert_true(typeof(state_value) == TYPE_DICTIONARY,
			"each source speed must produce a canonical started actor state")
	if speed_14.is_empty() or speed_13.is_empty() or speed_11.is_empty():
		return
	assert_eq([speed_14["actors"]["world_player"]["action_windup_ticks"],
		speed_14["actors"]["world_player"]["action_active_ticks"],
		speed_14["actors"]["world_player"]["action_recovery_ticks"]], [14, 2, 17],
		"the reference speed keeps the authored RT phase lengths")
	assert_eq([speed_13["actors"]["world_player"]["action_windup_ticks"],
		speed_13["actors"]["world_player"]["action_active_ticks"],
		speed_13["actors"]["world_player"]["action_recovery_ticks"]], [16, 2, 18])
	assert_eq([speed_13["actors"]["world_player"]["action_counter_window_start"],
		speed_13["actors"]["world_player"]["action_counter_window_end"]], [10, 16])
	assert_eq([speed_11["actors"]["world_player"]["action_windup_ticks"],
		speed_11["actors"]["world_player"]["action_active_ticks"],
		speed_11["actors"]["world_player"]["action_recovery_ticks"]], [18, 3, 21])
	assert_eq([speed_11["actors"]["world_player"]["action_counter_window_start"],
		speed_11["actors"]["world_player"]["action_counter_window_end"]], [12, 18])
	var basic_13 := _start_speed_candidate_basic_attack(content, 13,
		"rt.battle.b01_speed_basic_13")
	assert_false(basic_13.is_empty())
	if not basic_13.is_empty():
		assert_eq([basic_13["actors"]["world_player"]["action_windup_ticks"],
			basic_13["actors"]["world_player"]["action_active_ticks"],
			basic_13["actors"]["world_player"]["action_recovery_ticks"]], [11, 3, 17],
			"the same ratio scales the fallback basic-attack action profile")
	assert_eq(StateHash.of(speed_13), StateHash.of(
		_start_speed_candidate_action(content, 13, "rt.battle.b01_speed_13")),
		"the selected ratio is deterministic for the same source state, seed and request")
	var checkpoint := CandidateSnapshotCodec.capture_checkpoint(speed_11)
	assert_true(bool(checkpoint.get("ok", false)), String(checkpoint.get("diagnostic", "")))
	if bool(checkpoint.get("ok", false)):
		var restored := CandidateSnapshotCodec.decode_checkpoint(
			CandidateSnapshotCodec.encode_checkpoint(checkpoint["checkpoint"]),
			_speed_candidate_content(content, 11))
		assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
		if bool(restored.get("ok", false)):
			assert_eq(StateHash.of(restored["state"]), StateHash.of(speed_11),
				"the checkpoint retains source speed and the scaled canonical action phases")


func _start_speed_candidate_action(content: Dictionary, source_speed: int,
		battle_id: String) -> Dictionary:
	var case_content := _speed_candidate_content(content, source_speed)
	if case_content.is_empty():
		return {}
	var state := _speed_candidate_contact_state(case_content, battle_id)
	if state.is_empty():
		return {}
	var skill: RtSkillDef = CandidateSkill.from_dict(_speed_candidate_skill_raw(),
		case_content["rulesets"].values()[0])
	assert_not_null(skill, "the fixed phase profile must pass the versioned RT skill schema")
	if skill == null:
		return {}
	var started := CandidateActionRules.start_skill_deltas(state, "world_player", "rival",
		"b01_speed_ratio", skill)
	assert_false(started.get("deltas", []).is_empty(), String(started.get("diagnostic", "")))
	if started.get("deltas", []).is_empty():
		return {}
	var next: Variant = CandidateReducer.apply(state, started["deltas"])
	assert_true(typeof(next) == TYPE_DICTIONARY)
	return next if typeof(next) == TYPE_DICTIONARY else {}


func _start_speed_candidate_basic_attack(content: Dictionary, source_speed: int,
		battle_id: String) -> Dictionary:
	var case_content := _speed_candidate_content(content, source_speed)
	if case_content.is_empty():
		return {}
	var state := _speed_candidate_contact_state(case_content, battle_id)
	if state.is_empty():
		return {}
	var started := CandidateActionRules.start_basic_attack_deltas(state, "world_player", "rival",
		"b01_speed_basic")
	assert_false(started.get("deltas", []).is_empty(), String(started.get("diagnostic", "")))
	if started.get("deltas", []).is_empty():
		return {}
	var next: Variant = CandidateReducer.apply(state, started["deltas"])
	assert_true(typeof(next) == TYPE_DICTIONARY)
	return next if typeof(next) == TYPE_DICTIONARY else {}


func _speed_candidate_contact_state(case_content: Dictionary, battle_id: String) -> Dictionary:
	var scenario: RtScenarioDef = case_content["scenarios"]["rt.scenario.b01_qinghe_portal_route"]
	var state_value: Variant = CandidateBattleFactory.begin(case_content, scenario.id,
		battle_id, 71114)
	assert_true(typeof(state_value) == TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return {}
	var state: Dictionary = state_value
	state["occupancy"].erase("0,2=world_player")
	state["occupancy"].erase("8,2=rival")
	state["occupancy"].append("3,2=world_player")
	state["occupancy"].append("4,2=rival")
	state["actors"]["world_player"]["cell_x"] = 3
	state["actors"]["world_player"]["cell_y"] = 2
	state["actors"]["rival"]["cell_x"] = 4
	state["actors"]["rival"]["cell_y"] = 2
	return state


func _speed_candidate_content(content: Dictionary, source_speed: int) -> Dictionary:
	var base_scenario: RtScenarioDef = content["scenarios"]["rt.scenario.b01_qinghe_portal_route"]
	var scenario_raw := base_scenario.to_dict()
	for unit_value in scenario_raw["units"]:
		var unit: Dictionary = unit_value
		if String(unit["unit_id"]) == "world_player":
			unit["stats"]["speed"] = source_speed
	var scenario: RtScenarioDef = CandidateScenarioDef.from_dict(scenario_raw,
		content["rulesets"], content["decks"])
	assert_not_null(scenario, "schema-v5 source speed must parse under the candidate ruleset")
	if scenario == null:
		return {}
	var case_content: Dictionary = content.duplicate()
	case_content["scenarios"] = {scenario.id: scenario}
	case_content["content_hash"] = StateHash.of({"base": String(content["content_hash"]),
		"scenario": scenario.to_dict()})
	return case_content


func _speed_candidate_skill_raw() -> Dictionary:
	return {"schema_version": 3, "id": "rt.skill.b01_speed_ratio_test",
		"display_name": "Speed Ratio Test", "action_kind": "attack", "qi_cost": 0,
		"startup_ticks": 14, "active_ticks": 2, "recovery_ticks": 17,
		"counter_window": [9, 14], "can_counter": true, "damage": 1, "poise_damage": 0,
		"shape": "single_adjacent", "range_cells": 1, "rarity": "standard", "effects": [],
		"accuracy_mod_bp": 0}


func test_spatial_duel_selectors_and_rt_contact_candidates() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SPATIAL_DUEL_PATH))
	assert_not_null(setup, "the reference Qinghe spatial duel must remain a validated legacy encounter")
	if setup == null:
		return
	var arena := BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	if arena == null:
		return
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	assert_true(typeof(assembled) == TYPE_DICTIONARY)
	if typeof(assembled) != TYPE_DICTIONARY:
		return
	var assembled_state: Dictionary = assembled["state"]
	var player_source: Dictionary = assembled_state["units"]["player"]
	var rival_source: Dictionary = assembled_state["units"]["rival"]
	var source_units: Array = []
	for unit_id_value in assembled["order"]:
		var unit_id := String(unit_id_value)
		var source_unit: Dictionary = assembled_state["units"][unit_id]
		source_units.append({"id": unit_id, "side": source_unit["side"],
			"zone": source_unit["zone"], "cell": source_unit["cell"],
			"hp": source_unit["hp"], "hp_max": source_unit["hp_max"],
			"roles": source_unit.get("roles", [])})
	var source_view := BattleView.create({"actor_id": "player", "units": source_units}, arena)
	assert_not_null(source_view)
	if source_view == null:
		return
	assert_eq(source_view.zone_hops("qinghe_west", "qinghe_east"), 1,
		"the source duel begins across one authored portal hop")
	assert_eq(rival_source.get("roles", []), [],
		"the reference rival has no controller role; preserve that source fact")
	var player_start := {"zone": player_source["zone"], "cell": player_source["cell"]}
	var rival_start := {"zone": rival_source["zone"], "cell": rival_source["cell"]}
	assert_eq(BattleSim._spatial_action_footprint_distance(player_start, rival_start, arena), -1,
		"zone-hop selection sees the rival, but the authored start cells are not one portal contact")
	assert_eq(BattleSim._spatial_action_footprint_distance(
		{"zone": "qinghe_west", "cell": [3, 2]}, {"zone": "qinghe_east", "cell": [0, 2]}, arena), 1,
		"the authored portal endpoints form the cross-zone action contact")
	var tiled_player_start := _tiled_cell(player_source, arena.zone("qinghe_west"))
	var tiled_rival_start := _tiled_cell(rival_source, arena.zone("qinghe_east"))
	assert_eq(tiled_player_start, [0, 2])
	assert_eq(tiled_rival_start, [8, 2])
	var profile_by_source := _profiles_by_source()
	for loadout_id in [GENERAL_BUILD, CONTROL_BUILD]:
		var loadout: LoadoutDef = _legacy_libs["loadouts"][loadout_id]
		var candidate_deck := _deck_candidate_for(loadout_id)
		assert_false(candidate_deck.is_empty(), "each real build needs its own candidate deck")
		var cards: Array = candidate_deck.get("cards", [])
		for slot_value in loadout.slots:
			var slot: Dictionary = slot_value
			var skill_id := String(slot["skill_id"])
			var target_rule := String(slot["target_rule"])
			var source_skill: SkillDef = _legacy_libs["skills"][skill_id]
			var source_targets: Array = TargetRules.select(source_view, "player", target_rule, source_skill)
			var expected_source_targets: Array = [] if target_rule == "priority_controller" else ["rival"]
			assert_eq(source_targets, expected_source_targets,
				"source selector result for %s / %s must be measured from the loaded duel" % [loadout_id, skill_id])
			var profile: Dictionary = profile_by_source[skill_id]
			var candidate_skill: Dictionary = _normalize_json_numbers(profile["candidate_skill"])
			var candidate_skill_id := String(candidate_skill["id"])
			var candidate_card := _candidate_card_for_skill(cards, candidate_skill_id)
			assert_false(candidate_card.is_empty(), "every source slot needs its candidate card instance")
			var target_only_skill := candidate_skill.duplicate(true)
			target_only_skill["effects"] = []
			var source_range := source_skill.attack_range
			assert_eq(int(candidate_skill["range_cells"]), source_range,
				"the selected RT policy copies source range as a board-cell distance")
			assert_false(BattleSim._spatial_targets_in_range(assembled_state, {"arena": arena},
				"player", ["rival"], source_range),
				"the source selector's zone-hop reach does not make the duel start cells attack contact")
			var portal_contact_state: Dictionary = assembled_state.duplicate(true)
			portal_contact_state["units"]["player"]["cell"] = [3, 2]
			portal_contact_state["units"]["rival"]["cell"] = [0, 2]
			assert_true(BattleSim._spatial_targets_in_range(portal_contact_state,
				{"arena": arena}, "player", ["rival"], source_range),
				"authored portal endpoints are one action-footprint cell apart")
			var range_probe_roles: Array = ["controller"] \
				if String(candidate_card.get("target_policy", "")) == "priority_controller" else []
			for distance in range(1, source_range + 1):
				var same_zone_state: Dictionary = assembled_state.duplicate(true)
				same_zone_state["units"]["player"]["zone"] = "qinghe_west"
				same_zone_state["units"]["rival"]["zone"] = "qinghe_west"
				same_zone_state["units"]["player"]["cell"] = [0, 2]
				same_zone_state["units"]["rival"]["cell"] = [distance, 2]
				assert_true(BattleSim._spatial_targets_in_range(same_zone_state, {"arena": arena},
					"player", ["rival"], source_range),
					"legacy same-zone Manhattan footprint accepts distance %d for %s" % [distance, skill_id])
				var range_observation := _spatial_duel_contact_observation(candidate_card,
					target_only_skill, range_probe_roles, int(rival_source["hp"]),
					[0, 2], [distance, 2])
				var range_choice: Dictionary = PolicyRules._choose_action(
					range_observation, "world_player", "auto")
				assert_eq(range_choice.get("kind"), "play_prepared",
					"candidate cell range accepts distance %d for %s" % [distance, skill_id])
			var outside_distance := source_range + 1
			var outside_state: Dictionary = assembled_state.duplicate(true)
			outside_state["units"]["player"]["zone"] = "qinghe_west"
			outside_state["units"]["rival"]["zone"] = "qinghe_west"
			outside_state["units"]["player"]["cell"] = [0, 2]
			outside_state["units"]["rival"]["cell"] = [outside_distance, 2]
			assert_false(BattleSim._spatial_targets_in_range(outside_state, {"arena": arena},
				"player", ["rival"], source_range),
				"legacy same-zone Manhattan footprint rejects the cell beyond %s range" % skill_id)
			var outside_observation := _spatial_duel_contact_observation(candidate_card,
				target_only_skill, range_probe_roles, int(rival_source["hp"]),
				[0, 2], [outside_distance, 2])
			var outside_choice: Dictionary = PolicyRules._choose_action(
				outside_observation, "world_player", "auto")
			assert_ne(outside_choice.get("kind"), "play_prepared",
				"candidate cell range rejects the cell beyond %s range" % skill_id)
			var approach_cell: Array = tiled_player_start.duplicate()
			for expected_x in range(int(tiled_player_start[0]) + 1, 8):
				var approach_observation := _spatial_duel_contact_observation(candidate_card,
					target_only_skill, rival_source.get("roles", []), int(rival_source["hp"]),
					approach_cell, tiled_rival_start)
				var approach_choice: Dictionary = PolicyRules._choose_action(
					approach_observation, "world_player", "auto")
				assert_eq(approach_choice.get("kind"), "move",
					"the tiled candidate route must approach through its open portal row")
				assert_eq(approach_choice.get("x"), expected_x)
				assert_eq(approach_choice.get("y"), 2)
				approach_cell = [expected_x, 2]
			var observation := _spatial_duel_contact_observation(candidate_card,
				target_only_skill, rival_source.get("roles", []), int(rival_source["hp"]))
			var choice: Dictionary = PolicyRules._choose_action(observation, "world_player", "auto")
			if target_rule == "priority_controller":
				assert_eq(choice.get("kind"), "basic_attack",
				"an absent source controller role must skip %s / %s" % [loadout_id, skill_id])
				assert_ne(choice.get("card_instance_id", ""), String(candidate_card["instance_id"]))
			else:
				assert_eq(choice.get("kind"), "play_prepared",
					"candidate %s / %s must remain playable in the hypothetical adjacent contact state" % [loadout_id, skill_id])
				assert_eq(choice.get("target_id"), "rival",
					"with candidate actors one cardinal cell apart, the source-selected unique target remains reachable")
				if candidate_card.has("target_policy"):
					assert_eq(choice.get("card_instance_id", ""), String(candidate_card["instance_id"]),
						"selector candidates retain the selected real card instance")


func test_b01_range_candidate_on_authored_teahouse_topology() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(TEAHOUSE_ENCOUNTER_PATH))
	assert_not_null(setup, "the teahouse assault must remain a validated source encounter")
	if setup == null:
		return
	assert_eq(setup.topology_id, "topology.arena.qinghe_east_teahouse_floor_1")
	var arena: TacticalMapSpec = BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	if arena == null:
		return
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	assert_true(typeof(assembled) == TYPE_DICTIONARY)
	if typeof(assembled) != TYPE_DICTIONARY:
		return
	var source_state: Dictionary = assembled["state"]
	var player: Dictionary = source_state["units"]["player"]
	var opponent: Dictionary = source_state["units"]["a_he"]
	assert_eq([player["zone"], player["cell"]], ["teahouse_west", {"x": 0, "y": 2}])
	assert_eq([opponent["zone"], opponent["cell"]], ["teahouse_east", {"x": 4, "y": 2}])
	assert_false(arena.positions_adjacent(
		{"zone": "teahouse_west", "cell": [0, 2]},
		{"zone": "teahouse_east", "cell": [4, 2]}),
		"the second topology's authored starts are not portal contact")
	assert_true(arena.positions_adjacent(
		{"zone": "teahouse_west", "cell": [4, 2]},
		{"zone": "teahouse_east", "cell": [0, 2]}))
	assert_eq(BattleSim._spatial_action_footprint_distance(
		{"zone": "teahouse_west", "cell": [4, 2]},
		{"zone": "teahouse_east", "cell": [0, 2]}, arena), 1,
		"the second topology uses its own authored portal endpoints")

	var board := {"width": 10, "height": 5,
		"terrain": ["....#.....", "....#.....", "..........", "....#.....", "....#....."]}
	var profile_by_source := _profiles_by_source()
	for loadout_id in [GENERAL_BUILD, CONTROL_BUILD]:
		var loadout: LoadoutDef = _legacy_libs["loadouts"][loadout_id]
		var candidate_deck: Dictionary = _deck_candidate_for(loadout_id)
		var cards: Array = candidate_deck.get("cards", [])
		for slot_value in loadout.slots:
			var slot: Dictionary = slot_value
			var skill_id := String(slot["skill_id"])
			var source_skill: SkillDef = _legacy_libs["skills"][skill_id]
			var candidate_skill: Dictionary = _normalize_json_numbers(
				profile_by_source[skill_id]["candidate_skill"])
			var candidate_card: Dictionary = _candidate_card_for_skill(cards,
				String(candidate_skill["id"]))
			assert_false(candidate_card.is_empty())
			assert_eq(int(candidate_skill["range_cells"]), source_skill.attack_range)
			var source_range := source_skill.attack_range
			var target_only_skill := candidate_skill.duplicate(true)
			target_only_skill["effects"] = []
			var roles: Array = ["controller"] if String(candidate_card.get("target_policy", "")) == "priority_controller" else []
			assert_false(BattleSim._spatial_targets_in_range(source_state, {"arena": arena},
				"player", ["a_he"], source_range),
				"zone adjacency at the authored encounter starts does not imply action contact")
			var start_observation := _spatial_duel_contact_observation(candidate_card,
				target_only_skill, roles, int(opponent["hp"]), [0, 2], [9, 2], board)
			assert_ne(PolicyRules._choose_action(start_observation, "world_player", "auto").get("kind"),
				"play_prepared", "the cell-range candidate also rejects the distant encounter starts")
			var same_zone_base: Dictionary = source_state.duplicate(true)
			same_zone_base["units"]["player"]["zone"] = "teahouse_west"
			same_zone_base["units"]["a_he"]["zone"] = "teahouse_west"
			same_zone_base["units"]["player"]["cell"] = [0, 2]
			for distance in range(1, source_range + 1):
				var source_probe: Dictionary = same_zone_base.duplicate(true)
				source_probe["units"]["a_he"]["cell"] = [distance, 2]
				assert_true(BattleSim._spatial_targets_in_range(source_probe, {"arena": arena},
					"player", ["a_he"], source_range),
					"source Manhattan range %d accepts distance %d in the 5x5 teahouse zone" % [source_range, distance])
				var observation := _spatial_duel_contact_observation(candidate_card,
					target_only_skill, roles, int(opponent["hp"]), [0, 2], [distance, 2], board)
				var choice: Dictionary = PolicyRules._choose_action(observation, "world_player", "auto")
				assert_eq(choice.get("kind"), "play_prepared",
					"the cell-range candidate accepts source distance %d on the second map" % distance)
			var beyond := source_range + 1
			var outside: Dictionary = same_zone_base.duplicate(true)
			outside["units"]["a_he"]["cell"] = [beyond, 2]
			assert_false(BattleSim._spatial_targets_in_range(outside, {"arena": arena},
				"player", ["a_he"], source_range))
			var outside_observation := _spatial_duel_contact_observation(candidate_card,
				target_only_skill, roles, int(opponent["hp"]), [0, 2], [beyond, 2], board)
			assert_ne(PolicyRules._choose_action(outside_observation, "world_player", "auto").get("kind"),
				"play_prepared", "both source and candidate reject the next cell past the copied range")

			var portal_contact: Dictionary = source_state.duplicate(true)
			portal_contact["units"]["player"]["cell"] = [4, 2]
			portal_contact["units"]["a_he"]["cell"] = [0, 2]
			assert_true(BattleSim._spatial_targets_in_range(portal_contact, {"arena": arena},
				"player", ["a_he"], source_range))
			var portal_observation := _spatial_duel_contact_observation(candidate_card,
				target_only_skill, roles, int(opponent["hp"]), [4, 2], [5, 2], board)
			assert_eq(PolicyRules._choose_action(portal_observation, "world_player", "auto").get("kind"),
				"play_prepared", "source and candidate both admit the second topology's one-cell portal contact")


func test_source_range_on_narrow_alley_rejects_two_zone_hop() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(DUEL_RIVAL_ENCOUNTER_PATH))
	assert_not_null(setup, "the source duel rival encounter must remain validated")
	if setup == null:
		return
	assert_eq(setup.topology_id, "topology.arena.narrow_alley")
	var arena: TacticalMapSpec = BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	if arena == null:
		return
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	assert_true(typeof(assembled) == TYPE_DICTIONARY)
	if typeof(assembled) != TYPE_DICTIONARY:
		return
	var source_state: Dictionary = assembled["state"]
	var player: Dictionary = source_state["units"]["player"]
	var rival: Dictionary = source_state["units"]["rival"]
	assert_eq(String(player["zone"]), "exit_far")
	assert_eq(String(rival["zone"]), "alley_entrance")
	assert_eq(arena.schema_version, 1,
		"this third topology predates authored cell-level portal endpoints")
	assert_eq(arena.contact_edges.size(), 2,
		"the encounter declares a two-edge exit-to-rival zone graph")
	var general_loadout: LoadoutDef = _legacy_libs["loadouts"][GENERAL_BUILD]
	assert_eq(String(setup.units[0].get("loadout_id", "")), GENERAL_BUILD)
	var source_player_position := BattleSim._unit_position(player)
	var source_rival_position := BattleSim._unit_position(rival)
	assert_eq(BattleSim._spatial_action_footprint_distance(
		source_player_position, source_rival_position, arena), -1,
		"the source footprint rule does not accumulate two zone edges")
	for slot_value in general_loadout.slots:
		var slot: Dictionary = slot_value
		var skill: SkillDef = _legacy_libs["skills"][String(slot["skill_id"])]
		assert_false(BattleSim._spatial_targets_in_range(source_state, {"arena": arena},
			"player", ["rival"], skill.attack_range),
			"source action reach rejects the encounter's two-edge zone separation for %s" % skill.id)
	var declared_edge_contact: Dictionary = source_state.duplicate(true)
	declared_edge_contact["units"]["player"]["zone"] = "player_stand"
	var direct_edge_declared := false
	for edge_value in arena.contact_edges:
		var edge: Dictionary = edge_value
		if edge.get("a") == "alley_entrance" and edge.get("b") == "player_stand" \
				or edge.get("a") == "player_stand" and edge.get("b") == "alley_entrance":
			direct_edge_declared = true
	assert_true(direct_edge_declared)
	var player_stand_position: Dictionary = BattleSim._unit_position(declared_edge_contact["units"]["player"])
	var alley_rival_position: Dictionary = BattleSim._unit_position(rival)
	assert_false(arena.positions_adjacent(player_stand_position, alley_rival_position),
		"a v1 zone contact edge without portal cells does not prove cell adjacency")
	assert_eq(BattleSim._spatial_action_footprint_distance(
		player_stand_position, alley_rival_position, arena), -1,
		"cross-zone reach needs an authored portal endpoint even for one direct zone edge")
	for slot_value in general_loadout.slots:
		var slot: Dictionary = slot_value
		var skill: SkillDef = _legacy_libs["skills"][String(slot["skill_id"])]
		assert_false(BattleSim._spatial_targets_in_range(declared_edge_contact, {"arena": arena},
			"player", ["rival"], skill.attack_range),
			"a copied range cannot replace missing portal endpoints for %s" % skill.id)


func test_narrow_alley_range_three_is_owner_selected_rt_cell_policy() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(DUEL_RIVAL_ENCOUNTER_PATH))
	assert_not_null(setup)
	if setup == null:
		return
	var arena: TacticalMapSpec = BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	if arena == null:
		return
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	assert_true(typeof(assembled) == TYPE_DICTIONARY)
	if typeof(assembled) != TYPE_DICTIONARY:
		return
	var source_state: Dictionary = assembled["state"]
	var source_player: Dictionary = source_state["units"]["player"]
	var source_rival: Dictionary = source_state["units"]["rival"]
	assert_eq(String(source_player["zone"]), "exit_far")
	assert_eq(String(source_rival["zone"]), "alley_entrance")
	var source_skill: SkillDef = _legacy_libs["skills"]["skill.hidden_weapon.liuye_feidao"]
	assert_eq(source_skill.attack_range, 3)
	assert_false(BattleSim._spatial_targets_in_range(source_state, {"arena": arena},
		"player", ["rival"], source_skill.attack_range),
		"the source two-zone-hop starting position rejects the range-3 hidden weapon")

	var profile: Dictionary = _profiles_by_source()[source_skill.id]
	var candidate_skill: Dictionary = _normalize_json_numbers(profile["candidate_skill"])
	assert_eq(String(candidate_skill["shape"]), "line_projectile")
	assert_eq(int(candidate_skill["range_cells"]), 3)
	var candidate_card := _candidate_card_for_skill(
		_deck_candidate_for(GENERAL_BUILD).get("cards", []), String(candidate_skill["id"]))
	assert_false(candidate_card.is_empty())
	if candidate_card.is_empty():
		return
	var route_content := _tiled_candidate_runtime_content()
	assert_false(route_content.is_empty())
	if route_content.is_empty():
		return
	for candidate_path in [TOPOLOGY_CANDIDATE_PATH, TOPOLOGY_CANDIDATE_B_PATH]:
		var file := FileAccess.open(candidate_path, FileAccess.READ)
		assert_not_null(file, "each blocked topology candidate must remain available for audit")
		if file == null:
			continue
		var parsed := JSON.new()
		assert_eq(parsed.parse(file.get_as_text()), OK, parsed.get_error_message())
		assert_true(typeof(parsed.data) == TYPE_DICTIONARY)
		if typeof(parsed.data) != TYPE_DICTIONARY:
			continue
		var candidate: Dictionary = _normalize_json_numbers(parsed.data)
		var accepted_policies: Dictionary = candidate.get("accepted_policies", {})
		assert_eq(accepted_policies.get("range"), "owner_selected_rt_cell_range_v1",
			"both seams must pin the owner's selected realtime range rule")
		assert_true(String(accepted_policies.get("evidence", "")).contains(
			"intentionally reaches the two-cell opening"))
		assert_false(JSON.stringify(candidate.get("blockers", []))
			.contains("range-3 liuye_feidao"),
			"the selected cell-range policy must not remain a topology blocker")
		var participants: Array = candidate["participants"]
		var player_cell: Array = participants[0]["rt_cell"]
		var rival_cell: Array = participants[1]["rt_cell"]
		var cell_distance := absi(int(player_cell[0]) - int(rival_cell[0])) \
			+ absi(int(player_cell[1]) - int(rival_cell[1]))
		assert_eq(cell_distance, 2, "the two topology projections retain two-cell start separation")
		assert_true(cell_distance <= int(candidate_skill["range_cells"]),
			"candidate cell range makes the test-local line attack geometrically reachable at start")
		var projection: Dictionary = candidate["projection"]
		var ruleset: RtRulesetDef = route_content["rulesets"].values()[0]
		var scenario_id := "rt.scenario.b01_range_policy_%s" % String(candidate["candidate_id"]).get_slice("_", -1)
		var scenario_raw := {"schema_version": 5, "id": scenario_id, "ruleset_id": ruleset.id,
			"width": int(projection["width"]), "height": int(projection["height"]),
			"objective": setup.objective, "terrain": projection["terrain"],
			"tile_metadata": {"traversal_costs": [], "cover_cells": []},
			"units": [], "reinforcements": []}
		for participant_value in participants:
			var participant: Dictionary = participant_value
			var source_unit: Dictionary = source_state["units"][String(participant["source_unit_id"])]
			var actor_raw := {"unit_id": participant["rt_unit_id"], "side": participant["side"],
				"cell": participant["rt_cell"], "deck_id": participant["candidate_deck_id"],
				"control_mode": "manual", "stats": _route_candidate_stats(source_unit)}
			if String(participant["side"]) == "enemy":
				actor_raw["passive_reaction"] = _opponent_candidate_for(RIVAL_BUILD)["candidate_passive_reaction"]
			(scenario_raw["units"] as Array).append(actor_raw)
		var scenario: RtScenarioDef = CandidateScenarioDef.from_dict(scenario_raw,
			route_content["rulesets"], route_content["decks"])
		assert_not_null(scenario, "range audit scenario must satisfy the current candidate RT schema")
		if scenario == null:
			continue
		var content_for_scenario := route_content.duplicate()
		content_for_scenario["scenarios"] = {scenario.id: scenario}
		var state_value: Variant = CandidateBattleFactory.begin(content_for_scenario,
			scenario.id, "rt.battle.b01_range_policy_%s" % str(candidate["candidate_id"]), 71102)
		assert_typeof(state_value, TYPE_DICTIONARY)
		if typeof(state_value) != TYPE_DICTIONARY:
			continue
		var state: Dictionary = state_value
		var hp_before := int(state["actors"]["rival"]["stats"]["hp"])
		var rt_skill: RtSkillDef = route_content["skills"][String(candidate_skill["id"])]
		var start: Dictionary = CandidateActionRules.start_skill_deltas(state,
			"world_player", "rival", "b01_range_start", rt_skill)
		assert_false(start.get("deltas", []).is_empty(),
			"the candidate RT kernel accepts the range-3 line attack from its two-cell start")
		if start.get("deltas", []).is_empty():
			continue
		var started_state: Variant = CandidateReducer.apply(state, start["deltas"])
		assert_typeof(started_state, TYPE_DICTIONARY)
		if typeof(started_state) != TYPE_DICTIONARY:
			continue
		assert_eq(started_state["actors"]["world_player"]["action_phase"], "windup")
		assert_eq(started_state["actors"]["world_player"]["action_target_id"], "rival")
		assert_eq(started_state["actors"]["rival"]["stats"]["hp"], hp_before,
			"the audit stops at action start without simulating a hit")


func test_narrow_alley_projection_a_preserves_source_footprints_and_runs_as_candidate() -> void:
	var candidate_file := FileAccess.open(TOPOLOGY_CANDIDATE_PATH, FileAccess.READ)
	assert_not_null(candidate_file, "the narrow-alley topology experiment must remain outside runtime content")
	if candidate_file == null:
		return
	var candidate_json := JSON.new()
	assert_eq(candidate_json.parse(candidate_file.get_as_text()), OK, candidate_json.get_error_message())
	assert_true(typeof(candidate_json.data) == TYPE_DICTIONARY)
	if typeof(candidate_json.data) != TYPE_DICTIONARY:
		return
	var candidate: Dictionary = _normalize_json_numbers(candidate_json.data)
	assert_eq(candidate.get("status"), "experiment_candidate_only")
	assert_true(bool(candidate.get("not_runtime_content", false)))
	assert_false((candidate.get("blockers", []) as Array).is_empty())

	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(DUEL_RIVAL_ENCOUNTER_PATH))
	assert_not_null(setup, "the source duel-rival encounter must remain validated")
	if setup == null:
		return
	var arena: TacticalMapSpec = BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	if arena == null:
		return
	assert_eq(String(candidate["source"].get("topology_id", "")), arena.id)
	assert_eq(String(candidate["source"].get("encounter_id", "")), setup.id)
	assert_eq(arena.schema_version, 1)
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	assert_true(typeof(assembled) == TYPE_DICTIONARY)
	if typeof(assembled) != TYPE_DICTIONARY:
		return
	var source_units: Dictionary = assembled["state"]["units"]
	var projection: Dictionary = candidate["projection"]
	var rows: Array = projection["terrain"]
	var width := int(projection["width"])
	var height := int(projection["height"])
	assert_eq(width, 3)
	assert_eq(height, 3)
	assert_eq(rows, ["#..", "E..", "#.."])

	var projected_cells_by_zone: Dictionary = {}
	var projected_owner_by_cell: Dictionary = {}
	for rectangle_value in projection.get("source_zone_rectangles", []):
		var rectangle: Dictionary = rectangle_value
		var zone_id := String(rectangle.get("zone_id", ""))
		var source_zone := arena.zone(zone_id)
		assert_false(source_zone.is_empty(), "every projection rectangle must name a source zone")
		if source_zone.is_empty():
			continue
		assert_eq(int(rectangle.get("width", -1)), int(source_zone.get("width", -2)))
		assert_eq(int(rectangle.get("height", -1)), int(source_zone.get("height", -2)))
		var origin: Array = rectangle.get("origin", [])
		assert_eq(origin.size(), 2)
		if origin.size() != 2:
			continue
		var cells: Array = []
		for y in int(rectangle["height"]):
			for x in int(rectangle["width"]):
				var cell := [int(origin[0]) + x, int(origin[1]) + y]
				var key := CandidateGridRules.cell_key(cell)
				assert_false(projected_owner_by_cell.has(key), "projected source zones may not overlap")
				projected_owner_by_cell[key] = zone_id
				cells.append(cell)
		projected_cells_by_zone[zone_id] = cells

	for y in height:
		for x in width:
			var key := CandidateGridRules.cell_key([x, y])
			var expected_tile := "#"
			if projected_owner_by_cell.has(key):
				var zone_id := String(projected_owner_by_cell[key])
				expected_tile = "E" if zone_id == arena.exit_zone else "."
			assert_eq(String(rows[y]).substr(x, 1), expected_tile,
				"terrain must preserve non-overlapping source zones and mark the authored exit zone")

	var measured_contact_counts: Dictionary = {}
	for edge_value in arena.contact_edges:
		var edge: Dictionary = edge_value
		var zone_a := String(edge["a"])
		var zone_b := String(edge["b"])
		var contact_count := 0
		for cell_a_value in projected_cells_by_zone.get(zone_a, []):
			var cell_a: Array = cell_a_value
			for cell_b_value in projected_cells_by_zone.get(zone_b, []):
				var cell_b: Array = cell_b_value
				if absi(int(cell_a[0]) - int(cell_b[0])) + absi(int(cell_a[1]) - int(cell_b[1])) == 1:
					contact_count += 1
					assert_true(CandidateGridRules.is_cardinal_neighbor(cell_a, cell_b))
		var edge_key := _projection_zone_edge_key(zone_a, zone_b)
		measured_contact_counts[edge_key] = contact_count
		assert_gt(contact_count, 0, "each source contact edge must stay traversable in the projected map")
	assert_eq(measured_contact_counts, projection["expected_shared_cell_contacts"],
		"candidate A exposes all contacts implied by the v1 zone adjacency")

	var board := {"width": width, "height": height, "terrain": rows}
	for participant_value in candidate.get("participants", []):
		var participant: Dictionary = participant_value
		var source_unit: Dictionary = source_units[String(participant["source_unit_id"])]
		assert_eq(String(source_unit["zone"]), String(participant["source_zone"]))
		var source_cell: Dictionary = source_unit["cell"]
		assert_eq([int(source_cell["x"]), int(source_cell["y"])], participant["source_cell"])
		var zone_rectangle: Dictionary = {}
		for rectangle_value in projection["source_zone_rectangles"]:
			var rectangle: Dictionary = rectangle_value
			if String(rectangle.get("zone_id", "")) == String(participant["source_zone"]):
				zone_rectangle = rectangle
				break
		var expected_cell := [int(zone_rectangle["origin"][0]) + int(source_cell["x"]),
				int(zone_rectangle["origin"][1]) + int(source_cell["y"])]
		assert_eq(participant["rt_cell"], expected_cell,
			"RT starts must be derived from the real source zone and local cell")
	var player_cell: Array = candidate["participants"][0]["rt_cell"]
	var rival_cell: Array = candidate["participants"][1]["rt_cell"]
	var projected_path := CandidateGridRules.best_path(board, player_cell, [rival_cell])
	assert_eq(int(projected_path.get("steps", -1)),
		int(candidate["source"]["participant_distance_zone_hops"]),
		"the candidate start separation must preserve the source graph's two-edge distance")

	# Validate this candidate against the live RT schemas and reducer movement while keeping it
	# out of the production directory and the closed runtime bundle.
	var route_content := _tiled_candidate_runtime_content()
	assert_false(route_content.is_empty())
	if route_content.is_empty():
		return
	var rival_candidate := _opponent_candidate_for(RIVAL_BUILD)
	var route_ruleset: RtRulesetDef = route_content["rulesets"].values()[0]
	var scenario_raw := {"schema_version": 5,
		"id": "rt.scenario.b01_narrow_alley_projection_a",
		"ruleset_id": route_ruleset.id, "width": width, "height": height,
		"objective": setup.objective, "terrain": rows,
		"tile_metadata": {"traversal_costs": [], "cover_cells": []},
		"units": [], "reinforcements": []}
	for participant_value in candidate["participants"]:
		var participant: Dictionary = participant_value
		var source_unit: Dictionary = source_units[String(participant["source_unit_id"])]
		var actor_raw := {"unit_id": participant["rt_unit_id"], "side": participant["side"],
			"cell": participant["rt_cell"], "deck_id": participant["candidate_deck_id"],
			"control_mode": "manual", "stats": _route_candidate_stats(source_unit)}
		if String(participant["side"]) == "enemy":
			actor_raw["passive_reaction"] = rival_candidate["candidate_passive_reaction"]
		(scenario_raw["units"] as Array).append(actor_raw)
	var scenario: RtScenarioDef = CandidateScenarioDef.from_dict(scenario_raw,
		route_content["rulesets"], route_content["decks"])
	assert_not_null(scenario, "the narrow-alley projection must satisfy the current RT scenario contract")
	if scenario == null:
		return
	var candidate_content := route_content.duplicate()
	candidate_content["scenarios"] = {scenario.id: scenario}
	var state_value: Variant = CandidateBattleFactory.begin(candidate_content, scenario.id,
		"rt.battle.b01_narrow_alley_projection_a", 71002)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	assert_eq(state.get("escape_cells", []), [[0, 1]],
		"the source exit_zone maps to a candidate RT escape cell")
	var draft_commands: Array[Dictionary] = []
	for actor_id in ["world_player", "rival"]:
		var actor: Dictionary = state["actors"][actor_id]
		var offer: Array = actor["deck_state"]["candidates"]
		assert_false(offer.is_empty(), "%s receives a real candidate opening offer" % actor_id)
		if offer.is_empty():
			return
		draft_commands.append(_candidate_command(state, actor_id, "draft_commit",
			{"card_instance_ids": [String(offer[0])]}, "session"))
	var draft_result: Dictionary = CandidateBattleStep.step(state, draft_commands)
	assert_true(draft_result.get("ok", false), "both actors must finish the opening draft before moving")
	if not draft_result.get("ok", false):
		return
	var moved_state := _move_candidate_actor(draft_result["state"], "world_player", [1, 1])
	assert_false(moved_state.is_empty())
	if moved_state.is_empty():
		return
	var moved_player: Dictionary = moved_state["actors"]["world_player"]
	var live_rival: Dictionary = moved_state["actors"]["rival"]
	assert_true(CandidateGridRules.is_cardinal_neighbor(
		[moved_player["cell_x"], moved_player["cell_y"]],
		[live_rival["cell_x"], live_rival["cell_y"]]),
		"reducer-owned movement reaches contact through the projected exit-to-stand seam")


func _projection_zone_edge_key(zone_a: String, zone_b: String) -> String:
	return "%s|%s" % ([zone_a, zone_b] if zone_a < zone_b else [zone_b, zone_a])


func test_narrow_alley_projection_b_keeps_a_single_center_seam_as_candidate() -> void:
	var candidate_file := FileAccess.open(TOPOLOGY_CANDIDATE_B_PATH, FileAccess.READ)
	assert_not_null(candidate_file, "the alternate narrow-alley projection must stay outside runtime content")
	if candidate_file == null:
		return
	var candidate_json := JSON.new()
	assert_eq(candidate_json.parse(candidate_file.get_as_text()), OK, candidate_json.get_error_message())
	assert_true(typeof(candidate_json.data) == TYPE_DICTIONARY)
	if typeof(candidate_json.data) != TYPE_DICTIONARY:
		return
	var candidate: Dictionary = _normalize_json_numbers(candidate_json.data)
	assert_eq(candidate.get("status"), "experiment_candidate_only")
	assert_true(bool(candidate.get("not_runtime_content", false)))
	assert_false((candidate.get("blockers", []) as Array).is_empty())

	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(DUEL_RIVAL_ENCOUNTER_PATH))
	assert_not_null(setup)
	if setup == null:
		return
	var arena: TacticalMapSpec = BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena)
	if arena == null:
		return
	assert_eq(arena.schema_version, 1)
	assert_eq(String(candidate["source"].get("topology_id", "")), arena.id)
	assert_eq(String(candidate["source"].get("encounter_id", "")), setup.id)
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	assert_typeof(assembled, TYPE_DICTIONARY)
	if typeof(assembled) != TYPE_DICTIONARY:
		return
	var source_units: Dictionary = assembled["state"]["units"]
	var projection: Dictionary = candidate["projection"]
	var rows: Array = projection["terrain"]
	assert_eq(int(projection["width"]), 3)
	assert_eq(int(projection["height"]), 3)
	assert_eq(rows, ["##.", "E..", "##."])
	assert_eq(projection.get("blocked_cells", []), [[1, 0], [1, 2]],
		"the one-cell throat is an explicit wall-layout assumption inside player_stand")

	var projected_cells_by_zone: Dictionary = {}
	var projected_owner_by_cell: Dictionary = {}
	for rectangle_value in projection.get("source_zone_rectangles", []):
		var rectangle: Dictionary = rectangle_value
		var zone_id := String(rectangle.get("zone_id", ""))
		var source_zone := arena.zone(zone_id)
		assert_false(source_zone.is_empty(), "every projection rectangle must name a source zone")
		if source_zone.is_empty():
			continue
		assert_eq(int(rectangle.get("width", -1)), int(source_zone.get("width", -2)))
		assert_eq(int(rectangle.get("height", -1)), int(source_zone.get("height", -2)))
		var origin: Array = rectangle.get("origin", [])
		assert_eq(origin.size(), 2)
		if origin.size() != 2:
			continue
		var cells: Array = []
		for y in int(rectangle["height"]):
			for x in int(rectangle["width"]):
				var cell := [int(origin[0]) + x, int(origin[1]) + y]
				var key := CandidateGridRules.cell_key(cell)
				assert_false(projected_owner_by_cell.has(key), "projected source zones may not overlap")
				projected_owner_by_cell[key] = zone_id
				cells.append(cell)
		projected_cells_by_zone[zone_id] = cells

	var board := {"width": 3, "height": 3, "terrain": rows}
	for y in 3:
		for x in 3:
			var cell := [x, y]
			var key := CandidateGridRules.cell_key(cell)
			var expected_tile := "#"
			if projected_owner_by_cell.has(key):
				expected_tile = "E" if String(projected_owner_by_cell[key]) == arena.exit_zone else "."
			if (projection.get("blocked_cells", []) as Array).has(cell):
				expected_tile = "#"
			assert_eq(String(rows[y]).substr(x, 1), expected_tile,
				"only the two declared player-stand edge cells may narrow this candidate seam")
	assert_true(CandidateGridRules.is_walkable(board, [1, 1]))
	assert_false(CandidateGridRules.is_walkable(board, [1, 0]))
	assert_false(CandidateGridRules.is_walkable(board, [1, 2]))

	var measured_contact_counts: Dictionary = {}
	for edge_value in arena.contact_edges:
		var edge: Dictionary = edge_value
		var zone_a := String(edge["a"])
		var zone_b := String(edge["b"])
		var contact_count := 0
		for cell_a_value in projected_cells_by_zone.get(zone_a, []):
			var cell_a: Array = cell_a_value
			if not CandidateGridRules.is_walkable(board, cell_a):
				continue
			for cell_b_value in projected_cells_by_zone.get(zone_b, []):
				var cell_b: Array = cell_b_value
				if CandidateGridRules.is_walkable(board, cell_b) and CandidateGridRules.is_cardinal_neighbor(cell_a, cell_b):
					contact_count += 1
		measured_contact_counts[_projection_zone_edge_key(zone_a, zone_b)] = contact_count
	assert_eq(measured_contact_counts, projection["expected_shared_cell_contacts"],
		"the wall-cell candidate reduces the stand/alley seam to one traversable contact")

	var participants: Array = candidate["participants"]
	var player_cell: Array = participants[0]["rt_cell"]
	var rival_cell: Array = participants[1]["rt_cell"]
	assert_eq(player_cell, [0, 1])
	assert_eq(rival_cell, [2, 1])
	assert_eq(CandidateGridRules.best_path(board, player_cell, [rival_cell]).get("steps"), 2,
		"the narrow seam keeps the source duel's two-edge starting distance")
	assert_true(CandidateGridRules.best_path(board, player_cell, [[1, 0]]).is_empty(),
		"the blocked seam corner cannot become a hidden alternate route")

	# Pass the alternative through the same production RT schemas and reducer movement as candidate A.
	var route_content := _tiled_candidate_runtime_content()
	assert_false(route_content.is_empty())
	if route_content.is_empty():
		return
	var rival_candidate := _opponent_candidate_for(RIVAL_BUILD)
	var route_ruleset: RtRulesetDef = route_content["rulesets"].values()[0]
	var scenario_id := "rt.scenario.b01_narrow_alley_projection_b"
	var scenario_raw := {"schema_version": 5, "id": scenario_id, "ruleset_id": route_ruleset.id,
		"width": 3, "height": 3, "objective": setup.objective, "terrain": rows,
		"tile_metadata": {"traversal_costs": [], "cover_cells": []}, "units": [], "reinforcements": []}
	for participant_value in participants:
		var participant: Dictionary = participant_value
		var source_unit: Dictionary = source_units[String(participant["source_unit_id"])]
		var actor_raw := {"unit_id": participant["rt_unit_id"], "side": participant["side"],
			"cell": participant["rt_cell"], "deck_id": participant["candidate_deck_id"],
			"control_mode": "manual", "stats": _route_candidate_stats(source_unit)}
		if String(participant["side"]) == "enemy":
			actor_raw["passive_reaction"] = rival_candidate["candidate_passive_reaction"]
		(scenario_raw["units"] as Array).append(actor_raw)
	var scenario: RtScenarioDef = CandidateScenarioDef.from_dict(scenario_raw,
		route_content["rulesets"], route_content["decks"])
	assert_not_null(scenario, "candidate B must satisfy the current schema-v3 scenario contract")
	if scenario == null:
		return
	var candidate_content := route_content.duplicate()
	candidate_content["scenarios"] = {scenario.id: scenario}
	var state_value: Variant = CandidateBattleFactory.begin(candidate_content, scenario.id,
		"rt.battle.b01_narrow_alley_projection_b", 71003)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	var player_offer: Array = state["actors"]["world_player"]["deck_state"]["candidates"]
	var player_policies: Dictionary = state["actors"]["world_player"]["deck_state"].get(
		"target_policy_by_instance", {})
	var player_card := ""
	for instance_value in player_offer:
		var instance_id := String(instance_value)
		if String(player_policies.get(instance_id, "")) in ["nearest_enemy", "lowest_hp_enemy"]:
			player_card = instance_id
			break
	assert_false(player_card.is_empty(), "the source-bound candidate deck offers a targetable attack card")
	if player_card.is_empty():
		return
	var draft_commands: Array[Dictionary] = []
	var rival_offer: Array = state["actors"]["rival"]["deck_state"]["candidates"]
	assert_false(rival_offer.is_empty(), "the source-built rival receives a real opening offer")
	if rival_offer.is_empty():
		return
	draft_commands.append(_candidate_command(state, "world_player", "draft_commit",
		{"card_instance_ids": [player_card]}, "session"))
	draft_commands.append(_candidate_command(state, "rival", "draft_commit",
		{"card_instance_ids": [String(rival_offer[0])]}, "session"))
	var draft_result: Dictionary = CandidateBattleStep.step(state, draft_commands)
	assert_true(draft_result.get("ok", false), "both source participants must finish the opening draft")
	if not draft_result.get("ok", false):
		return
	var moved_state := _move_candidate_actor(draft_result["state"], "world_player", [1, 1])
	assert_false(moved_state.is_empty())
	if moved_state.is_empty():
		return
	assert_true(CandidateGridRules.is_cardinal_neighbor([1, 1],
		[moved_state["actors"]["rival"]["cell_x"], moved_state["actors"]["rival"]["cell_y"]]),
		"reducer-owned movement reaches contact through the single center seam")
	var observation: Dictionary = CandidateObservationRules.observe(moved_state, "world_player")
	var choice: Dictionary = PolicyRules._choose_action(observation, "world_player", "auto")
	assert_eq(choice.get("kind"), "play_prepared")
	assert_eq(choice.get("target_id"), "rival")
	assert_eq(choice.get("card_instance_id"), player_card)
	var rival_hp_before := int(moved_state["actors"]["rival"]["stats"]["hp"])
	var attack_result: Dictionary = CandidateBattleStep.step(moved_state, [
		_candidate_command(moved_state, "world_player", "play_prepared",
			{"card_instance_id": player_card, "target_id": "rival"}, "manual")])
	assert_true(attack_result.get("ok", false), "the prepared card starts across candidate B's center contact")
	if attack_result.get("ok", false):
		assert_eq(attack_result["state"]["actors"]["world_player"]["action_phase"], "windup")
		assert_eq(attack_result["state"]["actors"]["world_player"]["deck_state"]["in_flight"], [player_card])
		assert_eq(attack_result["state"]["actors"]["rival"]["stats"]["hp"], rival_hp_before,
			"candidate B evidence stops before hit resolution")


func test_tiled_candidate_route_commits_two_actor_movement_and_contact_action() -> void:
	var content := _tiled_candidate_runtime_content()
	assert_false(content.is_empty(), "the test-only topology candidate must pass production RT schemas")
	if content.is_empty():
		return
	var scenario_id := "rt.scenario.b01_qinghe_portal_route"
	var state_value: Variant = CandidateBattleFactory.begin(content, scenario_id,
		"rt.battle.b01_qinghe_portal_route", 71001)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	assert_eq(state["board"], {"width": 9, "height": 5,
		"terrain": TILED_CANDIDATE_TERRAIN,
		"tile_metadata": {"traversal_costs": [{"cell": [2, 2], "cost": 5}],
			"cover_cells": [{"obstacle_key": "east_market_cart", "cell": [7, 2],
				"source_modifiers": {"defense_flat": 3, "evasion_bp": 800}}]}})
	assert_eq(state["actors"]["world_player"]["stats"]["hp"], 120)
	assert_eq(state["actors"]["world_player"]["stats"]["qi"], 60)
	assert_eq(state["actors"]["world_player"]["stats"]["attack"], 4,
		"source duel attack 24 maps through the accepted fixed-median /5 preview")
	assert_eq(state["actors"]["world_player"]["stats"]["defense"], 2)
	assert_eq(state["actors"]["rival"]["stats"]["hp"], 135)
	assert_eq(state["actors"]["rival"]["stats"]["qi"], 50)
	assert_eq(state["actors"]["rival"]["stats"]["attack"], 4,
		"source rival attack 22 maps through the accepted fixed-median /5 preview")
	assert_eq(state["actors"]["rival"]["stats"]["defense"], 2)
	assert_eq(state["actors"]["rival"].get("passive_reaction", {}).get("source_id"),
		"mindlaw.tiebushan")
	assert_eq(state["actors"]["rival"].get("passive_charges_remaining"), 3)
	var player_offer: Array = state["actors"]["world_player"]["deck_state"]["candidates"]
	var player_policies: Dictionary = state["actors"]["world_player"]["deck_state"].get(
		"target_policy_by_instance", {})
	var player_card := ""
	for instance_value in player_offer:
		var instance_id := String(instance_value)
		if String(player_policies.get(instance_id, "")) in ["nearest_enemy", "lowest_hp_enemy"]:
			player_card = instance_id
			break
	assert_eq(player_offer.size(), 4,
		"the separate source-route test uses four offers to keep each source slot represented exactly")
	assert_false(player_card.is_empty(), "the four-card source-route offer must contain a role-independent target candidate")
	if player_card.is_empty():
		return
	var rival_offer: Array = state["actors"]["rival"]["deck_state"]["candidates"]
	assert_false(rival_offer.is_empty())
	if rival_offer.is_empty():
		return
	var draft_commands: Array[Dictionary] = [
		_candidate_command(state, "world_player", "draft_commit",
			{"card_instance_ids": [player_card]}, "session"),
		_candidate_command(state, "rival", "draft_commit",
			{"card_instance_ids": [String(rival_offer[0])]}, "session")]
	var draft_result: Dictionary = CandidateBattleStep.step(state, draft_commands)
	assert_true(draft_result.get("ok", false), "both real candidate decks must draft through RtBattleStep")
	if not draft_result.get("ok", false):
		return
	state = draft_result["state"]
	assert_eq(state["phase"], "action")
	assert_eq(state["actors"]["world_player"]["deck_state"]["prepared"], [player_card])

	for cell in [[1, 2], [2, 2], [3, 2]]:
		state = _move_candidate_actor(state, "world_player", cell)
		if state.is_empty():
			return
	for cell in [[7, 2], [6, 2], [5, 2], [4, 2]]:
		state = _move_candidate_actor(state, "rival", cell)
		if state.is_empty():
			return
	assert_eq([state["actors"]["world_player"]["cell_x"], state["actors"]["world_player"]["cell_y"]], [3, 2])
	assert_eq([state["actors"]["rival"]["cell_x"], state["actors"]["rival"]["cell_y"]], [4, 2])
	assert_eq(CandidateGridRules.occupant_at(state["occupancy"], [3, 2]), "world_player")
	assert_eq(CandidateGridRules.occupant_at(state["occupancy"], [4, 2]), "rival")
	assert_true(CandidateGridRules.is_cardinal_neighbor([3, 2], [4, 2]),
		"the reducer-committed actors arrive at the tiled portal contact cells")

	var observation: Dictionary = CandidateObservationRules.observe(state, "world_player")
	var choice: Dictionary = PolicyRules._choose_action(observation, "world_player", "auto")
	assert_eq(choice.get("kind"), "play_prepared")
	assert_eq(choice.get("target_id"), "rival")
	assert_eq(choice.get("card_instance_id"), player_card)
	var attack_result: Dictionary = CandidateBattleStep.step(state, [
		_candidate_command(state, "world_player", "play_prepared",
			{"card_instance_id": player_card, "target_id": "rival"}, "manual")])
	assert_true(attack_result.get("ok", false), "the source-bound candidate card starts at tiled portal contact")
	if attack_result.get("ok", false):
		assert_eq(attack_result["state"]["actors"]["world_player"]["action_phase"], "windup")
		assert_eq(attack_result["state"]["actors"]["world_player"]["deck_state"]["in_flight"], [player_card])


func test_tiled_candidate_auto_actors_approach_and_start_contact_action() -> void:
	var content := _tiled_candidate_runtime_content("auto", "npc")
	assert_false(content.is_empty())
	if content.is_empty():
		return
	var state_value: Variant = CandidateBattleFactory.begin(content,
		"rt.scenario.b01_qinghe_portal_route", "rt.battle.b01_qinghe_auto_route", 71002)
	assert_typeof(state_value, TYPE_DICTIONARY)
	if typeof(state_value) != TYPE_DICTIONARY:
		return
	var state: Dictionary = state_value
	var draft_commands: Array[Dictionary] = []
	for actor_id in ["world_player", "rival"]:
		var actor: Dictionary = state["actors"][actor_id]
		var candidates: Array = actor["deck_state"]["candidates"]
		var policies: Dictionary = actor["deck_state"].get("target_policy_by_instance", {})
		var selected_instance := ""
		for candidate_value in candidates:
			var candidate_id := String(candidate_value)
			if String(policies.get(candidate_id, "")) in ["nearest_enemy", "lowest_hp_enemy"]:
				selected_instance = candidate_id
				break
		assert_false(selected_instance.is_empty(), "%s needs a role-independent offered card" % actor_id)
		if selected_instance.is_empty():
			return
		draft_commands.append(_candidate_command(state, actor_id, "draft_commit",
			{"card_instance_ids": [selected_instance]}, "session"))
	var draft_result: Dictionary = CandidateBattleStep.step(state, draft_commands)
	assert_true(draft_result.get("ok", false), "opening drafts must commit through RtBattleStep")
	if not draft_result.get("ok", false):
		return
	state = draft_result["state"]
	assert_eq(state["phase"], "action")
	var moves_started := {"world_player": 0, "rival": 0}
	var concurrent_movement_seen := false
	var attack_started_at_contact := false
	var reached_contact := false
	var candidate_crossed_source_mud_cell := false
	for _tick in 180:
		var result: Dictionary = CandidateBattleStep.step(state, [])
		assert_true(result.get("ok", false), "auto approach must keep stepping through the owning reducer")
		if not result.get("ok", false):
			return
		state = result["state"]
		var action_started_this_tick := false
		for event: Dictionary in result.get("events", []):
			if String(event.get("kind", "")) == "move_started":
				var moving_actor := String(event.get("actor_id", ""))
				if moves_started.has(moving_actor):
					moves_started[moving_actor] += 1
			if String(event.get("kind", "")) == "action_started":
				action_started_this_tick = true
		var player: Dictionary = state["actors"]["world_player"]
		var rival: Dictionary = state["actors"]["rival"]
		candidate_crossed_source_mud_cell = candidate_crossed_source_mud_cell \
			or ([int(player["cell_x"]), int(player["cell_y"])] == [2, 2])
		concurrent_movement_seen = concurrent_movement_seen \
			or (bool(player["is_moving"]) and bool(rival["is_moving"]))
		_assert_candidate_occupancy(state)
		var distance := absi(int(player["cell_x"]) - int(rival["cell_x"])) \
			+ absi(int(player["cell_y"]) - int(rival["cell_y"]))
		reached_contact = distance == 1
		attack_started_at_contact = attack_started_at_contact \
			or (reached_contact and action_started_this_tick)
		if attack_started_at_contact:
			break
	assert_gt(int(moves_started["world_player"]), 0)
	assert_gt(int(moves_started["rival"]), 0)
	assert_true(concurrent_movement_seen, "both policies should occupy separate reserved move cells together")
	assert_false(candidate_crossed_source_mud_cell,
		"weighted RT route choice should avoid the source market-mud tile")
	assert_true(reached_contact, "auto actors should approach through the portal lane to cardinal contact")
	assert_true(attack_started_at_contact, "a selected target policy card should start at contact")
	var final_player: Dictionary = state["actors"]["world_player"]
	var final_rival: Dictionary = state["actors"]["rival"]
	assert_true(["windup", "active", "recovery"].has(String(final_player["action_phase"]))
		or ["windup", "active", "recovery"].has(String(final_rival["action_phase"])))
	assert_eq(final_player["stats"]["hp"], 120,
		"the evidence stops at contact action start and does not claim a resolved hit")
	assert_eq(final_rival["stats"]["hp"], 135)


func test_b01_source_mud_cover_and_controller_roles_are_encounter_specific() -> void:
	var arena: TacticalMapSpec = BattleAssembler.load_arena("topology.arena.qinghe_spatial_lane")
	assert_not_null(arena)
	if arena == null:
		return
	var start := {"zone": "qinghe_west", "cell": [0, 2]}
	var mud := {"zone": "qinghe_west", "cell": [2, 2]}
	var portal_goal := {"zone": "qinghe_west", "cell": [3, 2]}
	assert_eq(arena.movement_cost(mud), 5, "the legacy market-mud destination costs five path points")
	var weighted_path := arena.best_path(start, [portal_goal])
	assert_false(weighted_path.is_empty())
	if weighted_path.is_empty():
		return
	assert_eq(weighted_path["total_cost"], 5)
	assert_eq(weighted_path["steps"], 5,
		"the source planner routes around mud instead of paying the direct route's cost seven")
	assert_false((weighted_path["positions"] as Array).has(mud),
		"the source route to the west portal does not enter market mud")
	assert_eq(arena.path_cost([start, {"zone": "qinghe_west", "cell": [1, 2]}, mud, portal_goal]), 7,
		"the straight three-edge route pays the mud cell's five-point destination cost")

	var cart_cover := arena.obstacle_use_at(
		{"zone": "qinghe_east", "cell": [3, 2]}, "cover")
	assert_false(cart_cover.is_empty(), "the cart's east use cell must carry its authored cover profile")
	assert_eq(cart_cover.get("modifiers", {}), {"defense_flat": 3, "evasion_bp": 800})
	var content := _tiled_candidate_runtime_content()
	assert_false(content.is_empty())
	if content.is_empty():
		return
	var scenario: RtScenarioDef = content["scenarios"]["rt.scenario.b01_qinghe_portal_route"]
	var candidate_dict := scenario.to_dict()
	assert_eq(int(candidate_dict.get("schema_version", -1)), 5)
	assert_true(candidate_dict.has("tile_metadata"), "scenario schema v5 carries source tile facts and speed")
	assert_eq(String(scenario.terrain[2]).substr(2, 1), ".",
		"source mud remains walkable while its traversal cost is represented separately")
	assert_eq(String(scenario.terrain[1]).substr(4, 1), "#",
		"the east-zone boundary is closed away from the authored portal row")
	assert_eq(String(scenario.terrain[1]).substr(7, 1), "#",
		"the cart obstacle blocks its source obstacle cell in the tiled board")
	assert_eq(String(scenario.terrain[2]).substr(7, 1), ".",
		"the cart use cell stays open while its source modifier profile remains metadata")
	var test_board := {"width": scenario.width, "height": scenario.height,
		"terrain": scenario.terrain.duplicate(), "tile_metadata": scenario.tile_metadata.duplicate(true)}
	assert_eq(CandidateGridRules.movement_cost(test_board, [2, 2]), 5)
	assert_eq(CandidateGridRules.cover_at(test_board, [7, 2]), {
		"obstacle_key": "east_market_cart", "cell": [7, 2],
		"source_modifiers": {"defense_flat": 3, "evasion_bp": 800}})
	var candidate_path := CandidateGridRules.best_path(test_board, [0, 2], [[3, 2]])
	assert_eq(candidate_path.get("total_cost"), 5)
	assert_eq(candidate_path.get("steps"), 5)
	assert_false((candidate_path.get("positions", []) as Array).has([2, 2]),
		"RT auto-route path cost matches the source route around market mud")

	var controller_setup := EncounterSetup.from_json_string(
		FileAccess.get_file_as_string(CONTROLLER_ENCOUNTER_PATH))
	assert_not_null(controller_setup)
	if controller_setup == null:
		return
	var controller_arena: TacticalMapSpec = BattleAssembler.load_arena(controller_setup.topology_id)
	assert_not_null(controller_arena)
	if controller_arena == null:
		return
	var controller_assembled: Variant = BattleAssembler.assemble(controller_setup, controller_arena)
	assert_true(typeof(controller_assembled) == TYPE_DICTIONARY)
	if typeof(controller_assembled) != TYPE_DICTIONARY:
		return
	var controller_state: Dictionary = controller_assembled["state"]
	var controller_player_setup: Dictionary = {}
	for unit_value in controller_setup.units:
		var setup_unit: Dictionary = unit_value
		if String(setup_unit.get("id", "")) == "player":
			controller_player_setup = setup_unit
			break
	assert_eq(controller_player_setup.get("loadout_id", ""), GENERAL_BUILD)
	assert_eq(controller_state["units"]["chain"].get("roles", []), ["controller"])
	var controller_units: Array = []
	for unit_id_value in controller_assembled["order"]:
		var unit_id := String(unit_id_value)
		var unit: Dictionary = controller_state["units"][unit_id]
		controller_units.append({"id": unit_id, "side": unit["side"], "zone": unit["zone"],
			"cell": unit["cell"], "hp": unit["hp"], "hp_max": unit["hp_max"],
			"roles": unit.get("roles", [])})
	var controller_view := BattleView.create({"actor_id": "player", "units": controller_units}, controller_arena)
	assert_not_null(controller_view)
	if controller_view == null:
		return
	var liuye: SkillDef = _legacy_libs["skills"]["skill.hidden_weapon.liuye_feidao"]
	assert_eq(TargetRules.select(controller_view, "player", "priority_controller", liuye), ["chain"],
		"priority-controller selection comes from this encounter's authored unit role")


func test_b01_duel_context_modifiers_are_zero_for_its_authored_roster_and_arena() -> void:
	var setup := EncounterSetup.from_json_string(
		FileAccess.get_file_as_string(DUEL_RIVAL_ENCOUNTER_PATH))
	assert_not_null(setup, "the context audit must load the actual voluntary duel")
	if setup == null:
		return
	assert_eq(setup.id, "encounter.qinghe.duel_rival")
	assert_eq(setup.units.size(), 2, "the duel has only one player and one rival")
	for unit_value in setup.units:
		var unit: Dictionary = unit_value
		assert_eq(int(unit.get("wave", -1)), 0,
			"no authored reinforcement wave can add another pinner")

	var arena: TacticalMapSpec = BattleAssembler.load_arena(setup.topology_id)
	assert_not_null(arena, "the duel's authored narrow-alley topology must load")
	if arena == null:
		return
	assert_eq(arena.schema_version, 1)
	assert_true(arena.obstacles.is_empty(),
		"schema-v1 narrow alley has no obstacle cover or chokepoint facts")
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	assert_true(typeof(assembled) == TYPE_DICTIONARY,
		"the context audit reads units from the real assembled encounter")
	if typeof(assembled) != TYPE_DICTIONARY:
		return
	var source_state: Dictionary = assembled["state"]
	var view_units: Array = []
	for unit_id_value in assembled["order"]:
		var unit_id := String(unit_id_value)
		var source_unit: Dictionary = source_state["units"][unit_id]
		view_units.append({"id": unit_id, "side": source_unit["side"],
			"zone": source_unit["zone"], "cell": source_unit["cell"],
			"hp": source_unit["hp"], "hp_max": source_unit["hp_max"]})
	var view := BattleView.create({"actor_id": "player", "units": view_units}, arena)
	assert_not_null(view)
	if view == null:
		return
	for zone_value in arena.zones:
		var zone: Dictionary = zone_value
		assert_lte(view.enemy_contact_count(String(zone["id"])), 1,
			"no authored zone can apply the topology-based surround evasion bonus")
	for pair in [["player", "rival"], ["rival", "player"]]:
		var attacker := String(pair[0])
		var defender := String(pair[1])
		assert_eq(MobModifiers.surround_evasion_penalty(view, defender), 0,
			"the duel topology never surrounds its only defender")
		assert_eq(MobModifiers.suppression_accuracy_penalty(view, attacker), 0,
			"one opposing combatant cannot suppress an attacker")
		assert_eq(MobModifiers.pincer_damage_bonus(view, attacker, defender), 0,
			"one attacker cannot create the source's two-attacker pincer")


func _profiles_by_source() -> Dictionary:
	var profiles: Dictionary = {}
	for profile_value in _catalog.get("profiles", []):
		var profile: Dictionary = profile_value
		profiles[String(profile["source_skill_id"])] = profile
	return profiles


func _deck_candidate_for(loadout_id: String) -> Dictionary:
	for build_value in _deck_catalog.get("builds", []):
		var build: Dictionary = build_value
		if String(build.get("loadout_id", "")) == loadout_id:
			return build.get("candidate_deck", {})
	return {}


func _opponent_candidate_for(loadout_id: String) -> Dictionary:
	for opponent_value in _deck_catalog.get("opponents", []):
		var opponent: Dictionary = opponent_value
		if String(opponent.get("loadout_id", "")) == loadout_id:
			return opponent
	return {}


func _candidate_card_for_skill(cards: Array, candidate_skill_id: String) -> Dictionary:
	for card_value in cards:
		var card: Dictionary = card_value
		if String(card.get("skill_id", "")) == candidate_skill_id:
			return card
	return {}


func _tiled_cell(source_unit: Dictionary, zone_data: Dictionary) -> Array:
	var cell: Dictionary = source_unit["cell"]
	var origin: Array = zone_data["origin"]
	return [int(origin[0]) + int(cell["x"]), int(origin[1]) + int(cell["y"])]


func _spatial_duel_contact_observation(card: Dictionary, skill: Dictionary,
		rival_roles: Array, rival_hp: int, player_cell: Array = [3, 2],
		rival_cell: Array = [4, 2], board_override: Dictionary = {}) -> Dictionary:
	var card_id := String(card["instance_id"])
	var skill_id := String(card["skill_id"])
	var policy_by_instance: Dictionary = {}
	if card.has("target_policy"):
		policy_by_instance[card_id] = String(card["target_policy"])
	var board := board_override.duplicate(true) if not board_override.is_empty() else {
		"width": 9, "height": 5, "terrain": TILED_CANDIDATE_TERRAIN}
	return {"schema_version": 2, "tick": 0, "observer_id": "world_player",
		"board": board,
		"occupied_cells": [], "reserved_cells": [],
		"actors": [
			{"actor_id": "world_player", "side": "player",
				"cell_x": int(player_cell[0]), "cell_y": int(player_cell[1]),
				"is_downed": false, "is_moving": false, "action_phase": "idle",
				"hard_cc_until_tick": 0, "party_order_kind": "", "party_order_target_id": "",
				"vitals": {"hp": 120, "qi": 60}},
			{"actor_id": "rival", "side": "enemy",
				"cell_x": int(rival_cell[0]), "cell_y": int(rival_cell[1]),
				"is_downed": false, "is_escaped": false, "target_roles": rival_roles.duplicate(),
				"vitals": {"hp": rival_hp}}],
		"self_cards": {"prepared": [card_id], "skill_by_instance": {card_id: skill_id},
			"target_policy_by_instance": policy_by_instance, "skill_definitions": {skill_id: skill}}}


func _tiled_candidate_runtime_content(player_control_mode: String = "manual",
		rival_control_mode: String = "manual") -> Dictionary:
	var ruleset_raw: Dictionary = _ruleset_catalog.get("route_candidate_definition", {}).duplicate(true)
	ruleset_raw["id"] = String(_ruleset_catalog.get("route_candidate_ruleset_id", ""))
	var ruleset: RtRulesetDef = CandidateRuleset.from_dict(ruleset_raw)
	assert_not_null(ruleset, "test-only source-route ruleset must pass RtRulesetDef")
	if ruleset == null:
		return {}
	var rulesets: Dictionary = {ruleset.id: ruleset}
	var skills: Dictionary = {}
	for profile_value in _catalog.get("profiles", []):
		var profile: Dictionary = profile_value
		var raw_skill: Dictionary = _normalize_json_numbers(profile["candidate_skill"])
		var skill: RtSkillDef = CandidateSkill.from_dict(raw_skill, ruleset)
		assert_not_null(skill, "candidate %s must pass RtSkillDef" % raw_skill.get("id", ""))
		if skill == null:
			return {}
		skills[skill.id] = skill
	var decks: Dictionary = {}
	var player_deck_raw := _source_route_player_deck(_deck_candidate_for(GENERAL_BUILD), ruleset.id)
	var player_deck: RtDeckDef = CandidateDeckDef.from_dict(player_deck_raw, rulesets, skills)
	assert_not_null(player_deck, "route player deck must preserve one card for each real source slot")
	if player_deck == null:
		return {}
	decks[player_deck.id] = player_deck
	var rival_candidate: Dictionary = _opponent_candidate_for(RIVAL_BUILD)
	var rival_deck_raw: Dictionary = rival_candidate.get("candidate_deck", {})
	var rival_deck: RtDeckDef = CandidateDeckDef.from_dict(rival_deck_raw, rulesets, skills)
	assert_not_null(rival_deck, "rival deck must preserve the exact two source slots")
	if rival_deck == null:
		return {}
	decks[rival_deck.id] = rival_deck
	var source_reference := _qinghe_spatial_duel_source_reference()
	assert_false(source_reference.is_empty(), "route actors must derive from the loaded source encounter")
	if source_reference.is_empty():
		return {}
	var source_setup_units: Dictionary = source_reference["setup_units"]
	var source_units: Dictionary = source_reference["assembled_units"]
	var source_player_setup: Dictionary = source_setup_units["player"]
	var source_rival_setup: Dictionary = source_setup_units["rival"]
	var source_player: Dictionary = source_units["player"]
	var source_rival: Dictionary = source_units["rival"]
	assert_eq(String(source_player_setup.get("loadout_id", "")), GENERAL_BUILD)
	assert_eq(String(source_rival_setup.get("loadout_id", "")), RIVAL_BUILD)
	assert_eq(source_rival.get("roles", []), [], "the source rival has no controller or other target role")
	assert_eq(rival_candidate.get("source_slot_skill_ids", []),
		["skill.blade.pofeng_dao", "skill.blade.pudao_kan"])
	assert_eq(rival_candidate.get("source_target_rules", []), ["nearest_enemy", "nearest_enemy"])
	var rival_loadout: LoadoutDef = _legacy_libs["loadouts"][RIVAL_BUILD]
	assert_eq(rival_loadout.passive_id, "mindlaw.tiebushan")
	var source_passive: MindlawDef = _legacy_libs["mindlaws"][rival_loadout.passive_id]
	var candidate_passive: Dictionary = rival_candidate.get("candidate_passive_reaction", {})
	assert_eq(candidate_passive.get("source_id"), source_passive.id)
	assert_eq(candidate_passive.get("trigger"), source_passive.trigger)
	assert_eq(int(candidate_passive.get("amount", -1)),
		int(source_passive.effects[0].get("amount", 0)))
	assert_eq(int(candidate_passive.get("charges_per_battle", -1)),
		source_passive.charges_per_battle)
	var scenario_id := "rt.scenario.b01_qinghe_portal_route"
	# No world poise authority exists; this route stops at action windup and asserts no hit.
	var scenario_raw := {"schema_version": 5, "id": scenario_id, "ruleset_id": ruleset.id,
		"width": 9, "height": 5, "objective": "defeat",
		"terrain": TILED_CANDIDATE_TERRAIN,
		"tile_metadata": {
			"traversal_costs": [{"cell": [2, 2], "cost": 5}],
			"cover_cells": [{"obstacle_key": "east_market_cart", "cell": [7, 2],
				"source_modifiers": {"defense_flat": 3, "evasion_bp": 800}}]},
		"units": [
			{"unit_id": "world_player", "side": "player", "cell": [0, 2],
				"deck_id": player_deck.id, "control_mode": player_control_mode,
				"stats": _route_candidate_stats(source_player)},
			{"unit_id": "rival", "side": "enemy", "cell": [8, 2],
				"deck_id": rival_deck.id, "control_mode": rival_control_mode,
				"passive_reaction": candidate_passive,
				"stats": _route_candidate_stats(source_rival)}],
		"reinforcements": []}
	var scenario: RtScenarioDef = CandidateScenarioDef.from_dict(scenario_raw, rulesets, decks)
	assert_not_null(scenario, "test-only zone-tiled scenario must pass RtScenarioDef")
	if scenario == null:
		return {}
	return {"rulesets": rulesets, "skills": skills, "decks": decks,
		"scenarios": {scenario.id: scenario}, "content_hash": "b01_tiled_candidate_test_only"}


func _source_route_player_deck(source_deck: Dictionary, route_ruleset_id: String) -> Dictionary:
	var unique_cards: Array = []
	var seen_skills: Dictionary = {}
	for card_value in source_deck.get("cards", []):
		var card: Dictionary = card_value
		var skill_id := String(card.get("skill_id", ""))
		if seen_skills.has(skill_id):
			continue
		seen_skills[skill_id] = true
		unique_cards.append(card.duplicate(true))
	return {"schema_version": 2, "id": "rt.deck.b01_qinghe_player_route_candidate",
		"ruleset_id": route_ruleset_id, "cards": unique_cards}


func _qinghe_spatial_duel_source_reference() -> Dictionary:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SPATIAL_DUEL_PATH))
	if setup == null:
		return {}
	var arena := BattleAssembler.load_arena(setup.topology_id)
	if arena == null:
		return {}
	var assembled: Variant = BattleAssembler.assemble(setup, arena)
	if typeof(assembled) != TYPE_DICTIONARY:
		return {}
	var setup_units: Dictionary = {}
	for unit_value in setup.units:
		var unit: Dictionary = unit_value
		setup_units[String(unit["id"])] = unit
	return {"setup_units": setup_units, "assembled_units": assembled["state"]["units"]}


func _route_candidate_stats(source_unit: Dictionary) -> Dictionary:
	return {"hp": int(source_unit["hp"]), "hp_max": int(source_unit["hp_max"]),
		"qi": int(source_unit["qi"]), "qi_max": int(source_unit["qi_max"]),
		"poise": 1, "poise_max": 1,
		"attack": floori(int(source_unit["attack"]) / 5.0),
		"defense": floori(int(source_unit["defense"]) / 5.0),
		"evasion": int(source_unit.get("evasion", 0)),
		"speed": int(source_unit.get("speed", source_unit.get("stats", {}).get("speed", 0)))}


func _prepare_b01_contact(state: Dictionary, accuracy_mod_bp: int, control_kind: String,
		control_ticks: int, control_chance_bp: int, contact_tick: int = 8) -> Dictionary:
	state["combat_tick"] = contact_tick
	var attacker: Dictionary = state["actors"]["world_player"]
	var target: Dictionary = state["actors"]["rival"]
	attacker["cell_x"] = 3
	attacker["cell_y"] = 2
	target["cell_x"] = 4
	target["cell_y"] = 2
	state["occupancy"] = ["3,2=world_player", "4,2=rival"]
	target.erase("passive_reaction")
	attacker["action_phase"] = "active"
	attacker["action_id"] = "b01_contact"
	attacker["action_start_tick"] = contact_tick
	attacker["action_windup_ticks"] = 0
	attacker["action_active_ticks"] = 1
	attacker["action_recovery_ticks"] = 0
	attacker["action_target_id"] = "rival"
	attacker["action_shape"] = "single_adjacent"
	attacker["action_range"] = 1
	attacker["action_base_damage"] = 4
	attacker["action_damage_channel"] = "physical"
	attacker["action_facing_x"] = 1
	attacker["action_facing_y"] = 0
	attacker["action_accuracy_mod_bp"] = accuracy_mod_bp
	attacker["action_poise_damage"] = 0
	attacker["action_control_kind"] = control_kind
	attacker["action_control_ticks"] = control_ticks
	attacker["action_control_chance_bp"] = control_chance_bp
	return attacker.duplicate(true)


func _candidate_command(state: Dictionary, actor_id: String, kind: String,
		payload: Dictionary, source: String) -> Dictionary:
	var actor: Dictionary = state["actors"][actor_id]
	return {"schema_version": 1, "battle_id": String(state["battle_id"]),
		"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
		"request_id": "b01_%s_%s_%d" % [actor_id, kind, int(state["combat_tick"])],
		"actor_id": actor_id, "source": source, "kind": kind, "payload": payload}


func _move_candidate_actor(state: Dictionary, actor_id: String, cell: Array) -> Dictionary:
	var origin_tick := int(state["combat_tick"])
	var started: Dictionary = CandidateBattleStep.step(state, [
		_candidate_command(state, actor_id, "move", {"cell": cell}, "manual")])
	assert_true(started.get("ok", false), "candidate movement command must enter RtBattleStep")
	if not started.get("ok", false):
		return {}
	state = started["state"]
	var actor: Dictionary = state["actors"][actor_id]
	assert_true(bool(actor["is_moving"]), "the reducer should reserve and start the candidate move")
	assert_eq(int(actor["move_finish_tick"]), origin_tick + int(state["move_ticks_per_cell"]))
	var completed := false
	for _index in int(state["move_ticks_per_cell"]) + 2:
		if not bool(state["actors"][actor_id]["is_moving"]):
			break
		var advanced: Dictionary = CandidateBattleStep.step(state, [])
		assert_true(advanced.get("ok", false), "movement should complete through reducer ticks")
		if not advanced.get("ok", false):
			return {}
		for event: Dictionary in advanced.get("events", []):
			completed = completed or (String(event.get("kind", "")) == "move_completed"
				and String(event.get("actor_id", "")) == actor_id)
		state = advanced["state"]
	assert_true(completed, "each route cell should produce a reducer-owned move_completed event")
	assert_false(bool(state["actors"][actor_id]["is_moving"]))
	assert_eq([int(state["actors"][actor_id]["cell_x"]), int(state["actors"][actor_id]["cell_y"])], cell)
	return state


func _assert_candidate_occupancy(state: Dictionary) -> void:
	var occupancy: Array = state["occupancy"]
	assert_eq(occupancy.size(), 2)
	var reserved_cells: Dictionary = {}
	for reservation_value in state["move_reservations"]:
		var reservation := String(reservation_value)
		var cell_key := reservation.get_slice("=", 0)
		var owner_id := reservation.get_slice("=", 1)
		assert_false(reserved_cells.has(cell_key), "two actors may not reserve %s" % cell_key)
		reserved_cells[cell_key] = owner_id
		var cell_parts := cell_key.split(",")
		assert_eq(cell_parts.size(), 2)
		if cell_parts.size() == 2:
			var cell := [int(cell_parts[0]), int(cell_parts[1])]
			assert_eq(CandidateGridRules.occupant_at(occupancy, cell), "",
				"a reserved destination cannot already be occupied")
	for actor_id in ["world_player", "rival"]:
		var actor: Dictionary = state["actors"][actor_id]
		var cell := [int(actor["cell_x"]), int(actor["cell_y"])]
		assert_eq(CandidateGridRules.occupant_at(occupancy, cell), actor_id)
		if bool(actor["is_moving"]):
			var destination := [int(actor["move_to_x"]), int(actor["move_to_y"])]
			var destination_key := "%d,%d" % [destination[0], destination[1]]
			assert_eq(String(reserved_cells.get(destination_key, "")), actor_id,
				"each moving actor must own its destination reservation")


func _unlock_control_build() -> Dictionary:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var manual: LtItemDef = _item_defs[CONTROL_MANUAL]
	state["inventory"]["owned"][CONTROL_MANUAL] = 1
	state = Reducer.apply(state, LtLootLedger.learn(state, manual)) as Dictionary
	return SkeletonGameState.set_loadout(state, CONTROL_BUILD)


func _reason_codes(inspection: Dictionary) -> Array[String]:
	var out: Array[String] = []
	for reason: Dictionary in inspection.get("reasons", []):
		out.append(String(reason.get("code", "")))
	return out


func _has_audit(profile: Dictionary, source_field: String, status: String) -> bool:
	for field_value in profile.get("field_audit", []):
		var field: Dictionary = field_value
		if field.get("source_field") == source_field and field.get("status") == status:
			return true
	return false


func _audit_for_source_field(profile: Dictionary, source_field: String) -> Dictionary:
	for field_value in profile.get("field_audit", []):
		var field: Dictionary = field_value
		if field.get("source_field") == source_field:
			return field
	return {}


func _has_target_audit(profile: Dictionary, target_field: String, status: String) -> bool:
	for field_value in profile.get("field_audit", []):
		var field: Dictionary = field_value
		if field.get("rt_field") == target_field and field.get("status") == status:
			return true
	return false


func _normalize_json_numbers(value: Variant) -> Variant:
	if typeof(value) == TYPE_FLOAT and is_finite(float(value)) \
			and float(value) == floor(float(value)):
		return int(value)
	if typeof(value) == TYPE_ARRAY:
		var normalized: Array = []
		for item in value:
			normalized.append(_normalize_json_numbers(item))
		return normalized
	if typeof(value) == TYPE_DICTIONARY:
		var normalized: Dictionary = {}
		for key in value:
			normalized[key] = _normalize_json_numbers(value[key])
		return normalized
	return value
