extends GutTest
## Pins the current B01 formula comparison without promoting it to runtime content.

const DamageProbe = preload("res://game/battle/world_sparring_damage_probe.gd")


func test_scale_matrix_medians_and_variance_candidate_stay_source_bound() -> void:
	var probe: Dictionary = DamageProbe.run_probe()
	assert_true(bool(probe.get("ok", false)), String(probe.get("error", "")))
	if not bool(probe.get("ok", false)):
		return
	assert_eq(probe.get("analysis_kind"), "formula_probe_only")
	assert_false(bool(probe.get("rt_candidate_catalog_is_runtime_content", true)))
	assert_eq(probe.get("player_attack_source"), 24)
	assert_eq(probe.get("player_attack_rt_mapped"), 4)
	var model: Dictionary = probe["scale_preserving_candidate_model"]
	assert_eq(model.get("status"), "accepted_fixed_median_policy")
	assert_eq(int(model["scale_divisor"]), WorldSparringMapper.DAMAGE_SCALE_DIVISOR)
	assert_eq(int(model["exact_median_match_count"]), 20)
	assert_eq(int(model["pair_count"]), 20)
	assert_eq(int(model["exact_variance_distribution_match_count"]), 5)
	assert_eq(int(model["variance_distribution_pair_count"]), 20)
	assert_eq(float(model["mean_absolute_rank_damage_delta"]), 0.398)
	assert_eq(int(model["maximum_rank_damage_delta"]), 1)
	for build_id: String in ["npc.qinghe.chen_yu", "npc.qinghe.chen_yu.control"]:
		assert_false(bool(probe["builds"][build_id]["mapper_ok"]))
	for row: Dictionary in probe["target_matrix"]:
		assert_eq(int(row["legacy_single_hit"]["sample_count"]), 2001)
		assert_eq(int(row["scale_preserving_variance_candidate"]["sample_count"]), 2001)
		assert_eq(int(row["scale_preserving_variance_comparison"]["sample_count"]), 2001)
		assert_eq(int(row["fixed_median_delta_vs_legacy_median"]), 0)
		assert_eq(int(row["fixed_median_candidate_hit"]), int(row["scale_preserving_candidate"]["damage"]))
