extends GutTest
## B01 source mapping: Huti Shengong adds shield after a nonlethal hit below its HP threshold.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const PROFILE := {"source_id": "mindlaw.huti_shengong", "trigger": "on_hp_below",
	"trigger_param": 4000, "effect_kind": "shield", "amount": 120, "charges_per_battle": 2}
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")


func test_profile_requires_its_own_ruleset_gate() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var scenario: RtScenarioDef = content["scenarios"][SCENARIO_ID]
	var scenario_raw: Dictionary = scenario.to_dict()
	(scenario_raw["units"][0] as Dictionary)["passive_reaction"] = PROFILE.duplicate(true)
	var source_ruleset: RtRulesetDef = content["rulesets"][scenario.ruleset_id]
	var disabled_raw := source_ruleset.to_dict()
	(disabled_raw["enabled_effect_kinds"] as Array).erase("shield_on_hp_below")
	var disabled_ruleset := RulesetDef.from_dict(disabled_raw)
	assert_not_null(disabled_ruleset)
	var rulesets: Dictionary = content["rulesets"].duplicate()
	rulesets[disabled_ruleset.id] = disabled_ruleset
	var rejected := ScenarioDef.from_dict(scenario_raw, rulesets, content["decks"])
	assert_push_error("requires ruleset opt-in for shield_on_hp_below")
	assert_null(rejected, "a threshold passive cannot load without its explicit effect gate")


func test_threshold_is_strict_and_grants_source_amount_and_budget() -> void:
	var actor := {"unit_id": "hero", "stats": {"hp_max": 200},
		"passive_reaction": PROFILE.duplicate(true)}
	var gates: Array = ["shield_on_hp_below"]
	var at_threshold := PassiveRules.resolve_hp_below(actor, 80, 0, 2, gates)
	assert_true(bool(at_threshold.get("ok", false)))
	assert_false(bool(at_threshold.get("fired", false)), "exactly 40% is not below the source threshold")
	assert_eq(int(at_threshold.get("charges_remaining", -1)), 2)
	var below := PassiveRules.resolve_hp_below(actor, 79, 0, 2, gates)
	assert_true(bool(below.get("ok", false)))
	assert_true(bool(below.get("fired", false)))
	assert_eq(int(below.get("shield", -1)), 120)
	assert_eq(int(below.get("charges_remaining", -1)), 1)
	assert_eq(below["event"].get("trigger_param"), 4000)
	var lethal := PassiveRules.resolve_hp_below(actor, 0, 0, 2, gates)
	assert_true(bool(lethal.get("ok", false)))
	assert_false(bool(lethal.get("fired", false)), "the legacy hit pipeline skips on_hp_below after death")


func test_shield_triggers_after_hit_then_protects_later_contacts_in_stable_batch_order() -> void:
	var setup := _battle_with_profile()
	assert_true(bool(setup.get("ok", false)), String(setup.get("diagnostic", "")))
	if not bool(setup.get("ok", false)):
		return
	var state: Dictionary = setup["state"]
	state["ruleset"]["hit_chance_policy"] = "none"
	var hero: Dictionary = state["actors"]["hero"]
	hero["stats"]["hp_max"] = 200
	hero["stats"]["hp"] = 90
	hero["stats"]["defense"] = 0
	for attacker_id in ["netter", "blade", "archer"]:
		state["actors"][attacker_id]["stats"]["attack"] = 0
	_move_hero_to_contact_cell(state)
	state["phase"] = "action"
	state["projectiles"] = [
		_projectile("huti_a", "netter", 4, 3, 0, 1, 1),
		_projectile("huti_b", "blade", 3, 4, 1, 0, 1),
	]

	var batch := HitRules.resolve_tick(state, 1, false)
	assert_true(bool(batch.get("ok", false)), String(batch.get("diagnostic", "")))
	if not bool(batch.get("ok", false)):
		return
	state = batch["state"]
	var hero_after: Dictionary = state["actors"]["hero"]
	assert_eq(int(hero_after["stats"]["hp"]), 40,
		"the first hit resolves before its threshold shield; the second hit is absorbed")
	assert_eq(int(hero_after["shield"]), 190,
		"each qualifying post-hit trigger adds 120, after same-tick prior shield absorption")
	assert_eq(int(hero_after["passive_charges_remaining"]), 0)
	var event_kinds: Array[String] = []
	for event_value: Variant in batch["events"]:
		event_kinds.append(String((event_value as Dictionary).get("kind", "")))
	assert_eq(event_kinds.count("hit"), 2)
	assert_eq(event_kinds.count("passive_effect_resolved"), 2)
	assert_true(event_kinds.find("passive_effect_resolved") > event_kinds.find("hit"),
		"the passive event follows the hit that crossed or remained below threshold")

	state["projectiles"] = [_projectile("huti_c", "archer", 5, 4, -1, 0, 2)]
	var exhausted := HitRules.resolve_tick(state, 2, false)
	assert_true(bool(exhausted.get("ok", false)), String(exhausted.get("diagnostic", "")))
	if bool(exhausted.get("ok", false)):
		assert_eq(int(exhausted["state"]["actors"]["hero"]["shield"]), 140)
		assert_false(_has_event(exhausted["events"], "passive_effect_resolved"),
			"the exact two source charges bound repeated threshold triggers")


func _battle_with_profile() -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if content == null:
		return {"ok": false, "diagnostic": "could not load group-decision RT content"}
	var source_scenario: RtScenarioDef = content["scenarios"][SCENARIO_ID]
	var scenario_raw: Dictionary = source_scenario.to_dict()
	(scenario_raw["units"][0] as Dictionary)["passive_reaction"] = PROFILE.duplicate(true)
	var rulesets: Dictionary = content["rulesets"].duplicate()
	var source_ruleset: RtRulesetDef = rulesets[source_scenario.ruleset_id]
	var ruleset_raw := source_ruleset.to_dict()
	var gates: Array = ruleset_raw["enabled_effect_kinds"]
	if not gates.has("shield_on_hp_below"):
		gates.append("shield_on_hp_below")
	var ruleset := RulesetDef.from_dict(ruleset_raw)
	if ruleset == null:
		return {"ok": false, "diagnostic": "could not parse threshold-passive candidate ruleset"}
	rulesets[ruleset.id] = ruleset
	var scenario := ScenarioDef.from_dict(scenario_raw, rulesets, content["decks"])
	if scenario == null:
		return {"ok": false, "diagnostic": "could not parse threshold-passive candidate scenario"}
	content["rulesets"] = rulesets
	content["scenarios"][SCENARIO_ID] = scenario
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID,
		"rt.battle.b01_huti_threshold_test", 31)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "could not create threshold-passive candidate battle"}
	return {"ok": true, "state": state}


func _move_hero_to_contact_cell(state: Dictionary) -> void:
	var hero: Dictionary = state["actors"]["hero"]
	state["occupancy"].erase("%d,%d=hero" % [int(hero["cell_x"]), int(hero["cell_y"])])
	hero["cell_x"] = 4
	hero["cell_y"] = 4
	state["occupancy"].append("4,4=hero")


func _projectile(projectile_id: String, owner_id: String, x: int, y: int, dx: int, dy: int,
		next_tick: int) -> String:
	return "|".join([projectile_id, owner_id, "enemy", str(x), str(y), str(dx), str(dy),
		str(next_tick), "1", "50", "1", "0", "0", "none", "0", "10000"])


func _has_event(events: Array, kind: String) -> bool:
	for event_value: Variant in events:
		if String((event_value as Dictionary).get("kind", "")) == kind:
			return true
	return false
