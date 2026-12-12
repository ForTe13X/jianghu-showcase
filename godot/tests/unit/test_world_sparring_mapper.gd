extends GutTest
## B01 gate: inspect canonical world builds without fabricating a playable RT kit.

const RT_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const DECK_CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_deck_candidates_v1.json"
const GENERAL_BUILD := "npc.qinghe.chen_yu"
const CONTROL_BUILD := "npc.qinghe.chen_yu.control"
const ONESHOT_BUILD := "npc.qinghe.chen_yu.oneshot"
const BREAKOUT_FOCUS_BUILD := "npc.qinghe.chen_yu.breakout_focus"
const CONTROL_MANUAL := "item.manual.fugu_zhang_pu"
const SUPPORTED_OFF_HAND := "item.hidden_weapon.xiuli_jian"
const UNSUPPORTED_EFFECT_ACCESSORY := "item.accessory.beiming_pei"
const B01_EXPERIMENT_DIR := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const B01_JINGANG_SOURCE_STATLINE_DIR := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const B01_CONTROL_SCENARIO := "rt.scenario.b01_world_duel_control_hold"
const B01_JINGANG_SOURCE_STATLINE_SCENARIO := "rt.scenario.b01_jingang_source_statline_detached"
const B01_JINGANG_SOURCE_STATLINE_DECK := "rt.deck.b01_jingang_source_statline"
const B01_JINGANG_ACTOR_ID := "world_boss_jingang"
const MindlawDefScript = preload("res://labs/combat_lab/mindlaw_def.gd")
const ActionRulesScript = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const RtPolicyRulesScript = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const CandidateBattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const CandidateBattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const CandidateContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const WorldCandidateFactory = preload("res://game/battle/world_sparring_candidate_factory.gd")

var _legacy_libs: Dictionary
var _item_defs: Dictionary
var _rt_content: Dictionary


func before_all() -> void:
	_legacy_libs = BattleAssembler.load_libs()
	_item_defs = SkeletonGameState.load_item_defs()
	_rt_content = RtContentLoader.load_directory(RT_CONTENT_DIR)


func test_starting_world_build_has_a_stable_blocked_preview_and_never_uses_demo_decks() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var before := StateHash.of(state)
	var first := _inspect(state)
	var second := _inspect(state)
	assert_false(first["ok"], "B01 must keep a real world route blocked until a complete mapping exists")
	assert_eq(first, second, "identical canonical world inputs must produce identical mapping inspection")
	assert_eq(first["source_hash"], before, "source_hash pins the full world state")
	assert_eq(StateHash.of(state), before, "inspection must not mutate the canonical world state")
	assert_false(String(first["setup_hash"]).is_empty(), "combat setup gets a separate deterministic hash")
	assert_eq(first["setup_preview"]["world_identity"], {
		"source_key": "player", "world_character_id": SkeletonGameState.PLAYER_LOADOUT,
		"rt_actor_id": "world_player", "selected_loadout_id": GENERAL_BUILD})
	assert_eq(first["setup_preview"]["world_loadout"]["character_id"], GENERAL_BUILD)
	var preview: Dictionary = first["setup_preview"]
	var legacy_player: Dictionary = BattleAssembler._unit_state({
		"character": {"stats": state["player"]["stats"], "statuses": []},
		"side": "player", "zone": "qinghe", "cell": [0, 0], "wave": 0,
		"escape_threshold": 0, "qi_regen": 0, "roles": []})
	assert_eq(preview["rt_actor_stat_preview"]["qi"], legacy_player["qi"],
		"a fresh world starts with current Qi at the legacy full-cap value")
	assert_eq(preview["rt_actor_stat_preview"]["qi_max"], legacy_player["qi_max"],
		"world inner is the authoritative legacy Qi maximum")
	assert_eq(preview["rt_ruleset_requirements"]["qi_cap_min"], legacy_player["qi_max"],
		"a future world ruleset must allow the mapped actor maximum")
	assert_eq(preview["damage_mapping_policy"], {
		"policy": "fixed_median", "source_scale_divisor": 5, "variance": "discarded",
		"elemental_resistance_fold": "clamp(10000 - signed target resistance, 0, 30000), integer floor before critical; no additional RNG"})
	assert_eq(preview["rt_actor_stat_preview"]["attack"],
		floori(float(preview["effective_stats"]["attack"]) / 5.0))
	assert_eq(preview["rt_actor_stat_preview"]["defense"],
		floori(float(preview["effective_stats"]["defense"]) / 5.0))
	assert_eq(preview["rt_actor_stat_preview"]["speed"], 14,
		"Chen Yu's effective source speed becomes the candidate actor speed")
	var codes := _reason_codes(first)
	assert_true(codes.has("unmapped_world_skill"))
	assert_false(codes.has("unmapped_world_effect"),
		"the starting build's stun/chill source effects have reviewed candidate mappings")
	assert_eq(preview["skill_effect_mapping_policy"], {
		"legacy_turn_to_rt_ticks": 30,
		"status.stun": "owner_selected_starting_tuning_value",
		"status.chill": "owner_selected_action_window_delay"})
	assert_eq(preview["rt_skill_effect_preview"].get("skill.palm.hantan_zhang", []),
		[{"kind": "action_delay", "duration_ticks": 60, "chance_bp": 3500}],
		"the owner-selected chill mapping delays future action windows")
	assert_false(codes.has("unmapped_world_passive"),
		"the exact source tiebushan trigger, shield and three-charge budget have an RT profile")
	assert_eq(first["setup_preview"]["rt_passive_reaction"], {
		"source_id": "mindlaw.tiebushan", "trigger": "on_hit_taken", "effect_kind": "shield",
		"amount": 40, "charges_per_battle": 3})
	assert_false(codes.has("unmapped_world_stat"),
		"positive effective source speed is covered by the selected action-cycle candidate")
	assert_true(codes.has("unmapped_world_poise"))
	assert_false(preview.has("poise_mapping_candidate"),
		"player-only inspection must not invent an encounter poise value")
	assert_false(preview["rt_actor_stat_preview"].has("poise"),
		"the generic player preview must preserve the missing world-poise authority")
	assert_true(codes.has("unmapped_rt_deck"))
	assert_false(JSON.stringify(first["setup_preview"]).contains("loader_smoke"),
		"planning inspection must not assign synthetic smoke cards")
	assert_false(JSON.stringify(first["setup_preview"]).contains("causeway_"),
		"Causeway demo cards are not a world-build mapping")


func test_kill_stance_candidate_pins_both_supported_player_builds() -> void:
	var cases: Array[Dictionary] = [
		{"state": SkeletonGameState.new_game(SkeletonGameState.BASE_SEED),
			"loadout_id": GENERAL_BUILD},
		{"state": _unlocked_control_state(), "loadout_id": CONTROL_BUILD},
	]
	var expected_priority := ["no_stance_hidden_rows_for_kill",
		"source_skill_slots_in_ascending_order", "no_stance_fallback_rows_for_kill",
		"basic_attack_then_move_then_idle"]
	for case_value: Variant in cases:
		var case: Dictionary = case_value
		var inspection := _inspect(case["state"])
		assert_false(inspection["ok"], "a stance candidate never opens the world route")
		var preview: Dictionary = inspection["setup_preview"]
		var loadout: Dictionary = preview["world_loadout"]
		var loadout_id := String(case["loadout_id"])
		var candidate: Dictionary = preview.get("rt_stance_mapping_candidate", {})
		assert_eq(loadout["character_id"], loadout_id)
		assert_false(candidate.is_empty(), "%s kill stance must be pinned" % loadout_id)
		assert_eq(candidate.get("policy", ""), "source_kill_stance_rt_player_candidate_v1")
		assert_eq(candidate.get("status", ""), "candidate_only_pinned")
		assert_true(bool(candidate.get("not_runtime_content", false)))
		assert_eq(candidate.get("source_loadout_id", ""), loadout_id)
		assert_eq(candidate.get("source_stance", ""), "kill")
		assert_eq(candidate.get("legacy_action_priority", []), expected_priority)
		assert_eq(candidate.get("rt_player_control_modes", []), ["manual", "assist", "auto"])
		assert_eq(candidate.get("rt_policy_version", ""), RtPolicyRulesScript.VERSION)
		assert_eq(candidate.get("rt_stance_divergence_policy", ""),
			WorldSparringMapper.RT_STANCE_DIVERGENCE_POLICY)
		assert_eq(candidate.get("legacy_action_priority_scope", ""),
			"source_provenance_only_for_new_rt_combat")
		assert_eq(candidate.get("behavioral_equivalence", ""), "not_claimed")
		var expected_slots: Array[String] = []
		for slot_value: Variant in loadout["slots"]:
			expected_slots.append(String((slot_value as Dictionary)["skill_id"]))
		assert_eq(candidate.get("source_slot_skill_ids", []), expected_slots,
			"the candidate preserves the exact selected source slot order")
		assert_false(_has_reason(inspection, "experiment_only_world_stance", loadout_id),
			"ADR-0020 makes the RT control policy authoritative for new realtime combat")
		assert_false(_has_reason(inspection, "unmapped_world_stance", loadout_id))
		assert_true(_has_reason(inspection, "unmapped_world_poise", "player"),
			"removing the legacy stance-parity blocker must not open the incomplete player build")
		assert_eq(StateHash.of(preview), inspection["setup_hash"],
			"the source stance candidate is covered by setup_hash")


func test_stamina_is_pinned_as_provenance_without_inventing_a_combat_stat() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player"]["stats"]["stamina"] = 47
	assert_true(SkeletonGameState.is_valid(state))
	var inspected := _inspect(state)
	var preview: Dictionary = inspected["setup_preview"]
	assert_false(inspected["ok"], "the remaining B01 mappings continue to fail closed")
	assert_eq(preview["player_base_stats"]["stamina"], 47)
	assert_eq(preview["effective_stats"]["stamina"], 47,
		"the world and equipment projection retain the source value")
	assert_eq(preview["world_stat_mapping_policy"], {
		"stamina": "preserved_in_source_preview; omitted_by_legacy_BattleAssembler",
		"evasion": "direct_source_value; used by legacy_skill_evasion_v1",
		"speed": "direct_effective_source_value; scales RT action cycle with source_ratio_v1; does not preserve legacy initiative",
		"qi": "current_from_player.current_qi; maximum_from_effective_inner"})
	assert_false(_has_reason(inspected, "unmapped_world_stat", "stamina"),
		"legacy combat omits stamina before constructing its actor state")
	assert_false(_has_reason(inspected, "unmapped_world_stat", "speed"),
		"the selected source speed ratio maps positive speed into action-cycle timing")
	assert_eq(preview["rt_actor_stat_preview"]["speed"], preview["effective_stats"]["speed"])
	assert_false(_has_reason(inspected, "unmapped_world_stat", "evasion"),
		"evasion is carried by schema-v4 RT scenarios under the opt-in hit policy")
	assert_eq(inspected["setup_preview"]["rt_ruleset_requirements"]["hit_chance_policy"],
		"legacy_skill_evasion_v1")
	assert_eq(inspected["setup_preview"]["rt_ruleset_requirements"]["action_speed_policy"],
		"source_ratio_v1")
	assert_eq(inspected["setup_preview"]["rt_ruleset_requirements"]["action_speed_reference"], 14)
	assert_ne(inspected["setup_hash"], _inspect(SkeletonGameState.new_game(
		SkeletonGameState.BASE_SEED))["setup_hash"],
		"the source stamina value remains covered by the detached setup hash")


func test_unlocked_control_build_is_inspected_from_a_real_learned_manual() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var manual: LtItemDef = _item_defs[CONTROL_MANUAL]
	state["inventory"]["owned"][CONTROL_MANUAL] = 1
	var learn_deltas: Variant = LtLootLedger.learn(state, manual)
	assert_not_null(learn_deltas)
	state = Reducer.apply(state, learn_deltas) as Dictionary
	state = SkeletonGameState.set_loadout(state, CONTROL_BUILD)
	assert_true(SkeletonGameState.is_valid(state))
	assert_true(SkeletonGameState.is_build_unlocked(state, CONTROL_BUILD))
	var before := StateHash.of(state)
	var inspected := _inspect(state)
	assert_false(inspected["ok"], "the control kit still needs a complete RT mapping")
	assert_eq(inspected["source_hash"], before)
	assert_eq(inspected["setup_preview"]["world_loadout"]["character_id"], CONTROL_BUILD)
	assert_eq(inspected["setup_preview"]["world_identity"]["world_character_id"],
		SkeletonGameState.PLAYER_LOADOUT,
		"selecting a build variant must preserve the canonical world character")
	assert_eq(inspected["setup_preview"]["world_identity"]["selected_loadout_id"], CONTROL_BUILD)
	assert_false(_reason_codes(inspected).has("locked_world_loadout"))
	assert_false(_reason_codes(inspected).has("unmapped_world_passive"))
	assert_true(_reason_codes(inspected).has("unmapped_world_skill"))
	assert_false(_has_reason(inspected, "unmapped_world_effect", "skill.palm.hantan_zhang"),
		"the selected chill interpretation maps to action-window delay")
	assert_false(_has_reason(inspected, "unmapped_world_effect", "skill.fist.leiyin_quan"),
		"the exact source stun effect now maps to RT's supported hard-control profile")
	assert_eq(inspected["setup_preview"]["rt_skill_effect_preview"].get("skill.fist.leiyin_quan"),
		[{"kind": "stun", "duration_ticks": 60, "chance_bp": 9500}],
		"the owner-selected starting conversion maps two legacy turns to 60 ticks")
	assert_true(_reason_codes(inspected).has("unmapped_world_skill"),
		"stun support does not imply the rest of the card profile is ready")
	assert_eq(StateHash.of(state), before, "inspection must preserve learned skills and selected build")


func test_learned_manual_unlocks_a_build_without_composing_cards_into_the_selected_build() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var skill_catalog := _load_skill_candidate_catalog()
	var deck_catalog := _load_deck_candidate_catalog()
	assert_false(skill_catalog.is_empty())
	assert_false(deck_catalog.is_empty())
	if skill_catalog.is_empty() or deck_catalog.is_empty():
		return
	var content_hash := String(_rt_content["content_hash"])
	var baseline := WorldSparringMapper.inspect(state, _legacy_libs, _item_defs,
		content_hash, skill_catalog, deck_catalog)
	var manual: LtItemDef = _item_defs[CONTROL_MANUAL]
	state["inventory"]["owned"][CONTROL_MANUAL] = 1
	state = Reducer.apply(state, LtLootLedger.learn(state, manual)) as Dictionary
	assert_true(SkeletonGameState.is_build_unlocked(state, CONTROL_BUILD),
		"learning the real manual unlocks its build")
	assert_eq(SkeletonGameState.current_loadout_id(state), GENERAL_BUILD,
		"unlocking another build does not silently select it")
	var inspected := WorldSparringMapper.inspect(state, _legacy_libs, _item_defs,
		content_hash, skill_catalog, deck_catalog)
	assert_false(inspected["ok"], "candidate coverage and build selection do not authorize battle entry")
	assert_ne(inspected["source_hash"], baseline["source_hash"],
		"the newly learned manual remains covered by the canonical source hash")
	assert_eq(inspected["setup_hash"], baseline["setup_hash"],
		"an unlocked but unselected build does not change this combat setup")
	var preview: Dictionary = inspected["setup_preview"]
	assert_eq(preview["skill_selection_mapping_policy"], {
		"policy": "selected_world_loadout_slots_only_v1",
		"selected_build_field": "player.loadout_id",
		"unlock_gate": "SkeletonGameState.is_build_unlocked",
		"unlock_evidence_field": "inventory.learned_skills",
		"unlock_evidence_role": "satisfies_BUILD_UNLOCK_SKILL_only",
		"source_skill_field": "LoadoutDef.slots[].skill_id",
		"slot_order": "preserved",
		"learned_skills_append_source_slots": false,
		"equipment_grant_skill_ids_append_source_slots": false,
		"equipment_grant_skill_policy": "legacy_ledger_only_v1",
		"status": "source_backed_selected_build_only",
	})
	var selected_slots: Array = preview["world_loadout"]["slots"]
	var selected_skill_ids: Array[String] = []
	for slot_value: Variant in selected_slots:
		selected_skill_ids.append(String((slot_value as Dictionary)["skill_id"]))
	assert_eq((preview["rt_deck_candidate_preview"] as Dictionary)["source_slot_skill_ids"],
		selected_skill_ids, "candidate deck selection binds only the current LoadoutDef slot sequence")
	assert_false((preview["world_skill_defs"] as Dictionary).has("skill.palm.fugu_zhang"),
		"a learned skill outside the active loadout must not become a source combat card")


func test_huti_shengong_maps_its_exact_hp_threshold_shield_without_opening_breakout() -> void:
	var state := _unlocked_state_for_build(BREAKOUT_FOCUS_BUILD)
	assert_true(SkeletonGameState.is_build_unlocked(state, BREAKOUT_FOCUS_BUILD))
	var inspected := _inspect(state)
	var preview: Dictionary = inspected["setup_preview"]
	assert_false(inspected["ok"], "the source breakout stance and B01 geometry still block entry")
	assert_false(_reason_codes(inspected).has("unmapped_world_passive"),
		"Huti Shengong now has a source-matched RT shield threshold profile")
	assert_eq(preview["rt_passive_reaction"], {
		"source_id": "mindlaw.huti_shengong", "trigger": "on_hp_below",
		"effect_kind": "shield", "amount": 120, "charges_per_battle": 2,
		"trigger_param": 4000})
	assert_eq(preview["rt_ruleset_requirements"]["enabled_effect_kinds"],
		["action_delay", "shield_on_hp_below"],
		"the source threshold trigger and mapped chill effect require explicit ruleset gates")
	assert_true(_reason_codes(inspected).has("unmapped_rt_deck"))
	assert_true(_reason_codes(inspected).has("unmapped_world_poise"))


func test_stun_mapping_rejects_expanded_status_and_duration_beyond_rt_budget() -> void:
	var state := _unlocked_control_state()

	var expanded_status_raw := (_legacy_libs["statuses"]["status.stun"] as StatusDef).to_dict()
	expanded_status_raw["stat_mods"] = {"speed": -1}
	var expanded_status: StatusDef = StatusDef.from_dict(expanded_status_raw)
	assert_not_null(expanded_status)
	var changed_status_libs := _legacy_libs.duplicate()
	changed_status_libs["statuses"] = (_legacy_libs["statuses"] as Dictionary).duplicate()
	changed_status_libs["statuses"]["status.stun"] = expanded_status
	var changed_status_preview := WorldSparringMapper.inspect(state, changed_status_libs,
		_item_defs, String(_rt_content["content_hash"]))
	assert_true(_has_reason(changed_status_preview, "unmapped_world_effect",
		"skill.fist.leiyin_quan"))
	assert_false(changed_status_preview["setup_preview"]["rt_skill_effect_preview"]
		.has("skill.fist.leiyin_quan"), "an extra status mechanic cannot leak into the RT mapping")

	var skill_raw := (_legacy_libs["skills"]["skill.fist.leiyin_quan"] as SkillDef).to_dict()
	var effects: Array = skill_raw["effects"].duplicate(true)
	for effect_value in effects:
		var effect: Dictionary = effect_value
		if String(effect.get("status", "")) == "status.stun":
			effect["duration"] = 3
	skill_raw["effects"] = effects
	var over_budget_skill: SkillDef = SkillDef.from_dict(skill_raw)
	assert_not_null(over_budget_skill)
	var long_stun_libs := _legacy_libs.duplicate()
	long_stun_libs["skills"] = (_legacy_libs["skills"] as Dictionary).duplicate()
	long_stun_libs["skills"]["skill.fist.leiyin_quan"] = over_budget_skill
	var long_stun_preview := WorldSparringMapper.inspect(state, long_stun_libs,
		_item_defs, String(_rt_content["content_hash"]))
	assert_true(_has_reason(long_stun_preview, "unmapped_world_effect",
		"skill.fist.leiyin_quan"), "90 ticks exceeds RtSkillDef's 60-tick control budget")
	assert_false(long_stun_preview["setup_preview"]["rt_skill_effect_preview"]
		.has("skill.fist.leiyin_quan"), "unsupported duration is never clamped to fit")


func test_distinct_real_builds_pin_distinct_setups_and_preserve_current_hp_and_content() -> void:
	var general := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	general["player"]["stats"]["hp"] = 83
	assert_true(SkeletonGameState.is_valid(general))
	var general_before := StateHash.of(general)
	var manual: LtItemDef = _item_defs[CONTROL_MANUAL]
	var control := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	control["inventory"]["owned"][CONTROL_MANUAL] = 1
	control = Reducer.apply(control, LtLootLedger.learn(control, manual)) as Dictionary
	control = SkeletonGameState.set_loadout(control, CONTROL_BUILD)

	var content_before := _content_hash()
	var general_result := _inspect(general)
	var control_result := _inspect(control)
	assert_false(general_result["ok"])
	assert_false(control_result["ok"])
	assert_eq(general_result["mapping_version"], WorldSparringMapper.MAPPING_VERSION)
	var range_policy: Dictionary = general_result["setup_preview"]["skill_range_mapping_policy"]
	assert_eq(range_policy["id"], WorldSparringMapper.RANGE_MAPPING_POLICY)
	assert_eq(range_policy["rt_field"], "RtSkillDef.range_cells")
	assert_eq(range_policy["target_unit"], "RT board-cell Manhattan distance")
	assert_false(bool(range_policy["legacy_cross_zone_action_restriction_preserved"]))
	assert_eq(general_result["setup_preview"]["rt_actor_stat_preview"]["hp"], 83,
		"a setup must use current world HP, not refill it from the seed")
	assert_eq(general_result["setup_preview"]["rt_actor_stat_preview"]["hp_max"],
		SkeletonGameState.player_hp_max(general))
	assert_ne(general_result["setup_hash"], control_result["setup_hash"],
		"two real unlocked world builds must produce distinct setup identities")
	assert_eq(general_result["setup_preview"]["world_identity"]["world_character_id"],
		control_result["setup_preview"]["world_identity"]["world_character_id"],
		"both real builds belong to the same canonical world character")
	assert_ne(general_result["setup_preview"]["world_identity"]["selected_loadout_id"],
		control_result["setup_preview"]["world_identity"]["selected_loadout_id"])
	assert_eq(_content_hash(), content_before,
		"inspection must not mutate shared scenario, ruleset, deck or skill Resources")
	assert_eq(StateHash.of(general), general_before,
		"preview construction must leave the current-HP world state unchanged")
	assert_true(SkeletonGameState.is_valid(control))


func test_real_duel_previews_compare_both_builds_to_their_candidate_decks() -> void:
	var baseline := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	baseline["player"]["stats"]["hp"] = 83
	var control := _unlocked_control_state()
	control["player"]["stats"]["hp"] = 83
	assert_true(SkeletonGameState.is_valid(baseline))
	assert_true(SkeletonGameState.is_valid(control))

	var candidate_content: Variant = CandidateContentLoader.load_directory(B01_EXPERIMENT_DIR)
	assert_not_null(candidate_content)
	if candidate_content == null:
		return
	var cases: Array[Dictionary] = [
		{"state": baseline, "loadout_id": GENERAL_BUILD,
			"scenario_id": "rt.scenario.b01_world_duel_baseline_hold_timing"},
		{"state": control, "loadout_id": CONTROL_BUILD,
			"scenario_id": B01_CONTROL_SCENARIO},
	]
	var skill_catalog := _load_skill_candidate_catalog()
	var deck_catalog := _load_deck_candidate_catalog()
	var inspections: Array[Dictionary] = []
	var source_setup_hashes: Array[String] = []
	for case: Dictionary in cases:
		var world_state: Dictionary = case["state"]
		var world_hash_before := StateHash.of(world_state)
		var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(world_state, _item_defs)
		assert_not_null(source_setup)
		if source_setup == null:
			continue
		var source_setup_hash_before := StateHash.of(source_setup.to_dict())
		var inspected := WorldSparringMapper.inspect_duel(world_state, source_setup,
			_legacy_libs, _item_defs, String(_rt_content["content_hash"]), skill_catalog,
			deck_catalog)
		assert_false(inspected["ok"],
			"the comparison records source identity without authorizing an incomplete battle")
		var preview: Dictionary = inspected["setup_preview"]
		assert_eq(String(preview["world_identity"]["selected_loadout_id"]),
			String(case["loadout_id"]))
		assert_eq(int(preview["rt_actor_stat_preview"]["hp"]), 83,
			"both candidate comparisons retain the same current world HP")
		assert_eq(String(preview["source_encounter_id"]), "encounter.qinghe.duel_rival")
		assert_eq(String(preview["source_topology_id"]), "topology.arena.narrow_alley")
		var player_deck_pin: Dictionary = preview["rt_deck_candidate_preview"]
		var rival_deck_pin: Dictionary = preview["opponent_preview"]["rt_deck_candidate_preview"]
		assert_eq(player_deck_pin["source_loadout_id"], String(case["loadout_id"]))
		assert_eq(rival_deck_pin["source_loadout_id"], "npc.qinghe.rival")
		assert_eq(StateHash.of(world_state), world_hash_before,
			"duel inspection cannot mutate the canonical world state")
		assert_eq(StateHash.of(source_setup.to_dict()), source_setup_hash_before,
			"duel inspection cannot mutate the assembled source encounter")
		source_setup_hashes.append(source_setup_hash_before)

		var begun: Variant = CandidateBattleFactory.begin(candidate_content,
			String(case["scenario_id"]), "rt.battle.b01_two_build_compare", 71000)
		assert_typeof(begun, TYPE_DICTIONARY)
		if typeof(begun) != TYPE_DICTIONARY:
			continue
		var candidate_state: Dictionary = begun
		var player_slots: Array = preview["world_loadout"]["slots"]
		assert_eq(_candidate_skill_multiset(candidate_state, "world_player"),
			_candidate_skill_multiset_from_source_slots(player_slots),
			"the experiment deck must contain exactly two candidates per selected source slot")
		var rival_slots: Array = preview["opponent_preview"]["world_loadout"]["slots"]
		assert_eq(_candidate_skill_multiset(candidate_state, "rival"),
			_candidate_skill_multiset_from_source_slots(rival_slots),
			"the rival deck must match its two authored source slots without extra cards")
		var runtime_scenario: RtScenarioDef = candidate_content["scenarios"][
			String(case["scenario_id"])]
		var runtime_units: Array = runtime_scenario.to_dict()["units"]
		var runtime_deck_ids: Dictionary = {}
		for unit_value: Variant in runtime_units:
			var unit: Dictionary = unit_value
			runtime_deck_ids[String(unit["unit_id"])] = String(unit["deck_id"])
		var runtime_player_deck: RtDeckDef = candidate_content["decks"][
			String(runtime_deck_ids["world_player"])]
		var runtime_rival_deck: RtDeckDef = candidate_content["decks"][
			String(runtime_deck_ids["rival"])]
		assert_eq(_card_bindings(runtime_player_deck.cards),
			_card_bindings(player_deck_pin["candidate_deck"]["cards"]),
			"the detached runtime player deck must match its source-mapped skill and target bindings")
		assert_eq(_card_bindings(runtime_rival_deck.cards),
			_card_bindings(rival_deck_pin["candidate_deck"]["cards"]),
			"the detached runtime rival deck must match its source-mapped skill and target bindings")
		inspections.append(inspected)

	assert_eq(inspections.size(), 2,
		"the baseline and unlocked control build must both reach the same comparison")
	assert_eq(source_setup_hashes.size(), 2)
	if inspections.size() != 2 or source_setup_hashes.size() != 2:
		return
	var baseline_preview: Dictionary = inspections[0]["setup_preview"]
	var control_preview: Dictionary = inspections[1]["setup_preview"]
	assert_ne(source_setup_hashes[0], source_setup_hashes[1],
		"the real encounter snapshots pin their selected baseline/control loadouts")
	assert_ne(inspections[0]["setup_hash"], inspections[1]["setup_hash"],
		"the pair setup identity changes when the real player build changes")
	assert_ne(baseline_preview["participant_setup_hashes"]["world_player"],
		control_preview["participant_setup_hashes"]["world_player"])
	assert_eq(baseline_preview["participant_setup_hashes"]["world_rival"],
		control_preview["participant_setup_hashes"]["world_rival"],
		"the same authored rival keeps the same independent participant setup pin")
	assert_eq(baseline_preview["opponent_preview"]["world_identity"],
		control_preview["opponent_preview"]["world_identity"])
	assert_eq(baseline_preview["opponent_preview"]["world_loadout"],
		control_preview["opponent_preview"]["world_loadout"])
	assert_eq(baseline_preview["rt_actor_stat_preview"],
		control_preview["rt_actor_stat_preview"],
		"selecting the learned control build does not invent different world stats")
	assert_eq(baseline_preview["world_identity"]["world_character_id"],
		control_preview["world_identity"]["world_character_id"])
	assert_ne(baseline_preview["world_identity"]["selected_loadout_id"],
		control_preview["world_identity"]["selected_loadout_id"])


func test_detached_candidate_factory_maps_current_hp_and_equipment_with_separate_setup_hash() -> void:
	var state := _unlocked_control_state()
	state["player"]["stats"]["hp"] = 83
	state["inventory"]["owned"][UNSUPPORTED_EFFECT_ACCESSORY] = 1
	var accessory: LtItemDef = _item_defs[UNSUPPORTED_EFFECT_ACCESSORY]
	var equip_deltas: Variant = LtLootLedger.equip(state, accessory, "accessory")
	assert_not_null(equip_deltas)
	if equip_deltas == null:
		return
	state = Reducer.apply(state, equip_deltas as Array) as Dictionary
	state["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 17
	assert_true(SkeletonGameState.is_valid(state))
	var world_hash := StateHash.of(state)
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, _item_defs)
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var source_encounter_hash := StateHash.of(source_setup.to_dict())
	var inspection := WorldSparringMapper.inspect_duel(state, source_setup, _legacy_libs,
		_item_defs, String(_rt_content["content_hash"]), _load_skill_candidate_catalog(),
		_load_deck_candidate_catalog())
	assert_false(inspection["ok"], "the detached candidate must not clear the source-geometry gate")
	assert_true(_has_reason(inspection, "unmapped_world_topology", "topology.arena.narrow_alley"))
	var preview: Dictionary = inspection["setup_preview"]
	var player_preview: Dictionary = preview["rt_actor_stat_preview"]
	var rival_preview: Dictionary = preview["opponent_preview"]["rt_actor_stat_preview"]
	assert_eq(int(player_preview["speed"]), 11,
		"Beiming changes the actor speed without changing the source speed reference")
	assert_eq(int(preview["duel_ruleset_requirements"]["action_speed_reference"]), 14,
		"the duel pins the fixed Chen Yu source reference, not equipment-adjusted speed")
	var candidate_content: Dictionary = CandidateContentLoader.load_directory(B01_EXPERIMENT_DIR)
	assert_false(candidate_content.is_empty())
	if candidate_content.is_empty():
		return
	var candidate_content_hash := String(candidate_content["content_hash"])
	var base_scenario: RtScenarioDef = candidate_content["scenarios"][B01_CONTROL_SCENARIO]
	var selected_ruleset: RtRulesetDef = candidate_content["rulesets"][base_scenario.ruleset_id]
	assert_true(WorldCandidateFactory._ruleset_matches_duel_requirements(selected_ruleset,
		preview["duel_ruleset_requirements"]),
		"the loaded detached ruleset satisfies the source-pinned duel requirements")
	var base_scenario_hash := StateHash.of(base_scenario.to_dict())
	var missing_replacement_data := base_scenario.to_dict()
	missing_replacement_data["id"] = "rt.scenario.b01_unregistered_overlay"
	var missing_replacement_hash := StateHash.of(missing_replacement_data)
	var unregistered_state: Variant = CandidateBattleFactory.begin_with_scenario(candidate_content,
		missing_replacement_data, "rt.battle.b01_unregistered_overlay", 71000)
	assert_push_error("dynamic scenario must replace an existing scenario id")
	assert_null(unregistered_state,
		"the public dynamic factory must reject a scenario id outside the validated bundle")
	assert_eq(StateHash.of(missing_replacement_data), missing_replacement_hash,
		"failed dynamic construction must not mutate the caller's scenario snapshot")
	assert_eq(String(candidate_content["content_hash"]), candidate_content_hash,
		"failed dynamic construction must not mutate static content identity")

	var begun := WorldCandidateFactory.begin(inspection, B01_CONTROL_SCENARIO,
		"rt.battle.b01_source_setup_candidate", 71000)
	assert_true(bool(begun.get("ok", false)), String(begun.get("reason", "")))
	if not bool(begun.get("ok", false)):
		return
	assert_true(bool(begun["candidate_only"]))
	assert_false(bool(begun["world_entry_allowed"]))
	assert_eq(String(begun["content_hash"]), candidate_content_hash,
		"the static experiment content hash stays separate from dynamic world values")
	assert_eq(int(begun["mapping_version"]), WorldSparringMapper.MAPPING_VERSION)
	assert_true(_is_sha256(String(begun["setup_hash"])))
	assert_eq(int(begun["setup_snapshot"]["legacy_turn_ticks"]), 30,
		"the detached source-turn candidate pins the selected 30 RT tick interval")
	assert_eq(String(begun["setup_snapshot"]["base_scenario_hash"]), base_scenario_hash)
	var candidate_state: Dictionary = begun["state"]
	assert_eq(int(candidate_state["ruleset"]["legacy_turn_ticks"]), 30,
		"Qi regeneration and any enabled Jin’gang toughness decay share the candidate cadence")
	assert_eq(int(candidate_state["ruleset"]["action_speed_reference"]), 14)
	var player_actor: Dictionary = candidate_state["actors"]["world_player"]
	var rival_actor: Dictionary = candidate_state["actors"]["rival"]
	assert_eq(player_actor["stats"], player_preview,
		"candidate initial stats use current HP, the persistent HP cap, effective equipment and mapped poise")
	assert_eq(int(player_actor["stats"]["hp"]), 83)
	assert_eq(int(player_actor["stats"]["hp_max"]), SkeletonGameState.player_hp_max(state))
	assert_eq(int(preview["player_current_qi"]), 17,
		"the setup pin carries the durable world Qi resource")
	assert_eq(int(player_actor["stats"]["qi"]), 17,
		"the detached actor starts with saved current Qi")
	assert_eq(int(player_actor["stats"]["qi_max"]), 60,
		"current Qi loss does not shrink the unchanged inner cap")
	assert_eq(int(player_actor["stats"]["attack"]),
		floori(float(state["player"]["stats"]["attack"] + 6) / 5.0),
		"Beiming's real attack augmentation is projected once before fixed-median mapping")
	assert_eq(int(player_actor["stats"]["speed"]), 11,
		"the candidate retains Beiming's equipment-adjusted source speed")
	assert_eq(player_actor["hit_effects"], preview["rt_hit_effect_preview"])
	assert_eq(int(player_actor["qi_regen_per_legacy_turn"]),
		int(preview["rt_legacy_turn_profile"]["qi_regen_per_legacy_turn"]))
	assert_eq(int(player_actor["qi_regen_per_legacy_turn"]), 6)
	assert_eq(int(rival_actor["qi_regen_per_legacy_turn"]), 5)
	assert_eq(rival_actor["stats"], rival_preview,
		"rival hp_max uses the legacy BattleAssembler source mapping")
	assert_eq(int(rival_actor["stats"]["hp_max"]),
		maxi(int(preview["opponent_preview"]["source_stats"]["hp"]), 1))
	assert_eq(String(candidate_state["content_hash"]), candidate_content_hash)
	assert_eq(StateHash.of(base_scenario.to_dict()), base_scenario_hash,
		"candidate construction does not mutate its static source scenario")
	assert_eq(String(begun["setup_snapshot"]["source_world_hash"]), world_hash)
	assert_eq(StateHash.of(state), world_hash, "candidate construction leaves the world save unchanged")
	assert_eq(StateHash.of(source_setup.to_dict()), source_encounter_hash,
		"candidate construction leaves the assembled source encounter unchanged")
	var candidate_content_after: Dictionary = CandidateContentLoader.load_directory(B01_EXPERIMENT_DIR)
	assert_eq(String(candidate_content_after["content_hash"]), candidate_content_hash,
		"candidate setup overlays do not alter the static experiment content")
	assert_eq(StateHash.of((candidate_content_after["scenarios"][B01_CONTROL_SCENARIO] as RtScenarioDef).to_dict()),
		base_scenario_hash)
	var stricter_inspection: Dictionary = inspection.duplicate(true)
	var stricter_preview: Dictionary = stricter_inspection["setup_preview"]
	stricter_preview["duel_ruleset_requirements"]["qi_cap_min"] = selected_ruleset.qi_cap + 1
	stricter_inspection["setup_hash"] = StateHash.of(stricter_preview)
	var rejected := WorldCandidateFactory.begin(stricter_inspection, B01_CONTROL_SCENARIO,
		"rt.battle.b01_source_ruleset_cap_drift", 71000)
	assert_false(bool(rejected.get("ok", false)),
		"the detached begin path must reject a source pin the loaded ruleset cannot satisfy")
	assert_eq(String(rejected.get("reason", "")),
		"B01 experiment ruleset differs from the source-pinned duel requirements")
	var missing_regen_inspection: Dictionary = inspection.duplicate(true)
	var missing_regen_preview: Dictionary = missing_regen_inspection["setup_preview"]
	missing_regen_preview["opponent_preview"].erase("rt_legacy_turn_profile")
	missing_regen_inspection["setup_hash"] = StateHash.of(missing_regen_preview)
	var missing_regen := WorldCandidateFactory.begin(missing_regen_inspection,
		B01_CONTROL_SCENARIO, "rt.battle.b01_missing_rival_regen", 71000)
	assert_false(bool(missing_regen.get("ok", false)),
		"the exact duel must retain both source-pinned Qi regeneration profiles")
	assert_eq(String(missing_regen.get("reason", "")),
		"B01 source-turn candidate profile is incomplete")
	assert_eq(StateHash.of(state), world_hash)
	assert_eq(StateHash.of(source_setup.to_dict()), source_encounter_hash)

	var full_health := _unlocked_control_state()
	var full_health_setup: EncounterSetup = SkeletonMain.menu_battle_setup(full_health, _item_defs)
	var full_health_inspection := WorldSparringMapper.inspect_duel(full_health, full_health_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]),
		_load_skill_candidate_catalog(), _load_deck_candidate_catalog())
	var full_health_candidate := WorldCandidateFactory.begin(full_health_inspection,
		B01_CONTROL_SCENARIO, "rt.battle.b01_source_setup_candidate_full_health", 71000)
	assert_true(bool(full_health_candidate.get("ok", false)),
		String(full_health_candidate.get("reason", "")))
	if bool(full_health_candidate.get("ok", false)):
		assert_eq(String(full_health_candidate["content_hash"]), candidate_content_hash)
		assert_ne(String(full_health_candidate["setup_hash"]), String(begun["setup_hash"]),
			"the setup hash changes with current HP/equipment while static content identity stays fixed")


func test_detached_duel_ruleset_rejects_schema_valid_policy_drift() -> void:
	var state := _unlocked_control_state()
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, _item_defs)
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var inspection := WorldSparringMapper.inspect_duel(state, source_setup, _legacy_libs,
		_item_defs, String(_rt_content["content_hash"]), _load_skill_candidate_catalog(),
		_load_deck_candidate_catalog())
	var requirements: Dictionary = inspection["setup_preview"]["duel_ruleset_requirements"]
	var content: Dictionary = CandidateContentLoader.load_directory(B01_EXPERIMENT_DIR)
	assert_false(content.is_empty())
	if content.is_empty():
		return
	var scenario: RtScenarioDef = content["scenarios"][B01_CONTROL_SCENARIO]
	var source_ruleset: RtRulesetDef = content["rulesets"][scenario.ruleset_id]
	assert_true(WorldCandidateFactory._ruleset_matches_duel_requirements(source_ruleset,
		requirements))
	var source_data := source_ruleset.to_dict()
	var lower_cap: Dictionary = source_data.duplicate(true)
	lower_cap["qi_cap"] = int(requirements["qi_cap_min"]) - 1
	var no_hit_gate: Dictionary = source_data.duplicate(true)
	no_hit_gate["hit_chance_policy"] = "none"
	var no_speed_gate: Dictionary = source_data.duplicate(true)
	no_speed_gate["action_speed_policy"] = "none"
	no_speed_gate["action_speed_reference"] = 0
	var wrong_speed_reference: Dictionary = source_data.duplicate(true)
	wrong_speed_reference["action_speed_reference"] = 11
	var wrong_turn_cadence: Dictionary = source_data.duplicate(true)
	wrong_turn_cadence["legacy_turn_ticks"] = 31
	var missing_effect: Dictionary = source_data.duplicate(true)
	var required_effect_kinds: Array = requirements["enabled_effect_kinds"]
	assert_false(required_effect_kinds.is_empty())
	if required_effect_kinds.is_empty():
		return
	var effect_to_remove := String(required_effect_kinds[0])
	var drifted_effect_kinds: Array = missing_effect["enabled_effect_kinds"]
	drifted_effect_kinds.erase(effect_to_remove)
	var older_schema: Dictionary = source_data.duplicate(true)
	older_schema["schema_version"] = 7
	older_schema.erase("legacy_turn_ticks")
	var drifts := [
		{"name": "qi cap", "data": lower_cap},
		{"name": "hit chance", "data": no_hit_gate},
		{"name": "action speed", "data": no_speed_gate},
		{"name": "speed reference", "data": wrong_speed_reference},
		{"name": "source turn cadence", "data": wrong_turn_cadence},
		{"name": "required effect", "data": missing_effect},
		{"name": "schema version", "data": older_schema},
	]
	for drift: Dictionary in drifts:
		var parsed: RtRulesetDef = RtRulesetDef.from_dict(drift["data"])
		assert_not_null(parsed, "%s drift must be a valid RT ruleset" % drift["name"])
		if parsed != null:
			assert_false(WorldCandidateFactory._ruleset_matches_duel_requirements(parsed,
				requirements), "%s drift must fail source pins" % drift["name"])
	assert_false(WorldCandidateFactory._ruleset_matches_duel_requirements(source_ruleset, {}),
		"missing source requirements cannot authorize a detached duel")
	assert_true(WorldCandidateFactory._ruleset_matches_duel_requirements(source_ruleset,
		requirements), "drift probes do not mutate the loaded ruleset")


func test_detached_candidate_factory_rejects_skill_definition_drift() -> void:
	var state := _unlocked_control_state()
	var world_hash := StateHash.of(state)
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, _item_defs)
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var source_setup_hash := StateHash.of(source_setup.to_dict())
	var inspection := WorldSparringMapper.inspect_duel(state, source_setup, _legacy_libs,
		_item_defs, String(_rt_content["content_hash"]), _load_skill_candidate_catalog(),
		_load_deck_candidate_catalog())
	var content: Dictionary = CandidateContentLoader.load_directory(B01_EXPERIMENT_DIR)
	assert_false(content.is_empty())
	if content.is_empty():
		return
	var scenario: RtScenarioDef = content["scenarios"][B01_CONTROL_SCENARIO]
	var player_unit: Dictionary = {}
	for unit_value: Variant in scenario.units:
		if String((unit_value as Dictionary).get("unit_id", "")) == "world_player":
			player_unit = unit_value as Dictionary
			break
	assert_false(player_unit.is_empty())
	if player_unit.is_empty():
		return
	var preview: Dictionary = inspection["setup_preview"]
	assert_true(WorldCandidateFactory._scenario_skills_match(player_unit, preview,
		content["decks"], content["skills"], content["rulesets"]),
		"the loaded experiment skill definitions match the source-pinned control build")
	var drifted_skills: Dictionary = content["skills"].duplicate()
	var source_skill: RtSkillDef = drifted_skills["rt.skill.world_candidate_leiyin_quan"]
	var drifted_skill_data := source_skill.to_dict()
	drifted_skill_data["damage"] = int(drifted_skill_data["damage"]) + 1
	var ruleset: RtRulesetDef = content["rulesets"][scenario.ruleset_id]
	var drifted_skill: RtSkillDef = RtSkillDef.from_dict(drifted_skill_data, ruleset)
	assert_not_null(drifted_skill)
	if drifted_skill == null:
		return
	drifted_skills[drifted_skill.id] = drifted_skill
	assert_false(WorldCandidateFactory._scenario_skills_match(player_unit, preview,
		content["decks"], drifted_skills, content["rulesets"]),
		"a schema-valid experiment skill with different damage must fail the source comparison")
	assert_true(WorldCandidateFactory._scenario_skills_match(player_unit, preview,
		content["decks"], content["skills"], content["rulesets"]),
		"the drift probe must not mutate the loaded content")

	var drifted_inspection: Dictionary = inspection.duplicate(true)
	var drifted_preview: Dictionary = drifted_inspection["setup_preview"]
	var leiyin_profile: Dictionary = drifted_preview[
		"rt_skill_candidate_profile_preview"]["skill.fist.leiyin_quan"]
	leiyin_profile["candidate_skill"]["damage"] = int(
		leiyin_profile["candidate_skill"]["damage"]) + 1
	drifted_inspection["setup_hash"] = StateHash.of(drifted_preview)
	var rejected := WorldCandidateFactory.begin(drifted_inspection, B01_CONTROL_SCENARIO,
		"rt.battle.b01_skill_profile_drift", 71000)
	assert_false(bool(rejected.get("ok", false)))
	assert_eq(String(rejected.get("reason", "")),
		"B01 experiment skill definitions differ from the source-matched candidate profiles")
	assert_eq(StateHash.of(state), world_hash)
	assert_eq(StateHash.of(source_setup.to_dict()), source_setup_hash)


func test_duel_preview_pins_player_and_authored_rival_as_distinct_participants() -> void:
	var general := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	general["player"]["stats"]["hp"] = 83
	var general_before := StateHash.of(general)
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(general, _item_defs)
	assert_not_null(source_setup, "the source setup must use Main's current Qinghe rival assembly")
	if source_setup == null:
		return
	var source_setup_before := StateHash.of(source_setup.to_dict())
	var content_before := _content_hash()
	var inspected := WorldSparringMapper.inspect_duel(general, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]))
	assert_false(inspected["ok"], "source identities do not authorize an incomplete RT setup")
	var preview: Dictionary = inspected["setup_preview"]
	var player_identity: Dictionary = preview["world_identity"]
	var opponent: Dictionary = preview["opponent_preview"]
	var opponent_identity: Dictionary = opponent["world_identity"]
	assert_eq(preview["skill_range_mapping_policy"]["id"], WorldSparringMapper.RANGE_MAPPING_POLICY)
	assert_eq(opponent["skill_range_mapping_policy"], preview["skill_range_mapping_policy"],
		"both participant previews must pin the selected range interpretation")
	assert_eq(preview["source_encounter_id"], "encounter.qinghe.duel_rival")
	assert_eq(preview["source_topology_id"], "topology.arena.narrow_alley")
	assert_eq(player_identity["world_character_id"], SkeletonGameState.PLAYER_LOADOUT)
	assert_eq(opponent_identity["world_character_id"], "npc.qinghe.rival")
	assert_ne(player_identity["world_character_id"], opponent_identity["world_character_id"],
		"the source encounter must pin two actual character identities")
	assert_eq(player_identity["rt_actor_id"], "world_player")
	assert_eq(opponent_identity["rt_actor_id"], "world_rival")
	assert_eq(preview["rt_content_hash"], opponent["rt_content_hash"],
		"both participant pins must reference the exact same static RT content")
	var role_mapping: Dictionary = preview["rt_target_role_mapping"]
	assert_eq(role_mapping["policy"], WorldSparringMapper.TARGET_ROLE_MAPPING_POLICY)
	assert_eq(role_mapping["source_path"], "EncounterSetup.units[].roles")
	assert_eq(role_mapping["rt_field"], "RtScenarioDef.units[].target_roles")
	assert_eq(role_mapping["actors"]["world_player"]["source_roles"], [])
	assert_eq(role_mapping["actors"]["world_player"]["rt_target_roles"], [])
	assert_eq(role_mapping["actors"]["world_rival"]["source_roles"], [])
	assert_eq(role_mapping["actors"]["world_rival"]["rt_target_roles"], [])
	assert_eq(preview["source_target_roles"], [])
	assert_eq(opponent["source_target_roles"], [])
	var liuye_target_preview: Dictionary = {}
	for target_value: Variant in preview["rt_skill_target_preview"]:
		var target_entry: Dictionary = target_value
		if String(target_entry["skill_id"]) == "skill.hidden_weapon.liuye_feidao":
			liuye_target_preview = target_entry
			break
	assert_false(liuye_target_preview.is_empty())
	assert_eq(liuye_target_preview["candidate"]["role_mapping_status"],
		WorldSparringMapper.TARGET_ROLE_MAPPING_POLICY)
	assert_eq(liuye_target_preview["candidate"]["role_eligible_opponent_actor_ids"], [],
		"the authored duel has no controller role, so priority_controller has no eligible target")
	assert_eq(liuye_target_preview["status"], "source_target_mapped_exact_duel")
	assert_eq(liuye_target_preview["candidate"]["selection_mapping_status"],
		WorldSparringMapper.SINGLE_OPPONENT_TARGET_MAPPING_POLICY)
	assert_false(_has_reason(inspected, "unmapped_world_target_rule",
		"skill.hidden_weapon.liuye_feidao"),
		"source roles and a one-opponent roster map the priority-controller target identity")
	assert_false(_has_reason(inspected, "unmapped_world_target_rule",
		"skill.palm.hantan_zhang"),
		"one-opponent nearest selection has no ranking ambiguity")
	assert_false(_has_reason(inspected, "unmapped_world_poise", "player"),
		"the exact 1v1 uses the owner-selected candidate scale without claiming a world poise source")
	assert_false(_has_reason(inspected, "unmapped_world_poise", "npc.qinghe.rival"),
		"the exact rival uses its separate candidate poise value")
	assert_eq(preview["duel_poise_mapping_policy"]["policy"],
		WorldSparringMapper.DUEL_POISE_MAPPING_POLICY)
	assert_eq(preview["duel_poise_mapping_policy"]["status"],
		"owner_selected_candidate_tuning_value")
	assert_eq(preview["duel_poise_mapping_policy"]["source"],
		"poise is absent from world character stats and EncounterSetup; values are not world-derived")
	assert_eq(preview["rt_actor_stat_preview"]["poise"], 40)
	assert_eq(preview["rt_actor_stat_preview"]["poise_max"], 40)
	assert_eq(preview["poise_mapping_candidate"]["actor_id"], "world_player")
	assert_eq(opponent["rt_actor_stat_preview"]["poise"], 35)
	assert_eq(opponent["rt_actor_stat_preview"]["poise_max"], 35)
	assert_eq(opponent["poise_mapping_candidate"]["actor_id"], "world_rival")
	assert_eq(preview["duel_poise_mapping_policy"]["actors"]["world_player"]["poise"], 40)
	assert_eq(preview["duel_poise_mapping_policy"]["actors"]["world_rival"]["poise"], 35)
	assert_eq(preview["duel_ruleset_requirements"]["qi_cap_min"], 60)
	assert_eq(preview["duel_ruleset_requirements"]["enabled_effect_kinds"],
		["action_delay", "shield_on_hit"],
		"the shared duel ruleset includes both source loadouts' mapped passive and skill effects")
	assert_eq(preview["duel_ruleset_requirements"]["minimum_ruleset_schema_version"], 8)
	assert_eq(preview["duel_ruleset_requirements"]["legacy_turn_ticks"], 30)
	assert_eq(preview["legacy_turn_effects_mapping_policy"]["policy"],
		WorldSparringMapper.LEGACY_TURN_EFFECT_MAPPING_POLICY)
	assert_eq(preview["legacy_turn_effects_mapping_policy"]["status"],
		"candidate_only_pinned")
	assert_eq(preview["legacy_turn_effects_mapping_policy"]["actors"]["world_player"]["source_qi_regen"], 6)
	assert_eq(preview["legacy_turn_effects_mapping_policy"]["actors"]["world_rival"]["source_qi_regen"], 5)
	assert_eq(preview["rt_legacy_turn_profile"], {
		"source_unit_id": "player", "source_qi_regen": 6,
		"qi_regen_per_legacy_turn": 6, "legacy_turn_ticks": 30,
		"status": "candidate_only_pinned"})
	assert_eq(opponent["rt_legacy_turn_profile"], {
		"source_unit_id": "rival", "source_qi_regen": 5,
		"qi_regen_per_legacy_turn": 5, "legacy_turn_ticks": 30,
		"status": "candidate_only_pinned"})
	var duel_candidate: Variant = CandidateContentLoader.load_directory(B01_EXPERIMENT_DIR)
	assert_not_null(duel_candidate,
		"the detached duel must load the same source-turn cadence as the mapper preview")
	if duel_candidate == null:
		return
	var duel_ruleset: RtRulesetDef = duel_candidate["rulesets"][
		"rt.ruleset.b01_world_duel_playtest_v1"]
	assert_eq(duel_ruleset.schema_version, 8)
	assert_eq(duel_ruleset.legacy_turn_ticks,
		preview["duel_ruleset_requirements"]["legacy_turn_ticks"])
	var duel_state: Variant = CandidateBattleFactory.begin(duel_candidate,
		"rt.scenario.b01_world_duel_baseline_hold_timing",
		"rt.battle.b01_mapper_source_turn_profile", 71000)
	assert_typeof(duel_state, TYPE_DICTIONARY)
	if typeof(duel_state) != TYPE_DICTIONARY:
		return
	assert_eq(int(duel_state["actors"]["world_player"]["qi_regen_per_legacy_turn"]),
		preview["rt_legacy_turn_profile"]["qi_regen_per_legacy_turn"],
		"Chen Yu's detached actor must execute the value shown in the world mapping preview")
	assert_eq(int(duel_state["actors"]["rival"]["qi_regen_per_legacy_turn"]),
		opponent["rt_legacy_turn_profile"]["qi_regen_per_legacy_turn"],
		"the authored rival's detached actor must execute its independent source value")
	assert_false(_has_reason(inspected, "unmapped_world_target_rule",
		"skill.fist.hengsao_qianjun"),
		"the exact duel bounds adjacent-all membership to zero or one opposing actor")
	var sweep_target_preview: Dictionary = {}
	for target_value: Variant in preview["rt_skill_target_preview"]:
		var target_entry: Dictionary = target_value
		if String(target_entry["skill_id"]) == "skill.fist.hengsao_qianjun":
			sweep_target_preview = target_entry
			break
	assert_eq(sweep_target_preview["status"], "source_target_mapped_exact_duel")
	assert_eq(sweep_target_preview["candidate"]["selection_mapping_status"],
		WorldSparringMapper.SINGLE_OPPONENT_ADJACENT_SET_POLICY)
	assert_eq(sweep_target_preview["candidate"]["source_set_bound"],
		"zero_or_one_opponent_in_exact_duel")
	for target_value: Variant in opponent["rt_skill_target_preview"]:
		var target_entry: Dictionary = target_value
		assert_eq(target_entry["status"], "source_target_mapped_exact_duel",
			"both rival nearest selectors map against the one opposing player")
	var participant_hashes: Dictionary = preview["participant_setup_hashes"]
	assert_eq(participant_hashes.keys().size(), 2)
	assert_eq(participant_hashes["world_player"],
		StateHash.of(WorldSparringMapper._player_participant_pin(preview)),
		"the player setup hash must cover its selected range and poise policies")
	assert_eq(participant_hashes["world_rival"],
		StateHash.of(WorldSparringMapper._opponent_participant_pin(opponent)),
		"the rival setup hash must cover its selected range and poise policies")
	var changed_player_poise_preview := preview.duplicate(true)
	(changed_player_poise_preview["rt_actor_stat_preview"] as Dictionary)["poise"] = 41
	assert_ne(participant_hashes["world_player"],
		StateHash.of(WorldSparringMapper._player_participant_pin(changed_player_poise_preview)),
		"changing the selected poise candidate must change the player's participant hash")
	assert_ne(participant_hashes["world_player"], participant_hashes["world_rival"],
		"participant identity, loadout and source stats have independent setup hashes")
	assert_true(_is_sha256(String(participant_hashes["world_player"])))
	assert_true(_is_sha256(String(participant_hashes["world_rival"])))
	assert_eq(opponent["rt_actor_stat_preview"]["hp"], 135)
	assert_eq(opponent["rt_actor_stat_preview"]["qi"], 50)
	assert_eq(opponent["rt_actor_stat_preview"]["attack"], 4)
	assert_eq(opponent["rt_actor_stat_preview"]["defense"], 2)
	assert_eq(opponent["rt_actor_stat_preview"]["speed"], 13,
		"the assembled rival's source speed remains in its independent participant pin")
	assert_eq(opponent["rt_ruleset_requirements"]["action_speed_reference"], 14)
	assert_true(_has_reason(inspected, "unmapped_world_topology", "topology.arena.narrow_alley"),
		"source identity pinning must not imply that the authored topology maps to RT cells")
	var rival_skill_ids: Array[String] = []
	for slot_value: Variant in opponent["world_loadout"]["slots"]:
		var slot: Dictionary = slot_value
		rival_skill_ids.append(String(slot["skill_id"]))
	assert_eq(rival_skill_ids, ["skill.blade.pofeng_dao", "skill.blade.pudao_kan"],
		"the real rival source slots remain ordered and are never replaced by demo cards")
	for rival_skill_id: String in rival_skill_ids:
		assert_true(_has_reason(inspected, "unmapped_world_skill", rival_skill_id,
			WorldSparringMapper.SKILL_PROFILE_BLOCK_DETAIL),
			"the rival blocker must reflect the selected RT cell-range policy")
	assert_true(_has_reason(inspected, "unmapped_rt_deck", "npc.qinghe.rival"))
	assert_eq(StateHash.of(general), general_before,
		"inspecting the pair must leave the canonical world state unchanged")
	assert_eq(StateHash.of(source_setup.to_dict()), source_setup_before,
		"pair preview construction must leave Main's assembled source setup unchanged")
	assert_eq(_content_hash(), content_before,
		"both participant previews must leave the shared RT Resources unchanged")

	var control := _unlocked_control_state()
	var control_setup: EncounterSetup = SkeletonMain.menu_battle_setup(control, _item_defs)
	assert_not_null(control_setup)
	if control_setup == null:
		return
	var control_inspection := WorldSparringMapper.inspect_duel(control, control_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]))
	assert_ne(inspected["setup_hash"], control_inspection["setup_hash"],
		"a different unlocked player build gets a different pair setup hash")
	assert_eq(control_inspection["setup_preview"]["participant_setup_hashes"]["world_rival"],
		participant_hashes["world_rival"],
		"changing the player build does not contaminate the independent rival pin")
	var changed_source_data := source_setup.to_dict()
	for unit_value: Variant in changed_source_data["units"]:
		var unit: Dictionary = unit_value
		if String(unit.get("side", "")) == "enemy":
			var enemy_character: Dictionary = unit["character"]
			var enemy_stats: Dictionary = enemy_character["stats"]
			enemy_stats["hp"] = int(enemy_stats["hp"]) - 1
	var changed_source_setup: EncounterSetup = EncounterSetup.from_dict(changed_source_data)
	assert_not_null(changed_source_setup)
	if changed_source_setup == null:
		return
	var changed_source_inspection := WorldSparringMapper.inspect_duel(general,
		changed_source_setup, _legacy_libs, _item_defs, String(_rt_content["content_hash"]))
	assert_eq(changed_source_inspection["setup_preview"]["participant_setup_hashes"]["world_player"],
		participant_hashes["world_player"],
		"changing rival source HP does not contaminate the independent player pin")
	assert_ne(changed_source_inspection["setup_preview"]["participant_setup_hashes"]["world_rival"],
		participant_hashes["world_rival"],
		"rival source HP changes must be represented in its own participant hash")

	var role_changed_data := source_setup.to_dict()
	for unit_value: Variant in role_changed_data["units"]:
		var unit: Dictionary = unit_value
		if String(unit.get("side", "")) == "enemy":
			(unit["roles"] as Array).append("controller")
	var role_changed_setup: EncounterSetup = EncounterSetup.from_dict(role_changed_data)
	assert_not_null(role_changed_setup)
	if role_changed_setup == null:
		return
	var role_changed_inspection := WorldSparringMapper.inspect_duel(general,
		role_changed_setup, _legacy_libs, _item_defs, String(_rt_content["content_hash"]))
	var role_changed_preview: Dictionary = role_changed_inspection["setup_preview"]
	var role_changed_actors: Dictionary = role_changed_preview["rt_target_role_mapping"]["actors"]
	assert_eq(role_changed_actors["world_rival"]["source_roles"], ["controller"])
	assert_eq(role_changed_actors["world_rival"]["rt_target_roles"], ["controller"],
		"scenario roles must be copied from the exact source encounter unit")
	var role_changed_liuye: Dictionary = {}
	for target_value: Variant in role_changed_preview["rt_skill_target_preview"]:
		var target_entry: Dictionary = target_value
		if String(target_entry["skill_id"]) == "skill.hidden_weapon.liuye_feidao":
			role_changed_liuye = target_entry
			break
	assert_eq(role_changed_liuye["candidate"]["role_eligible_opponent_actor_ids"], ["world_rival"])
	assert_ne(role_changed_preview["participant_setup_hashes"]["world_player"],
		participant_hashes["world_player"],
		"a source controller role changes the player's role-bound target setup")
	assert_ne(role_changed_preview["participant_setup_hashes"]["world_rival"],
		participant_hashes["world_rival"],
		"the rival participant hash pins its own source role list")


func test_source_matched_skill_candidates_are_setup_pinned_and_remain_experiment_only() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player"]["stats"]["hp"] = 83
	var source_before := StateHash.of(state)
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, _item_defs)
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var candidate_catalog := _load_skill_candidate_catalog()
	assert_false(candidate_catalog.is_empty(), "the source-matched detached candidate catalog must load")
	if candidate_catalog.is_empty():
		return
	var content_before := _content_hash()
	var without_candidate_pin := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]))
	var with_candidate_pin := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), candidate_catalog)
	assert_false(without_candidate_pin["ok"])
	assert_false(with_candidate_pin["ok"],
		"experiment skill definitions cannot authorize production battle entry")
	assert_ne(with_candidate_pin["setup_hash"], without_candidate_pin["setup_hash"],
		"the detached setup hash must include the selected candidate profile pins")
	assert_eq(with_candidate_pin["source_hash"], without_candidate_pin["source_hash"],
		"adding candidate evidence cannot alter the canonical world image")
	assert_eq(StateHash.of(state), source_before)
	var preview: Dictionary = with_candidate_pin["setup_preview"]
	var player_profiles: Dictionary = preview["rt_skill_candidate_profile_preview"]
	var player_slots: Array = preview["world_loadout"]["slots"]
	for slot_value: Variant in player_slots:
		var slot: Dictionary = slot_value
		var skill_id := String(slot["skill_id"])
		assert_true(player_profiles.has(skill_id),
			"every selected player slot must resolve to its exact source-backed candidate profile")
		assert_true(_has_reason(with_candidate_pin, "experiment_only_world_skill", skill_id),
			"candidate coverage must remain a gate until runtime content promotion")
		assert_false(_has_reason(with_candidate_pin, "unmapped_world_skill", skill_id),
			"source-matched profiles are pinned rather than mislabeled as missing")
		var candidate_entry: Dictionary = player_profiles[skill_id]
		assert_eq(candidate_entry["status"], "experiment_candidate_only")
		assert_true((candidate_entry["runtime_blockers"] as Array).size() > 0)
		assert_eq(candidate_entry["candidate_skill"]["id"],
			"rt.skill.world_candidate_%s" % skill_id.get_slice(".", skill_id.get_slice_count(".") - 1))
	var opponent: Dictionary = preview["opponent_preview"]
	var opponent_profiles: Dictionary = opponent["rt_skill_candidate_profile_preview"]
	for slot_value: Variant in opponent["world_loadout"]["slots"]:
		var slot: Dictionary = slot_value
		var skill_id := String(slot["skill_id"])
		assert_true(opponent_profiles.has(skill_id),
			"each authored rival slot must pin its source-matched candidate profile")
		assert_true(_has_reason(with_candidate_pin, "experiment_only_world_skill", skill_id))
	assert_true(_has_reason(with_candidate_pin, "unmapped_rt_deck", "npc.qinghe.rival"))
	assert_true(_has_reason(with_candidate_pin, "unmapped_world_topology",
		"topology.arena.narrow_alley"))
	assert_eq(preview["skill_candidate_catalog_pin"]["catalog_id"],
		WorldSparringMapper.SKILL_CANDIDATE_CATALOG_ID)
	assert_true(bool(preview["skill_candidate_catalog_pin"]["not_runtime_content"]))
	assert_eq(preview["rt_content_hash"], String(_rt_content["content_hash"]),
		"candidate profile data stays outside the shared static RT content hash")
	assert_false(_rt_content["skills"].has("rt.skill.world_candidate_hengsao_qianjun"))
	assert_eq(_content_hash(), content_before)

	var altered_catalog := candidate_catalog.duplicate(true)
	var altered_profiles: Array = altered_catalog["profiles"]
	var changed_candidate_id := String(player_slots[0]["skill_id"])
	for profile_value: Variant in altered_profiles:
		var profile: Dictionary = profile_value
		if String(profile.get("source_skill_id", "")) == changed_candidate_id:
			var candidate: Dictionary = profile["candidate_skill"]
			candidate["startup_ticks"] = int(candidate["startup_ticks"]) + 1
			for audit_value: Variant in profile["field_audit"]:
				var audit: Dictionary = audit_value
				if String(audit.get("rt_field", "")) == "startup_ticks/active_ticks/recovery_ticks":
					var timing: Array = audit["candidate_value"]
					timing[0] = int(timing[0]) + 1
					break
			break
	var altered_inspection := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), altered_catalog)
	assert_ne(altered_inspection["setup_hash"], with_candidate_pin["setup_hash"],
		"changing a selected candidate timing value must change the detached setup pin")
	assert_ne(altered_inspection["setup_preview"]["participant_setup_hashes"]["world_player"],
		preview["participant_setup_hashes"]["world_player"],
		"the changed candidate profile must affect its owning participant pin")
	assert_eq(altered_inspection["setup_preview"]["participant_setup_hashes"]["world_rival"],
		preview["participant_setup_hashes"]["world_rival"],
		"an unrelated player timing edit must not contaminate the rival participant pin")
	assert_eq(StateHash.of(state), source_before)
	assert_eq(_content_hash(), content_before)

	var mismatched_catalog := candidate_catalog.duplicate(true)
	for profile_value: Variant in mismatched_catalog["profiles"]:
		var profile: Dictionary = profile_value
		if String(profile.get("source_skill_id", "")) == changed_candidate_id:
			var source_snapshot: Dictionary = profile["source_snapshot"]
			source_snapshot["power"] = int(source_snapshot["power"]) + 5
			break
	var mismatch_inspection := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), mismatched_catalog)
	assert_true(_has_reason(mismatch_inspection, "unmapped_world_skill", changed_candidate_id),
		"a profile whose source snapshot changed must fall back to the missing-profile blocker")
	assert_false(_has_reason(mismatch_inspection, "experiment_only_world_skill", changed_candidate_id),
		"the mapper must not pin a candidate against a different source skill")
	assert_false(mismatch_inspection["setup_preview"]["rt_skill_candidate_profile_preview"]
		.has(changed_candidate_id))

	var changed_skill_raw: Dictionary = (_legacy_libs["skills"][changed_candidate_id] as SkillDef).to_dict()
	changed_skill_raw["display_name"] = String(changed_skill_raw["display_name"]) + "改"
	var renamed_skill: SkillDef = SkillDef.from_dict(changed_skill_raw)
	assert_not_null(renamed_skill)
	if renamed_skill == null:
		return
	var renamed_libs := _legacy_libs.duplicate()
	renamed_libs["skills"] = (_legacy_libs["skills"] as Dictionary).duplicate()
	renamed_libs["skills"][changed_candidate_id] = renamed_skill
	var renamed_inspection := WorldSparringMapper.inspect_duel(state, source_setup,
		renamed_libs, _item_defs, String(_rt_content["content_hash"]), candidate_catalog)
	assert_true(_has_reason(renamed_inspection, "unmapped_world_skill", changed_candidate_id),
		"a stale candidate UI label must fail closed when its source skill is renamed")
	assert_false(_has_reason(renamed_inspection, "experiment_only_world_skill", changed_candidate_id))
	assert_false(renamed_inspection["setup_preview"]["rt_skill_candidate_profile_preview"]
		.has(changed_candidate_id))
	assert_eq(StateHash.of(state), source_before)
	assert_eq(_content_hash(), content_before)


func test_source_matched_deck_candidates_are_setup_pinned_and_remain_experiment_only() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player"]["stats"]["hp"] = 83
	var source_before := StateHash.of(state)
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, _item_defs)
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var skill_catalog := _load_skill_candidate_catalog()
	var deck_catalog := _load_deck_candidate_catalog()
	assert_false(skill_catalog.is_empty())
	assert_false(deck_catalog.is_empty())
	if skill_catalog.is_empty() or deck_catalog.is_empty():
		return
	var content_before := _content_hash()
	var without_deck_pin := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), skill_catalog)
	var with_deck_pin := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), skill_catalog, deck_catalog)
	assert_false(with_deck_pin["ok"], "an experiment deck cannot authorize production entry")
	assert_ne(with_deck_pin["setup_hash"], without_deck_pin["setup_hash"],
		"setup_hash must include exact candidate deck definitions")
	assert_eq(with_deck_pin["source_hash"], without_deck_pin["source_hash"])
	assert_eq(StateHash.of(state), source_before)
	var preview: Dictionary = with_deck_pin["setup_preview"]
	var player_deck_pin: Dictionary = preview["rt_deck_candidate_preview"]
	var rival_preview: Dictionary = preview["opponent_preview"]
	var rival_deck_pin: Dictionary = rival_preview["rt_deck_candidate_preview"]
	assert_eq(player_deck_pin["catalog_id"], WorldSparringMapper.DECK_CANDIDATE_CATALOG_ID)
	assert_eq(player_deck_pin["source_loadout_id"], GENERAL_BUILD)
	assert_eq(player_deck_pin["candidate_deck_id"], "rt.deck.world_candidate_chen_yu")
	assert_eq(player_deck_pin["catalog_ruleset_id"], "rt.ruleset.world_sparring_baseline_v1")
	assert_eq(player_deck_pin["status"], "experiment_candidate_only")
	assert_true(bool(player_deck_pin["not_runtime_content"]))
	assert_true(_is_sha256(String(player_deck_pin["candidate_entry_hash"])))
	assert_eq((player_deck_pin["candidate_deck"]["cards"] as Array).size(), 8)
	assert_eq(_candidate_card_skill_frequencies(player_deck_pin["candidate_deck"]), {
		"rt.skill.world_candidate_liuye_feidao": 2,
		"rt.skill.world_candidate_hengsao_qianjun": 2,
		"rt.skill.world_candidate_hantan_zhang": 2,
		"rt.skill.world_candidate_pofeng_dao": 2,
	}, "Chen Yu's general build keeps two cards per unique source skill")
	assert_eq(rival_deck_pin["source_loadout_id"], "npc.qinghe.rival")
	assert_eq(rival_deck_pin["candidate_deck_id"], "rt.deck.world_candidate_qinghe_rival")
	assert_eq((rival_deck_pin["candidate_deck"]["cards"] as Array).size(), 4)
	assert_eq(_candidate_card_skill_frequencies(rival_deck_pin["candidate_deck"]), {
		"rt.skill.world_candidate_pofeng_dao": 2,
		"rt.skill.world_candidate_pudao_kan": 2,
	}, "the source rival keeps two cards per unique source skill")
	assert_true(_has_reason(with_deck_pin, "experiment_only_world_deck", GENERAL_BUILD),
		"a validated source deck must be identified as experiment-only")
	assert_true(_has_reason(with_deck_pin, "experiment_only_world_deck", "npc.qinghe.rival"))
	assert_false(_has_reason(with_deck_pin, "unmapped_rt_deck", GENERAL_BUILD),
		"a validated candidate deck is no longer mislabeled as unmapped")
	assert_eq(preview["rt_content_hash"], String(_rt_content["content_hash"]))
	assert_eq(_content_hash(), content_before,
		"pinning candidate decks must not mutate the closed static RT bundle")

	var altered_catalog := deck_catalog.duplicate(true)
	for build_value: Variant in altered_catalog["builds"]:
		var build: Dictionary = build_value
		if String(build.get("loadout_id", "")) != GENERAL_BUILD:
			continue
		var deck: Dictionary = build["candidate_deck"]
		var cards: Array = deck["cards"]
		var changed_card: Dictionary = cards[0]
		changed_card["instance_id"] = String(changed_card["instance_id"]) + "_revision"
		break
	var altered_inspection := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), skill_catalog,
		altered_catalog)
	assert_ne(altered_inspection["setup_hash"], with_deck_pin["setup_hash"],
		"changing a selected card instance must change the full setup pin")
	assert_ne(altered_inspection["setup_preview"]["participant_setup_hashes"]["world_player"],
		preview["participant_setup_hashes"]["world_player"])
	assert_ne(altered_inspection["setup_preview"]["rt_deck_candidate_preview"]["candidate_entry_hash"],
		player_deck_pin["candidate_entry_hash"])
	assert_eq(altered_inspection["setup_preview"]["participant_setup_hashes"]["world_rival"],
		preview["participant_setup_hashes"]["world_rival"],
		"the player's selected deck must not contaminate the independent rival pin")
	assert_eq(_content_hash(), content_before)
	assert_eq(StateHash.of(state), source_before)

	var changed_ruleset_catalog := deck_catalog.duplicate(true)
	changed_ruleset_catalog["ruleset_id"] = "rt.ruleset.world_sparring_baseline_v2"
	var changed_ruleset_inspection := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), skill_catalog,
		changed_ruleset_catalog)
	var changed_ruleset_preview: Dictionary = changed_ruleset_inspection["setup_preview"]
	var changed_ruleset_pin: Dictionary = changed_ruleset_preview["rt_deck_candidate_preview"]
	assert_ne(changed_ruleset_pin["candidate_entry_hash"], player_deck_pin["candidate_entry_hash"],
		"the catalog-level ruleset identity must be part of the selected deck provenance hash")

	var mismatched_catalog := deck_catalog.duplicate(true)
	var baseline_entry: Dictionary = mismatched_catalog["builds"][0]
	baseline_entry["source_slot_skill_ids"][0] = "skill.fist.unknown"
	var mismatch_inspection := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), skill_catalog,
		mismatched_catalog)
	assert_true(mismatch_inspection["setup_preview"]["rt_deck_candidate_preview"].is_empty(),
		"a candidate deck with different source slot bindings must not be pinned")
	assert_true(_has_reason(mismatch_inspection, "unmapped_rt_deck", GENERAL_BUILD))

	var policy_drift_catalog := deck_catalog.duplicate(true)
	var policy_drift_cards: Array = policy_drift_catalog["builds"][0]["candidate_deck"]["cards"]
	(policy_drift_cards[2] as Dictionary)["target_policy"] = "lowest_hp_enemy"
	var policy_drift_inspection := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), skill_catalog,
		policy_drift_catalog)
	assert_true(policy_drift_inspection["setup_preview"]["rt_deck_candidate_preview"].is_empty(),
		"candidate card target policies must preserve the selected source target rules")
	assert_true(_has_reason(policy_drift_inspection, "unmapped_rt_deck", GENERAL_BUILD))

	var missing_policy_catalog := deck_catalog.duplicate(true)
	var missing_policy_cards: Array = missing_policy_catalog["builds"][0]["candidate_deck"]["cards"]
	(missing_policy_cards[2] as Dictionary).erase("target_policy")
	var missing_policy_inspection := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), skill_catalog,
		missing_policy_catalog)
	assert_true(missing_policy_inspection["setup_preview"]["rt_deck_candidate_preview"].is_empty(),
		"single-target candidate cards must carry their source-mapped policy explicitly")
	assert_true(_has_reason(missing_policy_inspection, "unmapped_rt_deck", GENERAL_BUILD))

	var opening_core_drift_catalog := deck_catalog.duplicate(true)
	var opening_core_drift_cards: Array = opening_core_drift_catalog["builds"][0]["candidate_deck"]["cards"]
	var first_card: Dictionary = opening_core_drift_cards[0]
	opening_core_drift_cards[0] = opening_core_drift_cards[2]
	opening_core_drift_cards[2] = first_card
	var opening_core_drift_inspection := WorldSparringMapper.inspect_duel(state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]), skill_catalog,
		opening_core_drift_catalog)
	assert_true(opening_core_drift_inspection["setup_preview"]["rt_deck_candidate_preview"].is_empty(),
		"candidate opening core must preserve the first selected source skill")
	assert_true(_has_reason(opening_core_drift_inspection, "unmapped_rt_deck", GENERAL_BUILD))


func test_alternate_build_decks_pin_unique_skills_and_keep_world_entry_closed() -> void:
	var cases: Array[Dictionary] = [
		{"loadout_id": ONESHOT_BUILD,
			"deck_id": "rt.deck.world_candidate_chen_yu_oneshot",
			"source_slot_skill_ids": ["skill.blade.benlei_dao", "skill.palm.hantan_zhang",
				"skill.blade.benlei_dao"], "candidate_card_count": 4,
			"candidate_skill_frequencies": {"rt.skill.world_candidate_benlei_dao": 2,
				"rt.skill.world_candidate_hantan_zhang": 2}},
		{"loadout_id": BREAKOUT_FOCUS_BUILD,
			"deck_id": "rt.deck.world_candidate_chen_yu_breakout_focus",
			"source_slot_skill_ids": ["skill.palm.hantan_zhang", "skill.blade.pofeng_dao",
				"skill.blade.pudao_kan"], "candidate_card_count": 6,
			"candidate_skill_frequencies": {"rt.skill.world_candidate_hantan_zhang": 2,
				"rt.skill.world_candidate_pofeng_dao": 2,
				"rt.skill.world_candidate_pudao_kan": 2}},
		{"loadout_id": CONTROL_BUILD,
			"deck_id": "rt.deck.world_candidate_chen_yu_control",
			"source_slot_skill_ids": ["skill.fist.leiyin_quan", "skill.fist.hengsao_qianjun",
				"skill.palm.hantan_zhang", "skill.blade.pofeng_dao"], "candidate_card_count": 8,
			"candidate_skill_frequencies": {"rt.skill.world_candidate_leiyin_quan": 2,
				"rt.skill.world_candidate_hengsao_qianjun": 2,
				"rt.skill.world_candidate_hantan_zhang": 2,
				"rt.skill.world_candidate_pofeng_dao": 2}},
	]
	var skill_catalog := _load_skill_candidate_catalog()
	var deck_catalog := _load_deck_candidate_catalog()
	for case: Dictionary in cases:
		var loadout_id := String(case["loadout_id"])
		var state := _unlocked_state_for_build(loadout_id)
		assert_true(SkeletonGameState.is_valid(state), "%s must be unlocked through its real manual" % loadout_id)
		var source_before := StateHash.of(state)
		var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, _item_defs)
		assert_not_null(source_setup)
		if source_setup == null:
			continue
		var inspection := WorldSparringMapper.inspect_duel(state, source_setup, _legacy_libs,
			_item_defs, String(_rt_content["content_hash"]), skill_catalog, deck_catalog)
		assert_false(inspection["ok"], "a detached candidate deck cannot authorize world entry")
		var preview: Dictionary = inspection["setup_preview"]
		var deck_pin: Dictionary = preview["rt_deck_candidate_preview"]
		assert_eq(deck_pin["source_loadout_id"], loadout_id)
		assert_eq(deck_pin["candidate_deck_id"], String(case["deck_id"]))
		assert_eq(deck_pin["source_slot_skill_ids"], case["source_slot_skill_ids"])
		assert_eq((deck_pin["candidate_deck"]["cards"] as Array).size(),
			int(case["candidate_card_count"]))
		assert_eq(_candidate_card_skill_frequencies(deck_pin["candidate_deck"]),
			case["candidate_skill_frequencies"],
			"%s keeps two copies per unique source skill" % loadout_id)
		assert_true(_is_sha256(String(deck_pin["candidate_entry_hash"])))
		assert_true(_has_reason(inspection, "experiment_only_world_deck", loadout_id),
			"the source candidate preview remains separate from a production RT deck")
		assert_false(_has_reason(inspection, "unmapped_rt_deck", loadout_id))
		if loadout_id == ONESHOT_BUILD:
			var oneshot_deck: Dictionary = deck_pin["candidate_deck"]
			var oneshot_cards: Array = oneshot_deck["cards"]
			assert_eq((oneshot_cards[0] as Dictionary).get("conditions", []),
				[{"kind": "target_has_status", "status": "status.qinghe.jingang_bufang"}],
				"the mapped card condition must stay bound to the first Benlei source slot")
			assert_eq(preview["rt_passive_reaction"], {
				"source_id": "mindlaw.huiyan_jue", "trigger": "on_battle_start",
				"effect_kind": "guaranteed_crit", "crit_chance_bp": 10000,
				"crit_mult_delta_bp": 10000, "charges_per_battle": 1})
			assert_false(_has_reason(inspection, "unmapped_world_conditions", "skill.blade.benlei_dao"),
				"target_has_status now has an executable, source-pinned RT card gate")
			var requirements: Dictionary = preview["rt_ruleset_requirements"]
			assert_true((requirements["enabled_effect_kinds"] as Array).has("guaranteed_crit"))
		assert_eq(StateHash.of(state), source_before,
			"candidate inspection must leave canonical state unchanged")
		if loadout_id == ONESHOT_BUILD:
			var altered_catalog := deck_catalog.duplicate(true)
			var altered_conditions: Array = []
			for build_value: Variant in altered_catalog["builds"]:
				var build: Dictionary = build_value
				if String(build.get("loadout_id", "")) == ONESHOT_BUILD:
					altered_conditions = build["source_slot_conditions"]
					altered_conditions[0] = []
					break
			var mismatch := WorldSparringMapper.inspect_duel(state, source_setup, _legacy_libs,
				_item_defs, String(_rt_content["content_hash"]), skill_catalog, altered_catalog)
			assert_true(mismatch["setup_preview"]["rt_deck_candidate_preview"].is_empty(),
				"a candidate whose conditional slot provenance changed cannot be pinned")
			var mismatched_card := deck_catalog.duplicate(true)
			for build_value: Variant in mismatched_card["builds"]:
				var build: Dictionary = build_value
				if String(build.get("loadout_id", "")) == ONESHOT_BUILD:
					((build["candidate_deck"]["cards"][0]) as Dictionary)["conditions"] = []
					break
			var card_mismatch := WorldSparringMapper.inspect_duel(state, source_setup, _legacy_libs,
				_item_defs, String(_rt_content["content_hash"]), skill_catalog, mismatched_card)
			assert_true(card_mismatch["setup_preview"]["rt_deck_candidate_preview"].is_empty(),
				"the candidate card condition must match its bound source slot condition")


func test_exact_jingang_permanent_start_status_is_pinned_as_a_detached_candidate() -> void:
	var source_setup := _load_source_jingang_setup()
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var source_setup_hash := StateHash.of(source_setup.to_dict())
	var boss_unit := _source_jingang_unit(source_setup)
	assert_false(boss_unit.is_empty(), "the authored boss unit must be present")
	var skill_catalog := _load_skill_candidate_catalog()
	var deck_catalog := _load_deck_candidate_catalog()
	var inspection := WorldSparringMapper._inspect_source_opponent(boss_unit, source_setup,
		_legacy_libs, _content_hash(), skill_catalog, deck_catalog)
	var preview: Dictionary = inspection["preview"]
	var status_mapping: Dictionary = preview.get("rt_source_status_mapping_preview", {})
	var turn_effect_mapping: Dictionary = preview.get(
		"rt_source_turn_effects_mapping_preview", {})
	var stance_mapping: Dictionary = preview.get("rt_stance_mapping_candidate", {})
	assert_eq(status_mapping.get("policy", ""),
		"source_jingang_permanent_start_status_v1")
	assert_eq(status_mapping.get("status"), "candidate_only_pinned")
	assert_true(status_mapping.get("not_runtime_content", false))
	assert_eq(status_mapping.get("source_status_instance"), {
		"status_id": "status.qinghe.jingang_bufang", "stacks": 1, "duration": -1,
		"source": ""})
	assert_eq(status_mapping.get("rt_actor_fields"), {
		"source_status_ids": ["status.qinghe.jingang_bufang"],
		"element_resists_bp": {"thunder": -10000},
		"flat_damage_reduction": 10,
		"control_toughness_profile": {
			"source_status_id": "status.qinghe.jingang_bufang", "threshold": 100,
			"gain_per_attempt": 40, "decay_per_legacy_turn": 15}})
	assert_eq(status_mapping["rt_requirements"]["legacy_turn_ticks"], 30)
	assert_eq(status_mapping["rt_requirements"]["enabled_effect_kinds"],
		["control_toughness", "elemental_damage", "flat_damage_reduction"])
	assert_eq(preview["rt_ruleset_requirements"]["legacy_turn_ticks"], 30)
	assert_eq(preview["rt_ruleset_requirements"]["minimum_scenario_schema_version"], 9)
	assert_eq(preview["rt_ruleset_requirements"]["enabled_effect_kinds"],
		["control_toughness", "elemental_damage", "flat_damage_reduction"])
	assert_eq(status_mapping["legacy_turn_policy"],
		"control_toughness_decay_uses_30_rt_ticks_per_source_legacy_turn")
	assert_eq(turn_effect_mapping.get("policy", ""),
		"source_qi_regen_legacy_turn_30_rt_ticks_v1")
	assert_eq(turn_effect_mapping.get("status", ""), "candidate_only_pinned")
	assert_true(turn_effect_mapping.get("not_runtime_content", false))
	assert_eq(turn_effect_mapping.get("source_path", ""),
		"EncounterSetup.units[].qi_regen")
	assert_eq(turn_effect_mapping.get("source_qi_regen", -1), 4)
	assert_eq(turn_effect_mapping.get("qi_regen_per_legacy_turn", -1), 4)
	assert_eq(turn_effect_mapping.get("legacy_turn_ticks", 0), 30)
	assert_eq(turn_effect_mapping.get("rt_requirements", {}).get(
		"minimum_scenario_schema_version", 0), 9)
	assert_eq(turn_effect_mapping.get("rt_requirements", {}).get(
		"minimum_ruleset_schema_version", 0), 8)
	assert_eq(turn_effect_mapping.get("rt_requirements", {}).get("legacy_turn_ticks", 0), 30)
	assert_eq(status_mapping["rt_requirements"]["legacy_turn_ticks"],
		turn_effect_mapping["legacy_turn_ticks"],
		"Qi regeneration and Jin’gang control-toughness decay share the selected 30-tick source turn")
	assert_eq(stance_mapping.get("policy", ""),
		WorldSparringMapper.JINGANG_STANCE_MAPPING_POLICY)
	assert_eq(stance_mapping.get("status", ""), "candidate_only_pinned")
	assert_true(stance_mapping.get("not_runtime_content", false))
	assert_true(_is_sha256(String(stance_mapping.get("source_profile_hash", ""))))
	assert_eq(stance_mapping.get("source_stance", ""), "kill")
	assert_eq(stance_mapping.get("legacy_action_priority", []), [
		"no_stance_hidden_rows_for_kill", "source_skill_slots_in_ascending_order",
		"no_stance_fallback_rows_for_kill", "basic_attack_then_move_then_idle"])
	assert_eq(stance_mapping.get("rt_candidate_control_mode", ""), "npc")
	assert_eq(stance_mapping.get("rt_policy_version", ""), RtPolicyRulesScript.VERSION)
	assert_eq(stance_mapping.get("rt_candidate_prepared_card_target_policy", ""), "nearest_enemy")
	assert_eq(stance_mapping.get("rt_stance_divergence_policy", ""),
		WorldSparringMapper.RT_STANCE_DIVERGENCE_POLICY)
	assert_eq(stance_mapping.get("legacy_action_priority_scope", ""),
		"source_provenance_only_for_new_rt_combat")
	assert_eq(stance_mapping.get("behavioral_equivalence", ""), "not_claimed")
	assert_false(_has_reason(inspection, "experiment_only_world_stance", "npc.qinghe.boss_jingang"),
		"ADR-0020 selects the RT NPC policy for new realtime combat")
	assert_eq(status_mapping["lifecycle_policy"],
		"permanent_start_instance_only; generic_status_application_and_expiry_unmapped")
	assert_false(_has_reason(inspection, "unmapped_world_status", "npc.qinghe.boss_jingang"))
	var deck_preview: Dictionary = preview.get("rt_deck_candidate_preview", {})
	assert_eq(deck_preview.get("source_loadout_id", ""), "npc.qinghe.boss_jingang")
	assert_eq(deck_preview.get("source_slot_skill_ids", []), ["skill.blade.pudao_kan"])
	assert_eq(deck_preview.get("candidate_deck_id", ""),
		"rt.deck.world_candidate_jingang_boss")
	assert_eq(deck_preview["candidate_deck"]["cards"].size(), 2)
	assert_eq(_candidate_card_skill_frequencies(deck_preview["candidate_deck"]), {
		"rt.skill.world_candidate_pudao_kan": 2},
		"the Jin'gang candidate keeps two cards for its source skill")
	assert_eq(deck_preview["candidate_deck"]["cards"][0]["instance_id"], "boss_pudao_kan_01")
	assert_true(_is_sha256(String(deck_preview.get("candidate_deck_hash", ""))))
	assert_true(_is_sha256(String(deck_preview.get("candidate_entry_hash", ""))))
	assert_eq(preview["rt_actor_stat_preview"]["poise"], 35)
	assert_eq(preview["rt_actor_stat_preview"]["poise_max"], 35)
	assert_eq(preview["poise_mapping_candidate"]["policy"],
		"owner_selected_jingang_detached_poise_35_v1")
	assert_eq(preview["poise_mapping_candidate"]["status"],
		"owner_selected_candidate_tuning_value")
	assert_false(_has_reason(inspection, "unmapped_world_poise", "npc.qinghe.boss_jingang"),
		"the explicitly pinned 35-point candidate satisfies RT's positive-poise input without claiming a world field")
	assert_true(_has_reason(inspection, "experiment_only_world_deck", "npc.qinghe.boss_jingang"),
		"an experiment-only deck must not clear the production-deck blocker")
	assert_false(_has_reason(inspection, "unmapped_rt_deck", "npc.qinghe.boss_jingang"))
	assert_true(_is_sha256(String(status_mapping.get("source_profile_hash", ""))))
	var participant_pin := WorldSparringMapper._opponent_participant_pin(preview)
	assert_eq(participant_pin.get("rt_source_status_mapping_preview", {}), status_mapping,
		"the independent participant pin must include the source-status mapping")
	assert_eq(participant_pin.get("poise_mapping_candidate", {}),
		preview.get("poise_mapping_candidate", {}),
		"the independent participant pin must include the owner-selected poise tuning")
	assert_eq(participant_pin.get("rt_source_turn_effects_mapping_preview", {}),
		turn_effect_mapping,
		"the independent participant pin must include source Qi regeneration and cadence")
	assert_eq(participant_pin.get("rt_stance_mapping_candidate", {}), stance_mapping,
		"the independent participant pin must include source stance and RT policy assumptions")
	var changed_candidate_preview := preview.duplicate(true)
	var changed_status_mapping: Dictionary = changed_candidate_preview[
		"rt_source_status_mapping_preview"]
	var changed_actor_fields: Dictionary = changed_status_mapping["rt_actor_fields"]
	changed_actor_fields["flat_damage_reduction"] = 11
	assert_ne(StateHash.of(WorldSparringMapper._opponent_participant_pin(changed_candidate_preview)),
		StateHash.of(participant_pin),
		"a mapped status field change must invalidate the participant setup hash")
	var changed_turn_preview := preview.duplicate(true)
	var changed_turn_mapping: Dictionary = changed_turn_preview[
		"rt_source_turn_effects_mapping_preview"]
	changed_turn_mapping["qi_regen_per_legacy_turn"] = 5
	assert_ne(StateHash.of(WorldSparringMapper._opponent_participant_pin(changed_turn_preview)),
		StateHash.of(participant_pin),
		"a source-turn profile change must invalidate the participant setup hash")
	var changed_stance_preview := preview.duplicate(true)
	var changed_stance_mapping: Dictionary = changed_stance_preview["rt_stance_mapping_candidate"]
	changed_stance_mapping["rt_policy_version"] = "rt_policy_changed"
	assert_ne(StateHash.of(WorldSparringMapper._opponent_participant_pin(changed_stance_preview)),
		StateHash.of(participant_pin),
		"an RT policy-version change must invalidate the participant setup hash")
	var boss_loadout_value: Variant = _legacy_libs.get("loadouts", {}).get("npc.qinghe.boss_jingang", null)
	assert_true(boss_loadout_value is LoadoutDef)
	if boss_loadout_value is LoadoutDef:
		var altered_loadout_data: Dictionary = (boss_loadout_value as LoadoutDef).to_dict()
		altered_loadout_data["stance"] = "breakout"
		var altered_loadout := LoadoutDef.from_dict(altered_loadout_data)
		assert_not_null(altered_loadout)
		if altered_loadout != null:
			assert_true(WorldSparringMapper._jingang_kill_stance_candidate(
				boss_unit, source_setup, altered_loadout).is_empty(),
				"the exact Jin’gang stance candidate must fail closed on source stance drift")
		var mismatched_loadout_data: Dictionary = (boss_loadout_value as LoadoutDef).to_dict()
		mismatched_loadout_data["character_id"] = "npc.qinghe.other"
		var mismatched_loadout := LoadoutDef.from_dict(mismatched_loadout_data)
		assert_not_null(mismatched_loadout)
		if mismatched_loadout != null:
			assert_true(WorldSparringMapper._jingang_kill_stance_candidate(
				boss_unit, source_setup, mismatched_loadout).is_empty(),
				"the stance candidate must reject a loadout ID that differs from the encounter unit")
	assert_eq(StateHash.of(source_setup.to_dict()), source_setup_hash,
		"detached status mapping must not mutate the canonical encounter")

	var world_state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var live_route_inspection := WorldSparringMapper.inspect_duel(world_state, source_setup,
		_legacy_libs, _item_defs, _content_hash())
	assert_false(live_route_inspection["ok"],
		"a source-status candidate must not open boss world entry")
	assert_true(_has_reason(live_route_inspection, "unexpected_world_sparring_setup",
		"encounter.qinghe.pareto_boss_control"),
		"inspect_duel must keep its exact voluntary-duel setup gate")


func test_jingang_start_status_candidate_fails_closed_on_instance_or_definition_drift() -> void:
	var source_setup := _load_source_jingang_setup()
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var altered_duration_data := source_setup.to_dict()
	var altered_duration_boss := _source_jingang_unit_from_data(altered_duration_data)
	var altered_duration_character: Dictionary = altered_duration_boss["character"]
	var altered_duration_statuses: Array = altered_duration_character["statuses"]
	(altered_duration_statuses[0] as Dictionary)["duration"] = 3
	var altered_duration_setup := EncounterSetup.from_dict(altered_duration_data)
	assert_not_null(altered_duration_setup)
	if altered_duration_setup == null:
		return
	var duration_result := WorldSparringMapper._inspect_source_opponent(
		_source_jingang_unit(altered_duration_setup), altered_duration_setup,
		_legacy_libs, _content_hash())
	assert_true(duration_result["preview"]["rt_source_status_mapping_preview"].is_empty())
	assert_true(_has_reason(duration_result, "unmapped_world_status", "npc.qinghe.boss_jingang"))

	var extra_status_data := source_setup.to_dict()
	var extra_status_boss := _source_jingang_unit_from_data(extra_status_data)
	var extra_status_character: Dictionary = extra_status_boss["character"]
	(extra_status_character["statuses"] as Array).append({
		"status_id": "status.chill", "stacks": 1, "duration": 2, "source": "skill.test"})
	var extra_status_setup := EncounterSetup.from_dict(extra_status_data)
	assert_not_null(extra_status_setup)
	if extra_status_setup == null:
		return
	var extra_status_result := WorldSparringMapper._inspect_source_opponent(
		_source_jingang_unit(extra_status_setup), extra_status_setup,
		_legacy_libs, _content_hash())
	assert_true(extra_status_result["preview"]["rt_source_status_mapping_preview"].is_empty())
	assert_true(_has_reason(extra_status_result, "unmapped_world_status", "npc.qinghe.boss_jingang"))

	var altered_libraries := _legacy_libs.duplicate()
	var altered_status_defs: Dictionary = (_legacy_libs["statuses"] as Dictionary).duplicate()
	var source_status_def: StatusDef = altered_status_defs["status.qinghe.jingang_bufang"]
	var altered_status_def: StatusDef = StatusDef.from_dict(source_status_def.to_dict())
	assert_not_null(altered_status_def)
	if altered_status_def == null:
		return
	altered_status_def.immune = true
	altered_status_defs["status.qinghe.jingang_bufang"] = altered_status_def
	altered_libraries["statuses"] = altered_status_defs
	var changed_definition_result := WorldSparringMapper._inspect_source_opponent(
		_source_jingang_unit(source_setup), source_setup, altered_libraries, _content_hash())
	assert_true(changed_definition_result["preview"]["rt_source_status_mapping_preview"].is_empty(),
		"an expanded StatusDef combat effect must invalidate this exact candidate")
	assert_true(_has_reason(changed_definition_result, "unmapped_world_status",
		"npc.qinghe.boss_jingang"))


func test_jingang_qi_regen_candidate_tracks_source_and_fails_closed_on_invalid_value() -> void:
	var source_setup := _load_source_jingang_setup()
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var original_unit := _source_jingang_unit(source_setup)
	var changed_source_data := source_setup.to_dict()
	var changed_boss_data := _source_jingang_unit_from_data(changed_source_data)
	changed_boss_data["qi_regen"] = 5
	var changed_setup := EncounterSetup.from_dict(changed_source_data)
	assert_not_null(changed_setup)
	if changed_setup == null:
		return
	var changed_result := WorldSparringMapper._inspect_source_opponent(
		_source_jingang_unit(changed_setup), changed_setup, _legacy_libs, _content_hash())
	var changed_mapping: Dictionary = changed_result["preview"][
		"rt_source_turn_effects_mapping_preview"]
	assert_eq(changed_mapping.get("source_qi_regen", -1), 5)
	assert_eq(changed_mapping.get("qi_regen_per_legacy_turn", -1), 5)
	assert_ne(changed_mapping.get("source_profile_hash", ""), "")
	assert_ne(changed_mapping["source_profile_hash"],
		WorldSparringMapper._jingang_legacy_turn_effect_candidate(
			original_unit, source_setup).get("source_profile_hash", ""))

	var invalid_unit := original_unit.duplicate(true)
	invalid_unit["qi_regen"] = -1
	var invalid_result := WorldSparringMapper._inspect_source_opponent(
		invalid_unit, source_setup, _legacy_libs, _content_hash())
	assert_true(invalid_result["preview"]["rt_source_turn_effects_mapping_preview"].is_empty())
	assert_true(_has_reason(invalid_result, "invalid_world_qi_regen", "boss"))


func test_jingang_mapper_preview_matches_detached_source_statline_playtest() -> void:
	var source_setup := _load_source_jingang_setup()
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var boss_unit := _source_jingang_unit(source_setup)
	var inspection := WorldSparringMapper._inspect_source_opponent(boss_unit, source_setup,
		_legacy_libs, _content_hash(), _load_skill_candidate_catalog(),
		_load_deck_candidate_catalog())
	var preview: Dictionary = inspection.get("preview", {})
	var status_mapping: Dictionary = preview.get("rt_source_status_mapping_preview", {})
	var turn_effect_mapping: Dictionary = preview.get(
		"rt_source_turn_effects_mapping_preview", {})
	var stance_mapping: Dictionary = preview.get("rt_stance_mapping_candidate", {})
	var deck_preview: Dictionary = preview.get("rt_deck_candidate_preview", {})
	assert_false(status_mapping.is_empty(), "the exact source status candidate must be pinned")
	assert_false(turn_effect_mapping.is_empty(), "source Qi regeneration must be pinned")
	assert_false(stance_mapping.is_empty(), "the exact source kill stance treatment must be pinned")
	assert_false(deck_preview.is_empty(), "the exact source deck candidate must be pinned")
	if status_mapping.is_empty() or turn_effect_mapping.is_empty() \
			or stance_mapping.is_empty() or deck_preview.is_empty():
		return

	var detached_content: Variant = CandidateContentLoader.load_directory(
		B01_JINGANG_SOURCE_STATLINE_DIR)
	assert_not_null(detached_content,
		"the detached Jin’gang playtest bundle must pass the normal RT content loader")
	if detached_content == null:
		return
	var scenario: RtScenarioDef = detached_content["scenarios"][B01_JINGANG_SOURCE_STATLINE_SCENARIO]
	var scenario_data := scenario.to_dict()
	var detached_boss: Dictionary = {}
	for unit_value: Variant in scenario_data["units"]:
		var unit: Dictionary = unit_value
		if String(unit.get("unit_id", "")) == B01_JINGANG_ACTOR_ID:
			detached_boss = unit
			break
	assert_false(detached_boss.is_empty(), "the detached scenario must include the mapped Jin’gang actor")
	if detached_boss.is_empty():
		return

	var detached_ruleset: RtRulesetDef = detached_content["rulesets"][scenario.ruleset_id]
	var requirements: Dictionary = status_mapping["rt_requirements"]
	assert_gte(scenario.schema_version, requirements["minimum_scenario_schema_version"])
	assert_gte(detached_ruleset.schema_version, requirements["minimum_ruleset_schema_version"])
	assert_eq(detached_ruleset.legacy_turn_ticks, requirements["legacy_turn_ticks"],
		"the mapper and detached playtest must use the owner-selected source-turn cadence")
	for effect_value: Variant in requirements["enabled_effect_kinds"]:
		assert_true(detached_ruleset.enabled_effect_kinds.has(String(effect_value)),
			"the detached playtest ruleset must enable every mapped status effect")

	var mapped_fields: Dictionary = status_mapping["rt_actor_fields"]
	for field: String in ["source_status_ids", "element_resists_bp", "flat_damage_reduction",
			"control_toughness_profile"]:
		assert_eq(detached_boss.get(field, null), mapped_fields.get(field, null),
			"the detached scenario must carry the mapper’s source-status field %s" % field)
	assert_eq(detached_boss["qi_regen_per_legacy_turn"],
		turn_effect_mapping["qi_regen_per_legacy_turn"])
	assert_eq(detached_boss["qi_regen_per_legacy_turn"], int(boss_unit["qi_regen"]))
	assert_eq(turn_effect_mapping["legacy_turn_ticks"], detached_ruleset.legacy_turn_ticks)
	assert_eq(detached_boss["control_mode"], stance_mapping["rt_candidate_control_mode"])
	assert_eq(stance_mapping["rt_policy_version"], RtPolicyRulesScript.VERSION)
	var stat_preview: Dictionary = preview["rt_actor_stat_preview"]
	var detached_stats: Dictionary = detached_boss["stats"]
	for stat_key: String in ["hp", "qi", "qi_max", "attack", "defense", "evasion", "speed",
			"poise", "poise_max"]:
		assert_eq(detached_stats.get(stat_key, null), stat_preview.get(stat_key, null),
			"the detached scenario must match the mapped source stat %s" % stat_key)

	var runtime_deck: RtDeckDef = detached_content["decks"][B01_JINGANG_SOURCE_STATLINE_DECK]
	assert_eq(_card_bindings(runtime_deck.cards),
		_card_bindings(deck_preview["candidate_deck"]["cards"]),
		"the playtest deck must use the mapped skill frequency and target policy")
	for card_value: Variant in runtime_deck.cards:
		var card: Dictionary = card_value
		assert_eq(card.get("target_policy", ""),
			stance_mapping["rt_candidate_prepared_card_target_policy"],
			"the detached NPC must use the prepared-card selector pinned by the stance candidate")


func _load_source_jingang_setup() -> EncounterSetup:
	var file := FileAccess.open("res://labs/combat_lab/data/encounters/pareto_boss_control.json",
		FileAccess.READ)
	if file == null:
		return null
	var parsed := JSON.new()
	if parsed.parse(file.get_as_text()) != OK or typeof(parsed.data) != TYPE_DICTIONARY:
		return null
	return EncounterSetup.from_dict(parsed.data)


func _source_jingang_unit(source_setup: EncounterSetup) -> Dictionary:
	return _source_jingang_unit_from_data(source_setup.to_dict())


func _source_jingang_unit_from_data(setup_data: Dictionary) -> Dictionary:
	for unit_value: Variant in setup_data.get("units", []):
		if typeof(unit_value) == TYPE_DICTIONARY \
				and String((unit_value as Dictionary).get("id", "")) == "boss":
			return unit_value
	return {}


func _load_skill_candidate_catalog() -> Dictionary:
	var file := FileAccess.open("res://game/battle/data/rt_world_sparring_skill_candidates_v1.json", FileAccess.READ)
	if file == null:
		return {}
	var parsed := JSON.new()
	if parsed.parse(file.get_as_text()) != OK or typeof(parsed.data) != TYPE_DICTIONARY:
		return {}
	return parsed.data


func _load_deck_candidate_catalog() -> Dictionary:
	var file := FileAccess.open(DECK_CANDIDATE_PATH, FileAccess.READ)
	if file == null:
		return {}
	var parsed := JSON.new()
	if parsed.parse(file.get_as_text()) != OK or typeof(parsed.data) != TYPE_DICTIONARY:
		return {}
	return parsed.data


func test_every_real_build_slot_pins_its_skill_definition_and_target_rule() -> void:
	var states: Array[Dictionary] = []
	for loadout_id_value in SkeletonGameState.BUILD_CHOICES:
		states.append(_unlocked_state_for_build(String(loadout_id_value)))
	for state: Dictionary in states:
		assert_true(SkeletonGameState.is_valid(state))
		var inspected := _inspect(state)
		assert_false(inspected["ok"], "source coverage does not authorize battle entry")
		var preview: Dictionary = inspected["setup_preview"]
		var slots: Array = preview["world_loadout"]["slots"]
		var preview_skills: Dictionary = preview["world_skill_defs"]
		var target_previews: Array = preview["rt_skill_target_preview"]
		var slot_skill_ids: Array[String] = []
		var unique_slot_skill_ids: Dictionary = {}
		assert_eq(target_previews.size(), slots.size(),
			"target candidates must retain one entry for every selected loadout slot")
		for slot_index in slots.size():
			var slot: Dictionary = slots[slot_index] as Dictionary
			var skill_id := String(slot["skill_id"])
			var source_skill: SkillDef = _legacy_libs["skills"][skill_id]
			slot_skill_ids.append(skill_id)
			unique_slot_skill_ids[skill_id] = true
			var target_rule := String(slot.get("target_rule", source_skill.target_rule_default))
			var target_entry: Dictionary = target_previews[slot_index] as Dictionary
			assert_eq(target_entry["slot_index"], slot_index)
			assert_eq(target_entry["skill_id"], skill_id)
			assert_eq(target_entry["source_target_rule"], target_rule)
			var source_profile: Dictionary = target_entry["source_selector_profile"]
			assert_eq(source_profile["reach"], source_skill.attack_range)
			assert_eq(source_profile["reach_unit"], "legacy_zone_hops")
			assert_eq(source_profile["range_zero_behavior"], "no_non_self_candidates")
			assert_true(source_profile["alive_only"])
			assert_true(preview_skills.has(skill_id), "every selected world skill must be pinned")
			assert_eq(preview_skills[skill_id], source_skill.to_dict(),
				"the preview must preserve the exact validated source SkillDef")
			assert_true(_has_reason(inspected, "unmapped_world_skill", skill_id,
				WorldSparringMapper.SKILL_PROFILE_BLOCK_DETAIL),
				"supported cooldowns are not mislabeled as blockers; remaining skill gaps stay attached to the source")
			assert_true(_has_reason(inspected, "unmapped_world_target_rule", skill_id),
				"target selection remains blocked even when an experiment candidate is available")
			if target_rule == "all_adjacent_enemies":
				assert_eq(source_profile["selection"], "all_ranked_candidates")
				assert_eq(source_profile["max_zone_hops"], 1)
				assert_eq(target_entry["status"], "candidate_only_pending_review")
				assert_eq(target_entry["candidate"], {
					"shape": "adjacent_all", "range_cells": 1,
					"target_policy": "all_cardinal_adjacent_opponents_at_contact",
					"status": "experiment_candidate_only",
				})
			elif target_rule == "nearest_enemy":
				assert_eq(source_profile["selection"], "select_one_by_source_rank")
				assert_eq(source_profile["source_rank"],
					["zone_hops", "same_zone_chebyshev", "actor_id"])
				assert_eq(target_entry["status"], "candidate_only_pending_review")
				assert_eq(target_entry["candidate"], {
					"shape": "single_adjacent", "range_cells": source_skill.attack_range,
					"range_unit": "RT_board_cells",
					"target_policy": WorldSparringMapper.NEAREST_ENEMY_TARGET_POLICY,
					"selection_binding": "per_card_target_policy",
					"source_rank": ["zone_hops", "same_zone_chebyshev", "actor_id"],
					"candidate_rank": ["manhattan_cells", "actor_id"],
					"topology_equivalence": "unproven",
					"block_detail": "nearest_enemy has an executable per-card RT selector, but legacy zone-hop/Chebyshev ranking differs from board-cell ranking",
					"status": "experiment_candidate_only",
				})
				assert_true(_has_reason(inspected, "unmapped_world_target_rule", skill_id,
					"nearest_enemy has an executable per-card RT selector, but legacy zone-hop/Chebyshev ranking differs from board-cell ranking"))
			else:
				assert_eq(target_entry["status"], "candidate_only_pending_review")
				var candidate: Dictionary = target_entry["candidate"]
				assert_eq(candidate["selection_binding"], "per_card_target_policy")
				assert_eq(candidate["topology_equivalence"], "unproven")
				if target_rule == "priority_controller":
					assert_eq(source_profile["selection"], "role_filter_then_select_one_by_source_rank")
					assert_eq(source_profile["source_role_filter"], "controller")
					assert_eq(candidate["target_policy"], WorldSparringMapper.PRIORITY_CONTROLLER_TARGET_POLICY)
					assert_eq(candidate["target_roles_required"], ["controller"])
					assert_true(_has_reason(inspected, "unmapped_world_target_rule", skill_id,
						"priority_controller has an executable per-card RT selector and scenario role field; source encounter role annotation and zone-hop topology still need mapping"))
				elif target_rule == "lowest_hp_enemy":
					assert_eq(source_profile["selection"], "select_one_by_source_rank")
					assert_eq(source_profile["source_rank"],
						["hp_current", "zone_hops", "same_zone_chebyshev", "actor_id"])
					assert_eq(candidate["target_policy"], WorldSparringMapper.LOWEST_HP_ENEMY_TARGET_POLICY)
					assert_true(_has_reason(inspected, "unmapped_world_target_rule", skill_id,
						"lowest_hp_enemy has an executable per-card RT selector, but legacy zone-hop/Chebyshev ranking differs from board-cell ranking"))
			for effect: Dictionary in source_skill.effects:
				if String(effect.get("type", "")) == "damage":
					assert_false(_has_reason(inspected, "unmapped_world_effect", skill_id,
						"No reviewed RT effect mapping exists for world effect 'damage'"),
						"base damage is covered by the SkillDef.power conversion blocker")
				elif String(effect.get("status", "")) == "status.stun":
					assert_false(_has_reason(inspected, "unmapped_world_effect", skill_id),
						"the validated one-stack stun maps with the selected 30-tick turn value")
					assert_eq(preview["rt_skill_effect_preview"][skill_id],
						[{"kind": "stun", "duration_ticks": 60, "chance_bp": int(effect["chance"])}])
				elif String(effect.get("status", "")) == "status.chill":
					assert_false(_has_reason(inspected, "unmapped_world_effect", skill_id),
						"the source chill maps to the selected future action-window delay")
					assert_eq(preview["rt_skill_effect_preview"][skill_id],
						[{"kind": "action_delay", "duration_ticks": 60,
							"chance_bp": int(effect["chance"])}])
				else:
					assert_true(_has_reason(inspected, "unmapped_world_effect", skill_id),
						"unsupported source effects must remain explicit blockers")
		assert_eq(preview_skills.size(), unique_slot_skill_ids.size(),
			"each unique selected skill must be pinned even when source slots repeat it")


func test_single_opponent_target_mapping_does_not_cover_group_encounters() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(state, _item_defs)
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var group_setup_data := source_setup.to_dict()
	var second_rival: Dictionary = (group_setup_data["units"][1] as Dictionary).duplicate(true)
	second_rival["id"] = "rival_second"
	second_rival["cell"] = [0, 2]
	group_setup_data["units"].append(second_rival)
	var group_setup: EncounterSetup = EncounterSetup.from_dict(group_setup_data)
	assert_not_null(group_setup, "the scoped negative must be a valid two-rival source setup")
	if group_setup == null:
		return
	var inspected := WorldSparringMapper.inspect_duel(state, group_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]))
	assert_false(inspected["ok"])
	assert_true(_has_reason(inspected, "unsupported_world_sparring_shape", "encounter.qinghe.duel_rival"),
		"single-opponent ranking shortcuts must reject a group roster")
	assert_true(_has_reason(inspected, "unmapped_world_poise", "player"),
		"the exact-duel candidate scale must not carry into a group roster")
	assert_false(inspected["setup_preview"].has("duel_poise_mapping_policy"),
		"unsupported group rosters must not receive the exact-duel poise profile")
	assert_false(inspected["setup_preview"].has("rt_target_role_mapping"),
		"group roles must not be pinned under the exact-duel mapping")
	assert_true(_has_reason(inspected, "unmapped_world_target_rule",
		"skill.palm.hantan_zhang"),
		"the generic world preview keeps ranking blocked when roster scope is unavailable")
	assert_true(_has_reason(inspected, "unmapped_world_target_rule",
		"skill.fist.hengsao_qianjun"),
		"generic inspection keeps adjacent-all target membership blocked without an exact roster")


func test_target_candidates_follow_consumed_selector_not_serialized_aoe() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var libs := _legacy_libs.duplicate()
	var skills: Dictionary = (_legacy_libs["skills"] as Dictionary).duplicate()
	var sweep := SkillDef.from_dict((skills["skill.fist.hengsao_qianjun"] as SkillDef).to_dict())
	sweep.aoe = {"shape": "single", "size": 1}
	skills[sweep.id] = sweep
	var single := SkillDef.from_dict((skills["skill.palm.hantan_zhang"] as SkillDef).to_dict())
	single.aoe = {"shape": "cross", "size": 2}
	skills[single.id] = single
	libs["skills"] = skills
	var inspected := WorldSparringMapper.inspect(state, libs, _item_defs,
		String(_rt_content["content_hash"]))
	var preview: Dictionary = inspected["setup_preview"]
	var target_entries: Array = preview["rt_skill_target_preview"]
	var sweep_entry: Dictionary = target_entries[0]
	assert_eq(sweep_entry["source_target_rule"], "all_adjacent_enemies")
	assert_eq(sweep_entry["status"], "candidate_only_pending_review")
	assert_eq(sweep_entry["candidate"]["shape"], "adjacent_all",
		"the consumed multi-target selector must remain authoritative when serialized AoE metadata changes")
	var single_entry: Dictionary = target_entries[1]
	assert_eq(single_entry["source_target_rule"], "nearest_enemy")
	assert_eq(single_entry["status"], "candidate_only_pending_review")
	assert_eq(single_entry["candidate"]["shape"], "single_adjacent",
		"the consumed single-target selector must not inherit an unused legacy AoE field")


func test_nearest_target_candidate_requires_single_target_attack_geometry() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var libs := _legacy_libs.duplicate()
	var skills: Dictionary = (_legacy_libs["skills"] as Dictionary).duplicate()
	var source_skill: SkillDef = skills["skill.palm.hantan_zhang"]
	var changed_skill := SkillDef.from_dict(source_skill.to_dict())
	changed_skill.attack_range = 0
	skills[changed_skill.id] = changed_skill
	libs["skills"] = skills
	var inspected := WorldSparringMapper.inspect(state, libs, _item_defs,
		String(_rt_content["content_hash"]))
	var target_entry: Dictionary = inspected["setup_preview"]["rt_skill_target_preview"][1]
	assert_eq(target_entry["source_target_rule"], "nearest_enemy")
	assert_eq(target_entry["status"], "blocked")
	assert_true((target_entry["candidate"] as Dictionary).is_empty(),
		"nearest selection cannot silently carry an unsupported multi-cell source AoE")
	assert_true(_has_reason(inspected, "unmapped_world_target_rule",
		"skill.palm.hantan_zhang"))


func test_missing_passive_definition_stays_a_closed_mapping_blocker() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var libs := _legacy_libs.duplicate()
	libs["mindlaws"] = (_legacy_libs["mindlaws"] as Dictionary).duplicate()
	libs["mindlaws"].erase("mindlaw.tiebushan")
	var inspected := WorldSparringMapper.inspect(state, libs, _item_defs,
		String(_rt_content["content_hash"]))
	assert_false(inspected["ok"])
	assert_true(_reason_codes(inspected).has("missing_world_passive"),
		"a missing source definition cannot inherit the supported shield profile")
	var unsupported: MindlawDef = MindlawDefScript.from_dict({"schema_version": 1,
		"id": "mindlaw.tiebushan", "trigger": "on_kill",
		"effects": [{"type": "shield", "amount": 40}], "charges_per_battle": 3})
	assert_not_null(unsupported)
	libs = _legacy_libs.duplicate()
	libs["mindlaws"] = (_legacy_libs["mindlaws"] as Dictionary).duplicate()
	libs["mindlaws"]["mindlaw.tiebushan"] = unsupported
	var unsupported_result := WorldSparringMapper.inspect(state, libs, _item_defs,
		String(_rt_content["content_hash"]))
	assert_false(unsupported_result["ok"])
	assert_true(_reason_codes(unsupported_result).has("unmapped_world_passive"),
		"a different source trigger cannot reuse tiebushan's supported RT profile")
	assert_true(unsupported_result["setup_preview"]["rt_passive_reaction"].is_empty())


func test_missing_world_loadout_or_skill_definition_fails_closed() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var source_before := StateHash.of(state)
	var libs := _legacy_libs.duplicate()
	libs["loadouts"] = (_legacy_libs["loadouts"] as Dictionary).duplicate()
	libs["loadouts"].erase(GENERAL_BUILD)
	var missing_loadout := WorldSparringMapper.inspect(state, libs, _item_defs,
		String(_rt_content["content_hash"]))
	assert_false(missing_loadout["ok"])
	assert_true(_reason_codes(missing_loadout).has("missing_world_loadout"),
		"a missing build definition must not fall back to another loadout")
	assert_true(missing_loadout["setup_preview"].is_empty())
	assert_true(String(missing_loadout["setup_hash"]).is_empty())

	libs = _legacy_libs.duplicate()
	libs["skills"] = (_legacy_libs["skills"] as Dictionary).duplicate()
	libs["skills"].erase("skill.fist.hengsao_qianjun")
	var missing_skill := WorldSparringMapper.inspect(state, libs, _item_defs,
		String(_rt_content["content_hash"]))
	assert_false(missing_skill["ok"])
	var missing_skill_source_is_named := false
	for reason: Dictionary in missing_skill["reasons"]:
		if String(reason.get("code", "")) == "missing_world_skill" \
				and String(reason.get("source_id", "")) == "skill.fist.hengsao_qianjun":
			missing_skill_source_is_named = true
	assert_true(missing_skill_source_is_named,
		"a missing SkillDef must identify the exact world skill that could not be mapped")
	assert_true(missing_skill["setup_preview"].is_empty(),
		"an incomplete legacy definition set must not produce a partial setup")
	assert_true(String(missing_skill["setup_hash"]).is_empty())
	assert_eq(StateHash.of(state), source_before,
		"failed source lookups must leave canonical world state unchanged")


func test_supported_equipment_is_projected_once_without_refilling_hp_or_mutating_world() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player"]["stats"]["hp"] = 83
	state["inventory"]["owned"][SUPPORTED_OFF_HAND] = 1
	var item: LtItemDef = _item_defs[SUPPORTED_OFF_HAND]
	var equip_deltas: Variant = LtLootLedger.equip(state, item, "off_hand")
	assert_not_null(equip_deltas, "the real owned off-hand item should equip through LtLootLedger")
	state = Reducer.apply(state, equip_deltas) as Dictionary
	assert_true(SkeletonGameState.is_valid(state))
	var source_before := StateHash.of(state)
	var base_attack := int(state["player"]["stats"]["attack"])

	var inspected := _inspect(state)
	assert_false(inspected["ok"], "remaining skill/effect/runtime blockers still close battle entry")
	assert_eq(inspected["source_hash"], source_before)
	var preview: Dictionary = inspected["setup_preview"]
	assert_eq(preview["equipped_ids"]["off_hand"], SUPPORTED_OFF_HAND)
	assert_eq(preview["effective_stats"]["attack"], base_attack + 4,
		"the real xiuli_jian +4 attack augmentation should be applied exactly once")
	assert_eq(preview["rt_actor_stat_preview"]["attack"], floori(float(base_attack + 4) / 5.0),
		"the detached RT attack preview uses the accepted fixed-median scale")
	assert_eq(preview["player_base_stats"]["attack"], base_attack,
		"base world stats stay separate from the detached augmented projection")
	assert_eq(preview["rt_actor_stat_preview"]["hp"], 83,
		"equipment projection must preserve current wounded HP")
	assert_eq(StateHash.of(state), source_before,
		"inspection must not write projected stats into the canonical world state")


func test_real_equipped_beiming_status_maps_and_ledger_only_skill_grant_stays_dormant() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	state["player"]["stats"]["hp"] = 83
	state["inventory"]["owned"][UNSUPPORTED_EFFECT_ACCESSORY] = 1
	var item: LtItemDef = _item_defs[UNSUPPORTED_EFFECT_ACCESSORY]
	var equip_deltas: Variant = LtLootLedger.equip(state, item, "accessory")
	assert_not_null(equip_deltas, "the real owned accessory should equip through LtLootLedger")
	state = Reducer.apply(state, equip_deltas) as Dictionary
	assert_true(SkeletonGameState.is_valid(state))
	var source_before := StateHash.of(state)
	var content_before := _content_hash()
	var base_attack := int(state["player"]["stats"]["attack"])
	var base_speed := int(state["player"]["stats"]["speed"])

	var inspected := _inspect(state)
	assert_false(inspected["ok"], "remaining world mapping blockers must keep the B01 route closed")
	assert_eq(inspected["source_hash"], source_before)
	var status_is_named := false
	var missing_status_definition := false
	for reason: Dictionary in inspected["reasons"]:
		if String(reason.get("code", "")) == "unmapped_equipment_status" \
				and String(reason.get("source_id", "")) == UNSUPPORTED_EFFECT_ACCESSORY \
				and String(reason.get("detail", "")) == "status.beiming":
			status_is_named = true
		if String(reason.get("code", "")) == "missing_equipment_status_definition" \
				and String(reason.get("source_id", "")) == UNSUPPORTED_EFFECT_ACCESSORY:
			missing_status_definition = true
	assert_false(status_is_named, "the exact Beiming Qi-steal profile is now mapped")
	assert_false(missing_status_definition, "the source status must resolve through BattleAssembler's validated library")
	assert_false(_reason_codes(inspected).has("unmapped_equipment_skill"),
		"LtItemDef.grant_skill_ids are ledger-only and do not enter the legacy battle loadout")
	var preview: Dictionary = inspected["setup_preview"]
	assert_eq(preview["rt_hit_effect_preview"], {
		"source_status_id": "status.beiming", "qi_steal_bp": 5000})
	assert_eq(preview["rt_ruleset_requirements"]["enabled_effect_kinds"],
		["action_delay", "qi_steal", "shield_on_hit"],
		"a world scenario must opt into its mapped equipment, skill and passive effects")
	assert_eq(preview["equipped_ids"]["accessory"], UNSUPPORTED_EFFECT_ACCESSORY)
	assert_eq(preview["equipped_item_defs"]["accessory"]["grant_status_ids"], ["status.beiming"])
	assert_eq(preview["equipped_item_defs"]["accessory"]["grant_skill_ids"],
		["skill.hidden_weapon.liuye_feidao"])
	assert_eq(preview["equipped_status_defs"]["status.beiming"],
		(_legacy_libs["statuses"]["status.beiming"] as StatusDef).to_dict(),
		"the mapped equipment effect must pin the validated StatusDef source")
	assert_eq(preview["dormant_equipment_skill_grants"], [{"item_id": UNSUPPORTED_EFFECT_ACCESSORY,
		"skill_id": "skill.hidden_weapon.liuye_feidao", "policy": "legacy_ledger_only_v1"}],
		"the source grant is retained as provenance without creating a battle card")
	var projected_status_is_present := false
	for status_v in preview["effective_statuses"]:
		if typeof(status_v) == TYPE_DICTIONARY \
				and String((status_v as Dictionary).get("status_id", "")) == "status.beiming":
			projected_status_is_present = true
	assert_true(projected_status_is_present,
		"the detached equipment projection must retain the real canonical granted status")
	assert_eq(preview["effective_stats"]["attack"], base_attack + 6,
		"the real accessory attack bonus should be projected once")
	assert_eq(preview["effective_stats"]["speed"], maxi(0, base_speed - 3),
		"the real accessory speed penalty should be projected once")
	assert_eq(preview["rt_actor_stat_preview"]["speed"], maxi(1, base_speed - 3),
		"the same equipment-adjusted speed must drive the candidate action cycle")
	assert_eq(preview["rt_actor_stat_preview"]["attack"], floori(float(base_attack + 6) / 5.0),
		"the detached RT attack preview scales the augmented source stat once")
	assert_eq(preview["rt_actor_stat_preview"]["hp"], 83,
		"equipment mapping must not refill current HP")
	assert_eq(StateHash.of(state), source_before, "the mapping inspection must not write to world state")
	assert_eq(_content_hash(), content_before, "the real RT bundle must remain unchanged during inspection")

	var libs_without_status := _legacy_libs.duplicate()
	libs_without_status["statuses"] = (_legacy_libs["statuses"] as Dictionary).duplicate()
	libs_without_status["statuses"].erase("status.beiming")
	var missing_source := WorldSparringMapper.inspect(state, libs_without_status, _item_defs,
		String(_rt_content["content_hash"]))
	assert_false(missing_source["ok"])
	assert_true(_reason_codes(missing_source).has("missing_equipment_status_definition"),
		"an equipped status reference without a validated StatusDef must fail closed")
	assert_true(missing_source["setup_preview"].is_empty(),
		"missing source definitions must not leave a partial setup preview")

	var status_with_extra_effect := ((_legacy_libs["statuses"] as Dictionary)["status.beiming"] as StatusDef).to_dict()
	status_with_extra_effect["reflect_bp"] = 250
	var changed_status: StatusDef = StatusDef.from_dict(status_with_extra_effect)
	assert_not_null(changed_status)
	var libs_with_changed_status := _legacy_libs.duplicate()
	libs_with_changed_status["statuses"] = (_legacy_libs["statuses"] as Dictionary).duplicate()
	libs_with_changed_status["statuses"]["status.beiming"] = changed_status
	var changed_source := WorldSparringMapper.inspect(state, libs_with_changed_status, _item_defs,
		String(_rt_content["content_hash"]))
	assert_true(_has_reason(changed_source, "unmapped_equipment_status", UNSUPPORTED_EFFECT_ACCESSORY,
		"status.beiming"), "new unrepresented source effects must keep Beiming blocked")
	assert_true(changed_source["setup_preview"]["rt_hit_effect_preview"].is_empty(),
		"an expanded status source must not retain a partial Qi-steal conversion")


func test_beiming_source_speed_scales_control_build_leiyin_action_at_start() -> void:
	var world_state := _unlocked_control_state()
	world_state["inventory"]["owned"][UNSUPPORTED_EFFECT_ACCESSORY] = 1
	var accessory: LtItemDef = _item_defs[UNSUPPORTED_EFFECT_ACCESSORY]
	var equip_deltas: Variant = LtLootLedger.equip(world_state, accessory, "accessory")
	assert_not_null(equip_deltas)
	if equip_deltas == null:
		return
	world_state = Reducer.apply(world_state, equip_deltas) as Dictionary
	assert_true(SkeletonGameState.is_valid(world_state))
	var source_before := StateHash.of(world_state)
	var inspected := _inspect(world_state)
	var source_speed := int(inspected["setup_preview"]["rt_actor_stat_preview"]["speed"])
	assert_eq(source_speed, 11,
		"the real Beiming accessory lowers Chen Yu's effective speed from 14 to 11")
	assert_false(_has_reason(inspected, "unmapped_equipment_stat", UNSUPPORTED_EFFECT_ACCESSORY,
		"speed"), "the selected source_ratio_v1 policy consumes equipment-adjusted speed")
	assert_eq(StateHash.of(world_state), source_before,
		"source inspection must not write the equipped build back into the canonical state")

	var content: Variant = CandidateContentLoader.load_directory(B01_EXPERIMENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var battle: Dictionary = CandidateBattleFactory.begin(content, B01_CONTROL_SCENARIO,
		"rt.battle.b01_beiming_speed_leiyin", 71000)
	assert_false(battle.is_empty())
	if battle.is_empty():
		return
	(battle["actors"]["world_player"] as Dictionary)["stats"]["speed"] = source_speed
	battle["phase"] = "action"
	var leiyin: RtSkillDef = content["skills"]["rt.skill.world_candidate_leiyin_quan"]
	var started := ActionRulesScript.start_skill_deltas(battle, "world_player", "rival",
		"beiming_leiyin_speed", leiyin)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	if started["deltas"].is_empty():
		return
	battle = Reducer.apply(battle, started["deltas"]) as Dictionary
	var actor: Dictionary = battle["actors"]["world_player"]
	assert_eq(actor["action_phase"], "windup")
	assert_eq(actor["action_windup_ticks"], 18)
	assert_eq(actor["action_active_ticks"], 3)
	assert_eq(actor["action_recovery_ticks"], 21)
	assert_eq(actor["action_counter_window_start"], 12)
	assert_eq(actor["action_counter_window_end"], 18,
		"Leiyin phase and counter boundaries scale from the real equipment-adjusted source speed")


func test_equipped_beiming_profile_transfers_qi_after_source_rival_shield_is_exhausted() -> void:
	var source_state := _unlocked_control_state()
	source_state["player"]["stats"]["hp"] = 83
	source_state["inventory"]["owned"][UNSUPPORTED_EFFECT_ACCESSORY] = 1
	var accessory: LtItemDef = _item_defs[UNSUPPORTED_EFFECT_ACCESSORY]
	var equip_deltas: Variant = LtLootLedger.equip(source_state, accessory, "accessory")
	assert_not_null(equip_deltas)
	if equip_deltas == null:
		return
	source_state = Reducer.apply(source_state, equip_deltas as Array) as Dictionary
	assert_true(SkeletonGameState.is_valid(source_state))
	var world_hash := StateHash.of(source_state)
	var source_setup: EncounterSetup = SkeletonMain.menu_battle_setup(source_state, _item_defs)
	assert_not_null(source_setup)
	if source_setup == null:
		return
	var inspection := WorldSparringMapper.inspect_duel(source_state, source_setup,
		_legacy_libs, _item_defs, String(_rt_content["content_hash"]),
		_load_skill_candidate_catalog(), _load_deck_candidate_catalog())
	assert_false(inspection["ok"], "the detached hit check must preserve the topology and production blockers")
	assert_true(_has_reason(inspection, "unmapped_world_topology", "topology.arena.narrow_alley"))

	var battle_id := "rt.battle.b01_world_duel_control_hold"
	var begun := WorldCandidateFactory.begin(inspection, B01_CONTROL_SCENARIO, battle_id, 71000)
	assert_true(bool(begun.get("ok", false)), String(begun.get("reason", "")))
	if not bool(begun.get("ok", false)):
		return
	assert_true(bool(begun["candidate_only"]))
	assert_false(bool(begun["world_entry_allowed"]))
	var state: Dictionary = begun["state"]
	var candidate_content: Dictionary = CandidateContentLoader.load_directory(B01_EXPERIMENT_DIR)
	assert_false(candidate_content.is_empty())
	if candidate_content.is_empty():
		return
	var content_hash := String(candidate_content["content_hash"])
	var player: Dictionary = state["actors"]["world_player"]
	var rival: Dictionary = state["actors"]["rival"]
	assert_eq(String(state["content_hash"]), content_hash)
	assert_true(state["ruleset"]["enabled_effect_kinds"].has("qi_steal"))
	assert_eq(player["hit_effects"], {
		"source_status_id": "status.beiming", "qi_steal_bp": 5000})
	assert_eq(int(player["stats"]["hp"]), 83, "the detached setup keeps Chen Yu's current HP")
	assert_eq(int(player["stats"]["speed"]), 11, "Beiming's source speed penalty reaches the candidate actor")
	assert_eq([player["cell_x"], player["cell_y"]], [1, 1])
	assert_eq([rival["cell_x"], rival["cell_y"]], [2, 1])
	assert_eq(rival["passive_reaction"]["source_id"], "mindlaw.tiebushan")
	assert_eq(int(rival["passive_charges_remaining"]), 3)
	# Exercise a later accepted contact after the rival's three source-mapped shields
	# have been spent; this is a candidate-only combat state, not a world mutation.
	rival["passive_charges_remaining"] = 0
	rival["shield"] = 0

	var leiyin_card_id := ""
	for card_id_value: Variant in player["deck_state"]["candidates"]:
		var card_id := String(card_id_value)
		if String(player["deck_state"]["skill_by_instance"][card_id]) == "rt.skill.world_candidate_leiyin_quan":
			leiyin_card_id = card_id
			break
	assert_false(leiyin_card_id.is_empty(), "the source-mapped control deck must include Leiyin Quan")
	if leiyin_card_id.is_empty():
		return
	var rival_candidates: Array = rival["deck_state"]["candidates"]
	var draft := CandidateBattleStep.step(state, [
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 0, "seq": 0,
			"request_id": "beiming_source_player_draft", "actor_id": "world_player",
			"source": "manual", "kind": "draft_commit",
			"payload": {"card_instance_ids": [leiyin_card_id]}},
		{"schema_version": 1, "battle_id": battle_id, "delivery_tick": 0, "seq": 0,
			"request_id": "beiming_source_rival_draft", "actor_id": "rival",
			"source": "npc", "kind": "draft_commit",
			"payload": {"card_instance_ids": rival_candidates.slice(0, 3)}}])
	assert_true(bool(draft.get("ok", false)), str(draft.get("diagnostics", [])))
	if not bool(draft.get("ok", false)):
		return
	state = draft["state"]
	var current_player: Dictionary = state["actors"]["world_player"]
	var play := CandidateBattleStep.step(state, [{
		"schema_version": 1, "battle_id": battle_id,
		"delivery_tick": int(state["combat_tick"]),
		"seq": int(current_player["last_command_seq"]) + 1,
		"request_id": "beiming_source_leiyin_contact", "actor_id": "world_player",
		"source": "manual", "kind": "play_prepared",
		"payload": {"card_instance_id": leiyin_card_id, "target_id": "rival"}}])
	assert_true(bool(play.get("ok", false)), str(play.get("diagnostics", [])))
	if not bool(play.get("ok", false)):
		return
	state = play["state"]
	var player_qi_before_hit := int(state["actors"]["world_player"]["stats"]["qi"])
	var rival_qi_before_hit := int(state["actors"]["rival"]["stats"]["qi"])
	var qi_hit: Dictionary = {}
	for _tick_index in 24:
		var tick_result: Dictionary = CandidateBattleStep.step(state, [])
		assert_true(bool(tick_result.get("ok", false)), str(tick_result.get("diagnostics", [])))
		if not bool(tick_result.get("ok", false)):
			return
		state = tick_result["state"]
		for event_value: Variant in tick_result.get("events", []):
			if typeof(event_value) != TYPE_DICTIONARY:
				continue
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == "hit" \
					and String(event.get("attacker_id", "")) == "world_player" \
					and String(event.get("target_id", "")) == "rival" \
					and event.has("qi_transfer"):
				qi_hit = event
				break
		if not qi_hit.is_empty():
			break
	assert_false(qi_hit.is_empty(), "the mapped equipped status must appear on a resolved candidate hit")
	if qi_hit.is_empty():
		return
	var hp_loss := int(qi_hit.get("hp_loss", 0))
	var transfer := int(qi_hit["qi_transfer"])
	var gained := int(qi_hit["qi_gained"])
	assert_true(hp_loss > 0)
	assert_true(transfer > 0,
		"the accepted hit must transfer Qi from the source-backed status: %s" % str(qi_hit))
	assert_eq(transfer, floori(float(mini(rival_qi_before_hit, hp_loss) * 5000) / 10000.0))
	assert_eq(int(state["actors"]["rival"]["stats"]["qi"]), rival_qi_before_hit - transfer)
	assert_eq(gained, mini(transfer,
		int(state["actors"]["world_player"]["stats"]["qi_max"]) - player_qi_before_hit))
	assert_eq(int(state["actors"]["world_player"]["stats"]["qi"]), player_qi_before_hit + gained)
	assert_eq(StateHash.of(source_state), world_hash,
		"the candidate contact must not write battle Qi or HP back into the canonical world")
	assert_eq(String(CandidateContentLoader.load_directory(B01_EXPERIMENT_DIR)["content_hash"]),
		content_hash, "the source setup and Qi transfer must not mutate shared experiment content")


func _inspect(state: Dictionary) -> Dictionary:
	return WorldSparringMapper.inspect(state, _legacy_libs, _item_defs,
		String(_rt_content["content_hash"]))


func _candidate_skill_multiset(state: Dictionary, actor_id: String) -> Array[String]:
	var actor: Dictionary = state["actors"][actor_id]
	var deck_state: Dictionary = actor["deck_state"]
	var skills_by_instance: Dictionary = deck_state["skill_by_instance"]
	var result: Array[String] = []
	for card_id_value: Variant in deck_state["all_instances"]:
		result.append(String(skills_by_instance[String(card_id_value)]))
	result.sort()
	return result


func _candidate_skill_multiset_from_source_slots(slots: Array) -> Array[String]:
	var result: Array[String] = []
	for slot_value: Variant in slots:
		var slot: Dictionary = slot_value
		var source_skill_id := String(slot["skill_id"])
		var source_skill_parts := source_skill_id.split(".")
		var source_skill_name := String(source_skill_parts[source_skill_parts.size() - 1])
		var candidate_skill_id := "rt.skill.world_candidate_%s" % source_skill_name
		result.append(candidate_skill_id)
		result.append(candidate_skill_id)
	result.sort()
	return result


func _card_bindings(cards: Array) -> Array[String]:
	var bindings: Array[String] = []
	for card_value: Variant in cards:
		var card: Dictionary = card_value
		bindings.append("%s|%s|%s" % [String(card.get("skill_id", "")),
			String(card.get("target_policy", "")),
			JSON.stringify(card.get("conditions", []))])
	bindings.sort()
	return bindings


func _candidate_card_skill_frequencies(candidate_deck: Dictionary) -> Dictionary:
	var frequencies: Dictionary = {}
	for card_value: Variant in candidate_deck.get("cards", []):
		var card: Dictionary = card_value
		var skill_id := String(card.get("skill_id", ""))
		frequencies[skill_id] = int(frequencies.get(skill_id, 0)) + 1
	return frequencies


func _unlocked_control_state() -> Dictionary:
	return _unlocked_state_for_build(CONTROL_BUILD)


func _unlocked_state_for_build(loadout_id: String) -> Dictionary:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var required_skill := String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(loadout_id, ""))
	if not required_skill.is_empty():
		var matching_manual: LtItemDef
		for item_value: Variant in _item_defs.values():
			var item: LtItemDef = item_value
			if item.learn_skill_id == required_skill:
				matching_manual = item
				break
		assert_not_null(matching_manual, "each learned build must resolve its source manual")
		if matching_manual == null:
			return {}
		state["inventory"]["owned"][matching_manual.id] = 1
		state = Reducer.apply(state, LtLootLedger.learn(state, matching_manual)) as Dictionary
	return SkeletonGameState.set_loadout(state, loadout_id)


func _reason_codes(inspection: Dictionary) -> Array[String]:
	var out: Array[String] = []
	for reason: Dictionary in inspection["reasons"]:
		out.append(String(reason["code"]))
	return out


func _has_reason(inspection: Dictionary, code: String, source_id: String, detail: String = "") -> bool:
	for reason: Dictionary in inspection["reasons"]:
		if String(reason.get("code", "")) != code \
				or String(reason.get("source_id", "")) != source_id:
			continue
		if detail.is_empty() or String(reason.get("detail", "")) == detail:
			return true
	return false


func _content_hash() -> String:
	var serialized := {}
	for key in ["skills", "decks", "scenarios", "rulesets"]:
		serialized[key] = {}
		for definition_id in _rt_content[key]:
			serialized[key][String(definition_id)] = _rt_content[key][definition_id].to_dict()
	return StateHash.of(serialized)


func _is_sha256(value: String) -> bool:
	if value.length() != 64:
		return false
	for i in value.length():
		if not "0123456789abcdef".contains(value[i]):
			return false
	return true
