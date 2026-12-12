extends GutTest
## B01 target selectors are opt-in deck metadata and remain deterministic.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const DeckRules = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const PolicyRules = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const DeckDef = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Reducer = preload("res://core/reducer.gd")

var _content: Dictionary


func before_all() -> void:
	_content = ContentLoader.load_directory(CONTENT_DIR)
	assert_false(_content.is_empty(), "legacy v1 bundle must remain loadable")


func test_v1_decks_and_scenarios_round_trip_without_new_metadata() -> void:
	for deck_value in _content["decks"].values():
		var deck: RtDeckDef = deck_value
		assert_eq(deck.schema_version, DeckDef.LEGACY_SCHEMA_VERSION)
		assert_eq(DeckDef.from_dict(deck.to_dict(), _content["rulesets"], _content["skills"]).to_dict(),
			deck.to_dict(), "v1 deck data remains byte-shape compatible after normalization")
	for scenario_value in _content["scenarios"].values():
		var scenario: RtScenarioDef = scenario_value
		assert_eq(scenario.schema_version, ScenarioDef.LEGACY_SCHEMA_VERSION)
		assert_eq(ScenarioDef.from_dict(scenario.to_dict(), _content["rulesets"], _content["decks"]).to_dict(),
			scenario.to_dict(), "v1 scenario data remains byte-shape compatible after normalization")
	var legacy_observation := _observation("nearest_enemy")
	legacy_observation["self_cards"].erase("target_policy_by_instance")
	var legacy_state := _state_from_observation(legacy_observation)
	var legacy_next: Variant = Reducer.apply(legacy_state,
		PolicyRules.prepare_evaluations_deltas(legacy_state, 0))
	assert_false(legacy_next["actors"]["fighter"].has("policy_pending_card_instance_id"),
		"legacy v1 selector behavior retains its old battle-state shape")


func test_v2_target_policy_and_roles_reach_initialized_state_and_observation() -> void:
	var scenario: RtScenarioDef = _content["scenarios"].values()[0]
	var scenario_raw := scenario.to_dict()
	scenario_raw["schema_version"] = 2
	var role_unit_id := ""
	for unit in scenario_raw["units"]:
		if unit["side"] == "enemy":
			unit["target_roles"] = ["controller"]
			role_unit_id = String(unit["unit_id"])
			break
	var parsed_scenario: RtScenarioDef = ScenarioDef.from_dict(
		scenario_raw, _content["rulesets"], _content["decks"])
	assert_not_null(parsed_scenario)
	if parsed_scenario == null:
		return
	var duplicate_role_raw := scenario.to_dict()
	duplicate_role_raw["schema_version"] = 2
	for unit in duplicate_role_raw["units"]:
		if unit["side"] == "enemy":
			unit["target_roles"] = ["controller", "controller"]
			break
	assert_null(ScenarioDef.from_dict(duplicate_role_raw, _content["rulesets"], _content["decks"]),
		"scenario-v2 role lists reject duplicate tags")
	assert_push_error("不得重复角色")

	var deck: RtDeckDef = _content["decks"].values()[0]
	var deck_raw := deck.to_dict()
	deck_raw["schema_version"] = DeckDef.SCHEMA_VERSION
	var target_instance_id := String(deck_raw["cards"][0]["instance_id"])
	deck_raw["cards"][0]["target_policy"] = "nearest_enemy"
	var parsed_deck: RtDeckDef = DeckDef.from_dict(deck_raw, _content["rulesets"], _content["skills"])
	assert_not_null(parsed_deck)
	if parsed_deck == null:
		return
	assert_eq(parsed_deck.to_dict()["cards"][0]["target_policy"], "nearest_enemy")
	var invalid_policy_raw := deck_raw.duplicate(true)
	invalid_policy_raw["cards"][0]["target_policy"] = "random_enemy"
	assert_null(DeckDef.from_dict(invalid_policy_raw, _content["rulesets"], _content["skills"]),
		"per-card target selectors reject unknown enum values")
	assert_push_error("不在允许集合内")

	var runtime_content := _content.duplicate()
	runtime_content["decks"] = _content["decks"].duplicate()
	runtime_content["decks"][parsed_deck.id] = parsed_deck
	runtime_content["scenarios"] = _content["scenarios"].duplicate()
	runtime_content["scenarios"][parsed_scenario.id] = parsed_scenario
	var state: Variant = BattleFactory.begin(runtime_content, parsed_scenario.id,
		"rt.battle.b01_target_metadata", 17)
	assert_true(typeof(state) == TYPE_DICTIONARY)
	if typeof(state) != TYPE_DICTIONARY:
		return
	var role_observation := ObservationRules.observe(state, String(parsed_scenario.units[0]["unit_id"]))
	var role_actor := PolicyRules.state_actor_from_observation(role_observation, role_unit_id)
	assert_eq(role_actor.get("target_roles", []), ["controller"])
	var own_id := String(parsed_scenario.units[0]["unit_id"])
	var deck_state: Dictionary = state["actors"][own_id]["deck_state"]
	assert_eq(deck_state.get("target_policy_by_instance", {}).get(target_instance_id), "nearest_enemy")
	var own_observation := ObservationRules.observe(state, own_id)
	assert_eq(own_observation["self_cards"].get("target_policy_by_instance", {})
		.get(target_instance_id), "nearest_enemy")


func test_nearest_lowest_hp_and_priority_controller_selectors() -> void:
	assert_eq(_choose("nearest_enemy")["target_id"], "enemy_near")
	assert_eq(_choose("lowest_hp_enemy")["target_id"], "enemy_low")
	assert_eq(_choose("priority_controller")["target_id"], "enemy_controller")


func test_priority_controller_without_role_uses_basic_fallback() -> void:
	var observation := _observation("priority_controller")
	for actor in observation["actors"]:
		if actor["actor_id"] == "enemy_controller":
			actor["target_roles"] = []
	var choice: Dictionary = PolicyRules._choose_action(observation, "fighter", "auto")
	assert_eq(choice.get("kind"), "basic_attack",
		"a missing controller must not play a role-bound card against the nearest fallback")
	assert_eq(choice.get("target_id"), "enemy_near")


func test_explicit_focus_order_overrides_card_selector() -> void:
	var observation := _observation("priority_controller")
	var own: Dictionary = observation["actors"][0]
	own["party_order_kind"] = "focus_target"
	own["party_order_target_id"] = "enemy_low"
	var choice: Dictionary = PolicyRules._choose_action(observation, "fighter", "auto")
	assert_eq(choice.get("kind"), "play_prepared")
	assert_eq(choice.get("target_id"), "enemy_low")
	assert_eq(choice.get("card_instance_id"), "card_policy")


func test_policy_choice_freezes_card_instance_until_command_delivery() -> void:
	var observation := _observation("nearest_enemy")
	var choice: Dictionary = PolicyRules._choose_action(observation, "fighter", "auto")
	assert_eq(choice.get("card_instance_id"), "card_policy")
	var state := _state_from_observation(observation)
	var prepared_deltas := PolicyRules.prepare_evaluations_deltas(state, 0)
	var committed: Variant = Reducer.apply(state, prepared_deltas)
	assert_true(typeof(committed) == TYPE_DICTIONARY)
	if typeof(committed) != TYPE_DICTIONARY:
		return
	state = committed
	assert_eq(state["actors"]["fighter"].get("policy_pending_card_instance_id", ""), "card_policy",
		"the reducer commits the intended card instance with the delayed decision")
	var commands: Array[Dictionary] = PolicyRules.commands_due(state, 6)
	assert_eq(commands.size(), 1)
	assert_eq(commands[0]["payload"]["card_instance_id"], "card_policy")


func _choose(policy: String) -> Dictionary:
	return PolicyRules._choose_action(_observation(policy), "fighter", "auto")


func _observation(policy: String) -> Dictionary:
	var target_roles: Array = ["controller"]
	var skill := {"action_kind": "attack", "shape": "line_projectile", "range_cells": 2,
		"qi_cost": 0, "effects": []}
	return {"schema_version": ObservationRules.SCHEMA_VERSION, "tick": 0,
		"observer_id": "fighter", "board": {"width": 6, "height": 4,
			"terrain": ["......", "......", "......", "......"]},
		"occupied_cells": [], "reserved_cells": [],
		"actors": [
			{"actor_id": "fighter", "side": "player", "cell_x": 0, "cell_y": 0,
				"is_downed": false, "is_moving": false, "action_phase": "idle",
				"hard_cc_until_tick": 0, "party_order_kind": "", "party_order_target_id": "",
				"vitals": {"hp": 100, "qi": 20}},
			{"actor_id": "enemy_near", "side": "enemy", "cell_x": 1, "cell_y": 0,
				"is_downed": false, "is_escaped": false, "target_roles": [],
				"vitals": {"hp": 90}},
			{"actor_id": "enemy_low", "side": "enemy", "cell_x": 0, "cell_y": 2,
				"is_downed": false, "is_escaped": false, "target_roles": [],
				"vitals": {"hp": 20}},
			{"actor_id": "enemy_controller", "side": "enemy", "cell_x": 2, "cell_y": 0,
				"is_downed": false, "is_escaped": false, "target_roles": target_roles,
				"vitals": {"hp": 60}}],
		"self_cards": {"prepared": ["card_policy"], "skill_by_instance": {"card_policy": "rt.skill.test"},
			"target_policy_by_instance": {"card_policy": policy},
			"skill_definitions": {"rt.skill.test": skill}}}


func _state_from_observation(observation: Dictionary) -> Dictionary:
	var actors: Dictionary = {}
	for observed_actor_value in observation["actors"]:
		var observed_actor: Dictionary = observed_actor_value
		var actor := observed_actor.duplicate(true)
		var vitals: Dictionary = actor["vitals"]
		actor.erase("vitals")
		actor["stats"] = {"hp": int(vitals.get("hp", 100)), "hp_max": 100,
			"qi": int(vitals.get("qi", 0)), "qi_max": 100,
			"poise": 0, "poise_max": 100}
		actor["control_mode"] = "manual"
		actor["last_command_seq"] = -1
		actor["policy_next_evaluate_tick"] = 0
		actor["policy_pending_kind"] = ""
		actor["policy_pending_target_id"] = ""
		actor["policy_pending_cell_x"] = -1
		actor["policy_pending_cell_y"] = -1
		actor["policy_pending_delivery_tick"] = -1
		if actor["actor_id"] == "fighter":
			actor["control_mode"] = "auto"
			actor["deck_state"] = {"prepared": ["card_policy"], "candidates": [],
				"skill_by_instance": {"card_policy": "rt.skill.test"}}
		var target_policies: Dictionary = observation["self_cards"].get("target_policy_by_instance", {})
		if actor["actor_id"] == "fighter" and target_policies.has("card_policy"):
			actor["deck_state"]["target_policy_by_instance"] = target_policies.duplicate(true)
		actors[String(actor["actor_id"])] = actor
	return {"battle_id": "rt.battle.b01_policy_delivery", "combat_tick": 0,
		"ruleset_id": "rt.ruleset.b01_target_policy", "objective": "defeat",
		"board": observation["board"].duplicate(true), "actors": actors,
		"skills": observation["self_cards"]["skill_definitions"].duplicate(true),
		"occupancy": [], "move_reservations": []}
