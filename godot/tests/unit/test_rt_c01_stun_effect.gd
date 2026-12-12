extends GutTest
## The runtime's stun effect uses the same bounded, target-local hard-control contract as counters.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const AC34_SCENARIO_ID := "rt.scenario.c01_ac34_target_local"
const AC34_NEEDLE_SKILL_ID := "rt.skill.c01_fly_needle"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const CoreReducer = preload("res://core/reducer.gd")


func test_stun_interrupts_only_the_hit_actor_and_expires_at_its_tick_boundary() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID, "rt.battle.c01_stun_test", 31)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	# Put netter adjacent to hero; preserve every other actor's position and identity.
	state["occupancy"].erase("1,3=hero")
	state["occupancy"].erase("6,5=netter")
	state["occupancy"].append("4,5=hero")
	state["occupancy"].append("4,4=netter")
	state["actors"]["hero"]["cell_x"] = 4
	state["actors"]["hero"]["cell_y"] = 5
	state["actors"]["netter"]["cell_x"] = 4
	state["actors"]["netter"]["cell_y"] = 4
	state["actors"]["hero"]["action_phase"] = "windup"
	state["actors"]["hero"]["action_id"] = "hero_action_in_progress"
	state["actors"]["hero"]["action_start_tick"] = 0
	state["actors"]["hero"]["action_windup_ticks"] = 5
	state["actors"]["blade"]["action_phase"] = "windup"
	state["actors"]["blade"]["action_id"] = "unrelated_blade_action"
	state["actors"]["blade"]["action_start_tick"] = 0
	state["actors"]["blade"]["action_windup_ticks"] = 5
	state["phase"] = "action"

	var raw_skill := {"schema_version": 2, "id": "rt.skill.test_stun", "display_name": "Test Stun",
		"action_kind": "attack", "qi_cost": 0, "startup_ticks": 1, "active_ticks": 1,
		"recovery_ticks": 0, "counter_window": [], "can_counter": false, "damage": 0,
		"poise_damage": 0, "shape": "single_adjacent", "range_cells": 1,
		"rarity": "standard", "effects": [{"kind": "stun", "duration_ticks": 4}]}
	var skill := RtSkillDef.from_dict(raw_skill, content["rulesets"].values()[0])
	assert_true(content["rulesets"].values()[0].enabled_effect_kinds.has("stun"),
		"the scenario ruleset must explicitly enable the effect used by its runtime content")
	assert_not_null(skill)
	if skill == null:
		return
	assert_true(RtSkillDef.effects_are_supported(skill.effects))
	var started := ActionRules.start_skill_deltas(state, "netter", "hero", "stun", skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	state = CoreReducer.apply(state, started["deltas"])
	var phase := ActionRules.advance_phases(state, 1)
	state = CoreReducer.apply(state, phase["deltas"])
	var hit := HitRules.resolve_tick(state, 1)
	assert_true(bool(hit.get("ok", false)))
	if not bool(hit.get("ok", false)):
		return
	state = hit["state"]
	assert_eq(int(state["actors"]["hero"]["hard_cc_until_tick"]), 5)
	assert_eq(String(state["actors"]["hero"]["action_phase"]), "hard_cc")
	assert_eq(String(state["actors"]["hero"]["action_id"]), "")
	assert_eq(String(state["actors"]["blade"]["action_phase"]), "windup",
		"stun applies only to its hit target; an unrelated actor keeps acting")
	assert_eq(String(state["actors"]["blade"]["action_id"]), "unrelated_blade_action")
	var stun_event := false
	for event: Dictionary in hit["events"]:
		if String(event.get("kind", "")) == "hard_cc_started" \
				and String(event.get("actor_id", "")) == "hero" \
				and event.get("sources", []).has("stun:netter"):
			stun_event = true
	assert_true(stun_event, "the trace identifies the skill effect and affected target")
	var expired := ActionRules.advance_phases(state, 5)
	state = CoreReducer.apply(state, expired["deltas"])
	assert_eq(String(state["actors"]["hero"]["action_phase"]), "idle",
		"the existing hard-control boundary clears stun at its exact end tick")


func test_ac34_fly_needle_interrupts_netter_while_blade_action_continues() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, AC34_SCENARIO_ID,
		"rt.battle.c01_ac34_target_local", 34)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	assert_eq(state["actors"]["hero"]["cell_x"], 1)
	assert_eq(state["actors"]["hero"]["cell_y"], 4)
	assert_eq(state["actors"]["netter"]["cell_x"], 4)
	assert_eq(state["actors"]["netter"]["cell_y"], 4)
	assert_eq(state["actors"]["blade"]["cell_x"], 5)
	assert_eq(state["actors"]["blade"]["cell_y"], 3)
	state["phase"] = "action"
	var needle: RtSkillDef = content["skills"].get(AC34_NEEDLE_SKILL_ID) as RtSkillDef
	var blade_action := RtSkillDef.from_dict({"schema_version": 2,
		"id": "rt.skill.test_ac34_blade_action", "display_name": "Blade Action",
		"action_kind": "attack", "qi_cost": 0, "startup_ticks": 1,
		"active_ticks": 6, "recovery_ticks": 2, "counter_window": [],
		"can_counter": false, "damage": 2, "poise_damage": 0,
		"shape": "single_adjacent", "range_cells": 1, "rarity": "standard",
		"effects": []}, content["rulesets"].values()[0] as RtRulesetDef)
	assert_not_null(needle)
	assert_not_null(blade_action)
	if needle == null or blade_action == null:
		return
	var needle_start := ActionRules.start_skill_deltas(state, "hero", "netter",
		"ac34_fly_needle", needle)
	assert_false(needle_start["deltas"].is_empty(), String(needle_start.get("diagnostic", "")))
	if needle_start["deltas"].is_empty():
		return
	state = CoreReducer.apply(state, needle_start["deltas"])
	var blade_start := ActionRules.start_skill_deltas(state, "blade", "companion",
		"ac34_blade_action", blade_action)
	assert_false(blade_start["deltas"].is_empty(), String(blade_start.get("diagnostic", "")))
	if blade_start["deltas"].is_empty():
		return
	state = CoreReducer.apply(state, blade_start["deltas"])
	var blade_action_id := String(state["actors"]["blade"]["action_id"])
	var companion_hp_before := int(state["actors"]["companion"]["stats"]["hp"])

	var first_phase := ActionRules.advance_phases(state, 1)
	state = CoreReducer.apply(state, first_phase["deltas"])
	var release := HitRules.resolve_tick(state, 1)
	assert_true(bool(release.get("ok", false)), String(release.get("diagnostic", "")))
	if not bool(release.get("ok", false)):
		return
	state = release["state"]
	assert_eq(state["projectiles"].size(), 1, "the fly needle is in flight")
	assert_eq(String(state["actors"]["blade"]["action_phase"]), "active",
		"the blade has entered its own action while the needle travels")
	assert_lt(int(state["actors"]["companion"]["stats"]["hp"]), companion_hp_before,
		"the unrelated blade action already contacts its target")

	var needle_hit := false
	for tick: int in range(2, 8):
		var impact_phase := ActionRules.advance_phases(state, tick)
		state = CoreReducer.apply(state, impact_phase["deltas"])
		var impact := HitRules.resolve_tick(state, tick)
		assert_true(bool(impact.get("ok", false)), String(impact.get("diagnostic", "")))
		if not bool(impact.get("ok", false)):
			return
		state = impact["state"]
		if String(state["actors"]["netter"]["action_phase"]) == "hard_cc":
			needle_hit = true
			break
	assert_true(needle_hit, "the real catalog needle projectile reaches the netter")
	assert_eq(String(state["actors"]["netter"]["action_phase"]), "hard_cc",
		"the projectile stuns only the netter it hits")
	assert_eq(String(state["actors"]["blade"]["action_phase"]), "active",
		"the blade's active action continues through the netter's interruption")
	assert_eq(String(state["actors"]["blade"]["action_id"]), blade_action_id)
	assert_true(state["projectiles"].is_empty(), "the needle is consumed after contact")


func test_ruleset_must_explicitly_enable_stun_effects() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var raw_skill := {"schema_version": 2, "id": "rt.skill.test_stun", "display_name": "Test Stun",
		"action_kind": "attack", "qi_cost": 0, "startup_ticks": 1, "active_ticks": 1,
		"recovery_ticks": 0, "counter_window": [], "can_counter": false, "damage": 0,
		"poise_damage": 0, "shape": "single_adjacent", "range_cells": 1,
		"rarity": "standard", "effects": [{"kind": "stun", "duration_ticks": 4}]}
	var raw_ruleset: Dictionary = content["rulesets"].values()[0].to_dict()
	raw_ruleset["enabled_effect_kinds"] = ["root"]
	var disabled_ruleset := RtRulesetDef.from_dict(raw_ruleset)
	assert_not_null(disabled_ruleset)
	if disabled_ruleset == null:
		return
	var disabled_skill := RtSkillDef.from_dict(raw_skill, disabled_ruleset)
	assert_push_error("未启用效果 'stun'")
	assert_null(disabled_skill,
		"an effect-capable definition is invalid when the selected ruleset did not opt in")


func test_emitted_stun_projectile_keeps_its_effect_after_owner_interrupt() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID, "rt.battle.c01_stun_projectile_test", 32)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	state["occupancy"].erase("1,3=hero")
	state["occupancy"].erase("6,5=netter")
	state["occupancy"].append("5,5=hero")
	state["occupancy"].append("6,5=netter")
	state["actors"]["hero"]["cell_x"] = 5
	state["actors"]["hero"]["cell_y"] = 5
	state["actors"]["netter"]["cell_x"] = 6
	state["actors"]["netter"]["cell_y"] = 5
	state["phase"] = "action"
	var raw_skill := {"schema_version": 2, "id": "rt.skill.test_stun_shot", "display_name": "Test Stun Shot",
		"action_kind": "attack", "qi_cost": 0, "startup_ticks": 1, "active_ticks": 1,
		"recovery_ticks": 0, "counter_window": [], "can_counter": false, "damage": 0,
		"poise_damage": 0, "shape": "line_projectile", "range_cells": 3,
		"rarity": "standard", "effects": [{"kind": "stun", "duration_ticks": 4}]}
	var skill := RtSkillDef.from_dict(raw_skill, content["rulesets"].values()[0])
	assert_not_null(skill)
	if skill == null:
		return
	var started := ActionRules.start_skill_deltas(state, "netter", "hero", "stun_shot", skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	state = CoreReducer.apply(state, started["deltas"])
	var launch := ActionRules.advance_phases(state, 1)
	state = CoreReducer.apply(state, launch["deltas"])
	assert_eq(state["projectiles"].size(), 1)
	var interrupted := ActionRules.resolve_hard_control_requests(state,
		{"netter": {"duration": 6, "sources": ["test_interrupt"], "action_ids": []}}, 1)
	state = CoreReducer.apply(state, interrupted["deltas"])
	var impact := HitRules.resolve_tick(state, 2)
	assert_true(bool(impact.get("ok", false)))
	if not bool(impact.get("ok", false)):
		return
	state = impact["state"]
	assert_eq(int(state["actors"]["hero"]["hard_cc_until_tick"]), 6,
		"the emitted stun arrives after shooter interruption and starts its duration on contact")
	assert_eq(String(state["actors"]["netter"]["action_phase"]), "hard_cc")
	assert_true(state["projectiles"].is_empty())


func test_chance_roll_is_seeded_separate_from_deck_rng_and_checkpointed() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var left: Dictionary = _adjacent_state(content, "rt.battle.c01_stun_chance_test")
	var right: Dictionary = _adjacent_state(content, "rt.battle.c01_stun_chance_test")
	var initial_effect_cursor := String(left["actors"]["netter"]["effect_rng_cursor"])
	var initial_deck_cursor := String(left["actors"]["netter"]["deck_rng_cursor"])
	var raw_skill := {"schema_version": 2, "id": "rt.skill.test_stun_chance", "display_name": "Test Stun Chance",
		"action_kind": "attack", "qi_cost": 0, "startup_ticks": 1, "active_ticks": 1,
		"recovery_ticks": 0, "counter_window": [], "can_counter": false, "damage": 0,
		"poise_damage": 0, "shape": "single_adjacent", "range_cells": 1,
		"rarity": "standard", "effects": [{"kind": "stun", "duration_ticks": 4, "chance_bp": 5000}]}
	var skill := RtSkillDef.from_dict(raw_skill, content["rulesets"].values()[0])
	assert_not_null(skill)
	if skill == null:
		return
	var run_states: Array[Dictionary] = [left, right]
	var run_results: Array[Dictionary] = []
	for run_index in run_states.size():
		var state_ref: Dictionary = run_states[run_index]
		var started := ActionRules.start_skill_deltas(state_ref, "netter", "hero", "stun_chance", skill)
		assert_false(started["deltas"].is_empty())
		state_ref = CoreReducer.apply(state_ref, started["deltas"])
		var phase := ActionRules.advance_phases(state_ref, 1)
		state_ref = CoreReducer.apply(state_ref, phase["deltas"])
		var hit := HitRules.resolve_tick(state_ref, 1)
		assert_true(bool(hit.get("ok", false)))
		if not bool(hit.get("ok", false)):
			return
		run_states[run_index] = hit.get("state", {})
		run_results.append(hit)
	left = run_states[0]
	right = run_states[1]
	assert_ne(String(left["actors"]["netter"]["effect_rng_cursor"]), initial_effect_cursor,
		"a 50% effect consumes the actor's independent effect RNG stream")
	assert_eq(String(left["actors"]["netter"]["effect_rng_cursor"]),
		String(right["actors"]["netter"]["effect_rng_cursor"]))
	assert_eq(String(left["actors"]["netter"]["deck_rng_cursor"]), initial_deck_cursor,
		"effect rolls do not advance the card-shuffle stream")
	assert_eq(StateHash.of(left), StateHash.of(right), "same seed, state and command produce the same result")
	var resolution: Dictionary = {}
	for event: Dictionary in run_results[0].get("events", []):
		if String(event.get("kind", "")) == "skill_effect_resolved":
			resolution = event
	# The checkpoint pins both actor streams and restores the exact effect cursor.
	var captured := SnapshotCodec.capture_checkpoint(left)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	assert_eq(captured["checkpoint"]["pins"]["rng_protocol"], "combat_rt_v1+actor_effects_v1")
	var restored := SnapshotCodec.restore_checkpoint(captured["checkpoint"], content)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if bool(restored.get("ok", false)):
		assert_eq(String(restored["state"]["actors"]["netter"]["effect_rng_cursor"]),
			String(left["actors"]["netter"]["effect_rng_cursor"]))
	assert_false(resolution.is_empty(), "the effect roll is an observable deterministic kernel event")
	assert_eq(int(resolution.get("chance_bp", -1)), 5000)
	var legacy_state := _adjacent_state(content, "rt.battle.c01_legacy_rng_checkpoint")
	for actor: Dictionary in legacy_state["actors"].values():
		actor.erase("effect_rng_seed")
		actor.erase("effect_rng_cursor")
	var legacy_capture := SnapshotCodec.capture_checkpoint(legacy_state)
	assert_true(bool(legacy_capture.get("ok", false)), String(legacy_capture.get("diagnostic", "")))
	if bool(legacy_capture.get("ok", false)):
		assert_eq(legacy_capture["checkpoint"]["pins"]["rng_protocol"], "combat_rt_v1",
			"deck-only checkpoints retain their original pin protocol")
		var legacy_restore := SnapshotCodec.restore_checkpoint(legacy_capture["checkpoint"], content)
		assert_true(bool(legacy_restore.get("ok", false)), String(legacy_restore.get("diagnostic", "")))


func _adjacent_state(content: Dictionary, battle_id: String) -> Dictionary:
	var state: Dictionary = BattleFactory.begin(content, SCENARIO_ID, battle_id, 33)
	state["occupancy"].erase("1,3=hero")
	state["occupancy"].erase("6,5=netter")
	state["occupancy"].append("4,5=hero")
	state["occupancy"].append("4,4=netter")
	state["actors"]["hero"]["cell_x"] = 4
	state["actors"]["hero"]["cell_y"] = 5
	state["actors"]["netter"]["cell_x"] = 4
	state["actors"]["netter"]["cell_y"] = 4
	state["phase"] = "action"
	return state
