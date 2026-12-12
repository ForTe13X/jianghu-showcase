extends GutTest
## Detached B01 coverage for the source thunder element and Jin'gang resistance.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_oneshot_v1"
const UNARMORED_SCENARIO := "rt.scenario.b01_oneshot_target_unarmored"
const JINGANG_SCENARIO := "rt.scenario.b01_oneshot_target_jingang_status"
const BENLEI_SKILL_ID := "rt.skill.world_candidate_benlei_dao"
const JINGANG_STATUS_ID := "status.qinghe.jingang_bufang"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const RtSkillDefScript = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")
const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const StateHashScript = preload("res://core/state_hash.gd")
const ReducerScript = preload("res://core/reducer.gd")


func test_jingang_thunder_weakness_folds_before_huiyan_critical_for_melee() -> void:
	var unarmored := _resolve_melee(UNARMORED_SCENARIO, "unarmored")
	var jingang := _resolve_melee(JINGANG_SCENARIO, "jingang")
	assert_true(bool(unarmored.get("ok", false)), String(unarmored.get("diagnostic", "")))
	assert_true(bool(jingang.get("ok", false)), String(jingang.get("diagnostic", "")))
	if not bool(unarmored.get("ok", false)) or not bool(jingang.get("ok", false)):
		return
	assert_eq(int(unarmored["event"].get("damage", -1)), 37,
		"floor(15 * 25000 / 10000) is the neutral-element Huiyan result")
	assert_eq(int(jingang["event"].get("damage", -1)), 25,
		"floor(floor((15 - 10) * 20000 / 10000) * 25000 / 10000) preserves source fold order")
	assert_eq(String(jingang["event"].get("damage_element", "")), "thunder")
	assert_eq(int(jingang["event"].get("element_resist_bp", 0)), -10000)
	assert_eq(int(jingang["event"].get("element_factor_bp", 0)), 20000)
	assert_eq(int(jingang["event"].get("flat_damage_reduction", 0)), 10)
	assert_eq(jingang["actor"]["element_resists_bp"], {"thunder": -10000})
	assert_eq(int(jingang["actor"].get("flat_damage_reduction", 0)), 10)
	assert_true((jingang["actor"].get("source_status_ids", []) as Array).has(JINGANG_STATUS_ID))
	var resisted := _resolve_melee(JINGANG_SCENARIO, "maximum_resistance", 10000)
	assert_true(bool(resisted.get("ok", false)), String(resisted.get("diagnostic", "")))
	if bool(resisted.get("ok", false)):
		assert_eq(int(resisted["event"].get("damage", -1)), 1,
			"the source-style final minimum damage floor follows resistance and critical folds")


func test_elemental_projectile_keeps_element_and_accuracy_through_travel_and_checkpoint() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var state: Variant = BattleFactory.begin(content, JINGANG_SCENARIO,
		"rt.battle.b01_element_projectile", 71220)
	assert_typeof(state, TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	var battle_state: Dictionary = state
	var player: Dictionary = battle_state["actors"]["world_player"]
	var rival: Dictionary = battle_state["actors"]["rival"]
	assert_eq(rival.get("element_resists_bp", {}), {"thunder": -10000})
	battle_state["occupancy"].erase("1,1=rival")
	battle_state["occupancy"].append("2,1=rival")
	battle_state["occupancy"].sort()
	rival["cell_x"] = 2
	rival["cell_y"] = 1
	player["stats"]["attack"] = 0
	rival["stats"]["defense"] = 0
	rival["stats"]["hp"] = 500
	rival["stats"]["hp_max"] = 500
	battle_state["ruleset"]["hit_chance_policy"] = "none"
	battle_state["phase"] = "action"
	var original_skill: RtSkillDef = content["skills"][BENLEI_SKILL_ID]
	var skill_raw := original_skill.to_dict()
	skill_raw["shape"] = "line_projectile"
	skill_raw["range_cells"] = 2
	skill_raw["startup_ticks"] = 1
	skill_raw["active_ticks"] = 1
	skill_raw["recovery_ticks"] = 0
	skill_raw["counter_window"] = []
	skill_raw["can_counter"] = false
	var ruleset: RtRulesetDef = content["rulesets"][String(battle_state["ruleset_id"])]
	var projectile_skill: RtSkillDef = RtSkillDefScript.from_dict(skill_raw, ruleset)
	assert_not_null(projectile_skill)
	if projectile_skill == null:
		return
	var started := ActionRules.start_skill_deltas(battle_state, "world_player", "rival",
		"b01_element_projectile", projectile_skill)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	if started["deltas"].is_empty():
		return
	battle_state = ReducerScript.apply(battle_state, started["deltas"])
	var phase_result := ActionRules.advance_phases(battle_state, 1)
	battle_state = ReducerScript.apply(battle_state, phase_result["deltas"])
	assert_eq(battle_state["projectiles"].size(), 1)
	if battle_state["projectiles"].is_empty():
		return
	var initial_fields: PackedStringArray = String(battle_state["projectiles"][0]).split("|", false)
	assert_eq(initial_fields.size(), 19, "new elemental projectile records append element after accuracy")
	assert_eq(initial_fields[17], "0", "the existing deterministic accuracy modifier keeps its slot")
	assert_eq(initial_fields[18], "thunder")
	var hit_rng_before := String(player.get("hit_rng_cursor", ""))
	var effect_rng_before := String(player.get("effect_rng_cursor", ""))
	var deck_rng_before := String(player.get("deck_rng_cursor", ""))
	var transit := HitRules.resolve_tick(battle_state, 2, false)
	assert_true(bool(transit.get("ok", false)), String(transit.get("diagnostic", "")))
	if not bool(transit.get("ok", false)):
		return
	battle_state = transit["state"]
	var moved_fields: PackedStringArray = String(battle_state["projectiles"][0]).split("|", false)
	assert_eq(moved_fields.size(), 19, "projectile stepping must preserve both appended fields")
	assert_eq(moved_fields[3], "1")
	assert_eq(moved_fields[17], "0")
	assert_eq(moved_fields[18], "thunder")
	var observation := ObservationRules.observe(battle_state, "world_player")
	assert_eq(int(observation.get("schema_version", -1)), 7)
	assert_eq(_observed_actor(observation, "rival").get("element_resists_bp", {}), {"thunder": -10000})
	assert_eq(int(_observed_actor(observation, "rival").get("flat_damage_reduction", 0)), 10)
	assert_eq(_observed_actor(observation, "world_player").get("action_damage_element", ""), "thunder")
	var impact := HitRules.resolve_tick(battle_state, 3, false)
	assert_true(bool(impact.get("ok", false)), String(impact.get("diagnostic", "")))
	if not bool(impact.get("ok", false)):
		return
	var hit_event: Dictionary = _hit_event_for(impact["events"], "rival")
	assert_eq(int(hit_event.get("damage", -1)), 25)
	assert_eq(int(impact["state"]["actors"]["rival"]["stats"]["hp"]), 475)
	var after_player: Dictionary = impact["state"]["actors"]["world_player"]
	assert_eq(String(after_player.get("hit_rng_cursor", "")), hit_rng_before)
	assert_eq(String(after_player.get("effect_rng_cursor", "")), effect_rng_before)
	assert_eq(String(after_player.get("deck_rng_cursor", "")), deck_rng_before)
	var captured := SnapshotCodec.capture_checkpoint(impact["state"])
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var encoded := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	assert_false(encoded.is_empty())
	var restored := SnapshotCodec.decode_checkpoint(encoded, content)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if bool(restored.get("ok", false)):
		assert_eq(restored["state"]["actors"]["rival"]["element_resists_bp"], {"thunder": -10000})
		assert_eq(int(restored["state"]["actors"]["rival"].get("flat_damage_reduction", 0)), 10)
		assert_eq(StateHashScript.of(restored["state"]), StateHashScript.of(impact["state"]))


func test_non_neutral_damage_and_resistance_are_schema_and_ruleset_gated() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var ruleset: RtRulesetDef = content["rulesets"].values()[0]
	var raw_skill: Dictionary = (content["skills"][BENLEI_SKILL_ID] as RtSkillDef).to_dict()
	var no_gate_raw := ruleset.to_dict()
	no_gate_raw["schema_version"] = 5
	no_gate_raw.erase("legacy_turn_ticks")
	(no_gate_raw["enabled_effect_kinds"] as Array).erase("elemental_damage")
	(no_gate_raw["enabled_effect_kinds"] as Array).erase("flat_damage_reduction")
	(no_gate_raw["enabled_effect_kinds"] as Array).erase("control_toughness")
	var no_gate: RtRulesetDef = RulesetDef.from_dict(no_gate_raw)
	assert_not_null(no_gate)
	if no_gate == null:
		return
	var rejected_skill: RtSkillDef = RtSkillDefScript.from_dict(raw_skill, no_gate)
	assert_push_error("elemental_damage ruleset gate")
	assert_null(rejected_skill)
	var raw_scenario: Dictionary = (content["scenarios"][JINGANG_SCENARIO] as RtScenarioDef).to_dict()
	raw_scenario["id"] = "rt.scenario.b01_element_gate_test"
	var rejected_scenario: RtScenarioDef = ScenarioDef.from_dict(raw_scenario,
		{no_gate.id: no_gate}, content["decks"])
	assert_push_error("element_resists_bp requires the elemental_damage ruleset gate")
	assert_null(rejected_scenario)
	raw_scenario["schema_version"] = 6
	rejected_scenario = ScenarioDef.from_dict(raw_scenario, {ruleset.id: ruleset}, content["decks"])
	assert_push_error("未知键 'element_resists_bp'")
	assert_null(rejected_scenario)
	raw_scenario["schema_version"] = 7
	rejected_scenario = ScenarioDef.from_dict(raw_scenario, {ruleset.id: ruleset}, content["decks"])
	assert_push_error("未知键 'flat_damage_reduction'")
	assert_null(rejected_scenario)
	var no_flat_gate_raw := ruleset.to_dict()
	no_flat_gate_raw["schema_version"] = 6
	no_flat_gate_raw.erase("legacy_turn_ticks")
	(no_flat_gate_raw["enabled_effect_kinds"] as Array).erase("flat_damage_reduction")
	(no_flat_gate_raw["enabled_effect_kinds"] as Array).erase("control_toughness")
	var no_flat_gate: RtRulesetDef = RulesetDef.from_dict(no_flat_gate_raw)
	assert_not_null(no_flat_gate)
	if no_flat_gate != null:
		raw_scenario["schema_version"] = 8
		rejected_scenario = ScenarioDef.from_dict(raw_scenario, {no_flat_gate.id: no_flat_gate}, content["decks"])
		assert_push_error("flat_damage_reduction requires the flat_damage_reduction ruleset gate")
		assert_null(rejected_scenario)


func _resolve_melee(scenario_id: String, battle_suffix: String,
		target_resist_bp: int = -20000) -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if typeof(content) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "one-shot candidate fixture did not load"}
	var state: Variant = BattleFactory.begin(content, scenario_id,
		"rt.battle.b01_element_melee_%s" % battle_suffix, 71210)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "one-shot candidate scenario did not initialize"}
	var battle_state: Dictionary = state
	var attacker: Dictionary = battle_state["actors"]["world_player"]
	var target: Dictionary = battle_state["actors"]["rival"]
	attacker["stats"]["attack"] = 0
	target["stats"]["defense"] = 0
	if target_resist_bp != -20000:
		target["element_resists_bp"] = {"thunder": target_resist_bp}
	target["stats"]["hp"] = 500
	target["stats"]["hp_max"] = 500
	battle_state["ruleset"]["hit_chance_policy"] = "none"
	battle_state["phase"] = "action"
	var original_skill: RtSkillDef = content["skills"][BENLEI_SKILL_ID]
	var skill_raw := original_skill.to_dict()
	skill_raw["startup_ticks"] = 1
	skill_raw["active_ticks"] = 1
	skill_raw["recovery_ticks"] = 0
	skill_raw["counter_window"] = []
	skill_raw["can_counter"] = false
	var ruleset: RtRulesetDef = content["rulesets"][String(battle_state["ruleset_id"])]
	var skill: RtSkillDef = RtSkillDefScript.from_dict(skill_raw, ruleset)
	if skill == null:
		return {"ok": false, "diagnostic": "Benlei source candidate did not parse"}
	var started := ActionRules.start_skill_deltas(battle_state, "world_player", "rival",
		"b01_element_melee", skill)
	if started["deltas"].is_empty():
		return {"ok": false, "diagnostic": String(started.get("diagnostic", "Benlei action did not start"))}
	battle_state = ReducerScript.apply(battle_state, started["deltas"])
	var phase_result := ActionRules.advance_phases(battle_state, 1)
	battle_state = ReducerScript.apply(battle_state, phase_result["deltas"])
	var hit := HitRules.resolve_tick(battle_state, 1)
	if not bool(hit.get("ok", false)):
		return {"ok": false, "diagnostic": String(hit.get("diagnostic", "Benlei contact failed"))}
	return {"ok": true, "event": _hit_event_for(hit["events"], "rival"),
		"actor": hit["state"]["actors"]["rival"]}


func _hit_event_for(events: Array, target_id: String) -> Dictionary:
	for event_value: Variant in events:
		if typeof(event_value) == TYPE_DICTIONARY \
				and String(event_value.get("kind", "")) == "hit" \
				and String(event_value.get("target_id", "")) == target_id:
			return event_value
	return {}


func _observed_actor(observation: Dictionary, actor_id: String) -> Dictionary:
	for actor_value: Variant in observation.get("actors", []):
		if typeof(actor_value) == TYPE_DICTIONARY \
				and String(actor_value.get("actor_id", "")) == actor_id:
			return actor_value
	return {}
