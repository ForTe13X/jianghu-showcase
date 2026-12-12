extends GutTest
## B01 source mapping: tiebushan grants shield before each accepted hit, three times.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const PROFILE := {"source_id": "mindlaw.tiebushan", "trigger": "on_hit_taken",
	"effect_kind": "shield", "amount": 40, "charges_per_battle": 3}
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const RulesetDef = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const HitRules = preload("res://labs/combat_rt_lab/runtime/hit_rules.gd")


func test_scenario_profile_requires_explicit_ruleset_opt_in() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_not_null(content)
	if content == null:
		return
	var scenario_raw: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	var units: Array = scenario_raw["units"]
	(units[0] as Dictionary)["passive_reaction"] = PROFILE.duplicate(true)
	var source_ruleset: RtRulesetDef = content["rulesets"].values()[0]
	var disabled_raw := source_ruleset.to_dict()
	(disabled_raw["enabled_effect_kinds"] as Array).erase("shield_on_hit")
	var disabled_ruleset := RulesetDef.from_dict(disabled_raw)
	assert_not_null(disabled_ruleset)
	var rulesets: Dictionary = content["rulesets"].duplicate()
	rulesets[disabled_ruleset.id] = disabled_ruleset
	var rejected := ScenarioDef.from_dict(scenario_raw, rulesets, content["decks"])
	assert_push_error("requires ruleset opt-in for shield_on_hit")
	assert_null(rejected, "an RT scenario cannot smuggle an unenabled passive reaction")


func test_tiebushan_shields_the_same_hit_and_spends_exactly_three_charges() -> void:
	var setup := _battle_with_profile()
	assert_true(bool(setup.get("ok", false)), String(setup.get("diagnostic", "")))
	if not bool(setup.get("ok", false)):
		return
	var state: Dictionary = setup["state"]
	var hero: Dictionary = state["actors"]["hero"]
	assert_eq(hero["passive_reaction"], PROFILE)
	assert_eq(int(hero["passive_charges_remaining"]), 3)
	assert_eq(int(hero["shield"]), 0)
	hero["stats"]["hp_max"] = 200
	hero["stats"]["hp"] = 200
	hero["stats"]["defense"] = 0
	for attacker_id in ["netter", "blade", "archer"]:
		state["actors"][attacker_id]["stats"]["attack"] = 0
	_move_hero_to_contact_cell(state)
	state["phase"] = "action"
	state["projectiles"] = [
		_projectile("shield_a", "netter", 4, 3, 0, 1, 1),
		_projectile("shield_b", "blade", 3, 4, 1, 0, 1),
		_projectile("shield_c", "archer", 5, 4, -1, 0, 1),
	]

	var first_batch := HitRules.resolve_tick(state, 1, false)
	assert_true(bool(first_batch.get("ok", false)), String(first_batch.get("diagnostic", "")))
	if not bool(first_batch.get("ok", false)):
		return
	state = first_batch["state"]
	var hero_after_batch: Dictionary = state["actors"]["hero"]
	assert_eq(int(hero_after_batch["stats"]["hp"]), 170,
		"each 50-point hit receives 40 shield before damage in deterministic contact order")
	assert_eq(int(hero_after_batch["passive_charges_remaining"]), 0)
	assert_eq(int(hero_after_batch["shield"]), 0)
	var passive_events: Array[Dictionary] = []
	var hit_events: Array[Dictionary] = []
	for event: Dictionary in first_batch["events"]:
		if String(event.get("kind", "")) == "passive_effect_resolved":
			passive_events.append(event)
		elif String(event.get("kind", "")) == "hit":
			hit_events.append(event)
	assert_eq(passive_events.size(), 3)
	assert_eq(hit_events.size(), 3)
	for event in hit_events:
		assert_eq(int(event.get("damage", -1)), 10)
		assert_eq(int(event.get("shield_absorbed", -1)), 40)
		assert_eq(int(event.get("pre_shield_damage", -1)), 50)
	assert_eq(int(passive_events[0]["charges_remaining"]), 2)
	assert_eq(int(passive_events[1]["charges_remaining"]), 1)
	assert_eq(int(passive_events[2]["charges_remaining"]), 0)

	state["projectiles"] = [_projectile("shield_d", "netter", 4, 3, 0, 1, 2)]
	var exhausted_hit := HitRules.resolve_tick(state, 2, false)
	assert_true(bool(exhausted_hit.get("ok", false)), String(exhausted_hit.get("diagnostic", "")))
	if bool(exhausted_hit.get("ok", false)):
		assert_eq(int(exhausted_hit["state"]["actors"]["hero"]["stats"]["hp"]), 120,
			"after the three source charges, the next 50-point hit reaches HP unshielded")
		assert_false(_has_event(exhausted_hit["events"], "passive_effect_resolved"))


func test_counter_marks_hit_without_indexing_passive_event_as_a_hit() -> void:
	var setup := _battle_with_profile()
	assert_true(bool(setup.get("ok", false)), String(setup.get("diagnostic", "")))
	if not bool(setup.get("ok", false)):
		return
	var state: Dictionary = setup["state"]
	_move_hero_to_contact_cell(state)
	state["phase"] = "action"
	state["ruleset"]["hit_chance_policy"] = "none"
	var hero: Dictionary = state["actors"]["hero"]
	hero["action_phase"] = "windup"
	hero["action_start_tick"] = 0
	hero["action_counter_window_start"] = 0
	hero["action_counter_window_end"] = 3
	hero["action_can_counter"] = true
	hero["action_id"] = "hero_counter_window"
	state["projectiles"] = [
		_projectile("counter_hit", "netter", 4, 3, 0, 1, 1, true),
	]

	var result := HitRules.resolve_tick(state, 1, false)
	assert_true(bool(result.get("ok", false)), String(result.get("diagnostic", "")))
	if not bool(result.get("ok", false)):
		return
	var passive_without_hit_key := false
	var countered_hit: Dictionary = {}
	for event_value: Variant in result["events"]:
		var event: Dictionary = event_value
		if String(event.get("kind", "")) == "passive_effect_resolved":
			passive_without_hit_key = not event.has("hit_key")
		elif String(event.get("kind", "")) == "hit":
			countered_hit = event
	assert_true(passive_without_hit_key, "the shield event is not a hit event and has no hit_key")
	assert_false(countered_hit.is_empty(), "the countering contact still emits its hit event")
	assert_true(bool(countered_hit.get("countered", false)),
		"counter bookkeeping marks the matching hit after skipping the passive event")
	assert_true(_has_event(result["events"], "countered"))


func _battle_with_profile() -> Dictionary:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if content == null:
		return {"ok": false, "diagnostic": "could not load group-decision RT content"}
	var scenario_raw: Dictionary = content["scenarios"][SCENARIO_ID].to_dict()
	var units: Array = scenario_raw["units"]
	(units[0] as Dictionary)["passive_reaction"] = PROFILE.duplicate(true)
	var scenario: RtScenarioDef = ScenarioDef.from_dict(scenario_raw, content["rulesets"], content["decks"])
	if scenario == null:
		return {"ok": false, "diagnostic": "could not parse source-backed shield reaction scenario"}
	content["scenarios"][SCENARIO_ID] = scenario
	var state: Variant = BattleFactory.begin(content, SCENARIO_ID, "rt.battle.b01_tiebushan_test", 11)
	if typeof(state) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "could not build RT state with source-backed shield profile"}
	return {"ok": true, "state": state}


func _move_hero_to_contact_cell(state: Dictionary) -> void:
	var hero: Dictionary = state["actors"]["hero"]
	state["occupancy"].erase("%d,%d=hero" % [int(hero["cell_x"]), int(hero["cell_y"])])
	hero["cell_x"] = 4
	hero["cell_y"] = 4
	state["occupancy"].append("4,4=hero")


func _projectile(projectile_id: String, owner_id: String, x: int, y: int, dx: int, dy: int,
		next_tick: int, can_counter: bool = false) -> String:
	return "|".join([projectile_id, owner_id, "enemy", str(x), str(y), str(dx), str(dy),
		str(next_tick), "1", "50", "1", "0", str(int(can_counter)), "none", "0", "10000"])


func _has_event(events: Array, kind: String) -> bool:
	for event: Dictionary in events:
		if String(event.get("kind", "")) == kind:
			return true
	return false
