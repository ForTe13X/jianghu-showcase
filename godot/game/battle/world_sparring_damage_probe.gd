extends RefCounted
## Source-bound diagnostic for the B01 world-skill damage candidates.
##
## Sweeps the real legacy DamagePipeline variance range for the five skills in
## the starting and reducer-unlocked control builds, then compares each legacy
## single hit with the current RT hit formula at the real duel_standoff target.
## This is analysis only: it does not edit state or authorize runtime mappings.

const CANDIDATE_CATALOG_PATH := "res://game/battle/data/rt_world_sparring_skill_candidates_v1.json"
const RT_CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const TARGET_ENCOUNTERS := [
	{"path": "res://labs/combat_lab/data/encounters/duel_standoff.json"},
	{"path": "res://labs/combat_lab/data/encounters/encircle_1v3.json"},
	{"path": "res://labs/combat_lab/data/encounters/chain_duel_naive.json"},
	{"path": "res://labs/combat_lab/data/encounters/stone_arhat.json"},
]
const GENERAL_BUILD := "npc.qinghe.chen_yu"
const CONTROL_BUILD := "npc.qinghe.chen_yu.control"
const CONTROL_MANUAL := "item.manual.fugu_zhang_pu"


static func run_probe() -> Dictionary:
	var libs: Dictionary = BattleAssembler.load_libs()
	var item_defs: Dictionary = SkeletonGameState.load_item_defs()
	var rt_content: Dictionary = RtContentLoader.load_directory(RT_CONTENT_DIR)
	var catalog_file := FileAccess.open(CANDIDATE_CATALOG_PATH, FileAccess.READ)
	if catalog_file == null:
		return {"ok": false, "error": "candidate catalog could not be opened"}
	var catalog: Variant = JSON.parse_string(catalog_file.get_as_text())
	if typeof(catalog) != TYPE_DICTIONARY:
		return {"ok": false, "error": "candidate catalog is not a JSON object"}
	var target_result := _load_targets()
	if not bool(target_result.get("ok", false)):
		return target_result
	var targets: Array = target_result["targets"]
	if targets.is_empty():
		return {"ok": false, "error": "no real enemy targets were loaded"}
	var target: Dictionary = targets[0]
	var scale_divisor := _damage_scale_divisor()
	if scale_divisor <= 0:
		return {"ok": false, "error": "legacy scale does not yield a positive integral divisor"}

	var profile_by_skill: Dictionary = {}
	for profile_value in (catalog as Dictionary).get("profiles", []):
		var profile: Dictionary = profile_value
		profile_by_skill[String(profile.get("source_skill_id", ""))] = profile
	var build_data: Dictionary = {}
	var used_by_builds: Dictionary = {}
	for build_id in [GENERAL_BUILD, CONTROL_BUILD]:
		var state := _state_for_build(String(build_id), item_defs)
		if state.is_empty():
			return {"ok": false, "error": "could not create canonical build fixture: %s" % build_id}
		var inspected: Dictionary = WorldSparringMapper.inspect(state, libs, item_defs,
			String(rt_content.get("content_hash", "")))
		var loadout: LoadoutDef = libs.get("loadouts", {}).get(String(build_id))
		if loadout == null:
			return {"ok": false, "error": "validated LoadoutDef missing: %s" % build_id}
		var slot_ids: Array[String] = []
		for slot_value in loadout.slots:
			var skill_id := String((slot_value as Dictionary).get("skill_id", ""))
			slot_ids.append(skill_id)
			if not used_by_builds.has(skill_id):
				used_by_builds[skill_id] = []
			(used_by_builds[skill_id] as Array).append(String(build_id))
		build_data[String(build_id)] = {
			"mapper_ok": bool(inspected.get("ok", false)),
			"source_hash": String(inspected.get("source_hash", "")),
			"setup_hash": String(inspected.get("setup_hash", "")),
			"slot_skill_ids": slot_ids,
			"rt_actor_stats": inspected.get("setup_preview", {}).get("rt_actor_stat_preview", {}),
			"source_effective_stats": inspected.get("setup_preview", {}).get("effective_stats", {}),
			"blocker_codes": _reason_codes(inspected.get("reasons", [])),
		}

	var general_stats: Dictionary = build_data[GENERAL_BUILD]["rt_actor_stats"]
	var general_source_stats: Dictionary = build_data[GENERAL_BUILD]["source_effective_stats"]
	var source_attack := int(general_source_stats["attack"])
	var mapped_attack := int(general_stats["attack"])
	var rows: Array = []
	var target_matrix: Array = []
	var exact_scale_model_matches := 0
	var scale_model_abs_delta_sum := 0
	var exact_variance_distribution_matches := 0
	var variance_distribution_pair_count := 0
	var variance_rank_abs_delta_sum := 0
	var variance_rank_sample_count := 0
	var variance_rank_max_abs_delta := 0
	var sorted_skill_ids: Array = used_by_builds.keys()
	sorted_skill_ids.sort()
	for skill_id_value in sorted_skill_ids:
		var skill_id := String(skill_id_value)
		if not profile_by_skill.has(skill_id) or not libs.get("skills", {}).has(skill_id):
			return {"ok": false, "error": "candidate or validated SkillDef missing: %s" % skill_id}
		var skill: SkillDef = libs["skills"][skill_id]
		var profile: Dictionary = profile_by_skill[skill_id]
		var candidate: Dictionary = profile.get("candidate_skill", {})
		var legacy_damage := _legacy_damage_sweep(skill, source_attack, target)
		var mapped_target_defense := floori(float(target["defense"]) / float(scale_divisor))
		var rt_damage := _rt_mapped_hit(int(candidate.get("damage", -1)), skill.damage_type,
			mapped_attack, mapped_target_defense)
		rows.append({
			"skill_id": skill_id,
			"used_by_builds": used_by_builds[skill_id],
			"damage_type": skill.damage_type,
			"legacy_power": skill.power,
			"legacy_cooldown_rounds": skill.cooldown,
			"candidate_flat_damage": int(candidate.get("damage", -1)),
			"mapped_player_attack": mapped_attack,
			"mapped_target_defense": mapped_target_defense,
			"legacy_single_hit": legacy_damage,
			"candidate_rt_single_hit": rt_damage,
			"candidate_delta_vs_legacy_median": rt_damage - int(legacy_damage["median"]),
		})
		for target_value in targets:
			var matrix_target: Dictionary = target_value
			var mapped_defense := floori(float(matrix_target["defense"]) / float(scale_divisor))
			var power_div_10_damage := floori(float(skill.power) / 10.0)
			var power_div_10_hit := _rt_mapped_hit(power_div_10_damage, skill.damage_type,
				mapped_attack, mapped_defense)
			var fixed_median_hit := _rt_mapped_hit(int(candidate.get("damage", -1)), skill.damage_type,
				mapped_attack, mapped_defense)
			var scale_candidate := _scale_preserving_hit(skill, source_attack,
				int(matrix_target["defense"]), scale_divisor)
			var target_legacy := _legacy_damage_sweep(skill, source_attack,
				matrix_target, int(scale_candidate["damage"]))
			var delta := int(scale_candidate["damage"]) - int(target_legacy["median"])
			scale_model_abs_delta_sum += absi(delta)
			if delta == 0:
				exact_scale_model_matches += 1
			var variance_comparison: Dictionary = target_legacy["scale_preserving_variance_comparison"]
			variance_distribution_pair_count += 1
			if bool(variance_comparison["distribution_exact"]):
				exact_variance_distribution_matches += 1
			variance_rank_abs_delta_sum += int(variance_comparison["rank_abs_delta_sum"])
			variance_rank_sample_count += int(variance_comparison["sample_count"])
			variance_rank_max_abs_delta = maxi(variance_rank_max_abs_delta,
				int(variance_comparison["rank_max_abs_delta"]))
			target_matrix.append({
				"skill_id": skill_id,
				"damage_type": skill.damage_type,
				"target": matrix_target,
				"rt_mapped_defense": mapped_defense,
				"legacy_single_hit": _distribution_summary_fields(target_legacy),
				"power_div_10_candidate_hit": power_div_10_hit,
				"power_div_10_delta_vs_legacy_median": power_div_10_hit - int(target_legacy["median"]),
				"fixed_median_candidate_hit": fixed_median_hit,
				"fixed_median_delta_vs_legacy_median": fixed_median_hit - int(target_legacy["median"]),
				"scale_preserving_candidate": scale_candidate,
				"scale_preserving_delta_vs_legacy_median": delta,
				"scale_preserving_exact_median_match": delta == 0,
				"scale_preserving_variance_candidate": target_legacy["scale_preserving_variance_candidate"],
				"scale_preserving_variance_comparison": variance_comparison,
			})
	var matrix_pair_count := target_matrix.size()
	return {
		"ok": true,
		"analysis_kind": "formula_probe_only",
		"catalog_status": String((catalog as Dictionary).get("status", "")),
		"rt_candidate_catalog_is_runtime_content": false,
		"encounter_id": String(target.get("encounter_id", "")),
		"target": target,
		"legacy_formula": {
			"source": "DamagePipeline.resolve",
			"variance_bp_inclusive": [BattleSim.DAMAGE_VAR_MIN_BP, BattleSim.DAMAGE_VAR_MAX_BP],
			"sample_count_per_pair": BattleSim.DAMAGE_VAR_MAX_BP - BattleSim.DAMAGE_VAR_MIN_BP + 1,
			"scale_bp": BattleSim.DAMAGE_SCALE_BP,
			"internal_defense_div": BattleSim.INTERNAL_DEFENSE_DIV,
		},
		"rt_formula": "physical: max(1, damage + mapped_attack - mapped_defense); internal: max(1, damage + mapped_attack - floor(mapped_defense / 2))",
		"scale_preserving_candidate_model": {
			"status": "accepted_fixed_median_policy",
			"scale_divisor": scale_divisor,
			"formula": "max(MIN_DAMAGE, floor(power/divisor) + floor(attack/divisor) - floor(max(floor(defense/divisor)-floor(armor_pen/divisor), 0)/channel_defense_divisor))",
			"exact_median_match_count": exact_scale_model_matches,
			"pair_count": matrix_pair_count,
			"mean_absolute_median_delta": snappedf(float(scale_model_abs_delta_sum) / float(matrix_pair_count), 0.001)
				if matrix_pair_count > 0 else 0.0,
			"variance_candidate": "apply each legacy variance basis-point value to the mapped fixed base, then enforce MIN_DAMAGE",
			"variance_sample_count_per_pair": BattleSim.DAMAGE_VAR_MAX_BP - BattleSim.DAMAGE_VAR_MIN_BP + 1,
			"exact_variance_distribution_match_count": exact_variance_distribution_matches,
			"variance_distribution_pair_count": variance_distribution_pair_count,
			"mean_absolute_rank_damage_delta": snappedf(float(variance_rank_abs_delta_sum)
				/ float(variance_rank_sample_count), 0.001) if variance_rank_sample_count > 0 else 0.0,
			"maximum_rank_damage_delta": variance_rank_max_abs_delta,
			"limitations": [
				"The accepted fixed-median policy intentionally discards per-hit variance; this comparison adds no RT random draw.",
				"Matching sampled damage distributions does not establish matchup or battle equivalence.",
				"Candidate skill profiles remain outside runtime content until all real-build blockers are mapped.",
			],
		},
		"player_attack_source": source_attack,
		"player_attack_rt_mapped": mapped_attack,
		"builds": build_data,
		"skills": rows,
		"target_matrix": target_matrix,
		"limitations": [
			"Neutral status, shield, pincer, critical and hit chance modifiers; this compares hit damage only.",
			"Legacy damage is sampled exhaustively over the declared variance roll range, not over complete battles.",
			"The source build and target are real validated project data; the comparison does not establish full-battle equivalence.",
			"The fixed-median mapping discards variance by policy; the variance sweep is retained as diagnostic comparison evidence and consumes no RT random stream.",
		],
	}


static func _state_for_build(build_id: String, item_defs: Dictionary) -> Dictionary:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	if build_id == CONTROL_BUILD:
		if not item_defs.has(CONTROL_MANUAL):
			return {}
		state["inventory"]["owned"][CONTROL_MANUAL] = 1
		var learn_deltas: Variant = LtLootLedger.learn(state, item_defs[CONTROL_MANUAL] as LtItemDef)
		if typeof(learn_deltas) != TYPE_ARRAY or (learn_deltas as Array).is_empty():
			return {}
		state = Reducer.apply(state, learn_deltas) as Dictionary
		state = SkeletonGameState.set_loadout(state, CONTROL_BUILD)
	return state if SkeletonGameState.is_valid(state) else {}


static func _load_targets() -> Dictionary:
	var targets: Array[Dictionary] = []
	for spec_value in TARGET_ENCOUNTERS:
		var spec: Dictionary = spec_value
		var path := String(spec["path"])
		var encounter_file := FileAccess.open(path, FileAccess.READ)
		if encounter_file == null:
			return {"ok": false, "error": "encounter could not be opened: %s" % path}
		var parsed: Variant = JSON.parse_string(encounter_file.get_as_text())
		if typeof(parsed) != TYPE_DICTIONARY:
			return {"ok": false, "error": "encounter is not a JSON object: %s" % path}
		var encounter: Dictionary = parsed
		var target := _enemy_target(encounter)
		if target.is_empty():
			return {"ok": false, "error": "encounter has no valid enemy target: %s" % path}
		target["encounter_id"] = String(encounter.get("id", ""))
		target["encounter_path"] = path
		targets.append(target)
	return {"ok": true, "targets": targets}


static func _enemy_target(encounter: Dictionary) -> Dictionary:
	for unit_value in encounter.get("units", []):
		var unit: Dictionary = unit_value
		if String(unit.get("side", "")) != "enemy":
			continue
		var character: Dictionary = unit.get("character", {})
		var stats: Dictionary = character.get("stats", {})
		if not _is_integer_number(stats.get("defense", null)) or not _is_integer_number(stats.get("hp", null)):
			return {}
		return {
			"actor_id": String(unit.get("id", "")),
			"character_id": String(character.get("id", "")),
			"hp": int(stats["hp"]),
			"defense": int(stats["defense"]),
			"encounter_id": String(encounter.get("id", "")),
		}
	return {}


static func _damage_scale_divisor() -> int:
	if BattleSim.DAMAGE_SCALE_BP <= 0 or DamagePipeline.BP_MAX % BattleSim.DAMAGE_SCALE_BP != 0:
		return 0
	return int(DamagePipeline.BP_MAX / BattleSim.DAMAGE_SCALE_BP)


static func _scale_preserving_hit(skill: SkillDef, attack: int, defense: int, divisor: int) -> Dictionary:
	var mapped_power := floori(float(skill.power) / float(divisor))
	var mapped_attack := floori(float(attack) / float(divisor))
	var mapped_defense := floori(float(defense) / float(divisor))
	var mapped_armor_pen := floori(float(skill.armor_pen_flat) / float(divisor))
	var mapped_mitigation := maxi(mapped_defense - mapped_armor_pen, 0)
	var channel_divisor := 1
	if skill.damage_type != "physical":
		channel_divisor = BattleSim.INTERNAL_DEFENSE_DIV
	mapped_mitigation = floori(float(mapped_mitigation) / float(channel_divisor))
	var damage := maxi(BattleSim.MIN_DAMAGE, mapped_power + mapped_attack - mapped_mitigation)
	return {
		"damage": damage,
		"mapped_power": mapped_power,
		"mapped_attack": mapped_attack,
		"mapped_defense_before_channel": floori(float(defense) / float(divisor)),
		"mapped_armor_pen": mapped_armor_pen,
		"mapped_mitigation_after_channel": mapped_mitigation,
		"channel_defense_divisor": channel_divisor,
	}


static func _rt_mapped_hit(damage: int, damage_channel: String, attack: int,
		defense: int) -> int:
	var effective_defense := defense
	if damage_channel == "internal":
		effective_defense = floori(float(defense) / float(BattleSim.INTERNAL_DEFENSE_DIV))
	return maxi(BattleSim.MIN_DAMAGE, damage + attack - effective_defense)


static func _legacy_damage_sweep(skill: SkillDef, attack: int, target: Dictionary,
		scale_variance_base_damage: int = -1) -> Dictionary:
	var samples: Array[int] = []
	var scale_variance_samples: Array[int] = []
	var rank_abs_delta_sum := 0
	var rank_max_abs_delta := 0
	var consts := {
		"min_damage": BattleSim.MIN_DAMAGE,
		"scale_bp": BattleSim.DAMAGE_SCALE_BP,
		"internal_defense_div": BattleSim.INTERNAL_DEFENSE_DIV,
	}
	for variance_bp in range(BattleSim.DAMAGE_VAR_MIN_BP, BattleSim.DAMAGE_VAR_MAX_BP + 1):
		var snap := {
			"attacker": "world_player", "defender": String(target["actor_id"]), "skill_id": skill.id,
			"power": skill.power, "dmg_type": skill.damage_type,
			"eff_attack": attack, "eff_defense": int(target["defense"]),
			"shield": 0, "hp_before": int(target["hp"]), "pincer_bp": 0,
			"hit_bp": 10000, "hit_roll": 1,
			"crit_chance_bp": 0, "crit_mult_delta_bp": skill.crit_mult_mod_bp,
			"armor_pen_flat": skill.armor_pen_flat, "resist_bp": 0,
			"lifesteal_bp": 0, "qi_steal_bp": 0, "qi_before": 0,
			"damage_dealt_delta_bp": 0, "damage_taken_delta_bp": 0,
			"flat_reduction": 0, "immune": false, "reflect_bp": 0,
		}
		var result: Dictionary = DamagePipeline.resolve(snap,
			{"crit_roll": 0, "var_bp": variance_bp}, consts)
		var legacy_damage := int(result["pre_shield"])
		samples.append(legacy_damage)
		if scale_variance_base_damage >= 0:
			var scaled_damage := maxi(BattleSim.MIN_DAMAGE, floori(float(scale_variance_base_damage)
				* float(variance_bp) / float(DamagePipeline.BP_MAX)))
			scale_variance_samples.append(scaled_damage)
			var abs_delta := absi(legacy_damage - scaled_damage)
			rank_abs_delta_sum += abs_delta
			rank_max_abs_delta = maxi(rank_max_abs_delta, abs_delta)
	samples.sort()
	var summary := _distribution_summary_fields(_distribution_summary(samples))
	if scale_variance_base_damage < 0:
		return summary
	scale_variance_samples.sort()
	var candidate_summary := _distribution_summary_fields(_distribution_summary(scale_variance_samples))
	var sample_count := mini(samples.size(), scale_variance_samples.size())
	var exact_rank_matches := 0
	for index in sample_count:
		if samples[index] == scale_variance_samples[index]:
			exact_rank_matches += 1
	summary["scale_preserving_variance_candidate"] = candidate_summary
	summary["scale_preserving_variance_comparison"] = {
		"sample_count": sample_count,
		"exact_rank_matches": exact_rank_matches,
		"distribution_exact": sample_count == samples.size() and exact_rank_matches == samples.size(),
		"rank_abs_delta_sum": rank_abs_delta_sum,
		"rank_mean_abs_delta": snappedf(float(rank_abs_delta_sum) / float(sample_count), 0.001)
			if sample_count > 0 else 0.0,
		"rank_max_abs_delta": rank_max_abs_delta,
	}
	return summary


static func _distribution_summary(samples: Array[int]) -> Dictionary:
	var sum_damage := 0
	for damage in samples:
		sum_damage += damage
	var center_index := int(samples.size() / 2)
	return {
		"minimum": samples.front(),
		"median": samples[center_index],
		"mean_3dp": snappedf(float(sum_damage) / float(samples.size()), 0.001),
		"maximum": samples.back(),
		"sample_count": samples.size(),
	}


static func _distribution_summary_fields(distribution: Dictionary) -> Dictionary:
	return {
		"minimum": int(distribution["minimum"]),
		"median": int(distribution["median"]),
		"mean_3dp": float(distribution["mean_3dp"]),
		"maximum": int(distribution["maximum"]),
		"sample_count": int(distribution["sample_count"]),
	}


static func _reason_codes(reasons: Array) -> Array[String]:
	var out: Array[String] = []
	for reason_value in reasons:
		var reason: Dictionary = reason_value
		out.append(String(reason.get("code", "")))
	out.sort()
	return out


static func _is_integer_number(value: Variant) -> bool:
	return typeof(value) == TYPE_INT or (typeof(value) == TYPE_FLOAT and is_finite(float(value))
		and float(value) == floor(float(value)))
