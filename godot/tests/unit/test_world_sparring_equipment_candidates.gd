extends GutTest
## Source-audits one equipped status effect without loading it into RT content.

const CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_equipment_candidates_v1.json"
const RULESET_CANDIDATE_PATH := "res://game/battle/data/rt_world_sparring_ruleset_candidate_v1.json"
const RT_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const REFERENCE_DUEL_PATH := "res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json"
const ITEM_ID := "item.accessory.beiming_pei"
const STATUS_ID := "status.beiming"
const CONTROL_MANUAL := "item.manual.fugu_zhang_pu"
const CONTROL_BUILD := "npc.qinghe.chen_yu.control"
const RtRulesetDefScript = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const RtTickClockScript = preload("res://labs/combat_rt_lab/runtime/tick_clock.gd")

var _item_defs: Dictionary
var _legacy_libs: Dictionary
var _candidate: Dictionary
var _rt_content: Dictionary


func before_all() -> void:
	_item_defs = SkeletonGameState.load_item_defs()
	_legacy_libs = BattleAssembler.load_libs()
	_rt_content = RtContentLoader.load_directory(RT_CONTENT_DIR)
	var file := FileAccess.open(CANDIDATE_PATH, FileAccess.READ)
	assert_not_null(file, "equipment candidate catalog must be present")
	if file == null:
		return
	var parsed := JSON.new()
	assert_eq(parsed.parse(file.get_as_text()), OK, parsed.get_error_message())
	assert_true(typeof(parsed.data) == TYPE_DICTIONARY)
	if typeof(parsed.data) == TYPE_DICTIONARY:
		_candidate = parsed.data


func test_beiming_qi_steal_candidate_matches_legacy_status_and_hit_formula() -> void:
	assert_eq(_candidate.get("status"), "experiment_candidate_only")
	assert_true(bool(_candidate.get("not_runtime_content", false)))
	var profiles: Array = _candidate.get("profiles", [])
	assert_eq(profiles.size(), 1)
	if profiles.is_empty():
		return
	var profile: Dictionary = profiles[0]
	assert_eq(profile.get("source_item_id"), ITEM_ID)
	assert_eq(profile.get("source_status_id"), STATUS_ID)
	assert_eq(profile.get("status"),
		"source_formula_and_rt_kernel_verified_world_mapping_verified_candidate_ruleset_authored_not_runtime")
	assert_eq(profile.get("runtime_blockers", []), [
		"Recheck each actual setup qi_cap_min against the experiment candidate; its cap 60 fits only the current Chen Yu baseline and reference rival snapshots",
		"Candidate ruleset remains outside runtime content and does not clear the other B01 skill-effect, target, range, stat, poise, timing or deck blockers"])
	assert_eq(profile.get("qi_max_mapping"), {
		"source_field": "CharacterState.stats.inner",
		"legacy_target_field": "BattleAssembler unit qi_max",
		"rt_target_field": "actor.stats.qi_max",
		"conversion": "identity",
		"status": "legacy_assembler_source_verified"})
	var source_world: Dictionary = SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var world_inner := int(source_world["player"]["stats"]["inner"])
	var target_ruleset: RtRulesetDef = (_rt_content["rulesets"] as Dictionary).values()[0]
	assert_eq(target_ruleset.qi_cap, 10, "the demo ruleset is still a low-cap fixture")
	assert_true(world_inner > target_ruleset.qi_cap,
		"a world scenario must not reuse the demo ruleset for Chen Yu's mapped inner")
	assert_false(target_ruleset.enabled_effect_kinds.has("qi_steal"),
		"the demo ruleset does not authorize the world accessory effect")

	var item: LtItemDef = _item_defs.get(ITEM_ID)
	assert_not_null(item, "the candidate must name a real catalog item")
	if item == null:
		return
	assert_true(item.grant_status_ids.has(STATUS_ID), "the equipped item must grant this exact status")
	var status: StatusDef = _legacy_libs.get("statuses", {}).get(STATUS_ID)
	assert_not_null(status, "the status must come from BattleAssembler's validated library")
	if status == null:
		return
	var source_fields: Dictionary = profile.get("source_status_fields", {})
	assert_eq(int(source_fields.get("qi_steal_bp", -1)), status.qi_steal_bp)
	assert_eq(int(source_fields.get("max_stacks", -1)), status.max_stacks)
	assert_eq(String(source_fields.get("stack_scaling", "")), status.stack_scaling)
	assert_eq(String(source_fields.get("action_gate", "")), status.action_gate)
	assert_eq(int(status.qi_steal_bp), 5000)
	assert_eq(int(status.max_stacks), 1)
	assert_eq(String(status.stack_scaling), "none")

	var effect: Dictionary = profile["candidate_effect"]
	assert_eq(effect.get("conversion"), "identity; 5000 remains 5000/10000")
	assert_eq(effect.get("qi_loss"), "min(defender projected Qi before this sorted hit, hp_loss)")
	assert_eq(effect.get("qi_transfer"), "floor(qi_loss * qi_steal_bp / 10000)")
	assert_eq(effect.get("defender_delta"), "subtract the full qi_transfer")
	assert_eq(effect.get("attacker_delta"),
		"add min(qi_transfer, attacker qi_max - attacker projected Qi before this sorted hit)")
	assert_eq(effect.get("hp_loss"),
		"post-guard, post-shield damage capped by defender projected HP in sorted hit order")
	assert_eq(int(effect.get("effect_random_draws", -1)), 0)

	var transfer := _resolve_legacy_transfer(5, 1, 8, status.qi_steal_bp)
	assert_eq(int(transfer["hp_loss"]), 5, "legacy Qi drain is based on actual HP loss after shield")
	assert_eq(int(transfer["qi_transfer"]), 2, "floor(min(8,5) * 5000 / 10000) = 2")
	var fully_shielded := _resolve_legacy_transfer(5, 20, 8, status.qi_steal_bp)
	assert_eq(int(fully_shielded["hp_loss"]), 0)
	assert_eq(int(fully_shielded["qi_transfer"]), 0, "a fully absorbed hit transfers no Qi")
	var no_target_qi := _resolve_legacy_transfer(5, 0, 0, status.qi_steal_bp)
	assert_eq(int(no_target_qi["qi_transfer"]), 0)

	assert_eq(_rt_content["content_hash"],
		RtContentLoader.load_directory(RT_CONTENT_DIR)["content_hash"],
		"the candidate and its formula probe stay outside the closed RT bundle")


func test_experiment_world_ruleset_candidate_covers_both_build_previews() -> void:
	var file := FileAccess.open(RULESET_CANDIDATE_PATH, FileAccess.READ)
	assert_not_null(file, "world ruleset experiment candidate must be present")
	if file == null:
		return
	var parsed := JSON.new()
	assert_eq(parsed.parse(file.get_as_text()), OK, parsed.get_error_message())
	assert_true(typeof(parsed.data) == TYPE_DICTIONARY)
	if typeof(parsed.data) != TYPE_DICTIONARY:
		return
	var candidate: Dictionary = parsed.data
	assert_eq(candidate.get("status"), "experiment_candidate_only")
	assert_true(bool(candidate.get("not_runtime_content", false)))
	var baseline_sources: Dictionary = candidate.get("baseline_sources", {})
	assert_eq(String(baseline_sources.get("world_player_character_id", "")), SkeletonGameState.PLAYER_LOADOUT)
	assert_eq(int(baseline_sources.get("world_player_inner", -1)), 60)
	assert_eq(String(baseline_sources.get("reference_duel_id", "")), "encounter.qinghe.spatial_duel")
	assert_eq(int(baseline_sources.get("reference_duel_rival_inner", -1)), 50)
	var raw_definition: Variant = candidate.get("candidate_definition", null)
	assert_true(typeof(raw_definition) == TYPE_DICTIONARY,
		"the experiment must provide a ruleset definition-shaped dictionary")
	if typeof(raw_definition) != TYPE_DICTIONARY:
		return
	var raw_ruleset: Dictionary = (raw_definition as Dictionary).duplicate(true)
	raw_ruleset["id"] = String(candidate.get("candidate_ruleset_id", ""))
	var candidate_ruleset: RtRulesetDef = RtRulesetDefScript.from_dict(raw_ruleset)
	assert_not_null(candidate_ruleset, "candidate fields must satisfy the real RT ruleset schema")
	if candidate_ruleset == null:
		return
	assert_eq(candidate_ruleset.qi_cap, 60)
	assert_eq(candidate_ruleset.tick_rate_hz, int(1.0 / RtTickClockScript.TICK_SECONDS),
		"candidate skill timings use the RT kernel's fixed 60 Hz tick")
	assert_eq(candidate_ruleset.deck_size, 8,
		"four source skills with two candidate instances each satisfy the RT deck limit")
	assert_eq(candidate_ruleset.draft_offer_size, 5)
	assert_eq(candidate_ruleset.draft_select_count, 3)
	assert_eq(candidate_ruleset.prepared_limit, 3)
	assert_true(candidate_ruleset.enabled_effect_kinds.has("stun"),
		"the selected control-build stun profile requires the ruleset gate")
	assert_true(candidate_ruleset.enabled_effect_kinds.has("qi_steal"),
		"the Beiming profile requires the ruleset gate")
	var carried_fields: Array = candidate.get("field_provenance", {}).get("carried_unreviewed_fields", [])
	assert_eq(carried_fields, ["draft_period_ticks", "move_ticks_per_cell", "board_cell_limit"],
		"tick rate and 3-of-5 preparation are sourced from the RT clock and accepted one-page design")
	var demo_ruleset: RtRulesetDef = (_rt_content["rulesets"] as Dictionary).values()[0]
	var demo_ruleset_dict := demo_ruleset.to_dict()
	for field: String in carried_fields:
		assert_eq(int(raw_ruleset.get(field, -1)), int(demo_ruleset_dict.get(field, -1)),
			"unreviewed draft/timing fields remain copied experiment defaults: %s" % field)
	var duel_file := FileAccess.open(REFERENCE_DUEL_PATH, FileAccess.READ)
	assert_not_null(duel_file, "the reference rival inner value must come from encounter content")
	if duel_file == null:
		return
	var duel_data: Variant = JSON.parse_string(duel_file.get_as_text())
	assert_true(typeof(duel_data) == TYPE_DICTIONARY)
	if typeof(duel_data) != TYPE_DICTIONARY:
		return
	var rival_inner := -1
	for unit_value: Variant in (duel_data as Dictionary).get("units", []):
		if typeof(unit_value) != TYPE_DICTIONARY:
			continue
		var unit: Dictionary = unit_value
		if String(unit.get("id", "")) == "rival":
			rival_inner = int(unit.get("character", {}).get("stats", {}).get("inner", -1))
	assert_eq(rival_inner, int(candidate["baseline_sources"]["reference_duel_rival_inner"]))
	assert_true(rival_inner <= candidate_ruleset.qi_cap,
		"the candidate must cover the source-backed reference rival snapshot")

	var general := _equip_beiming(SkeletonGameState.new_game(SkeletonGameState.BASE_SEED))
	var general_preview := WorldSparringMapper.inspect(general, _legacy_libs, _item_defs,
		String(_rt_content["content_hash"]))
	assert_false(general_preview["ok"], "a ruleset candidate does not complete B01 mapping")
	var general_qi_cap_min := int(general_preview["setup_preview"]["rt_ruleset_requirements"]["qi_cap_min"])
	assert_eq(general_qi_cap_min, int(candidate["baseline_sources"]["world_player_inner"]))
	assert_true(general_qi_cap_min <= candidate_ruleset.qi_cap)
	assert_eq(general_preview["setup_preview"]["rt_actor_stat_preview"]["speed"],
		int(general_preview["setup_preview"]["effective_stats"]["speed"]),
		"the equipment-adjusted source speed is passed to the action-cycle policy")
	assert_true(general_preview["setup_preview"]["rt_ruleset_requirements"]["enabled_effect_kinds"].has("qi_steal"),
		"the actual Beiming-equipped baseline preview requires the candidate effect gate")
	var control := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var manual: LtItemDef = _item_defs[CONTROL_MANUAL]
	(control["inventory"]["owned"] as Dictionary)[CONTROL_MANUAL] = 1
	control = Reducer.apply(control, LtLootLedger.learn(control, manual)) as Dictionary
	control = SkeletonGameState.set_loadout(control, CONTROL_BUILD)
	control = _equip_beiming(control)
	var control_preview := WorldSparringMapper.inspect(control, _legacy_libs, _item_defs,
		String(_rt_content["content_hash"]))
	assert_false(control_preview["ok"], "the control build remains blocked by other B01 fields")
	var control_qi_cap_min := int(control_preview["setup_preview"]["rt_ruleset_requirements"]["qi_cap_min"])
	assert_eq(control_qi_cap_min, general_qi_cap_min,
		"the selected control build does not change the current baseline inner cap")
	assert_true(control_qi_cap_min <= candidate_ruleset.qi_cap)
	var control_effect_gates: Array = control_preview["setup_preview"]["rt_ruleset_requirements"]["enabled_effect_kinds"]
	assert_true(control_effect_gates.has("qi_steal"), "the equipped accessory stays source-mapped on the control build")
	var control_skill_effects: Dictionary = control_preview["setup_preview"]["rt_skill_effect_preview"]
	assert_eq(control_skill_effects.get("skill.fist.leiyin_quan"),
		[{"kind": "stun", "duration_ticks": 60, "chance_bp": 9500}],
		"the real control build keeps its selected stun profile alongside the candidate ruleset gate")
	assert_eq(_rt_content["content_hash"],
		RtContentLoader.load_directory(RT_CONTENT_DIR)["content_hash"],
		"the candidate ruleset does not alter the closed Causeway bundle")


func _resolve_legacy_transfer(hp_before: int, shield: int, qi_before: int,
		qi_steal_bp: int) -> Dictionary:
	var snapshot := {
		"attacker": "attacker", "defender": "defender", "skill_id": "skill.test",
		"power": 20, "dmg_type": "physical", "eff_attack": 0, "eff_defense": 0,
		"shield": shield, "hp_before": hp_before, "pincer_bp": 0,
		"hit_bp": 10000, "hit_roll": 0, "armor_pen_flat": 0, "resist_bp": 0,
		"crit_chance_bp": 0, "crit_mult_delta_bp": 0, "damage_dealt_delta_bp": 0,
		"damage_taken_delta_bp": 0, "lifesteal_bp": 0, "qi_steal_bp": qi_steal_bp,
		"qi_before": qi_before, "flat_reduction": 0, "immune": false, "reflect_bp": 0,
	}
	return DamagePipeline.resolve(snapshot, {"crit_roll": 0, "var_bp": 10000},
		{"min_damage": 1, "scale_bp": 10000, "internal_defense_div": 2})


func _equip_beiming(state: Dictionary) -> Dictionary:
	var item: LtItemDef = _item_defs.get(ITEM_ID)
	assert_not_null(item, "the candidate must use the real Beiming accessory definition")
	if item == null:
		return {}
	(state["inventory"]["owned"] as Dictionary)[ITEM_ID] = 1
	var deltas: Variant = LtLootLedger.equip(state, item, item.equip_slot)
	assert_not_null(deltas, "the Beiming fixture setup must pass through the real loot ledger")
	if deltas == null:
		return {}
	return Reducer.apply(state, deltas as Array) as Dictionary
