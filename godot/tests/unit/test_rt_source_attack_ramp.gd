extends GutTest
## Pure source rounding plus actual RT action/contact and checkpoint boundaries.

const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const Admission = preload("res://game/battle/d01_world_encounter_source_admission.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const Actions = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


func test_source_rounding_matches_legacy_bonus_across_hp_and_all_attack_remainders() -> void:
	for source_attack in range(30, 35):
		for hp in range(0, 121):
			var actor := {"stats": {"hp": hp, "hp_max": 120, "attack": source_attack / 5},
				"source_status_ids": ["status.beishui"], SourceAttack.PROFILE_KEY: {
					"source_status_id": "status.beishui", "source_attack": source_attack,
					"source_ramp_cap": 60, "damage_scale_divisor": 5}}
			var actual := SourceAttack.effective_attack(actor, true)
			var legacy_bonus := BattleSim.low_hp_attack_ramp_bonus(hp, 120, 60)
			assert_true(actual["ok"])
			assert_eq(actual["source_bonus"], legacy_bonus)
			assert_eq(actual["attack"], (source_attack + legacy_bonus) / 5)
	assert_eq(SourceAttack.source_bonus(125, 120, 60), 0)
	assert_eq(SourceAttack.source_bonus(-10, 120, 60), 60)
	assert_eq(SourceAttack.source_bonus(1, 0, 60), 0)
	assert_eq(SourceAttack.source_bonus(1, 120, 0), 0)
	assert_eq(SourceAttack.source_bonus(0, 1000000, 1000000), 1000000)


func test_basic_and_skill_contacts_use_live_hp_without_mutating_base_attack_or_rng() -> void:
	for hp in [120, 111, 60, 1]:
		for basic in [true, false]:
			var state := _contact_state(hp)
			assert_false(state.is_empty())
			if state.is_empty():
				return
			var started: Dictionary
			if basic:
				started = Actions.start_basic_attack_deltas(state, "player", "robber_a", "ramp_basic")
			else:
				var content: Dictionary = Loader.load_directory(Admission.CONTENT_DIRECTORY)
				started = Actions.start_skill_deltas(state, "player", "robber_a", "ramp_skill",
					content["skills"]["rt.skill.d01_pofeng_dao"])
			assert_false(started["deltas"].is_empty(), str(started.get("diagnostic", "")))
			if started["deltas"].is_empty():
				return
			state = Reducer.apply(state, started["deltas"])
			var hero: Dictionary = state["actors"]["player"]
			var contact_tick := int(hero["action_windup_ticks"])
			var advanced := Actions.advance_phases(state, contact_tick)
			state = Reducer.apply(state, advanced["deltas"])
			var rng_before := _rng_facts(state)
			var resolved := HitRules.resolve_tick(state, contact_tick)
			assert_true(resolved["ok"], str(resolved.get("diagnostics", [])))
			if not resolved["ok"]:
				return
			var hit := _hit_for(resolved["events"], "player")
			assert_false(hit.is_empty())
			var mapped_attack: int = (32 + BattleSim.low_hp_attack_ramp_bonus(hp, 120, 60)) / 5
			assert_eq(hit.get("damage", -1), int(hero["action_base_damage"]) + mapped_attack - 1)
			assert_eq(resolved["state"]["actors"]["player"]["stats"]["attack"], 6)
			assert_eq(_rng_facts(resolved["state"]), rng_before)


func test_projectile_locks_source_attack_at_release_across_damage_downing_and_healing() -> void:
	for hp_at_impact in [120, 111, 60, 0]:
		var state := _release(_contact_state(120), 120)
		assert_eq(state["projectiles"].size(), 1)
		assert_eq(int(state["projectiles"][0].split("|")[9]), 18,
			"Liuye base12 plus full-HP sword attack6 is committed at release")
		state["actors"]["player"]["stats"]["hp"] = hp_at_impact
		state["actors"]["player"]["is_downed"] = hp_at_impact == 0
		if hp_at_impact == 0:
			state["actors"]["player"]["downed_tick"] = 0
		var rng_before := _rng_facts(state)
		var impact_tick := int(state["projectiles"][0].split("|")[7])
		var resolved := HitRules.resolve_tick(state, impact_tick, false)
		assert_true(resolved["ok"], str(resolved.get("diagnostics", [])))
		if not resolved["ok"]:
			return
		assert_eq(_hit_for(resolved["events"], "player").get("damage", -1), 17,
			"later damage or downing cannot strengthen a released projectile")
		assert_eq(_rng_facts(resolved["state"]), rng_before)
	var healed := _release(_contact_state(60), 60)
	healed["actors"]["player"]["stats"]["hp"] = 120
	var after := HitRules.resolve_tick(healed, int(healed["projectiles"][0].split("|")[7]), false)
	assert_true(after["ok"])
	assert_eq(_hit_for(after["events"], "player").get("damage", -1), 23,
		"healing after release also cannot weaken a committed projectile")
	var wounded_during_startup := _release(_contact_state(120), 60)
	assert_eq(int(wounded_during_startup["projectiles"][0].split("|")[9]), 24,
		"the source ramp is sampled at actual release rather than action acceptance")


func test_same_tick_damage_cannot_feed_back_into_source_attack_and_sort_is_stable() -> void:
	var state := _contact_state(111)
	state["actors"]["player"]["passive_charges_remaining"] = 0
	_set_melee(state, "z_player")
	state["projectiles"] = [_shot("a_enemy", "robber_a", "enemy", 1, 2, 0, -1, 11),
		_shot("b_empty", "robber_b", "enemy", 2, 4, -1, 0, 1)]
	var reversed := state.duplicate(true)
	reversed["projectiles"].reverse()
	var first := HitRules.resolve_tick(state, 1, true)
	var second := HitRules.resolve_tick(reversed, 1, true)
	assert_true(first["ok"])
	assert_true(second["ok"])
	if not first["ok"] or not second["ok"]:
		return
	assert_eq(first["state"]["actors"]["player"]["stats"]["hp"], 101)
	assert_eq(_hit_for(first["events"], "player").get("damage", -1), 11,
		"same batch uses HP111 even when the earlier sorted hit damages this attacker")
	assert_eq(first["state"], second["state"])
	var next: Dictionary = first["state"].duplicate(true)
	_set_melee(next, "next")
	var next_hit := HitRules.resolve_tick(next, 2, true)
	assert_true(next_hit["ok"])
	assert_eq(_hit_for(next_hit["events"], "player").get("damage", -1), 12)


func test_guard_and_shield_still_apply_after_source_attack() -> void:
	var state := _contact_state(60)
	var target: Dictionary = state["actors"]["robber_a"]
	target["is_guarding"] = true
	target["guard_facing_x"] = 0
	target["guard_facing_y"] = -1
	target["guard_start_tick"] = 0
	target["shield"] = 2
	state["projectiles"] = [_shot("guard", "player", "player", 1, 1, 0, 1, 17)]
	var resolved := HitRules.resolve_tick(state, 10, false)
	assert_true(resolved["ok"])
	if not resolved["ok"]:
		return
	var hit := _hit_for(resolved["events"], "player")
	assert_true(hit.get("guarded", false))
	assert_false(hit.get("precise_guard", true))
	assert_eq(hit.get("damage", -1), 2,
		"floor((5+12-1)*0.25)-2 shield =2")
	assert_eq(resolved["state"]["actors"]["robber_a"]["shield"], 0)


func test_malformed_profile_refuses_before_hit_rng_or_projectile_progress() -> void:
	var state := _contact_state(111)
	state["ruleset"]["hit_chance_policy"] = "legacy_skill_evasion_v1"
	state["actors"]["player"][SourceAttack.PROFILE_KEY]["source_attack"] = 31
	state["actors"]["player"]["stats"]["attack"] = 99
	state["projectiles"] = [_shot("malformed", "player", "player", 1, 1, 0, 1, 5)]
	var before := StateHash.of(state)
	var resolved := HitRules.resolve_tick(state, 1, false)
	assert_push_error("RtHitRules: source attack actor base attack or resources differ from the profile")
	assert_false(resolved["ok"])
	assert_eq(StateHash.of(state), before)
	assert_true(str(resolved["diagnostics"]).contains("base attack"))


func test_profile_restore_rejects_self_hashed_formula_base_status_and_cap_forgeries() -> void:
	var content: Dictionary = Loader.load_directory(Admission.CONTENT_DIRECTORY)
	var original: Dictionary = Factory.begin(content, Admission.SWORD_SCENARIO_ID,
		"rt.battle.ramp_checkpoint", 29)
	var captured := Codec.capture_checkpoint(original)
	assert_true(captured["ok"])
	assert_true(Codec.restore_checkpoint(captured["checkpoint"], content)["ok"])
	for field in ["source_attack", "source_ramp_cap", "damage_scale_divisor"]:
		var forged := original.duplicate(true)
		forged["actors"]["player"][SourceAttack.PROFILE_KEY][field] += 5
		if field == "source_attack":
			forged["actors"]["player"]["stats"]["attack"] = 7
		var bad := Codec.capture_checkpoint(forged)
		assert_true(bad["ok"], "syntactically self-hashed input still requires source checks")
		assert_false(Codec.restore_checkpoint(bad["checkpoint"], content)["ok"])
	var missing := original.duplicate(true)
	missing["actors"]["player"].erase(SourceAttack.PROFILE_KEY)
	assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(missing)["checkpoint"], content)["ok"])
	var tagless := original.duplicate(true)
	tagless["actors"]["player"].erase("source_status_ids")
	assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(tagless)["checkpoint"], content)["ok"])
	var invalid_type := original.duplicate(true)
	invalid_type["actors"]["player"][SourceAttack.PROFILE_KEY]["source_ramp_cap"] = "60"
	assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(invalid_type)["checkpoint"], content)["ok"])


func test_source_restore_pins_other_actor_stats_npc_mode_definitions_and_resource_caps() -> void:
	var content: Dictionary = Loader.load_directory(Admission.CONTENT_DIRECTORY)
	var original: Dictionary = Factory.begin(content, Admission.SWORD_SCENARIO_ID,
		"rt.battle.ramp_full_pins", 29)
	for actor_id in ["player", "robber_a", "robber_b"]:
		for field in ["attack", "defense", "speed", "evasion", "hp_max", "qi_max", "poise_max"]:
			var forged := original.duplicate(true)
			forged["actors"][actor_id]["stats"][field] += 1
			assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(forged)["checkpoint"], content)["ok"])
		for resource in ["hp", "qi", "poise"]:
			for value in [-1, int(original["actors"][actor_id]["stats"][resource + "_max"]) + 1]:
				var forged := original.duplicate(true)
				forged["actors"][actor_id]["stats"][resource] = value
				assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(forged)["checkpoint"], content)["ok"])
	var manual_npc := original.duplicate(true)
	manual_npc["actors"]["robber_a"]["control_mode"] = "manual"
	assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(manual_npc)["checkpoint"], content)["ok"])
	for mode in ["npc", "broken", 7]:
		var invalid_mode := original.duplicate(true)
		invalid_mode["actors"]["player"]["control_mode"] = mode
		assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(invalid_mode)["checkpoint"], content)["ok"])
	var changed_skill := original.duplicate(true)
	changed_skill["skills"]["rt.skill.d01_liuye_feidao"]["damage"] += 1
	assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(changed_skill)["checkpoint"], content)["ok"])
	var missing_enemy := original.duplicate(true)
	missing_enemy["actors"].erase("robber_b")
	assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(missing_enemy)["checkpoint"], content)["ok"])


func test_older_definitions_and_checkpoint_cannot_gain_new_profile_under_old_content() -> void:
	var old: Dictionary = Loader.load_directory("res://labs/combat_rt_lab/data/experiments/d01_mass_grave_1v2_v1")
	var original_rule: Dictionary = old["rulesets"].values()[0].to_dict()
	var bad_rule := original_rule.duplicate(true)
	bad_rule["enabled_effect_kinds"].append(SourceAttack.EFFECT_KIND)
	assert_null(RtRulesetDef.from_dict(bad_rule))
	assert_push_error("enabled_effect_kinds")
	var scenario: Dictionary = old["scenarios"].values()[0].to_dict()
	var baseline: Dictionary = Factory.begin(old, scenario["id"], "rt.battle.ramp_old", 31)
	assert_false(baseline["actors"]["player"].has(SourceAttack.PROFILE_KEY))
	assert_eq(old["rulesets"].values()[0].to_dict(), original_rule)
	var before := Codec.capture_checkpoint(baseline)
	assert_true(Codec.restore_checkpoint(before["checkpoint"], old)["ok"])
	var bad := baseline.duplicate(true)
	bad["actors"]["player"][SourceAttack.PROFILE_KEY] = {
		"source_status_id": "status.beishui", "source_attack": 24,
		"source_ramp_cap": 60, "damage_scale_divisor": 5}
	bad["actors"]["player"]["source_status_ids"] = ["status.beishui"]
	assert_false(Codec.restore_checkpoint(Codec.capture_checkpoint(bad)["checkpoint"], old)["ok"])
	scenario["units"][0][SourceAttack.PROFILE_KEY] = bad["actors"]["player"][SourceAttack.PROFILE_KEY]
	assert_null(RtScenarioDef.from_dict(scenario, old["rulesets"], old["decks"]))
	assert_push_error("source_low_hp_attack_profile")
	var content: Dictionary = Loader.load_directory(Admission.CONTENT_DIRECTORY)
	var profiled: Dictionary = content["scenarios"][Admission.SWORD_SCENARIO_ID].to_dict()
	assert_not_null(RtScenarioDef.from_dict(profiled, content["rulesets"], content["decks"]))
	var disabled_rule: Dictionary = content["rulesets"][Admission.RULESET_ID].to_dict()
	disabled_rule["enabled_effect_kinds"].erase(SourceAttack.EFFECT_KIND)
	var disabled_rules: Dictionary = content["rulesets"].duplicate()
	disabled_rules[Admission.RULESET_ID] = RtRulesetDef.from_dict(disabled_rule)
	assert_null(RtScenarioDef.from_dict(profiled, disabled_rules, content["decks"]))
	assert_push_error("source_status_ids[0]")
	var unprofiled := profiled.duplicate(true)
	unprofiled["units"][0].erase(SourceAttack.PROFILE_KEY)
	assert_null(RtScenarioDef.from_dict(unprofiled, content["rulesets"], content["decks"]))
	assert_push_error("source_status_ids[0]")
	var unknown_status := profiled.duplicate(true)
	unknown_status["units"][0]["source_status_ids"] = ["status.not_beishui"]
	assert_null(RtScenarioDef.from_dict(unknown_status, content["rulesets"], content["decks"]))
	assert_push_error("source_status_ids[0]")
	var duplicate_status := profiled.duplicate(true)
	duplicate_status["units"][0]["source_status_ids"].append("status.beishui")
	assert_null(RtScenarioDef.from_dict(duplicate_status, content["rulesets"], content["decks"]))
	assert_push_error("must not repeat")
	var old_status := scenario.duplicate(true)
	old_status["units"][0].erase(SourceAttack.PROFILE_KEY)
	old_status["units"][0]["source_status_ids"] = ["status.beishui"]
	assert_null(RtScenarioDef.from_dict(old_status, old["rulesets"], old["decks"]))
	assert_push_error("source_status_ids[0]")


func test_dynamic_source_profile_cannot_emit_out_of_range_folded_projectiles() -> void:
	var content: Dictionary = Loader.load_directory(Admission.CONTENT_DIRECTORY)
	var raw: Dictionary = content["scenarios"][Admission.SWORD_SCENARIO_ID].to_dict()
	raw["units"][0][SourceAttack.PROFILE_KEY]["source_attack"] = 1000000
	raw["units"][0][SourceAttack.PROFILE_KEY]["source_ramp_cap"] = 1000000
	raw["units"][0][SourceAttack.PROFILE_KEY]["damage_scale_divisor"] = 1
	raw["units"][0]["stats"]["attack"] = 1000000
	var scenario := RtScenarioDef.from_dict(raw, content["rulesets"], content["decks"])
	assert_not_null(scenario)
	assert_string_contains(SourceAttack.content_damage_diagnostic(scenario,
		content["decks"], content["skills"]), "folded projectile")
	assert_null(Factory.begin_with_scenario(content, raw, "rt.battle.ramp_bound", 31))
	assert_push_error("folded projectile")


func _contact_state(hp: int) -> Dictionary:
	var content: Variant = Loader.load_directory(Admission.CONTENT_DIRECTORY)
	if typeof(content) != TYPE_DICTIONARY:
		return {}
	var state: Dictionary = Factory.begin(content, Admission.SWORD_SCENARIO_ID, "rt.battle.ramp_contact", 11)
	state["phase"] = "action"
	state["ruleset"]["hit_chance_policy"] = "none"
	state["actors"]["player"]["stats"]["hp"] = hp
	state["actors"]["robber_a"]["cell_x"] = 1
	state["actors"]["robber_a"]["cell_y"] = 2
	state["occupancy"] = ["1,1=player", "1,2=robber_a", "2,4=robber_b"]
	return state


func _release(state: Dictionary, hp_at_release: int) -> Dictionary:
	var content: Dictionary = Loader.load_directory(Admission.CONTENT_DIRECTORY)
	var started := Actions.start_skill_deltas(state, "player", "robber_a", "released",
		content["skills"]["rt.skill.d01_liuye_feidao"])
	assert_false(started["deltas"].is_empty(), str(started.get("diagnostic", "")))
	if started["deltas"].is_empty():
		return state
	state = Reducer.apply(state, started["deltas"])
	state["actors"]["player"]["stats"]["hp"] = hp_at_release
	var release_tick := int(state["actors"]["player"]["action_windup_ticks"])
	var phases := Actions.advance_phases(state, release_tick)
	return Reducer.apply(state, phases["deltas"])


func _set_melee(state: Dictionary, action_id: String) -> void:
	var hero: Dictionary = state["actors"]["player"]
	hero["action_phase"] = "active"
	hero["action_shape"] = "single_adjacent"
	hero["action_target_id"] = "robber_a"
	hero["action_id"] = action_id
	hero["action_range"] = 1
	hero["action_base_damage"] = 5
	hero["action_facing_x"] = 0
	hero["action_facing_y"] = 1


func _shot(id: String, owner: String, side: String, x: int, y: int, dx: int, dy: int, damage: int) -> String:
	return "|".join([id, owner, side, str(x), str(y), str(dx), str(dy),
		"1", "1", str(damage), "1", "0", "0", "none", "0", "10000"])


func _hit_for(events: Array, actor_id: String) -> Dictionary:
	for event: Dictionary in events:
		if event.get("attacker_id", "") == actor_id and event.get("kind", "") in ["hit", "blocked"]:
			return event
	return {}


func _rng_facts(state: Dictionary) -> Dictionary:
	var out: Dictionary = {}
	for actor_id: String in state["actors"]:
		var actor: Dictionary = state["actors"][actor_id]
		var fields: Dictionary = {}
		for key: String in actor:
			if key.contains("rng"):
				fields[key] = actor[key]
		out[actor_id] = fields
	return out
